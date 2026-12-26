//! The request input document and the reads that fill it.
//!
//! Two halves, deliberately separated:
//!
//! - [`build_request_input`] is **pure**. Context in, document out, no clock, no
//!   repository. Every rule about how a fact turns into an [`Observation`] —
//!   what makes it `unknown` rather than `absent`, which certification is the
//!   one that ranks, how an age in days is derived — lives here and is unit
//!   testable without a harness.
//! - [`AppUseCase::assemble_request_input_context`] is the async half: it
//!   performs each read exactly once and hands the result over.
//!
//! # Unknown is not absent
//!
//! The distinction is the entire safety story. `absent` means a source answered
//! and there is no value ("this film carries no US certification"); a rule reads
//! that as a real answer. `unknown` means Scryer could not find out, and the
//! policy core holds any rule that reads it, which arbitrates to manual review.
//! Everything derived from a snapshot group the enrichment could not establish
//! is `unknown`; everything a source answered "nothing" to is `absent`, with the
//! reason recorded so an approver sees *why*.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use scryer_domain::{
    AppPermission, ExternalAccountStatus, ExternalId, Library, LibraryPermission, ListScope,
    MediaFacet, MediaRequestOrigin, MonitorSelection, User, UserAccountKind,
};
use scryer_rules::request::{
    Observation, REQUEST_INPUT_SCHEMA_VERSION, RequestAwardDoc, RequestCertificationDoc,
    RequestClockDoc, RequestDoc, RequestFactsDoc, RequestInput, RequestLibraryDoc, RequestListDoc,
    RequestRequesterDoc, certification_rank_for_label, max_resolution_for_quality_tiers,
};

use crate::disk::capacity::reason::CapacityReason;
use crate::media_requests::snapshot::{MediaRequestMetadataSnapshot, SNAPSHOT_GROUP_ALL};
use crate::ports::TitleExternalIdLookup;
use crate::{AppResult, AppUseCase};

/// Snapshot group names the fact builder asks [`MediaRequestMetadataSnapshot::is_missing`]
/// about. They match the group vocabulary written into `missing`.
const GROUP_CONTENT_RATINGS: &str = "content_ratings";
const GROUP_GENRES: &str = "genres";
const GROUP_MDBLIST: &str = "mdblist";
const GROUP_RATINGS: &str = "ratings";
const GROUP_AWARDS: &str = "awards";

/// A fact Scryer could not observe, so it held the rules that read it. The
/// codes in [`FactAbsence`] say a fact is absent, which is an answer and
/// holds nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestHoldReason {
    /// A snapshot group the enrichment could not establish.
    MetadataUnavailable,
    /// The source has not been read for this title yet.
    NotYetCollected,
    /// A catalog read failed.
    CatalogUnavailable,
    /// The requester's created titles could not be counted.
    RequesterTitlesUnavailable,
    /// The requester's earlier requests could not be read.
    RequestHistoryUnavailable,
    /// The requester's leases could not be read.
    LifecycleClaimsUnavailable,
    /// The draft's quality profile could not be read.
    QualityProfileUnavailable,
    /// A watch-later list has not completed a sync, or its last one failed.
    WatchlistNotSynced,
    /// A watch-later list's last sync is older than its freshness window.
    WatchlistStale,
    /// The list store could not be read.
    ListStoreUnreadable,
    /// The list exclusion store could not be read.
    ListExclusionsUnavailable,
    /// The target library has no usable root.
    StorageRootUnavailable,
    /// No capacity sample of the root since startup.
    StorageNotSampled,
    /// The root's capacity sample is older than two sampling intervals.
    StorageSampleStale,
    /// The root's newest capacity sample could not read the filesystem.
    StorageCapacityUnavailable,
}

impl RequestHoldReason {
    pub const ALL: [Self; 15] = [
        Self::MetadataUnavailable,
        Self::NotYetCollected,
        Self::CatalogUnavailable,
        Self::RequesterTitlesUnavailable,
        Self::RequestHistoryUnavailable,
        Self::LifecycleClaimsUnavailable,
        Self::QualityProfileUnavailable,
        Self::WatchlistNotSynced,
        Self::WatchlistStale,
        Self::ListStoreUnreadable,
        Self::ListExclusionsUnavailable,
        Self::StorageRootUnavailable,
        Self::StorageNotSampled,
        Self::StorageSampleStale,
        Self::StorageCapacityUnavailable,
    ];

    /// The code as stored and sent. Released codes are API.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MetadataUnavailable => "metadata_unavailable",
            Self::NotYetCollected => "not_yet_collected",
            Self::CatalogUnavailable => "catalog_unavailable",
            Self::RequesterTitlesUnavailable => "requester_titles_unavailable",
            Self::RequestHistoryUnavailable => "request_history_unavailable",
            Self::LifecycleClaimsUnavailable => "lifecycle_claims_unavailable",
            Self::QualityProfileUnavailable => "quality_profile_unavailable",
            Self::WatchlistNotSynced => "watchlist_not_synced",
            Self::WatchlistStale => "watchlist_stale",
            Self::ListStoreUnreadable => "list_store_unreadable",
            Self::ListExclusionsUnavailable => "list_exclusions_unavailable",
            Self::StorageRootUnavailable => "storage_root_unavailable",
            Self::StorageNotSampled => CapacityReason::NotSampled.code(),
            Self::StorageSampleStale => CapacityReason::SampleStale.code(),
            Self::StorageCapacityUnavailable => CapacityReason::CapacityUnavailable.code(),
        }
    }

    /// `None` for a code this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.as_str() == code)
    }
}

impl From<CapacityReason> for RequestHoldReason {
    fn from(reason: CapacityReason) -> Self {
        match reason {
            CapacityReason::NotSampled => Self::StorageNotSampled,
            CapacityReason::SampleStale => Self::StorageSampleStale,
            CapacityReason::CapacityUnavailable => Self::StorageCapacityUnavailable,
        }
    }
}

crate::reason_codes! {
    /// Why a request fact is absent: the source answered, and this is the
    /// answer. Stable API: these codes reach rule authors through
    /// `input.observations`, as those of [`RequestHoldReason`] do. Reword
    /// nothing here; add new codes instead.
    pub enum FactAbsence {
        /// A series-shape fact asked of a movie.
        NotASeries => "not_a_series",
        /// A release-date fact asked of a series.
        NotAMovie => "not_a_movie",
        /// No dated episode airs after the evaluation day.
        NoScheduledEpisode => "no_scheduled_episode",
        /// The movie has no theatrical release date.
        NoTheatricalReleaseDate => "no_theatrical_release_date",
        /// The movie has no digital release date.
        NoDigitalReleaseDate => "no_digital_release_date",
        /// The movie has no physical release date.
        NoPhysicalReleaseDate => "no_physical_release_date",
        /// The movie has no release date of any kind.
        NoReleaseDate => "no_release_date",
        /// The movie has a release on or before the evaluation day.
        AlreadyReleased => "already_released",
        /// The requester has no linked watch-later list.
        NoWatchlistLinked => "no_watchlist_linked",
        /// The title is not on any of the requester's watch-later lists.
        NotOnAWatchlist => "not_on_a_watchlist",
        /// No age rating is on record.
        NoAgeRating => "no_age_rating",
        /// No certification is on record.
        NoCertifications => "no_certifications",
        /// No United States certification is on record.
        NoUsCertification => "no_us_certification",
        /// The United States certification has no place in the ranking.
        UnrankableCertification => "unrankable_certification",
        /// No Common Sense rating is on record.
        NoCommonsenseRating => "no_commonsense_rating",
        /// No genre is on record.
        NoGenres => "no_genres",
        /// No canonical tag is on record.
        NoCanonicalTags => "no_canonical_tags",
        /// No theme is on record.
        NoThemes => "no_themes",
        /// No rating is on record.
        NoRating => "no_rating",
        /// No rating from another source is on record.
        NoExternalRatings => "no_external_ratings",
        /// No TMDB vote average is on record.
        NoTmdbVoteAverage => "no_tmdb_vote_average",
        /// No TMDB vote count is on record.
        NoTmdbVoteCount => "no_tmdb_vote_count",
        /// No popularity figure is on record.
        NoPopularity => "no_popularity",
        /// No runtime is on record.
        NoRuntime => "no_runtime",
        /// No original language is on record.
        NoOriginalLanguage => "no_original_language",
        /// No country is on record.
        NoCountry => "no_country",
        /// No network is on record.
        NoNetwork => "no_network",
        /// No studio is on record.
        NoStudio => "no_studio",
        /// No content status is on record.
        NoContentStatus => "no_content_status",
        /// No first air date is on record.
        NoFirstAired => "no_first_aired",
        /// The release date on record is not a date.
        UnparseableReleaseDate => "unparseable_release_date",
        /// The quality profile lists no quality.
        NoQualityTiers => "no_quality_tiers",
        /// No quality in the profile names a resolution.
        NoResolutionInQualityTiers => "no_resolution_in_quality_tiers",
        /// The requester has not requested anything before.
        NeverRequested => "never_requested",
    }
}

