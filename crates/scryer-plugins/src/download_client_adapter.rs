use std::{
    collections::HashMap,
    io::Read,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::disk::{Disk, Open};
use scryer_application::{
    AppError, AppResult, ArtifactBytes, ClientJobLocator, DownloadClient, DownloadClientAddRequest,
    DownloadClientFeedbackScope, DownloadClientMarkImportedRequest, DownloadClientObservation,
    DownloadClientStatus, DownloadGrabResult, DownloadSourceKind, DownloadSubmitRefusal,
    ResolvedDownloadArtifact, StagedNzbRef, plugin_codes,
};
use scryer_codec::base64::STANDARD as BASE64;
use scryer_domain::{
    CompletedDownload, DownloadContent, DownloadQueueItem, DownloadQueueState,
    DownloadSeedingSnapshot,
};
use scryer_plugin_sdk::command::{
    PluginCommand, PluginCommandRequest, PluginCommandResult, PluginDownloadClientCommand,
    PluginDownloadClientCommandResult, PluginDownloadGetCompletedRequest,
};
use scryer_plugin_sdk::torrent::normalize_info_hash_pair;
use scryer_plugin_sdk::{
    PluginDownloadFeedbackScope as PluginFeedbackScope, PluginDownloadScopedListRequest,
    PluginDownloadScopedListResponse, PluginDownloadScopedRecentCompletedRequest, PluginError,
    PluginErrorCode, PluginResult,
};
use tracing::{debug, info, warn};

use crate::runtime_backing::{ClientFolderOrigin, PluginInstanceSpec, PreopenSpec};
use crate::seeding_trust::apply_seeding_trust_floor;
use crate::types::{
    DownloadControlAction, DownloadInputKind, DownloadIsolationMode, DownloadItemState,
    PluginCompletedDownload, PluginDescriptor, PluginDownloadClientAddRequest,
    PluginDownloadClientAddResponse, PluginDownloadClientControlRequest,
    PluginDownloadClientMarkImportedRequest, PluginDownloadIsolation, PluginDownloadItem,
    PluginDownloadListRecentCompletedRequest, PluginDownloadRelease, PluginDownloadRouting,
    PluginDownloadSource, PluginDownloadTitle, PluginTorrentOptions, PluginTorrentQueuePlacement,
};
use crate::wasmtime_host::host_services::{HostServices, RequestSizeRefusal};
use crate::wasmtime_host::{
    DownloadClientComponentInvocation, SCRATCH_GUEST_PATH, client_folder_inside_writable,
    client_folder_unreachable, process_download_client_component,
};

// Keep plugin work below the outer download-feedback gate while leaving enough
// room for large client responses on slower hosts.
pub(crate) const DOWNLOAD_CLIENT_PLUGIN_TIMEOUT: std::time::Duration =
    scryer_outbound_http::DOWNLOAD_CLIENT_PLUGIN_TIMEOUT;
/// One configured download client, served by a component plugin.
///
/// The guest instance is dropped after every call. What a client keeps between
/// calls — its [`HostServices`] with the plugin state map, and the folders from
/// its settings — belongs to this value.
pub struct WasmDownloadClient {
    runtime: Arc<ComponentDownloadClient>,
    descriptor: PluginDescriptor,
    client_name: String,
    client_id: String,
    /// Last torrent seeding observation seen for each client item, from the
    /// most recent successful queue listing.
    ///
    /// A torrent client reports every torrent it holds from `list_queue`,
    /// including the finished ones, and the finished ones are exactly the
    /// rows the seeding gate has to reason about. `retain_queue_item` drops
    /// them from the *queue* (they belong to history, otherwise the live queue
    /// would carry every torrent the client has ever kept), and the history
    /// listing is framed as `PluginCompletedDownload`, which has no seeding
    /// fields at all. Recording the observation on the way past is what keeps
    /// it reachable without a second plugin call per poll.
    ///
    /// The map is *replaced* on every successful listing rather than merged,
    /// so an entry can never outlive the poll that produced it: a torrent that
    /// left the client loses its observation, and the gate then holds instead
    /// of acting on a stale one.
    seeding_observations: SeedingObservationCache,
}

/// See `WasmDownloadClient::seeding_observations`.
#[derive(Default)]
struct SeedingObservationCache(Mutex<HashMap<String, DownloadSeedingSnapshot>>);

impl SeedingObservationCache {
    /// Replace the cache from a full plugin queue listing, before the
    /// completed/seeding rows are filtered out of the queue itself.
    fn record(&self, items: &[PluginDownloadItem]) {
        let mut observations = HashMap::new();
        for item in items {
            let Some(snapshot) = seeding_snapshot_for_item(item) else {
                continue;
            };
            for key in seeding_observation_keys(item) {
                observations.insert(key, snapshot.clone());
            }
        }
        if let Ok(mut cache) = self.0.lock() {
            *cache = observations;
        }
    }

    /// Stamp the last observation onto rows that arrived without one — history
    /// rows framed as completed downloads, which carry no seeding fields.
    fn apply(&self, items: &mut [DownloadQueueItem]) {
        let Ok(cache) = self.0.lock() else {
            return;
        };
        if cache.is_empty() {
            return;
        }
        for item in items.iter_mut() {
            if item.seeding.is_some() {
                continue;
            }
            let candidates = [
                normalized_plugin_info_hash(Some(item.download_client_item_id.as_str())),
                Some(item.download_client_item_id.clone()),
                item.download_id.clone(),
            ];
            item.seeding = candidates
                .into_iter()
                .flatten()
                .find_map(|key| cache.get(&key).cloned());
        }
    }
}

/// State for one `scryer:download-client/download-client` client, of either
/// contract version.
struct ComponentDownloadClient {
    wasm: Arc<Vec<u8>>,
    host_services: HostServices,
    folders: Vec<ClientFolderGrant>,
    invocation_lock: tokio::sync::Mutex<()>,
}

impl ComponentDownloadClient {
    fn new(
        wasm: Arc<Vec<u8>>,
        host_services: HostServices,
        folders: Vec<ClientFolderGrant>,
    ) -> Arc<Self> {
        Arc::new(Self {
            wasm,
            host_services,
            folders,
            invocation_lock: tokio::sync::Mutex::new(()),
        })
    }
}

/// A folder a download client's own settings name, opened to its plugin
/// because the plugin's descriptor asks for that setting's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ClientFolderGrant {
    /// The setting's key.
    pub(crate) setting: String,
    /// The folder as saved, without surrounding blanks.
    pub(crate) folder: String,
    pub(crate) writable: bool,
}

/// The folders a download-client plugin may reach: the saved value of each
/// `Path` setting its descriptor marks with `folder_access`, and nothing else.
///
/// Settings of any other type, settings without `folder_access`, blank
/// values, and plugins of other families grant nothing. Two settings naming
/// the same folder share one grant, writable if either asks for writing.
pub(crate) fn client_folder_grants(
    descriptor: &PluginDescriptor,
    saved: &HashMap<String, String>,
) -> Vec<ClientFolderGrant> {
    let Some(provider) = descriptor.download_client() else {
        return Vec::new();
    };
    let mut grants: Vec<ClientFolderGrant> = Vec::new();
    for field in &provider.config_fields {
        if field.field_type != crate::types::ConfigFieldType::Path {
            continue;
        }
        let Some(access) = field.folder_access else {
            continue;
        };
        let Some(folder) = saved
            .get(&field.key)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
        else {
            continue;
        };
        let writable = access == crate::types::ConfigFolderAccess::ReadWrite;
        if let Some(grant) = grants.iter_mut().find(|grant| grant.folder == folder) {
            grant.writable |= writable;
            continue;
        }
        grants.push(ClientFolderGrant {
            setting: field.key.clone(),
            folder: folder.to_string(),
            writable,
        });
    }
    grants
}

/// The preopens for a client's granted folders.
///
/// Each folder must be a full path below the filesystem root with no `.` or
/// `..` parts: a relative path would resolve against Scryer's own working
/// folder, `..` could climb to the root, and the root would open the whole
/// disk. The plugin's private scratch folder already owns its path. A folder
/// inside one the plugin may write is refused: one it may only read would be
/// writable through the outer folder, and one it may write could be replaced
/// through the outer folder by a link that leads elsewhere. Grants that name
/// the same folder in different spellings share one preopen, writable if
/// either is. Lexical only; the sandbox opens the folders, refuses links, and
/// looks for nesting the paths do not show.
fn client_folder_preopens(grants: &[ClientFolderGrant]) -> AppResult<Vec<PreopenSpec>> {
    let scratch = std::path::Path::new(SCRATCH_GUEST_PATH);
    let mut folders: Vec<(std::path::PathBuf, &ClientFolderGrant, bool)> = Vec::new();
    for grant in grants {
        let Some(path) = normal_client_folder(&grant.folder).filter(|path| path != scratch) else {
            return Err(client_folder_unreachable(
                &grant.setting,
                &grant.folder,
                None,
            ));
        };
        if let Some(existing) = folders.iter_mut().find(|(seen, _, _)| *seen == path) {
            existing.2 |= grant.writable;
            continue;
        }
        folders.push((path, grant, grant.writable));
    }
    for (path, grant, writable) in &folders {
        if folders.iter().any(|(outer, _, outer_writable)| {
            *outer_writable && outer != path && path.starts_with(outer)
        }) {
            return Err(client_folder_inside_writable(
                &grant.setting,
                &grant.folder,
                *writable,
            ));
        }
    }
    folders
        .into_iter()
        .map(|(path, grant, writable)| {
            let Some(path) = path.to_str() else {
                return Err(client_folder_unreachable(
                    &grant.setting,
                    &grant.folder,
                    None,
                ));
            };
            Ok(PreopenSpec::client_folder(
                path,
                writable,
                ClientFolderOrigin {
                    setting: grant.setting.clone(),
                    folder: grant.folder.clone(),
                },
            ))
        })
        .collect()
}

/// `folder` in normal form: absolute, with at least one name below the root
/// and no `.` or `..` parts. Repeated and trailing separators fall away.
fn normal_client_folder(folder: &str) -> Option<std::path::PathBuf> {
    use std::path::Component;

    let path = std::path::Path::new(folder);
    // `components()` quietly drops a `.` after the first part, so look at
    // every part as written.
    if !path.is_absolute()
        || folder
            .split(std::path::is_separator)
            .any(|part| part == "." || part == "..")
    {
        return None;
    }
    let mut normal = std::path::PathBuf::new();
    let mut names = 0usize;
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => normal.push(component),
            Component::Normal(name) => {
                names += 1;
                normal.push(name);
            }
            Component::CurDir | Component::ParentDir => return None,
        }
    }
    (names > 0).then_some(normal)
}

impl WasmDownloadClient {
    /// A `scryer:download-client/download-client` component client.
    pub fn new_component(
        wasm: impl Into<Arc<Vec<u8>>>,
        descriptor: PluginDescriptor,
        client_id: String,
        client_name: String,
        host_services: HostServices,
        folders: Vec<ClientFolderGrant>,
    ) -> Self {
        Self {
            runtime: ComponentDownloadClient::new(wasm.into(), host_services, folders),
            descriptor,
            client_name,
            client_id,
            seeding_observations: SeedingObservationCache::default(),
        }
    }

    fn supports_category_scoped_feedback(&self) -> bool {
        self.descriptor
            .download_client()
            .is_some_and(|provider| provider.capabilities.category_scoped_feedback)
    }

    fn completed_download(&self, item: PluginCompletedDownload) -> CompletedDownload {
        map_completed_download(
            item,
            &self.client_id,
            self.descriptor.provider_type(),
            self.reports_content_paths(),
        )
    }

    /// Whether the plugin promises the paths of a finished torrent's content.
    fn reports_content_paths(&self) -> bool {
        self.descriptor
            .download_client()
            .and_then(|provider| provider.capabilities.torrent.as_ref())
            .is_some_and(|torrent| torrent.reports_content_paths)
    }

    fn plugin_feedback_scope(scope: &DownloadClientFeedbackScope) -> PluginFeedbackScope {
        PluginFeedbackScope {
            categories: scope.categories.clone(),
        }
    }

    /// The plugin's history page as completed-download rows, scoped when the
    /// plugin supports it and the scope is usable.
    ///
    /// Both the history projection and the completed-download projection are
    /// built from these same rows, so one command answers both.
    async fn history_completed_items(
        &self,
        scope: Option<&DownloadClientFeedbackScope>,
    ) -> AppResult<Vec<PluginCompletedDownload>> {
        let scope = scope.filter(|scope| {
            !feedback_scope_is_empty(scope) && self.supports_category_scoped_feedback()
        });
        let Some(scope) = scope else {
            let result = self
                .invoke_command(PluginDownloadClientCommand::ListHistory, "list_history")
                .await?;
            let PluginDownloadClientCommandResult::ListHistory(result) = result else {
                return Err(AppError::Repository(
                    "download-client command returned the wrong result for list_history"
                        .to_string(),
                ));
            };
            return decode_command_result(result, "download list_history");
        };
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::ListHistoryScoped(PluginDownloadScopedListRequest {
                    scope: Self::plugin_feedback_scope(scope),
                }),
                "list_history_scoped",
            )
            .await?;
        let PluginDownloadClientCommandResult::ListHistoryScoped(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for list_history_scoped"
                    .to_string(),
            ));
        };
        decode_scoped_command_result(
            result,
            "download list_history_scoped",
            &self.client_id,
            self.descriptor.provider_type(),
        )
    }

    fn history_items_from_completed(
        &self,
        items: Vec<PluginCompletedDownload>,
    ) -> Vec<DownloadQueueItem> {
        let mut items = items
            .into_iter()
            .map(|item| {
                map_history_item_from_completed(
                    item,
                    &self.client_id,
                    &self.client_name,
                    self.descriptor.provider_type(),
                )
            })
            .collect::<Vec<_>>();
        self.seeding_observations.apply(&mut items);
        items
    }

    /// The history projection of rows the caller keeps for another use.
    fn history_items_from_completed_rows(
        &self,
        items: &[PluginCompletedDownload],
    ) -> Vec<DownloadQueueItem> {
        let mut rows = items
            .iter()
            .map(|item| {
                history_item_from_completed(
                    item,
                    item.name.clone(),
                    item.completed_at.clone(),
                    &self.client_id,
                    &self.client_name,
                    self.descriptor.provider_type(),
                )
            })
            .collect::<Vec<_>>();
        self.seeding_observations.apply(&mut rows);
        rows
    }

    async fn invoke_command(
        &self,
        command: PluginDownloadClientCommand,
        operation: &'static str,
    ) -> AppResult<PluginDownloadClientCommandResult> {
        self.invoke_on(&self.runtime.host_services, command, operation, None)
            .await
    }

    /// Run one command against `host_services`, this client's own or a clone of
    /// it. `payload` is what the host holds for the command.
    async fn invoke_on(
        &self,
        host_services: &HostServices,
        command: PluginDownloadClientCommand,
        operation: &'static str,
        payload: Option<ArtifactBytes>,
    ) -> AppResult<PluginDownloadClientCommandResult> {
        let client = &self.runtime;
        // One invocation at a time: the component is instance-per-request, but
        // the client's `HostServices` state map — where it keeps the session
        // cookie it re-uses between calls — is not.
        let _guard = client.invocation_lock.lock().await;
        // The only filesystem authority this family gets: the folders the
        // client's own settings name, for a plugin that asks for them.
        let preopens = client_folder_preopens(&client.folders)?;
        let spec = PluginInstanceSpec {
            wasm: Arc::clone(&client.wasm),
            preopens,
            timeout: DOWNLOAD_CLIENT_PLUGIN_TIMEOUT,
            memory_max_bytes: None,
            host_services: host_services.clone(),
        };
        let request = PluginCommandRequest::new(PluginCommand::DownloadClient(command));
        let response = process_download_client_component(
            &spec,
            request,
            payload,
            DownloadClientComponentInvocation {
                plugin_id: &self.descriptor.id,
                plugin_version: &self.descriptor.version,
                operation,
            },
        )
        .await?;
        match response.response {
            PluginCommandResult::DownloadClient(result) => Ok(result),
            _ => Err(AppError::Repository(format!(
                "plugin {} returned a response for another plugin family",
                self.descriptor.id
            ))),
        }
    }
}

fn plugin_missing_observation(complete_listing: bool) -> DownloadClientObservation {
    if complete_listing {
        DownloadClientObservation::Absent
    } else {
        DownloadClientObservation::Unknown {
            reason: "plugin listings do not establish complete retained-job coverage".into(),
            next_history_offset: 0,
        }
    }
}

fn decode_command_result<T>(result: PluginResult<T>, context: &str) -> AppResult<T> {
    match result {
        PluginResult::Ok(value) => Ok(value),
        PluginResult::Err(error) => Err(plugin_error_as_failure(error, context)),
    }
}

fn decode_scoped_command_result<T>(
    result: PluginResult<PluginDownloadScopedListResponse<T>>,
    context: &str,
    client_id: &str,
    provider_type: &str,
) -> AppResult<Vec<T>> {
    let response = decode_command_result(result, context)?;
    if response.failures.is_empty() {
        return Ok(response.items);
    }
    let failed_categories = response
        .failures
        .iter()
        .map(|failure| failure.category.clone())
        .collect::<Vec<_>>();
    for failure in response.failures {
        warn!(
            client_id,
            provider_type,
            category = %failure.category,
            error_code = ?failure.error.code,
            error = %failure.error.public_message,
            "download-client category feedback read returned a partial snapshot"
        );
    }
    Err(AppError::Repository(format!(
        "{context}: category feedback read was partial for {}",
        failed_categories.join(", ")
    )))
}

