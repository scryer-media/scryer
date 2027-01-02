use super::*;
use crate::contracts::{
    ClientJobLocator, DownloadClientBindingRecord, DownloadRecord, ObservationResolution,
    ObservedClientJob, TerminalDownloadHistoryRow,
};
use crate::escalation_backoff::DownloadClientStatus as DownloadClientBackoffStatus;
use crate::location::model::{
    FileVerificationRecord, LocationOperation, LocationOperationCounters, LocationOperationState,
    LocationReasonCode, TitleCheckpoint,
};
use crate::location::ownership_guard::{OwnedEntity, OwnershipConflict};
use crate::types::{
    ApiKeyAccess, ApiKeyRecord, CollectionMediaSizeSummary, EpisodeMediaAvailability,
    EpisodeMediaSizeSummary, IndexerSearchPlanCapability, IndexerSearchPlanRequest,
    IndexerSearchPlanSummary, IndexerSearchStrategyEventSink, LibraryManagedBytes,
    LibraryRootManagedBytes, LoginVerificationChallengeRecord, OAuthClientRegistrationRecord,
    PendingReleaseObservation, PendingReleaseRole, TitleCatalogFilterCounts,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_domain::download_identity::DownloadId;
use scryer_domain::{
    AnimeNumberingBridge, CanonicalMediaTag, ImportTransferPhase, ImportType, IndexerCapsSnapshot,
    LifecycleRuleRevision, LifecycleRuleSet, MonitorSelection, PersistedPluginWasmPayload,
    title_catalog_name_tie_key, title_catalog_sort_key_for_title,
};
use scryer_plugin_sdk::{
    ArchivePluginFormat, ArchivePluginProcessRequest, ArchivePluginProcessResponse,
    AudioStreamSelector, SubtitleSyncAlignSkipReason, SubtitleSyncAudioCodec,
    SubtitleSyncMediaMetadataSnapshot, SubtitleSyncOptions,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

crate::reason_codes! {
    /// Every reason a refusal raised by a port's default behaviour can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum PortReason {
        /// Multiple titles found for slug lookup.
        MultipleTitlesFoundSlugLookup => "PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP",
        /// Cached JPEG encoding is unavailable.
        CachedJpegEncodingUnavailable => "PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE",
        /// Indexer configuration was not found.
        IndexerConfigurationNotFound => "PORTS_INDEXER_CONFIGURATION_NOT_FOUND",
        /// Indexer settings changed during validation; reload and try again.
        IndexerSettingsChangedDuringValidation => "PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION",
        /// Structural diagnostics are unsupported by this analyzer.
        StructuralDiagnosticsUnsupportedAnalyzer => "PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER",
        /// Disc title selection is unsupported by this analyzer.
        DiscTitleSelectionUnsupportedAnalyzer => "PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER",
        /// Select a download client.
        SelectDownloadClient => "PORTS_SELECT_DOWNLOAD_CLIENT",
        /// Category must be at most 255 bytes without control characters.
        CategoryOutOfRange => "PORTS_CATEGORY_OUT_OF_RANGE",
        /// Client routing discovery is unsupported.
        ClientRoutingDiscoveryUnsupported => "PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED",
        /// Artifact download is not supported by this client.
        ArtifactDownloadUnsupported => "PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED",
    }
}

pub const NOTIFICATION_REQUEST_SCHEMA_VERSION: u32 = 1;

/// Fallback for repositories that have no tag registry behind them (the null
/// repository and the non-SQL test doubles). Reads answer empty; writes say so
/// rather than pretending to succeed.
fn title_tag_registry_unsupported() -> AppError {
    AppError::Repository("this repository does not store the title tag registry".to_string())
}

/// Admission gate for observed indexer dispatches during orderly shutdown.
/// The transport holds an admission while it invokes its dispatch observer;
/// closing the gate makes later attempts fail before HTTP can start.
#[derive(Clone)]
pub struct IndexerDispatchGate {
    state: Arc<Mutex<IndexerDispatchGateState>>,
    idle: Arc<Notify>,
}

impl Default for IndexerDispatchGate {
    fn default() -> Self {
        Self {
            state: Arc::new(Mutex::new(IndexerDispatchGateState::default())),
            idle: Arc::new(Notify::new()),
        }
    }
}

#[derive(Default)]
struct IndexerDispatchGateState {
    closed: bool,
    admitted: u32,
}

impl IndexerDispatchGate {
    pub fn admit(&self) -> Option<IndexerDispatchAdmission> {
        let mut state = self.state.lock().ok()?;
        if state.closed {
            return None;
        }
        state.admitted = state.admitted.saturating_add(1);
        Some(IndexerDispatchAdmission { gate: self.clone() })
    }

    pub fn close(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.closed = true;
        }
    }

    /// Wait until every dispatch admitted before close has completed its
    /// observer/send boundary. No later dispatch can be admitted.
    pub async fn wait_for_idle(&self) {
        loop {
            let notified = self.idle.notified();
            let idle = self
                .state
                .lock()
                .map(|state| state.admitted == 0)
                .unwrap_or(true);
            if idle {
                return;
            }
            notified.await;
        }
    }
}

/// A successful gate admission. Its lifetime documents that the dispatch
/// observer and transport send belong to the pre-shutdown producer set.
pub struct IndexerDispatchAdmission {
    gate: IndexerDispatchGate,
}

impl Drop for IndexerDispatchAdmission {
    fn drop(&mut self) {
        if let Ok(mut state) = self.gate.state.lock() {
            state.admitted = state.admitted.saturating_sub(1);
            if state.admitted == 0 {
                self.gate.idle.notify_waiters();
            }
        }
    }
}

/// A field-level title option patch. `None` preserves stored state, `Some(None)`
/// clears an override, and `Some(Some(_))` applies an explicit override.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleOptionsPatch {
    pub min_availability: Option<Option<String>>,
    pub search_languages: Option<Option<Vec<String>>>,
    pub search_aliases: Option<Option<Vec<String>>>,
    pub quality_profile_id: Option<Option<String>>,
    pub root_folder_id: Option<Option<String>>,
    pub monitor_type: Option<Option<scryer_domain::MonitorType>>,
    pub use_season_folders: Option<Option<bool>>,
    pub monitor_specials: Option<Option<bool>>,
    pub inter_season_movies: Option<Option<bool>>,
    pub filler_policy: Option<Option<scryer_domain::FillerPolicy>>,
    pub recap_policy: Option<Option<scryer_domain::RecapPolicy>>,
    /// Which episode numbering this title's releases are read in.
    /// `Some(None)` clears it back to the `auto` default.
    pub release_numbering: Option<Option<scryer_domain::ReleaseNumbering>>,
    /// How this title's episodes are laid out in the library. `Some(None)`
    /// clears it back to the `official` default.
    pub library_numbering: Option<Option<scryer_domain::LibraryNumbering>>,
    /// Explicit season/series-movie picks for the `advanced` monitor type.
    /// `Some(None)` clears the stored selection.
    pub monitor_selection: Option<Option<MonitorSelection>>,
    /// The title's own required audio languages. `Some(None)` inherits the
    /// library's and facet's; `Some(Some(vec![]))` requires nothing. Kept in
    /// settings, not on the title row.
    pub required_audio_languages: Option<Option<Vec<String>>>,
    /// The title's own preferred audio languages, in order. `Some(None)` and
    /// an empty list both inherit. Kept in settings, not on the title row.
    pub preferred_audio_languages: Option<Option<Vec<String>>>,
    /// The library's added quality profiles a title this add creates starts
    /// with switched off, checked against the library before the add. A title
    /// the add reuses keeps its own choices.
    pub switched_off_profiles: Option<Vec<scryer_domain::ProfileSlot>>,
}

impl TitleOptionsPatch {
    /// The changes this patch makes to the settings stored with the title. It
    /// names no label.
    #[must_use]
    pub fn settings_patch(&self) -> scryer_domain::TitleSettingsPatch {
        scryer_domain::TitleSettingsPatch {
            labels: None,
            quality_profile_id: self.quality_profile_id.as_ref().map(|value| {
                value
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| {
                        !value.is_empty()
                            && *value != scryer_domain::title_options::QUALITY_PROFILE_INHERIT_VALUE
                    })
                    .map(str::to_owned)
            }),
            release_numbering: self.release_numbering,
            monitor_type: self.monitor_type,
            monitor_specials: self.monitor_specials,
            inter_season_movies: self.inter_season_movies,
            filler_policy: self.filler_policy,
            recap_policy: self.recap_policy,
            search_languages: self.search_languages.clone(),
            search_aliases: self
                .search_aliases
                .as_ref()
                .map(|value| value.clone().unwrap_or_default()),
            use_season_folders: self.use_season_folders,
            library_numbering: self.library_numbering,
        }
    }

    /// Apply the patch's title settings to `options`.
    pub fn apply_to(&self, options: &mut scryer_domain::TitleOptions) {
        self.settings_patch().apply_to_options(options);
    }

    /// Whether the patch sets either audio language override.
    pub fn carries_audio_language_overrides(&self) -> bool {
        self.required_audio_languages.is_some() || self.preferred_audio_languages.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct TitleArtworkUrlUpdate {
    pub title_id: String,
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
    /// SMG's artworks for the title, under the contract of
    /// [`crate::TitleMetadataUpdate::artworks`].
    pub artworks: Option<Vec<crate::TitleArtworkListing>>,
}

/// Whose folder a path is: a title's identity and recorded folder. Reads that
/// return it list every title, one whose facet cannot be read included, so its
/// folder stays protected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleDeletePreviewInfo {
    pub title_id: String,
    /// Empty for a title that records no library and whose facet, which would
    /// name a default one, cannot be read.
    pub library_id: String,
    pub title_name: String,
    /// No workflow may act on a title whose facet cannot be read.
    pub facet: Result<MediaFacet, scryer_domain::UnreadableFacet>,
    pub folder_path: Option<String>,
}

impl From<Title> for TitleDeletePreviewInfo {
    fn from(title: Title) -> Self {
        Self {
            title_id: title.id,
            library_id: title.library_id,
            title_name: title.name,
            facet: Ok(title.facet),
            folder_path: title.folder_path,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleExternalIdLookup {
    pub lookup_index: usize,
    pub source: String,
    pub external_id: String,
}

/// One identity a batched library-presence read asks about: a facet, an id
/// source (lowercase) and a value (trimmed), compared the way
/// `list_existing_external_ids_in_library_and_facet` compares them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TitleExternalIdPresenceLookup {
    pub facet: MediaFacet,
    pub source: String,
    pub value: String,
}

/// A library that holds a title carrying one requested identity.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TitleExternalIdPresence {
    pub library_id: String,
    pub lookup: TitleExternalIdPresenceLookup,
}

#[derive(Clone, Debug)]
pub struct TitleExternalIdLookupMatch {
    pub lookup_index: usize,
    pub title: Title,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeriesMovieExternalIdLookupMatch {
    pub lookup_index: usize,
}

/// A series-movie link whose movie carries one of the TMDB ids asked about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeriesMovieTmdbMatch {
    pub series_movie_link_id: String,
    pub series_title_id: String,
    pub tmdb_id: String,
}

/// A series movie that shares one file with a movie title of the same film
/// through a hard link, as recorded on the series movie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilmFileLink {
    pub series_movie_link_id: String,
    pub series_title_id: String,
    pub movie_title_id: String,
    pub state: FilmFileLinkState,
    /// Why a broken pair stopped following, as a reason code.
    pub reason: Option<String>,
    pub linked_at: Option<String>,
}

/// Whether a film file link still follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilmFileLinkState {
    /// Both sides hold the same bytes, or the first import will link them.
    Linked,
    /// The pair stopped following; each side keeps the file it holds.
    Broken,
}

impl FilmFileLinkState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linked => "linked",
            Self::Broken => "broken",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "linked" => Some(Self::Linked),
            "broken" => Some(Self::Broken),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogOwnedTitleRecord {
    pub id: String,
    pub facet: MediaFacet,
    pub imdb_id: Option<String>,
    pub external_ids: Vec<CatalogOwnedExternalIdRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogOwnedExternalIdRecord {
    pub source: String,
    pub value: String,
}

/// The external ids of a movie linked to a series in the catalog, for the
/// ownership check that treats such a movie as owned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogOwnedSeriesMovieRecord {
    pub imdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub mal_id: Option<String>,
    pub anidb_id: Option<String>,
}

impl From<&scryer_domain::SeriesMovieLink> for CatalogOwnedSeriesMovieRecord {
    fn from(link: &scryer_domain::SeriesMovieLink) -> Self {
        Self {
            imdb_id: link.movie.imdb_id.clone(),
            tvdb_id: link.movie.tvdb_id.clone(),
            tmdb_id: link.movie.tmdb_id.clone(),
            mal_id: link.movie.mal_id.clone(),
            anidb_id: link.movie.anidb_id.clone(),
        }
    }
}

/// The ids a set of discovery candidates could match catalog titles by, so
/// the ownership read touches only titles those candidates can name rather
/// than the whole catalog.
///
/// A store returns every title (or linked movie) whose id compares equal to
/// one of `values` after `LOWER(TRIM(..))`, whose trailing run of digits
/// equals one of `numeric_values`, or whose id is in `title_ids`. Returning
/// more is always correct: the caller recomputes the exact ownership keys
/// from what comes back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogOwnedProbe {
    pub values: Vec<String>,
    pub numeric_values: Vec<i64>,
    pub title_ids: Vec<String>,
}

impl CatalogOwnedProbe {
    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.numeric_values.is_empty() && self.title_ids.is_empty()
    }
}

/// A discovery item's catalog identity: its target key and the title it
/// resolved to, if any.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DiscoveryItemTargetRecord {
    pub target_key: String,
    pub resolved_title_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HousekeepingMediaFileRootRow {
    pub media_file_id: String,
    pub title_id: String,
    pub file_path: String,
    pub library_id: String,
    pub root_paths: Vec<String>,
}

pub const DISCOVERY_DEFAULT_SCOPE_KEY: &str = "default";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverySyncStateRecord {
    pub scope_key: String,
    pub last_success_generation_id: Option<String>,
    pub last_public_feed_generation_id: Option<String>,
    pub last_subject_fingerprint: Option<String>,
    pub last_context_snapshot_completed_at: Option<DateTime<Utc>>,
    pub last_incremental_reload_completed_at: Option<DateTime<Utc>>,
    pub last_public_feed_completed_at: Option<DateTime<Utc>>,
    pub dirty_since: Option<DateTime<Utc>>,
    pub dirty_reason_mask: i64,
    pub bootstrap_started_at: Option<DateTime<Utc>>,
    pub bootstrap_quiet_until: Option<DateTime<Utc>>,
    pub next_context_snapshot_eligible_at: Option<DateTime<Utc>>,
    pub next_incremental_reload_eligible_at: Option<DateTime<Utc>>,
    pub next_public_feed_eligible_at: Option<DateTime<Utc>>,
    pub backoff_until: Option<DateTime<Utc>>,
    pub transient_failure_count: i64,
    pub startup_jitter_seconds: i64,
    pub context_jitter_seconds: i64,
    pub incremental_reload_jitter_seconds: i64,
    pub public_feed_jitter_seconds: i64,
    pub last_seen_domain_event_sequence: Option<i64>,
    pub inflight_context_snapshot_run_id: Option<String>,
    pub inflight_subject_fingerprint: Option<String>,
    pub inflight_domain_event_sequence: Option<i64>,
    pub lease_owner_id: Option<String>,
    pub lease_expires_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

impl Default for DiscoverySyncStateRecord {
    fn default() -> Self {
        Self {
            scope_key: DISCOVERY_DEFAULT_SCOPE_KEY.to_string(),
            last_success_generation_id: None,
            last_public_feed_generation_id: None,
            last_subject_fingerprint: None,
            last_context_snapshot_completed_at: None,
            last_incremental_reload_completed_at: None,
            last_public_feed_completed_at: None,
            dirty_since: None,
            dirty_reason_mask: 0,
            bootstrap_started_at: None,
            bootstrap_quiet_until: None,
            next_context_snapshot_eligible_at: None,
            next_incremental_reload_eligible_at: None,
            next_public_feed_eligible_at: None,
            backoff_until: None,
            transient_failure_count: 0,
            startup_jitter_seconds: 0,
            context_jitter_seconds: 0,
            incremental_reload_jitter_seconds: 0,
            public_feed_jitter_seconds: 0,
            last_seen_domain_event_sequence: None,
            inflight_context_snapshot_run_id: None,
            inflight_subject_fingerprint: None,
            inflight_domain_event_sequence: None,
            lease_owner_id: None,
            lease_expires_at: None,
            updated_at: Utc::now(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverySyncRunRecord {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub trigger_source: String,
    pub region: String,
    pub language: String,
    pub subject_count: i64,
    pub subject_fingerprint: Option<String>,
    pub previous_subject_fingerprint: Option<String>,
    pub base_generation_id: Option<String>,
    pub changed_subject_count: i64,
    pub affected_target_count: i64,
    pub smg_request_id: Option<String>,
    pub smg_status: Option<String>,
    pub discovery_index_watermark: Option<String>,
    pub page_count: Option<i32>,
    pub item_count: Option<i64>,
    pub facet_count: Option<i64>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub error_text: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One build of a facet's library graph. A `complete` run owns the nodes,
/// edges and clusters stored under its id; a `failed` run owns none and keeps
/// the reason it failed in `error_code` and `error_text`.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryGraphRunRecord {
    pub id: String,
    pub facet: String,
    pub axis: String,
    pub status: String,
    /// Owned subjects the facet had when the build started.
    pub subject_count: i64,
    /// Subjects actually sent to the gateway; below `subject_count` when the
    /// facet was over the per-call cap.
    pub submitted_count: i64,
    /// The gateway's own `generated_at` stamp, kept verbatim.
    pub generated_at: Option<String>,
    pub error_code: Option<crate::reason_codes::StoredReason<crate::LibraryGraphReason>>,
    pub error_text: Option<String>,
    /// How long the gateway asked Scryer to wait before trying a failed
    /// build again, when it said.
    pub retry_after_seconds: Option<i64>,
    /// Subject keys left out because the facet was over the per-call cap.
    pub omitted_subject_keys: Vec<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LibraryGraphNodeRecord {
    pub subject_key: String,
    pub target_key: String,
    /// The node's cluster, or -1 when it was not placed in one.
    pub cluster_id: i64,
    /// Owned titles that stand for this subject.
    pub title_ids: Vec<String>,
}

/// An undirected edge between two target keys, stored once with
/// `from_key < to_key`.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryGraphEdgeRecord {
    pub from_key: String,
    pub to_key: String,
    pub weight: f64,
    pub kinds: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LibraryGraphClusterRecord {
    pub cluster_id: i64,
    pub label_key: Option<String>,
    pub label: String,
    /// The target key that best represents the cluster.
    pub medoid: String,
    pub size: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LibraryGraphSnapshotRecord {
    pub run: LibraryGraphRunRecord,
    pub nodes: Vec<LibraryGraphNodeRecord>,
    pub edges: Vec<LibraryGraphEdgeRecord>,
    pub clusters: Vec<LibraryGraphClusterRecord>,
}

/// The related titles the gateway last returned for one discovery target
/// key, in one metadata language, with the neighbourhoods it grouped them
/// into. An entry cached before grouping existed reads back with every
/// `group_id` `None` and no groups.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryNeighborCacheRecord {
    pub target_key: String,
    pub language: String,
    pub items: Vec<DiscoveryNeighborItemRecord>,
    pub groups: Vec<crate::DiscoveryRelatedGroup>,
    pub fetched_at: DateTime<Utc>,
    /// The gateway was asked again for an entry that came back without
    /// groups. `false` on an entry cached before this was recorded.
    pub regroup_attempted: bool,
}

/// One related title of an anchor and the neighbourhood it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryNeighborItemRecord {
    pub item: DiscoveryItemRecord,
    /// Id of the anchor's [`crate::DiscoveryRelatedGroup`] holding this
    /// title, or `None` when the gateway did not group the results.
    pub group_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoverySyncStatus {
    pub state: DiscoverySyncStateRecord,
    pub recent_runs: Vec<DiscoverySyncRunRecord>,
    pub pending_context_change_count: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryPruneReport {
    pub runs_deleted: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryHomeQuery {
    pub include_public: bool,
    pub include_personalized: bool,
    pub include_unresolved: bool,
    pub limit_per_section: usize,
    pub filters: DiscoveryHomeFilters,
    /// Leave out the facets the viewer hid in their own display settings.
    pub apply_my_hidden_facets: bool,
}

impl Default for DiscoveryHomeQuery {
    fn default() -> Self {
        Self {
            include_public: true,
            include_personalized: true,
            include_unresolved: false,
            limit_per_section: 25,
            filters: DiscoveryHomeFilters::default(),
            apply_my_hidden_facets: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiscoveryHomeFilters {
    pub content_types: Vec<String>,
    pub genre_tag_keys: Vec<String>,
    pub theme_tag_keys: Vec<String>,
    pub studio_slugs: Vec<String>,
    pub minimum_year: Option<i32>,
    pub maximum_year: Option<i32>,
    pub minimum_rating: Option<f64>,
    /// Anime films are listed as Movies: a read that allows or asks for the
    /// movie kind and not the anime kind returns them too. The use cases set
    /// it when the Anime facet is left out of the answer; a caller's own value
    /// is replaced.
    pub anime_films_as_movies: bool,
    /// Titles known to be adult are left out. The use cases set it from the
    /// viewer's own setting; a caller's own value is replaced.
    pub leave_out_adult: bool,
    /// The filter builder's finer conditions, ANDed with the fields above.
    pub conditions: DiscoveryConditions,
}

/// Conditions on the data a discovery title already stores, ANDed together.
/// They only narrow the rows a read returns; they never change its order.
///
/// Within one value condition the included values are any-of and every
/// excluded value must be absent. Only the ratings may be combined any-of,
/// through [`Self::ratings_match_any`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiscoveryConditions {
    pub exclude_genre_tag_keys: Vec<String>,
    pub exclude_theme_tag_keys: Vec<String>,
    pub ratings: Vec<crate::TitleCatalogRatingCondition>,
    /// `true` keeps a title that passes any rating condition, `false` one that
    /// passes all of them.
    pub ratings_match_any: bool,
    /// Under all-of, a title without a rating from a condition's source passes
    /// that condition. Under any-of, a title no listed source rates passes.
    pub ratings_keep_unrated: bool,
    pub values: Vec<DiscoveryValueCondition>,
    pub texts: Vec<DiscoveryTextCondition>,
    pub numbers: Vec<DiscoveryNumberCondition>,
}

impl DiscoveryConditions {
    pub fn is_empty(&self) -> bool {
        let Self {
            exclude_genre_tag_keys,
            exclude_theme_tag_keys,
            ratings,
            ratings_match_any: _,
            ratings_keep_unrated: _,
            values,
            texts,
            numbers,
        } = self;
        exclude_genre_tag_keys.is_empty()
            && exclude_theme_tag_keys.is_empty()
            && ratings.is_empty()
            && values.is_empty()
            && texts.is_empty()
            && numbers.is_empty()
    }
}

/// A number a discovery title's content ratings give, as the catalog reads
/// the same number from a library title's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryNumberField {
    /// The minimum age: the US rating's, else the first rating giving one.
    MinimumAge,
    /// The US certification's level on the certification ladder.
    CertificationLevel,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryNumberCondition {
    pub field: DiscoveryNumberField,
    /// A title without the number fails it.
    pub comparison: crate::TitleCatalogNumberComparison,
}

/// A stored value a discovery title can be included or excluded by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryValueField {
    /// The original language code SMG reported.
    OriginalLanguage,
    /// The country of origin SMG reported.
    Country,
    /// A US certification from the title's content ratings.
    AgeRating,
}

impl DiscoveryValueField {
    pub const ALL: [Self; 3] = [Self::OriginalLanguage, Self::Country, Self::AgeRating];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryValueCondition {
    pub field: DiscoveryValueField,
    /// Any-of. Empty keeps every title. A title without the value fails it.
    pub include: Vec<String>,
    /// None-of. A title without the value passes it.
    pub exclude: Vec<String>,
}

/// A stored text a discovery title can be matched on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryTextField {
    /// The title shown in the interface language.
    Title,
    /// The title in its original language.
    OriginalTitle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryTextCondition {
    pub field: DiscoveryTextField,
    pub operator: crate::TitleCatalogTextOperator,
    pub value: String,
    /// Keep the titles the operator does not match instead. A missing text
    /// reads as empty.
    pub negate: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryCanonicalTagFilterOption {
    pub key: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryHomeFilterOptions {
    pub genres: Vec<DiscoveryCanonicalTagFilterOption>,
    pub themes: Vec<DiscoveryCanonicalTagFilterOption>,
    pub studio_slugs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryHomeResult {
    pub status: DiscoverySyncStatus,
    pub hero_item: Option<DiscoveryItemRecord>,
    pub public_sections: Vec<DiscoverySectionResult>,
    pub personalized_sections: Vec<DiscoverySectionResult>,
    pub complete_collection: Option<DiscoverySectionResult>,
    pub facets: Vec<DiscoveryFacetRecord>,
    pub can_view_personalized: bool,
    /// The allowlisted genres and themes the viewer's personalized pool holds
    /// enough of to browse, in allowlist order. Each one opens a section
    /// through [`DiscoveryItemsQuery::section`].
    pub browse_labels: Vec<DiscoveryBrowseLabel>,
}

/// The label family a "browse by" entry lists titles under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoveryBrowseLabelFamily {
    Genre,
    Theme,
}

/// One "browse by" entry: an allowlisted label and the section that lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryBrowseLabel {
    pub family: DiscoveryBrowseLabelFamily,
    /// Canonical hyphenated allowlist key, as on a rail's `label_key`.
    pub label_key: String,
    pub section_id: String,
    /// English fallback noun for clients that do not know the key.
    pub title: String,
    /// Items the section holds before paging.
    pub item_count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogDiscoveryQuery {
    pub facet: MediaFacet,
    pub library_ids: Vec<String>,
    pub include_unresolved: bool,
    pub limit_per_group: usize,
    pub max_groups: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogDiscoveryResult {
    pub groups: Vec<CatalogDiscoveryGroup>,
    pub can_view_personalized: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogDiscoveryGroup {
    pub id: String,
    pub kind: CatalogDiscoveryGroupKind,
    pub surface: CatalogDiscoverySurface,
    pub label_value: Option<String>,
    /// The allowlisted rail label a genre or theme affinity group is named
    /// after (`coming-of-age`); `None` for every other group. Clients translate
    /// it and fall back to `label_value`.
    pub label_key: Option<String>,
    pub total_count: i64,
    pub items: Vec<DiscoveryItemRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogDiscoveryGroupKind {
    PublicTop,
    PublicSection,
    GenreAffinity,
    ThemeAffinity,
    Acclaimed,
    CompleteCollection,
    Fallback,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogDiscoverySurface {
    Public,
    Personalized,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiscoveryItemsQuery {
    pub query: Option<String>,
    pub target_keys: Vec<String>,
    pub target_kinds: Vec<String>,
    pub sources: Vec<String>,
    pub relation_types: Vec<String>,
    pub relation_subtypes: Vec<String>,
    pub genres: Vec<String>,
    pub status_tags: Vec<String>,
    pub facet_terms: Vec<String>,
    pub include_owned: bool,
    pub include_unresolved: bool,
    pub include_public: bool,
    /// Leave out the facets the viewer hid in their own display settings.
    pub apply_my_hidden_facets: bool,
    pub limit: usize,
    pub offset: usize,
    /// Page one discovery home section in full instead of the general
    /// listing. The other filters above are ignored except `include_owned`,
    /// `include_unresolved`, `apply_my_hidden_facets`, `limit` and `offset`.
    pub section: Option<DiscoverySectionItemsQuery>,
}

/// Identity and pinned home state of a section being paged in full.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiscoverySectionItemsQuery {
    pub section_id: String,
    /// Items per section on the home the section was opened from; 0 means
    /// the home default. Earlier rails claim titles at this size, so it is
    /// what keeps the section's first page equal to its home rail.
    pub rail_limit: usize,
    /// The home filters the section was opened under.
    pub filters: DiscoveryHomeFilters,
    pub sort: DiscoverySectionSort,
    /// Drop titles with a pending request in a library the viewer can read.
    pub hide_requested: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DiscoverySectionSort {
    /// The section's own order: what its home rail shows first.
    #[default]
    Relevance,
    Popularity,
    Rating,
    ReleaseDate,
    Title,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryItemsResult {
    pub items: Vec<DiscoveryItemRecord>,
    pub total_count: i64,
    pub can_view_personalized: bool,
    /// The paged section's header with this page as its items, when the query
    /// named a section that exists for this viewer.
    pub section: Option<DiscoverySectionResult>,
    /// The discovery generations a section page was composed from; empty
    /// outside section paging.
    pub generation_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryItemDetailQuery {
    pub target_key: String,
    pub include_unresolved: bool,
    /// When set and discovery stores no item for the key, the title is read
    /// from the metadata gateway. The facet says whether a key that names no
    /// kind, such as an IMDb or AniList one, is a movie or a series; it
    /// decides nothing else.
    pub look_up_facet: Option<MediaFacet>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryItemsPageRecord {
    pub items: Vec<DiscoveryItemRecord>,
    pub total_count: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiscoveryItemsStorageQuery {
    pub context_run_id: Option<String>,
    pub public_run_id: Option<String>,
    pub readable_library_ids: Vec<String>,
    pub allowed_media_kinds: Vec<String>,
    pub filters: DiscoveryItemsQuery,
    /// The discovery home's filter bar (media type, genre, theme, studio, year,
    /// rating), applied the same way the home rails apply it. Empty filters
    /// narrow nothing.
    pub home_filters: DiscoveryHomeFilters,
    /// An additional mandatory browse label, independent of sidebar filters.
    pub browse_label: Option<(String, String)>,
    /// Browse ordering; absent for the existing general discovery query.
    pub sort: Option<DiscoverySectionSort>,
    /// Canonical identities excluded by current ownership or pending requests.
    pub excluded_identity_keys: Vec<String>,
    pub excluded_title_ids: Vec<String>,
    /// Pending request identities as media-kind:source:external-id.
    pub requested_keys: Vec<String>,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoverySectionResult {
    pub section_id: String,
    pub section_type: String,
    pub title: String,
    pub surface: String,
    pub total_count: i64,
    pub items: Vec<DiscoveryItemRecord>,
    /// The allowlisted rail label a "because you like" section is named
    /// after, in its canonical hyphenated form (`coming-of-age`); `None` for
    /// every other section. Clients translate it and fall back to `title`.
    pub label_key: Option<String>,
    /// The watched title a "because you watched" section is named after;
    /// `None` for every other section. Clients name the rail from it and fall
    /// back to `title`.
    pub seed: Option<DiscoverySectionSeed>,
}

/// The library title a personalized section was built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverySectionSeed {
    pub title_id: String,
    pub title: String,
    pub facet: scryer_domain::MediaFacet,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogDiscoveryCandidatesRecord {
    pub total_count: i64,
    pub items: Vec<DiscoveryItemRecord>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogDiscoverySectionCandidatesRecord {
    pub section_id: String,
    pub section_type: String,
    pub title: Option<String>,
    pub total_count: i64,
    pub items: Vec<DiscoveryItemRecord>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoverySectionItemsRecord {
    pub section: DiscoverySectionRecord,
    pub total_count: i64,
    pub items: Vec<DiscoveryItemRecord>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryContextSnapshotCommit {
    pub state: DiscoverySyncStateRecord,
    pub run: DiscoverySyncRunRecord,
    pub submitted_subjects: Vec<DiscoverySubmittedSubjectRecord>,
    pub items: Vec<DiscoveryItemRecord>,
    pub facets: Vec<DiscoveryFacetRecord>,
    pub clear_pending_through_sequence: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryContextIncrementalCommit {
    pub state: DiscoverySyncStateRecord,
    pub run: DiscoverySyncRunRecord,
    pub items: Vec<DiscoveryItemRecord>,
    pub tombstone_target_keys: Vec<String>,
    pub clear_pending_through_sequence: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryPublicFeedCommit {
    pub state: DiscoverySyncStateRecord,
    pub run: DiscoverySyncRunRecord,
    pub sections: Vec<DiscoverySectionRecord>,
    pub items: Vec<DiscoveryItemRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverySubmittedSubjectRecord {
    pub run_id: String,
    pub subject_key: String,
    pub title_id: Option<String>,
    pub library_id: Option<String>,
    pub library_facet: Option<String>,
    pub title_kind: Option<String>,
    pub display_title: Option<String>,
    pub external_ids_json: String,
    pub raw_subject_json: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryPendingContextChangeRecord {
    pub id: String,
    pub scope_key: String,
    pub subject_key: Option<String>,
    pub previous_subject_key: Option<String>,
    pub change_type: String,
    pub title_id: Option<String>,
    pub previous_title_id: Option<String>,
    pub library_facet: Option<String>,
    pub raw_subject_json: Option<String>,
    pub raw_previous_subject_json: Option<String>,
    pub first_seen_sequence: Option<i64>,
    pub last_seen_sequence: Option<i64>,
    pub first_seen_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverySectionRecord {
    pub id: String,
    pub run_id: String,
    pub section_id: String,
    pub section_type: String,
    pub surface: String,
    pub title: String,
    pub sort_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct DiscoverySourceTagRecord {
    pub category: Option<String>,
    pub name: Option<String>,
    pub values: Vec<String>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct DiscoveryExternalIdRecord {
    pub source: String,
    pub kind: String,
    pub id: String,
    pub key: String,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct DiscoveryItemLibraryProvenanceRecord {
    pub subject_key: String,
    pub title_id: Option<String>,
    pub library_id: Option<String>,
}

pub type DiscoveryAffinitySignalRecord = scryer_domain::CanonicalMediaAffinitySignal;

/// A library title that led to a discovery item.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct DiscoveryMatchedSubject {
    /// The key the discovery context submitted the title under.
    pub key: String,
    /// How close the item is to this one title, from 0 (unrelated) to 1.
    /// Comparable between items matched to the same title, though a value from
    /// an incremental answer can be lower than a full snapshot would give the
    /// same pair. `None` when the gateway did not measure it.
    #[serde(default)]
    pub closeness: Option<f64>,
}

impl DiscoveryMatchedSubject {
    pub fn unmeasured(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            closeness: None,
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct DiscoveryItemRecord {
    pub id: String,
    pub run_id: String,
    pub base_generation_id: Option<String>,
    pub source_run_kind: crate::StoredDiscoveryItemRunKind,
    pub section_id: Option<String>,
    pub sort_index: i32,
    pub target_key: String,
    pub target_kind: String,
    pub resolved: bool,
    pub resolved_title_id: Option<String>,
    pub display_title: String,
    pub original_title: Option<String>,
    /// The target's original language as SMG reported it, unnormalized.
    /// Absent on rows stored before SMG served it and on cards from documents
    /// that do not request it.
    #[serde(default)]
    pub original_language: Option<String>,
    /// The target's origin country (ISO 3166-1 alpha-2) as SMG reported it.
    #[serde(default)]
    pub origin_country: Option<String>,
    pub sort_title: Option<String>,
    pub year: Option<i32>,
    pub poster_path: Option<String>,
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
    pub overview: Option<String>,
    pub content_type: Option<String>,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    #[serde(default)]
    pub affinity_signals: Vec<DiscoveryAffinitySignalRecord>,
    pub is_adult: bool,
    pub content_ratings: Vec<DiscoveryContentRating>,
    pub rating: Option<f64>,
    pub rating_sources: Vec<String>,
    pub external_ratings: Vec<TitleExternalRating>,
    pub external_ids: Vec<DiscoveryExternalIdRecord>,
    pub status_tags: Vec<String>,
    pub source_tags: Vec<DiscoverySourceTagRecord>,
    pub sources: Vec<String>,
    pub best_source: Option<String>,
    pub relation_types: Vec<String>,
    pub relation_subtypes: Vec<String>,
    pub chart_signals: Vec<String>,
    pub provider_signals: Vec<String>,
    /// SMG's rank components for this item, finite values only, in SMG's
    /// order. Filled only on the way into storage, where they become the
    /// item's packed rank blob; reads never hydrate them. Read one item's
    /// components with `DiscoveryRepository::discovery_item_rank_components`.
    #[serde(skip)]
    pub rank_components: Vec<crate::discovery_rank::DiscoveryRankComponent>,
    /// Why the item is here, derived from `rank_components` when the run is
    /// stored. `None` when no component gives a reason.
    #[serde(default, with = "crate::discovery_rank::top_reason_code_serde")]
    pub top_reason: Option<crate::discovery_rank::DiscoveryTopReason>,
    pub source_count: Option<i32>,
    pub edge_count: Option<i32>,
    pub relation_count: Option<i32>,
    pub source_subject_count: Option<i32>,
    /// Strongest single edge score, not relevance and not popularity. See
    /// `recommendation_score` / `base_rank` for those.
    pub rank_score: Option<f64>,
    /// SMG's blended relevance score for this item against the library context.
    pub recommendation_score: Option<f64>,
    /// The target's own popularity base rank.
    pub base_rank: Option<f64>,
    /// Absent on cached payloads written before it replaced a list of keys.
    #[serde(default)]
    pub matched_subjects: Vec<DiscoveryMatchedSubject>,
    pub matched_subject_titles: Vec<String>,
    pub matched_subject_count: i32,
    pub library_provenance: Vec<DiscoveryItemLibraryProvenanceRecord>,
    pub tmdb_collection_id: Option<String>,
    pub tmdb_collection_name: Option<String>,
    pub owned_in_input: bool,
    pub studio_slug: Option<String>,
    pub person_ids: Vec<i32>,
    pub facet_terms: Vec<String>,
    pub context_terms: Vec<String>,
    pub change_subject_keys: Vec<String>,
    pub removed_subject_keys: Vec<String>,
    pub tombstoned_by_run_id: Option<String>,
    pub tombstoned_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The compact representation used while selecting discovery-home cards.
///
/// `item` deliberately contains no title-term, subject-link, or other card
/// children. The separate signals below are the complete set needed to keep
/// home ranking and section construction stable before selected cards are
/// hydrated for output.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryHomeCandidate {
    pub item: DiscoveryItemRecord,
    pub discovery_title_id: String,
    pub matched_subjects: Vec<DiscoveryMatchedSubject>,
    pub affinity_terms: Vec<String>,
    /// How the gateway related this title to the titles it matched, merged
    /// over all of them: which relation belongs to which title is not known.
    pub relation_kinds: Vec<DiscoveryRelationKind>,
    /// The same relations in more detail, merged the same way.
    pub relation_subtypes: Vec<DiscoveryRelationSubtype>,
    /// Every release state stored for this title. Sources disagree, so more
    /// than one may be named.
    pub release_states: Vec<DiscoveryReleaseState>,
    /// The kinds of broadcast programme its genres name; empty for a film or a
    /// scripted series.
    pub programme_types: Vec<DiscoveryProgrammeType>,
    pub has_hero_backdrop: bool,
    pub rating_source_count: i32,
    pub best_external_rating: Option<f64>,
    pub best_external_rating_votes: i32,
}

/// How a recommended title relates to a library title, seen from the
/// recommended one: a `Sequel` follows the library title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryRelationKind {
    /// Both belong to one movie collection.
    Collection,
    Franchise,
    Sequel,
    Prequel,
    SideStory,
    SpinOff,
    Adaptation,
    SharedUniverse,
    Alternative,
    /// Any other relation, including ones that only say the titles are alike.
    Unknown,
}

impl DiscoveryRelationKind {
    /// The kind a stored relation type or subtype names.
    pub fn from_wire(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "collection" | "tmdb.collection" => Self::Collection,
            "franchise" => Self::Franchise,
            "sequel" => Self::Sequel,
            "prequel" => Self::Prequel,
            "side_story" => Self::SideStory,
            "spin_off" => Self::SpinOff,
            "adaptation" => Self::Adaptation,
            "shared_universe" => Self::SharedUniverse,
            "alternative" => Self::Alternative,
            _ => Self::Unknown,
        }
    }
}

/// How far along its release a stored status tag says a title is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryReleaseState {
    /// Announced, in production or not yet aired.
    Upcoming,
    /// A series still running.
    Continuing,
    /// A series that has finished.
    Ended,
    /// Out, with nothing more said.
    Released,
}

impl DiscoveryReleaseState {
    /// The state a stored status tag names, or `None` for a tag that names
    /// none. Tags are either the gateway's own words or a provider's.
    pub fn from_wire(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "upcoming"
            | "announced"
            | "planned"
            | "rumored"
            | "in production"
            | "post production"
            | "filming / post-production"
            | "pre-production"
            | "not yet aired"
            | "not yet released" => Some(Self::Upcoming),
            "continuing" | "returning series" | "airing" | "currently airing" => {
                Some(Self::Continuing)
            }
            "ended" | "finished" | "finished airing" | "canceled" | "cancelled" => {
                Some(Self::Ended)
            }
            "released" | "available" => Some(Self::Released),
            _ => None,
        }
    }
}

/// A kind of television that a genre names and that is no film or scripted
/// series to look for in a library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryProgrammeType {
    TalkShow,
    News,
    Soap,
    Reality,
}

impl DiscoveryProgrammeType {
    /// Every stored genre facet term that names one.
    pub const FACET_TERMS: [&'static str; 7] = [
        "canonical:genre:talk",
        "canonical:genre:talk-show",
        "canonical:genre:news",
        "canonical:genre:soap",
        "canonical:genre:soap-opera",
        "canonical:genre:reality",
        "canonical:genre:reality-tv",
    ];

    /// The kind a stored facet term names, or `None` for any other term.
    pub fn from_facet_term(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "canonical:genre:talk" | "canonical:genre:talk-show" => Some(Self::TalkShow),
            "canonical:genre:news" => Some(Self::News),
            "canonical:genre:soap" | "canonical:genre:soap-opera" => Some(Self::Soap),
            "canonical:genre:reality" | "canonical:genre:reality-tv" => Some(Self::Reality),
            _ => None,
        }
    }
}

/// What a relation subtype adds to its [`DiscoveryRelationKind`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscoveryRelationSubtype {
    /// Both belong to the TMDB collection with this id. The gateway names it
    /// only when a library title it was sent is in that same collection.
    SharedTmdbCollection(String),
    /// The same story told again, as another adaptation or a remake.
    AlternativeVersion,
    /// A recap or compilation of the library title.
    Summary,
    /// Any other subtype.
    Unknown,
}

impl DiscoveryRelationSubtype {
    const TMDB_COLLECTION_PREFIX: &'static str = "collection:tmdb:";

    /// The subtype a stored relation subtype names.
    pub fn from_wire(value: &str) -> Self {
        match Self::tmdb_collection_id(value) {
            Some(id) => Self::SharedTmdbCollection(id.to_string()),
            None => match value.trim().to_ascii_lowercase().as_str() {
                "alternative version" | "alternative_version" => Self::AlternativeVersion,
                "summary" => Self::Summary,
                _ => Self::Unknown,
            },
        }
    }

    /// The collection id a stored subtype names, when it names one.
    pub fn tmdb_collection_id(value: &str) -> Option<&str> {
        value
            .trim()
            .strip_prefix(Self::TMDB_COLLECTION_PREFIX)
            .filter(|id| !id.is_empty())
    }

    pub fn shared_tmdb_collection(&self) -> Option<&str> {
        match self {
            Self::SharedTmdbCollection(id) => Some(id),
            Self::AlternativeVersion | Self::Summary | Self::Unknown => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryHomeSectionCandidatesRecord {
    pub section: DiscoverySectionRecord,
    pub total_count: i64,
    pub items: Vec<DiscoveryHomeCandidate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryFacetRecord {
    pub run_id: String,
    pub facet_name: String,
    pub facet_value: String,
    pub smg_count: Option<i64>,
    pub local_count: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct EpisodeImageUrlUpdate {
    pub episode_id: String,
    pub image_url: Option<String>,
}

/// A season's poster address as the metadata gateway gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionPosterUrl {
    pub title_id: String,
    pub collection_id: String,
    pub poster_url: String,
}

/// One season's new poster address for
/// [`ShowRepository::update_collection_poster_urls`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionPosterUrlUpdate {
    pub collection_id: String,
    pub poster_url: String,
}

/// One episode row taking its number in another TVDB order. Everything else on
/// the row, its files, monitoring and history included, stays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeRenumber {
    pub episode_id: String,
    pub season_number: String,
    pub episode_number: String,
    /// The season's collection, or `None` when the season does not exist yet.
    pub collection_id: Option<String>,
    /// Set when the episode becomes, or stops being, a special.
    pub episode_type: Option<scryer_domain::EpisodeType>,
}

/// A title's episode rows moving from one TVDB order to another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpisodeOrderSwitch {
    pub renumbered: Vec<EpisodeRenumber>,
    /// Rows whose episode the new order replaces, or that only the order left
    /// behind holds. One with a file linked keeps the row, without numbers;
    /// the others are removed.
    pub retired_episode_ids: Vec<String>,
    /// Rows whose number the new order gives to another episode. They lose
    /// the number and are kept, with or without a file.
    pub displaced_episode_ids: Vec<String>,
    /// The order the rows follow afterwards; `None` is the official one.
    pub follows: Option<scryer_domain::NumberingBridgeSource>,
}

/// One episode's library layout as [`ShowRepository::apply_episode_layouts`]
/// writes it; `None` clears it back to the official numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeLayoutWrite {
    pub episode_id: String,
    pub layout: Option<scryer_domain::EpisodeLayout>,
    /// The entry key the layout's season is frozen under. When that entry's
    /// freeze loses to another entry already holding the season number, the
    /// store writes the episode back to official numbers instead.
    pub entry_key: Option<String>,
}

/// One write of a batch handed to [`ShowRepository::apply_episode_writes`].
#[derive(Clone, Debug)]
pub enum EpisodeWrite {
    Create(Episode),
    Update {
        episode_id: String,
        update: EpisodeUpdate,
    },
}

#[async_trait]
pub trait DiscoveryRepository: Send + Sync {
    async fn get_discovery_sync_state(
        &self,
        scope_key: &str,
    ) -> AppResult<Option<DiscoverySyncStateRecord>>;
    async fn upsert_discovery_sync_state(&self, state: &DiscoverySyncStateRecord) -> AppResult<()>;
    /// Persist the selected presentation and invalidate both generations atomically.
    async fn refresh_discovery_presentation(
        &self,
        language: &str,
        now: DateTime<Utc>,
    ) -> AppResult<()>;
    /// Whether the run was built for the currently selected presentation.
    async fn discovery_run_matches_presentation(&self, run_id: &str) -> AppResult<bool>;

    async fn try_acquire_discovery_sync_lease(
        &self,
        scope_key: &str,
        owner_id: &str,
        lease_expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> AppResult<bool>;
    async fn renew_discovery_sync_lease(
        &self,
        scope_key: &str,
        owner_id: &str,
        lease_expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> AppResult<bool>;
    async fn release_discovery_sync_lease(
        &self,
        scope_key: &str,
        owner_id: &str,
        now: DateTime<Utc>,
    ) -> AppResult<()>;
    async fn get_discovery_sync_run(&self, id: &str) -> AppResult<Option<DiscoverySyncRunRecord>>;
    async fn list_recent_discovery_sync_runs(
        &self,
        limit: i64,
    ) -> AppResult<Vec<DiscoverySyncRunRecord>>;
    async fn list_unacked_discovery_context_snapshot_runs(
        &self,
        limit: i64,
    ) -> AppResult<Vec<DiscoverySyncRunRecord>>;
    async fn upsert_discovery_sync_run(&self, run: &DiscoverySyncRunRecord) -> AppResult<()>;
    async fn commit_discovery_context_snapshot(
        &self,
        commit: &DiscoveryContextSnapshotCommit,
    ) -> AppResult<()>;
    async fn commit_discovery_context_incremental(
        &self,
        commit: &DiscoveryContextIncrementalCommit,
    ) -> AppResult<()>;
    async fn commit_discovery_public_feed(
        &self,
        commit: &DiscoveryPublicFeedCommit,
    ) -> AppResult<()>;
    async fn replace_discovery_submitted_subjects(
        &self,
        run_id: &str,
        subjects: &[DiscoverySubmittedSubjectRecord],
    ) -> AppResult<()>;
    async fn list_discovery_submitted_subjects(
        &self,
        run_id: &str,
    ) -> AppResult<Vec<DiscoverySubmittedSubjectRecord>>;
    /// The distinct title ids `run_id` submitted from `library_ids`, for a
    /// title read that cannot select them itself. `None` means the title
    /// store resolves the submitted set in its own query.
    async fn list_discovery_submitted_title_ids(
        &self,
        run_id: &str,
        library_ids: &[String],
    ) -> AppResult<Option<Vec<String>>> {
        let library_ids = library_ids.iter().collect::<HashSet<_>>();
        let mut seen = HashSet::new();
        Ok(Some(
            self.list_discovery_submitted_subjects(run_id)
                .await?
                .into_iter()
                .filter(|subject| {
                    subject
                        .library_id
                        .as_ref()
                        .is_some_and(|library_id| library_ids.contains(library_id))
                })
                .filter_map(|subject| subject.title_id)
                .filter(|title_id| seen.insert(title_id.clone()))
                .collect(),
        ))
    }
    /// The submitted subjects of `run_id` whose key is one of
    /// `subject_keys` and whose library is one of `library_ids`, in
    /// `list_discovery_submitted_subjects` order.
    async fn list_discovery_submitted_subjects_for_keys(
        &self,
        run_id: &str,
        library_ids: &[String],
        subject_keys: &[String],
    ) -> AppResult<Vec<DiscoverySubmittedSubjectRecord>> {
        if library_ids.is_empty() || subject_keys.is_empty() {
            return Ok(Vec::new());
        }
        let library_ids = library_ids.iter().collect::<HashSet<_>>();
        let subject_keys = subject_keys.iter().collect::<HashSet<_>>();
        Ok(self
            .list_discovery_submitted_subjects(run_id)
            .await?
            .into_iter()
            .filter(|subject| {
                subject_keys.contains(&subject.subject_key)
                    && subject
                        .library_id
                        .as_ref()
                        .is_some_and(|library_id| library_ids.contains(library_id))
            })
            .collect())
    }
    /// The distinct target keys and resolved title ids of every item whose
    /// base generation is one of `run_ids`, tombstoned or not.
    async fn list_discovery_item_targets(
        &self,
        run_ids: &[String],
    ) -> AppResult<Vec<DiscoveryItemTargetRecord>>;
    async fn upsert_pending_discovery_context_change(
        &self,
        change: &DiscoveryPendingContextChangeRecord,
    ) -> AppResult<()>;
    async fn get_pending_discovery_context_change(
        &self,
        id: &str,
    ) -> AppResult<Option<DiscoveryPendingContextChangeRecord>>;
    async fn delete_pending_discovery_context_change(&self, id: &str) -> AppResult<u64>;
    async fn list_all_pending_discovery_context_changes(
        &self,
        scope_key: &str,
    ) -> AppResult<Vec<DiscoveryPendingContextChangeRecord>>;
    async fn list_pending_discovery_context_changes(
        &self,
        scope_key: &str,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryPendingContextChangeRecord>>;
    async fn count_pending_discovery_context_changes(&self, scope_key: &str) -> AppResult<i64>;
    async fn clear_pending_discovery_context_changes_through_sequence(
        &self,
        scope_key: &str,
        last_seen_sequence: i64,
    ) -> AppResult<u64>;
    async fn replace_discovery_sections(
        &self,
        run_id: &str,
        sections: &[DiscoverySectionRecord],
    ) -> AppResult<()>;
    async fn replace_discovery_items(
        &self,
        run_id: &str,
        items: &[DiscoveryItemRecord],
    ) -> AppResult<()>;
    async fn replace_discovery_facets(
        &self,
        run_id: &str,
        facets: &[DiscoveryFacetRecord],
    ) -> AppResult<()>;
    async fn list_discovery_sections(
        &self,
        run_id: &str,
        surface: Option<&str>,
    ) -> AppResult<Vec<DiscoverySectionRecord>>;
    /// Public section candidates, `limit_per_section` deep. `section_ids`
    /// narrows the load to those sections; empty loads every public section.
    /// `excluded_identity_keys`, lower-case target keys, are left out before
    /// the limit, so a section fills with what is left.
    #[allow(clippy::too_many_arguments)]
    async fn list_public_discovery_section_items(
        &self,
        run_id: &str,
        section_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit_per_section: i64,
    ) -> AppResult<Vec<DiscoveryHomeSectionCandidatesRecord>>;
    /// [`Self::list_public_discovery_section_items`] for a caller that already
    /// read the run's public sections (`list_discovery_sections(run_id,
    /// Some("public"))`), so they are not read again.
    #[allow(clippy::too_many_arguments)]
    async fn list_public_discovery_section_items_in(
        &self,
        run_id: &str,
        public_sections: &[DiscoverySectionRecord],
        section_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit_per_section: i64,
    ) -> AppResult<Vec<DiscoveryHomeSectionCandidatesRecord>> {
        let _ = public_sections;
        self.list_public_discovery_section_items(
            run_id,
            section_ids,
            allowed_media_kinds,
            include_unresolved,
            excluded_identity_keys,
            filters,
            limit_per_section,
        )
        .await
    }
    /// The personalized pool. Rows the gateway marked as owned in the
    /// submitted context are left out unless `include_owned` is set.
    #[allow(clippy::too_many_arguments)]
    async fn list_personalized_discovery_home_items(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        include_owned: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryHomeCandidate>>;
    #[allow(clippy::too_many_arguments)]
    async fn list_personalized_complete_collection_items(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryHomeCandidate>>;
    async fn list_personalized_discovery_facets(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        leave_out_adult: bool,
    ) -> AppResult<Vec<DiscoveryFacetRecord>>;
    #[allow(clippy::too_many_arguments)]
    async fn list_discovery_home_top_rated_items(
        &self,
        public_run_id: Option<&str>,
        context_run_id: Option<&str>,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        owned_library_ids: &[String],
        excluded_identity_keys: &[String],
        include_unresolved: bool,
        filters: &DiscoveryHomeFilters,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryHomeCandidate>>;
    async fn hydrate_discovery_home_candidates(
        &self,
        candidates: &mut [DiscoveryHomeCandidate],
    ) -> AppResult<()>;
    async fn hydrate_discovery_home_hero(
        &self,
        candidate: &mut DiscoveryHomeCandidate,
    ) -> AppResult<()>;
    #[allow(clippy::too_many_arguments)]
    async fn list_discovery_home_filter_options(
        &self,
        public_run_id: Option<&str>,
        context_run_id: Option<&str>,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        leave_out_adult: bool,
    ) -> AppResult<DiscoveryHomeFilterOptions>;
    /// The distinct stored values of `field` over the same titles
    /// [`Self::list_discovery_home_filter_options`] reads, sorted and at most
    /// `limit` of them, for a filter picker.
    #[allow(clippy::too_many_arguments)]
    async fn list_discovery_value_options(
        &self,
        _public_run_id: Option<&str>,
        _context_run_id: Option<&str>,
        _readable_library_ids: &[String],
        _allowed_media_kinds: &[String],
        _include_unresolved: bool,
        _leave_out_adult: bool,
        _field: DiscoveryValueField,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }
    /// Enrich only sidebar cards chosen by the application composer.
    /// In-memory repositories already return complete fixture records.
    async fn hydrate_catalog_discovery_items(
        &self,
        _items: &mut [DiscoveryItemRecord],
    ) -> AppResult<()> {
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    async fn list_catalog_public_discovery_items(
        &self,
        run_id: &str,
        owned_library_ids: &[String],
        excluded_identity_keys: &[String],
        media_kind: &str,
        include_unresolved: bool,
        leave_out_adult: bool,
        limit: i64,
    ) -> AppResult<CatalogDiscoveryCandidatesRecord>;
    #[allow(clippy::too_many_arguments)]
    async fn list_catalog_public_discovery_sections(
        &self,
        run_id: &str,
        owned_library_ids: &[String],
        excluded_identity_keys: &[String],
        media_kind: &str,
        include_unresolved: bool,
        leave_out_adult: bool,
        limit_per_section: i64,
    ) -> AppResult<Vec<CatalogDiscoverySectionCandidatesRecord>>;
    #[allow(clippy::too_many_arguments)]
    async fn list_catalog_personalized_discovery_items(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        excluded_identity_keys: &[String],
        media_kind: &str,
        include_unresolved: bool,
        leave_out_adult: bool,
        limit: i64,
    ) -> AppResult<CatalogDiscoveryCandidatesRecord>;
    async fn query_discovery_items(
        &self,
        query: &DiscoveryItemsStorageQuery,
    ) -> AppResult<DiscoveryItemsPageRecord>;
    /// One stored item's rank components, in SMG's order, read from its
    /// packed rank blob. Empty when the item has none or was stored before
    /// components were kept this way. The caller has already checked the
    /// actor may see the item.
    async fn discovery_item_rank_components(
        &self,
        item_id: &str,
    ) -> AppResult<Vec<crate::discovery_rank::DiscoveryRankComponent>>;
    /// The page `query_discovery_items` returns, without its total count.
    async fn query_discovery_items_uncounted(
        &self,
        query: &DiscoveryItemsStorageQuery,
    ) -> AppResult<Vec<DiscoveryItemRecord>> {
        Ok(self.query_discovery_items(query).await?.items)
    }
    /// The `target_key` (or `id` for a blank key) of each item in the page
    /// `query_discovery_items` returns, in page order.
    async fn query_discovery_item_identity_keys(
        &self,
        query: &DiscoveryItemsStorageQuery,
    ) -> AppResult<Vec<String>> {
        Ok(self
            .query_discovery_items(query)
            .await?
            .items
            .into_iter()
            .map(|item| {
                if item.target_key.trim().is_empty() {
                    item.id
                } else {
                    item.target_key
                }
            })
            .collect())
    }
    async fn count_discovery_browse_labels(
        &self,
        query: &DiscoveryItemsStorageQuery,
        labels: &[(String, String)],
    ) -> AppResult<Vec<i64>> {
        let mut counts = Vec::with_capacity(labels.len());
        for label in labels {
            let mut query = query.clone();
            query.browse_label = Some(label.clone());
            query.limit = 0;
            counts.push(self.query_discovery_items(&query).await?.total_count);
        }
        Ok(counts)
    }
    async fn replace_title_more_like_this_items(
        &self,
        title_id: &str,
        language: &str,
        items: &[DiscoveryItemRecord],
    ) -> AppResult<()>;
    async fn list_title_more_like_this_items(
        &self,
        title_id: &str,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryItemRecord>>;
    async fn list_discovery_items_for_generation(
        &self,
        base_generation_id: &str,
    ) -> AppResult<Vec<DiscoveryItemRecord>>;
    async fn list_discovery_facets(&self, run_id: &str) -> AppResult<Vec<DiscoveryFacetRecord>>;
    async fn prune_discovery_history(
        &self,
        scope_key: &str,
        retain_successful_per_kind: usize,
        diagnostic_cutoff: DateTime<Utc>,
    ) -> AppResult<DiscoveryPruneReport>;

    /// Records a library graph build that produced no graph. Any earlier
    /// failed run for the facet is replaced; the last complete graph stays.
    async fn record_failed_library_graph_run(&self, run: &LibraryGraphRunRecord) -> AppResult<()>;
    /// Writes a complete graph under its new run id, then deletes every other
    /// run for the facet, in one transaction.
    async fn commit_library_graph(&self, snapshot: &LibraryGraphSnapshotRecord) -> AppResult<()>;
    /// The newest complete graph for a facet.
    async fn get_latest_library_graph(
        &self,
        facet: &str,
    ) -> AppResult<Option<LibraryGraphSnapshotRecord>>;
    /// When the newest complete graph for a facet was built, without reading
    /// the graph. The outer `None` means no complete graph is stored.
    async fn get_latest_library_graph_generated_at(
        &self,
        facet: &str,
    ) -> AppResult<Option<Option<String>>> {
        Ok(self
            .get_latest_library_graph(facet)
            .await?
            .map(|snapshot| snapshot.run.generated_at))
    }
    /// The newest run for a facet, complete or failed.
    async fn get_latest_library_graph_run(
        &self,
        facet: &str,
    ) -> AppResult<Option<LibraryGraphRunRecord>>;
    /// Whether the facet has a complete graph stored.
    async fn has_complete_library_graph(&self, facet: &str) -> AppResult<bool>;
    /// Deletes every run of a facet, with its graph.
    async fn delete_library_graph_runs(&self, facet: &str) -> AppResult<()>;

    /// The cached related titles of `target_key` in `language`, whatever
    /// their age.
    async fn get_discovery_neighbor_cache(
        &self,
        target_key: &str,
        language: &str,
    ) -> AppResult<Option<DiscoveryNeighborCacheRecord>>;

    /// Stores `record` in place of any earlier entry for the same key and
    /// language, and drops every entry fetched before `expire_before`.
    async fn replace_discovery_neighbor_cache(
        &self,
        record: &DiscoveryNeighborCacheRecord,
        expire_before: DateTime<Utc>,
    ) -> AppResult<()>;
}

/// The catalog titles a title-history page read covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleHistoryTitleScope<'a> {
    /// Exactly these titles.
    Titles(&'a [String]),
    /// Every title in these libraries, resolved by the store in the same
    /// statement instead of as an id list.
    Libraries(&'a [String]),
    /// Every title a catalog filter matches, tested by the store in the same
    /// statement through the title store's own predicate.
    Matching(&'a TitleSqlPredicate),
}

/// A catalog filter compiled by the title store into its own query language,
/// for another store of the same datastore to run inside its statement. Its
/// content is private to the stores that share it.
#[derive(Clone)]
pub struct TitleSqlPredicate(std::sync::Arc<dyn std::any::Any + Send + Sync>);

impl TitleSqlPredicate {
    pub fn new<T: std::any::Any + Send + Sync>(predicate: T) -> Self {
        Self(std::sync::Arc::new(predicate))
    }

    pub fn downcast_ref<T: std::any::Any>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}

impl std::fmt::Debug for TitleSqlPredicate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TitleSqlPredicate")
    }
}

impl PartialEq for TitleSqlPredicate {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for TitleSqlPredicate {}

/// The titles a catalog filter matches, as a title store hands them to a
/// read of another table.
#[derive(Clone, Debug)]
pub enum TitleCatalogMatch {
    /// Every matching title. A store answers with ids when fewer than two
    /// titles match, or when it cannot compile the filter.
    Ids(Vec<String>),
    /// At least two titles match; the predicate tests a title in the
    /// reader's statement.
    Predicate(TitleSqlPredicate),
}

/// Stored values and related metadata required by a title list consumer.
///
/// All fields default to on, so a caller that never thinks about the
/// projection keeps the whole record. Turning one off is an assertion that the
/// consumer does not read that field — the store is free to skip the query
/// that fills it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleListProjection {
    pub include_external_ids: bool,
    pub include_canonical_tags: bool,
    pub row: TitleRowProjection,
}

/// Stored title values required by a read. Identity and authorization fields
/// remain available to nested resolvers even when they are not displayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleRowProjection {
    pub name: bool,
    pub monitored: bool,
    pub tags: bool,
    pub root_folder_id: bool,
    pub created_by: bool,
    pub created_at: bool,
    pub year: bool,
    pub overview: bool,
    pub poster: bool,
    pub background: bool,
    pub sort_title: bool,
    pub catalog_sort_key: bool,
    pub slug: bool,
    pub imdb_id: bool,
    pub runtime_minutes: bool,
    pub popularity: bool,
    pub content_status: bool,
    pub language: bool,
    pub first_aired: bool,
    pub network: bool,
    pub studio: bool,
    pub country: bool,
    pub aliases: bool,
    pub tagged_aliases: bool,
    pub metadata_language: bool,
    pub metadata_fetched_at: bool,
    pub min_availability: bool,
    pub digital_release_date: bool,
    pub movie_release_dates: bool,
    pub folder_path: bool,
}

impl Default for TitleRowProjection {
    fn default() -> Self {
        Self::ALL
    }
}

impl TitleRowProjection {
    pub const ALL: Self = Self {
        name: true,
        monitored: true,
        tags: true,
        root_folder_id: true,
        created_by: true,
        created_at: true,
        year: true,
        overview: true,
        poster: true,
        background: true,
        sort_title: true,
        catalog_sort_key: true,
        slug: true,
        imdb_id: true,
        runtime_minutes: true,
        popularity: true,
        content_status: true,
        language: true,
        first_aired: true,
        network: true,
        studio: true,
        country: true,
        aliases: true,
        tagged_aliases: true,
        metadata_language: true,
        metadata_fetched_at: true,
        min_availability: true,
        digital_release_date: true,
        movie_release_dates: true,
        folder_path: true,
    };
}

impl Default for TitleListProjection {
    fn default() -> Self {
        Self {
            include_external_ids: true,
            include_canonical_tags: true,
            row: TitleRowProjection::ALL,
        }
    }
}

impl TitleListProjection {
    /// Canonical metadata tags live in their own tables, so hydrating them
    /// costs a second query bound to every id the list returned — thousands of
    /// placeholders and tens of thousands of joined rows on a large library.
    /// Folder-ownership lookups, counters and job fan-in read the row only, and
    /// they run often enough that the tag query shows up as pool pressure.
    pub const fn without_canonical_tags() -> Self {
        Self {
            include_external_ids: true,
            include_canonical_tags: false,
            row: TitleRowProjection::ALL,
        }
    }

    pub const fn without_external_ids(mut self) -> Self {
        self.include_external_ids = false;
        self
    }
}

/// The shape of one show's stored episode list, specials left out, as of one
/// day. An episode has aired when its air date is on or before that day.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleEpisodeShape {
    pub season_count: i64,
    pub aired_episode_count: i64,
    pub unaired_episode_count: i64,
    /// Aired episodes with a live primary file.
    pub aired_episode_file_count: i64,
    /// Aired, monitored episodes without a live primary file.
    pub missing_episode_count: i64,
    pub latest_season_number: Option<i64>,
    pub latest_aired_episode_date: Option<String>,
    pub next_episode_air_date: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct TitleCounts {
    pub total: usize,
    pub monitored: usize,
    pub movie: usize,
    pub series: usize,
    pub anime: usize,
    /// Stored titles whose facet this build cannot read. In no other count.
    pub unreadable: usize,
}

/// One projected name, as the relaxed spelling lane compares it.
///
/// These rows are the persisted replacement for the per-process spelling
/// index: every name the catalog answers to, with the forms the comparison
/// needs already computed.
#[derive(Clone, Debug)]
pub struct TitleNameCandidate {
    pub title_id: String,
    /// The title's stored facet. A title whose facet cannot be read still
    /// answers with its names, so a release that could be it stays ambiguous.
    pub facet: Result<MediaFacet, scryer_domain::UnreadableFacet>,
    /// The name as the catalog wrote it. Only the numbers guard reads this:
    /// the Roman-numeral rule decides `Rocky II` from letter case, which the
    /// forms below have lowercased away.
    pub raw_term: String,
    /// The full lookup form, a trailing year included.
    pub literal_term: String,
    /// The form the spelling lane compares: the lookup form without a name's
    /// own trailing year.
    pub match_term: String,
    /// The year this name asserts, its own or the title's.
    pub match_year: Option<i32>,
    pub language_tag: Option<String>,
}

/// One bucket of the persisted name index: a single facet, script and numbers
/// guard, which is exactly the key the in-memory index bucketed on.
#[derive(Clone, Debug)]
pub struct TitleNameBucketQuery<'a> {
    /// `None` searches every facet, as the matcher does when no facet hint
    /// narrows the release.
    pub facet: Option<&'a str>,
    pub script: &'a str,
    pub numbers_key: &'a str,
    /// The bounded-distance lane: the widest edit distance a caller will
    /// admit for this anchor, discovery and collision guard together. `None`
    /// asks for the equality lanes only.
    ///
    /// A store serves this from the persisted fuzzy index, not from SQL:
    /// "within n edits of" is not an equality, and no index on a text column
    /// answers it. A store with no index attached answers the equality lanes
    /// alone, which is a narrower result, never a wrong one.
    pub typo_distance: Option<u8>,
    /// Equality lanes. No length band bounds these: a romanization or a
    /// locale-equal spelling can differ from the observed name by any number
    /// of characters, so they are fetched by key.
    pub match_term: &'a str,
    /// The observed name's key under every registered romanization rule set
    /// that reads its script; a release name carries no language tag to pick
    /// one. Empty when none applies.
    pub romanization_keys: &'a [String],
    /// The scripts of the catalog names those keys can answer to, when a rule
    /// set reads a catalog name in another script than the observed name's (a
    /// Cyrillic name against its Latin transliteration). Only the
    /// romanization lane reads them, and only by key; every other lane stays
    /// in `script`. Empty keeps that lane in `script` too.
    pub romanization_scripts: &'a [&'static str],
    pub collation_keys: &'a [(&'static str, Vec<u8>)],
    /// Guard on how many index hits are hydrated, so a pathological bucket
    /// cannot turn one release into a catalog-sized read. The equality lanes
    /// are never capped.
    pub limit: i64,
}

/// Name, aliases and tagged aliases in their lookup form, deduplicated. This
/// is what the persisted projection keys its exact lane on.
pub fn title_lookup_forms(title: &Title) -> Vec<String> {
    let title = title.with_custom_search_aliases();
    let mut forms = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for name in std::iter::once(title.name.as_str())
        .chain(title.aliases.iter().map(String::as_str))
        .chain(title.tagged_aliases.iter().map(|alias| alias.name.as_str()))
    {
        let form = scryer_domain::title_spelling::title_lookup_form(name);
        // An alias that is only `vol 1`
        // (or the like) names no title; the main name is always kept.
        if !forms.is_empty() && crate::acquisition_release_search::generic_key(&form) {
            continue;
        }
        if !form.is_empty() && seen.insert(form.clone()) {
            forms.push(form);
        }
    }
    forms
}

/// The projection rows a title would produce, derived in memory.
///
/// The SQL store reads these from `title_search_terms`; this is the same
/// derivation for repositories that have no projection behind them, and the
/// reason both agree is that the forms come from one place in the domain.
pub fn title_name_candidates(title: &Title) -> Vec<TitleNameCandidate> {
    let title = title.with_custom_search_aliases();
    let mut seen = std::collections::HashSet::new();
    title
        .tagged_aliases
        .iter()
        .map(|alias| (alias.name.as_str(), Some(alias.language.as_str())))
        .chain(std::iter::once((
            title.name.as_str(),
            title.metadata_language.as_deref(),
        )))
        .chain(
            title
                .aliases
                .iter()
                .map(|name| (name.as_str(), title.metadata_language.as_deref())),
        )
        .filter_map(|(name, language)| {
            let literal_term = scryer_domain::title_spelling::title_lookup_form(name);
            if literal_term.is_empty() || !seen.insert((literal_term.clone(), language)) {
                return None;
            }
            let (match_term, match_year) =
                scryer_domain::title_spelling::title_match_form(name, &title.name, title.year);
            (!match_term.is_empty()).then(|| TitleNameCandidate {
                title_id: title.id.clone(),
                facet: Ok(title.facet.clone()),
                raw_term: name.to_string(),
                literal_term,
                match_term,
                match_year,
                language_tag: language.map(str::to_string),
            })
        })
        .collect()
}

/// Orders library scopes by library id, then by the facet's stored name.
pub fn sort_library_scopes(scopes: &mut [(String, MediaFacet)]) {
    scopes.sort_by(|a, b| (a.0.as_str(), a.1.as_str()).cmp(&(b.0.as_str(), b.1.as_str())));
}

/// The in-memory half of the candidate-discovery port.
///
/// Repositories with no projection behind them — the null repository, the test
/// fakes, a matcher over an explicitly supplied set of titles — answer from
/// these, and the SQL store answers the same questions with indexed queries.
/// One derivation, two readers.
pub fn titles_matching_lookup_keys(titles: Vec<Title>, keys: &[String]) -> Vec<Title> {
    if keys.is_empty() {
        return Vec::new();
    }
    let wanted = keys.iter().collect::<std::collections::HashSet<_>>();
    titles
        .into_iter()
        .filter(|title| {
            title_lookup_forms(title)
                .iter()
                .any(|form| wanted.contains(form))
        })
        .collect()
}

/// Like [`titles_matching_lookup_keys`], but a name matches when either its
/// lookup form or its year-stripped shape is asked for: an RSS anchor of
/// `tide chart` has to reach a catalog name of `Tide Chart 2023`.
pub fn titles_matching_lookup_key_shapes(titles: Vec<Title>, keys: &[String]) -> Vec<Title> {
    if keys.is_empty() {
        return Vec::new();
    }
    let wanted = keys.iter().collect::<std::collections::HashSet<_>>();
    titles
        .into_iter()
        .filter(|title| {
            title_lookup_forms(title).iter().any(|form| {
                wanted.contains(form)
                    || wanted.contains(
                        &scryer_domain::title_spelling::strip_trailing_year(form).to_string(),
                    )
            })
        })
        .collect()
}

pub fn titles_matching_external_id(titles: Vec<Title>, source: &str, value: &str) -> Vec<Title> {
    let value = value.trim();
    if value.is_empty() {
        return Vec::new();
    }
    titles
        .into_iter()
        .filter(|title| {
            title.external_ids.iter().any(|external_id| {
                external_id.source.eq_ignore_ascii_case(source)
                    && external_id.value.trim().eq_ignore_ascii_case(value)
            })
        })
        .collect()
}

pub fn lookup_keys_claimed_by_others(
    titles: &[Title],
    title_id: &str,
    keys: &[String],
) -> Vec<String> {
    if keys.is_empty() {
        return Vec::new();
    }
    let mut claimed = std::collections::HashSet::new();
    for title in titles.iter().filter(|title| title.id != title_id) {
        for form in title_lookup_forms(title) {
            claimed.insert(scryer_domain::title_spelling::strip_trailing_year(&form).to_string());
        }
    }
    keys.iter()
        .filter(|key| claimed.contains(scryer_domain::title_spelling::strip_trailing_year(key)))
        .cloned()
        .collect()
}

/// The whole bucket, uncapped: an in-memory set is the caller's own and is
/// never the catalog, so there is nothing to bound it against.
pub fn name_candidates_in_bucket(
    titles: &[Title],
    query: &TitleNameBucketQuery<'_>,
) -> Vec<TitleNameCandidate> {
    let mut candidates = Vec::new();
    for title in titles {
        if query
            .facet
            .is_some_and(|facet| facet != title.facet.as_str())
        {
            continue;
        }
        for candidate in title_name_candidates(title) {
            let script =
                scryer_domain::title_spelling::title_script(&candidate.match_term).as_str();
            let numbers_key = scryer_domain::title_spelling::title_numbers_key(&candidate.raw_term);
            if numbers_key != query.numbers_key {
                continue;
            }
            // A name in another script is in reach only by its romanization
            // key, which is how the persisted index reads it.
            if script != query.script
                && !(query.romanization_scripts.contains(&script)
                    && scryer_domain::title_normalization::romanization_key(
                        &candidate.match_term,
                        candidate.language_tag.as_deref(),
                    )
                    .is_some_and(|key| query.romanization_keys.contains(&key)))
            {
                continue;
            }
            candidates.push(candidate);
        }
    }
    candidates
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryContextTitle {
    pub id: String,
    pub library_id: String,
    pub name: String,
    pub facet: MediaFacet,
    pub external_ids: Vec<scryer_domain::ExternalId>,
    pub genres: Vec<String>,
    /// When the title was added; the library graph prefers recent titles
    /// when a facet is over the gateway's subject cap.
    pub created_at: DateTime<Utc>,
}

impl From<&Title> for DiscoveryContextTitle {
    fn from(title: &Title) -> Self {
        Self {
            id: title.id.clone(),
            library_id: title.library_id.clone(),
            name: title.name.clone(),
            facet: title.facet.clone(),
            external_ids: title.external_ids.clone(),
            genres: title
                .canonical_tags
                .iter()
                .filter(|tag| tag.category.eq_ignore_ascii_case("genre"))
                .map(|tag| tag.name.clone())
                .collect(),
            created_at: title.created_at,
        }
    }
}

/// Optional presentation work selected by the caller; authorization is always evaluated.
#[derive(Clone, Copy, Debug, Default)]
pub struct DiscoveryHomeProjection {
    pub full_cards: bool,
    pub hero: bool,
    pub browse_labels: bool,
    pub facets: bool,
}

/// Only the catalog evidence consumed by Discovery rail composition.
#[derive(Clone, Debug)]
pub struct DiscoveryAffinityTitle {
    pub id: String,
    pub facet: MediaFacet,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    /// The title's original language as hydrated, unnormalized.
    pub language: Option<String>,
    /// The title's origin country as hydrated, unnormalized.
    pub country: Option<String>,
}

/// A deleted title whose recycle-bin entries housekeeping still has to remove
/// for good, with the library whose bins hold them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleRecyclePurge {
    pub title_id: String,
    pub library_id: String,
    /// When the title's delete recorded it.
    pub recorded_at: DateTime<Utc>,
}

#[async_trait]
pub trait TitleRepository: Send + Sync {
    /// SQL implementations join the submitted generation without hydrating titles.
    /// A token the datastore replaces in the same transaction as any write
    /// the affinity read depends on: a title added, removed, moved to another
    /// library or facet, a change to its metadata tags or their sources, or a
    /// change to a run's submitted subjects. `None` when the store keeps no
    /// such token, which leaves affinity profiles uncached.
    async fn discovery_affinity_revision(&self) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn list_discovery_affinity_titles(
        &self,
        library_ids: &[String],
        _run_id: Option<&str>,
        submitted_title_ids: &[String],
    ) -> AppResult<Vec<DiscoveryAffinityTitle>> {
        let mut titles = self.list_for_libraries(None, library_ids, None).await?;
        let submitted = submitted_title_ids
            .iter()
            .collect::<std::collections::HashSet<_>>();
        let selected = titles.iter().any(|title| submitted.contains(&title.id));
        if selected {
            titles.retain(|title| submitted.contains(&title.id));
        }
        Ok(titles
            .into_iter()
            .map(|title| DiscoveryAffinityTitle {
                id: title.id,
                facet: title.facet,
                canonical_tags: title.canonical_tags,
                language: title.language,
                country: title.country,
            })
            .collect())
    }

    /// Identity and genre evidence for discovery, without presentation metadata.
    async fn list_discovery_context_titles(&self) -> AppResult<Vec<DiscoveryContextTitle>> {
        Ok(self
            .list(None, None)
            .await?
            .iter()
            .map(DiscoveryContextTitle::from)
            .collect())
    }

    /// Aggregate counts without hydrating catalog records. SQL stores override this.
    async fn title_counts(&self) -> AppResult<TitleCounts> {
        let mut counts = TitleCounts::default();
        for title in self.list(None, None).await? {
            counts.total += 1;
            counts.monitored += usize::from(title.monitored);
            match title.facet {
                MediaFacet::Movie => counts.movie += 1,
                MediaFacet::Series => counts.series += 1,
                MediaFacet::Anime => counts.anime += 1,
            }
        }
        Ok(counts)
    }
    async fn list(&self, facet: Option<MediaFacet>, query: Option<String>)
    -> AppResult<Vec<Title>>;
    /// Counts titles whose own quality profile is the supplied profile ID,
    /// compared without case after trimming.
    async fn count_by_quality_profile_id(&self, profile_id: &str) -> AppResult<u64> {
        let profile_id = profile_id.trim();
        if profile_id.is_empty() {
            return Ok(0);
        }
        Ok(self
            .list(None, None)
            .await?
            .into_iter()
            .filter(|title| {
                title
                    .options
                    .quality_profile_id
                    .as_deref()
                    .is_some_and(|value| value.trim().eq_ignore_ascii_case(profile_id))
            })
            .count() as u64)
    }
    /// Every registry row with the number of titles currently carrying its
    /// label, ordered by label. Reading the registry is unprivileged, so this
    /// is the one tag method every repository is expected to answer.
    async fn list_title_tag_definitions(&self) -> AppResult<Vec<TitleTagDefinitionSummary>> {
        Ok(Vec::new())
    }

    /// Every defined label, ordered, with no membership counts.
    ///
    /// The registry gate runs on every title add, every raw tag write, every
    /// tag patch, and every lifecycle candidate the executor touches. Those
    /// paths only need to know whether a label exists; the counted list scans
    /// every bag per definition and must not be paid there. Repositories that
    /// keep a real table override this with a plain `SELECT label`.
    async fn list_title_tag_labels(&self) -> AppResult<Vec<String>> {
        Ok(self
            .list_title_tag_definitions()
            .await?
            .into_iter()
            .map(|summary| summary.definition.label)
            .collect())
    }

    async fn get_title_tag_definition(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::TitleTagDefinition>> {
        let _ = id;
        Ok(None)
    }

    /// Insert a registry row. A label that already exists is a validation
    /// error, not a repository error: the caller reports it to a human.
    async fn create_title_tag_definition(
        &self,
        definition: &scryer_domain::TitleTagDefinition,
    ) -> AppResult<scryer_domain::TitleTagDefinition> {
        let _ = definition;
        Err(title_tag_registry_unsupported())
    }

    /// Rename and/or re-describe a registry row and return it with how many
    /// titles and series movies carry it. Memberships point at the row, so a
    /// rename reaches every holder without rewriting them.
    ///
    /// `label` of `None` leaves the label alone; `description` of `None` leaves
    /// the description alone, `Some(None)` clears it.
    ///
    /// Delay-profile tag lists are not rewritten here: they live in the
    /// settings catalog, behind a different repository, so the application
    /// service does that half immediately afterwards.
    async fn update_title_tag_definition(
        &self,
        id: &str,
        label: Option<String>,
        description: Option<Option<String>>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<(
        scryer_domain::TitleTagDefinition,
        crate::TitleTagMembershipCounts,
    )> {
        let _ = (id, label, description, updated_at);
        Err(title_tag_registry_unsupported())
    }

    /// Remove a registry row and strip its label from every title and every
    /// series movie in the same transaction. Returns the row that was removed
    /// and what the strip touched.
    async fn delete_title_tag_definition(
        &self,
        id: &str,
    ) -> AppResult<(
        scryer_domain::TitleTagDefinition,
        crate::TitleTagMembershipCounts,
    )> {
        let _ = id;
        Err(title_tag_registry_unsupported())
    }

    /// Patch one title's user tags as a read-modify-write inside a single
    /// transaction, so a concurrent options save and a tag save cannot clobber
    /// each other's half of the bag.
    ///
    /// `add` and `remove` carry already-normalized, already-registry-validated
    /// labels; `remove` is applied first so a label in both lists ends up
    /// present. Reserved `scryer:` entries are preserved exactly as stored, and
    /// the result is refused unless [`crate::title_tag_count_allowed`] allows it.
    async fn update_user_tags(
        &self,
        title_id: &str,
        add: &[String],
        remove: &[String],
    ) -> AppResult<Title> {
        let _ = (title_id, add, remove);
        Err(title_tag_registry_unsupported())
    }

    /// Record that a title's files now follow its current library layout,
    /// by adding [`scryer_domain::LIBRARY_LAYOUT_APPLIED_TAG`]. Writes nothing
    /// when the tag is already there. Returns whether the title carries the
    /// tag afterwards.
    async fn set_library_layout_applied(&self, title_id: &str) -> AppResult<bool> {
        let _ = title_id;
        Ok(false)
    }

    /// [`Self::set_library_layout_applied`] for many titles in one write.
    /// The default fans out per title; SQL stores write every title in one
    /// transaction.
    async fn set_library_layout_applied_for_titles(&self, title_ids: &[String]) -> AppResult<()> {
        for title_id in title_ids {
            self.set_library_layout_applied(title_id).await?;
        }
        Ok(())
    }

    async fn list_without_external_ids(
        &self,
        facet: Option<MediaFacet>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        self.list(facet, query).await
    }
    /// One title list read with its projection spelled out, for callers that
    /// know they do not need the whole record.
    ///
    /// `library_ids` of `None` means every library. The default routes back to
    /// the projection-free reads and ignores
    /// [`TitleListProjection::include_canonical_tags`]: a repository that keeps
    /// whole `Title` values in memory already holds the tags, so honouring the
    /// hint is a store concern and skipping it here stays safe.
    async fn list_with_projection(
        &self,
        facet: Option<MediaFacet>,
        library_ids: Option<&[String]>,
        query: Option<String>,
        projection: TitleListProjection,
    ) -> AppResult<Vec<Title>> {
        match (library_ids, projection.include_external_ids) {
            (None, true) => self.list(facet, query).await,
            (None, false) => self.list_without_external_ids(facet, query).await,
            (Some(library_ids), true) => self.list_for_libraries(facet, library_ids, query).await,
            (Some(library_ids), false) => {
                self.list_for_libraries_without_external_ids(facet, library_ids, query)
                    .await
            }
        }
    }
    /// Ids of the titles in `library_ids`, in list order (`LOWER(name)`, then
    /// id), at most `limit` of them. The same titles in the same order as
    /// [`Self::list_with_projection`] for those libraries; a store reads only
    /// the id. An empty `library_ids` holds no titles.
    async fn list_title_ids_for_libraries(
        &self,
        library_ids: &[String],
        limit: Option<usize>,
    ) -> AppResult<Vec<String>> {
        if library_ids.is_empty() || limit == Some(0) {
            return Ok(Vec::new());
        }
        let titles = self
            .list_with_projection(
                None,
                Some(library_ids),
                None,
                TitleListProjection::without_canonical_tags().without_external_ids(),
            )
            .await?;
        Ok(titles
            .into_iter()
            .take(limit.unwrap_or(usize::MAX))
            .map(|title| title.id)
            .collect())
    }
    /// Title ids after `after` in id order, of one library or all, at most
    /// `limit`: a resumable walk of the catalog that reads only ids.
    async fn list_title_ids_after(
        &self,
        library_id: Option<&str>,
        after: &str,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        let mut ids = self
            .list(None, None)
            .await?
            .into_iter()
            .filter(|title| title.id.as_str() > after)
            .filter(|title| library_id.is_none_or(|library| title.library_id == library))
            .map(|title| title.id)
            .collect::<Vec<_>>();
        ids.sort();
        ids.truncate(limit);
        Ok(ids)
    }
    /// Ids of the titles in `library_ids` that pass `filter`, the same titles
    /// [`Self::list_for_libraries_catalog`] lists under it, in no set order.
    /// A store splits a long `filter.title_ids` across statements to stay
    /// inside its bind limit; pages pick the rows they show from their own
    /// sets and keep the ones whose title is here.
    async fn list_title_ids_matching_catalog_filter(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        filter: TitleCatalogFilter,
    ) -> AppResult<Vec<String>> {
        const PAGE: usize = 1000;
        let mut ids = Vec::new();
        let mut offset = 0;
        loop {
            let page = self
                .list_for_libraries_catalog(
                    facet.clone(),
                    library_ids,
                    None,
                    filter.clone(),
                    TitleCatalogSort::default(),
                    PAGE,
                    offset,
                    TitleListProjection::without_canonical_tags().without_external_ids(),
                    crate::TitleCatalogAggregates::default(),
                )
                .await?;
            let count = page.items.len();
            ids.extend(page.items.into_iter().map(|title| title.id));
            if count < PAGE {
                return Ok(ids);
            }
            offset += count;
        }
    }
    /// The titles in `library_ids` that pass `filter`, for a read of another
    /// table to keep to. A SQL store answers with its predicate once two
    /// titles match, so the reader tests titles in its own statement; the
    /// default lists every id.
    async fn title_catalog_match(
        &self,
        library_ids: &[String],
        filter: TitleCatalogFilter,
    ) -> AppResult<TitleCatalogMatch> {
        Ok(TitleCatalogMatch::Ids(
            self.list_title_ids_matching_catalog_filter(None, library_ids, filter)
                .await?,
        ))
    }
    /// How many titles one library holds, for the request-rule
    /// `library_title_count` fact (spec 0003 §3.2).
    ///
    /// Defaulted over `list_for_libraries` rather than left abstract: it is a
    /// single scalar feeding one advisory fact, every implementation can answer
    /// it, and a store is free to override it with a `SELECT COUNT(*)`. The
    /// default reads more rows than it needs; the fact is not on a hot loop —
    /// one call per request evaluation.
    async fn count_titles_in_library(&self, library_id: &str) -> AppResult<u64> {
        let library_id = library_id.trim();
        if library_id.is_empty() {
            return Ok(0);
        }
        let library_ids = [library_id.to_string()];
        Ok(self
            .list_for_libraries(None, &library_ids, None)
            .await?
            .len() as u64)
    }
    /// Titles in `library_id`, other than `exclude_title_id`, that record a
    /// folder path the caller should test for ownership of one folder.
    ///
    /// `match_candidates` are the stored spellings of that folder from
    /// [`crate::stored_paths::folder_path_match_candidates`]; a repository that
    /// can index `folder_path` narrows to them in SQL instead of handing the
    /// whole library back. The candidates are a filter and not the decision:
    /// the caller applies `folder_paths_match` to every row returned, so a
    /// repository is free to ignore them and return every title in the library,
    /// which is exactly what this default does. A narrowing repository must
    /// compare at least as loosely as `folder_paths_match` does: on Windows
    /// that means folding both sides through
    /// [`crate::stored_paths::folder_path_lookup_key_for_platform`] (case and separator
    /// insensitive) rather than plain equality, or a stored `C:\Media\Show`
    /// is invisible to a scan that supplies `c:/media/show`.
    ///
    /// Rows keep the list order (`LOWER(name)`, then id) so the caller's
    /// "first owner wins" stays stable.
    async fn list_folder_path_owner_candidates(
        &self,
        library_id: &str,
        exclude_title_id: &str,
        match_candidates: &[String],
    ) -> AppResult<Vec<TitleDeletePreviewInfo>> {
        let _ = match_candidates;
        let library_ids = [library_id.to_string()];
        Ok(self
            .list_with_projection(
                None,
                Some(&library_ids),
                None,
                TitleListProjection::without_canonical_tags().without_external_ids(),
            )
            .await?
            .into_iter()
            .filter(|title| title.id != exclude_title_id)
            .map(TitleDeletePreviewInfo::from)
            .collect())
    }
    /// Every title, one whose facet cannot be read included.
    async fn list_delete_preview_info(&self) -> AppResult<Vec<TitleDeletePreviewInfo>> {
        Ok(self
            .list_without_external_ids(None, None)
            .await?
            .into_iter()
            .map(TitleDeletePreviewInfo::from)
            .collect())
    }
    /// Every title that records a folder, as `(title id, folder)`, in the
    /// order [`Self::list_delete_preview_info`] returns titles. Titles with no
    /// folder or an empty one are left out.
    async fn list_title_folder_owners(&self) -> AppResult<Vec<(String, String)>> {
        Ok(self
            .list_delete_preview_info()
            .await?
            .into_iter()
            .filter_map(|owner| {
                owner
                    .folder_path
                    .filter(|path| !path.is_empty())
                    .map(|path| (owner.title_id, path))
            })
            .collect())
    }
    /// A counter that advances after every write that can change which
    /// titles record a folder or the folder any title records, once that
    /// write's transaction has ended, whether it committed or not.
    ///
    /// A reader that takes the value before reading the owners, and later
    /// finds it unchanged, knows no such write has finished in between.
    /// `None` means this repository keeps no counter, or such a write is in
    /// progress, and the reader must read the owners again.
    fn title_folder_write_generation(&self) -> Option<u64> {
        None
    }
    /// [`Self::assign_title_folders`], also returning the value of
    /// [`Self::title_folder_write_generation`] that this call's own advance
    /// produced. `None` when that is unknown.
    async fn assign_title_folders_with_generation(
        &self,
        writes: &[crate::TitleFolderWrite],
    ) -> (AppResult<()>, Option<u64>) {
        (self.assign_title_folders(writes).await, None)
    }
    async fn list_for_libraries(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }

        let titles = self.list(facet, query).await?;
        Ok(titles
            .into_iter()
            .filter(|title| library_ids.iter().any(|id| id == &title.library_id))
            .collect())
    }
    async fn list_catalog_owned_title_records(
        &self,
        library_ids: &[String],
    ) -> AppResult<Vec<CatalogOwnedTitleRecord>> {
        Ok(self
            .list_for_libraries(None, library_ids, None)
            .await?
            .into_iter()
            .map(|title| CatalogOwnedTitleRecord {
                id: title.id,
                facet: title.facet,
                imdb_id: title.imdb_id,
                external_ids: title
                    .external_ids
                    .into_iter()
                    .map(|external_id| CatalogOwnedExternalIdRecord {
                        source: external_id.source,
                        value: external_id.value,
                    })
                    .collect(),
            })
            .collect())
    }
    /// The catalog titles in `library_ids` that `probe` can match, with all
    /// of their external ids. The default answers with every title in those
    /// libraries, a superset the caller narrows; SQL stores override it with
    /// an indexed lookup.
    async fn list_catalog_owned_title_records_matching(
        &self,
        library_ids: &[String],
        probe: &CatalogOwnedProbe,
    ) -> AppResult<Vec<CatalogOwnedTitleRecord>> {
        let _ = probe;
        self.list_catalog_owned_title_records(library_ids).await
    }
    async fn list_for_libraries_without_external_ids(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }

        let titles = self.list_without_external_ids(facet, query).await?;
        Ok(titles
            .into_iter()
            .filter(|title| library_ids.iter().any(|id| id == &title.library_id))
            .collect())
    }
    #[expect(
        clippy::too_many_arguments,
        reason = "title catalog repository queries mirror the user-visible filter, sort, pagination, and projection surface"
    )]
    async fn list_for_libraries_catalog(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        query: Option<String>,
        filter: TitleCatalogFilter,
        sort: TitleCatalogSort,
        limit: usize,
        offset: usize,
        projection: crate::TitleListProjection,
        aggregates: crate::TitleCatalogAggregates,
    ) -> AppResult<TitleCatalogResult> {
        if library_ids.is_empty() {
            return Ok(TitleCatalogResult {
                items: Vec::new(),
                limit,
                offset,
                has_more: false,
                total_count: 0,
                filter_counts: TitleCatalogFilterCounts::default(),
                managed_bytes: 0,
            });
        }

        let mut titles = if projection.include_external_ids {
            self.list_for_libraries(facet, library_ids, query).await?
        } else {
            self.list_for_libraries_without_external_ids(facet, library_ids, query)
                .await?
        };
        let filter_counts = if aggregates.filter_counts {
            title_catalog_filter_counts(&titles, &filter)
        } else {
            TitleCatalogFilterCounts::default()
        };
        titles.retain(|title| title_matches_catalog_filter(title, &filter));
        sort_titles_for_catalog(&mut titles, &sort);

        let total_count = if aggregates.total_count {
            titles.len()
        } else {
            0
        };
        let has_more = limit > 0 && titles.len().saturating_sub(offset) > limit;
        let mut items = titles
            .into_iter()
            .skip(offset)
            .take(limit)
            .collect::<Vec<_>>();

        if !projection.include_canonical_tags {
            for title in &mut items {
                title.canonical_tags.clear();
            }
        }
        Ok(TitleCatalogResult {
            items,
            limit,
            offset,
            has_more,
            total_count,
            filter_counts,
            // Non-SQL test repositories do not expose media-file aggregates.
            managed_bytes: 0,
        })
    }
    /// The managed bytes of each library in `library_ids`, read in one pass
    /// over the catalog: the same figure each library's unfiltered catalog
    /// reports. A library with no tracked media file is left out.
    async fn list_library_managed_bytes(
        &self,
        library_ids: &[String],
    ) -> AppResult<Vec<LibraryManagedBytes>> {
        // Non-SQL test repositories do not expose media-file aggregates.
        let _ = library_ids;
        Ok(Vec::new())
    }
    /// The managed bytes of each library in `library_ids` split by the root
    /// folder its titles record, read in one pass over the catalog. A
    /// library's rows add up to its [`Self::list_library_managed_bytes`]
    /// figure.
    async fn list_library_root_managed_bytes(
        &self,
        library_ids: &[String],
    ) -> AppResult<Vec<LibraryRootManagedBytes>> {
        // Non-SQL test repositories do not expose media-file aggregates.
        let _ = library_ids;
        Ok(Vec::new())
    }
    async fn title_catalog_filter_options(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        root_folder_ids: &[String],
    ) -> AppResult<TitleCatalogFilterOptions> {
        if library_ids.is_empty() {
            return Ok(TitleCatalogFilterOptions::default());
        }

        let root_folder_ids = root_folder_ids.iter().collect::<BTreeSet<_>>();
        let titles = self.list_for_libraries(facet, library_ids, None).await?;
        let mut genres = BTreeMap::<String, String>::new();
        let mut tags = BTreeMap::<String, String>::new();
        let mut minimum_year = None;
        let mut maximum_year = None;

        for title in titles {
            if !root_folder_ids.is_empty() && !root_folder_ids.contains(&title.root_folder_id) {
                continue;
            }
            if let Some(year) = title.year {
                minimum_year = Some(minimum_year.map_or(year, |current: i32| current.min(year)));
                maximum_year = Some(maximum_year.map_or(year, |current: i32| current.max(year)));
            }
            for tag in title.canonical_tags {
                let target = if tag.category.eq_ignore_ascii_case("genre") {
                    Some(&mut genres)
                } else if tag.category.eq_ignore_ascii_case("theme") {
                    Some(&mut tags)
                } else {
                    None
                };
                if let Some(target) = target {
                    let key = tag.key.trim();
                    let name = tag.name.trim();
                    if !key.is_empty() && !name.is_empty() {
                        target
                            .entry(key.to_string())
                            .or_insert_with(|| name.to_string());
                    }
                }
            }
        }

        let to_options = |values: BTreeMap<String, String>| {
            let mut options = values
                .into_iter()
                .map(|(key, name)| TitleCatalogTagFilterOption { key, name })
                .collect::<Vec<_>>();
            options.sort_by(|left, right| {
                left.name
                    .to_lowercase()
                    .cmp(&right.name.to_lowercase())
                    .then_with(|| left.key.cmp(&right.key))
            });
            options
        };

        Ok(TitleCatalogFilterOptions {
            genres: to_options(genres),
            tags: to_options(tags),
            minimum_year,
            maximum_year,
        })
    }
    /// The distinct stored values of one value field across the titles in
    /// scope, for a filter picker. Bounded by
    /// [`TITLE_CATALOG_VALUE_OPTION_LIMIT`].
    async fn title_catalog_value_options(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        root_folder_ids: &[String],
        field: TitleCatalogValueField,
    ) -> AppResult<Vec<String>> {
        // Non-SQL test repositories carry none of the stored values these
        // options read.
        let _ = (facet, library_ids, root_folder_ids, field);
        Ok(Vec::new())
    }
    /// Every title matching any exact `(source, value)` pair. Titles are only
    /// unique within a library, so callers must not treat this as a single-row
    /// lookup.
    async fn list_by_external_ids(&self, source: &str, values: &[String]) -> AppResult<Vec<Title>>;
    async fn list_by_external_id_lookups(
        &self,
        lookups: &[TitleExternalIdLookup],
    ) -> AppResult<Vec<TitleExternalIdLookupMatch>> {
        let mut matches = Vec::new();
        for lookup in lookups {
            for title in self
                .list_by_external_ids(&lookup.source, std::slice::from_ref(&lookup.external_id))
                .await?
            {
                matches.push(TitleExternalIdLookupMatch {
                    lookup_index: lookup.lookup_index,
                    title,
                });
            }
        }
        Ok(matches)
    }

    async fn list_existing_external_ids_in_library_and_facet(
        &self,
        library_id: &str,
        facet: MediaFacet,
        source: &str,
        values: &[String],
    ) -> AppResult<BTreeSet<String>> {
        let library_id = library_id.trim();
        let source = source.trim();
        if library_id.is_empty() || source.is_empty() || values.is_empty() {
            return Ok(BTreeSet::new());
        }

        let requested = values
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .collect::<BTreeSet<_>>();
        if requested.is_empty() {
            return Ok(BTreeSet::new());
        }

        let mut existing = BTreeSet::new();
        for title in self
            .list_for_libraries(Some(facet), &[library_id.to_string()], None)
            .await?
        {
            for external_id in title.external_ids {
                let value = external_id.value.trim();
                if external_id.source.eq_ignore_ascii_case(source) && requested.contains(value) {
                    existing.insert(value.to_string());
                }
            }
        }
        Ok(existing)
    }

    /// `list_existing_external_ids_in_library_and_facet` for many libraries
    /// and many `(facet, source, value)` identities at once: every library of
    /// `library_ids` that holds a title of the lookup's facet carrying that
    /// identity. The default asks the per-library method once per library
    /// and `(facet, source)`; SQL stores override it with one read per chunk.
    async fn list_existing_external_ids_in_libraries(
        &self,
        library_ids: &[String],
        lookups: &[TitleExternalIdPresenceLookup],
    ) -> AppResult<HashSet<TitleExternalIdPresence>> {
        let mut grouped = std::collections::HashMap::<(MediaFacet, String), Vec<String>>::new();
        for lookup in lookups {
            grouped
                .entry((
                    lookup.facet.clone(),
                    lookup.source.trim().to_ascii_lowercase(),
                ))
                .or_default()
                .push(lookup.value.trim().to_string());
        }
        let mut present = HashSet::new();
        for library_id in library_ids {
            for ((facet, source), values) in &grouped {
                for value in self
                    .list_existing_external_ids_in_library_and_facet(
                        library_id,
                        facet.clone(),
                        source,
                        values,
                    )
                    .await?
                {
                    present.insert(TitleExternalIdPresence {
                        library_id: library_id.clone(),
                        lookup: TitleExternalIdPresenceLookup {
                            facet: facet.clone(),
                            source: source.clone(),
                            value,
                        },
                    });
                }
            }
        }
        Ok(present)
    }

    /// Same lookup as `list_existing_external_ids_in_library_and_facet`, but
    /// keeping the owning title id for each matched external id so callers can
    /// point the user at the title they already have. The default fans out over
    /// the library's titles; SQL stores override with a single query.
    async fn map_existing_external_ids_to_title_ids_in_library_and_facet(
        &self,
        library_id: &str,
        facet: MediaFacet,
        source: &str,
        values: &[String],
    ) -> AppResult<BTreeMap<String, String>> {
        let library_id = library_id.trim();
        let source = source.trim();
        if library_id.is_empty() || source.is_empty() || values.is_empty() {
            return Ok(BTreeMap::new());
        }

        let requested = values
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .collect::<BTreeSet<_>>();
        if requested.is_empty() {
            return Ok(BTreeMap::new());
        }

        let mut existing = BTreeMap::new();
        for title in self
            .list_for_libraries(Some(facet), &[library_id.to_string()], None)
            .await?
        {
            for external_id in &title.external_ids {
                let value = external_id.value.trim();
                if external_id.source.eq_ignore_ascii_case(source) && requested.contains(value) {
                    existing
                        .entry(value.to_string())
                        .or_insert_with(|| title.id.clone());
                }
            }
        }
        Ok(existing)
    }
    async fn list_for_matching(
        &self,
        facet: Option<MediaFacet>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>>;

    /// Titles that answer to any of `keys`, compared on the persisted lookup
    /// form of their name, aliases and tagged aliases.
    ///
    /// This is the exact lane of release and import resolution. It used to be
    /// a `HashMap` rebuilt from the whole catalog per process; the SQL store
    /// answers it from the title-search projection instead, so nothing the
    /// size of the library is ever resident. The default below is the
    /// in-memory derivation, for repositories with no projection behind them.
    async fn find_titles_by_lookup_keys(&self, keys: &[String]) -> AppResult<Vec<Title>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        Ok(titles_matching_lookup_keys(
            self.list_for_matching(None, None).await?,
            keys,
        ))
    }

    /// The catalog year of every monitored title that answers to any of `keys`
    /// but whose facet this build cannot read, one entry per title.
    ///
    /// [`Self::find_titles_by_lookup_keys`] leaves such a title out, so this is
    /// how a release that could be it stays ambiguous. The default is for
    /// repositories that hold decoded titles only, which are all readable.
    async fn unreadable_title_years_by_lookup_keys(
        &self,
        _keys: &[String],
    ) -> AppResult<Vec<Option<i32>>> {
        Ok(Vec::new())
    }

    /// Whether [`Self::unreadable_title_years_by_lookup_keys`] could find
    /// anything, from one read that stops at its first row. It may say yes when
    /// no title is unreadable, never no when one is, so a store that does not
    /// answer it keeps the keyed read.
    async fn may_hold_unreadable_titles(&self) -> AppResult<bool> {
        Ok(true)
    }

    /// Titles answering to any of `keys` on either their lookup form or its
    /// year-stripped shape. The RSS cycle's anchor probe: a release named
    /// `Tide Chart` has to reach a catalog title named `Tide Chart 2023`.
    async fn find_titles_by_lookup_key_shapes(&self, keys: &[String]) -> AppResult<Vec<Title>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        Ok(titles_matching_lookup_key_shapes(
            self.list_for_matching(None, None).await?,
            keys,
        ))
    }

    /// [`Self::find_titles_by_lookup_key_shapes`] for several key sets,
    /// answered in order: entry `n` holds exactly the titles a single call
    /// with `key_sets[n]` would return. The RSS cycle asks this once for every
    /// feed item it matches instead of once per item. The default fans out;
    /// the SQL store answers every set from one read of the projection.
    async fn find_titles_by_lookup_key_shapes_batch(
        &self,
        key_sets: &[Vec<String>],
    ) -> AppResult<Vec<Vec<Title>>> {
        let mut results = Vec::with_capacity(key_sets.len());
        for keys in key_sets {
            results.push(self.find_titles_by_lookup_key_shapes(keys).await?);
        }
        Ok(results)
    }

    /// The distinct (library, facet) scopes that hold at least one monitored
    /// title. The RSS cycle resolves indexer routing per scope, and used to
    /// derive them by reading every title row in the catalog.
    async fn monitored_library_scopes(&self) -> AppResult<Vec<(String, MediaFacet)>> {
        let mut scopes = self
            .list_for_matching(None, None)
            .await?
            .into_iter()
            .filter(|title| title.monitored)
            .map(|title| (title.library_id, title.facet))
            .collect::<Vec<_>>();
        sort_library_scopes(&mut scopes);
        scopes.dedup();
        Ok(scopes)
    }

    /// Titles carrying `value` for external id `source` (`imdb`, `tmdb`).
    async fn find_titles_by_external_id(&self, source: &str, value: &str) -> AppResult<Vec<Title>> {
        Ok(titles_matching_external_id(
            self.list_for_matching(None, None).await?,
            source,
            value,
        ))
    }

    /// The subset of `keys` that some title other than `title_id` also claims,
    /// compared on the year-stripped shape so `X` collides with `X <year>`.
    ///
    /// A grouped count over one indexed column in the SQL store, not a
    /// catalog-wide collision map held in memory.
    async fn lookup_keys_claimed_by_other_titles(
        &self,
        title_id: &str,
        keys: &[String],
    ) -> AppResult<Vec<String>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        Ok(lookup_keys_claimed_by_others(
            &self.list_for_matching(None, None).await?,
            title_id,
            keys,
        ))
    }

    /// [`Self::find_titles_by_external_id`] for several `(source, value)`
    /// pairs, answered in order: entry `n` holds exactly the titles a single
    /// call with `lookups[n]` would return. The default fans out; the SQL
    /// store reads every pair in one statement.
    async fn find_titles_by_external_ids_batch(
        &self,
        lookups: &[(String, String)],
    ) -> AppResult<Vec<Vec<Title>>> {
        let mut results = Vec::with_capacity(lookups.len());
        for (source, value) in lookups {
            results.push(self.find_titles_by_external_id(source, value).await?);
        }
        Ok(results)
    }

    /// [`Self::lookup_keys_claimed_by_other_titles`] for several
    /// `(title_id, keys)` requests, answered in order: entry `n` is exactly
    /// what a single call with `requests[n]` would return. The default fans
    /// out; the SQL store reads every key shape in one statement.
    async fn lookup_keys_claimed_by_other_titles_batch(
        &self,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<Vec<Vec<String>>> {
        let mut results = Vec::with_capacity(requests.len());
        for (title_id, keys) in requests {
            results.push(
                self.lookup_keys_claimed_by_other_titles(title_id, keys)
                    .await?,
            );
        }
        Ok(results)
    }

    /// One bucket of the persisted name index, for the relaxed spelling lane.
    ///
    /// The equality lanes (same match form, same romanization, equal under a
    /// collation profile) are SQL and are exhaustive. The bounded-distance
    /// lane is the fuzzy index; an in-memory repository has neither and
    /// answers with its whole bucket, which the caller's spelling comparison
    /// filters exactly as it filters a fetched one.
    async fn find_title_name_candidates(
        &self,
        query: TitleNameBucketQuery<'_>,
    ) -> AppResult<Vec<TitleNameCandidate>> {
        Ok(name_candidates_in_bucket(
            &self.list_for_matching(None, None).await?,
            &query,
        ))
    }

    /// [`Self::find_title_name_candidates`] for several buckets, answered in
    /// order. A store with a fuzzy index checks that index's freshness once
    /// for the whole batch instead of once per bucket.
    async fn find_title_name_candidates_batch(
        &self,
        queries: &[TitleNameBucketQuery<'_>],
    ) -> AppResult<Vec<Vec<TitleNameCandidate>>> {
        let mut results = Vec::with_capacity(queries.len());
        for query in queries {
            results.push(self.find_title_name_candidates(query.clone()).await?);
        }
        Ok(results)
    }

    /// Every name the persisted index holds for one title.
    ///
    /// The index is the whole of what a title answers to: its catalog names
    /// and the names written beside them, such as an anime numbering bridge's
    /// cour names, which no title row carries. A matcher that found a title
    /// through the index proves the match against these, never against the
    /// row alone, or a name that discovered the title could not also prove it.
    async fn list_title_index_names(&self, title_id: &str) -> AppResult<Vec<TitleNameCandidate>> {
        Ok(self
            .list_for_matching(None, None)
            .await?
            .iter()
            .filter(|title| title.id == title_id)
            .flat_map(title_name_candidates)
            .collect())
    }

    /// [`Self::list_title_index_names`] for several titles, answered in
    /// order: entry `n` is exactly what a single call with `title_ids[n]`
    /// would return. The default fans out; the SQL store reads every title's
    /// names in one statement.
    async fn list_title_index_names_batch(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<Vec<TitleNameCandidate>>> {
        let mut results = Vec::with_capacity(title_ids.len());
        for title_id in title_ids {
            results.push(self.list_title_index_names(title_id).await?);
        }
        Ok(results)
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<Title>>;
    async fn get_by_id_without_external_ids(&self, id: &str) -> AppResult<Option<Title>> {
        self.get_by_id(id).await
    }
    /// Batch-load titles by id for dataloaders. Missing ids are simply absent
    /// from the result; order and multiplicity are not guaranteed. The default
    /// fans out to `get_by_id`; SQL stores override with a single `IN` query.
    async fn get_by_ids(&self, ids: &[String]) -> AppResult<Vec<Title>> {
        let mut titles = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(title) = self.get_by_id(id).await? {
                titles.push(title);
            }
        }
        Ok(titles)
    }
    /// [`Self::get_by_ids`] with the projection spelled out, for callers that
    /// read only part of each row. External ids are never loaded. The default
    /// ignores the projection: a repository holding whole `Title` values loses
    /// nothing by returning them.
    async fn get_by_ids_with_projection(
        &self,
        ids: &[String],
        _projection: TitleListProjection,
    ) -> AppResult<Vec<Title>> {
        self.get_by_ids(ids).await
    }
    /// `(title id, library id)` for each id that exists, for permission checks
    /// that need nothing else from the row. Order is not guaranteed.
    async fn list_library_ids_for_titles(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        Ok(self
            .get_by_ids(ids)
            .await?
            .into_iter()
            .map(|title| (title.id, title.library_id))
            .collect())
    }
    async fn get_title_ratings(&self, _title_id: &str) -> AppResult<TitleRatingSummary> {
        Ok(TitleRatingSummary::default())
    }
    async fn list_title_ratings(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, TitleRatingSummary)>> {
        let mut ratings = Vec::with_capacity(title_ids.len());
        for title_id in title_ids {
            ratings.push((title_id.clone(), self.get_title_ratings(title_id).await?));
        }
        Ok(ratings)
    }
    /// The stored content ratings of each title, in SMG's order, for a batch
    /// of titles.
    ///
    /// `None` means the title's content ratings have not been stored: it was
    /// never hydrated, was rematched since, or was last hydrated before they
    /// were stored. `Some(vec![])` means hydration stored that it has none.
    async fn list_title_content_ratings(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, Option<Vec<crate::types::ContentRating>>)>> {
        Ok(title_ids.iter().map(|id| (id.clone(), None)).collect())
    }
    /// The stored awards of each title, in SMG's order, for a batch of
    /// titles, under the same `None` / `Some` contract as
    /// [`Self::list_title_content_ratings`].
    async fn list_title_awards(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, Option<Vec<crate::types::TitleAward>>)>> {
        Ok(title_ids.iter().map(|id| (id.clone(), None)).collect())
    }
    /// The stored genre names of each title, in tag order, for a batch of
    /// titles. A title with no stored genre has an empty list. The default
    /// reads the titles' tags; a store answers it with one bounded read.
    async fn list_title_genres(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, Vec<String>)>> {
        let mut by_id: std::collections::HashMap<String, Vec<String>> = self
            .get_by_ids(title_ids)
            .await?
            .into_iter()
            .map(|title| {
                let genres = title
                    .canonical_tags
                    .into_iter()
                    .filter(|tag| tag.category.eq_ignore_ascii_case("genre"))
                    .map(|tag| tag.name)
                    .collect();
                (title.id, genres)
            })
            .collect();
        Ok(title_ids
            .iter()
            .map(|id| (id.clone(), by_id.remove(id).unwrap_or_default()))
            .collect())
    }
    /// What each listed title's content type is read from: its facet, tags,
    /// external ids and genre tags. A missing title is left out. The default
    /// reads the whole titles; a store answers it with narrow, bounded reads.
    async fn list_title_content_signals(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<crate::transcoding::content::TitleContentSignals>> {
        Ok(self
            .get_by_ids(title_ids)
            .await?
            .iter()
            .map(crate::transcoding::content::TitleContentSignals::of)
            .collect())
    }
    /// The episode-list shape of each listed show, as of `today`, in one
    /// grouped read per bounded chunk of ids. A title with no regular episode
    /// is left out. A store that cannot answer it refuses, so the facts built
    /// from it read unknown rather than zero.
    async fn list_title_episode_shapes(
        &self,
        _title_ids: &[String],
        _today: chrono::NaiveDate,
    ) -> AppResult<Vec<(String, TitleEpisodeShape)>> {
        Err(AppError::Repository(
            "this store does not read episode shapes".into(),
        ))
    }
    /// How many regular episodes of each listed show have aired as of `today`,
    /// counted as [`TitleEpisodeShape::aired_episode_count`] counts them but
    /// without looking at files. A title with no regular episode is left out.
    /// A store that cannot answer it refuses.
    async fn list_title_aired_episode_counts(
        &self,
        _title_ids: &[String],
        _today: chrono::NaiveDate,
    ) -> AppResult<Vec<(String, i64)>> {
        Err(AppError::Repository(
            "this store does not count aired episodes".into(),
        ))
    }
    /// Every episode of each listed title as the RSS title decision reads it
    /// (season, episode, air date, episode title), in one statement per
    /// bounded chunk of ids. A store without episodes answers none.
    async fn list_title_match_episodes(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<(String, crate::TitleMatchEpisode)>> {
        Ok(Vec::new())
    }
    /// Title-local cache of the credits SMG returned for the title's last successful
    /// hydration, in SMG's order.
    async fn get_title_credits(&self, _title_id: &str) -> AppResult<Vec<TitleCredit>> {
        Ok(Vec::new())
    }
    async fn get_by_facet_and_slug(
        &self,
        facet: MediaFacet,
        slug: &str,
    ) -> AppResult<Option<Title>>;
    async fn get_by_facet_libraries_and_slug(
        &self,
        facet: MediaFacet,
        library_ids: &[String],
        slug: &str,
    ) -> AppResult<Option<Title>> {
        let normalized_slug = slug.trim();
        if normalized_slug.is_empty() || library_ids.is_empty() {
            return Ok(None);
        }

        let matches =
            self.list_for_libraries(Some(facet), library_ids, None)
                .await?
                .into_iter()
                .filter(|title| {
                    title.slug.as_deref().is_some_and(|candidate| {
                        candidate.trim().eq_ignore_ascii_case(normalized_slug)
                    })
                })
                .collect::<Vec<_>>();

        match matches.as_slice() {
            [] => Ok(None),
            [title] => Ok(Some(title.clone())),
            _ => Err(AppError::validation_refused(
                crate::PortReason::MultipleTitlesFoundSlugLookup,
                "multiple titles found for slug lookup",
            )),
        }
    }
    async fn find_by_external_id(&self, source: &str, value: &str) -> AppResult<Option<Title>>;
    /// A title of `facet` carrying `id`. A kinded `id` never matches a title
    /// whose id of the same source and value names a different kind; an id
    /// without a kind, on either side, matches any kind.
    async fn find_by_external_id_in_facet(
        &self,
        facet: MediaFacet,
        id: &ExternalId,
    ) -> AppResult<Option<Title>>;
    async fn find_by_external_id_in_library_and_facet(
        &self,
        library_id: &str,
        facet: MediaFacet,
        source: &str,
        value: &str,
    ) -> AppResult<Option<Title>> {
        let library_id = library_id.trim();
        if library_id.is_empty() {
            return Ok(None);
        }

        Ok(self
            .list_for_libraries(Some(facet), &[library_id.to_string()], None)
            .await?
            .into_iter()
            .find(|title| {
                title.external_ids.iter().any(|external_id| {
                    external_id.source.eq_ignore_ascii_case(source)
                        && external_id.value.trim() == value.trim()
                })
            }))
    }
    /// Replace the title's advanced-monitoring selection. `None` deletes it.
    /// Defaulted so null/in-memory repositories keep compiling; the SQL store
    /// overrides both halves.
    async fn replace_title_monitor_selection(
        &self,
        _title_id: &str,
        _selection: Option<MonitorSelection>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn get_title_monitor_selection(
        &self,
        _title_id: &str,
    ) -> AppResult<Option<MonitorSelection>> {
        Ok(None)
    }
    async fn create_or_get_existing(&self, title: Title) -> AppResult<CreateTitleOutcome>;
    /// Creation-only options: an existing identity is returned without modification.
    async fn create_or_get_existing_preserving_options(
        &self,
        _title: Title,
        _selection: MonitorSelection,
    ) -> AppResult<CreateTitleOutcome> {
        Err(AppError::Repository(
            "creation-only title options are not supported".into(),
        ))
    }
    async fn create_or_get_existing_with_options_patch(
        &self,
        title: Title,
        _options_patch: TitleOptionsPatch,
    ) -> AppResult<CreateTitleOutcome> {
        self.create_or_get_existing(title).await
    }
    async fn create_or_get_existing_and_bind_pending_import(
        &self,
        title: Title,
        _pending_import_id: &str,
    ) -> AppResult<CreateTitleOutcome> {
        let _ = title;
        Err(AppError::Repository(
            "transactional pending import title creation is not supported".into(),
        ))
    }
    async fn create(&self, title: Title) -> AppResult<Title>;
    async fn list_titles_due_for_hydration(
        &self,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<PendingTitleHydration>>;
    /// Ordered movie titles whose canonical external-id set can be resolved to
    /// an SMG title id, but does not contain one yet.
    async fn list_movie_titles_missing_smg_id_after_id(
        &self,
        _after_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<Title>> {
        Ok(Vec::new())
    }
    /// Record a failed SMG-identity resolution attempt for a movie title.
    async fn record_movie_smg_identity_backfill_unresolved(
        &self,
        _title_id: &str,
    ) -> AppResult<()> {
        Ok(())
    }
    /// Merge an SMG title id into a title's canonical external-id set.
    async fn persist_smg_id(
        &self,
        _title_id: &str,
        _smg_id: i64,
        _redirected_from: Option<i64>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "persisting SMG title ids is not supported".into(),
        ))
    }
    async fn list_title_ids_with_metadata_hydration_due(
        &self,
        _facet: Option<MediaFacet>,
        _library_ids: &[String],
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }
    async fn mark_title_metadata_hydration_due_now(&self, id: &str) -> AppResult<()>;
    async fn mark_titles_metadata_hydration_due_now(&self, ids: &[String]) -> AppResult<()> {
        for id in ids {
            self.mark_title_metadata_hydration_due_now(id).await?;
        }
        Ok(())
    }
    async fn schedule_title_metadata_hydration_retry(
        &self,
        id: &str,
        next_attempt_at: &str,
        attempt_count: i64,
    ) -> AppResult<()>;
    async fn clear_title_metadata_hydration_retry_state(&self, id: &str) -> AppResult<()>;
    async fn update_monitored(&self, id: &str, monitored: bool) -> AppResult<Title>;
    /// Sets the monitored flag on many titles at once. The default walks the
    /// singular call; stores override it so a bulk apply costs one write
    /// transaction per batch instead of one per title.
    async fn set_titles_monitored(&self, ids: &[String], monitored: bool) -> AppResult<()> {
        for id in ids {
            self.update_monitored(id, monitored).await?;
        }
        Ok(())
    }
    /// Write only what the call names. `settings` is applied to the title read
    /// inside the write, so a label or setting it leaves out keeps the value
    /// stored at that moment. Labels it states that the registry does not
    /// hold are registered.
    ///
    /// A write that changes the Library numbering of a title with files is
    /// refused with `LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME`, decided in the
    /// same transaction as the write; such a title changes it only through
    /// [`Self::update_metadata_for_numbering_switch`].
    async fn update_metadata(
        &self,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        settings: Option<scryer_domain::TitleSettingsPatch>,
        root_folder_id: Option<String>,
    ) -> AppResult<Title>;
    /// [`Self::update_metadata`] for the Library numbering switch, which
    /// renames the title's files with it and so may change the numbering of
    /// a title that has files.
    async fn update_metadata_for_numbering_switch(
        &self,
        id: &str,
        name: Option<String>,
        facet: Option<MediaFacet>,
        settings: Option<scryer_domain::TitleSettingsPatch>,
        root_folder_id: Option<String>,
    ) -> AppResult<Title> {
        self.update_metadata(id, name, facet, settings, root_folder_id)
            .await
    }
    async fn update_title_hydrated_metadata(
        &self,
        id: &str,
        metadata: TitleMetadataUpdate,
    ) -> AppResult<Title>;
    async fn replace_match_state(
        &self,
        id: &str,
        external_ids: Vec<ExternalId>,
    ) -> AppResult<Title>;
    async fn delete(&self, id: &str) -> AppResult<()>;
    /// Delete these titles, with the rows a title delete removes once the
    /// titles' downloads have been dealt with, in one transaction: manual
    /// import selections, pending releases, wanted items, download submissions,
    /// blocklist entries, probe signatures, unmatched scan items, and then what
    /// [`Self::delete`] removes for each title. Every title must exist, or
    /// nothing is deleted and the call fails.
    ///
    /// `Ok(false)` means the store has no such batch and deleted nothing; the
    /// caller then deletes title by title.
    ///
    /// With `recycle_purge_recorded_at`, the same transaction records every
    /// title with its library as a [`TitleRecyclePurge`] recorded then.
    async fn delete_titles_with_records(
        &self,
        _ids: &[String],
        _recycle_purge_recorded_at: Option<DateTime<Utc>>,
    ) -> AppResult<bool> {
        Ok(false)
    }
    /// [`Self::delete`], recording the title with its library as a
    /// [`TitleRecyclePurge`] recorded at `recorded_at`, in the same
    /// transaction.
    async fn delete_recording_recycle_purge(
        &self,
        id: &str,
        recorded_at: DateTime<Utc>,
    ) -> AppResult<()> {
        let _ = (id, recorded_at);
        Err(AppError::Repository(
            "this title repository cannot record recycle purges".into(),
        ))
    }
    /// Recorded [`TitleRecyclePurge`]s, oldest first (then by title id), at
    /// most `limit`.
    async fn list_recycle_purges(&self, limit: usize) -> AppResult<Vec<TitleRecyclePurge>> {
        let _ = limit;
        Ok(Vec::new())
    }
    /// Forget at most `limit` recorded titles recorded before `cutoff`,
    /// oldest first, whether or not entries of theirs remain. Writes nothing
    /// when none is that old. Returns how many were forgotten.
    async fn drop_recycle_purges_recorded_before(
        &self,
        cutoff: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<u32> {
        let _ = (cutoff, limit);
        Ok(0)
    }
    /// Forget these recorded titles: housekeeping has finished their entries.
    async fn clear_recycle_purges(&self, title_ids: &[String]) -> AppResult<()> {
        let _ = title_ids;
        Ok(())
    }
    /// The one write path for titles' recorded folders.
    ///
    /// Applies every write in one transaction or none of them. Each write is
    /// checked, under the store's write lock, against every other title's
    /// folder (no two titles share a folder and none lies inside another,
    /// whatever their library), against the configured library roots, and
    /// against the folder it expects the title to have now. A swap or a
    /// takeover is one call with one write per title. Refusals carry the
    /// `folder_ownership` reason codes.
    async fn assign_title_folders(&self, writes: &[crate::TitleFolderWrite]) -> AppResult<()> {
        let _ = writes;
        Err(AppError::Repository(
            "this title repository cannot write title folders".into(),
        ))
    }
    /// Run the checks [`Self::assign_title_folders`] would run on `writes`,
    /// without its write lock, and write nothing. A caller about to move or
    /// remove files asks this first so a refusal leaves disk untouched; the
    /// write itself still checks, because the catalog can change in between.
    /// A write naming a title that does not exist yet is checked as a title
    /// with no folder, so a folder can be checked before its title is created.
    async fn check_title_folder_writes(&self, writes: &[crate::TitleFolderWrite]) -> AppResult<()> {
        let _ = writes;
        Err(AppError::Repository(
            "this title repository cannot write title folders".into(),
        ))
    }
    /// Record a title's folder through [`Self::assign_title_folders`].
    async fn set_folder_path(&self, id: &str, folder_path: &str) -> AppResult<()> {
        self.assign_title_folders(&[crate::TitleFolderWrite::assign(id, folder_path)])
            .await
    }
    /// Move a title into another library and onto a root in that library, in one
    /// transaction, carrying its library projections with it (FR-056).
    ///
    /// The title keeps its id, so everything keyed on it — settings and tags on
    /// the row, monitored state, history, requests, media files, episodes —
    /// is preserved with no rewrite. What must be written alongside `library_id`
    /// is every projection of it, `title_external_ids.library_id` above all:
    /// that column is the key destination-title detection matches on (FR-055),
    /// and a title that kept its old value there would keep answering identity
    /// lookups for the library it left.
    ///
    /// `facet` is the series↔anime conversion (FR-057), and it belongs to this
    /// call rather than to a second one: a title's facet and its library's facet
    /// are one invariant — `AppUseCase::title_root_folder_path` refuses a title
    /// whose facet does not match its library — so a transfer that wrote the
    /// library without the facet would leave a row every later path lookup
    /// rejects. `None` leaves the facet alone, which is every same-facet move.
    /// `drop_tag_prefixes` names the reserved `scryer:*` prefixes whose values
    /// were derived under the old facet and must not survive the conversion; the
    /// caller decides that policy, not the store.
    ///
    /// Defaults to an error rather than a silent no-op: a repository that cannot
    /// perform the transfer must fail the title, never report a move it did not
    /// make (C4).
    async fn transfer_to_library(
        &self,
        id: &str,
        library_id: &str,
        root_folder_id: &str,
        facet: Option<MediaFacet>,
        drop_tag_prefixes: &[String],
    ) -> AppResult<()> {
        let _ = (library_id, root_folder_id, facet, drop_tag_prefixes);
        Err(AppError::Repository(format!(
            "this title repository cannot transfer title {id} between libraries"
        )))
    }
    /// Clear a title's folder through [`Self::assign_title_folders`].
    async fn clear_folder_path(&self, id: &str) -> AppResult<()> {
        self.assign_title_folders(&[crate::TitleFolderWrite::clear(id)])
            .await
    }
    async fn clear_metadata_language_for_all(&self) -> AppResult<u64>;
    async fn list_page_after_id(
        &self,
        after_id: Option<String>,
        limit: usize,
    ) -> AppResult<Vec<Title>> {
        // Paging the whole catalog by id is a bulk walk over the `titles` rows;
        // no consumer of a page reads the canonical tags, and the store's own
        // override has never hydrated them.
        let mut titles = self
            .list_with_projection(
                None,
                None,
                None,
                TitleListProjection::without_canonical_tags(),
            )
            .await?;
        titles.sort_by(|left, right| left.id.cmp(&right.id));
        let filtered = titles
            .into_iter()
            .filter(|title| {
                after_id
                    .as_ref()
                    .is_none_or(|after_id| title.id.as_str() > after_id.as_str())
            })
            .take(limit)
            .collect();
        Ok(filtered)
    }
    /// [`Self::list_page_after_id`] restricted to titles in `library_ids`
    /// and outside `excluded_facets`: the same titles in the same id order as
    /// filtering every page, with full pages. An empty `library_ids` pages
    /// every library; an empty `excluded_facets` leaves out no facet.
    async fn list_page_after_id_in_libraries(
        &self,
        after_id: Option<String>,
        library_ids: &[String],
        excluded_facets: &[MediaFacet],
        limit: usize,
    ) -> AppResult<Vec<Title>> {
        if library_ids.is_empty() && excluded_facets.is_empty() {
            return self.list_page_after_id(after_id, limit).await;
        }
        let mut selected = Vec::new();
        let mut after_id = after_id;
        while selected.len() < limit {
            let page = self.list_page_after_id(after_id.clone(), limit).await?;
            let Some(last) = page.last() else {
                break;
            };
            after_id = Some(last.id.clone());
            selected.extend(page.into_iter().filter(|title| {
                (library_ids.is_empty() || library_ids.contains(&title.library_id))
                    && !excluded_facets.contains(&title.facet)
            }));
        }
        selected.truncate(limit);
        Ok(selected)
    }
    async fn update_title_artwork_urls(
        &self,
        _updates: &[TitleArtworkUrlUpdate],
    ) -> AppResult<u64> {
        Ok(0)
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod catalog_order_tests;

fn sort_titles_for_catalog(titles: &mut [Title], sort: &TitleCatalogSort) {
    titles.sort_by(|left, right| match sort.key {
        TitleCatalogSortKey::Year => {
            compare_nullable_ord_null_last(left.year, right.year, sort.direction)
                .then_with(|| compare_titles_by_catalog_title(left, right))
        }
        TitleCatalogSortKey::Runtime => compare_nullable_ord_null_last(
            left.runtime_minutes,
            right.runtime_minutes,
            sort.direction,
        )
        .then_with(|| compare_titles_by_catalog_title(left, right)),
        TitleCatalogSortKey::Popularity => {
            compare_nullable_partial_null_last(left.popularity, right.popularity, sort.direction)
                .then_with(|| compare_titles_by_catalog_title(left, right))
        }
        TitleCatalogSortKey::Profile => {
            let profile_name = |title: &Title| {
                sort.profile_names
                    .as_ref()
                    .and_then(|names| names.name_for(title))
                    .map(str::to_lowercase)
            };
            compare_nullable_ord_null_last(profile_name(left), profile_name(right), sort.direction)
                .then_with(|| compare_titles_by_catalog_title(left, right))
        }
        _ => {
            let ordering = match sort.key {
                TitleCatalogSortKey::Title => {
                    return compare_titles_by_catalog_title_direction(left, right, sort.direction);
                }
                TitleCatalogSortKey::Library => left.library_id.cmp(&right.library_id),
                TitleCatalogSortKey::Monitored => left.monitored.cmp(&right.monitored),
                TitleCatalogSortKey::Status => title_catalog_status_sort_value(left)
                    .cmp(&title_catalog_status_sort_value(right)),
                TitleCatalogSortKey::Quality
                | TitleCatalogSortKey::Episodes
                | TitleCatalogSortKey::Size
                | TitleCatalogSortKey::Root
                | TitleCatalogSortKey::MediaResolution
                | TitleCatalogSortKey::MediaHdr
                | TitleCatalogSortKey::MediaAudioCodec
                | TitleCatalogSortKey::RatingScryer
                | TitleCatalogSortKey::RatingImdb
                | TitleCatalogSortKey::RatingRottenTomatoes
                | TitleCatalogSortKey::RatingPopcornmeter
                | TitleCatalogSortKey::RatingMetacritic
                | TitleCatalogSortKey::RatingMetacriticUser
                | TitleCatalogSortKey::RatingLetterboxd
                | TitleCatalogSortKey::RatingTmdb
                | TitleCatalogSortKey::RatingTvdb
                | TitleCatalogSortKey::RatingTrakt
                | TitleCatalogSortKey::RatingMyanimelist
                | TitleCatalogSortKey::RatingAnilist
                | TitleCatalogSortKey::RatingAnidb
                | TitleCatalogSortKey::RatingMdblist => Ordering::Equal,
                TitleCatalogSortKey::Added => left.created_at.cmp(&right.created_at),
                TitleCatalogSortKey::Year
                | TitleCatalogSortKey::Runtime
                | TitleCatalogSortKey::Popularity
                | TitleCatalogSortKey::Profile => Ordering::Equal,
            };
            let ordering = match sort.direction {
                SortDirection::Asc => ordering,
                SortDirection::Desc => ordering.reverse(),
            };
            ordering.then_with(|| compare_titles_by_catalog_title(left, right))
        }
    });
}

fn compare_nullable_ord_null_last<T: Ord>(
    left: Option<T>,
    right: Option<T>,
    direction: SortDirection,
) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => match direction {
            SortDirection::Asc => left.cmp(&right),
            SortDirection::Desc => right.cmp(&left),
        },
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn compare_nullable_partial_null_last(
    left: Option<f64>,
    right: Option<f64>,
    direction: SortDirection,
) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => {
            let ordering = left.partial_cmp(&right).unwrap_or(Ordering::Equal);
            match direction {
                SortDirection::Asc => ordering,
                SortDirection::Desc => ordering.reverse(),
            }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn compare_titles_by_catalog_title(left: &Title, right: &Title) -> Ordering {
    compare_titles_by_catalog_title_direction(left, right, SortDirection::Asc)
}

fn compare_titles_by_catalog_title_direction(
    left: &Title,
    right: &Title,
    direction: SortDirection,
) -> Ordering {
    let directed = |ordering: Ordering| match direction {
        SortDirection::Asc => ordering,
        SortDirection::Desc => ordering.reverse(),
    };
    directed(
        title_catalog_sort_value(left)
            .cmp(&title_catalog_sort_value(right))
            .then_with(|| {
                title_catalog_name_tie_value(left).cmp(&title_catalog_name_tie_value(right))
            }),
    )
    .then_with(|| compare_nullable_ord_null_last(left.year, right.year, direction))
    .then_with(|| directed(left.id.cmp(&right.id)))
}

fn title_catalog_sort_value(title: &Title) -> String {
    title_catalog_sort_key_for_title(title)
}

fn title_catalog_name_tie_value(title: &Title) -> String {
    title_catalog_name_tie_key(&title.name)
}

fn title_catalog_status_sort_value(title: &Title) -> String {
    title
        .content_status
        .as_deref()
        .map(normalize_catalog_status)
        .unwrap_or_default()
}

fn title_matches_catalog_filter(title: &Title, filter: &TitleCatalogFilter) -> bool {
    if !filter.title_ids.is_empty() && !filter.title_ids.iter().any(|id| id == &title.id) {
        return false;
    }

    if !filter.root_folder_ids.is_empty()
        && !filter
            .root_folder_ids
            .iter()
            .any(|root_folder_id| root_folder_id == &title.root_folder_id)
    {
        return false;
    }

    if let Some(minimum_year) = filter.minimum_year
        && title.year.is_none_or(|year| year < minimum_year)
    {
        return false;
    }
    if let Some(maximum_year) = filter.maximum_year
        && title.year.is_none_or(|year| year > maximum_year)
    {
        return false;
    }

    if !title_matches_catalog_tag_filter(title, "genre", &filter.genre_tag_keys)
        || !title_matches_catalog_tag_filter(title, "theme", &filter.theme_tag_keys)
    {
        return false;
    }

    // User tags are any-of over the label bag. Registry labels are already
    // normalized, and so is everything the write paths put in the bag, so this
    // is an exact comparison on both sides.
    if !filter.user_tags.is_empty()
        && !filter
            .user_tags
            .iter()
            .any(|wanted| title.tags.iter().any(|tag| tag == wanted))
    {
        return false;
    }

    // The fallback repository surface has no normalized rating projection.
    // Treat those titles as unrated; the production store applies this in SQL.
    if filter.minimum_rating.is_some() {
        return false;
    }

    // Presence and attention are read off `media_files`, which this surface does
    // not carry at all. It cannot answer either one, and guessing would be worse
    // than matching nothing: the production store applies both in SQL.
    if !filter.presences.is_empty() || filter.needs_attention.is_some() {
        return false;
    }

    // The finer conditions read ratings, content ratings, episodes and files
    // this surface does not carry. Like presence, they match nothing here; the
    // production store applies them in SQL.
    if !filter.conditions.is_empty() {
        return false;
    }

    if let Some(monitored) = filter.monitored
        && title.monitored != monitored
    {
        return false;
    }

    if !filter.content_statuses.is_empty() {
        let status = title
            .content_status
            .as_deref()
            .map(normalize_catalog_status)
            .unwrap_or_default();
        if !filter
            .content_statuses
            .iter()
            .any(|candidate| title_catalog_status_filter_matches(*candidate, &status))
        {
            return false;
        }
    }

    true
}

fn title_matches_catalog_tag_filter(title: &Title, category: &str, tag_keys: &[String]) -> bool {
    tag_keys.is_empty()
        || title.canonical_tags.iter().any(|tag| {
            tag.category.eq_ignore_ascii_case(category)
                && tag_keys.iter().any(|tag_key| tag_key == &tag.key)
        })
}

fn title_catalog_filter_counts(
    titles: &[Title],
    active_filter: &TitleCatalogFilter,
) -> TitleCatalogFilterCounts {
    let all_filter = TitleCatalogFilter {
        monitored: None,
        content_statuses: Vec::new(),
        ..active_filter.clone()
    };
    let monitored_filter = TitleCatalogFilter {
        monitored: Some(true),
        content_statuses: active_filter.content_statuses.clone(),
        ..active_filter.clone()
    };
    let unmonitored_filter = TitleCatalogFilter {
        monitored: Some(false),
        content_statuses: active_filter.content_statuses.clone(),
        ..active_filter.clone()
    };
    let continuing_filter = TitleCatalogFilter {
        monitored: active_filter.monitored,
        content_statuses: vec![TitleCatalogContentStatus::Continuing],
        ..active_filter.clone()
    };
    let ended_filter = TitleCatalogFilter {
        monitored: active_filter.monitored,
        content_statuses: vec![TitleCatalogContentStatus::Ended],
        ..active_filter.clone()
    };

    TitleCatalogFilterCounts {
        all: titles
            .iter()
            .filter(|title| title_matches_catalog_filter(title, &all_filter))
            .count(),
        monitored: titles
            .iter()
            .filter(|title| title_matches_catalog_filter(title, &monitored_filter))
            .count(),
        unmonitored: titles
            .iter()
            .filter(|title| title_matches_catalog_filter(title, &unmonitored_filter))
            .count(),
        continuing: titles
            .iter()
            .filter(|title| title_matches_catalog_filter(title, &continuing_filter))
            .count(),
        ended: titles
            .iter()
            .filter(|title| title_matches_catalog_filter(title, &ended_filter))
            .count(),
        // The fallback surface has no media files, so it cannot count any of these
        // and reports zero rather than a number it made up. The production store
        // computes them in SQL.
        missing: 0,
        partial: 0,
        complete: 0,
        needs_attention: 0,
    }
}

fn title_catalog_status_filter_matches(
    candidate: TitleCatalogContentStatus,
    normalized_status: &str,
) -> bool {
    match candidate {
        TitleCatalogContentStatus::Continuing => normalized_status == "continuing",
        TitleCatalogContentStatus::Ended => normalized_status == "ended",
    }
}

fn normalize_catalog_status(value: &str) -> String {
    match value.trim().to_lowercase().as_str() {
        "returning" => "continuing".to_string(),
        "finished" => "ended".to_string(),
        other => other.to_string(),
    }
}

/// A stored library whose facet this build cannot read. No workflow runs for
/// it, but its roots still hold the operator's files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadableLibrary {
    pub id: String,
    pub name: String,
    pub root_paths: Vec<String>,
}

#[async_trait]
pub trait LibraryRepository: Send + Sync {
    /// Leaves out a library whose facet cannot be read; see
    /// [`Self::list_unreadable`].
    async fn list(&self, facet: Option<MediaFacet>) -> AppResult<Vec<Library>>;
    /// The libraries [`Self::list`] leaves out because their stored facet
    /// cannot be read, for the checks that keep every library root protected.
    async fn list_unreadable(&self) -> AppResult<Vec<UnreadableLibrary>> {
        Ok(Vec::new())
    }
    /// The path of every library root, those of [`Self::list_unreadable`]
    /// included, trimmed and never blank. Read by the checks that protect
    /// roots, so a store answers it with one narrow read.
    async fn list_root_paths(&self) -> AppResult<Vec<String>> {
        let mut paths = crate::catalog_workflow::library_root_folders_from_libraries(
            &self.list(None).await?,
            None,
        )
        .into_iter()
        .map(|root| root.path)
        .collect::<Vec<_>>();
        paths.extend(
            self.list_unreadable()
                .await?
                .into_iter()
                .flat_map(|library| library.root_paths),
        );
        Ok(paths)
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<Library>>;
    async fn default_for_facet(&self, facet: MediaFacet) -> AppResult<Option<Library>>;
    async fn create(&self, library: Library, roots: Vec<LibraryRootDraft>) -> AppResult<Library>;
    async fn update(
        &self,
        library_id: &str,
        name: String,
        slug: String,
        roots: Vec<LibraryRootDraft>,
    ) -> AppResult<Library>;
    /// Replace one root's configured path, keeping its identity (FR-021,
    /// FR-078). Returns the library as it stands afterwards.
    ///
    /// # Why this is not [`LibraryRepository::update`]
    ///
    /// `update` is a replace-on-write of the whole root list, and it re-keys
    /// root identity **by normalized path**: a root whose path is absent from
    /// the submitted list is a *removed* root (refused outright while titles
    /// reference it), and a path that is not already stored is allocated a
    /// brand-new synthetic id. A path change submitted through `update` is
    /// therefore read as "delete root A, create root B" — which is exactly the
    /// identity change FR-021 forbids, and which the referenced-root guard
    /// rejects before it can even happen. A root change needs the one write
    /// `update` cannot express: the same row, a different path.
    async fn set_root_path(&self, root_id: &str, path: &str) -> AppResult<Library>;
    async fn delete_library(&self, library_id: &str) -> AppResult<bool>;
    async fn title_library_id(&self, title_id: &str) -> AppResult<Option<String>>;
    /// The number of titles under each library root, keyed by root id. A
    /// title counts toward a root of its own library only. Roots with no
    /// titles are absent.
    async fn root_title_counts(&self) -> AppResult<std::collections::HashMap<String, i64>>;
    /// The number of this library's titles whose stored facet cannot be read,
    /// keyed by the root they name; the empty key holds those that name none.
    /// Every title read leaves such a title out, so an operation that moves or
    /// removes a library or root asks here whether one would be left behind.
    async fn unreadable_title_counts_by_root(
        &self,
        library_id: &str,
    ) -> AppResult<std::collections::HashMap<String, i64>>;
    /// Whether the background full-hash backfill reads each of these
    /// libraries' files, keyed by library id. A library absent from the map
    /// does not exist. Stores without the setting keep the job on.
    async fn full_hash_backfill_enabled(
        &self,
        library_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, bool>> {
        Ok(library_ids.iter().map(|id| (id.clone(), true)).collect())
    }
    /// Turn the background full-hash backfill on or off for one library.
    /// `false` when no such library exists.
    async fn set_full_hash_backfill_enabled(
        &self,
        library_id: &str,
        enabled: bool,
    ) -> AppResult<bool> {
        let _ = (library_id, enabled);
        Err(AppError::Repository(
            "this library store cannot change the full-hash backfill setting".to_string(),
        ))
    }
}

#[derive(Clone, Debug)]
pub struct NewMediaRequest {
    pub id: String,
    pub library_id: String,
    pub facet: MediaFacet,
    pub identity_fingerprint: String,
    pub title: String,
    pub sort_title: Option<String>,
    pub slug: Option<String>,
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub language: Option<String>,
    pub content_status: Option<String>,
    pub rating_summary: TitleRatingSummary,
    pub requested_quality_profile_id: Option<String>,
    pub requested_quality_profile_name: Option<String>,
    pub requested_monitor_type: Option<String>,
    /// Season/series-movie picks captured for the `advanced` monitor type.
    pub requested_monitor_selection: Option<MonitorSelection>,
    /// Required audio languages for the new title; `None` inherits.
    pub requested_required_audio_languages: Option<Vec<String>>,
    /// Preferred audio languages for the new title; `None` inherits.
    pub requested_preferred_audio_languages: Option<Vec<String>>,
    /// Lease the requester asked for, in days; `None` means forever
    /// (spec 0003 FR-040).
    pub requested_lease_days: Option<i64>,
    /// Versioned metadata snapshot captured at submit (spec 0003 FR-030),
    /// already serialized. `{}` when nothing was captured.
    pub metadata_snapshot_json: String,
    pub external_ids: Vec<ExternalId>,
    pub created_by_user_id: String,
    pub origin: scryer_domain::MediaRequestOrigin,
}

/// Which of the library's added quality profiles an approval switches off
/// on the title it creates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApprovalProfileChoices {
    /// The ones the request rules switched off, as stamped on the request
    /// row when the rules judged it.
    RequestRules,
    /// These keys, replacing what the rules chose.
    SwitchedOff(Vec<scryer_domain::ProfileSlot>),
}

#[derive(Clone, Debug)]
pub struct MediaRequestResolution {
    pub status: scryer_domain::MediaRequestStatus,
    /// Who resolved it. `None` when policy did (spec 0003 §4.4): a rule-driven
    /// denial has no human resolver, and the column is nullable in both
    /// dialects, so inventing a system user id would be a lie the UI would
    /// render as a person's decision.
    pub resolved_by_user_id: Option<String>,
    pub resolved_at: chrono::DateTime<chrono::Utc>,
    pub created_title_id: Option<String>,
    pub approved_quality_profile_id: Option<String>,
    pub approved_quality_profile_name: Option<String>,
    /// Lease the approver granted, in days; `None` means forever
    /// (spec 0003 FR-040).
    pub approved_lease_days: Option<i64>,
    /// Trace that produced this resolution, when rules decided it
    /// (spec 0003 FR-016).
    pub decision_id: Option<String>,
    /// Rule sets that voted for the outcome.
    pub decided_by_rule_set_ids: Vec<String>,
    /// Tags the rules emitted (spec 0003 FR-050).
    pub policy_tags: Vec<String>,
    pub event: NewDomainEvent,
}

#[derive(Clone, Debug)]
pub struct MediaRequestSubmissionResult {
    pub request: MediaRequest,
    pub event: DomainEvent,
}

#[derive(Clone, Debug)]
pub struct MediaRequestResolutionResult {
    pub updated: u64,
    pub event: Option<DomainEvent>,
}

#[derive(Clone, Debug)]
pub struct MediaRequestUpdateResult {
    pub request: MediaRequest,
    pub event: DomainEvent,
}

/// The order a request list is read in.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MediaRequestOrder {
    /// Most recently changed first.
    #[default]
    RecentlyUpdated,
    /// Longest waiting first, by when the request was created.
    OldestCreated,
}

/// The most requests [`MediaRequestRepository::request_ids_for_title_identity`]
/// names. A title with more is answered `None`.
pub const MEDIA_REQUEST_TITLE_IDENTITY_MAX_IDS: usize = 500;

#[derive(Clone, Debug, Default)]
pub struct MediaRequestQuery {
    pub facet: Option<MediaFacet>,
    pub library_ids: Option<Vec<String>>,
    pub status: Option<scryer_domain::MediaRequestStatus>,
    pub requester_user_id: Option<String>,
    /// Only requests that created this title.
    pub created_title_id: Option<String>,
    pub order: MediaRequestOrder,
    /// The most rows to return, taken after `offset` in the list order. `None`
    /// reads every matching row, for the internal passes that need them all.
    pub limit: Option<usize>,
    /// Rows to skip in the list order. Read only with `limit`.
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MediaRequestQualityProfileReferenceCounts {
    /// Only pending requests can still consume a requested profile. Approval
    /// creates the title before writing the terminal status, so approved IDs
    /// are protected by the title reference instead of request history.
    pub pending_requested: u64,
}

/// The metadata staged for one request subject: what one SMG read returned,
/// reduced to the request shape and kept so a preview and the submit that
/// follows read the same record without asking SMG again.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagedMediaRequestMetadata {
    /// The subject: the facet and its normalized external identifiers.
    pub staging_key: String,
    /// The staged record as the application serialized it.
    pub payload_json: String,
    pub staged_at: DateTime<Utc>,
}

/// One requester's own submissions, aggregated in the store for the
/// requester-history facts. Each figure is what the matching
/// [`MediaRequestRepository::count_for_requester`] or
/// [`MediaRequestRepository::latest_request_at_for_user`] call answers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MediaRequestRequesterSummary {
    pub pending_count: u64,
    /// Approved, created at or after `since`.
    pub approved_since_count: u64,
    /// Rejected, created at or after `since`.
    pub rejected_since_count: u64,
    /// Approved, at any time.
    pub approved_count: u64,
    /// When they last submitted anything; `None` when they never have.
    pub latest_request_at: Option<DateTime<Utc>>,
}

/// What has been asked for one identity before, aggregated in the store so
/// the request facts never decode a request row to count it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MediaRequestFingerprintSummary {
    /// Requests for the identity, any requester, any status.
    pub request_count: u64,
    pub any_rejected: bool,
    pub any_approved: bool,
    /// Distinct members other than the requester who asked for the identity,
    /// as a submitter or a joined co-requester.
    pub other_requester_count: u64,
    /// A request submitted by another member is still pending.
    pub pending_by_other_requester: bool,
}

impl MediaRequestFingerprintSummary {
    /// The summary of an already loaded history, for stores that only have
    /// [`MediaRequestRepository::history_for_fingerprint`].
    pub fn from_history(
        history: &[MediaRequest],
        requester_user_id: &str,
        excluding_request_id: Option<&str>,
    ) -> Self {
        use scryer_domain::MediaRequestStatus;
        let mut summary = Self::default();
        let mut others = std::collections::HashSet::new();
        for request in history
            .iter()
            .filter(|request| excluding_request_id != Some(request.id.as_str()))
        {
            summary.request_count += 1;
            summary.any_rejected |= request.status == MediaRequestStatus::Rejected;
            summary.any_approved |= request.status == MediaRequestStatus::Approved;
            summary.pending_by_other_requester |= request.status == MediaRequestStatus::Pending
                && request.created_by_user_id != requester_user_id;
            for user_id in std::iter::once(request.created_by_user_id.as_str()).chain(
                request
                    .requesters
                    .iter()
                    .map(|requester| requester.user_id.as_str()),
            ) {
                if user_id != requester_user_id {
                    others.insert(user_id.to_string());
                }
            }
        }
        summary.other_requester_count = others.len() as u64;
        summary
    }
}

#[async_trait]
pub trait MediaRequestRepository: Send + Sync {
    async fn submit(
        &self,
        request: NewMediaRequest,
        requester: &User,
        submitted_event: NewDomainEvent,
    ) -> AppResult<MediaRequestSubmissionResult>;

    async fn get(&self, request_id: &str) -> AppResult<Option<MediaRequest>>;

    /// Resolve matching pending rows while preserving each sibling's lease
    /// and policy provenance. Persistent stores must commit approval retention
    /// claims and resolution events atomically with the request transitions.
    async fn resolve_pending_overlapping(
        &self,
        request: &MediaRequest,
        resolution: MediaRequestResolution,
    ) -> AppResult<MediaRequestResolutionResult>;

    async fn resolve_pending(
        &self,
        request_id: &str,
        resolution: MediaRequestResolution,
    ) -> AppResult<MediaRequestResolutionResult>;

    /// `requested_lease_days` is the lease the requester now wants; `None`
    /// means forever (spec 0003 FR-040). It is always written, because the edit
    /// form always carries the current value — there is no "leave it alone".
    // Eight parameters because the edit form always carries every preference
    // it can change; bundling them into a struct would hide that "absent"
    // never means "leave it alone" here.
    #[allow(clippy::too_many_arguments)]
    async fn update_pending_request_preferences(
        &self,
        request_id: &str,
        requested_quality_profile_id: String,
        requested_quality_profile_name: String,
        requested_monitor_type: Option<String>,
        requested_monitor_selection: Option<MonitorSelection>,
        requested_required_audio_languages: Option<Vec<String>>,
        requested_preferred_audio_languages: Option<Vec<String>>,
        requested_lease_days: Option<i64>,
        updated_event: NewDomainEvent,
    ) -> AppResult<MediaRequestUpdateResult>;

    /// Put one rejected request back to pending and record `reopened_event`
    /// in the same transaction. The submitter, requesters, creation time,
    /// preferences and policy provenance are kept; only the resolution is
    /// cleared. Fails with a validation error when the row is not rejected.
    async fn reopen_rejected(
        &self,
        request_id: &str,
        reopened_event: NewDomainEvent,
    ) -> AppResult<MediaRequestUpdateResult>;

    async fn count_pending_by_facet(&self, library_ids: &[String])
    -> AppResult<MediaRequestCounts>;

    /// [`Self::count_pending_by_facet`] for each library on its own, one entry
    /// per library id. SQL stores count them in one grouped read.
    async fn count_pending_by_library_and_facet(
        &self,
        library_ids: &[String],
    ) -> AppResult<HashMap<String, MediaRequestCounts>> {
        let mut by_library = HashMap::with_capacity(library_ids.len());
        for library_id in library_ids {
            let counts = self
                .count_pending_by_facet(std::slice::from_ref(library_id))
                .await?;
            by_library.insert(library_id.clone(), counts);
        }
        Ok(by_library)
    }

    /// Requester user ids for each of `title_ids`, keyed by title id.
    ///
    /// A title appears in the map exactly when at least one media request
    /// created it, so key presence — not a non-empty list — is the answer to
    /// "was this requested". Each entry lists the submitters of those requests
    /// in request order, then everyone else who joined them in the order they
    /// did, deduped keeping the first appearance. The order is stable across
    /// calls: the facts document is compared between runs, so an order that
    /// drifted would read as a changed fact.
    ///
    /// Each entry also carries the `created_at` of the oldest of those
    /// requests, read by the same statement as the submitters.
    ///
    /// Batched on purpose: lifecycle evaluation asks this for a whole chunk
    /// of titles at once, and a per-title query would make the pass scale with
    /// the library.
    async fn requester_user_ids_by_title_ids(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, crate::types::TitleRequesters>>;

    /// The origin of the oldest request that created each of `title_ids`,
    /// over the same requests [`Self::requester_user_ids_by_title_ids`] reads.
    /// A title is a key exactly when it is a key there.
    async fn request_origins_by_title_ids(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, scryer_domain::MediaRequestOrigin>> {
        let mut requests: Vec<MediaRequest> = self
            .list(MediaRequestQuery::default())
            .await?
            .into_iter()
            .filter(|request| {
                !request.identity_fingerprint.starts_with("list-movie:")
                    && request
                        .created_title_id
                        .as_ref()
                        .is_some_and(|title_id| title_ids.contains(title_id))
            })
            .collect();
        requests
            .sort_by(|left, right| (left.created_at, &left.id).cmp(&(right.created_at, &right.id)));
        let mut by_title = HashMap::new();
        for request in requests {
            if let Some(title_id) = request.created_title_id {
                by_title.entry(title_id).or_insert(request.origin);
            }
        }
        Ok(by_title)
    }

    /// Commit the title, monitoring selection, approval, claim and events as
    /// one unit. The caller holds the mutation guard for title.id.
    /// `profile_choices` names the library's added quality profiles switched
    /// off on the title, stored in the same unit only when the approval
    /// creates the title: a title already in the library keeps its own. A
    /// key the library no longer adds when the unit commits is skipped.
    async fn approve_with_title(
        &self,
        _request: &MediaRequest,
        _title: Title,
        _options: TitleOptionsPatch,
        _profile_choices: ApprovalProfileChoices,
        _resolution: MediaRequestResolution,
        _added_event: NewDomainEvent,
    ) -> AppResult<(
        CreateTitleOutcome,
        MediaRequestResolutionResult,
        Option<DomainEvent>,
    )> {
        Err(AppError::Repository(
            "atomic request approval is unsupported".into(),
        ))
    }

    async fn count_quality_profile_references(
        &self,
        profile_id: &str,
    ) -> AppResult<MediaRequestQualityProfileReferenceCounts> {
        let profile_id = profile_id.trim();
        if profile_id.is_empty() {
            return Ok(MediaRequestQualityProfileReferenceCounts::default());
        }
        let requests = self.list(MediaRequestQuery::default()).await?;
        Ok(MediaRequestQualityProfileReferenceCounts {
            pending_requested: requests
                .iter()
                .filter(|request| {
                    request.status == scryer_domain::MediaRequestStatus::Pending
                        && request
                            .requested_quality_profile_id
                            .as_deref()
                            .is_some_and(|value| value.eq_ignore_ascii_case(profile_id))
                })
                .count() as u64,
        })
    }

    async fn list(&self, query: MediaRequestQuery) -> AppResult<Vec<MediaRequest>>;

    /// The stored requests of `library_id` that carry any of `external_ids`,
    /// matched the way a title is matched to a request: source without regard
    /// to ASCII case, value exactly. A request removed with the account that
    /// submitted it is not among them, since its ids went with it. `None`
    /// when the store cannot name them, or when there are more than
    /// [`MEDIA_REQUEST_TITLE_IDENTITY_MAX_IDS`]; the caller then considers
    /// every request.
    async fn request_ids_for_title_identity(
        &self,
        _library_id: &str,
        _external_ids: &[ExternalId],
    ) -> AppResult<Option<Vec<String>>> {
        Ok(None)
    }

    /// How many requests `user_id` submitted, optionally narrowed to one status
    /// and to requests created at or after `since`. Edits exclude their own
    /// request so a resubmission observes only prior requests.
    ///
    /// Counts submissions, not joins: the requester-history facts
    /// (`pending_request_count`, `approved_last_30d`, …) ask what this person
    /// asked for, and a user who seconded someone else's request did not.
    async fn count_for_requester(
        &self,
        user_id: &str,
        status: Option<scryer_domain::MediaRequestStatus>,
        since: Option<DateTime<Utc>>,
        excluding_request_id: Option<&str>,
    ) -> AppResult<u64>;

    /// Every request ever made for this identity, any requester, any status,
    /// newest first. Feeds `previous_request_count` / `previously_denied` /
    /// `previously_approved`.
    async fn history_for_fingerprint(
        &self,
        identity_fingerprint: &str,
    ) -> AppResult<Vec<MediaRequest>>;

    /// [`Self::history_for_fingerprint`] reduced to the counts the request
    /// facts read, seen from `requester_user_id`, without the request being
    /// edited. A store answers it in one aggregate statement.
    async fn fingerprint_history_summary(
        &self,
        identity_fingerprint: &str,
        requester_user_id: &str,
        excluding_request_id: Option<&str>,
    ) -> AppResult<MediaRequestFingerprintSummary> {
        let history = self.history_for_fingerprint(identity_fingerprint).await?;
        Ok(MediaRequestFingerprintSummary::from_history(
            &history,
            requester_user_id,
            excluding_request_id,
        ))
    }

    /// Titles in `library_id` that requests submitted by `user_id` created.
    /// Only a store that holds both requests and titles can answer; the
    /// default says so rather than reporting zero.
    async fn count_created_titles_in_library_for_requester(
        &self,
        _user_id: &str,
        _library_id: &str,
    ) -> AppResult<u64> {
        Err(AppError::Repository(
            "this request store cannot count the titles a requester's requests created".into(),
        ))
    }

    /// The requester-history figures for `user_id`, with the request being
    /// edited excluded. A store answers it in one aggregate statement; this
    /// default composes the separate reads.
    async fn requester_history_summary(
        &self,
        user_id: &str,
        since: DateTime<Utc>,
        excluding_request_id: Option<&str>,
    ) -> AppResult<MediaRequestRequesterSummary> {
        use scryer_domain::MediaRequestStatus;
        Ok(MediaRequestRequesterSummary {
            pending_count: self
                .count_for_requester(
                    user_id,
                    Some(MediaRequestStatus::Pending),
                    None,
                    excluding_request_id,
                )
                .await?,
            approved_since_count: self
                .count_for_requester(
                    user_id,
                    Some(MediaRequestStatus::Approved),
                    Some(since),
                    excluding_request_id,
                )
                .await?,
            rejected_since_count: self
                .count_for_requester(
                    user_id,
                    Some(MediaRequestStatus::Rejected),
                    Some(since),
                    excluding_request_id,
                )
                .await?,
            approved_count: self
                .count_for_requester(
                    user_id,
                    Some(MediaRequestStatus::Approved),
                    None,
                    excluding_request_id,
                )
                .await?,
            latest_request_at: self
                .latest_request_at_for_user(user_id, excluding_request_id)
                .await?,
        })
    }

    /// When `user_id` last submitted anything, for `days_since_last_request`.
    /// Excludes the request currently being edited when its id is provided.
    /// `None` when they never have — a real answer, not an unknown.
    async fn latest_request_at_for_user(
        &self,
        user_id: &str,
        excluding_request_id: Option<&str>,
    ) -> AppResult<Option<DateTime<Utc>>>;

    /// The metadata staged for `staging_key`, if any.
    async fn staged_metadata(
        &self,
        staging_key: &str,
    ) -> AppResult<Option<StagedMediaRequestMetadata>>;

    /// Store the staged metadata for its subject, replacing what was staged
    /// for that subject before.
    async fn stage_metadata(&self, record: &StagedMediaRequestMetadata) -> AppResult<()>;

    /// The staged metadata of every key in `staging_keys` that has a record,
    /// in no particular order. A store answers a batch in bind-safe reads,
    /// not one read per key.
    async fn staged_metadata_many(
        &self,
        staging_keys: &[String],
    ) -> AppResult<Vec<StagedMediaRequestMetadata>> {
        let mut records = Vec::new();
        for staging_key in staging_keys {
            records.extend(self.staged_metadata(staging_key).await?);
        }
        Ok(records)
    }

    /// Store a batch of staged records as [`Self::stage_metadata`] would each
    /// one. A store writes the batch in one transaction.
    async fn stage_metadata_many(&self, records: &[StagedMediaRequestMetadata]) -> AppResult<()> {
        for record in records {
            self.stage_metadata(record).await?;
        }
        Ok(())
    }

    /// Remove up to `limit` staged records staged before `cutoff`. Returns how
    /// many went. A call that finds none writes nothing. Request rows keep
    /// their own copy of the metadata and are never touched.
    async fn delete_staged_metadata_before(
        &self,
        cutoff: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<usize>;

    /// Stamp the request-rule verdict onto a request row that is *not* being
    /// resolved (spec 0003 FR-016).
    ///
    /// Submit and edit evaluate every request, including the ones that end up
    /// waiting for a human — and those rows still have to say which trace judged
    /// them, so an approver can see the policy verdict beside the request. The
    /// resolve paths carry the same three fields on
    /// [`MediaRequestResolution`]; this is the pending case, which has no
    /// resolution to ride along with.
    ///
    /// `switched_off_profiles` are the library's added quality profiles the
    /// rules switch off on the title an approval creates, which a person's
    /// approval applies unless they choose otherwise.
    async fn record_decision_on_request(
        &self,
        request_id: &str,
        decision_id: Option<&str>,
        rule_set_ids: &[String],
        tags: &[String],
        switched_off_profiles: &[scryer_domain::ProfileSlot],
    ) -> AppResult<()>;

    /// Rename `label` to `replacement`, or drop it when `replacement` is
    /// `None`, in the `policy_tags` of every **pending** request. Returns how
    /// many rows changed.
    ///
    /// The title tag registry stores membership by label, so a rename is a data
    /// migration across every place a label is held — and a pending request
    /// holds one that an approver is about to apply. Resolved requests are
    /// deliberately excluded: their policy tags record what was decided, and a
    /// rewrite would falsify the history the decision trace explains.
    async fn rewrite_pending_policy_tag(
        &self,
        label: &str,
        replacement: Option<&str>,
    ) -> AppResult<u64>;
}

#[async_trait]
pub trait TitleImageRepository: Send + Sync {
    async fn list_title_image_refresh_work(
        &self,
        limit: usize,
        skipped: &[TitleImageSyncTask],
    ) -> AppResult<Vec<TitleImageSyncTask>>;

    async fn clear_title_image_cache(&self) -> AppResult<()>;

    async fn upsert_title_image_source_result(
        &self,
        title_id: &str,
        result: TitleImageSourceResult,
        event: Option<NewDomainEvent>,
    ) -> AppResult<crate::TitleImageUpsert>;

    async fn get_title_image_blob(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        variant_key: &str,
    ) -> AppResult<Option<TitleImageBlob>>;

    /// [`Self::get_title_image_blob`], but only while the stored image was
    /// made from `source_url`: an address the title no longer presents is
    /// never answered with the image of another.
    async fn get_title_image_blob_for_source(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        variant_key: &str,
        source_url: &str,
    ) -> AppResult<Option<TitleImageBlob>>;

    /// A title's stored artworks of one kind, in rank order, with its choice.
    /// At most [`crate::TITLE_ARTWORK_LIMIT_PER_KIND`] listed artworks, plus a
    /// chosen one the gateway stopped listing.
    async fn list_title_artworks(
        &self,
        title_id: &str,
        kind: TitleImageKind,
    ) -> AppResult<crate::TitleArtworkCatalog> {
        let _ = (title_id, kind);
        Ok(crate::TitleArtworkCatalog::default())
    }

    /// Whether the title has a choice of the kind that names an artwork it
    /// holds.
    async fn has_title_artwork_choice(
        &self,
        title_id: &str,
        kind: TitleImageKind,
    ) -> AppResult<bool> {
        let _ = (title_id, kind);
        Ok(false)
    }

    /// One stored artwork of the title and kind.
    async fn get_title_artwork(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        artwork_id: &str,
    ) -> AppResult<Option<crate::TitleArtworkRecord>> {
        let _ = (title_id, kind, artwork_id);
        Ok(None)
    }

    /// Save a choice in one transaction: the artwork's gone mark is cleared,
    /// the choice saved, the title's address resolved to it and `adopted`,
    /// the image fetched from it, stored. `event` is written with them when
    /// the presented image changed.
    async fn choose_title_artwork(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        artwork_id: &str,
        chosen_by: Option<String>,
        adopted: TitleImageSourceResult,
        event: NewDomainEvent,
    ) -> AppResult<crate::TitleArtworkResolution> {
        let _ = (title_id, artwork_id, chosen_by, adopted, event);
        Err(AppError::Repository(format!(
            "title artwork choices are not stored here ({})",
            kind.as_str()
        )))
    }

    /// Delete the choice and resolve the title's address of that kind.
    async fn clear_title_artwork_choice(
        &self,
        title_id: &str,
        kind: TitleImageKind,
    ) -> AppResult<crate::TitleArtworkResolution> {
        let _ = title_id;
        Err(AppError::Repository(format!(
            "title artwork choices are not stored here ({})",
            kind.as_str()
        )))
    }

    /// Mark the artwork at `url` gone and resolve the title's address of that
    /// kind, in one transaction. `None` when no stored artwork has that
    /// address or it is already marked: nothing is written then.
    async fn mark_title_artwork_unavailable(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        url: &str,
    ) -> AppResult<Option<crate::TitleArtworkResolution>> {
        let _ = (title_id, kind, url);
        Ok(None)
    }
}

/// A kind of image the proxy serves. Its code is stored with each source and
/// is part of the source's token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageProxyKind {
    Poster,
    Fanart,
    EpisodeStill,
    Person,
}

impl ImageProxyKind {
    pub const ALL: [Self; 4] = [Self::Poster, Self::Fanart, Self::EpisodeStill, Self::Person];

    /// The kind's stored code.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Poster => "poster",
            Self::Fanart => "fanart",
            Self::EpisodeStill => "episode_still",
            Self::Person => "person",
        }
    }

    /// The kind a stored code names; `None` for a code this version does not
    /// know.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == code)
    }

    /// The shape of the placeholder shown when the image is missing.
    pub fn fallback_class(self) -> ImageProxyFallbackClass {
        match self {
            Self::Poster | Self::Person => ImageProxyFallbackClass::Portrait,
            Self::Fanart | Self::EpisodeStill => ImageProxyFallbackClass::Landscape,
        }
    }
}

/// The shape of a missing image's placeholder, which follows from its kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageProxyFallbackClass {
    Portrait,
    Landscape,
}

impl ImageProxyFallbackClass {
    /// The class's stored code.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Portrait => "portrait",
            Self::Landscape => "landscape",
        }
    }
}

/// What an image source belongs to. Its code is stored with each source and
/// is part of the source's token, so a code never changes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ImageProxyOwnerType {
    /// A title in the library.
    Title,
    /// An episode in the library.
    Episode,
    /// A season in the library.
    Season,
    /// A movie entity, for its credits.
    Movie,
    /// A discovery item not yet in the library.
    Discovery,
    /// A media request.
    MediaRequest,
    /// A metadata search result.
    MetadataSearch,
    /// A movie looked up in metadata.
    MetadataMovie,
    /// A series looked up in metadata.
    MetadataSeries,
    /// An episode of a series looked up in metadata.
    MetadataEpisode,
}

impl ImageProxyOwnerType {
    pub const ALL: [Self; 10] = [
        Self::Title,
        Self::Episode,
        Self::Season,
        Self::Movie,
        Self::Discovery,
        Self::MediaRequest,
        Self::MetadataSearch,
        Self::MetadataMovie,
        Self::MetadataSeries,
        Self::MetadataEpisode,
    ];

    /// The owner type's stored code.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Episode => "episode",
            Self::Season => "season",
            Self::Movie => "movie",
            Self::Discovery => "discovery",
            Self::MediaRequest => "media_request",
            Self::MetadataSearch => "metadata_search",
            Self::MetadataMovie => "metadata_movie",
            Self::MetadataSeries => "metadata_series",
            Self::MetadataEpisode => "metadata_episode",
        }
    }

    /// The owner type a stored code names; `None` for a code this version
    /// does not know.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|owner| owner.as_str() == code)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageProxyRegistration {
    pub upstream_url: Option<String>,
    pub owner_type: Option<ImageProxyOwnerType>,
    pub owner_id: Option<String>,
    pub image_kind: ImageProxyKind,
    pub default_variant: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageProxySourceRecord {
    pub token: String,
    pub upstream_url: Option<String>,
    pub owner_type: Option<ImageProxyOwnerType>,
    pub owner_id: Option<String>,
    pub image_kind: ImageProxyKind,
    pub last_seen_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageProxyCacheEntryRecord {
    pub token: String,
    pub variant: String,
    pub content_type: crate::ImageFormat,
    pub byte_size: i64,
    pub upstream_etag: Option<String>,
    pub upstream_last_modified: Option<String>,
    pub fetched_at: chrono::DateTime<chrono::Utc>,
    pub last_accessed_at: chrono::DateTime<chrono::Utc>,
}

/// Aggregate size of the on-disk image proxy cache, as recorded by the
/// `byte_size` scalars persisted with each cache entry.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ImageProxyCacheUsage {
    pub total_bytes: u64,
    pub entry_count: u64,
}

#[async_trait]
pub trait ImageProxyRepository: Send + Sync {
    /// Registers a server-approved image source and returns its Scryer-owned URL.
    /// Implementations must never accept registrations from the HTTP image route.
    fn register_image_source(&self, registration: ImageProxyRegistration) -> String;
    async fn flush_image_proxy_sources(&self) -> AppResult<()>;
    fn clear_image_proxy_memory(&self);

    async fn get_image_proxy_source(
        &self,
        token: &str,
    ) -> AppResult<Option<ImageProxySourceRecord>>;

    async fn get_image_proxy_cache_entry(
        &self,
        token: &str,
        variant: &str,
    ) -> AppResult<Option<ImageProxyCacheEntryRecord>>;

    async fn upsert_image_proxy_cache_entry(
        &self,
        entry: &ImageProxyCacheEntryRecord,
    ) -> AppResult<()>;

    async fn touch_image_proxy_cache_entry(
        &self,
        token: &str,
        variant: &str,
        observed_fetched_at: chrono::DateTime<chrono::Utc>,
        last_accessed_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()>;

    async fn delete_image_proxy_cache_entry(&self, token: &str, variant: &str) -> AppResult<()>;

    /// [`Self::delete_image_proxy_cache_entry`] for each `(token, variant)`.
    async fn delete_image_proxy_cache_entries(&self, keys: &[(String, String)]) -> AppResult<()>;

    async fn list_image_proxy_cache_entries_lru(
        &self,
    ) -> AppResult<Vec<ImageProxyCacheEntryRecord>>;

    /// Returns the least-recently-accessed cache entries, oldest first,
    /// bounded to `limit` rows so budget enforcement never loads the table.
    async fn list_image_proxy_cache_entries_lru_oldest(
        &self,
        limit: u32,
    ) -> AppResult<Vec<ImageProxyCacheEntryRecord>>;

    /// Cached JPEG entries in `(token, variant)` order after `after`, at most
    /// `limit` of them. Keyset pagination keeps both admission and failure
    /// retries bounded per run.
    async fn list_cached_jpegs(
        &self,
        limit: usize,
        after: Option<(&str, &str)>,
    ) -> AppResult<Vec<ImageProxyCacheEntryRecord>>;

    /// Sums the persisted `byte_size` scalars without reading entry rows.
    async fn image_proxy_cache_usage(&self) -> AppResult<ImageProxyCacheUsage>;

    async fn clear_image_proxy_cache_entries(&self) -> AppResult<()>;

    async fn prune_image_proxy_sources_before(
        &self,
        cutoff: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64>;

    /// Removes discovery-owned sources whose discovery item no longer exists.
    /// Cache entries follow through the foreign-key cascade.
    async fn prune_orphaned_discovery_image_proxy_sources(&self) -> AppResult<u64>;
}

#[async_trait]
pub trait ImageProxyCacheControl: Send + Sync {
    async fn clear_cache(&self) -> AppResult<()>;
    async fn set_configured_max_bytes(&self, value: u64) -> AppResult<()>;

    /// Cached JPEGs waiting to be re-encoded, in key order after `after`,
    /// at most `limit` of them.
    async fn list_cached_jpegs(
        &self,
        limit: usize,
        after: Option<(&str, &str)>,
    ) -> AppResult<Vec<ImageProxyCacheEntryRecord>>;

    /// Re-encodes a cached JPEG through `processor` and swaps it in.
    /// Returns false when the entry was evicted or refreshed since
    /// admission.
    async fn optimize_cached_jpeg(
        &self,
        entry: ImageProxyCacheEntryRecord,
        processor: std::sync::Arc<dyn TitleImageProcessor>,
    ) -> AppResult<bool>;

    /// Resolves when a cached JPEG may be waiting to be re-encoded.
    async fn wait_for_cached_jpeg(&self);
}

#[async_trait]
pub trait TitleImageProcessor: Send + Sync {
    /// A cached proxy JPEG as lossy WebP no wider than `width`, encoded on
    /// the artwork pool.
    async fn encode_cached_jpeg(&self, bytes: Vec<u8>, width: u32) -> AppResult<Vec<u8>>;

    /// Starts the artwork workers when they are not running yet. An artwork
    /// run calls this before it admits any image, so workers that cannot
    /// start fail the run instead of every image in it.
    async fn start_encoding_workers(&self) -> AppResult<()>;

    async fn fetch_and_process_image(
        &self,
        kind: TitleImageKind,
        source_url: &str,
        variants: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult>;
}

#[async_trait]
pub trait ShowRepository: Send + Sync {
    async fn list_series_movie_links_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_domain::SeriesMovieLink>>;
    /// Batch-load series-movie links for many series titles. Returns a flat list
    /// (each link carries `series_title_id`); callers group by that field. The
    /// default fans out to the singular query; SQL stores override with `IN`.
    async fn list_series_movie_links_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::SeriesMovieLink>> {
        let mut links = Vec::new();
        for title_id in title_ids {
            links.extend(self.list_series_movie_links_for_title(title_id).await?);
        }
        Ok(links)
    }
    /// The movies linked to series in `library_ids` that `probe` can match
    /// by any of their external ids. `None` means the repository has no
    /// probe-scoped read (the default, kept for in-memory test doubles); the
    /// caller then reads the links of every title in those libraries. SQL
    /// stores override it.
    async fn list_catalog_owned_series_movies_matching(
        &self,
        library_ids: &[String],
        probe: &CatalogOwnedProbe,
    ) -> AppResult<Option<Vec<CatalogOwnedSeriesMovieRecord>>> {
        let _ = (library_ids, probe);
        Ok(None)
    }
    async fn list_series_movie_external_id_lookup_matches(
        &self,
        library_ids: &[String],
        lookups: &[TitleExternalIdLookup],
    ) -> AppResult<Vec<SeriesMovieExternalIdLookupMatch>>;
    /// The series-movie links, in every library, whose movie has one of
    /// `tmdb_ids`. The default holds no links; SQL stores override it with a
    /// read served by the movie TMDB id index.
    async fn list_series_movie_links_by_movie_tmdb_ids(
        &self,
        tmdb_ids: &[String],
    ) -> AppResult<Vec<SeriesMovieTmdbMatch>> {
        let _ = tmdb_ids;
        Ok(Vec::new())
    }
    async fn get_series_movie_link_by_id(
        &self,
        link_id: &str,
    ) -> AppResult<Option<scryer_domain::SeriesMovieLink>>;
    /// The film file links that involve any of `title_ids`, as the series or
    /// as the movie title. The default holds none.
    async fn list_film_file_links_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<FilmFileLink>> {
        let _ = title_ids;
        Ok(Vec::new())
    }
    /// Record `link` on its series movie, replacing any link it had.
    async fn set_film_file_link(&self, link: &FilmFileLink) -> AppResult<()> {
        let _ = link;
        Err(AppError::Repository(
            "film file links are not stored by this repository".into(),
        ))
    }
    /// Clear the film file link of each series movie in
    /// `series_movie_link_ids`, and every link to a movie title in
    /// `movie_title_ids`.
    async fn clear_film_file_links(
        &self,
        series_movie_link_ids: &[String],
        movie_title_ids: &[String],
    ) -> AppResult<()> {
        let _ = (series_movie_link_ids, movie_title_ids);
        Ok(())
    }
    async fn list_movie_entity_credits(
        &self,
        movie_entity_id: &str,
    ) -> AppResult<Vec<crate::TitleCredit>> {
        let _ = movie_entity_id;
        Ok(Vec::new())
    }
    async fn find_series_movie_link_by_legacy_collection_id(
        &self,
        collection_id: &str,
    ) -> AppResult<Option<scryer_domain::SeriesMovieLink>>;
    async fn upsert_series_movie_link(
        &self,
        link: scryer_domain::SeriesMovieLink,
    ) -> AppResult<scryer_domain::SeriesMovieLink>;
    /// Set the monitoring of every link in `link_ids` as the operator's own
    /// choice, which metadata refreshes keep; nothing else of a link changes
    /// and an id without a link is ignored. The default writes one link at a
    /// time; SQL stores write them in one transaction.
    async fn set_series_movie_links_monitored(
        &self,
        link_ids: &[String],
        monitored: bool,
    ) -> AppResult<()> {
        for link_id in link_ids {
            if let Some(mut link) = self.get_series_movie_link_by_id(link_id).await? {
                link.monitored = monitored;
                link.monitoring_override = Some(monitored);
                self.upsert_series_movie_link(link).await?;
            }
        }
        Ok(())
    }
    async fn delete_stale_series_movie_links(
        &self,
        title_id: &str,
        retained_link_ids: &[String],
    ) -> AppResult<()>;
    /// Patch one series movie's user tags as a read-modify-write inside a
    /// single transaction, the same way
    /// [`TitleRepository::update_user_tags`] patches a title.
    ///
    /// `add` and `remove` carry already-normalized, already-registry-validated
    /// labels; removals are applied first so a label named in both lists ends
    /// up present. Reserved `scryer:` entries are preserved exactly as stored —
    /// nothing writes one to a link today, but a bag is a bag — and the result
    /// is refused unless [`crate::title_tag_count_allowed`] allows it.
    ///
    /// Defaulted rather than required so the null repository and the non-SQL
    /// test doubles need no boilerplate.
    async fn update_series_movie_link_user_tags(
        &self,
        link_id: &str,
        add: &[String],
        remove: &[String],
    ) -> AppResult<scryer_domain::SeriesMovieLink> {
        let _ = (link_id, add, remove);
        Err(title_tag_registry_unsupported())
    }
    async fn list_collections_for_title(&self, title_id: &str) -> AppResult<Vec<Collection>>;
    async fn list_collection_external_ids(
        &self,
        collection_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>>;
    /// The scoped external ids of these collections: for each, the rows
    /// `list_collection_external_ids` returns, in the same order. SQL stores
    /// read them together; the default reads each collection's.
    async fn list_external_ids_for_collections(
        &self,
        collection_ids: &[String],
    ) -> AppResult<Vec<ScopedExternalId>> {
        let mut ids = Vec::new();
        for collection_id in collection_ids {
            ids.extend(self.list_collection_external_ids(collection_id).await?);
        }
        Ok(ids)
    }
    async fn list_collections_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<Collection>>>;
    async fn get_collection_by_id(&self, collection_id: &str) -> AppResult<Option<Collection>>;
    /// Batch-load collections by id for dataloaders. Missing ids are absent from
    /// the result. The default fans out to `get_collection_by_id`; SQL stores
    /// override with a single `IN` query.
    async fn get_collections_by_ids(&self, ids: &[String]) -> AppResult<Vec<Collection>> {
        let mut collections = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(collection) = self.get_collection_by_id(id).await? {
                collections.push(collection);
            }
        }
        Ok(collections)
    }
    async fn get_collection_by_ordered_path(
        &self,
        ordered_path: &str,
    ) -> AppResult<Option<Collection>>;
    /// Batch-load collections by ordered path. Paths without a collection are
    /// absent from the result. The default fans out to
    /// `get_collection_by_ordered_path`; SQL stores override with one query.
    async fn list_collections_by_ordered_paths(
        &self,
        ordered_paths: &[String],
    ) -> AppResult<Vec<Collection>> {
        let mut collections = Vec::with_capacity(ordered_paths.len());
        for ordered_path in ordered_paths {
            if let Some(collection) = self.get_collection_by_ordered_path(ordered_path).await? {
                collections.push(collection);
            }
        }
        Ok(collections)
    }
    async fn create_collection(&self, collection: Collection) -> AppResult<Collection>;
    async fn update_collection(
        &self,
        collection_id: &str,
        update: CollectionUpdate,
    ) -> AppResult<Collection>;
    /// Sets every episode of the collection to `monitored`, except the ones
    /// `skips` leaves unmonitored, which keep their flag.
    async fn set_collection_episodes_monitored(
        &self,
        collection_id: &str,
        monitored: bool,
        skips: scryer_domain::EpisodeSkipPolicy,
    ) -> AppResult<()>;
    async fn set_collections_monitored(
        &self,
        collection_ids: &[String],
        monitored: bool,
    ) -> AppResult<()>;
    async fn delete_collection(&self, collection_id: &str) -> AppResult<()>;
    async fn delete_collections_for_title(&self, title_id: &str) -> AppResult<()>;
    async fn list_episodes_for_collection(&self, collection_id: &str) -> AppResult<Vec<Episode>>;
    /// Batch-load episodes for many collections. Returns a flat list (each
    /// episode carries `collection_id`); callers group by that field. The
    /// default fans out to `list_episodes_for_collection`; SQL stores override
    /// with a single `IN` query.
    async fn list_episodes_for_collections(
        &self,
        collection_ids: &[String],
    ) -> AppResult<Vec<Episode>> {
        let mut episodes = Vec::new();
        for collection_id in collection_ids {
            episodes.extend(self.list_episodes_for_collection(collection_id).await?);
        }
        Ok(episodes)
    }
    async fn list_episodes_for_title(&self, title_id: &str) -> AppResult<Vec<Episode>>;
    /// Each season of `title_id` with the shortest runtime, in seconds, of
    /// its episodes whose runtime is known and above zero: the season number
    /// as stored, once per season. A season with no such episode is absent.
    /// The default decodes every episode; SQL stores override it with one
    /// grouped read.
    async fn shortest_episode_runtime_by_season(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<(Option<String>, i64)>> {
        let mut shortest: HashMap<Option<String>, i64> = HashMap::new();
        for episode in self.list_episodes_for_title(title_id).await? {
            let Some(runtime) = episode.duration_seconds.filter(|seconds| *seconds > 0) else {
                continue;
            };
            shortest
                .entry(episode.season_number)
                .and_modify(|known| *known = (*known).min(runtime))
                .or_insert(runtime);
        }
        Ok(shortest.into_iter().collect())
    }
    /// Batch-load episodes for many titles. Returns a flat list (each episode
    /// carries `title_id`), in `list_episodes_for_title` order within a title;
    /// callers group by that field. The default fans out to
    /// `list_episodes_for_title`; SQL stores override with a single `IN` query.
    async fn list_episodes_for_titles(&self, title_ids: &[String]) -> AppResult<Vec<Episode>> {
        let mut episodes = Vec::new();
        for title_id in title_ids {
            episodes.extend(self.list_episodes_for_title(title_id).await?);
        }
        Ok(episodes)
    }
    /// The ids of a title's unmonitored episodes. SQL stores override the
    /// default, which decodes every episode, with a read of the ids alone.
    async fn list_unmonitored_episode_ids(&self, title_id: &str) -> AppResult<Vec<String>> {
        Ok(self
            .list_episodes_for_title(title_id)
            .await?
            .into_iter()
            .filter(|episode| !episode.monitored)
            .map(|episode| episode.id)
            .collect())
    }
    /// The ids of these titles' unmonitored episodes. SQL stores read them
    /// together; the default reads each title's.
    async fn list_unmonitored_episode_ids_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        let mut ids = Vec::new();
        for title_id in title_ids {
            ids.extend(self.list_unmonitored_episode_ids(title_id).await?);
        }
        Ok(ids)
    }
    /// The community season layout stored for an anime title, or `None` when
    /// SMG has never sent one.
    ///
    /// Defaulted rather than required: the bridge is a cache of an upstream
    /// dataset, and a store that does not keep it simply reports none, which
    /// leaves every lane on plain TVDB numbering.
    async fn get_anime_numbering_bridge(
        &self,
        _title_id: &str,
    ) -> AppResult<Option<scryer_domain::AnimeNumberingBridge>> {
        Ok(None)
    }
    /// Replace a title's stored bridge. `None` clears it, which is what a
    /// hydration that no longer reports one means.
    async fn replace_anime_numbering_bridge(
        &self,
        _title_id: &str,
        _bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    ) -> AppResult<()> {
        Ok(())
    }
    /// The TVDB order `title_id`'s episode rows are numbered by, or `None`
    /// when they follow the official one. A title that follows an order stores
    /// no bridge: its rows already carry that order's numbers.
    async fn get_followed_episode_order(
        &self,
        _title_id: &str,
    ) -> AppResult<Option<scryer_domain::NumberingBridgeSource>> {
        Ok(None)
    }
    /// Record which TVDB order `title_id`'s episode rows follow, in place of
    /// any stored bridge.
    async fn set_followed_episode_order(
        &self,
        _title_id: &str,
        _order: scryer_domain::NumberingBridgeSource,
    ) -> AppResult<()> {
        Ok(())
    }
    /// Renumber `title_id`'s episode rows from one TVDB order to another and
    /// record the order they now follow, in one transaction.
    async fn apply_episode_order_switch(
        &self,
        _title_id: &str,
        _switch: &EpisodeOrderSwitch,
    ) -> AppResult<()> {
        Ok(())
    }
    /// The layout seasons `title_id` froze for its `numbering` layout
    /// entries. Defaulted like the bridge: a store that keeps none reports
    /// none.
    async fn list_layout_season_assignments(
        &self,
        _title_id: &str,
        _numbering: &str,
    ) -> AppResult<Vec<scryer_domain::LayoutSeasonAssignment>> {
        Ok(Vec::new())
    }
    /// Re-key `rekeyed` frozen rows, freeze `new_assignments` for
    /// `title_id`'s `numbering` layout, and write each episode layout in
    /// `layouts`, all in one transaction. An entry already frozen keeps its
    /// number, and an entry offered a season number another entry already
    /// holds is not frozen: the episodes of that entry are written back to
    /// official numbers. Callers pass only what changed.
    async fn apply_episode_layouts(
        &self,
        _title_id: &str,
        _numbering: &str,
        _rekeyed: &[scryer_domain::LayoutSeasonRekey],
        _new_assignments: &[scryer_domain::LayoutSeasonAssignment],
        _layouts: &[EpisodeLayoutWrite],
    ) -> AppResult<()> {
        Ok(())
    }
    async fn list_episode_external_ids(&self, episode_id: &str)
    -> AppResult<Vec<ScopedExternalId>>;
    /// The scoped external ids of every episode of one title: for each
    /// episode, exactly the rows `list_episode_external_ids` returns, in the
    /// same order, grouped by episode id. The default fans out per episode;
    /// SQL stores override with a single query.
    async fn list_episode_external_ids_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<ScopedExternalId>> {
        let mut ids = Vec::new();
        for episode in self.list_episodes_for_title(title_id).await? {
            ids.extend(self.list_episode_external_ids(&episode.id).await?);
        }
        Ok(ids)
    }
    /// The scoped external ids of these episodes: for each, the rows
    /// `list_episode_external_ids` returns, in the same order. SQL stores
    /// read them together; the default reads each episode's.
    async fn list_external_ids_for_episodes(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<ScopedExternalId>> {
        let mut ids = Vec::new();
        for episode_id in episode_ids {
            ids.extend(self.list_episode_external_ids(episode_id).await?);
        }
        Ok(ids)
    }
    async fn get_episode_by_id(&self, episode_id: &str) -> AppResult<Option<Episode>>;
    /// Batch-load episodes by id for dataloaders. Missing ids are absent from
    /// the result. The default fans out to `get_episode_by_id`; SQL stores
    /// override with a single `IN` query.
    async fn get_episodes_by_ids(&self, ids: &[String]) -> AppResult<Vec<Episode>> {
        let mut episodes = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(episode) = self.get_episode_by_id(id).await? {
                episodes.push(episode);
            }
        }
        Ok(episodes)
    }
    async fn create_episode(&self, episode: Episode) -> AppResult<Episode>;
    async fn update_episode(&self, episode_id: &str, update: EpisodeUpdate) -> AppResult<Episode>;
    /// Applies `writes` in order and returns one result per write: what
    /// `create_episode` or `update_episode` would have returned for that
    /// write, issued on its own after the ones before it. A write that fails
    /// neither stops nor undoes the others. This default issues them one at a
    /// time; a store groups them into a few transactions.
    async fn apply_episode_writes(&self, writes: Vec<EpisodeWrite>) -> Vec<AppResult<Episode>> {
        let mut results = Vec::with_capacity(writes.len());
        for write in writes {
            results.push(match write {
                EpisodeWrite::Create(episode) => self.create_episode(episode).await,
                EpisodeWrite::Update { episode_id, update } => {
                    self.update_episode(&episode_id, update).await
                }
            });
        }
        results
    }
    async fn set_episodes_monitored(
        &self,
        episode_ids: &[String],
        monitored: bool,
    ) -> AppResult<()>;
    async fn delete_episode(&self, episode_id: &str) -> AppResult<()>;
    async fn update_episode_image_urls(
        &self,
        _updates: &[EpisodeImageUrlUpdate],
    ) -> AppResult<u64> {
        Ok(0)
    }
    /// The poster addresses of the titles' seasons; a season without one is
    /// absent. Reads only the ids and the address.
    async fn list_collection_poster_urls(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<CollectionPosterUrl>> {
        Ok(Vec::new())
    }
    /// Stores the seasons' poster addresses in one transaction and returns
    /// how many rows changed.
    async fn update_collection_poster_urls(
        &self,
        _updates: &[CollectionPosterUrlUpdate],
    ) -> AppResult<u64> {
        Ok(0)
    }
    async fn delete_episodes_for_title(&self, title_id: &str) -> AppResult<()>;
    async fn find_episode_by_title_and_numbers(
        &self,
        title_id: &str,
        season_number: &str,
        episode_number: &str,
    ) -> AppResult<Option<Episode>>;
    /// The episode carrying `absolute_number` on the title's own absolute
    /// scale (see [`scryer_domain::AbsoluteScale`]).
    async fn find_episode_by_title_and_absolute_number(
        &self,
        title_id: &str,
        absolute_number: &str,
    ) -> AppResult<Option<Episode>>;
    /// The absolute scale the title's catalog is matched on, answered without
    /// loading the catalog: [`scryer_domain::AbsoluteScale::for_catalog`]'s rule.
    async fn absolute_scale_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<scryer_domain::AbsoluteScale>;
    async fn list_primary_collection_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PrimaryCollectionSummary>>;
    /// Episodes of non-movie titles in `library_ids` whose air date falls
    /// between the two dates, both inclusive, in air-date order. An empty
    /// `library_ids` matches nothing. `filter` narrows the episodes by their
    /// title's catalog conditions, their kind and their own title.
    async fn list_episodes_in_date_range(
        &self,
        start_date: &str,
        end_date: &str,
        library_ids: &[String],
        filter: &crate::CalendarFilter,
    ) -> AppResult<Vec<CalendarEpisode>>;
    async fn replace_anibridge_scoped_external_ids_for_title(
        &self,
        title_id: &str,
        collection_ids: Vec<ScopedExternalId>,
        episode_ids: Vec<ScopedExternalId>,
    ) -> AppResult<()>;
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn initial_authentication_state(
        &self,
    ) -> AppResult<Option<crate::initial_auth::SetupState>> {
        Ok(None)
    }
    async fn complete_initial_authentication(&self, _user: User) -> AppResult<User> {
        Err(AppError::Repository(
            "initial authentication persistence is not configured".into(),
        ))
    }
    async fn prepare_initial_authentication_recovery(&self, _id: &str) -> AppResult<Option<User>> {
        Ok(None)
    }
    async fn get_by_username(&self, username: &str) -> AppResult<Option<User>>;
    /// The account's creation and last sign-in times, read by primary key.
    /// `None` when no account has the id. A store that keeps neither column
    /// reports both as unstored.
    async fn account_timestamps(
        &self,
        _user_id: &str,
    ) -> AppResult<Option<crate::types::UserAccountTimestamps>> {
        Ok(Some(crate::types::UserAccountTimestamps::default()))
    }
    /// Stamps the account's last sign-in time. Called once when an
    /// interactive sign-in establishes a full session; never for an
    /// authenticated request, a session re-issue or API-key use. A store that
    /// keeps no such column records nothing.
    async fn record_sign_in(
        &self,
        _user_id: &str,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn get_login_snapshot_by_username(
        &self,
        username: &str,
    ) -> AppResult<Option<crate::types::UserLoginSnapshot>> {
        let Some(user) = self.get_by_username(username).await? else {
            return Ok(None);
        };
        let auth_session_version = self.auth_session_version(&user.id).await?;
        Ok(Some(crate::types::UserLoginSnapshot {
            user,
            auth_session_version,
        }))
    }
    /// Create the account and its own permission set in one write.
    async fn create(
        &self,
        user: User,
        permissions: scryer_domain::PermissionSet,
    ) -> AppResult<User>;
    async fn bootstrap_seed_is_uninitialized(&self, _id: &str) -> AppResult<bool> {
        Ok(false)
    }
    async fn create_bootstrap_admin(
        &self,
        _user: User,
        _permissions: scryer_domain::PermissionSet,
        _initialize_seed: bool,
    ) -> AppResult<User> {
        Err(AppError::Repository(
            "atomic administrator bootstrap is not configured".into(),
        ))
    }
    async fn list_all(&self) -> AppResult<Vec<User>>;
    /// The username of every user.
    async fn list_usernames(&self) -> AppResult<Vec<String>> {
        Ok(self
            .list_all()
            .await?
            .into_iter()
            .map(|user| user.username)
            .collect())
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<User>>;
    async fn auth_session_version(&self, user_id: &str) -> AppResult<Option<String>>;
    async fn rotate_auth_session_version(
        &self,
        _user_id: &str,
        _auth_session_version: &str,
    ) -> AppResult<User> {
        Err(AppError::Repository(
            "authentication-session rotation is not configured".into(),
        ))
    }
    async fn reset_authentication_factors_and_invalidate_sessions(
        &self,
        _user_id: &str,
        _auth_session_version: &str,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "authentication-factor recovery is not configured".into(),
        ))
    }
    async fn update_password_and_invalidate_sessions(
        &self,
        id: &str,
        password_hash: String,
        password_change_required: bool,
        auth_session_version: &str,
    ) -> AppResult<User>;
    async fn update_own_password_and_invalidate_sessions(
        &self,
        id: &str,
        password_hash: String,
        password_change_required: bool,
        auth_session_version: &str,
        expected_password_hash: Option<&str>,
    ) -> AppResult<User>;
    async fn complete_required_password_change(
        &self,
        _id: &str,
        _password_hash: String,
        _expected_auth_session_version: &Option<String>,
        _auth_session_version: &str,
    ) -> AppResult<User> {
        Err(AppError::Repository(
            "temporary-password replacement is not configured".into(),
        ))
    }
    async fn update_login_status_and_rotate_session(
        &self,
        id: &str,
        status: scryer_domain::UserLoginStatus,
        auth_session_version: &str,
    ) -> AppResult<User>;
    async fn delete(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait UserUiSettingsRepository: Send + Sync {
    async fn get_by_user_id(&self, user_id: &str) -> AppResult<Option<UiSettings>>;
    async fn upsert(&self, user_id: &str, settings: UiSettingsUpdate) -> AppResult<UiSettings>;
    async fn set_catalog_view(
        &self,
        user_id: &str,
        update: UiCatalogViewUpdate,
    ) -> AppResult<UiSettings>;
    /// Replaces the user's dashboard layout for the layout's breakpoint.
    async fn set_dashboard_layout(
        &self,
        user_id: &str,
        layout: UiDashboardLayout,
    ) -> AppResult<UiSettings>;
    /// Deletes the user's dashboard layout for one breakpoint, or for every
    /// breakpoint when `breakpoint` is `None`. Returns `None` when the user has
    /// no saved settings.
    async fn reset_dashboard_layouts(
        &self,
        user_id: &str,
        breakpoint: Option<UiDashboardBreakpoint>,
    ) -> AppResult<Option<UiSettings>>;
    /// Records the outcome of each named tour in one write. A tour already
    /// recorded keeps its first outcome.
    async fn record_tours(
        &self,
        user_id: &str,
        tour_ids: &[String],
        outcome: UiTourOutcome,
    ) -> AppResult<UiSettings>;
    /// The user's saved filters, by name: those saved on one scope, or all of
    /// them when `scope` is `None`.
    async fn list_saved_filters(
        &self,
        user_id: &str,
        scope: Option<SavedFilterScope>,
    ) -> AppResult<Vec<SavedFilter>>;
    /// How many saved filters the user holds in one scope.
    async fn count_saved_filters(&self, user_id: &str, scope: SavedFilterScope)
    -> AppResult<usize>;
    /// Stores a new saved filter. A default draft becomes the default of its
    /// scope in the same write, replacing the one before.
    async fn create_saved_filter(
        &self,
        user_id: &str,
        draft: SavedFilterDraft,
    ) -> AppResult<SavedFilter>;
    /// Changes one of the user's saved filters; `None` when the user has no
    /// filter with that id.
    async fn update_saved_filter(
        &self,
        user_id: &str,
        id: &str,
        update: SavedFilterUpdate,
    ) -> AppResult<Option<SavedFilter>>;
    /// Removes one of the user's saved filters; `false` when there was none.
    async fn delete_saved_filter(&self, user_id: &str, id: &str) -> AppResult<bool>;
    /// Makes one of the user's saved filters, saved on any scope, the default
    /// of `scope`, or clears that default when `id` is `None`. `false` when
    /// `id` names no filter of the user's.
    async fn set_default_saved_filter(
        &self,
        user_id: &str,
        scope: SavedFilterScope,
        id: Option<&str>,
    ) -> AppResult<bool>;
}

#[async_trait]
pub trait OAuthRepository: Send + Sync {
    /// Records a newly paired device.
    async fn create_paired_device(
        &self,
        record: crate::identity::paired_devices::PairedDeviceRecord,
    ) -> AppResult<crate::identity::paired_devices::PairedDeviceRecord>;
    /// Whether the device is still paired. One primary-key probe.
    async fn paired_device_exists(&self, id: &str) -> AppResult<bool>;
    async fn count_paired_devices(&self) -> AppResult<u64>;
    /// Paired devices, newest first, at most `limit`.
    async fn list_paired_devices(
        &self,
        limit: u64,
    ) -> AppResult<Vec<crate::identity::paired_devices::PairedDeviceRecord>>;
    /// Removes a device and answers whose it was; `None` when there was none.
    async fn delete_paired_device(&self, id: &str) -> AppResult<Option<String>>;
    async fn create_api_key(&self, record: ApiKeyRecord) -> AppResult<ApiKeyRecord>;
    async fn get_api_key_by_lookup_id(&self, lookup_id: &str) -> AppResult<Option<ApiKeyRecord>>;
    async fn list_api_keys(&self, user_id: &str) -> AppResult<Vec<ApiKeyRecord>>;
    async fn list_environment_api_keys(&self) -> AppResult<Vec<ApiKeyRecord>>;
    async fn upsert_environment_api_key(&self, record: ApiKeyRecord) -> AppResult<ApiKeyRecord>;
    async fn revoke_api_key(
        &self,
        id: &str,
        user_id: &str,
        revoked_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool>;
    async fn touch_api_key_last_used(
        &self,
        id: &str,
        used_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool>;
    /// Give one of the user's own unrevoked, user-made keys this access and
    /// MCP choice, with its set written by the same code as every other
    /// permission set. `None` when the user has no such key.
    async fn set_api_key_access(
        &self,
        id: &str,
        user_id: &str,
        access: ApiKeyAccess,
        mcp_access: bool,
    ) -> AppResult<Option<ApiKeyRecord>>;
    async fn create_client_registration(
        &self,
        record: OAuthClientRegistrationRecord,
    ) -> AppResult<OAuthClientRegistrationRecord>;
    async fn get_client_registration(
        &self,
        client_id: &str,
    ) -> AppResult<Option<OAuthClientRegistrationRecord>>;
    async fn list_client_registrations(&self) -> AppResult<Vec<OAuthClientRegistrationRecord>>;
    async fn update_client_registration(
        &self,
        record: OAuthClientRegistrationRecord,
        revoked_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Option<OAuthClientRegistrationRecord>>;
    async fn delete_client_registration(
        &self,
        client_id: &str,
        revoked_at: chrono::DateTime<chrono::Utc>,
        revoke_reason: &str,
    ) -> AppResult<bool>;
    async fn is_refresh_grant_active(&self, grant_id: &str, client_id: &str) -> AppResult<bool>;
    async fn create_authorization_code(
        &self,
        record: OAuthAuthorizationCodeRecord,
    ) -> AppResult<OAuthAuthorizationCodeRecord>;
    async fn get_authorization_code(
        &self,
        id: &str,
    ) -> AppResult<Option<OAuthAuthorizationCodeRecord>>;
    async fn consume_authorization_code(
        &self,
        id: &str,
        consumed_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool>;
    async fn consume_authorization_code_and_create_refresh_grant(
        &self,
        code: OAuthAuthorizationCodeRecord,
        consumed_at: chrono::DateTime<chrono::Utc>,
        grant: OAuthRefreshGrantRecord,
        token: OAuthRefreshTokenRecord,
        require_active_client_registration: bool,
    ) -> AppResult<Option<OAuthRefreshGrantRecord>>;
    async fn create_refresh_grant(
        &self,
        grant: OAuthRefreshGrantRecord,
        token: OAuthRefreshTokenRecord,
        require_active_client_registration: bool,
    ) -> AppResult<OAuthRefreshGrantRecord>;
    async fn get_refresh_token(
        &self,
        id: &str,
    ) -> AppResult<Option<(OAuthRefreshTokenRecord, OAuthRefreshGrantRecord)>>;
    async fn get_refresh_grant(&self, id: &str) -> AppResult<Option<OAuthRefreshGrantRecord>>;
    async fn rotate_refresh_token(
        &self,
        token_id: &str,
        consumed_at: chrono::DateTime<chrono::Utc>,
        next_token: OAuthRefreshTokenRecord,
    ) -> AppResult<OAuthRefreshRotationOutcome>;
    async fn revoke_refresh_grant(
        &self,
        grant_id: &str,
        user_id: &str,
        revoked_at: chrono::DateTime<chrono::Utc>,
        reason: &str,
    ) -> AppResult<bool>;
    async fn revoke_refresh_family(
        &self,
        family_id: &str,
        revoked_at: chrono::DateTime<chrono::Utc>,
        reason: &str,
    ) -> AppResult<u64>;
    async fn revoke_user_refresh_grants(
        &self,
        user_id: &str,
        revoked_at: chrono::DateTime<chrono::Utc>,
        reason: &str,
    ) -> AppResult<u64>;
    async fn revoke_authless_refresh_grants(
        &self,
        revoked_at: chrono::DateTime<chrono::Utc>,
        reason: &str,
    ) -> AppResult<u64>;
    async fn touch_refresh_grant_last_used(
        &self,
        grant_id: &str,
        client_id: &str,
        used_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool>;
    async fn list_connected_apps(&self, user_id: &str) -> AppResult<Vec<OAuthConnectedAppRecord>>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedExternalIdentity {
    pub provider: scryer_domain::ExternalAccountProvider,
    pub connection_id: String,
    pub external_user_id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    /// Whether the remote account has a password configured, when the provider
    /// reports it. `None` means the provider does not expose the fact (Plex
    /// verifies through a PIN exchange, not a password), so callers must not
    /// treat unknown as "no password".
    pub remote_password_configured: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlexServerDiscovery {
    pub id: String,
    pub name: String,
}

#[async_trait]
pub trait UserExternalAccountRepository: Send + Sync {
    async fn create(
        &self,
        account: scryer_domain::UserExternalAccount,
    ) -> AppResult<scryer_domain::UserExternalAccount>;
    /// Atomically claims an external provider identity or returns its current
    /// owner. Implementations must use the provider-identity uniqueness
    /// constraint as the arbitration point rather than a caller-side lookup.
    async fn create_or_get_by_provider_identity(
        &self,
        account: scryer_domain::UserExternalAccount,
    ) -> AppResult<scryer_domain::UserExternalAccount>;
    async fn list_by_user_id(
        &self,
        user_id: &str,
    ) -> AppResult<Vec<scryer_domain::UserExternalAccount>>;
    /// [`Self::list_by_user_id`] for each user in `user_ids` order, the
    /// results concatenated. SQL stores override this with one read.
    async fn list_by_user_ids(
        &self,
        user_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::UserExternalAccount>> {
        let mut accounts = Vec::new();
        for user_id in user_ids {
            accounts.extend(self.list_by_user_id(user_id).await?);
        }
        Ok(accounts)
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::UserExternalAccount>>;
    async fn get_by_provider_identity(
        &self,
        provider: scryer_domain::ExternalAccountProvider,
        connection_id: &str,
        external_user_id: &str,
    ) -> AppResult<Option<scryer_domain::UserExternalAccount>>;
    async fn get_pending_claim_by_provider_username(
        &self,
        provider: scryer_domain::ExternalAccountProvider,
        connection_id: &str,
        username: &str,
    ) -> AppResult<Option<scryer_domain::UserExternalAccount>>;
    /// Every verified link on one connection: the participant set for
    /// media-server signal sync.
    ///
    /// "Verified" is all three of active status, a recorded `verified_at`, and
    /// a non-empty `external_user_id` — a pending or disabled link, or one
    /// without a provider user id, cannot be read on the provider's behalf and
    /// must not silently become a participant.
    async fn list_verified_by_connection(
        &self,
        provider: scryer_domain::ExternalAccountProvider,
        connection_id: &str,
    ) -> AppResult<Vec<scryer_domain::UserExternalAccount>>;
    /// Every user linked to one connection, whatever the link's status: an
    /// invitation nobody claimed yet counts, since signing in claims it.
    async fn list_user_ids_by_connection(
        &self,
        provider: scryer_domain::ExternalAccountProvider,
        connection_id: &str,
    ) -> AppResult<Vec<String>>;
    async fn update(
        &self,
        account: scryer_domain::UserExternalAccount,
    ) -> AppResult<scryer_domain::UserExternalAccount>;
    async fn create_auto_added_user_with_account(
        &self,
        user: scryer_domain::User,
        permissions: scryer_domain::PermissionSet,
        account: scryer_domain::UserExternalAccount,
    ) -> AppResult<(scryer_domain::User, scryer_domain::UserExternalAccount)>;
    async fn delete(&self, id: &str) -> AppResult<()>;
    /// The single sign-on link for this issuer and subject at the provider.
    /// A store that keeps no issuer matches on the provider and subject.
    async fn get_by_oidc_identity(
        &self,
        provider_id: &str,
        _issuer: &str,
        subject: &str,
    ) -> AppResult<Option<scryer_domain::UserExternalAccount>> {
        self.get_by_provider_identity(
            scryer_domain::ExternalAccountProvider::Oidc,
            provider_id,
            subject,
        )
        .await
    }
    /// [`Self::create_or_get_by_provider_identity`] for a single sign-on
    /// link, recording the issuer it belongs to.
    async fn create_or_get_by_oidc_identity(
        &self,
        account: scryer_domain::UserExternalAccount,
        _issuer: &str,
    ) -> AppResult<scryer_domain::UserExternalAccount> {
        self.create_or_get_by_provider_identity(account).await
    }
    /// [`Self::create_auto_added_user_with_account`] for a single sign-on
    /// link, recording the issuer it belongs to.
    async fn create_auto_added_user_with_oidc_identity(
        &self,
        user: scryer_domain::User,
        permissions: scryer_domain::PermissionSet,
        account: scryer_domain::UserExternalAccount,
        _issuer: &str,
    ) -> AppResult<(scryer_domain::User, scryer_domain::UserExternalAccount)> {
        self.create_auto_added_user_with_account(user, permissions, account)
            .await
    }
}

#[async_trait]
pub trait MediaServerConnectionRepository: Send + Sync {
    async fn list(
        &self,
        provider: Option<scryer_domain::MediaServerProvider>,
    ) -> AppResult<Vec<scryer_domain::MediaServerConnection>>;
    async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::MediaServerConnection>>;
    async fn create(
        &self,
        connection: scryer_domain::MediaServerConnection,
    ) -> AppResult<scryer_domain::MediaServerConnection>;
    async fn update(
        &self,
        connection: scryer_domain::MediaServerConnection,
    ) -> AppResult<scryer_domain::MediaServerConnection>;
    /// Mappings for provider items, as `(connection id, provider item id)`
    /// pairs: the reverse of [`Self::list_playback_items_for_entities`], used
    /// to place a live session on a Scryer title. A pair with no mapping is
    /// absent. The default knows no mapping, which leaves a session to the
    /// other evidence and, failing that, unattributed.
    async fn list_playback_items_for_provider_items(
        &self,
        _provider_items: &[(String, String)],
    ) -> AppResult<Vec<scryer_domain::MediaServerPlaybackItem>> {
        Ok(Vec::new())
    }
    /// Every connection's mappings for `(kind, id)` pairs, in one batched
    /// read however many pairs there are.
    async fn list_playback_items_for_entities(
        &self,
        entities: &[(scryer_domain::MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<Vec<scryer_domain::MediaServerPlaybackItem>>;
    /// [`Self::list_playback_items_for_entities`], narrowed to one connection
    /// when `connection_id` is given.
    async fn list_playback_items_for_entities_on_connection(
        &self,
        connection_id: Option<&str>,
        entities: &[(scryer_domain::MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<Vec<scryer_domain::MediaServerPlaybackItem>> {
        let mut items = self.list_playback_items_for_entities(entities).await?;
        if let Some(connection_id) = connection_id {
            items.retain(|item| item.connection_id == connection_id);
        }
        Ok(items)
    }
    async fn upsert_playback_items_for_connection(
        &self,
        _connection_id: &str,
        _items: Vec<scryer_domain::MediaServerPlaybackItem>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "incremental media server playback mapping updates are not configured".into(),
        ))
    }
    /// Atomically replace every discovered playback mapping for one connection.
    ///
    /// Callers use this after a successful full catalog scan so stale provider
    /// item IDs are removed without exposing a partially scanned catalog.
    async fn replace_playback_items_for_connection(
        &self,
        connection_id: &str,
        items: Vec<scryer_domain::MediaServerPlaybackItem>,
    ) -> AppResult<()>;
    async fn compare_and_set_emby_base_url(
        &self,
        _connection_id: &str,
        _expected_base_url: &str,
        _expected_server_id: &str,
        _new_base_url: &str,
    ) -> AppResult<bool> {
        Ok(false)
    }
    async fn delete(&self, id: &str) -> AppResult<()>;
    async fn has_external_accounts(&self, id: &str) -> AppResult<bool>;
    async fn has_notification_channels(&self, id: &str) -> AppResult<bool>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JellyfinServerUser {
    pub id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbyServerIdentity {
    pub api_base_url: String,
    pub server_id: String,
    pub server_name: String,
    pub version: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct EmbyApiKeyExchange {
    pub api_key: String,
    pub server_identity: EmbyServerIdentity,
    pub created_new_key: bool,
    pub cleanup: Option<EmbyApiKeyExchangeCleanup>,
}

impl std::fmt::Debug for EmbyApiKeyExchange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EmbyApiKeyExchange")
            .field("api_key", &"[REDACTED]")
            .field("server_identity", &self.server_identity)
            .field("created_new_key", &self.created_new_key)
            .field("cleanup", &self.cleanup.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct EmbyApiKeyExchangeCleanup {
    api_base_url: String,
    local_user_id: String,
    session_access_token: String,
    created_api_key: Option<String>,
}

impl EmbyApiKeyExchangeCleanup {
    pub fn new(
        api_base_url: String,
        local_user_id: String,
        session_access_token: String,
        created_api_key: Option<String>,
    ) -> Self {
        Self {
            api_base_url,
            local_user_id,
            session_access_token,
            created_api_key,
        }
    }

    pub fn api_base_url(&self) -> &str {
        &self.api_base_url
    }

    pub fn local_user_id(&self) -> &str {
        &self.local_user_id
    }

    pub fn session_access_token(&self) -> &str {
        &self.session_access_token
    }

    pub fn created_api_key(&self) -> Option<&str> {
        self.created_api_key.as_deref()
    }
}

impl std::fmt::Debug for EmbyApiKeyExchangeCleanup {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EmbyApiKeyExchangeCleanup")
            .field("api_base_url", &self.api_base_url)
            .field("local_user_id", &"[REDACTED]")
            .field("session_access_token", &"[REDACTED]")
            .field(
                "created_api_key",
                &self.created_api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbyConnectIdentityVerification {
    pub identity: VerifiedExternalIdentity,
    pub resolved_api_base_url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbyConnectAddressStatus {
    Reachable,
    Unreachable,
    InvalidUrl,
    ServerIdMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbyConnectUserType {
    LinkedUser,
    Guest,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbyConnectServer {
    pub server_id: String,
    pub name: String,
    pub user_type: EmbyConnectUserType,
    pub local_address: Option<String>,
    pub remote_address: Option<String>,
    pub local_api_base_url: Option<String>,
    pub remote_api_base_url: Option<String>,
    pub local_status: EmbyConnectAddressStatus,
    pub remote_status: EmbyConnectAddressStatus,
    pub suggested_base_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbyServerUser {
    pub id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbyAvatar {
    pub content_type: String,
    pub bytes: Vec<u8>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlexServerUser {
    pub id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaServerUser {
    pub id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

impl From<JellyfinServerUser> for MediaServerUser {
    fn from(user: JellyfinServerUser) -> Self {
        Self {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
        }
    }
}

impl From<PlexServerUser> for MediaServerUser {
    fn from(user: PlexServerUser) -> Self {
        Self {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
        }
    }
}

impl From<EmbyServerUser> for MediaServerUser {
    fn from(user: EmbyServerUser) -> Self {
        Self {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaServerUserGroupStatus {
    Ready,
    MissingCredentials,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaServerUserGroup {
    pub connection_id: String,
    pub connection_name: String,
    pub provider: scryer_domain::ExternalAccountProvider,
    pub status: MediaServerUserGroupStatus,
    pub error_message: Option<String>,
    pub users: Vec<MediaServerUser>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaServerCatalogItemKind {
    Movie,
    Series,
    Episode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaServerCatalogItem {
    pub kind: MediaServerCatalogItemKind,
    pub provider_item_id: String,
    pub external_ids: Vec<scryer_domain::ExternalId>,
    pub series_provider_item_id: Option<String>,
    /// The provider's season item that holds an episode, when the payload
    /// names one.
    pub season_provider_item_id: Option<String>,
    pub season_number: Option<i32>,
    pub episode_number: Option<i32>,
    pub episode_number_end: Option<i32>,
    /// Names, without folders, of the files a movie item plays, when the
    /// payload lists them.
    pub file_names: Vec<String>,
}

#[async_trait]
pub trait ExternalIdentityVerifier: Send + Sync {
    /// List visible provider items for exact playback-link matching.
    async fn scan_media_server_catalog(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
    ) -> AppResult<Vec<MediaServerCatalogItem>> {
        Err(AppError::Repository(
            "media server catalog scanning is not configured".into(),
        ))
    }

    /// List recently added or changed provider items without clearing stale mappings.
    async fn scan_media_server_catalog_incremental(
        &self,
        connection: &scryer_domain::MediaServerConnection,
    ) -> AppResult<Vec<MediaServerCatalogItem>> {
        self.scan_media_server_catalog(connection).await
    }

    /// Ask one connected media server to re-read specific folders (FR-088).
    ///
    /// `paths` are already expressed in the *server's* filesystem namespace —
    /// the caller applies the connection's path mappings before getting here,
    /// because only the caller knows which side of the mapping it holds.
    ///
    /// This is deliberately a targeted refresh and never a full library scan: a
    /// completed location operation knows exactly which folders changed, and a
    /// whole-library scan on every move is the behaviour FR-088 exists to
    /// avoid. Implementations that cannot express "just this folder" for a
    /// provider skip that path rather than widening it.
    async fn refresh_media_server_paths(
        &self,
        _connection: &scryer_domain::MediaServerConnection,
        _paths: &[String],
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "media server targeted refresh is not configured".into(),
        ))
    }

    async fn verify_plex(
        &self,
        connection_id: &str,
        machine_id: Option<&str>,
        plex_auth_token: &str,
    ) -> AppResult<VerifiedExternalIdentity>;

    async fn discover_plex_servers(
        &self,
        plex_auth_token: &str,
    ) -> AppResult<Vec<PlexServerDiscovery>>;

    async fn verify_jellyfin(
        &self,
        connection_id: &str,
        base_url: &str,
        username: &str,
        password: &str,
    ) -> AppResult<VerifiedExternalIdentity>;

    async fn test_jellyfin_connection(&self, base_url: &str) -> AppResult<()>;
    /// The server identity a Silo server reports at its native API address
    /// (`GET /api/v2/system/info`, then `/api/v2/system/identity`), or `None`
    /// when the address does not answer as Silo's v2 API.
    async fn detect_silo_server(&self, _silo_api_url: &str) -> AppResult<Option<String>> {
        Ok(None)
    }
    async fn test_jellyfin_api_key(&self, base_url: &str, api_key: &str) -> AppResult<()>;
    async fn exchange_jellyfin_admin_api_key(
        &self,
        connection_id: &str,
        base_url: &str,
        username: &str,
        password: &str,
    ) -> AppResult<String>;
    async fn list_jellyfin_users(
        &self,
        base_url: &str,
        api_key: &str,
        search: Option<&str>,
    ) -> AppResult<Vec<JellyfinServerUser>>;
    /// Verify one canonical Jellyfin user ID with the stored administrative
    /// API key. Implementations must not follow redirects or expose the key.
    async fn verify_jellyfin_user_with_api_key(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _api_key: &str,
        _canonical_user_id: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        Err(AppError::Repository(
            "Jellyfin API-key identity verification is not configured".into(),
        ))
    }
    async fn resolve_emby_api_base(
        &self,
        _connection_id: &str,
        _base_url: &str,
    ) -> AppResult<EmbyServerIdentity> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn test_emby_api_key(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _api_key: &str,
        _expected_server_id: Option<&str>,
    ) -> AppResult<EmbyServerIdentity> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn exchange_emby_local_admin_api_key(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _username: &str,
        _password: &str,
    ) -> AppResult<EmbyApiKeyExchange> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn discover_emby_connect_servers(
        &self,
        _username_or_email: &str,
        _password: &str,
    ) -> AppResult<Vec<EmbyConnectServer>> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn exchange_emby_connect_admin_api_key(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _server_id: &str,
        _username_or_email: &str,
        _password: &str,
    ) -> AppResult<EmbyApiKeyExchange> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn finish_emby_api_key_exchange(
        &self,
        _connection_id: &str,
        _cleanup: EmbyApiKeyExchangeCleanup,
        _compensate_created_key: bool,
    ) {
    }
    async fn verify_emby_local_identity(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _expected_server_id: &str,
        _username: &str,
        _password: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn verify_emby_connect_identity(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _expected_server_id: &str,
        _username_or_email: &str,
        _password: &str,
    ) -> AppResult<EmbyConnectIdentityVerification> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn test_emby_connect_identity(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _expected_server_id: &str,
        _username_or_email: &str,
        _password: &str,
    ) -> AppResult<EmbyConnectIdentityVerification> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn list_emby_users(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _api_key: &str,
        _search: Option<&str>,
    ) -> AppResult<Vec<EmbyServerUser>> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn fetch_emby_user_avatar(
        &self,
        _connection_id: &str,
        _base_url: &str,
        _api_key: &str,
        _user_id: &str,
        _image_tag: &str,
    ) -> AppResult<Option<EmbyAvatar>> {
        Err(AppError::Repository(
            "Emby integration is not configured".into(),
        ))
    }
    async fn list_plex_users(
        &self,
        plex_auth_token: &str,
        search: Option<&str>,
    ) -> AppResult<Vec<PlexServerUser>>;
}

#[async_trait]
pub trait WebauthnRepository: Send + Sync {
    async fn list_credentials_for_user(
        &self,
        user_id: &str,
    ) -> AppResult<Vec<WebauthnCredentialRecord>>;
    /// [`Self::list_credentials_for_user`] for several users at once.
    async fn list_credentials_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<Vec<WebauthnCredentialRecord>> {
        let mut credentials = Vec::new();
        for user_id in user_ids {
            credentials.extend(self.list_credentials_for_user(user_id).await?);
        }
        Ok(credentials)
    }
    /// Counts users with passkeys in one query, for settings that warn before
    /// a change would stop those passkeys from working.
    async fn passkey_enrollment_counts(&self) -> AppResult<crate::PasskeyEnrollmentCounts> {
        Err(AppError::Repository(
            "passkey enrollment counts are not configured".into(),
        ))
    }
    async fn get_credential_by_id_for_user(
        &self,
        credential_record_id: &str,
        user_id: &str,
    ) -> AppResult<Option<WebauthnCredentialRecord>>;
    async fn get_credential_by_credential_id(
        &self,
        credential_id: &str,
    ) -> AppResult<Option<WebauthnCredentialRecord>>;
    async fn create_credential(
        &self,
        credential: WebauthnCredentialRecord,
    ) -> AppResult<WebauthnCredentialRecord>;
    /// Installs a passkey only while the observed authentication session remains
    /// current and, for [`FactorEnrollment::FirstOnly`], the account has no
    /// factor of either kind.
    async fn create_credential_for_current_session(
        &self,
        _credential: WebauthnCredentialRecord,
        _expected_auth_session_version: Option<&str>,
        _enrollment: FactorEnrollment,
    ) -> AppResult<WebauthnCredentialRecord> {
        Err(AppError::Repository(
            "atomic passkey creation for the current session is not configured".into(),
        ))
    }
    async fn update_credential(
        &self,
        credential: WebauthnCredentialRecord,
    ) -> AppResult<WebauthnCredentialRecord>;
    async fn update_credential_if_current(
        &self,
        credential: WebauthnCredentialRecord,
        expected_credential_json: &str,
    ) -> AppResult<Option<WebauthnCredentialRecord>>;
    async fn delete_credential_for_user(
        &self,
        credential_record_id: &str,
        user_id: &str,
    ) -> AppResult<()>;
    /// Deletes a passkey only when another sign-in route and the current session remain valid.
    async fn delete_credential_preserving_login_route_for_current_session(
        &self,
        _credential_record_id: &str,
        _user_id: &str,
        _expected_auth_session_version: Option<&str>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "atomic passkey deletion for the current session is not configured".into(),
        ))
    }
    async fn create_challenge(
        &self,
        challenge: WebauthnChallengeRecord,
    ) -> AppResult<WebauthnChallengeRecord>;
    async fn get_challenge(&self, id: &str) -> AppResult<Option<WebauthnChallengeRecord>>;
    async fn take_challenge(&self, id: &str) -> AppResult<Option<WebauthnChallengeRecord>>;
    async fn delete_challenge(&self, id: &str) -> AppResult<()>;
    async fn delete_expired_challenges(&self, now: &str) -> AppResult<u64>;
    async fn create_login_verification_challenge(
        &self,
        _challenge: LoginVerificationChallengeRecord,
        _expected_auth_session_version: &Option<String>,
    ) -> AppResult<LoginVerificationChallengeRecord> {
        Err(AppError::Repository(
            "login verification challenges are not configured".into(),
        ))
    }
    async fn get_login_verification_challenge(
        &self,
        _id: &str,
    ) -> AppResult<Option<LoginVerificationChallengeRecord>> {
        Ok(None)
    }
    async fn take_login_verification_challenge(
        &self,
        _id: &str,
    ) -> AppResult<Option<LoginVerificationChallengeRecord>> {
        Ok(None)
    }
    async fn delete_login_verification_challenges_for_user(
        &self,
        _user_id: &str,
    ) -> AppResult<u64> {
        Ok(0)
    }
    async fn delete_expired_login_verification_challenges(&self, _now: &str) -> AppResult<u64> {
        Ok(0)
    }
}

#[async_trait]
pub trait TotpRepository: Send + Sync {
    async fn get_credential_for_user(
        &self,
        user_id: &str,
    ) -> AppResult<Option<TotpCredentialRecord>>;
    /// [`Self::get_credential_for_user`] for several users at once.
    async fn list_credentials_for_users(
        &self,
        user_ids: &[String],
    ) -> AppResult<Vec<TotpCredentialRecord>> {
        let mut credentials = Vec::new();
        for user_id in user_ids {
            credentials.extend(self.get_credential_for_user(user_id).await?);
        }
        Ok(credentials)
    }
    async fn upsert_credential(
        &self,
        credential: TotpCredentialRecord,
    ) -> AppResult<TotpCredentialRecord>;
    async fn delete_credential_for_user(&self, user_id: &str) -> AppResult<()>;
    async fn create_enrollment_challenge(
        &self,
        challenge: TotpEnrollmentChallengeRecord,
    ) -> AppResult<TotpEnrollmentChallengeRecord>;
    async fn get_enrollment_challenge(
        &self,
        id: &str,
        user_id: &str,
    ) -> AppResult<Option<TotpEnrollmentChallengeRecord>>;
    async fn delete_enrollment_challenge(&self, id: &str, user_id: &str) -> AppResult<()>;
    async fn delete_enrollment_challenges_for_user(&self, user_id: &str) -> AppResult<u64>;
    async fn delete_expired_enrollment_challenges(&self, now: &str) -> AppResult<u64>;
    async fn reset_user_mfa_and_invalidate_sessions(
        &self,
        user_id: &str,
        auth_session_version: &str,
    ) -> AppResult<()>;
    /// Atomically installs a newly verified TOTP factor while the observed
    /// session remains current and, for [`FactorEnrollment::FirstOnly`], the
    /// account has no factor of either kind.
    async fn complete_enrollment_for_current_session(
        &self,
        _credential: TotpCredentialRecord,
        _challenge_id: &str,
        _recovery_codes: Vec<TotpRecoveryCodeRecord>,
        _expected_auth_session_version: Option<&str>,
        _enrollment: FactorEnrollment,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "atomic TOTP enrollment completion for the current session is not configured".into(),
        ))
    }
    /// Atomically removes a TOTP factor and its related secrets for the current session.
    async fn disable_for_current_session(
        &self,
        _user_id: &str,
        _expected_auth_session_version: Option<&str>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "atomic TOTP disablement for the current session is not configured".into(),
        ))
    }
    /// Atomically replaces recovery codes for the current session.
    async fn replace_recovery_codes_for_current_session(
        &self,
        _user_id: &str,
        _codes: Vec<TotpRecoveryCodeRecord>,
        _expected_auth_session_version: Option<&str>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "atomic recovery-code replacement for the current session is not configured".into(),
        ))
    }
    async fn replace_recovery_codes(
        &self,
        user_id: &str,
        codes: Vec<TotpRecoveryCodeRecord>,
    ) -> AppResult<()>;
    async fn list_recovery_codes_for_user(
        &self,
        user_id: &str,
    ) -> AppResult<Vec<TotpRecoveryCodeRecord>>;
    async fn mark_recovery_code_used(
        &self,
        id: &str,
        user_id: &str,
        used_at: &str,
    ) -> AppResult<()>;
    /// Atomically reserves one verification attempt for the credential's rolling window.
    async fn reserve_totp_attempt(
        &self,
        user_id: &str,
        attempted_at: &str,
        window_started_after: &str,
        limit: i32,
    ) -> AppResult<bool> {
        let _ = (user_id, attempted_at, window_started_after, limit);
        Err(AppError::Repository(
            "atomic TOTP attempt reservations are not configured".into(),
        ))
    }
    /// Clears the rolling attempt reservation after a successful verification.
    async fn clear_totp_attempt_reservations(&self, user_id: &str) -> AppResult<()> {
        let _ = user_id;
        Err(AppError::Repository(
            "atomic TOTP attempt reservations are not configured".into(),
        ))
    }
    /// Atomically accepts one previously unused TOTP time step.
    async fn claim_totp_step(&self, user_id: &str, step: i64, used_at: &str) -> AppResult<bool> {
        let _ = (user_id, step, used_at);
        Err(AppError::Repository(
            "atomic TOTP step claims are not configured".into(),
        ))
    }
    async fn record_failed_attempt(&self, attempt: TotpFailedAttemptRecord) -> AppResult<()>;
    async fn count_failed_attempts_since(&self, user_id: &str, since: &str) -> AppResult<i64>;
    async fn clear_failed_attempts(&self, user_id: &str) -> AppResult<u64>;
}

/// A library-scan session the event log records as started and never ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnfinishedLibraryScanSession {
    pub session_id: String,
    pub library_id: Option<String>,
    pub facet: Option<scryer_domain::MediaFacet>,
    /// When the session's `library_scan_started` was recorded.
    pub started_at: chrono::DateTime<chrono::Utc>,
    /// The most recent event of any kind in the session's stream. This is what
    /// a staleness rule has to judge: a scan that is still working keeps
    /// writing progress, so a long gap means the process that owned it is gone.
    pub last_event_at: chrono::DateTime<chrono::Utc>,
}

/// Event types the fallback replay of
/// [`DomainEventRepository::list_unfinished_library_scan_sessions`] needs.
fn unfinished_library_scan_replay_event_types() -> Vec<DomainEventType> {
    vec![
        DomainEventType::LibraryScanStarted,
        DomainEventType::LibraryScanProgressed,
        DomainEventType::LibraryScanCompleted,
        DomainEventType::LibraryScanCanceled,
        DomainEventType::LibraryScanFailed,
    ]
}

const UNFINISHED_LIBRARY_SCAN_REPLAY_BATCH_LIMIT: usize = 500;

#[allow(clippy::too_many_arguments)]
#[async_trait]
pub trait DomainEventRepository: Send + Sync {
    async fn import_space_notification_delivered(
        &self,
        _event_id: &str,
        _target: &str,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "import space notification receipts are not configured".into(),
        ))
    }
    async fn mark_import_space_notification_delivered(
        &self,
        _event_id: &str,
        _target: &str,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "import space notification receipts are not configured".into(),
        ))
    }

    /// Count one failed delivery pass of a durable import space notification
    /// and return the total so far. Survives restarts, so the retry ceiling
    /// does too.
    async fn record_import_space_notification_attempt(&self, _event_id: &str) -> AppResult<i64> {
        Err(AppError::Repository(
            "import space notification attempts are not configured".into(),
        ))
    }

    /// Retire incident membership for durably ignored or removed sources without claiming recovery.
    async fn reconcile_import_space_incidents(&self) -> AppResult<()> {
        Err(AppError::Repository(
            "import space reconciliation is not configured".into(),
        ))
    }

    /// Persist an observed admission outcome and its notification intent atomically.
    async fn update_import_space_incident(
        &self,
        _update: scryer_domain::import_space::SpaceIncidentUpdate,
    ) -> AppResult<Vec<DomainEvent>> {
        Err(AppError::Repository(
            "import space incidents are not configured".into(),
        ))
    }

    /// A library-scoped, count-free page of import facts, newest sequence first.
    async fn recent_import_events(
        &self,
        _library_ids: &[String],
        _before_sequence: Option<i64>,
        _limit: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        Err(AppError::Repository(
            "recent import preview is not configured".into(),
        ))
    }

    async fn append(&self, event: NewDomainEvent) -> AppResult<DomainEvent>;
    /// Append by stable event ID, returning the original event on replay.
    async fn append_once(&self, _event: NewDomainEvent) -> AppResult<DomainEvent> {
        Err(AppError::Repository(
            "idempotent domain event append is not supported".into(),
        ))
    }
    async fn append_many(&self, events: Vec<NewDomainEvent>) -> AppResult<Vec<DomainEvent>>;
    async fn list(&self, filter: &DomainEventFilter) -> AppResult<Vec<DomainEvent>>;
    /// `title_scope` scopes the page to those catalog titles. `include_titleless`
    /// additionally admits rows that have no catalog title at all - an unlinked
    /// grab (FR-026) is recorded against the release and the indexer, so it can
    /// never be named by a title id, and a page scoped only by the caller's
    /// library authorization would otherwise drop it. It is ignored when
    /// `title_scope` is `None`, where nothing is excluded anyway.
    async fn list_title_history_page_events(
        &self,
        event_types: Option<&[TitleHistoryEventType]>,
        title_scope: Option<TitleHistoryTitleScope<'_>>,
        include_titleless: bool,
        download_id: Option<&str>,
        conditions: &crate::TitleHistoryConditions,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<DomainEvent>>;
    /// Aggregate dashboard activity counts for two adjacent time windows in one
    /// grouped SQL query. Events are restricted to titles in `library_ids`, the
    /// current window is `[current_start, current_end)`, and the previous window
    /// is `[previous_start, current_start)`. An empty `library_ids` counts nothing.
    async fn count_dashboard_activity_events(
        &self,
        library_ids: &[String],
        previous_start: chrono::DateTime<chrono::Utc>,
        current_start: chrono::DateTime<chrono::Utc>,
        current_end: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<DashboardActivityStats>;
    async fn list_after_sequence(
        &self,
        after_sequence: i64,
        limit: usize,
    ) -> AppResult<Vec<DomainEvent>>;
    /// Library-scan sessions that were started and never ended.
    ///
    /// The caller wants a count of scans still believed to be running, and the
    /// identity of any that have to be finished off. That is a question about
    /// `library_scan_started` rows and the absence of a terminal row for the
    /// same session — `library_scan_progressed` contributes nothing to it, and
    /// on a large library it is essentially all of the log (251,594 of 251,634
    /// library-scan rows on the 111k-title load-test instance).
    ///
    /// The default implementation is the honest, slow answer: page the whole
    /// projection in and replay it. Stores that can ask the question directly
    /// override it; the default exists so an in-memory or partial
    /// implementation is still correct, never so the real store can skip it.
    async fn list_unfinished_library_scan_sessions(
        &self,
    ) -> AppResult<Vec<UnfinishedLibraryScanSession>> {
        let mut events = Vec::new();
        let mut after_sequence = 0i64;
        loop {
            let batch = self
                .list(&DomainEventFilter {
                    after_sequence: Some(after_sequence),
                    event_types: Some(unfinished_library_scan_replay_event_types()),
                    limit: UNFINISHED_LIBRARY_SCAN_REPLAY_BATCH_LIMIT,
                    ..DomainEventFilter::default()
                })
                .await?;
            if batch.is_empty() {
                break;
            }
            after_sequence = batch
                .last()
                .map(|event| event.sequence)
                .unwrap_or(after_sequence);
            let count = batch.len();
            events.extend(batch);
            if count < UNFINISHED_LIBRARY_SCAN_REPLAY_BATCH_LIMIT {
                break;
            }
        }
        Ok(
            crate::events::event_views::replay_library_scan_state(&events)
                .into_values()
                .filter(|session| !session.status.is_terminal())
                .map(|session| UnfinishedLibraryScanSession {
                    session_id: session.session_id,
                    library_id: session.library_id,
                    facet: Some(session.facet),
                    started_at: session.started_at,
                    last_event_at: session.updated_at,
                })
                .collect(),
        )
    }
    async fn delete_for_title_ids(&self, title_ids: &[String]) -> AppResult<u32>;
    async fn get_subscriber_offset(&self, subscriber: &str) -> AppResult<i64>;
    async fn set_subscriber_offset(&self, subscriber: &str, sequence: i64) -> AppResult<()>;
    /// The highest persisted event sequence, or 0 when the log is empty. Live
    /// subscriptions start here so a new client never replays history.
    async fn latest_sequence(&self) -> AppResult<i64> {
        Ok(0)
    }
    /// Whether events become visible in sequence order: once an event is
    /// committed, every event with a lower sequence is committed or gone.
    /// True only where writes are serialized. Where concurrent transactions
    /// draw sequences, a lower one may still be in flight.
    fn sequences_commit_in_order(&self) -> bool {
        false
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerSystemBackoff {
    pub disabled_until: chrono::DateTime<chrono::Utc>,
    pub escalation_level: usize,
}

/// The download-client half of the provider status Sonarr keeps for both
/// families (`DownloadClientStatusService`), stored in `download_client_status`
/// (migration 0241).
///
/// Only failing clients have rows: [`Self::record_success`] deletes, so `list`
/// returns exactly the clients currently in a failure run and everything absent
/// is healthy. [`Self::record_failure`] owns the policy — it applies
/// [`DownloadClientBackoffStatus::after_failure`] to whatever is stored and
/// persists the result — so no caller has to know the ladder to record an outage.
///
/// The status type is aliased here only because `DownloadClientStatus` is
/// already taken in this crate by the client's live capability probe
/// (`contracts.rs`); it is the same `escalation_backoff::DownloadClientStatus`
/// every caller names.
#[async_trait]
pub trait DownloadClientStatusRepository: Send + Sync {
    async fn list(
        &self,
    ) -> AppResult<std::collections::HashMap<String, DownloadClientBackoffStatus>>;
    /// Record one failure and return the status the client is now in.
    async fn record_failure(
        &self,
        client_config_id: &str,
        now: DateTime<Utc>,
    ) -> AppResult<DownloadClientBackoffStatus>;
    /// Clear the failure run: the client answered.
    async fn record_success(&self, client_config_id: &str) -> AppResult<()>;
    /// Forget the client entirely, e.g. because its configuration was deleted.
    async fn clear(&self, client_config_id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait IndexerConfigRepository: Send + Sync {
    async fn list(&self, provider_type: Option<String>) -> AppResult<Vec<IndexerConfig>>;
    /// Whether any indexer is configured; stores answer without decrypting.
    async fn any_configured(&self) -> AppResult<bool> {
        Ok(!self.list(None).await?.is_empty())
    }
    /// Whether any indexer is enabled; stores answer without reading a config.
    async fn any_enabled(&self) -> AppResult<bool> {
        Ok(self
            .list(None)
            .await?
            .iter()
            .any(|config| config.is_enabled))
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<IndexerConfig>>;
    async fn create(&self, config: IndexerConfig) -> AppResult<IndexerConfig>;
    async fn touch_last_error(&self, id: &str) -> AppResult<()>;
    async fn record_last_error(
        &self,
        id: &str,
        _message: Option<String>,
        _code: Option<String>,
    ) -> AppResult<()> {
        self.touch_last_error(id).await
    }
    async fn clear_last_error(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }
    /// Apply a validation result only while its settings and observed health still match.
    async fn set_last_error_if_unchanged(
        &self,
        expected: &IndexerConfig,
        message: Option<String>,
        code: Option<String>,
    ) -> AppResult<bool> {
        let Some(current) = self.get_by_id(&expected.id).await? else {
            return Ok(false);
        };
        if current.updated_at != expected.updated_at
            || current.last_error_at != expected.last_error_at
            || current.last_error_message != expected.last_error_message
            || current.last_error_code != expected.last_error_code
            || current.last_health_status != expected.last_health_status
        {
            return Ok(false);
        }
        if message.is_some() {
            self.record_last_error(&expected.id, message, code).await?;
        } else {
            self.clear_last_error(&expected.id).await?;
        }
        Ok(true)
    }
    async fn list_system_backoffs(
        &self,
    ) -> AppResult<std::collections::HashMap<String, IndexerSystemBackoff>> {
        Ok(std::collections::HashMap::new())
    }
    async fn set_system_backoff(&self, _id: &str, _backoff: IndexerSystemBackoff) -> AppResult<()> {
        Ok(())
    }
    async fn clear_system_backoff(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }
    async fn update(&self, update: IndexerConfigUpdate) -> AppResult<IndexerConfig>;
    /// Reject an edit based on an older configuration revision.
    async fn update_if_unchanged(
        &self,
        update: IndexerConfigUpdate,
        expected_updated_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<IndexerConfig> {
        let current = self.get_by_id(&update.id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::PortReason::IndexerConfigurationNotFound,
                "indexer configuration",
            )
        })?;
        if current.updated_at != expected_updated_at {
            return Err(AppError::validation_refused(
                crate::PortReason::IndexerSettingsChangedDuringValidation,
                "Indexer settings changed during validation; reload and try again",
            ));
        }
        self.update(update).await
    }

    /// Publish caps only if the configuration and previous snapshot still match.
    async fn save_caps_if_unchanged(
        &self,
        _expected: &IndexerConfig,
        _snapshot: &str,
    ) -> AppResult<bool> {
        Ok(false)
    }

    async fn set_download_client_mapping(
        &self,
        indexer_id: &str,
        download_client_id: Option<String>,
    ) -> AppResult<IndexerConfig> {
        self.update(IndexerConfigUpdate {
            id: indexer_id.to_string(),
            download_client_id: Some(download_client_id),
            ..IndexerConfigUpdate::default()
        })
        .await
    }
    async fn set_seeding_profile_mapping(
        &self,
        indexer_id: &str,
        seeding_profile_id: Option<String>,
    ) -> AppResult<IndexerConfig> {
        self.update(IndexerConfigUpdate {
            id: indexer_id.to_string(),
            seeding_profile_id: Some(seeding_profile_id),
            ..IndexerConfigUpdate::default()
        })
        .await
    }
    async fn delete(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait ProxyConfigRepository: Send + Sync {
    async fn list(
        &self,
        provider_type: Option<scryer_domain::ProxyProviderType>,
    ) -> AppResult<Vec<scryer_domain::ProxyConfig>>;
    async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::ProxyConfig>>;
    /// Load editable values even when runtime validation blocks this proxy.
    async fn get_for_edit(&self, id: &str) -> AppResult<Option<scryer_domain::ProxyConfig>> {
        self.get_by_id(id).await
    }
    async fn create(
        &self,
        config: scryer_domain::ProxyConfig,
    ) -> AppResult<scryer_domain::ProxyConfig>;
    async fn update(
        &self,
        config: scryer_domain::ProxyConfig,
    ) -> AppResult<scryer_domain::ProxyConfig>;
    async fn delete(&self, id: &str) -> AppResult<()>;
    /// Persist a health observation without bumping `updated_at`, which
    /// doubles as the plugin client cache revision for proxied indexers.
    async fn record_health(
        &self,
        id: &str,
        status: scryer_domain::ProxyHealthStatus,
        error_message: Option<String>,
        error_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> AppResult<()>;
    /// Atomically pin a host key for the expected config revision. Returns false
    /// for a stale/deleted row or a conflicting existing pin; matching pins are idempotent.
    ///
    /// Like `record_health` this deliberately leaves `updated_at` alone. The
    /// tunnel engine pins immediately after the connect that just succeeded;
    /// bumping the cache revision there would evict the session that did the
    /// pinning, on every first connect.
    async fn pin_host_key(
        &self,
        id: &str,
        fingerprint: &str,
        pinned_at: chrono::DateTime<chrono::Utc>,
        expected_updated_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool>;
    /// Drop the pin so the next connect trusts the server afresh, after a
    /// legitimate rekey.
    ///
    /// This one *does* bump `updated_at`: it is an operator edit whose whole
    /// purpose is that the next connection be a new one, so any cached client
    /// or session built on the old pin has to go.
    async fn clear_host_key(&self, id: &str) -> AppResult<()>;
    /// How many challenge solvers name `id` as the proxy or tunnel they are
    /// reached through, counting only enabled solvers when `enabled_only`.
    /// One counting statement; the stored reference is the only input.
    async fn count_solvers_reaching_through(&self, id: &str, enabled_only: bool) -> AppResult<u64>;
}

/// Fetches an indexer's caps document with a request Scryer issues itself,
/// outside any plugin.
///
/// `proxy` is the indexer's assigned proxy, already resolved by the caller
/// (`None` only when the indexer has none). The request is subject to the same
/// egress rule as the indexer's plugin traffic: every non-solver proxy carries
/// it, and an implementation that cannot send it through that proxy must fail
/// rather than send it directly. It is a required parameter, not a defaulted
/// one, so no implementation can silently ignore it.
#[async_trait]
pub trait IndexerCapsSnapshotRefresher: Send + Sync {
    async fn fetch_for_config(
        &self,
        config: &IndexerConfig,
        proxy: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<Option<IndexerCapsSnapshot>>;

    async fn fetch_for_config_with_accounting(
        &self,
        config: &IndexerConfig,
        proxy: Option<&scryer_domain::ProxyConfig>,
        _accounting: Option<&IndexerAccountingContext>,
    ) -> AppResult<Option<IndexerCapsSnapshot>> {
        self.fetch_for_config(config, proxy).await
    }

    async fn fetch_for_config_with_intent(
        &self,
        config: &IndexerConfig,
        proxy: Option<&scryer_domain::ProxyConfig>,
        accounting: Option<&IndexerAccountingContext>,
        _intent: crate::SchedulerIntent,
    ) -> AppResult<Option<IndexerCapsSnapshot>> {
        self.fetch_for_config_with_accounting(config, proxy, accounting)
            .await
    }
}

/// One coverage-ledger row: the raw `(scope_key, indexer_id)`
/// coverage a batched page fetch returns, so the wanted views can compute
/// covered/routed counts in memory for a whole page in one round-trip instead of
/// a per-row lookup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeCoverageRow {
    pub scope_key: String,
    pub indexer_id: String,
    pub fingerprint: String,
    pub searched_at: String,
}

/// Convergence ledger: which indexers an acquisition scope's catalog has
/// been actively searched against, under which search-criteria fingerprint. A
/// scope is "converged" (RSS-only) once every routed indexer has a
/// current-fingerprint coverage row; a fingerprint change or a new indexer
/// re-opens convergence. Coverage is recorded only for a search that actually
/// queried the indexer (results incl. empty) — never a deferral/error.
#[async_trait]
pub trait ScopeIndexerCoverageRepository: Send + Sync {
    /// Upsert coverage for `(scope_key, facet, indexer_id)`, overwriting any
    /// prior fingerprint/timestamp (a re-search under a new fingerprint replaces
    /// the old row).
    async fn record_coverage(
        &self,
        scope_key: &str,
        facet: &str,
        indexer_id: &str,
        fingerprint: &str,
    ) -> AppResult<()>;

    /// Indexer ids that currently have coverage for the scope matching
    /// `fingerprint` (rows with a stale fingerprint are excluded, i.e. treated as
    /// uncovered). `stale_before`, when set, additionally excludes rows searched
    /// before it (the optional slow re-converge backstop).
    async fn covered_indexers(
        &self,
        scope_key: &str,
        facet: &str,
        fingerprint: &str,
        stale_before: Option<chrono::DateTime<chrono::Utc>>,
    ) -> AppResult<Vec<String>>;

    /// Delete every coverage row for `scope_key`, forcing all routed indexers
    /// to be searched again on the next convergence pass.
    async fn prune_scope(&self, scope_key: &str) -> AppResult<()>;

    /// Delete every coverage row of each of `scope_keys` in one write, for
    /// any number of keys. Nothing is written when the list is empty.
    async fn prune_scopes(&self, scope_keys: &[String]) -> AppResult<()>;

    /// Delete coverage rows for one indexer within `scope_key`, forcing only
    /// that indexer to be searched again on the next convergence pass.
    async fn prune_scope_indexer(&self, scope_key: &str, indexer_id: &str) -> AppResult<()>;

    /// Delete coverage for one indexer across every scope. Used when the
    /// indexer's search contract or health is no longer trustworthy.
    async fn prune_indexer(&self, _indexer_id: &str) -> AppResult<()> {
        Ok(())
    }

    /// All coverage rows for the given scope keys, fetched in one round-trip
    ///. The wanted views group these by scope key and compare
    /// each row's `fingerprint` to the live one in memory, so a full page's
    /// convergence progress costs a single query — never a per-row lookup. Rows
    /// for scope keys with no coverage are simply absent.
    async fn list_coverage_for_scope_keys(
        &self,
        scope_keys: &[String],
    ) -> AppResult<Vec<ScopeCoverageRow>>;
}

/// Instance-wide counts of titles' added quality profiles, for the
/// diagnostics bundle. Every figure is a count; no id or name is included.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QualityProfileSlotCounts {
    /// Titles in a library that adds at least one quality profile.
    pub titles_in_libraries_with_added: u64,
    /// Titles that switched at least one added quality profile off.
    pub titles_with_added_switched_off: u64,
    /// Active lifecycle candidates of a main quality profile's evaluation,
    /// which is also the only evaluation of a title with no added quality
    /// profile.
    pub active_lifecycle_candidates_main: u64,
    /// Active lifecycle candidates of the whole-title evaluation of a title
    /// with added quality profiles.
    pub active_lifecycle_candidates_whole_title: u64,
    /// Active lifecycle candidates of an added quality profile's evaluation.
    pub active_lifecycle_candidates_added: u64,
}

/// The quality profiles a library adds to its titles, and each title's own
/// choices for them. The main quality profile is never stored here.
#[async_trait]
pub trait QualityProfileSlotRepository: Send + Sync {
    /// How many libraries add each number of quality profiles, as
    /// `(added quality profiles, libraries)` in ascending order, for the
    /// diagnostics bundle. Libraries that add none are not listed.
    async fn libraries_by_added_quality_profile_count(&self) -> AppResult<Vec<(u64, u64)>> {
        Err(crate::AppError::Repository(
            "counting added quality profiles is unavailable".to_string(),
        ))
    }

    /// Instance-wide counts of titles' added quality profiles for the
    /// diagnostics bundle, each a `COUNT` or `GROUP BY` statement.
    async fn quality_profile_slot_counts(&self) -> AppResult<QualityProfileSlotCounts> {
        Err(crate::AppError::Repository(
            "counting added quality profiles is unavailable".to_string(),
        ))
    }

    /// The library's added quality profiles in `(position, profile_slot)`
    /// order.
    async fn list_library_profile_slots(
        &self,
        library_id: &str,
    ) -> AppResult<Vec<scryer_domain::LibraryProfileSlot>>;

    /// Add an added quality profile to its library, or change the quality
    /// profile, position or placement behind its key.
    async fn upsert_library_profile_slot(
        &self,
        slot: &scryer_domain::LibraryProfileSlot,
    ) -> AppResult<()>;

    /// Remove an added quality profile from its library, with every title's
    /// choice for it and, in the same transaction, what acquisition tracked
    /// under it for the library's titles (as
    /// [`Self::retire_profile_slot_state`]). Files kept under it are not
    /// touched. `false` when the library had no such key.
    async fn delete_library_profile_slot(
        &self,
        library_id: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<bool>;

    /// The title's own choices, in `profile_slot` order.
    async fn list_title_profile_slot_overrides(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_domain::TitleProfileSlotOverride>>;

    /// Store a title's own choice for a key. A choice that switches the key
    /// off retires what acquisition tracked under it for the title (as
    /// [`Self::retire_profile_slot_state`]) in the same transaction.
    async fn upsert_title_profile_slot_override(
        &self,
        choice: &scryer_domain::TitleProfileSlotOverride,
    ) -> AppResult<()>;

    /// Drop the title's own choice, so the library's stands again. `false`
    /// when there was none.
    async fn delete_title_profile_slot_override(
        &self,
        title_id: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<bool>;

    /// Each title's quality profiles in order, as
    /// [`scryer_domain::effective_profile_slots`] folds them. Every requested
    /// id has an entry; a title whose library adds none, or that does not
    /// exist, has only the main quality profile.
    async fn effective_profile_slots_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, Vec<scryer_domain::EffectiveProfileSlot>>>;

    /// Each title's library quality profiles and its own choices for them,
    /// as stored, by title id, for a view that also shows the added quality
    /// profiles a title switched off. A title whose library adds none, or
    /// that does not exist, has no entry.
    async fn title_profile_slot_rows(
        &self,
        _title_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, TitleProfileSlotRows>> {
        Err(crate::AppError::Repository(
            "reading titles' added quality profiles is unavailable".to_string(),
        ))
    }

    /// Switch one added quality profile on or off for many titles, in one
    /// transaction. Switching off stores the choice for each title, keeping
    /// any quality profile the title chose for the key, and retires what
    /// acquisition tracked under the key for those titles (as
    /// [`Self::retire_profile_slot_state`]). Switching on changes only the
    /// titles that had switched the key off. Returns how many titles' choices
    /// changed. No file is touched.
    async fn set_titles_profile_slot_enabled(
        &self,
        _profile_slot: &scryer_domain::ProfileSlot,
        _title_ids: &[String],
        _enabled: bool,
    ) -> AppResult<u64> {
        Err(crate::AppError::Repository(
            "switching added quality profiles for many titles is unavailable".to_string(),
        ))
    }

    /// Every library's added quality profiles, for a pass that walks many
    /// libraries at once.
    async fn list_all_library_profile_slots(
        &self,
    ) -> AppResult<Vec<scryer_domain::LibraryProfileSlot>>;

    /// Retire what acquisition tracks under one added quality profile for a
    /// library's titles or for one title: its wanted rows (with their release
    /// decisions), its waiting pending releases, and its indexer coverage.
    /// Nothing under the main quality profile or any other key is touched, and
    /// no file is.
    async fn retire_profile_slot_state(
        &self,
        scope: &ProfileSlotRetireScope,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<ProfileSlotRetirement>;

    /// Every quality profile an added profile uses: each library's added
    /// profiles, and once each, the profiles titles fill a key with. The
    /// list is bounded by the libraries' keys and the quality profiles that
    /// exist, not by the number of titles.
    async fn quality_profile_slot_references(&self) -> AppResult<Vec<QualityProfileSlotReference>>;
}

/// A quality profile an added profile uses, for refusing its deletion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualityProfileSlotReference {
    pub quality_profile_id: String,
    /// The library that adds it; `None` when only a title's own choice
    /// names it.
    pub library_id: Option<String>,
}

/// Whose state [`QualityProfileSlotRepository::retire_profile_slot_state`]
/// retires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileSlotRetireScope {
    Library(String),
    Title(String),
}

/// One title's library quality profiles and its own choices for them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleProfileSlotRows {
    pub library_slots: Vec<scryer_domain::LibraryProfileSlot>,
    pub title_choices: Vec<scryer_domain::TitleProfileSlotOverride>,
}

/// What retiring an added quality profile removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProfileSlotRetirement {
    pub wanted_items: u64,
    pub pending_releases: u64,
    pub coverage_rows: u64,
}

#[async_trait]
pub trait DownloadClientConfigRepository: Send + Sync {
    async fn list(&self, client_type: Option<String>) -> AppResult<Vec<DownloadClientConfig>>;
    /// Whether any client is configured; stores answer without decrypting.
    async fn any_configured(&self) -> AppResult<bool> {
        Ok(!self.list(None).await?.is_empty())
    }
    async fn get_by_id(&self, id: &str) -> AppResult<Option<DownloadClientConfig>>;
    async fn create(&self, config: DownloadClientConfig) -> AppResult<DownloadClientConfig>;
    async fn update(&self, update: DownloadClientConfigUpdate) -> AppResult<DownloadClientConfig>;
    async fn delete(&self, id: &str) -> AppResult<()>;
    async fn delete_with_cleared_indexer_mapping_count(&self, id: &str) -> AppResult<u64> {
        self.delete(id).await?;
        Ok(0)
    }
    async fn reorder(&self, ordered_ids: Vec<String>) -> AppResult<()>;
}

#[async_trait]
pub trait SeedingProfileRepository: Send + Sync {
    async fn list(&self) -> AppResult<Vec<scryer_domain::SeedingProfile>>;
    async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::SeedingProfile>>;
    async fn create(
        &self,
        profile: scryer_domain::SeedingProfile,
    ) -> AppResult<scryer_domain::SeedingProfile>;
    async fn update(
        &self,
        profile: scryer_domain::SeedingProfile,
    ) -> AppResult<scryer_domain::SeedingProfile>;
    async fn delete(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait DelayProfileRepository: Send + Sync {
    /// Every profile with its facet, tag and library sets, ordered by priority
    /// and then id.
    async fn list(&self) -> AppResult<Vec<crate::DelayProfile>>;
    /// Insert each profile, or replace the stored profile with the same id,
    /// in one transaction.
    async fn save_many(&self, profiles: Vec<crate::DelayProfile>) -> AppResult<()>;
    /// Returns false when no profile has the id.
    async fn delete(&self, id: &str) -> AppResult<bool>;
}

#[async_trait]
pub trait SubtitleProviderConfigRepository: Send + Sync {
    async fn list(&self, provider_type: Option<String>) -> AppResult<Vec<SubtitleProviderConfig>>;
    async fn get_by_id(&self, id: &str) -> AppResult<Option<SubtitleProviderConfig>>;
    async fn create(&self, config: SubtitleProviderConfig) -> AppResult<SubtitleProviderConfig>;
    async fn update(
        &self,
        update: SubtitleProviderConfigUpdate,
    ) -> AppResult<SubtitleProviderConfig>;
    async fn delete(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait SettingsRepository: Send + Sync {
    /// Invalidate cached values after an atomic mutation owned by another repository.
    fn invalidate_cache(&self) {}
    async fn get_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>>;
    async fn get_setting_json_explicit(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<Option<String>> {
        self.get_setting_json(scope, key_name, scope_id).await
    }

    /// Batch-load explicit (non-default) setting values for many scope ids under
    /// one scope + key. Returns `(scope_id, effective_value_json)` for scope ids
    /// that have an explicit row; scope ids without one are absent. The default
    /// fans out to `get_setting_json_explicit`; SQL stores override with `IN`.
    async fn list_setting_json_explicit_for_scope_ids(
        &self,
        scope: &str,
        key_name: &str,
        scope_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let mut values = Vec::with_capacity(scope_ids.len());
        for scope_id in scope_ids {
            if let Some(value) = self
                .get_setting_json_explicit(scope, key_name, Some(scope_id.clone()))
                .await?
            {
                values.push((scope_id.clone(), value));
            }
        }
        Ok(values)
    }

    /// Whether any scope id holds an explicit row for this scope + key. A
    /// store that cannot answer cheaply says `true`, so a caller using this
    /// to skip work only ever does more of it.
    async fn any_explicit_setting_json_for_scope_ids(
        &self,
        _scope: &str,
        _key_name: &str,
    ) -> AppResult<bool> {
        Ok(true)
    }

    /// Every explicit `(scope_id, effective_value_json)` row for this scope +
    /// key, or `None` when the store cannot list them; a caller then takes its
    /// wider path.
    async fn list_explicit_setting_json_values(
        &self,
        _scope: &str,
        _key_name: &str,
    ) -> AppResult<Option<Vec<(String, String)>>> {
        Ok(None)
    }

    async fn upsert_setting_json(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
        value_json: String,
        source: &str,
        updated_by_user_id: Option<String>,
    ) -> AppResult<()>;

    /// Persist a global settings patch atomically. A failed patch changes no key.
    async fn upsert_global_settings_json(
        &self,
        _scope: &str,
        _values: &[(String, String)],
        _source: &str,
        _updated_by_user_id: Option<String>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "atomic settings patches are not configured".into(),
        ))
    }

    async fn delete_setting_value(
        &self,
        scope: &str,
        key_name: &str,
        scope_id: Option<String>,
    ) -> AppResult<()>;

    async fn delete_values_for_scope_id(&self, scope_id: &str) -> AppResult<u32>;

    /// Delete the rows of `key_names` in `scope` scoped to any of `scope_ids`,
    /// bind-safe for any number of ids. Rows of other keys, and rows scoped to
    /// other ids, stay. Returns how many rows went.
    async fn delete_values_for_keys_and_scope_ids(
        &self,
        _scope: &str,
        _key_names: &[&str],
        _scope_ids: &[String],
    ) -> AppResult<u64> {
        Ok(0)
    }
}

#[async_trait]
pub trait SystemInfoProvider: Send + Sync {
    async fn datastore_info(&self) -> AppResult<DatastoreInfo>;
    async fn current_migration_version(&self) -> AppResult<Option<String>>;
    async fn current_encryption_key_base64(&self) -> AppResult<Option<String>>;
}

pub trait PluginHttpTrustConfigRuntime: Send + Sync {
    fn set_plugin_http_ca_bundle_pem(&self, bundle_pem: String) -> AppResult<()>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatastoreInfo {
    pub engine: String,
    pub current_migration_key: Option<String>,
}

#[async_trait]
pub trait LogicalBackupExporter: Send + Sync {
    async fn export_backup_bundle(
        &self,
        request: crate::BackupBundleExportRequest,
    ) -> AppResult<crate::BackupExportOutcome>;
}

/// What one batch of the unused image blob sweep did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleImageBlobPrune {
    pub pruned: u32,
    /// Where the next batch starts. `None` once no unused blob is left past
    /// this batch.
    pub next_after: Option<String>,
}

#[async_trait]
pub trait HousekeepingRepository: Send + Sync {
    async fn delete_stale_workflow_operations(
        &self,
        completed_days: i64,
        warning_failed_days: i64,
    ) -> AppResult<u32>;
    async fn delete_release_decisions_older_than(&self, days: i64) -> AppResult<u32>;
    async fn delete_release_attempts_older_than(&self, days: i64) -> AppResult<u32>;
    async fn delete_history_events_older_than(&self, days: i64) -> AppResult<u32>;
    async fn delete_domain_events_older_than_for_types(
        &self,
        days: i64,
        event_types: &[DomainEventType],
    ) -> AppResult<u32>;
    async fn delete_title_history_older_than(&self, days: i64) -> AppResult<u32>;
    async fn delete_download_import_artifacts_older_than(&self, days: i64) -> AppResult<u32>;
    async fn delete_terminal_imports_older_than(&self, days: i64) -> AppResult<u32>;
    async fn delete_terminal_download_queue_commands_older_than(&self, days: i64)
    -> AppResult<u32>;
    async fn delete_rule_set_history_older_than(&self, days: i64) -> AppResult<u32>;
    /// Evaluation runs are display-only history; nothing decides from them.
    async fn delete_lifecycle_evaluation_runs_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }
    /// Held lifecycle action runs that finished more than `days` ago. The
    /// newest run of each candidate generation, every run that is not held,
    /// and every run carrying a scoped-deletion resume journal are kept.
    async fn delete_held_lifecycle_action_runs_older_than(&self, _days: i64) -> AppResult<u32> {
        Ok(0)
    }
    async fn delete_history_events_for_title_ids(&self, title_ids: &[String]) -> AppResult<u32>;
    async fn delete_download_import_artifacts_for_title_ids(
        &self,
        title_ids: &[String],
    ) -> AppResult<u32>;
    async fn delete_release_attempts_for_title_ids(&self, title_ids: &[String]) -> AppResult<u32>;
    async fn list_all_media_file_paths(&self) -> AppResult<Vec<(String, String)>>;
    async fn list_media_files_with_roots(&self) -> AppResult<Vec<HousekeepingMediaFileRootRow>>;
    async fn delete_media_files_by_ids(&self, ids: &[String]) -> AppResult<u32>;
    /// Delete up to `limit` image blobs no title image variant uses, in digest
    /// order from just past `after` (from the first digest when `None`).
    async fn prune_unreferenced_title_image_blobs(
        &self,
        after: Option<&str>,
        limit: u32,
    ) -> AppResult<TitleImageBlobPrune>;
    async fn run_database_maintenance(&self) -> AppResult<()> {
        Ok(())
    }
}

pub trait IndexerStatsTracker: Send + Sync {
    /// Present for durable trackers that coordinate dispatch shutdown.
    fn dispatch_gate(&self) -> Option<IndexerDispatchGate> {
        None
    }
    fn record_query(&self, indexer_id: &str, indexer_name: &str, success: bool);
    /// Record one release grabbed through this indexer and accepted by a
    /// download client.
    ///
    /// Shares the in-memory rolling 24-hour window that backs `record_query`,
    /// with the same lifetime: it is not persisted and resets on restart.
    fn record_grab(&self, indexer_id: &str, indexer_name: &str);
    fn record_api_limits(
        &self,
        indexer_id: &str,
        api_current: Option<u32>,
        api_max: Option<u32>,
        grab_current: Option<u32>,
        grab_max: Option<u32>,
    );

    /// One outbound HTTP request to this indexer has just been sent.
    ///
    /// Called at the send site, before any response exists, so a timeout, a
    /// retry, an extra pagination request, a caps refresh and a solver replay
    /// all count. This is the number shown on the dashboard and compared
    /// against the indexer's own quota page; unlike `record_query` it is
    /// persisted and survives a restart.
    ///
    /// Defaulted to a no-op so trackers that do not persist anything (tests,
    /// the null tracker) need not implement it.
    fn record_api_request_sent(&self, indexer_id: &str, indexer_name: &str) {
        let _ = (indexer_id, indexer_name);
    }

    /// Record an observed indexer dispatch with the timestamp captured by the
    /// transport after admission and immediately before the request leaves.
    /// Implementations that only need the current time can retain the legacy
    /// method; durable trackers override this to preserve UTC-day attribution.
    fn record_api_request_sent_at(
        &self,
        indexer_id: &str,
        indexer_name: &str,
        _dispatched_at: DateTime<Utc>,
    ) {
        self.record_api_request_sent(indexer_id, indexer_name);
    }

    /// Atomically checks and consumes one locally configured monthly request
    /// slot. An indexer without a monthly request limit is always admitted
    /// and costs no database work; trackers without durable quota
    /// configuration are unlimited.
    fn admit_monthly_request<'a>(
        &'a self,
        _indexer_id: &'a str,
        _at: DateTime<Utc>,
    ) -> Pin<Box<dyn Future<Output = AppResult<()>> + Send + 'a>> {
        Box::pin(std::future::ready(Ok(())))
    }

    /// Blocking counterpart for plugin HTTP workers running on dedicated OS
    /// threads. Never call this from an async runtime thread: an
    /// implementation that would have to wait on the database there refuses
    /// the request instead.
    fn admit_monthly_request_blocking(
        &self,
        _indexer_id: &str,
        _at: DateTime<Utc>,
    ) -> AppResult<()> {
        Ok(())
    }

    /// Atomically checks and consumes one locally configured monthly grab
    /// slot. The admission is retained when downstream outcome is uncertain.
    fn admit_monthly_grab<'a>(
        &'a self,
        _indexer_id: &'a str,
        _at: DateTime<Utc>,
    ) -> Pin<Box<dyn Future<Output = AppResult<()>> + Send + 'a>> {
        Box::pin(std::future::ready(Ok(())))
    }

    /// Whether a grab from this indexer is already known to be refused by a
    /// monthly limit: its grab limit, or its request limit, is remembered as
    /// reached for the current month and the current limit. Answered from
    /// memory; it counts nothing and runs no statement. `false` means "not
    /// known to be refused", so the real admission still decides.
    fn monthly_grab_refusal_remembered(&self, _indexer_id: &str, _at: DateTime<Utc>) -> bool {
        false
    }

    fn all_stats(&self) -> Vec<IndexerQueryStats>;

    fn is_at_quota(&self, indexer_id: &str) -> bool {
        self.all_stats()
            .iter()
            .find(|s| s.indexer_id == indexer_id)
            .map(|s| match (s.api_current, s.api_max) {
                (Some(c), Some(m)) if m > 0 => c >= m * 95 / 100,
                _ => false,
            })
            .unwrap_or(false)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IndexerSearchLearningKey {
    pub indexer_id: String,
    pub title_id: String,
    pub facet: String,
    pub strategy_key: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerSearchLearningRecord {
    pub key: IndexerSearchLearningKey,
    pub attempts: u32,
    pub empty_successes: u32,
    pub usable_successes: u32,
    pub last_attempt_at: Option<String>,
    pub last_usable_at: Option<String>,
    pub suppressed: bool,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IndexerSearchLearningContext {
    pub title_id: String,
    pub facet: String,
    pub subject_kind: ReleaseSearchSubjectKind,
    /// Correlates every persisted candidate page produced by one search pass.
    pub search_session_id: String,
    /// Background convergence value hint for this scope: the
    /// convergence cursor sets it from the target's recency lane (hot → high,
    /// cold → low). Rides the Auto-only background search path into the
    /// scheduler candidate's `ExpectedValueHint`; RSS and interactive searches
    /// leave it `None`, which resolves to the neutral value. The scheduler owns
    /// how it acts on the resulting value under quota pressure.
    pub background_value: Option<f64>,
    /// Whether this pass may be served from the persisted search-candidate
    /// corpus instead of firing the indexer.
    ///
    /// Reuse is a **background-lane** economy: convergence cycles walk the same
    /// scopes repeatedly and a candidate set persisted hours ago is as good as
    /// a fresh one for them. An operator-triggered search is the opposite — the
    /// user is asking "what is on the indexer *now*", usually seconds after a
    /// release they expect to see appeared. Serving that from a corpus snapshot
    /// taken before the release existed reports "nothing new" for up to the
    /// whole reuse window, which is how an explicit upgrade search stopped
    /// finding a PROPER registered moments earlier.
    pub candidate_reuse_allowed: bool,
    /// Pages of a paged strategy one background pass reads before it stops
    /// and leaves the rest for the next pass. `None` reads the search
    /// client's default depth.
    pub background_pages_per_pass: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct IndexerSearchRunWrite {
    pub id: String,
    pub indexer_id: String,
    pub provider_type: String,
    pub search_session_id: String,
    pub scope_key: String,
    pub query_signature: String,
    pub branch: String,
    pub page: Option<u32>,
    pub range_min_size: Option<i64>,
    pub range_max_size: Option<i64>,
    pub result_count: u32,
    pub completion_state: String,
    pub retry_at: Option<chrono::DateTime<chrono::Utc>>,
    pub error_summary: Option<String>,
    pub indexer_fingerprint: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Where a background strategy stands after this run
    /// ([`SEARCH_STRATEGY_CONVERGED`], [`SEARCH_STRATEGY_CONTAINED`] or
    /// [`SEARCH_STRATEGY_OPEN`]). `None` for operator and interactive runs,
    /// which neither reset nor advance the background state.
    pub strategy_state: Option<String>,
    /// Where a paged background strategy resumes on the next pass. `None`
    /// once the provider ran out of pages, and for unpaged indexers.
    pub page_cursor: Option<String>,
    /// Shared by the runs that read one background strategy page by page.
    pub cursor_chain_id: Option<String>,
}

/// The provider answered the strategy completely.
pub const SEARCH_STRATEGY_CONVERGED: &str = "converged";
/// The provider cannot finish the strategy as asked (a result ceiling, a
/// saturated partition): it waits out a backoff and is never converged.
pub const SEARCH_STRATEGY_CONTAINED: &str = "contained";
/// The strategy is incomplete for a reason a later pass can fix on its own
/// schedule (an upstream failure, a rate limit).
pub const SEARCH_STRATEGY_OPEN: &str = "open";

/// The latest background state of one strategy for one indexer and scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundIndexerSearchStrategyState {
    pub query_signature: String,
    pub strategy_state: String,
    pub retry_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Where the next pass resumes a paged read of this strategy.
    pub page_cursor: Option<String>,
    /// The page chain the latest run belongs to.
    pub cursor_chain_id: Option<String>,
    /// Every run of that chain, newest first, so a later pass replays all
    /// the pages read so far.
    pub chain_run_ids: Vec<String>,
    /// The strategy labels the latest run searched under.
    pub branch: String,
}

#[derive(Debug, Clone)]
pub struct NormalizedIndexerSearchCandidate {
    pub provider_ref: Option<String>,
    pub source: String,
    pub title: String,
    pub download_url: Option<String>,
    pub download_url_credential_keys: Vec<String>,
    pub link_url: Option<String>,
    pub link_url_credential_keys: Vec<String>,
    pub size_bytes: Option<i64>,
    pub published_at: Option<String>,
    pub source_kind: Option<String>,
    pub thumbs_up: Option<i32>,
    pub thumbs_down: Option<i32>,
    pub grabs: Option<i64>,
    pub grab_current: Option<i64>,
    pub grab_max: Option<i64>,
    pub languages: Vec<String>,
    pub subtitles: Vec<String>,
    pub response_tvdb_id: Option<String>,
    pub response_tmdb_id: Option<String>,
    pub response_imdb_id: Option<String>,
    pub response_categories: Vec<String>,
    pub extra_categories: Vec<String>,
    pub season: Option<i64>,
    pub episode: Option<i64>,
    pub absolute_episode: Option<i64>,
    pub series_names: Vec<String>,
    pub release_group: Option<String>,
    pub provider_source: Option<String>,
    pub info_hash: Option<String>,
    pub seeders: Option<i64>,
    pub peers: Option<i64>,
    pub download_volume_factor: Option<f64>,
    pub upload_volume_factor: Option<f64>,
    pub protected: Option<bool>,
    pub tags: Vec<String>,
    pub provider_categories: Vec<String>,
    /// The result's listing facts as rules read them, so a replayed result
    /// scores as the live one did.
    pub release_listing_json: Option<String>,
}

#[derive(Debug, Clone)]
pub struct IndexerSearchCandidateWrite {
    pub id: String,
    pub run_id: String,
    pub search_session_id: String,
    pub indexer_id: String,
    pub scope_key: String,
    pub query_signature: String,
    /// The release's cross-indexer content identity
    /// ([`crate::release_candidate_fingerprint`]): the durable candidate key
    /// the store dedups by across runs, sessions, and indexers — no longer
    /// session-scoped despite the field name.
    pub session_identity_hash: String,
    pub normalized: NormalizedIndexerSearchCandidate,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub reusable_until: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct ReusableIndexerSearchCandidate {
    pub normalized: NormalizedIndexerSearchCandidate,
    pub reusable_until: chrono::DateTime<chrono::Utc>,
}

/// A bounded replay batch, ordered by the opaque source ID.
#[derive(Debug, Default)]
pub struct ReusableIndexerSearchCandidatePage {
    pub candidates: Vec<ReusableIndexerSearchCandidate>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReusableIndexerSearchStrategy {
    pub run_id: String,
    pub candidate_run_id: Option<String>,
    pub query_signature: String,
    pub branch: String,
    pub completion_state: String,
    pub retry_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Where an indexer's listings for one title live: the indexer, the identity
/// it answered under, and the title's facet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerSearchListingScope {
    pub indexer_id: String,
    pub indexer_fingerprint: String,
    pub title_id: String,
    pub facet: String,
}

/// One background strategy of one search scope.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IndexerSearchListingStrategy {
    pub scope_key: String,
    pub query_signature: String,
}

/// A strategy found reading a listing it does not own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerSearchListingReader {
    pub strategy: IndexerSearchListingStrategy,
    /// The reader's episode-insensitive request signature.
    pub strategy_family: String,
    pub observed_at: chrono::DateTime<chrono::Utc>,
}

/// One listing of a title: the answer an indexer gives, identified by its
/// first page, with the strategy whose page chain reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexerSearchListing {
    pub first_page_fingerprint: String,
    pub owner: IndexerSearchListingStrategy,
    pub owner_strategy_family: String,
    /// Where the chain reads on. `None` with `finished` false means the chain
    /// has its first page claimed but no page recorded yet.
    pub page_cursor: Option<String>,
    /// The chain read to the end of the listing.
    pub finished: bool,
    pub chain_started_at: chrono::DateTime<chrono::Utc>,
    /// When the chain last recorded a page, or changed owner.
    pub advanced_at: chrono::DateTime<chrono::Utc>,
    pub readers: Vec<IndexerSearchListingReader>,
    /// The runs whose pages the chain has read so far, oldest first.
    pub run_ids: Vec<String>,
}

/// What a background strategy's first page says about its listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexerSearchListingClaim {
    /// No other strategy reads this listing, or its chain was abandoned
    /// before recording a page: the claimant owns a chain from page one.
    Owner,
    /// Another strategy's chain already reads this exact listing: the
    /// indexer answers at title level, and the claimant is recorded as its
    /// reader. `listing_open` while that chain has not read to the end.
    SameListing {
        owner: IndexerSearchListingStrategy,
        listing_open: bool,
    },
}

/// Every learning outcome one search observed from one indexer for one
/// title, written together once the indexer's part of the search is done.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexerSearchLearningBatch {
    pub indexer_id: String,
    pub title_id: String,
    pub facet: String,
    /// Strategy outcomes as `(strategy_key, usable_hits)`, in the order the
    /// search observed them. Each lands as one
    /// [`IndexerSearchLearningRepository::record_outcome`] would.
    pub strategy_outcomes: Vec<(String, u32)>,
    /// Strategy keys marked suppressed after the outcomes land.
    pub suppress: Vec<String>,
    /// Facet outcomes in observation order, applied in one step as
    /// [`IndexerSearchLearningRepository::record_facet_search_outcome`]
    /// would apply them one by one.
    pub facet_outcomes: Vec<IndexerFacetSearchOutcome>,
    pub now: DateTime<Utc>,
    pub facet_policy: IndexerFacetLearningPolicy,
}

impl IndexerSearchLearningBatch {
    pub fn is_empty(&self) -> bool {
        self.strategy_outcomes.is_empty()
            && self.suppress.is_empty()
            && self.facet_outcomes.is_empty()
    }
}

#[async_trait]
pub trait IndexerSearchLearningRepository: Send + Sync {
    async fn list_for_title(
        &self,
        indexer_id: &str,
        title_id: &str,
        facet: &str,
    ) -> AppResult<Vec<IndexerSearchLearningRecord>>;

    /// The learning rows of one title for each listed indexer, keyed by
    /// indexer. An indexer without rows maps to an empty list.
    async fn list_for_title_by_indexer(
        &self,
        indexer_ids: &[String],
        title_id: &str,
        facet: &str,
    ) -> AppResult<HashMap<String, Vec<IndexerSearchLearningRecord>>> {
        let mut records = HashMap::with_capacity(indexer_ids.len());
        for indexer_id in indexer_ids {
            records.insert(
                indexer_id.clone(),
                self.list_for_title(indexer_id, title_id, facet).await?,
            );
        }
        Ok(records)
    }

    /// Lands one indexer's learning outcomes from one search and reports the
    /// facet transition of each facet outcome, in order.
    async fn record_learning_batch(
        &self,
        batch: &IndexerSearchLearningBatch,
    ) -> AppResult<Vec<IndexerFacetTransition>> {
        for (strategy_key, usable_hits) in &batch.strategy_outcomes {
            self.record_outcome(
                &IndexerSearchLearningKey {
                    indexer_id: batch.indexer_id.clone(),
                    title_id: batch.title_id.clone(),
                    facet: batch.facet.clone(),
                    strategy_key: strategy_key.clone(),
                },
                *usable_hits,
            )
            .await?;
        }
        for strategy_key in &batch.suppress {
            self.set_suppressed(
                &IndexerSearchLearningKey {
                    indexer_id: batch.indexer_id.clone(),
                    title_id: batch.title_id.clone(),
                    facet: batch.facet.clone(),
                    strategy_key: strategy_key.clone(),
                },
                true,
            )
            .await?;
        }
        let mut transitions = Vec::with_capacity(batch.facet_outcomes.len());
        for outcome in &batch.facet_outcomes {
            transitions.push(
                self.record_facet_search_outcome(
                    &batch.indexer_id,
                    &batch.facet,
                    &batch.title_id,
                    *outcome,
                    batch.now,
                    batch.facet_policy,
                )
                .await?,
            );
        }
        Ok(transitions)
    }

    async fn record_outcome(
        &self,
        key: &IndexerSearchLearningKey,
        usable_hits: u32,
    ) -> AppResult<IndexerSearchLearningRecord>;

    async fn record_search_diagnostics(
        &self,
        _run: &IndexerSearchRunWrite,
        _candidates: &[IndexerSearchCandidateWrite],
    ) -> AppResult<()> {
        Ok(())
    }

    /// Makes the evaluated subset from one search pass reusable and discards
    /// every staged payload that automatic acquisition rejected.
    async fn finalize_search_session(
        &self,
        _search_session_id: &str,
        _admissible_fingerprints: &[String],
    ) -> AppResult<()> {
        Ok(())
    }

    async fn list_reusable_search_candidates(
        &self,
        _indexer_id: &str,
        _scope_key: &str,
        _indexer_fingerprint: &str,
        _now: chrono::DateTime<chrono::Utc>,
        _limit: u32,
    ) -> AppResult<Vec<ReusableIndexerSearchCandidate>> {
        Ok(Vec::new())
    }

    /// Replays each stored source once across the requested runs, in source-ID order.
    async fn list_search_run_candidates(
        &self,
        _run_ids: &[String],
        _after_source_id: Option<&str>,
        _limit: u32,
    ) -> AppResult<ReusableIndexerSearchCandidatePage> {
        Ok(ReusableIndexerSearchCandidatePage::default())
    }

    async fn list_reusable_search_strategies(
        &self,
        _indexer_id: &str,
        _scope_key: &str,
        _indexer_fingerprint: &str,
        _created_after: chrono::DateTime<chrono::Utc>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<ReusableIndexerSearchStrategy>> {
        Ok(Vec::new())
    }

    /// The latest background state per strategy for one indexer and scope,
    /// read across a window wider than the reuse window so a backoff keeps
    /// growing past it.
    async fn list_background_strategy_states(
        &self,
        _indexer_id: &str,
        _scope_key: &str,
        _indexer_fingerprint: &str,
        _created_after: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<BackgroundIndexerSearchStrategyState>> {
        Ok(Vec::new())
    }

    /// Tags every run of one background search session with the convergence
    /// scope it searched for.
    async fn link_search_session_coverage_scope(
        &self,
        _search_session_id: &str,
        _coverage_scope_key: &str,
    ) -> AppResult<()> {
        Ok(())
    }

    /// When the indexer's latest background session for this convergence
    /// scope ended with every strategy either converged or contained, and at
    /// least one contained strategy is not yet due, the instant the earliest
    /// contained strategy becomes due. `None` means the indexer is not held.
    async fn contained_search_hold(
        &self,
        _coverage_scope_key: &str,
        _indexer_id: &str,
        _indexer_fingerprint: &str,
        _created_after: chrono::DateTime<chrono::Utc>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Option<chrono::DateTime<chrono::Utc>>> {
        Ok(None)
    }

    /// The listings of a title whose chain advanced at or after
    /// `fresh_after`, with their readers seen since then.
    async fn list_search_listings(
        &self,
        _scope: &IndexerSearchListingScope,
        _fresh_after: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<IndexerSearchListing>> {
        Ok(Vec::new())
    }

    /// Records a background strategy's first page. A fresh listing with that
    /// page and another owner makes the claimant its reader, unless its chain
    /// recorded no page and went idle before `idle_before`, which hands it to
    /// the claimant. Otherwise the claimant owns the listing from page one.
    /// Either way the claimant stops owning or reading any other listing.
    #[allow(clippy::too_many_arguments)]
    async fn claim_search_listing(
        &self,
        _scope: &IndexerSearchListingScope,
        _first_page_fingerprint: &str,
        _claimant: &IndexerSearchListingStrategy,
        _strategy_family: &str,
        _fresh_after: chrono::DateTime<chrono::Utc>,
        _idle_before: chrono::DateTime<chrono::Utc>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<IndexerSearchListingClaim> {
        Ok(IndexerSearchListingClaim::Owner)
    }

    /// Records `reader` as reading the listing without having fetched it,
    /// once the listing is known to cover its scope.
    async fn join_search_listing(
        &self,
        _scope: &IndexerSearchListingScope,
        _first_page_fingerprint: &str,
        _reader: &IndexerSearchListingStrategy,
        _strategy_family: &str,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        Ok(())
    }

    /// Adds a run's page to the listing's chain and moves the chain to
    /// `next_cursor`; no cursor finishes the chain. Only the owner advances
    /// it: `false` when `owner` no longer owns the listing.
    #[allow(clippy::too_many_arguments)]
    async fn link_search_listing_run(
        &self,
        _scope: &IndexerSearchListingScope,
        _first_page_fingerprint: &str,
        _owner: &IndexerSearchListingStrategy,
        _run_id: &str,
        _next_cursor: Option<&str>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Ok(false)
    }

    /// Hands an idle listing's chain to one of its readers, which resumes it
    /// from `expected_cursor`. The previous owner becomes a reader. `false`
    /// when the chain moved, changed owner or advanced at or after
    /// `idle_before` since the caller looked.
    #[allow(clippy::too_many_arguments)]
    async fn adopt_search_listing(
        &self,
        _scope: &IndexerSearchListingScope,
        _first_page_fingerprint: &str,
        _previous_owner: &IndexerSearchListingStrategy,
        _adopter: &IndexerSearchListingStrategy,
        _expected_cursor: &str,
        _idle_before: chrono::DateTime<chrono::Utc>,
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Ok(false)
    }

    async fn cleanup_search_diagnostics(
        &self,
        _candidate_cutoff: chrono::DateTime<chrono::Utc>,
        _run_cutoff: chrono::DateTime<chrono::Utc>,
        _limit: u32,
    ) -> AppResult<u32> {
        Ok(0)
    }

    /// Deletes up to `limit` learning rows whose title or indexer no longer
    /// exists and reports how many went. Title deletion and indexer pruning
    /// clear their own rows; this sweep catches rows any other path left.
    async fn prune_orphaned_learning(&self, _limit: u32) -> AppResult<u32> {
        Ok(0)
    }

    async fn prune_indexer(&self, _indexer_id: &str) -> AppResult<()> {
        Ok(())
    }

    async fn set_suppressed(
        &self,
        key: &IndexerSearchLearningKey,
        suppressed: bool,
    ) -> AppResult<()>;

    async fn try_claim_suppressed_reprobe(
        &self,
        key: &IndexerSearchLearningKey,
        stale_before: DateTime<Utc>,
    ) -> AppResult<bool>;

    /// The learned facet state of each listed indexer that has one. An
    /// indexer without a row is absent from the map.
    async fn facet_learning_states(
        &self,
        _facet: &str,
        _indexer_ids: &[String],
    ) -> AppResult<HashMap<String, IndexerFacetLearningState>> {
        Ok(HashMap::new())
    }

    /// Applies one search outcome for `title_id` to the indexer's state for
    /// `facet` (see [`IndexerFacetLearningState::apply_outcome`]) and reports
    /// what changed.
    async fn record_facet_search_outcome(
        &self,
        _indexer_id: &str,
        _facet: &str,
        _title_id: &str,
        _outcome: IndexerFacetSearchOutcome,
        _now: DateTime<Utc>,
        _policy: IndexerFacetLearningPolicy,
    ) -> AppResult<IndexerFacetTransition> {
        Ok(IndexerFacetTransition::Unchanged)
    }

    /// Claims the single re-probe of an indexer whose facet suppression has
    /// expired. Only one caller gets `true` until the claim lands or lapses.
    async fn try_claim_facet_reprobe(
        &self,
        _indexer_id: &str,
        _facet: &str,
        _now: DateTime<Utc>,
        _policy: IndexerFacetLearningPolicy,
    ) -> AppResult<bool> {
        Ok(false)
    }
}

/// How an indexer is learned to carry nothing for a media facet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexerFacetLearningPolicy {
    /// Distinct titles in a row whose background searches all came back
    /// empty before background searches leave the indexer out of the facet.
    pub empty_title_threshold: usize,
    /// How long one suppression lasts.
    pub suppression: chrono::Duration,
    /// How long a claimed re-probe holds every other background search off
    /// before another may claim it (the re-probe may error and land nothing).
    pub reprobe_claim: chrono::Duration,
}

/// One search's answer from one indexer, as facet learning reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexerFacetSearchOutcome {
    /// A background search the indexer answered completely with nothing usable.
    Empty,
    /// Any search the indexer answered with at least one usable result.
    Usable,
}

/// What one recorded outcome did to an indexer's facet state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexerFacetTransition {
    Unchanged,
    /// Another distinct empty title, still under the threshold.
    StreakAdvanced {
        streak: usize,
    },
    /// The indexer is now left out of background searches for the facet.
    Suppressed {
        streak: usize,
        until: DateTime<Utc>,
    },
    /// A usable result reset the streak and lifted any suppression.
    Cleared {
        streak: usize,
        was_suppressed: bool,
    },
}

/// One indexer's learned emptiness for one media facet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexerFacetLearningState {
    /// Distinct titles in a row whose background searches came back empty,
    /// oldest first. Never longer than the policy threshold.
    pub empty_title_ids: Vec<String>,
    /// Set from the moment the threshold is reached until a usable result.
    /// Background searches skip the indexer for the facet before this
    /// instant; after it, one claimed re-probe may ask.
    pub suppressed_until: Option<DateTime<Utc>>,
    /// When the current re-probe was claimed.
    pub reprobe_claimed_at: Option<DateTime<Utc>>,
    /// Compare-and-set token for the stored row.
    pub revision: i64,
}

impl IndexerFacetLearningState {
    pub fn streak(&self) -> usize {
        self.empty_title_ids.len()
    }

    /// Until when background searches leave the indexer out of the facet:
    /// the suppression window, then a live re-probe claim. `None` once a
    /// background search may ask.
    pub fn held_until(
        &self,
        now: DateTime<Utc>,
        policy: IndexerFacetLearningPolicy,
    ) -> Option<DateTime<Utc>> {
        let until = self.suppressed_until?;
        if until > now {
            return Some(until);
        }
        self.reprobe_claimed_at
            .filter(|claimed_at| *claimed_at >= until)
            .map(|claimed_at| claimed_at + policy.reprobe_claim)
            .filter(|claim_until| *claim_until > now)
    }

    /// The state after claiming the re-probe, or `None` when the indexer is
    /// not suppressed, its window is still open, or another claim is live.
    pub fn claim_reprobe(
        &self,
        now: DateTime<Utc>,
        policy: IndexerFacetLearningPolicy,
    ) -> Option<Self> {
        if self.suppressed_until.is_none() || self.held_until(now, policy).is_some() {
            return None;
        }
        Some(Self {
            reprobe_claimed_at: Some(now),
            ..self.clone()
        })
    }

    /// The state after one outcome for `title_id`, `None` when nothing
    /// changes. A usable result clears everything. An empty one adds a
    /// distinct title to the streak and suppresses at the threshold; once
    /// suppressed, an empty answer after the window (the re-probe)
    /// suppresses again for a full window.
    pub fn apply_outcome(
        &self,
        title_id: &str,
        outcome: IndexerFacetSearchOutcome,
        now: DateTime<Utc>,
        policy: IndexerFacetLearningPolicy,
    ) -> (Option<Self>, IndexerFacetTransition) {
        match outcome {
            IndexerFacetSearchOutcome::Usable => {
                if self.empty_title_ids.is_empty() && self.suppressed_until.is_none() {
                    return (None, IndexerFacetTransition::Unchanged);
                }
                (
                    Some(Self {
                        revision: self.revision,
                        ..Self::default()
                    }),
                    IndexerFacetTransition::Cleared {
                        streak: self.streak(),
                        was_suppressed: self.suppressed_until.is_some(),
                    },
                )
            }
            IndexerFacetSearchOutcome::Empty => {
                if let Some(until) = self.suppressed_until {
                    if until > now {
                        return (None, IndexerFacetTransition::Unchanged);
                    }
                    let until = now + policy.suppression;
                    return (
                        Some(Self {
                            suppressed_until: Some(until),
                            reprobe_claimed_at: None,
                            ..self.clone()
                        }),
                        IndexerFacetTransition::Suppressed {
                            streak: self.streak(),
                            until,
                        },
                    );
                }
                if self.empty_title_ids.iter().any(|id| id == title_id) {
                    return (None, IndexerFacetTransition::Unchanged);
                }
                let mut next = self.clone();
                next.empty_title_ids.push(title_id.to_string());
                let streak = next.streak();
                if streak >= policy.empty_title_threshold.max(1) {
                    let until = now + policy.suppression;
                    next.suppressed_until = Some(until);
                    next.reprobe_claimed_at = None;
                    (
                        Some(next),
                        IndexerFacetTransition::Suppressed { streak, until },
                    )
                } else {
                    (
                        Some(next),
                        IndexerFacetTransition::StreakAdvanced { streak },
                    )
                }
            }
        }
    }
}

#[async_trait]
pub trait QualityProfileRepository: Send + Sync {
    async fn list_quality_profiles(
        &self,
        scope: &str,
        scope_id: Option<String>,
    ) -> AppResult<Vec<QualityProfile>>;
    async fn replace_quality_profiles(
        &self,
        scope: &str,
        scope_id: Option<String>,
        profiles: Vec<QualityProfile>,
    ) -> AppResult<()>;
}

#[async_trait]
pub trait ReleaseAttemptRepository: Send + Sync {
    /// Record one download attempt.
    ///
    /// The source hint is usually the indexer download URL, which carries the
    /// operator's indexer key. Callers pass the live URL they fetched from;
    /// the attempt row is history, never a fetch source, so the credential is
    /// dropped here before the row is written.
    async fn record_release_attempt(
        &self,
        title_id: Option<String>,
        source_hint: Option<String>,
        source_title: Option<String>,
        outcome: ReleaseDownloadAttemptOutcome,
        error_message: Option<String>,
        source_password: Option<String>,
    ) -> AppResult<()> {
        self.insert_release_attempt(
            title_id,
            crate::url_redaction::redact_optional_url_credentials(source_hint),
            source_title,
            outcome,
            error_message,
            source_password,
        )
        .await
    }

    /// Persist an attempt exactly as given. Call
    /// [`Self::record_release_attempt`] instead, which redacts the source hint.
    async fn insert_release_attempt(
        &self,
        title_id: Option<String>,
        source_hint: Option<String>,
        source_title: Option<String>,
        outcome: ReleaseDownloadAttemptOutcome,
        error_message: Option<String>,
        source_password: Option<String>,
    ) -> AppResult<()>;

    /// Record a `pending` attempt for a submission about to be made and return
    /// its id, so the submission's outcome is written onto this row with
    /// [`Self::settle_release_attempt`] instead of leaving it pending beside a
    /// second row. `None` when the store keeps no row to settle; the caller
    /// then records the outcome as a row of its own. Redacts the source hint
    /// like [`Self::record_release_attempt`].
    async fn begin_release_attempt(
        &self,
        title_id: Option<String>,
        source_hint: Option<String>,
        source_title: Option<String>,
        source_password: Option<String>,
    ) -> AppResult<Option<String>>;

    /// Write the outcome of the submission a [`Self::begin_release_attempt`]
    /// row stands for onto that row.
    async fn settle_release_attempt(
        &self,
        attempt_id: &str,
        outcome: ReleaseDownloadAttemptOutcome,
        error_message: Option<String>,
    ) -> AppResult<()>;

    async fn list_failed_release_signatures(
        &self,
        limit: usize,
    ) -> AppResult<Vec<ReleaseDownloadFailureSignature>>;

    async fn list_failed_release_signatures_for_title(
        &self,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<crate::ReleaseDownloadFailureRecord>>;

    async fn get_latest_source_password(
        &self,
        title_id: Option<&str>,
        source_hint: Option<&str>,
        source_title: Option<&str>,
    ) -> AppResult<Option<String>>;
}

#[async_trait]
pub trait AcquisitionStateRepository: Send + Sync {
    async fn commit_successful_grab(&self, commit: &SuccessfulGrabCommit) -> AppResult<()>;
}

#[async_trait]
pub trait DownloadRegistryRepository: Send + Sync {
    /// Resolve a client observation to its canonical identity in one transaction.
    async fn resolve_observation(
        &self,
        observation: &ObservedClientJob,
    ) -> AppResult<ObservationResolution>;

    /// Load a canonical download row by its durable identifier.
    async fn load_download(&self, id: &DownloadId) -> AppResult<Option<DownloadRecord>>;

    /// Load the current client binding for a canonical download.
    async fn load_binding(&self, id: &DownloadId)
    -> AppResult<Option<DownloadClientBindingRecord>>;

    /// Reconcile the in-memory tracker against durable retirements.
    async fn ended_bindings(&self, ids: &[DownloadId]) -> AppResult<Vec<DownloadId>> {
        let mut ended = Vec::new();
        for id in ids {
            if self
                .load_binding(id)
                .await?
                .is_some_and(|binding| binding.ended_at.is_some())
            {
                ended.push(*id);
            }
        }
        Ok(ended)
    }

    /// Find a non-ended binding with an exact configured-client/type/native-item locator.
    ///
    /// Resolve the active binding for an exact locator (client id, client type
    /// and native item id).
    async fn find_active_binding_by_locator(
        &self,
        locator: &ClientJobLocator,
    ) -> AppResult<Option<DownloadClientBindingRecord>>;

    /// End an active binding; ending an already-ended or absent binding is a no-op.
    async fn end_binding(&self, id: &DownloadId) -> AppResult<()>;

    /// Whether any of these active bindings holds a durable password retry fence.
    /// Implementations without password retry support have no such fences.
    async fn bindings_have_password_retry(&self, _ids: &[DownloadId]) -> AppResult<bool> {
        Ok(false)
    }

    /// Retire one title's bindings together in stores supporting transactions.
    async fn end_bindings(&self, ids: &[DownloadId]) -> AppResult<()> {
        for id in ids {
            self.end_binding(id).await?;
        }
        Ok(())
    }

    /// End the bindings of a deleted title's downloads. Unlike
    /// [`Self::end_bindings`], a pending password retry does not preserve the
    /// binding: its fence and stored retry state are removed with it, because
    /// the title the retry would import into no longer exists.
    async fn end_bindings_for_deleted_title(&self, ids: &[DownloadId]) -> AppResult<()> {
        self.end_bindings(ids).await
    }

    /// Active bindings Scryer created by submitting a grab, created before
    /// `created_before`, whose download has never been listed or is durably missing.
    ///
    /// The absence prune works from the in-memory tracker, and only a listed
    /// job is ever tracked. A job its client dropped before the first listing
    /// therefore never reaches the prune; this is the durable side of the same
    /// question, so the poller can ask it of a client that answered. Previously
    /// observed missing attempts also return here so partial transitions can
    /// finish after restart without relying on the in-memory tracker.
    ///
    /// The default is empty so repositories with no durable bindings (the null
    /// repository, test fakes) need not implement it.
    async fn list_never_observed_submission_bindings(
        &self,
        _created_before: DateTime<Utc>,
    ) -> AppResult<Vec<DownloadClientBindingRecord>> {
        Ok(Vec::new())
    }

    /// Move a submission's active binding from `submitted` to `listed`, the
    /// job its client now lists it as, in one transaction with every row that
    /// names the job. `false`, with nothing written, when the binding is no
    /// longer the one submitted or another download holds `listed`.
    ///
    /// The default moves nothing, for repositories with no durable bindings.
    async fn move_submission_binding(
        &self,
        _id: &DownloadId,
        _submitted: &ClientJobLocator,
        _listed: &ClientJobLocator,
    ) -> AppResult<bool> {
        Ok(false)
    }

    /// Refresh the observation timestamps of already-resolved downloads.
    ///
    /// A client tick re-observes the same rows every 10 s, but a binding's
    /// `last_seen_at` only needs writing once a minute. Callers that serve the
    /// identity from a memo therefore batch the rows that actually came due
    /// and write them here, in ONE transaction, instead of entering a
    /// resolution transaction per row per tick just to discover the write is
    /// throttled away.
    ///
    /// The default is a no-op so repositories that keep no durable timestamps
    /// (the null repository, test fakes) need not implement it.
    async fn touch_observations(&self, touches: &[ObservationTouch]) -> AppResult<()> {
        let _ = touches;
        Ok(())
    }
}

/// One due freshness refresh for a download whose identity is already resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationTouch {
    pub download_id: DownloadId,
    pub observed_at: chrono::DateTime<chrono::Utc>,
}

/// The canonical row and compatibility values carried by a tracked-state update.
/// Keeping these together prevents identity state APIs from growing positional
/// argument lists as the legacy compatibility columns are retired.
pub struct IdentityTrackedStateTarget<'a> {
    pub canonical_download_id: Option<&'a DownloadId>,
    pub identity: &'a DownloadSubmissionIdentity,
    pub source_identity: Option<&'a ClientJobLocator>,
}

/// An observation transition and its scope claims, committed under the canonical
/// download lock. Expected values prevent stale observations reviving outcomes.
#[derive(Clone)]
pub struct ClientPresenceTransition {
    pub download_id: DownloadId,
    pub source: ClientJobLocator,
    pub identity: DownloadSubmissionIdentity,
    pub expected_state: Option<String>,
    pub state: scryer_domain::TrackedDownloadState,
    pub reason: Option<String>,
    pub detail: Option<String>,
    pub scopes: Vec<ClientPresenceScopeUpdate>,
    /// An import-blocked job whose client and files have both let go of it
    /// may go missing too; without this an import outcome is never replaced.
    pub release_import_blocked: bool,
}

/// A submission whose stored state is import-blocked, with the folder its
/// completed download was imported from, when an import request recorded one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportBlockedSubmission {
    pub download_id: DownloadId,
    pub source: ClientJobLocator,
    pub output_dir: Option<String>,
}

/// The most import-blocked submissions one listing pass reads.
pub const IMPORT_BLOCKED_SUBMISSIONS_PER_PASS: usize = 500;

#[derive(Clone)]
pub struct ClientPresenceScopeUpdate {
    pub previous: AcquisitionScopeState,
    pub status: AcquisitionScopeStatus,
    pub grabbed_release: String,
}

pub const DOWNLOAD_PASSWORD_RETRY_REASON: &str = "download_password_retry";
pub const DOWNLOAD_PASSWORD_REQUIRED_REASON: &str = "archive_password_required";
pub const DOWNLOAD_PASSWORD_AMBIGUOUS_REASON: &str = "archive_password_or_corruption";

/// The longest a password retry's request to the download client may run.
/// A request still unanswered after this is treated as an unknown outcome,
/// so a claim never outlives its dispatch by more than this bound.
pub const DOWNLOAD_PASSWORD_RETRY_DISPATCH_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(5 * 60);

/// Durable dispatch ownership contains no password values.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DownloadPasswordRetryClaim {
    pub download_id: DownloadId,
    pub authorized_title_id: String,
    #[serde(with = "import_retry_locator")]
    pub source: ClientJobLocator,
    pub attempt_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadPasswordRetryClaimOutcome {
    Claimed,
    Busy,
}

/// Recovery evidence is scoped to one attempt and its currently bound client job.
#[derive(Clone, Debug)]
pub struct DownloadPasswordRetryObservation {
    pub claim: DownloadPasswordRetryClaim,
    pub source: ClientJobLocator,
    pub confirmed: bool,
}

/// How long a download had been observed without progress, and where it
/// stood, when that was last written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadStallRecord {
    pub stalled_seconds: i64,
    pub bytes_done: i64,
}

#[async_trait]
pub trait DownloadSubmissionRepository: Send + Sync {
    /// The stall records of these submissions; one without a record is absent.
    async fn list_download_stall_records(
        &self,
        _download_ids: &[DownloadId],
    ) -> AppResult<std::collections::HashMap<DownloadId, DownloadStallRecord>> {
        Ok(std::collections::HashMap::new())
    }

    /// Store or clear each submission's stall record, all in one transaction.
    async fn save_download_stall_records(
        &self,
        _records: &[(DownloadId, Option<DownloadStallRecord>)],
    ) -> AppResult<()> {
        Ok(())
    }

    async fn claim_password_retry(
        &self,
        _claim: &DownloadPasswordRetryClaim,
        _password: &str,
    ) -> AppResult<DownloadPasswordRetryClaimOutcome> {
        Err(AppError::Repository(
            "durable download password retry is unavailable".into(),
        ))
    }

    /// Uncertain dispatch remains fenced; it must never be replayed automatically.
    async fn finish_password_retry(
        &self,
        _claim: &DownloadPasswordRetryClaim,
        _outcome: &crate::DownloadClientRetryOutcome,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "durable download password retry is unavailable".into(),
        ))
    }

    async fn password_retry_observation(
        &self,
        _id: &DownloadId,
    ) -> AppResult<Option<DownloadPasswordRetryObservation>> {
        Ok(None)
    }

    /// Accept only evidence fetched after reading the attempt, never a queued snapshot.
    async fn confirm_password_retry_observation(
        &self,
        _observation: &DownloadPasswordRetryObservation,
        _state: scryer_domain::DownloadQueueState,
    ) -> AppResult<bool> {
        Ok(false)
    }

    async fn set_password_candidates(
        &self,
        _id: &DownloadId,
        candidates: &crate::DownloadPasswordCandidates,
    ) -> AppResult<()> {
        if candidates.is_empty() {
            Ok(())
        } else {
            Err(AppError::Repository(
                "download password persistence is unavailable".into(),
            ))
        }
    }

    async fn password_candidates(
        &self,
        _id: &DownloadId,
    ) -> AppResult<crate::DownloadPasswordCandidates> {
        Ok(Default::default())
    }

    fn supports_durable_download_cleanup(&self) -> bool {
        false
    }

    /// After verified import, cleanup remains unresolved until an intent is
    /// completed. A legacy row awaiting intent backfill is unresolved too.
    async fn has_pending_download_cleanup(&self, _id: &DownloadId) -> AppResult<bool> {
        Ok(false)
    }
    async fn record_submission(&self, submission: DownloadSubmission) -> AppResult<()>;

    /// Persist the operator-selected routing before terminalizing a manual import.
    async fn set_download_cleanup_attribution(
        &self,
        _id: &DownloadId,
        _title_id: &str,
        _facet: &str,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn seed_download_cleanup(&self, _limit: usize) -> AppResult<()> {
        Ok(())
    }

    async fn list_due_download_cleanup(
        &self,
        _limit: usize,
    ) -> AppResult<Vec<DownloadCleanupRecord>> {
        Ok(Vec::new())
    }

    async fn claim_download_cleanup(&self, _id: &DownloadId) -> AppResult<DownloadCleanupClaim> {
        Ok(DownloadCleanupClaim::Unmanaged)
    }

    async fn checkpoint_download_cleanup_payload(
        &self,
        _id: &DownloadId,
        _checkpoint: &str,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn finish_download_cleanup(
        &self,
        _id: &DownloadId,
        _outcome: &str,
        _complete: bool,
        _retry_seconds: i64,
        _history_offset: usize,
        _error: Option<&str>,
    ) -> AppResult<()> {
        Ok(())
    }

    /// Settle cleanup locally when its title is explicitly deleted.
    async fn abandon_title_download_cleanup(&self, ids: &[DownloadId]) -> AppResult<()> {
        for id in ids {
            if self.has_pending_download_cleanup(id).await? {
                self.finish_download_cleanup(
                    id,
                    "cleanup_abandoned",
                    true,
                    0,
                    0,
                    Some("title deleted; the client entry is left for the operator"),
                )
                .await?;
            }
        }
        Ok(())
    }

    /// The most recent downloads whose durable tracked state is terminal
    /// (imported / failed / ignored), newest first, capped at `limit`.
    ///
    /// Download history is projected from the live client snapshot, which is
    /// only as durable as the client's own list: rTorrent (among others) evicts
    /// finished jobs, and an imported download then disappeared from history
    /// entirely. These rows are merged into that projection so a finished grab
    /// stays visible once the client forgets it.
    ///
    /// Terminality is read the same way `bound_download_is_terminal_tx` reads
    /// it — the canonical identity state first, then the submission's
    /// `tracked_state` — so this cannot drift into a parallel notion of "done".
    /// Defaults to empty so a store without the query simply contributes no
    /// durable rows.
    async fn list_terminal_download_history_rows(
        &self,
        _limit: usize,
    ) -> AppResult<Vec<TerminalDownloadHistoryRow>> {
        Ok(Vec::new())
    }

    /// The grab-time infohash of a submission for this title whose release
    /// title normalizes to `normalized_release_name`, when one was recorded.
    ///
    /// The import-rejection path keys its blocklist row on this: a release
    /// rejected on content is equally bad under any name, and the infohash is
    /// the content identity. Name normalization happens in Rust (never SQL) so
    /// the two engines cannot drift; matching any submission suffices because
    /// one release name means one release means one hash. Defaults to `None`
    /// so a store without the lookup degrades to a name-only block.
    async fn find_info_hash_for_title_release(
        &self,
        _title_id: &str,
        _normalized_release_name: &str,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    /// Persist a submit whose client may have accepted the mutation but did
    /// not return a native item identifier.
    async fn record_ambiguous_submission(&self, submission: DownloadSubmission) -> AppResult<()>;

    /// Durably record a grab's intent before its mutation is sent to a client:
    /// title, facet, purpose, scope and release, under the grab's pre-allocated
    /// download id, with the client item still unknown. A job the client
    /// finishes before its answer arrives then resolves to this intent, and
    /// acceptance completes the same row through
    /// [`Self::record_submission_with_identity`]. Defaults to recording nothing
    /// for stores without canonical identity rows.
    async fn record_pending_submission(&self, _submission: DownloadSubmission) -> AppResult<()> {
        Ok(())
    }

    /// Remove an intent recorded by [`Self::record_pending_submission`] after
    /// the client definitively refused the grab, so it never holds the title
    /// or its scope. An intent a client job has already bound is kept.
    async fn withdraw_pending_submission(&self, _download_id: &DownloadId) -> AppResult<()> {
        Ok(())
    }

    async fn record_submission_identity(
        &self,
        _identity: &ClientJobLocator,
        _submission_identity: &DownloadSubmissionIdentity,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn record_submission_with_identity(
        &self,
        submission: DownloadSubmission,
        submission_identity: DownloadSubmissionIdentity,
        seed_goals: Option<PersistedSeedGoals>,
    ) -> AppResult<CanonicalDownloadIdentityDisposition>;

    async fn record_submission_actor_snapshot(
        &self,
        _identity: &ClientJobLocator,
        _actor: DownloadSubmissionActorSnapshot,
    ) -> AppResult<()> {
        Ok(())
    }

    /// Keep the long file names a grab's NZB or torrent carried with its
    /// submission row.
    async fn record_grabbed_file_names(
        &self,
        _canonical_download_id: &DownloadId,
        _names: &[crate::GrabbedFileName],
    ) -> AppResult<()> {
        Ok(())
    }

    /// The long file names kept for the grab behind this client job: its
    /// active binding's submission, else the submission recorded for the job.
    async fn grabbed_file_names(
        &self,
        _identity: &ClientJobLocator,
    ) -> AppResult<Vec<crate::GrabbedFileName>> {
        Ok(Vec::new())
    }

    /// Read the goals a torrent was grabbed under, by download-client identity.
    async fn get_seed_goals(
        &self,
        _identity: &ClientJobLocator,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        Ok(None)
    }

    /// Prefer the canonical submission row when available, then retain the
    /// legacy source-identity lookup as a fallback.
    async fn get_seed_goals_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        self.get_seed_goals(identity).await
    }

    /// Read the goals a torrent was grabbed under, by observed info hash — the
    /// only key a Tier-B evaluator has when it is walking client items.
    async fn find_seed_goals_by_info_hash(
        &self,
        _info_hash: &str,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        Ok(None)
    }

    /// Batch form of `get_seed_goals`, for the queue projection: it needs the
    /// goals behind every visible torrent on every refresh, and one query per
    /// row would put the poll cadence on a per-item round trip. The default
    /// falls back to the single-row read so no implementor is forced to
    /// reimplement it.
    async fn list_seed_goals_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<(ClientJobLocator, PersistedSeedGoals)>> {
        let mut out = Vec::new();
        for identity in client_items {
            if let Some(goals) = self.get_seed_goals(identity).await? {
                out.push((identity.clone(), goals));
            }
        }
        Ok(out)
    }

    async fn get_submission_actor_snapshot(
        &self,
        _identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmissionActorSnapshot>> {
        Ok(None)
    }

    async fn find_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>>;

    /// Every grab recorded for one client job, newest first. A client that
    /// names its jobs by torrent hash gives a second grab of the same torrent
    /// the job id of the first, so a job can carry grabs of several titles.
    /// Bounded: a job with more grabs than the store's limit keeps the newest.
    async fn list_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(self
            .find_by_client_item_id(identity)
            .await?
            .into_iter()
            .collect())
    }

    /// Prefer the canonical submission row when its download id is already
    /// known, then retain the legacy source-identity lookup as a fallback.
    async fn find_by_client_item_id_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>> {
        self.find_by_client_item_id(identity).await
    }

    async fn find_by_canonical_download_id(
        &self,
        _download_id: &DownloadId,
    ) -> AppResult<Option<DownloadSubmission>> {
        Ok(None)
    }

    async fn find_by_download_id(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_id: &str,
    ) -> AppResult<Option<DownloadSubmission>> {
        Ok(self
            .list_by_download_id(client_id, client_type, download_id)
            .await?
            .into_iter()
            .next())
    }

    async fn list_by_download_id(
        &self,
        _client_id: Option<&str>,
        _client_type: &str,
        _download_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(Vec::new())
    }

    /// Prefer the canonical submission row when available, then retain the
    /// legacy client-and-download-id query as a fallback.
    async fn list_by_download_id_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        client_id: Option<&str>,
        client_type: &str,
        download_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        self.list_by_download_id(client_id, client_type, download_id)
            .await
    }

    async fn get_submission_identity(
        &self,
        _identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmissionIdentity>> {
        Ok(None)
    }

    async fn record_identity_tracked_state(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
        _tracked_state: &str,
        _reason: Option<&str>,
        _detail: Option<&str>,
    ) -> AppResult<()> {
        Ok(())
    }

    /// Record durable state for an identity, carrying the canonical download
    /// id when the caller already resolved the observation.
    async fn record_identity_tracked_state_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
        tracked_state: &str,
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<()> {
        self.record_identity_tracked_state(identity, source_identity, tracked_state, reason, detail)
            .await
    }

    /// Upsert the durable identity tracked state, returning the previous
    /// state. When the previous state is listed in `preserve_previous` the
    /// row is left untouched and that state is returned — this is how a
    /// terminal outcome (imported/failed) survives a later ignore attempt.
    async fn upsert_identity_tracked_state_returning_previous(
        &self,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
        tracked_state: &str,
        preserve_previous: &[&str],
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<Option<String>> {
        let previous = self
            .get_identity_tracked_state(identity, source_identity)
            .await?;
        if let Some(previous) = previous
            .as_deref()
            .filter(|previous| preserve_previous.contains(previous))
        {
            return Ok(Some(previous.to_string()));
        }
        self.record_identity_tracked_state(
            identity,
            source_identity,
            tracked_state,
            reason,
            detail,
        )
        .await?;
        Ok(previous)
    }

    /// Submissions whose stored state is import-blocked, in download id
    /// order after `after`, at most `limit`, each with the folder its latest
    /// import request named.
    async fn list_import_blocked_submissions(
        &self,
        _after: Option<&DownloadId>,
        _limit: usize,
    ) -> AppResult<Vec<ImportBlockedSubmission>> {
        Ok(Vec::new())
    }

    /// Atomically apply a missing/reappearance observation, including scope CAS
    /// updates. False means another workflow outcome superseded the observation.
    async fn transition_client_presence(
        &self,
        _transition: &ClientPresenceTransition,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "client presence transitions are unsupported by this repository".into(),
        ))
    }

    /// Canonical-aware variant of the durable tracked-state upsert.
    async fn upsert_identity_tracked_state_for_download_returning_previous(
        &self,
        target: IdentityTrackedStateTarget<'_>,
        tracked_state: &str,
        preserve_previous: &[&str],
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<Option<String>> {
        self.upsert_identity_tracked_state_returning_previous(
            target.identity,
            target.source_identity,
            tracked_state,
            preserve_previous,
            reason,
            detail,
        )
        .await
    }

    async fn get_identity_tracked_state(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    /// Read by canonical id when it is available; implementations retain the
    /// legacy identity-key lookup for callers that do not have one.
    async fn get_identity_tracked_state_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        self.get_identity_tracked_state(identity, source_identity)
            .await
    }

    /// Remove every durable tracked-state row recorded against these
    /// canonical downloads, returning how many rows went. Retiring a deleted
    /// title's downloads uses this so a later observation of the same client
    /// item cannot revive the dead download's terminal state.
    async fn delete_identity_tracked_states_for_downloads(
        &self,
        _download_ids: &[DownloadId],
    ) -> AppResult<u32> {
        Ok(0)
    }

    async fn get_identity_tracked_state_reason(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn get_identity_tracked_state_reason_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        self.get_identity_tracked_state_reason(identity, source_identity)
            .await
    }

    async fn get_identity_tracked_state_detail(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn get_identity_tracked_state_detail_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        self.get_identity_tracked_state_detail(identity, source_identity)
            .await
    }

    async fn list_identity_tracked_states_for_client_items(
        &self,
        _client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<(ClientJobLocator, String)>> {
        Ok(Vec::new())
    }

    /// Batch lookup that uses canonical identity for entries that have one and
    /// keeps the legacy client-item lookup for entries that do not.
    async fn list_identity_tracked_states_for_client_items_with_download_ids(
        &self,
        client_items: &[(ClientJobLocator, Option<DownloadId>)],
    ) -> AppResult<Vec<(ClientJobLocator, String)>> {
        let mut states = Vec::new();
        for (source_identity, canonical_download_id) in client_items {
            let identity = self
                .get_submission_identity(source_identity)
                .await?
                .unwrap_or_default();
            if let Some(state) = self
                .get_identity_tracked_state_for_download(
                    canonical_download_id.as_ref(),
                    &identity,
                    Some(source_identity),
                )
                .await?
            {
                states.push((source_identity.clone(), state));
            }
        }
        Ok(states)
    }

    async fn list_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<DownloadSubmission>>;

    async fn list_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadSubmission>>;

    /// `list_for_title` for many titles at once. Returns a flat list (each
    /// submission carries `title_id`); callers group by that field. The
    /// default fans out to `list_for_title`; SQL stores override with chunked
    /// `IN` queries, so callers may pass a selection of any size.
    async fn list_for_titles(&self, title_ids: &[String]) -> AppResult<Vec<DownloadSubmission>> {
        let mut submissions = Vec::new();
        for title_id in title_ids {
            submissions.extend(self.list_for_title(title_id).await?);
        }
        Ok(submissions)
    }

    /// The submissions whose client item id is one of `item_ids`, whatever
    /// their client or title, newest submission first. For a caller that
    /// holds item ids without a client type. SQL stores read them through the
    /// item-id index, so callers may pass a selection of any size. There is
    /// no default: the failed-download check finds its work through this
    /// read, so a wrapper that did not forward it would silently turn that
    /// check off.
    async fn list_for_client_item_ids(
        &self,
        item_ids: &[String],
    ) -> AppResult<Vec<DownloadSubmission>>;

    /// On-demand recovery rows for durable password retries with an active,
    /// matching client binding, including jobs absent from the native queue.
    async fn list_password_retry_recovery_submissions(&self) -> AppResult<Vec<DownloadSubmission>> {
        Ok(Vec::new())
    }

    /// Configured client ids that still hold at least one live (non-ended)
    /// client binding — that is, a download this instance is still tracking on
    /// that client.
    ///
    /// Category-filtered client reads (SABnzbd's `category=` parameter) are
    /// safe only while every live download on the client is guaranteed to be
    /// inside the filtered category. The grab-time category is not persisted
    /// anywhere, so a live download's category cannot be proved to be in the
    /// current routing set; a client that has any live download is therefore
    /// read unfiltered. Defaults to empty so a store without the query simply
    /// contributes nothing, which leaves the filter decision to routing alone.
    async fn list_client_ids_with_live_downloads(&self) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    /// List Scryer submissions for a title whose canonical client binding is
    /// still active but has not acquired a native client item identifier.
    async fn list_active_unbound_for_title(
        &self,
        _title_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(Vec::new())
    }

    /// `list_active_unbound_for_title` for many titles at once, as a flat list
    /// callers group by `title_id`. The default fans out; SQL stores override
    /// with chunked `IN` queries.
    async fn list_active_unbound_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<DownloadSubmission>> {
        let mut submissions = Vec::new();
        for title_id in title_ids {
            submissions.extend(self.list_active_unbound_for_title(title_id).await?);
        }
        Ok(submissions)
    }

    /// Every Scryer submission, across titles, whose canonical client binding
    /// is still active without a native client item and that was submitted
    /// before `submitted_before`: grab intents no client job ever confirmed,
    /// each with its submission time. Defaults to empty for stores without
    /// canonical bindings.
    async fn list_active_unbound_submitted_before(
        &self,
        _submitted_before: DateTime<Utc>,
    ) -> AppResult<Vec<crate::contracts::UnconfirmedDownloadSubmission>> {
        Ok(Vec::new())
    }

    /// End the still-active, still-unbound binding of an unconfirmed grab
    /// intent, stamping the download terminal exactly as `end_binding` does.
    /// Returns `false` without changing anything when the binding is already
    /// bound to a client job or already ended, so a job the queue observer
    /// bound in the meantime keeps its download.
    async fn release_unconfirmed_submission(&self, _download_id: &DownloadId) -> AppResult<bool> {
        Ok(false)
    }

    async fn find_by_title_and_request_signature(
        &self,
        title_id: &str,
        request_signature: &str,
        purpose: DownloadSubmissionPurpose,
        scope: &SubmissionScope,
    ) -> AppResult<Option<DownloadSubmission>>;

    async fn delete_for_title(&self, title_id: &str) -> AppResult<()>;

    /// Every submission recorded for `title_id`, whatever its client state,
    /// with the catalog references it holds. A title merge reads these to
    /// move the source title's downloads to the destination. Defaults to
    /// empty, which leaves every download to retire with the title.
    async fn list_title_download_references(
        &self,
        _title_id: &str,
    ) -> AppResult<Vec<DownloadTitleReferences>> {
        Ok(Vec::new())
    }

    /// Move one submission, its episode links and its cleanup row from the
    /// source title to the destination, in one transaction. Returns `false`
    /// when the submission no longer belongs to the source title, in which
    /// case nothing changed. Defaults to an error: a store that cannot move a
    /// download leaves it to retire with the source title.
    async fn reassign_download_to_title(
        &self,
        _reassignment: &DownloadTitleReassignment,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "this store cannot move a download to another title".into(),
        ))
    }

    /// Remove only this canonical submission; never follow a reused client locator.
    async fn delete_by_download_id(&self, _download_id: &DownloadId) -> AppResult<()> {
        Err(AppError::Repository(
            "canonical submission deletion is unsupported".into(),
        ))
    }

    async fn delete_by_client_item_id(&self, identity: &ClientJobLocator) -> AppResult<()>;

    async fn update_tracked_state(
        &self,
        identity: &ClientJobLocator,
        tracked_state: &str,
    ) -> AppResult<()>;

    async fn get_tracked_state(&self, identity: &ClientJobLocator) -> AppResult<Option<String>>;
}

#[async_trait]
pub trait ImportArtifactRepository: Send + Sync {
    async fn dashboard_import_artifacts(
        &self,
        _import_ids: &[String],
        _episode_ids: &[String],
    ) -> AppResult<Vec<crate::DashboardImportEvidence>> {
        Ok(Vec::new())
    }

    async fn insert_artifact(&self, artifact: ImportArtifact) -> AppResult<()>;

    /// Canonical-aware artifact writer for a completed download already
    /// resolved by the caller. Implementations that have not adopted
    /// canonical storage retain the legacy write path.
    async fn insert_artifact_for_download(
        &self,
        artifact: ImportArtifact,
        _canonical_download_id: Option<&DownloadId>,
    ) -> AppResult<()> {
        self.insert_artifact(artifact).await
    }

    async fn insert_artifacts_for_download(
        &self,
        artifacts: Vec<ImportArtifact>,
        canonical_download_id: Option<&DownloadId>,
    ) -> AppResult<()> {
        for artifact in artifacts {
            self.insert_artifact_for_download(artifact, canonical_download_id)
                .await?;
        }
        Ok(())
    }

    async fn list_by_source_identity(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<ImportArtifact>>;

    /// Canonical-first artifact history lookup with a legacy tuple fallback.
    async fn list_by_source_identity_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<ImportArtifact>> {
        self.list_by_source_identity(identity).await
    }

    async fn count_by_result_for_source_identity(
        &self,
        identity: &ClientJobLocator,
        result: &str,
    ) -> AppResult<u64>;

    /// Canonical-first artifact outcome count with a legacy tuple fallback.
    async fn count_by_result_for_source_identity_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        identity: &ClientJobLocator,
        result: &str,
    ) -> AppResult<u64> {
        self.count_by_result_for_source_identity(identity, result)
            .await
    }

    /// The import and the download-relative source path of the newest
    /// artifact that imported `media_file_id`, when both were recorded.
    async fn imported_source_for_media_file(
        &self,
        _media_file_id: &str,
    ) -> AppResult<Option<ImportedMediaFileSource>> {
        Ok(None)
    }
}

/// Where an imported library file came from in its download folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedMediaFileSource {
    pub import_id: String,
    /// The source path relative to the download folder.
    pub relative_path: String,
}

/// Outcome of the Search-specific durable job boundary. An existing accepted
/// receipt is sufficient for the action policy and deliberately does not imply
/// that historical job metadata remains retained.
#[derive(Clone, Debug)]
pub enum LifecycleSearchJobRunCreation {
    Created {
        run: Box<JobRunRecord>,
        receipt: scryer_domain::LifecycleActionJobReceipt,
    },
    Existing {
        receipt: scryer_domain::LifecycleActionJobReceipt,
    },
}

#[async_trait]
pub trait JobRunRepository: Send + Sync {
    async fn create_job_run(&self, run: &JobRunRecord) -> AppResult<JobRunRecord>;

    /// Create many runs in one write, each keeping the id it names. Returned
    /// in the order given. Stores without a batch path create them one by one.
    async fn create_job_runs(&self, runs: &[JobRunRecord]) -> AppResult<Vec<JobRunRecord>> {
        let mut created = Vec::with_capacity(runs.len());
        for run in runs {
            created.push(self.create_job_run(run).await?);
        }
        Ok(created)
    }

    /// Accept an idempotent job and its encrypted private input atomically.
    async fn accept_private_job(
        &self,
        _run: &JobRunRecord,
        _request_key: &str,
        _input: &str,
    ) -> AppResult<(JobRunRecord, bool)> {
        Err(AppError::Repository(
            "private job input storage is not configured".into(),
        ))
    }

    async fn private_job_input(&self, _run_id: &str, _actor_id: &str) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn update_private_job_input(
        &self,
        _run_id: &str,
        _actor_id: &str,
        _input: &str,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "private job input storage is not configured".into(),
        ))
    }

    /// Erase a job's private input once nothing can need it again. The
    /// idempotency receipt survives so a replayed request still finds its run.
    async fn purge_private_job_input(&self, _run_id: &str) -> AppResult<()> {
        Ok(())
    }

    async fn list_unresolved_private_jobs(&self, _job_key: JobKey) -> AppResult<Vec<JobRunRecord>> {
        Ok(Vec::new())
    }
    async fn find_private_job(
        &self,
        _actor_id: &str,
        _request_key: &str,
    ) -> AppResult<Option<JobRunRecord>> {
        Ok(None)
    }

    /// Atomically creates a policy Search job and its durable accepted receipt.
    /// A duplicate `(step key, dispatch attempt)` returns the original receipt
    /// and must never create or spawn another Search job. Implementations may
    /// retain job history independently; receipt evidence outlives pruning.
    async fn create_lifecycle_search_job_run(
        &self,
        _run: &JobRunRecord,
        _receipt: &scryer_domain::LifecycleActionJobReceipt,
    ) -> AppResult<LifecycleSearchJobRunCreation> {
        Err(AppError::Repository(
            "lifecycle Search dispatch is not configured".to_string(),
        ))
    }

    async fn update_job_run(&self, run: &JobRunRecord) -> AppResult<JobRunRecord>;

    /// Set the status of a run that has not ended, as a cancel, pause or
    /// resume does. Returns false, writing nothing, when the run has ended or
    /// does not exist. A cancelling run stays cancelling: only `Cancelling`
    /// is written over it.
    async fn update_job_run_control_status(
        &self,
        run_id: &str,
        status: JobRunStatus,
    ) -> AppResult<bool> {
        let Some(mut run) = self.get_job_run(run_id).await? else {
            return Ok(false);
        };
        if run.status.is_terminal()
            || (run.status == JobRunStatus::Cancelling && status != JobRunStatus::Cancelling)
        {
            return Ok(false);
        }
        run.status = status;
        self.update_job_run(&run).await?;
        Ok(true)
    }

    /// Store a run's typed progress, leaving everything else as it is. Does
    /// nothing once the run has ended.
    async fn update_job_run_progress(
        &self,
        run_id: &str,
        progress: &crate::JobRunProgress,
    ) -> AppResult<()> {
        let Some(mut run) = self.get_job_run(run_id).await? else {
            return Ok(());
        };
        if run.status.is_terminal() {
            return Ok(());
        }
        run.activity.progress = progress.clone();
        self.update_job_run(&run).await?;
        Ok(())
    }

    async fn get_job_run(&self, run_id: &str) -> AppResult<Option<JobRunRecord>>;

    async fn list_job_runs(
        &self,
        job_key: Option<JobKey>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>>;

    async fn list_job_runs_for_actor(
        &self,
        job_key: Option<JobKey>,
        actor_user_id: &str,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>>;

    /// One page of job runs, newest first, that `filter` keeps and that
    /// started before the `before` run (its start time and id). A database
    /// store pages in SQL; this default is for in-memory stores.
    async fn list_job_run_history(
        &self,
        filter: &crate::JobRunHistoryFilter,
        before: Option<(DateTime<Utc>, String)>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        let mut runs = self.list_job_runs(filter.job_key, usize::MAX).await?;
        runs.retain(|run| {
            filter.matches(run)
                && before.as_ref().is_none_or(|(started_at, id)| {
                    (run.started_at, run.id.as_str()) < (*started_at, id.as_str())
                })
        });
        runs.sort_by(|left, right| (right.started_at, &right.id).cmp(&(left.started_at, &left.id)));
        runs.truncate(limit);
        Ok(runs)
    }

    /// Failed runs of `job_keys` nobody dismissed, newest first, and only
    /// those `actor_user_id` started when given.
    async fn list_undismissed_failed_job_runs(
        &self,
        job_keys: &[JobKey],
        actor_user_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>>;

    /// How many runs [`Self::list_undismissed_failed_job_runs`] lists with
    /// no limit.
    async fn count_undismissed_failed_job_runs(
        &self,
        job_keys: &[JobKey],
        actor_user_id: Option<&str>,
    ) -> AppResult<u64>;

    /// Dismiss the failed runs among `run_ids`, and only those
    /// `actor_user_id` started when given. Returns how many were dismissed;
    /// an id that is not an undismissed failed run changes nothing.
    async fn dismiss_failed_job_runs(
        &self,
        run_ids: &[String],
        actor_user_id: Option<&str>,
    ) -> AppResult<u64>;

    /// Newest runs of `job_key` whose operation type is exactly
    /// `operation_type`, such as one user-defined job's runs.
    async fn list_job_runs_by_operation_type(
        &self,
        job_key: JobKey,
        operation_type: &str,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        Ok(self
            .list_job_runs(Some(job_key), limit.saturating_mul(20).max(200))
            .await?
            .into_iter()
            .filter(|run| run.operation_type == operation_type)
            .take(limit)
            .collect())
    }

    /// Stable history pages, so recovery can find unfinished work behind completed runs.
    async fn list_job_runs_by_operation_type_before(
        &self,
        job_key: JobKey,
        operation_type: &str,
        before: Option<(DateTime<Utc>, String)>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        let mut runs = self
            .list_job_runs(Some(job_key), limit.saturating_add(1))
            .await?;
        if runs.len() > limit {
            return Err(AppError::Repository(
                "This job repository does not support paginated history recovery".into(),
            ));
        }
        runs.retain(|run| {
            run.operation_type == operation_type
                && before.as_ref().is_none_or(|(started_at, id)| {
                    (run.started_at, run.id.as_str()) < (*started_at, id.as_str())
                })
        });
        runs.sort_by(|left, right| (right.started_at, &right.id).cmp(&(left.started_at, &left.id)));
        Ok(runs)
    }

    /// The newest run of each operation type recorded under `job_key`, in
    /// one read; used to show the last run of every user-defined job.
    async fn list_latest_job_run_per_operation_type(
        &self,
        _job_key: JobKey,
    ) -> AppResult<Vec<JobRunRecord>> {
        Ok(Vec::new())
    }

    /// The newest run of each key, in the order the keys are given; a key
    /// with no runs contributes nothing.
    async fn list_latest_job_run_per_job_key(
        &self,
        job_keys: &[JobKey],
    ) -> AppResult<Vec<JobRunRecord>> {
        let mut runs = Vec::with_capacity(job_keys.len());
        for job_key in job_keys {
            runs.extend(self.list_job_runs(Some(*job_key), 1).await?);
        }
        Ok(runs)
    }

    async fn list_active_job_runs(&self) -> AppResult<Vec<JobRunRecord>>;

    /// Fail every persisted run still in a non-terminal state and return the
    /// count. Runs named in `excluded_run_ids` remain running because an
    /// operating-system-owned completion step is still pending.
    async fn reconcile_interrupted_job_runs(&self, excluded_run_ids: &[String]) -> AppResult<u64>;
}

#[async_trait]
pub trait LibraryProbeRepository: Send + Sync {
    async fn get_probe_signature(&self, title_id: &str)
    -> AppResult<Option<LibraryProbeSignature>>;

    async fn upsert_probe_signature(&self, probe: &LibraryProbeSignature) -> AppResult<()>;
    async fn delete_probe_signatures_for_title_ids(&self, title_ids: &[String]) -> AppResult<u32>;
}

#[async_trait]
pub trait LibraryScanUnmatchedItemRepository: Send + Sync {
    async fn upsert_library_scan_unmatched_item(
        &self,
        item: &LibraryScanUnmatchedItem,
    ) -> AppResult<String>;

    /// `upsert_library_scan_unmatched_item` for each of `items`. The SQL
    /// store writes them in one transaction; the default writes them one by
    /// one, stopping at the first error.
    async fn upsert_library_scan_unmatched_items(
        &self,
        items: &[LibraryScanUnmatchedItem],
    ) -> AppResult<()> {
        for item in items {
            self.upsert_library_scan_unmatched_item(item).await?;
        }
        Ok(())
    }

    async fn get_library_scan_unmatched_item(
        &self,
        id: &str,
    ) -> AppResult<Option<LibraryScanUnmatchedItem>>;

    async fn delete_library_scan_unmatched_item(
        &self,
        library_id: &str,
        facet: MediaFacet,
        item_path: &str,
    ) -> AppResult<()>;

    /// `delete_library_scan_unmatched_item` for each of `item_paths`. The SQL
    /// store deletes them in one transaction, so on an error nothing is
    /// removed and a caller can replay the paths one by one. The default
    /// deletes them one by one, stopping at the first error.
    async fn delete_library_scan_unmatched_items(
        &self,
        library_id: &str,
        facet: MediaFacet,
        item_paths: &[String],
    ) -> AppResult<()> {
        for item_path in item_paths {
            self.delete_library_scan_unmatched_item(library_id, facet.clone(), item_path)
                .await?;
        }
        Ok(())
    }
    async fn delete_for_library(&self, library_id: &str) -> AppResult<u32>;
    /// Remove every row bound to `title_id`; the title they point at is gone.
    async fn delete_for_title(&self, title_id: &str) -> AppResult<u32>;

    /// Remove the pending rows bound to `title_id` whose reason is
    /// `reason`, and return how many went. Only catalog rows; no file is
    /// touched. Stores without the rows remove nothing.
    async fn delete_pending_for_title_with_reason(
        &self,
        _title_id: &str,
        _reason: crate::LibraryScanReason,
    ) -> AppResult<u32> {
        Ok(0)
    }

    /// Pending duplicate folders for one title, bounded independently of unrelated imports.
    async fn list_pending_folder_conflicts_for_title(
        &self,
        library_id: &str,
        title_id: &str,
    ) -> AppResult<Vec<LibraryScanUnmatchedItem>> {
        let mut matches = Vec::new();
        for offset in (0..250_000).step_by(1_000) {
            let page = self
                .list_library_scan_unmatched_items(
                    Some(scryer_domain::MediaFacet::Movie),
                    None,
                    Some(PendingImportStatus::Pending),
                    1_000,
                    offset,
                )
                .await?;
            let complete = page.len() < 1_000;
            matches.extend(page.into_iter().filter(|item| {
                item.library_id == library_id
                    && item.title_id.as_deref() == Some(title_id)
                    && item
                        .reason_code
                        .is(crate::LibraryScanReason::TitleAlreadyOwnsAnotherFolder)
            }));
            if complete {
                return Ok(matches);
            }
        }
        Err(AppError::validation_refused(
            crate::location::conflicts::refusal::LocationConflictRefusal::SelectionInvalid,
            "The pending-import catalog exceeds the safe discovery bound",
        ))
    }

    async fn list_library_scan_unmatched_items(
        &self,
        facet: Option<MediaFacet>,
        scan_root: Option<&str>,
        status: Option<PendingImportStatus>,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<LibraryScanUnmatchedItem>>;

    async fn count_library_scan_unmatched_items(
        &self,
        facet: Option<MediaFacet>,
        scan_root: Option<&str>,
        status: Option<PendingImportStatus>,
    ) -> AppResult<i64>;

    /// Pending movie, series and anime rows per `(library id, facet)` that
    /// still need a person: the reason code is one of
    /// `folder_ownership_reasons`, or the row is not a movie bound to a
    /// title. A row without a library counts under its facet's default
    /// library. `None` when the store cannot count in place.
    async fn count_pending_library_scan_items_requiring_action(
        &self,
        _folder_ownership_reasons: &[crate::LibraryScanReason],
    ) -> AppResult<Option<Vec<(String, MediaFacet, i64)>>> {
        Ok(None)
    }

    /// One page of `facet` rows with `status` in `library_ids` that still
    /// need a person (the predicate of
    /// [`Self::count_pending_library_scan_items_requiring_action`]), in the
    /// order of [`Self::list_library_scan_unmatched_items`], with the total
    /// that matches before paging. A row without a library belongs to its
    /// facet's default library. `None` when the store cannot page in place.
    async fn page_library_scan_items_requiring_action(
        &self,
        _facet: MediaFacet,
        _status: PendingImportStatus,
        _library_ids: &[String],
        _folder_ownership_reasons: &[crate::LibraryScanReason],
        _limit: i64,
        _offset: i64,
    ) -> AppResult<Option<(i64, Vec<LibraryScanUnmatchedItem>)>> {
        Ok(None)
    }

    /// The rows among `ids` that exist, in no particular order.
    async fn get_library_scan_unmatched_items(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<LibraryScanUnmatchedItem>> {
        let mut items = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(item) = self.get_library_scan_unmatched_item(id).await? {
                items.push(item);
            }
        }
        Ok(items)
    }

    /// Mark each `(id, updated_at)` row ignored at its `updated_at`, skipping
    /// rows already ignored. The SQL store writes them in one transaction, so
    /// on an error nothing changed and a caller can replay the rows one by
    /// one. `None` when the store cannot write them together.
    async fn ignore_library_scan_unmatched_items(
        &self,
        _rows: &[(String, String)],
    ) -> AppResult<Option<()>> {
        Ok(None)
    }
}

#[async_trait]
pub trait StagedNzbStore: Send + Sync {
    async fn create_pending_staged_nzb(
        &self,
        source_url: &str,
        title_id: Option<&str>,
    ) -> AppResult<PendingStagedNzb>;

    async fn finalize_pending_staged_nzb(
        &self,
        pending: PendingStagedNzb,
        raw_size_bytes: u64,
    ) -> AppResult<StagedNzbRef>;

    async fn delete_staged_nzb(&self, staged_nzb: &StagedNzbRef) -> AppResult<bool>;

    async fn prune_staged_nzbs_older_than(&self, older_than: DateTime<Utc>) -> AppResult<u32>;

    /// Whether [`Self::prune_staged_nzbs_older_than`] with the same cutoff
    /// would remove anything. Answering `true` is always safe: it only means
    /// the prune runs and finds out.
    async fn has_staged_nzbs_older_than(&self, _older_than: DateTime<Utc>) -> AppResult<bool> {
        Ok(true)
    }

    fn mark_artifact_active(&self, path: &Path) -> AppResult<()>;

    fn mark_artifact_inactive(&self, path: &Path) -> AppResult<()>;
}

/// A live (title, root) ownership claim held by a location operation (FR-084,
/// D7). Rows stay open until the operation releases them, so the guard survives
/// a restart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocationOwnershipClaim {
    pub operation_id: String,
    pub entity: OwnedEntity,
    pub acquired_at: DateTime<Utc>,
}

/// The state and counters one checkpoint boundary writes back to the operation
/// row. Grouped so a progress write is one statement, not a field-by-field
/// scatter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocationOperationProgress {
    pub operation_id: String,
    pub state: LocationOperationState,
    pub counters: LocationOperationCounters,
    /// Files that could only be proven at the quick floor (FR-042/043).
    pub verification_fallback_count: i64,
    /// Failure or warning explanation for Activity; `None` leaves the stored
    /// value untouched only when `clear_detail` is false.
    pub detail: Option<String>,
    /// Clear a stored detail that no longer applies.
    pub clear_detail: bool,
    /// Why the operation stopped short; travels with `detail` and is cleared
    /// with it, so a code never outlives the explanation it belongs to.
    pub reason_code: Option<LocationReasonCode>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// Persistence for location operations (D5, migration 0218): the operation row,
/// its per-title checkpoints, its per-file verification records, and the
/// ownership registry the concurrency guard reads.
///
/// The runner in [`crate::location::executor`] is the only writer of operation
/// state; the guard in [`crate::location::ownership_guard`] is the only reader
/// of the ownership rows outside the runner.
#[async_trait]
pub trait LocationOperationRepository: Send + Sync {
    /// Bounded ownership evidence for automatic recovery; unsupported stores fail closed.
    async fn recovery_catalog(
        &self,
    ) -> AppResult<crate::location::title_folder_recovery::RecoveryCatalog> {
        Err(AppError::Repository(
            "title folder recovery storage is not configured".into(),
        ))
    }
    async fn reserve_recovery_staging(
        &self,
        _operation_id: &str,
        _file: &crate::location::title_folder_recovery::RecoveryFile,
        _staging_path: &str,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "recovery staging storage is not configured".into(),
        ))
    }
    async fn recovery_staging_paths(&self, _operation_id: &str) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "recovery staging storage is not configured".into(),
        ))
    }
    async fn replace_recovery_plan(&self, _operation_id: &str, _plan_json: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "recovery replanning is not configured".into(),
        ))
    }
    async fn recovery_committed(&self, _operation_id: &str) -> AppResult<bool> {
        Ok(false)
    }
    async fn commit_title_folder_recovery(
        &self,
        _operation_id: &str,
        _plan: &crate::location::title_folder_recovery::RecoveryPlan,
        _event: &scryer_domain::NewDomainEvent,
    ) -> AppResult<Option<scryer_domain::DomainEvent>> {
        Err(AppError::Repository(
            "title folder recovery storage is not configured".into(),
        ))
    }

    async fn save_file_resolution(
        &self,
        _record: &crate::location::resolution::FileResolution,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "file resolution storage is not configured".into(),
        ))
    }

    async fn file_resolutions_for_sources(
        &self,
        operation_id: &str,
        title_id: &str,
        sources: &[String],
    ) -> AppResult<Vec<crate::location::resolution::FileResolution>> {
        Ok(self
            .file_resolutions(operation_id, title_id)
            .await?
            .into_iter()
            .filter(|row| sources.contains(&row.source_path))
            .collect())
    }
    async fn file_resolutions(
        &self,
        _operation_id: &str,
        _title_id: &str,
    ) -> AppResult<Vec<crate::location::resolution::FileResolution>> {
        Ok(Vec::new())
    }
    async fn allocate_transfer_generation(&self) -> AppResult<i64> {
        Ok(1)
    }
    async fn transfer_high_water(&self, _operation_id: &str) -> AppResult<i64> {
        Ok(0)
    }
    async fn transfer_titles_initialized(&self, _operation_id: &str) -> AppResult<bool> {
        Ok(false)
    }
    async fn mark_transfer_titles_initialized(&self, _operation_id: &str) -> AppResult<()> {
        Ok(())
    }
    async fn save_transfer_high_water(
        &self,
        _operation_id: &str,
        _basis_points: i64,
    ) -> AppResult<()> {
        Ok(())
    }
    /// Seed missing summaries without overwriting checkpoints on resume.
    /// Persistent stores override this with bounded bulk inserts.
    async fn seed_transfer_titles(
        &self,
        operation_id: &str,
        titles: &[crate::location::live::TransferTitle],
    ) -> AppResult<()> {
        for title in titles {
            if self
                .transfer_title(operation_id, &title.title_id)
                .await?
                .is_none()
            {
                self.upsert_transfer_title(operation_id, title).await?;
            }
        }
        Ok(())
    }

    async fn upsert_transfer_title(
        &self,
        _operation_id: &str,
        _title: &crate::location::live::TransferTitle,
    ) -> AppResult<()> {
        Ok(())
    }
    /// Overwrite several summaries at once. Persistent stores override this
    /// with bounded bulk writes.
    async fn upsert_transfer_titles(
        &self,
        operation_id: &str,
        titles: &[crate::location::live::TransferTitle],
    ) -> AppResult<()> {
        for title in titles {
            self.upsert_transfer_title(operation_id, title).await?;
        }
        Ok(())
    }
    async fn transfer_title_page(
        &self,
        _operation_id: &str,
        _offset: i64,
        _limit: i64,
    ) -> AppResult<Vec<crate::location::live::TransferTitle>> {
        Ok(Vec::new())
    }
    async fn transfer_title_count(&self, _operation_id: &str) -> AppResult<i64> {
        Ok(0)
    }
    async fn transfer_title(
        &self,
        _operation_id: &str,
        _title_id: &str,
    ) -> AppResult<Option<crate::location::live::TransferTitle>> {
        Ok(None)
    }

    /// Persists a confirmed operation. `plan_json` is the serialized plan the
    /// user confirmed, kept so a resumed run does not have to rebuild it.
    async fn create_location_operation(
        &self,
        operation: &LocationOperation,
        plan_json: Option<&str>,
    ) -> AppResult<()>;

    async fn get_location_operation(
        &self,
        operation_id: &str,
    ) -> AppResult<Option<LocationOperation>>;

    async fn get_location_operation_plan_json(
        &self,
        operation_id: &str,
    ) -> AppResult<Option<String>>;

    /// Every operation in a non-terminal state, oldest first: what restart
    /// resume walks (FR-033).
    async fn list_active_location_operations(&self) -> AppResult<Vec<LocationOperation>>;

    async fn update_location_operation_progress(
        &self,
        progress: &LocationOperationProgress,
    ) -> AppResult<()>;

    /// Points the operation at the Activity job run for its *current* execution
    /// (FR-091).
    ///
    /// A start writes the column through
    /// [`LocationOperationRepository::create_location_operation`]; only a resume
    /// needs this, because every resumed attempt gets its own run and the
    /// operation names the latest one.
    async fn set_location_operation_job_run(
        &self,
        operation_id: &str,
        job_run_id: &str,
    ) -> AppResult<()>;

    /// Records a cancel request (FR-092). Returns false when the operation is
    /// already terminal, so a late cancel cannot resurrect a finished run.
    async fn request_location_operation_cancel(&self, operation_id: &str) -> AppResult<bool>;

    /// Reopens a `failed` or `canceled` operation so the runner can walk its
    /// plan again: the row goes back to `queued` with its failure explanation,
    /// reason code, completion instant, and cancel request cleared, and every
    /// `failed` title checkpoint goes back to `pending` (settled titles and
    /// verified files are untouched, so nothing is repeated). Returns false
    /// when the operation is not in one of those two states, so a retry cannot
    /// reopen a finished or a live run.
    async fn reopen_location_operation(&self, operation_id: &str) -> AppResult<bool>;

    /// Whether a cancel has been requested. Read at every title boundary, so a
    /// cancel issued by another process is honored.
    async fn location_operation_cancel_requested(&self, operation_id: &str) -> AppResult<bool>;

    /// Writes a title's checkpoint. Called on every title state transition; the
    /// row is the unit a resume restarts from (FR-092).
    async fn upsert_location_title_checkpoint(&self, checkpoint: &TitleCheckpoint)
    -> AppResult<()>;

    /// Checkpoints in plan order.
    async fn list_location_title_checkpoints(
        &self,
        operation_id: &str,
    ) -> AppResult<Vec<TitleCheckpoint>>;

    /// Persists one file's verification outcome. Idempotent on
    /// (operation, destination path) — the 0206 unique index — so a resumed
    /// operation re-recording a file cannot duplicate its history.
    async fn record_location_file_verification(
        &self,
        record: &FileVerificationRecord,
    ) -> AppResult<()>;

    /// Persists several files' verification outcomes together, all or none.
    /// Same idempotence as [`Self::record_location_file_verification`]; a
    /// store that cannot write them in one transaction records them in order.
    async fn record_location_file_verifications(
        &self,
        records: &[FileVerificationRecord],
    ) -> AppResult<()> {
        for record in records {
            self.record_location_file_verification(record).await?;
        }
        Ok(())
    }

    async fn location_file_verifications_for_paths(
        &self,
        operation_id: &str,
        title_id: &str,
        paths: &[String],
    ) -> AppResult<Vec<FileVerificationRecord>> {
        Ok(self
            .list_location_file_verifications(operation_id, Some(title_id))
            .await?
            .into_iter()
            .filter(|record| paths.contains(&record.destination_path))
            .collect())
    }

    async fn list_location_file_verifications(
        &self,
        operation_id: &str,
        title_id: Option<&str>,
    ) -> AppResult<Vec<FileVerificationRecord>>;

    /// Destination paths this operation already proved for `title_id`. Resume
    /// reads this and never re-copies or re-verifies them (FR-092).
    async fn verified_destination_paths(
        &self,
        operation_id: &str,
        title_id: &str,
    ) -> AppResult<BTreeSet<String>>;

    /// Claims every entity for the operation, or reports the conflicts and
    /// claims nothing (FR-084). All-or-nothing: a partially owned operation
    /// could interleave with the operation holding the rest.
    async fn claim_location_operation_ownership(
        &self,
        operation_id: &str,
        entities: &[OwnedEntity],
    ) -> AppResult<LocationOwnershipOutcome>;

    /// Releases every claim the operation holds, returning how many were open.
    async fn release_location_operation_ownership(&self, operation_id: &str) -> AppResult<u64>;

    /// The operation currently holding `entity`, if any. The choke-point query
    /// behind the guard (T016).
    async fn location_ownership_holder(&self, entity: &OwnedEntity) -> AppResult<Option<String>>;

    /// [`Self::location_ownership_holder`] for each of `entities`, in order.
    /// The default fans out; SQL stores override with one read.
    async fn location_ownership_holders(
        &self,
        entities: &[OwnedEntity],
    ) -> AppResult<Vec<Option<String>>> {
        let mut holders = Vec::with_capacity(entities.len());
        for entity in entities {
            holders.push(self.location_ownership_holder(entity).await?);
        }
        Ok(holders)
    }

    /// Every open claim, for the in-process guard cache and diagnostics.
    async fn list_location_ownership_claims(&self) -> AppResult<Vec<LocationOwnershipClaim>>;
}

/// Result of an ownership claim attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocationOwnershipOutcome {
    /// Every requested entity is now owned by the operation.
    Claimed,
    /// At least one entity is owned by another operation; nothing was claimed.
    Conflict(Vec<OwnershipConflict>),
}

impl LocationOwnershipOutcome {
    pub fn is_claimed(&self) -> bool {
        matches!(self, Self::Claimed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportRetryClaimOutcome {
    Claimed,
    Busy,
}
impl ImportRetryClaimOutcome {
    pub fn is_claimed(self) -> bool {
        self == Self::Claimed
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportRetryFinishOutcome {
    Finalized,
    Superseded,
}
impl ImportRetryFinishOutcome {
    pub fn is_finalized(self) -> bool {
        self == Self::Finalized
    }
}

/// Durable ownership of a completed-source retry, retained until reconciliation finishes.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ImportRetryClaim {
    pub download_id: DownloadId,
    pub import_id: String,
    pub attempt_id: String,
    pub started_at: DateTime<Utc>,
    #[serde(with = "import_retry_locator")]
    pub source: ClientJobLocator,
    pub previous_result_json: Option<String>,
}

mod import_retry_locator {
    use super::ClientJobLocator;
    use serde::{Deserialize, Serialize};

    pub fn serialize<S: serde::Serializer>(
        source: &ClientJobLocator,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        (&source.client_id, &source.client_type, &source.item_id).serialize(serializer)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<ClientJobLocator, D::Error> {
        let (client, kind, item) = <(Option<String>, String, String)>::deserialize(deserializer)?;
        Ok(ClientJobLocator::new(client.as_deref(), &kind, &item))
    }
}

pub const IMPORT_RETRY_TRACKED_STATE_REASON: &str = "import_retry_recovery";

/// Reason stored with an `import_pending` identity state whose detail holds
/// the download's stalled-pass count, so the count survives a restart. Such a
/// row records a counter, not an import outcome: a client that drops the job
/// still makes it missing.
pub const STALLED_IMPORT_PASSES_TRACKED_STATE_REASON: &str = "import_stalled_passes";

/// Import payload key recording why an import holds its sources, beside the
/// `archive_processing_pending` flag. It only ever annotates a hold.
pub const ARCHIVE_HOLD_REASON_PAYLOAD_KEY: &str = "archive_processing_hold_reason";

/// Import payload key set when an operator's release cleared the hold, so an
/// interrupted release can be told apart from an import that never held.
pub const ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY: &str = "archive_processing_released";

/// Import payload key set on a disc import before its disc job is queued:
/// the job reads the disc download, and the import places a file copied from
/// it. While any import of a download carries it, no cleanup removes the
/// download, its client entry or its files; only the operator's own removal
/// does. Nothing clears it, and an operator's release of held sources is
/// refused for it. [`DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY`] beside it ends the
/// hold and leaves the mark.
pub const DISC_DOWNLOAD_KEPT_PAYLOAD_KEY: &str = "disc_download_kept";

/// Import payload key set beside [`DISC_DOWNLOAD_KEPT_PAYLOAD_KEY`] once the
/// copied title is in the library and the quality profile deletes originals.
/// The download is then cleaned up as any imported download is: the client's
/// "Remove completed" and the seeding gate still decide. A requeue or a new
/// copy of the import drops it, which holds the download again.
pub const DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY: &str = "disc_download_released";

/// Import payload key set when the client job's data is kept because another
/// import of the job keeps a disc download. It holds the download as
/// [`DISC_DOWNLOAD_KEPT_PAYLOAD_KEY`] does and outlives the import it came
/// from, but does not make this import a disc import. Nothing clears it.
pub const CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY: &str = "client_job_keeps_disc_download";

/// Whether an import payload holds a disc download against every cleanup:
/// for the import's own disc copy, or for another import of the client job.
/// Every decision to keep or remove a download asks this one.
pub fn disc_download_held(payload: &serde_json::Value) -> bool {
    own_disc_download_held(payload) || client_job_keeps_disc(payload)
}

/// Whether the import is a disc import that still holds its download for its
/// own copy. Says nothing about whether the download may be removed; that is
/// [`disc_download_held`].
pub fn own_disc_download_held(payload: &serde_json::Value) -> bool {
    payload[DISC_DOWNLOAD_KEPT_PAYLOAD_KEY].as_bool() == Some(true)
        && payload[DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY].as_bool() != Some(true)
}

/// Whether the import carries [`CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY`].
pub fn client_job_keeps_disc(payload: &serde_json::Value) -> bool {
    payload[CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY].as_bool() == Some(true)
}

/// Import payload key set when the download's file turned out to be the
/// library file itself. While any import of a download carries it, the
/// download's client entry is removed without its data.
pub const LIBRARY_HOLDS_PAYLOAD_KEY: &str = "library_holds_download_payload";

/// Import payload key listing the download files an import left on a library
/// file without telling whether the two are one entry: the cheap reads could
/// not tell, and the test that can renames the download's file for a moment,
/// which an import that keeps its source never does. Each entry is an
/// [`UnsettledLibraryFile`]. A cleanup about to remove the download's data
/// settles them first; an import without the key has nothing to settle.
pub const LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY: &str = "library_file_unsettled";

/// A download file an import found on a library file without telling whether
/// the two are one entry, as [`LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY`] records it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct UnsettledLibraryFile {
    /// The download's file.
    pub source_path: String,
    /// The library file found at the import's destination.
    pub library_path: String,
}

impl UnsettledLibraryFile {
    pub fn new(source: &std::path::Path, library_path: &std::path::Path) -> Self {
        Self {
            source_path: crate::stored_paths::path_to_stored_string(source),
            library_path: crate::stored_paths::path_to_stored_string(library_path),
        }
    }

    /// The download's file, decoded from its stored form.
    pub fn source(&self) -> std::path::PathBuf {
        crate::stored_paths::stored_path_to_path_buf(&self.source_path)
    }

    /// The library file, decoded from its stored form.
    pub fn library(&self) -> std::path::PathBuf {
        crate::stored_paths::stored_path_to_path_buf(&self.library_path)
    }

    /// The entries an import payload records, skipping any that do not read.
    pub fn from_payload(payload: &serde_json::Value) -> Vec<Self> {
        payload[LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY]
            .as_array()
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|entry| <Self as serde::Deserialize>::deserialize(entry).ok())
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// What the imports of one client job say about its files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DownloadImportSources {
    /// An import still holds the download's sources, so nothing is removed.
    pub held: bool,
    /// An import found that the download's file is the library file, so the
    /// client entry may go but never its data.
    pub library_holds_payload: bool,
    /// Download files an import left on library files without telling
    /// whether each is the library file itself.
    pub library_file_unsettled: Vec<UnsettledLibraryFile>,
}

impl DownloadImportSources {
    /// Add what one import's payload says. An answer only ever holds more.
    pub fn add_payload(&mut self, payload: &serde_json::Value) {
        self.held |= payload["archive_processing_pending"].as_bool() == Some(true)
            || disc_download_held(payload);
        self.library_holds_payload |= payload[LIBRARY_HOLDS_PAYLOAD_KEY].as_bool() == Some(true);
        for file in UnsettledLibraryFile::from_payload(payload) {
            if !self.library_file_unsettled.contains(&file) {
                self.library_file_unsettled.push(file);
            }
        }
    }
}

/// One import's new status and result, for
/// [`ImportRepository::update_import_statuses`].
#[derive(Clone, Debug)]
pub struct ImportStatusUpdate {
    pub import_id: String,
    pub status: ImportStatus,
    pub result_json: Option<String>,
    /// Leave the import as it is when it is already completed, decided in
    /// the same statement as the write.
    pub keep_completed: bool,
}

/// One page of [`ImportRepository::list_untracked_pending_imports`].
#[derive(Clone, Debug, Default)]
pub struct UntrackedPendingImports {
    pub imports: Vec<ImportRecord>,
    /// Where the next page starts; `None` once the last page was read.
    pub next_after: Option<PendingImportCursor>,
}

/// The last import a page read: least recently changed first, then by id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingImportCursor {
    /// Exactly as [`ImportRecord::updated_at`] gave it.
    pub updated_at: String,
    pub import_id: String,
}

/// An open optical import whose read delivered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyOpticalImport {
    pub id: String,
    pub read_job_id: Option<String>,
    pub copy_mode: scryer_domain::OpticalCopyMode,
    pub disc_place: scryer_domain::OpticalDiscPlace,
}

#[async_trait]
pub trait ImportRepository: Send + Sync {
    /// Claim this worker's drive for navigation, without starting an import.
    /// False when another active job owns the drive.
    async fn create_optical_import(&self, _row: &scryer_domain::OpticalImport) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    async fn optical_import(&self, _id: &str) -> AppResult<Option<scryer_domain::OpticalImport>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// An advisory check. The unique drive claim still decides concurrent requests.
    async fn optical_drive_busy(&self, _worker_id: &str, _drive_id: &str) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Apply the navigation result only while this inspection still owns
    /// the drive. A late result cannot reopen it or overwrite a later phase.
    async fn finish_optical_navigation(
        &self,
        _row: &scryer_domain::OpticalImport,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// End the navigations that no task of this process still runs, on
    /// `worker_id`'s drives or on every drive, failing them with `code`.
    /// One that only scanned MakeMKV's titles stays open, its scan failed.
    /// Returns those that were ended.
    async fn end_stale_optical_navigation(
        &self,
        _worker_id: Option<&str>,
        _running: &std::collections::HashSet<String>,
        _code: crate::optical::refusal::OpticalReason,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<scryer_domain::EndedOpticalNavigation>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Take the drive of the open import `id` to scan MakeMKV's titles of
    /// its disc, while no read of it is queued, running or done: the import
    /// is `navigating` until the scan ends.
    async fn start_optical_title_scan(
        &self,
        _id: &str,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<scryer_domain::OpticalTitleScanStart> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// End the scan of the import `id`, its titles known or `failed` with a
    /// code, and let its drive go. Returns whether the scan was still the
    /// import's: not once it was cancelled or ended as stale.
    async fn finish_optical_title_scan(
        &self,
        _id: &str,
        _failed: Option<crate::optical::refusal::OpticalReason>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Queue the read of an open inspection that waits for one, in one
    /// write transaction: the drive must be free, and the free space less
    /// what every other open read still reserves must cover the read. The
    /// row then names the job, holds the reservation and is `queued`.
    async fn queue_optical_read(
        &self,
        _reservation: &scryer_domain::OpticalReadReservation,
    ) -> AppResult<scryer_domain::OpticalReadQueued> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Write a change to a read while the inspection is open and its read
    /// is `job_id`'s. Returns whether it was written. A change to a read
    /// that ends without its files (`Failed` or `None`) goes back to the
    /// earlier read it was started over instead, when there is one: that one
    /// is ready again, and a failure's code stays with it.
    async fn change_optical_read(
        &self,
        _change: &scryer_domain::OpticalReadChange,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Note that `held_bytes` of the failed read `job_id` of the open import
    /// `id` are held for its next one, when that is more than it shows.
    /// Returns whether it was written.
    async fn note_optical_read_held(
        &self,
        _id: &str,
        _job_id: &str,
        _held_bytes: u64,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Take back the read `job_id` of `id`, whose job was never queued: the
    /// import goes back to the earlier read it was started over, or has no
    /// read, and names the job no more. Returns whether it was taken back.
    async fn unqueue_optical_read(
        &self,
        _id: &str,
        _job_id: &str,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Close the open inspections whose copy lapsed before `now`, with
    /// `code`, unless a read or a navigation still runs or a disc title of
    /// the import has a copy job open. Returns their ids.
    /// Reads once and writes only when one has lapsed.
    async fn expire_optical_imports(
        &self,
        _now: chrono::DateTime<chrono::Utc>,
        _code: crate::optical::refusal::OpticalReason,
    ) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// What was picked in each of the imports `ids` that exists, in the order
    /// asked for.
    async fn optical_drafts(
        &self,
        _ids: &[String],
    ) -> AppResult<Vec<(String, scryer_domain::OpticalDraft)>> {
        Ok(Vec::new())
    }

    /// What decides who may see each of the imports `ids` that exists.
    async fn optical_import_access(
        &self,
        _ids: &[String],
    ) -> AppResult<Vec<scryer_domain::OpticalImportAccess>> {
        Ok(Vec::new())
    }

    /// Write one change of what was picked in the open import `id`, whole.
    /// Returns whether the import was open to take it.
    async fn save_optical_draft(
        &self,
        _id: &str,
        _change: &scryer_domain::OpticalDraftChange,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Keep a start until its disc was scanned, with everything it was
    /// started with, while no read of the import is queued, running or done.
    /// Returns whether it was kept.
    async fn wait_optical_start(
        &self,
        _wait: &scryer_domain::OpticalStartWait,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// End the wait of a start whose read was not queued: taken back, or
    /// refused for a reason that then asks for the operator, with its facts
    /// as a JSON object. Returns whether a start waited.
    async fn end_optical_start_wait(
        &self,
        _id: &str,
        _refused: Option<(crate::optical::refusal::OpticalReason, Option<String>)>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// The open imports whose start waits for a scan, each with its worker.
    async fn optical_starts_waiting(&self) -> AppResult<Vec<(String, String)>> {
        Ok(Vec::new())
    }

    /// The open and finished imports of the discs that are in drives now.
    async fn optical_imports_in_drives(
        &self,
        _discs: &[scryer_domain::OpticalDriveDisc],
    ) -> AppResult<Vec<scryer_domain::OpticalDriveImport>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Which disc each open import on the drives `(worker, drive)` is of.
    async fn open_optical_imports_on_drives(
        &self,
        _drives: &[(String, String)],
    ) -> AppResult<Vec<scryer_domain::OpticalOpenImportDisc>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// The newest open import of the disc `fingerprint` read in that drive,
    /// other than `except`.
    async fn open_optical_import_of_disc(
        &self,
        _worker_id: &str,
        _drive_id: &str,
        _fingerprint: &str,
        _except: &str,
    ) -> AppResult<Option<String>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// End the inspection `id` in favour of `kept`, the open import of the
    /// same disc, which is of the disc in the drive as `generation` from now
    /// on. Returns whether it did: not when `kept` ended meanwhile.
    async fn continue_optical_import(
        &self,
        _id: &str,
        _kept: &str,
        _generation: Option<u64>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// The open inspections whose read is queued or reading with no read
    /// job open: one an earlier write left so. At most 500.
    async fn optical_reads_without_job(&self) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    /// Fail the reads of `ids` that still have no read job open, with
    /// `code`, ending their space reservations; one started over an earlier
    /// read goes back to that one, with `code`. Returns those it changed.
    async fn fail_optical_reads_without_job(
        &self,
        _ids: &[String],
        _code: crate::optical::refusal::OpticalReason,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    /// Record a preview that waits for a worker.
    async fn insert_optical_preview(
        &self,
        _preview: &crate::optical::previews::OpticalPreviewRecord,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Move each waiting or running preview of `changes` as it says, in one
    /// transaction; a preview no longer open is left as it is. Failures past
    /// the 64 that ended last remove the oldest. Returns how many changed.
    async fn change_optical_previews(
        &self,
        _changes: &[crate::optical::previews::OpticalPreviewChange],
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<usize> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Forget the preview `job_id`: it finished, or was asked for again.
    async fn delete_optical_preview(&self, _job_id: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Forget every preview of the optical import `import_id`.
    async fn delete_optical_previews_of(&self, _import_id: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Fail every waiting or running preview with `code`, in one statement,
    /// and return them as they were. At start-up: no pass outlives the
    /// process.
    async fn end_open_optical_previews(
        &self,
        _code: crate::optical::refusal::OpticalReason,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<crate::optical::previews::OpticalPreviewRecord>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Every recorded preview, oldest first.
    async fn optical_previews(
        &self,
    ) -> AppResult<Vec<crate::optical::previews::OpticalPreviewRecord>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Record a still of a title that came ahead of the disc's read, whose
    /// file is kept, in place of the same one kept before. Returns whether
    /// the import took it: only an open one does, up to
    /// [`crate::optical::early_previews::MAX_EARLY_STILLS`].
    async fn keep_optical_early_preview(
        &self,
        _import_id: &str,
        _still: &scryer_domain::OpticalEarlyStill,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Record how the work on an open import's early stills ended, in place
    /// of how an earlier one did.
    async fn end_optical_early_previews(
        &self,
        _import_id: &str,
        _end: &scryer_domain::OpticalEarlyPreviewsEnd,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// The stills of an import that came ahead of its read, by title, part
    /// and place, and how the work on them ended.
    async fn optical_early_previews(
        &self,
        _import_id: &str,
    ) -> AppResult<scryer_domain::OpticalEarlyPreviews> {
        Ok(scryer_domain::OpticalEarlyPreviews::default())
    }

    /// One of those stills; `None` for one the import does not have.
    async fn optical_early_preview(
        &self,
        _import_id: &str,
        _id: scryer_domain::OpticalEarlyStillId,
    ) -> AppResult<Option<scryer_domain::OpticalEarlyStill>> {
        Ok(None)
    }

    /// Forget the import's early stills and how their work ended.
    async fn delete_optical_early_previews_of(&self, _import_id: &str) -> AppResult<()> {
        Ok(())
    }

    /// The open inspections whose read has ended well, with the id of the
    /// read that left each so.
    /// One optical import without its selection.
    async fn optical_import_summary(
        &self,
        _id: &str,
    ) -> AppResult<Option<scryer_domain::OpticalImport>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// A page of optical imports, newest first, without their selections.
    async fn list_optical_imports(
        &self,
        _listing: &scryer_domain::OpticalImportListing,
    ) -> AppResult<Vec<scryer_domain::OpticalImport>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// The newest open optical import on a drive: its id, owner and read
    /// phase.
    async fn open_optical_import_on_drive(
        &self,
        _worker_id: &str,
        _drive_id: &str,
    ) -> AppResult<Option<(String, String, scryer_domain::OpticalReadPhase)>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Keep what the worker said of the read job `job_id`'s pass on the
    /// open import it reads. Returns whether an import took it. When the
    /// pass `delivered` its files they replace an earlier read's, and what
    /// was kept of that one ends here, before any file moves; until then a
    /// pass started over an earlier read changes only what tells of the
    /// pass itself. A pass that did not read the disc
    /// ([`scryer_domain::OpticalReadReport::read_the_disc`]) leaves the
    /// reader, the readers tried, the unverified hashes and the unreadable
    /// files as an earlier pass told them.
    async fn note_optical_read_report(
        &self,
        _job_id: &str,
        _report: &scryer_domain::OpticalReadReport,
        _delivered: bool,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Name the reader of the open import `id`'s next read, or clear it
    /// with `None`, while no read is queued or running. Returns whether the
    /// import took it.
    async fn select_optical_reader(
        &self,
        _id: &str,
        _reader: Option<scryer_domain::OpticalReaderKind>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Close an open or failed optical import as cancelled and end its
    /// reservation. Returns whether this call closed it.
    async fn cancel_optical_import(
        &self,
        _id: &str,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// The operator's own disc key files, oldest first.
    async fn optical_key_files(&self) -> AppResult<Vec<scryer_domain::OpticalKeyFile>> {
        Err(AppError::Repository(
            "optical key files are unavailable".into(),
        ))
    }

    /// Keep one more key file; `false` when as many as Scryer keeps are
    /// there already.
    async fn insert_optical_key_file(
        &self,
        _file: &scryer_domain::OpticalKeyFile,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical key files are unavailable".into(),
        ))
    }

    /// Forget a key file; `false` when none has this id.
    async fn delete_optical_key_file(&self, _id: &str) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical key files are unavailable".into(),
        ))
    }

    /// The titles of a disc import, by disc title id.
    async fn disc_import_titles(
        &self,
        _import_id: &str,
    ) -> AppResult<Vec<scryer_domain::DiscImportTitle>> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// Store a disc import's title unless it has it already.
    async fn insert_disc_import_title(
        &self,
        _title: &scryer_domain::DiscImportTitle,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// Replace the chosen titles of an optical import and confirm its
    /// selection. `false` when it is not open with that record, or one of
    /// its titles already runs or was placed. `answers` replace the import's
    /// in the same transaction; `None` keeps them.
    async fn confirm_optical_selection(
        &self,
        _optical_id: &str,
        _import_id: &str,
        _titles: &[scryer_domain::DiscImportTitle],
        _answers: Option<&scryer_domain::OpticalAnswersGiven>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// Replace the answers of the open optical import `optical_id`, and
    /// return its titles held for want of one now given to pending: those
    /// nobody vouches for when they are accepted, and those whose existing
    /// file was kept when it is to be replaced. Returns how many titles, or
    /// `None` when the import is not open.
    async fn answer_optical_import(
        &self,
        _optical_id: &str,
        _answers: &scryer_domain::OpticalAnswersGiven,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Option<u64>> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// Return a confirmed selection to review with a code and its facts.
    async fn return_optical_selection(
        &self,
        _optical_id: &str,
        _code: crate::optical::refusal::OpticalReason,
        _facts_json: Option<String>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// Write a change to one title of a disc import; `false` when the title
    /// is not in a state the change is from, or is another job's.
    async fn change_disc_import_title(
        &self,
        _change: &scryer_domain::DiscImportTitleChange,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// [`Self::change_disc_import_title`] for each of `changes`, in one
    /// unit of work. Returns which changed their title, in order.
    async fn change_disc_import_titles(
        &self,
        changes: &[scryer_domain::DiscImportTitleChange],
    ) -> AppResult<Vec<bool>> {
        let mut changed = Vec::with_capacity(changes.len());
        for change in changes {
            changed.push(self.change_disc_import_title(change).await?);
        }
        Ok(changed)
    }

    /// Return the ended titles of a disc import that hold no file to
    /// pending: `disc_title_id`'s, or every one. Returns how many.
    async fn reset_disc_import_titles(
        &self,
        _import_id: &str,
        _disc_title_id: Option<&str>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// Return the titles of a disc import held because they play a file
    /// its read could not read whole to pending, accepted so they are not
    /// held for that again: `disc_title_id`'s, or every one. Keeps which
    /// user accepted and when. Returns how many.
    async fn accept_unreadable_disc_import_titles(
        &self,
        _import_id: &str,
        _disc_title_id: Option<&str>,
        _accepted_by: &str,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// Keep what became of the disc of the open optical import `id` whose
    /// read ended with every file: ejected, or not with `code`. Returns
    /// whether the import took it.
    async fn note_optical_disc_eject(
        &self,
        _id: &str,
        _eject: scryer_domain::OpticalDiscEject,
        _code: Option<scryer_domain::OpticalEjectCode>,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Record how fetching the menu of the open import `id` ahead of its read
    /// ended. Returns whether the import was still open.
    async fn note_optical_menu_fetch(
        &self,
        _id: &str,
        _outcome: scryer_domain::OpticalMenuFetch,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// How many chosen titles each of `import_ids` has in each state, the
    /// running ones for each job that copies them. An import with none has
    /// no entry.
    async fn disc_import_title_counts(
        &self,
        import_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::DiscImportTitleCount>> {
        let mut counts: Vec<scryer_domain::DiscImportTitleCount> = Vec::new();
        for import_id in import_ids {
            let first = counts.len();
            for title in self.disc_import_titles(import_id).await? {
                let running_job_id = title
                    .job_id
                    .filter(|_| title.state == scryer_domain::DiscImportTitleState::Running);
                match counts[first..].iter_mut().find(|count| {
                    count.state == title.state && count.running_job_id == running_job_id
                }) {
                    Some(count) => count.titles += 1,
                    None => counts.push(scryer_domain::DiscImportTitleCount {
                        import_id: import_id.clone(),
                        state: title.state,
                        running_job_id,
                        titles: 1,
                    }),
                }
            }
        }
        Ok(counts)
    }

    /// The optical import whose import record is `import_id`, as its changes
    /// are announced; `None` for a record of another kind of import.
    async fn optical_import_of_record(
        &self,
        _import_id: &str,
    ) -> AppResult<Option<crate::optical::OpticalImportChanged>> {
        Ok(None)
    }

    /// The stream files the last read of the optical import `optical_id`
    /// delivered that are not known whole, in path order.
    async fn optical_unreadable_files(
        &self,
        _optical_id: &str,
    ) -> AppResult<Vec<scryer_domain::OpticalUnreadableFile>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// What the worker's look at the bytes of the last read of `optical_id`
    /// found; `None` when it did not look at them.
    async fn optical_read_evidence(
        &self,
        _optical_id: &str,
    ) -> AppResult<Option<scryer_domain::OpticalReadEvidence>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Close an open optical import whose titles were all placed.
    async fn complete_optical_import(
        &self,
        _optical_id: &str,
        _at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    /// The import record of an optical import: the linked one, else
    /// `record`, stored and linked. `None` when the optical import is gone.
    async fn link_optical_import_record(
        &self,
        _optical_id: &str,
        _record: &scryer_domain::ImportRecord,
    ) -> AppResult<Option<String>> {
        Err(AppError::Repository(
            "disc import titles are unavailable".into(),
        ))
    }

    async fn ready_optical_imports(&self) -> AppResult<Vec<ReadyOpticalImport>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    /// Of the optical import ids `ids`, those whose import has ended
    /// (completed, cancelled, expired or failed). An id no import has is not
    /// among them.
    async fn ended_optical_imports_among(&self, _ids: &[String]) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "optical inspections are unavailable".into(),
        ))
    }

    async fn set_archive_processing_pending(
        &self,
        _import_id: &str,
        _pending: bool,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "archive source preservation is unavailable".into(),
        ))
    }

    /// Mark the disc import `import_id` with `DISC_DOWNLOAD_KEPT_PAYLOAD_KEY`,
    /// under the download's retry lock. Refused when a source cleanup already
    /// owns the download. A store that cannot keep the mark refuses, so no
    /// disc job starts without it.
    async fn keep_disc_download(&self, _import_id: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "disc download preservation is unavailable".into(),
        ))
    }

    /// End the hold of the disc import `import_id`, which placed its title,
    /// so the download is cleaned up as any imported download is. In one
    /// transaction under the download's retry lock: the import, and every
    /// other import of the same download whose own disc copy for the same
    /// title ended without a file, get `DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY`,
    /// and a cleanup settled as retained because of the hold is due again.
    /// `false`, changing nothing, when the import is not completed, carries
    /// no disc mark, or has no canonical download. An import already released
    /// answers `true` without a write.
    async fn release_disc_download(&self, _import_id: &str) -> AppResult<bool> {
        Ok(false)
    }

    /// Record why an import that already holds its sources is holding them.
    /// Never adds a hold: an import without one is left unchanged.
    async fn record_archive_hold_reason(&self, _import_id: &str, _reason: &str) -> AppResult<()> {
        Ok(())
    }

    /// Release the holds of exactly `import_ids`, all imports of `source`, in
    /// one transaction under the download's retry lock. Refused, changing
    /// nothing, when any listed import is missing or not completed, when any
    /// import of the download is still pending or running, or when an import
    /// of the download that is not listed also holds its sources. Each
    /// cleared hold is marked with `ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY`.
    async fn release_archive_holds(
        &self,
        _source: &ClientJobLocator,
        _canonical_download_id: Option<&DownloadId>,
        _import_ids: &[String],
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "archive source preservation is unavailable".into(),
        ))
    }

    /// The stored source and workspace roots of every unconsumed manual-import
    /// selection, across all actors. A store that cannot answer refuses, so
    /// callers preserve anything such a selection might still need.
    async fn open_manual_selection_roots(&self) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "manual import selections are unavailable".into(),
        ))
    }

    async fn archive_processing_pending_for_download(
        &self,
        _download_id: &DownloadId,
    ) -> AppResult<bool> {
        Ok(false)
    }

    /// What every import of the client job `job` says about its files, in one
    /// read, with those of `download_id` when it is known. Two grabs of one
    /// torrent are two downloads over one set of files, so an import of either
    /// answers for both, whatever its status.
    async fn download_import_sources(
        &self,
        download_id: Option<&DownloadId>,
        job: &ClientJobLocator,
    ) -> AppResult<DownloadImportSources> {
        let mut answer = DownloadImportSources::default();
        for record in self
            .list_imports_for_identities(std::slice::from_ref(job))
            .await?
        {
            match scryer_codec::json::from_str(&record.payload_json) {
                Ok(payload) => answer.add_payload(&payload),
                Err(_) => answer.held = true,
            }
        }
        if let Some(download_id) = download_id {
            answer.held |= self
                .archive_processing_pending_for_download(download_id)
                .await?;
        }
        Ok(answer)
    }

    /// Mark the import `import_id` as one whose download's file is the
    /// library file. Answers `false`, changing nothing, when the import has
    /// no download identity that a later cleanup could read the mark by.
    async fn record_library_holds_download_payload(&self, _import_id: &str) -> AppResult<bool> {
        Err(AppError::Repository(
            "import source records are unavailable".into(),
        ))
    }

    /// Record on the import `import_id` the download files it left on library
    /// files without telling whether each is the library file itself, beside
    /// any it recorded before. Answers `false`, changing nothing, when the
    /// import has no download identity that a later cleanup could read them
    /// by.
    async fn record_library_files_unsettled(
        &self,
        _import_id: &str,
        _files: &[UnsettledLibraryFile],
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "import source records are unavailable".into(),
        ))
    }

    /// A cleanup settled the unsettled library files of the download's
    /// imports: every import of it drops them, and when one was the library
    /// file itself (`library_holds_payload`), carries the library-holds mark
    /// instead. One write.
    async fn settle_library_files_unsettled(
        &self,
        _download_id: &DownloadId,
        _library_holds_payload: bool,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "import source records are unavailable".into(),
        ))
    }

    async fn queue_import_request(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
    ) -> AppResult<String>;

    async fn queue_import_request_with_identity(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
        _submission_identity: Option<DownloadSubmissionIdentity>,
    ) -> AppResult<String> {
        self.queue_import_request(source_identity, import_type, payload_json)
            .await
    }

    /// Canonical-aware import request writer for callers that already resolved
    /// the observed download. Implementations that have not adopted canonical
    /// storage retain the legacy write path.
    async fn queue_import_request_with_identity_for_download(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
        submission_identity: Option<DownloadSubmissionIdentity>,
        _canonical_download_id: Option<&DownloadId>,
    ) -> AppResult<String> {
        self.queue_import_request_with_identity(
            source_identity,
            import_type,
            payload_json,
            submission_identity,
        )
        .await
    }

    async fn get_import_by_id(&self, id: &str) -> AppResult<Option<ImportRecord>>;

    /// Returns the canonical id durably attached to an import request, when
    /// one was available while it was queued.
    async fn canonical_download_id_for_import(&self, _id: &str) -> AppResult<Option<DownloadId>> {
        Ok(None)
    }

    /// The canonical ids attached to `ids`, keyed by import. An import that
    /// carries none, or does not exist, is absent from the map.
    async fn canonical_download_ids_for_imports(
        &self,
        ids: &[String],
    ) -> AppResult<HashMap<String, DownloadId>> {
        let mut found = HashMap::new();
        for id in ids {
            if let Some(download_id) = self.canonical_download_id_for_import(id).await? {
                found.insert(id.clone(), download_id);
            }
        }
        Ok(found)
    }

    /// Every import attached to `canonical_download_id`, whatever client
    /// locator each was recorded under.
    async fn list_imports_for_canonical_download(
        &self,
        _canonical_download_id: &DownloadId,
    ) -> AppResult<Vec<ImportRecord>> {
        Ok(Vec::new())
    }

    /// Atomically reserve an eligible attempt and its canonical download against cleanup.
    async fn claim_import_retry(
        &self,
        _claim: &ImportRetryClaim,
        _expected_updated_at: DateTime<Utc>,
        _payload_json: &str,
    ) -> AppResult<ImportRetryClaimOutcome> {
        Err(AppError::Repository(
            "durable import retry is unavailable".into(),
        ))
    }

    /// Finalize only the attempt that still owns the durable recovery marker.
    async fn finish_import_retry(
        &self,
        _claim: &ImportRetryClaim,
        _state: scryer_domain::TrackedDownloadState,
        _reason: Option<&str>,
        _detail: Option<&str>,
    ) -> AppResult<ImportRetryFinishOutcome> {
        Err(AppError::Repository(
            "durable import retry is unavailable".into(),
        ))
    }

    async fn get_import_retry_claim(
        &self,
        _download_id: &DownloadId,
    ) -> AppResult<Option<ImportRetryClaim>> {
        Ok(None)
    }

    async fn list_import_retry_recovery(
        &self,
        _after_download_id: Option<&DownloadId>,
        _limit: usize,
    ) -> AppResult<Vec<ImportRetryClaim>> {
        Ok(Vec::new())
    }

    async fn update_import_status(
        &self,
        import_id: &str,
        status: ImportStatus,
        result_json: Option<String>,
    ) -> AppResult<()>;

    /// [`Self::update_import_status`] for several imports, in one write.
    async fn update_import_statuses(&self, updates: &[ImportStatusUpdate]) -> AppResult<()> {
        for update in updates {
            if update.keep_completed
                && self
                    .get_import_by_id(&update.import_id)
                    .await?
                    .is_some_and(|record| record.status == ImportStatus::Completed)
            {
                continue;
            }
            self.update_import_status(&update.import_id, update.status, update.result_json.clone())
                .await?;
        }
        Ok(())
    }

    async fn update_import_transfer_progress(
        &self,
        import_id: &str,
        phase: ImportTransferPhase,
        bytes: i64,
        total_bytes: i64,
    ) -> AppResult<()>;

    async fn recover_stale_processing_imports(&self, stale_seconds: i64) -> AppResult<u64>;

    async fn recover_stale_processing_imports_for_type(
        &self,
        import_type: ImportType,
        stale_seconds: i64,
    ) -> AppResult<u64>;

    async fn list_pending_imports(&self) -> AppResult<Vec<ImportRecord>>;

    async fn list_pending_imports_for_type(
        &self,
        import_type: ImportType,
    ) -> AppResult<Vec<ImportRecord>>;

    /// One page, oldest first, of the pending automatic imports whose download is
    /// proven to be no longer tracked, judged against `cutoffs`. An import is
    /// left out while its download has a retry or a cleanup in progress, or
    /// while any import of that download still holds its sources.
    async fn list_untracked_pending_imports(
        &self,
        _cutoffs: &crate::ImportExpiryCutoffs,
        _after: Option<&PendingImportCursor>,
        _limit: usize,
    ) -> AppResult<UntrackedPendingImports> {
        Ok(UntrackedPendingImports::default())
    }

    /// Mark `expired` failed in one transaction. Each row is judged again as
    /// it is written; one that changed since it was listed is kept. Returns
    /// the rows changed.
    async fn expire_untracked_pending_imports(
        &self,
        _cutoffs: &crate::ImportExpiryCutoffs,
        _expired: &[crate::ExpiredImport],
    ) -> AppResult<u64> {
        Ok(0)
    }

    async fn list_imports_for_identities(
        &self,
        identities: &[ClientJobLocator],
    ) -> AppResult<Vec<ImportRecord>>;

    /// Returns completed manual imports updated at or after `updated_after`
    /// (newest first, at most `limit`) for bounded tracked-download recovery.
    /// The time bound keeps the recovery sweep from re-reading the whole
    /// manual-import history every tick and from matching a fresh download
    /// that merely reuses an old client item id against a stale record.
    async fn list_completed_manual_imports(
        &self,
        _updated_after: DateTime<Utc>,
        _limit: usize,
    ) -> AppResult<Vec<ImportRecord>> {
        Ok(Vec::new())
    }

    /// The ids [`Self::list_completed_manual_imports`] would return, in its
    /// order, without reading or decoding the rows. `None` when the store
    /// cannot read the ids alone.
    async fn list_completed_manual_import_ids(
        &self,
        _updated_after: DateTime<Utc>,
        _limit: usize,
    ) -> AppResult<Option<Vec<String>>> {
        Ok(None)
    }

    /// The imports among `ids` that exist, in no particular order.
    async fn get_imports_by_ids(&self, ids: &[String]) -> AppResult<Vec<ImportRecord>> {
        let mut records = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(record) = self.get_import_by_id(id).await? {
                records.push(record);
            }
        }
        Ok(records)
    }

    /// Replaces the caller's previous unconsumed selection for the same source and title.
    async fn replace_manual_import_selection(
        &self,
        _selection: ManualImportSelection,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "manual import selection persistence is not configured".to_string(),
        ))
    }

    /// Canonical-aware selection replacement for a completed download already
    /// resolved by the caller.
    async fn replace_manual_import_selection_for_download(
        &self,
        mut selection: ManualImportSelection,
        canonical_download_id: Option<&DownloadId>,
    ) -> AppResult<()> {
        selection.canonical_download_id = canonical_download_id.copied();
        self.replace_manual_import_selection(selection).await
    }

    /// Returns the caller's current unconsumed selection for a source and title, if any.
    async fn find_manual_import_selection(
        &self,
        _actor_user_id: &str,
        _title_id: &str,
        _source_identity: &ClientJobLocator,
    ) -> AppResult<Option<ManualImportSelection>> {
        Ok(None)
    }

    /// Canonical-first selection lookup with a legacy source-tuple fallback.
    async fn find_manual_import_selection_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        actor_user_id: &str,
        title_id: &str,
        source_identity: &ClientJobLocator,
    ) -> AppResult<Option<ManualImportSelection>> {
        self.find_manual_import_selection(actor_user_id, title_id, source_identity)
            .await
    }

    async fn get_manual_import_selection(
        &self,
        _selection_id: &str,
        _actor_user_id: &str,
    ) -> AppResult<Option<ManualImportSelection>> {
        Ok(None)
    }

    /// Atomically consumes a selection and returns only the requested server-owned candidates.
    async fn consume_manual_import_selection(
        &self,
        _selection_id: &str,
        _actor_user_id: &str,
        _candidate_ids: &[String],
    ) -> AppResult<Option<ManualImportSelection>> {
        Ok(None)
    }

    async fn delete_manual_import_selections_for_source(
        &self,
        _source_identity: &ClientJobLocator,
    ) -> AppResult<()> {
        Ok(())
    }

    /// Delete the manual-import selections made for a deleted title, with
    /// their candidates. Only rows change; no file is touched.
    async fn delete_manual_import_selections_for_title(&self, _title_id: &str) -> AppResult<()> {
        Ok(())
    }

    /// Delete those of `import_ids` that are still unfinished (`queued`,
    /// `pending`, `running` or `processing`), for a deleted title. A row that
    /// finished meanwhile is history and is kept. Returns the rows deleted.
    async fn delete_unfinished_imports(&self, _import_ids: &[String]) -> AppResult<u64> {
        Ok(0)
    }

    async fn list_imports(&self, limit: usize) -> AppResult<Vec<ImportRecord>>;
}

#[async_trait]
pub trait ExternalImportMonitorSnapshotRepository: Send + Sync {
    /// Atomically consume an exact library/facet session, returning its chunk count.
    /// The caller must supply a unique destination that is never eligible for apply.
    async fn claim_external_import_monitor_snapshot(
        &self,
        session_id: &str,
        consumed_session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<u64>;

    async fn append_external_import_monitor_snapshot_chunk(
        &self,
        chunk: &crate::ExternalImportMonitorSnapshotChunk,
    ) -> AppResult<()>;

    async fn append_external_import_monitor_snapshot_chunks(
        &self,
        chunks: &[crate::ExternalImportMonitorSnapshotChunk],
    ) -> AppResult<()> {
        for chunk in chunks {
            self.append_external_import_monitor_snapshot_chunk(chunk)
                .await?;
        }
        Ok(())
    }

    async fn list_external_import_monitor_snapshot_chunk_batch(
        &self,
        session_id: &str,
        facet: MediaFacet,
        entry_kind: crate::ExternalImportMonitorSnapshotEntryKind,
        after_chunk_index: Option<i32>,
        limit: i32,
    ) -> AppResult<Vec<crate::ExternalImportMonitorSnapshotChunk>>;

    async fn list_external_import_monitor_snapshot_chunks_by_index(
        &self,
        _session_id: &str,
        _facet: MediaFacet,
        _entry_kind: crate::ExternalImportMonitorSnapshotEntryKind,
        _indices: &[i32],
    ) -> AppResult<Vec<crate::ExternalImportMonitorSnapshotChunk>> {
        Ok(Vec::new())
    }

    async fn delete_external_import_monitor_snapshot_chunks(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<()>;

    async fn delete_external_import_monitor_snapshot_chunks_for_session_prefix(
        &self,
        session_prefix: &str,
        facet: MediaFacet,
    ) -> AppResult<()>;

    async fn delete_external_import_monitor_snapshot_chunks_except_session_prefix(
        &self,
        preserved_session_prefix: &str,
    ) -> AppResult<()>;

    /// When the first chunk of a session was staged. `None` when it has none,
    /// or when the stored time cannot be read.
    async fn earliest_external_import_monitor_snapshot_chunk_time(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<Option<chrono::DateTime<chrono::Utc>>>;

    /// Whether any session starting with `session_prefix` has a chunk.
    async fn has_external_import_monitor_snapshot_session_prefix(
        &self,
        session_prefix: &str,
    ) -> AppResult<bool>;

    /// Removes the sessions named `title_session_prefix` plus a title's id
    /// whose title is gone.
    async fn delete_external_import_monitor_snapshot_chunks_without_title(
        &self,
        title_session_prefix: &str,
    ) -> AppResult<()>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExternalImportSetupSecretInstanceKind {
    Sonarr,
    Radarr,
    Prowlarr,
}

impl ExternalImportSetupSecretInstanceKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sonarr => "sonarr",
            Self::Radarr => "radarr",
            Self::Prowlarr => "prowlarr",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "sonarr" => Some(Self::Sonarr),
            "radarr" => Some(Self::Radarr),
            "prowlarr" => Some(Self::Prowlarr),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalImportSetupInstanceApiKeyDraft {
    pub instance_id: String,
    pub kind: ExternalImportSetupSecretInstanceKind,
    pub api_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalImportSetupSecretOverrideDraft {
    pub dedup_key: String,
    pub secret: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExternalImportSetupSecretDraftInput {
    pub instance_api_keys: Vec<ExternalImportSetupInstanceApiKeyDraft>,
    pub download_client_api_key_overrides: Vec<ExternalImportSetupSecretOverrideDraft>,
    pub download_client_password_overrides: Vec<ExternalImportSetupSecretOverrideDraft>,
    pub indexer_api_key_overrides: Vec<ExternalImportSetupSecretOverrideDraft>,
}

impl ExternalImportSetupSecretDraftInput {
    pub fn is_empty(&self) -> bool {
        self.instance_api_keys.is_empty()
            && self.download_client_api_key_overrides.is_empty()
            && self.download_client_password_overrides.is_empty()
            && self.indexer_api_key_overrides.is_empty()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalImportSetupSecretDraft {
    pub owner_user_id: String,
    pub updated_at: DateTime<Utc>,
    pub secrets: ExternalImportSetupSecretDraftInput,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalImportSetupSecretDraftStatus {
    pub has_draft: bool,
    pub owned_by_current_user: bool,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalImportSetupSecretDraftSaveResult {
    pub saved: bool,
    pub overwrote_another_user_draft: bool,
    pub updated_at: DateTime<Utc>,
}

#[async_trait]
pub trait ExternalImportSetupSecretDraftRepository: Send + Sync {
    async fn get_for_owner(
        &self,
        owner_user_id: &str,
    ) -> AppResult<Option<ExternalImportSetupSecretDraft>>;

    async fn status_for_actor(
        &self,
        actor_user_id: &str,
    ) -> AppResult<ExternalImportSetupSecretDraftStatus>;

    async fn save_for_owner(
        &self,
        owner_user_id: &str,
        draft: ExternalImportSetupSecretDraftInput,
    ) -> AppResult<ExternalImportSetupSecretDraftSaveResult>;

    async fn clear_for_owner(&self, owner_user_id: &str) -> AppResult<bool>;
}

#[async_trait]
pub trait DownloadQueueCommandRepository: Send + Sync {
    /// Queue a removal. `remove_data` asks the download client to delete the
    /// download's files too. A removal already pending for the same item is
    /// returned instead of a new one, and takes `remove_data` when it is set.
    async fn queue_delete_command(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
        is_history: bool,
        remove_data: bool,
        requested_by_user_id: Option<&str>,
    ) -> AppResult<crate::DownloadQueueCommandRecord>;

    /// Persist the already-resolved canonical identity alongside the legacy
    /// queue-command tuple. Implementations that do not yet store it retain
    /// the legacy queue behavior.
    #[allow(clippy::too_many_arguments)]
    async fn queue_delete_command_for_download(
        &self,
        _canonical_download_id: Option<&DownloadId>,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
        is_history: bool,
        remove_data: bool,
        requested_by_user_id: Option<&str>,
    ) -> AppResult<crate::DownloadQueueCommandRecord> {
        self.queue_delete_command(
            client_id,
            client_type,
            download_client_item_id,
            is_history,
            remove_data,
            requested_by_user_id,
        )
        .await
    }

    async fn recover_stale_running_delete_commands(&self, stale_seconds: i64) -> AppResult<u64>;

    async fn list_pending_delete_commands(
        &self,
    ) -> AppResult<Vec<crate::DownloadQueueCommandRecord>>;

    async fn mark_delete_command_running(&self, id: &str) -> AppResult<()>;

    async fn mark_delete_command_completed(&self, id: &str) -> AppResult<()>;

    async fn mark_delete_command_failed(&self, id: &str, error_text: Option<&str>)
    -> AppResult<()>;

    async fn list_latest_delete_commands_for_sources(
        &self,
        sources: &[(Option<String>, String, String, bool)],
        completed_only: bool,
    ) -> AppResult<Vec<crate::DownloadQueueCommandRecord>>;
}

#[derive(Debug, Clone)]
pub struct WorkflowOperationInfo {
    pub id: String,
    pub operation_type: String,
    pub status: String,
    pub actor_user_id: Option<String>,
    pub progress_json: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[async_trait]
pub trait WorkflowOperationRepository: Send + Sync {
    async fn create_workflow_operation(
        &self,
        operation_type: String,
        status: String,
        actor_user_id: Option<String>,
        progress_json: Option<String>,
        started_at: Option<String>,
        completed_at: Option<String>,
    ) -> AppResult<WorkflowOperationInfo>;
}

#[derive(Clone, Debug)]
pub struct ImportFileTransferProgress {
    pub phase: ImportTransferPhase,
    pub bytes: u64,
    pub total_bytes: u64,
}

pub type ImportFileTransferProgressSender =
    tokio::sync::mpsc::UnboundedSender<ImportFileTransferProgress>;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ImportFilePermissions {
    pub set_permissions_linux: bool,
    pub file_chmod: Option<String>,
    pub folder_chmod: Option<String>,
    pub chown_group: Option<String>,
}

/// What becomes of an import's source once the import is done, as known before
/// the file is placed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportSourceAfterImport {
    /// Something still needs the source at its path, such as a torrent that is
    /// seeding, or nothing says it will be removed.
    #[default]
    Kept,
    /// The source is removed after the import: it is a move, or the download's
    /// data is removed from its client. Where a hard link is not possible, the
    /// importer may place the source itself instead of a copy of it.
    Disposable,
}

#[derive(Clone)]
pub struct ImportFileExecutionContext {
    client_lane_key: String,
    active_import_stream: Option<crate::ActiveImportStreamHandle>,
    archive_workspace_source: bool,
    source_after_import: ImportSourceAfterImport,
}

impl ImportFileExecutionContext {
    pub fn new(client_id: &str, client_type: &str) -> Self {
        let client_lane_key = [client_id, client_type]
            .into_iter()
            .map(str::trim)
            .find(|value| !value.is_empty())
            .unwrap_or("unknown-client")
            .to_ascii_lowercase();
        Self {
            client_lane_key,
            active_import_stream: None,
            archive_workspace_source: false,
            source_after_import: ImportSourceAfterImport::Kept,
        }
    }

    pub fn client_lane_key(&self) -> &str {
        &self.client_lane_key
    }

    /// Marks the source as output the archive extractor wrote into its own
    /// workspace. That file is Scryer's scratch, so the importer may place it
    /// by rename instead of linking or copying it.
    pub fn with_archive_workspace_source(mut self, archive_workspace_source: bool) -> Self {
        self.archive_workspace_source = archive_workspace_source;
        self
    }

    pub fn archive_workspace_source(&self) -> bool {
        self.archive_workspace_source
    }

    /// States what becomes of the source once the import is done.
    pub fn with_source_after_import(
        mut self,
        source_after_import: ImportSourceAfterImport,
    ) -> Self {
        self.source_after_import = source_after_import;
        self
    }

    pub fn source_after_import(&self) -> ImportSourceAfterImport {
        self.source_after_import
    }

    pub fn with_active_import_stream(
        mut self,
        active_import_stream: crate::ActiveImportStreamHandle,
    ) -> Self {
        self.active_import_stream = Some(active_import_stream);
        self
    }

    pub fn cancellation_token(&self) -> Option<crate::ImportCancellation> {
        self.active_import_stream
            .as_ref()
            .map(crate::ActiveImportStreamHandle::cancellation_token)
    }

    pub async fn mark_active_import_placing(&self) {
        if let Some(stream) = &self.active_import_stream {
            stream.mark_placing().await;
        }
    }

    pub async fn mark_active_import_copying(&self) {
        if let Some(stream) = &self.active_import_stream {
            stream.mark_copying().await;
        }
    }

    pub async fn mark_active_import_finalizing(&self) {
        if let Some(stream) = &self.active_import_stream {
            stream.mark_finalizing().await;
        }
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod import_file_execution_context_tests {
    use super::ImportFileExecutionContext;

    #[test]
    fn normalizes_client_id_before_falling_back_to_type() {
        assert_eq!(
            ImportFileExecutionContext::new(" Client-A ", "SABnzbd").client_lane_key(),
            "client-a"
        );
        assert_eq!(
            ImportFileExecutionContext::new("", " qBittorrent ").client_lane_key(),
            "qbittorrent"
        );
        assert_eq!(
            ImportFileExecutionContext::new(" ", " ").client_lane_key(),
            "unknown-client"
        );
    }
}

#[async_trait]
pub trait FileImporter: Send + Sync {
    async fn snapshot_import_source(
        &self,
        source: &Path,
    ) -> AppResult<scryer_domain::ImportSourceSnapshot>;

    /// Put the operator's configured permissions on a file a *location
    /// operation* placed (FR-031).
    ///
    /// Imports get their modes as part of `import_file_with_…_permissions`,
    /// but a verified move writes the destination itself, so it needs a way to
    /// ask for the same treatment afterwards. The default is deliberately a
    /// no-op: an importer that cannot set modes must never guess at them, and a
    /// move must not silently change access an operator did not configure.
    async fn apply_placed_file_permissions(
        &self,
        path: &Path,
        permissions: &ImportFilePermissions,
    ) -> AppResult<()> {
        let _ = (path, permissions);
        Ok(())
    }

    /// Directory twin of [`FileImporter::apply_placed_file_permissions`].
    async fn apply_placed_directory_permissions(
        &self,
        path: &Path,
        permissions: &ImportFilePermissions,
    ) -> AppResult<()> {
        let _ = (path, permissions);
        Ok(())
    }

    async fn import_file(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    ) -> AppResult<ImportFileResult>;

    async fn import_file_with_progress(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
    ) -> AppResult<ImportFileResult> {
        let _ = progress;
        self.import_file(source, dest, mode, expected_source).await
    }

    async fn import_file_with_progress_and_permissions(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
    ) -> AppResult<ImportFileResult> {
        let _ = permissions;
        self.import_file_with_progress(source, dest, mode, expected_source, progress)
            .await
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "file placement keeps transfer, permission, source-snapshot, and lane context explicit"
    )]
    async fn import_file_with_execution_context(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
        context: &ImportFileExecutionContext,
    ) -> AppResult<ImportFileResult> {
        let _ = context;
        self.import_file_with_progress_and_permissions(
            source,
            dest,
            mode,
            expected_source,
            progress,
            permissions,
        )
        .await
    }

    /// [`FileImporter::import_file_with_execution_context`] with the operator's
    /// verification depth (FR-045).
    ///
    /// An importer that copies bytes must compute the streaming CRC + BLAKE3
    /// during the copy, prove the destination at `depth` before the source
    /// becomes removable (FR-044), and report both on
    /// [`ImportFileResult::verification`]. The default ignores the depth and
    /// delegates: an importer that cannot verify reports no verification rather
    /// than an unfounded pass.
    #[expect(
        clippy::too_many_arguments,
        reason = "file placement keeps transfer, permission, source-snapshot, lane, and verification context explicit"
    )]
    async fn import_file_verified_with_execution_context(
        &self,
        source: &Path,
        dest: &Path,
        mode: scryer_domain::ImportMode,
        expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
        progress: Option<ImportFileTransferProgressSender>,
        permissions: &ImportFilePermissions,
        context: &ImportFileExecutionContext,
        depth: crate::location::model::VerificationDepth,
    ) -> AppResult<ImportFileResult> {
        let _ = depth;
        self.import_file_with_execution_context(
            source,
            dest,
            mode,
            expected_source,
            progress,
            permissions,
            context,
        )
        .await
    }

    async fn remove_import_source_after_verified_import(
        &self,
        guard: scryer_domain::ImportSourceCleanupGuard,
        final_dest_path: &Path,
    ) -> AppResult<()>;

    async fn remove_import_source_after_verified_import_with_context(
        &self,
        guard: scryer_domain::ImportSourceCleanupGuard,
        final_dest_path: &Path,
        context: &ImportFileExecutionContext,
    ) -> AppResult<()> {
        let _ = context;
        self.remove_import_source_after_verified_import(guard, final_dest_path)
            .await
    }

    /// Whether the library file a re-run found already imported is the
    /// download's file itself; see
    /// [`crate::library_file_is_import_source_blocking`]. An importer that
    /// gives each source a turn runs it in that turn, since the check may
    /// set the source aside for a moment. The default has no turns to take.
    async fn library_file_is_import_source(
        &self,
        source: &Path,
        library_path: &Path,
        depth: VerificationDepth,
    ) -> AppResult<bool> {
        let (source, library_path) = (source.to_path_buf(), library_path.to_path_buf());
        tokio::task::spawn_blocking(move || {
            crate::library_file_is_import_source_blocking(&source, &library_path, depth)
        })
        .await
        .map_err(|error| AppError::Repository(format!("library file check failed: {error}")))?
    }

    /// Whether the library file an import found is the download's file
    /// itself, as far as reads that never set the download's file aside can
    /// tell; see [`crate::library_file_sameness_without_set_aside_blocking`].
    /// An importer that gives each source a turn runs it in that turn, since
    /// it may put back a source an earlier check set aside. The default has
    /// no turns to take.
    async fn library_file_sameness_without_set_aside(
        &self,
        source: &Path,
        library_path: &Path,
        depth: VerificationDepth,
    ) -> AppResult<crate::LibraryFileSameness> {
        let (source, library_path) = (source.to_path_buf(), library_path.to_path_buf());
        tokio::task::spawn_blocking(move || {
            crate::library_file_sameness_without_set_aside_blocking(&source, &library_path, depth)
        })
        .await
        .map_err(|error| AppError::Repository(format!("library file check failed: {error}")))?
    }
}

/// Set once an analysis has begun to read its file. One that still waits for
/// its turn among other analyses has not.
#[derive(Clone, Debug, Default)]
pub struct AnalysisStart(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl AnalysisStart {
    pub fn note(&self) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn begun(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[async_trait]
pub trait MediaAnalyzer: Send + Sync {
    async fn diagnose_file(
        &self,
        _path: PathBuf,
        _selection: scryer_media_types::DiscSelection,
    ) -> AppResult<scryer_media_types::StructuralDiagnostics> {
        Err(crate::AppError::validation_refused(
            crate::PortReason::StructuralDiagnosticsUnsupportedAnalyzer,
            "structural diagnostics are unsupported by this analyzer",
        ))
    }
    async fn analyze_file(&self, path: PathBuf) -> AppResult<MediaAnalysisOutcome>;
    /// [`Self::analyze_file`], noting in `start` when the file begins to be
    /// read. An analyzer that makes no analysis wait begins at once.
    async fn analyze_file_noting_start(
        &self,
        path: PathBuf,
        start: &AnalysisStart,
    ) -> AppResult<MediaAnalysisOutcome> {
        start.note();
        self.analyze_file(path).await
    }
    async fn analyze_file_with_selection(
        &self,
        path: PathBuf,
        selection: scryer_media_types::DiscSelection,
    ) -> AppResult<MediaAnalysisOutcome> {
        if selection.title_id.is_some() || !selection.episode_mappings.is_empty() {
            return Err(crate::AppError::validation_refused(
                crate::PortReason::DiscTitleSelectionUnsupportedAnalyzer,
                "disc title selection is unsupported by this analyzer",
            ));
        }
        self.analyze_file(path).await
    }
}

/// One row off the full-hash backfill queue (FR-047).
///
/// Deliberately narrow: the job hashes a path, so it only needs the identity,
/// the path, and the recorded size to sanity-check against. Hydrating whole
/// media-file records to walk a catalog-sized queue would defeat the "low
/// impact" half of the requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaFileHashCandidate {
    pub id: String,
    pub title_id: String,
    /// Stored-path string; the job resolves it through
    /// [`crate::stored_paths`] like every other path consumer.
    pub file_path: String,
    pub size_bytes: i64,
}

#[async_trait]
pub trait MediaFileRepository: Send + Sync {
    /// Stable, bounded pages of files in an explicit score-refresh selection.
    async fn score_refresh_page(
        &self,
        _selection: &crate::ScoreRefreshSelection,
        _after: &str,
    ) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "score refresh selection is unavailable".into(),
        ))
    }

    /// Last explicitly requested evaluation; reading it never runs scoring.
    async fn get_score_evaluation(
        &self,
        _file_id: &str,
    ) -> AppResult<Option<crate::quality::evaluations::FileScoreEvaluation>> {
        Ok(None)
    }

    /// Persist a display evaluation without changing acquisition evidence.
    async fn save_score_evaluation(
        &self,
        _file_id: &str,
        _title_id: &str,
        _evaluation: &crate::quality::evaluations::FileScoreEvaluation,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "score evaluation persistence is unavailable".into(),
        ))
    }

    async fn insert_media_file(&self, input: &InsertMediaFileInput) -> AppResult<String>;

    /// Insert a new file and its verified episode links atomically. A path
    /// already in the catalog returns None without changing any rows.
    async fn insert_scanned_media_file_if_missing(
        &self,
        _input: &InsertMediaFileInput,
        _verified_episode_ids: &[String],
    ) -> AppResult<Option<String>> {
        Err(AppError::Repository(
            "atomic scanned media file insertion is unavailable".into(),
        ))
    }

    /// Fill missing release labels and evidence on the verified existing file
    /// rows of one title. Returns the IDs updated by the guarded write.
    async fn attach_arr_evidence_to_scanned_media_files(
        &self,
        _title_id: &str,
        _files: &[(String, InsertMediaFileInput)],
    ) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "attaching Arr evidence to scanned media files is unavailable".into(),
        ))
    }

    /// Give a catalogued file that names no release the details of the release
    /// its bytes came from. `release` names the row as it was read: its title,
    /// path, size and quality profile. The write is guarded, so a row that
    /// changed since, or that already names a release, is left alone. Returns
    /// whether the row was written.
    async fn attach_release_to_scanned_media_file(
        &self,
        file_id: &str,
        release: &InsertMediaFileInput,
    ) -> AppResult<bool> {
        let _ = (file_id, release);
        Ok(false)
    }

    async fn score_evaluation_episode_ids(&self, file: &TitleMediaFile) -> AppResult<Vec<String>> {
        let mut ids: Vec<_> = self
            .list_media_files_for_title(&file.title_id)
            .await?
            .into_iter()
            .filter(|row| row.id == file.id)
            .filter_map(|row| row.episode_id)
            .collect();
        ids.sort();
        ids.dedup();
        Ok(ids)
    }

    /// Catalog an import's destination, or reuse the row already there, in
    /// one transaction. A reused row takes the input's size and signature,
    /// and its stored hash is cleared unless both are unchanged. `hashes`,
    /// when given, are written in the same transaction as what the import
    /// proved about the file the row now describes.
    async fn claim_import_destination(
        &self,
        input: &InsertMediaFileInput,
        associations: &MediaFileAssociations,
        hashes: Option<&crate::location::model::PersistedContentHashes>,
    ) -> AppResult<ClaimedMediaFile>;

    async fn link_file_to_episode(&self, file_id: &str, episode_id: &str) -> AppResult<()>;

    /// Make `episode_ids` the complete episode link set of one file, in one
    /// transaction. Links whose episode stays in the set keep their row, role
    /// and filler flag; links outside it are removed; missing links are
    /// inserted with the default role. Links of every other file, and the
    /// file on disk, are never touched. A failure leaves the old links intact.
    ///
    /// The write is a compare-and-set against what the caller read: it only
    /// happens while the file still has no import source path, no series
    /// movie link, and exactly `expected_episode_ids` as its links. Otherwise
    /// nothing changes and the result is [`EpisodeLinkReplacement::Skipped`].
    async fn replace_file_episode_links(
        &self,
        file_id: &str,
        expected_episode_ids: &[String],
        episode_ids: &[String],
    ) -> AppResult<EpisodeLinkReplacement>;

    /// Make `request.episode_ids` the episodes `request.file_id` serves, in one
    /// transaction. The file becomes primary for every target. Another file that is
    /// primary for a target either refuses the request or, with `replace`,
    /// stays linked as an additional file. On an episode the file leaves, the
    /// other files keep their role: no additional file is promoted, so the
    /// episode may be left with no primary file. Nothing on disk
    /// is touched and no file row is deleted. Every outcome but
    /// [`EpisodeFileReassignOutcome::Reassigned`] wrote nothing.
    async fn reassign_file_episode_links(
        &self,
        _request: &EpisodeFileReassignRequest,
    ) -> AppResult<EpisodeFileReassignOutcome> {
        Err(AppError::Repository(
            "episode file reassignment is unavailable".into(),
        ))
    }

    /// Undo [`Self::reassign_file_episode_links`]: restore the file's previous
    /// links and the roles of the files it demoted, in one transaction.
    async fn restore_file_episode_links(
        &self,
        _reassignment: &EpisodeFileReassignment,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "episode file reassignment is unavailable".into(),
        ))
    }

    /// Keep `request.file_id` under `request.to_profile_slot`, in one
    /// transaction. The file and each of its episode links arrive primary
    /// where the new quality profile has no primary file for that scope, and
    /// additional where it has one. No other file's role changes: nothing is
    /// promoted under the profile the file left, and nothing is demoted under
    /// the one it joins. Nothing on disk is touched and no row is deleted.
    /// [`MediaFileProfileMoveOutcome::Stale`] wrote nothing.
    async fn move_media_file_profile_slot(
        &self,
        _request: &MediaFileProfileMoveRequest,
    ) -> AppResult<MediaFileProfileMoveOutcome> {
        Err(AppError::Repository(
            "moving a media file to another quality profile is unavailable".into(),
        ))
    }

    /// Undo [`Self::move_media_file_profile_slot`]: the file and its episode
    /// links go back to the quality profile and roles they had, in one
    /// transaction. Where that profile gained a primary file for the same
    /// scope meanwhile, the file comes back additional and the result says so;
    /// no other file's role changes.
    async fn restore_media_file_profile_slot(
        &self,
        _moved: &MediaFileProfileMove,
    ) -> AppResult<MediaFileProfileRestore> {
        Err(AppError::Repository(
            "moving a media file to another quality profile is unavailable".into(),
        ))
    }

    async fn link_file_to_series_movie(
        &self,
        file_id: &str,
        series_movie_link_id: &str,
    ) -> AppResult<()>;

    async fn list_media_files_for_title(&self, title_id: &str) -> AppResult<Vec<TitleMediaFile>>;

    /// The volume each of `file_ids` was last seen alive on, as the disk
    /// service's opaque token, for the files that have one recorded.
    async fn media_file_link_volumes(
        &self,
        _file_ids: &[String],
    ) -> AppResult<HashMap<String, String>> {
        Ok(HashMap::new())
    }

    /// Record the volume each file was seen alive on, by file id, in one
    /// write.
    async fn record_media_file_link_volumes(&self, _volumes: &[(String, String)]) -> AppResult<()> {
        Ok(())
    }

    /// Whether the title owns any live media file, the files
    /// [`Self::list_media_files_for_title`] would list. SQL stores answer
    /// with one indexed existence read; the default supports in-memory
    /// repositories.
    async fn title_has_media_files(&self, title_id: &str) -> AppResult<bool> {
        Ok(!self.list_media_files_for_title(title_id).await?.is_empty())
    }

    /// Compact ownership/cutoff facts for live primary links. SQL stores select
    /// only these columns; the default supports in-memory repositories.
    async fn list_primary_file_cutoffs_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<crate::MediaFileCutoffSummary>> {
        Ok(self
            .list_media_files_for_title(title_id)
            .await?
            .iter()
            .filter(|file| file.role.is_primary())
            .map(crate::MediaFileCutoffSummary::from)
            .collect())
    }

    /// Batch-load media files for many titles. Returns a flat list (each file
    /// carries `title_id`); callers group by that field. The default fans out to
    /// `list_media_files_for_title`; SQL stores override with a single `IN`
    /// query.
    async fn list_media_files_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMediaFile>> {
        let mut files = Vec::new();
        for title_id in title_ids {
            files.extend(self.list_media_files_for_title(title_id).await?);
        }
        Ok(files)
    }

    /// [`Self::list_media_files_for_title`] as summaries: the same rows in the
    /// same order, with nothing read from the stored analysis, attempt or
    /// source. SQL stores select only the summary's columns; the default
    /// supports in-memory repositories.
    async fn list_media_file_summaries_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<MediaFileSummary>> {
        Ok(self
            .list_media_files_for_title(title_id)
            .await?
            .into_iter()
            .map(MediaFileSummary::from)
            .collect())
    }

    /// [`Self::list_media_files_for_titles`] as summaries: the same rows in
    /// the same order.
    async fn list_media_file_summaries_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<MediaFileSummary>> {
        Ok(self
            .list_media_files_for_titles(title_ids)
            .await?
            .into_iter()
            .map(MediaFileSummary::from)
            .collect())
    }

    /// [`Self::list_media_files_for_titles`] as the subtitle facts of each
    /// row: the same rows in the same order. SQL stores read the analysis's
    /// subtitle and audio fields without decoding the rest of it.
    async fn list_media_file_subtitle_facts_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<MediaFileSubtitleFacts>> {
        Ok(self
            .list_media_files_for_titles(title_ids)
            .await?
            .into_iter()
            .map(MediaFileSubtitleFacts::from)
            .collect())
    }

    /// The rows of [`Self::list_media_file_subtitle_facts_for_titles`] that
    /// belong to these files of `title_ids`. SQL stores read the files by id
    /// alone, so a file moved to another title may be among them.
    async fn list_media_file_subtitle_facts_for_files(
        &self,
        title_ids: &[String],
        media_file_ids: &[String],
    ) -> AppResult<Vec<MediaFileSubtitleFacts>> {
        let wanted = media_file_ids.iter().collect::<HashSet<_>>();
        let mut facts = self
            .list_media_file_subtitle_facts_for_titles(title_ids)
            .await?;
        facts.retain(|file| wanted.contains(&file.id));
        Ok(facts)
    }

    /// [`Self::list_live_media_files_for_episode_ids`] as summaries: the same
    /// rows in the same order.
    async fn list_live_media_file_summaries_for_episode_ids(
        &self,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeScopedMediaFileSummary>> {
        Ok(self
            .list_live_media_files_for_episode_ids(title_id, episode_ids)
            .await?
            .into_iter()
            .map(EpisodeScopedMediaFileSummary::from)
            .collect())
    }

    /// [`Self::list_live_media_files_for_titles_episode_ids`] as summaries:
    /// the same titles and rows in the same order.
    async fn list_live_media_file_summaries_for_titles_episode_ids(
        &self,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<Vec<(String, Vec<EpisodeScopedMediaFileSummary>)>> {
        Ok(self
            .list_live_media_files_for_titles_episode_ids(requests)
            .await?
            .into_iter()
            .map(|(title_id, files)| {
                (
                    title_id,
                    files
                        .into_iter()
                        .map(EpisodeScopedMediaFileSummary::from)
                        .collect(),
                )
            })
            .collect())
    }

    async fn list_live_media_files_for_episode_ids(
        &self,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeScopedMediaFile>>;

    /// [`Self::list_live_media_files_for_episode_ids`] for several titles, one
    /// entry per distinct title in `requests`. SQL stores read them together.
    async fn list_live_media_files_for_titles_episode_ids(
        &self,
        requests: &[(String, Vec<String>)],
    ) -> AppResult<Vec<(String, Vec<EpisodeScopedMediaFile>)>> {
        let mut results: Vec<(String, Vec<EpisodeScopedMediaFile>)> = Vec::new();
        for (title_id, _) in requests {
            if results.iter().any(|(id, _)| id == title_id) {
                continue;
            }
            let episode_ids = requests
                .iter()
                .filter(|(id, _)| id == title_id)
                .flat_map(|(_, episode_ids)| episode_ids.iter().cloned())
                .collect::<Vec<_>>();
            let files = self
                .list_live_media_files_for_episode_ids(title_id, &episode_ids)
                .await?;
            results.push((title_id.clone(), files));
        }
        Ok(results)
    }

    async fn list_series_movie_link_ids_with_files_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<String>>;

    /// The episodes of `title_id` that a live media file is linked to, each
    /// once, in no particular order.
    async fn list_episode_ids_with_files_for_title(&self, title_id: &str)
    -> AppResult<Vec<String>>;

    /// The episodes of `title_id` that any stored file is linked to, one
    /// waiting in the recycle bin included, each once. The default answers
    /// for live files only.
    async fn list_linked_episode_ids_for_title(&self, title_id: &str) -> AppResult<Vec<String>> {
        self.list_episode_ids_with_files_for_title(title_id).await
    }

    /// The files of `title_id` that may hold a film: with
    /// `Some(series_movie_link_id)`, the files mapped to that series movie;
    /// with `None`, the files mapped to no series movie. Callers still check
    /// the role. The default filters the title's files; SQL stores read only
    /// the matching ones.
    async fn list_film_files_for_title(
        &self,
        title_id: &str,
        series_movie_link_id: Option<&str>,
    ) -> AppResult<Vec<TitleMediaFile>> {
        Ok(self
            .list_media_files_for_title(title_id)
            .await?
            .into_iter()
            .filter(|file| match series_movie_link_id {
                Some(link_id) => file.series_movie_link_ids.iter().any(|id| id == link_id),
                None => file.series_movie_link_ids.is_empty(),
            })
            .collect())
    }

    /// [`Self::list_film_files_for_title`] as summaries: the same rows in the
    /// same order.
    async fn list_film_file_summaries_for_title(
        &self,
        title_id: &str,
        series_movie_link_id: Option<&str>,
    ) -> AppResult<Vec<MediaFileSummary>> {
        Ok(self
            .list_film_files_for_title(title_id, series_movie_link_id)
            .await?
            .into_iter()
            .map(MediaFileSummary::from)
            .collect())
    }

    /// [`Self::list_series_movie_link_ids_with_files_for_title`] for several
    /// titles: every link id any of them answers, each once. Any number of
    /// ids is accepted; SQL stores read them together.
    async fn list_series_movie_link_ids_with_files_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        let mut link_ids = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for title_id in title_ids {
            for link_id in self
                .list_series_movie_link_ids_with_files_for_title(title_id)
                .await?
            {
                if seen.insert(link_id.clone()) {
                    link_ids.push(link_id);
                }
            }
        }
        Ok(link_ids)
    }

    async fn list_title_media_size_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMediaSizeSummary>>;

    async fn list_collection_media_size_summaries(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<CollectionMediaSizeSummary>> {
        Ok(Vec::new())
    }

    async fn list_episode_media_size_summaries(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<EpisodeMediaSizeSummary>> {
        Ok(Vec::new())
    }

    /// Total byte size of the live media file(s) backing a collection, matched by
    /// the collection's `ordered_path` against `media_files.file_path`. `None`
    /// when nothing is indexed at that path (mirrors the previous filesystem
    /// stat returning no size).
    async fn collection_media_size_bytes(
        &self,
        title_id: &str,
        ordered_path: &str,
    ) -> AppResult<Option<i64>>;

    async fn list_title_quality_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleQualitySummary>>;

    async fn list_title_movie_media_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<TitleMovieMediaSummary>>;

    async fn list_cutoff_unmet_quality_summaries(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<CutoffUnmetQualitySummary>>;

    /// One sweep over library state returning every monitored, fileless scope —
    /// the raw candidates the derived missing-target set is computed from
    ///. Facet shape, availability windows, and filler opt-ins are
    /// application-layer policy applied on top of these rows.
    async fn list_missing_scope_candidates(&self) -> AppResult<MissingScopeCandidates> {
        Ok(MissingScopeCandidates::default())
    }

    async fn list_missing_scope_candidates_for_title(
        &self,
        title_id: Option<&str>,
    ) -> AppResult<MissingScopeCandidates> {
        let mut candidates = self.list_missing_scope_candidates().await?;
        if let Some(title_id) = title_id {
            candidates.episodes.retain(|item| item.title_id == title_id);
            candidates.titles.retain(|item| item.title_id == title_id);
            candidates
                .series_movie_links
                .retain(|item| item.title_id == title_id);
        }
        Ok(candidates)
    }

    /// Explicit title searches may override title monitoring without changing it.
    /// Episode and series-movie monitoring still apply. With
    /// `follow_linked_movies`, a series movie whose film file is linked to a
    /// monitored movie title is left out: it follows that title's imports.
    /// Callers pass false while the Movie facet is off for the instance, so
    /// the series movie searches for itself.
    async fn list_missing_scope_candidates_for_search(
        &self,
        title_id: Option<&str>,
        _respect_title_monitoring: bool,
        _follow_linked_movies: bool,
    ) -> AppResult<MissingScopeCandidates> {
        self.list_missing_scope_candidates_for_title(title_id).await
    }

    /// The missing scopes one quality profile key tracks. The main key reads
    /// as [`Self::list_missing_scope_candidates_for_search`]; an added key
    /// covers only titles whose library adds it, and a scope is missing when
    /// no file under that key holds it. The caller drops titles that switch
    /// the key off.
    async fn list_missing_scope_candidates_for_slot(
        &self,
        title_id: Option<&str>,
        respect_title_monitoring: bool,
        follow_linked_movies: bool,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<MissingScopeCandidates> {
        if profile_slot.is_main() {
            self.list_missing_scope_candidates_for_search(
                title_id,
                respect_title_monitoring,
                follow_linked_movies,
            )
            .await
        } else {
            Ok(MissingScopeCandidates::default())
        }
    }

    /// Episode progress per title. An episode counts as aired when its air
    /// date is on or before `aired_through`.
    async fn list_title_episode_progress_summaries(
        &self,
        title_ids: &[String],
        aired_through: chrono::NaiveDate,
    ) -> AppResult<Vec<TitleEpisodeProgressSummary>>;

    /// Compact row data for episode availability. Implementations must not
    /// hydrate full media-file records for this projection.
    async fn list_episode_media_availability(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<EpisodeMediaAvailability>> {
        Ok(Vec::new())
    }

    /// [`Self::list_episode_media_availability`] for exactly these episodes
    /// rather than every episode of their titles. Each episode's answer is the
    /// one the title-scoped read gives it.
    async fn list_episode_media_availability_for_episodes(
        &self,
        _episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeMediaAvailability>> {
        Ok(Vec::new())
    }

    /// Episode progress per collection of these titles, counting aired
    /// episodes the way [`Self::list_title_episode_progress_summaries`] does.
    async fn list_collection_episode_progress_summaries(
        &self,
        title_ids: &[String],
        aired_through: chrono::NaiveDate,
    ) -> AppResult<Vec<CollectionEpisodeProgressSummary>>;

    async fn update_media_file_analysis(
        &self,
        file_id: &str,
        analysis: MediaFileAnalysis,
    ) -> AppResult<()>;

    /// Publish only while the source row and previous analysis still match.
    async fn update_media_file_analysis_if_unchanged(
        &self,
        expected: &TitleMediaFile,
        analysis: MediaFileAnalysis,
    ) -> AppResult<bool> {
        let _ = (expected, analysis);
        Ok(false)
    }

    /// [`Self::update_media_file_analysis_if_unchanged`] for a file the scan
    /// found replaced in place by an encode: `source`, the row as it was, is
    /// recorded in the same write as the new analysis, unless the file already
    /// has a source.
    async fn update_media_file_analysis_recording_source(
        &self,
        expected: &TitleMediaFile,
        analysis: MediaFileAnalysis,
        source: &crate::MediaFileSource,
    ) -> AppResult<bool> {
        let _ = (expected, analysis, source);
        Err(AppError::Repository(
            "media file sources are unavailable".into(),
        ))
    }

    /// Record what a media file was produced from. A file that already has a
    /// source keeps it, so an encode of an encode stays judged by the
    /// original; returns whether this call recorded the source.
    async fn record_media_file_source(&self, source: &crate::MediaFileSource) -> AppResult<bool> {
        let _ = source;
        Err(AppError::Repository(
            "media file sources are unavailable".into(),
        ))
    }

    /// The recorded sources of the given media files; a file without one is
    /// left out.
    async fn list_media_file_sources(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<crate::MediaFileSource>> {
        let _ = file_ids;
        Err(AppError::Repository(
            "media file sources are unavailable".into(),
        ))
    }

    /// A placed transcode's record, when its source row keeps one. Read only
    /// by itself: file reads and source reads leave it out.
    async fn media_file_transcode_record(
        &self,
        media_file_id: &str,
    ) -> AppResult<Option<crate::transcoding::record::TranscodeRecord>> {
        let _ = media_file_id;
        Err(AppError::Repository(
            "media file sources are unavailable".into(),
        ))
    }

    /// `(file id, stored path)` of each of the title's files of `size_bytes`
    /// whose recorded source is of `kind` and lived at `source_file_path`.
    /// SQL stores read the title's size-matched rows from the covering
    /// title index and only their source rows; the default reads the title.
    async fn list_media_files_produced_from(
        &self,
        title_id: &str,
        kind: crate::MediaFileSourceKind,
        source_file_path: &str,
        size_bytes: i64,
    ) -> AppResult<Vec<(String, String)>> {
        Ok(self
            .list_media_files_for_title(title_id)
            .await?
            .into_iter()
            .filter(|file| {
                file.size_bytes == size_bytes
                    && file.source.as_deref().is_some_and(|source| {
                        source.kind == kind && source.file_path == source_file_path
                    })
            })
            .map(|file| (file.id, file.file_path))
            .collect())
    }

    /// Keep an unsuccessful attempt separate from the last successful analysis.
    async fn list_media_files_needing_analysis(
        &self,
        library_id: &str,
        revision: u32,
        retry_before: chrono::DateTime<chrono::Utc>,
        limit: usize,
    ) -> AppResult<Vec<TitleMediaFile>> {
        let _ = (library_id, revision, retry_before, limit);
        Ok(Vec::new())
    }

    /// Retain an unsuccessful attempt only while its source and saved selection match.
    async fn record_media_analysis_attempt(
        &self,
        expected: &TitleMediaFile,
        analysis: &MediaFileAnalysis,
    ) -> AppResult<bool> {
        let _ = (expected, analysis);
        Ok(false)
    }

    async fn update_media_file_source_signature(
        &self,
        file_id: &str,
        size_bytes: i64,
        source_signature_scheme: Option<String>,
        source_signature_value: Option<String>,
    ) -> AppResult<()>;

    /// Refresh sampled evidence and invalidate stale full hashes atomically.
    /// Stores without this capability must preserve the old evidence on error.
    async fn refresh_media_file_source_signature(
        &self,
        file_id: &str,
        size_bytes: i64,
        source_signature_scheme: Option<String>,
        source_signature_value: Option<String>,
        invalidate_full_hashes: bool,
    ) -> AppResult<()> {
        if invalidate_full_hashes {
            return Err(AppError::Repository(
                "atomic source signature refresh is unsupported".into(),
            ));
        }
        self.update_media_file_source_signature(
            file_id,
            size_bytes,
            source_signature_scheme,
            source_signature_value,
        )
        .await
    }

    /// One page of the full-hash backfill queue (FR-047), ordered by id so the
    /// cursor is a plain "everything after this id" and the ordering survives a
    /// restart. Rows that already carry a full hash are excluded by the
    /// migration 0205 partial index, so the queue drains monotonically.
    ///
    /// The default is an empty queue: a repository that does not implement the
    /// backfill simply has no work, never phantom work.
    async fn list_media_files_missing_full_hash(
        &self,
        after_id: Option<&str>,
        limit: u32,
    ) -> AppResult<Vec<MediaFileHashCandidate>> {
        let _ = (after_id, limit);
        Ok(Vec::new())
    }

    /// Persist the 0205 columns for one file. Writes all four together so a row
    /// can never carry a hash whose vintage or CRC algorithm is unknown.
    async fn update_media_file_content_hashes(
        &self,
        file_id: &str,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<()> {
        let _ = (file_id, hashes);
        Ok(())
    }

    /// Publish a backfill only if the unhashed row still describes the file read.
    /// Unsupported stores leave the row queued rather than writing without a guard.
    async fn update_media_file_content_hashes_if_unchanged(
        &self,
        expected: &TitleMediaFile,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<bool> {
        let _ = (expected, hashes);
        Ok(false)
    }

    /// Clear the 0205 columns, putting the file back on the backfill queue
    /// (FR-046). Returns whether a row actually changed.
    async fn clear_media_file_content_hashes(&self, file_id: &str) -> AppResult<bool> {
        let _ = file_id;
        Ok(false)
    }

    /// The whole-file hash stored on `row`, by the row's id or by its title
    /// and stored path. `None` when the row is absent or holds no hash. The
    /// default stores nothing.
    async fn stored_media_file_full_hash(
        &self,
        row: &crate::disk::HashRow,
    ) -> AppResult<Option<crate::location::model::PersistedContentHashes>> {
        let _ = row;
        Ok(None)
    }

    /// Store a whole-file hash, with its mark, on `row` while the row still
    /// records `size_bytes`. Returns whether a row changed. The default
    /// stores nothing.
    async fn record_media_file_full_hash(
        &self,
        row: &crate::disk::HashRow,
        size_bytes: i64,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<bool> {
        let _ = (row, size_bytes, hashes);
        Ok(false)
    }

    /// Fill the acquisition-time columns of a row a recycle-bin restore
    /// recreated from what the recycled row recorded. Only columns the row has
    /// no value for are written, so anything the rescan did establish stands.
    /// Returns whether the row exists.
    async fn restore_media_file_acquisition_metadata(
        &self,
        file_id: &str,
        snapshot: &crate::recycle_bin::RecycledMediaRowSnapshot,
    ) -> AppResult<bool> {
        let _ = (file_id, snapshot);
        Ok(false)
    }

    async fn update_media_file_path(&self, file_id: &str, file_path: &str) -> AppResult<()>;

    /// `update_media_file_path` for each `(file id, path)` pair, in order. The
    /// SQL store writes them in one transaction, so on an error nothing is
    /// kept and a caller can replay the pairs one by one. The default runs
    /// them one by one, stopping at the first error.
    async fn update_media_file_paths(&self, paths: &[(String, String)]) -> AppResult<()> {
        for (file_id, file_path) in paths {
            self.update_media_file_path(file_id, file_path).await?;
        }
        Ok(())
    }

    async fn set_media_file_roles_for_title(
        &self,
        title_id: &str,
        primary_file_id: &str,
        additional_file_ids: &[String],
    ) -> AppResult<()>;

    async fn set_media_file_roles_for_episode(
        &self,
        title_id: &str,
        episode_id: &str,
        primary_file_id: &str,
        additional_file_ids: &[String],
    ) -> AppResult<()>;

    /// `set_media_file_roles_for_episode` with no additional files, for each
    /// of `episode_ids`. The SQL store writes them in one transaction, so on
    /// an error nothing is kept and a caller can replay the episodes one by
    /// one. The default runs them one by one, stopping at the first error;
    /// each write is idempotent, so a replay after it ends the same.
    async fn set_primary_media_file_for_episodes(
        &self,
        title_id: &str,
        episode_ids: &[String],
        primary_file_id: &str,
    ) -> AppResult<()> {
        for episode_id in episode_ids {
            self.set_media_file_roles_for_episode(title_id, episode_id, primary_file_id, &[])
                .await?;
        }
        Ok(())
    }

    /// Swap `old_file_id` for `replacement_file_id` and give the replacement
    /// its final path. The replacement takes the role each replaced file held
    /// for every episode it is linked to in the same quality profile: the
    /// old file's, and that of each of `superseded_file_ids`, the other files
    /// the same upgrade replaces, which step down to additional for those
    /// episodes. The SQL store does this in the transaction of the swap.
    /// The default keeps no roles.
    async fn replace_media_file_for_upgrade(
        &self,
        old_file_id: &str,
        replacement_file_id: &str,
        replacement_file_path: &str,
        _superseded_file_ids: &[String],
    ) -> AppResult<()> {
        // The replacement inherits the replaced file's role; it is recorded
        // as additional until this swap.
        let old_file = self.get_media_file_by_id(old_file_id).await?;
        self.delete_media_file(old_file_id).await?;
        self.update_media_file_path(replacement_file_id, replacement_file_path)
            .await?;
        // An episode file's role is the episode's; a movie file's is the
        // title's.
        match old_file {
            Some(old) if old.role.is_primary() => match old.episode_id.as_deref() {
                Some(episode_id) => {
                    self.set_media_file_roles_for_episode(
                        &old.title_id,
                        episode_id,
                        replacement_file_id,
                        &[],
                    )
                    .await
                }
                None => {
                    self.set_media_file_roles_for_title(&old.title_id, replacement_file_id, &[])
                        .await
                }
            },
            _ => Ok(()),
        }
    }

    async fn mark_scan_failed(&self, file_id: &str, error: &str) -> AppResult<()>;

    async fn get_media_file_by_id(&self, file_id: &str) -> AppResult<Option<TitleMediaFile>>;

    /// The rows of `file_ids` that exist, as `get_media_file_by_id` reports
    /// them. Order is not guaranteed. SQL stores read them in id chunks;
    /// the default reads each row.
    async fn list_media_files_by_ids(&self, file_ids: &[String]) -> AppResult<Vec<TitleMediaFile>> {
        let mut files = Vec::with_capacity(file_ids.len());
        for file_id in file_ids {
            files.extend(self.get_media_file_by_id(file_id).await?);
        }
        Ok(files)
    }

    /// [`Self::get_media_file_by_id`] as a summary: the same row.
    async fn get_media_file_summary_by_id(
        &self,
        file_id: &str,
    ) -> AppResult<Option<MediaFileSummary>> {
        Ok(self
            .get_media_file_by_id(file_id)
            .await?
            .map(MediaFileSummary::from))
    }

    /// [`Self::list_media_files_by_ids`] as summaries: the same rows.
    async fn list_media_file_summaries_by_ids(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<MediaFileSummary>> {
        Ok(self
            .list_media_files_by_ids(file_ids)
            .await?
            .into_iter()
            .map(MediaFileSummary::from)
            .collect())
    }

    /// `(file id, title id)` for each of `file_ids` that has a row, the
    /// owner `get_media_file_by_id` reports. Order is not guaranteed. SQL
    /// stores read only the two columns; the default reads each row.
    async fn list_media_file_title_ids(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let mut owners = Vec::with_capacity(file_ids.len());
        for file_id in file_ids {
            if let Some(file) = self.get_media_file_by_id(file_id).await? {
                owners.push((file_id.clone(), file.title_id));
            }
        }
        Ok(owners)
    }

    /// One page of the live media files in a scope, with its totals when they
    /// are asked for. Filtered, ordered, paged, counted and summed by the
    /// store.
    async fn library_media_files_page(
        &self,
        _request: &crate::LibraryMediaFilePageRequest,
    ) -> AppResult<crate::LibraryMediaFilePage> {
        Err(AppError::Repository(
            "the media file page is unavailable".into(),
        ))
    }

    /// The distinct quality labels, best first, and release groups, by name,
    /// among the live media files in a scope: at most `limit` of each.
    async fn library_media_file_filter_options(
        &self,
        _scope: &crate::LibraryMediaFileScope,
        _limit: usize,
    ) -> AppResult<crate::LibraryMediaFileFilterOptions> {
        Err(AppError::Repository(
            "media file filter options are unavailable".into(),
        ))
    }

    /// `(file id, episode id)` for every episode link of `file_ids`. Order is
    /// not guaranteed. SQL stores read only the links; the default reads each
    /// file's.
    async fn list_media_file_episode_ids(
        &self,
        file_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        let mut links = Vec::new();
        for file_id in file_ids {
            if let Some(file) = self.get_media_file_by_id(file_id).await? {
                for episode_id in self.score_evaluation_episode_ids(&file).await? {
                    links.push((file_id.clone(), episode_id));
                }
            }
        }
        Ok(links)
    }

    /// `(file id, stored path)` for each of `file_ids` that has a row, the
    /// path `get_media_file_by_id` reports. Order is not guaranteed. SQL
    /// stores read only the two columns; the default reads each row.
    async fn list_media_file_paths(&self, file_ids: &[String]) -> AppResult<Vec<(String, String)>> {
        let mut paths = Vec::with_capacity(file_ids.len());
        for file_id in file_ids {
            if let Some(file) = self.get_media_file_by_id(file_id).await? {
                paths.push((file_id.clone(), file.file_path));
            }
        }
        Ok(paths)
    }

    /// `(file id, stored path)` of each live file of the title whose size is
    /// `size_bytes`, each file once: the files
    /// [`Self::list_media_files_for_title`] lists with that size. SQL stores
    /// read only the two columns; the default reads the title's files.
    async fn list_title_media_file_paths_of_size(
        &self,
        title_id: &str,
        size_bytes: i64,
    ) -> AppResult<Vec<(String, String)>> {
        let mut seen = std::collections::HashSet::new();
        Ok(self
            .list_media_files_for_title(title_id)
            .await?
            .into_iter()
            .filter(|file| file.size_bytes == size_bytes && seen.insert(file.id.clone()))
            .map(|file| (file.id, file.file_path))
            .collect())
    }

    async fn get_media_file_by_path(&self, file_path: &str) -> AppResult<Option<TitleMediaFile>>;

    /// Batch-load media files by path, pairing each hit with the path that was
    /// asked for. Callers key results by the requested path because a stored
    /// path may differ from it (Windows matches case- and separator-insensitively),
    /// so the row's own `file_path` is not a reliable lookup key. Paths without a
    /// tracked file are absent. The default fans out to `get_media_file_by_path`;
    /// SQL stores override with one query.
    async fn list_media_files_by_paths(
        &self,
        file_paths: &[String],
    ) -> AppResult<Vec<(String, TitleMediaFile)>> {
        let mut media_files = Vec::with_capacity(file_paths.len());
        for file_path in file_paths {
            if let Some(media_file) = self.get_media_file_by_path(file_path).await? {
                media_files.push((file_path.clone(), media_file));
            }
        }
        Ok(media_files)
    }

    /// [`Self::get_media_file_by_path`] as a summary: the same row.
    async fn get_media_file_summary_by_path(
        &self,
        file_path: &str,
    ) -> AppResult<Option<MediaFileSummary>> {
        Ok(self
            .get_media_file_by_path(file_path)
            .await?
            .map(MediaFileSummary::from))
    }

    /// [`Self::list_media_files_by_paths`] as summaries: the same pairs in
    /// the same order.
    async fn list_media_file_summaries_by_paths(
        &self,
        file_paths: &[String],
    ) -> AppResult<Vec<(String, MediaFileSummary)>> {
        Ok(self
            .list_media_files_by_paths(file_paths)
            .await?
            .into_iter()
            .map(|(path, file)| (path, MediaFileSummary::from(file)))
            .collect())
    }

    async fn delete_media_file(&self, file_id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait AcquisitionScopeStateRepository: Send + Sync {
    async fn upsert_acquisition_scope_state(
        &self,
        item: &AcquisitionScopeState,
    ) -> AppResult<String>;

    /// Get-or-create the acquisition-state row for `item`'s scope. An existing
    /// row is returned untouched — state rows are written only by the events
    /// that change them (grabs, pauses, searches), never re-seeded.
    async fn ensure_acquisition_scope_state(
        &self,
        item: &AcquisitionScopeState,
    ) -> AppResult<String> {
        // One row per scope and quality profile key.
        if let Some(existing) = self
            .get_acquisition_scope_state_for_scope_in_slot(
                &item.title_id,
                AcquisitionScopeKey::of(item),
                &item.profile_slot,
            )
            .await?
        {
            return Ok(existing.id);
        }
        self.upsert_acquisition_scope_state(item).await?;
        Ok(item.id.clone())
    }

    async fn update_acquisition_scope_status(
        &self,
        id: &str,
        status: &str,
        last_search_at: Option<&str>,
        grabbed_release: Option<&str>,
    ) -> AppResult<()>;

    /// Stamp the scope's last active-search time — cooldown state read by the
    /// upgrade policy and failed-grab staleness checks.
    async fn record_acquisition_scope_search_attempt(
        &self,
        id: &str,
        last_search_at: &str,
    ) -> AppResult<()>;

    async fn transition_acquisition_scope_to_grabbed(
        &self,
        transition: &AcquisitionScopeGrabTransition,
    ) -> AppResult<()> {
        self.update_acquisition_scope_status(
            &transition.id,
            AcquisitionScopeStatus::Grabbed.as_str(),
            transition.last_search_at.as_deref(),
            Some(&transition.grabbed_release),
        )
        .await
    }

    /// Get-or-create each candidate's row, then mark it grabbed with
    /// `grabbed_release`, keeping the row's stored `last_search_at`. Applied in
    /// order; the first failure stops the run and is returned. SQL stores run
    /// the whole batch in one transaction and, if it fails, replay this
    /// per-row path so the end state matches it.
    async fn ensure_acquisition_scopes_grabbed(
        &self,
        candidates: &[AcquisitionScopeState],
        grabbed_release: &str,
    ) -> AppResult<()> {
        ensure_acquisition_scopes_grabbed_per_row(self, candidates, grabbed_release).await
    }

    async fn transition_acquisition_scope_to_completed(
        &self,
        transition: &AcquisitionScopeCompleteTransition,
    ) -> AppResult<()> {
        self.update_acquisition_scope_status(
            &transition.id,
            AcquisitionScopeStatus::Completed.as_str(),
            transition.last_search_at.as_deref(),
            transition.grabbed_release.as_deref(),
        )
        .await
    }

    /// Mark a scope completed.
    ///
    /// `landed_import` says whether a file actually landed for this scope, which
    /// is the only thing the old `current_score` argument was ever used for
    /// here: a landed import clears the in-flight grab, while a passive scan or
    /// manual completion leaves it alone. It used to be inferred from
    /// `current_score.is_some()`, which read a score as a flag.
    async fn complete_acquisition_scope_for_title(
        &self,
        title_id: &str,
        episode_id: Option<&str>,
        last_search_at: Option<&str>,
        landed_import: bool,
    ) -> AppResult<bool> {
        let Some(wanted) = self
            .get_acquisition_scope_state_for_title(title_id, episode_id)
            .await?
        else {
            return Ok(false);
        };

        self.transition_acquisition_scope_to_completed(&AcquisitionScopeCompleteTransition {
            id: wanted.id,
            last_search_at: last_search_at.map(str::to_string),
            grabbed_release: if landed_import {
                None
            } else {
                wanted.grabbed_release
            },
        })
        .await?;

        Ok(true)
    }

    /// [`Self::complete_acquisition_scope_for_title`] for the row stored under
    /// any scope key, such as a series-movie link's: the row is completed
    /// whatever its status, with `last_search_at` set and the in-flight grab
    /// cleared only when `landed_import`. Returns whether a row was there.
    /// SQL stores complete it in one keyed statement, so a transition between
    /// a read and the write cannot be overwritten with stale values. The
    /// default reads the row and then writes it.
    async fn complete_acquisition_scope_for_key(
        &self,
        title_id: &str,
        scope: AcquisitionScopeKey<'_>,
        last_search_at: Option<&str>,
        landed_import: bool,
    ) -> AppResult<bool> {
        let Some(wanted) = self
            .get_acquisition_scope_state_for_scope(title_id, scope)
            .await?
        else {
            return Ok(false);
        };
        self.transition_acquisition_scope_to_completed(&AcquisitionScopeCompleteTransition {
            id: wanted.id,
            last_search_at: last_search_at.map(str::to_string),
            grabbed_release: if landed_import {
                None
            } else {
                wanted.grabbed_release
            },
        })
        .await?;
        Ok(true)
    }

    /// [`Self::complete_acquisition_scope_for_key`] for the row one of the
    /// title's quality profiles keeps for `scope`; main is exactly the plain
    /// call. Completing one profile's row never completes another's.
    async fn complete_acquisition_scope_for_key_in_slot(
        &self,
        title_id: &str,
        scope: AcquisitionScopeKey<'_>,
        profile_slot: &scryer_domain::ProfileSlot,
        last_search_at: Option<&str>,
        landed_import: bool,
    ) -> AppResult<bool> {
        if profile_slot.is_main() {
            return self
                .complete_acquisition_scope_for_key(title_id, scope, last_search_at, landed_import)
                .await;
        }
        let Some(wanted) = self
            .get_acquisition_scope_state_for_scope_in_slot(title_id, scope, profile_slot)
            .await?
        else {
            return Ok(false);
        };
        self.transition_acquisition_scope_to_completed(&AcquisitionScopeCompleteTransition {
            id: wanted.id,
            last_search_at: last_search_at.map(str::to_string),
            grabbed_release: if landed_import {
                None
            } else {
                wanted.grabbed_release
            },
        })
        .await?;
        Ok(true)
    }

    /// [`Self::complete_acquisition_scopes_for_episodes`] for the rows one of
    /// the title's quality profiles keeps; main is exactly the plain call.
    async fn complete_acquisition_scopes_for_episodes_in_slot(
        &self,
        title_id: &str,
        episode_ids: &[String],
        profile_slot: &scryer_domain::ProfileSlot,
        last_search_at: Option<&str>,
        landed_import: bool,
    ) -> AppResult<()> {
        if profile_slot.is_main() {
            return self
                .complete_acquisition_scopes_for_episodes(
                    title_id,
                    episode_ids,
                    last_search_at,
                    landed_import,
                )
                .await;
        }
        for episode_id in episode_ids {
            self.complete_acquisition_scope_for_key_in_slot(
                title_id,
                AcquisitionScopeKey::Episode(episode_id),
                profile_slot,
                last_search_at,
                landed_import,
            )
            .await?;
        }
        Ok(())
    }

    /// `complete_acquisition_scope_for_title` for each episode of one title.
    /// The SQL store writes them in one statement, so on an error nothing is
    /// kept and a caller can replay the episodes one by one. The default runs
    /// them one by one, stopping at the first error.
    async fn complete_acquisition_scopes_for_episodes(
        &self,
        title_id: &str,
        episode_ids: &[String],
        last_search_at: Option<&str>,
        landed_import: bool,
    ) -> AppResult<()> {
        for episode_id in episode_ids {
            self.complete_acquisition_scope_for_title(
                title_id,
                Some(episode_id),
                last_search_at,
                landed_import,
            )
            .await?;
        }
        Ok(())
    }

    async fn transition_acquisition_scope_to_paused(
        &self,
        transition: &AcquisitionScopePauseTransition,
    ) -> AppResult<()> {
        self.update_acquisition_scope_status(
            &transition.id,
            AcquisitionScopeStatus::Paused.as_str(),
            transition.last_search_at.as_deref(),
            transition.grabbed_release.as_deref(),
        )
        .await
    }

    /// Re-open a scope for acquisition after a failed grab, a rejected import,
    /// or an operator replacement: status back to `wanted`, the in-flight grab
    /// cleared, the upgrade-baseline score and search cooldown preserved. The
    /// convergence re-open (coverage invalidation) is the caller's second half — this
    /// only resets the state row.
    async fn transition_acquisition_scope_to_reopened(&self, id: &str) -> AppResult<()> {
        let Some(existing) = self.get_acquisition_scope_state_by_id(id).await? else {
            return Ok(());
        };
        self.update_acquisition_scope_status(
            id,
            AcquisitionScopeStatus::Wanted.as_str(),
            existing.last_search_at.as_deref(),
            None,
        )
        .await
    }

    async fn get_acquisition_scope_state_for_title(
        &self,
        title_id: &str,
        episode_id: Option<&str>,
    ) -> AppResult<Option<AcquisitionScopeState>>;

    /// The one acquisition state row for `scope` under `title_id`, read by the
    /// scope's own key. Returns the same projection as the list read.
    async fn get_acquisition_scope_state_for_scope(
        &self,
        title_id: &str,
        scope: AcquisitionScopeKey<'_>,
    ) -> AppResult<Option<AcquisitionScopeState>>;

    /// [`Self::get_acquisition_scope_state_for_scope`] under one of the
    /// title's quality profiles; the plain read is the main profile's. A
    /// double that keeps no added profiles finds none.
    async fn get_acquisition_scope_state_for_scope_in_slot(
        &self,
        title_id: &str,
        scope: AcquisitionScopeKey<'_>,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        if profile_slot.is_main() {
            self.get_acquisition_scope_state_for_scope(title_id, scope)
                .await
        } else {
            Ok(None)
        }
    }

    async fn delete_acquisition_scope_states_for_title(&self, title_id: &str) -> AppResult<()>;

    /// [`Self::delete_acquisition_scope_states_for_title`] for every title in
    /// `title_ids`. The default issues one call per title and stops at the
    /// first failure; SQL stores delete the rows in one transaction.
    async fn delete_acquisition_scope_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<()> {
        for title_id in title_ids {
            self.delete_acquisition_scope_states_for_title(title_id)
                .await?;
        }
        Ok(())
    }

    async fn delete_acquisition_scope_states_for_collection(
        &self,
        collection_id: &str,
    ) -> AppResult<()>;

    async fn delete_acquisition_scope_states_for_series_movie_link(
        &self,
        series_movie_link_id: &str,
    ) -> AppResult<()>;

    /// [`Self::delete_acquisition_scope_states_for_series_movie_link`] for
    /// every link in `series_movie_link_ids`. The default issues one call per
    /// link and stops at the first failure; SQL stores delete the rows in one
    /// transaction.
    async fn delete_acquisition_scope_states_for_series_movie_links(
        &self,
        series_movie_link_ids: &[String],
    ) -> AppResult<()> {
        for link_id in series_movie_link_ids {
            self.delete_acquisition_scope_states_for_series_movie_link(link_id)
                .await?;
        }
        Ok(())
    }

    async fn delete_acquisition_scope_states_for_episode(&self, episode_id: &str) -> AppResult<()>;

    /// [`Self::delete_acquisition_scope_states_for_episode`] for every episode
    /// in `episode_ids`. The default issues one call per episode and stops at
    /// the first failure; SQL stores delete the rows in one transaction.
    async fn delete_acquisition_scope_states_for_episodes(
        &self,
        episode_ids: &[String],
    ) -> AppResult<()> {
        for episode_id in episode_ids {
            self.delete_acquisition_scope_states_for_episode(episode_id)
                .await?;
        }
        Ok(())
    }

    async fn insert_release_decision(&self, decision: &ReleaseDecision) -> AppResult<String>;

    /// `insert_release_decision` for each decision in order, one result per
    /// decision. SQL stores write the batch in one transaction and replay it
    /// row by row if that fails, so each result matches the per-row call.
    /// The decisions are taken by value so a store can move them to the
    /// thread that prepares them instead of copying them.
    async fn insert_release_decisions(
        &self,
        decisions: Vec<ReleaseDecision>,
    ) -> Vec<AppResult<String>> {
        let mut results = Vec::with_capacity(decisions.len());
        for decision in &decisions {
            results.push(self.insert_release_decision(decision).await);
        }
        results
    }

    async fn get_acquisition_scope_state_by_id(
        &self,
        id: &str,
    ) -> AppResult<Option<AcquisitionScopeState>>;

    /// [`Self::get_acquisition_scope_state_by_id`], with the latest release
    /// decision's explanation left out when `explanation` skips it. The
    /// default reads the whole row; SQL stores leave the column in storage.
    async fn get_acquisition_scope_state_by_id_reading(
        &self,
        id: &str,
        explanation: crate::ExplanationRead,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        let mut state = self.get_acquisition_scope_state_by_id(id).await?;
        if explanation == crate::ExplanationRead::Skip
            && let Some(decision) = state
                .as_mut()
                .and_then(|state| state.latest_release_decision.as_mut())
        {
            decision.explanation_json = None;
        }
        Ok(state)
    }

    /// Batch-load acquisition scope states (wanted items) by id for dataloaders.
    /// Missing ids are absent from the result. The default fans out to
    /// `get_acquisition_scope_state_by_id`; SQL stores override with `IN`.
    async fn list_acquisition_scope_states_by_ids(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let mut states = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(state) = self.get_acquisition_scope_state_by_id(id).await? {
                states.push(state);
            }
        }
        Ok(states)
    }

    /// The status of each acquisition scope state in `ids`, without the rest
    /// of the row. Missing ids are absent from the result. The default reads
    /// whole rows; SQL stores override it with a primary-key read of two
    /// columns.
    async fn list_acquisition_scope_statuses_by_ids(
        &self,
        ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, AcquisitionScopeStatus>> {
        Ok(self
            .list_acquisition_scope_states_by_ids(ids)
            .await?
            .into_iter()
            .map(|state| (state.id, state.status))
            .collect())
    }

    async fn list_acquisition_scope_states(
        &self,
        query: AcquisitionScopeStatesQuery,
    ) -> AppResult<Vec<AcquisitionScopeState>>;

    /// The scope coordinates of every state row in one of `statuses`, and
    /// nothing else of the row. The default reads the full rows; SQL stores
    /// override with a read of the four coordinate columns.
    async fn list_acquisition_scope_coordinates_for_statuses(
        &self,
        statuses: &[AcquisitionScopeStatus],
    ) -> AppResult<Vec<AcquisitionScopeCoordinates>> {
        Ok(self
            .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
                statuses: statuses
                    .iter()
                    .map(|status| status.as_str().to_string())
                    .collect(),
                limit: i64::MAX,
                ..AcquisitionScopeStatesQuery::default()
            })
            .await?
            .into_iter()
            .filter(|state| statuses.contains(&state.status))
            .map(|state| AcquisitionScopeCoordinates {
                title_id: state.title_id,
                episode_id: state.episode_id,
                collection_id: state.collection_id,
                series_movie_link_id: state.series_movie_link_id,
                profile_slot: state.profile_slot,
            })
            .collect())
    }

    /// Batch-load every acquisition scope state for many titles. Returns a flat
    /// list (each state carries `title_id`); callers group by that field. The
    /// default fans out via `list_acquisition_scope_states`; SQL stores override
    /// with a single `IN` query over `title_id`.
    async fn list_acquisition_scope_states_for_title_ids(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let mut states = Vec::new();
        for title_id in title_ids {
            states.extend(
                self.list_acquisition_scope_states(AcquisitionScopeStatesQuery {
                    title_id: Some(title_id.clone()),
                    limit: i64::MAX,
                    ..AcquisitionScopeStatesQuery::default()
                })
                .await?,
            );
        }
        Ok(states)
    }

    /// The same set of rows as
    /// [`Self::list_acquisition_scope_states_for_title_ids`], with
    /// `latest_release_decision` left empty. For callers that never read the
    /// decision; SQL stores skip its join and blob. Row order is not part of
    /// the contract: a long id list is read in several statements, and the two
    /// calls may return the rows in different orders. A caller that needs an
    /// order sorts or groups the result itself.
    async fn list_acquisition_scope_states_for_title_ids_without_decisions(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let mut states = self
            .list_acquisition_scope_states_for_title_ids(title_ids)
            .await?;
        for state in &mut states {
            state.latest_release_decision = None;
        }
        Ok(states)
    }

    /// The title's mismatch-recovery scopes, the rows
    /// `AcquisitionScopeStatesQuery::mismatch_recovery_eligible_only` selects,
    /// with an id after `after_id`, in id order, at most `limit` of them, and
    /// with `latest_release_decision` left empty. Paging on the id, which
    /// never changes, keeps every eligible row in exactly one page while rows
    /// are updated or share an `updated_at`. The default reads the eligible
    /// rows through [`Self::list_acquisition_scope_states`]; SQL stores
    /// override it with one keyset read without the decision join.
    async fn list_mismatch_recovery_scopes_for_title(
        &self,
        title_id: &str,
        after_id: Option<&str>,
        limit: i64,
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let mut states = self
            .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
                statuses: vec![AcquisitionScopeStatus::Wanted.as_str().to_string()],
                title_id: Some(title_id.to_string()),
                mismatch_recovery_eligible_only: true,
                limit: i64::MAX,
                ..AcquisitionScopeStatesQuery::default()
            })
            .await?;
        states.retain(|state| after_id.is_none_or(|after| state.id.as_str() > after));
        states.sort_by(|left, right| left.id.cmp(&right.id));
        states.truncate(usize::try_from(limit).unwrap_or(0));
        for state in &mut states {
            state.latest_release_decision = None;
        }
        Ok(states)
    }

    /// The `grabbed` scopes of the titles in `title_ids`, newest `updated_at`
    /// first and then by id, with `latest_release_decision` left empty. The
    /// default filters
    /// [`Self::list_acquisition_scope_states_for_title_ids_without_decisions`];
    /// SQL stores override it with a read that filters on the status.
    async fn list_grabbed_acquisition_scopes_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let mut states = self
            .list_acquisition_scope_states_for_title_ids_without_decisions(title_ids)
            .await?;
        states.retain(|state| state.status == AcquisitionScopeStatus::Grabbed);
        states.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(states)
    }

    /// The newest release decision of each acquisition scope state in `ids`,
    /// keyed by state id: the decision
    /// [`Self::list_acquisition_scope_states_by_ids`] attaches. A state with
    /// no decision, or a missing id, is absent. The default reads whole rows;
    /// SQL stores override it with a read of the decision columns, chunked to
    /// stay under the bind limit.
    ///
    /// With [`ExplanationRead::Skip`] each decision comes back without its
    /// explanation.
    async fn list_latest_release_decisions_for_acquisition_scope_states(
        &self,
        ids: &[String],
        explanation: crate::ExplanationRead,
    ) -> AppResult<std::collections::HashMap<String, ReleaseDecision>> {
        Ok(self
            .list_acquisition_scope_states_by_ids(ids)
            .await?
            .into_iter()
            .filter_map(|state| {
                state.latest_release_decision.map(|mut decision| {
                    if explanation == crate::ExplanationRead::Skip {
                        decision.explanation_json = None;
                    }
                    (state.id, decision)
                })
            })
            .collect())
    }

    async fn count_acquisition_scope_states(
        &self,
        query: AcquisitionScopeStatesQuery,
    ) -> AppResult<i64>;

    /// The acquisition state rows of `title_id` counted per status, in no
    /// particular order; a status with no rows is absent. The default reads
    /// the title's rows; SQL stores override it with one grouped count.
    async fn tally_acquisition_scope_states_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<AcquisitionScopeStatusTally>> {
        let states = self
            .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
                title_id: Some(title_id.to_string()),
                limit: i64::MAX,
                ..AcquisitionScopeStatesQuery::default()
            })
            .await?;
        let mut tallies: Vec<AcquisitionScopeStatusTally> = Vec::new();
        for state in states {
            let index = match tallies
                .iter()
                .position(|tally| tally.status == state.status)
            {
                Some(index) => index,
                None => {
                    tallies.push(AcquisitionScopeStatusTally {
                        status: state.status,
                        count: 0,
                        mismatch_recovery_eligible: 0,
                        latest_search_at: None,
                    });
                    tallies.len() - 1
                }
            };
            let tally = &mut tallies[index];
            tally.count += 1;
            tally.mismatch_recovery_eligible += i64::from(state.mismatch_recovery_eligible);
            if state.last_search_at > tally.latest_search_at {
                tally.latest_search_at = state.last_search_at;
            }
        }
        Ok(tallies)
    }

    /// A page of `title_id`'s decisions, newest first; with
    /// [`crate::ExplanationRead::Skip`] each comes back without its
    /// explanation.
    async fn list_release_decisions_for_title(
        &self,
        title_id: &str,
        limit: i64,
        offset: i64,
        explanation: crate::ExplanationRead,
    ) -> AppResult<Vec<ReleaseDecision>>;

    /// A page of `wanted_item_id`'s decisions, newest first; with
    /// [`crate::ExplanationRead::Skip`] each comes back without its
    /// explanation.
    async fn list_release_decisions_for_acquisition_scope_state(
        &self,
        wanted_item_id: &str,
        limit: i64,
        offset: i64,
        explanation: crate::ExplanationRead,
    ) -> AppResult<Vec<ReleaseDecision>>;

    async fn count_release_decisions_for_title(&self, title_id: &str) -> AppResult<i64>;

    async fn count_release_decisions_for_acquisition_scope_state(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<i64>;

    /// Decision codes of the newest `sample` decisions across the instance,
    /// counted in the store, and how many decisions there are in all.
    async fn tally_recent_release_decision_codes(
        &self,
        sample: i64,
    ) -> AppResult<ReleaseDecisionCodeTally>;
}

/// Decision codes counted over the newest decisions of the whole instance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReleaseDecisionCodeTally {
    /// Every decision stored.
    pub total_rows: i64,
    /// The decisions the codes were counted over, newest first.
    pub sampled: i64,
    /// `(decision code, count)` over the sampled decisions, by code.
    pub by_code: Vec<(String, i64)>,
}

/// One row at a time: ensure, read back `last_search_at`, mark grabbed.
pub async fn ensure_acquisition_scopes_grabbed_per_row<
    R: AcquisitionScopeStateRepository + ?Sized,
>(
    repo: &R,
    candidates: &[AcquisitionScopeState],
    grabbed_release: &str,
) -> AppResult<()> {
    for candidate in candidates {
        let id = repo.ensure_acquisition_scope_state(candidate).await?;
        let existing = repo.get_acquisition_scope_state_by_id(&id).await?;
        repo.transition_acquisition_scope_to_grabbed(&AcquisitionScopeGrabTransition {
            id,
            last_search_at: existing.and_then(|state| state.last_search_at),
            grabbed_release: grabbed_release.to_string(),
        })
        .await?;
    }
    Ok(())
}

#[async_trait]
pub trait PendingReleaseRepository: Send + Sync {
    async fn insert_pending_release(&self, release: &PendingRelease) -> AppResult<String>;
    /// Record another observation without refreshing its original delay clock.
    async fn insert_pending_release_with_role(
        &self,
        release: &PendingRelease,
        role: PendingReleaseRole,
    ) -> AppResult<String>;
    async fn insert_pending_release_observation(
        &self,
        release: &PendingRelease,
        observation: &PendingReleaseObservation,
    ) -> AppResult<String>;
    async fn list_expired_pending_releases(&self, now: &str) -> AppResult<Vec<PendingRelease>>;
    async fn list_waiting_pending_releases(&self) -> AppResult<Vec<PendingRelease>>;
    /// Whether [`Self::list_expired_pending_releases`] would return any row for
    /// `now`: a waiting row whose delay has run out, answered without reading
    /// one.
    async fn has_expired_pending_releases(&self, now: &str) -> AppResult<bool> {
        Ok(!self.list_expired_pending_releases(now).await?.is_empty())
    }
    /// One page of the waiting and standby rows no indexer observed (the rows
    /// an external announcement parked), in id order after `after_id`.
    async fn list_waiting_indexerless_pending_releases(
        &self,
        after_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PendingRelease>> {
        let mut rows: Vec<_> = self
            .list_waiting_pending_releases()
            .await?
            .into_iter()
            .filter(|row| row.indexer_id.is_none())
            .filter(|row| after_id.is_none_or(|after| row.id.as_str() > after))
            .collect();
        rows.sort_by(|left, right| left.id.cmp(&right.id));
        rows.truncate(limit);
        Ok(rows)
    }
    /// Active rows whose indexer observation did not include a publish time.
    /// Callers use `added_at` plus the current policy to decide review timing.
    async fn list_active_release_age_unknown_pending_releases(
        &self,
    ) -> AppResult<Vec<PendingRelease>>;
    async fn get_pending_release(&self, id: &str) -> AppResult<Option<PendingRelease>>;
    async fn list_pending_releases_for_wanted_item(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<Vec<PendingRelease>>;
    async fn list_pending_releases_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<PendingRelease>>;
    /// Fresh active rows for RSS decisions, plus explicitly replayed rows whose
    /// frozen listing must survive a status change since feed intake. Every
    /// returned row belongs to `title_id`, including replayed IDs.
    async fn list_active_pending_releases_for_title(
        &self,
        title_id: &str,
        replay_ids: &[String],
    ) -> AppResult<Vec<PendingRelease>> {
        Ok(self
            .list_pending_releases_for_title(title_id)
            .await?
            .into_iter()
            .filter(|pending| {
                matches!(
                    pending.status,
                    PendingReleaseStatus::Waiting
                        | PendingReleaseStatus::Standby
                        | PendingReleaseStatus::Processing
                        | PendingReleaseStatus::NeedsReview
                ) || replay_ids.contains(&pending.id)
            })
            .collect())
    }
    /// Return one page of `waiting` pending releases matching `query` plus the
    /// total number of matching rows. Filtering, ordering, limit/offset, and the
    /// count are all computed in storage.
    async fn list_pending_releases_page(
        &self,
        query: PendingReleasesPageQuery,
    ) -> AppResult<(Vec<PendingRelease>, i64)>;
    async fn update_pending_release_status(
        &self,
        id: &str,
        status: PendingReleaseStatus,
        grabbed_at: Option<&str>,
    ) -> AppResult<()>;
    /// Terminal policy rejection is retained as audit history, not deleted.
    /// Only an active row (waiting, standby, processing or needs review) is
    /// expired; a row that has already left the active set, such as one
    /// grabbed or superseded meanwhile, keeps its status, and the call still
    /// returns `Ok(())`.
    async fn expire_pending_release(&self, id: &str, decision_code: &str) -> AppResult<()>;
    async fn mark_release_age_unknown_pending_release_needs_review(
        &self,
        id: &str,
        decision_code: &str,
    ) -> AppResult<()>;
    async fn update_pending_release_delay_until(
        &self,
        id: &str,
        delay_until: &str,
    ) -> AppResult<()>;
    /// Keep a `waiting` row waiting until `delay_until` under
    /// `decision_code`, as when no download client could take it. A row that
    /// has left `waiting` meanwhile is left alone.
    async fn defer_waiting_pending_release(
        &self,
        id: &str,
        delay_until: &str,
        decision_code: &str,
    ) -> AppResult<()>;
    async fn list_standby_pending_releases_for_wanted_item(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<Vec<PendingRelease>>;
    /// Standby rows for a title, ordered best-first for cross-episode pack
    /// recovery.
    async fn list_standby_pending_releases_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<PendingRelease>>;
    /// `standby` row counts grouped by wanted item, for the given items only —
    /// one query, so a Wanted page never reads the whole standby table.
    async fn count_standby_pending_releases_for_wanted_items(
        &self,
        wanted_item_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, i64>>;
    async fn delete_standby_pending_releases_for_wanted_item(
        &self,
        wanted_item_id: &str,
    ) -> AppResult<()>;
    async fn list_all_standby_pending_releases(&self) -> AppResult<Vec<PendingRelease>>;
    /// The wanted items that hold at least one `standby` row, each once,
    /// without reading the rows. The default reads them; SQL stores override
    /// it with a distinct read of the wanted-item index.
    async fn list_standby_wanted_item_ids(&self) -> AppResult<Vec<String>> {
        let mut ids = self
            .list_all_standby_pending_releases()
            .await?
            .into_iter()
            .map(|release| release.wanted_item_id)
            .collect::<Vec<_>>();
        ids.sort();
        ids.dedup();
        Ok(ids)
    }
    async fn compare_and_set_pending_release_status(
        &self,
        id: &str,
        current_status: PendingReleaseStatus,
        next_status: PendingReleaseStatus,
        grabbed_at: Option<&str>,
    ) -> AppResult<bool>;
    /// Retire the caller's freshly judged lower-or-equal pending candidates.
    /// The caller computes overlap and excludes a pending winner, if any.
    async fn retire_lower_or_equal_overlapping_pending_releases(
        &self,
        lower_or_equal_ids: &[String],
    ) -> AppResult<()>;
    async fn delete_pending_releases_for_title(&self, title_id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait BlocklistRepository: Send + Sync {
    /// Records the block, or does nothing when it is already recorded.
    ///
    /// `Ok(true)` means a new row was written. Idempotence is the schema's job
    /// -- two unique indexes, one per key shape -- not a read-then-write in
    /// application code, so concurrent writers cannot both insert.
    async fn block(&self, entry: &NewBlocklistEntry) -> AppResult<bool>;

    async fn list_for_title(&self, title_id: &str, limit: usize) -> AppResult<Vec<BlocklistEntry>>;

    /// The title's rows whose normalized release name is one of
    /// `normalized_release_names` or whose infohash is one of `info_hashes`,
    /// however old. Both lists arrive normalized; either may be empty, and
    /// any length is accepted.
    async fn list_matching_for_title(
        &self,
        title_id: &str,
        normalized_release_names: &[String],
        info_hashes: &[String],
    ) -> AppResult<Vec<crate::BlocklistMatch>>;

    async fn list_all(&self, limit: usize, offset: usize) -> AppResult<(Vec<BlocklistEntry>, i64)>;

    /// One entry by id. The clear path resolves the entry this way for its
    /// permission check — a paged scan over `list_all` would make entries past
    /// the page silently unclearable.
    async fn get(&self, id: &str) -> AppResult<Option<BlocklistEntry>>;

    /// Whether this release is already blocked for the title, using the same
    /// key [`BlocklistRepository::block`] writes.
    async fn is_blocked(
        &self,
        title_id: &str,
        indexer_id: &str,
        release_name: &str,
        info_hash: Option<&str>,
    ) -> AppResult<bool>;

    async fn remove(&self, id: &str) -> AppResult<()>;

    async fn delete_for_title(&self, title_id: &str) -> AppResult<()>;

    /// Drops every block recorded against one indexer. Called when the indexer
    /// is deleted: its rows can never match again, but they would still render.
    async fn delete_for_indexer(&self, indexer_id: &str) -> AppResult<()>;

    // ── Bad files ───────────────────────────────────────────────────────────

    /// The content identities of the title's bad-file entries, with each
    /// entry's id. One read serves a whole import unit of work.
    async fn list_content_identities_for_title(
        &self,
        _title_id: &str,
    ) -> AppResult<Vec<(String, scryer_domain::BlocklistContentIdentity)>> {
        Ok(Vec::new())
    }

    /// The content identities the import gate refuses for the title: every
    /// bad-file entry except those only wrong-content reports confirmed.
    async fn list_import_blocking_identities_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<(String, scryer_domain::BlocklistContentIdentity)>> {
        self.list_content_identities_for_title(title_id).await
    }

    /// The title's bad-file entry with this content identity that the import
    /// gate refuses, if any.
    async fn find_content_block(
        &self,
        _title_id: &str,
        _identity: &scryer_domain::BlocklistContentIdentity,
    ) -> AppResult<Option<BlocklistEntry>> {
        Ok(None)
    }

    /// Which of these files are marked bad.
    async fn marked_bad_file_ids(
        &self,
        _file_ids: &[String],
    ) -> AppResult<std::collections::HashSet<String>> {
        Ok(std::collections::HashSet::new())
    }

    /// The stored path of the reported file behind each of these bad-file
    /// entries, where a report is still kept.
    async fn bad_file_paths(
        &self,
        _entry_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, String>> {
        Ok(std::collections::HashMap::new())
    }

    /// Delete one entry, clear the bad-file stamp from the files it marked
    /// and name the reports it confirmed, in one transaction.
    async fn remove_and_unmark(&self, _id: &str) -> AppResult<Vec<crate::UnmarkedMediaIssue>> {
        Err(AppError::Repository(
            "bad-file entries are not supported by this repository".into(),
        ))
    }

    /// Record a report. A reporter sending the same report again gets the
    /// first one back, with `false` because no row was written.
    async fn submit_media_issue(
        &self,
        _issue: &crate::NewMediaIssue,
    ) -> AppResult<(scryer_domain::MediaIssue, bool)> {
        Err(AppError::Repository(
            "media issues are not supported by this repository".into(),
        ))
    }

    /// One report, read with the same `ReplacementImported` rule as
    /// [`BlocklistRepository::list_media_issues`].
    async fn get_media_issue(&self, _id: &str) -> AppResult<Option<scryer_domain::MediaIssue>> {
        Ok(None)
    }

    /// Link a pending report to the rule decision trace evaluated for it.
    async fn set_media_issue_rule_decision(&self, _id: &str, _decision_id: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "media issues are not supported by this repository".into(),
        ))
    }

    /// One page of the library's reports, newest first. A report whose
    /// replacement search ran reads as `ReplacementImported` once a file not
    /// marked bad was imported for its media after the report last changed.
    async fn list_media_issues(
        &self,
        _library_id: &str,
        _status: Option<scryer_domain::MediaIssueStatus>,
        _limit: usize,
        _offset: usize,
    ) -> AppResult<Vec<scryer_domain::MediaIssue>> {
        Ok(Vec::new())
    }

    /// One newest-first page across the authorized libraries in a review queue.
    async fn list_media_issue_queue(
        &self,
        _library_ids: &[String],
        _status: Option<scryer_domain::MediaIssueStatus>,
        _reporter_user_id: Option<&str>,
        _limit: usize,
        _offset: usize,
    ) -> AppResult<Vec<scryer_domain::MediaIssue>> {
        Err(AppError::Repository(
            "media issue review queue is not supported by this repository".into(),
        ))
    }

    /// Mark the reported file bad: write or extend the title's blocklist
    /// entry, stamp the matching files and approve the report, in one
    /// transaction. `Ok(false)` when the report was no longer pending.
    async fn confirm_media_issue(&self, _confirm: crate::ConfirmMediaIssue<'_>) -> AppResult<bool> {
        Err(AppError::Repository(
            "media issues are not supported by this repository".into(),
        ))
    }

    async fn reject_media_issue(
        &self,
        _id: &str,
        _reviewer_user_id: Option<&str>,
    ) -> AppResult<Option<scryer_domain::MediaIssue>> {
        Err(AppError::Repository(
            "media issues are not supported by this repository".into(),
        ))
    }

    /// Set the execution status. `Ok(false)` when nothing changed.
    async fn set_media_issue_execution_status(
        &self,
        _id: &str,
        _status: scryer_domain::MediaIssueExecutionStatus,
        _error_code: Option<&str>,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "media issues are not supported by this repository".into(),
        ))
    }

    /// Operator-confirmed recycles a restart interrupted, oldest first.
    async fn interrupted_media_issue_recycles(
        &self,
        _limit: usize,
    ) -> AppResult<Vec<crate::MediaIssueRecycleIntent>> {
        Ok(Vec::new())
    }

    async fn save_media_issue_recycle_receipt(
        &self,
        _id: &str,
        _receipt_json: &str,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "media issues are not supported by this repository".into(),
        ))
    }

    async fn get_media_issue_recycle_receipt(&self, _id: &str) -> AppResult<Option<String>> {
        Ok(None)
    }

    /// Start a failed removal again under a newly confirmed fingerprint, and
    /// drop the receipt of the removal it replaces. The caller has proven the
    /// reported file is still in place. `Ok(false)` when the removal was no
    /// longer a failed one.
    async fn restart_media_issue_recycle(
        &self,
        _id: &str,
        _preview_fingerprint: &str,
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "media issues are not supported by this repository".into(),
        ))
    }

    /// The preview fingerprint the operator confirmed for the report's recycle.
    async fn get_media_issue_recycle_fingerprint(&self, _id: &str) -> AppResult<Option<String>> {
        Ok(None)
    }
}

#[async_trait]
pub trait RuleSetRepository: Send + Sync {
    async fn list_rule_sets(&self) -> AppResult<Vec<RuleSet>>;
    async fn list_enabled_rule_sets(&self) -> AppResult<Vec<RuleSet>>;
    async fn get_rule_set(&self, id: &str) -> AppResult<Option<RuleSet>>;
    async fn create_rule_set(&self, rule_set: &RuleSet) -> AppResult<()>;
    async fn update_rule_set(&self, rule_set: &RuleSet) -> AppResult<()>;
    /// The stored builder document of one rule set, as canonical JSON text.
    async fn get_rule_set_builder_model(&self, id: &str) -> AppResult<Option<String>>;
    /// [`Self::create_rule_set`] storing `builder_model` in the same write.
    async fn create_rule_set_with_builder_model(
        &self,
        rule_set: &RuleSet,
        builder_model: Option<&str>,
    ) -> AppResult<()>;
    /// [`Self::update_rule_set`] replacing the stored builder document with
    /// `builder_model` (`None` clears it) in the same write.
    async fn update_rule_set_with_builder_model(
        &self,
        rule_set: &RuleSet,
        builder_model: Option<&str>,
    ) -> AppResult<()>;
    async fn delete_rule_set(&self, id: &str) -> AppResult<()>;
    async fn record_rule_set_history(
        &self,
        rule_set_id: &str,
        action: RuleSetHistoryAction,
        rego_source: Option<&str>,
        actor_id: Option<&str>,
    ) -> AppResult<()>;
    async fn get_rule_set_by_managed_key(&self, key: &str) -> AppResult<Option<RuleSet>>;
    async fn delete_rule_set_by_managed_key(&self, key: &str) -> AppResult<()>;
    async fn list_rule_sets_by_managed_key_prefix(&self, prefix: &str) -> AppResult<Vec<RuleSet>>;

    /// The name of every rule set.
    async fn list_rule_set_names(&self) -> AppResult<Vec<String>> {
        Ok(self
            .list_rule_sets()
            .await?
            .into_iter()
            .map(|rule_set| rule_set.name)
            .collect())
    }

    /// Inserts new rule sets and their history in one transaction: all of them
    /// are written, or none.
    async fn create_rule_sets(
        &self,
        _rule_sets: &[RuleSet],
        _history: &[RuleSetHistoryChange],
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "batched rule set writes are not configured".to_string(),
        ))
    }

    async fn list_rule_pack_installations(&self) -> AppResult<Vec<RulePackInstallation>> {
        Ok(Vec::new())
    }

    async fn get_rule_pack_installation(
        &self,
        _pack_id: &str,
    ) -> AppResult<Option<RulePackInstallation>> {
        Ok(None)
    }

    async fn find_rule_pack_installation_by_rule_set_id(
        &self,
        _rule_set_id: &str,
    ) -> AppResult<Option<RulePackInstallation>> {
        Ok(None)
    }

    /// Applies the pack metadata, stable membership mapping, rule rows and
    /// audit history as one optimistic-concurrency transaction. `false` means
    /// the pack did not have `expected_revision` (or already exists on create).
    async fn apply_rule_pack_installation(
        &self,
        _installation: &RulePackInstallation,
        _expected_revision: Option<i64>,
        _changed_rule_sets: &[RuleSet],
        _history: &[RuleSetHistoryChange],
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "rule pack persistence is not configured".to_string(),
        ))
    }

    /// Removes the pack's rules and installation, and records the pack as
    /// dismissed, in one transaction. Installing it again clears the record.
    async fn uninstall_rule_pack(
        &self,
        _pack_id: &str,
        _expected_revision: i64,
        _history: &[RuleSetHistoryChange],
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "rule pack persistence is not configured".to_string(),
        ))
    }

    /// Whether the pack was uninstalled and not installed again since.
    async fn is_rule_pack_dismissed(&self, _pack_id: &str) -> AppResult<bool> {
        Ok(false)
    }

    async fn copy_rule_pack_rule_set_to_custom(
        &self,
        _pack_id: &str,
        _source_rule_set_id: &str,
        _custom_rule_set: &RuleSet,
        _expected_revision: i64,
        _history: &[RuleSetHistoryChange],
    ) -> AppResult<bool> {
        Err(AppError::Repository(
            "rule pack persistence is not configured".to_string(),
        ))
    }
}

/// How many of a rule set's history rows keep their Rego source. Older rows
/// keep who did what and when, without the source.
pub const RULE_SET_HISTORY_SOURCES_KEPT: usize = 3;

/// What happened to a rule set, as its history records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleSetHistoryAction {
    /// A user created the rule.
    Created,
    /// A user edited the rule.
    Updated,
    /// A user deleted the rule.
    Deleted,
    /// A user turned the rule on.
    Enabled,
    /// A user turned the rule off.
    Disabled,
    /// An upgrade changed the rule to follow the bundled policy.
    BuiltinPolicyUpdated,
    /// The bundled pack was installed at startup.
    BuiltinTrashSeeded,
    /// A rule from before tracked packs became a member of one.
    RulePackAdopted,
    /// The rule reads an input that no longer exists and was turned off.
    RetiredInputDisabled,
    /// The rule arrived with a pack.
    RulePackInstalled,
    /// The rule's settings in its pack changed.
    RulePackSettingsUpdated,
    /// The rule was copied from a pack into a user rule.
    RulePackRuleCopied,
    /// The pack rule was turned off because a user copied it.
    RulePackRuleDisabledAfterCopy,
    /// A newer version of the pack no longer carries the rule.
    RulePackRuleDropped,
    /// The pack was uninstalled.
    RulePackUninstalled,
    /// A newer version of the pack was applied to the rule.
    RulePackUpdated,
}

impl RuleSetHistoryAction {
    pub const ALL: [Self; 16] = [
        Self::Created,
        Self::Updated,
        Self::Deleted,
        Self::Enabled,
        Self::Disabled,
        Self::BuiltinPolicyUpdated,
        Self::BuiltinTrashSeeded,
        Self::RulePackAdopted,
        Self::RetiredInputDisabled,
        Self::RulePackInstalled,
        Self::RulePackSettingsUpdated,
        Self::RulePackRuleCopied,
        Self::RulePackRuleDisabledAfterCopy,
        Self::RulePackRuleDropped,
        Self::RulePackUninstalled,
        Self::RulePackUpdated,
    ];

    /// The stored code.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Deleted => "deleted",
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::BuiltinPolicyUpdated => "builtin_policy_updated",
            Self::BuiltinTrashSeeded => "builtin_trash_seeded",
            Self::RulePackAdopted => "rule_pack_adopted",
            Self::RetiredInputDisabled => "retired_input_disabled",
            Self::RulePackInstalled => "rule_pack_installed",
            Self::RulePackSettingsUpdated => "rule_pack_settings_updated",
            Self::RulePackRuleCopied => "rule_pack_rule_copied",
            Self::RulePackRuleDisabledAfterCopy => "rule_pack_rule_disabled_after_copy",
            Self::RulePackRuleDropped => "rule_pack_rule_dropped",
            Self::RulePackUninstalled => "rule_pack_uninstalled",
            Self::RulePackUpdated => "rule_pack_updated",
        }
    }

    /// The action a stored code names, or `None` for a code this version does
    /// not know.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.as_str() == code)
    }

    /// Whether the action is recorded for a new source. Such a row says
    /// nothing when the source is the one already on record, so it is not
    /// written. Every other action is a fact of its own.
    pub const fn records_new_source(self) -> bool {
        match self {
            Self::Updated | Self::RulePackUpdated => true,
            Self::Created
            | Self::Deleted
            | Self::Enabled
            | Self::Disabled
            | Self::BuiltinPolicyUpdated
            | Self::BuiltinTrashSeeded
            | Self::RulePackAdopted
            | Self::RetiredInputDisabled
            | Self::RulePackInstalled
            | Self::RulePackSettingsUpdated
            | Self::RulePackRuleCopied
            | Self::RulePackRuleDisabledAfterCopy
            | Self::RulePackRuleDropped
            | Self::RulePackUninstalled => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSetHistoryChange {
    pub rule_set_id: String,
    pub action: RuleSetHistoryAction,
    pub rego_source: Option<String>,
    pub actor_id: Option<String>,
}

/// Persistence for user-authored lifecycle rules.
///
/// Rule sets and their matcher revisions are two tables but one unit of change:
/// a rule set with no revision has no matcher and no action, so
/// [`Self::create_rule_set`] and [`Self::add_revision`] must each write both
/// rows in a single transaction.
#[async_trait]
pub trait LifecycleRuleSetRepository: Send + Sync {
    async fn list_rule_sets(&self) -> AppResult<Vec<LifecycleRuleSet>>;

    async fn get_rule_set(&self, id: &str) -> AppResult<Option<LifecycleRuleSet>>;

    /// Insert the rule set and its first revision atomically.
    async fn create_rule_set(
        &self,
        rule_set: &LifecycleRuleSet,
        revision: &LifecycleRuleRevision,
    ) -> AppResult<()>;

    /// Like [`Self::create_rule_set`], but writes nothing and returns `false`
    /// when a rule set already carries one of `taken_names`. The check and the
    /// insert share one transaction.
    async fn create_rule_set_unless_named(
        &self,
        rule_set: &LifecycleRuleSet,
        revision: &LifecycleRuleRevision,
        taken_names: &[String],
    ) -> AppResult<bool> {
        let existing = self.list_rule_sets().await?;
        if existing
            .iter()
            .any(|existing| taken_names.contains(&existing.name))
        {
            return Ok(false);
        }
        self.create_rule_set(rule_set, revision).await?;
        Ok(true)
    }

    /// The names of the rule sets whose name starts with `prefix`, matched
    /// case-sensitively.
    async fn list_rule_set_names_with_prefix(&self, prefix: &str) -> AppResult<Vec<String>> {
        Ok(self
            .list_rule_sets()
            .await?
            .into_iter()
            .map(|rule_set| rule_set.name)
            .filter(|name| name.starts_with(prefix))
            .collect())
    }

    /// Append `revision`, repoint the rule set at it, drop an enabled rule to
    /// dry run flagged as edited since it was enabled, and clear its deletion
    /// confirmation — all atomically. Existing revisions are never rewritten.
    ///
    /// The disarm is part of the same write on purpose: the confirmation
    /// acknowledges the blast radius of one specific source, so it must never
    /// outlive the revision it was given for. A new revision that left the
    /// rule enabled would execute destructively under an acknowledgement given
    /// for a source that no longer exists.
    ///
    /// `max_titles_per_run` replaces the rule's per-fire maximum in the same
    /// write when `Some` (`Some(None)` clears it); `None` keeps the stored
    /// one, so a source that gains a delete head can gain its maximum in the
    /// same save.
    async fn add_revision(
        &self,
        revision: &LifecycleRuleRevision,
        max_titles_per_run: Option<Option<u32>>,
        updated_at: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Append `revision` and repoint the rule set at it, keeping its state,
    /// atomically. The write only applies while the rule's current revision
    /// is the one `revision` follows; otherwise it writes nothing and refuses
    /// with `LIFECYCLE_RULE_REVISION_CONFLICT`.
    ///
    /// The state stored at write time is kept, never raised: a concurrent
    /// disable stands. When `keep_enabled` is false an enabled rule drops to
    /// dry run (the edit flag is left as it was), for a revision whose
    /// actions change nothing or an edit that read the rule as not enabled.
    ///
    /// The deletion confirmation is cleared, except that
    /// `carry_destructive_confirmation` moves a confirmation that named the
    /// revision `revision` follows onto `revision` itself.
    ///
    /// Only for a revision that declares no delete action:
    /// the destructive acknowledgement is bound to the delete heads a source
    /// declares, so a revision that cannot delete carries no new blast radius
    /// to acknowledge. A revision that declares a delete action must go
    /// through [`Self::add_revision`], with one exception: startup moving the
    /// shipped rule from its `match` form to the source that deletes exactly
    /// the same titles, so the acknowledgement already given still describes
    /// it. That is the only caller that carries the confirmation.
    ///
    /// `max_titles_per_run` is written in the same transaction, as in
    /// [`Self::add_revision`].
    async fn add_revision_keeping_state(
        &self,
        revision: &LifecycleRuleRevision,
        keep_enabled: bool,
        carry_destructive_confirmation: bool,
        max_titles_per_run: Option<Option<u32>>,
        updated_at: DateTime<Utc>,
    ) -> AppResult<()>;

    async fn get_revision(
        &self,
        rule_set_id: &str,
        revision_number: i64,
    ) -> AppResult<Option<LifecycleRuleRevision>>;

    /// [`Self::get_revision`] for each `(rule_set_id, revision_number)` key,
    /// in key order. SQL stores override this with one read.
    async fn get_revisions(
        &self,
        keys: &[(String, i64)],
    ) -> AppResult<Vec<Option<LifecycleRuleRevision>>> {
        let mut revisions = Vec::with_capacity(keys.len());
        for (rule_set_id, revision_number) in keys {
            revisions.push(self.get_revision(rule_set_id, *revision_number).await?);
        }
        Ok(revisions)
    }

    /// Newest revision first.
    async fn list_revisions(&self, rule_set_id: &str) -> AppResult<Vec<LifecycleRuleRevision>>;

    /// Update the fields that carry no evaluation semantics. Never creates a
    /// revision — the matcher, action, and grace period are untouched.
    ///
    /// `disarm` drops an enabled rule to dry run and clears its deletion
    /// confirmation in the *same* write, with the same edited-since-enabled
    /// flag as `add_revision`. The caller sets it when the library scope
    /// actually changed: scope is the rule's blast radius, so a re-scoped rule
    /// is no longer the rule an operator acknowledged, exactly as a new
    /// revision is not. Writing the two separately would leave an instant in
    /// which the new scope is in force under the old scope's confirmation.
    ///
    /// `schedule` replaces the rule's schedule in the same write; `None`
    /// keeps the stored one. `max_titles_per_run` does the same for the
    /// per-fire maximum, with `Some(None)` clearing it.
    #[allow(clippy::too_many_arguments)]
    async fn update_rule_set_metadata(
        &self,
        id: &str,
        name: &str,
        description: &str,
        library_ids: &[String],
        schedule: Option<&scryer_domain::ScriptSchedule>,
        max_titles_per_run: Option<Option<u32>>,
        disarm: bool,
        updated_at: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Removes the rule set; the FK cascade takes its revisions with it.
    async fn delete_rule_set(&self, id: &str) -> AppResult<()>;

    /// Atomically refuse deletion while any live candidate or action audit
    /// exists, coordinating with concurrent candidate/run insertion. An
    /// execution lease last touched before `_lease_stale_before` is abandoned
    /// and does not count as live.
    async fn delete_rule_set_if_unused(
        &self,
        _id: &str,
        _lease_stale_before: DateTime<Utc>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "guarded lifecycle deletion is not configured".into(),
        ))
    }

    /// Replaces the most titles the rule may act on in one fire. `None`
    /// clears it. The state is untouched.
    async fn set_rule_set_max_titles_per_run(
        &self,
        _id: &str,
        _max_titles_per_run: Option<u32>,
        _updated_at: DateTime<Utc>,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "lifecycle rule maximum is not configured".into(),
        ))
    }

    /// Atomically write a rule's state, clear the edited-since-enabled flag,
    /// and set its deletion confirmation in the same statement.
    ///
    /// `destructive_confirmation` is `Some` exactly when enabling a rule whose
    /// actions can delete. It is checked against the reviewed configuration
    /// under the row lock and its revision is stored as the confirmed one; a
    /// stale confirmation, or a missing row, returns false without changing
    /// the rule. Every other write stores no confirmation.
    async fn update_rule_set_state(
        &self,
        id: &str,
        state: scryer_domain::LifecycleRuleState,
        destructive_confirmation: Option<&scryer_domain::LifecycleRuleArmingConfirmation>,
        updated_at: DateTime<Utc>,
    ) -> AppResult<bool>;
}

/// Which candidates a read should return. Every field narrows; an empty
/// `states` means every state, and an empty `action_heads` means any decided
/// actions.
#[derive(Clone, Debug, Default)]
pub struct LifecycleCandidateQuery {
    pub rule_set_id: Option<String>,
    /// Only candidates of these rule sets; `Some` of an empty list matches
    /// nothing. Any number of ids is accepted.
    pub rule_set_ids: Option<Vec<String>>,
    pub states: Vec<scryer_domain::LifecycleCandidateState>,
    pub library_id: Option<String>,
    /// Only candidates whose decided actions include at least one of these
    /// heads, as [`crate::lifecycle_rules::decided_actions_include_head`]
    /// judges it. A candidate without decided actions matches none.
    pub action_heads: Vec<scryer_rules::lifecycle_actions::LifecycleActionHead>,
    pub limit: Option<usize>,
    /// How many matching candidates to skip, soonest due first. Applied only
    /// together with `limit`.
    pub offset: usize,
}

/// One repeat match to record, as [`LifecycleCandidateRepository::record_candidate_match`]
/// takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifecycleCandidateMatch {
    pub id: String,
    pub last_matched_at: DateTime<Utc>,
    pub reason_codes: Vec<String>,
    pub updated_at: DateTime<Utc>,
}

/// Durable lifecycle candidates.
///
/// The store, not just the migration's partial unique index, is responsible for
/// the one-active-candidate-per-(rule, kind, subject) invariant: a create is refused
/// when an active candidate already exists.
#[async_trait]
pub trait LifecycleCandidateRepository: Send + Sync {
    /// The non-terminal candidate of one subject's evaluation, `profile_slot`
    /// being the evaluation's stored key.
    async fn get_active_subject_candidate(
        &self,
        rule_set_id: &str,
        subject_kind: &str,
        subject_id: &str,
        profile_slot: &str,
    ) -> AppResult<Option<scryer_domain::LifecycleCandidate>>;

    /// The non-terminal candidates of the listed subjects, one per subject
    /// and evaluation, in no
    /// particular order. One read for a whole page of subjects; any number of
    /// ids is accepted.
    async fn list_active_subject_candidates(
        &self,
        rule_set_id: &str,
        subject_kind: &str,
        subject_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::LifecycleCandidate>>;

    /// The candidates with these ids that exist, in no particular order. Any
    /// number of ids is accepted.
    async fn get_candidates_by_ids(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<scryer_domain::LifecycleCandidate>>;

    async fn list_candidates(
        &self,
        query: &LifecycleCandidateQuery,
    ) -> AppResult<Vec<scryer_domain::LifecycleCandidate>>;

    /// How many candidates `query` matches, whatever its `limit` and `offset`.
    async fn count_candidates(&self, query: &LifecycleCandidateQuery) -> AppResult<u64>;

    async fn max_subject_match_generation(
        &self,
        rule_set_id: &str,
        subject_kind: &str,
        subject_id: &str,
    ) -> AppResult<i64>;

    async fn create_candidate(
        &self,
        candidate: &scryer_domain::LifecycleCandidate,
    ) -> AppResult<()>;

    /// Record a repeat match: advance `last_matched_at` and `last_evaluated_at`,
    /// refresh the reason codes, and clear any hold. `first_matched_at` is
    /// deliberately not a parameter — the grace clock never restarts on a
    /// continuing membership.
    async fn record_candidate_match(
        &self,
        id: &str,
        last_matched_at: DateTime<Utc>,
        reason_codes: &[String],
        updated_at: DateTime<Utc>,
    ) -> AppResult<()>;

    /// [`Self::record_candidate_match`] for each of `matches`, together. A
    /// store records them in one transaction, so a failure records none of
    /// them. Each write sets the same values however often it runs, so a
    /// caller may replay a failed batch row by row.
    async fn record_candidate_matches(&self, matches: &[LifecycleCandidateMatch]) -> AppResult<()> {
        for candidate_match in matches {
            self.record_candidate_match(
                &candidate_match.id,
                candidate_match.last_matched_at,
                &candidate_match.reason_codes,
                candidate_match.updated_at,
            )
            .await?;
        }
        Ok(())
    }

    /// Record an inconclusive evaluation: advance `last_evaluated_at` and stamp
    /// `held_since` if it is not already set. Never advances the clock and
    /// never cancels.
    async fn hold_candidate(
        &self,
        id: &str,
        held_since: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Compare-and-set the candidate's state: the write lands only while the row
    /// is still in one of `expected_states`, and the returned flag says whether
    /// it did.
    ///
    /// The evaluator (8h) and the action handler (12h) are independently
    /// schedulable and both write candidate state, so an unconditional UPDATE
    /// here is a lost update: the evaluator could overwrite a leased `executing`
    /// row, or clobber the executor's terminal write and leave a finished action
    /// looking live. Every caller therefore names the states its decision was
    /// made against — the executor's terminal writes expect `Executing`, meaning
    /// they still hold the lease — and treats `false` as "someone else owns this
    /// row now", never as an error.
    async fn transition_candidate_state(
        &self,
        id: &str,
        state: scryer_domain::LifecycleCandidateState,
        state_reason: &str,
        expected_states: &[scryer_domain::LifecycleCandidateState],
        updated_at: DateTime<Utc>,
    ) -> AppResult<bool>;

    /// Compare-and-set, for each `(candidate id, marker)` pair, the
    /// conflicting action the rule decided for an enclosing or contained
    /// subject, or clear it with `None`. All pairs are written in one
    /// transaction; each lands only while its row is in one of
    /// `expected_states`, and no row's state is changed. Returns how many
    /// rows were written.
    async fn set_candidate_actions_conflicts(
        &self,
        changes: &[(String, Option<scryer_domain::LifecycleActionsConflict>)],
        expected_states: &[scryer_domain::LifecycleCandidateState],
        updated_at: DateTime<Utc>,
    ) -> AppResult<usize>;

    /// Finish a candidate only while this worker still owns the exact
    /// `Executing` lease it acquired. Sequence holds and retryable failures
    /// must use this stronger form so a stale worker cannot overwrite a newer
    /// execution lease. `state_cause_code` is the underlying code behind
    /// `state_reason`, such as the location planner's refusal behind
    /// `move_refused`; every other state write clears it.
    async fn finish_leased_candidate(
        &self,
        id: &str,
        expected_lease_updated_at: DateTime<Utc>,
        state: scryer_domain::LifecycleCandidateState,
        state_reason: &str,
        state_cause_code: Option<&str>,
        finished_at: DateTime<Utc>,
    ) -> AppResult<bool>;

    /// Candidate counts per state for one rule set, states with no rows omitted.
    async fn count_candidates_by_state(
        &self,
        rule_set_id: &str,
    ) -> AppResult<Vec<(scryer_domain::LifecycleCandidateState, i64)>>;

    /// Candidates of one rule whose materialized `due_at` has passed and whose
    /// state can still reach execution (observing, pending_action, due,
    /// blocked), plus any `executing` row abandoned by a crashed worker — one
    /// untouched since `stale_before`. Ordered oldest due first.
    ///
    /// The stale-`executing` arm is what makes
    /// [`Self::lease_candidate_for_execution`]'s reclaim reachable at all:
    /// without it a candidate whose worker died mid-run is never selected again,
    /// so it stays `executing` forever and keeps inflating the count destructive
    /// arming makes an operator acknowledge.
    ///
    /// Ordered by `(due_at, id)`. `after` continues a walk past the last row
    /// of the previous page, so a fire can work through every due candidate
    /// in bounded pages.
    ///
    /// `held_after` leaves out a `blocked` row last written after that
    /// instant: the rule's latest evaluation start, so a candidate an action
    /// pass held waits for the rule's next evaluation instead of being
    /// examined again by every pass before it. An evaluation's own writes
    /// carry its start time, so a row it holds or refreshes is never left out.
    /// `None` leaves out nothing.
    ///
    /// `excluded_facets` leaves out candidates of those facets, which stay
    /// due and untouched until the facet is turned on. Empty leaves out none.
    #[allow(clippy::too_many_arguments)]
    async fn list_due_candidates(
        &self,
        rule_set_id: &str,
        due_before: DateTime<Utc>,
        stale_before: DateTime<Utc>,
        held_after: Option<DateTime<Utc>>,
        excluded_facets: &[scryer_domain::MediaFacet],
        after: Option<&LifecycleDueCursor>,
        limit: usize,
    ) -> AppResult<Vec<scryer_domain::LifecycleCandidate>>;

    /// Take the execution lease: a single conditional write moving the row to
    /// `executing`, succeeding only from `due`, or from an `executing` row not
    /// touched since `stale_before` (crash recovery). Returns whether this
    /// caller won the lease.
    async fn lease_candidate_for_execution(
        &self,
        id: &str,
        stale_before: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> AppResult<bool>;

    /// For each subject of `title_ids`, the earliest `due_at` of the
    /// candidates that will delete it. One row per subject, in no particular
    /// order; any number of ids is accepted.
    ///
    /// A candidate counts only while it is observing, pending action, due or
    /// executing, is neither held nor in conflict, belongs to the revision in
    /// force of an enabled rule set whose deletion was confirmed for that
    /// revision, decided to delete files or the title, and no exclusion
    /// covers its subject.
    async fn list_poster_deletion_dates(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<LifecyclePosterDeletionDateRow>> {
        Err(AppError::Repository(
            "lifecycle poster deletion dates are not configured".into(),
        ))
    }

    /// The earliest whole-title date [`Self::list_poster_deletion_dates`]
    /// gives each of `title_ids`, for the titles that have one. Season and
    /// episode dates are not read.
    async fn list_poster_title_deletion_dates(
        &self,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, DateTime<Utc>>> {
        Ok(crate::overlays::earliest_title_dates(
            self.list_poster_deletion_dates(title_ids).await?,
        ))
    }

    /// Of `title_ids`, those with any subject (the title, a season or an
    /// episode) [`Self::list_poster_deletion_dates`] gives a date.
    async fn list_poster_dated_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashSet<String>> {
        Ok(self
            .list_poster_deletion_dates(title_ids)
            .await?
            .into_iter()
            .map(|row| row.title_id)
            .collect())
    }

    /// The libraries with at least one candidate that
    /// [`Self::list_poster_deletion_dates`] would count, by id, leaving out
    /// candidates of `excluded_facets`.
    async fn list_poster_deletion_date_libraries(
        &self,
        _excluded_facets: &[scryer_domain::MediaFacet],
    ) -> AppResult<Vec<String>> {
        Err(AppError::Repository(
            "lifecycle poster deletion dates are not configured".into(),
        ))
    }

    /// The titles with a subject [`Self::list_poster_deletion_dates`] would
    /// date, as `(rule set id, title id)` keyset-paged in that order: pass
    /// the last pair back as `after`. A title dated by several rule sets
    /// comes once, under the first of them. Only titles of `library_id` when
    /// given, and never titles of `skip_libraries` or of `excluded_facets`.
    async fn list_poster_dated_title_ids(
        &self,
        _library_id: Option<&str>,
        _skip_libraries: &[String],
        _excluded_facets: &[scryer_domain::MediaFacet],
        _after: Option<(&str, &str)>,
        _limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        Err(AppError::Repository(
            "lifecycle poster deletion dates are not configured".into(),
        ))
    }
}

/// One subject's earliest deletion date, as
/// [`LifecycleCandidateRepository::list_poster_deletion_dates`] returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifecyclePosterDeletionDateRow {
    pub title_id: String,
    /// `title`, `season` or `episode`.
    pub subject_kind: String,
    /// The title, collection or episode id, according to `subject_kind`.
    pub subject_id: String,
    /// The season's stored collection index; `None` for other subjects or
    /// a season no longer in the catalog.
    pub season_index: Option<String>,
    pub due_at: DateTime<Utc>,
}

/// Append-only record of action-handler attempts.
#[async_trait]
pub trait LifecycleActionRunRepository: Send + Sync {
    /// Insert the attempt as `running` before anything is mutated, so an
    /// interrupted attempt leaves evidence.
    async fn start_action_run(&self, run: &scryer_domain::LifecycleActionRun) -> AppResult<()>;

    /// Write the attempt's terminal status, hold reason, error, and detail.
    async fn finish_action_run(&self, run: &scryer_domain::LifecycleActionRun) -> AppResult<()>;

    /// The newest durable policy-deletion checkpoint for this exact candidate
    /// generation and action, independently of later safety holds.
    ///
    /// A candidate can match again after a partial deletion was cancelled.
    /// That later generation must create a new preview and grace period rather
    /// than inheriting an old manifest.
    async fn latest_scoped_deletion_action_run(
        &self,
        candidate_id: &str,
        match_generation: i64,
        action_kind: &str,
    ) -> AppResult<Option<scryer_domain::LifecycleActionRun>>;

    /// Newest first, optionally narrowed by rule set and/or candidate.
    async fn list_action_runs(
        &self,
        rule_set_id: Option<&str>,
        candidate_id: Option<&str>,
        limit: Option<usize>,
    ) -> AppResult<Vec<scryer_domain::LifecycleActionRun>>;

    /// Newest-first operator summaries for v2 sequence executions only.
    /// The durable history marker is filtered in storage before `limit`, so
    /// internal scoped-deletion journals cannot hide a requested summary.
    async fn list_sequence_history_action_runs(
        &self,
        rule_set_id: Option<&str>,
        candidate_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<scryer_domain::LifecycleActionRun>>;

    /// Newest-first legacy action runs only. This companion to the sequence
    /// history query excludes v2 internal journals before `limit`.
    async fn list_non_sequence_action_runs(
        &self,
        rule_set_id: Option<&str>,
        candidate_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<scryer_domain::LifecycleActionRun>>;
}

/// Result of atomically acquiring the per-step lease. A stale running lease is
/// reclaimed only through this operation; callers must never overwrite another
/// worker's evidence by treating `Busy` as a retryable write failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LifecycleActionStepClaim {
    Claimed(scryer_domain::LifecycleActionStepRun),
    Busy,
    Completed(scryer_domain::LifecycleActionStepRun),
}

/// Where a walk of a rule's due candidates stopped: the last row it read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifecycleDueCursor {
    pub due_at: DateTime<Utc>,
    pub id: String,
}

impl LifecycleDueCursor {
    pub fn after(candidate: &scryer_domain::LifecycleCandidate) -> Self {
        Self {
            due_at: candidate.due_at,
            id: candidate.id.clone(),
        }
    }
}

/// One rule having changed one title with one step kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LifecycleStepAct {
    pub rule_set_id: String,
    pub title_id: String,
    pub step_kind: String,
}

/// Candidate coordinates for a bounded sequence-progress projection. A caller
/// supplies only the candidates already on its page; each can contribute at
/// most seven current step rows.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LifecycleActionStepCandidateKey {
    pub candidate_id: String,
    pub match_generation: i64,
    pub revision_number: i64,
}

/// Result of claiming an external-job dispatch attempt. The existing receipt
/// carries its exact request hash and reconciliation evidence so callers can
/// hold on an unknown state rather than submit blindly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LifecycleActionJobReceiptClaim {
    Claimed(scryer_domain::LifecycleActionJobReceipt),
    Existing(scryer_domain::LifecycleActionJobReceipt),
}

/// Compare-and-set request for durable job reconciliation. Keeping the state
/// expectation, external identity, and evidence together avoids callers
/// accidentally advancing a receipt with evidence from a different attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifecycleActionJobReceiptTransition {
    pub key: scryer_domain::LifecycleActionStepKey,
    pub dispatch_attempt: i64,
    pub expected_states: Vec<scryer_domain::LifecycleActionJobReceiptState>,
    pub next_state: scryer_domain::LifecycleActionJobReceiptState,
    pub job_run_id: Option<String>,
    pub reconciliation_evidence_json: String,
    pub updated_at: DateTime<Utc>,
}

/// Durable v2 step intent, attempt evidence, and external-job receipts.
#[async_trait]
pub trait LifecycleActionStepRepository: Send + Sync {
    async fn get_action_step(
        &self,
        key: &scryer_domain::LifecycleActionStepKey,
    ) -> AppResult<Option<scryer_domain::LifecycleActionStepRun>>;

    /// Insert the intent before its mutation or atomically acquire/reclaim its
    /// lease. The supplied evidence is used only for a new row or an eligible
    /// next attempt; an existing running row is never overwritten here.
    async fn claim_action_step(
        &self,
        step: &scryer_domain::LifecycleActionStepRun,
        stale_before: DateTime<Utc>,
        lease_id: &str,
        leased_at: DateTime<Utc>,
    ) -> AppResult<LifecycleActionStepClaim>;

    /// Update only a currently running row owned by `expected_lease_id`. This
    /// is the durable per-file checkpoint path; it cannot change the state or
    /// erase a terminal result.
    async fn checkpoint_action_step(
        &self,
        step: &scryer_domain::LifecycleActionStepRun,
        expected_lease_id: &str,
    ) -> AppResult<bool>;

    /// Compare-and-set a running owned step to its next result and write the
    /// corresponding immutable attempt evidence.
    async fn finish_action_step(
        &self,
        step: &scryer_domain::LifecycleActionStepRun,
        expected_lease_id: &str,
    ) -> AppResult<bool>;

    async fn list_action_steps(
        &self,
        candidate_id: &str,
        match_generation: i64,
        revision_number: i64,
    ) -> AppResult<Vec<scryer_domain::LifecycleActionStepRun>>;

    /// Bounded page projection. This avoids one query per candidate when a
    /// sequence-aware candidate list renders step progress.
    async fn list_action_steps_for_candidates(
        &self,
        candidates: &[LifecycleActionStepCandidateKey],
    ) -> AppResult<Vec<scryer_domain::LifecycleActionStepRun>>;

    /// Across every rule: which rule changed which title with the named step
    /// kinds, by attempts started at or after `since` that succeeded. Each
    /// (rule, title, kind) once, at most `limit` of them. Served by the index
    /// on step attempts' start time.
    async fn list_step_acts_since(
        &self,
        step_kinds: &[&str],
        since: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<LifecycleStepAct>>;

    async fn list_action_job_receipts(
        &self,
        key: &scryer_domain::LifecycleActionStepKey,
    ) -> AppResult<Vec<scryer_domain::LifecycleActionJobReceipt>>;

    /// Bounded receipt projection for the already bounded step list. Search
    /// receipt states are therefore available to a candidate page without one
    /// query per sequence step.
    async fn list_action_job_receipts_for_steps(
        &self,
        steps: &[scryer_domain::LifecycleActionStepKey],
    ) -> AppResult<Vec<scryer_domain::LifecycleActionJobReceipt>>;

    /// Generic two-phase dispatch support for adapters whose job creation is
    /// external. Search uses `JobRunRepository`'s stronger atomic creation
    /// boundary instead of this method.
    async fn claim_action_job_dispatch(
        &self,
        receipt: &scryer_domain::LifecycleActionJobReceipt,
    ) -> AppResult<LifecycleActionJobReceiptClaim>;

    async fn transition_action_job_receipt(
        &self,
        transition: &LifecycleActionJobReceiptTransition,
    ) -> AppResult<bool>;
}

/// A durable terminal-membership marker for a v2 sequence. It survives a
/// terminal candidate so continuous raw matches cannot create a fresh
/// generation and reset retry limits. Only a confirmed raw no-match releases
/// it; unknown evaluation never does.
#[async_trait]
pub trait LifecycleSequenceCompletionRepository: Send + Sync {
    async fn get_active_sequence_completion(
        &self,
        rule_set_id: &str,
        revision_number: i64,
        subject_kind: &str,
        subject_id: &str,
        profile_slot: &str,
    ) -> AppResult<Option<scryer_domain::LifecycleSequenceTerminalMembership>>;

    /// Verify the durable per-step evidence and atomically write the terminal
    /// membership marker before moving the candidate to its terminal state.
    /// This closes the crash gap between a sequence completion and admission
    /// of a new candidate for the same continuous match.
    async fn finish_sequence_terminal_membership_and_candidate(
        &self,
        membership: &scryer_domain::LifecycleSequenceTerminalMembership,
        expected_candidate_state: scryer_domain::LifecycleCandidateState,
        expected_candidate_updated_at: DateTime<Utc>,
        terminal_candidate_state: scryer_domain::LifecycleCandidateState,
        state_reason: &str,
        finished_at: DateTime<Utc>,
    ) -> AppResult<bool>;

    /// Release the subject's active memberships under any of
    /// `profile_slots`, the evaluation keys a confirmed no-match ends.
    async fn release_sequence_completion_on_confirmed_non_match(
        &self,
        rule_set_id: &str,
        revision_number: i64,
        subject_kind: &str,
        subject_id: &str,
        profile_slots: &[&str],
        released_at: DateTime<Utc>,
    ) -> AppResult<bool>;

    /// The subject's active memberships under any of `profile_slots`, in
    /// one read.
    async fn list_active_sequence_completions(
        &self,
        rule_set_id: &str,
        revision_number: i64,
        subject_kind: &str,
        subject_id: &str,
        profile_slots: &[&str],
    ) -> AppResult<Vec<scryer_domain::LifecycleSequenceTerminalMembership>> {
        let mut found = Vec::new();
        for slot in profile_slots {
            found.extend(
                self.get_active_sequence_completion(
                    rule_set_id,
                    revision_number,
                    subject_kind,
                    subject_id,
                    slot,
                )
                .await?,
            );
        }
        Ok(found)
    }

    /// The active memberships of one revision for many subjects of one
    /// kind, under every evaluation key, read together. A store that cannot
    /// read them so answers with an error, and its callers then read each
    /// subject on its own.
    async fn list_active_sequence_completions_for_subjects(
        &self,
        _rule_set_id: &str,
        _revision_number: i64,
        _subject_kind: &str,
        _subject_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::LifecycleSequenceTerminalMembership>> {
        Err(AppError::Repository(
            "this store does not read memberships for many subjects".into(),
        ))
    }

    /// Keep an active membership for only `expected_step_ids` (with the
    /// `completed_step_ids` among them) and file it under `profile_slot`,
    /// unless another active membership of the subject is already filed
    /// there. Whether it changed.
    async fn rehome_sequence_completion(
        &self,
        _membership: &scryer_domain::LifecycleSequenceTerminalMembership,
        _profile_slot: &str,
        _expected_step_ids: &[String],
        _completed_step_ids: &[String],
    ) -> AppResult<bool> {
        Ok(false)
    }
}

/// Subjects a lifecycle rule must never act on.
#[async_trait]
pub trait LifecycleExclusionRepository: Send + Sync {
    /// Every exclusion, newest first, optionally narrowed to the ones that
    /// apply to one rule: its own rows plus every global row.
    async fn list_exclusions(
        &self,
        rule_set_id: Option<&str>,
    ) -> AppResult<Vec<scryer_domain::LifecycleRuleExclusion>>;

    async fn get_exclusion(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::LifecycleRuleExclusion>>;

    async fn create_exclusion(
        &self,
        exclusion: &scryer_domain::LifecycleRuleExclusion,
    ) -> AppResult<()>;

    async fn delete_exclusion(&self, id: &str) -> AppResult<()>;
}

/// Bounded per-rule records of what one evaluation pass did.
#[async_trait]
pub trait LifecycleEvaluationRunRepository: Send + Sync {
    /// Insert the run as `running`. Recorded before evaluation so an
    /// interrupted pass leaves evidence rather than nothing.
    async fn start_evaluation_run(
        &self,
        run: &scryer_domain::LifecycleEvaluationRun,
    ) -> AppResult<()>;

    /// Write the terminal status, counts, timing, and error of a started run.
    async fn finish_evaluation_run(
        &self,
        run: &scryer_domain::LifecycleEvaluationRun,
    ) -> AppResult<()>;

    /// Newest first.
    async fn list_evaluation_runs(
        &self,
        rule_set_id: Option<&str>,
        limit: Option<usize>,
    ) -> AppResult<Vec<scryer_domain::LifecycleEvaluationRun>>;

    /// For each named rule: when its latest evaluation started, and whether
    /// it holds an `executing` candidate. Two indexed reads for the whole
    /// list, never one per rule; rules with neither are absent.
    async fn rule_schedule_anchors(
        &self,
        rule_set_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, LifecycleRuleScheduleAnchor>>;
}

/// What a rule's schedule anchors on when it is (re)scheduled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LifecycleRuleScheduleAnchor {
    pub last_run_at: Option<DateTime<Utc>>,
    pub in_flight: bool,
}

/// The lifecycle evaluation/execution tables land together, are written by
/// the two lifecycle job passes, and cascade from the same rule set, so they
/// are wired as one service slot. The capability traits stay separate so a
/// caller declares only what it uses.
pub trait LifecycleEvaluationRepository:
    LifecycleCandidateRepository
    + LifecycleExclusionRepository
    + LifecycleEvaluationRunRepository
    + LifecycleActionRunRepository
    + LifecycleActionStepRepository
    + LifecycleSequenceCompletionRepository
{
}

impl<T> LifecycleEvaluationRepository for T where
    T: LifecycleCandidateRepository
        + LifecycleExclusionRepository
        + LifecycleEvaluationRunRepository
        + LifecycleActionRunRepository
        + LifecycleActionStepRepository
        + LifecycleSequenceCompletionRepository
{
}

/// Persistence for user-authored request rules (spec 0003 section 6).
///
/// Mirrors [`LifecycleRuleSetRepository`] minus arming: a request rule votes
/// and nothing else, so there is no blast radius for an operator to acknowledge
/// and no disarm to carry in a write. Rule set and revision are still one unit
/// of change — a rule set with no revision has no matcher — so
/// [`Self::create_rule_set`] and [`Self::add_revision`] each write both rows in
/// a single transaction.
#[async_trait]
pub trait RequestRuleSetRepository: Send + Sync {
    async fn list_rule_sets(&self) -> AppResult<Vec<scryer_domain::RequestRuleSet>>;

    async fn get_rule_set(&self, id: &str) -> AppResult<Option<scryer_domain::RequestRuleSet>>;

    /// Insert the rule set, its first revision and its builder document
    /// atomically.
    async fn create_rule_set(
        &self,
        rule_set: &scryer_domain::RequestRuleSet,
        revision: &scryer_domain::RequestRuleRevision,
        builder_model_json: Option<&str>,
    ) -> AppResult<()>;

    /// Append `revision` and repoint the rule set at it, atomically. Existing
    /// revisions are never rewritten. `builder_model_json` is `None` to keep
    /// the stored builder document, `Some(None)` to clear it and `Some(doc)`
    /// to replace it.
    async fn add_revision(
        &self,
        revision: &scryer_domain::RequestRuleRevision,
        updated_at: DateTime<Utc>,
        builder_model_json: Option<Option<&str>>,
    ) -> AppResult<()>;

    /// The stored builder document of one rule set. Only the single-rule read
    /// asks for it, so listings never decode it.
    async fn get_builder_model(&self, rule_set_id: &str) -> AppResult<Option<String>>;

    async fn get_revision(
        &self,
        rule_set_id: &str,
        revision_number: i64,
    ) -> AppResult<Option<scryer_domain::RequestRuleRevision>>;

    /// [`Self::get_revision`] for each `(rule_set_id, revision_number)` key,
    /// in key order. SQL stores override this with one read.
    async fn get_revisions(
        &self,
        keys: &[(String, i64)],
    ) -> AppResult<Vec<Option<scryer_domain::RequestRuleRevision>>> {
        let mut revisions = Vec::with_capacity(keys.len());
        for (rule_set_id, revision_number) in keys {
            revisions.push(self.get_revision(rule_set_id, *revision_number).await?);
        }
        Ok(revisions)
    }

    /// Newest revision first.
    async fn list_revisions(
        &self,
        rule_set_id: &str,
    ) -> AppResult<Vec<scryer_domain::RequestRuleRevision>>;

    /// Update the fields that carry no evaluation semantics. Never creates a
    /// revision — the matcher is untouched.
    async fn update_rule_set_metadata(
        &self,
        id: &str,
        name: &str,
        description: &str,
        library_ids: &[String],
        updated_at: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Enable or disable a rule set.
    async fn update_rule_set_enabled(
        &self,
        id: &str,
        enabled: bool,
        updated_at: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Removes the rule set; the FK cascade takes its revisions with it. The
    /// decision traces are *not* cascaded: they are the explanation of past
    /// decisions (spec 0003 FR-016) and outlive the rule that made them.
    async fn delete_rule_set(&self, id: &str) -> AppResult<()>;
}

/// Append-only traces of request evaluations (spec 0003 FR-016).
#[async_trait]
pub trait RequestRuleDecisionRepository: Send + Sync {
    async fn record(&self, decision: &scryer_domain::RequestRuleDecisionRecord) -> AppResult<()>;

    async fn latest_for_request(
        &self,
        request_id: &str,
    ) -> AppResult<Option<scryer_domain::RequestRuleDecisionRecord>>;

    /// [`Self::latest_for_request`] for a page of requests, keyed by request
    /// id. A request with no recorded decision is absent.
    async fn latest_for_requests(
        &self,
        request_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, scryer_domain::RequestRuleDecisionRecord>>
    {
        let mut latest = std::collections::HashMap::with_capacity(request_ids.len());
        for request_id in request_ids {
            if let Some(record) = self.latest_for_request(request_id).await? {
                latest.insert(request_id.clone(), record);
            }
        }
        Ok(latest)
    }

    /// Newest first, optionally narrowed to one effective outcome.
    async fn list_recent(
        &self,
        limit: usize,
        outcome: Option<scryer_domain::RequestDecisionOutcome>,
    ) -> AppResult<Vec<scryer_domain::RequestRuleDecisionRecord>>;

    /// How many recorded decisions a rule set participated in: the decisions
    /// whose votes name the rule set's id.
    async fn count_for_rule_set(&self, rule_set_id: &str) -> AppResult<u64>;

    /// [`Self::count_for_rule_set`] for each of `rule_set_ids` at once, in one
    /// grouped statement per bind-safe chunk. A rule set with no decision is
    /// absent from the map; blank ids are skipped.
    async fn count_for_rule_sets(
        &self,
        rule_set_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, u64>>;

    /// Remove up to `limit` traces that older builds wrote for pre-flight
    /// previews (request ids starting with
    /// [`crate::request_rules::PREFLIGHT_REQUEST_ID_PREFIX`]), with their rule
    /// set links, in one transaction. Returns how many traces went. A call
    /// that finds none writes nothing. Traces of submitted requests are never
    /// touched.
    async fn delete_preflight_traces(&self, limit: usize) -> AppResult<usize>;

    /// Remove up to `limit` traces that are older than the newest `keep`
    /// traces of every rule set that voted in them, with their rule set
    /// links. A trace two rule sets voted in stays while either still counts
    /// it among its newest `keep`. Traces no rule set voted in are a group of
    /// their own: the newest `keep` of them stay. A pre-flight trace is never
    /// touched, and neither is anything when `keep` is zero. Returns how many
    /// traces went. A call that finds none writes nothing.
    async fn delete_traces_beyond_latest_per_rule_set(
        &self,
        keep: usize,
        limit: usize,
    ) -> AppResult<usize>;
}

/// Title leases and keep claims (spec 0003 FR-041…FR-044).
///
/// Claims are released, never deleted: every terminal state is history the
/// operator can still read (constitution C3).
#[async_trait]
pub trait LifecycleClaimRepository: Send + Sync {
    async fn create(&self, claim: &scryer_domain::LifecycleClaim) -> AppResult<()>;

    async fn get(&self, id: &str) -> AppResult<Option<scryer_domain::LifecycleClaim>>;

    /// Every claim on a title, live and terminal, newest first.
    async fn list_for_title(&self, title_id: &str)
    -> AppResult<Vec<scryer_domain::LifecycleClaim>>;

    /// Live (dormant or active) claims for each of `title_ids`, keyed by title
    /// id. Titles with no live claim are absent rather than empty.
    ///
    /// Batched on purpose: the lifecycle pass asks this for a whole chunk of
    /// titles at once, and a per-title query would make the pass scale with the
    /// library.
    async fn list_live_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<scryer_domain::LifecycleClaim>>>;

    /// Live *and* expired retention claims for each of `title_ids`, keyed by
    /// title id. Titles with no retention history are absent rather than empty.
    ///
    /// Separate from [`Self::list_live_for_titles`] because the
    /// `request_lease_state` fact has to tell "this title's lease lapsed" apart
    /// from "this title never had one", and only the expired rows carry that
    /// difference. Released and converted claims are deliberately not returned:
    /// they were withdrawn rather than spent, so they say nothing about whether
    /// a lease ran out.
    ///
    /// Batched for the same reason its sibling is: the lifecycle pass asks it
    /// once per chunk of titles.
    async fn list_retention_history_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<scryer_domain::LifecycleClaim>>>;

    /// Dormant claims awaiting a first import, oldest first.
    async fn list_dormant(&self, limit: usize) -> AppResult<Vec<scryer_domain::LifecycleClaim>>;

    /// Start a dormant claim's clock at the title's first import. A no-op on a
    /// claim that is not dormant, so a replayed import cannot restart a window.
    ///
    /// `now` is the write time and `starts_at` is the lease's own beginning:
    /// the reconcile pass backdates a lease to the import it missed, and
    /// stamping `updated_at` with that backdated instant would make the row
    /// look like it was written before it was.
    async fn activate(
        &self,
        id: &str,
        starts_at: DateTime<Utc>,
        expires_at: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Flip every active retention claim whose window has elapsed to expired.
    /// Returns how many moved.
    async fn expire_due(&self, now: DateTime<Utc>) -> AppResult<u64>;

    /// Release at most `limit` live claims whose titles no longer exist.
    /// Title absence and the transition must be checked in the same write.
    async fn release_orphaned(
        &self,
        limit: usize,
        reason: &str,
        now: DateTime<Utc>,
    ) -> AppResult<u64>;

    /// Release every live claim produced by one request. Returns how many moved.
    async fn release_for_producer_ref(
        &self,
        producer: scryer_domain::LifecycleClaimProducer,
        producer_ref: &str,
        reason: &str,
        now: DateTime<Utc>,
    ) -> AppResult<u64>;

    /// Release one live claim by id — the administrator's explicit withdrawal
    /// (spec 0003 FR-044). Returns how many moved, so a caller can tell a claim
    /// that was already terminal from one it just released.
    async fn release_claim(&self, id: &str, reason: &str, now: DateTime<Utc>) -> AppResult<u64>;

    /// Release every live claim on a title — the title-delete path.
    async fn release_for_title(
        &self,
        title_id: &str,
        reason: &str,
        now: DateTime<Utc>,
    ) -> AppResult<u64>;

    /// [`Self::release_for_title`] for many titles. The default fans out; SQL
    /// stores override with one statement.
    async fn release_for_titles(
        &self,
        title_ids: &[String],
        reason: &str,
        now: DateTime<Utc>,
    ) -> AppResult<u64> {
        let mut released = 0;
        for title_id in title_ids {
            released += self.release_for_title(title_id, reason, now).await?;
        }
        Ok(released)
    }

    /// Push an active claim's expiry out. Only touches a live claim: extending
    /// an expired lease would resurrect a hold the operator already saw lapse.
    async fn extend(
        &self,
        id: &str,
        expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> AppResult<()>;

    /// Mark a live lease converted, so the title carries no expiry. Refused for
    /// a claim that is no longer live.
    async fn convert_to_permanent(&self, id: &str, now: DateTime<Utc>) -> AppResult<()>;

    /// Live claims produced by requests this user submitted, for the
    /// `active_lease_count` fact.
    ///
    /// Joined through `media_requests.created_by_user_id` on `producer_ref`
    /// rather than taking a caller-supplied id list: the alternative asks the
    /// caller to first read every request the user ever made, which is the more
    /// expensive of the two by exactly that read.
    async fn count_live_for_user(&self, user_id: &str) -> AppResult<u64>;
}

#[async_trait]
pub trait PostProcessingScriptRepository: Send + Sync {
    async fn list_scripts(&self) -> AppResult<Vec<scryer_domain::PostProcessingScript>>;
    async fn get_script(&self, id: &str) -> AppResult<Option<scryer_domain::PostProcessingScript>>;
    async fn create_script(
        &self,
        script: scryer_domain::PostProcessingScript,
    ) -> AppResult<scryer_domain::PostProcessingScript>;
    async fn update_script(
        &self,
        script: scryer_domain::PostProcessingScript,
    ) -> AppResult<scryer_domain::PostProcessingScript>;
    async fn delete_script(&self, id: &str) -> AppResult<()>;
    /// Enabled import-triggered scripts that apply to `facet`. Scheduled
    /// scripts never run on import.
    async fn list_enabled_for_facet(
        &self,
        facet: &scryer_domain::MediaFacet,
    ) -> AppResult<Vec<scryer_domain::PostProcessingScript>>;
    /// Enabled scripts started by their own schedule.
    async fn list_enabled_scheduled(&self) -> AppResult<Vec<scryer_domain::PostProcessingScript>>;
    /// Every script with the given trigger, enabled or not.
    async fn list_scripts_by_trigger(
        &self,
        trigger: scryer_domain::ScriptTrigger,
    ) -> AppResult<Vec<scryer_domain::PostProcessingScript>>;
    async fn record_run(&self, run: scryer_domain::PostProcessingScriptRun) -> AppResult<()>;
    /// Replace a recorded run's outcome, keyed by its id. A fire-and-forget
    /// scheduled script records its run at spawn and finishes it here.
    async fn update_run(&self, run: scryer_domain::PostProcessingScriptRun) -> AppResult<()>;
    /// Fail every script run still marked running and return how many. Only
    /// a previous process can have left one running, so this runs once at
    /// startup, before any script can start.
    async fn reconcile_interrupted_runs(&self) -> AppResult<u64>;
    async fn list_runs_for_script(
        &self,
        script_id: &str,
        limit: usize,
    ) -> AppResult<Vec<scryer_domain::PostProcessingScriptRun>>;
    async fn list_runs_for_title(
        &self,
        title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<scryer_domain::PostProcessingScriptRun>>;
}

#[async_trait]
pub trait PluginInstallationRepository: Send + Sync {
    async fn list_plugin_installations(&self) -> AppResult<Vec<PluginInstallation>>;
    async fn get_plugin_installation(
        &self,
        plugin_id: &str,
    ) -> AppResult<Option<PluginInstallation>>;
    async fn create_plugin_installation(
        &self,
        installation: &PluginInstallation,
        wasm_bytes: Option<&[u8]>,
    ) -> AppResult<PluginInstallation>;
    async fn update_plugin_installation(
        &self,
        installation: &PluginInstallation,
        wasm_bytes: Option<&[u8]>,
    ) -> AppResult<PluginInstallation>;
    async fn delete_plugin_installation(&self, plugin_id: &str) -> AppResult<()>;
    async fn get_enabled_plugin_wasm_bytes(
        &self,
    ) -> AppResult<Vec<(PluginInstallation, Option<PersistedPluginWasmPayload>)>>;
    async fn get_plugin_installation_wasm_payload(
        &self,
        plugin_id: &str,
    ) -> AppResult<Option<PersistedPluginWasmPayload>>;
    #[expect(
        clippy::too_many_arguments,
        reason = "builtin plugin seeding persists the full published plugin contract explicitly"
    )]
    async fn seed_builtin(
        &self,
        plugin_id: &str,
        name: &str,
        description: &str,
        version: &str,
        sdk_version: &str,
        sdk_constraint: &str,
        plugin_type: &str,
        provider_type: &str,
    ) -> AppResult<()>;
    async fn upsert_plugin_catalog_source(&self, source: &PluginCatalogSource) -> AppResult<()>;
    async fn delete_plugin_catalog_source(&self, source_key: &str) -> AppResult<()>;
    async fn list_plugin_catalog_sources(&self) -> AppResult<Vec<PluginCatalogSource>>;
    async fn get_plugin_catalog_source(
        &self,
        source_key: &str,
    ) -> AppResult<Option<PluginCatalogSource>>;
    async fn upsert_plugin_catalog_status(
        &self,
        status: &PluginCatalogStatusRecord,
    ) -> AppResult<()>;
    async fn get_plugin_catalog_status(
        &self,
        status_key: &str,
    ) -> AppResult<Option<PluginCatalogStatusRecord>>;
}

pub trait PluginDescriptorLoader: Send + Sync {
    fn load_descriptor_from_wasm_bytes(
        &self,
        wasm_bytes: &[u8],
    ) -> AppResult<scryer_plugin_sdk::PluginDescriptor>;

    /// Startup repair needs initialization validation as well as metadata.
    /// Runtime adapters override this to instantiate with restricted services.
    fn validate_startup_component(
        &self,
        wasm_bytes: &[u8],
    ) -> AppResult<scryer_plugin_sdk::PluginDescriptor> {
        self.load_descriptor_from_wasm_bytes(wasm_bytes)
    }
}

/// The numbering evidence an application search gives the multi-indexer guard.
///
/// The core pair set preserves the existing fast-path for conventional
/// numbered releases. The optional anime portion is deliberately application
/// context rather than an indexer/plugin request field: only the local guard
/// uses it to make a narrowly anchored cour reading available.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexerSearchNumberingContext {
    pub admissible_episode_numberings: Vec<(u32, u32)>,
    pub anime: Option<AnimeSearchNumberingContext>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnimeSearchNumberingContext {
    pub canonical_title: String,
    pub bridge: AnimeNumberingBridge,
    pub official_season: u32,
    pub official_episode: u32,
}

#[async_trait]
pub trait IndexerClient: Send + Sync {
    /// Run a provider-specific connection probe when the component implements
    /// one. `false` retains the generic search probe for older components and
    /// provider kinds that do not need a specialized request shape.
    async fn probe_connection(&self) -> AppResult<bool> {
        Ok(false)
    }

    /// Ask the plugin for the config fields that depend on `values`, the
    /// current values of its declared trigger keys. `None` means it has none
    /// to offer: it does not declare the capability or answered
    /// `unsupported`. The answer is unvalidated; callers go through the
    /// application's dynamic-field validation before using it.
    async fn dynamic_config_fields(
        &self,
        _values: &std::collections::BTreeMap<String, String>,
    ) -> AppResult<Option<PluginDynamicConfigFields>> {
        Ok(None)
    }

    /// Fetch the challenge the indexer's sign-in asks the operator to solve,
    /// using this client's settings. `None` means it asks for nothing: the
    /// provider has no sign-in challenge, or none right now. The image is
    /// shown once and never stored.
    async fn login_challenge(&self) -> AppResult<Option<IndexerLoginChallenge>> {
        Ok(None)
    }

    async fn finalize_search_session(
        &self,
        _search_session_id: &str,
        _admissible_fingerprints: &[String],
    ) -> AppResult<()> {
        Ok(())
    }

    /// Ties one background search session's runs to the convergence scope it
    /// searched for, so [`IndexerClient::contained_search_holds`] can answer
    /// for that scope later.
    async fn link_search_session_coverage_scope(
        &self,
        _search_session_id: &str,
        _coverage_scope_key: &str,
    ) -> AppResult<()> {
        Ok(())
    }

    /// Indexers among `indexer_ids` whose latest background search for this
    /// convergence scope is contained and not yet due, with the instant each
    /// becomes due. A held indexer is neither covered nor worth asking again
    /// before then.
    async fn contained_search_holds(
        &self,
        _coverage_scope_key: &str,
        _indexer_ids: &[String],
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<std::collections::HashMap<String, chrono::DateTime<chrono::Utc>>> {
        Ok(std::collections::HashMap::new())
    }

    /// Indexers among `indexer_ids` that background searches currently leave
    /// out of `facet` because they were learned to carry nothing for it, with
    /// the instant each may be asked again.
    async fn facet_suppression_holds(
        &self,
        _facet: &str,
        _indexer_ids: &[String],
        _now: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<std::collections::HashMap<String, chrono::DateTime<chrono::Utc>>> {
        Ok(std::collections::HashMap::new())
    }

    /// Which RSS-capable indexers are due for a background RSS poll now.
    ///
    /// The RSS worker asks before doing any of the work a cycle needs, so a
    /// tick in which every indexer is still inside its cadence costs one cheap
    /// question instead of a full catalog read. An implementation that cannot
    /// answer returns [`RssDueIndexers::unknown`], which always warrants a
    /// poll: silence must never suppress one.
    async fn rss_due_indexers(&self) -> AppResult<crate::RssDueIndexers> {
        Ok(crate::RssDueIndexers::unknown())
    }

    /// Forget any in-memory backoff held for one indexer. Saving an indexer
    /// with new credentials or a new endpoint is the operator's "try again":
    /// the caller clears the persisted backoff row and this drops its mirror,
    /// so the next search dispatches instead of skipping the indexer.
    async fn reset_indexer_backoff(&self, _indexer_id: &str) {}

    fn search_plan_capability(&self) -> Option<IndexerSearchPlanCapability> {
        None
    }

    async fn search_plan(
        &self,
        _request: IndexerSearchPlanRequest,
        _mode: SearchMode,
        _operation: IndexerErrorOperation,
        _cancel_token: tokio_util::sync::CancellationToken,
        _event_sink: IndexerSearchStrategyEventSink,
    ) -> AppResult<IndexerSearchPlanSummary> {
        Err(AppError::Repository(
            "indexer does not support strategy-plan search".to_string(),
        ))
    }

    /// Run one prepared strategy against this single indexer.
    ///
    /// The default forwards to [`Self::search`] and drops
    /// `request.rss_catch_up`; an adapter that can hand the RSS catch-up
    /// marker to its provider overrides this.
    async fn search_strategy(
        &self,
        request: crate::IndexerSearchStrategyRequest,
        mode: SearchMode,
        operation: IndexerErrorOperation,
        cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        self.search(
            request.query,
            request.ids,
            request.category,
            request.facet,
            request.id_search_facet,
            request.newznab_categories,
            None,
            mode,
            operation,
            request.season,
            request.episode,
            request.absolute_episode,
            request.year,
            request.tagged_aliases,
            None,
            cancel_token,
        )
        .await
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "indexer search forwards the full caller-controlled search envelope to plugins"
    )]
    async fn search(
        &self,
        query: String,
        ids: std::collections::HashMap<String, String>,
        category: Option<String>,
        facet: Option<String>,
        id_search_facet: Option<String>,
        newznab_categories: Option<Vec<String>>,
        indexer_routing: Option<IndexerRoutingPlan>,
        mode: SearchMode,
        operation: IndexerErrorOperation,
        season: Option<u32>,
        episode: Option<u32>,
        absolute_episode: Option<u32>,
        // The subject's known release year, carried for providers that accept a
        // year qualifier. Only a genuinely known year is sent — never a guess,
        // and never a series year for a season/episode search.
        year: Option<i32>,
        tagged_aliases: Vec<TaggedAlias>,
        learning_context: Option<IndexerSearchLearningContext>,
        cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        let (page_tx, mut page_rx) = tokio::sync::mpsc::channel(2);
        let page_sink = crate::IndexerSearchPageSink::new(page_tx, 2);
        let producer = self.search_stream(
            query,
            ids,
            category,
            facet,
            id_search_facet,
            newznab_categories,
            indexer_routing,
            mode,
            operation,
            season,
            episode,
            absolute_episode,
            year,
            tagged_aliases,
            learning_context,
            cancel_token,
            page_sink,
        );
        tokio::pin!(producer);

        let mut results = Vec::new();
        let mut page_source_open = true;
        let mut response = loop {
            tokio::select! {
                response = &mut producer => break response?,
                page = page_rx.recv(), if page_source_open => match page {
                    Some(page) => results.extend(page.results),
                    None => page_source_open = false,
                },
            }
        };
        while let Some(page) = page_rx.recv().await {
            results.extend(page.results);
        }
        if results.is_empty() {
            results = std::mem::take(&mut response.results);
        }
        response.results = results;
        Ok(response)
    }

    /// An operator's raw text search. The multi-indexer client dispatches it
    /// to each eligible indexer; a single-indexer adapter answers it itself,
    /// and this default asks [`Self::search`] for the bare query, which
    /// cannot carry the page size or a source cursor. Adapters must explicitly
    /// implement page reads rather than silently replaying the first page.
    async fn search_raw_text(
        &self,
        request: crate::RawTextSearchRequest,
        cancel_token: tokio_util::sync::CancellationToken,
    ) -> AppResult<IndexerSearchResponse> {
        if request.page.is_some() || request.nab.is_some() || request.recent_paging {
            return Err(AppError::validation_refused(
                crate::CatalogReason::RawSearchPagingUnsupported,
                "This indexer adapter does not support raw page reads",
            ));
        }
        self.search(
            request.query,
            std::collections::HashMap::new(),
            None,
            None,
            None,
            Some(request.categories).filter(|categories| !categories.is_empty()),
            None,
            SearchMode::Interactive,
            IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            Vec::new(),
            None,
            cancel_token,
        )
        .await
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the streaming adapter preserves the complete search envelope"
    )]
    async fn search_queries_stream(
        &self,
        queries: Vec<String>,
        ids: std::collections::HashMap<String, String>,
        category: Option<String>,
        facet: Option<String>,
        id_search_facet: Option<String>,
        newznab_categories: Option<Vec<String>>,
        indexer_routing: Option<IndexerRoutingPlan>,
        mode: SearchMode,
        operation: IndexerErrorOperation,
        season: Option<u32>,
        episode: Option<u32>,
        // Application-only guard context. Single-indexer adapters ignore it;
        // it must never alter the external plugin search protocol.
        _numbering_context: IndexerSearchNumberingContext,
        absolute_episode: Option<u32>,
        year: Option<i32>,
        tagged_aliases: Vec<TaggedAlias>,
        learning_context: Option<IndexerSearchLearningContext>,
        cancel_token: tokio_util::sync::CancellationToken,
        page_sink: crate::IndexerSearchPageSink,
    ) -> AppResult<IndexerSearchResponse> {
        let mut combined: Option<IndexerSearchResponse> = None;
        for query in queries {
            let mut response = self
                .search_stream(
                    query,
                    ids.clone(),
                    category.clone(),
                    facet.clone(),
                    id_search_facet.clone(),
                    newznab_categories.clone(),
                    indexer_routing.clone(),
                    mode,
                    operation,
                    season,
                    episode,
                    absolute_episode,
                    year,
                    tagged_aliases.clone(),
                    learning_context.clone(),
                    cancel_token.child_token(),
                    page_sink.clone(),
                )
                .await?;
            if let Some(existing) = combined.as_mut() {
                existing.results.append(&mut response.results);
                existing
                    .indexer_outcomes
                    .append(&mut response.indexer_outcomes);
                if response.completion != IndexerSearchCompletion::Complete {
                    existing.completion = response.completion;
                }
                existing.api_current = response.api_current.or(existing.api_current);
                existing.api_max = response.api_max.or(existing.api_max);
                existing.grab_current = response.grab_current.or(existing.grab_current);
                existing.grab_max = response.grab_max.or(existing.grab_max);
            } else {
                combined = Some(response);
            }
        }
        Ok(combined.unwrap_or(IndexerSearchResponse {
            next_cursor: None,
            results: Vec::new(),
            completion: IndexerSearchCompletion::Complete,
            api_current: None,
            api_max: None,
            grab_current: None,
            grab_max: None,
            indexer_outcomes: Vec::new(),
        }))
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the streaming adapter preserves the complete search envelope"
    )]
    async fn search_stream(
        &self,
        query: String,
        ids: std::collections::HashMap<String, String>,
        category: Option<String>,
        facet: Option<String>,
        id_search_facet: Option<String>,
        newznab_categories: Option<Vec<String>>,
        indexer_routing: Option<IndexerRoutingPlan>,
        mode: SearchMode,
        operation: IndexerErrorOperation,
        season: Option<u32>,
        episode: Option<u32>,
        absolute_episode: Option<u32>,
        year: Option<i32>,
        tagged_aliases: Vec<TaggedAlias>,
        learning_context: Option<IndexerSearchLearningContext>,
        cancel_token: tokio_util::sync::CancellationToken,
        page_sink: crate::IndexerSearchPageSink,
    ) -> AppResult<IndexerSearchResponse> {
        let mut response = self
            .search(
                query,
                ids,
                category,
                facet,
                id_search_facet,
                newznab_categories,
                indexer_routing,
                mode,
                operation,
                season,
                episode,
                absolute_episode,
                year,
                tagged_aliases,
                learning_context,
                cancel_token,
            )
            .await?;
        if !response.results.is_empty() {
            page_sink
                .send(std::mem::take(&mut response.results))
                .await
                .map_err(|_| AppError::canceled("indexer scoring pipeline closed"))?;
        }
        Ok(response)
    }

    async fn prune_search_learning(&self, _indexer_id: &str) -> AppResult<()> {
        Ok(())
    }

    /// Resolve an indexer-owned download URL when the provider needs to run its
    /// own authenticated grab flow. `None` preserves the router's normal direct
    /// or challenge-solver artifact resolution, so an indexer that has no such
    /// flow needs no implementation at all.
    async fn resolve_download(
        &self,
        _download_url: &str,
    ) -> AppResult<Option<ResolvedDownloadArtifact>> {
        Ok(None)
    }

    /// Re-run the indexer's `resolve` action for an HTTP-family release right
    /// before submission, returning the fresh release it describes. `None`
    /// means the provider declares no such action, so the release is submitted
    /// as it was listed. The caller refuses a result whose identity changed.
    async fn resolve_http_release(
        &self,
        _release: &scryer_plugin_sdk::PluginHttpRelease,
    ) -> AppResult<Option<scryer_plugin_sdk::PluginHttpRelease>> {
        Ok(None)
    }
}

/// Persisted identity charged for an observed request, independent of the
/// configuration used to execute a connection test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerAccountingContext {
    pub indexer_id: String,
    pub indexer_name: String,
}

impl IndexerAccountingContext {
    pub fn for_config(config: &IndexerConfig) -> Option<Self> {
        crate::indexer_error_history_is_persistable(&config.id).then(|| Self {
            indexer_id: config.id.clone(),
            indexer_name: config.name.clone(),
        })
    }
}

/// Config fields a plugin adds for the values entered so far, plus the
/// static field keys it hides for those values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginDynamicConfigFields {
    pub fields: Vec<scryer_domain::ConfigFieldDef>,
    pub hidden_field_keys: Vec<String>,
}

/// An image challenge an indexer's sign-in asks the operator to solve. The
/// answer goes in `answer_field_key`. Transient: never persisted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerLoginChallenge {
    pub answer_field_key: String,
    /// One of [`crate::login_challenge_refusal::IMAGE_CONTENT_TYPES`].
    pub content_type: String,
    /// The image, standard base64, at most
    /// [`crate::login_challenge_refusal::MAX_IMAGE_BYTES`] decoded.
    pub image_base64: String,
}

/// The indexer provider surface the application consumes.
///
/// Every method on this trait is dispatched by
/// [`crate::IndexerProviderRegistry`], which routes each call to a host-native
/// provider or to the plugin provider. A new method must get its dispatch
/// there in the same change; otherwise production calls fall through to the
/// default body below.
pub trait IndexerPluginProvider: Send + Sync {
    /// Validate normalized instance configuration using provider-owned
    /// descriptor metadata. Providers without such metadata accept it.
    fn validate_config_for_provider(
        &self,
        _provider_type: &str,
        _config_json: &str,
    ) -> AppResult<()> {
        Ok(())
    }

    fn client_for_provider(&self, config: &IndexerConfig) -> Option<Arc<dyn IndexerClient>>;
    fn client_for_provider_with_proxy(
        &self,
        config: &IndexerConfig,
        _proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> Option<Arc<dyn IndexerClient>> {
        self.client_for_provider(config)
    }
    fn management_client_for_provider(
        &self,
        _config: &IndexerConfig,
    ) -> Option<Arc<dyn IndexerManagementClient>> {
        None
    }
    fn client_for_provider_with_accounting(
        &self,
        config: &IndexerConfig,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
        _accounting: Option<&IndexerAccountingContext>,
    ) -> Option<Arc<dyn IndexerClient>> {
        self.client_for_provider_with_proxy(config, proxy_config)
    }
    fn management_client_for_provider_with_accounting(
        &self,
        config: &IndexerConfig,
        _accounting: Option<&IndexerAccountingContext>,
    ) -> Option<Arc<dyn IndexerManagementClient>> {
        self.management_client_for_provider(config)
    }
    fn available_provider_types(&self) -> Vec<String>;
    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }
    fn builtin_descriptor_for_provider(
        &self,
        _provider_type: &str,
    ) -> Option<scryer_plugin_sdk::PluginDescriptor> {
        None
    }
    fn restore_builtin_plugin_with_settings(
        &self,
        provider_type: &str,
        settings: std::collections::BTreeMap<String, String>,
    ) -> Result<(), String> {
        if !settings.is_empty() {
            return Err("builtin settings are unsupported".into());
        }
        self.restore_builtin_plugin(provider_type)
    }
    fn reload_runtime_plugins_with_builtin_settings(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
        settings: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    ) -> Result<(), String> {
        if settings.values().any(|values| !values.is_empty()) {
            return Err("builtin settings are unsupported".into());
        }
        self.reload_runtime_plugins(runtime_plugins, disabled_builtins)
    }
    fn plugin_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn search_semantics_version_for_provider(&self, _provider_type: &str) -> Option<u32> {
        None
    }
    fn plugin_sdk_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_sdk_constraint_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_type_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn scoring_policies(&self) -> Vec<scryer_rules::UserPolicy>;
    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let _ = plugin;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn prepare_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support builtin runtime preparation".to_string())
    }
    fn restore_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support builtin runtime restoration".to_string())
    }
    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (external_wasm_bytes, disabled_builtins);
        Err("this provider does not support dynamic reload".to_string())
    }
    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (runtime_plugins, disabled_builtins);
        Err("this provider does not support runtime-load reload".to_string())
    }
    fn config_fields_for_provider(
        &self,
        _provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        vec![]
    }
    /// Static config field keys whose values decide the plugin's dynamic
    /// config fields. Empty when the plugin declares none.
    fn dynamic_config_trigger_keys_for_provider(&self, _provider_type: &str) -> Vec<String> {
        vec![]
    }
    fn plugin_name_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_description_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn default_base_url_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn rate_limit_seconds_for_provider(&self, _provider_type: &str) -> Option<i64> {
        None
    }
    fn management_capabilities_for_provider(
        &self,
        _provider_type: &str,
    ) -> scryer_domain::IndexerManagementCapabilities {
        scryer_domain::IndexerManagementCapabilities::default()
    }
    fn capabilities_for_provider(
        &self,
        _provider_type: &str,
    ) -> scryer_domain::IndexerProviderCapabilities {
        scryer_domain::IndexerProviderCapabilities {
            rss: true,
            supported_ids: std::collections::HashMap::from([
                ("movie".into(), vec!["imdb_id".into()]),
                ("series".into(), vec!["tvdb_id".into()]),
            ]),
            deduplicates_aliases: false,
            season_param: Some("season".into()),
            episode_param: Some("ep".into()),
            query_param: Some("q".into()),
            search: true,
            imdb_search: true,
            tvdb_search: true,
            anidb_search: false,
            ..Default::default()
        }
    }
}

#[async_trait]
pub trait IndexerManagementClient: Send + Sync {
    async fn validate_connection(&self) -> AppResult<IndexerValidationResult>;
    async fn preview_sync_plan(&self, parent_config_id: &str) -> AppResult<IndexerSyncPlan> {
        self.plan_sync(parent_config_id).await
    }
    async fn plan_sync(&self, _parent_config_id: &str) -> AppResult<IndexerSyncPlan> {
        Err(AppError::Repository(
            "managed child sync is not supported for this provider".to_string(),
        ))
    }
    /// A sync plan that also carries capabilities, fetched only for the child
    /// keys in `caps_due`. Every other child comes back without a snapshot and
    /// costs no capabilities request.
    async fn enrichment_sync_plan(
        &self,
        _parent_config_id: &str,
        _caps_due: &std::collections::HashSet<String>,
    ) -> AppResult<Option<IndexerSyncPlan>> {
        Ok(None)
    }
    fn name(&self) -> &str;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExternalPluginWasm<'a> {
    pub bytes: &'a [u8],
    pub first_party: bool,
}

#[derive(Clone)]
pub struct RuntimePluginLoad {
    /// Database installation identity; absent only during pre-install validation.
    pub installation_id: Option<String>,
    pub descriptor: scryer_plugin_sdk::PluginDescriptor,
    pub wasm_bytes: Vec<u8>,
    pub first_party: bool,
    /// Installation-scoped values; never serialized with the public descriptor.
    pub settings: std::collections::BTreeMap<String, String>,
}

impl std::fmt::Debug for RuntimePluginLoad {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimePluginLoad")
            .field("plugin_id", &self.descriptor.id)
            .field("first_party", &self.first_party)
            .field("setting_count", &self.settings.len())
            .finish_non_exhaustive()
    }
}

pub trait DownloadClientPluginProvider: Send + Sync {
    fn client_for_config(&self, config: &DownloadClientConfig) -> Option<Arc<dyn DownloadClient>>;
    /// Build a client whose egress goes through the operator's assigned proxy.
    ///
    /// Mirrors `IndexerPluginProvider::client_for_provider_with_proxy`. The
    /// default ignores the proxy so test doubles that predate proxy support
    /// keep compiling; the real provider overrides it and keys its cache on the
    /// proxy revision.
    fn client_for_config_with_proxy(
        &self,
        config: &DownloadClientConfig,
        _proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> Option<Arc<dyn DownloadClient>> {
        self.client_for_config(config)
    }
    fn available_provider_types(&self) -> Vec<String>;
    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }
    fn plugin_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_sdk_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_sdk_constraint_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn config_fields_for_provider(
        &self,
        _provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        vec![]
    }
    fn plugin_name_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn default_base_url_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn accepted_inputs_for_provider(&self, _provider_type: &str) -> Vec<String> {
        vec![]
    }
    /// Whether the plugin declared `host_fs_required`: it works through
    /// folders on Scryer's host rather than a server.
    fn host_fs_required_for_provider(&self, _provider_type: &str) -> bool {
        false
    }
    /// The `http` capability block a download-client plugin declared, when
    /// it accepts HTTP-family releases.
    fn http_capabilities_for_provider(
        &self,
        _provider_type: &str,
    ) -> Option<scryer_domain::DownloadClientHttpCapabilities> {
        None
    }
    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let _ = plugin;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn restore_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support builtin runtime restoration".to_string())
    }
    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (external_wasm_bytes, disabled_builtins);
        Err("this provider does not support dynamic reload".to_string())
    }
    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (runtime_plugins, disabled_builtins);
        Err("this provider does not support runtime-load reload".to_string())
    }
    fn plugin_description_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationAppPayload {
    pub name: String,
    pub version: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationExternalIdsPayload {
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub anidb_id: Option<String>,
    pub tvmaze_id: Option<String>,
    pub anilist_ids: Vec<String>,
    pub mal_ids: Vec<String>,
    pub kitsu_ids: Vec<String>,
    pub by_source: BTreeMap<String, Vec<String>>,
    /// The same ids in `ExternalId::key()` form — `source:kind:value` — because a provider's number
    /// alone is ambiguous across entity kinds (tvdb movie 7373 and tvdb series 307111 are unrelated).
    /// Empty for the events that only carry a title snapshot, which has no kind to report.
    pub by_source_key: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationActorPayload {
    pub user_id: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NotificationSeverityPayload {
    #[default]
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationTitlePayload {
    pub id: Option<String>,
    pub name: String,
    pub facet: String,
    pub year: Option<i32>,
    pub slug: Option<String>,
    pub path: Option<String>,
    pub overview: Option<String>,
    pub sort_title: Option<String>,
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub original_language: Option<String>,
    pub original_country: Option<String>,
    /// Fields below carry the title metadata media-server plugins (Jellyfin in
    /// particular) need to enrich an item without a second datastore lookup.
    /// They are absent on event contexts that only carry a title snapshot.
    pub release_date: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub studio: Option<String>,
    pub network: Option<String>,
    pub content_status: Option<String>,
    pub external_ids: NotificationExternalIdsPayload,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationEpisodePayload {
    pub id: Option<String>,
    pub episode_ids: Vec<String>,
    pub media_file_id: Option<String>,
    pub media_file_path: Option<String>,
    pub display: Option<String>,
    pub collection_id: Option<String>,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub absolute_number: Option<String>,
    pub title: Option<String>,
    pub overview: Option<String>,
    pub air_date: Option<String>,
    pub air_date_utc: Option<String>,
    pub episode_type: Option<String>,
    pub finale_type: Option<String>,
    pub tvdb_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationReleasePayload {
    pub source_title: Option<String>,
    pub source_hint: Option<String>,
    pub quality: Option<String>,
    pub provider: Option<String>,
    pub language: Option<String>,
    pub release_group: Option<String>,
    pub protocol: Option<String>,
    pub indexer: Option<String>,
    pub languages: Vec<String>,
    pub custom_scores: BTreeMap<String, i32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationDownloadPayload {
    pub download_id: Option<String>,
    pub client_id: Option<String>,
    pub client_name: Option<String>,
    pub client_type: Option<String>,
    pub title: Option<String>,
    pub status: Option<String>,
    pub status_message: Option<String>,
    pub size_bytes: Option<i64>,
    pub progress_percent: Option<i32>,
    pub output_path: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationImportPayload {
    pub import_id: Option<String>,
    pub source_system: Option<String>,
    pub source_ref: Option<String>,
    pub source_title: Option<String>,
    pub source_path: Option<String>,
    pub dest_path: Option<String>,
    pub imported_count: Option<i32>,
    pub status: Option<String>,
    pub skipped_count: Option<i32>,
    pub rejected_count: Option<i32>,
    pub upgrade: bool,
    pub deleted_paths: Vec<String>,
    pub replaced_paths: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationHealthPayload {
    pub status: Option<String>,
    pub message: Option<String>,
    pub severity: Option<String>,
    pub code: Option<String>,
    pub details: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationMediaUpdateTypePayload {
    Created,
    Modified,
    Deleted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationMediaUpdatePayload {
    pub path: String,
    pub update_type: NotificationMediaUpdateTypePayload,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationFilePayload {
    pub primary_path: Option<String>,
    pub media_updates: Vec<NotificationMediaUpdatePayload>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationMediaFilePayload {
    pub id: Option<String>,
    pub path: String,
    pub previous_path: Option<String>,
    pub recycle_bin_path: Option<String>,
    pub size_bytes: Option<i64>,
    pub quality: Option<String>,
    pub release_group: Option<String>,
    pub scene_name: Option<String>,
    pub audio_languages: Vec<String>,
    pub subtitle_languages: Vec<String>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_channels: Option<String>,
    pub video_width: Option<i32>,
    pub video_height: Option<i32>,
    pub video_bit_depth: Option<i32>,
    pub video_hdr_format: Option<String>,
    pub video_frame_rate: Option<String>,
    pub container_format: Option<String>,
    pub edition: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationApplicationUpdatePayload {
    pub current_version: Option<String>,
    pub target_version: Option<String>,
    pub status: Option<String>,
    pub summary: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationManualInteractionPayload {
    pub kind: Option<String>,
    pub reason: Option<String>,
    pub link: Option<String>,
}

/// Where a moved title came from and went to; carried by `title_moved`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationTitleMovePayload {
    pub operation_id: Option<String>,
    pub operation_type: Option<String>,
    pub mode: Option<String>,
    pub source_library_id: Option<String>,
    pub source_library_name: Option<String>,
    pub destination_library_id: Option<String>,
    pub destination_library_name: Option<String>,
    pub source_path: Option<String>,
    pub destination_path: Option<String>,
    pub completed_with_warnings: bool,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationMediaRequestPayload {
    pub request_id: Option<String>,
    pub library_id: Option<String>,
    pub status: Option<String>,
    pub facet: Option<String>,
    pub requested_quality_profile_id: Option<String>,
    pub requested_quality_profile_name: Option<String>,
    pub requested_monitor_type: Option<String>,
    pub approved_quality_profile_id: Option<String>,
    pub approved_quality_profile_name: Option<String>,
    pub created_title_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationPayload {
    pub schema_version: u32,
    pub event_type: scryer_domain::NotificationEventType,
    pub event_id: Option<String>,
    pub occurred_at: Option<String>,
    pub correlation_id: Option<String>,
    pub actor: Option<NotificationActorPayload>,
    pub severity: Option<NotificationSeverityPayload>,
    pub is_test: bool,
    pub summary_title: String,
    pub summary_message: String,
    pub app: NotificationAppPayload,
    pub title: Option<NotificationTitlePayload>,
    pub episode: Option<NotificationEpisodePayload>,
    pub episodes: Vec<NotificationEpisodePayload>,
    pub release: Option<NotificationReleasePayload>,
    pub download: Option<NotificationDownloadPayload>,
    pub import: Option<NotificationImportPayload>,
    pub health: Option<NotificationHealthPayload>,
    pub file: Option<NotificationFilePayload>,
    pub media_files: Vec<NotificationMediaFilePayload>,
    pub application_update: Option<NotificationApplicationUpdatePayload>,
    pub manual_interaction: Option<NotificationManualInteractionPayload>,
    pub media_request: Option<NotificationMediaRequestPayload>,
    pub title_move: Option<NotificationTitleMovePayload>,
    /// Name of the added quality profile a grab, import, upgrade or file
    /// deletion belongs to; `None` for the main quality profile.
    pub quality_profile_name: Option<String>,
}

#[async_trait]
pub trait NotificationClient: Send + Sync {
    async fn send_notification(&self, payload: &NotificationPayload) -> AppResult<()>;
}

#[async_trait]
pub trait SubtitleProviderClient: Send + Sync {
    async fn search(
        &self,
        query: &crate::subtitles::SubtitleQuery,
    ) -> AppResult<Vec<crate::subtitles::SubtitleMatch>>;
    async fn download(&self, provider_file_id: &str) -> AppResult<crate::subtitles::SubtitleFile>;
    async fn validate_connection(&self) -> AppResult<SubtitleProviderValidationResult>;
    async fn generate(
        &self,
        _request: &SubtitleGenerationInput,
    ) -> AppResult<crate::subtitles::SubtitleFile> {
        Err(AppError::Repository(
            "subtitle generation is not supported for this provider".to_string(),
        ))
    }
    /// Repairs recognition errors in a text subtitle (SDK 3.23.0 cleanup).
    async fn cleanup(
        &self,
        _request: &crate::SubtitleCleanupInput,
    ) -> AppResult<crate::SubtitleCleanupOutput> {
        Err(AppError::Repository(
            "subtitle cleanup is not supported for this provider".to_string(),
        ))
    }
    fn name(&self) -> &str;
}

#[derive(Debug, Clone)]
pub struct SubtitleSyncReferenceSubtitle {
    pub content: Vec<u8>,
    pub format: String,
    pub file_name: Option<String>,
    pub encoding_hint: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SubtitleSyncJob {
    pub input_path: PathBuf,
    pub subtitle_content: Vec<u8>,
    pub subtitle_format: String,
    pub subtitle_file_name: Option<String>,
    pub subtitle_encoding_hint: Option<String>,
    pub reference_subtitle: Option<SubtitleSyncReferenceSubtitle>,
    pub max_offset_seconds: i64,
    pub sync_options: SubtitleSyncOptions,
    pub expected_codec: Option<SubtitleSyncAudioCodec>,
    pub media_metadata: Option<SubtitleSyncMediaMetadataSnapshot>,
    /// The audio track to align against.
    pub audio_selector: AudioStreamSelector,
}

/// A subtitle as the sync engine re-timed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleSyncRewrite {
    pub content: Vec<u8>,
    pub format: String,
}

/// What an alignment found, and the re-timed subtitle when one was applied.
#[derive(Debug, Clone)]
pub struct SubtitleSyncAlignment {
    pub applied: bool,
    pub offset_ms: i64,
    pub rewritten_subtitle: Option<SubtitleSyncRewrite>,
    pub score: Option<f64>,
    pub selected_framerate_ratio: Option<f64>,
    pub consistency_ratio: Option<f64>,
    pub nosplit_score: Option<f64>,
    pub split_score: Option<f64>,
    pub skipped_reason: Option<SubtitleSyncAlignSkipReason>,
    pub backend: String,
    pub warnings: Vec<String>,
    pub message: Option<String>,
}

#[async_trait]
pub trait SubtitleSyncClient: Send + Sync {
    async fn align_subtitle(&self, job: SubtitleSyncJob) -> AppResult<SubtitleSyncAlignment>;
}

pub trait NotificationPluginProvider: Send + Sync {
    fn client_for_channel(
        &self,
        config: &scryer_domain::NotificationChannelConfig,
    ) -> Option<Arc<dyn NotificationClient>>;
    fn available_provider_types(&self) -> Vec<String>;
    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }
    fn plugin_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_sdk_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_sdk_constraint_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn supported_events_for_provider(
        &self,
        _provider_type: &str,
    ) -> Vec<scryer_domain::NotificationEventType> {
        vec![]
    }
    fn supports_test_for_provider(&self, _provider_type: &str) -> bool {
        false
    }
    fn config_fields_for_provider(&self, provider_type: &str)
    -> Vec<scryer_domain::ConfigFieldDef>;
    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String>;
    fn plugin_description_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let _ = plugin;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn restore_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support builtin runtime restoration".to_string())
    }
    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (external_wasm_bytes, disabled_builtins);
        Err("this provider does not support dynamic reload".to_string())
    }
    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (runtime_plugins, disabled_builtins);
        Err("this provider does not support runtime-load reload".to_string())
    }
}

/// One installed plugin that may declare downloaded resources.
#[derive(Clone, Debug)]
pub struct InstalledPluginResources {
    pub plugin_id: String,
    /// What it declares. `None` when its stored descriptor cannot be read.
    pub descriptor: Option<scryer_plugin_sdk::PluginDescriptor>,
}

pub trait SubtitlePluginProvider: Send + Sync {
    /// Told every installed subtitle plugin, disabled ones too, whenever that
    /// changes, so what they downloaded is kept and the rest may go.
    fn set_installed_plugins(&self, _installed: &[InstalledPluginResources]) {}
    fn client_for_config(
        &self,
        config: &scryer_domain::SubtitleProviderConfig,
        host_bindings: &std::collections::HashMap<scryer_domain::PluginHostBindingId, String>,
    ) -> Option<Arc<dyn SubtitleProviderClient>>;
    fn subtitle_sync_client(&self) -> Option<Arc<dyn SubtitleSyncClient>> {
        None
    }
    /// Installed plugins that generate subtitles from image subtitle streams.
    fn image_subtitle_generators(&self) -> Vec<crate::ImageSubtitleGenerator> {
        vec![]
    }
    /// A client for the generator or cleanup plugin `provider_type`, which
    /// needs no provider configuration.
    fn generator_client(&self, _provider_type: &str) -> Option<Arc<dyn SubtitleProviderClient>> {
        None
    }
    /// A client for an installed plugin with cleanup rules for `language`
    /// (a subtitle search code).
    fn text_cleanup_client(&self, _language: &str) -> Option<Arc<dyn SubtitleProviderClient>> {
        None
    }
    fn available_provider_types(&self) -> Vec<String>;
    fn builtin_provider_types(&self) -> Vec<String> {
        vec![]
    }
    fn builtin_descriptor_for_provider(
        &self,
        _provider_type: &str,
    ) -> Option<scryer_plugin_sdk::PluginDescriptor> {
        None
    }
    fn restore_builtin_plugin_with_settings(
        &self,
        provider_type: &str,
        settings: std::collections::BTreeMap<String, String>,
    ) -> Result<(), String> {
        if !settings.is_empty() {
            return Err("builtin settings are unsupported".into());
        }
        self.restore_builtin_plugin(provider_type)
    }
    fn reload_runtime_plugins_with_builtin_settings(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
        settings: &std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    ) -> Result<(), String> {
        if settings.values().any(|values| !values.is_empty()) {
            return Err("builtin settings are unsupported".into());
        }
        self.reload_runtime_plugins(runtime_plugins, disabled_builtins)
    }
    fn plugin_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_sdk_version_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn plugin_sdk_constraint_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn supports_catalog_search_for_provider(&self, provider_type: &str) -> bool;
    fn recommended_facets_for_provider(&self, provider_type: &str) -> Vec<String>;
    fn config_fields_for_provider(&self, provider_type: &str)
    -> Vec<scryer_domain::ConfigFieldDef>;
    fn plugin_name_for_provider(&self, provider_type: &str) -> Option<String>;
    fn plugin_description_for_provider(&self, _provider_type: &str) -> Option<String> {
        None
    }
    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let _ = plugin;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn remove_runtime_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support single-plugin runtime mutation".to_string())
    }
    fn prepare_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support builtin runtime preparation".to_string())
    }
    fn restore_builtin_plugin(&self, provider_type: &str) -> Result<(), String> {
        let _ = provider_type;
        Err("this provider does not support builtin runtime restoration".to_string())
    }
    fn reload_plugins(
        &self,
        external_wasm_bytes: &[ExternalPluginWasm<'_>],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (external_wasm_bytes, disabled_builtins);
        Err("this provider does not support dynamic reload".to_string())
    }
    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (runtime_plugins, disabled_builtins);
        Err("this provider does not support runtime-load reload".to_string())
    }
}

#[async_trait]
pub trait ArchiveExtractorClient: Send + Sync {
    async fn process(
        &self,
        request: ArchivePluginProcessRequest,
    ) -> AppResult<ArchivePluginProcessResponse>;

    async fn process_with_limits(
        &self,
        request: ArchivePluginProcessRequest,
        _limits: scryer_plugin_sdk::ArchiveExtractionLimits,
    ) -> AppResult<ArchivePluginProcessResponse> {
        self.process(request).await
    }

    /// Execution time excludes coordinator admission when the host owns a gate.
    async fn process_with_budget(
        &self,
        request: ArchivePluginProcessRequest,
        limits: scryer_plugin_sdk::ArchiveExtractionLimits,
        budget: std::time::Duration,
    ) -> AppResult<(ArchivePluginProcessResponse, std::time::Duration)> {
        let started = tokio::time::Instant::now();
        let response = tokio::time::timeout(budget, self.process_with_limits(request, limits))
            .await
            .map_err(|_| {
                AppError::archive_extraction_timed_out("archive execution budget exhausted")
            })??;
        Ok((response, started.elapsed()))
    }
}

#[derive(Clone)]
pub struct ArchiveExtractorSelection {
    pub installation_id: Option<String>,
    pub client: Arc<dyn ArchiveExtractorClient>,
    pub passwords: crate::import::archive_passwords::ArchivePasswordCandidates,
}

pub trait ArchiveExtractorPluginProvider: Send + Sync {
    fn client_for_format(
        &self,
        format: ArchivePluginFormat,
    ) -> Option<Arc<dyn ArchiveExtractorClient>>;

    /// A pinned client and its own installation-scoped password snapshot.
    fn select_for_format(
        &self,
        format: ArchivePluginFormat,
    ) -> AppResult<Option<ArchiveExtractorSelection>> {
        Ok(self
            .client_for_format(format)
            .map(|client| ArchiveExtractorSelection {
                installation_id: None,
                client,
                passwords: Default::default(),
            }))
    }

    fn available_provider_types(&self) -> Vec<String>;

    fn upsert_runtime_plugin(&self, plugin: RuntimePluginLoad) -> Result<(), String> {
        let _ = plugin;
        Err("this provider does not support runtime-load upsert".to_string())
    }

    fn remove_runtime_plugin(&self, installation_id: &str) -> Result<(), String> {
        let _ = installation_id;
        Err("this provider does not support runtime-load removal".to_string())
    }

    fn reload_runtime_plugins(
        &self,
        runtime_plugins: &[RuntimePluginLoad],
        disabled_builtins: &[String],
    ) -> Result<(), String> {
        let _ = (runtime_plugins, disabled_builtins);
        Err("this provider does not support runtime-load reload".to_string())
    }
}

/// An outage-class srrdb failure: a timeout, a transport error, a 429, or a
/// 5xx. It is the only signal that makes a caller stop asking within one
/// import; every other failure is an ordinary miss and answers `Ok(None)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SrrdbOutage;

impl std::fmt::Display for SrrdbOutage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("srrdb lookup is unavailable")
    }
}

impl std::error::Error for SrrdbOutage {}

/// An outage-class disc lookup failure: a timeout, a transport error, a 429
/// or a 5xx. Every other failure is an ordinary miss and answers `Ok(None)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscDbOutage;

impl std::fmt::Display for DiscDbOutage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("disc lookup is unavailable")
    }
}

impl std::error::Error for DiscDbOutage {}

/// What a disc database says about one disc.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscDbRecord {
    /// The TMDB id of the film or series the disc belongs to.
    pub tmdb_id: Option<String>,
    /// The IMDb id of the film or series the disc belongs to.
    pub imdb_id: Option<String>,
    /// Whether the disc belongs to a film or a series.
    pub media_kind: DiscDbMediaKind,
    pub titles: Vec<DiscDbTitle>,
}

/// What a disc database record is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DiscDbMediaKind {
    /// A film.
    Movie,
    /// A series.
    Series,
    /// Absent, or a kind this client does not know.
    #[default]
    Unknown,
}

/// What one title of a disc is, as the disc database classes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscDbItemKind {
    /// The film itself.
    MainMovie,
    /// An episode of the series.
    Episode,
    /// Bonus material.
    Extra,
    /// A trailer.
    Trailer,
    /// A deleted scene.
    DeletedScene,
    /// A class this client does not know.
    Unknown,
}

/// One title of a disc, as the disc database describes it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscDbTitle {
    /// What the title is; `None` when the database does not say.
    pub item_kind: Option<DiscDbItemKind>,
    /// The season of an episode title, when the database gives one.
    pub season: Option<u32>,
    /// The episode number of an episode title, when the database gives one.
    pub episode: Option<u32>,
    /// The item's name, such as an episode's title.
    pub name: Option<String>,
    /// The playlist file the title was read from, for example `00800.mpls`.
    pub source_file: Option<String>,
    /// The clips the title plays, as the database writes them.
    pub segment_map: Option<String>,
    /// The title's length, as the database writes it: `h:mm:ss`.
    pub duration: Option<String>,
}

/// Looks a disc up by its content hash. The answer is evidence for choosing a
/// title; it never names a path and never decides which movie a download is.
#[async_trait]
pub trait DiscDbLookup: Send + Sync {
    /// `Ok(None)` for every miss and malformed answer; `Err` only for
    /// outage-class failures (timeout, transport, 429, 5xx).
    async fn lookup(&self, content_hash: &str) -> Result<Option<DiscDbRecord>, DiscDbOutage>;
}

/// Recovers the original filename of an obfuscated extracted file.
///
/// The recovered name is a parsing input only; nothing here ever touches the
/// filesystem.
#[async_trait]
pub trait SrrdbFilenameLookup: Send + Sync {
    /// Ok(None) for every miss/ambiguity/failure; Err only for outage-class
    /// failures the caller should stop retrying within this import (timeout,
    /// transport, 429, 5xx).
    async fn recover_filename(
        &self,
        crc32_hex: &str,
        size_bytes: u64,
    ) -> Result<Option<String>, SrrdbOutage>;
}

#[async_trait]
pub trait NotificationChannelRepository: Send + Sync {
    async fn list_channels(&self) -> AppResult<Vec<scryer_domain::NotificationChannelConfig>>;
    async fn get_channel(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::NotificationChannelConfig>>;
    async fn create_channel(
        &self,
        config: scryer_domain::NotificationChannelConfig,
    ) -> AppResult<scryer_domain::NotificationChannelConfig>;
    async fn update_channel(
        &self,
        config: scryer_domain::NotificationChannelConfig,
    ) -> AppResult<scryer_domain::NotificationChannelConfig>;
    async fn delete_channel(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait NotificationSubscriptionRepository: Send + Sync {
    async fn list_subscriptions(&self) -> AppResult<Vec<scryer_domain::NotificationSubscription>>;
    async fn list_subscriptions_for_channel(
        &self,
        channel_id: &str,
    ) -> AppResult<Vec<scryer_domain::NotificationSubscription>>;
    async fn list_subscriptions_for_target(
        &self,
        target_kind: scryer_domain::NotificationTargetKind,
        target_id: &str,
    ) -> AppResult<Vec<scryer_domain::NotificationSubscription>>;
    async fn list_subscriptions_for_event(
        &self,
        event_type: scryer_domain::NotificationEventType,
    ) -> AppResult<Vec<scryer_domain::NotificationSubscription>>;
    async fn create_subscription(
        &self,
        sub: scryer_domain::NotificationSubscription,
    ) -> AppResult<scryer_domain::NotificationSubscription>;
    async fn update_subscription(
        &self,
        sub: scryer_domain::NotificationSubscription,
    ) -> AppResult<scryer_domain::NotificationSubscription>;
    async fn delete_subscription(&self, id: &str) -> AppResult<()>;
}

#[async_trait]
pub trait BuiltinDownloadClientConnectionTester: Send + Sync {
    /// Probe a native download client, through the assigned proxy when there is
    /// one, so a connection test exercises the same egress live traffic uses.
    async fn test_connection(
        &self,
        client_type: &str,
        config_json: &str,
        proxy_config: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<()>;

    /// Probe a Weaver with the link of the saved client `access` belongs to,
    /// as its live traffic does.
    async fn test_linked_weaver(
        &self,
        _config_json: &str,
        _proxy_config: Option<&scryer_domain::ProxyConfig>,
        _access: crate::weaver_link::WeaverLinkAccess,
    ) -> AppResult<()> {
        Err(AppError::validation_refused(
            crate::PluginReason::TestConnectionUnsupported,
            "test connection is not supported for a linked Weaver",
        ))
    }
}

/// The categories one download client answers for this instance.
///
/// An adapter may use this to narrow a server-side read (SABnzbd's
/// `category=`), never to decide what a row means: rows are filtered again on
/// this side regardless. An **empty-string entry means "a category this
/// instance cannot name is in play on this client"** — a live download whose
/// grab-time category is not recorded — and any adapter reading this must then
/// leave its server-side filter off and read the whole page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DownloadClientFeedbackScope {
    pub categories: Vec<String>,
}

/// Fresh evidence about one job on its original configured client.
#[derive(Clone, Debug)]
pub enum DownloadClientObservation {
    Present(Box<DownloadQueueItem>),
    Absent,
    Unknown {
        reason: String,
        next_history_offset: usize,
    },
}

/// Metadata for terminal payload cleanup, never for import admission.
#[derive(Clone, Debug)]
pub struct DownloadCleanupPayload {
    pub download: CompletedDownload,
    /// Additional paths an entry-removal RPC can delete regardless of its data flag.
    pub native_delete_paths: Vec<String>,
}

/// Persistent automatic cleanup, separate from the import outcome.
#[derive(Clone, Debug)]
pub struct DownloadCleanupRecord {
    pub download_id: DownloadId,
    pub client_id: String,
    pub client_type: String,
    pub item_id: String,
    pub tracked_state: String,
    pub title_id: Option<String>,
    pub facet: Option<String>,
    pub source_title: Option<String>,
    pub attempts: u32,
    pub history_offset: usize,
    pub payload_checkpoint: Option<String>,
    /// When the previous attempt ended in a retryable failure, the delay it
    /// was rescheduled with; `None` after any other outcome. Lets the next
    /// failure back off further without counting holds and deferrals.
    pub previous_failure_retry_seconds: Option<i64>,
    /// Not stored: read with the import holds right before the cleanup runs.
    /// An import found the download's file is the library file, so the
    /// client entry may go but never its data.
    pub library_holds_payload: bool,
    /// Not stored: read with the import holds right before the cleanup runs.
    /// Download files an import left on library files without telling
    /// whether each is the library file itself.
    pub library_file_unsettled: Vec<UnsettledLibraryFile>,
}

/// The catalog references one download submission holds, exactly as stored.
///
/// Blank columns read back as `None`; `episode_set_ids` is the submission's
/// episode-link rows, deduplicated and sorted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadTitleReferences {
    pub download_id: DownloadId,
    pub episode_id: Option<String>,
    pub collection_id: Option<String>,
    pub series_movie_link_id: Option<String>,
    pub episode_set_ids: Vec<String>,
}

/// Hand one download from a merged source title to the destination title.
///
/// `references` are already expressed in destination ids. The store applies
/// it only while the submission still belongs to `source_title_id`, and
/// rewrites the submission, its episode links and its cleanup row together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadTitleReassignment {
    pub source_title_id: String,
    pub destination_title_id: String,
    pub destination_facet: String,
    pub references: DownloadTitleReferences,
}

#[derive(Clone, Debug)]
pub enum DownloadCleanupClaim {
    /// Compatibility repositories without durable cleanup support.
    Unmanaged,
    Deferred,
    Claimed(Box<DownloadCleanupRecord>),
    Settled {
        outcome: String,
    },
}

#[derive(Clone, Debug, Default)]
pub struct DownloadClientSnapshotOutcome {
    pub items: Vec<DownloadQueueItem>,
    /// Completed-download rows derived from this same snapshot read, for the
    /// clients that produce both projections from one response.
    ///
    /// The poller's recent-completed lookup consumes these instead of asking
    /// the clients for their history a second time in the same tick. `None`
    /// (or a client missing from `client_ids`) simply means the lookup issues
    /// the read it always did.
    pub completed_downloads: Option<PrefetchedCompletedDownloads>,
    pub authoritative_client_ids: std::collections::HashSet<String>,
    /// Clients that were asked this cycle and errored on at least one read.
    /// A client skipped during feedback backoff was never asked, so it is in
    /// neither this set nor `authoritative_client_ids`; per-client status
    /// judges only clients that were actually consulted.
    pub failed_client_ids: std::collections::HashSet<String>,
    /// Clients whose recent-activity read filled the requested limit, so the
    /// client may hold older history the snapshot never saw.
    ///
    /// The value is the oldest activity timestamp in the returned window
    /// (clients answer newest first), or `None` when a returned row carried
    /// no parseable timestamp. A client absent from this map answered with
    /// fewer rows than the limit, so its returned history is all it holds.
    /// Absence reasoning must treat a saturated client as covering only the
    /// period after that timestamp.
    pub saturated_activity_windows: std::collections::HashMap<String, Option<DateTime<Utc>>>,
    pub any_client_read_succeeded: bool,
}

/// Completed-download rows already read this cycle, with the configured
/// clients they cover.
#[derive(Clone, Debug, Default)]
pub struct PrefetchedCompletedDownloads {
    pub rows: Vec<CompletedDownload>,
    /// Configured client ids whose completed history is fully represented by
    /// `rows`. A client outside this set is not covered, and a caller scoped
    /// to it must read from the client itself.
    pub client_ids: std::collections::HashSet<String>,
}

/// Whether a completed-download row belongs to the requested client scope.
///
/// Shared by the port's own scoped listing and by callers filtering rows they
/// already hold, so both agree on what "in scope" means.
pub fn completed_download_matches_client_scope(
    item: &CompletedDownload,
    client_ids: &[String],
    client_types: &[String],
    excluded_client_types: &[&str],
) -> bool {
    let item_type = item.client_type.trim();
    if excluded_client_types
        .iter()
        .any(|client_type| item_type.eq_ignore_ascii_case(client_type.trim()))
    {
        return false;
    }

    let has_scope = !client_ids.is_empty() || !client_types.is_empty();
    if !has_scope {
        return true;
    }

    let item_client_id = item.client_id.trim();
    let id_matches = !item_client_id.is_empty()
        && client_ids
            .iter()
            .any(|client_id| item_client_id == client_id.trim());
    let type_matches = !item_type.is_empty()
        && client_types
            .iter()
            .any(|client_type| item_type.eq_ignore_ascii_case(client_type.trim()));

    id_matches || type_matches
}

/// A queue or history listing together with the clients whose view could not
/// be read this cycle. The aggregate router degrades a failing client to an
/// empty contribution so one broken client cannot blind the others; callers
/// that decide "is this download still there?" need to know which clients
/// were actually consulted before treating absence as proof.
#[derive(Clone, Debug, Default)]
pub struct DownloadClientListing {
    pub items: Vec<DownloadQueueItem>,
    /// Clients configured for this read that contributed nothing: the read
    /// errored, timed out, was skipped during failure backoff, or the client
    /// could not be constructed from its config.
    pub unreadable_client_ids: Vec<String>,
    /// Number of clients this read was meant to cover.
    pub polled_client_count: usize,
}

impl DownloadClientListing {
    /// A listing from a single client that answered.
    pub fn from_items(items: Vec<DownloadQueueItem>) -> Self {
        Self {
            items,
            unreadable_client_ids: Vec::new(),
            polled_client_count: 1,
        }
    }

    /// True when at least one client was polled and none of them answered.
    pub fn all_unreadable(&self) -> bool {
        self.polled_client_count > 0 && self.unreadable_client_ids.len() >= self.polled_client_count
    }
}

#[async_trait]
pub trait IndexerArtifactResolver: Send + Sync {
    /// Resolves an artifact through host-owned indexer HTTP and solver handling.
    async fn resolve_artifact(
        &self,
        request: &IndexerArtifactResolutionRequest,
    ) -> AppResult<PreparedIndexerArtifact>;
}

/// An eligible grab destination, ordered by the effective routing policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerGrabClient {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub mapped: bool,
}

/// None keeps effective routing; an empty category explicitly selects client default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerGrabSelection {
    pub client_id: String,
    pub category: Option<String>,
}

impl IndexerGrabSelection {
    pub fn validate(&self) -> AppResult<()> {
        if self.client_id.trim().is_empty() {
            return Err(AppError::validation_refused(
                crate::PortReason::SelectDownloadClient,
                "select a download client",
            ));
        }
        if self
            .category
            .as_ref()
            .is_some_and(|category| category.len() > 255 || category.chars().any(char::is_control))
        {
            return Err(AppError::validation_refused(
                crate::PortReason::CategoryOutOfRange,
                "category must be at most 255 bytes without control characters",
            ));
        }
        Ok(())
    }
}

/// The folders download clients write their finished downloads under, as read
/// during one pass over completed downloads. Each client is asked once in the
/// pass, however many downloads it finished and whether or not it answers.
#[derive(Debug, Default)]
pub struct ClientOutputFolders {
    by_client: Mutex<HashMap<String, ClientOutputFoldersCell>>,
}

type ClientOutputFoldersCell = Arc<tokio::sync::OnceCell<Option<Arc<[String]>>>>;

impl ClientOutputFolders {
    /// The folders of `client_id`, from `read` the first time they are asked
    /// for. `None` when the client did not say.
    pub async fn of_client<F>(
        &self,
        client_id: &str,
        read: impl FnOnce() -> F + Send,
    ) -> Option<Arc<[String]>>
    where
        F: Future<Output = Option<Arc<[String]>>> + Send,
    {
        let cell = {
            let mut by_client = self
                .by_client
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            Arc::clone(by_client.entry(client_id.to_string()).or_default())
        };
        cell.get_or_init(read).await.clone()
    }
}

#[async_trait]
pub trait DownloadClient: Send + Sync {
    async fn indexer_grab_clients(
        &self,
        _title: &Title,
        _indexer_id: Option<&str>,
        _source_kind: DownloadSourceKind,
    ) -> AppResult<Vec<IndexerGrabClient>> {
        Err(AppError::validation_refused(
            crate::PortReason::ClientRoutingDiscoveryUnsupported,
            "client routing discovery is unsupported",
        ))
    }

    /// None explicitly denotes unsupported discovery; an empty list is supported.
    async fn discover_categories(&self, _client_id: &str) -> AppResult<Option<Vec<String>>> {
        Ok(None)
    }

    /// Whether this adapter can delete payloads through its native API.
    fn supports_native_data_removal(&self) -> bool {
        false
    }

    /// Why a client that takes torrents by type cannot take one now (a
    /// Weaver older than torrents need), as a coded refusal. The router
    /// skips such a client for torrent grabs and offers it for NZBs as
    /// before. `None`, the default, is a client whose type says it all.
    async fn torrent_refusal(&self) -> Option<AppError> {
        None
    }

    /// An absence verdict requires an adapter that can prove a complete read.
    /// The conservative default can discover retained items but never turns
    /// an unsupported or truncated history into permission to replace them.
    async fn observe_download(
        &self,
        locator: &ClientJobLocator,
        history_offset: usize,
    ) -> AppResult<DownloadClientObservation> {
        let matches = |item: &DownloadQueueItem| {
            item.download_client_item_id == locator.item_id
                && (item.client_id.is_empty()
                    || locator.client_id.as_deref() == Some(item.client_id.as_str()))
        };
        if let Some(item) = self.list_queue().await?.into_iter().find(&matches) {
            return Ok(DownloadClientObservation::Present(Box::new(item)));
        }
        let page = self.list_history_page(history_offset, 100).await?;
        let count = page.len();
        if let Some(item) = page.into_iter().find(matches) {
            return Ok(DownloadClientObservation::Present(Box::new(item)));
        }
        Ok(DownloadClientObservation::Unknown {
            reason: "client history does not establish exact job absence".to_string(),
            next_history_offset: if count == 100 {
                history_offset.saturating_add(100)
            } else {
                0
            },
        })
    }

    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult>;

    /// Resolve the release's own file without submitting it anywhere (D17).
    ///
    /// The submit path deliberately leaves NZB URLs unfetched so the download
    /// client pulls them itself; handing the operator the raw file needs the
    /// host-side fetch instead. Only the router implements this — an individual
    /// client has no indexer provenance, proxy or plugin grab flow to resolve
    /// the URL with.
    async fn fetch_release_artifact(
        &self,
        _request: &IndexerArtifactResolutionRequest,
    ) -> AppResult<ResolvedDownloadArtifact> {
        Err(AppError::validation_refused(
            crate::PortReason::ArtifactDownloadUnsupported,
            "artifact download is not supported by this client",
        ))
    }

    async fn submit_to_download_queue(
        &self,
        title: &Title,
        source_hint: Option<String>,
        source_kind: Option<DownloadSourceKind>,
        source_title: Option<String>,
        source_password: Option<String>,
        category: Option<String>,
    ) -> AppResult<DownloadGrabResult> {
        let request = DownloadClientAddRequest::from_legacy(
            title,
            source_hint,
            source_kind,
            source_title,
            source_password,
            category,
        );
        self.submit_download(&request).await
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        Err(AppError::Repository(
            "download queue listing is not supported for this client".to_string(),
        ))
    }

    /// `list_queue` plus the set of clients that could not be read. Single
    /// clients answer for themselves; the aggregate router reports per client.
    async fn list_queue_with_read_report(&self) -> AppResult<DownloadClientListing> {
        self.list_queue()
            .await
            .map(DownloadClientListing::from_items)
    }

    async fn list_queue_with_feedback_scope(
        &self,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_queue().await
    }

    async fn list_queue_excluding_client_types(
        &self,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if !excluded_client_types.is_empty() {
            return Err(AppError::Repository(
                "download client type exclusion requires a router-backed download client"
                    .to_string(),
            ));
        }
        let mut items = self.list_queue().await?;
        items.retain(|item| {
            !excluded_client_types
                .iter()
                .any(|client_type| item.client_type.eq_ignore_ascii_case(client_type.trim()))
        });
        Ok(items)
    }

    async fn list_queue_for_title(&self, _title_id: &str) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_queue().await
    }

    async fn list_queue_for_title_with_feedback_scope(
        &self,
        title_id: &str,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_queue_for_title(title_id).await
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        Err(AppError::Repository(
            "download history listing is not supported for this client".to_string(),
        ))
    }

    /// `list_history` plus the set of clients that could not be read.
    async fn list_history_with_read_report(&self) -> AppResult<DownloadClientListing> {
        self.list_history()
            .await
            .map(DownloadClientListing::from_items)
    }

    async fn list_history_with_feedback_scope(
        &self,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_history().await
    }

    /// One page of the history, newest first. A client whose service can page
    /// its history overrides this; the default reads the whole history and
    /// keeps only the page, without holding the rest.
    async fn list_history_page(
        &self,
        offset: usize,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let mut items = self.list_history().await?;
        let start = offset.min(items.len());
        let end = start.saturating_add(limit).min(items.len());
        Ok(items.drain(start..end).collect())
    }

    async fn list_history_page_with_feedback_scope(
        &self,
        offset: usize,
        limit: usize,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_history_page(offset, limit).await
    }

    async fn list_recent_activity(&self, limit: usize) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_history_page(0, limit).await
    }

    async fn list_recent_activity_with_feedback_scope(
        &self,
        limit: usize,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_recent_activity(limit).await
    }

    /// Recent activity plus, when this client derives both projections from a
    /// single response, the completed-download rows of that same read.
    ///
    /// The default returns `None` for the completed rows, which leaves every
    /// caller exactly where it was: the recent-completed lookup asks the
    /// client separately. An adapter whose history response already carries
    /// everything both projections need (SABnzbd's `mode=history` page)
    /// overrides this so one tick is one request.
    async fn list_recent_activity_with_completed_with_feedback_scope(
        &self,
        limit: usize,
        scope: &DownloadClientFeedbackScope,
    ) -> AppResult<(Vec<DownloadQueueItem>, Option<Vec<CompletedDownload>>)> {
        Ok((
            self.list_recent_activity_with_feedback_scope(limit, scope)
                .await?,
            None,
        ))
    }

    async fn list_recent_activity_excluding_client_types(
        &self,
        limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<DownloadQueueItem>> {
        if !excluded_client_types.is_empty() {
            return Err(AppError::Repository(
                "download client type exclusion requires a router-backed download client"
                    .to_string(),
            ));
        }
        let mut items = self.list_recent_activity(limit).await?;
        items.retain(|item| {
            !excluded_client_types
                .iter()
                .any(|client_type| item.client_type.eq_ignore_ascii_case(client_type.trim()))
        });
        Ok(items)
    }

    /// Read queue and recent activity leniently, identifying clients whose
    /// complete snapshot is safe to use for absence reconciliation.
    ///
    /// Implementations without per-client feedback can retain tracking
    /// liveness through the default while conservatively authorizing no prune.
    async fn list_snapshot_outcome_excluding_client_types(
        &self,
        recent_activity_limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<DownloadClientSnapshotOutcome> {
        let queue = self
            .list_queue_excluding_client_types(excluded_client_types)
            .await;
        let activity = self
            .list_recent_activity_excluding_client_types(
                recent_activity_limit,
                excluded_client_types,
            )
            .await;

        match (queue, activity) {
            (Ok(mut queue_items), Ok(activity_items)) => {
                queue_items.extend(activity_items);
                Ok(DownloadClientSnapshotOutcome {
                    items: queue_items,
                    any_client_read_succeeded: true,
                    ..Default::default()
                })
            }
            (Ok(items), Err(_)) | (Err(_), Ok(items)) => Ok(DownloadClientSnapshotOutcome {
                items,
                any_client_read_succeeded: true,
                ..Default::default()
            }),
            (Err(error), Err(_)) => Err(error),
        }
    }

    async fn list_recent_activity_for_title(
        &self,
        _title_id: &str,
        limit: usize,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_recent_activity(limit).await
    }

    async fn list_recent_activity_for_title_with_feedback_scope(
        &self,
        title_id: &str,
        limit: usize,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.list_recent_activity_for_title(title_id, limit).await
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        Err(AppError::Repository(
            "completed download listing is not supported for this client".to_string(),
        ))
    }

    async fn list_completed_downloads_with_feedback_scope(
        &self,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<CompletedDownload>> {
        self.list_completed_downloads().await
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<CompletedDownload>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let mut items = self.list_completed_downloads().await?;
        items.sort_by_key(|item| std::cmp::Reverse(item.completed_at));
        items.truncate(limit);
        Ok(items)
    }

    async fn list_recent_completed_downloads_with_feedback_scope(
        &self,
        limit: usize,
        _scope: &DownloadClientFeedbackScope,
    ) -> AppResult<Vec<CompletedDownload>> {
        self.list_recent_completed_downloads(limit).await
    }

    async fn list_recent_completed_downloads_for_client_scope(
        &self,
        limit: usize,
        client_ids: &[String],
        client_types: &[String],
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<CompletedDownload>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let mut items = self.list_recent_completed_downloads(limit).await?;
        items.retain(|item| {
            completed_download_matches_client_scope(
                item,
                client_ids,
                client_types,
                excluded_client_types,
            )
        });
        Ok(items)
    }

    async fn list_recent_completed_downloads_excluding_client_types(
        &self,
        limit: usize,
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<CompletedDownload>> {
        self.list_recent_completed_downloads_for_client_scope(
            limit,
            &[],
            &[],
            excluded_client_types,
        )
        .await
    }

    /// Cleanup-only lookup. Failed jobs must not enter completed-download discovery.
    async fn get_cleanup_payload_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<DownloadCleanupPayload>> {
        Ok(self
            .get_completed_download_for_source(client_id, client_type, download_client_item_id)
            .await?
            .map(|download| DownloadCleanupPayload {
                download,
                native_delete_paths: Vec::new(),
            }))
    }

    /// The names a completed download's renamed files were posted with, for a
    /// client that records them. Empty for every other client.
    async fn posted_file_names_for_source(
        &self,
        _client_id: &str,
        _client_type: &str,
        _download_client_item_id: &str,
    ) -> AppResult<Vec<scryer_domain::PostedFileName>> {
        Ok(Vec::new())
    }

    /// Whether [`Self::get_client_status`] is this client's own read, so its
    /// failure means the client did not answer, not that it has no status.
    fn reads_client_status(&self) -> bool {
        false
    }

    /// Which files under `completed.dest_dir` are the download's, asked when
    /// its path on this host is settled and before anything there is read.
    /// Only a client that can write several downloads into one folder has
    /// more to say than the row it reported. `folders` is what the clients
    /// said of their own folders earlier in the same pass.
    async fn completed_download_content(
        &self,
        completed: &CompletedDownload,
        _folders: &ClientOutputFolders,
    ) -> AppResult<scryer_domain::DownloadContent> {
        Ok(completed.content.clone())
    }

    /// Fetch a single completed download by its client-scoped source
    /// reference.
    ///
    /// The default scans the bounded recent window, so an item that has aged
    /// out of that window is not found. Clients whose backend supports a
    /// direct per-item history lookup should override this — callers rely on
    /// it to recover long-stuck items past the recent listing.
    async fn get_completed_download_for_source(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<CompletedDownload>> {
        let reference = download_client_item_id.trim();
        if reference.is_empty() {
            return Ok(None);
        }

        let client_ids = Some(client_id.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .into_iter()
            .collect::<Vec<_>>();
        let client_types = Some(client_type.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .into_iter()
            .collect::<Vec<_>>();
        let items = self
            .list_recent_completed_downloads_for_client_scope(
                crate::DOWNLOAD_QUEUE_RECENT_COMPLETED_LIMIT,
                &client_ids,
                &client_types,
                &[],
            )
            .await?;
        Ok(items
            .into_iter()
            .find(|item| item.download_client_item_id == reference))
    }

    async fn pause_queue_item(&self, _id: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "pause is not supported for this download client".to_string(),
        ))
    }

    async fn pause_queue_item_for_client(&self, _client_id: &str, id: &str) -> AppResult<()> {
        self.pause_queue_item(id).await
    }

    async fn resume_queue_item(&self, _id: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "resume is not supported for this download client".to_string(),
        ))
    }

    async fn resume_queue_item_for_client(&self, _client_id: &str, id: &str) -> AppResult<()> {
        self.resume_queue_item(id).await
    }

    /// Retry an existing failed job once. An uncertain result must be reconciled,
    /// never replayed automatically or replaced with a fresh submission.
    async fn retry_failed_job(
        &self,
        _id: &str,
        _password: &str,
    ) -> AppResult<crate::DownloadClientRetryOutcome> {
        Ok(crate::DownloadClientRetryOutcome::Refused)
    }

    async fn retry_failed_job_for_client(
        &self,
        _client_id: &str,
        id: &str,
        password: &str,
    ) -> AppResult<crate::DownloadClientRetryOutcome> {
        self.retry_failed_job(id, password).await
    }

    /// Remove one item from the client.
    ///
    /// `remove_data` asks the client to delete the payload it downloaded along
    /// with the entry — Sonarr's `RemoveItem(item, deleteData: true)`, which it
    /// uses for both post-import and failed-download cleanup. Callers own the
    /// policy: the terminal-cleanup executor asks for it only where the data is
    /// Scryer's to reclaim (see
    /// `import::workflow::results::reconcile_terminal_download_cleanup`), and
    /// everything else passes `false`. A client that has no way to keep the
    /// data, or no way to delete it, honors what it can and documents the rest.
    async fn delete_queue_item(
        &self,
        _id: &str,
        _is_history: bool,
        _remove_data: bool,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "delete is not supported for this download client".to_string(),
        ))
    }

    async fn delete_queue_item_for_client_id(
        &self,
        _client_id: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        self.delete_queue_item(id, is_history, remove_data).await
    }

    async fn delete_queue_item_for_client(
        &self,
        client_type: &str,
        id: &str,
        is_history: bool,
        remove_data: bool,
    ) -> AppResult<()> {
        let _ = client_type;
        self.delete_queue_item(id, is_history, remove_data).await
    }

    async fn mark_imported(&self, _request: &DownloadClientMarkImportedRequest) -> AppResult<()> {
        Err(AppError::Repository(
            "mark_imported is not supported for this download client".to_string(),
        ))
    }

    async fn mark_imported_non_destructive(
        &self,
        _request: &DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn mark_imported_non_destructive_for_client_id(
        &self,
        _client_id: &str,
        request: &DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        self.mark_imported_non_destructive(request).await
    }

    async fn get_client_status(&self) -> AppResult<crate::contracts::DownloadClientStatus> {
        Err(AppError::Repository(
            "client status is not supported for this download client".to_string(),
        ))
    }

    async fn get_client_status_for_client_id(
        &self,
        _client_id: &str,
    ) -> AppResult<crate::contracts::DownloadClientStatus> {
        self.get_client_status().await
    }

    async fn test_connection(&self) -> AppResult<String> {
        Err(AppError::Repository(
            "test connection is not supported for this download client".to_string(),
        ))
    }
}

#[async_trait]
pub trait SubtitleDownloadRepository: Send + Sync {
    async fn list_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_domain::SubtitleDownload>>;
    async fn get(&self, id: &str) -> AppResult<Option<scryer_domain::SubtitleDownload>>;
    async fn list_for_media_file(
        &self,
        media_file_id: &str,
    ) -> AppResult<Vec<scryer_domain::SubtitleDownload>>;
    async fn list_probe_cache_for_media_file(
        &self,
        media_file_id: &str,
    ) -> AppResult<Vec<crate::subtitles::ExternalSubtitleProbeCacheEntry>>;
    async fn list_blocklist_for_media_file(
        &self,
        media_file_id: &str,
    ) -> AppResult<Vec<scryer_domain::SubtitleBlocklistEntry>>;
    /// The blocklist entries of these media files. SQL stores read them
    /// together; the default reads each file's.
    async fn list_blocklist_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::SubtitleBlocklistEntry>> {
        let mut entries = Vec::new();
        for media_file_id in media_file_ids {
            entries.extend(self.list_blocklist_for_media_file(media_file_id).await?);
        }
        Ok(entries)
    }
    async fn insert(&self, download: &scryer_domain::SubtitleDownload) -> AppResult<()>;
    /// Record `download` in place of `replaced_id`, whose file an upgrade
    /// has just replaced, and stop watching the replaced one for upgrades.
    /// SQL stores do this in one transaction; the default writes in turn.
    async fn replace_upgraded(
        &self,
        download: &scryer_domain::SubtitleDownload,
        replaced_id: &str,
    ) -> AppResult<()> {
        self.insert(download).await?;
        self.delete(replaced_id).await?;
        Ok(())
    }
    async fn upsert_probe_cache_entry(
        &self,
        entry: &crate::subtitles::ExternalSubtitleProbeCacheEntry,
    ) -> AppResult<()>;
    async fn set_synced(&self, id: &str, synced: bool) -> AppResult<()>;
    /// Record that an operator re-timed subtitle `id` in place: set its
    /// synced flag when `synced` is given, mark a downloaded subtitle
    /// [`scryer_domain::ExternalSubtitleSourceKind::Adjusted`] so no later
    /// download or upgrade overwrites it, and stop watching it for upgrades,
    /// since the file no longer holds what Scryer downloaded. A discovered
    /// subtitle stays discovered. SQL stores do this in one transaction; the
    /// default sets the flag only.
    async fn record_adjusted(&self, id: &str, synced: Option<bool>) -> AppResult<()> {
        if let Some(synced) = synced {
            self.set_synced(id, synced).await?;
        }
        Ok(())
    }
    async fn delete(&self, id: &str) -> AppResult<Option<scryer_domain::SubtitleDownload>>;
    async fn delete_probe_cache_entry(&self, media_file_id: &str, file_path: &str)
    -> AppResult<()>;
    async fn is_blocklisted(
        &self,
        media_file_id: &str,
        provider: &str,
        provider_file_id: &str,
    ) -> AppResult<bool>;
    async fn blocklist(
        &self,
        media_file_id: &str,
        provider: &str,
        provider_file_id: &str,
        language: &str,
        reason: Option<&str>,
    ) -> AppResult<()>;
    /// The "nothing found" backoff rows of these media files.
    async fn list_search_backoffs_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<crate::subtitles::SubtitleSearchBackoff>>;
    /// Write `upserts` and remove `cleared` (languages of `media_file_id`) in
    /// one transaction.
    async fn apply_search_backoffs(
        &self,
        media_file_id: &str,
        upserts: &[crate::subtitles::SubtitleSearchBackoff],
        cleared: &[crate::subtitles::SubtitleSearchBackoffKey],
    ) -> AppResult<()>;
    /// The subtitles recorded for these media files. SQL stores read them
    /// together; the default reads each file's.
    async fn list_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::SubtitleDownload>> {
        let mut downloads = Vec::new();
        for media_file_id in media_file_ids {
            downloads.extend(self.list_for_media_file(media_file_id).await?);
        }
        Ok(downloads)
    }
    /// The subtitles recorded at these paths, for any media file. SQL stores
    /// read them by path; the default reads `title_id`'s, where the paths of
    /// a title's own folder are recorded.
    async fn list_for_file_paths(
        &self,
        title_id: &str,
        file_paths: &[String],
    ) -> AppResult<Vec<scryer_domain::SubtitleDownload>> {
        if file_paths.is_empty() {
            return Ok(Vec::new());
        }
        let wanted = file_paths.iter().collect::<std::collections::HashSet<_>>();
        Ok(self
            .list_for_title(title_id)
            .await?
            .into_iter()
            .filter(|download| wanted.contains(&download.file_path))
            .collect())
    }
}

/// Subtitle language profiles, which profile each library and title uses,
/// and the stored list of media files still missing a wanted subtitle.
#[async_trait]
pub trait SubtitleWantedRepository: Send + Sync {
    /// Every profile, the default first, then by name. Only for the pass that
    /// works out every title's profile; a request reads a page.
    async fn list_subtitle_profiles(
        &self,
    ) -> AppResult<Vec<crate::subtitles::profiles::SubtitleLanguageProfile>>;
    /// One page of the profiles, the default first, then by name.
    async fn list_subtitle_profiles_page(
        &self,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<crate::subtitles::profiles::SubtitleLanguageProfile>>;
    /// How many profiles there are, the default included.
    async fn count_subtitle_profiles(&self) -> AppResult<i64>;
    /// One profile, when it exists.
    async fn get_subtitle_profile(
        &self,
        profile_id: &str,
    ) -> AppResult<Option<crate::subtitles::profiles::SubtitleLanguageProfile>>;
    /// Insert or replace one profile.
    async fn save_subtitle_profile(
        &self,
        profile: &crate::subtitles::profiles::SubtitleLanguageProfile,
    ) -> AppResult<()>;
    /// Delete a profile no library or title uses. Returns whether it existed.
    async fn delete_subtitle_profile(&self, profile_id: &str) -> AppResult<bool>;
    /// The first title in id order that names this profile.
    async fn first_title_of_subtitle_profile(&self, profile_id: &str) -> AppResult<Option<String>>;
    /// `(library_id, profile_id)` for every library that names a profile.
    async fn list_library_subtitle_profiles(&self) -> AppResult<Vec<(String, String)>>;
    /// `(library_id, profile_id)` for the libraries that name one of these
    /// profiles, in library id order.
    async fn list_libraries_of_subtitle_profiles(
        &self,
        profile_ids: &[String],
    ) -> AppResult<Vec<(String, String)>>;
    /// Every library that names a profile, with that profile's name, in
    /// library id order.
    async fn list_named_library_subtitle_profiles(
        &self,
    ) -> AppResult<Vec<crate::subtitles::profiles::LibrarySubtitleProfile>>;
    /// Name a profile for a library, or `None` to use the default.
    async fn set_library_subtitle_profile(
        &self,
        library_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<()>;
    /// `(title_id, profile_id)` for those of these titles that name a profile.
    async fn list_title_subtitle_profiles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<(String, String)>>;
    /// Name a profile for a title, or `None` to use its library's.
    async fn set_title_subtitle_profile(
        &self,
        title_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<()>;
    /// The stored missing rows of these titles' files.
    async fn list_subtitle_missing_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<crate::subtitles::missing::SubtitleMissingRow>>;
    /// Title ids that have stored missing rows, in id order, after `after`,
    /// at most `limit`.
    async fn list_subtitle_missing_title_ids_after(
        &self,
        after: &str,
        limit: usize,
    ) -> AppResult<Vec<String>>;
    /// Write `upserts` and remove the rows of `removed` media files in one
    /// transaction. Nothing is written when both are empty.
    async fn apply_subtitle_missing_changes(
        &self,
        upserts: &[crate::subtitles::missing::SubtitleMissingRow],
        removed: &[String],
    ) -> AppResult<()>;
    /// Monitored rows of `facet` due at `now`, by due time then media file
    /// id, after `after`, at most `limit`.
    async fn list_due_subtitle_missing(
        &self,
        facet: &str,
        now: DateTime<Utc>,
        after: Option<&crate::subtitles::missing::SubtitleMissingCursor>,
        limit: usize,
    ) -> AppResult<Vec<crate::subtitles::missing::SubtitleMissingRow>>;
    /// Monitored rows of `library_ids` that `ocr` keeps, in library,
    /// title, season and episode order, after `after`, at most `limit`, each with its title's
    /// name and its file's path.
    async fn list_subtitle_missing_page(
        &self,
        library_ids: &[String],
        ocr: crate::subtitles::missing::SubtitleMissingOcrFilter,
        after: Option<&crate::subtitles::missing::SubtitleMissingPageCursor>,
        limit: usize,
    ) -> AppResult<Vec<crate::subtitles::missing::SubtitleMissingPageRow>>;
    /// The stored rows of these media files.
    async fn list_subtitle_missing_for_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<crate::subtitles::missing::SubtitleMissingRow>>;
    /// How many monitored rows that `ocr` keeps `library_ids` hold.
    async fn count_subtitle_missing(
        &self,
        library_ids: &[String],
        ocr: crate::subtitles::missing::SubtitleMissingOcrFilter,
    ) -> AppResult<i64>;
    /// Move one row's due time, when the row exists.
    async fn set_subtitle_missing_due_at(
        &self,
        media_file_id: &str,
        due_at: DateTime<Utc>,
    ) -> AppResult<()>;
    /// Monitored rows in `state`, in media file order, after `after`, at
    /// most `limit`, leaving out the facets in `skip_facets`.
    async fn list_subtitle_missing_by_ocr_state(
        &self,
        state: crate::subtitles::missing::SubtitleOcrState,
        skip_facets: &[String],
        after: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<crate::subtitles::missing::SubtitleMissingRow>>;
    /// How many monitored rows are in `state`.
    async fn count_subtitle_missing_by_ocr_state(
        &self,
        state: crate::subtitles::missing::SubtitleOcrState,
    ) -> AppResult<i64>;
    /// Set one row's OCR state and failure reason, writing only when they
    /// differ from the stored ones.
    async fn set_subtitle_missing_ocr_state(
        &self,
        media_file_id: &str,
        state: Option<crate::subtitles::missing::SubtitleOcrState>,
        failure_reason: Option<&str>,
    ) -> AppResult<()>;
    /// Ask for these titles' rows to be worked out again. `version` orders
    /// marks: a later mark replaces an earlier one.
    async fn mark_subtitle_missing_titles(
        &self,
        title_ids: &[String],
        version: i64,
    ) -> AppResult<()>;
    /// Up to `limit` marked titles with their mark versions.
    async fn list_marked_subtitle_missing_titles(
        &self,
        limit: usize,
    ) -> AppResult<Vec<(String, i64)>>;
    /// Remove these marks, each only while it still has the version read.
    async fn clear_subtitle_missing_marks(&self, marks: &[(String, i64)]) -> AppResult<()>;
    /// Ask for every title's rows, or one library's, to be worked out again,
    /// from the start.
    async fn request_subtitle_missing_rebuild(
        &self,
        library_id: Option<&str>,
        version: i64,
    ) -> AppResult<()>;
    /// The rebuilds asked for and not finished.
    async fn list_subtitle_missing_rebuilds(
        &self,
    ) -> AppResult<Vec<crate::subtitles::missing::SubtitleMissingRebuild>>;
    /// Record a rebuild's progress, or its end with `None`, while it still
    /// has the version read.
    async fn advance_subtitle_missing_rebuild(
        &self,
        rebuild: &crate::subtitles::missing::SubtitleMissingRebuild,
        after_title_id: Option<&str>,
    ) -> AppResult<()>;
    /// Insert or replace the upgrade row of one subtitle download.
    async fn save_subtitle_upgrade(
        &self,
        row: &crate::subtitles::upgrade::SubtitleUpgradeRow,
    ) -> AppResult<()>;
    /// Up to `limit` upgrade rows due at `now`, in due order. SQL stores
    /// leave out titles of `skip_facets`, so their rows never fill the page; a
    /// store that keeps no facets may return them.
    async fn list_due_subtitle_upgrades(
        &self,
        now: DateTime<Utc>,
        skip_facets: &[MediaFacet],
        limit: usize,
    ) -> AppResult<Vec<crate::subtitles::upgrade::SubtitleUpgradeRow>>;
    /// Move these rows to `due_at` and count one more attempt for each.
    async fn reschedule_subtitle_upgrades(
        &self,
        subtitle_download_ids: &[String],
        due_at: DateTime<Utc>,
    ) -> AppResult<()>;
    /// Remove these downloads' upgrade rows.
    async fn delete_subtitle_upgrades(&self, subtitle_download_ids: &[String]) -> AppResult<()>;
    /// Remove every upgrade row: upgrades were turned off.
    async fn clear_subtitle_upgrades(&self) -> AppResult<()>;
}

// ── Lifecycle safety probes ─────────────────────────────────────────────
//
// Read-only observation ports the lifecycle action executor consults before
// it touches media. Nothing below writes, schedules, or executes anything.

/// What one media-server connection reported when it was asked for its live
/// playback sessions.
///
/// `Unreachable` is a first-class answer rather than an error: one server that
/// is down, mis-credentialed, or returning garbage must not erase what the
/// other connections truthfully reported. The fold in
/// [`crate::lifecycle_rules::safety`] is what turns an `Unreachable` into a
/// fail-closed hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaybackProbeStatus {
    /// The server answered and these sessions are playing right now, one
    /// entry per session. Never empty: a server playing nothing is `Idle`.
    Playing(Vec<PlayingMedia>),
    /// The server answered and nothing is playing.
    Idle,
    /// The server could not be asked, or its answer could not be read. Carries
    /// a terse, log-safe reason (never the credential).
    Unreachable(String),
}

impl PlaybackProbeStatus {
    /// How many sessions the server reported playing.
    pub fn playing_sessions(&self) -> usize {
        match self {
            Self::Playing(sessions) => sessions.len(),
            Self::Idle | Self::Unreachable(_) => 0,
        }
    }
}

/// What one live session is playing, as the server reported it.
///
/// Nothing here is a Scryer identity: the lifecycle safety check attributes a
/// session to a title with the same mapping the watch-signal sync uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlayingMedia {
    /// A movie or an episode, normalized exactly as a watch-signal item is:
    /// the provider's item id, its external ids, the series' provider item
    /// id and the season and episode numbers of an episode, and its file
    /// paths. Play-state fields carry nothing. `account_id` is the server
    /// account playing it, in the id the connection's verified accounts use,
    /// or `None` when the server names none.
    Video {
        item: ProviderPlayedItem,
        account_id: Option<String>,
    },
    /// Music or another audio item. Scryer manages no audio, so a session
    /// playing one is not playing any Scryer title.
    Audio,
    /// Anything else (an unidentified video, a trailer, live TV), or an item
    /// the server reported in a shape that could not be read. It can still be
    /// placed through the provider's mapping or a file path, and holds as
    /// unattributed otherwise.
    Other {
        provider_item_id: Option<String>,
        name: Option<String>,
        file_paths: Vec<String>,
    },
}

impl PlayingMedia {
    /// A video session with no account named.
    pub fn video(item: ProviderPlayedItem) -> Self {
        Self::Video {
            item,
            account_id: None,
        }
    }

    /// A video session played by `account_id`.
    pub fn video_by(item: ProviderPlayedItem, account_id: Option<String>) -> Self {
        Self::Video { item, account_id }
    }
}

/// One enabled media-server connection's contribution to a playback snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionPlaybackActivity {
    pub connection_id: String,
    pub provider: scryer_domain::MediaServerProvider,
    /// The connection's path mappings (Scryer path to server path), so a
    /// session's file can be read back in Scryer's spelling.
    pub path_mappings: Vec<scryer_domain::MediaServerPathMapping>,
    pub status: PlaybackProbeStatus,
}

/// Live playback across every enabled media-server connection, as of one
/// instant. An empty `connections` list means Scryer has no enabled connection
/// to ask — not that playback was ruled out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaybackActivitySnapshot {
    pub connections: Vec<ConnectionPlaybackActivity>,
    pub observed_at: DateTime<Utc>,
}

impl PlaybackActivitySnapshot {
    /// A snapshot with no connections observed at `observed_at`.
    pub fn empty(observed_at: DateTime<Utc>) -> Self {
        Self {
            connections: Vec::new(),
            observed_at,
        }
    }
}

/// Observes live playback across every enabled media-server connection.
///
/// Implemented once in infrastructure; the implementation fans out internally
/// over the configured connections so callers never learn how many servers
/// exist or how each provider is queried. The probe never fails as a whole for
/// a per-connection problem — that becomes
/// [`PlaybackProbeStatus::Unreachable`]. An `Err` means the connection list
/// itself could not be read.
#[async_trait]
pub trait MediaServerPlaybackProbe: Send + Sync {
    async fn active_playback(&self) -> AppResult<PlaybackActivitySnapshot>;
}

// ── Media-server watch signals ──────────────────────────────────────────────

/// One played item exactly as a provider reported it, before any Scryer
/// identity is attached.
///
/// This is the provider-neutral shape every adapter normalizes into, whatever
/// the provider. It carries the provider's own ids and the
/// external ids needed to map the item, and nothing else — no Scryer title id,
/// because the adapter has no business resolving one, and no credential.
///
/// `external_ids` is keyed by lowercase source name (`tmdb`, `tvdb`, `imdb`)
/// so mapping never has to know a provider's capitalization. For an episode,
/// `series_external_ids` carries the *series'* ids: episode-level provider ids
/// are unreliable across providers, so the series plus season/episode numbers
/// is the join that actually holds.
///
/// `file_paths` are where the server keeps the item's files, in the server's
/// own spelling. They only decide whether an unmatched item could still be a
/// Scryer title; they are never stored and never logged, which is why `Debug`
/// shows only how many there are.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ProviderPlayedItem {
    pub provider_item_id: String,
    pub kind: scryer_domain::MediaServerSignalKind,
    pub name: Option<String>,
    pub external_ids: std::collections::BTreeMap<String, String>,
    /// Series-scoped ids for an episode or a season. Empty for a movie or a
    /// series, which carry their own in `external_ids`.
    pub series_external_ids: std::collections::BTreeMap<String, String>,
    pub series_provider_item_id: Option<String>,
    pub season_number: Option<i64>,
    pub episode_number: Option<i64>,
    pub played: bool,
    pub play_count: i64,
    pub last_played_at: Option<DateTime<Utc>>,
    /// Marked as a favourite by this person. Plex has no favourite, so its
    /// adapter always reports `false`.
    pub is_favorite: bool,
    /// The item's file paths on the server, when the server reports them.
    pub file_paths: Vec<String>,
}

impl std::fmt::Debug for ProviderPlayedItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderPlayedItem")
            .field("provider_item_id", &self.provider_item_id)
            .field("kind", &self.kind)
            .field("name", &self.name)
            .field("external_ids", &self.external_ids)
            .field("series_external_ids", &self.series_external_ids)
            .field("series_provider_item_id", &self.series_provider_item_id)
            .field("season_number", &self.season_number)
            .field("episode_number", &self.episode_number)
            .field("played", &self.played)
            .field("play_count", &self.play_count)
            .field("last_played_at", &self.last_played_at)
            .field("is_favorite", &self.is_favorite)
            .field("file_paths", &self.file_paths.len())
            .finish()
    }
}

/// Why a watch-history read did not produce a complete answer.
///
/// `reason` is what
/// callers decide on; `message` is the credential-free sentence stored beside
/// it for people.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct SignalReadFailure {
    pub reason: crate::media_server_signals::reasons::WatchSyncReason,
    pub message: String,
}

impl SignalReadFailure {
    pub fn new(
        reason: crate::media_server_signals::reasons::WatchSyncReason,
        message: impl Into<String>,
    ) -> Self {
        Self {
            reason,
            message: message.into(),
        }
    }
}

/// The verified link a sweep read one participant's signals through.
///
/// Stored beside that participant's signal rows, in the same write, so the
/// watch gate can tell a link a sweep actually read from one that was made
/// after the sweep listed its participants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignalRosterLink {
    /// The linked account's id ([`scryer_domain::UserExternalAccount::id`]).
    pub link_id: String,
    pub scryer_user_id: String,
    /// The link's `verified_at` as the sweep saw it. Recorded for diagnosis;
    /// membership is decided by the link and the identity it reads, because a
    /// login refreshes this without changing whose plays are read.
    pub link_verified_at: Option<DateTime<Utc>>,
    /// When the sweep that read the link started.
    pub sweep_started_at: DateTime<Utc>,
}

/// One link a sweep read, as the watch gate reads it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignalRosterEntry {
    pub connection_id: String,
    pub external_user_id: String,
    pub link: SignalRosterLink,
}

/// Opens one media-server connection for a watch-history sweep.
///
/// Implemented once in infrastructure and dispatched on
/// [`scryer_domain::MediaServerConnection::provider`]. Opening does whatever
/// is needed once per connection per sweep (resolving which server to talk
/// to, which account owns it); the reader it returns then reads each
/// participant. An `Err` from `open` is the connection's failure: no
/// participant can be read.
#[async_trait]
pub trait MediaServerSignalSource: Send + Sync {
    async fn open(
        &self,
        connection: &scryer_domain::MediaServerConnection,
    ) -> Result<Box<dyn MediaServerSignalReader>, SignalReadFailure>;
}

/// Reads one participant's played items from an opened connection.
///
/// The implementation owns paging, truncation, and every provider-specific
/// quirk; callers see only normalized items. An `Err` is this participant's
/// failure alone. The sync job records it against the connection and moves to
/// the next participant; it never aborts the sweep, because one unreadable
/// account must not blank every other person's watch history.
#[async_trait]
pub trait MediaServerSignalReader: Send + Sync {
    async fn fetch_played_items(
        &self,
        external_user_id: &str,
    ) -> Result<Vec<ProviderPlayedItem>, SignalReadFailure>;

    /// Every item the person marked as a favourite, played or not: movies,
    /// series, seasons and episodes. `Ok(None)` is a server with no
    /// favourites at all (Plex), which is not the same answer as an empty
    /// list. An `Err` is this participant's failure, exactly as for
    /// [`Self::fetch_played_items`]: their stored rows stay as they are.
    async fn fetch_favorite_items(
        &self,
        _external_user_id: &str,
    ) -> Result<Option<Vec<ProviderPlayedItem>>, SignalReadFailure> {
        Ok(None)
    }

    /// Items' played state as the server reports it now, read just before an
    /// action that a watch fact allowed. Nothing is stored from it.
    ///
    /// The answer is keyed by provider item id and must carry every item
    /// asked for; the caller treats a missing item as a re-check that could
    /// not be made. `participants` names the accounts whose own state is
    /// wanted, and each item's answer must carry every one of them.
    /// Implementations read items in batches where the provider allows it,
    /// and bound how many requests are in flight where it does not.
    ///
    /// An account the server refuses for one item (404 or 403: the user was
    /// removed, or the item sits in a library hidden from them) has no plays
    /// of it, so it reads as unplayed. An `Err` is a re-check that could not
    /// be made: a transport failure, a 5xx, a refusal of the connection's own
    /// credential, or an item the server no longer knows.
    async fn recheck_items(
        &self,
        _provider_item_ids: &[String],
        _participants: &[String],
    ) -> Result<std::collections::BTreeMap<String, ProviderItemRecheck>, SignalReadFailure> {
        Err(SignalReadFailure::new(
            crate::media_server_signals::reasons::WatchSyncReason::SourceUnavailable,
            "this media server cannot re-check an item",
        ))
    }

    /// Which of `participants` have each item as a favourite now, read just
    /// before an action that a favourite fact allowed. Nothing is stored
    /// from it. Used for the series and season items
    /// [`ProviderItemRecheck::parent_item_ids`] names, which the item read
    /// itself does not return.
    ///
    /// The answer is keyed by provider item id, holding the participants
    /// that have it as a favourite; an item nobody has as one may be left
    /// out. A participant the server refuses (404 or 403) or who cannot see
    /// an item has no favourite of it. An `Err` is a re-check that could not
    /// be made.
    async fn recheck_favorites(
        &self,
        _provider_item_ids: &[String],
        _participants: &[String],
    ) -> Result<std::collections::BTreeMap<String, Vec<String>>, SignalReadFailure> {
        Err(SignalReadFailure::new(
            crate::media_server_signals::reasons::WatchSyncReason::SourceUnavailable,
            "this media server cannot re-check a favourite",
        ))
    }

    /// Every play the server records for any of its accounts, linked to a
    /// Scryer user or not, folded to one entry per account and item.
    ///
    /// This is the audience read behind the anonymous "anyone watched it"
    /// facts. It reads with the connection's own credential, so it sees
    /// accounts nobody linked. An `Err` is the whole read's failure: a partial
    /// audience would make "nobody watched this" a guess.
    async fn fetch_audience_plays(&self) -> Result<Vec<ProviderAudiencePlay>, SignalReadFailure> {
        Err(SignalReadFailure::new(
            crate::media_server_signals::reasons::WatchSyncReason::SourceUnavailable,
            "this media server cannot list plays for every account",
        ))
    }

    /// Every account's favourites, linked to a Scryer user or not: movies,
    /// series, seasons and episodes, read with the connection's own
    /// credential for every account it can list.
    ///
    /// The outer `Err` is the account list's failure: no account was read.
    /// Each account's own read succeeds or fails on its own, so one
    /// unreadable account leaves every other account's answer standing.
    async fn fetch_audience_favorites(
        &self,
    ) -> Result<Vec<ProviderAccountFavorites>, SignalReadFailure> {
        Err(SignalReadFailure::new(
            crate::media_server_signals::reasons::WatchSyncReason::SourceUnavailable,
            "this media server cannot list favourites for every account",
        ))
    }
}

/// One account's favourites, from the audience favourites read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderAccountFavorites {
    pub external_account_id: String,
    pub favorites: Result<Vec<ProviderPlayedItem>, SignalReadFailure>,
}

/// One stored favourite: an account's favourite item, placed on Scryer media
/// where mapping succeeded. A series or season favourite carries its title
/// and no episode; a season one also the provider's season number. An
/// episode favourite carries the Scryer episode when it resolved, and the
/// title alone when only its series did.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AudienceFavorite {
    pub connection_id: String,
    pub external_account_id: String,
    pub provider_item_id: String,
    pub kind: scryer_domain::MediaServerSignalKind,
    pub scryer_title_id: Option<String>,
    pub scryer_episode_id: Option<String>,
    pub season_number: Option<i64>,
}

/// What one sweep learned of one account's favourites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudienceFavoriteAccountRead {
    /// The account's favourites were read in full. `unplaced` is the reason
    /// code when one of them could not be placed on Scryer media and nothing
    /// proves it is outside the libraries: the rows are stored, and the
    /// account's favourites are not counted as known until a read places
    /// them all.
    Read {
        favorites: Vec<AudienceFavorite>,
        unplaced: Option<String>,
    },
    /// The account's read failed, for this reason code. Its stored rows are
    /// kept, and its favourites are not known until a read succeeds.
    Failed { reason: String },
}

/// One account's favourites as the sweep read them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudienceFavoriteAccount {
    pub external_account_id: String,
    pub read: AudienceFavoriteAccountRead,
}

/// The stored state of one account's favourites read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudienceFavoriteRead {
    pub connection_id: String,
    pub external_account_id: String,
    /// The sweep that last listed the account.
    pub sweep_started_at: DateTime<Utc>,
    /// When the account's favourites were last read in full and every one
    /// placed. `None` while the last read failed, left one unplaced, or the
    /// account list itself could not be read.
    pub read_at: Option<DateTime<Utc>>,
    /// Why the last read did not count, as a reason code.
    pub failure_reason: Option<String>,
}

/// One account's play of one item, from the audience read.
///
/// `external_account_id` is the server's own account id. It is stored only to
/// key the row; nothing reports it, because the facts it feeds name nobody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderAudiencePlay {
    pub external_account_id: String,
    pub item: ProviderPlayedItem,
}

/// One stored audience play: an account's play of an item, mapped onto Scryer
/// media where mapping succeeded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudiencePlay {
    pub connection_id: String,
    pub external_account_id: String,
    pub provider_item_id: String,
    pub kind: scryer_domain::MediaServerSignalKind,
    pub scryer_title_id: Option<String>,
    pub scryer_episode_id: Option<String>,
    pub play_count: i64,
    pub last_played_at: Option<DateTime<Utc>>,
}

/// When a connection's audience was last read in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudienceRead {
    pub connection_id: String,
    pub sweep_started_at: DateTime<Utc>,
    pub read_at: DateTime<Utc>,
    pub play_count: i64,
}

/// One account's state for one item, as a live re-check read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderItemPlay {
    pub external_user_id: String,
    pub played: bool,
    pub last_played_at: Option<DateTime<Utc>>,
    /// Whether this account has the item itself as a favourite. Jellyfin and
    /// Emby report it in the same user data the play state comes from; Plex
    /// has no favourites and always reads false.
    pub is_favorite: bool,
}

/// What a live re-check of one item found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProviderItemRecheck {
    /// Each requested participant's own state for the item.
    pub participants: Vec<ProviderItemPlay>,
    /// Plays by any account, linked or not. On Plex these are the server's
    /// own history rows for the item, one per organic play (history holds no
    /// marks or scrobbles; the owner's marks arrive through the owner's own
    /// state). On Jellyfin and Emby, which keep no server-wide history, they
    /// are every listed user's own state for the item, one entry per user who
    /// has played it.
    pub history: Vec<ProviderItemPlay>,
    /// The series and season items the server files this item under, as the
    /// same answer names them (Jellyfin and Emby episodes). Empty for a movie
    /// and on Plex. Reading them costs nothing; their favourite flags are read
    /// only through [`MediaServerSignalReader::recheck_favorites`].
    pub parent_item_ids: Vec<String>,
}

/// What one user's own watch signals say about one title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerTitleHistory {
    pub title_id: String,
    /// The latest play of the title or of one of its episodes inside the
    /// window asked for. `None` for a favourite with no play in it.
    pub last_played_at: Option<DateTime<Utc>>,
    /// Distinct episodes finished, whenever that was.
    pub finished_episodes: i64,
    /// How often the title was watched as a movie: the highest count one
    /// media server reports, so one viewing two servers know of counts once.
    pub movie_play_count: i64,
    /// The user marked the title, or a part of it, as a favourite.
    pub is_favorite: bool,
}

/// Durable storage for normalized media-server watch signals.
#[async_trait]
pub trait MediaServerSignalRepository: Send + Sync {
    /// Atomically replace one participant's signal set: insert the new rows
    /// with a fresh `sync_generation`, then delete that participant's rows from
    /// older generations. An item absent from the latest sweep is thereby
    /// no-longer-played rather than stale.
    ///
    /// Returns the number of rows the participant now has. An empty `signals`
    /// is a meaningful write, not a no-op: it means this person has nothing
    /// played any more, and every prior row for them is removed.
    ///
    /// A set identical to the stored one, read through a link the roster
    /// already names with the same identity, writes nothing at all.
    ///
    /// `read_through` is the link the sweep read these signals through. It is
    /// recorded in the signal roster in the same transaction as the swap, so
    /// the roster never names a link whose signals were not stored, and a
    /// stored read is never missing from it.
    async fn replace_participant_signals(
        &self,
        connection_id: &str,
        external_user_id: &str,
        signals: &[scryer_domain::NewUserMediaSignal],
        read_through: Option<&SignalRosterLink>,
    ) -> AppResult<u64>;

    /// Every link a sweep has read and that no later sweep has retired. The
    /// watch gate counts a verified link as observed only through an entry
    /// here; a link with none has never had its plays read.
    async fn signal_roster(&self) -> AppResult<Vec<SignalRosterEntry>> {
        Err(AppError::Repository(
            "signal roster is not configured".into(),
        ))
    }

    /// Fold what one read saw a participant finish into their watched
    /// identities, through [`crate::media_server_signals::changed_watched_identities`].
    /// Only changed rows are written, and none is removed. Returns how many
    /// were written.
    async fn merge_watched_identities(
        &self,
        connection_id: &str,
        external_user_id: &str,
        scryer_user_id: &str,
        seen: &[crate::media_server_signals::WatchedIdentity],
        seen_at: DateTime<Utc>,
    ) -> AppResult<u64>;

    /// Remove watched identities no sweep has seen since `unseen_since`. With
    /// none that old, nothing is written.
    async fn prune_watched_identities(&self, unseen_since: DateTime<Utc>) -> AppResult<u64>;

    /// What this user finished, newest first: at most `movie_limit` movie ids,
    /// and at most `series_limit` ids of series with `min_finished_episodes`
    /// or more. Only the given user's own rows are read.
    async fn watched_discovery_identities(
        &self,
        scryer_user_id: &str,
        movie_limit: usize,
        min_finished_episodes: i64,
        series_limit: usize,
    ) -> AppResult<crate::media_server_signals::WatchedDiscoveryIdentities>;

    /// Remove stored observations, watched identities, and the roster entries
    /// that read them, for retired account identities. Each pair is `(external_user_id,
    /// scryer_user_id)` from a successful verified-account read.
    async fn retain_connection_participants(
        &self,
        _connection_id: &str,
        _participants: &[(String, String)],
    ) -> AppResult<u64> {
        Err(AppError::Repository(
            "signal participant reconciliation is not configured".into(),
        ))
    }

    /// Movie-level signals for a batch of title ids (`kind = 'movie'` only),
    /// grouped by title id. Titles with no signals are absent from the map
    /// rather than mapped to an empty vector, so a caller cannot mistake
    /// "nobody watched it" for "no signal source is configured".
    async fn movie_signals_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<scryer_domain::UserMediaSignal>>>;

    /// Episode-level signals (`kind = 'episode'`) grouped by the id of the
    /// title that owns the episode, so a series' signals arrive in one bucket.
    async fn episode_signals_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<scryer_domain::UserMediaSignal>>>;

    /// The titles this user played at or after `since`, latest play first and
    /// at most `limit` of them, then a bounded number of the user's favourites
    /// with no play since. An episode counts as a play of its series. Only the
    /// given user's own signals are read.
    async fn viewer_title_history(
        &self,
        scryer_user_id: &str,
        since: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<ViewerTitleHistory>>;

    /// Every favourite row (`is_favorite`, any kind: movie, series, season or
    /// episode) grouped by the owning title id. A title nobody favourited is
    /// absent from the map.
    async fn favorite_signals_for_titles(
        &self,
        _title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<scryer_domain::UserMediaSignal>>> {
        Err(AppError::Repository(
            "favourite signals are not configured".into(),
        ))
    }

    /// Atomically replace one connection's audience plays and record the read
    /// that produced them. Rows the read did not return are removed: an
    /// account that no longer has an item played no longer counts.
    async fn replace_connection_audience(
        &self,
        _connection_id: &str,
        _plays: &[AudiencePlay],
        _sweep_started_at: DateTime<Utc>,
    ) -> AppResult<u64> {
        Err(AppError::Repository(
            "audience plays are not configured".into(),
        ))
    }

    /// Forget that a connection's audience was read, keeping its rows. Called
    /// when an audience read fails, so the anonymous facts go unknown at once
    /// rather than answering from the last read until it ages out.
    async fn clear_audience_read(&self, _connection_id: &str) -> AppResult<()> {
        Err(AppError::Repository(
            "audience plays are not configured".into(),
        ))
    }

    /// The last complete audience read per connection.
    async fn audience_reads(&self) -> AppResult<Vec<AudienceRead>> {
        Err(AppError::Repository(
            "audience plays are not configured".into(),
        ))
    }

    /// Store one sweep's favourites read of a connection's accounts, in one
    /// transaction. `accounts` is every account the sweep listed: an account
    /// it no longer lists loses its rows and its read state. A read account's
    /// rows are replaced only when they changed; a failed one keeps its rows.
    /// Returns the favourite rows the connection now has.
    async fn replace_audience_favorites(
        &self,
        _connection_id: &str,
        _accounts: &[AudienceFavoriteAccount],
        _sweep_started_at: DateTime<Utc>,
    ) -> AppResult<u64> {
        Err(AppError::Repository(
            "audience favourites are not configured".into(),
        ))
    }

    /// The account list itself could not be read: every account of the
    /// connection keeps its rows, and none counts as read until a sweep
    /// lists it again.
    async fn clear_audience_favorite_reads(
        &self,
        _connection_id: &str,
        _reason: &str,
    ) -> AppResult<()> {
        Err(AppError::Repository(
            "audience favourites are not configured".into(),
        ))
    }

    /// Every account's favourites read state.
    async fn audience_favorite_reads(&self) -> AppResult<Vec<AudienceFavoriteRead>> {
        Err(AppError::Repository(
            "audience favourites are not configured".into(),
        ))
    }

    /// Stored favourites (every kind) grouped by the owning title id. A
    /// title nobody favourited is absent from the map.
    async fn audience_favorites_for_titles(
        &self,
        _title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<AudienceFavorite>>> {
        Err(AppError::Repository(
            "audience favourites are not configured".into(),
        ))
    }

    /// Audience plays (movies and episodes) grouped by the owning title id.
    /// A title with no plays is absent from the map.
    async fn audience_plays_for_titles(
        &self,
        _title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<AudiencePlay>>> {
        Err(AppError::Repository(
            "audience plays are not configured".into(),
        ))
    }

    async fn signal_sync_states(&self)
    -> AppResult<Vec<scryer_domain::MediaServerSignalSyncState>>;

    async fn upsert_signal_sync_state(
        &self,
        state: &scryer_domain::MediaServerSignalSyncState,
    ) -> AppResult<()>;
}