/// The facts drawn from the requester's watch-later lists.
pub(crate) const WATCHLIST_FACT_NAMES: &[&str] =
    &["on_requester_watchlist", "requester_watchlist_days"];

/// The facts drawn from the draft's quality profile.
pub(crate) const QUALITY_FACT_NAMES: &[&str] = &[
    "quality_profile_tiers",
    "quality_profile_max_resolution",
    "quality_profile_allows_upgrades",
];

/// The facts drawn from what the catalog and other requests hold for the
/// identity, demand included.
pub(crate) const CATALOG_FACT_NAMES: &[&str] = &[
    "exists_in_library_ids",
    "previous_request_count",
    "previously_denied",
    "previously_approved",
    "other_requester_count",
    "pending_by_other_requester",
];

/// The facts drawn from the requester's own request history and leases.
pub(crate) const REQUESTER_HISTORY_FACT_NAMES: &[&str] = &[
    "pending_request_count",
    "approved_last_30d",
    "denied_last_30d",
    "total_approved",
    "active_lease_count",
    "days_since_last_request",
];

/// The target library's title count.
pub(crate) const LIBRARY_TITLE_COUNT_FACT_NAMES: &[&str] = &["library_title_count"];

/// Whether the list that submitted the draft excludes it.
pub(crate) const LIST_EXCLUSION_FACT_NAMES: &[&str] = &["list_excluded"];

/// How many titles the requester already has in the target library.
pub(crate) const REQUESTER_TITLES_FACT_NAMES: &[&str] = &["requester_titles_in_library_count"];

/// The one fact a bad-file report carries: whether the reporter asked for the
/// reported media.
pub(crate) const REPORT_REQUESTER_RELATIONSHIP_FACT_NAMES: &[&str] =
    &["report.reporter_requested_media"];

/// Whether any of the report rules `policies` may read
/// [`REPORT_REQUESTER_RELATIONSHIP_FACT_NAMES`], each rule parsed once.
pub(crate) fn report_rules_read_requester_relationship<'a>(
    policies: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> bool {
    policies.into_iter().any(|(rego_source, rule_set_id)| {
        scryer_rules::validation::request_rule_may_read_fact_families(
            rego_source,
            rule_set_id,
            &[REPORT_REQUESTER_RELATIONSHIP_FACT_NAMES],
        )
        .first()
        .copied()
        .unwrap_or(true)
    })
}

/// Which fact families an evaluation reads. A family left unread costs no
/// read, and its facts read unknown as not yet collected; it is left unread
/// only when no loaded rule can read any of its facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestFactReads {
    pub quality: bool,
    pub catalog: bool,
    pub requester_history: bool,
    pub library_title_count: bool,
    pub watchlist: bool,
    pub list_exclusion: bool,
    pub requester_titles: bool,
}

impl RequestFactReads {
    /// Read every family.
    pub const ALL: Self = Self {
        quality: true,
        catalog: true,
        requester_history: true,
        library_title_count: true,
        watchlist: true,
        list_exclusion: true,
        requester_titles: true,
    };

    /// Read no optional family.
    pub const NONE: Self = Self {
        quality: false,
        catalog: false,
        requester_history: false,
        library_title_count: false,
        watchlist: false,
        list_exclusion: false,
        requester_titles: false,
    };

    /// The families any of `policies` may read, each rule parsed once.
    pub(crate) fn for_policies<'a>(policies: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        const FAMILIES: [&[&str]; 7] = [
            QUALITY_FACT_NAMES,
            CATALOG_FACT_NAMES,
            REQUESTER_HISTORY_FACT_NAMES,
            LIBRARY_TITLE_COUNT_FACT_NAMES,
            WATCHLIST_FACT_NAMES,
            LIST_EXCLUSION_FACT_NAMES,
            REQUESTER_TITLES_FACT_NAMES,
        ];
        let mut reads = [false; 7];
        for (rego_source, rule_set_id) in policies {
            let rule_reads = scryer_rules::validation::request_rule_may_read_fact_families(
                rego_source,
                rule_set_id,
                &FAMILIES,
            );
            for (read, rule_read) in reads.iter_mut().zip(rule_reads) {
                *read |= rule_read;
            }
        }
        let [
            quality,
            catalog,
            requester_history,
            library_title_count,
            watchlist,
            list_exclusion,
            requester_titles,
        ] = reads;
        Self {
            quality,
            catalog,
            requester_history,
            library_title_count,
            watchlist,
            list_exclusion,
            requester_titles,
        }
    }

    /// The fact names of every family this leaves unread.
    fn unread_fact_names(self) -> impl Iterator<Item = &'static str> {
        [
            (self.quality, QUALITY_FACT_NAMES),
            (self.catalog, CATALOG_FACT_NAMES),
            (self.requester_history, REQUESTER_HISTORY_FACT_NAMES),
            (self.library_title_count, LIBRARY_TITLE_COUNT_FACT_NAMES),
            (self.watchlist, WATCHLIST_FACT_NAMES),
            (self.list_exclusion, LIST_EXCLUSION_FACT_NAMES),
            (self.requester_titles, REQUESTER_TITLES_FACT_NAMES),
        ]
        .into_iter()
        .filter(|(read, _)| !read)
        .flat_map(|(_, names)| names.iter().copied())
    }
}

impl Default for RequestFactReads {
    fn default() -> Self {
        Self::ALL
    }
}

/// A watch-later list is fresh for eight of its sync intervals, and never
/// less than two days: the same window lifecycle watchlist facts use.
fn watchlist_freshness_window(interval_seconds: i64) -> chrono::Duration {
    chrono::Duration::seconds(interval_seconds.max(0).saturating_mul(8))
        .max(chrono::Duration::hours(48))
}

/// Country codes that count as the United States certification. The rank ladder
/// [`certification_rank_for_label`] implements is the US one, so ranking a
/// German FSK label against it would be a category error; a title with only
/// foreign certifications leaves the label absent and the rank with it.
const US_COUNTRY_CODES: [&str; 4] = ["us", "usa", "united states", "united states of america"];

/// The draft a rule is evaluated against — the same shape whether it came from
/// a pre-flight preview, a submit, or an edit of a pending request.
#[derive(Clone, Debug)]
pub struct RequestDraft {
    pub facet: MediaFacet,
    pub title: String,
    pub year: Option<i32>,
    pub external_ids: Vec<ExternalId>,
    pub identity_fingerprint: String,
    pub quality_profile_id: Option<String>,
    pub quality_profile_name: Option<String>,
    pub monitor_type: Option<String>,
    pub monitor_selection: Option<MonitorSelection>,
    /// `None` means forever.
    pub requested_lease_days: Option<i64>,
    /// `None` leaves it to the library; `Some(vec![])` asks for no requirement.
    pub requested_required_audio_languages: Option<Vec<String>>,
    /// `None` leaves it to the library.
    pub requested_preferred_audio_languages: Option<Vec<String>>,
    pub origin: MediaRequestOrigin,
    /// The item's rank on the list that submitted it, when the list ranks it.
    pub list_rank: Option<i64>,
}

/// The quality profile the draft names, resolved once.
#[derive(Clone, Debug)]
pub struct RequestQualityContext {
    pub tiers: Vec<String>,
    pub allow_upgrades: bool,
}

