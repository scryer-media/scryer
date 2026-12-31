use std::sync::Arc;
use std::time::Duration;

use crate::arr_custom_format::{ArrCustomFormat, ArrSourceApplication};
use crate::lifecycle_rules::maintainerr::{
    MaintainerrArrProfiles, MaintainerrCatalogue, MaintainerrRuleGroups,
};
use crate::{AppError, AppResult};
use scryer_outbound_http::{
    HostRpsProfile, OutboundHttpClient, OutboundHttpError, RateLimitRegistry, RequestPolicy,
    external_arr_reqwest_client, validate_operator_http_url,
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

mod files;
mod provider_settings;
mod wire;
pub use files::ArrSourceFile;
pub use provider_settings::{ArrSettingValue, ProviderSettings};

crate::reason_codes! {
    /// Every reason a failure or refusal reading an external source, such as Sonarr,
    /// Radarr, Prowlarr or Maintainerr, can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum ExternalImportReason {
        /// The import session no longer exists. Connect again.
        SessionGone => "EXTERNAL_IMPORT_SESSION_GONE",
        /// Could not determine the version of the external application.
        CouldNotDetermineVersion => "EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION",
        /// This version of the external application is not supported; a newer major version is required.
        VersionExpectedMajorNewerUnsupported => "EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED",
        /// The external application did not report an API version.
        DidNotReportApiVersion => "EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION",
        /// The external application's API version is not supported.
        ApiVersionExpectedOneUnsupported => "EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED",
        /// The source URL must not include a query string or fragment.
        SourceUrlQueryOrFragment => "EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT",
        /// The source URL has an invalid host.
        InvalidHost => "EXTERNAL_IMPORT_INVALID_HOST",
        /// The source URL belongs to a different application.
        SourceApplicationMismatch => "EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH",
        /// The source URL is invalid.
        SourceUrlInvalid => "EXTERNAL_IMPORT_SOURCE_URL_INVALID",
        /// The source could not be reached: refused, timed out, or the name did not resolve.
        SourceUnreachable => "EXTERNAL_IMPORT_SOURCE_UNREACHABLE",
        /// The source rejected the supplied API key.
        SourceUnauthorized => "EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED",
        /// The source kept answering that requests were rate limited.
        SourceRateLimited => "EXTERNAL_IMPORT_SOURCE_RATE_LIMITED",
        /// The source has no such endpoint, usually because its version predates it.
        SourceEndpointMissing => "EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING",
        /// The source answered with an error status, a body that is not JSON, or JSON of the wrong shape.
        SourceUnexpectedResponse => "EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE",
        /// The source's response exceeded the size Scryer reads from it.
        SourceResponseTooLarge => "EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE",
    }
}

pub const EXTERNAL_IMPORT_HOST_RPS_LANE: &str = "external_import";
pub const EXTERNAL_IMPORT_HOST_RPS_PROFILE: HostRpsProfile = HostRpsProfile::limited(200.0, 200);

/// Root folder discovered from a Sonarr/Radarr instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrRootFolder {
    pub id: i64,
    pub path: String,
}

/// Download client discovered from a Sonarr/Radarr instance.
#[derive(Debug, Clone)]
pub struct ArrDownloadClient {
    pub id: i64,
    pub name: String,
    pub implementation: String,
    pub fields: ProviderSettings,
}

/// Indexer discovered from a Sonarr/Radarr instance.
#[derive(Debug, Clone)]
pub struct ArrIndexer {
    pub id: i64,
    pub name: String,
    pub implementation: String,
    pub fields: ProviderSettings,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArrNamingConfig {
    pub rename_enabled: Option<bool>,
    pub replace_illegal_characters: Option<bool>,
    pub colon_replacement_format: Option<String>,
    pub standard_format: Option<String>,
    pub folder_format: Option<String>,
    pub season_folder_format: Option<String>,
    pub specials_folder_format: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArrMediaManagementConfig {
    pub set_permissions_linux: Option<bool>,
    pub chmod_folder: Option<String>,
    pub chown_group: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArrMetadataProvider {
    pub id: i64,
    pub name: String,
    pub implementation: String,
    pub enable: bool,
    pub fields: ProviderSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrQualityProfile {
    pub id: i64,
    pub name: String,
    pub language: Option<String>,
}

/// One custom-format score inside a quality profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrProfileFormatScore {
    pub format: i64,
    pub name: String,
    pub score: i64,
}

/// A quality profile's identity and its custom-format scores.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrQualityProfileFormatScores {
    pub id: i64,
    pub name: String,
    pub format_items: Vec<ArrProfileFormatScore>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedProwlarrIndexer {
    pub base_url: String,
    pub api_key: Option<String>,
    pub child_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrMovie {
    pub id: i64,
    #[serde(default)]
    pub title: Option<String>,
    pub root_folder_path: String,
    pub path: Option<String>,
    pub file_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_evidence: Option<ArrSourceFile>,
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub monitored: bool,
    #[serde(default)]
    pub quality_profile_id: Option<i64>,
    #[serde(default)]
    pub minimum_availability: Option<String>,
    #[serde(default)]
    pub original_language: Option<String>,
    #[serde(default)]
    pub tags: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrSeriesSeason {
    pub season_number: i32,
    pub monitored: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArrSeriesStatistics {
    pub total_episode_count: Option<i32>,
    pub monitored_episode_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrSeries {
    pub id: i64,
    #[serde(default)]
    pub title: Option<String>,
    pub root_folder_path: String,
    pub path: Option<String>,
    pub tvdb_id: Option<String>,
    pub monitored: bool,
    #[serde(default)]
    pub quality_profile_id: Option<i64>,
    #[serde(default)]
    pub series_type: Option<String>,
    #[serde(default)]
    pub season_folder: Option<bool>,
    #[serde(default)]
    pub monitor_new_items: Option<String>,
    #[serde(default)]
    pub original_language: Option<String>,
    #[serde(default)]
    pub tags: Vec<i64>,
    pub seasons: Vec<ArrSeriesSeason>,
    pub statistics: ArrSeriesStatistics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrEpisode {
    pub id: i64,
    pub series_id: i64,
    pub tvdb_id: Option<String>,
    pub season_number: i32,
    pub episode_number: i32,
    pub file_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_evidence: Option<ArrSourceFile>,
    pub monitored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExternalArrApiBucket {
    SonarrV4,
    RadarrV6,
}

impl ExternalArrApiBucket {
    const fn application(self) -> ArrSourceApplication {
        match self {
            Self::SonarrV4 => ArrSourceApplication::Sonarr,
            Self::RadarrV6 => ArrSourceApplication::Radarr,
        }
    }

    const fn expected_app_name(self) -> &'static str {
        self.application().product_name()
    }

    const fn minimum_supported_major(self) -> u64 {
        match self {
            Self::SonarrV4 => 4,
            Self::RadarrV6 => 6,
        }
    }

    const fn supported_api_prefixes(self) -> &'static [&'static str] {
        match self {
            Self::SonarrV4 => &["v3", "v4", "v5"],
            Self::RadarrV6 => &["v3"],
        }
    }

    const fn request_namespace(self) -> &'static str {
        match self {
            Self::SonarrV4 => "sonarr_v4",
            Self::RadarrV6 => "radarr_v6",
        }
    }

    fn naming_config_path(self, api_prefix: &str) -> &'static str {
        match self {
            Self::SonarrV4 if api_prefix.eq_ignore_ascii_case("v5") => "settings/naming",
            Self::SonarrV4 | Self::RadarrV6 => "config/naming",
        }
    }

    fn media_management_config_path(self, api_prefix: &str) -> &'static str {
        match self {
            Self::SonarrV4 if api_prefix.eq_ignore_ascii_case("v5") => "settings/mediamanagement",
            Self::SonarrV4 | Self::RadarrV6 => "config/mediamanagement",
        }
    }

    fn validate_status(self, app_name: &str, version: &str) -> AppResult<()> {
        let app_name = app_name.trim();
        if ArrSourceApplication::from_reported_name(app_name) != Some(self.application()) {
            let message = if app_name.is_empty() {
                format!(
                    "base_url responded but did not identify itself as {}",
                    self.expected_app_name()
                )
            } else {
                format!(
                    "base_url responded as '{}', not {}",
                    app_name,
                    self.expected_app_name()
                )
            };
            return Err(AppError::validation_refused(
                ExternalImportReason::SourceApplicationMismatch,
                message,
            ));
        }

        let version = version.trim();
        let Some(version_major) = external_arr_version_major(version) else {
            return Err(AppError::validation_refused(
                ExternalImportReason::CouldNotDetermineVersion,
                format!(
                    "could not determine {} version from '{}'",
                    self.expected_app_name(),
                    version
                ),
            ));
        };

        if version_major < self.minimum_supported_major() {
            return Err(AppError::validation_refused(
                ExternalImportReason::VersionExpectedMajorNewerUnsupported,
                format!(
                    "unsupported {} version '{}'; expected major {} or newer",
                    self.expected_app_name(),
                    version,
                    self.minimum_supported_major()
                ),
            ));
        }

        Ok(())
    }

    fn validate_api_prefix(self, api_prefix: &str) -> AppResult<()> {
        let api_prefix = api_prefix.trim().trim_matches('/').to_ascii_lowercase();
        if api_prefix.is_empty() {
            return Err(AppError::validation_refused(
                ExternalImportReason::DidNotReportApiVersion,
                format!("{} did not report an API version", self.expected_app_name()),
            ));
        }

        if self
            .supported_api_prefixes()
            .iter()
            .any(|supported| supported.eq_ignore_ascii_case(&api_prefix))
        {
            return Ok(());
        }

        Err(AppError::validation_refused(
            ExternalImportReason::ApiVersionExpectedOneUnsupported,
            format!(
                "unsupported {} API version '{}'; expected one of {}",
                self.expected_app_name(),
                api_prefix,
                self.supported_api_prefixes().join(", ")
            ),
        ))
    }
}

#[derive(Debug, Clone, Deserialize)]
struct ExternalArrApiInfo {
    current: String,
}

#[derive(Debug, Clone)]
struct ExternalArrSystemStatus {
    app_name: String,
    version: String,
}

fn external_arr_version_major(version: &str) -> Option<u64> {
    version.trim().split('.').next()?.parse().ok()
}

#[derive(Debug, Clone)]
struct ExternalArrBaseUrl {
    configured: String,
    effective: String,
    localhost_ipv4_hint: Option<String>,
}

fn normalize_external_source_base_url(
    raw: &str,
    label: &'static str,
) -> AppResult<ExternalArrBaseUrl> {
    let trimmed = raw.trim();
    let url = validate_operator_http_url(trimmed, label).map_err(|error| {
        AppError::validation_refused(ExternalImportReason::SourceUrlInvalid, error.to_string())
    })?;
    if url.query().is_some() || url.fragment().is_some() {
        return Err(AppError::validation_refused(
            ExternalImportReason::SourceUrlQueryOrFragment,
            format!("{label} must not include a query string or fragment"),
        ));
    }

    let configured = trimmed.trim_end_matches('/').to_string();
    let mut effective_url = url.clone();
    let is_http_localhost = url.scheme() == "http"
        && url
            .host_str()
            .is_some_and(|host| host.eq_ignore_ascii_case("localhost"));

    if is_http_localhost {
        effective_url.set_host(Some("127.0.0.1")).map_err(|_| {
            AppError::validation_refused(
                ExternalImportReason::InvalidHost,
                format!("{label} has an invalid host"),
            )
        })?;
    }

    let effective = effective_url.as_str().trim_end_matches('/').to_string();
    let localhost_ipv4_hint = is_http_localhost.then_some(effective.clone());

    Ok(ExternalArrBaseUrl {
        configured,
        effective,
        localhost_ipv4_hint,
    })
}

/// A failure talking to an external source, coded so callers never read the sentence.
fn source_failure(reason: ExternalImportReason, message: impl Into<String>) -> AppError {
    AppError::RepositoryFailed {
        message: message.into(),
        reason: reason.code(),
    }
}

fn unexpected_source_response(message: &'static str) -> AppError {
    source_failure(ExternalImportReason::SourceUnexpectedResponse, message)
}

/// One GET against an external source.
struct SourceRequest<'a> {
    url: &'a str,
    display_url: &'a str,
    api_key: Option<&'a str>,
    unauthorized_message: &'static str,
    /// Bodies past this size are refused.
    max_body_bytes: usize,
}

/// Sends one request and classifies the outcome. This is the only place an
/// external source's transport, status or size failures become reason codes.
async fn send_source_get(
    outbound: &OutboundHttpClient,
    policy: RequestPolicy,
    request: SourceRequest<'_>,
    transport_message: impl FnOnce(&reqwest::Error) -> String,
) -> AppResult<Vec<u8>> {
    let SourceRequest {
        url,
        display_url,
        api_key,
        unauthorized_message,
        max_body_bytes,
    } = request;
    let response = outbound
        .send(policy, || {
            let builder = outbound.client().get(url);
            match api_key {
                Some(key) => builder.header("X-Api-Key", key),
                None => builder,
            }
        })
        .await
        .map_err(|error| match error {
            OutboundHttpError::DispatchRejected => {
                AppError::canceled("external API dispatch rejected")
            }
            OutboundHttpError::RateLimited(rate_limited) => source_failure(
                ExternalImportReason::SourceRateLimited,
                match rate_limited.retry_after.filter(|delay| !delay.is_zero()) {
                    Some(delay) => format!(
                        "external api call to {display_url} was rate limited; retry after {}s",
                        delay.as_secs()
                    ),
                    None => format!("external api call to {display_url} was rate limited"),
                },
            ),
            OutboundHttpError::Transport { source, .. } => source_failure(
                ExternalImportReason::SourceUnreachable,
                transport_message(&source),
            ),
        })?;

    let status = response.status();
    let too_large = |limit: usize| {
        source_failure(
            ExternalImportReason::SourceResponseTooLarge,
            format!("external api response from {display_url} exceeded {limit} bytes"),
        )
    };
    let read_failed = |err: reqwest::Error| {
        source_failure(
            ExternalImportReason::SourceUnreachable,
            format!("external api response from {display_url} read failed: {err}"),
        )
    };
    let body = scryer_outbound_http::read_body_bounded(response, max_body_bytes)
        .await
        .map_err(|error| match error {
            scryer_outbound_http::BoundedBodyError::TooLarge { limit } => too_large(limit),
            scryer_outbound_http::BoundedBodyError::Read(error) => read_failed(error),
        })?;

    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(source_failure(
            ExternalImportReason::SourceUnauthorized,
            unauthorized_message,
        ));
    }
    if !status.is_success() {
        // Lossy on purpose: the start of a refused answer, quoted in the
        // error, shows whatever the source sent.
        let preview = String::from_utf8_lossy(&body[..body.len().min(1600)])
            .chars()
            .take(400)
            .collect::<String>();
        let reason = if status == reqwest::StatusCode::NOT_FOUND {
            ExternalImportReason::SourceEndpointMissing
        } else {
            ExternalImportReason::SourceUnexpectedResponse
        };
        return Err(source_failure(
            reason,
            format!("external api call to {display_url} returned status {status}: {preview}"),
        ));
    }
    Ok(body)
}

fn source_transport_message(
    display_url: &str,
    effective_url: &str,
    source: &reqwest::Error,
    localhost_ipv4_hint: Option<&str>,
    application: &str,
) -> String {
    let mut message = format!("external api call to {display_url}");
    if display_url != effective_url {
        message.push_str(&format!(" via {effective_url}"));
    }
    message.push_str(&format!(" failed: {source}"));
    if let Some(hint) = localhost_ipv4_hint {
        message.push_str(&format!(
            "; try {hint} if {application} only listen on IPv4"
        ));
    }
    message
}

/// The limits a source's body is decoded within: the read's own size cap
/// (`max_body_bytes`), so any body the read accepts is decoded, and the
/// codec's default nesting bound.
fn source_json_limits(max_body_bytes: usize) -> scryer_codec::json::Limits {
    scryer_codec::json::Limits {
        max_bytes: max_body_bytes,
        ..scryer_codec::json::Limits::DEFAULT
    }
}

/// Decode a source's body as `T`, within [`source_json_limits`].
fn parse_source_json<'a, T>(body: &'a str, display_url: &str, max_body_bytes: usize) -> AppResult<T>
where
    T: Deserialize<'a>,
{
    scryer_codec::json::from_str_bounded(body, source_json_limits(max_body_bytes))
        .map_err(|err| source_non_json(display_url, &err))
}

fn source_non_json(display_url: &str, err: &scryer_codec::json::JsonError) -> AppError {
    source_failure(
        ExternalImportReason::SourceUnexpectedResponse,
        format!("external api call to {display_url} returned non-json: {err}"),
    )
}

/// A source's body as text: borrowed into a `String` without a copy when it
/// is UTF-8, otherwise with each invalid sequence replaced, as the read
/// always did.
fn source_text(body: Vec<u8>) -> String {
    String::from_utf8(body)
        .unwrap_or_else(|error| scryer_codec::text::utf8_lossy(error.as_bytes()).into_owned())
}

/// A source's response body with the URL it came from, decoded on demand so
/// the decoded records may borrow from it.
struct SourceBody {
    body: String,
    display_url: String,
    /// The size cap the body was read under.
    max_body_bytes: usize,
}

impl SourceBody {
    fn decode<'a, T: Deserialize<'a>>(&'a self) -> AppResult<T> {
        parse_source_json(&self.body, &self.display_url, self.max_body_bytes)
    }

