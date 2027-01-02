use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::path::{Component, Path};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::native_download_client_http_client;
use async_trait::async_trait;
use futures_util::StreamExt;
use scryer_application::disk::{Disk, EntryKind, Open};
use scryer_application::grabbed_file_names::{
    GrabbedFileName, long_file_names_from_nzb, long_file_names_from_torrent,
};
use scryer_application::{
    AppError, AppResult, ArtifactBytes, DownloadClient, DownloadClientAddRequest,
    DownloadClientCategorySnapshotStore, DownloadClientConfigRepository,
    DownloadClientFeedbackScope, DownloadClientListing, DownloadClientPluginProvider,
    DownloadClientRemotePathMapping, DownloadClientSnapshotOutcome, DownloadClientStatus,
    DownloadClientStatusRepository, DownloadGrabResult, DownloadSourceKind, DownloadSubmitRefusal,
    IndexerArtifactResolutionRequest, IndexerArtifactResolver, IndexerConfigRepository,
    PersistedSeedGoals, PreparedIndexerArtifact, ProxyConfigRepository, ResolvedDownloadArtifact,
    ResolvedSeedGoals, SeedGoalRequest, SeedGoalResolver, SeedingProfileRepository,
    SettingsRepository, StagedNzbRef, StagedNzbStore, accepted_inputs_for_client,
    apply_remote_path_mappings_to_completed_download, apply_remote_path_mappings_to_status,
    extract_magnet_info_hash, is_valid_magnet_uri, normalize_torrent_info_hash,
    parse_download_client_remote_path_mappings,
};
use scryer_domain::{DownloadClientConfig, DownloadQueueItem, MediaFacet, ProxyConfig};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use tracing::{debug, info, warn};

use super::http::HttpDownloadClient;
use super::nzbget::NzbgetDownloadClient;
use super::sabnzbd::SabnzbdDownloadClient;
use super::weaver::WeaverDownloadClient;
use super::{
    parse_download_client_config_json, read_config_string, resolve_download_client_base_url,
};

const DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY: &str = "download_client.routing";
const LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY: &str = "nzbget.client_routing";
const DOWNLOAD_CLIENT_FEEDBACK_TIMEOUT_SECS_ENV: &str =
    "SCRYER_DOWNLOAD_CLIENT_FEEDBACK_TIMEOUT_SECS";
const DOWNLOAD_CLIENT_FEEDBACK_POLL_CONCURRENCY: usize = 4;

pub fn download_client_feedback_timeout() -> Duration {
    static CACHED: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *CACHED.get_or_init(|| {
        let raw = std::env::var(DOWNLOAD_CLIENT_FEEDBACK_TIMEOUT_SECS_ENV).ok();
        parse_download_client_feedback_timeout(
            raw.as_deref(),
            scryer_outbound_http::DEFAULT_DOWNLOAD_CLIENT_FEEDBACK_TIMEOUT,
        )
    })
}

/// Read a staged NZB back out of its zstd frame, for handing to a browser.
pub(super) async fn read_staged_nzb_bytes(staged_nzb: &StagedNzbRef) -> AppResult<Vec<u8>> {
    let input = Disk::process()
        .open(&staged_nzb.compressed_path, Open::read())
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to open staged nzb {}: {}",
                staged_nzb.compressed_path.display(),
                error.words()
            ))
        })?;
    // A record without a size is held to what staging accepts for one NZB.
    let limit = match staged_nzb.raw_size_bytes {
        0 => crate::indexers::artifact_staging::MAX_NZB_BYTES,
        recorded => recorded,
    };
    let decoder =
        async_compression::tokio::bufread::ZstdDecoder::new(tokio::io::BufReader::new(input));
    let mut decoder = tokio::io::AsyncReadExt::take(decoder, limit.saturating_add(1));
    // The recorded size saves regrowing; it does not get to reserve more than an
    // NZB can take.
    let expected = staged_nzb
        .raw_size_bytes
        .min(crate::indexers::artifact_staging::MAX_NZB_BYTES);
    let mut bytes = Vec::with_capacity(usize::try_from(expected).unwrap_or(0));
    tokio::io::AsyncReadExt::read_to_end(&mut decoder, &mut bytes)
        .await
        .map_err(|error| {
            AppError::Repository(format!("staged nzb decompression failed: {error}"))
        })?;
    if bytes.len() as u64 > limit {
        return Err(AppError::Repository(format!(
            "staged nzb {} decompresses to more than {limit} bytes",
            staged_nzb.id
        )));
    }
    Ok(bytes)
}

/// The long file names the NZB or torrent this request hands off carries.
///
/// Never fatal: a staged NZB that cannot be read back, or an artifact that does
/// not parse, leaves the grab with no names, which only means a cut name later
/// stays as the client wrote it.
async fn grabbed_long_file_names(request: &DownloadClientAddRequest) -> Vec<GrabbedFileName> {
    enum Artifact {
        Nzb(ArtifactBytes),
        Torrent(ArtifactBytes),
    }
    let artifact = match request.resolved_download_artifact.as_ref() {
        Some(ResolvedDownloadArtifact::Nzb { bytes, .. }) => Artifact::Nzb(bytes.clone()),
        Some(ResolvedDownloadArtifact::TorrentFile { bytes, .. }) => {
            Artifact::Torrent(bytes.clone())
        }
        _ => match request.staged_nzb.as_ref() {
            Some(staged_nzb) => match read_staged_nzb_bytes(staged_nzb).await {
                Ok(bytes) => Artifact::Nzb(bytes.into()),
                Err(error) => {
                    debug!(error = %error, "could not read the staged nzb for its file names");
                    return Vec::new();
                }
            },
            None => return Vec::new(),
        },
    };
    tokio::task::spawn_blocking(move || match artifact {
        Artifact::Nzb(bytes) => long_file_names_from_nzb(&bytes),
        Artifact::Torrent(bytes) => long_file_names_from_torrent(&bytes),
    })
    .await
    .unwrap_or_default()
}

fn parse_download_client_feedback_timeout(raw: Option<&str>, default: Duration) -> Duration {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .map(Duration::from_secs)
        .unwrap_or(default)
}

fn download_feedback_timeout_message(timeout: Duration) -> String {
    let elapsed = if timeout.subsec_nanos() == 0 {
        format!("{}s", timeout.as_secs())
    } else {
        format!("{}ms", timeout.as_millis())
    };
    format!("download feedback timed out after {elapsed}; queue status is temporarily unavailable")
}

fn hexadecimal_v1_magnet_info_hash(uri: &str) -> Option<String> {
    extract_magnet_info_hash(uri)
        .and_then(|hash| normalize_torrent_info_hash(Some(&hash)))
        .filter(|hash| hash.len() == 40)
}

fn resolved_magnet_info_hash_hint(info_hash_hint: Option<String>, uri: &str) -> Option<String> {
    hexadecimal_v1_magnet_info_hash(uri)
        .or(info_hash_hint)
        .or_else(|| extract_magnet_info_hash(uri))
}

fn resolved_v1_info_hash(request: &DownloadClientAddRequest) -> Option<String> {
    let info_hash_hint = match request.resolved_download_artifact.as_ref()? {
        ResolvedDownloadArtifact::Magnet { info_hash_hint, .. }
        | ResolvedDownloadArtifact::TorrentFile { info_hash_hint, .. } => info_hash_hint.as_deref(),
        ResolvedDownloadArtifact::Nzb { .. } => return None,
    };
    normalize_torrent_info_hash(info_hash_hint).filter(|hash| hash.len() == 40)
}

const DOWNLOAD_CLIENT_FEEDBACK_BACKOFF_INITIAL_SECS: u64 = 15;
const DOWNLOAD_CLIENT_FEEDBACK_BACKOFF_MAX_SECS: u64 = 120;

const DOWNLOAD_CLIENT_REFRESH_TOTAL: &str = "scryer_download_client_refresh_total";
const DOWNLOAD_CLIENT_REFRESH_DURATION_SECONDS: &str =
    "scryer_download_client_refresh_duration_seconds";
const DOWNLOAD_CLIENT_UP: &str = "scryer_download_client_up";

/// Registers HELP/UNIT metadata for the per-download-client feedback families.
///
/// Public because the binary's metrics setup calls it once at startup, before
/// the first poll, so a fleet with no configured clients still scrapes as a
/// self-describing surface.
pub fn describe_download_client_router_metrics() {
    metrics::describe_counter!(
        DOWNLOAD_CLIENT_REFRESH_TOTAL,
        "Download-client feedback reads performed by the queue poller, by client, client type, \
         read kind (`queue`, `recent_activity`) and result (`success`, `error`)."
    );
    metrics::describe_histogram!(
        DOWNLOAD_CLIENT_REFRESH_DURATION_SECONDS,
        metrics::Unit::Seconds,
        "Wall time of one download-client feedback read, by client, client type and read kind."
    );
    metrics::describe_gauge!(
        DOWNLOAD_CLIENT_UP,
        "1 when the client answered its queue read on the last poll cycle, 0 when it failed. \
         Clients skipped by feedback backoff are not republished."
    );
}

/// The bounded label pair every per-client family carries.
///
/// `client` is the operator-facing configured name (falling back to the type
/// when a config was saved without one) and `client_type` is lowercased, so
/// cardinality is the size of the configured fleet — never an item id, path or
/// error string.
fn download_client_metric_labels(config: &DownloadClientConfig) -> (String, String) {
    let client_type = config.client_type.trim().to_ascii_lowercase();
    let name = config.name.trim();
    let client = if name.is_empty() {
        client_type.clone()
    } else {
        name.to_string()
    };
    (client, client_type)
}

/// Emits the outcome and the duration of one download-client feedback read.
///
/// Called from both the success and the failure arm so the label set is built
/// in exactly one place: a per-client read that fails still has a duration
/// worth seeing (that is what a timeout looks like).
fn record_client_read_metrics(
    config: &DownloadClientConfig,
    kind: DownloadFeedbackReadKind,
    elapsed: Duration,
    ok: bool,
) {
    let (client, client_type) = download_client_metric_labels(config);
    let kind_label = PrioritizedDownloadClientRouter::feedback_read_kind_label(kind);
    metrics::counter!(
        DOWNLOAD_CLIENT_REFRESH_TOTAL,
        "client" => client.clone(),
        "client_type" => client_type.clone(),
        "kind" => kind_label,
        "result" => if ok { "success" } else { "error" },
    )
    .increment(1);
    metrics::histogram!(
        DOWNLOAD_CLIENT_REFRESH_DURATION_SECONDS,
        "client" => client,
        "client_type" => client_type,
        "kind" => kind_label,
    )
    .record(elapsed.as_secs_f64());
}

/// Publishes the per-client up/down gauge for one poll cycle.
///
/// Takes the already-built labels rather than the config so the queue loop can
/// remember one small pair per client instead of cloning a whole config.
fn record_client_up(labels: (String, String), up: bool) {
    let (client, client_type) = labels;
    metrics::gauge!(
        DOWNLOAD_CLIENT_UP,
        "client" => client,
        "client_type" => client_type,
    )
    .set(if up { 1.0 } else { 0.0 });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DownloadFeedbackReadKind {
    Queue,
    TitleQueue,
    History,
    RecentActivity,
    TitleRecentActivity,
    RecentCompletedDownloads,
}

type FeedbackReadBackoffKey = (
    String,
    DownloadFeedbackReadKind,
    chrono::DateTime<chrono::Utc>,
);

#[derive(Clone, Copy, Debug)]
struct FeedbackReadBackoffState {
    consecutive_failures: u32,
    blocked_until: Instant,
}

fn download_client_remote_path_mappings(
    config: &DownloadClientConfig,
) -> Option<Vec<DownloadClientRemotePathMapping>> {
    match parse_download_client_remote_path_mappings(&config.config_json) {
        Ok(mappings) => Some(mappings),
        Err(error) => {
            warn!(
                client_id = %config.id,
                client = %config.name,
                error = %error,
                "failed to parse remote path mappings for download client"
            );
            None
        }
    }
}

/// Whether a completed row of this client may name the parent of its release
/// folder, so the release folder is looked for on disk. TorBox reports the
/// engine's own job folder, so probing for it decides nothing. Weaver reports
/// each NZB job's own folder, and lists a torrent's files.
fn completed_import_dir_may_be_parent(client_type: &str) -> bool {
    client_type != super::torbox::client::CLIENT_TYPE && client_type != "weaver"
}

fn normalize_completed_download_import_dir(item: &mut scryer_domain::CompletedDownload) {
    let reported_dir = Path::new(item.dest_dir.trim());
    // An empty path would join to a relative one. Any other reported path
    // that is not a directory fails the one probe of the release directory.
    if reported_dir.as_os_str().is_empty() {
        return;
    }

    let name = item.name.trim();
    if name.is_empty() || name.contains(['/', '\\']) {
        return;
    }
    let mut components = Path::new(name).components();
    let Some(Component::Normal(child_name)) = components.next() else {
        return;
    };
    if components.next().is_some() || reported_dir.file_name() == Some(child_name) {
        return;
    }

    let release_dir = reported_dir.join(child_name);
    if Disk::process().follow_blocking(&release_dir).kind() != Some(EntryKind::Directory) {
        return;
    }

    tracing::debug!(
        client_id = %item.client_id,
        client_type = %item.client_type,
        reported_dir = %reported_dir.display(),
        release_dir = %release_dir.display(),
        "resolved completed download release directory from client-reported parent"
    );
    item.dest_dir = release_dir.to_string_lossy().into_owned();
    item.content = scryer_domain::DownloadContent::Own;
}

#[derive(Clone)]
pub struct PrioritizedDownloadClientRouter {
    download_client_configs: Arc<dyn DownloadClientConfigRepository>,
    indexer_configs: Option<Arc<dyn IndexerConfigRepository>>,
    proxy_configs: Option<Arc<dyn ProxyConfigRepository>>,
    /// Resolves release artifacts at the indexer boundary for browser
    /// downloads (D17). The submit path never fetches here: callers resolve
    /// before routing and the router refuses unresolved URLs.
    indexer_artifact_resolver: Option<Arc<dyn IndexerArtifactResolver>>,
    settings: Arc<dyn SettingsRepository>,
    staged_nzb_store: Arc<dyn StagedNzbStore>,
    staged_nzb_pipeline_limit: Arc<Semaphore>,
    plugin_provider: Option<Arc<dyn DownloadClientPluginProvider>>,
    /// Seeding-profile catalog for grab-time goal resolution. `None` leaves
    /// every grab without goals, i.e. today's behavior.
    seeding_profiles: Option<Arc<dyn SeedingProfileRepository>>,
    feedback_read_timeout: Duration,
    category_snapshot_store: DownloadClientCategorySnapshotStore,
    feedback_read_backoff: Arc<Mutex<HashMap<FeedbackReadBackoffKey, FeedbackReadBackoffState>>>,
    /// Durable per-client failure record. `None` routes without it, which is
    /// the pre-status behaviour.
    download_client_status: Option<Arc<dyn DownloadClientStatusRepository>>,
    weaver: super::weaver::WeaverShared,
    /// The output folders each client last gave, one entry per client.
    known_output_folders: Arc<Mutex<HashMap<String, Arc<[String]>>>>,
}

#[derive(Clone)]
struct FeedbackTimeoutDownloadClient {
    inner: Arc<dyn DownloadClient>,
    read_timeout: Duration,
}

impl FeedbackTimeoutDownloadClient {
    fn new(inner: Arc<dyn DownloadClient>, read_timeout: Duration) -> Self {
        Self {
            inner,
            read_timeout,
        }
    }

    async fn run_feedback_read<T, F>(&self, future: F) -> AppResult<T>
    where
        F: Future<Output = AppResult<T>> + Send,
        T: Send,
    {
        timeout(self.read_timeout, future).await.map_err(|_| {
            AppError::DownloadFeedbackTimeout(download_feedback_timeout_message(self.read_timeout))
        })?
    }
}

#[async_trait]
impl DownloadClient for FeedbackTimeoutDownloadClient {
    async fn discover_categories(&self, client_id: &str) -> AppResult<Option<Vec<String>>> {
        self.run_feedback_read(self.inner.discover_categories(client_id))
            .await
    }

    async fn observe_download(
        &self,
        locator: &scryer_application::ClientJobLocator,
        offset: usize,
    ) -> AppResult<scryer_application::DownloadClientObservation> {
        self.run_feedback_read(self.inner.observe_download(locator, offset))
            .await
    }

    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        self.inner.submit_download(request).await
    }

    async fn torrent_refusal(&self) -> Option<AppError> {
        self.inner.torrent_refusal().await
    }

    async fn submit_to_download_queue(
        &self,
        title: &scryer_domain::Title,
        source_hint: Option<String>,
        source_kind: Option<DownloadSourceKind>,
        source_title: Option<String>,
        source_password: Option<String>,
        category: Option<String>,
    ) -> AppResult<DownloadGrabResult> {
        self.inner
            .submit_to_download_queue(
                title,
                source_hint,
                source_kind,
                source_title,
                source_password,
                category,
            )
            .await
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_queue()).await
    }

    async fn list_queue_with_read_report(&self) -> AppResult<DownloadClientListing> {
        self.run_feedback_read(self.inner.list_queue_with_read_report())
            .await
    }

    async fn list_queue_with_feedback_scope(
        &self,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_queue_with_feedback_scope(scope))
            .await
    }

    async fn list_queue_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_queue_for_title(title_id))
            .await
    }

    async fn list_queue_for_title_with_feedback_scope(
        &self,
        title_id: &str,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(
            self.inner
                .list_queue_for_title_with_feedback_scope(title_id, scope),
        )
        .await
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_history()).await
    }

    async fn list_history_with_read_report(&self) -> AppResult<DownloadClientListing> {
        self.run_feedback_read(self.inner.list_history_with_read_report())
            .await
    }

    async fn list_history_with_feedback_scope(
        &self,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_history_with_feedback_scope(scope))
            .await
    }

    async fn list_history_page(
        &self,
        offset: usize,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_history_page(offset, limit))
            .await
    }

    async fn list_history_page_with_feedback_scope(
        &self,
        offset: usize,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(
            self.inner
                .list_history_page_with_feedback_scope(offset, limit, scope),
        )
        .await
    }

    async fn list_recent_activity(&self, limit: usize) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_recent_activity(limit))
            .await
    }

    async fn list_recent_activity_with_feedback_scope(
        &self,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(
            self.inner
                .list_recent_activity_with_feedback_scope(limit, scope),
        )
        .await
    }

    async fn list_recent_activity_with_completed_with_feedback_scope(
        &self,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<(
        Vec<DownloadQueueItem>,
        Option<Vec<scryer_domain::CompletedDownload>>,
    )> {
        self.run_feedback_read(
            self.inner
                .list_recent_activity_with_completed_with_feedback_scope(limit, scope),
        )
        .await
    }

    async fn list_recent_activity_for_title(
        &self,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(self.inner.list_recent_activity_for_title(title_id, limit))
            .await
    }

    async fn list_recent_activity_for_title_with_feedback_scope(
        &self,
        title_id: &str,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(
            self.inner
                .list_recent_activity_for_title_with_feedback_scope(title_id, limit, scope),
        )
        .await
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.run_feedback_read(self.inner.list_completed_downloads())
            .await
    }

    async fn list_completed_downloads_with_feedback_scope(
        &self,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.run_feedback_read(
            self.inner
                .list_completed_downloads_with_feedback_scope(scope),
        )
        .await
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.run_feedback_read(self.inner.list_recent_completed_downloads(limit))
            .await
    }

    async fn list_recent_completed_downloads_with_feedback_scope(
        &self,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.run_feedback_read(
            self.inner
                .list_recent_completed_downloads_with_feedback_scope(limit, scope),
        )
        .await
    }

    async fn list_queue_excluding_client_types(
        &self,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(
            self.inner
                .list_queue_excluding_client_types(excluded_client_types),
        )
        .await
    }

    async fn list_snapshot_outcome_excluding_client_types(
        &self,
        recent_activity_limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<DownloadClientSnapshotOutcome> {
        self.run_feedback_read(self.inner.list_snapshot_outcome_excluding_client_types(
            recent_activity_limit,
            excluded_client_types,
        ))
        .await
    }

    async fn list_recent_activity_excluding_client_types(
        &self,
        limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.run_feedback_read(
            self.inner
                .list_recent_activity_excluding_client_types(limit, excluded_client_types),
        )
        .await
    }

    async fn list_recent_completed_downloads_excluding_client_types(
        &self,
        limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.run_feedback_read(
            self.inner
                .list_recent_completed_downloads_excluding_client_types(
                    limit,
                    excluded_client_types,
                ),
        )
        .await
    }

    async fn list_recent_completed_downloads_for_client_scope(
        &self,
        limit: usize,
        client_ids: &[String],
        client_types: &[String],
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.run_feedback_read(self.inner.list_recent_completed_downloads_for_client_scope(
            limit,
            client_ids,
            client_types,
            excluded_client_types,
        ))
        .await
    }

    async fn get_cleanup_payload_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<scryer_application::DownloadCleanupPayload>> {
        self.run_feedback_read(self.inner.get_cleanup_payload_for_source(
            client_id,
            client_type,
            download_client_item_id,
        ))
        .await
    }

    async fn get_completed_download_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<scryer_domain::CompletedDownload>> {
        self.run_feedback_read(self.inner.get_completed_download_for_source(
            client_id,
            client_type,
            download_client_item_id,
        ))
        .await
    }

    async fn posted_file_names_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Vec<scryer_domain::PostedFileName>> {
        self.run_feedback_read(self.inner.posted_file_names_for_source(
            client_id,
            client_type,
            download_client_item_id,
        ))
        .await
    }

    async fn completed_download_content(
        &self,
        completed: &scryer_domain::CompletedDownload,
        folders: &scryer_application::ClientOutputFolders,
    ) -> AppResult<scryer_domain::DownloadContent> {
        self.run_feedback_read(self.inner.completed_download_content(completed, folders))
            .await
    }

    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        self.inner.pause_queue_item(id).await
    }

    async fn pause_queue_item_for_client(&self, client_id: &str, id: &str) -> AppResult<()> {
        self.inner.pause_queue_item_for_client(client_id, id).await
    }

    async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
        self.inner.resume_queue_item(id).await
    }

    async fn resume_queue_item_for_client(&self, client_id: &str, id: &str) -> AppResult<()> {
        self.inner.resume_queue_item_for_client(client_id, id).await
    }

    async fn retry_failed_job(
        &self,
        id: &str,
        password: &str,
    ) -> AppResult<scryer_application::DownloadClientRetryOutcome> {
        self.inner.retry_failed_job(id, password).await
    }

    async fn retry_failed_job_for_client(
        &self,
        client_id: &str,
        id: &str,
        password: &str,
    ) -> AppResult<scryer_application::DownloadClientRetryOutcome> {
        self.inner
            .retry_failed_job_for_client(client_id, id, password)
            .await
    }

    async fn delete_queue_item(
        &self,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        self.inner
            .delete_queue_item(id, is_history, remove_data)
            .await
    }

    async fn delete_queue_item_for_client_id(
        &self,
        client_id: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        self.inner
            .delete_queue_item_for_client_id(client_id, id, is_history, remove_data)
            .await
    }

    async fn delete_queue_item_for_client(
        &self,
        client_type: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        self.inner
            .delete_queue_item_for_client(client_type, id, is_history, remove_data)
            .await
    }

    async fn mark_imported(
        &self,
        request: &scryer_application::DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        self.inner.mark_imported(request).await
    }

    async fn mark_imported_non_destructive(
        &self,
        request: &scryer_application::DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        self.inner.mark_imported_non_destructive(request).await
    }

    async fn mark_imported_non_destructive_for_client_id(
        &self,
        client_id: &str,
        request: &scryer_application::DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        self.inner
            .mark_imported_non_destructive_for_client_id(client_id, request)
            .await
    }

    fn reads_client_status(&self) -> bool {
        self.inner.reads_client_status()
    }

    async fn get_client_status(&self) -> AppResult<scryer_application::DownloadClientStatus> {
        self.inner.get_client_status().await
    }

    async fn get_client_status_for_client_id(
        &self,
        client_id: &str,
    ) -> AppResult<scryer_application::DownloadClientStatus> {
        self.inner.get_client_status_for_client_id(client_id).await
    }

    async fn test_connection(&self) -> AppResult<String> {
        self.inner.test_connection().await
    }
}

#[derive(Default)]
struct FeedbackReadSummary {
    successful_clients: usize,
    timed_out_clients: usize,
    timeout_message: Option<String>,
}

impl FeedbackReadSummary {
    fn record_success(&mut self) {
        self.successful_clients += 1;
    }

    fn record_error(&mut self, error: &AppError) {
        if let AppError::DownloadFeedbackTimeout(message) = error {
            self.timed_out_clients += 1;
            self.timeout_message.get_or_insert_with(|| message.clone());
        }
    }

    fn finish(self) -> AppResult<()> {
        if self.successful_clients == 0 && self.timed_out_clients > 0 {
            return Err(AppError::DownloadFeedbackTimeout(
                self.timeout_message.unwrap_or_else(|| {
                    download_feedback_timeout_message(download_client_feedback_timeout())
                }),
            ));
        }

        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DownloadArtifactKind {
    NzbBytes,
    MagnetUri,
    TorrentBytes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DownloadClientRoutingScope {
    Library,
    Facet,
}

struct FacetClientSelection {
    clients: Vec<DownloadClientConfig>,
    all_clients: Vec<DownloadClientConfig>,
    disabled_scope: Option<DownloadClientRoutingScope>,
    routing: Option<ResolvedDownloadClientRouting>,
}

struct ResolvedDownloadClientRouting {
    scope: DownloadClientRoutingScope,
    routing_object: serde_json::Map<String, serde_json::Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DownloadClientRoutingEntry {
    enabled: bool,
    category: Option<String>,
    recent_queue_priority: Option<String>,
    older_queue_priority: Option<String>,
    remove_completed: bool,
    remove_failed: bool,
    seeding_profile_id: Option<String>,
}

impl PrioritizedDownloadClientRouter {
    pub fn new(
        download_client_configs: Arc<dyn DownloadClientConfigRepository>,
        settings: Arc<dyn SettingsRepository>,
        staged_nzb_store: Arc<dyn StagedNzbStore>,
        staged_nzb_pipeline_limit: Arc<Semaphore>,
        plugin_provider: Option<Arc<dyn DownloadClientPluginProvider>>,
    ) -> Self {
        Self::with_feedback_read_timeout(
            download_client_configs,
            settings,
            staged_nzb_store,
            staged_nzb_pipeline_limit,
            plugin_provider,
            download_client_feedback_timeout(),
        )
    }

    fn with_feedback_read_timeout(
        download_client_configs: Arc<dyn DownloadClientConfigRepository>,
        settings: Arc<dyn SettingsRepository>,
        staged_nzb_store: Arc<dyn StagedNzbStore>,
        staged_nzb_pipeline_limit: Arc<Semaphore>,
        plugin_provider: Option<Arc<dyn DownloadClientPluginProvider>>,
        feedback_read_timeout: Duration,
    ) -> Self {
        Self {
            download_client_configs,
            indexer_configs: None,
            proxy_configs: None,
            indexer_artifact_resolver: None,
            settings,
            staged_nzb_store,
            staged_nzb_pipeline_limit,
            plugin_provider,
            seeding_profiles: None,
            feedback_read_timeout,
            category_snapshot_store: DownloadClientCategorySnapshotStore::default(),
            feedback_read_backoff: Arc::new(Mutex::new(HashMap::new())),
            download_client_status: None,
            weaver: Default::default(),
            known_output_folders: Default::default(),
        }
    }

    /// Wire the per-client status so grabs route past a client that is in
    /// failure backoff.
    pub fn with_download_client_status(
        mut self,
        download_client_status: Arc<dyn DownloadClientStatusRepository>,
    ) -> Self {
        self.download_client_status = Some(download_client_status);
        self
    }

    /// Wire the OAuth links, so a linked Weaver is sent its access token.
    pub fn with_weaver_links(
        mut self,
        links: scryer_application::weaver_link::WeaverLinks,
    ) -> Self {
        self.weaver.links = Some(links);
        self
    }

    /// The clients whose durable failure backoff is still open. Sonarr's
    /// provider leaves a blocked client out of every read, not just grabs, so
    /// a client already known to be failing costs no request (and no read
    /// timeout) until its backoff ends. A status read that fails blocks
    /// nothing, which is the pre-status behaviour.
    async fn clients_in_failure_backoff(&self) -> HashSet<String> {
        let Some(status) = self.download_client_status.as_ref() else {
            return HashSet::new();
        };
        match status.list().await {
            Ok(statuses) => {
                let now = chrono::Utc::now();
                statuses
                    .into_iter()
                    .filter(|(_, status)| status.is_blocked(now))
                    .map(|(client_id, _)| client_id)
                    .collect()
            }
            Err(error) => {
                warn!(error = %error, "download client status could not be read; reading every client");
                HashSet::new()
            }
        }
    }

    /// Sonarr's `DownloadClientProvider` round-robins over the clients whose
    /// status row is not blocked and only fails when every candidate is. A
    /// blocked client is skipped, never tried and never failed over from.
    async fn retain_unblocked_clients(
        &self,
        clients: Vec<DownloadClientConfig>,
    ) -> AppResult<Vec<DownloadClientConfig>> {
        let Some(status) = self.download_client_status.as_ref() else {
            return Ok(clients);
        };
        let statuses = match status.list().await {
            Ok(statuses) => statuses,
            Err(error) => {
                warn!(error = %error, "download client status could not be read; routing without it");
                return Ok(clients);
            }
        };
        let now = chrono::Utc::now();
        let mut earliest_release: Option<chrono::DateTime<chrono::Utc>> = None;
        let mut unblocked = Vec::with_capacity(clients.len());
        for config in clients {
            let blocked_until = statuses
                .get(&config.id)
                .filter(|status| status.is_blocked(now))
                .and_then(|status| status.disabled_until);
            match blocked_until {
                Some(until) => {
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        disabled_until = %until,
                        "download client skipped because it is in failure backoff"
                    );
                    earliest_release = Some(
                        earliest_release.map_or(until, |current: chrono::DateTime<chrono::Utc>| {
                            current.min(until)
                        }),
                    );
                }
                None => unblocked.push(config),
            }
        }
        if unblocked.is_empty()
            && let Some(until) = earliest_release
        {
            return Err(AppError::download_submit_unavailable(format!(
                "all download clients are blocked until {}",
                until.to_rfc3339()
            )));
        }
        Ok(unblocked)
    }

    pub fn with_indexer_config_repositories(
        mut self,
        indexer_configs: Arc<dyn IndexerConfigRepository>,
        proxy_configs: Arc<dyn ProxyConfigRepository>,
    ) -> Self {
        self.indexer_configs = Some(indexer_configs);
        self.proxy_configs = Some(proxy_configs);
        self
    }

    /// Wire the indexer artifact resolver that backs browser downloads
    /// (`fetch_release_artifact`). Without it the router cannot hand the
    /// operator a file, because it never fetches artifacts itself.
    pub fn with_indexer_artifact_resolver(
        mut self,
        indexer_artifact_resolver: Arc<dyn IndexerArtifactResolver>,
    ) -> Self {
        self.indexer_artifact_resolver = Some(indexer_artifact_resolver);
        self
    }

    pub fn with_download_client_category_snapshot_store(
        mut self,
        store: DownloadClientCategorySnapshotStore,
    ) -> Self {
        self.category_snapshot_store = store;
        self
    }

    /// Turn on grab-time seeding-goal resolution. Order-independent with
    /// `with_indexer_config_repositories`: the resolver is built per grab from
    /// whatever repositories are wired at that point.
    pub fn with_seed_goal_resolution(
        mut self,
        seeding_profiles: Arc<dyn SeedingProfileRepository>,
    ) -> Self {
        self.seeding_profiles = Some(seeding_profiles);
        self
    }

    fn wrap_feedback_client(
        client: Arc<dyn DownloadClient>,
        feedback_read_timeout: Duration,
    ) -> Arc<dyn DownloadClient> {
        Arc::new(FeedbackTimeoutDownloadClient::new(
            client,
            feedback_read_timeout,
        ))
    }

    fn feedback_read_kind_label(kind: DownloadFeedbackReadKind) -> &'static str {
        match kind {
            DownloadFeedbackReadKind::Queue => "queue",
            DownloadFeedbackReadKind::TitleQueue => "title_queue",
            DownloadFeedbackReadKind::History => "history",
            DownloadFeedbackReadKind::RecentActivity => "recent_activity",
            DownloadFeedbackReadKind::TitleRecentActivity => "title_recent_activity",
            DownloadFeedbackReadKind::RecentCompletedDownloads => "recent_completed_downloads",
        }
    }

    fn feedback_read_bypasses_backoff(kind: DownloadFeedbackReadKind) -> bool {
        matches!(
            kind,
            DownloadFeedbackReadKind::TitleQueue | DownloadFeedbackReadKind::TitleRecentActivity
        )
    }

    fn feedback_backoff_duration(
        consecutive_failures: u32,
        feedback_read_timeout: Duration,
        failed_read_elapsed: Duration,
    ) -> Duration {
        let maximum = Duration::from_secs(DOWNLOAD_CLIENT_FEEDBACK_BACKOFF_MAX_SECS)
            .max(feedback_read_timeout);
        let mut delay = Duration::from_secs(DOWNLOAD_CLIENT_FEEDBACK_BACKOFF_INITIAL_SECS);
        for _ in 1..consecutive_failures {
            delay = delay.saturating_mul(2).min(maximum);
        }
        delay.max(failed_read_elapsed.min(maximum))
    }

    fn feedback_backoff_remaining(
        &self,
        config: &DownloadClientConfig,
        kind: DownloadFeedbackReadKind,
    ) -> Option<Duration> {
        if Self::feedback_read_bypasses_backoff(kind) {
            return None;
        }

        let mut backoff = self
            .feedback_read_backoff
            .lock()
            .expect("feedback read backoff mutex");
        // A read started with older credentials may finish after a save. Its
        // cooldown belongs only to that configuration revision.
        let key = (config.id.clone(), kind, config.updated_at);
        let now = Instant::now();
        backoff.retain(|_, state| state.blocked_until > now);
        match backoff.get(&key).copied() {
            Some(state) if state.blocked_until > now => {
                Some(state.blocked_until.saturating_duration_since(now))
            }
            Some(_) => {
                backoff.remove(&key);
                None
            }
            None => None,
        }
    }

    async fn poll_feedback_clients<T, F, Fut>(
        &self,
        clients: Vec<DownloadClientConfig>,
        read_kind: DownloadFeedbackReadKind,
        operation: &'static str,
        read: F,
    ) -> Vec<(DownloadClientConfig, Duration, AppResult<T>)>
    where
        T: Send,
        F: Fn(Arc<dyn DownloadClient>, DownloadClientFeedbackScope) -> Fut + Sync,
        Fut: Future<Output = AppResult<T>> + Send,
    {
        self.poll_feedback_clients_with_skips(clients, read_kind, operation, read)
            .await
            .0
    }

    /// Runs one feedback read against every client, returning the per-client
    /// results plus the ids of clients that were never asked (feedback backoff
    /// or a client that could not be built from its config). Callers deciding
    /// whether a download is *gone* need the skipped set: a client nobody
    /// asked has not said "no".
    async fn poll_feedback_clients_with_skips<T, F, Fut>(
        &self,
        clients: Vec<DownloadClientConfig>,
        read_kind: DownloadFeedbackReadKind,
        operation: &'static str,
        read: F,
    ) -> (
        Vec<(DownloadClientConfig, Duration, AppResult<T>)>,
        Vec<String>,
    )
    where
        T: Send,
        F: Fn(Arc<dyn DownloadClient>, DownloadClientFeedbackScope) -> Fut + Sync,
        Fut: Future<Output = AppResult<T>> + Send,
    {
        let category_snapshot = self.category_snapshot_store.snapshot().await;
        // Proxy assignments are resolved up front: the client build below runs
        // inside a synchronous closure and cannot await, and an unresolvable
        // assignment has to skip the client rather than read it unproxied.
        let mut proxy_configs_by_client: HashMap<String, AppResult<Option<ProxyConfig>>> =
            HashMap::new();
        for config in &clients {
            proxy_configs_by_client.insert(
                config.id.clone(),
                self.proxy_for_download_client(config).await,
            );
        }
        let blocked_client_ids = if Self::feedback_read_bypasses_backoff(read_kind) {
            HashSet::new()
        } else {
            self.clients_in_failure_backoff().await
        };
        let mut skipped_client_ids = Vec::new();
        let reads = clients
            .into_iter()
            .enumerate()
            .filter_map(|(index, config)| {
                if blocked_client_ids.contains(&config.id) {
                    debug!(
                        client_id = %config.id,
                        client = %config.name,
                        read_kind = Self::feedback_read_kind_label(read_kind),
                        "skipping download client feedback read: client is in failure backoff"
                    );
                    skipped_client_ids.push(config.id.clone());
                    return None;
                }
                if let Some(remaining) = self.feedback_backoff_remaining(&config, read_kind) {
                    debug!(
                        client_id = %config.id,
                        client = %config.name,
                        read_kind = Self::feedback_read_kind_label(read_kind),
                        remaining_ms = remaining.as_millis(),
                        "skipping download client feedback read during backoff"
                    );
                    skipped_client_ids.push(config.id.clone());
                    return None;
                }

                let proxy_config = match proxy_configs_by_client.get(&config.id) {
                    Some(Ok(proxy_config)) => proxy_config.clone(),
                    Some(Err(error)) => {
                        tracing::warn!(
                            client_id = %config.id,
                            error = %error,
                            operation,
                            "skipping client for feedback read: assigned proxy is unusable"
                        );
                        return None;
                    }
                    None => None,
                };
                let client = match Self::client_from_config(
                    &config,
                    self.staged_nzb_store.clone(),
                    self.staged_nzb_pipeline_limit.clone(),
                    self.plugin_provider.as_ref(),
                    self.feedback_read_timeout,
                    proxy_config.as_ref(),
                    &self.weaver,
                ) {
                    Ok(client) => client,
                    Err(error) => {
                        tracing::warn!(
                            client_id = %config.id,
                            error = %error,
                            operation,
                            "skipping client for feedback read"
                        );
                        skipped_client_ids.push(config.id.clone());
                        return None;
                    }
                };
                let scope = category_snapshot
                    .as_deref()
                    .map(|snapshot| snapshot.feedback_scope_for_client(&config.id))
                    .unwrap_or_default();
                let read = read(client, scope);
                Some(async move {
                    let started_at = Instant::now();
                    let result = read.await;
                    (index, config, started_at.elapsed(), result)
                })
            });

        let mut reads = futures_util::stream::iter(reads)
            .buffer_unordered(DOWNLOAD_CLIENT_FEEDBACK_POLL_CONCURRENCY)
            .collect::<Vec<_>>()
            .await;
        reads.sort_unstable_by_key(|(index, ..)| *index);
        let reads = reads
            .into_iter()
            .map(|(_, config, elapsed, result)| (config, elapsed, result))
            .collect();
        (reads, skipped_client_ids)
    }

    /// The shared body of the aggregate queue/history reads: poll every
    /// client, stamp items with the owning client, and report which clients
    /// did not answer. Only an all-clients timeout is an error; every other
    /// failure degrades that client to an empty contribution, so the
    /// `unreadable_client_ids` in the listing are the only trace of it.
    async fn poll_feedback_listing<F, Fut>(
        &self,
        clients: Vec<DownloadClientConfig>,
        read_kind: DownloadFeedbackReadKind,
        operation: &'static str,
        read: F,
    ) -> AppResult<DownloadClientListing>
    where
        F: Fn(Arc<dyn DownloadClient>, DownloadClientFeedbackScope) -> Fut + Sync,
        Fut: Future<Output = AppResult<Vec<DownloadQueueItem>>> + Send,
    {
        let mut listing = DownloadClientListing {
            polled_client_count: clients.len(),
            ..DownloadClientListing::default()
        };
        if clients.is_empty() {
            return Ok(listing);
        }
        let mut read_summary = FeedbackReadSummary::default();
        let (reads, skipped_client_ids) = self
            .poll_feedback_clients_with_skips(clients, read_kind, operation, read)
            .await;
        listing.unreadable_client_ids.extend(skipped_client_ids);
        for (config, elapsed, result) in reads {
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(&config, read_kind);
                    read_summary.record_success();
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        item.client_name = config.name.clone();
                    }
                    listing.items.extend(items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(&config, read_kind, elapsed);
                    read_summary.record_error(&error);
                    listing.unreadable_client_ids.push(config.id.clone());
                    match read_kind {
                        DownloadFeedbackReadKind::Queue => {
                            tracing::warn!(client_id = %config.id, error = %error, "failed to list queue");
                        }
                        DownloadFeedbackReadKind::History => {
                            tracing::warn!(client_id = %config.id, error = %error, "failed to list history");
                        }
                        _ => {
                            tracing::warn!(client_id = %config.id, error = %error, operation, "download client feedback read failed");
                        }
                    }
                }
            }
        }
        read_summary.finish()?;
        Ok(listing)
    }