/// What the catalog knows about this identity.
#[derive(Clone, Debug, Default)]
pub struct RequestCatalogContext {
    /// Libraries of the same facet that already hold the identity, excluding
    /// the request's own target library.
    pub exists_in_library_ids: Vec<String>,
    pub previous_request_count: i64,
    pub previously_denied: bool,
    pub previously_approved: bool,
    /// Distinct people other than the requester who created or joined a
    /// request for this identity.
    pub other_requester_count: i64,
    /// Someone other than the requester has a pending request for it.
    pub pending_by_other_requester: bool,
    /// False when a read failed; every catalog fact then reads unknown.
    pub readable: bool,
}

/// The requester's own watch-later lists, as they bear on this title.
#[derive(Clone, Debug)]
pub enum RequestWatchlistContext {
    /// The requester has no linked watch-later list.
    NotLinked,
    /// A list exists but cannot be trusted or read; the code says why.
    Unavailable(RequestHoldReason),
    /// The lists are current. `first_seen_at` is when the title first
    /// appeared on any of them, `None` when it is on none.
    Known {
        first_seen_at: Option<DateTime<Utc>>,
    },
}

/// The capacity of the target library's root, from the capacity sampler.
#[derive(Clone, Debug)]
pub struct RequestStorageContext {
    /// The root a new title would land on, `None` when the library has none.
    pub root_id: Option<String>,
    /// The figures, or the reason code they are unknown.
    pub capacity: Result<RequestStorageFigures, RequestHoldReason>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RequestStorageFigures {
    pub sampled_at: DateTime<Utc>,
    pub available_bytes: i64,
    pub total_bytes: i64,
    pub available_percent: f64,
}

impl RequestStorageContext {
    /// A library with no root to sample.
    pub fn no_root() -> Self {
        Self {
            root_id: None,
            capacity: Err(RequestHoldReason::StorageRootUnavailable),
        }
    }
}

/// What the instance knows about this requester's own history.
#[derive(Clone, Debug, Default)]
pub struct RequestRequesterHistoryContext {
    pub pending_request_count: i64,
    pub approved_last_30d: i64,
    pub denied_last_30d: i64,
    pub total_approved: i64,
    /// `None` when the claim store could not be read — distinct from zero.
    pub active_lease_count: Option<i64>,
    /// `None` is a real answer: this person has never submitted anything.
    pub last_request_at: Option<DateTime<Utc>>,
    /// False when a read failed; the four counters then read unknown.
    pub readable: bool,
}

/// Everything one evaluation needs, already read.
#[derive(Clone, Debug)]
pub struct RequestInputContext {
    pub evaluation_time: DateTime<Utc>,
    pub requester: RequestRequesterDoc,
    pub library: RequestLibraryDoc,
    pub request: RequestDoc,
    pub snapshot: MediaRequestMetadataSnapshot,
    /// `None` when the draft's profile could not be resolved; the three quality
    /// facts then read unknown rather than defaulting to a permissive tier list.
    pub quality: Option<RequestQualityContext>,
    pub catalog: RequestCatalogContext,
    pub history: RequestRequesterHistoryContext,
    /// `None` when no count is available; the fact reads unknown.
    pub library_title_count: Option<i64>,
    pub watchlist: RequestWatchlistContext,
    /// `None` when the exclusion store could not be read.
    pub list_excluded: Option<bool>,
    /// `None` when the count could not be read.
    pub requester_titles_in_library_count: Option<i64>,
    pub storage: RequestStorageContext,
    /// The families that were read; the facts of the rest read unknown as not
    /// yet collected, whatever the fields above hold for them.
    pub fact_reads: RequestFactReads,
}

// ── The pure builder ────────────────────────────────────────────────────────

/// Turn a fully-read context into the document the engine evaluates.
pub fn build_request_input(context: RequestInputContext) -> RequestInput {
    let mut facts = build_facts(&context);
    mark_unread_facts(&mut facts, context.fact_reads);
    RequestInput {
        schema_version: REQUEST_INPUT_SCHEMA_VERSION,
        evaluation_time: context.evaluation_time,
        now: RequestClockDoc::at(context.evaluation_time),
        requester: context.requester,
        library: context.library,
        request: Some(context.request),
        report: None,
        facts,
    }
}

fn build_facts(context: &RequestInputContext) -> RequestFactsDoc {
    let snapshot = &context.snapshot;
    let ratings_known = !snapshot.is_missing(GROUP_RATINGS);

    RequestFactsDoc {
        // ── content rating ──
        age_rating: snapshot_fact(snapshot, GROUP_CONTENT_RATINGS, || {
            snapshot_age_rating(snapshot).ok_or(FactAbsence::NoAgeRating)
        }),
        certifications: snapshot_fact(snapshot, GROUP_CONTENT_RATINGS, || {
            let certifications = certification_docs(&snapshot.content_ratings);
            if certifications.is_empty() {
                Err(FactAbsence::NoCertifications)
            } else {
                Ok(certifications)
            }
        }),
        certification_label: snapshot_fact(snapshot, GROUP_CONTENT_RATINGS, || {
            us_certification_label(snapshot).ok_or(FactAbsence::NoUsCertification)
        }),
        certification_rank: snapshot_fact(snapshot, GROUP_CONTENT_RATINGS, || {
            let Some(label) = us_certification_label(snapshot) else {
                return Err(FactAbsence::NoUsCertification);
            };
            // A label off the ladder is an *absence* of a rank, not an unknown:
            // the source answered, and Scryer's ladder simply does not place
            // that string. A rule comparing ranks then does not match, which is
            // the same thing it does for an unrated title.
            certification_rank_for_label(&label).ok_or(FactAbsence::UnrankableCertification)
        }),
        commonsense_recommended: snapshot_fact(snapshot, GROUP_MDBLIST, || {
            snapshot
                .mdblist
                .as_ref()
                .and_then(|mdblist| mdblist.commonsense)
                .ok_or(FactAbsence::NoCommonsenseRating)
        }),

        // ── title metadata ──
        genres: snapshot_fact(snapshot, GROUP_GENRES, || {
            let genres: Vec<String> = snapshot.genres.clone();
            if genres.is_empty() {
                Err(FactAbsence::NoGenres)
            } else {
                Ok(genres)
            }
        }),
        canonical_tag_keys: snapshot_fact(snapshot, GROUP_GENRES, || {
            let keys: Vec<String> = snapshot
                .canonical_tags
                .iter()
                .map(|tag| tag.key.clone())
                .collect();
            if keys.is_empty() {
                Err(FactAbsence::NoCanonicalTags)
            } else {
                Ok(keys)
            }
        }),
        themes: snapshot_fact(snapshot, GROUP_GENRES, || {
            let themes: Vec<String> = snapshot
                .canonical_tags
                .iter()
                .filter(|tag| tag.category.eq_ignore_ascii_case("theme"))
                .map(|tag| {
                    if tag.name.trim().is_empty() {
                        tag.key.clone()
                    } else {
                        tag.name.clone()
                    }
                })
                .collect();
            if themes.is_empty() {
                Err(FactAbsence::NoThemes)
            } else {
                Ok(themes)
            }
        }),
        // The adult flag is derived from the canonical tags, so it is known
        // exactly when they are — and `false` there is a real answer, not a
        // default: the tags were read and none of them is adult.
        is_adult: snapshot_fact(snapshot, GROUP_GENRES, || Ok(snapshot.is_adult)),
        rating: snapshot_fact(snapshot, GROUP_RATINGS, || {
            snapshot.ratings.rating.ok_or(FactAbsence::NoRating)
        }),
        ratings_by_source: snapshot_fact(snapshot, GROUP_RATINGS, || {
            let by_source: BTreeMap<String, f64> = snapshot
                .ratings
                .external_ratings
                .iter()
                .filter(|rating| !rating.source.trim().is_empty())
                .map(|rating| (rating.source.trim().to_ascii_lowercase(), rating.normalized))
                .collect();
            if by_source.is_empty() {
                Err(FactAbsence::NoExternalRatings)
            } else {
                Ok(by_source)
            }
        }),
        tmdb_vote_average: optional_snapshot_fact(
            ratings_known,
            snapshot.tmdb_vote_average,
            FactAbsence::NoTmdbVoteAverage,
        ),
        tmdb_vote_count: optional_snapshot_fact(
            ratings_known,
            snapshot.tmdb_vote_count,
            FactAbsence::NoTmdbVoteCount,
        ),
        popularity: optional_snapshot_fact(
            ratings_known,
            snapshot.popularity,
            FactAbsence::NoPopularity,
        ),
        runtime_minutes: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.runtime_minutes.map(i64::from),
            FactAbsence::NoRuntime,
        ),
        original_language: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.original_language.clone(),
            FactAbsence::NoOriginalLanguage,
        ),
        country: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.country.clone(),
            FactAbsence::NoCountry,
        ),
        network: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.network.clone(),
            FactAbsence::NoNetwork,
        ),
        studio: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.studio.clone(),
            FactAbsence::NoStudio,
        ),
        content_status: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.content_status.clone(),
            FactAbsence::NoContentStatus,
        ),
        release_date: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.release_date.clone(),
            FactAbsence::NoReleaseDate,
        ),
        first_aired: optional_snapshot_fact(
            !snapshot.is_missing(SNAPSHOT_GROUP_ALL),
            snapshot.first_aired.clone(),
            FactAbsence::NoFirstAired,
        ),
        release_age_days: if snapshot.is_missing(SNAPSHOT_GROUP_ALL) {
            Observation::unknown(RequestHoldReason::MetadataUnavailable.as_str())
        } else {
            // A series' first air date is its release date; a movie has only
            // the one. Whichever is present is what the age is measured from.
            match snapshot
                .release_date
                .as_deref()
                .or(snapshot.first_aired.as_deref())
            {
                None => Observation::absent_because(FactAbsence::NoReleaseDate.code()),
                Some(value) => match parse_release_date(value) {
                    None => Observation::absent_because(FactAbsence::UnparseableReleaseDate.code()),
                    Some(date) => {
                        Observation::known((context.evaluation_time.date_naive() - date).num_days())
                    }
                },
            }
        },
        award_count: snapshot_fact(snapshot, GROUP_AWARDS, || Ok(snapshot.awards.len() as i64)),
        awards: snapshot_fact(snapshot, GROUP_AWARDS, || Ok(award_docs(&snapshot.awards))),

        // ── quality ──
        quality_profile_tiers: match &context.quality {
            None => Observation::unknown(RequestHoldReason::QualityProfileUnavailable.as_str()),
            Some(quality) if quality.tiers.is_empty() => {
                Observation::absent_because(FactAbsence::NoQualityTiers.code())
            }
            Some(quality) => Observation::known(quality.tiers.clone()),
        },
        quality_profile_max_resolution: match &context.quality {
            None => Observation::unknown(RequestHoldReason::QualityProfileUnavailable.as_str()),
            Some(quality) => match max_resolution_for_quality_tiers(&quality.tiers) {
                None => Observation::absent_because(FactAbsence::NoResolutionInQualityTiers.code()),
                Some(resolution) => Observation::known(resolution),
            },
        },
        quality_profile_allows_upgrades: match &context.quality {
            None => Observation::unknown(RequestHoldReason::QualityProfileUnavailable.as_str()),
            Some(quality) => Observation::known(quality.allow_upgrades),
        },

        // ── catalog ──
        exists_in_library_ids: catalog_fact(&context.catalog, || {
            context.catalog.exists_in_library_ids.clone()
        }),
        previous_request_count: catalog_fact(&context.catalog, || {
            context.catalog.previous_request_count
        }),
        previously_denied: catalog_fact(&context.catalog, || context.catalog.previously_denied),
        previously_approved: catalog_fact(&context.catalog, || context.catalog.previously_approved),

        // ── requester history ──
        pending_request_count: history_fact(&context.history, || {
            context.history.pending_request_count
        }),
        approved_last_30d: history_fact(&context.history, || context.history.approved_last_30d),
        denied_last_30d: history_fact(&context.history, || context.history.denied_last_30d),
        total_approved: history_fact(&context.history, || context.history.total_approved),
        active_lease_count: match context.history.active_lease_count {
            None => Observation::unknown(RequestHoldReason::LifecycleClaimsUnavailable.as_str()),
            Some(count) => Observation::known(count),
        },
        days_since_last_request: if !context.history.readable {
            Observation::unknown(RequestHoldReason::RequestHistoryUnavailable.as_str())
        } else {
            match context.history.last_request_at {
                // Never having asked for anything is an answer, not a gap: a
                // rule can legitimately say "first-time requesters go to a
                // human" by testing `not input.facts.days_since_last_request`.
                None => Observation::absent_because(FactAbsence::NeverRequested.code()),
                Some(last) => Observation::known(
                    (context.evaluation_time.date_naive() - last.date_naive()).num_days(),
                ),
            }
        },

        // ── library ──
        library_title_count: match context.library_title_count {
            None => Observation::unknown(RequestHoldReason::NotYetCollected.as_str()),
            Some(count) => Observation::known(count),
        },
        ..series_shape_facts(context)
    }
}