/// Whether a feedback scope must be ignored, leaving the read unnarrowed.
///
/// An empty list is "nothing to narrow by". A blank entry is the scope's
/// "a category this instance cannot name is in play on this client" marker — a
/// live download whose grab-time category was never recorded — and narrowing
/// the read would hide it, so it disables scoping outright. Same convention the
/// SABnzbd adapter applies to its `category=` parameter.
fn feedback_scope_is_empty(scope: &DownloadClientFeedbackScope) -> bool {
    scope.categories.is_empty()
        || scope
            .categories
            .iter()
            .any(|category| category.trim().is_empty())
}

/// The test is the one answer an operator reads directly, so it keeps the
/// reason the plugin named instead of the masked repository error the other
/// commands report.
fn decode_test_connection_result(result: PluginResult<String>) -> AppResult<String> {
    match result {
        PluginResult::Ok(value) => Ok(value),
        PluginResult::Err(error) => {
            Err(AppError::plugin_failed(&error, "download test_connection"))
        }
    }
}

fn decode_download_add_result<T>(result: PluginResult<T>, context: &str) -> AppResult<T> {
    match result {
        PluginResult::Ok(value) => Ok(value),
        PluginResult::Err(error) => Err(map_download_add_plugin_error(error, context)),
    }
}

fn plugin_error_message(error: &PluginError, context: &str) -> String {
    format!(
        "{context}: plugin error {:?}: {}",
        error.code,
        scryer_application::url_redaction::redact_url_credentials(&error.public_message)
    )
}

/// A failed client command other than add or the connection test keeps the
/// reason the plugin named, so a client can say why in its own language.
fn plugin_error_as_failure(error: PluginError, context: &str) -> AppError {
    AppError::plugin_failed(&error, context)
}

/// Open codes that stand for what the well-known transient codes said before
/// codes were open: an unreachable or misbehaving client (`tls_error`,
/// `invalid_response`) or a spent allowance (`quota_exceeded`). They stay
/// retryable, so another client in the routing order is tried.
const RETRYABLE_ADD_CODES: &[&str] = &[
    plugin_codes::TLS_ERROR,
    plugin_codes::INVALID_RESPONSE,
    plugin_codes::QUOTA_EXCEEDED,
];

fn map_download_add_plugin_error(error: PluginError, context: &str) -> AppError {
    let message = plugin_error_message(&error, context);
    // A well-known code sent as its open string is that code.
    match &PluginErrorCode::from(error.code.as_str()) {
        PluginErrorCode::RateLimited
        | PluginErrorCode::UpstreamUnavailable
        | PluginErrorCode::Temporary => AppError::DownloadSubmitUnavailable(message),
        PluginErrorCode::Other(code) if RETRYABLE_ADD_CODES.contains(&code.as_str()) => {
            AppError::DownloadSubmitUnavailable(message)
        }
        PluginErrorCode::InvalidConfig
        | PluginErrorCode::AuthFailed
        | PluginErrorCode::Unsupported
        | PluginErrorCode::Permanent
        // Any other code, known or not, is a refusal and is not retried.
        | PluginErrorCode::Other(_) => AppError::DownloadSubmitRejected(message),
    }
}

fn parse_timestamp(raw: Option<String>) -> Option<DateTime<Utc>> {
    let value = raw?.trim().to_string();
    chrono::DateTime::parse_from_rfc3339(&value)
        .ok()
        .map(|value| value.with_timezone(&Utc))
        .or_else(|| {
            value
                .parse::<i64>()
                .ok()
                .and_then(|seconds| DateTime::<Utc>::from_timestamp(seconds, 0))
        })
}

/// Where a plugin finds the torrent or NZB of an add.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddBytesPlacement {
    /// In the request, as base64.
    InRequest,
    /// On the host, for a plugin that declares `host_held_payload`.
    Held,
}

/// The torrent or NZB of an add, in the one form its plugin takes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AddBytes {
    TorrentBase64(String),
    NzbBase64(String),
    HeldTorrent(ArtifactBytes),
    HeldNzb(ArtifactBytes),
}

impl AddBytes {
    fn torrent(bytes: &ArtifactBytes, placement: AddBytesPlacement) -> Self {
        match placement {
            AddBytesPlacement::InRequest => Self::TorrentBase64(BASE64.encode(bytes)),
            AddBytesPlacement::Held => Self::HeldTorrent(bytes.clone()),
        }
    }

    fn nzb(bytes: &ArtifactBytes, placement: AddBytesPlacement) -> Self {
        match placement {
            AddBytesPlacement::InRequest => Self::NzbBase64(BASE64.encode(bytes)),
            AddBytesPlacement::Held => Self::HeldNzb(bytes.clone()),
        }
    }

    fn input_kind(&self) -> DownloadInputKind {
        match self {
            Self::TorrentBase64(_) | Self::HeldTorrent(_) => DownloadInputKind::TorrentBytes,
            Self::NzbBase64(_) | Self::HeldNzb(_) => DownloadInputKind::Nzb,
        }
    }

    fn held(&self) -> Option<ArtifactBytes> {
        match self {
            Self::HeldTorrent(bytes) | Self::HeldNzb(bytes) => Some(bytes.clone()),
            Self::TorrentBase64(_) | Self::NzbBase64(_) => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ResolvedTorrentSource {
    download_url: Option<String>,
    magnet_uri: Option<String>,
    bytes: Option<AddBytes>,
    torrent_url: Option<String>,
    torrent_file_name: Option<String>,
    torrent_content_type: Option<String>,
    nzb_file_name: Option<String>,
    nzb_content_type: Option<String>,
}

fn map_source_kind(kind: DownloadSourceKind) -> DownloadInputKind {
    match kind {
        DownloadSourceKind::NzbFile => DownloadInputKind::Nzb,
        DownloadSourceKind::NzbUrl => DownloadInputKind::NzbUrl,
        DownloadSourceKind::TorrentFile => DownloadInputKind::TorrentFile,
        DownloadSourceKind::MagnetUri => DownloadInputKind::MagnetUri,
        DownloadSourceKind::HttpResource => DownloadInputKind::HttpResource,
    }
}

fn map_state(state: DownloadItemState) -> DownloadQueueState {
    match state {
        DownloadItemState::Queued => DownloadQueueState::Queued,
        DownloadItemState::Downloading => DownloadQueueState::Downloading,
        DownloadItemState::Verifying => DownloadQueueState::Verifying,
        DownloadItemState::Repairing => DownloadQueueState::Repairing,
        DownloadItemState::Extracting => DownloadQueueState::Extracting,
        DownloadItemState::Paused => DownloadQueueState::Paused,
        DownloadItemState::Completed | DownloadItemState::Seeding => DownloadQueueState::Completed,
        DownloadItemState::ImportPending => DownloadQueueState::ImportPending,
        // A plugin reports `Warning` for a condition the operator can still
        // fix, and says so explicitly to keep failed-download handling off the
        // download. Flattening it into `Failed` here would blocklist and remove
        // a grab that is only stuck.
        DownloadItemState::Warning => DownloadQueueState::Warning,
        DownloadItemState::Failed | DownloadItemState::Error => DownloadQueueState::Failed,
    }
}

fn attention_required(item: &PluginDownloadItem) -> bool {
    matches!(
        item.state,
        DownloadItemState::Failed | DownloadItemState::Error | DownloadItemState::Warning
    )
}

fn normalized_plugin_info_hash(raw: Option<&str>) -> Option<String> {
    scryer_application::normalize_torrent_info_hash(raw)
}

/// Carry the plugin's seeding observation through to the domain queue item.
///
/// Every field is copied verbatim, tri-state and all: `None` means the client
/// cannot answer and must never be flattened into `false` (which asserts a
/// limit nobody can see) or `true` (which invites a hit and run on a private
/// tracker). `None` is returned only when the plugin said nothing at all, so
/// "no observation" and "an observation full of unknowns" stay distinguishable
/// downstream.
fn seeding_snapshot_for_item(item: &PluginDownloadItem) -> Option<DownloadSeedingSnapshot> {
    let torrent = item.torrent.as_ref();
    let snapshot = DownloadSeedingSnapshot {
        can_remove: item.can_remove,
        can_move_files: item.can_move_files,
        seed_ratio: torrent.and_then(|torrent| torrent.seed_ratio),
        seed_time_seconds: torrent.and_then(|torrent| torrent.seed_time_seconds),
        is_private: torrent.and_then(|torrent| torrent.is_private),
        uploaded_bytes: torrent.and_then(|torrent| torrent.uploaded_bytes),
        completed_at: item
            .completed_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        torrent_gone: false,
        // Goals are policy, not client state: the queue projection joins them
        // from the resolution that was frozen on the submission row at grab.
        seed_goal_ratio: None,
        seed_goal_seconds: None,
        never_remove: false,
    };
    (!snapshot.is_empty()).then_some(snapshot)
}

/// The removal request to send for one item, with `remove_data` clamped to what
/// the plugin says it can do.
///
/// Automatic cleanup checks this capability first and checkpoints guarded host
/// payload deletion before asking an entry-only adapter to remove the job.
/// rTorrent, DownloadStation and aria2 require that host cleanup.
///
/// The caller's `remove_data` is a *policy* decision (see
/// `import::workflow::results::reconcile_terminal_download_cleanup`); this is
/// purely "can this client carry it out".
fn remove_control_request(
    descriptor: &PluginDescriptor,
    id: &str,
    is_history: bool,
    remove_data: bool,
) -> PluginDownloadClientControlRequest {
    let can_remove_with_data = descriptor
        .download_client()
        .is_some_and(|provider| provider.capabilities.remove_with_data);
    PluginDownloadClientControlRequest {
        action: DownloadControlAction::Remove,
        client_item_id: id.to_string(),
        remove_data: remove_data && can_remove_with_data,
        is_history,
    }
}

/// Every identifier a later listing might use to find this item again.
fn seeding_observation_keys(item: &PluginDownloadItem) -> Vec<String> {
    let mut keys = Vec::new();
    let mut push = |value: Option<String>| {
        if let Some(value) = value.map(|value| value.trim().to_string())
            && !value.is_empty()
            && !keys.contains(&value)
        {
            keys.push(value);
        }
    };
    push(normalized_plugin_info_hash(item.info_hash.as_deref()));
    push(
        item.torrent
            .as_ref()
            .and_then(|torrent| normalized_plugin_info_hash(torrent.info_hash_v1.as_deref())),
    );
    push(normalized_plugin_info_hash(Some(
        item.client_item_id.as_str(),
    )));
    push(Some(item.client_item_id.clone()));
    push(item.download_id.clone());
    keys
}

fn map_add_response_to_grab_result(
    response: PluginDownloadClientAddResponse,
    request: &DownloadClientAddRequest,
    client_type: &str,
) -> DownloadGrabResult {
    let client_item_id = response.client_item_id;
    let info_hash = normalized_plugin_info_hash(response.info_hash.as_deref()).or_else(|| {
        if matches!(
            request.source_kind,
            Some(DownloadSourceKind::TorrentFile | DownloadSourceKind::MagnetUri)
        ) {
            normalized_plugin_info_hash(Some(client_item_id.as_str()))
        } else {
            None
        }
    });

    DownloadGrabResult {
        download_id: None,
        job_id: client_item_id,
        client_id: None,
        client_type: client_type.to_string(),
        info_hash,
        seed_goals: None,
        grabbed_file_names: Vec::new(),
    }
}

fn map_queue_item(
    item: PluginDownloadItem,
    client_id: &str,
    client_name: &str,
    client_type: &str,
) -> DownloadQueueItem {
    let attention = attention_required(&item);
    let attention_reason = http_phase_message(item.http.as_ref(), item.message.clone());
    let info_hash = normalized_plugin_info_hash(item.info_hash.as_deref())
        .or_else(|| {
            item.torrent
                .as_ref()
                .and_then(|torrent| normalized_plugin_info_hash(torrent.info_hash_v1.as_deref()))
        })
        .or_else(|| normalized_plugin_info_hash(Some(item.client_item_id.as_str())));
    let observed_identity = scryer_application::observed_download_identity(
        scryer_application::ObservedDownloadIdentityInput {
            download_id: item.download_id.as_deref(),
            parameters: &[],
            info_hash_hint: info_hash.as_deref(),
        },
    );
    let seeding = seeding_snapshot_for_item(&item);
    let downloaded_bytes = downloaded_bytes_for_item(&item);
    DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        attention_reason_code: None,
        id: format!(
            "{client_type}:{}",
            info_hash
                .clone()
                .unwrap_or_else(|| item.client_item_id.clone())
        ),
        title_id: None,
        episode_id: None,
        title_name: item.title,
        facet: None,
        category: item
            .category
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        client_id: client_id.to_string(),
        client_name: client_name.to_string(),
        client_type: client_type.to_string(),
        state: map_state(item.state),
        progress_percent: item.progress_percent.unwrap_or(0),
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: item.total_size_bytes,
        downloaded_bytes,
        remaining_seconds: item.eta_seconds,
        queued_at: parse_timestamp(item.added_at).map(|added_at| added_at.to_rfc3339()),
        last_updated_at: None,
        attention_required: attention,
        attention_reason,
        download_client_item_id: item.client_item_id,
        download_id: observed_identity.download_id,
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
        seeding,
        attention_declared_extent: None,
        attention_source_fault: None,
    }
}

/// How much of the item the client says it has: all of a known size when
/// nothing is left, else the torrent's own count when it reports one, else
/// what its size and remainder leave. A negative figure is a client's way of
/// saying it does not know.
///
/// The torrent's own count is a running total. It passes the size when data is
/// fetched twice and stays below it when the data was already on disk, so it
/// says that nothing is left only when the client reports neither a remainder
/// nor a progress.
fn downloaded_bytes_for_item(item: &PluginDownloadItem) -> Option<i64> {
    let known = |value: Option<i64>| value.filter(|value| *value >= 0);
    let count = known(
        item.torrent
            .as_ref()
            .and_then(|torrent| torrent.downloaded_bytes),
    );
    if let Some(total) = known(item.total_size_bytes).filter(|total| *total > 0) {
        let nothing_left = match (known(item.remaining_size_bytes), item.progress_percent) {
            (Some(remaining), _) => remaining == 0,
            (None, Some(progress)) => progress >= 100,
            (None, None) => count.is_some_and(|count| count >= total),
        };
        if nothing_left {
            return Some(total);
        }
    }
    count.or_else(|| {
        let total = known(item.total_size_bytes)?;
        let remaining = known(item.remaining_size_bytes)?;
        Some(total.saturating_sub(remaining).max(0))
    })
}

/// The queue item message, with the HTTP download phase in front when the
/// client reports one. The phase is what an operator sees while a provider
/// page is being resolved or tracks are being muxed, so it must not be lost
/// behind an empty client message.
fn http_phase_message(
    http: Option<&scryer_plugin_sdk::PluginHttpItem>,
    message: Option<String>,
) -> Option<String> {
    let phase = http.and_then(|http| http.phase).map(|phase| match phase {
        scryer_plugin_sdk::HttpDownloadPhase::Resolving => "Resolving provider page",
        scryer_plugin_sdk::HttpDownloadPhase::Downloading => "Downloading",
        scryer_plugin_sdk::HttpDownloadPhase::Muxing => "Muxing tracks",
        scryer_plugin_sdk::HttpDownloadPhase::WritingSubtitles => "Writing subtitles",
    });
    let message = message
        .map(|message| message.trim().to_string())
        .filter(|message| !message.is_empty());
    match (phase, message) {
        (Some(phase), Some(message)) => Some(format!("{phase}: {message}")),
        (Some(phase), None) => Some(phase.to_string()),
        (None, message) => message,
    }
}

fn retain_queue_item(item: &PluginDownloadItem) -> bool {
    !matches!(
        item.state,
        DownloadItemState::Completed | DownloadItemState::Seeding
    )
}

fn map_completed_download(
    item: PluginCompletedDownload,
    client_id: &str,
    client_type: &str,
    reports_content_paths: bool,
) -> CompletedDownload {
    let content_paths = reported_content_paths(&item);
    let (dest_dir, content) = match content_paths.as_slice() {
        // A plugin that names content paths and has none for this download
        // gives the folder it was saved in, which others can share.
        [] if reports_content_paths => (item.dest_dir.clone(), DownloadContent::Shared),
        [] => (item.dest_dir.clone(), DownloadContent::Own),
        [content_path] => ((*content_path).to_string(), DownloadContent::Own),
        several => (
            item.dest_dir.clone(),
            paths_under(&item.dest_dir, several).map_or(DownloadContent::Shared, |paths| {
                DownloadContent::Files { paths }
            }),
        ),
    };
    let info_hash = normalized_plugin_info_hash(item.info_hash.as_deref())
        .or_else(|| normalized_plugin_info_hash(Some(item.client_item_id.as_str())));
    let observed_identity = scryer_application::observed_download_identity(
        scryer_application::ObservedDownloadIdentityInput {
            download_id: item.download_id.as_deref(),
            parameters: &item.parameters,
            info_hash_hint: info_hash.as_deref(),
        },
    );
    let mut completed = CompletedDownload {
        output_share: None,
        dest_dir_origin: scryer_domain::DestDirOrigin::Client,
        content,
        client_job_protocol: None,
        client_type: client_type.to_string(),
        client_id: client_id.to_string(),
        download_client_item_id: item.client_item_id,
        download_id: observed_identity.download_id,
        name: item.name,
        release_name: item.release_name,
        dest_dir,
        category: item.category,
        size_bytes: item.size_bytes,
        completed_at: parse_timestamp(item.completed_at),
        parameters: item.parameters,
        posted_file_names: Vec::new(),
        subtitle_paths: item
            .subtitle_paths
            .into_iter()
            .map(|path| path.trim().to_string())
            .filter(|path| !path.is_empty())
            .collect(),
    };
    if completed.content != DownloadContent::Own && completed.folder_has_its_name() {
        completed.content = DownloadContent::Own;
    }
    completed
}

/// The paths a plugin names as a completed download's content.
fn reported_content_paths(item: &PluginCompletedDownload) -> Vec<&str> {
    item.content_paths
        .iter()
        .map(|path| path.trim())
        .filter(|path| !path.is_empty())
        .collect()
}

/// `paths` relative to `folder`, or `None` when one lies elsewhere.
fn paths_under(folder: &str, paths: &[&str]) -> Option<Vec<String>> {
    let spelled = |path: &str| path.replace('\\', "/");
    let folder = spelled(folder.trim());
    let folder = folder.trim_end_matches('/');
    paths
        .iter()
        .map(|path| {
            spelled(path)
                .strip_prefix(folder)?
                .strip_prefix('/')
                .map(str::to_string)
        })
        .collect()
}

/// The first `limit` rows, in order, without the capacity of the rest.
fn first_rows<T>(mut rows: Vec<T>, limit: usize) -> Vec<T> {
    rows.truncate(limit);
    rows.shrink_to_fit();
    rows
}

/// Rows `offset..offset + limit`, in order, in a vector of their own size; the
/// rest are dropped with `rows`.
fn page_rows<T>(mut rows: Vec<T>, offset: usize, limit: usize) -> Vec<T> {
    let start = offset.min(rows.len());
    let end = start.saturating_add(limit).min(rows.len());
    rows.drain(start..end).collect()
}

fn map_history_item_from_completed(
    mut item: PluginCompletedDownload,
    client_id: &str,
    client_name: &str,
    client_type: &str,
) -> DownloadQueueItem {
    let title_name = std::mem::take(&mut item.name);
    let completed_at = item.completed_at.take();
    history_item_from_completed(
        &item,
        title_name,
        completed_at,
        client_id,
        client_name,
        client_type,
    )
}

/// The history row of a completed download, given its name and completion
/// time already owned.
fn history_item_from_completed(
    item: &PluginCompletedDownload,
    title_name: String,
    completed_at: Option<String>,
    client_id: &str,
    client_name: &str,
    client_type: &str,
) -> DownloadQueueItem {
    let info_hash = normalized_plugin_info_hash(item.info_hash.as_deref())
        .or_else(|| normalized_plugin_info_hash(Some(item.client_item_id.as_str())));
    let observed_identity = scryer_application::observed_download_identity(
        scryer_application::ObservedDownloadIdentityInput {
            download_id: item.download_id.as_deref(),
            parameters: &item.parameters,
            info_hash_hint: info_hash.as_deref(),
        },
    );
    let download_client_item_id = info_hash.unwrap_or_else(|| item.client_item_id.clone());
    DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: None,
        attention_reason_code: None,
        id: format!("{client_type}:{download_client_item_id}"),
        title_id: None,
        episode_id: None,
        title_name,
        facet: None,
        category: item
            .category
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        client_id: client_id.to_string(),
        client_name: client_name.to_string(),
        client_type: client_type.to_string(),
        state: DownloadQueueState::Completed,
        progress_percent: 100,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: item.size_bytes,
        downloaded_bytes: item.size_bytes,
        remaining_seconds: Some(0),
        queued_at: None,
        last_updated_at: completed_at,
        attention_required: false,
        attention_reason: None,
        download_client_item_id,
        download_id: observed_identity.download_id,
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
        // A completed-download envelope carries no seeding fields; the
        // adapter stamps the last queue observation on afterwards.
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }
}

fn build_isolation_entries(value: Option<&str>) -> Vec<PluginDownloadIsolation> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Vec::new();
    };

    [
        DownloadIsolationMode::Category,
        DownloadIsolationMode::Tag,
        DownloadIsolationMode::Label,
        DownloadIsolationMode::View,
    ]
    .into_iter()
    .map(|mode| PluginDownloadIsolation {
        mode,
        value: value.to_string(),
    })
    .collect()
}

