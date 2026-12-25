use super::{
    AfterFileDeleteValue, DownloadClientRoutingEntryInput, DownloadClientRoutingEntryPayload,
    DownloadSourceKindValue, FillerPolicyValue, ImportDecisionValue, ImportModeValue,
    ImportSkipReasonValue, ImportSourceFaultValue, ImportStatusValue, ImportTypeValue,
    IndexerRoutingEntryInput, IndexerRoutingEntryPayload, JobRunPayload, LibraryNumberingValue,
    Long, ManualImportCandidateMappingInput, MediaFacetValue, MediaFileDeletionExclusionValue,
    MonitorSelectionInput, MonitorTypeValue, PendingImportStatusValue, RecapPolicyValue,
    ReleaseNumberingValue, RenameCollisionPolicyValue, RenameMissingMetadataPolicyValue,
    ScoringPersonaValue, StopMonitoringDefaultValue,
};
use async_graphql::{Enum, ID, InputObject, MaybeUndefined, OneofObject, SimpleObject};
use chrono::{DateTime, Utc};

#[derive(SimpleObject, Clone)]
/// Root-folder path and default marker.
pub struct RootFolderPayload {
    /// Filesystem path.
    pub path: String,
    /// Whether this is the default root folder.
    pub is_default: bool,
}

#[derive(SimpleObject, Clone)]
/// Library root-folder identity, path, and default marker.
pub struct LibraryRootPayload {
    /// Root-folder ID.
    pub id: ID,
    /// Filesystem path.
    pub path: String,
    /// Whether this is the default root folder.
    pub is_default: bool,
    /// Titles in this library whose root is this root; removing the root takes them out of the catalog.
    pub title_count: i32,
    /// Bytes free on the root's volume, from the newest storage sample; null when no current sample exists.
    pub available_bytes: Option<Long>,
}

#[derive(SimpleObject, Clone)]
/// Effective library settings together with nullable per-library overrides.
pub struct LibrarySettingsPayload {
    /// Ordered release-search languages whose localized titles are also queried; empty searches only the primary name.
    pub search_languages: Vec<String>,
    /// Library override for required audio language codes; `original` resolves per title.
    pub required_audio_languages_override: Option<Vec<String>>,
    /// Effective configured requirements after inheritance; `original` remains unchanged.
    pub required_audio_languages: Vec<String>,
    /// Library override for the ordered preferred audio languages; null means inherit the facet setting.
    pub preferred_audio_languages_override: Option<Vec<String>>,
    /// Effective preferred audio languages after inheritance.
    pub preferred_audio_languages: Vec<String>,
    /// Library override for the optional audio languages; null means inherit the facet setting.
    pub optional_audio_languages_override: Option<Vec<String>>,
    /// Effective optional audio languages after inheritance.
    pub optional_audio_languages: Vec<String>,
    /// Library override for keep-searching on optional languages; null means inherit the facet setting.
    pub optional_audio_languages_keep_searching_override: Option<bool>,
    /// Effective keep-searching setting after inheritance.
    pub optional_audio_languages_keep_searching: bool,
    /// Library metadata-language override; null means inherit the global default.
    pub metadata_language_override: Option<String>,
    /// Effective metadata language after inheritance.
    pub metadata_language: String,
    /// Library override for season folders; null means inherit the facet setting.
    pub use_season_folders_override: Option<bool>,
    /// Effective season-folder setting after inheritance.
    pub use_season_folders: bool,
    /// Initial monitoring choice in new Add/Request dialogs.
    pub default_monitor_type: String,
    /// Saved library choice; null uses the built-in facet default.
    pub default_monitor_type_override: Option<String>,
    /// Tag labels every title added to this library is given; empty when none.
    pub default_title_tags: Vec<String>,
    /// Library override quality-profile ID; null means inherit.
    pub quality_profile_id_override: Option<ID>,
    /// Effective quality-profile ID.
    pub quality_profile_id: ID,
    /// Library override request quality-profile IDs; null means inherit.
    pub request_quality_profile_ids_override: Option<Vec<ID>>,
    /// Effective request quality-profile IDs; empty means no additional profiles.
    pub request_quality_profile_ids: Vec<ID>,
    /// Effective default request quality-profile ID.
    pub request_quality_profile_default_id: ID,
    /// Library override scoring persona; null means inherit.
    pub scoring_persona_override: Option<ScoringPersonaValue>,
    /// Effective scoring persona.
    pub scoring_persona: ScoringPersonaValue,
    /// Library override filler policy; null means inherit.
    pub filler_policy_override: Option<FillerPolicyValue>,
    /// Effective filler policy, or null when unset.
    pub filler_policy: Option<FillerPolicyValue>,
    /// Library override recap policy; null means inherit.
    pub recap_policy_override: Option<RecapPolicyValue>,
    /// Effective recap policy, or null when unset.
    pub recap_policy: Option<RecapPolicyValue>,
    /// Library override for monitoring specials; null means inherit.
    pub monitor_specials_override: Option<bool>,
    /// Effective specials monitoring setting, or null when unset.
    pub monitor_specials: Option<bool>,
    /// Library override for inter-season movies; null means inherit.
    pub inter_season_movies_override: Option<bool>,
    /// Effective inter-season movie setting, or null when unset.
    pub inter_season_movies: Option<bool>,
    /// Library override for filler movies; null means inherit.
    pub monitor_filler_movies_override: Option<bool>,
    /// Effective filler-movie monitoring setting, or null when unset.
    pub monitor_filler_movies: Option<bool>,
    /// Library override for NFO writing; null means inherit.
    pub nfo_write_on_import_override: Option<bool>,
    /// Effective NFO-on-import setting.
    pub nfo_write_on_import: bool,
    /// Library override for Plex match writing; null means inherit.
    pub plexmatch_write_on_import_override: Option<bool>,
    /// Effective Plex match-on-import setting, or null when unset.
    pub plexmatch_write_on_import: Option<bool>,
    /// Library override import mode; null means inherit.
    pub import_mode_override: Option<ImportModeValue>,
    /// Effective import mode.
    pub import_mode: ImportModeValue,
    /// Library override for what deleting a file does to monitoring; null means inherit.
    pub after_file_delete_override: Option<AfterFileDeleteValue>,
    /// Effective choice of what deleting a file does to monitoring.
    pub after_file_delete: AfterFileDeleteValue,
    /// Library override for Linux permission updates; null means inherit.
    pub set_permissions_linux_override: Option<bool>,
    /// Effective Linux permission-update setting.
    pub set_permissions_linux: bool,
    /// Library override file chmod mode; null means inherit.
    pub file_chmod_override: Option<String>,
    /// Effective file chmod mode, or null when unset.
    pub file_chmod: Option<String>,
    /// Library override folder chmod mode; null means inherit.
    pub folder_chmod_override: Option<String>,
    /// Effective folder chmod mode, or null when unset.
    pub folder_chmod: Option<String>,
    /// Library override chown group; null means inherit.
    pub chown_group_override: Option<String>,
    /// Effective chown group, or null when unset.
    pub chown_group: Option<String>,
    /// Library override indexer routing entries; null means inherit.
    pub indexer_routing_override: Option<Vec<IndexerRoutingEntryPayload>>,
    /// Library override download-client routing entries; null means inherit.
    pub download_client_routing_override: Option<Vec<DownloadClientRoutingEntryPayload>>,
    /// Library override movie availability threshold; null means inherit.
    pub default_movie_availability_override: Option<String>,
    /// Effective movie availability threshold; null for non-Movie libraries.
    pub default_movie_availability: Option<String>,
    /// Library override movie release market; null means inherit.
    pub movie_release_market_override: Option<String>,
    /// Effective movie release market; null for non-Movie libraries.
    pub movie_release_market: Option<String>,
    /// Library override movie availability delay in days; null means inherit.
    pub movie_availability_delay_days_override: Option<i32>,
    /// Effective movie availability delay in days; null for non-Movie libraries.
    pub movie_availability_delay_days: Option<i32>,
}

#[derive(SimpleObject, Clone)]
/// Download-client option used by paged queue and history filters.
pub struct DownloadClientFilterOptionPayload {
    /// Download-client ID.
    pub client_id: ID,
    /// Download-client name.
    pub client_name: String,
    /// Download-client provider type.
    pub client_type: String,
}

#[derive(SimpleObject, Clone)]
/// Result of one import operation, including decision and source/destination paths.
pub struct ImportResultPayload {
    /// Import record ID.
    pub import_id: ID,
    /// Final import decision.
    pub decision: ImportDecisionValue,
    /// Skip reason when the decision skipped the import, or null otherwise.
    pub skip_reason: Option<ImportSkipReasonValue>,
    /// Imported title ID, or null when no title was bound.
    pub title_id: Option<ID>,
    /// Source path examined by the import.
    pub source_path: String,
    /// Destination path written by the import, or null when no destination was written.
    pub dest_path: Option<String>,
    /// Error message, or null when the operation completed without an error.
    pub error_message: Option<String>,
    /// Why the import could not read its source, or null when that is not what
    /// failed.
    pub source_fault: Option<ImportSourceFaultValue>,
}

#[derive(SimpleObject, Clone)]
/// Persisted import record with lifecycle status, decision, IDs, and UTC timestamps.
pub struct ImportRecordPayload {
    /// Import record ID.
    pub id: ID,
    /// External system that supplied the import.
    pub source_system: String,
    /// Source-system reference identifying the download or item.
    pub source_ref: String,
    /// Source title, or null when unavailable.
    pub source_title: Option<String>,
    /// Media facet, or null when not yet classified.
    pub facet: Option<MediaFacetValue>,
    /// Import operation type.
    pub import_type: ImportTypeValue,
    /// Current import lifecycle status.
    pub status: ImportStatusValue,
    /// Error message, or null when no error is recorded.
    pub error_message: Option<String>,
    /// Import decision, or null before a decision is made.
    pub decision: Option<ImportDecisionValue>,
    /// Skip reason, or null when not skipped.
    pub skip_reason: Option<ImportSkipReasonValue>,
    /// Why the import could not read its source, or null when that is not what
    /// failed.
    pub source_fault: Option<ImportSourceFaultValue>,
    /// Bound title ID, or null when no title was selected.
    pub title_id: Option<ID>,
    /// Source path, or null when not recorded.
    pub source_path: Option<String>,
    /// Destination path, or null when no destination was produced.
    pub dest_path: Option<String>,
    /// UTC start time, or null before processing begins.
    pub started_at: Option<DateTime<Utc>>,
    /// UTC completion time, or null while incomplete.
    pub finished_at: Option<DateTime<Utc>>,
    /// UTC record creation time.
    pub created_at: DateTime<Utc>,
}

#[derive(InputObject)]
/// Requests retrying one import record, optionally supplying an archive password.
pub struct RetryImportInput {
    /// Import record ID to retry.
    pub import_id: ID,
    /// Optional password for an encrypted source archive.
    pub password: Option<String>,
}

