//! The grab side of the loop: find candidates, order them, decide one.
//!
//! ```text
//! Found → Parsed → Scored(announced) → Ranked → Decided → Grabbed
//! ```
//!
//! Each arrow has exactly one owner, and none of them is here:
//! [`crate::canonical_scoring`] scores, [`crate::acquisition::scoring`] ranks,
//! [`crate::admission`] decides. This module runs the sequence and records the
//! reason code, so a lane cannot acquire its own opinion about what a release
//! is worth.
//!
//! Two consequences of that split are worth stating, because they are what the
//! module is careful about:
//!
//! - **Listing metadata orders, it never scores.** Release age,
//!   indexer priority, seeders, votes and coverage preference decide which
//!   candidate is looked at first and never enter a number that gets persisted
//!   or compared across time — none of them can be reconstructed from a media
//!   row.
//! - **Whatever this lane grabs, import will accept.** The admission call
//!   here is the same function the import gate calls, over the same subject
//!   builder, under a *stricter* policy — so a release that clears the grab
//!   cannot be refused at import on the same facts.

use super::acquisition::{
    collection_download_submission_scope_for_wanted_item,
    direct_download_submission_scope_for_wanted_item,
};
use super::*;
use crate::acquisition_search_queries::{
    anidb_id_from_external_ids, build_movie_search_queries, build_search_queries,
    community_cour_anidb_id, community_numbering_context, community_numbering_queries,
    imdb_id_from_title, mal_id_from_external_ids, movie_text_search_query,
    tmdb_id_from_external_ids, tvdb_id_from_external_ids,
};
use crate::delay_profile::DelayProfile;
use crate::quality::release_parser::ParseDisposition;
use chrono::{DateTime, Utc};
use std::collections::HashSet;

/// Lookup keys that cannot identify a canonical title on their own. This
/// includes keys shared with another library title and the bare form of an
/// explicitly year-qualified canonical title such as `Tide Chart (2023)`.
#[derive(Clone, Debug, Default)]
pub(crate) struct TitleIdentityAmbiguity {
    pub(crate) shared_lookup_keys: Vec<String>,
    /// The names fetched for this release's anchors. The collision guard needs
    /// them to prove a spelling names only one library identity; it is `None`
    /// when nothing has fetched them, and the guard then refuses the match
    /// rather than guessing.
    pub(crate) spelling_index: Option<Arc<crate::title_matching::relaxed::SpellingCandidates>>,
}

impl TitleIdentityAmbiguity {
    pub(crate) fn from_shared_keys(shared_lookup_keys: Vec<String>) -> Self {
        Self {
            shared_lookup_keys,
            spelling_index: None,
        }
    }

    pub(crate) fn with_spelling_candidates(
        mut self,
        candidates: Arc<crate::title_matching::relaxed::SpellingCandidates>,
    ) -> Self {
        self.spelling_index = Some(candidates);
        self
    }

    fn from_year_qualified_canonical_key(canonical_key: &str, title_year: Option<i32>) -> Self {
        let Some(title_year) = title_year else {
            return Self::default();
        };
        let stripped = crate::import_title_resolution::strip_trailing_year_key(canonical_key);
        let suffix_matches_title_year = canonical_key
            .rsplit_once(' ')
            .is_some_and(|(_, suffix)| suffix == title_year.to_string());
        if suffix_matches_title_year && stripped != canonical_key && !stripped.is_empty() {
            return Self::from_shared_keys(vec![canonical_key.to_string()]);
        }
        Self::default()
    }

    fn merge(&mut self, other: Self) {
        if other.spelling_index.is_some() {
            self.spelling_index = other.spelling_index;
        }
        for key in other.shared_lookup_keys {
            if !self.shared_lookup_keys.contains(&key) {
                self.shared_lookup_keys.push(key);
            }
        }
    }

    /// True when an auto candidate must present a positive disambiguator.
    pub(crate) fn requires_disambiguator(&self) -> bool {
        !self.shared_lookup_keys.is_empty()
    }

    /// True when `key` is an alias only this title claims within the library
    /// collision set — the "unique alias hit" disambiguator.
    pub(crate) fn key_is_unique_to_title(&self, key: &str) -> bool {
        !self
            .shared_lookup_keys
            .iter()
            .any(|shared| shared.as_str() == key)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct CanonicalTitleEvidence {
    pub(crate) spelling_identity: crate::title_matching::relaxed::SpellingIdentity,
    pub(crate) lookup_keys: Vec<String>,
    pub(crate) canonical_key: String,
    pub(crate) year: Option<i32>,
    /// The requested episode's air year is direct season-scoped evidence.
    pub(crate) episode_release_years: HashSet<i32>,
    /// Explicit trailing years keyed by the distinct alias that carries them.
    /// A year only relaxes the veto when this exact alias matched.
    pub(crate) alias_release_years: HashMap<String, i32>,
    /// An alias's key without its own trailing year -> (the alias key, that
    /// year).
    pub(crate) alias_own_year: HashMap<String, (String, i32)>,
    pub(crate) parse_context: crate::ReleaseParseContext,
    /// Library-local collision data. Defaults to "not ambiguous" so every
    /// existing construction site keeps its behavior; the resolution paths
    /// attach real data through [`CanonicalTitleEvidence::with_ambiguity`].
    pub(crate) ambiguity: TitleIdentityAmbiguity,
}

impl CanonicalTitleEvidence {
    pub(crate) fn with_ambiguity(mut self, ambiguity: TitleIdentityAmbiguity) -> Self {
        self.ambiguity.merge(ambiguity);
        self
    }
}

/// How a parsed release name matched a canonical title, retained so the identity
/// check can tell a shared bare key from a unique alias.
#[derive(Clone, Debug)]
pub(crate) struct TitleEvidenceMatch {
    pub(crate) spelling: Option<crate::title_matching::relaxed::SpellingMatch>,
    /// The canonical lookup key that actually matched.
    pub(crate) matched_key: String,
    /// The release carries the title's year.
    pub(crate) year_corroborated: bool,
    /// Consistent raw/indexer ID evidence already established during spelling proof.
    pub(crate) id_corroborated: bool,
    /// A one-word alias is too weak to establish identity without an external
    /// id (or the title year, represented by `year_corroborated`).
    pub(crate) requires_external_id: bool,
    /// Proved only by the exact-unique movie key fallback.
    pub(crate) exact_unique: bool,
}

/// A candidate's title match proven from the raw release title.
#[derive(Clone, Debug)]
pub(crate) struct CandidateTitleMatch {
    pub(crate) evidence_match: Option<TitleEvidenceMatch>,
}

#[derive(Clone, Debug)]
pub(crate) struct ResolvedReleaseSearchSubject {
    pub(crate) title_id: String,
    /// The title's own quality profile, if it names one.
    pub(crate) title_quality_profile_id: Option<String>,
    pub(crate) title_evidence: CanonicalTitleEvidence,
    pub(crate) queries: Vec<String>,
    pub(crate) imdb_id: Option<String>,
    pub(crate) tmdb_id: Option<String>,
    pub(crate) tvdb_id: Option<String>,
    pub(crate) anidb_id: Option<String>,
    pub(crate) mal_id: Option<String>,
    pub(crate) category: String,
    pub(crate) owner_facet: MediaFacet,
    pub(crate) search_facet: MediaFacet,
    pub(crate) id_search_facet: Option<MediaFacet>,
    pub(crate) newznab_categories: Vec<String>,
    pub(crate) runtime_minutes: Option<i32>,
    pub(crate) season: Option<u32>,
    pub(crate) episode: Option<u32>,
    pub(crate) numbering_context: crate::IndexerSearchNumberingContext,
    pub(crate) absolute_episode: Option<u32>,
    pub(crate) subject_kind: ReleaseSearchSubjectKind,
    pub(crate) submission_scope: SubmissionScope,
    /// The subject is searched before its release window has settled — an
    /// episode within a day of its air date, or a movie not yet a day past
    /// availability. Coverage from such a search proves nothing about the
    /// released catalog, so it is fingerprinted apart from released coverage.
    pub(crate) pre_release: bool,
    /// The scoped episode's automatic acquisition window; absent for an unknown schedule.
    pub(crate) episode_search_not_before: Option<DateTime<Utc>>,
    /// The title's quality profile this subject is searched and scored for.
    /// Its own convergence key and coverage follow it; main keeps today's.
    pub(crate) profile_slot: scryer_domain::ProfileSlot,
}

/// How long after an air or availability date a search still counts as
/// pre-release: a date-only air date carries no broadcast time, and
/// indexers need time to carry a new release.
const PRE_RELEASE_SETTLE_HOURS: i64 = 24;

/// Whether an episode search runs before its air date has settled. An
/// episode without a readable air date is never pre-release.
pub(crate) fn episode_is_pre_release(air_date: Option<&str>, now: &DateTime<Utc>) -> bool {
    crate::acquisition::policy::parse_schedule_baseline_date(air_date)
        .is_some_and(|air| *now < air + chrono::Duration::hours(PRE_RELEASE_SETTLE_HOURS))
}

/// Whether a movie search runs before the movie has been released for a
/// settle window. A movie with no readable release date is never
/// pre-release, or its searches would be kept apart from released coverage
/// forever.
pub(crate) fn movie_is_pre_release(
    first_aired: Option<&str>,
    digital_release_date: Option<&str>,
    now: &DateTime<Utc>,
) -> bool {
    let readable = |date: &&str| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok();
    let first_aired = first_aired.filter(readable);
    let digital_release_date = digital_release_date.filter(readable);
    if first_aired.is_none() && digital_release_date.is_none() {
        return false;
    }
    !crate::acquisition::targets::movie_is_available_for_acquisition(
        first_aired,
        digital_release_date,
        "released",
        &(*now - chrono::Duration::hours(PRE_RELEASE_SETTLE_HOURS)),
    )
}

/// What an automatic search decided about one release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleaseAutoDecisionCode {
    Eligible,
    ParseAmbiguous,
    ParseUnparseable,
    NumberingPackUnresolved,
    TitleMismatch,
    EpisodeMismatch,
    EpisodeNotMonitored,
    EpisodeAvailabilityBlocked,
    AcquisitionPaused,
    AcquisitionStateUnavailable,
    CategoryMismatch,
    AmbiguousIdentity,
    QualityBlocked,
    NegativeScore,
    UpgradeRejected,
    CutoffReached,
    ProperForOldFile,
    AlreadyActive,
    QueuedBetterOrEqual,
    /// The release beats the one downloading for its scope, but an automatic
    /// grab is not submitted beside a download the client is still working.
    QueuedItemBlocksUpgrade,
    /// The same release is already held for another quality profile of the
    /// title; one download is not fetched twice.
    HeldForOtherProfile,
    DbBlocklisted,
    PendingDelay,
    MinimumAge,
    ReleaseAgeUnknown,
    ProtocolDisabled,
    DownloadClientUnavailable,
    /// The indexer no longer serves the release's download (it answered 404
    /// or 410). Not a verdict on the release, so nothing is blocklisted; only
    /// the pending row that waited for it is retired.
    DownloadSourceGone,
    RepackGroupMismatch,
    MinimumSeeders,
    MovieAvailabilityBlocked,
    PackBelowMissingThreshold,
    SubtitlesOnly,
    /// The release's numbering has more than one equally-good reading under the
    /// title's anime numbering bridge. A release nobody can place must not be
    /// grabbed on a coin toss.
    AnimeNumberingAmbiguous,
    /// A movie subject was offered a season, a pack or a multi-episode
    /// release. A film is one file; a name match does not make a pack one.
    EpisodicReleaseForMovie,
    /// A movie subject was offered a release whose year is more than a year
    /// away from the movie's own: a different film that shares the name.
    TitleYearMismatch,
    /// An automatic single-episode search was offered a season or a pack of
    /// three or more episodes. Packs belong to season searches, where the
    /// missing-episode threshold decides whether one is worth taking.
    PackForSingleEpisode,
}

impl ReleaseAutoDecisionCode {
    fn with_movie_availability(self, blocked: bool) -> Self {
        if blocked && !self.is_identity_refusal() && self != Self::MinimumSeeders {
            Self::MovieAvailabilityBlocked
        } else {
            self
        }
    }

    /// `None` for a code this build does not know.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "eligible" => Some(Self::Eligible),
            "parse_ambiguous" => Some(Self::ParseAmbiguous),
            "parse_unparseable" => Some(Self::ParseUnparseable),
            "numbering_pack_unresolved" => Some(Self::NumberingPackUnresolved),
            "title_mismatch" => Some(Self::TitleMismatch),
            "episode_mismatch" => Some(Self::EpisodeMismatch),
            "episode_not_monitored" => Some(Self::EpisodeNotMonitored),
            "episode_availability_blocked" => Some(Self::EpisodeAvailabilityBlocked),
            "acquisition_paused" => Some(Self::AcquisitionPaused),
            "acquisition_state_unavailable" => Some(Self::AcquisitionStateUnavailable),
            // Deliberately the same string the pre-submission gate records on
            // failed attempts, so both category vetoes read alike.
            "category_mismatch" => Some(Self::CategoryMismatch),
            "ambiguous_identity" => Some(Self::AmbiguousIdentity),
            "quality_blocked" => Some(Self::QualityBlocked),
            "negative_score" => Some(Self::NegativeScore),
            "upgrade_rejected" => Some(Self::UpgradeRejected),
            "cutoff_reached" => Some(Self::CutoffReached),
            "proper_for_old_file" => Some(Self::ProperForOldFile),
            "already_active" => Some(Self::AlreadyActive),
            "queued_better_or_equal" => Some(Self::QueuedBetterOrEqual),
            "queued_item_blocks_upgrade" => Some(Self::QueuedItemBlocksUpgrade),
            "held_for_other_profile" => Some(Self::HeldForOtherProfile),
            "db_blocklisted" => Some(Self::DbBlocklisted),
            "pending_delay" => Some(Self::PendingDelay),
            "minimum_age" => Some(Self::MinimumAge),
            "release_age_unknown" => Some(Self::ReleaseAgeUnknown),
            "protocol_disabled" => Some(Self::ProtocolDisabled),
            "download_client_unavailable" => Some(Self::DownloadClientUnavailable),
            "download_source_gone" => Some(Self::DownloadSourceGone),
            "repack_group_mismatch" => Some(Self::RepackGroupMismatch),
            "minimum_seeders" => Some(Self::MinimumSeeders),
            "movie_availability_blocked" => Some(Self::MovieAvailabilityBlocked),
            "pack_below_missing_threshold" => Some(Self::PackBelowMissingThreshold),
            "subtitles_only" => Some(Self::SubtitlesOnly),
            "anime_numbering_ambiguous" => Some(Self::AnimeNumberingAmbiguous),
            "episodic_release_for_movie" => Some(Self::EpisodicReleaseForMovie),
            "title_year_mismatch" => Some(Self::TitleYearMismatch),
            "pack_for_single_episode" => Some(Self::PackForSingleEpisode),
            _ => None,
        }
    }

    /// The code as stored and sent.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eligible => "eligible",
            Self::ParseAmbiguous => "parse_ambiguous",
            Self::ParseUnparseable => "parse_unparseable",
            Self::NumberingPackUnresolved => "numbering_pack_unresolved",
            Self::TitleMismatch => "title_mismatch",
            Self::EpisodeMismatch => "episode_mismatch",
            Self::EpisodeNotMonitored => "episode_not_monitored",
            Self::EpisodeAvailabilityBlocked => "episode_availability_blocked",
            Self::AcquisitionPaused => "acquisition_paused",
            Self::AcquisitionStateUnavailable => "acquisition_state_unavailable",
            Self::CategoryMismatch => "category_mismatch",
            Self::AmbiguousIdentity => "ambiguous_identity",
            Self::QualityBlocked => "quality_blocked",
            Self::NegativeScore => "negative_score",
            Self::UpgradeRejected => "upgrade_rejected",
            Self::CutoffReached => "cutoff_reached",
            Self::ProperForOldFile => "proper_for_old_file",
            Self::AlreadyActive => "already_active",
            Self::QueuedBetterOrEqual => "queued_better_or_equal",
            Self::QueuedItemBlocksUpgrade => "queued_item_blocks_upgrade",
            Self::HeldForOtherProfile => "held_for_other_profile",
            Self::DbBlocklisted => "db_blocklisted",
            Self::PendingDelay => "pending_delay",
            Self::MinimumAge => "minimum_age",
            Self::ReleaseAgeUnknown => "release_age_unknown",
            Self::ProtocolDisabled => "protocol_disabled",
            Self::DownloadClientUnavailable => "download_client_unavailable",
            Self::DownloadSourceGone => "download_source_gone",
            Self::RepackGroupMismatch => "repack_group_mismatch",
            Self::MinimumSeeders => "minimum_seeders",
            Self::MovieAvailabilityBlocked => "movie_availability_blocked",
            Self::PackBelowMissingThreshold => "pack_below_missing_threshold",
            Self::SubtitlesOnly => "subtitles_only",
            Self::AnimeNumberingAmbiguous => "anime_numbering_ambiguous",
            Self::EpisodicReleaseForMovie => "episodic_release_for_movie",
            Self::TitleYearMismatch => "title_year_mismatch",
            Self::PackForSingleEpisode => "pack_for_single_episode",
        }
    }

    pub(crate) fn summary(self) -> &'static str {
        match self {
            Self::Eligible => "auto search would grab this release",
            Self::ParseAmbiguous => "release parse is ambiguous and blocks auto-grab",
            Self::ParseUnparseable => "release could not be parsed and blocks auto-grab",
            Self::NumberingPackUnresolved => {
                "numbering bridge cannot determine the episodes covered by this pack"
            }
            Self::TitleMismatch => "release title does not match the target title",
            Self::EpisodeMismatch => "release numbering does not match the target episode",
            // Distinct from `EpisodeMismatch` on purpose: "the numbering does
            // not match" and "one of these episodes is unmonitored" call for
            // different operator actions.
            Self::EpisodeNotMonitored => "release covers an episode this library is not monitoring",
            Self::EpisodeAvailabilityBlocked => {
                "episode has not reached its automatic acquisition window"
            }
            Self::AcquisitionPaused => "acquisition is paused for content covered by this release",
            Self::AcquisitionStateUnavailable => {
                "acquisition state could not be checked; try again"
            }
            Self::CategoryMismatch => "indexer category contradicts the target title",
            Self::AmbiguousIdentity => {
                "canonical title is ambiguous and no disambiguator was present"
            }
            Self::QualityBlocked => "quality profile blocked this release",
            Self::NegativeScore => {
                "release score is negative after scoring penalties (no longer emitted)"
            }
            Self::UpgradeRejected => "upgrade policy rejected this release",
            Self::CutoffReached => "existing file already meets the configured cutoff",
            Self::ProperForOldFile => {
                "the existing file is too old to be worth replacing with a PROPER"
            }
            Self::AlreadyActive => "release is already active or covered in the queue",
            // Deliberately distinct from `AlreadyActive`: "the same release is
            // downloading" and "a different, better release is downloading" are
            // different operator situations.
            Self::QueuedBetterOrEqual => {
                "a release already downloading for this scope is equal or better"
            }
            Self::QueuedItemBlocksUpgrade => {
                "a worse release is still downloading for this scope; this one waits until it leaves the queue"
            }
            Self::HeldForOtherProfile => {
                "this release is already held for another quality profile of this title"
            }
            Self::DbBlocklisted => "release is blocklisted from prior failures",
            Self::PendingDelay => "release is eligible but held by a delay profile",
            Self::MinimumAge => "release has not reached the configured usenet minimum age",
            Self::ReleaseAgeUnknown => "release age is unavailable for an active age gate",
            Self::ProtocolDisabled => "release protocol is disabled by the delay profile",
            Self::DownloadClientUnavailable => "matching download clients are unavailable",
            Self::DownloadSourceGone => "the indexer no longer serves this release's download",
            Self::RepackGroupMismatch => "repack group does not match the existing file",
            Self::MinimumSeeders => "too few seeders for this indexer's seeding profile",
            Self::MovieAvailabilityBlocked => "movie has not reached its configured availability",
            Self::PackBelowMissingThreshold => {
                "series pack does not meet the missing-episode threshold"
            }
            Self::SubtitlesOnly => "release carries subtitles only and no video",
            Self::AnimeNumberingAmbiguous => {
                "release numbering has several equally-good readings for this anime"
            }
            Self::EpisodicReleaseForMovie => {
                "release is a season, pack or multi-episode release, not a movie"
            }
            Self::TitleYearMismatch => "release year is more than a year away from the movie's",
            Self::PackForSingleEpisode => {
                "an automatic single-episode search does not take a season or multi-episode pack"
            }
        }
    }

    pub(crate) fn is_eligible(self) -> bool {
        matches!(self, Self::Eligible)
    }

    /// The release is not this subject at all. No availability, delay or
    /// quality state can change that, so these reasons outrank them.
    pub(crate) fn is_identity_refusal(self) -> bool {
        matches!(
            self,
            Self::SubtitlesOnly
                | Self::NumberingPackUnresolved
                | Self::TitleMismatch
                | Self::EpisodeMismatch
                | Self::CategoryMismatch
                | Self::EpisodicReleaseForMovie
                | Self::TitleYearMismatch
        )
    }
}

#[derive(Clone)]
pub(crate) struct AutoCandidateEvaluationContext<'a> {
    pub(crate) title: &'a Title,
    pub(crate) subject: &'a ResolvedReleaseSearchSubject,
    /// The primary files occupying this scope, each with a canonical bar.
    /// Replaces a ledger score that could be null, stale, or the grab-time score
    /// of a release that never landed.
    pub(crate) admission: &'a crate::admission::AdmissionSubject,
    pub(crate) profile: &'a QualityProfile,
    pub(crate) thresholds: &'a AcquisitionThresholds,
    /// The scope's best incumbent has reached the profile's cutoff — the
    /// candidate-independent half of Sonarr's `QualityCutoffNotMet`. The
    /// candidate-dependent half (a same-tier revision upgrade escapes it) lives
    /// in [`cutoff_refusal`], so there is one cutoff gate rather than a
    /// scope-level short-circuit in every lane.
    pub(crate) incumbent_at_cutoff: bool,
    /// This evaluation is a feed pass rather than an active search, which is the
    /// condition Sonarr's `ProperSpecification` keys on
    /// (`if (information.SearchCriteria != null) return Accept()`). The old-file
    /// guard binds only here.
    pub(crate) is_rss_lane: bool,
    /// Interactive searches bypass protocol delay and the episode air window
    /// while retaining hard minimum age and permanent diagnostics.
    pub(crate) user_invoked: bool,
    /// Publication timestamp of the oldest active pending release overlapping
    /// this scope. Populated only by the RSS merge lane.
    pub(crate) oldest_overlapping_pending_published_at: Option<DateTime<Utc>>,
    pub(crate) now: &'a DateTime<Utc>,
    pub(crate) dl_snapshot: Option<&'a crate::acquisition_workflow::DownloadClientSnapshot>,
    pub(crate) db_blocklist: &'a crate::app_usecase_discovery::TitleReleaseBlocklistSignatures,
    pub(crate) existing_files: &'a [crate::MediaFileCutoffSummary],
    pub(crate) delay_profiles: &'a [DelayProfile],
    pub(crate) failed_routes: Option<&'a [crate::acquisition_workflow::DownloadRouteKey]>,
    /// Admission threshold per indexer id, resolved once for the batch.
    /// An indexer absent from the map is treated as unrestricted.
    pub(crate) minimum_seeders: &'a HashMap<String, i32>,
    /// Episodes of this title nobody is monitoring, resolved once per scope.
    /// Empty for a title with no episodes.
    pub(crate) unmonitored_episode_ids: &'a HashSet<String>,
}

pub fn release_strategy_kind_for_label(label: &str, is_rss_request: bool) -> ReleaseStrategyKind {
    if is_rss_request {
        return ReleaseStrategyKind::RssFeed;
    }

    if label.starts_with("ids") {
        return ReleaseStrategyKind::IdBacked;
    }

    match label {
        "freetext" | "freetext_alias" => ReleaseStrategyKind::Freetext,
        _ => ReleaseStrategyKind::Fallback,
    }
}

/// One definition, shared with the persisted projection's exact lane.
pub(crate) fn canonical_title_lookup_keys(title: &Title) -> Vec<String> {
    let mut keys = crate::ports::title_lookup_forms(title);
    // Release names usually drop an apostrophe the catalog keeps, so each name
    // also answers to its apostrophe-free spelling.
    for (_, key) in apostrophe_free_lookup_keys(title) {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

/// Add to `shared` the apostrophe-free spelling of every name whose lookup
/// form another title claims. The store keeps only the apostrophe spelling, so
/// without this the apostrophe-free key would pass as a name unique to the
/// title.
pub(crate) fn share_apostrophe_free_keys(title: &Title, mut shared: Vec<String>) -> Vec<String> {
    for (form, elided) in apostrophe_free_lookup_keys(title) {
        if shared.contains(&form) && !shared.contains(&elided) {
            shared.push(elided);
        }
    }
    shared
}

/// Each of the title's names that has an apostrophe-free spelling, as
/// `(lookup form, apostrophe-free form)`.
fn apostrophe_free_lookup_keys(title: &Title) -> Vec<(String, String)> {
    let title = title.with_custom_search_aliases();
    std::iter::once(title.name.as_str())
        .chain(title.aliases.iter().map(String::as_str))
        .chain(title.tagged_aliases.iter().map(|alias| alias.name.as_str()))
        .filter_map(|name| {
            scryer_domain::title_spelling::title_lookup_form_without_apostrophes(name).map(
                |elided| {
                    (
                        scryer_domain::title_spelling::title_lookup_form(name),
                        elided,
                    )
                },
            )
        })
        .collect()
}

/// Present a title's anime numbering bridge cour names as tagged aliases.
///
/// A cour's own name is a name the title answers to, but the catalog keeps it
/// only inside the numbering bridge, and the bridge is not consulted until
/// long after title matching has already decided a release belongs to nobody.
/// Folding the cour names into the aliases is what puts them into
/// `CanonicalTitleEvidence` — lookup keys and spelling identity alike — so
/// every matcher downstream sees them. Names the catalog already carries are
/// left alone, and a title with no bridge is returned untouched.
pub(crate) fn title_with_bridge_cour_titles(
    title: &Title,
    bridge: Option<&scryer_domain::AnimeNumberingBridge>,
) -> Title {
    let Some(bridge) = bridge.filter(|bridge| !bridge.is_empty()) else {
        return title.clone();
    };
    let mut seen = std::iter::once(title.name.as_str())
        .chain(title.aliases.iter().map(String::as_str))
        .chain(title.tagged_aliases.iter().map(|alias| alias.name.as_str()))
        .map(crate::title_matching::canonical_lookup_key)
        .collect::<HashSet<_>>();
    let mut bridged = title.clone();
    for alias in bridge.cour_title_aliases() {
        if !seen.insert(crate::title_matching::canonical_lookup_key(&alias.name)) {
            continue;
        }
        bridged.tagged_aliases.push(alias);
    }
    bridged
}

pub(crate) fn canonical_title_evidence(title: &Title) -> CanonicalTitleEvidence {
    canonical_title_evidence_for_episode(title, None)
}

/// [`canonical_title_evidence`] whose parse context knows the season each
/// season-scoped name of the title stands for.
pub(crate) fn canonical_title_evidence_with_alias_seasons(
    title: &Title,
    alias_seasons: &HashMap<String, u32>,
) -> CanonicalTitleEvidence {
    canonical_title_evidence_inner(title, None, alias_seasons)
}

fn canonical_title_evidence_for_episode(
    title: &Title,
    episode: Option<&Episode>,
) -> CanonicalTitleEvidence {
    canonical_title_evidence_inner(title, episode, &HashMap::new())
}

fn canonical_title_evidence_inner(
    title: &Title,
    episode: Option<&Episode>,
    alias_seasons: &HashMap<String, u32>,
) -> CanonicalTitleEvidence {
    let mut with_user_aliases = title.with_custom_search_aliases();
    // An alias that is only `vol 1` (or the
    // like) names no title, so it proves nothing in any lane.
    {
        let generic = |name: &str| generic_key(&crate::title_matching::canonical_lookup_key(name));
        with_user_aliases.aliases.retain(|alias| !generic(alias));
        with_user_aliases
            .tagged_aliases
            .retain(|alias| !generic(&alias.name));
    }
    let title = &with_user_aliases;
    let lookup_keys = canonical_title_lookup_keys(title);
    let canonical_key = crate::title_matching::canonical_lookup_key(&title.name);
    let mut alias_release_years = HashMap::new();
    let canonical_shape = crate::import_title_resolution::strip_trailing_year_key(&canonical_key);
    for alias in title
        .aliases
        .iter()
        .map(String::as_str)
        .chain(title.tagged_aliases.iter().map(|alias| alias.name.as_str()))
    {
        let alias_key = crate::title_matching::canonical_lookup_key(alias);
        let alias_shape = crate::import_title_resolution::strip_trailing_year_key(&alias_key);
        let explicit_year = alias_key
            .split_whitespace()
            .next_back()
            .filter(|token| token.len() == 4)
            .and_then(|token| token.parse::<i32>().ok())
            .filter(|year| (1900..=2099).contains(year));
        if alias_shape != alias_key
            && alias_shape != canonical_shape
            && let Some(year) = explicit_year
        {
            alias_release_years.insert(alias_key, year);
        }
    }
    let episode_release_years = episode
        .and_then(|episode| episode.air_date.as_deref())
        .and_then(|air_date| air_date.get(..4))
        .and_then(|year| year.parse::<i32>().ok())
        .into_iter()
        .collect();
    let mut parse_context =
        crate::quality::release_parser::build_release_parse_context_with_alias_seasons(
            title,
            episode,
            Some(title.facet.as_str()),
            alias_seasons,
        );
    if title.year.is_some() {
        let stripped_key = crate::import_title_resolution::strip_trailing_year_key(&canonical_key);
        if stripped_key != canonical_key
            && !stripped_key.is_empty()
            && !parse_context.aliases.iter().any(|alias| {
                crate::title_matching::canonical_lookup_key(&alias.name) == stripped_key
            })
        {
            parse_context
                .aliases
                .push(crate::release_parser::ContextAlias {
                    name: stripped_key.to_string(),
                    season: None,
                });
        }
    }

    // An alias that ends in its own year also answers to its bare form when
    // the name carries no year or that same year (checked where it matches).
    let mut own_year_aliases = HashMap::new();
    {
        for alias in title
            .aliases
            .iter()
            .map(String::as_str)
            .chain(title.tagged_aliases.iter().map(|alias| alias.name.as_str()))
        {
            let alias_key = crate::title_matching::canonical_lookup_key(alias);
            let Some((stripped, last)) = alias_key.rsplit_once(' ') else {
                continue;
            };
            let Some(year) = (last.len() == 4)
                .then(|| last.parse::<i32>().ok())
                .flatten()
                .filter(|year| (1900..=2099).contains(year))
            else {
                continue;
            };
            if stripped.is_empty()
                || stripped == canonical_shape
                || lookup_keys.iter().any(|key| key == stripped)
            {
                continue;
            }
            // A bare form that only begins a longer name of the title
            // (`Kettlesha` of `Kettlesha no Mahou ...`) would cut that name short
            // in the biased parse; it is not added.
            let head = format!("{stripped} ");
            let longer = |key: &str| {
                key.strip_prefix(&head).is_some_and(|rest| {
                    !(rest.len() == 4 && rest.chars().all(|ch| ch.is_ascii_digit()))
                })
            };
            if lookup_keys.iter().any(|key| longer(key))
                || title
                    .aliases
                    .iter()
                    .any(|other| longer(&crate::title_matching::canonical_lookup_key(other)))
            {
                continue;
            }
            own_year_aliases
                .entry(stripped.to_string())
                .or_insert_with(|| (alias_key.clone(), year));
            if !parse_context.aliases.iter().any(|existing| {
                crate::title_matching::canonical_lookup_key(&existing.name) == stripped
            }) {
                parse_context
                    .aliases
                    .push(crate::release_parser::ContextAlias {
                        season: None,
                        name: stripped.to_string(),
                    });
            }
        }
    }

    let ambiguity =
        TitleIdentityAmbiguity::from_year_qualified_canonical_key(&canonical_key, title.year);
    CanonicalTitleEvidence {
        spelling_identity: crate::title_matching::relaxed::SpellingIdentity::new(title),
        lookup_keys,
        canonical_key,
        year: title.year,
        episode_release_years,
        alias_release_years,
        alias_own_year: own_year_aliases,
        parse_context,
        ambiguity,
    }
}

pub(crate) fn series_movie_search_title(
    title: &Title,
    link: &scryer_domain::SeriesMovieLink,
) -> Title {
    let movie = &link.movie;
    let mut search_title = title.clone();
    search_title.name = movie.title.clone();
    search_title.facet = MediaFacet::Movie;
    search_title.year = movie.year;
    // A linked movie has no availability threshold of its own; the series'
    // NULL must not pick up the movie instance default.
    search_title
        .min_availability
        .get_or_insert_with(|| "announced".to_string());
    search_title.imdb_id = movie.imdb_id.clone();
    search_title.runtime_minutes = movie.runtime_minutes;
    search_title.external_ids.retain(|external_id| {
        !matches!(
            external_id.source.trim().to_ascii_lowercase().as_str(),
            "imdb" | "tvdb" | "tmdb" | "anidb" | "mal"
        )
    });
    if let Some(imdb_id) = movie
        .imdb_id
        .as_deref()
        .and_then(crate::normalize::normalize_imdb_id)
    {
        search_title
            .external_ids
            .push(scryer_domain::ExternalId::new("imdb".to_string(), imdb_id));
    }
    if let Some(tvdb_id) = movie
        .tvdb_id
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        search_title
            .external_ids
            .push(scryer_domain::ExternalId::new(
                "tvdb".to_string(),
                tvdb_id.clone(),
            ));
    }
    if let Some(tmdb_id) = movie
        .tmdb_id
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        search_title
            .external_ids
            .push(scryer_domain::ExternalId::new(
                "tmdb".to_string(),
                tmdb_id.clone(),
            ));
    }
    if let Some(anidb_id) = movie
        .anidb_id
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        search_title
            .external_ids
            .push(scryer_domain::ExternalId::new(
                "anidb".to_string(),
                anidb_id.clone(),
            ));
    }
    if let Some(mal_id) = movie
        .mal_id
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        search_title
            .external_ids
            .push(scryer_domain::ExternalId::new(
                "mal".to_string(),
                mal_id.clone(),
            ));
    }
    search_title.aliases = series_movie_search_aliases(&search_title);
    search_title.tagged_aliases = search_title
        .aliases
        .iter()
        .map(|alias| scryer_domain::TaggedAlias {
            name: alias.clone(),
            language: "und".to_string(),
            country: None,
        })
        .collect();
    search_title
}

fn series_movie_search_aliases(search_title: &Title) -> Vec<String> {
    let mut aliases = Vec::new();
    let mut seen = HashSet::new();
    let primary_key = crate::title_matching::canonical_lookup_key(&search_title.name);
    push_series_movie_alias_evidence(&mut aliases, &mut seen, search_title.name.clone());

    for candidate in crate::title_matching::search_variants(&search_title.name) {
        push_series_movie_alias(&mut aliases, &mut seen, &primary_key, candidate);
    }
    let reduced = crate::title_matching::reduced_comparison_key(
        &search_title.name,
        crate::title_matching::TitleMatchProfile::Movie,
    );
    push_series_movie_alias(&mut aliases, &mut seen, &primary_key, reduced);

    let parsed = crate::parse_release_metadata_for_target(
        &search_title.name,
        &crate::build_release_parse_context(search_title, None, None, Some("movie")),
    );
    let mut variants = parsed.normalized_title_variants.clone();
    if !variants
        .iter()
        .any(|title| title.eq_ignore_ascii_case(&parsed.normalized_title))
    {
        variants.push(parsed.normalized_title);
    }
    for variant in variants {
        push_series_movie_alias(&mut aliases, &mut seen, &primary_key, variant);
    }

    aliases
}

fn push_series_movie_alias(
    aliases: &mut Vec<String>,
    seen: &mut HashSet<String>,
    primary_key: &str,
    alias: String,
) {
    let alias = alias.split_whitespace().collect::<Vec<_>>().join(" ");
    if alias.is_empty() {
        return;
    }
    let key = crate::title_matching::canonical_lookup_key(&alias);
    if !key.is_empty() && key != primary_key && seen.insert(key) {
        aliases.push(alias);
    }
}

fn push_series_movie_alias_evidence(
    aliases: &mut Vec<String>,
    seen: &mut HashSet<String>,
    alias: String,
) {
    let alias = alias.split_whitespace().collect::<Vec<_>>().join(" ");
    if alias.is_empty() {
        return;
    }
    let key = crate::title_matching::canonical_lookup_key(&alias);
    if !key.is_empty() && seen.insert(key) {
        aliases.push(alias);
    }
}

fn media_facet_from_str(value: &str) -> Option<MediaFacet> {
    crate::facet_definition_by_id(&value.trim().to_ascii_lowercase())
        .map(|definition| definition.facet.clone())
}

/// Whether the evidence is of a title with episodes. Evidence of a facet that
/// is not known counts as one: only a title known to have none is held to the
/// rules for a single work.
pub(crate) fn evidence_has_episodes(evidence: &CanonicalTitleEvidence) -> bool {
    crate::facet_definition_by_id(&evidence.spelling_identity.facet)
        .is_none_or(|definition| definition.has_episodes)
}

fn owner_facet_for_wanted_item(title: &Title, item: &AcquisitionScopeState) -> MediaFacet {
    item.title_facet
        .as_deref()
        .and_then(media_facet_from_str)
        .unwrap_or_else(|| title.facet.clone())
}

fn series_movie_newznab_categories(owner_facet: &MediaFacet) -> Vec<String> {
    let mut categories = vec!["2000".to_string()];
    if crate::facet_definition(owner_facet).indexer_category_family
        == crate::indexer_category::IndexerCategoryFamily::Anime
    {
        categories.push("5070".to_string());
    }
    categories
}

pub(crate) fn parsed_release_matches_title_evidence(
    parsed: &ParsedReleaseMetadata,
    evidence: &CanonicalTitleEvidence,
) -> bool {
    match_parsed_release_to_title_evidence(parsed, evidence).is_some()
}

fn push_anchor_key(keys: &mut Vec<String>, key: &str) {
    let key = key.trim();
    if !key.is_empty() && !keys.iter().any(|existing| existing == key) {
        keys.push(key.to_string());
    }
}

/// Pass 1 of the identity proof: canonical keys the *context-free* parse
/// extracts from a release name, before any target bias is applied.
///
/// A target-biased parse can project the target title out of a longer raw
/// span (`Electric Bloom` projecting the `BLOOM` alias), so bias may only
/// refine an identity that unbiased extraction already supports. Besides the
/// neutral title and its variants, two principled near-miss forms anchor too:
/// a leading known release-group run stripped (`Erai-raws.Title...`), and the
/// halves of an `AKA` dual-titled name.
pub(crate) fn context_free_identity_anchor_keys(raw_title: &str) -> Vec<String> {
    NeutralReleaseName::read(raw_title).anchors
}

/// A release name read with no title in mind: its neutral parse, its
/// observed spelling forms and its context-free anchor keys. Read once per
/// release and shared by every candidate's proof, instead of parsing the name
/// again for each.
pub(crate) struct NeutralReleaseName {
    raw: String,
    pub(crate) parsed: ParsedReleaseMetadata,
    pub(crate) anchors: Vec<String>,
    /// The name's observed spelling forms, as
    /// [`crate::title_matching::relaxed::neutral_spelling_forms`] reads them.
    pub(crate) spelling_forms: Vec<(String, String)>,
    /// The projection that comes with [`Self::spelling_forms`].
    pub(crate) spelling_parsed: ParsedReleaseMetadata,
}

impl NeutralReleaseName {
    pub(crate) fn read(raw_title: &str) -> Self {
        let analysis = crate::quality::release_parser::neutral_release_analysis(raw_title);
        let parsed = crate::quality::release_parser::project_analysis(raw_title, &analysis);
        let (spelling_forms, spelling_parsed) =
            crate::title_matching::relaxed::neutral_spelling_forms_from_analysis(
                raw_title, &analysis,
            );
        let anchors = anchor_keys_from_neutral(raw_title, &parsed, &spelling_forms);
        Self {
            raw: raw_title.to_string(),
            parsed,
            anchors,
            spelling_forms,
            spelling_parsed,
        }
    }

    /// Whether this is the reading of `raw_title`.
    pub(crate) fn reads(&self, raw_title: &str) -> bool {
        self.raw == raw_title
    }
}

/// [`context_free_identity_anchor_keys`] from a neutral parse of `raw_title`
/// and its spelling forms already in hand.
fn anchor_keys_from_neutral(
    raw_title: &str,
    neutral: &ParsedReleaseMetadata,
    spelling_forms: &[(String, String)],
) -> Vec<String> {
    let mut extracted = neutral.normalized_title_variants.clone();
    extracted.push(neutral.normalized_title.clone());
    if !raw_title.is_ascii() {
        // Parser tokens fold Latin accents for classification. Those folded
        // tokens cannot prove exact identity for an accented release.
        extracted = spelling_forms.iter().map(|(key, _)| key.clone()).collect();
    } else {
        // A parenthesised aside never hides the title.
        for (key, _) in crate::title_matching::relaxed::paren_forms(raw_title) {
            extracted.push(key);
        }
    }
    // Year tokens in the raw name re-attach to the extraction: a boundary
    // heuristic reads `Signal.Runner.2049.2160p` as title `Signal Runner`, but
    // the subject's key is `signal runner 2049`.
    let mut year_tokens = Vec::<String>::new();
    for digits in raw_title.split(|ch: char| !ch.is_ascii_digit()) {
        if digits.len() == 4
            && digits
                .parse::<i32>()
                .is_ok_and(|year| (1900..=2099).contains(&year))
            && !year_tokens.iter().any(|existing| existing == digits)
        {
            year_tokens.push(digits.to_string());
        }
    }

    let mut keys = Vec::<String>::new();
    for title in extracted {
        let key = crate::title_matching::canonical_lookup_key(&title);
        if key.is_empty() {
            continue;
        }
        push_anchor_key(&mut keys, &key);
        for year in &year_tokens {
            if !key.ends_with(year.as_str()) {
                push_anchor_key(&mut keys, &format!("{key} {year}"));
            }
        }

        // `Title AKA Other Title` names both subjects; each half anchors.
        if key.contains(" aka ") {
            for half in key.split(" aka ") {
                push_anchor_key(&mut keys, half);
            }
        }

        // An unbracketed leading group tag reads as title text to a neutral
        // parse. Only a run the release-group database recognizes may be
        // elided — an unknown prefix stays, so containment junk cannot anchor.
        let tokens = key.split_whitespace().collect::<Vec<_>>();
        for dropped in 1..=tokens.len().saturating_sub(1).min(3) {
            let prefix = &tokens[..dropped];
            if [prefix.join("-"), prefix.join(" ")]
                .iter()
                .any(|candidate| crate::release_group_db::is_known_release_group(candidate))
            {
                push_anchor_key(&mut keys, &tokens[dropped..].join(" "));
            }
        }
    }

    // An anchor also runs on through up to
    // four words that follow it in the whole name (`copper adventure 02` then
    // `the beginning`).
    {
        let extended = extended_probes(raw_title, &keys);
        for key in extended {
            push_anchor_key(&mut keys, &key);
        }
    }

    keys
}

/// The one key-comparison rule shared by the anchor gate and the contextual
/// confirm loop: a normalized string names the title when it equals a lookup
/// key outright, or equals a key with the title's own year elided.
pub(crate) fn evidence_key_for_normalized(
    evidence: &CanonicalTitleEvidence,
    normalized: &str,
) -> Option<String> {
    evidence
        .lookup_keys
        .iter()
        .find(|key| {
            key.as_str() == normalized
                || evidence
                    .year
                    .is_some_and(|year| key.strip_suffix(&format!(" {year}")) == Some(normalized))
        })
        .cloned()
}

/// Stacked-alias anchor: fansub names often glue two alias forms of the same
/// subject together (`Sora.no.Vale.Silver.Horizon.Beyond.the.Vale.-.01`), so a
/// neutral parse extracts one long title no single key equals. The extraction
/// still anchors when it decomposes *completely* into two or three distinct
/// lookup keys of this title — full coverage, so containment junk (extra words
/// that are no key of the subject) can never satisfy it.
pub(crate) fn extraction_decomposes_into_evidence_keys(
    evidence: &CanonicalTitleEvidence,
    extracted_key: &str,
) -> bool {
    const MAX_STACKED_SEGMENTS: usize = 3;

    fn covers(
        evidence: &CanonicalTitleEvidence,
        tokens: &[&str],
        start: usize,
        used: &mut Vec<String>,
    ) -> bool {
        if start == tokens.len() {
            return used.len() >= 2;
        }
        if used.len() >= MAX_STACKED_SEGMENTS {
            return false;
        }
        for end in start + 1..=tokens.len() {
            let segment = tokens[start..end].join(" ");
            let Some(matched_key) = evidence_key_for_normalized(evidence, &segment) else {
                continue;
            };
            if used.contains(&matched_key) {
                continue;
            }
            used.push(matched_key);
            if covers(evidence, tokens, end, used) {
                return true;
            }
            used.pop();
        }
        false
    }

    let tokens = extracted_key.split_whitespace().collect::<Vec<_>>();
    !tokens.is_empty() && covers(evidence, &tokens, 0, &mut Vec::new())
}

/// Matching counterpart of [`parsed_release_matches_title_evidence`] that keeps
/// *which* lookup key matched and whether the release year corroborated it.
/// The identity check needs both: a shared bare key is not evidence for an
/// ambiguous subject, while a unique alias or a year agreement is.
pub(crate) fn match_parsed_release_to_title_evidence(
    parsed: &ParsedReleaseMetadata,
    evidence: &CanonicalTitleEvidence,
) -> Option<TitleEvidenceMatch> {
    match_parsed_release_with_asserted_ids(parsed, evidence, None)
}

pub(crate) fn match_parsed_release_with_asserted_ids(
    parsed: &ParsedReleaseMetadata,
    evidence: &CanonicalTitleEvidence,
    asserted_ids: Option<bool>,
) -> Option<TitleEvidenceMatch> {
    match_parsed_release_with_neutral(
        parsed,
        &NeutralReleaseName::read(&parsed.raw_title),
        evidence,
        asserted_ids,
    )
}

/// [`match_parsed_release_with_asserted_ids`] with the release name's
/// neutral reading already in hand. A `neutral` read from another name than
/// `parsed.raw_title` is not used: the name is read again.
pub(crate) fn match_parsed_release_with_neutral(
    parsed: &ParsedReleaseMetadata,
    neutral: &NeutralReleaseName,
    evidence: &CanonicalTitleEvidence,
    asserted_ids: Option<bool>,
) -> Option<TitleEvidenceMatch> {
    match_parsed_release_with_target_analysis(parsed, neutral, evidence, asserted_ids, None)
}

/// [`match_parsed_release_with_neutral`] with the name's analysis against
/// `evidence.parse_context` already in hand, when the caller parsed `parsed`
/// from exactly that. The contextual lane then does not parse it again.
pub(crate) fn match_parsed_release_with_target_analysis(
    parsed: &ParsedReleaseMetadata,
    neutral: &NeutralReleaseName,
    evidence: &CanonicalTitleEvidence,
    asserted_ids: Option<bool>,
    target_analysis: Option<&crate::ReleaseParseAnalysis>,
) -> Option<TitleEvidenceMatch> {
    if !neutral.reads(&parsed.raw_title) {
        return match_parsed_release_with_asserted_ids(parsed, evidence, asserted_ids);
    }
    let parsed_ids = evidence.spelling_identity.parsed_ids(parsed);
    let root_or_episode_year = parsed.year.is_some_and(|parsed_year| {
        evidence.year == Some(parsed_year) || evidence.episode_release_years.contains(&parsed_year)
    });
    let contextual = contextual_release_matches_title_evidence(
        parsed,
        neutral,
        evidence,
        root_or_episode_year,
        target_analysis,
    );
    let other_lanes = || {
        relaxed_release_matches_title_evidence(parsed, neutral, evidence, asserted_ids).or_else(
            || {
                trailing_leftover_release_matches_title_evidence(
                    parsed,
                    neutral,
                    evidence,
                    asserted_ids,
                    root_or_episode_year,
                )
            },
        )
    };
    // A contextual match that needs an
    // indexer id yields to another lane's match that does not.
    let mut evidence_match = if contextual
        .as_ref()
        .is_some_and(|evidence_match| evidence_match.requires_external_id)
    {
        other_lanes()
            .filter(|evidence_match| !evidence_match.requires_external_id)
            .or(contextual)
    } else {
        contextual.or_else(other_lanes)
    }
    .or_else(|| movie_exact_unique_match(parsed, neutral, evidence))?;

    if let (Some(parsed_year), Some(expected_year)) = (parsed.year, evidence.year)
        && parsed_year != expected_year
    {
        let matched_alias_supports_year = evidence
            .alias_release_years
            .get(&evidence_match.matched_key)
            .is_some_and(|year| *year == parsed_year);
        if !evidence.episode_release_years.contains(&parsed_year)
            && !matched_alias_supports_year
            && (season_one_remake(parsed_year, parsed, evidence, evidence.year)
                || !name_year_tolerated(parsed_year, evidence))
        {
            return None;
        }
        if matched_alias_supports_year {
            evidence_match.year_corroborated = true;
            evidence_match.requires_external_id = false;
        }
    }

    // A folded key match that the release only reaches through a spelling
    // equivalence (an omitted accent, a locale collation) must not hide
    // another local identity that claims the same spelling. A release that
    // writes one of this title's names literally is kept: if another title
    // carries the same literal name, both match and the caller sees the
    // ambiguity instead of losing both candidates. The same indexed comparison
    // guards RSS and foreign imports.
    if asserted_ids != Some(true)
        && parsed_ids != Some(true)
        && let Some(index) = evidence.ambiguity.spelling_index.as_deref()
    {
        use scryer_domain::title_spelling::{
            SpellingEquivalence, compare_title_spelling_for_resolution,
        };
        let anchors = &neutral.spelling_forms;
        let year = parsed
            .year
            .filter(|year| !evidence.episode_release_years.contains(year));
        for (observed, raw) in anchors {
            let (observed, raw) = (observed.as_str(), raw.as_str());
            let written = scryer_domain::title_spelling::title_spelling_text(raw, observed);
            let kinds: Vec<_> = evidence
                .spelling_identity
                .names
                .iter()
                // A name the release writes as its anchor counts beside the
                // matched one: a title whose own name is written exactly is
                // not reached only through an alias's marks.
                .filter(|name| name.key == evidence_match.matched_key || name.key == observed)
                .filter_map(|name| {
                    // The title's own name is read folded; an alias keeps its
                    // marks and meets the release as written, so an alias
                    // reached only by dropping them (`Över Atlanten` written
                    // `Over Atlanten`) is not exact.
                    let main = name.key == evidence.canonical_key
                        || name.key
                            == crate::import_title_resolution::strip_trailing_year_key(
                                &evidence.canonical_key,
                            );
                    if main {
                        compare_title_spelling_for_resolution(
                            observed,
                            &name.text,
                            name.language.as_deref(),
                        )
                    } else {
                        compare_title_spelling_for_resolution(
                            &written,
                            &name.spelling,
                            name.language.as_deref(),
                        )
                    }
                })
                .collect();
            let only_equivalent = !kinds.contains(&SpellingEquivalence::Exact)
                && kinds
                    .iter()
                    .any(|kind| matches!(kind, SpellingEquivalence::Locale(_)));
            // Only a rival that holds the spelling as written displaces this
            // title; one reached by the same dropped marks does not.
            if only_equivalent
                && index.has_literal_holder(
                    &evidence.spelling_identity,
                    observed,
                    raw,
                    &written,
                    year,
                )
            {
                return None;
            }
        }
    }
    Some(evidence_match)
}

fn relaxed_release_matches_title_evidence(
    parsed: &ParsedReleaseMetadata,
    neutral_name: &NeutralReleaseName,
    evidence: &CanonicalTitleEvidence,
    asserted_ids: Option<bool>,
) -> Option<TitleEvidenceMatch> {
    let (forms, neutral) = (&neutral_name.spelling_forms, &neutral_name.spelling_parsed);
    let raw_ids = evidence.spelling_identity.parsed_ids(neutral);
    let ids = match (asserted_ids, raw_ids) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), _) | (_, Some(true)) => Some(true),
        _ => None,
    };
    let matched = crate::title_matching::relaxed::find_spelling_match(
        forms,
        &evidence.spelling_identity,
        evidence.ambiguity.spelling_index.as_deref(),
        neutral.year,
        ids,
        &evidence.episode_release_years,
    )?;
    // Only now may context contain the observed spelling. It is ephemeral and
    // mapped back to the catalog alias that independently proved identity.
    let mut context = evidence.parse_context.clone();
    context.aliases.push(crate::release_parser::ContextAlias {
        name: forms
            .iter()
            .find(|(key, _)| key == &matched.observed)?
            .1
            .clone(),
        season: None,
    });
    let analysis = crate::analyze_release_for_target(&parsed.raw_title, &context);
    let candidate = analysis.best_candidate()?;
    let confirmed = candidate.context_title_matches.iter().any(|hit| {
        hit.kind != crate::release_parser::ContextTitleMatchKind::EpisodeTitle
            && crate::title_matching::canonical_lookup_key(&hit.raw) == matched.observed
            && candidate.zones.title_zones.iter().any(|zone| {
                hit.token_range.start_token >= zone.start_token
                    && hit.token_range.end_token <= zone.end_token
            })
    });
    if !confirmed {
        return None;
    }
    let year_corroborated = neutral.year.is_some()
        && (neutral.year == evidence.year
            || neutral
                .year
                .is_some_and(|year| evidence.episode_release_years.contains(&year))
            || evidence.alias_release_years.get(&matched.key).copied() == neutral.year);
    tracing::debug!(
        matched_alias = matched.key,
        observed = matched.observed,
        distance = matched.distance,
        locale = matched.locale,
        exact = matched.exact,
        year_corroborated,
        id_corroborated = ids == Some(true),
        "release title spelling confirmed"
    );
    Some(TitleEvidenceMatch {
        exact_unique: false,
        matched_key: matched.key.clone(),
        year_corroborated,
        id_corroborated: ids == Some(true),
        requires_external_id: !year_corroborated
            && ids != Some(true)
            && (!matched.exact
                || (counts_as_one_word(&matched.observed)
                    && matched.key != evidence.canonical_key
                    && matched.observed
                        != crate::import_title_resolution::strip_trailing_year_key(
                            &evidence.canonical_key,
                        )
                    && !one_word_unique_passes(
                        evidence,
                        &matched.key,
                        parsed,
                        &neutral_name.parsed,
                    ))),
        spelling: Some(matched),
    })
}

/// Most trailing words an id-corroborated release may carry past a title key.
const MAX_TRAILING_LEFTOVER_TOKENS: usize = 2;

/// Words that, after a show's name, name a different catalog entry of it (a
/// film, an OVA, a later season or cour) rather than a stray release tag.
const IDENTITY_EXTENDING_LEFTOVER_WORDS: &[&str] = &[
    "movie",
    "film",
    "gekijouban",
    "ova",
    "oad",
    "ona",
    "special",
    "specials",
    "season",
    "part",
    "cour",
];

fn is_roman_numeral_token(token: &str) -> bool {
    matches!(
        token,
        "ii" | "iii" | "iv" | "v" | "vi" | "vii" | "viii" | "ix" | "x"
    )
}

/// A trailing leftover is tolerable only when it looks like a stray tag: plain
/// letters, never a number or numeral that could carry sequel or season
/// numbering, and never a word that names another entry of the same show.
fn trailing_leftover_token_is_tolerable(token: &str) -> bool {
    !token.is_empty()
        && token.chars().all(|ch| ch.is_ascii_alphabetic())
        && !is_roman_numeral_token(token)
        && !IDENTITY_EXTENDING_LEFTOVER_WORDS.contains(&token)
}

/// A bare group tag written as a trailing title word (`Title GRP S01E21`)
/// keeps the neutral extraction one or two words longer than any key of the
/// title. Text alone cannot tell such a tag from a word that belongs to the
/// name (`Title SVU`, `Title Shippuden`), and an indexer text search returns
/// those spin-offs for the base show, so this lane never accepts on text: it
/// needs external ids that agree with the subject and conflict with nothing.
/// The title key must still cover the head of the context-free extraction,
/// so bias and ids refine an anchored identity and never manufacture one.
fn trailing_leftover_release_matches_title_evidence(
    parsed: &ParsedReleaseMetadata,
    neutral: &NeutralReleaseName,
    evidence: &CanonicalTitleEvidence,
    asserted_ids: Option<bool>,
    year_corroborated: bool,
) -> Option<TitleEvidenceMatch> {
    if !evidence_has_episodes(evidence) {
        return None;
    }
    let ids = match (asserted_ids, evidence.spelling_identity.parsed_ids(parsed)) {
        (Some(false), _) | (_, Some(false)) => return None,
        (Some(true), _) | (_, Some(true)) => true,
        _ => false,
    };
    if !ids {
        return None;
    }

    let mut best: Option<(String, String, String)> = None;
    for anchor_key in &neutral.anchors {
        let tokens = anchor_key.split_whitespace().collect::<Vec<_>>();
        let shortest_prefix = tokens
            .len()
            .saturating_sub(MAX_TRAILING_LEFTOVER_TOKENS)
            .max(1);
        for prefix_len in (shortest_prefix..tokens.len()).rev() {
            let leftover = &tokens[prefix_len..];
            if !leftover
                .iter()
                .all(|token| trailing_leftover_token_is_tolerable(token))
            {
                continue;
            }
            let prefix = tokens[..prefix_len].join(" ");
            let Some(matched_key) = evidence_key_for_normalized(evidence, &prefix) else {
                continue;
            };
            if best
                .as_ref()
                .is_none_or(|(_, best_prefix, _)| prefix.len() > best_prefix.len())
            {
                best = Some((matched_key, prefix, leftover.join(" ")));
            }
            break;
        }
    }
    let (matched_key, prefix, leftover) = best?;

    // The target-biased parse must read that same key at the head of a title
    // zone, so the leftover is the tail of the zone and not its start. A
    // catalog alias can be written so that the parser never reads it back
    // (`Name／Other (ABBR)`), so, as in the relaxed lane, the prefix that the
    // context-free extraction already tied to a catalog key joins the context
    // for this one parse only. Its position is still the parser's to decide.
    let mut context = evidence.parse_context.clone();
    context.aliases.push(crate::release_parser::ContextAlias {
        name: prefix.clone(),
        season: None,
    });
    let contextual = crate::analyze_release_for_target(&parsed.raw_title, &context);
    let candidate = contextual.best_candidate()?;
    let confirmed = candidate.context_title_matches.iter().any(|hit| {
        hit.kind != crate::release_parser::ContextTitleMatchKind::EpisodeTitle
            && crate::title_matching::canonical_lookup_key(&hit.raw) == prefix
            && candidate.zones.title_zones.iter().any(|zone| {
                hit.token_range.start_token == zone.start_token
                    && hit.token_range.end_token <= zone.end_token
            })
    });
    if !confirmed {
        tracing::debug!(
            release = parsed.raw_title,
            matched_alias = matched_key,
            leftover,
            "release title trailing leftover rejected: title key not at the head of a title zone"
        );
        return None;
    }

    let year_corroborated = year_corroborated
        || (candidate.projected.year.is_some()
            && evidence.year.is_some()
            && candidate.projected.year == evidence.year);
    tracing::debug!(
        release = parsed.raw_title,
        matched_alias = matched_key,
        leftover,
        "release title matched with a trailing leftover on external id agreement"
    );
    Some(TitleEvidenceMatch {
        exact_unique: false,
        spelling: None,
        matched_key,
        year_corroborated,
        id_corroborated: true,
        requires_external_id: false,
    })
}

fn contextual_release_matches_title_evidence(
    parsed: &ParsedReleaseMetadata,
    neutral: &NeutralReleaseName,
    evidence: &CanonicalTitleEvidence,
    year_corroborated: bool,
    target_analysis: Option<&crate::ReleaseParseAnalysis>,
) -> Option<TitleEvidenceMatch> {
    // Pass 1 — the unbiased extraction must name this title before the
    // target-biased parse is allowed to prove anything. Bias can refine an
    // anchored identity (projection, numbering, year); it can never
    // manufacture one.
    let anchored = neutral.anchors.iter().any(|anchor_key| {
        evidence_key_for_normalized(evidence, anchor_key).is_some()
            || extraction_decomposes_into_evidence_keys(evidence, anchor_key)
            // An anchor that is the bare form of an alias ending in its own year.
            || evidence.alias_own_year.contains_key(anchor_key.as_str())
    });
    if !anchored {
        return None;
    }

    // Pass 2 — the target-biased parse confirms the anchor and supplies the
    // projection the acquisition pipeline actually consumes.
    let parsed_here;
    let contextual = match target_analysis {
        Some(analysis) => analysis,
        None => {
            parsed_here =
                crate::analyze_release_for_target(&parsed.raw_title, &evidence.parse_context);
            &parsed_here
        }
    };
    // Unresolved episode coverage does not invalidate an independently anchored
    // title. Numbering and unresolved-pack checks govern automatic acquisition.
    let best_candidate = contextual.best_candidate()?;

    let year_corroborated = year_corroborated
        || (best_candidate.projected.year.is_some()
            && evidence.year.is_some()
            && best_candidate.projected.year == evidence.year);

    // The biased parse's pre-projection canonical/alias spans confirm the
    // anchor; each must sit inside a recognized title zone. Full zone
    // accounting is the anchor's job now — `Electric Bloom` already failed
    // pass 1 for `BLOOM`, because its unbiased extraction names no such key.
    best_candidate
        .context_title_matches
        .iter()
        .filter(|context_match| {
            !matches!(
                context_match.kind,
                crate::release_parser::ContextTitleMatchKind::EpisodeTitle
            )
        })
        .filter(|context_match| {
            best_candidate.zones.title_zones.iter().any(|zone| {
                context_match.token_range.start_token >= zone.start_token
                    && context_match.token_range.end_token <= zone.end_token
            })
        })
        .filter_map(|context_match| {
            let normalized = crate::title_matching::canonical_lookup_key(&context_match.raw);
            // The bare form of an alias that
            // ends in its own year, when the name carries no year or that year,
            // and the alias spans a whole title zone (`Lantern` is not `Lantern
            // and Robin`).
            if let Some((alias_key, alias_year)) = evidence.alias_own_year.get(&normalized)
                && parsed.year.is_none_or(|year| year == *alias_year)
                && best_candidate.zones.title_zones.iter().any(|zone| {
                    context_match.token_range.start_token == zone.start_token
                        && context_match.token_range.end_token == zone.end_token
                })
            {
                return Some(TitleEvidenceMatch {
                    exact_unique: false,
                    spelling: None,
                    id_corroborated: false,
                    matched_key: alias_key.clone(),
                    year_corroborated: parsed.year == Some(*alias_year),
                    requires_external_id: false,
                });
            }
            let matched_key = evidence_key_for_normalized(evidence, &normalized)?;
            let canonical_shape =
                crate::import_title_resolution::strip_trailing_year_key(&evidence.canonical_key);
            let is_single_word_alias = context_match.kind
                == crate::release_parser::ContextTitleMatchKind::TitleAlias
                && counts_as_one_word(&normalized)
                && normalized != evidence.canonical_key
                && normalized != canonical_shape;
            let one_word_passes =
                one_word_unique_passes(evidence, &matched_key, parsed, &neutral.parsed);
            Some(TitleEvidenceMatch {
                exact_unique: false,
                spelling: None,
                id_corroborated: false,
                matched_key,
                year_corroborated,
                requires_external_id: is_single_word_alias
                    && !year_corroborated
                    && !one_word_passes,
            })
        })
        .max_by_key(|evidence_match| {
            (
                !evidence_match.requires_external_id,
                evidence
                    .ambiguity
                    .key_is_unique_to_title(&evidence_match.matched_key),
                evidence_match.matched_key.len(),
            )
        })
}

#[cfg(test)]
pub(crate) fn candidate_matches_title_subject(
    candidate: &IndexerSearchResult,
    evidence: &CanonicalTitleEvidence,
) -> bool {
    candidate_title_match(candidate, evidence).is_some()
}

/// Matching counterpart of [`candidate_matches_title_subject`] that retains the
/// disambiguator inputs (matched key and year agreement).
pub(crate) fn candidate_title_match(
    candidate: &IndexerSearchResult,
    evidence: &CanonicalTitleEvidence,
) -> Option<CandidateTitleMatch> {
    let parsed_owned;
    let parsed = if let Some(parsed) = candidate.parsed_release_metadata.as_ref() {
        parsed
    } else {
        parsed_owned =
            crate::parse_release_metadata_for_target(&candidate.title, &evidence.parse_context);
        &parsed_owned
    };

    let identity = &evidence.spelling_identity;
    let asserted_ids = strict_external_id_agreement(
        &candidate.response_attributes,
        identity.tvdb_id.as_deref(),
        identity.tmdb_id.as_deref(),
        identity.imdb_id.as_deref(),
        identity.anidb_id.as_deref(),
    );
    match_parsed_release_with_asserted_ids(parsed, evidence, asserted_ids).map(|evidence_match| {
        if let Some(spelling) = &evidence_match.spelling {
            tracing::debug!(
                release = candidate.title,
                alias = spelling.key,
                locale = spelling.locale,
                distance = spelling.distance,
                "candidate title spelling evidence"
            );
        }
        CandidateTitleMatch {
            evidence_match: Some(evidence_match),
        }
    })
}

/// For an identity-ambiguous subject, an automatic candidate must present one
/// positive disambiguator. `external_id_agreement` is computed by
/// [`candidate_external_id_agreement`] from the captured response attributes.
/// An indexer-asserted id suffices alone; a contradicting parsed year has
/// already vetoed the match upstream in
/// [`match_parsed_release_to_title_evidence`], so the year veto still outranks
/// it. Only `Some(true)` satisfies the gate — a disagreement or an absent
/// assertion is simply not a disambiguator, never a veto of its own.
pub(crate) fn candidate_presents_identity_disambiguator(
    evidence: &CanonicalTitleEvidence,
    title_match: &CandidateTitleMatch,
    external_id_agreement: Option<bool>,
) -> bool {
    if let Some(evidence_match) = title_match.evidence_match.as_ref() {
        // Preserve independently proven raw IDs as well as release years.
        if evidence_match.year_corroborated || evidence_match.id_corroborated {
            return true;
        }
        // The matched key is an alias unique to this title within the library
        // collision set, not the shared bare key.
        if evidence
            .ambiguity
            .key_is_unique_to_title(&evidence_match.matched_key)
        {
            return true;
        }
    }

    // External-id agreement can break the identity tie;
    // `title_validated_upstream` remains diagnostic provenance and cannot.
    external_id_agreement.unwrap_or(false)
}

const EXTERNAL_ID_CONFLICTS_EXTRA_KEY: &str = "scryer_external_id_conflicts";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ExternalIdComparison {
    compared: bool,
    matched: bool,
    conflicts: Vec<ExternalIdConflict>,
}

impl ExternalIdComparison {
    fn agreement(&self) -> Option<bool> {
        if self.matched {
            Some(true)
        } else {
            self.compared.then_some(false)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ExternalIdConflict {
    kind: &'static str,
    expected: String,
    actual: String,
}

/// Compare the indexer's response ids against ids Scryer already holds.
///
/// Agreement is positive disambiguating evidence. Conflicts remain advisory:
/// they are retained separately for diagnostics and never override an
/// agreement from another id kind.
pub(crate) fn external_id_agreement(
    response: &IndexerResponseAttributes,
    tvdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    imdb_id: Option<&str>,
    anidb_id: Option<&str>,
) -> Option<bool> {
    external_id_comparison(response, tvdb_id, tmdb_id, imdb_id, anidb_id).agreement()
}

/// Relaxed spelling proof requires all comparable id assertions to agree.
pub(crate) fn strict_external_id_agreement(
    response: &IndexerResponseAttributes,
    tvdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    imdb_id: Option<&str>,
    anidb_id: Option<&str>,
) -> Option<bool> {
    let comparison = external_id_comparison(response, tvdb_id, tmdb_id, imdb_id, anidb_id);
    if comparison.conflicts.is_empty() {
        comparison.agreement()
    } else {
        Some(false)
    }
}

fn numeric_external_id_values(
    response: Option<&str>,
    subject: Option<&str>,
) -> Option<(String, String)> {
    let response = response.map(str::trim).filter(|value| !value.is_empty())?;
    let subject = subject.map(str::trim).filter(|value| !value.is_empty())?;
    Some((response.to_string(), subject.to_string()))
}

fn imdb_external_id_values(
    response: Option<&str>,
    subject: Option<&str>,
) -> Option<(String, String)> {
    let response = crate::normalize::normalize_imdb_id(response?)?;
    let subject = crate::normalize::normalize_imdb_id(subject?)?;
    Some((response, subject))
}

fn external_id_comparison(
    response: &IndexerResponseAttributes,
    tvdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    imdb_id: Option<&str>,
    anidb_id: Option<&str>,
) -> ExternalIdComparison {
    let mut comparison = ExternalIdComparison::default();
    // AniDB numbers each cour of a series on its own, so for a title that also
    // has a TVDB, TMDB or IMDb id a different AniDB id is another cour of the
    // same title. It names the title only when it is the id the title has.
    let anidb_id = anidb_id.filter(|_| tvdb_id.or(tmdb_id).or(imdb_id).is_none());
    for (kind, values) in [
        (
            "tvdb",
            numeric_external_id_values(response.tvdb_id.as_deref(), tvdb_id),
        ),
        (
            "tmdb",
            numeric_external_id_values(response.tmdb_id.as_deref(), tmdb_id),
        ),
        (
            "imdb",
            imdb_external_id_values(response.imdb_id.as_deref(), imdb_id),
        ),
        (
            "anidb",
            numeric_external_id_values(response.anidb_id.as_deref(), anidb_id),
        ),
    ] {
        let Some((actual, expected)) = values else {
            continue;
        };
        comparison.compared = true;
        if actual == expected {
            comparison.matched = true;
        } else {
            comparison.conflicts.push(ExternalIdConflict {
                kind,
                expected,
                actual,
            });
        }
    }
    comparison
}

fn is_cjk_char(ch: char) -> bool {
    matches!(ch,
        '\u{3040}'..='\u{309F}'   // Hiragana
        | '\u{30A0}'..='\u{30FF}' // Katakana (incl. prolonged sound mark)
        | '\u{31F0}'..='\u{31FF}' // Katakana phonetic extensions
        | '\u{3400}'..='\u{4DBF}' // CJK extension A
        | '\u{4E00}'..='\u{9FFF}' // CJK unified ideographs
        | '\u{F900}'..='\u{FAFF}' // CJK compatibility ideographs
        | '\u{FF66}'..='\u{FF9F}' // half-width Katakana
        | '\u{20000}'..='\u{2FA1F}')
}

/// A one-word alias needs no indexer id when no other library title holds it
/// and it is at least six long (a CJK character counts two).
pub(crate) fn one_word_unique_passes(
    evidence: &CanonicalTitleEvidence,
    key: &str,
    parsed: &ParsedReleaseMetadata,
    neutral: &ParsedReleaseMetadata,
) -> bool {
    let min = 6;
    // The word itself is weighed: an alias that carries a year (`ember 2009`)
    // is no longer for it.
    let word = crate::import_title_resolution::strip_trailing_year_key(key);
    let weight: usize = word
        .trim()
        .chars()
        .map(|ch| if is_cjk_char(ch) { 2 } else { 1 })
        .sum();
    weight >= min
        && evidence.ambiguity.key_is_unique_to_title(key)
        && one_word_context_agrees(evidence, parsed, neutral)
        && !longer_own_key_written(evidence, word, &parsed.raw_title)
}

/// The name writes a longer name of this same
/// title that holds the word (`Copperfield Under the Bridge`): that longer name is
/// what the name says, and it stands or falls on its own; the word inside it
/// is no separate evidence.
fn longer_own_key_written(evidence: &CanonicalTitleEvidence, word: &str, raw: &str) -> bool {
    let words = format!(" {} ", crate::title_matching::canonical_lookup_key(raw));
    let word = word.trim();
    evidence.lookup_keys.iter().any(|key| {
        let key = crate::import_title_resolution::strip_trailing_year_key(key).trim();
        key.split_whitespace().count() > 1
            && key.split_whitespace().any(|part| part == word)
            && words.contains(&format!(" {key} "))
    })
}

/// A one-word acceptance never crosses a year the
/// name writes, and never takes a movie for an episode-numbered name. The
/// name's year must fall on the title's year (a movie: within one year) or,
/// for a series, from one year before its first year to its last air year.
fn one_word_context_agrees(
    evidence: &CanonicalTitleEvidence,
    parsed: &ParsedReleaseMetadata,
    neutral: &ParsedReleaseMetadata,
) -> bool {
    let movie = !evidence_has_episodes(evidence);
    if let Some(year) = parsed.year.or(neutral.year) {
        let years: Vec<i32> = evidence
            .year
            .into_iter()
            .chain(
                if movie {
                    None
                } else {
                    Some(evidence.episode_release_years.iter().copied())
                }
                .into_iter()
                .flatten(),
            )
            .collect();
        let (Some(first), Some(last)) = (years.iter().min().copied(), years.iter().max().copied())
        else {
            return false;
        };
        let agrees = if movie {
            (year - first).abs() <= 1
        } else {
            year >= first - 1 && year <= last
        };
        if !agrees {
            return false;
        }
    }
    if movie {
        let episodic = |episode: &crate::ParsedEpisodeMetadata| {
            episode.season.is_some()
                || !episode.season_numbers.is_empty()
                || !episode.episode_numbers.is_empty()
                || !episode.absolute_episode_numbers.is_empty()
                || episode.full_season
                || episode.is_partial_season
                || episode.is_multi_season
                || episode.is_series_pack
        };
        if neutral.episode.as_ref().is_some_and(episodic)
            || parsed.episode.as_ref().is_some_and(episodic)
        {
            return false;
        }
    }
    true
}

pub(crate) fn counts_as_one_word(key: &str) -> bool {
    if key.split_whitespace().count() != 1 {
        return false;
    }
    {
        let key = key.trim();
        if key.chars().count() >= 5 && key.chars().all(is_cjk_char) {
            return false;
        }
    }
    true
}

/// The other names a release writes, each
/// as a whole release name for a fresh match:
/// - a trailing `(…)`/`（…）` aside after the last bracket group: the name with
///   its title group (the first `[…]` group after the group tag that has a
///   letter outside tech words, or the text before the first bracket) put in
///   place of that aside, the aside dropped;
/// - each half of a title written `A / B` (inside that title group, or at
///   the top level before the first bracket): the name with only that half.
pub(crate) fn alt_release_names(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |name: String| {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if !name.is_empty() && name != raw && !out.contains(&name) {
            out.push(name);
        }
    };
    // Top-level `[…]` groups as byte spans of their content.
    let mut groups: Vec<(usize, usize)> = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (at, ch) in raw.char_indices() {
        match ch {
            '[' | '【' => {
                if depth == 0 {
                    start = at + ch.len_utf8();
                }
                depth += 1;
            }
            ']' | '】' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    groups.push((start, at));
                }
            }
            _ => {}
        }
    }
    let trimmed = raw.trim_end();
    let aside = trimmed
        .strip_suffix(')')
        .and_then(|head| head.rfind('(').map(|open| (open, &head[open + 1..])))
        .or_else(|| {
            trimmed.strip_suffix('）').and_then(|head| {
                head.rfind('（')
                    .map(|open| (open, &head[open + '（'.len_utf8()..]))
            })
        })
        .filter(|(open, text)| {
            groups.last().is_some_and(|(_, end)| *open > *end)
                && text.chars().any(char::is_alphabetic)
        });
    let tech = |text: &str| {
        let lower = text.to_lowercase();
        lower.chars().all(|ch| !ch.is_alphabetic() || ch.is_ascii())
            && lower
                .split(|ch: char| !ch.is_ascii_alphanumeric())
                .filter(|word| !word.is_empty())
                .all(|word| {
                    word.chars().any(|ch| ch.is_ascii_digit())
                        || [
                            "bdrip", "webrip", "web", "dl", "hevc", "avc", "flac", "aac", "mkv",
                            "mp4", "x264", "x265", "bit", "bluray", "remux", "raws",
                        ]
                        .contains(&word)
                })
    };
    let title_group = if raw.trim_start().starts_with(['[', '【']) {
        groups
            .iter()
            .skip(1)
            .find(|(from, to)| {
                !tech(&raw[*from..*to]) && raw[*from..*to].chars().any(char::is_alphabetic)
            })
            .copied()
    } else {
        None
    };
    if let (Some((open, text)), Some((from, to))) = (aside, title_group) {
        push(format!("{}{}{}", &raw[..from], text.trim(), &raw[to..open]));
    }
    let halves = |text: &str| -> Vec<String> {
        let parts: Vec<String> = text
            .split(['/', '／'])
            .map(|part| part.trim().to_string())
            .filter(|part| part.chars().any(char::is_alphabetic))
            .collect();
        if parts.len() >= 2 { parts } else { Vec::new() }
    };
    if let Some((from, to)) = title_group {
        for half in halves(&raw[from..to]) {
            push(format!("{}{}{}", &raw[..from], half, &raw[to..]));
        }
    } else {
        let head_end = raw.find(['[', '(', '【']).unwrap_or(raw.len());
        let (head, tail) = raw.split_at(head_end);
        for half in halves(head) {
            push(format!("{half} {tail}"));
        }
    }
    out
}

/// The release name carries a season, episode, absolute number or
/// pack mark, read from its neutral parse.
pub(crate) fn neutral_is_episodic(neutral: &ParsedReleaseMetadata) -> bool {
    neutral.episode.as_ref().is_some_and(|episode| {
        episode.season.is_some()
            || !episode.season_numbers.is_empty()
            || !episode.episode_numbers.is_empty()
            || !episode.absolute_episode_numbers.is_empty()
            || episode.full_season
            || episode.is_partial_season
            || episode.is_multi_season
            || episode.is_series_pack
    })
}

/// An alias key that is only a volume,
/// part, chapter, episode, disc or season word and a number (`vol 1`) names
/// no title.
pub(crate) fn generic_key(key: &str) -> bool {
    let words: Vec<&str> = key.split_whitespace().collect();
    match words.as_slice() {
        [word, number] => {
            matches!(
                *word,
                "vol"
                    | "volume"
                    | "part"
                    | "pt"
                    | "chapter"
                    | "chap"
                    | "ch"
                    | "episode"
                    | "ep"
                    | "disc"
                    | "disk"
                    | "season"
                    | "book"
                    | "no"
                    | "number"
            ) && number.chars().all(|ch| ch.is_ascii_digit())
        }
        _ => false,
    }
}

/// Longer lookup keys that start at a found anchor: the anchor followed by up to four more words of the name, each
/// probe ending before a season, part or episode word or an ordinal.
pub(crate) fn extended_probes(raw_title: &str, anchors: &[String]) -> Vec<String> {
    let whole = crate::title_matching::canonical_lookup_key(raw_title);
    let words: Vec<&str> = whole.split_whitespace().collect();
    let mut out = Vec::new();
    for anchor in anchors {
        let head: Vec<&str> = anchor.split_whitespace().collect();
        if head.is_empty() || head.len() > words.len() {
            continue;
        }
        for start in 0..=words.len() - head.len() {
            if words[start..start + head.len()] != head[..] {
                continue;
            }
            let end = start + head.len();
            for extra in 1..=4 {
                if end + extra > words.len() || extension_stop_word(words[end + extra - 1]) {
                    break;
                }
                let probe = words[start..end + extra].join(" ");
                if !out.contains(&probe) {
                    out.push(probe);
                }
            }
        }
    }
    out
}

/// An extension word that names a season, part, cour or number of the same
/// show, never a different catalog entry: `第三季`, `season`, `s2`, `2nd`.
fn extension_stop_word(word: &str) -> bool {
    let lower = word.to_lowercase();
    if matches!(
        lower.as_str(),
        "season" | "part" | "pt" | "cour" | "series" | "vol" | "volume" | "episode" | "ep"
    ) {
        return true;
    }
    let rest = lower.strip_prefix('s').or_else(|| lower.strip_prefix('e'));
    if rest.is_some_and(|rest| !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit())) {
        return true;
    }
    let digits: String = lower.chars().take_while(|ch| ch.is_ascii_digit()).collect();
    if !digits.is_empty() && matches!(&lower[digits.len()..], "st" | "nd" | "rd" | "th") {
        return true;
    }
    lower.starts_with('第')
        && (lower.ends_with('季')
            || lower.ends_with('期')
            || lower.ends_with('部')
            || lower.ends_with('章')
            || lower.ends_with('話')
            || lower.ends_with('话')
            || lower.ends_with('集'))
}

/// A `(2017-2024)` / `2021-2025` year range in
/// the name, start before end, both 1900..=2099.
pub(crate) fn name_year_range(raw: &str) -> Option<(i32, i32)> {
    let chars: Vec<char> = raw.chars().collect();
    let digits_at = |at: usize| -> Option<i32> {
        if at + 4 > chars.len() || !chars[at..at + 4].iter().all(|ch| ch.is_ascii_digit()) {
            return None;
        }
        if at > 0 && chars[at - 1].is_ascii_digit()
            || chars.get(at + 4).is_some_and(|ch| ch.is_ascii_digit())
        {
            return None;
        }
        chars[at..at + 4]
            .iter()
            .collect::<String>()
            .parse::<i32>()
            .ok()
            .filter(|year| (1900..=2099).contains(year))
    };
    for at in 0..chars.len() {
        let Some(start) = digits_at(at) else { continue };
        let mut next = at + 4;
        while chars.get(next) == Some(&' ') {
            next += 1;
        }
        if !matches!(chars.get(next), Some('-' | '–' | '—')) {
            continue;
        }
        next += 1;
        while chars.get(next) == Some(&' ') {
            next += 1;
        }
        if let Some(end) = digits_at(next)
            && end > start
        {
            return Some((start, end));
        }
    }
    None
}

/// A movie whose whole name is one of its own keys, no other title holds that key, and the name's year (when it
/// has one) is the movie's year: an exact match that needs no indexer id.
fn movie_exact_unique_match(
    parsed: &ParsedReleaseMetadata,
    neutral: &NeutralReleaseName,
    evidence: &CanonicalTitleEvidence,
) -> Option<TitleEvidenceMatch> {
    if evidence_has_episodes(evidence) {
        return None;
    }
    if parsed.year.is_some() && parsed.year != evidence.year {
        return None;
    }
    let key = crate::title_matching::canonical_lookup_key(&parsed.normalized_title);
    if key.is_empty() {
        return None;
    }
    let matched_key = evidence_key_for_normalized(evidence, &key)?;
    if !evidence.ambiguity.key_is_unique_to_title(&matched_key)
        || !evidence.ambiguity.key_is_unique_to_title(&key)
    {
        return None;
    }
    let head = format!("{key} ");
    if !neutral
        .anchors
        .iter()
        .any(|anchor| *anchor == key || anchor.starts_with(&head))
    {
        return None;
    }
    Some(TitleEvidenceMatch {
        exact_unique: true,
        spelling: None,
        id_corroborated: false,
        year_corroborated: parsed.year.is_some() && parsed.year == evidence.year,
        matched_key,
        requires_external_id: false,
    })
}

/// Whether a name year that already failed the exact checks is still let
/// through. A movie's year may be off by one. A series or anime name's year
/// only chooses between same-name titles (as Sonarr reads it): a year that
/// disagrees passes from five years before the title's first year (a
/// production year), and is refused only when it falls more than thirteen
/// years past the title's last catalog air year (a 2023 name for a series
/// whose episodes aired 1989-1993). A year within one of the title's year or
/// of an episode's air year also passes.
pub(crate) fn name_year_tolerated(parsed_year: i32, evidence: &CanonicalTitleEvidence) -> bool {
    let near = |year: i32| (parsed_year - year).abs() <= 1;
    if !evidence_has_episodes(evidence) {
        return evidence.year.is_some_and(near);
    }
    let first = evidence.year.unwrap_or(parsed_year);
    let past_last_air = evidence
        .episode_release_years
        .iter()
        .copied()
        .max()
        .is_some_and(|aired| parsed_year > aired + 13);
    (parsed_year >= first - 5 && !past_last_air)
        || evidence.year.is_some_and(near)
        || evidence
            .episode_release_years
            .iter()
            .any(|year| near(*year))
}

/// Whether a name year that disagrees with the title's is a remake's: a
/// series or anime name that points at season one and writes a year more than
/// one past the title's last catalog air year (its own year when no episode
/// has an air date) is a new series of that name, not a later season.
pub(crate) fn season_one_remake(
    parsed_year: i32,
    parsed: &ParsedReleaseMetadata,
    evidence: &CanonicalTitleEvidence,
    title_year: Option<i32>,
) -> bool {
    evidence_has_episodes(evidence)
        && evidence
            .episode_release_years
            .iter()
            .copied()
            .chain(title_year)
            .max()
            .is_some_and(|last| parsed_year > last + 1)
        && parsed.episode.as_ref().is_some_and(|episode| {
            episode.air_date.is_none()
                && episode.season_numbers.iter().all(|season| *season == 1)
                && match episode.season {
                    Some(season) => season == 1,
                    None => {
                        episode.season_numbers.is_empty()
                            && (!episode.episode_numbers.is_empty()
                                || episode.absolute_episode.is_some()
                                || !episode.absolute_episode_numbers.is_empty())
                    }
                }
        })
}

/// The name writes an episode range or a dashed episode number the
/// parser did not read (`[01-170]`, `[01-02 из 02]`, `Kettle X Kettle 2011 - 010`).
pub(crate) fn written_episode_range(release_title: &str) -> bool {
    let is_num = |text: &str| {
        !text.is_empty() && text.len() <= 4 && text.chars().all(|ch| ch.is_ascii_digit())
    };
    let mut rest = release_title;
    while let Some(at) = rest.find('[') {
        let after = &rest[at + 1..];
        let Some(end) = after.find(']') else { break };
        let inner = after[..end].trim();
        let head = inner.split(" из ").next().unwrap_or(inner);
        if let Some((left, right)) = head.split_once('-')
            && is_num(left.trim())
            && is_num(right.trim())
        {
            return true;
        }
        rest = &after[end + 1..];
    }
    let mut rest = release_title;
    while let Some(at) = rest.find(" - ") {
        let after = &rest[at + 3..];
        let digits: String = after.chars().take_while(|ch| ch.is_ascii_digit()).collect();
        let next = after[digits.len()..].chars().next();
        if (2..=4).contains(&digits.len())
            && next.is_none_or(|ch| ch == ' ' || ch == '(' || ch == '[' || ch == '.')
        {
            return true;
        }
        rest = after;
    }
    false
}

fn candidate_external_id_comparison(
    candidate: &IndexerSearchResult,
    subject: &ResolvedReleaseSearchSubject,
) -> ExternalIdComparison {
    external_id_comparison(
        &candidate.response_attributes,
        subject.tvdb_id.as_deref(),
        subject.tmdb_id.as_deref(),
        subject.imdb_id.as_deref(),
        subject.anidb_id.as_deref(),
    )
}

fn candidate_external_id_agreement(
    candidate: &IndexerSearchResult,
    subject: &ResolvedReleaseSearchSubject,
) -> Option<bool> {
    candidate_external_id_comparison(candidate, subject).agreement()
}

fn annotate_external_id_diagnostics(
    candidate: &mut IndexerSearchResult,
    subject: &ResolvedReleaseSearchSubject,
) {
    let comparison = candidate_external_id_comparison(candidate, subject);
    if comparison.conflicts.is_empty() {
        candidate.extra.remove(EXTERNAL_ID_CONFLICTS_EXTRA_KEY);
        return;
    }
    candidate.extra.insert(
        EXTERNAL_ID_CONFLICTS_EXTRA_KEY.to_string(),
        serde_json::Value::Array(
            comparison
                .conflicts
                .into_iter()
                .map(|conflict| {
                    serde_json::json!({
                        "kind": conflict.kind,
                        "expected": conflict.expected,
                        "actual": conflict.actual,
                    })
                })
                .collect(),
        ),
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CandidateParseState {
    Parsed,
    Ambiguous,
    Unparseable,
}

fn candidate_parse_state(candidate: &IndexerSearchResult) -> CandidateParseState {
    let Some(parsed) = candidate.parsed_release_metadata.as_ref() else {
        return CandidateParseState::Unparseable;
    };

    if matches!(parsed.disposition, ParseDisposition::Unparseable)
        || parsed
            .parse_hints
            .iter()
            .any(|hint| hint == "v2:unparseable" || hint == "parse_status:unparseable")
    {
        return CandidateParseState::Unparseable;
    }
    if parsed.is_ambiguous
        || matches!(parsed.disposition, ParseDisposition::Ambiguous)
        || parsed
            .parse_hints
            .iter()
            .any(|hint| hint == "v2:ambiguous" || hint == "parse_status:ambiguous")
    {
        return CandidateParseState::Ambiguous;
    }
    CandidateParseState::Parsed
}

fn normalized_release_identity(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

/// Every name a stored file can be recognised by: the release it was grabbed
/// as, the scene name it carried, and the **stems** of the paths it has lived
/// at.
///
/// Stems, not paths. The path entries are absolute, so an exact comparison
/// against them is essentially always false — which is why the old rule fell
/// back to `contains`, and `contains` is what made this check wrong in the
/// direction that matters: `Show.S01E01.1080p-GRP` is a substring of
/// `/data/TV/Show/Show.S01E01.1080p-GRP.PROPER.mkv`, so the PROPER of a release
/// already on disk reported "already active" and could never be grabbed.
fn release_identities(file: &impl ReleaseIdentityFile) -> impl Iterator<Item = String> + '_ {
    file.release_names()
        .into_iter()
        .flatten()
        .map(normalized_release_identity)
        .chain(
            file.release_paths()
                .into_iter()
                .flatten()
                .filter_map(|path| {
                    std::path::Path::new(path)
                        .file_stem()
                        .and_then(|stem| stem.to_str())
                        .map(normalized_release_identity)
                }),
        )
}

trait ReleaseIdentityFile {
    fn file_id(&self) -> &str;
    fn release_names(&self) -> [Option<&str>; 2];
    fn release_paths(&self) -> [Option<&str>; 2];
}

impl ReleaseIdentityFile for TitleMediaFile {
    fn file_id(&self) -> &str {
        &self.id
    }
    fn release_names(&self) -> [Option<&str>; 2] {
        [
            self.grabbed_release_title.as_deref(),
            self.scene_name.as_deref(),
        ]
    }
    fn release_paths(&self) -> [Option<&str>; 2] {
        [self.original_file_path.as_deref(), Some(&self.file_path)]
    }
}

impl ReleaseIdentityFile for crate::MediaFileCutoffSummary {
    fn file_id(&self) -> &str {
        &self.id
    }
    fn release_names(&self) -> [Option<&str>; 2] {
        [
            self.grabbed_release_title.as_deref(),
            self.scene_name.as_deref(),
        ]
    }
    fn release_paths(&self) -> [Option<&str>; 2] {
        [self.original_file_path.as_deref(), Some(&self.file_path)]
    }
}

/// Has this exact release already landed in the scope? The anti-loop guard: a
/// re-grab of a file Scryer already holds is never an upgrade.
///
/// Scoped by the **subject's incumbent file ids** rather than by a scalar
/// `episode_id`. `SubmissionScope::episode_id()` is `Some` only for a single
/// episode, so every pack, batch, title and link scope used to match *any* file
/// of the title; and a multi-episode file's span lives on the link table, not on
/// the row's scalar column. The subject already holds exactly the primary files
/// occupying the scope, whatever its shape, so membership by file id is
/// span-correct by construction.
fn candidate_matches_existing_media_file<F: ReleaseIdentityFile>(
    candidate: &IndexerSearchResult,
    existing_files: &[F],
    subject: &crate::admission::AdmissionSubject,
) -> bool {
    let release_title = normalized_release_identity(&candidate.title);
    if release_title.is_empty() {
        return false;
    }
    let in_scope: HashSet<&str> = subject
        .incumbents()
        .iter()
        .map(|incumbent| incumbent.file_id.as_str())
        .collect();
    if in_scope.is_empty() {
        return false;
    }

    existing_files
        .iter()
        .filter(|file| in_scope.contains(file.file_id()))
        .any(|file| release_identities(file).any(|identity| identity == release_title))
}

pub(crate) fn annotate_auto_decision(
    candidate: &mut IndexerSearchResult,
    code: ReleaseAutoDecisionCode,
) {
    candidate.auto_eligible = Some(code.is_eligible());
    candidate.auto_decision_code = Some(code.as_str().to_string());
    candidate.auto_decision_summary = Some(code.summary().to_string());
}

/// Whether `candidate` already carries the annotation
/// [`annotate_auto_decision`] gives `code`, so that its own explanation is
/// [`release_decision_explanation_for`] with that code.
pub(crate) fn candidate_carries_auto_decision(
    candidate: &IndexerSearchResult,
    code: ReleaseAutoDecisionCode,
) -> bool {
    candidate.auto_eligible == Some(code.is_eligible())
        && candidate.auto_decision_code.as_deref() == Some(code.as_str())
        && candidate.auto_decision_summary.as_deref() == Some(code.summary())
}

pub(crate) fn serialize_decision_explanation(candidate: &IndexerSearchResult) -> Option<String> {
    scryer_codec::json::to_string(&decision_explanation(candidate)).ok()
}

/// The explanation a release decision records for `candidate` as annotated.
#[cfg(test)]
pub(crate) fn release_decision_explanation(
    candidate: &IndexerSearchResult,
) -> crate::ReleaseDecisionExplanation {
    decision_explanation(candidate)
}

/// The explanation `candidate` records once annotated with `code` — what
/// [`annotate_auto_decision`] on a copy of the candidate and then building
/// its explanation produce — without copying the candidate.
pub(crate) fn release_decision_explanation_for(
    candidate: &IndexerSearchResult,
    code: ReleaseAutoDecisionCode,
) -> crate::ReleaseDecisionExplanation {
    release_explanation(
        candidate,
        AutoDecisionAnnotation {
            eligible: Some(code.is_eligible()),
            code: Some(crate::Recorded::Known(code)),
            summary: Some(code.summary()),
        },
    )
}

/// The `auto_decision` fields an explanation records, as
/// [`annotate_auto_decision`] sets them on a candidate.
struct AutoDecisionAnnotation<'a> {
    eligible: Option<bool>,
    code: Option<crate::Recorded<ReleaseAutoDecisionCode>>,
    summary: Option<&'a str>,
}

impl<'a> AutoDecisionAnnotation<'a> {
    fn of(candidate: &'a IndexerSearchResult) -> Self {
        Self {
            eligible: candidate.auto_eligible,
            code: candidate
                .auto_decision_code
                .as_deref()
                .map(crate::Recorded::from_name),
            summary: candidate.auto_decision_summary.as_deref(),
        }
    }
}

fn decision_explanation(candidate: &IndexerSearchResult) -> crate::ReleaseDecisionExplanation {
    release_explanation(candidate, AutoDecisionAnnotation::of(candidate))
}

fn release_explanation(
    candidate: &IndexerSearchResult,
    auto_decision: AutoDecisionAnnotation<'_>,
) -> crate::ReleaseDecisionExplanation {
    use crate::acquisition::decision_explanation::{
        RecordedAutoDecision, RecordedCandidate, RecordedExternalIdConflict, RecordedParse,
        RecordedQualityDecision, RecordedScoringEntry,
    };
    let quality = candidate.quality_profile_decision.as_ref();
    let parsed = candidate
        .parsed_release_metadata
        .as_ref()
        .map(|parsed| RecordedParse {
            raw_title: Some(parsed.raw_title.clone()),
            normalized_title: Some(parsed.normalized_title.clone()),
            normalized_title_variants: Some(parsed.normalized_title_variants.clone()),
            year: Some(parsed.year),
            quality: Some(parsed.quality.clone()),
            source: Some(parsed.source.map(crate::Recorded::Known)),
            release_group: Some(parsed.release_group.clone()),
            disposition: Some(crate::Recorded::Known(parsed.disposition)),
            parse_family: Some(crate::Recorded::Known(parsed.parse_family)),
            parse_confidence: Some(f64::from(parsed.parse_confidence)),
            is_ambiguous: Some(parsed.is_ambiguous),
            parse_hints: Some(parsed.parse_hints.clone()),
        });
    let not_blank = |value: Option<&str>| value.is_some_and(|value| !value.trim().is_empty());
    crate::ReleaseDecisionExplanation::Release(Box::new(crate::ReleaseExplanation {
        candidate: Some(RecordedCandidate {
            source: Some(candidate.source.clone()),
            source_kind: Some(candidate.source_kind.map(crate::Recorded::Known)),
            guid: Some(candidate.guid.clone()),
            download_url_present: Some(not_blank(candidate.download_url.as_deref())),
            link_present: Some(not_blank(candidate.link.as_deref())),
            external_id_conflicts: Some(
                candidate
                    .extra
                    .get(EXTERNAL_ID_CONFLICTS_EXTRA_KEY)
                    .map(RecordedExternalIdConflict::list_from_extra),
            ),
        }),
        auto_decision: Some(RecordedAutoDecision {
            eligible: Some(auto_decision.eligible),
            code: Some(auto_decision.code),
            summary: Some(auto_decision.summary.map(str::to_owned)),
            decided_by: Some(
                quality
                    .and_then(|decision| decision.decided_by)
                    .map(crate::Recorded::Known),
            ),
        }),
        quality_profile_decision: Some(RecordedQualityDecision {
            allowed: Some(quality.map(|decision| decision.allowed)),
            block_codes: Some(quality.map(|decision| decision.block_codes.clone())),
            release_score: Some(quality.map(|decision| decision.release_score)),
            preference_score: Some(quality.map(|decision| decision.preference_score)),
            scoring_log: Some(quality.map_or_default(|decision| {
                decision
                    .scoring_log
                    .iter()
                    .map(RecordedScoringEntry::of)
                    .collect()
            })),
        }),
        parsed: Some(parsed),
        external_announcement: None,
    }))
}

/// Sonarr-style episode anchoring for numbering-scoped subjects: an episode or
/// season search must not auto-grab a release whose parse carries no episode
/// identity at all (movie-shaped bare-title junk survives the title guard for
/// generic names like "Pals"), or whose numbering contradicts the target.
/// Absent parse data stays permissive — the ambiguous/unparseable handling in
/// `evaluate_auto_candidate` owns that case. Daily (air-date) and season-pack
/// parses carry an episode identity and are only checked for fields both
/// sides actually have, mirroring the strategy-level guard in the search
/// client.
fn candidate_numbering_contradicts_subject(
    candidate: &IndexerSearchResult,
    subject: &ResolvedReleaseSearchSubject,
) -> bool {
    if subject.season.is_none() && subject.episode.is_none() && subject.absolute_episode.is_none() {
        return false;
    }
    let Some(parsed) = candidate.parsed_release_metadata.as_ref() else {
        return false;
    };
    let Some(episode) = parsed.episode.as_ref() else {
        // A release that carries no numbering at all cannot answer a subject
        // that names one. The single exception is a specials-season subject
        // with no episode number of its own: specials are published under
        // names that assert nothing ("{title} OVA", "{title} - {special
        // name}"), so that pairing stays with the coverage resolver rather
        // than being vetoed here.
        return !(subject.season == Some(0)
            && subject.episode.is_none()
            && subject.absolute_episode.is_none());
    };
    crate::acquisition_coverage::parsed_numbering_contradicts_episode(
        subject.season,
        subject.episode,
        subject.absolute_episode,
        episode,
    )
}

/// A candidate's PROPER/REPACK rank, `0` when it could not be parsed.
///
/// An unparsed result already loses on tier and on score; reading it as
/// revision 0 keeps it from *winning* the revision step, which is the only way
/// a missing parse could help it.
fn candidate_revision(candidate: &IndexerSearchResult) -> i32 {
    candidate
        .parsed_release_metadata
        .as_deref()
        .map_or_default(crate::acquisition::scoring::revision_rank)
}

/// Honor-mode exception for a later revision of a matching known group in the
/// same tier. Empty scopes, unrelated groups and Ignore mode use ordinary rules.
/// A pack can qualify against one member, but admission still checks each member
/// and candidate-wide ranking requires every incumbent to be related.
pub(crate) fn candidate_is_revision_upgrade(
    candidate: crate::admission::CandidateFacts,
    subject: &crate::admission::AdmissionSubject,
) -> bool {
    subject
        .incumbents()
        .iter()
        .any(|incumbent| revision_upgrade_over(candidate, incumbent))
}

/// Sonarr's `IsRevisionUpgrade` against one file: same tier, later revision.
fn revision_upgrade_over(
    candidate: crate::admission::CandidateFacts,
    incumbent: &crate::admission::Incumbent,
) -> bool {
    candidate.facts().revision_cmp(&incumbent.facts()).is_gt()
}

/// Has this scope reached its cutoff — **both** halves of it?
///
/// Sonarr's `CutoffNotMet` is `QualityCutoffNotMet || CustomFormatCutoffNotMet`,
/// so a scope is finished only when the quality *and* the format score have both
/// arrived. Checking the quality half alone would defeat the format cutoff:
/// `derive_format_cutoff_targets` would nominate a scope whose bar sits below
/// `cutoff_score`, and every lane would then refuse its candidates
/// `CutoffReached` because the quality was fine.
///
/// An unoccupied scope answers `true` for the score half — there is no bar to
/// fall short of — which is moot in practice, because a scope with no file has
/// no analyzed quality either and the quality half is already `false`.
///
/// The quality half comes from
/// `QualityProfileCriteria::quality_cutoff_met`, which a profile without a
/// quality-tier gate answers as met for any file, leaving `cutoff_score`
/// alone to decide.
///
/// The audio language preferences do not move the cutoff. A file still
/// missing its preferred language is at cutoff like any other; what it keeps
/// is the language escape in [`cutoff_refusal`], so only a release that
/// actually improves the language gets past, and see
/// [`scope_still_wants_language`] for the scope-level skip.
pub(crate) fn incumbent_at_cutoff(
    quality_cutoff_met: bool,
    subject: &crate::admission::AdmissionSubject,
    cutoff_score: Option<i32>,
    pipeline: &crate::DecisionPipeline,
) -> bool {
    let best = subject.best_incumbent_record(pipeline);
    quality_cutoff_met
        && cutoff_score.is_none_or(|cutoff| best.is_none_or(|incumbent| incumbent.score >= cutoff))
}

/// Whether the scope's best file still lacks something the audio language
/// preferences ask for, through a language gate the profile runs — so a scope
/// at cutoff is not finished, because a release in a better language can still
/// escape the cutoff.
pub(crate) fn scope_still_wants_language(
    subject: &crate::admission::AdmissionSubject,
    pipeline: &crate::DecisionPipeline,
) -> bool {
    subject
        .best_incumbent_record(pipeline)
        .is_some_and(|incumbent| pipeline.still_wants(&incumbent.facts().side))
}

/// The escape from the cutoff over the file that set it, by the rule a
/// recent grab at its cutoff also follows:
/// [`crate::DecisionPipeline::passes_reached_cutoff`].
///
/// For the language steps: a better preferred rank always counts. More
/// optional languages count only when the incumbent is still wanted for them,
/// which is when the profile's libraries keep searching for optional
/// languages; otherwise an optional language improves a file when one turns
/// up but is not worth going past the cutoff for. A step the profile's
/// pipeline does not run opens no escape.
fn candidate_escapes_reached_cutoff(
    candidate: crate::admission::CandidateFacts,
    subject: &crate::admission::AdmissionSubject,
) -> bool {
    let pipeline = &candidate.pipeline;
    subject
        .best_incumbent_record(pipeline)
        .is_some_and(|incumbent| {
            pipeline.passes_reached_cutoff(&candidate.facts(), &incumbent.facts())
        })
}

/// The one cutoff gate.
///
/// Sonarr's `QualityCutoffNotMet` is two halves: the scope's best file has
/// reached the profile cutoff (`incumbent_at_cutoff`, resolved per scope by the
/// lane), **and** the candidate is not a revision upgrade over it. Both halves
/// used to live in different places — a scope-level `if cutoff_reached { return }`
/// in each of the three auto lanes, which is why a PROPER could never reach a
/// scope that had otherwise finished.
///
/// The old-file guard is **cutoff-independent** and keyed on the revision
/// escape: the candidate genuinely is a PROPER over a file Scryer holds, and
/// Scryer is declining it on age alone, whether or not the scope has reached
/// its cutoff — Sonarr's `ProperSpecification` never consults the cutoff. It is
/// a *different* refusal with its own reason code. RSS/pending only — that
/// specification accepts unconditionally when a search produced the candidate.
pub(crate) fn cutoff_refusal(
    candidate: crate::admission::CandidateFacts,
    subject: &crate::admission::AdmissionSubject,
    incumbent_at_cutoff: bool,
    is_rss_lane: bool,
    now: &DateTime<Utc>,
) -> Option<ReleaseAutoDecisionCode> {
    // The revision escape and the old-file guard come first, because both are
    // cutoff-independent: Sonarr's `ProperSpecification` rejects a PROPER for a
    // week-old file whether or not the scope has reached its cutoff, and a
    // PROPER over a below-cutoff file is still the revision upgrade the ladder
    // admits. Gating the age check behind `incumbent_at_cutoff` made it inert
    // for every below-cutoff scope — exactly the scopes that see the most
    // PROPERs.
    if candidate_is_revision_upgrade(candidate, subject) {
        let proper_for_old_file = is_rss_lane
            && subject.incumbents().iter().any(|incumbent| {
                revision_upgrade_over(candidate, incumbent)
                    && crate::acquisition_policy::file_predates_proper_window(
                        Some(incumbent.created_at.as_str()),
                        now,
                    )
            });
        return proper_for_old_file.then_some(ReleaseAutoDecisionCode::ProperForOldFile);
    }
    if !incumbent_at_cutoff {
        return None;
    }
    // The language escape, the cutoff's other exception: a scope at cutoff
    // that still lacks its preferred language (or, when configured, an
    // optional one) lets a release that brings it through to the ladder, and
    // nothing else. The ladder still decides whether it lands.
    if candidate_escapes_reached_cutoff(candidate, subject) {
        return None;
    }
    Some(ReleaseAutoDecisionCode::CutoffReached)
}

/// Apply the shared admission rule to one search candidate.
fn candidate_meets_minimum_seeders(
    candidate: &IndexerSearchResult,
    thresholds: &HashMap<String, i32>,
) -> bool {
    let threshold = candidate
        .indexer_id
        .as_deref()
        .and_then(|indexer_id| thresholds.get(indexer_id))
        .copied()
        .unwrap_or(0);
    crate::acquisition::seed_goals::meets_minimum_seeders(
        candidate.source_kind,
        candidate.indexer_id.as_deref(),
        crate::acquisition::seed_goals::seeders_from_extra(&candidate.extra),
        threshold,
    )
}

/// Evaluate only the delay-profile portion of the automatic decision using the
/// same current candidate and incumbent facts as the full evaluator. RSS uses
/// the returned exact deadline when persisting a temporary decision.
pub(crate) fn auto_candidate_delay_decision(
    candidate: &IndexerSearchResult,
    context: &AutoCandidateEvaluationContext<'_>,
) -> Option<crate::delay_profile::DelayDecision> {
    automatic_candidate_delay_decision(
        candidate,
        context.title,
        context.admission,
        context.profile,
        context.delay_profiles,
        context.user_invoked,
        context.oldest_overlapping_pending_published_at,
        context.now,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "the search lane must reuse the exact delay inputs used by automatic evaluation"
)]
pub(crate) fn automatic_candidate_delay_decision(
    candidate: &IndexerSearchResult,
    title: &Title,
    admission: &crate::admission::AdmissionSubject,
    profile: &QualityProfile,
    delay_profiles: &[DelayProfile],
    user_invoked: bool,
    oldest_overlapping_pending_published_at: Option<DateTime<Utc>>,
    now: &DateTime<Utc>,
) -> Option<crate::delay_profile::DelayDecision> {
    let candidate_score = candidate
        .quality_profile_decision
        .as_ref()
        .map_or_default(|decision| decision.preference_score);
    let candidate_facts = crate::admission::CandidateFacts::new(
        crate::quality_profile::quality_tier_index(
            &profile.criteria,
            candidate
                .parsed_release_metadata
                .as_ref()
                .and_then(|parsed| parsed.quality.as_deref()),
        ),
        candidate_revision(candidate),
        candidate_score,
    )
    .with_language(candidate_language(candidate))
    .with_release_title(&candidate.title)
    .with_profile_policy(
        candidate
            .parsed_release_metadata
            .as_ref()
            .and_then(|parsed| parsed.release_group.as_deref()),
        &profile.criteria,
    );
    let delay_context = crate::delay_profile::DelayPolicyContext {
        user_invoked,
        candidate_score,
        preferred_protocol_same_tier_revision: admission
            .incumbents()
            .iter()
            .any(|incumbent| revision_upgrade_over(candidate_facts, incumbent)),
        // The profile's best tier only counts while the profile ranks by tier.
        preferred_protocol_highest_quality: profile.criteria.tier_cutoff_applies()
            && candidate_facts.tier_index == Some(0),
        oldest_overlapping_pending_published_at,
    };
    crate::delay_profile::grab_time_delay_decision_with_context(
        delay_profiles,
        &title.legacy_tag_bag(),
        &title.facet,
        &title.library_id,
        candidate.source_kind,
        candidate
            .published_at
            .as_deref()
            .and_then(crate::quality_profile::parse_published_at),
        &delay_context,
        now,
    )
}

/// Terminal extensions that mark a release as carrying subtitles and nothing
/// else. `mks` is Matroska's subtitle-only container; `sup` is a PGS bitmap
/// track. Wider than `scryer_domain::SUBTITLE_EXTENSIONS`, which classifies
/// files on disk rather than release names.
const SUBTITLES_ONLY_RELEASE_EXTENSIONS: &[&str] =
    &["mks", "srt", "ass", "ssa", "sub", "idx", "vtt", "sup"];

/// Only a terminal extension counts: `...mks.mkv` is a video release, and
/// "subs" or "ass" inside a release name is just a word.
fn release_title_is_subtitles_only(release_title: &str) -> bool {
    release_title
        .trim_end()
        .rsplit_once('.')
        .is_some_and(|(_, extension)| {
            SUBTITLES_ONLY_RELEASE_EXTENSIONS
                .iter()
                .any(|subtitle_extension| extension.eq_ignore_ascii_case(subtitle_extension))
        })
}

/// A movie title of its own, not a movie linked to a series. A linked movie
/// is legitimately released in episodic shapes (an `S00E01` special, a
/// "Show - Movie" name) under the series' own years, so neither movie refusal
/// applies to it.
fn subject_is_standalone_movie(subject: &ResolvedReleaseSearchSubject) -> bool {
    !crate::facet_definition(&subject.search_facet).has_episodes
        && !crate::facet_definition(&subject.owner_facet).has_episodes
        && !matches!(
            subject.submission_scope,
            SubmissionScope::SeriesMovie { .. }
        )
}

/// The two refusals only a standalone movie subject can earn: an episodic
/// release and a release from another year. Both are identity, not taste, so
/// they run ahead of every quality and availability gate in every lane.
pub(crate) fn movie_subject_refusal(
    candidate: &IndexerSearchResult,
    subject: &ResolvedReleaseSearchSubject,
    title_match: Option<&CandidateTitleMatch>,
) -> Option<ReleaseAutoDecisionCode> {
    if !subject_is_standalone_movie(subject) {
        return None;
    }
    if movie_year_contradicts_subject(candidate, &subject.title_evidence, title_match) {
        return Some(ReleaseAutoDecisionCode::TitleYearMismatch);
    }
    title_match?;
    if release_title_is_episodic(&candidate.title) {
        return Some(ReleaseAutoDecisionCode::EpisodicReleaseForMovie);
    }
    None
}

/// [`movie_subject_refusal`] for a lane that has not matched the title yet.
pub(crate) fn movie_subject_refusal_unmatched(
    candidate: &IndexerSearchResult,
    subject: &ResolvedReleaseSearchSubject,
) -> Option<ReleaseAutoDecisionCode> {
    if !subject_is_standalone_movie(subject) {
        return None;
    }
    let title_match = candidate_title_match(candidate, &subject.title_evidence);
    movie_subject_refusal(candidate, subject, title_match.as_ref())
}

/// A movie release names its year. One year either side is the same film
/// (a festival premiere, a regional date, a December release); further away
/// it is a different film that shares the name. The veto only fires when the
/// name itself matches once the year is set aside — anything else is an
/// ordinary title mismatch — and a matched alias that carries the release's
/// year always wins.
fn movie_year_contradicts_subject(
    candidate: &IndexerSearchResult,
    evidence: &CanonicalTitleEvidence,
    title_match: Option<&CandidateTitleMatch>,
) -> bool {
    let Some(expected_year) = evidence.year else {
        return false;
    };
    if title_match
        .and_then(|title_match| title_match.evidence_match.as_ref())
        .is_some_and(|evidence_match| evidence_match.year_corroborated)
    {
        return false;
    }
    let parsed_owned;
    let parsed = if let Some(parsed) = candidate.parsed_release_metadata.as_ref() {
        parsed
    } else {
        parsed_owned =
            crate::parse_release_metadata_for_target(&candidate.title, &evidence.parse_context);
        &parsed_owned
    };
    let Some(parsed_year) = parsed.year else {
        return false;
    };
    // An alias that carries this year already corroborated the match above;
    // a year alias that did not match is no evidence for another name.
    if (parsed_year - expected_year).abs() <= 1
        || evidence.episode_release_years.contains(&parsed_year)
    {
        return false;
    }
    if title_match.is_some() {
        return true;
    }
    let mut yearless = parsed.clone();
    yearless.year = None;
    let identity = &evidence.spelling_identity;
    let asserted_ids = strict_external_id_agreement(
        &candidate.response_attributes,
        identity.tvdb_id.as_deref(),
        identity.tmdb_id.as_deref(),
        identity.imdb_id.as_deref(),
        identity.anidb_id.as_deref(),
    );
    match_parsed_release_with_asserted_ids(&yearless, evidence, asserted_ids).is_some()
}

/// Read without the movie's context on purpose: a movie-faceted parse never
/// projects episode numbering, which is exactly what hides a pack that carries
/// the film's bare name. A single bare number (`Name - 01`, `Name 2`) is how
/// films are numbered too, so only a season, a pack marker, or more than one
/// episode number makes a release episodic.
pub(crate) fn release_title_is_episodic(release_title: &str) -> bool {
    let parsed = crate::parse_release_metadata(release_title);
    let Some(episode) = parsed.episode.as_ref() else {
        return false;
    };
    episode.season.is_some()
        || !episode.season_numbers.is_empty()
        || episode.full_season
        || episode.is_partial_season
        || episode.is_multi_season
        || episode.is_series_pack
        || episode.episode_numbers.len() > 1
        || episode.absolute_episode_numbers.len() > 1
}

/// Episode count at which a multi-episode release stops being a double
/// episode and becomes a pack.
const SINGLE_EPISODE_PACK_MIN_EPISODES: usize = 3;

/// A season, a multi-season or series pack, or a run of three or more
/// episodes. Resolved coverage is read first; a release the catalog could not
/// place falls back to its own parse, so a run longer than the catalog knows
/// is still a pack.
fn candidate_is_pack_for_single_episode(candidate: &IndexerSearchResult) -> bool {
    match &candidate.coverage_scope {
        Some(SubmissionScope::Collection { .. }) => return true,
        Some(SubmissionScope::EpisodeSet { episode_ids })
            if episode_ids.len() >= SINGLE_EPISODE_PACK_MIN_EPISODES =>
        {
            return true;
        }
        _ => {}
    }
    let Some(episode) = candidate
        .parsed_release_metadata
        .as_ref()
        .and_then(|parsed| parsed.episode.as_ref())
    else {
        return false;
    };
    episode.full_season
        || episode.is_partial_season
        || episode.is_multi_season
        || episode.is_series_pack
        || episode.season_numbers.len() > 1
        || episode.episode_numbers.len() >= SINGLE_EPISODE_PACK_MIN_EPISODES
        || episode.absolute_episode_numbers.len() >= SINGLE_EPISODE_PACK_MIN_EPISODES
}

/// The candidate's language standing, read off its scored decision like its
/// score is. Neutral when the result was never scored.
fn candidate_language(candidate: &IndexerSearchResult) -> crate::AudioLanguageRank {
    candidate
        .quality_profile_decision
        .as_ref()
        .map_or_default(|decision| decision.language)
}

#[cfg(test)]
pub(crate) fn evaluate_auto_candidate(
    candidate: &IndexerSearchResult,
    context: &AutoCandidateEvaluationContext<'_>,
) -> ReleaseAutoDecisionCode {
    evaluate_auto_candidate_with_step(candidate, context).0
}

/// [`evaluate_auto_candidate`], together with the step of the profile's
/// decision pipeline that settled the comparison with what the scope holds:
/// `None` when no comparison settled it (an unoccupied scope, or a refusal
/// before or beside the ladder).
pub(crate) fn evaluate_auto_candidate_with_step(
    candidate: &IndexerSearchResult,
    context: &AutoCandidateEvaluationContext<'_>,
) -> (ReleaseAutoDecisionCode, Option<crate::ReleaseDecidingStep>) {
    let mut decided_by = None;
    let code = evaluate_auto_candidate_recording(candidate, context, &mut decided_by);
    (code, decided_by)
}

fn evaluate_auto_candidate_recording(
    candidate: &IndexerSearchResult,
    context: &AutoCandidateEvaluationContext<'_>,
    decided_by: &mut Option<crate::ReleaseDecidingStep>,
) -> ReleaseAutoDecisionCode {
    // Ahead of every other gate: a subtitle-only release carries no video, so
    // nothing the rest of the ladder measures can make it grabbable.
    if release_title_is_subtitles_only(&candidate.title) {
        return ReleaseAutoDecisionCode::SubtitlesOnly;
    }

    // A title match identifies the show, not the contents of an unresolved pack.
    // Keep the ordinary unnamed-special fallback separate from pack claims.
    if candidate
        .parsed_release_metadata
        .as_ref()
        .is_some_and(|parsed| {
            parsed
                .parse_hints
                .iter()
                .any(|hint| hint == "identity:unresolved_pack_scope")
        })
    {
        return ReleaseAutoDecisionCode::NumberingPackUnresolved;
    }

    let parse_state = candidate_parse_state(candidate);
    let title_match = candidate_title_match(candidate, &context.subject.title_evidence);
    let matches_title = title_match.is_some();
    match parse_state {
        CandidateParseState::Ambiguous if !matches_title => {
            return ReleaseAutoDecisionCode::ParseAmbiguous;
        }
        CandidateParseState::Unparseable if !matches_title => {
            return ReleaseAutoDecisionCode::ParseUnparseable;
        }
        CandidateParseState::Ambiguous
        | CandidateParseState::Unparseable
        | CandidateParseState::Parsed => {}
    }

    if let Some(code) = movie_subject_refusal(candidate, context.subject, title_match.as_ref()) {
        return code;
    }

    let Some(title_match) = title_match else {
        return ReleaseAutoDecisionCode::TitleMismatch;
    };

    if candidate_numbering_contradicts_subject(candidate, context.subject) {
        return ReleaseAutoDecisionCode::EpisodeMismatch;
    }

    // Sonarr's `SingleEpisodeSearchMatchSpecification`: an automatic search
    // for one episode takes that episode, or a double episode that holds it,
    // never a season. The season and collection searches own packs and their
    // missing-episode threshold. An operator-started search and the feed are
    // not single-episode searches and are left alone. A profile whose pack
    // minimum is one missing episode asks for exactly the pack this refuses,
    // so the refusal stands only while the minimum is above one; the title,
    // numbering, monitoring, quality and upgrade checks still apply.
    if !context.thresholds.allows_pack_for_one_missing_episode()
        && !context.user_invoked
        && !context.is_rss_lane
        && matches!(
            context.subject.submission_scope,
            SubmissionScope::Episode { .. }
        )
        && candidate_is_pack_for_single_episode(candidate)
    {
        return ReleaseAutoDecisionCode::PackForSingleEpisode;
    }

    // Sonarr's `MonitoredEpisodeSpecification`. A multi-episode release that
    // reaches into an episode nobody is monitoring brings unwanted bytes with
    // the wanted ones, and there is no way to take half a file.
    //
    // `EpisodeSet` only. `SingleEpisode` coverage is already monitored-filtered
    // by target derivation and by the RSS lane. A `Collection` is exempt because
    // a season pack's scope *is* its monitored members; refusing a whole season
    // because one episode is unmonitored would reintroduce the partial-monitoring
    // trap. An operator-started search is exempt the way Sonarr's spec skips
    // the monitored check for user searches: the operator asking for a release
    // outranks the monitoring flags it happens to touch.
    if !context.user_invoked
        && !matches!(
            context.subject.submission_scope,
            SubmissionScope::Collection { .. }
        )
        && let Some(SubmissionScope::EpisodeSet { episode_ids }) = &candidate.coverage_scope
        && episode_ids
            .iter()
            .any(|episode_id| context.unmonitored_episode_ids.contains(episode_id))
    {
        return ReleaseAutoDecisionCode::EpisodeNotMonitored;
    }

    // The indexer filed this release under a category that contradicts the
    // subject. Checked before the ambiguity gate because it is the sharper
    // reason — an explicit contradiction rather than absent evidence — and it
    // is the only category protection torrent/magnet grabs and out-of-band
    // plugin NZB fetches get. The pre-submission gate sees only NZBs Scryer
    // itself downloads before submission.
    // Compare against the facet the subject was SEARCHED as, not the owning
    // title's facet: a series-movie subject is movie-faceted while its owner
    // is a series, and a correctly categorized Movies release must not read
    // as a contradiction.
    if crate::indexer_category::indexer_categories_contradict_facet(
        &candidate.response_attributes.categories,
        &context.subject.search_facet,
    ) {
        return ReleaseAutoDecisionCode::CategoryMismatch;
    }

    // Burned releases report as blocklisted BEFORE the ambiguity gate runs: a
    // release that already failed must never be re-parked for review.
    if crate::app_usecase_discovery::is_release_blocklisted(
        candidate.indexer_id.as_deref(),
        &candidate.title,
        candidate.info_hash(),
        context.db_blocklist,
    ) {
        return ReleaseAutoDecisionCode::DbBlocklisted;
    }

    // Swarm health, checked after the sharper vetoes above so a release that is
    // both mis-categorised and dead still reports the reason an operator can
    // act on. This is admission only: nothing is recorded, so the same release
    // becomes eligible again the moment the swarm recovers.
    if !candidate_meets_minimum_seeders(candidate, context.minimum_seeders) {
        return ReleaseAutoDecisionCode::MinimumSeeders;
    }

    let external_id_agreement = candidate_external_id_agreement(candidate, context.subject);
    if title_match
        .evidence_match
        .as_ref()
        .is_some_and(|evidence_match| evidence_match.requires_external_id)
        && external_id_agreement != Some(true)
    {
        return ReleaseAutoDecisionCode::AmbiguousIdentity;
    }

    // A bare release name is not identity evidence when the subject's canonical
    // title collides with another library title.
    if context
        .subject
        .title_evidence
        .ambiguity
        .requires_disambiguator()
        && !candidate_presents_identity_disambiguator(
            &context.subject.title_evidence,
            &title_match,
            external_id_agreement,
        )
    {
        return ReleaseAutoDecisionCode::AmbiguousIdentity;
    }

    if !context.user_invoked
        && context
            .subject
            .episode_search_not_before
            .is_some_and(|opens_at| *context.now < opens_at)
    {
        return ReleaseAutoDecisionCode::EpisodeAvailabilityBlocked;
    }

    let is_allowed = candidate
        .quality_profile_decision
        .as_ref()
        .map_or_default(|decision| decision.allowed);
    if !is_allowed {
        return ReleaseAutoDecisionCode::QualityBlocked;
    }

    let candidate_score = candidate
        .quality_profile_decision
        .as_ref()
        .map_or_default(|decision| decision.preference_score);
    // Built before the cutoff gate because that gate needs the candidate's tier
    // and revision, not just the scope's state.
    let candidate_facts = crate::admission::CandidateFacts::new(
        crate::quality_profile::quality_tier_index(
            &context.profile.criteria,
            candidate
                .parsed_release_metadata
                .as_ref()
                .and_then(|parsed| parsed.quality.as_deref()),
        ),
        candidate_revision(candidate),
        candidate_score,
    )
    .with_language(candidate_language(candidate))
    .with_release_title(&candidate.title)
    .with_profile_policy(
        candidate
            .parsed_release_metadata
            .as_ref()
            .and_then(|parsed| parsed.release_group.as_deref()),
        &context.profile.criteria,
    );

    if let Some(code) = cutoff_refusal(
        candidate_facts,
        context.admission,
        context.incumbent_at_cutoff,
        context.is_rss_lane,
        context.now,
    ) {
        return code;
    }

    // No hardcoded zero floor. Zero stopped meaning anything once quality tier
    // left the score: every listed tier used to contribute 3200/900/300, so a
    // release had to be genuinely bad to fall below zero, and now a perfectly
    // ordinary one can. The score is a relative, within-tier quantity — the only
    // absolute floor is the profile's own `min_score_to_grab`, applied by
    // `apply_min_score_gate` and carried here as a block, which is Sonarr's
    // opt-in `MinFormatScore` rather than a built-in rule.
    //
    // `NegativeScore` stays in the decision-code enum so historical rows still
    // decode.

    // A release another quality profile of this title holds is that
    // profile's download, not this one's. While it is in the client's queue
    // it is also active, and the hold is the more precise reason: this
    // profile stays wanted until a release of its own turns up.
    if let Some(rejection) =
        crate::admission::held_for_other_profile_rejection(context.admission, candidate_facts)
    {
        tracing::debug!(
            release = candidate.title.as_str(),
            reason = ?rejection.reason,
            "release held for another quality profile of the title"
        );
        return ReleaseAutoDecisionCode::HeldForOtherProfile;
    }

    if let Some(dl_snapshot) = context.dl_snapshot
        && dl_snapshot.is_active(&candidate.title)
    {
        return ReleaseAutoDecisionCode::AlreadyActive;
    }

    if candidate_matches_existing_media_file(candidate, context.existing_files, context.admission) {
        return ReleaseAutoDecisionCode::AlreadyActive;
    }

    if let Some(failed_routes) = context.failed_routes
        && let Some(route) = crate::acquisition_workflow::DownloadRouteKey::for_candidate(candidate)
        && failed_routes.contains(&route)
    {
        return ReleaseAutoDecisionCode::DownloadClientUnavailable;
    }

    // The same gate the import path runs, over the same incumbents. That shared
    // predicate is what stops Scryer queueing a download it would then refuse.
    // Grab additionally applies the persona's churn thresholds, so it is the
    // stricter of the two — safe, because anything it declines is never fetched.
    let policy = crate::admission::AdmissionPolicy {
        allow_upgrades: context.profile.criteria.allow_upgrades,
        min_delta: context.thresholds.same_tier_min_delta,
        // Sonarr reads `UpgradeAllowed ? CutoffFormatScore : MinFormatScore`
        // here; the `else` arm is unreachable in this ladder, because a
        // no-upgrade profile returns `UpgradesDisabled` before either gate
        // consults the cutoff. So this is just the cutoff.
        cutoff_score: context.profile.criteria.cutoff_score,
        manual_override: false,
        // The grab lanes, and only the grab lanes, treat in-flight submissions
        // as pseudo-incumbents.
        applies_to_queue: true,
        archival_tier_index: context.profile.criteria.archival_tier_index(),
    };
    let verdict = crate::admission::evaluate_admission(context.admission, candidate_facts, &policy);
    *decided_by = verdict.decided_by(context.admission, candidate_facts);
    if let Some(rejection) = verdict.rejection() {
        // The decision row records the *bar* the gate compared against; this
        // records which file set it. Two files can share a score, and an
        // operator asking "why did this not grab" needs the row, not the number.
        tracing::debug!(
            release = candidate.title.as_str(),
            reason = ?rejection.reason,
            incumbent_file_id = rejection.incumbent_file_id.as_str(),
            incumbent_file_path = rejection.incumbent_file_path.as_str(),
            "admission refused a grab candidate"
        );
        // One refusal reads as its own thing rather than as a generic upgrade
        // rejection: an operator can act on "something better is already
        // downloading", and cannot act on "upgrade policy said no".
        return match rejection.reason {
            crate::admission::AdmissionRejectionReason::QueuedEqualOrBetter { .. }
            | crate::admission::AdmissionRejectionReason::QueuedSameRelease { .. } => {
                ReleaseAutoDecisionCode::QueuedBetterOrEqual
            }
            crate::admission::AdmissionRejectionReason::QueuedItemBlocksUpgrade { .. } => {
                ReleaseAutoDecisionCode::QueuedItemBlocksUpgrade
            }
            crate::admission::AdmissionRejectionReason::HeldForOtherProfile { .. } => {
                ReleaseAutoDecisionCode::HeldForOtherProfile
            }
            _ => ReleaseAutoDecisionCode::UpgradeRejected,
        };
    }

    if let Some(delay_decision) = auto_candidate_delay_decision(candidate, context)
        && delay_decision.blocks_grab()
    {
        return match delay_decision.reason {
            crate::delay_profile::DelayDecisionReason::Eligible => {
                ReleaseAutoDecisionCode::Eligible
            }
            crate::delay_profile::DelayDecisionReason::PendingDelay => {
                ReleaseAutoDecisionCode::PendingDelay
            }
            crate::delay_profile::DelayDecisionReason::MinimumAge => {
                ReleaseAutoDecisionCode::MinimumAge
            }
            crate::delay_profile::DelayDecisionReason::ReleaseAgeUnknown => {
                ReleaseAutoDecisionCode::ReleaseAgeUnknown
            }
            crate::delay_profile::DelayDecisionReason::ProtocolDisabled => {
                ReleaseAutoDecisionCode::ProtocolDisabled
            }
        };
    }

    ReleaseAutoDecisionCode::Eligible
}

fn active_pending_release_delay_code(
    code: ReleaseAutoDecisionCode,
    user_invoked: bool,
    has_active_pending_overlap: bool,
) -> ReleaseAutoDecisionCode {
    if !user_invoked && has_active_pending_overlap && code == ReleaseAutoDecisionCode::Eligible {
        ReleaseAutoDecisionCode::PendingDelay
    } else {
        code
    }
}

fn preferred_scoped_external_id(ids: &[ScopedExternalId], source: &str) -> Option<String> {
    ids.iter()
        .find(|id| {
            id.source.eq_ignore_ascii_case(source)
                && id
                    .source_scope
                    .as_deref()
                    .is_some_and(|scope| scope.eq_ignore_ascii_case("R"))
                && !id.external_id.trim().is_empty()
        })
        .or_else(|| {
            ids.iter().find(|id| {
                id.source.eq_ignore_ascii_case(source) && !id.external_id.trim().is_empty()
            })
        })
        .map(|id| id.external_id.trim().to_string())
}

impl AppUseCase {
    /// An unavailable index cannot establish that a title is unambiguous.
    pub(crate) async fn title_identity_ambiguity(
        &self,
        title: &Title,
    ) -> AppResult<TitleIdentityAmbiguity> {
        self.monitored_title_matcher()
            .await?
            .evidence_ambiguity(title)
            .await
    }

    /// `title` with every name the persisted index holds for it, for building
    /// evidence. See [`MonitoredTitleMatcher::evidence_title`].
    ///
    /// [`MonitoredTitleMatcher::evidence_title`]: crate::import_title_resolution::MonitoredTitleMatcher::evidence_title
    pub(crate) async fn index_evidence_title(&self, title: &Title) -> AppResult<Title> {
        self.monitored_title_matcher()
            .await?
            .evidence_title(title)
            .await
    }

    fn release_search_category_for_facet(&self, facet: &MediaFacet) -> String {
        self.facet_registry
            .get(facet)
            .map(|handler| handler.search_category().to_string())
            .unwrap_or_else(|| crate::facet_definition(facet).search_category.to_string())
    }

    /// The AniDB id an episode search sends in place of the title-level one,
    /// shared by the automatic and interactive lanes so both ask for the same
    /// entry. In order: the episode's own scoped id, the id of the bridge cour
    /// the episode sits in, then the id scoped to the episode's season. A TVDB
    /// season spanning several cours has no season-scoped id, and the
    /// title-level id callers fall back to names the first cour only. The first
    /// two are read for anime only.
    ///
    /// `official` is the episode's TVDB (season, episode) when the caller has
    /// it without a catalog row; otherwise it is read off `episode`. `reads`,
    /// when supplied, answers repeated episode and collection lookups within
    /// one title walk.
    pub(crate) async fn local_scoped_anidb_id_for_episode(
        &self,
        title: &Title,
        episode: Option<&Episode>,
        official: Option<(u32, u32)>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> Option<String> {
        if crate::facet_definition(&title.facet).has_anime_entries {
            if let Some(episode) = episode
                && let Ok(episode_ids) = self.episode_external_ids(episode, reads).await
                && let Some(anidb_id) = preferred_scoped_external_id(&episode_ids, "anidb")
            {
                return Some(anidb_id);
            }

            let official = official.or_else(|| {
                let episode = episode?;
                let season = episode.season_number.as_deref()?.trim().parse().ok()?;
                let number = episode.episode_number.as_deref()?.trim().parse().ok()?;
                Some((season, number))
            });
            if let Some((season, number)) = official
                && let (Ok(season), Ok(number)) = (i32::try_from(season), i32::try_from(number))
                && let Ok(bridge) = match reads.filter(|reads| reads.covers(&title.id)) {
                    Some(reads) => reads.anime_numbering_bridge(self).await,
                    None => {
                        self.services
                            .catalog
                            .shows
                            .get_anime_numbering_bridge(&title.id)
                            .await
                    }
                }
                && let Some(anidb_id) =
                    community_cour_anidb_id(title, season, number, bridge.as_ref())
            {
                return Some(anidb_id);
            }
        }

        let collection_id = episode?.collection_id.as_deref()?;
        self.local_scoped_anidb_id_for_collection(collection_id, reads)
            .await
    }

    /// An episode's scoped external ids, from the walk's memo when it holds
    /// the episode's title and from the store otherwise.
    async fn episode_external_ids(
        &self,
        episode: &Episode,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<Vec<ScopedExternalId>> {
        match reads.filter(|reads| reads.covers(&episode.title_id)) {
            Some(reads) => reads.episode_external_ids(self, &episode.id).await,
            None => {
                self.services
                    .catalog
                    .shows
                    .list_episode_external_ids(&episode.id)
                    .await
            }
        }
    }

    async fn local_scoped_anidb_id_for_collection(
        &self,
        collection_id: &str,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> Option<String> {
        let collection_ids = match reads {
            Some(reads) => reads
                .collection_external_ids(self, collection_id)
                .await
                .unwrap_or_default(),
            None => std::sync::Arc::new(
                self.services
                    .catalog
                    .shows
                    .list_collection_external_ids(collection_id)
                    .await
                    .unwrap_or_default(),
            ),
        };
        preferred_scoped_external_id(&collection_ids, "anidb")
    }

    pub(crate) async fn release_search_title_for_wanted_item(
        &self,
        title: &Title,
        item: &AcquisitionScopeState,
        episode: Option<&Episode>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> Title {
        let search_title = if item.media_type == "series_movie" {
            if let Some(ref link_id) = item.series_movie_link_id
                && let Ok(Some(link)) = self
                    .services
                    .catalog
                    .shows
                    .get_series_movie_link_by_id(link_id)
                    .await
            {
                series_movie_search_title(title, &link)
            } else {
                title.clone()
            }
        } else {
            title.clone()
        };

        if item.media_type == "episode"
            && let Some(anidb_id) = self
                .local_scoped_anidb_id_for_episode(title, episode, None, reads)
                .await
        {
            let mut search_title = search_title;
            search_title.external_ids.retain(|id| {
                !matches!(
                    id.source.trim().to_ascii_lowercase().as_str(),
                    "anidb" | "anidb_id"
                )
            });
            search_title
                .external_ids
                .push(scryer_domain::ExternalId::new("anidb", anidb_id));
            return search_title;
        }

        search_title
    }

    async fn paused_acquisition_scopes(&self, title_id: &str) -> AppResult<Vec<SubmissionScope>> {
        Ok(self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states(crate::AcquisitionScopeStatesQuery {
                title_id: Some(title_id.to_string()),
                statuses: vec![crate::AcquisitionScopeStatus::Paused.as_str().to_string()],
                limit: i64::MAX,
                ..Default::default()
            })
            .await?
            .into_iter()
            .map(|row| {
                SubmissionScope::from_persisted(
                    title_id,
                    row.episode_id,
                    row.collection_id,
                    row.series_movie_link_id,
                    None,
                )
            })
            .collect())
    }

    pub(crate) async fn ensure_acquisition_scope_unpaused(
        &self,
        title_id: &str,
        scope: &SubmissionScope,
    ) -> AppResult<()> {
        let paused = self.paused_acquisition_scopes(title_id).await?;
        if paused.is_empty() {
            return Ok(());
        }
        let episodes = self
            .services
            .catalog
            .shows
            .list_episodes_for_title(title_id)
            .await?;
        if paused.iter().any(|paused_scope| {
            crate::catalog_workflow::submission_scopes_overlap(
                title_id,
                paused_scope,
                scope,
                &episodes,
            )
        }) {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::PausedContentCoveredRelease,
                "Acquisition is paused for content covered by this release. Resume it before searching.",
            ));
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) async fn evaluate_search_results_for_subject(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        results: Vec<IndexerSearchResult>,
        user_invoked: bool,
    ) -> AppResult<Vec<IndexerSearchResult>> {
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        self.evaluate_search_results_for_subject_with_reads(
            title,
            subject,
            results,
            user_invoked,
            &reads,
        )
        .await
    }

    /// [`Self::evaluate_search_results_for_subject`] reading the title's
    /// catalog and media files through the caller's per-operation memo. A title
    /// walk evaluates every due scope of one title; each scope used to re-read
    /// the whole episode list, the collections and the media files.
    pub(crate) async fn evaluate_search_results_for_subject_with_reads(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        results: Vec<IndexerSearchResult>,
        user_invoked: bool,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
    ) -> AppResult<Vec<IndexerSearchResult>> {
        self.evaluate_search_results_for_subject_with_missing_history(
            title,
            subject,
            results,
            user_invoked,
            reads,
            !user_invoked,
        )
        .await
    }

    pub(crate) async fn evaluate_search_results_for_subject_with_missing_history(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        mut results: Vec<IndexerSearchResult>,
        user_invoked: bool,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
        include_recent_missing: bool,
    ) -> AppResult<Vec<IndexerSearchResult>> {
        let fresh;
        let reads = if reads.covers(&title.id) {
            reads
        } else {
            fresh = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
            &fresh
        };
        // The subject's evidence was built from the subject's own names. The
        // spelling lane also has to see what each *release* is named, or the
        // collision guard has no competitor to find and a rival spelling
        // silently becomes a confident match. One fetch for every release
        // name in this batch that can reach that guard, at the same distance
        // and through the same port method the release-anchored paths use.
        let extended_subject = self.subject_with_release_anchors(subject, &results).await?;
        let subject = extended_subject.as_ref().unwrap_or(subject);
        // `DbBlocklisted` reads the per-title blocklist (the single, removable
        // exclusion source), never the failed-attempt history.
        let db_blocklist = self
            .load_title_release_blocklist_signatures(
                &title.id,
                crate::app_usecase_discovery::search_result_blocklist_keys(&results),
            )
            .await;

        let dl_snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(self).await;
        let existing_files = reads.primary_file_cutoffs(self).await.unwrap_or_default();
        let delay_profiles = self.load_delay_profiles().await;
        let now = Utc::now();
        let movie_availability = if crate::facet_definition(&title.facet).has_release_windows {
            let policies = self.movie_availability_policies().await?;
            Some(
                crate::acquisition::targets::movie_availability_decision_for_title(
                    title, &policies, &now,
                ),
            )
        } else {
            None
        };
        let cutoff_scope = self.cutoff_scope_for(&subject.submission_scope).await;
        let upgrade_context = match self
            .resolve_upgrade_context_for_scope_in_slot(
                title,
                Some(subject.category.as_str()),
                &existing_files,
                &cutoff_scope,
                &subject.profile_slot,
                Some(reads),
            )
            .await
        {
            Ok(context) => context,
            Err(error) => {
                tracing::warn!(
                    title_id = title.id.as_str(),
                    error = %error,
                    "auto evaluation: failed to resolve quality profile; leaving candidates unevaluated"
                );
                return Ok(results);
            }
        };

        // One catalog read per scope, shared by the unmonitored-episode refusal
        // and by the queued pseudo-incumbents' runtime-basis calculation.
        let (catalog_episodes, catalog_collections) =
            if !crate::facet_definition(&title.facet).has_episodes {
                (Arc::default(), Arc::default())
            } else {
                (
                    reads.episodes(self).await.unwrap_or_default(),
                    reads.collections(self).await.unwrap_or_default(),
                )
            };
        let unmonitored_episode_ids: HashSet<String> = catalog_episodes
            .iter()
            .filter(|episode| !episode.monitored)
            .map(|episode| episode.id.clone())
            .collect();

        let minimum_seeders = self.minimum_seeders_for_candidates(&results).await;
        // What is actually in the way, scored the way the import gate will score
        // it — not the ledger's recollection of a past grab.
        let scoring_context = self
            .resolve_canonical_scoring_context(title, &upgrade_context.profile)
            .await
            .for_profile_slot(subject.profile_slot.clone());
        let mut admission = self
            .admission_subject_for_scope_with_reads(
                title,
                &subject.submission_scope,
                &scoring_context,
                None,
                crate::quality::canonical_context::SubjectIntent::Grab,
                reads,
            )
            .await;
        // **What is already downloading counts too.** Sonarr's
        // `QueueSpecification` compares a queued release the same way it
        // compares a file on disk, and the convergence lane's old answer — a
        // scope-level "something is in flight, skip" — could not tell an
        // identical re-grab from a genuine upgrade over a slow download.
        //
        // An unobservable queue is the one case that still hard-skips, in the
        // lane; here it means the pseudo-incumbents would be built from a
        // snapshot that reports everything as active, so they are skipped.
        let membership = self
            .scope_membership_for_with_reads(title, &subject.submission_scope, reads)
            .await;
        let mut queued = Vec::new();
        let mut submissions = Vec::new();
        let mut tracked_states = HashMap::new();
        if !dl_snapshot.queue_listing_failed() {
            submissions = self
                .services
                .workflow
                .download_submissions
                .list_for_title(&title.id)
                .await
                .unwrap_or_default();
            if !submissions.is_empty() {
                let identities = submissions
                    .iter()
                    .map(crate::contracts::ClientJobLocator::from_submission)
                    .collect::<Vec<_>>();
                tracked_states = self
                    .services
                    .workflow
                    .download_submissions
                    .list_identity_tracked_states_for_client_items(&identities)
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|(identity, state)| {
                        scryer_domain::TrackedDownloadState::from_str_opt(&state)
                            .map(|state| (identity, state))
                    })
                    .collect();
                queued = self
                    .queued_releases_for_scope(
                        title,
                        &membership.view(),
                        &scoring_context,
                        &submissions,
                        &tracked_states,
                        &dl_snapshot,
                        &catalog_episodes,
                        &catalog_collections,
                    )
                    .await;
            }
        }
        // The ledger's recorded grab claims the scope even when the client
        // shows nothing for it this pass.
        let queued = self
            .queued_releases_with_grabbed_claims_with_reads(
                queued,
                title,
                &membership.view(),
                &scoring_context,
                crate::quality::canonical_context::ReleaseCoverageCatalog {
                    episodes: &catalog_episodes,
                    collections: &catalog_collections,
                },
                include_recent_missing,
                reads,
            )
            .await?;
        admission = admission.with_queued(queued);
        let has_active_pending_overlap = if user_invoked {
            false
        } else {
            let covered_wanted_item_ids = self
                .covered_wanted_item_ids_for_submission_scope(
                    &title.id,
                    &subject.submission_scope,
                    &subject.profile_slot,
                    "",
                )
                .await
                .unwrap_or_default()
                .into_iter()
                .collect::<HashSet<_>>();
            !covered_wanted_item_ids.is_empty()
                && self
                    .services
                    .workflow
                    .pending_releases
                    .list_active_pending_releases_for_title(&title.id, &[])
                    .await
                    .unwrap_or_default()
                    .iter()
                    .any(|release| {
                        matches!(
                            release.status,
                            crate::types::PendingReleaseStatus::Waiting
                                | crate::types::PendingReleaseStatus::Standby
                                | crate::types::PendingReleaseStatus::Processing
                        ) && covered_wanted_item_ids.contains(&release.wanted_item_id)
                            // A client-refused row holds nothing: only a
                            // fresh submission can find out whether the
                            // client is back, and that submission is the
                            // one a search job has to count if it is
                            // refused again.
                            && crate::acquisition::pending::pending_release_claims_scope(
                                release,
                            )
                    })
        };
        let evaluation_context = AutoCandidateEvaluationContext {
            title,
            subject,
            admission: &admission,
            profile: &upgrade_context.profile,
            thresholds: &upgrade_context.thresholds,
            incumbent_at_cutoff: incumbent_at_cutoff(
                upgrade_context.cutoff_reached,
                &admission,
                upgrade_context.profile.criteria.cutoff_score,
                &upgrade_context.profile.criteria.decision_pipeline,
            ),
            // Convergence and interactive both land here, and neither is a feed
            // pass: the old-file guard is Sonarr's RSS-only rule.
            is_rss_lane: false,
            user_invoked,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: Some(&dl_snapshot),
            db_blocklist: &db_blocklist,
            existing_files: &existing_files,
            delay_profiles: &delay_profiles,
            failed_routes: None,
            minimum_seeders: &minimum_seeders,
            unmonitored_episode_ids: &unmonitored_episode_ids,
        };

        // Preserve discovery results, but refuse automatic admission of a pack
        // or batch that includes a paused sibling outside the selected targets.
        let paused_scopes = self.paused_acquisition_scopes(&title.id).await;
        if let Err(error) = &paused_scopes {
            tracing::warn!(title_id = title.id, %error, "automatic admission could not read acquisition pauses");
        }
        for candidate in &mut results {
            if let Some(decision) = candidate.quality_profile_decision.as_mut() {
                decision.revision_preference = 0;
            }
            if paused_scopes.is_err() {
                annotate_auto_decision(
                    candidate,
                    ReleaseAutoDecisionCode::AcquisitionStateUnavailable,
                );
                continue;
            }
            let scope = candidate
                .coverage_scope
                .as_ref()
                .unwrap_or(&subject.submission_scope);
            let paused = match &paused_scopes {
                Ok(scopes) => scopes.iter().any(|paused_scope| {
                    crate::catalog_workflow::submission_scopes_overlap(
                        &title.id,
                        paused_scope,
                        scope,
                        &catalog_episodes,
                    )
                }),
                Err(_) => unreachable!("failed state read was handled above"),
            };
            if paused {
                annotate_auto_decision(candidate, ReleaseAutoDecisionCode::AcquisitionPaused);
                continue;
            }
            // A pack may cover more files than the episode that initiated the search.
            // Rank and admit against the complete replacement scope.
            let candidate_admission = if scope == &subject.submission_scope {
                admission.clone()
            } else {
                let membership = self
                    .scope_membership_for_with_reads(title, scope, reads)
                    .await;
                let queued = self
                    .queued_releases_for_scope(
                        title,
                        &membership.view(),
                        &scoring_context,
                        &submissions,
                        &tracked_states,
                        &dl_snapshot,
                        &catalog_episodes,
                        &catalog_collections,
                    )
                    .await;
                let queued = self
                    .queued_releases_with_grabbed_claims_with_reads(
                        queued,
                        title,
                        &membership.view(),
                        &scoring_context,
                        crate::quality::canonical_context::ReleaseCoverageCatalog {
                            episodes: &catalog_episodes,
                            collections: &catalog_collections,
                        },
                        include_recent_missing,
                        reads,
                    )
                    .await?;
                self.admission_subject_for_scope_with_reads(
                    title,
                    scope,
                    &scoring_context,
                    None,
                    crate::quality::canonical_context::SubjectIntent::Grab,
                    reads,
                )
                .await
                .with_queued(queued)
            };
            let candidate_context = AutoCandidateEvaluationContext {
                admission: &candidate_admission,
                ..evaluation_context
            };
            if candidate.auto_decision_code.as_deref().is_some_and(|code| {
                code == ReleaseAutoDecisionCode::PackBelowMissingThreshold.as_str()
                    || code == ReleaseAutoDecisionCode::AnimeNumberingAmbiguous.as_str()
            }) {
                crate::quality::grab_scoring::attach(
                    candidate,
                    candidate_context.admission,
                    "manual_override",
                    now,
                );
                continue;
            }
            if let Some(decision) = candidate.quality_profile_decision.as_mut() {
                let parsed = candidate.parsed_release_metadata.as_deref();
                let facts = crate::admission::CandidateFacts::new(
                    decision.tier_index,
                    parsed.map_or_default(crate::acquisition::scoring::revision_rank),
                    decision.preference_score,
                )
                .with_profile_policy(
                    parsed.and_then(|parsed| parsed.release_group.as_deref()),
                    &evaluation_context.profile.criteria,
                );
                decision.revision_preference =
                    crate::admission::revision_preference(facts, candidate_context.admission);
            }
            let (auto_code, decided_by) =
                evaluate_auto_candidate_with_step(candidate, &candidate_context);
            if let Some(decision) = candidate.quality_profile_decision.as_mut() {
                decision.decided_by = decided_by;
            }
            let evaluated_code = active_pending_release_delay_code(
                auto_code,
                user_invoked,
                has_active_pending_overlap,
            );
            let code =
                evaluated_code.with_movie_availability(movie_availability.as_ref().is_some_and(
                    |decision| decision.status != crate::types::MovieAvailabilityStatus::Available,
                ));
            annotate_external_id_diagnostics(candidate, evaluation_context.subject);
            crate::quality::grab_scoring::attach(
                candidate,
                candidate_context.admission,
                code.as_str(),
                now,
            );
            annotate_auto_decision(candidate, code);
            if code == ReleaseAutoDecisionCode::MovieAvailabilityBlocked
                && let Some(decision) = &movie_availability
            {
                candidate.auto_decision_summary = Some(match &decision.effective_date {
                    Some(date) => format!("{}: {} ({date})", code.summary(), decision.reason),
                    None => format!("{}: {}", code.summary(), decision.reason),
                });
            }
        }

        results.sort_by(crate::catalog::release_search::compare_release_search_results);
        results.truncate(200);
        Ok(results)
    }

    /// The subject again, with the candidates' release names folded into its
    /// spelling evidence — only those that can reach the subject's collision
    /// check, in the subject's facet. The index is selective afterwards: a
    /// collision check for a name this skipped is refused.
    ///
    /// `None` when there is nothing to add — no evidence index, or no result
    /// carries a name — and the caller then keeps the subject as it stands.
    async fn subject_with_release_anchors(
        &self,
        subject: &ResolvedReleaseSearchSubject,
        results: &[IndexerSearchResult],
    ) -> AppResult<Option<ResolvedReleaseSearchSubject>> {
        let Some(existing) = subject.title_evidence.ambiguity.spelling_index.as_ref() else {
            return Ok(None);
        };
        let anchors = crate::title_matching::relaxed::release_batch_anchors(
            results.iter().map(|candidate| candidate.title.as_str()),
        );
        if anchors.is_empty() {
            return Ok(None);
        }

        let matcher = self.monitored_title_matcher().await?;
        let mut index = existing.as_ref().clone();
        matcher
            .extend_spelling_candidates_for_collisions(
                &mut index,
                &anchors,
                &subject.title_evidence.spelling_identity,
            )
            .await?;

        let mut subject = subject.clone();
        subject.title_evidence.ambiguity.spelling_index = Some(Arc::new(index));
        Ok(Some(subject))
    }

    pub(crate) async fn resolve_release_search_subject_for_title(
        &self,
        title: &Title,
    ) -> AppResult<ResolvedReleaseSearchSubject> {
        let imdb_id = imdb_id_from_title(title);
        let tvdb_id = tvdb_id_from_external_ids(&title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let tmdb_id = tmdb_id_from_external_ids(&title.external_ids);
        let anidb_id = anidb_id_from_external_ids(&title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let category = self.release_search_category_for_facet(&title.facet);
        let query = if !crate::facet_definition(&title.facet).has_episodes {
            movie_text_search_query(&title.name, title.year)
        } else {
            title.name.trim().to_string()
        };
        if !Self::has_release_search_input(
            &title.facet,
            &query,
            imdb_id.as_deref(),
            tmdb_id.as_deref(),
            tvdb_id.as_deref(),
            anidb_id.as_deref(),
        ) {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::TitleNoNameExternalIds,
                "title has no name or external IDs",
            ));
        }

        // Results come back under any name the index holds for the title, a
        // cour name included, so the evidence is built from the index's names.
        let evidence_title = self.index_evidence_title(title).await?;

        Ok(ResolvedReleaseSearchSubject {
            title_id: title.id.clone(),
            title_quality_profile_id: title.options.quality_profile_id.clone(),
            title_evidence: canonical_title_evidence(&evidence_title)
                .with_ambiguity(self.title_identity_ambiguity(&evidence_title).await?),
            queries: vec![query],
            imdb_id,
            tmdb_id,
            tvdb_id,
            anidb_id,
            mal_id: mal_id_from_external_ids(&title.external_ids),
            category: category.clone(),
            owner_facet: title.facet.clone(),
            search_facet: title.facet.clone(),
            id_search_facet: None,
            newznab_categories: Vec::new(),
            runtime_minutes: title.runtime_minutes,
            season: None,
            episode: None,
            numbering_context: crate::IndexerSearchNumberingContext::default(),
            absolute_episode: None,
            subject_kind: ReleaseSearchSubjectKind::Title,
            submission_scope: SubmissionScope::Title,
            episode_search_not_before: None,
            pre_release: crate::facet_definition(&title.facet).has_release_windows
                && movie_is_pre_release(
                    title.first_aired.as_deref(),
                    title.digital_release_date.as_deref(),
                    &Utc::now(),
                ),
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
    }

    fn has_release_search_input(
        facet: &MediaFacet,
        query: &str,
        imdb_id: Option<&str>,
        tmdb_id: Option<&str>,
        tvdb_id: Option<&str>,
        anidb_id: Option<&str>,
    ) -> bool {
        !query.is_empty()
            || imdb_id.is_some()
            || tvdb_id.is_some()
            || anidb_id.is_some()
            // TMDB identifies movies, but does not make a series searchable.
            || (crate::facet_definition(facet).primary_id_source == crate::PrimaryIdSource::Tmdb
                && tmdb_id.is_some())
    }

    pub(crate) async fn resolve_release_search_subject_for_episode(
        &self,
        title: &Title,
        season: &str,
        episode: &str,
    ) -> AppResult<ResolvedReleaseSearchSubject> {
        let season = season.trim();
        let episode = episode.trim();
        if season.is_empty() || episode.is_empty() {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::SeasonEpisodeRequired,
                "season and episode are required",
            ));
        }

        let season_digits: String = season
            .chars()
            .filter(|value| value.is_ascii_digit())
            .collect();
        let episode_digits: String = episode
            .chars()
            .filter(|value| value.is_ascii_digit())
            .collect();
        if season_digits.is_empty() || episode_digits.is_empty() {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::SeasonEpisodeInvalid,
                "season and episode must include numeric values",
            ));
        }

        let season_num = season_digits.parse::<u32>().map_err(|_| {
            AppError::validation_refused(
                crate::AcquisitionReason::SeasonValueInvalid,
                "invalid season value",
            )
        })?;
        let episode_num = episode_digits.parse::<u32>().map_err(|_| {
            AppError::validation_refused(
                crate::AcquisitionReason::EpisodeValueInvalid,
                "invalid episode value",
            )
        })?;

        let episode_record = self
            .services
            .catalog
            .shows
            .find_episode_by_title_and_numbers(&title.id, &season_digits, &episode_digits)
            .await?;

        let imdb_id = imdb_id_from_title(title);
        let tvdb_id = tvdb_id_from_external_ids(&title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let title_anidb_id = anidb_id_from_external_ids(&title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let anidb_id = self
            .local_scoped_anidb_id_for_episode(
                title,
                episode_record.as_ref(),
                Some((season_num, episode_num)),
                None,
            )
            .await
            .or(title_anidb_id);

        // Every absolute number this search carries is on the title's one
        // absolute scale; see `AbsoluteScale`.
        let absolute_scale = self
            .release_search_absolute_scale(title, episode_record.as_ref(), None)
            .await?;
        let absolute_episode = episode_record
            .as_ref()
            .and_then(|episode| absolute_scale.episode_absolute(episode));

        let category = self.release_search_category_for_facet(&title.facet);

        let mut queries = vec![format!(
            "{} S{:0>2}E{:0>2}",
            title.name.trim(),
            season_num,
            episode_num
        )];
        queries.push(format!("{} S{:0>2}", title.name.trim(), season_num));
        if crate::facet_definition(&title.facet).uses_absolute_numbering {
            if let Some(absolute) = absolute_episode {
                queries.insert(0, format!("{} {:0>3}", title.name.trim(), absolute));
            }
            queries.push(title.name.trim().to_string());
        }

        // An interactive search asks for the same release names the automatic
        // lane does. Release groups number many titles by an order the catalog
        // does not follow — anime per cour, ordinary series by a TVDB alternate
        // order — so without these forms a manual search never mentions the
        // season and episode numbers the groups actually post under, and the
        // results it does return are whatever the bare title matched.
        let anime_numbering_bridge = self
            .services
            .catalog
            .shows
            .get_anime_numbering_bridge(&title.id)
            .await
            .unwrap_or_default();
        let catalog_episodes = self
            .community_numbering_catalog_episodes(title, anime_numbering_bridge.as_ref(), None)
            .await;
        queries.extend(community_numbering_queries(
            title,
            episode_record.as_ref(),
            season_num as i32,
            episode_num as i32,
            anime_numbering_bridge.as_ref(),
            absolute_scale,
            catalog_episodes.as_deref().map(Vec::as_slice),
        ));
        let numbering_context = community_numbering_context(
            title,
            season_num as i32,
            episode_num as i32,
            anime_numbering_bridge.as_ref(),
            catalog_episodes.as_deref().map(Vec::as_slice),
        );
        let mut seen = HashSet::new();
        queries.retain(|query| !query.trim().is_empty() && seen.insert(query.to_ascii_lowercase()));

        // The same cour names the queries are built from are names the results
        // come back under, so the evidence has to carry them too.
        let evidence_title = title_with_bridge_cour_titles(title, anime_numbering_bridge.as_ref());

        Ok(ResolvedReleaseSearchSubject {
            title_id: title.id.clone(),
            title_quality_profile_id: title.options.quality_profile_id.clone(),
            title_evidence: canonical_title_evidence_for_episode(
                &evidence_title,
                episode_record.as_ref(),
            )
            .with_ambiguity(self.title_identity_ambiguity(title).await?),
            queries,
            imdb_id,
            tmdb_id: tmdb_id_from_external_ids(&title.external_ids),
            tvdb_id,
            anidb_id,
            mal_id: mal_id_from_external_ids(&title.external_ids),
            category: category.clone(),
            owner_facet: title.facet.clone(),
            search_facet: title.facet.clone(),
            id_search_facet: None,
            newznab_categories: Vec::new(),
            runtime_minutes: episode_record
                .as_ref()
                .and_then(|episode| episode.duration_seconds)
                .map(|seconds| (seconds / 60) as i32)
                .or(title.runtime_minutes),
            season: Some(season_num),
            episode: Some(episode_num),
            numbering_context,
            absolute_episode,
            subject_kind: ReleaseSearchSubjectKind::Episode,
            submission_scope: episode_record
                .as_ref()
                .map(|episode| SubmissionScope::Episode {
                    episode_id: episode.id.clone(),
                })
                .unwrap_or(SubmissionScope::Title),
            pre_release: episode_is_pre_release(
                episode_record
                    .as_ref()
                    .and_then(|episode| episode.air_date.as_deref()),
                &Utc::now(),
            ),
            episode_search_not_before: crate::acquisition_policy::episode_search_not_before(
                episode_record
                    .as_ref()
                    .and_then(|episode| episode.air_date.as_deref()),
            ),
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
    }

    pub(crate) async fn resolve_release_search_subject_for_season_pack(
        &self,
        title: &Title,
        item: &AcquisitionScopeState,
        episode: Option<&Episode>,
        season_num: u32,
        runtime_minutes: Option<i32>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<PendingReleaseSearchSubject> {
        let mut pending = self
            .season_pack_search_subject(
                title,
                episode.and_then(|episode| episode.collection_id.as_deref()),
                collection_download_submission_scope_for_wanted_item(item, episode),
                season_num,
                runtime_minutes,
                reads,
            )
            .await?;
        // The pack is searched for the wanted item's own quality profile.
        pending.subject.profile_slot = item.profile_slot.clone();
        Ok(pending)
    }

    /// An operator's search for a whole season: the same season-pack subject
    /// the automatic walk searches, anchored on the title's collection for
    /// that season instead of a wanted item.
    pub(crate) async fn resolve_release_search_subject_for_season(
        &self,
        title: &Title,
        season: &str,
    ) -> AppResult<ResolvedReleaseSearchSubject> {
        let season_num = whole_season_number(season)?;

        let collections = self
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await?;
        let collection_id =
            crate::acquisition::coverage::collection_id_for_season(&collections, season_num);
        let season_episode_count = match collection_id.as_deref() {
            Some(collection_id) => self
                .services
                .catalog
                .shows
                .list_episodes_for_collection(collection_id)
                .await?
                .len(),
            None => 0,
        };
        let runtime_minutes = season_pack_runtime_minutes(title, season_episode_count);
        let submission_scope = collection_id
            .clone()
            .map(|collection_id| SubmissionScope::Collection { collection_id })
            .unwrap_or(SubmissionScope::Title);

        self.season_pack_search_subject(
            title,
            collection_id.as_deref(),
            submission_scope,
            season_num,
            runtime_minutes,
            None,
        )
        .await?
        .resolve(self)
        .await
    }

    async fn season_pack_search_subject(
        &self,
        title: &Title,
        collection_id: Option<&str>,
        submission_scope: SubmissionScope,
        season_num: u32,
        runtime_minutes: Option<i32>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<PendingReleaseSearchSubject> {
        let imdb_id = imdb_id_from_title(title);
        let tvdb_id = tvdb_id_from_external_ids(&title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let anidb_id = anidb_id_from_external_ids(&title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let collection_anidb_id = match collection_id {
            Some(collection_id) => {
                self.local_scoped_anidb_id_for_collection(collection_id, reads)
                    .await
            }
            None => None,
        };
        let anidb_id = collection_anidb_id.or(anidb_id);
        let category = self.release_search_category_for_facet(&title.facet);
        let mut queries = vec![format!("{} S{:0>2}", title.name.trim(), season_num)];
        queries.retain(|query| !query.trim().is_empty());
        if queries.is_empty() && (imdb_id.is_some() || tvdb_id.is_some() || anidb_id.is_some()) {
            queries.push(String::new());
        }
        if queries.is_empty() {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::SeasonPackSearchSubjectNoSearchableTitleExternalIds,
                "season pack search subject has no searchable title or external IDs",
            ));
        }

        Ok(PendingReleaseSearchSubject {
            subject: ResolvedReleaseSearchSubject {
                title_id: title.id.clone(),
                title_quality_profile_id: title.options.quality_profile_id.clone(),
                // Replaced by `PendingReleaseSearchSubject::resolve` with evidence
                // from the index's names.
                title_evidence: canonical_title_evidence(title),
                queries,
                imdb_id,
                tmdb_id: tmdb_id_from_external_ids(&title.external_ids),
                tvdb_id,
                anidb_id,
                mal_id: mal_id_from_external_ids(&title.external_ids),
                category: category.clone(),
                owner_facet: title.facet.clone(),
                search_facet: title.facet.clone(),
                id_search_facet: None,
                newznab_categories: Vec::new(),
                runtime_minutes,
                season: Some(season_num),
                episode: None,
                numbering_context: crate::IndexerSearchNumberingContext::default(),
                absolute_episode: None,
                subject_kind: ReleaseSearchSubjectKind::Season,
                submission_scope,
                episode_search_not_before: None,
                pre_release: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
            },
            // Results come back under any name the index holds for the title,
            // a cour name included, so the evidence is built from the index's
            // names.
            evidence: PendingTitleEvidence::IndexNames(title.clone()),
        })
    }

    pub(crate) async fn resolve_release_search_subject_for_series_movie(
        &self,
        title: &Title,
        link: &scryer_domain::SeriesMovieLink,
    ) -> AppResult<(Title, ResolvedReleaseSearchSubject)> {
        let search_title = series_movie_search_title(title, link);
        if search_title.name.trim().is_empty() {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::SeriesMovieSearchSubjectNoSearchableTitle,
                "series movie search subject has no searchable title",
            ));
        }

        let imdb_id = search_title
            .imdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_imdb_id);
        let tvdb_id = tvdb_id_from_external_ids(&search_title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let anidb_id = anidb_id_from_external_ids(&search_title.external_ids)
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id);
        let query_result = build_movie_search_queries(
            &search_title,
            "series_movie",
            self.release_search_category_for_facet(&search_title.facet),
        );
        let mut queries = query_result.queries;
        if queries.is_empty() && imdb_id.is_some() {
            queries.push(String::new());
        }
        let category = self.release_search_category_for_facet(&search_title.facet);

        Ok((
            search_title.clone(),
            ResolvedReleaseSearchSubject {
                title_id: title.id.clone(),
                title_quality_profile_id: title.options.quality_profile_id.clone(),
                title_evidence: canonical_title_evidence(&search_title)
                    .with_ambiguity(self.title_identity_ambiguity(&search_title).await?),
                queries,
                imdb_id,
                tmdb_id: tmdb_id_from_external_ids(&search_title.external_ids),
                tvdb_id,
                anidb_id,
                mal_id: mal_id_from_external_ids(&search_title.external_ids),
                category,
                owner_facet: title.facet.clone(),
                search_facet: search_title.facet.clone(),
                id_search_facet: Some(MediaFacet::Movie),
                newznab_categories: series_movie_newznab_categories(&title.facet),
                runtime_minutes: search_title.runtime_minutes,
                season: None,
                episode: None,
                numbering_context: crate::IndexerSearchNumberingContext::default(),
                absolute_episode: None,
                subject_kind: ReleaseSearchSubjectKind::Title,
                submission_scope: SubmissionScope::SeriesMovie {
                    series_movie_link_id: link.id.clone(),
                },
                episode_search_not_before: None,
                pre_release: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
            },
        ))
    }

    pub(crate) async fn resolve_release_search_subject_for_wanted_item(
        &self,
        owner_title: &Title,
        search_title: &Title,
        item: &AcquisitionScopeState,
        episode: Option<&Episode>,
    ) -> AppResult<ResolvedReleaseSearchSubject> {
        self.resolve_release_search_subject_for_wanted_item_with_reads(
            owner_title,
            search_title,
            item,
            episode,
            None,
        )
        .await
    }

    pub(crate) async fn resolve_release_search_subject_for_wanted_item_with_reads(
        &self,
        owner_title: &Title,
        search_title: &Title,
        item: &AcquisitionScopeState,
        episode: Option<&Episode>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<ResolvedReleaseSearchSubject> {
        self.resolve_pending_release_search_subject_for_wanted_item(
            owner_title,
            search_title,
            item,
            episode,
            reads,
        )
        .await?
        .resolve(self)
        .await
    }

    /// [`Self::resolve_release_search_subject_for_wanted_item`] with the title
    /// evidence's identity ambiguity left for
    /// [`PendingReleaseSearchSubject::resolve`]. `reads`, when supplied, is
    /// the title walk's catalog memo.
    pub(crate) async fn resolve_pending_release_search_subject_for_wanted_item(
        &self,
        owner_title: &Title,
        search_title: &Title,
        item: &AcquisitionScopeState,
        episode: Option<&Episode>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<PendingReleaseSearchSubject> {
        // Anime whose community numbering differs from TVDB's needs the extra
        // community-numbered query forms; every other title reads `None` here
        // and searches exactly as before.
        let anime_numbering_bridge = match reads.filter(|reads| reads.covers(&search_title.id)) {
            Some(reads) => reads.anime_numbering_bridge(self).await,
            None => {
                self.services
                    .catalog
                    .shows
                    .get_anime_numbering_bridge(&search_title.id)
                    .await
            }
        }
        .unwrap_or_default();
        // Every absolute number this subject carries is on the title's one
        // absolute scale; see `AbsoluteScale`. A failed read fails this item
        // rather than guessing the raw scale: a contiguous title searched on
        // raw numbers vetoes its own correct absolute-numbered releases.
        let absolute_scale = self
            .release_search_absolute_scale(search_title, episode, reads)
            .await?;
        let catalog_episodes = self
            .community_numbering_catalog_episodes(
                search_title,
                anime_numbering_bridge.as_ref(),
                reads,
            )
            .await;
        let query_result = build_search_queries(
            search_title,
            item,
            episode,
            &self.facet_registry,
            anime_numbering_bridge.as_ref(),
            absolute_scale,
            catalog_episodes.as_deref().map(Vec::as_slice),
        );
        let owner_facet = if item.media_type == "series_movie" {
            owner_title.facet.clone()
        } else {
            owner_facet_for_wanted_item(owner_title, item)
        };
        let absolute_episode = episode.and_then(|episode| absolute_scale.episode_absolute(episode));
        // Release groups name a posting after the cour, and the cour's name is
        // in the bridge rather than the catalog's aliases. The evidence has to
        // carry it or the walk proves nothing against its own results.
        let evidence_title =
            title_with_bridge_cour_titles(search_title, anime_numbering_bridge.as_ref());

        Ok(PendingReleaseSearchSubject {
            subject: ResolvedReleaseSearchSubject {
                title_id: owner_title.id.clone(),
                title_quality_profile_id: owner_title.options.quality_profile_id.clone(),
                title_evidence: canonical_title_evidence_for_episode(&evidence_title, episode),
                queries: query_result.queries,
                imdb_id: query_result.imdb_id,
                tmdb_id: query_result.tmdb_id,
                tvdb_id: query_result.tvdb_id,
                anidb_id: query_result.anidb_id,
                mal_id: query_result.mal_id,
                category: query_result.category.clone(),
                owner_facet: owner_facet.clone(),
                search_facet: search_title.facet.clone(),
                id_search_facet: (item.media_type == "series_movie").then_some(MediaFacet::Movie),
                newznab_categories: if item.media_type == "series_movie" {
                    series_movie_newznab_categories(&owner_facet)
                } else {
                    Vec::new()
                },
                runtime_minutes: episode
                    .and_then(|episode| episode.duration_seconds)
                    .map(|seconds| (seconds / 60) as i32)
                    .or(search_title.runtime_minutes),
                season: query_result.season,
                episode: query_result.episode,
                numbering_context: query_result.numbering_context,
                absolute_episode,
                subject_kind: match item.media_type.as_str() {
                    "episode" => ReleaseSearchSubjectKind::Episode,
                    _ => ReleaseSearchSubjectKind::Title,
                },
                submission_scope: direct_download_submission_scope_for_wanted_item(item, episode),
                episode_search_not_before: if item.media_type == "episode" {
                    crate::acquisition_policy::episode_search_not_before(
                        episode.and_then(|episode| episode.air_date.as_deref()),
                    )
                } else {
                    None
                },
                pre_release: match item.media_type.as_str() {
                    "episode" => episode_is_pre_release(
                        episode.and_then(|episode| episode.air_date.as_deref()),
                        &Utc::now(),
                    ),
                    "movie" => movie_is_pre_release(
                        search_title.first_aired.as_deref(),
                        search_title.digital_release_date.as_deref(),
                        &Utc::now(),
                    ),
                    _ => false,
                },
                profile_slot: item.profile_slot.clone(),
            },
            evidence: PendingTitleEvidence::Ambiguity(search_title.clone()),
        })
    }

    /// The absolute scale a search subject's numbers are read on, the same
    /// rule as [`AbsoluteScale::for_catalog`](scryer_domain::AbsoluteScale::for_catalog).
    /// The catalog is only asked when the answer is not already known; see
    /// [`absolute_scale_known_without_lookup`].
    /// A title walk already holds the title's episodes, so it reads the scale
    /// off them rather than asking the catalog again.
    /// The title's catalog episodes for the community-numbering collision
    /// check, read only when the title has a bridge to translate through.
    ///
    /// `None` without a bridge, and when the read fails: the bridge's own
    /// ranges still stand in as the oracle of real episodes, so a failed read
    /// narrows the check rather than failing the search.
    async fn community_numbering_catalog_episodes(
        &self,
        title: &Title,
        bridge: Option<&scryer_domain::AnimeNumberingBridge>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> Option<std::sync::Arc<Vec<Episode>>> {
        if bridge.is_none_or(scryer_domain::AnimeNumberingBridge::is_empty) {
            return None;
        }
        let episodes = match reads.filter(|reads| reads.covers(&title.id)) {
            Some(reads) => reads.episodes(self).await,
            None => self
                .services
                .catalog
                .shows
                .list_episodes_for_title(&title.id)
                .await
                .map(std::sync::Arc::new),
        };
        match episodes {
            Ok(episodes) => Some(episodes),
            Err(error) => {
                tracing::debug!(
                    title_id = %title.id,
                    error = %error,
                    "community numbering: catalog episodes unavailable; checking against the bridge only"
                );
                None
            }
        }
    }

    async fn release_search_absolute_scale(
        &self,
        title: &Title,
        episode: Option<&Episode>,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<scryer_domain::AbsoluteScale> {
        if let Some(scale) = absolute_scale_known_without_lookup(title, episode) {
            return Ok(scale);
        }
        match reads.filter(|reads| reads.covers(&title.id)) {
            Some(reads) => Ok(scryer_domain::AbsoluteScale::for_catalog(
                reads.episodes(self).await?.iter(),
            )),
            None => {
                self.services
                    .catalog
                    .shows
                    .absolute_scale_for_title(&title.id)
                    .await
            }
        }
    }
}

/// The search absolute scale when it needs no catalog read.
///
/// A searched episode that carries a contiguous number settles it: one such
/// episode puts the whole title on the contiguous scale. Otherwise only anime
/// is worth the read — absolute-numbered releases and the absolute query forms
/// are an anime convention, so every other title keeps the raw scale it always
/// searched on, without a query per wanted item.
fn absolute_scale_known_without_lookup(
    title: &Title,
    episode: Option<&Episode>,
) -> Option<scryer_domain::AbsoluteScale> {
    let contiguous = scryer_domain::AbsoluteScale::Contiguous;
    if episode
        .and_then(|episode| contiguous.episode_absolute(episode))
        .is_some_and(|number| number > 0)
    {
        return Some(contiguous);
    }
    (!crate::facet_definition(&title.facet).uses_absolute_numbering)
        .then_some(scryer_domain::AbsoluteScale::Raw)
}

/// The season number of an operator's whole-season search. Only a plain
/// unsigned integer is accepted: a label such as "-1" or "2x5" names no season,
/// and reading its digits alone would silently search a different one.
fn whole_season_number(season: &str) -> AppResult<u32> {
    let season = season.trim();
    if season.is_empty() || !season.chars().all(|value| value.is_ascii_digit()) {
        return Err(AppError::validation_refused(
            crate::AcquisitionReason::SeasonInvalid,
            "season must be a whole number",
        ));
    }
    season.parse::<u32>().map_err(|_| {
        AppError::validation_refused(
            crate::AcquisitionReason::SeasonValueInvalid,
            "invalid season value",
        )
    })
}

/// Expected runtime of a whole-season pack, the basis its size is scored on:
/// the title's episode length times the season's episode count. A season with
/// no known episodes falls back to the title's own runtime.
pub(crate) fn season_pack_runtime_minutes(
    title: &Title,
    season_episode_count: usize,
) -> Option<i32> {
    if season_episode_count == 0 {
        return title.runtime_minutes;
    }
    let episode_count = i32::try_from(season_episode_count).unwrap_or(i32::MAX);
    Some(
        title
            .runtime_minutes
            .unwrap_or(24)
            .saturating_mul(episode_count),
    )
}

/// A search subject whose title-match evidence is not finished.
///
/// Everything the convergence gate reads (ids, facets, submission scope, tags)
/// is resolved. The rest of the evidence (the title's persisted index names,
/// the other titles sharing its lookup keys, its spelling candidates) costs
/// several catalog reads and only a subject that is searched needs it, so a
/// stage the gate skips never pays for it.
pub(crate) struct PendingReleaseSearchSubject {
    subject: ResolvedReleaseSearchSubject,
    evidence: PendingTitleEvidence,
}

enum PendingTitleEvidence {
    /// The evidence is built from the subject's own names; only the identity
    /// ambiguity of this title is missing.
    Ambiguity(Title),
    /// The evidence is built from every name the persisted index holds for
    /// this title.
    IndexNames(Title),
}

impl PendingReleaseSearchSubject {
    /// The subject as the convergence gate reads it. Its title evidence is
    /// unfinished, so nothing may match a release against it.
    pub(crate) fn for_convergence(&self) -> &ResolvedReleaseSearchSubject {
        &self.subject
    }

    /// The finished subject, identical to the one the one-step builder returns.
    pub(crate) async fn resolve(self, app: &AppUseCase) -> AppResult<ResolvedReleaseSearchSubject> {
        let Self {
            mut subject,
            evidence,
        } = self;
        subject.title_evidence = match evidence {
            PendingTitleEvidence::Ambiguity(title) => subject
                .title_evidence
                .with_ambiguity(app.title_identity_ambiguity(&title).await?),
            PendingTitleEvidence::IndexNames(title) => {
                let evidence_title = app.index_evidence_title(&title).await?;
                canonical_title_evidence(&evidence_title)
                    .with_ambiguity(app.title_identity_ambiguity(&evidence_title).await?)
            }
        };
        Ok(subject)
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use scryer_domain::{MediaFacet, TaggedAlias, Title};
    use std::assert_matches;

    #[test]
    fn one_neutral_reading_carries_what_separate_reads_return() {
        for raw in [
            "Copper.Lantern.S02E05.1080p.WEB-DL.DDP5.1.H.264-GRP",
            "Зарвик [S1] (2026) WEBRip 1080p-GRP RUS",
            "Över Atlanten (2019) 1080p BluRay x264-GRP",
            "[Grp] Copper Kiss (Douiro na Kiss) - 03 [1080p]",
            "Signal.Runner.2049.2160p.UHD.BluRay.x265-GRP",
            "",
        ] {
            let name = NeutralReleaseName::read(raw);
            let (forms, forms_parsed) = crate::title_matching::relaxed::neutral_spelling_forms(raw);
            let parsed = crate::parse_release_metadata(raw);
            assert_eq!(name.spelling_forms, forms, "{raw}");
            assert_eq!(name.spelling_parsed, forms_parsed, "{raw}");
            assert_eq!(name.parsed, parsed, "{raw}");
            // The anchors are those an independent neutral parse yields.
            let separate_forms = if raw.is_ascii() {
                Vec::new()
            } else {
                crate::title_matching::relaxed::neutral_spelling_forms(raw).0
            };
            assert_eq!(
                name.anchors,
                anchor_keys_from_neutral(raw, &parsed, &separate_forms),
                "{raw}"
            );
        }
    }

    #[test]
    fn cyrillic_bare_season_pack_preserves_neutral_title_identity() {
        let mut title = spelling_title("Зарвик", "rus");
        title.facet = MediaFacet::Series;
        title.year = Some(2026);
        title.imdb_id = None;
        title.external_ids.clear();
        title.aliases.clear();
        let evidence = canonical_title_evidence(&title);
        for marker in ["[S1]", "[S01]", "S1", "S01"] {
            let raw = format!("Зарвик {marker} (2026) WEBRip 1080p-GRP RUS");
            let anchors = context_free_identity_anchor_keys(&raw);
            assert!(
                anchors.contains(&"зарвик".to_string()),
                "{raw}: {anchors:?}"
            );
            assert!(
                candidate_title_match(&make_candidate(&raw, None), &evidence).is_some(),
                "{raw}"
            );
        }
        for raw in [
            "Зарвик [S1] (2017) WEBRip 1080p-GRP RUS",
            "Новые Зарвик [S1] (2026) WEBRip 1080p-GRP RUS",
            "Зарвик Возвращение [S1] (2026) WEBRip 1080p-GRP RUS",
        ] {
            assert!(
                candidate_title_match(&make_candidate(raw, None), &evidence).is_none(),
                "{raw}"
            );
        }
    }

    #[test]
    fn a_number_in_the_show_name_does_not_refuse_its_releases() {
        let mut title = spelling_title(
            "The 140 Lanterns Who Really, Really, Really, Really, REALLY Glow",
            "eng",
        );
        title.facet = MediaFacet::Anime;
        title.year = Some(2023);
        title.imdb_id = None;
        let evidence = canonical_title_evidence(&title);
        for raw in [
            "The.140.Lanterns.Who.Really.Really.Really.Really.REALLY.Glow.S02E01.1080p.BluRay.Dual-Audio.Opus.2.0.x265-GroupTag",
            "The 140 Lanterns Who Really, Really, Really, Really, REALLY Glow S02E01 1080p WEB H264-GroupTag",
        ] {
            assert!(
                candidate_title_match(&make_candidate(raw, None), &evidence).is_some(),
                "{raw}"
            );
        }
        assert!(
            candidate_title_match(
                &make_candidate("The.140.S02E01.1080p.BluRay.x265-GroupTag", None),
                &evidence
            )
            .is_none()
        );
    }

    #[test]
    fn movie_availability_preserves_non_overridable_refusals() {
        for code in [
            ReleaseAutoDecisionCode::MinimumSeeders,
            ReleaseAutoDecisionCode::TitleMismatch,
        ] {
            assert_eq!(code.with_movie_availability(true), code);
        }
        assert_eq!(
            ReleaseAutoDecisionCode::Eligible.with_movie_availability(true),
            ReleaseAutoDecisionCode::MovieAvailabilityBlocked
        );
        assert_eq!(
            ReleaseAutoDecisionCode::Eligible.with_movie_availability(false),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    #[test]
    fn movie_availability_decision_code_round_trips_and_has_summary() {
        let code = ReleaseAutoDecisionCode::MovieAvailabilityBlocked;
        assert_eq!(code.as_str(), "movie_availability_blocked");
        assert_eq!(ReleaseAutoDecisionCode::parse(code.as_str()), Some(code));
        assert!(code.summary().contains("configured availability"));
    }

    #[test]
    fn a_whole_season_search_accepts_only_a_plain_season_number() {
        assert_eq!(whole_season_number("2").ok(), Some(2));
        assert_eq!(whole_season_number(" 02 ").ok(), Some(2));
        for rejected in ["-1", "2x5", "", "  ", "S02", "1.5"] {
            assert_matches!(
                whole_season_number(rejected),
                Err(AppError::Validation(_)
                    | AppError::ValidationRefused { .. }
                    | AppError::ValidationRefusedWithCount { .. }),
                "{rejected:?} must be refused"
            );
        }
    }

    fn spelling_title(name: &str, language: &str) -> Title {
        let mut title = make_title();
        title.name = name.to_string();
        title.facet = MediaFacet::Movie;
        title.year = Some(2019);
        title.metadata_language = Some(language.to_string());
        title.aliases.clear();
        title.tagged_aliases.clear();
        title.external_ids.clear();
        title.imdb_id = Some("tt8404614".to_string());
        title
    }

    #[test]
    fn only_evidence_of_a_facet_known_to_have_no_episodes_is_a_single_work() {
        let mut evidence = canonical_title_evidence(&spelling_title("Quiet Meridian", "eng"));
        for (facet, has_episodes) in [
            ("movie", false),
            ("series", true),
            ("anime", true),
            ("", true),
            ("Movie", true),
            (" movie", true),
            ("something-else", true),
        ] {
            evidence.spelling_identity.facet = facet.to_string();
            assert_eq!(evidence_has_episodes(&evidence), has_episodes, "{facet:?}");
        }
    }

    async fn spelling_evidence(title: &Title, library: &[Title]) -> CanonicalTitleEvidence {
        let matcher =
            crate::import_title_resolution::MonitoredTitleMatcher::over_titles(library.to_vec());
        canonical_title_evidence(title)
            .with_ambiguity(matcher.evidence_ambiguity(title).await.expect("ambiguity"))
    }

    #[tokio::test]
    async fn parenthetical_qualifiers_cannot_anchor_a_different_title() {
        for (name, qualified) in [
            ("The Office", "The Office (US)"),
            ("The Office", "The Office (UK)"),
            ("Love", "Love (ft. Marriage and Divorce)"),
        ] {
            let mut title = spelling_title(name, "eng");
            title.facet = MediaFacet::Series;
            title.year = None;
            title.imdb_id = None;
            title.aliases.clear();
            let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
            let raw = format!("{qualified} S01E12 1080p");
            assert!(
                candidate_title_match(&make_candidate(&raw, None), &evidence).is_none(),
                "{raw}"
            );
            title.name = qualified.into();
            let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
            assert!(
                candidate_title_match(&make_candidate(&raw, None), &evidence).is_some(),
                "{raw}"
            );
        }
    }

    #[tokio::test]
    async fn a_release_that_drops_a_possessive_apostrophe_matches_the_title() {
        let mut title = spelling_title("Wren Halloway and the Cartographer's Key", "eng");
        title.year = Some(2001);
        title.aliases = vec!["Wren Halloway and the Navigator\u{2019}s Key".into()];
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        for raw in [
            "Wren.Halloway.and.the.Cartographers.Key.2001.2160p.BluRay.x265-GROUP",
            "Wren.Halloway.and.the.Navigators.Key.2001.1080p.BluRay.x264-GROUP",
            "Wren.Halloway.and.the.Cartographer's.Key.2001.2160p.BluRay.x265-GROUP",
        ] {
            assert!(
                candidate_title_match(&make_candidate(raw, None), &evidence).is_some(),
                "{raw}"
            );
        }
        // Dropping the apostrophe joins only the letters it sat between.
        for raw in [
            "Wren.Halloway.and.the.Cartographer.Key.2001.1080p.BluRay.x264-GROUP",
            "Wren.Halloway.and.the.Cartographers.Lock.2001.1080p.BluRay.x264-GROUP",
        ] {
            assert!(
                candidate_title_match(&make_candidate(raw, None), &evidence).is_none(),
                "{raw}"
            );
        }
    }

    #[tokio::test]
    async fn slash_separated_anime_titles_match_with_standard_episode_markers() {
        let mut title = spelling_title("Battle Through the Heavens", "eng");
        title.facet = MediaFacet::Anime;
        title.year = None;
        title.imdb_id = None;
        title.aliases = vec!["斗破苍穹".into(), "Doupo Cangqiong".into()];
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        for marker in ["S05E215", "EP215", "215"] {
            let raw = format!(
                "[Shridhuu][1080p HBR] Battle Through the Heavens / 斗破苍穹 / Doupo Cangqiong - {marker}"
            );
            assert!(
                candidate_title_match(&make_candidate(&raw, None), &evidence).is_some(),
                "{raw}"
            );
        }
        let wrong = "[Group] Different Show / Other Name / Unrelated Alias - S05E215";
        assert!(candidate_title_match(&make_candidate(wrong, None), &evidence).is_none());
    }

    #[tokio::test]
    async fn multilingual_spelling_preserves_roman_volume_identity() {
        let mut title = spelling_title("Nymphomaniac Volume I", "eng");
        title.year = Some(2013);
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        let matcher =
            crate::import_title_resolution::MonitoredTitleMatcher::over_titles(vec![title.clone()]);
        for numeral in ["II", "Ⅱ", "IV"] {
            let raw = format!("Nymphomaniac.Volume.{numeral}.2013.1080p.BluRay.x264-GROUP");
            let mut candidate = make_candidate(&raw, None);
            assert!(
                candidate_title_match(&candidate, &evidence).is_none(),
                "{raw}"
            );
            assert!(
                matcher
                    .resolve_movie(&crate::parse_release_metadata(&raw))
                    .await
                    .expect("resolve movie")
                    .is_none()
            );
            candidate.response_attributes.imdb_id = title.imdb_id.clone();
            assert!(
                candidate_title_match(&candidate, &evidence).is_none(),
                "ID must not change the volume"
            );
        }
        assert!(
            candidate_title_match(
                &make_candidate("Nymphomaniac.Volume.I.2013.1080p.BluRay.x264-GROUP", None),
                &evidence
            )
            .is_some()
        );
    }

    #[tokio::test]
    async fn multilingual_spelling_raw_ids_survive_automatic_eligibility() {
        let title = spelling_title("Die zwei Päpste", "deu");
        let mut subject = numbering_scoped_subject(&title, None, None);
        subject.subject_kind = ReleaseSearchSubjectKind::Title;
        subject.title_evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        let mut candidate =
            make_candidate("Die.zwei.Paepste.1080p.WEB.H265.IMDB.tt8404614-GRP", None);
        candidate.quality_profile_decision = Some(allowed_quality_decision(479));
        let matched =
            candidate_title_match(&candidate, &subject.title_evidence).expect("raw ID proof");
        let proof = matched.evidence_match.as_ref().unwrap();
        assert!(proof.id_corroborated);
        assert!(!proof.year_corroborated);
        assert!(!proof.requires_external_id);
        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::Eligible
        );
        let mut shared = subject.title_evidence.clone();
        shared.ambiguity.shared_lookup_keys = shared.lookup_keys.clone();
        assert!(candidate_presents_identity_disambiguator(
            &shared, &matched, None
        ));
        candidate.response_attributes.imdb_id = Some("tt0000001".into());
        assert!(candidate_title_match(&candidate, &subject.title_evidence).is_none());
    }

    #[tokio::test]
    async fn multilingual_spelling_uses_only_the_requested_episode_air_year() {
        let mut title = spelling_title("Die Höhle der Löwen", "deu");
        title.facet = MediaFacet::Series;
        title.year = Some(2014);
        let episode = Episode {
            layout: None,
            id: "episode-16-1".into(),
            title_id: title.id.clone(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("1".into()),
            season_number: Some("16".into()),
            episode_label: None,
            title: None,
            air_date: Some("2024-09-02".into()),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let matcher =
            crate::import_title_resolution::MonitoredTitleMatcher::over_titles(vec![title.clone()]);
        let evidence = canonical_title_evidence_for_episode(&title, Some(&episode))
            .with_ambiguity(matcher.evidence_ambiguity(&title).await.expect("ambiguity"));
        let mut subject = numbering_scoped_subject(&title, Some(16), Some(1));
        subject.title_evidence = evidence.clone();
        for spelling in ["Die.Höhle.der.Löwen", "Die.Hoehle.der.Loewen"] {
            let mut candidate =
                make_candidate(&format!("{spelling}.2024.S16E01.1080p.WEB.H265-GRP"), None);
            candidate.quality_profile_decision = Some(allowed_quality_decision(479));
            let matched = candidate_title_match(&candidate, &evidence).expect(spelling);
            assert!(matched.evidence_match.unwrap().year_corroborated);
            assert_eq!(
                decision_for(&title, &subject, &candidate),
                ReleaseAutoDecisionCode::Eligible
            );
        }
        let mut wrong_year =
            make_candidate("Die.Hoehle.der.Loewen.2025.S16E01.1080p.WEB.H265-GRP", None);
        wrong_year.response_attributes.imdb_id = title.imdb_id.clone();
        assert!(candidate_title_match(&wrong_year, &evidence).is_none());
        let raw = "Die.Hoehle.der.Loewen.2024.S16E01.1080p.WEB.H265-GRP";
        assert!(
            candidate_title_match(
                &make_candidate(raw, None),
                &spelling_evidence(&title, std::slice::from_ref(&title)).await
            )
            .is_none()
        );
        // A different series start year is not grounds to ignore a collider
        // when corroboration came from the requested episode's air year.
        let mut rival = title.clone();
        rival.id = "rival".into();
        rival.name = "Die Hoehle der Loewen".into();
        rival.year = Some(2020);
        rival.monitored = false;
        let matcher = crate::import_title_resolution::MonitoredTitleMatcher::over_titles(vec![
            title.clone(),
            rival,
        ]);
        let colliding = canonical_title_evidence_for_episode(&title, Some(&episode))
            .with_ambiguity(matcher.evidence_ambiguity(&title).await.expect("ambiguity"));
        assert!(candidate_title_match(&make_candidate(raw, None), &colliding).is_none());
    }

    #[tokio::test]
    async fn multilingual_spelling_accepts_both_reported_releases_at_grab_and_import() {
        let title = spelling_title("Die zwei Päpste", "deu");
        let library = vec![title.clone()];
        let evidence = spelling_evidence(&title, &library).await;
        let mut subject = numbering_scoped_subject(&title, None, None);
        subject.subject_kind = ReleaseSearchSubjectKind::Title;
        subject.title_evidence = evidence.clone();
        let matcher = crate::import_title_resolution::MonitoredTitleMatcher::over_titles(library);
        for raw in [
            "Die.zwei.Paepste.2019.GERMAN.DL.1080p.HDR.WEB.H265-TSCC",
            "Die.zwei.Paepste.2019.GERMAN.DL.iNTERNAL.HDR.1080p.WEB.h265-TMSF",
        ] {
            let mut candidate = make_candidate(raw, None);
            candidate.quality_profile_decision = Some(allowed_quality_decision(479));
            assert_eq!(
                decision_for(&title, &subject, &candidate),
                ReleaseAutoDecisionCode::Eligible
            );
            let matched = candidate_title_match(&candidate, &evidence).expect(raw);
            let proof = matched.evidence_match.unwrap();
            let spelling = proof.spelling.expect("spelling evidence");
            assert_eq!(spelling.key, "die zwei papste");
            assert_eq!(spelling.locale, Some("de-u-co-phonebk"));
            assert!(proof.year_corroborated);
            let parsed = crate::parse_release_metadata(raw);
            assert_eq!(
                matcher
                    .resolve_movie(&parsed)
                    .await
                    .expect("resolve movie")
                    .expect("import match")
                    .title
                    .id,
                title.id
            );
            assert!(match_parsed_release_to_title_evidence(&parsed, &evidence).is_some());
        }
    }

    /// Search results named in romaji reach the same canonical relaxed matcher
    /// the RSS path uses. An anime episode name carries no year and the
    /// indexer asserts no id here, so only the romanization equivalence can
    /// prove the identity.
    #[tokio::test]
    async fn romanized_search_result_matches_the_tagged_romaji_alias() {
        let mut title = spelling_title("Fullmetal Alchemist Brotherhood", "eng");
        title.facet = MediaFacet::Anime;
        title.year = None;
        title.imdb_id = None;
        title.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Hagane no Renkinjutsushi Saigo no Gassho o Utau Toki no Hikari to Kage no Uta"
                .into(),
            language: "x-jat".into(),
            country: None,
        }];
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;

        let candidate = make_candidate(
            "Hagane no Renkinjutsushi Saigo no Gasshou wo Utau Toki no Hikari to Kage no Uta - 23.720p.WEB-DL.AV1.AAC2.0-NTb",
            None,
        );
        let matched = candidate_title_match(&candidate, &evidence)
            .expect("a romanized search result must match the romaji alias");
        let proof = matched.evidence_match.expect("evidence match");
        let spelling = proof.spelling.expect("spelling evidence");
        assert_eq!(
            spelling.key,
            "hagane no renkinjutsushi saigo no gassho o utau toki no hikari to kage no uta"
        );
        assert_eq!(
            spelling.locale,
            Some(scryer_domain::title_normalization::JAPANESE_ROMANIZATION_TAG)
        );
        assert!(
            !proof.requires_external_id,
            "a romanization proves identity on its own"
        );
    }

    /// A topic particle written as two words (`de wa`) in the release name
    /// matches an alias that writes it as one (`dewa`).
    #[tokio::test]
    async fn romanized_particle_spacing_matches_the_tagged_romaji_alias() {
        let mut title = spelling_title("Sleepless Beneath the Starlit Sky", "eng");
        title.facet = MediaFacet::Anime;
        title.year = None;
        title.imdb_id = None;
        title.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Hoshizora no Kanata dewa Nemurenai".into(),
            language: "x-jat".into(),
            country: None,
        }];
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;

        let spaced = make_candidate(
            "[Synthgroup] Hoshizora no Kanata de wa Nemurenai - 03 (1080p) [ABCD1234].mkv",
            None,
        );
        let matched = candidate_title_match(&spaced, &evidence)
            .expect("the two-word particle spelling must match the one-word alias");
        let spelling = matched
            .evidence_match
            .expect("evidence match")
            .spelling
            .expect("spelling evidence");
        assert_eq!(
            spelling.locale,
            Some(scryer_domain::title_normalization::JAPANESE_ROMANIZATION_TAG)
        );

        let exact = make_candidate(
            "[Synthgroup] Hoshizora no Kanata dewa Nemurenai - 03 (1080p) [ABCD1234].mkv",
            None,
        );
        assert!(
            candidate_title_match(&exact, &evidence).is_some(),
            "the exact alias spelling must still match"
        );
    }

    /// A romanization equivalence must not rescue an identity that a second
    /// library title answers to just as well.
    #[tokio::test]
    async fn romanized_search_result_stays_unmatched_against_a_competing_identity() {
        let mut title = spelling_title("Fullmetal Alchemist Brotherhood", "eng");
        title.facet = MediaFacet::Anime;
        title.year = None;
        title.imdb_id = None;
        title.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Hagane no Renkinjutsushi Saigo no Gassho o Utau Toki no Hikari to Kage no Uta"
                .into(),
            language: "x-jat".into(),
            country: None,
        }];
        let mut rival = title.clone();
        rival.id = "rival".to_string();
        rival.name = "Fullmetal Alchemist Final Chorus".to_string();
        rival.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Hagane no Renkinjutsushi Saigo no Gasshoo o Utau Toki no Hikari to Kage no Uta"
                .into(),
            language: "x-jat".into(),
            country: None,
        }];
        let evidence = spelling_evidence(&title, &[title.clone(), rival]).await;

        let candidate = make_candidate(
            "Hagane no Renkinjutsushi Saigo no Gasshou wo Utau Toki no Hikari to Kage no Uta - 23.720p.WEB-DL.AV1.AAC2.0-NTb",
            None,
        );
        assert!(
            candidate_title_match(&candidate, &evidence).is_none(),
            "a romanization two library titles answer to names neither of them"
        );
    }

    /// `to wa` and `towa` fold to one key, so two library titles whose aliases
    /// differ only by that spacing are kept apart by their exact spellings and
    /// by the competing-identity check, never by the fold.
    #[tokio::test]
    async fn romanized_particle_spacing_keeps_two_library_titles_apart() {
        let mut spaced = spelling_title("Clouded Hill Unspoken", "eng");
        spaced.facet = MediaFacet::Anime;
        spaced.year = None;
        spaced.imdb_id = None;
        spaced.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Kumori no Oka to wa Iwanai".into(),
            language: "x-jat".into(),
            country: None,
        }];
        let mut joined = spaced.clone();
        joined.id = "joined".to_string();
        joined.name = "Clouded Hill Forever".to_string();
        joined.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Kumori no Oka towa Iwanai".into(),
            language: "x-jat".into(),
            country: None,
        }];
        let library = [spaced.clone(), joined.clone()];
        let spaced_evidence = spelling_evidence(&spaced, &library).await;
        let joined_evidence = spelling_evidence(&joined, &library).await;

        let spaced_release = make_candidate(
            "[Synthgroup] Kumori no Oka to wa Iwanai - 05 (1080p) [ABCD1234].mkv",
            None,
        );
        let joined_release = make_candidate(
            "[Synthgroup] Kumori no Oka towa Iwanai - 05 (1080p) [ABCD1234].mkv",
            None,
        );
        assert!(candidate_title_match(&spaced_release, &spaced_evidence).is_some());
        assert!(candidate_title_match(&spaced_release, &joined_evidence).is_none());
        assert!(candidate_title_match(&joined_release, &joined_evidence).is_some());
        assert!(candidate_title_match(&joined_release, &spaced_evidence).is_none());

        // Literally neither alias, but folds equal to both.
        let ambiguous = make_candidate(
            "[Synthgroup] Kumori no Ooka towa Iwanai - 05 (1080p) [ABCD1234].mkv",
            None,
        );
        let alone_evidence = spelling_evidence(&spaced, std::slice::from_ref(&spaced)).await;
        assert!(
            candidate_title_match(&ambiguous, &alone_evidence).is_some(),
            "without a rival the folded spelling matches, so the rejections below come from the competitor check"
        );
        assert!(
            candidate_title_match(&ambiguous, &spaced_evidence).is_none(),
            "a spelling both titles fold to names neither of them"
        );
        assert!(candidate_title_match(&ambiguous, &joined_evidence).is_none());
    }

    #[tokio::test]
    async fn multilingual_spelling_requires_consistency_and_available_collision_index() {
        let title = spelling_title("Die zwei Päpste", "deu");
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        assert!(
            candidate_title_match(
                &make_candidate("Die.zwei.Paepste.1080p.WEB.H265-GRP", None),
                &evidence
            )
            .is_some()
        );
        for raw in [
            "Die.zwei.Paepste.2020.1080p.WEB.H265-GRP",
            "Die.zwei.Paepste.2.2019.1080p.WEB.H265-GRP",
            "Other.Die.zwei.Paepste.2019.1080p.WEB.H265-GRP",
        ] {
            assert!(
                candidate_title_match(&make_candidate(raw, None), &evidence).is_none(),
                "{raw}"
            );
        }
        let raw = "Die.zwei.Paepste.2019.1080p.WEB.H265-GRP";
        assert!(
            candidate_title_match(
                &make_candidate(raw, None),
                &canonical_title_evidence(&title)
            )
            .is_none()
        );
        let mut candidate = make_candidate("Die.zwei.Paepste.1080p.WEB.H265-GRP", None);
        candidate.response_attributes.imdb_id = Some("tt8404614".to_string());
        assert!(candidate_title_match(&candidate, &evidence).is_some());
        candidate.response_attributes.imdb_id = Some("tt0000001".to_string());
        assert!(candidate_title_match(&candidate, &evidence).is_none());
    }

    #[tokio::test]
    async fn multilingual_spelling_rejects_unmonitored_competitors_and_near_ties() {
        let title = spelling_title("The Silver Harbor", "eng");
        let mut rival = spelling_title("The Silver Harbour", "eng");
        rival.id = "rival".to_string();
        rival.monitored = false;
        let evidence = spelling_evidence(&title, &[title.clone(), rival]).await;
        assert!(
            candidate_title_match(
                &make_candidate("The.Silver.Harbour.2019.1080p.WEB.H265-GRP", None),
                &evidence
            )
            .is_none()
        );
        assert!(
            candidate_title_match(
                &make_candidate("The.Silver.Harboar.2019.1080p.WEB.H265-GRP", None),
                &evidence
            )
            .is_none()
        );
        let alone = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        assert!(
            candidate_title_match(
                &make_candidate("The.Silver.Harbour.2019.1080p.WEB.H265-GRP", None),
                &alone
            )
            .is_some()
        );
    }

    #[tokio::test]
    async fn multilingual_spelling_native_cjk_typos_require_ids_and_minimum_length() {
        for (language, expected, observed) in [
            (
                "jpn",
                "静かな夜に遠い空を見上げる物語",
                "静かな夜に遠い海を見上げる物語",
            ),
            (
                "zho",
                "我们一起走过漫长而安静的夜晚",
                "我们一起走过漫长而安静的夜间",
            ),
            (
                "kor",
                "우리가함께걸었던아름다운밤의이야기",
                "우리가함께걸었던아름다운달의이야기",
            ),
        ] {
            let title = spelling_title(expected, language);
            let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
            let mut candidate =
                make_candidate(&format!("{observed}.2019.1080p.WEB.H265-GRP"), None);
            assert!(
                candidate_title_match(&candidate, &evidence).is_none(),
                "{language}"
            );
            candidate.response_attributes.imdb_id = title.imdb_id.clone();
            assert!(
                candidate_title_match(&candidate, &evidence).is_some(),
                "{language}"
            );
        }
        let title = spelling_title("大地", "zho");
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        let mut candidate = make_candidate("天地.2019.1080p.WEB.H265-GRP", None);
        candidate.response_attributes.imdb_id = title.imdb_id.clone();
        assert!(candidate_title_match(&candidate, &evidence).is_none());
    }

    #[test]
    fn multilingual_spelling_exact_native_marks_survive_the_parser() {
        for (language, title_name) in [
            ("eng", "The Harbor"),
            ("deu", "Die zwei Päpste"),
            ("fra", "Le cœur de Chloé"),
            ("spa", "El último día"),
            ("ita", "L’amore in città"),
            ("por", "Coração de açúcar"),
            ("rus", "Майский вечер"),
            ("ukr", "Ґанок і їжак"),
            ("zho", "流浪地球"),
            ("jpn", "ガラスの城"),
            ("kor", "한글 이야기"),
        ] {
            let title = spelling_title(title_name, language);
            // Exact spelling remains usable without loading the relaxed index.
            let evidence = canonical_title_evidence(&title);
            assert!(
                candidate_title_match(
                    &make_candidate(&format!("{title_name}.2019.1080p.WEB.H265-GRP"), None),
                    &evidence
                )
                .is_some(),
                "{language}"
            );
        }
    }

    #[tokio::test]
    async fn multilingual_spelling_recovers_locale_forms_and_cyrillic_typos() {
        for (language, expected, observed) in [
            ("fra", "Le cœur de Chloé", "Le.coeur.de.Chloe"),
            ("spa", "El último día", "El.ultimo.dia"),
            ("ita", "L’amore in città", "L'amore.in.citta"),
            ("ita", "L’amore nella città", "L'amore.nella.citxà"),
            ("por", "Coração de açúcar", "Coracao.de.acucar"),
            ("rus", "Далёкий тихий берег", "Далекий.тихий.берег"),
            ("ukr", "За\u{301}мок на ґа\u{301}нку", "Замок.на.ґанку"),
            ("ukr", "Їжачий тихий берег", "Іжачий.тихий.берег"),
        ] {
            let title = spelling_title(expected, language);
            let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
            let raw = format!("{observed}.2019.1080p.WEB.H265-GRP");
            assert!(
                candidate_title_match(&make_candidate(&raw, None), &evidence).is_some(),
                "{language}: {raw}"
            );
        }
        let mut title = spelling_title("The Two Popes", "eng");
        title.aliases.push("Die zwei Päpste".to_string());
        title.tagged_aliases.push(TaggedAlias {
            name: "Die zwei Päpste".to_string(),
            language: "deu".to_string(),
            country: None,
        });
        let evidence = spelling_evidence(&title, std::slice::from_ref(&title)).await;
        assert_eq!(
            evidence
                .spelling_identity
                .names
                .iter()
                .find(|name| name.key == "die zwei papste")
                .unwrap()
                .language
                .as_deref(),
            Some("deu")
        );
        assert!(
            candidate_title_match(
                &make_candidate("Die.zwei.Paepste.2019.1080p.WEB.H265-GRP", None),
                &evidence
            )
            .is_some()
        );
    }

    #[test]
    fn active_pending_overlap_temporarily_delays_an_automatic_search() {
        assert_eq!(
            active_pending_release_delay_code(ReleaseAutoDecisionCode::Eligible, false, true),
            ReleaseAutoDecisionCode::PendingDelay
        );
    }

    #[test]
    fn interactive_search_skips_the_active_pending_delay_gate() {
        assert_eq!(
            active_pending_release_delay_code(ReleaseAutoDecisionCode::Eligible, true, true),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    #[test]
    fn active_pending_delay_does_not_hide_minimum_age_or_permanent_diagnostics() {
        for code in [
            ReleaseAutoDecisionCode::MinimumAge,
            ReleaseAutoDecisionCode::ProtocolDisabled,
        ] {
            assert_eq!(active_pending_release_delay_code(code, false, true), code);
        }
    }

    fn make_title() -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".to_string(),
            name: "Nightfall!!".to_string(),
            facet: MediaFacet::Anime,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Anime),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            created_by: None,
            created_at: Utc::now(),
            year: Some(2022),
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
            tagged_aliases: vec![TaggedAlias {
                name: "Nightfall Heavy Chorus Dark Lantern".to_string(),
                language: "eng".to_string(),
                country: None,
            }],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    #[test]
    fn tmdb_only_movie_is_searchable_without_tvdb() {
        let mut title = make_title();
        title.name.clear();
        title.facet = MediaFacet::Movie;
        title.external_ids = vec![
            scryer_domain::ExternalId::new("smg".to_string(), "101".to_string()),
            scryer_domain::ExternalId::new("tmdb".to_string(), "603".to_string()),
        ];

        let query_result = build_movie_search_queries(&title, "movie", "movie".to_string());

        assert!(AppUseCase::has_release_search_input(
            &title.facet,
            "",
            None,
            query_result.tmdb_id.as_deref(),
            None,
            None,
        ));
        assert_eq!(query_result.queries, vec![String::new()]);
        assert_eq!(query_result.tmdb_id.as_deref(), Some("603"));
        assert_eq!(query_result.imdb_id, None);
        assert_eq!(query_result.tvdb_id, None);
    }

    #[test]
    fn tmdb_only_id_does_not_make_a_series_searchable() {
        assert!(!AppUseCase::has_release_search_input(
            &MediaFacet::Series,
            "",
            None,
            Some("603"),
            None,
            None,
        ));
    }

    fn make_candidate(
        release_title: &str,
        provenance: Option<ReleaseCandidateProvenance>,
    ) -> IndexerSearchResult {
        IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: "nzbgeek".to_string(),
            title: release_title.to_string(),
            link: None,
            download_url: None,
            source_kind: Some(DownloadSourceKind::NzbUrl),
            size_bytes: None,
            published_at: None,
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: Some(Box::new(crate::parse_release_metadata(release_title))),
            quality_profile_decision: None,
            extra: Default::default(),
            response_attributes: Default::default(),
            guid: None,
            info_url: None,
            provenance,
            candidate_token: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: None,
            auto_decision_code: None,
            auto_decision_summary: None,
            release_listing_json: None,
        }
    }

    /// The recorded explanation is the serializer's own output, and that
    /// output is already what parse-then-serialize would store, so the store
    /// may compress it as it is.
    #[test]
    fn recorded_decision_explanation_is_already_canonical() {
        let titles = [
            "Synthetic.Show.S02E07.1080p.WEB-DL.DDP5.1.H.264-SYNTH",
            "Synthetic Film 2026 2160p UHD BluRay REMUX HDR \"Cut\" \\ é-ÆON",
            "Synthetic.Show.S01.COMPLETE.720p.HDTV.x264-PARITY",
            "",
        ];
        for (index, title) in titles.iter().enumerate() {
            let mut candidate = make_candidate(title, None);
            candidate.guid = Some(format!("synthetic-guid-{index}\u{1}\t\n"));
            candidate.download_url = Some(" ".to_string());
            candidate.auto_eligible = Some(index.is_multiple_of(2));
            candidate.auto_decision_code = Some("quality_blocked".to_string());
            candidate.extra.insert(
                EXTERNAL_ID_CONFLICTS_EXTRA_KEY.to_string(),
                serde_json::json!({"tvdb": [index, -1.5, 1e300, 0.1, u64::MAX], "z": null, "a": "é"}),
            );
            candidate.quality_profile_decision = Some(crate::QualityProfileDecision {
                release_score: -40 + index as i32,
                scoring_log: Vec::from_fn(index * 3, |step| crate::ScoringEntry {
                    code: format!("synthetic_rule_{step}"),
                    delta: step as i32 * 7 - 10,
                    source: crate::ScoringSource::Builtin,
                    kind: crate::ScoringEntryKind::ScoreContribution,
                }),
                allowed: index % 2 == 1,
                block_codes: vec!["synthetic_block".to_string()],
                preference_score: 12,
                tier_index: None,
                size_fit_penalty: 0,
                revision_preference: 0,
                language: Default::default(),
                decision_pipeline: Default::default(),
                decided_by: None,
            });
            for candidate in [candidate.clone(), make_candidate(title, None)] {
                let serialized = serialize_decision_explanation(&candidate)
                    .expect("explanation should serialize");
                let recorded = release_decision_explanation(&candidate);
                let reparsed: crate::ReleaseDecisionExplanation =
                    scryer_codec::json::from_str(&serialized).unwrap();
                assert_eq!(reparsed, recorded);
                assert_eq!(
                    scryer_codec::json::to_string(&reparsed).unwrap(),
                    serialized
                );
            }
        }
    }

    /// Building the explanation from the borrowed candidate and the decision
    /// code records exactly what annotating a copy of the candidate and then
    /// serializing it recorded.
    #[test]
    fn explanation_for_a_code_matches_annotating_a_copy() {
        let codes = [
            ReleaseAutoDecisionCode::Eligible,
            ReleaseAutoDecisionCode::QualityBlocked,
            ReleaseAutoDecisionCode::PendingDelay,
            ReleaseAutoDecisionCode::MinimumAge,
            ReleaseAutoDecisionCode::ReleaseAgeUnknown,
            ReleaseAutoDecisionCode::DownloadClientUnavailable,
            ReleaseAutoDecisionCode::UpgradeRejected,
            ReleaseAutoDecisionCode::DbBlocklisted,
            ReleaseAutoDecisionCode::SubtitlesOnly,
        ];
        let titles = [
            "Synthetic.Show.S02E07.1080p.WEB-DL.DDP5.1.H.264-SYNTH",
            "Synthetic Film 2026 2160p UHD BluRay REMUX HDR \"Cut\" \\ é-ÆON",
            "",
        ];
        let mut candidates = Vec::new();
        for (index, title) in titles.iter().enumerate() {
            candidates.push(make_candidate(title, None));
            let mut varied = make_candidate(title, None);
            varied.guid = Some(format!("synthetic-guid-{index}"));
            // Stale annotations the code must replace.
            varied.auto_eligible = Some(index.is_multiple_of(2));
            varied.auto_decision_code = Some("synthetic_stale_code".to_string());
            varied.auto_decision_summary = Some("synthetic stale summary".to_string());
            varied.extra.insert(
                EXTERNAL_ID_CONFLICTS_EXTRA_KEY.to_string(),
                serde_json::json!({"tvdb": [index, -1.5, 0.1], "a": "é"}),
            );
            varied.quality_profile_decision = Some(crate::QualityProfileDecision {
                release_score: -40 + index as i32,
                scoring_log: Vec::from_fn(index * 2, |step| crate::ScoringEntry {
                    code: format!("synthetic_rule_{step}"),
                    delta: step as i32 * 7 - 10,
                    source: crate::ScoringSource::Builtin,
                    kind: crate::ScoringEntryKind::ScoreContribution,
                }),
                allowed: index % 2 == 1,
                block_codes: vec!["synthetic_block".to_string()],
                preference_score: 12,
                tier_index: None,
                size_fit_penalty: 0,
                revision_preference: 0,
                language: Default::default(),
                decision_pipeline: Default::default(),
                decided_by: None,
            });
            candidates.push(varied);
        }
        for candidate in &candidates {
            for code in codes {
                let mut annotated = candidate.clone();
                annotate_auto_decision(&mut annotated, code);
                let expected = release_decision_explanation(&annotated);
                let built = release_decision_explanation_for(candidate, code);
                assert_eq!(built, expected, "code {}", code.as_str());
                // A candidate that already carries the annotation shares one
                // text between its review park and its decision row.
                assert!(candidate_carries_auto_decision(&annotated, code));
                assert_eq!(
                    serialize_decision_explanation(&annotated),
                    scryer_codec::json::to_string(&release_decision_explanation_for(
                        &annotated, code
                    ))
                    .ok()
                );
                if candidate.auto_decision_code.is_some() {
                    assert!(!candidate_carries_auto_decision(candidate, code));
                }
            }
        }
    }

    fn make_media_file(release_title: &str, episode_id: Option<&str>) -> TitleMediaFile {
        TitleMediaFile {
            analysis_details: Default::default(),
            analysis_attempt: None,
            analysis_attempt_of_this_source: false,
            id: "media-file-1".to_string(),
            title_id: "title-1".to_string(),
            episode_id: episode_id.map(str::to_string),
            series_movie_link_ids: Vec::new(),
            role: crate::MediaFileRole::Primary,
            profile_slot: crate::ProfileSlot::main(),
            file_path: format!("/data/series/{release_title}.mkv"),
            size_bytes: 1,
            announced_size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
            content_hashes: None,
            quality_label: Some("720p".to_string()),
            scan_status: crate::MediaFileScanStatus::Scanned,
            created_at: Utc::now().to_rfc3339(),
            video_codec: None,
            video_width: Some(1280),
            video_height: Some(720),
            video_bitrate_kbps: None,
            video_bit_depth: None,
            video_hdr_format: None,
            dovi_profile: None,
            dovi_bl_compat_id: None,
            video_frame_rate: None,
            video_profile: None,
            audio_codec: None,
            audio_profile: None,
            audio_channels: None,
            audio_bitrate_kbps: None,
            audio_languages: Vec::new(),
            audio_streams: Vec::new(),
            subtitle_languages: Vec::new(),
            subtitle_codecs: Vec::new(),
            subtitle_streams: Vec::new(),
            has_multiaudio: false,
            duration_seconds: None,
            num_chapters: None,
            container_format: None,
            scene_name: Some(release_title.to_string()),
            release_group: None,
            source_type: None,
            resolution: Some("720p".to_string()),
            video_codec_parsed: None,
            audio_codec_parsed: None,
            audio_channels_parsed: None,
            acquisition_score: Some(-15),
            scoring_log: None,
            indexer_source: None,
            grabbed_release_title: None,
            grabbed_at: None,
            edition: None,
            original_file_path: Some(format!(
                "/nzbget-downloads/completed/{release_title}/{release_title}.mkv"
            )),
            release_hash: None,
            release_listing_json: None,
            arr_file_evidence: None,
            source: None,
        }
    }

    /// A search subject over an explicit episode span.
    fn episode_set_subject(title: &Title, episode_ids: &[&str]) -> ResolvedReleaseSearchSubject {
        ResolvedReleaseSearchSubject {
            title_id: title.id.clone(),
            title_quality_profile_id: title.options.quality_profile_id.clone(),
            title_evidence: canonical_title_evidence(title),
            queries: vec![title.name.clone()],
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            anidb_id: None,
            mal_id: None,
            category: title.facet.as_str().to_string(),
            owner_facet: title.facet.clone(),
            search_facet: title.facet.clone(),
            id_search_facet: None,
            newznab_categories: Vec::new(),
            runtime_minutes: title.runtime_minutes,
            season: None,
            episode: None,
            numbering_context: crate::IndexerSearchNumberingContext::default(),
            absolute_episode: None,
            subject_kind: ReleaseSearchSubjectKind::Title,
            submission_scope: SubmissionScope::EpisodeSet {
                episode_ids: episode_ids.iter().map(|id| (*id).to_string()).collect(),
            },
            pre_release: false,
            episode_search_not_before: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    /// A scope with nothing in it: the gate then has no bar to enforce, which is
    /// the starting point for most of these cases.
    fn empty_admission() -> crate::admission::AdmissionSubject {
        crate::admission::AdmissionSubject::new(crate::admission::AdmissionScope::Title, [])
    }

    /// A scope already holding one primary file at `score`.
    fn admission_holding(score: i32) -> crate::admission::AdmissionSubject {
        crate::admission::AdmissionSubject::new(
            crate::admission::AdmissionScope::Title,
            [(
                crate::admission::Incumbent {
                    // Tier-neutral on purpose: these cases are about the score
                    // comparison, so the incumbent sits in the same (unlisted)
                    // tier as the candidate and the tier gate is a no-op.
                    tier_index: None,
                    revision: 0,
                    file_id: "file-1".to_string(),
                    file_path: "/data/Movies/Nightfall (2022)/Nightfall.mkv".to_string(),
                    release_group: None,
                    score,
                    language: Default::default(),
                    covers: Vec::new(),
                    created_at: "2026-01-01T00:00:00Z".to_string(),
                },
                true,
            )],
        )
    }

    fn allowed_quality_decision(score: i32) -> QualityProfileDecision {
        QualityProfileDecision {
            release_score: score,
            scoring_log: Vec::new(),
            allowed: true,
            block_codes: Vec::new(),
            preference_score: score,
            tier_index: None,
            size_fit_penalty: 0,
            revision_preference: 0,
            language: Default::default(),
            decision_pipeline: Default::default(),
            decided_by: None,
        }
    }

    #[test]
    fn canonical_title_lookup_keys_include_tagged_aliases() {
        let title = make_title();
        let keys = canonical_title_lookup_keys(&title);

        assert!(keys.iter().any(|key| key == "nightfall"));
        assert!(
            keys.iter()
                .any(|key| key == "nightfall heavy chorus dark lantern")
        );
    }

    #[test]
    fn upstream_validation_cannot_bypass_raw_title_proof() {
        let mut title = make_title();
        title.name = "Amber Circuit".to_string();
        title.facet = MediaFacet::Movie;
        title.year = Some(2026);
        let candidate = make_candidate(
            "Amber.Circuit.2002.1080p.WEB-DL",
            Some(ReleaseCandidateProvenance {
                search_subject_kind: ReleaseSearchSubjectKind::Episode,
                strategy_kind: ReleaseStrategyKind::IdBacked,
                title_validated_upstream: true,
            }),
        );

        assert!(!candidate_matches_title_subject(
            &candidate,
            &canonical_title_evidence(&title)
        ));
    }

    /// A season-0 wanted item must not accept a season-1 release that happens
    /// to carry the same episode number, while a season-agnostic subject with
    /// the same episode number still accepts it: the specials fix must not
    /// bleed into subjects that never named a season.
    #[test]
    fn a_season_zero_subject_rejects_a_season_one_release_with_the_same_number() {
        let title = make_title();
        let mut subject = episode_set_subject(&title, &["ep-s0e2"]);
        subject.season = Some(0);
        subject.episode = Some(2);

        let season_one = make_candidate("Nightfall.S01E02.1080p.WEB-DL-FIXTUREGRP", None);
        assert!(candidate_numbering_contradicts_subject(
            &season_one,
            &subject
        ));

        let special = make_candidate("Nightfall.S00E02.1080p.WEB-DL-FIXTUREGRP", None);
        assert!(!candidate_numbering_contradicts_subject(&special, &subject));

        // Without a season the subject is season-agnostic and the
        // season-1 release is still accepted, exactly as before.
        let mut season_agnostic = episode_set_subject(&title, &["ep-2"]);
        season_agnostic.episode = Some(2);
        assert!(!candidate_numbering_contradicts_subject(
            &season_one,
            &season_agnostic
        ));
    }

    #[test]
    fn text_title_matching_rejects_only_mismatched_parsed_years() {
        let mut title = make_title();
        title.name = "Amber Circuit".to_string();
        title.facet = MediaFacet::Movie;
        title.year = Some(2026);
        let evidence = canonical_title_evidence(&title);

        let mismatched = crate::parse_release_metadata("Amber.Circuit.2002.1080p.WEB-DL");
        assert_eq!(mismatched.year, Some(2002));
        assert!(!parsed_release_matches_title_evidence(
            &mismatched,
            &evidence
        ));

        let mut matching = mismatched.clone();
        matching.year = Some(2026);
        assert!(parsed_release_matches_title_evidence(&matching, &evidence));

        let mut missing_year = mismatched;
        missing_year.year = None;
        assert!(parsed_release_matches_title_evidence(
            &missing_year,
            &evidence
        ));
    }

    #[test]
    fn automatic_text_candidate_with_mismatched_year_is_not_eligible() {
        let mut title = make_title();
        title.name = "Amber Circuit".to_string();
        title.facet = MediaFacet::Movie;
        title.year = Some(2026);
        let candidate = make_candidate("Amber.Circuit.2002.1080p.WEB-DL", None);
        let subject = ResolvedReleaseSearchSubject {
            title_id: title.id.clone(),
            title_quality_profile_id: title.options.quality_profile_id.clone(),
            title_evidence: canonical_title_evidence(&title),
            queries: vec!["Amber Circuit 2026".to_string()],
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            anidb_id: None,
            mal_id: None,
            category: title.facet.as_str().to_string(),
            owner_facet: title.facet.clone(),
            search_facet: title.facet.clone(),
            id_search_facet: None,
            newznab_categories: Vec::new(),
            runtime_minutes: title.runtime_minutes,
            season: None,
            episode: None,
            numbering_context: crate::IndexerSearchNumberingContext::default(),
            absolute_episode: None,
            subject_kind: ReleaseSearchSubjectKind::Title,
            submission_scope: SubmissionScope::Title,
            pre_release: false,
            episode_search_not_before: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };

        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::TitleYearMismatch
        );
    }

    /// A torrent candidate from `indexer` reporting `seeders`.
    fn torrent_candidate(
        release_title: &str,
        indexer: &str,
        seeders: Option<i64>,
    ) -> IndexerSearchResult {
        let mut candidate = make_candidate(release_title, None);
        candidate.indexer_id = Some(indexer.to_string());
        candidate.source_kind = Some(DownloadSourceKind::MagnetUri);
        if let Some(seeders) = seeders {
            candidate
                .extra
                .insert("seeders".to_string(), serde_json::json!(seeders));
        }
        candidate
    }

    #[test]
    fn a_dead_torrent_reports_minimum_seeders_without_being_recorded() {
        let mut title = make_title();
        title.name = "Amber Circuit".to_string();
        title.facet = MediaFacet::Movie;
        title.year = Some(2001);
        let subject = ResolvedReleaseSearchSubject {
            title_id: title.id.clone(),
            title_quality_profile_id: title.options.quality_profile_id.clone(),
            title_evidence: canonical_title_evidence(&title),
            queries: vec![title.name.clone()],
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            anidb_id: None,
            mal_id: None,
            category: title.facet.as_str().to_string(),
            owner_facet: title.facet.clone(),
            search_facet: title.facet.clone(),
            id_search_facet: None,
            newznab_categories: Vec::new(),
            runtime_minutes: title.runtime_minutes,
            season: None,
            episode: None,
            numbering_context: crate::IndexerSearchNumberingContext::default(),
            absolute_episode: None,
            subject_kind: ReleaseSearchSubjectKind::Title,
            submission_scope: SubmissionScope::Title,
            pre_release: false,
            episode_search_not_before: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let mut minimum_seeders = HashMap::new();
        minimum_seeders.insert("idx-private".to_string(), 1);
        let no_unmonitored_episodes = HashSet::new();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &minimum_seeders,
            unmonitored_episode_ids: &no_unmonitored_episodes,
        };

        let dead = torrent_candidate("Amber.Circuit.2001.1080p.WEB-DL", "idx-private", Some(0));
        assert_eq!(
            evaluate_auto_candidate(&dead, &context),
            ReleaseAutoDecisionCode::MinimumSeeders
        );
        assert!(
            !ReleaseAutoDecisionCode::MinimumSeeders.is_eligible(),
            "auto search must skip it and move to the next candidate"
        );

        // Everything below asserts the gate does not fire rather than asserting
        // eligibility: this fixture carries no quality decision, so evaluation
        // continues past this gate and stops at the quality one. What matters
        // here is that the swarm check let the candidate through.
        for (label, candidate) in [
            // Recovered swarm — nothing about the earlier rejection was
            // recorded, so the same release is judged afresh.
            (
                "recovered",
                torrent_candidate("Amber.Circuit.2001.1080p.WEB-DL", "idx-private", Some(1)),
            ),
            // An indexer with no resolved threshold.
            (
                "unthresholded indexer",
                torrent_candidate("Amber.Circuit.2001.1080p.WEB-DL", "idx-public", Some(0)),
            ),
            // An indexer that reports no seeder count at all.
            (
                "unknown count",
                torrent_candidate("Amber.Circuit.2001.1080p.WEB-DL", "idx-private", None),
            ),
        ] {
            assert_ne!(
                evaluate_auto_candidate(&candidate, &context),
                ReleaseAutoDecisionCode::MinimumSeeders,
                "{label} must not be rejected for seeders"
            );
        }
    }

    fn numbering_scoped_subject(
        title: &Title,
        season: Option<u32>,
        episode: Option<u32>,
    ) -> ResolvedReleaseSearchSubject {
        ResolvedReleaseSearchSubject {
            title_id: title.id.clone(),
            title_quality_profile_id: title.options.quality_profile_id.clone(),
            title_evidence: canonical_title_evidence(title),
            queries: vec![title.name.clone()],
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            anidb_id: None,
            mal_id: None,
            category: title.facet.as_str().to_string(),
            owner_facet: title.facet.clone(),
            search_facet: title.facet.clone(),
            id_search_facet: None,
            newznab_categories: Vec::new(),
            runtime_minutes: title.runtime_minutes,
            season,
            episode,
            numbering_context: crate::IndexerSearchNumberingContext::default(),
            absolute_episode: None,
            subject_kind: ReleaseSearchSubjectKind::Episode,
            submission_scope: SubmissionScope::Title,
            pre_release: false,
            episode_search_not_before: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn subtitle_containers_are_recognised_only_as_a_terminal_extension() {
        for subtitles_only in [
            "Quiet.Meridian.S01E01.1080p.WEB-DL-GroupTag.mks",
            "Quiet.Meridian.S01E01.1080p.WEB-DL-GroupTag.MKS",
            "Quiet.Meridian.S01E01.1080p.WEB-DL-GroupTag.srt",
            "Quiet.Meridian.S01E01.1080p.WEB-DL-GroupTag.sup",
        ] {
            assert!(
                release_title_is_subtitles_only(subtitles_only),
                "{subtitles_only} carries subtitles only"
            );
        }

        for content in [
            "Quiet.Meridian.S01E01.1080p.WEB-DL-GroupTag.mks.mkv",
            "Quiet.Meridian.S01E01.1080p.WEB-DL.[subs included]-GroupTag",
            "Quiet.Meridian.S01E01.ass.kicker.1080p.WEB-DL-GroupTag",
            "Quiet Meridian S01E01 1080p WEB-DL GroupTag",
        ] {
            assert!(
                !release_title_is_subtitles_only(content),
                "{content} is a content release"
            );
        }
    }

    #[test]
    fn a_subtitles_only_candidate_is_never_admissible() {
        let mut title = make_title();
        title.name = "Quiet Meridian".to_string();
        title.facet = MediaFacet::Series;
        title.tagged_aliases = Vec::new();
        let subject = numbering_scoped_subject(&title, Some(1), Some(1));

        let mut subtitles_only =
            make_candidate("Quiet.Meridian.S01E01.1080p.WEB-DL-GroupTag.mks", None);
        subtitles_only.quality_profile_decision = Some(allowed_quality_decision(2400));
        assert_eq!(
            decision_for(&title, &subject, &subtitles_only),
            ReleaseAutoDecisionCode::SubtitlesOnly
        );

        let mut content = make_candidate("Quiet.Meridian.S01E01.1080p.WEB-DL-GroupTag.mkv", None);
        content.quality_profile_decision = Some(allowed_quality_decision(2400));
        assert_eq!(
            decision_for(&title, &subject, &content),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    fn quillon_movie(year: i32) -> (Title, ResolvedReleaseSearchSubject) {
        let mut title = make_title();
        title.name = "Quillon".to_string();
        title.facet = MediaFacet::Movie;
        title.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
        title.tagged_aliases = Vec::new();
        title.year = Some(year);
        let mut subject = numbering_scoped_subject(&title, None, None);
        subject.subject_kind = ReleaseSearchSubjectKind::Title;
        (title, subject)
    }

    fn movie_candidate(
        subject: &ResolvedReleaseSearchSubject,
        release: &str,
    ) -> IndexerSearchResult {
        let mut candidate = make_candidate(release, None);
        candidate.parsed_release_metadata =
            Some(Box::new(crate::parse_release_metadata_for_target(
                release,
                &subject.title_evidence.parse_context,
            )));
        candidate.quality_profile_decision = Some(allowed_quality_decision(2400));
        candidate
    }

    #[test]
    fn episodic_shapes_are_told_apart_from_a_bare_number() {
        for episodic in [
            "[SynthSubs] Quillon S01 [1080p]",
            "[SynthSubs] Quillon (01-12) [1080p]",
            "Quillon.S01.1080p.BluRay.x264-SYNTH",
            "Quillon.S01E01.1080p.WEB-DL-SYNTH",
            "Quillon.S01E01E02.1080p.WEB-DL-SYNTH",
            "Quillon.S01-S03.1080p.WEB-DL-SYNTH",
        ] {
            assert!(
                release_title_is_episodic(episodic),
                "{episodic} is episodic"
            );
        }
        for single in [
            "[SynthSubs] Quillon - 01 [1080p]",
            "Quillon.2028.1080p.WEB-DL-SYNTH",
            "Quillon 2 2028 1080p BluRay x264-SYNTH",
        ] {
            assert!(
                !release_title_is_episodic(single),
                "{single} is not episodic"
            );
        }
    }

    #[test]
    fn a_movie_subject_refuses_packs_and_seasons_that_carry_its_name() {
        let (title, subject) = quillon_movie(2028);
        for release in [
            "[SynthSubs] Quillon S01 [1080p]",
            "[SynthSubs] Quillon (01-12) [1080p]",
            "Quillon.S01.1080p.BluRay.x264-SYNTH",
        ] {
            assert_eq!(
                decision_for(&title, &subject, &movie_candidate(&subject, release)),
                ReleaseAutoDecisionCode::EpisodicReleaseForMovie,
                "{release}"
            );
        }
        assert_eq!(
            decision_for(
                &title,
                &subject,
                &movie_candidate(&subject, "[SynthSubs] Quillon - 01 [1080p]")
            ),
            ReleaseAutoDecisionCode::Eligible
        );

        // A series subject reads the same pack as its own season.
        let mut series = title.clone();
        series.facet = MediaFacet::Series;
        let mut series_subject = numbering_scoped_subject(&series, Some(1), None);
        series_subject.subject_kind = ReleaseSearchSubjectKind::Title;
        assert!(
            movie_subject_refusal_unmatched(
                &movie_candidate(&series_subject, "Quillon.S01.1080p.BluRay.x264-SYNTH"),
                &series_subject
            )
            .is_none()
        );
    }

    /// A movie linked to a series, searched as a movie, the way
    /// `resolve_release_search_subject_for_series_movie` builds it.
    fn quillon_linked_movie() -> (Title, ResolvedReleaseSearchSubject) {
        let (mut title, _) = quillon_movie(2028);
        title.aliases = vec!["Brightvale - Quillon".to_string()];
        let mut subject = numbering_scoped_subject(&title, None, None);
        subject.subject_kind = ReleaseSearchSubjectKind::Title;
        subject.owner_facet = MediaFacet::Series;
        subject.id_search_facet = Some(MediaFacet::Movie);
        subject.submission_scope = SubmissionScope::SeriesMovie {
            series_movie_link_id: "link-quillon".to_string(),
        };
        (title, subject)
    }

    #[test]
    fn a_linked_movie_keeps_its_specials_and_series_named_releases() {
        let (title, subject) = quillon_linked_movie();
        for release in [
            "Quillon.S00E01.1080p.WEB-DL-SYNTH",
            "[SynthSubs] Quillon S00E01 [1080p]",
            "Brightvale - Quillon 2028 1080p WEB-DL-SYNTH",
        ] {
            let candidate = movie_candidate(&subject, release);
            assert_eq!(
                movie_subject_refusal_unmatched(&candidate, &subject),
                None,
                "{release}"
            );
            assert_eq!(
                decision_for(&title, &subject, &candidate),
                ReleaseAutoDecisionCode::Eligible,
                "{release}"
            );
        }
        // Neither movie refusal reaches a linked movie, even for a pack or
        // another year; those keep whatever the shared ladder decides.
        for release in [
            "[SynthSubs] Quillon S01 [1080p]",
            "Quillon.2000.1080p.WEB-DL-SYNTH",
        ] {
            let decision = decision_for(&title, &subject, &movie_candidate(&subject, release));
            assert!(
                !matches!(
                    decision,
                    ReleaseAutoDecisionCode::EpisodicReleaseForMovie
                        | ReleaseAutoDecisionCode::TitleYearMismatch
                ),
                "{release}: {decision:?}"
            );
        }
    }

    #[test]
    fn a_movie_subject_refuses_a_release_from_another_year() {
        let (title, subject) = quillon_movie(2028);
        for release in [
            "Quillon 2000 1080p BluRay x264-SYNTH",
            "Quillon.2000.1080p.WEB-DL.DDP5.1.H.264-SYNTH",
            "Quillon (2000) [1080p] [BluRay]",
        ] {
            let mut candidate = movie_candidate(&subject, release);
            // The year veto is identity, so it outranks the quality gate.
            candidate.quality_profile_decision = None;
            assert_eq!(
                decision_for(&title, &subject, &candidate),
                ReleaseAutoDecisionCode::TitleYearMismatch,
                "{release}"
            );
        }
        assert_eq!(
            decision_for(
                &title,
                &subject,
                &movie_candidate(&subject, "Quillon.2028.1080p.WEB-DL-SYNTH")
            ),
            ReleaseAutoDecisionCode::Eligible
        );
        // A different name stays an ordinary title mismatch.
        assert_eq!(
            decision_for(
                &title,
                &subject,
                &movie_candidate(&subject, "Brasswing.2000.1080p.WEB-DL-SYNTH")
            ),
            ReleaseAutoDecisionCode::TitleMismatch
        );
    }

    #[test]
    fn an_alias_year_keeps_a_movie_release_from_the_year_veto() {
        let (mut title, _) = quillon_movie(2028);
        title.aliases = vec!["Quillon Reborn (2000)".to_string()];
        let mut subject = numbering_scoped_subject(&title, None, None);
        subject.subject_kind = ReleaseSearchSubjectKind::Title;
        assert_eq!(
            subject
                .title_evidence
                .alias_release_years
                .get("quillon reborn 2000"),
            Some(&2000),
            "the alias carries its year"
        );
        assert_ne!(
            decision_for(
                &title,
                &subject,
                &movie_candidate(&subject, "Quillon.Reborn.2000.1080p.WEB-DL-SYNTH")
            ),
            ReleaseAutoDecisionCode::TitleYearMismatch
        );
        // The year alias is no evidence for the bare name.
        assert_eq!(
            decision_for(
                &title,
                &subject,
                &movie_candidate(&subject, "Quillon.2000.1080p.WEB-DL-SYNTH")
            ),
            ReleaseAutoDecisionCode::TitleYearMismatch
        );
    }

    #[test]
    fn the_new_movie_refusals_round_trip_and_outrank_availability() {
        for code in [
            ReleaseAutoDecisionCode::EpisodicReleaseForMovie,
            ReleaseAutoDecisionCode::TitleYearMismatch,
        ] {
            assert_eq!(ReleaseAutoDecisionCode::parse(code.as_str()), Some(code));
            assert!(code.is_identity_refusal());
        }
        assert!(!ReleaseAutoDecisionCode::QualityBlocked.is_identity_refusal());
        assert!(!ReleaseAutoDecisionCode::Eligible.is_identity_refusal());
    }

    fn single_episode_decision(
        release: &str,
        wanted_episode: u32,
        coverage_scope: Option<SubmissionScope>,
        user_invoked: bool,
    ) -> ReleaseAutoDecisionCode {
        single_episode_decision_with_pack_minimum(
            release,
            wanted_episode,
            coverage_scope,
            user_invoked,
            None,
        )
    }

    fn single_episode_decision_with_pack_minimum(
        release: &str,
        wanted_episode: u32,
        coverage_scope: Option<SubmissionScope>,
        user_invoked: bool,
        min_missing_episodes_for_pack: Option<u32>,
    ) -> ReleaseAutoDecisionCode {
        let mut title = make_title();
        title.name = "Synthetic Show".to_string();
        title.facet = MediaFacet::Series;
        title.library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
        title.tagged_aliases = Vec::new();
        title.year = None;
        let mut subject = numbering_scoped_subject(&title, Some(1), Some(wanted_episode));
        subject.submission_scope = SubmissionScope::Episode {
            episode_id: format!("ep-{wanted_episode}"),
        };
        let mut candidate = make_candidate(release, None);
        candidate.parsed_release_metadata =
            Some(Box::new(crate::parse_release_metadata_for_target(
                release,
                &subject.title_evidence.parse_context,
            )));
        candidate.quality_profile_decision = Some(allowed_quality_decision(2400));
        candidate.coverage_scope = coverage_scope;
        let mut profile = QualityProfile::default();
        profile.criteria.min_missing_episodes_for_pack = min_missing_episodes_for_pack;
        let thresholds = AcquisitionThresholds::for_profile(&profile.criteria);
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };
        evaluate_auto_candidate(&candidate, &context)
    }

    #[test]
    fn a_pack_minimum_of_one_lets_a_single_episode_search_take_a_pack() {
        let release = "Synthetic.Show.S01E01-E03.1080p.WEB-DL-SYNTH";
        let triple = Some(SubmissionScope::EpisodeSet {
            episode_ids: vec!["ep-1".into(), "ep-2".into(), "ep-3".into()],
        });
        let season = Some(SubmissionScope::Collection {
            collection_id: "season-1".to_string(),
        });
        // Unset and the stored default both refuse, as before the setting.
        for minimum in [None, Some(2), Some(5)] {
            assert_eq!(
                single_episode_decision_with_pack_minimum(
                    release,
                    1,
                    triple.clone(),
                    false,
                    minimum
                ),
                ReleaseAutoDecisionCode::PackForSingleEpisode,
                "minimum {minimum:?}"
            );
        }
        assert_eq!(
            single_episode_decision_with_pack_minimum(release, 1, triple.clone(), false, Some(1)),
            ReleaseAutoDecisionCode::Eligible,
        );
        assert_eq!(
            single_episode_decision_with_pack_minimum(
                "Synthetic.Show.S01.1080p.WEB-DL-SYNTH",
                1,
                season,
                false,
                Some(1)
            ),
            ReleaseAutoDecisionCode::Eligible,
        );
        // The identity checks ahead of the pack gate still decide.
        let foreign = "Another.Show.S01E01-E03.1080p.WEB-DL-SYNTH";
        assert_eq!(
            single_episode_decision_with_pack_minimum(foreign, 1, triple.clone(), false, Some(1)),
            single_episode_decision_with_pack_minimum(foreign, 1, triple.clone(), false, None),
        );
        assert_ne!(
            single_episode_decision_with_pack_minimum(foreign, 1, triple.clone(), false, Some(1)),
            ReleaseAutoDecisionCode::Eligible,
        );
        assert_eq!(
            single_episode_decision_with_pack_minimum(release, 7, triple, false, Some(1)),
            ReleaseAutoDecisionCode::EpisodeMismatch,
        );
    }

    #[test]
    fn an_automatic_single_episode_search_does_not_take_packs() {
        let long_run = "Synthetic.Show.S01E01-240.1080p.WEB-DL-SYNTH";
        assert_eq!(
            single_episode_decision(long_run, 1, None, false),
            ReleaseAutoDecisionCode::PackForSingleEpisode,
            "{long_run}"
        );
        let season_range = "Synthetic Show S01 [25-48] [1080p]";
        assert_eq!(
            single_episode_decision(season_range, 30, None, false),
            ReleaseAutoDecisionCode::PackForSingleEpisode,
            "{season_range}"
        );
        let resolved_season = SubmissionScope::Collection {
            collection_id: "season-1".to_string(),
        };
        assert_eq!(
            single_episode_decision(
                "Synthetic.Show.S01.1080p.WEB-DL-SYNTH",
                1,
                Some(resolved_season.clone()),
                false
            ),
            ReleaseAutoDecisionCode::PackForSingleEpisode
        );
        let triple = SubmissionScope::EpisodeSet {
            episode_ids: vec!["ep-1".into(), "ep-2".into(), "ep-3".into()],
        };
        assert_eq!(
            single_episode_decision(
                "Synthetic.Show.S01E01-E03.1080p.WEB-DL-SYNTH",
                1,
                Some(triple),
                false
            ),
            ReleaseAutoDecisionCode::PackForSingleEpisode
        );
    }

    #[test]
    fn a_single_episode_search_still_takes_its_episode_or_a_double_holding_it() {
        assert_eq!(
            single_episode_decision("Synthetic.Show.S01E01.1080p.WEB-DL-SYNTH", 1, None, false),
            ReleaseAutoDecisionCode::Eligible
        );
        let double = SubmissionScope::EpisodeSet {
            episode_ids: vec!["ep-1".into(), "ep-2".into()],
        };
        assert_eq!(
            single_episode_decision(
                "Synthetic.Show.S01E01E02.1080p.WEB-DL-SYNTH",
                1,
                Some(double),
                false
            ),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    #[test]
    fn an_operator_started_episode_search_may_take_a_pack() {
        let resolved_season = SubmissionScope::Collection {
            collection_id: "season-1".to_string(),
        };
        assert_ne!(
            single_episode_decision(
                "Synthetic.Show.S01.1080p.WEB-DL-SYNTH",
                1,
                Some(resolved_season),
                true
            ),
            ReleaseAutoDecisionCode::PackForSingleEpisode
        );
        assert_eq!(
            ReleaseAutoDecisionCode::parse(ReleaseAutoDecisionCode::PackForSingleEpisode.as_str()),
            Some(ReleaseAutoDecisionCode::PackForSingleEpisode)
        );
    }

    #[test]
    fn episode_subject_rejects_candidates_without_episode_identity() {
        // Bare-title junk for a generic name ("Pals") carries neither a
        // contradicting year nor episode numbering — the movie-shaped parse is
        // the only signal, and an episode-scoped subject must refuse it.
        let mut title = make_title();
        title.name = "Pals".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(1994);
        let subject = numbering_scoped_subject(&title, Some(9), Some(23));
        let candidate = make_candidate("Pals.1080p.BluRay.x264-GRP", None);
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };

        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::EpisodeMismatch
        );
    }

    #[test]
    fn episode_subject_rejects_contradicting_season_numbering() {
        let mut title = make_title();
        title.name = "Pals".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(1994);
        let subject = numbering_scoped_subject(&title, Some(9), Some(23));
        let candidate = make_candidate("Pals.S05E01.1080p.WEB-DL", None);
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };

        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::EpisodeMismatch
        );
    }

    fn specials_wanted_item(
        title: &Title,
        season: &str,
        episode_number: &str,
    ) -> (crate::AcquisitionScopeState, Episode) {
        let episode = Episode {
            layout: None,
            id: "episode-special".into(),
            title_id: title.id.clone(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Special,
            episode_number: Some(episode_number.into()),
            season_number: Some(season.into()),
            episode_label: None,
            title: Some("Quiet Harbor: Graduation".into()),
            air_date: Some("2024-05-01".into()),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let item = crate::AcquisitionScopeState {
            id: "wanted-1".into(),
            title_id: title.id.clone(),
            title_name: Some(title.name.clone()),
            title_slug: None,
            title_facet: Some(title.facet.as_str().to_string()),
            library_id: Some(title.library_id.clone()),
            library_name: None,
            library_slug: None,
            episode_id: Some(episode.id.clone()),
            collection_id: None,
            series_movie_link_id: None,
            season_number: episode.season_number.clone(),
            episode_number: episode.episode_number.clone(),
            media_type: "episode".into(),
            last_search_at: None,
            status: crate::AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: String::new(),
            updated_at: String::new(),
        };
        (item, episode)
    }

    #[test]
    fn the_search_absolute_scale_reads_the_catalog_only_for_anime_it_cannot_settle() {
        use scryer_domain::AbsoluteScale;
        let anime = make_title();
        let (_, mut episode) = specials_wanted_item(&anime, "1", "51");
        episode.absolute_number = Some("53".into());

        // An anime episode without a contiguous number cannot settle the
        // title's scale: another episode may carry one, so the catalog is read.
        assert_eq!(
            absolute_scale_known_without_lookup(&anime, Some(&episode)),
            None
        );
        assert_eq!(absolute_scale_known_without_lookup(&anime, None), None);

        // One contiguous episode puts the whole title on the contiguous scale.
        episode.contiguous_absolute_number = Some(51);
        assert_eq!(
            absolute_scale_known_without_lookup(&anime, Some(&episode)),
            Some(AbsoluteScale::Contiguous)
        );

        // Every other facet keeps the raw scale without a catalog read.
        let mut series = make_title();
        series.facet = MediaFacet::Series;
        episode.contiguous_absolute_number = None;
        assert_eq!(
            absolute_scale_known_without_lookup(&series, Some(&episode)),
            Some(AbsoluteScale::Raw)
        );
        assert_eq!(
            absolute_scale_known_without_lookup(&series, None),
            Some(AbsoluteScale::Raw)
        );
        let mut movie = make_title();
        movie.facet = MediaFacet::Movie;
        assert_eq!(
            absolute_scale_known_without_lookup(&movie, None),
            Some(AbsoluteScale::Raw)
        );
    }

    /// The source of the regression: the specials season used to be folded into
    /// "no season" here, which is what left the acceptance veto with nothing to
    /// compare a season-1 release against.
    #[test]
    fn a_season_zero_wanted_item_reports_season_zero() {
        let mut title = make_title();
        title.name = "Quiet Harbor".to_string();
        title.facet = MediaFacet::Anime;
        let (item, episode) = specials_wanted_item(&title, "0", "2");

        let result = build_search_queries(
            &title,
            &item,
            Some(&episode),
            &crate::FacetRegistry::new(),
            None,
            scryer_domain::AbsoluteScale::Raw,
            None,
        );

        assert_eq!(result.season, Some(0));
        assert_eq!(result.episode, Some(2));
        assert!(
            !result
                .queries
                .iter()
                .any(|query| query.contains("S00E02") || query.contains("S00")),
            "season 0 must not shape an S00 query: {:?}",
            result.queries
        );
    }

    /// A regular season is unchanged by that: it still reports its own number
    /// and still shapes the `SxxEyy` queries.
    #[test]
    fn a_regular_wanted_item_still_reports_its_own_season() {
        let mut title = make_title();
        title.name = "Quiet Harbor".to_string();
        title.facet = MediaFacet::Anime;
        let (item, episode) = specials_wanted_item(&title, "2", "3");

        let result = build_search_queries(
            &title,
            &item,
            Some(&episode),
            &crate::FacetRegistry::new(),
            None,
            scryer_domain::AbsoluteScale::Raw,
            None,
        );

        assert_eq!(result.season, Some(2));
        assert_eq!(result.episode, Some(3));
        assert!(
            result.queries.iter().any(|query| query.contains("S02E03")),
            "a regular season still shapes an SxxEyy query: {:?}",
            result.queries
        );
    }

    /// The specials regression. A season-0 wanted item used to reach the
    /// acceptance layer with no expected season at all, so a regular S01E02
    /// release satisfied it on the episode number alone and the film was
    /// imported against the wrong scope.
    #[test]
    fn a_specials_season_subject_rejects_a_regular_season_release() {
        let mut title = make_title();
        title.name = "Quiet Harbor".to_string();
        title.facet = MediaFacet::Anime;
        title.tagged_aliases = Vec::new();
        let subject = numbering_scoped_subject(&title, Some(0), Some(2));

        let mut candidate = make_candidate("Quiet.Harbor.S01E02.1080p.WEB-DL-GroupTag.mkv", None);
        candidate.quality_profile_decision = Some(allowed_quality_decision(2400));

        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::EpisodeMismatch
        );
    }

    /// The other half of the same gate. A specials subject that carries no
    /// episode number of its own must not start vetoing the unnumbered release
    /// names specials actually ship under — that pairing stays with the
    /// coverage resolver, exactly as it did before the season became known.
    #[test]
    fn a_specials_subject_without_an_episode_number_leaves_unnumbered_releases_alone() {
        let mut title = make_title();
        title.name = "Quiet Harbor".to_string();
        title.facet = MediaFacet::Anime;
        title.tagged_aliases = Vec::new();
        let subject = numbering_scoped_subject(&title, Some(0), None);

        let unnumbered = make_candidate("Quiet.Harbor.Graduation.1080p.BluRay-GroupTag.mkv", None);
        assert!(
            unnumbered
                .parsed_release_metadata
                .as_ref()
                .is_some_and(|parsed| parsed.episode.is_none()),
            "fixture must model a release that asserts no numbering"
        );
        assert!(
            !candidate_numbering_contradicts_subject(&unnumbered, &subject),
            "a release that asserts no numbering must not be vetoed for a special"
        );

        let regular_season = make_candidate("Quiet.Harbor.S01E02.1080p.WEB-DL-GroupTag.mkv", None);
        assert!(
            candidate_numbering_contradicts_subject(&regular_season, &subject),
            "a season-1 release cannot satisfy a season-0 scope"
        );
    }

    #[test]
    fn episode_subject_accepts_matching_numbering() {
        // A real multi-episode release (Pals.S09E23E24) agrees on season
        // and contains the wanted episode; it must clear the numbering gate
        // and fall through to the quality decision (absent here → blocked).
        let mut title = make_title();
        title.name = "Pals".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(1994);
        let subject = numbering_scoped_subject(&title, Some(9), Some(23));
        let candidate = make_candidate("Pals.S09E23E24.1080p.BluRay.x264-TENEIGHTY", None);
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };

        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    #[test]
    fn pals_year_bearing_junk_is_vetoed_but_bare_releases_match() {
        // Pins the intent of the year veto: wrong-property junk that carries
        // its own year from well before the series began (a same-name twin)
        // must never match the 2010 series, while the real scene releases —
        // which are bare-titled — must keep matching.
        let mut title = make_title();
        title.name = "Pals".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(2010);
        let evidence = canonical_title_evidence(&title);

        let mut junk = crate::parse_release_metadata("Pals.S01E01.1080p.WEB-DL");
        junk.year = Some(2002);
        assert!(!parsed_release_matches_title_evidence(&junk, &evidence));

        let legit =
            crate::parse_release_metadata("Pals.S09E23E24.1080p.NF.WEB-DL.DDP5.1.x264-PRAGMA");
        assert_eq!(legit.year, None);
        assert!(parsed_release_matches_title_evidence(&legit, &evidence));
    }

    #[test]
    fn generic_alias_does_not_support_a_conflicting_release_year() {
        let mut title = make_title();
        title.name = "Fixture Sitcom".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(2016);
        title.aliases = vec!["Fixture Sitcom 2002 Archive".to_string()];
        title.tagged_aliases = vec![TaggedAlias {
            name: "Fixture Sitcom Television Series".to_string(),
            language: "eng".to_string(),
            country: None,
        }];
        let evidence = canonical_title_evidence(&title);

        assert!(evidence.episode_release_years.is_empty());
        assert!(evidence.alias_release_years.is_empty());
        let conflicting = crate::parse_release_metadata(
            "Fixture.Sitcom.2002.S01E03.1080p.WEB-DL.DDP5.1.H.264-GRP",
        );
        assert_eq!(conflicting.year, Some(2002));
        assert!(!parsed_release_matches_title_evidence(
            &conflicting,
            &evidence
        ));
    }

    #[test]
    fn year_bearing_alias_supports_anime_continuation_release_year() {
        let mut title = make_title();
        title.name = "Fixture Anime".to_string();
        title.facet = MediaFacet::Anime;
        title.year = Some(2004);
        title.aliases = vec!["Fixture Anime Continuation (2023)".to_string()];
        title.tagged_aliases.clear();
        let evidence = canonical_title_evidence(&title);

        assert_eq!(
            evidence
                .alias_release_years
                .get("fixture anime continuation 2023"),
            Some(&2023)
        );
        let continuation = crate::parse_release_metadata(
            "Fixture.Anime.Continuation.2023.S17E03.1080p.WEB-DL-GRP",
        );
        assert_eq!(continuation.year, Some(2023));
        assert!(parsed_release_matches_title_evidence(
            &continuation,
            &evidence
        ));
    }

    #[test]
    fn unmatched_year_bearing_alias_does_not_support_the_canonical_title() {
        let mut title = make_title();
        title.name = "Synthetic Root".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(2004);
        title.aliases = vec!["Synthetic Continuation (1995)".to_string()];
        title.tagged_aliases.clear();
        let evidence = canonical_title_evidence(&title);
        let release = crate::parse_release_metadata("Synthetic.Root.1995.S02E03.1080p.WEB-DL-GRP");

        assert!(!parsed_release_matches_title_evidence(&release, &evidence));
    }

    #[test]
    fn requested_episode_air_year_supports_a_continuation_release_year() {
        let mut title = make_title();
        title.name = "Synthetic Continuation".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(2004);
        title.aliases.clear();
        title.tagged_aliases.clear();
        let episode = Episode {
            layout: None,
            id: "episode-1".into(),
            title_id: title.id.clone(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some("3".into()),
            season_number: Some("2".into()),
            episode_label: None,
            title: None,
            air_date: Some("2023-07-01".into()),
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        };
        let evidence = canonical_title_evidence_for_episode(&title, Some(&episode));
        let release =
            crate::parse_release_metadata("Synthetic.Continuation.2023.S02E03.1080p.WEB-DL-GRP");

        assert!(evidence.episode_release_years.contains(&2023));
        assert!(parsed_release_matches_title_evidence(&release, &evidence));
    }

    #[test]
    fn a_season_one_name_dated_past_the_last_air_year_is_a_remake() {
        let mut title = make_title();
        title.name = "Lantern Wharf".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(2005);
        title.aliases.clear();
        title.tagged_aliases.clear();
        let mut evidence = canonical_title_evidence(&title);
        let matches = |name: &str, evidence: &CanonicalTitleEvidence| {
            parsed_release_matches_title_evidence(&crate::parse_release_metadata(name), evidence)
        };

        // No air years on file: the title's own year closes the window.
        assert!(!matches(
            "Lantern.Wharf.2018.S01E01.1080p.WEB-DL-GRP",
            &evidence
        ));
        assert!(matches(
            "Lantern.Wharf.2018.S02E03.1080p.WEB-DL-GRP",
            &evidence
        ));
        assert!(matches(
            "Lantern.Wharf.2006.S01E01.1080p.WEB-DL-GRP",
            &evidence
        ));

        evidence.episode_release_years = (2005..=2010).collect();
        assert!(!matches(
            "Lantern.Wharf.2018.S01E01.1080p.WEB-DL-GRP",
            &evidence
        ));
        assert!(matches(
            "Lantern.Wharf.2018.S02E03.1080p.WEB-DL-GRP",
            &evidence
        ));
        assert!(matches(
            "Lantern.Wharf.2011.S01E01.1080p.WEB-DL-GRP",
            &evidence
        ));
        assert!(!matches(
            "Lantern.Wharf.2024.S01E01.1080p.WEB-DL-GRP",
            &evidence
        ));
    }

    // ── Identity ambiguity and required disambiguators ──────────────────────

    /// The incident pair: a live-action `Tide Chart` (2023, series) and the
    /// anime `Tide Chart` (1999) in the same library, both claiming the bare
    /// canonical key `tide chart`. `aliases` is applied to the live-action title
    /// so a unique-alias hit can be exercised.
    fn tide_chart_library(aliases: Vec<String>) -> (Title, Vec<Title>) {
        let mut live_action = make_title();
        live_action.id = "title-tide-chart-live".to_string();
        live_action.name = "Tide Chart".to_string();
        live_action.facet = MediaFacet::Series;
        live_action.year = Some(2023);
        live_action.aliases = aliases;
        live_action.tagged_aliases = Vec::new();

        let mut anime = make_title();
        anime.id = "title-tide-chart-anime".to_string();
        anime.name = "Tide Chart".to_string();
        anime.facet = MediaFacet::Anime;
        anime.year = Some(1999);
        anime.aliases = Vec::new();
        anime.tagged_aliases = Vec::new();

        let library = vec![live_action.clone(), anime];
        (live_action, library)
    }

    /// Tier 0 ambiguity exactly as the acquisition paths derive it: from the
    /// monitored-title index over the library, with no schema or SMG input.
    async fn library_local_ambiguity(subject: &Title, library: &[Title]) -> TitleIdentityAmbiguity {
        let matcher =
            crate::import_title_resolution::MonitoredTitleMatcher::over_titles(library.to_vec());
        matcher
            .identity_ambiguity(subject)
            .await
            .expect("identity ambiguity")
    }

    async fn ambiguous_episode_subject(
        title: &Title,
        library: &[Title],
        season: Option<u32>,
        episode: Option<u32>,
    ) -> ResolvedReleaseSearchSubject {
        let mut subject = numbering_scoped_subject(title, season, episode);
        subject.title_evidence = subject
            .title_evidence
            .with_ambiguity(library_local_ambiguity(title, library).await);
        subject
    }

    fn decision_for(
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        candidate: &IndexerSearchResult,
    ) -> ReleaseAutoDecisionCode {
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title,
            subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };
        evaluate_auto_candidate(candidate, &context)
    }

    #[test]
    fn issue_427_automatic_episode_acquisition_obeys_pre_air_window() {
        let mut title = make_title();
        title.name = "Example Show".into();
        title.facet = MediaFacet::Series;
        title.year = Some(2026);
        title.aliases.clear();
        title.tagged_aliases.clear();
        let mut subject = numbering_scoped_subject(&title, Some(1), Some(1));
        subject.submission_scope = SubmissionScope::Episode {
            episode_id: "episode-1".into(),
        };
        let mut candidate = make_candidate(
            "EXAMPLE.SHOW.S01E01.Pilot.1080p.BluRay.REMUX.AVC.DTS-HD.MA.5.1-GROUP",
            None,
        );
        candidate.quality_profile_decision = Some(allowed_quality_decision(895));
        let now = DateTime::parse_from_rfc3339("2026-11-04T08:19:43Z")
            .expect("fixture time")
            .with_timezone(&Utc);
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let admission = empty_admission();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let minimum_seeders = HashMap::new();
        let unmonitored_episode_ids = HashSet::new();

        // The window opens exactly EPISODE_PRE_AIR_WINDOW_HOURS before air.
        let opens_now =
            now + chrono::Duration::hours(crate::acquisition::policy::EPISODE_PRE_AIR_WINDOW_HOURS);
        let at = |offset_seconds: i64| {
            (opens_now + chrono::Duration::seconds(offset_seconds))
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
        };
        for (air_date, blocked) in [
            (Some("2026-11-23".to_string()), true),
            (Some(at(1)), true),
            (Some(at(0)), false),
            (Some(at(-1)), false),
            (Some("2026-11-03".to_string()), false),
            (None, false),
            (Some("unknown".to_string()), false),
        ] {
            let air_date = air_date.as_deref();
            subject.episode_search_not_before =
                crate::acquisition_policy::episode_search_not_before(air_date);
            for is_rss_lane in [true, false] {
                for user_invoked in [false, true] {
                    let context = AutoCandidateEvaluationContext {
                        title: &title,
                        subject: &subject,
                        admission: &admission,
                        profile: &profile,
                        thresholds: &thresholds,
                        incumbent_at_cutoff: false,
                        is_rss_lane,
                        user_invoked,
                        oldest_overlapping_pending_published_at: None,
                        now: &now,
                        dl_snapshot: None,
                        db_blocklist: &db_blocklist,
                        existing_files: &[],
                        delay_profiles: &[],
                        failed_routes: None,
                        minimum_seeders: &minimum_seeders,
                        unmonitored_episode_ids: &unmonitored_episode_ids,
                    };
                    assert_eq!(
                        evaluate_auto_candidate(&candidate, &context),
                        if blocked && !user_invoked {
                            ReleaseAutoDecisionCode::EpisodeAvailabilityBlocked
                        } else {
                            ReleaseAutoDecisionCode::Eligible
                        },
                        "{air_date:?}, rss={is_rss_lane}, manual={user_invoked}",
                    );
                }
            }
        }
        let code = ReleaseAutoDecisionCode::EpisodeAvailabilityBlocked;
        assert_eq!(ReleaseAutoDecisionCode::parse(code.as_str()), Some(code));
    }

    #[test]
    fn numbered_episode_completion_title_is_not_rejected_as_an_unresolved_pack() {
        let title = make_title();
        let subject = numbering_scoped_subject(&title, Some(1), Some(1));
        let mut candidate = make_candidate(
            &format!("{}.S01E01.The.Complete.Series.1080p.WEB-DL", title.name),
            None,
        );
        candidate.parsed_release_metadata = Some(Box::new(
            crate::analyze_release_for_target(
                &candidate.title,
                &subject.title_evidence.parse_context,
            )
            .best_candidate()
            .expect("numbered episode")
            .projected
            .clone(),
        ));
        // The fixture has no quality admission decision. It must reach that
        // gate instead of rejecting a supported identity because of its title.
        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked,
        );
        assert!(!candidate_numbering_contradicts_subject(
            &candidate, &subject
        ));
    }

    #[test]
    fn unresolved_pack_scope_cannot_use_a_matching_title_fallback() {
        let title = make_title();
        let subject = numbering_scoped_subject(&title, None, None);
        let mut candidate = make_candidate(&format!("{}.1080p.WEB-DL", title.name), None);
        let parsed = candidate
            .parsed_release_metadata
            .as_mut()
            .expect("parsed metadata");
        parsed.episode = None;
        parsed.disposition = ParseDisposition::Unparseable;
        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked
        );
        candidate
            .parsed_release_metadata
            .as_mut()
            .unwrap()
            .parse_hints
            .push("identity:unresolved_pack_scope".into());
        assert_eq!(
            decision_for(&title, &subject, &candidate).as_str(),
            "numbering_pack_unresolved"
        );
    }

    #[test]
    fn unnamed_special_without_a_pack_claim_keeps_its_title_fallback() {
        let title = make_title();
        let subject = numbering_scoped_subject(&title, Some(0), None);
        let mut candidate = make_candidate(&format!("{}.1080p.WEB-DL", title.name), None);
        let parsed = candidate
            .parsed_release_metadata
            .as_mut()
            .expect("parsed metadata");
        parsed.episode = None;
        parsed.disposition = ParseDisposition::Unparseable;
        assert!(!candidate_numbering_contradicts_subject(
            &candidate, &subject
        ));
        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    #[tokio::test]
    async fn library_local_collision_flags_shared_bare_key() {
        let (live_action, library) = tide_chart_library(vec!["Tide Chart Live Action".to_string()]);
        let ambiguity = library_local_ambiguity(&live_action, &library).await;

        assert!(ambiguity.requires_disambiguator());
        assert_eq!(ambiguity.shared_lookup_keys, vec!["tide chart".to_string()]);
        assert!(!ambiguity.key_is_unique_to_title("tide chart"));
        assert!(ambiguity.key_is_unique_to_title("tide chart live action"));
    }

    #[tokio::test]
    async fn an_apostrophe_free_key_is_shared_when_its_name_is() {
        let (mut live_action, mut library) = tide_chart_library(Vec::new());
        for title in library.iter_mut() {
            title.name = "Keeper's Tide".into();
        }
        live_action.name = "Keeper's Tide".into();
        let ambiguity = library_local_ambiguity(&live_action, &library).await;
        assert!(!ambiguity.key_is_unique_to_title("keeper s tide"));
        assert!(!ambiguity.key_is_unique_to_title("keepers tide"));

        let subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        let candidate = make_candidate("Keepers.Tide.S02E01.1080p.WEB-DL.x264-GRP", None);
        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::AmbiguousIdentity
        );
    }

    #[tokio::test]
    async fn ambiguous_title_rejects_bare_candidate_without_disambiguator() {
        // The driving incident: a bare `Tide.Chart.S02E01` names both library
        // titles equally well, so it is not identity evidence for either.
        let (live_action, library) = tide_chart_library(Vec::new());
        let subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        let candidate = make_candidate("Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP", None);

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::AmbiguousIdentity
        );
    }

    #[tokio::test]
    async fn ambiguous_title_accepts_year_disambiguator() {
        // The release carries the live-action title's year, so it names one of
        // the two colliding titles and clears the identity gate.
        let (live_action, library) = tide_chart_library(Vec::new());
        let subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        let candidate = make_candidate("Tide.Chart.2023.S02E01.1080p.WEB-DL.x264-GRP", None);

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    #[tokio::test]
    async fn ambiguous_title_accepts_unique_alias_disambiguator() {
        // The matched key is an alias only the live-action title claims.
        let (live_action, library) = tide_chart_library(vec!["Tide Chart Live Action".to_string()]);
        let subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        let candidate = make_candidate("Tide.Chart.Live.Action.S02E01.1080p.WEB-DL.x264-GRP", None);

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    #[tokio::test]
    async fn ambiguous_title_rejects_upstream_provenance_without_release_id() {
        let (live_action, library) = tide_chart_library(Vec::new());
        let subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        let candidate = make_candidate(
            "Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP",
            Some(ReleaseCandidateProvenance {
                search_subject_kind: ReleaseSearchSubjectKind::Episode,
                strategy_kind: ReleaseStrategyKind::IdBacked,
                title_validated_upstream: true,
            }),
        );

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::AmbiguousIdentity
        );
    }

    fn year_qualified_tide_chart() -> Title {
        let mut title = make_title();
        title.id = "title-tide-chart-live".to_string();
        title.name = "Tide Chart (2023)".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(2023);
        title.external_ids = vec![
            ExternalId::new("tvdb".to_string(), "392276".to_string()),
            ExternalId::new("tmdb".to_string(), "111110".to_string()),
        ];
        title
    }

    #[test]
    fn year_qualified_title_is_ambiguous_without_a_local_collider() {
        let live_action = year_qualified_tide_chart();
        let subject = numbering_scoped_subject(&live_action, Some(2), Some(7));
        let candidate = make_candidate("Tide.Chart.S02E07.1080p.WEB-DL.x264-GRP", None);

        assert!(subject.title_evidence.ambiguity.requires_disambiguator());
        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::AmbiguousIdentity
        );
    }

    #[test]
    fn year_qualified_title_accepts_positive_identity_evidence() {
        let mut live_action = year_qualified_tide_chart();
        live_action.aliases = vec!["Tide Chart Live Action".to_string()];
        let mut subject = numbering_scoped_subject(&live_action, Some(2), Some(7));
        subject.tvdb_id = Some("392276".to_string());
        subject.tmdb_id = Some("111110".to_string());

        let by_year = make_candidate("Tide.Chart.2023.S02E07.1080p.WEB-DL.x264-GRP", None);
        assert_eq!(
            decision_for(&live_action, &subject, &by_year),
            ReleaseAutoDecisionCode::QualityBlocked
        );

        let by_alias = make_candidate("Tide.Chart.Live.Action.S02E07.1080p.WEB-DL.x264-GRP", None);
        assert_eq!(
            decision_for(&live_action, &subject, &by_alias),
            ReleaseAutoDecisionCode::QualityBlocked
        );

        let mut by_id = make_candidate("Tide.Chart.S02E07.1080p.WEB-DL.x264-GRP", None);
        by_id.response_attributes.tvdb_id = Some("392276".to_string());
        assert_eq!(
            decision_for(&live_action, &subject, &by_id),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    #[test]
    fn ordinary_title_year_metadata_does_not_require_release_year() {
        let mut pals = make_title();
        pals.name = "Pals".to_string();
        pals.year = Some(1994);

        assert!(
            !canonical_title_evidence(&pals)
                .ambiguity
                .requires_disambiguator()
        );
    }

    #[test]
    fn conflicting_response_id_is_advisory_when_another_id_agrees() {
        let live_action = year_qualified_tide_chart();
        let mut subject = numbering_scoped_subject(&live_action, Some(2), Some(7));
        subject.tvdb_id = Some("392276".to_string());
        subject.tmdb_id = Some("111110".to_string());
        let mut candidate = make_candidate("Tide.Chart.S02E07.1080p.WEB-DL.x264-GRP", None);
        candidate.response_attributes.tvdb_id = Some("392276".to_string());
        candidate.response_attributes.tmdb_id = Some("999999".to_string());

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked,
            "stale advisory metadata must not veto an otherwise valid title match"
        );
        assert_eq!(
            candidate_external_id_agreement(&candidate, &subject),
            Some(true),
            "the agreeing TVDB id remains positive disambiguating evidence"
        );

        annotate_external_id_diagnostics(&mut candidate, &subject);
        assert_eq!(
            candidate.extra.get(EXTERNAL_ID_CONFLICTS_EXTRA_KEY),
            Some(&serde_json::json!([{
                "kind": "tmdb",
                "expected": "111110",
                "actual": "999999",
            }])),
            "the advisory conflict remains visible for diagnostics"
        );

        candidate.response_attributes.tvdb_id = Some("888888".to_string());
        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::AmbiguousIdentity,
            "conflicting ids do not veto the title, but also cannot clear its ambiguity gate"
        );
        assert_eq!(
            candidate_external_id_agreement(&candidate, &subject),
            Some(false),
            "conflicts alone still do not satisfy an ambiguity gate"
        );
    }

    #[test]
    fn conflicting_response_id_does_not_veto_an_unambiguous_title() {
        let mut title = make_title();
        title
            .external_ids
            .push(ExternalId::new("tvdb".to_string(), "425348".to_string()));
        let mut subject = numbering_scoped_subject(&title, Some(1), Some(2));
        subject.tvdb_id = Some("425348".to_string());
        let mut candidate = make_candidate("Nightfall.S01E02.1080p.WEB-DL.x264-GRP", None);
        candidate.response_attributes.tvdb_id = Some("999999".to_string());

        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked,
            "advisory indexer metadata must not override a valid unambiguous title match"
        );
        annotate_external_id_diagnostics(&mut candidate, &subject);
        assert!(
            candidate
                .extra
                .contains_key(EXTERNAL_ID_CONFLICTS_EXTRA_KEY)
        );
    }

    #[tokio::test]
    async fn year_suffixed_title_pair_still_collides_and_bare_release_is_ambiguous() {
        // Adversarial-review regression: `Tide Chart` vs `Tide Chart (2023)` is
        // the commonest real collision shape; byte-equality collision
        // detection missed it, and the with_year matching bridge then
        // laundered the synthesized `tide chart 2023` key into a "unique
        // alias" disambiguator for a bare release.
        let (mut live_action, mut library) = tide_chart_library(Vec::new());
        live_action.name = "Tide Chart (2023)".to_string();
        library[0] = live_action.clone();

        let ambiguity = library_local_ambiguity(&live_action, &library).await;
        assert!(
            ambiguity.requires_disambiguator(),
            "year-suffixed pair must collide: {ambiguity:?}"
        );

        let mut subject = numbering_scoped_subject(&live_action, Some(2), Some(1));
        subject.title_evidence = subject.title_evidence.with_ambiguity(ambiguity);
        let candidate = make_candidate("Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP", None);
        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::AmbiguousIdentity,
            "a bare release must not clear the gate via a synthesized year key"
        );
    }

    #[tokio::test]
    async fn blocklisted_release_reports_blocklisted_not_ambiguous() {
        // A burned release must never be re-parked for review: DbBlocklisted
        // outranks AmbiguousIdentity in the decision order.
        let (live_action, library) = tide_chart_library(Vec::new());
        let subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        let candidate = make_candidate("Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP", None);

        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures {
            release_names: HashSet::from([(
                String::new(),
                "tide.chart.s02e01.1080p.web-dl.x264-grp".to_string(),
            )]),
            info_hashes: HashSet::new(),
        };
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title: &live_action,
            subject: &subject,
            admission: &empty_admission(),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };
        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::DbBlocklisted
        );
    }

    #[tokio::test]
    async fn unambiguous_title_demands_no_disambiguator() {
        // Pals is alone on its canonical key, so a bare scene release keeps
        // clearing the identity gate untouched.
        let mut title = make_title();
        title.id = "title-pals".to_string();
        title.name = "Pals".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(1994);
        title.aliases = Vec::new();
        title.tagged_aliases = Vec::new();
        let library = vec![title.clone()];
        let subject = ambiguous_episode_subject(&title, &library, Some(9), Some(23)).await;
        assert!(!subject.title_evidence.ambiguity.requires_disambiguator());

        let candidate = make_candidate("Pals.S09E23E24.1080p.BluRay.x264-TENEIGHTY", None);
        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    // ── Indexer response attributes ─────────────────────────────────────────

    fn series_episode_candidate(
        release_title: &str,
        response_attributes: IndexerResponseAttributes,
    ) -> IndexerSearchResult {
        let mut candidate = make_candidate(release_title, None);
        candidate.response_attributes = response_attributes;
        candidate
    }

    fn response_categories(categories: &[&str]) -> IndexerResponseAttributes {
        IndexerResponseAttributes {
            categories: categories.iter().map(|value| value.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn anime_only_response_category_vetoes_a_series_subject() {
        // The indexer filed this under anime only, and the wanted item is a
        // plain series episode.
        let mut title = make_title();
        title.name = "Pals".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(1994);
        let subject = numbering_scoped_subject(&title, Some(9), Some(23));
        let candidate = series_episode_candidate(
            "Pals.S09E23E24.1080p.BluRay.x264-TENEIGHTY",
            response_categories(&["5070"]),
        );

        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::CategoryMismatch
        );
    }

    #[test]
    fn dual_categorized_response_clears_the_category_gate() {
        // The set rule: `5000` is a plain-TV assertion the series subject
        // satisfies, so the additional `5070` is not a contradiction.
        let mut title = make_title();
        title.name = "Pals".to_string();
        title.facet = MediaFacet::Series;
        title.year = Some(1994);
        let subject = numbering_scoped_subject(&title, Some(9), Some(23));
        let candidate = series_episode_candidate(
            "Pals.S09E23E24.1080p.BluRay.x264-TENEIGHTY",
            response_categories(&["5000", "5070"]),
        );

        assert_eq!(
            decision_for(&title, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    #[tokio::test]
    async fn ambiguous_title_accepts_response_id_disambiguator() {
        // The indexer asserts the live-action title's own TVDB id, which
        // suffices on its own for a bare release name.
        let (live_action, library) = tide_chart_library(Vec::new());
        let mut subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        subject.tvdb_id = Some("393199".to_string());
        let candidate = series_episode_candidate(
            "Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP",
            IndexerResponseAttributes {
                tvdb_id: Some("393199".to_string()),
                ..Default::default()
            },
        );

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::QualityBlocked
        );
    }

    #[tokio::test]
    async fn ambiguous_title_without_response_ids_stays_ambiguous() {
        // Same subject, same release name — only the indexer's id assertion is
        // missing, and absence is not a disambiguator.
        let (live_action, library) = tide_chart_library(Vec::new());
        let mut subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        subject.tvdb_id = Some("393199".to_string());
        let candidate = make_candidate("Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP", None);

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::AmbiguousIdentity
        );
    }

    fn leftover_series_title(id: &str, name: &str, tvdb_id: &str) -> Title {
        let mut title = make_title();
        title.id = id.to_string();
        title.name = name.to_string();
        title.facet = MediaFacet::Anime;
        title.year = Some(2014);
        title.tagged_aliases.clear();
        title.external_ids = vec![ExternalId::new("tvdb".to_string(), tvdb_id.to_string())];
        title
    }

    fn tvdb_response(tvdb_id: &str) -> IndexerResponseAttributes {
        IndexerResponseAttributes {
            tvdb_id: Some(tvdb_id.to_string()),
            ..Default::default()
        }
    }

    fn leftover_match(title: &Title, raw: &str, response: IndexerResponseAttributes) -> bool {
        candidate_title_match(
            &series_episode_candidate(raw, response),
            &canonical_title_evidence(title),
        )
        .is_some()
    }

    #[test]
    fn trailing_group_word_matches_only_on_external_id_agreement() {
        let title = leftover_series_title("aokumo", "Aokumo no Kiroku", "900001");
        let raw = "Aokumo no Kiroku TQX S01E21 1080p";

        let matched = candidate_title_match(
            &series_episode_candidate(raw, tvdb_response("900001")),
            &canonical_title_evidence(&title),
        )
        .and_then(|title_match| title_match.evidence_match)
        .expect("an agreeing indexer id corroborates the head-anchored key");
        assert_eq!(matched.matched_key, "aokumo no kiroku");
        assert!(matched.id_corroborated);
        assert!(!matched.requires_external_id);

        assert!(
            !leftover_match(&title, raw, IndexerResponseAttributes::default()),
            "text alone never accepts an extra trailing word"
        );
        assert!(
            !leftover_match(&title, raw, tvdb_response("900002")),
            "a conflicting id refuses the lane"
        );
        let mut mixed = tvdb_response("900001");
        mixed.tmdb_id = Some("123456".to_string());
        let mut with_tmdb = title.clone();
        with_tmdb
            .external_ids
            .push(ExternalId::new("tmdb".to_string(), "654321".to_string()));
        assert!(
            !leftover_match(&with_tmdb, raw, mixed),
            "any conflicting id refuses the lane even when another agrees"
        );
    }

    #[test]
    fn trailing_group_word_with_agreeing_ids_clears_the_automatic_title_gate() {
        let title = leftover_series_title("aokumo", "Aokumo no Kiroku", "900001");
        let subject = numbering_scoped_subject(&title, Some(1), Some(21));
        let raw = "Aokumo.no.Kiroku.TQX.S01E21.1080p.WEB-DL";

        assert_eq!(
            decision_for(
                &title,
                &subject,
                &series_episode_candidate(raw, tvdb_response("900001"))
            ),
            ReleaseAutoDecisionCode::QualityBlocked,
            "identity passes, so only the default profile refuses it"
        );
        assert_eq!(
            decision_for(&title, &subject, &make_candidate(raw, None)),
            ReleaseAutoDecisionCode::TitleMismatch
        );
    }

    #[test]
    fn spin_off_carrying_its_own_id_is_refused_for_the_base_show() {
        let base = leftover_series_title("hoshikage", "Hoshikage", "900010");
        let raw = "Hoshikage Shippuden S01E05 1080p";

        assert!(!leftover_match(&base, raw, tvdb_response("900011")));
        assert!(!leftover_match(
            &base,
            raw,
            IndexerResponseAttributes::default()
        ));
    }

    #[test]
    fn trailing_leftover_lane_refuses_numbering_and_identity_extending_words() {
        let base = leftover_series_title("hoshikage", "Hoshikage Kiroku", "900010");
        for raw in [
            "Hoshikage Kiroku 2 S01E05 1080p",
            "Hoshikage Kiroku II S01E05 1080p",
            "Hoshikage Kiroku Movie S01E05 1080p",
            "Hoshikage Kiroku OVA S01E05 1080p",
            "Hoshikage Kiroku Final Arc Saga S01E05 1080p",
            "Ryuusei Hoshikage Kiroku S01E05 1080p",
        ] {
            assert!(
                !leftover_match(&base, raw, tvdb_response("900010")),
                "{raw}"
            );
        }
        assert!(leftover_match(
            &base,
            "Hoshikage Kiroku Ryu Grp S01E05 1080p",
            tvdb_response("900010")
        ));
    }

    #[test]
    fn trailing_leftover_lane_keeps_the_year_veto() {
        let base = leftover_series_title("hoshikage", "Hoshikage Kiroku", "900010");
        assert!(leftover_match(
            &base,
            "Hoshikage Kiroku TQX 2014 S01E05 1080p",
            tvdb_response("900010")
        ));
        assert!(!leftover_match(
            &base,
            "Hoshikage Kiroku TQX 2008 S01E05 1080p",
            tvdb_response("900010")
        ));
    }

    #[test]
    fn trailing_group_word_after_a_slashed_abbreviation_alias_matches_on_id_agreement() {
        // The catalog spells the alias with a fullwidth slash and a bracketed
        // abbreviation, a form the target-biased parse never reads back from
        // a release on its own.
        let mut title =
            leftover_series_title("tsukikage", "Tsukikage Yoru Mugen Kenseikai", "900030");
        title.aliases.push("Tsukikage／Yoru (MKS)".to_string());
        title.tagged_aliases.push(TaggedAlias {
            name: "Tsukikage／Yoru (MKS)".to_string(),
            language: "jpn".to_string(),
            country: None,
        });
        let raw = "Tsukikage Yoru MKS TQX S01E21 1080p";

        let matched = candidate_title_match(
            &series_episode_candidate(raw, tvdb_response("900030")),
            &canonical_title_evidence(&title),
        )
        .and_then(|title_match| title_match.evidence_match)
        .expect("an agreeing indexer id corroborates the abbreviated alias");
        assert_eq!(matched.matched_key, "tsukikage yoru mks");
        assert!(matched.id_corroborated);
        assert!(!matched.requires_external_id);

        assert!(
            !leftover_match(&title, raw, IndexerResponseAttributes::default()),
            "text alone never accepts an extra trailing word"
        );
        assert!(
            !leftover_match(&title, raw, tvdb_response("900031")),
            "a conflicting id refuses the lane"
        );
    }

    #[test]
    fn trailing_leftover_lane_never_applies_to_movie_subjects() {
        let mut movie = leftover_series_title("amber", "Amber Circuit", "900020");
        movie.facet = MediaFacet::Movie;
        movie.year = Some(2026);
        movie.external_ids = vec![ExternalId::new("tmdb".to_string(), "900020".to_string())];
        let response = IndexerResponseAttributes {
            tmdb_id: Some("900020".to_string()),
            ..Default::default()
        };
        assert!(!leftover_match(
            &movie,
            "Amber.Circuit.TQX.2026.1080p.WEB-DL",
            response
        ));
    }

    #[tokio::test]
    async fn category_contradiction_outranks_identity_ambiguity() {
        // The incident release is both anime-categorized and identity-ambiguous.
        // The category is the sharper, more actionable reason, so it reports
        // first.
        let (live_action, library) = tide_chart_library(Vec::new());
        let subject = ambiguous_episode_subject(&live_action, &library, Some(2), Some(1)).await;
        let candidate = series_episode_candidate(
            "Tide.Chart.S02E01.1080p.WEB-DL.x264-GRP",
            response_categories(&["5070"]),
        );

        assert_eq!(
            decision_for(&live_action, &subject, &candidate),
            ReleaseAutoDecisionCode::CategoryMismatch
        );
    }

    #[test]
    fn external_id_agreement_reports_only_comparable_kinds() {
        let response = IndexerResponseAttributes {
            tvdb_id: Some(" 393199 ".to_string()),
            imdb_id: Some("14688458".to_string()),
            ..Default::default()
        };

        assert_eq!(
            external_id_agreement(&response, Some("393199"), None, None, None),
            Some(true),
            "a trimmed numeric id agrees with the subject's own"
        );
        assert_eq!(
            external_id_agreement(&response, None, None, Some("tt14688458"), None),
            Some(true),
            "imdb ids agree once both sides are normalized"
        );
        assert_eq!(
            external_id_agreement(&response, Some("81189"), None, None, None),
            Some(false),
            "a comparable id that disagrees is a disagreement"
        );
        assert_eq!(
            external_id_agreement(&response, None, Some("140342"), None, None),
            None,
            "the indexer asserted no tmdb id, so there is nothing to compare"
        );
        assert_eq!(
            external_id_agreement(
                &IndexerResponseAttributes::default(),
                Some("393199"),
                None,
                None,
                None
            ),
            None,
            "a response with no ids is not evidence either way"
        );
    }

    #[test]
    fn an_anidb_id_identifies_only_a_title_without_another_id() {
        let response = IndexerResponseAttributes {
            anidb_id: Some("70001".to_string()),
            ..Default::default()
        };

        assert_eq!(
            external_id_agreement(&response, None, None, None, Some("70001")),
            Some(true),
        );
        assert_eq!(
            strict_external_id_agreement(&response, None, None, None, Some("70002")),
            Some(false),
            "the title's only id disagrees"
        );
        assert_eq!(
            strict_external_id_agreement(&response, Some("900020"), None, None, Some("70002")),
            None,
            "another cour of a TVDB title is not a conflict"
        );
    }

    #[test]
    fn candidate_matches_title_subject_uses_contextual_alias_parse_when_needed() {
        let mut title = make_title();
        title.name = "Silver Horizon Beyond the Vale".to_string();
        title.year = Some(2023);
        title.aliases = vec!["Sora no Vale".to_string()];
        title.tagged_aliases = vec![TaggedAlias {
            name: "Silver Horizon Beyond the Vale".to_string(),
            language: "eng".to_string(),
            country: None,
        }];

        let candidate = make_candidate(
            "[SubsPlease] Sora.no.Vale.Silver.Horizon.Beyond.the.Vale.-.01.[1080p].[HEVC]",
            None,
        );

        assert!(candidate_matches_title_subject(
            &candidate,
            &canonical_title_evidence(&title)
        ));
    }

    #[test]
    fn candidate_parse_state_marks_ambiguous_parse() {
        let mut candidate = make_candidate("Nightfall.S01E01.1080p.WEB-DL", None);
        let parsed = candidate
            .parsed_release_metadata
            .as_mut()
            .expect("candidate has parsed metadata");
        parsed.is_ambiguous = true;
        parsed.disposition = ParseDisposition::Ambiguous;
        parsed.parse_hints.push("v2:ambiguous".to_string());

        assert_eq!(
            candidate_parse_state(&candidate),
            CandidateParseState::Ambiguous
        );
    }

    #[test]
    fn candidate_matches_existing_media_file_for_same_episode_release() {
        let candidate = make_candidate("Nightfall.S01E01.1080p.WEB-DL", None);
        let existing = vec![make_media_file(
            "Nightfall.S01E01.1080p.WEB-DL",
            Some("episode-1"),
        )];
        let occupied = crate::admission::AdmissionSubject::new(
            crate::admission::AdmissionScope::Episodes(vec!["episode-1".to_string()]),
            [(
                crate::admission::Incumbent {
                    tier_index: Some(1),
                    revision: 0,
                    file_id: existing[0].id.clone(),
                    file_path: existing[0].file_path.clone(),
                    release_group: None,
                    score: 900,
                    language: Default::default(),
                    covers: vec!["episode-1".to_string()],
                    created_at: existing[0].created_at.clone(),
                },
                true,
            )],
        );
        let elsewhere = crate::admission::AdmissionSubject::new(
            crate::admission::AdmissionScope::Episodes(vec!["episode-2".to_string()]),
            [],
        );

        assert!(candidate_matches_existing_media_file(
            &candidate, &existing, &occupied
        ));
        assert!(!candidate_matches_existing_media_file(
            &candidate, &existing, &elsewhere
        ));
        let compact: Vec<_> = existing
            .iter()
            .map(crate::MediaFileCutoffSummary::from)
            .collect();
        assert!(candidate_matches_existing_media_file(
            &candidate, &compact, &occupied
        ));
        assert!(!candidate_matches_existing_media_file(
            &candidate, &compact, &elsewhere
        ));
    }

    #[test]
    fn analyzed_cutoff_quality_matches_the_current_scope() {
        use crate::acquisition::decision_helpers::{
            CutoffScope, analyzed_cutoff_quality_for_scope,
        };

        let mut title_file = make_media_file("Nightfall.2022.1080p.WEB-DL", None);
        title_file.quality_label = Some("1080p".to_string());
        title_file.acquisition_score = Some(900);
        let episode_file = make_media_file("Nightfall.S01E01.1080p.WEB-DL", Some("episode-1"));
        let existing = vec![title_file, episode_file];

        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &CutoffScope::Episode("episode-1".to_string()),
                &crate::QualityProfileCriteria::default(),
            ),
            Some("720p")
        );
        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &CutoffScope::Title,
                &crate::QualityProfileCriteria::default()
            ),
            Some("1080p")
        );
    }

    /// **M3.** A pack scope has no episode id and no link id, so it used to fall
    /// into the title-scoped branch and match nothing for a series: a season
    /// entirely at cutoff read as "not reached" and could be re-fetched whole.
    ///
    /// The answer for a multi-member scope is the **weakest** member, and `None`
    /// while any member is empty — a season is at cutoff only when all of it is.
    #[test]
    fn a_pack_scope_reports_the_weakest_member_quality() {
        use crate::acquisition::decision_helpers::{
            CutoffScope, analyzed_cutoff_quality_for_scope,
        };

        let mut first = make_media_file("Nightfall.S01E01.1080p.WEB-DL", Some("episode-1"));
        first.quality_label = Some("1080p".to_string());
        // A high stored score on the weakest file used to win the election.
        let mut second = make_media_file("Nightfall.S01E02.720p.WEB-DL", Some("episode-2"));
        second.quality_label = Some("720p".to_string());
        second.acquisition_score = Some(9_000);
        let existing = vec![first, second];

        let members =
            |ids: &[&str]| CutoffScope::Episodes(ids.iter().map(|id| (*id).to_string()).collect());

        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &members(&["episode-1", "episode-2"]),
                &crate::QualityProfileCriteria::default()
            ),
            Some("720p"),
            "the season is only as good as its worst episode"
        );
        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &members(&["episode-1"]),
                &crate::QualityProfileCriteria::default()
            ),
            Some("1080p")
        );
        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &members(&["episode-1", "episode-2", "episode-3"]),
                &crate::QualityProfileCriteria::default(),
            ),
            None,
            "a missing member means the season has not reached any cutoff"
        );
        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &members(&[]),
                &crate::QualityProfileCriteria::default()
            ),
            None
        );
    }

    /// The members are ranked in the profile's own tier order, not by
    /// resolution: a profile that ranks 720p above 1080p finds a season
    /// holding both only as good as its 1080p member, which is below its
    /// cutoff, so that member can still be upgraded.
    #[test]
    fn a_pack_scope_ranks_its_members_in_the_profile_tier_order() {
        use crate::acquisition::decision_helpers::{
            CutoffScope, analyzed_cutoff_quality_for_scope,
        };

        let mut first = make_media_file("Nightfall.S01E01.720p.WEB-DL", Some("episode-1"));
        first.quality_label = Some("720p".to_string());
        let mut second = make_media_file("Nightfall.S01E02.1080p.WEB-DL", Some("episode-2"));
        second.quality_label = Some("1080p".to_string());
        let mut alternate = make_media_file("Nightfall.S01E02.2160p.WEB-DL", Some("episode-2"));
        alternate.quality_label = Some("2160p".to_string());
        alternate.role = crate::MediaFileRole::Additional;
        let existing = vec![first, second, alternate];
        let criteria = crate::QualityProfileCriteria {
            quality_tiers: vec!["2160P".into(), "720P".into(), "1080P".into()],
            cutoff_tier: Some("720P".into()),
            archival_quality: None,
            ..Default::default()
        };
        let season = CutoffScope::Episodes(vec!["episode-1".into(), "episode-2".into()]);

        let weakest = analyzed_cutoff_quality_for_scope(&existing, &season, &criteria);
        assert_eq!(weakest, Some("1080p"));
        assert!(!criteria.quality_cutoff_met(weakest));
        // Under resolution order the season read as 720p, which is at cutoff.
        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &season,
                &crate::QualityProfileCriteria::default()
            ),
            Some("720p")
        );
        // Within one member the profile's best wins too.
        let mut held_720 = make_media_file("Nightfall.S01E03.720p.WEB-DL", Some("episode-3"));
        held_720.quality_label = Some("720p".to_string());
        let mut held_1080 = make_media_file("Nightfall.S01E03.1080p.WEB-DL", Some("episode-3"));
        held_1080.quality_label = Some("1080p".to_string());
        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &[held_1080, held_720],
                &CutoffScope::Episode("episode-3".into()),
                &criteria,
            ),
            Some("720p")
        );
    }

    /// The cutoff-defining file is elected by **quality**, not by the stored
    /// `acquisition_score` — which is display history on an old scale and, before
    /// vetoes became verdicts, could be −10 000.
    #[test]
    fn the_cutoff_file_is_elected_by_quality_not_by_a_stored_score() {
        use crate::acquisition::decision_helpers::{
            CutoffScope, analyzed_cutoff_quality_for_scope,
        };

        let mut good = make_media_file("Nightfall.S01E01.2160p.WEB-DL", Some("episode-1"));
        good.quality_label = Some("2160p".to_string());
        good.acquisition_score = Some(-10_000);
        let mut poor = make_media_file("Nightfall.S01E01.720p.WEB-DL", Some("episode-1"));
        poor.quality_label = Some("720p".to_string());
        poor.acquisition_score = Some(9_000);
        let existing = vec![good, poor];

        assert_eq!(
            analyzed_cutoff_quality_for_scope(
                &existing,
                &CutoffScope::Episode("episode-1".to_string()),
                &crate::QualityProfileCriteria::default(),
            ),
            Some("2160p")
        );
    }

    /// A scope that is already occupied refuses a candidate it cannot beat — on
    /// the library's own evidence, not on a number remembered by the ledger row.
    #[test]
    fn an_occupied_scope_refuses_a_candidate_it_cannot_beat() {
        let title = make_title();
        let mut candidate = make_candidate("Nightfall.2022.1080p.WEB-DL", None);
        candidate.quality_profile_decision = Some(allowed_quality_decision(2400));
        let subject = ResolvedReleaseSearchSubject {
            title_id: title.id.clone(),
            title_quality_profile_id: title.options.quality_profile_id.clone(),
            title_evidence: canonical_title_evidence(&title),
            queries: vec!["Nightfall".to_string()],
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            anidb_id: None,
            mal_id: None,
            category: title.facet.as_str().to_string(),
            owner_facet: title.facet.clone(),
            search_facet: title.facet.clone(),
            id_search_facet: None,
            newznab_categories: Vec::new(),
            runtime_minutes: title.runtime_minutes,
            season: None,
            episode: None,
            numbering_context: crate::IndexerSearchNumberingContext::default(),
            absolute_episode: None,
            subject_kind: ReleaseSearchSubjectKind::Title,
            submission_scope: SubmissionScope::Title,
            pre_release: false,
            episode_search_not_before: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            // The premise is "something is already there", which is now a fact
            // about the library rather than a number on the ledger row.
            admission: &admission_holding(1_200),
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &HashSet::new(),
        };

        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    // ── The one cutoff gate, and the PROPER escape ──────────────────────────

    mod cutoff {
        use super::*;
        use crate::admission::{AdmissionScope, AdmissionSubject, CandidateFacts, Incumbent};
        use std::assert_matches;

        fn now() -> DateTime<Utc> {
            DateTime::parse_from_rfc3339("2026-08-21T12:00:00Z")
                .expect("fixture timestamp")
                .with_timezone(&Utc)
        }

        /// A title scope holding one primary file at `score`, tier-neutral so the
        /// score is what decides.
        fn holding_at(score: i32) -> AdmissionSubject {
            AdmissionSubject::new(
                AdmissionScope::Title,
                [(
                    Incumbent {
                        tier_index: None,
                        revision: 0,
                        file_id: "file-1".to_string(),
                        file_path: "/data/Movies/Nightfall (2022)/Nightfall.mkv".to_string(),
                        release_group: None,
                        score,
                        language: Default::default(),
                        covers: Vec::new(),
                        created_at: "2026-08-20T00:00:00Z".to_string(),
                    },
                    true,
                )],
            )
        }

        /// A plain title search subject for this fixture's title.
        fn title_subject(title: &Title) -> ResolvedReleaseSearchSubject {
            ResolvedReleaseSearchSubject {
                title_id: title.id.clone(),
                title_quality_profile_id: title.options.quality_profile_id.clone(),
                title_evidence: canonical_title_evidence(title),
                queries: vec![title.name.clone()],
                imdb_id: None,
                tmdb_id: None,
                tvdb_id: None,
                anidb_id: None,
                mal_id: None,
                category: title.facet.as_str().to_string(),
                owner_facet: title.facet.clone(),
                search_facet: title.facet.clone(),
                id_search_facet: None,
                newznab_categories: Vec::new(),
                runtime_minutes: title.runtime_minutes,
                season: None,
                episode: None,
                numbering_context: crate::IndexerSearchNumberingContext::default(),
                absolute_episode: None,
                subject_kind: ReleaseSearchSubjectKind::Title,
                submission_scope: SubmissionScope::Title,
                pre_release: false,
                episode_search_not_before: None,
                profile_slot: scryer_domain::ProfileSlot::main(),
            }
        }

        /// One primary file at tier 1, revision 0, imported `days_ago` days back.
        const DEFAULT_ORDER: crate::DecisionPipeline = crate::DecisionPipeline::DEFAULT;

        fn language_ahead_of_tier() -> crate::DecisionPipeline {
            crate::DecisionPipeline::try_from_gates([
                crate::DecisionGate::PreferredLanguage,
                crate::DecisionGate::QualityTier,
                crate::DecisionGate::Revision,
                crate::DecisionGate::OptionalLanguages,
            ])
            .unwrap()
        }

        /// Tier and revision first, then the languages. The language steps
        /// are opt-in, so a test about them under a tier-first order
        /// chooses this.
        fn tier_then_languages() -> crate::DecisionPipeline {
            crate::DecisionPipeline::try_from_gates([
                crate::DecisionGate::QualityTier,
                crate::DecisionGate::Revision,
                crate::DecisionGate::PreferredLanguage,
                crate::DecisionGate::OptionalLanguages,
            ])
            .unwrap()
        }

        fn holding(revision: i32, days_ago: i64) -> AdmissionSubject {
            AdmissionSubject::new(
                AdmissionScope::Title,
                [(
                    Incumbent {
                        tier_index: Some(1),
                        revision,
                        file_id: "file-1".to_string(),
                        file_path: "/data/Movies/Nightfall (2022)/Nightfall.mkv".to_string(),
                        release_group: Some("GRP".into()),
                        score: 900,
                        language: Default::default(),
                        covers: Vec::new(),
                        created_at: (now() - chrono::Duration::days(days_ago)).to_rfc3339(),
                    },
                    true,
                )],
            )
        }

        /// The cutoff has two halves and a scope is finished only when **both**
        /// have arrived, which is Sonarr's
        /// `CutoffNotMet = QualityCutoffNotMet || CustomFormatCutoffNotMet`.
        ///
        /// Gating on the quality alone would defeat the format-score cutoff:
        /// `derive_format_cutoff_targets` nominates exactly the scopes whose
        /// quality is fine and whose bar is below `cutoff_score`, and every lane
        /// would then refuse their candidates `CutoffReached`.
        #[test]
        fn the_cutoff_needs_both_the_quality_and_the_score() {
            // Quality at cutoff, bar 300, cutoff_score 500: not finished.
            let below = holding_at(300);
            assert!(!incumbent_at_cutoff(
                true,
                &below,
                Some(500),
                &DEFAULT_ORDER
            ));
            // Bar 600: finished.
            let at = holding_at(600);
            assert!(incumbent_at_cutoff(true, &at, Some(500), &DEFAULT_ORDER));
            // No `cutoff_score` configured: the quality half decides alone.
            assert!(incumbent_at_cutoff(true, &below, None, &DEFAULT_ORDER));
            assert!(!incumbent_at_cutoff(false, &at, Some(500), &DEFAULT_ORDER));
            // An unoccupied scope has no bar to fall short of; the quality half
            // is what keeps it out.
            let empty = AdmissionSubject::new(AdmissionScope::Title, []);
            assert!(incumbent_at_cutoff(true, &empty, Some(500), &DEFAULT_ORDER));
            assert!(!incumbent_at_cutoff(
                false,
                &empty,
                Some(500),
                &DEFAULT_ORDER
            ));
        }

        /// The scope's one file, speaking `language`, at tier 1 and score 600.
        fn speaking(language: crate::AudioLanguageRank) -> AdmissionSubject {
            let mut file = holding(0, 1);
            file = AdmissionSubject::new(
                AdmissionScope::Title,
                file.incumbents().iter().cloned().map(|mut incumbent| {
                    incumbent.score = 600;
                    incumbent.language = language;
                    (incumbent, true)
                }),
            );
            file
        }

        /// A file the audio language preferences still want something from
        /// keeps its quality cutoff: the cutoff does not move for language,
        /// and what the file keeps instead is the language escape below.
        #[test]
        fn a_file_missing_the_preferred_language_still_reaches_its_cutoff() {
            let order = tier_then_languages();
            let english = speaking(crate::AudioLanguageRank::for_test(1, 0));
            assert!(incumbent_at_cutoff(true, &english, Some(500), &order));
            assert!(incumbent_at_cutoff(true, &english, None, &order));
            assert!(!incumbent_at_cutoff(false, &english, None, &order));
            assert!(scope_still_wants_language(&english, &order));
            let german = speaking(crate::AudioLanguageRank::for_test(0, 0));
            assert!(!scope_still_wants_language(&german, &order));
            // A language the profile does not compare is never wanted.
            let without_languages = order
                .without(crate::DecisionGate::PreferredLanguage)
                .without(crate::DecisionGate::OptionalLanguages);
            assert!(!scope_still_wants_language(&english, &without_languages));
        }

        /// At cutoff with the preferred language still wanted, a release in
        /// the same language has nothing to offer, however good its tier or
        /// score.
        #[test]
        fn a_same_language_candidate_is_refused_at_cutoff_while_language_is_wanted() {
            for pipeline in [tier_then_languages(), language_ahead_of_tier()] {
                let english_rank = crate::AudioLanguageRank::for_test(1, 0);
                let english = speaking(english_rank);
                for candidate in [
                    // Higher tier, same language.
                    CandidateFacts::new(Some(0), 0, 600),
                    // Same tier, far higher score, same language.
                    CandidateFacts::new(Some(1), 0, 9_000),
                ] {
                    assert_eq!(
                        cutoff_refusal(
                            candidate
                                .with_language(english_rank)
                                .with_revision_policy(Some("GRP"), false)
                                .with_pipeline(pipeline),
                            &english,
                            true,
                            true,
                            &now(),
                        ),
                        Some(ReleaseAutoDecisionCode::CutoffReached)
                    );
                }
            }
        }

        /// …while a release in a better language escapes the cutoff, in
        /// either order, and goes on to the ladder.
        #[test]
        fn a_better_language_candidate_escapes_the_cutoff() {
            for pipeline in [tier_then_languages(), language_ahead_of_tier()] {
                let english = speaking(crate::AudioLanguageRank::for_test(1, 0));
                let german = crate::AudioLanguageRank::for_test(0, 0);
                let candidate = CandidateFacts::new(Some(1), 0, 600)
                    .with_language(german)
                    .with_revision_policy(Some("GRP"), false)
                    .with_pipeline(pipeline);
                assert_eq!(
                    cutoff_refusal(candidate, &english, true, true, &now()),
                    None
                );
                // The ladder admits it: the same tier with the tier ahead,
                // any tier with the language ahead.
                let verdict = crate::admission::evaluate_admission(
                    &english,
                    candidate,
                    &crate::admission::AdmissionPolicy {
                        allow_upgrades: true,
                        min_delta: 120,
                        cutoff_score: None,
                        manual_override: false,
                        applies_to_queue: false,
                        archival_tier_index: None,
                    },
                );
                assert!(verdict.is_admitted(), "{verdict:?}");
            }
        }

        /// A language the profile's order does not compare opens no escape.
        #[test]
        fn a_better_language_does_not_escape_the_cutoff_without_its_step() {
            let english = speaking(crate::AudioLanguageRank::for_test(1, 0));
            let candidate = CandidateFacts::new(Some(1), 0, 600)
                .with_language(crate::AudioLanguageRank::for_test(0, 0))
                .with_revision_policy(Some("GRP"), false)
                .with_pipeline(
                    tier_then_languages().without(crate::DecisionGate::PreferredLanguage),
                );
            assert_eq!(
                cutoff_refusal(candidate, &english, true, true, &now()),
                Some(ReleaseAutoDecisionCode::CutoffReached)
            );
        }

        /// A worse language never escapes the cutoff, and the ladder rejects
        /// it even where the cutoff does not apply.
        #[test]
        fn a_worse_language_candidate_is_still_rejected() {
            // Second preferred language on disk, still wanted for the first.
            let second = speaking(crate::AudioLanguageRank::for_test(1, 0));
            let none_preferred = crate::AudioLanguageRank::for_test(2, 0);
            let candidate = CandidateFacts::new(Some(0), 0, 9_000)
                .with_language(none_preferred)
                .with_revision_policy(Some("GRP"), false)
                .with_pipeline(language_ahead_of_tier());
            assert_eq!(
                cutoff_refusal(candidate, &second, true, true, &now()),
                Some(ReleaseAutoDecisionCode::CutoffReached)
            );
            let verdict = crate::admission::evaluate_admission(
                &second,
                candidate,
                &crate::admission::AdmissionPolicy {
                    allow_upgrades: true,
                    min_delta: 120,
                    cutoff_score: None,
                    manual_override: false,
                    applies_to_queue: false,
                    archival_tier_index: None,
                },
            );
            assert_matches!(
                verdict.rejection().map(|rejection| &rejection.reason),
                Some(crate::admission::AdmissionRejectionReason::LowerLanguagePreference { .. })
            );
        }

        /// More optional languages escape the cutoff only while the
        /// preferences keep searching for optional languages.
        #[test]
        fn optional_languages_escape_the_cutoff_only_when_still_wanted() {
            for keep_searching in [false, true] {
                let held = crate::AudioLanguageRank {
                    wanted: keep_searching,
                    optional_wanted: keep_searching,
                    ..crate::AudioLanguageRank::for_test(0, 0)
                };
                let subject = speaking(held);
                let candidate = CandidateFacts::new(Some(1), 0, 600)
                    .with_language(crate::AudioLanguageRank::for_test(0, 1))
                    .with_revision_policy(Some("GRP"), false)
                    .with_pipeline(tier_then_languages());
                let expected = (!keep_searching).then_some(ReleaseAutoDecisionCode::CutoffReached);
                assert_eq!(
                    cutoff_refusal(candidate, &subject, true, true, &now()),
                    expected,
                    "keep searching: {keep_searching}"
                );
            }
        }

        /// The delay profile's "highest quality" bypass reads the profile's
        /// best tier only while the profile ranks by tier at all.
        #[test]
        fn the_highest_quality_delay_bypass_needs_the_tier_step() {
            let title = make_title();
            let mut candidate = make_candidate("Nightfall.2022.2160p.WEB-DL-GRP", None);
            candidate.published_at = Some(now().to_rfc3339());
            let delay = crate::delay_profile::DelayProfile {
                id: "delay".into(),
                name: "Delay".into(),
                usenet_delay_minutes: 60,
                bypass_if_highest_quality: true,
                ..Default::default()
            };
            let empty = AdmissionSubject::new(AdmissionScope::Title, []);
            let holds = |pipeline: crate::DecisionPipeline| {
                let mut profile = QualityProfile::default();
                profile.criteria.decision_pipeline = pipeline;
                automatic_candidate_delay_decision(
                    &candidate,
                    &title,
                    &empty,
                    &profile,
                    std::slice::from_ref(&delay),
                    false,
                    None,
                    &now(),
                )
                .expect("the delay profile applies")
                .should_hold()
            };
            assert!(!holds(DEFAULT_ORDER), "the best tier bypasses the delay");
            assert!(
                holds(DEFAULT_ORDER.without(crate::DecisionGate::QualityTier)),
                "without a tier step the tier does not decide the bypass"
            );
        }

        /// A recent grab at its cutoff and the same release landed at its
        /// cutoff let exactly the same candidates past: whatever the order of
        /// the profile's steps, and whether or not optional languages are
        /// still wanted.
        ///
        /// The queue is read through the admission gate, so the cutoff shows
        /// only where its ladder would otherwise admit; the test counts those
        /// cases on both sides so it cannot pass vacuously.
        #[test]
        fn a_queued_grab_and_a_landed_file_at_cutoff_share_one_escape_rule() {
            use crate::DecisionGate::{
                OptionalLanguages, PreferredLanguage, QualityTier, Revision,
            };
            let pipelines = [
                DEFAULT_ORDER,
                tier_then_languages(),
                language_ahead_of_tier(),
                crate::DecisionPipeline::try_from_gates([OptionalLanguages, PreferredLanguage])
                    .unwrap(),
                crate::DecisionPipeline::try_from_gates([
                    OptionalLanguages,
                    PreferredLanguage,
                    QualityTier,
                    Revision,
                ])
                .unwrap(),
                crate::DecisionPipeline::try_from_gates([QualityTier, OptionalLanguages]).unwrap(),
                crate::DecisionPipeline::try_from_gates([Revision]).unwrap(),
                crate::DecisionPipeline::score_only(),
            ];
            let language = |preferred_rank, optional_hits, optional_wanted: bool| {
                let rank = crate::AudioLanguageRank::for_test(preferred_rank, optional_hits);
                crate::AudioLanguageRank {
                    wanted: rank.wanted || optional_wanted,
                    optional_wanted,
                    ..rank
                }
            };
            let policy = crate::admission::AdmissionPolicy {
                allow_upgrades: true,
                min_delta: 0,
                cutoff_score: None,
                manual_override: false,
                applies_to_queue: true,
                archival_tier_index: None,
            };
            let (mut escaped, mut held_back) = (0, 0);
            for pipeline in pipelines {
                for held_language in [
                    language(1, 0, false),
                    language(1, 0, true),
                    language(0, 0, false),
                    language(0, 0, true),
                ] {
                    for held_revision in [0, 1] {
                        let queued_at = |history_cutoff_reached| {
                            AdmissionSubject::new(AdmissionScope::Title, []).with_queued(vec![
                                crate::admission::QueuedRelease {
                                    missing_history: true,
                                    blocks_submission: false,
                                    history_cutoff_reached,
                                    release_group: Some("GRP".into()),
                                    title: "Sample.Title.2024.1080p.WEB-DL-GRP".to_string(),
                                    covers: Vec::new(),
                                    tier_index: Some(1),
                                    revision: held_revision,
                                    score: 900,
                                    language: held_language,
                                    release_key: None,
                                    held_for_profile: None,
                                },
                            ])
                        };
                        let (queued_at_cutoff, queued_below_cutoff) =
                            (queued_at(true), queued_at(false));
                        let landed = AdmissionSubject::new(
                            AdmissionScope::Title,
                            holding(held_revision, 1).incumbents().iter().cloned().map(
                                |mut incumbent| {
                                    incumbent.language = held_language;
                                    (incumbent, true)
                                },
                            ),
                        );
                        for tier in [0, 1, 2] {
                            for revision in [0, 1, 2] {
                                for (preferred_rank, optional_hits) in
                                    [(0, 0), (0, 1), (1, 1), (2, 1)]
                                {
                                    for score in [900, 2_000] {
                                        for ignore_proper_repack in [false, true] {
                                            let candidate =
                                                CandidateFacts::new(Some(tier), revision, score)
                                                    .with_language(language(
                                                        preferred_rank,
                                                        optional_hits,
                                                        false,
                                                    ))
                                                    .with_revision_policy(
                                                        Some("GRP"),
                                                        ignore_proper_repack,
                                                    )
                                                    .with_pipeline(pipeline);
                                            let admitted = |subject: &AdmissionSubject| {
                                                crate::admission::evaluate_admission(
                                                    subject, candidate, &policy,
                                                )
                                                .is_admitted()
                                            };
                                            if !admitted(&queued_below_cutoff) {
                                                continue;
                                            }
                                            let landed_escapes = cutoff_refusal(
                                                candidate,
                                                &landed,
                                                true,
                                                false,
                                                &now(),
                                            )
                                            .is_none();
                                            if landed_escapes {
                                                escaped += 1;
                                            } else {
                                                held_back += 1;
                                            }
                                            assert_eq!(
                                                admitted(&queued_at_cutoff),
                                                landed_escapes,
                                                "{pipeline:?}: candidate tier {tier} revision {revision} \
                                                 language ({preferred_rank}, {optional_hits}) score {score} \
                                                 ignore {ignore_proper_repack} against {held_language:?} \
                                                 revision {held_revision}"
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            assert!(
                escaped > 0 && held_back > 0,
                "{escaped} escaped, {held_back} held back"
            );

            // The two cases the queue used to let through on its own: more
            // optional languages ahead of a worse preferred one, and more
            // optional languages a profile no longer searches for.
            let optional_first =
                crate::DecisionPipeline::try_from_gates([OptionalLanguages, PreferredLanguage])
                    .unwrap();
            for (held_language, candidate_language) in [
                (language(0, 0, true), language(1, 1, false)),
                (language(0, 0, false), language(0, 1, false)),
            ] {
                let mut grab = crate::admission::QueuedRelease {
                    missing_history: true,
                    blocks_submission: false,
                    history_cutoff_reached: true,
                    release_group: Some("GRP".into()),
                    title: "Sample.Title.2024.1080p.WEB-DL-GRP".to_string(),
                    covers: Vec::new(),
                    tier_index: Some(1),
                    revision: 0,
                    score: 900,
                    language: held_language,
                    release_key: None,
                    held_for_profile: None,
                };
                let candidate = CandidateFacts::new(Some(1), 0, 900)
                    .with_language(candidate_language)
                    .with_revision_policy(Some("GRP"), false)
                    .with_pipeline(optional_first);
                let at_cutoff = AdmissionSubject::new(AdmissionScope::Title, [])
                    .with_queued(vec![grab.clone()]);
                assert!(
                    !crate::admission::evaluate_admission(&at_cutoff, candidate, &policy)
                        .is_admitted(),
                    "{held_language:?} against {candidate_language:?}"
                );
                grab.history_cutoff_reached = false;
                let below =
                    AdmissionSubject::new(AdmissionScope::Title, []).with_queued(vec![grab]);
                assert!(
                    crate::admission::evaluate_admission(&below, candidate, &policy).is_admitted(),
                    "below its cutoff the ladder admits {candidate_language:?}"
                );
            }
        }

        /// …and through the real gate: a same-tier candidate scoring 600 over a
        /// bar of 300 is eligible while `cutoff_score` is 500, and refused once
        /// the bar reaches it.
        #[test]
        fn a_format_cutoff_target_is_still_grabbable() {
            let title = make_title();
            let subject = title_subject(&title);
            let mut candidate = make_candidate("Nightfall.2022.1080p.WEB-DL", None);
            candidate.quality_profile_decision = Some(allowed_quality_decision(600));

            let profile = QualityProfile::default();
            let thresholds = AcquisitionThresholds::default();
            let now = Utc::now();
            let db_blocklist =
                crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
            let no_minimum_seeders = HashMap::new();
            let no_unmonitored = HashSet::new();

            let evaluate = |admission: &AdmissionSubject| {
                let context = AutoCandidateEvaluationContext {
                    title: &title,
                    subject: &subject,
                    admission,
                    profile: &profile,
                    thresholds: &thresholds,
                    incumbent_at_cutoff: incumbent_at_cutoff(
                        true,
                        admission,
                        Some(500),
                        &DEFAULT_ORDER,
                    ),
                    is_rss_lane: true,
                    user_invoked: false,
                    oldest_overlapping_pending_published_at: None,
                    now: &now,
                    dl_snapshot: None,
                    db_blocklist: &db_blocklist,
                    existing_files: &[],
                    delay_profiles: &[],
                    failed_routes: None,
                    minimum_seeders: &no_minimum_seeders,
                    unmonitored_episode_ids: &no_unmonitored,
                };
                evaluate_auto_candidate(&candidate, &context)
            };

            let below = holding_at(300);
            assert_eq!(evaluate(&below), ReleaseAutoDecisionCode::Eligible);
            let at = holding_at(600);
            assert_eq!(
                evaluate(&at),
                ReleaseAutoDecisionCode::CutoffReached,
                "once the bar reaches the score cutoff the scope really is finished"
            );
        }

        /// A scope below cutoff never consults the candidate at all: the gate is
        /// the *scope's* state first.
        #[test]
        fn a_scope_below_cutoff_is_not_gated() {
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 0, 100).with_revision_policy(Some("GRP"), false),
                    &holding(0, 1),
                    false,
                    true,
                    &now(),
                ),
                None
            );
        }

        /// Sonarr's `QualityCutoffNotMet`: at cutoff, a plain release of the
        /// same quality has nothing to offer.
        #[test]
        fn a_non_revision_candidate_at_cutoff_is_refused() {
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 0, 9_000).with_revision_policy(Some("GRP"), false),
                    &holding(0, 1),
                    true,
                    true,
                    &now(),
                ),
                Some(ReleaseAutoDecisionCode::CutoffReached)
            );
        }

        /// …and the point of the whole change: a PROPER of the file at cutoff
        /// gets through. This is what the three lane-level
        /// `if cutoff_reached { return }` short-circuits made impossible.
        #[test]
        fn a_proper_escapes_the_cutoff_on_the_feed_lane() {
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 1, 100).with_revision_policy(Some("GRP"), false),
                    &holding(0, 1),
                    true,
                    true,
                    &now(),
                ),
                None
            );
        }

        /// A better *tier* is not a revision upgrade, so it stays refused at
        /// cutoff — Scryer's cutoff means "good enough", and Sonarr's
        /// `IsRevisionUpgrade` is same-quality by construction.
        #[test]
        fn a_better_tier_candidate_is_still_refused_at_cutoff() {
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(0), 1, 9_000).with_revision_policy(Some("GRP"), false),
                    &holding(0, 1),
                    true,
                    true,
                    &now(),
                ),
                Some(ReleaseAutoDecisionCode::CutoffReached)
            );
        }

        /// Sonarr's `ProperSpecification`: a PROPER for a file imported more
        /// than a week ago is declined on age, with its own reason code so an
        /// operator can tell it from a plain cutoff.
        #[test]
        fn a_proper_for_a_week_old_file_is_refused_on_the_feed_lane() {
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 1, 100).with_revision_policy(Some("GRP"), false),
                    &holding(0, 30),
                    true,
                    true,
                    &now(),
                ),
                Some(ReleaseAutoDecisionCode::ProperForOldFile)
            );
        }

        /// …and it is feed-only. `ProperSpecification.cs` accepts unconditionally
        /// when a search produced the candidate, so an operator's search (or the
        /// convergence lane, which annotates through the same path) is not
        /// subject to the age guard.
        #[test]
        fn the_old_file_guard_does_not_bind_an_active_search() {
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 1, 100).with_revision_policy(Some("GRP"), false),
                    &holding(0, 30),
                    true,
                    false,
                    &now(),
                ),
                None
            );
        }

        /// An unoccupied scope cannot be at cutoff, but if a lane ever says it
        /// is, "no incumbent" must not read as "revision upgrade".
        #[test]
        fn an_unoccupied_scope_has_nothing_to_be_a_revision_of() {
            let empty = AdmissionSubject::new(AdmissionScope::Title, []);
            assert!(!candidate_is_revision_upgrade(
                CandidateFacts::new(Some(1), 2, 100).with_revision_policy(Some("GRP"), false),
                &empty
            ));
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 2, 100).with_revision_policy(Some("GRP"), false),
                    &empty,
                    true,
                    true,
                    &now(),
                ),
                Some(ReleaseAutoDecisionCode::CutoffReached)
            );
        }

        /// The window boundary, read the way Sonarr reads it: **midnight** minus
        /// seven days, against the file's import time — not a rolling 168 hours.
        #[test]
        fn the_proper_window_closes_at_utc_midnight_minus_seven_days() {
            use crate::acquisition_policy::file_predates_proper_window;
            let now = now();
            // Midnight − 7 days is 2026-08-14T00:00:00Z.
            assert!(file_predates_proper_window(
                Some("2026-08-13T23:59:59Z"),
                &now
            ));
            assert!(!file_predates_proper_window(
                Some("2026-08-14T00:00:00Z"),
                &now
            ));
            // 7 days and 2 hours ago is *inside* the window, because the
            // boundary is a calendar day rather than an elapsed duration.
            assert!(!file_predates_proper_window(
                Some("2026-08-14T10:00:00Z"),
                &now
            ));
            // An absent or unreadable import time never refuses.
            assert!(!file_predates_proper_window(None, &now));
            assert!(!file_predates_proper_window(Some("whenever"), &now));
        }

        /// **Final review M1.** The old-file guard is cutoff-independent. A
        /// PROPER for a month-old file is declined on the feed lane whether or
        /// not the scope has reached its cutoff — Sonarr's `ProperSpecification`
        /// never looks at the cutoff — and a PROPER for a fresh below-cutoff
        /// file is still the revision upgrade the ladder admits.
        #[test]
        fn the_old_file_guard_binds_below_the_cutoff_too() {
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 1, 100).with_revision_policy(Some("GRP"), false),
                    &holding(0, 30),
                    false,
                    true,
                    &now(),
                ),
                Some(ReleaseAutoDecisionCode::ProperForOldFile),
                "a below-cutoff scope holding an old file must still refuse the PROPER on the feed lane"
            );
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 1, 100).with_revision_policy(Some("GRP"), false),
                    &holding(0, 1),
                    false,
                    true,
                    &now(),
                ),
                None,
                "a PROPER over a fresh below-cutoff file is an ordinary revision upgrade"
            );
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 1, 100).with_revision_policy(Some("GRP"), false),
                    &holding(0, 30),
                    false,
                    false,
                    &now(),
                ),
                None,
                "an active search is never subject to the age guard"
            );
        }

        /// The guard reads every incumbent, not only the best: a pack or
        /// multi-episode scope whose weaker member is a month old still refuses
        /// the PROPER that would replace it.
        #[test]
        fn the_old_file_guard_reads_every_incumbent_not_only_the_best() {
            let member = |id: &str, score: i32, days_ago: i64, covers: &str| {
                (
                    Incumbent {
                        tier_index: Some(1),
                        revision: 0,
                        file_id: id.to_string(),
                        file_path: format!("/data/TV/{id}.mkv"),
                        release_group: Some("GRP".into()),
                        score,
                        language: Default::default(),
                        covers: vec![covers.to_string()],
                        created_at: (now() - chrono::Duration::days(days_ago)).to_rfc3339(),
                    },
                    true,
                )
            };
            let subject = AdmissionSubject::new(
                AdmissionScope::Episodes(vec!["ep-01".to_string(), "ep-02".to_string()]),
                [
                    member("fresh", 950, 1, "ep-01"),
                    member("old", 900, 30, "ep-02"),
                ],
            );
            assert_eq!(
                cutoff_refusal(
                    CandidateFacts::new(Some(1), 1, 100).with_revision_policy(Some("GRP"), false),
                    &subject,
                    false,
                    true,
                    &now(),
                ),
                Some(ReleaseAutoDecisionCode::ProperForOldFile),
                "the best incumbent is fresh, but the PROPER would also replace the old one"
            );
        }
    }

    /// Sonarr's `MonitoredEpisodeSpecification`: a batch that reaches
    /// into an episode nobody is monitoring brings unwanted bytes with the
    /// wanted ones, and there is no way to take half a file.
    #[test]
    fn a_batch_touching_an_unmonitored_episode_is_refused() {
        let title = make_title();
        let subject = episode_set_subject(&title, &["episode-1", "episode-2"]);
        let mut candidate = make_candidate("Nightfall.S01E01-E02.1080p.WEB-DL", None);
        candidate.quality_profile_decision = Some(allowed_quality_decision(900));
        candidate.coverage_scope = Some(SubmissionScope::EpisodeSet {
            episode_ids: vec!["episode-1".to_string(), "episode-2".to_string()],
        });

        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let admission = empty_admission();
        let unmonitored: HashSet<String> = ["episode-2".to_string()].into_iter().collect();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &admission,
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &unmonitored,
        };
        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::EpisodeNotMonitored
        );

        // An operator-started search skips the monitored check the way
        // Sonarr's spec does for user searches: the same batch is fine.
        let context = AutoCandidateEvaluationContext {
            user_invoked: true,
            ..context
        };
        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::Eligible
        );

        // Every episode monitored: the same batch is fine.
        let all_monitored = HashSet::new();
        let context = AutoCandidateEvaluationContext {
            user_invoked: false,
            unmonitored_episode_ids: &all_monitored,
            ..context
        };
        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    /// A **Collection** scope is exempt. A season pack's scope already *is* its
    /// monitored members, and refusing the whole season because one episode is
    /// unmonitored would reintroduce the partial-monitoring trap.
    #[test]
    fn a_season_pack_is_exempt_from_the_unmonitored_refusal() {
        let title = make_title();
        let mut subject = episode_set_subject(&title, &["episode-1", "episode-2"]);
        subject.submission_scope = SubmissionScope::Collection {
            collection_id: "season-1".to_string(),
        };
        let mut candidate = make_candidate("Nightfall.S01.1080p.WEB-DL", None);
        candidate.quality_profile_decision = Some(allowed_quality_decision(900));
        candidate.coverage_scope = Some(SubmissionScope::EpisodeSet {
            episode_ids: vec!["episode-1".to_string(), "episode-2".to_string()],
        });

        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let admission = empty_admission();
        let unmonitored: HashSet<String> = ["episode-2".to_string()].into_iter().collect();
        let context = AutoCandidateEvaluationContext {
            title: &title,
            subject: &subject,
            admission: &admission,
            profile: &profile,
            thresholds: &thresholds,
            incumbent_at_cutoff: false,
            is_rss_lane: false,
            user_invoked: false,
            oldest_overlapping_pending_published_at: None,
            now: &now,
            dl_snapshot: None,
            db_blocklist: &db_blocklist,
            existing_files: &[],
            delay_profiles: &[],
            failed_routes: None,
            minimum_seeders: &no_minimum_seeders,
            unmonitored_episode_ids: &unmonitored,
        };
        assert_eq!(
            evaluate_auto_candidate(&candidate, &context),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    /// There is no recency cooldown on a grab: Sonarr has none, and Scryer's
    /// was the only thing that could refuse an admitted release for no reason
    /// other than *when* the scope was last touched. A pack that upgrades
    /// occupied members and a pack that fills a missing one are both grabbed,
    /// however recently the anchor episode was searched or imported.
    #[test]
    fn a_recently_searched_scope_no_longer_holds_off_an_admitted_pack() {
        let title = make_title();
        let episode_ids = ["episode-1", "episode-2"];
        let mut subject = episode_set_subject(&title, &episode_ids);
        subject.submission_scope = SubmissionScope::Collection {
            collection_id: "season-1".to_string(),
        };

        let profile = QualityProfile::default();
        let thresholds = AcquisitionThresholds::default();
        let now = Utc::now();
        let db_blocklist = crate::app_usecase_discovery::TitleReleaseBlocklistSignatures::default();
        let no_minimum_seeders = HashMap::new();
        let unmonitored = HashSet::new();

        const PACK: &str = "Nightfall.S01.1080p.WEB-DL-FIXTUREGRP";
        // Same tier as the incumbents, so only the score delta is in play.
        let tier_index = crate::quality_profile::quality_tier_index(
            &profile.criteria,
            crate::parse_release_metadata(PACK).quality.as_deref(),
        );
        let incumbent_score = 900;
        let pack_scoring = |score: i32| {
            let mut candidate = make_candidate(PACK, None);
            let mut decision = allowed_quality_decision(score);
            decision.tier_index = tier_index;
            candidate.quality_profile_decision = Some(decision);
            candidate.coverage_scope = Some(SubmissionScope::EpisodeSet {
                episode_ids: episode_ids.iter().map(|id| (*id).to_string()).collect(),
            });
            candidate
        };
        let member = |id: &str| {
            (
                crate::admission::Incumbent {
                    tier_index,
                    revision: 0,
                    file_id: format!("file-{id}"),
                    file_path: format!("/data/TV/Nightfall/{id}.mkv"),
                    release_group: None,
                    score: incumbent_score,
                    language: Default::default(),
                    covers: vec![id.to_string()],
                    created_at: (now - chrono::Duration::hours(2)).to_rfc3339(),
                },
                true,
            )
        };
        let pack_admission = |members: &[&str]| {
            crate::admission::AdmissionSubject::new(
                crate::admission::AdmissionScope::Episodes(
                    episode_ids.iter().map(|id| (*id).to_string()).collect(),
                ),
                members.iter().map(|id| member(id)).collect::<Vec<_>>(),
            )
            .per_member()
        };
        let decide = |candidate: &IndexerSearchResult,
                      admission: &crate::admission::AdmissionSubject| {
            let context = AutoCandidateEvaluationContext {
                title: &title,
                subject: &subject,
                admission,
                profile: &profile,
                thresholds: &thresholds,
                incumbent_at_cutoff: false,
                is_rss_lane: true,
                user_invoked: false,
                oldest_overlapping_pending_published_at: None,
                now: &now,
                dl_snapshot: None,
                db_blocklist: &db_blocklist,
                existing_files: &[],
                delay_profiles: &[],
                failed_routes: None,
                minimum_seeders: &no_minimum_seeders,
                unmonitored_episode_ids: &unmonitored,
            };
            evaluate_auto_candidate(candidate, &context)
        };

        // A true upgrade: every member is occupied and the pack clears the
        // same-tier delta by the smallest admitting margin — the shape a recency
        // cooldown would refuse, on a scope whose members landed an hour ago.
        let upgrade = pack_scoring(incumbent_score + thresholds.same_tier_min_delta);
        let fully_occupied = pack_admission(&episode_ids);
        assert_eq!(
            decide(&upgrade, &fully_occupied),
            ReleaseAutoDecisionCode::Eligible,
            "an admitted upgrade is grabbed however recently the scope was filled"
        );

        // A fill: episode-2 has no file. The pack scores *below* the one member
        // that landed — exactly the e2e season-pack shape — and is fetched.
        let weaker_fill = pack_scoring(incumbent_score - 91);
        let one_member_missing = pack_admission(&["episode-1"]);
        assert_eq!(
            decide(&weaker_fill, &one_member_missing),
            ReleaseAutoDecisionCode::Eligible,
            "a pack filling a missing member is grabbed"
        );
        assert_eq!(
            decide(&upgrade, &one_member_missing),
            ReleaseAutoDecisionCode::Eligible
        );
    }

    // ── The anti-loop check and unmonitored episodes ─────────────────────────

    mod already_imported {
        use super::*;

        fn subject_holding(file: &TitleMediaFile) -> crate::admission::AdmissionSubject {
            crate::admission::AdmissionSubject::new(
                crate::admission::AdmissionScope::Episodes(vec!["episode-1".to_string()]),
                [(
                    crate::admission::Incumbent {
                        tier_index: Some(1),
                        revision: 0,
                        file_id: file.id.clone(),
                        file_path: file.file_path.clone(),
                        release_group: None,
                        score: 900,
                        language: Default::default(),
                        covers: vec!["episode-1".to_string()],
                        created_at: file.created_at.clone(),
                    },
                    true,
                )],
            )
        }

        /// Re-grabbing the identical release is never an upgrade, whichever name
        /// the row remembers it by.
        #[test]
        fn the_same_release_is_recognised_by_every_name_the_row_keeps() {
            const RELEASE: &str = "Nightfall.S01E01.1080p.WEB-DL-GRP";
            let release = RELEASE;
            let mutations: [fn(&mut TitleMediaFile); 4] = [
                |file| file.grabbed_release_title = Some(RELEASE.to_string()),
                |file| file.scene_name = Some(RELEASE.to_string()),
                |file| file.file_path = format!("/data/TV/Nightfall/{RELEASE}.mkv"),
                |file| {
                    file.original_file_path = Some(format!("/downloads/{RELEASE}/{RELEASE}.mkv"));
                },
            ];
            for mutate in mutations {
                let mut file = make_media_file("Something.Else", Some("episode-1"));
                file.grabbed_release_title = None;
                file.scene_name = None;
                file.original_file_path = None;
                mutate(&mut file);
                let subject = subject_holding(&file);
                assert!(
                    candidate_matches_existing_media_file(
                        &make_candidate(release, None),
                        std::slice::from_ref(&file),
                        &subject,
                    ),
                    "the identical release was not recognised: {file:?}"
                );
                let compact = crate::MediaFileCutoffSummary::from(&file);
                assert!(candidate_matches_existing_media_file(
                    &make_candidate(release, None),
                    std::slice::from_ref(&compact),
                    &subject,
                ));
            }
        }

        /// **The defect.** The old rule matched on `contains` against whole
        /// paths, so `Nightfall.S01E01.1080p-GRP` matched a stored path of
        /// `.../Nightfall.S01E01.1080p-GRP.PROPER.mkv` — and the PROPER of a
        /// release already on disk reported "already active" and could never be
        /// grabbed. Comparing file *stems* exactly is what fixes it, and it is
        /// what makes the revision comparison reachable at all.
        #[test]
        fn a_proper_of_a_release_on_disk_is_still_grabbable() {
            let mut file = make_media_file("Nightfall.S01E01.1080p.WEB-DL-GRP", Some("episode-1"));
            file.grabbed_release_title = Some("Nightfall.S01E01.1080p.WEB-DL-GRP".to_string());
            file.scene_name = None;
            file.file_path = "/data/TV/Nightfall/Nightfall.S01E01.1080p.WEB-DL-GRP.mkv".to_string();
            file.original_file_path = None;
            let subject = subject_holding(&file);

            assert!(!candidate_matches_existing_media_file(
                &make_candidate("Nightfall.S01E01.1080p.WEB-DL.PROPER-GRP", None),
                std::slice::from_ref(&file),
                &subject,
            ));
            // …and the release itself is still recognised, so the anti-loop
            // guard has not simply been switched off.
            assert!(candidate_matches_existing_media_file(
                &make_candidate("Nightfall.S01E01.1080p.WEB-DL-GRP", None),
                std::slice::from_ref(&file),
                &subject,
            ));
        }

        /// Membership is by the subject's incumbent ids, so a file that is not
        /// in the scope cannot report a match — which is what the old scalar
        /// `episode_id` filter got wrong for every pack, batch, title and link
        /// scope (it matched *any* file of the title).
        #[test]
        fn a_file_outside_the_scope_is_not_consulted() {
            let release = "Nightfall.S01E01.1080p.WEB-DL-GRP";
            let mut file = make_media_file(release, Some("episode-1"));
            file.grabbed_release_title = Some(release.to_string());
            let empty_subject = crate::admission::AdmissionSubject::new(
                crate::admission::AdmissionScope::Episodes(vec!["episode-1".to_string()]),
                [],
            );

            assert!(!candidate_matches_existing_media_file(
                &make_candidate(release, None),
                std::slice::from_ref(&file),
                &empty_subject,
            ));
        }
    }
}