fn queue_placement(queue_priority: Option<&str>) -> Option<PluginTorrentQueuePlacement> {
    match queue_priority
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
        .as_deref()
    {
        Some("first") | Some("top") | Some("high") => Some(PluginTorrentQueuePlacement::First),
        Some("last") | Some("bottom") | Some("low") => Some(PluginTorrentQueuePlacement::Last),
        _ => None,
    }
}

fn derive_torrent_file_name(request: &DownloadClientAddRequest) -> Option<String> {
    request
        .source_title_without_password()
        .or_else(|| request.release_title_without_password())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn derive_nzb_file_name(request: &DownloadClientAddRequest) -> Option<String> {
    derive_torrent_file_name(request).map(|value| {
        if value.to_ascii_lowercase().ends_with(".nzb") {
            value
        } else {
            format!("{value}.nzb")
        }
    })
}

/// The most a staged NZB may inflate to when its record carries no size: what
/// staging itself accepts for one NZB.
const UNSIZED_STAGED_NZB_MAX_BYTES: u64 = 32 * 1024 * 1024;

/// The staged NZB, in the form the plugin takes.
async fn load_staged_nzb(
    staged_nzb: &StagedNzbRef,
    placement: AddBytesPlacement,
) -> AppResult<AddBytes> {
    let file = Disk::process()
        .open(&staged_nzb.compressed_path, Open::read())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open staged nzb artifact: {error}"))
        })?
        .into_std()
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open staged nzb artifact: {error}"))
        })?;
    let staged_nzb = staged_nzb.clone();
    tokio::task::spawn_blocking(move || read_staged_nzb(file, &staged_nzb, placement))
        .await
        .map_err(|error| {
            AppError::Repository(format!("staged nzb decompression did not finish: {error}"))
        })?
}

/// Inflate a staged NZB straight into the form the plugin takes. The
/// compressed file is never held whole, nor is the plain NZB beside its base64.
fn read_staged_nzb(
    compressed: impl Read,
    staged_nzb: &StagedNzbRef,
    placement: AddBytesPlacement,
) -> AppResult<AddBytes> {
    // Room for the recorded size, which is a real file's; never for more than
    // staging accepts, whatever the record says.
    let reserved =
        usize::try_from(staged_nzb.raw_size_bytes.min(UNSIZED_STAGED_NZB_MAX_BYTES)).unwrap_or(0);
    match placement {
        AddBytesPlacement::InRequest => {
            let mut encoded = String::with_capacity(BASE64.encoded_len(reserved).unwrap_or(0));
            inflate_staged_nzb(compressed, staged_nzb, |piece| {
                BASE64.encode_onto(piece, &mut encoded);
            })?;
            Ok(AddBytes::NzbBase64(encoded))
        }
        AddBytesPlacement::Held => {
            let mut plain = Vec::with_capacity(reserved);
            inflate_staged_nzb(compressed, staged_nzb, |piece| {
                plain.extend_from_slice(piece);
            })?;
            Ok(AddBytes::HeldNzb(plain.into()))
        }
    }
}

/// Hand `take` the staged NZB piece by piece. Every piece but the last is a
/// multiple of three bytes long, so each can be encoded on its own. Inflating
/// stops one byte past the size staging recorded.
fn inflate_staged_nzb(
    compressed: impl Read,
    staged_nzb: &StagedNzbRef,
    mut take: impl FnMut(&[u8]),
) -> AppResult<()> {
    const PIECE_BYTES: usize = 48 * 1024;

    let decompression_failed = |error: std::io::Error| {
        AppError::Repository(format!(
            "failed to decompress staged nzb artifact {}: {error}",
            staged_nzb.compressed_path.display()
        ))
    };
    let recorded = (staged_nzb.raw_size_bytes > 0).then_some(staged_nzb.raw_size_bytes);
    let limit = recorded.unwrap_or(UNSIZED_STAGED_NZB_MAX_BYTES);
    let mut inflated = zstd::stream::read::Decoder::new(compressed)
        .map_err(decompression_failed)?
        .take(limit.saturating_add(1));

    let mut piece = Vec::with_capacity(PIECE_BYTES);
    let mut total = 0u64;
    loop {
        piece.clear();
        let read = inflated
            .by_ref()
            .take(PIECE_BYTES as u64)
            .read_to_end(&mut piece)
            .map_err(decompression_failed)?;
        if read == 0 {
            break;
        }
        total = total.saturating_add(read as u64);
        if total > limit {
            return Err(AppError::Repository(format!(
                "staged nzb artifact {} decompresses to more than {limit} bytes",
                staged_nzb.id
            )));
        }
        take(&piece);
    }
    if let Some(expected) = recorded
        && total != expected
    {
        return Err(AppError::Repository(format!(
            "staged nzb artifact {} decompressed to {total} bytes, expected {expected}",
            staged_nzb.id
        )));
    }
    Ok(())
}

fn select_plugin_input_kind(
    source_kind: DownloadSourceKind,
    resolved: &ResolvedTorrentSource,
) -> DownloadInputKind {
    let carried = resolved.bytes.as_ref().map(AddBytes::input_kind);
    if carried == Some(DownloadInputKind::Nzb) {
        DownloadInputKind::Nzb
    } else if resolved.magnet_uri.is_some() {
        DownloadInputKind::MagnetUri
    } else if let Some(kind) = carried {
        kind
    } else if resolved.torrent_url.is_some() {
        DownloadInputKind::TorrentUrl
    } else {
        map_source_kind(source_kind)
    }
}

fn resolved_artifact_kind(artifact: &ResolvedDownloadArtifact) -> DownloadSourceKind {
    match artifact {
        ResolvedDownloadArtifact::Nzb { .. } => DownloadSourceKind::NzbFile,
        ResolvedDownloadArtifact::Magnet { .. } => DownloadSourceKind::MagnetUri,
        ResolvedDownloadArtifact::TorrentFile { .. } => DownloadSourceKind::TorrentFile,
    }
}

fn resolved_artifact_source(
    artifact: &ResolvedDownloadArtifact,
    placement: AddBytesPlacement,
) -> ResolvedTorrentSource {
    match artifact {
        ResolvedDownloadArtifact::Nzb {
            bytes,
            file_name,
            content_type,
            ..
        } => ResolvedTorrentSource {
            bytes: Some(AddBytes::nzb(bytes, placement)),
            nzb_file_name: file_name.clone(),
            nzb_content_type: content_type
                .clone()
                .or_else(|| Some("application/x-nzb".to_string())),
            ..ResolvedTorrentSource::default()
        },
        ResolvedDownloadArtifact::Magnet {
            uri,
            info_hash_hint: _,
        } => ResolvedTorrentSource {
            magnet_uri: Some(uri.clone()),
            ..ResolvedTorrentSource::default()
        },
        ResolvedDownloadArtifact::TorrentFile {
            bytes,
            file_name,
            content_type,
            info_hash_hint: _,
        } => ResolvedTorrentSource {
            bytes: Some(AddBytes::torrent(bytes, placement)),
            torrent_file_name: file_name.clone(),
            torrent_content_type: content_type
                .clone()
                .or_else(|| Some("application/x-bittorrent".to_string())),
            ..ResolvedTorrentSource::default()
        },
    }
}

/// What the plugin is handed for this grab. The payload is taken once, and
/// a staged NZB stands in for resolved NZB bytes rather than joining them.
async fn plugin_add_source(
    request: &DownloadClientAddRequest,
    placement: AddBytesPlacement,
) -> AppResult<(DownloadSourceKind, ResolvedTorrentSource)> {
    let source_hint = request.source_hint.as_deref();
    let artifact = request.resolved_download_artifact.as_ref();
    let source_kind = artifact
        .map(resolved_artifact_kind)
        .or(request.source_kind)
        .or_else(|| DownloadSourceKind::infer_from_hint(source_hint))
        .unwrap_or(DownloadSourceKind::TorrentFile);
    let staged_nzb = request.staged_nzb.as_ref().filter(|_| {
        matches!(
            source_kind,
            DownloadSourceKind::NzbFile | DownloadSourceKind::NzbUrl
        )
    });

    let mut source = match (staged_nzb, artifact) {
        (None, Some(artifact)) => resolved_artifact_source(artifact, placement),
        (Some(_), Some(_)) => ResolvedTorrentSource::default(),
        // Nothing was resolved: the client is told where the release is.
        (_, None) => ResolvedTorrentSource {
            download_url: request.source_hint.clone(),
            torrent_url: request.source_hint.clone().filter(|url| {
                matches!(source_kind, DownloadSourceKind::TorrentFile)
                    && (url.starts_with("http://") || url.starts_with("https://"))
            }),
            ..ResolvedTorrentSource::default()
        },
    };
    if let Some(staged_nzb) = staged_nzb {
        source.bytes = Some(load_staged_nzb(staged_nzb, placement).await?);
        source.nzb_file_name = derive_nzb_file_name(request);
        source.nzb_content_type = Some("application/x-nzb".to_string());
    }
    if source.magnet_uri.is_none() {
        source.magnet_uri = source_hint
            .filter(|hint| hint.starts_with("magnet:"))
            .map(str::to_string);
    }
    Ok((source_kind, source))
}

fn build_plugin_add_request(
    request: &DownloadClientAddRequest,
    source_kind: DownloadSourceKind,
    resolved: ResolvedTorrentSource,
) -> PluginDownloadClientAddRequest {
    let (info_hash_v1, info_hash_v2) = normalize_info_hash_pair(&PluginDownloadRelease {
        info_hash_hint: request.info_hash_hint.clone(),
        info_hash_v1: request.info_hash_hint.clone(),
        info_hash_v2: request.info_hash_hint.clone(),
        ..PluginDownloadRelease::default()
    });
    let kind = select_plugin_input_kind(source_kind, &resolved);
    let carries_torrent =
        resolved.bytes.as_ref().map(AddBytes::input_kind) == Some(DownloadInputKind::TorrentBytes);
    let source_preference = [
        (resolved.magnet_uri.is_some(), DownloadInputKind::MagnetUri),
        (carries_torrent, DownloadInputKind::TorrentBytes),
        (
            resolved.torrent_url.is_some(),
            DownloadInputKind::TorrentUrl,
        ),
        (
            matches!(source_kind, DownloadSourceKind::TorrentFile)
                && (carries_torrent
                    || resolved.torrent_url.is_some()
                    || resolved.download_url.is_some()),
            DownloadInputKind::TorrentFile,
        ),
    ]
    .into_iter()
    .filter_map(|(enabled, kind)| enabled.then_some(kind))
    .collect::<Vec<_>>();
    let isolation = build_isolation_entries(request.category.as_deref());
    // Bytes held on the host are named by `kind` alone.
    let (torrent_bytes_base64, nzb_bytes_base64) = match resolved.bytes {
        Some(AddBytes::TorrentBase64(encoded)) => (Some(encoded), None),
        Some(AddBytes::NzbBase64(encoded)) => (None, Some(encoded)),
        Some(AddBytes::HeldTorrent(_) | AddBytes::HeldNzb(_)) | None => (None, None),
    };

    PluginDownloadClientAddRequest {
        source: PluginDownloadSource {
            kind,
            download_url: resolved.download_url,
            magnet_uri: resolved.magnet_uri,
            torrent_bytes_base64,
            torrent_url: resolved.torrent_url,
            torrent_file_name: resolved
                .torrent_file_name
                .or_else(|| derive_torrent_file_name(request)),
            torrent_content_type: resolved.torrent_content_type,
            nzb_bytes_base64,
            nzb_file_name: resolved.nzb_file_name,
            nzb_content_type: resolved.nzb_content_type,
            source_title: request.source_title_without_password(),
            http: request.http.clone(),
            source_password: request.password_candidates().first().map(str::to_string),
            password_candidates: request.password_candidates().iter().cloned().collect(),
        },
        release: PluginDownloadRelease {
            download_id: request.download_id.map(|id| id.to_wire()),
            release_title: request
                .release_title_without_password()
                .or_else(|| request.source_title_without_password()),
            import_purpose: Some(request.purpose.as_str().to_string()),
            is_recent: request.is_recent,
            season_pack: request.season_pack,
            indexer_name: request.indexer_name.clone(),
            info_hash_hint: request.info_hash_hint.clone(),
            info_hash_v1,
            info_hash_v2,
            seed_goal_ratio: request.seed_goal_ratio,
            seed_goal_seconds: request.seed_goal_seconds,
        },
        title: PluginDownloadTitle {
            title_id: Some(request.title.id.clone()),
            title_name: request.title.name.clone(),
            media_facet: request.title.facet.as_str().to_string(),
            title_slug: request.title.slug.clone(),
            year: request.title.year,
            language: request.title.language.clone(),
            network: request.title.network.clone(),
            // The title's labels; its settings are not membership.
            tags: request.title.tags.clone(),
        },
        routing: PluginDownloadRouting {
            isolation_value: request.category.clone(),
            isolation: isolation.clone(),
            post_import_isolation: isolation,
            queue_priority: request.queue_priority.clone(),
            download_directory: request.download_directory.clone(),
        },
        torrent: matches!(
            source_kind,
            DownloadSourceKind::TorrentFile | DownloadSourceKind::MagnetUri
        )
        .then_some(PluginTorrentOptions {
            source_preference,
            seed_goal_ratio: request.seed_goal_ratio,
            seed_goal_seconds: request.seed_goal_seconds,
            initial_state: None,
            queue_placement: queue_placement(request.queue_priority.as_deref()),
            priority_hint: request.queue_priority.clone(),
            sequential_download: None,
            first_last_piece_priority: None,
            content_layout: None,
            skip_checking: None,
            auto_management: None,
            force_start: None,
            safe_seeding: None,
            anonymity_hops: None,
            selected_file_indices: Vec::new(),
        }),
    }
}