    /// Runs `read` over this body through [`read_source_body`].
    async fn read<R: Send + 'static>(
        self,
        read: impl FnOnce(&Self) -> AppResult<R> + Send + 'static,
    ) -> AppResult<R> {
        let len = self.body.len();
        read_source_body(self, len, read).await
    }
}

/// Bodies at or under this size decode on the calling task; a larger one
/// decodes on the blocking pool, so a long movie, series or rule list does
/// not stall the runtime.
const INLINE_SOURCE_DECODE_MAX_BYTES: usize = 512 * 1024;

/// Runs `read` over `body` (`len` bytes): on the calling task when it is
/// small, on the blocking pool when it is large. The body moves into the
/// blocking task, never copied; what `read` decodes may borrow from it and
/// only the owned result comes back.
async fn read_source_body<B, R>(
    body: B,
    len: usize,
    read: impl FnOnce(&B) -> AppResult<R> + Send + 'static,
) -> AppResult<R>
where
    B: Send + 'static,
    R: Send + 'static,
{
    if len <= INLINE_SOURCE_DECODE_MAX_BYTES {
        return read(&body);
    }
    tokio::task::spawn_blocking(move || read(&body))
        .await
        .map_err(|error| {
            AppError::Repository(format!("external source decode did not finish: {error}"))
        })?
}

fn root_folders_from(body: &SourceBody) -> AppResult<Vec<ArrRootFolder>> {
    let folders = body
        .decode::<wire::Array<wire::OptionalObject<wire::RootFolder<'_>>>>()?
        .into_items()
        .ok_or_else(|| unexpected_source_response("rootfolder response was not an array"))?;
    Ok(folders
        .into_iter()
        .filter_map(wire::OptionalObject::into_inner)
        .filter_map(|item| {
            let id = wire::i64_field(&item.id)?;
            let path = item.path.as_ref()?.as_str()?.to_string();
            if path.is_empty() {
                return None;
            }
            Some(ArrRootFolder { id, path })
        })
        .collect())
}

/// One provider (download client or indexer) as the list endpoint names it.
struct ListedProvider {
    id: i64,
    name: String,
    implementation: String,
    fields: ProviderSettings,
}

/// The providers of a download-client or indexer list that carry an id, a
/// name and an implementation.
fn providers_from(body: &SourceBody, not_array: &'static str) -> AppResult<Vec<ListedProvider>> {
    let items = body
        .decode::<wire::Array<wire::OptionalObject<wire::Provider<'_>>>>()?
        .into_items()
        .ok_or_else(|| unexpected_source_response(not_array))?;
    Ok(items
        .into_iter()
        .filter_map(wire::OptionalObject::into_inner)
        .filter_map(|item| {
            let id = wire::i64_field(&item.id)?;
            let name = item
                .name
                .as_ref()
                .and_then(wire::Scalar::as_str)?
                .to_string();
            let implementation = item
                .implementation
                .as_ref()
                .and_then(wire::Scalar::as_str)?
                .to_string();
            Some(ListedProvider {
                id,
                name,
                implementation,
                fields: flatten_arr_fields(item.fields),
            })
        })
        .collect())
}

/// The fields of one provider read on its own, unmasked.
fn provider_detail_fields_from(body: &SourceBody) -> AppResult<ProviderSettings> {
    let detail = body.decode::<wire::OptionalObject<wire::ProviderFields<'_>>>()?;
    Ok(flatten_arr_fields(
        detail.into_inner().and_then(|detail| detail.fields),
    ))
}

/// HTTP client for Sonarr/Radarr APIs pinned to supported product-major buckets.
#[derive(Clone)]
pub struct ExternalArrClient {
    configured_base_url: String,
    effective_base_url: String,
    localhost_ipv4_hint: Option<String>,
    api_key: String,
    outbound_http: OutboundHttpClient,
    api_bucket: ExternalArrApiBucket,
    api_prefix: Arc<RwLock<Option<String>>>,
    system_status: Arc<RwLock<Option<ExternalArrSystemStatus>>>,
    /// Bodies past this size are refused.
    max_body_bytes: usize,
}

/// Largest Sonarr or Radarr response body a rule import reads.
pub const RULE_IMPORT_ARR_MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

/// Largest Sonarr or Radarr response body any other read accepts. A library
/// import reads the whole movie or series list in one unpaged response, so
/// this sits far above the largest real library.
pub const ARR_MAX_RESPONSE_BYTES: usize = 1024 * 1024 * 1024;

impl ExternalArrClient {
    pub fn for_sonarr_v4(base_url: String, api_key: String) -> AppResult<Self> {
        Self::new(
            base_url,
            api_key,
            ExternalArrApiBucket::SonarrV4,
            "Sonarr base URL",
        )
    }

    pub fn for_radarr_v6(base_url: String, api_key: String) -> AppResult<Self> {
        Self::new(
            base_url,
            api_key,
            ExternalArrApiBucket::RadarrV6,
            "Radarr base URL",
        )
    }

    fn new(
        base_url: String,
        api_key: String,
        api_bucket: ExternalArrApiBucket,
        label: &'static str,
    ) -> AppResult<Self> {
        let base_url = normalize_external_source_base_url(&base_url, label)?;
        let http_client = external_arr_reqwest_client();
        Ok(Self {
            configured_base_url: base_url.configured,
            effective_base_url: base_url.effective,
            localhost_ipv4_hint: base_url.localhost_ipv4_hint,
            api_key,
            outbound_http: OutboundHttpClient::new(http_client.clone(), RateLimitRegistry::new()),
            api_bucket,
            api_prefix: Arc::new(RwLock::new(None)),
            system_status: Arc::new(RwLock::new(None)),
            max_body_bytes: ARR_MAX_RESPONSE_BYTES,
        })
    }

