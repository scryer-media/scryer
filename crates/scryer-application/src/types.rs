use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use chrono::DateTime;
use scryer_domain::{
    CanonicalMediaTag, DownloadQueueCommandAction, ExternalId, IndexerConfig, TaggedAlias, Title,
    download_identity::DownloadId,
};
pub use scryer_domain::{
    TitleCredit, TitleExternalRating, TitleRatingSummary, TitleTrailer, TitleTrailerKind,
    TitleTrailerSite, TitleWatchAccess, TitleWatchProvider,
};
use serde::{Deserialize, Serialize};

use crate::acquisition::seed_goals::ReleaseSeedMinimums;
use crate::library_scan::LibraryScanSummary;
use crate::library_scan::RichMetadataSearchItem;
use crate::quality_profile::QualityProfileDecision;
use crate::release_parser::{ParsedReleaseMetadata, VideoCodec};
use crate::{AppResult, SubmissionScope};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryRootDraft {
    /// The stored root this draft describes, when the caller is editing one it
    /// already has. A draft with an id keeps that root's identity even when its
    /// path changes; a draft without one is matched by path, then allocated.
    pub id: Option<String>,
    pub path: String,
    pub is_default: bool,
}

/// A library after an update, with what the update took out of the catalog.
#[derive(Clone, Debug)]
pub struct UpdatedLibrary {
    pub library: scryer_domain::Library,
    /// Titles removed from the catalog because the root under them was
    /// dropped by this update. Their files on disk are untouched.
    pub removed_title_count: usize,
}

/// A library delete accepted to run in the background, with its job run.
#[derive(Clone, Debug)]
pub struct DeleteLibraryJobAccepted {
    pub job_run: crate::JobRun,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MetadataFieldUpdate<T> {
    #[default]
    Unchanged,
    Set(T),
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovieAvailabilityStatus {
    Available,
    Waiting,
    Unknown,
}

impl MovieAvailabilityStatus {
    /// The status as the API reports it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Waiting => "waiting",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieAvailabilityDecision {
    pub status: MovieAvailabilityStatus,
    pub effective_date: Option<String>,
    pub estimated: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieAvailabilityProjection {
    pub status: String,
    pub effective_date: Option<String>,
    pub estimated: bool,
    pub reason: String,
    pub release_market: String,
    pub minimum_availability: String,
}

/// One certification published by a rating board for a country, e.g. `PG-13` from `tmdb`.
///
/// Shared by discovery (`DiscoveryContentCertification` is an alias for this type) and by the
/// request metadata snapshot, so the two can never drift apart.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ContentCertification {
    pub value: String,
    pub source: String,
    pub release_type: Option<i32>,
}

/// A country's content rating: its certifications plus the minimum age SMG derived from them.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ContentRating {
    pub country: String,
    pub certifications: Vec<ContentCertification>,
    pub age_rating: Option<i32>,
    pub age_rating_source: Option<String>,
}

/// MDBList's view of a title, as republished by SMG.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MdblistSummary {
    pub mdblist_id: String,
    pub trakt_id: Option<i64>,
    pub score: Option<f64>,
    pub score_average: Option<f64>,
    pub age_rating: Option<i32>,
    pub certification: String,
    /// Common Sense Media's "recommended" flag; `None` means MDBList has no opinion.
    pub commonsense: Option<bool>,
}

/// One award claim (win or nomination) SMG resolved for a title.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TitleAward {
    pub award_qid: String,
    pub award_label: String,
    pub year: Option<i32>,
    pub recipient_qid: String,
    pub recipient_label: String,
    pub claim_side: String,
}

#[derive(Clone, Debug, Default)]
pub struct TitleMetadataUpdate {
    pub name: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
    pub sort_title: Option<String>,
    pub slug: Option<String>,
    pub imdb_id: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub popularity: Option<f64>,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    pub content_status: Option<String>,
    /// Authoritative original-language update from the metadata provider.
    pub language: MetadataFieldUpdate<String>,
    pub first_aired: Option<String>,
    pub network: Option<String>,
    pub studio: Option<String>,
    pub country: Option<String>,
    pub aliases: Vec<String>,
    pub tagged_aliases: Vec<scryer_domain::TaggedAlias>,
    pub metadata_language: Option<String>,
    pub metadata_fetched_at: Option<String>,
    pub digital_release_date: Option<String>,
    pub min_availability: Option<Option<String>>,
    pub movie_release_dates: Option<scryer_domain::MovieReleaseDates>,
    /// Ratings returned by SMG/MDBList. `Some(default)` clears stale stored ratings.
    pub ratings: Option<TitleRatingSummary>,
    /// Content ratings returned by SMG, one entry per country, in the shape the
    /// request rules read. `Some(vec![])` clears stale stored ratings; `None`
    /// leaves the stored rows untouched for callers that do not hydrate.
    pub content_ratings: Option<Vec<ContentRating>>,
    /// A movie's production companies returned by SMG, in its order, under the
    /// same contract as `content_ratings`. Series never carry them.
    pub production_companies: Option<Vec<String>>,
    /// Awards returned by SMG, in its order, under the same contract as
    /// `content_ratings`.
    pub awards: Option<Vec<TitleAward>>,
    /// Complete credit set returned by SMG. `Some(vec![])` clears the stale cache;
    /// `None` leaves the existing rows untouched for callers that do not hydrate.
    pub credits: Option<Vec<TitleCredit>>,
    /// Every poster and background SMG lists for the title, in its order.
    /// `Some` replaces the stored artworks and lets them decide the title's
    /// addresses, `poster_url` and `background_url` being SMG's own pick;
    /// `None` keeps the stored artworks and writes the two addresses as given.
    pub artworks: Option<Vec<TitleArtworkListing>>,
    /// Additional external IDs to merge onto the title (e.g. MAL, AniList from anime mappings).
    pub extra_external_ids: Vec<ExternalId>,
    /// Anime facts the metadata carries. Each fact present replaces the
    /// stored one; an absent fact keeps it.
    pub anime_facts: scryer_domain::AnimeFacts,
    /// Whether SMG serves a community layout for the title. `None` keeps the
    /// stored flag.
    pub community_layout_available: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedExternalId {
    pub scope_id: String,
    pub source: String,
    pub external_id: String,
    pub provenance: String,
    pub source_scope: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AddTitleHydrationState {
    Pending,
    Complete,
    NotRequired,
}

#[derive(Clone, Debug)]
pub struct CreateTitleOutcome {
    pub title: Title,
    pub reused_existing: bool,
}

#[derive(Clone, Debug)]
pub struct AddTitleOutcome {
    pub title: Title,
    pub metadata_hydration_state: AddTitleHydrationState,
    pub reused_existing_title: bool,
}

#[derive(Clone, Debug)]
pub struct AddTitleAndQueueDownloadOutcome {
    pub title: Title,
    pub metadata_hydration_state: AddTitleHydrationState,
    pub reused_existing_title: bool,
    pub download_job_id: String,
    pub reused_queued_download: bool,
}

#[derive(Clone, Debug)]
pub struct CutoffUnmetItem {
    pub title_id: String,
    pub title_name: String,
    pub title_slug: Option<String>,
    pub title_facet: scryer_domain::MediaFacet,
    pub library_id: String,
    pub library_name: Option<String>,
    pub library_slug: Option<String>,
    pub episode_id: Option<String>,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub current_tier: String,
    pub target_tier: String,
    pub min_availability: Option<String>,
    pub first_aired: Option<String>,
    pub digital_release_date: Option<String>,
    pub metadata_fetched: bool,
    pub movie_release_dates: Option<scryer_domain::MovieReleaseDates>,
    /// The quality profile whose cutoff the scope's file falls short of.
    pub profile_slot: scryer_domain::ProfileSlot,
}

/// One bounded page of cutoff-unmet targets. `total` is
/// the full unmet count for the query so the UI can paginate without loading the
/// whole set into the browser.
#[derive(Clone, Debug)]
pub struct CutoffUnmetPage {
    pub items: Vec<CutoffUnmetItem>,
    pub total: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecycleBinSettings {
    pub enabled: bool,
    /// Custom recycle-bin directory; `None` means `.scryer-recycle` under
    /// each library root.
    pub path: Option<String>,
    pub retention_days: u32,
    /// Whether, and below how much free space, the oldest items are purged
    /// before their retention ends.
    pub free_space: RecycleBinFreeSpaceClearing,
    /// Directories deleted files are moved to, one per distinct bin.
    pub effective_paths: Vec<String>,
    /// Why the configured bin cannot be purged, when it cannot.
    pub validation_error: Option<String>,
    /// Set only on the result of a save that changed the location and found
    /// entries in the previous location: how many moved and which did not.
    pub relocation: Option<crate::recycle_bin::RecycleBinRelocationReport>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// A partial update: `None` fields keep their stored value.
#[derive(Default)]
pub struct UpdateRecycleBinSettings {
    pub enabled: Option<bool>,
    /// `Some(None)` or a blank path restores the per-root default.
    pub path: Option<Option<String>>,
    pub retention_days: Option<i64>,
    /// Replaces the free-space clearing choice as a whole.
    pub free_space: Option<RecycleBinFreeSpaceClearing>,
}

/// What a recycle bin's free-space threshold is measured in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecycleBinFreeSpaceUnit {
    /// A share of the disk's total size.
    Percent,
    /// A fixed amount, in gibibytes.
    Gigabytes,
}

impl RecycleBinFreeSpaceUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Percent => "percent",
            Self::Gigabytes => "gigabytes",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "percent" => Some(Self::Percent),
            "gigabytes" => Some(Self::Gigabytes),
            _ => None,
        }
    }

    /// The largest threshold this unit accepts.
    pub fn max_value(self) -> u32 {
        match self {
            Self::Percent => RECYCLE_BIN_FREE_SPACE_MAX_PERCENT,
            Self::Gigabytes => RECYCLE_BIN_FREE_SPACE_MAX_GIGABYTES,
        }
    }
}

/// A bin is never asked to keep the whole disk free.
pub const RECYCLE_BIN_FREE_SPACE_MAX_PERCENT: u32 = 95;
pub const RECYCLE_BIN_FREE_SPACE_MAX_GIGABYTES: u32 = 10_000_000;

/// Purging the oldest recycled items early when the bin's disk runs low. Off
/// unless an operator turns it on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecycleBinFreeSpaceClearing {
    pub enabled: bool,
    pub unit: RecycleBinFreeSpaceUnit,
    /// How much of the disk stays free, in `unit`.
    pub value: u32,
}

impl Default for RecycleBinFreeSpaceClearing {
    fn default() -> Self {
        Self {
            enabled: false,
            unit: RecycleBinFreeSpaceUnit::Percent,
            value: 10,
        }
    }
}

impl RecycleBinFreeSpaceClearing {
    /// The stored form: one JSON object.
    pub(crate) fn to_stored(self) -> serde_json::Value {
        serde_json::json!({
            "enabled": self.enabled,
            "unit": self.unit.as_str(),
            "value": self.value,
        })
    }

    /// Reads the stored form. `None` for anything that is not a complete,
    /// in-range choice.
    pub(crate) fn from_stored(stored: &str) -> Option<Self> {
        let stored: serde_json::Value = scryer_codec::json::from_str(stored).ok()?;
        let unit = RecycleBinFreeSpaceUnit::parse(stored.get("unit")?.as_str()?)?;
        let value = u32::try_from(stored.get("value")?.as_u64()?).ok()?;
        (1..=unit.max_value()).contains(&value).then_some(Self {
            enabled: stored.get("enabled")?.as_bool()?,
            unit,
            value,
        })
    }

    /// Bytes that must be free on a disk of `total_bytes`.
    pub fn required_free_bytes(&self, total_bytes: u64) -> u64 {
        match self.unit {
            RecycleBinFreeSpaceUnit::Percent => {
                (u128::from(total_bytes) * u128::from(self.value) / 100) as u64
            }
            RecycleBinFreeSpaceUnit::Gigabytes => u64::from(self.value).saturating_mul(1 << 30),
        }
    }

    /// Bytes still to free on a disk with these figures; zero at or above
    /// the threshold.
    pub fn shortfall_bytes(&self, total_bytes: u64, available_bytes: u64) -> u64 {
        self.required_free_bytes(total_bytes)
            .saturating_sub(available_bytes)
    }
}