#[async_trait]
impl DownloadClient for WasmDownloadClient {
    fn supports_native_data_removal(&self) -> bool {
        self.descriptor
            .download_client()
            .is_some_and(|provider| provider.capabilities.remove_with_data)
    }

    async fn observe_download(
        &self,
        locator: &ClientJobLocator,
        history_offset: usize,
    ) -> AppResult<DownloadClientObservation> {
        if locator.client_id.as_deref() != Some(self.client_id.as_str())
            || !locator
                .client_type
                .eq_ignore_ascii_case(self.descriptor.provider_type())
        {
            return Ok(DownloadClientObservation::Unknown {
                reason: "client binding does not match this plugin instance".into(),
                next_history_offset: history_offset,
            });
        }
        let matches = |item: &DownloadQueueItem| item.download_client_item_id == locator.item_id;
        if let Some(item) = self.list_queue().await?.into_iter().find(&matches) {
            return Ok(DownloadClientObservation::Present(Box::new(item)));
        }
        // These clients enumerate their full retained torrent set, including
        // completed torrents, without a recent-history window. The host's
        // queue projection filters completed rows, so history must also pass.
        let complete_listing = matches!(
            self.descriptor.provider_type(),
            "qbittorrent" | "transmission" | "rtorrent"
        );
        let history = self.list_history().await?;
        if let Some(item) = history.into_iter().find(matches) {
            return Ok(DownloadClientObservation::Present(Box::new(item)));
        }
        Ok(plugin_missing_observation(complete_listing))
    }

    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        let placement = if self.descriptor.host_held_payload() {
            AddBytesPlacement::Held
        } else {
            AddBytesPlacement::InRequest
        };
        let (source_kind, source) = plugin_add_source(request, placement).await?;
        let payload = source.bytes.as_ref().and_then(AddBytes::held);
        let plugin_request = build_plugin_add_request(request, source_kind, source);

        let size_refusal = RequestSizeRefusal::default();
        let host_services = self
            .runtime
            .host_services
            .noting_size_refusal(&size_refusal);
        let added = self
            .invoke_on(
                &host_services,
                PluginDownloadClientCommand::Add(plugin_request),
                "add",
                payload,
            )
            .await
            .and_then(|result| match result {
                PluginDownloadClientCommandResult::Add(result) => {
                    decode_download_add_result(result, "download add")
                }
                _ => Err(AppError::Repository(
                    "download-client command returned the wrong result for add".to_string(),
                )),
            });
        // The host refused the request itself, so the add failed for its size
        // whatever the plugin calls it.
        let response = added.map_err(|error| match size_refusal.refused() {
            Some(refused) => {
                tracing::debug!(
                    client_id = %self.client_id,
                    error = %error,
                    "download client add failed after its request was refused for its size"
                );
                DownloadSubmitRefusal::payload_too_large_for_client(
                    &self.client_name,
                    refused.request_bytes,
                    refused.limit_bytes,
                )
            }
            None => error,
        })?;
        Ok(map_add_response_to_grab_result(
            response,
            request,
            self.descriptor.provider_type(),
        ))
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        let result = self
            .invoke_command(PluginDownloadClientCommand::ListQueue, "list_queue")
            .await?;
        let PluginDownloadClientCommandResult::ListQueue(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for list_queue".to_string(),
            ));
        };
        let mut items: Vec<PluginDownloadItem> =
            decode_command_result(result, "download list_queue")?;
        apply_seeding_trust_floor(&self.descriptor, &mut items);
        self.seeding_observations.record(&items);

        Ok(items
            .into_iter()
            .filter(retain_queue_item)
            .map(|item| {
                map_queue_item(
                    item,
                    &self.client_id,
                    &self.client_name,
                    self.descriptor.provider_type(),
                )
            })
            .collect())
    }

    async fn list_queue_with_feedback_scope(
        &self,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if feedback_scope_is_empty(scope) || !self.supports_category_scoped_feedback() {
            return self.list_queue().await;
        }
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::ListQueueScoped(PluginDownloadScopedListRequest {
                    scope: Self::plugin_feedback_scope(scope),
                }),
                "list_queue_scoped",
            )
            .await?;
        let PluginDownloadClientCommandResult::ListQueueScoped(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for list_queue_scoped"
                    .to_string(),
            ));
        };
        let mut items = decode_scoped_command_result(
            result,
            "download list_queue_scoped",
            &self.client_id,
            self.descriptor.provider_type(),
        )?;
        apply_seeding_trust_floor(&self.descriptor, &mut items);
        self.seeding_observations.record(&items);
        Ok(items
            .into_iter()
            .filter(retain_queue_item)
            .map(|item| {
                map_queue_item(
                    item,
                    &self.client_id,
                    &self.client_name,
                    self.descriptor.provider_type(),
                )
            })
            .collect())
    }

    async fn list_queue_for_title_with_feedback_scope(
        &self,
        _title_id: &str,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_queue_with_feedback_scope(scope).await
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        let items = self.history_completed_items(None).await?;
        Ok(self.history_items_from_completed(items))
    }

    async fn list_history_with_feedback_scope(
        &self,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let items = self.history_completed_items(Some(scope)).await?;
        Ok(self.history_items_from_completed(items))
    }

    /// One plugin list command serving both projections of the tick.
    ///
    /// A plugin's history command already answers with completed-download rows
    /// — the history view is a projection of the same payload — so the tick no
    /// longer needs a separate `ListRecentCompleted`. For qBittorrent that is
    /// one `/torrents/info` fetch instead of two (and instead of up to four,
    /// counting the recent-completed filter cascade).
    async fn list_recent_activity_with_completed_with_feedback_scope(
        &self,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<(Vec<DownloadQueueItem>, Option<Vec<CompletedDownload>>)> {
        if limit == 0 {
            return Ok((Vec::new(), Some(Vec::new())));
        }
        // Both projections keep the plugin's first `limit` rows.
        let items = first_rows(self.history_completed_items(Some(scope)).await?, limit);
        let activity = self.history_items_from_completed_rows(&items);
        let completed = items
            .into_iter()
            .map(|item| self.completed_download(item))
            .collect::<Vec<_>>();
        Ok((activity, Some(completed)))
    }

    async fn list_history_page_with_feedback_scope(
        &self,
        offset: usize,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let page = page_rows(
            self.history_completed_items(Some(scope)).await?,
            offset,
            limit,
        );
        Ok(self.history_items_from_completed(page))
    }

    async fn list_recent_activity_with_feedback_scope(
        &self,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_history_page_with_feedback_scope(0, limit, scope)
            .await
    }

    async fn list_recent_activity_for_title_with_feedback_scope(
        &self,
        _title_id: &str,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_recent_activity_with_feedback_scope(limit, scope)
            .await
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        let result = self
            .invoke_command(PluginDownloadClientCommand::ListCompleted, "list_completed")
            .await?;
        let PluginDownloadClientCommandResult::ListCompleted(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for list_completed".to_string(),
            ));
        };
        Ok(decode_command_result(result, "download list_completed")?
            .into_iter()
            .map(|item| self.completed_download(item))
            .collect())
    }

    async fn list_completed_downloads_with_feedback_scope(
        &self,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<CompletedDownload>> {
        if feedback_scope_is_empty(scope) || !self.supports_category_scoped_feedback() {
            return self.list_completed_downloads().await;
        }
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::ListCompletedScoped(PluginDownloadScopedListRequest {
                    scope: Self::plugin_feedback_scope(scope),
                }),
                "list_completed_scoped",
            )
            .await?;
        let PluginDownloadClientCommandResult::ListCompletedScoped(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for list_completed_scoped"
                    .to_string(),
            ));
        };
        Ok(decode_scoped_command_result(
            result,
            "download list_completed_scoped",
            &self.client_id,
            self.descriptor.provider_type(),
        )?
        .into_iter()
        .map(|item| self.completed_download(item))
        .collect())
    }

    async fn get_completed_download_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        let download_client_item_id = download_client_item_id.trim();
        if client_id.trim() != self.client_id
            || !client_type.eq_ignore_ascii_case(self.descriptor.provider_type())
        {
            return Ok(None);
        }
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::GetCompleted(PluginDownloadGetCompletedRequest {
                    client_item_id: download_client_item_id.to_string(),
                }),
                "get_completed",
            )
            .await?;
        let PluginDownloadClientCommandResult::GetCompleted(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for get_completed".to_string(),
            ));
        };
        let completed = decode_command_result(result, "download get_completed")?;
        let Some(completed) = completed else {
            return Ok(None);
        };
        if completed.client_item_id != download_client_item_id {
            return Err(AppError::Repository(format!(
                "download-client command returned completed item '{}' for requested item '{}'",
                completed.client_item_id, download_client_item_id
            )));
        }
        Ok(Some(self.completed_download(completed)))
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<CompletedDownload>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let result = self
            .invoke_command(
                PluginDownloadClientCommand::ListRecentCompleted(
                    PluginDownloadListRecentCompletedRequest { limit },
                ),
                "list_recent_completed",
            )
            .await?;
        let PluginDownloadClientCommandResult::ListRecentCompleted(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for list_recent_completed"
                    .to_string(),
            ));
        };
        Ok(
            decode_command_result(result, "download list_recent_completed")?
                .into_iter()
                .map(|item| self.completed_download(item))
                .collect(),
        )
    }

    async fn list_recent_completed_downloads_with_feedback_scope(
        &self,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<CompletedDownload>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        if feedback_scope_is_empty(scope) || !self.supports_category_scoped_feedback() {
            return self.list_recent_completed_downloads(limit).await;
        }
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::ListRecentCompletedScoped(
                    PluginDownloadScopedRecentCompletedRequest {
                        limit,
                        scope: Self::plugin_feedback_scope(scope),
                    },
                ),
                "list_recent_completed_scoped",
            )
            .await?;
        let PluginDownloadClientCommandResult::ListRecentCompletedScoped(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for list_recent_completed_scoped"
                    .to_string(),
            ));
        };
        Ok(decode_scoped_command_result(
            result,
            "download list_recent_completed_scoped",
            &self.client_id,
            self.descriptor.provider_type(),
        )?
        .into_iter()
        .map(|item| self.completed_download(item))
        .collect())
    }

    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        let request = PluginDownloadClientControlRequest {
            action: DownloadControlAction::Pause,
            client_item_id: id.to_string(),
            remove_data: false,
            is_history: false,
        };
        let result = self
            .invoke_command(PluginDownloadClientCommand::Control(request), "control")
            .await?;
        let PluginDownloadClientCommandResult::Control(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for control".to_string(),
            ));
        };
        decode_command_result(result, "download control")
    }

    async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
        let request = PluginDownloadClientControlRequest {
            action: DownloadControlAction::Resume,
            client_item_id: id.to_string(),
            remove_data: false,
            is_history: false,
        };
        let result = self
            .invoke_command(PluginDownloadClientCommand::Control(request), "control")
            .await?;
        let PluginDownloadClientCommandResult::Control(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for control".to_string(),
            ));
        };
        decode_command_result(result, "download control")
    }

    /// Remove the item, asking for its data only if the client can actually
    /// delete it.
    ///
    /// See `remove_control_request`: a plugin that declares
    /// `remove_with_data: false` is sent an entry-only removal rather than a
    /// request it would refuse.
    async fn delete_queue_item(
        &self,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        let request = remove_control_request(&self.descriptor, id, is_history, remove_data);
        if remove_data && !request.remove_data {
            debug!(
                provider = %self.descriptor.id,
                client_id = %self.client_id,
                client_item_id = id,
                "download client cannot delete downloaded data; removing the entry only and leaving the payload in place"
            );
        }
        let result = self
            .invoke_command(PluginDownloadClientCommand::Control(request), "control")
            .await?;
        let PluginDownloadClientCommandResult::Control(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for control".to_string(),
            ));
        };
        decode_command_result(result, "download control")
    }

    async fn mark_imported(&self, request: &DownloadClientMarkImportedRequest) -> AppResult<()> {
        let command_request = PluginDownloadClientMarkImportedRequest {
            client_item_id: request.client_item_id.clone(),
            info_hash: request.info_hash.clone(),
            title_id: request.title_id.clone(),
            title_name: request.title_name.clone(),
            category: request.category.clone(),
            post_import_isolation: build_isolation_entries(request.category.as_deref()),
            imported_path: request.imported_path.clone(),
            download_path: request.download_path.clone(),
        };
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::MarkImported(command_request),
                "mark_imported",
            )
            .await?;
        let PluginDownloadClientCommandResult::MarkImported(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for mark_imported".to_string(),
            ));
        };
        decode_command_result(result, "download mark_imported")
    }

    async fn mark_imported_non_destructive(
        &self,
        request: &DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        let supported = self
            .descriptor
            .download_client()
            .is_some_and(|provider| provider.capabilities.mark_imported_non_destructive);
        if !supported {
            info!(
                plugin_id = %self.descriptor.id,
                client_id = %self.client_id,
                client_name = %self.client_name,
                client_item_id = %request.client_item_id,
                "skipping non-destructive import mark because the plugin does not advertise the capability"
            );
            return Ok(());
        }

        let command_request = PluginDownloadClientMarkImportedRequest {
            client_item_id: request.client_item_id.clone(),
            info_hash: request.info_hash.clone(),
            title_id: request.title_id.clone(),
            title_name: request.title_name.clone(),
            category: request.category.clone(),
            post_import_isolation: build_isolation_entries(request.category.as_deref()),
            imported_path: request.imported_path.clone(),
            download_path: request.download_path.clone(),
        };
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::MarkImportedNonDestructive(command_request),
                "mark_imported_non_destructive",
            )
            .await?;
        let PluginDownloadClientCommandResult::MarkImportedNonDestructive(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for non-destructive import mark"
                    .to_string(),
            ));
        };
        decode_command_result(result, "download mark_imported_non_destructive")?;
        info!(
            plugin_id = %self.descriptor.id,
            client_id = %self.client_id,
            client_name = %self.client_name,
            client_item_id = %request.client_item_id,
            "marked imported download in client non-destructively"
        );
        Ok(())
    }

    async fn get_client_status(&self) -> AppResult<DownloadClientStatus> {
        let result = self
            .invoke_command(PluginDownloadClientCommand::Status, "status")
            .await?;
        let PluginDownloadClientCommandResult::Status(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for status".to_string(),
            ));
        };
        let status = decode_command_result(result, "download status")?;
        Ok(DownloadClientStatus {
            version: status.version,
            is_localhost: status.is_localhost,
            remote_output_roots: status.remote_output_roots,
            removes_completed_downloads: status.removes_completed_downloads,
            sorting_mode: status.sorting_mode,
            warnings: status.warnings,
        })
    }

    async fn test_connection(&self) -> AppResult<String> {
        let result = self
            .invoke_command(
                PluginDownloadClientCommand::TestConnection,
                "test_connection",
            )
            .await?;
        let PluginDownloadClientCommandResult::TestConnection(result) = result else {
            return Err(AppError::Repository(
                "download-client command returned the wrong result for test_connection".to_string(),
            ));
        };
        decode_test_connection_result(result)
    }
}