    /// Refuses any response body larger than `limit` bytes with
    /// `SOURCE_RESPONSE_TOO_LARGE`, before the whole body is buffered.
    pub fn with_max_response_bytes(mut self, limit: usize) -> Self {
        self.max_body_bytes = limit;
        self
    }

    /// Test connectivity and return (app_name, version).
    pub async fn test_connection(&self) -> AppResult<(String, String)> {
        let status = self.ensure_supported_system_status().await?;
        Ok((status.app_name, status.version))
    }

    /// Fetch root folders (media library paths).
    pub async fn list_root_folders(&self) -> AppResult<Vec<ArrRootFolder>> {
        let body = self.api_body("rootfolder").await?;
        body.read(root_folders_from).await
    }

    /// Fetch download client configurations.
    ///
    /// Fetches the list first, then re-fetches each client individually because
    /// Sonarr v4+ / Radarr v5+ mask sensitive field values (e.g. `apiKey`) in the
    /// list endpoint response.
    pub async fn list_download_clients(&self) -> AppResult<Vec<ArrDownloadClient>> {
        let body = self.api_body("downloadclient").await?;
        let listed = body
            .read(|body| providers_from(body, "downloadclient response was not an array"))
            .await?;

        let mut results = Vec::with_capacity(listed.len());
        for listed in listed {
            // Re-fetch individually to get unmasked sensitive fields.
            let detail = match self
                .api_body(&format!("downloadclient/{}", listed.id))
                .await
            {
                Ok(detail) => detail.read(provider_detail_fields_from).await.ok(),
                Err(_) => None,
            };
            results.push(ArrDownloadClient {
                id: listed.id,
                name: listed.name,
                implementation: listed.implementation,
                fields: detail.unwrap_or(listed.fields),
            });
        }
        Ok(results)
    }

    /// Fetch indexer configurations.
    ///
    /// Like `list_download_clients`, re-fetches each indexer individually to get
    /// unmasked sensitive fields (e.g. `apiKey`).
    pub async fn list_indexers(&self) -> AppResult<Vec<ArrIndexer>> {
        let body = self.api_body("indexer").await?;
        let listed = body
            .read(|body| providers_from(body, "indexer response was not an array"))
            .await?;
        Ok(listed
            .into_iter()
            .map(|listed| ArrIndexer {
                id: listed.id,
                name: listed.name,
                implementation: listed.implementation,
                fields: listed.fields,
            })
            .collect())
    }

    pub async fn get_naming_config(&self) -> AppResult<ArrNamingConfig> {
        self.ensure_supported_system_status().await?;
        let api_prefix = self.ensure_supported_api_prefix().await?;
        let body = self
            .api_body_with_prefix(&api_prefix, self.api_bucket.naming_config_path(&api_prefix))
            .await?;
        let api_bucket = self.api_bucket;
        body.read(move |body| {
            let json = body
                .decode::<wire::OptionalObject<wire::NamingConfig<'_>>>()?
                .into_inner()
                .unwrap_or_default();
            let (rename, standard, folder) = match api_bucket {
                ExternalArrApiBucket::SonarrV4 => (
                    &json.rename_episodes,
                    &json.standard_episode_format,
                    &json.series_folder_format,
                ),
                ExternalArrApiBucket::RadarrV6 => (
                    &json.rename_movies,
                    &json.standard_movie_format,
                    &json.movie_folder_format,
                ),
            };
            Ok(ArrNamingConfig {
                rename_enabled: wire::bool_like(rename),
                replace_illegal_characters: wire::bool_like(&json.replace_illegal_characters),
                colon_replacement_format: wire::trimmed_string(&json.colon_replacement_format),
                standard_format: wire::trimmed_string(standard),
                folder_format: wire::trimmed_string(folder),
                season_folder_format: wire::trimmed_string(&json.season_folder_format),
                specials_folder_format: wire::trimmed_string(&json.specials_folder_format),
            })
        })
        .await
    }

    pub async fn get_media_management_config(&self) -> AppResult<ArrMediaManagementConfig> {
        self.ensure_supported_system_status().await?;
        let api_prefix = self.ensure_supported_api_prefix().await?;
        let body = self
            .api_body_with_prefix(
                &api_prefix,
                self.api_bucket.media_management_config_path(&api_prefix),
            )
            .await?;
        body.read(move |body| {
            let json = body
                .decode::<wire::OptionalObject<wire::MediaManagementConfig<'_>>>()?
                .into_inner()
                .unwrap_or_default();
            Ok(ArrMediaManagementConfig {
                set_permissions_linux: wire::bool_like(&json.set_permissions_linux),
                chmod_folder: wire::trimmed_string(&json.chmod_folder),
                chown_group: wire::trimmed_string(&json.chown_group),
            })
        })
        .await
    }

    pub async fn list_metadata_providers(&self) -> AppResult<Vec<ArrMetadataProvider>> {
        let body = self.api_body("metadata").await?;
        body.read(move |body| {
            let providers = body
                .decode::<wire::Array<wire::OptionalObject<wire::Provider<'_>>>>()?
                .into_items()
                .ok_or_else(|| unexpected_source_response("metadata response was not an array"))?;

            Ok(providers
                .into_iter()
                .filter_map(wire::OptionalObject::into_inner)
                .filter_map(|item| {
                    Some(ArrMetadataProvider {
                        id: wire::i64_field(&item.id)?,
                        name: wire::trimmed_string(&item.name)?,
                        implementation: wire::trimmed_string(&item.implementation)?,
                        enable: wire::bool_like(&item.enable).unwrap_or(false),
                        fields: flatten_arr_fields(item.fields),
                    })
                })
                .collect())
        })
        .await
    }

    pub async fn list_quality_profiles(&self) -> AppResult<Vec<ArrQualityProfile>> {
        let body = self.api_body("qualityprofile").await?;
        body.read(move |body| {
            let profiles = body
                .decode::<wire::Array<wire::OptionalObject<wire::QualityProfile<'_>>>>()?
                .into_items()
                .ok_or_else(|| {
                    unexpected_source_response("qualityprofile response was not an array")
                })?;

            Ok(profiles
                .into_iter()
                .filter_map(wire::OptionalObject::into_inner)
                .filter_map(|item| {
                    Some(ArrQualityProfile {
                        id: wire::i64_field(&item.id)?,
                        name: wire::trimmed_string(&item.name)?,
                        language: item.language.as_ref().and_then(wire::LanguageField::name),
                    })
                })
                .collect())
        })
        .await
    }

    /// Quality profiles with the custom-format score each one assigns.
    pub async fn list_quality_profile_format_scores(
        &self,
    ) -> AppResult<Vec<ArrQualityProfileFormatScores>> {
        let body = self.api_body("qualityprofile").await?;
        body.read(move |body| {
            let profiles = body
                .decode::<wire::Array<wire::OptionalObject<wire::QualityProfile<'_>>>>()?
                .into_items()
                .ok_or_else(|| {
                    unexpected_source_response("qualityprofile response was not an array")
                })?;
            Ok(profiles
                .into_iter()
                .filter_map(wire::OptionalObject::into_inner)
                .filter_map(|item| {
                    Some(ArrQualityProfileFormatScores {
                        id: wire::i64_field(&item.id)?,
                        name: wire::trimmed_string(&item.name)?,
                        format_items: wire::objects(item.format_items)
                            .filter_map(|entry| {
                                Some(ArrProfileFormatScore {
                                    format: wire::i64_field(&entry.format)?,
                                    name: entry
                                        .name
                                        .as_ref()
                                        .and_then(wire::Scalar::as_str)
                                        .unwrap_or_default()
                                        .trim()
                                        .to_string(),
                                    score: wire::i64_field(&entry.score).unwrap_or(0),
                                })
                            })
                            .collect(),
                    })
                })
                .collect())
        })
        .await
    }

    /// Custom formats as the source returns them, read in one pass.
    pub async fn list_custom_formats(&self) -> AppResult<Vec<ArrCustomFormat>> {
        let body = self.api_body("customformat").await?;
        body.read(move |body| {
            ArrCustomFormat::list_from_body(&body.body)
                .map_err(|err| source_non_json(&body.display_url, &err))?
                .ok_or_else(|| unexpected_source_response("customformat response was not an array"))
        })
        .await
    }

    pub async fn list_movies(&self) -> AppResult<Vec<ArrMovie>> {
        // Peak: the body (capped by `max_body_bytes`) plus the kept fields of
        // each movie; fields the importer does not use are skipped unread.
        let body = self.api_body("movie").await?;
        body.read(move |body| {
            let movies = body
                .decode::<wire::Array<wire::OptionalObject<wire::Movie<'_>>>>()?
                .into_items()
                .ok_or_else(|| unexpected_source_response("movie response was not an array"))?;

            Ok(movies
                .into_iter()
                .filter_map(wire::OptionalObject::into_inner)
                .filter_map(|item| {
                    let id = wire::i64_field(&item.id)?;
                    let root_folder_path =
                        item.root_folder_path.as_ref()?.as_str()?.trim().to_string();
                    if root_folder_path.is_empty() {
                        return None;
                    }

                    let path = wire::trimmed_string(&item.path);
                    Some(ArrMovie {
                        id,
                        title: wire::trimmed_string(&item.title),
                        root_folder_path,
                        file_path: arr_nested_file_path(item.movie_file.as_ref(), path.as_deref()),
                        file_evidence: files::embedded_file_parts(
                            item.movie_file.as_ref(),
                            wire::positive_id(&item.movie_file_id),
                            id,
                            ExternalArrApiBucket::RadarrV6,
                        ),
                        path,
                        tmdb_id: wire::str_or_number(&item.tmdb_id),
                        imdb_id: wire::trimmed_string(&item.imdb_id),
                        monitored: wire::bool_field(&item.monitored).unwrap_or(false),
                        quality_profile_id: wire::i64_field(&item.quality_profile_id),
                        minimum_availability: wire::trimmed_string(&item.minimum_availability),
                        original_language: item
                            .original_language
                            .as_ref()
                            .and_then(wire::LanguageField::name),
                        tags: wire::i64_list(&item.tags),
                    })
                })
                .collect())
        })
        .await
    }

    pub async fn list_series(&self) -> AppResult<Vec<ArrSeries>> {
        // Peak: the body (capped by `max_body_bytes`) plus the kept fields of
        // each series; fields the importer does not use are skipped unread.
        let body = self.api_body("series").await?;
        body.read(move |body| {
            let series = body
                .decode::<wire::Array<wire::OptionalObject<wire::Series<'_>>>>()?
                .into_items()
                .ok_or_else(|| unexpected_source_response("series response was not an array"))?;

            Ok(series
                .into_iter()
                .filter_map(wire::OptionalObject::into_inner)
                .filter_map(|item| {
                    let id = wire::i64_field(&item.id)?;
                    let root_folder_path =
                        item.root_folder_path.as_ref()?.as_str()?.trim().to_string();
                    if root_folder_path.is_empty() {
                        return None;
                    }

                    let seasons = wire::objects(item.seasons)
                        .filter_map(|season| {
                            Some(ArrSeriesSeason {
                                season_number: wire::i32_field(&season.season_number)?,
                                monitored: wire::bool_field(&season.monitored).unwrap_or(false),
                            })
                        })
                        .collect();

                    Some(ArrSeries {
                        id,
                        title: wire::trimmed_string(&item.title),
                        root_folder_path,
                        path: wire::trimmed_string(&item.path),
                        tvdb_id: wire::str_or_number(&item.tvdb_id),
                        monitored: wire::bool_field(&item.monitored).unwrap_or(false),
                        quality_profile_id: wire::i64_field(&item.quality_profile_id),
                        series_type: wire::trimmed_string(&item.series_type),
                        season_folder: wire::bool_like(&item.season_folder),
                        monitor_new_items: wire::trimmed_string(&item.monitor_new_items),
                        original_language: item
                            .original_language
                            .as_ref()
                            .and_then(wire::LanguageField::name),
                        tags: wire::i64_list(&item.tags),
                        seasons,
                        statistics: item
                            .statistics
                            .and_then(wire::OptionalObject::into_inner)
                            .map_or_default(|statistics| ArrSeriesStatistics {
                                total_episode_count: wire::i32_field(
                                    &statistics.total_episode_count,
                                )
                                .or_else(|| wire::i32_field(&statistics.episode_count)),
                                monitored_episode_count: wire::i32_field(
                                    &statistics.monitored_episode_count,
                                ),
                            }),
                    })
                })
                .collect())
        })
        .await
    }

