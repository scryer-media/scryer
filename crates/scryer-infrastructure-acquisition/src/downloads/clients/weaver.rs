use async_trait::async_trait;
use chrono::TimeZone;
use chrono::{DateTime, Utc};
use reqwest::multipart;
use scryer_application::disk::{Disk, Open, PathReading};
use scryer_application::weaver_link::{
    WeaverLinkAccess, WeaverLinkReason, WeaverLinkToken, WeaverLinks, WeaverTokenFailure,
    weaver_link_transport,
};
use scryer_application::{
    AppError, AppResult, DownloadClient, DownloadClientAddRequest, DownloadGrabResult,
    NullStagedNzbStore, PluginFailureReason, RateLimitCooldownAction, ResolvedDownloadArtifact,
    StagedNzbStore, plugin_codes,
};
use scryer_codec::json::{JsonError, JsonErrorKind};
use scryer_domain::{
    ClientJobProtocol, CompletedDownload, DestDirOrigin, DownloadClientConfig, DownloadContent,
    DownloadOutputShare, DownloadQueueItem, DownloadQueueState, PostedFileName,
};
use scryer_outbound_http::{
    OutboundHttpClient, OutboundHttpError, OutboundRequestError, RateLimitRegistry, RequestPolicy,
    generic_reqwest_client,
};
use scryer_plugin_sdk::PluginErrorCode;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio_util::io::ReaderStream;
use tracing::{debug, warn};

use super::{
    parse_download_client_config_json, read_config_string, resolve_download_client_base_url,
    resolve_staged_nzb_for_request,
};
use crate::error_reasons::{WeaverReplyReason, WeaverUnsupportedReason};
use crate::graphql::weaver as graphql_docs;

/// Newest history rows an unbounded Weaver history read takes.
///
/// Matches the poller's recent-activity page: the reads that used to ask for
/// everything (compat fallback 200) only ever had their newest page consumed.
const WEAVER_HISTORY_PAGE_SIZE: usize = 100;

/// How long Weaver's authorization server has for each answer.
const WEAVER_LINK_EXCHANGE_TIMEOUT: Duration = Duration::from_secs(10);

/// What every Weaver client built for one router shares.
#[derive(Clone, Default)]
pub struct WeaverShared {
    /// The versions Weavers reported, so each one's is not read with every
    /// request.
    pub versions: Arc<WeaverVersionCache>,
    /// The OAuth links. `None` leaves every client to its API key.
    pub links: Option<WeaverLinks>,
}

/// What a request to Weaver carries.
#[derive(Clone)]
pub(super) enum WeaverCredential {
    None,
    ApiKey(String),
    OAuthLink(WeaverLinkToken),
}

impl WeaverCredential {
    pub(super) fn bearer(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::ApiKey(api_key) => Some(api_key),
            Self::OAuthLink(token) => Some(token.expose()),
        }
    }
}

#[derive(Clone)]
pub struct WeaverDownloadClient {
    graphql_url: String,
    api_key: Option<String>,
    /// The way to this client's OAuth link. A link goes before the API key,
    /// also when it has stopped working.
    link: Option<WeaverLinkAccess>,
    outbound_http: OutboundHttpClient,
    staged_nzb_store: Arc<dyn StagedNzbStore>,
    staged_nzb_pipeline_limit: Arc<Semaphore>,
    versions: Arc<WeaverVersionCache>,
}

#[derive(Debug, Deserialize)]
struct GraphqlResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphqlError>>,
}

#[derive(Debug, Deserialize)]
struct GraphqlError {
    message: String,
    #[serde(default)]
    extensions: Option<GraphqlErrorExtensions>,
}

#[derive(Debug, Deserialize)]
struct GraphqlErrorExtensions {
    #[serde(default)]
    code: Option<String>,
}

/// Machine-readable reason Weaver attaches to a refused operation as
/// `extensions.code` (`weaver-server` `scheduler_graphql_error`). A document
/// or a variable its schema refuses carries no code, or its GraphQL library's
/// code for one: `RefusedBySchema`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WeaverErrorCode {
    NotFound,
    Conflict,
    /// The credential's scope does not cover the operation.
    Forbidden,
    /// The position given to an event stream is older than Weaver still holds.
    CursorExpired,
    /// Weaver's schema refused the document or a variable, before any
    /// resolver ran. The message says which field or type it does not have.
    RefusedBySchema,
    Other,
}

impl WeaverErrorCode {
    pub(super) fn from_extension(code: Option<&str>) -> Self {
        match code {
            Some("NOT_FOUND") => Self::NotFound,
            Some("CONFLICT") => Self::Conflict,
            Some("FORBIDDEN") => Self::Forbidden,
            Some("CURSOR_EXPIRED") => Self::CursorExpired,
            None | Some("GRAPHQL_VALIDATION_FAILED" | "BAD_USER_INPUT") => Self::RefusedBySchema,
            Some(_) => Self::Other,
        }
    }
}

scryer_application::reason_codes! {
    /// Codes Weaver sends in the JSON body of an HTTP refusal,
    /// `{"code", "error"}`, when it turns a request away before GraphQL runs.
    /// They are distinct from the GraphQL `extensions.code` above and from the
    /// schema features below.
    enum WeaverHttpRefusalCode {
        /// 401: an API key was sent and refused.
        InvalidApiKey => "INVALID_API_KEY",
        /// 401: no API key was sent.
        AuthenticationRequired => "AUTHENTICATION_REQUIRED",
        /// 403: a browser session failed its origin or CSRF binding.
        BrowserVerificationRequired => "BROWSER_VERIFICATION_REQUIRED",
    }
}

impl WeaverReplyReason {
    /// The failure as the rest of Scryer sees it.
    fn error(self, message: impl Into<String>) -> AppError {
        AppError::RepositoryFailed {
            message: message.into(),
            reason: self.code(),
        }
    }
}

/// The body Weaver sends with an HTTP refusal. Older Weavers send no body;
/// routes without a code send `{"error"}` alone.
#[derive(serde::Deserialize)]
struct WeaverHttpRefusal {
    code: Option<String>,
    error: Option<String>,
}

/// Compatibility features recognized from async-graphql's schema validator.
/// This is distinct from Weaver's runtime refusal codes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WeaverSchemaFeature {
    SystemMetrics,
    QueueItems,
    AttributeEquals,
    HistoryItem,
    HistoryItems,
    PostedFileNames,
    CompletedFiles,
    PasswordCandidates,
    SubmitNzbInput,
    SubmitInputArgument,
    SubmissionAccepted,
    SubmissionStatus,
    SubmissionMessage,
    SubmissionJobId,
    SubmissionErrorCode,
    PauseQueueItem,
    ResumeQueueItem,
    PasswordArgument,
    ReprocessJob,
    DeleteFiles,
    DeleteFilesVariable,
    RemoveHistoryItems,
    CancelQueueItem,
    /// `QueueItem.protocol`: a Weaver that holds only NZB jobs lacks it.
    Protocol,
    /// `QueueItem.torrent`: a Weaver without torrents lacks it.
    Torrent,
    SubmitTorrent,
    RemoveTorrent,
    TorrentRowUpdates,
    /// `QueueFilterInput.itemIds`: added to Weaver before torrents.
    QueueItemIds,
    /// `QueryRoot.version`: a Weaver without it cannot say whether it takes
    /// torrents, so it counts as older than they need.
    Version,
}

impl WeaverSchemaFeature {
    /// Whether this refusal means the Weaver no longer serves torrents, so
    /// the version it last reported is stale. `protocol` and `itemIds` are
    /// sent only in the documents chosen for a Weaver that takes torrents,
    /// and the queue and history ones select `protocol` before `torrent`.
    fn is_torrent_document(self) -> bool {
        matches!(
            self,
            Self::Torrent
                | Self::SubmitTorrent
                | Self::RemoveTorrent
                | Self::TorrentRowUpdates
                | Self::Protocol
                | Self::QueueItemIds
        )
    }
}

impl WeaverSchemaFeature {
    fn reason(self) -> WeaverUnsupportedReason {
        match self {
            Self::SystemMetrics => WeaverUnsupportedReason::SystemMetrics,
            Self::QueueItems => WeaverUnsupportedReason::QueueItems,
            Self::AttributeEquals => WeaverUnsupportedReason::AttributeEquals,
            Self::HistoryItem => WeaverUnsupportedReason::HistoryItem,
            Self::HistoryItems => WeaverUnsupportedReason::HistoryItems,
            Self::PostedFileNames => WeaverUnsupportedReason::PostedFileNames,
            Self::CompletedFiles => WeaverUnsupportedReason::CompletedFiles,
            Self::PasswordCandidates => WeaverUnsupportedReason::PasswordCandidates,
            Self::SubmitNzbInput => WeaverUnsupportedReason::SubmitNzbInput,
            Self::SubmitInputArgument => WeaverUnsupportedReason::SubmitInputArgument,
            Self::SubmissionAccepted => WeaverUnsupportedReason::SubmissionAccepted,
            Self::SubmissionStatus => WeaverUnsupportedReason::SubmissionStatus,
            Self::SubmissionMessage => WeaverUnsupportedReason::SubmissionMessage,
            Self::SubmissionJobId => WeaverUnsupportedReason::SubmissionJobId,
            Self::SubmissionErrorCode => WeaverUnsupportedReason::SubmissionErrorCode,
            Self::PauseQueueItem => WeaverUnsupportedReason::PauseQueueItem,
            Self::ResumeQueueItem => WeaverUnsupportedReason::ResumeQueueItem,
            Self::PasswordArgument => WeaverUnsupportedReason::PasswordArgument,
            Self::ReprocessJob => WeaverUnsupportedReason::ReprocessJob,
            Self::DeleteFiles => WeaverUnsupportedReason::DeleteFiles,
            Self::DeleteFilesVariable => WeaverUnsupportedReason::DeleteFilesVariable,
            Self::RemoveHistoryItems => WeaverUnsupportedReason::RemoveHistoryItems,
            Self::CancelQueueItem => WeaverUnsupportedReason::CancelQueueItem,
            Self::Protocol => WeaverUnsupportedReason::Protocol,
            Self::Torrent => WeaverUnsupportedReason::Torrent,
            Self::SubmitTorrent => WeaverUnsupportedReason::SubmitTorrent,
            Self::RemoveTorrent => WeaverUnsupportedReason::RemoveTorrent,
            Self::TorrentRowUpdates => WeaverUnsupportedReason::TorrentRowUpdates,
            Self::QueueItemIds => WeaverUnsupportedReason::QueueItemIds,
            Self::Version => WeaverUnsupportedReason::Version,
        }
    }
}

/// The sole owner of opaque third-party GraphQL validator diagnostics. Only a
/// refusal by the schema enters this compatibility path, never a runtime
/// error with a code of Weaver's own.
fn classify_weaver_schema_error(message: &str) -> Option<WeaverSchemaFeature> {
    let normalized = message.to_ascii_lowercase();
    let field = ["unknown field ", "cannot query field "]
        .into_iter()
        .find_map(|prefix| normalized.split_once(prefix).map(|(_, tail)| tail))
        .and_then(|tail| {
            tail.trim_start()
                .trim_start_matches('"')
                .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
                .next()
        });
    if let Some(field) = field {
        // Match the complete GraphQL identifier so historyItems cannot be
        // mistaken for historyItem, including diagnostics without quotes.
        return match field {
            "systemmetrics" => Some(WeaverSchemaFeature::SystemMetrics),
            "queueitems" => Some(WeaverSchemaFeature::QueueItems),
            "attributeequals" => Some(WeaverSchemaFeature::AttributeEquals),
            "historyitem" => Some(WeaverSchemaFeature::HistoryItem),
            "historyitems" => Some(WeaverSchemaFeature::HistoryItems),
            "postedfilenames" => Some(WeaverSchemaFeature::PostedFileNames),
            "completedfiles" => Some(WeaverSchemaFeature::CompletedFiles),
            "passwordcandidates" => Some(WeaverSchemaFeature::PasswordCandidates),
            "accepted" => Some(WeaverSchemaFeature::SubmissionAccepted),
            "status" => Some(WeaverSchemaFeature::SubmissionStatus),
            "message" => Some(WeaverSchemaFeature::SubmissionMessage),
            "jobid" => Some(WeaverSchemaFeature::SubmissionJobId),
            "errorcode" => Some(WeaverSchemaFeature::SubmissionErrorCode),
            "pausequeueitem" => Some(WeaverSchemaFeature::PauseQueueItem),
            "resumequeueitem" => Some(WeaverSchemaFeature::ResumeQueueItem),
            "reprocessjob" => Some(WeaverSchemaFeature::ReprocessJob),
            "removehistoryitems" => Some(WeaverSchemaFeature::RemoveHistoryItems),
            "cancelqueueitem" => Some(WeaverSchemaFeature::CancelQueueItem),
            "protocol" => Some(WeaverSchemaFeature::Protocol),
            "torrent" => Some(WeaverSchemaFeature::Torrent),
            "submittorrent" => Some(WeaverSchemaFeature::SubmitTorrent),
            "removetorrent" => Some(WeaverSchemaFeature::RemoveTorrent),
            "torrentrowupdates" => Some(WeaverSchemaFeature::TorrentRowUpdates),
            "itemids" => Some(WeaverSchemaFeature::QueueItemIds),
            "version" => Some(WeaverSchemaFeature::Version),
            _ => None,
        };
    }
    [
        (
            "unknown type \"submitnzbinput\"",
            WeaverSchemaFeature::SubmitNzbInput,
        ),
        (
            "unknown argument \"input\"",
            WeaverSchemaFeature::SubmitInputArgument,
        ),
        (
            "unknown argument \"password\"",
            WeaverSchemaFeature::PasswordArgument,
        ),
        (
            "unknown argument \"deletefiles\"",
            WeaverSchemaFeature::DeleteFiles,
        ),
        (
            "variable \"$deletefiles\"",
            WeaverSchemaFeature::DeleteFilesVariable,
        ),
        (
            "unknown type \"submittorrentinput\"",
            WeaverSchemaFeature::SubmitTorrent,
        ),
        // The torrent documents spread a fragment on `Torrent`; a Weaver
        // without torrents may report the unknown type before the field.
        ("unknown type \"torrent\"", WeaverSchemaFeature::Torrent),
    ]
    .into_iter()
    .find_map(|(needle, feature)| normalized.contains(needle).then_some(feature))
}

/// One GraphQL-level refusal from Weaver, kept typed so callers route on the
/// server's code rather than its prose.
#[derive(Debug)]
struct WeaverRefusal {
    code: WeaverErrorCode,
    schema_feature: Option<WeaverSchemaFeature>,
    message: String,
}

/// Failure of one Weaver request: the server answered and refused, or the
/// request never produced a usable GraphQL answer.
#[derive(Debug)]
enum WeaverRequestError {
    Refused(WeaverRefusal),
    /// The answer is not JSON, or not of the shape asked for.
    Unreadable(JsonError),
    Failed(AppError),
}

impl WeaverRequestError {
    fn refused_with(&self, code: WeaverErrorCode) -> bool {
        matches!(self, Self::Refused(refusal) if refusal.code == code)
    }

    fn is_schema_error(&self, feature: WeaverSchemaFeature) -> bool {
        matches!(self, Self::Refused(refusal) if refusal.schema_feature == Some(feature))
    }
}

impl std::fmt::Display for WeaverRequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "weaver GraphQL error: {}", refusal.message),
            Self::Unreadable(error) => {
                write!(f, "weaver returned non-json response: {error}")
            }
            Self::Failed(error) => write!(f, "{error}"),
        }
    }
}

impl From<AppError> for WeaverRequestError {
    fn from(error: AppError) -> Self {
        Self::Failed(error)
    }
}

impl From<WeaverRequestError> for AppError {
    fn from(error: WeaverRequestError) -> Self {
        match error {
            WeaverRequestError::Refused(refusal) => {
                let message = format!("weaver GraphQL error: {}", refusal.message);
                match (refusal.schema_feature, refusal.code) {
                    (Some(feature), _) => AppError::RepositoryFailed {
                        message,
                        reason: feature.reason().code(),
                    },
                    // Weaver named the condition, so it travels typed. A
                    // refusal without a code Scryer knows stays unclassified.
                    (None, WeaverErrorCode::NotFound) => AppError::native_client_failed(
                        PluginFailureReason::from_code(&PluginErrorCode::from(
                            plugin_codes::ITEM_NOT_FOUND,
                        )),
                        message,
                    ),
                    (None, WeaverErrorCode::Conflict) => {
                        AppError::native_client_failed(PluginFailureReason::Permanent, message)
                    }
                    // Only the event subscription sends a position, and it
                    // reads the code itself; an HTTP request has none to drop.
                    (None, WeaverErrorCode::CursorExpired) => AppError::Repository(message),
                    // A refusal by the schema that names no feature Scryer
                    // has a fallback for.
                    (None, WeaverErrorCode::RefusedBySchema) => AppError::Repository(message),
                    (None, WeaverErrorCode::Forbidden | WeaverErrorCode::Other) => {
                        AppError::Repository(message)
                    }
                }
            }
            unreadable @ WeaverRequestError::Unreadable(_) => {
                WeaverReplyReason::Unreadable.error(unreadable.to_string())
            }
            WeaverRequestError::Failed(error) => error,
        }
    }
}

struct GraphqlMultipartUploadRequest<'a> {
    request_label: &'static str,
    query: &'a str,
    variables: Value,
    upload_variable_path: &'a str,
    filename: String,
    upload: MultipartUploadBody<'a>,
    content_type: &'a str,
}