#[cfg(test)]
#[path = "download_client_payload_tests.rs"]
mod payload_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use scryer_plugin_sdk::PluginTorrentItem;
    use std::assert_matches;

    #[test]
    fn parse_timestamp_accepts_rfc3339_and_unix_seconds() {
        let expected = DateTime::<Utc>::from_timestamp(1_700_000_000, 0).unwrap();
        assert_eq!(
            parse_timestamp(Some("2023-11-14T22:13:20Z".to_string())),
            Some(expected)
        );
        assert_eq!(
            parse_timestamp(Some(" 1700000000 ".to_string())),
            Some(expected)
        );
        assert_eq!(parse_timestamp(Some("not-a-time".to_string())), None);
    }

    fn queue_filter_item(state: DownloadItemState) -> PluginDownloadItem {
        PluginDownloadItem {
            client_item_id: format!("{state:?}"),
            download_id: None,
            info_hash: None,
            title: format!("{state:?}"),
            state,
            message: None,
            category: None,
            remote_output_path: None,
            torrent: None,
            total_size_bytes: None,
            remaining_size_bytes: None,
            eta_seconds: None,
            progress_percent: None,
            can_move_files: None,
            can_remove: None,
            removed: None,
            raw_state: None,
            completed_at: None,
            added_at: None,
            http: None,
        }
    }

    #[test]
    fn partial_scoped_response_is_not_reported_as_complete() {
        let item = queue_filter_item(DownloadItemState::Downloading);
        let items = decode_scoped_command_result(
            PluginResult::Ok(PluginDownloadScopedListResponse {
                items: vec![item.clone()],
                failures: vec![scryer_plugin_sdk::PluginDownloadScopeFailure {
                    category: "TV / Anime".to_string(),
                    error: PluginError {
                        details: None,
                        code: PluginErrorCode::UpstreamUnavailable,
                        public_message: "category request timed out".to_string(),
                        debug_message: None,
                        retry_after_seconds: None,
                    },
                }],
            }),
            "scoped test",
            "qbit",
            "qbittorrent",
        )
        .expect_err("a failed category must not be reported as a complete snapshot");

        assert!(items.to_string().contains("TV / Anime"));
    }

    #[test]
    fn empty_feedback_scope_uses_the_unfiltered_poll_path() {
        assert!(feedback_scope_is_empty(&DownloadClientFeedbackScope {
            categories: Vec::new(),
        }));
        assert!(!feedback_scope_is_empty(&DownloadClientFeedbackScope {
            categories: vec!["series".to_string()],
        }));
    }

    #[test]
    fn a_blank_scope_entry_forces_the_unfiltered_poll_path() {
        // The blank entry is the "a live download carries a category this
        // instance cannot name" marker. Narrowing the read would hide that
        // download from the poller, so the whole list is read instead — the
        // same rule the SABnzbd adapter applies to `category=`.
        assert!(feedback_scope_is_empty(&DownloadClientFeedbackScope {
            categories: vec![String::new(), "series".to_string()],
        }));
        assert!(feedback_scope_is_empty(&DownloadClientFeedbackScope {
            categories: vec!["   ".to_string()],
        }));
    }

    #[test]
    fn queue_filter_retains_failed_and_error_items_only_as_terminal_observations() {
        assert!(retain_queue_item(&queue_filter_item(
            DownloadItemState::Failed
        )));
        assert!(retain_queue_item(&queue_filter_item(
            DownloadItemState::Error
        )));
        assert!(retain_queue_item(&queue_filter_item(
            DownloadItemState::Downloading
        )));
        assert!(!retain_queue_item(&queue_filter_item(
            DownloadItemState::Completed
        )));
        assert!(!retain_queue_item(&queue_filter_item(
            DownloadItemState::Seeding
        )));
    }

    #[test]
    fn a_warning_keeps_its_own_state_and_its_message() {
        // The plugins report `Warning` for recoverable client conditions
        // (qBittorrent `error` / `missingFiles`) precisely so the host does not
        // run failed-download handling on them.
        let mut item = queue_filter_item(DownloadItemState::Warning);
        item.message = Some("files are missing from the save path".to_string());

        assert!(retain_queue_item(&item));
        assert!(attention_required(&item));

        let queue_item = map_queue_item(item, "client-1", "qBittorrent", "qbittorrent");

        assert_eq!(queue_item.state, DownloadQueueState::Warning);
        assert!(queue_item.attention_required);
        assert_eq!(
            queue_item.attention_reason.as_deref(),
            Some("files are missing from the save path")
        );
    }

    #[test]
    fn a_plugin_added_at_becomes_the_queue_age() {
        let added = DateTime::<Utc>::from_timestamp(1_700_000_000, 0).unwrap();
        let expected = added.to_rfc3339();
        for raw in [
            "1700000000",
            "2023-11-14T22:13:20Z",
            "2023-11-14T23:13:20+01:00",
        ] {
            let mut item = queue_filter_item(DownloadItemState::Downloading);
            item.added_at = Some(raw.to_string());

            let queue_item = map_queue_item(item, "client-1", "qBittorrent", "qbittorrent");

            assert_eq!(
                queue_item.queued_at.as_deref(),
                Some(expected.as_str()),
                "{raw}"
            );
            assert_eq!(
                queue_item
                    .queued_at
                    .as_deref()
                    .and_then(scryer_application::parse_published_at),
                Some(added),
                "{raw}"
            );
        }
    }

    #[test]
    fn a_missing_or_unparseable_added_at_leaves_the_queue_age_unknown() {
        for raw in [None, Some(""), Some("not-a-time")] {
            let mut item = queue_filter_item(DownloadItemState::Downloading);
            item.added_at = raw.map(str::to_string);

            let queue_item = map_queue_item(item, "client-1", "qBittorrent", "qbittorrent");

            assert_eq!(queue_item.queued_at, None, "{raw:?}");
        }
    }

    #[test]
    fn a_reported_failure_still_maps_to_failed() {
        for state in [DownloadItemState::Failed, DownloadItemState::Error] {
            assert_eq!(map_state(state), DownloadQueueState::Failed, "{state:?}");
        }
    }

    #[test]
    fn a_client_that_reports_nothing_produces_no_observation() {
        // "No observation" and "an observation full of unknowns" are different
        // answers; a usenet item that says nothing must not manufacture one.
        assert_eq!(
            seeding_snapshot_for_item(&queue_filter_item(DownloadItemState::Downloading)),
            None
        );
    }

    #[test]
    fn an_unknown_client_verdict_is_never_flattened_into_a_bool() {
        let mut item = queue_filter_item(DownloadItemState::Completed);
        item.torrent = Some(PluginTorrentItem {
            seed_ratio: Some(1.5),
            ..PluginTorrentItem::default()
        });
        item.can_remove = None;
        item.can_move_files = None;

        let snapshot =
            seeding_snapshot_for_item(&item).expect("a reported ratio is an observation");
        assert_eq!(snapshot.can_remove, None);
        assert_eq!(snapshot.can_move_files, None);
        assert_eq!(snapshot.seed_ratio, Some(1.5));

        // And each explicit state survives untouched.
        for verdict in [Some(true), Some(false), None] {
            let mut item = item.clone();
            item.can_remove = verdict;
            assert_eq!(
                seeding_snapshot_for_item(&item)
                    .expect("observation")
                    .can_remove,
                verdict
            );
        }
    }

    #[test]
    fn an_absent_private_flag_is_never_reported_as_public() {
        let mut item = queue_filter_item(DownloadItemState::Completed);
        item.can_remove = Some(true);
        item.torrent = Some(PluginTorrentItem::default());

        let snapshot = seeding_snapshot_for_item(&item).expect("observation");
        assert_eq!(snapshot.is_private, None);
    }

    #[test]
    fn a_history_row_inherits_the_last_queue_observation_for_its_torrent() {
        // The finished torrents the seeding gate cares about are filtered out of
        // the queue and come back framed as completed downloads, which carry no
        // seeding fields at all. The observation recorded on the way past is the
        // only thing that keeps them answerable.
        let client = SeedingObservationCache::default();

        let info_hash = "abcdef0123456789abcdef0123456789abcdef01";
        let mut seeding_torrent = queue_filter_item(DownloadItemState::Seeding);
        seeding_torrent.client_item_id = info_hash.to_ascii_uppercase();
        seeding_torrent.can_remove = Some(false);
        seeding_torrent.can_move_files = Some(true);
        seeding_torrent.torrent = Some(PluginTorrentItem {
            seed_ratio: Some(0.9),
            seed_time_seconds: Some(4_200),
            is_private: Some(true),
            ..PluginTorrentItem::default()
        });
        client.record(&[seeding_torrent]);

        let mut history = vec![map_history_item_from_completed(
            PluginCompletedDownload {
                client_item_id: info_hash.to_string(),
                download_id: None,
                info_hash: Some(info_hash.to_string()),
                name: "Finished Torrent".to_string(),
                release_name: None,
                dest_dir: "/downloads".to_string(),
                category: None,
                output_kind: None,
                content_paths: Vec::new(),
                size_bytes: Some(1),
                completed_at: None,
                parameters: Vec::new(),
                subtitle_paths: Vec::new(),
            },
            "client-1",
            "qBittorrent",
            "qbittorrent",
        )];
        assert_eq!(history[0].seeding, None);

        client.apply(&mut history);
        let seeding = history[0]
            .seeding
            .clone()
            .expect("the history row should inherit the queue observation");
        assert_eq!(seeding.can_remove, Some(false));
        assert_eq!(seeding.seed_ratio, Some(0.9));
        assert_eq!(seeding.seed_time_seconds, Some(4_200));
        assert_eq!(seeding.is_private, Some(true));
    }

    #[test]
    fn an_observation_never_outlives_the_listing_that_produced_it() {
        let client = SeedingObservationCache::default();

        let mut torrent = queue_filter_item(DownloadItemState::Seeding);
        torrent.client_item_id = "abcdef0123456789abcdef0123456789abcdef01".to_string();
        torrent.can_remove = Some(true);
        torrent.torrent = Some(PluginTorrentItem {
            seed_ratio: Some(3.0),
            ..PluginTorrentItem::default()
        });
        client.record(std::slice::from_ref(&torrent));

        // The torrent is gone from the next listing: its observation goes with
        // it, so the gate holds rather than acting on last cycle's answer.
        let other = queue_filter_item(DownloadItemState::Downloading);
        client.record(&[other]);

        let mut history = vec![map_history_item_from_completed(
            PluginCompletedDownload {
                client_item_id: torrent.client_item_id.clone(),
                download_id: None,
                info_hash: Some(torrent.client_item_id.clone()),
                name: "Removed Torrent".to_string(),
                release_name: None,
                dest_dir: "/downloads".to_string(),
                category: None,
                output_kind: None,
                content_paths: Vec::new(),
                size_bytes: Some(1),
                completed_at: None,
                parameters: Vec::new(),
                subtitle_paths: Vec::new(),
            },
            "client-1",
            "qBittorrent",
            "qbittorrent",
        )];
        client.apply(&mut history);
        assert_eq!(history[0].seeding, None);
    }

    pub(super) fn sample_request() -> DownloadClientAddRequest {
        DownloadClientAddRequest {
            http: None,
            search_facet: None,
            title: scryer_domain::Title {
                options: Default::default(),
                anime_facts: Default::default(),
                id: "title-1".to_string(),
                name: "Example".to_string(),
                facet: scryer_domain::MediaFacet::Series,
                library_id: scryer_domain::default_library_id_for_facet(
                    &scryer_domain::MediaFacet::Series,
                ),
                monitored: true,
                tags: Vec::new(),
                canonical_tags: vec![],
                external_ids: Vec::new(),
                root_folder_id: scryer_domain::root_folder_id_for_path("/data/series"),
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
                aliases: Vec::new(),
                tagged_aliases: Vec::new(),
                metadata_language: None,
                metadata_fetched_at: None,
                min_availability: None,
                digital_release_date: None,
                movie_release_dates: None,
                folder_path: None,
            },
            purpose: scryer_application::DownloadSubmissionPurpose::Standard,
            download_id: None,
            source_hint: Some("https://tracker.example/release.torrent".to_string()),
            staged_nzb: None,
            resolved_download_artifact: None,
            source_kind: Some(DownloadSourceKind::TorrentFile),
            source_title: Some("Example.Release.torrent".to_string()),
            source_password: None,
            category: Some("scryer-series".to_string()),
            queue_priority: Some("first".to_string()),
            download_directory: Some("/downloads/series".to_string()),
            release_title: Some("Example.Release".to_string()),
            indexer_name: Some("Torrent Indexer".to_string()),
            indexer_id: None,
            info_hash_hint: Some("abcdef0123456789abcdef0123456789abcdef01".to_string()),
            seed_goal_ratio: Some(1.5),
            seed_goal_seconds: Some(3661),
            seed_never_remove: false,
            tracker_min_seed_ratio: None,
            tracker_min_seed_time_minutes: None,
            season_pack_seed_ratio: None,
            season_pack_seed_time_minutes: None,
            is_recent: Some(true),
            season_pack: Some(false),
            pinned_download_client_id: None,
        }
    }

    #[test]
    fn add_response_forwards_plugin_info_hash() {
        let request = sample_request();
        let grab = map_add_response_to_grab_result(
            PluginDownloadClientAddResponse {
                client_item_id: "native-item-id".to_string(),
                info_hash: Some("ABCDEF0123456789ABCDEF0123456789ABCDEF01".to_string()),
            },
            &request,
            "qbittorrent",
        );

        assert_eq!(grab.job_id, "native-item-id");
        assert_eq!(
            grab.info_hash.as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef01")
        );
    }

    #[test]
    fn add_response_falls_back_to_hash_shaped_torrent_item_id() {
        let request = sample_request();
        let grab = map_add_response_to_grab_result(
            PluginDownloadClientAddResponse {
                client_item_id: "ABCDEF0123456789ABCDEF0123456789ABCDEF01".to_string(),
                info_hash: None,
            },
            &request,
            "qbittorrent",
        );

        assert_eq!(
            grab.info_hash.as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef01")
        );
    }

    #[test]
    fn build_plugin_add_request_populates_v11_torrent_fields() {
        let request = sample_request();
        let plugin_request = build_plugin_add_request(
            &request,
            DownloadSourceKind::TorrentFile,
            ResolvedTorrentSource {
                download_url: request.source_hint.clone(),
                magnet_uri: None,
                bytes: Some(AddBytes::TorrentBase64("dG9ycmVudA==".to_string())),
                torrent_url: request.source_hint.clone(),
                torrent_file_name: Some("Example.Release.torrent".to_string()),
                torrent_content_type: Some("application/x-bittorrent".to_string()),
                nzb_file_name: None,
                nzb_content_type: None,
            },
        );

        assert_eq!(plugin_request.source.kind, DownloadInputKind::TorrentBytes);
        assert_eq!(
            plugin_request.source.torrent_content_type.as_deref(),
            Some("application/x-bittorrent")
        );
        assert_eq!(
            plugin_request.release.info_hash_v1.as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef01")
        );
        assert_eq!(
            plugin_request.release.info_hash_hint.as_deref(),
            Some("abcdef0123456789abcdef0123456789abcdef01")
        );
        assert_eq!(plugin_request.routing.isolation.len(), 4);
        assert_eq!(
            plugin_request
                .torrent
                .as_ref()
                .and_then(|torrent| torrent.queue_placement),
            Some(PluginTorrentQueuePlacement::First)
        );
        assert_eq!(
            plugin_request
                .torrent
                .as_ref()
                .map(|torrent| torrent.source_preference.clone()),
            Some(vec![
                DownloadInputKind::TorrentBytes,
                DownloadInputKind::TorrentUrl,
                DownloadInputKind::TorrentFile,
            ])
        );
    }

    #[test]
    fn a_failed_connection_test_names_the_plugin_reason() {
        let error = decode_test_connection_result(PluginResult::Err(PluginError {
            details: None,
            code: PluginErrorCode::AuthFailed,
            public_message: "the client rejected the username or password".to_string(),
            debug_message: Some("HTTP 401 from the web UI".to_string()),
            retry_after_seconds: None,
        }))
        .expect_err("a plugin error must fail the test");

        let failure = error.plugin_failure().expect("a typed plugin failure");
        assert_eq!(
            failure.reason,
            scryer_application::PluginFailureReason::AuthFailed
        );
        assert_eq!(
            failure.detail.as_deref(),
            Some("the client rejected the username or password")
        );
        assert!(!error.to_string().contains("HTTP 401"));
    }

    #[test]
    fn command_add_permanent_plugin_error_is_rejected_without_losing_its_message() {
        let error = decode_download_add_result::<()>(
            PluginResult::Err(PluginError {
                details: None,
                code: PluginErrorCode::Permanent,
                public_message: "rTorrent add requires an info hash from the release".to_string(),
                debug_message: None,
                retry_after_seconds: None,
            }),
            "download add",
        )
        .expect_err("permanent plugin error should reject the submission");

        assert!(!error.is_retryable_download_submit_failure());
        assert_matches!(
            error,
            AppError::DownloadSubmitRejected(message)
                if message.contains("rTorrent add requires an info hash from the release")
        );
    }

    #[test]
    fn command_add_transient_plugin_errors_remain_retryable() {
        for code in [
            PluginErrorCode::RateLimited,
            PluginErrorCode::UpstreamUnavailable,
            PluginErrorCode::Temporary,
        ] {
            let error = decode_download_add_result::<()>(
                PluginResult::Err(PluginError {
                    details: None,
                    code,
                    public_message: "client is temporarily unavailable".to_string(),
                    debug_message: None,
                    retry_after_seconds: None,
                }),
                "download add",
            )
            .expect_err("transient plugin error should fail the submission");

            assert!(error.is_retryable_download_submit_failure());
        }
    }

    #[test]
    fn command_add_unknown_plugin_code_is_rejected_not_retried() {
        let error = decode_download_add_result::<()>(
            PluginResult::Err(PluginError {
                details: None,
                code: PluginErrorCode::from("quota_exhausted_for_today"),
                public_message: "the client refused the job".to_string(),
                debug_message: None,
                retry_after_seconds: None,
            }),
            "download add",
        )
        .expect_err("an unknown plugin code should fail the submission");

        assert!(!error.is_retryable_download_submit_failure());
        assert_matches!(
            error,
            AppError::DownloadSubmitRejected(message)
                if message.contains("quota_exhausted_for_today")
                    && message.contains("the client refused the job")
        );
    }

    #[test]
    fn command_add_download_rejected_surfaces_on_the_grab_and_is_not_retried() {
        let error = decode_download_add_result::<()>(
            PluginResult::Err(PluginError {
                details: None,
                code: PluginErrorCode::from("download_rejected"),
                public_message: "the client refused the job".to_string(),
                debug_message: None,
                retry_after_seconds: None,
            }),
            "download add",
        )
        .expect_err("a rejected download should fail the submission");

        assert!(!error.is_retryable_download_submit_failure());
        assert_matches!(
            error,
            AppError::DownloadSubmitRejected(message)
                if message.contains("download_rejected")
                    && message.contains("the client refused the job")
        );
    }

    #[test]
    fn command_add_open_transport_codes_stay_retryable() {
        for code in ["tls_error", "invalid_response", "quota_exceeded"] {
            let error = decode_download_add_result::<()>(
                PluginResult::Err(PluginError {
                    details: None,
                    code: PluginErrorCode::from(code),
                    public_message: "the client could not be used right now".to_string(),
                    debug_message: None,
                    retry_after_seconds: None,
                }),
                "download add",
            )
            .expect_err("an open transport code should fail the submission");

            assert!(error.is_retryable_download_submit_failure(), "{code}");
        }
    }

    #[test]
    fn command_add_refusal_codes_are_rejected_not_retried() {
        for code in [
            "endpoint_not_found",
            "invalid_api_key",
            "path_not_writable",
            "item_not_found",
            "account_banned",
        ] {
            let error = decode_download_add_result::<()>(
                PluginResult::Err(PluginError {
                    details: None,
                    code: PluginErrorCode::from(code),
                    public_message: "the client refused the job".to_string(),
                    debug_message: None,
                    retry_after_seconds: None,
                }),
                "download add",
            )
            .expect_err("a refusal code should fail the submission");

            assert!(!error.is_retryable_download_submit_failure(), "{code}");
            assert_matches!(error, AppError::DownloadSubmitRejected(_), "{code}");
        }
    }

    #[test]
    fn command_add_well_known_code_sent_as_a_string_keeps_its_retry_class() {
        let error = decode_download_add_result::<()>(
            PluginResult::Err(PluginError {
                details: None,
                code: PluginErrorCode::Other("temporary".into()),
                public_message: "client is temporarily unavailable".to_string(),
                debug_message: None,
                retry_after_seconds: None,
            }),
            "download add",
        )
        .expect_err("a transient plugin error should fail the submission");

        assert!(error.is_retryable_download_submit_failure());
    }

    #[test]
    fn a_failed_client_command_names_the_plugin_reason() {
        let error = decode_command_result::<()>(
            PluginResult::Err(PluginError {
                details: None,
                code: PluginErrorCode::from("item_not_found"),
                public_message: "the client no longer has this download".to_string(),
                debug_message: Some("secret detail".to_string()),
                retry_after_seconds: None,
            }),
            "download control",
        )
        .expect_err("a failed command should fail");

        let failure = error.plugin_failure().expect("a typed plugin failure");
        assert_eq!(failure.reason.as_str(), "PLUGIN_ITEM_NOT_FOUND");
        assert_eq!(
            failure.detail.as_deref(),
            Some("the client no longer has this download")
        );
        assert!(!error.to_string().contains("secret detail"));
    }

    #[test]
    fn add_permanent_plugin_error_is_rejected() {
        let error = decode_download_add_result::<PluginDownloadClientAddResponse>(
            PluginResult::Err(PluginError {
                details: None,
                code: PluginErrorCode::Permanent,
                public_message: "download source is invalid".to_string(),
                debug_message: None,
                retry_after_seconds: None,
            }),
            "download add",
        )
        .expect_err("a permanent plugin error should reject the submission");

        assert!(!error.is_retryable_download_submit_failure());
        assert_matches!(error, AppError::DownloadSubmitRejected(_));
    }

    #[test]
    fn build_plugin_add_request_prefers_magnet_after_redirect() {
        let request = sample_request();
        let plugin_request = build_plugin_add_request(
            &request,
            DownloadSourceKind::TorrentFile,
            ResolvedTorrentSource {
                download_url: None,
                magnet_uri: Some(
                    "magnet:?xt=urn:btih:abcdef0123456789abcdef0123456789abcdef01".to_string(),
                ),
                bytes: None,
                torrent_url: None,
                torrent_file_name: None,
                torrent_content_type: None,
                nzb_file_name: None,
                nzb_content_type: None,
            },
        );

        assert_eq!(plugin_request.source.kind, DownloadInputKind::MagnetUri);
        assert_eq!(
            plugin_request
                .torrent
                .as_ref()
                .map(|torrent| torrent.source_preference.clone()),
            Some(vec![DownloadInputKind::MagnetUri])
        );
    }

    #[test]
    fn build_plugin_add_request_sends_only_user_title_tags() {
        let mut request = sample_request();
        request.title.assign_from_tag_bag(&[
            "scryer:quality-profile:4k".to_string(),
            "favorites".to_string(),
            "scryer:monitor-type:all".to_string(),
            "needs review".to_string(),
        ]);
        let plugin_request = build_plugin_add_request(
            &request,
            DownloadSourceKind::MagnetUri,
            ResolvedTorrentSource {
                download_url: None,
                magnet_uri: Some(
                    "magnet:?xt=urn:btih:abcdef0123456789abcdef0123456789abcdef01".to_string(),
                ),
                bytes: None,
                torrent_url: None,
                torrent_file_name: None,
                torrent_content_type: None,
                nzb_file_name: None,
                nzb_content_type: None,
            },
        );

        assert_eq!(
            plugin_request.title.tags,
            vec!["favorites".to_string(), "needs review".to_string()]
        );
    }

    #[test]
    fn build_plugin_add_request_preserves_nzb_url_without_torrent_projection() {
        let mut request = sample_request();
        request.source_hint = Some("https://indexer.example/download/release.nzb".to_string());
        request.source_kind = Some(DownloadSourceKind::NzbUrl);
        request.source_title = Some("Example.Release.nzb".to_string());
        request.info_hash_hint = None;
        let plugin_request = build_plugin_add_request(
            &request,
            DownloadSourceKind::NzbUrl,
            ResolvedTorrentSource {
                download_url: request.source_hint.clone(),
                magnet_uri: None,
                bytes: None,
                torrent_url: None,
                torrent_file_name: None,
                torrent_content_type: None,
                nzb_file_name: None,
                nzb_content_type: None,
            },
        );

        assert_eq!(plugin_request.source.kind, DownloadInputKind::NzbUrl);
        assert_eq!(
            plugin_request.source.download_url.as_deref(),
            Some("https://indexer.example/download/release.nzb")
        );
        assert_eq!(plugin_request.source.torrent_url, None);
        assert!(plugin_request.torrent.is_none());
    }

    #[test]
    fn build_plugin_add_request_populates_staged_nzb_fields() {
        let mut request = sample_request();
        request.source_hint = Some("https://indexer.example/download/release.nzb".to_string());
        request.source_kind = Some(DownloadSourceKind::NzbUrl);
        request.source_title = Some("Example.Release".to_string());
        request.info_hash_hint = None;
        let plugin_request = build_plugin_add_request(
            &request,
            DownloadSourceKind::NzbUrl,
            ResolvedTorrentSource {
                download_url: request.source_hint.clone(),
                magnet_uri: None,
                bytes: Some(AddBytes::NzbBase64("bmti".to_string())),
                torrent_url: None,
                torrent_file_name: None,
                torrent_content_type: None,
                nzb_file_name: Some("Example.Release.nzb".to_string()),
                nzb_content_type: Some("application/x-nzb".to_string()),
            },
        );

        assert_eq!(plugin_request.source.kind, DownloadInputKind::Nzb);
        assert_eq!(
            plugin_request.source.nzb_bytes_base64.as_deref(),
            Some("bmti")
        );
        assert_eq!(
            plugin_request.source.nzb_file_name.as_deref(),
            Some("Example.Release.nzb")
        );
        assert_eq!(
            plugin_request.source.nzb_content_type.as_deref(),
            Some("application/x-nzb")
        );
        assert_eq!(plugin_request.source.torrent_url, None);
        assert!(plugin_request.torrent.is_none());
    }

    #[test]
    fn mark_imported_post_import_isolation_matches_legacy_value() {
        let entries = build_isolation_entries(Some("series-cat"));
        assert_eq!(entries.len(), 4);
        assert!(
            entries
                .iter()
                .any(|entry| entry.mode == DownloadIsolationMode::Category)
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.mode == DownloadIsolationMode::Label)
        );
    }

    fn http_release() -> scryer_plugin_sdk::PluginHttpRelease {
        scryer_plugin_sdk::PluginHttpRelease {
            provider: "mediathek".to_string(),
            item_id: "item-7".to_string(),
            page_url: "https://provider.invalid/watch/item-7".to_string(),
            duration_seconds: Some(1800),
            ..Default::default()
        }
    }

    #[test]
    fn build_plugin_add_request_carries_the_http_block_verbatim() {
        let http = scryer_plugin_sdk::PluginHttpDownloadSource {
            release: http_release(),
            selected: scryer_plugin_sdk::PluginHttpSelection {
                transport_preference: vec![scryer_plugin_sdk::HttpTransport::ProviderPage],
                max_height: Some(1080),
                audio_languages: vec!["deu".to_string()],
                subtitle_languages: vec!["eng".to_string()],
                subtitle_mode: scryer_plugin_sdk::HttpSubtitleMode::SidecarPreferred,
                ..Default::default()
            },
            policy: scryer_plugin_sdk::PluginHttpPolicy {
                output_basename: "Example-download-1".to_string(),
                expected_duration_seconds: Some(1800),
                ..Default::default()
            },
        };
        let request = DownloadClientAddRequest {
            source_kind: Some(DownloadSourceKind::HttpResource),
            source_hint: Some("https://provider.invalid/watch/item-7".to_string()),
            http: Some(http.clone()),
            ..sample_request()
        };
        let plugin_request = build_plugin_add_request(
            &request,
            DownloadSourceKind::HttpResource,
            ResolvedTorrentSource {
                download_url: request.source_hint.clone(),
                magnet_uri: None,
                bytes: None,
                torrent_url: None,
                torrent_file_name: None,
                torrent_content_type: None,
                nzb_file_name: None,
                nzb_content_type: None,
            },
        );

        assert_eq!(plugin_request.source.kind, DownloadInputKind::HttpResource);
        assert_eq!(plugin_request.source.http, Some(http));
    }

    #[test]
    fn http_phase_leads_the_queue_item_message() {
        let mut item = queue_filter_item(DownloadItemState::Downloading);
        item.http = Some(scryer_plugin_sdk::PluginHttpItem {
            transport_in_use: Some(scryer_plugin_sdk::HttpTransport::ProviderPage),
            phase: Some(scryer_plugin_sdk::HttpDownloadPhase::Muxing),
        });
        item.message = Some(" 2 of 3 tracks ".to_string());
        let queue_item = map_queue_item(item, "client-1", "MeTube", "metube");
        assert_eq!(
            queue_item.attention_reason.as_deref(),
            Some("Muxing tracks: 2 of 3 tracks")
        );
        assert!(!queue_item.attention_required);

        let mut bare = queue_filter_item(DownloadItemState::Downloading);
        bare.http = Some(scryer_plugin_sdk::PluginHttpItem {
            transport_in_use: None,
            phase: Some(scryer_plugin_sdk::HttpDownloadPhase::Resolving),
        });
        let queue_item = map_queue_item(bare, "client-1", "MeTube", "metube");
        assert_eq!(
            queue_item.attention_reason.as_deref(),
            Some("Resolving provider page")
        );

        let plain = queue_filter_item(DownloadItemState::Downloading);
        let queue_item = map_queue_item(plain, "client-1", "MeTube", "metube");
        assert_eq!(queue_item.attention_reason, None);
    }

    #[test]
    fn completed_download_carries_subtitle_sidecar_paths() {
        let completed = map_completed_download(
            PluginCompletedDownload {
                client_item_id: "http-1".to_string(),
                download_id: None,
                info_hash: None,
                name: "Example Episode".to_string(),
                release_name: None,
                dest_dir: "/downloads/series".to_string(),
                category: Some("series".to_string()),
                output_kind: None,
                content_paths: vec!["/downloads/series/Example.Episode.mkv".to_string()],
                size_bytes: Some(1234),
                completed_at: Some("2026-05-02T00:00:00Z".to_string()),
                parameters: vec![],
                subtitle_paths: vec![
                    "/downloads/series/Example.Episode.eng.srt".to_string(),
                    "  ".to_string(),
                    " /downloads/series/Example.Episode.deu.srt ".to_string(),
                ],
            },
            "client-1",
            "metube",
            false,
        );

        assert_eq!(
            completed.subtitle_paths,
            vec![
                "/downloads/series/Example.Episode.eng.srt".to_string(),
                "/downloads/series/Example.Episode.deu.srt".to_string(),
            ]
        );
    }

    #[test]
    fn first_rows_keeps_the_leading_rows_in_order_without_spare_capacity() {
        let rows: Vec<u32> = (0..10_000).collect();
        let kept = first_rows(rows, 3);
        assert_eq!(kept, vec![0, 1, 2]);
        assert_eq!(kept.capacity(), 3);
        assert_eq!(first_rows(vec![7, 8], 5), vec![7, 8]);
        assert!(first_rows(vec![7, 8], 0).is_empty());
    }

    #[test]
    fn page_rows_returns_the_window_in_order() {
        let rows: Vec<u32> = (0..10).collect();
        assert_eq!(page_rows(rows.clone(), 0, 3), vec![0, 1, 2]);
        assert_eq!(page_rows(rows.clone(), 4, 3), vec![4, 5, 6]);
        assert_eq!(page_rows(rows.clone(), 8, 5), vec![8, 9]);
        assert!(page_rows(rows.clone(), 10, 5).is_empty());
        assert!(page_rows(rows.clone(), 50, 5).is_empty());
        assert_eq!(page_rows(rows, 2, usize::MAX), (2..10).collect::<Vec<_>>());
    }

    #[test]
    fn row_projection_matches_the_owned_projection() {
        let row = PluginCompletedDownload {
            client_item_id: "native-7".to_string(),
            download_id: Some("scryer-download:sample".to_string()),
            info_hash: None,
            name: "Sample.Release".to_string(),
            release_name: None,
            dest_dir: "/downloads/sample".to_string(),
            category: Some("movies".to_string()),
            output_kind: None,
            content_paths: Vec::new(),
            size_bytes: Some(42),
            completed_at: Some("2026-05-02T00:00:00Z".to_string()),
            parameters: vec![],
            subtitle_paths: Vec::new(),
        };
        let borrowed = history_item_from_completed(
            &row,
            row.name.clone(),
            row.completed_at.clone(),
            "client-1",
            "Sample",
            "sample",
        );
        let owned = map_history_item_from_completed(row, "client-1", "Sample", "sample");
        for item in [&borrowed, &owned] {
            assert_eq!(item.id, "sample:native-7");
            assert_eq!(item.download_client_item_id, "native-7");
            assert_eq!(item.title_name, "Sample.Release");
            assert_eq!(
                item.last_updated_at.as_deref(),
                Some("2026-05-02T00:00:00Z")
            );
            assert_eq!(item.download_id.as_deref(), Some("scryer-download:sample"));
            assert_eq!(item.category.as_deref(), Some("movies"));
            assert_eq!(item.size_bytes, Some(42));
            assert_eq!(item.client_id, "client-1");
            assert_eq!(item.client_name, "Sample");
            assert_eq!(item.client_type, "sample");
            assert_eq!(item.state, DownloadQueueState::Completed);
        }
    }

    #[test]
    fn completed_history_fallback_maps_to_completed_queue_item() {
        let queue_item = map_history_item_from_completed(
            PluginCompletedDownload {
                client_item_id: "native-1".to_string(),
                download_id: None,
                info_hash: Some("abcdef0123456789abcdef0123456789abcdef01".to_string()),
                name: "Example Release".to_string(),
                release_name: None,
                dest_dir: "/downloads/series".to_string(),
                category: Some("series".to_string()),
                output_kind: None,
                content_paths: vec!["/downloads/series/Example.Release.mkv".to_string()],
                size_bytes: Some(1234),
                completed_at: Some("2026-05-02T00:00:00Z".to_string()),
                parameters: vec![],
                subtitle_paths: Vec::new(),
            },
            "client-1",
            "qBittorrent",
            "qbittorrent",
        );

        assert_eq!(
            queue_item.id,
            "qbittorrent:abcdef0123456789abcdef0123456789abcdef01"
        );
        assert_eq!(queue_item.title_name, "Example Release");
        assert_eq!(queue_item.client_name, "qBittorrent");
        assert_eq!(queue_item.state, DownloadQueueState::Completed);
        assert_eq!(queue_item.category.as_deref(), Some("series"));
        assert_eq!(queue_item.progress_percent, 100);
        assert_eq!(queue_item.remaining_seconds, Some(0));
    }

    #[test]
    fn plugin_queue_and_history_keep_their_current_identity_projections() {
        const INFO_HASH: &str = "abcdef0123456789abcdef0123456789abcdef01";
        const DOWNLOAD_ID: &str = "scryer-download:plugin-token";

        let queue_item = map_queue_item(
            PluginDownloadItem {
                client_item_id: "native-plugin-item".to_string(),
                download_id: Some(DOWNLOAD_ID.to_string()),
                info_hash: Some(INFO_HASH.to_string()),
                title: "Plugin Queue Item".to_string(),
                state: DownloadItemState::Downloading,
                message: None,
                category: Some("series".to_string()),
                remote_output_path: None,
                torrent: None,
                total_size_bytes: Some(2048),
                remaining_size_bytes: Some(1024),
                eta_seconds: Some(60),
                progress_percent: Some(50),
                can_move_files: None,
                can_remove: None,
                removed: None,
                raw_state: None,
                completed_at: None,
                added_at: None,
                http: None,
            },
            "client-1",
            "Plugin Client",
            "plugin-client",
        );
        assert_eq!(queue_item.id, format!("plugin-client:{INFO_HASH}"));
        assert_eq!(queue_item.download_id.as_deref(), Some(DOWNLOAD_ID));
        assert_eq!(queue_item.download_client_item_id, "native-plugin-item");
        assert!(!queue_item.is_scryer_origin);

        let history_item = map_history_item_from_completed(
            PluginCompletedDownload {
                client_item_id: "native-plugin-item".to_string(),
                download_id: Some(DOWNLOAD_ID.to_string()),
                info_hash: Some(INFO_HASH.to_string()),
                name: "Plugin Queue Item".to_string(),
                release_name: None,
                dest_dir: "/downloads/series".to_string(),
                category: Some("series".to_string()),
                output_kind: None,
                content_paths: vec![],
                size_bytes: Some(2048),
                completed_at: Some("2026-05-02T00:00:00Z".to_string()),
                parameters: vec![],
                subtitle_paths: Vec::new(),
            },
            "client-1",
            "Plugin Client",
            "plugin-client",
        );
        assert_eq!(history_item.id, format!("plugin-client:{INFO_HASH}"));
        assert_eq!(history_item.download_id.as_deref(), Some(DOWNLOAD_ID));
        assert_eq!(history_item.download_client_item_id, INFO_HASH);
        assert!(!history_item.is_scryer_origin);
    }

    #[test]
    fn legacy_plugin_completion_without_release_name_remains_readable() {
        let legacy: PluginCompletedDownload = serde_json::from_value(serde_json::json!({
            "client_item_id": "legacy-qbit-item",
            "info_hash": "abcdef0123456789abcdef0123456789abcdef01",
            "name": "Mutable qBit Display Label",
            "dest_dir": "/downloads/legacy-qbit-item"
        }))
        .expect("deserialize pre-release_name plugin payload");

        let completed = map_completed_download(legacy, "client-1", "qbittorrent", false);
        assert_eq!(completed.name, "Mutable qBit Display Label");
        assert_eq!(completed.release_name, None);
    }

    #[test]
    fn downloaded_bytes_prefer_the_torrent_count_then_size_less_remainder() {
        let item = |downloaded: Option<i64>, total: Option<i64>, remaining: Option<i64>| {
            serde_json::from_value::<PluginDownloadItem>(serde_json::json!({
                "client_item_id": "item-1",
                "title": "Example.Show.S01E01",
                "state": "downloading",
                "torrent": { "downloaded_bytes": downloaded },
                "total_size_bytes": total,
                "remaining_size_bytes": remaining,
            }))
            .expect("plugin item")
        };
        for (downloaded, total, remaining, expected) in [
            (Some(700), Some(1000), Some(900), Some(700)),
            (None, Some(1000), Some(900), Some(100)),
            (Some(-1), Some(1000), Some(1000), Some(0)),
            (None, Some(1000), Some(1200), Some(0)),
            (None, Some(-1), Some(0), None),
            (None, Some(1000), None, None),
            (None, None, None, None),
        ] {
            assert_eq!(
                map_queue_item(
                    item(downloaded, total, remaining),
                    "client-1",
                    "Torrents",
                    "qbittorrent",
                )
                .downloaded_bytes,
                expected,
                "{downloaded:?} {total:?} {remaining:?}"
            );
        }
    }

    #[test]
    fn downloaded_bytes_are_the_whole_size_only_when_nothing_is_left() {
        for (downloaded, total, remaining, progress, expected) in [
            // The data was already on disk, so the count never reached the size.
            (Some(0), Some(1000), Some(0), Some(100), Some(1000)),
            (Some(1300), Some(1000), Some(0), None, Some(1000)),
            (Some(0), Some(1000), None, Some(100), Some(1000)),
            (Some(1300), Some(1000), None, None, Some(1000)),
            // Data fetched twice and a rounded progress leave a remainder.
            (Some(1300), Some(1000), Some(4), Some(100), Some(1300)),
            (Some(996), Some(1000), Some(4), Some(100), Some(996)),
            // Without a size there is no telling.
            (Some(0), Some(0), Some(0), Some(0), Some(0)),
            (Some(0), None, Some(0), None, Some(0)),
            (Some(0), Some(-1), Some(0), Some(100), Some(0)),
        ] {
            let item = serde_json::from_value::<PluginDownloadItem>(serde_json::json!({
                "client_item_id": "item-1",
                "title": "Example.Show.S01E01",
                "state": "downloading",
                "torrent": { "downloaded_bytes": downloaded },
                "total_size_bytes": total,
                "remaining_size_bytes": remaining,
                "progress_percent": progress,
            }))
            .expect("plugin item");
            assert_eq!(
                map_queue_item(item, "client-1", "Torrents", "qbittorrent").downloaded_bytes,
                expected,
                "{downloaded:?} {total:?} {remaining:?} {progress:?}"
            );
        }
    }

    #[test]
    fn queue_item_falls_back_to_nested_torrent_info_hash_for_qbit_facades() {
        let queue_item = map_queue_item(
            PluginDownloadItem {
                client_item_id: "native-id-1".to_string(),
                download_id: None,
                info_hash: None,
                title: "Decypharr Queue Item".to_string(),
                state: DownloadItemState::Seeding,
                message: None,
                category: Some("series".to_string()),
                remote_output_path: Some("/downloads/series".to_string()),
                torrent: Some(PluginTorrentItem {
                    info_hash_v1: Some("abcdef0123456789abcdef0123456789abcdef01".to_string()),
                    seed_ratio: Some(0.4),
                    seed_time_seconds: Some(900),
                    is_private: Some(true),
                    uploaded_bytes: Some(819),
                    ..PluginTorrentItem::default()
                }),
                total_size_bytes: Some(2048),
                remaining_size_bytes: Some(0),
                eta_seconds: Some(0),
                progress_percent: Some(100),
                // Data is complete, the seeding obligation is not discharged.
                // These two answer different questions and must not be equal.
                can_move_files: Some(true),
                can_remove: Some(false),
                removed: Some(false),
                raw_state: Some("uploading".to_string()),
                completed_at: Some("2026-05-02T00:00:00Z".to_string()),
                added_at: None,
                http: None,
            },
            "client-1",
            "Decypharr qBit",
            "qbittorrent",
        );

        assert_eq!(
            queue_item.id,
            "qbittorrent:abcdef0123456789abcdef0123456789abcdef01"
        );
        assert_eq!(
            queue_item.download_client_item_id,
            "native-id-1".to_string()
        );
        assert_eq!(queue_item.state, DownloadQueueState::Completed);
        assert_eq!(queue_item.category.as_deref(), Some("series"));

        let seeding = queue_item
            .seeding
            .expect("a torrent item should carry its seeding observation");
        assert_eq!(seeding.can_remove, Some(false));
        assert_eq!(seeding.can_move_files, Some(true));
        assert_eq!(seeding.seed_ratio, Some(0.4));
        assert_eq!(seeding.seed_time_seconds, Some(900));
        assert_eq!(seeding.is_private, Some(true));
        assert_eq!(seeding.uploaded_bytes, Some(819));
        assert_eq!(
            seeding.completed_at.as_deref(),
            Some("2026-05-02T00:00:00Z")
        );
        // Goals are joined later from the persisted resolution, never invented
        // here.
        assert_eq!(seeding.seed_goal_ratio, None);
        assert_eq!(seeding.seed_goal_seconds, None);
        assert!(!seeding.never_remove);
    }

    fn client_descriptor(id: &str, remove_with_data: bool) -> PluginDescriptor {
        let mut descriptor = crate::seeding_trust::descriptor(id, "1.1.0");
        if let scryer_plugin_sdk::ProviderDescriptor::DownloadClient(provider) =
            &mut descriptor.provider
        {
            provider.capabilities.remove_with_data = remove_with_data;
        }
        descriptor
    }

    /// rTorrent and DownloadStation answer a data-removal request with
    /// `Unsupported` — they expect Scryer to delete their files itself — so a
    /// verbatim `remove_data: true` would fail the whole control call and leave
    /// the queue entry in the client forever. Downgrading to an entry-only
    /// removal is what Sonarr ends up doing for the same clients, and it is the
    /// request shape their `Unsupported` guard lets through.
    #[test]
    fn a_client_that_cannot_delete_data_is_asked_for_an_entry_only_removal() {
        let request = remove_control_request(
            &client_descriptor("rtorrent", false),
            "torrent-1",
            true,
            true,
        );

        assert!(
            !request.remove_data,
            "a plugin that declares it cannot delete data must never be asked to"
        );
        assert_matches!(request.action, DownloadControlAction::Remove);
        assert_eq!(request.client_item_id, "torrent-1");
        assert!(request.is_history);
    }

    #[test]
    fn a_client_that_can_delete_data_still_obeys_the_callers_policy() {
        let descriptor = client_descriptor("qbittorrent", true);

        let asked = remove_control_request(&descriptor, "torrent-2", true, true);
        assert!(asked.remove_data, "the capability alone does not force it");

        // The caller decides *whether* to delete data; the capability only
        // decides whether the client can be asked.
        let not_asked = remove_control_request(&descriptor, "torrent-2", true, false);
        assert!(!not_asked.remove_data);
    }

    /// The whole point of the floor: what the gate reads for a stale plugin.
    ///
    /// A pre-audit qBittorrent reports `can_remove: Some(true)` on every item;
    /// the observation that reaches the domain queue row — and from there the
    /// seeding gate — must carry `None` instead, which is the gate's
    /// `no_resolved_goals_and_client_verdict_unknown` hold. Everything the
    /// client actually measured (ratio, seed time, private flag) still comes
    /// through: the floor distrusts the *verdicts*, not the observations.
    #[test]
    fn a_below_floor_plugins_verdicts_never_reach_the_domain_observation() {
        let descriptor = crate::seeding_trust::descriptor("qbittorrent", "1.0.5");
        let mut items = vec![PluginDownloadItem {
            torrent: Some(PluginTorrentItem {
                seed_ratio: Some(0.1),
                seed_time_seconds: Some(30),
                is_private: Some(false),
                ..PluginTorrentItem::default()
            }),
            can_move_files: Some(true),
            can_remove: Some(true),
            ..queue_filter_item(DownloadItemState::Seeding)
        }];

        apply_seeding_trust_floor(&descriptor, &mut items);
        let queue_item = map_queue_item(
            items.remove(0),
            "client-1",
            "Stale qBit",
            descriptor.provider_type(),
        );

        let seeding = queue_item
            .seeding
            .expect("the measured observation still stands");
        assert_eq!(seeding.can_remove, None);
        assert_eq!(seeding.can_move_files, None);
        assert_eq!(seeding.seed_ratio, Some(0.1));
        assert_eq!(seeding.seed_time_seconds, Some(30));
        assert_eq!(seeding.is_private, Some(false));
    }

    /// The same item from the audited build keeps its verdicts, so the floor
    /// cannot be read as "never trust a plugin".
    #[test]
    fn an_at_floor_plugins_verdicts_reach_the_domain_observation_intact() {
        let descriptor = crate::seeding_trust::descriptor("qbittorrent", "1.1.0");
        let mut items = vec![PluginDownloadItem {
            can_move_files: Some(true),
            can_remove: Some(true),
            ..queue_filter_item(DownloadItemState::Seeding)
        }];

        apply_seeding_trust_floor(&descriptor, &mut items);
        let queue_item = map_queue_item(
            items.remove(0),
            "client-1",
            "Current qBit",
            descriptor.provider_type(),
        );

        let seeding = queue_item
            .seeding
            .expect("client verdicts are an observation");
        assert_eq!(seeding.can_remove, Some(true));
        assert_eq!(seeding.can_move_files, Some(true));
    }

    #[test]
    fn queue_item_prefers_explicit_plugin_download_identity() {
        let queue_item = map_queue_item(
            PluginDownloadItem {
                client_item_id: "native-id-3".to_string(),
                download_id: Some("scryer-download:plugin-1".to_string()),
                info_hash: Some("abcdef0123456789abcdef0123456789abcdef01".to_string()),
                title: "Plugin Queue Item".to_string(),
                state: DownloadItemState::Downloading,
                message: None,
                category: Some("series".to_string()),
                remote_output_path: Some("/downloads/series".to_string()),
                torrent: None,
                total_size_bytes: Some(2048),
                remaining_size_bytes: Some(1024),
                eta_seconds: Some(60),
                progress_percent: Some(50),
                // Still downloading: nothing is complete and the client has no
                // verdict to give.
                can_move_files: Some(false),
                can_remove: None,
                removed: Some(false),
                raw_state: None,
                completed_at: None,
                added_at: None,
                http: None,
            },
            "client-1",
            "Plugin Client",
            "plugin-client",
        );

        assert_eq!(
            queue_item.download_id.as_deref(),
            Some("scryer-download:plugin-1")
        );
        let seeding = queue_item
            .seeding
            .expect("an item with a client verdict should carry an observation");
        assert_eq!(seeding.can_remove, None);
        assert_eq!(seeding.can_move_files, Some(false));
        assert_eq!(seeding.seed_ratio, None);
        assert_eq!(seeding.is_private, None);
    }

    #[test]
    fn completed_download_uses_info_hash_identity_without_replacing_live_handle() {
        let info_hash = "fedcba9876543210fedcba9876543210fedcba98";
        let completed = map_completed_download(
            PluginCompletedDownload {
                client_item_id: "native-id-2".to_string(),
                download_id: None,
                info_hash: Some(info_hash.to_string()),
                name: "Decypharr Completed".to_string(),
                release_name: None,
                dest_dir: "/downloads/movies".to_string(),
                category: Some("movies".to_string()),
                output_kind: None,
                content_paths: vec!["/downloads/movies/Decypharr.Completed.mkv".to_string()],
                size_bytes: Some(4096),
                completed_at: Some("2026-05-03T00:00:00Z".to_string()),
                parameters: vec![("source".to_string(), "decypharr".to_string())],
                subtitle_paths: Vec::new(),
            },
            "client-1",
            "qbittorrent",
            true,
        );

        assert_eq!(completed.download_client_item_id, "native-id-2");
        assert_eq!(completed.download_id.as_deref(), Some(info_hash));
        assert_eq!(
            completed.dest_dir,
            "/downloads/movies/Decypharr.Completed.mkv"
        );
        assert_eq!(
            completed.parameters,
            vec![("source".to_string(), "decypharr".to_string())]
        );
    }

    #[test]
    fn completed_download_uses_single_directory_content_path_for_series_pack() {
        for content_paths in [
            vec!["/downloads/series/Show Season 1".to_string()],
            vec![
                "   ".to_string(),
                "/downloads/series/Show Season 1".to_string(),
            ],
        ] {
            let completed = map_completed_download(
                PluginCompletedDownload {
                    client_item_id: "series-pack-id".to_string(),
                    download_id: None,
                    info_hash: None,
                    name: "Show Season 1".to_string(),
                    release_name: None,
                    dest_dir: "/downloads/series".to_string(),
                    category: Some("series".to_string()),
                    output_kind: None,
                    content_paths,
                    size_bytes: None,
                    completed_at: None,
                    parameters: Vec::new(),
                    subtitle_paths: Vec::new(),
                },
                "client-1",
                "plugin-client",
                false,
            );

            assert_eq!(completed.dest_dir, "/downloads/series/Show Season 1");
        }
    }

    #[test]
    fn completed_download_says_which_files_of_a_shared_folder_are_its_own() {
        for (content_paths, reports_content_paths, expected) in [
            (
                vec![
                    "/downloads/series/one.mkv",
                    "/downloads/series/Pack/two.mkv",
                ],
                true,
                DownloadContent::Files {
                    paths: vec!["one.mkv".to_string(), "Pack/two.mkv".to_string()],
                },
            ),
            (
                vec!["/downloads/series/one.mkv", "/downloads/movies/two.mkv"],
                true,
                DownloadContent::Shared,
            ),
            (Vec::new(), true, DownloadContent::Shared),
            (Vec::new(), false, DownloadContent::Own),
            (
                vec!["/downloads/series/one.mkv"],
                true,
                DownloadContent::Own,
            ),
        ] {
            let completed = map_completed_download(
                PluginCompletedDownload {
                    client_item_id: "native-id-4".to_string(),
                    download_id: None,
                    info_hash: None,
                    name: "Show Season 1".to_string(),
                    release_name: None,
                    dest_dir: "/downloads/series".to_string(),
                    category: Some("series".to_string()),
                    output_kind: None,
                    content_paths: content_paths.into_iter().map(str::to_string).collect(),
                    size_bytes: None,
                    completed_at: None,
                    parameters: Vec::new(),
                    subtitle_paths: Vec::new(),
                },
                "client-1",
                "plugin-client",
                reports_content_paths,
            );
            assert_eq!(completed.content, expected);
        }
    }

    #[test]
    fn completed_download_keeps_reported_root_for_zero_or_multiple_content_paths() {
        for content_paths in [
            Vec::new(),
            vec![
                "/downloads/series/Show.S01E01.mkv".to_string(),
                "/downloads/series/Show.S01E02.mkv".to_string(),
            ],
        ] {
            let completed = map_completed_download(
                PluginCompletedDownload {
                    client_item_id: "native-id-3".to_string(),
                    download_id: None,
                    info_hash: None,
                    name: "Show Season 1".to_string(),
                    release_name: None,
                    dest_dir: "/downloads/series/Show Season 1".to_string(),
                    category: Some("series".to_string()),
                    output_kind: None,
                    content_paths,
                    size_bytes: None,
                    completed_at: None,
                    parameters: Vec::new(),
                    subtitle_paths: Vec::new(),
                },
                "client-1",
                "plugin-client",
                false,
            );

            assert_eq!(completed.dest_dir, "/downloads/series/Show Season 1");
        }
    }
}

