use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt::Write as _;
use std::future::Future;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant, SystemTime};

use async_trait::async_trait;
use aws_lc_rs::digest;
use reqwest::Client;
use scryer_application::{
    AdultTitles, AnimeEpisodeMapping, AnimeMapping, AnimeMovie, AppError, AppResult,
    BulkArtworkUrlResult, BulkMetadataResult, ContentCertification, ContentRating,
    DiscoveryContextChangesInput, DiscoveryContextChangesResult, DiscoveryContextSnapshotAckResult,
    DiscoveryContextSnapshotPageResult, DiscoveryContextSnapshotStatusResult,
    DiscoveryContextSnapshotSubmitInput, DiscoveryContextSnapshotSubmitResult,
    DiscoveryDashboardResult, DiscoveryPublicFeedInput, DiscoveryRelatedResult, EpisodeArtworkUrls,
    EpisodeMetadata, LibraryGraphGatewayInput, LibraryGraphGatewayResult, MdblistSummary,
    MetadataGateway, MetadataSearchItem, MetadataSearchQuery, MovieMetadata, MovieTitleBulkResult,
    MovieTitleRef, MultiMetadataSearchResult, RateLimitCooldownAction, RichMetadataSearchItem,
    SeasonMetadata, SeriesArtworkUrls, SeriesMetadata, SeriesTitleBulkResult, SeriesTitleRef,
    SettingsRepository, SmgScryerUpdateNotice, TITLE_RECOMMENDATIONS_BATCH_SIZE, TitleArtworkUrls,
    TitleAward, TitleCredit, TitleExternalRating, TitleExternalRef, TitleRatingSummary,
    TitleRecommendationRelation, TitleRecommendationsInput, TitleResolution, TitleResolutionReason,
    TitleTrailer, TitleTrailerKind, TitleTrailerSite, TitleWatchAccess, TitleWatchProvider,
};
use scryer_domain::{
    AnimeCommunitySeason, AnimeCommunitySeasonRange, AnimeNumberingBridge, CanonicalMediaTag,
    EpisodeOrderEntry, EpisodeOrderSet, ExternalId,
};
use scryer_outbound_http::{
    HostRpsProfile, OutboundHttpClient, OutboundHttpError, OutboundRequestError, RequestPolicy,
    smg_outbound_http_client, smg_reqwest_client,
};
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

struct ApqCacheEntry {
    etag: String,
    /// The answer as sent, shared so a 304 decodes it without a copy.
    body: Arc<Vec<u8>>,
}

struct ApqCache {
    map: HashMap<String, ApqCacheEntry>,
    order: VecDeque<String>,
}

impl ApqCache {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn get(&self, key: &str) -> Option<&ApqCacheEntry> {
        self.map.get(key)
    }

    #[expect(clippy::map_entry)] // entry API borrows map, conflicting with eviction logic
    fn insert(&mut self, key: String, entry: ApqCacheEntry) {
        if self.map.contains_key(&key) {
            self.map.insert(key, entry);
            return;
        }
        if self.map.len() >= 1000
            && let Some(oldest) = self.order.pop_front()
        {
            self.map.remove(&oldest);
        }
        self.order.push_back(key.clone());
        self.map.insert(key, entry);
    }
}

use crate::metadata::response_body::{ResponseBodyPreview, read_response_body_preview};
use crate::{graphql::metadata_gateway as graphql_docs, smg_enrollment};

#[path = "client_lists.rs"]
mod lists;

#[path = "client_list_accounts.rs"]
mod list_accounts;

#[path = "client_reference_bundle.rs"]
mod reference_bundle;
pub use list_accounts::HttpListAccountAuthGateway;

/// SHA-256 of a GraphQL query document, for Automatic Persisted Queries.
///
/// **Compatibility only.** The APQ protocol fixes the algorithm: the gateway
/// keys its query registry on SHA-256 of the exact query text and rejects any
/// other digest, so this cannot be BLAKE3 no matter what we prefer.
///
/// Do not reuse it for anything else. First-party hashing goes through
/// `scryer_application::blake3_identity_hex` — see `blake3_digest` just below,
/// which is what the *local* half of the APQ cache key uses.
// GraphQL APQ keys the gateway registry on SHA-256 of the query text.
#[allow(clippy::disallowed_methods)]
fn sha256_hex(input: &str) -> String {
    let hash = digest::digest(&digest::SHA256, input.as_bytes());
    hash.as_ref()
        .iter()
        .fold(String::with_capacity(64), |mut acc, byte| {
            use std::fmt::Write;
            let _ = write!(acc, "{byte:02x}");
            acc
        })
}

fn blake3_digest(input: &str) -> String {
    format!("blake3:{}", blake3::hash(input.as_bytes()).to_hex())
}

/// The text of a persisted query's variables or extensions, as the caches
/// key on it.
#[expect(
    clippy::disallowed_methods,
    reason = "the variables and extensions text keys the ETag cache and the edge cache; one request must always encode to one key"
)]
fn apq_key_text(value: &impl Serialize) -> serde_json::Result<String> {
    serde_json::to_string(value)
}

fn apq_cache_key(operation_name: &str, hash: &str, variables_str: &str) -> String {
    format!("{operation_name}:{hash}:{}", blake3_digest(variables_str))
}

/// Precompute the SHA-256 hash for a static query string (APQ registration).
fn apq_hash(query: &str) -> String {
    sha256_hex(query)
}

const OP_SEARCH_TVDB: &str = "SearchTvdb";
const OP_SEARCH_TVDB_BATCH: &str = "SearchTvdbBatch";
const OP_SEARCH_TVDB_RICH: &str = "SearchTvdbRich";
const OP_SEARCH_TVDB_MULTI: &str = "SearchTvdbMulti";
const OP_GET_MOVIE: &str = "GetMovie";
const OP_METADATA_BULK: &str = "MetadataBulk";
const OP_TITLES: &str = "Titles";
const OP_RESOLVE_TITLES: &str = "ResolveTitles";
const OP_SEARCH_TITLES: &str = "SearchTitles";
const OP_SEARCH_TITLES_MULTI: &str = "SearchTitlesMulti";
const OP_SEARCH_TITLES_BATCH: &str = "SearchTitlesBatch";
const OP_TITLE_RECOMMENDATIONS: &str = "TitleRecommendations";
const OP_TITLE_RECOMMENDATIONS_BATCH: &str = "TitleRecommendationsBatch";
const OP_TITLE_PANEL: &str = "TitlePanel";
const OP_TITLE_TRAILERS: &str = "TitleTrailers";
const OP_TITLE_WATCH_PROVIDERS: &str = "TitleWatchProviders";
const OP_DISCOVER_PUBLIC_FEED: &str = "DiscoverPublicFeed";
const OP_SUBMIT_DISCOVERY_CONTEXT_SNAPSHOT: &str = "SubmitDiscoveryContextSnapshot";
const OP_LIBRARY_GRAPH: &str = "LibraryGraph";
const OP_DISCOVERY_CONTEXT_SNAPSHOT_STATUS: &str = "DiscoveryContextSnapshotStatus";
const OP_DISCOVERY_CONTEXT_SNAPSHOT_PAGE: &str = "DiscoveryContextSnapshotPage";
const OP_DISCOVERY_CONTEXT_CHANGES: &str = "DiscoveryContextChanges";
const OP_ACKNOWLEDGE_DISCOVERY_CONTEXT_SNAPSHOT: &str = "AcknowledgeDiscoveryContextSnapshot";

/// Configuration for SMG enrollment and application-layer instance auth.
pub struct SmgEnrollmentConfig {
    pub registration_secret: Option<String>,
}

/// Signing materials for application-layer instance authentication.
#[derive(Clone)]
enum InstanceAuth {
    Pq {
        instance_id: Arc<String>,
        seed_b64: Arc<String>,
        key_id: Arc<String>,
        enrollment_generation: Option<i64>,
    },
}

/// Tracks the state of mTLS enrollment to prevent rapid-fire retries on failure.
enum MtlsState {
    /// Enrollment hasn't been attempted yet.
    NotAttempted,
    /// Enrollment succeeded; use this client and auth materials.
    Enrolled { client: Client, auth: InstanceAuth },
    /// Enrollment failed; don't retry until `retry_after`.
    Failed { retry_after: Instant, attempts: u32 },
}

/// SHA-256 hex digest of a byte slice (for request body hashing).
// SMG request signing fixes the body digest as SHA-256.
#[allow(clippy::disallowed_methods)]
fn sha256_hex_bytes(data: &[u8]) -> String {
    let hash = digest::digest(&digest::SHA256, data);
    hash.as_ref()
        .iter()
        .fold(String::with_capacity(64), |mut acc, byte| {
            use std::fmt::Write;
            let _ = write!(acc, "{byte:02x}");
            acc
        })
}

/// Attach PQ instance auth headers by signing the full request target.
async fn apply_instance_auth_headers(
    req: reqwest::RequestBuilder,
    auth: &InstanceAuth,
    method: &str,
    url: &reqwest::Url,
    body_bytes: &[u8],
) -> AppResult<reqwest::RequestBuilder> {
    apply_instance_auth_headers_with_nonce(req, auth, method, url, body_bytes, None).await
}

async fn apply_instance_auth_headers_with_nonce(
    req: reqwest::RequestBuilder,
    auth: &InstanceAuth,
    method: &str,
    url: &reqwest::Url,
    body_bytes: &[u8],
    nonce_override: Option<String>,
) -> AppResult<reqwest::RequestBuilder> {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| AppError::Repository(format!("system clock before UNIX_EPOCH: {e}")))?
        .as_secs() as i64;
    match auth {
        InstanceAuth::Pq {
            seed_b64, key_id, ..
        } => {
            let body_hash = sha256_hex_bytes(body_bytes);
            let host = canonical_request_host(url)?;
            let path_and_query = canonical_request_path_and_query(url);
            let auth_version = smg_enrollment::configured_pq_auth_version();
            let nonce = Some(match nonce_override {
                Some(nonce) => nonce,
                None => smg_enrollment::generate_pq_auth_nonce().map_err(|e| {
                    AppError::Repository(format!("failed to generate PQ auth nonce: {e}"))
                })?,
            });
            let signature = smg_enrollment::sign_pq_request(
                seed_b64,
                auth_version,
                method,
                &host,
                &path_and_query,
                timestamp,
                nonce.as_deref(),
                &body_hash,
            )
            .await
            .map_err(|e| AppError::Repository(format!("failed to sign PQ request: {e}")))?;
            debug!(
                timestamp,
                key_id = %key_id,
                auth_version = auth_version.header_value(),
                has_nonce = nonce.is_some(),
                sig_len = signature.len(),
                body_hash,
                "attaching PQ X-Scryer-* instance auth headers"
            );
            let mut req = req
                .header("X-Scryer-Auth-Version", auth_version.header_value())
                .header("X-Scryer-Key-Id", &**key_id)
                .header("X-Scryer-Timestamp", timestamp.to_string())
                .header("X-Scryer-Signature", signature);
            if let Some(nonce) = nonce {
                req = req.header("X-Scryer-Nonce", nonce);
            }
            Ok(req)
        }
    }
}

fn canonical_request_host(url: &reqwest::Url) -> AppResult<String> {
    let host = url
        .host()
        .ok_or_else(|| AppError::Repository("metadata gateway URL missing host".into()))?;
    let host = match host {
        url::Host::Domain(domain) => domain.to_string(),
        url::Host::Ipv4(addr) => addr.to_string(),
        url::Host::Ipv6(addr) => format!("[{addr}]"),
    };
    Ok(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

fn canonical_request_path_and_query(url: &reqwest::Url) -> String {
    match url.query() {
        Some(query) => format!("{}?{query}", url.path()),
        None => url.path().to_string(),
    }
}

/// Minimum interval between cert-rejection re-enrollment attempts.
const REENROLLMENT_COOLDOWN: Duration = Duration::from_mins(1);
const METADATA_GATEWAY_MAX_RETRIES: u32 = 3;
/// Largest GraphQL answer read from the gateway. The biggest legitimate
/// answers are discovery pages and context snapshot pages (up to 30,000
/// subjects), which stay in the tens of megabytes; this only stops an answer
/// that never ends.
const METADATA_GATEWAY_RESPONSE_MAX_BYTES: usize = 256 * 1024 * 1024;
/// The version compatibility answer is a few small objects.
const METADATA_GATEWAY_VERSION_CHECK_MAX_BYTES: usize = 1024 * 1024;
const METADATA_GATEWAY_RATE_LIMIT_BASE_DELAY: Duration = Duration::from_secs(2);
const METADATA_GATEWAY_RATE_LIMIT_MAX_DELAY: Duration = Duration::from_secs(30);
const METADATA_GATEWAY_TRANSIENT_BASE_DELAY: Duration = Duration::from_secs(1);
const METADATA_GATEWAY_TRANSIENT_MAX_DELAY: Duration = Duration::from_secs(5);
/// The pace of requests to the gateway: it refills ten signed requests a second
/// for an installation, and a refusal holds back every other gateway call.
const METADATA_GATEWAY_HOST_RPS: f64 = 10.0;
/// How many requests may go at once before that pace applies. The gateway
/// allows an installation 600 at once; a sixth of it leaves the rest to spare.
const METADATA_GATEWAY_HOST_RPS_BURST: u32 = 100;
const METADATA_GATEWAY_HOST_RPS_LANE: &str = "metadata_gateway";
const METADATA_GATEWAY_MAX_SEARCH_BATCH: usize = 50;
/// How often one title search is asked again after the gateway could not finish
/// it for a passing reason.
const TITLE_BATCH_MAX_TEMPORARY_RETRIES: u32 = 2;
/// Most requests made for one batch of title searches, the first included. The
/// gateway creates up to 25 titles per request, so a full batch needs two, and
/// temporary retries a few more; this stops a gateway that keeps getting
/// through only a title or two at a time.
const TITLE_BATCH_MAX_ROUNDS: usize = 8;
const METADATA_GATEWAY_MAX_METADATA_BULK_BATCH: usize = 50;
const METADATA_GATEWAY_MAX_BULK_METADATA_ALIAS_BATCH: usize = 100;
/// `titles(ids:)` and `resolveTitles(refs:)` are rejected by the gateway above
/// fifty entries per request (the same cap as `metadataBulk`), so chunk to it
/// rather than to the larger alias-batch size.
const METADATA_GATEWAY_MAX_TITLE_BULK_BATCH: usize = METADATA_GATEWAY_MAX_METADATA_BULK_BATCH;
/// `searchTitles(limit:)` is rejected by the gateway above twenty-five results
/// per request. Scryer's own search contract accepts 1..=100, so requests above
/// this cap are served at the cap instead of failing.
const METADATA_GATEWAY_MAX_TITLE_SEARCH_LIMIT: i32 = 25;
const METADATA_GATEWAY_COMPATIBILITY_POLL_INTERVAL: Duration = Duration::from_hours(6);
const METADATA_GATEWAY_COMPATIBILITY_STARTUP_GUARD: Duration = Duration::from_mins(30);
const METADATA_GATEWAY_VERSION_COMPATIBILITY_PATH: &str = "/api/version-compatibility";
const SCRYER_RUNTIME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `{"version": ...}`, the body of a version compatibility check.
#[derive(Serialize)]
struct VersionCompatibilityRequest {
    version: &'static str,
}

#[derive(Deserialize)]
struct VersionCompatibilitySuccessResponse {
    compatibility: Option<VersionCompatibilityDecisionPayload>,
    update: Option<VersionCompatibilityUpdatePayload>,
}

#[derive(Deserialize)]
struct VersionCompatibilityErrorResponse {
    #[serde(default)]
    error: Option<smg_enrollment::VersionCompatibilityErrorCode>,
    compatibility: Option<VersionCompatibilityDecisionPayload>,
    update: Option<VersionCompatibilityUpdatePayload>,
    #[serde(default)]
    status: Option<smg_enrollment::VersionCompatibilityStatus>,
    #[serde(default)]
    minimum_version: Option<String>,
    #[serde(default)]
    your_version: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    upgrade_deadline: Option<String>,
}

#[derive(Deserialize)]
struct VersionCompatibilityDecisionPayload {
    status: smg_enrollment::VersionCompatibilityStatus,
    #[serde(default)]
    minimum_version: String,
    #[serde(default)]
    your_version: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    upgrade_deadline: Option<String>,
}

impl VersionCompatibilityDecisionPayload {
    fn into_notice(self) -> Option<smg_enrollment::VersionIncompatible> {
        match self.status {
            smg_enrollment::VersionCompatibilityStatus::Supported => return None,
            smg_enrollment::VersionCompatibilityStatus::Deprecated
            | smg_enrollment::VersionCompatibilityStatus::Blocked
            | smg_enrollment::VersionCompatibilityStatus::Unknown
            | smg_enrollment::VersionCompatibilityStatus::Unrecognized(_) => {}
        }

        Some(smg_enrollment::VersionIncompatible {
            status: self.status,
            minimum_version: self.minimum_version,
            your_version: self.your_version,
            message: self.message,
            upgrade_deadline: self
                .upgrade_deadline
                .filter(|value| !value.trim().is_empty()),
        })
    }
}

#[derive(Deserialize)]
struct VersionCompatibilityUpdatePayload {
    #[serde(default)]
    available: bool,
    #[serde(default)]
    current_version: String,
    #[serde(default)]
    latest_version: String,
    #[serde(default)]
    latest_tag: String,
    #[serde(default)]
    release_url: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    checked_at: String,
}

impl VersionCompatibilityUpdatePayload {
    fn into_notice(self) -> Option<SmgScryerUpdateNotice> {
        if !self.available || self.latest_version.trim().is_empty() {
            return None;
        }

        Some(SmgScryerUpdateNotice {
            available: true,
            current_version: self.current_version,
            latest_version: self.latest_version,
            latest_tag: self.latest_tag,
            release_url: self.release_url.filter(|value| !value.trim().is_empty()),
            published_at: self.published_at.filter(|value| !value.trim().is_empty()),
            checked_at: self.checked_at,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct VersionCompatibilityCheckResult {
    compatibility_notice: Option<smg_enrollment::VersionIncompatible>,
    update_notice: Option<SmgScryerUpdateNotice>,
}

fn parse_version_compatibility_success(body: &[u8]) -> AppResult<VersionCompatibilityCheckResult> {
    let parsed: VersionCompatibilitySuccessResponse = scryer_codec::json::from_slice(body)
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to decode SMG version compatibility response: {error}"
            ))
        })?;
    Ok(VersionCompatibilityCheckResult {
        compatibility_notice: parsed
            .compatibility
            .and_then(VersionCompatibilityDecisionPayload::into_notice),
        update_notice: parsed
            .update
            .and_then(VersionCompatibilityUpdatePayload::into_notice),
    })
}

/// Decodes a 422 answer once. `None` when it is not a version
/// incompatibility the gateway reported.
fn parse_version_compatibility_incompatible(
    body: &[u8],
) -> Option<AppResult<VersionCompatibilityCheckResult>> {
    let parsed: VersionCompatibilityErrorResponse = scryer_codec::json::from_slice(body).ok()?;
    match parsed.error {
        Some(smg_enrollment::VersionCompatibilityErrorCode::VersionIncompatible) => {
            Some(version_compatibility_incompatible_result(parsed))
        }
        Some(smg_enrollment::VersionCompatibilityErrorCode::Other) | None => None,
    }
}

fn version_compatibility_incompatible_result(
    parsed: VersionCompatibilityErrorResponse,
) -> AppResult<VersionCompatibilityCheckResult> {
    let compatibility =
        parsed
            .compatibility
            .unwrap_or_else(|| VersionCompatibilityDecisionPayload {
                status: parsed
                    .status
                    .unwrap_or(smg_enrollment::VersionCompatibilityStatus::Blocked),
                minimum_version: parsed
                    .minimum_version
                    .unwrap_or_else(|| "unknown".to_string()),
                your_version: parsed.your_version.unwrap_or_else(|| "unknown".to_string()),
                message: parsed.message.unwrap_or_default(),
                upgrade_deadline: parsed.upgrade_deadline,
            });
    let compatibility_notice = compatibility.into_notice().ok_or_else(|| {
        AppError::Repository("SMG version compatibility error did not include a notice".to_string())
    })?;

    Ok(VersionCompatibilityCheckResult {
        compatibility_notice: Some(compatibility_notice),
        update_notice: parsed
            .update
            .and_then(VersionCompatibilityUpdatePayload::into_notice),
    })
}

fn compatibility_poll_phase(instance_id: &str) -> Duration {
    let digest = scryer_application::blake3_identity_hex(
        scryer_application::HashDomain::GatewayCompatibilityPollPhase,
        instance_id,
    );
    let offset_secs = u64::from_str_radix(&digest[..16], 16).unwrap_or_default()
        % METADATA_GATEWAY_COMPATIBILITY_POLL_INTERVAL.as_secs();
    Duration::from_secs(offset_secs)
}

fn next_version_compatibility_poll_delay_at(
    now: SystemTime,
    phase: Duration,
    minimum_delay: Duration,
) -> Duration {
    let now_secs = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let interval_secs = METADATA_GATEWAY_COMPATIBILITY_POLL_INTERVAL.as_secs();
    let phase_secs = phase.as_secs() % interval_secs;

    let mut next_slot = (now_secs / interval_secs) * interval_secs + phase_secs;
    if next_slot <= now_secs {
        next_slot = next_slot.saturating_add(interval_secs);
    }

    let earliest = now_secs.saturating_add(minimum_delay.as_secs());
    if next_slot < earliest {
        let delta = earliest - next_slot;
        let skips = delta.div_ceil(interval_secs);
        next_slot = next_slot.saturating_add(skips * interval_secs);
    }

    Duration::from_secs(next_slot.saturating_sub(now_secs))
}

pub struct MetadataGatewayClient {
    http: Client,
    outbound_http: OutboundHttpClient,
    endpoint: String,
    registration_url: String,
    enrollment_config: SmgEnrollmentConfig,
    enrollment_store: Option<Arc<dyn SettingsRepository>>,
    mtls_state: tokio::sync::RwLock<MtlsState>,
    last_reenrollment: tokio::sync::Mutex<Option<Instant>>,
    pq_rotation: tokio::sync::Mutex<()>,
    compatibility_refresh: tokio::sync::Mutex<()>,
    clock_skew_notice: tokio::sync::Mutex<Option<bool>>,
    version_incompatible: tokio::sync::Mutex<Option<smg_enrollment::VersionIncompatible>>,
    search_hash: String,
    search_rich_hash: String,
    search_multi_hash: String,
    movie_hash: String,
    titles_hash: String,
    resolve_titles_hash: String,
    search_titles_hash: String,
    search_titles_multi_hash: String,
    discover_public_feed_hash: String,
    title_recommendations_hash: String,
    title_panel_hash: String,
    title_trailers_hash: String,
    title_watch_providers_hash: String,
    submit_discovery_context_snapshot_hash: String,
    library_graph_hash: String,
    discovery_context_snapshot_status_hash: String,
    discovery_context_snapshot_page_hash: String,
    discovery_context_changes_hash: String,
    acknowledge_discovery_context_snapshot_hash: String,
    apq_cache: RwLock<ApqCache>,
    /// The pace of requests to a public gateway host. `None` for a loopback or
    /// local stand-in, which keeps the pace of its own kind of host.
    host_rps: Option<HostRpsProfile>,
    /// First wait before title searches the gateway could not finish are asked
    /// again; it doubles from there.
    title_batch_retry_base_delay: Duration,
}

/// The pace for a gateway endpoint, never faster than the default an operator
/// set for public hosts.
fn gateway_host_rps(endpoint: &str) -> Option<HostRpsProfile> {
    let url = reqwest::Url::parse(endpoint).ok()?;
    let host = scryer_outbound_http::host_key_from_url(&url)?;
    let public_default = scryer_outbound_http::public_host_rps_default(&host)?;
    Some(HostRpsProfile::limited(
        public_default
            .requests_per_second
            .min(METADATA_GATEWAY_HOST_RPS),
        METADATA_GATEWAY_HOST_RPS_BURST,
    ))
}

impl MetadataGatewayClient {
    pub fn new_with_enrollment_store(
        endpoint: String,
        enrollment_store: Arc<dyn SettingsRepository>,
        enrollment_config: SmgEnrollmentConfig,
    ) -> Self {
        let search_hash = apq_hash(graphql_docs::SEARCH_TVDB_QUERY);
        let search_rich_hash = apq_hash(graphql_docs::SEARCH_TVDB_RICH_QUERY);
        let search_multi_hash = apq_hash(graphql_docs::SEARCH_TVDB_MULTI_QUERY);
        let movie_hash = apq_hash(graphql_docs::GET_MOVIE_QUERY);
        let titles_hash = apq_hash(graphql_docs::TITLES_QUERY);
        let resolve_titles_hash = apq_hash(graphql_docs::RESOLVE_TITLES_QUERY);
        let search_titles_hash = apq_hash(graphql_docs::SEARCH_TITLES_QUERY);
        let search_titles_multi_hash = apq_hash(graphql_docs::SEARCH_TITLES_MULTI_QUERY);
        let discover_public_feed_hash = apq_hash(graphql_docs::DISCOVER_PUBLIC_FEED_QUERY);
        let title_recommendations_hash = apq_hash(graphql_docs::TITLE_RECOMMENDATIONS_QUERY);
        let title_panel_hash = apq_hash(graphql_docs::TITLE_PANEL_QUERY);
        let title_trailers_hash = apq_hash(graphql_docs::TITLE_TRAILERS_QUERY);
        let title_watch_providers_hash = apq_hash(graphql_docs::TITLE_WATCH_PROVIDERS_QUERY);
        let submit_discovery_context_snapshot_hash =
            apq_hash(graphql_docs::SUBMIT_DISCOVERY_CONTEXT_SNAPSHOT_QUERY);
        let library_graph_hash = apq_hash(graphql_docs::LIBRARY_GRAPH_QUERY);
        let discovery_context_snapshot_status_hash =
            apq_hash(graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_STATUS_QUERY);
        let discovery_context_snapshot_page_hash =
            apq_hash(graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY);
        let discovery_context_changes_hash =
            apq_hash(graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY);
        let acknowledge_discovery_context_snapshot_hash =
            apq_hash(graphql_docs::ACKNOWLEDGE_DISCOVERY_CONTEXT_SNAPSHOT_QUERY);

        // Derive registration URL from GraphQL endpoint
        let registration_url = if endpoint.ends_with("/graphql") {
            format!(
                "{}/api/register",
                &endpoint[..endpoint.len() - "/graphql".len()]
            )
        } else {
            format!("{}/api/register", endpoint.trim_end_matches('/'))
        };

        debug!(
            endpoint = %endpoint,
            has_registration_secret = enrollment_config.registration_secret.is_some(),
            %search_hash,
            %search_rich_hash,
            %search_multi_hash,
            %movie_hash,
            %title_recommendations_hash,
            %submit_discovery_context_snapshot_hash,
            %library_graph_hash,
            %discovery_context_snapshot_status_hash,
            %discovery_context_snapshot_page_hash,
            %discovery_context_changes_hash,
            %acknowledge_discovery_context_snapshot_hash,
            "metadata gateway client initialized (APQ enabled)"
        );

        let http = smg_reqwest_client();

        Self {
            host_rps: gateway_host_rps(&endpoint),
            title_batch_retry_base_delay: METADATA_GATEWAY_TRANSIENT_BASE_DELAY,
            outbound_http: smg_outbound_http_client(),
            http,
            endpoint,
            registration_url,
            enrollment_config,
            last_reenrollment: tokio::sync::Mutex::new(None),
            pq_rotation: tokio::sync::Mutex::new(()),
            compatibility_refresh: tokio::sync::Mutex::new(()),
            clock_skew_notice: tokio::sync::Mutex::new(None),
            version_incompatible: tokio::sync::Mutex::new(None),
            enrollment_store: Some(enrollment_store),
            mtls_state: tokio::sync::RwLock::new(MtlsState::NotAttempted),
            search_hash,
            search_rich_hash,
            search_multi_hash,
            movie_hash,
            titles_hash,
            resolve_titles_hash,
            search_titles_hash,
            search_titles_multi_hash,
            discover_public_feed_hash,
            title_recommendations_hash,
            title_panel_hash,
            title_trailers_hash,
            title_watch_providers_hash,
            submit_discovery_context_snapshot_hash,
            library_graph_hash,
            discovery_context_snapshot_status_hash,
            discovery_context_snapshot_page_hash,
            discovery_context_changes_hash,
            acknowledge_discovery_context_snapshot_hash,
            apq_cache: RwLock::new(ApqCache::new()),
        }
    }

    pub fn new_without_enrollment_store(
        endpoint: String,
        enrollment_config: SmgEnrollmentConfig,
    ) -> Self {
        if enrollment_config.registration_secret.is_some() {
            warn!(
                "SMG enrollment is not available for this datastore engine in the PostgreSQL blank-install slice"
            );
        }

        let search_hash = apq_hash(graphql_docs::SEARCH_TVDB_QUERY);
        let search_rich_hash = apq_hash(graphql_docs::SEARCH_TVDB_RICH_QUERY);
        let search_multi_hash = apq_hash(graphql_docs::SEARCH_TVDB_MULTI_QUERY);
        let movie_hash = apq_hash(graphql_docs::GET_MOVIE_QUERY);
        let titles_hash = apq_hash(graphql_docs::TITLES_QUERY);
        let resolve_titles_hash = apq_hash(graphql_docs::RESOLVE_TITLES_QUERY);
        let search_titles_hash = apq_hash(graphql_docs::SEARCH_TITLES_QUERY);
        let search_titles_multi_hash = apq_hash(graphql_docs::SEARCH_TITLES_MULTI_QUERY);
        let discover_public_feed_hash = apq_hash(graphql_docs::DISCOVER_PUBLIC_FEED_QUERY);
        let title_recommendations_hash = apq_hash(graphql_docs::TITLE_RECOMMENDATIONS_QUERY);
        let title_panel_hash = apq_hash(graphql_docs::TITLE_PANEL_QUERY);
        let title_trailers_hash = apq_hash(graphql_docs::TITLE_TRAILERS_QUERY);
        let title_watch_providers_hash = apq_hash(graphql_docs::TITLE_WATCH_PROVIDERS_QUERY);
        let submit_discovery_context_snapshot_hash =
            apq_hash(graphql_docs::SUBMIT_DISCOVERY_CONTEXT_SNAPSHOT_QUERY);
        let library_graph_hash = apq_hash(graphql_docs::LIBRARY_GRAPH_QUERY);
        let discovery_context_snapshot_status_hash =
            apq_hash(graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_STATUS_QUERY);
        let discovery_context_snapshot_page_hash =
            apq_hash(graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY);
        let discovery_context_changes_hash =
            apq_hash(graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY);
        let acknowledge_discovery_context_snapshot_hash =
            apq_hash(graphql_docs::ACKNOWLEDGE_DISCOVERY_CONTEXT_SNAPSHOT_QUERY);
        let registration_url = if endpoint.ends_with("/graphql") {
            format!(
                "{}/api/register",
                &endpoint[..endpoint.len() - "/graphql".len()]
            )
        } else {
            format!("{}/api/register", endpoint.trim_end_matches('/'))
        };
        let http = smg_reqwest_client();

        Self {
            host_rps: gateway_host_rps(&endpoint),
            title_batch_retry_base_delay: METADATA_GATEWAY_TRANSIENT_BASE_DELAY,
            outbound_http: smg_outbound_http_client(),
            http,
            endpoint,
            registration_url,
            enrollment_config,
            last_reenrollment: tokio::sync::Mutex::new(None),
            pq_rotation: tokio::sync::Mutex::new(()),
            compatibility_refresh: tokio::sync::Mutex::new(()),
            clock_skew_notice: tokio::sync::Mutex::new(None),
            version_incompatible: tokio::sync::Mutex::new(None),
            enrollment_store: None,
            mtls_state: tokio::sync::RwLock::new(MtlsState::NotAttempted),
            search_hash,
            search_rich_hash,
            search_multi_hash,
            movie_hash,
            titles_hash,
            resolve_titles_hash,
            search_titles_hash,
            search_titles_multi_hash,
            discover_public_feed_hash,
            title_recommendations_hash,
            title_panel_hash,
            title_trailers_hash,
            title_watch_providers_hash,
            submit_discovery_context_snapshot_hash,
            library_graph_hash,
            discovery_context_snapshot_status_hash,
            discovery_context_snapshot_page_hash,
            discovery_context_changes_hash,
            acknowledge_discovery_context_snapshot_hash,
            apq_cache: RwLock::new(ApqCache::new()),
        }
    }

    /// Get the mTLS HTTP client and optional signing materials, enrolling lazily on first call.
    ///
    /// If no registration secret is configured, returns the plain HTTP client with no auth.
    /// If enrollment fails, returns an error with exponential backoff on retries.
    async fn get_http_client(&self) -> AppResult<(Client, Option<InstanceAuth>)> {
        let secret = match &self.enrollment_config.registration_secret {
            Some(s) => s,
            None => return Ok((self.http.clone(), None)),
        };

        // Fast path: check current state under read lock
        {
            let guard = self.mtls_state.read().await;
            match &*guard {
                MtlsState::Enrolled { client, auth } => {
                    return Ok((client.clone(), Some(auth.clone())));
                }
                MtlsState::Failed { retry_after, .. } if Instant::now() < *retry_after => {
                    return Err(AppError::Repository(
                        "SMG instance auth enrollment pending retry (backoff)".into(),
                    ));
                }
                _ => {}
            }
        }

        // Slow path: need to attempt enrollment
        let mut guard = self.mtls_state.write().await;
        // Double-check after acquiring write lock
        match &*guard {
            MtlsState::Enrolled { client, auth } => {
                return Ok((client.clone(), Some(auth.clone())));
            }
            MtlsState::Failed { retry_after, .. } if Instant::now() < *retry_after => {
                return Err(AppError::Repository(
                    "SMG instance auth enrollment pending retry (backoff)".into(),
                ));
            }
            _ => {}
        }

        let attempts = match &*guard {
            MtlsState::Failed { attempts, .. } => *attempts,
            _ => 0,
        };

        match self.try_build_mtls_client(secret).await {
            Ok((client, auth)) => {
                info!(
                    "SMG instance auth enrollment successful, using instance authentication for metadata requests"
                );
                let result = (client.clone(), Some(auth.clone()));
                *guard = MtlsState::Enrolled { client, auth };
                Ok(result)
            }
            Err(e) => {
                let next_attempts = attempts + 1;
                let retry_after = enrollment_retry_delay(&e, attempts);
                warn!(
                    error = %e,
                    attempt = next_attempts,
                    retry_in_secs = retry_after.as_secs(),
                    "SMG instance auth enrollment failed"
                );
                *guard = MtlsState::Failed {
                    retry_after: Instant::now() + retry_after,
                    attempts: next_attempts,
                };
                Err(AppError::Repository(format!(
                    "SMG instance auth enrollment failed: {e}"
                )))
            }
        }
    }

    async fn try_build_mtls_client(
        &self,
        registration_secret: &str,
    ) -> Result<(Client, InstanceAuth), smg_enrollment::EnrollmentError> {
        let db = self.enrollment_store.as_ref().ok_or_else(|| {
            smg_enrollment::EnrollmentError::Other(
                "SMG enrollment persistence is not implemented for this datastore engine"
                    .to_string(),
            )
        })?;
        let state = match smg_enrollment::ensure_enrolled(
            &**db,
            &self.registration_url,
            registration_secret,
        )
        .await
        {
            Ok(state) => state,
            Err(error) => {
                if let smg_enrollment::EnrollmentError::VersionIncompatible(ref incompatibility) =
                    error
                {
                    self.remember_enrollment_version_incompatible(incompatibility)
                        .await;
                }
                return Err(error);
            }
        };

        if let (Some(seed_b64), Some(key_id)) =
            (state.pq_seed_b64.as_ref(), state.pq_key_id.as_ref())
        {
            return Ok((
                self.http.clone(),
                InstanceAuth::Pq {
                    instance_id: Arc::new(state.instance_id.clone()),
                    seed_b64: Arc::new(seed_b64.clone()),
                    key_id: Arc::new(key_id.clone()),
                    enrollment_generation: state.pq_enrollment_generation,
                },
            ));
        }
        Err(smg_enrollment::EnrollmentError::Other(
            "SMG enrollment completed without PQ request-signing state".to_string(),
        ))
    }

    /// Invalidate cached enrollment after a cert rejection (401) from SMG.
    /// Clears SQLite cache and resets state so the next request triggers fresh enrollment.
    /// Returns `true` if invalidation happened, `false` if still within cooldown.
    async fn invalidate_enrollment(&self) -> bool {
        let mut last = self.last_reenrollment.lock().await;
        if let Some(prev) = *last
            && prev.elapsed() < REENROLLMENT_COOLDOWN
        {
            debug!(
                cooldown_remaining_secs = (REENROLLMENT_COOLDOWN - prev.elapsed()).as_secs(),
                "skipping re-enrollment (cooldown active)"
            );
            return false;
        }
        *last = Some(Instant::now());
        drop(last);

        warn!("SMG rejected instance auth — clearing cached enrollment for re-registration");
        if let Some(db) = self.enrollment_store.as_ref() {
            if let Err(e) = smg_enrollment::clear_enrollment_cache(&**db).await {
                warn!(error = %e, "failed to clear enrollment cache from SQLite");
            }
        } else {
            warn!(
                "SMG enrollment cache clear skipped because this datastore engine has no enrollment store"
            );
        }
        let mut guard = self.mtls_state.write().await;
        *guard = MtlsState::NotAttempted;
        true
    }

    async fn store_version_compatibility_state(
        &self,
        notice: Option<smg_enrollment::VersionIncompatible>,
        update_notice: Option<SmgScryerUpdateNotice>,
    ) -> AppResult<()> {
        let db = self.enrollment_store.as_ref().ok_or_else(|| {
            AppError::Repository(
                "SMG compatibility notice persistence is not implemented for this datastore engine"
                    .to_string(),
            )
        })?;
        smg_enrollment::persist_version_compatibility_notice(&**db, notice.as_ref())
            .await
            .map_err(AppError::Repository)?;
        smg_enrollment::persist_scryer_update_notice(&**db, update_notice.as_ref())
            .await
            .map_err(AppError::Repository)?;
        *self.version_incompatible.lock().await = notice;
        Ok(())
    }

    async fn remember_enrollment_version_incompatible(
        &self,
        incompatibility: &smg_enrollment::VersionIncompatible,
    ) {
        if let Some(db) = self.enrollment_store.as_ref()
            && let Err(error) =
                smg_enrollment::persist_version_compatibility_notice(&**db, Some(incompatibility))
                    .await
        {
            warn!(
                error = %error,
                "failed to persist SMG version compatibility notice from enrollment"
            );
        }
        if let Ok(mut guard) = self.version_incompatible.try_lock() {
            *guard = Some(incompatibility.clone());
        }
    }

    /// Eagerly trigger enrollment in a background task so the mTLS client is ready before
    /// the first real metadata query arrives. Call this once after construction; it is
    /// safe to call concurrently with any other method.
    pub async fn warm_enrollment(&self) -> Option<smg_enrollment::VersionIncompatible> {
        let _ = self.get_http_client().await;
        if self.compatibility_polling_enabled()
            && let Err(error) = self.refresh_version_compatibility(false).await
        {
            warn!(error = %error, "SMG version compatibility warmup failed");
        }
        self.version_incompatible.lock().await.clone()
    }

    pub fn compatibility_polling_enabled(&self) -> bool {
        self.enrollment_config.registration_secret.is_some()
    }

    pub async fn version_compatibility_poll_phase(&self) -> AppResult<Duration> {
        let db = self.enrollment_store.as_ref().ok_or_else(|| {
            AppError::Repository(
                "SMG compatibility polling is not implemented for this datastore engine"
                    .to_string(),
            )
        })?;
        let instance_id = smg_enrollment::ensure_instance_id(&**db)
            .await
            .map_err(AppError::Repository)?;
        Ok(compatibility_poll_phase(&instance_id))
    }

    pub fn next_version_compatibility_poll_delay(
        phase: Duration,
        minimum_delay: Duration,
    ) -> Duration {
        next_version_compatibility_poll_delay_at(SystemTime::now(), phase, minimum_delay)
    }

    pub fn version_compatibility_startup_guard() -> Duration {
        METADATA_GATEWAY_COMPATIBILITY_STARTUP_GUARD
    }

    pub async fn refresh_version_compatibility(
        &self,
        skip_if_busy: bool,
    ) -> AppResult<Option<smg_enrollment::VersionIncompatible>> {
        let _guard = if skip_if_busy {
            match self.compatibility_refresh.try_lock() {
                Ok(guard) => guard,
                Err(_) => return Ok(None),
            }
        } else {
            self.compatibility_refresh.lock().await
        };

        if !self.compatibility_polling_enabled() {
            return Ok(None);
        }

        let url = smg_enrollment::derive_registration_endpoint(
            &self.registration_url,
            METADATA_GATEWAY_VERSION_COMPATIBILITY_PATH,
        )
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let body_bytes = scryer_codec::json::to_vec(&VersionCompatibilityRequest {
            version: SCRYER_RUNTIME_VERSION,
        })
        .map_err(|error| AppError::Repository(format!("failed to serialize payload: {error}")))?;
        let endpoint_url = reqwest::Url::parse(&url)
            .map_err(|error| AppError::Repository(format!("invalid compatibility URL: {error}")))?;

        let mut retried_after_reenrollment = false;
        loop {
            let (client, auth) = self.get_http_client().await?;
            let build_req = || {
                let client = client.clone();
                let auth = auth.clone();
                let url = url.clone();
                let body_bytes: &[u8] = &body_bytes;
                let endpoint_url = endpoint_url.clone();
                async move {
                    let mut req = client
                        .post(url)
                        .header(reqwest::header::CONTENT_TYPE, "application/json")
                        .body(body_bytes.to_vec());
                    if let Some(ref auth) = auth {
                        req = apply_instance_auth_headers(
                            req,
                            auth,
                            reqwest::Method::POST.as_str(),
                            &endpoint_url,
                            body_bytes,
                        )
                        .await?;
                    }
                    Ok(req)
                }
            };

            let response = self
                .send_request_with_retry(build_req, "SMG version compatibility check")
                .await?;
            self.reconcile_pq_enrollment_generation(auth.as_ref(), response.headers())
                .await;

            let status = response.status();
            if status == reqwest::StatusCode::UNAUTHORIZED
                && !retried_after_reenrollment
                && self.enrollment_config.registration_secret.is_some()
            {
                let preview = read_response_body_preview(
                    response,
                    "SMG version compatibility response read failed",
                )
                .await?;
                retried_after_reenrollment = true;
                if !self.invalidate_enrollment().await {
                    warn!(
                        status = %status,
                        body_preview = %preview.escaped_text(),
                        body_preview_bytes = preview.preview_bytes,
                        content_length = ?preview.content_length,
                        content_type = ?preview.content_type,
                        body_truncated = preview.truncated,
                        "SMG version compatibility auth rejected during re-enrollment cooldown"
                    );
                    return Err(AppError::Repository(format!(
                        "SMG version compatibility check auth rejected ({status}), re-enrollment on cooldown"
                    )));
                }
                info!("retrying SMG version compatibility check after re-enrollment");
                continue;
            }

            if status.is_success() {
                let check = scryer_outbound_http::read_body_with(
                    response,
                    METADATA_GATEWAY_VERSION_CHECK_MAX_BYTES,
                    parse_version_compatibility_success,
                )
                .await
                .map_err(|error| {
                    AppError::Repository(format!(
                        "SMG version compatibility response read failed: {error}"
                    ))
                })??;
                self.store_version_compatibility_state(
                    check.compatibility_notice.clone(),
                    check.update_notice,
                )
                .await?;
                return Ok(check.compatibility_notice);
            }

            if status == reqwest::StatusCode::UNPROCESSABLE_ENTITY {
                let preview = read_response_body_preview(
                    response,
                    "SMG version compatibility response read failed",
                )
                .await?;
                let incompatible = if preview.truncated {
                    None
                } else {
                    parse_version_compatibility_incompatible(preview.text.as_bytes())
                };
                let Some(check) = incompatible else {
                    warn!(
                        status = %status,
                        body_preview = %preview.escaped_text(),
                        body_preview_bytes = preview.preview_bytes,
                        content_length = ?preview.content_length,
                        content_type = ?preview.content_type,
                        body_truncated = preview.truncated,
                        "SMG version compatibility check returned unexpected response"
                    );
                    return Err(AppError::Repository(format!(
                        "SMG version compatibility check failed (HTTP {status})"
                    )));
                };
                let check = check?;
                self.store_version_compatibility_state(
                    check.compatibility_notice.clone(),
                    check.update_notice,
                )
                .await?;
                return Ok(check.compatibility_notice);
            }

            let error = smg_enrollment::registration_response_error(
                response,
                "SMG version compatibility check",
            )
            .await;
            match error {
                smg_enrollment::EnrollmentError::VersionIncompatible(incompatibility) => {
                    self.store_version_compatibility_state(Some(incompatibility.clone()), None)
                        .await?;
                    return Ok(Some(incompatibility));
                }
                smg_enrollment::EnrollmentError::RateLimited(rate_limited) => {
                    return Err(AppError::Repository(format!(
                        "SMG version compatibility check rate limited: {}",
                        rate_limited.message
                    )));
                }
                smg_enrollment::EnrollmentError::Other(message) => {
                    return Err(AppError::Repository(message));
                }
            }
        }
    }

    /// Execute a GraphQL query using APQ (Automatic Persisted Queries).
    ///
    /// 1. Send GET with hash only (no query body) — cache-friendly.
    ///    Sends `If-None-Match` if we have a cached ETag; on 304 returns cached body.
    /// 2. If the server returns `PersistedQueryNotFound`, POST with full query + hash to register.
    /// 3. Subsequent GETs for the same hash will hit Cloudflare edge cache.
    async fn execute_graphql_apq<T: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        operation_name: &'static str,
        query: &str,
        hash: &str,
        variables: &(impl Serialize + Sync),
    ) -> AppResult<T> {
        let extensions = PersistedQueryExtensions::new(hash);

        // The variables text keys the local ETag cache and, with the
        // extensions text, forms the GET URL the edge caches by.
        let variables_str = apq_key_text(variables)
            .map_err(|e| AppError::Repository(format!("failed to serialize variables: {e}")))?;
        let extensions_str = apq_key_text(&extensions)
            .map_err(|e| AppError::Repository(format!("failed to serialize extensions: {e}")))?;

        let cache_key = apq_cache_key(operation_name, hash, &variables_str);

        // Check for a cached ETag to send If-None-Match
        let cached_etag = self
            .apq_cache
            .read()
            .unwrap()
            .get(&cache_key)
            .map(|e| e.etag.clone());

        debug!(endpoint = %self.endpoint, operation_name, hash, has_etag = cached_etag.is_some(), "APQ GET request");

        let (client, auth) = self.get_http_client().await?;

        // Build URL with query params so the GET request target is complete before signing.
        let mut url = reqwest::Url::parse(&self.endpoint)
            .map_err(|e| AppError::Repository(format!("invalid endpoint URL: {e}")))?;
        url.query_pairs_mut()
            .append_pair("operationName", operation_name)
            .append_pair("extensions", &extensions_str)
            .append_pair("variables", &variables_str);

        // Keep encoded request targets within common proxy limits as well as
        // the HTTP client's URI limit. Large batches use the same signed APQ POST.
        if url.as_str().len() > 8 * 1024 {
            return self
                .execute_graphql_apq_register(operation_name, query, &extensions, variables)
                .await;
        }

        let get_result = self
            .send_request_with_retry(
                || {
                    let client = client.clone();
                    let cached_etag = cached_etag.clone();
                    let auth = auth.clone();
                    let url = url.clone();
                    async move {
                        let mut req = client.get(url.clone());
                        if let Some(ref etag) = cached_etag {
                            req = req.header(reqwest::header::IF_NONE_MATCH, etag);
                        }
                        if let Some(ref auth) = auth {
                            req = apply_instance_auth_headers(
                                req,
                                auth,
                                reqwest::Method::GET.as_str(),
                                &url,
                                &[],
                            )
                            .await?;
                        }
                        Ok(req)
                    }
                },
                "metadata gateway APQ GET",
            )
            .await;

        match get_result {
            Ok(resp) if resp.status() == reqwest::StatusCode::NOT_MODIFIED => {
                self.reconcile_pq_enrollment_generation(auth.as_ref(), resp.headers())
                    .await;
                // 304: serve from our local cache
                let body = self
                    .apq_cache
                    .read()
                    .unwrap()
                    .get(&cache_key)
                    .map(|e| Arc::clone(&e.body))
                    .ok_or_else(|| AppError::Repository("APQ 304 but no cached body".into()))?;
                debug!(hash, "APQ 304 — serving from ETag cache");
                let parsed: GraphqlResponse<T> = scryer_outbound_http::decode_json_body(body)
                    .await
                    .map_err(|e| AppError::Repository(format!("APQ cache: invalid JSON: {e}")))?;
                parsed
                    .data
                    .ok_or_else(|| AppError::Repository("APQ cache: empty data".into()))
            }
            Ok(resp) if resp.status().is_success() => {
                self.reconcile_pq_enrollment_generation(auth.as_ref(), resp.headers())
                    .await;
                let etag = resp
                    .headers()
                    .get(reqwest::header::ETAG)
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string());
                let raw = Arc::new(
                    Self::read_graphql_body(resp, METADATA_GATEWAY_RESPONSE_MAX_BYTES).await?,
                );

                let parsed: GraphqlResponse<T> =
                    scryer_outbound_http::decode_json_body(Arc::clone(&raw))
                        .await
                        .map_err(|e| AppError::Repository(format!("APQ GET: invalid JSON: {e}")))?;

                // Check for PersistedQueryNotFound before caching
                if let Some(ref errors) = parsed.errors {
                    let is_not_found = errors
                        .iter()
                        .any(|e| e.code() == Some(GraphqlErrorCode::PersistedQueryNotFound));
                    if is_not_found {
                        debug!(hash, "APQ cache miss, registering via POST");
                        return self
                            .execute_graphql_apq_register(
                                operation_name,
                                query,
                                &extensions,
                                variables,
                            )
                            .await;
                    }
                    let msg = errors
                        .first()
                        .map(|e| e.message.as_str())
                        .unwrap_or("metadata gateway returned errors");
                    return Err(AppError::Repository(msg.to_string()));
                }

                // Store ETag + body for future conditional requests (evicts oldest beyond 1000)
                if let Some(etag) = etag {
                    self.apq_cache
                        .write()
                        .unwrap()
                        .insert(cache_key, ApqCacheEntry { etag, body: raw });
                }

                parsed
                    .data
                    .ok_or_else(|| AppError::Repository("APQ GET: empty data".into()))
            }
            Ok(resp) if resp.status() == reqwest::StatusCode::UNAUTHORIZED => {
                // Cert rejection — invalidate before falling through to POST retry
                // (execute_graphql will handle the actual re-enrollment + retry)
                self.invalidate_enrollment().await;
                self.execute_graphql_apq_register(operation_name, query, &extensions, variables)
                    .await
            }
            Ok(resp) if resp.status() == reqwest::StatusCode::METHOD_NOT_ALLOWED => {
                let preview =
                    read_response_body_preview(resp, "APQ GET response read failed").await?;
                debug!(
                    hash,
                    body_preview = %preview.escaped_text(),
                    "APQ GET not allowed, retrying via POST"
                );
                self.execute_graphql_apq_register(operation_name, query, &extensions, variables)
                    .await
            }
            Ok(resp) => {
                let status = resp.status();
                let preview =
                    read_response_body_preview(resp, "APQ GET response read failed").await?;
                warn!(
                    status = %status,
                    hash,
                    body_preview = %preview.escaped_text(),
                    body_preview_bytes = preview.preview_bytes,
                    content_length = ?preview.content_length,
                    content_type = ?preview.content_type,
                    body_truncated = preview.truncated,
                    "APQ GET failed"
                );
                Err(AppError::Repository(format!(
                    "metadata gateway request failed ({status}): {}",
                    preview.escaped_text()
                )))
            }
            Err(error) => {
                debug!(error = %error, hash, "APQ GET request failed");
                Err(error)
            }
        }
    }

    /// POST with full query + extensions to register the hash, then return the result.
    async fn execute_graphql_apq_register<T: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        operation_name: &'static str,
        query: &str,
        extensions: &PersistedQueryExtensions<'_>,
        variables: &(impl Serialize + Sync),
    ) -> AppResult<T> {
        self.execute_graphql(&GraphqlRequest {
            operation_name: Some(operation_name),
            query,
            variables,
            extensions: Some(extensions),
        })
        .await
    }

    async fn execute_graphql_apq_post<T: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        operation_name: &'static str,
        query: &str,
        hash: &str,
        variables: &(impl Serialize + Sync),
    ) -> AppResult<T> {
        let extensions = PersistedQueryExtensions::new(hash);
        self.execute_graphql_apq_register(operation_name, query, &extensions, variables)
            .await
    }

    async fn execute_authenticated_graphql_apq_post<
        T: serde::de::DeserializeOwned + Send + 'static,
    >(
        &self,
        operation_name: &'static str,
        query: &str,
        hash: &str,
        variables: &(impl Serialize + Sync),
    ) -> AppResult<T> {
        if self.enrollment_config.registration_secret.is_none() {
            return Err(AppError::Repository(
                "metadata gateway discovery requests require configured instance auth enrollment"
                    .to_string(),
            ));
        }
        self.execute_graphql_apq_post(operation_name, query, hash, variables)
            .await
    }

    async fn execute_graphql<T: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        payload: &(impl Serialize + Sync + ?Sized),
    ) -> AppResult<T> {
        self.execute_graphql_with_response_limit(payload, METADATA_GATEWAY_RESPONSE_MAX_BYTES)
            .await
    }

    async fn execute_graphql_with_response_limit<
        T: serde::de::DeserializeOwned + Send + 'static,
    >(
        &self,
        payload: &(impl Serialize + Sync + ?Sized),
        response_limit: usize,
    ) -> AppResult<T> {
        // Encoded once; a retry after re-enrollment sends the same bytes.
        let body = scryer_codec::json::to_vec(payload)
            .map_err(|e| AppError::Repository(format!("failed to serialize payload: {e}")))?;
        debug!(endpoint = %self.endpoint, "sending metadata gateway request");
        let response = self.send_with_retry(&body).await?;

        let status = response.status();

        // On instance-auth rejection, invalidate enrollment and retry once with fresh creds.
        if status == reqwest::StatusCode::UNAUTHORIZED
            && self.enrollment_config.registration_secret.is_some()
        {
            let preview = read_response_body_preview(
                response,
                "metadata gateway auth rejection response read failed",
            )
            .await?;
            if !self.invalidate_enrollment().await {
                warn!(
                    status = %status,
                    body_preview = %preview.escaped_text(),
                    body_preview_bytes = preview.preview_bytes,
                    content_length = ?preview.content_length,
                    content_type = ?preview.content_type,
                    body_truncated = preview.truncated,
                    "metadata gateway instance auth rejected during re-enrollment cooldown"
                );
                return Err(AppError::Repository(format!(
                    "metadata gateway instance auth rejected ({status}), re-enrollment on cooldown"
                )));
            }
            info!("retrying metadata request after re-enrollment");
            let retry_resp = self.send_with_retry(&body).await?;
            let retry_status = retry_resp.status();
            if !retry_status.is_success() {
                let preview = read_response_body_preview(
                    retry_resp,
                    "metadata gateway retry response read failed",
                )
                .await?;
                warn!(
                    status = %retry_status,
                    body_preview = %preview.escaped_text(),
                    body_preview_bytes = preview.preview_bytes,
                    content_length = ?preview.content_length,
                    content_type = ?preview.content_type,
                    body_truncated = preview.truncated,
                    "metadata gateway request failed after re-enrollment"
                );
                return Err(AppError::Repository(format!(
                    "metadata gateway request failed ({retry_status}): {}",
                    preview.escaped_text()
                )));
            }
            let retry_body = Self::read_graphql_body(retry_resp, response_limit).await?;
            return self.parse_graphql_response(retry_body).await;
        }

        if !status.is_success() {
            let preview =
                read_response_body_preview(response, "metadata gateway response read failed")
                    .await?;
            warn!(
                status = %status,
                body_preview = %preview.escaped_text(),
                body_preview_bytes = preview.preview_bytes,
                content_length = ?preview.content_length,
                content_type = ?preview.content_type,
                body_truncated = preview.truncated,
                "metadata gateway request failed"
            );
            return Err(AppError::Repository(format!(
                "metadata gateway request failed ({status}): {}",
                preview.escaped_text()
            )));
        }

        let body = Self::read_graphql_body(response, response_limit).await?;

        debug!(status = %status, body_len = body.len(), "metadata gateway response");

        self.parse_graphql_response(body).await
    }

    /// Reads one gateway answer within `limit` bytes.
    async fn read_graphql_body(response: reqwest::Response, limit: usize) -> AppResult<Vec<u8>> {
        scryer_outbound_http::read_body_bounded(response, limit)
            .await
            .map_err(Self::graphql_body_error)
    }

    fn graphql_body_error(error: scryer_outbound_http::BoundedBodyError) -> AppError {
        match error {
            scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
                AppError::Repository("metadata gateway response exceeds size limit".into())
            }
            scryer_outbound_http::BoundedBodyError::Read(error) => {
                AppError::Repository(error.to_string())
            }
        }
    }

    /// The `titles` flow shared by movies and series.
    ///
    /// Refs without an SMG title id are resolved first (`resolveTitles`, by
    /// provider id). A stored SMG id the gateway reports missing without a
    /// redirect is re-resolved once from the ref's provider ids, so a deleted
    /// SMG row does not park the title forever. `take` pulls the kind's items
    /// out of one `titles` answer, keyed by SMG title id.
    async fn fetch_titles_by_ref<T: Clone>(
        &self,
        refs: &[TitleRefInput],
        kind: TitleFetchKind,
        language: &str,
        release_date_region: &str,
        take: impl Fn(TitlesResult) -> Vec<(i64, T)>,
    ) -> AppResult<TitleRefFetch<T>> {
        let mut title_ids_by_ref = refs
            .iter()
            .map(|reference| reference.id)
            .collect::<Vec<_>>();
        let mut missing_ref_indexes = HashSet::new();
        let mut unresolved_reasons = HashMap::new();

        let unresolved_refs = refs
            .iter()
            .enumerate()
            .filter(|(_, reference)| reference.id.is_none())
            .map(|(index, reference)| (index, reference.query()))
            .collect::<Vec<_>>();
        if !unresolved_refs.is_empty() {
            self.apply_title_ref_resolutions(
                &unresolved_refs,
                kind.resolve_kind(),
                &mut title_ids_by_ref,
                &mut missing_ref_indexes,
                &mut unresolved_reasons,
            )
            .await?;
        }

        for (index, title_id) in title_ids_by_ref.iter().enumerate() {
            if title_id.is_none() {
                missing_ref_indexes.insert(index);
            }
        }

        let unique_title_ids = title_ids_by_ref
            .iter()
            .flatten()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let mut items_by_smg_id = HashMap::new();
        let mut redirects = Vec::new();
        let mut redirect_targets = HashMap::new();
        let mut missing_smg_ids = HashSet::new();

        self.fetch_title_chunks(
            &unique_title_ids,
            kind,
            language,
            release_date_region,
            &take,
            &mut items_by_smg_id,
            &mut redirects,
            &mut redirect_targets,
            &mut missing_smg_ids,
        )
        .await?;

        // A stored SMG id can disappear without a redirect. Keep redirect
        // handling above intact, but re-resolve a genuinely deleted id from
        // its stable provider identity instead of repeatedly parking it.
        let deleted_smg_refs = title_ids_by_ref
            .iter()
            .enumerate()
            .filter_map(|(index, title_id)| {
                let title_id = (*title_id)?;
                let reference = refs.get(index)?;
                (reference.id == Some(title_id)
                    && !redirect_targets.contains_key(&title_id)
                    && missing_smg_ids.contains(&title_id)
                    && reference.has_stable_provider_id())
                .then(|| {
                    (
                        index,
                        TitleRefQuery {
                            id: None,
                            external_ids: &reference.external_ids,
                        },
                    )
                })
            })
            .collect::<Vec<_>>();
        if !deleted_smg_refs.is_empty() {
            self.apply_title_ref_resolutions(
                &deleted_smg_refs,
                kind.resolve_kind(),
                &mut title_ids_by_ref,
                &mut missing_ref_indexes,
                &mut unresolved_reasons,
            )
            .await?;

            let refetched_title_ids = title_ids_by_ref
                .iter()
                .flatten()
                .copied()
                .filter(|title_id| !unique_title_ids.contains(title_id))
                .collect::<HashSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            self.fetch_title_chunks(
                &refetched_title_ids,
                kind,
                language,
                release_date_region,
                &take,
                &mut items_by_smg_id,
                &mut redirects,
                &mut redirect_targets,
                &mut missing_smg_ids,
            )
            .await?;
        }

        let mut found = Vec::new();
        for (index, title_id) in title_ids_by_ref.into_iter().enumerate() {
            let Some(title_id) = title_id else {
                continue;
            };
            let resolved_id = redirect_targets.get(&title_id).copied().unwrap_or(title_id);
            if missing_smg_ids.contains(&title_id) || missing_smg_ids.contains(&resolved_id) {
                missing_ref_indexes.insert(index);
                continue;
            }
            if items_by_smg_id.contains_key(&resolved_id) {
                found.push((index, resolved_id));
            } else {
                missing_ref_indexes.insert(index);
            }
        }
        // The last ref naming a title takes the decoded item; only refs that
        // share a title with a later one get a copy.
        let mut refs_left = HashMap::<i64, usize>::new();
        for (_, title_id) in &found {
            *refs_left.entry(*title_id).or_default() += 1;
        }
        let mut by_ref_index = HashMap::with_capacity(found.len());
        for (index, title_id) in found {
            let last = refs_left.get_mut(&title_id).is_some_and(|left| {
                *left = left.saturating_sub(1);
                *left == 0
            });
            let item = if last {
                items_by_smg_id.remove(&title_id)
            } else {
                items_by_smg_id.get(&title_id).cloned()
            };
            if let Some(item) = item {
                by_ref_index.insert(index, item);
            }
        }

        let mut missing_ref_indexes = missing_ref_indexes.into_iter().collect::<Vec<_>>();
        missing_ref_indexes.sort_unstable();
        Ok(TitleRefFetch {
            by_ref_index,
            redirects,
            missing_ref_indexes,
            unresolved_reasons,
        })
    }

    /// Resolve `(original_index, ref)` pairs and record each outcome against
    /// the original ref index.
    ///
    /// Refs that name a series only by anime ids are asked for in a request of
    /// their own that lets SMG create what is missing: nothing else would ever
    /// bring such a series into being. All other refs are only looked up.
    async fn apply_title_ref_resolutions(
        &self,
        pending: &[(usize, TitleRefQuery<'_>)],
        kind: TitleRefKind,
        title_ids_by_ref: &mut [Option<i64>],
        missing_ref_indexes: &mut HashSet<usize>,
        unresolved_reasons: &mut HashMap<usize, TitleResolutionReason>,
    ) -> AppResult<()> {
        let (creatable, known) = pending
            .iter()
            .copied()
            .partition::<Vec<_>, _>(|(_, reference)| reference.is_anime_creatable(kind));
        for (group, create_missing) in [(known, false), (creatable, true)] {
            if group.is_empty() {
                continue;
            }
            let inputs = group
                .iter()
                .map(|(_, reference)| *reference)
                .collect::<Vec<_>>();
            for resolution in self
                .resolve_title_ref_inputs(&inputs, kind, create_missing)
                .await?
            {
                let Some((original_index, _)) = group.get(resolution.ref_index) else {
                    continue;
                };
                if resolution.resolved {
                    title_ids_by_ref[*original_index] = resolution.smg_id;
                } else {
                    missing_ref_indexes.insert(*original_index);
                    unresolved_reasons.insert(*original_index, resolution.reason);
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn fetch_title_chunks<T>(
        &self,
        title_ids: &[i64],
        kind: TitleFetchKind,
        language: &str,
        release_date_region: &str,
        take: &impl Fn(TitlesResult) -> Vec<(i64, T)>,
        items_by_smg_id: &mut HashMap<i64, T>,
        redirects: &mut Vec<(i64, i64)>,
        redirect_targets: &mut HashMap<i64, i64>,
        missing_smg_ids: &mut HashSet<i64>,
    ) -> AppResult<()> {
        for ids in title_ids.chunks(METADATA_GATEWAY_MAX_TITLE_BULK_BATCH) {
            let data: TitlesResponse = self
                .execute_graphql_apq(
                    OP_TITLES,
                    graphql_docs::TITLES_QUERY,
                    &self.titles_hash,
                    &kind.titles_variables(ids, language, release_date_region),
                )
                .await?;
            for redirect in &data.titles.redirects {
                redirect_targets.insert(redirect.from_id, redirect.to_id);
                redirects.push((redirect.from_id, redirect.to_id));
            }
            missing_smg_ids.extend(data.titles.missing_ids.iter().copied());
            items_by_smg_id.extend(take(data.titles));
        }
        Ok(())
    }

    async fn resolve_movie_title_refs(
        &self,
        refs: &[MovieTitleRef],
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        let inputs = refs
            .iter()
            .map(title_ref_input_from_ref)
            .collect::<Vec<_>>();
        let queries = inputs.iter().map(TitleRefInput::query).collect::<Vec<_>>();
        self.resolve_title_ref_inputs(&queries, TitleRefKind::Movie, create_missing)
            .await
    }

    async fn resolve_title_ref_inputs(
        &self,
        refs: &[TitleRefQuery<'_>],
        kind: TitleRefKind,
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        let mut resolutions = Vec::with_capacity(refs.len());
        for (chunk_index, inputs) in refs
            .chunks(METADATA_GATEWAY_MAX_TITLE_BULK_BATCH)
            .enumerate()
        {
            let data: ResolveTitlesResponse = self
                .execute_graphql_apq(
                    OP_RESOLVE_TITLES,
                    graphql_docs::RESOLVE_TITLES_QUERY,
                    &self.resolve_titles_hash,
                    &ResolveTitlesVariables {
                        refs: inputs,
                        kind: kind.as_str(),
                        create_missing,
                    },
                )
                .await?;
            let offset = chunk_index * METADATA_GATEWAY_MAX_TITLE_BULK_BATCH;
            resolutions.extend(data.resolve_titles.into_iter().map(|item| {
                let mut resolution = TitleResolution::from(item);
                resolution.ref_index = resolution.ref_index.saturating_add(offset);
                resolution
            }));
        }
        Ok(resolutions)
    }

    async fn parse_graphql_response<T: serde::de::DeserializeOwned + Send + 'static>(
        &self,
        body: Vec<u8>,
    ) -> AppResult<T> {
        let body = Arc::new(body);
        let decoded =
            scryer_outbound_http::decode_json_body::<GraphqlResponse<T>, _>(Arc::clone(&body))
                .await;
        let parsed = decoded.map_err(|err| {
            let preview = ResponseBodyPreview::from_body(&body);
            warn!(
                body_preview = %preview.escaped_text(),
                body_preview_bytes = preview.preview_bytes,
                content_length = ?preview.content_length,
                content_type = ?preview.content_type,
                body_truncated = preview.truncated,
                error = %err,
                "metadata gateway returned invalid JSON"
            );
            AppError::Repository(format!("metadata gateway returned invalid JSON: {err}"))
        })?;

        if let Some(errors) = parsed.errors {
            if let Some(error) = errors.iter().find_map(classify_graphql_error) {
                warn!(error = %error, "metadata gateway refused the request");
                return Err(error);
            }
            let message = errors
                .first()
                .map(|error| error.message.as_str())
                .unwrap_or("metadata gateway returned errors");
            warn!(error = %message, "metadata gateway returned GraphQL errors");
            return Err(AppError::Repository(message.to_string()));
        }

        if parsed.data.is_none() {
            let preview = ResponseBodyPreview::from_body(&body);
            warn!(
                body_preview = %preview.escaped_text(),
                body_preview_bytes = preview.preview_bytes,
                content_length = ?preview.content_length,
                content_type = ?preview.content_type,
                body_truncated = preview.truncated,
                "metadata gateway returned empty data"
            );
        }

        parsed
            .data
            .ok_or_else(|| AppError::Repository("metadata gateway returned empty data".into()))
    }

    async fn send_request_with_retry<F, Fut>(
        &self,
        build_req: F,
        request_label: &'static str,
    ) -> AppResult<reqwest::Response>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = AppResult<reqwest::RequestBuilder>>,
    {
        for retry_index in 0..=METADATA_GATEWAY_MAX_RETRIES {
            match self
                .outbound_http
                .send_async(self.request_policy(request_label), &build_req)
                .await
            {
                Ok(resp) if resp.status().is_server_error() => {
                    if retry_index == METADATA_GATEWAY_MAX_RETRIES {
                        return Ok(resp);
                    }

                    let retry_after = metadata_gateway_transient_delay(retry_index);
                    warn!(
                        request = request_label,
                        status = %resp.status(),
                        retry_attempt = retry_index + 1,
                        retry_after_ms = retry_after.as_millis(),
                        "metadata gateway returned server error, retrying"
                    );
                    tokio::time::sleep(retry_after).await;
                }
                Ok(resp) => {
                    self.observe_gateway_clock(&resp).await?;
                    return Ok(resp);
                }
                Err(OutboundRequestError::Build(error)) => return Err(error),
                Err(OutboundRequestError::Http(error)) => {
                    return Err(map_metadata_gateway_outbound_error(request_label, error));
                }
            }
        }

        Err(AppError::Repository(format!(
            "{request_label} exhausted retries"
        )))
    }

    async fn observe_gateway_clock(&self, response: &reqwest::Response) -> AppResult<()> {
        let skew = super::clock_skew::clock_skew_from_response(response, chrono::Utc::now());
        let state = skew.or_else(|| response.status().is_success().then_some(false));
        if let Some(active) = state {
            // Persist transitions only; normal metadata traffic does not write settings.
            // None ensures the first healthy response also clears a notice from a prior run.
            let mut previous = self.clock_skew_notice.lock().await;
            if *previous != Some(active) {
                if let Some(db) = self.enrollment_store.as_ref() {
                    match smg_enrollment::persist_clock_skew_notice(&**db, active).await {
                        Ok(()) => *previous = Some(active),
                        Err(error) => {
                            warn!(error, "failed to persist metadata gateway clock notice")
                        }
                    }
                } else {
                    *previous = Some(active);
                }
            }
        }
        if skew == Some(true) {
            return Err(AppError::validation_refused(
                scryer_application::MetadataGatewayReason::ClockSkew,
                "The system clock differs from the metadata gateway by more than five minutes. Synchronize the system clock and restart Scryer.",
            ));
        }
        Ok(())
    }

    fn request_policy(&self, request_label: &'static str) -> RequestPolicy {
        let policy = RequestPolicy::safe_read("metadata_gateway", request_label)
            .with_max_retries(METADATA_GATEWAY_MAX_RETRIES)
            .with_backoff(
                METADATA_GATEWAY_RATE_LIMIT_BASE_DELAY,
                METADATA_GATEWAY_RATE_LIMIT_MAX_DELAY,
            );
        match self.host_rps {
            Some(profile) => policy.with_host_rps_limit(METADATA_GATEWAY_HOST_RPS_LANE, profile),
            None => policy,
        }
    }

    /// Searches one batch of titles and adds an entry for every query.
    ///
    /// The gateway may refuse to create some of the titles while it answers the
    /// others. Only the refused searches are asked again: over the creation
    /// limit for as long as each request gets through at least one, and a
    /// passing failure at most [`TITLE_BATCH_MAX_TEMPORARY_RETRIES`] times. A
    /// search that stays refused with nothing found fails the call, since an
    /// empty answer would say that the title does not exist.
    async fn search_title_batch_chunk(
        &self,
        queries: &[MetadataSearchQuery],
        scope: TitleBatchScope<'_>,
        results: &mut HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>,
    ) -> AppResult<()> {
        let mut pending = queries
            .iter()
            .map(|query| PendingTitleSearch {
                query,
                temporary_failures: 0,
                found: Vec::new(),
            })
            .collect::<Vec<_>>();

        for round in 0..TITLE_BATCH_MAX_ROUNDS {
            if let Some(retries) = pending
                .iter()
                .map(|search| search.temporary_failures)
                .max()
                .and_then(|failures| failures.checked_sub(1))
            {
                tokio::time::sleep(bounded_exponential_backoff(
                    retries,
                    self.title_batch_retry_base_delay,
                    METADATA_GATEWAY_TRANSIENT_MAX_DELAY,
                ))
                .await;
            }

            let asked = std::mem::take(&mut pending);
            let answers = self.request_title_batch(&asked, scope).await?;
            // The first request asks nothing again, so it always counts.
            let mut progressed = round == 0;
            for (mut search, answer) in asked.into_iter().zip(answers) {
                validate_search_titles_batch_echo(search.query, &answer)?;
                progressed |= answer.failure != Some(TitleLookupFailure::CreateLimit);
                search.found = answer
                    .results
                    .into_iter()
                    .map(metadata_search_item_from_title_batch)
                    .collect();
                match answer.failure {
                    None => {
                        results.insert(search.query.clone(), search.found);
                    }
                    Some(TitleLookupFailure::CreateLimit) => pending.push(search),
                    Some(TitleLookupFailure::TemporarilyUnavailable)
                        if search.temporary_failures < TITLE_BATCH_MAX_TEMPORARY_RETRIES =>
                    {
                        search.temporary_failures += 1;
                        pending.push(search);
                    }
                    Some(
                        TitleLookupFailure::TemporarilyUnavailable | TitleLookupFailure::Unknown,
                    ) => search.settle_refused(results)?,
                }
            }
            if pending.is_empty() || !progressed {
                break;
            }
        }

        for search in pending {
            search.settle_refused(results)?;
        }
        Ok(())
    }

    /// One `searchTitlesBatch` request, with one answer per search in order.
    async fn request_title_batch(
        &self,
        searches: &[PendingTitleSearch<'_>],
        scope: TitleBatchScope<'_>,
    ) -> AppResult<Vec<SearchTitlesBatchItem>> {
        let request_inputs = searches
            .iter()
            .map(|search| SearchTvdbBatchRequestInput::from_query(search.query))
            .collect::<Vec<_>>();
        let data: SearchTitlesBatchResponse = self
            .execute_graphql(&GraphqlRequest {
                operation_name: Some(OP_SEARCH_TITLES_BATCH),
                query: graphql_docs::SEARCH_TITLES_BATCH_QUERY,
                variables: &SearchTitlesBatchVariables {
                    requests: &request_inputs,
                    kind: scope.kind,
                    language: scope.language,
                    create_missing: scope.create_missing,
                    include_adult: scope.adult_titles.included(),
                },
                extensions: None,
            })
            .await?;
        if data.search_titles_batch.len() != searches.len() {
            return Err(AppError::Repository(format!(
                "metadata gateway title batch response length mismatch: requested {}, got {}",
                searches.len(),
                data.search_titles_batch.len()
            )));
        }
        Ok(data.search_titles_batch)
    }

    async fn reconcile_pq_enrollment_generation(
        &self,
        auth: Option<&InstanceAuth>,
        headers: &reqwest::header::HeaderMap,
    ) {
        let Some(InstanceAuth::Pq {
            instance_id,
            seed_b64,
            key_id,
            enrollment_generation,
        }) = auth
        else {
            return;
        };

        let Some(server_generation) = headers
            .get("X-SMG-Enrollment-Generation")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<i64>().ok())
        else {
            return;
        };

        let local_generation = enrollment_generation.unwrap_or(0);
        if server_generation <= local_generation {
            return;
        }

        let _rotation_guard = self.pq_rotation.lock().await;
        let Some(db) = self.enrollment_store.as_ref() else {
            warn!(
                "SMG PQ enrollment rotation skipped because this datastore engine has no enrollment store"
            );
            return;
        };

        if enrollment_generation.is_none() && server_generation == 1 {
            if let Err(error) =
                smg_enrollment::persist_pq_enrollment_generation(&**db, server_generation).await
            {
                warn!(
                    error = %error,
                    server_generation,
                    key_id = %key_id,
                    "failed to persist initial SMG PQ enrollment generation"
                );
                return;
            }
            let mut state = self.mtls_state.write().await;
            *state = MtlsState::NotAttempted;
            return;
        }

        match smg_enrollment::rotate_pq_enrollment(
            &**db,
            instance_id,
            seed_b64,
            key_id,
            &self.registration_url,
        )
        .await
        {
            Ok(_) => {
                info!(
                    instance_id = %instance_id,
                    key_id = %key_id,
                    old_generation = local_generation,
                    new_generation = server_generation,
                    "rotated SMG PQ enrollment after generation advance"
                );
                let mut state = self.mtls_state.write().await;
                *state = MtlsState::NotAttempted;
            }
            Err(error) => {
                warn!(
                    error = %error,
                    instance_id = %instance_id,
                    key_id = %key_id,
                    old_generation = local_generation,
                    new_generation = server_generation,
                    "failed to rotate SMG PQ enrollment after generation advance"
                );
            }
        }
    }

    async fn send_with_retry(&self, body_bytes: &[u8]) -> AppResult<reqwest::Response> {
        let (client, auth) = self.get_http_client().await?;
        let endpoint_url = reqwest::Url::parse(&self.endpoint)
            .map_err(|e| AppError::Repository(format!("invalid endpoint URL: {e}")))?;

        let build_req = || {
            let client = client.clone();
            let auth = auth.clone();
            let endpoint_url = endpoint_url.clone();
            let endpoint = self.endpoint.clone();
            async move {
                let mut req = client
                    .post(endpoint)
                    .header(reqwest::header::CONTENT_TYPE, "application/json")
                    .body(body_bytes.to_vec());
                if let Some(ref auth) = auth {
                    req = apply_instance_auth_headers(
                        req,
                        auth,
                        reqwest::Method::POST.as_str(),
                        &endpoint_url,
                        body_bytes,
                    )
                    .await?;
                }
                Ok(req)
            }
        };

        let response = self
            .send_request_with_retry(build_req, "metadata gateway request")
            .await?;
        self.reconcile_pq_enrollment_generation(auth.as_ref(), response.headers())
            .await;
        Ok(response)
    }

    /// POST a batched GraphQL query directly and return the `data` field as raw JSON.
    ///
    /// Batched alias-heavy requests intentionally bypass APQ. The variable entropy on
    /// these requests makes persisted-query cache hits unlikely enough that the GET +
    /// register dance is wasted overhead.
    ///
    /// Tolerates partial errors (some aliases may resolve while others fail).
    async fn post_batched_graphql_partial(&self, query: &str) -> AppResult<ArtworkPartialData> {
        self.post_batched_graphql_partial_payload(
            &GraphqlQueryBody { query },
            "bulk metadata request",
        )
        .await
    }

    async fn post_batched_graphql_partial_payload(
        &self,
        payload: &impl Serialize,
        request_label: &'static str,
    ) -> AppResult<ArtworkPartialData> {
        let (client, auth) = self.get_http_client().await?;
        let body_bytes = scryer_codec::json::to_vec(payload)
            .map_err(|e| AppError::Repository(format!("failed to serialize payload: {e}")))?;
        let endpoint_url = reqwest::Url::parse(&self.endpoint)
            .map_err(|e| AppError::Repository(format!("invalid endpoint URL: {e}")))?;
        let build_req = || {
            let client = client.clone();
            let auth = auth.clone();
            let endpoint_url = endpoint_url.clone();
            let body_bytes: &[u8] = &body_bytes;
            let endpoint = self.endpoint.clone();
            async move {
                let mut req = client
                    .post(endpoint)
                    .header(reqwest::header::CONTENT_TYPE, "application/json")
                    .body(body_bytes.to_vec());
                if let Some(ref auth) = auth {
                    req = apply_instance_auth_headers(
                        req,
                        auth,
                        reqwest::Method::POST.as_str(),
                        &endpoint_url,
                        body_bytes,
                    )
                    .await?;
                }
                Ok(req)
            }
        };
        let resp = self
            .send_request_with_retry(build_req, request_label)
            .await?;
        self.reconcile_pq_enrollment_generation(auth.as_ref(), resp.headers())
            .await;

        let status = resp.status();

        // On instance-auth rejection, invalidate and retry with fresh creds.
        if status == reqwest::StatusCode::UNAUTHORIZED
            && self.enrollment_config.registration_secret.is_some()
        {
            let preview = read_response_body_preview(
                resp,
                "bulk metadata auth rejection response read failed",
            )
            .await?;
            if !self.invalidate_enrollment().await {
                warn!(
                    request = request_label,
                    status = %status,
                    body_preview = %preview.escaped_text(),
                    body_preview_bytes = preview.preview_bytes,
                    content_length = ?preview.content_length,
                    content_type = ?preview.content_type,
                    body_truncated = preview.truncated,
                    "bulk metadata instance auth rejected during re-enrollment cooldown"
                );
                return Err(AppError::Repository(format!(
                    "bulk metadata instance auth rejected ({status}), re-enrollment on cooldown"
                )));
            }
            info!(
                request = request_label,
                "retrying metadata gateway request after re-enrollment"
            );
            let (client2, auth2) = self.get_http_client().await?;
            let build_retry_req = || {
                let client2 = client2.clone();
                let auth2 = auth2.clone();
                let endpoint_url = endpoint_url.clone();
                let body_bytes: &[u8] = &body_bytes;
                let endpoint = self.endpoint.clone();
                async move {
                    let mut req = client2
                        .post(endpoint)
                        .header(reqwest::header::CONTENT_TYPE, "application/json")
                        .body(body_bytes.to_vec());
                    if let Some(ref auth2) = auth2 {
                        req = apply_instance_auth_headers(
                            req,
                            auth2,
                            reqwest::Method::POST.as_str(),
                            &endpoint_url,
                            body_bytes,
                        )
                        .await?;
                    }
                    Ok(req)
                }
            };
            let resp2 = self
                .send_request_with_retry(build_retry_req, request_label)
                .await?;
            let status2 = resp2.status();
            if !status2.is_success() {
                let preview =
                    read_response_body_preview(resp2, "bulk metadata retry response read failed")
                        .await?;
                warn!(
                    request = request_label,
                    status = %status2,
                    body_preview = %preview.escaped_text(),
                    body_preview_bytes = preview.preview_bytes,
                    content_length = ?preview.content_length,
                    content_type = ?preview.content_type,
                    body_truncated = preview.truncated,
                    "bulk metadata request failed after re-enrollment"
                );
                return Err(AppError::Repository(format!(
                    "bulk metadata request failed after re-enrollment ({status2}): {}",
                    preview.escaped_text()
                )));
            }
            return Self::read_partial_response(resp2).await;
        }

        if !status.is_success() {
            let preview =
                read_response_body_preview(resp, "bulk metadata response read failed").await?;
            warn!(
                request = request_label,
                status = %status,
                body_preview = %preview.escaped_text(),
                body_preview_bytes = preview.preview_bytes,
                content_length = ?preview.content_length,
                content_type = ?preview.content_type,
                body_truncated = preview.truncated,
                "bulk metadata request failed"
            );
            return Err(AppError::Repository(format!(
                "bulk metadata request failed ({status}): {}",
                preview.escaped_text()
            )));
        }

        Self::read_partial_response(resp).await
    }

    /// Reads a batched answer that may carry errors beside partial data.
    async fn read_partial_response(resp: reqwest::Response) -> AppResult<ArtworkPartialData> {
        let body =
            scryer_outbound_http::read_body_bounded(resp, METADATA_GATEWAY_RESPONSE_MAX_BYTES)
                .await
                .map_err(|e| AppError::Repository(format!("bulk metadata read body: {e}")))?;
        let parsed: PartialGraphqlResponse = scryer_outbound_http::decode_json_body(body)
            .await
            .map_err(|e| AppError::Repository(format!("bulk metadata invalid JSON: {e}")))?;
        Self::partial_response_data(parsed)
    }

    fn partial_response_data(parsed: PartialGraphqlResponse) -> AppResult<ArtworkPartialData> {
        if let Some(errors) = parsed.errors.and_then(Lenient::expected) {
            if parsed.data.as_ref().is_none_or(|data| data.null) {
                let msg = errors
                    .into_iter()
                    .next()
                    .and_then(PartialGraphqlError::message)
                    .unwrap_or_else(|| "bulk metadata returned errors without data".to_string());
                return Err(AppError::Repository(msg));
            }
            for err in errors {
                let msg = err.message();
                debug!(
                    "bulk metadata partial error: {}",
                    msg.as_deref().unwrap_or("unknown")
                );
            }
        }

        parsed
            .data
            .ok_or_else(|| AppError::Repository("bulk metadata: no data in response".into()))
    }

    async fn get_metadata_bulk_via_metadata_bulk(
        &self,
        unique_movies: &[i64],
        unique_series: &[i64],
        language: &str,
    ) -> AppResult<BulkMetadataResult> {
        let request_started_at = Instant::now();
        let mut movies = HashMap::new();
        let mut series = HashMap::new();
        let bulk_requests = build_bulk_metadata_alias_requests(unique_movies, unique_series);
        let mut request_count = 0usize;

        for chunk in bulk_requests.chunks(METADATA_GATEWAY_MAX_METADATA_BULK_BATCH) {
            request_count = request_count.saturating_add(1);
            let chunk_started_at = Instant::now();
            let mut chunk_movie_ids = Vec::new();
            let mut chunk_series_ids = Vec::new();
            for request in chunk {
                match request {
                    BulkMetadataAliasRequest::Movie(tvdb_id) => chunk_movie_ids.push(*tvdb_id),
                    BulkMetadataAliasRequest::Series(tvdb_id) => chunk_series_ids.push(*tvdb_id),
                }
            }
            let movies_requested = chunk_movie_ids.len();
            let series_requested = chunk_series_ids.len();

            let data: MetadataBulkResponse = self
                .execute_graphql(&GraphqlRequest {
                    operation_name: Some(OP_METADATA_BULK),
                    query: graphql_docs::METADATA_BULK_QUERY,
                    variables: &MetadataBulkVariables {
                        movie_tvdb_ids: &chunk_movie_ids,
                        series_tvdb_ids: &chunk_series_ids,
                        language,
                        include_episodes: true,
                    },
                    extensions: None,
                })
                .await?;
            let movie_count = data.metadata_bulk.movies.len();
            let series_count = data.metadata_bulk.series.len();
            for movie in data.metadata_bulk.movies {
                let metadata = movie_metadata_from_item(movie);
                // `metadataBulk` remains TVDB-keyed; TMDB-primary titles have no key here.
                if let Some(tvdb_id) = metadata.tvdb_id {
                    movies.insert(tvdb_id, metadata);
                }
            }
            for series_item in data.metadata_bulk.series {
                let metadata = series_metadata_from_item(series_item);
                series.insert(metadata.tvdb_id, metadata);
            }
            info!(
                request = request_count,
                ids = chunk.len(),
                movies_requested,
                series_requested,
                movies_resolved = movie_count,
                series_resolved = series_count,
                elapsed_ms = chunk_started_at.elapsed().as_millis() as u64,
                "metadata gateway metadataBulk request complete"
            );
        }

        info!(
            requests = request_count,
            movies_requested = unique_movies.len(),
            series_requested = unique_series.len(),
            movies_resolved = movies.len(),
            series_resolved = series.len(),
            elapsed_ms = request_started_at.elapsed().as_millis() as u64,
            "metadata gateway metadataBulk complete"
        );
        Ok(BulkMetadataResult { movies, series })
    }
}

// ---------------------------------------------------------------------------
// Bulk query builders (GraphQL aliases)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum BulkMetadataAliasRequest {
    Movie(i64),
    Series(i64),
}

fn build_search_tvdb_batch_query(queries: &[MetadataSearchQuery]) -> Vec<MetadataSearchQuery> {
    let mut normalized = Vec::with_capacity(queries.len());
    let mut seen = HashSet::with_capacity(queries.len());

    for query in queries {
        let trimmed_query = query.query.trim();
        let trimmed_type = query.type_hint.trim();
        if trimmed_type.is_empty() || (trimmed_query.is_empty() && !query.has_external_id()) {
            continue;
        }

        let normalized_query = MetadataSearchQuery {
            query: trimmed_query.to_string(),
            type_hint: trimmed_type.to_string(),
            year: query.year,
            imdb_id: query.imdb_id.clone(),
            tmdb_id: query.tmdb_id.clone(),
            tvdb_id: query.tvdb_id.clone(),
            other_ids: query.other_ids.clone(),
        };

        if seen.insert(normalized_query.clone()) {
            normalized.push(normalized_query);
        }
    }

    normalized
}

#[derive(Serialize)]
struct SearchTvdbBatchRequestInput<'a> {
    query: &'a str,
    #[serde(rename = "type")]
    type_hint: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    year: Option<i32>,
    #[serde(rename = "imdbId", skip_serializing_if = "Option::is_none")]
    imdb_id: Option<&'a str>,
    #[serde(rename = "tmdbId", skip_serializing_if = "Option::is_none")]
    tmdb_id: Option<&'a str>,
    #[serde(rename = "tvdbId", skip_serializing_if = "Option::is_none")]
    tvdb_id: Option<&'a str>,
    #[serde(rename = "externalIds", skip_serializing_if = "Vec::is_empty")]
    external_ids: Vec<SearchExternalIdInput<'a>>,
    limit: i32,
}

/// One `MetadataSearchExternalIDInput`.
#[derive(Serialize)]
struct SearchExternalIdInput<'a> {
    source: &'static str,
    id: &'a str,
}

impl<'a> SearchTvdbBatchRequestInput<'a> {
    fn from_query(query: &'a MetadataSearchQuery) -> Self {
        Self {
            query: &query.query,
            type_hint: &query.type_hint,
            year: query.year,
            imdb_id: query.imdb_id.as_deref(),
            tmdb_id: query.tmdb_id.as_deref(),
            tvdb_id: query.tvdb_id.as_deref(),
            external_ids: query
                .other_ids
                .iter()
                .map(|id| SearchExternalIdInput {
                    source: id.provider.as_str(),
                    id: &id.value,
                })
                .collect(),
            limit: 10,
        }
    }
}

fn build_bulk_metadata_alias_requests(
    movie_ids: &[i64],
    series_ids: &[i64],
) -> Vec<BulkMetadataAliasRequest> {
    movie_ids
        .iter()
        .copied()
        .map(BulkMetadataAliasRequest::Movie)
        .chain(
            series_ids
                .iter()
                .copied()
                .map(BulkMetadataAliasRequest::Series),
        )
        .collect()
}

/// `{"query": ...}`, the body of a batched GraphQL request.
#[derive(Serialize)]
struct GraphqlQueryBody<'a> {
    query: &'a str,
}

/// A GraphQL request body, members in the order sent.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlRequest<'a, V> {
    #[serde(skip_serializing_if = "Option::is_none")]
    operation_name: Option<&'a str>,
    query: &'a str,
    variables: &'a V,
    #[serde(skip_serializing_if = "Option::is_none")]
    extensions: Option<&'a PersistedQueryExtensions<'a>>,
}

/// `{"persistedQuery": {"version": 1, "sha256Hash": ...}}`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PersistedQueryExtensions<'a> {
    persisted_query: PersistedQuery<'a>,
}

impl<'a> PersistedQueryExtensions<'a> {
    fn new(sha256_hash: &'a str) -> Self {
        Self {
            persisted_query: PersistedQuery {
                version: 1,
                sha256_hash,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PersistedQuery<'a> {
    version: u8,
    sha256_hash: &'a str,
}

// --- Request variables, members in the order sent ---

#[derive(Serialize)]
struct SearchTvdbVariables<'a> {
    query: &'a str,
    #[serde(rename = "type")]
    type_hint: &'a str,
    limit: i32,
    year: Option<i32>,
}

#[derive(Serialize)]
struct SearchTvdbBatchVariables<'a> {
    requests: &'a [SearchTvdbBatchRequestInput<'a>],
    language: &'a str,
}

#[derive(Serialize)]
struct SearchTvdbRichVariables<'a> {
    query: &'a str,
    #[serde(rename = "type")]
    type_hint: &'a str,
    limit: i32,
    language: &'a str,
    year: Option<i32>,
}

#[derive(Serialize)]
struct SearchTvdbMultiVariables<'a> {
    query: &'a str,
    limit: i32,
    language: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchTitlesMultiVariables<'a> {
    query: &'a str,
    limit: i32,
    language: &'a str,
    include_adult: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GetMovieVariables<'a> {
    tvdb_id: i64,
    language: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MetadataBulkVariables<'a> {
    movie_tvdb_ids: &'a [i64],
    series_tvdb_ids: &'a [i64],
    language: &'a str,
    include_episodes: bool,
}

/// The variables of `titles`; the episode switches are sent for series only.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TitlesVariables<'a> {
    ids: &'a [i64],
    language: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_episodes: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_episode_orders: Option<bool>,
    release_date_region: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolveTitlesVariables<'a, R> {
    refs: &'a [R],
    kind: &'a str,
    create_missing: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchTitlesVariables<'a> {
    query: &'a str,
    kind: &'a str,
    limit: i32,
    language: &'a str,
    year: Option<i32>,
    include_adult: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchTitlesBatchVariables<'a> {
    requests: &'a [SearchTvdbBatchRequestInput<'a>],
    kind: &'a str,
    language: &'a str,
    create_missing: bool,
    include_adult: bool,
}

/// `{"input": ...}`.
#[derive(Serialize)]
struct InputVariables<'a, I> {
    input: &'a I,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleRecommendationsVariables<'a> {
    subject: &'a scryer_application::DiscoverySubjectInput,
    #[serde(flatten)]
    shared: TitleRecommendationsSharedVariables<'a>,
}

/// One `subject{n}` variable per title, and the values every title shares.
#[derive(Serialize)]
struct TitleRecommendationsBatchVariables<'a> {
    #[serde(flatten)]
    subjects: BTreeMap<String, &'a scryer_application::DiscoverySubjectInput>,
    #[serde(flatten)]
    shared: TitleRecommendationsSharedVariables<'a>,
}

/// What a recommendations request asks besides whom it is about.
#[derive(Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct TitleRecommendationsSharedVariables<'a> {
    query: &'a str,
    limit: i32,
    language: &'a str,
    include_unresolved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    relation_types: Option<[TitleRecommendationRelation; 1]>,
    include_groups: bool,
}

impl<'a> TitleRecommendationsSharedVariables<'a> {
    fn of(input: &'a TitleRecommendationsInput) -> Self {
        Self {
            query: &input.query,
            limit: input.limit,
            language: &input.language,
            include_unresolved: input.include_unresolved,
            relation_types: input.relation.map(|relation| [relation]),
            // Grouping costs the gateway work, and titles that share one
            // relation are already one group.
            include_groups: input.relation.is_none(),
        }
    }
}

/// `{"requestId": ...}`, with the page for a snapshot page read.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotRequestVariables<'a> {
    request_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CanonicalTagVocabularyVariables<'a> {
    known_version: Option<&'a str>,
}

/// The `data` of a bulk artwork answer, decoded alias by alias in the one
/// pass over the body. Aliases starting `m` are movies and `s` series; any
/// other alias, a `null` entry, or an entry of another shape is skipped, and
/// `data` that is not an object holds nothing. Peak memory is the typed
/// results plus one alias's buffered entry at a time.
#[derive(Default)]
struct ArtworkPartialData {
    /// `data` was an explicit `null`.
    null: bool,
    movies: Vec<ArtworkMovieResult>,
    series: Vec<ArtworkSeriesResult>,
}

impl<'de> Deserialize<'de> for ArtworkPartialData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct DataVisitor;

        impl<'de> serde::de::Visitor<'de> for DataVisitor {
            type Value = ArtworkPartialData;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a GraphQL data object")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Self::Value, A::Error> {
                let mut data = ArtworkPartialData::default();
                while let Some(alias) = map.next_key::<std::borrow::Cow<'de, str>>()? {
                    if alias.starts_with('m') {
                        if let Some(Lenient::Expected(movie)) =
                            map.next_value::<Option<Lenient<ArtworkMovieResult>>>()?
                        {
                            data.movies.push(movie);
                        }
                    } else if alias.starts_with('s') {
                        if let Some(Lenient::Expected(series)) =
                            map.next_value::<Option<Lenient<ArtworkSeriesResult>>>()?
                        {
                            data.series.push(series);
                        }
                    } else {
                        map.next_value::<serde::de::IgnoredAny>()?;
                    }
                }
                Ok(data)
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                Ok(ArtworkPartialData::default())
            }

            fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(ArtworkPartialData {
                    null: true,
                    ..ArtworkPartialData::default()
                })
            }

            fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                self.visit_unit()
            }

            fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ArtworkPartialData::default())
            }

            fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ArtworkPartialData::default())
            }

            fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ArtworkPartialData::default())
            }

            fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ArtworkPartialData::default())
            }

            fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ArtworkPartialData::default())
            }
        }

        deserializer.deserialize_any(DataVisitor)
    }
}

fn merge_bulk_artwork_url_partial(
    data: ArtworkPartialData,
    movies: &mut HashMap<i64, TitleArtworkUrls>,
    series: &mut HashMap<i64, SeriesArtworkUrls>,
) {
    for movie_result in data.movies {
        let movie = movie_result.movie;
        movies.insert(
            movie.tvdb_id,
            TitleArtworkUrls {
                poster_url: normalize_optional_artwork_url(Some(movie.poster_url)),
                background_url: pick_artwork_url(&movie.artworks, "background"),
            },
        );
    }
    for series_result in data.series {
        let item = series_result.series;
        series.insert(
            item.tvdb_id,
            SeriesArtworkUrls {
                poster_url: normalize_optional_artwork_url(Some(item.poster_url)),
                background_url: pick_artwork_url(&item.artworks, "background"),
                episodes: item
                    .episodes
                    .into_iter()
                    .map(|episode| EpisodeArtworkUrls {
                        tvdb_id: episode.tvdb_id,
                        season_number: episode.season_number,
                        episode_number: episode.episode_number,
                        image_url: normalize_optional_artwork_url(episode.image_url),
                    })
                    .collect(),
            },
        );
    }
}

fn normalize_gateway_year(year: Option<i32>) -> Option<i32> {
    year.filter(|year| *year > 0)
}

fn movie_metadata_from_item(m: MovieItem) -> MovieMetadata {
    movie_metadata_from_item_for_release_market(m, None)
}

fn movie_metadata_from_item_for_release_market(
    m: MovieItem,
    release_date_market: Option<&str>,
) -> MovieMetadata {
    let primary_source = if m.primary_source.trim().is_empty() {
        if m.tvdb_id.is_some() {
            "tvdb".to_string()
        } else {
            String::new()
        }
    } else {
        m.primary_source
    };
    let movie_release_dates = release_date_market.map(|market| scryer_domain::MovieReleaseDates {
        market: market.trim().to_ascii_uppercase(),
        fetched: m.release_dates.fetched,
        theatrical_dates: m.release_dates.theatrical_dates,
        digital_dates: m.release_dates.digital_dates,
        physical_dates: m.release_dates.physical_dates,
        any_market_theatrical_dates: m.release_dates.any_market_theatrical_dates,
        any_market_digital_dates: m.release_dates.any_market_digital_dates,
        any_market_physical_dates: m.release_dates.any_market_physical_dates,
        any_market_home_dates_unusable: m.release_dates.any_market_home_dates_unusable,
    });
    MovieMetadata {
        target_key: None,
        smg_id: m.id.or(m.title_id),
        external_ids: external_ids_from_gateway(m.external_ids),
        primary_source,
        tvdb_id: m.tvdb_id,
        name: m.name,
        slug: m.slug,
        year: normalize_gateway_year(m.year),
        content_status: m.status,
        overview: m.overview,
        poster_url: normalize_artwork_url(&m.poster_url),
        background_url: pick_artwork_url(&m.artworks, "background"),
        artworks: artwork_listings(&m.artworks),
        language: m.language,
        original_language: m.original_language,
        runtime_minutes: m.runtime_minutes,
        sort_title: m.sort_title,
        imdb_id: m.imdb_id,
        tmdb_id: m.tmdb_id,
        popularity: m.tmdb_popularity,
        anidb_id: m.anidb_id,
        is_adult: m.is_adult,
        canonical_tags: canonical_tags_from_gateway(m.canonical_tags),
        studio: m.studio,
        production_companies: production_companies_from_gateway(
            m.production_companies.unwrap_or_default(),
        ),
        tmdb_release_date: m.tmdb_release_date,
        movie_release_dates,
        ratings: rating_summary_from_gateway(m.rating, m.rating_sources, m.external_ratings),
        credits: credits_from_gateway(m.credits),
        genres: genres_from_gateway(m.genres),
        content_ratings: content_ratings_from_gateway(m.content_ratings),
        mdblist: mdblist_from_gateway(m.mdblist),
        awards: awards_from_gateway(m.awards),
        tmdb_vote_average: m.tmdb_vote_average.filter(|value| value.is_finite()),
        tmdb_vote_count: m.tmdb_vote_count,
    }
}

/// Production companies kept per movie. SMG lists a handful; the bound only
/// keeps a pathological answer from growing the title's rows.
const MAX_PRODUCTION_COMPANIES: usize = 32;

/// SMG's production companies in its order: trimmed, blanks and repeats
/// dropped, at most [`MAX_PRODUCTION_COMPANIES`].
fn production_companies_from_gateway(companies: Vec<String>) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for company in companies {
        let company = company.trim();
        if company.is_empty() || names.iter().any(|name| name == company) {
            continue;
        }
        names.push(company.to_string());
        if names.len() == MAX_PRODUCTION_COMPANIES {
            break;
        }
    }
    names
}

fn series_metadata_from_item(s: SeriesItem) -> SeriesMetadata {
    let primary_source = if s.primary_source.trim().is_empty() {
        if s.tvdb_id.is_some() {
            "tvdb".to_string()
        } else {
            String::new()
        }
    } else {
        s.primary_source.trim().to_ascii_lowercase()
    };
    SeriesMetadata {
        target_key: None,
        smg_id: s.id,
        external_ids: external_ids_from_gateway(s.external_ids),
        primary_source,
        tvdb_id: s.tvdb_id.unwrap_or_default(),
        tmdb_id: s.tmdb_id,
        name: s.name,
        sort_name: s.sort_name,
        slug: s.slug,
        year: normalize_gateway_year(s.year),
        content_status: s.status,
        first_aired: s.first_aired,
        overview: s.overview,
        network: s.network,
        runtime_minutes: s.runtime_minutes,
        poster_url: normalize_artwork_url(&s.poster_url),
        background_url: pick_artwork_url(&s.artworks, "background"),
        artworks: artwork_listings(&s.artworks),
        original_language: s.original_language,
        country: s.country,
        is_adult: s.is_adult,
        canonical_tags: canonical_tags_from_gateway(s.canonical_tags),
        aliases: s.aliases,
        tagged_aliases: s
            .tagged_aliases
            .into_iter()
            .map(|ta| scryer_domain::TaggedAlias {
                name: ta.name,
                language: ta.language,
                country: ta.country,
            })
            .collect(),
        seasons: s
            .seasons
            .into_iter()
            .map(|season| SeasonMetadata {
                tvdb_id: season.tvdb_id.unwrap_or_default(),
                tmdb_id: season.tmdb_id,
                number: season.number,
                label: season.label,
                episode_type: season.episode_type,
                poster_url: season
                    .poster_url
                    .map(|url| url.trim().to_string())
                    .filter(|url| !url.is_empty()),
            })
            .collect(),
        episodes: s
            .episodes
            .into_iter()
            .map(|ep| EpisodeMetadata {
                tvdb_id: ep.tvdb_id.unwrap_or_default(),
                tmdb_id: ep.tmdb_id,
                episode_number: ep.episode_number,
                name: ep.name,
                aired: ep.aired,
                runtime_minutes: ep.runtime_minutes,
                is_filler: ep.is_filler,
                is_recap: ep.is_recap,
                overview: ep.overview,
                absolute_number: ep.absolute_number,
                contiguous_absolute_number: ep.contiguous_absolute_number,
                season_number: ep.season_number,
                image_url: ep.image_url,
            })
            .collect(),
        anime_mappings: s
            .anime_mappings
            .into_iter()
            .map(|m| AnimeMapping {
                mal_id: m.mal_id,
                mal_dub_id: m.mal_dub_id,
                anilist_id: m.anilist_id,
                anidb_id: m.anidb_id,
                kitsu_id: m.kitsu_id,
                simkl_id: m.simkl_id,
                thetvdb_id: m.thetvdb_id,
                themoviedb_id: m.themoviedb_id,
                imdb_id: m.imdb_id,
                trakt_id: m.trakt_id,
                alt_tvdb_id: m.alt_tvdb_id,
                thetvdb_season: m.thetvdb_season,
                thetvdb_part: m.thetvdb_part,
                score: m.score,
                anime_media_type: m.anime_media_type.unwrap_or_default(),
                global_media_type: m.global_media_type.unwrap_or_default(),
                status: m.status.unwrap_or_default(),
                mapping_type: m.mapping_type.unwrap_or_default(),
                episode_mappings: m
                    .episode_mappings
                    .into_iter()
                    .map(|e| AnimeEpisodeMapping {
                        tvdb_season: e.tvdb_season,
                        episode_start: e.episode_start,
                        episode_end: e.episode_end,
                    })
                    .collect(),
            })
            .collect(),
        anime_movies: s
            .anime_movies
            .into_iter()
            .map(|movie| AnimeMovie {
                movie_tvdb_id: movie.movie_tvdb_id,
                movie_tmdb_id: movie.movie_tmdb_id,
                movie_imdb_id: movie.movie_imdb_id,
                movie_mal_id: movie.movie_mal_id,
                movie_anidb_id: movie.movie_anidb_id,
                name: movie.name,
                slug: movie.slug,
                year: normalize_gateway_year(movie.year),
                content_status: movie.content_status,
                overview: movie.overview,
                poster_url: movie.poster_url,
                language: movie.language,
                runtime_minutes: movie.runtime_minutes,
                sort_title: movie.sort_title,
                imdb_id: movie.imdb_id,
                studio: movie.studio,
                digital_release_date: movie.digital_release_date,
                association_confidence: movie.association_confidence,
                continuity_status: movie.continuity_status,
                movie_form: movie.movie_form,
                placement: movie.placement,
                confidence: movie.confidence,
                signal_summary: movie.signal_summary,
            })
            .collect(),
        anime_numbering_bridge: anime_numbering_bridge_from_gateway(s.anime_numbering_bridge),
        episode_orders: episode_orders_from_gateway(s.episode_orders),
        ratings: rating_summary_from_gateway(s.rating, s.rating_sources, s.external_ratings),
        credits: credits_from_gateway(s.credits),
        genres: genres_from_gateway(s.genres),
        content_ratings: content_ratings_from_gateway(s.content_ratings),
        mdblist: mdblist_from_gateway(s.mdblist),
        awards: awards_from_gateway(s.awards),
    }
}

fn with_rating_provenance(mut related: DiscoveryRelatedResult) -> DiscoveryRelatedResult {
    for result in &mut related.results {
        result.apply_rating_provenance();
    }
    related
}

fn title_recommendations_batch_alias(index: usize) -> String {
    format!("r{index}")
}

/// The variables, field arguments and selection of the single-title
/// recommendations document; the selection keeps its closing brace.
struct TitleRecommendationsDocumentParts {
    variables: &'static str,
    arguments: &'static str,
    selection: &'static str,
}

/// Splits the single-title document, so the batched one is made of the same
/// text and the two cannot drift apart. `None` if the document changes shape.
fn title_recommendations_document_parts() -> Option<TitleRecommendationsDocumentParts> {
    let (head, field) =
        graphql_docs::TITLE_RECOMMENDATIONS_QUERY.split_once("titleRecommendations(")?;
    let variables = head.split_once('(')?.1.rsplit_once(')')?.0;
    let (arguments, field) = field.split_once(')')?;
    let selection = field.split_once('{')?.1.trim_end().strip_suffix('}')?;
    Some(TitleRecommendationsDocumentParts {
        variables: variables
            .trim()
            .strip_prefix("$subject: DiscoverySubjectInput!")?
            .trim_start(),
        arguments: arguments
            .trim()
            .strip_prefix("subject: $subject")?
            .trim_start(),
        selection: selection.trim(),
    })
}

/// One operation asking for the recommendations of `titles` titles: a field
/// and a `$subject{n}` variable for each, sharing every other variable.
fn build_title_recommendations_batch_query(titles: usize) -> AppResult<String> {
    let parts = title_recommendations_document_parts().ok_or_else(|| {
        AppError::Repository("title recommendations document has an unexpected shape".into())
    })?;
    let mut q = format!("query {OP_TITLE_RECOMMENDATIONS_BATCH}(\n");
    for index in 0..titles {
        let _ = writeln!(q, "  $subject{index}: DiscoverySubjectInput!");
    }
    let _ = writeln!(q, "  {}\n) {{", parts.variables);
    for index in 0..titles {
        let _ = writeln!(
            q,
            "  {}: titleRecommendations(\n    subject: $subject{index}\n    {}\n  ) {{\n    ...RecommendationsOfTitle\n  }}",
            title_recommendations_batch_alias(index),
            parts.arguments
        );
    }
    let _ = writeln!(
        q,
        "}}\nfragment RecommendationsOfTitle on DiscoveryRelatedResult {{\n    {}",
        parts.selection
    );
    Ok(q)
}

fn build_bulk_artwork_url_query(
    movie_ids: &[i64],
    series_ids: &[i64],
    language: &str,
) -> AppResult<String> {
    // A JSON string literal is a valid GraphQL string literal: the language
    // goes into the document quoted and escaped.
    let language = scryer_codec::json::to_string(language)
        .map_err(|e| AppError::Repository(format!("failed to encode language: {e}")))?;
    let mut q = String::from("query {\n");
    for (i, &id) in movie_ids.iter().enumerate() {
        let _ = writeln!(
            q,
            "  m{i}: movie(tvdbId: {id}, language: {language}) {{ movie {{ tvdb_id poster_url artworks {{ kind url rank }} }} }}"
        );
    }
    for (i, &id) in series_ids.iter().enumerate() {
        let _ = writeln!(
            q,
            "  s{i}: series(id: \"{id}\", includeEpisodes: true, language: {language}) {{ series {{ tvdb_id poster_url artworks {{ kind url rank }} episodes {{ tvdb_id season_number episode_number image_url }} }} }}"
        );
    }
    q.push_str("}\n");
    Ok(q)
}

#[cfg(test)]
#[path = "client_clock_skew_tests.rs"]
mod clock_skew_tests;

#[cfg(test)]
mod artwork_listing_tests {
    use super::{ArtworkItem, artwork_listings};
    use scryer_application::TitleImageKind;

    /// The rank is SMG's field, not the list position: SMG does not send
    /// the list in rank order.
    #[test]
    fn posters_and_backgrounds_carry_the_gateways_rank_not_their_position() {
        let artworks: Vec<ArtworkItem> = serde_json::from_value(serde_json::json!([
            {"kind": "poster", "url": "https://artworks.example.invalid/c.jpg",
             "source": null, "rank": 2},
            {"kind": "banner", "url": "https://artworks.example.invalid/banner.jpg", "rank": 0},
            {"kind": "background", "url": "https://artworks.example.invalid/b.jpg", "rank": 0},
            {"kind": "poster", "url": "https://artworks.example.invalid/a.jpg",
             "source": "tvdb", "thumbnail_url": "https://artworks.example.invalid/a_t.jpg",
             "language": "eng", "width": 680, "height": 1000, "rank": 0},
            {"kind": "poster", "url": "   ", "rank": 3},
            {"kind": "poster", "url": "https://artworks.example.invalid/d.jpg", "rank": 1}
        ]))
        .expect("artworks");
        let listed = artwork_listings(&artworks);
        let summary = listed
            .iter()
            .map(|artwork| (artwork.kind, artwork.url.as_str(), artwork.rank))
            .collect::<Vec<_>>();
        assert_eq!(
            summary,
            [
                (
                    TitleImageKind::Poster,
                    "https://artworks.example.invalid/c.jpg",
                    2
                ),
                (
                    TitleImageKind::Fanart,
                    "https://artworks.example.invalid/b.jpg",
                    0
                ),
                (
                    TitleImageKind::Poster,
                    "https://artworks.example.invalid/a.jpg",
                    0
                ),
                (
                    TitleImageKind::Poster,
                    "https://artworks.example.invalid/d.jpg",
                    1
                ),
            ]
        );
        let first_pick = &listed[2];
        assert_eq!(first_pick.source, "tvdb");
        assert_eq!(first_pick.language.as_deref(), Some("eng"));
        assert_eq!(
            first_pick.thumbnail_url.as_deref(),
            Some("https://artworks.example.invalid/a_t.jpg")
        );
        assert_eq!(
            (first_pick.width, first_pick.height),
            (Some(680), Some(1000))
        );
        assert_eq!(listed[0].source, "unknown");
    }

    /// SMG always sends a rank; an artwork without one is not SMG's shape.
    #[test]
    fn an_artwork_without_a_rank_is_refused() {
        let missing = serde_json::from_value::<ArtworkItem>(serde_json::json!(
            {"kind": "poster", "url": "https://artworks.example.invalid/a.jpg"}
        ));
        assert!(missing.is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ArtworkItem, InstanceAuth, MetadataExternalIdItem, MetadataGatewayClient,
        MetadataSearchQuery, MovieItem, MovieTitleRef, MtlsState, OP_DISCOVER_PUBLIC_FEED,
        OP_GET_MOVIE, OP_METADATA_BULK, OP_SEARCH_TVDB, OP_SEARCH_TVDB_BATCH, OP_SEARCH_TVDB_MULTI,
        OP_SEARCH_TVDB_RICH, SearchTvdbBatchRequestInput, SearchTvdbBatchResult,
        SearchTvdbResponse, SeriesItem, SeriesTitleRef, SmgEnrollmentConfig, TaggedAliasItem,
        apply_instance_auth_headers_with_nonce, apq_cache_key, apq_hash,
        build_bulk_artwork_url_query, build_search_tvdb_batch_query, canonical_request_host,
        canonical_request_path_and_query, compatibility_poll_phase, enrollment_retry_delay,
        external_ids_from_gateway, map_metadata_gateway_outbound_error, movie_metadata_from_item,
        next_version_compatibility_poll_delay_at, normalize_artwork_url,
        normalize_optional_artwork_url, parse_version_compatibility_incompatible,
        parse_version_compatibility_success, pick_artwork_url, series_metadata_from_item,
        sha256_hex, validate_search_tvdb_batch_echo,
    };
    use scryer_application::{
        AdultTitles, AppError, DiscoveryContextChangeType, DiscoveryContextChangedSubjectInput,
        DiscoveryContextChangesInput, DiscoveryContextMediumMixInput, DiscoveryPublicFeedInput,
        DiscoverySubjectInput, MetadataGateway, TitleCredit, TitleRecommendationRelation,
        TitleRecommendationsInput, TitleResolutionReason, TitleTrailer, TitleTrailerKind,
        TitleTrailerSite, TitleWatchAccess, TitleWatchProvider,
    };
    use serde_json::json;
    use std::assert_matches;
    use std::collections::HashMap;

    #[test]
    fn gateway_external_ids_carry_the_entity_kind() {
        let items: Vec<MetadataExternalIdItem> = serde_json::from_value(json!([
            {"source": "tvdb", "kind": "Series", "id": "307111", "key": "tvdb:series:307111"},
            {"source": "anidb", "kind": "anime", "id": "11851", "key": "anidb:anime:11851"},
            {"source": "smg", "kind": "title", "id": "3036496", "key": "smg:title:3036496"},
            // Search results kind SMG's own id by facet; it is still a title id.
            {"source": "smg", "kind": "movie", "id": "2788780", "key": "smg:title:2788780"},
            // Blank source or id is dropped as before.
            {"source": "  ", "kind": "movie", "id": "1"},
            {"source": "imdb", "kind": "movie", "id": "   "}
        ]))
        .expect("external id payload should deserialize");

        let external_ids = external_ids_from_gateway(items);

        assert_eq!(
            external_ids
                .iter()
                .map(scryer_domain::ExternalId::key)
                .collect::<Vec<_>>(),
            vec![
                "tvdb:series:307111".to_string(),
                "anidb:anime:11851".to_string(),
                "smg:title:3036496".to_string(),
                "smg:title:2788780".to_string(),
            ]
        );
    }
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, SystemTime};

    use crate::{
        graphql::metadata_gateway as graphql_docs,
        smg_enrollment::{EnrollmentError, RateLimited},
    };
    use wiremock::matchers::{body_string_contains, method, path, query_param};
    use wiremock::{Mock, MockServer, Request, ResponseTemplate};

    fn search_tvdb_payload() -> serde_json::Value {
        json!({
            "data": {
                "searchTvdb": {
                    "results": []
                }
            }
        })
    }

    fn smg_fixture_variables(name: &str) -> serde_json::Value {
        let batch_requests = (1..=50)
            .map(|id| json!({ "query": format!("Fixture {id}"), "type": "movie", "year": 2024, "imdbId": null, "tmdbId": null, "tvdbId": null, "limit": 10 }))
            .collect::<Vec<_>>();
        match name {
            "search_tvdb" => {
                json!({ "query": "Fixture", "type": "movie", "limit": 25, "year": 2024 })
            }
            "search_tvdb_batch" => json!({ "requests": batch_requests, "language": "eng" }),
            "search_tvdb_rich" => {
                json!({ "query": "Fixture", "type": "movie", "limit": 25, "language": "eng", "year": 2024 })
            }
            "search_tvdb_multi" => json!({ "query": "Fixture", "limit": 25, "language": "eng" }),
            "get_movie" => json!({ "tvdbId": 1, "language": "eng" }),
            "metadata_bulk" => {
                json!({ "movieTvdbIds": [], "seriesTvdbIds": (1..=50).collect::<Vec<_>>(), "language": "eng", "includeEpisodes": true })
            }
            "title_panel" => {
                json!({ "ids": [1], "language": "eng", "watchRegion": "US", "includeCard": true })
            }
            "titles" => json!({ "ids": (1..=50).collect::<Vec<_>>(), "language": "eng" }),
            "resolve_titles" => {
                json!({ "refs": (1..=50).map(|id| json!({ "id": id })).collect::<Vec<_>>(), "kind": "movie", "createMissing": false })
            }
            "search_titles_multi" => {
                json!({ "query": "Fixture", "limit": 25, "language": "eng", "includeAdult": false })
            }
            "search_titles" => {
                json!({ "query": "Fixture", "kind": "movie", "limit": 25, "language": "eng", "year": 2024, "includeAdult": false })
            }
            "search_titles_batch" => {
                json!({ "requests": batch_requests, "kind": "movie", "language": "eng", "createMissing": false, "includeAdult": true })
            }
            "discover_public_feed" => {
                json!({ "input": { "region": "US", "language": "eng", "sectionTypes": [], "limitPerSection": 100, "includeUnresolved": false, "fullSections": true } })
            }
            "title_recommendations" => {
                json!({ "subject": { "key": "tvdb:series:1", "kind": "series" }, "query": "Fixture", "limit": 25, "language": "eng", "includeUnresolved": false, "includeGroups": true })
            }
            "submit_discovery_context_snapshot" => {
                json!({ "input": { "subjects": (1..=30_000).map(|id| json!({ "key": format!("tvdb:series:{id}"), "kind": "series" })).collect::<Vec<_>>(), "region": "US", "language": "eng", "maxItems": 50, "includeOwned": true, "includeUnresolved": false } })
            }
            "library_graph" => {
                json!({ "input": { "subjects": (1..=10_000).map(|id| json!({ "key": format!("tvdb:series:{id}"), "kind": "series" })).collect::<Vec<_>>(), "axis": "SEMANTIC", "neighborsPerNode": 8, "minCosine": 0.55 } })
            }
            "discovery_context_snapshot_status" | "acknowledge_discovery_context_snapshot" => {
                json!({ "requestId": "fixture-request" })
            }
            "discovery_context_snapshot_page" => {
                json!({ "requestId": "fixture-request", "page": 1 })
            }
            "discovery_context_changes" => {
                json!({ "input": { "contextSubjectKeys": (1..=30_000).map(|id| format!("tvdb:series:{id}")).collect::<Vec<_>>(), "changedSubjects": (1..=250).map(|id| json!({ "subject": { "key": format!("tvdb:series:{id}"), "kind": "series" }, "changeType": "UPDATED" })).collect::<Vec<_>>(), "region": "US", "language": "eng", "maxItems": 50, "includeOwned": true, "includeUnresolved": false } })
            }
            _ => json!({}),
        }
    }

    fn smg_compatibility_fixture_corpus() -> Vec<serde_json::Value> {
        let documents = [
            (
                "search_tvdb",
                OP_SEARCH_TVDB,
                graphql_docs::SEARCH_TVDB_QUERY,
            ),
            (
                "search_tvdb_batch",
                OP_SEARCH_TVDB_BATCH,
                graphql_docs::SEARCH_TVDB_BATCH_QUERY,
            ),
            (
                "search_tvdb_rich",
                OP_SEARCH_TVDB_RICH,
                graphql_docs::SEARCH_TVDB_RICH_QUERY,
            ),
            (
                "search_tvdb_multi",
                OP_SEARCH_TVDB_MULTI,
                graphql_docs::SEARCH_TVDB_MULTI_QUERY,
            ),
            ("get_movie", OP_GET_MOVIE, graphql_docs::GET_MOVIE_QUERY),
            (
                "metadata_bulk",
                OP_METADATA_BULK,
                graphql_docs::METADATA_BULK_QUERY,
            ),
            ("titles", super::OP_TITLES, graphql_docs::TITLES_QUERY),
            (
                "resolve_titles",
                super::OP_RESOLVE_TITLES,
                graphql_docs::RESOLVE_TITLES_QUERY,
            ),
            (
                "search_titles",
                super::OP_SEARCH_TITLES,
                graphql_docs::SEARCH_TITLES_QUERY,
            ),
            (
                "search_titles_multi",
                super::OP_SEARCH_TITLES_MULTI,
                graphql_docs::SEARCH_TITLES_MULTI_QUERY,
            ),
            (
                "search_titles_batch",
                super::OP_SEARCH_TITLES_BATCH,
                graphql_docs::SEARCH_TITLES_BATCH_QUERY,
            ),
            (
                "discover_public_feed",
                OP_DISCOVER_PUBLIC_FEED,
                graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
            ),
            (
                "title_recommendations",
                super::OP_TITLE_RECOMMENDATIONS,
                graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
            ),
            (
                "title_panel",
                super::OP_TITLE_PANEL,
                graphql_docs::TITLE_PANEL_QUERY,
            ),
            (
                "title_trailers",
                super::OP_TITLE_TRAILERS,
                graphql_docs::TITLE_TRAILERS_QUERY,
            ),
            (
                "title_watch_providers",
                super::OP_TITLE_WATCH_PROVIDERS,
                graphql_docs::TITLE_WATCH_PROVIDERS_QUERY,
            ),
            (
                "submit_discovery_context_snapshot",
                super::OP_SUBMIT_DISCOVERY_CONTEXT_SNAPSHOT,
                graphql_docs::SUBMIT_DISCOVERY_CONTEXT_SNAPSHOT_QUERY,
            ),
            (
                "discovery_context_snapshot_status",
                super::OP_DISCOVERY_CONTEXT_SNAPSHOT_STATUS,
                graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_STATUS_QUERY,
            ),
            (
                "discovery_context_snapshot_page",
                super::OP_DISCOVERY_CONTEXT_SNAPSHOT_PAGE,
                graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
            ),
            (
                "discovery_context_changes",
                super::OP_DISCOVERY_CONTEXT_CHANGES,
                graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
            ),
            (
                "acknowledge_discovery_context_snapshot",
                super::OP_ACKNOWLEDGE_DISCOVERY_CONTEXT_SNAPSHOT,
                graphql_docs::ACKNOWLEDGE_DISCOVERY_CONTEXT_SNAPSHOT_QUERY,
            ),
            (
                "library_graph",
                super::OP_LIBRARY_GRAPH,
                graphql_docs::LIBRARY_GRAPH_QUERY,
            ),
        ];
        let mut cases = documents.into_iter().map(|(name, operation_name, query)| json!({ "name": name, "query": query, "operationName": operation_name, "variables": smg_fixture_variables(name) })).collect::<Vec<_>>();
        let movie_ids = (1..=100).collect::<Vec<_>>();
        let series_ids = (101..=200).collect::<Vec<_>>();
        cases.extend([
            json!({ "name": "artwork_movies_100", "query": build_bulk_artwork_url_query(&movie_ids, &[], "eng").unwrap(), "operationName": "", "variables": {} }),
            json!({ "name": "artwork_series_100", "query": build_bulk_artwork_url_query(&[], &series_ids, "eng").unwrap(), "operationName": "", "variables": {} }),
            json!({ "name": "artwork_combined_50_50", "query": build_bulk_artwork_url_query(&movie_ids[..50], &series_ids[..50], "eng").unwrap(), "operationName": "", "variables": {} }),
        ]);
        cases
    }

    #[test]
    fn smg_compatibility_fixture_corpus_uses_actual_gateway_builders() {
        let corpus = smg_compatibility_fixture_corpus();
        if let Some(path) = std::env::var_os("SCRYER_SMG_FIXTURE_EXPORT") {
            let encoded = serde_json::to_vec_pretty(&corpus).expect("serialize fixture corpus");
            std::fs::write(path, encoded).expect("write fixture corpus");
        }
        assert_eq!(corpus.len(), 25);
        assert_eq!(
            corpus[5]["variables"]["movieTvdbIds"]
                .as_array()
                .map(Vec::len),
            Some(0)
        );
        assert_eq!(
            corpus[5]["variables"]["seriesTvdbIds"]
                .as_array()
                .map(Vec::len),
            Some(50)
        );
        assert_eq!(
            corpus[22]["query"]
                .as_str()
                .expect("movie query")
                .matches(": movie(")
                .count(),
            100
        );
        assert_eq!(
            corpus[23]["query"]
                .as_str()
                .expect("series query")
                .matches(": series(")
                .count(),
            100
        );
        assert_eq!(
            corpus[24]["query"]
                .as_str()
                .expect("combined query")
                .matches(": movie(")
                .count()
                + corpus[24]["query"]
                    .as_str()
                    .expect("combined query")
                    .matches(": series(")
                    .count(),
            100
        );
    }

    #[test]
    fn queue_full_graphql_error_is_classified_from_its_code() {
        let error: super::GraphqlError = serde_json::from_value(json!({
            "message": "libraryGraph is at capacity; retry shortly",
            "extensions": { "code": "QUEUE_FULL", "retry_after_seconds": 5 }
        }))
        .expect("graphql error");
        let classified = super::classify_graphql_error(&error).expect("queue full is classified");
        assert_eq!(
            scryer_application::MetadataGatewayReason::of(&classified),
            Some(scryer_application::MetadataGatewayReason::QueueFull)
        );
        match classified {
            AppError::TemporaryUnavailable { retry_after, .. } => {
                assert_eq!(retry_after, Some(Duration::from_secs(5)));
            }
            other => panic!("expected temporary unavailable, got {other:?}"),
        }

        // The same words without the code stay a generic error.
        let uncoded: super::GraphqlError = serde_json::from_value(json!({
            "message": "QUEUE_FULL: libraryGraph is at capacity",
            "extensions": { "code": "INTERNAL" }
        }))
        .expect("graphql error");
        assert!(super::classify_graphql_error(&uncoded).is_none());
    }

    #[test]
    fn metadata_gateway_outbound_rate_limit_preserves_retry_after() {
        let error = scryer_outbound_http::OutboundHttpError::RateLimited(
            scryer_outbound_http::RateLimitedError {
                scope: scryer_outbound_http::RateLimitScopeKey::from("metadata:gateway"),
                retry_after: Some(Duration::from_secs(90)),
                attempts: 1,
                retry_after_source: scryer_outbound_http::RetryAfterSource::Seconds,
                request_label: std::borrow::Cow::Borrowed("metadata gateway"),
            },
        );
        let error = map_metadata_gateway_outbound_error("metadata gateway", error);

        match error {
            AppError::TemporaryUnavailable {
                message,
                retry_after,
                ..
            } => {
                assert!(
                    message.contains("retry after 90s"),
                    "unexpected message: {message}"
                );
                assert_eq!(retry_after, Some(Duration::from_secs(90)));
            }
            other => panic!("expected temporary unavailable error, got {other:?}"),
        }
    }

    fn empty_metadata_bulk_payload() -> serde_json::Value {
        json!({
            "data": {
                "metadataBulk": {
                    "movies": [],
                    "series": [],
                    "missing_movie_tvdb_ids": [],
                    "missing_series_tvdb_ids": []
                }
            }
        })
    }

    fn credit_payload(kind: &str, person_id: &str, billing_order: i64) -> serde_json::Value {
        json!({
            "kind": kind,
            "person_id": person_id,
            "person_name": format!("{person_id} name"),
            "person_original_name": format!("{person_id} original"),
            "person_image_url": format!("https://example.test/{person_id}.jpg"),
            "person_source": "tmdb",
            "person_external_id": format!("tmdb-{person_id}"),
            "character_name": format!("{person_id} character"),
            "language": "eng",
            "billing_order": billing_order,
            "episode_count": if kind == "actor" { json!(12) } else { json!(null) }
        })
    }

    fn credits_payload() -> serde_json::Value {
        json!([
            credit_payload("actor", "p1", 0),
            credit_payload("director", "p2", 1),
            credit_payload("writer", "p3", 2),
        ])
    }

    fn assert_fixture_credits(credits: &[TitleCredit]) {
        assert_eq!(
            credits
                .iter()
                .map(|credit| credit.kind.as_str())
                .collect::<Vec<_>>(),
            vec!["actor", "director", "writer"],
            "credits keep the order SMG returned them in, crew included"
        );
        let actor = &credits[0];
        assert_eq!(actor.person_id, "p1");
        assert_eq!(actor.person_name, "p1 name");
        assert_eq!(actor.person_original_name, "p1 original");
        assert_eq!(actor.person_image_url, "https://example.test/p1.jpg");
        assert_eq!(actor.person_source, "tmdb");
        assert_eq!(actor.person_external_id, "tmdb-p1");
        assert_eq!(actor.character_name, "p1 character");
        assert_eq!(actor.language, "eng");
        assert_eq!(actor.billing_order, 0);
        assert_eq!(actor.episode_count, Some(12));
        assert_eq!(credits[1].billing_order, 1);
        assert_eq!(credits[1].episode_count, None);
        assert_eq!(credits[2].billing_order, 2);
    }

    fn movie_item_payload(tvdb_id: i64) -> serde_json::Value {
        json!({
            "tvdb_id": tvdb_id,
            "name": "Fixture Movie",
            "slug": "fixture-movie",
            "year": 2026,
            "status": "released",
            "overview": "Fixture overview",
            "poster_url": "",
            "language": "eng",
            "runtime_minutes": 90,
            "sort_title": "fixture movie",
            "imdb_id": "tt1234567",
            "tmdb_id": 123,
            "studio": "",
            "tmdb_release_date": null,
            "rating": null,
            "rating_sources": [],
            "external_ratings": [],
            "credits": credits_payload(),
            "artworks": []
        })
    }

    fn series_item_payload(tvdb_id: i64) -> serde_json::Value {
        json!({
            "tvdb_id": tvdb_id,
            "name": "Fixture Series",
            "sort_name": "fixture series",
            "slug": "fixture-series",
            "status": "continuing",
            "year": 2026,
            "first_aired": "",
            "overview": "Fixture overview",
            "network": "",
            "runtime_minutes": 45,
            "poster_url": "",
            "country": "",
            "canonical_tags": [],
            "rating": null,
            "rating_sources": [],
            "external_ratings": [],
            "credits": credits_payload(),
            "aliases": [],
            "tagged_aliases": [],
            "artworks": [],
            "seasons": [],
            "episodes": [],
            "anime_mappings": [],
            "anime_movies": []
        })
    }

    fn movie_payload(tvdb_id: i64) -> serde_json::Value {
        json!({
            "data": {
                "movie": {
                    "movie": movie_item_payload(tvdb_id)
                }
            }
        })
    }

    fn persisted_query_not_found_payload() -> serde_json::Value {
        json!({
            "errors": [
                {
                    "message": "wording is irrelevant", "extensions": {"code": "PERSISTED_QUERY_NOT_FOUND"}
                }
            ]
        })
    }

    fn titles_payload() -> serde_json::Value {
        json!({
            "data": {
                "titles": {
                    "movies": [{
                        "id": 202,
                        "kind": "movie",
                        "primary_source": "tmdb",
                        "tvdb_id": null,
                        "name": "TMDB Primary Movie",
                        "slug": "tmdb-primary-movie",
                        "type": "movie",
                        "year": 2025,
                        "status": "Released",
                        "overview": "TMDB primary fixture",
                        "poster_url": "https://example.test/poster.jpg",
                        "language": "eng",
                        "original_language": "eng",
                        "runtime_minutes": 110,
                        "sort_title": "TMDB Primary Movie",
                        "imdb_id": "tt7654321",
                        "tmdb_id": 2020,
                        "tmdb_popularity": 12.0,
                        "anidb_id": null,
                        "canonical_tags": [],
                        "external_ids": [
                            { "source": "smg", "kind": "movie", "id": "202", "key": "smg:title:202" },
                            { "source": "tmdb", "kind": "movie", "id": "2020", "key": "tmdb:movie:2020" }
                        ],
                        "studio": "TMDB Studios",
                        "tmdb_release_date": "2025-01-01",
                        "rating": null,
                        "rating_sources": [],
                        "external_ratings": [],
                        "credits": [],
                        "artworks": []
                    }],
                    "missing_ids": [999],
                    "redirects": [{ "from_id": 100, "to_id": 202 }]
                }
            }
        })
    }

    fn unsigned_gateway_client(endpoint: String) -> MetadataGatewayClient {
        MetadataGatewayClient::new_without_enrollment_store(
            endpoint,
            SmgEnrollmentConfig {
                registration_secret: None,
            },
        )
    }

    async fn signed_gateway_client(endpoint: String) -> MetadataGatewayClient {
        let client = MetadataGatewayClient::new_without_enrollment_store(
            endpoint,
            SmgEnrollmentConfig {
                registration_secret: Some("fixture-secret".to_string()),
            },
        );
        let seed_b64 = base64_simd::STANDARD.encode_to_string([7u8; 32]);
        *client.mtls_state.write().await = MtlsState::Enrolled {
            client: scryer_outbound_http::smg_reqwest_client(),
            auth: InstanceAuth::Pq {
                instance_id: Arc::new("fixture-instance".to_string()),
                seed_b64: Arc::new(seed_b64),
                key_id: Arc::new("fixture-key".to_string()),
                enrollment_generation: Some(1),
            },
        };
        client
    }

    fn test_instance_auth() -> InstanceAuth {
        InstanceAuth::Pq {
            instance_id: Arc::new("fixture-instance".to_string()),
            seed_b64: Arc::new(base64_simd::STANDARD.encode_to_string([7u8; 32])),
            key_id: Arc::new("fixture-key".to_string()),
            enrollment_generation: Some(1),
        }
    }

    fn header_value<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
        request
            .headers
            .get(name)
            .and_then(|value| value.to_str().ok())
    }

    fn assert_v2_signed_request(request: &Request) {
        assert_eq!(
            header_value(request, "x-scryer-auth-version"),
            Some("pqsig-v2")
        );
        assert_eq!(
            header_value(request, "x-scryer-key-id"),
            Some("fixture-key")
        );
        assert!(header_value(request, "x-scryer-timestamp").is_some());
        assert!(header_value(request, "x-scryer-signature").is_some());
        assert!(header_value(request, "x-scryer-nonce").is_some());
    }

    #[tokio::test]
    async fn canonical_vocabulary_rejects_oversized_wire_body_before_parsing() {
        let server = MockServer::start().await;
        let body = format!(
            "{}{}",
            " ".repeat(2 * 1024 * 1024),
            r#"{"data":{"canonicalTagVocabulary":{"version":"v1","unchanged":true,"entries":[]}}}"#
        );
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "application/json"))
            .expect(1)
            .mount(&server)
            .await;
        let client = signed_gateway_client(format!("{}/graphql", server.uri())).await;
        let error = client
            .canonical_tag_vocabulary(Some("v1"))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("response exceeds size limit"));
    }

    #[tokio::test]
    async fn bounded_graphql_body_rejects_chunked_overflow_without_content_length() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    request.push(socket.read_u8().await.unwrap());
                }
                socket.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n4\r\n1234\r\n5\r\n56789\r\n0\r\n\r\n").await.unwrap();
            });
            let response = scryer_outbound_http::smg_reqwest_client().get(format!("http://{address}")).send().await.unwrap();
            assert_eq!(response.content_length(), None);
            let error = scryer_outbound_http::read_body_bounded(response, 8).await.unwrap_err();
            assert!(matches!(
                error,
                scryer_outbound_http::BoundedBodyError::TooLarge { limit: 8 }
            ));
            // The gateway read maps exactly this refusal to its size-limit error.
            assert!(matches!(
                MetadataGatewayClient::graphql_body_error(error),
                AppError::Repository(_)
            ));
            server.await.unwrap();
        }).await.expect("chunked fixture completed");
    }

    #[tokio::test]
    async fn bounded_graphql_body_accepts_exact_limit() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string("12345678"))
            .expect(1)
            .mount(&server)
            .await;
        let response = scryer_outbound_http::smg_reqwest_client()
            .get(server.uri())
            .send()
            .await
            .unwrap();
        assert_eq!(
            MetadataGatewayClient::read_graphql_body(response, 8)
                .await
                .unwrap(),
            b"12345678"
        );
    }

    #[tokio::test]
    async fn canonical_vocabulary_uses_signed_gateway_transport_and_known_version() {
        let server = MockServer::start().await;
        Mock::given(method("POST")).and(path("/graphql"))
            .and(body_string_contains("canonicalTagVocabulary"))
            .and(body_string_contains("\"knownVersion\":\"fixture-v1\""))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "canonicalTagVocabulary": { "version": "fixture-v1", "unchanged": true, "entries": [] } }
            }))).expect(1).mount(&server).await;
        let client = signed_gateway_client(format!("{}/graphql", server.uri())).await;
        let reply = client
            .canonical_tag_vocabulary(Some("fixture-v1"))
            .await
            .unwrap();
        assert!(reply.unchanged);
        assert!(reply.entries.is_empty());
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        assert_v2_signed_request(&requests[0]);
    }

    #[tokio::test]
    async fn get_metadata_bulk_uses_metadata_bulk_when_available() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(format!(
                "\"operationName\":\"{OP_METADATA_BULK}\""
            )))
            .and(body_string_contains("\"movieTvdbIds\":[101]"))
            .and(body_string_contains("\"seriesTvdbIds\":[202]"))
            .respond_with(ResponseTemplate::new(200).set_body_json(empty_metadata_bulk_payload()))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_metadata_bulk(&[101], &[202], "eng")
            .await
            .expect("metadataBulk request should succeed");

        assert!(result.movies.is_empty());
        assert!(result.series.is_empty());

        let requests = server
            .received_requests()
            .await
            .expect("metadataBulk request should be captured");
        let payload: serde_json::Value = serde_json::from_slice(&requests[0].body)
            .expect("metadataBulk request should contain JSON");
        assert!(
            payload.get("extensions").is_none(),
            "metadataBulk must not use APQ"
        );
    }

    #[test]
    fn current_smg_metadata_queries_omit_target_key() {
        let queries = [
            graphql_docs::METADATA_BULK_QUERY,
            graphql_docs::GET_MOVIE_QUERY,
            graphql_docs::TITLES_QUERY,
        ];

        assert!(graphql_docs::METADATA_BULK_QUERY.contains("metadataBulk"));
        assert!(graphql_docs::METADATA_BULK_QUERY.contains("external_ratings"));
        // SMG's TvdbAlias has no country field yet; selecting it would fail validation.
        assert!(graphql_docs::TITLES_QUERY.contains("tagged_aliases { name language }"));
        assert!(
            graphql_docs::METADATA_BULK_QUERY
                .contains("  tagged_aliases {\n    name\n    language\n  }\n")
        );
        assert!(!graphql_docs::TITLES_QUERY.contains("tagged_aliases { name language country"));
        assert!(!graphql_docs::METADATA_BULK_QUERY.contains("    language\n    country\n"));
        assert!(
            queries
                .iter()
                .all(|query| query.contains("original_language"))
        );
        assert!(queries.iter().all(|query| !query.contains("target_key")));
    }

    /// Each document selects the title's own adult answer beside its tags, not
    /// only the per-tag mark inside them.
    #[test]
    fn title_documents_select_the_title_level_adult_answer() {
        for (document, selection, titles) in [
            (graphql_docs::TITLES_QUERY, "\n      is_adult\n", 2),
            (graphql_docs::GET_MOVIE_QUERY, "\n      is_adult\n", 1),
            (graphql_docs::METADATA_BULK_QUERY, "\n  is_adult\n", 2),
        ] {
            assert_eq!(document.matches(selection).count(), titles, "{document}");
        }
    }

    #[test]
    fn the_adult_answer_is_the_titles_own_and_not_its_tags() {
        for adult in [true, false] {
            // The tag says the opposite of the title.
            let tags = json!([{
                "key": "canonical:genre:fixture", "category": "genre", "name": "Fixture",
                "confidence": 0.9, "sources": ["fixture"], "source_tag_keys": [],
                "is_adult": !adult, "is_spoiler": false
            }]);
            let mut movie = movie_item_payload(101);
            movie["is_adult"] = json!(adult);
            movie["canonical_tags"] = tags.clone();
            let movie = movie_metadata_from_item(serde_json::from_value(movie).unwrap());
            assert_eq!(movie.is_adult, adult);
            assert_eq!(movie.canonical_tags[0].is_adult, !adult);

            let mut series = series_item_payload(202);
            series["is_adult"] = json!(adult);
            series["canonical_tags"] = tags;
            let series = series_metadata_from_item(serde_json::from_value(series).unwrap());
            assert_eq!(series.is_adult, adult);
            assert_eq!(series.canonical_tags[0].is_adult, !adult);
        }
    }

    #[test]
    fn tagged_alias_country_is_optional_in_gateway_payloads() {
        let with_country: TaggedAliasItem = serde_json::from_value(serde_json::json!({
            "name": "Nombre alternativo",
            "language": "es",
            "country": "ES"
        }))
        .expect("gateway alias country should deserialize");
        assert_eq!(with_country.country.as_deref(), Some("ES"));

        let legacy: TaggedAliasItem = serde_json::from_value(serde_json::json!({
            "name": "Nombre alternativo",
            "language": "es"
        }))
        .expect("older gateway aliases without country should deserialize");
        assert_eq!(legacy.country, None);
    }

    /// The request rule surface reads these groups (plan §3.2). If a selection is dropped from a
    /// document the facts silently become empty everywhere, so pin the selections themselves.
    #[test]
    fn request_fact_selections_are_present_in_every_title_document() {
        let queries = [graphql_docs::GET_MOVIE_QUERY, graphql_docs::TITLES_QUERY];
        for query in queries {
            for selection in [
                "genres",
                "content_ratings",
                "certifications",
                "age_rating_source",
                "mdblist",
                "commonsense",
                "awards",
                "claim_side",
            ] {
                assert!(
                    query.contains(selection),
                    "expected `{selection}` in {query}"
                );
            }
        }
        for query in [graphql_docs::GET_MOVIE_QUERY, graphql_docs::TITLES_QUERY] {
            assert!(query.contains("tmdb_vote_average"));
            assert!(query.contains("tmdb_vote_count"));
        }
    }

    #[test]
    fn metadata_items_preserve_all_gateway_external_ids() {
        let ids = json!([
            {"source": "tvdb", "kind": "series", "id": "4242"},
            {"source": "tmdb", "kind": "series", "id": "136315"},
            {"source": "tmdb", "kind": "movie", "id": "9001"},
            {"source": "imdb", "kind": "series", "id": "tt1234567"},
            {"source": "trakt", "kind": "series", "id": "123"},
            {"source": "custom-provider", "kind": "", "id": "opaque-id"}
        ]);
        let expected = external_ids_from_gateway(serde_json::from_value(ids.clone()).unwrap());
        let mut movie = minimal_movie_item_fields();
        movie["external_ids"] = ids.clone();
        let mut series = minimal_series_item_fields();
        series["external_ids"] = ids;

        assert_eq!(
            super::movie_metadata_from_item(serde_json::from_value(movie).unwrap()).external_ids,
            expected
        );
        assert_eq!(
            super::series_metadata_from_item(serde_json::from_value(series).unwrap()).external_ids,
            expected
        );
    }

    fn minimal_movie_item_fields() -> serde_json::Value {
        json!({
            "tvdb_id": 4242,
            "name": "Fixture Feature",
            "slug": "fixture-feature",
            "year": 2024,
            "status": "released",
            "overview": "",
            "poster_url": "",
            "language": "eng",
            "runtime_minutes": 101,
            "sort_title": "fixture feature",
            "imdb_id": "",
            "studio": "Fixture Pictures",
            "tmdb_release_date": "2024-03-01"
        })
    }

    #[test]
    fn movie_item_production_companies_are_cleaned_and_optional() {
        let absent = super::movie_metadata_from_item(
            serde_json::from_value(minimal_movie_item_fields()).unwrap(),
        );
        assert!(absent.production_companies.is_empty());
        let null = super::movie_metadata_from_item(
            serde_json::from_value(merge_json(
                minimal_movie_item_fields(),
                json!({"production_companies": null}),
            ))
            .unwrap(),
        );
        assert!(null.production_companies.is_empty());
        let listed = super::movie_metadata_from_item(
            serde_json::from_value(merge_json(
                minimal_movie_item_fields(),
                json!({"production_companies": [" Fixture Pictures ", "", "Netflix", "Fixture Pictures"]}),
            ))
            .unwrap(),
        );
        assert_eq!(
            listed.production_companies,
            vec!["Fixture Pictures", "Netflix"]
        );
        let many = (0..40)
            .map(|index| format!("Company {index}"))
            .collect::<Vec<_>>();
        let bounded = super::movie_metadata_from_item(
            serde_json::from_value(merge_json(
                minimal_movie_item_fields(),
                json!({"production_companies": many}),
            ))
            .unwrap(),
        );
        assert_eq!(
            bounded.production_companies.len(),
            super::MAX_PRODUCTION_COMPANIES
        );
    }

    fn minimal_series_item_fields() -> serde_json::Value {
        json!({
            "tvdb_id": 5151,
            "name": "Fixture Serial",
            "sort_name": "fixture serial",
            "slug": "fixture-serial",
            "status": "continuing",
            "year": 2023,
            "first_aired": "2023-04-05",
            "overview": "",
            "network": "Fixture Network",
            "runtime_minutes": 42,
            "poster_url": "",
            "country": "usa",
            "aliases": [],
            "seasons": [],
            "episodes": []
        })
    }

    fn merge_json(mut base: serde_json::Value, extra: serde_json::Value) -> serde_json::Value {
        let target = base.as_object_mut().expect("base object");
        for (key, value) in extra.as_object().expect("extra object") {
            target.insert(key.clone(), value.clone());
        }
        base
    }

    fn widened_smg_fields() -> serde_json::Value {
        json!({
            "genres": ["Drama", "  Thriller  ", "   "],
            "content_ratings": [
                {
                    "country": "usa",
                    "certifications": [
                        {"value": "PG-13", "source": "tmdb", "release_type": 3},
                        {"value": "  ", "source": "tmdb", "release_type": null}
                    ],
                    "age_rating": 13,
                    "age_rating_source": "tmdb"
                },
                {"country": "deu", "certifications": [], "age_rating": null,
                 "age_rating_source": null}
            ],
            "mdblist": {
                "mdblist_id": "mdb-1",
                "trakt_id": 9001,
                "score": 74.0,
                "score_average": 71.5,
                "age_rating": 13,
                "certification": "PG-13",
                "commonsense": true
            },
            "awards": [
                {"award_qid": "Q1", "award_label": "Fixture Prize", "year": 2025,
                 "recipient_qid": "Q2", "recipient_label": "Fixture Feature",
                 "claim_side": "winner"},
                {"award_qid": "", "award_label": "", "year": null, "recipient_qid": "",
                 "recipient_label": "", "claim_side": ""}
            ]
        })
    }

    #[test]
    fn movie_mapper_carries_the_widened_request_facts() {
        let payload = merge_json(
            merge_json(minimal_movie_item_fields(), widened_smg_fields()),
            json!({"tmdb_vote_average": 7.4, "tmdb_vote_count": 1234}),
        );
        let item: MovieItem = serde_json::from_value(payload).expect("movie item should decode");

        let movie = movie_metadata_from_item(item);

        assert_eq!(
            movie.genres,
            vec!["Drama".to_string(), "Thriller".to_string()]
        );
        // The empty German row carried neither a certification nor an age, so it is dropped
        // rather than stored as a shaped-but-factless entry.
        assert_eq!(movie.content_ratings.len(), 1);
        assert_eq!(movie.content_ratings[0].country, "usa");
        assert_eq!(movie.content_ratings[0].certifications.len(), 1);
        assert_eq!(movie.content_ratings[0].certifications[0].value, "PG-13");
        assert_eq!(
            movie.content_ratings[0].certifications[0].release_type,
            Some(3)
        );
        assert_eq!(movie.content_ratings[0].age_rating, Some(13));
        let mdblist = movie.mdblist.expect("mdblist should map");
        assert_eq!(mdblist.mdblist_id, "mdb-1");
        assert_eq!(mdblist.commonsense, Some(true));
        assert_eq!(mdblist.certification, "PG-13");
        assert_eq!(movie.awards.len(), 1);
        assert_eq!(movie.awards[0].award_label, "Fixture Prize");
        assert_eq!(movie.awards[0].claim_side, "winner");
        assert_eq!(movie.tmdb_vote_average, Some(7.4));
        assert_eq!(movie.tmdb_vote_count, Some(1234));
    }

    #[test]
    fn movie_mapper_defaults_the_widened_facts_when_smg_omits_them() {
        let item: MovieItem =
            serde_json::from_value(minimal_movie_item_fields()).expect("movie item should decode");

        let movie = movie_metadata_from_item(item);

        assert!(movie.genres.is_empty());
        assert!(movie.content_ratings.is_empty());
        assert!(movie.mdblist.is_none());
        assert!(movie.awards.is_empty());
        assert_eq!(movie.tmdb_vote_average, None);
        assert_eq!(movie.tmdb_vote_count, None);
        assert_eq!(movie.name, "Fixture Feature");
    }

    #[test]
    fn series_mapper_carries_the_widened_request_facts() {
        let payload = merge_json(minimal_series_item_fields(), widened_smg_fields());
        let item: SeriesItem = serde_json::from_value(payload).expect("series item should decode");

        let series = series_metadata_from_item(item);

        assert_eq!(
            series.genres,
            vec!["Drama".to_string(), "Thriller".to_string()]
        );
        assert_eq!(series.content_ratings.len(), 1);
        assert_eq!(
            series.content_ratings[0].age_rating_source.as_deref(),
            Some("tmdb")
        );
        assert_eq!(
            series
                .mdblist
                .as_ref()
                .and_then(|mdblist| mdblist.score_average),
            Some(71.5)
        );
        assert_eq!(series.awards.len(), 1);
        assert_eq!(series.awards[0].recipient_label, "Fixture Feature");
    }

    #[test]
    fn series_mapper_defaults_the_widened_facts_when_smg_omits_them() {
        let item: SeriesItem = serde_json::from_value(minimal_series_item_fields())
            .expect("series item should decode");

        let series = series_metadata_from_item(item);

        assert!(series.genres.is_empty());
        assert!(series.content_ratings.is_empty());
        assert!(series.mdblist.is_none());
        assert!(series.awards.is_empty());
        assert_eq!(series.first_aired, "2023-04-05");
    }

    #[test]
    fn series_mapper_reads_tvdb_episode_orders() {
        let payload = merge_json(
            minimal_series_item_fields(),
            json!({
                "episode_orders": [
                    {
                        "season_type": "Official",
                        "entries": [
                            { "tvdb_id": 9001, "season_number": 1, "episode_number": 24, "absolute_number": 24, "name": "Lantern Pass" },
                            { "tvdb_id": 9002, "season_number": 1, "episode_number": 25, "absolute_number": 25, "name": "Salt Marsh Relay" }
                        ]
                    },
                    {
                        "season_type": "alternate",
                        "entries": [
                            { "tvdb_id": 9001, "season_number": 1, "episode_number": 25, "absolute_number": null, "name": "Lantern Pass" },
                            {
                                "tvdb_id": 9002, "season_number": 1, "episode_number": 26, "absolute_number": null,
                                "name": "Salt Marsh Relay", "tmdb_id": null, "aired": "2031-05-02",
                                "runtime_minutes": 22, "overview": "The tide turns.", "image_url": "https://images.example/9002.jpg"
                            }
                        ]
                    },
                    { "season_type": "dvd", "entries": [] }
                ]
            }),
        );
        let item: SeriesItem = serde_json::from_value(payload).expect("series item should decode");

        let series = series_metadata_from_item(item);

        let season_types = series
            .episode_orders
            .iter()
            .map(|order| order.season_type.as_str())
            .collect::<Vec<_>>();
        assert_eq!(season_types, vec!["official", "alternate"]);
        let alternate = series
            .episode_orders
            .iter()
            .find(|order| order.season_type == "alternate")
            .expect("alternate order should survive the mapper");
        assert_eq!(alternate.entries.len(), 2);
        assert_eq!(alternate.entries[0].tvdb_id, 9001);
        assert_eq!(alternate.entries[0].episode_number, Some(25));
        assert_eq!(alternate.entries[0].absolute_number, None);
        assert_eq!(alternate.entries[1].name, "Salt Marsh Relay");
        assert_eq!(alternate.entries[1].aired, "2031-05-02");
        assert_eq!(alternate.entries[1].runtime_minutes, Some(22));
        assert_eq!(alternate.entries[1].overview, "The tide turns.");
        assert_eq!(
            alternate.entries[1].image_url,
            "https://images.example/9002.jpg"
        );
    }

    #[test]
    fn series_mapper_carries_the_contiguous_absolute_scale() {
        let episode =
            |tvdb_id: i64, season: i32, number: i32, raw: &str, contiguous: Option<i32>| {
                json!({
                    "tvdb_id": tvdb_id, "episode_number": number, "season_number": season,
                    "name": "", "aired": "", "runtime_minutes": 24, "is_filler": false,
                    "is_recap": false, "overview": "", "absolute_number": raw,
                    "contiguous_absolute_number": contiguous, "image_url": ""
                })
            };
        let payload = merge_json(
            minimal_series_item_fields(),
            json!({
                "episodes": [
                    episode(8012, 1, 12, "12", Some(12)),
                    episode(8900, 0, 1, "13", None),
                    episode(8013, 1, 13, "14", Some(13))
                ],
                "episode_orders": [{
                    "season_type": "absolute",
                    "entries": [
                        { "tvdb_id": 8013, "season_number": 1, "episode_number": 14, "absolute_number": 14, "contiguous_absolute_number": 13, "name": "" }
                    ]
                }],
                "anime_numbering_bridge": {
                    "generated_on": "2026-09-25",
                    "corroborating_order": null,
                    "seasons": [{
                        "index": 2, "anidb_id": 4242, "anilist_id": null, "mal_id": null,
                        "titles": ["Fixture Serial 2nd Season"],
                        "ranges": [{
                            "community_episode_start": 1, "community_episode_end": 12,
                            "tvdb_season": 1, "tvdb_episode_start": 13, "tvdb_episode_end": 24
                        }],
                        "absolute_start": 14,
                        "contiguous_absolute_start": 13,
                        "episode_count": 12
                    }]
                }
            }),
        );
        let item: SeriesItem = serde_json::from_value(payload).expect("series item should decode");

        let series = series_metadata_from_item(item);

        let contiguous = series
            .episodes
            .iter()
            .map(|episode| {
                (
                    episode.absolute_number.as_str(),
                    episode.contiguous_absolute_number,
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            contiguous,
            vec![("12", Some(12)), ("13", None), ("14", Some(13))]
        );
        assert_eq!(
            series.episode_orders[0].entries[0].contiguous_absolute_number,
            Some(13)
        );
        let bridge = series
            .anime_numbering_bridge
            .expect("bridge should survive the mapper");
        assert_eq!(bridge.seasons[0].absolute_start, Some(14));
        assert_eq!(bridge.seasons[0].contiguous_absolute_start, Some(13));
    }

    #[test]
    fn series_mapper_defaults_the_contiguous_scale_when_smg_omits_it() {
        let payload = merge_json(
            minimal_series_item_fields(),
            json!({
                "episodes": [{
                    "tvdb_id": 8012, "episode_number": 12, "season_number": 1,
                    "name": "", "aired": "", "runtime_minutes": 24, "is_filler": false,
                    "is_recap": false, "overview": "", "absolute_number": "12", "image_url": ""
                }],
                "anime_numbering_bridge": {
                    "generated_on": "2026-09-25",
                    "seasons": [{
                        "index": 1,
                        "ranges": [{ "community_episode_start": 1, "tvdb_season": 1, "tvdb_episode_start": 1 }],
                        "absolute_start": 1
                    }]
                }
            }),
        );
        let item: SeriesItem = serde_json::from_value(payload).expect("series item should decode");

        let series = series_metadata_from_item(item);

        assert_eq!(series.episodes[0].contiguous_absolute_number, None);
        let bridge = series.anime_numbering_bridge.expect("bridge");
        assert_eq!(bridge.seasons[0].contiguous_absolute_start, None);
    }

    #[test]
    fn series_mapper_carries_the_community_layout_fields() {
        let payload = merge_json(
            minimal_series_item_fields(),
            json!({
                "episodes": [],
                "anime_numbering_bridge": {
                    "generated_on": "2026-11-20",
                    "seasons": [
                        {
                            "index": 1, "anidb_id": 9101,
                            "titles": ["Fixture Saga"],
                            "ranges": [{ "community_episode_start": 1, "community_episode_end": 12, "tvdb_season": 1, "tvdb_episode_start": 1, "tvdb_episode_end": 12 }],
                            "season_number": 1,
                            "display_title": "Fixture Saga"
                        },
                        {
                            "index": 2, "anidb_id": 9102,
                            "titles": ["Fixture Saga Part Two"],
                            "ranges": [{ "community_episode_start": 1, "tvdb_season": 1, "tvdb_episode_start": 13 }],
                            "season_number": 2,
                            "display_title": "  "
                        },
                        {
                            "index": 3, "anidb_id": 9103,
                            "titles": [],
                            "ranges": [{ "community_episode_start": 1, "tvdb_season": 2, "tvdb_episode_start": 1 }]
                        }
                    ]
                }
            }),
        );
        let item: SeriesItem = serde_json::from_value(payload).expect("series item should decode");

        let bridge = series_metadata_from_item(item)
            .anime_numbering_bridge
            .expect("bridge should survive the mapper");

        let fields = bridge
            .seasons
            .iter()
            .map(|season| (season.season_number, season.display_title.as_deref()))
            .collect::<Vec<_>>();
        assert_eq!(
            fields,
            vec![
                (Some(1), Some("Fixture Saga")),
                (Some(2), None),
                (None, None)
            ]
        );
        assert!(bridge.has_community_layout());
    }

    #[test]
    fn series_queries_select_the_community_layout_fields() {
        for query in [
            graphql_docs::TITLES_QUERY,
            graphql_docs::METADATA_BULK_QUERY,
        ] {
            let bridge = query
                .split("anime_numbering_bridge")
                .nth(1)
                .expect("query selects the bridge");
            let seasons = bridge.split("anime_movies").next().expect("bridge block");
            assert!(seasons.contains("season_number"));
            assert!(seasons.contains("display_title"));
        }
    }

    #[test]
    fn series_queries_select_the_contiguous_absolute_scale() {
        for query in [
            graphql_docs::TITLES_QUERY,
            graphql_docs::METADATA_BULK_QUERY,
        ] {
            assert!(query.contains("contiguous_absolute_number"));
            assert!(query.contains("contiguous_absolute_start"));
        }
    }

    #[test]
    fn series_mapper_defaults_episode_orders_when_smg_omits_them() {
        let item: SeriesItem = serde_json::from_value(minimal_series_item_fields())
            .expect("series item should decode");

        let series = series_metadata_from_item(item);

        assert!(series.episode_orders.is_empty());
    }

    #[tokio::test]
    async fn get_metadata_bulk_caps_metadata_bulk_requests_at_fifty_combined_ids() {
        let server = MockServer::start().await;
        let request_sizes = Arc::new(Mutex::new(Vec::new()));
        let request_sizes_for_mock = Arc::clone(&request_sizes);
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("metadataBulk"))
            .respond_with(move |request: &Request| {
                let body: serde_json::Value =
                    serde_json::from_slice(&request.body).expect("request json");
                let variables = body
                    .get("variables")
                    .expect("variables")
                    .as_object()
                    .expect("variables object");
                let movie_count = variables
                    .get("movieTvdbIds")
                    .and_then(|value| value.as_array())
                    .map_or_default(Vec::len);
                let series_count = variables
                    .get("seriesTvdbIds")
                    .and_then(|value| value.as_array())
                    .map_or_default(Vec::len);
                request_sizes_for_mock
                    .lock()
                    .expect("request sizes lock")
                    .push((movie_count, series_count));
                ResponseTemplate::new(200).set_body_json(empty_metadata_bulk_payload())
            })
            .expect(2)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        let movie_ids = (1..=30).collect::<Vec<_>>();
        let series_ids = (101..=130).collect::<Vec<_>>();

        client
            .get_metadata_bulk(&movie_ids, &series_ids, "eng")
            .await
            .expect("metadataBulk chunks should succeed");

        let request_sizes = request_sizes.lock().expect("request sizes lock");
        assert_eq!(request_sizes.len(), 2);
        assert!(
            request_sizes
                .iter()
                .all(|(movies, series)| movies + series <= 50)
        );
        assert_eq!(
            request_sizes
                .iter()
                .map(|(movies, series)| movies + series)
                .sum::<usize>(),
            60
        );
    }

    #[tokio::test]
    async fn get_movie_still_uses_single_title_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", OP_GET_MOVIE))
            .respond_with(ResponseTemplate::new(200).set_body_json(movie_payload(909)))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let movie = client
            .get_movie(909, "eng")
            .await
            .expect("single movie request should still work");

        assert_eq!(movie.tvdb_id, Some(909));
        assert_eq!(movie.name, "Fixture Movie");
        assert_eq!(movie.target_key, None);
        assert_fixture_credits(&movie.credits);
    }

    #[tokio::test]
    async fn metadata_bulk_maps_credits_for_movies_and_series() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(format!(
                "\"operationName\":\"{OP_METADATA_BULK}\""
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "metadataBulk": {
                        "movies": [movie_item_payload(101)],
                        "series": [series_item_payload(202)],
                        "missing_movie_tvdb_ids": [],
                        "missing_series_tvdb_ids": []
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_metadata_bulk(&[101], &[202], "eng")
            .await
            .expect("metadataBulk request should succeed");

        assert_fixture_credits(&result.movies.get(&101).expect("bulk movie").credits);
        assert_fixture_credits(&result.series.get(&202).expect("bulk series").credits);
    }

    #[tokio::test]
    async fn metadata_responses_without_credits_map_to_an_empty_list() {
        let server = MockServer::start().await;
        let mut payload = movie_item_payload(909);
        payload
            .as_object_mut()
            .expect("movie payload object")
            .remove("credits");
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", OP_GET_MOVIE))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "movie": { "movie": payload } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let movie = client
            .get_movie(909, "eng")
            .await
            .expect("movie request should succeed without credits");

        assert!(movie.credits.is_empty());
    }

    #[tokio::test]
    async fn title_watch_providers_reads_the_asked_title_for_the_asked_country() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param(
                "operationName",
                super::OP_TITLE_WATCH_PROVIDERS,
            ))
            .and(wiremock::matchers::query_param_contains("variables", "\"watchRegion\":\"DE\""))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "titles": {
                    "movies": [
                        { "id": 7, "watch_providers": [
                            { "provider_id": 1, "name": "Other Title", "access_type": "flatrate" }
                        ] },
                        { "id": 42, "watch_providers": [
                            { "provider_id": 8, "name": "Fixture Stream", "access_type": "flatrate" },
                            { "provider_id": 2, "name": "Fixture Rentals", "access_type": "rent" },
                            { "provider_id": 2, "name": "Fixture Rentals", "access_type": "buy" },
                            { "provider_id": 3, "name": "Fixture Ads", "access_type": "ads" },
                            { "provider_id": 4, "name": " ", "access_type": "buy" }
                        ] }
                    ],
                    "series": []
                } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let providers = client
            .title_watch_providers(42, "eng", "DE")
            .await
            .expect("watch providers request should succeed");

        let provider = |provider_id, name: &str, access| TitleWatchProvider {
            provider_id,
            name: name.into(),
            access,
        };
        assert_eq!(
            providers,
            vec![
                provider(8, "Fixture Stream", TitleWatchAccess::Stream),
                provider(2, "Fixture Rentals", TitleWatchAccess::Rent),
                provider(2, "Fixture Rentals", TitleWatchAccess::Buy),
            ],
            "the asked title's offers, in order, without the unknown kind and the unnamed one"
        );
    }

    #[tokio::test]
    async fn title_trailers_reads_the_asked_title_in_gateway_order() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLE_TRAILERS))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "titles": {
                    "movies": [],
                    "series": [
                        { "id": 7, "trailers": [
                            { "site": "youtube", "key": "other", "url": "https://example.test/other" }
                        ] },
                        { "id": 42, "trailers": [
                            { "site": "youtube", "key": "abc", "url": "https://example.test/abc",
                              "language": "en", "name": "Official Trailer", "type": "trailer",
                              "official": true },
                            { "site": "", "key": "", "url": "https://example.test/clip",
                              "language": null, "name": null, "type": "featurette",
                              "official": null },
                            { "site": "vimeo", "key": "9", "url": " ", "type": "teaser" }
                        ] }
                    ]
                } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let trailers = client
            .title_trailers(42, "eng")
            .await
            .expect("trailers request should succeed");

        assert_eq!(
            trailers,
            vec![
                TitleTrailer {
                    site: TitleTrailerSite::Youtube,
                    key: "abc".into(),
                    url: "https://example.test/abc".into(),
                    language: Some("en".into()),
                    name: Some("Official Trailer".into()),
                    kind: Some(TitleTrailerKind::Trailer),
                    official: Some(true),
                },
                TitleTrailer {
                    site: TitleTrailerSite::Other,
                    key: String::new(),
                    url: "https://example.test/clip".into(),
                    language: None,
                    name: None,
                    kind: None,
                    official: None,
                },
            ],
            "the asked title's trailers, in order, without the one that has no link"
        );
    }

    async fn title_panel_answer(
        titles: serde_json::Value,
        include_card: bool,
    ) -> Option<scryer_application::TitlePanel> {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLE_PANEL))
            .and(wiremock::matchers::query_param_contains(
                "variables",
                "\"watchRegion\":\"DE\"",
            ))
            .and(wiremock::matchers::query_param_contains(
                "variables",
                format!("\"includeCard\":{include_card}"),
            ))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "titles": titles } })),
            )
            .expect(1)
            .mount(&server)
            .await;
        unsigned_gateway_client(format!("{}/graphql", server.uri()))
            .title_panel(&scryer_application::TitlePanelRequest {
                smg_title_id: 42,
                entity: scryer_application::MetadataEntity::Series,
                language: "eng",
                watch_region: "DE",
                include_card,
            })
            .await
            .expect("title panel request should succeed")
    }

    #[tokio::test]
    async fn title_panel_reads_a_title_s_media_in_one_answer() {
        let panel = title_panel_answer(
            json!({
                "movies": [],
                "series": [{
                    "id": 42, "slug": "fixture-harbor", "status": "Continuing",
                    "runtime_minutes": 50, "studio": "Fixture Network",
                    "seasons": [{ "number": 0 }, { "number": 1 }, { "number": 2 }],
                    "credits": [{ "kind": "actor", "person_id": "p1", "person_name": "Ada Example" }],
                    "trailers": [{
                        "site": "YouTube", "key": "abc", "url": "https://example.test/abc",
                        "language": null, "name": null, "type": null, "official": null
                    }],
                    "watch_providers": [
                        { "provider_id": 8, "name": "Fixture Stream", "access_type": "flatrate" }
                    ]
                }],
                "redirects": []
            }),
            false,
        )
        .await
        .expect("the gateway knows the title");

        assert_eq!(panel.card, None);
        let media = panel.media;
        assert_eq!(media.smg_title_id, Some(42));
        assert_eq!(media.slug.as_deref(), Some("fixture-harbor"));
        assert_eq!(media.status.as_deref(), Some("Continuing"));
        assert_eq!(media.runtime_minutes, Some(50));
        assert_eq!(media.studio.as_deref(), Some("Fixture Network"));
        assert_eq!(media.season_count, Some(2), "specials are not a season");
        assert_eq!(media.credits.len(), 1);
        assert_eq!(
            media.trailers,
            vec![TitleTrailer {
                site: TitleTrailerSite::Youtube,
                key: "abc".into(),
                url: "https://example.test/abc".into(),
                language: None,
                name: None,
                kind: None,
                official: None,
            }],
            "a trailer whose kind the source does not state is kept"
        );
        assert_eq!(
            media.watch_providers,
            vec![TitleWatchProvider {
                provider_id: 8,
                name: "Fixture Stream".into(),
                access: TitleWatchAccess::Stream,
            }]
        );
    }

    #[tokio::test]
    async fn title_panel_follows_a_merged_title_and_reads_its_card() {
        let panel = title_panel_answer(
            json!({
                "movies": [{
                    "id": 43, "slug": "", "status": "Released", "runtime_minutes": 0,
                    "studio": " ", "credits": [], "trailers": [], "watch_providers": [],
                    "tvdb_id": null, "tmdb_id": 9001, "imdb_id": "", "name": "Fixture Harbor",
                    "sort_title": "fixture harbor", "original_language": "en", "year": 0,
                    "overview": "A harbor.", "poster_url": "https://example.test//poster.jpg",
                    "is_adult": true,
                    "external_ids": [{ "source": "tmdb", "kind": "movie", "id": "9001" }],
                    "content_ratings": [{
                        "country": "DE",
                        "certifications": [{ "value": "16", "source": "tmdb", "release_type": null }],
                        "age_rating": 16, "age_rating_source": "tmdb"
                    }],
                    "canonical_tags": [], "rating": 7.5, "rating_sources": ["tmdb"],
                    "external_ratings": [],
                    "artworks": [{
                        "kind": "background", "url": "https://example.test/backdrop.jpg", "rank": 0
                    }]
                }],
                "series": [],
                "redirects": [{ "from_id": 42, "to_id": 43 }]
            }),
            true,
        )
        .await
        .expect("the title it was merged into");

        assert_eq!(panel.media.smg_title_id, Some(43));
        assert_eq!(panel.media.slug, None);
        assert_eq!(panel.media.runtime_minutes, None);
        assert_eq!(panel.media.studio, None);
        assert_eq!(panel.media.season_count, None);
        let card = panel.card.expect("the card was asked for");
        assert_eq!(card.smg_id, Some(43));
        assert_eq!(card.tmdb_id, Some(9001));
        assert_eq!(card.imdb_id, None);
        assert_eq!(card.name, "Fixture Harbor");
        assert_eq!(card.year, None);
        assert_eq!(card.poster_url, "https://example.test/poster.jpg");
        assert_eq!(
            card.background_url.as_deref(),
            Some("https://example.test/backdrop.jpg")
        );
        assert!(card.is_adult);
        assert_eq!(card.ratings.rating, Some(7.5));
        assert_eq!(card.content_ratings.len(), 1);
    }

    #[tokio::test]
    async fn title_panel_of_an_unknown_title_is_none() {
        let panel = title_panel_answer(
            json!({ "movies": [], "series": [], "missing_ids": [42], "redirects": [] }),
            false,
        )
        .await;
        assert_eq!(panel, None);
    }

    #[test]
    fn metadata_documents_request_the_full_credit_selection() {
        let queries = [
            graphql_docs::METADATA_BULK_QUERY,
            graphql_docs::GET_MOVIE_QUERY,
            graphql_docs::TITLES_QUERY,
            graphql_docs::TITLE_PANEL_QUERY,
        ];

        for query in queries {
            assert!(query.contains("credits {"));
            for field in [
                "kind",
                "person_id",
                "person_name",
                "person_original_name",
                "person_image_url",
                "person_source",
                "person_external_id",
                "character_name",
                "language",
                "billing_order",
                "episode_count",
            ] {
                assert!(query.contains(field), "{field} must be requested");
            }
        }
        // metadataBulk selects credits on both the movie and the series fragment.
        assert_eq!(
            graphql_docs::METADATA_BULK_QUERY
                .matches("credits {")
                .count(),
            2
        );
    }

    #[tokio::test]
    async fn apq_oversized_encoded_variables_use_post_without_losing_refs() {
        let server = MockServer::start().await;
        let variables = json!({"refs": Vec::from_fn(43, |id| json!({
            "id": id,
            "externalIds": (0..21).map(|external| json!({
                "source":"mal", "kind":"anime", "id":format!("{id}-{external}")
            })).collect::<Vec<_>>()
        })), "kind":"anime", "createMissing":true});
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        let payload = json!({"operationName": "ResolveTitles", "query":"query ResolveTitles { fixture }",
            "variables":variables, "extensions":{"persistedQuery":{"version":1,"sha256Hash":"fixture-hash"}}});
        let mut encoded = reqwest::Url::parse(&format!("{}/graphql", server.uri())).unwrap();
        encoded
            .query_pairs_mut()
            .append_pair("variables", &variables.to_string());
        assert!(encoded.as_str().len() > 65_535);
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(wiremock::matchers::body_json(payload))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data":{"fixture":true}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let result: serde_json::Value = client
            .execute_graphql_apq(
                "ResolveTitles",
                "query ResolveTitles { fixture }",
                "fixture-hash",
                &variables,
            )
            .await
            .unwrap();
        assert_eq!(result, json!({"fixture":true}));
    }

    #[tokio::test]
    async fn apq_get_includes_operation_name() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", OP_SEARCH_TVDB))
            .respond_with(ResponseTemplate::new(200).set_body_json(search_tvdb_payload()))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let data: SearchTvdbResponse = client
            .execute_graphql_apq(
                OP_SEARCH_TVDB,
                graphql_docs::SEARCH_TVDB_QUERY,
                &client.search_hash,
                &json!({
                    "query": "Fixture Query",
                    "type": "movie",
                    "limit": 10,
                    "year": null,
                }),
            )
            .await
            .expect("APQ GET should succeed");

        assert!(data.search_tvdb.results.is_empty());
    }

    #[tokio::test]
    async fn apq_registration_post_includes_operation_name() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", OP_SEARCH_TVDB))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(persisted_query_not_found_payload()),
            )
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("\"operationName\":\"SearchTvdb\""))
            .respond_with(ResponseTemplate::new(200).set_body_json(search_tvdb_payload()))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let data: SearchTvdbResponse = client
            .execute_graphql_apq(
                OP_SEARCH_TVDB,
                graphql_docs::SEARCH_TVDB_QUERY,
                &client.search_hash,
                &json!({
                    "query": "Fixture Query",
                    "type": "movie",
                    "limit": 10,
                    "year": null,
                }),
            )
            .await
            .expect("APQ registration should succeed");

        assert!(data.search_tvdb.results.is_empty());
    }

    #[tokio::test]
    async fn discover_public_feed_uses_signed_apq_post_and_preserves_input() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(|request: &Request| {
                assert_v2_signed_request(request);
                let payload: serde_json::Value = serde_json::from_slice(&request.body)
                    .expect("public feed request should contain JSON");
                assert_eq!(payload["operationName"], OP_DISCOVER_PUBLIC_FEED);
                assert_eq!(payload["query"], graphql_docs::DISCOVER_PUBLIC_FEED_QUERY);
                assert_eq!(
                    payload["extensions"]["persistedQuery"]["sha256Hash"],
                    apq_hash(graphql_docs::DISCOVER_PUBLIC_FEED_QUERY)
                );
                assert_eq!(
                    payload["variables"]["input"],
                    json!({
                        "region": "CA",
                        "language": "fra",
                        "sectionTypes": ["TRENDING", "POPULAR"],
                        "limitPerSection": 17,
                        "includeUnresolved": true,
                        "fullSections": true,
                    })
                );
                ResponseTemplate::new(200).set_body_json(json!({
                    "data": {
                        "discoverPublicFeed": {
                            "subject_keys": [],
                            "generated_at": "2026-06-25T00:00:00Z",
                            "sections": []
                        }
                    }
                }))
            })
            .expect(1)
            .mount(&server)
            .await;
        let client = signed_gateway_client(format!("{}/graphql", server.uri())).await;

        let data = client
            .discover_public_feed(&DiscoveryPublicFeedInput {
                region: "CA".to_string(),
                language: "fra".to_string(),
                section_types: vec!["TRENDING".to_string(), "POPULAR".to_string()],
                limit_per_section: 17,
                include_unresolved: true,
                full_sections: true,
            })
            .await
            .expect("discovery feed should succeed through signed APQ POST");

        assert!(data.sections.is_empty());
    }

    #[tokio::test]
    async fn discover_public_feed_auth_failure_never_downgrades_to_anonymous_get() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(|request: &Request| {
                assert_v2_signed_request(request);
                ResponseTemplate::new(401).set_body_string("auth rejected")
            })
            .expect(1)
            .mount(&server)
            .await;
        let client = signed_gateway_client(format!("{}/graphql", server.uri())).await;

        let error = client
            .discover_public_feed(&DiscoveryPublicFeedInput {
                region: "US".to_string(),
                language: "eng".to_string(),
                section_types: Vec::new(),
                limit_per_section: 25,
                include_unresolved: false,
                full_sections: true,
            })
            .await
            .expect_err("an auth rejection must not fall back to an anonymous request");
        assert_matches!(
            error,
            AppError::Repository(message) | AppError::RepositoryFailure { message, .. }
                if message == "SMG instance auth enrollment failed: SMG enrollment persistence is not implemented for this datastore engine"
        );

        let requests = server
            .received_requests()
            .await
            .expect("auth failure request should be captured");
        assert_eq!(requests.len(), 1);
        assert!(
            requests
                .iter()
                .all(|request| request.method.as_str() == "POST")
        );
        assert!(
            requests
                .iter()
                .all(|request| header_value(request, "x-scryer-signature").is_some())
        );
    }

    #[tokio::test]
    async fn discover_public_feed_requires_configured_instance_auth_before_http() {
        let server = MockServer::start().await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let error = client
            .discover_public_feed(&DiscoveryPublicFeedInput {
                region: "US".to_string(),
                language: "eng".to_string(),
                section_types: Vec::new(),
                limit_per_section: 25,
                include_unresolved: false,
                full_sections: true,
            })
            .await
            .expect_err("public discovery must require configured instance auth");
        assert_matches!(
            error,
            AppError::Repository(message) | AppError::RepositoryFailure { message, .. }
                if message == "metadata gateway discovery requests require configured instance auth enrollment"
        );
        assert!(
            server
                .received_requests()
                .await
                .expect("discovery requests should be captured")
                .is_empty()
        );
    }

    fn one_added_subject_input() -> DiscoveryContextChangesInput {
        DiscoveryContextChangesInput {
            context_subject_keys: vec!["tvdb:series:1".to_string()],
            changed_subjects: vec![DiscoveryContextChangedSubjectInput {
                subject: DiscoverySubjectInput {
                    key: Some("tvdb:series:1".to_string()),
                    ..Default::default()
                },
                change_type: DiscoveryContextChangeType::Added,
                previous_subject: None,
            }],
            previous_context_fingerprint: Some("previous".to_string()),
            region: "US".to_string(),
            language: "eng".to_string(),
            max_items: 50,
            include_owned: true,
            include_unresolved: false,
            context_fingerprint: Some("current".to_string()),
            medium_mix: DiscoveryContextMediumMixInput {
                live_action: 1,
                animation: 0,
                anime: 0,
            },
        }
    }

    #[tokio::test]
    async fn a_changes_answer_decodes_how_close_each_match_is() {
        let gateway_item = |closeness: Option<serde_json::Value>| {
            let mut item = serde_json::to_value(scryer_application::DiscoveryTitle {
                target_key: "tmdb:movie:1".to_string(),
                target_kind: "movie".to_string(),
                matched_subject_keys: vec![
                    "tvdb:series:1".to_string(),
                    "tvdb:series:2".to_string(),
                ],
                ..Default::default()
            })
            .expect("a discovery title serializes");
            let fields = item.as_object_mut().expect("a title is an object");
            match closeness {
                Some(closeness) => {
                    fields.insert("matched_subject_closeness".to_string(), closeness);
                }
                None => {
                    fields.remove("matched_subject_closeness");
                }
            }
            item
        };
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(
                "\"operationName\":\"DiscoveryContextChanges\"",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "discoveryContextChanges": {
                        "status": "COMPLETE",
                        "retry_after_seconds": 5,
                        "generated_at": "2026-06-25T00:00:00Z",
                        "context_fingerprint": "current",
                        "previous_context_fingerprint": "previous",
                        "discovery_index_watermark": "test",
                        "context_subject_count": 1,
                        "changed_subject_count": 1,
                        "resolved_changed_subject_keys": ["tvdb:series:1"],
                        "removed_subject_keys": [],
                        "affected_target_keys": [],
                        "items": [
                            gateway_item(Some(json!([0.75, 1]))),
                            gateway_item(Some(serde_json::Value::Null)),
                            gateway_item(None),
                            gateway_item(Some(json!([0.5]))),
                        ]
                    }
                }
            })))
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let answer = client
            .discovery_context_changes(&one_added_subject_input())
            .await
            .expect("the answer should decode");

        // A list that does not line up decodes as sent: it is ignored where
        // values are paired with their keys.
        assert_eq!(
            answer
                .items
                .into_iter()
                .map(|item| item.matched_subject_closeness)
                .collect::<Vec<_>>(),
            [Some(vec![0.75, 1.0]), None, None, Some(vec![0.5])]
        );
    }

    #[tokio::test]
    async fn discovery_context_changes_uses_post_apq_and_serializes_change_type() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(
                "\"operationName\":\"DiscoveryContextChanges\"",
            ))
            .and(body_string_contains("\"changeType\":\"ADDED\""))
            .and(body_string_contains(
                "\"contextSubjectKeys\":[\"tvdb:series:1\"]",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "discoveryContextChanges": {
                        "status": "COMPLETE",
                        "retry_after_seconds": 5,
                        "generated_at": "2026-06-25T00:00:00Z",
                        "context_fingerprint": "current",
                        "previous_context_fingerprint": "previous",
                        "discovery_index_watermark": "test",
                        "context_subject_count": 1,
                        "changed_subject_count": 1,
                        "resolved_changed_subject_keys": ["tvdb:series:1"],
                        "removed_subject_keys": [],
                        "affected_target_keys": [],
                        "items": []
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let data = client
            .discovery_context_changes(&one_added_subject_input())
            .await
            .expect("incremental discovery reload should succeed through APQ POST");

        assert_eq!(data.status, "COMPLETE");
        assert_eq!(data.resolved_changed_subject_keys, vec!["tvdb:series:1"]);
    }

    #[test]
    fn apq_cache_key_uses_blake3_variables_digest() {
        let variables_str = r#"{"query":"Fixture Query","type":"movie","limit":10,"year":null}"#;
        let variables_digest = blake3::hash(variables_str.as_bytes()).to_hex().to_string();

        let key = apq_cache_key(OP_SEARCH_TVDB, "query-hash", variables_str);

        assert_eq!(
            key,
            format!("{OP_SEARCH_TVDB}:query-hash:blake3:{variables_digest}")
        );
        assert!(!key.contains(variables_str));
    }

    #[test]
    fn apq_hash_uses_query_string_only() {
        let query = graphql_docs::SEARCH_TVDB_QUERY;

        assert_eq!(apq_hash(query), sha256_hex(query));
        assert_ne!(
            apq_hash(query),
            sha256_hex(&format!("{OP_SEARCH_TVDB}:{query}"))
        );
        assert_ne!(
            apq_hash(query),
            sha256_hex(&format!("{query}:{{\"query\":\"Fixture Query\"}}"))
        );
    }

    #[test]
    fn apq_get_request_target_preserves_encoded_query() {
        let mut url = reqwest::Url::parse("https://smg.example/graphql").expect("url");
        url.query_pairs_mut()
            .append_pair("operationName", OP_SEARCH_TVDB)
            .append_pair(
                "extensions",
                "{\"persistedQuery\":{\"sha256Hash\":\"abc\"}}",
            )
            .append_pair("variables", "{\"query\":\"Fixture Query\"}");

        let target = canonical_request_path_and_query(&url);

        assert!(target.starts_with("/graphql?"));
        assert!(target.contains("operationName=SearchTvdb"));
        assert!(target.contains("extensions=%7B%22persistedQuery%22%3A"));
        assert!(target.contains("variables=%7B%22query%22%3A%22Fixture+Query%22%7D"));
    }

    #[test]
    fn canonical_request_host_includes_final_request_port() {
        let url = reqwest::Url::parse("http://127.0.0.1:43210/graphql").expect("url");
        let ipv6_url = reqwest::Url::parse("http://[::1]:43210/graphql").expect("ipv6 url");

        assert_eq!(canonical_request_host(&url).unwrap(), "127.0.0.1:43210");
        assert_eq!(canonical_request_host(&ipv6_url).unwrap(), "[::1]:43210");
    }

    #[tokio::test]
    async fn v2_signed_graphql_post_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(|request: &Request| {
                assert_v2_signed_request(request);
                ResponseTemplate::new(200).set_body_json(search_tvdb_payload())
            })
            .expect(1)
            .mount(&server)
            .await;
        let client = signed_gateway_client(format!("{}/graphql", server.uri())).await;

        let data: SearchTvdbResponse = client
            .execute_graphql(&json!({
                "query": graphql_docs::SEARCH_TVDB_QUERY,
                "variables": {
                    "query": "Fixture Query",
                    "type": "movie",
                    "limit": 10,
                    "year": null,
                },
            }))
            .await
            .expect("signed GraphQL POST should succeed");

        assert!(data.search_tvdb.results.is_empty());
    }

    #[tokio::test]
    async fn v2_signed_apq_get_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", OP_SEARCH_TVDB))
            .respond_with(|request: &Request| {
                assert_v2_signed_request(request);
                ResponseTemplate::new(200).set_body_json(search_tvdb_payload())
            })
            .expect(1)
            .mount(&server)
            .await;
        let client = signed_gateway_client(format!("{}/graphql", server.uri())).await;

        let data: SearchTvdbResponse = client
            .execute_graphql_apq(
                OP_SEARCH_TVDB,
                graphql_docs::SEARCH_TVDB_QUERY,
                &client.search_hash,
                &json!({
                    "query": "Fixture Query",
                    "type": "movie",
                    "limit": 10,
                    "year": null,
                }),
            )
            .await
            .expect("signed APQ GET should succeed");

        assert!(data.search_tvdb.results.is_empty());
    }

    #[tokio::test]
    async fn v2_signed_version_compatibility_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/version-compatibility"))
            .respond_with(|request: &Request| {
                assert_v2_signed_request(request);
                ResponseTemplate::new(200).set_body_json(json!({
                    "compatibility": null,
                    "update": null,
                }))
            })
            .expect(1)
            .mount(&server)
            .await;

        let auth = test_instance_auth();
        let http = scryer_outbound_http::smg_reqwest_client();
        let url = reqwest::Url::parse(&format!("{}/api/version-compatibility", server.uri()))
            .expect("version compatibility URL");
        let body_bytes =
            serde_json::to_vec(&json!({ "version": "fixture" })).expect("compatibility body");
        let response = apply_instance_auth_headers_with_nonce(
            http.post(url.clone())
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body_bytes.clone()),
            &auth,
            reqwest::Method::POST.as_str(),
            &url,
            &body_bytes,
            None,
        )
        .await
        .expect("signed version compatibility request")
        .send()
        .await
        .expect("version compatibility response");

        assert_eq!(response.status(), reqwest::StatusCode::OK);
    }

    #[tokio::test]
    async fn reused_v2_nonce_is_rejected_by_mock() {
        let server = MockServer::start().await;
        let seen = Arc::new(Mutex::new(std::collections::HashSet::<String>::new()));
        let seen_for_mock = seen.clone();
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .respond_with(move |request: &Request| {
                assert_v2_signed_request(request);
                let key_id = header_value(request, "x-scryer-key-id").unwrap_or_default();
                let nonce = header_value(request, "x-scryer-nonce").unwrap_or_default();
                let key = format!("{key_id}:{nonce}");
                let mut seen = seen_for_mock.lock().expect("seen nonce lock");
                if seen.insert(key) {
                    ResponseTemplate::new(200).set_body_json(search_tvdb_payload())
                } else {
                    ResponseTemplate::new(401).set_body_string("reused nonce")
                }
            })
            .expect(2)
            .mount(&server)
            .await;
        let auth = test_instance_auth();
        let client = scryer_outbound_http::smg_reqwest_client();
        let url = reqwest::Url::parse(&format!("{}/graphql", server.uri())).expect("url");

        let first = apply_instance_auth_headers_with_nonce(
            client.get(url.clone()),
            &auth,
            reqwest::Method::GET.as_str(),
            &url,
            &[],
            Some("fixed-nonce".to_string()),
        )
        .await
        .expect("first signed request")
        .send()
        .await
        .expect("first response");
        let second = apply_instance_auth_headers_with_nonce(
            client.get(url.clone()),
            &auth,
            reqwest::Method::GET.as_str(),
            &url,
            &[],
            Some("fixed-nonce".to_string()),
        )
        .await
        .expect("second signed request")
        .send()
        .await
        .expect("second response");

        assert_eq!(first.status(), reqwest::StatusCode::OK);
        assert_eq!(second.status(), reqwest::StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn missing_v2_nonce_is_rejected_by_mock() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .respond_with(|request: &Request| {
                if header_value(request, "x-scryer-auth-version") == Some("pqsig-v2")
                    && header_value(request, "x-scryer-nonce").is_none()
                {
                    ResponseTemplate::new(401).set_body_string("missing nonce")
                } else {
                    ResponseTemplate::new(200).set_body_json(search_tvdb_payload())
                }
            })
            .expect(1)
            .mount(&server)
            .await;

        let response = scryer_outbound_http::smg_reqwest_client()
            .get(format!("{}/graphql", server.uri()))
            .header("X-Scryer-Auth-Version", "pqsig-v2")
            .header("X-Scryer-Key-Id", "fixture-key")
            .header("X-Scryer-Timestamp", "123")
            .header("X-Scryer-Signature", "fixture-signature")
            .send()
            .await
            .expect("mock response");

        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn title_recommendations_query_uses_related_title_rating_provenance() {
        assert!(graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("rating_sources"));
        assert!(graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("rating_provenance"));
        assert!(graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("rating_source"));
        assert!(graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("metadata_source"));
        assert!(graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("external_ids"));
        assert!(!graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("external_ratings"));
    }

    fn title_recommendations_input(key: &str) -> TitleRecommendationsInput {
        TitleRecommendationsInput {
            subject: DiscoverySubjectInput {
                key: Some(key.to_string()),
                ..Default::default()
            },
            limit: 24,
            language: "eng".to_string(),
            include_unresolved: true,
            ..Default::default()
        }
    }

    #[test]
    fn title_recommendations_batch_selects_what_the_single_document_selects() {
        let tokens = |text: &str| {
            text.split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let single = graphql_docs::TITLE_RECOMMENDATIONS_QUERY;
        let selection_start = single.find("subject_key").expect("single selection");
        let batch = super::build_title_recommendations_batch_query(2).expect("batch document");
        let (operation, fragment) = batch
            .split_once("fragment RecommendationsOfTitle on DiscoveryRelatedResult {")
            .expect("shared selection");

        // The single document closes the operation after the field.
        let mut selected = tokens(&single[selection_start..]);
        assert_eq!(selected.pop().as_deref(), Some("}"));
        assert_eq!(tokens(fragment), selected);
        assert_eq!(
            tokens(operation),
            tokens(
                "query TitleRecommendationsBatch(
                  $subject0: DiscoverySubjectInput!
                  $subject1: DiscoverySubjectInput!
                  $query: String!
                  $limit: Int!
                  $language: String!
                  $includeUnresolved: Boolean!
                  $relationTypes: [String!]
                  $includeGroups: Boolean!
                ) {
                  r0: titleRecommendations(
                    subject: $subject0
                    query: $query
                    limit: $limit
                    language: $language
                    includeUnresolved: $includeUnresolved
                    relationTypes: $relationTypes
                  ) { ...RecommendationsOfTitle }
                  r1: titleRecommendations(
                    subject: $subject1
                    query: $query
                    limit: $limit
                    language: $language
                    includeUnresolved: $includeUnresolved
                    relationTypes: $relationTypes
                  ) { ...RecommendationsOfTitle }
                }"
            )
        );
    }

    /// Answers a recommendations batch with one empty result per subject.
    async fn mount_title_recommendations_batches(server: &MockServer) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(|request: &Request| {
                let payload: serde_json::Value = serde_json::from_slice(&request.body)
                    .expect("recommendations batch should contain JSON");
                let query = payload["query"].as_str().expect("query text");
                let data = (0..query.matches(": titleRecommendations(").count())
                    .map(|index| {
                        assert!(query.contains(&format!("r{index}: titleRecommendations(")));
                        (
                            format!("r{index}"),
                            json!({
                                "subject_key":
                                    payload["variables"][format!("subject{index}")]["key"],
                                "query": "",
                                "generated_at": "2026-01-02T00:00:00Z",
                                "results": []
                            }),
                        )
                    })
                    .collect::<serde_json::Map<_, _>>();
                ResponseTemplate::new(200).set_body_json(json!({ "data": data }))
            })
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn title_recommendations_batch_asks_for_every_title_in_one_request() {
        let server = MockServer::start().await;
        mount_title_recommendations_batches(&server).await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        let keys = ["tmdb:movie:1", "tmdb:movie:2", "tmdb:movie:3"];

        let answers = client
            .title_recommendations_batch(&keys.map(title_recommendations_input))
            .await
            .expect("recommendations batch should succeed");

        assert_eq!(
            answers
                .iter()
                .map(|answer| answer.subject_key.as_str())
                .collect::<Vec<_>>(),
            keys
        );
        let requests = server.received_requests().await.expect("requests");
        assert_eq!(requests.len(), 1);
        let payload: serde_json::Value =
            serde_json::from_slice(&requests[0].body).expect("request JSON");
        assert_eq!(
            payload["operationName"],
            super::OP_TITLE_RECOMMENDATIONS_BATCH
        );
        assert!(payload.get("extensions").is_none());
        assert_eq!(
            payload["variables"],
            json!({
                "subject0": { "key": "tmdb:movie:1" },
                "subject1": { "key": "tmdb:movie:2" },
                "subject2": { "key": "tmdb:movie:3" },
                "query": "",
                "limit": 24,
                "language": "eng",
                "includeUnresolved": true,
                "includeGroups": true
            })
        );
    }

    #[tokio::test]
    async fn title_recommendations_batch_stays_within_the_gateways_root_fields() {
        let server = MockServer::start().await;
        mount_title_recommendations_batches(&server).await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        // Nothing to ask, and titles that ask for different things.
        assert!(
            client
                .title_recommendations_batch(&[])
                .await
                .expect("empty batch")
                .is_empty()
        );
        let mixed = client
            .title_recommendations_batch(&[
                title_recommendations_input("tmdb:movie:1"),
                TitleRecommendationsInput {
                    limit: 25,
                    ..title_recommendations_input("tmdb:movie:2")
                },
            ])
            .await;
        assert!(matches!(mixed, Err(AppError::Validation(_))));
        assert!(
            server
                .received_requests()
                .await
                .expect("requests")
                .is_empty()
        );

        let keys = (0..12)
            .map(|index| format!("tmdb:movie:{index}"))
            .collect::<Vec<_>>();
        let inputs = keys
            .iter()
            .map(|key| title_recommendations_input(key))
            .collect::<Vec<_>>();
        let answers = client
            .title_recommendations_batch(&inputs)
            .await
            .expect("recommendations batch should succeed");
        assert_eq!(
            answers
                .into_iter()
                .map(|answer| answer.subject_key)
                .collect::<Vec<_>>(),
            keys
        );
        let roots = server
            .received_requests()
            .await
            .expect("requests")
            .iter()
            .map(|request| {
                String::from_utf8_lossy(&request.body)
                    .matches(": titleRecommendations(")
                    .count()
            })
            .collect::<Vec<_>>();
        assert_eq!(roots, [10, 2]);
    }

    #[tokio::test]
    async fn title_recommendations_asks_for_one_relation_ungrouped() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(|request: &Request| {
                let payload: serde_json::Value = serde_json::from_slice(&request.body)
                    .expect("recommendations request should contain JSON");
                assert_eq!(payload["operationName"], super::OP_TITLE_RECOMMENDATIONS);
                assert_eq!(payload["variables"]["relationTypes"], json!(["collection"]));
                assert_eq!(payload["variables"]["includeGroups"], json!(false));
                assert_eq!(payload["variables"]["limit"], json!(100));
                ResponseTemplate::new(200).set_body_json(json!({
                    "data": { "titleRecommendations": {
                        "subject_key": "tmdb:movie:1",
                        "query": "",
                        "generated_at": "2026-01-02T00:00:00Z",
                        "results": [{
                            "target_key": "tmdb:movie:2",
                            "target_kind": "movie",
                            "resolved": true,
                            "display_title": "Synthetic Second Film",
                            "original_title": "",
                            "year": 2004,
                            "poster_path": "",
                            "poster_url": "",
                            "overview": "",
                            "content_type": "movie",
                            "rating": null,
                            "background_url": "",
                            "relation_types": ["collection"],
                            "relation_subtypes": ["collection:tmdb:500"],
                            "source_count": 1,
                            "edge_count": 1,
                            "relation_count": 1,
                            "source_subject_count": 1,
                            "rank_score": 0.5,
                            "best_source": "tmdb.collection"
                        }]
                    } }
                }))
            })
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let answer = client
            .title_recommendations(&TitleRecommendationsInput {
                subject: DiscoverySubjectInput {
                    key: Some("tmdb:movie:1".to_string()),
                    ..Default::default()
                },
                query: String::new(),
                limit: 100,
                language: "eng".to_string(),
                include_unresolved: true,
                relation: Some(TitleRecommendationRelation::Collection),
            })
            .await
            .expect("recommendations request should succeed");

        assert_eq!(answer.results.len(), 1);
        assert_eq!(answer.results[0].target_key, "tmdb:movie:2");
        assert_eq!(answer.results[0].year, Some(2004));
        assert_eq!(
            answer.results[0].relation_subtypes,
            vec!["collection:tmdb:500".to_string()]
        );
        assert_eq!(answer.results[0].group_id, None);
        assert!(answer.groups.is_empty());
    }

    #[test]
    fn title_recommendations_response_maps_groups_and_group_ids() {
        assert!(graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("group_id"));
        assert!(graphql_docs::TITLE_RECOMMENDATIONS_QUERY.contains("groups @include"));
        let title = |target_key: &str, group_id: serde_json::Value| {
            json!({
                "target_key": target_key,
                "target_kind": "movie",
                "resolved": true,
                "resolved_title_id": "",
                "display_title": format!("Fixture {target_key}"),
                "original_title": "",
                "poster_path": "",
                "poster_url": "",
                "overview": "",
                "content_type": "movie",
                "rating": null,
                "background_url": "",
                "source_count": 1,
                "edge_count": 1,
                "relation_count": 1,
                "source_subject_count": 1,
                "rank_score": 0.5,
                "best_source": "tmdb",
                "tmdb_collection_id": null,
                "group_id": group_id,
            })
        };
        let response: super::TitleRecommendationsResponse = serde_json::from_value(json!({
            "titleRecommendations": {
                "subject_key": "tmdb:movie:1",
                "query": "",
                "generated_at": "2026-01-02T00:00:00Z",
                "results": [
                    title("tmdb:movie:2", json!(0)),
                    title("tmdb:movie:3", json!(1)),
                    title("tmdb:movie:4", serde_json::Value::Null),
                ],
                "groups": [
                    { "id": 0, "label_key": "canonical:theme:heist", "label": "Heist", "medoid": "tmdb:movie:2", "size": 1 },
                    { "id": 1, "label_key": null, "label": "Fixture tmdb:movie:3", "medoid": "tmdb:movie:3", "size": 1 }
                ]
            }
        }))
        .expect("grouped recommendations should decode");
        let result = response.title_recommendations;
        assert_eq!(
            result
                .results
                .iter()
                .map(|title| title.group_id)
                .collect::<Vec<_>>(),
            vec![Some(0), Some(1), None]
        );
        assert_eq!(
            result.groups,
            vec![
                scryer_application::DiscoveryRelatedGroup {
                    id: 0,
                    label_key: Some("canonical:theme:heist".to_string()),
                    label: "Heist".to_string(),
                    medoid: "tmdb:movie:2".to_string(),
                    size: 1,
                },
                scryer_application::DiscoveryRelatedGroup {
                    id: 1,
                    label_key: None,
                    label: "Fixture tmdb:movie:3".to_string(),
                    medoid: "tmdb:movie:3".to_string(),
                    size: 1,
                },
            ]
        );
    }

    #[test]
    fn discovery_queries_use_discovery_rating_provenance_shape() {
        let queries = [
            graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
            graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
        ];

        for query in queries {
            assert!(query.contains("rating_sources"));
            assert!(query.contains("rating_provenance"));
            assert!(query.contains("rating_source"));
            assert!(query.contains("metadata_source"));
            assert!(query.contains("external_ids"));
            assert!(query.contains("source"));
            assert!(query.contains("kind"));
            assert!(query.contains("key"));
            assert!(!query.contains("external_ratings"));
        }
    }

    #[test]
    fn discovery_queries_request_canonical_tags() {
        let queries = [
            graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
            graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
        ];

        for query in queries {
            assert!(query.contains("canonical_tags"));
            assert!(query.contains("source_tag_keys"));
        }
    }

    #[test]
    fn affinity_signal_selections_request_smg_rail_eligibility() {
        let queries = [
            graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
            graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
            graphql_docs::GET_MOVIE_QUERY,
            graphql_docs::METADATA_BULK_QUERY,
            graphql_docs::TITLES_QUERY,
            graphql_docs::TITLE_PANEL_QUERY,
        ];

        for query in queries {
            let selections = query.matches("affinity_signals {").count();
            assert!(selections > 0);
            assert_eq!(
                query.matches("rail_eligible").count(),
                selections,
                "every affinity_signals selection must request rail_eligible"
            );
        }
    }

    /// The gateway serves `rail_label_eligible` only from a release that is not
    /// deployed yet, and Scryer never probes for an older gateway, so no
    /// document may select it until that release is live. Rail labels are gated
    /// by Scryer's own allowlist mirror meanwhile.
    #[test]
    fn current_smg_queries_omit_rail_label_eligible() {
        let documents_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/metadata/gateway/metadata_gateway");
        let mut checked = 0;
        for entry in std::fs::read_dir(&documents_dir).expect("gateway documents directory") {
            let path = entry.expect("gateway document entry").path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("graphql") {
                continue;
            }
            let document = std::fs::read_to_string(&path).expect("gateway document");
            assert!(
                !document.contains("rail_label_eligible"),
                "{} selects rail_label_eligible before the gateway serves it",
                path.display()
            );
            checked += 1;
        }
        assert!(checked > 0, "no gateway documents were checked");
        for query in [
            graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
            graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
            graphql_docs::GET_MOVIE_QUERY,
            graphql_docs::METADATA_BULK_QUERY,
            graphql_docs::TITLES_QUERY,
        ] {
            assert!(!query.contains("rail_label_eligible"));
        }
    }

    /// Only a title the library context led to has a closeness to it. The
    /// gateway has no such field on its other discovery titles and would
    /// reject a document that selects it there.
    #[test]
    fn only_the_context_documents_ask_how_close_a_match_is() {
        for query in [
            graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
        ] {
            assert!(query.contains("matched_subject_keys"));
            assert!(query.contains("matched_subject_closeness"));
        }
        for query in [
            graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
            graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
        ] {
            assert!(!query.contains("matched_subject_closeness"));
        }
    }

    /// SMG's own title id on a discovery target is never stored or shown, so
    /// no discovery document asks for it.
    #[test]
    fn discovery_documents_leave_out_the_gateway_title_id() {
        for query in [
            graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
            graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
            graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
        ] {
            assert!(!query.contains("resolved_title_id"));
        }
    }

    #[test]
    fn discovery_title_applies_rating_provenance_as_external_ratings() {
        let mut item = scryer_application::DiscoveryTitle {
            rating_provenance: vec![scryer_application::DiscoveryRatingProvenance {
                metadata_source: "mdblist".to_string(),
                rating_source: "imdb".to_string(),
                value: Some(8.2),
                score: Some(82.0),
                normalized: 0.82,
                votes: Some(12_345),
                url: "https://example.test/imdb".to_string(),
            }],
            ..scryer_application::DiscoveryTitle::default()
        };

        item.apply_rating_provenance();

        assert!(item.rating_provenance.is_empty());
        assert_eq!(item.external_ratings.len(), 1);
        assert_eq!(item.external_ratings[0].source, "imdb");
        assert_eq!(item.external_ratings[0].value, Some(8.2));
        assert_eq!(item.external_ratings[0].score, Some(82.0));
        assert_eq!(item.external_ratings[0].normalized, 0.82);
        assert_eq!(item.external_ratings[0].votes, Some(12_345));
        assert_eq!(item.external_ratings[0].url, "https://example.test/imdb");
    }

    #[test]
    fn a_source_that_has_not_rated_a_title_gives_it_no_rating() {
        let provenance = |source: &str, score: f64, normalized: f64, votes| {
            scryer_application::DiscoveryRatingProvenance {
                metadata_source: "mdblist".to_string(),
                rating_source: source.to_string(),
                value: Some(score),
                score: Some(score),
                normalized,
                votes,
                url: String::new(),
            }
        };
        let mut item = scryer_application::DiscoveryTitle {
            rating_provenance: vec![
                provenance("mdblist", 0.0, 0.0, None),
                provenance("trakt", -1.0, 0.0, None),
                provenance("tomatoes", 0.0, 0.0, Some(12)),
                provenance("imdb", 64.0, 6.4, Some(900)),
            ],
            ..scryer_application::DiscoveryTitle::default()
        };
        item.apply_rating_provenance();
        let sources = |ratings: &[scryer_domain::TitleExternalRating]| {
            ratings
                .iter()
                .map(|rating| rating.source.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(sources(&item.external_ratings), ["tomatoes", "imdb"]);

        let mut movie = movie_item_payload(303);
        movie["rating"] = json!(0.0);
        movie["external_ratings"] = json!([
            {"source": "mdblist", "value": 0.0, "score": 0.0, "normalized": 0.0, "votes": null, "url": ""},
            {"source": "imdb", "value": 6.4, "score": 64.0, "normalized": 6.4, "votes": 900, "url": ""},
        ]);
        let movie = movie_metadata_from_item(serde_json::from_value(movie).unwrap());
        assert_eq!(movie.ratings.rating, None);
        assert_eq!(sources(&movie.ratings.external_ratings), ["imdb"]);
    }

    #[test]
    fn bulk_artwork_url_query_uses_narrow_projection() {
        let query = build_bulk_artwork_url_query(&[11], &[22], "eng").unwrap();

        assert!(query.contains("movie(tvdbId: 11, language: \"eng\")"));
        assert!(query.contains("series(id: \"22\""));
        assert!(query.contains("tvdb_id poster_url artworks { kind url rank }"));
        assert!(query.contains("episodes { tvdb_id season_number episode_number image_url }"));
        assert!(!query.contains("...MovieFields"));
        assert!(!query.contains("...SeriesFields"));
        assert!(!query.contains("tagged_aliases"));
    }

    #[test]
    fn bulk_artwork_url_query_escapes_language() {
        let query = build_bulk_artwork_url_query(&[11], &[], "en\") { x }").unwrap();

        assert!(query.contains(r#"language: "en\") { x }")"#));
    }

    #[test]
    fn search_tvdb_batch_queries_trim_dedupe_and_preserve_first_seen_order() {
        let queries = vec![
            MetadataSearchQuery {
                query: "  Lantern Tide  ".to_string(),
                type_hint: "movie".to_string(),
                year: Some(2001),
                imdb_id: Some("tt1234567".to_string()),
                tmdb_id: None,
                tvdb_id: None,
                other_ids: Vec::new(),
            },
            MetadataSearchQuery {
                query: "Lantern Tide".to_string(),
                type_hint: "movie".to_string(),
                year: Some(2001),
                imdb_id: Some("tt1234567".to_string()),
                tmdb_id: None,
                tvdb_id: None,
                other_ids: Vec::new(),
            },
            MetadataSearchQuery {
                query: "   ".to_string(),
                type_hint: "series".to_string(),
                year: None,
                imdb_id: None,
                tmdb_id: None,
                tvdb_id: None,
                other_ids: Vec::new(),
            },
            MetadataSearchQuery {
                query: "   ".to_string(),
                type_hint: "movie".to_string(),
                year: None,
                imdb_id: None,
                tmdb_id: Some("2502".to_string()),
                tvdb_id: None,
                other_ids: Vec::new(),
            },
            MetadataSearchQuery {
                query: "Velvet Comet".to_string(),
                type_hint: "anime".to_string(),
                year: None,
                imdb_id: None,
                tmdb_id: None,
                tvdb_id: Some("999".to_string()),
                other_ids: Vec::new(),
            },
            MetadataSearchQuery {
                query: "Lantern Tide".to_string(),
                type_hint: "movie".to_string(),
                year: Some(2002),
                imdb_id: None,
                tmdb_id: None,
                tvdb_id: None,
                other_ids: Vec::new(),
            },
        ];

        let normalized = build_search_tvdb_batch_query(&queries);

        assert_eq!(normalized.len(), 4);
        assert_eq!(normalized[0].query, "Lantern Tide");
        assert_eq!(normalized[0].type_hint, "movie");
        assert_eq!(normalized[0].year, Some(2001));
        assert_eq!(normalized[0].imdb_id.as_deref(), Some("tt1234567"));
        assert_eq!(normalized[1].query, "");
        assert_eq!(normalized[1].type_hint, "movie");
        assert_eq!(normalized[1].year, None);
        assert_eq!(normalized[1].tmdb_id.as_deref(), Some("2502"));
        assert_eq!(normalized[2].query, "Velvet Comet");
        assert_eq!(normalized[2].type_hint, "anime");
        assert_eq!(normalized[2].year, None);
        assert_eq!(normalized[2].tvdb_id.as_deref(), Some("999"));
        assert_eq!(normalized[3].query, "Lantern Tide");
        assert_eq!(normalized[3].type_hint, "movie");
        assert_eq!(normalized[3].year, Some(2002));
    }

    #[test]
    fn title_search_request_carries_other_provider_ids() {
        use scryer_application::{ExternalIdHint, ExternalIdProvider};

        let mut query = MetadataSearchQuery {
            query: String::new(),
            type_hint: "series".to_string(),
            year: None,
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            other_ids: [
                (ExternalIdProvider::AniDb, "11"),
                (ExternalIdProvider::AniList, "22"),
                (ExternalIdProvider::Mal, "33"),
            ]
            .into_iter()
            .map(|(provider, value)| ExternalIdHint {
                provider,
                value: value.to_string(),
            })
            .collect(),
        };
        let normalized = build_search_tvdb_batch_query(std::slice::from_ref(&query));
        assert_eq!(normalized, vec![query.clone()]);
        assert_eq!(
            serde_json::to_value(SearchTvdbBatchRequestInput::from_query(&normalized[0])).unwrap(),
            json!({
                "query": "",
                "type": "series",
                "externalIds": [
                    {"source": "anidb", "id": "11"},
                    {"source": "anilist", "id": "22"},
                    {"source": "mal", "id": "33"}
                ],
                "limit": 10
            })
        );

        query.other_ids.clear();
        query.tvdb_id = Some("44".to_string());
        assert_eq!(
            serde_json::to_value(SearchTvdbBatchRequestInput::from_query(&query)).unwrap(),
            json!({"query": "", "type": "series", "tvdbId": "44", "limit": 10})
        );
    }

    #[test]
    fn search_tvdb_batch_query_uses_dedicated_field() {
        assert!(graphql_docs::SEARCH_TVDB_BATCH_QUERY.contains("searchTvdbBatch"));
        assert!(!graphql_docs::SEARCH_TVDB_BATCH_QUERY.contains("searchTvdb(query:"));
        assert!(graphql_docs::SEARCH_TVDB_BATCH_QUERY.contains("query"));
        assert!(graphql_docs::SEARCH_TVDB_BATCH_QUERY.contains("type"));
        assert!(graphql_docs::SEARCH_TVDB_BATCH_QUERY.contains("year"));
        assert!(graphql_docs::SEARCH_TVDB_BATCH_QUERY.contains("auto_match_safe"));
        assert!(graphql_docs::SEARCH_TVDB_BATCH_QUERY.contains("auto_match_signals"));
    }

    #[test]
    fn search_tvdb_batch_echo_validation_accepts_matching_response() {
        let expected = MetadataSearchQuery {
            query: "Lantern Tide".to_string(),
            type_hint: "movie".to_string(),
            year: Some(2001),
            imdb_id: Some("tt1234567".to_string()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
        };
        let actual = SearchTvdbBatchResult {
            query: "Lantern Tide".to_string(),
            type_hint: Some("movie".to_string()),
            year: Some(2001),
            results: Vec::new(),
        };

        validate_search_tvdb_batch_echo(&expected, &actual).expect("matching echo");
    }

    #[test]
    fn search_tvdb_batch_echo_validation_rejects_mismatched_response() {
        let expected = MetadataSearchQuery {
            query: "Lantern Tide".to_string(),
            type_hint: "movie".to_string(),
            year: Some(2001),
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
        };
        let actual = SearchTvdbBatchResult {
            query: "Wrong Tide".to_string(),
            type_hint: Some("movie".to_string()),
            year: Some(2001),
            results: Vec::new(),
        };

        assert!(validate_search_tvdb_batch_echo(&expected, &actual).is_err());
    }

    #[test]
    fn normalize_artwork_url_collapses_duplicate_path_separators() {
        let url = "https://artworks.thetvdb.com/banners/movies/147325/backgrounds//5vyMUvxy6W0xU9Unnh5M7WXkh4l.jpg";

        assert_eq!(
            normalize_artwork_url(url),
            "https://artworks.thetvdb.com/banners/movies/147325/backgrounds/5vyMUvxy6W0xU9Unnh5M7WXkh4l.jpg"
        );
    }

    #[test]
    fn normalize_optional_artwork_url_preserves_missing_and_existing_urls() {
        assert_eq!(normalize_optional_artwork_url(None), None);
        assert_eq!(normalize_optional_artwork_url(Some("".to_string())), None);
        assert_eq!(
            normalize_optional_artwork_url(Some("   ".to_string())),
            None
        );
        assert_eq!(
            normalize_optional_artwork_url(Some(
                "https://artworks.thetvdb.com/banners/posters/example.jpg".to_string()
            )),
            Some("https://artworks.thetvdb.com/banners/posters/example.jpg".to_string())
        );
    }

    #[test]
    fn pick_artwork_url_skips_blank_matching_artwork_urls() {
        let artworks = vec![
            ArtworkItem {
                kind: "background".to_string(),
                url: "   ".to_string(),
                ..Default::default()
            },
            ArtworkItem {
                kind: "background".to_string(),
                url: "https://artworks.thetvdb.com/banners/backgrounds//usable.jpg".to_string(),
                ..Default::default()
            },
        ];

        assert_eq!(
            pick_artwork_url(&artworks, "background"),
            Some("https://artworks.thetvdb.com/banners/backgrounds/usable.jpg".to_string())
        );
    }

    #[test]
    fn enrollment_retry_delay_prefers_rate_limit_header_delay() {
        let delay = enrollment_retry_delay(
            &EnrollmentError::RateLimited(RateLimited {
                retry_after: Some(Duration::from_secs(75)),
                message: "cloudflare rate limit".to_string(),
            }),
            0,
        );

        assert_eq!(delay, Duration::from_secs(75));
    }

    #[test]
    fn enrollment_retry_delay_falls_back_when_header_is_missing() {
        let delay = enrollment_retry_delay(
            &EnrollmentError::RateLimited(RateLimited {
                retry_after: None,
                message: "cloudflare rate limit".to_string(),
            }),
            1,
        );

        assert_eq!(delay, Duration::from_mins(1));
    }

    #[test]
    fn compatibility_poll_phase_is_stable_and_bounded() {
        let first = compatibility_poll_phase("instance-a");
        let second = compatibility_poll_phase("instance-a");
        let different = compatibility_poll_phase("instance-b");

        assert_eq!(first, second);
        assert!(first < Duration::from_hours(6));
        assert!(different < Duration::from_hours(6));
    }

    #[test]
    fn next_version_compatibility_poll_delay_skips_slots_inside_startup_guard() {
        let now = std::time::UNIX_EPOCH + Duration::from_secs(6 * 60 * 60 + 5 * 60);
        let phase = Duration::from_mins(10);

        let delay = next_version_compatibility_poll_delay_at(now, phase, Duration::from_mins(30));

        assert_eq!(delay, Duration::from_secs(6 * 60 * 60 + 5 * 60));
    }

    #[test]
    fn next_version_compatibility_poll_delay_uses_next_ring_slot_without_guard() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(6 * 60 * 60 + 5 * 60);
        let phase = Duration::from_mins(10);

        let delay = next_version_compatibility_poll_delay_at(now, phase, Duration::from_secs(0));

        assert_eq!(delay, Duration::from_mins(5));
    }

    #[test]
    fn parse_version_compatibility_success_returns_none_for_supported() {
        let body = br#"{
            "compatibility": {
                "status": "supported",
                "minimum_version": "",
                "your_version": "0.12.0",
                "message": ""
            }
        }"#;

        let check = parse_version_compatibility_success(body).expect("parse supported response");

        assert!(check.compatibility_notice.is_none());
        assert!(check.update_notice.is_none());
    }

    #[test]
    fn parse_version_compatibility_success_preserves_deprecated_notice() {
        let body = br#"{
            "compatibility": {
                "status": "deprecated",
                "minimum_version": "0.12.1",
                "your_version": "0.12.0",
                "message": "Upgrade recommended soon.",
                "upgrade_deadline": "2026-05-31"
            }
        }"#;

        let check = parse_version_compatibility_success(body).expect("parse deprecated response");
        let notice = check.compatibility_notice.expect("deprecated notice");

        assert_eq!(
            notice.status,
            crate::smg_enrollment::VersionCompatibilityStatus::Deprecated
        );
        assert_eq!(notice.minimum_version, "0.12.1");
        assert_eq!(notice.your_version, "0.12.0");
        assert_eq!(notice.message, "Upgrade recommended soon.");
        assert_eq!(notice.upgrade_deadline.as_deref(), Some("2026-05-31"));
        assert!(check.update_notice.is_none());
    }

    #[test]
    fn parse_version_compatibility_success_preserves_available_update() {
        let body = br#"{
            "compatibility": {
                "status": "supported",
                "minimum_version": "",
                "your_version": "0.16.0",
                "message": ""
            },
            "update": {
                "available": true,
                "current_version": "0.16.0",
                "latest_version": "0.16.1",
                "latest_tag": "v0.16.1",
                "release_url": "https://github.com/scryer-media/scryer/releases/tag/v0.16.1",
                "published_at": "2026-06-14T12:00:00Z",
                "checked_at": "2026-06-15T12:00:00Z"
            }
        }"#;

        let check = parse_version_compatibility_success(body).expect("parse update response");
        let update = check.update_notice.expect("update notice");

        assert!(check.compatibility_notice.is_none());
        assert!(update.available);
        assert_eq!(update.current_version, "0.16.0");
        assert_eq!(update.latest_version, "0.16.1");
        assert_eq!(update.latest_tag, "v0.16.1");
        assert_eq!(
            update.release_url.as_deref(),
            Some("https://github.com/scryer-media/scryer/releases/tag/v0.16.1")
        );
        assert_eq!(update.published_at.as_deref(), Some("2026-06-14T12:00:00Z"));
        assert_eq!(update.checked_at, "2026-06-15T12:00:00Z");
    }

    #[test]
    fn parse_version_compatibility_success_clears_unavailable_update() {
        let body = br#"{
            "compatibility": {
                "status": "supported",
                "your_version": "0.16.1"
            },
            "update": {
                "available": false,
                "current_version": "0.16.1",
                "latest_version": "0.16.1",
                "latest_tag": "v0.16.1",
                "checked_at": "2026-06-15T12:00:00Z"
            }
        }"#;

        let check = parse_version_compatibility_success(body).expect("parse update response");

        assert!(check.compatibility_notice.is_none());
        assert!(check.update_notice.is_none());
    }

    #[test]
    fn parse_version_compatibility_incompatible_preserves_notice_and_update() {
        let body = br#"{
            "error": "version_incompatible",
            "status": "blocked",
            "minimum_version": "0.16.1",
            "your_version": "0.15.0",
            "message": "Upgrade required.",
            "upgrade_deadline": "2026-06-30",
            "update": {
                "available": true,
                "current_version": "0.15.0",
                "latest_version": "0.16.1",
                "latest_tag": "v0.16.1",
                "checked_at": "2026-06-15T12:00:00Z"
            }
        }"#;

        let check = parse_version_compatibility_incompatible(body)
            .expect("a version incompatibility")
            .expect("parse incompatible response");
        let notice = check.compatibility_notice.expect("compatibility notice");
        let update = check.update_notice.expect("update notice");

        assert_eq!(
            notice.status,
            crate::smg_enrollment::VersionCompatibilityStatus::Blocked
        );
        assert_eq!(notice.minimum_version, "0.16.1");
        assert_eq!(notice.your_version, "0.15.0");
        assert_eq!(notice.message, "Upgrade required.");
        assert_eq!(notice.upgrade_deadline.as_deref(), Some("2026-06-30"));
        assert_eq!(update.latest_version, "0.16.1");
    }

    #[test]
    fn version_compatibility_error_kind_rejects_generic_validation_errors() {
        let body = br#"{
            "error": "invalid_request",
            "message": "version is required"
        }"#;

        assert!(parse_version_compatibility_incompatible(body).is_none());
        assert!(
            parse_version_compatibility_incompatible(br#"{ "error": "version_incompatible" }"#)
                .is_some()
        );
    }

    #[test]
    fn title_ref_input_includes_movie_external_identifiers() {
        let input = super::title_ref_input_from_ref(&MovieTitleRef {
            smg_id: None,
            tvdb_id: Some(123456),
            tmdb_id: Some(2020),
            imdb_id: Some("tt7654321".to_string()),
        });

        assert_eq!(input.id, None);
        assert_eq!(input.external_ids.len(), 3);
        assert_eq!(input.external_ids[0].source, super::ExternalIdSource::Tvdb);
        assert_eq!(input.external_ids[1].source, super::ExternalIdSource::Tmdb);
        assert_eq!(input.external_ids[2].id, "tt7654321");
        assert_eq!(
            scryer_codec::json::to_string(&input.query()).unwrap(),
            r#"{"externalIds":[{"source":"tvdb","kind":"movie","id":"123456"},{"source":"tmdb","kind":"movie","id":"2020"},{"source":"imdb","kind":"movie","id":"tt7654321"}]}"#
        );
        assert!(graphql_docs::TITLES_QUERY.contains("titles(ids:"));
        assert!(graphql_docs::RESOLVE_TITLES_QUERY.contains("resolveTitles"));
        assert!(graphql_docs::SEARCH_TITLES_BATCH_QUERY.contains("searchTitlesBatch"));
    }

    /// SMG serves TMDB-primary and anime-primary series only to documents that
    /// declare the capabilities, so every title-surface document Scryer sends
    /// must carry both on its root field.
    #[test]
    fn every_title_surface_document_declares_the_primary_series_capabilities() {
        for (field, document) in [
            ("titles(", graphql_docs::TITLES_QUERY),
            ("titles(", graphql_docs::TITLE_PANEL_QUERY),
            ("titles(", graphql_docs::TITLE_TRAILERS_QUERY),
            ("titles(", graphql_docs::TITLE_WATCH_PROVIDERS_QUERY),
            ("resolveTitles(", graphql_docs::RESOLVE_TITLES_QUERY),
            ("searchTitles(", graphql_docs::SEARCH_TITLES_QUERY),
            (
                "searchTitlesMulti(",
                graphql_docs::SEARCH_TITLES_MULTI_QUERY,
            ),
            (
                "searchTitlesBatch(",
                graphql_docs::SEARCH_TITLES_BATCH_QUERY,
            ),
        ] {
            let root_call = document
                .lines()
                .find(|line| line.trim_start().starts_with(field))
                .unwrap_or_else(|| panic!("{field} root field missing"));
            assert!(
                root_call
                    .contains("clientCapabilities: [TMDB_PRIMARY_SERIES, ANIME_PRIMARY_SERIES]"),
                "{field} must declare both primary series capabilities: {root_call}"
            );
            assert_eq!(
                root_call.contains("includeAdult: $includeAdult"),
                field.starts_with("searchTitles"),
                "every title search, and nothing else, says whether it wants adult titles: {root_call}"
            );
        }
    }

    #[tokio::test]
    async fn get_movie_titles_chunks_below_the_gateway_id_limit() {
        // The gateway rejects `titles(ids:)` above fifty ids per request, so a
        // caller that hands us a larger page (the title image cache walks a
        // hundred titles at a time) must still be split into accepted chunks.
        const { assert!(super::METADATA_GATEWAY_MAX_TITLE_BULK_BATCH <= 50) };

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "titles": { "movies": [], "missing_ids": [], "redirects": [] } }
            })))
            .expect(2)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let refs = (1..=super::METADATA_GATEWAY_MAX_TITLE_BULK_BATCH as i64 + 1)
            .map(|smg_id| MovieTitleRef {
                smg_id: Some(smg_id),
                tvdb_id: None,
                tmdb_id: None,
                imdb_id: None,
            })
            .collect::<Vec<_>>();
        let result = client
            .get_movie_titles(&refs, "eng")
            .await
            .expect("chunked title-id request should succeed");

        assert_eq!(result.missing_ref_indexes.len(), refs.len());
        for request in server.received_requests().await.unwrap_or_default() {
            let ids = request
                .url
                .query_pairs()
                .find_map(|(name, value)| {
                    (name == "variables").then(|| {
                        serde_json::from_str::<serde_json::Value>(&value)
                            .expect("variables JSON")["ids"]
                            .as_array()
                            .map_or_default(Vec::len)
                    })
                })
                .expect("titles request carries variables");
            assert!(
                ids <= 50,
                "request carried {ids} ids, above the gateway cap"
            );
        }
    }

    #[tokio::test]
    async fn get_movie_titles_maps_tmdb_primary_movies_redirects_and_missing_ids() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(titles_payload()))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_movie_titles(
                &[
                    MovieTitleRef {
                        smg_id: Some(100),
                        tvdb_id: None,
                        tmdb_id: None,
                        imdb_id: None,
                    },
                    MovieTitleRef {
                        smg_id: Some(999),
                        tvdb_id: None,
                        tmdb_id: None,
                        imdb_id: None,
                    },
                ],
                "eng",
            )
            .await
            .expect("title-id request should succeed");

        let movie = result
            .by_ref_index
            .get(&0)
            .expect("redirected title result");
        assert_eq!(movie.smg_id, Some(202));
        assert_eq!(movie.tvdb_id, None);
        assert_eq!(movie.primary_source, "tmdb");
        assert_eq!(result.redirects, vec![(100, 202)]);
        assert_eq!(result.missing_ref_indexes, vec![1]);
    }

    #[test]
    fn the_titles_query_asks_for_release_dates_in_the_requested_region() {
        let query = super::graphql_docs::TITLES_QUERY;
        assert!(query.contains("$releaseDateRegion: String!"), "{query}");
        assert!(
            query.contains("releaseDateRegion: $releaseDateRegion"),
            "{query}"
        );
        let release_dates = query
            .split_once("release_dates {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map(|(fields, _)| fields.split_whitespace().collect::<Vec<_>>())
            .expect("release_dates selection");
        assert_eq!(
            release_dates,
            vec![
                "fetched",
                "theatrical_dates",
                "digital_dates",
                "physical_dates",
                "any_market_theatrical_dates",
                "any_market_digital_dates",
                "any_market_physical_dates",
                "any_market_home_dates_unusable"
            ]
        );
    }

    #[tokio::test]
    async fn movie_titles_carry_the_regional_release_dates_the_gateway_returns() {
        let server = MockServer::start().await;
        let dated = merge_json(
            minimal_movie_item_fields(),
            json!({
                "id": 610,
                "kind": "movie",
                "primary_source": "tmdb",
                "release_dates": {
                    "fetched": true,
                    "theatrical_dates": ["2028-03-10"],
                    "digital_dates": ["2028-05-02"],
                    "physical_dates": [],
                    "any_market_theatrical_dates": ["2028-02-14", "2028-03-10"],
                    "any_market_digital_dates": ["2028-04-20"],
                    "any_market_physical_dates": [],
                    "any_market_home_dates_unusable": true
                }
            }),
        );
        let undated = merge_json(
            minimal_movie_item_fields(),
            json!({ "id": 611, "kind": "movie", "primary_source": "tmdb" }),
        );
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "titles": {
                        "movies": [dated, undated],
                        "missing_ids": [],
                        "redirects": []
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        let refs = [610, 611].map(|smg_id| MovieTitleRef {
            smg_id: Some(smg_id),
            tvdb_id: None,
            tmdb_id: None,
            imdb_id: None,
        });

        let result = client
            .get_movie_titles_for_release_market(&refs, "eng", "gb")
            .await
            .expect("title-id request should succeed");

        let requests = server.received_requests().await.unwrap_or_default();
        let variables = requests
            .iter()
            .find_map(|request| {
                request
                    .url
                    .query_pairs()
                    .find_map(|(name, value)| (name == "variables").then(|| value.into_owned()))
            })
            .map(|value| serde_json::from_str::<serde_json::Value>(&value).expect("variables"))
            .expect("titles variables");
        assert_eq!(variables["releaseDateRegion"], json!("gb"));

        let dated = result
            .by_ref_index
            .get(&0)
            .and_then(|movie| movie.movie_release_dates.clone())
            .expect("dated movie carries its release dates");
        assert_eq!(dated.market, "GB");
        assert!(dated.fetched);
        assert_eq!(dated.theatrical_dates, vec!["2028-03-10".to_string()]);
        assert_eq!(dated.digital_dates, vec!["2028-05-02".to_string()]);
        assert!(dated.physical_dates.is_empty());
        assert_eq!(
            dated.any_market_theatrical_dates,
            vec!["2028-02-14".to_string(), "2028-03-10".to_string()]
        );
        assert_eq!(
            dated.any_market_digital_dates,
            vec!["2028-04-20".to_string()]
        );
        assert!(dated.any_market_physical_dates.is_empty());
        assert!(dated.any_market_home_dates_unusable);

        // A movie the gateway has not fetched dates for reads as unfetched,
        // never as "no release anywhere".
        let undated = result
            .by_ref_index
            .get(&1)
            .and_then(|movie| movie.movie_release_dates.clone())
            .expect("undated movie still records the market it was asked in");
        assert!(!undated.fetched);
        assert!(undated.theatrical_dates.is_empty());
    }

    fn tmdb_primary_series_titles_payload() -> serde_json::Value {
        let series = merge_json(
            minimal_series_item_fields(),
            json!({
                "id": 303,
                "kind": "series",
                "primary_source": "tmdb",
                "tvdb_id": null,
                "tmdb_id": 3030,
                "name": "TMDB Primary Series",
                "seasons": [
                    { "tvdb_id": null, "tmdb_id": 71, "number": 1, "label": "Season 1", "episode_type": "official", "poster_url": " https://image.example/season-1.jpg " },
                    { "tvdb_id": null, "tmdb_id": 72, "number": 2, "label": "Season 2", "episode_type": "official", "poster_url": "" },
                    { "tvdb_id": null, "tmdb_id": 73, "number": 3, "label": "Season 3", "episode_type": "official" }
                ],
                "episodes": [{
                    "tvdb_id": null,
                    "tmdb_id": 9101,
                    "episode_number": 1,
                    "season_number": 1,
                    "name": "Pilot",
                    "aired": "2024-01-01",
                    "runtime_minutes": 42,
                    "is_filler": false,
                    "is_recap": false,
                    "overview": "",
                    "absolute_number": "",
                    "contiguous_absolute_number": null,
                    "image_url": ""
                }],
                "episode_orders": [{
                    "season_type": "official",
                    "seasons": [{ "season_number": 1, "name": "Season 1" }],
                    "entries": [{
                        "tvdb_id": null,
                        "tmdb_id": 9101,
                        "season_number": 1,
                        "episode_number": 1,
                        "absolute_number": null,
                        "contiguous_absolute_number": null,
                        "name": "Pilot",
                        "aired": "2024-01-01"
                    }]
                }],
                "anime_numbering_bridge": null
            }),
        );
        json!({
            "data": {
                "titles": {
                    "movies": [],
                    "series": [series],
                    "missing_ids": [404],
                    "redirects": [{ "from_id": 300, "to_id": 303 }]
                }
            }
        })
    }

    #[tokio::test]
    async fn get_series_titles_maps_tmdb_primary_series_redirects_and_missing_ids() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(tmdb_primary_series_titles_payload()),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_series_titles(
                &[
                    SeriesTitleRef {
                        smg_id: Some(300),
                        ..Default::default()
                    },
                    SeriesTitleRef {
                        smg_id: Some(404),
                        ..Default::default()
                    },
                ],
                "eng",
                true,
                true,
            )
            .await
            .expect("series title-id request should succeed");

        let series = result.by_ref_index.get(&0).expect("redirected series");
        assert_eq!(series.smg_id, Some(303));
        assert_eq!(series.primary_source, "tmdb");
        assert_eq!(series.tvdb_id, 0);
        assert_eq!(series.tmdb_id, Some(3030));
        assert_eq!(series.seasons[0].tvdb_id, 0);
        assert_eq!(series.seasons[0].tmdb_id, Some(71));
        assert_eq!(
            series.seasons[0].poster_url.as_deref(),
            Some("https://image.example/season-1.jpg")
        );
        assert_eq!(series.seasons[1].poster_url, None);
        assert_eq!(series.seasons[2].poster_url, None);
        assert_eq!(series.episodes[0].tvdb_id, 0);
        assert_eq!(series.episodes[0].tmdb_id, Some(9101));
        assert_eq!(series.episode_orders.len(), 1);
        assert_eq!(series.episode_orders[0].entries[0].tvdb_id, 0);
        assert_eq!(result.redirects, vec![(300, 303)]);
        assert_eq!(result.missing_ref_indexes, vec![1]);

        let requests = server.received_requests().await.expect("captured request");
        let variables = requests[0]
            .url
            .query_pairs()
            .find_map(|(name, value)| {
                (name == "variables").then(|| {
                    serde_json::from_str::<serde_json::Value>(&value).expect("variables JSON")
                })
            })
            .expect("titles request carries variables");
        assert_eq!(variables["includeEpisodes"], json!(true));
        assert_eq!(variables["includeEpisodeOrders"], json!(true));
    }

    #[tokio::test]
    async fn get_series_titles_resolves_a_tvdb_series_without_an_smg_id_as_a_series() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_RESOLVE_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "resolveTitles": [{
                    "ref_index": 0,
                    "resolved": true,
                    "title_id": 505,
                    "kind": "series",
                    "primary_source": "tvdb",
                    "redirected_from": null,
                    "created": false,
                    "external_ids": [],
                    "reason": ""
                }] }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let tvdb_series = merge_json(
            minimal_series_item_fields(),
            json!({ "id": 505, "kind": "series", "primary_source": "tvdb", "tmdb_id": 55 }),
        );
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "titles": {
                    "movies": [],
                    "series": [tvdb_series],
                    "missing_ids": [],
                    "redirects": []
                } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_series_titles(
                &[SeriesTitleRef {
                    tvdb_id: Some(5151),
                    ..Default::default()
                }],
                "eng",
                true,
                false,
            )
            .await
            .expect("series resolution then fetch should succeed");

        let series = result.by_ref_index.get(&0).expect("resolved series");
        assert_eq!(series.tvdb_id, 5151);
        assert_eq!(series.smg_id, Some(505));
        assert_eq!(series.primary_source, "tvdb");
        let requests = server.received_requests().await.expect("captured requests");
        let resolve_variables = requests
            .iter()
            .find(|request| {
                request.url.query_pairs().any(|(name, value)| {
                    name == "operationName" && value == super::OP_RESOLVE_TITLES
                })
            })
            .and_then(|request| {
                request.url.query_pairs().find_map(|(name, value)| {
                    (name == "variables").then(|| {
                        serde_json::from_str::<serde_json::Value>(&value).expect("variables")
                    })
                })
            })
            .expect("resolve request variables");
        assert_eq!(resolve_variables["kind"], json!("series"));
        assert_eq!(
            resolve_variables["refs"][0]["externalIds"][0],
            json!({ "source": "tvdb", "kind": "series", "id": "5151" })
        );
    }

    /// A request's GraphQL variables.
    fn request_variables(request: &Request) -> serde_json::Value {
        request
            .url
            .query_pairs()
            .find_map(|(name, value)| {
                (name == "variables").then(|| {
                    serde_json::from_str::<serde_json::Value>(&value).expect("variables JSON")
                })
            })
            .unwrap_or_default()
    }

    fn unresolved_series(ref_index: usize, reason: &str) -> serde_json::Value {
        json!({
            "ref_index": ref_index,
            "resolved": false,
            "title_id": null,
            "kind": "series",
            "primary_source": "",
            "redirected_from": null,
            "created": false,
            "external_ids": [],
            "reason": reason
        })
    }

    async fn mount_resolutions(
        server: &MockServer,
        create_missing: bool,
        resolutions: serde_json::Value,
    ) {
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_RESOLVE_TITLES))
            .and(move |request: &Request| {
                request_variables(request)["createMissing"] == json!(create_missing)
            })
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "data": { "resolveTitles": resolutions } })),
            )
            .expect(1)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn get_series_titles_creates_only_series_named_by_anime_ids_and_reports_why_they_wait() {
        let server = MockServer::start().await;
        mount_resolutions(&server, false, json!([unresolved_series(0, "not_found")])).await;
        mount_resolutions(
            &server,
            true,
            json!([
                unresolved_series(0, "anime_pending"),
                unresolved_series(1, "a_reason_from_a_later_gateway"),
            ]),
        )
        .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_series_titles(
                &[
                    SeriesTitleRef {
                        anidb_id: Some(9001),
                        anilist_id: Some(9002),
                        ..Default::default()
                    },
                    SeriesTitleRef {
                        tvdb_id: Some(5151),
                        ..Default::default()
                    },
                    SeriesTitleRef {
                        mal_id: Some(9003),
                        ..Default::default()
                    },
                ],
                "eng",
                true,
                false,
            )
            .await
            .expect("unresolved series are an answer, not an error");

        assert!(result.by_ref_index.is_empty());
        assert_eq!(result.missing_ref_indexes, vec![0, 1, 2]);
        assert_eq!(
            result.unresolved_reasons,
            HashMap::from([
                (0, TitleResolutionReason::AnimePending),
                (1, TitleResolutionReason::NotFound),
                (2, TitleResolutionReason::Unknown),
            ])
        );
        let requests = server.received_requests().await.expect("captured requests");
        let created = requests
            .iter()
            .map(request_variables)
            .find(|variables| variables["createMissing"] == json!(true))
            .expect("creating request");
        assert_eq!(
            created["refs"],
            json!([
                { "externalIds": [
                    { "source": "anidb", "kind": "series", "id": "9001" },
                    { "source": "anilist", "kind": "series", "id": "9002" },
                ] },
                { "externalIds": [{ "source": "mal", "kind": "series", "id": "9003" }] },
            ])
        );
    }

    /// `titles` does not serve a series SMG has not filled, so a stored title
    /// id answers "missing" and the reason comes from the provider ids.
    #[tokio::test]
    async fn an_unfilled_series_known_by_its_title_id_reports_that_it_is_pending() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "titles": {
                    "movies": [], "series": [], "missing_ids": [606], "redirects": []
                } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        mount_resolutions(
            &server,
            true,
            json!([unresolved_series(0, "anidb_record_unavailable")]),
        )
        .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_series_titles(
                &[SeriesTitleRef {
                    smg_id: Some(606),
                    anidb_id: Some(9001),
                    ..Default::default()
                }],
                "eng",
                true,
                false,
            )
            .await
            .expect("an unfilled series is an answer, not an error");

        assert_eq!(result.missing_ref_indexes, vec![0]);
        assert_eq!(
            result.unresolved_reasons.get(&0),
            Some(&TitleResolutionReason::AniDbRecordUnavailable)
        );
    }

    #[tokio::test]
    async fn get_series_titles_maps_an_anime_primary_series_without_provider_episode_ids() {
        let server = MockServer::start().await;
        let series = merge_json(
            minimal_series_item_fields(),
            json!({
                "id": 606,
                "kind": "series",
                "primary_source": "anime",
                "tvdb_id": null,
                "tmdb_id": null,
                "external_ids": [
                    { "source": "anidb", "kind": "anime", "id": "9001", "key": "anidb:anime:9001" }
                ],
                "name": "Synthetic Anime Series",
                "seasons": [
                    { "tvdb_id": null, "tmdb_id": null, "number": 0, "label": "Specials", "episode_type": "official" },
                    { "tvdb_id": null, "tmdb_id": null, "number": 1, "label": "Season 1", "episode_type": "official" }
                ],
                "episodes": [{
                    "tvdb_id": null,
                    "tmdb_id": null,
                    "episode_number": 2,
                    "season_number": 1,
                    "name": "Second",
                    "aired": "2024-01-08",
                    "runtime_minutes": 24,
                    "is_filler": false,
                    "is_recap": false,
                    "overview": "",
                    "absolute_number": "",
                    "contiguous_absolute_number": null,
                    "image_url": ""
                }],
                "anime_numbering_bridge": null
            }),
        );
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "titles": {
                    "movies": [], "series": [series], "missing_ids": [], "redirects": []
                } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_series_titles(
                &[SeriesTitleRef {
                    smg_id: Some(606),
                    ..Default::default()
                }],
                "eng",
                true,
                false,
            )
            .await
            .expect("an anime-primary series is served by its title id");

        let series = result.by_ref_index.get(&0).expect("served series");
        assert_eq!(series.primary_source, "anime");
        assert_eq!((series.tvdb_id, series.tmdb_id), (0, None));
        assert!(
            series
                .external_ids
                .iter()
                .any(|id| id.source == "anidb" && id.value == "9001")
        );
        assert_eq!(series.seasons.len(), 2);
        assert_eq!(series.episodes[0].tvdb_id, 0);
        assert_eq!(series.episodes[0].tmdb_id, None);
        assert_eq!(series.episodes[0].season_number, 1);
        assert_eq!(series.episodes[0].episode_number, 2);
    }

    #[test]
    fn titles_document_selects_series_with_provider_typed_ids() {
        let query = graphql_docs::TITLES_QUERY;
        assert!(query.contains("movies {"));
        assert!(query.contains("series {"));
        assert!(query.contains("includeEpisodeOrders: $includeEpisodeOrders"));
        assert!(query.contains("seasons { tvdb_id tmdb_id number label episode_type poster_url }"));
    }

    #[tokio::test]
    async fn deleted_stored_smg_id_is_reresolved_from_tvdb_before_parking() {
        struct SequentialTitlesResponder(Mutex<Vec<serde_json::Value>>);

        impl wiremock::Respond for SequentialTitlesResponder {
            fn respond(&self, _request: &Request) -> ResponseTemplate {
                ResponseTemplate::new(200)
                    .set_body_json(self.0.lock().expect("titles responses lock").remove(0))
            }
        }

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_TITLES))
            .respond_with(SequentialTitlesResponder(Mutex::new(vec![
                json!({
                    "data": { "titles": { "movies": [], "missing_ids": [999], "redirects": [] } }
                }),
                titles_payload(),
            ])))
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_RESOLVE_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "resolveTitles": [{
                        "ref_index": 0,
                        "resolved": true,
                        "title_id": 202,
                        "kind": "movie",
                        "primary_source": "tvdb",
                        "redirected_from": null,
                        "created": false,
                        "external_ids": [],
                        "reason": ""
                    }]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        let result = client
            .get_movie_titles(
                &[MovieTitleRef {
                    smg_id: Some(999),
                    tvdb_id: Some(123),
                    tmdb_id: None,
                    imdb_id: None,
                }],
                "eng",
            )
            .await
            .expect("deleted id should re-resolve through its TVDB identity");

        assert_eq!(result.by_ref_index[&0].smg_id, Some(202));
        assert!(result.missing_ref_indexes.is_empty());
    }

    fn unknown_root_field_error(field: &str) -> serde_json::Value {
        json!({
            "errors": [{
                "message": format!("Cannot query field \"{field}\" on type \"Query\".")
            }]
        })
    }

    fn movie_title_ref(smg_id: i64) -> MovieTitleRef {
        MovieTitleRef {
            smg_id: Some(smg_id),
            tvdb_id: None,
            tmdb_id: None,
            imdb_id: None,
        }
    }

    /// Scryer's public search contract accepts 1..=100 and passes the limit
    /// through. A limit above the gateway's cap must be served at the cap, not
    /// turned into a validation error that fails the whole search.
    #[tokio::test]
    async fn search_titles_clamps_a_limit_above_the_gateway_cap() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_SEARCH_TITLES))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "searchTitles": { "results": [] } }
            })))
            .expect(2)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));

        assert!(
            client
                .search_titles("fixture", "movie", 100, "eng", None, AdultTitles::LeaveOut)
                .await
                .expect("a limit above the cap is clamped, not rejected")
                .is_empty()
        );
        assert!(
            client
                .search_titles("fixture", "movie", 0, "eng", None, AdultTitles::LeaveOut)
                .await
                .expect("a limit below the floor is clamped, not rejected")
                .is_empty()
        );

        let limits = server
            .received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .filter_map(|request| {
                request.url.query_pairs().find_map(|(name, value)| {
                    (name == "variables").then(|| {
                        serde_json::from_str::<serde_json::Value>(&value)
                            .expect("variables JSON")["limit"]
                            .as_i64()
                            .expect("limit variable")
                    })
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            limits,
            vec![super::METADATA_GATEWAY_MAX_TITLE_SEARCH_LIMIT as i64, 1]
        );
    }

    #[tokio::test]
    async fn search_titles_multi_returns_all_facets_in_one_request_and_clamps_limits() {
        let server = MockServer::start().await;
        let item = |id: i64, tvdb: Option<i64>, source: &str, kind: &str| {
            json!({
                "title_id": id, "is_adult": id == 101, "tvdb_id": tvdb, "primary_source": source,
                "imdb_id": "", "type": kind, "name": "作品", "slug": "fixture",
                "year": 0, "status": "Released", "overview": "日本語の概要",
                "poster_url": "", "language": "jpn", "runtime_minutes": 90,
                "popularity": 1.0, "sort_title": "作品",
                "external_ids": [{"source": source, "kind": kind, "id": "42", "key": format!("{source}:{kind}:42")}]
            })
        };
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_SEARCH_TITLES_MULTI))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {
                "searchTitlesMulti": {
                    "movies": [item(101, None, "tmdb", "movie")],
                    "series": [item(102, Some(42), "tvdb", "series")],
                    "anime": [item(103, Some(43), "tvdb", "series")]
                }
            }})))
            .expect(2)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        for limit in [100, 0] {
            let result = client
                .search_titles_multi("作品", limit, "jpn", AdultTitles::Include)
                .await
                .unwrap();
            assert_eq!(result.movies[0].smg_id, Some(101));
            assert!(result.movies[0].is_adult);
            assert!(!result.series[0].is_adult);
            assert!(result.movies[0].tvdb_id.is_empty());
            assert_eq!(result.movies[0].primary_source.as_deref(), Some("tmdb"));
            assert_eq!(result.movies[0].external_ids[0].source, "tmdb");
            assert_eq!(result.movies[0].external_ids[0].value, "42");
            assert_eq!(result.movies[0].overview.as_deref(), Some("日本語の概要"));
            assert_eq!(result.movies[0].year, None);
            assert_eq!(result.movies[0].poster_url, None);
            assert_eq!(result.series[0].tvdb_id, "42");
            assert_eq!(result.anime[0].smg_id, Some(103));
        }
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 2);
        for (request, limit) in requests
            .iter()
            .zip([super::METADATA_GATEWAY_MAX_TITLE_SEARCH_LIMIT, 1])
        {
            let variables = request
                .url
                .query_pairs()
                .find(|(key, _)| key == "variables")
                .unwrap()
                .1;
            let variables: serde_json::Value = serde_json::from_str(&variables).unwrap();
            assert_eq!(
                variables,
                json!({"query": "作品", "limit": limit, "language": "jpn", "includeAdult": true})
            );
        }
    }

    /// A title-surface error is an ordinary gateway error: it reaches the
    /// caller with the gateway's own message, after exactly one request, and
    /// leaves the next call to go to the gateway again.
    #[tokio::test]
    async fn title_surface_errors_surface_unchanged_and_never_disable_later_calls() {
        let error_body = json!({
            "errors": [{ "message": "fixture title surface failure" }]
        });
        let server = MockServer::start().await;
        for operation in [
            super::OP_TITLES,
            super::OP_RESOLVE_TITLES,
            super::OP_SEARCH_TITLES,
        ] {
            Mock::given(method("GET"))
                .and(path("/graphql"))
                .and(query_param("operationName", operation))
                .respond_with(ResponseTemplate::new(200).set_body_json(error_body.clone()))
                .mount(&server)
                .await;
        }
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(format!(
                "\"operationName\":\"{}\"",
                super::OP_SEARCH_TITLES_BATCH
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(error_body.clone()))
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        let queries = vec![MetadataSearchQuery {
            query: "Fixture Movie".to_string(),
            type_hint: "movie".to_string(),
            year: Some(2020),
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
        }];

        // Each operation twice: the second call must reach the gateway too.
        for _ in 0..2 {
            let errors = [
                client
                    .get_movie_titles(&[movie_title_ref(202)], "eng")
                    .await
                    .map(|_| ())
                    .expect_err("movie titles error"),
                client
                    .get_series_titles(
                        &[SeriesTitleRef {
                            smg_id: Some(303),
                            ..Default::default()
                        }],
                        "eng",
                        false,
                        false,
                    )
                    .await
                    .map(|_| ())
                    .expect_err("series titles error"),
                client
                    .resolve_movie_titles(&[movie_title_ref(204)], false)
                    .await
                    .map(|_| ())
                    .expect_err("resolve titles error"),
                client
                    .search_titles("fixture", "movie", 10, "eng", None, AdultTitles::LeaveOut)
                    .await
                    .map(|_| ())
                    .expect_err("search titles error"),
                client
                    .search_titles_batch(&queries, "movie", "eng", false, AdultTitles::LeaveOut)
                    .await
                    .map(|_| ())
                    .expect_err("search titles batch error"),
            ];
            for error in errors {
                assert!(
                    error.to_string().contains("fixture title surface failure"),
                    "gateway error must surface unchanged, got {error}"
                );
            }
        }
        assert_eq!(server.received_requests().await.unwrap().len(), 10);
    }

    fn batch_query(name: &str) -> MetadataSearchQuery {
        MetadataSearchQuery {
            query: name.to_string(),
            type_hint: "movie".to_string(),
            year: Some(2020),
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
        }
    }

    /// A batch answer: the title id found, if any, and the failure beside it.
    fn batch_answer(name: &str, title_id: Option<i64>, failure: Option<&str>) -> serde_json::Value {
        let results = title_id
            .map(|title_id| {
                json!({
                    "title_id": title_id, "is_adult": false, "primary_source": "tmdb",
                    "tvdb_id": null, "name": name, "year": 2020
                })
            })
            .into_iter()
            .collect::<Vec<_>>();
        json!({
            "query": name, "type": "movie", "year": 2020,
            "results": results, "failure": failure
        })
    }

    /// Answers one request per entry, in order; the last entry answers every
    /// request after it.
    async fn mount_batch_answers(server: &MockServer, rounds: Vec<Vec<serde_json::Value>>) {
        let last = rounds.len() - 1;
        for (round, items) in rounds.into_iter().enumerate() {
            let mock = Mock::given(method("POST"))
                .and(path("/graphql"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({ "data": { "searchTitlesBatch": items } })),
                );
            if round == last {
                mock.mount(server).await;
            } else {
                mock.up_to_n_times(1).mount(server).await;
            }
        }
    }

    /// The names each request asked for.
    async fn asked_names(server: &MockServer) -> Vec<Vec<String>> {
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .map(|request| {
                let body = serde_json::from_slice::<serde_json::Value>(&request.body).unwrap();
                body["variables"]["requests"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|request| request["query"].as_str().unwrap().to_string())
                    .collect()
            })
            .collect()
    }

    fn batch_test_client(server: &MockServer) -> MetadataGatewayClient {
        let mut client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        client.title_batch_retry_base_delay = Duration::ZERO;
        client
    }

    #[tokio::test]
    async fn title_batch_asks_again_only_for_titles_over_the_creation_limit() {
        let server = MockServer::start().await;
        mount_batch_answers(
            &server,
            vec![
                vec![
                    batch_answer("Emberfall", Some(1), None),
                    batch_answer("Cinderwake", None, Some("CREATE_LIMIT")),
                    batch_answer("Ashgrove", Some(3), None),
                ],
                vec![batch_answer("Cinderwake", Some(2), None)],
            ],
        )
        .await;
        let queries = ["Emberfall", "Cinderwake", "Ashgrove"].map(batch_query);

        let results = batch_test_client(&server)
            .search_titles_batch(&queries, "movie", "eng", true, AdultTitles::LeaveOut)
            .await
            .expect("every title answered");

        assert_eq!(results.len(), 3);
        for (query, title_id) in queries.iter().zip([1, 2, 3]) {
            assert_eq!(results[query][0].smg_id, Some(title_id));
        }
        assert_eq!(
            asked_names(&server).await,
            [
                vec!["Emberfall", "Cinderwake", "Ashgrove"],
                vec!["Cinderwake"]
            ]
        );
    }

    #[tokio::test]
    async fn title_batch_refusals_that_never_clear_are_a_temporary_error() {
        // The failure, and how many requests it takes to give up on it.
        for (failure, requests) in [
            ("TEMPORARILY_UNAVAILABLE", 3),
            ("CREATE_LIMIT", 2),
            ("A_LATER_REASON", 1),
        ] {
            let server = MockServer::start().await;
            mount_batch_answers(
                &server,
                vec![vec![batch_answer("Emberfall", None, Some(failure))]],
            )
            .await;

            let error = batch_test_client(&server)
                .search_titles_batch(
                    &[batch_query("Emberfall")],
                    "movie",
                    "eng",
                    true,
                    AdultTitles::LeaveOut,
                )
                .await
                .expect_err("a refused title is not a missing one");

            assert!(
                matches!(error, AppError::TemporaryUnavailable { .. }),
                "{failure}: {error:?}"
            );
            assert_eq!(asked_names(&server).await.len(), requests, "{failure}");
        }
    }

    #[tokio::test]
    async fn title_batch_keeps_candidates_found_beside_a_lasting_refusal() {
        let server = MockServer::start().await;
        mount_batch_answers(
            &server,
            vec![vec![batch_answer(
                "Emberfall",
                Some(1),
                Some("TEMPORARILY_UNAVAILABLE"),
            )]],
        )
        .await;
        let query = batch_query("Emberfall");

        let results = batch_test_client(&server)
            .search_titles_batch(
                std::slice::from_ref(&query),
                "movie",
                "eng",
                true,
                AdultTitles::LeaveOut,
            )
            .await
            .expect("candidates are an answer");

        assert_eq!(results[&query][0].smg_id, Some(1));
        assert_eq!(asked_names(&server).await.len(), 3);
    }

    #[tokio::test]
    async fn title_batch_answer_without_a_failure_stays_not_found() {
        let server = MockServer::start().await;
        mount_batch_answers(&server, vec![vec![batch_answer("Emberfall", None, None)]]).await;
        let query = batch_query("Emberfall");

        let results = batch_test_client(&server)
            .search_titles_batch(
                std::slice::from_ref(&query),
                "movie",
                "eng",
                true,
                AdultTitles::LeaveOut,
            )
            .await
            .expect("a missing title is an answer");

        assert!(results[&query].is_empty());
        assert_eq!(asked_names(&server).await.len(), 1);
    }

    #[test]
    fn only_a_public_gateway_host_gets_the_gateway_pace() {
        let policy = |endpoint: &str| {
            unsigned_gateway_client(endpoint.to_string()).request_policy("fixture")
        };

        let lane = policy("https://gateway.example.com/graphql")
            .host_rps_override
            .expect("a public gateway is paced");
        assert_eq!(
            lane.profile,
            scryer_outbound_http::HostRpsProfile::limited(10.0, 100)
        );
        for endpoint in [
            "http://127.0.0.1:8080/graphql",
            "http://localhost:8080/graphql",
            "http://mock-gateway:8080/graphql",
        ] {
            assert!(policy(endpoint).host_rps_override.is_none(), "{endpoint}");
        }
    }

    #[tokio::test]
    async fn every_title_search_sends_the_callers_adult_choice() {
        let server = MockServer::start().await;
        for (operation, data) in [
            (
                super::OP_SEARCH_TITLES,
                json!({ "searchTitles": { "results": [] } }),
            ),
            (
                super::OP_SEARCH_TITLES_MULTI,
                json!({ "searchTitlesMulti": { "movies": [], "series": [], "anime": [] } }),
            ),
        ] {
            Mock::given(method("GET"))
                .and(path("/graphql"))
                .and(query_param("operationName", operation))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
                .mount(&server)
                .await;
        }
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {
                "searchTitlesBatch": [{
                    "query": "Fixture Movie", "type": "movie", "year": 2020, "results": []
                }]
            } })))
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        let queries = [MetadataSearchQuery {
            query: "Fixture Movie".to_string(),
            type_hint: "movie".to_string(),
            year: Some(2020),
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
        }];

        for (choice, sent) in [(AdultTitles::Include, true), (AdultTitles::LeaveOut, false)] {
            client
                .search_titles("fixture", "movie", 10, "eng", None, choice)
                .await
                .expect("title search");
            client
                .search_titles_multi("fixture", 10, "eng", choice)
                .await
                .expect("combined title search");
            client
                .search_titles_batch(&queries, "movie", "eng", false, choice)
                .await
                .expect("title batch search");

            let requests = server.received_requests().await.unwrap();
            let sent_choices = requests
                .iter()
                .rev()
                .take(3)
                .map(|request| {
                    let variables = request
                        .url
                        .query_pairs()
                        .find(|(name, _)| name == "variables")
                        .map(|(_, value)| {
                            serde_json::from_str::<serde_json::Value>(&value).unwrap()
                        })
                        .unwrap_or_else(|| {
                            serde_json::from_slice::<serde_json::Value>(&request.body).unwrap()
                                ["variables"]
                                .clone()
                        });
                    variables["includeAdult"].clone()
                })
                .collect::<Vec<_>>();
            assert_eq!(sent_choices, vec![json!(sent); 3]);
        }
    }

    #[tokio::test]
    async fn search_titles_multi_surfaces_gateway_errors_unchanged() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/graphql"))
            .and(query_param("operationName", super::OP_SEARCH_TITLES_MULTI))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(unknown_root_field_error("searchTitlesMulti")),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = unsigned_gateway_client(format!("{}/graphql", server.uri()));
        let error = client
            .search_titles_multi("fixture", 25, "eng", AdultTitles::LeaveOut)
            .await
            .unwrap_err();
        assert!(error.to_string().contains("Cannot query field"));
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[test]
    fn gateway_year_normalization_rejects_non_positive_sentinels() {
        assert_eq!(super::normalize_gateway_year(Some(2026)), Some(2026));
        assert_eq!(super::normalize_gateway_year(Some(0)), None);
        assert_eq!(super::normalize_gateway_year(Some(-1)), None);
        assert_eq!(super::normalize_gateway_year(None), None);
    }

    #[test]
    fn movie_response_deserializes_tmdb_id() {
        let data: super::MovieResponse = serde_json::from_value(json!({
            "movie": {
                "movie": {
                    "tvdb_id": 91_001,
                    "name": "External Movie",
                    "slug": "external-movie",
                    "year": 2026,
                    "status": "Released",
                    "overview": "External Movie overview",
                    "poster_url": "https://example.com/poster.jpg",
                    "language": "eng",
                    "original_language": "jpn",
                    "runtime_minutes": 100,
                    "sort_title": "External Movie",
                    "imdb_id": "tt9100100",
                    "tmdb_id": 810_010,
                    "anidb_id": null,
                    "studio": "Test Studio",
                    "tmdb_release_date": "2026-01-01"
                }
            }
        }))
        .expect("movie response should deserialize");

        assert_eq!(data.movie.movie.tmdb_id, Some(810_010));
        assert_eq!(data.movie.movie.original_language.as_deref(), Some("jpn"));
    }
}

#[derive(Deserialize)]
struct GraphqlResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphqlError>>,
}

/// A field read as loose JSON before: a value of another shape is kept aside
/// instead of failing the whole answer.
#[derive(Deserialize)]
#[serde(untagged)]
enum Lenient<T> {
    Expected(T),
    Other(serde::de::IgnoredAny),
}

impl<T> Lenient<T> {
    fn expected(self) -> Option<T> {
        match self {
            Self::Expected(value) => Some(value),
            Self::Other(_) => None,
        }
    }

    fn as_expected(&self) -> Option<&T> {
        match self {
            Self::Expected(value) => Some(value),
            Self::Other(_) => None,
        }
    }
}

#[derive(Deserialize)]
struct GraphqlError {
    message: String,
    #[serde(default)]
    extensions: Option<Lenient<GraphqlErrorExtensions>>,
}

impl GraphqlError {
    fn extensions(&self) -> Option<&GraphqlErrorExtensions> {
        self.extensions.as_ref()?.as_expected()
    }

    fn code(&self) -> Option<GraphqlErrorCode> {
        self.extensions()?.code.as_ref()?.as_expected().copied()
    }
}

#[derive(Deserialize)]
struct GraphqlErrorExtensions {
    #[serde(default)]
    code: Option<Lenient<GraphqlErrorCode>>,
    #[serde(default)]
    retry_after_seconds: Option<Lenient<u64>>,
}

/// The `extensions.code` values the gateway sends that Scryer acts on.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
enum GraphqlErrorCode {
    /// Every slot for the operation is busy; `retry_after_seconds` beside it.
    #[serde(rename = "QUEUE_FULL")]
    QueueFull,
    /// The APQ hash is not registered yet; send the full query.
    #[serde(rename = "PERSISTED_QUERY_NOT_FOUND")]
    PersistedQueryNotFound,
    /// Any other code, handled as a generic error.
    #[serde(other)]
    Other,
}

/// A batched artwork answer: `data` decoded alias by alias, errors beside it.
#[derive(Deserialize)]
struct PartialGraphqlResponse {
    /// `Some` with `null` set for an explicit `null`, `None` when absent.
    #[serde(default, deserialize_with = "present_partial_data")]
    data: Option<ArtworkPartialData>,
    #[serde(default)]
    errors: Option<Lenient<Vec<PartialGraphqlError>>>,
}

#[derive(Deserialize)]
#[serde(transparent)]
struct PartialGraphqlError(Lenient<PartialGraphqlErrorFields>);

#[derive(Deserialize)]
struct PartialGraphqlErrorFields {
    #[serde(default)]
    message: Option<Lenient<String>>,
}

impl PartialGraphqlError {
    fn message(self) -> Option<String> {
        self.0.expected()?.message?.expected()
    }
}

fn present_partial_data<'de, D>(deserializer: D) -> Result<Option<ArtworkPartialData>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    ArtworkPartialData::deserialize(deserializer).map(Some)
}

/// Maps a GraphQL error the gateway tags with a known `extensions.code` to a
/// typed error. Errors without a known code stay with the caller's generic
/// handling.
fn classify_graphql_error(error: &GraphqlError) -> Option<AppError> {
    match error.code()? {
        GraphqlErrorCode::QueueFull => {
            let retry_after = error
                .extensions()
                .and_then(|extensions| extensions.retry_after_seconds.as_ref())
                .and_then(Lenient::as_expected)
                .copied()
                .filter(|seconds| *seconds > 0)
                .map(Duration::from_secs);
            Some(AppError::temporary_unavailable_reason(
                scryer_application::MetadataGatewayReason::QueueFull,
                error.message.clone(),
                retry_after,
            ))
        }
        GraphqlErrorCode::PersistedQueryNotFound | GraphqlErrorCode::Other => None,
    }
}

// --- Discovery types ---

#[derive(Deserialize)]
struct DiscoverPublicFeedResponse {
    #[serde(rename = "discoverPublicFeed")]
    discover_public_feed: DiscoveryDashboardResult,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TitlePanelVariables<'a> {
    ids: [i64; 1],
    language: &'a str,
    watch_region: &'a str,
    include_card: bool,
}

#[derive(Deserialize)]
struct TitlePanelResponse {
    titles: TitlePanelTitles,
}

#[derive(Deserialize)]
struct TitlePanelTitles {
    #[serde(default)]
    movies: Vec<TitlePanelItem>,
    #[serde(default)]
    series: Vec<TitlePanelItem>,
    #[serde(default)]
    redirects: Vec<TitleRedirectItem>,
}

/// A movie or a series as the title panel document spells both.
#[derive(Deserialize)]
struct TitlePanelItem {
    id: i64,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    runtime_minutes: i32,
    /// A series' network is selected under this name.
    #[serde(default)]
    studio: String,
    /// Selected for a series only.
    #[serde(default)]
    seasons: Option<Vec<TitlePanelSeasonItem>>,
    #[serde(default)]
    credits: Vec<CreditItem>,
    #[serde(default)]
    trailers: Vec<TitleTrailerItem>,
    #[serde(default)]
    watch_providers: Vec<TitleWatchProviderItem>,
    // The card, selected only when it was asked for.
    #[serde(default)]
    tvdb_id: Option<i64>,
    #[serde(default)]
    tmdb_id: Option<i64>,
    /// Selected for a movie only.
    #[serde(default)]
    imdb_id: Option<String>,
    #[serde(default)]
    name: String,
    /// A series' `sort_name` is selected under this name.
    #[serde(default)]
    sort_title: String,
    #[serde(default)]
    original_language: Option<String>,
    #[serde(default)]
    year: Option<i32>,
    #[serde(default)]
    overview: String,
    #[serde(default)]
    poster_url: String,
    /// The gateway's own answer for the title.
    #[serde(default)]
    is_adult: bool,
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
    #[serde(default)]
    content_ratings: Vec<ContentRatingItem>,
    #[serde(default)]
    canonical_tags: Vec<CanonicalTagItem>,
    #[serde(default)]
    rating: Option<f64>,
    #[serde(default)]
    rating_sources: Vec<String>,
    #[serde(default)]
    external_ratings: Vec<ExternalRatingItem>,
    #[serde(default)]
    artworks: Vec<ArtworkItem>,
}

#[derive(Deserialize)]
struct TitlePanelSeasonItem {
    number: i32,
}

/// The asked title's panel, or that of the title it was merged into. `None`
/// when the gateway answered with neither.
fn title_panel_from_gateway(
    titles: TitlePanelTitles,
    request: &scryer_application::TitlePanelRequest<'_>,
) -> Option<scryer_application::TitlePanel> {
    let served_id = titles
        .redirects
        .iter()
        .find(|redirect| redirect.from_id == request.smg_title_id)
        .map_or(request.smg_title_id, |redirect| redirect.to_id);
    let item = titles
        .movies
        .into_iter()
        .chain(titles.series)
        .find(|title| title.id == served_id || title.id == request.smg_title_id)?;
    let media = scryer_application::DiscoveryTitleMedia {
        entity: request.entity,
        smg_title_id: Some(item.id),
        slug: some_text(item.slug),
        status: some_text(item.status),
        runtime_minutes: Some(item.runtime_minutes).filter(|minutes| *minutes > 0),
        studio: some_text(item.studio),
        season_count: item.seasons.map(|seasons| {
            let numbered = seasons.iter().filter(|season| season.number > 0).count();
            i32::try_from(numbered).unwrap_or(i32::MAX)
        }),
        certification_label: None,
        credits: credits_from_gateway(item.credits),
        trailers: trailers_from_items(item.trailers),
        watch_providers: watch_providers_from_items(item.watch_providers),
    };
    let card = request
        .include_card
        .then(|| scryer_application::TitlePanelCard {
            smg_id: Some(item.id),
            tvdb_id: item.tvdb_id,
            tmdb_id: item.tmdb_id,
            imdb_id: item.imdb_id.and_then(some_text),
            external_ids: external_ids_from_gateway(item.external_ids),
            name: item.name,
            sort_title: item.sort_title,
            original_language: item.original_language,
            year: normalize_gateway_year(item.year),
            overview: item.overview,
            poster_url: normalize_artwork_url(&item.poster_url),
            background_url: pick_artwork_url(&item.artworks, "background"),
            is_adult: item.is_adult,
            canonical_tags: canonical_tags_from_gateway(item.canonical_tags),
            ratings: rating_summary_from_gateway(
                item.rating,
                item.rating_sources,
                item.external_ratings,
            ),
            content_ratings: content_ratings_from_gateway(item.content_ratings),
        });
    Some(scryer_application::TitlePanel { card, media })
}

fn some_text(value: String) -> Option<String> {
    let value = trimmed(value);
    (!value.is_empty()).then_some(value)
}

#[derive(Serialize)]
struct TitleTrailersVariables<'a> {
    ids: [i64; 1],
    language: &'a str,
}

#[derive(Deserialize)]
struct TitleTrailersResponse {
    titles: TitleTrailersTitles,
}

#[derive(Deserialize)]
struct TitleTrailersTitles {
    #[serde(default)]
    movies: Vec<TitleTrailersTitle>,
    #[serde(default)]
    series: Vec<TitleTrailersTitle>,
}

#[derive(Deserialize)]
struct TitleTrailersTitle {
    id: i64,
    #[serde(default)]
    trailers: Vec<TitleTrailerItem>,
}

#[derive(Deserialize)]
struct TitleTrailerItem {
    #[serde(default)]
    site: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    url: String,
    language: Option<String>,
    name: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    official: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleWatchProvidersVariables<'a> {
    ids: [i64; 1],
    language: &'a str,
    watch_region: &'a str,
}

#[derive(Deserialize)]
struct TitleWatchProvidersResponse {
    titles: TitleWatchProvidersTitles,
}

#[derive(Deserialize)]
struct TitleWatchProvidersTitles {
    #[serde(default)]
    movies: Vec<TitleWatchProvidersTitle>,
    #[serde(default)]
    series: Vec<TitleWatchProvidersTitle>,
}

#[derive(Deserialize)]
struct TitleWatchProvidersTitle {
    id: i64,
    #[serde(default)]
    watch_providers: Vec<TitleWatchProviderItem>,
}

#[derive(Deserialize)]
struct TitleWatchProviderItem {
    #[serde(default)]
    provider_id: i32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    access_type: String,
}

/// The offers of the asked title, in the gateway's order. An offer of a kind
/// this build does not know, or from a service with no name, cannot be shown
/// and is left out.
fn title_watch_providers_from_gateway(
    titles: TitleWatchProvidersTitles,
    smg_title_id: i64,
) -> Vec<TitleWatchProvider> {
    titles
        .movies
        .into_iter()
        .chain(titles.series)
        .find(|title| title.id == smg_title_id)
        .map(|title| watch_providers_from_items(title.watch_providers))
        .unwrap_or_default()
}

fn watch_providers_from_items(items: Vec<TitleWatchProviderItem>) -> Vec<TitleWatchProvider> {
    items
        .into_iter()
        .filter_map(|item| {
            let access = TitleWatchAccess::from_gateway(&item.access_type)?;
            let name = item.name.trim();
            (!name.is_empty()).then(|| TitleWatchProvider {
                provider_id: item.provider_id,
                name: name.to_string(),
                access,
            })
        })
        .collect()
}

/// The trailers of the asked title, in the gateway's order. A trailer with no
/// link cannot be opened and is left out.
fn title_trailers_from_gateway(
    titles: TitleTrailersTitles,
    smg_title_id: i64,
) -> Vec<TitleTrailer> {
    titles
        .movies
        .into_iter()
        .chain(titles.series)
        .find(|title| title.id == smg_title_id)
        .map(|title| trailers_from_items(title.trailers))
        .unwrap_or_default()
}

fn trailers_from_items(items: Vec<TitleTrailerItem>) -> Vec<TitleTrailer> {
    items
        .into_iter()
        .filter(|item| !item.url.trim().is_empty())
        .map(|item| TitleTrailer {
            site: TitleTrailerSite::from_gateway(&item.site),
            key: item.key,
            url: item.url,
            language: item.language.filter(|value| !value.is_empty()),
            name: item.name.filter(|value| !value.is_empty()),
            kind: item
                .kind
                .as_deref()
                .and_then(TitleTrailerKind::from_gateway),
            official: item.official,
        })
        .collect()
}

#[derive(Deserialize)]
struct TitleRecommendationsResponse {
    #[serde(rename = "titleRecommendations")]
    title_recommendations: DiscoveryRelatedResult,
}

#[derive(Deserialize)]
struct LibraryGraphResponse {
    #[serde(rename = "libraryGraph")]
    library_graph: LibraryGraphGatewayResult,
}

#[derive(Deserialize)]
struct SubmitDiscoveryContextSnapshotResponse {
    #[serde(rename = "submitDiscoveryContextSnapshot")]
    submit_discovery_context_snapshot: DiscoveryContextSnapshotSubmitResult,
}

#[derive(Deserialize)]
struct DiscoveryContextSnapshotStatusResponse {
    #[serde(rename = "discoveryContextSnapshotStatus")]
    discovery_context_snapshot_status: DiscoveryContextSnapshotStatusResult,
}

#[derive(Deserialize)]
struct DiscoveryContextSnapshotPageResponse {
    #[serde(rename = "discoveryContextSnapshotPage")]
    discovery_context_snapshot_page: DiscoveryContextSnapshotPageResult,
}

#[derive(Deserialize)]
struct DiscoveryContextChangesResponse {
    #[serde(rename = "discoveryContextChanges")]
    discovery_context_changes: DiscoveryContextChangesResult,
}

#[derive(Deserialize)]
struct AcknowledgeDiscoveryContextSnapshotResponse {
    #[serde(rename = "acknowledgeDiscoveryContextSnapshot")]
    acknowledge_discovery_context_snapshot: DiscoveryContextSnapshotAckResult,
}

// --- Search types ---

#[derive(Deserialize)]
struct SearchTvdbResponse {
    #[serde(rename = "searchTvdb")]
    search_tvdb: SearchTvdbResult,
}

#[derive(Deserialize)]
struct SearchTvdbBatchResponse {
    #[serde(rename = "searchTvdbBatch")]
    search_tvdb_batch: Vec<SearchTvdbBatchResult>,
}

#[derive(Deserialize)]
struct SearchTvdbBatchResult {
    query: String,
    #[serde(rename = "type")]
    type_hint: Option<String>,
    year: Option<i32>,
    results: Vec<SearchTvdbItem>,
}

#[derive(Deserialize)]
struct SearchTvdbResult {
    results: Vec<SearchTvdbItem>,
}

#[derive(Deserialize)]
struct SearchTvdbItem {
    #[serde(rename = "tvdb_id")]
    tvdb_id: i64,
    #[serde(default)]
    title_id: Option<i64>,
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
    name: String,
    year: Option<i32>,
    #[serde(default)]
    auto_match_safe: bool,
    #[serde(default)]
    auto_match_signals: Vec<String>,
}

fn validate_search_tvdb_batch_echo(
    expected: &MetadataSearchQuery,
    actual: &SearchTvdbBatchResult,
) -> AppResult<()> {
    if actual.query != expected.query
        || actual.type_hint.as_deref() != Some(expected.type_hint.as_str())
        || actual.year != expected.year
    {
        return Err(AppError::Repository(format!(
            "metadata gateway batch response mismatch: expected query={:?} type={:?} year={:?}, got query={:?} type={:?} year={:?}",
            expected.query,
            expected.type_hint,
            expected.year,
            actual.query,
            actual.type_hint,
            actual.year
        )));
    }

    Ok(())
}

fn validate_search_titles_batch_echo(
    expected: &MetadataSearchQuery,
    actual: &SearchTitlesBatchItem,
) -> AppResult<()> {
    if actual.query != expected.query
        || actual.type_hint.as_deref() != Some(expected.type_hint.as_str())
        || actual.year != expected.year
    {
        return Err(AppError::Repository(format!(
            "metadata gateway title batch response mismatch: expected query={:?} type={:?} year={:?}, got query={:?} type={:?} year={:?}",
            expected.query,
            expected.type_hint,
            expected.year,
            actual.query,
            actual.type_hint,
            actual.year
        )));
    }

    Ok(())
}

#[derive(Deserialize)]
struct SearchTvdbRichItem {
    tvdb_id: i64,
    #[serde(default)]
    title_id: Option<i64>,
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
    name: String,
    imdb_id: Option<String>,
    slug: Option<String>,
    #[serde(rename = "type")]
    type_hint: Option<String>,
    year: Option<i32>,
    status: Option<String>,
    overview: Option<String>,
    popularity: Option<f64>,
    poster_url: Option<String>,
    language: Option<String>,
    runtime_minutes: Option<i32>,
    sort_title: Option<String>,
}

#[derive(Deserialize)]
struct SearchTvdbRichResponse {
    #[serde(rename = "searchTvdb")]
    search_tvdb: SearchTvdbRichResult,
}

#[derive(Deserialize)]
struct SearchTvdbRichResult {
    results: Vec<SearchTvdbRichItem>,
}

#[derive(Deserialize)]
struct SearchTitlesResponse {
    #[serde(rename = "searchTitles")]
    search_titles: SearchTitlesResult,
}

#[derive(Deserialize)]
struct SearchTitlesResult {
    results: Vec<TitleSearchItem>,
}

#[derive(Deserialize)]
struct SearchTitlesMultiResponse {
    #[serde(rename = "searchTitlesMulti")]
    search_titles_multi: SearchTitlesMultiResult,
}

#[derive(Deserialize)]
struct SearchTitlesMultiResult {
    movies: Vec<TitleSearchItem>,
    series: Vec<TitleSearchItem>,
    anime: Vec<TitleSearchItem>,
}

#[derive(Deserialize)]
struct TitleSearchItem {
    is_adult: bool,
    title_id: i64,
    primary_source: String,
    tvdb_id: Option<i64>,
    imdb_id: String,
    #[serde(rename = "type")]
    type_hint: String,
    name: String,
    slug: String,
    year: i32,
    status: String,
    overview: String,
    poster_url: String,
    language: String,
    runtime_minutes: i32,
    popularity: f64,
    sort_title: String,
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
}

fn rich_metadata_from_title_search_item(item: TitleSearchItem) -> RichMetadataSearchItem {
    RichMetadataSearchItem {
        is_adult: item.is_adult,
        tvdb_id: item.tvdb_id.map_or_default(|id| id.to_string()),
        smg_id: Some(item.title_id),
        primary_source: Some(item.primary_source),
        external_ids: external_ids_from_gateway(item.external_ids),
        name: item.name,
        imdb_id: Some(item.imdb_id),
        slug: Some(item.slug),
        type_hint: Some(item.type_hint),
        year: normalize_gateway_year(Some(item.year)),
        status: Some(item.status),
        overview: Some(item.overview),
        popularity: Some(item.popularity),
        poster_url: normalize_optional_artwork_url(Some(item.poster_url)),
        language: Some(item.language),
        runtime_minutes: Some(item.runtime_minutes),
        sort_title: Some(item.sort_title),
    }
}

#[derive(Deserialize)]
struct SearchTitlesBatchResponse {
    #[serde(rename = "searchTitlesBatch")]
    search_titles_batch: Vec<SearchTitlesBatchItem>,
}

#[derive(Deserialize)]
struct SearchTitlesBatchItem {
    query: String,
    #[serde(rename = "type")]
    type_hint: Option<String>,
    year: Option<i32>,
    results: Vec<TitleSearchBatchResultItem>,
    #[serde(default)]
    failure: Option<TitleLookupFailure>,
}

/// Why the gateway did not create a title a batch search asked for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
enum TitleLookupFailure {
    /// The title could not be looked up or created now.
    #[serde(rename = "TEMPORARILY_UNAVAILABLE")]
    TemporarilyUnavailable,
    /// The request already started as many creations as one request may.
    #[serde(rename = "CREATE_LIMIT")]
    CreateLimit,
    /// A reason this release does not know.
    #[serde(other)]
    Unknown,
}

/// What every search of a title batch has in common.
#[derive(Clone, Copy)]
struct TitleBatchScope<'a> {
    kind: &'a str,
    language: &'a str,
    create_missing: bool,
    adult_titles: AdultTitles,
}

/// A title search the gateway has not answered for good yet.
struct PendingTitleSearch<'a> {
    query: &'a MetadataSearchQuery,
    temporary_failures: u32,
    /// What the last answer found beside its failure: names that are not
    /// certain to be the title asked for.
    found: Vec<MetadataSearchItem>,
}

impl PendingTitleSearch<'_> {
    /// Ends a search the gateway keeps refusing. Candidates it did find are the
    /// answer; with none, the call fails.
    fn settle_refused(
        self,
        results: &mut HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>,
    ) -> AppResult<()> {
        if self.found.is_empty() {
            return Err(AppError::temporary_unavailable(
                "the metadata gateway could not finish looking up every title; try again later",
                None,
            ));
        }
        results.insert(self.query.clone(), self.found);
        Ok(())
    }
}

fn metadata_search_item_from_title_batch(entry: TitleSearchBatchResultItem) -> MetadataSearchItem {
    MetadataSearchItem {
        is_adult: entry.is_adult,
        tvdb_id: entry.tvdb_id.map_or_default(|id| id.to_string()),
        smg_id: Some(entry.title_id),
        primary_source: Some(entry.primary_source),
        external_ids: external_ids_from_gateway(entry.external_ids),
        name: entry.name,
        year: normalize_gateway_year(entry.year),
        auto_match_safe: entry.auto_match_safe,
        auto_match_signals: entry.auto_match_signals,
    }
}

#[derive(Deserialize)]
struct TitleSearchBatchResultItem {
    is_adult: bool,
    title_id: i64,
    primary_source: String,
    tvdb_id: Option<i64>,
    name: String,
    year: Option<i32>,
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
    #[serde(default)]
    auto_match_safe: bool,
    #[serde(default)]
    auto_match_signals: Vec<String>,
}

// --- Multi-search types ---

#[derive(Deserialize)]
struct SearchTvdbMultiResponse {
    #[serde(rename = "searchTvdbMulti")]
    search_tvdb_multi: SearchTvdbMultiResult,
}

#[derive(Deserialize)]
struct SearchTvdbMultiResult {
    movies: Vec<SearchTvdbRichItem>,
    series: Vec<SearchTvdbRichItem>,
    anime: Vec<SearchTvdbRichItem>,
}

// --- Movie types ---

#[derive(Deserialize)]
struct ArtworkMovieResult {
    movie: ArtworkTitleItem,
}

#[derive(Deserialize)]
struct ArtworkTitleItem {
    tvdb_id: i64,
    poster_url: String,
    #[serde(default)]
    artworks: Vec<ArtworkItem>,
}

#[derive(Deserialize)]
struct MetadataBulkResponse {
    #[serde(rename = "metadataBulk")]
    metadata_bulk: MetadataBulkResult,
}

#[derive(Deserialize)]
struct MetadataBulkResult {
    movies: Vec<MovieItem>,
    series: Vec<SeriesItem>,
}

#[derive(Deserialize)]
struct MovieResponse {
    movie: MovieResult,
}

#[derive(Deserialize)]
struct MovieResult {
    movie: MovieItem,
}

#[derive(Deserialize)]
struct TitlesResponse {
    titles: TitlesResult,
}

#[derive(Deserialize)]
struct TitlesResult {
    #[serde(default)]
    movies: Vec<MovieItem>,
    /// Absent from gateways and fixtures that predate series on the title
    /// surface, and from documents that do not select it.
    #[serde(default)]
    series: Vec<SeriesItem>,
    #[serde(default)]
    missing_ids: Vec<i64>,
    #[serde(default)]
    redirects: Vec<TitleRedirectItem>,
}

#[derive(Deserialize)]
struct TitleRedirectItem {
    from_id: i64,
    to_id: i64,
}

#[derive(Deserialize)]
struct ResolveTitlesResponse {
    #[serde(rename = "resolveTitles")]
    resolve_titles: Vec<TitleResolutionItem>,
}

#[derive(Deserialize)]
struct TitleResolutionItem {
    ref_index: usize,
    resolved: bool,
    title_id: Option<i64>,
    kind: String,
    primary_source: String,
    redirected_from: Option<i64>,
    created: bool,
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
    reason: String,
}

impl From<TitleResolutionItem> for TitleResolution {
    fn from(item: TitleResolutionItem) -> Self {
        Self {
            ref_index: item.ref_index,
            resolved: item.resolved,
            smg_id: item.title_id,
            kind: item.kind,
            primary_source: item.primary_source,
            redirected_from: item.redirected_from,
            created: item.created,
            external_ids: external_ids_from_gateway(item.external_ids),
            reason: TitleResolutionReason::from_wire(&item.reason),
        }
    }
}

struct TitleRefInput {
    id: Option<i64>,
    external_ids: Vec<MetadataExternalIdInput>,
}

impl TitleRefInput {
    /// Whether the ref names a provider id stable enough to re-resolve a
    /// deleted SMG title from (IMDb alone is not).
    fn has_stable_provider_id(&self) -> bool {
        self.external_ids
            .iter()
            .any(|external_id| external_id.source.is_stable())
    }

    fn query(&self) -> TitleRefQuery<'_> {
        TitleRefQuery {
            id: self.id,
            external_ids: &self.external_ids,
        }
    }
}

/// One `TitleRefInput` as sent to `resolveTitles`, borrowing its ids.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleRefQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<i64>,
    external_ids: &'a [MetadataExternalIdInput],
}

impl TitleRefQuery<'_> {
    /// Whether the ref names a series by an id SMG creates anime series from,
    /// and by no id of a TVDB or TMDB show.
    fn is_anime_creatable(&self, kind: TitleRefKind) -> bool {
        let names = |wanted: &[ExternalIdSource]| {
            self.external_ids
                .iter()
                .any(|external_id| wanted.contains(&external_id.source))
        };
        kind == TitleRefKind::Series
            && names(&[ExternalIdSource::AniDb, ExternalIdSource::Mal])
            && !names(&[ExternalIdSource::Tvdb, ExternalIdSource::Tmdb])
    }
}

#[derive(Serialize)]
struct MetadataExternalIdInput {
    source: ExternalIdSource,
    kind: TitleRefKind,
    id: String,
}

/// The providers a title ref names ids from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum ExternalIdSource {
    Tvdb,
    Tmdb,
    Imdb,
    AniDb,
    Mal,
    AniList,
}

impl ExternalIdSource {
    /// Stable enough to re-resolve a deleted SMG title from.
    fn is_stable(self) -> bool {
        match self {
            Self::Tvdb | Self::Tmdb | Self::AniDb | Self::Mal | Self::AniList => true,
            Self::Imdb => false,
        }
    }
}

/// The title kinds Scryer resolves and fetches by ref.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum TitleRefKind {
    Movie,
    Series,
}

impl TitleRefKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
        }
    }
}

fn title_ref_input_from_ref(reference: &MovieTitleRef) -> TitleRefInput {
    title_ref_input(
        reference.smg_id,
        TitleRefKind::Movie,
        reference.tvdb_id,
        reference.tmdb_id,
        reference.imdb_id.as_deref(),
    )
}

fn series_title_ref_input_from_ref(reference: &SeriesTitleRef) -> TitleRefInput {
    let mut input = title_ref_input(
        reference.smg_id,
        TitleRefKind::Series,
        reference.tvdb_id,
        reference.tmdb_id,
        reference.imdb_id.as_deref(),
    );
    for (source, id) in [
        (ExternalIdSource::AniDb, reference.anidb_id),
        (ExternalIdSource::Mal, reference.mal_id),
        (ExternalIdSource::AniList, reference.anilist_id),
    ] {
        if let Some(id) = id {
            input.external_ids.push(MetadataExternalIdInput {
                source,
                kind: TitleRefKind::Series,
                id: id.to_string(),
            });
        }
    }
    input
}

fn title_ref_input(
    smg_id: Option<i64>,
    kind: TitleRefKind,
    tvdb_id: Option<i64>,
    tmdb_id: Option<i64>,
    imdb_id: Option<&str>,
) -> TitleRefInput {
    let mut external_ids = Vec::with_capacity(3);
    if let Some(tvdb_id) = tvdb_id {
        external_ids.push(MetadataExternalIdInput {
            source: ExternalIdSource::Tvdb,
            kind,
            id: tvdb_id.to_string(),
        });
    }
    if let Some(tmdb_id) = tmdb_id {
        external_ids.push(MetadataExternalIdInput {
            source: ExternalIdSource::Tmdb,
            kind,
            id: tmdb_id.to_string(),
        });
    }
    if let Some(imdb_id) = imdb_id.map(str::trim).filter(|value| !value.is_empty()) {
        external_ids.push(MetadataExternalIdInput {
            source: ExternalIdSource::Imdb,
            kind,
            id: imdb_id.to_string(),
        });
    }

    TitleRefInput {
        id: smg_id,
        external_ids,
    }
}

/// Which half of a `titles` answer a title-id fetch reads, and what it asks for.
#[derive(Clone, Copy, Debug)]
enum TitleFetchKind {
    Movie,
    Series {
        include_episodes: bool,
        include_episode_orders: bool,
    },
}

impl TitleFetchKind {
    fn resolve_kind(self) -> TitleRefKind {
        match self {
            Self::Movie => TitleRefKind::Movie,
            Self::Series { .. } => TitleRefKind::Series,
        }
    }

    fn titles_variables<'a>(
        self,
        ids: &'a [i64],
        language: &'a str,
        release_date_region: &'a str,
    ) -> TitlesVariables<'a> {
        let (include_episodes, include_episode_orders) = match self {
            Self::Movie => (None, None),
            Self::Series {
                include_episodes,
                include_episode_orders,
            } => (Some(include_episodes), Some(include_episode_orders)),
        };
        TitlesVariables {
            ids,
            language,
            include_episodes,
            include_episode_orders,
            release_date_region,
        }
    }
}

struct TitleRefFetch<T> {
    by_ref_index: HashMap<usize, T>,
    redirects: Vec<(i64, i64)>,
    missing_ref_indexes: Vec<usize>,
    unresolved_reasons: HashMap<usize, TitleResolutionReason>,
}

#[derive(Deserialize)]
struct MovieItem {
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
    #[serde(default)]
    id: Option<i64>,
    #[serde(default)]
    title_id: Option<i64>,
    #[serde(default)]
    primary_source: String,
    tvdb_id: Option<i64>,
    name: String,
    slug: String,
    year: Option<i32>,
    status: String,
    overview: String,
    poster_url: String,
    language: String,
    #[serde(default)]
    original_language: Option<String>,
    runtime_minutes: i32,
    sort_title: String,
    imdb_id: String,
    #[serde(default)]
    tmdb_id: Option<i64>,
    #[serde(default)]
    tmdb_popularity: Option<f64>,
    #[serde(default)]
    tmdb_vote_average: Option<f64>,
    #[serde(default)]
    tmdb_vote_count: Option<i64>,
    #[serde(default)]
    anidb_id: Option<i64>,
    /// The gateway's own answer for the title. A tag's `is_adult` says only
    /// that the tag is adult.
    #[serde(default)]
    is_adult: bool,
    #[serde(default)]
    canonical_tags: Vec<CanonicalTagItem>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(default)]
    content_ratings: Vec<ContentRatingItem>,
    #[serde(default)]
    mdblist: Option<MdblistItem>,
    #[serde(default)]
    awards: Vec<AwardItem>,
    studio: String,
    #[serde(default)]
    production_companies: Option<Vec<String>>,
    tmdb_release_date: Option<String>,
    #[serde(default)]
    release_dates: MovieReleaseDatesItem,
    #[serde(default)]
    rating: Option<f64>,
    #[serde(default)]
    rating_sources: Vec<String>,
    #[serde(default)]
    external_ratings: Vec<ExternalRatingItem>,
    #[serde(default)]
    credits: Vec<CreditItem>,
    #[serde(default)]
    artworks: Vec<ArtworkItem>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct MovieReleaseDatesItem {
    #[serde(default)]
    fetched: bool,
    #[serde(default)]
    theatrical_dates: Vec<String>,
    #[serde(default)]
    digital_dates: Vec<String>,
    #[serde(default)]
    physical_dates: Vec<String>,
    #[serde(default)]
    any_market_theatrical_dates: Vec<String>,
    #[serde(default)]
    any_market_digital_dates: Vec<String>,
    #[serde(default)]
    any_market_physical_dates: Vec<String>,
    #[serde(default)]
    any_market_home_dates_unusable: bool,
}

#[derive(Clone, Debug, Deserialize)]
struct MetadataExternalIdItem {
    source: String,
    /// The entity kind the id names at its source (`movie`, `series`,
    /// `anime`, `title`, ...). A blank kind leaves the id kindless.
    kind: String,
    id: String,
}

fn external_ids_from_gateway(items: Vec<MetadataExternalIdItem>) -> Vec<ExternalId> {
    items
        .into_iter()
        .filter_map(|item| {
            let source = item.source.trim();
            let value = item.id.trim();
            if source.is_empty() || value.is_empty() {
                return None;
            }
            // SMG's own id always names one of its titles (its key is
            // `smg:title:N`), but search results kind it by facet. Hydration
            // stores it as `title`, so a facet kind here kept a second copy of
            // the same id on every title.
            let kind = if source.eq_ignore_ascii_case("smg") {
                Some("title".to_string())
            } else {
                scryer_domain::normalize_external_id_kind(&item.kind)
            };
            Some(match kind {
                Some(kind) => ExternalId::with_kind(source, kind, value),
                None => ExternalId::new(source, value),
            })
        })
        .collect()
}

#[derive(Clone, Debug, Deserialize)]
struct ExternalRatingItem {
    source: String,
    #[serde(default)]
    value: Option<f64>,
    #[serde(default)]
    score: Option<f64>,
    normalized: f64,
    #[serde(default)]
    votes: Option<i32>,
    url: String,
}

#[derive(Clone, Debug, Deserialize)]
struct CreditItem {
    kind: String,
    person_id: String,
    person_name: String,
    #[serde(default)]
    person_original_name: String,
    #[serde(default)]
    person_image_url: String,
    #[serde(default)]
    person_source: String,
    #[serde(default)]
    person_external_id: String,
    #[serde(default)]
    character_name: String,
    #[serde(default)]
    language: String,
    #[serde(default)]
    billing_order: i32,
    #[serde(default)]
    episode_count: Option<i32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ContentCertificationItem {
    #[serde(default)]
    value: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    release_type: Option<i32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct ContentRatingItem {
    #[serde(default)]
    country: String,
    #[serde(default)]
    certifications: Vec<ContentCertificationItem>,
    #[serde(default)]
    age_rating: Option<i32>,
    #[serde(default)]
    age_rating_source: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct MdblistItem {
    #[serde(default)]
    mdblist_id: String,
    #[serde(default)]
    trakt_id: Option<i64>,
    #[serde(default)]
    score: Option<f64>,
    #[serde(default)]
    score_average: Option<f64>,
    #[serde(default)]
    age_rating: Option<i32>,
    #[serde(default)]
    certification: String,
    #[serde(default)]
    commonsense: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct AwardItem {
    #[serde(default)]
    award_qid: String,
    #[serde(default)]
    award_label: String,
    #[serde(default)]
    year: Option<i32>,
    #[serde(default)]
    recipient_qid: String,
    #[serde(default)]
    recipient_label: String,
    #[serde(default)]
    claim_side: String,
}

/// `value` without surrounding whitespace, keeping its buffer when there is
/// nothing to trim.
fn trimmed(value: String) -> String {
    let trimmed = value.trim();
    if trimmed.len() == value.len() {
        value
    } else {
        trimmed.to_string()
    }
}

fn content_ratings_from_gateway(items: Vec<ContentRatingItem>) -> Vec<ContentRating> {
    items
        .into_iter()
        .filter_map(|item| {
            let country = trimmed(item.country);
            let certifications = item
                .certifications
                .into_iter()
                .filter_map(|certification| {
                    let value = trimmed(certification.value);
                    (!value.is_empty()).then(|| ContentCertification {
                        value,
                        source: trimmed(certification.source),
                        release_type: certification.release_type,
                    })
                })
                .collect::<Vec<_>>();
            // A country row with neither a certification nor an age carries no fact; dropping it
            // keeps `content_ratings` empty-means-nothing-known rather than empty-shaped rows.
            (!certifications.is_empty() || item.age_rating.is_some()).then(|| ContentRating {
                country,
                certifications,
                age_rating: item.age_rating,
                age_rating_source: item
                    .age_rating_source
                    .map(trimmed)
                    .filter(|source| !source.is_empty()),
            })
        })
        .collect()
}

fn mdblist_from_gateway(item: Option<MdblistItem>) -> Option<MdblistSummary> {
    item.map(|item| MdblistSummary {
        mdblist_id: trimmed(item.mdblist_id),
        trakt_id: item.trakt_id,
        score: item.score,
        score_average: item.score_average,
        age_rating: item.age_rating,
        certification: trimmed(item.certification),
        commonsense: item.commonsense,
    })
}

fn awards_from_gateway(items: Vec<AwardItem>) -> Vec<TitleAward> {
    items
        .into_iter()
        .filter_map(|item| {
            let award_qid = trimmed(item.award_qid);
            let award_label = trimmed(item.award_label);
            (!award_qid.is_empty() || !award_label.is_empty()).then(|| TitleAward {
                award_qid,
                award_label,
                year: item.year,
                recipient_qid: trimmed(item.recipient_qid),
                recipient_label: trimmed(item.recipient_label),
                claim_side: trimmed(item.claim_side),
            })
        })
        .collect()
}

fn genres_from_gateway(genres: Vec<String>) -> Vec<String> {
    genres
        .into_iter()
        .map(trimmed)
        .filter(|genre| !genre.is_empty())
        .collect()
}

#[derive(Clone, Debug, Deserialize)]
struct CanonicalTagItem {
    #[serde(default)]
    affinity_signals: Vec<scryer_domain::CanonicalMediaAffinitySignal>,
    key: String,
    category: String,
    name: String,
    #[serde(default)]
    confidence: Option<f64>,
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default)]
    source_tag_keys: Vec<String>,
    #[serde(default)]
    is_adult: bool,
    #[serde(default)]
    is_spoiler: bool,
}

fn rating_summary_from_gateway(
    rating: Option<f64>,
    rating_sources: Vec<String>,
    external_ratings: Vec<ExternalRatingItem>,
) -> TitleRatingSummary {
    let rating_sources = rating_sources
        .into_iter()
        .map(trimmed)
        .filter(|source| !source.is_empty())
        .collect();
    let external_ratings = external_ratings
        .into_iter()
        .filter_map(|rating| {
            let source = trimmed(rating.source);
            if source.is_empty() {
                return None;
            }
            let rating = TitleExternalRating {
                source,
                value: rating.value,
                score: rating.score,
                normalized: rating.normalized,
                votes: rating.votes,
                url: trimmed(rating.url),
            };
            rating.is_rated().then_some(rating)
        })
        .collect();
    TitleRatingSummary {
        rating: rating.filter(|rating| *rating > 0.0),
        rating_sources,
        external_ratings,
    }
}

/// Credits are cached verbatim: SMG owns ordering and crew/cast selection, so the
/// only rows dropped here are the ones with no person to key on.
fn credits_from_gateway(items: Vec<CreditItem>) -> Vec<TitleCredit> {
    items
        .into_iter()
        .filter_map(|item| {
            let kind = trimmed(item.kind);
            let person_id = trimmed(item.person_id);
            if kind.is_empty() || person_id.is_empty() {
                return None;
            }

            Some(TitleCredit {
                kind,
                person_id,
                person_name: trimmed(item.person_name),
                person_original_name: trimmed(item.person_original_name),
                person_image_url: trimmed(item.person_image_url),
                person_source: trimmed(item.person_source),
                person_external_id: trimmed(item.person_external_id),
                character_name: trimmed(item.character_name),
                language: trimmed(item.language),
                billing_order: item.billing_order,
                episode_count: item.episode_count,
            })
        })
        .collect()
}

fn canonical_tags_from_gateway(items: Vec<CanonicalTagItem>) -> Vec<CanonicalMediaTag> {
    items
        .into_iter()
        .filter_map(|item| {
            let key = trimmed(item.key);
            let category = trimmed(item.category);
            let name = trimmed(item.name);
            if key.is_empty() || category.is_empty() || name.is_empty() {
                return None;
            }

            Some(CanonicalMediaTag {
                affinity_signals: item.affinity_signals,
                key,
                category,
                name,
                confidence: item.confidence.filter(|value| value.is_finite()),
                sources: item.sources,
                source_tag_keys: item.source_tag_keys,
                is_adult: item.is_adult,
                is_spoiler: item.is_spoiler,
            })
        })
        .collect()
}

// --- Artwork helper ---

#[derive(Default, Deserialize)]
struct ArtworkItem {
    kind: String,
    url: String,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    thumbnail_url: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    width: Option<i32>,
    #[serde(default)]
    height: Option<i32>,
    /// SMG's rank among the title's artworks of the same kind, best first
    /// from 0 (SMG's pick). The list itself is not in rank order.
    rank: i32,
}

/// SMG's posters and backgrounds with SMG's rank of each. Other kinds
/// (banners, logos, clear art) are not title artwork Scryer presents.
fn artwork_listings(artworks: &[ArtworkItem]) -> Vec<scryer_application::TitleArtworkListing> {
    artworks
        .iter()
        .filter_map(|artwork| {
            let kind = match artwork.kind.as_str() {
                "poster" => scryer_application::TitleImageKind::Poster,
                "background" => scryer_application::TitleImageKind::Fanart,
                _ => return None,
            };
            let url = normalize_optional_artwork_url(Some(artwork.url.clone()))?;
            Some(scryer_application::TitleArtworkListing {
                kind,
                url,
                thumbnail_url: normalize_optional_artwork_url(artwork.thumbnail_url.clone()),
                source: artwork
                    .source
                    .as_deref()
                    .map(str::trim)
                    .filter(|source| !source.is_empty())
                    .unwrap_or("unknown")
                    .to_string(),
                language: artwork.language.clone(),
                width: artwork.width,
                height: artwork.height,
                rank: artwork.rank,
            })
        })
        .collect()
}

#[derive(Debug, Deserialize)]
struct TaggedAliasItem {
    name: String,
    language: String,
    #[serde(default)]
    country: Option<String>,
}

fn pick_artwork_url(artworks: &[ArtworkItem], kind: &str) -> Option<String> {
    artworks
        .iter()
        .filter(|a| a.kind == kind)
        .find_map(|a| normalize_optional_artwork_url(Some(a.url.clone())))
}

fn normalize_optional_artwork_url(url: Option<String>) -> Option<String> {
    url.and_then(|value| {
        let normalized = normalize_artwork_url(&value);
        (!normalized.trim().is_empty()).then_some(normalized)
    })
}

fn bounded_exponential_backoff(attempt: u32, base: Duration, max: Duration) -> Duration {
    let multiplier = 1u32 << attempt.min(4);
    let delay = base.saturating_mul(multiplier);
    if delay > max { max } else { delay }
}

fn enrollment_retry_delay(error: &smg_enrollment::EnrollmentError, attempt: u32) -> Duration {
    if let smg_enrollment::EnrollmentError::RateLimited(rate_limited) = error
        && let Some(retry_after) = rate_limited.retry_after
        && !retry_after.is_zero()
    {
        return retry_after;
    }

    bounded_exponential_backoff(attempt, Duration::from_secs(30), Duration::from_mins(5))
}

fn metadata_gateway_transient_delay(attempt: u32) -> Duration {
    bounded_exponential_backoff(
        attempt,
        METADATA_GATEWAY_TRANSIENT_BASE_DELAY,
        METADATA_GATEWAY_TRANSIENT_MAX_DELAY,
    )
}

fn map_metadata_gateway_outbound_error(request_label: &str, error: OutboundHttpError) -> AppError {
    match error {
        OutboundHttpError::DispatchRejected => AppError::canceled("outbound dispatch closed"),
        OutboundHttpError::RateLimited(rate_limited) => {
            let retry_after_seconds = rate_limited
                .retry_after
                .filter(|delay| !delay.is_zero())
                .map(|delay| delay.as_secs());
            let message = match retry_after_seconds {
                Some(seconds) if seconds > 0 => format!(
                    "{request_label} was rate limited by the metadata gateway; retry after {seconds}s"
                ),
                _ => format!("{request_label} was rate limited by the metadata gateway"),
            };
            AppError::rate_limited_temporary_unavailable(
                message,
                rate_limited.retry_after.filter(|delay| !delay.is_zero()),
                RateLimitCooldownAction::AlreadyRecorded,
            )
        }
        OutboundHttpError::Transport { source, .. } => AppError::Repository(format!(
            "{request_label} failed: {}",
            outbound_transport_error_message(&source)
        )),
    }
}

fn outbound_transport_error_message(error: &reqwest::Error) -> String {
    let mut message = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(error) = source {
        let _ = write!(message, ": {error}");
        source = error.source();
    }
    message
}

fn normalize_artwork_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let Ok(mut parsed) = reqwest::Url::parse(trimmed) else {
        return trimmed.to_string();
    };

    let normalized_path = parsed
        .path()
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    parsed.set_path(&format!("/{normalized_path}"));

    parsed.to_string()
}

// --- Series types ---

#[derive(Deserialize)]
struct ArtworkSeriesResult {
    series: ArtworkSeriesItem,
}

#[derive(Deserialize)]
struct ArtworkSeriesItem {
    tvdb_id: i64,
    poster_url: String,
    #[serde(default)]
    artworks: Vec<ArtworkItem>,
    #[serde(default)]
    episodes: Vec<ArtworkEpisodeItem>,
}

#[derive(Deserialize)]
struct ArtworkEpisodeItem {
    tvdb_id: i64,
    season_number: i32,
    episode_number: i32,
    #[serde(default)]
    image_url: Option<String>,
}

#[derive(Deserialize)]
struct SeriesItem {
    #[serde(default)]
    external_ids: Vec<MetadataExternalIdItem>,
    /// SMG's title id; only the `titles` operation selects it.
    #[serde(default)]
    id: Option<i64>,
    #[serde(default)]
    primary_source: String,
    /// Always set by the TVDB-keyed documents; null for a TMDB-primary series
    /// served by `titles`.
    #[serde(default)]
    tvdb_id: Option<i64>,
    #[serde(default)]
    tmdb_id: Option<i64>,
    name: String,
    sort_name: String,
    slug: String,
    status: String,
    year: Option<i32>,
    first_aired: String,
    overview: String,
    network: String,
    runtime_minutes: i32,
    poster_url: String,
    #[serde(default)]
    original_language: Option<String>,
    country: String,
    /// The gateway's own answer for the title. A tag's `is_adult` says only
    /// that the tag is adult.
    #[serde(default)]
    is_adult: bool,
    #[serde(default)]
    canonical_tags: Vec<CanonicalTagItem>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(default)]
    content_ratings: Vec<ContentRatingItem>,
    #[serde(default)]
    mdblist: Option<MdblistItem>,
    #[serde(default)]
    awards: Vec<AwardItem>,
    #[serde(default)]
    rating: Option<f64>,
    #[serde(default)]
    rating_sources: Vec<String>,
    #[serde(default)]
    external_ratings: Vec<ExternalRatingItem>,
    #[serde(default)]
    credits: Vec<CreditItem>,
    aliases: Vec<String>,
    #[serde(default)]
    tagged_aliases: Vec<TaggedAliasItem>,
    #[serde(default)]
    artworks: Vec<ArtworkItem>,
    seasons: Vec<SeriesSeasonItem>,
    episodes: Vec<SeriesEpisodeItem>,
    #[serde(default)]
    anime_mappings: Vec<AnimeMappingItem>,
    #[serde(default)]
    anime_movies: Vec<AnimeMovieItem>,
    /// Null for a series with no qualifying community numbering.
    #[serde(default)]
    anime_numbering_bridge: Option<AnimeNumberingBridgeItem>,
    /// TVDB's published episode orders (`official`, `alternate`, `dvd`, …).
    /// Only present when the caller asked for them.
    #[serde(default)]
    episode_orders: Vec<EpisodeOrderSetItem>,
}

#[derive(Deserialize)]
struct EpisodeOrderSetItem {
    #[serde(default)]
    season_type: String,
    #[serde(default)]
    entries: Vec<EpisodeOrderEntryItem>,
}

#[derive(Deserialize)]
struct EpisodeOrderEntryItem {
    /// Null on a TMDB-primary series' single official order.
    #[serde(default)]
    tvdb_id: Option<i64>,
    #[serde(default)]
    season_number: Option<i32>,
    #[serde(default)]
    episode_number: Option<i32>,
    #[serde(default)]
    absolute_number: Option<i32>,
    #[serde(default)]
    contiguous_absolute_number: Option<i32>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    tmdb_id: Option<i64>,
    #[serde(default)]
    aired: String,
    #[serde(default)]
    runtime_minutes: Option<i32>,
    #[serde(default)]
    overview: String,
    #[serde(default)]
    image_url: String,
}

/// The gateway's episode orders as the domain reads them. Orders with no
/// usable entries are dropped: the bridge builder has nothing to join through.
fn episode_orders_from_gateway(items: Vec<EpisodeOrderSetItem>) -> Vec<EpisodeOrderSet> {
    items
        .into_iter()
        .filter_map(|item| {
            let season_type = item.season_type.trim().to_ascii_lowercase();
            if season_type.is_empty() || item.entries.is_empty() {
                return None;
            }
            Some(EpisodeOrderSet {
                season_type,
                entries: item
                    .entries
                    .into_iter()
                    .map(|entry| EpisodeOrderEntry {
                        tvdb_id: entry.tvdb_id.unwrap_or_default(),
                        season_number: entry.season_number,
                        episode_number: entry.episode_number,
                        absolute_number: entry.absolute_number,
                        contiguous_absolute_number: entry.contiguous_absolute_number,
                        name: entry.name,
                        tmdb_id: entry.tmdb_id,
                        aired: entry.aired,
                        runtime_minutes: entry.runtime_minutes,
                        overview: entry.overview,
                        image_url: entry.image_url,
                    })
                    .collect(),
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct AnimeNumberingBridgeItem {
    #[serde(default)]
    generated_on: String,
    #[serde(default)]
    corroborating_order: Option<String>,
    #[serde(default)]
    seasons: Vec<AnimeCommunitySeasonItem>,
}

#[derive(Deserialize)]
struct AnimeCommunitySeasonItem {
    index: i32,
    #[serde(default)]
    anidb_id: Option<i64>,
    #[serde(default)]
    anilist_id: Option<i64>,
    #[serde(default)]
    mal_id: Option<i64>,
    #[serde(default)]
    titles: Vec<String>,
    #[serde(default)]
    ranges: Vec<AnimeCommunitySeasonRangeItem>,
    #[serde(default)]
    absolute_start: Option<i32>,
    #[serde(default)]
    contiguous_absolute_start: Option<i32>,
    #[serde(default)]
    episode_count: Option<i32>,
    #[serde(default)]
    season_number: Option<i32>,
    #[serde(default)]
    display_title: Option<String>,
}

#[derive(Deserialize)]
struct AnimeCommunitySeasonRangeItem {
    community_episode_start: i32,
    #[serde(default)]
    community_episode_end: Option<i32>,
    tvdb_season: i32,
    tvdb_episode_start: i32,
    #[serde(default)]
    tvdb_episode_end: Option<i32>,
}

/// The gateway payload as the domain reads it. A bridge with no seasons carries
/// nothing to translate through, so it collapses to `None` rather than an empty
/// shell every consumer would have to re-check.
fn anime_numbering_bridge_from_gateway(
    item: Option<AnimeNumberingBridgeItem>,
) -> Option<AnimeNumberingBridge> {
    let item = item?;
    let bridge = AnimeNumberingBridge {
        generated_on: item.generated_on,
        corroborating_order: item
            .corroborating_order
            .filter(|value| !value.trim().is_empty()),
        source: scryer_domain::NumberingBridgeSource::AnimeCommunity,
        seasons: item
            .seasons
            .into_iter()
            .map(|season| AnimeCommunitySeason {
                index: season.index,
                anidb_id: season.anidb_id,
                anilist_id: season.anilist_id,
                mal_id: season.mal_id,
                titles: season.titles,
                ranges: season
                    .ranges
                    .into_iter()
                    .map(|range| AnimeCommunitySeasonRange {
                        community_episode_start: range.community_episode_start,
                        community_episode_end: range.community_episode_end,
                        tvdb_season: range.tvdb_season,
                        tvdb_episode_start: range.tvdb_episode_start,
                        tvdb_episode_end: range.tvdb_episode_end,
                    })
                    .collect(),
                absolute_start: season.absolute_start,
                contiguous_absolute_start: season.contiguous_absolute_start,
                episode_count: season.episode_count,
                season_number: season.season_number,
                display_title: season
                    .display_title
                    .map(trimmed)
                    .filter(|title| !title.is_empty()),
            })
            .collect(),
    };
    (!bridge.is_empty()).then_some(bridge)
}

#[derive(Deserialize)]
struct SeriesSeasonItem {
    #[serde(default)]
    tvdb_id: Option<i64>,
    #[serde(default)]
    tmdb_id: Option<i64>,
    number: i32,
    label: String,
    episode_type: String,
    #[serde(default)]
    poster_url: Option<String>,
}

#[derive(Deserialize)]
struct SeriesEpisodeItem {
    #[serde(default)]
    tvdb_id: Option<i64>,
    #[serde(default)]
    tmdb_id: Option<i64>,
    episode_number: i32,
    season_number: i32,
    name: String,
    aired: String,
    runtime_minutes: i32,
    is_filler: bool,
    is_recap: bool,
    overview: String,
    absolute_number: String,
    #[serde(default)]
    contiguous_absolute_number: Option<i32>,
    #[serde(default)]
    image_url: String,
}

#[derive(Deserialize)]
struct AnimeMappingItem {
    mal_id: Option<i64>,
    mal_dub_id: Option<i64>,
    anilist_id: Option<i64>,
    anidb_id: Option<i64>,
    kitsu_id: Option<i64>,
    simkl_id: Option<i64>,
    thetvdb_id: Option<i64>,
    themoviedb_id: Option<i64>,
    imdb_id: Option<i64>,
    trakt_id: Option<i64>,
    alt_tvdb_id: Option<i64>,
    thetvdb_season: Option<i32>,
    thetvdb_part: Option<i32>,
    score: Option<f64>,
    anime_media_type: Option<String>,
    global_media_type: Option<String>,
    status: Option<String>,
    #[serde(default)]
    mapping_type: Option<String>,
    #[serde(default)]
    episode_mappings: Vec<AnimeEpisodeMappingItem>,
}

#[derive(Deserialize)]
struct AnimeEpisodeMappingItem {
    tvdb_season: i32,
    episode_start: i32,
    episode_end: i32,
}

#[derive(Deserialize)]
struct AnimeMovieItem {
    movie_tvdb_id: Option<i64>,
    movie_tmdb_id: Option<i64>,
    movie_imdb_id: Option<String>,
    movie_mal_id: Option<i64>,
    #[serde(default)]
    movie_anidb_id: Option<i64>,
    name: String,
    slug: String,
    year: Option<i32>,
    content_status: String,
    overview: String,
    poster_url: String,
    language: String,
    runtime_minutes: i32,
    sort_title: String,
    imdb_id: String,
    studio: String,
    digital_release_date: Option<String>,
    association_confidence: String,
    continuity_status: String,
    movie_form: String,
    placement: String,
    confidence: String,
    signal_summary: String,
}

#[async_trait]
impl MetadataGateway for MetadataGatewayClient {
    async fn search_tvdb(
        &self,
        query: &str,
        type_hint: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        let data: SearchTvdbResponse = self
            .execute_graphql_apq(
                OP_SEARCH_TVDB,
                graphql_docs::SEARCH_TVDB_QUERY,
                &self.search_hash,
                &SearchTvdbVariables {
                    query,
                    type_hint,
                    limit: 10,
                    year,
                },
            )
            .await?;

        Ok(data
            .search_tvdb
            .results
            .into_iter()
            .map(|item| MetadataSearchItem {
                is_adult: false,
                tvdb_id: item.tvdb_id.to_string(),
                smg_id: item.title_id,
                primary_source: None,
                external_ids: external_ids_from_gateway(item.external_ids),
                name: item.name,
                year: normalize_gateway_year(item.year),
                auto_match_safe: item.auto_match_safe,
                auto_match_signals: item.auto_match_signals,
            })
            .collect())
    }

    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        let deduped_queries = build_search_tvdb_batch_query(queries);

        if deduped_queries.is_empty() {
            return Ok(HashMap::new());
        }

        let mut results = HashMap::new();

        for chunk in deduped_queries.chunks(METADATA_GATEWAY_MAX_SEARCH_BATCH) {
            let request_started_at = Instant::now();
            debug!(
                query_count = chunk.len(),
                "metadata gateway batched search request"
            );
            let request_inputs = chunk
                .iter()
                .map(SearchTvdbBatchRequestInput::from_query)
                .collect::<Vec<_>>();
            let data: SearchTvdbBatchResponse = self
                .execute_graphql(&GraphqlRequest {
                    operation_name: Some(OP_SEARCH_TVDB_BATCH),
                    query: graphql_docs::SEARCH_TVDB_BATCH_QUERY,
                    variables: &SearchTvdbBatchVariables {
                        requests: &request_inputs,
                        language,
                    },
                    extensions: None,
                })
                .await?;
            let elapsed_ms = request_started_at.elapsed().as_millis() as u64;
            debug!(
                query_count = chunk.len(),
                elapsed_ms, "metadata gateway batched search complete"
            );
            if data.search_tvdb_batch.len() != chunk.len() {
                return Err(AppError::Repository(format!(
                    "metadata gateway batch response length mismatch: requested {}, got {}",
                    chunk.len(),
                    data.search_tvdb_batch.len()
                )));
            }

            let exact_id_count = chunk
                .iter()
                .filter(|query| query.query.trim().is_empty() && query.has_external_id())
                .count();
            let mut hit_count = 0usize;
            let mut safe_hit_count = 0usize;
            for (query_spec, item) in chunk.iter().cloned().zip(data.search_tvdb_batch) {
                validate_search_tvdb_batch_echo(&query_spec, &item)?;
                let items = item
                    .results
                    .into_iter()
                    .map(|entry| MetadataSearchItem {
                        is_adult: false,
                        tvdb_id: entry.tvdb_id.to_string(),
                        smg_id: entry.title_id,
                        primary_source: None,
                        external_ids: external_ids_from_gateway(entry.external_ids),
                        name: entry.name,
                        year: normalize_gateway_year(entry.year),
                        auto_match_safe: entry.auto_match_safe,
                        auto_match_signals: entry.auto_match_signals,
                    })
                    .collect::<Vec<_>>();
                if !items.is_empty() {
                    hit_count = hit_count.saturating_add(1);
                }
                if items.iter().any(|item| item.auto_match_safe) {
                    safe_hit_count = safe_hit_count.saturating_add(1);
                }
                results.insert(query_spec, items);
            }

            tracing::debug!(
                target: "import_scan_hint_debug",
                request_count = chunk.len(),
                exact_id_count,
                fuzzy_count = chunk.len().saturating_sub(exact_id_count),
                hit_count,
                safe_hit_count,
                elapsed_ms,
                "smg batch search result",
            );

            for query in chunk {
                results.entry(query.clone()).or_default();
            }
        }

        Ok(results)
    }

    async fn search_tvdb_rich(
        &self,
        query: &str,
        type_hint: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        let data: SearchTvdbRichResponse = self
            .execute_graphql_apq(
                OP_SEARCH_TVDB_RICH,
                graphql_docs::SEARCH_TVDB_RICH_QUERY,
                &self.search_rich_hash,
                &SearchTvdbRichVariables {
                    query,
                    type_hint,
                    limit,
                    language,
                    year,
                },
            )
            .await?;

        Ok(data
            .search_tvdb
            .results
            .into_iter()
            .map(|item| RichMetadataSearchItem {
                is_adult: false,
                tvdb_id: item.tvdb_id.to_string(),
                smg_id: item.title_id,
                primary_source: None,
                external_ids: external_ids_from_gateway(item.external_ids),
                name: item.name,
                imdb_id: item.imdb_id,
                slug: item.slug,
                type_hint: item.type_hint,
                year: normalize_gateway_year(item.year),
                status: item.status,
                overview: item.overview,
                popularity: item.popularity,
                poster_url: normalize_optional_artwork_url(item.poster_url),
                language: item.language,
                runtime_minutes: item.runtime_minutes,
                sort_title: item.sort_title,
            })
            .collect())
    }

    async fn search_tvdb_multi(
        &self,
        query: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        let data: SearchTvdbMultiResponse = self
            .execute_graphql_apq(
                OP_SEARCH_TVDB_MULTI,
                graphql_docs::SEARCH_TVDB_MULTI_QUERY,
                &self.search_multi_hash,
                &SearchTvdbMultiVariables {
                    query,
                    limit,
                    language,
                },
            )
            .await?;

        let convert = |items: Vec<SearchTvdbRichItem>| -> Vec<RichMetadataSearchItem> {
            items
                .into_iter()
                .map(|item| RichMetadataSearchItem {
                    is_adult: false,
                    tvdb_id: item.tvdb_id.to_string(),
                    smg_id: item.title_id,
                    primary_source: None,
                    external_ids: external_ids_from_gateway(item.external_ids),
                    name: item.name,
                    imdb_id: item.imdb_id,
                    slug: item.slug,
                    type_hint: item.type_hint,
                    year: normalize_gateway_year(item.year),
                    status: item.status,
                    overview: item.overview,
                    popularity: item.popularity,
                    poster_url: normalize_optional_artwork_url(item.poster_url),
                    language: item.language,
                    runtime_minutes: item.runtime_minutes,
                    sort_title: item.sort_title,
                })
                .collect()
        };

        Ok(MultiMetadataSearchResult {
            movies: convert(data.search_tvdb_multi.movies),
            series: convert(data.search_tvdb_multi.series),
            anime: convert(data.search_tvdb_multi.anime),
        })
    }

    async fn get_movie(&self, tvdb_id: i64, language: &str) -> AppResult<MovieMetadata> {
        let data: MovieResponse = self
            .execute_graphql_apq(
                OP_GET_MOVIE,
                graphql_docs::GET_MOVIE_QUERY,
                &self.movie_hash,
                &GetMovieVariables { tvdb_id, language },
            )
            .await?;
        Ok(movie_metadata_from_item(data.movie.movie))
    }

    async fn get_metadata_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        language: &str,
    ) -> AppResult<BulkMetadataResult> {
        if movie_tvdb_ids.is_empty() && series_tvdb_ids.is_empty() {
            return Ok(BulkMetadataResult::default());
        }

        let unique_movies: Vec<i64> = movie_tvdb_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let unique_series: Vec<i64> = series_tvdb_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        let request_started_at = Instant::now();

        debug!(
            movies = unique_movies.len(),
            series = unique_series.len(),
            "bulk metadata request"
        );

        let result = self
            .get_metadata_bulk_via_metadata_bulk(&unique_movies, &unique_series, language)
            .await?;
        debug!(
            movies_resolved = result.movies.len(),
            series_resolved = result.series.len(),
            elapsed_ms = request_started_at.elapsed().as_millis() as u64,
            "bulk metadata complete"
        );
        Ok(result)
    }

    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        self.get_movie_titles_for_release_market(refs, language, "US")
            .await
    }

    async fn get_movie_titles_for_release_market(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
        release_market: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        if refs.is_empty() {
            return Ok(MovieTitleBulkResult::default());
        }
        let inputs = refs
            .iter()
            .map(title_ref_input_from_ref)
            .collect::<Vec<_>>();
        let fetched = self
            .fetch_titles_by_ref(
                &inputs,
                TitleFetchKind::Movie,
                language,
                release_market,
                |titles| {
                    titles
                        .movies
                        .into_iter()
                        .filter_map(|movie| {
                            let metadata = movie_metadata_from_item_for_release_market(
                                movie,
                                Some(release_market),
                            );
                            metadata.smg_id.map(|smg_id| (smg_id, metadata))
                        })
                        .collect()
                },
            )
            .await?;
        Ok(MovieTitleBulkResult {
            by_ref_index: fetched.by_ref_index,
            redirects: fetched.redirects,
            missing_ref_indexes: fetched.missing_ref_indexes,
        })
    }

    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        language: &str,
        include_episodes: bool,
        include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        if refs.is_empty() {
            return Ok(SeriesTitleBulkResult::default());
        }
        let inputs = refs
            .iter()
            .map(series_title_ref_input_from_ref)
            .collect::<Vec<_>>();
        let fetched = self
            .fetch_titles_by_ref(
                &inputs,
                TitleFetchKind::Series {
                    include_episodes,
                    include_episode_orders,
                },
                language,
                "US",
                |titles| {
                    titles
                        .series
                        .into_iter()
                        .filter_map(|series| {
                            let metadata = series_metadata_from_item(series);
                            metadata.smg_id.map(|smg_id| (smg_id, metadata))
                        })
                        .collect()
                },
            )
            .await?;
        Ok(SeriesTitleBulkResult {
            by_ref_index: fetched.by_ref_index,
            redirects: fetched.redirects,
            missing_ref_indexes: fetched.missing_ref_indexes,
            unresolved_reasons: fetched.unresolved_reasons,
        })
    }

    async fn resolve_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        if refs.is_empty() {
            return Ok(Vec::new());
        }
        self.resolve_movie_title_refs(refs, create_missing).await
    }

    async fn resolve_titles(
        &self,
        refs: &[TitleExternalRef],
        kind: &str,
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        if refs.is_empty() {
            return Ok(Vec::new());
        }
        self.resolve_alias_title_refs(refs, kind, create_missing)
            .await
    }

    async fn reference_bundle(
        &self,
        known_blake3: Option<&str>,
    ) -> AppResult<scryer_application::reference_bundle::ReferenceBundleFetch> {
        self.fetch_reference_bundle(known_blake3).await
    }

    async fn canonical_tag_vocabulary(
        &self,
        known_version: Option<&str>,
    ) -> AppResult<scryer_application::lists::vocabulary::VocabularyReply> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Response {
            canonical_tag_vocabulary: scryer_application::lists::vocabulary::VocabularyReply,
        }
        // The vocabulary is a few thousand short entries.
        let response: Response = self
            .execute_graphql_with_response_limit(
                &GraphqlRequest {
                    operation_name: None,
                    query: "query CanonicalTagVocabulary($knownVersion: String) { canonicalTagVocabulary(knownVersion: $knownVersion) { version unchanged entries { key category name aliases } } }",
                    variables: &CanonicalTagVocabularyVariables { known_version },
                    extensions: None,
                },
                2 * 1024 * 1024,
            )
            .await?;
        Ok(response.canonical_tag_vocabulary)
    }

    async fn list_movie_targets(
        &self,
        ids: &[i64],
    ) -> AppResult<Vec<scryer_application::lists::gateway::ListMovieTarget>> {
        self.fetch_list_movie_targets(ids).await
    }

    async fn list_chart_catalog(
        &self,
        language: &str,
    ) -> AppResult<Vec<scryer_application::lists::gateway::ListChartCatalogEntry>> {
        self.fetch_list_chart_catalog(language).await
    }

    async fn list_chart_items(
        &self,
        provider: &str,
        chart_key: &str,
        scope: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<Vec<scryer_application::lists::gateway::ListChartItem>> {
        self.fetch_list_chart_items(provider, chart_key, scope, limit, language)
            .await
    }

    async fn search_titles_multi(
        &self,
        query: &str,
        limit: i32,
        language: &str,
        adult_titles: AdultTitles,
    ) -> AppResult<MultiMetadataSearchResult> {
        let limit = limit.clamp(1, METADATA_GATEWAY_MAX_TITLE_SEARCH_LIMIT);
        let data: SearchTitlesMultiResponse = self
            .execute_graphql_apq(
                OP_SEARCH_TITLES_MULTI,
                graphql_docs::SEARCH_TITLES_MULTI_QUERY,
                &self.search_titles_multi_hash,
                &SearchTitlesMultiVariables {
                    query,
                    limit,
                    language,
                    include_adult: adult_titles.included(),
                },
            )
            .await?;
        let convert = |items: Vec<TitleSearchItem>| {
            items
                .into_iter()
                .map(rich_metadata_from_title_search_item)
                .collect()
        };
        Ok(MultiMetadataSearchResult {
            movies: convert(data.search_titles_multi.movies),
            series: convert(data.search_titles_multi.series),
            anime: convert(data.search_titles_multi.anime),
        })
    }

    async fn search_titles(
        &self,
        query: &str,
        kind: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
        adult_titles: AdultTitles,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        // Scryer's public metadata search documents and clamps `limit` to
        // 1..=100 and passes it straight through, so a caller asking for more
        // than the gateway accepts must be served at the gateway's cap. A
        // validation error here would fail the whole search -- and in
        // multi-search discard the series and anime results as well.
        let limit = limit.clamp(1, METADATA_GATEWAY_MAX_TITLE_SEARCH_LIMIT);
        if kind.trim().is_empty() {
            return Err(AppError::Validation(
                "metadata gateway title search kind is required".into(),
            ));
        }

        let data: SearchTitlesResponse = self
            .execute_graphql_apq(
                OP_SEARCH_TITLES,
                graphql_docs::SEARCH_TITLES_QUERY,
                &self.search_titles_hash,
                &SearchTitlesVariables {
                    query,
                    kind,
                    limit,
                    language,
                    year,
                    include_adult: adult_titles.included(),
                },
            )
            .await?;
        Ok(data
            .search_titles
            .results
            .into_iter()
            .map(rich_metadata_from_title_search_item)
            .collect())
    }

    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        kind: &str,
        language: &str,
        create_missing: bool,
        adult_titles: AdultTitles,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        if kind.trim().is_empty() {
            return Err(AppError::Validation(
                "metadata gateway title search kind is required".into(),
            ));
        }
        let deduped_queries = build_search_tvdb_batch_query(queries);
        if deduped_queries.is_empty() {
            return Ok(HashMap::new());
        }

        let scope = TitleBatchScope {
            kind,
            language,
            create_missing,
            adult_titles,
        };
        let mut results = HashMap::with_capacity(deduped_queries.len());
        for chunk in deduped_queries.chunks(METADATA_GATEWAY_MAX_SEARCH_BATCH) {
            self.search_title_batch_chunk(chunk, scope, &mut results)
                .await?;
        }
        Ok(results)
    }

    async fn discover_public_feed(
        &self,
        input: &DiscoveryPublicFeedInput,
    ) -> AppResult<DiscoveryDashboardResult> {
        let data: DiscoverPublicFeedResponse = self
            .execute_authenticated_graphql_apq_post(
                OP_DISCOVER_PUBLIC_FEED,
                graphql_docs::DISCOVER_PUBLIC_FEED_QUERY,
                &self.discover_public_feed_hash,
                &InputVariables { input },
            )
            .await?;
        let mut result = data.discover_public_feed;
        for section in &mut result.sections {
            for item in &mut section.items {
                item.apply_rating_provenance();
            }
        }
        Ok(result)
    }

    async fn title_recommendations(
        &self,
        input: &TitleRecommendationsInput,
    ) -> AppResult<DiscoveryRelatedResult> {
        let data: TitleRecommendationsResponse = self
            .execute_graphql_apq_post(
                OP_TITLE_RECOMMENDATIONS,
                graphql_docs::TITLE_RECOMMENDATIONS_QUERY,
                &self.title_recommendations_hash,
                &TitleRecommendationsVariables {
                    subject: &input.subject,
                    shared: TitleRecommendationsSharedVariables::of(input),
                },
            )
            .await?;
        Ok(with_rating_provenance(data.title_recommendations))
    }

    async fn title_recommendations_batch(
        &self,
        inputs: &[TitleRecommendationsInput],
    ) -> AppResult<Vec<DiscoveryRelatedResult>> {
        let Some(first) = inputs.first() else {
            return Ok(Vec::new());
        };
        let shared = TitleRecommendationsSharedVariables::of(first);
        if inputs
            .iter()
            .any(|input| TitleRecommendationsSharedVariables::of(input) != shared)
        {
            return Err(AppError::Validation(
                "metadata gateway title recommendations batch mixes different requests".into(),
            ));
        }

        let mut answers = Vec::with_capacity(inputs.len());
        for chunk in inputs.chunks(TITLE_RECOMMENDATIONS_BATCH_SIZE) {
            let query = build_title_recommendations_batch_query(chunk.len())?;
            // A plain request: the document varies with the batch size, so a
            // persisted hash per size would gain little.
            let mut data: HashMap<String, DiscoveryRelatedResult> = self
                .execute_graphql(&GraphqlRequest {
                    operation_name: Some(OP_TITLE_RECOMMENDATIONS_BATCH),
                    query: &query,
                    variables: &TitleRecommendationsBatchVariables {
                        subjects: chunk
                            .iter()
                            .enumerate()
                            .map(|(index, input)| (format!("subject{index}"), &input.subject))
                            .collect(),
                        shared: TitleRecommendationsSharedVariables::of(first),
                    },
                    extensions: None,
                })
                .await?;
            let answered = data.len();
            for index in 0..chunk.len() {
                let answer = data
                    .remove(&title_recommendations_batch_alias(index))
                    .ok_or_else(|| {
                        AppError::Repository(format!(
                            "metadata gateway title recommendations batch response length mismatch: requested {}, got {answered}",
                            chunk.len()
                        ))
                    })?;
                answers.push(with_rating_provenance(answer));
            }
        }
        Ok(answers)
    }

    async fn title_panel(
        &self,
        request: &scryer_application::TitlePanelRequest<'_>,
    ) -> AppResult<Option<scryer_application::TitlePanel>> {
        let data: TitlePanelResponse = self
            .execute_graphql_apq(
                OP_TITLE_PANEL,
                graphql_docs::TITLE_PANEL_QUERY,
                &self.title_panel_hash,
                &TitlePanelVariables {
                    ids: [request.smg_title_id],
                    language: request.language,
                    watch_region: request.watch_region,
                    include_card: request.include_card,
                },
            )
            .await?;
        Ok(title_panel_from_gateway(data.titles, request))
    }

    async fn title_trailers(
        &self,
        smg_title_id: i64,
        language: &str,
    ) -> AppResult<Vec<TitleTrailer>> {
        let data: TitleTrailersResponse = self
            .execute_graphql_apq(
                OP_TITLE_TRAILERS,
                graphql_docs::TITLE_TRAILERS_QUERY,
                &self.title_trailers_hash,
                &TitleTrailersVariables {
                    ids: [smg_title_id],
                    language,
                },
            )
            .await?;
        Ok(title_trailers_from_gateway(data.titles, smg_title_id))
    }

    async fn title_watch_providers(
        &self,
        smg_title_id: i64,
        language: &str,
        region: &str,
    ) -> AppResult<Vec<TitleWatchProvider>> {
        let data: TitleWatchProvidersResponse = self
            .execute_graphql_apq(
                OP_TITLE_WATCH_PROVIDERS,
                graphql_docs::TITLE_WATCH_PROVIDERS_QUERY,
                &self.title_watch_providers_hash,
                &TitleWatchProvidersVariables {
                    ids: [smg_title_id],
                    language,
                    watch_region: region,
                },
            )
            .await?;
        Ok(title_watch_providers_from_gateway(
            data.titles,
            smg_title_id,
        ))
    }

    async fn library_graph(
        &self,
        input: &LibraryGraphGatewayInput,
    ) -> AppResult<LibraryGraphGatewayResult> {
        let data: LibraryGraphResponse = self
            .execute_graphql_apq_post(
                OP_LIBRARY_GRAPH,
                graphql_docs::LIBRARY_GRAPH_QUERY,
                &self.library_graph_hash,
                &InputVariables { input },
            )
            .await?;
        Ok(data.library_graph)
    }

    async fn submit_discovery_context_snapshot(
        &self,
        input: &DiscoveryContextSnapshotSubmitInput,
    ) -> AppResult<DiscoveryContextSnapshotSubmitResult> {
        let data: SubmitDiscoveryContextSnapshotResponse = self
            .execute_graphql_apq_post(
                OP_SUBMIT_DISCOVERY_CONTEXT_SNAPSHOT,
                graphql_docs::SUBMIT_DISCOVERY_CONTEXT_SNAPSHOT_QUERY,
                &self.submit_discovery_context_snapshot_hash,
                &InputVariables { input },
            )
            .await?;
        Ok(data.submit_discovery_context_snapshot)
    }

    async fn discovery_context_snapshot_status(
        &self,
        request_id: &str,
    ) -> AppResult<DiscoveryContextSnapshotStatusResult> {
        let data: DiscoveryContextSnapshotStatusResponse = self
            .execute_graphql_apq_post(
                OP_DISCOVERY_CONTEXT_SNAPSHOT_STATUS,
                graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_STATUS_QUERY,
                &self.discovery_context_snapshot_status_hash,
                &SnapshotRequestVariables {
                    request_id,
                    page: None,
                },
            )
            .await?;
        Ok(data.discovery_context_snapshot_status)
    }

    async fn discovery_context_snapshot_page(
        &self,
        request_id: &str,
        page: i32,
    ) -> AppResult<DiscoveryContextSnapshotPageResult> {
        let data: DiscoveryContextSnapshotPageResponse = self
            .execute_graphql_apq_post(
                OP_DISCOVERY_CONTEXT_SNAPSHOT_PAGE,
                graphql_docs::DISCOVERY_CONTEXT_SNAPSHOT_PAGE_QUERY,
                &self.discovery_context_snapshot_page_hash,
                &SnapshotRequestVariables {
                    request_id,
                    page: Some(page),
                },
            )
            .await?;
        let mut result = data.discovery_context_snapshot_page;
        for item in &mut result.items {
            item.apply_rating_provenance();
        }
        Ok(result)
    }

    async fn discovery_context_changes(
        &self,
        input: &DiscoveryContextChangesInput,
    ) -> AppResult<DiscoveryContextChangesResult> {
        let data: DiscoveryContextChangesResponse = self
            .execute_graphql_apq_post(
                OP_DISCOVERY_CONTEXT_CHANGES,
                graphql_docs::DISCOVERY_CONTEXT_CHANGES_QUERY,
                &self.discovery_context_changes_hash,
                &InputVariables { input },
            )
            .await?;
        let mut result = data.discovery_context_changes;
        for item in &mut result.items {
            item.apply_rating_provenance();
        }
        Ok(result)
    }

    async fn acknowledge_discovery_context_snapshot(
        &self,
        request_id: &str,
    ) -> AppResult<DiscoveryContextSnapshotAckResult> {
        let data: AcknowledgeDiscoveryContextSnapshotResponse = self
            .execute_graphql_apq_post(
                OP_ACKNOWLEDGE_DISCOVERY_CONTEXT_SNAPSHOT,
                graphql_docs::ACKNOWLEDGE_DISCOVERY_CONTEXT_SNAPSHOT_QUERY,
                &self.acknowledge_discovery_context_snapshot_hash,
                &SnapshotRequestVariables {
                    request_id,
                    page: None,
                },
            )
            .await?;
        Ok(data.acknowledge_discovery_context_snapshot)
    }

    async fn get_artwork_urls_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        language: &str,
    ) -> AppResult<BulkArtworkUrlResult> {
        if movie_tvdb_ids.is_empty() && series_tvdb_ids.is_empty() {
            return Ok(BulkArtworkUrlResult::default());
        }

        let unique_movies: Vec<i64> = movie_tvdb_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let unique_series: Vec<i64> = series_tvdb_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        let request_started_at = Instant::now();
        debug!(
            movies = unique_movies.len(),
            series = unique_series.len(),
            "bulk artwork url request"
        );

        let mut movies = HashMap::new();
        let mut series = HashMap::new();
        let bulk_requests = build_bulk_metadata_alias_requests(&unique_movies, &unique_series);
        for chunk in bulk_requests.chunks(METADATA_GATEWAY_MAX_BULK_METADATA_ALIAS_BATCH) {
            let mut chunk_movie_ids = Vec::new();
            let mut chunk_series_ids = Vec::new();
            for request in chunk {
                match request {
                    BulkMetadataAliasRequest::Movie(tvdb_id) => chunk_movie_ids.push(*tvdb_id),
                    BulkMetadataAliasRequest::Series(tvdb_id) => chunk_series_ids.push(*tvdb_id),
                }
            }

            let query =
                build_bulk_artwork_url_query(&chunk_movie_ids, &chunk_series_ids, language)?;
            let data = self.post_batched_graphql_partial(&query).await?;
            merge_bulk_artwork_url_partial(data, &mut movies, &mut series);
        }

        debug!(
            movies_resolved = movies.len(),
            series_resolved = series.len(),
            elapsed_ms = request_started_at.elapsed().as_millis() as u64,
            "bulk artwork url request complete"
        );

        Ok(BulkArtworkUrlResult { movies, series })
    }
}