    async fn queue_listing_excluding_client_types(
        &self,
        excluded_client_types: &[&str],
    ) -> AppResult<DownloadClientListing> {
        let clients = self
            .list_enabled_clients_by_priority_excluding(excluded_client_types)
            .await?;
        self.poll_feedback_listing(
            clients,
            DownloadFeedbackReadKind::Queue,
            "queue listing",
            |client, scope| async move { client.list_queue_with_feedback_scope(&scope).await },
        )
        .await
    }

    async fn history_listing(&self) -> AppResult<DownloadClientListing> {
        let clients = self.list_enabled_clients_by_priority().await?;
        self.poll_feedback_listing(
            clients,
            DownloadFeedbackReadKind::History,
            "history listing",
            |client, scope| async move { client.list_history_with_feedback_scope(&scope).await },
        )
        .await
    }

    fn record_feedback_read_success(
        &self,
        config: &DownloadClientConfig,
        kind: DownloadFeedbackReadKind,
    ) {
        let mut backoff = self
            .feedback_read_backoff
            .lock()
            .expect("feedback read backoff mutex");
        backoff.remove(&(config.id.clone(), kind, config.updated_at));
    }

    fn record_feedback_read_failure(
        &self,
        config: &DownloadClientConfig,
        kind: DownloadFeedbackReadKind,
        failed_read_elapsed: Duration,
    ) {
        let mut backoff = self
            .feedback_read_backoff
            .lock()
            .expect("feedback read backoff mutex");
        // A read started with older credentials may finish after a save. Its
        // cooldown belongs only to that configuration revision.
        let key = (config.id.clone(), kind, config.updated_at);
        let failures = backoff
            .get(&key)
            .map(|state| state.consecutive_failures.saturating_add(1))
            .unwrap_or(1);
        let delay = Self::feedback_backoff_duration(
            failures,
            self.feedback_read_timeout,
            failed_read_elapsed,
        );
        backoff.insert(
            key,
            FeedbackReadBackoffState {
                consecutive_failures: failures,
                blocked_until: Instant::now() + delay,
            },
        );
    }

    async fn list_enabled_clients_by_priority(&self) -> AppResult<Vec<DownloadClientConfig>> {
        let all_clients = self.download_client_configs.list(None).await?;
        let mut clients = all_clients
            .iter()
            .filter(|config| config.is_enabled)
            .cloned()
            .collect::<Vec<_>>();
        clients.sort_by_key(|config| config.client_priority);
        Ok(clients)
    }

    async fn list_enabled_clients_by_priority_excluding(
        &self,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<DownloadClientConfig>> {
        let mut clients = self.list_enabled_clients_by_priority().await?;
        clients.retain(|config| {
            !excluded_client_types
                .iter()
                .any(|client_type| config.client_type.eq_ignore_ascii_case(client_type.trim()))
        });
        Ok(clients)
    }

    fn request_source_kind(request: &DownloadClientAddRequest) -> Option<DownloadSourceKind> {
        request
            .source_kind
            .or_else(|| DownloadSourceKind::infer_from_hint(request.source_hint.as_deref()))
            .or_else(|| {
                request
                    .info_hash_hint
                    .as_ref()
                    .map(|_| DownloadSourceKind::TorrentFile)
            })
    }

    fn source_kind_label(kind: DownloadSourceKind) -> &'static str {
        match kind {
            DownloadSourceKind::NzbFile => "NZB file",
            DownloadSourceKind::NzbUrl => "NZB URL",
            DownloadSourceKind::TorrentFile => "torrent file",
            DownloadSourceKind::MagnetUri => "magnet",
            DownloadSourceKind::HttpResource => "HTTP resource",
        }
    }

    fn config_accepts_source_kind(
        config: &DownloadClientConfig,
        source_kind: DownloadSourceKind,
        plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
    ) -> bool {
        let accepted_inputs = accepted_inputs_for_client(&config.client_type, plugin_provider);
        if accepted_inputs.is_empty() {
            return false;
        }
        accepted_inputs.iter().any(|&accepted_kind| {
            // NzbFile and NzbUrl are interchangeable — scryer fetches the URL
            // and sends the file content, so any NZB-capable client handles both.
            match (accepted_kind, source_kind) {
                (DownloadSourceKind::NzbFile, DownloadSourceKind::NzbUrl)
                | (DownloadSourceKind::NzbUrl, DownloadSourceKind::NzbFile) => true,
                _ => accepted_kind == source_kind,
            }
        })
    }

    fn request_artifact_kind(request: &DownloadClientAddRequest) -> Option<DownloadArtifactKind> {
        match request.resolved_download_artifact.as_ref()? {
            ResolvedDownloadArtifact::Nzb { .. } => Some(DownloadArtifactKind::NzbBytes),
            ResolvedDownloadArtifact::Magnet { .. } => Some(DownloadArtifactKind::MagnetUri),
            ResolvedDownloadArtifact::TorrentFile { .. } => {
                Some(DownloadArtifactKind::TorrentBytes)
            }
        }
    }

    fn artifact_kind_label(kind: DownloadArtifactKind) -> &'static str {
        match kind {
            DownloadArtifactKind::NzbBytes => "NZB payload",
            DownloadArtifactKind::MagnetUri => "magnet URI",
            DownloadArtifactKind::TorrentBytes => "torrent file",
        }
    }

    fn config_accepts_artifact_kind(
        config: &DownloadClientConfig,
        artifact_kind: DownloadArtifactKind,
        plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
    ) -> bool {
        if Self::is_native_nzb_client_type(&config.client_type) {
            return artifact_kind == DownloadArtifactKind::NzbBytes;
        }
        if Self::is_native_two_family_client_type(&config.client_type) {
            // Torrents and NZBs alike: TorBox and Weaver take both.
            return true;
        }
        let Some(provider) = plugin_provider else {
            return false;
        };
        let accepted_inputs = provider.accepted_inputs_for_provider(&config.client_type);
        accepted_inputs.iter().any(|input| {
            let input = input.trim().to_ascii_lowercase();
            match artifact_kind {
                DownloadArtifactKind::NzbBytes => matches!(input.as_str(), "nzb" | "nzb_file"),
                DownloadArtifactKind::MagnetUri => {
                    matches!(input.as_str(), "magnet" | "magnet_uri")
                }
                DownloadArtifactKind::TorrentBytes => {
                    matches!(input.as_str(), "torrent_bytes" | "torrent_file")
                }
            }
        })
    }

    async fn load_indexer_config_for_submission(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<Option<scryer_domain::IndexerConfig>> {
        let Some(indexer_id) = request
            .indexer_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return Ok(None);
        };
        let Some(indexer_configs) = self.indexer_configs.as_ref() else {
            return Err(AppError::download_submit_unavailable(format!(
                "indexer {indexer_id} routing is unavailable: indexer configuration repository is not wired"
            )));
        };
        indexer_configs.get_by_id(indexer_id).await?.ok_or_else(|| {
            AppError::download_submit_unavailable(format!("indexer {indexer_id} routing is unavailable: indexer configuration was not found"))
        }).map(Some)
    }

    async fn prepare_download_request(
        &self,
        request: &DownloadClientAddRequest,
        _indexer: Option<&scryer_domain::IndexerConfig>,
    ) -> AppResult<DownloadClientAddRequest> {
        if request.resolved_download_artifact.is_some()
            || request.staged_nzb.is_some()
            // An HTTP release carries its own resolved block; the indexer
            // resolved it before routing and there is no artifact to fetch.
            || request.http.is_some()
        {
            return Ok(request.clone());
        }
        let source = request
            .source_hint
            .as_deref()
            .map(str::trim)
            .unwrap_or_default();
        if source.is_empty() {
            return Ok(request.clone());
        }
        if is_valid_magnet_uri(source) {
            let mut prepared = request.clone();
            prepared.resolved_download_artifact = Some(ResolvedDownloadArtifact::Magnet {
                uri: source.to_string(),
                info_hash_hint: resolved_magnet_info_hash_hint(
                    request.info_hash_hint.clone(),
                    source,
                ),
            });
            prepared.source_kind = Some(DownloadSourceKind::MagnetUri);
            return Ok(prepared);
        }
        Err(AppError::DownloadSubmitUnavailable(
            "The indexer did not resolve this download artifact before client routing.".into(),
        ))
    }

    fn read_trimmed_string(raw_value: Option<&serde_json::Value>) -> Option<String> {
        raw_value
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    }

    fn read_bool(raw_value: Option<&serde_json::Value>, default: bool) -> bool {
        match raw_value {
            Some(serde_json::Value::Bool(value)) => *value,
            Some(serde_json::Value::String(value)) => !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "false" | "0" | "no"
            ),
            Some(serde_json::Value::Number(value)) => value.as_i64() != Some(0),
            _ => default,
        }
    }

    fn parse_routing_object(raw_json: &str) -> Option<serde_json::Map<String, serde_json::Value>> {
        scryer_codec::json::from_str::<serde_json::Value>(raw_json)
            .ok()?
            .as_object()
            .cloned()
    }

    fn parse_routing_entry(config: &serde_json::Value) -> DownloadClientRoutingEntry {
        DownloadClientRoutingEntry {
            enabled: Self::read_bool(config.get("enabled"), true),
            category: Self::read_trimmed_string(config.get("category")),
            recent_queue_priority: Self::read_trimmed_string(
                config
                    .get("recentQueuePriority")
                    .or_else(|| config.get("recentPriority"))
                    .or_else(|| config.get("recent_priority")),
            ),
            older_queue_priority: Self::read_trimmed_string(
                config
                    .get("olderQueuePriority")
                    .or_else(|| config.get("olderPriority"))
                    .or_else(|| config.get("older_priority")),
            ),
            remove_completed: Self::read_bool(
                config
                    .get("removeCompleted")
                    .or_else(|| config.get("remove_completed"))
                    .or_else(|| config.get("removeComplete")),
                false,
            ),
            remove_failed: Self::read_bool(
                config
                    .get("removeFailed")
                    .or_else(|| config.get("remove_failed"))
                    .or_else(|| config.get("removeFailure")),
                false,
            ),
            seeding_profile_id: Self::read_trimmed_string(
                config
                    .get("seedingProfileId")
                    .or_else(|| config.get("seeding_profile_id")),
            ),
        }
    }

    fn facet_scope_id(facet: &MediaFacet) -> &'static str {
        facet.as_str()
    }

    async fn get_download_client_routing_json(&self, scope_id: &str) -> AppResult<Option<String>> {
        if let Some(routing_json) = self
            .settings
            .get_setting_json(
                "system",
                DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
                Some(scope_id.to_string()),
            )
            .await?
        {
            return Ok(Some(routing_json));
        }

        self.settings
            .get_setting_json(
                "system",
                LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
                Some(scope_id.to_string()),
            )
            .await
    }

    async fn get_explicit_download_client_routing_json(
        &self,
        scope_id: &str,
    ) -> AppResult<Option<String>> {
        if let Some(routing_json) = self
            .settings
            .get_setting_json_explicit(
                "system",
                DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
                Some(scope_id.to_string()),
            )
            .await?
        {
            return Ok(Some(routing_json));
        }

        self.settings
            .get_setting_json_explicit(
                "system",
                LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
                Some(scope_id.to_string()),
            )
            .await
    }

    async fn resolve_routing_object_for_title(
        &self,
        title: &scryer_domain::Title,
    ) -> AppResult<Option<ResolvedDownloadClientRouting>> {
        if let Some(raw_json) = self
            .get_explicit_download_client_routing_json(&title.library_id)
            .await?
        {
            if let Some(routing_object) = Self::parse_routing_object(&raw_json) {
                return Ok(Some(ResolvedDownloadClientRouting {
                    scope: DownloadClientRoutingScope::Library,
                    routing_object,
                }));
            }

            warn!(
                library_id = title.library_id.as_str(),
                title = title.name.as_str(),
                "ignoring invalid library-scoped download client routing override"
            );
        }

        let scope_id = Self::facet_scope_id(&title.facet);
        if let Some(raw_json) = self.get_download_client_routing_json(scope_id).await? {
            if let Some(routing_object) = Self::parse_routing_object(&raw_json) {
                return Ok(Some(ResolvedDownloadClientRouting {
                    scope: DownloadClientRoutingScope::Facet,
                    routing_object,
                }));
            }

            warn!(
                facet = ?title.facet,
                title = title.name.as_str(),
                "ignoring invalid facet-scoped download client routing settings"
            );
        }

        Ok(None)
    }

    /// Return enabled clients ordered by effective routing priority for this title.
    /// Falls back to global `client_priority` if no routing config applies.
    async fn list_clients_for_title(
        &self,
        title: &scryer_domain::Title,
    ) -> AppResult<FacetClientSelection> {
        let resolved_routing = self.resolve_routing_object_for_title(title).await?;

        let all_clients = self.download_client_configs.list(None).await?;
        let mut clients = all_clients
            .iter()
            .filter(|config| config.is_enabled)
            .cloned()
            .collect::<Vec<_>>();
        let any_globally_enabled = !clients.is_empty();
        let mut disabled_scope = None;

        match resolved_routing.as_ref() {
            Some(resolved_routing) => {
                let ordered_ids: Vec<String> =
                    resolved_routing.routing_object.keys().cloned().collect();
                let missing_client_default_enabled =
                    !matches!(resolved_routing.scope, DownloadClientRoutingScope::Library);

                clients.retain(|client| {
                    resolved_routing
                        .routing_object
                        .get(&client.id)
                        .map(|entry| Self::read_bool(entry.get("enabled"), true))
                        .unwrap_or(missing_client_default_enabled)
                });

                if any_globally_enabled && clients.is_empty() {
                    disabled_scope = Some(resolved_routing.scope);
                }

                if ordered_ids.is_empty() {
                    clients.sort_by_key(|c| c.client_priority);
                } else {
                    clients.sort_by_key(|c| {
                        ordered_ids
                            .iter()
                            .position(|id| id == &c.id)
                            .unwrap_or(usize::MAX)
                    });
                }
            }
            None => {
                clients.sort_by_key(|c| c.client_priority);
            }
        }

        Ok(FacetClientSelection {
            clients,
            all_clients,
            disabled_scope,
            routing: resolved_routing,
        })
    }

    async fn routing_entry_for_client(
        &self,
        title: &scryer_domain::Title,
        client_id: &str,
    ) -> AppResult<Option<DownloadClientRoutingEntry>> {
        let Some(resolved_routing) = self.resolve_routing_object_for_title(title).await? else {
            return Ok(None);
        };

        Ok(resolved_routing
            .routing_object
            .get(client_id)
            .map(Self::parse_routing_entry))
    }

    fn normalized_request_category(request: &DownloadClientAddRequest) -> Option<String> {
        request
            .category
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    }

    /// The single grab-time choke point: the routing entry for the client this
    /// grab was actually routed to decides category and queue priority, and —
    /// since it also carries the routing-level seeding profile — this is the
    /// only place with everything the seeding-goal resolver needs. Resolving
    /// here rather than at each add-request construction site keeps the
    /// precedence rules in one place and makes the routing level meaningful.
    async fn apply_selected_client_routing(
        &self,
        request: &DownloadClientAddRequest,
        client_id: &str,
    ) -> AppResult<(DownloadClientAddRequest, ResolvedSeedGoals)> {
        let mut effective_request = request.clone();
        let routing_entry = self
            .routing_entry_for_client(&request.title, client_id)
            .await?;

        effective_request.category =
            if request.pinned_download_client_id.is_some() && request.category.is_some() {
                // Explicit operator choice wins, including an empty client-default choice.
                Self::normalized_request_category(request)
            } else {
                routing_entry
                    .as_ref()
                    .and_then(|entry| entry.category.clone())
                    .or_else(|| Self::normalized_request_category(request))
            };
        let routing_seeding_profile_id = routing_entry
            .as_ref()
            .and_then(|entry| entry.seeding_profile_id.clone());

        let is_recent = request.is_recent.unwrap_or(false);
        effective_request.queue_priority = routing_entry.and_then(|entry| {
            if is_recent {
                entry.recent_queue_priority
            } else {
                entry.older_queue_priority
            }
        });

        let seed_goals = self
            .resolve_seed_goals(request, client_id, routing_seeding_profile_id)
            .await;
        if seed_goals.is_resolved() {
            effective_request.seed_goal_ratio = seed_goals.seed_goal_ratio;
            effective_request.seed_goal_seconds = seed_goals.seed_goal_seconds;
            effective_request.seed_never_remove = seed_goals.never_remove;
        }

        Ok((effective_request, seed_goals))
    }

    /// Torrent-only, and never fatal: an unreadable profile catalog leaves the
    /// grab without goals instead of failing a download that would otherwise
    /// have succeeded.
    async fn resolve_seed_goals(
        &self,
        request: &DownloadClientAddRequest,
        client_id: &str,
        routing_seeding_profile_id: Option<String>,
    ) -> ResolvedSeedGoals {
        let Some(seeding_profiles) = self.seeding_profiles.clone() else {
            return ResolvedSeedGoals::default();
        };
        if !matches!(
            Self::request_source_kind(request),
            Some(DownloadSourceKind::TorrentFile | DownloadSourceKind::MagnetUri)
        ) {
            return ResolvedSeedGoals::default();
        }

        let resolver = SeedGoalResolver::new(
            seeding_profiles,
            self.indexer_configs.clone(),
            self.settings.clone(),
        );
        let goal_request = SeedGoalRequest {
            indexer_id: request.indexer_id.clone(),
            routing_seeding_profile_id,
            season_pack: request.season_pack.unwrap_or(false),
            tracker_min_seed_ratio: request.tracker_min_seed_ratio,
            tracker_min_seed_time_minutes: request.tracker_min_seed_time_minutes,
            season_pack_min_seed_ratio: request.season_pack_seed_ratio,
            season_pack_min_seed_time_minutes: request.season_pack_seed_time_minutes,
        };
        match resolver.resolve(&goal_request).await {
            Ok(resolved) => {
                if resolved.is_resolved() {
                    info!(
                        client_id,
                        indexer_id = request.indexer_id.as_deref().unwrap_or(""),
                        seeding_profile_id = resolved.seeding_profile_id.as_deref().unwrap_or(""),
                        resolution_source = resolved.resolution_source.as_str(),
                        seed_goal_ratio = resolved.seed_goal_ratio.unwrap_or(0.0),
                        seed_goal_seconds = resolved.seed_goal_seconds.unwrap_or(0),
                        season_pack = request.season_pack.unwrap_or(false),
                        never_remove = resolved.never_remove,
                        "resolved torrent seeding goals"
                    );
                }
                resolved
            }
            Err(error) => {
                warn!(
                    client_id,
                    indexer_id = request.indexer_id.as_deref().unwrap_or(""),
                    error = %error,
                    "seeding goal resolution failed; submitting without seeding goals"
                );
                ResolvedSeedGoals::default()
            }
        }
    }

    fn persisted_seed_goals(
        request: &DownloadClientAddRequest,
        grab: &DownloadGrabResult,
        seed_goals: &ResolvedSeedGoals,
    ) -> Option<PersistedSeedGoals> {
        if !seed_goals.is_resolved() {
            return None;
        }
        Some(PersistedSeedGoals {
            seeding_profile_id: seed_goals.seeding_profile_id.clone(),
            seed_goal_ratio: seed_goals.seed_goal_ratio,
            seed_goal_seconds: seed_goals.seed_goal_seconds,
            never_remove: seed_goals.never_remove,
            goal_met_action: seed_goals.goal_met_action,
            post_import_tracking: seed_goals.post_import_tracking,
            resolution_source: seed_goals.resolution_source,
            info_hash: grab
                .info_hash
                .clone()
                .or_else(|| request.info_hash_hint.clone()),
        })
    }

    fn routing_scope_label(routing: Option<&ResolvedDownloadClientRouting>) -> &'static str {
        match routing.map(|value| value.scope) {
            Some(DownloadClientRoutingScope::Library) => "library",
            Some(DownloadClientRoutingScope::Facet) => "facet",
            None => "global",
        }
    }

    fn mapped_routing_failure(
        indexer: &scryer_domain::IndexerConfig,
        client: Option<&DownloadClientConfig>,
        client_id: &str,
        scope: &str,
        reason: impl Into<String>,
    ) -> AppError {
        let reason = reason.into();
        let client_name = client
            .map(|config| config.name.as_str())
            .unwrap_or(client_id);
        let client_type = client
            .map(|config| config.client_type.as_str())
            .unwrap_or("unavailable");
        warn!(
            routing_mode = "mapped",
            indexer_id = indexer.id.as_str(),
            indexer_name = indexer.name.as_str(),
            client_id,
            client_name,
            client_type,
            effective_scope = scope,
            failure_reason = reason.as_str(),
            "indexer download-client routing failed"
        );
        // The ids stay in the log line above; the sentence names the route
        // by the names the operator gave it.
        match client {
            Some(config) => AppError::download_submit_unavailable(format!(
                "indexer '{}' mapped to download client '{}' is unavailable in {scope} routing: {reason}",
                indexer.name, config.name
            )),
            None => AppError::download_submit_unavailable(format!(
                "the download client indexer '{}' is mapped to is unavailable in {scope} routing: {reason}",
                indexer.name
            )),
        }
    }

    async fn mapped_routing_failure_with_cleanup(
        &self,
        staged_nzb: Option<&StagedNzbRef>,
        indexer: &scryer_domain::IndexerConfig,
        client: Option<&DownloadClientConfig>,
        client_id: &str,
        scope: &str,
        reason: impl Into<String>,
    ) -> AppError {
        self.delete_staged_nzb(staged_nzb, "mapped_routing_failure")
            .await;
        Self::mapped_routing_failure(indexer, client, client_id, scope, reason)
    }

    fn is_native_nzb_client_type(client_type: &str) -> bool {
        matches!(
            client_type,
            "nzbget" | "sabnzbd" | super::infinidysk::CLIENT_TYPE
        )
    }

    /// Native clients that take both families: torrents and NZBs alike.
    /// Whether one Weaver instance has torrents is its own client's check at
    /// submit; a Weaver without them refuses the torrent as unavailable.
    fn is_native_two_family_client_type(client_type: &str) -> bool {
        client_type == super::torbox::client::CLIENT_TYPE || client_type == "weaver"
    }

    fn request_uses_nzb_payload(request: &DownloadClientAddRequest) -> bool {
        matches!(
            Self::request_source_kind(request),
            Some(DownloadSourceKind::NzbFile | DownloadSourceKind::NzbUrl)
        )
    }

    async fn delete_staged_nzb(&self, staged_nzb: Option<&StagedNzbRef>, reason: &str) {
        let Some(staged_nzb) = staged_nzb else {
            return;
        };

        if let Err(error) = self.staged_nzb_store.delete_staged_nzb(staged_nzb).await {
            warn!(
                staged_nzb_id = staged_nzb.id.as_str(),
                error = %error,
                reason,
                "failed to delete staged nzb artifact"
            );
        }
    }

    /// Load the proxy assigned to a download client.
    ///
    /// Fail-closed: an assignment that cannot be resolved (no repository, a
    /// deleted proxy, a disabled proxy) is an error, never "carry on
    /// unproxied". This mirrors how the indexer path resolves its own proxy in
    /// `prepare_download_request`.
    async fn proxy_for_download_client(
        &self,
        config: &DownloadClientConfig,
    ) -> AppResult<Option<ProxyConfig>> {
        let Some(proxy_config_id) = config.proxy_config_id.as_deref() else {
            return Ok(None);
        };
        let Some(proxy_configs) = self.proxy_configs.as_ref() else {
            return Err(AppError::validation_refused(
                crate::error_reasons::ProxyReason::RepositoryUnavailable,
                format!(
                    "download client {} is assigned a proxy but the proxy repository is not wired",
                    config.id
                ),
            ));
        };
        let proxy_config = proxy_configs
            .get_by_id(proxy_config_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(crate::error_reasons::ProxyReason::DownloadProxyNotFound, format!(
                    "download client {} references proxy configuration {proxy_config_id}, which was not found",
                    config.id
                ))
            })?;
        if !proxy_config.is_enabled {
            return Err(AppError::validation_refused(
                crate::error_reasons::ProxyReason::DownloadProxyDisabled,
                format!(
                    "download client {} is assigned proxy {proxy_config_id}, which is disabled",
                    config.id
                ),
            ));
        }
        Ok(Some(proxy_config))
    }

    /// Whether a client that takes torrents by type cannot take one now (a
    /// Weaver older than torrents need). Only Weavers are asked; a client
    /// that cannot be built is left for the submit path to report.
    async fn client_refuses_torrents(&self, config: &DownloadClientConfig) -> bool {
        if !config.client_type.eq_ignore_ascii_case("weaver") {
            return false;
        }
        let Ok(proxy_config) = self.proxy_for_download_client(config).await else {
            return false;
        };
        let Ok(client) = Self::client_from_config(
            config,
            self.staged_nzb_store.clone(),
            self.staged_nzb_pipeline_limit.clone(),
            self.plugin_provider.as_ref(),
            self.feedback_read_timeout,
            proxy_config.as_ref(),
            &self.weaver,
        ) else {
            return false;
        };
        client.torrent_refusal().await.is_some()
    }

    fn client_from_config(
        config: &DownloadClientConfig,
        staged_nzb_store: Arc<dyn StagedNzbStore>,
        staged_nzb_pipeline_limit: Arc<Semaphore>,
        plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
        feedback_read_timeout: Duration,
        proxy_config: Option<&ProxyConfig>,
        weaver: &super::weaver::WeaverShared,
    ) -> AppResult<Arc<dyn DownloadClient>> {
        // A client this host speaks to itself is never handed to a plugin: its
        // address and credentials are for the native client only.
        if !scryer_application::NATIVE_DOWNLOAD_CLIENT_TYPES.contains(&config.client_type.as_str())
            && let Some(provider) = plugin_provider
            && let Some(client) = provider.client_for_config_with_proxy(config, proxy_config)
        {
            return Ok(Self::wrap_feedback_client(client, feedback_read_timeout));
        }

        // Native clients build their own reqwest client, so the proxy has to be
        // attached here rather than in the plugin HTTP host. A tunnel fails to
        // build, which stops the client being created at all rather than
        // creating one that egresses directly.
        let http_client = native_download_client_http_client(&config.name, proxy_config)?;

        let client = match config.client_type.as_str() {
            "nzbget" => {
                let parsed_config = parse_download_client_config_json(&config.config_json)?;
                let base_url =
                    resolve_download_client_base_url(&parsed_config).ok_or_else(|| {
                        AppError::validation_refused(
                            crate::error_reasons::DownloadClientReason::BaseUrlInvalid,
                            format!("download client {} has no valid base URL", config.id),
                        )
                    })?;
                let username = read_config_string(&parsed_config, &["username"]);
                let password = read_config_string(&parsed_config, &["password"]);
                let dupe_mode = read_config_string(&parsed_config, &["dupe_mode", "dupeMode"])
                    .unwrap_or_else(|| "SCORE".to_string());
                let client = NzbgetDownloadClient::with_staged_nzb_store(
                    base_url,
                    username,
                    password,
                    dupe_mode,
                    staged_nzb_store,
                    staged_nzb_pipeline_limit,
                )
                .with_http_client(http_client);
                Self::wrap_feedback_client(Arc::new(client), feedback_read_timeout)
            }
            "sabnzbd" => {
                let parsed_config = parse_download_client_config_json(&config.config_json)?;
                let base_url =
                    resolve_download_client_base_url(&parsed_config).ok_or_else(|| {
                        AppError::validation_refused(
                            crate::error_reasons::DownloadClientReason::BaseUrlInvalid,
                            format!("download client {} has no valid base URL", config.id),
                        )
                    })?;
                let api_key = read_config_string(&parsed_config, &["api_key", "apiKey", "apikey"]);
                let username = read_config_string(&parsed_config, &["username"]);
                let password = read_config_string(&parsed_config, &["password"]);
                if api_key.is_none() && (username.is_none() || password.is_none()) {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::DownloadClientReason::CredentialsRequired,
                        format!(
                            "download client {} (sabnzbd) requires an API key or username/password",
                            config.id
                        ),
                    ));
                }
                let client = SabnzbdDownloadClient::with_auth_and_staged_nzb_store(
                    base_url,
                    api_key,
                    username,
                    password,
                    staged_nzb_store,
                    staged_nzb_pipeline_limit,
                )
                .with_http_client(http_client);
                Self::wrap_feedback_client(Arc::new(client), feedback_read_timeout)
            }
            super::infinidysk::CLIENT_TYPE => {
                let client = super::InfinidyskDownloadClient::for_config(config, http_client)?;
                Self::wrap_feedback_client(Arc::new(client), feedback_read_timeout)
            }
            "weaver" => {
                let mut client = WeaverDownloadClient::from_config_with_staged_nzb_store(
                    config,
                    staged_nzb_store,
                    staged_nzb_pipeline_limit,
                )?
                .with_http_client(http_client)
                .with_version_cache(weaver.versions.clone());
                if let Some(links) = &weaver.links {
                    client = client.linked_through(links, &config.id, proxy_config)?;
                }
                Self::wrap_feedback_client(Arc::new(client), feedback_read_timeout)
            }
            "http" => {
                let client = HttpDownloadClient::for_config(config, proxy_config, http_client)?;
                Self::wrap_feedback_client(Arc::new(client), feedback_read_timeout)
            }
            super::torbox::client::CLIENT_TYPE => {
                let client = super::torbox::TorboxDownloadClient::for_config(
                    config,
                    proxy_config,
                    http_client,
                )?;
                Self::wrap_feedback_client(Arc::new(client), feedback_read_timeout)
            }
            _ => {
                return Err(AppError::validation_refused(
                    crate::error_reasons::DownloadClientReason::TypeUnsupported,
                    format!(
                        "unsupported download client type '{}' for config {}",
                        config.client_type, config.id
                    ),
                ));
            }
        };

        Ok(client)
    }

    async fn resolve_client_for_queue_action(
        &self,
        id: &str,
        is_history: bool,
    ) -> AppResult<Option<Arc<dyn DownloadClient>>> {
        let configs = self.list_enabled_clients_by_priority().await?;
        if configs.is_empty() {
            return Ok(None);
        }

        let mut clients = Vec::new();
        for config in configs {
            let proxy_config = match self.proxy_for_download_client(&config).await {
                Ok(proxy_config) => proxy_config,
                Err(error) => {
                    warn!(
                        routing_mode = "automatic",
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        error = %error,
                        "download client skipped while routing queue action: assigned proxy is unusable"
                    );
                    continue;
                }
            };
            match Self::client_from_config(
                &config,
                self.staged_nzb_store.clone(),
                self.staged_nzb_pipeline_limit.clone(),
                self.plugin_provider.as_ref(),
                self.feedback_read_timeout,
                proxy_config.as_ref(),
                &self.weaver,
            ) {
                Ok(client) => clients.push((config, client)),
                Err(error) => {
                    warn!(
                        routing_mode = "automatic",
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        error = %error,
                        "download client skipped while routing queue action"
                    );
                }
            }
        }

        if clients.is_empty() {
            return Ok(None);
        }

        for (config, client) in &clients {
            let items = if is_history {
                client.list_history().await
            } else {
                client.list_queue().await
            };

            match items {
                Ok(items) => {
                    if items.iter().any(|item| item.download_client_item_id == id) {
                        return Ok(Some(Arc::clone(client)));
                    }
                }
                Err(error) => {
                    warn!(
                        routing_mode = "automatic",
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        queue_item_id = id,
                        history = is_history,
                        error = %error,
                        "failed to inspect download client while routing queue action"
                    );
                }
            }
        }

        if clients.len() == 1 {
            return Ok(Some(Arc::clone(&clients[0].1)));
        }

        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::ItemNotFound,
            format!("download client item not found: {id}"),
        ))
    }

    async fn resolve_client_for_id(
        &self,
        client_id: &str,
    ) -> AppResult<Option<Arc<dyn DownloadClient>>> {
        let normalized = client_id.trim();
        if normalized.is_empty() {
            return Ok(None);
        }

        let configs = self.list_enabled_clients_by_priority().await?;
        for config in configs {
            if config.id != normalized {
                continue;
            }

            let proxy_config = self.proxy_for_download_client(&config).await?;
            return Self::client_from_config(
                &config,
                self.staged_nzb_store.clone(),
                self.staged_nzb_pipeline_limit.clone(),
                self.plugin_provider.as_ref(),
                self.feedback_read_timeout,
                proxy_config.as_ref(),
                &self.weaver,
            )
            .map(Some);
        }

        Ok(None)
    }

    /// The folders a client writes finished downloads under, as paths on this
    /// host: the last it gave when it does not answer now, `None` when it
    /// never did.
    async fn read_output_folders(&self, client_id: &str) -> Option<Arc<[String]>> {
        match self.get_client_status_for_client_id(client_id).await {
            Ok(status) => {
                let output_folders: Arc<[String]> = status.remote_output_roots.into();
                self.lock_known_output_folders()
                    .insert(client_id.to_string(), Arc::clone(&output_folders));
                Some(output_folders)
            }
            Err(error) => {
                debug!(
                    client_id,
                    error = %error,
                    "download client does not say which folders it writes under"
                );
                self.lock_known_output_folders().get(client_id).cloned()
            }
        }
    }

    fn lock_known_output_folders(
        &self,
    ) -> std::sync::MutexGuard<'_, HashMap<String, Arc<[String]>>> {
        self.known_output_folders
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    async fn resolve_client_for_type(
        &self,
        client_type: &str,
    ) -> AppResult<Option<Arc<dyn DownloadClient>>> {
        let normalized = client_type.trim();
        if normalized.is_empty() {
            return Ok(None);
        }

        let configs = self.list_enabled_clients_by_priority().await?;
        if configs.is_empty() {
            return Ok(None);
        }

        for config in configs {
            if !config.client_type.eq_ignore_ascii_case(normalized) {
                continue;
            }

            let proxy_config = self.proxy_for_download_client(&config).await?;
            return Self::client_from_config(
                &config,
                self.staged_nzb_store.clone(),
                self.staged_nzb_pipeline_limit.clone(),
                self.plugin_provider.as_ref(),
                self.feedback_read_timeout,
                proxy_config.as_ref(),
                &self.weaver,
            )
            .map(Some);
        }

        Ok(None)
    }
}