/// The facts added after the first contract, built together so each group's
/// unknown and absent rules sit in one place.
fn series_shape_facts(context: &RequestInputContext) -> RequestFactsDoc {
    let today = context.evaluation_time.date_naive();
    // The library's facet is written from its definition, so it always has one.
    // One without would read as a series, whose facts then come out unknown.
    let facet = context.facet_definition();
    let has_episodes = facet.is_none_or(|facet| facet.has_episodes);
    let has_release_windows = facet.is_some_and(|facet| facet.has_release_windows);
    let mut facts = empty_facts();

    // ── series shape ──
    if !has_episodes {
        facts.season_count = Observation::absent_because(FactAbsence::NotASeries.code());
        facts.episode_count = Observation::absent_because(FactAbsence::NotASeries.code());
        facts.aired_episode_count = Observation::absent_because(FactAbsence::NotASeries.code());
        facts.unaired_episode_count = Observation::absent_because(FactAbsence::NotASeries.code());
        facts.next_episode_air_date = Observation::absent_because(FactAbsence::NotASeries.code());
    } else {
        match context
            .snapshot
            .series_shape
            .as_ref()
            .filter(|_| !context.snapshot.is_missing(SNAPSHOT_GROUP_ALL))
        {
            None => {
                let unknown = RequestHoldReason::MetadataUnavailable;
                facts.season_count = Observation::unknown(unknown.as_str());
                facts.episode_count = Observation::unknown(unknown.as_str());
                facts.aired_episode_count = Observation::unknown(unknown.as_str());
                facts.unaired_episode_count = Observation::unknown(unknown.as_str());
                facts.next_episode_air_date = Observation::unknown(unknown.as_str());
            }
            Some(shape) => {
                let aired = shape.aired_on_or_before(today);
                facts.season_count = Observation::known(shape.season_count);
                facts.episode_count = Observation::known(shape.episode_count);
                facts.aired_episode_count = Observation::known(aired);
                facts.unaired_episode_count =
                    Observation::known((shape.episode_count - aired).max(0));
                facts.next_episode_air_date = match shape.next_air_date_after(today) {
                    Some(day) => Observation::known(day),
                    None => Observation::absent_because(FactAbsence::NoScheduledEpisode.code()),
                };
            }
        }
    }

    // ── release dates ──
    if !has_release_windows {
        facts.theatrical_release_date = Observation::absent_because(FactAbsence::NotAMovie.code());
        facts.digital_release_date = Observation::absent_because(FactAbsence::NotAMovie.code());
        facts.physical_release_date = Observation::absent_because(FactAbsence::NotAMovie.code());
        facts.home_release_available = Observation::absent_because(FactAbsence::NotAMovie.code());
        facts.days_until_release = Observation::absent_because(FactAbsence::NotAMovie.code());
    } else {
        let dates = context.snapshot.release_dates.as_ref();
        let unknown = match dates {
            _ if context.snapshot.is_missing(SNAPSHOT_GROUP_ALL) => {
                Some(RequestHoldReason::MetadataUnavailable)
            }
            None => Some(RequestHoldReason::MetadataUnavailable),
            Some(dates) if !dates.fetched => Some(RequestHoldReason::NotYetCollected),
            Some(_) => None,
        };
        match (unknown, dates) {
            (None, Some(dates)) => {
                let day = |value: &Option<String>| {
                    value
                        .as_deref()
                        .and_then(crate::media_requests::snapshot::parse_metadata_day)
                };
                let date_fact = |value: &Option<String>, absent: FactAbsence| match day(value) {
                    Some(date) => Observation::known(date.format("%Y-%m-%d").to_string()),
                    None => Observation::absent_because(absent.code()),
                };
                facts.theatrical_release_date =
                    date_fact(&dates.theatrical, FactAbsence::NoTheatricalReleaseDate);
                facts.digital_release_date =
                    date_fact(&dates.digital, FactAbsence::NoDigitalReleaseDate);
                facts.physical_release_date =
                    date_fact(&dates.physical, FactAbsence::NoPhysicalReleaseDate);
                let home = [day(&dates.digital), day(&dates.physical)];
                facts.home_release_available =
                    Observation::known(home.iter().flatten().any(|released| *released <= today));
                let all: Vec<NaiveDate> = [day(&dates.theatrical), home[0], home[1]]
                    .into_iter()
                    .flatten()
                    .collect();
                facts.days_until_release = match all.iter().min() {
                    None => Observation::absent_because(FactAbsence::NoReleaseDate.code()),
                    Some(earliest) if *earliest <= today => {
                        Observation::absent_because(FactAbsence::AlreadyReleased.code())
                    }
                    Some(earliest) => Observation::known((*earliest - today).num_days()),
                };
            }
            (reason, _) => {
                let reason = reason.unwrap_or(RequestHoldReason::MetadataUnavailable);
                facts.theatrical_release_date = Observation::unknown(reason.as_str());
                facts.digital_release_date = Observation::unknown(reason.as_str());
                facts.physical_release_date = Observation::unknown(reason.as_str());
                facts.home_release_available = Observation::unknown(reason.as_str());
                facts.days_until_release = Observation::unknown(reason.as_str());
            }
        }
    }

    // ── demand ──
    facts.other_requester_count =
        catalog_fact(&context.catalog, || context.catalog.other_requester_count);
    facts.pending_by_other_requester = catalog_fact(&context.catalog, || {
        context.catalog.pending_by_other_requester
    });

    // ── the requester's watch-later lists ──
    match &context.watchlist {
        RequestWatchlistContext::NotLinked => {
            facts.on_requester_watchlist =
                Observation::absent_because(FactAbsence::NoWatchlistLinked.code());
            facts.requester_watchlist_days =
                Observation::absent_because(FactAbsence::NoWatchlistLinked.code());
        }
        RequestWatchlistContext::Unavailable(reason) => {
            facts.on_requester_watchlist = Observation::unknown(reason.as_str());
            facts.requester_watchlist_days = Observation::unknown(reason.as_str());
        }
        RequestWatchlistContext::Known { first_seen_at } => {
            facts.on_requester_watchlist = Observation::known(first_seen_at.is_some());
            facts.requester_watchlist_days = match first_seen_at {
                None => Observation::absent_because(FactAbsence::NotOnAWatchlist.code()),
                Some(first) => Observation::known((today - first.date_naive()).num_days().max(0)),
            };
        }
    }

    // ── list exclusions and the requester's library footprint ──
    facts.list_excluded = match context.list_excluded {
        None => Observation::unknown(RequestHoldReason::ListExclusionsUnavailable.as_str()),
        Some(excluded) => Observation::known(excluded),
    };
    facts.requester_titles_in_library_count = match context.requester_titles_in_library_count {
        None => Observation::unknown(RequestHoldReason::RequesterTitlesUnavailable.as_str()),
        Some(count) => Observation::known(count),
    };

    // ── storage ──
    facts.storage_root_id = match &context.storage.root_id {
        None => Observation::unknown(RequestHoldReason::StorageRootUnavailable.as_str()),
        Some(root_id) => Observation::known(root_id.clone()),
    };
    match context.storage.capacity {
        Err(reason) => {
            facts.storage_available_bytes = Observation::unknown(reason.as_str());
            facts.storage_total_bytes = Observation::unknown(reason.as_str());
            facts.storage_available_percent = Observation::unknown(reason.as_str());
        }
        Ok(figures) => {
            let sampled_at = figures.sampled_at.to_rfc3339();
            facts.storage_available_bytes =
                Observation::known_at(figures.available_bytes, sampled_at.clone());
            facts.storage_total_bytes =
                Observation::known_at(figures.total_bytes, sampled_at.clone());
            facts.storage_available_percent =
                Observation::known_at(figures.available_percent, sampled_at);
        }
    }

    facts
}