#[cfg(test)]
mod component_routing_tests {
    use super::*;
    use crate::wasmtime_host::download_client_component_host::tests::{
        FIXTURE_STATE_VALUE, fixture_component,
    };

    pub(super) fn descriptor() -> PluginDescriptor {
        PluginDescriptor {
            settings: Vec::new(),
            id: "fixture-download-client".to_string(),
            name: "Fixture Download Client".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: crate::types::SDK_VERSION.to_string(),
            sdk_constraint: crate::types::current_sdk_constraint(),
            socket_permissions: Vec::new(),
            provider: crate::types::ProviderDescriptor::DownloadClient(
                crate::types::DownloadClientDescriptor {
                    provider_type: "fixture-download-client".to_string(),
                    provider_aliases: Vec::new(),
                    config_fields: Vec::new(),
                    default_base_url: None,
                    allowed_hosts: Vec::new(),
                    accepted_inputs: Vec::new(),
                    isolation_modes: Vec::new(),
                    capabilities: crate::types::DownloadClientCapabilities::default(),
                },
            ),
        }
    }

    fn host_services() -> HostServices {
        HostServices::with_archive_provider(
            "fixture-download-client".to_string(),
            std::collections::BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            DOWNLOAD_CLIENT_PLUGIN_TIMEOUT,
            None,
            None,
        )
    }