#[async_trait]
impl DownloadClient for PrioritizedDownloadClientRouter {
    async fn discover_categories(&self, client_id: &str) -> AppResult<Option<Vec<String>>> {
        let client = self
            .resolve_client_for_id(client_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::DownloadClientReason::Unavailable,
                    "download client is missing or disabled",
                )
            })?;
        client.discover_categories(client_id).await
    }

    async fn indexer_grab_clients(
        &self,
        title: &scryer_domain::Title,
        indexer_id: Option<&str>,
        source_kind: DownloadSourceKind,
    ) -> AppResult<Vec<scryer_application::IndexerGrabClient>> {
        let indexer = if let Some(id) = indexer_id {
            let repository = self.indexer_configs.as_ref().ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::IndexerReason::RoutingUnavailable,
                    "indexer routing is unavailable",
                )
            })?;
            Some(repository.get_by_id(id).await?.ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::IndexerReason::NotFound,
                    format!("indexer {id} no longer exists"),
                )
            })?)
        } else {
            None
        };
        let mapped = indexer
            .as_ref()
            .and_then(|value| value.download_client_id.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let selection = self.list_clients_for_title(title).await?;
        let mut eligible = Vec::new();
        for config in &selection.clients {
            if mapped.is_some_and(|id| id != config.id)
                || !Self::config_accepts_source_kind(
                    config,
                    source_kind,
                    self.plugin_provider.as_ref(),
                )
            {
                continue;
            }
            if matches!(
                source_kind,
                DownloadSourceKind::TorrentFile | DownloadSourceKind::MagnetUri
            ) && self.client_refuses_torrents(config).await
            {
                continue;
            }
            let category = self
                .routing_entry_for_client(title, &config.id)
                .await?
                .and_then(|entry| entry.category);
            eligible.push(scryer_application::IndexerGrabClient {
                id: config.id.clone(),
                name: config.name.clone(),
                category,
                mapped: mapped.is_some(),
            });
        }
        if eligible.is_empty() {
            return Err(AppError::validation_refused(crate::error_reasons::DownloadClientReason::NoRoutableClient, match mapped {
                Some(id) => format!("Indexer mapping requires client {id}, which is missing, disabled, incompatible, or excluded by routing. Update the indexer mapping or client routing."),
                None => "No enabled compatible download client is allowed by routing. Configure a download client or update routing.".into(),
            }));
        }
        Ok(eligible)
    }

    /// Resolve the release's file without submitting it (D17).
    ///
    /// The indexer resolves the artifact exactly as the submit path resolves
    /// it, so an assigned proxy or a private tracker's own grab flow still
    /// owns the fetch. A staged NZB is read back and released, because a
    /// browser download hands the operator bytes rather than a client a file.
    /// A magnet comes back as-is; refusing it belongs to the caller, which
    /// knows the release title to name in the message.
    async fn fetch_release_artifact(
        &self,
        request: &IndexerArtifactResolutionRequest,
    ) -> AppResult<ResolvedDownloadArtifact> {
        let Some(resolver) = self.indexer_artifact_resolver.as_ref() else {
            return Err(AppError::validation_refused(
                crate::error_reasons::ArtifactReason::ResolverUnavailable,
                "artifact download is not supported: no indexer artifact resolver is wired"
                    .to_string(),
            ));
        };
        if request.source_url.trim().is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::ArtifactReason::Required,
                "release has no download artifact to fetch".to_string(),
            ));
        }
        let prepared = resolver.resolve_artifact(request).await?;
        match prepared {
            PreparedIndexerArtifact::Resolved(artifact) => Ok(artifact),
            PreparedIndexerArtifact::StagedNzb(lease) => {
                let staged_nzb = lease.staged_nzb().clone();
                let bytes = read_staged_nzb_bytes(&staged_nzb).await;
                drop(lease);
                self.delete_staged_nzb(Some(&staged_nzb), "browser_download_served")
                    .await;
                Ok(ResolvedDownloadArtifact::Nzb {
                    password_candidates: Default::default(),
                    bytes: bytes?.into(),
                    file_name: None,
                    content_type: None,
                })
            }
        }
    }

    async fn observe_download(
        &self,
        locator: &scryer_application::ClientJobLocator,
        offset: usize,
    ) -> AppResult<scryer_application::DownloadClientObservation> {
        use scryer_application::DownloadClientObservation;
        let clients = self.list_enabled_clients_by_priority_excluding(&[]).await?;
        let Some(config) = clients.iter().find(|config| {
            locator.client_id.as_deref() == Some(config.id.as_str())
                && config
                    .client_type
                    .eq_ignore_ascii_case(&locator.client_type)
        }) else {
            // A client that no longer exists at all can hold nothing: the job
            // is authoritatively absent. A client that exists but is disabled
            // may still hold it, so that stays unknown.
            let deleted = match locator.client_id.as_deref() {
                Some(client_id) => !self
                    .download_client_configs
                    .list(None)
                    .await?
                    .iter()
                    .any(|config| config.id == client_id),
                None => false,
            };
            if deleted {
                return Ok(DownloadClientObservation::Absent);
            }
            return Ok(DownloadClientObservation::Unknown {
                reason: "original download client is unavailable or ambiguous".into(),
                next_history_offset: offset,
            });
        };
        for kind in [
            DownloadFeedbackReadKind::Queue,
            DownloadFeedbackReadKind::History,
        ] {
            if self.feedback_backoff_remaining(config, kind).is_some() {
                return Ok(DownloadClientObservation::Unknown {
                    reason: "original download client is in feedback backoff".into(),
                    next_history_offset: offset,
                });
            }
        }
        let proxy_config = self.proxy_for_download_client(config).await?;
        let client = Self::client_from_config(
            config,
            self.staged_nzb_store.clone(),
            self.staged_nzb_pipeline_limit.clone(),
            self.plugin_provider.as_ref(),
            self.feedback_read_timeout,
            proxy_config.as_ref(),
            &self.weaver,
        )?;
        let started = Instant::now();
        let mut observation = match client.observe_download(locator, offset).await {
            Ok(observation) => observation,
            Err(error) => {
                self.record_feedback_read_failure(
                    config,
                    DownloadFeedbackReadKind::History,
                    started.elapsed(),
                );
                return Err(error);
            }
        };
        if let DownloadClientObservation::Present(item) = &mut observation {
            item.client_id.clone_from(&config.id);
            item.client_name.clone_from(&config.name);
            item.client_type.clone_from(&config.client_type);
        }
        Ok(observation)
    }

    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        if let Some(client_id) = request.pinned_download_client_id.as_deref() {
            let source_kind = request.source_kind.ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::DownloadClientReason::ReleaseProtocolRequired,
                    "a selected client requires a release protocol",
                )
            })?;
            let eligible = self
                .indexer_grab_clients(&request.title, request.indexer_id.as_deref(), source_kind)
                .await?;
            if !eligible.iter().any(|client| client.id == client_id) {
                return Err(AppError::validation_refused(
                    crate::error_reasons::DownloadClientReason::RoutingStale,
                    "Selected download client is no longer eligible. Refresh routing and retry.",
                ));
            }
        }
        // Load indexer provenance for the current indexer-to-client mapping.
        let indexer_config = match self.load_indexer_config_for_submission(request).await {
            Ok(indexer_config) => indexer_config,
            Err(error) => {
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "indexer_lookup_failure")
                    .await;
                return Err(error.into_download_submit_unavailable());
            }
        };
        let mapped_client_id = indexer_config
            .as_ref()
            .and_then(|config| config.download_client_id.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if let (Some(selected), Some(mapped)) = (
            request.pinned_download_client_id.as_deref(),
            mapped_client_id,
        ) && selected != mapped
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::IndexerReason::MappingChanged,
                "indexer mapping changed; refresh routing and retry",
            ));
        }
        let request = match self
            .prepare_download_request(request, indexer_config.as_ref())
            .await
        {
            Ok(request) => request,
            Err(error) => {
                if error.is_download_source_gone() {
                    self.delete_staged_nzb(request.staged_nzb.as_ref(), "artifact_source_gone")
                        .await;
                    return Err(error);
                }
                if error.is_indexer_monthly_limit_refusal() {
                    // The indexer was never asked, so this is not a routing
                    // failure of the mapped client.
                    self.delete_staged_nzb(
                        request.staged_nzb.as_ref(),
                        "artifact_indexer_limit_reached",
                    )
                    .await;
                    return Err(error);
                }
                if let (Some(indexer), Some(mapped_client_id)) =
                    (indexer_config.as_ref(), mapped_client_id)
                {
                    return Err(self
                        .mapped_routing_failure_with_cleanup(
                            request.staged_nzb.as_ref(),
                            indexer,
                            None,
                            mapped_client_id,
                            "artifact",
                            format!("indexer artifact resolution failed: {error}"),
                        )
                        .await);
                }
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "proxy_resolution_failure")
                    .await;
                return Err(error.into_download_submit_unavailable());
            }
        };
        let request = &request;
        // Keep the category gate for callers that supply NZB bytes directly.
        // Fetched NZBs are validated and staged at the indexer boundary.
        if let Some(ResolvedDownloadArtifact::Nzb { bytes, .. }) =
            request.resolved_download_artifact.as_ref()
        {
            let head_len = bytes.len().min(scryer_application::NZB_HEAD_PROBE_BYTES);
            if let Err(error) = scryer_application::enforce_nzb_category_gate(
                &bytes[..head_len],
                request
                    .search_facet
                    .as_ref()
                    .unwrap_or(&request.title.facet),
            ) {
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "nzb_category_rejected")
                    .await;
                return Err(error);
            }
        }
        let resolved_artifact_kind = Self::request_artifact_kind(request);
        let selection = match self.list_clients_for_title(&request.title).await {
            Ok(configs) => configs,
            Err(error) => {
                warn!(
                    error = %error,
                    title = request.title.name.as_str(),
                    facet = ?request.title.facet,
                    "failed to load prioritized download clients"
                );
                if let Some(mapped_client_id) = mapped_client_id {
                    let indexer = indexer_config
                        .as_ref()
                        .expect("mapped client requires indexer configuration");
                    return Err(self
                        .mapped_routing_failure_with_cleanup(
                            request.staged_nzb.as_ref(),
                            indexer,
                            None,
                            mapped_client_id,
                            "unknown",
                            format!("effective client policy could not be loaded: {error}"),
                        )
                        .await);
                }
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "client_policy_failure")
                    .await;
                return Err(error.into_download_submit_unavailable());
            }
        };

        let mut clients = if let Some(pinned_client_id) = request
            .pinned_download_client_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            // The explicit choice was checked against current mappings and routing
            // before preparing the submission.
            let Some(config) = selection
                .all_clients
                .iter()
                .find(|config| config.id == pinned_client_id)
            else {
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "pinned_client_missing")
                    .await;
                return Err(AppError::validation_refused(
                    crate::error_reasons::DownloadClientReason::NotFound,
                    format!("download client {pinned_client_id} does not exist"),
                ));
            };
            if !config.is_enabled {
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "pinned_client_disabled")
                    .await;
                return Err(AppError::validation_refused(
                    crate::error_reasons::DownloadClientReason::Disabled,
                    format!("download client {} is disabled", config.name),
                ));
            }
            vec![config.clone()]
        } else if let Some(mapped_client_id) = mapped_client_id {
            let indexer = indexer_config
                .as_ref()
                .expect("mapped client requires indexer configuration");
            let scope = Self::routing_scope_label(selection.routing.as_ref());
            let Some(config) = selection
                .all_clients
                .iter()
                .find(|config| config.id == mapped_client_id)
            else {
                return Err(self
                    .mapped_routing_failure_with_cleanup(
                        request.staged_nzb.as_ref(),
                        indexer,
                        None,
                        mapped_client_id,
                        scope,
                        "mapped download client does not exist",
                    )
                    .await);
            };
            if !config.is_enabled {
                return Err(self
                    .mapped_routing_failure_with_cleanup(
                        request.staged_nzb.as_ref(),
                        indexer,
                        Some(config),
                        mapped_client_id,
                        scope,
                        "mapped download client is globally disabled",
                    )
                    .await);
            }
            let enabled_in_scope = selection
                .routing
                .as_ref()
                .map(|routing| {
                    routing
                        .routing_object
                        .get(mapped_client_id)
                        .map(|entry| Self::read_bool(entry.get("enabled"), true))
                        .unwrap_or(matches!(routing.scope, DownloadClientRoutingScope::Facet))
                })
                .unwrap_or(true);
            if !enabled_in_scope {
                return Err(self
                    .mapped_routing_failure_with_cleanup(
                        request.staged_nzb.as_ref(),
                        indexer,
                        Some(config),
                        mapped_client_id,
                        scope,
                        "mapped download client is disabled in the effective scope",
                    )
                    .await);
            }
            vec![config.clone()]
        } else {
            if let Some(disabled_scope) = selection.disabled_scope {
                let message = match disabled_scope {
                    DownloadClientRoutingScope::Library => format!(
                        "no download client enabled for library {}",
                        request.title.library_id
                    ),
                    DownloadClientRoutingScope::Facet => {
                        "no download client enabled for this facet".to_string()
                    }
                };
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "scope_routing_unavailable")
                    .await;
                return Err(AppError::download_submit_unavailable(message));
            }

            let clients = selection.clients;
            if clients.is_empty() {
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "no_enabled_clients")
                    .await;
                return Err(AppError::download_submit_unavailable(
                    "no enabled download clients configured",
                ));
            }
            match self.retain_unblocked_clients(clients).await {
                Ok(clients) => clients,
                Err(error) => {
                    self.delete_staged_nzb(request.staged_nzb.as_ref(), "all_clients_blocked")
                        .await;
                    return Err(error);
                }
            }
        };

        if let Some(artifact_kind) = resolved_artifact_kind {
            clients.retain(|config| {
                let compatible = Self::config_accepts_artifact_kind(
                    config,
                    artifact_kind,
                    self.plugin_provider.as_ref(),
                );
                if !compatible {
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        artifact_kind = Self::artifact_kind_label(artifact_kind),
                        "download client skipped because it cannot accept the resolved artifact"
                    );
                }
                compatible
            });

            if clients.is_empty() {
                if let Some(mapped_client_id) = mapped_client_id {
                    let indexer = indexer_config
                        .as_ref()
                        .expect("mapped client requires indexer configuration");
                    let mapped_client = selection
                        .all_clients
                        .iter()
                        .find(|config| config.id == mapped_client_id);
                    return Err(self
                        .mapped_routing_failure_with_cleanup(
                            request.staged_nzb.as_ref(),
                            indexer,
                            mapped_client,
                            mapped_client_id,
                            Self::routing_scope_label(selection.routing.as_ref()),
                            format!(
                                "mapped download client cannot accept the resolved {}",
                                Self::artifact_kind_label(artifact_kind)
                            ),
                        )
                        .await);
                }
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "artifact_incompatible")
                    .await;
                return Err(AppError::download_submit_unavailable(format!(
                    "no enabled download client can accept the resolved {}",
                    Self::artifact_kind_label(artifact_kind)
                )));
            }
        } else if let Some(source_kind) = Self::request_source_kind(request) {
            clients.retain(|config| {
                let compatible = Self::config_accepts_source_kind(
                    config,
                    source_kind,
                    self.plugin_provider.as_ref(),
                );
                if !compatible {
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        source_kind = source_kind.as_str(),
                        "download client skipped because it cannot handle this release type"
                    );
                }
                compatible
            });

            if clients.is_empty() {
                if let Some(mapped_client_id) = mapped_client_id {
                    let indexer = indexer_config
                        .as_ref()
                        .expect("mapped client requires indexer configuration");
                    let mapped_client = selection
                        .all_clients
                        .iter()
                        .find(|config| config.id == mapped_client_id);
                    return Err(self
                        .mapped_routing_failure_with_cleanup(
                            request.staged_nzb.as_ref(),
                            indexer,
                            mapped_client,
                            mapped_client_id,
                            Self::routing_scope_label(selection.routing.as_ref()),
                            format!(
                                "mapped download client cannot handle {} releases",
                                Self::source_kind_label(source_kind)
                            ),
                        )
                        .await);
                }
                self.delete_staged_nzb(request.staged_nzb.as_ref(), "source_kind_incompatible")
                    .await;
                return Err(AppError::download_submit_unavailable(format!(
                    "no enabled download client can handle {} releases",
                    Self::source_kind_label(source_kind)
                )));
            }
        }

        if let Some(http) = request.http.as_ref() {
            clients.retain(|config| {
                let capabilities = scryer_application::http_capabilities_for_client(
                    &config.client_type,
                    self.plugin_provider.as_ref(),
                );
                let compatible = capabilities
                    .as_ref()
                    .is_some_and(|capabilities| http_client_accepts_release(capabilities, &http.release));
                if !compatible {
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        provider = http.release.provider.as_str(),
                        offered_transports = ?http.release.offered_transports(),
                        "download client skipped because it declares none of the transports this HTTP release offers"
                    );
                }
                compatible
            });
            if clients.is_empty() {
                if let Some(mapped_client_id) = mapped_client_id {
                    let indexer = indexer_config
                        .as_ref()
                        .expect("mapped client requires indexer configuration");
                    let mapped_client = selection
                        .all_clients
                        .iter()
                        .find(|config| config.id == mapped_client_id);
                    return Err(Self::mapped_routing_failure(
                        indexer,
                        mapped_client,
                        mapped_client_id,
                        Self::routing_scope_label(selection.routing.as_ref()),
                        format!(
                            "mapped download client declares none of the transports this HTTP release offers ({})",
                            http_transport_labels(&http.release.offered_transports())
                        ),
                    ));
                }
                return Err(AppError::download_submit_unavailable(format!(
                    "no enabled download client declares a transport this HTTP release offers ({})",
                    http_transport_labels(&http.release.offered_transports())
                )));
            }
        }

        let mut last_error: Option<AppError> = None;
        // A client that cannot carry this payload, kept apart from failures
        // another attempt could clear.
        let mut payload_refusal: Option<AppError> = None;
        let staged_nzb = if let Some(staged_nzb) = request.staged_nzb.clone() {
            if let Err(error) = self
                .staged_nzb_store
                .mark_artifact_active(&staged_nzb.compressed_path)
            {
                if let (Some(indexer), Some(mapped_client_id)) =
                    (indexer_config.as_ref(), mapped_client_id)
                {
                    return Err(self
                        .mapped_routing_failure_with_cleanup(
                            Some(&staged_nzb),
                            indexer,
                            clients.first(),
                            mapped_client_id,
                            Self::routing_scope_label(selection.routing.as_ref()),
                            format!("staged NZB could not be activated: {error}"),
                        )
                        .await);
                }
                self.delete_staged_nzb(Some(&staged_nzb), "staged_nzb_activation_failure")
                    .await;
                return Err(error.into_download_submit_unavailable());
            }
            Some(super::StagedNzbLease {
                staged_nzb,
                self_staged: false,
                store: self.staged_nzb_store.clone(),
                _permit: None,
            })
        } else {
            None
        };
        for config in clients {
            info!(
                routing_mode = if mapped_client_id.is_some() {
                    "mapped"
                } else {
                    "automatic"
                },
                indexer_id = indexer_config
                    .as_ref()
                    .map(|indexer| indexer.id.as_str())
                    .unwrap_or(""),
                indexer_name = indexer_config
                    .as_ref()
                    .map(|indexer| indexer.name.as_str())
                    .unwrap_or(""),
                client_id = config.id.as_str(),
                client_name = config.name.as_str(),
                client_type = config.client_type.as_str(),
                effective_scope = Self::routing_scope_label(selection.routing.as_ref()),
                "selected download client route"
            );
            // Fail-closed: a selected client whose proxy will not resolve is a
            // routing failure, not a client to use unproxied.
            let proxy_config = self.proxy_for_download_client(&config).await?;
            debug!(
                client_id = config.id.as_str(),
                stage = "proxy_resolved",
                "download client submit stage"
            );
            let client = match Self::client_from_config(
                &config,
                self.staged_nzb_store.clone(),
                self.staged_nzb_pipeline_limit.clone(),
                self.plugin_provider.as_ref(),
                self.feedback_read_timeout,
                proxy_config.as_ref(),
                &self.weaver,
            ) {
                Ok(client) => client,
                Err(error) => {
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        error = %error,
                        "download client skipped due to invalid configuration"
                    );
                    if let Some(mapped_client_id) = mapped_client_id {
                        self.delete_staged_nzb(
                            staged_nzb.as_ref().map(|lease| &lease.staged_nzb),
                            "mapped_client_config_failure",
                        )
                        .await;
                        let indexer = indexer_config
                            .as_ref()
                            .expect("mapped client requires indexer configuration");
                        return Err(Self::mapped_routing_failure(
                            indexer,
                            Some(&config),
                            mapped_client_id,
                            Self::routing_scope_label(selection.routing.as_ref()),
                            format!("download client configuration could not be built: {error}"),
                        ));
                    }
                    last_error = Some(error);
                    continue;
                }
            };

            // A client that takes torrents by type but cannot now (a Weaver
            // older than torrents need) is not selected for a torrent: the
            // next client is tried. A mapped one answers with its refusal.
            if matches!(
                Self::request_artifact_kind(request),
                Some(DownloadArtifactKind::MagnetUri | DownloadArtifactKind::TorrentBytes)
            ) && let Some(refusal) = client.torrent_refusal().await
            {
                warn!(
                    client_id = config.id.as_str(),
                    client_name = config.name.as_str(),
                    client_type = config.client_type.as_str(),
                    reason = refusal.validation_reason().unwrap_or_default(),
                    "download client skipped for a torrent it cannot take"
                );
                if mapped_client_id.is_some() {
                    return Err(refusal);
                }
                last_error = Some(refusal);
                continue;
            }

            let (effective_request, resolved_seed_goals) = match self
                .apply_selected_client_routing(request, &config.id)
                .await
            {
                Ok((mut effective_request, resolved_seed_goals)) => {
                    if (Self::is_native_nzb_client_type(&config.client_type)
                        || Self::is_native_two_family_client_type(&config.client_type))
                        && Self::request_uses_nzb_payload(&effective_request)
                        && let Some(staged_nzb) = staged_nzb.as_ref()
                    {
                        effective_request.staged_nzb = Some(staged_nzb.staged_nzb.clone());
                    }
                    (effective_request, resolved_seed_goals)
                }
                Err(error) => {
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        error = %error,
                        "download client skipped because routing configuration could not be resolved"
                    );
                    if let Some(mapped_client_id) = mapped_client_id {
                        self.delete_staged_nzb(
                            staged_nzb.as_ref().map(|lease| &lease.staged_nzb),
                            "mapped_routing_failure",
                        )
                        .await;
                        let indexer = indexer_config
                            .as_ref()
                            .expect("mapped client requires indexer configuration");
                        return Err(Self::mapped_routing_failure(
                            indexer,
                            Some(&config),
                            mapped_client_id,
                            Self::routing_scope_label(selection.routing.as_ref()),
                            format!("effective routing settings could not be resolved: {error}"),
                        ));
                    }
                    last_error = Some(error);
                    continue;
                }
            };

            let mut effective_request = effective_request;
            if let Some(http) = effective_request.http.as_mut() {
                let declared = scryer_application::http_capabilities_for_client(
                    &config.client_type,
                    self.plugin_provider.as_ref(),
                )
                .map(|capabilities| client_http_transports(&capabilities))
                .unwrap_or_default();
                http.selected.transport_preference = narrow_http_transport_preference(
                    &http.selected.transport_preference,
                    &declared,
                );
                if http.selected.transport_preference.is_empty() {
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        offered_transports = ?http.release.offered_transports(),
                        declared_transports = ?declared,
                        "download client skipped because no offered HTTP transport is one it declared"
                    );
                    last_error = Some(AppError::download_submit_unavailable(format!(
                        "download client {} declares none of the transports this HTTP release offers ({})",
                        config.name,
                        http_transport_labels(&http.release.offered_transports())
                    )));
                    continue;
                }
            }

            debug!(
                client_id = config.id.as_str(),
                staged_nzb = effective_request.staged_nzb.is_some(),
                stage = "routing_applied",
                "download client submit stage"
            );
            let submit_result = client.submit_download(&effective_request).await;
            debug!(
                client_id = config.id.as_str(),
                accepted = submit_result.is_ok(),
                stage = "client_returned",
                "download client submit stage"
            );
            match submit_result {
                Ok(result) => {
                    // Read before the staged copy goes; the client has its own.
                    let grabbed_file_names = grabbed_long_file_names(&effective_request).await;
                    self.delete_staged_nzb(
                        staged_nzb.as_ref().map(|lease| &lease.staged_nzb),
                        "submit_success",
                    )
                    .await;
                    let mut grab = DownloadGrabResult {
                        download_id: effective_request.download_id,
                        job_id: result.job_id,
                        client_id: Some(config.id.clone()),
                        client_type: config.client_type.clone(),
                        info_hash: result
                            .info_hash
                            .or_else(|| resolved_v1_info_hash(&effective_request)),
                        seed_goals: None,
                        grabbed_file_names,
                    };
                    grab.seed_goals =
                        Self::persisted_seed_goals(&effective_request, &grab, &resolved_seed_goals);
                    return Ok(grab);
                }
                Err(error) => {
                    if let Some(mapped_client_id) = mapped_client_id {
                        if error.is_download_submit_ambiguous() {
                            warn!(
                                routing_mode = "mapped",
                                indexer_id = indexer_config
                                    .as_ref()
                                    .map(|indexer| indexer.id.as_str())
                                    .unwrap_or("unknown"),
                                indexer_name = indexer_config
                                    .as_ref()
                                    .map(|indexer| indexer.name.as_str())
                                    .unwrap_or("unknown"),
                                client_id = config.id.as_str(),
                                client_name = config.name.as_str(),
                                client_type = config.client_type.as_str(),
                                effective_scope = Self::routing_scope_label(selection.routing.as_ref()),
                                failure_reason = %error,
                                failover = false,
                                "mapped download client submit is ambiguous; preserving ambiguity without fallback"
                            );
                            self.delete_staged_nzb(
                                staged_nzb.as_ref().map(|lease| &lease.staged_nzb),
                                "mapped_ambiguous_submit",
                            )
                            .await;
                            return Err(error.with_ambiguous_download_submission_client(
                                Some(config.id.clone()),
                                config.client_type.clone(),
                            ));
                        }
                        warn!(
                            routing_mode = "mapped",
                            indexer_id = indexer_config
                                .as_ref()
                                .map(|indexer| indexer.id.as_str())
                                .unwrap_or("unknown"),
                            indexer_name = indexer_config
                                .as_ref()
                                .map(|indexer| indexer.name.as_str())
                                .unwrap_or("unknown"),
                            client_id = config.id.as_str(),
                            client_name = config.name.as_str(),
                            client_type = config.client_type.as_str(),
                            effective_scope = Self::routing_scope_label(selection.routing.as_ref()),
                            failure_reason = %error,
                            failover = false,
                            "mapped download client enqueue failed without fallback"
                        );
                        self.delete_staged_nzb(
                            staged_nzb.as_ref().map(|lease| &lease.staged_nzb),
                            "mapped_submit_failure",
                        )
                        .await;
                        // The mapped client was reached and answered under a
                        // named condition: a refusal, a limit that clears
                        // with time, a missing item or a rejected key. The
                        // caller gets that answer, code and facts intact, as
                        // an automatic route returns it; the route is in the
                        // log line above.
                        if error.validation_reason().is_some()
                            || matches!(
                                error,
                                AppError::NotFoundReason { .. }
                                    | AppError::UnauthorizedReason { .. }
                                    | AppError::TemporaryUnavailable {
                                        reason: Some(_),
                                        ..
                                    }
                            )
                        {
                            return Err(error);
                        }
                        let indexer = indexer_config
                            .as_ref()
                            .expect("mapped client requires indexer configuration");
                        return Err(Self::mapped_routing_failure(
                            indexer,
                            Some(&config),
                            mapped_client_id,
                            Self::routing_scope_label(selection.routing.as_ref()),
                            format!("download submission failed: {error}"),
                        ));
                    }
                    match DownloadSubmitRefusal::of_validation(&error) {
                        Some(DownloadSubmitRefusal::PayloadTooLargeForClient) => {
                            warn!(
                                client_id = config.id.as_str(),
                                client_name = config.name.as_str(),
                                client_type = config.client_type.as_str(),
                                reason = error.validation_reason().unwrap_or_default(),
                                error = %error,
                                "download client cannot carry this payload; trying the next client"
                            );
                            payload_refusal = Some(error);
                            continue;
                        }
                        None => {}
                    }
                    // A built-in client names what went wrong as a typed
                    // failure (a rejected key, an unreachable host); the next
                    // client may still take the release, as it did when those
                    // failures were untyped.
                    // An unreadable Weaver reply fails over as it did
                    // before it carried a reason.
                    let should_failover = matches!(
                        error,
                        AppError::Repository(_)
                            | AppError::RepositoryFailure { .. }
                            | AppError::DownloadSubmitUnavailable(_)
                            | AppError::PluginFailed { .. }
                    ) || matches!(
                        &error,
                        AppError::RepositoryFailed { reason, .. }
                            if crate::error_reasons::WeaverReplyReason::parse(reason).is_some()
                    );
                    warn!(
                        client_id = config.id.as_str(),
                        client_name = config.name.as_str(),
                        client_type = config.client_type.as_str(),
                        error = %error,
                        failover = should_failover,
                        "download client enqueue failed"
                    );
                    if should_failover {
                        last_error = Some(error);
                        continue;
                    }
                    self.delete_staged_nzb(
                        staged_nzb.as_ref().map(|lease| &lease.staged_nzb),
                        "submit_failure",
                    )
                    .await;
                    if error.is_download_submit_ambiguous() {
                        return Err(error.with_ambiguous_download_submission_client(
                            Some(config.id.clone()),
                            config.client_type.clone(),
                        ));
                    }
                    return Err(error);
                }
            }
        }

        self.delete_staged_nzb(
            staged_nzb.as_ref().map(|lease| &lease.staged_nzb),
            "submit_failure",
        )
        .await;

        // Every eligible client in the routing order was tried (or none was
        // eligible). The typed variant is what the acquisition layer keys its
        // retry-later decision on; the final client error rides along as
        // display-only context. When every client refused the payload for its
        // size there is nothing to retry, and the refusal itself is the answer.
        Err(match (last_error, payload_refusal) {
            (None, Some(refusal)) => refusal,
            (Some(error), _) => AppError::download_submit_failover_exhausted(format!(
                "all prioritized download clients failed to enqueue this release; last client error: {error}"
            )),
            (None, None) => AppError::download_submit_failover_exhausted(
                "all prioritized download clients failed to enqueue this release",
            ),
        })
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_queue_excluding_client_types(&[]).await
    }

    async fn list_queue_excluding_client_types(
        &self,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<DownloadQueueItem>> {
        Ok(self
            .queue_listing_excluding_client_types(excluded_client_types)
            .await?
            .items)
    }

    async fn list_queue_with_read_report(&self) -> AppResult<DownloadClientListing> {
        self.queue_listing_excluding_client_types(&[]).await
    }

    async fn list_queue_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadQueueItem>> {
        let clients = self.list_enabled_clients_by_priority().await?;
        if clients.is_empty() {
            return Ok(Vec::new());
        }
        let mut all_items = Vec::new();
        let mut read_summary = FeedbackReadSummary::default();
        let reads = self
            .poll_feedback_clients(
                clients,
                DownloadFeedbackReadKind::TitleQueue,
                "title-scoped queue listing",
                |client, scope| async move {
                    client
                        .list_queue_for_title_with_feedback_scope(title_id, &scope)
                        .await
                },
            )
            .await;
        for (config, elapsed, result) in reads {
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(
                        &config,
                        DownloadFeedbackReadKind::TitleQueue,
                    );
                    read_summary.record_success();
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        item.client_name = config.name.clone();
                    }
                    all_items.extend(items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(
                        &config,
                        DownloadFeedbackReadKind::TitleQueue,
                        elapsed,
                    );
                    read_summary.record_error(&error);
                    tracing::warn!(client_id = %config.id, error = %error, "failed to list title-scoped queue");
                }
            }
        }
        read_summary.finish()?;
        Ok(all_items)
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        Ok(self.history_listing().await?.items)
    }

    async fn list_history_with_read_report(&self) -> AppResult<DownloadClientListing> {
        self.history_listing().await
    }

    async fn list_recent_activity(&self, limit: usize) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_recent_activity_excluding_client_types(limit, &[])
            .await
    }

    async fn list_recent_activity_excluding_client_types(
        &self,
        limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let clients = self
            .list_enabled_clients_by_priority_excluding(excluded_client_types)
            .await?;
        if clients.is_empty() {
            return Ok(Vec::new());
        }

        let mut all_items = Vec::new();
        let mut client_priorities = HashMap::new();
        let mut read_summary = FeedbackReadSummary::default();
        let reads = self
            .poll_feedback_clients(
                clients,
                DownloadFeedbackReadKind::RecentActivity,
                "recent activity listing",
                |client, scope| async move {
                    client
                        .list_recent_activity_with_feedback_scope(limit, &scope)
                        .await
                },
            )
            .await;
        for (config, elapsed, result) in reads {
            client_priorities.insert(config.id.clone(), config.client_priority);
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(
                        &config,
                        DownloadFeedbackReadKind::RecentActivity,
                    );
                    read_summary.record_success();
                    items.truncate(limit);
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        item.client_name = config.name.clone();
                    }
                    all_items.extend(items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(
                        &config,
                        DownloadFeedbackReadKind::RecentActivity,
                        elapsed,
                    );
                    read_summary.record_error(&error);
                    tracing::warn!(client_id = %config.id, error = %error, "failed to list recent activity");
                }
            }
        }

        read_summary.finish()?;

        let mut seen = HashSet::with_capacity(all_items.len());
        all_items.retain(|item| seen.insert(download_queue_history_key(item)));
        all_items
            .sort_by(|left, right| compare_history_items_desc(left, right, &client_priorities));
        Ok(all_items)
    }

    async fn list_snapshot_outcome_excluding_client_types(
        &self,
        recent_activity_limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<DownloadClientSnapshotOutcome> {
        let clients = self
            .list_enabled_clients_by_priority_excluding(excluded_client_types)
            .await?;
        if clients.is_empty() {
            return Ok(DownloadClientSnapshotOutcome {
                any_client_read_succeeded: true,
                ..Default::default()
            });
        }

        let mut queue_items = Vec::new();
        let mut queue_successes = HashSet::new();
        let mut failed_client_ids = HashSet::new();
        let mut any_client_read_succeeded = false;
        let queue_reads = self
            .poll_feedback_clients(
                clients.clone(),
                DownloadFeedbackReadKind::Queue,
                "download snapshot queue listing",
                |client, scope| async move { client.list_queue_with_feedback_scope(&scope).await },
            )
            .await;
        let mut queue_read_outcomes = Vec::with_capacity(queue_reads.len());
        for (config, elapsed, result) in queue_reads {
            let read_ok = result.is_ok();
            record_client_read_metrics(&config, DownloadFeedbackReadKind::Queue, elapsed, read_ok);
            queue_read_outcomes.push((download_client_metric_labels(&config), read_ok));
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(&config, DownloadFeedbackReadKind::Queue);
                    any_client_read_succeeded = true;
                    queue_successes.insert(config.id.clone());
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        item.client_name = config.name.clone();
                    }
                    queue_items.extend(items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(
                        &config,
                        DownloadFeedbackReadKind::Queue,
                        elapsed,
                    );
                    failed_client_ids.insert(config.id.clone());
                    tracing::warn!(client_id = %config.id, error = %error, "failed to list queue for download snapshot");
                }
            }
        }
        // Republished for every polled client every cycle, so a client that
        // stops answering shows as 0 rather than as a series that simply stops.
        for (labels, read_ok) in queue_read_outcomes {
            record_client_up(labels, read_ok);
        }

        let mut activity_items = Vec::new();
        let mut activity_successes = HashSet::new();
        let mut client_priorities = HashMap::new();
        // Completed rows some clients hand back from the very same history
        // response, so the recent-completed lookup does not re-read it.
        let mut completed_rows = Vec::new();
        let mut completed_client_ids = HashSet::new();
        let mut saturated_activity_windows = HashMap::new();
        if recent_activity_limit > 0 {
            let activity_reads = self
                .poll_feedback_clients(
                    clients,
                    DownloadFeedbackReadKind::RecentActivity,
                    "download snapshot recent activity listing",
                    |client, scope| async move {
                        client
                            .list_recent_activity_with_completed_with_feedback_scope(
                                recent_activity_limit,
                                &scope,
                            )
                            .await
                    },
                )
                .await;
            for (config, elapsed, result) in activity_reads {
                client_priorities.insert(config.id.clone(), config.client_priority);
                record_client_read_metrics(
                    &config,
                    DownloadFeedbackReadKind::RecentActivity,
                    elapsed,
                    result.is_ok(),
                );
                match result {
                    Ok((mut items, completed)) => {
                        self.record_feedback_read_success(
                            &config,
                            DownloadFeedbackReadKind::RecentActivity,
                        );
                        any_client_read_succeeded = true;
                        activity_successes.insert(config.id.clone());
                        items.truncate(recent_activity_limit);
                        // A filled window may hide older history; record how
                        // far back it reaches so absence checks can tell.
                        if items.len() >= recent_activity_limit
                            || completed
                                .as_ref()
                                .is_some_and(|rows| rows.len() >= recent_activity_limit)
                        {
                            saturated_activity_windows
                                .insert(config.id.clone(), activity_window_oldest(&items));
                        }
                        for item in &mut items {
                            item.client_id = config.id.clone();
                            item.client_name = config.name.clone();
                        }
                        activity_items.extend(items);
                        if let Some(mut completed) = completed {
                            // Same per-client conditioning the dedicated
                            // completed-downloads read applies, so a row that
                            // arrives on the snapshot's page is indistinguishable
                            // from the one the separate read would have produced.
                            let mappings = download_client_remote_path_mappings(&config);
                            let accepts_torrents = Self::config_accepts_source_kind(
                                &config,
                                DownloadSourceKind::TorrentFile,
                                self.plugin_provider.as_ref(),
                            ) || Self::config_accepts_source_kind(
                                &config,
                                DownloadSourceKind::MagnetUri,
                                self.plugin_provider.as_ref(),
                            );
                            completed.truncate(recent_activity_limit);
                            for row in &mut completed {
                                row.client_id = config.id.clone();
                                if let Some(mappings) = mappings.as_deref() {
                                    apply_remote_path_mappings_to_completed_download(row, mappings);
                                }
                                if accepts_torrents
                                    && completed_import_dir_may_be_parent(&config.client_type)
                                {
                                    normalize_completed_download_import_dir(row);
                                }
                            }
                            completed_rows.extend(completed);
                            completed_client_ids.insert(config.id.clone());
                        }
                    }
                    Err(error) => {
                        self.record_feedback_read_failure(
                            &config,
                            DownloadFeedbackReadKind::RecentActivity,
                            elapsed,
                        );
                        failed_client_ids.insert(config.id.clone());
                        tracing::warn!(client_id = %config.id, error = %error, "failed to list recent activity for download snapshot");
                    }
                }
            }
        }

        // Ordered exactly as the dedicated completed-downloads read orders its
        // aggregate, so the consumer sees the same page either way.
        completed_rows.sort_by(compare_completed_downloads_desc);

        let mut seen = HashSet::with_capacity(activity_items.len());
        activity_items.retain(|item| seen.insert(download_queue_history_key(item)));
        activity_items
            .sort_by(|left, right| compare_history_items_desc(left, right, &client_priorities));
        queue_items.extend(activity_items);

        Ok(DownloadClientSnapshotOutcome {
            items: queue_items,
            completed_downloads: (!completed_client_ids.is_empty()).then(|| {
                scryer_application::PrefetchedCompletedDownloads {
                    rows: completed_rows,
                    client_ids: completed_client_ids,
                }
            }),
            authoritative_client_ids: queue_successes
                .intersection(&activity_successes)
                .cloned()
                .collect(),
            failed_client_ids,
            saturated_activity_windows,
            any_client_read_succeeded,
        })
    }

    async fn list_recent_activity_for_title(
        &self,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let clients = self.list_enabled_clients_by_priority().await?;
        if clients.is_empty() {
            return Ok(Vec::new());
        }

        let mut all_items = Vec::new();
        let mut client_priorities = HashMap::new();
        let mut read_summary = FeedbackReadSummary::default();
        let reads = self
            .poll_feedback_clients(
                clients,
                DownloadFeedbackReadKind::TitleRecentActivity,
                "title-scoped recent activity listing",
                |client, scope| async move {
                    client
                        .list_recent_activity_for_title_with_feedback_scope(title_id, limit, &scope)
                        .await
                },
            )
            .await;
        for (config, elapsed, result) in reads {
            client_priorities.insert(config.id.clone(), config.client_priority);
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(
                        &config,
                        DownloadFeedbackReadKind::TitleRecentActivity,
                    );
                    read_summary.record_success();
                    items.truncate(limit);
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        item.client_name = config.name.clone();
                    }
                    all_items.extend(items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(
                        &config,
                        DownloadFeedbackReadKind::TitleRecentActivity,
                        elapsed,
                    );
                    read_summary.record_error(&error);
                    tracing::warn!(client_id = %config.id, error = %error, "failed to list title-scoped recent activity");
                }
            }
        }

        read_summary.finish()?;

        let mut seen = HashSet::with_capacity(all_items.len());
        all_items.retain(|item| seen.insert(download_queue_history_key(item)));
        all_items
            .sort_by(|left, right| compare_history_items_desc(left, right, &client_priorities));
        Ok(all_items)
    }

    async fn list_history_page(
        &self,
        offset: usize,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let clients = self.list_enabled_clients_by_priority().await?;
        if clients.is_empty() {
            return Ok(Vec::new());
        }

        let fetch_limit = offset.saturating_add(limit);
        let mut all_items = Vec::new();
        let mut client_priorities = HashMap::new();
        let mut read_summary = FeedbackReadSummary::default();
        let reads = self
            .poll_feedback_clients(
                clients,
                DownloadFeedbackReadKind::History,
                "paged history listing",
                |client, scope| async move {
                    client
                        .list_history_page_with_feedback_scope(0, fetch_limit, &scope)
                        .await
                },
            )
            .await;
        for (config, elapsed, result) in reads {
            client_priorities.insert(config.id.clone(), config.client_priority);
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(&config, DownloadFeedbackReadKind::History);
                    read_summary.record_success();
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        item.client_name = config.name.clone();
                    }
                    all_items.extend(items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(
                        &config,
                        DownloadFeedbackReadKind::History,
                        elapsed,
                    );
                    read_summary.record_error(&error);
                    tracing::warn!(client_id = %config.id, error = %error, "failed to list paged history");
                }
            }
        }

        read_summary.finish()?;

        let mut seen = HashSet::with_capacity(all_items.len());
        all_items.retain(|item| seen.insert(download_queue_history_key(item)));
        all_items
            .sort_by(|left, right| compare_history_items_desc(left, right, &client_priorities));

        Ok(all_items.into_iter().skip(offset).take(limit).collect())
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        let clients = self.list_enabled_clients_by_priority().await?;
        if clients.is_empty() {
            return Ok(Vec::new());
        }
        let mut all_items = Vec::new();
        let reads = self
            .poll_feedback_clients(
                clients,
                DownloadFeedbackReadKind::RecentCompletedDownloads,
                "completed downloads listing",
                |client, scope| async move {
                    client
                        .list_completed_downloads_with_feedback_scope(&scope)
                        .await
                },
            )
            .await;
        for (config, elapsed, result) in reads {
            let mappings = download_client_remote_path_mappings(&config);
            let accepts_torrents = Self::config_accepts_source_kind(
                &config,
                DownloadSourceKind::TorrentFile,
                self.plugin_provider.as_ref(),
            ) || Self::config_accepts_source_kind(
                &config,
                DownloadSourceKind::MagnetUri,
                self.plugin_provider.as_ref(),
            );
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(
                        &config,
                        DownloadFeedbackReadKind::RecentCompletedDownloads,
                    );
                    tracing::debug!(
                        client = %config.name,
                        client_type = %config.client_type,
                        count = items.len(),
                        "completed downloads from client"
                    );
                    let mut accepted_items = Vec::with_capacity(items.len());
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        if let Some(mappings) = mappings.as_deref() {
                            apply_remote_path_mappings_to_completed_download(item, mappings);
                        }
                        if accepts_torrents
                            && completed_import_dir_may_be_parent(&config.client_type)
                        {
                            normalize_completed_download_import_dir(item);
                        }
                        accepted_items.push(item.clone());
                    }
                    all_items.extend(accepted_items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(
                        &config,
                        DownloadFeedbackReadKind::RecentCompletedDownloads,
                        elapsed,
                    );
                    tracing::warn!(client_id = %config.id, client = %config.name, error = %error, "failed to list completed downloads");
                }
            }
        }
        Ok(all_items)
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.list_recent_completed_downloads_excluding_client_types(limit, &[])
            .await
    }

    async fn list_recent_completed_downloads_excluding_client_types(
        &self,
        limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        self.list_recent_completed_downloads_for_client_scope(
            limit,
            &[],
            &[],
            excluded_client_types,
        )
        .await
    }

    async fn list_recent_completed_downloads_for_client_scope(
        &self,
        limit: usize,
        client_ids: &[String],
        client_types: &[String],
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let clients = self
            .list_enabled_clients_by_priority_excluding(excluded_client_types)
            .await?;
        if clients.is_empty() {
            return Ok(Vec::new());
        }

        let scoped_client_ids = client_ids
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .collect::<HashSet<_>>();
        let scoped_client_types = client_types
            .iter()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty())
            .collect::<HashSet<_>>();
        let has_scope = !scoped_client_ids.is_empty() || !scoped_client_types.is_empty();
        let clients = clients
            .into_iter()
            .filter(|config| {
                if !has_scope {
                    return true;
                }
                let type_key = config.client_type.trim().to_ascii_lowercase();
                let id_matches =
                    !scoped_client_ids.is_empty() && scoped_client_ids.contains(config.id.trim());
                let type_matches = !scoped_client_types.is_empty()
                    && scoped_client_types.contains(type_key.as_str());
                id_matches || type_matches
            })
            .collect::<Vec<_>>();
        let mut all_items = Vec::new();
        let reads = self
            .poll_feedback_clients(
                clients,
                DownloadFeedbackReadKind::RecentCompletedDownloads,
                "recent completed downloads listing",
                |client, scope| async move {
                    client
                        .list_recent_completed_downloads_with_feedback_scope(limit, &scope)
                        .await
                },
            )
            .await;
        for (config, elapsed, result) in reads {
            let mappings = download_client_remote_path_mappings(&config);
            let accepts_torrents = Self::config_accepts_source_kind(
                &config,
                DownloadSourceKind::TorrentFile,
                self.plugin_provider.as_ref(),
            ) || Self::config_accepts_source_kind(
                &config,
                DownloadSourceKind::MagnetUri,
                self.plugin_provider.as_ref(),
            );
            match result {
                Ok(mut items) => {
                    self.record_feedback_read_success(
                        &config,
                        DownloadFeedbackReadKind::RecentCompletedDownloads,
                    );
                    let raw_count = items.len();
                    items.truncate(limit);
                    tracing::debug!(
                        client = %config.name,
                        client_type = %config.client_type,
                        recent_completed_strategy = recent_completed_strategy_label(&config.client_type),
                        raw_count,
                        returned_count = items.len(),
                        limit,
                        saturated = raw_count >= limit,
                        "recent completed downloads from client"
                    );
                    let mut accepted_items = Vec::with_capacity(items.len());
                    for item in &mut items {
                        item.client_id = config.id.clone();
                        if let Some(mappings) = mappings.as_deref() {
                            apply_remote_path_mappings_to_completed_download(item, mappings);
                        }
                        if accepts_torrents
                            && completed_import_dir_may_be_parent(&config.client_type)
                        {
                            normalize_completed_download_import_dir(item);
                        }
                        accepted_items.push(item.clone());
                    }
                    all_items.extend(accepted_items);
                }
                Err(error) => {
                    self.record_feedback_read_failure(
                        &config,
                        DownloadFeedbackReadKind::RecentCompletedDownloads,
                        elapsed,
                    );
                    tracing::warn!(client_id = %config.id, client = %config.name, error = %error, "failed to list recent completed downloads");
                }
            }
        }

        all_items.sort_by(compare_completed_downloads_desc);
        Ok(all_items)
    }

    async fn get_cleanup_payload_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<scryer_application::DownloadCleanupPayload>> {
        if !client_type.trim().eq_ignore_ascii_case("nzbget") {
            return Ok(self
                .get_completed_download_for_source(client_id, client_type, download_client_item_id)
                .await?
                .map(|download| scryer_application::DownloadCleanupPayload {
                    download,
                    native_delete_paths: Vec::new(),
                }));
        }
        let reference = download_client_item_id.trim();
        if client_id.trim().is_empty() || reference.is_empty() {
            return Ok(None);
        }
        let clients = self.list_enabled_clients_by_priority_excluding(&[]).await?;
        let Some(config) = clients.iter().find(|config| {
            config.id == client_id.trim() && config.client_type.eq_ignore_ascii_case("nzbget")
        }) else {
            return Ok(None);
        };
        let proxy_config = self.proxy_for_download_client(config).await?;
        let client = Self::client_from_config(
            config,
            self.staged_nzb_store.clone(),
            self.staged_nzb_pipeline_limit.clone(),
            self.plugin_provider.as_ref(),
            self.feedback_read_timeout,
            proxy_config.as_ref(),
            &self.weaver,
        )?;
        let Some(mut payload) = client
            .get_cleanup_payload_for_source(&config.id, &config.client_type, reference)
            .await?
        else {
            return Ok(None);
        };
        payload.download.client_id = config.id.clone();
        if let Some(mappings) = download_client_remote_path_mappings(config).as_deref() {
            for path in &mut payload.native_delete_paths {
                let mut location = payload.download.clone();
                location.dest_dir = path.clone();
                apply_remote_path_mappings_to_completed_download(&mut location, mappings);
                *path = location.dest_dir;
            }
            apply_remote_path_mappings_to_completed_download(&mut payload.download, mappings);
        }
        Ok(Some(payload))
    }

    async fn get_completed_download_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<scryer_domain::CompletedDownload>> {
        let reference = download_client_item_id.trim();
        if reference.is_empty() {
            return Ok(None);
        }

        let client_id = client_id.trim();
        if client_id.is_empty() {
            return Ok(None);
        }

        let clients = self.list_enabled_clients_by_priority_excluding(&[]).await?;
        let config = clients.iter().find(|config| {
            config.id.trim() == client_id
                && config
                    .client_type
                    .trim()
                    .eq_ignore_ascii_case(client_type.trim())
        });
        let Some(config) = config else {
            return Ok(None);
        };

        let proxy_config = self.proxy_for_download_client(config).await?;
        let client = Self::client_from_config(
            config,
            self.staged_nzb_store.clone(),
            self.staged_nzb_pipeline_limit.clone(),
            self.plugin_provider.as_ref(),
            self.feedback_read_timeout,
            proxy_config.as_ref(),
            &self.weaver,
        )?;
        let started_at = Instant::now();
        match client
            .get_completed_download_for_source(&config.id, &config.client_type, reference)
            .await
        {
            Ok(item) => {
                self.record_feedback_read_success(
                    config,
                    DownloadFeedbackReadKind::RecentCompletedDownloads,
                );
                Ok(item.map(|mut item| {
                    item.client_id = config.id.clone();
                    if let Some(mappings) = download_client_remote_path_mappings(config).as_deref()
                    {
                        apply_remote_path_mappings_to_completed_download(&mut item, mappings);
                    }
                    let accepts_torrents = Self::config_accepts_source_kind(
                        config,
                        DownloadSourceKind::TorrentFile,
                        self.plugin_provider.as_ref(),
                    ) || Self::config_accepts_source_kind(
                        config,
                        DownloadSourceKind::MagnetUri,
                        self.plugin_provider.as_ref(),
                    );
                    if accepts_torrents && completed_import_dir_may_be_parent(&config.client_type) {
                        normalize_completed_download_import_dir(&mut item);
                    }
                    item
                }))
            }
            Err(error) => {
                self.record_feedback_read_failure(
                    config,
                    DownloadFeedbackReadKind::RecentCompletedDownloads,
                    started_at.elapsed(),
                );
                Err(error)
            }
        }
    }

    async fn posted_file_names_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Vec<scryer_domain::PostedFileName>> {
        let Some(client) = self.resolve_client_for_id(client_id.trim()).await? else {
            return Ok(Vec::new());
        };
        client
            .posted_file_names_for_source(client_id, client_type, download_client_item_id)
            .await
    }

    async fn completed_download_content(
        &self,
        completed: &scryer_domain::CompletedDownload,
        folders: &scryer_application::ClientOutputFolders,
    ) -> AppResult<scryer_domain::DownloadContent> {
        let client_id = completed.client_id.trim();
        let Some(client) = self.resolve_client_for_id(client_id).await? else {
            // Nobody is left who could still name the files.
            return Ok(match &completed.content {
                scryer_domain::DownloadContent::Unsettled => scryer_domain::DownloadContent::Shared,
                known => known.clone(),
            });
        };
        let content = client
            .completed_download_content(completed, folders)
            .await?;
        // A client whose folder setting for a category makes no job folders,
        // or that reports the folder a download without one was saved in,
        // names its own output folder, which every such download shares.
        if !matches!(
            content,
            scryer_domain::DownloadContent::Own | scryer_domain::DownloadContent::OwnUnconfirmed
        ) || !completed_import_dir_may_be_parent(&completed.client_type)
            || completed.folder_has_its_name()
        {
            return Ok(content);
        }
        let output_folders = folders
            .of_client(client_id, || self.read_output_folders(client_id))
            .await;
        let Some(output_folders) = output_folders else {
            // A client that can say and did not, as some that copy SABnzbd's
            // API never do. Its word for the job's folder stands.
            return Ok(if client.reads_client_status() {
                scryer_domain::DownloadContent::OwnUnconfirmed
            } else {
                scryer_domain::DownloadContent::Own
            });
        };
        let dest_dir = Path::new(completed.dest_dir.trim());
        if output_folders
            .iter()
            .any(|root| Path::new(root.trim()) == dest_dir)
        {
            return Ok(scryer_domain::DownloadContent::Shared);
        }
        Ok(scryer_domain::DownloadContent::Own)
    }

    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_queue_action(id, false).await? {
            return client.pause_queue_item(id).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::ItemNotFound,
            format!("download client item not found: {id}"),
        ))
    }

    async fn pause_queue_item_for_client(&self, client_id: &str, id: &str) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_id(client_id).await? {
            return client.pause_queue_item(id).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::RoutedClientNotFound,
            format!("download client not found: {client_id}"),
        ))
    }

    async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_queue_action(id, false).await? {
            return client.resume_queue_item(id).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::ItemNotFound,
            format!("download client item not found: {id}"),
        ))
    }

    async fn resume_queue_item_for_client(&self, client_id: &str, id: &str) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_id(client_id).await? {
            return client.resume_queue_item(id).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::RoutedClientNotFound,
            format!("download client not found: {client_id}"),
        ))
    }

    async fn retry_failed_job_for_client(
        &self,
        client_id: &str,
        id: &str,
        password: &str,
    ) -> AppResult<scryer_application::DownloadClientRetryOutcome> {
        let client = match self.resolve_client_for_id(client_id).await {
            Ok(Some(client)) => client,
            // Configuration failures happen before any remote mutation.
            Ok(None) | Err(_) => {
                return Ok(scryer_application::DownloadClientRetryOutcome::Refused);
            }
        };
        client.retry_failed_job(id, password).await
    }

    async fn delete_queue_item(
        &self,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_queue_action(id, is_history).await? {
            return client.delete_queue_item(id, is_history, remove_data).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::ItemNotFound,
            format!("download client item not found: {id}"),
        ))
    }

    async fn delete_queue_item_for_client_id(
        &self,
        client_id: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_id(client_id).await? {
            return client.delete_queue_item(id, is_history, remove_data).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::RoutedClientNotFound,
            format!("download client not found: {client_id}"),
        ))
    }

    async fn mark_imported_non_destructive_for_client_id(
        &self,
        client_id: &str,
        request: &scryer_application::DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_id(client_id).await? {
            return client.mark_imported_non_destructive(request).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::RoutedClientNotFound,
            format!("download client not found: {client_id}"),
        ))
    }

    async fn delete_queue_item_for_client(
        &self,
        client_type: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        if let Some(client) = self.resolve_client_for_type(client_type).await? {
            return client.delete_queue_item(id, is_history, remove_data).await;
        }
        Err(AppError::validation_refused(
            crate::error_reasons::DownloadClientReason::TypeNotFound,
            format!("download client not found for type: {client_type}"),
        ))
    }

    async fn get_client_status_for_client_id(
        &self,
        client_id: &str,
    ) -> AppResult<DownloadClientStatus> {
        let client_id = client_id.trim();
        if client_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::DownloadClientReason::ClientIdRequired,
                "client id is required",
            ));
        }

        let config = self
            .download_client_configs
            .get_by_id(client_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::DownloadClientReason::RoutedClientNotFound,
                    format!("download client not found: {client_id}"),
                )
            })?;
        let proxy_config = self.proxy_for_download_client(&config).await?;
        let client = Self::client_from_config(
            &config,
            self.staged_nzb_store.clone(),
            self.staged_nzb_pipeline_limit.clone(),
            self.plugin_provider.as_ref(),
            self.feedback_read_timeout,
            proxy_config.as_ref(),
            &self.weaver,
        )?;
        let mut status = client.get_client_status().await?;
        let mappings = download_client_remote_path_mappings(&config);
        if let Some(mappings) = mappings.as_deref() {
            apply_remote_path_mappings_to_status(&mut status, mappings);
        }
        Ok(status)
    }
}