/// A fact document whose every field is unknown, for [`series_shape_facts`] to
/// fill; [`build_facts`] overrides every field it owns.
fn empty_facts() -> RequestFactsDoc {
    let unset = || RequestHoldReason::NotYetCollected;
    macro_rules! unset_facts {
        ($($field:ident),* $(,)?) => {
            RequestFactsDoc { $($field: Observation::unknown(unset().as_str()),)* }
        };
    }
    unset_facts!(
        age_rating,
        certifications,
        certification_label,
        certification_rank,
        commonsense_recommended,
        genres,
        canonical_tag_keys,
        themes,
        is_adult,
        rating,
        ratings_by_source,
        tmdb_vote_average,
        tmdb_vote_count,
        popularity,
        runtime_minutes,
        original_language,
        country,
        network,
        studio,
        content_status,
        release_date,
        first_aired,
        release_age_days,
        award_count,
        awards,
        quality_profile_tiers,
        quality_profile_max_resolution,
        quality_profile_allows_upgrades,
        exists_in_library_ids,
        previous_request_count,
        previously_denied,
        previously_approved,
        pending_request_count,
        approved_last_30d,
        denied_last_30d,
        total_approved,
        active_lease_count,
        days_since_last_request,
        library_title_count,
        season_count,
        episode_count,
        aired_episode_count,
        unaired_episode_count,
        next_episode_air_date,
        theatrical_release_date,
        digital_release_date,
        physical_release_date,
        home_release_available,
        days_until_release,
        other_requester_count,
        pending_by_other_requester,
        on_requester_watchlist,
        requester_watchlist_days,
        list_excluded,
        requester_titles_in_library_count,
        storage_root_id,
        storage_available_bytes,
        storage_total_bytes,
        storage_available_percent,
    )
}

impl RequestInputContext {
    /// The definition of the facet of the library the request is for.
    fn facet_definition(&self) -> Option<&'static crate::FacetDefinition> {
        MediaFacet::parse(&self.library.facet).map(|facet| crate::facet_definition(&facet))
    }
}

/// A fact derived from one snapshot group: unknown when the group is missing,
/// otherwise whatever the closure decided (`Ok` known, `Err(reason)` absent).
fn snapshot_fact<T, F>(
    snapshot: &MediaRequestMetadataSnapshot,
    group: &str,
    resolve: F,
) -> Observation<T>
where
    T: serde::Serialize,
    F: FnOnce() -> Result<T, FactAbsence>,
{
    if snapshot.is_missing(group) {
        return Observation::unknown(RequestHoldReason::MetadataUnavailable.as_str());
    }
    match resolve() {
        Ok(value) => Observation::known(value),
        Err(reason) => Observation::absent_because(reason.code()),
    }
}

/// The scalar case of [`snapshot_fact`], where the group is already resolved to
/// a boolean and the value is an `Option`.
fn optional_snapshot_fact<T: serde::Serialize>(
    group_known: bool,
    value: Option<T>,
    absent_reason: FactAbsence,
) -> Observation<T> {
    if !group_known {
        return Observation::unknown(RequestHoldReason::MetadataUnavailable.as_str());
    }
    match value {
        Some(value) => Observation::known(value),
        None => Observation::absent_because(absent_reason.code()),
    }
}