    pub async fn list_episodes_for_series(
        &self,
        series_id: i64,
        series_path: Option<&str>,
    ) -> AppResult<Vec<ArrEpisode>> {
        self.ensure_supported_system_status().await?;
        let api_prefix = self.ensure_supported_api_prefix().await?;
        let path = sonarr_episode_list_path(series_id, &api_prefix);
        let body = self.api_body_with_prefix(&api_prefix, &path).await?;
        let series_path = series_path.map(str::to_owned);
        body.read(move |body| {
            let episodes = body
                .decode::<wire::Array<wire::OptionalObject<wire::Episode<'_>>>>()?
                .into_items()
                .ok_or_else(|| unexpected_source_response("episode response was not an array"))?;

            Ok(episodes
                .into_iter()
                .filter_map(wire::OptionalObject::into_inner)
                .filter_map(|item| {
                    let id = wire::i64_field(&item.id)?;
                    let season_number = wire::i32_field(&item.season_number)?;
                    let episode_number = wire::i32_field(&item.episode_number)?;

                    Some(ArrEpisode {
                        id,
                        series_id,
                        tvdb_id: wire::str_or_number(&item.tvdb_id),
                        season_number,
                        episode_number,
                        file_path: arr_nested_file_path(
                            item.episode_file.as_ref(),
                            series_path.as_deref(),
                        ),
                        file_evidence: files::embedded_file_parts(
                            item.episode_file.as_ref(),
                            wire::positive_id(&item.episode_file_id),
                            series_id,
                            ExternalArrApiBucket::SonarrV4,
                        ),
                        monitored: wire::bool_field(&item.monitored).unwrap_or(false),
                    })
                })
                .collect())
        })
        .await
    }

    async fn api_body(&self, path: &str) -> AppResult<SourceBody> {
        self.ensure_supported_system_status().await?;
        let api_prefix = self.ensure_supported_api_prefix().await?;
        self.api_body_with_prefix(&api_prefix, path).await
    }

    async fn ensure_supported_system_status(&self) -> AppResult<ExternalArrSystemStatus> {
        if let Some(status) = self.system_status.read().await.clone() {
            return Ok(status);
        }

        let mut guard = self.system_status.write().await;
        if let Some(status) = guard.clone() {
            return Ok(status);
        }

        let api_prefix = self.ensure_supported_api_prefix().await?;
        let body = self
            .api_body_with_prefix(&api_prefix, "system/status")
            .await?;
        let json = body
            .decode::<wire::OptionalObject<wire::SystemStatus<'_>>>()?
            .into_inner()
            .unwrap_or_default();
        let text = |field: &wire::Field<'_>| {
            field
                .as_ref()
                .and_then(wire::Scalar::as_str)
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        let status = ExternalArrSystemStatus {
            app_name: text(&json.app_name),
            version: text(&json.version),
        };
        self.api_bucket
            .validate_status(&status.app_name, &status.version)?;
        *guard = Some(status.clone());
        Ok(status)
    }

    async fn ensure_supported_api_prefix(&self) -> AppResult<String> {
        if let Some(api_prefix) = self.api_prefix.read().await.clone() {
            return Ok(api_prefix);
        }

        let mut guard = self.api_prefix.write().await;
        if let Some(api_prefix) = guard.clone() {
            return Ok(api_prefix);
        }

        let api_info: ExternalArrApiInfo = self.api_get_unversioned("api").await?;
        let api_prefix = api_info
            .current
            .trim()
            .trim_matches('/')
            .split('/')
            .next_back()
            .unwrap_or_default()
            .to_ascii_lowercase();
        self.api_bucket.validate_api_prefix(&api_prefix)?;
        *guard = Some(api_prefix.clone());
        Ok(api_prefix)
    }

    async fn api_body_with_prefix(&self, api_prefix: &str, path: &str) -> AppResult<SourceBody> {
        let url = format!("{}/api/{}/{}", self.effective_base_url, api_prefix, path);
        let display_url = format!("{}/api/{}/{}", self.configured_base_url, api_prefix, path);
        let body = self.request_body(&url, &display_url, path).await?;
        Ok(SourceBody {
            body,
            display_url,
            max_body_bytes: self.max_body_bytes,
        })
    }

    async fn api_get_unversioned<T>(&self, path: &str) -> AppResult<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let path = path.trim_start_matches('/');
        let url = format!("{}/{}", self.effective_base_url, path);
        let display_url = format!("{}/{}", self.configured_base_url, path);
        let body = self.request_body(&url, &display_url, path).await?;
        parse_source_json(&body, &display_url, self.max_body_bytes)
    }

    async fn request_body(&self, url: &str, display_url: &str, path: &str) -> AppResult<String> {
        send_source_get(
            &self.outbound_http,
            self.request_policy(path),
            SourceRequest {
                url,
                display_url,
                api_key: Some(&self.api_key),
                unauthorized_message: "invalid API key",
                max_body_bytes: self.max_body_bytes,
            },
            |source| self.transport_error_message(display_url, url, source),
        )
        .await
        .map(source_text)
    }

    fn transport_error_message(
        &self,
        display_url: &str,
        effective_url: &str,
        source: &reqwest::Error,
    ) -> String {
        source_transport_message(
            display_url,
            effective_url,
            source,
            self.localhost_ipv4_hint.as_deref(),
            "Sonarr/Radarr",
        )
    }

    fn request_policy(&self, path: &str) -> RequestPolicy {
        RequestPolicy::safe_read(
            format!(
                "external_arr:{}:{}",
                self.api_bucket.request_namespace(),
                self.configured_base_url
            ),
            format!(
                "external_arr:{}:{path}",
                self.api_bucket.request_namespace()
            ),
        )
        .with_max_retries(2)
        .with_backoff(Duration::from_secs(1), Duration::from_secs(15))
        .with_host_rps_limit(
            EXTERNAL_IMPORT_HOST_RPS_LANE,
            EXTERNAL_IMPORT_HOST_RPS_PROFILE,
        )
        .without_redirects()
    }
}

/// Largest Maintainerr response body Scryer reads.
pub const MAINTAINERR_MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

/// HTTP client for a Maintainerr instance. Maintainerr has no API authentication,
/// so requests carry no credential. A `BASE_PATH` prefix belongs in the base URL.
#[derive(Clone)]
pub struct ExternalMaintainerrClient {
    configured_base_url: String,
    effective_base_url: String,
    localhost_ipv4_hint: Option<String>,
    outbound_http: OutboundHttpClient,
}

impl ExternalMaintainerrClient {
    pub fn new(base_url: String) -> AppResult<Self> {
        let base_url = normalize_external_source_base_url(&base_url, "Maintainerr base URL")?;
        Ok(Self {
            configured_base_url: base_url.configured,
            effective_base_url: base_url.effective,
            localhost_ipv4_hint: base_url.localhost_ipv4_hint,
            outbound_http: OutboundHttpClient::new(
                external_arr_reqwest_client(),
                RateLimitRegistry::new(),
            ),
        })
    }

    /// Confirms the URL serves Maintainerr and returns its version.
    pub async fn test_connection(&self) -> AppResult<String> {
        let body = self.get_body("api/settings/version").await?;
        // An answer that is not UTF-8 names no version.
        let trimmed = scryer_codec::text::utf8(&body).unwrap_or_default().trim();
        // Nest sends a bare string as text; a JSON-quoted string is accepted too.
        let version =
            scryer_codec::json::from_str::<String>(trimmed).unwrap_or_else(|_| trimmed.to_string());
        let version = version.trim().trim_start_matches('v');
        if !maintainerr_version_looks_valid(version) {
            return Err(AppError::validation_refused(
                ExternalImportReason::SourceApplicationMismatch,
                "base_url responded but did not identify itself as Maintainerr",
            ));
        }
        Ok(version.to_string())
    }

    /// Rule groups with their rules, read in one pass.
    pub async fn list_rule_groups(&self) -> AppResult<MaintainerrRuleGroups> {
        self.read_json("api/rules", MaintainerrRuleGroups::from_body)
            .await?
            .ok_or_else(|| unexpected_source_response("rules response was not an array"))
    }

    /// The rule application and property catalogue rule ids refer to.
    pub async fn rule_constants(&self) -> AppResult<MaintainerrCatalogue> {
        self.read_json("api/rules/constants", MaintainerrCatalogue::from_body)
            .await
    }

    /// Quality profiles of the Radarr server Maintainerr knows by `settings_id`.
    pub async fn radarr_profiles(&self, settings_id: i64) -> AppResult<MaintainerrArrProfiles> {
        self.profiles(&format!("api/servarr/radarr/{settings_id}/profiles"))
            .await
    }

    /// Quality profiles of the Sonarr server Maintainerr knows by `settings_id`.
    pub async fn sonarr_profiles(&self, settings_id: i64) -> AppResult<MaintainerrArrProfiles> {
        self.profiles(&format!("api/servarr/sonarr/{settings_id}/profiles"))
            .await
    }

    async fn profiles(&self, path: &str) -> AppResult<MaintainerrArrProfiles> {
        self.read_json(path, MaintainerrArrProfiles::from_body)
            .await
    }