fn recent_completed_strategy_label(client_type: &str) -> &'static str {
    match client_type {
        "sabnzbd" | "weaver" | super::infinidysk::CLIENT_TYPE => "bounded",
        _ => "full_fallback_or_client_default",
    }
}

fn parse_history_timestamp(value: Option<&str>) -> Option<i64> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }

    if let Ok(timestamp) = value.parse::<i64>() {
        const UNIX_MILLISECONDS_THRESHOLD: u64 = 100_000_000_000;
        return if timestamp.unsigned_abs() >= UNIX_MILLISECONDS_THRESHOLD {
            Some(timestamp)
        } else {
            timestamp.checked_mul(1_000)
        };
    }

    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|timestamp| timestamp.timestamp_millis())
}

/// The oldest activity timestamp in one client's returned window, or `None`
/// when the window is empty or any row lacks a parseable timestamp (then
/// nobody can say how far back the window reaches).
fn activity_window_oldest(items: &[DownloadQueueItem]) -> Option<chrono::DateTime<chrono::Utc>> {
    let mut oldest: Option<i64> = None;
    for item in items {
        let at = parse_history_timestamp(item.last_updated_at.as_deref())?;
        oldest = Some(oldest.map_or(at, |oldest| oldest.min(at)));
    }
    chrono::DateTime::from_timestamp_millis(oldest?)
}

fn compare_history_items_desc(
    left: &DownloadQueueItem,
    right: &DownloadQueueItem,
    client_priorities: &HashMap<String, i64>,
) -> std::cmp::Ordering {
    parse_history_timestamp(right.last_updated_at.as_deref())
        .cmp(&parse_history_timestamp(left.last_updated_at.as_deref()))
        .then_with(|| {
            client_priorities
                .get(&left.client_id)
                .copied()
                .unwrap_or(i64::MAX)
                .cmp(
                    &client_priorities
                        .get(&right.client_id)
                        .copied()
                        .unwrap_or(i64::MAX),
                )
        })
        .then_with(|| right.id.cmp(&left.id))
}

fn download_queue_history_key(item: &DownloadQueueItem) -> String {
    if item.client_type.is_empty() && item.download_client_item_id.is_empty() {
        return item.id.clone();
    }

    if item.client_id.trim().is_empty() {
        return format!("{}:{}", item.client_type, item.download_client_item_id);
    }

    format!("{}:{}", item.client_id, item.download_client_item_id)
}

fn compare_completed_downloads_desc(
    left: &scryer_domain::CompletedDownload,
    right: &scryer_domain::CompletedDownload,
) -> std::cmp::Ordering {
    right.completed_at.cmp(&left.completed_at).then_with(|| {
        right
            .download_client_item_id
            .cmp(&left.download_client_item_id)
    })
}

/// The SDK transport for a client-declared capability.
fn http_transport_from_capability(
    capability: scryer_domain::HttpTransportCapability,
) -> scryer_plugin_sdk::HttpTransport {
    match capability {
        scryer_domain::HttpTransportCapability::ProviderPage => {
            scryer_plugin_sdk::HttpTransport::ProviderPage
        }
        scryer_domain::HttpTransportCapability::DirectFile => {
            scryer_plugin_sdk::HttpTransport::DirectFile
        }
        scryer_domain::HttpTransportCapability::Hls => scryer_plugin_sdk::HttpTransport::Hls,
        scryer_domain::HttpTransportCapability::Dash => scryer_plugin_sdk::HttpTransport::Dash,
    }
}

/// The transports a download client declared, in SDK terms.
fn client_http_transports(
    capabilities: &scryer_domain::DownloadClientHttpCapabilities,
) -> Vec<scryer_plugin_sdk::HttpTransport> {
    capabilities
        .transports
        .iter()
        .copied()
        .map(http_transport_from_capability)
        .collect()
}

/// Whether a client can take this particular release: some transport the
/// release offers is one the client declared, and the client either accepts
/// any provider or lists this one. Decided per release at grab time, since
/// one indexer may list releases that offer different transports.
fn http_client_accepts_release(
    capabilities: &scryer_domain::DownloadClientHttpCapabilities,
    release: &scryer_plugin_sdk::PluginHttpRelease,
) -> bool {
    let provider_ok = capabilities.providers.is_empty()
        || capabilities
            .providers
            .iter()
            .any(|provider| provider.eq_ignore_ascii_case(&release.provider));
    let declared = client_http_transports(capabilities);
    provider_ok
        && release
            .offered_transports()
            .iter()
            .any(|transport| declared.contains(transport))
}

/// The host's transport order with everything the client did not declare
/// removed. Order is the host's; membership is the client's.
fn narrow_http_transport_preference(
    preference: &[scryer_plugin_sdk::HttpTransport],
    declared: &[scryer_plugin_sdk::HttpTransport],
) -> Vec<scryer_plugin_sdk::HttpTransport> {
    preference
        .iter()
        .copied()
        .filter(|transport| declared.contains(transport))
        .collect()
}