/// How thoroughly a copied file is proven before its source may be touched:
/// download-client completed-download copies and every location operation
/// (library move, root change, consolidation) use this depth.
/// `LOCATION_OPERATION_VERIFICATION_DEPTH` is only the default a location plan
/// carries before the workflow resolves this setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationSettings {
    pub depth: crate::location::model::VerificationDepth,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateVerificationSettings {
    pub depth: crate::location::model::VerificationDepth,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecycledItem {
    pub id: String,
    pub original_path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub title_id: Option<String>,
    pub title_name: Option<String>,
    pub title_facet: Option<scryer_domain::MediaFacet>,
    pub episode_id: Option<String>,
    pub(crate) original_file_id: Option<String>,
    pub(crate) replacement_file_id: Option<String>,
    pub reason: String,
    pub recycled_at: String,
    pub scheduled_deletion_at: String,
    pub media_root: String,
    pub library_id: String,
    pub library_name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecycleRestoreConflictPolicy {
    KeepBoth,
    ReplaceExisting,
}

/// A bounded, item-correlated projection of durable title history.
pub struct RecycledItemHistory {
    pub records: Vec<scryer_domain::TitleHistoryRecord>,
    /// More candidate history or matching rows exist beyond the summary bounds.
    pub truncated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecycleRestorePreviewItem {
    pub id: String,
    pub original_path: String,
    /// Where the restore puts the file. It differs from `original_path` only
    /// for an episode file of a title laid out by community seasons.
    pub destination_path: String,
    pub destination_occupied: bool,
    /// The title bad-file entry the recycled file matches. Restoring it needs
    /// confirmation and clears the entry.
    pub bad_file_entry_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecycleRestorePreview {
    pub fingerprint: String,
    pub items: Vec<RecycleRestorePreviewItem>,
}

#[derive(Clone, Debug)]
pub struct RecycleBinBatchJobAccepted {
    pub entry_ids: Vec<String>,
    pub job_run: crate::JobRun,
}

#[derive(Clone, Debug)]
pub struct PendingTitleHydration {
    /// Title queued for background metadata hydration.
    ///
    /// The queue only contains titles whose metadata is still incomplete and whose
    /// persistence-layer retry marker says they are due now. Once hydration succeeds
    /// or retry state is cleared, the title falls out of this queue.
    pub title: Title,
    pub attempt_count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalImportMonitorMovieEntry {
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    /// The name Arr shows for the title, used when the import creates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub monitored: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalImportMonitorSeasonEntry {
    pub season_number: i32,
    pub monitored: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalImportMonitorEpisodeEntry {
    pub tvdb_id: Option<String>,
    pub season_number: i32,
    pub episode_number: i32,
    pub monitored: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalImportMonitorSeriesEntry {
    pub tvdb_id: Option<String>,
    /// The name Arr shows for the title, used when the import creates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub monitored: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seasons: Vec<ExternalImportMonitorSeasonEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub episodes: Vec<ExternalImportMonitorEpisodeEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExternalImportMonitorSnapshotEntryKind {
    Movie,
    Series,
}

impl ExternalImportMonitorSnapshotEntryKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "movie" => Some(Self::Movie),
            "series" => Some(Self::Series),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalImportMonitorSnapshotChunk {
    pub session_id: String,
    pub facet: scryer_domain::MediaFacet,
    pub entry_kind: ExternalImportMonitorSnapshotEntryKind,
    pub chunk_index: i32,
    pub payload_ndjson: String,
    pub created_at: String,
}

pub const EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_ID: &str = "external-import-monitor-apply";
pub const EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_PREFIX: &str = "external-import-monitor-apply:";
pub(crate) const EXTERNAL_IMPORT_MONITOR_CONSUMED_SESSION_PREFIX: &str =
    "external-import-monitor-apply-consumed:";
pub(crate) const EXTERNAL_IMPORT_MONITOR_TITLE_SESSION_PREFIX: &str =
    "external-import-monitor-apply-title:";

pub fn external_import_monitor_apply_session_id_for_library(library_id: &str) -> String {
    format!(
        "{EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_PREFIX}{}",
        library_id.trim()
    )
}

/// The session holding one imported series entry until its title has episodes.
/// It shares the apply sessions' stem, so the cleanup of abandoned sessions
/// keeps it, but it is never itself an apply session.
pub(crate) fn external_import_monitor_title_session_id(title_id: &str) -> String {
    format!("{EXTERNAL_IMPORT_MONITOR_TITLE_SESSION_PREFIX}{title_id}")
}

pub fn is_external_import_monitor_apply_session_id(session_id: &str) -> bool {
    session_id == EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_ID
        || session_id.starts_with(EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_PREFIX)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LibraryScanHintSource {
    ExternalImportRadarr,
    ExternalImportSonarr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LibraryScanHintFacet {
    Movie,
    Series,
}

impl LibraryScanHintFacet {
    pub const fn from_media_facet(facet: scryer_domain::MediaFacet) -> Option<Self> {
        match facet {
            scryer_domain::MediaFacet::Movie => Some(Self::Movie),
            scryer_domain::MediaFacet::Series => Some(Self::Series),
            scryer_domain::MediaFacet::Anime => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExternalIdProvider {
    Imdb,
    Tmdb,
    Tvdb,
    AniDb,
    AniList,
    Mal,
    Trakt,
    Simkl,
    Kitsu,
    /// The metadata gateway's own title id.
    Smg,
    TvMaze,
    TvRage,
    Douban,
}

/// How the metadata gateway finds a title by an id of one provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalIdLookup {
    /// The title search takes the id itself.
    Search,
    /// Only the title resolver takes the id. It answers with the ids of the
    /// title it names, and the search takes those.
    Resolve,
    /// The gateway finds no title by it.
    Unsupported,
}

impl ExternalIdProvider {
    /// The provider's source name, as stored on titles and sent to the
    /// metadata gateway.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Imdb => "imdb",
            Self::Tmdb => "tmdb",
            Self::Tvdb => "tvdb",
            Self::AniDb => "anidb",
            Self::AniList => "anilist",
            Self::Mal => "mal",
            Self::Trakt => "trakt",
            Self::Simkl => "simkl",
            Self::Kitsu => "kitsu",
            Self::Smg => "smg",
            Self::TvMaze => "tvmaze",
            Self::TvRage => "tvrage",
            Self::Douban => "douban",
        }
    }

    /// The provider a source name or a name tag's label means, in any case.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "imdb" => Some(Self::Imdb),
            "tmdb" => Some(Self::Tmdb),
            "tvdb" => Some(Self::Tvdb),
            "anidb" => Some(Self::AniDb),
            "anilist" => Some(Self::AniList),
            "mal" | "myanimelist" => Some(Self::Mal),
            "trakt" => Some(Self::Trakt),
            "simkl" => Some(Self::Simkl),
            "kitsu" => Some(Self::Kitsu),
            "smg" => Some(Self::Smg),
            "tvmaze" => Some(Self::TvMaze),
            "tvrage" => Some(Self::TvRage),
            "douban" => Some(Self::Douban),
            _ => None,
        }
    }

    #[must_use]
    pub const fn lookup(self) -> ExternalIdLookup {
        match self {
            Self::Imdb | Self::Tmdb | Self::Tvdb | Self::AniDb | Self::AniList | Self::Mal => {
                ExternalIdLookup::Search
            }
            Self::Trakt | Self::Simkl | Self::Kitsu | Self::Smg => ExternalIdLookup::Resolve,
            Self::TvMaze | Self::TvRage | Self::Douban => ExternalIdLookup::Unsupported,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExternalIdHint {
    pub provider: ExternalIdProvider,
    pub value: String,
}

impl ExternalIdHint {
    pub fn normalized(provider: ExternalIdProvider, raw: &str) -> Option<Self> {
        let value = match provider {
            ExternalIdProvider::Imdb => normalize_strict_imdb_id(raw)?,
            ExternalIdProvider::Tmdb
            | ExternalIdProvider::Tvdb
            | ExternalIdProvider::AniDb
            | ExternalIdProvider::AniList
            | ExternalIdProvider::Mal
            | ExternalIdProvider::Trakt
            | ExternalIdProvider::Simkl
            | ExternalIdProvider::Kitsu
            | ExternalIdProvider::Smg
            | ExternalIdProvider::TvMaze
            | ExternalIdProvider::TvRage
            | ExternalIdProvider::Douban => normalize_numeric_external_id(raw)?,
        };
        Some(Self { provider, value })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryScanHint {
    pub source: LibraryScanHintSource,
    pub facet: LibraryScanHintFacet,
    pub path_key: String,
    pub full_path_key: Option<String>,
    pub ids: Vec<ExternalIdHint>,
}

/// Insertion-ordered hint list plus the lookup indexes built alongside it.
///
/// Every path key is normalized once, at insert, and the normalized form is what
/// the indexes are keyed on, so neither `push` nor a lookup ever allocates a
/// comparison string. Finalize pushes one hint per movie, per series and per
/// episode -- millions for a large Sonarr library -- so push has to stay O(1) in
/// the size of the set, and so does every lookup the scan pipeline makes per
/// scanned file.
#[derive(Clone, Debug, Default)]
struct LibraryScanHintIndex {
    hints: StoredLibraryScanHints,
    /// Facet -> normalized leaf path key -> bucket. Nested so a lookup can
    /// borrow the candidate key instead of allocating one to probe with.
    by_path_key: HashMap<LibraryScanHintFacet, HashMap<Box<str>, LibraryScanHintPathBucket>>,
    /// Facet -> external id -> hint positions, in insertion order.
    by_external_id: HashMap<LibraryScanHintFacet, HashMap<ExternalIdHint, Vec<u32>>>,
}

/// The hints that share one normalized leaf path key.
///
/// Leaf keys collide whenever two libraries use the same file or folder naming,
/// so a bucket can hold thousands of hints; the full-path map is what keeps
/// insert and disambiguation off a linear walk of it.
#[derive(Clone, Debug, Default)]
struct LibraryScanHintPathBucket {
    /// Positions in insertion order, which is the order lookups resolve in.
    order: Vec<u32>,
    /// Normalized full path key -> position. `push` dedups on
    /// (facet, leaf key, full key), so there is at most one hint per entry.
    by_full_path_key: HashMap<Box<str>, u32>,
    /// Position of the hint in this bucket that carries no full path key.
    without_full_path_key: Option<u32>,
}

/// The stored hints, reachable only by position.
///
/// Every read of a stored hint goes through [`Self::get`] or [`Self::get_mut`],
/// and test builds count those reads. That lets the scale tests assert how many
/// hints a push or a lookup examines, which is the property that has to hold,
/// instead of timing it. There is deliberately no iterator: a linear walk of the
/// set is exactly what the indexes exist to avoid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct StoredLibraryScanHints(Vec<LibraryScanHint>);

impl StoredLibraryScanHints {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn push(&mut self, hint: LibraryScanHint) {
        self.0.push(hint);
    }

    fn get(&self, position: u32) -> &LibraryScanHint {
        note_library_scan_hint_examined();
        &self.0[position as usize]
    }

    fn get_mut(&mut self, position: u32) -> &mut LibraryScanHint {
        note_library_scan_hint_examined();
        &mut self.0[position as usize]
    }
}

#[cfg(test)]
thread_local! {
    static LIBRARY_SCAN_HINTS_EXAMINED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[inline]
fn note_library_scan_hint_examined() {
    #[cfg(test)]
    LIBRARY_SCAN_HINTS_EXAMINED.update(|count| count + 1);
}

/// Runs `work` and returns how many stored hints it examined on this thread.
#[cfg(test)]
fn library_scan_hints_examined_by<R>(work: impl FnOnce() -> R) -> (R, u64) {
    let before = LIBRARY_SCAN_HINTS_EXAMINED.with(std::cell::Cell::get);
    let result = work();
    let after = LIBRARY_SCAN_HINTS_EXAMINED.with(std::cell::Cell::get);
    (result, after - before)
}

#[derive(Clone, Debug, Default)]
pub struct LibraryScanHintSet {
    inner: Arc<LibraryScanHintIndex>,
    pub(crate) arr_files: Option<Arc<crate::arr_file_snapshot::ArrFileSnapshot>>,
}

impl PartialEq for LibraryScanHintSet {
    fn eq(&self, other: &Self) -> bool {
        self.inner.hints == other.inner.hints
    }
}

impl Eq for LibraryScanHintSet {}

impl LibraryScanHintSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, hint: LibraryScanHint) {
        if hint.ids.is_empty() || hint.path_key.trim().is_empty() {
            return;
        }
        let path_key = normalize_stored_path_key(&hint.path_key);
        // A key that normalizes away matches nothing, not even an identical one,
        // so such a hint neither merges nor becomes findable by path.
        let full_path_key = hint
            .full_path_key
            .as_deref()
            .map(normalize_stored_path_key)
            .filter(|value| !value.is_empty());
        let full_path_key_matchable = hint.full_path_key.is_none() || full_path_key.is_some();
        let index = Arc::make_mut(&mut self.inner);

        if !path_key.is_empty()
            && full_path_key_matchable
            && let Some(bucket) = index
                .by_path_key
                .get(&hint.facet)
                .and_then(|by_key| by_key.get(path_key.as_str()))
            && let Some(position) = match full_path_key.as_deref() {
                Some(full_path_key) => bucket.by_full_path_key.get(full_path_key).copied(),
                None => bucket.without_full_path_key,
            }
        {
            let existing = index.hints.get_mut(position);
            if existing.ids.is_empty() || !external_ids_overlap(&existing.ids, &hint.ids) {
                // Ambiguous: one path now points at two different titles, so the
                // hint stops asserting anything. Its stale external id index
                // entries are skipped at lookup because the id list is empty.
                existing.ids.clear();
                return;
            }
            let mut added = Vec::new();
            for id in hint.ids {
                if !existing.ids.iter().any(|existing_id| existing_id == &id) {
                    existing.ids.push(id.clone());
                    added.push(id);
                }
            }
            let by_id = index.by_external_id.entry(hint.facet).or_default();
            for id in added {
                by_id.entry(id).or_default().push(position);
            }
            return;
        }

        let Ok(position) = u32::try_from(index.hints.len()) else {
            return;
        };
        let facet = hint.facet;
        let by_id = index.by_external_id.entry(facet).or_default();
        for id in &hint.ids {
            by_id.entry(id.clone()).or_default().push(position);
        }
        if !path_key.is_empty() {
            let bucket = index
                .by_path_key
                .entry(facet)
                .or_default()
                .entry(path_key.into_boxed_str())
                .or_default();
            bucket.order.push(position);
            match full_path_key {
                Some(full_path_key) => {
                    bucket
                        .by_full_path_key
                        .insert(full_path_key.into_boxed_str(), position);
                }
                None if hint.full_path_key.is_none() => {
                    bucket.without_full_path_key.get_or_insert(position);
                }
                None => {}
            }
        }
        index.hints.push(hint);
    }

    pub fn is_empty(&self) -> bool {
        self.inner.hints.is_empty()
    }

    pub fn hint_for_external_ids(
        &self,
        facet: LibraryScanHintFacet,
        candidate_ids: &[ExternalIdHint],
    ) -> Option<&LibraryScanHint> {
        if candidate_ids.is_empty() {
            return None;
        }
        // Each bucket is in insertion order, so the first live hint in a bucket
        // is that id's earliest match and the answer is the earliest of those.
        let by_id = self.inner.by_external_id.get(&facet)?;
        let mut best: Option<u32> = None;
        for id in candidate_ids {
            let Some(positions) = by_id.get(id) else {
                continue;
            };
            // Positions are appended as ids merge into earlier hints, so the
            // list is not sorted: take the earliest live hint over all of them.
            for position in positions.iter().copied() {
                if best.is_some_and(|best| best <= position) {
                    continue;
                }
                if !self.inner.hints.get(position).ids.is_empty() {
                    best = Some(position);
                }
            }
        }
        best.map(|position| self.inner.hints.get(position))
    }

    pub fn hint_for_stored_path(
        &self,
        facet: LibraryScanHintFacet,
        candidate_path_key: &str,
    ) -> Option<&LibraryScanHint> {
        self.hint_for_scan_path(facet, candidate_path_key, None)
    }

    pub fn hint_for_scan_path(
        &self,
        facet: LibraryScanHintFacet,
        candidate_path_key: &str,
        candidate_full_path_key: Option<&str>,
    ) -> Option<&LibraryScanHint> {
        let path_key = normalize_stored_path_key(candidate_path_key);
        if path_key.is_empty() {
            return None;
        }
        let bucket = self
            .inner
            .by_path_key
            .get(&facet)
            .and_then(|by_key| by_key.get(path_key.as_str()))?;

        // The leaf key answers on its own only while every hint under it agrees
        // on the title; the walk stops at the first hint that disagrees.
        let mut first: Option<u32> = None;
        let mut ambiguous = false;
        for position in bucket.order.iter().copied() {
            let hint = self.inner.hints.get(position);
            if hint.ids.is_empty() {
                continue;
            }
            match first {
                None => first = Some(position),
                Some(first) => {
                    if !external_ids_overlap(&self.inner.hints.get(first).ids, &hint.ids) {
                        ambiguous = true;
                        break;
                    }
                }
            }
        }
        let first = first?;
        if !ambiguous {
            return Some(self.inner.hints.get(first));
        }

        // Ambiguous leaf key: only the full path can name one title, and it maps
        // to at most one hint.
        let full_path_key = normalize_stored_path_key(candidate_full_path_key?);
        if full_path_key.is_empty() {
            return None;
        }
        let position = bucket
            .by_full_path_key
            .get(full_path_key.as_str())
            .copied()?;
        let hint = self.inner.hints.get(position);
        (!hint.ids.is_empty()).then_some(hint)
    }
}

fn normalize_stored_path_key(value: &str) -> String {
    value.trim().trim_end_matches(['/', '\\']).to_lowercase()
}

pub fn library_scan_file_leaf_key(path: &str) -> Option<String> {
    let components = leaf_path_components(path);
    let file = components.last()?;
    let parent = components.iter().rev().nth(1)?;
    Some(format!(
        "file:{}/{}",
        normalize_leaf_path_component(parent),
        normalize_leaf_path_component(file)
    ))
}

pub fn library_scan_folder_leaf_key(path: &str) -> Option<String> {
    let components = leaf_path_components(path);
    let folder = components.last()?;
    Some(format!("folder:{}", normalize_leaf_path_component(folder)))
}

pub fn library_scan_file_full_path_key(path: &str) -> Option<String> {
    full_path_key("file-path", path)
}

pub fn library_scan_folder_full_path_key(path: &str) -> Option<String> {
    full_path_key("folder-path", path)
}

fn full_path_key(prefix: &str, path: &str) -> Option<String> {
    let components = leaf_path_components(path);
    (!components.is_empty()).then(|| {
        format!(
            "{prefix}:{}",
            components
                .into_iter()
                .map(normalize_leaf_path_component)
                .collect::<Vec<_>>()
                .join("/")
        )
    })
}

fn leaf_path_components(path: &str) -> Vec<&str> {
    path.trim()
        .trim_end_matches(['/', '\\'])
        .split(['/', '\\'])
        .map(str::trim)
        .filter(|component| !component.is_empty())
        .collect()
}

fn normalize_leaf_path_component(component: &str) -> String {
    component.trim().to_lowercase()
}

fn external_ids_overlap(left: &[ExternalIdHint], right: &[ExternalIdHint]) -> bool {
    left.iter().any(|left_id| {
        right.iter().any(|right_id| {
            left_id.provider == right_id.provider && left_id.value == right_id.value
        })
    })
}

fn normalize_strict_imdb_id(raw: &str) -> Option<String> {
    let value = raw.trim();
    let lower = value.to_ascii_lowercase();
    let digits = lower.strip_prefix("tt")?;
    if digits.is_empty() || !digits.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    Some(format!("tt{digits}"))
}

fn normalize_numeric_external_id(raw: &str) -> Option<String> {
    let value = raw.trim();
    (!value.is_empty() && value.chars().all(|ch| ch.is_ascii_digit())).then(|| value.to_string())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadQueueCommandRecord {
    pub id: String,
    pub action: DownloadQueueCommandAction,
    pub canonical_download_id: Option<scryer_domain::download_identity::DownloadId>,
    pub client_id: Option<String>,
    pub client_type: String,
    pub download_client_item_id: String,
    pub is_history: bool,
    /// The operator asked the download client to delete the download's files
    /// along with its entry. False keeps the files on disk.
    #[serde(default)]
    pub remove_data: bool,
    pub status: scryer_domain::DownloadQueueDeleteStatus,
    pub error_text: Option<String>,
    pub requested_by_user_id: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitleImageKind {
    Poster,
    Fanart,
}

impl TitleImageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Poster => "poster",
            Self::Fanart => "fanart",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "poster" => Some(Self::Poster),
            "fanart" => Some(Self::Fanart),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TitleImageVariantRecord {
    pub variant_key: String,
    pub format: String,
    pub width: i32,
    pub height: i32,
    pub bytes: Vec<u8>,
    pub digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleImageVariantSpec {
    pub variant_key: String,
    pub width: u32,
}

#[derive(Clone, Debug)]
pub struct TitleImageSourceResult {
    pub kind: TitleImageKind,
    pub requested_source_url: String,
    pub source_url: String,
    pub source_etag: Option<String>,
    pub source_last_modified: Option<String>,
    pub source_format: String,
    pub source_width: i32,
    pub source_height: i32,
    pub variants: Vec<TitleImageVariantRecord>,
}

/// What storing a fetched title image did.
#[derive(Clone, Debug)]
pub struct TitleImageUpsert {
    /// `false` when the title presents another address by now and nothing
    /// was stored.
    pub stored: bool,
    /// The change event, appended when the presented image changed.
    pub event: Option<scryer_domain::DomainEvent>,
}

impl TitleImageUpsert {
    pub fn stored(event: Option<scryer_domain::DomainEvent>) -> Self {
        Self {
            stored: true,
            event,
        }
    }

    pub fn superseded() -> Self {
        Self {
            stored: false,
            event: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TitleImageSyncTask {
    pub title_id: String,
    pub kind: TitleImageKind,
    pub source_url: String,
    pub variants: Vec<TitleImageVariantSpec>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleImageBlob {
    pub content_type: String,
    pub etag: String,
    pub bytes: Vec<u8>,
}

/// The variants Scryer stores of a title's poster and background, in the
/// order the nightly artwork run fills them: key and width.
pub const TITLE_IMAGE_VARIANTS: &[(TitleImageKind, &str, u32)] = &[
    (TitleImageKind::Poster, "w250", 250),
    (TitleImageKind::Poster, "w70", 70),
    (TitleImageKind::Fanart, "w1280", 1280),
];

/// Every variant stored for `kind`.
pub fn title_image_variant_specs(kind: TitleImageKind) -> Vec<TitleImageVariantSpec> {
    TITLE_IMAGE_VARIANTS
        .iter()
        .filter(|(candidate, _, _)| *candidate == kind)
        .map(|(_, variant_key, width)| TitleImageVariantSpec {
            variant_key: (*variant_key).to_string(),
            width: *width,
        })
        .collect()
}

/// Most artworks kept for one title and kind. The gateway lists them in rank
/// order; past this many, the lowest ranks are kept.
pub const TITLE_ARTWORK_LIMIT_PER_KIND: usize = 500;

/// One artwork the metadata gateway lists for a title, as hydration hands it
/// to the catalog. `rank` orders it within its kind, lowest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleArtworkListing {
    pub kind: TitleImageKind,
    pub url: String,
    pub thumbnail_url: Option<String>,
    pub source: String,
    pub language: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub rank: i32,
}

/// One stored artwork of a title, with what the picker shows about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleArtworkRecord {
    pub id: String,
    pub title_id: String,
    pub kind: TitleImageKind,
    pub url: String,
    pub thumbnail_url: Option<String>,
    pub source: String,
    pub language: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub rank: i32,
    /// Whether the gateway still lists it. A chosen artwork the gateway
    /// stopped listing is kept, unlisted, so the choice still resolves.
    pub listed: bool,
    /// Set when the image host answered that the image is gone.
    pub unavailable: bool,
}

/// A title's artworks of one kind, in rank order, and its choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleArtworkCatalog {
    pub artworks: Vec<TitleArtworkRecord>,
    /// The id of the chosen artwork, when a choice is saved.
    pub chosen_artwork_id: Option<String>,
}

/// What the catalog says a title's address of one kind should be, when a
/// rule picked one: the chosen artwork, else the best listed one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleArtworkResolution {
    pub kind: TitleImageKind,
    /// The address the title holds after the resolution.
    pub url: Option<String>,
    /// Whether the title's address changed.
    pub changed: bool,
}

/// The identity of one artwork: the title, the kind and the address.
pub fn title_artwork_id(title_id: &str, kind: TitleImageKind, url: &str) -> String {
    crate::helpers::blake3_identity_hex_of_parts(
        crate::helpers::HashDomain::TitleArtworkIdentity,
        &[
            title_id.as_bytes(),
            &[0u8],
            kind.as_str().as_bytes(),
            &[0u8],
            url.as_bytes(),
        ],
    )
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaFileAssociations {
    pub episode_ids: Vec<String>,
    pub series_movie_link_ids: Vec<String>,
}

/// A live primary file's ownership, cutoff and release identity facts, without
/// analysis or listing payloads.
/// One row per primary file-episode link, or one row for an unlinked primary file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaFileCutoffSummary {
    pub id: String,
    pub file_path: String,
    pub original_file_path: Option<String>,
    pub scene_name: Option<String>,
    pub grabbed_release_title: Option<String>,
    pub episode_id: Option<String>,
    pub series_movie_link_ids: Vec<String>,
    pub quality_label: Option<String>,
    /// The scanned resolution, which stands for the quality when the file
    /// has no quality label.
    pub resolution: Option<String>,
    pub created_at: String,
    /// The quality profile the file is filed under.
    pub profile_slot: scryer_domain::ProfileSlot,
}

impl From<&TitleMediaFile> for MediaFileCutoffSummary {
    /// A file produced from another carries its source's quality, as the
    /// store's cutoff read does.
    fn from(file: &TitleMediaFile) -> Self {
        let (quality_label, resolution) = match file.source.as_deref() {
            Some(source) => (&source.quality_label, &source.resolution),
            None => (&file.quality_label, &file.resolution),
        };
        Self {
            id: file.id.clone(),
            file_path: file.file_path.clone(),
            original_file_path: file.original_file_path.clone(),
            scene_name: file.scene_name.clone(),
            grabbed_release_title: file.grabbed_release_title.clone(),
            episode_id: file.episode_id.clone(),
            series_movie_link_ids: file.series_movie_link_ids.clone(),
            quality_label: quality_label.clone(),
            resolution: resolution.clone(),
            created_at: file.created_at.clone(),
            profile_slot: file.profile_slot.clone(),
        }
    }
}

/// Where a media file stands in local scanning, stored as its code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MediaFileScanStatus {
    /// Waiting for its first local scan.
    #[default]
    Pending,
    /// Scanned locally.
    Scanned,
    /// Imported; its local scan has not run yet.
    Imported,
    /// The local scan failed.
    ScanFailed,
    /// Held for the operator to review before it counts as the title's file.
    ReviewRequired,
    /// A stored status this version does not name, kept as written.
    Other(String),
}

impl MediaFileScanStatus {
    /// The named statuses.
    pub const NAMED: [Self; 5] = [
        Self::Pending,
        Self::Scanned,
        Self::Imported,
        Self::ScanFailed,
        Self::ReviewRequired,
    ];

    /// The stored and sent spelling.
    pub fn code(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Scanned => "scanned",
            Self::Imported => "imported",
            Self::ScanFailed => "scan_failed",
            Self::ReviewRequired => "review_required",
            Self::Other(code) => code,
        }
    }

    /// The status a stored code names; an unnamed code is kept as written.
    pub fn from_stored(code: String) -> Self {
        Self::NAMED
            .into_iter()
            .find(|status| status.code() == code)
            .unwrap_or(Self::Other(code))
    }
}

#[derive(Clone, Debug, Default)]
pub struct TitleMediaFile {
    pub analysis_details: scryer_media_types::AnalysisDetails,
    pub analysis_attempt: Option<scryer_media_types::AnalysisAttempt>,
    /// Whether that attempt was at the file as it is recorded now, and not
    /// at bytes since replaced.
    pub analysis_attempt_of_this_source: bool,
    pub id: String,
    pub title_id: String,
    pub episode_id: Option<String>,
    pub series_movie_link_ids: Vec<String>,
    pub file_path: String,
    pub size_bytes: i64,
    /// The announced (indexer-advertised) size this row was scored on, kept only
    /// when the import actually scored on it: the file landed within the normal
    /// overhead band of what its release advertised
    /// (`canonical_scoring::size_basis_bytes`). `None` means the row is scored
    /// on its real size — every row written before the column existed, scanned
    /// files, adopted downloads, and files that landed short of the band.
    pub announced_size_bytes: Option<i64>,
    pub role: crate::MediaFileRole,
    /// The quality profile the file is filed under.
    pub profile_slot: scryer_domain::ProfileSlot,
    pub source_signature_scheme: Option<String>,
    pub source_signature_value: Option<String>,
    /// Persisted full-file hashes (migration 0205, FR-041/046/047), separate
    /// from the sampled head+tail proof above. `None` when nothing has read the
    /// file end to end yet, or when a scan invalidated the stored values.
    pub content_hashes: Option<crate::location::model::PersistedContentHashes>,
    pub quality_label: Option<String>,
    pub scan_status: MediaFileScanStatus,
    pub created_at: String,
    // Media analysis fields (populated after media scan; None until scan_status='scanned')
    pub video_codec: Option<VideoCodec>,
    pub video_width: Option<i32>,
    pub video_height: Option<i32>,
    pub video_bitrate_kbps: Option<i32>,
    pub video_bit_depth: Option<i32>,
    pub video_hdr_format: Option<String>,
    pub dovi_profile: Option<u8>,
    pub dovi_bl_compat_id: Option<u8>,
    pub video_frame_rate: Option<String>,
    pub video_profile: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_profile: Option<String>,
    pub audio_channels: Option<i32>,
    pub audio_bitrate_kbps: Option<i32>,
    pub audio_languages: Vec<String>,
    pub audio_streams: Vec<crate::AudioStreamDetail>,
    pub subtitle_languages: Vec<String>,
    pub subtitle_codecs: Vec<String>,
    pub subtitle_streams: Vec<crate::SubtitleStreamDetail>,
    pub has_multiaudio: bool,
    pub duration_seconds: Option<i32>,
    pub num_chapters: Option<i32>,
    pub container_format: Option<String>,
    // Rich schema fields (populated during import from parsed release metadata)
    pub scene_name: Option<String>,
    pub release_group: Option<String>,
    pub source_type: Option<String>,
    pub resolution: Option<String>,
    pub video_codec_parsed: Option<VideoCodec>,
    pub audio_codec_parsed: Option<String>,
    pub audio_channels_parsed: Option<String>,
    pub acquisition_score: Option<i32>,
    pub scoring_log: Option<String>,
    pub indexer_source: Option<String>,
    pub grabbed_release_title: Option<String>,
    pub grabbed_at: Option<String>,
    pub edition: Option<String>,
    pub original_file_path: Option<String>,
    pub release_hash: Option<String>,
    /// The frozen indexer listing snapshot the grab read, as opaque JSON.
    /// `None` for rows written before the column existed, scanned files, and
    /// adopted downloads.
    pub release_listing_json: Option<String>,
    /// Supplemental release and media facts reported by Arr for this file.
    pub arr_file_evidence: Option<Box<crate::ArrFileEvidence>>,
    /// What this file was produced from, when it is an encode of another
    /// file. The upgrade ladder judges the file by it.
    pub source: Option<Box<crate::MediaFileSourceFacts>>,
}

/// What an episode's media files hold beyond one audio track, read from their
/// analyses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EpisodeStreamFacts {
    /// One of the files has more than one audio stream.
    pub multi_audio: bool,
    /// One of the files has a subtitle stream.
    pub subtitle: bool,
}

impl EpisodeStreamFacts {
    /// The facts of an episode's files, or `None` when none of them says what
    /// streams it has: there is no file, or none was analysed yet.
    #[must_use]
    pub fn of_files(files: &[TitleMediaFile]) -> Option<Self> {
        files.iter().filter(|file| file.says_its_streams()).fold(
            None,
            |facts: Option<Self>, file| {
                let so_far = facts.unwrap_or(Self {
                    multi_audio: false,
                    subtitle: false,
                });
                Some(Self {
                    multi_audio: so_far.multi_audio
                        || file.has_multiaudio
                        || file.audio_streams.len() > 1,
                    subtitle: so_far.subtitle || !file.subtitle_streams.is_empty(),
                })
            },
        )
    }
}

impl TitleMediaFile {
    /// Whether an analysis of this file, Scryer's own or one an import from
    /// Arr brought, says which streams it has.
    fn says_its_streams(&self) -> bool {
        self.has_published_local_analysis()
            || self.has_multiaudio
            || !self.audio_streams.is_empty()
            || !self.subtitle_streams.is_empty()
    }

    pub(crate) fn has_published_local_analysis(&self) -> bool {
        self.analysis_details.revision > 0 || self.scan_status == MediaFileScanStatus::Scanned
    }

    /// Project imported MediaInfo into the file summary while local analysis
    /// is pending. The probe's status and detailed report are independent.
    #[must_use]
    pub fn with_arr_media_fallback(mut self) -> Self {
        if self.has_published_local_analysis() {
            return self;
        }
        let Some(evidence) = &self.arr_file_evidence else {
            return self;
        };
        let media = &evidence.media;
        let labels = media.derived_labels();
        self.resolution = labels.resolution.or(self.resolution);
        self.video_codec_parsed = labels.video_codec.or(self.video_codec_parsed);
        self.audio_codec_parsed = labels.audio_codec.or(self.audio_codec_parsed);
        self.audio_channels_parsed = labels.audio_channels.or(self.audio_channels_parsed);
        self.video_codec = media.video_codec;
        self.video_width = media.video_width;
        self.video_height = media.video_height;
        self.video_bitrate_kbps = media.video_bitrate_kbps;
        self.video_bit_depth = media.video_bit_depth;
        self.video_hdr_format = media.video_hdr_format.clone();
        self.dovi_profile = media.dovi_profile;
        self.dovi_bl_compat_id = media.dovi_bl_compat_id;
        self.video_frame_rate = media.video_frame_rate.clone();
        self.video_profile = media.video_profile.clone();
        self.audio_codec = media.audio_codec.clone();
        self.audio_profile = media.audio_profile.clone();
        self.audio_channels = media.audio_channels;
        self.audio_bitrate_kbps = media.audio_bitrate_kbps;
        self.audio_languages.clone_from(&media.audio_languages);
        self.audio_streams.clone_from(&media.audio_streams);
        self.subtitle_languages
            .clone_from(&media.subtitle_languages);
        self.subtitle_codecs.clone_from(&media.subtitle_codecs);
        self.subtitle_streams.clone_from(&media.subtitle_streams);
        self.has_multiaudio = media.has_multiaudio;
        self.duration_seconds = media.duration_seconds;
        self.num_chapters = media.num_chapters;
        self.container_format = media.container_format.clone();
        self
    }

    /// The view of this file an actor without privileged library access may
    /// see: the file name without its directory, and none of the acquisition
    /// provenance (release names, indexer, scoring, grab time, original path).
    /// Quality, analysis, size, role, scan status and episode links stay.
    #[must_use]
    pub fn redacted_for_viewer(mut self) -> Self {
        self.file_path = file_name_only(&self.file_path).to_string();
        self.original_file_path = None;
        self.release_group = None;
        self.scene_name = None;
        self.grabbed_release_title = None;
        self.indexer_source = None;
        self.scoring_log = None;
        self.acquisition_score = None;
        self.release_hash = None;
        self.release_listing_json = None;
        self.arr_file_evidence = None;
        self.grabbed_at = None;
        self.source = self
            .source
            .map(|source| Box::new(source.redacted_for_viewer()));
        self
    }
}

/// The last component of a Unix or Windows path. A path that ends in a
/// separator, or an empty one, yields an empty name.
pub(crate) fn file_name_only(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or("")
}

#[cfg(all(test, unit_test_group = "4"))]
mod scan_status_tests {
    use super::MediaFileScanStatus;

    #[test]
    fn a_scan_status_keeps_its_stored_code() {
        let codes: Vec<&str> = MediaFileScanStatus::NAMED
            .iter()
            .map(MediaFileScanStatus::code)
            .collect();
        assert_eq!(
            codes,
            [
                "pending",
                "scanned",
                "imported",
                "scan_failed",
                "review_required"
            ]
        );
        for status in MediaFileScanStatus::NAMED {
            assert_eq!(
                MediaFileScanStatus::from_stored(status.code().to_string()),
                status
            );
        }
        let unnamed = MediaFileScanStatus::from_stored("analyzing".to_string());
        assert_eq!(unnamed, MediaFileScanStatus::Other("analyzing".to_string()));
        assert_eq!(unnamed.code(), "analyzing");
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod viewer_redaction_tests {
    use super::{TitleMediaFile, file_name_only};

    #[test]
    fn file_name_only_handles_unix_windows_and_bare_paths() {
        assert_eq!(
            file_name_only("/media/movies/Sample Film (2001)/sample.mkv"),
            "sample.mkv"
        );
        assert_eq!(
            file_name_only(r"D:\media\shows\Sample Show\s01e01.mkv"),
            "s01e01.mkv"
        );
        assert_eq!(file_name_only(r"/mnt/share\mixed/sample.mkv"), "sample.mkv");
        assert_eq!(file_name_only("sample.mkv"), "sample.mkv");
        assert_eq!(file_name_only("/media/movies/"), "");
        assert_eq!(file_name_only(""), "");
    }

    #[test]
    fn redacted_for_viewer_keeps_file_name_and_clears_provenance() {
        let file = TitleMediaFile {
            id: "file-1".to_string(),
            title_id: "title-1".to_string(),
            file_path: "/media/movies/Sample Film (2001)/Sample.Film.2001.mkv".to_string(),
            original_file_path: Some("/downloads/complete/sample/sample.mkv".to_string()),
            size_bytes: 1_234,
            quality_label: Some("1080p".to_string()),
            resolution: Some("1080p".to_string()),
            release_group: Some("SAMPLEGRP".to_string()),
            scene_name: Some("Sample.Film.2001.1080p-SAMPLEGRP".to_string()),
            grabbed_release_title: Some("Sample.Film.2001.1080p-SAMPLEGRP".to_string()),
            indexer_source: Some("sample-indexer".to_string()),
            scoring_log: Some("[]".to_string()),
            acquisition_score: Some(42),
            release_hash: Some("abc123".to_string()),
            release_listing_json: Some("{}".to_string()),
            grabbed_at: Some("2026-01-01T00:00:00Z".to_string()),
            ..TitleMediaFile::default()
        };

        let redacted = file.clone().redacted_for_viewer();

        assert_eq!(redacted.file_path, "Sample.Film.2001.mkv");
        assert_eq!(redacted.original_file_path, None);
        assert_eq!(redacted.release_group, None);
        assert_eq!(redacted.scene_name, None);
        assert_eq!(redacted.grabbed_release_title, None);
        assert_eq!(redacted.indexer_source, None);
        assert_eq!(redacted.scoring_log, None);
        assert_eq!(redacted.acquisition_score, None);
        assert_eq!(redacted.release_hash, None);
        assert_eq!(redacted.release_listing_json, None);
        assert_eq!(redacted.grabbed_at, None);
        // Catalog facts a viewer may see are untouched.
        assert_eq!(redacted.id, file.id);
        assert_eq!(redacted.title_id, file.title_id);
        assert_eq!(redacted.size_bytes, file.size_bytes);
        assert_eq!(redacted.quality_label, file.quality_label);
        assert_eq!(redacted.resolution, file.resolution);
    }

    #[test]
    fn redacted_for_viewer_reduces_windows_paths_to_the_file_name() {
        let file = TitleMediaFile {
            file_path: r"E:\library\Sample Show\Season 01\s01e02.mkv".to_string(),
            ..TitleMediaFile::default()
        };
        assert_eq!(file.redacted_for_viewer().file_path, "s01e02.mkv");
    }
}

/// One episode-scoped file of a live episode read: the file as the read
/// decodes it (a [`TitleMediaFile`], or a [`MediaFileSummary`] from the
/// summary reads), its title-level role and the episodes it covers.
#[derive(Clone, Debug)]
pub struct EpisodeScopedMediaFile<F = TitleMediaFile> {
    pub media_file: F,
    pub title_role: crate::MediaFileRole,
    pub episode_ids: Vec<String>,
    pub primary_episode_ids: Vec<String>,
}

/// [`EpisodeScopedMediaFile`] carrying a [`MediaFileSummary`].
pub type EpisodeScopedMediaFileSummary = EpisodeScopedMediaFile<MediaFileSummary>;

impl From<EpisodeScopedMediaFile> for EpisodeScopedMediaFileSummary {
    fn from(file: EpisodeScopedMediaFile) -> Self {
        Self {
            media_file: MediaFileSummary::from(file.media_file),
            title_role: file.title_role,
            episode_ids: file.episode_ids,
            primary_episode_ids: file.primary_episode_ids,
        }
    }
}

/// A media file row as the summary reads return it: the row's identity,
/// ownership, placement, hashes and stored release facts, and nothing read
/// from its stored analysis, analysis attempt or source.
///
/// It is its own type, not a [`TitleMediaFile`] with fields left empty, so no
/// caller can read an unloaded analysis as an absent one. Every field holds
/// the value the full read gives the same row: the media facts and the
/// release labels the full read may replace with Arr evidence (resolution
/// and the parsed codecs and channels) are not here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaFileSummary {
    pub id: String,
    pub title_id: String,
    pub episode_id: Option<String>,
    pub series_movie_link_ids: Vec<String>,
    pub file_path: String,
    pub size_bytes: i64,
    /// See [`TitleMediaFile::announced_size_bytes`].
    pub announced_size_bytes: Option<i64>,
    pub role: crate::MediaFileRole,
    pub profile_slot: scryer_domain::ProfileSlot,
    pub source_signature_scheme: Option<String>,
    pub source_signature_value: Option<String>,
    pub content_hashes: Option<crate::location::model::PersistedContentHashes>,
    pub quality_label: Option<String>,
    pub scan_status: MediaFileScanStatus,
    pub created_at: String,
    pub scene_name: Option<String>,
    pub release_group: Option<String>,
    pub source_type: Option<String>,
    pub edition: Option<String>,
    pub acquisition_score: Option<i32>,
    pub indexer_source: Option<String>,
    pub grabbed_release_title: Option<String>,
    pub grabbed_at: Option<String>,
    pub original_file_path: Option<String>,
    pub release_hash: Option<String>,
}

/// What the subtitle Wanted list reads about one media file row: the row's
/// identity and placement, and the embedded subtitle and audio facts of its
/// analysis, with the Arr evidence fallback the full read applies. Each field
/// holds the value the full read gives the same row.
#[derive(Clone, Debug, Default)]
pub struct MediaFileSubtitleFacts {
    pub id: String,
    pub title_id: String,
    pub episode_id: Option<String>,
    /// The season and number of that episode, zero where it has none.
    pub position: crate::subtitles::missing::SubtitleMissingPosition,
    pub file_path: String,
    pub size_bytes: i64,
    pub container_format: Option<String>,
    pub audio_languages: Vec<String>,
    pub subtitle_languages: Vec<String>,
    pub subtitle_streams: Vec<crate::SubtitleStreamDetail>,
}

/// The subtitle facts of a fully read file; in-memory repositories answer
/// the subtitle facts read through it.
impl From<TitleMediaFile> for MediaFileSubtitleFacts {
    fn from(file: TitleMediaFile) -> Self {
        Self {
            id: file.id,
            title_id: file.title_id,
            episode_id: file.episode_id,
            // A full read holds no episode numbers.
            position: Default::default(),
            file_path: file.file_path,
            size_bytes: file.size_bytes,
            container_format: file.container_format,
            audio_languages: file.audio_languages,
            subtitle_languages: file.subtitle_languages,
            subtitle_streams: file.subtitle_streams,
        }
    }
}

/// The summary of a fully read file; in-memory repositories answer the
/// summary reads through it.
impl From<TitleMediaFile> for MediaFileSummary {
    fn from(file: TitleMediaFile) -> Self {
        Self {
            id: file.id,
            title_id: file.title_id,
            episode_id: file.episode_id,
            series_movie_link_ids: file.series_movie_link_ids,
            file_path: file.file_path,
            size_bytes: file.size_bytes,
            announced_size_bytes: file.announced_size_bytes,
            role: file.role,
            profile_slot: file.profile_slot,
            source_signature_scheme: file.source_signature_scheme,
            source_signature_value: file.source_signature_value,
            content_hashes: file.content_hashes,
            quality_label: file.quality_label,
            scan_status: file.scan_status,
            created_at: file.created_at,
            scene_name: file.scene_name,
            release_group: file.release_group,
            source_type: file.source_type,
            edition: file.edition,
            acquisition_score: file.acquisition_score,
            indexer_source: file.indexer_source,
            grabbed_release_title: file.grabbed_release_title,
            grabbed_at: file.grabbed_at,
            original_file_path: file.original_file_path,
            release_hash: file.release_hash,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DownloadHistoryPage {
    pub items: Vec<scryer_domain::DownloadQueueItem>,
    pub has_more: bool,
    pub total_count: usize,
    pub available_clients: Vec<DownloadClientFilterOption>,
}

/// What an operator's removal of one download may do with its files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadRemovalOptions {
    /// The download client can be asked to delete the download's files.
    pub delete_files_available: bool,
    /// Why the files cannot be deleted with the removal, when they cannot.
    pub delete_files_unavailable_reason: Option<crate::IntegrationReason>,
    /// Whether "delete the files" starts ticked: the download client's
    /// "remove completed" setting for the download's library and facet.
    pub delete_files_by_default: bool,
}

#[derive(Clone, Debug)]
pub struct DownloadQueuePage {
    pub items: Vec<scryer_domain::DownloadQueueItem>,
    pub has_more: bool,
    pub total_count: usize,
    pub available_clients: Vec<DownloadClientFilterOption>,
    pub revision: u64,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    pub ready: bool,
    pub stale: bool,
}

#[derive(Clone, Debug)]
pub struct DownloadImportPage {
    pub items: Vec<scryer_domain::DownloadQueueItem>,
    pub has_more: bool,
    pub total_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadClientFilterOption {
    pub client_id: String,
    pub client_name: String,
    pub client_type: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadDisplayState {
    Queued,
    Downloading,
    Paused,
    PostProcessing,
    Completed,
    ImportedSeeding,
    Failed,
    /// The client reports a recoverable problem; the row stays in the activity
    /// list with its message instead of being presented as a dead grab.
    Warning,
    Importing,
    ImportPending,
    ImportBlocked,
    ImportFailed,
    Ignored,
    Removing,
    RemoveFailed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadActivityFilter {
    All,
    Downloading,
    Queued,
    Paused,
    PostProcessing,
    Seeding,
    Warning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadImportFilter {
    /// Only explicitly dismissed warnings; not part of All or Attention.
    Dismissed,
    All,
    Attention,
    Importing,
    Pending,
    Blocked,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadHistoryFilter {
    All,
    Success,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DownloadHistorySortKey {
    Title,
    Client,
    Status,
    Progress,
    Size,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortDirection {
    Asc,
    Desc,
}

impl SortDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "asc" => Some(Self::Asc),
            "desc" => Some(Self::Desc),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleCatalogSortKey {
    Title,
    Library,
    Monitored,
    /// Quality of the title's own media: its primary files, else its best
    /// additional file.
    Quality,
    /// Name of the title's effective quality profile.
    Profile,
    Episodes,
    Status,
    Size,
    Added,
    Year,
    Runtime,
    Root,
    Popularity,
    MediaResolution,
    MediaHdr,
    MediaAudioCodec,
    RatingScryer,
    RatingImdb,
    RatingRottenTomatoes,
    RatingPopcornmeter,
    RatingMetacritic,
    RatingMetacriticUser,
    RatingLetterboxd,
    RatingTmdb,
    RatingTvdb,
    RatingTrakt,
    RatingMyanimelist,
    RatingAnilist,
    RatingAnidb,
    RatingMdblist,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleCatalogSort {
    pub key: TitleCatalogSortKey,
    pub direction: SortDirection,
    /// Effective profile names a `Profile` sort orders by. Resolved by the
    /// caller because they live in settings, not on the title rows.
    pub profile_names: Option<TitleCatalogProfileNames>,
    /// Last day an `Episodes` sort counts an episode as aired. Resolved by the
    /// caller from the application clock, so the sort agrees with the episode
    /// progress shown for the same titles.
    pub episodes_aired_through: Option<chrono::NaiveDate>,
    /// Lists the titles named exactly as the search ahead of its other matches,
    /// so the first page holds them however many titles match. Set only for a
    /// reader that asked for no order of its own; no effect without a search.
    pub exact_name_first: bool,
}

impl TitleCatalogSort {
    /// An order the reader chose, which a search leaves as it is.
    pub fn new(key: TitleCatalogSortKey, direction: SortDirection) -> Self {
        Self {
            key,
            direction,
            profile_names: None,
            episodes_aired_through: None,
            exact_name_first: false,
        }
    }
}

impl Default for TitleCatalogSort {
    /// The order of a reader that chose none: by title, the exact matches of a
    /// search first.
    fn default() -> Self {
        Self {
            exact_name_first: true,
            ..Self::new(TitleCatalogSortKey::Title, SortDirection::Asc)
        }
    }
}

/// Quality-profile names by the scopes a title's effective profile resolves
/// through, most specific first: the title's own override, its library's
/// default, its facet's default, then the global default.
///
/// Only profiles that exist are present, so an override naming a deleted
/// profile falls through to the next scope.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleCatalogProfileNames {
    /// Lowercased profile id to profile name.
    pub by_profile_id: BTreeMap<String, String>,
    /// Library id to the name of that library's default profile.
    pub by_library_id: BTreeMap<String, String>,
    /// Facet (`MediaFacet::as_str`) to the name of that facet's default profile.
    pub by_facet: BTreeMap<String, String>,
    pub global: Option<String>,
}

impl TitleCatalogProfileNames {
    /// The name of `title`'s effective quality profile.
    pub fn name_for(&self, title: &Title) -> Option<&str> {
        self.name_for_scopes(
            title.options.quality_profile_id.as_deref(),
            &title.library_id,
            &title.facet,
        )
    }

    /// The name of the effective quality profile of a title with this profile
    /// of its own, in this library and facet.
    pub fn name_for_scopes(
        &self,
        quality_profile_id: Option<&str>,
        library_id: &str,
        facet: &scryer_domain::MediaFacet,
    ) -> Option<&str> {
        let override_name = quality_profile_id
            .map(|profile_id| profile_id.trim().to_ascii_lowercase())
            .filter(|profile_id| !profile_id.is_empty())
            .and_then(|profile_id| self.by_profile_id.get(&profile_id));
        override_name
            .or_else(|| self.by_library_id.get(library_id))
            .or_else(|| self.by_facet.get(facet.as_str()))
            .or(self.global.as_ref())
            .map(String::as_str)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TitleCatalogFilter {
    pub monitored: Option<bool>,
    pub content_statuses: Vec<TitleCatalogContentStatus>,
    pub root_folder_ids: Vec<String>,
    pub genre_tag_keys: Vec<String>,
    pub theme_tag_keys: Vec<String>,
    /// Normalized user-tag labels, matched any-of against the title's labels. These
    /// are registry labels, not the SMG-derived canonical keys the two
    /// `*_tag_keys` lists above carry.
    pub user_tags: Vec<String>,
    pub minimum_year: Option<i32>,
    pub maximum_year: Option<i32>,
    pub minimum_rating: Option<f64>,
    /// Restrict results to these file-presence states, any-of; an empty list keeps
    /// every title.
    ///
    /// Presence is a fact about the library, not a judgement about acquisition: it
    /// reads the same on-disk notion of a primary file that the size column already
    /// counts, so a file parked for review counts as present here and as needing
    /// attention in [`Self::needs_attention`]. Any-of rather than one-of because the
    /// states are toggles an operator combines: "missing or partial" is the useful
    /// question when looking for work.
    pub presences: Vec<TitleCatalogPresence>,
    /// `Some(true)` keeps titles holding a file whose scan failed or that needs
    /// review, `Some(false)` keeps the titles holding none, and `None` keeps both.
    pub needs_attention: Option<bool>,
    /// Restrict results to these title ids; an empty list keeps every title. A
    /// client refreshing a few titles under its active filters asks for just
    /// those rather than reloading the whole list.
    pub title_ids: Vec<String>,
    /// Keep only titles holding a stored release date that may fall inside
    /// this window; `None` keeps every title. A pre-filter, not a decision:
    /// it may keep titles whose dates turn out not to matter, never the
    /// reverse. Implementations that cannot evaluate it may ignore it.
    pub release_date_window: Option<TitleReleaseDateWindow>,
    /// The finer conditions a catalog's filter panel builds. All of them are
    /// combined with AND, with each other and with the fields above.
    pub conditions: TitleCatalogConditions,
}

/// Conditions on stored title, metadata and file data, ANDed together.
///
/// Within one multi-value condition the included values are any-of and every
/// excluded value must be absent. Only the ratings may be combined any-of,
/// through [`Self::ratings_match_any`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TitleCatalogConditions {
    pub exclude_genre_tag_keys: Vec<String>,
    pub exclude_theme_tag_keys: Vec<String>,
    /// Normalized user-tag labels a title must not carry.
    pub exclude_user_tags: Vec<String>,
    pub exclude_content_statuses: Vec<TitleCatalogContentStatus>,
    pub ratings: Vec<TitleCatalogRatingCondition>,
    /// `true` keeps a title that passes any rating condition, `false` one that
    /// passes all of them.
    pub ratings_match_any: bool,
    /// `true` lets a title without a rating from a condition's source pass that
    /// condition; `false` fails it.
    pub ratings_keep_unrated: bool,
    pub values: Vec<TitleCatalogValueCondition>,
    pub dates: Vec<TitleCatalogDateCondition>,
    pub texts: Vec<TitleCatalogTextCondition>,
    pub numbers: Vec<TitleCatalogNumberCondition>,
    pub seasons_monitored: Vec<TitleCatalogMonitoredShare>,
    pub episodes_monitored: Vec<TitleCatalogMonitoredShare>,
    /// `Some(true)` keeps series with a monitored, numbered season that holds
    /// no episode file at all; `Some(false)` keeps the rest.
    pub has_missing_season: Option<bool>,
    /// The day relative date conditions count from. `None` reads today's UTC
    /// date at query time.
    pub today: Option<chrono::NaiveDate>,
    /// The viewer's clock offset from UTC in minutes, east positive. Days in
    /// date conditions are the viewer's: [`Self::stamp_today`] takes today in
    /// this offset, and the added date, a stored instant, is compared with
    /// the instants the viewer's days start at. Date-only fields compare as
    /// days. `0` is UTC.
    pub utc_offset_minutes: i32,
    /// Each scope's effective quality profile id, lowercased, for a quality
    /// profile condition. Resolved by the application; a store given a
    /// quality profile condition without it matches no title on that
    /// condition's include side.
    pub quality_profile_ids: Option<TitleCatalogProfileNames>,
}

impl TitleCatalogConditions {
    pub fn is_empty(&self) -> bool {
        let Self {
            exclude_genre_tag_keys,
            exclude_theme_tag_keys,
            exclude_user_tags,
            exclude_content_statuses,
            ratings,
            ratings_match_any: _,
            ratings_keep_unrated: _,
            values,
            dates,
            texts,
            numbers,
            seasons_monitored,
            episodes_monitored,
            has_missing_season,
            today: _,
            utc_offset_minutes: _,
            quality_profile_ids: _,
        } = self;
        exclude_genre_tag_keys.is_empty()
            && exclude_theme_tag_keys.is_empty()
            && exclude_user_tags.is_empty()
            && exclude_content_statuses.is_empty()
            && ratings.is_empty()
            && values.is_empty()
            && dates.is_empty()
            && texts.is_empty()
            && numbers.is_empty()
            && seasons_monitored.is_empty()
            && episodes_monitored.is_empty()
            && has_missing_season.is_none()
    }

    /// The viewer's clock, from [`Self::utc_offset_minutes`]. An offset no
    /// clock has reads UTC.
    pub fn viewer_offset(&self) -> chrono::FixedOffset {
        chrono::FixedOffset::east_opt(self.utc_offset_minutes.saturating_mul(60))
            .unwrap_or_else(|| chrono::FixedOffset::east_opt(0).expect("UTC is an offset"))
    }

    /// The instant the viewer's `day` starts at, in UTC.
    pub fn viewer_day_start(&self, day: chrono::NaiveDate) -> chrono::DateTime<chrono::Utc> {
        let midnight = day.and_time(chrono::NaiveTime::MIN);
        (midnight - self.viewer_offset()).and_utc()
    }

    /// Fixes the day relative conditions count from to the viewer's date at
    /// `now`, the application clock, when any condition is set and no day was
    /// given. Dates, episode progress and missing seasons all read it.
    pub fn stamp_today(&mut self, now: chrono::DateTime<chrono::Utc>) {
        if self.today.is_none() && !self.is_empty() {
            self.today = Some(now.with_timezone(&self.viewer_offset()).date_naive());
        }
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod title_catalog_conditions_tests {
    use super::*;

    #[test]
    fn every_condition_family_reads_the_application_clock() {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();
        let now = today.and_hms_opt(12, 0, 0).unwrap().and_utc();
        let cases = [
            TitleCatalogConditions {
                numbers: vec![TitleCatalogNumberCondition {
                    field: TitleCatalogNumberField::EpisodeProgress,
                    comparison: TitleCatalogNumberComparison::AtLeast(50.0),
                }],
                ..Default::default()
            },
            TitleCatalogConditions {
                has_missing_season: Some(true),
                ..Default::default()
            },
        ];
        for mut conditions in cases {
            conditions.stamp_today(now);
            assert_eq!(conditions.today, Some(today), "{conditions:?}");
        }

        let mut empty = TitleCatalogConditions::default();
        empty.stamp_today(now);
        assert_eq!(empty.today, None, "no condition needs a day");

        let given = chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        let mut fixed = TitleCatalogConditions {
            has_missing_season: Some(false),
            today: Some(given),
            ..Default::default()
        };
        fixed.stamp_today(now);
        assert_eq!(fixed.today, Some(given), "a given day stays");
    }

    #[test]
    fn today_and_day_starts_are_the_viewers() {
        // 03:30 UTC on 2 December is still 1 December at UTC-7 and already
        // 2 December at UTC+9.
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 2)
            .unwrap()
            .and_hms_opt(3, 30, 0)
            .unwrap()
            .and_utc();
        let stamped = |utc_offset_minutes: i32| {
            let mut conditions = TitleCatalogConditions {
                has_missing_season: Some(true),
                utc_offset_minutes,
                ..Default::default()
            };
            conditions.stamp_today(now);
            conditions
        };
        let day = |d: u32| chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        assert_eq!(stamped(0).today, Some(day(2)));
        assert_eq!(stamped(-420).today, Some(day(1)));
        assert_eq!(stamped(540).today, Some(day(2)));

        let instant = |d: u32, h: u32| {
            chrono::NaiveDate::from_ymd_opt(2026, 12, d)
                .unwrap()
                .and_hms_opt(h, 0, 0)
                .unwrap()
                .and_utc()
        };
        assert_eq!(stamped(0).viewer_day_start(day(2)), instant(2, 0));
        // The viewer's 2 December starts at 07:00 UTC at UTC-7 ...
        assert_eq!(stamped(-420).viewer_day_start(day(2)), instant(2, 7));
        // ... and at 15:00 UTC on 1 December at UTC+9.
        assert_eq!(stamped(540).viewer_day_start(day(2)), instant(1, 15));
    }
}

/// One rating source compared on its own scale.
#[derive(Clone, Debug, PartialEq)]
pub struct TitleCatalogRatingCondition {
    /// Canonical source name, as [`crate::lists::rating_source`] returns it.
    pub source: String,
    /// Normalized source spellings stored ratings may carry for this source.
    pub source_aliases: Vec<String>,
    /// The source's full scale, such as 10 for IMDb or 100 for Metacritic.
    pub scale: f64,
    pub comparison: TitleCatalogNumberComparison,
    pub minimum_votes: Option<i64>,
}

/// A numeric comparison. Bounds are inclusive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TitleCatalogNumberComparison {
    AtLeast(f64),
    AtMost(f64),
    Exactly(f64),
    Between(f64, f64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleCatalogValueCondition {
    pub field: TitleCatalogValueField,
    /// Any-of. Empty keeps every title.
    pub include: Vec<String>,
    /// None-of.
    pub exclude: Vec<String>,
}

/// The most distinct values one value-options read returns.
pub const TITLE_CATALOG_VALUE_OPTION_LIMIT: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleCatalogValueField {
    OriginalLanguage,
    Country,
    Studio,
    Network,
    AgeRating,
    MinimumAvailability,
    /// Effective quality profile ids. The application resolves the profile
    /// scopes before the store sees the condition.
    QualityProfile,
    ReleaseGroup,
    Resolution,
    HdrFormat,
    AudioCodec,
}

impl TitleCatalogValueField {
    pub const ALL: [Self; 11] = [
        Self::OriginalLanguage,
        Self::Country,
        Self::Studio,
        Self::Network,
        Self::AgeRating,
        Self::MinimumAvailability,
        Self::QualityProfile,
        Self::ReleaseGroup,
        Self::Resolution,
        Self::HdrFormat,
        Self::AudioCodec,
    ];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleCatalogDateCondition {
    pub kind: TitleCatalogDateKind,
    pub range: TitleCatalogDateRange,
    /// Keep the titles the range does not match instead.
    pub negate: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleCatalogDateKind {
    /// Any stored release date: first aired, digital, and every movie release
    /// date list.
    Release,
    DigitalRelease,
    FirstAired,
    /// Any episode's air date.
    EpisodeAired,
    Added,
}

/// Inclusive day ranges. Relative ranges count from
/// [`TitleCatalogConditions::today`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TitleCatalogDateRange {
    /// Today through today plus the days.
    Next(u32),
    /// Today minus the days through today.
    Last(u32),
    Before(chrono::NaiveDate),
    After(chrono::NaiveDate),
    Between(chrono::NaiveDate, chrono::NaiveDate),
}

impl TitleCatalogDateRange {
    /// Inclusive first and last day, `None` for an open side.
    pub fn bounds(
        &self,
        today: chrono::NaiveDate,
    ) -> (Option<chrono::NaiveDate>, Option<chrono::NaiveDate>) {
        let shift = |days: u32| chrono::Days::new(u64::from(days));
        match self {
            Self::Next(days) => (Some(today), today.checked_add_days(shift(*days))),
            Self::Last(days) => (today.checked_sub_days(shift(*days)), Some(today)),
            Self::Before(day) => (None, day.pred_opt()),
            Self::After(day) => (day.succ_opt(), None),
            Self::Between(first, last) => (Some(*first), Some(*last)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleCatalogTextCondition {
    pub field: TitleCatalogTextField,
    pub operator: TitleCatalogTextOperator,
    pub value: String,
    /// Keep the titles the operator does not match instead.
    pub negate: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleCatalogTextField {
    Title,
    Path,
    ReleaseGroup,
    FileName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleCatalogTextOperator {
    Contains,
    StartsWith,
    EndsWith,
    Equals,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TitleCatalogNumberCondition {
    pub field: TitleCatalogNumberField,
    pub comparison: TitleCatalogNumberComparison,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleCatalogNumberField {
    /// Bytes of the title's live primary files.
    SizeOnDisk,
    RuntimeMinutes,
    /// Numbered seasons, specials left out.
    SeasonCount,
    /// Episodes on disk over episodes expected, as a percentage.
    EpisodeProgress,
    /// Bytes of live primary files over the episodes they cover.
    AverageEpisodeSize,
    /// The minimum age the title's content ratings imply: the US rating's,
    /// else the first rating that gives one.
    MinimumAge,
    /// The title's US certification placed on the 0–4 ladder of
    /// `scryer_rules::request::certification_rank_for_label`. A title whose
    /// certification is off the ladder has no level.
    CertificationLevel,
}

/// What the calendar can be narrowed to beyond its dates and libraries.
///
/// A read-side view only: it never changes what the calendar feed holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalendarFilter {
    /// Conditions on each entry's title, the ones the catalog takes.
    pub title: TitleCatalogFilter,
    /// Entry kinds to keep, any-of. Empty keeps every kind.
    pub kinds: Vec<CalendarEntryKind>,
    /// Entry kinds to drop.
    pub exclude_kinds: Vec<CalendarEntryKind>,
    /// Conditions on an episode's own title, ANDed. A movie has no episode
    /// title, so it passes only negated conditions.
    pub episode_title: Vec<CalendarTextCondition>,
}

impl CalendarFilter {
    pub fn is_empty(&self) -> bool {
        self.title == TitleCatalogFilter::default()
            && self.kinds.is_empty()
            && self.exclude_kinds.is_empty()
            && self.episode_title.is_empty()
    }

    /// Whether a movie entry passes the kind and episode-title conditions.
    /// Movies carry no episode kind, so any kind to keep drops them.
    pub fn keeps_movie_entries(&self) -> bool {
        self.kinds.is_empty() && self.episode_title.iter().all(|condition| condition.negate)
    }
}

/// What kind of episode a calendar entry is, from the stored season and
/// episode numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarEntryKind {
    /// Season 1, episode 1.
    SeriesPremiere,
    /// Episode 1 of a numbered season.
    SeasonPremiere,
    /// The last stored episode of a numbered season, once a later season
    /// has an episode or the title has ended.
    SeasonFinale,
    /// An episode of season 0.
    Special,
}

/// A text match on a calendar entry's episode title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarTextCondition {
    pub operator: TitleCatalogTextOperator,
    pub value: String,
    /// Keep the entries the operator does not match instead.
    pub negate: bool,
}

/// How much of a series is monitored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleCatalogMonitoredShare {
    All,
    Some,
    None,
}

/// Inclusive `YYYY-MM-DD` bounds on the release dates a title stores: the
/// legacy `first_aired` and `digital_release_date` columns and every date list
/// of the movie release dates. A missing bound leaves that side open.
///
/// A stored date is kept when its leading `YYYY-MM-DD` falls inside the
/// bounds. A stored value without that leading form, but not blank, is kept
/// too, since the store cannot read it the way the availability rules do.
/// The bounds therefore have to absorb what reading can move a date by: an
/// RFC 3339 timestamp's offset moves its UTC day by at most one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleReleaseDateWindow {
    pub earliest: Option<String>,
    pub latest: Option<String>,
}

/// How much of a title is on disk.
///
/// The three states partition the catalogue: every title in scope is exactly one of
/// them, which is what lets the counts add up to the titles the operator is looking
/// at. Whether acquisition is searching for what is absent is the Wanted page's
/// question, and answering it here would mean restating acquisition policy in a
/// second place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleCatalogPresence {
    /// Nothing usable is on disk: no live file of any role.
    Missing,
    /// Something is on disk and the run is not finished: a live file, and at least
    /// one monitored episode that has aired without a primary one.
    ///
    /// A movie holds a single file, so it is never partial.
    Partial,
    /// Everything monitored is on disk: a live file, and no monitored episode that
    /// has aired without a primary one. A movie whose only file is an alternate
    /// cut recorded as Additional counts here.
    ///
    /// Episodes nobody monitors, and ones that have not aired yet, are not outstanding
    /// work, so a title holding an unmonitored backlog or waiting on an announced
    /// season still counts as complete.
    Complete,
}

/// A registry row plus how many titles currently carry its label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleTagDefinitionSummary {
    pub definition: scryer_domain::TitleTagDefinition,
    pub title_count: u64,
    /// Series movies carrying the label. Counted separately from `title_count`
    /// because a series movie is a link row rather than a title: the two are
    /// different objects an operator manages in different places, and summing
    /// them would claim a rename touched titles it never saw.
    pub series_movie_count: u64,
}

/// How much membership a registry write moved, per owner kind.
///
/// Titles and series-movie links are two independent bags, so a rename that
/// rewrote one and not the other has to be able to say so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TitleTagMembershipCounts {
    pub titles: u64,
    pub series_movies: u64,
}

/// What a rename or delete actually rewrote.
///
/// `titles` and `delay_profiles` are rewrites the operation performed — as is
/// the rewrite of pending requests' policy tags, which is not counted here
/// because an approver's queue is not a place the operator has to go and fix
/// anything. The last four are references it found and deliberately did *not*
/// rewrite: Rego revisions are immutable and managed tag filters are SMG-owned,
/// so a rule that named the old label stops matching rather than silently
/// changing meaning.
///
/// The four reference counts are kept apart rather than summed so the warning
/// can name what the operator has to go and look at: a lifecycle rule, a
/// release rule, a request rule, or a managed pack's tag filter are four
/// different places.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleTagRewriteCounts {
    pub titles: u64,
    /// Series-movie links rewritten. A second membership bag, so a rename that
    /// touched no title can still have touched series movies.
    pub series_movies: u64,
    pub delay_profiles: u64,
    pub lifecycle_rule_sets: u64,
    pub release_rule_sets: u64,
    /// Release rule sets whose managed `tag_filter` list carries the label.
    /// A managed pack can appear here and in `release_rule_sets` at once; the
    /// two answer different questions.
    pub managed_tag_filters: u64,
    /// Request rule sets whose current revision emits the label. Their tags
    /// land on the title an approval creates, so a rename leaves the rule
    /// emitting a label nothing defines and the tag simply stops appearing.
    pub request_rule_sets: u64,
}

/// Outcome of a registry rename/describe: the row as it now stands, and what
/// the write touched or merely noticed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleTagDefinitionUpdate {
    pub definition: scryer_domain::TitleTagDefinition,
    pub counts: TitleTagRewriteCounts,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleCatalogTagFilterOption {
    pub key: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleCatalogFilterOptions {
    pub genres: Vec<TitleCatalogTagFilterOption>,
    pub tags: Vec<TitleCatalogTagFilterOption>,
    pub minimum_year: Option<i32>,
    pub maximum_year: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleCatalogContentStatus {
    Continuing,
    Ended,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TitleCatalogAggregates {
    pub total_count: bool,
    pub filter_counts: bool,
    /// Also count the file states (missing, partial, complete, needs attention)
    /// when `filter_counts` is set; they are zero otherwise.
    pub file_state_counts: bool,
    pub managed_bytes: bool,
}

/// The bytes of a library's tracked media files: the figure the library's
/// unfiltered catalog reports as its managed bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryManagedBytes {
    pub library_id: String,
    pub managed_bytes: i64,
}

/// The bytes of a library's tracked media files whose titles record one root
/// folder. A library's rows add up to its [`LibraryManagedBytes`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryRootManagedBytes {
    pub library_id: String,
    /// The root folder the titles record; `None` when they record none.
    pub root_folder_id: Option<String>,
    pub managed_bytes: i64,
}

#[derive(Clone, Debug)]
pub struct TitleCatalogResult {
    pub items: Vec<Title>,
    pub limit: usize,
    pub offset: usize,
    pub has_more: bool,
    pub total_count: usize,
    pub filter_counts: TitleCatalogFilterCounts,
    /// Exact managed media bytes for the authorized facet/library scope.
    /// This deliberately ignores catalog search and filter state.
    pub managed_bytes: i64,
}

#[derive(Clone, Debug, Default)]
pub struct TitleCatalogFilterCounts {
    pub all: usize,
    pub monitored: usize,
    pub unmonitored: usize,
    pub continuing: usize,
    pub ended: usize,
    /// Titles with nothing on disk, counted inside the other active filters.
    pub missing: usize,
    /// Titles with something on disk and a run still unfinished.
    pub partial: usize,
    /// Titles with everything monitored on disk.
    pub complete: usize,
    /// Titles holding a file whose scan failed or that needs review.
    pub needs_attention: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DownloadHistorySort {
    pub key: DownloadHistorySortKey,
    pub direction: SortDirection,
}

#[derive(Clone, Debug)]
pub struct FixTitleMatchResult {
    pub title: scryer_domain::Title,
    pub hydrated: bool,
    pub library_scan: Option<LibraryScanSummary>,
    pub warnings: Vec<String>,
}

/// What an episode-file reassignment did. Every list is sorted.
#[derive(Clone, Debug)]
pub struct ReassignEpisodeFileResult {
    /// The file as stored now: its new path and links.
    pub file: TitleMediaFile,
    pub previous_path: String,
    /// Episodes the file served before.
    pub previous_episode_ids: Vec<String>,
    /// Episodes the file serves now, as their primary file.
    pub episode_ids: Vec<String>,
    /// Files that were primary for a target episode and are now additional.
    pub demoted_file_ids: Vec<String>,
    /// Always empty: a reassignment promotes no other file. Kept for clients of
    /// earlier releases.
    pub promoted_file_ids: Vec<String>,
}

/// What a move of one media file to another quality profile of its title did.
#[derive(Clone, Debug)]
pub struct MoveMediaFileProfileResult {
    /// The file as stored now: its quality profile, role and path.
    pub file: TitleMediaFile,
    pub previous_path: String,
    pub previous_profile_slot: scryer_domain::ProfileSlot,
    /// Whether the file serves as a primary file under its new quality
    /// profile. It arrives additional where that profile already had one.
    pub arrived_as_primary: bool,
    /// Whether the file was a primary file under the quality profile it left.
    /// Nothing takes its place there, so that profile wants the file again.
    pub left_primary: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PendingImportCounts {
    pub movie: i64,
    pub series: i64,
    pub anime: i64,
}

/// Every number the navigation badges show, for one actor.
///
/// Answered from the cached badge facts rather than from the stores, but for
/// one query while a drive holds a disc: the web polls this every 30 seconds
/// per open tab.
#[derive(Clone, Debug, Default)]
pub struct NavigationBadgeCounts {
    pub pending_imports: PendingImportCounts,
    pub pending_media_requests: MediaRequestCounts,
    pub activity_import_count: i64,
    pub plugin_update_count: i64,
    pub plugin_blocked_count: i64,
    /// Drives of connected workers that hold a film or series disc with no
    /// open and no finished import.
    pub optical_discs_waiting_count: i64,
}

#[derive(Clone, Debug, Default)]
pub struct MediaRequestCounts {
    pub movie: i64,
    pub series: i64,
    pub anime: i64,
}

/// Everyone linked to one title through the media requests that created it,
/// and when the earliest of those requests was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleRequesters {
    /// Submitters first, in request order, then everyone who joined them in
    /// the order they did, deduped keeping the first appearance.
    pub user_ids: Vec<String>,
    /// `created_at` of the oldest request that created the title.
    pub first_requested_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingImportStatus {
    #[default]
    Pending,
    Ignored,
}

impl PendingImportStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Ignored => "ignored",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "pending" => Some(Self::Pending),
            "ignored" => Some(Self::Ignored),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingImportSearchAttempt {
    pub query: String,
    pub result_count: usize,
    pub top_results: Vec<String>,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingImportItem {
    pub id: String,
    pub library_id: String,
    pub library_slug: Option<String>,
    pub facet: scryer_domain::MediaFacet,
    pub status: PendingImportStatus,
    pub title_id: Option<String>,
    pub title_name: Option<String>,
    pub title_slug: Option<String>,
    pub title_folder_path: Option<String>,
    pub display_name: String,
    pub path: String,
    pub folder_path: Option<String>,
    pub query: String,
    pub year_hint: Option<i32>,
    pub reason: crate::StoredPendingImportReason,
    /// Coarse bucket derived from `reason`, for UI grouping and filtering.
    pub reason_class: PendingImportReasonClass,
    pub search_attempts: Vec<PendingImportSearchAttempt>,
    /// Size of the pending file: the size the scanner persisted, else a
    /// filesystem stat taken while assembling the page. `None` when the item is
    /// a folder or the file is no longer readable.
    pub size_bytes: Option<i64>,
    pub created_at: String,
}

/// Coarse classification of why an item is awaiting import resolution.
///
/// The free-text `reason` stays the authoritative scanner code; this is the
/// stable bucket the dashboard groups by, so new scanner codes land in
/// [`PendingImportReasonClass::Other`] instead of breaking the API.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PendingImportReasonClass {
    /// Metadata lookup returned no candidates at all.
    Unmatched,
    /// Candidates were returned but none could be accepted automatically.
    Ambiguous,
    /// The file's media metadata could not be read, so quality is unknown.
    QualityUnknown,
    /// Any other scanner reason code.
    #[default]
    Other,
}

impl PendingImportReasonClass {
    /// Bucket a scanner `reason_code`. Unknown codes classify as
    /// [`PendingImportReasonClass::Other`] rather than erroring, so the scanner
    /// can add codes without a coordinated API change.
    pub fn from_reason_code(reason_code: &str) -> Self {
        crate::PendingImportReason::parse(reason_code.trim()).map_or(Self::Other, Self::from_reason)
    }

    /// Bucket a reason the scanner knows.
    pub fn from_reason(reason: crate::PendingImportReason) -> Self {
        use crate::{LibraryScanReason, PendingImportReason};
        match reason {
            // A lookup ran and produced nothing to choose from.
            // An unresolved id lookup is the same outcome for a folder that
            // carries an external id: the id-anchored lookup came back empty
            // and there is no title-text fallback to widen it.
            PendingImportReason::Scan(
                LibraryScanReason::NoMetadataSearchResults
                | LibraryScanReason::NoMetadataMatch
                | LibraryScanReason::MetadataIdLookupUnresolved
                | LibraryScanReason::EpisodeLookupFailed,
            ) => Self::Unmatched,
            // A lookup produced candidates but none could be accepted.
            PendingImportReason::Scan(LibraryScanReason::NoAcceptableMetadataMatch) => {
                Self::Ambiguous
            }
            // Media analysis failed, so the file's quality is unknown.
            PendingImportReason::Scan(LibraryScanReason::SkippedFileMetadataUnreadable) => {
                Self::QualityUnknown
            }
            // Parse and ownership problems rather than match outcomes.
            PendingImportReason::Scan(
                LibraryScanReason::SkippedUnusableTitleEvidence
                | LibraryScanReason::InvalidTitleBoundary
                | LibraryScanReason::TitleAlreadyOwnsAnotherFolder
                | LibraryScanReason::InvalidTitleFolderOwnership
                | LibraryScanReason::FolderOwnershipChangedByUser
                | LibraryScanReason::LibraryLayoutChoiceRequired
                | LibraryScanReason::MetadataSearchFailed
                | LibraryScanReason::TitleCreateFromSearchFailed
                | LibraryScanReason::TitleFolderBoundaryUnresolved
                | LibraryScanReason::EpisodeIdentityMissing
                | LibraryScanReason::AnimeNumberingAmbiguous
                | LibraryScanReason::UnresolvedPackScope
                | LibraryScanReason::SeriesMovieAmbiguous,
            ) => Self::Other,
            // A folder still held for the gateway's answer has not failed to
            // match; any other anime id has no series behind it.
            PendingImportReason::AnimeId(reason) if reason.is_held() => Self::Other,
            PendingImportReason::AnimeId(_) => Self::Unmatched,
            PendingImportReason::LinkedFolder(_) => Self::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unmatched => "unmatched",
            Self::Ambiguous => "ambiguous",
            Self::QualityUnknown => "quality_unknown",
            Self::Other => "other",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PendingImportConnection {
    pub total: i64,
    pub items: Vec<PendingImportItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingImportBindingFilePreview {
    pub file_path: String,
    pub file_name: String,
    pub size_bytes: i64,
    pub parsed_season: Option<u32>,
    pub parsed_episodes: Vec<u32>,
    pub parsed_absolute_numbers: Vec<u32>,
    pub suggested_episode_ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct PendingImportBindingPreview {
    pub title: scryer_domain::Title,
    pub file: PendingImportBindingFilePreview,
    pub available_episodes: Vec<scryer_domain::Episode>,
}

/// One metadata candidate offered for a pending import, plus the id of the
/// title in the same library and facet that already carries that candidate's
/// identity (when there is one). Only the pending-import search populates the
/// annotation; every other metadata-search surface leaves it `None`.
#[derive(Clone, Debug)]
pub struct PendingImportTitleSearchItem {
    pub item: RichMetadataSearchItem,
    pub existing_title_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ResolvePendingImportResult {
    pub title: scryer_domain::Title,
    pub created: bool,
    pub library_scan: Option<LibraryScanSummary>,
    pub metadata_hydration_state: AddTitleHydrationState,
}

#[derive(Clone, Debug)]
pub struct IgnorePendingImportResult {
    pub id: String,
    pub status: PendingImportStatus,
}

/// Each requested pending import, ignored or refused, in request order.
#[derive(Debug)]
pub struct IgnorePendingImportsResult {
    pub ignored: Vec<IgnorePendingImportResult>,
    /// The id as requested and why it was not ignored: the same error
    /// ignoring it alone would have returned.
    pub failed: Vec<(String, crate::AppError)>,
}

#[derive(Clone, Debug)]
pub struct CancelLibraryScanResult {
    pub session_id: String,
    pub accepted: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcquisitionScopeStatus {
    #[default]
    Wanted,
    Grabbed,
    Paused,
    Completed,
}

impl AcquisitionScopeStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wanted => "wanted",
            Self::Grabbed => "grabbed",
            Self::Paused => "paused",
            Self::Completed => "completed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "wanted" => Some(Self::Wanted),
            "grabbed" => Some(Self::Grabbed),
            "paused" => Some(Self::Paused),
            "completed" => Some(Self::Completed),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct AcquisitionScopeGrabTransition {
    pub id: String,
    pub last_search_at: Option<String>,
    pub grabbed_release: String,
}

#[derive(Clone, Debug)]
pub struct AcquisitionScopeCompleteTransition {
    pub id: String,
    pub last_search_at: Option<String>,
    pub grabbed_release: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AcquisitionScopePauseTransition {
    pub id: String,
    pub last_search_at: Option<String>,
    pub grabbed_release: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryScanUnmatchedSearchAttempt {
    pub query: String,
    pub result_count: usize,
    pub top_results: Vec<String>,
    /// Which of the results are adult titles. Attempts stored before this was
    /// recorded read as holding none.
    #[serde(default, skip_serializing_if = "AdultSearchResults::is_empty")]
    pub adult_results: AdultSearchResults,
}

/// The adult titles among one search's results.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdultSearchResults {
    /// How many of all the results are adult.
    pub count: usize,
    /// Positions of the adult ones in the attempt's `top_results`.
    pub top_results: Vec<usize>,
}

impl AdultSearchResults {
    fn is_empty(&self) -> bool {
        self.count == 0 && self.top_results.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryScanUnmatchedItem {
    pub id: String,
    pub library_id: String,
    pub facet: scryer_domain::MediaFacet,
    pub status: PendingImportStatus,
    pub title_id: Option<String>,
    pub scan_session_id: String,
    pub scan_root: String,
    pub item_path: String,
    pub display_name: String,
    pub query: String,
    pub year_hint: Option<i32>,
    pub reason_code: crate::StoredPendingImportReason,
    pub error_message: Option<String>,
    pub search_attempts: Vec<LibraryScanUnmatchedSearchAttempt>,
    /// Size of the unmatched file when the scanner knew it. `None` for
    /// folder-shaped items and for rows recorded before the column existed;
    /// readers fall back to a filesystem stat rather than backfilling.
    pub size_bytes: Option<i64>,
    /// For a refused linked folder conversion, the targets its links read
    /// when it was refused, so a later refresh can tell whether a link was
    /// pointed elsewhere since. `None` for every other item.
    pub linked_target: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Per-scope acquisition state. A row exists because something
/// *happened* to the scope — a search recorded decisions, a release was
/// grabbed or went pending, the user paused it — never because a sweep
/// materialized it. What to search is the derived target set
/// (`AcquisitionTarget`); this is the ledger of grabs, scores, and user
/// intent layered on top of it. `last_search_at` is state, not cadence: it
/// feeds the upgrade cooldown and failed-grab staleness checks. The persisted
/// table may still be named `wanted_items`; do not treat that legacy storage
/// name as permission to seed target-truth rows.
#[derive(Clone, Debug)]
pub struct AcquisitionScopeState {
    pub id: String,
    pub title_id: String,
    pub title_name: Option<String>,
    pub title_slug: Option<String>,
    pub title_facet: Option<String>,
    pub library_id: Option<String>,
    pub library_name: Option<String>,
    pub library_slug: Option<String>,
    pub episode_id: Option<String>,
    pub collection_id: Option<String>,
    pub series_movie_link_id: Option<String>,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub media_type: String,
    pub last_search_at: Option<String>,
    pub status: AcquisitionScopeStatus,
    pub grabbed_release: Option<String>,
    /// The bar this scope's landed file sets, resolved from the library rather
    /// than stored. `None` when nothing occupies the scope.
    pub landed_bar: Option<i32>,
    pub latest_release_decision: Option<ReleaseDecision>,
    pub mismatch_recovery_eligible: bool,
    /// The quality profile this scope is wanted under; the main one for every
    /// row written before titles could keep more than one.
    pub profile_slot: scryer_domain::ProfileSlot,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug)]
pub struct ReleaseDecision {
    pub id: String,
    pub wanted_item_id: String,
    pub title_id: String,
    pub release_title: String,
    pub release_url: Option<String>,
    pub release_size_bytes: Option<i64>,
    pub decision_code: String,
    pub candidate_score: i32,
    pub current_score: Option<i32>,
    pub score_delta: Option<i32>,
    pub explanation_json: Option<crate::ReleaseDecisionExplanation>,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct DecisionCodeCount {
    pub code: String,
    pub count: i64,
}

#[derive(Clone, Debug)]
pub struct WantedStatusCount {
    pub status: String,
    pub count: i64,
}

#[derive(Clone, Debug)]
pub struct PendingReleaseStatusCount {
    pub status: String,
    pub count: i64,
}

#[derive(Clone, Debug)]
pub struct TitleAcquisitionDiagnostics {
    pub recent_decisions: Vec<ReleaseDecision>,
    pub decision_counts: Vec<DecisionCodeCount>,
    pub wanted_status_counts: Vec<WantedStatusCount>,
    pub pending_release_counts: Vec<PendingReleaseStatusCount>,
    pub mismatch_recovery_eligible_count: i64,
    pub latest_decision_at: Option<String>,
    pub latest_wanted_search_at: Option<String>,
}

/// Arbitration is independent of lifecycle: a fallback can remain active while
/// a primary waits for its delay to elapse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingReleaseRole {
    Primary,
    Fallback,
}

impl PendingReleaseRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Fallback => "fallback",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "primary" => Some(Self::Primary),
            "fallback" => Some(Self::Fallback),
            _ => None,
        }
    }
}

/// Immutable facts from the current indexer observation. They are deliberately
/// separate from lifecycle fields on `PendingRelease` so rediscovery cannot
/// restart the original delay clock.
#[derive(Clone, Debug)]
pub struct PendingReleaseObservation {
    pub eligible_at: String,
    pub last_observed_at: String,
    pub latest_decision_code: Option<String>,
    pub release_identity: String,
    pub coverage_identity: String,
    pub role: PendingReleaseRole,
    pub release_age_unknown: bool,
}

#[derive(Clone, Debug)]
pub struct PendingRelease {
    pub id: String,
    pub wanted_item_id: String,
    pub title_id: String,
    pub release_title: String,
    pub release_url: Option<String>,
    pub source_kind: Option<DownloadSourceKind>,
    pub release_size_bytes: Option<i64>,
    pub release_score: i32,
    pub scoring_log_json: Option<String>,
    pub indexer_source: Option<String>,
    /// Stable indexer provenance used to resolve the current download-client mapping at submission time.
    pub indexer_id: Option<String>,
    pub release_guid: Option<String>,
    pub added_at: String,
    pub last_observed_at: String,
    pub delay_until: String,
    pub status: PendingReleaseStatus,
    pub grabbed_at: Option<String>,
    /// Password hint for protected NZBs (e.g. NZBGeek password field).
    pub source_password: Option<String>,
    /// RFC3339 publish date — used for `is_recent` queue priority calculation.
    pub published_at: Option<String>,
    /// Torrent info hash — passed to download client for magnet resolution.
    pub info_hash: Option<String>,
    /// Tracker-declared seeding minimums lifted off the release `extra` map at
    /// park time. The `extra` map itself is not persisted, so without these the
    /// delayed grab would reach the client with profile goals but no tracker
    /// clamp — the immediate-grab paths read them straight off the release.
    /// Rows parked before migration 0165 read back as all-`None`.
    pub seed_minimums: ReleaseSeedMinimums,
    /// Seeders the indexer reported when the row was parked (migration 0169).
    ///
    /// Kept so automatic promotion can re-judge the swarm against the threshold
    /// in force *now* rather than the one that applied at park time. Sonarr does
    /// the same: `RssSyncService` re-runs every specification over the pending
    /// list using the seeders stored on the original release. `None` is unknown
    /// — for a row parked before this column existed, or an indexer that reports
    /// nothing — and unknown always stays eligible.
    pub seeders: Option<i64>,
    pub release_identity: String,
    pub coverage_identity: String,
    pub role: PendingReleaseRole,
    pub last_decision_code: Option<String>,
    pub release_age_unknown: bool,
    /// The indexer listing snapshot captured when the release was parked, as
    /// opaque JSON, so the delayed grab submits the same listing facts the
    /// park-time decision read. `None` for rows parked before the column.
    pub release_listing_json: Option<String>,
    /// The HTTP-family release description captured when the release was
    /// parked, so the delayed grab can resolve and submit it. `None` for
    /// every other protocol family and for rows parked before the column.
    pub http_release: Option<scryer_plugin_sdk::PluginHttpRelease>,
    /// The quality profile the release waits for; always its wanted row's.
    pub profile_slot: scryer_domain::ProfileSlot,
}

impl PendingReleaseObservation {
    pub fn derived(release: &PendingRelease, role: PendingReleaseRole) -> Self {
        let indexer = release
            .indexer_id
            .as_deref()
            .or(release.indexer_source.as_deref())
            .map(normalize_pending_identity_part)
            .unwrap_or_else(|| "unknown".to_string());
        let title = normalize_pending_identity_part(&release.release_title);
        let coverage_identity = if release.coverage_identity.trim().is_empty() {
            format!(
                "scope:{}",
                normalize_pending_identity_part(&release.wanted_item_id)
            )
        } else {
            release.coverage_identity.clone()
        };
        let release_identity = if !release.release_identity.trim().is_empty() {
            release.release_identity.clone()
        } else if let Some(guid) = release
            .release_guid
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            format!("guid:{indexer}:{}", normalize_pending_identity_part(guid))
        } else if let Some(info_hash) = release
            .info_hash
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            format!("hash:{}", normalize_pending_identity_part(info_hash))
        } else if let Some(source) = release
            .release_url
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            format!("source:{}", source.trim())
        } else {
            let published_at = release
                .published_at
                .as_deref()
                .filter(|value| !value.trim().is_empty())
                .map(normalize_pending_identity_part)
                .unwrap_or_else(|| "unknown".to_string());
            format!("listing:{indexer}:{title}:{published_at}")
        };
        Self {
            eligible_at: release.delay_until.clone(),
            last_observed_at: if release.last_observed_at.trim().is_empty() {
                release.added_at.clone()
            } else {
                release.last_observed_at.clone()
            },
            latest_decision_code: release.last_decision_code.clone(),
            release_identity,
            coverage_identity,
            role,
            release_age_unknown: release.release_age_unknown
                || (release
                    .published_at
                    .as_deref()
                    .is_none_or(|value| value.trim().is_empty())
                    && pending_release_delay_is_active(release)),
        }
    }
}

fn pending_release_delay_is_active(release: &PendingRelease) -> bool {
    let Ok(added_at) = DateTime::parse_from_rfc3339(&release.added_at) else {
        return false;
    };
    DateTime::parse_from_rfc3339(&release.delay_until)
        .is_ok_and(|eligible_at| eligible_at > added_at)
}

fn normalize_pending_identity_part(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingReleaseStatus {
    Waiting,
    Standby,
    Processing,
    Grabbed,
    Superseded,
    Expired,
    Dismissed,
    /// Parked for a human decision: the best candidate for the scope
    /// was rejected as `ambiguous_identity`. Carries no delay-timer semantics and
    /// is never auto-promoted — only an explicit grab-now or dismiss resolves it.
    NeedsReview,
}

impl PendingReleaseStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Standby => "standby",
            Self::Processing => "processing",
            Self::Grabbed => "grabbed",
            Self::Superseded => "superseded",
            Self::Expired => "expired",
            Self::Dismissed => "dismissed",
            Self::NeedsReview => "needs_review",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "waiting" => Some(Self::Waiting),
            "standby" => Some(Self::Standby),
            "processing" => Some(Self::Processing),
            "grabbed" => Some(Self::Grabbed),
            "superseded" => Some(Self::Superseded),
            "expired" => Some(Self::Expired),
            "dismissed" => Some(Self::Dismissed),
            "needs_review" => Some(Self::NeedsReview),
            _ => None,
        }
    }

    /// True for statuses the pending-releases view still lists as open work.
    /// `needs_review` joins `waiting` in the listing base set so a parked row is
    /// visible; it deliberately stays out of the delay-expiry processor.
    pub fn is_open_for_review(self) -> bool {
        matches!(self, Self::Waiting | Self::NeedsReview)
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod pending_release_status_tests {
    use super::PendingReleaseStatus;

    #[test]
    fn pending_release_status_round_trips() {
        let statuses = [
            PendingReleaseStatus::Waiting,
            PendingReleaseStatus::Standby,
            PendingReleaseStatus::Processing,
            PendingReleaseStatus::Grabbed,
            PendingReleaseStatus::Superseded,
            PendingReleaseStatus::Expired,
            PendingReleaseStatus::Dismissed,
            PendingReleaseStatus::NeedsReview,
        ];

        for status in statuses {
            assert_eq!(PendingReleaseStatus::parse(status.as_str()), Some(status));
        }
    }

    #[test]
    fn pending_release_status_rejects_unknown_values() {
        assert_eq!(PendingReleaseStatus::parse("unknown"), None);
    }
}

#[derive(Clone, Debug)]
pub struct DownloadGrabResult {
    pub job_id: String,
    pub client_id: Option<String>,
    pub client_type: String,
    pub info_hash: Option<String>,
    /// The pre-allocated identity used for the successful client mutation.
    pub download_id: Option<DownloadId>,
    /// Torrent seed goals resolved by the selected client route. The canonical
    /// submission coordinator freezes them with the accepted identity.
    pub seed_goals: Option<crate::PersistedSeedGoals>,
    /// The file names in the grabbed NZB or torrent long enough that a client
    /// may cut them, read by the router before the artifact is handed off.
    pub grabbed_file_names: Vec<crate::GrabbedFileName>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DownloadSourceKind {
    /// Direct NZB file upload (binary content sent to the download client).
    NzbFile,
    /// URL to an NZB that the download client fetches itself.
    NzbUrl,
    TorrentFile,
    MagnetUri,
    /// An HTTP-family release: a provider page, direct file, or HLS/DASH
    /// manifest that an HTTP download client fetches.
    HttpResource,
}

impl DownloadSourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NzbFile => "nzb",
            Self::NzbUrl => "nzb_url",
            Self::TorrentFile => "torrent_file",
            Self::MagnetUri => "magnet_uri",
            Self::HttpResource => "http_resource",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "nzb" | "nzb_file" => Some(Self::NzbFile),
            "nzb_url" => Some(Self::NzbUrl),
            "torrent" | "torrent_file" | "torrent_url" | "torrent_bytes" => Some(Self::TorrentFile),
            "magnet" | "magnet_uri" => Some(Self::MagnetUri),
            "http" | "http_resource" => Some(Self::HttpResource),
            _ => None,
        }
    }

    /// The protocol family this kind belongs to, as the routing code names it.
    pub fn protocol_family(self) -> &'static str {
        match self {
            Self::NzbFile | Self::NzbUrl => "usenet",
            Self::TorrentFile | Self::MagnetUri => "torrent",
            Self::HttpResource => "http",
        }
    }

    pub fn infer_from_hint(value: Option<&str>) -> Option<Self> {
        let raw = value?.trim();
        if raw.is_empty() {
            return None;
        }
        if raw.starts_with("magnet:") {
            return Some(Self::MagnetUri);
        }

        let normalized = raw.to_ascii_lowercase();
        if normalized.ends_with(".torrent") {
            return Some(Self::TorrentFile);
        }
        if normalized.ends_with(".nzb") {
            return Some(Self::NzbUrl);
        }

        reqwest::Url::parse(raw).ok().and_then(|url| {
            let path = url.path().to_ascii_lowercase();
            if path.ends_with(".torrent") {
                return Some(Self::TorrentFile);
            }
            if path.ends_with(".nzb") {
                return Some(Self::NzbUrl);
            }

            url.query_pairs().find_map(|(key, value)| {
                let value = value.trim();
                match key.as_ref() {
                    "magnet" | "magnet_uri" if value.starts_with("magnet:") => {
                        Some(Self::MagnetUri)
                    }
                    "torrent" | "torrent_url" | "file" | "url" if value.ends_with(".torrent") => {
                        Some(Self::TorrentFile)
                    }
                    "nzb" | "nzb_url" | "url" if value.ends_with(".nzb") => Some(Self::NzbUrl),
                    _ => None,
                }
            })
        })
    }

    pub fn infer_from_indexer_result(
        plugin_type: Option<&str>,
        download_url: Option<&str>,
        link: Option<&str>,
        extra: &HashMap<String, serde_json::Value>,
    ) -> Option<Self> {
        if let Some(kind) = extra
            .get("download_type")
            .and_then(|value| value.as_str())
            .and_then(Self::parse)
        {
            return Some(kind);
        }
        if ["magnet_uri", "magnet_url"].into_iter().any(|key| {
            extra
                .get(key)
                .and_then(serde_json::Value::as_str)
                .is_some_and(is_valid_magnet_uri)
        }) {
            return Some(Self::MagnetUri);
        }
        if extra.contains_key("info_hash") {
            return Some(Self::TorrentFile);
        }
        if let Some(kind) = Self::infer_from_hint(download_url.or(link)) {
            return Some(kind);
        }

        match plugin_type.map(|value| value.trim().to_ascii_lowercase()) {
            Some(plugin_type) if plugin_type == "torrent_indexer" => Some(Self::TorrentFile),
            Some(plugin_type) if plugin_type == "usenet_indexer" => Some(Self::NzbUrl),
            Some(plugin_type) if plugin_type == "http_indexer" => Some(Self::HttpResource),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseDownloadAttemptOutcome {
    Success,
    Failed,
    Pending,
}

impl ReleaseDownloadAttemptOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failed => "failed",
            Self::Pending => "pending",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseDownloadFailureSignature {
    pub source_hint: Option<String>,
    pub source_title: Option<String>,
}

/// One recorded failed download attempt for a title.
///
/// History and audit only: `release_download_attempts` never gates acquisition.
/// The per-title blocklist is the single exclusion source, and this listing used
/// to borrow its entry type, which read as though the two were the same thing.
#[derive(Clone, Debug)]
pub struct ReleaseDownloadFailureRecord {
    pub id: String,
    pub source_hint: Option<String>,
    pub source_title: Option<String>,
    pub error_message: Option<String>,
    pub attempted_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleReleaseBlocklistEntry {
    pub id: String,
    pub release_name: String,
    pub error_message: Option<String>,
    pub attempted_at: String,
    /// The entry marks a file bad by its sampled content. Clearing it takes
    /// the bad-file mark off the title's files.
    pub marked_bad_file: bool,
    /// The marked file's size, for a bad-file entry.
    pub content_size_bytes: Option<u64>,
    /// The marked file's name without its folder, while its report is kept.
    pub file_name: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleaseSearchSubjectKind {
    Title,
    Episode,
    Season,
    Freetext,
    Rss,
}

impl ReleaseSearchSubjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Episode => "episode",
            Self::Season => "season",
            Self::Freetext => "freetext",
            Self::Rss => "rss",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleaseStrategyKind {
    IdBacked,
    Freetext,
    Fallback,
    RssFeed,
}

impl ReleaseStrategyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IdBacked => "id_backed",
            Self::Freetext => "freetext",
            Self::Fallback => "fallback",
            Self::RssFeed => "rss_feed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseCandidateProvenance {
    pub search_subject_kind: ReleaseSearchSubjectKind,
    pub strategy_kind: ReleaseStrategyKind,
    pub title_validated_upstream: bool,
}

/// Indexer-asserted attributes read off a newznab/torznab response item: the
/// `tvdbid`/`tmdbid`/`imdbid` attrs and the item's categories (raw numeric
/// newznab ids and/or names, in indexer order). Both are *indexer* claims of the
/// same trust tier — they feed the identity disambiguator (A2(2)) and the
/// category veto (D2), never a title match on their own. Empty whenever the
/// indexer asserted nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexerResponseAttributes {
    /// Host-resolved credential query name for public feed redaction; never a plugin claim.
    pub credential_parameter: Option<String>,
    /// Lossless source metadata in feed order, alongside the normalized claims.
    pub original: Vec<scryer_plugin_sdk::PluginReleaseAttribute>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub anidb_id: Option<String>,
    pub categories: Vec<String>,
}

impl IndexerResponseAttributes {
    /// Whether the indexer asserted any external id on this result.
    pub fn has_external_ids(&self) -> bool {
        self.tvdb_id.is_some()
            || self.tmdb_id.is_some()
            || self.imdb_id.is_some()
            || self.anidb_id.is_some()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IndexerSearchResult {
    pub indexer_id: Option<String>,
    pub source: String,
    pub title: String,
    pub link: Option<String>,
    pub download_url: Option<String>,
    pub source_kind: Option<DownloadSourceKind>,
    pub size_bytes: Option<i64>,
    pub published_at: Option<String>,
    pub thumbs_up: Option<i32>,
    pub thumbs_down: Option<i32>,
    pub indexer_languages: Option<Vec<String>>,
    pub indexer_subtitles: Option<Vec<String>>,
    pub indexer_grabs: Option<i64>,
    pub password_hint: Option<String>,
    /// Absent until scoring parses the title. Boxed, with `http`, because the
    /// two are most of the size of a result that has neither.
    pub parsed_release_metadata: Option<Box<ParsedReleaseMetadata>>,
    pub quality_profile_decision: Option<QualityProfileDecision>,
    /// Arbitrary indexer-specific metadata from WASM plugins.
    /// Passed through to OPA scoring as `input.release.extra`.
    pub extra: HashMap<String, serde_json::Value>,
    /// Typed counterpart to `extra` for the response attrs the auto evaluator
    /// consumes directly.
    pub response_attributes: IndexerResponseAttributes,
    pub guid: Option<String>,
    pub info_url: Option<String>,
    pub provenance: Option<ReleaseCandidateProvenance>,
    pub candidate_token: Option<String>,
    pub queue_scope: Option<SubmissionScope>,
    /// What this release actually covers, as resolved against the catalog while
    /// it was scored.
    ///
    /// Deliberately not `queue_scope`, which means something else — the scope a
    /// *queued grab* will use — and is only populated on the interactive
    /// annotation path. This one is the release's own coverage, and it exists so
    /// the auto evaluator can refuse a multi-episode release that reaches into
    /// an episode nobody is monitoring (D21). `resolve_release_coverage` already
    /// computed it during scoring; before this it was dropped on the floor and
    /// only its `coverage_distance` survived into the search rank.
    pub coverage_scope: Option<SubmissionScope>,
    pub auto_eligible: Option<bool>,
    pub auto_decision_code: Option<String>,
    pub auto_decision_summary: Option<String>,
    /// The frozen listing snapshot this result was scored with, as persisted
    /// JSON. Set by the scoring pass so a grab or park persists exactly the
    /// snapshot that was scored; a replayed pending row arrives with its own.
    /// `None` on a result no scoring pass has seen.
    pub release_listing_json: Option<String>,
    /// The HTTP-family release description an `http` indexer attached. The
    /// grab carries it to submission, where the host resolves it and builds
    /// the client selection. `None` for every other protocol family.
    pub http: Option<Box<scryer_plugin_sdk::PluginHttpRelease>>,
}

impl IndexerSearchResult {
    /// A rough size of this result's variable-length payload: its strings,
    /// the frozen listing JSON, and the `extra` map. Diagnostic only, for
    /// logging how much a batch of results holds; it walks `extra` without
    /// serializing it, so counting a page allocates nothing.
    pub fn approximate_size_bytes(&self) -> usize {
        fn json_value_size(value: &serde_json::Value) -> usize {
            match value {
                serde_json::Value::Null
                | serde_json::Value::Bool(_)
                | serde_json::Value::Number(_) => std::mem::size_of::<serde_json::Value>(),
                serde_json::Value::String(text) => text.len(),
                serde_json::Value::Array(items) => items.iter().map(json_value_size).sum(),
                serde_json::Value::Object(map) => map
                    .iter()
                    .map(|(key, value)| key.len() + json_value_size(value))
                    .sum(),
            }
        }
        let optional = |value: &Option<String>| value.as_ref().map_or_default(String::len);
        let extra = self
            .extra
            .iter()
            .map(|(key, value)| key.len() + json_value_size(value))
            .sum::<usize>();
        std::mem::size_of::<Self>()
            + self.title.len()
            + self.source.len()
            + optional(&self.link)
            + optional(&self.download_url)
            + optional(&self.guid)
            + optional(&self.info_url)
            + optional(&self.release_listing_json)
            + self.response_attributes.original.capacity()
                * std::mem::size_of::<scryer_plugin_sdk::PluginReleaseAttribute>()
            + self
                .response_attributes
                .original
                .iter()
                .map(|attribute| {
                    attribute.name.capacity()
                        + attribute.value.capacity()
                        + attribute
                            .namespace
                            .as_ref()
                            .map_or_default(String::capacity)
                        + attribute
                            .namespace_uri
                            .as_ref()
                            .map_or_default(String::capacity)
                })
                .sum::<usize>()
            + extra
    }
}

/// Returns whether a plugin-provided magnet contains a usable BitTorrent
/// identifier. Keeping this validation in the application layer prevents an
/// HTTP download URL from being mislabeled as a magnet merely because a
/// plugin populated an optional metadata key.
pub fn extract_magnet_info_hash(value: &str) -> Option<String> {
    let value = value.trim();
    let (scheme, query) = value.split_once("?")?;
    if !scheme.eq_ignore_ascii_case("magnet:") {
        return None;
    }
    query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .find_map(|(key, raw)| {
            if !key.eq_ignore_ascii_case("xt") {
                return None;
            }
            let (urn, remainder) = raw.trim().split_once(':')?;
            if !urn.eq_ignore_ascii_case("urn") {
                return None;
            }
            let (kind, hash) = remainder.split_once(':')?;
            match kind.to_ascii_lowercase().as_str() {
                "btih"
                    if (hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
                        || (hash.len() == 32
                            && hash
                                .bytes()
                                .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'2'..=b'7'))) =>
                {
                    Some(hash.to_ascii_lowercase())
                }
                "btmh"
                    if hash.len() == 68
                        && hash[..4].eq_ignore_ascii_case("1220")
                        && hash[4..].bytes().all(|b| b.is_ascii_hexdigit()) =>
                {
                    Some(hash[4..].to_ascii_lowercase())
                }
                _ => None,
            }
        })
}

pub fn is_valid_magnet_uri(value: &str) -> bool {
    extract_magnet_info_hash(value).is_some()
}

impl IndexerSearchResult {
    /// Selects the source that should be submitted to a download client.
    /// Explicit NZB results retain their HTTP source; torrent results prefer
    /// a validated magnet emitted by the plugin.
    /// The BitTorrent v1 infohash the indexer announced, if any.
    ///
    /// Indexers report it inside `extra` rather than as a typed field, so this
    /// is the single place that key is read.
    pub fn info_hash(&self) -> Option<&str> {
        self.extra.get("info_hash").and_then(|value| value.as_str())
    }

    pub fn canonical_download_source(&self) -> Option<(String, DownloadSourceKind)> {
        // An HTTP release is identified by its canonical provider page, never
        // by a download or CDN URL the indexer may also have set, and a
        // release that offers only a provider page sets neither.
        if let Some(page_url) = self
            .http
            .as_ref()
            .map(|http| http.page_url.trim())
            .filter(|page_url| !page_url.is_empty())
        {
            return Some((page_url.to_string(), DownloadSourceKind::HttpResource));
        }
        let explicit_nzb = matches!(
            self.source_kind,
            Some(DownloadSourceKind::NzbFile | DownloadSourceKind::NzbUrl)
        );
        if !explicit_nzb {
            for key in ["magnet_uri", "magnet_url"] {
                if let Some(value) = self.extra.get(key).and_then(serde_json::Value::as_str)
                    && is_valid_magnet_uri(value)
                {
                    return Some((value.trim().to_string(), DownloadSourceKind::MagnetUri));
                }
            }
        }
        self.download_url
            .as_deref()
            .or(self.link.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| {
                let source_kind = match self.source_kind {
                    Some(DownloadSourceKind::MagnetUri) => {
                        DownloadSourceKind::infer_from_hint(Some(value))
                            .unwrap_or(DownloadSourceKind::TorrentFile)
                    }
                    Some(kind) => kind,
                    None => DownloadSourceKind::infer_from_hint(Some(value))
                        .unwrap_or(DownloadSourceKind::TorrentFile),
                };
                (value.to_string(), source_kind)
            })
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod canonical_download_source_tests {
    use super::{
        DownloadSourceKind, IndexerSearchResult, extract_magnet_info_hash, is_valid_magnet_uri,
    };
    use std::collections::HashMap;

    fn result(magnet: Option<&str>) -> IndexerSearchResult {
        let mut extra = HashMap::new();
        if let Some(magnet) = magnet {
            extra.insert(
                "magnet_url".to_string(),
                serde_json::Value::String(magnet.to_string()),
            );
        }
        IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: "test".to_string(),
            title: "release".to_string(),
            link: Some("https://example.test/link".to_string()),
            download_url: Some("https://example.test/download".to_string()),
            source_kind: Some(DownloadSourceKind::TorrentFile),
            size_bytes: None,
            published_at: None,
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: None,
            quality_profile_decision: None,
            extra,
            response_attributes: Default::default(),
            guid: None,
            info_url: None,
            provenance: None,
            candidate_token: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: None,
            auto_decision_code: None,
            auto_decision_summary: None,
            release_listing_json: None,
        }
    }

    #[test]
    fn validates_btih_and_btmh_magnets() {
        let uppercase_btih = "MAGNET:?XT=URN:BTIH:0123456789ABCDEF0123456789ABCDEF01234567";
        assert!(is_valid_magnet_uri(uppercase_btih));
        assert_eq!(
            extract_magnet_info_hash(uppercase_btih).as_deref(),
            Some("0123456789abcdef0123456789abcdef01234567")
        );
        let multihash = format!("magnet:?xt=urn:btmh:1220{}", "ab".repeat(32));
        assert!(is_valid_magnet_uri(&multihash));
        assert_eq!(extract_magnet_info_hash(&multihash), Some("ab".repeat(32)));
        assert!(!is_valid_magnet_uri("magnet:?xt=urn:btih:not-a-hash"));
    }

    #[test]
    fn prefers_valid_magnet_and_keeps_http_aliases() {
        let result = result(Some(
            "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567",
        ));
        assert_eq!(
            result.canonical_download_source().unwrap().1,
            DownloadSourceKind::MagnetUri
        );
    }

    #[test]
    fn invalid_magnet_falls_back_to_download_url() {
        let mut result = result(Some("magnet:?xt=urn:btih:invalid"));
        result.source_kind = Some(DownloadSourceKind::MagnetUri);
        assert_eq!(
            result.canonical_download_source().unwrap(),
            (
                "https://example.test/download".to_string(),
                DownloadSourceKind::TorrentFile,
            )
        );
    }

    #[test]
    fn http_release_is_identified_by_its_provider_page() {
        let page_url = "https://video.invalid/watch?v=synthetic-1";
        let mut result = result(None);
        result.source_kind = Some(DownloadSourceKind::HttpResource);
        result.http = Some(Box::new(scryer_plugin_sdk::PluginHttpRelease {
            provider: "synthetic".to_string(),
            item_id: "synthetic-1".to_string(),
            page_url: format!(" {page_url} "),
            ..Default::default()
        }));
        let expected = Some((page_url.to_string(), DownloadSourceKind::HttpResource));
        // A download URL the indexer also set is not the release identity.
        assert_eq!(result.canonical_download_source(), expected);

        // A provider-page-only release carries neither link nor download URL.
        result.link = None;
        result.download_url = None;
        assert_eq!(result.canonical_download_source(), expected);
    }

    #[test]
    fn explicit_nzb_ignores_stray_magnet_metadata() {
        let mut result = result(Some(
            "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567",
        ));
        result.source_kind = Some(DownloadSourceKind::NzbUrl);

        assert_eq!(
            result.canonical_download_source().unwrap(),
            (
                "https://example.test/download".to_string(),
                DownloadSourceKind::NzbUrl,
            )
        );
    }

    #[test]
    fn http_resource_source_kind_round_trips_and_names_its_family() {
        assert_eq!(
            DownloadSourceKind::parse(DownloadSourceKind::HttpResource.as_str()),
            Some(DownloadSourceKind::HttpResource)
        );
        assert_eq!(
            DownloadSourceKind::parse("http"),
            Some(DownloadSourceKind::HttpResource)
        );
        assert_eq!(DownloadSourceKind::HttpResource.protocol_family(), "http");
        assert_eq!(DownloadSourceKind::NzbUrl.protocol_family(), "usenet");
        assert_eq!(DownloadSourceKind::MagnetUri.protocol_family(), "torrent");
        assert_eq!(
            DownloadSourceKind::infer_from_indexer_result(
                Some("http_indexer"),
                Some("https://video.example/watch?v=abc123"),
                None,
                &HashMap::new(),
            ),
            Some(DownloadSourceKind::HttpResource)
        );
    }

    #[test]
    fn indexer_inference_requires_a_valid_magnet_value() {
        let invalid = HashMap::from([(
            "magnet_uri".to_string(),
            serde_json::Value::String("magnet:?xt=urn:btih:invalid".to_string()),
        )]);
        assert_eq!(
            DownloadSourceKind::infer_from_indexer_result(
                Some("torrent_indexer"),
                Some("https://example.test/download"),
                None,
                &invalid,
            ),
            Some(DownloadSourceKind::TorrentFile)
        );
    }
}

/// Project an indexer's caps snapshot down to fields that can change search
/// dispatch or the returned corpus. Health and display-only metadata must not
/// reopen convergence.
pub fn search_relevant_indexer_caps(raw: Option<&str>) -> serde_json::Value {
    let value = raw.and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok());
    project_search_relevant_caps(value.as_ref())
}

fn project_search_relevant_caps(value: Option<&serde_json::Value>) -> serde_json::Value {
    let Some(object) = value.and_then(serde_json::Value::as_object) else {
        return serde_json::Value::Null;
    };
    let mut projected = serde_json::Map::new();
    for key in [
        "searching_present",
        "search",
        "tv_search",
        "movie_search",
        "music_search",
        "audio_search",
        "book_search",
        "categories",
        "limits_default",
        "limits_max",
    ] {
        if let Some(value) = object.get(key) {
            projected.insert(key.to_string(), value.clone());
        }
    }
    serde_json::Value::Object(projected)
}

/// Project managed-indexer metadata down to fields that affect automatic
/// search routing. Embedded caps and cosmetic manager metadata are represented
/// elsewhere (or are intentionally irrelevant) in the search fingerprint.
pub fn search_relevant_managed_indexer_metadata(raw: Option<&str>) -> serde_json::Value {
    let Some(object) = raw
        .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|value| value.as_object().cloned())
    else {
        return serde_json::Value::Null;
    };
    let mut projected = serde_json::Map::new();
    if let Some(value) = object.get("enable_automatic_search") {
        projected.insert("enable_automatic_search".to_string(), value.clone());
    }
    serde_json::Value::Object(projected)
}

/// Canonical search identity shared by coverage, reusable-candidate diagnostics,
/// and learning invalidation. Keeping this projection in one place prevents
/// those lifecycle decisions from drifting apart.
pub fn indexer_search_identity(
    config: &IndexerConfig,
    search_semantics_version: Option<u32>,
) -> serde_json::Value {
    let config_json = config
        .config_json
        .as_deref()
        .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok())
        .unwrap_or(serde_json::Value::Null);
    let secret_fingerprint = config.api_key_encrypted.as_deref().map(|secret| {
        crate::helpers::blake3_identity_hex(crate::helpers::HashDomain::IndexerSecret, secret)
    });
    let direct_caps = config
        .caps_snapshot_json
        .as_deref()
        .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok());
    let managed_caps = config
        .managed_metadata_json
        .as_deref()
        .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|value| value.get("caps_snapshot").cloned());
    let caps = project_search_relevant_caps(direct_caps.as_ref().or(managed_caps.as_ref()));
    serde_json::json!({
        "version": 2,
        "provider": config.provider_type.trim().to_ascii_lowercase(),
        "endpoint": config.base_url.trim().trim_end_matches('/'),
        "config": config_json,
        "secret_fingerprint": secret_fingerprint,
        "proxy": config.proxy_config_id,
        "routing": search_relevant_managed_indexer_metadata(config.managed_metadata_json.as_deref()),
        "caps": caps,
        "search_semantics": search_semantics_version,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexerSearchIncompleteReason {
    UpstreamFailure,
    RateLimited,
    MalformedContent,
    PageCeilingReached,
    FanoutBranchFailed,
    SaturatedPartition,
    Unattested,
    /// An interactive search skipped the indexer instead of waiting out its
    /// query budget. Nothing was sent and none of the budget was spent.
    QueryBudgetExhausted,
    /// An interactive search sent some of the indexer's requests, then
    /// stopped instead of waiting out its query budget for the rest. The
    /// results of the requests that were sent are kept.
    QueryBudgetPartial,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IndexerSearchCompletion {
    #[default]
    Complete,
    Partial {
        reason: Option<IndexerSearchIncompleteReason>,
        retry_after: Option<std::time::Duration>,
    },
}

impl IndexerSearchCompletion {
    pub fn is_complete(self) -> bool {
        matches!(self, Self::Complete)
    }
}

/// Per-indexer outcome of a single search query. Only a validated, complete
/// response is eligible for convergence coverage. Partial responses may still
/// contribute candidates, but must be retried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexerSearchOutcome {
    Complete {
        empty: bool,
    },
    Partial {
        empty: bool,
        reason: Option<IndexerSearchIncompleteReason>,
        retry_after: Option<std::time::Duration>,
    },
    Deferred {
        retry_after: Option<std::time::Duration>,
    },
    Skipped {
        retry_after: Option<std::time::Duration>,
    },
    /// The indexer cannot answer this search at all: it declares no id it can
    /// search the facet by, and takes no usable text query for it. Nothing was
    /// sent. Asking again gives the same answer until the indexer's config,
    /// caps, or plugin changes, so convergence records it under a fingerprint
    /// that includes the provider's declared capabilities.
    Unsupported,
    /// The indexer was left out because it is in an operational backoff after
    /// recent failures. Nothing was sent. Only a raw text search reports it,
    /// so the operator can see why an indexer stayed silent.
    BackedOff {
        until: Option<chrono::DateTime<chrono::Utc>>,
    },
    /// The indexer's client could not be built, so nothing was sent: its
    /// plugin is not loaded, or its proxy is missing or disabled. `reason` is
    /// the stable code of the setup failure. The indexer stays enabled, so
    /// every search reports it until the operator acts.
    ClientUnavailable {
        reason: &'static str,
    },
    /// A local monthly limit on the indexer refused the request, or its usage
    /// could not be checked. Nothing was sent, so the indexer did not fail and
    /// its health is untouched. `reason` is the stable code of the refusal.
    LocalLimit {
        reason: crate::IndexerUsageLimitReason,
    },
    Errored,
}

impl IndexerSearchOutcome {
    pub fn coverage_eligible(&self) -> bool {
        matches!(self, Self::Complete { .. })
    }

    pub fn is_unsupported(&self) -> bool {
        matches!(self, Self::Unsupported)
    }
}

/// A single indexer's outcome within an [`IndexerSearchResponse`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerQueryOutcome {
    pub indexer_id: String,
    pub outcome: IndexerSearchOutcome,
    /// The source's original page state, when this read exposes it. Absent
    /// for an unasked source or a path that does not return page metadata.
    pub page: Option<IndexerSearchPageMetadata>,
}

/// Source-local continuation and quota observations. These cannot be merged
/// into one cursor or quota when a response contains more than one indexer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerSearchPageMetadata {
    pub caps: Option<crate::IndexerCapsDiagnostic>,
    pub completion: IndexerSearchCompletion,
    pub next_cursor: Option<String>,
    pub api_current: Option<u32>,
    pub api_max: Option<u32>,
    pub grab_current: Option<u32>,
    pub grab_max: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct IndexerSearchResponse {
    pub results: Vec<IndexerSearchResult>,
    pub completion: IndexerSearchCompletion,
    pub api_current: Option<u32>,
    pub api_max: Option<u32>,
    pub grab_current: Option<u32>,
    pub grab_max: Option<u32>,
    /// Per-indexer outcomes for this query: which routed indexers fired
    /// (empty or not), were skipped/deferred, or errored. Empty for synthetic or
    /// no-eligible-indexer responses.
    pub indexer_outcomes: Vec<IndexerQueryOutcome>,
    /// Where a paged indexer strategy resumes: set when the provider has more
    /// pages than this response read. `None` once the provider is exhausted,
    /// and always `None` from an indexer that does not page by cursor.
    pub next_cursor: Option<String>,
}

impl IndexerSearchResponse {
    pub fn page_metadata(&self) -> IndexerSearchPageMetadata {
        IndexerSearchPageMetadata {
            caps: None,
            completion: self.completion,
            next_cursor: self.next_cursor.clone(),
            api_current: self.api_current,
            api_max: self.api_max,
            grab_current: self.grab_current,
            grab_max: self.grab_max,
        }
    }
}

/// A raw provider search: caller-supplied text, exact Nab parameters and
/// categories, with no acquisition matching or metadata fallback.
#[derive(Clone, Debug, Default)]
pub struct RawTextSearchRequest {
    pub query: String,
    pub nab: Option<scryer_plugin_sdk::PluginNabSearch>,
    /// Explicit recent-feed paging; an empty background RSS query never opts in.
    pub recent_paging: bool,
    pub categories: Vec<String>,
    /// Only these enabled indexers; `None` asks every enabled one.
    pub indexer_ids: Option<std::collections::HashSet<String>>,
    /// Page size each indexer is asked for.
    pub limit: Option<u32>,
    /// Read one provider page from one explicitly selected indexer. Absent
    /// retains the existing raw-search behavior.
    pub page: Option<RawTextSearchPage>,
}

/// Existing provider cursor safety bound, shared by accumulating and coordinated reads.
pub const INDEXER_PAGE_CURSOR_MAX_BYTES: usize = 4096;

/// A coordinator-owned single-page read. The provider cursor is opaque and
/// belongs to the selected indexer; `None` requests its first page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawTextSearchPage {
    pub cursor: Option<String>,
}

/// The host's answer, once a paged read from the first page has that page in
/// hand, to whether reading on is worth it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexerFirstPageVerdict {
    /// Read on as the page budget allows.
    ReadOn,
    /// Another strategy's chain already reads this listing: end the read at
    /// the first page. `listing_open` while that chain still has pages to
    /// read, which leaves this answer partial with no reason; otherwise the
    /// answer is complete.
    Stop { listing_open: bool },
}

type IndexerFirstPageFuture =
    std::pin::Pin<Box<dyn std::future::Future<Output = IndexerFirstPageVerdict> + Send>>;

/// Asked with the first page's content fingerprint (see
/// `indexer_listing_page_fingerprint`).
#[derive(Clone)]
pub struct IndexerFirstPageGate(Arc<dyn Fn(String) -> IndexerFirstPageFuture + Send + Sync>);

impl IndexerFirstPageGate {
    pub fn new<F, Fut>(gate: F) -> Self
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = IndexerFirstPageVerdict> + Send + 'static,
    {
        Self(Arc::new(move |fingerprint| Box::pin(gate(fingerprint))))
    }

    /// The verdict on the first page with this fingerprint.
    pub async fn verdict(&self, first_page_fingerprint: String) -> IndexerFirstPageVerdict {
        (self.0)(first_page_fingerprint).await
    }
}

impl std::fmt::Debug for IndexerFirstPageGate {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("IndexerFirstPageGate")
    }
}

/// One complete effective search strategy submitted to a plan-capable indexer.
#[derive(Clone, Debug)]
pub struct IndexerSearchStrategyRequest {
    pub strategy_id: String,
    pub labels: Vec<String>,
    pub query: String,
    pub ids: std::collections::HashMap<String, String>,
    pub category: Option<String>,
    pub facet: Option<String>,
    pub id_search_facet: Option<String>,
    pub newznab_categories: Option<Vec<String>>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub absolute_episode: Option<u32>,
    /// The subject's known release year, or `None` when the search has no
    /// year the host can vouch for.
    pub year: Option<i32>,
    pub tagged_aliases: Vec<TaggedAlias>,
    /// Where the previous successful RSS poll of this indexer stopped. Set only
    /// on an RSS strategy the scheduler holds a marker for.
    pub rss_catch_up: Option<IndexerRssCatchUp>,
    /// Where a paged indexer resumes this strategy: the `next_cursor` of an
    /// earlier response to the same strategy. `None` starts from the first
    /// page.
    pub page_cursor: Option<String>,
    /// The most provider pages a paged indexer reads for this strategy in one
    /// call. `None` reads on until the request's result limit or the end of
    /// the provider's results.
    pub page_budget: Option<u32>,
    /// The most results the indexer is asked for. `None` leaves the adapter's
    /// default request limit in force.
    pub result_limit: Option<usize>,
    /// Asked after the first page of a paged read that starts from the
    /// beginning. `None` reads on as the page budget allows.
    pub first_page_gate: Option<IndexerFirstPageGate>,
}

/// The newest release the scheduler recorded on an indexer's previous
/// successful RSS poll: a paging indexer reads back until it reaches it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerRssCatchUp {
    pub last_seen_published_at: chrono::DateTime<chrono::Utc>,
    pub last_seen_identity: Option<String>,
}

/// A tier of strategies that one indexer component may execute concurrently.
#[derive(Clone, Debug)]
pub struct IndexerSearchPlanRequest {
    pub plan_id: String,
    pub strategies: Vec<IndexerSearchStrategyRequest>,
}

/// A strategy result emitted while an indexer plan is still running.
#[derive(Debug)]
pub struct IndexerSearchStrategyEvent {
    pub strategy_id: String,
    pub response: AppResult<IndexerSearchResponse>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexerSearchPlanSummary {
    pub plan_id: String,
    pub emitted_strategy_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexerSearchPlanCapability {
    pub version: u32,
    pub max_parallel_strategies: u32,
}

#[derive(Clone, Debug)]
pub struct IndexerSearchStrategyEventSink {
    sender: tokio::sync::mpsc::Sender<IndexerSearchStrategyEvent>,
}

impl IndexerSearchStrategyEventSink {
    pub fn new(sender: tokio::sync::mpsc::Sender<IndexerSearchStrategyEvent>) -> Self {
        Self { sender }
    }

    pub async fn send(
        &self,
        event: IndexerSearchStrategyEvent,
    ) -> Result<(), tokio::sync::mpsc::error::SendError<()>> {
        self.sender
            .send(event)
            .await
            .map_err(|_| tokio::sync::mpsc::error::SendError(()))
    }
}

/// A persisted page made available to the scoring pipeline.
#[derive(Debug)]
pub struct IndexerSearchPage {
    pub results: Vec<IndexerSearchResult>,
    _reservation: Option<tokio::sync::OwnedSemaphorePermit>,
}

/// The bounded hand-off between indexer retrieval and release scoring.
#[derive(Clone, Debug)]
pub struct IndexerSearchPageSink {
    sender: tokio::sync::mpsc::Sender<IndexerSearchPage>,
    reservations: std::sync::Arc<tokio::sync::Semaphore>,
    indexer_restriction: Option<std::sync::Arc<std::collections::HashSet<String>>>,
}

#[derive(Debug)]
pub struct IndexerSearchPageReservation {
    sender: tokio::sync::mpsc::Sender<IndexerSearchPage>,
    permit: Option<tokio::sync::OwnedSemaphorePermit>,
}

impl IndexerSearchPageSink {
    pub fn new(sender: tokio::sync::mpsc::Sender<IndexerSearchPage>, max_pages: usize) -> Self {
        Self {
            sender,
            reservations: std::sync::Arc::new(tokio::sync::Semaphore::new(max_pages)),
            indexer_restriction: None,
        }
    }

    pub fn with_indexer_restriction(
        mut self,
        indexer_ids: Option<std::collections::HashSet<String>>,
    ) -> Self {
        self.indexer_restriction = indexer_ids.map(std::sync::Arc::new);
        self
    }

    pub fn indexer_restriction(&self) -> Option<&std::collections::HashSet<String>> {
        self.indexer_restriction.as_deref()
    }

    pub async fn reserve(&self) -> Option<IndexerSearchPageReservation> {
        let permit = self.reservations.clone().acquire_owned().await.ok()?;
        Some(IndexerSearchPageReservation {
            sender: self.sender.clone(),
            permit: Some(permit),
        })
    }

    pub async fn send(
        &self,
        results: Vec<IndexerSearchResult>,
    ) -> Result<(), tokio::sync::mpsc::error::SendError<()>> {
        let Some(reservation) = self.reserve().await else {
            return Err(tokio::sync::mpsc::error::SendError(()));
        };
        reservation.send(results).await
    }
}

impl IndexerSearchPageReservation {
    pub async fn send(
        mut self,
        results: Vec<IndexerSearchResult>,
    ) -> Result<(), tokio::sync::mpsc::error::SendError<()>> {
        self.sender
            .send(IndexerSearchPage {
                results,
                _reservation: self.permit.take(),
            })
            .await
            .map_err(|_| tokio::sync::mpsc::error::SendError(()))
    }
}

/// Why an indexer HTTP request was issued. This is diagnostic metadata only;
/// search routing continues to use [`SearchMode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IndexerErrorOperation {
    ConnectionTest,
    InteractiveSearch,
    AutomaticSearch,
    RssSync,
    IndexerAction,
    ManagementSync,
    CapsRefresh,
}

impl IndexerErrorOperation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConnectionTest => "connection_test",
            Self::InteractiveSearch => "interactive_search",
            Self::AutomaticSearch => "automatic_search",
            Self::RssSync => "rss_sync",
            Self::IndexerAction => "indexer_action",
            Self::ManagementSync => "management_sync",
            Self::CapsRefresh => "caps_refresh",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "connection_test" => Some(Self::ConnectionTest),
            "interactive_search" => Some(Self::InteractiveSearch),
            "automatic_search" => Some(Self::AutomaticSearch),
            "rss_sync" => Some(Self::RssSync),
            "indexer_action" => Some(Self::IndexerAction),
            "management_sync" => Some(Self::ManagementSync),
            "caps_refresh" => Some(Self::CapsRefresh),
            _ => None,
        }
    }
}

/// Stable, operator-facing classification for a persisted indexer error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IndexerErrorClassification {
    NewznabInvalidApiKey,
    NewznabAccountSuspended,
    NewznabInsufficientPrivileges,
    NewznabRegistrationDenied,
    NewznabRegistrationsClosed,
    NewznabInvalidRegistration,
    NewznabInvalidRegistrationEmail,
    NewznabRegistrationFailed,
    NewznabMissingParameter,
    NewznabIncorrectParameter,
    NewznabNoSuchFunction,
    NewznabFunctionNotAvailable,
    NewznabNoSuchItem,
    NewznabRequestLimitReached,
    NewznabDownloadLimitReached,
    NewznabUnknownError,
    NewznabApiDisabled,
    HttpBadRequest,
    HttpUnauthorized,
    HttpForbidden,
    HttpNotFound,
    HttpRequestTimeout,
    HttpRateLimited,
    HttpServerError,
    Unknown,
}

impl IndexerErrorClassification {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NewznabInvalidApiKey => "newznab_invalid_api_key",
            Self::NewznabAccountSuspended => "newznab_account_suspended",
            Self::NewznabInsufficientPrivileges => "newznab_insufficient_privileges",
            Self::NewznabRegistrationDenied => "newznab_registration_denied",
            Self::NewznabRegistrationsClosed => "newznab_registrations_closed",
            Self::NewznabInvalidRegistration => "newznab_invalid_registration",
            Self::NewznabInvalidRegistrationEmail => "newznab_invalid_registration_email",
            Self::NewznabRegistrationFailed => "newznab_registration_failed",
            Self::NewznabMissingParameter => "newznab_missing_parameter",
            Self::NewznabIncorrectParameter => "newznab_incorrect_parameter",
            Self::NewznabNoSuchFunction => "newznab_no_such_function",
            Self::NewznabFunctionNotAvailable => "newznab_function_not_available",
            Self::NewznabNoSuchItem => "newznab_no_such_item",
            Self::NewznabRequestLimitReached => "newznab_request_limit_reached",
            Self::NewznabDownloadLimitReached => "newznab_download_limit_reached",
            Self::NewznabUnknownError => "newznab_unknown_error",
            Self::NewznabApiDisabled => "newznab_api_disabled",
            Self::HttpBadRequest => "http_bad_request",
            Self::HttpUnauthorized => "http_unauthorized",
            Self::HttpForbidden => "http_forbidden",
            Self::HttpNotFound => "http_not_found",
            Self::HttpRequestTimeout => "http_request_timeout",
            Self::HttpRateLimited => "http_rate_limited",
            Self::HttpServerError => "http_server_error",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "newznab_invalid_api_key" => Self::NewznabInvalidApiKey,
            "newznab_account_suspended" => Self::NewznabAccountSuspended,
            "newznab_insufficient_privileges" => Self::NewznabInsufficientPrivileges,
            "newznab_registration_denied" => Self::NewznabRegistrationDenied,
            "newznab_registrations_closed" => Self::NewznabRegistrationsClosed,
            "newznab_invalid_registration" => Self::NewznabInvalidRegistration,
            "newznab_invalid_registration_email" => Self::NewznabInvalidRegistrationEmail,
            "newznab_registration_failed" => Self::NewznabRegistrationFailed,
            "newznab_missing_parameter" => Self::NewznabMissingParameter,
            "newznab_incorrect_parameter" => Self::NewznabIncorrectParameter,
            "newznab_no_such_function" => Self::NewznabNoSuchFunction,
            "newznab_function_not_available" => Self::NewznabFunctionNotAvailable,
            "newznab_no_such_item" => Self::NewznabNoSuchItem,
            "newznab_request_limit_reached" => Self::NewznabRequestLimitReached,
            "newznab_download_limit_reached" => Self::NewznabDownloadLimitReached,
            "newznab_unknown_error" => Self::NewznabUnknownError,
            "newznab_api_disabled" => Self::NewznabApiDisabled,
            "http_bad_request" => Self::HttpBadRequest,
            "http_unauthorized" => Self::HttpUnauthorized,
            "http_forbidden" => Self::HttpForbidden,
            "http_not_found" => Self::HttpNotFound,
            "http_request_timeout" => Self::HttpRequestTimeout,
            "http_rate_limited" => Self::HttpRateLimited,
            "http_server_error" => Self::HttpServerError,
            "unknown" => Self::Unknown,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedIndexerHttpHeader {
    pub name: String,
    pub value: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedIndexerHttpResponse {
    pub status: u16,
    pub headers: Vec<CapturedIndexerHttpHeader>,
    /// Shared with whoever else reads the same response, so keeping it here
    /// holds no second copy.
    pub body: bytes::Bytes,
}

#[derive(Clone, Debug)]
pub struct NewIndexerError {
    pub id: String,
    pub indexer_id: String,
    pub indexer_name: String,
    pub operation: IndexerErrorOperation,
    pub classification: IndexerErrorClassification,
    pub provider_error_code: Option<u16>,
    pub message: String,
    pub content_type: Option<String>,
    /// Present only when the upstream returned an HTTP response.
    pub response: Option<CapturedIndexerHttpResponse>,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone, Debug)]
pub struct IndexerErrorSummary {
    pub id: String,
    pub indexer_id: String,
    pub indexer_name: String,
    pub operation: IndexerErrorOperation,
    /// Present only when the upstream returned an HTTP response.
    pub http_status: Option<u16>,
    pub classification: IndexerErrorClassification,
    pub provider_error_code: Option<u16>,
    pub message: String,
    pub content_type: Option<String>,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone, Debug)]
pub struct IndexerErrorDetail {
    pub summary: IndexerErrorSummary,
    /// Present only when the upstream returned an HTTP response.
    pub response: Option<CapturedIndexerHttpResponse>,
}

#[derive(Clone, Debug)]
pub struct IndexerErrorPage {
    pub items: Vec<IndexerErrorSummary>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug)]
pub struct JwtAuthConfig {
    pub issuer: String,
    /// Keys the stored hashes of API keys, OAuth tokens and indexer client
    /// keys. It never changes for an instance, or every stored credential
    /// stops verifying.
    pub jwt_signing_salt: String,
    /// Keys the per-user session and JWT signing keys. Kept apart from
    /// `jwt_signing_salt` so it can be derived from the instance's own
    /// encryption master key instead of a value shipped in the binary.
    pub session_signing_salt: String,
}

impl JwtAuthConfig {
    /// HKDF-SHA256 info label for the session signing salt. Changing it
    /// signs every session out, so a new derivation gets a new version.
    pub const SESSION_SIGNING_SALT_INFO: &'static [u8] = b"scryer/session-signing-salt/v1";

    /// The session signing salt: an explicit `SCRYER_JWT_SIGNING_SECRET` when
    /// the operator sets one, unchanged, and otherwise the salt derived from
    /// the encryption master key.
    pub fn select_session_signing_salt(
        explicit_secret: Option<&str>,
        master_key_base64: &str,
    ) -> Result<String, String> {
        match explicit_secret {
            Some(secret) => Ok(secret.to_string()),
            None => Self::derive_session_signing_salt(master_key_base64),
        }
    }

    /// Derives the session signing salt from the instance's encryption master
    /// key (standard base64, 32 bytes) with HKDF-SHA256.
    pub fn derive_session_signing_salt(master_key_base64: &str) -> Result<String, String> {
        use aws_lc_rs::hkdf;

        let master_key = base64_simd::STANDARD
            .decode_to_vec(master_key_base64.trim())
            .map_err(|_| "encryption master key is not valid base64".to_string())?;
        if master_key.len() != 32 {
            return Err(format!(
                "encryption master key must be exactly 32 bytes, got {}",
                master_key.len()
            ));
        }
        let mut output = [0u8; 32];
        hkdf::Salt::new(hkdf::HKDF_SHA256, &[])
            .extract(&master_key)
            .expand(&[Self::SESSION_SIGNING_SALT_INFO], hkdf::HKDF_SHA256)
            .and_then(|okm| okm.fill(&mut output))
            .map_err(|_| "session signing salt derivation failed".to_string())?;
        Ok(base64_simd::URL_SAFE_NO_PAD.encode_to_string(output))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebauthnChallengeType {
    Registration,
    Authentication,
}

impl WebauthnChallengeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Registration => "registration",
            Self::Authentication => "authentication",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "registration" => Some(Self::Registration),
            "authentication" => Some(Self::Authentication),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebauthnChallengePurpose {
    StandaloneAuthentication,
    LoginVerification,
    AccountSecurityReauthentication,
    AccountRegistration,
    LoginEnrollment,
}

impl WebauthnChallengePurpose {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StandaloneAuthentication => "standalone_authentication",
            Self::LoginVerification => "login_verification",
            Self::AccountSecurityReauthentication => "account_security_reauthentication",
            Self::AccountRegistration => "account_registration",
            Self::LoginEnrollment => "login_enrollment",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "standalone_authentication" => Some(Self::StandaloneAuthentication),
            "login_verification" => Some(Self::LoginVerification),
            "account_security_reauthentication" => Some(Self::AccountSecurityReauthentication),
            "account_registration" => Some(Self::AccountRegistration),
            "login_enrollment" => Some(Self::LoginEnrollment),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginVerificationMethod {
    LocalPassword,
    Jellyfin,
    Emby,
    /// The single sign-on provider.
    Oidc,
    Plex,
}

/// Whether a finished enrolment may add to an account that has a second
/// factor already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorEnrollment {
    /// Asked for by a sign-in that found no factor: the account gets its first
    /// one or nothing.
    FirstOnly,
    /// Asked for by a signed-in user in their profile.
    Additional,
}

impl LoginVerificationMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LocalPassword => "local_password",
            Self::Jellyfin => "jellyfin",
            Self::Emby => "emby",
            Self::Oidc => "oidc",
            Self::Plex => "plex",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "local_password" => Some(Self::LocalPassword),
            "jellyfin" => Some(Self::Jellyfin),
            "emby" => Some(Self::Emby),
            "oidc" => Some(Self::Oidc),
            "plex" => Some(Self::Plex),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebauthnCredentialRecord {
    pub id: String,
    pub user_id: String,
    pub credential_id: String,
    pub credential_json: String,
    pub friendly_name: Option<String>,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

/// How many users have registered a passkey, and how many of those have no
/// other second factor (no TOTP), so a passkey is the only way they can finish
/// signing in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PasskeyEnrollmentCounts {
    pub users_with_passkeys: i64,
    pub passkey_only_users: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebauthnChallengeRecord {
    pub id: String,
    pub user_id: Option<String>,
    pub challenge_type: WebauthnChallengeType,
    pub purpose: WebauthnChallengePurpose,
    pub login_verification_challenge_id: Option<String>,
    /// Version of the interactive session that created this challenge.
    pub auth_session_version: Option<String>,
    pub state_json: String,
    pub created_at: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebauthnChallengeStart {
    pub challenge_id: String,
    pub options_json: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoginVerificationChallengeRecord {
    pub id: String,
    pub user_id: String,
    pub login_method: LoginVerificationMethod,
    pub persist_session: bool,
    pub allow_passkey: bool,
    pub allow_totp: bool,
    pub auth_session_version: Option<String>,
    pub created_at: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoginVerificationSatisfied {
    pub mfa_verified_until: Option<chrono::DateTime<chrono::Utc>>,
    /// Session version observed before a factor was verified. When
    /// `mfa_verified_until` is set, callers must bind the issued token to this
    /// version so an administrator reset cannot race token issuance.
    pub auth_session_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginVerificationRequirement {
    Satisfied(LoginVerificationSatisfied),
    EnrollmentRequired {
        auth_session_version: Option<String>,
    },
    Challenge(LoginVerificationChallengeRecord),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasskeySummary {
    pub id: String,
    pub friendly_name: Option<String>,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpCredentialRecord {
    pub id: String,
    pub user_id: String,
    pub secret_base32: String,
    pub algorithm: String,
    pub digits: i32,
    pub period_seconds: i32,
    pub last_accepted_step: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpEnrollmentChallengeRecord {
    pub id: String,
    pub user_id: String,
    /// Version of the interactive session that created this challenge.
    pub auth_session_version: Option<String>,
    pub secret_base32: String,
    pub algorithm: String,
    pub digits: i32,
    pub period_seconds: i32,
    pub created_at: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpRecoveryCodeRecord {
    pub id: String,
    pub user_id: String,
    pub code_hash: String,
    pub created_at: String,
    pub used_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpFailedAttemptRecord {
    pub id: String,
    pub user_id: String,
    pub attempted_at: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserAuthFactorStatus {
    pub has_mfa: bool,
    pub has_passkey: bool,
}

/// When an account was created and last signed in. Each is `None` when the
/// account row stores no value for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UserAccountTimestamps {
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub last_login_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Clone, Debug)]
pub struct UserLoginSnapshot {
    pub user: scryer_domain::User,
    pub auth_session_version: Option<String>,
}

#[derive(Clone, Debug)]
pub struct VerifiedLocalCredentials {
    pub user: scryer_domain::User,
    pub auth_session_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpStatus {
    pub enabled: bool,
    pub created_at: Option<String>,
    pub last_used_at: Option<String>,
    pub recovery_codes_remaining: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpEnrollmentStart {
    pub challenge_id: String,
    pub otpauth_url: String,
    pub secret_base32: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpEnrollmentComplete {
    pub status: TotpStatus,
    pub recovery_codes: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginFailureTimingClass {
    PasswordBackedLocal,
    FastMasked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JwtSessionScope {
    #[default]
    Full,
    MfaEnrollment,
    PasswordChangeRequired,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthenticatedTokenClaims {
    pub mfa_verified_until: Option<i64>,
    pub mfa_step_up_verified_until: Option<i64>,
    pub security_action_verified_until: Option<i64>,
    pub session_scope: JwtSessionScope,
    pub persist_session: bool,
    pub auth_session_version: Option<String>,
    pub password_change_required_after_enrollment: bool,
    pub oauth_client_id: Option<String>,
    pub oauth_grant_id: Option<String>,
    pub oauth_authorization_source: OAuthAuthorizationSource,
    pub actor_capabilities: scryer_domain::ActorCapabilityMask,
    pub sign_in: SessionSignIn,
    /// The paired device this session was given to; the session ends when
    /// the device is removed.
    pub paired_device_id: Option<String>,
    /// The first Unix second at which the token is no longer accepted.
    /// `None` when no token was sent.
    pub refused_from: Option<i64>,
}

impl AuthenticatedTokenClaims {
    /// When a connection opened with this token ends, in Unix seconds. An
    /// OAuth client's token is short and renewed while its connection stays:
    /// the grant is checked again on every operation instead.
    pub fn connection_ends_at(&self) -> Option<i64> {
        if self.is_oauth_access_token() {
            None
        } else {
            self.refused_from
        }
    }

    pub fn is_oauth_access_token(&self) -> bool {
        self.oauth_client_id.is_some() && self.oauth_grant_id.is_some()
    }

    pub fn has_partial_oauth_marker(&self) -> bool {
        self.oauth_client_id.is_some() ^ self.oauth_grant_id.is_some()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OAuthAuthorizationSource {
    #[default]
    Authenticated,
    Authless,
}

impl OAuthAuthorizationSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Authenticated => "authenticated",
            Self::Authless => "authless",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "authless" => Self::Authless,
            _ => Self::Authenticated,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        matches!(self, Self::Authenticated)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthClientRegistrationRecord {
    pub client_id: String,
    pub display_name: String,
    pub redirect_uris: Vec<String>,
    pub enabled: bool,
    /// Set at creation and never updated afterwards.
    pub kind: crate::oauth::OAuthClientKind,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiKeyProvisioningSource {
    User,
    Environment,
}

impl ApiKeyProvisioningSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Environment => "environment",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "user" => Some(Self::User),
            "environment" => Some(Self::Environment),
            _ => None,
        }
    }
}

/// What an API key may do. A full key acts with all of its owner's
/// permissions; a limited key holds a set of its own and acts only with
/// what both allow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiKeyAccess {
    Full,
    Limited(scryer_domain::PermissionSet),
}

impl ApiKeyAccess {
    /// The stored `access_kind`.
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Limited(_) => "limited",
        }
    }

    /// The key's own set, for a limited key.
    pub fn limit(&self) -> Option<&scryer_domain::PermissionSet> {
        match self {
            Self::Full => None,
            Self::Limited(set) => Some(set),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiKeyRecord {
    pub id: String,
    pub user_id: String,
    pub lookup_id: String,
    pub secret_hash: String,
    pub label: String,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,
    pub last_used_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub provisioning_source: ApiKeyProvisioningSource,
    pub access: ApiKeyAccess,
    /// Whether the key may call the MCP endpoint.
    pub mcp_access: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthAuthorizationCodeRecord {
    pub id: String,
    pub code_hash: String,
    pub client_id: String,
    pub user_id: String,
    /// Exact session epoch that approved this short-lived authorization code.
    /// The empty string represents an intentional database NULL epoch.
    pub auth_session_version: String,
    pub authorization_source: OAuthAuthorizationSource,
    pub redirect_uri: String,
    pub scope: String,
    /// Immutable Jellyfin-link binding approved with this authorization code.
    /// Both fields are absent unless the `jellyfin-link` scope was granted.
    pub jellyfin_connection_id: Option<String>,
    pub jellyfin_external_url: Option<String>,
    pub jellyfin_base_url: Option<String>,
    /// A keyed fingerprint, never the API key itself.
    pub jellyfin_api_key_hash: Option<String>,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub consumed_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthRefreshGrantRecord {
    pub id: String,
    pub family_id: String,
    pub user_id: String,
    pub authorization_source: OAuthAuthorizationSource,
    pub client_id: String,
    /// Exact redirect URI approved when this refresh grant was created.
    pub redirect_uri: String,
    pub scope: String,
    /// Immutable Jellyfin-link binding copied from the authorization code.
    pub jellyfin_connection_id: Option<String>,
    pub jellyfin_external_url: Option<String>,
    pub jellyfin_base_url: Option<String>,
    /// A keyed fingerprint, never the API key itself.
    pub jellyfin_api_key_hash: Option<String>,
    pub auth_session_version: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub last_used_at: Option<chrono::DateTime<chrono::Utc>>,
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,
    pub revoked_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthRefreshTokenRecord {
    pub id: String,
    pub grant_id: String,
    pub family_id: String,
    pub token_hash: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub consumed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Normalizes Jellyfin's GUID aliases to the single persisted N form: 32
/// lowercase hexadecimal characters, without hyphens. The all-zero UUID is
/// deliberately not a user identity.
pub fn canonicalize_jellyfin_user_id(value: &str) -> Option<String> {
    let value = value.trim();
    let compact = match value.len() {
        32 => value.to_string(),
        36 if value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        }) =>
        {
            value.replace('-', "")
        }
        _ => return None,
    };
    if compact.len() != 32
        || !compact.bytes().all(|byte| byte.is_ascii_hexdigit())
        || compact.bytes().all(|byte| byte == b'0')
    {
        return None;
    }
    Some(compact.to_ascii_lowercase())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthRefreshRotation {
    pub grant: OAuthRefreshGrantRecord,
    pub previous_token: OAuthRefreshTokenRecord,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OAuthRefreshRotationOutcome {
    Rotated(Box<OAuthRefreshRotation>),
    Unavailable,
    Reused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthConnectedAppRecord {
    pub grant_id: String,
    pub client_id: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_used_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct JwtClaims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub iss: String,
    #[serde(default)]
    pub username: String,
    /// Tokens Scryer issues carry no permissions: every request loads them
    /// live. The claim is still read so a token that carries app permissions
    /// is refused where it must not (OAuth access tokens).
    #[serde(
        default,
        rename = "appPermissions",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub app_permissions: Vec<String>,
    #[serde(default, rename = "mfaVerifiedUntil")]
    pub mfa_verified_until: Option<i64>,
    #[serde(default, rename = "mfaStepUpVerifiedUntil")]
    pub mfa_step_up_verified_until: Option<i64>,
    #[serde(default, rename = "securityActionVerifiedUntil")]
    pub security_action_verified_until: Option<i64>,
    #[serde(default, rename = "authScope")]
    pub auth_scope: JwtSessionScope,
    #[serde(default, rename = "persistSession")]
    pub persist_session: bool,
    #[serde(default, rename = "authSessionVersion")]
    pub auth_session_version: Option<String>,
    #[serde(default, rename = "passwordChangeRequiredAfterEnrollment")]
    pub password_change_required_after_enrollment: bool,
    #[serde(default, rename = "oauthClientId")]
    pub oauth_client_id: Option<String>,
    #[serde(default, rename = "oauthGrantId")]
    pub oauth_grant_id: Option<String>,
    #[serde(
        default,
        rename = "oauthAuthorizationSource",
        skip_serializing_if = "OAuthAuthorizationSource::is_authenticated"
    )]
    pub oauth_authorization_source: OAuthAuthorizationSource,
    #[serde(default, rename = "actorCapabilities")]
    pub actor_capabilities: Vec<String>,
    #[serde(
        default,
        rename = "signIn",
        skip_serializing_if = "SessionSignIn::is_scryer"
    )]
    pub sign_in: SessionSignIn,
    #[serde(
        default,
        rename = "pairedDeviceId",
        skip_serializing_if = "Option::is_none"
    )]
    pub paired_device_id: Option<String>,
}

/// Where the person behind a session signed in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionSignIn {
    /// At Scryer: a password, a passkey or a media server.
    #[default]
    Scryer,
    /// At the single sign-on provider.
    SingleSignOn,
}

impl SessionSignIn {
    pub fn is_scryer(&self) -> bool {
        *self == Self::Scryer
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct ReleaseCandidateTokenClaims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub iss: String,
    pub kind: String,
    pub title_id: String,
    pub scope_kind: String,
    pub scope_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexer_id: Option<String>,
    pub source_hint: String,
    pub source_kind: Option<DownloadSourceKind>,
    pub source_title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_ref: Option<String>,
    /// Absent on tokens minted before listing tickets existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listing_ref: Option<String>,
    /// Absent on tokens minted before torrent info-hash handoff existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    /// Absent on tokens minted before minimum-seeder admission existed, which
    /// reads as an unknown count and therefore stays eligible for the rest of
    /// that token's short TTL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seeders: Option<i64>,
    /// The quality profile key the candidate was searched for. Empty for the
    /// title's main profile and on tokens minted before added profiles existed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub profile_slot: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct BackupDownloadTokenClaims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub iss: String,
    pub kind: String,
    pub filename: String,
}

/// Lightweight summary of the collection that should represent a title in list
/// views, used to avoid N+1 queries when listing titles with their current
/// collection label.
#[derive(Clone, Debug)]
pub struct PrimaryCollectionSummary {
    pub title_id: String,
    pub label: Option<String>,
    pub ordered_path: Option<String>,
}

/// Aggregated media-file byte totals per title, used by title list views.
#[derive(Clone, Debug)]
pub struct TitleMediaSizeSummary {
    pub title_id: String,
    pub total_size_bytes: i64,
}

#[derive(Clone, Debug)]
pub struct CollectionMediaSizeSummary {
    pub title_id: String,
    pub collection_id: String,
    pub total_size_bytes: i64,
}

#[derive(Clone, Debug)]
pub struct EpisodeMediaSizeSummary {
    pub title_id: String,
    pub episode_id: String,
    pub total_size_bytes: i64,
}

/// Aggregated current quality tier per title, based on the lowest-quality live
/// media file linked to the title.
#[derive(Clone, Debug)]
pub struct TitleQualitySummary {
    pub title_id: String,
    pub quality_tier: String,
}

/// Primary movie media technical summary for title list projections.
#[derive(Clone, Debug)]
pub struct TitleMovieMediaSummary {
    pub title_id: String,
    pub resolution: Option<String>,
    pub hdr_format: Option<String>,
    pub audio_codec: Option<String>,
}

/// Aggregated current quality tier per movie title or per episodic item, based
/// on the lowest-quality live media file linked to that item.
#[derive(Clone, Debug)]
pub struct CutoffUnmetQualitySummary {
    pub title_id: String,
    pub episode_id: Option<String>,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub quality_tier: String,
    /// The quality profile the primary file is kept for; each profile's
    /// best primary file is its own row.
    pub profile_slot: scryer_domain::ProfileSlot,
}

/// The two derived acquisition-target kinds, and the movies search waits on.
/// `Missing` scopes have no primary file; `CutoffUpgrade` scopes have a file
/// whose quality is strictly below the effective profile cutoff. Both converge
/// the same way — they differ only in which derived query produces them and in
/// recency lane (upgrades are always cold: the file already plays).
/// `AwaitingAvailability` lists the monitored movies with no file whose
/// availability gate has not opened; they are not targets, so nothing searches
/// them until they become `Missing`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WantedKind {
    Missing,
    CutoffUpgrade,
    AwaitingAvailability,
}

impl WantedKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::CutoffUpgrade => "cutoff_upgrade",
            Self::AwaitingAvailability => "awaiting_availability",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "missing" => Some(Self::Missing),
            "cutoff_upgrade" => Some(Self::CutoffUpgrade),
            "awaiting_availability" => Some(Self::AwaitingAvailability),
            _ => None,
        }
    }
}

/// A monitored episode with no live primary media file — a raw candidate for the
/// derived missing-target set. Policy gates (air-date window, recency lane) are
/// applied by the application layer.
#[derive(Clone, Debug)]
pub struct MissingEpisodeCandidate {
    pub episode_id: String,
    pub title_id: String,
    pub library_id: String,
    pub title_facet: String,
    pub collection_id: Option<String>,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub air_date: Option<String>,
    pub title_created_at: String,
}

/// A monitored title with no live primary media file at all. The application
/// layer keeps only movie-shaped facets (episodic facets are covered per
/// episode) and applies the minimum-availability gate.
#[derive(Clone, Debug)]
pub struct MissingTitleCandidate {
    pub title_id: String,
    pub library_id: String,
    pub title_facet: String,
    pub min_availability: Option<String>,
    pub first_aired: Option<String>,
    pub digital_release_date: Option<String>,
    pub metadata_fetched: bool,
    pub movie_release_dates: Option<scryer_domain::MovieReleaseDates>,
    pub created_at: String,
}

/// A monitored series-movie link with no linked live media file. The
/// application layer applies the filler opt-in gate.
#[derive(Clone, Debug)]
pub struct MissingSeriesMovieLinkCandidate {
    pub series_movie_link_id: String,
    pub title_id: String,
    pub library_id: String,
    pub title_facet: String,
    pub continuity_status: Option<String>,
    pub movie_digital_release_date: Option<String>,
    pub link_created_at: String,
}

/// Raw candidates for the derived missing-target set: monitored, fileless
/// scopes straight from library state, in one sweep.
#[derive(Clone, Debug, Default)]
pub struct MissingScopeCandidates {
    pub episodes: Vec<MissingEpisodeCandidate>,
    pub titles: Vec<MissingTitleCandidate>,
    pub series_movie_links: Vec<MissingSeriesMovieLinkCandidate>,
}

/// Aggregated episode progress counts per title.
///
/// `owned_episodes`, `monitored_episodes` and `total_episodes` exclude specials
/// and unnamed, TBA or undated placeholder episodes. The `episodes_*` and
/// `episode_records_total` counts read every episode of the title, specials
/// included, and follow the series progress definition: progress is
/// `episodes_on_disk / episodes_expected`.
#[derive(Clone, Debug)]
pub struct TitleEpisodeProgressSummary {
    pub title_id: String,
    pub owned_episodes: i64,
    pub monitored_episodes: i64,
    pub total_episodes: i64,
    /// Episodes with a live primary file.
    pub episodes_on_disk: i64,
    /// Episodes that are monitored and have aired, plus any episode on disk.
    pub episodes_expected: i64,
    /// Every episode record of the title.
    pub episode_records_total: i64,
}

/// Compact availability information for an episode row. This intentionally
/// excludes the full media-file payload used by the expanded episode panel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpisodeMediaAvailabilityState {
    Available,
    PendingScan,
    ScanFailed,
    ReviewRequired,
    Missing,
    Unmonitored,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EpisodeMediaAvailability {
    pub title_id: String,
    pub episode_id: String,
    pub state: EpisodeMediaAvailabilityState,
    pub primary_quality_label: Option<String>,
}

pub fn derive_primary_quality_label(
    video_width: Option<i32>,
    video_height: Option<i32>,
    quality_label: Option<&str>,
    resolution: Option<&str>,
) -> Option<String> {
    // Use the scan's dimension thresholds for every quality tier.
    match crate::media::release_labels::quality_from_video_dimensions(video_width, video_height) {
        Some("2160p") => return Some("4K".to_string()),
        Some(quality) => {
            return Some(quality.to_string());
        }
        None => {}
    }
    stored_quality_label(quality_label, resolution).map(ToOwned::to_owned)
}

/// A stored file's quality from its stored labels alone: its quality label,
/// or its scanned resolution when it has none.
pub(crate) fn stored_quality_label<'a>(
    quality_label: Option<&'a str>,
    resolution: Option<&'a str>,
) -> Option<&'a str> {
    quality_label
        .map(str::trim)
        .filter(|label| !label.is_empty())
        .or_else(|| resolution.map(str::trim).filter(|label| !label.is_empty()))
}

#[cfg(all(test, unit_test_group = "4"))]
mod primary_quality_label_tests {
    use super::derive_primary_quality_label;

    #[test]
    fn cropped_and_padded_dimensions_use_the_scanned_quality_tier() {
        for (width, height, expected) in [
            (1916, 1076, "1080p"),
            (1920, 1088, "1080p"),
            (1920, 800, "1080p"),
            (1916, 800, "1080p"),
            (1280, 720, "720p"),
            (1276, 716, "720p"),
            (1276, 536, "720p"),
            (2556, 1068, "1440p"),
            (2560, 1080, "1440p"),
            (2560, 1440, "1440p"),
            (3836, 2156, "4K"),
            (3836, 1600, "4K"),
            (7680, 4320, "4320p"),
            (720, 576, "576p"),
            (854, 480, "480p"),
            (640, 360, "480p"),
        ] {
            assert_eq!(
                derive_primary_quality_label(Some(width), Some(height), Some("720p"), None),
                Some(expected.to_string()),
                "dimensions {width}x{height}"
            );
        }
    }

    #[test]
    fn unclassified_dimensions_use_stored_metadata_without_literal_height_labels() {
        for (width, height) in [
            (None, Some(536)),
            (Some(0), Some(360)),
            (Some(-1), Some(360)),
            (None, None),
        ] {
            assert_eq!(
                derive_primary_quality_label(width, height, Some(" 720p "), Some("1080p")),
                Some("720p".into())
            );
            assert_eq!(
                derive_primary_quality_label(width, height, Some(" "), Some(" 360p ")),
                Some("360p".into())
            );
            assert_eq!(
                derive_primary_quality_label(width, height, None, None),
                None
            );
        }
    }

    #[test]
    fn prefers_dimensions_then_stored_quality_metadata() {
        assert_eq!(
            derive_primary_quality_label(Some(3840), Some(1080), Some("1080p"), None),
            Some("4K".to_string())
        );
        assert_eq!(
            derive_primary_quality_label(Some(1920), Some(720), Some("720p"), None),
            Some("1080p".to_string())
        );
        assert_eq!(
            derive_primary_quality_label(Some(1280), Some(1080), Some("1080p"), None),
            Some("1080p".to_string())
        );
        assert_eq!(
            derive_primary_quality_label(None, Some(576), Some("1080p"), None),
            Some("576p".to_string())
        );
        assert_eq!(
            derive_primary_quality_label(None, None, Some("  WEB  "), Some("1080p")),
            Some("WEB".to_string())
        );
        assert_eq!(
            derive_primary_quality_label(None, None, Some("  "), Some("  480p  ")),
            Some("480p".to_string())
        );
    }
}

/// Aggregated episode progress counts per collection.
///
/// `owned_episodes`, `monitored_episodes` and `total_episodes` exclude
/// unnamed, TBA or undated placeholder episodes; `episodes_on_disk`,
/// `episodes_expected`, `episodes_aired` and `episode_records_total` read
/// every episode.
#[derive(Clone, Debug)]
pub struct CollectionEpisodeProgressSummary {
    pub collection_id: String,
    pub owned_episodes: i64,
    pub monitored_episodes: i64,
    pub total_episodes: i64,
    pub episode_records_total: i64,
    /// Episodes with a live primary file.
    pub episodes_on_disk: i64,
    /// Episodes that are monitored and have aired, plus any episode on disk.
    pub episodes_expected: i64,
    /// Episodes that have aired, monitored or not, plus any episode on disk.
    pub episodes_aired: i64,
}

#[derive(Clone, Debug)]
pub struct DiskSpaceInfo {
    pub path: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimePathStyle {
    Unix,
    Windows,
}

impl RuntimePathStyle {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Unix
        }
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod runtime_path_style_tests {
    use super::RuntimePathStyle;

    #[test]
    #[cfg(unix)]
    fn current_is_unix_on_unix() {
        assert_eq!(RuntimePathStyle::current(), RuntimePathStyle::Unix);
    }

    #[test]
    #[cfg(windows)]
    fn current_is_windows_on_windows() {
        assert_eq!(RuntimePathStyle::current(), RuntimePathStyle::Windows);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DashboardImportKind {
    Imported,
    NewImport,
    Upgrade,
}

#[derive(Clone, Debug)]
pub struct DashboardImportEvidence {
    pub import_id: Option<String>,
    pub title_id: Option<String>,
    pub episode_id: Option<String>,
    pub is_upgrade: bool,
    pub imported_media_file_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DashboardRecentImport {
    pub record: scryer_domain::TitleHistoryRecord,
    pub episode: Option<scryer_domain::Episode>,
    pub kind: DashboardImportKind,
}

#[derive(Clone, Debug)]
pub struct SystemHealth {
    pub service_ready: bool,
    pub db_path: String,
    pub datastore_engine: String,
    pub datastore_migration_key: Option<String>,
    pub runtime_path_style: RuntimePathStyle,
    pub total_titles: usize,
    pub monitored_titles: usize,
    pub total_users: usize,
    pub titles_movie: usize,
    pub titles_series: usize,
    pub titles_anime: usize,
    pub titles_other: usize,
    pub recent_events: usize,
    pub recent_event_preview: Vec<String>,
    pub db_migration_version: Option<String>,
    pub indexer_stats: Vec<IndexerQueryStats>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SmgVersionCompatibilityNotice {
    pub status: SmgVersionCompatibilityStatus,
    pub minimum_version: String,
    pub your_version: String,
    pub message: String,
    pub upgrade_deadline: Option<String>,
}

/// SMG's compatibility verdict for this Scryer version, as SMG sends it and
/// as the stored notice keeps it. Read without regard to ASCII case; a value
/// this release does not know keeps its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmgVersionCompatibilityStatus {
    Supported,
    Deprecated,
    Blocked,
    Unknown,
    Unrecognized(String),
}

impl SmgVersionCompatibilityStatus {
    pub fn from_wire(value: &str) -> Self {
        const KNOWN: [(&str, SmgVersionCompatibilityStatus); 4] = [
            ("supported", SmgVersionCompatibilityStatus::Supported),
            ("deprecated", SmgVersionCompatibilityStatus::Deprecated),
            ("blocked", SmgVersionCompatibilityStatus::Blocked),
            ("unknown", SmgVersionCompatibilityStatus::Unknown),
        ];
        KNOWN
            .into_iter()
            .find(|(wire, _)| value.eq_ignore_ascii_case(wire))
            .map_or_else(
                || Self::Unrecognized(value.to_owned()),
                |(_, status)| status,
            )
    }

    /// The wire text: the lower-case name of a known verdict, or the text
    /// sent for one this release does not know.
    pub fn as_wire(&self) -> &str {
        match self {
            Self::Supported => "supported",
            Self::Deprecated => "deprecated",
            Self::Blocked => "blocked",
            Self::Unknown => "unknown",
            Self::Unrecognized(text) => text,
        }
    }

    pub fn into_wire(self) -> String {
        match self {
            Self::Unrecognized(text) => text,
            known @ (Self::Supported | Self::Deprecated | Self::Blocked | Self::Unknown) => {
                known.as_wire().to_owned()
            }
        }
    }
}

impl std::fmt::Display for SmgVersionCompatibilityStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}

impl Serialize for SmgVersionCompatibilityStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_wire())
    }
}

impl<'de> Deserialize<'de> for SmgVersionCompatibilityStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct StatusVisitor;

        impl serde::de::Visitor<'_> for StatusVisitor {
            type Value = SmgVersionCompatibilityStatus;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a compatibility status string")
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(SmgVersionCompatibilityStatus::from_wire(value))
            }
        }

        deserializer.deserialize_str(StatusVisitor)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SmgScryerUpdateNotice {
    pub available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub latest_tag: String,
    pub release_url: Option<String>,
    pub published_at: Option<String>,
    pub checked_at: String,
}

#[derive(Clone, Debug)]
pub struct IndexerQueryStats {
    pub indexer_id: String,
    pub indexer_name: String,
    pub queries_last_24h: u32,
    pub successful_last_24h: u32,
    pub failed_last_24h: u32,
    /// Releases grabbed through this indexer in the trailing 24 hours.
    ///
    /// Scryer's own count of accepted download-client submissions, not a
    /// provider-reported quota counter like `grab_current`. It shares the
    /// in-memory rolling window that backs `queries_last_24h`, so it resets
    /// when the process restarts.
    pub grabs_last_24h: u32,
    pub last_query_at: Option<String>,
    /// Every HTTP request Scryer has sent to this indexer in the current quota
    /// window, counted at the send site.
    ///
    /// Unlike `queries_last_24h`, which counts search *runs* in an in-memory
    /// rolling window, this counts individual API calls — pagination, retries,
    /// RSS sweeps, caps refreshes and failures included — and is persisted, so
    /// it survives a restart and can be compared against the indexer's own
    /// quota page.
    pub api_requests_today: u32,
    /// When the current `api_requests_today` window opened, or `None` when the
    /// counter has never been persisted for this indexer.
    pub api_requests_window_started_at: Option<String>,
    /// UTC timestamp when corrected Scryer-owned request observation began.
    /// Counts on that first UTC day are intentionally partial.
    pub api_requests_observed_since: Option<String>,
    pub api_current: Option<u32>,
    pub api_max: Option<u32>,
    pub grab_current: Option<u32>,
    pub grab_max: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BackupStatus {
    Creating,
    Ready,
    Invalid,
    Failed,
}

impl BackupStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Creating => "creating",
            Self::Ready => "ready",
            Self::Invalid => "invalid",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BackupTrigger {
    #[default]
    Manual,
    Auto,
}

impl BackupTrigger {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Auto => "auto",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupInfo {
    pub filename: String,
    pub size_bytes: u64,
    pub created_at: String,
    pub format_version: String,
    #[serde(default)]
    pub source_scryer_version: String,
    pub source_engine: String,
    pub source_migration_key: Option<String>,
    pub encrypted: bool,
    pub row_counts: BTreeMap<String, u64>,
    #[serde(default)]
    pub trigger: BackupTrigger,
    pub status: BackupStatus,
    pub error_message: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupDownloadTicket {
    pub token: String,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HealthCheckStatus {
    Ok,
    Warning,
    Error,
}

impl HealthCheckStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Debug)]
pub struct HealthCheckResult {
    pub source: crate::HealthCheckSource,
    pub status: HealthCheckStatus,
    pub message: String,
    /// The condition, as a stable code, for a check that reports one.
    pub reason: Option<crate::HealthCheckReason>,
    /// Counts the reason names, beside the sentence.
    pub facts: Vec<(&'static str, u64)>,
}

#[derive(Clone, Debug)]
pub struct HousekeepingReport {
    pub orphaned_media_files: u32,
    pub stale_release_decisions: u32,
    pub stale_release_attempts: u32,
    pub stale_indexer_errors: u32,
    pub stale_history_events: u32,
    pub stale_history_records: u32,
    /// Automatic imports marked failed because their download is no longer tracked.
    pub expired_pending_imports: u32,
    pub staged_nzb_artifacts_pruned: u32,
    pub recycled_purged: u32,
    /// Stale pending recycle entries committed so they become visible and expirable.
    pub recycled_pending_reconciled: u32,
    pub discovery_pruned_runs: u32,
    pub title_image_blobs_pruned: u32,
    pub ran_at: String,
}

impl HousekeepingReport {
    /// Whether the pass removed or settled anything.
    pub fn did_work(&self) -> bool {
        let Self {
            orphaned_media_files,
            stale_release_decisions,
            stale_release_attempts,
            stale_indexer_errors,
            stale_history_events,
            stale_history_records,
            expired_pending_imports,
            staged_nzb_artifacts_pruned,
            recycled_purged,
            recycled_pending_reconciled,
            discovery_pruned_runs,
            title_image_blobs_pruned,
            ran_at: _,
        } = self;
        [
            orphaned_media_files,
            stale_release_decisions,
            stale_release_attempts,
            stale_indexer_errors,
            stale_history_events,
            stale_history_records,
            expired_pending_imports,
            staged_nzb_artifacts_pruned,
            recycled_purged,
            recycled_pending_reconciled,
            discovery_pruned_runs,
            title_image_blobs_pruned,
        ]
        .into_iter()
        .any(|count| *count > 0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiTheme {
    Light,
    #[default]
    Dark,
    System,
}

impl UiTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiDateTimeFormat {
    #[default]
    Locale,
    Iso24h,
}

impl UiDateTimeFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Locale => "locale",
            Self::Iso24h => "iso24h",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "locale" => Some(Self::Locale),
            "iso24h" => Some(Self::Iso24h),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiDensity {
    Compact,
    #[default]
    Comfortable,
}

impl UiDensity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Comfortable => "comfortable",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "compact" => Some(Self::Compact),
            "comfortable" => Some(Self::Comfortable),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiSidebarMode {
    Collapsed,
    #[default]
    Expanded,
}

impl UiSidebarMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Expanded => "expanded",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "collapsed" => Some(Self::Collapsed),
            "expanded" => Some(Self::Expanded),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiDefaultLandingView {
    #[default]
    Movies,
    Series,
    Anime,
    Activity,
    Calendar,
    Wanted,
    History,
    Settings,
    System,
}

impl UiDefaultLandingView {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Movies => "movies",
            Self::Series => "series",
            Self::Anime => "anime",
            Self::Activity => "activity",
            Self::Calendar => "calendar",
            Self::Wanted => "wanted",
            Self::History => "history",
            Self::Settings => "settings",
            Self::System => "system",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "movies" => Some(Self::Movies),
            "series" => Some(Self::Series),
            "anime" => Some(Self::Anime),
            "activity" => Some(Self::Activity),
            "calendar" => Some(Self::Calendar),
            "wanted" => Some(Self::Wanted),
            "history" => Some(Self::History),
            "settings" => Some(Self::Settings),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiSettingsFacet {
    Movies,
    Series,
    Anime,
}

impl UiSettingsFacet {
    /// Every facet, in registry order.
    pub const ALL: [Self; 3] = [Self::Movies, Self::Series, Self::Anime];

    /// The facet the section shows.
    pub const fn facet(self) -> scryer_domain::MediaFacet {
        match self {
            Self::Movies => scryer_domain::MediaFacet::Movie,
            Self::Series => scryer_domain::MediaFacet::Series,
            Self::Anime => scryer_domain::MediaFacet::Anime,
        }
    }

    /// The section of a facet.
    pub fn from_facet(facet: &scryer_domain::MediaFacet) -> Self {
        match facet {
            scryer_domain::MediaFacet::Movie => Self::Movies,
            scryer_domain::MediaFacet::Series => Self::Series,
            scryer_domain::MediaFacet::Anime => Self::Anime,
        }
    }

    pub fn as_str(self) -> &'static str {
        crate::facet_definition(&self.facet()).section
    }

    /// Reads a section's word, or the facet's own name.
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        crate::facet_definitions()
            .iter()
            .find(|definition| definition.section == value || definition.id == value)
            .map(|definition| Self::from_facet(&definition.facet))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiTableViewMode {
    Compact,
    PosterTable,
}

impl UiTableViewMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::PosterTable => "poster-table",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "compact" => Some(Self::Compact),
            "poster-table" => Some(Self::PosterTable),
            _ => None,
        }
    }
}

/// The class of screen a catalog layout was chosen on; each keeps its own layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UiDeviceClass {
    #[default]
    Desktop,
    Mobile,
}

impl UiDeviceClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Mobile => "mobile",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "desktop" => Some(Self::Desktop),
            "mobile" => Some(Self::Mobile),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiCatalogViewMode {
    Compact,
    PosterTable,
    Poster,
    Graph,
}

impl UiCatalogViewMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::PosterTable => "poster-table",
            Self::Poster => "poster",
            Self::Graph => "graph",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "compact" => Some(Self::Compact),
            "poster-table" => Some(Self::PosterTable),
            "poster" => Some(Self::Poster),
            "graph" => Some(Self::Graph),
            _ => None,
        }
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod ui_settings_catalog_view_mode_tests {
    use super::UiCatalogViewMode;

    #[test]
    fn every_catalog_view_mode_round_trips_through_its_stored_text() {
        for mode in [
            UiCatalogViewMode::Compact,
            UiCatalogViewMode::PosterTable,
            UiCatalogViewMode::Poster,
            UiCatalogViewMode::Graph,
        ] {
            assert_eq!(UiCatalogViewMode::parse(mode.as_str()), Some(mode));
        }
        assert_eq!(
            UiCatalogViewMode::parse("graph"),
            Some(UiCatalogViewMode::Graph)
        );
        assert_eq!(UiCatalogViewMode::parse("map"), None);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiTableColumnSetting {
    pub device_class: UiDeviceClass,
    pub facet: UiSettingsFacet,
    pub table_view_mode: UiTableViewMode,
    pub column_id: String,
    pub column_order: i32,
    pub visible: bool,
}

/// The order a catalog is listed in. The key names a title sort the web
/// offers, kept as the web's identifier like a column id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiCatalogSort {
    pub key: String,
    pub direction: SortDirection,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiCatalogViewSetting {
    pub device_class: UiDeviceClass,
    pub facet: UiSettingsFacet,
    pub view_mode: UiCatalogViewMode,
    /// `None` when no sort was saved; the web then uses its default.
    pub sort: Option<UiCatalogSort>,
}

/// Saves one device class and facet's catalog layout without touching the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiCatalogViewUpdate {
    pub device_class: UiDeviceClass,
    pub facet: UiSettingsFacet,
    /// `None` keeps the stored view mode.
    pub view_mode: Option<UiCatalogViewMode>,
    /// `None` keeps the stored sort. A sort alone updates a saved layout; a
    /// layout is created with a view mode.
    pub sort: Option<UiCatalogSort>,
    /// `None` keeps the stored columns; a list replaces every column row of this
    /// device class and facet.
    pub columns: Option<Vec<UiTableColumnSetting>>,
}

/// Responsive breakpoint a dashboard layout was arranged for; each keeps its own layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiDashboardBreakpoint {
    Xs,
    Sm,
    Md,
    Lg,
}

impl UiDashboardBreakpoint {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "xs" => Some(Self::Xs),
            "sm" => Some(Self::Sm),
            "md" => Some(Self::Md),
            "lg" => Some(Self::Lg),
            _ => None,
        }
    }
}

/// One panel's place on a dashboard grid. The panel id and its settings are
/// opaque to the server: the web owns what a panel's settings mean.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiDashboardLayoutItem {
    pub panel_id: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// The panel's own settings, a JSON object, or `None` when it has none.
    pub settings: Option<serde_json::Value>,
}

/// The dashboard layout a user saved for one breakpoint. An empty item list is
/// a saved layout with every panel removed, not a missing one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiDashboardLayout {
    pub breakpoint: UiDashboardBreakpoint,
    pub columns: i32,
    pub items: Vec<UiDashboardLayoutItem>,
}

/// Curated appearance saved on the user profile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiPalette {
    #[default]
    Classic,
    ScryerDefault,
    Slate,
    Ocean,
    Forest,
    Plum,
    Ember,
    Graphite,
    Papyrus,
    Terminal,
    Arctic,
    HighContrast,
    Dune,
    Sequoia,
    Dusk,
    Lagoon,
    Psychosis,
    Neon,
    Reactor,
    Acid,
    Synthwave,
}

impl UiPalette {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Classic => "CLASSIC",
            Self::ScryerDefault => "SCRYER_DEFAULT",
            Self::Slate => "SLATE",
            Self::Ocean => "OCEAN",
            Self::Forest => "FOREST",
            Self::Plum => "PLUM",
            Self::Ember => "EMBER",
            Self::Graphite => "GRAPHITE",
            Self::Papyrus => "PAPYRUS",
            Self::Terminal => "TERMINAL",
            Self::Arctic => "ARCTIC",
            Self::HighContrast => "HIGH_CONTRAST",
            Self::Dune => "DUNE",
            Self::Sequoia => "SEQUOIA",
            Self::Dusk => "DUSK",
            Self::Lagoon => "LAGOON",
            Self::Psychosis => "PSYCHOSIS",
            Self::Neon => "NEON",
            Self::Reactor => "REACTOR",
            Self::Acid => "ACID",
            Self::Synthwave => "SYNTHWAVE",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "CLASSIC" => Some(Self::Classic),
            "SCRYER_DEFAULT" => Some(Self::ScryerDefault),
            "SLATE" => Some(Self::Slate),
            "OCEAN" => Some(Self::Ocean),
            "FOREST" => Some(Self::Forest),
            "PLUM" => Some(Self::Plum),
            "EMBER" => Some(Self::Ember),
            "GRAPHITE" => Some(Self::Graphite),
            "PAPYRUS" => Some(Self::Papyrus),
            "TERMINAL" => Some(Self::Terminal),
            "ARCTIC" => Some(Self::Arctic),
            "HIGH_CONTRAST" => Some(Self::HighContrast),
            "DUNE" => Some(Self::Dune),
            "SEQUOIA" => Some(Self::Sequoia),
            "DUSK" => Some(Self::Dusk),
            "LAGOON" => Some(Self::Lagoon),
            "PSYCHOSIS" => Some(Self::Psychosis),
            "NEON" => Some(Self::Neon),
            "REACTOR" => Some(Self::Reactor),
            "ACID" => Some(Self::Acid),
            "SYNTHWAVE" => Some(Self::Synthwave),
            _ => None,
        }
    }
}

/// Shape and material of the interface, chosen apart from its colours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiStyle {
    #[default]
    Standard,
    Square,
    Glass,
}

impl UiStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "STANDARD",
            Self::Square => "SQUARE",
            Self::Glass => "GLASS",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "STANDARD" => Some(Self::Standard),
            "SQUARE" => Some(Self::Square),
            "GLASS" => Some(Self::Glass),
            _ => None,
        }
    }
}

/// How a user left a guided tour. Either way the tour is not offered again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiTourOutcome {
    Completed,
    Skipped,
}

impl UiTourOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Skipped => "skipped",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "completed" => Some(Self::Completed),
            "skipped" => Some(Self::Skipped),
            _ => None,
        }
    }
}

/// A guided tour the user has finished or skipped. Tour ids are opaque here:
/// the web owns the tour registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiTourProgress {
    pub tour_id: String,
    pub outcome: UiTourOutcome,
    pub recorded_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiSettings {
    pub user_id: String,
    pub theme: UiTheme,
    pub palette: UiPalette,
    pub style: UiStyle,
    pub date_time_format: UiDateTimeFormat,
    pub highlight_color: Option<String>,
    pub secondary_color: Option<String>,
    pub high_contrast_mode: bool,
    pub reduce_motion: bool,
    pub hide_sponsor_button: bool,
    /// Discovery section grids leave out titles already in a library.
    pub discovery_grid_hide_owned: bool,
    /// Discovery section grids leave out titles with a pending request.
    pub discovery_grid_hide_requested: bool,
    /// Discovery suggestions leave out movies the user watched and rank series
    /// they are well into lower.
    pub discovery_hide_watched: bool,
    /// The user asked for adult titles. Off unless they do. Shown only while
    /// the instance allows adult content too: ask
    /// [`crate::AppUseCase::adult_titles_for`], never this.
    pub discovery_show_adult: crate::AdultOptIn,
    /// Where no saved filter is the default, a catalog reopens with the
    /// filters and sort last used.
    pub restore_last_catalog_filters: bool,
    pub density: UiDensity,
    pub sidebar_mode: UiSidebarMode,
    pub default_landing_view: UiDefaultLandingView,
    /// Facets the user hid from navigation, discovery and pickers. Never all
    /// of them; registry order, no duplicates.
    pub hidden_facets: Vec<UiSettingsFacet>,
    /// Interface language code chosen by the user; `None` follows the browser.
    pub language: Option<String>,
    pub table_columns: Vec<UiTableColumnSetting>,
    pub catalog_views: Vec<UiCatalogViewSetting>,
    /// Saved dashboard layouts, one per breakpoint that has one.
    pub dashboard_layouts: Vec<UiDashboardLayout>,
    /// Guided tours the user has finished or skipped.
    pub tours: Vec<UiTourProgress>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiSettingsUpdate {
    pub theme: UiTheme,
    pub palette: UiPalette,
    pub style: UiStyle,
    pub date_time_format: UiDateTimeFormat,
    pub highlight_color: Option<String>,
    pub secondary_color: Option<String>,
    pub high_contrast_mode: bool,
    pub reduce_motion: bool,
    pub hide_sponsor_button: bool,
    /// Discovery section grids leave out titles already in a library.
    pub discovery_grid_hide_owned: bool,
    /// Discovery section grids leave out titles with a pending request.
    pub discovery_grid_hide_requested: bool,
    /// Discovery suggestions leave out movies the user watched and rank series
    /// they are well into lower.
    pub discovery_hide_watched: bool,
    /// The user asked for adult titles. Off unless they do. Shown only while
    /// the instance allows adult content too: ask
    /// [`crate::AppUseCase::adult_titles_for`], never this.
    pub discovery_show_adult: crate::AdultOptIn,
    /// Where no saved filter is the default, a catalog reopens with the
    /// filters and sort last used.
    pub restore_last_catalog_filters: bool,
    pub density: UiDensity,
    pub sidebar_mode: UiSidebarMode,
    pub default_landing_view: UiDefaultLandingView,
    /// Facets hidden from navigation, discovery and pickers.
    pub hidden_facets: Vec<UiSettingsFacet>,
    /// `None` keeps the stored language; `Some(None)` clears it.
    pub language: Option<Option<String>>,
    /// `None` keeps the stored columns; a list replaces all of them.
    pub table_columns: Option<Vec<UiTableColumnSetting>>,
}

impl UiSettings {
    pub fn defaults_for_user(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            theme: UiTheme::default(),
            palette: UiPalette::default(),
            style: UiStyle::default(),
            date_time_format: UiDateTimeFormat::default(),
            highlight_color: None,
            secondary_color: None,
            high_contrast_mode: false,
            reduce_motion: false,
            hide_sponsor_button: false,
            discovery_grid_hide_owned: true,
            discovery_grid_hide_requested: false,
            discovery_hide_watched: true,
            discovery_show_adult: crate::AdultOptIn::default(),
            restore_last_catalog_filters: true,
            density: UiDensity::default(),
            sidebar_mode: UiSidebarMode::default(),
            default_landing_view: UiDefaultLandingView::default(),
            hidden_facets: Vec::new(),
            language: None,
            table_columns: Vec::new(),
            catalog_views: Vec::new(),
            dashboard_layouts: Vec::new(),
            tours: Vec::new(),
            created_at: None,
            updated_at: None,
        }
    }
}

/// What a saved filter applies to. More scopes can join without changing
/// stored rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SavedFilterScope {
    Movies,
    Series,
    Anime,
    /// The Discover page's filters.
    Discover,
    /// The Wanted page's filters.
    Wanted,
    /// The Calendar's filters.
    Calendar,
    /// The History page's filters.
    History,
    /// The Files page's filters, shared by every facet's Files page.
    Files,
}

impl SavedFilterScope {
    pub const ALL: [Self; 8] = [
        Self::Movies,
        Self::Series,
        Self::Anime,
        Self::Discover,
        Self::Wanted,
        Self::Calendar,
        Self::History,
        Self::Files,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Movies => "movies",
            Self::Series => "series",
            Self::Anime => "anime",
            Self::Discover => "discover",
            Self::Wanted => "wanted",
            Self::Calendar => "calendar",
            Self::History => "history",
            Self::Files => "files",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scope| scope.as_str() == value)
    }
}

/// A named filter one user saved for one scope. Private to that user.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedFilter {
    pub id: String,
    pub user_id: String,
    pub scope: SavedFilterScope,
    pub name: String,
    /// The catalog filter as the web sends it. Opaque here: the catalog query
    /// validates it when it is applied.
    pub conditions: serde_json::Value,
    /// The sort and layout to restore with the filter, when the user chose to.
    pub view: Option<serde_json::Value>,
    /// The pages that open with this filter. A filter saved on one page can
    /// be the default of any page.
    pub default_for: Vec<SavedFilterScope>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// A saved filter to create.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedFilterDraft {
    pub scope: SavedFilterScope,
    pub name: String,
    pub conditions: serde_json::Value,
    pub view: Option<serde_json::Value>,
    /// Makes the filter the default of the page it is saved on.
    pub is_default: bool,
}

/// Changes to a saved filter. `None` keeps a field; `view: Some(None)` stops
/// remembering the sort and layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SavedFilterUpdate {
    pub name: Option<String>,
    pub conditions: Option<serde_json::Value>,
    pub view: Option<Option<serde_json::Value>>,
}

/// A server-owned file candidate. `canonical_path` never crosses the public API boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualImportSelectionCandidate {
    pub id: String,
    pub canonical_path: String,
    /// The file's size when the preview listed it. `None` on selections
    /// written before the size was kept.
    pub size_bytes: Option<i64>,
}

/// A durable selection of files rooted in a tracked completed download.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualImportSelection {
    pub id: String,
    pub actor_user_id: String,
    pub title_id: String,
    pub source_identity: crate::ClientJobLocator,
    pub canonical_download_id: Option<scryer_domain::download_identity::DownloadId>,
    pub release_evidence_json: Option<String>,
    /// Server-selected root that every candidate must remain beneath.
    pub trusted_source_root: String,
    /// Temporary archive workspace retained until the queued import completes.
    pub archive_workspace_root: Option<String>,
    pub candidates: Vec<ManualImportSelectionCandidate>,
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::{
        ExternalIdHint, ExternalIdProvider, LibraryScanHint, LibraryScanHintFacet,
        LibraryScanHintSet, LibraryScanHintSource, UiSettingsFacet,
        library_scan_file_full_path_key, library_scan_file_leaf_key,
        library_scan_folder_full_path_key, library_scan_folder_leaf_key,
        library_scan_hints_examined_by,
    };

    #[test]
    fn an_episodes_streams_are_those_of_its_analysed_files() {
        use crate::{AudioStreamDetail, EpisodeStreamFacts, SubtitleStreamDetail, TitleMediaFile};
        let audio = AudioStreamDetail {
            codec: Some("ac3".into()),
            profile: None,
            channels: Some(6),
            language: Some("eng".into()),
            name: None,
            bitrate_kbps: None,
        };
        let subtitle = SubtitleStreamDetail {
            codec: Some("dvd_subtitle".into()),
            language: Some("eng".into()),
            name: None,
            forced: false,
            default: false,
            commentary: false,
            hearing_impaired: false,
        };
        let file = |audios: usize, subtitles: usize| TitleMediaFile {
            scan_status: super::MediaFileScanStatus::Scanned,
            audio_streams: vec![audio.clone(); audios],
            subtitle_streams: vec![subtitle.clone(); subtitles],
            ..Default::default()
        };
        let facts = |files: &[TitleMediaFile]| {
            EpisodeStreamFacts::of_files(files).map(|facts| (facts.multi_audio, facts.subtitle))
        };
        assert_eq!(facts(&[]), None);
        assert_eq!(facts(&[TitleMediaFile::default()]), None, "not analysed");
        assert_eq!(facts(&[file(1, 0)]), Some((false, false)));
        assert_eq!(facts(&[file(3, 7)]), Some((true, true)));
        // Two files of one track each are no choice of tracks.
        assert_eq!(facts(&[file(1, 0), file(1, 1)]), Some((false, true)));
    }

    #[test]
    fn a_settings_section_reads_and_writes_one_facet() {
        use scryer_domain::MediaFacet;

        for (section, facet, word) in [
            (UiSettingsFacet::Movies, MediaFacet::Movie, "movies"),
            (UiSettingsFacet::Series, MediaFacet::Series, "series"),
            (UiSettingsFacet::Anime, MediaFacet::Anime, "anime"),
        ] {
            assert_eq!(section.facet(), facet);
            assert_eq!(UiSettingsFacet::from_facet(&facet), section);
            assert_eq!(section.as_str(), word);
            assert_eq!(UiSettingsFacet::parse(word), Some(section));
        }
        assert_eq!(
            UiSettingsFacet::parse(" movie "),
            Some(UiSettingsFacet::Movies)
        );
        for unknown in ["", "Movies", "tv", "music"] {
            assert_eq!(UiSettingsFacet::parse(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn library_scan_leaf_keys_ignore_root_and_separator_style() {
        let unix = library_scan_file_leaf_key(
            "/mnt/media/Fathomline (2021)/Season 01/Fathomline.S01E01.mkv",
        );
        let windows = library_scan_file_leaf_key(
            r"D:\Series\Fathomline (2021)\Season 01\Fathomline.S01E01.mkv",
        );
        assert_eq!(unix, windows);

        assert_eq!(
            library_scan_folder_leaf_key("/mnt/media/Fathomline (2021)"),
            library_scan_folder_leaf_key(r"D:\Series\Fathomline (2021)")
        );
    }

    #[test]
    fn library_scan_hint_set_resolves_conflicting_leaf_key_by_full_path() {
        let first_path = "/mnt/media/Fathomline (2021)/Season 01/Fathomline.S01E01.mkv";
        let second_path = "/other/Fathomline (2021)/Season 01/Fathomline.S01E01.mkv";
        let path_key = library_scan_file_leaf_key(first_path).expect("leaf key");
        let mut hints = LibraryScanHintSet::new();
        hints.push(LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportSonarr,
            facet: LibraryScanHintFacet::Series,
            path_key: path_key.clone(),
            full_path_key: library_scan_file_full_path_key(first_path),
            ids: vec![ExternalIdHint {
                provider: ExternalIdProvider::Tvdb,
                value: "366972".to_string(),
            }],
        });
        hints.push(LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportSonarr,
            facet: LibraryScanHintFacet::Series,
            path_key: path_key.clone(),
            full_path_key: library_scan_file_full_path_key(second_path),
            ids: vec![ExternalIdHint {
                provider: ExternalIdProvider::Tvdb,
                value: "999999".to_string(),
            }],
        });

        assert!(
            hints
                .hint_for_stored_path(LibraryScanHintFacet::Series, &path_key)
                .is_none()
        );
        let hint = hints
            .hint_for_scan_path(
                LibraryScanHintFacet::Series,
                &path_key,
                library_scan_file_full_path_key(first_path).as_deref(),
            )
            .expect("full path resolves conflict");
        assert_eq!(hint.ids[0].value, "366972");
    }

    fn synthetic_series_hint(index: usize) -> LibraryScanHint {
        let folder = format!("/media/synthetic-{index:06}");
        LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportSonarr,
            facet: LibraryScanHintFacet::Series,
            path_key: library_scan_folder_leaf_key(&folder).expect("leaf key"),
            full_path_key: library_scan_folder_full_path_key(&folder),
            ids: vec![ExternalIdHint {
                provider: ExternalIdProvider::Tvdb,
                value: (700_000 + index).to_string(),
            }],
        }
    }

    #[test]
    fn library_scan_hint_set_merges_ids_for_the_same_path() {
        let mut hints = LibraryScanHintSet::new();
        let mut first = synthetic_series_hint(1);
        first.ids.push(ExternalIdHint {
            provider: ExternalIdProvider::Imdb,
            value: "tt4100001".to_string(),
        });
        let path_key = first.path_key.clone();
        hints.push(first);
        let mut second = synthetic_series_hint(1);
        second.ids.push(ExternalIdHint {
            provider: ExternalIdProvider::Tmdb,
            value: "8100001".to_string(),
        });
        hints.push(second);

        let hint = hints
            .hint_for_stored_path(LibraryScanHintFacet::Series, &path_key)
            .expect("merged hint");
        assert_eq!(hint.ids.len(), 3);
        let merged = hints
            .hint_for_external_ids(
                LibraryScanHintFacet::Series,
                &[ExternalIdHint {
                    provider: ExternalIdProvider::Tmdb,
                    value: "8100001".to_string(),
                }],
            )
            .expect("merged id is indexed");
        assert_eq!(merged.path_key, path_key);
    }

    #[test]
    fn library_scan_hint_set_clears_ambiguous_hints_for_every_lookup() {
        let mut hints = LibraryScanHintSet::new();
        let first = synthetic_series_hint(2);
        let path_key = first.path_key.clone();
        let full_path_key = first.full_path_key.clone();
        let original_id = first.ids[0].clone();
        hints.push(first);
        let mut conflicting = synthetic_series_hint(2);
        conflicting.ids = vec![ExternalIdHint {
            provider: ExternalIdProvider::Tvdb,
            value: "900002".to_string(),
        }];
        hints.push(conflicting);

        assert!(
            hints
                .hint_for_stored_path(LibraryScanHintFacet::Series, &path_key)
                .is_none()
        );
        assert!(
            hints
                .hint_for_scan_path(
                    LibraryScanHintFacet::Series,
                    &path_key,
                    full_path_key.as_deref()
                )
                .is_none()
        );
        assert!(
            hints
                .hint_for_external_ids(LibraryScanHintFacet::Series, &[original_id])
                .is_none()
        );
    }

    #[test]
    fn library_scan_hint_set_ignores_the_other_facet() {
        let mut hints = LibraryScanHintSet::new();
        let hint = synthetic_series_hint(3);
        let path_key = hint.path_key.clone();
        let id = hint.ids[0].clone();
        hints.push(hint);

        assert!(
            hints
                .hint_for_stored_path(LibraryScanHintFacet::Movie, &path_key)
                .is_none()
        );
        assert!(
            hints
                .hint_for_external_ids(LibraryScanHintFacet::Movie, &[id])
                .is_none()
        );
    }

    /// A push or lookup reads a handful of stored hints however many are in the
    /// set. A linear walk would read tens of thousands per call, so this bound
    /// fails loudly on one without depending on how fast the machine is.
    const MAX_HINTS_EXAMINED_PER_CALL: u64 = 4;

    #[test]
    fn library_scan_hint_set_handles_a_leaf_key_shared_by_many_titles() {
        const HINTS: usize = 50_000;
        let mut hints = LibraryScanHintSet::new();
        let mut paths = Vec::new();
        let ((), push_examined) = library_scan_hints_examined_by(|| {
            for index in 0..HINTS {
                // Uniform episode naming makes every one of these share a leaf key.
                let path = format!("/media/synthetic-{index:06}/Season 01/S01E01.mkv");
                hints.push(LibraryScanHint {
                    source: LibraryScanHintSource::ExternalImportSonarr,
                    facet: LibraryScanHintFacet::Series,
                    path_key: library_scan_file_leaf_key(&path).expect("leaf key"),
                    full_path_key: library_scan_file_full_path_key(&path),
                    ids: vec![ExternalIdHint {
                        provider: ExternalIdProvider::Tvdb,
                        value: (500_000 + index).to_string(),
                    }],
                });
                paths.push(path);
            }
        });
        assert!(
            push_examined <= HINTS as u64 * MAX_HINTS_EXAMINED_PER_CALL,
            "pushing {HINTS} hints under one leaf key examined {push_examined} stored hints"
        );

        let leaf_key = library_scan_file_leaf_key(&paths[0]).expect("leaf key");
        // The leaf key alone is ambiguous, so it must not answer.
        assert!(
            hints
                .hint_for_stored_path(LibraryScanHintFacet::Series, &leaf_key)
                .is_none()
        );
        let mut lookups = 0_u64;
        let ((), lookup_examined) = library_scan_hints_examined_by(|| {
            for index in (0..HINTS).step_by(100) {
                let hint = hints
                    .hint_for_scan_path(
                        LibraryScanHintFacet::Series,
                        &leaf_key,
                        library_scan_file_full_path_key(&paths[index]).as_deref(),
                    )
                    .expect("full path disambiguates");
                assert_eq!(hint.ids[0].value, (500_000 + index).to_string());
                lookups += 1;
            }
        });
        assert!(
            lookup_examined <= lookups * MAX_HINTS_EXAMINED_PER_CALL,
            "{lookups} ambiguous-leaf lookups examined {lookup_examined} stored hints"
        );
    }

    #[test]
    fn library_scan_hint_set_examines_a_bounded_number_of_hints_at_two_hundred_thousand() {
        const HINTS: usize = 200_000;
        let mut hints = LibraryScanHintSet::new();
        let ((), push_examined) = library_scan_hints_examined_by(|| {
            for index in 0..HINTS {
                hints.push(synthetic_series_hint(index));
            }
        });
        assert!(
            push_examined <= HINTS as u64 * MAX_HINTS_EXAMINED_PER_CALL,
            "pushing {HINTS} hints examined {push_examined} stored hints"
        );

        let mut lookups = 0_u64;
        let ((), lookup_examined) = library_scan_hints_examined_by(|| {
            for index in (0..HINTS).step_by(200) {
                let folder = format!("/other-root/synthetic-{index:06}");
                let path_key = library_scan_folder_leaf_key(&folder).expect("leaf key");
                let hint = hints
                    .hint_for_scan_path(
                        LibraryScanHintFacet::Series,
                        &path_key,
                        library_scan_folder_full_path_key(&folder).as_deref(),
                    )
                    .expect("hint resolves by leaf key");
                assert_eq!(hint.ids[0].value, (700_000 + index).to_string());
                let by_id = hints
                    .hint_for_external_ids(
                        LibraryScanHintFacet::Series,
                        &[ExternalIdHint {
                            provider: ExternalIdProvider::Tvdb,
                            value: (700_000 + index).to_string(),
                        }],
                    )
                    .expect("hint resolves by id");
                assert_eq!(by_id.path_key, path_key);
                lookups += 2;
            }
        });
        assert!(
            lookup_examined <= lookups * MAX_HINTS_EXAMINED_PER_CALL,
            "{lookups} lookups against {HINTS} hints examined {lookup_examined} stored hints"
        );
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod pending_import_reason_class_tests {
    use super::PendingImportReasonClass;

    /// Pins the scanner reason codes this repo actually emits to their buckets.
    /// If a scanner code is renamed, this fails rather than silently
    /// reclassifying those rows as `Other`.
    #[test]
    fn scanner_reason_codes_map_to_expected_classes() {
        for (code, expected) in [
            (
                "no_metadata_search_results",
                PendingImportReasonClass::Unmatched,
            ),
            ("episode_lookup_failed", PendingImportReasonClass::Unmatched),
            ("no_metadata_match", PendingImportReasonClass::Unmatched),
            (
                "metadata_id_lookup_unresolved",
                PendingImportReasonClass::Unmatched,
            ),
            (
                "LIBRARY_SCAN_ANIDB_ID_UNKNOWN",
                PendingImportReasonClass::Unmatched,
            ),
            (
                "LIBRARY_SCAN_MAL_ID_UNKNOWN",
                PendingImportReasonClass::Unmatched,
            ),
            (
                "LIBRARY_SCAN_ANIDB_RECORD_UNAVAILABLE",
                PendingImportReasonClass::Unmatched,
            ),
            (
                "LIBRARY_SCAN_ANIME_CREATE_DISABLED",
                PendingImportReasonClass::Unmatched,
            ),
            // Held for the gateway's answer, not a failed match.
            (
                "LIBRARY_SCAN_ANIME_PENDING",
                PendingImportReasonClass::Other,
            ),
            (
                "LIBRARY_SCAN_GATEWAY_UNAVAILABLE",
                PendingImportReasonClass::Other,
            ),
            (
                "no_acceptable_metadata_match",
                PendingImportReasonClass::Ambiguous,
            ),
            (
                "skipped_file_metadata_unreadable",
                PendingImportReasonClass::QualityUnknown,
            ),
            ("episode_identity_missing", PendingImportReasonClass::Other),
            (
                "skipped_unusable_title_evidence",
                PendingImportReasonClass::Other,
            ),
            (
                "title_already_owns_another_folder",
                PendingImportReasonClass::Other,
            ),
        ] {
            assert_eq!(
                PendingImportReasonClass::from_reason_code(code),
                expected,
                "reason code {code} should classify as {expected:?}"
            );
        }
    }

    #[test]
    fn unknown_and_blank_reason_codes_fall_back_to_other() {
        assert_eq!(
            PendingImportReasonClass::from_reason_code("some_future_scanner_code"),
            PendingImportReasonClass::Other
        );
        assert_eq!(
            PendingImportReasonClass::from_reason_code(""),
            PendingImportReasonClass::Other
        );
    }

    #[test]
    fn surrounding_whitespace_does_not_defeat_classification() {
        assert_eq!(
            PendingImportReasonClass::from_reason_code("  no_metadata_search_results  "),
            PendingImportReasonClass::Unmatched
        );
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod indexer_search_identity_tests {
    use super::indexer_search_identity;
    use chrono::Utc;
    use scryer_domain::IndexerConfig;

    fn config() -> IndexerConfig {
        IndexerConfig {
            id: "idx-1".into(),
            name: "Synthetic Indexer".into(),
            provider_type: "newznab".into(),
            base_url: "https://indexer.example.test".into(),
            api_key_encrypted: Some("secret-a".into()),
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
            managed_metadata_json: Some(
                serde_json::json!({
                    "enable_rss": true,
                    "enable_automatic_search": true,
                    "display_name": "First",
                    "caps_snapshot": {"cosmetic": "embedded"},
                })
                .to_string(),
            ),
            caps_snapshot_json: Some(
                serde_json::json!({
                    "search": true,
                    "categories": [5000],
                    "display_name": "First",
                })
                .to_string(),
            ),
            last_health_status: None,
            last_error_code: None,
            last_error_message: None,
            last_error_at: None,
            config_json: Some(serde_json::json!({"api_path": "/api"}).to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn cosmetic_managed_metadata_and_caps_do_not_change_search_identity() {
        let original = config();
        let mut cosmetic = original.clone();
        cosmetic.managed_metadata_json = Some(
            serde_json::json!({
                "enable_rss": true,
                "enable_automatic_search": true,
                "display_name": "Second",
                "caps_snapshot": {"cosmetic": "changed"},
            })
            .to_string(),
        );
        cosmetic.caps_snapshot_json = Some(
            serde_json::json!({
                "search": true,
                "categories": [5000],
                "display_name": "Second",
            })
            .to_string(),
        );

        assert_eq!(
            indexer_search_identity(&original, Some(7)),
            indexer_search_identity(&cosmetic, Some(7))
        );
    }

    #[test]
    fn every_search_relevant_indexer_change_changes_identity() {
        let original = config();
        let original_identity = indexer_search_identity(&original, Some(7));
        let variants = [
            {
                let mut value = original.clone();
                value.base_url = "https://other.example.test".into();
                value
            },
            {
                let mut value = original.clone();
                value.api_key_encrypted = Some("secret-b".into());
                value
            },
            {
                let mut value = original.clone();
                value.proxy_config_id = Some("proxy-1".into());
                value
            },
            {
                let mut value = original.clone();
                value.managed_metadata_json = Some(
                    serde_json::json!({
                        "enable_rss": true,
                        "enable_automatic_search": false,
                    })
                    .to_string(),
                );
                value
            },
            {
                let mut value = original.clone();
                value.caps_snapshot_json = Some(
                    serde_json::json!({
                        "search": true,
                        "categories": [5000, 5070],
                    })
                    .to_string(),
                );
                value
            },
            {
                let mut value = original.clone();
                value.caps_snapshot_json = Some(
                    serde_json::json!({
                        "search": true,
                        "categories": [5000],
                        "limits_default": 100,
                        "limits_max": 200,
                    })
                    .to_string(),
                );
                value
            },
        ];

        for variant in variants {
            assert_ne!(
                original_identity,
                indexer_search_identity(&variant, Some(7))
            );
        }
    }

    #[test]
    fn managed_embedded_caps_are_used_when_no_direct_snapshot_exists() {
        let mut original = config();
        original.caps_snapshot_json = None;
        original.managed_metadata_json = Some(
            serde_json::json!({
                "enable_rss": true,
                "enable_automatic_search": true,
                "caps_snapshot": {"search": true, "categories": [5000]},
            })
            .to_string(),
        );
        let mut changed = original.clone();
        changed.managed_metadata_json = Some(
            serde_json::json!({
                "enable_rss": true,
                "enable_automatic_search": true,
                "caps_snapshot": {"search": true, "categories": [5000, 5070]},
            })
            .to_string(),
        );

        assert_ne!(
            indexer_search_identity(&original, Some(7)),
            indexer_search_identity(&changed, Some(7))
        );
    }

    #[test]
    fn jellyfin_user_ids_canonicalize_to_lowercase_n_form() {
        let canonical = "0123456789abcdef0123456789abcdef";
        assert_eq!(
            super::canonicalize_jellyfin_user_id(canonical).as_deref(),
            Some(canonical)
        );
        assert_eq!(
            super::canonicalize_jellyfin_user_id("01234567-89AB-CDEF-0123-456789ABCDEF").as_deref(),
            Some(canonical)
        );
        assert_eq!(
            super::canonicalize_jellyfin_user_id("0123456789ABCDEF0123456789ABCDEF").as_deref(),
            Some(canonical)
        );
        assert_eq!(
            super::canonicalize_jellyfin_user_id("00000000000000000000000000000000"),
            None
        );
        assert_eq!(
            super::canonicalize_jellyfin_user_id("00000000-0000-0000-0000-000000000000"),
            None
        );
        assert_eq!(
            super::canonicalize_jellyfin_user_id("01234567-89ab-cdef-0123-456789abcdeg"),
            None
        );
        assert_eq!(
            super::canonicalize_jellyfin_user_id("0123456789abcdef0123456789abcde"),
            None
        );
    }
}