    /// Reads `path` and runs `read` over its body through
    /// [`read_source_body`].
    async fn read_json<R: Send + 'static>(
        &self,
        path: &str,
        read: impl FnOnce(&str) -> Result<R, scryer_codec::json::JsonError> + Send + 'static,
    ) -> AppResult<R> {
        let body = source_text(self.get_body(path).await?);
        let display_url = format!("{}/{path}", self.configured_base_url);
        let len = body.len();
        read_source_body(body, len, move |body: &String| {
            read(body).map_err(|error| source_non_json(&display_url, &error))
        })
        .await
    }

    async fn get_body(&self, path: &str) -> AppResult<Vec<u8>> {
        let url = format!("{}/{path}", self.effective_base_url);
        let display_url = format!("{}/{path}", self.configured_base_url);
        let route = path
            .split('/')
            .map(|segment| {
                if segment.bytes().all(|byte| byte.is_ascii_digit()) {
                    ":id"
                } else {
                    segment
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        send_source_get(
            &self.outbound_http,
            RequestPolicy::safe_read(
                format!("external_maintainerr:{}", self.configured_base_url),
                format!("external_maintainerr:{route}"),
            )
            .with_max_retries(2)
            .with_backoff(Duration::from_secs(1), Duration::from_secs(15))
            .with_host_rps_limit(
                EXTERNAL_IMPORT_HOST_RPS_LANE,
                EXTERNAL_IMPORT_HOST_RPS_PROFILE,
            )
            .without_redirects(),
            SourceRequest {
                url: &url,
                display_url: &display_url,
                api_key: None,
                unauthorized_message: "Maintainerr refused the request as unauthorized",
                max_body_bytes: MAINTAINERR_MAX_RESPONSE_BYTES,
            },
            |source| {
                source_transport_message(
                    &display_url,
                    &url,
                    source,
                    self.localhost_ipv4_hint.as_deref(),
                    "Maintainerr",
                )
            },
        )
        .await
    }
}

/// `major.minor.patch`, optionally with a pre-release or build suffix.
fn maintainerr_version_looks_valid(version: &str) -> bool {
    let core = version.split(['-', '+']).next().unwrap_or_default();
    let parts: Vec<_> = core.split('.').collect();
    version.len() <= 64
        && (2..=4).contains(&parts.len())
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Map the Sonarr/Radarr implementation name to a Scryer download client type.
pub fn map_download_client_type(implementation: &str) -> Option<&'static str> {
    match implementation.trim().to_ascii_lowercase().as_str() {
        "nzbget" => Some("nzbget"),
        "sabnzbd" => Some("sabnzbd"),
        "qbittorrent" => Some("qbittorrent"),
        _ => None,
    }
}

/// Map the Sonarr/Radarr indexer implementation to a Scryer provider type.
///
/// This intentionally maps Arr's *nab families to Scryer's generic *nab
/// plugins only. Provider-specific plugin matching is deferred until catalog
/// metadata can drive it.
pub fn map_indexer_provider_type(implementation: &str) -> Option<&'static str> {
    match implementation.trim().to_ascii_lowercase().as_str() {
        "newznab" => Some("newznab"),
        "torznab" => Some("torznab"),
        _ => None,
    }
}

pub fn detect_prowlarr_proxy_indexer(indexer: &ArrIndexer) -> Option<DetectedProwlarrIndexer> {
    let implementation = indexer.implementation.trim().to_ascii_lowercase();
    if implementation != "newznab" && implementation != "torznab" {
        return None;
    }

    let api_path = indexer.fields.text("apiPath")?;
    if api_path.trim().trim_end_matches('/') != "/api" {
        return None;
    }

    let base_url = prowlarr_parent_base_url(&indexer.fields.text("baseUrl")?)?;
    Some(DetectedProwlarrIndexer {
        base_url,
        api_key: indexer.fields.secret_text("apiKey"),
        child_name: indexer.name.clone(),
    })
}

pub fn detect_linked_prowlarr_proxy_indexer(
    indexer: &ArrIndexer,
    linked_prowlarr_base_url: &str,
) -> Option<DetectedProwlarrIndexer> {
    let implementation = indexer.implementation.trim().to_ascii_lowercase();
    if implementation != "newznab" && implementation != "torznab" {
        return None;
    }

    let base_url = prowlarr_parent_base_url(&indexer.fields.text("baseUrl")?)?;
    if !same_base_url(&base_url, linked_prowlarr_base_url) {
        return None;
    }

    Some(DetectedProwlarrIndexer {
        base_url,
        api_key: indexer.fields.secret_text("apiKey"),
        child_name: indexer.name.clone(),
    })
}

pub fn should_skip_imported_indexer(indexer: &ArrIndexer) -> bool {
    let implementation = indexer.implementation.trim().to_ascii_lowercase();
    if implementation != "newznab" && implementation != "torznab" {
        return false;
    }

    let Some(base_url) = indexer.fields.text("baseUrl") else {
        return false;
    };

    let normalized = base_url.trim().trim_end_matches('/').to_ascii_lowercase();
    // Dead-service tombstone: legacy Arr installs may still contain these
    // indexers, but Scryer should not import or auto-install anything for them.
    normalized.contains("animetosho.org") || normalized.contains("feed.animetosho.org")
}

fn prowlarr_parent_base_url(base_url: &str) -> Option<String> {
    let mut url = url::Url::parse(base_url.trim()).ok()?;
    url.set_query(None);
    url.set_fragment(None);

    let path = url.path().trim_end_matches('/').to_string();
    let indexer_id = path.rsplit('/').next()?;
    if indexer_id.is_empty() || !indexer_id.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }

    let parent_len = path.len().saturating_sub(indexer_id.len());
    let parent_path = path[..parent_len].trim_end_matches('/');
    url.set_path(parent_path);

    Some(url.as_str().trim_end_matches('/').to_string())
}

fn same_base_url(left: &str, right: &str) -> bool {
    left.trim()
        .trim_end_matches('/')
        .eq_ignore_ascii_case(right.trim().trim_end_matches('/'))
}

/// The path of an embedded file record: its `path`, or its `relativePath`
/// under the parent's folder. Only an object has one.
fn arr_nested_file_path(
    value: Option<&wire::OptionalObject<wire::FileRecord<'_>>>,
    parent_path: Option<&str>,
) -> Option<String> {
    let file = value?.0.as_ref()?;
    wire::trimmed_string(&file.path).or_else(|| {
        let relative = wire::trimmed_string(&file.relative_path)?;
        Some(join_arr_relative_path(parent_path?, &relative))
    })
}

fn join_arr_relative_path(parent_path: &str, relative_path: &str) -> String {
    format!(
        "{}/{}",
        parent_path.trim().trim_end_matches(['/', '\\']),
        relative_path.trim().trim_start_matches(['/', '\\'])
    )
}

fn sonarr_episode_list_path(series_id: i64, api_prefix: &str) -> String {
    if api_prefix.trim().eq_ignore_ascii_case("v5") {
        format!("episode?seriesId={series_id}&includeSubresources=EpisodeFile")
    } else {
        format!("episode?seriesId={series_id}&includeEpisodeFile=true")
    }
}

/// A provider's settings list by name. Entries without a string name or
/// without a `value` key are skipped; a repeated name keeps its last value.
fn flatten_arr_fields(fields: wire::List<wire::SettingField<'_>>) -> ProviderSettings {
    wire::objects(fields)
        .filter_map(|field| {
            let name = field.name.as_ref()?.as_str()?.to_string();
            Some((name, field.value?))
        })
        .collect()
}

#[cfg(test)]
mod source_json_limit_tests {
    use super::{ARR_MAX_RESPONSE_BYTES, RULE_IMPORT_ARR_MAX_RESPONSE_BYTES, source_json_limits};

    /// A body the read accepts is never refused for its size by the decode:
    /// the decode's size bound is the read's cap, past the codec's default.
    #[cfg_attr(unit_test_group = "8", test)]
    fn the_decode_takes_any_body_the_read_accepts() {
        let default = scryer_codec::json::Limits::DEFAULT;
        assert!(ARR_MAX_RESPONSE_BYTES > default.max_bytes);
        let arr = source_json_limits(ARR_MAX_RESPONSE_BYTES);
        assert_eq!(arr.max_bytes, ARR_MAX_RESPONSE_BYTES);
        assert_eq!(arr.max_depth, default.max_depth);
        assert_eq!(
            source_json_limits(RULE_IMPORT_ARR_MAX_RESPONSE_BYTES).max_bytes,
            RULE_IMPORT_ARR_MAX_RESPONSE_BYTES
        );
    }

    /// The size bound in use is the one applied: a body one byte past a small
    /// cap is refused as too large, one at the cap is read.
    #[cfg_attr(unit_test_group = "8", test)]
    fn the_decode_applies_the_read_cap() {
        let body = r#"{"a":1}"#;
        let at_cap: Result<serde_json::Value, _> =
            super::parse_source_json(body, "http://source.invalid/api", body.len());
        assert!(at_cap.is_ok());
        let past_cap: Result<serde_json::Value, _> =
            super::parse_source_json(body, "http://source.invalid/api", body.len() - 1);
        assert!(past_cap.is_err());
        assert_eq!(
            scryer_codec::json::from_str_bounded::<serde_json::Value>(
                body,
                source_json_limits(body.len() - 1),
            )
            .unwrap_err()
            .kind(),
            scryer_codec::json::JsonErrorKind::TooLarge
        );
    }

    /// One movie as Radarr's `/api/v3/movie` lists it, with the fields a
    /// full library carries: alternate titles, images, ratings, a file with
    /// its media info, and statistics.
    pub(super) fn radarr_movie(id: u32) -> String {
        format!(
            r#"{{"title":"Synthetic Film {id}","originalTitle":"Synthetic Film {id}","originalLanguage":{{"id":1,"name":"English"}},"alternateTitles":[{{"sourceType":"tmdb","movieMetadataId":{id},"title":"Film {id}","id":{id}}}],"secondaryYearSourceId":0,"sortTitle":"synthetic film {id}","sizeOnDisk":4294967296,"status":"released","overview":"A synthetic film used to size a library listing.","inCinemas":"2020-01-01T00:00:00Z","physicalRelease":"2020-04-01T00:00:00Z","digitalRelease":"2020-03-01T00:00:00Z","images":[{{"coverType":"poster","url":"/MediaCover/{id}/poster.jpg","remoteUrl":"https://image.example/{id}/poster.jpg"}},{{"coverType":"fanart","url":"/MediaCover/{id}/fanart.jpg","remoteUrl":"https://image.example/{id}/fanart.jpg"}}],"website":"","year":2020,"youTubeTrailerId":"","studio":"Example Studio","path":"/movies/Synthetic Film {id} (2020)","qualityProfileId":4,"hasFile":true,"movieFileId":{id},"monitored":true,"minimumAvailability":"released","isAvailable":true,"folderName":"/movies/Synthetic Film {id} (2020)","runtime":110,"cleanTitle":"syntheticfilm{id}","imdbId":"tt{id:07}","tmdbId":{id},"titleSlug":"{id}","rootFolderPath":"/movies","certification":"PG-13","genres":["Drama","Comedy"],"tags":[1,2],"added":"2021-01-01T00:00:00Z","ratings":{{"imdb":{{"votes":1000,"value":7.1,"type":"user"}},"tmdb":{{"votes":800,"value":6.9,"type":"user"}}}},"movieFile":{{"movieId":{id},"relativePath":"Synthetic Film {id} (2020).mkv","path":"/movies/Synthetic Film {id} (2020)/Synthetic Film {id} (2020).mkv","size":4294967296,"dateAdded":"2021-01-01T00:00:00Z","languages":[{{"id":1,"name":"English"}}],"quality":{{"quality":{{"id":7,"name":"Bluray-1080p","source":"bluray","resolution":1080,"modifier":"none"}},"revision":{{"version":1,"real":0,"isRepack":false}}}},"mediaInfo":{{"audioBitrate":640000,"audioChannels":5.1,"audioCodec":"AC3","audioLanguages":"eng","audioStreamCount":1,"videoBitDepth":8,"videoBitrate":8000000,"videoCodec":"x264","videoFps":23.976,"resolution":"1920x1080","runTime":"1:50:00","scanType":"Progressive","subtitles":"eng"}},"id":{id}}},"popularity":12.5,"statistics":{{"movieFileCount":1,"sizeOnDisk":4294967296,"releaseGroups":["GRP"]}},"id":{id}}}"#
        )
    }