fn http_transport_labels(transports: &[scryer_plugin_sdk::HttpTransport]) -> String {
    transports
        .iter()
        .map(|transport| match transport {
            scryer_plugin_sdk::HttpTransport::ProviderPage => "provider page",
            scryer_plugin_sdk::HttpTransport::DirectFile => "direct file",
            scryer_plugin_sdk::HttpTransport::Hls => "HLS",
            scryer_plugin_sdk::HttpTransport::Dash => "DASH",
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    /// A staged NZB is read back whole, and never past the size recorded for it.
    #[tokio::test]
    async fn a_staged_nzb_is_read_back_up_to_its_recorded_size() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let path = folder.path().join("staged.nzb.zst");
        let nzb = b"<nzb></nzb>".repeat(1000);
        std::fs::write(
            &path,
            zstd::stream::encode_all(nzb.as_slice(), 1).expect("the fixture compresses"),
        )
        .expect("the fixture is written");
        let staged = |raw_size_bytes| StagedNzbRef {
            password_candidates: Default::default(),
            id: "staged-1".to_string(),
            compressed_path: path.clone(),
            raw_size_bytes,
        };
        for recorded in [0, nzb.len() as u64] {
            let read = read_staged_nzb_bytes(&staged(recorded))
                .await
                .expect("the staged file reads");
            assert!(read == nzb, "{recorded}");
        }
        read_staged_nzb_bytes(&staged(nzb.len() as u64 - 1))
            .await
            .expect_err("the file is longer than recorded");
    }

    #[test]
    fn history_timestamps_support_seconds_milliseconds_and_rfc3339() {
        assert_eq!(
            parse_history_timestamp(Some("1700000000")),
            Some(1_700_000_000_000)
        );
        assert_eq!(
            parse_history_timestamp(Some("1700000000000")),
            Some(1_700_000_000_000)
        );
        assert_eq!(
            parse_history_timestamp(Some("2023-11-14T22:13:20Z")),
            Some(1_700_000_000_000)
        );
        assert_eq!(parse_history_timestamp(Some("not-a-timestamp")), None);

        let mut seconds = test_queue_item("seconds");
        seconds.last_updated_at = Some("1700000001".to_string());
        let mut milliseconds = test_queue_item("milliseconds");
        milliseconds.last_updated_at = Some("1700000000500".to_string());
        let mut rfc3339 = test_queue_item("rfc3339");
        rfc3339.last_updated_at = Some("2023-11-14T22:13:20Z".to_string());
        let mut malformed = test_queue_item("malformed");
        malformed.last_updated_at = Some("not-a-timestamp".to_string());

        let mut items = vec![malformed, rfc3339, milliseconds, seconds];
        items.sort_by(|left, right| compare_history_items_desc(left, right, &HashMap::new()));
        assert_eq!(
            items
                .into_iter()
                .map(|item| item.download_client_item_id)
                .collect::<Vec<_>>(),
            vec!["seconds", "milliseconds", "rfc3339", "malformed"]
        );

        let mut high_priority = test_queue_item("aaa");
        high_priority.client_id = "high".to_string();
        high_priority.last_updated_at = Some("1700000000".to_string());
        let mut low_priority = test_queue_item("zzz");
        low_priority.client_id = "low".to_string();
        low_priority.last_updated_at = Some("1700000000".to_string());
        let client_priorities = HashMap::from([("high".to_string(), 0), ("low".to_string(), 10)]);
        let mut tied = [low_priority, high_priority];
        tied.sort_by(|left, right| compare_history_items_desc(left, right, &client_priorities));
        assert_eq!(tied[0].client_id, "high");
    }

    fn test_indexer_config(base_url: &str) -> scryer_domain::IndexerConfig {
        let now = Utc::now();
        scryer_domain::IndexerConfig {
            last_error_code: None,
            id: "indexer-1".to_string(),
            name: "Indexer".to_string(),
            provider_type: "torznab".to_string(),
            base_url: base_url.to_string(),
            api_key_encrypted: None,
            rate_limit_seconds: None,
            rate_limit_burst: None,
            max_queries_per_minute: None,
            max_requests_per_month: None,
            max_grabs_per_month: None,
            max_requests_per_day: None,
            max_grabs_per_day: None,
            disabled_until: None,
            is_enabled: true,
            enable_interactive_search: true,
            enable_auto_search: true,
            proxy_config_id: None,
            download_client_id: None,
            seeding_profile_id: None,
            managed_parent_config_id: None,
            managed_child_key: None,
            managed_metadata_json: None,
            caps_snapshot_json: None,
            last_health_status: None,
            last_error_message: None,
            last_error_at: None,
            config_json: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn test_add_request(
        source_hint: &str,
        source_kind: Option<DownloadSourceKind>,
    ) -> DownloadClientAddRequest {
        DownloadClientAddRequest {
            http: None,
            title: test_title(),
            search_facet: None,
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            download_id: None,
            source_hint: Some(source_hint.to_string()),
            staged_nzb: None,
            resolved_download_artifact: None,
            source_kind,
            source_title: Some("Test Release".to_string()),
            source_password: None,
            category: None,
            queue_priority: None,
            download_directory: None,
            release_title: None,
            indexer_name: None,
            indexer_id: None,
            info_hash_hint: None,
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: None,
        }
    }

    fn resolved_nzb_fixture() -> ResolvedDownloadArtifact {
        ResolvedDownloadArtifact::Nzb {
            password_candidates: Default::default(),
            bytes: b"<nzb></nzb>".to_vec().into(),
            file_name: Some("fixture.nzb".to_string()),
            content_type: Some("application/x-nzb".to_string()),
        }
    }

    #[test]
    fn routing_entry_parses_optional_seeding_profile_id() {
        let camel = PrioritizedDownloadClientRouter::parse_routing_entry(&serde_json::json!({
            "enabled": true,
            "seedingProfileId": "  profile-1  ",
        }));
        assert_eq!(camel.seeding_profile_id.as_deref(), Some("profile-1"));

        let snake = PrioritizedDownloadClientRouter::parse_routing_entry(&serde_json::json!({
            "enabled": true,
            "seeding_profile_id": "profile-2",
        }));
        assert_eq!(snake.seeding_profile_id.as_deref(), Some("profile-2"));

        let absent = PrioritizedDownloadClientRouter::parse_routing_entry(&serde_json::json!({
            "enabled": true,
            "category": "Movies",
            "removeComplete": true,
        }));
        assert_eq!(absent.seeding_profile_id, None);
        assert_eq!(absent.category.as_deref(), Some("Movies"));
        assert!(absent.remove_completed);
    }

    struct MockDownloadClientConfigRepository {
        configs: Vec<DownloadClientConfig>,
    }

    #[async_trait]
    impl DownloadClientConfigRepository for MockDownloadClientConfigRepository {
        async fn list(
            &self,
            _provider_type: Option<String>,
        ) -> AppResult<Vec<DownloadClientConfig>> {
            Ok(self.configs.clone())
        }

        async fn get_by_id(&self, id: &str) -> AppResult<Option<DownloadClientConfig>> {
            Ok(self.configs.iter().find(|config| config.id == id).cloned())
        }

        async fn create(&self, _config: DownloadClientConfig) -> AppResult<DownloadClientConfig> {
            unreachable!("not used in router tests")
        }

        async fn update(
            &self,
            _update: scryer_application::DownloadClientConfigUpdate,
        ) -> AppResult<DownloadClientConfig> {
            unreachable!("not used in router tests")
        }

        async fn delete(&self, _id: &str) -> AppResult<()> {
            unreachable!("not used in router tests")
        }

        async fn reorder(&self, _ordered_ids: Vec<String>) -> AppResult<()> {
            unreachable!("not used in router tests")
        }
    }

    #[derive(Default)]
    struct MockSettingsRepository {
        routing_by_scope: HashMap<String, String>,
    }

    #[async_trait]
    impl SettingsRepository for MockSettingsRepository {
        async fn get_setting_json(
            &self,
            _scope: &str,
            _key_name: &str,
            scope_id: Option<String>,
        ) -> AppResult<Option<String>> {
            Ok(scope_id.and_then(|id| self.routing_by_scope.get(&id).cloned()))
        }

        async fn get_setting_json_explicit(
            &self,
            _scope: &str,
            _key_name: &str,
            scope_id: Option<String>,
        ) -> AppResult<Option<String>> {
            Ok(scope_id.and_then(|id| self.routing_by_scope.get(&id).cloned()))
        }

        async fn upsert_setting_json(
            &self,
            _scope: &str,
            _key_name: &str,
            _scope_id: Option<String>,
            _value_json: String,
            _source: &str,
            _updated_by_user_id: Option<String>,
        ) -> AppResult<()> {
            Ok(())
        }

        async fn delete_setting_value(
            &self,
            _scope: &str,
            _key_name: &str,
            _scope_id: Option<String>,
        ) -> AppResult<()> {
            Ok(())
        }

        async fn delete_values_for_scope_id(&self, _scope_id: &str) -> AppResult<u32> {
            Ok(0)
        }
    }

    struct RoutingIndexerConfigRepository {
        configs: Vec<scryer_domain::IndexerConfig>,
    }

    #[async_trait]
    impl IndexerConfigRepository for RoutingIndexerConfigRepository {
        async fn list(
            &self,
            _provider_type: Option<String>,
        ) -> AppResult<Vec<scryer_domain::IndexerConfig>> {
            Ok(self.configs.clone())
        }

        async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::IndexerConfig>> {
            Ok(self.configs.iter().find(|config| config.id == id).cloned())
        }

        async fn create(
            &self,
            config: scryer_domain::IndexerConfig,
        ) -> AppResult<scryer_domain::IndexerConfig> {
            Ok(config)
        }

        async fn touch_last_error(&self, _id: &str) -> AppResult<()> {
            Ok(())
        }

        async fn update(
            &self,
            _update: scryer_application::IndexerConfigUpdate,
        ) -> AppResult<scryer_domain::IndexerConfig> {
            Err(AppError::Validation("not implemented in test".into()))
        }

        async fn delete(&self, _id: &str) -> AppResult<()> {
            Ok(())
        }
    }

    struct EmptyProxyConfigRepository;

    #[async_trait]
    impl ProxyConfigRepository for EmptyProxyConfigRepository {
        async fn list(
            &self,
            _provider_type: Option<scryer_domain::ProxyProviderType>,
        ) -> AppResult<Vec<scryer_domain::ProxyConfig>> {
            Ok(Vec::new())
        }

        async fn get_by_id(&self, _id: &str) -> AppResult<Option<scryer_domain::ProxyConfig>> {
            Ok(None)
        }

        async fn create(
            &self,
            config: scryer_domain::ProxyConfig,
        ) -> AppResult<scryer_domain::ProxyConfig> {
            Ok(config)
        }

        async fn update(
            &self,
            config: scryer_domain::ProxyConfig,
        ) -> AppResult<scryer_domain::ProxyConfig> {
            Ok(config)
        }

        async fn delete(&self, _id: &str) -> AppResult<()> {
            Ok(())
        }

        async fn record_health(
            &self,
            _id: &str,
            _status: scryer_domain::ProxyHealthStatus,
            _error_message: Option<String>,
            _error_at: Option<chrono::DateTime<chrono::Utc>>,
        ) -> AppResult<()> {
            Ok(())
        }

        async fn pin_host_key(
            &self,
            _id: &str,
            _fingerprint: &str,
            _pinned_at: chrono::DateTime<chrono::Utc>,
            _expected_updated_at: chrono::DateTime<chrono::Utc>,
        ) -> AppResult<bool> {
            Ok(true)
        }

        async fn clear_host_key(&self, _id: &str) -> AppResult<()> {
            Ok(())
        }

        async fn count_solvers_reaching_through(
            &self,
            _id: &str,
            _enabled_only: bool,
        ) -> AppResult<u64> {
            Ok(0)
        }
    }

    #[derive(Default)]
    struct MockDownloadClient {
        submissions: Mutex<Vec<DownloadClientAddRequest>>,
        submit_error: Mutex<Option<MockSubmitError>>,
        queue_items: Mutex<Vec<DownloadQueueItem>>,
        history_items: Mutex<Vec<DownloadQueueItem>>,
        completed_downloads: Mutex<Vec<scryer_domain::CompletedDownload>>,
        /// Completed rows this client hands back from its own recent-activity
        /// read, as SABnzbd does from a single history page. `None` (the
        /// default) leaves the client on the trait's default behaviour: the
        /// snapshot carries no completed rows.
        prefetched_completed: Mutex<Option<Vec<scryer_domain::CompletedDownload>>>,
        status: Mutex<DownloadClientStatus>,
        status_error: Mutex<Option<String>>,
        status_reads: std::sync::atomic::AtomicUsize,
        paused: Mutex<Vec<String>>,
        resumed: Mutex<Vec<String>>,
        deleted: Mutex<Vec<(String, bool, bool)>>,
        marked_imported: Mutex<Vec<scryer_application::DownloadClientMarkImportedRequest>>,
    }

    #[derive(Clone, Copy)]
    enum MockSubmitError {
        Ambiguous,
        Rejected,
        Repository,
        SubmitUnavailable,
        /// A reached client's refusal under a named condition.
        Refused(scryer_application::torbox_refusal::TorboxRefusal),
        /// The payload does not fit what this client can be sent.
        PayloadTooLarge,
        /// A reached client's limit that clears with time.
        TemporaryLimit(scryer_application::torbox_refusal::TorboxRefusal),
        /// A reached client's answer that an item it needs does not exist.
        Missing(scryer_application::torbox_refusal::TorboxRefusal),
        /// A reached client's rejection of its key.
        KeyRejected(scryer_application::torbox_refusal::TorboxRefusal),
    }

    #[async_trait]
    impl DownloadClient for MockDownloadClient {
        async fn submit_download(
            &self,
            request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            self.submissions.lock().unwrap().push(request.clone());
            match *self.submit_error.lock().unwrap() {
                Some(MockSubmitError::Ambiguous) => {
                    return Err(AppError::DownloadSubmitAmbiguous(
                        "submit result is ambiguous".to_string(),
                    ));
                }
                Some(MockSubmitError::Rejected) => {
                    return Err(AppError::DownloadSubmitRejected(
                        "submit was rejected".to_string(),
                    ));
                }
                Some(MockSubmitError::Repository) => {
                    return Err(AppError::Repository("client enqueue failed".to_string()));
                }
                Some(MockSubmitError::Refused(reason)) => {
                    return Err(AppError::validation_refused(
                        reason,
                        "the client refused the release",
                    ));
                }
                Some(MockSubmitError::PayloadTooLarge) => {
                    return Err(DownloadSubmitRefusal::payload_too_large_for_client(
                        "Mock", 20, 17,
                    ));
                }
                Some(MockSubmitError::TemporaryLimit(reason)) => {
                    return Err(AppError::temporary_unavailable_reason(
                        reason,
                        "the client asks to wait",
                        None,
                    ));
                }
                Some(MockSubmitError::Missing(reason)) => {
                    return Err(AppError::not_found_reason(
                        reason,
                        "the client has no such item",
                    ));
                }
                Some(MockSubmitError::KeyRejected(reason)) => {
                    return Err(AppError::unauthorized_reason(
                        reason,
                        "the client rejected its key",
                    ));
                }
                Some(MockSubmitError::SubmitUnavailable) => {
                    return Err(AppError::download_submit_unavailable(
                        "client submit unavailable",
                    ));
                }
                None => {}
            }
            Ok(DownloadGrabResult {
                download_id: None,
                job_id: "job-1".to_string(),
                client_id: None,
                client_type: "mock".to_string(),
                info_hash: None,
                seed_goals: None,
                grabbed_file_names: Vec::new(),
            })
        }

        async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
            Ok(self.queue_items.lock().unwrap().clone())
        }

        async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
            Ok(self.history_items.lock().unwrap().clone())
        }

        async fn list_completed_downloads(
            &self,
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            Ok(self.completed_downloads.lock().unwrap().clone())
        }

        async fn list_recent_activity_with_completed_with_feedback_scope(
            &self,
            limit: usize,
            _scope: &scryer_application::DownloadClientFeedbackScope,
        ) -> AppResult<(
            Vec<DownloadQueueItem>,
            Option<Vec<scryer_domain::CompletedDownload>>,
        )> {
            let mut items = self.history_items.lock().unwrap().clone();
            items.truncate(limit);
            Ok((items, self.prefetched_completed.lock().unwrap().clone()))
        }

        fn reads_client_status(&self) -> bool {
            true
        }

        async fn get_client_status(&self) -> AppResult<DownloadClientStatus> {
            self.status_reads
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if let Some(error) = self.status_error.lock().unwrap().clone() {
                return Err(AppError::Repository(error));
            }
            Ok(self.status.lock().unwrap().clone())
        }

        async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
            self.paused.lock().unwrap().push(id.to_string());
            Ok(())
        }

        async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
            self.resumed.lock().unwrap().push(id.to_string());
            Ok(())
        }

        async fn delete_queue_item(
            &self,
            id: &str,
            is_history: bool,
            remove_data: bool,
        ) -> AppResult<()> {
            self.deleted
                .lock()
                .unwrap()
                .push((id.to_string(), is_history, remove_data));
            Ok(())
        }

        async fn mark_imported(
            &self,
            request: &scryer_application::DownloadClientMarkImportedRequest,
        ) -> AppResult<()> {
            self.marked_imported.lock().unwrap().push(request.clone());
            Ok(())
        }
    }

    #[derive(Default)]
    struct FailingCompletedDownloadClient {
        recent_completed_calls: AtomicUsize,
        targeted_completed_calls: AtomicUsize,
    }

    impl FailingCompletedDownloadClient {
        fn recent_completed_call_count(&self) -> usize {
            self.recent_completed_calls.load(Ordering::SeqCst)
        }

        fn targeted_completed_call_count(&self) -> usize {
            self.targeted_completed_calls.load(Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl DownloadClient for FailingCompletedDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Err(AppError::Repository("not needed in test".to_string()))
        }

        async fn list_recent_completed_downloads(
            &self,
            _limit: usize,
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            self.recent_completed_calls.fetch_add(1, Ordering::SeqCst);
            Err(AppError::Repository(
                "completed history unavailable".to_string(),
            ))
        }

        async fn get_completed_download_for_source(
            &self,
            _client_id: &str,
            _client_type: &str,
            _download_client_item_id: &str,
        ) -> AppResult<Option<scryer_domain::CompletedDownload>> {
            self.targeted_completed_calls.fetch_add(1, Ordering::SeqCst);
            Err(AppError::Repository(
                "targeted completed lookup unavailable".to_string(),
            ))
        }
    }

    #[derive(Default)]
    struct ScopedRecentCompletedDownloadClient {
        scoped_calls: Mutex<Vec<(Vec<String>, Vec<String>)>>,
    }

    #[async_trait]
    impl DownloadClient for ScopedRecentCompletedDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Err(AppError::Repository("not needed in test".to_string()))
        }

        async fn list_recent_completed_downloads(
            &self,
            _limit: usize,
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            Err(AppError::Repository(
                "unscoped completed history should not be used".to_string(),
            ))
        }

        async fn list_recent_completed_downloads_for_client_scope(
            &self,
            _limit: usize,
            client_ids: &[String],
            client_types: &[String],
            _excluded_client_types: &[&str],
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            self.scoped_calls
                .lock()
                .unwrap()
                .push((client_ids.to_vec(), client_types.to_vec()));
            Ok(vec![scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: "default".to_string(),
                download_client_item_id: "qbit-1".to_string(),
                download_id: None,
                name: "Qbit Complete".to_string(),
                release_name: None,
                dest_dir: "/downloads/qbit".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now()),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            }])
        }
    }

    struct MockDownloadClientPluginProvider {
        accepted_inputs: Vec<String>,
        clients: Vec<(String, Arc<dyn DownloadClient>)>,
    }

    impl DownloadClientPluginProvider for MockDownloadClientPluginProvider {
        fn client_for_config(
            &self,
            config: &DownloadClientConfig,
        ) -> Option<Arc<dyn DownloadClient>> {
            self.clients
                .iter()
                .find(|(id, _)| id == &config.id)
                .map(|(_, client)| Arc::clone(client))
        }

        fn available_provider_types(&self) -> Vec<String> {
            vec!["qbittorrent".to_string()]
        }

        fn accepted_inputs_for_provider(&self, _provider_type: &str) -> Vec<String> {
            self.accepted_inputs.clone()
        }
    }

    /// A client whose queue read never completes, so a feedback timeout
    /// around it always has to fire.
    struct StalledQueueDownloadClient;

    struct FeedbackScopeQueueDownloadClient {
        scopes: Mutex<Vec<Vec<String>>>,
        queue_items: Vec<DownloadQueueItem>,
    }

    #[async_trait]
    impl DownloadClient for FeedbackScopeQueueDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Err(AppError::Repository("not needed in test".to_string()))
        }

        async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
            Err(AppError::Repository(
                "unscoped queue listing should not be used".to_string(),
            ))
        }

        async fn list_queue_with_feedback_scope(
            &self,
            scope: &DownloadClientFeedbackScope,
        ) -> AppResult<Vec<DownloadQueueItem>> {
            self.scopes.lock().unwrap().push(scope.categories.clone());
            Ok(self.queue_items.clone())
        }
    }

    #[async_trait]
    impl DownloadClient for StalledQueueDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Ok(DownloadGrabResult {
                download_id: None,
                job_id: "job-1".to_string(),
                client_id: None,
                client_type: "delayed".to_string(),
                info_hash: None,
                seed_goals: None,
                grabbed_file_names: Vec::new(),
            })
        }

        async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
            std::future::pending().await
        }
    }

    struct CoordinatedQueueDownloadClient {
        barrier: Arc<tokio::sync::Barrier>,
        delay_after_barrier: Duration,
        queue_items: Vec<DownloadQueueItem>,
    }

    #[async_trait]
    impl DownloadClient for CoordinatedQueueDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Err(AppError::Repository("not needed in test".to_string()))
        }

        async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
            self.barrier.wait().await;
            tokio::time::sleep(self.delay_after_barrier).await;
            Ok(self.queue_items.clone())
        }
    }

    struct GatedQueueDownloadClient {
        started: Option<Arc<tokio::sync::Notify>>,
        release: Option<Arc<tokio::sync::Notify>>,
        queue_items: Vec<DownloadQueueItem>,
    }

    #[async_trait]
    impl DownloadClient for GatedQueueDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Err(AppError::Repository("not needed in test".to_string()))
        }

        async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
            if let Some(started) = &self.started {
                started.notify_one();
            }
            if let Some(release) = &self.release {
                release.notified().await;
            }
            Ok(self.queue_items.clone())
        }
    }

    /// A client whose completion reads never complete, so a feedback timeout
    /// around them always has to fire.
    struct StalledCompletedDownloadClient;

    impl StalledCompletedDownloadClient {
        async fn stall(&self) {
            std::future::pending::<()>().await;
        }
    }

    #[async_trait]
    impl DownloadClient for StalledCompletedDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Err(AppError::Repository("not needed in test".to_string()))
        }

        async fn list_completed_downloads(
            &self,
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            self.stall().await;
            Ok(Vec::new())
        }

        async fn list_recent_completed_downloads(
            &self,
            _limit: usize,
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            self.stall().await;
            Ok(Vec::new())
        }

        async fn list_recent_completed_downloads_excluding_client_types(
            &self,
            _limit: usize,
            _excluded_client_types: &[&str],
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            self.stall().await;
            Ok(Vec::new())
        }

        async fn list_recent_completed_downloads_for_client_scope(
            &self,
            _limit: usize,
            _client_ids: &[String],
            _client_types: &[String],
            _excluded_client_types: &[&str],
        ) -> AppResult<Vec<scryer_domain::CompletedDownload>> {
            self.stall().await;
            Ok(Vec::new())
        }

        async fn get_completed_download_for_source(
            &self,
            _client_id: &str,
            _client_type: &str,
            _download_client_item_id: &str,
        ) -> AppResult<Option<scryer_domain::CompletedDownload>> {
            self.stall().await;
            Ok(None)
        }
    }

    #[derive(Default)]
    struct FailingQueueDownloadClient {
        list_queue_calls: AtomicUsize,
        list_queue_for_title_calls: AtomicUsize,
    }

    impl FailingQueueDownloadClient {
        fn list_queue_call_count(&self) -> usize {
            self.list_queue_calls.load(Ordering::SeqCst)
        }

        fn list_queue_for_title_call_count(&self) -> usize {
            self.list_queue_for_title_calls.load(Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl DownloadClient for FailingQueueDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Ok(DownloadGrabResult {
                download_id: None,
                job_id: "job-1".to_string(),
                client_id: None,
                client_type: "failing".to_string(),
                info_hash: None,
                seed_goals: None,
                grabbed_file_names: Vec::new(),
            })
        }

        async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
            self.list_queue_calls.fetch_add(1, Ordering::SeqCst);
            Err(AppError::Repository("queue unavailable".to_string()))
        }

        async fn list_queue_for_title(&self, _title_id: &str) -> AppResult<Vec<DownloadQueueItem>> {
            self.list_queue_for_title_calls
                .fetch_add(1, Ordering::SeqCst);
            Err(AppError::Repository("title queue unavailable".to_string()))
        }
    }

    struct ActivityFailingDownloadClient {
        queue_items: Vec<DownloadQueueItem>,
    }

    #[async_trait]
    impl DownloadClient for ActivityFailingDownloadClient {
        async fn submit_download(
            &self,
            _request: &DownloadClientAddRequest,
        ) -> AppResult<DownloadGrabResult> {
            Ok(DownloadGrabResult {
                download_id: None,
                job_id: "job-1".to_string(),
                client_id: None,
                client_type: "failing-activity".to_string(),
                info_hash: None,
                seed_goals: None,
                grabbed_file_names: Vec::new(),
            })
        }

        async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
            Ok(self.queue_items.clone())
        }

        async fn list_recent_activity(&self, _limit: usize) -> AppResult<Vec<DownloadQueueItem>> {
            Err(AppError::Repository(
                "recent activity unavailable".to_string(),
            ))
        }
    }

    fn test_title_for_facet(facet: MediaFacet) -> scryer_domain::Title {
        let root_folder_id = scryer_domain::root_folder_id_for_path(match facet {
            MediaFacet::Movie => "/data/movies",
            MediaFacet::Series => "/data/series",
            MediaFacet::Anime => "/data/anime",
        });
        scryer_domain::Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".to_string(),
            name: "Test Title".to_string(),
            library_id: scryer_domain::default_library_id_for_facet(&facet),
            facet,
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            root_folder_id,
            created_by: None,
            created_at: Utc::now(),
            year: None,
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn test_title() -> scryer_domain::Title {
        test_title_for_facet(MediaFacet::Movie)
    }

    fn test_config(id: &str, name: &str, client_type: &str, priority: i64) -> DownloadClientConfig {
        DownloadClientConfig {
            id: id.to_string(),
            name: name.to_string(),
            client_type: client_type.to_string(),
            config_json: "{}".to_string(),
            is_enabled: true,
            status: scryer_domain::DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            client_priority: priority,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            proxy_config_id: None,
        }
    }

    #[derive(Default)]
    struct StubDownloadClientStatusRepository {
        statuses: HashMap<String, scryer_application::DownloadClientBackoffStatus>,
    }

    #[async_trait]
    impl DownloadClientStatusRepository for StubDownloadClientStatusRepository {
        async fn list(
            &self,
        ) -> AppResult<HashMap<String, scryer_application::DownloadClientBackoffStatus>> {
            Ok(self.statuses.clone())
        }

        async fn record_failure(
            &self,
            _client_config_id: &str,
            _now: chrono::DateTime<Utc>,
        ) -> AppResult<scryer_application::DownloadClientBackoffStatus> {
            Ok(scryer_application::DownloadClientBackoffStatus::default())
        }

        async fn record_success(&self, _client_config_id: &str) -> AppResult<()> {
            Ok(())
        }

        async fn clear(&self, _client_config_id: &str) -> AppResult<()> {
            Ok(())
        }
    }

    fn router_with_client_status(
        statuses: HashMap<String, scryer_application::DownloadClientBackoffStatus>,
    ) -> PrioritizedDownloadClientRouter {
        PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: Vec::new(),
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        )
        .with_download_client_status(Arc::new(StubDownloadClientStatusRepository { statuses }))
    }

    /// Sonarr's `DownloadClientProvider` routes past a blocked client instead of
    /// trying and failing it. The healthy client still gets the grab.
    #[tokio::test]
    async fn a_blocked_client_is_skipped_while_another_client_can_take_the_grab() {
        let blocked = scryer_application::DownloadClientBackoffStatus {
            disabled_until: Some(Utc::now() + chrono::Duration::minutes(5)),
            escalation_level: 2,
            ..Default::default()
        };
        let router = router_with_client_status(HashMap::from([("client-a".to_string(), blocked)]));

        let clients = router
            .retain_unblocked_clients(vec![
                test_config("client-a", "Client A", "nzbget", 0),
                test_config("client-b", "Client B", "sabnzbd", 1),
            ])
            .await
            .expect("a healthy client remains, so routing continues");

        assert_eq!(
            clients
                .iter()
                .map(|config| config.id.as_str())
                .collect::<Vec<_>>(),
            vec!["client-b"]
        );
    }

    /// Only when every candidate is blocked does the grab fail, and it fails
    /// with the time the first client comes back.
    #[tokio::test]
    async fn a_grab_fails_closed_only_when_every_client_is_blocked() {
        let earliest = Utc::now() + chrono::Duration::minutes(1);
        let router = router_with_client_status(HashMap::from([
            (
                "client-a".to_string(),
                scryer_application::DownloadClientBackoffStatus {
                    disabled_until: Some(Utc::now() + chrono::Duration::minutes(30)),
                    ..Default::default()
                },
            ),
            (
                "client-b".to_string(),
                scryer_application::DownloadClientBackoffStatus {
                    disabled_until: Some(earliest),
                    ..Default::default()
                },
            ),
        ]));

        let error = router
            .retain_unblocked_clients(vec![
                test_config("client-a", "Client A", "nzbget", 0),
                test_config("client-b", "Client B", "sabnzbd", 1),
            ])
            .await
            .expect_err("every candidate is blocked");

        assert!(
            matches!(error, AppError::DownloadSubmitUnavailable(ref message)
                if message.contains("all download clients are blocked until")
                    && message.contains(&earliest.to_rfc3339())),
            "unexpected error: {error}"
        );
    }

    /// A stale status row that has already expired blocks nothing.
    #[tokio::test]
    async fn an_expired_block_no_longer_skips_its_client() {
        let router = router_with_client_status(HashMap::from([(
            "client-a".to_string(),
            scryer_application::DownloadClientBackoffStatus {
                disabled_until: Some(Utc::now() - chrono::Duration::minutes(1)),
                escalation_level: 3,
                ..Default::default()
            },
        )]));

        let clients = router
            .retain_unblocked_clients(vec![test_config("client-a", "Client A", "nzbget", 0)])
            .await
            .expect("an expired block is not a block");

        assert_eq!(clients.len(), 1);
    }

    mod client_read_metrics_tests {
        use super::super::{
            DOWNLOAD_CLIENT_REFRESH_DURATION_SECONDS, DOWNLOAD_CLIENT_REFRESH_TOTAL,
            DOWNLOAD_CLIENT_UP, DownloadFeedbackReadKind, describe_download_client_router_metrics,
            download_client_metric_labels, record_client_read_metrics, record_client_up,
        };
        use super::test_config;
        use metrics::with_local_recorder;
        use metrics_util::debugging::{DebugValue, DebuggingRecorder, Snapshotter};
        use std::collections::BTreeMap;
        use std::time::Duration;

        type RecordedSeries = Vec<(String, BTreeMap<String, String>, DebugValue)>;

        /// One reading per test: `Snapshotter::snapshot` drains the debugging
        /// registry, so a second call reports every series as zero.
        fn recorded(snapshotter: &Snapshotter) -> RecordedSeries {
            snapshotter
                .snapshot()
                .into_vec()
                .into_iter()
                .map(|(key, _unit, _description, value)| {
                    let labels = key
                        .key()
                        .labels()
                        .map(|label| (label.key().to_string(), label.value().to_string()))
                        .collect::<BTreeMap<_, _>>();
                    (key.key().name().to_string(), labels, value)
                })
                .collect()
        }

        fn find<'a>(
            recorded: &'a RecordedSeries,
            name: &str,
            labels: &[(&str, &str)],
        ) -> Option<&'a DebugValue> {
            let expected = labels
                .iter()
                .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
                .collect::<BTreeMap<_, _>>();
            recorded
                .iter()
                .find(|(series_name, series_labels, _)| {
                    series_name == name && *series_labels == expected
                })
                .map(|(_, _, value)| value)
        }

        #[test]
        fn per_client_reads_are_labelled_by_client_kind_and_result() {
            let recorder = DebuggingRecorder::new();
            let snapshotter = recorder.snapshotter();
            // A mixed-case configured type proves the label is lowercased, and
            // the two configs prove one slow client is separable from the fleet.
            let healthy = test_config("client-1", "Attic SAB", "SABnzbd", 0);
            let broken = test_config("client-2", "Basement NZBGet", "NzbGet", 1);
            with_local_recorder(&recorder, || {
                record_client_read_metrics(
                    &healthy,
                    DownloadFeedbackReadKind::Queue,
                    Duration::from_millis(250),
                    true,
                );
                record_client_read_metrics(
                    &healthy,
                    DownloadFeedbackReadKind::RecentActivity,
                    Duration::from_millis(500),
                    true,
                );
                record_client_read_metrics(
                    &broken,
                    DownloadFeedbackReadKind::Queue,
                    Duration::from_secs(30),
                    false,
                );
                record_client_up(download_client_metric_labels(&healthy), true);
                record_client_up(download_client_metric_labels(&broken), false);
            });

            let recorded = recorded(&snapshotter);

            assert!(matches!(
                find(
                    &recorded,
                    DOWNLOAD_CLIENT_REFRESH_TOTAL,
                    &[
                        ("client", "Attic SAB"),
                        ("client_type", "sabnzbd"),
                        ("kind", "queue"),
                        ("result", "success"),
                    ],
                ),
                Some(DebugValue::Counter(1))
            ));
            assert!(matches!(
                find(
                    &recorded,
                    DOWNLOAD_CLIENT_REFRESH_TOTAL,
                    &[
                        ("client", "Attic SAB"),
                        ("client_type", "sabnzbd"),
                        ("kind", "recent_activity"),
                        ("result", "success"),
                    ],
                ),
                Some(DebugValue::Counter(1))
            ));
            assert!(matches!(
                find(
                    &recorded,
                    DOWNLOAD_CLIENT_REFRESH_TOTAL,
                    &[
                        ("client", "Basement NZBGet"),
                        ("client_type", "nzbget"),
                        ("kind", "queue"),
                        ("result", "error"),
                    ],
                ),
                Some(DebugValue::Counter(1))
            ));
            assert!(
                find(
                    &recorded,
                    DOWNLOAD_CLIENT_REFRESH_TOTAL,
                    &[
                        ("client", "Basement NZBGet"),
                        ("client_type", "nzbget"),
                        ("kind", "queue"),
                        ("result", "success"),
                    ],
                )
                .is_none(),
                "a failed read must not also count as a success"
            );

            // A failed read is still timed: that is what a timeout looks like.
            let slow = find(
                &recorded,
                DOWNLOAD_CLIENT_REFRESH_DURATION_SECONDS,
                &[
                    ("client", "Basement NZBGet"),
                    ("client_type", "nzbget"),
                    ("kind", "queue"),
                ],
            );
            assert!(
                matches!(slow, Some(DebugValue::Histogram(samples)) if samples.len() == 1 && *samples[0] == 30.0),
                "expected a 30s sample, got {slow:?}"
            );
            let quick = find(
                &recorded,
                DOWNLOAD_CLIENT_REFRESH_DURATION_SECONDS,
                &[
                    ("client", "Attic SAB"),
                    ("client_type", "sabnzbd"),
                    ("kind", "queue"),
                ],
            );
            assert!(
                matches!(quick, Some(DebugValue::Histogram(samples)) if samples.len() == 1 && *samples[0] == 0.25),
                "expected a 250ms sample, got {quick:?}"
            );

            assert!(matches!(
                find(
                    &recorded,
                    DOWNLOAD_CLIENT_UP,
                    &[("client", "Attic SAB"), ("client_type", "sabnzbd")],
                ),
                Some(DebugValue::Gauge(value)) if **value == 1.0
            ));
            assert!(matches!(
                find(
                    &recorded,
                    DOWNLOAD_CLIENT_UP,
                    &[("client", "Basement NZBGet"), ("client_type", "nzbget")],
                ),
                Some(DebugValue::Gauge(value)) if **value == 0.0
            ));
        }

        #[test]
        fn a_nameless_client_falls_back_to_its_lowercased_type() {
            let recorder = DebuggingRecorder::new();
            let snapshotter = recorder.snapshotter();
            let unnamed = test_config("client-3", "   ", "Weaver", 0);
            with_local_recorder(&recorder, || {
                record_client_read_metrics(
                    &unnamed,
                    DownloadFeedbackReadKind::Queue,
                    Duration::from_millis(10),
                    true,
                );
            });

            assert!(matches!(
                find(
                    &recorded(&snapshotter),
                    DOWNLOAD_CLIENT_REFRESH_TOTAL,
                    &[
                        ("client", "weaver"),
                        ("client_type", "weaver"),
                        ("kind", "queue"),
                        ("result", "success"),
                    ],
                ),
                Some(DebugValue::Counter(1))
            ));
        }

        #[test]
        fn describe_download_client_router_metrics_registers_every_family() {
            let recorder = DebuggingRecorder::new();
            let snapshotter = recorder.snapshotter();
            let config = test_config("client-1", "Attic SAB", "SABnzbd", 0);
            with_local_recorder(&recorder, || {
                describe_download_client_router_metrics();
                // Descriptions alone are not "seen" metrics, so touch each family.
                record_client_read_metrics(
                    &config,
                    DownloadFeedbackReadKind::Queue,
                    Duration::from_millis(1),
                    true,
                );
                record_client_up(download_client_metric_labels(&config), true);
            });

            let described = snapshotter
                .snapshot()
                .into_vec()
                .into_iter()
                .filter(|(_, _, description, _)| description.is_some())
                .map(|(key, _, _, _)| key.key().name().to_string())
                .collect::<std::collections::BTreeSet<_>>();
            for family in [
                DOWNLOAD_CLIENT_REFRESH_TOTAL,
                DOWNLOAD_CLIENT_REFRESH_DURATION_SECONDS,
                DOWNLOAD_CLIENT_UP,
            ] {
                assert!(described.contains(family), "missing HELP for {family}");
            }
        }
    }

    fn null_staged_nzb_store() -> Arc<dyn StagedNzbStore> {
        Arc::new(scryer_application::NullStagedNzbStore)
    }

    fn test_pipeline_limit() -> Arc<Semaphore> {
        Arc::new(Semaphore::new(4))
    }

    fn disabled_test_config(
        id: &str,
        name: &str,
        client_type: &str,
        priority: i64,
    ) -> DownloadClientConfig {
        DownloadClientConfig {
            is_enabled: false,
            ..test_config(id, name, client_type, priority)
        }
    }

    #[derive(Default)]
    struct RecordingStagedNzbStore {
        deleted_ids: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl StagedNzbStore for RecordingStagedNzbStore {
        async fn create_pending_staged_nzb(
            &self,
            _source_url: &str,
            _title_id: Option<&str>,
        ) -> AppResult<scryer_application::PendingStagedNzb> {
            Err(AppError::Repository("not used in this test".into()))
        }

        async fn finalize_pending_staged_nzb(
            &self,
            _pending: scryer_application::PendingStagedNzb,
            _raw_size_bytes: u64,
        ) -> AppResult<StagedNzbRef> {
            Err(AppError::Repository("not used in this test".into()))
        }

        async fn delete_staged_nzb(&self, staged_nzb: &StagedNzbRef) -> AppResult<bool> {
            self.deleted_ids.lock().unwrap().push(staged_nzb.id.clone());
            Ok(true)
        }

        async fn prune_staged_nzbs_older_than(
            &self,
            _older_than: chrono::DateTime<Utc>,
        ) -> AppResult<u32> {
            Ok(0)
        }

        fn mark_artifact_active(&self, _path: &Path) -> AppResult<()> {
            Ok(())
        }

        fn mark_artifact_inactive(&self, _path: &Path) -> AppResult<()> {
            Ok(())
        }
    }

    #[test]
    fn a_native_client_type_is_never_handed_to_a_plugin() {
        let plugin_client = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: Vec::new(),
                clients: vec![("client".to_string(), plugin_client.clone())],
            });
        let built = |client_type: &str| {
            PrioritizedDownloadClientRouter::client_from_config(
                &test_config("client", "Client", client_type, 0),
                null_staged_nzb_store(),
                test_pipeline_limit(),
                Some(&plugin_provider),
                Duration::from_secs(1),
                None,
                &super::super::weaver::WeaverShared::default(),
            )
        };

        let holders = Arc::strong_count(&plugin_client);
        for native in scryer_application::NATIVE_DOWNLOAD_CLIENT_TYPES {
            let _native = built(native);
            assert_eq!(Arc::strong_count(&plugin_client), holders, "{native}");
        }
        let _plugin = built("synthetic-client").unwrap();
        assert_eq!(Arc::strong_count(&plugin_client), holders + 1);
    }

    #[tokio::test]
    async fn mapped_indexer_selects_lower_priority_client_and_applies_scope_policy() {
        let primary = Arc::new(MockDownloadClient::default());
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("secondary".to_string());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 10),
                ],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{
                        "primary": { "enabled": true },
                        "secondary": {
                            "enabled": true,
                            "category": "Movies",
                            "recentQueuePriority": "high"
                        }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );

        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Mapped Release".to_string()),
            None,
            None,
        );
        request.resolved_download_artifact = Some(resolved_nzb_fixture());
        request.indexer_id = Some("indexer-1".to_string());
        request.is_recent = Some(true);
        router
            .submit_download(&request)
            .await
            .expect("mapped client should accept compatible release");

        assert!(primary.submissions.lock().unwrap().is_empty());
        let submissions = secondary.submissions.lock().unwrap();
        assert_eq!(submissions.len(), 1);
        assert_eq!(submissions[0].category.as_deref(), Some("Movies"));
        assert_eq!(submissions[0].queue_priority.as_deref(), Some("high"));
    }

    #[tokio::test]
    async fn grab_preview_and_submission_enforce_mapping_and_protocol() {
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("mapped".into());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("other", "Other", "sabnzbd", 0),
                    test_config("mapped", "Mapped", "sabnzbd", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );
        let options = router
            .indexer_grab_clients(&test_title(), Some("indexer-1"), DownloadSourceKind::NzbUrl)
            .await
            .unwrap();
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].id, "mapped");
        assert!(options[0].mapped);
        assert!(
            router
                .indexer_grab_clients(
                    &test_title(),
                    Some("indexer-1"),
                    DownloadSourceKind::MagnetUri
                )
                .await
                .is_err()
        );
        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".into()),
            Some(DownloadSourceKind::NzbUrl),
            None,
            None,
            None,
        );
        request.indexer_id = Some("indexer-1".into());
        request.pinned_download_client_id = Some("other".into());
        assert!(matches!(
            router.submit_download(&request).await,
            Err(AppError::Validation(_) | AppError::ValidationRefused { .. })
        ));
    }

    #[tokio::test]
    async fn grab_preview_refuses_missing_disabled_and_scope_excluded_mappings() {
        for case in ["missing", "disabled", "excluded"] {
            let mut indexer = test_indexer_config("https://indexer.example/api");
            indexer.download_client_id = Some("mapped".into());
            let mut config = test_config("mapped", "Mapped", "weaver", 1);
            config.is_enabled = case != "disabled";
            let router = PrioritizedDownloadClientRouter::new(
                Arc::new(MockDownloadClientConfigRepository {
                    configs: if case == "missing" {
                        vec![]
                    } else {
                        vec![config]
                    },
                }),
                Arc::new(MockSettingsRepository {
                    routing_by_scope: if case == "excluded" {
                        HashMap::from([("movie".into(), r#"{"mapped":{"enabled":false}}"#.into())])
                    } else {
                        HashMap::new()
                    },
                }),
                null_staged_nzb_store(),
                test_pipeline_limit(),
                None,
            )
            .with_indexer_config_repositories(
                Arc::new(RoutingIndexerConfigRepository {
                    configs: vec![indexer],
                }),
                Arc::new(EmptyProxyConfigRepository),
            );
            assert!(
                router
                    .indexer_grab_clients(
                        &test_title(),
                        Some("indexer-1"),
                        DownloadSourceKind::NzbUrl
                    )
                    .await
                    .is_err(),
                "{case}"
            );
        }
    }

    #[tokio::test]
    async fn operator_category_distinguishes_omitted_custom_and_client_default() {
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("client", "Client", "weaver", 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".into(),
                    r#"{"client":{"enabled":true,"category":"routed"}}"#.into(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        );
        for (pinned, category, expected) in [
            (false, Some("caller"), Some("routed")),
            (true, None, Some("routed")),
            (true, Some("custom"), Some("custom")),
            (true, Some(""), None),
        ] {
            let mut request = DownloadClientAddRequest::from_legacy(
                &test_title(),
                None,
                Some(DownloadSourceKind::NzbUrl),
                None,
                None,
                category.map(str::to_string),
            );
            request.pinned_download_client_id = pinned.then(|| "client".into());
            let (effective, _) = router
                .apply_selected_client_routing(&request, "client")
                .await
                .unwrap();
            assert_eq!(effective.category.as_deref(), expected);
        }
    }

    #[tokio::test]
    async fn category_discovery_reports_unsupported_and_bounds_stalled_adapters() {
        struct StalledCategories;
        #[async_trait]
        impl DownloadClient for StalledCategories {
            async fn submit_download(
                &self,
                _: &DownloadClientAddRequest,
            ) -> AppResult<DownloadGrabResult> {
                unreachable!()
            }
            async fn discover_categories(&self, _: &str) -> AppResult<Option<Vec<String>>> {
                std::future::pending().await
            }
        }
        assert_eq!(
            MockDownloadClient::default()
                .discover_categories("client")
                .await
                .unwrap(),
            None
        );
        let wrapped = FeedbackTimeoutDownloadClient::new(
            Arc::new(StalledCategories),
            Duration::from_millis(5),
        );
        assert!(matches!(
            wrapped.discover_categories("client").await,
            Err(AppError::DownloadFeedbackTimeout(_))
        ));
    }

    #[tokio::test]
    async fn a_pinned_client_wins_over_routing_order_and_keeps_its_routing_category() {
        let primary = Arc::new(MockDownloadClient::default());
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 10),
                ],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{
                        "primary": { "enabled": true },
                        "secondary": { "enabled": true, "category": "Unlinked" }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Pinned Release".to_string()),
            None,
            None,
        );
        request.resolved_download_artifact = Some(resolved_nzb_fixture());
        request.pinned_download_client_id = Some("secondary".to_string());
        router
            .submit_download(&request)
            .await
            .expect("pinned client should accept the release");

        assert!(
            primary.submissions.lock().unwrap().is_empty(),
            "the higher-priority client must not be routed to"
        );
        let submissions = secondary.submissions.lock().unwrap();
        assert_eq!(submissions.len(), 1);
        assert_eq!(submissions[0].category.as_deref(), Some("Unlinked"));
    }

    #[tokio::test]
    async fn a_pinned_client_that_is_missing_or_disabled_is_refused() {
        let primary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("primary".to_string(), primary.clone())],
            });
        let mut retired = test_config("retired", "Retired", "qbittorrent", 5);
        retired.is_enabled = false;
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0), retired],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        for pinned in ["retired", "does-not-exist"] {
            let mut request = DownloadClientAddRequest::from_legacy(
                &test_title(),
                Some("https://indexer.example/release.nzb".to_string()),
                Some(DownloadSourceKind::NzbUrl),
                Some("Pinned Release".to_string()),
                None,
                None,
            );
            request.resolved_download_artifact = Some(resolved_nzb_fixture());
            request.pinned_download_client_id = Some(pinned.to_string());
            let error = router
                .submit_download(&request)
                .await
                .expect_err("an unusable pinned client must not fall back");
            assert!(
                matches!(
                    error,
                    AppError::Validation(_) | AppError::ValidationRefused { .. }
                ),
                "{pinned}: {error:?}"
            );
        }
        assert!(
            primary.submissions.lock().unwrap().is_empty(),
            "a refused pin must never fall back to another client"
        );
    }

    #[tokio::test]
    async fn indexed_submission_without_mapping_preserves_automatic_failover() {
        let primary = Arc::new(MockDownloadClient {
            submit_error: Mutex::new(Some(MockSubmitError::Repository)),
            ..Default::default()
        });
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![test_indexer_config("https://indexer.example/api")],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );
        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Automatic Indexed Release".to_string()),
            None,
            None,
        );
        request.resolved_download_artifact = Some(resolved_nzb_fixture());
        request.indexer_id = Some("indexer-1".to_string());
        let first_attempt_id = scryer_domain::download_identity::DownloadId::parse(
            "00000000-0000-4000-8000-000000000011",
        )
        .expect("fixed UUID should parse");
        request.download_id = Some(first_attempt_id);

        let result = router
            .submit_download(&request)
            .await
            .expect("automatic route should fail over for an unmapped indexer");
        assert_eq!(result.client_id.as_deref(), Some("secondary"));
        let primary_submissions = primary.submissions.lock().unwrap();
        let secondary_submissions = secondary.submissions.lock().unwrap();
        assert_eq!(primary_submissions.len(), 1);
        assert_eq!(secondary_submissions.len(), 1);
        let second_attempt_id = secondary_submissions[0]
            .download_id
            .expect("fallback attempt should carry an ID");
        assert_eq!(primary_submissions[0].download_id, Some(first_attempt_id));
        assert_eq!(second_attempt_id, first_attempt_id);
        assert_eq!(result.download_id, Some(first_attempt_id));
    }

    #[tokio::test]
    async fn indexed_submission_fails_closed_without_indexer_repository() {
        let client = Arc::new(MockDownloadClient::default());
        let router = nzb_bytes_router(client.clone());
        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Missing Wiring Release".to_string()),
            None,
            None,
        );
        request.indexer_id = Some("missing-indexer".to_string());

        let error = router
            .submit_download(&request)
            .await
            .expect_err("indexed submission must not fall back to automatic routing");
        assert!(matches!(
            error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("missing-indexer") && message.contains("not wired")
        ));
        assert!(client.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn indexed_submission_fails_closed_when_indexer_row_is_missing() {
        let client = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("primary".to_string(), client.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: Vec::new(),
            }),
            Arc::new(EmptyProxyConfigRepository),
        );
        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Missing Row Release".to_string()),
            None,
            None,
        );
        request.indexer_id = Some("missing-row".to_string());

        let error = router
            .submit_download(&request)
            .await
            .expect_err("missing indexer rows must fail closed");
        assert!(matches!(
            error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("missing-row") && message.contains("not found")
        ));
        assert!(client.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn mapped_enqueue_failure_does_not_fallback_and_names_route() {
        let mapped = Arc::new(MockDownloadClient {
            submit_error: Mutex::new(Some(MockSubmitError::Repository)),
            ..Default::default()
        });
        let fallback = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("mapped".to_string(), mapped.clone()),
                    ("fallback".to_string(), fallback.clone()),
                ],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("mapped".to_string());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("mapped", "Mapped", "qbittorrent", 0),
                    test_config("fallback", "Fallback", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );

        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Mapped Failure Release".to_string()),
            None,
            None,
        );
        request.resolved_download_artifact = Some(resolved_nzb_fixture());
        request.indexer_id = Some("indexer-1".to_string());

        let error = router
            .submit_download(&request)
            .await
            .expect_err("mapped enqueue failures must not fall back");
        assert!(matches!(
            error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("Indexer")
                    && message.contains("Mapped")
                    && !message.contains("indexer-1")
                    && message.contains("download submission failed")
        ));
        assert_eq!(mapped.submissions.lock().unwrap().len(), 1);
        assert!(fallback.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn mapped_ambiguous_submit_preserves_ambiguity_without_fallback() {
        let mapped = Arc::new(MockDownloadClient {
            submit_error: Mutex::new(Some(MockSubmitError::Ambiguous)),
            ..Default::default()
        });
        let fallback = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("mapped".to_string(), mapped.clone()),
                    ("fallback".to_string(), fallback.clone()),
                ],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("mapped".to_string());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("mapped", "Mapped", "qbittorrent", 0),
                    test_config("fallback", "Fallback", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );
        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Ambiguous Mapped Release".to_string()),
            None,
            None,
        );
        request.resolved_download_artifact = Some(resolved_nzb_fixture());
        request.indexer_id = Some("indexer-1".to_string());

        assert!(
            router
                .submit_download(&request)
                .await
                .is_err_and(|error| error.is_download_submit_ambiguous())
        );
        assert_eq!(mapped.submissions.lock().unwrap().len(), 1);
        assert!(fallback.submissions.lock().unwrap().is_empty());
    }

    /// A router whose indexer is mapped to `mapped`, with `fallback` next in
    /// priority, both built from the given mock clients.
    fn mapped_router(
        mapped: Arc<MockDownloadClient>,
        fallback: Arc<MockDownloadClient>,
    ) -> PrioritizedDownloadClientRouter {
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("mapped".to_string(), mapped),
                    ("fallback".to_string(), fallback),
                ],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("mapped".to_string());
        PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("mapped", "Mapped", "qbittorrent", 0),
                    test_config("fallback", "Fallback", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        )
    }

    fn mapped_request(release: &str) -> DownloadClientAddRequest {
        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some(release.to_string()),
            None,
            None,
        );
        request.resolved_download_artifact = Some(resolved_nzb_fixture());
        request.indexer_id = Some("indexer-1".to_string());
        request
    }

    #[tokio::test]
    async fn mapped_client_refusal_keeps_its_reason_code() {
        for reason in [
            scryer_application::torbox_refusal::TorboxRefusal::NotCached,
            scryer_application::torbox_refusal::TorboxRefusal::DuplicateItem,
        ] {
            let mapped = Arc::new(MockDownloadClient {
                submit_error: Mutex::new(Some(MockSubmitError::Refused(reason))),
                ..Default::default()
            });
            let fallback = Arc::new(MockDownloadClient::default());
            let router = mapped_router(mapped.clone(), fallback.clone());

            let error = router
                .submit_download(&mapped_request("Refused Mapped Release"))
                .await
                .expect_err("a refused mapped submission fails");
            assert_eq!(error.validation_reason(), Some(reason.code()), "{error}");
            assert!(!error.is_retryable_download_submit_failure());
            assert_eq!(mapped.submissions.lock().unwrap().len(), 1);
            assert!(
                fallback.submissions.lock().unwrap().is_empty(),
                "a refusal never falls back"
            );
        }
    }

    #[tokio::test]
    async fn a_mapped_client_answer_under_a_named_condition_keeps_its_code() {
        use scryer_application::torbox_refusal::TorboxRefusal;
        for (failure, reason) in [
            (
                MockSubmitError::TemporaryLimit(TorboxRefusal::ActiveLimit),
                TorboxRefusal::ActiveLimit,
            ),
            (
                MockSubmitError::Missing(TorboxRefusal::ItemNotFound),
                TorboxRefusal::ItemNotFound,
            ),
            (
                MockSubmitError::KeyRejected(TorboxRefusal::TokenRejected),
                TorboxRefusal::TokenRejected,
            ),
        ] {
            let mapped = Arc::new(MockDownloadClient {
                submit_error: Mutex::new(Some(failure)),
                ..Default::default()
            });
            let fallback = Arc::new(MockDownloadClient::default());
            let router = mapped_router(mapped.clone(), fallback.clone());

            let error = router
                .submit_download(&mapped_request("Named Mapped Release"))
                .await
                .expect_err("the mapped client's answer fails the grab");
            assert_eq!(error.reason(), Some(reason.code()), "{error}");
            assert!(!error.is_download_submit_unavailable(), "{error}");
            assert_eq!(mapped.submissions.lock().unwrap().len(), 1);
            assert!(fallback.submissions.lock().unwrap().is_empty());
        }
    }

    #[tokio::test]
    async fn mapped_client_failures_without_a_refusal_stay_unavailable() {
        for failure in [
            MockSubmitError::Repository,
            MockSubmitError::SubmitUnavailable,
        ] {
            let mapped = Arc::new(MockDownloadClient {
                submit_error: Mutex::new(Some(failure)),
                ..Default::default()
            });
            let fallback = Arc::new(MockDownloadClient::default());
            let router = mapped_router(mapped.clone(), fallback.clone());

            let error = router
                .submit_download(&mapped_request("Unavailable Mapped Release"))
                .await
                .expect_err("an unavailable mapped client fails");
            assert!(error.is_download_submit_unavailable(), "{error}");
            assert_eq!(error.reason(), None);
            assert!(fallback.submissions.lock().unwrap().is_empty());
        }
    }

    #[tokio::test]
    async fn missing_mapped_client_cleans_staged_nzb_without_fallback() {
        let fallback = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("fallback".to_string(), fallback.clone())],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("deleted-client".to_string());
        let staged_store = Arc::new(RecordingStagedNzbStore::default());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("fallback", "Fallback", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            staged_store.clone(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );

        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Missing Mapped Client Release".to_string()),
            None,
            None,
        );
        request.indexer_id = Some("indexer-1".to_string());
        request.staged_nzb = Some(StagedNzbRef {
            password_candidates: Default::default(),
            id: "staged-missing-client".to_string(),
            compressed_path: std::path::PathBuf::from("/tmp/staged-missing-client.nzb.zst"),
            raw_size_bytes: 128,
        });

        let error = router
            .submit_download(&request)
            .await
            .expect_err("missing mapped clients must fail closed");
        assert!(matches!(
            error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("Indexer")
                    && !message.contains("deleted-client")
                    && message.contains("does not exist")
        ));
        assert_eq!(
            staged_store.deleted_ids.lock().unwrap().as_slice(),
            &["staged-missing-client".to_string()]
        );
        assert!(fallback.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn incompatible_mapped_client_cleans_staged_nzb_without_fallback() {
        let mapped = Arc::new(MockDownloadClient::default());
        let fallback = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_url".to_string()],
                clients: vec![
                    ("mapped".to_string(), mapped.clone()),
                    ("fallback".to_string(), fallback.clone()),
                ],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("mapped".to_string());
        let staged_store = Arc::new(RecordingStagedNzbStore::default());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("mapped", "Mapped", "qbittorrent", 0),
                    test_config("fallback", "Fallback", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            staged_store.clone(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );

        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Incompatible Mapped Release".to_string()),
            None,
            None,
        );
        request.indexer_id = Some("indexer-1".to_string());
        request.staged_nzb = Some(StagedNzbRef {
            password_candidates: Default::default(),
            id: "staged-incompatible".to_string(),
            compressed_path: std::path::PathBuf::from("/tmp/staged-incompatible.nzb.zst"),
            raw_size_bytes: 128,
        });

        let error = router
            .submit_download(&request)
            .await
            .expect_err("artifact-incompatible mapped clients must fail closed");
        assert!(matches!(
            error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("Indexer")
                    && message.contains("Mapped")
                    && message.contains("cannot handle NZB URL releases")
        ));
        assert_eq!(
            staged_store.deleted_ids.lock().unwrap().as_slice(),
            &["staged-incompatible".to_string()]
        );
        assert!(mapped.submissions.lock().unwrap().is_empty());
        assert!(fallback.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn mapped_client_disabled_in_effective_scope_fails_closed() {
        let mapped = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("mapped".to_string(), mapped.clone())],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("mapped".to_string());
        let staged_store = Arc::new(RecordingStagedNzbStore::default());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("mapped", "Mapped", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{"mapped": {"enabled": false}}"#.to_string(),
                )]),
            }),
            staged_store.clone(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );

        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Scoped Disabled Release".to_string()),
            None,
            None,
        );
        request.indexer_id = Some("indexer-1".to_string());
        request.staged_nzb = Some(StagedNzbRef {
            password_candidates: Default::default(),
            id: "staged-scope-disabled".to_string(),
            compressed_path: std::path::PathBuf::from("/tmp/staged-scope-disabled.nzb.zst"),
            raw_size_bytes: 128,
        });

        let error = router
            .submit_download(&request)
            .await
            .expect_err("scope-disabled mapped clients must fail closed");
        assert!(matches!(
            error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("Indexer")
                    && message.contains("Mapped")
                    && message.contains("disabled in the effective scope")
        ));
        assert_eq!(
            staged_store.deleted_ids.lock().unwrap().as_slice(),
            &["staged-scope-disabled".to_string()]
        );
        assert!(mapped.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn globally_disabled_mapped_client_cleans_staged_nzb_without_fallback() {
        let mapped = Arc::new(MockDownloadClient::default());
        let fallback = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("mapped".to_string(), mapped.clone()),
                    ("fallback".to_string(), fallback.clone()),
                ],
            });
        let mut indexer = test_indexer_config("https://indexer.example/api");
        indexer.download_client_id = Some("mapped".to_string());
        let staged_store = Arc::new(RecordingStagedNzbStore::default());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    disabled_test_config("mapped", "Mapped", "qbittorrent", 0),
                    test_config("fallback", "Fallback", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            staged_store.clone(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![indexer],
            }),
            Arc::new(EmptyProxyConfigRepository),
        );

        let mut request = DownloadClientAddRequest::from_legacy(
            &test_title(),
            Some("https://indexer.example/release.nzb".to_string()),
            Some(DownloadSourceKind::NzbUrl),
            Some("Disabled Mapped Release".to_string()),
            None,
            None,
        );
        request.indexer_id = Some("indexer-1".to_string());
        request.staged_nzb = Some(StagedNzbRef {
            password_candidates: Default::default(),
            id: "staged-1".to_string(),
            compressed_path: std::path::PathBuf::from("/tmp/staged-1.nzb.zst"),
            raw_size_bytes: 128,
        });

        let error = router
            .submit_download(&request)
            .await
            .expect_err("globally disabled mapped clients must fail closed");
        assert!(matches!(
            error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("Indexer")
                    && message.contains("Mapped")
                    && message.contains("globally disabled")
        ));
        assert_eq!(
            staged_store.deleted_ids.lock().unwrap().as_slice(),
            &["staged-1".to_string()]
        );
        assert!(mapped.submissions.lock().unwrap().is_empty());
        assert!(fallback.submissions.lock().unwrap().is_empty());
    }

    fn test_queue_item(id: &str) -> DownloadQueueItem {
        DownloadQueueItem {
            post_processing_stage: None,
            supports_pause: true,
            supports_resume: true,
            client_job_protocol: None,
            attention_reason_code: None,
            id: format!("queue-{id}"),
            title_id: None,
            episode_id: None,
            title_name: "Test Download".to_string(),
            facet: None,
            category: None,
            client_id: String::new(),
            client_name: String::new(),
            client_type: "mock".to_string(),
            state: scryer_domain::DownloadQueueState::Queued,
            progress_percent: 0,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            size_bytes: None,
            downloaded_bytes: None,
            remaining_seconds: None,
            queued_at: None,
            last_updated_at: None,
            attention_required: false,
            attention_reason: None,
            download_client_item_id: id.to_string(),
            download_id: None,
            import_status: None,
            import_type: None,
            import_error_code: None,
            import_error_message: None,
            imported_at: None,
            delete_status: None,
            delete_error_message: None,
            source_provider: None,
            is_scryer_origin: false,
            tracked_state: None,
            tracked_status: None,
            tracked_status_messages: Vec::new(),
            tracked_match_type: None,
            tracked_import_retry_at: None,
            seeding: None,
            attention_declared_extent: None,
            attention_source_fault: None,
        }
    }

    fn no_client_router() -> PrioritizedDownloadClientRouter {
        PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository { configs: vec![] }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        )
    }

    #[tokio::test]
    async fn persisted_proxy_assignments_never_silently_fall_back_to_direct_traffic() {
        let router = no_client_router();
        let mut config = test_config("client", "Client", "sabnzbd", 0);
        assert!(
            router
                .proxy_for_download_client(&config)
                .await
                .unwrap()
                .is_none()
        );
        for id in ["", " ", "missing-proxy"] {
            config.proxy_config_id = Some(id.into());
            assert!(
                router.proxy_for_download_client(&config).await.is_err(),
                "assignment {id:?} must block direct traffic"
            );
        }
    }

    #[tokio::test]
    async fn no_configured_clients_return_empty_feedback_reads() {
        let router = no_client_router();

        assert!(router.list_queue().await.unwrap().is_empty());
        assert!(
            router
                .list_queue_excluding_client_types(&["weaver"])
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            router
                .list_queue_for_title("title-1")
                .await
                .unwrap()
                .is_empty()
        );
        assert!(router.list_history().await.unwrap().is_empty());
        assert!(router.list_history_page(0, 10).await.unwrap().is_empty());
        assert!(router.list_recent_activity(10).await.unwrap().is_empty());
        assert!(
            router
                .list_recent_activity_for_title("title-1", 10)
                .await
                .unwrap()
                .is_empty()
        );
        assert!(router.list_completed_downloads().await.unwrap().is_empty());
        assert!(
            router
                .list_recent_completed_downloads_for_client_scope(10, &[], &[], &[])
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn router_rejects_unresolved_urls_without_fetching_them() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .respond_with(wiremock::ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let request = test_add_request(&server.uri(), Some(DownloadSourceKind::NzbUrl));
        let error = no_client_router()
            .prepare_download_request(&request, None)
            .await
            .expect_err("router must require a resolved artifact");
        assert!(error.to_string().contains("before client routing"));
    }

    #[tokio::test]
    async fn no_configured_clients_do_not_submit_or_route_queue_actions() {
        let router = no_client_router();

        let submit_error = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect_err("no configured clients should make submit unavailable");

        assert!(matches!(
            submit_error,
            AppError::DownloadSubmitUnavailable(message)
                if message.contains("no enabled download clients configured")
        ));
        assert!(matches!(
            router.pause_queue_item("job-1").await,
            Err(AppError::ValidationRefused { reason, .. })
                if reason == crate::error_reasons::DownloadClientReason::ItemNotFound.code()
        ));
        assert!(matches!(
            router.resume_queue_item("job-1").await,
            Err(AppError::ValidationRefused { reason, .. })
                if reason == crate::error_reasons::DownloadClientReason::ItemNotFound.code()
        ));
        assert!(matches!(
            router.delete_queue_item("job-1", false, false).await,
            Err(AppError::ValidationRefused { reason, .. })
                if reason == crate::error_reasons::DownloadClientReason::ItemNotFound.code()
        ));
    }

    #[tokio::test]
    async fn submit_download_skips_incompatible_clients_by_source_kind() {
        let torrent_client = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string(), "magnet_uri".to_string()],
                clients: vec![("torrent".to_string(), torrent_client.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("nzb", "NZBGet", "nzbget", 0),
                    test_config("torrent", "qBittorrent", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let result = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: None,
                staged_nzb: None,
                resolved_download_artifact: Some(ResolvedDownloadArtifact::TorrentFile {
                    bytes: b"d4:infod4:name4:testee".to_vec().into(),
                    file_name: Some("file.torrent".to_string()),
                    content_type: Some("application/x-bittorrent".to_string()),
                    info_hash_hint: None,
                }),
                source_kind: Some(DownloadSourceKind::TorrentFile),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("torrent request should route to torrent client");

        assert_eq!(result.client_type, "qbittorrent");
        assert_eq!(torrent_client.submissions.lock().unwrap().len(), 1);
    }

    /// A plugin provider whose clients declare HTTP transports per client
    /// type, the way an `http`-family download-client descriptor does.
    struct HttpMockDownloadClientPluginProvider {
        capabilities: HashMap<String, scryer_domain::DownloadClientHttpCapabilities>,
        clients: Vec<(String, Arc<dyn DownloadClient>)>,
    }

    impl DownloadClientPluginProvider for HttpMockDownloadClientPluginProvider {
        fn client_for_config(
            &self,
            config: &DownloadClientConfig,
        ) -> Option<Arc<dyn DownloadClient>> {
            self.clients
                .iter()
                .find(|(id, _)| id == &config.id)
                .map(|(_, client)| Arc::clone(client))
        }

        fn available_provider_types(&self) -> Vec<String> {
            self.capabilities.keys().cloned().collect()
        }

        fn accepted_inputs_for_provider(&self, _provider_type: &str) -> Vec<String> {
            vec!["http_resource".to_string()]
        }

        fn http_capabilities_for_provider(
            &self,
            provider_type: &str,
        ) -> Option<scryer_domain::DownloadClientHttpCapabilities> {
            self.capabilities.get(provider_type).cloned()
        }
    }

    fn http_capabilities(
        transports: &[scryer_domain::HttpTransportCapability],
    ) -> scryer_domain::DownloadClientHttpCapabilities {
        scryer_domain::DownloadClientHttpCapabilities {
            transports: transports.to_vec(),
            ..Default::default()
        }
    }

    fn http_request(
        resources: Vec<scryer_plugin_sdk::PluginHttpResource>,
    ) -> DownloadClientAddRequest {
        let release = scryer_plugin_sdk::PluginHttpRelease {
            provider: "mediathek".to_string(),
            item_id: "item-1".to_string(),
            page_url: "https://provider.invalid/watch/item-1".to_string(),
            resources,
            ..Default::default()
        };
        let offered = release.offered_transports();
        DownloadClientAddRequest {
            http: Some(scryer_plugin_sdk::PluginHttpDownloadSource {
                selected: scryer_plugin_sdk::PluginHttpSelection {
                    transport_preference: offered,
                    ..Default::default()
                },
                policy: scryer_plugin_sdk::PluginHttpPolicy {
                    output_basename: "Example-1".to_string(),
                    ..Default::default()
                },
                release,
            }),
            title: test_title(),
            search_facet: None,
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            download_id: None,
            source_hint: Some("https://provider.invalid/watch/item-1".to_string()),
            staged_nzb: None,
            resolved_download_artifact: None,
            source_kind: Some(DownloadSourceKind::HttpResource),
            source_title: Some("Example Episode".to_string()),
            source_password: None,
            category: None,
            queue_priority: None,
            download_directory: None,
            release_title: Some("Example Episode".to_string()),
            indexer_name: None,
            indexer_id: None,
            info_hash_hint: None,
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: None,
        }
    }

    fn http_resource(
        transport: scryer_plugin_sdk::HttpTransport,
    ) -> scryer_plugin_sdk::PluginHttpResource {
        scryer_plugin_sdk::PluginHttpResource {
            transport,
            role: scryer_plugin_sdk::HttpResourceRole::Muxed,
            url: "https://cdn.invalid/stream".to_string(),
            expires_at: None,
            headers: Vec::new(),
            auth_ref: None,
            size_bytes: None,
            size_estimate: None,
            validators: Default::default(),
            container: None,
            video: None,
            audio: None,
            subtitle: None,
            separate_tracks: false,
            range_support: Default::default(),
        }
    }

    fn http_router(
        configs: Vec<DownloadClientConfig>,
        provider: HttpMockDownloadClientPluginProvider,
    ) -> PrioritizedDownloadClientRouter {
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> = Arc::new(provider);
        PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository { configs }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
    }

    #[tokio::test]
    async fn submit_download_routes_http_release_to_a_client_declaring_an_offered_transport() {
        let page_client = Arc::new(MockDownloadClient::default());
        let file_client = Arc::new(MockDownloadClient::default());
        let router = http_router(
            vec![
                test_config("page", "Page Client", "page_client", 0),
                test_config("file", "File Client", "file_client", 1),
            ],
            HttpMockDownloadClientPluginProvider {
                capabilities: HashMap::from([
                    (
                        "page_client".to_string(),
                        http_capabilities(&[scryer_domain::HttpTransportCapability::ProviderPage]),
                    ),
                    (
                        "file_client".to_string(),
                        http_capabilities(&[
                            scryer_domain::HttpTransportCapability::DirectFile,
                            scryer_domain::HttpTransportCapability::Hls,
                        ]),
                    ),
                ]),
                clients: vec![
                    ("page".to_string(), page_client.clone()),
                    ("file".to_string(), file_client.clone()),
                ],
            },
        );

        // Offers HLS and a direct file; the page-only client (higher priority)
        // declares neither, so the file client takes it with the host order
        // narrowed to what it declared.
        let result = router
            .submit_download(&http_request(vec![
                http_resource(scryer_plugin_sdk::HttpTransport::Hls),
                http_resource(scryer_plugin_sdk::HttpTransport::DirectFile),
                http_resource(scryer_plugin_sdk::HttpTransport::Dash),
            ]))
            .await
            .expect("a client declaring an offered transport takes the release");

        assert_eq!(result.client_id.as_deref(), Some("file"));
        assert!(page_client.submissions.lock().unwrap().is_empty());
        let submissions = file_client.submissions.lock().unwrap();
        assert_eq!(submissions.len(), 1);
        let http = submissions[0]
            .http
            .as_ref()
            .expect("http block survives routing");
        assert_eq!(
            http.selected.transport_preference,
            vec![
                scryer_plugin_sdk::HttpTransport::Hls,
                scryer_plugin_sdk::HttpTransport::DirectFile
            ]
        );
    }

    #[tokio::test]
    async fn submit_download_refuses_http_release_no_client_can_transport() {
        let file_client = Arc::new(MockDownloadClient::default());
        let router = http_router(
            vec![test_config("file", "File Client", "file_client", 0)],
            HttpMockDownloadClientPluginProvider {
                capabilities: HashMap::from([(
                    "file_client".to_string(),
                    http_capabilities(&[scryer_domain::HttpTransportCapability::DirectFile]),
                )]),
                clients: vec![("file".to_string(), file_client.clone())],
            },
        );

        // No resources: a provider-page release, which only a page-capable
        // client can take.
        let error = router
            .submit_download(&http_request(Vec::new()))
            .await
            .expect_err("a provider-page release must not reach a direct-file-only client");

        assert!(
            matches!(error, AppError::DownloadSubmitUnavailable(ref message) if message.contains("provider page")),
            "{error:?}"
        );
        assert!(file_client.submissions.lock().unwrap().is_empty());
    }

    /// Head shape taken from the incident NZB: the indexer declared the
    /// release as anime, and Scryer submitted it for a live-action series.
    const ANIME_CATEGORY_NZB: &[u8] = br#"<?xml version="1.0" encoding="iso-8859-1" ?>
<nzb xmlns="http://www.newzbin.com/DTD/2003/nzb">
<head>
 <meta type="name">Tide.Chart.S02.DANiSH.JAPANESE.1080p.WEB.H264</meta>
 <meta type="category">TV &gt; Anime</meta>
</head>
<file poster="poster@example.invalid" date="1700000000" subject="[1/1] - &quot;tide.chart.par2&quot;"></file>
</nzb>"#;

    fn nzb_bytes_router(client: Arc<MockDownloadClient>) -> PrioritizedDownloadClientRouter {
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb".to_string()],
                clients: vec![("nzb".to_string(), client)],
            });
        PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("nzb", "Plugin NZB", "plugin-nzb", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
    }

    fn resolved_nzb_request(facet: MediaFacet) -> DownloadClientAddRequest {
        DownloadClientAddRequest {
            http: None,
            title: test_title_for_facet(facet),
            search_facet: None,
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            download_id: None,
            source_hint: Some("https://example.invalid/release.nzb".to_string()),
            staged_nzb: None,
            resolved_download_artifact: Some(ResolvedDownloadArtifact::Nzb {
                password_candidates: Default::default(),
                bytes: ANIME_CATEGORY_NZB.to_vec().into(),
                file_name: Some("release.nzb".to_string()),
                content_type: Some("application/x-nzb".to_string()),
            }),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            source_title: Some("Tide.Chart.S02.DANiSH.JAPANESE.1080p.WEB.H264".to_string()),
            source_password: None,
            category: None,
            queue_priority: None,
            download_directory: None,
            release_title: None,
            indexer_name: None,
            indexer_id: None,
            info_hash_hint: None,
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: None,
        }
    }

    #[tokio::test]
    async fn submit_download_blocks_nzb_bytes_whose_category_contradicts_the_subject() {
        let client = Arc::new(MockDownloadClient::default());
        let router = nzb_bytes_router(client.clone());

        let error = router
            .submit_download(&resolved_nzb_request(MediaFacet::Series))
            .await
            .expect_err("an anime-categorized nzb must not be submitted for a series subject");

        assert!(
            error.validation_reason() == Some("INDEXER_CATEGORY_MISMATCH"),
            "expected a definitive category_mismatch veto, got {error:?}"
        );
        assert!(
            client.submissions.lock().unwrap().is_empty(),
            "the download client must never receive a vetoed release"
        );
    }

    #[tokio::test]
    async fn submit_download_passes_nzb_bytes_whose_category_matches_the_subject() {
        let client = Arc::new(MockDownloadClient::default());
        let router = nzb_bytes_router(client.clone());

        router
            .submit_download(&resolved_nzb_request(MediaFacet::Anime))
            .await
            .expect("the same bytes are exactly right for an anime subject");

        assert_eq!(client.submissions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn submit_download_gate_honors_search_facet_over_owner_facet() {
        // Series-movie grabs: the owning title is a series, but the release
        // was searched and validated as a movie. The gate must compare the
        // search facet, or every correctly categorized linked film is vetoed.
        let client = Arc::new(MockDownloadClient::default());
        let router = nzb_bytes_router(client.clone());

        let mut request = resolved_nzb_request(MediaFacet::Series);
        request.search_facet = Some(MediaFacet::Anime);
        router
            .submit_download(&request)
            .await
            .expect("an anime-categorized nzb is right for an anime-faceted search");

        assert_eq!(client.submissions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn submit_download_does_not_failover_ambiguous_submit_errors() {
        let primary = Arc::new(MockDownloadClient::default());
        *primary.submit_error.lock().unwrap() = Some(MockSubmitError::Ambiguous);
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );
        let error = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: None,
                staged_nzb: None,
                resolved_download_artifact: Some(ResolvedDownloadArtifact::TorrentFile {
                    bytes: b"d4:infod4:name4:testee".to_vec().into(),
                    file_name: Some("file.torrent".to_string()),
                    content_type: Some("application/x-bittorrent".to_string()),
                    info_hash_hint: None,
                }),
                source_kind: Some(DownloadSourceKind::TorrentFile),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect_err("ambiguous submit errors should stop router failover");

        assert!(error.is_download_submit_ambiguous());
        assert_eq!(primary.submissions.lock().unwrap().len(), 1);
        assert_eq!(secondary.submissions.lock().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn submit_download_does_not_failover_rejected_submit_errors() {
        let primary = Arc::new(MockDownloadClient::default());
        *primary.submit_error.lock().unwrap() = Some(MockSubmitError::Rejected);
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let error = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: None,
                staged_nzb: None,
                resolved_download_artifact: Some(ResolvedDownloadArtifact::TorrentFile {
                    bytes: b"d4:infod4:name4:testee".to_vec().into(),
                    file_name: Some("file.torrent".to_string()),
                    content_type: Some("application/x-bittorrent".to_string()),
                    info_hash_hint: None,
                }),
                source_kind: Some(DownloadSourceKind::TorrentFile),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect_err("rejected submit errors should stop router failover");

        assert!(matches!(error, AppError::DownloadSubmitRejected(_)));
        assert_eq!(primary.submissions.lock().unwrap().len(), 1);
        assert_eq!(secondary.submissions.lock().unwrap().len(), 0);
    }

    /// Submit one torrent to two clients in order, each failing as told.
    /// Returns the outcome and how often each was asked.
    async fn submit_to_two(
        primary_error: Option<MockSubmitError>,
        secondary_error: Option<MockSubmitError>,
    ) -> (AppResult<DownloadGrabResult>, [usize; 2]) {
        let primary = Arc::new(MockDownloadClient::default());
        *primary.submit_error.lock().unwrap() = primary_error;
        let secondary = Arc::new(MockDownloadClient::default());
        *secondary.submit_error.lock().unwrap() = secondary_error;
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );
        let mut request = mapped_request("Test Release");
        request.indexer_id = None;
        request.indexer_name = None;
        let outcome = router.submit_download(&request).await;
        let asked = [&primary, &secondary].map(|client| client.submissions.lock().unwrap().len());
        (outcome, asked)
    }

    #[tokio::test]
    async fn a_payload_too_large_for_one_client_goes_to_the_next() {
        let (outcome, asked) = submit_to_two(Some(MockSubmitError::PayloadTooLarge), None).await;
        assert_eq!(outcome.expect("the second client takes it").job_id, "job-1");
        assert_eq!(asked, [1, 1]);
    }

    #[tokio::test]
    async fn a_payload_too_large_for_every_client_is_refused_and_not_retried() {
        let (outcome, asked) = submit_to_two(
            Some(MockSubmitError::PayloadTooLarge),
            Some(MockSubmitError::PayloadTooLarge),
        )
        .await;
        let error = outcome.expect_err("no client takes it");
        assert_eq!(
            DownloadSubmitRefusal::of(&error),
            Some(DownloadSubmitRefusal::PayloadTooLargeForClient)
        );
        assert!(!error.is_retryable_download_submit_failure());
        assert_eq!(asked, [1, 1]);
    }

    /// The client that failed for another reason may take it later.
    #[tokio::test]
    async fn a_payload_too_large_for_one_client_leaves_the_others_retryable() {
        for errors in [
            [
                MockSubmitError::PayloadTooLarge,
                MockSubmitError::SubmitUnavailable,
            ],
            [
                MockSubmitError::SubmitUnavailable,
                MockSubmitError::PayloadTooLarge,
            ],
        ] {
            let (outcome, asked) = submit_to_two(Some(errors[0]), Some(errors[1])).await;
            let error = outcome.expect_err("no client takes it now");
            assert!(
                matches!(error, AppError::DownloadSubmitFailoverExhausted(_)),
                "{error:?}"
            );
            assert!(error.is_retryable_download_submit_failure());
            assert_eq!(asked, [1, 1]);
        }
    }

    #[tokio::test]
    async fn submit_download_all_failover_clients_failed_returns_failover_exhausted() {
        let primary = Arc::new(MockDownloadClient::default());
        *primary.submit_error.lock().unwrap() = Some(MockSubmitError::Repository);
        let secondary = Arc::new(MockDownloadClient::default());
        *secondary.submit_error.lock().unwrap() = Some(MockSubmitError::SubmitUnavailable);
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );
        let download_id = scryer_domain::download_identity::DownloadId::new();

        let error = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: Some(download_id),
                source_hint: None,
                staged_nzb: None,
                resolved_download_artifact: Some(ResolvedDownloadArtifact::TorrentFile {
                    bytes: b"d4:infod4:name4:testee".to_vec().into(),
                    file_name: Some("file.torrent".to_string()),
                    content_type: Some("application/x-bittorrent".to_string()),
                    info_hash_hint: None,
                }),
                source_kind: Some(DownloadSourceKind::TorrentFile),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect_err("exhausted failover clients should fail");

        // The typed variant is the decision; the final client's error is only
        // human-readable context inside it.
        let AppError::DownloadSubmitFailoverExhausted(message) = &error else {
            panic!("expected DownloadSubmitFailoverExhausted, got {error:?}");
        };
        assert!(
            message.contains("all prioritized download clients failed")
                && message.contains("client submit unavailable"),
            "{message}"
        );
        assert!(error.is_retryable_download_submit_failure());
        assert_eq!(primary.submissions.lock().unwrap().len(), 1);
        assert_eq!(secondary.submissions.lock().unwrap().len(), 1);
        assert_eq!(
            primary.submissions.lock().unwrap()[0].download_id,
            Some(download_id)
        );
        assert_eq!(
            secondary.submissions.lock().unwrap()[0].download_id,
            Some(download_id)
        );
    }

    #[tokio::test]
    async fn submit_download_errors_when_no_enabled_client_can_handle_source_kind() {
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("nzb", "NZBGet", "nzbget", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        );

        let error = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("magnet:?xt=urn:btih:abcdef".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(ResolvedDownloadArtifact::Magnet {
                    uri: "magnet:?xt=urn:btih:abcdef".to_string(),
                    info_hash_hint: None,
                }),
                source_kind: Some(DownloadSourceKind::MagnetUri),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect_err("magnet request should fail when only nzb clients are enabled");

        match error {
            AppError::DownloadSubmitUnavailable(message) => {
                assert!(message.contains("magnet"));
            }
            other => panic!("expected unavailable error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn submit_download_skips_clients_disabled_for_facet() {
        let primary = Arc::new(MockDownloadClient::default());
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{
                        "primary": { "enabled": false },
                        "secondary": { "enabled": true }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let result = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("secondary client should be used when primary is disabled for facet");

        assert_eq!(result.client_type, "qbittorrent");
        assert!(primary.submissions.lock().unwrap().is_empty());
        assert_eq!(secondary.submissions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn submit_download_respects_facet_specific_enablement_per_scope() {
        let primary = Arc::new(MockDownloadClient::default());
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([
                    (
                        "movie".to_string(),
                        r#"{
                            "primary": { "enabled": false },
                            "secondary": { "enabled": true }
                        }"#
                        .to_string(),
                    ),
                    (
                        "anime".to_string(),
                        r#"{
                            "primary": { "enabled": true },
                            "secondary": { "enabled": true }
                        }"#
                        .to_string(),
                    ),
                ]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title_for_facet(MediaFacet::Movie),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/movie.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Movie Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("movie request should use secondary");

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title_for_facet(MediaFacet::Anime),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/anime.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Anime Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("anime request should use primary");

        assert_eq!(primary.submissions.lock().unwrap().len(), 1);
        assert_eq!(secondary.submissions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn submit_download_ignores_facet_enabled_flag_for_globally_disabled_clients() {
        let secondary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("secondary".to_string(), secondary.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    disabled_test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{
                        "primary": { "enabled": true },
                        "secondary": { "enabled": true }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("secondary client should be used because primary is globally disabled");

        assert_eq!(secondary.submissions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn submit_download_applies_selected_client_category_and_recent_queue_priority() {
        let primary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("primary".to_string(), primary.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{
                        "primary": {
                            "enabled": true,
                            "category": "Movies",
                            "recentQueuePriority": "high",
                            "olderQueuePriority": "low"
                        }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: Some("Fallback".to_string()),
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: Some(true),
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("request should be routed");

        let submissions = primary.submissions.lock().unwrap();
        let request = submissions.first().expect("submission should be recorded");
        assert_eq!(request.category.as_deref(), Some("Movies"));
        assert_eq!(request.queue_priority.as_deref(), Some("high"));
    }

    struct MockSeedingProfileRepository {
        profiles: Vec<scryer_domain::SeedingProfile>,
    }

    #[async_trait]
    impl SeedingProfileRepository for MockSeedingProfileRepository {
        async fn list(&self) -> AppResult<Vec<scryer_domain::SeedingProfile>> {
            Ok(self.profiles.clone())
        }

        async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::SeedingProfile>> {
            Ok(self
                .profiles
                .iter()
                .find(|profile| profile.id == id)
                .cloned())
        }

        async fn create(
            &self,
            profile: scryer_domain::SeedingProfile,
        ) -> AppResult<scryer_domain::SeedingProfile> {
            Ok(profile)
        }

        async fn update(
            &self,
            profile: scryer_domain::SeedingProfile,
        ) -> AppResult<scryer_domain::SeedingProfile> {
            Ok(profile)
        }

        async fn delete(&self, _id: &str) -> AppResult<()> {
            Ok(())
        }
    }

    fn test_seeding_profile(id: &str) -> scryer_domain::SeedingProfile {
        let now = Utc::now();
        scryer_domain::SeedingProfile {
            id: id.to_string(),
            name: id.to_string(),
            ratio: Some(1.5),
            seed_time_minutes: Some(60),
            season_pack_mode: scryer_domain::SeasonPackSeedMode::Inherit,
            season_pack_ratio: None,
            season_pack_seed_time_minutes: None,
            honor_tracker_minimums: true,
            goal_met_action: scryer_domain::SeedGoalMetAction::RemoveEntry,
            never_remove: false,
            minimum_seeders: None,
            post_import_tracking: scryer_domain::PostImportTracking::Park,
            created_at: now,
            updated_at: now,
        }
    }

    fn seeding_router(
        client: Arc<MockDownloadClient>,
        client_type: &str,
        accepted_inputs: Vec<String>,
        routing_json: &str,
    ) -> PrioritizedDownloadClientRouter {
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs,
                clients: vec![("primary".to_string(), client)],
            });
        PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", client_type, 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([("movie".to_string(), routing_json.to_string())]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_indexer_config_repositories(
            Arc::new(RoutingIndexerConfigRepository {
                configs: vec![scryer_domain::IndexerConfig {
                    last_error_code: None,
                    seeding_profile_id: Some("indexer-profile".to_string()),
                    ..test_indexer_config("https://indexer.invalid")
                }],
            }),
            Arc::new(EmptyProxyConfigRepository),
        )
        .with_seed_goal_resolution(Arc::new(MockSeedingProfileRepository {
            profiles: vec![
                test_seeding_profile("indexer-profile"),
                scryer_domain::SeedingProfile {
                    ratio: Some(0.25),
                    seed_time_minutes: None,
                    ..test_seeding_profile("routing-profile")
                },
            ],
        }))
    }

    fn torrent_add_request(indexer_id: Option<&str>) -> DownloadClientAddRequest {
        DownloadClientAddRequest {
            http: None,
            title: test_title(),
            search_facet: None,
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            download_id: Some(scryer_domain::download_identity::DownloadId::new()),
            source_hint: None,
            staged_nzb: None,
            resolved_download_artifact: Some(ResolvedDownloadArtifact::TorrentFile {
                bytes: b"d4:infod4:name4:testee".to_vec().into(),
                file_name: Some("file.torrent".to_string()),
                content_type: Some("application/x-bittorrent".to_string()),
                info_hash_hint: None,
            }),
            source_kind: Some(DownloadSourceKind::TorrentFile),
            source_title: Some("Test Release".to_string()),
            source_password: None,
            category: None,
            queue_priority: None,
            download_directory: None,
            release_title: None,
            indexer_name: None,
            indexer_id: indexer_id.map(str::to_string),
            info_hash_hint: Some("ABCDEF0123456789ABCDEF0123456789ABCDEF01".to_string()),
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: None,
        }
    }

    #[tokio::test]
    async fn submit_download_preserves_explicit_zero_ratio_for_the_client_and_frozen_goals() {
        for season_pack in [false, true] {
            let primary = Arc::new(MockDownloadClient::default());
            let router = seeding_router(
                primary.clone(),
                "qbittorrent",
                vec!["torrent_file".to_string()],
                r#"{"primary": {"enabled": true}}"#,
            )
            .with_seed_goal_resolution(Arc::new(MockSeedingProfileRepository {
                profiles: vec![scryer_domain::SeedingProfile {
                    ratio: Some(0.0),
                    seed_time_minutes: None,
                    season_pack_mode: scryer_domain::SeasonPackSeedMode::Override,
                    season_pack_ratio: Some(0.0),
                    season_pack_seed_time_minutes: None,
                    ..test_seeding_profile("indexer-profile")
                }],
            }));
            let mut request = torrent_add_request(Some("indexer-1"));
            request.season_pack = Some(season_pack);
            let grab = router
                .submit_download(&request)
                .await
                .expect("zero goal routes");
            let sent = primary.submissions.lock().unwrap();
            assert_eq!(sent[0].seed_goal_ratio, Some(0.0));
            assert_eq!(sent[0].seed_goal_seconds, None);
            let frozen = grab.seed_goals.expect("zero goal is resolved");
            assert_eq!(frozen.seed_goal_ratio, Some(0.0));
            assert!(frozen.has_goals());
        }
    }

    #[tokio::test]
    async fn submit_download_carries_never_remove_without_a_numeric_goal() {
        let primary = Arc::new(MockDownloadClient::default());
        let router = seeding_router(
            primary.clone(),
            "qbittorrent",
            vec!["torrent_file".to_string()],
            r#"{"primary": {"enabled": true}}"#,
        )
        .with_seed_goal_resolution(Arc::new(MockSeedingProfileRepository {
            profiles: vec![scryer_domain::SeedingProfile {
                ratio: None,
                seed_time_minutes: None,
                never_remove: true,
                ..test_seeding_profile("indexer-profile")
            }],
        }));
        let grab = router
            .submit_download(&torrent_add_request(Some("indexer-1")))
            .await
            .expect("routes");
        let sent = primary.submissions.lock().unwrap();
        assert!(sent[0].seed_never_remove);
        assert_eq!(sent[0].seed_goal_ratio, None);
        assert_eq!(sent[0].seed_goal_seconds, None);
        assert!(grab.seed_goals.expect("resolved").never_remove);
    }

    #[tokio::test]
    async fn submit_download_resolves_and_persists_seeding_goals_for_torrents() {
        let primary = Arc::new(MockDownloadClient::default());
        let router = seeding_router(
            primary.clone(),
            "qbittorrent",
            vec!["torrent_file".to_string(), "magnet_uri".to_string()],
            r#"{"primary": {"enabled": true, "seedingProfileId": "routing-profile"}}"#,
        );

        let mut request = torrent_add_request(Some("indexer-1"));
        // Tracker demands more than the indexer profile's 1.5.
        request.tracker_min_seed_ratio = Some(3.0);
        let expected_download_id = request.download_id.expect("test request has an ID");
        let grab = router
            .submit_download(&request)
            .await
            .expect("torrent request should route");
        assert_eq!(grab.download_id, Some(expected_download_id));

        let sent = primary.submissions.lock().unwrap();
        let sent = sent.first().expect("submission should be recorded");
        // Indexer assignment beats the routing entry, then the tracker minimum
        // clamps the ratio up.
        assert_eq!(sent.seed_goal_ratio, Some(3.0));
        assert_eq!(sent.seed_goal_seconds, Some(3600));
        assert!(!sent.seed_never_remove);

        let recorded = grab.seed_goals.as_ref().expect("goals should be returned");
        assert_eq!(
            recorded.seeding_profile_id.as_deref(),
            Some("indexer-profile")
        );
        assert_eq!(recorded.seed_goal_ratio, Some(3.0));
        assert_eq!(recorded.seed_goal_seconds, Some(3600));
        assert_eq!(
            recorded.resolution_source,
            scryer_application::SeedGoalResolutionSource::Indexer
        );
        assert_eq!(
            recorded.info_hash.as_deref(),
            Some("ABCDEF0123456789ABCDEF0123456789ABCDEF01")
        );
    }

    #[tokio::test]
    async fn submit_download_falls_back_to_the_routing_entry_seeding_profile() {
        let primary = Arc::new(MockDownloadClient::default());
        let router = seeding_router(
            primary.clone(),
            "qbittorrent",
            vec!["torrent_file".to_string(), "magnet_uri".to_string()],
            r#"{"primary": {"enabled": true, "seedingProfileId": "routing-profile"}}"#,
        );

        let canonical_hash = "0123456789abcdef0123456789abcdef01234567";
        let mut request = torrent_add_request(None);
        request.info_hash_hint = Some(canonical_hash.to_string());
        if let Some(ResolvedDownloadArtifact::TorrentFile { info_hash_hint, .. }) =
            request.resolved_download_artifact.as_mut()
        {
            *info_hash_hint = Some(canonical_hash.to_string());
        }

        let grab = router
            .submit_download(&request)
            .await
            .expect("torrent request should route");
        assert_eq!(grab.info_hash.as_deref(), Some(canonical_hash));

        let recorded = grab.seed_goals.as_ref().expect("goals should be returned");
        assert_eq!(
            recorded.seeding_profile_id.as_deref(),
            Some("routing-profile")
        );
        assert_eq!(
            recorded.resolution_source,
            scryer_application::SeedGoalResolutionSource::RoutingEntry
        );
        assert_eq!(recorded.seed_goal_ratio, Some(0.25));
        assert_eq!(recorded.seed_goal_seconds, None);
    }

    #[tokio::test]
    async fn submit_download_leaves_usenet_requests_without_seeding_goals() {
        let primary = Arc::new(MockDownloadClient::default());
        // A torrent-capable client type deliberately fed an NZB payload: the
        // resolver keys off the request's source kind, not the client.
        let router = seeding_router(
            primary.clone(),
            "qbittorrent",
            vec!["nzb_file".to_string()],
            r#"{"primary": {"enabled": true, "seedingProfileId": "routing-profile"}}"#,
        );

        let mut request = torrent_add_request(Some("indexer-1"));
        request.resolved_download_artifact = Some(resolved_nzb_fixture());
        request.source_kind = Some(DownloadSourceKind::NzbFile);
        request.source_hint = None;
        request.info_hash_hint = None;

        let grab = router
            .submit_download(&request)
            .await
            .expect("usenet request should route");

        let sent = primary.submissions.lock().unwrap();
        let sent = sent.first().expect("submission should be recorded");
        assert_eq!(sent.seed_goal_ratio, None);
        assert_eq!(sent.seed_goal_seconds, None);
        assert!(grab.seed_goals.is_none());
    }

    #[tokio::test]
    async fn submit_download_without_any_seeding_profile_wiring_keeps_todays_behavior() {
        let primary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string(), "magnet_uri".to_string()],
                clients: vec![("primary".to_string(), primary.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&torrent_add_request(None))
            .await
            .expect("torrent request should route");

        let sent = primary.submissions.lock().unwrap();
        let sent = sent.first().expect("submission should be recorded");
        assert_eq!(sent.seed_goal_ratio, None);
        assert_eq!(sent.seed_goal_seconds, None);
    }

    #[tokio::test]
    async fn submit_download_uses_older_queue_priority_when_request_is_not_recent() {
        let primary = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("primary".to_string(), primary.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{
                        "primary": {
                            "enabled": true,
                            "olderPriority": "very low"
                        }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: Some(false),
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("request should be routed");

        let submissions = primary.submissions.lock().unwrap();
        let request = submissions.first().expect("submission should be recorded");
        assert_eq!(request.queue_priority.as_deref(), Some("very low"));
    }

    #[tokio::test]
    async fn submit_download_fails_when_all_clients_disabled_for_facet() {
        let primary = Arc::new(MockDownloadClient::default());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    "movie".to_string(),
                    r#"{
                        "primary": { "enabled": false }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("primary".to_string(), primary.clone())],
            })),
        );

        let error = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title: test_title(),
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect_err("facet-disabled clients should fail fast");

        match error {
            AppError::DownloadSubmitUnavailable(message) => {
                assert!(message.contains("no download client enabled"));
            }
            other => panic!("expected unavailable error, got {other:?}"),
        }

        assert!(primary.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn submit_download_library_override_beats_facet_routing_for_eligibility() {
        let primary = Arc::new(MockDownloadClient::default());
        let secondary = Arc::new(MockDownloadClient::default());
        let title = test_title();
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([
                    (
                        "movie".to_string(),
                        r#"{
                            "primary": { "enabled": true },
                            "secondary": { "enabled": false }
                        }"#
                        .to_string(),
                    ),
                    (
                        title.library_id.clone(),
                        r#"{
                            "secondary": { "enabled": true }
                        }"#
                        .to_string(),
                    ),
                ]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title,
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("library override should use the secondary client");

        assert!(primary.submissions.lock().unwrap().is_empty());
        assert_eq!(secondary.submissions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn submit_download_treats_missing_library_override_clients_as_disabled() {
        let primary = Arc::new(MockDownloadClient::default());
        let secondary = Arc::new(MockDownloadClient::default());
        let title = test_title();
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("primary".to_string(), primary.clone()),
                    ("secondary".to_string(), secondary.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("primary", "Primary", "qbittorrent", 0),
                    test_config("secondary", "Secondary", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([
                    (
                        "movie".to_string(),
                        r#"{
                            "primary": { "enabled": true },
                            "secondary": { "enabled": true }
                        }"#
                        .to_string(),
                    ),
                    (
                        title.library_id.clone(),
                        r#"{
                            "secondary": { "enabled": true }
                        }"#
                        .to_string(),
                    ),
                ]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title,
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("omitted clients should be treated as disabled for this library");

        assert!(primary.submissions.lock().unwrap().is_empty());
        assert_eq!(secondary.submissions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn submit_download_library_override_applies_category_and_queue_priority() {
        let primary = Arc::new(MockDownloadClient::default());
        let title = test_title();
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string(), "nzb_file".to_string()],
                clients: vec![("primary".to_string(), primary.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    title.library_id.clone(),
                    r#"{
                        "primary": {
                            "enabled": true,
                            "category": "Library Movies",
                            "recentQueuePriority": "high",
                            "olderQueuePriority": "low"
                        }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title,
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: Some("Fallback".to_string()),
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: Some(true),
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect("library override should route the request");

        let submissions = primary.submissions.lock().unwrap();
        let request = submissions.first().expect("submission should be recorded");
        assert_eq!(request.category.as_deref(), Some("Library Movies"));
        assert_eq!(request.queue_priority.as_deref(), Some("high"));
    }

    #[tokio::test]
    async fn submit_download_fails_when_all_clients_disabled_for_library_override() {
        let title = test_title();
        let primary = Arc::new(MockDownloadClient::default());
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("primary", "Primary", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository {
                routing_by_scope: HashMap::from([(
                    title.library_id.clone(),
                    r#"{
                        "primary": { "enabled": false }
                    }"#
                    .to_string(),
                )]),
            }),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("primary".to_string(), primary.clone())],
            })),
        );

        let error = router
            .submit_download(&DownloadClientAddRequest {
                http: None,
                title,
                search_facet: None,
                purpose: scryer_application::DownloadSubmissionPurpose::Standard,
                download_id: None,
                source_hint: Some("https://example.invalid/release.nzb".to_string()),
                staged_nzb: None,
                resolved_download_artifact: Some(resolved_nzb_fixture()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some("Test Release".to_string()),
                source_password: None,
                category: None,
                queue_priority: None,
                download_directory: None,
                release_title: None,
                indexer_name: None,
                indexer_id: None,
                info_hash_hint: None,
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                tracker_min_seed_ratio: None,
                tracker_min_seed_time_minutes: None,
                season_pack_seed_ratio: None,
                season_pack_seed_time_minutes: None,
                is_recent: None,
                season_pack: None,
                pinned_download_client_id: None,
            })
            .await
            .expect_err("library override should fail fast when every client is disabled");

        match error {
            AppError::DownloadSubmitUnavailable(message) => {
                assert!(message.contains("no download client enabled for library"));
            }
            other => panic!("expected unavailable error, got {other:?}"),
        }
        assert!(primary.submissions.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn pause_queue_item_routes_to_matching_client_item_id() {
        let nzb_client = Arc::new(MockDownloadClient::default());
        nzb_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("123"));

        let sab_client = Arc::new(MockDownloadClient::default());
        sab_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("SABnzbd_nzo_95u9pco9"));

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("nzb".to_string(), nzb_client.clone()),
                    ("sab".to_string(), sab_client.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("nzb", "NZBGet", "plugin-client-a", 0),
                    test_config("sab", "SABnzbd", "plugin-client-b", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .pause_queue_item("SABnzbd_nzo_95u9pco9")
            .await
            .expect("pause should route to sabnzbd client");

        assert!(nzb_client.paused.lock().unwrap().is_empty());
        assert_eq!(
            sab_client.paused.lock().unwrap().as_slice(),
            ["SABnzbd_nzo_95u9pco9"]
        );
    }

    #[tokio::test]
    async fn delete_history_item_routes_to_matching_client_item_id() {
        let nzb_client = Arc::new(MockDownloadClient::default());
        nzb_client
            .history_items
            .lock()
            .unwrap()
            .push(test_queue_item("42"));

        let sab_client = Arc::new(MockDownloadClient::default());
        sab_client
            .history_items
            .lock()
            .unwrap()
            .push(test_queue_item("SABnzbd_nzo_hist01"));

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("nzb".to_string(), nzb_client.clone()),
                    ("sab".to_string(), sab_client.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("nzb", "NZBGet", "plugin-client-a", 0),
                    test_config("sab", "SABnzbd", "plugin-client-b", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .delete_queue_item("SABnzbd_nzo_hist01", true, false)
            .await
            .expect("history delete should route to sabnzbd client");

        assert!(nzb_client.deleted.lock().unwrap().is_empty());
        assert_eq!(
            sab_client.deleted.lock().unwrap().as_slice(),
            [("SABnzbd_nzo_hist01".to_string(), true, false)]
        );
    }

    /// The data-removal flag is the caller's decision (the terminal-cleanup
    /// executor's), so the router has to carry it to the client it resolved
    /// rather than deciding anything itself.
    #[tokio::test]
    async fn delete_forwards_the_data_removal_flag_to_the_resolved_client() {
        let torrent_client = Arc::new(MockDownloadClient::default());
        torrent_client
            .history_items
            .lock()
            .unwrap()
            .push(test_queue_item("torrent-1"));

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["magnet_uri".to_string()],
                clients: vec![("qbit".to_string(), torrent_client.clone())],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("qbit", "qBittorrent", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        router
            .delete_queue_item("torrent-1", true, true)
            .await
            .expect("history delete should route to the torrent client");
        router
            .delete_queue_item_for_client_id("qbit", "torrent-1", true, true)
            .await
            .expect("client-id delete should route to the torrent client");
        router
            .delete_queue_item_for_client("qbittorrent", "torrent-1", true, true)
            .await
            .expect("client-type delete should route to the torrent client");

        assert_eq!(
            torrent_client.deleted.lock().unwrap().as_slice(),
            [
                ("torrent-1".to_string(), true, true),
                ("torrent-1".to_string(), true, true),
                ("torrent-1".to_string(), true, true)
            ]
        );
    }

    #[tokio::test]
    async fn list_history_page_merges_clients_before_slicing() {
        let client_a = Arc::new(MockDownloadClient::default());
        let client_b = Arc::new(MockDownloadClient::default());

        let mut a1 = test_queue_item("a-1");
        a1.last_updated_at = Some("300".to_string());
        let mut a2 = test_queue_item("a-2");
        a2.last_updated_at = Some("100".to_string());
        client_a.history_items.lock().unwrap().extend([a1, a2]);

        let mut b1 = test_queue_item("b-1");
        b1.last_updated_at = Some("200".to_string());
        let mut b2 = test_queue_item("b-2");
        b2.last_updated_at = Some("50".to_string());
        client_b.history_items.lock().unwrap().extend([b1, b2]);

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("client-a".to_string(), client_a.clone()),
                    ("client-b".to_string(), client_b.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("client-a", "Client A", "qbittorrent", 0),
                    test_config("client-b", "Client B", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let page = router
            .list_history_page(1, 2)
            .await
            .expect("paged history should succeed");

        let ids = page
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["b-1".to_string(), "a-2".to_string()]);
    }

    #[tokio::test]
    async fn list_recent_activity_applies_limit_per_client() {
        let client_a = Arc::new(MockDownloadClient::default());
        let client_b = Arc::new(MockDownloadClient::default());

        let mut a1 = test_queue_item("a-1");
        a1.last_updated_at = Some("300".to_string());
        let mut a2 = test_queue_item("a-2");
        a2.last_updated_at = Some("100".to_string());
        client_a.history_items.lock().unwrap().extend([a1, a2]);

        let mut b1 = test_queue_item("b-1");
        b1.last_updated_at = Some("200".to_string());
        let mut b2 = test_queue_item("b-2");
        b2.last_updated_at = Some("50".to_string());
        client_b.history_items.lock().unwrap().extend([b1, b2]);

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("client-a".to_string(), client_a.clone()),
                    ("client-b".to_string(), client_b.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("client-a", "Client A", "qbittorrent", 0),
                    test_config("client-b", "Client B", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let items = router
            .list_recent_activity(2)
            .await
            .expect("recent activity should succeed");

        let ids = items
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                "a-1".to_string(),
                "b-1".to_string(),
                "a-2".to_string(),
                "b-2".to_string(),
            ]
        );
    }

    #[tokio::test]
    async fn recent_feedback_limit_allows_300_rows_from_each_client() {
        let client_a = Arc::new(MockDownloadClient::default());
        let client_b = Arc::new(MockDownloadClient::default());
        let now = Utc::now();

        for index in 0..301 {
            let mut a = test_queue_item(&format!("activity-a-{index:03}"));
            a.last_updated_at = Some((1_800_000_000_i64 - index).to_string());
            client_a.history_items.lock().unwrap().push(a);
            let mut b = test_queue_item(&format!("activity-b-{index:03}"));
            b.last_updated_at = Some((1_700_000_000_i64 - index).to_string());
            client_b.history_items.lock().unwrap().push(b);

            for (client, prefix) in [(&client_a, "a"), (&client_b, "b")] {
                client
                    .completed_downloads
                    .lock()
                    .unwrap()
                    .push(scryer_domain::CompletedDownload {
                        output_share: None,
                        dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                        content: scryer_domain::DownloadContent::Own,
                        client_job_protocol: None,
                        subtitle_paths: Vec::new(),
                        client_type: "qbittorrent".to_string(),
                        client_id: String::new(),
                        download_client_item_id: format!("completed-{prefix}-{index:03}"),
                        download_id: None,
                        name: format!("Completed {prefix} {index}"),
                        release_name: None,
                        dest_dir: format!("/downloads/{prefix}/{index}"),
                        category: None,
                        size_bytes: None,
                        completed_at: Some(now - chrono::Duration::seconds(index)),
                        parameters: Vec::new(),
                        posted_file_names: Vec::new(),
                    });
            }
        }

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![
                    ("client-a".to_string(), client_a),
                    ("client-b".to_string(), client_b),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("client-a", "Client A", "qbittorrent", 0),
                    test_config("client-b", "Client B", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        assert_eq!(router.list_recent_activity(300).await.unwrap().len(), 600);
        assert_eq!(
            router
                .list_recent_completed_downloads(300)
                .await
                .unwrap()
                .len(),
            600
        );
    }

    #[tokio::test]
    async fn list_queue_excluding_weaver_keeps_non_weaver_clients() {
        let qbit_client = Arc::new(MockDownloadClient::default());
        qbit_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("qbit-1"));

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("qbit-client".to_string(), qbit_client.clone())],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("weaver-client", "Weaver", "weaver", 0),
                    test_config("qbit-client", "qBittorrent", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let items = router
            .list_queue_excluding_client_types(&["weaver"])
            .await
            .expect("queue listing should succeed");

        let ids = items
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["qbit-1".to_string()]);
    }

    #[tokio::test]
    async fn list_recent_completed_excluding_only_weaver_does_not_use_fallback_client() {
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("weaver-client", "Weaver", "weaver", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        );

        let items = router
            .list_recent_completed_downloads_excluding_client_types(10, &["weaver"])
            .await
            .expect("recent completed listing should succeed");

        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn list_recent_completed_downloads_applies_limit_per_client() {
        let client_a = Arc::new(MockDownloadClient::default());
        let client_b = Arc::new(MockDownloadClient::default());

        client_a.completed_downloads.lock().unwrap().extend([
            scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "a-1".to_string(),
                download_id: None,
                name: "A 1".to_string(),
                release_name: None,
                dest_dir: "/downloads/a-1".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now()),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            },
            scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "a-2".to_string(),
                download_id: None,
                name: "A 2".to_string(),
                release_name: None,
                dest_dir: "/downloads/a-2".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now() - chrono::Duration::minutes(2)),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            },
        ]);
        client_b.completed_downloads.lock().unwrap().extend([
            scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "b-1".to_string(),
                download_id: None,
                name: "B 1".to_string(),
                release_name: None,
                dest_dir: "/downloads/b-1".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now() - chrono::Duration::minutes(1)),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            },
            scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "b-2".to_string(),
                download_id: None,
                name: "B 2".to_string(),
                release_name: None,
                dest_dir: "/downloads/b-2".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now() - chrono::Duration::minutes(3)),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            },
        ]);

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("client-a".to_string(), client_a.clone()),
                    ("client-b".to_string(), client_b.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("client-a", "Client A", "qbittorrent", 0),
                    test_config("client-b", "Client B", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let items = router
            .list_recent_completed_downloads(2)
            .await
            .expect("recent completed downloads should succeed");

        let ids = items
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                "a-1".to_string(),
                "b-1".to_string(),
                "a-2".to_string(),
                "b-2".to_string(),
            ]
        );
    }

    #[tokio::test]
    async fn list_recent_completed_downloads_for_client_scope_skips_unrelated_clients() {
        let qbit_client = Arc::new(MockDownloadClient::default());
        qbit_client
            .completed_downloads
            .lock()
            .unwrap()
            .push(scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "qbit-1".to_string(),
                download_id: None,
                name: "Qbit Complete".to_string(),
                release_name: None,
                dest_dir: "/downloads/qbit".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now()),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            });
        let nzbget_client = Arc::new(FailingCompletedDownloadClient::default());

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("qbit-client".to_string(), qbit_client.clone()),
                    ("nzbget-client".to_string(), nzbget_client.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("qbit-client", "qBittorrent", "qbittorrent", 0),
                    test_config("nzbget-client", "NZBGet", "plugin-client-a", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let items = router
            .list_recent_completed_downloads_for_client_scope(
                10,
                &["qbit-client".to_string()],
                &[],
                &[],
            )
            .await
            .expect("scoped completed downloads should succeed");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].download_client_item_id, "qbit-1");
        assert_eq!(items[0].client_id, "qbit-client");
        assert_eq!(nzbget_client.recent_completed_call_count(), 0);
    }

    #[tokio::test]
    async fn list_recent_completed_downloads_for_client_scope_matches_exact_id_with_stale_type() {
        let qbit_client = Arc::new(MockDownloadClient::default());
        qbit_client
            .completed_downloads
            .lock()
            .unwrap()
            .push(scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "qbit-1".to_string(),
                download_id: None,
                name: "Qbit Complete".to_string(),
                release_name: None,
                dest_dir: "/downloads/qbit".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now()),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            });
        let nzbget_client = Arc::new(FailingCompletedDownloadClient::default());

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string(), "nzb_file".to_string()],
                clients: vec![
                    ("qbit-client".to_string(), qbit_client.clone()),
                    ("nzbget-client".to_string(), nzbget_client.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("qbit-client", "qBittorrent", "stale-type", 0),
                    test_config("nzbget-client", "NZBGet", "plugin-client-a", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let items = router
            .list_recent_completed_downloads_for_client_scope(
                10,
                &["qbit-client".to_string()],
                &[],
                &[],
            )
            .await
            .expect("exact-id scoped completed downloads should succeed");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].download_client_item_id, "qbit-1");
        assert_eq!(items[0].client_id, "qbit-client");
        assert_eq!(nzbget_client.recent_completed_call_count(), 0);
    }

    #[tokio::test]
    async fn list_recent_completed_downloads_backs_off_failing_clients() {
        let failing_client = Arc::new(FailingCompletedDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_file".to_string()],
                clients: vec![("nzbget-client".to_string(), failing_client.clone())],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("nzbget-client", "NZBGet", "plugin-client-a", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let first = router
            .list_recent_completed_downloads(10)
            .await
            .expect("failed client should produce partial empty results");
        let second = router
            .list_recent_completed_downloads(10)
            .await
            .expect("client in backoff should still produce partial empty results");

        assert!(first.is_empty());
        assert!(second.is_empty());
        assert_eq!(failing_client.recent_completed_call_count(), 1);
    }

    #[test]
    fn completed_download_parent_resolves_archive_suffixed_release_directory() {
        for release_name in ["Paperman.2012.7z", "Paperman.2012.zip", "Paperman.2012.rar"] {
            let root = tempfile::tempdir().unwrap();
            let release_dir = root.path().join(release_name);
            std::fs::create_dir(&release_dir).unwrap();
            let mut item = scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "any-torrent-client".to_string(),
                client_id: "client-a".to_string(),
                download_client_item_id: "archive-1".to_string(),
                download_id: None,
                name: release_name.to_string(),
                release_name: None,
                dest_dir: root.path().to_string_lossy().into_owned(),
                category: None,
                size_bytes: None,
                completed_at: None,
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            };

            normalize_completed_download_import_dir(&mut item);

            assert_eq!(item.dest_dir, release_dir.to_string_lossy());
        }
    }

    #[test]
    fn completed_download_parent_does_not_follow_unsafe_or_missing_child_names() {
        let root = tempfile::tempdir().unwrap();
        for name in [
            "../escape",
            "nested/release",
            "nested\\release",
            "missing.7z",
        ] {
            let mut item = scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "any-torrent-client".to_string(),
                client_id: "client-a".to_string(),
                download_client_item_id: "archive-1".to_string(),
                download_id: None,
                name: name.to_string(),
                release_name: None,
                dest_dir: root.path().to_string_lossy().into_owned(),
                category: None,
                size_bytes: None,
                completed_at: None,
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            };

            normalize_completed_download_import_dir(&mut item);

            assert_eq!(item.dest_dir, root.path().to_string_lossy());
        }
    }

    #[test]
    fn weaver_accepts_both_families_and_the_usenet_clients_nzbs_only() {
        let weaver = test_config("weaver", "Weaver", "weaver", 0);
        let sabnzbd = test_config("sab", "SABnzbd", "sabnzbd", 1);
        for kind in [
            DownloadArtifactKind::NzbBytes,
            DownloadArtifactKind::MagnetUri,
            DownloadArtifactKind::TorrentBytes,
        ] {
            assert!(
                PrioritizedDownloadClientRouter::config_accepts_artifact_kind(&weaver, kind, None),
                "{kind:?}"
            );
            assert_eq!(
                PrioritizedDownloadClientRouter::config_accepts_artifact_kind(&sabnzbd, kind, None),
                kind == DownloadArtifactKind::NzbBytes,
                "{kind:?}"
            );
        }
        for kind in [
            DownloadSourceKind::NzbUrl,
            DownloadSourceKind::NzbFile,
            DownloadSourceKind::MagnetUri,
            DownloadSourceKind::TorrentFile,
        ] {
            assert!(
                PrioritizedDownloadClientRouter::config_accepts_source_kind(&weaver, kind, None),
                "{kind:?}"
            );
        }
    }

    fn weaver_config_for(
        server: &wiremock::MockServer,
        id: &str,
        priority: i64,
    ) -> DownloadClientConfig {
        let address = server.address();
        let mut config = test_config(id, "Weaver", "weaver", priority);
        config.config_json = format!(
            r#"{{"host":"{}","port":"{}"}}"#,
            address.ip(),
            address.port()
        );
        config
    }

    fn magnet_add_request() -> DownloadClientAddRequest {
        DownloadClientAddRequest {
            http: None,
            title: test_title(),
            search_facet: None,
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            download_id: None,
            source_hint: None,
            staged_nzb: None,
            resolved_download_artifact: Some(ResolvedDownloadArtifact::Magnet {
                uri: "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567".to_string(),
                info_hash_hint: Some("0123456789abcdef0123456789abcdef01234567".to_string()),
            }),
            source_kind: Some(DownloadSourceKind::MagnetUri),
            source_title: Some("Test Release".to_string()),
            source_password: None,
            category: None,
            queue_priority: None,
            download_directory: None,
            release_title: None,
            indexer_name: None,
            indexer_id: None,
            info_hash_hint: None,
            seed_goal_ratio: None,
            seed_goal_seconds: None,
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: None,
            season_pack: None,
            pinned_download_client_id: None,
        }
    }

    // A torrent goes to a Weaver that takes torrents. An older Weaver, or one
    // whose version cannot be read, is passed over before anything is sent:
    // the next torrent client takes it, and the grab picker does not offer
    // that Weaver for torrents. It is still offered for NZBs.
    #[tokio::test]
    async fn a_torrent_routes_to_weaver_and_past_a_weaver_without_torrents() {
        for version in [Some("0.17.6"), Some("0.17.5"), None] {
            let weaver_has_torrents = version == Some("0.17.6");
            let server = wiremock::MockServer::start().await;
            let answer = match version {
                Some(version) => serde_json::json!({"data": {"version": version}}),
                None => serde_json::json!({"errors": [{
                    "message": "Cannot query field \"version\" on type \"QueryRoot\"."
                }]}),
            };
            wiremock::Mock::given(wiremock::matchers::method("POST"))
                .and(wiremock::matchers::body_string_contains(
                    "query VersionCompat",
                ))
                .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(answer))
                .mount(&server)
                .await;
            wiremock::Mock::given(wiremock::matchers::method("POST"))
                .and(wiremock::matchers::body_string_contains(
                    "mutation SubmitTorrent",
                ))
                .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(
                    serde_json::json!({"data": {"submitTorrent": {
                        "accepted": true, "status": "ACCEPTED", "clientRequestId": null,
                        "torrent": { "id": 91, "infohashV1": null }
                    }}}),
                ))
                .expect(u64::from(weaver_has_torrents))
                .mount(&server)
                .await;
            let fallback = Arc::new(MockDownloadClient::default());
            let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
                Arc::new(MockDownloadClientPluginProvider {
                    accepted_inputs: vec!["magnet_uri".to_string(), "nzb_file".to_string()],
                    clients: vec![("fallback".to_string(), fallback.clone())],
                });
            let router = PrioritizedDownloadClientRouter::new(
                Arc::new(MockDownloadClientConfigRepository {
                    configs: vec![
                        weaver_config_for(&server, "weaver", 0),
                        test_config("fallback", "Fallback", "qbittorrent", 1),
                    ],
                }),
                Arc::new(MockSettingsRepository::default()),
                null_staged_nzb_store(),
                test_pipeline_limit(),
                Some(plugin_provider),
            );

            let torrent_choices: Vec<String> = router
                .indexer_grab_clients(&test_title(), None, DownloadSourceKind::MagnetUri)
                .await
                .expect("a torrent client is offered")
                .into_iter()
                .map(|client| client.id)
                .collect();
            let nzb_choices: Vec<String> = router
                .indexer_grab_clients(&test_title(), None, DownloadSourceKind::NzbUrl)
                .await
                .expect("an NZB client is offered")
                .into_iter()
                .map(|client| client.id)
                .collect();
            assert!(nzb_choices.contains(&"weaver".to_string()), "{version:?}");

            let result = router
                .submit_download(&magnet_add_request())
                .await
                .expect("a client takes the torrent");

            let fallback_submissions = fallback.submissions.lock().unwrap().len();
            if weaver_has_torrents {
                assert_eq!(torrent_choices, vec!["weaver", "fallback"]);
                assert_eq!(result.client_type, "weaver");
                assert_eq!(result.job_id, "91");
                assert_eq!(fallback_submissions, 0);
            } else {
                assert_eq!(torrent_choices, vec!["fallback"], "{version:?}");
                assert_eq!(fallback_submissions, 1, "{version:?}");
            }
        }
    }

    #[test]
    fn only_torbox_and_weaver_rows_skip_the_release_folder_probe() {
        assert!(!completed_import_dir_may_be_parent(
            super::super::torbox::client::CLIENT_TYPE
        ));
        // Weaver reports each job's own folder, NZB and torrent alike, and its
        // NZB rows were never probed before it took torrents.
        assert!(!completed_import_dir_may_be_parent("weaver"));
        for client_type in ["qbittorrent", "transmission", "any-torrent-client"] {
            assert!(
                completed_import_dir_may_be_parent(client_type),
                "{client_type}"
            );
        }
    }

    #[tokio::test]
    async fn torrent_client_completed_parent_is_resolved_before_import() {
        let root = tempfile::tempdir().unwrap();
        let release_name = "Paperman.2012.7z";
        let release_dir = root.path().join(release_name);
        std::fs::create_dir(&release_dir).unwrap();

        let client = Arc::new(MockDownloadClient::default());
        client
            .completed_downloads
            .lock()
            .unwrap()
            .push(scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "torrent-client".to_string(),
                client_id: String::new(),
                download_client_item_id: "archive-1".to_string(),
                download_id: None,
                name: release_name.to_string(),
                release_name: None,
                dest_dir: root.path().to_string_lossy().into_owned(),
                category: None,
                size_bytes: None,
                completed_at: None,
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            });
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![("client-a".to_string(), client)],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("client-a", "Client A", "torrent-client", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let items = router.list_completed_downloads().await.unwrap();

        assert_eq!(items[0].dest_dir, release_dir.to_string_lossy());
    }

    #[tokio::test]
    async fn nzbget_cleanup_lookup_maps_final_and_native_paths_for_exact_client() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!({"result":[{
                "NZBID":42, "Status":"FAILURE/UNPACK", "Name":"Job", "DestDir":"/remote/intermediate/job",
                "FinalDir":"/remote/final/job", "DeleteStatus":"NONE", "ParStatus":"SUCCESS", "UnpackStatus":"FAILURE",
                "MoveStatus":"NONE", "ScriptStatus":"NONE", "MarkStatus":"NONE", "UrlStatus":"NONE"
            }]}))).expect(1).mount(&server).await;
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository { configs: vec![DownloadClientConfig {
                config_json: serde_json::json!({"host":server.address().ip().to_string(), "port":server.address().port().to_string(), "remote_path_mappings":"/remote => /mapped"}).to_string(),
                ..test_config("nzb", "NZBGet", "nzbget", 0)
            }] }),
            Arc::new(MockSettingsRepository::default()), null_staged_nzb_store(), test_pipeline_limit(), None,
        );
        assert!(
            router
                .get_cleanup_payload_for_source("other", "nzbget", "42")
                .await
                .unwrap()
                .is_none()
        );
        let payload = router
            .get_cleanup_payload_for_source("nzb", "nzbget", "42")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(payload.download.client_id, "nzb");
        assert_eq!(payload.download.dest_dir, "/mapped/final/job");
        assert_eq!(
            payload.native_delete_paths,
            vec!["/mapped/intermediate/job"]
        );
    }

    #[tokio::test]
    async fn list_completed_downloads_applies_remote_path_mappings_from_client_config() {
        let client = Arc::new(MockDownloadClient::default());
        client
            .completed_downloads
            .lock()
            .unwrap()
            .push(scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "remote-1".to_string(),
                download_id: None,
                name: "Remote Download".to_string(),
                release_name: None,
                dest_dir: "D:\\Data\\Completed\\Remote Download".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now()),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            });

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![("client-a".to_string(), client.clone())],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![DownloadClientConfig {
                    config_json:
                        r#"{"remote_path_mappings":"D:\\Data\\Completed => /Volumes/downloads"}"#
                            .to_string(),
                    ..test_config("client-a", "Client A", "qbittorrent", 0)
                }],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let items = router
            .list_completed_downloads()
            .await
            .expect("completed downloads should succeed");

        assert_eq!(items[0].client_id, "client-a");
        assert_eq!(items[0].dest_dir, "/Volumes/downloads/Remote Download");
    }

    #[tokio::test]
    async fn snapshot_completed_rows_are_conditioned_like_the_dedicated_completed_read() {
        let client = Arc::new(MockDownloadClient::default());
        // The client derives its completed rows from the same response as its
        // recent activity, so they arrive on the snapshot, unconditioned.
        *client.prefetched_completed.lock().unwrap() =
            Some(vec![scryer_domain::CompletedDownload {
                output_share: None,
                dest_dir_origin: scryer_domain::DestDirOrigin::Client,
                content: scryer_domain::DownloadContent::Own,
                client_job_protocol: None,
                subtitle_paths: Vec::new(),
                client_type: "qbittorrent".to_string(),
                client_id: String::new(),
                download_client_item_id: "remote-1".to_string(),
                download_id: None,
                name: "Remote Download".to_string(),
                release_name: None,
                dest_dir: "D:\\Data\\Completed\\Remote Download".to_string(),
                category: None,
                size_bytes: None,
                completed_at: Some(Utc::now()),
                parameters: Vec::new(),
                posted_file_names: Vec::new(),
            }]);

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![("client-a".to_string(), client.clone())],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![DownloadClientConfig {
                    config_json:
                        r#"{"remote_path_mappings":"D:\\Data\\Completed => /Volumes/downloads"}"#
                            .to_string(),
                    ..test_config("client-a", "Client A", "qbittorrent", 0)
                }],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let outcome = router
            .list_snapshot_outcome_excluding_client_types(100, &[])
            .await
            .expect("snapshot should succeed");

        let prefetched = outcome
            .completed_downloads
            .expect("the client supplied completed rows with its activity read");
        assert_eq!(
            prefetched.client_ids,
            HashSet::from(["client-a".to_string()])
        );
        assert_eq!(prefetched.rows.len(), 1);
        // Same stamping and remote-path mapping the dedicated read applies, so
        // the import lookup cannot tell the two sources apart.
        assert_eq!(prefetched.rows[0].client_id, "client-a");
        assert_eq!(
            prefetched.rows[0].dest_dir,
            "/Volumes/downloads/Remote Download"
        );
    }

    #[tokio::test]
    async fn snapshot_reports_clients_whose_activity_window_filled_the_limit() {
        let full = Arc::new(MockDownloadClient::default());
        let partial = Arc::new(MockDownloadClient::default());
        let undated = Arc::new(MockDownloadClient::default());
        let mut full_rows = Vec::new();
        for (id, at) in [("f-1", "300"), ("f-2", "200"), ("f-3", "100")] {
            let mut item = test_queue_item(id);
            item.last_updated_at = Some(at.to_string());
            full_rows.push(item);
        }
        full.history_items.lock().unwrap().extend(full_rows);
        let mut partial_row = test_queue_item("p-1");
        partial_row.last_updated_at = Some("50".to_string());
        partial.history_items.lock().unwrap().push(partial_row);
        let mut undated_rows = vec![test_queue_item("u-1"), test_queue_item("u-2")];
        undated_rows[0].last_updated_at = Some("400".to_string());
        undated.history_items.lock().unwrap().extend(undated_rows);

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("client-full".to_string(), full.clone()),
                    ("client-partial".to_string(), partial.clone()),
                    ("client-undated".to_string(), undated.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("client-full", "Full", "qbittorrent", 0),
                    test_config("client-partial", "Partial", "qbittorrent", 1),
                    test_config("client-undated", "Undated", "qbittorrent", 2),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let outcome = router
            .list_snapshot_outcome_excluding_client_types(2, &[])
            .await
            .expect("snapshot should succeed");

        assert_eq!(
            outcome.saturated_activity_windows,
            HashMap::from([
                // Newest two of three returned: the window reaches back to 200.
                (
                    "client-full".to_string(),
                    chrono::DateTime::from_timestamp_millis(200_000)
                ),
                // A row without a timestamp leaves the window's age unknown.
                ("client-undated".to_string(), None),
            ]),
            "a client that returned fewer rows than the limit is not saturated"
        );
    }

    #[tokio::test]
    async fn get_client_status_for_client_id_applies_remote_path_mappings_to_output_roots() {
        let client = Arc::new(MockDownloadClient::default());
        *client.status.lock().unwrap() = DownloadClientStatus {
            is_localhost: Some(false),
            remote_output_roots: vec!["/downloads/complete".to_string()],
            ..DownloadClientStatus::default()
        };

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![("client-a".to_string(), client.clone())],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![DownloadClientConfig {
                    config_json: r#"{"remote_path_mappings":"/downloads => /Volumes/downloads"}"#
                        .to_string(),
                    ..test_config("client-a", "Client A", "qbittorrent", 0)
                }],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let status = router
            .get_client_status_for_client_id("client-a")
            .await
            .expect("client status should succeed");

        assert_eq!(
            status.remote_output_roots,
            vec!["/Volumes/downloads/complete".to_string()]
        );
    }

    /// A router over one client that writes under `/downloads/complete/series`.
    fn router_with_an_output_folder(
        client_type: &str,
    ) -> (Arc<MockDownloadClient>, PrioritizedDownloadClientRouter) {
        let client = Arc::new(MockDownloadClient::default());
        *client.status.lock().unwrap() = DownloadClientStatus {
            remote_output_roots: vec!["/downloads/complete/series/".to_string()],
            ..DownloadClientStatus::default()
        };
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_file".to_string()],
                clients: vec![("client-a".to_string(), client.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("client-a", "Client A", client_type, 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );
        (client, router)
    }

    fn finished_in(client_type: &str, dest_dir: &str) -> scryer_domain::CompletedDownload {
        scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            client_type: client_type.to_string(),
            client_id: "client-a".to_string(),
            download_client_item_id: "item-1".to_string(),
            download_id: None,
            name: "Synthetic.Show.S01E01-GRP".to_string(),
            release_name: None,
            dest_dir: dest_dir.to_string(),
            category: None,
            size_bytes: None,
            completed_at: None,
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
            subtitle_paths: Vec::new(),
        }
    }

    #[tokio::test]
    async fn a_client_that_cannot_give_its_output_folders_is_taken_at_its_word() {
        let (client, router) = router_with_an_output_folder("qbittorrent");
        let content = async |dest_dir: &str| {
            router
                .completed_download_content(
                    &finished_in("qbittorrent", dest_dir),
                    &Default::default(),
                )
                .await
                .expect("an answer")
        };
        let own = "/downloads/complete/series/renamed-by-the-client";
        let category = "/downloads/complete/series";

        *client.status_error.lock().unwrap() = Some("unknown mode".to_string());
        assert_eq!(
            content(own).await,
            scryer_domain::DownloadContent::OwnUnconfirmed
        );

        *client.status_error.lock().unwrap() = None;
        assert_eq!(content(own).await, scryer_domain::DownloadContent::Own);

        // A later read that fails is answered from the last that did not.
        *client.status_error.lock().unwrap() = Some("timed out".to_string());
        assert_eq!(content(own).await, scryer_domain::DownloadContent::Own);
        assert_eq!(
            content(category).await,
            scryer_domain::DownloadContent::Shared
        );
    }

    #[tokio::test]
    async fn a_sabnzbd_server_without_get_config_is_taken_at_its_word() {
        let server = wiremock::MockServer::start().await;
        wiremock::Mock::given(wiremock::matchers::query_param("mode", "get_config"))
            .respond_with(
                wiremock::ResponseTemplate::new(200).set_body_json(
                    serde_json::json!({"status": false, "error": "not implemented"}),
                ),
            )
            .expect(1..)
            .mount(&server)
            .await;
        let mut config = test_config("client-a", "Client A", "sabnzbd", 0);
        config.config_json =
            serde_json::json!({"host": server.address().ip().to_string(), "port": server.address().port().to_string(), "api_key": "synthetic"}).to_string();
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![config],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        );
        let completed = finished_in(
            "sabnzbd",
            "/downloads/complete/series/renamed-by-the-client",
        );
        assert_eq!(
            router
                .completed_download_content(&completed, &Default::default())
                .await
                .expect("an answer"),
            scryer_domain::DownloadContent::OwnUnconfirmed
        );
    }

    #[tokio::test]
    async fn files_a_deleted_client_never_named_are_not_waited_for() {
        use scryer_domain::DownloadContent;
        let (_client, router) = router_with_an_output_folder("weaver");
        for (reported, expected) in [
            (DownloadContent::Unsettled, DownloadContent::Shared),
            (DownloadContent::Own, DownloadContent::Own),
        ] {
            let mut completed = finished_in("weaver", "/downloads/complete/series/job");
            completed.client_id = "a-deleted-client".to_string();
            completed.content = reported;
            assert_eq!(
                router
                    .completed_download_content(&completed, &Default::default())
                    .await
                    .expect("an answer"),
                expected
            );
        }
    }

    #[tokio::test]
    async fn a_client_s_output_folders_are_read_once_in_a_pass() {
        let (client, router) = router_with_an_output_folder("qbittorrent");
        let reads = || {
            client
                .status_reads
                .load(std::sync::atomic::Ordering::SeqCst)
        };
        for (pass, refused) in [false, true].into_iter().enumerate() {
            *client.status_error.lock().unwrap() = refused.then(|| "no answer".to_string());
            let folders = scryer_application::ClientOutputFolders::default();
            for job in ["one", "two", "three"] {
                let _ = router
                    .completed_download_content(
                        &finished_in("qbittorrent", &format!("/downloads/complete/series/{job}")),
                        &folders,
                    )
                    .await;
            }
            assert_eq!(reads(), pass + 1);
        }
    }

    #[tokio::test]
    async fn a_download_in_the_client_s_own_output_folder_has_no_folder_of_its_own() {
        let (_client, router) = router_with_an_output_folder("qbittorrent");
        for (dest_dir, expected) in [
            (
                "/downloads/complete/series",
                scryer_domain::DownloadContent::Shared,
            ),
            (
                "/downloads/complete/series/renamed-by-the-client",
                scryer_domain::DownloadContent::Own,
            ),
        ] {
            assert_eq!(
                router
                    .completed_download_content(
                        &finished_in("qbittorrent", dest_dir),
                        &Default::default()
                    )
                    .await
                    .expect("an answer"),
                expected
            );
        }
    }

    #[test]
    fn download_client_feedback_timeout_configuration_uses_positive_seconds() {
        let default = scryer_outbound_http::DEFAULT_DOWNLOAD_CLIENT_FEEDBACK_TIMEOUT;

        assert_eq!(
            parse_download_client_feedback_timeout(None, default),
            default
        );
        assert_eq!(
            parse_download_client_feedback_timeout(Some(" 600 "), default),
            Duration::from_secs(600)
        );
        assert_eq!(
            parse_download_client_feedback_timeout(Some("0"), default),
            default
        );
        assert_eq!(
            parse_download_client_feedback_timeout(Some("invalid"), default),
            default
        );
    }

    #[test]
    fn feedback_cooldown_is_scoped_to_the_saved_configuration_revision() {
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: Vec::new(),
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            None,
        );
        let old = test_config("repair-client", "Repair Fixture", "nzbget", 0);
        let mut repaired = old.clone();
        repaired.updated_at += chrono::Duration::nanoseconds(1);
        let kind = DownloadFeedbackReadKind::Queue;
        router.record_feedback_read_failure(&old, kind, Duration::ZERO);
        assert!(router.feedback_backoff_remaining(&old, kind).is_some());
        assert!(router.feedback_backoff_remaining(&repaired, kind).is_none());
        // A read using the previous credentials can finish after the save.
        router.record_feedback_read_failure(&old, kind, Duration::ZERO);
        assert!(router.feedback_backoff_remaining(&repaired, kind).is_none());
        router.record_feedback_read_failure(&repaired, kind, Duration::ZERO);
        router.record_feedback_read_success(&old, kind);
        assert!(
            router.feedback_backoff_remaining(&repaired, kind).is_some(),
            "an old success must not erase a current failure"
        );
        router.record_feedback_read_success(&repaired, kind);
        assert!(router.feedback_backoff_remaining(&repaired, kind).is_none());
    }

    #[test]
    fn feedback_backoff_retains_exponential_growth_for_fast_failures() {
        let timeout = Duration::from_secs(90);
        let elapsed = Duration::from_secs(1);

        assert_eq!(
            PrioritizedDownloadClientRouter::feedback_backoff_duration(1, timeout, elapsed),
            Duration::from_secs(15)
        );
        assert_eq!(
            PrioritizedDownloadClientRouter::feedback_backoff_duration(2, timeout, elapsed),
            Duration::from_secs(30)
        );
        assert_eq!(
            PrioritizedDownloadClientRouter::feedback_backoff_duration(3, timeout, elapsed),
            Duration::from_secs(60)
        );
        assert_eq!(
            PrioritizedDownloadClientRouter::feedback_backoff_duration(4, timeout, elapsed),
            Duration::from_secs(120)
        );
    }

    #[test]
    fn feedback_backoff_accounts_for_expensive_failures() {
        assert_eq!(
            PrioritizedDownloadClientRouter::feedback_backoff_duration(
                1,
                Duration::from_secs(300),
                Duration::from_secs(240),
            ),
            Duration::from_secs(240)
        );
    }

    #[test]
    fn feedback_backoff_uses_dynamic_ceiling() {
        assert_eq!(
            PrioritizedDownloadClientRouter::feedback_backoff_duration(
                10,
                Duration::from_secs(300),
                Duration::from_secs(1),
            ),
            Duration::from_secs(300)
        );
        assert_eq!(
            PrioritizedDownloadClientRouter::feedback_backoff_duration(
                10,
                Duration::from_secs(90),
                Duration::from_secs(500),
            ),
            Duration::from_secs(120)
        );
    }

    #[tokio::test]
    async fn download_client_timeout_wrapper_times_out_feedback_reads() {
        let wrapped = FeedbackTimeoutDownloadClient::new(
            Arc::new(StalledQueueDownloadClient),
            Duration::from_millis(5),
        );

        let error = wrapped
            .list_queue()
            .await
            .expect_err("slow feedback reads should time out");

        assert!(matches!(
            error,
            AppError::DownloadFeedbackTimeout(ref message)
                if message == "download feedback timed out after 5ms; queue status is temporarily unavailable"
        ));
    }

    #[tokio::test]
    async fn download_client_timeout_wrapper_times_out_all_completion_reads() {
        let wrapped = FeedbackTimeoutDownloadClient::new(
            Arc::new(StalledCompletedDownloadClient),
            Duration::from_millis(5),
        );
        let client_ids = vec!["client-a".to_string()];
        let client_types = vec!["qbittorrent".to_string()];

        let errors = [
            wrapped
                .list_completed_downloads()
                .await
                .expect_err("completed download reads should time out"),
            wrapped
                .list_recent_completed_downloads(10)
                .await
                .expect_err("recent completed download reads should time out"),
            wrapped
                .list_recent_completed_downloads_excluding_client_types(10, &["sabnzbd"])
                .await
                .expect_err("excluded-type completed download reads should time out"),
            wrapped
                .list_recent_completed_downloads_for_client_scope(
                    10,
                    &client_ids,
                    &client_types,
                    &[],
                )
                .await
                .expect_err("client-scoped completed download reads should time out"),
            wrapped
                .get_completed_download_for_source("client-a", "qbittorrent", "item-a")
                .await
                .expect_err("targeted completed download reads should time out"),
            wrapped
                .get_cleanup_payload_for_source("client-a", "nzbget", "item-a")
                .await
                .expect_err("cleanup-only reads should time out"),
        ];

        for error in errors {
            assert!(matches!(
                error,
                AppError::DownloadFeedbackTimeout(ref message)
                    if message == "download feedback timed out after 5ms; queue status is temporarily unavailable"
            ));
        }
    }

    #[tokio::test]
    async fn download_client_timeout_wrapper_forwards_scoped_recent_completed_reads() {
        let inner = Arc::new(ScopedRecentCompletedDownloadClient::default());
        let wrapped = FeedbackTimeoutDownloadClient::new(inner.clone(), Duration::from_millis(100));
        let client_ids = vec!["default".to_string()];
        let client_types = vec!["qbittorrent".to_string()];

        let items = wrapped
            .list_recent_completed_downloads_for_client_scope(10, &client_ids, &client_types, &[])
            .await
            .expect("scoped recent completed reads should forward to the wrapped client");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].download_client_item_id, "qbit-1");
        let calls = inner.scoped_calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, client_ids);
        assert_eq!(calls[0].1, client_types);
    }

    #[tokio::test]
    async fn list_queue_delivers_only_each_clients_case_preserving_category_scope() {
        let first = Arc::new(FeedbackScopeQueueDownloadClient {
            scopes: Mutex::new(Vec::new()),
            queue_items: vec![test_queue_item("first")],
        });
        let second = Arc::new(FeedbackScopeQueueDownloadClient {
            scopes: Mutex::new(Vec::new()),
            queue_items: vec![test_queue_item("second")],
        });
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["torrent_url".to_string()],
                clients: vec![
                    ("first".to_string(), first.clone()),
                    ("second".to_string(), second.clone()),
                ],
            });
        let store = DownloadClientCategorySnapshotStore::default();
        store
            .replace(
                scryer_application::DownloadClientCategoryAdmissionSnapshot::from_feedback_categories(
                    HashMap::from([
                        (
                            "first".to_string(),
                            vec!["Movies".to_string(), "TV / Anime".to_string()],
                        ),
                        ("second".to_string(), vec!["Series-HD".to_string()]),
                    ]),
                ),
            )
            .await;

        let router = PrioritizedDownloadClientRouter::with_feedback_read_timeout(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("first", "First", "qbittorrent", 0),
                    test_config("second", "Second", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
            Duration::from_secs(1),
        )
        .with_download_client_category_snapshot_store(store);

        let items = router.list_queue().await.expect("scoped queue listing");
        let ids = items
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["first", "second"]);
        assert_eq!(
            *first.scopes.lock().unwrap(),
            vec![vec!["Movies".to_string(), "TV / Anime".to_string()]]
        );
        assert_eq!(
            *second.scopes.lock().unwrap(),
            vec![vec!["Series-HD".to_string()]]
        );
    }

    #[tokio::test]
    async fn list_queue_returns_partial_data_when_a_client_times_out() {
        let fast_client = Arc::new(MockDownloadClient::default());
        fast_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("fast"));

        let slow_client: Arc<dyn DownloadClient> = Arc::new(StalledQueueDownloadClient);

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("fast".to_string(), fast_client.clone()),
                    ("slow".to_string(), slow_client),
                ],
            });

        let router = PrioritizedDownloadClientRouter::with_feedback_read_timeout(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("fast", "Fast", "qbittorrent", 0),
                    test_config("slow", "Slow", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
            Duration::from_millis(5),
        );

        let items = router
            .list_queue()
            .await
            .expect("partial data should still succeed when one client times out");

        let ids = items
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["fast".to_string()]);
    }

    #[tokio::test]
    async fn snapshot_outcome_keeps_healthy_items_when_another_client_queue_fails() {
        let healthy_client = Arc::new(MockDownloadClient::default());
        healthy_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("healthy"));
        let failing_client = Arc::new(FailingQueueDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("healthy".to_string(), healthy_client),
                    ("failing".to_string(), failing_client),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("healthy", "Healthy", "qbittorrent", 0),
                    test_config("failing", "Failing", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let outcome = router
            .list_snapshot_outcome_excluding_client_types(300, &[])
            .await
            .expect("a partial snapshot should remain available");

        assert!(outcome.any_client_read_succeeded);
        assert!(
            outcome
                .items
                .iter()
                .any(|item| item.download_client_item_id == "healthy")
        );
        assert_eq!(
            outcome.authoritative_client_ids,
            HashSet::from(["healthy".to_string()])
        );
    }

    /// A client that errors is reported as failed once, when it was actually
    /// asked. On the next snapshot the router's feedback backoff skips it, and
    /// a skipped client is in neither the failed nor the authoritative set —
    /// per-client status must not see a failure it never observed.
    #[tokio::test]
    async fn snapshot_outcome_reports_failure_only_for_clients_it_asked() {
        let healthy_client = Arc::new(MockDownloadClient::default());
        let failing_client = Arc::new(FailingQueueDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("healthy".to_string(), healthy_client),
                    ("failing".to_string(), failing_client.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("healthy", "Healthy", "qbittorrent", 0),
                    test_config("failing", "Failing", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let first = router
            .list_snapshot_outcome_excluding_client_types(300, &[])
            .await
            .expect("first snapshot");
        assert_eq!(
            first.failed_client_ids,
            HashSet::from(["failing".to_string()]),
            "the client that was asked and errored is reported as failed"
        );
        assert_eq!(failing_client.list_queue_call_count(), 1);

        let second = router
            .list_snapshot_outcome_excluding_client_types(300, &[])
            .await
            .expect("second snapshot");
        assert_eq!(
            failing_client.list_queue_call_count(),
            1,
            "the failing client is skipped by feedback backoff on the second snapshot"
        );
        assert!(
            second.failed_client_ids.is_empty(),
            "a client skipped by backoff was not asked, so it is not reported as failed"
        );
        assert_eq!(
            second.authoritative_client_ids,
            HashSet::from(["healthy".to_string()])
        );
    }

    #[tokio::test]
    async fn snapshot_outcome_requires_recent_activity_before_authorizing_absence() {
        let healthy_client = Arc::new(MockDownloadClient::default());
        healthy_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("healthy"));
        let activity_failing_client: Arc<dyn DownloadClient> =
            Arc::new(ActivityFailingDownloadClient {
                queue_items: vec![test_queue_item("activity-failing")],
            });
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("healthy".to_string(), healthy_client),
                    ("activity-failing".to_string(), activity_failing_client),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("healthy", "Healthy", "qbittorrent", 0),
                    test_config("activity-failing", "Activity Failing", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let outcome = router
            .list_snapshot_outcome_excluding_client_types(300, &[])
            .await
            .expect("queue data should remain available after an activity failure");

        assert!(outcome.any_client_read_succeeded);
        assert!(
            outcome
                .items
                .iter()
                .any(|item| item.download_client_item_id == "activity-failing")
        );
        assert_eq!(
            outcome.authoritative_client_ids,
            HashSet::from(["healthy".to_string()])
        );
    }

    #[tokio::test]
    async fn list_queue_polls_clients_concurrently_and_preserves_priority_order() {
        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let first: Arc<dyn DownloadClient> = Arc::new(CoordinatedQueueDownloadClient {
            barrier: barrier.clone(),
            delay_after_barrier: Duration::from_millis(40),
            queue_items: vec![test_queue_item("first")],
        });
        let second: Arc<dyn DownloadClient> = Arc::new(CoordinatedQueueDownloadClient {
            barrier,
            delay_after_barrier: Duration::ZERO,
            queue_items: vec![test_queue_item("second")],
        });
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("first".to_string(), first), ("second".to_string(), second)],
            });
        let router = PrioritizedDownloadClientRouter::with_feedback_read_timeout(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("first", "First", "qbittorrent", 0),
                    test_config("second", "Second", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
            // Only a failure bound: a sequential poll deadlocks on the barrier.
            Duration::from_secs(120),
        );

        let items = tokio::time::timeout(Duration::from_secs(30), router.list_queue())
            .await
            .expect("both feedback reads should reach the barrier concurrently")
            .expect("parallel queue listing should succeed");
        let ids = items
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(ids, vec!["first".to_string(), "second".to_string()]);
    }

    #[tokio::test]
    async fn observe_download_treats_a_deleted_client_as_absent_and_a_disabled_one_as_unknown() {
        use scryer_application::DownloadClientObservation;
        let first = Arc::new(MockDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("first".to_string(), first)],
            });
        let mut disabled = test_config("second", "Second", "qbittorrent", 1);
        disabled.is_enabled = false;
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("first", "First", "qbittorrent", 0), disabled],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        // A client that no longer exists cannot hold the job.
        let deleted = scryer_application::ClientJobLocator::new(Some("gone"), "qbittorrent", "job");
        assert!(matches!(
            router.observe_download(&deleted, 0).await.unwrap(),
            DownloadClientObservation::Absent
        ));
        // A disabled client may still hold it; nothing can be proven.
        let paused =
            scryer_application::ClientJobLocator::new(Some("second"), "qbittorrent", "job");
        assert!(matches!(
            router.observe_download(&paused, 0).await.unwrap(),
            DownloadClientObservation::Unknown { .. }
        ));
        // A legacy locator with no client id is ambiguous, never absent.
        let ambiguous = scryer_application::ClientJobLocator::new(None, "qbittorrent", "job");
        assert!(matches!(
            router.observe_download(&ambiguous, 0).await.unwrap(),
            DownloadClientObservation::Unknown { .. }
        ));
    }

    #[tokio::test]
    async fn list_queue_refills_polling_slots_and_preserves_priority_order() {
        let first_release = Arc::new(tokio::sync::Notify::new());
        let fifth_started = Arc::new(tokio::sync::Notify::new());
        let first: Arc<dyn DownloadClient> = Arc::new(GatedQueueDownloadClient {
            started: None,
            release: Some(first_release.clone()),
            queue_items: vec![test_queue_item("first")],
        });
        let immediate = |id| -> Arc<dyn DownloadClient> {
            Arc::new(GatedQueueDownloadClient {
                started: None,
                release: None,
                queue_items: vec![test_queue_item(id)],
            })
        };
        let fifth: Arc<dyn DownloadClient> = Arc::new(GatedQueueDownloadClient {
            started: Some(fifth_started.clone()),
            release: None,
            queue_items: vec![test_queue_item("fifth")],
        });
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("first".to_string(), first),
                    ("second".to_string(), immediate("second")),
                    ("third".to_string(), immediate("third")),
                    ("fourth".to_string(), immediate("fourth")),
                    ("fifth".to_string(), fifth),
                ],
            });
        let router = Arc::new(PrioritizedDownloadClientRouter::with_feedback_read_timeout(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("first", "First", "qbittorrent", 0),
                    test_config("second", "Second", "qbittorrent", 1),
                    test_config("third", "Third", "qbittorrent", 2),
                    test_config("fourth", "Fourth", "qbittorrent", 3),
                    test_config("fifth", "Fifth", "qbittorrent", 4),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
            // Only a failure bound: client one is held until the test releases it.
            Duration::from_secs(120),
        ));

        let poll = tokio::spawn({
            let router = router.clone();
            async move { router.list_queue().await }
        });
        tokio::time::timeout(Duration::from_secs(30), fifth_started.notified())
            .await
            .expect("client five should start while client one remains blocked");
        first_release.notify_one();

        let items = tokio::time::timeout(Duration::from_secs(30), poll)
            .await
            .expect("queue polling should finish after client one is released")
            .expect("queue polling task should not panic")
            .expect("queue listing should succeed");
        let ids = items
            .into_iter()
            .map(|item| item.download_client_item_id)
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                "first".to_string(),
                "second".to_string(),
                "third".to_string(),
                "fourth".to_string(),
                "fifth".to_string(),
            ]
        );
    }

    #[tokio::test]
    async fn list_queue_returns_timeout_error_when_all_clients_time_out() {
        let slow_a: Arc<dyn DownloadClient> = Arc::new(StalledQueueDownloadClient);
        let slow_b: Arc<dyn DownloadClient> = Arc::new(StalledQueueDownloadClient);

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("slow-a".to_string(), slow_a),
                    ("slow-b".to_string(), slow_b),
                ],
            });

        let router = PrioritizedDownloadClientRouter::with_feedback_read_timeout(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("slow-a", "Slow A", "qbittorrent", 0),
                    test_config("slow-b", "Slow B", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
            Duration::from_millis(5),
        );

        let error = router
            .list_queue()
            .await
            .expect_err("timeout-only outages should surface as typed timeout errors");

        assert!(matches!(
            error,
            AppError::DownloadFeedbackTimeout(ref message)
                if message == "download feedback timed out after 5ms; queue status is temporarily unavailable"
        ));
    }

    #[tokio::test]
    async fn list_queue_backs_off_after_feedback_failures() {
        let fast_client = Arc::new(MockDownloadClient::default());
        fast_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("fast"));
        let failing_client = Arc::new(FailingQueueDownloadClient::default());

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("fast".to_string(), fast_client.clone()),
                    ("failing".to_string(), failing_client.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("fast", "Fast", "qbittorrent", 0),
                    test_config("failing", "Failing", "qbittorrent", 1),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let first = router
            .list_queue()
            .await
            .expect("first queue read should succeed");
        let second = router
            .list_queue()
            .await
            .expect("backed off queue read should succeed");

        assert_eq!(failing_client.list_queue_call_count(), 1);
        assert_eq!(first.len(), 1);
        assert_eq!(second.len(), 1);
        assert_eq!(first[0].download_client_item_id, "fast");
        assert_eq!(second[0].download_client_item_id, "fast");
    }

    /// The aggregate read degrades a failing client to an empty contribution
    /// so one dead client cannot blind the others, which leaves the report as
    /// the only trace of it: a client that errored and a client skipped while
    /// in feedback backoff are both named as unreadable.
    #[tokio::test]
    async fn read_report_names_failing_and_backed_off_clients() {
        let failing_client = Arc::new(FailingQueueDownloadClient::default());
        let healthy_client = Arc::new(MockDownloadClient::default());

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("failing".to_string(), failing_client.clone()),
                    ("healthy".to_string(), healthy_client.clone()),
                ],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("failing", "Failing", "qbittorrent", 0),
                    test_config("healthy", "Healthy", "qbittorrent", 10),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let queue = router
            .list_queue_with_read_report()
            .await
            .expect("a partial read is not an error");
        assert_eq!(queue.polled_client_count, 2);
        assert_eq!(queue.unreadable_client_ids, vec!["failing".to_string()]);
        assert!(!queue.all_unreadable());

        // The failure armed backoff: the next read skips the client without
        // asking it, and it is still reported as unreadable.
        let queue = router.list_queue_with_read_report().await.unwrap();
        assert_eq!(queue.unreadable_client_ids, vec!["failing".to_string()]);
        assert_eq!(failing_client.list_queue_call_count(), 1);

        // History: the failing client has no history read at all.
        let history = router.list_history_with_read_report().await.unwrap();
        assert_eq!(history.polled_client_count, 2);
        assert_eq!(history.unreadable_client_ids, vec!["failing".to_string()]);
    }

    /// A client in durable failure backoff is left out of every feedback read
    /// before any request is made, and reported as never asked, so it is
    /// neither judged nor allowed to stall the read until its backoff ends.
    #[tokio::test]
    async fn a_client_in_failure_backoff_is_not_read() {
        let blocked_client = Arc::new(FailingQueueDownloadClient::default());
        let healthy_client = Arc::new(MockDownloadClient::default());
        healthy_client
            .queue_items
            .lock()
            .unwrap()
            .push(test_queue_item("healthy"));
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![
                    ("blocked".to_string(), blocked_client.clone()),
                    ("healthy".to_string(), healthy_client.clone()),
                ],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![
                    test_config("blocked", "Blocked", "qbittorrent", 0),
                    test_config("healthy", "Healthy", "qbittorrent", 10),
                ],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        )
        .with_download_client_status(Arc::new(StubDownloadClientStatusRepository {
            statuses: HashMap::from([(
                "blocked".to_string(),
                scryer_application::DownloadClientBackoffStatus {
                    disabled_until: Some(Utc::now() + chrono::Duration::minutes(5)),
                    escalation_level: 1,
                    ..Default::default()
                },
            )]),
        }));

        let queue = router
            .list_queue_with_read_report()
            .await
            .expect("the healthy client answers");
        assert_eq!(blocked_client.list_queue_call_count(), 0);
        assert_eq!(queue.unreadable_client_ids, vec!["blocked".to_string()]);
        assert_eq!(queue.items.len(), 1);
        assert_eq!(queue.items[0].download_client_item_id, "healthy");

        // A title-scoped read still asks every client, as it does through the
        // short feedback backoff.
        let _ = router.list_queue_for_title("title-1").await;
        assert_eq!(blocked_client.list_queue_for_title_call_count(), 1);
    }

    /// A read nobody answered is reported as such without becoming an error:
    /// the plain listing keeps its "empty, not Err" shape for every caller
    /// that never asked for the report.
    #[tokio::test]
    async fn read_report_marks_a_read_nobody_answered_without_erroring() {
        let failing_client = Arc::new(FailingQueueDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("failing".to_string(), failing_client.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("failing", "Failing", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let queue = router
            .list_queue_with_read_report()
            .await
            .expect("non-timeout failures degrade instead of erroring");
        assert!(queue.all_unreadable());
        assert!(queue.items.is_empty());
        assert!(router.list_queue().await.unwrap().is_empty());
        assert!(
            router
                .list_history_with_read_report()
                .await
                .unwrap()
                .all_unreadable()
        );
    }

    #[tokio::test]
    async fn list_queue_for_title_bypasses_feedback_backoff() {
        let failing_client = Arc::new(FailingQueueDownloadClient::default());

        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("failing".to_string(), failing_client.clone())],
            });

        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("failing", "Failing", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let _ = router
            .list_queue()
            .await
            .expect("queue read should degrade to empty");
        let _ = router
            .list_queue_for_title("title-1")
            .await
            .expect("title-scoped queue read should bypass backoff");

        assert_eq!(failing_client.list_queue_call_count(), 1);
        assert_eq!(failing_client.list_queue_for_title_call_count(), 1);
    }

    #[tokio::test]
    async fn targeted_completed_lookup_bypasses_feedback_backoff_and_preserves_errors() {
        let failing_client = Arc::new(FailingCompletedDownloadClient::default());
        let plugin_provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(MockDownloadClientPluginProvider {
                accepted_inputs: vec!["nzb_url".to_string()],
                clients: vec![("failing".to_string(), failing_client.clone())],
            });
        let router = PrioritizedDownloadClientRouter::new(
            Arc::new(MockDownloadClientConfigRepository {
                configs: vec![test_config("failing", "Failing", "qbittorrent", 0)],
            }),
            Arc::new(MockSettingsRepository::default()),
            null_staged_nzb_store(),
            test_pipeline_limit(),
            Some(plugin_provider),
        );

        let completed = router
            .list_recent_completed_downloads(50)
            .await
            .expect("background completed read should degrade to empty");
        assert!(completed.is_empty());
        let error = router
            .get_completed_download_for_source("failing", "qbittorrent", "item-1")
            .await
            .expect_err("targeted lookup must preserve the provider error");

        assert!(
            error
                .to_string()
                .contains("targeted completed lookup unavailable")
        );
        assert_eq!(failing_client.recent_completed_call_count(), 1);
        assert_eq!(failing_client.targeted_completed_call_count(), 1);
    }
}