/// Mark the facts of every family `reads` leaves unread as unknown, not yet
/// collected.
fn mark_unread_facts(facts: &mut RequestFactsDoc, reads: RequestFactReads) {
    macro_rules! mark {
        ($name:expr; $($field:ident),* $(,)?) => {
            match $name {
                $(stringify!($field) => {
                    facts.$field = Observation::unknown(RequestHoldReason::NotYetCollected.as_str());
                })*
                other => debug_assert!(false, "no fact named {other}"),
            }
        };
    }
    for name in reads.unread_fact_names() {
        mark!(name;
            quality_profile_tiers,
            quality_profile_max_resolution,
            quality_profile_allows_upgrades,
            exists_in_library_ids,
            previous_request_count,
            previously_denied,
            previously_approved,
            other_requester_count,
            pending_by_other_requester,
            pending_request_count,
            approved_last_30d,
            denied_last_30d,
            total_approved,
            active_lease_count,
            days_since_last_request,
            library_title_count,
            on_requester_watchlist,
            requester_watchlist_days,
            list_excluded,
            requester_titles_in_library_count,
        );
    }
}

fn catalog_fact<T: serde::Serialize, F: FnOnce() -> T>(
    catalog: &RequestCatalogContext,
    resolve: F,
) -> Observation<T> {
    if catalog.readable {
        Observation::known(resolve())
    } else {
        Observation::unknown(RequestHoldReason::CatalogUnavailable.as_str())
    }
}

fn history_fact<T: serde::Serialize, F: FnOnce() -> T>(
    history: &RequestRequesterHistoryContext,
    resolve: F,
) -> Observation<T> {
    if history.readable {
        Observation::known(resolve())
    } else {
        Observation::unknown(RequestHoldReason::RequestHistoryUnavailable.as_str())
    }
}

/// The US row of a list of content ratings, if there is one.
fn us_content_rating_in(
    content_ratings: &[crate::types::ContentRating],
) -> Option<&crate::types::ContentRating> {
    content_ratings.iter().find(|rating| {
        US_COUNTRY_CODES
            .iter()
            .any(|code| rating.country.trim().eq_ignore_ascii_case(code))
    })
}

/// The minimum age a snapshot's content ratings imply.
///
/// Content ratings first, MDBList second: the certification body's own minimum
/// age is the authoritative one, and MDBList's is a derived aggregate that only
/// helps when nobody published a rating.
///
/// Public because the GraphQL read model shows an approver the same number the
/// `age_rating` fact reads, and deriving it twice would let the two drift.
pub fn snapshot_age_rating(snapshot: &MediaRequestMetadataSnapshot) -> Option<i64> {
    content_ratings_age_rating(&snapshot.content_ratings)
        .or_else(|| {
            if snapshot.is_missing(GROUP_MDBLIST) {
                None
            } else {
                snapshot
                    .mdblist
                    .as_ref()
                    .and_then(|mdblist| mdblist.age_rating)
            }
        })
        .map(i64::from)
}

/// The minimum age a list of content ratings implies: the US row's, else the
/// first row that gives one. Lifecycle rules read a library title's stored
/// ratings through it, so both rule kinds read the same age from the same
/// ratings.
pub fn content_ratings_age_rating(content_ratings: &[crate::types::ContentRating]) -> Option<i32> {
    us_content_rating_in(content_ratings)
        .and_then(|rating| rating.age_rating)
        .or_else(|| content_ratings.iter().find_map(|rating| rating.age_rating))
}

/// Every certification of a list of content ratings, flattened in order, as
/// both rule kinds read them.
pub fn certification_docs(
    content_ratings: &[crate::types::ContentRating],
) -> Vec<RequestCertificationDoc> {
    content_ratings
        .iter()
        .flat_map(|rating| {
            rating
                .certifications
                .iter()
                .map(|certification| RequestCertificationDoc {
                    country: rating.country.clone(),
                    value: certification.value.clone(),
                    source: certification.source.clone(),
                })
        })
        .collect()
}

/// A title's awards as both rule kinds read them.
pub fn award_docs(awards: &[crate::types::TitleAward]) -> Vec<RequestAwardDoc> {
    awards
        .iter()
        .map(|award| RequestAwardDoc {
            award: award.award_label.clone(),
            award_id: award.award_qid.clone(),
            year: award.year.map(i64::from),
            recipient: award.recipient_label.clone(),
            recipient_id: award.recipient_qid.clone(),
            given_to: award.claim_side.clone(),
        })
        .collect()
}

/// The US certification value, if there is one. Public for the same reason
/// [`snapshot_age_rating`] is.
pub fn us_certification_label(snapshot: &MediaRequestMetadataSnapshot) -> Option<String> {
    content_ratings_us_certification_label(&snapshot.content_ratings)
}

/// The US certification value of a list of content ratings, if there is one.
///
/// The one place the label is chosen: the `certification_label` fact reads a
/// request snapshot through it, and a library title's badge reads the title's
/// stored ratings through it, so the two always show the same value.
pub fn content_ratings_us_certification_label(
    content_ratings: &[crate::types::ContentRating],
) -> Option<String> {
    us_content_rating_in(content_ratings).and_then(|rating| {
        rating
            .certifications
            .iter()
            .map(|certification| certification.value.trim())
            .find(|value| !value.is_empty())
            .map(str::to_string)
    })
}

/// Accepts what the metadata sources actually publish: an RFC3339 timestamp or
/// a bare `YYYY-MM-DD`.
fn parse_release_date(value: &str) -> Option<NaiveDate> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Some(date);
    }
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|parsed| parsed.with_timezone(&Utc).date_naive())
}

// ── The async half ──────────────────────────────────────────────────────────