#[derive(InputObject)]
/// Requests releasing the sources a completed import is holding.
pub struct ReleaseHeldImportSourcesInput {
    /// Completed import record ID whose held sources are released.
    pub import_id: ID,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Why a completed import kept its download's sources.
pub enum HeldImportSourcesReasonValue {
    /// Subtitle discovery or delivery is still pending.
    SubtitlesPending,
    /// The import finished, but removing its replaced sources did not.
    SourceCleanupIncomplete,
    /// The hold has no recorded reason.
    Unknown,
    /// Archive extraction failed; the unextracted archives were never imported.
    ArchiveExtractionFailed,
}

impl From<scryer_application::HeldSourcesReason> for HeldImportSourcesReasonValue {
    fn from(value: scryer_application::HeldSourcesReason) -> Self {
        use scryer_application::HeldSourcesReason as Reason;
        match value {
            Reason::SubtitlesPending => Self::SubtitlesPending,
            Reason::SourceCleanupIncomplete => Self::SourceCleanupIncomplete,
            Reason::Unknown => Self::Unknown,
            Reason::ArchiveExtractionFailed => Self::ArchiveExtractionFailed,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What the download client's removal policy does with the download after release.
pub enum HeldDownloadClientPolicyValue {
    /// The client removes the completed download.
    Removes,
    /// The client removes the completed download once its seeding requirements are met.
    RemovesAfterSeeding,
    /// The policy keeps the download, or no configured client can act on it.
    Keeps,
    /// The download's title could not be resolved, so the policy is unknown.
    Unknown,
}

impl From<scryer_application::HeldDownloadClientPolicy> for HeldDownloadClientPolicyValue {
    fn from(value: scryer_application::HeldDownloadClientPolicy) -> Self {
        use scryer_application::HeldDownloadClientPolicy as Policy;
        match value {
            Policy::Removes => Self::Removes,
            Policy::RemovesAfterSeeding => Self::RemovesAfterSeeding,
            Policy::Keeps => Self::Keeps,
            Policy::Unknown => Self::Unknown,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What releasing held sources did to the tracked download.
pub enum HeldImportSourcesSettlementValue {
    /// Verification proved the download complete; it is imported and the client's policy applies.
    Imported,
    /// Verification did not prove the download complete; it returned to import and nothing was cleaned up.
    AwaitingImport,
    /// The download was not blocked on the hold; its own workflow decides.
    Unchanged,
    /// The download is no longer tracked; it is settled when next observed.
    Untracked,
    /// The holds were released but the tracked download could not be reached; releasing again resumes.
    NotSettled,
    /// A held import may hold content never extracted or imported, and nothing proved every expected file imported; not marked imported, no retry scheduled and nothing cleaned up.
    Unproven,
}

impl From<scryer_application::HeldSourcesSettlement> for HeldImportSourcesSettlementValue {
    fn from(value: scryer_application::HeldSourcesSettlement) -> Self {
        use scryer_application::HeldSourcesSettlement as Settlement;
        match value {
            Settlement::Imported => Self::Imported,
            Settlement::AwaitingImport => Self::AwaitingImport,
            Settlement::Unchanged => Self::Unchanged,
            Settlement::Untracked => Self::Untracked,
            Settlement::NotSettled => Self::NotSettled,
            Settlement::Unproven => Self::Unproven,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Why a released import's extraction workspace was preserved.
pub enum HeldWorkspacePreservedValue {
    /// The workspace's ownership marker could not be authenticated.
    NotOwned,
    /// It contains a symlink, special file, unreadable entry, or too many entries.
    Unsafe,
    /// A video in it is not recorded, by its path, as imported by the import that owns it.
    HoldsUnimportedVideo,
    /// An unfinished import or open manual-import selection may still need it.
    InUse,
    /// What was imported from it could not be established.
    Unverified,
    /// Removal was attempted and the workspace remains.
    RemovalFailed,
    /// The download was not proven imported, so nothing of it was removed.
    DownloadNotImported,
}

impl From<scryer_application::HeldWorkspacePreserved> for HeldWorkspacePreservedValue {
    fn from(value: scryer_application::HeldWorkspacePreserved) -> Self {
        use scryer_application::HeldWorkspacePreserved as Preserved;
        match value {
            Preserved::NotOwned => Self::NotOwned,
            Preserved::Unsafe => Self::Unsafe,
            Preserved::HoldsUnimportedVideo => Self::HoldsUnimportedVideo,
            Preserved::InUse => Self::InUse,
            Preserved::Unverified => Self::Unverified,
            Preserved::RemovalFailed => Self::RemovalFailed,
            Preserved::DownloadNotImported => Self::DownloadNotImported,
        }
    }
}

#[derive(SimpleObject, Clone)]
/// Outcome of releasing a download's held sources.
pub struct HeldImportSourcesReleasedPayload {
    /// Import record ID the release was requested through.
    pub import_id: ID,
    /// Every import of the download whose hold was released.
    pub released_import_ids: Vec<ID>,
    /// What the release did to the tracked download.
    pub settlement: HeldImportSourcesSettlementValue,
    /// The download client's removal policy that now applies.
    pub client_policy: HeldDownloadClientPolicyValue,
    /// Whether every identified extraction workspace was removed and none could have been missed.
    pub workspace_removed: bool,
    /// Number of extraction workspaces removed.
    pub workspaces_removed: i32,
    /// Distinct reasons extraction workspaces were preserved; preserved workspaces are never removed later by inference.
    pub preserved_workspace_reasons: Vec<HeldWorkspacePreservedValue>,
    /// Whether a released import's workspaces could not be searched for in full; any not found are preserved.
    pub workspace_lookup_incomplete: bool,
}

impl From<scryer_application::HeldSourcesRelease> for HeldImportSourcesReleasedPayload {
    fn from(value: scryer_application::HeldSourcesRelease) -> Self {
        Self {
            workspace_removed: value.workspace_removed(),
            workspaces_removed: i32::try_from(value.workspaces_removed).unwrap_or(i32::MAX),
            import_id: value.import_id.into(),
            released_import_ids: value
                .released_import_ids
                .into_iter()
                .map(Into::into)
                .collect(),
            settlement: value.settlement.into(),
            client_policy: value.client_policy.into(),
            preserved_workspace_reasons: value
                .preserved_workspaces
                .into_iter()
                .map(Into::into)
                .collect(),
            workspace_lookup_incomplete: value.workspace_lookup_incomplete,
        }
    }
}

#[derive(SimpleObject, Clone)]
/// Held sources of a download the viewer may release.
pub struct HeldImportSourcesPayload {
    /// Completed import record ID the release is requested through.
    pub import_id: ID,
    /// Every import of the download the release covers.
    pub import_ids: Vec<ID>,
    /// Distinct titles those imports belong to.
    pub title_names: Vec<String>,
    /// The most severe reason the sources are held.
    pub reason: HeldImportSourcesReasonValue,
    /// What the download client's removal policy does with the download after release.
    pub client_policy: HeldDownloadClientPolicyValue,
}

impl From<scryer_application::HeldSourcesReleaseOffer> for HeldImportSourcesPayload {
    fn from(value: scryer_application::HeldSourcesReleaseOffer) -> Self {
        Self {
            import_id: value.import_id.into(),
            import_ids: value.import_ids.into_iter().map(Into::into).collect(),
            title_names: value.title_names,
            reason: value.reason.into(),
            client_policy: value.client_policy.into(),
        }
    }
}

#[derive(InputObject)]
/// Identifies a tracked download to ignore without deleting it from the download client.
pub struct IgnoreTrackedDownloadInput {
    /// Download-client ID, or null when the provider identity is sufficient.
    pub client_id: Option<ID>,
    /// Download-client provider type.
    pub client_type: String,
    /// Provider-issued download item ID.
    pub download_client_item_id: String,
}

#[derive(InputObject)]
/// Identifies a tracked download whose automatic import should run now instead of waiting out its retry backoff.
pub struct RetryTrackedDownloadImportInput {
    /// Download-client ID, or null when the provider identity is sufficient.
    pub client_id: Option<ID>,
    /// Download-client provider type.
    pub client_type: String,
    /// Provider-issued download item ID.
    pub download_client_item_id: String,
}

#[derive(InputObject)]
/// Marks a tracked download failed and optionally prevents reacquisition.
pub struct MarkTrackedDownloadFailedInput {
    /// Download-client ID, or null when the provider identity is sufficient.
    pub client_id: Option<ID>,
    /// Download-client provider type.
    pub client_type: String,
    /// Provider-issued download item ID.
    pub download_client_item_id: String,
    /// When true, suppress reacquisition after marking failure.
    pub skip_reacquire: Option<bool>,
}

#[derive(OneofObject, Clone)]
/// Union input selecting the acquisition scope of a tracked download.
pub enum QueueDownloadScopeInput {
    /// One target episode ID.
    Episode(ID),
    /// Multiple target episode IDs.
    EpisodeSet(Vec<ID>),
    /// One series-movie link ID.
    SeriesMovie(ID),
    /// One collection ID.
    Collection(ID),
    /// Whole-title marker; the boolean must indicate the title scope.
    Title(bool),
}

#[derive(InputObject)]
/// Assigns a tracked download to a title and an explicit acquisition scope.
pub struct AssignTrackedDownloadTitleInput {
    /// Download-client ID, or null when the provider identity is sufficient.
    pub client_id: Option<ID>,
    /// Download-client provider type.
    pub client_type: String,
    /// Provider-issued download item ID.
    pub download_client_item_id: String,
    /// Target title ID.
    pub title_id: ID,
    /// Target scope within the title.
    pub scope: QueueDownloadScopeInput,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Lifecycle of title hydration while a tracked download is being associated.
pub enum AddTitleHydrationStateValue {
    /// Hydration has been requested but is not complete.
    Pending,
    /// Hydration completed successfully.
    Complete,
    /// No hydration was needed.
    NotRequired,
}

#[derive(InputObject)]
/// Requests scanning one library and optionally supplies an import warmup session.
pub struct ScanLibraryInput {
    /// Target library ID.
    pub library_id: ID,
    /// Optional import warmup session ID to use during the scan.
    pub import_warmup_session_id: Option<ID>,
}

#[derive(SimpleObject, Clone)]
/// Counts produced by a library scan.
pub struct LibraryScanSummaryPayload {
    /// Number of files or records scanned.
    pub scanned: i32,
    /// Number matched to known titles.
    pub matched: i32,
    /// Number imported successfully.
    pub imported: i32,
    /// Number skipped by scan or import policy.
    pub skipped: i32,
    /// Number left unmatched.
    pub unmatched: i32,
    /// New files enriched from the current Arr file record.
    pub arr_files_direct: i32,
    /// New files enriched with linked Arr history.
    pub arr_files_from_history: i32,
    /// Files whose Arr evidence was skipped because it conflicted.
    pub arr_files_conflicted: i32,
}

#[derive(SimpleObject, Clone)]
/// Pending-import counts grouped by media facet.
pub struct PendingImportCountsPayload {
    /// Pending movie count.
    pub movie: i32,
    /// Pending series count.
    pub series: i32,
    /// Pending anime count.
    pub anime: i32,
}

#[derive(SimpleObject, Clone)]
/// Title-history event counts for one dashboard activity window.
pub struct ActivityWindowCountsPayload {
    /// Releases grabbed during the window.
    pub grabbed: i32,
    /// Existing files replaced by a better release during the window.
    pub upgraded: i32,
    /// Imports that completed during the window.
    pub imported: i32,
    /// Imports rejected as failed during the window; skipped imports are excluded.
    pub import_failed: i32,
    /// Downloads that failed during the window.
    pub download_failed: i32,
}

#[derive(SimpleObject, Clone)]
/// A trailing activity window together with the window immediately before it,
/// so callers can render each count with its period-over-period delta.
pub struct DashboardActivityStatsPayload {
    /// Counts for the trailing window ending at the time of the request.
    pub current: ActivityWindowCountsPayload,
    /// Counts for the equally long window immediately before the current one.
    pub previous: ActivityWindowCountsPayload,
}

/// A known reason a root folder's usage figures are those of another disk.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum StorageCapacityCaveatValue {
    /// The folder is shared from a Mac by Docker Desktop, whose VirtioFS file
    /// sharing reports the Mac's main disk for every shared folder, whatever
    /// disk the folder is on.
    DockerDesktopFileShare,
}

#[derive(SimpleObject, Clone)]
/// Filesystem usage of the volume backing one library root folder.
pub struct StorageRootUsagePayload {
    /// The root folder's id, used to attribute `rootBytes`; not exposed.
    #[graphql(skip)]
    pub root_id: String,
    /// Configured root-folder path as stored on the library.
    pub path: String,
    /// ID of the library that owns this root folder.
    pub library_id: ID,
    /// Name of the library that owns this root folder.
    pub library_name: String,
    /// Media facet of the library that owns this root folder.
    pub facet: MediaFacetValue,
    /// Bytes in use on the backing filesystem; null when it cannot be inspected.
    pub used_bytes: Option<Long>,
    /// Total bytes on the backing filesystem; null when it cannot be inspected.
    pub total_bytes: Option<Long>,
    /// Why the usage figures may be those of another disk; null when no such
    /// reason is known.
    pub capacity_caveat: Option<StorageCapacityCaveatValue>,
    /// Bytes of the tracked media files of the library that owns this root
    /// folder, across all of its root folders: the managed bytes its catalog
    /// reports. Read from the catalog, not the filesystem, and only when
    /// selected.
    pub library_bytes: Option<Long>,
    /// Bytes of the tracked media files of the owning library's titles that
    /// live in this root folder: this folder's part of `usedBytes`. A library
    /// with one root folder reports its whole `libraryBytes` here. Read from
    /// the catalog, not the filesystem, and only when selected.
    pub root_bytes: Option<Long>,
}

#[derive(SimpleObject, Clone)]
/// Media-request counts grouped by media facet.
pub struct MediaRequestCountsPayload {
    /// Movie request count.
    pub movie: i32,
    /// Series request count.
    pub series: i32,
    /// Anime request count.
    pub anime: i32,
}

#[derive(SimpleObject, Clone)]
/// Authorization-filtered counts used for application navigation indicators.
pub struct NavigationBadgeCountsPayload {
    /// Pending imports visible to the caller.
    pub pending_import_counts: PendingImportCountsPayload,
    /// Pending media requests visible to the caller.
    pub pending_media_request_counts: MediaRequestCountsPayload,
    /// Count of imports awaiting operator attention and visible to the caller.
    pub activity_import_count: i32,
    /// Count of available plugin updates visible to the caller.
    pub plugin_update_count: i32,
    /// Count of installed plugins blocked on this version of Scryer and visible to the caller.
    pub plugin_blocked_count: i32,
}

#[derive(SimpleObject, Clone)]
/// One metadata search attempt made while resolving a pending import.
pub struct PendingImportSearchAttemptPayload {
    /// Search query submitted.
    pub query: String,
    /// Number of metadata results returned.
    pub result_count: i32,
    /// Top result titles retained for diagnostics.
    pub top_results: Vec<String>,
    /// Human-readable attempt summary.
    pub summary: String,
}

/// Coarse bucket for why a pending import is awaiting resolution.
///
/// The free-text `reason` field remains the authoritative scanner code; this
/// enum is the stable grouping the dashboard filters on, so a new scanner code
/// surfaces as `OTHER` instead of breaking clients.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum PendingImportReasonClassValue {
    /// Metadata lookup returned no candidates to choose from.
    Unmatched,
    /// Metadata lookup returned candidates but none could be accepted automatically.
    Ambiguous,
    /// The file's media metadata could not be read, so its quality is unknown.
    QualityUnknown,
    /// Any other scanner reason, including parse and folder-ownership problems.
    Other,
}

#[derive(SimpleObject, Clone)]
/// One unmatched library item awaiting import resolution.
pub struct PendingImportItemPayload {
    /// Pending-import item ID.
    pub id: ID,
    /// Library ID containing the item.
    pub library_id: ID,
    /// Media facet inferred for the item.
    pub facet: MediaFacetValue,
    /// Current pending-import status.
    pub status: PendingImportStatusValue,
    /// Bound title ID, or null before resolution.
    pub title_id: Option<ID>,
    /// Bound title name, or null before resolution.
    pub title_name: Option<String>,
    /// Bound title slug, or null before resolution.
    pub title_slug: Option<String>,
    /// Folder currently owned by the bound title, or null before resolution.
    pub title_folder_path: Option<String>,
    /// Display name derived from the unmatched item.
    pub display_name: String,
    /// Full source path.
    pub path: String,
    /// Containing folder path, or null when not applicable.
    pub folder_path: Option<String>,
    /// Metadata query suggested for resolution.
    pub query: String,
    /// Parsed year hint, or null when unavailable.
    pub year_hint: Option<i32>,
    /// Explanation for the pending state.
    pub reason: String,
    /// Coarse bucket for `reason`, stable across scanner reason-code changes.
    pub reason_class: PendingImportReasonClassValue,
    /// Metadata search attempts made for this item.
    pub search_attempts: Vec<PendingImportSearchAttemptPayload>,
    /// Size of the pending file; null for folder items and unreadable files.
    pub size_bytes: Option<Long>,
    /// When the scanner first recorded this item.
    pub created_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
/// Offset-paginated pending-import connection.
pub struct PendingImportConnectionPayload {
    /// Items in the requested page; empty means no items matched.
    pub items: Vec<PendingImportItemPayload>,
    /// Total matching items before pagination.
    pub total_count: i32,
    /// Whether more matching items exist after this page.
    pub has_more: bool,
}

#[derive(InputObject)]
/// Resolves one pending import to a title and requested title metadata.
pub struct ResolvePendingImportInput {
    /// Pending-import item ID.
    pub pending_import_id: ID,
    /// Title metadata to associate with the item.
    pub title: AddTitleInput,
    /// Attach the item to a title that already carries this identity in the
    /// same library and facet instead of rejecting the request. Defaults to
    /// false, which keeps the "title already exists in this library" error.
    #[graphql(default = false)]
    pub attach_to_existing_title: bool,
}

#[derive(SimpleObject, Clone)]
/// Parsed file details and suggested episode bindings for a pending import.
pub struct PendingImportBindingFilePreviewPayload {
    /// Full file path.
    pub file_path: String,
    /// File name component.
    pub file_name: String,
    /// File size in bytes.
    pub size_bytes: Long,
    /// Parsed season number, or null when unavailable.
    pub parsed_season: Option<i32>,
    /// Parsed episode numbers; empty means none were detected.
    pub parsed_episodes: Vec<i32>,
    /// Parsed absolute episode numbers; empty means none were detected.
    pub parsed_absolute_numbers: Vec<i32>,
    /// Suggested episode IDs; empty means no suggestions were found.
    pub suggested_episode_ids: Vec<ID>,
}

#[derive(InputObject)]
/// Binds one pending import to an optional collection and episode IDs.
pub struct BindPendingImportInput {
    /// Pending-import item ID.
    pub pending_import_id: ID,
    /// Collection ID, or null when binding episodes directly.
    pub collection_id: Option<ID>,
    /// Episode IDs to bind; empty means no explicit episode list.
    pub episode_ids: Vec<ID>,
}

#[derive(InputObject)]
/// Chooses the Library numbering a title's held first-scan files follow.
pub struct ChoosePendingImportLibraryNumberingInput {
    /// Pending-import item ID; its reason is `library_layout_choice_required`.
    pub pending_import_id: ID,
    /// The Library numbering the files were named in.
    pub library_numbering: LibraryNumberingValue,
}

#[derive(SimpleObject, Clone)]
/// Result of ignoring one pending import.
pub struct IgnorePendingImportPayload {
    /// Pending-import item ID.
    pub id: ID,
    /// Status after the ignore operation.
    pub status: PendingImportStatusValue,
}

#[derive(SimpleObject, Clone)]
/// A pending import a batch ignore did not ignore, with the error ignoring it
/// alone would have returned.
pub struct IgnorePendingImportFailurePayload {
    /// Pending-import item ID as requested.
    pub id: ID,
    /// The error's message.
    pub message: String,
    /// The error's `code` extension.
    pub code: Option<String>,
    /// The error's `reason` extension, when it names one.
    pub reason: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Result of ignoring several pending imports, each in request order.
pub struct IgnorePendingImportsPayload {
    /// Pending imports now ignored.
    pub ignored: Vec<IgnorePendingImportPayload>,
    /// Pending imports that were not ignored.
    pub failed: Vec<IgnorePendingImportFailurePayload>,
}

#[derive(SimpleObject, Clone)]
/// Result of requesting cancellation for an acquisition search.
pub struct CancelAcquisitionSearchPayload {
    /// Acquisition-search job ID.
    pub id: ID,
    /// True when cancellation was accepted; false when the search was already terminal.
    pub accepted: bool,
}

#[derive(SimpleObject, Clone)]
/// Result of requesting cancellation for a library scan.
pub struct CancelLibraryScanPayload {
    /// Library-scan session ID.
    pub session_id: ID,
    /// True when cancellation was accepted; false when the scan was already terminal.
    pub accepted: bool,
}

#[derive(SimpleObject, Clone)]
/// What approving a bad-file report's delete-and-search would remove.
pub struct MediaIssueRecyclePreviewPayload {
    /// The files that are removed, and the fingerprint approval must send.
    pub preview: DeletePreviewPayload,
    /// `MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY` when the reported file's only
    /// other name is its copy in the download folder: approval must then set
    /// `recycleBothNames` to remove both names, or be cancelled. Null
    /// otherwise.
    pub hard_link_reason: Option<String>,
    /// True when the recycle bin is turned off, so the files are deleted for
    /// good. False when they go to the recycle bin.
    pub permanent: bool,
}

#[derive(SimpleObject, Clone)]
/// Read-only media deletion preview with confirmation and sample-path details.
pub struct DeletePreviewPayload {
    /// Stable preview fingerprint required to apply the same plan.
    pub fingerprint: String,
    /// Total files selected by the preview.
    pub total_file_count: i32,
    /// Selected media-file count.
    pub media_count: i32,
    /// Selected subtitle-file count.
    pub subtitle_count: i32,
    /// Selected image-file count.
    pub image_count: i32,
    /// Selected other-file count.
    pub other_count: i32,
    /// Selected directory count.
    pub directory_count: i32,
    /// Whether typed confirmation is required before applying the plan.
    pub requires_typed_confirmation: bool,
    /// Required confirmation text, or null when typed confirmation is not required.
    pub typed_confirmation_prompt: Option<String>,
    /// Human-readable preview target label.
    pub target_label: String,
    /// Sample paths from the selected files and directories.
    pub sample_paths: Vec<String>,
    /// Set when what this delete removes shares a film file with another
    /// title. A delete from disk then needs a `linkedFilmChoice`.
    pub linked_film: Option<LinkedFilmPreviewPayload>,
    /// Whether the recycle bin of the file's library root is turned on, so a
    /// delete may choose `RECYCLE`. Set only by `deleteMediaFilePreview` and
    /// `deleteMediaFilesPreview`; null for every other preview.
    pub recycle_bin_enabled: Option<bool>,
    /// What the delete does to monitoring when `stopMonitoring` is omitted, from
    /// the `afterFileDelete` setting of the file's library. Set only by
    /// `deleteMediaFilePreview`; null for every other preview.
    pub stop_monitoring_default: Option<StopMonitoringDefaultValue>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What a single media-file delete does with the file on disk.
pub enum MediaFileDisposalValue {
    /// Remove the file, its `.nfo` and its recorded subtitles for good.
    Permanent,
    /// Move the file into its library root's recycle bin, where it can be
    /// restored. Its `.nfo` and subtitles stay in place. Refused while the
    /// recycle bin is turned off.
    Recycle,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What a delete of a film file shared with another title does with the other title's name.
pub enum LinkedFilmChoiceValue {
    /// Remove this title's name only. The other title keeps its name and the bytes stay on disk.
    ThisNameOnly,
    /// Remove the other title's name too: the other title's film file goes and the other title stays.
    BothNames,
}

#[derive(InputObject, Clone)]
/// The other side a both-names delete also removes, with its confirmed preview fingerprint.
pub struct LinkedFilmOtherInput {
    /// The other title for a title delete (its film file is removed), or the other film file for a file delete.
    pub id: ID,
    /// Fingerprint of that side's own delete preview.
    pub preview_fingerprint: String,
}

#[derive(SimpleObject, Clone)]
/// A film file shared with other titles, as a delete preview shows it.
pub struct LinkedFilmPreviewPayload {
    /// The other titles of the pairs.
    pub others: Vec<LinkedFilmOtherPreviewPayload>,
    /// What `THIS_NAME_ONLY` removes.
    pub this_name_only: LinkedFilmRemovalPayload,
    /// What `BOTH_NAMES` removes.
    pub both_names: LinkedFilmRemovalPayload,
}

#[derive(SimpleObject, Clone)]
/// One other title of a pair in a delete preview.
pub struct LinkedFilmOtherPreviewPayload {
    /// The other title, or null when the actor cannot manage it.
    pub title_id: Option<ID>,
    /// The other title's name, or null when the actor cannot manage it.
    pub title_name: Option<String>,
    /// Whether the actor can remove the other title's name. When false only `THIS_NAME_ONLY` is offered.
    pub other_visible: bool,
    /// The other title's film file that `BOTH_NAMES` removes, or null when the actor cannot manage the other title or it holds no single film file.
    pub file_id: Option<ID>,
    /// Whether the two names hold one file right now, or null when the actor cannot manage the other title or it could not be read.
    pub bytes_shared: Option<bool>,
    /// Fingerprint to send back in `linkedFilmOthers` for `BOTH_NAMES`, or null when the other side cannot be removed.
    pub preview_fingerprint: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// The titles and paths one choice removes. A file delete keeps its titles.
pub struct LinkedFilmRemovalPayload {
    /// Titles deleted.
    pub title_ids: Vec<ID>,
    /// Paths removed (sampled for a title delete).
    pub paths: Vec<String>,
}

#[derive(SimpleObject, Clone)]
/// Per-title result within a multi-title deletion preview.
pub struct DeleteTitlePreviewResultPayload {
    /// Target title ID.
    pub title_id: ID,
    /// Deletion preview, or null when preview generation failed.
    pub preview: Option<DeletePreviewPayload>,
    /// Error message, or null when preview generation succeeded.
    pub error: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Combined deletion preview for multiple titles.
pub struct DeleteTitlesPreviewPayload {
    /// Aggregate preview across all successful title targets.
    pub preview: DeletePreviewPayload,
    /// Per-title results.
    pub items: Vec<DeleteTitlePreviewResultPayload>,
    /// Number of title targets that failed preview generation.
    pub failed_count: i32,
    /// Requested titles that share a film file with a title outside the request. When any is listed, a delete from disk needs one `linkedFilmChoice`.
    pub linked_film_title_ids: Vec<ID>,
    /// The other titles whose film file a `BOTH_NAMES` delete also removes; the other titles stay. `BOTH_NAMES` is offered only when every one is visible.
    pub linked_film_others: Vec<LinkedFilmOtherTitlePreviewPayload>,
    /// Whether a `BOTH_NAMES` delete, counting the other titles' film files, needs typed confirmation.
    pub both_names_requires_typed_confirmation: bool,
}

#[derive(SimpleObject, Clone)]
/// One other title whose film file a multi-title `BOTH_NAMES` delete also removes. The title stays.
pub struct LinkedFilmOtherTitlePreviewPayload {
    /// The other title, or null when the actor cannot manage it.
    pub title_id: Option<ID>,
    /// The other title's name, or null when the actor cannot manage it.
    pub title_name: Option<String>,
    /// Whether the actor can remove the other title's film file. When false only `THIS_NAME_ONLY` is offered.
    pub other_visible: bool,
    /// Files removing the other title's film file takes from disk, or null when hidden, when it holds more than one film file, or when its preview failed.
    pub file_count: Option<i32>,
    /// Bytes of the other title's film file, or null when hidden or when it holds more than one film file.
    pub size_bytes: Option<i64>,
    /// Film file preview fingerprint to send back in `linkedFilmOthers` for `BOTH_NAMES`, or null when the other film file cannot be removed.
    pub preview_fingerprint: Option<String>,
    /// The other title's film file, the id to send back with `previewFingerprint` in `linkedFilmOthers` for `BOTH_NAMES`; or null when hidden or when it holds more than one film file.
    pub file_id: Option<ID>,
}

#[derive(SimpleObject, Clone)]
/// Per-file result within a multi-episode media-file deletion preview.
pub struct DeleteEpisodeFilePreviewResultPayload {
    /// Media-file identity that would be deleted.
    pub file_id: ID,
    /// First requested episode the media file is linked to.
    pub episode_id: ID,
    /// Every requested episode the media file is linked to. A multi-episode
    /// file is deleted once but covers each of these episodes.
    pub episode_ids: Vec<ID>,
    /// Deletion preview for this file, or null when preview generation failed.
    pub preview: Option<DeletePreviewPayload>,
    /// Error message, or null when preview generation succeeded.
    pub error: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Combined deletion preview for the media files of several episodes of one title.
pub struct DeleteEpisodeFilesPreviewPayload {
    /// Aggregate preview across all resolved media files.
    pub preview: DeletePreviewPayload,
    /// Per-file results, ordered by media-file identity.
    pub items: Vec<DeleteEpisodeFilePreviewResultPayload>,
    /// Number of media files resolved from the requested episodes.
    pub file_count: i32,
    /// Number of media files that failed preview generation.
    pub failed_count: i32,
    /// What the delete does to monitoring when `stopMonitoring` is omitted, from
    /// the `afterFileDelete` setting of the libraries that hold the files.
    pub stop_monitoring_default: StopMonitoringDefaultValue,
}

#[derive(SimpleObject, Clone)]
/// Accepted media-file IDs and background job information for a multi-episode
/// media-file deletion request.
pub struct DeleteEpisodeFilesPayload {
    /// Background job run tracking the deletion work.
    pub job_run: JobRunPayload,
    /// Media-file identities accepted for processing.
    pub accepted_file_ids: Vec<ID>,
}

#[derive(SimpleObject, Clone)]
/// Per-file result within a bulk media-file deletion preview.
pub struct DeleteMediaFilePreviewResultPayload {
    /// Chosen media-file identity.
    pub file_id: ID,
    /// Title that holds the file, or null when the file was not found.
    pub title_id: Option<ID>,
    /// Deletion preview for this file, or null when the file is excluded.
    pub preview: Option<DeletePreviewPayload>,
    /// Why the delete leaves this file alone, or null when it is part of the delete.
    pub exclusion_reason: Option<MediaFileDeletionExclusionValue>,
}

#[derive(SimpleObject, Clone)]
/// Combined deletion preview for an explicit choice of media files.
pub struct DeleteMediaFilesPreviewPayload {
    /// Aggregate preview across the files that are part of the delete. Its
    /// fingerprint covers every chosen file, excluded ones included, and its
    /// `recycleBinEnabled` is true only when the recycle bin is turned on for
    /// every file that is part of the delete.
    pub preview: DeletePreviewPayload,
    /// Per-file results, ordered by media-file identity.
    pub items: Vec<DeleteMediaFilePreviewResultPayload>,
    /// Number of distinct media files chosen.
    pub file_count: i32,
    /// Number of chosen media files the delete leaves alone.
    pub failed_count: i32,
    /// What the delete does to monitoring when `stopMonitoring` is omitted, from
    /// the `afterFileDelete` setting of the libraries that hold the files.
    pub stop_monitoring_default: StopMonitoringDefaultValue,
}

#[derive(SimpleObject, Clone)]
/// One chosen media file a bulk delete leaves alone.
pub struct ExcludedMediaFilePayload {
    /// Chosen media-file identity.
    pub file_id: ID,
    /// Why the file is left alone.
    pub reason: MediaFileDeletionExclusionValue,
}

#[derive(SimpleObject, Clone)]
/// Accepted media-file IDs and background job information for a bulk
/// media-file deletion request.
pub struct DeleteMediaFilesPayload {
    /// Background job run tracking the deletion work.
    pub job_run: JobRunPayload,
    /// Media-file identities accepted for processing.
    pub accepted_file_ids: Vec<ID>,
    /// Chosen media files the delete leaves alone, each with the reason.
    pub excluded_files: Vec<ExcludedMediaFilePayload>,
}

#[derive(SimpleObject, Clone)]
/// Accepted title IDs and background job information for a deletion request.
pub struct DeleteTitlesPayload {
    /// Background job run tracking the deletion work.
    pub job_run: JobRunPayload,
    /// Title IDs accepted for processing.
    pub accepted_title_ids: Vec<ID>,
}

#[derive(SimpleObject, Clone)]
/// One media rename plan item with current and proposed paths and decision details.
pub struct MediaRenamePlanItemPayload {
    /// Collection ID, or null when not part of a collection.
    pub collection_id: Option<ID>,
    /// Series-movie link IDs associated with the item.
    pub series_movie_link_ids: Vec<ID>,
    /// Current filesystem path.
    pub current_path: String,
    /// Proposed filesystem path, or null when no rename is possible.
    pub proposed_path: Option<String>,
    /// Normalized filename, or null when metadata is insufficient.
    pub normalized_filename: Option<String>,
    /// Whether the proposed path collides with another path.
    pub collision: bool,
    /// Machine-readable reason for the plan decision.
    pub reason_code: String,
    /// Planned write action.
    pub write_action: String,
    /// Source file size in bytes, or null when unavailable.
    pub source_size_bytes: Option<Long>,
    /// Source modification time as Unix milliseconds, or null when unavailable.
    pub source_mtime_unix_ms: Option<Long>,
    /// Episodes of this file, set when the item is skipped because another
    /// episode's file of the same title sits at its destination.
    pub collision_episode_ids: Vec<ID>,
    /// Episodes of the file already at the destination, set with
    /// `collisionEpisodeIds`.
    pub collision_occupant_episode_ids: Vec<ID>,
}

#[derive(SimpleObject, Clone)]
/// Effective language and root-relative title placement used by a rename preview.
pub struct MediaRenameNamingContextPayload {
    /// Title whose folder is being previewed.
    pub title_id: ID,
    /// Metadata language used for language-sensitive naming tokens.
    pub language: String,
    /// Current title folder relative to its root, or null when no valid folder is recorded.
    pub current_relative_path: Option<String>,
    /// Complete proposed title folder relative to its root.
    pub proposed_relative_path: String,
    /// Whether the organizing directories above this title folder change.
    pub organizing_folder_changed: bool,
}

#[derive(SimpleObject, Clone)]
/// Read-only media rename plan and stable fingerprint for later application.
pub struct MediaRenamePlanPayload {
    /// Media facet covered by the plan.
    pub facet: MediaFacetValue,
    /// Target title ID, or null when the plan covers the whole facet.
    pub title_id: Option<ID>,
    /// Rename template used to generate proposed paths.
    pub template: String,
    /// Collision policy used by the plan.
    pub collision_policy: RenameCollisionPolicyValue,
    /// Missing-metadata policy used by the plan.
    pub missing_metadata_policy: RenameMissingMetadataPolicyValue,
    /// Stable fingerprint required to apply this exact plan.
    pub fingerprint: String,
    /// Total plan-item count.
    pub total: i32,
    /// Number of items eligible for rename.
    pub renamable: i32,
    /// Number of items already matching the desired path.
    pub noop: i32,
    /// Number of collision items.
    pub conflicts: i32,
    /// Number of items with planning errors.
    pub errors: i32,
    /// Number of titles with nothing to move whose recorded folder is not a
    /// title folder; applying the plan records the planned folder for them.
    pub folder_repairs: i32,
    /// Per-title naming language and complete relative folder placement.
    pub naming_context: Vec<MediaRenameNamingContextPayload>,
    /// Number of titles whose organizing directories change in this plan.
    pub organizing_folder_changes: i32,
    /// Plan items in deterministic service order.
    pub items: Vec<MediaRenamePlanItemPayload>,
}

#[derive(SimpleObject, Clone)]
/// Result for one applied media rename plan item.
pub struct MediaRenameApplyItemPayload {
    /// Collection ID, or null when not part of a collection.
    pub collection_id: Option<ID>,
    /// Series-movie link IDs associated with the item.
    pub series_movie_link_ids: Vec<ID>,
    /// Path before the apply operation.
    pub current_path: String,
    /// Planned path, or null when no rename was proposed.
    pub proposed_path: Option<String>,
    /// Final path after application, or null when not moved.
    pub final_path: Option<String>,
    /// Write action attempted.
    pub write_action: String,
    /// Apply status.
    pub status: String,
    /// Machine-readable reason for the outcome.
    pub reason_code: String,
    /// Error message, or null when the item succeeded or was skipped without error.
    pub error_message: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Aggregate result of applying a previously generated rename plan.
pub struct MediaRenameApplyPayload {
    /// Fingerprint of the plan that was applied.
    pub plan_fingerprint: String,
    /// Total plan-item count.
    pub total: i32,
    /// Number of items applied.
    pub applied: i32,
    /// Number of items skipped.
    pub skipped: i32,
    /// Number of items that failed.
    pub failed: i32,
    /// Per-item apply results.
    pub items: Vec<MediaRenameApplyItemPayload>,
}

#[derive(InputObject, Clone)]
/// An external identifier supplied with a title or media request.
pub struct ExternalIdInput {
    /// Provider namespace for the identifier, such as TVDB or IMDb.
    pub source: String,
    /// Entity kind the identifier names at that source, such as `movie`,
    /// `series`, `anime` or `title`. Omit it when the kind is unknown: the
    /// identifier then matches a stored id of any kind.
    pub kind: Option<String>,
    /// Provider-issued identifier value.
    pub value: String,
}

impl ExternalIdInput {
    /// Convert to the domain id, preserving the caller-supplied entity kind.
    ///
    /// Dropping `kind` here would hand the title store a wildcard id: a movie
    /// id whose source/value already exists on a series would resolve to that
    /// series instead of creating a distinct title, and the input would read
    /// back with a null kind.
    pub fn into_domain(self) -> scryer_domain::ExternalId {
        match self.kind {
            Some(kind) => scryer_domain::ExternalId::with_kind(self.source, kind, self.value),
            None => scryer_domain::ExternalId::new(self.source, self.value),
        }
    }
}

#[derive(InputObject, Clone)]
/// Optional title settings used when creating or updating a title.
pub struct TitleOptionsInput {
    /// Movie minimum availability override; omission preserves it, null clears it so the movie inherits its library's threshold and then the Movie facet's, and a value replaces it. Only the threshold is set per title: the release market and delay come from the library or the Movie facet. Other facets reject this field.
    pub min_availability: MaybeUndefined<String>,
    /// Search-language override: omitted preserves, null inherits the library, empty searches only the primary name and custom aliases.
    pub search_languages: MaybeUndefined<Vec<String>>,
    /// User-owned search aliases: omitted preserves, null or empty clears. Metadata refresh preserves these aliases.
    pub search_aliases: MaybeUndefined<Vec<String>>,
    /// Quality profile identity; omission preserves the current value, null clears it, and a value replaces it.
    pub quality_profile_id: MaybeUndefined<ID>,
    /// Root-folder identity used when a title is created; omission preserves the current value, null clears it, and a value replaces it. Changing the root of an existing title that has tracked files is refused: preview the change with locationOperationPreview and run it with startLocationOperation.
    #[graphql(
        deprecation = "Retired for existing titles with tracked files: use locationOperationPreview and startLocationOperation to move a title. Still accepted at title creation and for titles with no tracked files."
    )]
    pub root_folder_id: MaybeUndefined<ID>,
    /// Monitoring policy; omission preserves the current value, null clears it, and a value replaces it.
    pub monitor_type: MaybeUndefined<MonitorTypeValue>,
    /// Whether season folders are used for Series or Anime; omission preserves the current value, null clears it, and a value replaces it. Movies reject this field.
    pub use_season_folders: MaybeUndefined<bool>,
    /// Metadata language; omission preserves the current value, null clears it, and a value replaces it.
    pub metadata_language: MaybeUndefined<String>,
    /// Whether specials are monitored; omission preserves the current value, null clears it, and a value replaces it.
    pub monitor_specials: MaybeUndefined<bool>,
    /// Whether inter-season movies are monitored; omission preserves the current value, null clears it, and a value replaces it.
    pub inter_season_movies: MaybeUndefined<bool>,
    /// Filler policy; omission preserves the current value, null clears it, and a value replaces it.
    pub filler_policy: MaybeUndefined<FillerPolicyValue>,
    /// Recap policy; omission preserves the current value, null clears it, and a value replaces it.
    pub recap_policy: MaybeUndefined<RecapPolicyValue>,
    /// Which episode numbering this title's releases are read in; omission preserves the current value, null clears it (back to `AUTO`), and a value replaces it. Movies reject this field.
    pub release_numbering: MaybeUndefined<ReleaseNumberingValue>,
    /// How this title's episodes are laid out in the library; omission preserves the current value, null clears it (back to `OFFICIAL`), and a value replaces it. Independent of `releaseNumbering`, which only governs how release names are read. Movies reject this field with `INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED`.
    pub library_numbering: MaybeUndefined<LibraryNumberingValue>,
    /// Seasons and series movies to monitor under `ADVANCED`; omission preserves the current selection, null clears it, and a value replaces it. Required with `ADVANCED`, and rejected for movies.
    pub monitor_selection: MaybeUndefined<MonitorSelectionInput>,
    /// The title's own required audio languages; omission preserves them, null clears them so the title inherits its library's and then its facet's, an empty list requires no language, and a value replaces them. The `original` token stands for the title's original language. An unknown code is refused with `SETTINGS_AUDIO_LANGUAGE_UNKNOWN`. Needs the Manage titles grant, as `setTitleRequiredAudio` does.
    pub required_audio_languages: MaybeUndefined<Vec<String>>,
    /// The title's own preferred audio languages, in order; omission preserves them, null or an empty list clears them so the title inherits its library's and then its facet's, and a value replaces them. The `original` token stands for the title's original language. An unknown code is refused with `SETTINGS_AUDIO_LANGUAGE_UNKNOWN`.
    pub preferred_audio_languages: MaybeUndefined<Vec<String>>,
}

#[derive(InputObject, Clone)]
/// Metadata and acquisition settings for creating a title.
pub struct AddTitleInput {
    /// Display name of the title.
    pub name: String,
    /// Media facet, such as movie, series, or anime.
    pub facet: MediaFacetValue,
    /// Library identity receiving the title; null lets the server resolve the default behavior.
    pub library_id: Option<ID>,
    /// Whether the title starts monitored.
    pub monitored: bool,
    /// Tag values attached to the title.
    pub tags: Vec<String>,
    /// Optional title settings to apply at creation.
    pub options: Option<TitleOptionsInput>,
    /// External provider identifiers for the title.
    pub external_ids: Option<Vec<ExternalIdInput>>,
    /// SMG canonical movie title ID, when supplied by metadata search.
    pub smg_id: Option<i64>,
    /// TVDB title ID, when supplied by metadata search.
    pub tvdb_id: Option<String>,
    /// TMDB title ID, when supplied by metadata search.
    pub tmdb_id: Option<i64>,
    /// IMDb title ID, when supplied by metadata search.
    pub imdb_id: Option<String>,
    /// Download source locator, such as an NZB URL or magnet URI, used when queuing the title.
    pub source_hint: Option<String>,
    /// Optional source category for the title.
    pub source_kind: Option<DownloadSourceKindValue>,
    /// Optional source release title.
    pub source_title: Option<String>,
    /// Optional minimum availability value used by acquisition logic.
    pub min_availability: Option<String>,
    // Non-artwork metadata fields supplied from the search result.
    // Poster and fanart URLs are sourced from server-side SMG metadata.
    /// Release year when known.
    pub year: Option<i32>,
    /// Plot summary when known.
    pub overview: Option<String>,
    /// Sort key for title ordering.
    pub sort_title: Option<String>,
    /// URL-safe title slug.
    pub slug: Option<String>,
    /// Runtime in minutes.
    pub runtime_minutes: Option<i32>,
    /// Metadata language code.
    pub language: Option<String>,
    /// Provider content-status label.
    pub content_status: Option<String>,
    /// For a movie: a series movie of the same film to share one file with
    /// through a hard link once the title exists. A refusal does not undo the
    /// add; it comes back in `linkRefusal`.
    pub link_same_film: Option<ID>,
    /// Keys of the library's added quality profiles to switch off for the
    /// title this add creates. Omitted or null keeps them all on. A list needs
    /// Manage Library on the library or the catalog settings permission. The
    /// main quality profile cannot be switched off: a key the library does not
    /// add is refused with `PROFILE_SLOTS_UNKNOWN_KEY`, and an empty or
    /// malformed key with `PROFILE_SLOTS_INVALID_KEY`. A title already in the
    /// library keeps its own choices.
    pub disabled_quality_profile_keys: Option<Vec<String>>,
}

#[derive(InputObject)]
/// Candidate mappings selected from a manual-import preview.
pub struct QueueManualImportInput {
    /// Manual-import selection identity.
    pub selection_id: ID,
    /// File mappings to enqueue for import.
    pub files: Vec<ManualImportCandidateMappingInput>,
}

#[derive(InputObject)]
/// Download identity used to build a manual-import preview.
pub struct BeginManualImportSelectionInput {
    /// Configured download-client identity.
    pub client_id: ID,
    /// Download-client provider type.
    pub client_type: String,
    /// Provider-specific download item identity.
    pub download_client_item_id: String,
    /// Title identity used to suggest import targets.
    pub title_id: ID,
    /// Explicitly extract an archive-only download before building the preview.
    pub extract_archives: Option<bool>,
}

#[derive(InputObject, Clone)]
/// Scope and mode for previewing media file renames.
pub struct MediaRenamePreviewInput {
    /// Facet whose paths are previewed.
    pub facet: MediaFacetValue,
    /// Optional title identity; null previews the full facet scope.
    pub title_id: Option<ID>,
    /// Whether to calculate changes without applying them; omission uses the resolver default.
    pub dry_run: Option<bool>,
    /// Whether to return only the items counted by `renamable`; counts and fingerprint still describe the whole plan.
    pub renamable_only: Option<bool>,
    /// Maximum number of `items` returned; counts and fingerprint still describe the whole plan.
    pub max_items: Option<i32>,
}

#[derive(InputObject, Clone)]
/// Titles whose files should be renamed in the background.
pub struct RenameTitlesInput {
    /// Facet shared by every requested title.
    pub facet: MediaFacetValue,
    /// Titles to rename; each is locked until the job finishes with it.
    pub title_ids: Vec<ID>,
}

#[derive(SimpleObject, Clone)]
/// Accepted rename work and the job run tracking it.
pub struct RenameTitlesPayload {
    /// Background job run tracking the rename work.
    pub job_run: JobRunPayload,
    /// Title IDs accepted for processing.
    pub accepted_title_ids: Vec<ID>,
}

#[derive(InputObject, Clone)]
/// Scope and mode for previewing renames across several titles at once.
pub struct MediaRenamePreviewBulkInput {
    /// Facet shared by every requested title.
    pub facet: MediaFacetValue,
    /// Titles whose rename plans are returned, in the order supplied.
    pub title_ids: Vec<ID>,
    /// Whether to return only the items counted by `renamable`; counts and fingerprint still describe the whole plan.
    pub renamable_only: Option<bool>,
    /// Maximum number of `items` returned across all plans; counts and fingerprints still describe the whole plan.
    pub max_items: Option<i32>,
}

#[derive(InputObject, Clone)]
/// Idempotent request to apply a title's rename plan.
pub struct MediaRenameApplyInput {
    /// Facet containing the title.
    pub facet: MediaFacetValue,
    /// Title identity whose rename plan is applied.
    pub title_id: ID,
    /// Preview fingerprint required to ensure the plan is current.
    pub fingerprint: String,
    /// Optional caller key preventing duplicate application of the same request.
    pub idempotency_key: Option<String>,
}

#[derive(InputObject, Clone)]
/// A title and the Library numbering it would switch to, for previewing the
/// rename that switch applies.
pub struct LibraryNumberingSwitchPreviewInput {
    /// Facet containing the title; series or anime.
    pub facet: MediaFacetValue,
    /// Title whose numbering would change.
    pub title_id: ID,
    /// The Library numbering to preview.
    pub library_numbering: LibraryNumberingValue,
    /// Whether to return only the items counted by `renamable`; counts and fingerprint still describe the whole plan.
    pub renamable_only: Option<bool>,
    /// Maximum number of `items` returned; counts and fingerprint still describe the whole plan.
    pub max_items: Option<i32>,
}

#[derive(InputObject, Clone)]
/// Change a title's Library numbering together with the rename that moves its
/// files to it.
pub struct SwitchLibraryNumberingInput {
    /// Facet containing the title; series or anime.
    pub facet: MediaFacetValue,
    /// Title whose numbering changes.
    pub title_id: ID,
    /// The Library numbering to save.
    pub library_numbering: LibraryNumberingValue,
    /// Fingerprint of the `libraryNumberingSwitchPreview` plan being applied.
    /// Ignored for a title without files, which is saved with no rename.
    pub fingerprint: String,
}

#[derive(InputObject, Clone)]
/// Idempotent request to apply a bulk rename plan.
pub struct MediaRenameBulkApplyInput {
    /// Facet containing the titles.
    pub facet: MediaFacetValue,
    /// Preview fingerprint required to ensure the plan is current.
    pub fingerprint: String,
    /// Optional caller key preventing duplicate application of the same request.
    pub idempotency_key: Option<String>,
}

#[derive(InputObject)]
/// Destructive deletion request for one title.
pub struct DeleteTitleInput {
    /// Title identity to delete.
    pub title_id: ID,
    /// Whether associated media files are removed from disk.
    pub delete_files_on_disk: Option<bool>,
    /// Preview fingerprint required to confirm the current deletion target.
    pub preview_fingerprint: Option<String>,
    /// Required typed confirmation for destructive deletion.
    pub typed_confirmation: Option<String>,
    /// What to do with another title's name for a shared film file. Required to delete from disk when the preview has `linkedFilm`.
    pub linked_film_choice: Option<LinkedFilmChoiceValue>,
    /// For `BOTH_NAMES`: each other side and its confirmed preview fingerprint.
    pub linked_film_others: Option<Vec<LinkedFilmOtherInput>>,
}

#[derive(SimpleObject, Clone)]
/// Identity returned after deleting a title.
pub struct DeleteTitlePayload {
    /// Deleted title identity.
    pub id: async_graphql::ID,
}

#[derive(InputObject)]
/// Destructive deletion request for multiple titles.
pub struct DeleteTitlesInput {
    /// Title deletion items with per-title preview fingerprints.
    pub items: Vec<DeleteTitlesItemInput>,
    /// Whether associated media files are removed from disk.
    pub delete_files_on_disk: Option<bool>,
    /// Required typed confirmation for destructive deletion.
    pub typed_confirmation: Option<String>,
    /// What to do with another title's name for a shared film file. Required to delete from disk when the preview has `linkedFilm`.
    pub linked_film_choice: Option<LinkedFilmChoiceValue>,
    /// For `BOTH_NAMES`: each other side and its confirmed preview fingerprint.
    pub linked_film_others: Option<Vec<LinkedFilmOtherInput>>,
}

#[derive(InputObject)]
/// One title identity and its preview fingerprint for bulk deletion.
pub struct DeleteTitlesItemInput {
    /// Title identity to delete.
    pub title_id: ID,
    /// Preview fingerprint required to confirm this title's current deletion target.
    pub preview_fingerprint: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Identity returned after clearing a title release blocklist entry.
pub struct ClearTitleReleaseBlocklistEntryPayload {
    /// Cleared release-blocklist entry identity.
    pub id: async_graphql::ID,
}

#[derive(InputObject)]
/// Input for generating deletion previews for selected titles.
pub struct DeleteTitlesPreviewInput {
    /// Title identities to include in the preview.
    pub title_ids: Vec<ID>,
}

#[derive(InputObject)]
/// Input for previewing deletion of the media files of selected episodes.
pub struct DeleteEpisodeFilesPreviewInput {
    /// Title identity owning the episodes.
    pub title_id: ID,
    /// Episode identities whose media files would be deleted.
    pub episode_ids: Vec<ID>,
}

#[derive(InputObject)]
/// Input for previewing deletion of an explicit choice of media files.
pub struct DeleteMediaFilesPreviewInput {
    /// Media-file identities to delete, 1 to 500, all of titles of one facet.
    pub file_ids: Vec<ID>,
}

#[derive(InputObject)]
/// Destructive deletion request for an explicit choice of media files.
pub struct DeleteMediaFilesInput {
    /// Media-file identities to delete, 1 to 500, all of titles of one facet.
    pub file_ids: Vec<ID>,
    /// Whether the files are removed from disk.
    pub delete_from_disk: Option<bool>,
    /// Aggregate preview fingerprint required to confirm the current deletion target.
    pub preview_fingerprint: Option<String>,
    /// Required typed confirmation for large destructive deletions.
    pub typed_confirmation: Option<String>,
    /// What a delete from disk does with the files. Omitted means `PERMANENT`.
    pub disposal: Option<MediaFileDisposalValue>,
    /// Whether to stop monitoring what the files belonged to: true stops, false
    /// keeps, omitted or null follows each library's `afterFileDelete` setting.
    /// Applies to files removed from disk.
    pub stop_monitoring: Option<bool>,
}

#[derive(InputObject)]
/// Destructive deletion request for the media files of selected episodes.
pub struct DeleteEpisodeFilesInput {
    /// Title identity owning the episodes.
    pub title_id: ID,
    /// Episode identities whose media files are deleted.
    pub episode_ids: Vec<ID>,
    /// Whether the files are removed from disk.
    pub delete_from_disk: Option<bool>,
    /// Aggregate preview fingerprint required to confirm the current deletion target.
    pub preview_fingerprint: Option<String>,
    /// Required typed confirmation for large destructive deletions.
    pub typed_confirmation: Option<String>,
    /// Whether to stop monitoring what the files belonged to: true stops, false
    /// keeps, omitted or null follows each library's `afterFileDelete` setting.
    /// Applies to files removed from disk.
    pub stop_monitoring: Option<bool>,
}

#[derive(InputObject)]
/// Monitoring state change for a title.
pub struct SetTitleMonitoredInput {
    /// Title identity to update.
    pub title_id: ID,
    /// Whether the title is monitored.
    pub monitored: bool,
}

#[derive(InputObject)]
/// Patch for title metadata and settings.
pub struct UpdateTitleInput {
    /// Title identity to patch.
    pub title_id: ID,
    /// Replacement title name; omission preserves it.
    pub name: Option<String>,
    /// Replacement facet; omission preserves it.
    pub facet: Option<MediaFacetValue>,
    /// Replacement tag list; omission preserves it and an empty list clears tags.
    pub tags: Option<Vec<String>>,
    /// Optional title settings patch.
    pub options: Option<TitleOptionsInput>,
}

#[derive(InputObject)]
/// User-tag additions and removals applied across a set of titles.
pub struct UpdateTitleTagsInput {
    /// Titles to patch. Every title's library is checked before the first write, so a set containing one title the caller cannot manage changes nothing.
    pub title_ids: Vec<ID>,
    /// Labels to add. Each must already be defined in the title-tag registry, and reserved `scryer:` entries are rejected.
    pub add: Option<Vec<String>>,
    /// Labels to remove. A label the registry no longer defines may still be removed, so a deleted tag can always be cleared off a title.
    pub remove: Option<Vec<String>>,
}

#[derive(InputObject)]
/// User-tag additions and removals applied across a set of series movies.
pub struct UpdateSeriesMovieTagsInput {
    /// Series-movie links to patch. Each link's series is checked for title-management rights before the first write, so a set spanning a library the caller cannot manage changes nothing.
    pub series_movie_link_ids: Vec<ID>,
    /// Labels to add. Each must already be defined in the title-tag registry, and reserved `scryer:` entries are rejected.
    pub add: Option<Vec<String>>,
    /// Labels to remove. A label the registry no longer defines may still be removed, so a deleted tag can always be cleared off a series movie.
    pub remove: Option<Vec<String>>,
}

#[derive(InputObject)]
/// Primary-file assignment for a movie title.
pub struct SetPrimaryMovieFileInput {
    /// Movie title identity.
    pub title_id: ID,
    /// Media-file identity to make primary.
    pub file_id: ID,
    /// Episode the file becomes primary for. A file that holds several
    /// episodes takes its role per episode; without it, the file's first
    /// linked episode is used.
    pub episode_id: Option<ID>,
}

#[derive(InputObject)]
/// External metadata identity used to repair a title match.
pub struct FixTitleMatchInput {
    /// Title identity to rematch.
    pub title_id: ID,
    /// TVDB identity to associate with the title. Required for Series and Anime.
    pub tvdb_id: Option<String>,
    /// SMG canonical movie title ID to associate with a Movie title.
    pub smg_id: Option<i64>,
}

#[derive(InputObject, Clone)]
/// Monitoring state change for a collection.
pub struct SetCollectionMonitoredInput {
    /// Collection identity to update.
    pub collection_id: ID,
    /// Whether the collection is monitored.
    pub monitored: bool,
}

#[derive(InputObject, Clone)]
/// Monitoring state change for an episode.
pub struct SetEpisodeMonitoredInput {
    /// Episode identity to update.
    pub episode_id: ID,
    /// Whether the episode is monitored.
    pub monitored: bool,
}

#[derive(InputObject, Clone)]
/// Monitoring state change for several episodes at once.
pub struct SetEpisodesMonitoredInput {
    /// Episode identities to update. A repeated id counts once.
    pub episode_ids: Vec<ID>,
    /// Whether the episodes are monitored.
    pub monitored: bool,
}

#[derive(InputObject, Clone)]
/// Pair a series movie with the movie title of the same film so the two share one file through a hard link.
pub struct LinkSameFilmFilesInput {
    /// Series movie that tracks the film inside the show.
    pub series_movie_link_id: ID,
    /// Movie title of the same film.
    pub movie_title_id: ID,
}

#[derive(InputObject, Clone)]
/// Stop pairing a series movie with its movie title. Both names and the bytes stay.
pub struct UnlinkSameFilmFilesInput {
    /// Series movie whose pair is stopped.
    pub series_movie_link_id: ID,
}

#[derive(SimpleObject, Clone)]
/// A series movie a movie about to be added could share its film file with.
pub struct FilmLinkAddCandidatePayload {
    /// Series movie that tracks the film.
    pub series_movie_link_id: ID,
    /// Show that holds the series movie.
    pub series_title_id: ID,
    /// Name of the show.
    pub series_title_name: String,
    /// Facet of the show.
    pub series_facet: MediaFacetValue,
    /// Whether the show and the chosen root sit on one volume, where a hard link can be made.
    pub shares_volume: bool,
}

#[derive(InputObject, Clone)]
/// Monitoring state change for a series-movie link.
pub struct SetSeriesMovieMonitoredInput {
    /// Series-movie link identity to update.
    pub series_movie_link_id: ID,
    /// Whether the linked movie is monitored.
    pub monitored: bool,
}

#[derive(InputObject, Clone)]
/// New library root path and default marker.
pub struct CreateLibraryRootInput {
    /// Absolute filesystem path for the root.
    pub path: String,
    /// Whether this root is the library default.
    pub is_default: bool,
}

#[derive(InputObject, Clone)]
/// Replacement library root path and default marker.
pub struct UpdateLibraryRootInput {
    /// Id of the stored root this entry edits. Stored roots are identified by
    /// this id and must carry it; a root keeps its identity, and the titles under
    /// it keep their root, when its path changes under the same id. A root
    /// without an id is a new root, and a root without an id at a stored root's
    /// path is refused.
    pub id: Option<ID>,
    /// Absolute filesystem path for the root.
    pub path: String,
    /// Whether this root is the library default.
    pub is_default: bool,
}

#[derive(InputObject, Clone)]
/// New media library definition.
pub struct CreateLibraryInput {
    /// Media facet stored in the library.
    pub facet: MediaFacetValue,
    /// Library display name.
    pub name: String,
    /// Root paths owned by the library.
    pub roots: Vec<CreateLibraryRootInput>,
    /// Optional library acquisition and import settings.
    pub settings: Option<LibrarySettingsInput>,
}

#[derive(InputObject, Clone)]
/// Patch for an existing media library.
pub struct UpdateLibraryInput {
    /// Library identity to patch.
    pub library_id: ID,
    /// Replacement display name; omission preserves it.
    pub name: Option<String>,
    /// Replacement root list; omission preserves roots and an empty list clears them when valid.
    pub roots: Option<Vec<UpdateLibraryRootInput>>,
    /// Ids of the stored roots `roots` drops. Must name exactly the roots the edit removes; ignored when `roots` is omitted.
    pub removed_root_ids: Option<Vec<ID>>,
    /// Optional replacement library settings.
    pub settings: Option<LibrarySettingsInput>,
}

#[derive(InputObject, Clone)]
/// Turns the background full-hash job on or off for one library.
pub struct SetLibraryFullHashBackfillInput {
    /// Library identity to change.
    pub library_id: ID,
    /// Whether the background full-hash job reads this library's files. Off, a file's full hash is read only when something needs it.
    pub enabled: bool,
}

#[derive(InputObject, Clone)]
/// Acquisition, import, routing, and filesystem settings for a library.
pub struct LibrarySettingsInput {
    /// Ordered release-search languages, independent of metadata and audio.
    pub search_languages: Option<Vec<String>>,
    /// Required audio-language codes; use `original` to resolve per title.
    pub required_audio_languages: Option<Vec<String>>,
    /// Ordered preferred audio-language codes; null or empty inherits the facet's.
    pub preferred_audio_languages: Option<Vec<String>>,
    /// Optional audio-language codes; null or empty inherits the facet's.
    pub optional_audio_languages: Option<Vec<String>>,
    /// Whether a file missing optional languages stays an upgrade target; null inherits the facet's.
    pub optional_audio_languages_keep_searching: Option<bool>,
    /// Metadata language override; null inherits the global default.
    pub metadata_language: Option<String>,
    /// Whether episodic titles use season folders; null inherits the facet setting.
    pub use_season_folders: Option<bool>,
    /// Initial monitoring choice for new Add/Request dialogs; null restores the built-in default.
    pub default_monitor_type: Option<String>,
    /// Defined tag labels every title added to this library is given, by hand,
    /// from a list or by approving a request; null or empty clears them. A
    /// label the registry does not define is refused with
    /// `CATALOG_NOT_DEFINED_TAG`.
    pub default_title_tags: Option<Vec<String>>,
    /// Default quality profile identity.
    pub quality_profile_id: Option<ID>,
    /// Quality profile identities allowed for requests.
    pub request_quality_profile_ids: Option<Vec<ID>>,
    /// Scoring persona applied by default.
    pub scoring_persona: Option<ScoringPersonaValue>,
    /// Filler monitoring policy.
    pub filler_policy: Option<FillerPolicyValue>,
    /// Recap monitoring policy.
    pub recap_policy: Option<RecapPolicyValue>,
    /// Whether specials are monitored.
    pub monitor_specials: Option<bool>,
    /// Whether inter-season movies are monitored.
    pub inter_season_movies: Option<bool>,
    /// Whether filler movies are monitored.
    pub monitor_filler_movies: Option<bool>,
    /// Whether NFO metadata is written during import.
    pub nfo_write_on_import: Option<bool>,
    /// Whether Plex match metadata is written during import.
    pub plexmatch_write_on_import: Option<bool>,
    /// Import mode used for library files.
    pub import_mode: Option<ImportModeValue>,
    /// What deleting a library file does to monitoring; null means inherit.
    pub after_file_delete: Option<AfterFileDeleteValue>,
    /// Whether Linux ownership and mode changes are applied.
    pub set_permissions_linux: Option<bool>,
    /// File chmod mode in numeric or accepted symbolic notation.
    pub file_chmod: Option<String>,
    /// Folder chmod mode in numeric or accepted symbolic notation.
    pub folder_chmod: Option<String>,
    /// Unix group name applied when permissions are set.
    pub chown_group: Option<String>,
    /// Indexer routing rules for this library; omission keeps the stored
    /// rules, and null or an empty list clears them so the library inherits
    /// its catalog's.
    pub indexer_routing: MaybeUndefined<Vec<IndexerRoutingEntryInput>>,
    /// Download-client routing rules for this library; omission keeps the
    /// stored rules, and null clears them so the library inherits its
    /// catalog's.
    pub download_client_routing: MaybeUndefined<Vec<DownloadClientRoutingEntryInput>>,
    /// Movie availability threshold override: `announced`, `in_cinemas` or
    /// `released`; null inherits the Movie facet. Movie libraries only.
    pub default_movie_availability: Option<String>,
    /// ISO-3166-1 alpha-2 release market override; null inherits the Movie
    /// facet. Movie libraries only.
    pub movie_release_market: Option<String>,
    /// Availability delay override in signed days; null inherits the Movie
    /// facet. Movie libraries only.
    pub movie_availability_delay_days: Option<i32>,
}

#[derive(SimpleObject, Clone)]
/// A library delete accepted to run in the background.
pub struct DeleteLibraryPayload {
    /// Identity of the library being deleted.
    pub id: async_graphql::ID,
    /// Background job that deletes the library and its titles' catalog
    /// records. The library stays listed until the job finishes.
    pub job_run: JobRunPayload,
}

#[derive(InputObject)]
/// Destructive deletion request for one media file.
pub struct DeleteMediaFileInput {
    /// Media-file identity to delete.
    pub file_id: ID,
    /// Whether the file is removed from disk.
    pub delete_from_disk: Option<bool>,
    /// Preview fingerprint required to confirm the current deletion target.
    pub preview_fingerprint: Option<String>,
    /// Required typed confirmation for destructive deletion.
    pub typed_confirmation: Option<String>,
    /// What to do with another title's name for a shared film file. Required to delete from disk when the preview has `linkedFilm`.
    pub linked_film_choice: Option<LinkedFilmChoiceValue>,
    /// For `BOTH_NAMES`: each other side and its confirmed preview fingerprint.
    pub linked_film_others: Option<Vec<LinkedFilmOtherInput>>,
    /// What a delete from disk does with the file. Omitted means `PERMANENT`.
    pub disposal: Option<MediaFileDisposalValue>,
    /// Whether to stop monitoring what the file belonged to: true stops, false
    /// keeps, omitted or null follows each library's `afterFileDelete` setting.
    /// Applies to files removed from disk.
    pub stop_monitoring: Option<bool>,
}

#[derive(InputObject)]
/// Operator request to assign an imported series file to different episodes of
/// its own title. The file is renamed on disk to the new episodes' name.
pub struct ReassignEpisodeFileInput {
    /// Media-file identity to reassign.
    pub file_id: ID,
    /// Episodes of the file's own title the file represents after the change.
    pub episode_ids: Vec<ID>,
    /// Whether a primary file already on a target episode is demoted to an
    /// additional file. When false, such a conflict refuses the request.
    pub replace: Option<bool>,
}

#[derive(SimpleObject, Clone)]
/// Result of a media-file deletion request.
pub struct DeleteMediaFilePayload {
    /// Deleted media-file identity.
    pub id: async_graphql::ID,
    /// Background job accepted to complete deletion and related cleanup.
    pub job_run: JobRunPayload,
}

/// How a candidate folder relates to the title being edited.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum FolderMatchOwnershipValue {
    /// No title in the library claims the folder.
    Unowned,
    /// The title being edited already owns it; selecting it is a no-op.
    OwnedByThisTitle,
    /// Another title owns it; it is never taken silently.
    OwnedByAnotherTitle,
}

/// How the user chose to settle a candidate folder's ownership.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Default)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum FolderMatchResolutionValue {
    /// Claim an unowned folder. The default, and rejected against an owned
    /// folder so a conflict never resolves itself.
    #[default]
    Assign,
    /// Trade folders with the current owner.
    Swap,
    /// Take the folder; the former owner becomes unmatched and needs repair.
    TakeOver,
}

/// What a folder-match correction actually did.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum FolderMatchOutcomeValue {
    /// The title already owned the folder; nothing was submitted.
    AlreadyOwned,
    /// An unowned folder became the title's folder.
    Assigned,
    /// Two titles traded folders.
    Swapped,
    /// The folder changed hands and the former owner is now unmatched.
    TakenOver,
}

#[derive(SimpleObject, Clone)]
/// A title taking part in a folder-match correction.
pub struct FolderMatchTitleRefPayload {
    /// Title identity.
    pub id: ID,
    /// Title display name.
    pub name: String,
    /// Folder this title owns, or null when it owns none.
    pub folder_path: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// A title left without a folder by a takeover, and how it surfaces for repair.
pub struct DisplacedTitleRepairPayload {
    /// Displaced title identity.
    pub id: ID,
    /// Displaced title display name.
    pub name: String,
    /// Folder the displaced title no longer owns.
    pub previous_folder_path: String,
    /// Reason recorded on its unmatched-discovery item.
    pub repair_reason_code: String,
}

#[derive(SimpleObject, Clone)]
/// Read-only description of a proposed folder-match correction.
pub struct ChangeTitleFolderPreviewPayload {
    /// The title being edited.
    pub title: FolderMatchTitleRefPayload,
    /// Media facet of the title being edited.
    pub facet: MediaFacetValue,
    /// Library that owns the title and every candidate folder.
    pub library_id: ID,
    /// Library display name.
    pub library_name: String,
    /// Root containing the title's current folder, or null when it owns none.
    pub current_root_id: Option<ID>,
    /// Path of the root containing the title's current folder.
    pub current_root_path: Option<String>,
    /// Candidate folder, normalized to its stored form.
    pub selected_folder_path: String,
    /// Root containing the candidate folder; always a root of the title's library.
    pub selected_root_id: ID,
    /// Path of the root containing the candidate folder.
    pub selected_root_path: String,
    /// How the candidate folder relates to the title being edited.
    pub ownership: FolderMatchOwnershipValue,
    /// The other title holding the candidate folder, or null when unowned.
    pub current_owner: Option<FolderMatchTitleRefPayload>,
    /// Tracked media rows the title currently has inside its existing folder.
    pub current_folder_tracked_media_count: i32,
    /// Tracked media rows inside the candidate folder, counted across the title
    /// being edited and the candidate folder's owner.
    pub selected_folder_tracked_media_count: i32,
    /// Always false: correcting a folder match never moves file content.
    pub files_will_move: bool,
    /// Whether the title already owns the candidate folder, making this a no-op.
    pub no_op: bool,
    /// Resolutions this exact selection admits.
    pub available_resolutions: Vec<FolderMatchResolutionValue>,
}

#[derive(SimpleObject, Clone)]
/// Result of applying a folder-match correction.
pub struct ChangeTitleFolderPayload {
    /// What the correction actually did.
    pub outcome: FolderMatchOutcomeValue,
    /// The edited title after the change.
    pub title: FolderMatchTitleRefPayload,
    /// Folder the edited title owned before, or null when it owned none.
    pub previous_folder_path: Option<String>,
    /// Media associations detached because a title gave up a folder.
    pub detached_media_file_count: i32,
    /// Rescan of the edited title's new folder, or null for a no-op.
    pub scan: Option<LibraryScanSummaryPayload>,
    /// The other title after a swap, with the folder it received.
    pub swapped_title: Option<FolderMatchTitleRefPayload>,
    /// Rescan of the swapped title's new folder.
    pub swapped_title_scan: Option<LibraryScanSummaryPayload>,
    /// The title left unmatched by a takeover, or null when none was displaced.
    pub displaced_title: Option<DisplacedTitleRepairPayload>,
}

#[derive(InputObject, Clone)]
/// Request describing a proposed folder-match correction; changes nothing.
pub struct ChangeTitleFolderPreviewInput {
    /// Title whose folder match would change.
    pub title_id: ID,
    /// Candidate folder, which must be inside one of the title's library roots.
    pub folder_path: String,
}

#[derive(InputObject, Clone)]
/// Request applying a folder-match correction.
pub struct ApplyTitleFolderChangeInput {
    /// Title whose folder match changes.
    pub title_id: ID,
    /// Chosen folder, which must be inside one of the title's library roots.
    pub folder_path: String,
    /// How to settle ownership. Defaults to ASSIGN, which is refused when
    /// another title already owns the folder.
    pub resolution: Option<FolderMatchResolutionValue>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Which of a title's artworks: its poster or its background.
pub enum TitleArtworkKindValue {
    /// The title's poster.
    Poster,
    /// The title's background (fanart).
    Background,
}

impl TitleArtworkKindValue {
    pub fn into_application(self) -> scryer_application::TitleImageKind {
        match self {
            Self::Poster => scryer_application::TitleImageKind::Poster,
            Self::Background => scryer_application::TitleImageKind::Fanart,
        }
    }

    pub fn from_application(kind: scryer_application::TitleImageKind) -> Self {
        match kind {
            scryer_application::TitleImageKind::Poster => Self::Poster,
            scryer_application::TitleImageKind::Fanart => Self::Background,
        }
    }
}

#[derive(SimpleObject, Clone)]
/// One artwork the metadata gateway lists for a title, as a choice.
pub struct TitleArtworkOption {
    /// Opaque identity of the artwork, for `setTitleArtwork`.
    pub id: ID,
    /// Small preview of the artwork, served by Scryer's image proxy.
    pub thumbnail_url: String,
    /// Where the artwork comes from, such as `tvdb` or `tmdb`; `unknown`
    /// when the gateway does not say.
    pub source: String,
    /// The artwork's language code as the gateway gives it; null when it has
    /// no language.
    pub language: Option<String>,
    /// Width in pixels, when known.
    pub width: Option<i32>,
    /// Height in pixels, when known.
    pub height: Option<i32>,
    /// Whether this is the artwork Scryer picks on its own right now.
    pub automatic: bool,
    /// Whether this is the artwork chosen for the title.
    pub chosen: bool,
    /// Whether the image host answered that this artwork is gone.
    pub unavailable: bool,
    /// Whether the gateway still lists it. Only a chosen artwork is kept
    /// after the gateway stops listing it.
    pub listed: bool,
}

#[derive(SimpleObject, Clone)]
/// A title's artworks of one kind and whether one is chosen.
pub struct TitleArtworkPayload {
    /// The kind of artwork listed.
    pub kind: TitleArtworkKindValue,
    /// The artworks, best first, at most 500 plus a chosen artwork the
    /// gateway no longer lists. Read only when selected.
    pub options: Vec<TitleArtworkOption>,
    /// Whether an artwork is chosen; false means Scryer picks.
    pub has_choice: bool,
}

#[derive(InputObject)]
/// Choose the artwork a title presents.
pub struct SetTitleArtworkInput {
    /// Title to change.
    pub title_id: ID,
    /// Poster or background.
    pub kind: TitleArtworkKindValue,
    /// One of the title's artworks of that kind, from `titleArtwork`.
    pub artwork_id: ID,
}

#[derive(InputObject)]
/// Go back to the artwork Scryer picks for a title.
pub struct ClearTitleArtworkChoiceInput {
    /// Title to change.
    pub title_id: ID,
    /// Poster or background.
    pub kind: TitleArtworkKindValue,
}