    fn component_client(wasm: Vec<u8>) -> WasmDownloadClient {
        component_client_with_folders(wasm, Vec::new())
    }

    fn component_client_with_folders(
        wasm: Vec<u8>,
        folders: Vec<ClientFolderGrant>,
    ) -> WasmDownloadClient {
        WasmDownloadClient::new_component(
            wasm,
            descriptor(),
            "config-1".to_string(),
            "Fixture".to_string(),
            host_services(),
            folders,
        )
    }

    fn path_field(
        key: &str,
        access: Option<crate::types::ConfigFolderAccess>,
    ) -> crate::types::ConfigFieldDef {
        crate::types::ConfigFieldDef {
            key: key.to_string(),
            label: key.to_string(),
            field_type: crate::types::ConfigFieldType::Path,
            folder_access: access,
            ..crate::types::ConfigFieldDef::default()
        }
    }

    /// A blackhole-shaped descriptor: two folders it asks for, and settings
    /// that must never open anything.
    fn folder_descriptor() -> PluginDescriptor {
        use crate::types::{ConfigFieldDef, ConfigFieldType, ConfigFolderAccess};

        let mut descriptor = descriptor();
        let crate::types::ProviderDescriptor::DownloadClient(provider) = &mut descriptor.provider
        else {
            unreachable!("the fixture is a download client");
        };
        provider.config_fields = vec![
            path_field("torrent_folder", Some(ConfigFolderAccess::ReadWrite)),
            path_field("watch_folder", Some(ConfigFolderAccess::ReadWrite)),
            path_field("unmarked_folder", None),
            ConfigFieldDef {
                key: "magnet_file_extension".to_string(),
                label: "Magnet File Extension".to_string(),
                field_type: ConfigFieldType::String,
                folder_access: Some(ConfigFolderAccess::ReadWrite),
                ..ConfigFieldDef::default()
            },
        ];
        descriptor
    }