impl AppUseCase {
    /// Perform every read one evaluation needs, exactly once each.
    ///
    /// Most fact-source failures degrade that group to unknown, which holds
    /// the rules that read it and lands the request in manual review. External
    /// account links are the exception: their document shape has no unknown
    /// state, so a failed read must reach the evaluation fallback rather than
    /// fabricate an empty provider list.
    ///
    /// Only the families `reads` names are read. The facts of the rest read
    /// unknown as not yet collected: for an evaluation whose rules cannot read
    /// them.
    #[expect(
        clippy::too_many_arguments,
        reason = "Both evaluations supply their draft, snapshot, time, exclusion, and fact selection"
    )]
    pub(crate) async fn assemble_request_input_context(
        &self,
        actor: &User,
        library: &Library,
        draft: &crate::request_rules::facts::RequestDraft,
        snapshot: MediaRequestMetadataSnapshot,
        evaluation_time: DateTime<Utc>,
        excluding_request_id: Option<&str>,
        reads: RequestFactReads,
    ) -> AppResult<RequestInputContext> {
        let requester = self
            .request_requester_doc(actor, &library.id, evaluation_time)
            .await?;
        let list = self.request_list_doc(actor, draft).await;
        let request = request_doc(draft, list);
        let quality = if reads.quality {
            self.request_quality_context(draft).await
        } else {
            None
        };
        let catalog = if reads.catalog {
            self.request_catalog_context(actor, library, draft, excluding_request_id)
                .await
        } else {
            RequestCatalogContext::default()
        };
        let history = if reads.requester_history {
            self.request_history_context(actor, evaluation_time, excluding_request_id)
                .await
        } else {
            RequestRequesterHistoryContext::default()
        };
        let library_title_count = if reads.library_title_count {
            self.request_library_title_count(&library.id).await
        } else {
            None
        };
        let watchlist = if reads.watchlist {
            self.request_watchlist_context(actor, draft, evaluation_time)
                .await
        } else {
            RequestWatchlistContext::Unavailable(RequestHoldReason::NotYetCollected)
        };
        let list_excluded = if reads.list_exclusion {
            self.request_list_excluded(draft).await
        } else {
            None
        };
        let requester_titles_in_library_count = if reads.requester_titles {
            self.request_requester_titles_in_library_count(actor, &library.id)
                .await
        } else {
            None
        };
        let storage = self.request_storage_context(library, evaluation_time);

        Ok(RequestInputContext {
            evaluation_time,
            requester,
            library: RequestLibraryDoc {
                id: library.id.clone(),
                name: library.name.clone(),
                facet: library.facet.as_str().to_string(),
                is_default: library.is_default,
            },
            request,
            snapshot,
            quality,
            catalog,
            history,
            library_title_count,
            watchlist,
            list_excluded,
            requester_titles_in_library_count,
            storage,
            fact_reads: reads,
        })
    }

    /// The requester's own watch-later lists: one read of their enabled
    /// personal subscriptions, then, when any is a current watch-later list,
    /// one read of those lists' active rows. Nobody else's lists are read and
    /// no list is synced or previewed.
    async fn request_watchlist_context(
        &self,
        actor: &User,
        draft: &RequestDraft,
        evaluation_time: DateTime<Utc>,
    ) -> RequestWatchlistContext {
        let lists = &self.services.lists;
        let subscriptions = match lists
            .subscriptions
            .list(crate::lists::ListSubscriptionQuery {
                enabled: Some(true),
                ..crate::lists::ListSubscriptionQuery::personal_for(actor.id.clone())
            })
            .await
        {
            Ok(subscriptions) => subscriptions,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the requester's lists; watchlist facts are unknown");
                return RequestWatchlistContext::Unavailable(
                    RequestHoldReason::ListStoreUnreadable,
                );
            }
        };
        let watchlists: Vec<_> = subscriptions
            .into_iter()
            .filter(|subscription| {
                subscription.owner_user_id == actor.id
                    && subscription.scope == ListScope::Personal
                    && subscription.enabled
                    && subscription.sync.state != scryer_domain::ListSyncState::Off
                    && subscription.credential_id.is_some()
                    && crate::discovery::discovery_watchlist_source_matches(subscription)
            })
            .collect();
        if watchlists.is_empty() {
            return RequestWatchlistContext::NotLinked;
        }
        for watchlist in &watchlists {
            let Some(last_at) = watchlist.sync.last_at else {
                return RequestWatchlistContext::Unavailable(RequestHoldReason::WatchlistNotSynced);
            };
            if matches!(
                watchlist.sync.state,
                scryer_domain::ListSyncState::New | scryer_domain::ListSyncState::Fail
            ) {
                return RequestWatchlistContext::Unavailable(RequestHoldReason::WatchlistNotSynced);
            }
            if evaluation_time - last_at > watchlist_freshness_window(watchlist.interval_seconds) {
                return RequestWatchlistContext::Unavailable(RequestHoldReason::WatchlistStale);
            }
        }
        let ids: Vec<String> = watchlists
            .iter()
            .map(|subscription| subscription.id.clone())
            .collect();
        let rows = match lists
            .memberships
            .list_active_identities_by_subscriptions(&ids)
            .await
        {
            Ok(rows) => rows,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the requester's watchlist rows; watchlist facts are unknown");
                return RequestWatchlistContext::Unavailable(
                    RequestHoldReason::ListStoreUnreadable,
                );
            }
        };
        let entity = crate::facet_definition(&draft.facet).metadata_entity;
        let first_seen_at = rows
            .iter()
            .filter(|row| crate::facet_definition(&row.kind).metadata_entity == entity)
            .filter(|row| {
                row.external_ids.iter().any(|listed| {
                    draft
                        .external_ids
                        .iter()
                        .any(|wanted| listed.same_entity_as(wanted))
                })
            })
            .map(|row| row.first_seen_at)
            .min();
        RequestWatchlistContext::Known { first_seen_at }
    }

    /// Whether a list exclusion covers this title, for the draft's own list
    /// when it came from one: one indexed existence check.
    async fn request_list_excluded(&self, draft: &RequestDraft) -> Option<bool> {
        match self
            .services
            .lists
            .exclusions
            .any_matching(
                draft.facet.clone(),
                &draft.external_ids,
                draft.origin.subscription_id(),
            )
            .await
        {
            Ok(excluded) => Some(excluded),
            Err(error) => {
                tracing::warn!(error = %error, "could not read list exclusions; the fact is unknown");
                None
            }
        }
    }

    async fn request_requester_titles_in_library_count(
        &self,
        actor: &User,
        library_id: &str,
    ) -> Option<i64> {
        match self
            .services
            .catalog
            .media_requests
            .count_created_titles_in_library_for_requester(&actor.id, library_id)
            .await
        {
            Ok(count) => Some(i64::try_from(count).unwrap_or(i64::MAX)),
            Err(error) => {
                tracing::warn!(
                    library_id,
                    error = %error,
                    "could not count the requester's titles in the library; the fact is unknown"
                );
                None
            }
        }
    }

    /// The target root's capacity from the capacity sampler's cache. Never
    /// calls the filesystem. A library with several roots reports the one a
    /// new title lands on: the default root, else the first configured.
    fn request_storage_context(
        &self,
        library: &Library,
        evaluation_time: DateTime<Utc>,
    ) -> RequestStorageContext {
        let Some(root) = library
            .roots
            .iter()
            .find(|root| root.is_default && !root.path.trim().is_empty())
            .or_else(|| {
                library
                    .roots
                    .iter()
                    .find(|root| !root.path.trim().is_empty())
            })
        else {
            return RequestStorageContext::no_root();
        };
        let reading = self
            .runtime
            .health
            .storage_capacity
            .reading(root.path.trim(), evaluation_time);
        RequestStorageContext {
            root_id: Some(root.id.clone()),
            capacity: storage_figures(reading),
        }
    }

    /// The list section for a list-sourced draft: one read of the
    /// subscription and one of its owner's list policy. A failed read leaves
    /// the section absent so the request still evaluates.
    async fn request_list_doc(&self, actor: &User, draft: &RequestDraft) -> Option<RequestListDoc> {
        let subscription_id = draft.origin.subscription_id()?;
        let lists = &self.services.lists;
        let read = async {
            let Some(subscription) = lists.subscriptions.get_by_id(subscription_id).await? else {
                return Ok(None);
            };
            let policy = lists.policies.get(&subscription.owner_user_id).await?;
            AppResult::Ok(Some((subscription, policy)))
        };
        let (subscription, policy) = match read.await {
            Ok(found) => found?,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "could not read the request's list; its list section is absent"
                );
                return None;
            }
        };
        let is_watchlist = subscription.scope == ListScope::Personal
            && crate::discovery::discovery_watchlist_source_matches(&subscription);
        let source_type = subscription.source.source_type.trim().to_ascii_lowercase();
        Some(RequestListDoc {
            subscription_id: subscription.id,
            name: (subscription.scope == ListScope::Public).then_some(subscription.name),
            scope: subscription.scope.as_str().to_string(),
            mode: subscription.mode.as_str().to_string(),
            provider: subscription.source.provider,
            owner_is_requester: subscription.owner_user_id == actor.id,
            owner_list_policy: policy
                .map_or_default(|policy| policy.policy)
                .as_str()
                .to_string(),
            rank: draft.list_rank,
            is_watchlist,
            source_type,
        })
    }

    /// The requester document: identity, the permissions they actually hold,
    /// and their verified external links.
    ///
    /// Permissions are emitted as the same `as_str()` names the rest of Scryer
    /// uses, so a rule saying `"manage_titles" in input.requester.library_permissions`
    /// reads the vocabulary an operator already knows from the permissions
    /// screen.
    pub(crate) async fn request_requester_doc(
        &self,
        actor: &User,
        library_id: &str,
        evaluation_time: DateTime<Utc>,
    ) -> AppResult<RequestRequesterDoc> {
        // One authorization read answers every permission below, exactly as
        // each `has_*_permission` call would have answered it.
        let authorization = self.authorization_for_actor(actor).await?;
        let app_permissions: Vec<String> = AppPermission::ALL
            .iter()
            .filter(|&&permission| authorization.has_app_permission(permission))
            .map(|permission| permission.as_str().to_string())
            .collect();

        let library_permissions: Vec<String> = [
            LibraryPermission::View,
            LibraryPermission::ManageTitles,
            LibraryPermission::ResolveImports,
            LibraryPermission::ManageLibrary,
            LibraryPermission::Request,
            LibraryPermission::AutoApproveRequests,
            LibraryPermission::ManageSubtitles,
        ]
        .into_iter()
        .filter(|&permission| {
            crate::authorization::effective_library_permission(
                &authorization,
                library_id,
                permission,
            )
        })
        .map(|permission| permission.as_str().to_string())
        .collect();

        // Verified links only: a pending claim is an assertion nobody has
        // confirmed, and a rule that trusted it would let anyone grant
        // themselves a provider identity by typing a username.
        // One primary-key read. A failure, or a row written before account
        // creation times were stored, leaves the three fields absent.
        let timestamps = match self
            .services
            .identity
            .users
            .account_timestamps(&actor.id)
            .await
        {
            Ok(timestamps) => timestamps.unwrap_or_default(),
            Err(error) => {
                tracing::warn!(error = %error, "could not read the requester's account times; they are absent");
                crate::UserAccountTimestamps::default()
            }
        };

        let linked_providers = self
            .services
            .identity
            .external_accounts
            .list_by_user_id(&actor.id)
            .await?
            .into_iter()
            .filter(|account| {
                account.status == ExternalAccountStatus::Active && account.verified_at.is_some()
            })
            .map(|account| account.provider.as_str().to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        Ok(RequestRequesterDoc {
            user_id: actor.id.clone(),
            username: actor.username.clone(),
            account_kind: match actor.account_kind {
                UserAccountKind::Local => "local".to_string(),
                UserAccountKind::ExternalAutoProvisioned => "external_auto_provisioned".to_string(),
            },
            app_permissions,
            library_permissions,
            linked_providers,
            created_at: timestamps
                .created_at
                .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
            last_login_at: timestamps
                .last_login_at
                .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
            account_age_days: timestamps.created_at.map(|created| {
                (evaluation_time.date_naive() - created.date_naive())
                    .num_days()
                    .max(0)
            }),
        })
    }

    async fn request_quality_context(
        &self,
        draft: &crate::request_rules::facts::RequestDraft,
    ) -> Option<RequestQualityContext> {
        let profile_id = draft.quality_profile_id.as_deref()?;
        let settings = match self.load_quality_profile_settings().await {
            Ok(settings) => settings,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "could not read quality profiles; request rules see unknown quality facts"
                );
                return None;
            }
        };
        let profile =
            crate::settings::runtime::quality_profile_by_id(&settings.profiles, profile_id)
                .ok()
                .flatten()?;
        Some(RequestQualityContext {
            tiers: profile.criteria.quality_tiers.clone(),
            allow_upgrades: profile.criteria.allow_upgrades,
        })
    }

    async fn request_catalog_context(
        &self,
        actor: &User,
        library: &Library,
        draft: &crate::request_rules::facts::RequestDraft,
        excluding_request_id: Option<&str>,
    ) -> RequestCatalogContext {
        let mut context = RequestCatalogContext {
            readable: true,
            ..RequestCatalogContext::default()
        };

        let lookups = draft
            .external_ids
            .iter()
            .enumerate()
            .map(|(lookup_index, external_id)| TitleExternalIdLookup {
                lookup_index,
                source: external_id.source.clone(),
                external_id: external_id.value.clone(),
            })
            .collect::<Vec<_>>();
        let matches = match self
            .services
            .catalog
            .titles
            .list_by_external_id_lookups(&lookups)
            .await
        {
            Ok(matches) => matches,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "could not read the catalog for a request rule fact"
                );
                context.readable = false;
                return context;
            }
        };
        let mut library_ids: Vec<String> = Vec::new();
        for matched in matches {
            let title = matched.title;
            // The request's own library is excluded: submit already refuses a
            // title that is there, so including it would make the fact read as
            // "already elsewhere" for a request that is not.
            if title.facet != draft.facet || title.library_id == library.id {
                continue;
            }
            if !library_ids.contains(&title.library_id) {
                library_ids.push(title.library_id);
            }
        }
        context.exists_in_library_ids = library_ids;

        // One aggregate statement: counts and flags, no request rows decoded.
        match self
            .services
            .catalog
            .media_requests
            .fingerprint_history_summary(
                &draft.identity_fingerprint,
                &actor.id,
                excluding_request_id,
            )
            .await
        {
            Ok(summary) => {
                context.previous_request_count =
                    i64::try_from(summary.request_count).unwrap_or(i64::MAX);
                context.previously_denied = summary.any_rejected;
                context.previously_approved = summary.any_approved;
                context.other_requester_count =
                    i64::try_from(summary.other_requester_count).unwrap_or(i64::MAX);
                context.pending_by_other_requester = summary.pending_by_other_requester;
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "could not read request history for a request rule fact"
                );
                context.readable = false;
            }
        }

        context
    }

    async fn request_history_context(
        &self,
        actor: &User,
        evaluation_time: DateTime<Utc>,
        excluding_request_id: Option<&str>,
    ) -> RequestRequesterHistoryContext {
        let thirty_days_ago = evaluation_time - chrono::Duration::days(30);
        let mut context = RequestRequesterHistoryContext {
            readable: true,
            ..RequestRequesterHistoryContext::default()
        };

        let counters = self
            .services
            .catalog
            .media_requests
            .requester_history_summary(&actor.id, thirty_days_ago, excluding_request_id)
            .await;

        match counters {
            Ok(summary) => {
                context.pending_request_count = summary.pending_count as i64;
                context.approved_last_30d = summary.approved_since_count as i64;
                context.denied_last_30d = summary.rejected_since_count as i64;
                context.total_approved = summary.approved_count as i64;
                context.last_request_at = summary.latest_request_at;
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "could not read requester history for request rule facts"
                );
                context.readable = false;
            }
        }

        // Counted separately because it comes from a different store: an
        // unreadable claim store must leave *this* fact unknown without also
        // blanking the request counters, which were read successfully.
        context.active_lease_count = match self
            .services
            .catalog
            .lifecycle_claims
            .count_live_for_user(&actor.id)
            .await
        {
            Ok(count) => Some(count as i64),
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "could not count live lifecycle claims; the lease fact is unknown"
                );
                None
            }
        };

        context
    }

    async fn request_library_title_count(&self, library_id: &str) -> Option<i64> {
        match self
            .services
            .catalog
            .titles
            .count_titles_in_library(library_id)
            .await
        {
            Ok(count) => Some(count as i64),
            Err(error) => {
                tracing::warn!(
                    library_id,
                    error = %error,
                    "could not count titles in the library; the fact is unknown"
                );
                None
            }
        }
    }
}