    /// A 100,000-movie library list decodes within the limits a source read
    /// applies: the default node and item bounds hold a list of that size.
    #[cfg_attr(unit_test_group = "8", test)]
    fn a_hundred_thousand_movie_list_fits_the_default_limits() {
        const MOVIES: u32 = 100_000;
        let mut body = String::from("[");
        for id in 1..=MOVIES {
            if id > 1 {
                body.push(',');
            }
            body.push_str(&radarr_movie(id));
        }
        body.push(']');
        let limits = source_json_limits(ARR_MAX_RESPONSE_BYTES);
        let default = scryer_codec::json::Limits::DEFAULT;
        assert_eq!(limits.max_items, default.max_items);
        assert_eq!(limits.max_nodes, default.max_nodes);

        let movies: super::wire::Array<super::wire::OptionalObject<super::wire::Movie<'_>>> =
            super::parse_source_json(&body, "http://source.invalid/api/v3/movie", body.len())
                .expect("a full library list decodes");
        let movies = movies.into_items().expect("an array");
        assert_eq!(movies.len(), MOVIES as usize);
        let last = movies
            .last()
            .and_then(|movie| movie.0.as_ref())
            .expect("the last movie is an object");
        assert_eq!(super::wire::i64_field(&last.id), Some(i64::from(MOVIES)));
        assert_eq!(super::wire::i64_list(&last.tags), vec![1, 2]);
        assert!(last.movie_file.is_some());
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use std::net::TcpListener as StdTcpListener;
    use std::sync::Arc;

    use serde_json::Value;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::sync::Mutex;

    use super::{
        ArrIndexer, ArrSettingValue, EXTERNAL_IMPORT_HOST_RPS_LANE,
        EXTERNAL_IMPORT_HOST_RPS_PROFILE, ExternalArrApiBucket, ExternalArrClient,
        ExternalImportReason, ProviderSettings, detect_linked_prowlarr_proxy_indexer,
        detect_prowlarr_proxy_indexer, map_download_client_type, map_indexer_provider_type,
        should_skip_imported_indexer, sonarr_episode_list_path,
    };

    #[test]
    fn external_arr_requests_use_importer_host_quota() {
        let client = ExternalArrClient::for_sonarr_v4(
            "http://127.0.0.1:8989".to_string(),
            "api-key".to_string(),
        )
        .unwrap();
        let request_override = client
            .request_policy("series")
            .host_rps_override
            .expect("external Arr requests should select an importer quota");

        assert_eq!(
            request_override.lane.as_ref(),
            EXTERNAL_IMPORT_HOST_RPS_LANE
        );
        assert_eq!(request_override.profile, EXTERNAL_IMPORT_HOST_RPS_PROFILE);
    }

    fn json_response(body: &str) -> String {
        format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            body.len(),
            body
        )
    }

    fn redirect_response(location: &str) -> String {
        format!(
            "HTTP/1.1 302 Found\r\nlocation: {location}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
        )
    }

    async fn spawn_ipv4_arr_mock(responses: Vec<String>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ipv4 arr mock");
        let port = listener.local_addr().expect("mock address").port();
        tokio::spawn(async move {
            for response in responses {
                let Ok((mut stream, _peer)) = listener.accept().await else {
                    return;
                };
                let mut buffer = [0_u8; 2048];
                let _ = stream.read(&mut buffer).await;
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.shutdown().await;
            }
        });
        format!("http://localhost:{port}")
    }