    fn saved(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    fn grant(setting: &str, folder: &str, writable: bool) -> ClientFolderGrant {
        ClientFolderGrant {
            setting: setting.to_string(),
            folder: folder.to_string(),
            writable,
        }
    }

    /// Only the saved values of the Path settings the plugin marks are
    /// granted: not an unmarked Path setting, not a marked setting of another
    /// type, and not a setting left blank.
    #[test]
    fn only_the_marked_folder_settings_are_granted() {
        let grants = client_folder_grants(
            &folder_descriptor(),
            &saved(&[
                ("torrent_folder", " /fixture/drop "),
                ("watch_folder", "/fixture/watch"),
                ("unmarked_folder", "/fixture/other"),
                ("magnet_file_extension", "/fixture/not-a-folder"),
                ("base_url", "/fixture/elsewhere"),
            ]),
        );

        assert_eq!(
            grants,
            vec![
                grant("torrent_folder", "/fixture/drop", true),
                grant("watch_folder", "/fixture/watch", true),
            ]
        );

        let blank = client_folder_grants(
            &folder_descriptor(),
            &saved(&[("torrent_folder", "  "), ("watch_folder", "/fixture/watch")]),
        );
        assert_eq!(blank, vec![grant("watch_folder", "/fixture/watch", true)]);
    }

    /// A read-only request stays read-only, and two settings naming the same
    /// folder open it once, writable if either asks to write.
    #[test]
    fn grants_keep_the_access_each_setting_asked_for() {
        use crate::types::ConfigFolderAccess;

        let mut descriptor = descriptor();
        let crate::types::ProviderDescriptor::DownloadClient(provider) = &mut descriptor.provider
        else {
            unreachable!("the fixture is a download client");
        };
        provider.config_fields = vec![
            path_field("source", Some(ConfigFolderAccess::Read)),
            path_field("shared_read", Some(ConfigFolderAccess::Read)),
            path_field("shared_write", Some(ConfigFolderAccess::ReadWrite)),
        ];

        let grants = client_folder_grants(
            &descriptor,
            &saved(&[
                ("source", "/fixture/source"),
                ("shared_read", "/fixture/shared"),
                ("shared_write", "/fixture/shared"),
            ]),
        );

        assert_eq!(
            grants,
            vec![
                grant("source", "/fixture/source", false),
                grant("shared_read", "/fixture/shared", true),
            ]
        );
    }

    /// A download client whose plugin marks no folder setting reaches no
    /// folder, whatever its settings hold.
    #[test]
    fn a_plugin_without_folder_settings_is_granted_nothing() {
        assert!(
            client_folder_grants(&descriptor(), &saved(&[("watch_folder", "/fixture/watch")]))
                .is_empty()
        );
    }

    fn only_preopen(grant: ClientFolderGrant) -> AppResult<PreopenSpec> {
        let mut preopens = client_folder_preopens(&[grant])?;
        assert_eq!(preopens.len(), 1);
        Ok(preopens.remove(0))
    }

    #[test]
    fn a_folder_is_opened_at_its_path_in_normal_form() {
        for (saved, path) in [
            ("/fixture/watch/", "/fixture/watch"),
            ("/fixture/watch", "/fixture/watch"),
            ("//fixture//watch//", "/fixture/watch"),
            ("/tmp-like/watch", "/tmp-like/watch"),
            ("/tmp/watch", "/tmp/watch"),
        ] {
            let preopen = only_preopen(grant("watch_folder", saved, true)).unwrap();

            assert_eq!(preopen.host_path, std::path::PathBuf::from(path), "{saved}");
            assert_eq!(preopen.guest_path, path, "{saved}");
            assert!(preopen.writable);
            assert_eq!(
                preopen.client_folder,
                Some(ClientFolderOrigin {
                    setting: "watch_folder".to_string(),
                    folder: saved.to_string(),
                })
            );
        }
    }

    /// A relative path, any `.` or `..` part, the filesystem root and the
    /// scratch folder's own path in any spelling are refused with the
    /// folder's setting and the folder as saved, before anything is opened.
    #[test]
    fn a_folder_that_is_not_a_full_path_below_the_root_is_refused() {
        use scryer_application::error_reasons::integration;

        for folder in [
            "fixture/watch",
            "./watch",
            "/",
            "//",
            "/..",
            "/a/..",
            "/tmp/x/..",
            "/fixture/../etc",
            "/fixture/./watch",
            SCRATCH_GUEST_PATH,
            "/tmp/",
            "/tmp/.",
            "/tmp/./",
            "//tmp",
            "/./tmp",
        ] {
            let error = only_preopen(grant("watch_folder", folder, true))
                .expect_err(&format!("{folder:?} must be refused"));
            assert_eq!(
                error
                    .validation_reason()
                    .and_then(scryer_application::IntegrationReason::parse),
                Some(scryer_application::IntegrationReason::DownloadClientFolderUnreachable),
                "{folder:?}"
            );
            assert_eq!(
                error.refusal_facts(),
                &[
                    scryer_application::RefusalFact::new(
                        integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
                        "watch_folder"
                    ),
                    scryer_application::RefusalFact::new(
                        integration::DOWNLOAD_CLIENT_FOLDER_FACT,
                        folder
                    ),
                ]
            );
        }
    }

    /// A folder the plugin may only read cannot lie inside one it may write.
    /// The same folder in two spellings is one preopen, writable if either
    /// grant is, and unrelated or merely similar folders are left alone.
    #[test]
    fn a_read_only_folder_inside_a_writable_one_is_refused() {
        use scryer_application::error_reasons::integration;

        for (outer, inner) in [
            ("/fixture/watch", "/fixture/watch/source"),
            ("/fixture/watch/", "//fixture/watch/deep/source/"),
        ] {
            let error = client_folder_preopens(&[
                grant("watch_folder", outer, true),
                grant("source", inner, false),
            ])
            .expect_err(&format!("{inner} inside {outer} must be refused"));
            assert_eq!(
                error.validation_reason().and_then(scryer_application::IntegrationReason::parse),
                Some(scryer_application::IntegrationReason::DownloadClientReadOnlyFolderInsideWritable)
            );
            assert_eq!(
                error.refusal_facts()[1],
                scryer_application::RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_FACT,
                    inner
                )
            );
        }

        let merged = client_folder_preopens(&[
            grant("source", "/fixture/shared/", false),
            grant("output", "/fixture/shared", true),
        ])
        .unwrap();
        assert_eq!(merged.len(), 1);
        assert!(merged[0].writable);
        assert_eq!(merged[0].guest_path, "/fixture/shared");

        let apart = client_folder_preopens(&[
            grant("output", "/fixture/watch", true),
            grant("source", "/fixture/watchers", false),
            grant("parent", "/fixture", false),
        ])
        .unwrap();
        assert_eq!(
            apart
                .iter()
                .map(|preopen| (preopen.guest_path.as_str(), preopen.writable))
                .collect::<Vec<_>>(),
            vec![
                ("/fixture/watch", true),
                ("/fixture/watchers", false),
                ("/fixture", false),
            ]
        );
    }

    /// A folder the plugin may write cannot lie inside another it may write,
    /// whichever setting comes first; folders beside each other are granted.
    #[test]
    fn a_writable_folder_inside_a_writable_one_is_refused() {
        use scryer_application::error_reasons::integration;

        let outer = grant("watch_folder", "/fixture/watch", true);
        let inner = grant("output", "//fixture/watch/deep/output/", true);
        for grants in [
            [outer.clone(), inner.clone()],
            [inner.clone(), outer.clone()],
        ] {
            let error = client_folder_preopens(&grants).expect_err("nested writable folders");
            assert_eq!(
                error.validation_reason(),
                Some("INTEGRATION_DOWNLOAD_CLIENT_WRITABLE_FOLDER_INSIDE_WRITABLE")
            );
            assert_eq!(
                error.refusal_facts(),
                &[
                    scryer_application::RefusalFact::new(
                        integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
                        "output"
                    ),
                    scryer_application::RefusalFact::new(
                        integration::DOWNLOAD_CLIENT_FOLDER_FACT,
                        "//fixture/watch/deep/output/"
                    ),
                ]
            );
        }

        let shared = client_folder_preopens(&[
            grant("watch_folder", "/fixture/shared", true),
            grant("output", "//fixture/shared/", true),
        ])
        .unwrap();
        assert_eq!(shared.len(), 1);
        assert_eq!(shared[0].guest_path, "/fixture/shared");

        let beside = client_folder_preopens(&[
            grant("watch_folder", "/fixture/watch", true),
            grant("output", "/fixture/watched", true),
        ])
        .unwrap();
        assert_eq!(beside.len(), 2);
    }

    fn saved_client(
        id: &str,
        config_json: serde_json::Value,
    ) -> scryer_domain::DownloadClientConfig {
        let now = chrono::Utc::now();
        scryer_domain::DownloadClientConfig {
            id: id.to_string(),
            name: format!("Fixture {id}"),
            client_type: "fixture-download-client".to_string(),
            config_json: config_json.to_string(),
            client_priority: 0,
            is_enabled: true,
            status: scryer_domain::DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            proxy_config_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// The loader opens each client's own saved folders: two clients of the
    /// same plugin, one whose watch folder is gone and one whose folders
    /// exist, each get exactly their own result.
    #[tokio::test(flavor = "multi_thread")]
    async fn the_loader_grants_each_client_its_own_saved_folders() {
        use scryer_application::error_reasons::integration;

        let root = tempfile::tempdir().expect("fixture root");
        let drop = root.path().join("drop");
        let watch = root.path().join("watch");
        std::fs::create_dir_all(&drop).unwrap();
        std::fs::create_dir_all(&watch).unwrap();
        let gone = root.path().join("gone").to_string_lossy().into_owned();
        let loaded =
            crate::loader::LoadedPlugin::from_owned(folder_descriptor(), fixture_component());
        let create = |config: &scryer_domain::DownloadClientConfig| {
            crate::loader::WasmDownloadClientPluginProvider::create_download_client(
                &loaded, config, None, None,
            )
            .expect("the fixture loads as a download client")
        };

        let missing = create(&saved_client(
            "client-missing",
            serde_json::json!({
                "torrent_folder": drop.to_string_lossy(),
                "watch_folder": gone,
            }),
        ));
        let present = create(&saved_client(
            "client-present",
            serde_json::json!({
                "torrent_folder": drop.to_string_lossy(),
                "watch_folder": watch.to_string_lossy(),
            }),
        ));

        let error = missing
            .test_connection()
            .await
            .expect_err("the gone watch folder refuses the test");
        assert_eq!(
            error
                .validation_reason()
                .and_then(scryer_application::IntegrationReason::parse),
            Some(scryer_application::IntegrationReason::DownloadClientFolderUnreachable)
        );
        assert_eq!(
            error.refusal_facts(),
            &[
                scryer_application::RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
                    "watch_folder"
                ),
                scryer_application::RefusalFact::new(
                    integration::DOWNLOAD_CLIENT_FOLDER_FACT,
                    gone.as_str()
                ),
            ]
        );
        assert_eq!(
            present
                .test_connection()
                .await
                .expect("this client's folders exist"),
            format!("host-call:{FIXTURE_STATE_VALUE}")
        );
    }

    /// Test Connection with a folder that is gone answers with the coded
    /// refusal before the plugin runs.
    #[tokio::test(flavor = "multi_thread")]
    async fn test_connection_reports_an_unreachable_folder_by_reason() {
        let root = tempfile::tempdir().expect("fixture root");
        let missing = root.path().join("gone").to_string_lossy().into_owned();
        let client = component_client_with_folders(
            fixture_component(),
            vec![grant("watch_folder", &missing, true)],
        );

        let error = client
            .test_connection()
            .await
            .expect_err("an unreachable folder must fail the test");

        assert_eq!(
            error
                .validation_reason()
                .and_then(scryer_application::IntegrationReason::parse),
            Some(scryer_application::IntegrationReason::DownloadClientFolderUnreachable)
        );
    }

    /// With its folders in place, the same client completes the exchange.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_component_client_runs_with_its_folders_open() {
        let root = tempfile::tempdir().expect("fixture root");
        let drop = root.path().join("drop");
        let watch = root.path().join("watch");
        std::fs::create_dir_all(&drop).unwrap();
        std::fs::create_dir_all(&watch).unwrap();
        let client = component_client_with_folders(
            fixture_component(),
            vec![
                grant("torrent_folder", &drop.to_string_lossy(), true),
                grant("watch_folder", &watch.to_string_lossy(), true),
            ],
        );

        let message = client
            .test_connection()
            .await
            .expect("the exchange completes with the folders open");

        assert_eq!(message, format!("host-call:{FIXTURE_STATE_VALUE}"));
    }

    /// A component client answers a real `DownloadClient` trait call through
    /// the component host, and the client-scoped `HostServices` reaches the
    /// guest: the value only exists in this client's host state.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_component_client_answers_through_the_component_host() {
        let client = component_client(fixture_component());

        let message = client
            .test_connection()
            .await
            .expect("the component client must complete a test-connection exchange");

        assert_eq!(message, format!("host-call:{FIXTURE_STATE_VALUE}"));
    }

    /// The client-scoped host survives between trait calls, so the session
    /// value a client stores on one operation is readable on the next — the
    /// cookie-persistence contract seen from the adapter rather than from the
    /// host.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_component_clients_host_state_survives_between_operations() {
        let client = component_client(fixture_component());

        client
            .test_connection()
            .await
            .expect("first exchange must succeed");
        let message = client
            .test_connection()
            .await
            .expect("second exchange must succeed");

        assert_eq!(message, format!("host-call:{FIXTURE_STATE_VALUE}"));
    }
}