fn storage_figures(
    reading: crate::disk::capacity::StorageCapacityReading,
) -> Result<RequestStorageFigures, RequestHoldReason> {
    match reading {
        crate::disk::capacity::StorageCapacityReading::Known {
            sampled_at,
            available_bytes,
            total_bytes,
        } => Ok(RequestStorageFigures {
            sampled_at,
            available_bytes,
            total_bytes,
            available_percent: reading.available_percent().unwrap_or_default(),
        }),
        other => Err(other
            .unknown_reason()
            .map(RequestHoldReason::from)
            .unwrap_or(RequestHoldReason::StorageCapacityUnavailable)),
    }
}

/// The draft half of the input document. Always known: it is what the requester
/// is looking at.
fn request_doc(draft: &RequestDraft, list: Option<RequestListDoc>) -> RequestDoc {
    RequestDoc {
        origin: draft.origin.as_str().to_string(),
        title: draft.title.clone(),
        year: draft.year,
        external_ids: draft
            .external_ids
            .iter()
            .map(|external_id| {
                (
                    external_id.source.trim().to_ascii_lowercase(),
                    external_id.value.trim().to_string(),
                )
            })
            .collect(),
        quality_profile_id: draft.quality_profile_id.clone(),
        quality_profile_name: draft.quality_profile_name.clone(),
        monitor_type: draft.monitor_type.clone(),
        monitor_selection_season_count: draft
            .monitor_selection
            .as_ref()
            .map(|selection| selection.seasons.len() as i64),
        monitor_selection_seasons: draft.monitor_selection.as_ref().map(|selection| {
            selection
                .seasons
                .iter()
                .map(|season| i64::from(*season))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        }),
        lease_forever: draft.requested_lease_days.is_none(),
        lease_days: draft.requested_lease_days,
        required_audio_languages: draft.requested_required_audio_languages.clone(),
        preferred_audio_languages: draft.requested_preferred_audio_languages.clone(),
        list,
    }
}