/// What one multipart upload streams: a staged file on disk (an NZB), or
/// bytes already held (a torrent's metainfo).
#[derive(Clone, Copy)]
enum MultipartUploadBody<'a> {
    File { path: &'a std::path::Path, len: u64 },
    Bytes(&'a [u8]),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaverAttribute {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaverAttention {
    #[serde(default)]
    pub code: Option<String>,
    pub message: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum WeaverQueueState {
    #[serde(rename = "QUEUED")]
    Queued,
    #[serde(rename = "DOWNLOADING")]
    Downloading,
    #[serde(rename = "CHECKING")]
    Checking,
    #[serde(rename = "FINALIZING_DOWNLOAD")]
    FinalizingDownload,
    #[serde(rename = "VERIFYING")]
    Verifying,
    #[serde(rename = "FETCHING_REPAIR_DATA")]
    FetchingRepairData,
    #[serde(rename = "QUEUED_REPAIR")]
    QueuedRepair,
    #[serde(rename = "REPAIRING")]
    Repairing,
    #[serde(rename = "QUEUED_EXTRACT")]
    QueuedExtract,
    #[serde(rename = "EXTRACTING")]
    Extracting,
    #[serde(rename = "POST_PROCESSING")]
    PostProcessing,
    #[serde(rename = "MOVING")]
    Moving,
    #[serde(rename = "FINALIZING")]
    Finalizing,
    #[serde(rename = "COMPLETE", alias = "COMPLETED")]
    Completed,
    #[serde(rename = "FAILED")]
    Failed,
    #[serde(rename = "PAUSED")]
    Paused,
    /// A torrent that is complete and uploading. Whether its content can be
    /// imported is the torrent's `contentReady`, not this state.
    #[serde(rename = "SEEDING")]
    Seeding,
    /// A magnet whose metadata is still being fetched.
    #[serde(rename = "FETCHING_METADATA")]
    FetchingMetadata,
    /// A torrent whose files are being checked against its pieces.
    #[serde(rename = "CHECKING_FILES")]
    CheckingFiles,
    /// A torrent that cannot make progress (no peers, or a certificate it
    /// needs). Still active work, never terminal.
    #[serde(rename = "STALLED")]
    Stalled,
    /// Any state this build of scryer does not know about.
    ///
    /// Without this catch-all a single job in a state added by a newer weaver
    /// fails the whole `Vec<WeaverQueueItem>` page, so `list_queue` returns an
    /// error and the bridge loses its queue view entirely. Unknown states are
    /// deliberately treated as still-active work — never as terminal.
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaverQueueItem {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub original_title: Option<String>,
    pub state: WeaverQueueState,
    pub error: Option<String>,
    pub progress_percent: f64,
    pub total_bytes: u64,
    pub category: Option<String>,
    pub attributes: Vec<WeaverAttribute>,
    pub client_request_id: Option<String>,
    pub output_dir: Option<String>,
    /// Where on a network share the finished job is. Selected only from a
    /// Weaver that reports it ([`MIN_WEAVER_OUTPUT_SHARE_VERSION`]).
    #[serde(default)]
    pub output_share: Option<WeaverOutputShare>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub attention: Option<WeaverAttention>,
    #[serde(default)]
    pub posted_file_names: Vec<WeaverPostedFileName>,
    /// Selected only from a Weaver that reports it (`WeaverSchemaFeature::Protocol`).
    #[serde(default)]
    pub protocol: Option<WeaverProtocol>,
    /// The job's torrent; `None` for an NZB job and from a Weaver without
    /// torrents.
    #[serde(default)]
    pub torrent: Option<WeaverTorrent>,
}

impl WeaverQueueItem {
    /// The job is a torrent: Weaver says so, or it carries a torrent row.
    pub fn is_torrent(&self) -> bool {
        self.protocol == Some(WeaverProtocol::Torrent) || self.torrent.is_some()
    }
}

/// A finished job's folder on a network share, as Weaver names it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WeaverOutputShare {
    /// Weaver's own id for the share.
    pub share_id: i64,
    pub host: String,
    pub share: String,
    /// The job's folder inside the share, separated by `/`.
    pub path: String,
}

impl From<&WeaverOutputShare> for DownloadOutputShare {
    fn from(location: &WeaverOutputShare) -> Self {
        Self {
            share_id: location.share_id,
            host: location.host.clone(),
            share: location.share.clone(),
            path: location.path.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum WeaverProtocol {
    #[serde(rename = "NZB")]
    Nzb,
    #[serde(rename = "TORRENT")]
    Torrent,
    /// A protocol a newer Weaver added; read as neither family.
    #[serde(other)]
    Unknown,
}

/// The fields of Weaver's `Torrent` the queue snapshot, the seeding gate and
/// the import read. Nothing else is selected.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WeaverTorrent {
    pub id: u64,
    #[serde(default)]
    pub infohash_v1: Option<String>,
    pub private: bool,
    pub ratio: f64,
    pub uploaded_bytes: i64,
    pub seeding_seconds: i64,
    #[serde(default)]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub storage_dir: Option<String>,
    pub seeding_goal_met: bool,
    pub content_ready: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaverPostedFileName {
    pub name: String,
    pub posted_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SystemMetricsPayload {
    _system_metrics: MinimalMetrics,
}

#[derive(Debug, Deserialize)]
struct VersionPayload {
    version: String,
}

/// The oldest Weaver Scryer sends torrents to. Torrent jobs are read through
/// `Torrent.infohashV1`, which Weaver serves from 0.17.6. An older Weaver
/// keeps taking NZBs, read with the documents that select no torrent fields.
const MIN_WEAVER_TORRENT_VERSION: (u64, u64, u64) = (0, 17, 6);

/// The oldest Weaver that reports the network share a finished job was sent
/// to (`outputShare`). An older one refuses the field, so it is never asked.
const MIN_WEAVER_OUTPUT_SHARE_VERSION: (u64, u64, u64) = (0, 18, 2);

/// The queue, history and subscription documents a Weaver is read with,
/// chosen by the version it reports.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum WeaverDocuments {
    /// Older than [`MIN_WEAVER_TORRENT_VERSION`], or its version cannot be
    /// read: no torrent field is selected and every row is an NZB.
    NzbOnly,
    /// Takes torrents, but does not report a job's network share.
    #[default]
    Torrents,
    /// Takes torrents and reports a job's network share.
    TorrentsAndOutputShare,
}

impl WeaverDocuments {
    fn for_version(reported: Option<&str>) -> Self {
        if weaver_version_is_at_least(reported, MIN_WEAVER_OUTPUT_SHARE_VERSION) {
            Self::TorrentsAndOutputShare
        } else if weaver_version_takes_torrents(reported) {
            Self::Torrents
        } else {
            Self::NzbOnly
        }
    }
}

/// How long a Weaver's reported version is reused before it is read again.
const WEAVER_VERSION_TTL: Duration = Duration::from_secs(300);

/// The version each Weaver last reported, by GraphQL endpoint. The router
/// shares one across the clients it builds, so the version is read once per
/// [`WEAVER_VERSION_TTL`] rather than with every request.
#[derive(Debug, Default)]
pub struct WeaverVersionCache {
    entries:
        std::sync::Mutex<std::collections::HashMap<String, (Option<String>, std::time::Instant)>>,
}

impl WeaverVersionCache {
    /// The remembered reading, `Some(None)` for a Weaver that answered
    /// without a version.
    fn get(&self, endpoint: &str) -> Option<Option<String>> {
        let entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        entries
            .get(endpoint)
            .filter(|(_, read_at)| read_at.elapsed() < WEAVER_VERSION_TTL)
            .map(|(reported, _)| reported.clone())
    }

    /// The last reading, however old. A failed read falls back to it
    /// without renewing it.
    fn last_known(&self, endpoint: &str) -> Option<Option<String>> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(endpoint)
            .map(|(reported, _)| reported.clone())
    }

    fn put(&self, endpoint: &str, reported: Option<String>) {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(endpoint.to_string(), (reported, std::time::Instant::now()));
    }

    fn forget(&self, endpoint: &str) {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(endpoint);
    }
}

/// `major.minor.patch` from the version Weaver reports, without its
/// pre-release or build suffix.
fn parse_weaver_version(reported: &str) -> Option<(u64, u64, u64)> {
    let core = reported.trim().trim_start_matches('v');
    let core = core.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let version = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(version)
}

/// Whether a Weaver reporting this version takes torrents.
fn weaver_version_takes_torrents(reported: Option<&str>) -> bool {
    weaver_version_is_at_least(reported, MIN_WEAVER_TORRENT_VERSION)
}

/// Whether a reported version is `minimum` or newer. A version that is
/// missing or cannot be read as a release number counts as older.
fn weaver_version_is_at_least(reported: Option<&str>, minimum: (u64, u64, u64)) -> bool {
    let Some(reported) = reported else {
        return false;
    };
    let Some(version) = parse_weaver_version(reported) else {
        return false;
    };
    // A pre-release comes before its release: 0.17.6-rc.1 is older than 0.17.6.
    let pre_release = reported
        .split('+')
        .next()
        .is_some_and(|core| core.contains('-'));
    if pre_release {
        version > minimum
    } else {
        version >= minimum
    }
}

/// The refusal of a torrent for a Weaver older than
/// [`MIN_WEAVER_TORRENT_VERSION`], or one whose version cannot be read.
fn weaver_torrent_refusal(reported: Option<&str>) -> Option<AppError> {
    if weaver_version_takes_torrents(reported) {
        return None;
    }
    let (major, minor, patch) = MIN_WEAVER_TORRENT_VERSION;
    let required = format!("{major}.{minor}.{patch}");
    let reported = reported.map(str::trim).filter(|value| !value.is_empty());
    let message = match reported {
        Some(reported) => format!(
            "Torrents need Weaver {required} or newer; this Weaver reports version {reported}"
        ),
        None => format!(
            "Torrents need Weaver {required} or newer; this Weaver's version could not be read"
        ),
    };
    let mut facts = vec![scryer_application::RefusalFact::new(
        crate::error_reasons::WEAVER_REQUIRED_VERSION_FACT,
        required,
    )];
    if let Some(reported) = reported {
        facts.push(scryer_application::RefusalFact::new(
            crate::error_reasons::WEAVER_REPORTED_VERSION_FACT,
            reported,
        ));
    }
    Some(AppError::validation_refused_with_facts(
        crate::error_reasons::WeaverUnsupportedReason::Version,
        message,
        facts,
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MinimalMetrics {
    _bytes_downloaded: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueItemsPayload {
    queue_items: Vec<WeaverQueueItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryItemsPayload {
    history_items: Vec<WeaverQueueItem>,
}

/// One `historyItem(id:)` lookup.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryItemPayload {
    #[serde(default)]
    history_item: HistoryItemSlot,
}

/// The `historyItem` field of a lookup, told apart by presence: a missing
/// field is a malformed answer, `null` means Weaver holds no such job.
#[derive(Debug, Default)]
enum HistoryItemSlot {
    #[default]
    Missing,
    Absent,
    Item(Box<WeaverQueueItem>),
}

impl<'de> Deserialize<'de> for HistoryItemSlot {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(
            match Option::<WeaverQueueItem>::deserialize(deserializer)? {
                None => Self::Absent,
                Some(item) => Self::Item(Box::new(item)),
            },
        )
    }
}

/// Names the `historyItem` answer in the error for one of the wrong shape.
fn history_item_error(error: WeaverRequestError) -> AppError {
    match error {
        WeaverRequestError::Unreadable(error) if error.kind() == JsonErrorKind::Data => {
            WeaverReplyReason::Unreadable
                .error(format!("invalid weaver historyItem response: {error}"))
        }
        other => other.into(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PostedFileNamesPayload {
    history_item: Option<PostedFileNamesItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PostedFileNamesItem {
    #[serde(default)]
    posted_file_names: Vec<WeaverPostedFileName>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompletedFilesPayload {
    completed_files: Option<CompletedFilesPage>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompletedFilesPage {
    output_dir: String,
    files: Vec<CompletedFileRow>,
    next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompletedFileRow {
    relative_path: String,
}

/// Weaver's own ceiling for one `completedFiles` page.
const COMPLETED_FILES_PAGE: usize = 5_000;
/// Past this many pages a torrent's list is not read on: its folder then
/// counts as one Weaver cannot tell apart.
const MAX_COMPLETED_FILES_PAGES: usize = 4;

/// Where a file list's folder lies as seen from the completed row's: nothing
/// when they are one folder, else the prefix its paths take. `None` when the
/// list is about another place.
fn completed_files_prefix(output_dir: &str, completed: &CompletedDownload) -> Option<String> {
    if scryer_application::completed_download_path_is_settled_here(completed) {
        // The row's path is this host's spelling of the folder Weaver named.
        return Some(String::new());
    }
    let trimmed = |path: &str| path.trim().trim_end_matches(['/', '\\']).replace('\\', "/");
    let (listed, row) = (trimmed(output_dir), trimmed(&completed.dest_dir));
    let below = listed.strip_prefix(&row)?;
    if below.is_empty() {
        Some(String::new())
    } else {
        below.strip_prefix('/').map(|below| format!("{below}/"))
    }
}

const TARGETED_HISTORY_FALLBACK_LIMIT: usize = 100;
const SCRYER_TITLE_ID_ATTRIBUTE_KEY: &str = "*scryer_title_id";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PublishedJobsPayload {
    jobs: Vec<PublishedWeaverJob>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PublishedWeaverJob {
    id: u64,
    name: String,
    #[serde(default)]
    original_title: Option<String>,
    status: WeaverQueueState,
    error: Option<String>,
    progress_percent: f64,
    total_bytes: u64,
    category: Option<String>,
    metadata: Vec<WeaverAttribute>,
    output_dir: Option<String>,
    created_at: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmissionPayload {
    submit_nzb: SubmissionResultPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitTorrentPayload {
    submit_torrent: SubmitTorrentResultPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitTorrentResultPayload {
    status: WeaverSubmitTorrentStatus,
    torrent: SubmittedTorrentPayload,
}

/// Weaver's `SubmitTorrentStatus`. A status this build does not know is
/// refused as an unavailable submit rather than guessed at.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum WeaverSubmitTorrentStatus {
    Accepted,
    IdempotentReplay,
    Duplicate,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmittedTorrentPayload {
    /// The torrent's job id.
    id: u64,
    #[serde(default)]
    infohash_v1: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueItemProtocolPayload {
    queue_items: Vec<QueueItemProtocolRow>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueItemProtocolRow {
    id: u64,
    #[serde(default)]
    protocol: Option<WeaverProtocol>,
}

/// The torrent a request carries, in the shape `TorrentSourceInput` takes.
enum WeaverTorrentSource<'a> {
    Metainfo {
        bytes: &'a [u8],
        file_name: Option<&'a str>,
        info_hash_hint: Option<&'a str>,
    },
    Magnet {
        uri: &'a str,
        info_hash_hint: Option<&'a str>,
    },
}

impl<'a> WeaverTorrentSource<'a> {
    fn from_request(request: &'a DownloadClientAddRequest) -> Option<Self> {
        match request.resolved_download_artifact.as_ref()? {
            ResolvedDownloadArtifact::TorrentFile {
                bytes,
                file_name,
                info_hash_hint,
                ..
            } => Some(Self::Metainfo {
                bytes,
                file_name: file_name.as_deref(),
                info_hash_hint: info_hash_hint.as_deref(),
            }),
            ResolvedDownloadArtifact::Magnet {
                uri,
                info_hash_hint,
            } => Some(Self::Magnet {
                uri,
                info_hash_hint: info_hash_hint.as_deref(),
            }),
            ResolvedDownloadArtifact::Nzb { .. } => None,
        }
    }

    fn info_hash_hint(&self) -> Option<&'a str> {
        match self {
            Self::Metainfo { info_hash_hint, .. } | Self::Magnet { info_hash_hint, .. } => {
                *info_hash_hint
            }
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmissionResultPayload {
    accepted: bool,
    /// Weaver's `SubmissionStatus`. Kept as a string rather than an enum so a
    /// Weaver that adds a new variant does not fail deserialization here.
    /// `Option` because older Weavers do not select it (see the compat path).
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    error_code: Option<String>,
    /// Always populated by Weaver alongside a submission outcome, including the
    /// PARKED case that returns no `item`.
    #[serde(default)]
    job_id: Option<u64>,
    item: Option<SubmissionQueueItemPayload>,
}

scryer_application::reason_codes! {
    /// The statuses in Weaver's `SubmissionStatus` that Scryer acts on. Any
    /// other status is decided by `accepted` alone.
    enum WeaverSubmissionStatus {
        /// Weaver returns `accepted: false` for EXACTLY ONE status —
        /// `IDEMPOTENT_REPLAY` — and that status means the submission already
        /// succeeded earlier: the job exists, and Weaver hands back its live
        /// `item`/`jobId`. Scryer sends a `clientRequestId` on every submit, so
        /// any resubmission of the same release (retry after a blip, RSS
        /// re-grab, interactive re-grab) lands here.
        ///
        /// Treating it as a failure loses a grab that actually worked — Scryer
        /// never tracks or imports the download while Weaver happily runs it —
        /// and the resulting failover can push the same release into a second
        /// client as a duplicate.
        IdempotentReplay => "IDEMPOTENT_REPLAY",
        /// A semantic-duplicate candidate held pending resolution. Weaver
        /// reports `accepted: true` but deliberately returns no `item`, so
        /// keying off `item` alone turned this into a hard error too; `jobId`
        /// is always populated.
        Parked => "PARKED",
        /// Duplicate detection refused the submission outright: an equivalent
        /// job (same article layout) already exists on the Weaver side.
        /// Terminal for this release — retrying or failing over to another
        /// client only duplicates the download.
        Blocked => "BLOCKED",
    }
}

scryer_application::reason_codes! {
    /// The error codes on a Weaver submission that Scryer acts on.
    enum WeaverSubmissionErrorCode {
        /// The submission was refused as a duplicate of a job Weaver holds.
        DuplicateBlocked => "DUPLICATE_BLOCKED",
    }
}

impl WeaverSubmissionStatus {
    /// The status Weaver sent, whatever its case; `None` for one Scryer does
    /// not act on.
    fn read(status: &str) -> Option<Self> {
        Self::parse(&status.trim().to_ascii_uppercase())
    }
}

impl WeaverSubmissionErrorCode {
    /// The error code Weaver sent, whatever its case; `None` for one Scryer
    /// does not act on.
    fn read(code: &str) -> Option<Self> {
        Self::parse(&code.trim().to_ascii_uppercase())
    }
}

impl SubmissionResultPayload {
    fn status_is(&self, expected: WeaverSubmissionStatus) -> bool {
        self.status
            .as_deref()
            .and_then(WeaverSubmissionStatus::read)
            == Some(expected)
    }

    fn error_code_is(&self, expected: WeaverSubmissionErrorCode) -> bool {
        self.error_code
            .as_deref()
            .and_then(WeaverSubmissionErrorCode::read)
            == Some(expected)
    }

    /// The queue item id, falling back to `jobId` for statuses that carry a job
    /// without an item (PARKED).
    fn resolved_job_id(&self) -> Option<u64> {
        self.item.as_ref().map(|item| item.id).or(self.job_id)
    }

    /// Weaver's own reason, for operators. Without this the only thing Scryer
    /// could report was "did not accept the submission", which is why this
    /// defect stayed invisible in logs.
    fn rejection_detail(&self) -> String {
        let mut parts = Vec::new();
        if let Some(status) = self
            .status
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            parts.push(format!("status={status}"));
        }
        if let Some(code) = self
            .error_code
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            parts.push(format!("errorCode={code}"));
        }
        if let Some(message) = self
            .message
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            parts.push(format!("message={message}"));
        }
        if parts.is_empty() {
            "weaver reported no reason".to_string()
        } else {
            parts.join(" ")
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmissionQueueItemPayload {
    id: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PublishedSubmissionPayload {
    submit_nzb: PublishedSubmissionJobPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PublishedSubmissionJobPayload {
    id: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueCommandAckPayload {
    success: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PauseQueueItemPayload {
    pause_queue_item: QueueCommandAckPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResumeQueueItemPayload {
    resume_queue_item: QueueCommandAckPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CancelQueueItemPayload {
    cancel_queue_item: QueueCommandAckPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoveHistoryItemsPayload {
    remove_history_items: HistoryCommandAckPayload,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryCommandAckPayload {
    success: bool,
}

#[derive(Debug, Deserialize)]
struct PublishedBoolPayload {
    #[serde(default)]
    pause_job: Option<bool>,
    #[serde(default)]
    resume_job: Option<bool>,
    #[serde(default)]
    cancel_job: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct PublishedDeleteHistoryPayload {
    delete_history_batch: Vec<u64>,
}

impl WeaverDownloadClient {
    pub fn new(base_url: String, api_key: Option<String>) -> Self {
        Self::with_staged_nzb_store(
            base_url,
            api_key,
            Arc::new(NullStagedNzbStore),
            Arc::new(Semaphore::new(4)),
        )
    }

    pub fn with_staged_nzb_store(
        base_url: String,
        api_key: Option<String>,
        staged_nzb_store: Arc<dyn StagedNzbStore>,
        staged_nzb_pipeline_limit: Arc<Semaphore>,
    ) -> Self {
        let base = base_url.trim_end_matches('/').to_string();
        let graphql_url = format!("{base}/graphql");
        let http_client = generic_reqwest_client();
        Self {
            graphql_url,
            api_key,
            link: None,
            outbound_http: OutboundHttpClient::new(http_client.clone(), RateLimitRegistry::new()),
            staged_nzb_store,
            staged_nzb_pipeline_limit,
            versions: Arc::new(WeaverVersionCache::default()),
        }
    }

    /// Share the versions Weavers reported with the other clients built for
    /// the same router, so each Weaver's version is read once per
    /// [`WEAVER_VERSION_TTL`].
    pub fn with_version_cache(mut self, versions: Arc<WeaverVersionCache>) -> Self {
        self.versions = versions;
        self
    }

    /// Remember the version this Weaver reports without asking it.
    #[cfg(test)]
    pub(crate) fn with_reported_version(self, reported: Option<&str>) -> Self {
        self.versions
            .put(&self.graphql_url, reported.map(str::to_string));
        self
    }

    /// Replace the egress client, so an operator-assigned proxy carries this
    /// client's traffic. Applied after construction because every existing
    /// call site builds the default client and only the router knows whether a
    /// proxy is assigned.
    pub fn with_http_client(mut self, http_client: reqwest::Client) -> Self {
        self.outbound_http = OutboundHttpClient::new(http_client, RateLimitRegistry::new());
        self
    }

    /// Use the link the download client `client_id` has among `links`, if any.
    /// Tokens are exchanged over the client's own route.
    pub fn linked_through(
        self,
        links: &WeaverLinks,
        client_id: &str,
        proxy: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<Self> {
        let http = weaver_link_transport(proxy, WEAVER_LINK_EXCHANGE_TIMEOUT)?;
        let base_url = self
            .graphql_url
            .strip_suffix("/graphql")
            .unwrap_or(&self.graphql_url);
        let access = links.access(client_id, base_url, http);
        Ok(self.with_link(access))
    }

    pub fn with_link(mut self, link: WeaverLinkAccess) -> Self {
        self.link = Some(link);
        self
    }

    pub fn from_config(config: &DownloadClientConfig) -> AppResult<Self> {
        Self::from_config_with_staged_nzb_store(
            config,
            Arc::new(NullStagedNzbStore),
            Arc::new(Semaphore::new(4)),
        )
    }

    pub fn from_config_with_staged_nzb_store(
        config: &DownloadClientConfig,
        staged_nzb_store: Arc<dyn StagedNzbStore>,
        staged_nzb_pipeline_limit: Arc<Semaphore>,
    ) -> AppResult<Self> {
        let parsed_config = parse_download_client_config_json(&config.config_json)?;
        let base_url = resolve_download_client_base_url(&parsed_config).ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::DownloadClientReason::BaseUrlInvalid,
                format!("download client {} has no valid base URL", config.id),
            )
        })?;
        let api_key = read_config_string(&parsed_config, &["api_key", "apiKey", "apikey"]);
        Ok(Self::with_staged_nzb_store(
            base_url,
            api_key,
            staged_nzb_store,
            staged_nzb_pipeline_limit,
        ))
    }

    pub fn graphql_url(&self) -> &str {
        &self.graphql_url
    }

    pub fn api_key(&self) -> Option<&str> {
        self.api_key.as_deref()
    }

    /// Derive the WebSocket URL from the HTTP GraphQL endpoint.
    pub fn ws_url(&self) -> String {
        let url = self
            .graphql_url
            .replace("https://", "wss://")
            .replace("http://", "ws://");
        format!("{url}/ws")
    }

    /// The credential to send now. A link that cannot give a token is an
    /// error: its client never falls back to the saved API key by itself.
    pub(super) async fn credential(&self) -> AppResult<WeaverCredential> {
        if let Some(link) = &self.link
            && let Some(token) = link
                .token()
                .await
                .map_err(WeaverTokenFailure::into_app_error)?
        {
            return Ok(WeaverCredential::OAuthLink(token));
        }
        Ok(match &self.api_key {
            Some(api_key) => WeaverCredential::ApiKey(api_key.clone()),
            None => WeaverCredential::None,
        })
    }

    /// The credential to repeat a request with after Weaver answered `status`
    /// to `used`: a refreshed access token when a link's was refused. `None`
    /// when the answer stands.
    async fn credential_after(
        &self,
        status: reqwest::StatusCode,
        used: &WeaverCredential,
    ) -> AppResult<Option<WeaverCredential>> {
        match (&self.link, used) {
            (Some(link), WeaverCredential::OAuthLink(token))
                if status == reqwest::StatusCode::UNAUTHORIZED =>
            {
                Ok(link
                    .token_after(token)
                    .await
                    .map_err(WeaverTokenFailure::into_app_error)?
                    .map(WeaverCredential::OAuthLink))
            }
            _ => Ok(None),
        }
    }

    /// Whether `credential` is an access token at the end of its life, which
    /// is when Weaver closes the socket opened with it.
    pub(super) fn is_spent(&self, credential: &WeaverCredential) -> bool {
        match (&self.link, credential) {
            (Some(link), WeaverCredential::OAuthLink(token)) => link.is_spent(token),
            _ => false,
        }
    }

    fn with_auth_headers(
        request: reqwest::RequestBuilder,
        credential: &WeaverCredential,
    ) -> reqwest::RequestBuilder {
        match credential.bearer() {
            Some(bearer) => request.header("Authorization", format!("Bearer {bearer}")),
            None => request,
        }
    }

    async fn graphql_request<T>(&self, query: &str, variables: Value) -> AppResult<T>
    where
        T: DeserializeOwned,
    {
        self.graphql_request_with_policy(
            self.read_policy("weaver_graphql_request"),
            query,
            variables,
        )
        .await
    }

    /// A read whose answer grows with what Weaver holds: a queue or history
    /// page, a job list, a job's posted files.
    async fn graphql_listing<T>(&self, query: &str, variables: Value) -> AppResult<T>
    where
        T: DeserializeOwned,
    {
        self.graphql_request_bounded(
            self.read_policy("weaver_graphql_request"),
            query,
            variables,
            WeaverAnswer::Listing,
        )
        .await
        .map_err(AppError::from)
    }

    async fn graphql_request_with_policy<T>(
        &self,
        policy: RequestPolicy,
        query: &str,
        variables: Value,
    ) -> AppResult<T>
    where
        T: DeserializeOwned,
    {
        self.graphql_request_typed(policy, query, variables)
            .await
            .map_err(AppError::from)
    }

    /// Same request, but a refusal keeps Weaver's error code so the caller
    /// can route on it.
    async fn graphql_request_typed<T>(
        &self,
        policy: RequestPolicy,
        query: &str,
        variables: Value,
    ) -> Result<T, WeaverRequestError>
    where
        T: DeserializeOwned,
    {
        self.graphql_request_bounded(policy, query, variables, WeaverAnswer::Single)
            .await
    }

    async fn graphql_request_bounded<T>(
        &self,
        policy: RequestPolicy,
        query: &str,
        variables: Value,
        answer: WeaverAnswer,
    ) -> Result<T, WeaverRequestError>
    where
        T: DeserializeOwned,
    {
        let payload = json!({ "query": query, "variables": variables });

        let mut credential = self.credential().await?;
        let mut response = self
            .send_graphql(policy.clone(), &payload, &credential)
            .await?;
        if let Some(fresh) = self
            .credential_after(response.status(), &credential)
            .await?
        {
            response = self.send_graphql(policy, &payload, &fresh).await?;
            refuse_unaccepted_token(response.status())?;
            credential = fresh;
        }

        let status = response.status();
        let body = read_weaver_reply(response, answer, "weaver response read").await?;

        self.observe_refusal(
            Self::parse_graphql_response_typed(status, &body),
            &credential,
        )
    }

    async fn send_graphql(
        &self,
        policy: RequestPolicy,
        payload: &Value,
        credential: &WeaverCredential,
    ) -> AppResult<reqwest::Response> {
        self.outbound_http
            .send(policy, || {
                Self::with_auth_headers(
                    self.outbound_http
                        .client()
                        .post(&self.graphql_url)
                        .header("Content-Type", "application/json")
                        .json(payload),
                    credential,
                )
            })
            .await
            .map_err(|error| map_weaver_outbound_error("weaver request", error))
    }

    /// A Weaver that refuses a torrent document no longer takes torrents
    /// (it was downgraded in place), so its remembered version is dropped
    /// and read again before the next choice of documents. A linked app that
    /// Weaver does not allow an operation gets the link's own reason.
    fn observe_refusal<T>(
        &self,
        result: Result<T, WeaverRequestError>,
        credential: &WeaverCredential,
    ) -> Result<T, WeaverRequestError> {
        if let Err(WeaverRequestError::Refused(WeaverRefusal {
            schema_feature: Some(feature),
            ..
        })) = &result
            && feature.is_torrent_document()
        {
            self.versions.forget(&self.graphql_url);
        }
        match (result, credential) {
            (Err(error), WeaverCredential::OAuthLink(_))
                if error.refused_with(WeaverErrorCode::Forbidden) =>
            {
                let reason = WeaverLinkReason::AccessInsufficient;
                Err(AppError::validation_refused(reason, reason.sentence()).into())
            }
            (result, _) => result,
        }
    }

    // The header a GraphQL server may require on a multipart request.
    const UPLOAD_PREFLIGHT_HEADER: &str = "x-graphql-turbo-preflight";

    async fn graphql_multipart_request<T>(
        &self,
        request: GraphqlMultipartUploadRequest<'_>,
    ) -> AppResult<T>
    where
        T: DeserializeOwned,
    {
        let request_label = request.request_label;
        let mut credential = self.credential().await?;
        let mut response = self.send_multipart(&request, &credential).await?;
        // Weaver refuses a token before it reads the upload, so nothing was
        // submitted yet.
        if let Some(fresh) = self
            .credential_after(response.status(), &credential)
            .await?
        {
            response = self.send_multipart(&request, &fresh).await?;
            refuse_unaccepted_token(response.status())?;
            credential = fresh;
        }

        let status = response.status();
        debug!(
            request_label,
            status = status.as_u16(),
            stage = "response_headers_received",
            "weaver submit stage"
        );
        let body = read_weaver_reply(
            response,
            WeaverAnswer::Single,
            "weaver multipart response read",
        )
        .await?;
        debug!(
            request_label,
            stage = "response_body_read",
            "weaver submit stage"
        );

        self.observe_refusal(
            Self::parse_graphql_response_typed(status, &body),
            &credential,
        )
        .map_err(AppError::from)
    }

    async fn send_multipart(
        &self,
        request: &GraphqlMultipartUploadRequest<'_>,
        credential: &WeaverCredential,
    ) -> AppResult<reqwest::Response> {
        let GraphqlMultipartUploadRequest {
            request_label,
            query,
            variables,
            upload_variable_path,
            filename,
            upload,
            content_type,
        } = request;
        self.outbound_http
            .send_async(self.mutation_policy(*request_label), || {
                let filename = filename.clone();
                let content_type = content_type.to_string();
                let variables = variables.clone();
                async move {
                    let part = match upload {
                        MultipartUploadBody::File { path, len } => {
                            let file = Disk::process().open(path, Open::read()).await.map_err(
                                |error| {
                                    AppError::Repository(format!(
                                        "failed to open weaver upload artifact {}: {}",
                                        path.display(),
                                        error.words()
                                    ))
                                },
                            )?;
                            multipart::Part::stream_with_length(
                                reqwest::Body::wrap_stream(ReaderStream::new(file)),
                                *len,
                            )
                        }
                        MultipartUploadBody::Bytes(bytes) => multipart::Part::bytes(bytes.to_vec()),
                    }
                    .file_name(filename)
                    .mime_str(&content_type)
                    .map_err(|error| {
                        AppError::Repository(format!(
                            "failed to build weaver multipart file part: {error}"
                        ))
                    })?;
                    let form = multipart::Form::new()
                        .text(
                            "operations",
                            json!({ "query": query, "variables": variables }).to_string(),
                        )
                        .text("map", json!({ "0": [upload_variable_path] }).to_string())
                        .part("0", part);

                    Ok::<reqwest::RequestBuilder, AppError>(Self::with_auth_headers(
                        self.outbound_http
                            .client()
                            .post(&self.graphql_url)
                            // A Weaver that asks for a preflight header on
                            // uploads refuses one without it; an older Weaver
                            // ignores it.
                            .header(Self::UPLOAD_PREFLIGHT_HEADER, "1")
                            .multipart(form),
                        credential,
                    ))
                }
            })
            .await
            .map_err(|error| match error {
                OutboundRequestError::Build(error) => error,
                OutboundRequestError::Http(error) => {
                    map_weaver_outbound_error("weaver multipart request", error)
                }
            })
    }

    #[cfg(test)]
    fn parse_graphql_response<T>(status: reqwest::StatusCode, body: &str) -> AppResult<T>
    where
        T: DeserializeOwned,
    {
        Self::parse_graphql_response_typed(status, body).map_err(AppError::from)
    }

    fn parse_graphql_response_typed<T>(
        status: reqwest::StatusCode,
        body: &str,
    ) -> Result<T, WeaverRequestError>
    where
        T: DeserializeOwned,
    {
        if !status.is_success() {
            return Err(weaver_http_failure(status, body).into());
        }

        let json: GraphqlResponse<T> =
            scryer_codec::json::from_str(body).map_err(WeaverRequestError::Unreadable)?;

        if let Some(errors) = json.errors
            && let Some(first) = errors.into_iter().next()
        {
            let code = WeaverErrorCode::from_extension(
                first
                    .extensions
                    .as_ref()
                    .and_then(|extensions| extensions.code.as_deref()),
            );
            let schema_feature = match code {
                WeaverErrorCode::RefusedBySchema => classify_weaver_schema_error(&first.message),
                WeaverErrorCode::NotFound
                | WeaverErrorCode::Conflict
                | WeaverErrorCode::Forbidden
                | WeaverErrorCode::CursorExpired
                | WeaverErrorCode::Other => None,
            };
            return Err(WeaverRequestError::Refused(WeaverRefusal {
                code,
                schema_feature,
                message: first.message,
            }));
        }

        json.data
            .ok_or_else(|| {
                WeaverReplyReason::DataMissing.error("weaver response missing data field")
            })
            .map_err(WeaverRequestError::from)
    }

    fn scope_key(&self) -> String {
        format!("weaver:{}", self.graphql_url)
    }

    fn read_policy(&self, request_label: impl Into<Cow<'static, str>>) -> RequestPolicy {
        RequestPolicy::safe_read(self.scope_key(), request_label)
            .with_max_retries(2)
            .with_backoff(Duration::from_secs(1), Duration::from_secs(15))
    }

    fn mutation_policy(&self, request_label: impl Into<Cow<'static, str>>) -> RequestPolicy {
        RequestPolicy::no_retry(self.scope_key(), request_label)
            .with_backoff(Duration::from_secs(1), Duration::from_secs(15))
    }

    /// Test connectivity by querying metrics.
    pub async fn test_connection(&self) -> AppResult<String> {
        match self
            .graphql_request::<SystemMetricsPayload>(graphql_docs::TEST_CONNECTION_QUERY, json!({}))
            .await
        {
            Ok(_) => {}
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::SystemMetrics) => {
                let _: VersionPayload = self
                    .graphql_request(graphql_docs::VERSION_COMPAT_QUERY, json!({}))
                    .await?;
            }
            Err(error) => return Err(error),
        }
        Ok("weaver".to_string())
    }

    /// The version this Weaver reports.
    async fn read_version(&self) -> Result<String, WeaverRequestError> {
        self.graphql_request_typed::<VersionPayload>(
            self.read_policy("weaver_version"),
            graphql_docs::VERSION_COMPAT_QUERY,
            json!({}),
        )
        .await
        .map(|payload| payload.version)
    }

    /// Read the version now and remember the answer. `Ok(None)` is a Weaver
    /// whose schema has no version field; it is remembered as older than
    /// torrents need. Any other failure is returned and nothing is
    /// remembered.
    async fn read_reported_version(&self) -> Result<Option<String>, WeaverRequestError> {
        match self.read_version().await {
            Ok(reported) => {
                self.versions.put(&self.graphql_url, Some(reported.clone()));
                Ok(Some(reported))
            }
            Err(error) if error.is_schema_error(WeaverSchemaFeature::Version) => {
                debug!(
                    endpoint = self.graphql_url.as_str(),
                    "weaver does not report its version; treating it as older than torrents need"
                );
                self.versions.put(&self.graphql_url, None);
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    /// The version this Weaver reports, remembered for
    /// [`WEAVER_VERSION_TTL`] unless `refresh` asks for it again. A read that
    /// fails falls back to the last version this Weaver reported, without
    /// renewing it, so the next request reads again; with none known it is
    /// `None`.
    async fn reported_version(&self, refresh: bool) -> Option<String> {
        if !refresh && let Some(known) = self.versions.get(&self.graphql_url) {
            return known;
        }
        match self.read_reported_version().await {
            Ok(reported) => reported,
            Err(error) => {
                let last_known = self.versions.last_known(&self.graphql_url);
                debug!(
                    endpoint = self.graphql_url.as_str(),
                    error = %error,
                    has_last_known = last_known.is_some(),
                    "weaver version could not be read; using the last version it reported"
                );
                last_known.flatten()
            }
        }
    }

    /// Whether this Weaver takes torrents, from its remembered version.
    async fn takes_torrents(&self) -> bool {
        weaver_version_takes_torrents(self.reported_version(false).await.as_deref())
    }

    /// The documents this Weaver is read with, from its remembered version,
    /// so a Weaver that would refuse a selection is never sent it.
    async fn documents(&self) -> WeaverDocuments {
        WeaverDocuments::for_version(self.reported_version(false).await.as_deref())
    }

    /// The documents this Weaver is read with, its version read again now.
    /// The subscription bridge asks on every (re)connect; a read that fails is
    /// returned so the bridge treats it as a failed connect rather than a
    /// Weaver without torrents.
    pub(crate) async fn refresh_documents(&self) -> AppResult<WeaverDocuments> {
        self.read_reported_version()
            .await
            .map(|reported| WeaverDocuments::for_version(reported.as_deref()))
            .map_err(AppError::from)
    }

    /// The refusal of a torrent for this Weaver, `None` when it takes them.
    /// A remembered refusal is checked against a fresh read, so a Weaver
    /// upgraded since is not turned away for the rest of the cache period.
    pub async fn torrent_refusal(&self) -> Option<AppError> {
        if let Some(known) = self.versions.get(&self.graphql_url)
            && weaver_version_takes_torrents(known.as_deref())
        {
            return None;
        }
        weaver_torrent_refusal(self.reported_version(true).await.as_deref())
    }

    async fn query_queue_items_once(
        &self,
        document: &str,
        title_id: Option<&str>,
        use_title_filter: bool,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        self.graphql_listing::<QueueItemsPayload>(
            document,
            json!({
                "filter": if use_title_filter {
                    title_attribute_filter(title_id)
                } else {
                    None::<serde_json::Value>
                },
            }),
        )
        .await
        .map(|data| data.queue_items)
    }

    /// The live queue. A Weaver that takes torrents is read with each torrent
    /// job's torrent row; an older one with the NZB-only document and its
    /// fallbacks, exactly as before torrents, and every row is an NZB.
    async fn query_queue_items(
        &self,
        title_id: Option<&str>,
        use_title_filter: bool,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        let document = match self.documents().await {
            WeaverDocuments::NzbOnly => {
                return self
                    .query_queue_items_without_torrents(title_id, use_title_filter)
                    .await
                    .map(marked_nzb_only);
            }
            WeaverDocuments::Torrents => graphql_docs::QUEUE_ITEMS_WITH_TORRENTS_QUERY,
            WeaverDocuments::TorrentsAndOutputShare => {
                graphql_docs::QUEUE_ITEMS_WITH_OUTPUT_SHARE_QUERY
            }
        };
        self.query_queue_items_once(document, title_id, use_title_filter)
            .await
    }

    async fn query_queue_items_without_torrents(
        &self,
        title_id: Option<&str>,
        use_title_filter: bool,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        match self
            .query_queue_items_once(graphql_docs::QUEUE_ITEMS_QUERY, title_id, use_title_filter)
            .await
        {
            Ok(data) => Ok(data),
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::QueueItems) => {
                self.query_jobs_compat(
                    Some(&[
                        "QUEUED",
                        "DOWNLOADING",
                        "CHECKING",
                        "VERIFYING",
                        "QUEUED_REPAIR",
                        "REPAIRING",
                        "QUEUED_EXTRACT",
                        "EXTRACTING",
                        "MOVING",
                        "PAUSED",
                    ]),
                    None,
                    None,
                )
                .await
            }
            Err(error)
                if use_title_filter
                    && title_id.is_some()
                    && is_weaver_schema_error(&error, WeaverSchemaFeature::AttributeEquals) =>
            {
                self.query_queue_items_once(graphql_docs::QUEUE_ITEMS_QUERY, None, false)
                    .await
            }
            Err(error) => Err(error),
        }
    }

    /// A torrent sent to a Weaver older than torrents need is refused with
    /// the version reason before anything of it is sent. The router skips
    /// such a Weaver for torrents before it gets here.
    async fn submit_torrent(
        &self,
        request: &DownloadClientAddRequest,
        source: WeaverTorrentSource<'_>,
    ) -> AppResult<DownloadGrabResult> {
        if let Some(refusal) = self.torrent_refusal().await {
            return Err(refusal);
        }

        let title = &request.title;
        let normalized_source_title = request.source_title_without_password().and_then(|v| {
            let t = v.trim().to_string();
            (!t.is_empty()).then_some(t)
        });
        let category = request.category.clone().and_then(|v| {
            let v = v.trim().to_string();
            (!v.is_empty()).then_some(v)
        });
        let mut input = json!({
            "source": {},
            "category": category,
            "seeding": weaver_seeding_policy_input(request),
            "attributes": weaver_submission_attributes(request),
            "clientRequestId": weaver_client_request_id(
                request,
                normalized_source_title.as_deref(),
            ),
        });

        // The magnet and the metainfo carry tracker URLs; neither is logged.
        debug!(
            endpoint = self.graphql_url.as_str(),
            title = title.name.as_str(),
            "weaver submitTorrent request"
        );
        let submission = match source {
            WeaverTorrentSource::Metainfo {
                bytes, file_name, ..
            } => {
                input["source"] = json!({ "metainfoUpload": Value::Null });
                let filename = file_name
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        format!(
                            "{}.torrent",
                            normalized_source_title.as_deref().unwrap_or(&title.name)
                        )
                    });
                self.graphql_multipart_request::<SubmitTorrentPayload>(
                    GraphqlMultipartUploadRequest {
                        request_label: "weaver_submit_torrent",
                        query: graphql_docs::SUBMIT_TORRENT_MUTATION,
                        variables: json!({ "input": input }),
                        upload_variable_path: "variables.input.source.metainfoUpload",
                        filename,
                        upload: MultipartUploadBody::Bytes(bytes),
                        content_type: "application/x-bittorrent",
                    },
                )
                .await
            }
            WeaverTorrentSource::Magnet { uri, .. } => {
                input["source"] = json!({ "magnet": uri });
                self.graphql_request_with_policy::<SubmitTorrentPayload>(
                    self.mutation_policy("weaver_submit_torrent"),
                    graphql_docs::SUBMIT_TORRENT_MUTATION,
                    json!({ "input": input }),
                )
                .await
            }
        }
        .map_err(AppError::into_download_submit_unavailable)?
        .submit_torrent;

        match submission.status {
            WeaverSubmitTorrentStatus::Accepted | WeaverSubmitTorrentStatus::IdempotentReplay => {
                debug!(
                    endpoint = self.graphql_url.as_str(),
                    job_id = submission.torrent.id,
                    replayed = submission.status == WeaverSubmitTorrentStatus::IdempotentReplay,
                    title = title.name.as_str(),
                    "weaver submitTorrent succeeded"
                );
                Ok(DownloadGrabResult {
                    download_id: None,
                    job_id: submission.torrent.id.to_string(),
                    client_id: None,
                    client_type: "weaver".to_string(),
                    info_hash: submission
                        .torrent
                        .infohash_v1
                        .filter(|hash| !hash.trim().is_empty())
                        .or_else(|| source.info_hash_hint().map(str::to_string)),
                    seed_goals: None,
                    grabbed_file_names: Vec::new(),
                })
            }
            // Weaver already holds this torrent under another request: the
            // verdict the NZB path gives a duplicate block, never a failover.
            WeaverSubmitTorrentStatus::Duplicate => Err(AppError::DownloadSubmitRejected(format!(
                "weaver submitTorrent found the torrent already added as job {}",
                submission.torrent.id
            ))),
            WeaverSubmitTorrentStatus::Unknown => Err(AppError::download_submit_unavailable(
                "weaver submitTorrent answered with a status this Scryer does not know",
            )),
        }
    }

    /// Whether the live job is a torrent. `None` when this Weaver is older
    /// than torrents need (it is not asked) or no longer holds the job live.
    async fn live_job_is_torrent(&self, job_id: u64) -> AppResult<Option<bool>> {
        if !self.takes_torrents().await {
            return Ok(None);
        }
        let data = self
            .graphql_request::<QueueItemProtocolPayload>(
                graphql_docs::QUEUE_ITEM_PROTOCOL_QUERY,
                json!({ "ids": [job_id] }),
            )
            .await?;
        Ok(data
            .queue_items
            .into_iter()
            .find(|row| row.id == job_id)
            .map(|row| row.protocol == Some(WeaverProtocol::Torrent)))
    }

    /// Remove one torrent job, and its files when `delete_files`.
    async fn remove_torrent(&self, job_id: u64, delete_files: bool) -> AppResult<()> {
        if let Some(refusal) = self.torrent_refusal().await {
            return Err(refusal);
        }
        self.graphql_request_with_policy::<serde::de::IgnoredAny>(
            self.mutation_policy("weaver_remove_torrent"),
            graphql_docs::REMOVE_TORRENT_MUTATION,
            json!({ "id": job_id, "deleteFiles": delete_files }),
        )
        .await
        .map(|_| ())
    }

    async fn query_history_items_once(
        &self,
        document: &str,
        limit: Option<usize>,
        offset: Option<usize>,
        title_id: Option<&str>,
        use_title_filter: bool,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        let after = offset
            .map(|value| base64_simd::URL_SAFE_NO_PAD.encode_to_string(format!("off:{value}")));
        self.graphql_listing::<HistoryItemsPayload>(
            document,
            json!({
                "filter": if use_title_filter && title_id.is_some() {
                    title_attribute_filter(title_id)
                } else {
                    None::<serde_json::Value>
                },
                "first": limit.and_then(|value| i32::try_from(value).ok()),
                "after": after,
            }),
        )
        .await
        .map(|data| data.history_items)
    }

    /// History. A Weaver that takes torrents is read with each job's
    /// protocol; an older one with the NZB-only document and its fallbacks,
    /// as before torrents, and every row is an NZB.
    async fn query_history_items(
        &self,
        limit: Option<usize>,
        offset: Option<usize>,
        title_id: Option<&str>,
        use_title_filter: bool,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        let document = match self.documents().await {
            WeaverDocuments::NzbOnly => {
                return self
                    .query_history_items_without_protocol(limit, offset, title_id, use_title_filter)
                    .await;
            }
            WeaverDocuments::Torrents => graphql_docs::HISTORY_ITEMS_WITH_PROTOCOL_QUERY,
            WeaverDocuments::TorrentsAndOutputShare => {
                graphql_docs::HISTORY_ITEMS_WITH_OUTPUT_SHARE_QUERY
            }
        };
        self.query_history_items_once(document, limit, offset, title_id, use_title_filter)
            .await
    }

    async fn query_history_items_without_protocol(
        &self,
        limit: Option<usize>,
        offset: Option<usize>,
        title_id: Option<&str>,
        use_title_filter: bool,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        let items = match self
            .query_history_items_once(
                graphql_docs::HISTORY_ITEMS_QUERY,
                limit,
                offset,
                title_id,
                use_title_filter,
            )
            .await
        {
            Ok(data) => data,
            Err(error)
                if use_title_filter
                    && title_id.is_some()
                    && is_weaver_schema_error(&error, WeaverSchemaFeature::AttributeEquals) =>
            {
                self.query_history_items_once(
                    graphql_docs::HISTORY_ITEMS_QUERY,
                    limit,
                    offset,
                    None,
                    false,
                )
                .await?
            }
            Err(error) => return Err(error),
        };
        Ok(marked_nzb_only(items))
    }

    /// One history job, with its protocol from a Weaver that takes torrents.
    async fn query_history_item(&self, id: i32) -> AppResult<Option<WeaverQueueItem>> {
        let document = match self.documents().await {
            WeaverDocuments::NzbOnly => {
                return Ok(self
                    .query_history_item_once(graphql_docs::HISTORY_ITEM_QUERY, id)
                    .await?
                    .map(nzb_only));
            }
            WeaverDocuments::Torrents => graphql_docs::HISTORY_ITEM_WITH_PROTOCOL_QUERY,
            WeaverDocuments::TorrentsAndOutputShare => {
                graphql_docs::HISTORY_ITEM_WITH_OUTPUT_SHARE_QUERY
            }
        };
        self.query_history_item_once(document, id).await
    }

    async fn query_history_item_once(
        &self,
        document: &str,
        id: i32,
    ) -> AppResult<Option<WeaverQueueItem>> {
        let data = self
            .graphql_request_typed::<HistoryItemPayload>(
                self.read_policy("weaver_graphql_request"),
                document,
                json!({ "id": id }),
            )
            .await
            .map_err(history_item_error)?;
        match data.history_item {
            HistoryItemSlot::Item(item) => Ok(Some(*item)),
            HistoryItemSlot::Absent => Ok(None),
            HistoryItemSlot::Missing => Err(WeaverReplyReason::ResultMissing
                .error("weaver historyItem response is missing its result")),
        }
    }

    async fn query_completed_download_recent_fallback(
        &self,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        let jobs = self
            .history_jobs_page(TARGETED_HISTORY_FALLBACK_LIMIT, 0)
            .await?;
        Ok(jobs
            .iter()
            .filter_map(weaver_item_to_completed_download)
            .find(|download| download.download_client_item_id == download_client_item_id))
    }

    pub async fn get_completed_download(
        &self,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        let trimmed = download_client_item_id.trim();
        let Ok(job_id) = trimmed.parse::<i32>() else {
            return Ok(None);
        };

        let item = match self.query_history_item(job_id).await {
            Ok(item) => item,
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::HistoryItem) => {
                return self.query_completed_download_recent_fallback(trimmed).await;
            }
            Err(error) => return Err(error),
        };

        Ok(item.as_ref().and_then(weaver_item_to_completed_download))
    }

    /// The live queue mapped for the tracked runtime, with the completed row of
    /// every torrent whose content is ready, from one queue read. A seeding
    /// torrent stays in the queue, so its completed row comes from here and
    /// never from history.
    pub async fn list_queue_with_torrent_completions(
        &self,
    ) -> AppResult<(Vec<DownloadQueueItem>, Vec<CompletedDownload>)> {
        let jobs = self.query_queue_items(None, false).await?;
        let items = jobs.iter().map(weaver_item_to_queue_item).collect();
        let completed = jobs
            .iter()
            .filter_map(weaver_torrent_to_completed_download)
            .collect();
        Ok((items, completed))
    }

    /// The completed rows of the live queue's content-ready torrents, for the
    /// reads a Weaver without the subscription bridge is polled with. Those
    /// reads page history, and a seeding torrent is not in history, so without
    /// these rows it would show as completed and never be imported. A Weaver
    /// that takes no torrents is not asked.
    async fn ready_torrent_completions(&self) -> AppResult<Vec<CompletedDownload>> {
        if !self.takes_torrents().await {
            return Ok(Vec::new());
        }
        let jobs = self.query_queue_items(None, false).await?;
        Ok(jobs
            .iter()
            .filter_map(weaver_torrent_to_completed_download)
            .collect())
    }

    /// One `historyItems` page as both the activity view and its completed
    /// rows. The subscription bridge reads the queue itself, so it takes the
    /// history alone.
    pub async fn list_recent_history_with_completed(
        &self,
        limit: usize,
    ) -> AppResult<(Vec<DownloadQueueItem>, Vec<CompletedDownload>)> {
        if limit == 0 {
            return Ok((Vec::new(), Vec::new()));
        }
        let jobs = self.history_jobs_page(limit, 0).await?;
        let items = jobs.iter().map(weaver_item_to_queue_item).collect();
        let completed = jobs
            .iter()
            .filter_map(weaver_item_to_completed_download)
            .collect();
        Ok((items, completed))
    }

    /// The names Weaver reports this job's renamed files were posted with.
    ///
    /// A Weaver that does not report them refuses the field; that, a job Weaver
    /// no longer holds, or one with nothing renamed all read as an empty list.
    pub async fn posted_file_names(
        &self,
        download_client_item_id: &str,
    ) -> AppResult<Vec<PostedFileName>> {
        let Ok(job_id) = download_client_item_id.trim().parse::<i32>() else {
            return Ok(Vec::new());
        };
        let data = match self
            .graphql_listing::<PostedFileNamesPayload>(
                graphql_docs::HISTORY_ITEM_POSTED_FILE_NAMES_QUERY,
                json!({ "id": job_id }),
            )
            .await
        {
            Ok(data) => data,
            Err(error) if is_posted_file_names_schema_error(&error) => {
                debug!(job_id, "weaver does not report posted file names");
                return Ok(Vec::new());
            }
            Err(error) => return Err(error),
        };
        Ok(data
            .history_item
            .map(|item| item.posted_file_names)
            .unwrap_or_default()
            .into_iter()
            .map(|file| PostedFileName {
                name: file.name,
                posted_name: file.posted_name,
            })
            .collect())
    }

    /// The files of a finished torrent, from Weaver's own list of them. Its
    /// folder can be the category's, where other torrents put theirs too.
    async fn torrent_content(&self, completed: &CompletedDownload) -> AppResult<DownloadContent> {
        // Without a list, only a folder made for this torrent is its own.
        let unlisted = |content| {
            if completed.folder_has_its_name() {
                DownloadContent::Own
            } else {
                content
            }
        };
        let Ok(job_id) = completed.download_client_item_id.trim().parse::<i32>() else {
            return Ok(unlisted(DownloadContent::Unsettled));
        };
        let mut paths = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..MAX_COMPLETED_FILES_PAGES {
            let data = match self
                .graphql_listing::<CompletedFilesPayload>(
                    graphql_docs::COMPLETED_FILES_QUERY,
                    json!({
                        "jobId": job_id,
                        "first": COMPLETED_FILES_PAGE,
                        "after": after,
                    }),
                )
                .await
            {
                Ok(data) => data,
                Err(error)
                    if is_weaver_schema_error(&error, WeaverSchemaFeature::CompletedFiles) =>
                {
                    // A Weaver without this list gives every torrent a folder
                    // of its own, under whatever name it finds free, and
                    // reports that folder.
                    debug!(job_id, "weaver does not list a finished job's files");
                    return Ok(DownloadContent::Own);
                }
                Err(error) => return Err(error),
            };
            let Some(page) = data.completed_files else {
                return Ok(unlisted(DownloadContent::Unsettled));
            };
            let Some(prefix) = completed_files_prefix(&page.output_dir, completed) else {
                return Ok(unlisted(DownloadContent::Unsettled));
            };
            paths.extend(
                page.files
                    .into_iter()
                    .map(|file| format!("{prefix}{}", file.relative_path)),
            );
            match page.next_cursor {
                Some(next) => after = Some(next),
                None if paths.is_empty() => return Ok(unlisted(DownloadContent::Unsettled)),
                None => return Ok(DownloadContent::Files { paths }),
            }
        }
        Ok(unlisted(DownloadContent::Shared))
    }

    /// One bounded `historyItems` page, with the pre-`historyItems` compat
    /// fallback every history read here shares.
    ///
    /// Weaver's history reads used to ask for the whole list (`first: null`,
    /// compat fallback 200). The poller only ever consumes the newest page, so
    /// every read is bounded now — the same newest-N page SABnzbd and NZBGet
    /// take.
    async fn history_jobs_page(
        &self,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        match self
            .query_history_items(Some(limit), Some(offset), None, false)
            .await
        {
            Ok(items) => Ok(items),
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::HistoryItems) => {
                self.query_jobs_compat(Some(&["COMPLETE", "FAILED"]), Some(limit), Some(offset))
                    .await
            }
            Err(error) => Err(error),
        }
    }

    async fn query_jobs_compat(
        &self,
        statuses: Option<&[&str]>,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> AppResult<Vec<WeaverQueueItem>> {
        let data: PublishedJobsPayload = self
            .graphql_listing(
                graphql_docs::JOBS_COMPAT_QUERY,
                json!({
                    "status": statuses.map(|values| values.to_vec()),
                    "limit": limit.and_then(|value| i32::try_from(value).ok()),
                    "offset": offset.and_then(|value| i32::try_from(value).ok()),
                }),
            )
            .await?;
        Ok(data
            .jobs
            .into_iter()
            .map(compat_job_to_queue_item)
            .collect())
    }
}

/// Extract scryer metadata from Weaver attributes.
fn parse_scryer_client_request_id(client_request_id: Option<&str>) -> Option<String> {
    let value = client_request_id?.trim();
    let mut parts = value.splitn(3, ':');
    let prefix = parts.next()?;
    let title_id = parts.next()?;
    if prefix.eq_ignore_ascii_case("scryer") && !title_id.trim().is_empty() {
        Some(title_id.trim().to_string())
    } else {
        None
    }
}

fn durable_scryer_download_id(client_request_id: Option<&str>) -> Option<&str> {
    client_request_id
        .map(str::trim)
        .filter(|value| value.starts_with("scryer-download:"))
}

struct ExtractedScryerMetadata {
    title_id: Option<String>,
    facet: Option<String>,
    is_scryer: bool,
    download_id: Option<String>,
}

fn extract_scryer_metadata(
    attributes: &[WeaverAttribute],
    client_request_id: Option<&str>,
) -> ExtractedScryerMetadata {
    let mut title_id = None;
    let mut facet = None;
    let parameters = attributes
        .iter()
        .map(|entry| (entry.key.clone(), entry.value.clone()))
        .collect::<Vec<_>>();
    for entry in attributes {
        let value = entry.value.clone();
        match entry.key.as_str() {
            "*scryer_title_id" => title_id = Some(value),
            "*scryer_facet" => facet = Some(value),
            _ => {}
        }
    }

    if title_id.is_none() {
        title_id = parse_scryer_client_request_id(client_request_id);
    }

    let is_scryer = title_id.is_some()
        || client_request_id
            .map(|value| value.trim_start().starts_with("scryer:"))
            .unwrap_or(false);
    let observed_identity = scryer_application::observed_download_identity(
        scryer_application::ObservedDownloadIdentityInput {
            download_id: durable_scryer_download_id(client_request_id),
            parameters: &parameters,
            info_hash_hint: None,
        },
    );
    ExtractedScryerMetadata {
        title_id,
        facet,
        is_scryer,
        download_id: observed_identity.download_id,
    }
}

/// Map a weaver job status string to scryer's DownloadQueueState.
fn map_weaver_status(status: WeaverQueueState) -> DownloadQueueState {
    match status {
        WeaverQueueState::Queued => DownloadQueueState::Queued,
        // `Unknown` is a state a newer weaver added that this build has never
        // heard of. It maps to an active state on purpose: guessing
        // `Completed` or `Failed` would hand a still-running job to import or
        // to failed-download handling.
        WeaverQueueState::Downloading
        | WeaverQueueState::Checking
        | WeaverQueueState::FinalizingDownload
        | WeaverQueueState::FetchingRepairData
        | WeaverQueueState::Unknown => DownloadQueueState::Downloading,
        WeaverQueueState::Verifying => DownloadQueueState::Verifying,
        WeaverQueueState::QueuedRepair => DownloadQueueState::Downloading,
        WeaverQueueState::Repairing => DownloadQueueState::Repairing,
        WeaverQueueState::QueuedExtract => DownloadQueueState::Repairing,
        WeaverQueueState::Extracting
        | WeaverQueueState::PostProcessing
        | WeaverQueueState::Moving
        | WeaverQueueState::Finalizing => DownloadQueueState::Extracting,
        WeaverQueueState::Completed => DownloadQueueState::Completed,
        WeaverQueueState::Failed => DownloadQueueState::Failed,
        WeaverQueueState::Paused => DownloadQueueState::Paused,
        // Seeding with content that is not ready yet: an unpack Weaver runs
        // after the download is still going. A ready torrent is mapped to
        // `Completed` by `weaver_job_state` before this runs.
        WeaverQueueState::Seeding => DownloadQueueState::Extracting,
        WeaverQueueState::FetchingMetadata => DownloadQueueState::Queued,
        WeaverQueueState::CheckingFiles => DownloadQueueState::Verifying,
        WeaverQueueState::Stalled => DownloadQueueState::Downloading,
    }
}

/// Scryer's state for one Weaver job. A torrent whose content Weaver reports
/// ready is `Completed`, whatever it does next (seeding, stopped, paused):
/// its files are whole and imported while it seeds. A failed torrent stays
/// failed.
fn weaver_job_state(job: &WeaverQueueItem) -> DownloadQueueState {
    if job.state != WeaverQueueState::Failed
        && job
            .torrent
            .as_ref()
            .is_some_and(|torrent| torrent.content_ready)
    {
        return DownloadQueueState::Completed;
    }
    map_weaver_status(job.state)
}

/// The seeding observation of a torrent job, read by the seeding gate.
///
/// `can_remove` is Weaver's own verdict on its seeding goals (false for a
/// torrent with no goal); files never move while the torrent seeds, so a
/// seeding import is a hardlink or a copy.
fn weaver_seeding_snapshot(
    job: &WeaverQueueItem,
) -> Option<scryer_domain::DownloadSeedingSnapshot> {
    let torrent = job.torrent.as_ref()?;
    Some(scryer_domain::DownloadSeedingSnapshot {
        can_remove: Some(torrent.seeding_goal_met),
        can_move_files: Some(false),
        seed_ratio: torrent.ratio.is_finite().then_some(torrent.ratio),
        seed_time_seconds: Some(torrent.seeding_seconds.max(0)),
        is_private: Some(torrent.private),
        uploaded_bytes: Some(torrent.uploaded_bytes.max(0)),
        completed_at: torrent.completed_at.map(|at| at.to_rfc3339()),
        torrent_gone: false,
        seed_goal_ratio: None,
        seed_goal_seconds: None,
        never_remove: false,
    })
}

/// Compatibility with Weaver's currently published sentence-only archive
/// failure contract. Its generic JOB_FAILED attention code does not distinguish
/// password failures; no downstream Scryer code reads the legacy prefix.
fn legacy_weaver_password_failure(reason: &str) -> Option<scryer_domain::DownloadPasswordFailure> {
    if reason.starts_with("WEAVER_PASSWORD_REQUIRED:") {
        Some(scryer_domain::DownloadPasswordFailure::Required)
    } else if reason.starts_with("WEAVER_PASSWORD_OR_CORRUPTION:") {
        Some(scryer_domain::DownloadPasswordFailure::PasswordOrCorruption)
    } else {
        None
    }
}

/// Map a Weaver queue/history item to a scryer DownloadQueueItem.
pub fn weaver_item_to_queue_item(job: &WeaverQueueItem) -> DownloadQueueItem {
    let state = weaver_job_state(job);

    let attention_reason = if state == DownloadQueueState::Failed {
        job.error
            .clone()
            .or_else(|| job.attention.as_ref().map(|value| value.message.clone()))
    } else {
        job.attention.as_ref().map(|value| value.message.clone())
    };
    let remote_code = job
        .attention
        .as_ref()
        .and_then(|attention| attention.code.as_deref());
    let password_failure = if matches!(remote_code, None | Some("JOB_FAILED" | "ATTENTION")) {
        attention_reason
            .as_deref()
            .and_then(legacy_weaver_password_failure)
    } else {
        None
    };
    let attention_reason_code = password_failure
        .map(|failure| failure.reason_code().to_string())
        .or_else(|| {
            job.attention
                .as_ref()
                .and_then(|attention| attention.code.clone())
        });
    let attention_reason = password_failure
        .map(|failure| failure.message().to_string())
        .or(attention_reason);

    let scryer_metadata =
        extract_scryer_metadata(&job.attributes, job.client_request_id.as_deref());
    let title_name = job
        .original_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(&job.name)
        .to_string();

    // Calculate remaining seconds from progress and download speed.
    // We don't have per-job speed, so leave it as None.
    DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        attention_reason_code,
        id: job.id.to_string(),
        title_id: scryer_metadata.title_id,
        episode_id: None,
        title_name,
        facet: scryer_metadata.facet,
        category: job
            .category
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        client_id: String::new(),
        client_name: String::new(),
        client_type: "weaver".to_string(),
        state,
        progress_percent: if state == DownloadQueueState::Completed {
            100
        } else {
            job.progress_percent.round().clamp(0.0, 100.0) as u8
        },
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: Some(job.total_bytes as i64),
        downloaded_bytes: None,
        remaining_seconds: None,
        queued_at: Some(job.created_at.to_rfc3339()),
        last_updated_at: None,
        attention_required: job.attention.is_some() || matches!(state, DownloadQueueState::Failed),
        attention_reason,
        download_client_item_id: job.id.to_string(),
        download_id: scryer_metadata.download_id,
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        source_provider: None,
        is_scryer_origin: scryer_metadata.is_scryer,
        tracked_state: None,
        tracked_status: None,
        tracked_status_messages: Vec::new(),
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: weaver_seeding_snapshot(job),
        client_job_protocol: weaver_client_job_protocol(job),
        attention_declared_extent: None,
        attention_source_fault: None,
    }
}

fn filter_items_by_title(items: Vec<DownloadQueueItem>, title_id: &str) -> Vec<DownloadQueueItem> {
    items
        .into_iter()
        .filter(|item| item.title_id.as_deref() == Some(title_id))
        .collect()
}

fn title_attribute_filter(title_id: Option<&str>) -> Option<Value> {
    title_id.map(|title_id| {
        json!({
            "attributeEquals": {
                "key": SCRYER_TITLE_ID_ATTRIBUTE_KEY,
                "value": title_id,
            }
        })
    })
}

fn weaver_item_to_completed_download(job: &WeaverQueueItem) -> Option<CompletedDownload> {
    if job.state != WeaverQueueState::Completed {
        return None;
    }

    let output_dir = job
        .output_dir
        .as_ref()
        .filter(|value| !value.is_empty())?
        .to_string();
    Some(completed_download_at(job, output_dir, None))
}

/// The completed row of a torrent job read from the live queue, for import
/// while it seeds. Only a torrent whose content Weaver reports ready has one.
/// Its folder is the job's output folder, else the folder its files are
/// written in. Either can be a folder other torrents share, as the category's
/// is for a single file added with the "Original" content layout; which files
/// there are this torrent's is asked before they are read.
pub fn weaver_torrent_to_completed_download(job: &WeaverQueueItem) -> Option<CompletedDownload> {
    let torrent = job.torrent.as_ref()?;
    if !torrent.content_ready || job.state == WeaverQueueState::Failed {
        return None;
    }
    let dest_dir = [job.output_dir.as_deref(), torrent.storage_dir.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|value| !value.is_empty())?
        .to_string();
    let mut download = completed_download_at(job, dest_dir, torrent.infohash_v1.as_deref());
    download.completed_at = torrent.completed_at.or(download.completed_at);
    Some(download)
}

fn completed_download_at(
    job: &WeaverQueueItem,
    output_dir: String,
    info_hash_hint: Option<&str>,
) -> CompletedDownload {
    let mut parameters = job
        .attributes
        .iter()
        .map(|entry| (entry.key.clone(), entry.value.clone()))
        .collect::<Vec<_>>();
    if let Some(client_request_id) = job
        .client_request_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parameters.push((
            scryer_application::DOWNLOAD_ID_PARAMETER.to_string(),
            client_request_id.to_string(),
        ));
    }
    let observed_identity = scryer_application::observed_download_identity(
        scryer_application::ObservedDownloadIdentityInput {
            download_id: durable_scryer_download_id(job.client_request_id.as_deref()),
            parameters: &parameters,
            info_hash_hint,
        },
    );

    CompletedDownload {
        output_share: job.output_share.as_ref().map(DownloadOutputShare::from),
        dest_dir_origin: DestDirOrigin::Client,
        content: if job.is_torrent() {
            DownloadContent::Unsettled
        } else {
            DownloadContent::Own
        },
        subtitle_paths: Vec::new(),
        client_job_protocol: weaver_client_job_protocol(job),
        client_type: "weaver".to_string(),
        client_id: String::new(),
        download_client_item_id: job.id.to_string(),
        download_id: observed_identity.download_id,
        name: job.name.clone(),
        release_name: job.original_title.clone(),
        dest_dir: output_dir,
        category: job.category.clone(),
        size_bytes: Some(job.total_bytes as i64),
        completed_at: job.completed_at.or(Some(Utc::now())),
        parameters,
        posted_file_names: job
            .posted_file_names
            .iter()
            .map(|file| PostedFileName {
                name: file.name.clone(),
                posted_name: file.posted_name.clone(),
            })
            .collect(),
    }
}

/// The Scryer attributes every Weaver submit carries, NZB and torrent alike.
fn weaver_submission_attributes(request: &DownloadClientAddRequest) -> Vec<Value> {
    let title = &request.title;
    let facet_str =
        scryer_codec::json::to_string(&title.facet).unwrap_or_else(|_| "\"other\"".to_string());
    let facet_str = facet_str.trim_matches('"');

    let mut attributes = vec![
        json!({"key": "*scryer_facet", "value": facet_str}),
        json!({"key": "*scryer_import_purpose", "value": request.purpose.as_str()}),
    ];
    if !title.id.is_empty() {
        attributes.insert(
            0,
            json!({"key": "*scryer_title_id", "value": title.id.clone()}),
        );
    }
    if let Some(download_id) = request.download_id {
        attributes.push(json!({"key": "*scryer_download_id", "value": download_id.to_wire()}));
    }

    if let Some(imdb_id) = title
        .external_ids
        .iter()
        .find(|id| id.source.eq_ignore_ascii_case("imdb"))
        .map(|id| id.value.trim().to_string())
        .filter(|v| !v.is_empty())
    {
        attributes.push(json!({"key": "*scryer_imdb_id", "value": imdb_id}));
    }
    attributes
}

/// The idempotency key every Weaver submit carries, NZB and torrent alike.
fn weaver_client_request_id(
    request: &DownloadClientAddRequest,
    normalized_source_title: Option<&str>,
) -> String {
    let title = &request.title;
    request
        .download_id
        .map(|id| id.to_wire())
        .unwrap_or_else(|| {
            format!(
                "scryer:{}:{}",
                title.id,
                request
                    .release_title
                    .clone()
                    .or_else(|| normalized_source_title.map(str::to_string))
                    .unwrap_or_else(|| title.name.clone())
            )
        })
}

/// The torrent's own seeding terms, or `None` when Scryer resolved no goal
/// for the grab. With none, nothing is set on the torrent, so Weaver's tracker
/// rule, category and global terms hold it, goals and action alike: terms set
/// on the torrent would win over all of them.
///
/// With a goal, each axis is Scryer's resolved goal, or, when Scryer has none
/// on that axis, the tracker's declared minimum; an axis with neither is left
/// out and inherits. Meeting the goals stops the torrent: Scryer's seeding
/// gate, not Weaver, decides when it is removed.
fn weaver_seeding_policy_input(request: &DownloadClientAddRequest) -> Option<Value> {
    if request.seed_goal_ratio.is_none() && request.seed_goal_seconds.is_none() {
        return None;
    }
    let season_pack = request.season_pack.unwrap_or(false);
    let tracker_min_ratio = if season_pack {
        request
            .season_pack_seed_ratio
            .or(request.tracker_min_seed_ratio)
    } else {
        request.tracker_min_seed_ratio
    };
    let tracker_min_minutes = if season_pack {
        request
            .season_pack_seed_time_minutes
            .or(request.tracker_min_seed_time_minutes)
    } else {
        request.tracker_min_seed_time_minutes
    };
    let ratio = request
        .seed_goal_ratio
        .or(tracker_min_ratio)
        .filter(|ratio| ratio.is_finite() && *ratio >= 0.0);
    let minutes = request
        .seed_goal_seconds
        .filter(|seconds| *seconds >= 0)
        .map(|seconds| seconds.saturating_add(59) / 60)
        .or(tracker_min_minutes.filter(|minutes| *minutes >= 0))
        .map(|minutes| minutes.min(i64::from(i32::MAX)));

    let mut policy = serde_json::Map::new();
    if let Some(ratio) = ratio {
        policy.insert("ratioGoal".into(), json!({"state": "SET", "value": ratio}));
    }
    if let Some(minutes) = minutes {
        policy.insert(
            "seedTimeGoalMinutes".into(),
            json!({"state": "SET", "value": minutes}),
        );
    }
    policy.insert("action".into(), json!({"state": "SET", "value": "STOP"}));
    Some(Value::Object(policy))
}

fn compat_job_to_queue_item(job: PublishedWeaverJob) -> WeaverQueueItem {
    WeaverQueueItem {
        id: job.id,
        name: job.name,
        original_title: job.original_title,
        state: job.status,
        error: job.error,
        progress_percent: job.progress_percent,
        total_bytes: job.total_bytes,
        category: job.category,
        attributes: job.metadata,
        client_request_id: None,
        output_dir: job.output_dir,
        output_share: None,
        created_at: compat_timestamp_to_utc(job.created_at),
        completed_at: None,
        attention: None,
        posted_file_names: Vec::new(),
        // A Weaver that only answers `jobs` predates torrents.
        protocol: Some(WeaverProtocol::Nzb),
        torrent: None,
    }
}

/// A row read from a Weaver without torrents: every job it holds is an NZB.
fn nzb_only(mut item: WeaverQueueItem) -> WeaverQueueItem {
    item.protocol = Some(WeaverProtocol::Nzb);
    item
}

fn marked_nzb_only(items: Vec<WeaverQueueItem>) -> Vec<WeaverQueueItem> {
    items.into_iter().map(nzb_only).collect()
}

/// The protocol Weaver reports for a row, as Scryer's tracker reads it. A
/// protocol a newer Weaver added says neither.
fn weaver_client_job_protocol(job: &WeaverQueueItem) -> Option<ClientJobProtocol> {
    if job.is_torrent() {
        return Some(ClientJobProtocol::Torrent);
    }
    match job.protocol {
        Some(WeaverProtocol::Nzb) => Some(ClientJobProtocol::Usenet),
        _ => None,
    }
}

fn compat_timestamp_to_utc(raw: Option<f64>) -> DateTime<Utc> {
    let Some(value) = raw else {
        return Utc::now();
    };
    let millis = if value.abs() >= 1_000_000_000_000.0 {
        value.round() as i64
    } else {
        (value * 1000.0).round() as i64
    };
    Utc.timestamp_millis_opt(millis)
        .single()
        .unwrap_or_else(Utc::now)
}

// A Weaver older than the posted-name record refuses the field.
fn is_posted_file_names_schema_error(error: &AppError) -> bool {
    is_weaver_schema_error(error, WeaverSchemaFeature::PostedFileNames)
}

fn is_weaver_schema_error(error: &AppError, feature: WeaverSchemaFeature) -> bool {
    WeaverUnsupportedReason::of(error) == Some(feature.reason())
}

fn derive_nzb_filename(source_title: Option<&str>, source_hint: &str, title_name: &str) -> String {
    if let Some(name) = source_title
        && !name.is_empty()
    {
        return if name.ends_with(".nzb") {
            name.to_string()
        } else {
            format!("{name}.nzb")
        };
    }

    let url_filename = source_hint
        .rsplit('/')
        .next()
        .and_then(|segment| segment.split('?').next())
        .filter(|s| !s.is_empty() && s.contains('.'));
    if let Some(filename) = url_filename {
        return filename.to_string();
    }

    format!("{title_name}.nzb")
}

fn map_weaver_outbound_error(operation: &str, error: OutboundHttpError) -> AppError {
    match error {
        OutboundHttpError::RateLimited(rate_limited) => {
            let retry_after = rate_limited.retry_after.filter(|delay| !delay.is_zero());
            AppError::rate_limited_temporary_unavailable(
                match retry_after {
                    Some(delay) => {
                        format!(
                            "{operation} was rate limited; retry after {}s",
                            delay.as_secs()
                        )
                    }
                    None => format!("{operation} was rate limited"),
                },
                retry_after,
                RateLimitCooldownAction::AlreadyRecorded,
            )
        }
        OutboundHttpError::DispatchRejected => AppError::canceled("outbound dispatch is closed"),
        OutboundHttpError::Transport { source, .. } => weaver_transport_failure(operation, &source),
    }
}

/// How large a Weaver GraphQL answer may be before it is refused unread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WeaverAnswer {
    /// Grows with what Weaver holds: bounded by the JSON decoder's own cap,
    /// so nothing the decoder would accept is refused at the socket.
    Listing,
    /// One job, one mutation result, the version or a metric snapshot.
    Single,
}

impl WeaverAnswer {
    fn max_bytes(self) -> usize {
        match self {
            Self::Listing => scryer_codec::json::Limits::DEFAULT.max_bytes,
            Self::Single => 16 * 1024 * 1024,
        }
    }
}

/// A Weaver reply body as text, refused once it passes the answer's cap.
async fn read_weaver_reply(
    response: reqwest::Response,
    answer: WeaverAnswer,
    operation: &str,
) -> AppResult<String> {
    match scryer_outbound_http::read_body_bounded(response, answer.max_bytes()).await {
        Ok(bytes) => Ok(super::reply_text(bytes)),
        Err(scryer_outbound_http::BoundedBodyError::TooLarge { limit }) => {
            Err(WeaverReplyReason::TooLarge
                .error(format!("{operation} failed: reply exceeded {limit} bytes")))
        }
        Err(scryer_outbound_http::BoundedBodyError::Read(error)) => {
            Err(weaver_transport_failure(operation, &error))
        }
    }
}

/// A request that never produced a usable answer from Weaver: it could not
/// connect, timed out, or lost the connection mid-response.
fn weaver_transport_failure(operation: &str, error: &reqwest::Error) -> AppError {
    AppError::native_client_failed(
        PluginFailureReason::UpstreamUnavailable,
        format!("{operation} failed: {error}"),
    )
}

/// Weaver refused an access token it had only just issued.
fn refuse_unaccepted_token(status: reqwest::StatusCode) -> AppResult<()> {
    if status != reqwest::StatusCode::UNAUTHORIZED {
        return Ok(());
    }
    Err(AppError::native_client_failed(
        PluginFailureReason::AuthFailed,
        "weaver refused the link's access token",
    ))
}

/// The one place a non-success HTTP answer from Weaver is classified. A coded
/// body decides first; the status decides when Weaver sent no code, which an
/// older Weaver does for a bad bearer key (a bare 401 and no body), so the
/// sentences here are Scryer's own.
fn weaver_http_failure(status: reqwest::StatusCode, body: &str) -> AppError {
    let refusal: Option<WeaverHttpRefusal> = scryer_codec::json::from_str(body.trim()).ok();
    let code = refusal
        .as_ref()
        .and_then(|refusal| refusal.code.as_deref())
        .and_then(WeaverHttpRefusalCode::parse);
    let coded = match code {
        Some(WeaverHttpRefusalCode::InvalidApiKey) => Some((
            PluginFailureReason::AuthFailed,
            "weaver rejected the API key",
        )),
        Some(WeaverHttpRefusalCode::AuthenticationRequired) => Some((
            PluginFailureReason::AuthFailed,
            "weaver requires an API key and none was sent",
        )),
        Some(WeaverHttpRefusalCode::BrowserVerificationRequired) => Some((
            PluginFailureReason::AuthFailed,
            "weaver refused the request as an unverified browser session",
        )),
        None => None,
    };
    if let Some((reason, message)) = coded {
        return AppError::native_client_failed(reason, message.to_string());
    }
    let reason = PluginFailureReason::for_http_status(status);
    let preview: String = refusal
        .and_then(|refusal| refusal.error)
        .unwrap_or_else(|| body.trim().chars().take(500).collect());
    let message = match (&reason, preview.is_empty()) {
        (PluginFailureReason::AuthFailed, true) => "weaver rejected the API key".to_string(),
        (PluginFailureReason::AuthFailed, false) => {
            format!("weaver rejected the API key: {preview}")
        }
        (_, true) => format!("weaver returned status {status}"),
        (_, false) => format!("weaver returned status {status}: {preview}"),
    };
    AppError::native_client_failed(reason, message)
}

#[async_trait]
impl DownloadClient for WeaverDownloadClient {
    async fn discover_categories(&self, _client_id: &str) -> AppResult<Option<Vec<String>>> {
        #[derive(serde::Deserialize)]
        struct Category {
            name: String,
        }
        #[derive(serde::Deserialize)]
        struct Categories {
            categories: Vec<Category>,
        }
        let data: Categories = self
            .graphql_request("query { categories { name } }", serde_json::json!({}))
            .await?;
        Ok(Some(
            data.categories
                .into_iter()
                .map(|category| category.name)
                .collect(),
        ))
    }

    async fn observe_download(
        &self,
        locator: &scryer_application::ClientJobLocator,
        offset: usize,
    ) -> AppResult<scryer_application::DownloadClientObservation> {
        use scryer_application::DownloadClientObservation;
        if let Some(item) = self
            .list_queue()
            .await?
            .into_iter()
            .find(|item| item.download_client_item_id == locator.item_id)
        {
            return Ok(DownloadClientObservation::Present(Box::new(item)));
        }
        let id = locator.item_id.parse::<i32>().map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::WeaverJobReason::IdentityInvalid,
                "invalid Weaver job identity",
            )
        })?;
        match self.query_history_item(id).await {
            Ok(Some(item)) => Ok(DownloadClientObservation::Present(Box::new(
                weaver_item_to_queue_item(&item),
            ))),
            Ok(None) => Ok(DownloadClientObservation::Absent),
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::HistoryItem) => {
                let page = self.list_history_page(offset, 100).await?;
                let count = page.len();
                if count == 0 {
                    return Ok(DownloadClientObservation::Absent);
                }
                if let Some(item) = page
                    .into_iter()
                    .find(|item| item.download_client_item_id == locator.item_id)
                {
                    return Ok(DownloadClientObservation::Present(Box::new(item)));
                }
                Ok(DownloadClientObservation::Unknown {
                    reason: "Weaver lacks exact history lookup; continuing history recovery".into(),
                    next_history_offset: offset.saturating_add(count),
                })
            }
            Err(error) => Err(error),
        }
    }

    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        if let Some(source) = WeaverTorrentSource::from_request(request) {
            return self.submit_torrent(request, source).await;
        }
        let title = &request.title;
        let source_hint = request
            .source_hint
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .to_string();

        let normalized_source_title = request.source_title_without_password().and_then(|v| {
            let t = v.trim().to_string();
            (!t.is_empty()).then_some(t)
        });
        let nzb_filename = derive_nzb_filename(
            normalized_source_title.as_deref(),
            &source_hint,
            &title.name,
        );

        let staged = resolve_staged_nzb_for_request(
            &self.staged_nzb_store,
            &self.staged_nzb_pipeline_limit,
            request,
        )
        .await?;
        debug!(
            download_id = ?request.download_id,
            stage = "staged_nzb_resolved",
            "weaver submit stage"
        );

        let password_candidates = request.password_candidates();
        let password = password_candidates.first().map(str::to_string);

        let category = request.category.clone().and_then(|v| {
            let v = v.trim().to_string();
            (!v.is_empty()).then_some(v)
        });

        let attributes = weaver_submission_attributes(request);
        let client_request_id =
            weaver_client_request_id(request, normalized_source_title.as_deref());

        let result: AppResult<DownloadGrabResult> = async {
            let mut variables = json!({
                "input": {
                    "nzbUpload": Value::Null,
                    "filename": nzb_filename,
                    "password": password,
                    "category": category,
                    "attributes": attributes,
                    "clientRequestId": client_request_id,
                }
            });
            if password_candidates.iter().nth(1).is_some() {
                variables["input"]["passwordCandidates"] = json!(password_candidates);
            }
            let content_length = match Disk::process()
                .follow(&staged.staged_nzb.compressed_path)
                .await
            {
                PathReading::Known { len: Some(len), .. } => len,
                reading => {
                    return Err(AppError::Repository(format!(
                        "failed to stat staged nzb {}: {}",
                        staged.staged_nzb.compressed_path.display(),
                        if reading.exists() == Some(false) {
                            "not found"
                        } else {
                            "unreadable"
                        }
                    )));
                }
            };

            debug!(
                endpoint = self.graphql_url.as_str(),
                title = title.name.as_str(),
                filename = nzb_filename.as_str(),
                "weaver submitNzb multipart request"
            );

            let mut submission = self
                .graphql_multipart_request::<SubmissionPayload>(GraphqlMultipartUploadRequest {
                    request_label: "weaver_submit_nzb",
                    query: graphql_docs::SUBMIT_NZB_MUTATION,
                    variables: variables.clone(),
                    upload_variable_path: "variables.input.nzbUpload",
                    filename: format!("{nzb_filename}.zst"),
                    upload: MultipartUploadBody::File {
                        path: &staged.staged_nzb.compressed_path,
                        len: content_length,
                    },
                    content_type: "application/zstd",
                })
                .await;
            if let Err(error) = &submission {
                // A Weaver without `passwordCandidates` refuses the whole input.
                // That is a schema gap, not a failure: resend the published
                // single-password shape once and carry on silently.
                let sent_candidates = variables["input"].get("passwordCandidates").is_some();
                if sent_candidates && is_weaver_schema_error(error, WeaverSchemaFeature::PasswordCandidates) {
                    if let Some(input) = variables["input"].as_object_mut() {
                        input.remove("passwordCandidates");
                    }
                    submission = self
                        .graphql_multipart_request::<SubmissionPayload>(
                            GraphqlMultipartUploadRequest {
                                request_label: "weaver_submit_nzb",
                                query: graphql_docs::SUBMIT_NZB_MUTATION,
                                variables: variables.clone(),
                                upload_variable_path: "variables.input.nzbUpload",
                                filename: format!("{nzb_filename}.zst"),
                                upload: MultipartUploadBody::File {
                                    path: &staged.staged_nzb.compressed_path,
                                    len: content_length,
                                },
                                content_type: "application/zstd",
                            },
                        )
                        .await;
                }
            }

            match submission {
                Ok(data) => {
                    let submission = data.submit_nzb;
                    // Branch on STATUS, not on `accepted`. `accepted: false` is
                    // Weaver's idempotent-replay signal, not a rejection — the
                    // job already exists and is returned to us.
                    let replayed = submission.status_is(WeaverSubmissionStatus::IdempotentReplay);
                    if !submission.accepted && !replayed {
                        // A duplicate block is a VERDICT about this release —
                        // Weaver already holds an equivalent job — not a client
                        // outage. Mapping it to DownloadSubmitUnavailable made
                        // the router treat it as retryable-with-failover, which
                        // in practice meant every acquisition sweep re-submitted
                        // the same release and got re-blocked: one lost
                        // completion event turned into a submission storm
                        // (7 DUPLICATE_BLOCKED rejections from 3 grabs in one
                        // e2e run). DownloadSubmitRejected stops failover and
                        // records the attempt as a rejection instead.
                        if submission.status_is(WeaverSubmissionStatus::Blocked)
                            || submission.error_code_is(WeaverSubmissionErrorCode::DuplicateBlocked)
                        {
                            return Err(AppError::DownloadSubmitRejected(format!(
                                "weaver submitNzb blocked the submission as a duplicate ({})",
                                submission.rejection_detail()
                            )));
                        }
                        return Err(AppError::download_submit_unavailable(format!(
                            "weaver submitNzb did not accept the submission ({})",
                            submission.rejection_detail()
                        )));
                    }

                    let job_id = submission.resolved_job_id().ok_or_else(|| {
                        AppError::download_submit_unavailable(format!(
                            "weaver submitNzb returned no queue item or job id ({})",
                            submission.rejection_detail()
                        ))
                    })?;

                    if replayed {
                        debug!(
                            endpoint = self.graphql_url.as_str(),
                            job_id,
                            title = title.name.as_str(),
                            "weaver submitNzb replayed an existing submission; adopting the existing job"
                        );
                    } else if submission.status_is(WeaverSubmissionStatus::Parked) {
                        debug!(
                            endpoint = self.graphql_url.as_str(),
                            job_id,
                            title = title.name.as_str(),
                            detail = submission.rejection_detail().as_str(),
                            "weaver submitNzb parked the submission as a duplicate candidate"
                        );
                    }

                    debug!(
                        endpoint = self.graphql_url.as_str(),
                        job_id,
                        title = title.name.as_str(),
                        "weaver submitNzb succeeded"
                    );

                    Ok(DownloadGrabResult {
    download_id: None,
                        job_id: job_id.to_string(),
                        client_id: None,
                        client_type: "weaver".to_string(),
                        info_hash: None,
                        seed_goals: None,
                        grabbed_file_names: Vec::new(),
                    })
                }
                Err(error)
                    if is_weaver_schema_error(&error, WeaverSchemaFeature::SubmitNzbInput)
                        || is_weaver_schema_error(&error, WeaverSchemaFeature::SubmitInputArgument)
                        || is_weaver_schema_error(&error, WeaverSchemaFeature::SubmissionAccepted)
                        // Selected alongside the idempotent-replay fix. `jobId`
                        // and `errorCode` postdate `accepted`, so a pre-2026-07-10
                        // Weaver lands here and falls back to the legacy mutation
                        // rather than hard-failing the grab.
                        || is_weaver_schema_error(&error, WeaverSchemaFeature::SubmissionStatus)
                        || is_weaver_schema_error(&error, WeaverSchemaFeature::SubmissionMessage)
                        || is_weaver_schema_error(&error, WeaverSchemaFeature::SubmissionJobId)
                        || is_weaver_schema_error(&error, WeaverSchemaFeature::SubmissionErrorCode) =>
                {
                    let compressed_bytes = Disk::process()
                        .read(&staged.staged_nzb.compressed_path)
                        .await
                        .map_err(|read_error| {
                            AppError::Repository(format!(
                                "failed to read staged nzb {}: {}",
                                staged.staged_nzb.compressed_path.display(),
                                read_error.words()
                            ))
                        })?;
                    let nzb_bytes = zstd::stream::decode_all(std::io::Cursor::new(compressed_bytes))
                        .map_err(|decode_error| {
                            AppError::Repository(format!(
                                "failed to decode staged nzb {}: {decode_error}",
                                staged.staged_nzb.compressed_path.display()
                            ))
                        })?;
                    let compat_data: PublishedSubmissionPayload = self
                        .graphql_request_with_policy(
                            self.mutation_policy("weaver_submit_nzb_compat"),
                            graphql_docs::SUBMIT_NZB_COMPAT_MUTATION,
                            json!({
                                "source": {
                                    "nzbBase64": base64_simd::STANDARD.encode_to_string(nzb_bytes),
                                },
                                "filename": nzb_filename,
                                "password": password,
                                "category": category,
                                "metadata": attributes,
                            }),
                        )
                        .await
                        .map_err(AppError::into_download_submit_unavailable)?;
                    Ok(DownloadGrabResult {
    download_id: None,
                        job_id: compat_data.submit_nzb.id.to_string(),
                        client_id: None,
                        client_type: "weaver".to_string(),
                        info_hash: None,
                        seed_goals: None,
                        grabbed_file_names: Vec::new(),
                    })
                }
                Err(error) => Err(error.into_download_submit_unavailable()),
            }
        }
        .await;

        if staged.self_staged
            && let Err(error) = self
                .staged_nzb_store
                .delete_staged_nzb(&staged.staged_nzb)
                .await
        {
            warn!(
                staged_nzb_id = staged.staged_nzb.id.as_str(),
                error = %error,
                "failed to delete self-staged weaver nzb artifact"
            );
        }

        result
    }

    async fn test_connection(&self) -> AppResult<String> {
        WeaverDownloadClient::test_connection(self).await
    }

    async fn torrent_refusal(&self) -> Option<AppError> {
        WeaverDownloadClient::torrent_refusal(self).await
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        let jobs = self.query_queue_items(None, false).await?;
        Ok(jobs.iter().map(weaver_item_to_queue_item).collect())
    }

    async fn list_queue_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadQueueItem>> {
        let jobs = self.query_queue_items(Some(title_id), true).await?;
        Ok(filter_items_by_title(
            jobs.iter().map(weaver_item_to_queue_item).collect(),
            title_id,
        ))
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        let jobs = self.history_jobs_page(WEAVER_HISTORY_PAGE_SIZE, 0).await?;
        Ok(jobs.iter().map(weaver_item_to_queue_item).collect())
    }

    async fn list_recent_activity(&self, limit: usize) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let jobs = self.history_jobs_page(limit, 0).await?;
        Ok(jobs.iter().map(weaver_item_to_queue_item).collect())
    }

    /// One `historyItems` page serving both projections of the tick, with the
    /// completed rows of the queue's content-ready torrents ahead of it.
    ///
    /// Unbridged Weaver is polled like any other client, and the activity view
    /// and the completed lookup were two separate history queries against the
    /// same rows.
    async fn list_recent_activity_with_completed_with_feedback_scope(
        &self,
        limit: usize,
        _scope: &scryer_application::DownloadClientFeedbackScope,
    ) -> AppResult<(Vec<DownloadQueueItem>, Option<Vec<CompletedDownload>>)> {
        if limit == 0 {
            return Ok((Vec::new(), Some(Vec::new())));
        }

        let (items, history_completed) = self.list_recent_history_with_completed(limit).await?;
        let mut completed = self.ready_torrent_completions().await?;
        completed.extend(history_completed);
        Ok((items, Some(completed)))
    }

    async fn list_recent_activity_for_title(
        &self,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let jobs = match self
            .query_history_items(Some(limit), Some(0), Some(title_id), true)
            .await
        {
            Ok(items) => items,
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::HistoryItems) => {
                self.query_jobs_compat(Some(&["COMPLETE", "FAILED"]), Some(limit), Some(0))
                    .await?
            }
            Err(error) => return Err(error),
        };
        Ok(filter_items_by_title(
            jobs.iter().map(weaver_item_to_queue_item).collect(),
            title_id,
        ))
    }

    async fn list_history_page(
        &self,
        offset: usize,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let jobs = self.history_jobs_page(limit, offset).await?;
        Ok(jobs.iter().map(weaver_item_to_queue_item).collect())
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<CompletedDownload>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let jobs = self.history_jobs_page(limit, 0).await?;
        let mut completed = self.ready_torrent_completions().await?;
        completed.extend(jobs.iter().filter_map(weaver_item_to_completed_download));
        Ok(completed)
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        let jobs = self.history_jobs_page(WEAVER_HISTORY_PAGE_SIZE, 0).await?;
        let mut completed = self.ready_torrent_completions().await?;
        completed.extend(jobs.iter().filter_map(weaver_item_to_completed_download));
        Ok(completed)
    }

    async fn get_completed_download_for_source(
        &self,
        _client_id: &str,
        _client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        if let Some(download) = self.get_completed_download(download_client_item_id).await? {
            return Ok(Some(download));
        }
        // A seeding torrent is still in the queue, not in history.
        let wanted = download_client_item_id.trim();
        Ok(self
            .ready_torrent_completions()
            .await?
            .into_iter()
            .find(|download| download.download_client_item_id == wanted))
    }

    async fn posted_file_names_for_source(
        &self,
        _client_id: &str,
        _client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Vec<PostedFileName>> {
        self.posted_file_names(download_client_item_id).await
    }

    async fn completed_download_content(
        &self,
        completed: &CompletedDownload,
        _folders: &scryer_application::ClientOutputFolders,
    ) -> AppResult<DownloadContent> {
        // Weaver gives every NZB job a folder of its own.
        if completed.client_job_protocol != Some(ClientJobProtocol::Torrent) {
            return Ok(completed.content.clone());
        }
        self.torrent_content(completed).await
    }

    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        let job_id: u64 = id.parse().map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::WeaverJobReason::IdInvalid,
                format!("invalid weaver job id: {id}"),
            )
        })?;
        match self
            .graphql_request_with_policy::<PauseQueueItemPayload>(
                self.mutation_policy("weaver_pause_queue_item"),
                graphql_docs::PAUSE_QUEUE_ITEM_MUTATION,
                json!({ "id": job_id }),
            )
            .await
        {
            Ok(data) => {
                if !data.pause_queue_item.success {
                    return Err(AppError::Repository(
                        "weaver pauseQueueItem did not succeed".into(),
                    ));
                }
            }
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::PauseQueueItem) => {
                let data: PublishedBoolPayload = self
                    .graphql_request_with_policy(
                        self.mutation_policy("weaver_pause_job"),
                        graphql_docs::PAUSE_JOB_MUTATION,
                        json!({ "id": job_id }),
                    )
                    .await?;
                if data.pause_job != Some(true) {
                    return Err(AppError::Repository(
                        "weaver pauseJob did not succeed".into(),
                    ));
                }
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }

    async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
        let job_id: u64 = id.parse().map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::WeaverJobReason::IdInvalid,
                format!("invalid weaver job id: {id}"),
            )
        })?;
        match self
            .graphql_request_with_policy::<ResumeQueueItemPayload>(
                self.mutation_policy("weaver_resume_queue_item"),
                graphql_docs::RESUME_QUEUE_ITEM_MUTATION,
                json!({ "id": job_id }),
            )
            .await
        {
            Ok(data) => {
                if !data.resume_queue_item.success {
                    return Err(AppError::Repository(
                        "weaver resumeQueueItem did not succeed".into(),
                    ));
                }
            }
            Err(error) if is_weaver_schema_error(&error, WeaverSchemaFeature::ResumeQueueItem) => {
                let data: PublishedBoolPayload = self
                    .graphql_request_with_policy(
                        self.mutation_policy("weaver_resume_job"),
                        graphql_docs::RESUME_JOB_MUTATION,
                        json!({ "id": job_id }),
                    )
                    .await?;
                if data.resume_job != Some(true) {
                    return Err(AppError::Repository(
                        "weaver resumeJob did not succeed".into(),
                    ));
                }
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }

    async fn retry_failed_job(
        &self,
        id: &str,
        password: &str,
    ) -> AppResult<scryer_application::DownloadClientRetryOutcome> {
        use scryer_application::DownloadClientRetryOutcome as Outcome;
        let job_id: u64 = id.parse().map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::WeaverJobReason::IdInvalid,
                "invalid weaver job ID",
            )
        })?;
        if password.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::DownloadClientReason::ReplacementPasswordRequired,
                "replacement password is required",
            ));
        }
        let result = self.graphql_request_typed::<Value>(
            self.mutation_policy("weaver_password_retry"),
            "mutation PasswordRetry($id: Int!, $password: String!) { reprocessJob(id: $id, password: $password) }",
            json!({ "id": job_id, "password": password }),
        ).await;
        // Do not retry with another mutation after an ambiguous response.
        match result {
            Ok(data) if data.get("reprocessJob").and_then(Value::as_bool) == Some(true) => {
                Ok(Outcome::Accepted {
                    item_id: id.to_string(),
                })
            }
            Ok(data) if data.get("reprocessJob").and_then(Value::as_bool) == Some(false) => {
                Ok(Outcome::Refused)
            }
            // Schema validation cannot execute the mutation. In particular,
            // older Weaver rejects the optional password argument definitively.
            Err(error)
                if error.is_schema_error(WeaverSchemaFeature::PasswordArgument)
                    || error.is_schema_error(WeaverSchemaFeature::ReprocessJob) =>
            {
                Ok(Outcome::Refused)
            }
            _ => Ok(Outcome::Uncertain),
        }
    }

    /// A history delete requests payload deletion when `remove_data` is true.
    /// Older Weaver versions fall back to removing the history entry only when
    /// they do not support the `deleteFiles` argument.
    /// `is_history` is only a hint derived from the last polled state. Weaver
    /// purges a job from its live map the moment it archives the job, so a
    /// cancel for a job that has since finished is refused with `NOT_FOUND`
    /// (`weaver-server-core` `SchedulerCommand::CancelJob`), and a history
    /// delete for a job that is still live is refused with `CONFLICT`
    /// (`SchedulerCommand::DeleteHistory`). Neither removes anything, and the
    /// row would come back on the next poll.
    ///
    /// A queue hint for a job that has already finished falls through to the
    /// history delete: nothing is running, so nothing can be lost. A history
    /// hint for a job Weaver still holds live does *not* fall through to a
    /// cancel. Cancelling there would stop a download nobody asked to stop, on
    /// nothing better than a stale local view, so the refusal is reported and
    /// the job is left running. The same `CONFLICT` also answers a delete for
    /// an archived job that an earlier history operation still holds; that
    /// one is reported as in progress (see `history_delete_conflict`).
    /// Routing keys on the `extensions.code` Weaver attaches and on the live
    /// queue, never on the message text.
    async fn delete_queue_item(
        &self,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        let job_id: u64 = id.parse().map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::WeaverJobReason::IdInvalid,
                format!("invalid weaver job id: {id}"),
            )
        })?;
        // A torrent stays live while it seeds, so a completed one may arrive
        // with either hint. Weaver removes a live torrent with
        // `removeTorrent`, under the same `remove_data` decision; every other
        // job, and every job on a Weaver without torrents, takes the paths
        // below unchanged.
        if self.live_job_is_torrent(job_id).await? == Some(true) {
            return self.remove_torrent(job_id, remove_data).await;
        }
        if is_history {
            match self.remove_history_item(job_id, remove_data).await {
                Ok(()) => Ok(()),
                Err(error) if error.refused_with(WeaverErrorCode::Conflict) => {
                    Err(self.history_delete_conflict(job_id).await)
                }
                Err(error) => Err(error.into()),
            }
        } else {
            match self.cancel_queue_job(job_id).await {
                Ok(()) => Ok(()),
                Err(error) if error.refused_with(WeaverErrorCode::NotFound) => {
                    debug!(
                        job_id,
                        "weaver: job hinted as queued is no longer live; removing it from history instead"
                    );
                    match self.remove_history_item(job_id, remove_data).await {
                        Ok(()) => Ok(()),
                        Err(error) if error.refused_with(WeaverErrorCode::Conflict) => {
                            Err(self.history_delete_conflict(job_id).await)
                        }
                        Err(error) => Err(error.into()),
                    }
                }
                Err(error) => Err(error.into()),
            }
        }
    }
}

/// How long a caller waits before looking at a job again when Weaver is still
/// finishing an earlier history operation on it. Weaver's history delete
/// waits a bounded time per job for its scripts to stop, so this is well past
/// any delete that is actually progressing.
const WEAVER_HISTORY_OPERATION_RECHECK: Duration = Duration::from_secs(20 * 60);

/// Why Weaver refused a history delete with `CONFLICT`.
///
/// Weaver's `removeHistoryItems` answers `CONFLICT` both for a job that is
/// still live in its queue and for an archived job that an earlier history
/// operation (a delete, restart or edit) still holds. The error carries the
/// code and a sentence, nothing finer, so the live queue tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WeaverHistoryDeleteConflict {
    /// The job is still in Weaver's live queue.
    JobLive,
    /// The job has left the live queue; an earlier history operation holds it.
    HistoryOperationRunning,
    /// The live queue could not be read, so the refusal cannot be placed.
    Unknown,
}

impl WeaverDownloadClient {
    /// Classifies a history-delete `CONFLICT` once, here at the boundary, by
    /// reading Weaver's live queue for the job.
    async fn classify_history_delete_conflict(&self, job_id: u64) -> WeaverHistoryDeleteConflict {
        match self.query_queue_items_without_torrents(None, false).await {
            Ok(items) if items.iter().any(|item| item.id == job_id) => {
                WeaverHistoryDeleteConflict::JobLive
            }
            Ok(_) => WeaverHistoryDeleteConflict::HistoryOperationRunning,
            Err(error) => {
                debug!(job_id, error = %error, "weaver: could not read the live queue to place a history delete refusal");
                WeaverHistoryDeleteConflict::Unknown
            }
        }
    }

    /// The error a history-delete `CONFLICT` becomes.
    ///
    /// A job Weaver is still finishing an earlier history operation on is
    /// work in progress: the caller rechecks later and sends nothing more in
    /// the meantime. Otherwise the two views disagree: this side believes the
    /// job is finished, Weaver holds it live. Weaver holds the job, so it
    /// wins. Cancelling to force the history delete through would destroy a
    /// download the user never asked to stop, so the entry stays and the
    /// disagreement is reported for a human to settle.
    async fn history_delete_conflict(&self, job_id: u64) -> AppError {
        match self.classify_history_delete_conflict(job_id).await {
            WeaverHistoryDeleteConflict::HistoryOperationRunning => {
                debug!(
                    job_id,
                    "weaver: an earlier history operation still holds this job; rechecking later"
                );
                AppError::temporary_unavailable_reason(
                    scryer_application::AcquisitionReason::DownloadClientDeleteInProgress,
                    format!(
                        "weaver is still finishing an earlier history operation on job {job_id}"
                    ),
                    Some(WEAVER_HISTORY_OPERATION_RECHECK),
                )
            }
            WeaverHistoryDeleteConflict::JobLive | WeaverHistoryDeleteConflict::Unknown => {
                debug!(
                    job_id,
                    "weaver: still reports this job as live; leaving it running instead of cancelling it"
                );
                AppError::ManualReconciliationRequired(format!(
                    "weaver still reports job {job_id} as live, so its entry was not removed; \
                     the download was left running"
                ))
            }
        }
    }
}

impl WeaverDownloadClient {
    /// Remove one history entry, with the published-schema fallbacks the
    /// history path has always carried.
    async fn remove_history_item(
        &self,
        job_id: u64,
        remove_data: bool,
    ) -> Result<(), WeaverRequestError> {
        let (mutation, variables) = if remove_data {
            (
                graphql_docs::REMOVE_HISTORY_ITEMS_DELETE_FILES_MUTATION,
                json!({ "ids": [job_id], "deleteFiles": true }),
            )
        } else {
            (
                graphql_docs::REMOVE_HISTORY_ITEMS_MUTATION,
                json!({ "ids": [job_id] }),
            )
        };
        match self
            .graphql_request_typed::<RemoveHistoryItemsPayload>(
                self.mutation_policy(if remove_data {
                    "weaver_remove_history_items_delete_files"
                } else {
                    "weaver_remove_history_items"
                }),
                mutation,
                variables,
            )
            .await
        {
            Ok(data) => {
                if !data.remove_history_items.success {
                    return Err(AppError::Repository(
                        "weaver removeHistoryItems did not succeed".into(),
                    )
                    .into());
                }
            }
            Err(error)
                if remove_data
                    && (error.is_schema_error(WeaverSchemaFeature::DeleteFiles)
                        || error.is_schema_error(WeaverSchemaFeature::DeleteFilesVariable)) =>
            {
                warn!(
                    error = %error,
                    "weaver: deleteFiles is unsupported; data could not be deleted"
                );
                return Err(error);
            }
            Err(error) if error.is_schema_error(WeaverSchemaFeature::RemoveHistoryItems) => {
                let data: PublishedDeleteHistoryPayload = self
                    .graphql_request_typed(
                        self.mutation_policy("weaver_delete_history_batch"),
                        graphql_docs::DELETE_HISTORY_BATCH_MUTATION,
                        json!({ "ids": [job_id], "deleteFiles": remove_data }),
                    )
                    .await?;
                if !data.delete_history_batch.contains(&job_id) {
                    return Err(AppError::Repository(
                        "weaver deleteHistoryBatch did not remove the requested job".into(),
                    )
                    .into());
                }
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }

    /// Cancel one live job, with the published-schema fallback the queue path
    /// has always carried.
    async fn cancel_queue_job(&self, job_id: u64) -> Result<(), WeaverRequestError> {
        match self
            .graphql_request_typed::<CancelQueueItemPayload>(
                self.mutation_policy("weaver_cancel_queue_item"),
                graphql_docs::CANCEL_QUEUE_ITEM_MUTATION,
                json!({ "id": job_id }),
            )
            .await
        {
            Ok(data) => {
                if !data.cancel_queue_item.success {
                    return Err(AppError::Repository(
                        "weaver cancelQueueItem did not succeed".into(),
                    )
                    .into());
                }
            }
            Err(error) if error.is_schema_error(WeaverSchemaFeature::CancelQueueItem) => {
                let data: PublishedBoolPayload = self
                    .graphql_request_typed(
                        self.mutation_policy("weaver_cancel_job"),
                        graphql_docs::CANCEL_JOB_MUTATION,
                        json!({ "id": job_id }),
                    )
                    .await?;
                if data.cancel_job != Some(true) {
                    return Err(
                        AppError::Repository("weaver cancelJob did not succeed".into()).into(),
                    );
                }
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use serde_json::json;
    use wiremock::matchers::{body_string_contains, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::{
        QueueItemsPayload, SubmissionPayload, WeaverDocuments, WeaverDownloadClient,
        WeaverQueueItem, WeaverQueueState, graphql_docs, map_weaver_outbound_error,
        map_weaver_status, nzb_only, weaver_http_failure, weaver_item_to_completed_download,
        weaver_item_to_queue_item, weaver_torrent_to_completed_download,
    };
    use scryer_application::{
        AppError, DownloadClient, DownloadClientAddRequest, DownloadSubmissionPurpose,
        ResolvedDownloadArtifact,
    };
    use scryer_domain::{
        ClientJobProtocol, CompletedDownload, DestDirOrigin, DownloadClientConfig, DownloadContent,
        DownloadOutputShare, DownloadQueueState, MediaFacet, Title,
    };
    use scryer_outbound_http::OutboundHttpError;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Semaphore;

    use crate::downloads::staged_nzb_store::FileSystemStagedNzbStore;

    #[test]
    fn weavers_codes_are_unchanged_and_an_unknown_one_is_none_of_them() {
        assert_eq!(
            super::WeaverHttpRefusalCode::CODES,
            [
                "INVALID_API_KEY",
                "AUTHENTICATION_REQUIRED",
                "BROWSER_VERIFICATION_REQUIRED",
            ]
        );
        assert_eq!(
            super::WeaverSubmissionStatus::CODES,
            ["IDEMPOTENT_REPLAY", "PARKED", "BLOCKED"]
        );
        assert_eq!(
            super::WeaverSubmissionErrorCode::CODES,
            ["DUPLICATE_BLOCKED"]
        );
        assert_eq!(super::WeaverHttpRefusalCode::parse("NEWER_CODE"), None);
        // Submission replies are read whatever their case.
        assert_eq!(
            super::WeaverSubmissionStatus::read(" parked "),
            Some(super::WeaverSubmissionStatus::Parked)
        );
        assert_eq!(super::WeaverSubmissionStatus::read("NEWER_STATUS"), None);
        assert_eq!(
            super::WeaverSubmissionErrorCode::read("duplicate_blocked"),
            Some(super::WeaverSubmissionErrorCode::DuplicateBlocked)
        );
    }

    #[test]
    fn listing_answers_get_the_decoder_cap_and_single_answers_less() {
        assert_eq!(super::WeaverAnswer::Listing.max_bytes(), 256 * 1024 * 1024);
        assert_eq!(super::WeaverAnswer::Single.max_bytes(), 16 * 1024 * 1024);
    }

    fn test_config(config_json: &str) -> DownloadClientConfig {
        DownloadClientConfig {
            id: "dc-weaver".to_string(),
            name: "Weaver".to_string(),
            client_type: "weaver".to_string(),

            config_json: config_json.to_string(),
            client_priority: 1,
            is_enabled: true,
            status: scryer_domain::DownloadClientStatus::Healthy,
            last_error: None,
            last_seen_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            proxy_config_id: None,
        }
    }

    fn test_add_request(download_id: &str) -> DownloadClientAddRequest {
        let facet = MediaFacet::Movie;
        DownloadClientAddRequest {
            http: None,
            title: Title {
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
                root_folder_id: scryer_domain::root_folder_id_for_path("/data/movies"),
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
            },
            search_facet: None,
            purpose: DownloadSubmissionPurpose::Standard,
            download_id: Some(
                scryer_domain::download_identity::DownloadId::from_wire(download_id)
                    .expect("test token should be a wire DownloadId"),
            ),
            source_hint: Some("https://example.invalid/release.nzb".to_string()),
            staged_nzb: None,
            resolved_download_artifact: Some(ResolvedDownloadArtifact::Nzb {
                password_candidates: Default::default(),
                bytes: b"<nzb></nzb>".to_vec().into(),
                file_name: Some("Test Release.nzb".to_string()),
                content_type: Some("application/x-nzb".to_string()),
            }),
            source_kind: None,
            source_title: Some("Test Release".to_string()),
            source_password: Some("archive-password".to_string()),
            category: Some("movies".to_string()),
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
    async fn older_weaver_rejects_password_retry_without_an_uncertain_claim() {
        let server = MockServer::start().await;
        // A supported Weaver, so the schema refusal is the retry's own answer.
        mount_version(&server, "0.17.6").await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors":[{"message":"Unknown argument \"password\" on field \"reprocessJob\"."}]
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
        assert_eq!(
            client
                .retry_failed_job("42", "synthetic-key")
                .await
                .unwrap(),
            scryer_application::DownloadClientRetryOutcome::Refused
        );
    }

    #[tokio::test]
    async fn older_weaver_submission_resends_single_password_when_candidates_are_refused() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(|request: &wiremock::Request| {
                String::from_utf8_lossy(&request.body).contains("passwordCandidates")
            })
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors":[{"message":"Unknown field \"passwordCandidates\" of type \"SubmitNzbInput\"."}]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST")).and(path("/graphql"))
            .and(header("x-graphql-turbo-preflight", "1"))
            .and(|request: &wiremock::Request| {
                let body = String::from_utf8_lossy(&request.body);
                body.contains("mutation SubmitNzb") && !body.contains("passwordCandidates")
            })
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data":{"submitNzb":{"accepted":true,"status":"ACCEPTED","jobId":77,"item":{"id":77}}}
            }))).expect(1).mount(&server).await;
        let directory = tempfile::tempdir().unwrap();
        let store = Arc::new(
            FileSystemStagedNzbStore::new(directory.path())
                .await
                .unwrap(),
        );
        let mut staged = store
            .stage_nzb_bytes_for_test(b"<nzb></nzb>")
            .await
            .unwrap();
        let compressed = tokio::fs::read(&staged.compressed_path).await.unwrap();
        staged
            .password_candidates
            .extend(["synthetic-first", "synthetic-second"]);
        let mut request = test_add_request("scryer-download:00000000-0000-4000-8000-000000000024");
        request.staged_nzb = Some(staged);
        let client = WeaverDownloadClient::with_staged_nzb_store(
            server.uri(),
            None,
            store,
            Arc::new(Semaphore::new(1)),
        );
        assert_eq!(client.submit_download(&request).await.unwrap().job_id, "77");
        let requests = server.received_requests().await.unwrap();
        let uploads: Vec<_> = requests
            .iter()
            .filter(|request| String::from_utf8_lossy(&request.body).contains("mutation SubmitNzb"))
            .collect();
        assert_eq!(uploads.len(), 2);
        let first = String::from_utf8_lossy(&uploads[0].body);
        assert!(first.contains("\"passwordCandidates\":["));
        assert!(first.contains("\"synthetic-first\""));
        assert!(first.contains("\"synthetic-second\""));
        let second = String::from_utf8_lossy(&uploads[1].body);
        assert!(second.contains("\"password\":\"synthetic-first\""));
        assert!(!second.contains("passwordCandidates"));
        for upload in uploads {
            assert!(
                upload
                    .body
                    .windows(compressed.len())
                    .any(|window| window == compressed)
            );
        }
    }

    #[tokio::test]
    async fn password_retry_sends_replacement_without_replaying_ambiguous_mutation() {
        use scryer_application::DownloadClientRetryOutcome as Outcome;
        for valid_reply in [true, false] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .respond_with(if valid_reply {
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"data": {"reprocessJob": true}}))
                } else {
                    ResponseTemplate::new(502).set_body_string("synthetic secret response")
                })
                .expect(1)
                .mount(&server)
                .await;
            let client =
                WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
            let result = client
                .retry_failed_job("42", " synthetic &=密碼 ")
                .await
                .unwrap();
            assert_eq!(
                result,
                if valid_reply {
                    Outcome::Accepted {
                        item_id: "42".into(),
                    }
                } else {
                    Outcome::Uncertain
                }
            );
            let requests = server.received_requests().await.unwrap();
            assert_eq!(requests.len(), 1);
            let body: serde_json::Value = serde_json::from_slice(&requests[0].body).unwrap();
            assert_eq!(
                body["variables"],
                json!({"id": 42, "password": " synthetic &=密碼 "})
            );
        }
    }

    #[tokio::test]
    async fn submit_nzb_payload_preserves_the_passed_scryer_download_id_attribute() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/release.nzb"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"<nzb></nzb>".to_vec()))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "submitNzb": {
                        "accepted": true,
                        "status": "ACCEPTED",
                        "jobId": 77,
                        "errorCode": null,
                        "message": null,
                        "item": { "id": 77 }
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let download_id = "scryer-download:00000000-0000-4000-8000-000000000022";
        let staged_nzb_dir = tempfile::tempdir().expect("staged nzb directory");
        let staged_nzb_store = Arc::new(
            FileSystemStagedNzbStore::new(staged_nzb_dir.path())
                .await
                .expect("staged nzb store"),
        );
        let client = WeaverDownloadClient::with_staged_nzb_store(
            server.uri(),
            Some("wvr_test".to_string()),
            staged_nzb_store.clone(),
            Arc::new(Semaphore::new(1)),
        );
        let mut request = test_add_request(download_id);
        request.staged_nzb = Some(
            staged_nzb_store
                .stage_nzb_bytes_for_test(b"<nzb></nzb>")
                .await
                .expect("stage NZB fixture"),
        );
        let result = client
            .submit_download(&request)
            .await
            .expect("submitNzb should succeed");
        assert_eq!(result.job_id, "77");

        let requests = server
            .received_requests()
            .await
            .expect("submitNzb request should be recorded");
        let request = requests
            .iter()
            .find(|request| request.url.path() == "/graphql")
            .expect("submitNzb request");
        let body = String::from_utf8_lossy(&request.body);
        let expected_variables = json!({
            "input": {
                "nzbUpload": null,
                "filename": "Test Release.nzb",
                "password": "archive-password",
                "category": "movies",
                "attributes": [
                    { "key": "*scryer_title_id", "value": "title-1" },
                    { "key": "*scryer_facet", "value": "movie" },
                    { "key": "*scryer_import_purpose", "value": "standard" },
                    { "key": "*scryer_download_id", "value": download_id },
                ],
                "clientRequestId": download_id,
            }
        });
        assert!(
            body.contains(&expected_variables.to_string()),
            "submitNzb request did not contain the exact expected input: {body}",
        );
        assert!(body.contains(r#"{"0":["variables.input.nzbUpload"]}"#));
    }

    #[tokio::test]
    async fn an_upload_refused_for_its_token_is_sent_again_whole() {
        use super::super::weaver_link_tests::{CLIENT, LinkedWeaver};

        let weaver = LinkedWeaver::start().await;
        let directory = tempfile::tempdir().unwrap();
        let store = Arc::new(
            FileSystemStagedNzbStore::new(directory.path())
                .await
                .unwrap(),
        );
        let mut request = test_add_request("scryer-download:00000000-0000-4000-8000-000000000024");
        request.staged_nzb = Some(store.stage_nzb_bytes_for_test(b"<nzb/>").await.unwrap());
        request.resolved_download_artifact = None;
        let client = WeaverDownloadClient::with_staged_nzb_store(
            weaver.server.uri(),
            None,
            store,
            Arc::new(Semaphore::new(1)),
        )
        .with_reported_version(Some("0.17.5"))
        .linked_through(&weaver.links, CLIENT, None)
        .unwrap();
        weaver.refuse("access-1");

        client.submit_download(&request).await.unwrap();

        let uploads: Vec<_> = weaver
            .server
            .received_requests()
            .await
            .unwrap()
            .into_iter()
            .filter(|request| String::from_utf8_lossy(&request.body).contains("mutation SubmitNzb"))
            .collect();
        let bearers: Vec<_> = uploads
            .iter()
            .map(|upload| upload.headers["authorization"].to_str().unwrap())
            .collect();
        assert_eq!(bearers, ["Bearer access-1", "Bearer access-2"]);
        assert_eq!(uploads[0].body.len(), uploads[1].body.len());
    }

    #[tokio::test]
    async fn staged_header_passwords_reach_each_client_without_changing_nzb_body() {
        use super::super::{nzbget::NzbgetDownloadClient, sabnzbd::SabnzbdDownloadClient};
        use serde_json::Value;
        let body = b"<?xml version=\"1.0\"?>\r\n<nzb><head><meta type=\"password\">synthetic-body-only</meta></head></nzb>\r\n";
        for client_type in ["weaver", "sabnzbd", "nzbget"] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/api"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"queue":{"slots":[]}})),
                )
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path("/api"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"status":true,"nzo_ids":["synthetic-job"]})),
                )
                .mount(&server)
                .await;
            Mock::given(method("POST")).and(path("/graphql"))
                .and(|request: &wiremock::Request| String::from_utf8_lossy(&request.body).contains("mutation SubmitNzb"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":{"submitNzb":{"accepted":true,"status":"ACCEPTED","jobId":77,"item":{"id":77}}}})))
                .mount(&server).await;
            Mock::given(method("POST"))
                .and(path("/jsonrpc"))
                .and(wiremock::matchers::body_partial_json(
                    json!({"method":"version"}),
                ))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":"25.3"})))
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path("/jsonrpc"))
                .and(wiremock::matchers::body_partial_json(
                    json!({"method":"append"}),
                ))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"result":77})))
                .mount(&server)
                .await;
            let directory = tempfile::tempdir().unwrap();
            let store = Arc::new(
                FileSystemStagedNzbStore::new(directory.path())
                    .await
                    .unwrap(),
            );
            let mut staged = store.stage_nzb_bytes_for_test(body).await.unwrap();
            let compressed = tokio::fs::read(&staged.compressed_path).await.unwrap();
            assert_eq!(
                zstd::stream::decode_all(compressed.as_slice()).unwrap(),
                body
            );
            staged
                .password_candidates
                .extend(["true", "synthetic-header-second", "true"]);
            let mut request =
                test_add_request("scryer-download:00000000-0000-4000-8000-000000000023");
            request.staged_nzb = Some(staged);
            request.resolved_download_artifact = None;
            let client: Box<dyn DownloadClient> = match client_type {
                "weaver" => Box::new(WeaverDownloadClient::with_staged_nzb_store(
                    server.uri(),
                    None,
                    store,
                    Arc::new(Semaphore::new(1)),
                )),
                "sabnzbd" => Box::new(SabnzbdDownloadClient::with_staged_nzb_store(
                    server.uri(),
                    "synthetic-key".into(),
                    store,
                    Arc::new(Semaphore::new(1)),
                )),
                _ => Box::new(NzbgetDownloadClient::with_staged_nzb_store(
                    server.uri(),
                    None,
                    None,
                    "SCORE".into(),
                    store,
                    Arc::new(Semaphore::new(1)),
                )),
            };
            client.submit_download(&request).await.unwrap();
            let requests = server.received_requests().await.unwrap();
            let upload = requests
                .iter()
                .find(|request| {
                    request.method.as_str() == "POST"
                        && (request.url.path() != "/graphql"
                            || String::from_utf8_lossy(&request.body)
                                .contains("mutation SubmitNzb"))
                        && (request.url.path() != "/jsonrpc"
                            || serde_json::from_slice::<Value>(&request.body).unwrap()["method"]
                                == "append")
                })
                .unwrap();
            match client_type {
                "nzbget" => {
                    let json: Value = serde_json::from_slice(&upload.body).unwrap();
                    assert_eq!(
                        base64_simd::STANDARD
                            .decode_to_vec(json["params"][1].as_str().unwrap())
                            .unwrap(),
                        body
                    );
                    assert!(
                        json["params"]
                            .as_array()
                            .unwrap()
                            .last()
                            .unwrap()
                            .as_array()
                            .unwrap()
                            .contains(&json!({"*Unpack:Password":"true"}))
                    );
                    assert!(
                        !upload
                            .body
                            .windows(b"synthetic-header-second".len())
                            .any(|bytes| bytes == b"synthetic-header-second")
                    );
                }
                "sabnzbd" => {
                    assert!(upload.body.windows(body.len()).any(|bytes| bytes == body));
                    assert!(
                        upload
                            .url
                            .query_pairs()
                            .any(|(key, value)| key == "password" && value == "true")
                    );
                    assert!(!upload.url.as_str().contains("synthetic-header-second"));
                }
                _ => {
                    assert!(
                        upload
                            .body
                            .windows(compressed.len())
                            .any(|bytes| bytes == compressed)
                    );
                    let text = String::from_utf8_lossy(&upload.body);
                    assert!(text.contains("\"password\":\"true\""));
                    assert!(text.contains("\"passwordCandidates\":[\"true\",\"synthetic-header-second\",\"archive-password\"]"));
                }
            }
        }
    }

    #[tokio::test]
    async fn delete_history_item_without_data_removal_uses_legacy_mutation() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, None).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains(
                "mutation RemoveHistoryItems($ids: [Int!]!)",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        client
            .delete_queue_item("10002", true, false)
            .await
            .expect("legacy history delete should succeed");

        let requests = server
            .received_requests()
            .await
            .expect("requests should be recorded");
        assert!(String::from_utf8_lossy(&requests[0].body).contains("query QueueItemProtocol"));
        assert!(!String::from_utf8_lossy(&requests[1].body).contains("deleteFiles"));
    }

    #[tokio::test]
    async fn exact_observation_advances_capped_pages_and_finishes_history() {
        use scryer_application::{ClientJobLocator, DownloadClientObservation};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(body_string_contains("queueItems"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data":{"queueItems":[]}})),
            )
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(body_string_contains("historyItem(id"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"errors":[{"message":"Unknown field historyItem"}]})),
            )
            .mount(&server)
            .await;
        for offset in 0..=2 {
            let cursor = base64_simd::URL_SAFE_NO_PAD.encode_to_string(format!("off:{offset}"));
            let items = if offset == 2 {
                json!([])
            } else {
                json!([{"id":offset + 1,"name":"release","state":"COMPLETE","progressPercent":100.0,
                    "totalBytes":42,"attributes":[],"createdAt":"2024-01-01T00:00:00Z"}])
            };
            Mock::given(method("POST"))
                .and(body_string_contains("historyItems"))
                .and(body_string_contains(format!("\"after\":\"{cursor}\"")))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"data":{"historyItems":items}})),
                )
                .mount(&server)
                .await;
        }
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
        let locator = ClientJobLocator::new(Some("weaver"), "weaver", "2");
        assert!(matches!(
            client.observe_download(&locator, 0).await.unwrap(),
            DownloadClientObservation::Unknown {
                next_history_offset: 1,
                ..
            }
        ));
        assert!(
            matches!(client.observe_download(&locator, 1).await.unwrap(),
            DownloadClientObservation::Present(item) if item.download_client_item_id == "2")
        );
        let missing = ClientJobLocator::new(Some("weaver"), "weaver", "3");
        assert!(matches!(
            client.observe_download(&missing, 1).await.unwrap(),
            DownloadClientObservation::Unknown {
                next_history_offset: 2,
                ..
            }
        ));
        assert!(matches!(
            client.observe_download(&missing, 2).await.unwrap(),
            DownloadClientObservation::Absent
        ));
    }

    #[tokio::test]
    async fn exact_observation_distinguishes_absent_from_malformed_history() {
        use scryer_application::{ClientJobLocator, DownloadClientObservation};
        for (data, absent) in [(json!({"historyItem": null}), true), (json!({}), false)] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(body_string_contains("queueItems"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"data":{"queueItems":[]}})),
                )
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(body_string_contains("historyItem(id"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":data})))
                .mount(&server)
                .await;
            let client =
                WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
            let result = client
                .observe_download(&ClientJobLocator::new(Some("weaver-1"), "weaver", "123"), 0)
                .await;
            if absent {
                assert!(matches!(result, Ok(DownloadClientObservation::Absent)));
            } else {
                assert!(result.is_err(), "missing result must not prove job absence");
            }
        }
    }

    #[tokio::test]
    async fn delete_history_item_with_data_removal_uses_delete_files_mutation() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, None).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("RemoveHistoryItemsDeleteFiles"))
            .and(body_string_contains("\"deleteFiles\":true"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        client
            .delete_queue_item("10002", true, true)
            .await
            .expect("history delete with data removal should succeed");
    }

    #[tokio::test]
    async fn delete_history_item_preserves_entry_when_delete_files_is_unsupported() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, None).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("RemoveHistoryItemsDeleteFiles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{
                    "message": "Unknown argument \"deleteFiles\" on field \"Mutation.removeHistoryItems\"."
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains(
                "mutation RemoveHistoryItems($ids: [Int!]!)",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(0)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        client
            .delete_queue_item("10002", true, true)
            .await
            .expect_err("unsupported payload deletion must preserve the history entry");
    }

    // The queue hint is stale: the job finished between the last poll and the
    // delete. Weaver answers NOT_FOUND for the cancel, so the client falls
    // through to the history removal instead of leaving the row behind.
    #[tokio::test]
    async fn delete_queue_item_falls_back_to_history_when_job_already_finished() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, Some("NZB")).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("mutation CancelQueueItem"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": null,
                "errors": [{
                    "message": "job 10002 not found",
                    "extensions": { "code": "NOT_FOUND" }
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains(
                "mutation RemoveHistoryItems($ids: [Int!]!)",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        client
            .delete_queue_item("10002", false, false)
            .await
            .expect("finished job should be removed from history instead");
    }

    // Mounts a `RemoveHistoryItems` refusal with Weaver's `CONFLICT` code,
    // a cancel that must never be sent, and the live queue Weaver reports.
    async fn history_delete_conflict_server(queue: Option<serde_json::Value>) -> MockServer {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 0, None).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains(
                "mutation RemoveHistoryItems($ids: [Int!]!)",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": null,
                "errors": [{
                    "message": "synthetic conflict sentence",
                    "extensions": { "code": "CONFLICT" }
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation CancelQueueItem"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "cancelQueueItem": { "success": true } }
            })))
            .expect(0)
            .mount(&server)
            .await;
        let queue_response = match queue {
            Some(items) => {
                ResponseTemplate::new(200).set_body_json(json!({"data": {"queueItems": items}}))
            }
            None => ResponseTemplate::new(503),
        };
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("queueItems"))
            .respond_with(queue_response)
            .mount(&server)
            .await;
        server
    }

    // Mounts the protocol read every delete makes first: the job is live with
    // `protocol`, or no longer live when `protocol` is `None`.
    async fn mount_live_protocol(server: &MockServer, job_id: u64, protocol: Option<&str>) {
        let rows = match protocol {
            Some(protocol) => json!([{ "id": job_id, "protocol": protocol }]),
            None => json!([]),
        };
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemProtocol"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data": {"queueItems": rows}})),
            )
            .expect(1)
            .mount(server)
            .await;
    }

    async fn request_bodies(server: &MockServer) -> Vec<String> {
        server
            .received_requests()
            .await
            .expect("requests should be recorded")
            .iter()
            .map(|request| String::from_utf8_lossy(&request.body).into_owned())
            .collect()
    }

    // The history hint is stale: this side saw the job as finished while
    // Weaver still holds it live, so the history delete answers CONFLICT and
    // the live queue lists the job. Weaver owns the job, so the disagreement
    // is reported and the job keeps running. Nothing is cancelled: a stale
    // local view is not a reason to stop a download the user never asked to
    // stop.
    #[tokio::test]
    async fn delete_history_item_never_cancels_a_job_weaver_still_holds_live() {
        let server = history_delete_conflict_server(Some(json!([{
            "id": 10002, "name": "Synthetic.Live.Fixture", "state": "DOWNLOADING",
            "progressPercent": 40.0, "totalBytes": 42, "attributes": [],
            "createdAt": "2024-01-01T00:00:00Z"
        }])))
        .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        let error = client
            .delete_queue_item("10002", true, false)
            .await
            .expect_err("a live job must not be removed behind the user's back");
        assert!(
            matches!(&error, AppError::ManualReconciliationRequired(message)
                if message.contains("still reports job 10002 as live")),
            "expected a reconciliation refusal naming the job, got {error:?}"
        );

        let bodies = request_bodies(&server).await;
        assert_eq!(bodies.len(), 3);
        assert!(bodies[0].contains("query QueueItemProtocol"));
        assert!(bodies[1].contains("mutation RemoveHistoryItems"));
        assert!(bodies[2].contains("queueItems"));
        assert!(
            !bodies.iter().any(|body| body.contains("CancelQueueItem")),
            "no cancel may be sent for a job weaver still reports as live"
        );
    }

    // Weaver answers the same CONFLICT for an archived job an earlier history
    // operation still holds (its own delete waiting for the job's scripts to
    // stop, say). The job is gone from the live queue, so the refusal is work
    // in progress: a typed reason with a long recheck, one delete sent, no
    // cancel. The sentence plays no part; it is deliberately unrelated here.
    #[tokio::test]
    async fn history_delete_conflict_for_a_job_off_the_live_queue_is_in_progress() {
        for is_history in [true, false] {
            let server = MockServer::start().await;
            mount_live_protocol(&server, 10003, None).await;
            // On a queue hint the cancel comes first; Weaver says the job is
            // no longer live, and the history delete then meets the conflict.
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .and(body_string_contains("mutation CancelQueueItem"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "data": null,
                    "errors": [{ "message": "synthetic", "extensions": { "code": "NOT_FOUND" } }]
                })))
                .expect(u64::from(!is_history))
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .and(body_string_contains(
                    "mutation RemoveHistoryItems($ids: [Int!]!)",
                ))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "data": null,
                    "errors": [{ "message": "synthetic", "extensions": { "code": "CONFLICT" } }]
                })))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .and(body_string_contains("queueItems"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({"data": {"queueItems": []}})),
                )
                .mount(&server)
                .await;

            let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
                .with_reported_version(Some("0.17.6"));
            let error = client
                .delete_queue_item("10003", is_history, false)
                .await
                .expect_err("weaver has not removed the job yet");
            match &error {
                AppError::TemporaryUnavailable {
                    reason,
                    retry_after,
                    ..
                } => {
                    assert_eq!(
                        reason.and_then(scryer_application::AcquisitionReason::parse),
                        Some(scryer_application::AcquisitionReason::DownloadClientDeleteInProgress)
                    );
                    let wait = retry_after.expect("an in-progress delete names its recheck");
                    assert!(
                        (Duration::from_secs(15 * 60)..=Duration::from_secs(30 * 60))
                            .contains(&wait),
                        "recheck {wait:?} is outside 15-30 minutes"
                    );
                }
                other => panic!("expected an in-progress refusal, got {other:?}"),
            }
            let bodies = request_bodies(&server).await;
            assert_eq!(
                bodies
                    .iter()
                    .filter(|body| body.contains("RemoveHistoryItems"))
                    .count(),
                1,
                "the delete is sent once and never re-issued"
            );
            assert_eq!(
                bodies
                    .iter()
                    .filter(|body| body.contains("CancelQueueItem"))
                    .count(),
                usize::from(!is_history),
                "only the queue hint's own cancel is ever sent"
            );
        }
    }

    // A live queue that cannot be read leaves the refusal unplaced. It stays
    // the reconciliation refusal it always was, never an in-progress wait.
    #[tokio::test]
    async fn history_delete_conflict_with_an_unreadable_queue_stays_a_reconciliation_refusal() {
        let server = history_delete_conflict_server(None).await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        let error = client
            .delete_queue_item("10004", true, false)
            .await
            .expect_err("an unplaced conflict is not a removal");
        assert!(
            matches!(error, AppError::ManualReconciliationRequired(_)),
            "got {error:?}"
        );
    }

    // The queue branch is the user's own "cancel this download": it still
    // cancels, and nothing about the history refusal changes that.
    #[tokio::test]
    async fn delete_queue_item_cancels_a_live_job_on_a_queue_hint() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, Some("NZB")).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("mutation CancelQueueItem"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "cancelQueueItem": { "success": true } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("mutation RemoveHistoryItems"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(0)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        client
            .delete_queue_item("10002", false, false)
            .await
            .expect("a queued job should be cancelled");
    }

    // Other cancel refusals (here: the final move is running) are real and
    // must surface, not be papered over with a history delete.
    // Routing is driven by `extensions.code`; the message is free text.
    #[tokio::test]
    async fn delete_queue_item_falls_back_on_not_found_code_regardless_of_message() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, Some("NZB")).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation CancelQueueItem"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": null,
                "errors": [{
                    "message": "no such job",
                    "extensions": { "code": "NOT_FOUND" }
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation RemoveHistoryItems"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        client
            .delete_queue_item("10002", false, false)
            .await
            .expect("NOT_FOUND must fall through to history whatever the message says");
    }

    // A refusal without a code is not a routing signal, even when the prose
    // happens to read like the not-found case.
    #[tokio::test]
    async fn delete_queue_item_does_not_fall_back_without_error_code() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, Some("NZB")).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation CancelQueueItem"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": null,
                "errors": [{ "message": "job 10002 not found" }]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation RemoveHistoryItems"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(0)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        let error = client
            .delete_queue_item("10002", false, false)
            .await
            .expect_err("an uncoded refusal must surface unchanged");
        assert_eq!(
            error.to_string(),
            AppError::Repository("weaver GraphQL error: job 10002 not found".into()).to_string()
        );
    }

    #[tokio::test]
    async fn delete_queue_item_keeps_other_cancel_errors() {
        let server = MockServer::start().await;
        mount_live_protocol(&server, 10002, Some("NZB")).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("mutation CancelQueueItem"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": null,
                "errors": [{
                    "message": "cancel is not supported while the final move is running",
                    "extensions": { "code": "CONFLICT" }
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("mutation RemoveHistoryItems"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "removeHistoryItems": { "success": true } }
            })))
            .expect(0)
            .mount(&server)
            .await;

        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));
        let error = client
            .delete_queue_item("10002", false, false)
            .await
            .expect_err("a cancel refused for another reason must surface");
        assert!(error.to_string().contains("final move"));
    }

    #[test]
    fn outbound_rate_limit_preserves_retry_after() {
        let error = OutboundHttpError::RateLimited(scryer_outbound_http::RateLimitedError {
            scope: scryer_outbound_http::RateLimitScopeKey::from("weaver"),
            retry_after: Some(Duration::from_secs(40)),
            attempts: 1,
            retry_after_source: scryer_outbound_http::RetryAfterSource::Seconds,
            request_label: std::borrow::Cow::Borrowed("weaver"),
        });
        let error = map_weaver_outbound_error("weaver queue", error);

        match error {
            AppError::TemporaryUnavailable {
                message,
                retry_after,
                ..
            } => {
                assert!(message.contains("retry after 40s"));
                assert_eq!(retry_after, Some(Duration::from_secs(40)));
            }
            other => panic!("expected temporary unavailable error, got {other:?}"),
        }
    }

    /// An unreadable reply and one with no data carry their reasons, and the
    /// sentence an operator reads is the one it always was.
    #[test]
    fn unreadable_replies_carry_their_reason_and_keep_their_sentence() {
        let error = WeaverDownloadClient::parse_graphql_response::<SubmissionPayload>(
            reqwest::StatusCode::OK,
            "<html>not json</html>",
        )
        .expect_err("not JSON");
        assert_eq!(
            error.reason(),
            Some(crate::error_reasons::WeaverReplyReason::Unreadable.code())
        );
        assert!(
            error
                .to_string()
                .starts_with("repository: weaver returned non-json response: "),
            "{error}"
        );

        let error = WeaverDownloadClient::parse_graphql_response::<SubmissionPayload>(
            reqwest::StatusCode::OK,
            r#"{"data":null}"#,
        )
        .expect_err("no data");
        assert_eq!(
            error.reason(),
            Some(crate::error_reasons::WeaverReplyReason::DataMissing.code())
        );
        assert_eq!(
            error.to_string(),
            "repository: weaver response missing data field"
        );

        for reason in super::WeaverReplyReason::ALL {
            assert_eq!(
                super::WeaverReplyReason::of(&reason.error("unreadable")),
                Some(*reason)
            );
        }
        assert_eq!(
            super::WeaverReplyReason::parse("ACQUISITION_WEAVER_VERSION_UNSUPPORTED"),
            None
        );
    }

    #[test]
    fn rejected_submission_allows_null_queue_item() {
        let payload: SubmissionPayload = WeaverDownloadClient::parse_graphql_response(
            reqwest::StatusCode::OK,
            r#"{"data":{"submitNzb":{"accepted":false,"item":null}}}"#,
        )
        .expect("rejected submission should remain valid GraphQL JSON");

        assert!(!payload.submit_nzb.accepted);
        assert!(payload.submit_nzb.item.is_none());
    }

    #[test]
    fn idempotent_replay_is_a_successful_submission_carrying_the_existing_job() {
        // Weaver sets `accepted: false` for EXACTLY ONE status, IDEMPOTENT_REPLAY,
        // and it means the submission already succeeded: the job exists and the
        // live item comes back with it. Reading `accepted` alone made Scryer
        // discard a grab that had worked and fail over into a duplicate.
        let payload: SubmissionPayload = WeaverDownloadClient::parse_graphql_response(
            reqwest::StatusCode::OK,
            r#"{"data":{"submitNzb":{"accepted":false,"status":"IDEMPOTENT_REPLAY","jobId":4242,"errorCode":null,"message":null,"item":{"id":4242}}}}"#,
        )
        .expect("idempotent replay should remain valid GraphQL JSON");

        let submission = payload.submit_nzb;
        assert!(!submission.accepted);
        assert!(submission.status_is(super::WeaverSubmissionStatus::IdempotentReplay));
        assert_eq!(submission.resolved_job_id(), Some(4242));
    }

    #[test]
    fn parked_submission_resolves_its_job_id_without_a_queue_item() {
        // A parked semantic duplicate reports accepted with NO item, which used
        // to trip the "accepted without a queue item" error and lose the grab.
        // jobId is always populated, so the submission stays trackable.
        let payload: SubmissionPayload = WeaverDownloadClient::parse_graphql_response(
            reqwest::StatusCode::OK,
            r#"{"data":{"submitNzb":{"accepted":true,"status":"PARKED","jobId":77,"errorCode":null,"message":"semantic duplicate candidate parked","item":null}}}"#,
        )
        .expect("parked submission should remain valid GraphQL JSON");

        let submission = payload.submit_nzb;
        assert!(submission.item.is_none());
        assert!(submission.status_is(super::WeaverSubmissionStatus::Parked));
        assert_eq!(submission.resolved_job_id(), Some(77));
        let detail = submission.rejection_detail();
        assert!(detail.contains("PARKED"));
        assert!(detail.contains("semantic duplicate candidate parked"));
    }

    #[test]
    fn duplicate_blocked_submission_parses_as_a_rejection_verdict() {
        // status=BLOCKED / errorCode=DUPLICATE_BLOCKED means Weaver already
        // holds an equivalent job. The client maps this to
        // DownloadSubmitRejected (no failover, no per-sweep retry); this pins
        // the payload shape and the helpers that branch decision rides on.
        let payload: SubmissionPayload = WeaverDownloadClient::parse_graphql_response(
            reqwest::StatusCode::OK,
            r#"{"data":{"submitNzb":{"accepted":false,"status":"BLOCKED","errorCode":"DUPLICATE_BLOCKED","message":"duplicate submission blocked","item":null}}}"#,
        )
        .expect("blocked submission should remain valid GraphQL JSON");

        let submission = payload.submit_nzb;
        assert!(!submission.accepted);
        assert!(submission.status_is(super::WeaverSubmissionStatus::Blocked));
        assert!(submission.error_code_is(super::WeaverSubmissionErrorCode::DuplicateBlocked));
        let detail = submission.rejection_detail();
        assert!(detail.contains("BLOCKED"));
        assert!(detail.contains("duplicate submission blocked"));
    }

    #[test]
    fn submission_fields_stay_optional_for_older_weavers() {
        // Older Weavers select neither status nor jobId. Deserialization must
        // still succeed so the compat fallback governs, not a parse error.
        let payload: SubmissionPayload = WeaverDownloadClient::parse_graphql_response(
            reqwest::StatusCode::OK,
            r#"{"data":{"submitNzb":{"accepted":true,"item":{"id":9}}}}"#,
        )
        .expect("legacy submission payload should still parse");

        let submission = payload.submit_nzb;
        assert!(submission.status.is_none());
        assert_eq!(submission.resolved_job_id(), Some(9));
        assert!(!submission.status_is(super::WeaverSubmissionStatus::IdempotentReplay));
    }

    #[test]
    fn from_config_reads_api_key_and_base_url() {
        let config = test_config(r#"{"api_key":"wvr_test","host":"weaver.local","port":"9090"}"#);

        let client =
            WeaverDownloadClient::from_config(&config).expect("weaver config should parse");

        assert_eq!(client.graphql_url(), "http://weaver.local:9090/graphql");
        assert_eq!(client.api_key(), Some("wvr_test"));
        assert_eq!(client.ws_url(), "ws://weaver.local:9090/graphql/ws");
    }

    #[test]
    fn weaver_item_to_queue_item_marks_failed_job_attention() {
        let job = json!({
            "id": 42,
            "name": "Example Job",
            "originalTitle": "Example.Release.1080p.WEB-DL-GROUP",
            "state": "FAILED",
            "error": "archive corrupt",
            "progressPercent": 25.0,
            "totalBytes": 4000,
            "downloadedBytes": 1000,
            "failedBytes": 0,
            "health": 800,
            "category": null,
            "outputDir": null,
            "createdAt": "2024-01-01T00:00:00Z",
            "completedAt": null,
            "clientRequestId": null,
            "attributes": [
                { "key": "*scryer_title_id", "value": "title-1" },
                { "key": "*scryer_facet", "value": "anime" }
            ],
            "attention": { "code": "JOB_FAILED", "message": "archive corrupt" }
        });

        let job: WeaverQueueItem = serde_json::from_value(job).expect("job should deserialize");
        let item = weaver_item_to_queue_item(&job);

        assert_eq!(item.state, DownloadQueueState::Failed);
        assert_eq!(item.title_name, "Example.Release.1080p.WEB-DL-GROUP");
        assert_eq!(item.title_id.as_deref(), Some("title-1"));
        assert!(item.is_scryer_origin);
        assert_eq!(item.attention_reason.as_deref(), Some("archive corrupt"));
    }

    #[test]
    fn schema_compatibility_is_classified_at_decode_and_respects_runtime_codes() {
        for (message, expected) in [
            (
                "Unknown field \"queueItems\"",
                super::WeaverSchemaFeature::QueueItems,
            ),
            (
                "Unknown field historyItem",
                super::WeaverSchemaFeature::HistoryItem,
            ),
            (
                "Cannot query field \"historyItem\" on type \"Query\".",
                super::WeaverSchemaFeature::HistoryItem,
            ),
            (
                "Unknown field \"historyItems\"",
                super::WeaverSchemaFeature::HistoryItems,
            ),
        ] {
            let body = json!({"errors": [{"message": message}]}).to_string();
            let error = super::WeaverDownloadClient::parse_graphql_response::<serde_json::Value>(
                reqwest::StatusCode::OK,
                &body,
            )
            .unwrap_err();
            assert!(super::is_weaver_schema_error(&error, expected), "{message}");
        }
        let body = json!({"errors": [{"message": "Unknown field historyItemFuture"}]}).to_string();
        let error = super::WeaverDownloadClient::parse_graphql_response::<serde_json::Value>(
            reqwest::StatusCode::OK,
            &body,
        )
        .unwrap_err();
        assert!(!super::is_weaver_schema_error(
            &error,
            super::WeaverSchemaFeature::HistoryItem
        ));
        // A Weaver whose GraphQL library codes what its schema refuses: an
        // unknown field in the document, and one inside a variable.
        for (code, message, expected) in [
            (
                "GRAPHQL_VALIDATION_FAILED",
                "Unknown field \"historyItem\" on type \"Query\".",
                super::WeaverSchemaFeature::HistoryItem,
            ),
            (
                "BAD_USER_INPUT",
                "Invalid value for argument \"input\", unknown field \"passwordCandidates\" of type \"SubmitNzbInput\"",
                super::WeaverSchemaFeature::PasswordCandidates,
            ),
        ] {
            let body = json!({
                "errors": [{"message": message, "extensions": {"code": code}}]
            })
            .to_string();
            let error = super::WeaverDownloadClient::parse_graphql_response::<serde_json::Value>(
                reqwest::StatusCode::OK,
                &body,
            )
            .unwrap_err();
            assert!(super::is_weaver_schema_error(&error, expected), "{code}");
        }
        for code in ["NOT_FOUND", "CONFLICT", "FUTURE_RUNTIME_CODE"] {
            let body = json!({
                "errors": [{
                    "message": "Cannot query field \"historyItem\" on type \"Query\".",
                    "extensions": {"code": code}
                }]
            })
            .to_string();
            let error = super::WeaverDownloadClient::parse_graphql_response::<serde_json::Value>(
                reqwest::StatusCode::OK,
                &body,
            )
            .unwrap_err();
            assert!(
                !super::is_weaver_schema_error(&error, super::WeaverSchemaFeature::HistoryItem),
                "{code}"
            );
        }
    }

    #[test]
    fn an_unreadable_history_item_names_the_field_and_the_lookup() {
        let refused = |body: &str| {
            let error = super::WeaverDownloadClient::parse_graphql_response_typed::<
                super::HistoryItemPayload,
            >(reqwest::StatusCode::OK, body)
            .unwrap_err();
            super::history_item_error(error).to_string()
        };
        let text = refused(r#"{"data":{"historyItem":{"id":"synthetic-secret"}}}"#);
        assert!(
            text.contains(
                "invalid weaver historyItem response: JSON does not match the expected shape"
            ),
            "{text}"
        );
        assert!(
            text.ends_with(": found a string, expected an integer"),
            "{text}"
        );
        assert!(!text.contains("synthetic-secret"), "{text}");
        let text = refused("<html>");
        assert!(
            text.contains("weaver returned non-json response: "),
            "{text}"
        );
    }

    #[test]
    fn weaver_attention_code_is_authoritative_over_legacy_password_text() {
        for code in [
            "JOB_FAILED",
            "ATTENTION",
            "WAITING_FOR_VOLUMES",
            "UNKNOWN_FUTURE_CONDITION",
        ] {
            let job: WeaverQueueItem = serde_json::from_value(serde_json::json!({
                "id": 1, "name": "synthetic", "state": "FAILED",
                "error": "WEAVER_PASSWORD_REQUIRED: historical diagnostic",
                "progressPercent": 0.0, "totalBytes": 0, "attributes": [],
                "createdAt": "2026-01-01T00:00:00Z",
                "attention": {"code": code, "message": "WEAVER_PASSWORD_REQUIRED: historical diagnostic"}
            })).unwrap();
            let item = weaver_item_to_queue_item(&job);
            if matches!(code, "JOB_FAILED" | "ATTENTION") {
                assert_eq!(
                    item.attention_reason_code.as_deref(),
                    Some("ARCHIVE_PASSWORD_REQUIRED")
                );
                assert_eq!(
                    item.password_failure(),
                    Some(scryer_domain::DownloadPasswordFailure::Required)
                );
            } else {
                assert_eq!(item.attention_reason_code.as_deref(), Some(code));
                assert_eq!(item.password_failure(), None);
            }
        }
    }

    #[test]
    fn weaver_item_to_queue_item_uses_client_request_id_as_origin_fallback() {
        let job = json!({
            "id": 77,
            "name": "Origin Fallback",
            "state": "DOWNLOADING",
            "error": null,
            "progressPercent": 10.0,
            "totalBytes": 1000,
            "downloadedBytes": 100,
            "failedBytes": 0,
            "health": 1000,
            "category": null,
            "outputDir": null,
            "createdAt": "2024-01-01T00:00:00Z",
            "completedAt": null,
            "clientRequestId": "scryer:title-77:Origin Fallback",
            "attributes": [],
            "attention": null
        });

        let job: WeaverQueueItem = serde_json::from_value(job).expect("job should deserialize");
        let item = weaver_item_to_queue_item(&job);

        assert_eq!(item.title_name, "Origin Fallback");
        assert_eq!(item.title_id.as_deref(), Some("title-77"));
        assert!(item.is_scryer_origin);
        assert_eq!(item.download_id, None);
    }

    #[test]
    fn weaver_item_to_queue_item_maps_download_id() {
        let job = json!({
            "id": 78,
            "name": "DownloadId",
            "state": "DOWNLOADING",
            "error": null,
            "progressPercent": 10.0,
            "totalBytes": 1000,
            "downloadedBytes": 100,
            "failedBytes": 0,
            "health": 1000,
            "category": "movies",
            "outputDir": null,
            "createdAt": "2024-01-01T00:00:00Z",
            "completedAt": null,
            "clientRequestId": "scryer-download:abc123",
            "attributes": [
                { "key": "*scryer_title_id", "value": "title-1" },
                { "key": "*scryer_facet", "value": "anime" },
                { "key": "*scryer_download_id", "value": "scryer-download:abc123" }
            ],
            "attention": null
        });

        let job: WeaverQueueItem = serde_json::from_value(job).expect("job should deserialize");
        let item = weaver_item_to_queue_item(&job);

        assert_eq!(item.download_id.as_deref(), Some("scryer-download:abc123"));
        assert!(item.is_scryer_origin);
        assert_eq!(item.category.as_deref(), Some("movies"));
    }

    #[test]
    fn queue_page_survives_states_this_build_does_not_know() {
        let page = json!({
            "queueItems": [
                {
                    "id": 101,
                    "name": "Crimson Aviary S02E04",
                    "state": "FETCHING_REPAIR_DATA",
                    "error": null,
                    "progressPercent": 92.0,
                    "totalBytes": 9000,
                    "category": null,
                    "outputDir": null,
                    "createdAt": "2024-01-01T00:00:00Z",
                    "completedAt": null,
                    "clientRequestId": null,
                    "attributes": [],
                    "attention": null
                },
                {
                    "id": 102,
                    "name": "Lanternfall Hollow 2031",
                    "state": "SOMETHING_NEW",
                    "error": null,
                    "progressPercent": 4.0,
                    "totalBytes": 9000,
                    "category": null,
                    "outputDir": null,
                    "createdAt": "2024-01-01T00:00:00Z",
                    "completedAt": null,
                    "clientRequestId": null,
                    "attributes": [],
                    "attention": null
                }
            ]
        });

        let payload: QueueItemsPayload = serde_json::from_value(page)
            .expect("a page with an unrecognised state must still parse");

        assert_eq!(payload.queue_items.len(), 2);
        assert_eq!(
            payload.queue_items[0].state,
            WeaverQueueState::FetchingRepairData
        );
        assert_eq!(payload.queue_items[1].state, WeaverQueueState::Unknown);
    }

    #[test]
    fn newer_weaver_states_never_map_to_a_terminal_state() {
        for state in [
            WeaverQueueState::FetchingRepairData,
            WeaverQueueState::FinalizingDownload,
            WeaverQueueState::PostProcessing,
            WeaverQueueState::Unknown,
        ] {
            let mapped = map_weaver_status(state);
            assert!(
                !matches!(
                    mapped,
                    DownloadQueueState::Completed | DownloadQueueState::Failed
                ),
                "{state:?} mapped to terminal {mapped:?}"
            );
        }

        assert_eq!(
            map_weaver_status(WeaverQueueState::FetchingRepairData),
            DownloadQueueState::Downloading
        );
        assert_eq!(
            map_weaver_status(WeaverQueueState::FinalizingDownload),
            DownloadQueueState::Downloading
        );
        assert_eq!(
            map_weaver_status(WeaverQueueState::PostProcessing),
            DownloadQueueState::Extracting
        );
        assert_eq!(
            map_weaver_status(WeaverQueueState::Unknown),
            DownloadQueueState::Downloading
        );
    }

    #[tokio::test]
    async fn list_completed_downloads_includes_non_scryer_completed_jobs() {
        let server = MockServer::start().await;
        mount_empty_torrent_queue(&server).await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItems": [
                        {
                            "id": 10000,
                            "name": "8f1d2c3b4a59687766554433221100ff",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 123456789_u64,
                            "category": "2000",
                            "attributes": [],
                            "clientRequestId": null,
                            "outputDir": "/data/complete/8f1d2c3b4a59687766554433221100ff.#10000",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "attention": null
                        }
                    ]
                }
            })))
            .mount(&server)
            .await;

        let downloads = client
            .list_completed_downloads()
            .await
            .expect("completed downloads should load");

        assert_eq!(downloads.len(), 1);
        assert_eq!(downloads[0].download_client_item_id, "10000");
        assert_eq!(downloads[0].name, "8f1d2c3b4a59687766554433221100ff");
        assert_eq!(
            downloads[0].dest_dir,
            "/data/complete/8f1d2c3b4a59687766554433221100ff.#10000"
        );
        assert!(downloads[0].parameters.is_empty());
    }

    #[tokio::test]
    async fn recent_activity_and_completed_come_from_one_history_query() {
        let server = MockServer::start().await;
        mount_empty_torrent_queue(&server).await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"first\":100"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItems": [
                        {
                            "id": 10005,
                            "name": "Tin.Whistle.2019.1080p",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 123456789_u64,
                            "category": "2000",
                            "attributes": [],
                            "clientRequestId": null,
                            "outputDir": "/data/complete/Tin.Whistle.2019.1080p.#10005",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "attention": null
                        }
                    ]
                }
            })))
            // One query for both projections; a second would fail the test.
            .expect(1)
            .mount(&server)
            .await;

        let (items, completed) = client
            .list_recent_activity_with_completed_with_feedback_scope(
                100,
                &scryer_application::DownloadClientFeedbackScope::default(),
            )
            .await
            .expect("one history query should answer both projections");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].download_client_item_id, "10005");
        let completed = completed.expect("weaver derives completed rows from the same page");
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].download_client_item_id, "10005");
    }

    #[tokio::test]
    async fn unbounded_history_reads_are_capped_to_the_newest_page() {
        for unbounded_read in ["history", "completed"] {
            let server = MockServer::start().await;
            mount_empty_torrent_queue(&server).await;
            let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
                .with_reported_version(Some("0.17.6"));

            Mock::given(method("POST"))
                .and(path("/graphql"))
                .and(header("authorization", "Bearer wvr_test"))
                // These two reads used to ask for the whole history.
                .and(body_string_contains("\"first\":100"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "data": { "historyItems": [] }
                })))
                .expect(1)
                .mount(&server)
                .await;

            if unbounded_read == "history" {
                client.list_history().await.expect("history should load");
            } else {
                client
                    .list_completed_downloads()
                    .await
                    .expect("completed downloads should load");
            }
        }
    }

    #[tokio::test]
    async fn list_recent_activity_uses_bounded_history_items_query() {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"first\":2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItems": [
                        {
                            "id": 10001,
                            "name": "Paper.Lantern.2012.1080p",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 123456789_u64,
                            "category": "2000",
                            "attributes": [],
                            "clientRequestId": null,
                            "outputDir": "/data/complete/Paper.Lantern.2012.1080p.#10001",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "attention": null
                        }
                    ]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let items = client
            .list_recent_activity(2)
            .await
            .expect("recent activity should load");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].download_client_item_id, "10001");
    }

    #[tokio::test]
    async fn list_recent_completed_downloads_uses_bounded_history_items_query() {
        let server = MockServer::start().await;
        mount_empty_torrent_queue(&server).await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"first\":3"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItems": [
                        {
                            "id": 10002,
                            "name": "8f1d2c3b4a59687766554433221100ff",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 123456789_u64,
                            "category": "2000",
                            "attributes": [],
                            "clientRequestId": null,
                            "outputDir": "/data/complete/8f1d2c3b4a59687766554433221100ff.#10002",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "attention": null
                        },
                        {
                            "id": 10003,
                            "name": "ignored.failed.job",
                            "state": "FAILED",
                            "error": "failed",
                            "progressPercent": 100.0,
                            "totalBytes": 123456789_u64,
                            "category": "2000",
                            "attributes": [],
                            "clientRequestId": null,
                            "outputDir": "/data/complete/ignored.failed.job.#10003",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:11:00Z",
                            "attention": null
                        }
                    ]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let downloads = client
            .list_recent_completed_downloads(3)
            .await
            .expect("recent completed downloads should load");

        assert_eq!(downloads.len(), 1);
        assert_eq!(downloads[0].download_client_item_id, "10002");
    }

    #[tokio::test]
    async fn get_completed_download_uses_direct_history_item_query() {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("historyItem(id"))
            .and(body_string_contains("\"id\":10002"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItem": {
                        "id": 10002,
                        "name": "8f1d2c3b4a59687766554433221100ff",
                        "state": "COMPLETE",
                        "error": null,
                        "progressPercent": 100.0,
                        "totalBytes": 123456789_u64,
                        "category": "2000",
                        "attributes": [],
                        "clientRequestId": null,
                        "outputDir": "/data/complete/8f1d2c3b4a59687766554433221100ff.#10002",
                        "createdAt": "2024-01-01T00:00:00Z",
                        "completedAt": "2024-01-01T00:10:00Z",
                        "attention": null
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let download = client
            .get_completed_download("10002")
            .await
            .expect("completed download lookup should load")
            .expect("completed download should exist");

        assert_eq!(download.download_client_item_id, "10002");
        assert_eq!(download.name, "8f1d2c3b4a59687766554433221100ff");
    }

    #[tokio::test]
    async fn history_item_lookup_tells_a_job_null_missing_and_malformed_apart() {
        let job = json!({
            "id": 10003,
            "name": "Sample.Job.Name",
            "state": "COMPLETE",
            "progressPercent": 100.0,
            "totalBytes": 1024,
            "category": "tv",
            "attributes": [],
            "createdAt": "2024-01-01T00:00:00Z"
        });
        let malformed = json!({ "id": "not-a-number", "name": 7 });
        let cases = [
            (json!({ "historyItem": job }), Some(Some(10003_u64))),
            (json!({ "historyItem": null }), Some(None)),
            (json!({}), None),
            (json!({ "historyItem": malformed }), None),
        ];
        for (data, expected) in cases {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(body_string_contains("historyItem(id"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
                .mount(&server)
                .await;
            let client = WeaverDownloadClient::new(server.uri(), None);
            let result = client
                .query_history_item_once(super::graphql_docs::HISTORY_ITEM_QUERY, 10003)
                .await;
            match expected {
                Some(id) => assert_eq!(
                    result.expect("lookup decodes").map(|item| item.id),
                    id,
                    "{data}"
                ),
                None => assert!(result.is_err(), "{data}"),
            }
        }
    }

    fn finished_torrent(dest_dir: &str) -> CompletedDownload {
        let job: WeaverQueueItem = serde_json::from_value(json!({
            "id": 10002,
            "name": "Synthetic.Show.S01E01-GRP.mkv",
            "state": "COMPLETE",
            "progressPercent": 100.0,
            "totalBytes": 1,
            "attributes": [],
            "outputDir": dest_dir,
            "createdAt": "2026-01-01T00:00:00Z",
            "protocol": "TORRENT",
            "torrent": {
                "id": 10002,
                "private": false,
                "ratio": 0.0,
                "uploadedBytes": 0,
                "seedingSeconds": 0,
                "seedingGoalMet": false,
                "contentReady": true,
            },
        }))
        .expect("torrent job");
        let completed = weaver_torrent_to_completed_download(&job).expect("a finished torrent");
        assert_eq!(completed.content, DownloadContent::Unsettled);
        completed
    }

    async fn completed_files_answer(body: serde_json::Value) -> (MockServer, WeaverDownloadClient) {
        let server = MockServer::start().await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.9"));
        Mock::given(method("POST"))
            .and(body_string_contains("completedFiles"))
            .and(body_string_contains("\"jobId\":10002"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
        (server, client)
    }

    #[tokio::test]
    async fn a_torrent_in_its_category_folder_names_only_its_own_files() {
        let (_server, client) = completed_files_answer(json!({"data": {"completedFiles": {
            "outputDir": "/downloads/series/",
            "files": [{"relativePath": "Synthetic.Show.S01E01-GRP.mkv"}],
            "nextCursor": null,
        }}}))
        .await;
        assert_eq!(
            client
                .completed_download_content(
                    &finished_torrent("/downloads/series"),
                    &Default::default()
                )
                .await
                .expect("the file list"),
            DownloadContent::Files {
                paths: vec!["Synthetic.Show.S01E01-GRP.mkv".to_string()]
            }
        );
    }

    #[tokio::test]
    async fn a_file_list_of_a_folder_inside_the_row_s_is_read_from_the_row_s() {
        let (_server, client) = completed_files_answer(json!({"data": {"completedFiles": {
            "outputDir": "/downloads/series/Pack",
            "files": [{"relativePath": "one.mkv"}],
            "nextCursor": null,
        }}}))
        .await;
        assert_eq!(
            client
                .completed_download_content(
                    &finished_torrent("/downloads/series"),
                    &Default::default()
                )
                .await
                .expect("the file list"),
            DownloadContent::Files {
                paths: vec!["Pack/one.mkv".to_string()]
            }
        );
    }

    #[tokio::test]
    async fn a_torrent_without_a_usable_file_list_is_never_its_whole_folder() {
        for (body, expected) in [
            (
                json!({"data": {"completedFiles": null}}),
                DownloadContent::Unsettled,
            ),
            (
                json!({"data": {"completedFiles": {
                    "outputDir": "/downloads/series", "files": [], "nextCursor": null
                }}}),
                DownloadContent::Unsettled,
            ),
            (
                json!({"data": {"completedFiles": {
                    "outputDir": "/downloads/movies",
                    "files": [{"relativePath": "one.mkv"}], "nextCursor": null
                }}}),
                DownloadContent::Unsettled,
            ),
        ] {
            let (_server, client) = completed_files_answer(body).await;
            assert_eq!(
                client
                    .completed_download_content(
                        &finished_torrent("/downloads/series"),
                        &Default::default()
                    )
                    .await
                    .expect("an answer"),
                expected
            );
        }
    }

    #[tokio::test]
    async fn a_torrent_folder_of_its_own_needs_no_file_list() {
        let (_server, client) =
            completed_files_answer(json!({"data": {"completedFiles": null}})).await;
        assert_eq!(
            client
                .completed_download_content(
                    &finished_torrent("/downloads/series/Synthetic.Show.S01E01-GRP.mkv"),
                    &Default::default()
                )
                .await
                .expect("an answer"),
            DownloadContent::Own
        );
    }

    #[tokio::test]
    async fn a_weaver_that_cannot_list_files_has_a_folder_for_each_torrent() {
        for folder in [
            "/downloads/series/Synthetic.Show.S01E01-GRP.mkv",
            "/downloads/series/Synthetic Show 1 (2)",
        ] {
            let (_server, client) = completed_files_answer(json!({
                "errors": [{"message": "Unknown field \"completedFiles\" on type \"QueryRoot\"."}]
            }))
            .await;
            assert_eq!(
                client
                    .completed_download_content(&finished_torrent(folder), &Default::default())
                    .await
                    .expect("an answer"),
                DownloadContent::Own,
                "{folder}"
            );
        }
    }

    #[tokio::test]
    async fn posted_file_names_reads_the_names_files_were_posted_with() {
        let server = MockServer::start().await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
        Mock::given(method("POST"))
            .and(body_string_contains("postedFileNames"))
            .and(body_string_contains("\"id\":10002"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {"historyItem": {"postedFileNames": [{
                    "name": "Fixture Show - shortened.mkv",
                    "postedName": "Fixture Show - the full posted name - 07.mkv"
                }]}}
            })))
            .expect(1)
            .mount(&server)
            .await;

        let posted_file_names = client
            .posted_file_names("10002")
            .await
            .expect("posted names should load");

        assert_eq!(
            posted_file_names,
            vec![scryer_domain::PostedFileName {
                name: "Fixture Show - shortened.mkv".to_string(),
                posted_name: "Fixture Show - the full posted name - 07.mkv".to_string(),
            }]
        );
    }

    #[tokio::test]
    async fn a_weaver_without_posted_file_names_yields_none_from_one_request() {
        let server = MockServer::start().await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
        Mock::given(method("POST"))
            .and(body_string_contains("postedFileNames"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{"message": "Unknown field \"postedFileNames\" on type \"HistoryItem\"."}]
            })))
            .expect(1)
            .mount(&server)
            .await;

        let posted_file_names = client
            .posted_file_names("10002")
            .await
            .expect("a refused field should not fail the read");

        assert!(posted_file_names.is_empty());
    }

    #[tokio::test]
    async fn posted_file_names_reports_other_failures() {
        let server = MockServer::start().await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{"message": "history item lookup failed"}]
            })))
            .expect(1)
            .mount(&server)
            .await;

        assert!(client.posted_file_names("10002").await.is_err());
    }

    #[test]
    fn history_reads_ask_only_for_what_every_weaver_serves() {
        assert!(!super::graphql_docs::HISTORY_ITEM_QUERY.contains("postedFileNames"));
        assert!(!super::graphql_docs::HISTORY_ITEMS_QUERY.contains("postedFileNames"));
        assert!(
            super::graphql_docs::HISTORY_ITEM_POSTED_FILE_NAMES_QUERY.contains("postedFileNames")
        );
    }

    #[tokio::test]
    async fn trait_targeted_lookup_delegates_to_direct_history_item_query() {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("historyItem(id"))
            .and(body_string_contains("\"id\":10002"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItem": {
                        "id": 10002,
                        "name": "8f1d2c3b4a59687766554433221100ff",
                        "state": "COMPLETE",
                        "error": null,
                        "progressPercent": 100.0,
                        "totalBytes": 123456789_u64,
                        "category": "2000",
                        "attributes": [],
                        "clientRequestId": null,
                        "outputDir": "/data/complete/8f1d2c3b4a59687766554433221100ff.#10002",
                        "createdAt": "2024-01-01T00:00:00Z",
                        "completedAt": "2024-01-01T00:10:00Z",
                        "attention": null
                    }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let download = scryer_application::DownloadClient::get_completed_download_for_source(
            &client,
            "weaver-client",
            "weaver",
            "10002",
        )
        .await
        .expect("targeted trait lookup should load")
        .expect("targeted trait lookup should find the row");

        assert_eq!(download.download_client_item_id, "10002");
    }

    #[tokio::test]
    async fn get_completed_download_falls_back_to_bounded_recent_history_when_direct_query_missing()
    {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("historyItem(id"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [
                    { "message": "Cannot query field \"historyItem\" on type \"Query\"." }
                ]
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"first\":100"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItems": [
                        {
                            "id": 10002,
                            "name": "8f1d2c3b4a59687766554433221100ff",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 123456789_u64,
                            "category": "2000",
                            "attributes": [],
                            "clientRequestId": null,
                            "outputDir": "/data/complete/8f1d2c3b4a59687766554433221100ff.#10002",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "attention": null
                        }
                    ]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let download = client
            .get_completed_download("10002")
            .await
            .expect("completed download fallback should load")
            .expect("completed download should exist");

        assert_eq!(download.download_client_item_id, "10002");
    }

    #[tokio::test]
    async fn list_queue_for_title_uses_exact_attribute_filter() {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains(
                "\"attributeEquals\":{\"key\":\"*scryer_title_id\",\"value\":\"title-42\"}",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "queueItems": [
                        {
                            "id": 42,
                            "name": "Title Scoped Queue",
                            "state": "DOWNLOADING",
                            "error": null,
                            "progressPercent": 50.0,
                            "totalBytes": 1000,
                            "downloadedBytes": 500,
                            "failedBytes": 0,
                            "health": 1000,
                            "category": null,
                            "outputDir": null,
                            "createdAt": "2024-01-01T00:00:00Z",
                            "clientRequestId": null,
                            "attributes": [
                                { "key": "*scryer_title_id", "value": "title-42" },
                                { "key": "*scryer_facet", "value": "series" }
                            ],
                            "attention": null
                        }
                    ]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let items = client
            .list_queue_for_title("title-42")
            .await
            .expect("title-scoped queue should load");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title_id.as_deref(), Some("title-42"));
    }

    #[tokio::test]
    async fn list_recent_activity_for_title_uses_exact_attribute_filter() {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.6"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"first\":2"))
            .and(body_string_contains(
                "\"attributeEquals\":{\"key\":\"*scryer_title_id\",\"value\":\"title-42\"}",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItems": [
                        {
                            "id": 142,
                            "name": "Title Scoped History",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 1000,
                            "downloadedBytes": 1000,
                            "failedBytes": 0,
                            "health": 1000,
                            "category": null,
                            "outputDir": "/downloads/title-42",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "clientRequestId": null,
                            "attributes": [
                                { "key": "*scryer_title_id", "value": "title-42" },
                                { "key": "*scryer_facet", "value": "series" }
                            ],
                            "attention": null
                        }
                    ]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let items = client
            .list_recent_activity_for_title("title-42", 2)
            .await
            .expect("title-scoped recent activity should load");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title_id.as_deref(), Some("title-42"));
    }

    #[tokio::test]
    async fn list_queue_for_title_falls_back_when_attribute_filter_is_unsupported() {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.5"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains(
                "\"attributeEquals\":{\"key\":\"*scryer_title_id\",\"value\":\"title-42\"}",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{
                    "message": "Invalid value for argument \"filter\", unknown field \"attributeEquals\" of type \"QueueFilterInput\""
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"filter\":null"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "queueItems": [
                        {
                            "id": 42,
                            "name": "Title Scoped Queue",
                            "state": "DOWNLOADING",
                            "error": null,
                            "progressPercent": 50.0,
                            "totalBytes": 1000,
                            "downloadedBytes": 500,
                            "failedBytes": 0,
                            "health": 1000,
                            "category": null,
                            "outputDir": null,
                            "createdAt": "2024-01-01T00:00:00Z",
                            "clientRequestId": null,
                            "attributes": [
                                { "key": "*scryer_title_id", "value": "title-42" },
                                { "key": "*scryer_facet", "value": "series" }
                            ],
                            "attention": null
                        },
                        {
                            "id": 43,
                            "name": "Other Queue",
                            "state": "DOWNLOADING",
                            "error": null,
                            "progressPercent": 50.0,
                            "totalBytes": 1000,
                            "downloadedBytes": 500,
                            "failedBytes": 0,
                            "health": 1000,
                            "category": null,
                            "outputDir": null,
                            "createdAt": "2024-01-01T00:00:00Z",
                            "clientRequestId": null,
                            "attributes": [
                                { "key": "*scryer_title_id", "value": "title-17" },
                                { "key": "*scryer_facet", "value": "series" }
                            ],
                            "attention": null
                        }
                    ]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let items = client
            .list_queue_for_title("title-42")
            .await
            .expect("title-scoped queue fallback should load");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title_id.as_deref(), Some("title-42"));
    }

    #[tokio::test]
    async fn list_recent_activity_for_title_falls_back_when_attribute_filter_is_unsupported() {
        let server = MockServer::start().await;
        let client = WeaverDownloadClient::new(server.uri(), Some("wvr_test".to_string()))
            .with_reported_version(Some("0.17.5"));

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"first\":2"))
            .and(body_string_contains(
                "\"attributeEquals\":{\"key\":\"*scryer_title_id\",\"value\":\"title-42\"}",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{
                    "message": "Invalid value for argument \"filter\", unknown field \"attributeEquals\" of type \"QueueFilterInput\""
                }]
            })))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(header("authorization", "Bearer wvr_test"))
            .and(body_string_contains("\"first\":2"))
            .and(body_string_contains("\"filter\":null"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "historyItems": [
                        {
                            "id": 142,
                            "name": "Title Scoped History",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 1000,
                            "downloadedBytes": 1000,
                            "failedBytes": 0,
                            "health": 1000,
                            "category": null,
                            "outputDir": "/downloads/title-42",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "clientRequestId": null,
                            "attributes": [
                                { "key": "*scryer_title_id", "value": "title-42" },
                                { "key": "*scryer_facet", "value": "series" }
                            ],
                            "attention": null
                        },
                        {
                            "id": 143,
                            "name": "Other History",
                            "state": "COMPLETE",
                            "error": null,
                            "progressPercent": 100.0,
                            "totalBytes": 1000,
                            "downloadedBytes": 1000,
                            "failedBytes": 0,
                            "health": 1000,
                            "category": null,
                            "outputDir": "/downloads/title-17",
                            "createdAt": "2024-01-01T00:00:00Z",
                            "completedAt": "2024-01-01T00:10:00Z",
                            "clientRequestId": null,
                            "attributes": [
                                { "key": "*scryer_title_id", "value": "title-17" },
                                { "key": "*scryer_facet", "value": "series" }
                            ],
                            "attention": null
                        }
                    ]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let items = client
            .list_recent_activity_for_title("title-42", 2)
            .await
            .expect("title-scoped recent activity fallback should load");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title_id.as_deref(), Some("title-42"));
    }
    #[tokio::test]
    async fn category_discovery_reads_names_and_rejects_malformed_payloads() {
        for (body, expected) in [
            (
                json!({"data":{"categories":[{"name":"movies"},{"name":"custom"}]}}),
                Some(vec!["movies", "custom"]),
            ),
            (json!({"data":{"categories":[]}}), Some(vec![])),
            (json!({"data":{"categories":[{"name":7}]}}), None),
            (json!({"data":{}}), None),
        ] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(body_string_contains("categories { name }"))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .expect(1)
                .mount(&server)
                .await;
            let client =
                WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));
            let result = client.discover_categories("client").await;
            match expected {
                Some(names) => assert_eq!(
                    result.unwrap(),
                    Some(names.into_iter().map(str::to_string).collect())
                ),
                None => assert!(result.is_err()),
            }
        }
    }

    fn failure_reason(error: &AppError) -> scryer_application::PluginFailureReason {
        error
            .plugin_failure()
            .unwrap_or_else(|| panic!("expected a typed failure, got {error:?}"))
            .reason
            .clone()
    }

    #[tokio::test]
    async fn a_bare_401_names_the_rejected_api_key() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let client = WeaverDownloadClient::new(server.uri(), Some("synthetic-wrong-key".into()))
            .with_reported_version(Some("0.17.6"));

        let error = client.test_connection().await.expect_err("401");

        assert_eq!(
            failure_reason(&error),
            scryer_application::PluginFailureReason::AuthFailed
        );
        match error {
            AppError::PluginFailed { message, .. } => {
                assert_eq!(message, "weaver rejected the API key")
            }
            other => panic!("expected PluginFailed, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_coded_invalid_api_key_body_is_matched_by_its_code() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(401).set_body_json(serde_json::json!({
                "code": "INVALID_API_KEY",
                "error": "invalid API key"
            })))
            .mount(&server)
            .await;
        let client = WeaverDownloadClient::new(server.uri(), Some("synthetic-wrong-key".into()))
            .with_reported_version(Some("0.17.6"));

        let error = client.test_connection().await.expect_err("401");

        assert_eq!(
            failure_reason(&error),
            scryer_application::PluginFailureReason::AuthFailed
        );
        match error {
            AppError::PluginFailed { message, .. } => {
                assert_eq!(message, "weaver rejected the API key")
            }
            other => panic!("expected PluginFailed, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_coded_body_decides_ahead_of_the_status() {
        // A 503 carrying an auth code is still an auth failure: the code is
        // Weaver's verdict, the status is only the fallback.
        let error = weaver_http_failure(
            reqwest::StatusCode::SERVICE_UNAVAILABLE,
            r#"{"code":"AUTHENTICATION_REQUIRED","error":"authentication required"}"#,
        );
        assert_eq!(
            failure_reason(&error),
            scryer_application::PluginFailureReason::AuthFailed
        );
    }

    #[tokio::test]
    async fn an_unknown_code_falls_back_to_the_status_and_keeps_weavers_sentence() {
        let error = weaver_http_failure(
            reqwest::StatusCode::SERVICE_UNAVAILABLE,
            r#"{"code":"SOMETHING_NEW","error":"draining"}"#,
        );
        assert_eq!(
            failure_reason(&error),
            scryer_application::PluginFailureReason::UpstreamUnavailable
        );
        match error {
            AppError::PluginFailed { message, .. } => {
                assert_eq!(
                    message,
                    "weaver returned status 503 Service Unavailable: draining"
                )
            }
            other => panic!("expected PluginFailed, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_failing_weaver_status_names_an_unavailable_upstream() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(503).set_body_string("maintenance"))
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));

        let error = client.test_connection().await.expect_err("503");

        assert_eq!(
            failure_reason(&error),
            scryer_application::PluginFailureReason::UpstreamUnavailable
        );
    }

    #[tokio::test]
    async fn an_unreachable_weaver_is_an_unavailable_upstream() {
        let error = map_weaver_outbound_error(
            "weaver graphql request",
            crate::downloads::clients::tests::refused_transport_error("weaver").await,
        );
        assert_eq!(
            failure_reason(&error),
            scryer_application::PluginFailureReason::UpstreamUnavailable
        );
    }

    // ── Torrents ────────────────────────────────────────────────────────

    const TORRENT_DOWNLOAD_ID: &str = "scryer-download:00000000-0000-4000-8000-000000000031";
    const SYNTHETIC_INFOHASH: &str = "0123456789abcdef0123456789abcdef01234567";

    fn magnet_request() -> DownloadClientAddRequest {
        let mut request = test_add_request(TORRENT_DOWNLOAD_ID);
        request.resolved_download_artifact = Some(ResolvedDownloadArtifact::Magnet {
            uri: format!("magnet:?xt=urn:btih:{SYNTHETIC_INFOHASH}&dn=Synthetic"),
            info_hash_hint: Some(SYNTHETIC_INFOHASH.to_string()),
        });
        request.source_password = None;
        request
    }

    fn torrent_file_request() -> DownloadClientAddRequest {
        let mut request = test_add_request(TORRENT_DOWNLOAD_ID);
        request.resolved_download_artifact = Some(ResolvedDownloadArtifact::TorrentFile {
            bytes: b"d4:infod4:name9:syntheticee".to_vec().into(),
            file_name: Some("Synthetic Release.torrent".to_string()),
            content_type: Some("application/x-bittorrent".to_string()),
            info_hash_hint: Some(SYNTHETIC_INFOHASH.to_string()),
        });
        request.source_password = None;
        request
    }

    /// The version read a torrent submission asks for: one that takes
    /// torrents, or one just older.
    async fn mount_torrent_support(server: &MockServer, supported: bool) {
        let version = if supported { "0.17.6" } else { "0.17.5" };
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query VersionCompat"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data": {"version": version}})),
            )
            .expect(1)
            .mount(server)
            .await;
    }

    async fn mount_submit_torrent(server: &MockServer, status: &str, expected_calls: u64) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation SubmitTorrent"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "submitTorrent": {
                    "accepted": status != "DUPLICATE",
                    "status": status,
                    "clientRequestId": TORRENT_DOWNLOAD_ID,
                    "torrent": { "id": 91, "infohashV1": SYNTHETIC_INFOHASH }
                }}
            })))
            .expect(expected_calls)
            .mount(server)
            .await;
    }

    fn submit_torrent_body(bodies: &[String]) -> serde_json::Value {
        let body = bodies
            .iter()
            .find(|body| body.contains("mutation SubmitTorrent"))
            .expect("a SubmitTorrent request");
        serde_json::from_str(body).expect("a JSON SubmitTorrent request")
    }

    #[tokio::test]
    async fn magnet_submit_sends_identity_category_and_stop_policy() {
        let server = MockServer::start().await;
        mount_torrent_support(&server, true).await;
        mount_submit_torrent(&server, "ACCEPTED", 1).await;
        let client = WeaverDownloadClient::new(server.uri(), None);
        let mut request = magnet_request();
        request.seed_goal_ratio = Some(1.5);
        request.seed_goal_seconds = Some(3601);

        let result = client
            .submit_download(&request)
            .await
            .expect("an accepted magnet");

        assert_eq!(result.job_id, "91");
        assert_eq!(result.client_type, "weaver");
        assert_eq!(result.info_hash.as_deref(), Some(SYNTHETIC_INFOHASH));
        let bodies = request_bodies(&server).await;
        assert_eq!(bodies.len(), 2, "one version read, one submit");
        assert!(bodies[0].contains("query VersionCompat"));
        let body = submit_torrent_body(&bodies);
        assert_eq!(
            body["variables"],
            json!({ "input": {
                "source": {
                    "magnet": format!("magnet:?xt=urn:btih:{SYNTHETIC_INFOHASH}&dn=Synthetic")
                },
                "category": "movies",
                "seeding": {
                    "ratioGoal": { "state": "SET", "value": 1.5 },
                    "seedTimeGoalMinutes": { "state": "SET", "value": 61 },
                    "action": { "state": "SET", "value": "STOP" }
                },
                "attributes": [
                    { "key": "*scryer_title_id", "value": "title-1" },
                    { "key": "*scryer_facet", "value": "movie" },
                    { "key": "*scryer_import_purpose", "value": "standard" },
                    { "key": "*scryer_download_id", "value": TORRENT_DOWNLOAD_ID },
                ],
                "clientRequestId": TORRENT_DOWNLOAD_ID,
            }})
        );
    }

    // With no Scryer goal the torrent gets no terms of its own, a tracker
    // minimum included, so Weaver's rule, category and global terms hold it.
    #[tokio::test]
    async fn magnet_submit_without_a_scryer_goal_sets_no_terms_on_the_torrent() {
        let server = MockServer::start().await;
        mount_torrent_support(&server, true).await;
        mount_submit_torrent(&server, "ACCEPTED", 1).await;
        let client = WeaverDownloadClient::new(server.uri(), None);
        let mut request = magnet_request();
        request.tracker_min_seed_ratio = Some(1.0);
        request.tracker_min_seed_time_minutes = Some(600);

        client
            .submit_download(&request)
            .await
            .expect("an accepted magnet");

        let body = submit_torrent_body(&request_bodies(&server).await);
        assert_eq!(body["variables"]["input"]["seeding"], json!(null));
    }

    #[tokio::test]
    async fn torrent_file_submit_uploads_the_metainfo_as_multipart() {
        let server = MockServer::start().await;
        mount_torrent_support(&server, true).await;
        mount_submit_torrent(&server, "ACCEPTED", 1).await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        let result = client
            .submit_download(&torrent_file_request())
            .await
            .expect("an accepted torrent file");

        assert_eq!(result.job_id, "91");
        let bodies = request_bodies(&server).await;
        let body = bodies
            .iter()
            .find(|body| body.contains("mutation SubmitTorrent"))
            .expect("a SubmitTorrent request");
        assert!(body.contains(r#"{"0":["variables.input.source.metainfoUpload"]}"#));
        assert!(body.contains(r#""source":{"metainfoUpload":null}"#));
        assert!(body.contains(&format!(r#""clientRequestId":"{TORRENT_DOWNLOAD_ID}""#)));
        assert!(body.contains(r#"filename="Synthetic Release.torrent""#));
        assert!(body.contains("application/x-bittorrent"));
        assert!(body.contains("d4:infod4:name9:syntheticee"));
    }

    #[tokio::test]
    async fn submit_torrent_status_decides_the_outcome() {
        for (status, expected) in [
            ("ACCEPTED", "ok"),
            ("IDEMPOTENT_REPLAY", "ok"),
            ("DUPLICATE", "rejected"),
            ("A_STATUS_FROM_A_NEWER_WEAVER", "unavailable"),
        ] {
            let server = MockServer::start().await;
            mount_torrent_support(&server, true).await;
            mount_submit_torrent(&server, status, 1).await;
            let client = WeaverDownloadClient::new(server.uri(), None);
            let outcome = client.submit_download(&magnet_request()).await;
            match (expected, &outcome) {
                ("ok", Ok(result)) => assert_eq!(result.job_id, "91", "{status}"),
                ("rejected", Err(AppError::DownloadSubmitRejected(_))) => {}
                ("unavailable", Err(AppError::DownloadSubmitUnavailable(_))) => {}
                _ => panic!("{status}: expected {expected}, got {outcome:?}"),
            }
        }
    }

    // A Weaver older than torrents need is refused a torrent with the coded
    // version reason, and nothing of the torrent is sent.
    #[tokio::test]
    async fn a_weaver_without_torrents_is_never_sent_a_torrent() {
        let server = MockServer::start().await;
        mount_torrent_support(&server, false).await;
        mount_submit_torrent(&server, "ACCEPTED", 0).await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        let error = client
            .submit_download(&magnet_request())
            .await
            .expect_err("no torrents on this Weaver");

        assert_version_refusal(&error, Some("0.17.5"));
        // The version read is all that is sent.
        assert_eq!(request_bodies(&server).await.len(), 1);
    }

    fn request_with_goals(
        ratio: Option<f64>,
        seconds: Option<i64>,
        tracker_ratio: Option<f64>,
        tracker_minutes: Option<i64>,
    ) -> DownloadClientAddRequest {
        let mut request = magnet_request();
        request.seed_goal_ratio = ratio;
        request.seed_goal_seconds = seconds;
        request.tracker_min_seed_ratio = tracker_ratio;
        request.tracker_min_seed_time_minutes = tracker_minutes;
        request
    }

    #[test]
    fn seeding_policy_is_sent_only_with_a_scryer_goal_and_then_stops() {
        // No Scryer goal: nothing is set on the torrent, so Weaver's own
        // terms and action hold it, a tracker minimum or not.
        assert_eq!(
            super::weaver_seeding_policy_input(&request_with_goals(None, None, None, None)),
            None
        );
        assert_eq!(
            super::weaver_seeding_policy_input(&request_with_goals(
                None,
                None,
                Some(1.0),
                Some(600)
            )),
            None
        );
        // Scryer's goal wins over the tracker minimum on each axis.
        assert_eq!(
            super::weaver_seeding_policy_input(&request_with_goals(
                Some(2.0),
                Some(60),
                Some(1.0),
                Some(600)
            )),
            Some(json!({
                "ratioGoal": { "state": "SET", "value": 2.0 },
                "seedTimeGoalMinutes": { "state": "SET", "value": 1 },
                "action": { "state": "SET", "value": "STOP" }
            }))
        );
        // A goal on one axis takes the tracker minimum on the other.
        assert_eq!(
            super::weaver_seeding_policy_input(&request_with_goals(
                Some(2.0),
                None,
                Some(1.0),
                Some(600)
            )),
            Some(json!({
                "ratioGoal": { "state": "SET", "value": 2.0 },
                "seedTimeGoalMinutes": { "state": "SET", "value": 600 },
                "action": { "state": "SET", "value": "STOP" }
            }))
        );
        // Seconds round up to whole minutes, so a goal is never cut short.
        let policy =
            super::weaver_seeding_policy_input(&request_with_goals(None, Some(61), None, None))
                .expect("policy");
        assert_eq!(policy["seedTimeGoalMinutes"]["value"], json!(2));
        assert!(policy.get("ratioGoal").is_none());
        // The season-pack minimum applies to a season pack.
        let mut season_pack = request_with_goals(None, Some(60), Some(1.0), Some(600));
        season_pack.season_pack = Some(true);
        season_pack.season_pack_seed_ratio = Some(3.0);
        season_pack.season_pack_seed_time_minutes = Some(1440);
        let policy = super::weaver_seeding_policy_input(&season_pack).expect("policy");
        assert_eq!(policy["ratioGoal"]["value"], json!(3.0));
        assert_eq!(policy["seedTimeGoalMinutes"]["value"], json!(1));
    }

    fn torrent_job(
        state: &str,
        private: bool,
        goal_met: bool,
        content_ready: bool,
    ) -> WeaverQueueItem {
        serde_json::from_value(json!({
            "id": 91,
            "name": "Synthetic.Torrent",
            "state": state,
            "error": null,
            "progressPercent": 100.0,
            "totalBytes": 4096,
            "category": "movies",
            "attributes": [
                { "key": "*scryer_title_id", "value": "title-1" },
                { "key": "*scryer_download_id", "value": TORRENT_DOWNLOAD_ID }
            ],
            "clientRequestId": TORRENT_DOWNLOAD_ID,
            "outputDir": null,
            "createdAt": "2026-01-01T00:00:00Z",
            "completedAt": null,
            "attention": null,
            "protocol": "TORRENT",
            "torrent": {
                "id": 91,
                "infohashV1": SYNTHETIC_INFOHASH,
                "private": private,
                "ratio": 0.75,
                "uploadedBytes": 3072,
                "seedingSeconds": 600,
                "completedAt": "2026-01-01T01:00:00Z",
                "storageDir": "/downloads/torrents/Synthetic.Torrent",
                "seedingGoalMet": goal_met,
                "contentReady": content_ready
            }
        }))
        .expect("a torrent queue row")
    }

    #[test]
    fn torrent_rows_map_to_the_seeding_snapshot() {
        for (private, goal_met) in [(true, false), (false, true), (true, true), (false, false)] {
            let item = weaver_item_to_queue_item(&torrent_job("SEEDING", private, goal_met, true));
            let seeding = item
                .seeding
                .expect("a torrent carries its seeding observation");
            assert_eq!(seeding.is_private, Some(private));
            assert_eq!(seeding.can_remove, Some(goal_met));
            assert_eq!(
                seeding.can_move_files,
                Some(false),
                "files never move while seeding"
            );
            assert_eq!(seeding.seed_ratio, Some(0.75));
            assert_eq!(seeding.seed_time_seconds, Some(600));
            assert_eq!(seeding.uploaded_bytes, Some(3072));
            assert_eq!(item.state, DownloadQueueState::Completed);
        }
        // Content not ready yet: not completed, whatever the torrent state.
        let item = weaver_item_to_queue_item(&torrent_job("SEEDING", false, false, false));
        assert_ne!(item.state, DownloadQueueState::Completed);
        let item =
            weaver_item_to_queue_item(&torrent_job("FETCHING_METADATA", false, false, false));
        assert_eq!(item.state, DownloadQueueState::Queued);
        let item = weaver_item_to_queue_item(&torrent_job("CHECKING_FILES", false, false, false));
        assert_eq!(item.state, DownloadQueueState::Verifying);
        let item = weaver_item_to_queue_item(&torrent_job("STALLED", false, false, false));
        assert_eq!(item.state, DownloadQueueState::Downloading);
        // An NZB job carries no seeding observation.
        let mut nzb = torrent_job("DOWNLOADING", false, false, false);
        nzb.protocol = Some(super::WeaverProtocol::Nzb);
        nzb.torrent = None;
        assert!(weaver_item_to_queue_item(&nzb).seeding.is_none());
    }

    #[test]
    fn a_seeding_torrent_with_ready_content_is_completed_from_its_own_folder() {
        let completed =
            super::weaver_torrent_to_completed_download(&torrent_job("SEEDING", true, false, true))
                .expect("ready content is importable while it seeds");
        assert_eq!(completed.dest_dir, "/downloads/torrents/Synthetic.Torrent");
        assert_eq!(completed.download_client_item_id, "91");
        assert_eq!(completed.client_type, "weaver");
        assert!(
            super::weaver_torrent_to_completed_download(&torrent_job(
                "DOWNLOADING",
                true,
                false,
                false
            ))
            .is_none(),
            "content not ready is never imported"
        );
        assert!(
            super::weaver_torrent_to_completed_download(&torrent_job("FAILED", true, false, true))
                .is_none()
        );
    }

    #[tokio::test]
    async fn queue_read_carries_torrent_completions_from_one_request() {
        let server = MockServer::start().await;
        let ready = serde_json::to_value(json!({
            "id": 91, "name": "Synthetic.Torrent", "state": "SEEDING", "error": null,
            "progressPercent": 100.0, "totalBytes": 4096, "category": null,
            "attributes": [], "clientRequestId": null, "outputDir": "/downloads/torrents/Synthetic.Torrent",
            "createdAt": "2026-01-01T00:00:00Z", "attention": null, "protocol": "TORRENT",
            "torrent": {
                "id": 91, "infohashV1": SYNTHETIC_INFOHASH, "private": false, "ratio": 0.1,
                "uploadedBytes": 1, "seedingSeconds": 1, "completedAt": null,
                "storageDir": "/downloads/torrents/Synthetic.Torrent",
                "seedingGoalMet": false, "contentReady": true
            }
        }))
        .expect("json");
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemsWithTorrents"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [ready] }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));

        let (items, completed) = client
            .list_queue_with_torrent_completions()
            .await
            .expect("queue read");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].state, DownloadQueueState::Completed);
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].download_client_item_id, "91");
        assert_eq!(request_bodies(&server).await.len(), 1);
    }

    // A Weaver polled without the subscription bridge is read through the
    // generic completed-download reads. A seeding torrent is in the queue and
    // not in history, so those reads carry its completed row too.
    #[tokio::test]
    async fn unbridged_reads_carry_a_seeding_torrents_completed_row() {
        let server = MockServer::start().await;
        let ready: serde_json::Value = serde_json::from_value(json!({
            "id": 91, "name": "Synthetic.Torrent", "state": "SEEDING", "error": null,
            "progressPercent": 100.0, "totalBytes": 1000, "category": null,
            "outputDir": null, "createdAt": "2024-01-01T00:00:00Z",
            "clientRequestId": null, "attributes": [], "attention": null,
            "protocol": "TORRENT",
            "torrent": {
                "id": 91, "infohashV1": SYNTHETIC_INFOHASH, "private": false, "ratio": 0.1,
                "uploadedBytes": 1, "seedingSeconds": 1, "completedAt": null,
                "storageDir": "/downloads/torrents/Synthetic.Torrent",
                "seedingGoalMet": false, "contentReady": true
            }
        }))
        .expect("json");
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemsWithTorrents"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [ready] }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("historyItems"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "historyItems": [] }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("historyItem("))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "historyItem": null }
            })))
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));

        let (_, completed) =
            scryer_application::DownloadClient::list_recent_activity_with_completed_with_feedback_scope(
                &client,
                100,
                &scryer_application::DownloadClientFeedbackScope::default(),
            )
            .await
            .expect("snapshot read");
        let completed = completed.expect("completed rows");
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0].download_client_item_id, "91");

        let listed = scryer_application::DownloadClient::list_completed_downloads(&client)
            .await
            .expect("completed listing");
        assert_eq!(listed.len(), 1);

        let found = scryer_application::DownloadClient::get_completed_download_for_source(
            &client, "weaver", "weaver", "91",
        )
        .await
        .expect("targeted lookup")
        .expect("the seeding torrent's row");
        assert_eq!(found.download_client_item_id, "91");

        // The bridge reads the queue itself; its history read stays history.
        let (_, history_completed) = client
            .list_recent_history_with_completed(100)
            .await
            .expect("history read");
        assert!(history_completed.is_empty());
    }

    // A Weaver older than torrents need is never sent the torrent selection;
    // the queue is read with the NZB-only document and keeps working.
    #[tokio::test]
    async fn queue_read_falls_back_to_the_nzb_document_on_an_older_weaver() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemsWithTorrents"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItems("))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [{
                    "id": 42, "name": "Synthetic.Nzb", "state": "DOWNLOADING", "error": null,
                    "progressPercent": 50.0, "totalBytes": 1000, "category": null,
                    "outputDir": null, "createdAt": "2024-01-01T00:00:00Z",
                    "clientRequestId": null, "attributes": [], "attention": null
                }]}
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.5"));

        let (items, completed) = client
            .list_queue_with_torrent_completions()
            .await
            .expect("the NZB-only read");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].download_client_item_id, "42");
        assert!(items[0].seeding.is_none());
        // Every job an NZB-only Weaver holds is Usenet.
        assert_eq!(
            items[0].client_job_protocol,
            Some(ClientJobProtocol::Usenet)
        );
        assert!(completed.is_empty());
    }

    /// The queue read the generic completed reads make for a Weaver that
    /// takes torrents, answered with an empty queue.
    async fn mount_empty_torrent_queue(server: &MockServer) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemsWithTorrents"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [] }
            })))
            .mount(server)
            .await;
    }

    async fn mount_version(server: &MockServer, version: &str) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query VersionCompat"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data": {"version": version}})),
            )
            .mount(server)
            .await;
    }

    fn assert_version_refusal(error: &AppError, reported: Option<&str>) {
        assert_eq!(
            error.validation_reason(),
            Some(crate::error_reasons::WeaverUnsupportedReason::Version.code()),
            "expected the version refusal, got {error:?}"
        );
        let facts = error.refusal_facts();
        assert!(facts.contains(&scryer_application::RefusalFact::new(
            crate::error_reasons::WEAVER_REQUIRED_VERSION_FACT,
            "0.17.6"
        )));
        let reported_fact = facts
            .iter()
            .find(|fact| fact.key == crate::error_reasons::WEAVER_REPORTED_VERSION_FACT)
            .map(|fact| fact.value.clone());
        assert_eq!(
            reported_fact,
            reported.map(|value| scryer_application::RefusalFactValue::Text(value.to_string()))
        );
    }

    #[test]
    fn weaver_versions_are_compared_as_release_numbers() {
        for (reported, takes_torrents) in [
            (Some("0.17.6"), true),
            (Some("0.17.10"), true),
            (Some("0.18.0"), true),
            (Some("1.0.0"), true),
            (Some("v0.17.6"), true),
            (Some("0.17.6+build.7"), true),
            (Some("0.17.7-rc.1"), true),
            (Some("0.17.6-rc.1"), false),
            (Some("0.17.5"), false),
            (Some("0.9.99"), false),
            (Some("0.17"), false),
            (Some("dev"), false),
            (Some("release-0.17.6"), false),
            (Some(""), false),
            (None, false),
        ] {
            assert_eq!(
                super::weaver_version_takes_torrents(reported),
                takes_torrents,
                "{reported:?}"
            );
            assert_eq!(
                super::weaver_torrent_refusal(reported).is_none(),
                takes_torrents,
                "{reported:?}"
            );
        }
    }

    #[test]
    fn the_documents_follow_the_reported_version() {
        use WeaverDocuments::{NzbOnly, Torrents, TorrentsAndOutputShare};
        for (reported, documents) in [
            (Some("0.18.2"), TorrentsAndOutputShare),
            (Some("0.18.2+build.7"), TorrentsAndOutputShare),
            (Some("0.18.3-rc.1"), TorrentsAndOutputShare),
            (Some("1.0.0"), TorrentsAndOutputShare),
            (Some("0.18.2-rc.1"), Torrents),
            (Some("0.18.1"), Torrents),
            (Some("0.17.6"), Torrents),
            (Some("0.17.6-rc.1"), NzbOnly),
            (Some("0.17.5"), NzbOnly),
            (Some("dev"), NzbOnly),
            (None, NzbOnly),
        ] {
            assert_eq!(
                WeaverDocuments::for_version(reported),
                documents,
                "{reported:?}"
            );
        }
    }

    /// The document each read sent, in order, without the version reads.
    async fn documents_sent(server: &MockServer) -> Vec<String> {
        request_bodies(server)
            .await
            .iter()
            .map(|body| serde_json::from_str::<serde_json::Value>(body).expect("a JSON body"))
            .filter_map(|body| body["query"].as_str().map(str::to_owned))
            .filter(|document| !document.contains("query VersionCompat"))
            .collect()
    }

    // The queue, the history page and one history row are each read with
    // exactly the document of the reported version; only 0.18.2 and newer is
    // asked for the network share.
    #[tokio::test]
    async fn each_read_sends_the_document_of_the_reported_version() {
        for (version, expected) in [
            (
                "0.17.5",
                [
                    graphql_docs::QUEUE_ITEMS_QUERY,
                    graphql_docs::HISTORY_ITEMS_QUERY,
                    graphql_docs::HISTORY_ITEM_QUERY,
                ],
            ),
            (
                "0.18.1",
                [
                    graphql_docs::QUEUE_ITEMS_WITH_TORRENTS_QUERY,
                    graphql_docs::HISTORY_ITEMS_WITH_PROTOCOL_QUERY,
                    graphql_docs::HISTORY_ITEM_WITH_PROTOCOL_QUERY,
                ],
            ),
            (
                "0.18.2",
                [
                    graphql_docs::QUEUE_ITEMS_WITH_OUTPUT_SHARE_QUERY,
                    graphql_docs::HISTORY_ITEMS_WITH_OUTPUT_SHARE_QUERY,
                    graphql_docs::HISTORY_ITEM_WITH_OUTPUT_SHARE_QUERY,
                ],
            ),
        ] {
            let server = MockServer::start().await;
            mount_version(&server, version).await;
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "data": { "queueItems": [], "historyItems": [], "historyItem": null }
                })))
                .mount(&server)
                .await;
            let client = WeaverDownloadClient::new(server.uri(), None);

            client.query_queue_items(None, false).await.expect("queue");
            client
                .query_history_items(Some(1), None, None, false)
                .await
                .expect("history");
            client.query_history_item(7).await.expect("history row");

            assert_eq!(documents_sent(&server).await, expected, "{version}");
            for document in expected {
                assert_eq!(
                    document.contains("outputShare"),
                    version == "0.18.2",
                    "{version}"
                );
            }
        }
    }

    // A finished job carries the share Weaver names, unresolved, beside the
    // folder Weaver reports; a job on no share, and a Weaver that does not
    // say, carry none.
    #[test]
    fn a_finished_job_carries_the_share_weaver_names() {
        let named = DownloadOutputShare {
            share_id: 3,
            host: "nas.test".to_string(),
            share: "media".to_string(),
            path: "complete/Synthetic.Nzb.Row".to_string(),
        };
        for (reported, expected) in [
            (
                Some(json!({
                    "shareId": 3,
                    "host": "nas.test",
                    "share": "media",
                    "path": "complete/Synthetic.Nzb.Row"
                })),
                Some(named),
            ),
            (Some(serde_json::Value::Null), None),
            (None, None),
        ] {
            let mut row = nzb_queue_row();
            row["state"] = json!("COMPLETED");
            row["outputDir"] = json!("/weaver/complete/Synthetic.Nzb.Row");
            if let Some(reported) = reported {
                row["outputShare"] = reported;
            }
            let item: WeaverQueueItem = serde_json::from_value(row).expect("a row");

            let completed = weaver_item_to_completed_download(&item).expect("finished");
            assert_eq!(completed.output_share, expected);
            assert_eq!(completed.dest_dir_origin, DestDirOrigin::Client);
            assert_eq!(completed.dest_dir, "/weaver/complete/Synthetic.Nzb.Row");
        }
    }

    #[test]
    fn the_torrent_refusal_names_both_versions_or_only_the_required_one() {
        let refusal = super::weaver_torrent_refusal(Some("0.17.5")).expect("too old");
        assert_version_refusal(&refusal, Some("0.17.5"));
        assert_eq!(
            refusal.to_string(),
            "validation: Torrents need Weaver 0.17.6 or newer; this Weaver reports version 0.17.5"
        );
        let refusal = super::weaver_torrent_refusal(None).expect("unknown");
        assert_version_refusal(&refusal, None);
    }

    // A connection test never asks for or depends on the version: an older
    // Weaver still takes NZBs.
    #[tokio::test]
    async fn connection_test_passes_a_weaver_older_than_torrents_need() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query VersionCompat"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"data": {"version": "0.17.5"}})),
            )
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query TestConnection"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "systemMetrics": { "bytesDownloaded": 0 } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        assert_eq!(client.test_connection().await.expect("NZBs work"), "weaver");
    }

    fn nzb_queue_row() -> serde_json::Value {
        json!({
            "id": 10002,
            "name": "Synthetic.Nzb.Row",
            "state": "DOWNLOADING",
            "error": null,
            "progressPercent": 40.0,
            "totalBytes": 4096,
            "category": "movies",
            "attributes": [],
            "clientRequestId": null,
            "outputDir": null,
            "createdAt": "2026-01-01T00:00:00Z",
            "completedAt": null,
            "attention": null
        })
    }

    async fn mount_nzb_only_queue(server: &MockServer) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemsWithTorrents"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItems("))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [nzb_queue_row()] }
            })))
            .expect(2)
            .mount(server)
            .await;
    }

    async fn version_reads(server: &MockServer) -> usize {
        request_bodies(server)
            .await
            .iter()
            .filter(|body| body.contains("query VersionCompat"))
            .count()
    }

    // An older Weaver is read with the NZB-only queue document: no torrent
    // selection is sent, its jobs are Usenet, and its version is read once
    // for both reads.
    #[tokio::test]
    async fn an_older_weaver_is_read_with_the_nzb_only_documents() {
        let server = MockServer::start().await;
        mount_version(&server, "0.17.5").await;
        mount_nzb_only_queue(&server).await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        for _ in 0..2 {
            let items = client.list_queue().await.expect("NZBs are read");
            assert_eq!(items.len(), 1);
            assert_eq!(
                items[0].client_job_protocol,
                Some(ClientJobProtocol::Usenet)
            );
        }
        assert_eq!(version_reads(&server).await, 1);
    }

    // A Weaver whose version cannot be read is treated as older: NZBs are
    // read with the NZB-only document and torrents are refused.
    #[tokio::test]
    async fn a_weaver_without_a_readable_version_counts_as_older() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query VersionCompat"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errors": [{ "message": "Cannot query field \"version\" on type \"QueryRoot\"." }]
            })))
            .mount(&server)
            .await;
        mount_nzb_only_queue(&server).await;
        mount_submit_torrent(&server, "ACCEPTED", 0).await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        for _ in 0..2 {
            client.list_queue().await.expect("NZBs are read");
        }
        let error = client
            .submit_download(&magnet_request())
            .await
            .expect_err("no torrents without a version");
        assert_version_refusal(&error, None);
    }

    // A Weaver that takes torrents is read with the torrent document.
    #[tokio::test]
    async fn a_weaver_that_takes_torrents_is_read_with_the_torrent_document() {
        let server = MockServer::start().await;
        mount_version(&server, "0.17.6").await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemsWithTorrents"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [nzb_queue_row()] }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        client.list_queue().await.expect("read");
        assert_eq!(version_reads(&server).await, 1);
    }

    /// A version read that is answered, but not with GraphQL: it fails
    /// without a retry, as a transport failure would after its retries.
    async fn mount_failed_version_read(server: &MockServer, times: u64) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query VersionCompat"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html>proxy error</html>"))
            .up_to_n_times(times)
            .mount(server)
            .await;
    }

    // Which readings are remembered: an answered version (readable or not)
    // and a schema without a version field are; a failed read and a refusal
    // other than the missing field are not, and fall back to the last
    // version the Weaver reported.
    #[tokio::test]
    async fn only_an_answer_about_the_version_is_remembered() {
        enum Answer {
            Version(&'static str),
            NoVersionField,
            Failed,
            OtherRefusal,
        }
        for (answer, last_known, expected, remembered) in [
            (Answer::Version("0.17.6"), None, Some("0.17.6"), true),
            (Answer::Version("dev"), None, Some("dev"), true),
            (Answer::NoVersionField, Some("0.17.6"), None, true),
            (Answer::Failed, None, None, false),
            (Answer::Failed, Some("0.17.6"), Some("0.17.6"), false),
            (Answer::OtherRefusal, None, None, false),
            (Answer::OtherRefusal, Some("0.17.6"), Some("0.17.6"), false),
        ] {
            let server = MockServer::start().await;
            match answer {
                Answer::Version(version) => mount_version(&server, version).await,
                Answer::NoVersionField => {
                    Mock::given(method("POST"))
                        .and(path("/graphql"))
                        .and(body_string_contains("query VersionCompat"))
                        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                            "errors": [{ "message": "Unknown field \"version\" on type \"QueryRoot\"." }]
                        })))
                        .mount(&server)
                        .await;
                }
                Answer::Failed => mount_failed_version_read(&server, u64::MAX).await,
                Answer::OtherRefusal => {
                    Mock::given(method("POST"))
                        .and(path("/graphql"))
                        .and(body_string_contains("query VersionCompat"))
                        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                            "errors": [{
                                "message": "Synthetic refusal",
                                "extensions": { "code": "INTERNAL" }
                            }]
                        })))
                        .mount(&server)
                        .await;
                }
            }
            let client = WeaverDownloadClient::new(server.uri(), None);
            let endpoint = client.graphql_url.clone();
            if let Some(version) = last_known {
                client.versions.put(&endpoint, Some(version.to_string()));
            }
            let before = client
                .versions
                .entries
                .lock()
                .unwrap()
                .get(&endpoint)
                .map(|(_, at)| *at);

            assert_eq!(
                client.reported_version(true).await.as_deref(),
                expected,
                "{expected:?} from last known {last_known:?}"
            );
            let after = client
                .versions
                .entries
                .lock()
                .unwrap()
                .get(&endpoint)
                .map(|(_, at)| *at);
            if remembered {
                assert_ne!(after, before, "the answer is remembered");
                assert_eq!(
                    client.versions.get(&endpoint),
                    Some(expected.map(str::to_string))
                );
            } else {
                assert_eq!(after, before, "a failure is never remembered as a result");
            }
        }
    }

    // With nothing known and a failed read, NZBs are read with the NZB-only
    // document as before, and the next request reads the version again.
    #[tokio::test]
    async fn a_failed_version_read_keeps_nzbs_working_and_is_read_again() {
        let server = MockServer::start().await;
        mount_failed_version_read(&server, 1).await;
        mount_version(&server, "0.17.6").await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItems("))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [nzb_queue_row()] }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemsWithTorrents"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "queueItems": [nzb_queue_row()] }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        let items = client.list_queue().await.expect("NZBs are read");
        assert_eq!(items.len(), 1);
        let items = client.list_queue().await.expect("read again");
        assert_eq!(items.len(), 1);
        assert_eq!(version_reads(&server).await, 2);
    }

    // A Weaver that refuses a torrent document was downgraded in place: its
    // remembered version is dropped, so the next request reads it again.
    #[tokio::test]
    async fn a_refused_torrent_document_drops_the_remembered_version() {
        // The queue and history documents select `protocol` before
        // `torrent`, so an older Weaver usually names `protocol` first.
        for field in ["torrent", "protocol"] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .and(body_string_contains("query QueueItemsWithTorrents"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "errors": [{ "message": format!("Unknown field \"{field}\" on type \"QueueItem\".") }]
                })))
                .mount(&server)
                .await;
            let client =
                WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));

            let _ = client.list_queue().await;
            assert_eq!(
                client.versions.last_known(&client.graphql_url),
                None,
                "{field}"
            );
        }
    }

    // A live torrent is removed with `removeTorrent`, under the caller's own
    // data decision, from either hint; nothing else is sent.
    #[tokio::test]
    async fn a_live_torrent_is_removed_with_remove_torrent() {
        for (is_history, remove_data) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let server = MockServer::start().await;
            mount_live_protocol(&server, 91, Some("TORRENT")).await;
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .and(body_string_contains("mutation RemoveTorrent"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"data": {"removeTorrent": 91}})),
                )
                .expect(1)
                .mount(&server)
                .await;
            let client =
                WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));

            client
                .delete_queue_item("91", is_history, remove_data)
                .await
                .expect("the torrent is removed");

            let bodies = request_bodies(&server).await;
            assert_eq!(bodies.len(), 2);
            let remove: serde_json::Value =
                serde_json::from_str(&bodies[1]).expect("a JSON RemoveTorrent request");
            assert_eq!(
                remove["variables"],
                json!({ "id": 91, "deleteFiles": remove_data })
            );
        }
    }

    // A Weaver older than torrents need is not asked for the protocol; the
    // delete takes the NZB path it always took.
    #[tokio::test]
    async fn a_delete_on_a_weaver_without_torrents_cancels_as_before() {
        let server = MockServer::start().await;
        mount_version(&server, "0.17.5").await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemProtocol"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation CancelQueueItem"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "cancelQueueItem": { "success": true } }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("mutation RemoveTorrent"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let client = WeaverDownloadClient::new(server.uri(), None);

        client
            .delete_queue_item("10002", false, false)
            .await
            .expect("cancelled as before");
    }

    // A protocol read that fails for any other reason fails the delete:
    // nothing is removed on a guess.
    #[tokio::test]
    async fn an_unreadable_protocol_fails_the_delete_closed() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query QueueItemProtocol"))
            .respond_with(ResponseTemplate::new(503))
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));

        client
            .delete_queue_item("10002", false, true)
            .await
            .expect_err("no removal without knowing the protocol");
        assert!(
            request_bodies(&server)
                .await
                .iter()
                .all(|body| body.contains("query QueueItemProtocol")),
            "nothing but the protocol read is sent"
        );
    }

    fn history_row(protocol: Option<&str>) -> serde_json::Value {
        let mut row = json!({
            "id": 4242,
            "name": "Synthetic.Protocol.Row",
            "state": "COMPLETE",
            "error": null,
            "progressPercent": 100.0,
            "totalBytes": 4096,
            "category": "movies",
            "attributes": [],
            "clientRequestId": null,
            "outputDir": "/downloads/complete/Synthetic.Protocol.Row",
            "createdAt": "2026-01-01T00:00:00Z",
            "completedAt": "2026-01-01T00:10:00Z",
            "attention": null
        });
        if let Some(protocol) = protocol {
            row["protocol"] = json!(protocol);
        }
        row
    }

    // Weaver states each row's protocol to Scryer: an NZB row is Usenet, a
    // torrent row a torrent, and a row that names none (or a protocol a newer
    // Weaver added) says nothing. A row read from an NZB-only Weaver is Usenet.
    #[test]
    fn weaver_rows_report_their_protocol_to_scryer() {
        let row = |protocol| -> WeaverQueueItem {
            serde_json::from_value(history_row(protocol)).expect("a history row")
        };
        assert_eq!(
            weaver_item_to_queue_item(&row(Some("NZB"))).client_job_protocol,
            Some(ClientJobProtocol::Usenet)
        );
        assert_eq!(
            weaver_item_to_queue_item(&row(None)).client_job_protocol,
            None
        );
        assert_eq!(
            weaver_item_to_queue_item(&nzb_only(row(None))).client_job_protocol,
            Some(ClientJobProtocol::Usenet)
        );
        let torrent = torrent_job("COMPLETE", false, true, true);
        assert_eq!(
            weaver_item_to_queue_item(&torrent).client_job_protocol,
            Some(ClientJobProtocol::Torrent)
        );
        let completed = weaver_item_to_completed_download(&row(Some("NZB")))
            .expect("a complete row is a completed download");
        assert_eq!(
            completed.client_job_protocol,
            Some(ClientJobProtocol::Usenet)
        );
    }

    // A Weaver with torrents answers history with each row's protocol.
    #[tokio::test]
    async fn history_from_a_weaver_with_torrents_carries_each_rows_protocol() {
        let server = MockServer::start().await;
        mount_empty_torrent_queue(&server).await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query HistoryItemsWithProtocol"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "historyItems": [history_row(Some("NZB"))] }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.6"));

        let downloads = client
            .list_completed_downloads()
            .await
            .expect("completed downloads load");

        assert_eq!(downloads.len(), 1);
        assert_eq!(
            downloads[0].client_job_protocol,
            Some(ClientJobProtocol::Usenet)
        );
    }

    // A Weaver older than torrents need is never asked for `protocol`:
    // history is read with the NZB-only document, and every row is Usenet.
    #[tokio::test]
    async fn every_history_row_of_an_nzb_only_weaver_is_usenet() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query HistoryItemsWithProtocol"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains("query HistoryItems("))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": { "historyItems": [history_row(None)] }
            })))
            .mount(&server)
            .await;
        let client =
            WeaverDownloadClient::new(server.uri(), None).with_reported_version(Some("0.17.5"));

        let history = client.list_history().await.expect("history loads");
        assert_eq!(history.len(), 1);
        assert_eq!(
            history[0].client_job_protocol,
            Some(ClientJobProtocol::Usenet)
        );
        let downloads = client
            .list_completed_downloads()
            .await
            .expect("completed downloads load");
        assert_eq!(downloads.len(), 1);
        assert_eq!(
            downloads[0].client_job_protocol,
            Some(ClientJobProtocol::Usenet)
        );
    }
}