    async fn spawn_indexer_list_mock(indexers: Value) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind indexer list mock");
        let port = listener.local_addr().expect("mock address").port();
        let paths = Arc::new(Mutex::new(Vec::new()));
        let paths_for_task = paths.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _peer)) = listener.accept().await else {
                    return;
                };
                let mut buffer = [0_u8; 4096];
                let Ok(read) = stream.read(&mut buffer).await else {
                    continue;
                };
                let request = String::from_utf8_lossy(&buffer[..read]);
                let path = request
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/")
                    .to_string();
                paths_for_task.lock().await.push(path.clone());
                let response = if path.starts_with("/api/v3/system/status") {
                    json_response(r#"{"appName":"Sonarr","version":"4.0.0"}"#)
                } else if path == "/api" || path.starts_with("/api?") {
                    json_response(r#"{"current":"v3"}"#)
                } else if path.starts_with("/api/v3/indexer") {
                    json_response(&indexers.to_string())
                } else {
                    "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
                        .to_string()
                };
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.shutdown().await;
            }
        });
        (format!("http://localhost:{port}"), paths)
    }

    fn unused_ipv4_port() -> u16 {
        let listener = StdTcpListener::bind("127.0.0.1:0").expect("bind unused ipv4 port");
        listener.local_addr().expect("unused ipv4 address").port()
    }

    #[test]
    fn external_arr_operator_urls_accept_local_and_lan_targets() {
        for raw in [
            "http://localhost:8989",
            "http://127.0.0.1:8989",
            "http://192.168.1.20:8989",
        ] {
            ExternalArrClient::for_sonarr_v4(raw.into(), "fixture-key".into())
                .unwrap_or_else(|error| panic!("{raw} should be accepted: {error}"));
        }
    }

    #[test]
    fn external_arr_operator_urls_reject_unsupported_schemes_missing_hosts_and_credentials() {
        for raw in [
            "file:///fixture/sonarr",
            "http://",
            "http://fixture-user:fixture-pass@localhost:8989",
        ] {
            assert!(
                ExternalArrClient::for_sonarr_v4(raw.into(), "fixture-key".into()).is_err(),
                "{raw} should be rejected"
            );
        }
    }

    #[test]
    fn external_arr_http_localhost_uses_ipv4_effective_base_url() {
        let client =
            ExternalArrClient::for_sonarr_v4("http://localhost:8989".into(), "fixture-key".into())
                .expect("valid localhost URL");

        assert_eq!(client.configured_base_url, "http://localhost:8989");
        assert_eq!(client.effective_base_url, "http://127.0.0.1:8989");
    }

    #[test]
    fn external_arr_http_localhost_preserves_path_prefix() {
        let client = ExternalArrClient::for_sonarr_v4(
            "http://localhost:8989/sonarr".into(),
            "fixture-key".into(),
        )
        .expect("valid localhost URL");

        assert_eq!(client.configured_base_url, "http://localhost:8989/sonarr");
        assert_eq!(client.effective_base_url, "http://127.0.0.1:8989/sonarr");
    }

    #[test]
    fn external_arr_https_localhost_is_not_rewritten() {
        let client =
            ExternalArrClient::for_sonarr_v4("https://localhost:8989".into(), "fixture-key".into())
                .expect("valid https localhost URL");

        assert_eq!(client.effective_base_url, "https://localhost:8989");
    }

    #[test]
    fn external_arr_ipv6_loopback_is_not_rewritten() {
        let client =
            ExternalArrClient::for_sonarr_v4("http://[::1]:8989".into(), "fixture-key".into())
                .expect("valid ipv6 loopback URL");

        assert_eq!(client.effective_base_url, "http://[::1]:8989");
    }

    #[tokio::test]
    async fn external_arr_http_localhost_reaches_ipv4_bound_mock() {
        let base_url = spawn_ipv4_arr_mock(vec![
            json_response(r#"{"current":"v3"}"#),
            json_response(r#"{"appName":"Sonarr","version":"4.0.17.2952"}"#),
        ])
        .await;
        let client = ExternalArrClient::for_sonarr_v4(base_url, "fixture-key".into())
            .expect("valid localhost URL");

        let (app_name, version) = client.test_connection().await.expect("mock responds");

        assert_eq!(app_name, "Sonarr");
        assert_eq!(version, "4.0.17.2952");
    }

    #[tokio::test]
    async fn list_indexers_uses_one_list_request_and_no_detail_requests() {
        let mut fixtures = vec![serde_json::json!({
            "id": 1,
            "name": "Prowlarr Proxy",
            "implementation": "Torznab",
            "fields": [
                { "name": "baseUrl", "value": "https://media.example.test/prowlarr/12345/" },
                { "name": "apiPath", "value": "/api" },
                { "name": "apiKey", "value": "********" }
            ]
        })];
        fixtures.extend((2..=41).map(|id| {
            serde_json::json!({
                "id": id,
                "name": format!("Indexer {id}"),
                "implementation": "Newznab",
                "fields": [
                    { "name": "baseUrl", "value": format!("https://indexer-{id}.example.test") },
                    { "name": "apiKey", "value": "********" }
                ]
            })
        }));
        let (base_url, request_paths) = spawn_indexer_list_mock(Value::Array(fixtures)).await;
        let client = ExternalArrClient::for_sonarr_v4(base_url, "fixture-key".into())
            .expect("valid localhost URL");

        let indexers = client.list_indexers().await.expect("indexer list");

        assert_eq!(indexers.len(), 41);
        assert!(indexers[0].fields.secret_text("apiKey").is_none());
        let detected = detect_prowlarr_proxy_indexer(&indexers[0])
            .expect("masked proxy indexer should still be detected");
        assert_eq!(detected.base_url, "https://media.example.test/prowlarr");
        assert!(detected.api_key.is_none());
        let paths = request_paths.lock().await;
        let list_requests = paths
            .iter()
            .filter(|path| {
                path.as_str() == "/api/v3/indexer" || path.starts_with("/api/v3/indexer?")
            })
            .count();
        assert_eq!(list_requests, 1);
        assert!(paths.iter().all(|path| !path.contains("/indexer/")));
    }

    #[tokio::test]
    async fn external_arr_cross_host_redirect_is_rejected() {
        let base_url =
            spawn_ipv4_arr_mock(vec![redirect_response("http://example.invalid/api")]).await;
        let client = ExternalArrClient::for_sonarr_v4(base_url.clone(), "fixture-key".into())
            .expect("valid localhost URL");

        let error = client
            .test_connection()
            .await
            .expect_err("redirect should not be followed")
            .to_string();

        assert!(
            error.contains(&format!(
                "external api call to {base_url}/api returned status 302"
            )),
            "{error}"
        );
    }

    #[tokio::test]
    async fn external_arr_localhost_transport_error_includes_effective_url_and_hint() {
        let port = unused_ipv4_port();
        let base_url = format!("http://localhost:{port}");
        let client = ExternalArrClient::for_sonarr_v4(base_url.clone(), "fixture-key".into())
            .expect("valid localhost URL");

        let error = client
            .test_connection()
            .await
            .expect_err("closed port should fail")
            .to_string();

        assert!(
            error.contains(&format!(
                "external api call to {base_url}/api via http://127.0.0.1:{port}/api failed"
            )),
            "{error}"
        );
        assert!(
            error.contains(&format!(
                "try http://127.0.0.1:{port} if Sonarr/Radarr only listen on IPv4"
            )),
            "{error}"
        );
    }

    #[test]
    fn the_reported_application_name_is_trimmed_and_ignores_ascii_case() {
        for name in ["Sonarr", " sonarr ", "SONARR"] {
            ExternalArrApiBucket::SonarrV4
                .validate_status(name, "4.0.17.2952")
                .expect("Sonarr");
        }
        let refused = |name: &str| {
            ExternalArrApiBucket::SonarrV4
                .validate_status(name, "4.0.17.2952")
                .expect_err("not Sonarr")
        };
        let empty = refused("  ");
        assert_eq!(
            ExternalImportReason::of(&empty),
            Some(ExternalImportReason::SourceApplicationMismatch)
        );
        assert!(
            empty
                .to_string()
                .contains("did not identify itself as Sonarr")
        );
        for name in ["Radarr", "Sonarr2", "Lidarr"] {
            let error = refused(name);
            assert_eq!(
                ExternalImportReason::of(&error),
                Some(ExternalImportReason::SourceApplicationMismatch)
            );
            assert!(
                error
                    .to_string()
                    .contains(&format!("responded as '{name}', not Sonarr"))
            );
        }
    }

    #[test]
    fn sonarr_v4_bucket_accepts_sonarr_v4_status() {
        ExternalArrApiBucket::SonarrV4
            .validate_status("Sonarr", "4.0.17.2952")
            .expect("supported version");
    }

    #[test]
    fn sonarr_v4_bucket_accepts_supported_api_prefixes() {
        ExternalArrApiBucket::SonarrV4
            .validate_api_prefix("v3")
            .expect("legacy Sonarr v4 api prefix should be supported");
        ExternalArrApiBucket::SonarrV4
            .validate_api_prefix("v5")
            .expect("newer Sonarr api prefix should be supported");
    }

    #[test]
    fn sonarr_v4_bucket_uses_legacy_settings_routes_before_v5() {
        assert_eq!(
            ExternalArrApiBucket::SonarrV4.naming_config_path("v4"),
            "config/naming"
        );
        assert_eq!(
            ExternalArrApiBucket::SonarrV4.media_management_config_path("v4"),
            "config/mediamanagement"
        );
    }

    #[test]
    fn sonarr_v4_bucket_uses_v5_settings_routes_for_v5_prefix() {
        assert_eq!(
            ExternalArrApiBucket::SonarrV4.naming_config_path("v5"),
            "settings/naming"
        );
        assert_eq!(
            ExternalArrApiBucket::SonarrV4.media_management_config_path("v5"),
            "settings/mediamanagement"
        );
    }

    #[test]
    fn radarr_v6_bucket_uses_v3_config_settings_routes() {
        assert_eq!(
            ExternalArrApiBucket::RadarrV6.naming_config_path("v3"),
            "config/naming"
        );
        assert_eq!(
            ExternalArrApiBucket::RadarrV6.media_management_config_path("v3"),
            "config/mediamanagement"
        );
    }

    #[test]
    fn sonarr_episode_list_path_uses_legacy_include_flag_before_v5() {
        assert_eq!(
            sonarr_episode_list_path(42, "v4"),
            "episode?seriesId=42&includeEpisodeFile=true"
        );
    }

    #[test]
    fn sonarr_episode_list_path_uses_v5_subresource_parameter() {
        assert_eq!(
            sonarr_episode_list_path(42, "v5"),
            "episode?seriesId=42&includeSubresources=EpisodeFile"
        );
    }

    #[test]
    fn radarr_v6_bucket_accepts_matching_major_version() {
        ExternalArrApiBucket::RadarrV6
            .validate_status("Radarr", "6.0.1.0")
            .expect("supported version");
    }

    #[test]
    fn map_download_client_type_recognizes_qbittorrent_variants() {
        assert_eq!(map_download_client_type("qBittorrent"), Some("qbittorrent"));
        assert_eq!(map_download_client_type("QBittorrent"), Some("qbittorrent"));
        assert_eq!(map_download_client_type("qbittorrent"), Some("qbittorrent"));
    }

    #[test]
    fn map_indexer_provider_type_maps_newznab_presets_to_generic_provider() {
        assert_eq!(map_indexer_provider_type("Newznab"), Some("newznab"));
        assert_eq!(map_indexer_provider_type("Newznab"), Some("newznab"));
    }

    #[test]
    fn map_indexer_provider_type_maps_torznab_to_generic_provider() {
        assert_eq!(map_indexer_provider_type("Torznab"), Some("torznab"));
    }

    #[test]
    fn map_indexer_provider_type_keeps_unknown_implementation_unsupported() {
        assert_eq!(map_indexer_provider_type("TorrentRss"), None);
    }

    #[test]
    fn should_skip_imported_indexer_skips_animetosho() {
        assert!(should_skip_imported_indexer(&ArrIndexer {
            id: 1,
            name: "AnimeTosho".into(),
            implementation: "Torznab".into(),
            fields: ProviderSettings::from([(
                "baseUrl".into(),
                ArrSettingValue::Text("https://feed.animetosho.org".into()),
            )]),
        }));
        assert!(should_skip_imported_indexer(&ArrIndexer {
            id: 2,
            name: "AnimeTosho".into(),
            implementation: "Newznab".into(),
            fields: ProviderSettings::from([(
                "baseUrl".into(),
                ArrSettingValue::Text("https://animetosho.org".into()),
            )]),
        }));
    }

    #[test]
    fn should_skip_imported_indexer_keeps_other_indexers() {
        assert!(!should_skip_imported_indexer(&ArrIndexer {
            id: 1,
            name: "NZBGeek".into(),
            implementation: "Newznab".into(),
            fields: ProviderSettings::from([(
                "baseUrl".into(),
                ArrSettingValue::Text("https://api.nzbgeek.info".into()),
            )]),
        }));
    }

    #[test]
    fn detects_prowlarr_proxy_indexer_and_preserves_reverse_proxy_path() {
        let detected = detect_prowlarr_proxy_indexer(&ArrIndexer {
            id: 1,
            name: "NZBGeek".into(),
            implementation: "Newznab".into(),
            fields: ProviderSettings::from([
                (
                    "baseUrl".into(),
                    ArrSettingValue::Text("https://media.example.test/prowlarr/12345/".into()),
                ),
                ("apiPath".into(), ArrSettingValue::Text("/api".into())),
                ("apiKey".into(), ArrSettingValue::Text("secret".into())),
            ]),
        })
        .expect("prowlarr proxy indexer");

        assert_eq!(detected.base_url, "https://media.example.test/prowlarr");
        assert_eq!(detected.api_key.as_deref(), Some("secret"));
        assert_eq!(detected.child_name, "NZBGeek");
    }

    #[test]
    fn detects_prowlarr_proxy_indexer_with_unbounded_numeric_id() {
        let detected = detect_prowlarr_proxy_indexer(&ArrIndexer {
            id: 1,
            name: "Large ID".into(),
            implementation: "Torznab".into(),
            fields: ProviderSettings::from([
                (
                    "baseUrl".into(),
                    ArrSettingValue::Text("http://prowlarr.local/123456".into()),
                ),
                ("apiPath".into(), ArrSettingValue::Text("/api/".into())),
            ]),
        })
        .expect("prowlarr proxy indexer");

        assert_eq!(detected.base_url, "http://prowlarr.local");
        assert_eq!(detected.api_key, None);
    }

    #[test]
    fn detects_linked_prowlarr_proxy_indexer_without_api_path() {
        let detected = detect_linked_prowlarr_proxy_indexer(
            &ArrIndexer {
                id: 1,
                name: "Torrent Child".into(),
                implementation: "Torznab".into(),
                fields: ProviderSettings::from([
                    (
                        "baseUrl".into(),
                        ArrSettingValue::Text("https://media.example.test/prowlarr/98765".into()),
                    ),
                    ("apiKey".into(), ArrSettingValue::Text("secret".into())),
                ]),
            },
            "https://media.example.test/prowlarr",
        )
        .expect("linked prowlarr proxy indexer");

        assert_eq!(detected.base_url, "https://media.example.test/prowlarr");
        assert_eq!(detected.api_key.as_deref(), Some("secret"));
        assert_eq!(detected.child_name, "Torrent Child");
    }

    #[test]
    fn ignores_non_prowlarr_shaped_arr_indexers() {
        assert!(
            detect_prowlarr_proxy_indexer(&ArrIndexer {
                id: 1,
                name: "Direct Newznab".into(),
                implementation: "Newznab".into(),
                fields: ProviderSettings::from([
                    (
                        "baseUrl".into(),
                        ArrSettingValue::Text("https://indexer.example/api".into()),
                    ),
                    ("apiPath".into(), ArrSettingValue::Text("/api".into())),
                ]),
            })
            .is_none()
        );
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod source_client_tests {
    use super::{
        ArrSettingValue, ExternalArrClient, ExternalImportReason, ExternalMaintainerrClient,
        MAINTAINERR_MAX_RESPONSE_BYTES, MaintainerrArrProfiles,
    };
    use serde_json::json;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    async fn mount_json(server: &MockServer, route: &str, body: serde_json::Value) {
        Mock::given(method("GET"))
            .and(path(route))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(server)
            .await;
    }

    async fn radarr_server(app_name: &str) -> MockServer {
        let server = MockServer::start().await;
        mount_json(&server, "/api", json!({"current": "v3"})).await;
        mount_json(
            &server,
            "/api/v3/system/status",
            json!({"appName": app_name, "version": "6.0.4.10291"}),
        )
        .await;
        server
    }

    fn radarr(server: &MockServer) -> ExternalArrClient {
        ExternalArrClient::for_radarr_v6(server.uri(), "synthetic-key".into()).expect("client")
    }

    /// `body` followed by enough whitespace to pass the inline-decode size,
    /// so the same records arrive in a body decoded on the blocking pool.
    fn past_inline_decode(body: &str) -> String {
        let mut padded = String::from(body);
        padded.push_str(&" ".repeat(super::INLINE_SOURCE_DECODE_MAX_BYTES + 1));
        padded
    }

    /// A small body decodes on the calling task and a large one on the
    /// blocking pool; the body is handed over, not copied.
    #[test]
    fn a_large_body_decodes_off_the_calling_thread() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let caller = std::thread::current().id();
        let thread_of = |len: usize| {
            let body = vec![0_u8; len];
            let address = body.as_ptr() as usize;
            runtime
                .block_on(super::read_source_body(body, len, move |body| {
                    Ok((
                        std::thread::current().id(),
                        body.as_ptr() as usize == address,
                    ))
                }))
                .expect("read")
        };
        let (small_thread, small_same) = thread_of(super::INLINE_SOURCE_DECODE_MAX_BYTES);
        assert_eq!(small_thread, caller);
        assert!(small_same);
        let (large_thread, large_same) = thread_of(super::INLINE_SOURCE_DECODE_MAX_BYTES + 1);
        assert_ne!(large_thread, caller);
        assert!(large_same, "the body moves into the blocking task");
    }

    #[tokio::test]
    async fn small_and_large_movie_lists_read_alike() {
        let body = format!(
            "[{},{},{}]",
            super::source_json_limit_tests::radarr_movie(1),
            super::source_json_limit_tests::radarr_movie(2),
            super::source_json_limit_tests::radarr_movie(3)
        );
        let read = |body: String| async move {
            let server = radarr_server("Radarr").await;
            Mock::given(method("GET"))
                .and(path("/api/v3/movie"))
                .respond_with(ResponseTemplate::new(200).set_body_string(body))
                .mount(&server)
                .await;
            format!("{:?}", radarr(&server).list_movies().await.expect("movies"))
        };
        let small = read(body.clone()).await;
        assert!(small.contains("tt0000003"));
        assert_eq!(read(past_inline_decode(&body)).await, small);
    }

    #[tokio::test]
    async fn small_and_large_maintainerr_bodies_read_alike() {
        let groups = r#"[{"id": 3, "name": "Synthetic group", "rules": [], "collection": {"radarrSettingsId": 2}}]"#;
        let profiles = r#"[{"id": 4, "name": "Synthetic Profile"}]"#;
        let read = |groups: String, profiles: String| async move {
            let server = maintainerr_server("").await;
            for (route, body) in [
                ("/api/rules", groups),
                ("/api/servarr/radarr/2/profiles", profiles),
            ] {
                Mock::given(method("GET"))
                    .and(path(route))
                    .respond_with(ResponseTemplate::new(200).set_body_string(body))
                    .mount(&server)
                    .await;
            }
            let client = ExternalMaintainerrClient::new(server.uri()).expect("client");
            let groups = client.list_rule_groups().await.expect("groups");
            let profiles = client.radarr_profiles(2).await.expect("profiles");
            (groups.len(), groups.radarr_settings_ids().clone(), profiles)
        };
        let small = read(groups.into(), profiles.into()).await;
        assert_eq!(small.0, 1);
        assert_eq!(
            small.2,
            MaintainerrArrProfiles::from_body(profiles).expect("valid JSON")
        );
        assert_eq!(
            read(past_inline_decode(groups), past_inline_decode(profiles)).await,
            small
        );
    }

    fn unreachable_url() -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        drop(listener);
        format!("http://127.0.0.1:{port}")
    }

    #[tokio::test]
    async fn arr_reads_custom_formats_and_profile_scores() {
        let server = radarr_server("Radarr").await;
        Mock::given(method("GET"))
            .and(path("/api/v3/customformat"))
            .and(header("X-Api-Key", "synthetic-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": 4, "name": "Synthetic Format", "specifications": [{"implementation": "ReleaseTitleSpecification"}]}
            ])))
            .mount(&server)
            .await;
        mount_json(
            &server,
            "/api/v3/qualityprofile",
            json!([{
                "id": 1, "name": "Synthetic Profile",
                "formatItems": [{"format": 4, "name": "Synthetic Format", "score": 25}, {"name": "no id"}]
            }]),
        )
        .await;
        let client = radarr(&server);
        let formats = client.list_custom_formats().await.expect("formats");
        assert_eq!(formats.len(), 1);
        assert_eq!(formats[0].id(), Some(4));
        assert_eq!(formats[0].name(), Some("Synthetic Format"));
        let profiles = client
            .list_quality_profile_format_scores()
            .await
            .expect("profiles");
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].name, "Synthetic Profile");
        assert_eq!(profiles[0].format_items.len(), 1);
        assert_eq!(profiles[0].format_items[0].format, 4);
        assert_eq!(profiles[0].format_items[0].score, 25);
        // The existing profile read keeps working beside the new one.
        assert_eq!(
            client.list_quality_profiles().await.expect("legacy").len(),
            1
        );
    }

    #[tokio::test]
    async fn arr_failures_carry_reason_codes_and_keep_their_sentences() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let error = radarr(&server).test_connection().await.expect_err("401");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceUnauthorized)
        );
        assert!(error.to_string().contains("invalid API key"));

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html>login</html>"))
            .mount(&server)
            .await;
        let error = radarr(&server).test_connection().await.expect_err("html");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceUnexpectedResponse)
        );
        assert!(error.to_string().contains("returned non-json"));

        let server = radarr_server("Sonarr").await;
        let error = radarr(&server)
            .test_connection()
            .await
            .expect_err("wrong app");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceApplicationMismatch)
        );

        let server = radarr_server("Radarr").await;
        let error = radarr(&server)
            .list_custom_formats()
            .await
            .expect_err("404");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceEndpointMissing)
        );
        assert!(error.to_string().contains("returned status 404"));

        let server = radarr_server("Radarr").await;
        mount_json(&server, "/api/v3/customformat", json!({"not": "an array"})).await;
        let error = radarr(&server)
            .list_custom_formats()
            .await
            .expect_err("shape");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceUnexpectedResponse)
        );

        let client = ExternalArrClient::for_sonarr_v4(unreachable_url(), "synthetic-key".into())
            .expect("client");
        let error = client.test_connection().await.expect_err("refused");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceUnreachable)
        );
    }

    #[tokio::test]
    async fn arr_source_client_with_a_size_cap_refuses_an_oversized_body() {
        let server = radarr_server("Radarr").await;
        let oversized = format!(
            "[\"{}\"]",
            "x".repeat(super::RULE_IMPORT_ARR_MAX_RESPONSE_BYTES)
        );
        Mock::given(method("GET"))
            .and(path("/api/v3/customformat"))
            .respond_with(ResponseTemplate::new(200).set_body_string(oversized))
            .mount(&server)
            .await;
        let error = radarr(&server)
            .with_max_response_bytes(super::RULE_IMPORT_ARR_MAX_RESPONSE_BYTES)
            .list_custom_formats()
            .await
            .expect_err("too large");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceResponseTooLarge)
        );
        // Without a cap, as the import wizard reads, the same body is read whole.
        assert_eq!(
            radarr(&server)
                .list_custom_formats()
                .await
                .expect("uncapped")
                .len(),
            1
        );
    }

    async fn maintainerr_server(prefix: &str) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("{prefix}/api/settings/version")))
            .respond_with(ResponseTemplate::new(200).set_body_string("2.19.0"))
            .mount(&server)
            .await;
        server
    }

    #[tokio::test]
    async fn maintainerr_reads_every_endpoint_under_a_base_path_without_credentials() {
        let server = maintainerr_server("/maintainerr").await;
        let groups = json!([{"id": 3, "name": "Synthetic group", "rules": [], "collection": {"radarrSettingsId": 2}}]);
        mount_json(&server, "/maintainerr/api/rules", groups.clone()).await;
        mount_json(
            &server,
            "/maintainerr/api/rules/constants",
            json!({"applications": []}),
        )
        .await;
        mount_json(
            &server,
            "/maintainerr/api/servarr/radarr/2/profiles",
            json!([{"id": 1, "name": "Any"}]),
        )
        .await;
        mount_json(
            &server,
            "/maintainerr/api/servarr/sonarr/5/profiles",
            json!([{"id": 7, "name": "HD"}]),
        )
        .await;
        let client = ExternalMaintainerrClient::new(format!("{}/maintainerr/", server.uri()))
            .expect("client");
        assert_eq!(client.test_connection().await.expect("version"), "2.19.0");
        let read = client.list_rule_groups().await.expect("groups");
        assert_eq!(read.len(), 1);
        assert_eq!(
            read.radarr_settings_ids()
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![2]
        );
        assert!(read.sonarr_settings_ids().is_empty());
        assert!(
            client
                .rule_constants()
                .await
                .expect("constants")
                .is_usable()
        );
        let profiles = |body: &str| MaintainerrArrProfiles::from_body(body).expect("valid JSON");
        assert_eq!(
            client.radarr_profiles(2).await.expect("radarr"),
            profiles(r#"[{"id": 1, "name": "Any"}]"#)
        );
        assert_eq!(
            client.sonarr_profiles(5).await.expect("sonarr"),
            profiles(r#"[{"id": 7, "name": "HD"}]"#)
        );
        for request in server.received_requests().await.expect("requests") {
            assert!(!request.headers.contains_key("x-api-key"));
            assert!(!request.headers.contains_key("authorization"));
        }
    }

    #[tokio::test]
    async fn a_download_client_detail_that_is_not_an_object_has_no_fields() {
        let list = json!([{
            "id": 1, "name": "Synthetic Client", "implementation": "Sabnzbd",
            "fields": [{"name": "host", "value": "list-host"}]
        }]);
        for (detail, expected) in [
            (r#"[1]"#, Vec::<(&str, ArrSettingValue)>::new()),
            ("null", Vec::new()),
            (r#"{"fields": "none"}"#, Vec::new()),
            // Unreadable JSON falls back to the list's own fields.
            (
                "not json",
                vec![("host", ArrSettingValue::Text("list-host".into()))],
            ),
            (
                r#"{"fields": [{"name": "host", "value": "first-host"},
                               {"name": "apiKey", "value": null},
                               {"name": "port"},
                               {"name": "host", "value": "last-host"}]}"#,
                vec![
                    ("apiKey", ArrSettingValue::Null),
                    ("host", ArrSettingValue::Text("last-host".into())),
                ],
            ),
        ] {
            let server = radarr_server("Radarr").await;
            mount_json(&server, "/api/v3/downloadclient", list.clone()).await;
            Mock::given(method("GET"))
                .and(path("/api/v3/downloadclient/1"))
                .respond_with(ResponseTemplate::new(200).set_body_string(detail))
                .mount(&server)
                .await;
            let clients = radarr(&server)
                .list_download_clients()
                .await
                .expect("clients");
            assert_eq!(clients.len(), 1);
            let mut fields = clients[0]
                .fields
                .iter()
                .map(|(name, value)| (name, value.clone()))
                .collect::<Vec<_>>();
            fields.sort_by(|a, b| a.0.cmp(b.0));
            assert_eq!(fields, expected, "{detail}");
        }
    }

    #[tokio::test]
    async fn maintainerr_answers_of_the_wrong_shape_read_until_translation_refuses_them() {
        let server = maintainerr_server("").await;
        mount_json(&server, "/api/rules", json!({"id": 1})).await;
        mount_json(&server, "/api/rules/constants", json!([1])).await;
        mount_json(
            &server,
            "/api/servarr/radarr/1/profiles",
            json!({"not": "a list"}),
        )
        .await;
        let client = ExternalMaintainerrClient::new(server.uri()).expect("client");
        let error = client.list_rule_groups().await.expect_err("not a list");
        assert_eq!(
            ExternalImportReason::of(&error),
            Some(ExternalImportReason::SourceUnexpectedResponse)
        );
        assert!(
            error
                .to_string()
                .contains("rules response was not an array")
        );
        assert!(
            !client
                .rule_constants()
                .await
                .expect("valid JSON reads")
                .is_usable()
        );
        assert_eq!(
            client.radarr_profiles(1).await.expect("valid JSON reads"),
            MaintainerrArrProfiles::from_body("{}").expect("valid JSON")
        );
    }

    #[tokio::test]
    async fn maintainerr_accepts_a_json_quoted_version() {
        let server = MockServer::start().await;
        mount_json(&server, "/api/settings/version", json!("2.20.1-beta.1")).await;
        let client = ExternalMaintainerrClient::new(server.uri()).expect("client");
        assert_eq!(
            client.test_connection().await.expect("version"),
            "2.20.1-beta.1"
        );
    }

    #[tokio::test]
    async fn maintainerr_failures_carry_reason_codes() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/settings/version"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("<!doctype html><title>Other app</title>"),
            )
            .mount(&server)
            .await;
        let client = ExternalMaintainerrClient::new(server.uri()).expect("client");
        assert_eq!(
            client
                .test_connection()
                .await
                .expect_err("wrong app")
                .reason()
                .and_then(ExternalImportReason::parse),
            Some(ExternalImportReason::SourceApplicationMismatch)
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let client = ExternalMaintainerrClient::new(server.uri()).expect("client");
        assert_eq!(
            client
                .test_connection()
                .await
                .expect_err("401")
                .reason()
                .and_then(ExternalImportReason::parse),
            Some(ExternalImportReason::SourceUnauthorized)
        );

        let server = maintainerr_server("").await;
        Mock::given(method("GET"))
            .and(path("/api/rules"))
            .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
            .mount(&server)
            .await;
        let client = ExternalMaintainerrClient::new(server.uri()).expect("client");
        assert_eq!(
            client
                .list_rule_groups()
                .await
                .expect_err("non-json")
                .reason()
                .and_then(ExternalImportReason::parse),
            Some(ExternalImportReason::SourceUnexpectedResponse)
        );
        assert_eq!(
            client
                .rule_constants()
                .await
                .expect_err("not served")
                .reason()
                .and_then(ExternalImportReason::parse),
            Some(ExternalImportReason::SourceEndpointMissing)
        );

        let server = maintainerr_server("").await;
        Mock::given(method("GET"))
            .and(path("/api/rules/constants"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("x".repeat(MAINTAINERR_MAX_RESPONSE_BYTES + 1)),
            )
            .mount(&server)
            .await;
        let client = ExternalMaintainerrClient::new(server.uri()).expect("client");
        assert_eq!(
            client
                .rule_constants()
                .await
                .expect_err("too large")
                .reason()
                .and_then(ExternalImportReason::parse),
            Some(ExternalImportReason::SourceResponseTooLarge)
        );

        let client = ExternalMaintainerrClient::new(unreachable_url()).expect("client");
        assert_eq!(
            client
                .test_connection()
                .await
                .expect_err("refused")
                .reason()
                .and_then(ExternalImportReason::parse),
            Some(ExternalImportReason::SourceUnreachable)
        );
    }
}
