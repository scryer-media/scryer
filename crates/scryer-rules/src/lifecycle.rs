//! Lifecycle policy family: match existing library media against user rules.
//!
//! The matcher answers one question — does this subject match this rule right
//! now — and returns match / no-match / unknown. It never selects, names, or
//! performs an action: actions come from the heads the validated rule revision
//! declares, so a malformed or timed-out evaluation can never authorize
//! one.
//!
//! Media-server play history is in the schema now that a provider-neutral
//! signal store stands behind it, and it is fact-shaped like everything else:
//! `watched_by_user_ids`, `last_watched_at`, the two requester rollups, and the
//! anonymous `watched_by_anyone` pair are plain values that go missing when the
//! host could not observe them. Watchlists come from members' own list
//! subscriptions. Favourites come from Jellyfin and Emby, read on their own so
//! a favourite nobody played is seen; Plex has none, and its members are never
//! read as "not a favourite".
//!
//! Two things make a rule safe to write. The rule reads facts as plain values,
//! so it says what it means (`input.facts.monitored`, not a status dance), and
//! the *host* — not the author — decides that a rule reading a fact Scryer
//! could not observe for this subject must be held. The set of facts a rule
//! reads is extracted from its source at build time, which is why fact names
//! have to be literal and why `input` cannot be imported.

use crate::RulesError;
use crate::lifecycle_actions::{self, LifecycleActionHead, LifecycleActions, decode_actions};
use crate::policy::decode::decode_reasons;
use crate::policy::engine::{EvalOutcome, EvalRecord, PolicyEngine, PolicyEvaluator, RuleHandle};
use crate::policy::observation::serialize_fact_namespaces;
use crate::policy::wrapper::{WrapperField, object_wrapper_source};
use crate::policy::{PolicyFamily, PolicyRecord};
use crate::runtime::RuntimeLimits;
use crate::validation;
use chrono::{DateTime, Utc};
use regorus::Value;
use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};
use std::collections::BTreeSet;

#[cfg(test)]
use crate::policy::decode::{MAX_REASON_CODE_LEN, MAX_REASON_CODES};
#[cfg(test)]
use crate::runtime;

/// Three-valued availability envelope wrapping every lifecycle fact. Owned by
/// the shared policy core; re-exported here because lifecycle facts are what
/// it was written for and what most callers reach for it through.
pub use crate::policy::observation::Observation;

// ── Contract constants ──────────────────────────────────────────────────────

/// Version of the lifecycle input document. Rules are authored against a
/// specific version; bumping it is a breaking change to every stored matcher.
///
/// v2 split the fact snapshot in two: `input.facts.<name>` is the bare value
/// and is simply missing when the fact is absent or unknown, while
/// `input.observations.<name>` keeps the full three-valued envelope for rules
/// that need to tell those two apart.
pub const LIFECYCLE_INPUT_SCHEMA_VERSION: u32 = 2;

/// Package prefix for user-authored lifecycle matchers.
pub(crate) const USER_PACKAGE_PREFIX: &str = "scryer.lifecycle.user";

/// Package prefix for the generated evaluation wrapper. The wrapper lives in a
/// separate package because it reads the whole user package document; putting
/// it inside that package would make the module self-referential.
const WRAPPER_PACKAGE_PREFIX: &str = "scryer.lifecycle.wrapper";

/// The head an author writes to hold a subject themselves. Lifecycle says
/// `unknown if { … }`; the name is a per-family parameter of the policy core,
/// and the request family says `manual if { … }` instead.
const HOLD_RULE_NAME: &str = "unknown";

// ── Input document ──────────────────────────────────────────────────────────

/// Input document set once per subject for lifecycle rule evaluation.
///
/// `evaluation_time` is supplied by the host and captured once per run so every
/// subject in that run compares against the same instant. Policies must never
/// reach for a clock of their own — `time.now_ns()` exists, but it would make
/// the same subject decide differently on a retry.
///
/// The fact snapshot is held once, as envelopes, and serializes into two
/// namespaces: `observations` is the envelope map verbatim, and `facts` is
/// derived from it by unwrapping the known values and dropping everything else.
/// Deriving rather than storing both is the point — the simple surface and the
/// advanced one cannot drift apart.
#[derive(Debug, Clone)]
pub struct LifecycleInput {
    pub schema_version: u32,
    pub evaluation_time: DateTime<Utc>,
    pub subject: LifecycleSubjectDoc,
    pub library: LifecycleLibraryDoc,
    /// The quality profile this evaluation is for.
    pub quality_profile: LifecycleQualityProfileDoc,
    /// The title's own facts, at every level.
    pub facts: LifecycleFactsDoc,
    /// The season under evaluation, present only while a season is.
    pub season: Option<LifecycleNarrowSubjectDoc>,
    /// The episode under evaluation, present only while an episode is.
    pub episode: Option<LifecycleNarrowSubjectDoc>,
}

impl Serialize for LifecycleInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let namespaces =
            serialize_fact_namespaces(&self.facts).map_err(serde::ser::Error::custom)?;
        let mut state = serializer.serialize_struct("LifecycleInput", 9)?;
        state.serialize_field("schema_version", &self.schema_version)?;
        state.serialize_field("evaluation_time", &self.evaluation_time)?;
        state.serialize_field("subject", &self.subject)?;
        state.serialize_field("library", &self.library)?;
        state.serialize_field("quality_profile", &self.quality_profile)?;
        state.serialize_field("facts", &namespaces.facts)?;
        state.serialize_field("observations", &namespaces.observations)?;
        if let Some(season) = &self.season {
            state.serialize_field("season", season)?;
        } else {
            state.skip_field("season")?;
        }
        if let Some(episode) = &self.episode {
            state.serialize_field("episode", episode)?;
        } else {
            state.skip_field("episode")?;
        }
        state.end()
    }
}

impl LifecycleInput {
    /// The level this input is evaluated at.
    pub fn level(&self) -> LifecycleSubjectKind {
        self.subject.kind
    }

    /// The facts of the subject under evaluation: the season's or the
    /// episode's own facts at those levels, the title's otherwise.
    pub fn subject_facts(&self) -> &LifecycleFactsDoc {
        match (self.subject.kind, &self.season, &self.episode) {
            (LifecycleSubjectKind::Season, Some(season), _) => &season.facts,
            (LifecycleSubjectKind::Episode, _, Some(episode)) => &episode.facts,
            _ => &self.facts,
        }
    }

    /// [`Self::subject_facts`], mutably.
    pub fn subject_facts_mut(&mut self) -> &mut LifecycleFactsDoc {
        match (self.subject.kind, &mut self.season, &mut self.episode) {
            (LifecycleSubjectKind::Season, Some(season), _) => &mut season.facts,
            (LifecycleSubjectKind::Episode, _, Some(episode)) => &mut episode.facts,
            _ => &mut self.facts,
        }
    }
}

/// One season or one episode as a rule reads it, beside the title's facts.
///
/// Its facts are the same set the title has, described for this season or
/// episode alone: its files, its monitoring, its watch history. Facts that
/// belong to the show (tags, requesters, claims) are the show's. They
/// serialize into `facts` and `observations` exactly as the title's do.
#[derive(Debug, Clone)]
pub struct LifecycleNarrowSubjectDoc {
    /// The season's collection id, or the episode's id.
    pub id: String,
    pub collection_id: Option<String>,
    pub season_number: Option<i32>,
    /// Set for an episode only.
    pub episode_number: Option<i32>,
    pub facts: LifecycleFactsDoc,
}

impl Serialize for LifecycleNarrowSubjectDoc {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let namespaces =
            serialize_fact_namespaces(&self.facts).map_err(serde::ser::Error::custom)?;
        let mut state = serializer.serialize_struct("LifecycleNarrowSubjectDoc", 6)?;
        state.serialize_field("id", &self.id)?;
        state.serialize_field("collection_id", &self.collection_id)?;
        state.serialize_field("season_number", &self.season_number)?;
        state.serialize_field("episode_number", &self.episode_number)?;
        state.serialize_field("facts", &namespaces.facts)?;
        state.serialize_field("observations", &namespaces.observations)?;
        state.end()
    }
}

/// What a lifecycle subject is: a whole title, one season, or one episode.
/// It is also the level an action head acts at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleSubjectKind {
    Title,
    Season,
    Episode,
}

/// Identity of the subject under evaluation. `season_number` and `episode_id`
/// are populated only for the matching subject kind.
#[derive(Debug, Clone, Serialize)]
pub struct LifecycleSubjectDoc {
    pub subject_id: String,
    pub collection_id: Option<String>,
    pub kind: LifecycleSubjectKind,
    pub title_id: String,
    pub season_number: Option<i32>,
    pub episode_id: Option<String>,
    pub facet: String,
    pub name: String,
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifecycleLibraryDoc {
    pub id: String,
    pub name: String,
}

/// What an evaluation of a title covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleEvaluationKind {
    /// The whole title, every file of every quality profile. Title-wide
    /// actions (deleting the title, moving it, tags, monitoring, notices)
    /// are decided here.
    Title,
    /// One quality profile's files. Per-profile actions (deleting files,
    /// searching, changing the quality profile, fetching subtitles) are
    /// decided here.
    QualityProfile,
}

/// The quality profile an evaluation is for, as `input.quality_profile`.
///
/// A title with one quality profile has a single evaluation of kind
/// `title` that describes that profile and decides every action. A title
/// with more than one has a `title` evaluation, which describes its main
/// profile, and one `quality_profile` evaluation per profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LifecycleQualityProfileDoc {
    /// The profile's id. `None` when the title names no profile Scryer can
    /// resolve.
    pub id: Option<String>,
    /// The profile's name, when known.
    pub name: Option<String>,
    /// Whether this is the title's main quality profile.
    pub main: bool,
    pub evaluation: LifecycleEvaluationKind,
}

impl LifecycleQualityProfileDoc {
    /// The main profile of a title with a single evaluation.
    pub fn main(id: Option<String>, name: Option<String>) -> Self {
        Self {
            id,
            name,
            main: true,
            evaluation: LifecycleEvaluationKind::Title,
        }
    }
}

/// The fact snapshot, and the single source of truth for both input
/// namespaces. Every field is an observation envelope: a fact Scryer failed to
/// resolve stays unknown rather than defaulting to a value the rule would read
/// as decisive.
#[derive(Debug, Clone, Serialize)]
pub struct LifecycleFactsDoc {
    pub monitored: Observation<bool>,
    pub tags: Observation<Vec<String>>,
    pub quality_profile_id: Observation<String>,
    /// RFC3339 timestamps.
    pub added_at: Observation<String>,
    /// Provenance: who put the title in the library, and whether a media
    /// request is what created it. These are facts, not a classification —
    /// there is deliberately no derived `origin` field, because "managed",
    /// "requested", and "scan-discovered" are conclusions a rule composes for
    /// itself out of these five observations.
    pub added_by_user_id: Observation<String>,
    pub added_by_username: Observation<String>,
    pub requested: Observation<bool>,
    pub requested_by_user_ids: Observation<Vec<String>>,
    pub requested_by_usernames: Observation<Vec<String>>,
    /// When the title was first requested (RFC3339): the time of the oldest
    /// request that created it. Absent for a title no request created.
    /// Anonymous: it says when, never who.
    pub requested_at: Observation<String>,
    pub first_imported_at: Observation<String>,
    pub last_upgraded_at: Observation<String>,
    pub has_file: Observation<bool>,
    pub file_count: Observation<i64>,
    pub total_file_size_bytes: Observation<i64>,
    pub files: Observation<Vec<LifecycleFileDoc>>,
    pub episode_count: Observation<i64>,
    pub episode_file_count: Observation<i64>,
    pub monitored_episode_count: Observation<i64>,
    /// The subject's unmonitored episodes that the title's filler or recap
    /// policy skips: filler under `skip_filler`, recaps under `skip_recap`.
    /// Always 0 for a title that is not anime. A season counts as fully
    /// monitored when this plus `monitored_episode_count` is
    /// `episode_count`. Absent for a movie, like `episode_count`.
    pub policy_skipped_episode_count: Observation<i64>,
    /// One-based retention positions within the parent show. Rank 1 is newest
    /// by air date; unavailable/ineligible coverage is unknown rather than
    /// absent so `not input.facts.<rank>` cannot authorize deletion.
    pub episode_position_by_air_date: Observation<i64>,
    pub season_position_by_air_date: Observation<i64>,
    pub active_downloads: Observation<bool>,
    /// Media-server watch signals. Every one of these is
    /// unknown unless a signal-sync provider is connected *and* every enabled
    /// connection of it swept cleanly and recently: a partial watch picture
    /// would make "nobody watched this" a lie, and these are the facts a rule
    /// deletes media on.
    pub watched_by_user_ids: Observation<Vec<String>>,
    /// The usernames of `watched_by_user_ids`, in the same order. Unknown
    /// whenever the ids are, and unknown (`user_not_found`) when any of them
    /// no longer resolves to a user, rather than a shorter list.
    pub watched_by_usernames: Observation<Vec<String>>,
    /// One entry per user in `watched_by_user_ids`, in the same order: their
    /// latest play of the subject and their plays of it summed, over every
    /// observed connection. Unknown exactly when `watched_by_usernames` is.
    pub watched_by_users: Observation<Vec<LifecycleWatcherDoc>>,
    pub last_watched_at: Observation<String>,
    pub watched_by_any_requester: Observation<bool>,
    pub watched_by_all_requesters: Observation<bool>,
    /// Whether any account on any enabled media server has played the
    /// subject, linked to a Scryer user or not, and when the most recent such
    /// play was. Anonymous: they say a play happened, never whose. Behind the
    /// same sweep gate as the facts above, except that they do not wait for a
    /// linked user, and also unknown until every enabled connection's full
    /// audience has been read recently. For a season or a show they cover
    /// every aired episode in scope: one play of one episode is enough for
    /// `watched_by_anyone`.
    ///
    /// On Jellyfin and Emby the audience is every user's own played state,
    /// marks included. On Plex it is the owner's own played state, marks
    /// included, and the server's history for every other account, which
    /// holds organic plays only: an item another account marked watched, or
    /// scrobbled, without playing it is not a play here.
    pub watched_by_anyone: Observation<bool>,
    pub last_watched_by_anyone_at: Observation<String>,
    /// Lifecycle claims (spec 0003 FR-041..FR-044). A claim is what a request
    /// approval leaves behind on the title, and these three describe its
    /// lease. Every one of them is unknown when the claim store could
    /// not be read for the pass: a rule that deletes on "the lease expired"
    /// must be held rather than told there is no lease.
    ///
    /// `request_lease_state` is one of `none`, `dormant`, `active`, `expired`,
    /// aggregated over the title's retention claims; expiry is derived against
    /// the evaluation clock, so a lease whose window elapsed reads as expired
    /// before the sweep that flips the row has run.
    pub request_lease_state: Observation<String>,
    pub request_lease_expires_at: Observation<String>,
    pub active_retention_claims: Observation<i64>,
    /// List membership. `lists_added_by_list` says a list, not a person, put
    /// the title in the library. `lists_on_enabled_list` says whether any
    /// enabled list of either scope still lists it; `lists_names` names only
    /// the enabled public lists that do, because a member's personal list
    /// name is private to them. `lists_left_all` is true once every list that
    /// ever listed the title has dropped it, and `lists_left_at` is when the
    /// last one did. `lists_last_list_name` is the public list the title most
    /// recently left. Every one of them is unknown when the list store could
    /// not be read: a rule that removes titles no list wants any more must be
    /// held rather than told nothing lists them.
    pub lists_added_by_list: Observation<bool>,
    pub lists_on_enabled_list: Observation<bool>,
    pub lists_names: Observation<Vec<String>>,
    pub lists_left_all: Observation<bool>,
    pub lists_left_at: Observation<String>,
    pub lists_last_list_name: Observation<String>,
    /// `lists_enabled_ids` are the ids, never the names, of the enabled lists
    /// of either scope that hold the title, and the counts split every list
    /// that holds it by scope. The sightings, days on a list and best rank are
    /// taken over the lists that hold the title now and are absent when none
    /// does. `lists_left_handled` says every departure has had its on-leave
    /// action applied, and is absent when no list ever dropped the title.
    pub lists_enabled_ids: Observation<Vec<String>>,
    pub lists_public_count: Observation<i64>,
    pub lists_personal_count: Observation<i64>,
    /// RFC3339 timestamps.
    pub lists_first_seen_at: Observation<String>,
    pub lists_last_seen_at: Observation<String>,
    pub lists_days_on_list: Observation<i64>,
    pub lists_best_rank: Observation<i64>,
    pub lists_on_leave: Observation<Vec<String>>,
    pub lists_left_handled: Observation<bool>,
    pub lists_membership_states: Observation<Vec<String>>,
    /// Where the request that created the title came from: `manual`,
    /// `public_list` or `personal_list`, and the public list's name. Both are
    /// absent for a title no request created, and the name is absent for
    /// every origin but a public list.
    pub request_origin: Observation<String>,
    pub request_list_name: Observation<String>,
    /// The series movies linked to a show subject: one entry per
    /// `series_movie_links` row, each with its own tags.
    ///
    /// Known and empty for a show with no linked movies — Scryer looked and
    /// there are none — and absent for a movie subject, which cannot have them
    /// at all. A rule reading it on a movie therefore sees a missing key rather
    /// than being held.
    pub series_movies: Observation<Vec<LifecycleSeriesMovieDoc>>,
    /// The configured roots the subject's files are on, one entry per root,
    /// with each root's capacity. Known and empty for a subject with no file
    /// under any configured root.
    ///
    /// Scheduled evaluation reads the capacity sampler's last figure for each
    /// root and never calls the disk. The whole list is unknown when any of
    /// its roots has no usable figure: `storage_not_sampled` for a root not
    /// yet sampled, `storage_sample_stale` for one sampled more than two
    /// sampling intervals ago, and `storage_capacity_unavailable` for one
    /// whose last sample failed. Preview and the execution-time guard take a
    /// figure now, which is unknown only with `storage_capacity_unavailable`.
    pub storage_roots: Observation<Vec<LifecycleStorageRootDoc>>,
    /// Metadata Scryer already stores on the title row. Each is absent when
    /// the metadata provider gave no value, and the movie release dates are
    /// absent for a show. `first_aired` and the release dates are dates as the
    /// provider gave them (`YYYY-MM-DD`), not timestamps.
    pub runtime_minutes: Observation<i64>,
    pub original_language: Observation<String>,
    pub series_status: Observation<String>,
    pub first_aired: Observation<String>,
    pub network: Observation<String>,
    pub studio: Observation<String>,
    pub country: Observation<String>,
    pub popularity: Observation<f64>,
    /// A movie's release date: the earliest release date Scryer knows for
    /// it, of any kind and from any market.
    pub release_date: Observation<String>,
    /// Retired: always unknown (`fact_retired`), so a saved rule that still
    /// reads one is held instead of reading a missing date as "no release".
    pub theatrical_release_date: Observation<String>,
    /// Retired; see [`Self::theatrical_release_date`].
    pub digital_release_date: Observation<String>,
    /// Retired; see [`Self::theatrical_release_date`].
    pub physical_release_date: Observation<String>,
    /// Whole days since the subject was added, against the evaluation clock.
    pub days_since_added: Observation<i64>,
    /// The tallest video stream among the subject's files, in pixels; absent
    /// when no file reports one. Unknown (`not_yet_collected`) while any of
    /// the files has no completed scan, including one whose scan failed or
    /// needs review.
    pub max_video_height: Observation<i64>,
    /// The shape of a show's whole episode list, whatever the subject: its
    /// seasons and its regular episodes, specials left out. An episode has
    /// aired once the calendar day of its air date (UTC) is on or before the
    /// evaluation day, the same test the scoped watch facts use; one with no
    /// air date counts as not aired here, and one with a later day has not
    /// aired. Missing means aired, monitored and without a file. Absent for
    /// movies; unknown when the episode store could not be read, and unknown
    /// (`episode_list_empty`) for a show with no regular episode stored, which
    /// is what a show looks like before its episode list has been read.
    pub season_count: Observation<i64>,
    pub aired_episode_count: Observation<i64>,
    pub unaired_episode_count: Observation<i64>,
    pub missing_episode_count: Observation<i64>,
    /// Aired episodes with a file, as a percentage of aired episodes; absent
    /// when nothing has aired.
    pub aired_episode_file_percent: Observation<f64>,
    pub latest_season_number: Observation<i64>,
    pub latest_aired_episode_date: Observation<String>,
    /// The earliest air date after the evaluation day; absent when none is
    /// scheduled.
    pub next_episode_air_date: Observation<String>,
    /// Genre names from the stored metadata tags. Unknown when the tag store
    /// could not be read.
    pub genres: Observation<Vec<String>>,
    /// The stored rating summary and every external rating behind it. Unknown
    /// when the rating store could not be read; `rating` is absent when no
    /// source rated the title.
    pub rating: Observation<f64>,
    pub ratings: Observation<Vec<LifecycleRatingDoc>>,
    /// The stored content ratings, shaped as request rules see them. Unknown
    /// until the title's metadata has been stored since Scryer began keeping
    /// them, and again after a rematch until the new match is hydrated.
    /// `age_rating` comes from the content ratings alone.
    pub age_rating: Observation<i64>,
    pub certifications: Observation<Vec<LifecycleCertificationDoc>>,
    pub certification_label: Observation<String>,
    pub certification_rank: Observation<i64>,
    /// The stored award wins, shaped as request rules see them. Unknown on the
    /// same terms as the content ratings; once stored, a title that won
    /// nothing has a known zero and an empty list.
    pub award_count: Observation<i64>,
    pub awards: Observation<Vec<LifecycleAwardDoc>>,
    /// Plays of the subject by every account on every enabled media server,
    /// linked to a Scryer user or not, summed. Anonymous, and behind the same
    /// gate as `watched_by_anyone`.
    pub play_count_total: Observation<i64>,
    /// Watch-later lists. A member's watchlist is one of their own personal
    /// list subscriptions to a source that holds what they want to watch
    /// (the Plex, Trakt, TMDb and MDBList watchlists, Simkl and MyAnimeList
    /// plan-to-watch, and the AniList planning list), enabled and signed in.
    /// Every one of these is unknown while any such list has failed its last
    /// sync, never synced, or has not synced recently: a watchlist Scryer has
    /// not read could hold the title. A member with no watchlist contributes
    /// nothing.
    pub watchlisted_by_user_ids: Observation<Vec<String>>,
    pub watchlisted_by_usernames: Observation<Vec<String>>,
    pub watchlisted_by_anyone: Observation<bool>,
    pub watchlisted_by_any_requester: Observation<bool>,
    /// When Scryer first saw the title on any watchlist (RFC3339), and the
    /// providers whose watchlists hold it now.
    pub watchlist_added_at: Observation<String>,
    pub watchlist_origins: Observation<Vec<String>>,
    /// Members who marked the subject a favourite on an enabled Jellyfin or
    /// Emby server. A series title counts a favourite of the series or of any
    /// of its seasons or episodes. A provider's seasons need not be numbered
    /// like Scryer's, so a favourite of the series or of any season counts for
    /// every season and episode subject of the series; an episode favourite
    /// counts for that episode, the season Scryer files it under, and the
    /// series. Scryer cannot read Plex favourites: an instance whose only
    /// enabled servers are Plex has these unknown (`favorites_unsupported`),
    /// as they are while any linked member can only be observed through Plex.
    /// `favorited_by_anyone` counts every account, linked or not. It is known
    /// false once every account on every favourites-capable connection has a
    /// fresh complete read of its favourites and none covers the subject.
    /// Otherwise, with none found, it is unknown: `audience_favorites_not_read`
    /// while an account lacks that read, and `audience_favorites_unsupported`
    /// while a Plex connection is enabled.
    pub favorited_by_user_ids: Observation<Vec<String>>,
    pub favorited_by_usernames: Observation<Vec<String>>,
    pub favorited_by_anyone: Observation<bool>,
    pub favorited_by_any_requester: Observation<bool>,
    /// How far through a show its watchers have got, from the linked users'
    /// plays. On the title they cover the whole show; on a season or an
    /// episode, that subject's own episodes. Specials are left out, as is an
    /// episode with no season or episode number. A played episode counts
    /// toward how far someone has got whatever its air date says, and so
    /// does an episode a linked user is playing now, which also counts as
    /// their most recent play but never as watched; air dates
    /// only decide the aired counts, which are null for a season with an
    /// episode whose airing cannot be told. Unknown while the watch picture
    /// is incomplete or a played row has no user. Absent (`not_a_series`)
    /// for a movie.
    ///
    /// `season_progress` has one row per season in scope, by season number.
    /// Its requester figures are the best single requester's, not a union of
    /// them, and are null for a title no request created. The whole list is
    /// unknown when a requester cannot be observed, like
    /// `watched_by_any_requester`.
    pub season_progress: Observation<Vec<LifecycleSeasonProgressDoc>>,
    /// The highest season and episode any requester has played or is
    /// playing now. A rewatch of an earlier episode never lowers it.
    pub requester_furthest_season_number: Observation<i64>,
    pub requester_furthest_episode_number: Observation<i64>,
    /// The share of that season's aired episodes the requester at that
    /// furthest point has played, from 0 to 100. Unknown
    /// (`episode_air_date_unresolved`) when that season's aired count is
    /// null.
    pub requester_furthest_season_progress_percent: Observation<f64>,
    /// The episode of a requester's most recent play, an episode playing
    /// now included. Unknown when one of their plays carries no time, as
    /// `last_watched_at` is.
    pub requester_last_watched_season_number: Observation<i64>,
    pub requester_last_watched_episode_number: Observation<i64>,
    /// One entry per linked user who played, or is playing, an episode in
    /// scope, by user id.
    pub watch_progress_by_user: Observation<Vec<LifecycleWatchProgressDoc>>,
}

/// One season of a show, as the progress facts see it.
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct LifecycleSeasonProgressDoc {
    pub season_number: i64,
    /// Episodes of the season that have aired; null when one of its
    /// episodes has an airing that cannot be told, as are the other counts.
    pub aired_episode_count: Option<i64>,
    /// The most aired episodes of the season one requester has played; null
    /// for a title no request created, or when the aired count is null.
    pub requester_watched_episode_count: Option<i64>,
    /// The highest episode of the season one requester has played or is
    /// playing now, aired or not; null when none has, or no request created
    /// the title.
    pub requester_furthest_episode_number: Option<i64>,
    /// Aired episodes of the season any linked user has played; null when
    /// the aired count is null.
    pub anyone_linked_watched_episode_count: Option<i64>,
}

/// One linked user's progress through a show, as a rule sees it.
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct LifecycleWatchProgressDoc {
    pub user_id: String,
    pub username: String,
    pub is_requester: bool,
    pub watched_episode_count: i64,
    /// The furthest episode the user has played or is playing now.
    pub furthest_season_number: i64,
    pub furthest_episode_number: i64,
    /// The episode of the user's most recent play, and its time (RFC3339);
    /// an episode playing now counts, at the time it was last seen playing.
    /// All three are null when one of the user's plays carries no time.
    pub last_watched_season_number: Option<i64>,
    pub last_watched_episode_number: Option<i64>,
    pub last_played_at: Option<String>,
}

/// One configured root a subject's files are on, as a rule sees it.
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq)]
pub struct LifecycleStorageRootDoc {
    pub root_id: String,
    pub path: String,
    pub available_bytes: i64,
    pub total_bytes: i64,
    pub available_percent: f64,
}

/// One user who watched a subject, as a rule sees them.
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct LifecycleWatcherDoc {
    pub user_id: String,
    pub username: String,
    /// RFC3339; null when one of the user's plays carries no time, because
    /// the latest of the rest may be older than it.
    pub last_played_at: Option<String>,
    pub play_count: i64,
}

/// One external rating as a rule sees it: the source's own value, its value on
/// Scryer's common scale, and its vote count when the source gives one.
#[derive(Debug, Clone, Serialize, serde::Deserialize, PartialEq)]
pub struct LifecycleRatingDoc {
    pub source: String,
    pub value: Option<f64>,
    pub normalized: f64,
    pub votes: Option<i64>,
}

/// One certification as a rule sees it; the same shape request rules read.
pub type LifecycleCertificationDoc = crate::request::RequestCertificationDoc;

/// One award win as a rule sees it; the same shape request rules read.
pub type LifecycleAwardDoc = crate::request::RequestAwardDoc;

/// Facts that name, or are computed from, identifiable people.
///
/// Authoring a matcher that reads one of these is a way of asking the instance
/// who added, requested, or watched something, so the host requires the author
/// to already hold the instance's permission-management authority. The list
/// lives here, beside the fact document, because it is a property of the facts
/// themselves rather than of any one caller.
///
/// `requested`, `requested_at`, `last_watched_at`, `watched_by_anyone`,
/// `last_watched_by_anyone_at`, `play_count_total`, `watchlisted_by_anyone`,
/// `watchlist_added_at`, `watchlist_origins` and `favorited_by_anyone` are
/// deliberately absent: they are anonymous aggregates that say something
/// happened, never who did it.
pub const PERSON_TARGETED_LIFECYCLE_FACTS: [&str; 22] = [
    "added_by_user_id",
    "added_by_username",
    "requested_by_user_ids",
    "requested_by_usernames",
    "watched_by_user_ids",
    "watched_by_usernames",
    "watched_by_users",
    "watched_by_any_requester",
    "watched_by_all_requesters",
    "watchlisted_by_user_ids",
    "watchlisted_by_usernames",
    "watchlisted_by_any_requester",
    "favorited_by_user_ids",
    "favorited_by_usernames",
    "favorited_by_any_requester",
    "season_progress",
    "requester_furthest_season_number",
    "requester_furthest_episode_number",
    "requester_furthest_season_progress_percent",
    "requester_last_watched_season_number",
    "requester_last_watched_episode_number",
    "watch_progress_by_user",
];

/// Facts read from members' Jellyfin and Emby favourites. The host reads the
/// stored favourites only for a rule that reads one.
pub const FAVORITE_LIFECYCLE_FACTS: [&str; 4] = [
    "favorited_by_user_ids",
    "favorited_by_usernames",
    "favorited_by_anyone",
    "favorited_by_any_requester",
];

/// Facts read from members' watch-later lists. The host loads the list
/// subscriptions behind them only for a rule that reads one.
pub const WATCHLIST_LIFECYCLE_FACTS: [&str; 6] = [
    "watchlisted_by_user_ids",
    "watchlisted_by_usernames",
    "watchlisted_by_anyone",
    "watchlisted_by_any_requester",
    "watchlist_added_at",
    "watchlist_origins",
];

/// Facts read from the stored metadata tags and ratings. The host reads those
/// stores only for a rule that reads one.
pub const METADATA_LIFECYCLE_FACTS: [&str; 3] = ["genres", "rating", "ratings"];

/// Facts read from the stored content ratings. The host reads that store only
/// for a rule that reads one.
pub const CONTENT_RATING_LIFECYCLE_FACTS: [&str; 4] = [
    "age_rating",
    "certifications",
    "certification_label",
    "certification_rank",
];

/// Facts read from the stored awards. The host reads that store only for a
/// rule that reads one.
pub const AWARD_LIFECYCLE_FACTS: [&str; 2] = ["award_count", "awards"];

/// Facts read from one grouped count over a show's stored episodes. The host
/// reads it only for a rule that reads one.
pub const EPISODE_SHAPE_LIFECYCLE_FACTS: [&str; 8] = [
    "season_count",
    "aired_episode_count",
    "unaired_episode_count",
    "missing_episode_count",
    "aired_episode_file_percent",
    "latest_season_number",
    "latest_aired_episode_date",
    "next_episode_air_date",
];

/// Facts computed from media-server watch history.
///
/// A rule that reads one decided on plays stored by the last sweep, so the
/// executor reads the server again before acting on it: a play since that
/// sweep is evidence the stored facts do not have yet. The favourites are in
/// this group too: they come from the same sweep.
pub const WATCH_LIFECYCLE_FACTS: [&str; 20] = [
    "watched_by_user_ids",
    "watched_by_usernames",
    "watched_by_users",
    "last_watched_at",
    "watched_by_any_requester",
    "watched_by_all_requesters",
    "watched_by_anyone",
    "last_watched_by_anyone_at",
    "play_count_total",
    "favorited_by_user_ids",
    "favorited_by_usernames",
    "favorited_by_anyone",
    "favorited_by_any_requester",
    "season_progress",
    "requester_furthest_season_number",
    "requester_furthest_episode_number",
    "requester_furthest_season_progress_percent",
    "requester_last_watched_season_number",
    "requester_last_watched_episode_number",
    "watch_progress_by_user",
];

/// One series movie as a rule sees it.
///
/// A series movie is a link between a show and a shared movie record, not a
/// title, so it has no library, no facet, and no id a title-scoped action could
/// be pointed at. What it does have is its own tag bag, which is why it is here:
/// `add_tags` and `remove_tags` act on the subject title only, so a rule that
/// wants to reason about "this show has an untagged movie" needs to read the
/// movies rather than act on them.
#[derive(Debug, Clone, Serialize)]
pub struct LifecycleSeriesMovieDoc {
    pub link_id: String,
    pub name: String,
    pub year: Option<i32>,
    pub monitored: bool,
    pub has_file: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct LifecycleFileDoc {
    /// Explicit media metadata detected 3D. False also covers unexamined files.
    #[serde(default)]
    pub is_3d: bool,
    pub size_bytes: Option<i64>,
    pub quality: Option<String>,
    pub video_codec: Option<String>,
    pub video_width: Option<i32>,
    pub video_height: Option<i32>,
    pub audio_languages: Vec<String>,
    pub subtitle_languages: Vec<String>,
    pub audio_codec: Option<String>,
    pub audio_channels: Option<i32>,
    pub audio_bitrate_kbps: Option<i32>,
    pub video_bitrate_kbps: Option<i32>,
    pub video_bit_depth: Option<i32>,
    pub video_hdr_format: Option<String>,
    pub added_at: Option<String>,
    /// Scryer encoded this file from another with a transcode profile.
    #[serde(default)]
    pub transcoded: bool,
    /// The name of the transcode profile that encoded the file; `None` for
    /// a file no profile encoded, or once that profile is removed.
    #[serde(default)]
    pub transcode_profile: Option<String>,
    /// What the file was encoded from. For a file nothing was encoded from,
    /// the file itself.
    #[serde(default)]
    pub source: LifecycleFileSourceDoc,
}

/// The facts of the file a lifecycle file was encoded from, as
/// `input.facts.files[].source`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct LifecycleFileSourceDoc {
    pub quality: Option<String>,
    pub video_codec: Option<String>,
    pub video_height: Option<i32>,
    pub video_bit_depth: Option<i32>,
    pub video_hdr_format: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_channels: Option<i32>,
    pub size_bytes: Option<i64>,
}

// ── Output contract ─────────────────────────────────────────────────────────

/// Closed output of one lifecycle matcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleOutcome {
    Match,
    NoMatch,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecycleDecision {
    pub outcome: LifecycleOutcome,
    pub reason_codes: Vec<String>,
    /// The actions the rule declared for this subject. Always empty when the
    /// outcome is [`LifecycleOutcome::Unknown`]: a rule that was held, by the
    /// host or by its own `unknown`, asks for nothing.
    pub actions: LifecycleActions,
}

/// One rule's decision, attributed to the exact policy revision that produced
/// it via `policy_content_hash`.
pub type LifecycleEvalRecord = EvalRecord<LifecycleDecision>;

/// A per-rule failure. A rule that errors produces no record at all, so it can
/// never advance a candidate.
#[derive(Debug, Clone)]
pub struct LifecycleEvalError {
    pub rule_set_id: String,
    pub rule_set_name: String,
    /// What went wrong, as one of the codes in [`crate::diagnostic_codes`]:
    /// `RULE_RUNTIME_ERROR`, `RULE_OUTPUT_INVALID`, or the code of the
    /// condition that refused the rule's source at load.
    pub code: &'static str,
    /// Display text; code never reads it.
    pub message: String,
}

pub type LifecycleEvalResult = EvalOutcome<LifecycleDecision, LifecycleEvalError>;

// ── Package rewriting and wrapper generation ────────────────────────────────

/// Rewrite (or insert) the package declaration so stored lifecycle source
/// always carries the lifecycle prefix plus the system-assigned rule ID.
pub fn rewrite_package_declaration(rego_source: &str, rule_id: &str) -> String {
    crate::runtime::rewrite_package_declaration_with_prefix(
        rego_source,
        USER_PACKAGE_PREFIX,
        rule_id,
    )
}

/// Source for the generated evaluation entry point.
///
/// `object.get` with a default is what makes `unknown`, `reasons` and every
/// action head optional: a rule whose body fails leaves the name off the
/// package document entirely, and the default fills in. A head that is defined
/// with the wrong type survives to the host, which rejects it rather than
/// coercing it. `match` is not projected: it is an ordinary author helper.
pub(crate) fn decision_wrapper_source(rule_id: &str) -> String {
    object_wrapper_source(
        WRAPPER_PACKAGE_PREFIX,
        USER_PACKAGE_PREFIX,
        rule_id,
        "decision",
        &[
            WrapperField::new("unknown", HOLD_RULE_NAME, "false"),
            WrapperField::new("reasons", "reasons", "[]"),
        ]
        .into_iter()
        .chain(LifecycleActionHead::ALL.into_iter().map(|head| {
            WrapperField::new(head.rule_name(), head.rule_name(), head.wrapper_default())
        }))
        .collect::<Vec<_>>(),
    )
}

pub(crate) fn decision_wrapper_rule_path(rule_id: &str) -> String {
    format!("data.{WRAPPER_PACKAGE_PREFIX}.{rule_id}.decision")
}

pub(crate) fn decision_wrapper_policy_path(rule_id: &str) -> String {
    format!("internal/{rule_id}_lifecycle_wrapper.rego")
}

pub(crate) fn user_policy_path(rule_id: &str) -> String {
    format!("lifecycle/{rule_id}.rego")
}

// ── Engine ──────────────────────────────────────────────────────────────────

/// A lifecycle matcher loaded from the database.
#[derive(Debug, Clone)]
pub struct LifecyclePolicy {
    pub id: String,
    pub name: String,
    pub rego_source: String,
}

/// The lifecycle policy family: what the shared core needs to know to run
/// lifecycle matchers, and nothing else.
pub struct LifecycleFamily;

impl PolicyRecord for LifecyclePolicy {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn rego_source(&self) -> &str {
        &self.rego_source
    }
}

impl PolicyFamily for LifecycleFamily {
    const NAME: &'static str = "lifecycle";
    const USER_PACKAGE_PREFIX: &'static str = USER_PACKAGE_PREFIX;
    const WRAPPER_PACKAGE_PREFIX: &'static str = WRAPPER_PACKAGE_PREFIX;
    /// Host-derived unknownness is the whole point of the lifecycle family:
    /// a matcher that reads a fact Scryer could not observe is held before it
    /// is consulted.
    const TRACKS_REFERENCED_FACTS: bool = true;

    type Policy = LifecyclePolicy;
    type Input = LifecycleInput;
    type Decision = LifecycleDecision;
    type RuleExtra = ();
    /// The level the subject is evaluated at.
    type EvalContext = LifecycleSubjectKind;
    type EvalError = LifecycleEvalError;
    const NESTED_FACT_SECTIONS: &'static [&'static str] =
        validation::LIFECYCLE_NESTED_FACT_SECTIONS;

    fn limits() -> RuntimeLimits {
        RuntimeLimits::lifecycle_defaults()
    }

    fn user_policy_path(rule_id: &str) -> String {
        user_policy_path(rule_id)
    }

    fn wrapper_policy_path(rule_id: &str) -> String {
        decision_wrapper_policy_path(rule_id)
    }

    fn wrapper_source(rule_id: &str) -> String {
        decision_wrapper_source(rule_id)
    }

    fn wrapper_rule_path(rule_id: &str) -> String {
        decision_wrapper_rule_path(rule_id)
    }

    fn rule_extra(_policy: &Self::Policy) -> Self::RuleExtra {}

    /// The host helpers (`days_since`) live in the rule's own package so an
    /// author calls them unqualified.
    fn support_modules(
        policy: &Self::Policy,
        module: &regorus::unstable::Module,
    ) -> Vec<(String, String)> {
        lifecycle_actions::helper_modules(&policy.id, module)
    }

    /// A matcher whose fact dependencies cannot be read off its source must not
    /// load at all: the host could not then tell whether it is deciding on
    /// evidence Scryer actually has.
    fn referenced_facts(
        policy: &Self::Policy,
        policy_path: &str,
    ) -> Result<BTreeSet<String>, String> {
        validation::lifecycle_fact_references(&policy.rego_source, policy_path)
    }

    fn referenced_facts_from_module(
        _policy: &Self::Policy,
        _policy_path: &str,
        module: &regorus::unstable::Module,
    ) -> Result<BTreeSet<String>, String> {
        validation::lifecycle_fact_references_from_module(module)
    }

    fn hold_rule_name() -> Option<&'static str> {
        Some(HOLD_RULE_NAME)
    }

    fn held_decision(reason_codes: Vec<String>) -> Self::Decision {
        LifecycleDecision {
            outcome: LifecycleOutcome::Unknown,
            reason_codes,
            actions: LifecycleActions::default(),
        }
    }

    fn decode(
        value: &Value,
        _rule_id: &str,
        _rule_name: &str,
        _extra: &Self::RuleExtra,
        level: &Self::EvalContext,
    ) -> Result<Self::Decision, String> {
        decode_decision(value, *level)
    }

    /// The same action scan validation runs. A stored source that would no
    /// longer save, or whose actions the host cannot read, never decides.
    fn load_refusal(
        _policy: &Self::Policy,
        module: &regorus::unstable::Module,
    ) -> Option<crate::policy::PolicyRefusal> {
        lifecycle_actions::load_refusal(module)
    }

    fn eval_error(
        rule: &RuleHandle<Self::RuleExtra>,
        kind: crate::policy::PolicyErrorKind,
        message: String,
    ) -> Self::EvalError {
        LifecycleEvalError {
            rule_set_id: rule.id.clone(),
            rule_set_name: rule.name.clone(),
            code: kind.code(),
            message,
        }
    }
}

/// Pre-compiled engine holding every active lifecycle matcher.
///
/// Built once per rule-set revision and shared; evaluators are cheap clones
/// created per evaluation run.
pub type LifecycleRulesEngine = PolicyEngine<LifecycleFamily>;

/// Evaluates every loaded matcher against one subject at a time.
pub type LifecycleRulesEvaluator = PolicyEvaluator<LifecycleFamily>;

impl LifecycleRulesEvaluator {
    /// Evaluate every loaded matcher against one subject.
    ///
    /// Per-rule failures — compilation-clean rules that error at runtime,
    /// exceed the execution budget, or return a malformed decision — are
    /// collected and never abort the batch. A failing rule contributes no
    /// record, so it cannot advance or cancel a candidate.
    ///
    /// A rule that reads a fact Scryer could not observe for this subject is
    /// held before it is consulted at all. On the simple surface an unknown
    /// fact is simply a missing key, which a policy would otherwise read as a
    /// decisive "no" — so the host, not the author, is what makes an
    /// unobservable fact fail closed. Rules that opt out by reading
    /// `input.observations.*` are consulted normally and may still declare
    /// their own `unknown`, which composes with this one: either is enough to
    /// hold the subject.
    ///
    /// A held rule is not evaluated, so its reason codes are the observations'
    /// own — the operator sees *which fact* Scryer could not read, which is the
    /// actionable half. A policy's `reasons` still apply on every path where
    /// the policy is consulted at all, including its own `unknown`.
    ///
    /// Each rule decides only through the heads of the input's level: a
    /// season reads `*_season` heads, an episode `*_episode` heads, and a
    /// title the bare ones. The caller evaluates a subject only for rules
    /// that act at its level.
    pub fn evaluate(&mut self, input: &LifecycleInput) -> Result<LifecycleEvalResult, RulesError> {
        self.evaluate_policies(input, &input.level())
    }

    /// Evaluate one season or episode beside its title's prepared document.
    ///
    /// The result is the one [`Self::evaluate`] gives for the title's input
    /// with `subject` as its subject and `narrow` under `season` or
    /// `episode`: the same document reaches the rules, the same size bound
    /// applies, and the same unobservable facts hold a rule. Only the cost
    /// differs. The title's part is shared rather than copied and serialized
    /// again for each of its seasons and episodes.
    ///
    /// `subject.kind` says which section `narrow` is. A title subject has no
    /// section, so it is refused; evaluate it with [`Self::evaluate`].
    pub fn evaluate_beside_title(
        &mut self,
        title: &LifecycleTitleDocument,
        subject: &LifecycleSubjectDoc,
        narrow: &LifecycleNarrowSubjectDoc,
    ) -> Result<LifecycleEvalResult, RulesError> {
        let section = match subject.kind {
            LifecycleSubjectKind::Season => "season",
            LifecycleSubjectKind::Episode => "episode",
            LifecycleSubjectKind::Title => {
                return Err(RulesError::Evaluation(
                    "a title subject is not evaluated beside its own document".to_string(),
                ));
            }
        };
        self.evaluate_prepared_where(
            |limits| title.nested_input(limits, section, subject, narrow),
            &subject.kind,
            "all",
            |_| true,
        )
    }
}

/// A title's input document, prepared once so that each of its seasons and
/// episodes is evaluated beside it without copying or serializing it again.
///
/// It holds every top-level field of the title's document but `subject`,
/// which each season and episode replaces with its own.
#[derive(Debug, Clone)]
pub struct LifecycleTitleDocument {
    fields: std::collections::BTreeMap<Value, Value>,
    /// The serialized length of the title's document, less its `subject`
    /// value.
    bytes_without_subject: usize,
    /// The title's facts Scryer could not observe.
    unobservable: std::collections::BTreeMap<String, String>,
}

impl LifecycleTitleDocument {
    /// Prepare a title's own input. `None` for an input that already carries
    /// a season or an episode, which is not a title's own, or one that does
    /// not serialize; the caller then evaluates each nested input whole.
    pub fn prepare(title_input: &LifecycleInput) -> Option<Self> {
        if title_input.season.is_some() || title_input.episode.is_some() {
            return None;
        }
        let bytes = crate::runtime::serialized_len(title_input).ok()?;
        let subject_bytes = crate::runtime::serialized_len(&title_input.subject).ok()?;
        // The engine takes a deserializable document; see
        // `runtime::bounded_input_document` for why it is a serde_json value.
        let document = serde_json::to_value(title_input).ok()?;
        let unobservable = crate::policy::observation::unobservable_facts(&document);
        let serde_json::Value::Object(document) = document else {
            return None;
        };
        let fields = document
            .into_iter()
            .filter(|(name, _)| name != "subject")
            .map(|(name, value)| (Value::from(name), Value::from(value)))
            .collect();
        Some(Self {
            fields,
            bytes_without_subject: bytes.checked_sub(subject_bytes)?,
            unobservable,
        })
    }

    /// The engine input, and its unobservable facts, for one season or
    /// episode beside this title.
    fn nested_input(
        &self,
        limits: &RuntimeLimits,
        section: &'static str,
        subject: &LifecycleSubjectDoc,
        narrow: &LifecycleNarrowSubjectDoc,
    ) -> Result<(Value, std::collections::BTreeMap<String, String>), RulesError> {
        // The nested document's text is the title's with the subject value
        // swapped and `,"<section>":<narrow>` appended as its last field.
        let size = self.bytes_without_subject
            + crate::runtime::serialized_len(subject)?
            + section.len()
            + r#","":"#.len()
            + crate::runtime::serialized_len(narrow)?;
        if size > limits.max_input_bytes {
            return Err(RulesError::InputTooLarge {
                size,
                limit: limits.max_input_bytes,
            });
        }
        // Engine documents are serde_json values; see
        // `runtime::bounded_input_document`.
        let narrow = serde_json::to_value(narrow)?;
        let mut unobservable = self.unobservable.clone();
        unobservable.extend(
            crate::policy::observation::unobservable_facts(&narrow)
                .into_iter()
                .map(|(name, reason)| (format!("{section}.{name}"), reason)),
        );
        let mut fields = self.fields.clone();
        fields.insert(
            Value::from("subject"),
            Value::from(serde_json::to_value(subject)?),
        );
        fields.insert(Value::from(section), Value::from(narrow));
        Ok((Value::from(fields), unobservable))
    }
}

// ── Output validation ───────────────────────────────────────────────────────

/// Convert the wrapper's decision object into the closed output contract.
///
/// Fails closed: anything that is not exactly the declared shape becomes an
/// error for that rule instead of a coerced decision.
pub(crate) fn decode_decision(
    value: &Value,
    level: LifecycleSubjectKind,
) -> Result<LifecycleDecision, String> {
    if matches!(value, Value::Undefined) {
        return Err("decision rule produced no value".to_string());
    }
    if value.as_object().is_err() {
        return Err("decision must be an object".to_string());
    }

    let unknown = *value["unknown"]
        .as_bool()
        .map_err(|_| "'unknown' must be a boolean".to_string())?;
    let reason_codes = decode_reasons(&value["reasons"])?;
    // Decoded before the outcome is known, so a head of the wrong type is an
    // error for the rule even on a subject the rule holds.
    let actions = decode_actions(value, level)?;

    // Unknown wins over every action: a rule that cannot see enough to decide
    // must hold the candidate rather than advance it. Otherwise a subject
    // matches exactly when at least one action head fired for it.
    let outcome = if unknown {
        LifecycleOutcome::Unknown
    } else if !actions.is_empty() {
        LifecycleOutcome::Match
    } else {
        LifecycleOutcome::NoMatch
    };

    // A held subject gets no actions, whatever the heads evaluated to.
    let actions = if outcome == LifecycleOutcome::Unknown {
        LifecycleActions::default()
    } else {
        actions
    };

    Ok(LifecycleDecision {
        outcome,
        reason_codes,
        actions,
    })
}

// ── Synthetic input ─────────────────────────────────────────────────────────

/// Build a representative input for validation dry-runs: a Title subject with
/// every fact known, so a rule reaching for any documented fact executes its
/// real path. Nothing is unknown here on purpose — validation is about whether
/// the rule is well-formed, and a rule held for unobservable facts would prove
/// nothing about that.
pub fn synthetic_lifecycle_input() -> LifecycleInput {
    let mut input = synthetic_title_input();
    // Both narrow sections, so a season or episode head dry-runs its real
    // path too. Validation refuses a head that reads another level's
    // section, so carrying both never lets one head see the other's facts.
    input.season = Some(LifecycleNarrowSubjectDoc {
        id: "season-1".to_string(),
        collection_id: Some("season-1".to_string()),
        season_number: Some(1),
        episode_number: None,
        facts: input.facts.clone(),
    });
    input.episode = Some(LifecycleNarrowSubjectDoc {
        id: "episode-1".to_string(),
        collection_id: Some("season-1".to_string()),
        season_number: Some(1),
        episode_number: Some(1),
        facts: input.facts.clone(),
    });
    input
}

/// The synthetic title alone, with no season or episode section.
pub fn synthetic_title_input() -> LifecycleInput {
    LifecycleInput {
        schema_version: LIFECYCLE_INPUT_SCHEMA_VERSION,
        evaluation_time: DateTime::<Utc>::from_timestamp(1_700_000_000, 0)
            .expect("fixed synthetic timestamp is in range"),
        subject: LifecycleSubjectDoc {
            subject_id: "title-1".into(),
            collection_id: None,
            kind: LifecycleSubjectKind::Title,
            title_id: "title-1".to_string(),
            season_number: None,
            episode_id: None,
            facet: "movie".to_string(),
            name: "Test Movie".to_string(),
            year: Some(2024),
        },
        library: LifecycleLibraryDoc {
            id: "library-1".to_string(),
            name: "Movies".to_string(),
        },
        quality_profile: LifecycleQualityProfileDoc::main(
            Some("profile-1".to_string()),
            Some("Standard".to_string()),
        ),
        facts: LifecycleFactsDoc {
            monitored: Observation::known(true),
            tags: Observation::known(vec!["keep".to_string()]),
            quality_profile_id: Observation::known("profile-1".to_string()),
            added_at: Observation::known("2024-01-01T00:00:00Z".to_string()),
            added_by_user_id: Observation::known("user-1".to_string()),
            added_by_username: Observation::known("operator".to_string()),
            requested: Observation::known(true),
            requested_by_user_ids: Observation::known(vec!["user-1".to_string()]),
            requested_by_usernames: Observation::known(vec!["operator".to_string()]),
            requested_at: Observation::known("2023-12-15T00:00:00Z".to_string()),
            first_imported_at: Observation::known("2024-01-02T00:00:00Z".to_string()),
            last_upgraded_at: Observation::known("2024-02-01T00:00:00Z".to_string()),
            has_file: Observation::known(true),
            file_count: Observation::known(1),
            total_file_size_bytes: Observation::known(8_000_000_000),
            files: Observation::known(vec![LifecycleFileDoc {
                is_3d: false,
                size_bytes: Some(8_000_000_000),
                quality: Some("2160P".to_string()),
                video_codec: Some("hevc".to_string()),
                video_width: Some(3840),
                video_height: Some(2160),
                audio_languages: vec!["eng".to_string()],
                subtitle_languages: vec!["eng".to_string()],
                audio_codec: Some("eac3".to_string()),
                audio_channels: Some(6),
                audio_bitrate_kbps: Some(640),
                video_bitrate_kbps: Some(16_000),
                video_bit_depth: Some(10),
                video_hdr_format: Some("hdr10".to_string()),
                added_at: Some("2024-01-02T00:00:00Z".to_string()),
                transcoded: false,
                transcode_profile: None,
                source: LifecycleFileSourceDoc {
                    quality: Some("2160P".to_string()),
                    video_codec: Some("hevc".to_string()),
                    video_height: Some(2160),
                    video_bit_depth: Some(10),
                    video_hdr_format: Some("hdr10".to_string()),
                    audio_codec: Some("eac3".to_string()),
                    audio_channels: Some(6),
                    size_bytes: Some(8_000_000_000),
                },
            }]),
            episode_count: Observation::known(0),
            episode_file_count: Observation::known(0),
            monitored_episode_count: Observation::known(0),
            policy_skipped_episode_count: Observation::known(0),
            episode_position_by_air_date: Observation::known(1),
            season_position_by_air_date: Observation::known(1),
            active_downloads: Observation::known(false),
            watched_by_user_ids: Observation::known(vec!["user-1".to_string()]),
            watched_by_usernames: Observation::known(vec!["operator".to_string()]),
            watched_by_users: Observation::known(vec![LifecycleWatcherDoc {
                user_id: "user-1".to_string(),
                username: "operator".to_string(),
                last_played_at: Some("2024-03-01T00:00:00Z".to_string()),
                play_count: 2,
            }]),
            last_watched_at: Observation::known("2024-03-01T00:00:00Z".to_string()),
            watched_by_any_requester: Observation::known(true),
            watched_by_all_requesters: Observation::known(true),
            watched_by_anyone: Observation::known(true),
            last_watched_by_anyone_at: Observation::known("2024-03-02T00:00:00Z".to_string()),
            request_lease_state: Observation::known("none".to_string()),
            // The one deliberately absent fact in the synthetic document: a
            // title with no live lease has no expiry, and inventing one would
            // make a dry-run of "the lease lapsed before <date>" pass against a
            // date no instance ever produced.
            request_lease_expires_at: Observation::absent(),
            active_retention_claims: Observation::known(0),
            lists_added_by_list: Observation::known(true),
            lists_on_enabled_list: Observation::known(false),
            lists_names: Observation::known(Vec::new()),
            lists_left_all: Observation::known(true),
            lists_left_at: Observation::known("2024-04-01T00:00:00Z".to_string()),
            lists_last_list_name: Observation::known("Fixture Picks".to_string()),
            lists_enabled_ids: Observation::known(Vec::new()),
            lists_public_count: Observation::known(0),
            lists_personal_count: Observation::known(0),
            lists_first_seen_at: Observation::known("2024-01-01T00:00:00Z".to_string()),
            lists_last_seen_at: Observation::known("2024-03-31T00:00:00Z".to_string()),
            lists_days_on_list: Observation::known(120),
            lists_best_rank: Observation::known(1),
            lists_on_leave: Observation::known(Vec::new()),
            lists_left_handled: Observation::known(true),
            lists_membership_states: Observation::known(vec!["in_library".to_string()]),
            request_origin: Observation::known("public_list".to_string()),
            request_list_name: Observation::known("Fixture Picks".to_string()),
            // A movie subject: series movies do not apply to it at all.
            series_movies: Observation::absent(),
            storage_roots: Observation::known(vec![LifecycleStorageRootDoc {
                root_id: "root-1".to_string(),
                path: "/media/movies".to_string(),
                available_bytes: 500_000_000_000,
                total_bytes: 2_000_000_000_000,
                available_percent: 25.0,
            }]),
            runtime_minutes: Observation::known(118),
            original_language: Observation::known("en".to_string()),
            // A movie subject: a show's status does not apply to it.
            series_status: Observation::absent(),
            first_aired: Observation::absent(),
            network: Observation::absent(),
            studio: Observation::known("Fixture Studio".to_string()),
            country: Observation::known("us".to_string()),
            popularity: Observation::known(12.5),
            release_date: Observation::known("2023-11-10".to_string()),
            theatrical_release_date: Observation::unknown("fact_retired"),
            digital_release_date: Observation::unknown("fact_retired"),
            physical_release_date: Observation::unknown("fact_retired"),
            days_since_added: Observation::known(120),
            max_video_height: Observation::known(2160),
            season_count: Observation::known(3),
            aired_episode_count: Observation::known(28),
            unaired_episode_count: Observation::known(2),
            missing_episode_count: Observation::known(1),
            aired_episode_file_percent: Observation::known(96.4),
            latest_season_number: Observation::known(3),
            latest_aired_episode_date: Observation::known("2024-02-01".to_string()),
            next_episode_air_date: Observation::known("2024-02-08".to_string()),
            genres: Observation::known(vec!["Drama".to_string()]),
            rating: Observation::known(7.4),
            ratings: Observation::known(vec![LifecycleRatingDoc {
                source: "imdb".to_string(),
                value: Some(7.4),
                normalized: 7.4,
                votes: Some(1200),
            }]),
            age_rating: Observation::known(13),
            certifications: Observation::known(vec![LifecycleCertificationDoc {
                country: "US".to_string(),
                value: "PG-13".to_string(),
                source: "mpa".to_string(),
            }]),
            certification_label: Observation::known("PG-13".to_string()),
            certification_rank: Observation::known(2),
            award_count: Observation::known(1),
            awards: Observation::known(vec![LifecycleAwardDoc {
                award: "Fixture Prize".to_string(),
                award_id: "Q1".to_string(),
                year: Some(2023),
                recipient: "Fixture Feature".to_string(),
                recipient_id: "Q2".to_string(),
                given_to: "work".to_string(),
            }]),
            play_count_total: Observation::known(3),
            watchlisted_by_user_ids: Observation::known(vec!["user-1".to_string()]),
            watchlisted_by_usernames: Observation::known(vec!["operator".to_string()]),
            watchlisted_by_anyone: Observation::known(true),
            watchlisted_by_any_requester: Observation::known(true),
            watchlist_added_at: Observation::known("2023-12-01T00:00:00Z".to_string()),
            watchlist_origins: Observation::known(vec!["trakt".to_string()]),
            favorited_by_user_ids: Observation::known(vec!["user-1".to_string()]),
            favorited_by_usernames: Observation::known(vec!["member".to_string()]),
            favorited_by_anyone: Observation::known(true),
            favorited_by_any_requester: Observation::absent(),
            season_progress: Observation::absent(),
            requester_furthest_season_number: Observation::absent(),
            requester_furthest_episode_number: Observation::absent(),
            requester_furthest_season_progress_percent: Observation::absent(),
            requester_last_watched_season_number: Observation::absent(),
            requester_last_watched_episode_number: Observation::absent(),
            watch_progress_by_user: Observation::absent(),
        },
        season: None,
        episode: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::num::NonZeroU32;
    use core::time::Duration;
    use std::assert_matches;

    fn policy(id: &str, body: &str) -> LifecyclePolicy {
        LifecyclePolicy {
            id: id.to_string(),
            name: format!("rule {id}"),
            rego_source: rewrite_package_declaration(body, id),
        }
    }

    fn evaluate(policies: &[LifecyclePolicy]) -> LifecycleEvalResult {
        evaluate_against(policies, synthetic_lifecycle_input())
    }

    fn evaluate_against(
        policies: &[LifecyclePolicy],
        input: LifecycleInput,
    ) -> LifecycleEvalResult {
        let engine = LifecycleRulesEngine::build(policies).expect("policies should compile");
        engine
            .evaluator()
            .evaluate(&input)
            .expect("evaluation should succeed")
    }

    #[test]
    fn stereo_boolean_is_available_to_lifecycle_rules() {
        let policy = policy(
            "stereo_file",
            "unmonitor if { input.facts.files[_].is_3d == true }",
        );
        let validation =
            crate::validation::validate_lifecycle_rule(&policy.rego_source, &policy.id).unwrap();
        assert!(validation.valid, "{:?}", validation.errors);
        for is_3d in [false, true] {
            let mut input = synthetic_lifecycle_input();
            input.facts.files = Observation::known(vec![LifecycleFileDoc {
                is_3d,
                size_bytes: None,
                quality: None,
                video_codec: None,
                video_width: None,
                video_height: None,
                audio_languages: vec![],
                subtitle_languages: vec![],
                audio_codec: None,
                audio_channels: None,
                audio_bitrate_kbps: None,
                video_bitrate_kbps: None,
                video_bit_depth: None,
                video_hdr_format: None,
                added_at: None,
                transcoded: false,
                transcode_profile: None,
                source: LifecycleFileSourceDoc::default(),
            }]);
            let result = evaluate_against(std::slice::from_ref(&policy), input);
            assert!(result.errors.is_empty(), "{:?}", result.errors);
            assert_eq!(
                result.records[0].decision.outcome,
                if is_3d {
                    LifecycleOutcome::Match
                } else {
                    LifecycleOutcome::NoMatch
                }
            );
        }
        let mut input = synthetic_lifecycle_input();
        input.facts.files = Observation::unknown("not_examined");
        let result = evaluate_against(&[policy], input);
        assert_eq!(
            result.records[0].decision.outcome,
            LifecycleOutcome::Unknown
        );
    }

    #[test]
    fn matching_rule_reports_match() {
        let result = evaluate(&[policy(
            "monitored_movie",
            "unmonitor if {\n  input.facts.monitored\n}\n",
        )]);

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.records.len(), 1);
        assert_eq!(result.records[0].decision.outcome, LifecycleOutcome::Match);
        assert!(result.records[0].decision.reason_codes.is_empty());
    }

    #[test]
    fn evaluator_reuse_tracks_changed_known_and_unknown_facts() {
        let engine = LifecycleRulesEngine::build(&[policy(
            "monitored_movie",
            "unmonitor if {\n  input.facts.monitored\n}\n",
        )])
        .expect("policy should compile");
        let mut evaluator = engine.evaluator();

        let mut input = synthetic_lifecycle_input();
        input.facts.monitored = Observation::known(true);
        assert_eq!(
            evaluator.evaluate(&input).unwrap().records[0]
                .decision
                .outcome,
            LifecycleOutcome::Match
        );

        input.facts.monitored = Observation::known(false);
        assert_eq!(
            evaluator.evaluate(&input).unwrap().records[0]
                .decision
                .outcome,
            LifecycleOutcome::NoMatch
        );

        input.facts.monitored = Observation::unknown("source_unavailable");
        let held = evaluator.evaluate(&input).unwrap();
        assert_eq!(held.records[0].decision.outcome, LifecycleOutcome::Unknown);
        assert_eq!(
            held.records[0].decision.reason_codes,
            vec!["source_unavailable".to_string()]
        );

        input.facts.monitored = Observation::known(true);
        assert_eq!(
            evaluator.evaluate(&input).unwrap().records[0]
                .decision
                .outcome,
            LifecycleOutcome::Match
        );
    }

    #[test]
    fn undefined_match_reports_no_match() {
        let result = evaluate(&[policy(
            "never_matches",
            "unmonitor if {\n  input.subject.facet == \"series\"\n}\n",
        )]);

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.records[0].decision.outcome,
            LifecycleOutcome::NoMatch
        );
    }

    /// The manual surface: `input.observations.*` never triggers host-derived
    /// unknownness, so a rule that opts into it still owns its own `unknown`.
    #[test]
    fn a_policy_declared_unknown_takes_precedence_over_match() {
        let result = evaluate(&[policy(
            "holds_on_unknown",
            "unmonitor := true\n\nunknown if {\n  input.observations.last_upgraded_at.status == \"known\"\n}\n",
        )]);

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.records[0].decision.outcome,
            LifecycleOutcome::Unknown
        );
    }

    /// The core of schema v2: no `unknown if` is written anywhere, and the rule
    /// is still held because a fact it reads is one Scryer could not observe.
    #[test]
    fn a_rule_reading_an_unobservable_fact_is_held_without_declaring_unknown() {
        let mut input = synthetic_lifecycle_input();
        input.facts.active_downloads = Observation::unknown("not_yet_collected");

        let result = evaluate_against(
            &[policy(
                "downloads_in_flight",
                "unmonitor if {\n  not input.facts.active_downloads\n}\n",
            )],
            input,
        );

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.records[0].decision.outcome,
            LifecycleOutcome::Unknown,
            "a missing key would otherwise read as a decisive 'no downloads'"
        );
        assert_eq!(
            result.records[0].decision.reason_codes,
            vec!["not_yet_collected".to_string()]
        );
    }

    #[test]
    fn a_negated_unavailable_retention_rank_is_held_not_matched() {
        let mut input = synthetic_lifecycle_input();
        input.facts.episode_position_by_air_date =
            Observation::unknown("retention_rank_unavailable");

        let result = evaluate_against(
            &[policy(
                "not_ranked_episode",
                "unmonitor if {\n  not input.facts.episode_position_by_air_date\n}\n",
            )],
            input,
        );

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.records[0].decision.outcome,
            LifecycleOutcome::Unknown,
            "a missing rank must never become a destructive retention match"
        );
        assert_eq!(
            result.records[0].decision.reason_codes,
            vec!["retention_rank_unavailable".to_string()]
        );
    }

    #[test]
    fn retention_examples_keep_the_newest_downloaded_episodes_and_seasons() {
        // These are the editor's scope-specific examples: rank one is newest,
        // so a policy deletes only positions after the retained window.
        const KEEP_NEWEST_TWO_DOWNLOADED_EPISODES: &str =
            "unmonitor_episode if {\n  input.episode.facts.episode_position_by_air_date > 2\n}\n";
        const KEEP_NEWEST_ONE_DOWNLOADED_SEASON: &str =
            "unmonitor_season if {\n  input.season.facts.season_position_by_air_date > 1\n}\n";

        let mut episode_input = synthetic_lifecycle_input();
        episode_input.subject.kind = LifecycleSubjectKind::Episode;
        episode_input.subject.episode_id = Some("episode-3".to_string());
        episode_input.season = None;
        if let Some(episode) = episode_input.episode.as_mut() {
            episode.facts.episode_position_by_air_date = Observation::known(3);
        }
        let episode_result = evaluate_against(
            &[policy(
                "keep_newest_two_downloaded_episodes",
                KEEP_NEWEST_TWO_DOWNLOADED_EPISODES,
            )],
            episode_input,
        );

        let mut season_input = synthetic_lifecycle_input();
        season_input.subject.kind = LifecycleSubjectKind::Season;
        season_input.subject.collection_id = Some("season-2".to_string());
        season_input.subject.season_number = Some(2);
        season_input.episode = None;
        if let Some(season) = season_input.season.as_mut() {
            season.facts.season_position_by_air_date = Observation::known(2);
        }
        let season_result = evaluate_against(
            &[policy(
                "keep_newest_one_downloaded_season",
                KEEP_NEWEST_ONE_DOWNLOADED_SEASON,
            )],
            season_input,
        );

        for result in [&episode_result, &season_result] {
            assert!(result.errors.is_empty(), "{:?}", result.errors);
            assert_eq!(
                result.records[0].decision.outcome,
                LifecycleOutcome::Match,
                "ranked subjects after the retained window must match their example"
            );
        }
    }

    /// Absence is an answer. `added_by_user_id` is absent for a scan-created
    /// title, and a rule keying on that must decide rather than hold.
    #[test]
    fn a_rule_matching_an_absent_fact_decides_rather_than_holding() {
        let mut input = synthetic_lifecycle_input();
        input.facts.added_by_user_id = Observation::absent_because("title_added_by_system");

        let result = evaluate_against(
            &[policy(
                "system_added",
                "unmonitor if {\n  not input.facts.added_by_user_id\n  input.facts.has_file\n}\n",
            )],
            input,
        );

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.records[0].decision.outcome, LifecycleOutcome::Match);
        assert!(result.records[0].decision.reason_codes.is_empty());
    }

    /// Every unobservable fact the rule reads contributes its reason, once.
    #[test]
    fn held_rules_report_the_union_of_the_reasons_that_held_them() {
        let mut input = synthetic_lifecycle_input();
        input.facts.active_downloads = Observation::unknown("not_yet_collected");
        input.facts.last_upgraded_at = Observation::unknown("not_yet_collected");
        input.facts.added_by_username = Observation::unknown("user_not_found");

        let result = evaluate_against(
            &[policy(
                "many_unknowns",
                "unmonitor if {\n  input.facts.active_downloads\n  input.facts.last_upgraded_at\n  \
                 input.facts.added_by_username == \"operator\"\n}\n",
            )],
            input,
        );

        assert_eq!(
            result.records[0].decision.reason_codes,
            vec![
                "not_yet_collected".to_string(),
                "user_not_found".to_string()
            ],
            "one code per distinct reason, in fact-name order"
        );
    }

    /// The opt-out has to actually opt out, or the advanced surface is
    /// unreachable: a rule reading the envelope sees the unknown itself.
    #[test]
    fn observation_references_do_not_trigger_host_derived_unknownness() {
        let mut input = synthetic_lifecycle_input();
        input.facts.active_downloads = Observation::unknown("not_yet_collected");

        let result = evaluate_against(
            &[policy(
                "inspects_the_envelope",
                "unmonitor if {\n  input.observations.active_downloads.status == \"unknown\"\n}\n\n\
                 reasons contains reason if {\n  \
                   reason := input.observations.active_downloads.reason\n\
                 }\n",
            )],
            input,
        );

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.records[0].decision.outcome, LifecycleOutcome::Match);
        assert_eq!(
            result.records[0].decision.reason_codes,
            vec!["not_yet_collected".to_string()]
        );
    }

    /// `evaluation_time` is the clock rules are meant to use, and date maths on
    /// it has to work — this is what the regorus `time` feature buys.
    #[test]
    fn evaluation_time_supports_date_arithmetic() {
        const AGE_SOURCE: &str = "day_ns := (24 * 60 * 60) * 1000000000\n\n\
             unmonitor if {\n  \
               age := time.parse_rfc3339_ns(input.evaluation_time) - \
             time.parse_rfc3339_ns(input.facts.added_at)\n  \
               age > 180 * day_ns\n\
             }\n";

        // Synthetic input is evaluated at 2023-11-14.
        let mut old = synthetic_lifecycle_input();
        old.facts.added_at = Observation::known("2020-01-01T00:00:00Z".to_string());
        let matched = evaluate_against(&[policy("added_long_ago", AGE_SOURCE)], old);
        assert!(matched.errors.is_empty(), "{:?}", matched.errors);
        assert_eq!(
            matched.records[0].decision.outcome,
            LifecycleOutcome::Match,
            "date maths must actually run, not evaluate to undefined"
        );

        let mut recent = synthetic_lifecycle_input();
        recent.facts.added_at = Observation::known("2023-11-01T00:00:00Z".to_string());
        let unmatched = evaluate_against(&[policy("added_recently", AGE_SOURCE)], recent);
        assert!(unmatched.errors.is_empty(), "{:?}", unmatched.errors);
        assert_eq!(
            unmatched.records[0].decision.outcome,
            LifecycleOutcome::NoMatch
        );
    }

    #[test]
    fn reason_codes_are_collected_from_a_set_rule() {
        let result = evaluate(&[policy(
            "set_reasons",
            "unmonitor := true\n\nreasons contains \"stale\"\n\nreasons contains \"unwatched\"\n",
        )]);

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.records[0].decision.reason_codes,
            vec!["stale".to_string(), "unwatched".to_string()]
        );
    }

    #[test]
    fn reason_codes_are_collected_from_an_array_rule() {
        let result = evaluate(&[policy(
            "array_reasons",
            "unmonitor := true\n\nreasons := [\"first\", \"second\"]\n",
        )]);

        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.records[0].decision.reason_codes,
            vec!["first".to_string(), "second".to_string()]
        );
    }

    #[test]
    fn non_boolean_match_is_an_error_not_a_decision() {
        let result = evaluate(&[policy("numeric_match", "unmonitor := 1\n")]);

        assert!(result.records.is_empty(), "{:?}", result.records);
        assert_eq!(result.errors.len(), 1);
        assert_eq!(
            result.errors[0].code,
            crate::diagnostic_codes::RULE_OUTPUT_INVALID,
            "{}",
            result.errors[0].message
        );
    }

    #[test]
    fn oversized_reason_list_is_rejected() {
        let entries = Vec::from_fn(MAX_REASON_CODES + 1, |i| format!("\"reason_{i}\"")).join(", ");
        let result = evaluate(&[policy(
            "too_many_reasons",
            &format!("unmonitor := true\n\nreasons := [{entries}]\n"),
        )]);

        assert!(result.records.is_empty(), "{:?}", result.records);
        assert!(
            result.errors[0].message.contains("at most 32"),
            "{}",
            result.errors[0].message
        );
    }

    #[test]
    fn overlong_reason_code_is_rejected() {
        let long = "x".repeat(MAX_REASON_CODE_LEN + 1);
        let result = evaluate(&[policy(
            "long_reason",
            &format!("unmonitor := true\n\nreasons := [\"{long}\"]\n"),
        )]);

        assert!(result.records.is_empty(), "{:?}", result.records);
        assert!(
            result.errors[0].message.contains("at most 120"),
            "{}",
            result.errors[0].message
        );
    }

    #[test]
    fn a_broken_rule_does_not_stop_the_batch() {
        let result = evaluate(&[
            policy(
                "broken",
                "unmonitor if {\n  lower(input.subject.year) == \"x\"\n}\n",
            ),
            policy("healthy", "unmonitor := true\n"),
        ]);

        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].rule_set_id, "broken");
        assert_eq!(result.records.len(), 1);
        assert_eq!(result.records[0].rule_set_id, "healthy");
        assert_eq!(result.records[0].decision.outcome, LifecycleOutcome::Match);
    }

    #[test]
    fn execution_budget_turns_a_runaway_rule_into_an_error() {
        let mut limits = RuntimeLimits::lifecycle_defaults();
        limits.max_execution_time = Duration::from_millis(1);
        limits.timer_check_interval = NonZeroU32::new(1).expect("non-zero");

        let policies = [policy(
            "runaway",
            "unmonitor if {\n  count([1 |\n    some i in numbers.range(1, 3000)\n    some j in numbers.range(1, 3000)\n    i == j\n  ]) > 0\n}\n",
        )];
        let engine =
            LifecycleRulesEngine::build_with_limits(&policies, limits).expect("should compile");
        let result = engine
            .evaluator()
            .evaluate(&synthetic_lifecycle_input())
            .expect("evaluation should return, not hang");

        assert!(result.records.is_empty(), "{:?}", result.records);
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].rule_set_id, "runaway");
    }

    #[test]
    fn records_carry_a_stable_policy_content_hash() {
        let policies = [policy("hashed", "unmonitor := true\n")];
        let first = evaluate(&policies);
        let second = evaluate(&policies);

        let hash = &first.records[0].policy_content_hash;
        assert_eq!(hash.len(), 64);
        assert_eq!(hash, &second.records[0].policy_content_hash);
        assert_eq!(
            hash,
            &runtime::content_hash(&policies[0].rego_source),
            "record hash must be the hash of the stored source"
        );
    }

    #[test]
    fn empty_engine_evaluates_to_nothing() {
        let engine = LifecycleRulesEngine::empty();
        assert!(engine.is_empty());
        assert_eq!(engine.rule_count(), 0);
        let result = engine
            .evaluator()
            .evaluate(&synthetic_lifecycle_input())
            .expect("evaluation should succeed");
        assert!(result.records.is_empty());
        assert!(result.errors.is_empty());
    }

    #[test]
    fn oversized_input_is_rejected_before_evaluation() {
        let mut limits = RuntimeLimits::lifecycle_defaults();
        limits.max_input_bytes = 16;
        let engine = LifecycleRulesEngine::build_with_limits(
            &[policy("tiny", "unmonitor := true\n")],
            limits,
        )
        .expect("should compile");
        let err = engine
            .evaluator()
            .evaluate(&synthetic_lifecycle_input())
            .expect_err("input should exceed the bound");
        assert_matches!(err, RulesError::InputTooLarge { .. }, "{err:?}");
    }

    #[test]
    fn the_input_document_carries_bare_facts_and_full_observations() {
        let mut input = synthetic_lifecycle_input();
        input.facts.active_downloads = Observation::unknown("not_yet_collected");
        input.facts.added_by_user_id = Observation::absent_because("title_added_by_system");

        let doc = serde_json::to_value(&input).expect("input serializes");

        assert_eq!(doc["schema_version"], 2);
        // Known: bare value on facts, envelope on observations.
        assert_eq!(doc["facts"]["monitored"], true);
        assert_eq!(doc["observations"]["monitored"]["status"], "known");
        assert_eq!(doc["observations"]["monitored"]["value"], true);
        // Unknown and absent: missing from facts entirely, still on
        // observations with the reason that explains them.
        for fact in ["active_downloads", "added_by_user_id"] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert!(doc["observations"][fact]["reason"].is_string(), "{fact}");
        }
        assert_eq!(doc["observations"]["active_downloads"]["status"], "unknown");
        assert_eq!(doc["observations"]["added_by_user_id"]["status"], "absent");
        // The two namespaces describe the same facts, so neither can gain a
        // key the other never heard of.
        for fact in doc["facts"].as_object().expect("facts object").keys() {
            assert!(doc["observations"].get(fact).is_some(), "{fact}");
        }
    }

    #[test]
    fn unknown_observations_serialize_without_a_value() {
        let doc = serde_json::to_value(Observation::<bool>::unknown("source_unreachable"))
            .expect("serializable");
        assert_eq!(doc["status"], "unknown");
        assert_eq!(doc["reason"], "source_unreachable");
        assert!(doc.get("value").is_none());

        let absent = serde_json::to_value(Observation::<bool>::absent()).expect("serializable");
        assert_eq!(absent["status"], "absent");
        assert!(absent.get("observed_at").is_none());
    }

    /// The wrapper is what every stored matcher is evaluated through, so its
    /// text is a contract with the rules already in people's databases. It is
    /// generated by the shared core; it must come out character for character
    /// as written here, and a change to its package needs a migration that
    /// rewrites the stored sources to match.
    #[test]
    fn the_generated_wrapper_is_unchanged_and_projects_the_family_hold_head() {
        assert_eq!(
            decision_wrapper_source("rule_1"),
            "package scryer.lifecycle.wrapper.rule_1\n\
             import rego.v1\n\n\
             decision := {\n\
             \t\"unknown\": object.get(data.scryer.lifecycle.user.rule_1, \"unknown\", false),\n\
             \t\"reasons\": object.get(data.scryer.lifecycle.user.rule_1, \"reasons\", []),\n\
             \t\"unmonitor\": object.get(data.scryer.lifecycle.user.rule_1, \"unmonitor\", false),\n\
             \t\"delete_files\": object.get(data.scryer.lifecycle.user.rule_1, \"delete_files\", false),\n\
             \t\"delete_title\": object.get(data.scryer.lifecycle.user.rule_1, \"delete_title\", false),\n\
             \t\"search\": object.get(data.scryer.lifecycle.user.rule_1, \"search\", false),\n\
             \t\"set_quality_profile\": object.get(data.scryer.lifecycle.user.rule_1, \"set_quality_profile\", null),\n\
             \t\"add_tags\": object.get(data.scryer.lifecycle.user.rule_1, \"add_tags\", []),\n\
             \t\"remove_tags\": object.get(data.scryer.lifecycle.user.rule_1, \"remove_tags\", []),\n\
             \t\"monitor\": object.get(data.scryer.lifecycle.user.rule_1, \"monitor\", false),\n\
             \t\"fetch_subtitles\": object.get(data.scryer.lifecycle.user.rule_1, \"fetch_subtitles\", false),\n\
             \t\"move_to_library\": object.get(data.scryer.lifecycle.user.rule_1, \"move_to_library\", null),\n\
             \t\"move_to_root\": object.get(data.scryer.lifecycle.user.rule_1, \"move_to_root\", null),\n\
             \t\"notify\": object.get(data.scryer.lifecycle.user.rule_1, \"notify\", null),\n\
             \t\"monitor_season\": object.get(data.scryer.lifecycle.user.rule_1, \"monitor_season\", false),\n\
             \t\"unmonitor_season\": object.get(data.scryer.lifecycle.user.rule_1, \"unmonitor_season\", false),\n\
             \t\"delete_season_files\": object.get(data.scryer.lifecycle.user.rule_1, \"delete_season_files\", false),\n\
             \t\"fetch_season_subtitles\": object.get(data.scryer.lifecycle.user.rule_1, \"fetch_season_subtitles\", false),\n\
             \t\"notify_season\": object.get(data.scryer.lifecycle.user.rule_1, \"notify_season\", null),\n\
             \t\"monitor_episode\": object.get(data.scryer.lifecycle.user.rule_1, \"monitor_episode\", false),\n\
             \t\"unmonitor_episode\": object.get(data.scryer.lifecycle.user.rule_1, \"unmonitor_episode\", false),\n\
             \t\"delete_episode_files\": object.get(data.scryer.lifecycle.user.rule_1, \"delete_episode_files\", false),\n\
             \t\"fetch_episode_subtitles\": object.get(data.scryer.lifecycle.user.rule_1, \"fetch_episode_subtitles\", false),\n\
             \t\"notify_episode\": object.get(data.scryer.lifecycle.user.rule_1, \"notify_episode\", null),\n\
             \t\"transcode_keep\": object.get(data.scryer.lifecycle.user.rule_1, \"transcode_keep\", null),\n\
             \t\"transcode_replace\": object.get(data.scryer.lifecycle.user.rule_1, \"transcode_replace\", null),\n\
             \t\"transcode_season_keep\": object.get(data.scryer.lifecycle.user.rule_1, \"transcode_season_keep\", null),\n\
             \t\"transcode_season_replace\": object.get(data.scryer.lifecycle.user.rule_1, \"transcode_season_replace\", null),\n\
             \t\"transcode_episode_keep\": object.get(data.scryer.lifecycle.user.rule_1, \"transcode_episode_keep\", null),\n\
             \t\"transcode_episode_replace\": object.get(data.scryer.lifecycle.user.rule_1, \"transcode_episode_replace\", null),\n\
             }\n"
        );
        assert_eq!(
            decision_wrapper_rule_path("rule_1"),
            "data.scryer.lifecycle.wrapper.rule_1.decision"
        );
        assert_eq!(user_policy_path("rule_1"), "lifecycle/rule_1.rego");
        assert_eq!(
            decision_wrapper_policy_path("rule_1"),
            "internal/rule_1_lifecycle_wrapper.rego"
        );

        // Lifecycle says `unknown if`; the request family will say
        // `manual if`. The head the wrapper reads is exactly what the family
        // declares, so the two cannot drift apart.
        let hold = LifecycleFamily::hold_rule_name().expect("lifecycle holds");
        assert_eq!(hold, "unknown");
        assert!(
            decision_wrapper_source("rule_1").contains(&format!("\"{hold}\", false)")),
            "the wrapper must read the head the family declares"
        );
    }

    #[test]
    fn an_action_head_written_under_data_is_refused_at_compile() {
        // The action scan reads heads by their leading name, so a head
        // spelled as a full `data.` path would slip past it. The Rego compiler
        // refuses any rule that shadows `data`, which keeps such a head from
        // ever deciding an action.
        for body in [
            "data.scryer.lifecycle.user.data_head.delete_files := true\n",
            "data.scryer.lifecycle.user.data_head.delete_title if { true }\n",
        ] {
            assert!(
                LifecycleRulesEngine::build(&[policy("data_head", body)]).is_err(),
                "{body}"
            );
            let validated = crate::validation::validate_lifecycle_rule(
                &rewrite_package_declaration(body, "data_head"),
                "data_head",
            )
            .expect("validation runs");
            assert!(!validated.valid, "{body}");
            let codes: Vec<&str> = validated
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code)
                .collect();
            assert_eq!(
                codes,
                vec![crate::diagnostic_codes::RULE_COMPILATION_ERROR],
                "{body}"
            );
        }
    }

    /// A season and an episode input as the host nests them: the title's own
    /// input with the subject replaced and one narrow section added.
    fn nested_inputs() -> Vec<(LifecycleInput, LifecycleInput)> {
        let mut title = synthetic_title_input();
        title.subject.facet = "series".to_string();
        title.facts.active_downloads = Observation::unknown("not_yet_collected");
        title.facts.added_by_user_id = Observation::absent_because("title_added_by_system");
        let mut out = Vec::new();
        for kind in [LifecycleSubjectKind::Season, LifecycleSubjectKind::Episode] {
            for position in [1, 3] {
                let mut facts = title.facts.clone();
                facts.monitored = Observation::known(position == 1);
                facts.last_watched_at = Observation::unknown("episode_play_time_missing");
                facts.season_position_by_air_date = Observation::known(position);
                facts.episode_position_by_air_date = Observation::known(position);
                let narrow = LifecycleNarrowSubjectDoc {
                    id: format!("narrow-{position}"),
                    collection_id: Some("season-1".to_string()),
                    season_number: Some(position as i32),
                    episode_number: (kind == LifecycleSubjectKind::Episode).then_some(7),
                    facts,
                };
                let mut nested = title.clone();
                nested.subject.kind = kind;
                nested.subject.subject_id = narrow.id.clone();
                nested.subject.collection_id = narrow.collection_id.clone();
                nested.subject.season_number = narrow.season_number;
                nested.subject.name = format!("Subject \"{position}\" · é");
                match kind {
                    LifecycleSubjectKind::Season => nested.season = Some(narrow),
                    _ => nested.episode = Some(narrow),
                }
                out.push((title.clone(), nested));
            }
        }
        out
    }

    fn narrow_of(input: &LifecycleInput) -> (&'static str, &LifecycleNarrowSubjectDoc) {
        match (&input.season, &input.episode) {
            (Some(season), None) => ("season", season),
            (None, Some(episode)) => ("episode", episode),
            _ => panic!("a nested input carries exactly one section"),
        }
    }

    /// The document composed from a prepared title is the document the whole
    /// nested input serializes to: same value, same size, same unobservable
    /// facts.
    #[test]
    fn a_prepared_title_composes_the_document_the_whole_input_serializes_to() {
        for (title, nested) in nested_inputs() {
            let prepared = LifecycleTitleDocument::prepare(&title).expect("title prepares");
            let (section, narrow) = narrow_of(&nested);
            let whole_len = runtime::serialized_len(&nested).expect("input serializes");

            let mut limits = RuntimeLimits::lifecycle_defaults();
            limits.max_input_bytes = whole_len;
            let whole = runtime::bounded_input_document(&nested, &limits).expect("fits exactly");
            let expected_unobservable = crate::policy::observation::unobservable_facts_in(
                &whole,
                validation::LIFECYCLE_NESTED_FACT_SECTIONS,
            );
            let (composed, unobservable) = prepared
                .nested_input(&limits, section, &nested.subject, narrow)
                .expect("the composed document fits the same bound");
            assert_eq!(composed, Value::from(whole));
            assert_eq!(unobservable, expected_unobservable);
            assert!(unobservable.contains_key("active_downloads"));
            assert!(unobservable.contains_key(&format!("{section}.last_watched_at")));

            limits.max_input_bytes = whole_len - 1;
            let whole_err = runtime::bounded_input_document(&nested, &limits)
                .expect_err("one byte over the bound");
            let composed_err = prepared
                .nested_input(&limits, section, &nested.subject, narrow)
                .expect_err("one byte over the bound");
            assert_eq!(format!("{whole_err:?}"), format!("{composed_err:?}"));
        }
    }

    /// Evaluating beside a prepared title decides what evaluating the whole
    /// nested input decides: matches, no-matches, holds and errors alike.
    #[test]
    fn evaluating_beside_a_prepared_title_decides_what_the_whole_input_decides() {
        let policies = [
            policy(
                "old_seasons",
                "unmonitor_season if {\n  input.season.facts.season_position_by_air_date > 1\n}\n",
            ),
            policy(
                "old_episodes",
                "unmonitor_episode if {\n  input.episode.facts.episode_position_by_air_date > 2\n  not input.facts.added_by_user_id\n}\n",
            ),
            policy(
                "held_by_the_title",
                "unmonitor_season if {\n  input.facts.active_downloads == 0\n}\nunmonitor_episode if {\n  input.facts.active_downloads == 0\n}\n",
            ),
            policy(
                "held_by_the_subject",
                "unmonitor_season if {\n  input.season.facts.last_watched_at\n}\nunmonitor_episode if {\n  input.episode.facts.last_watched_at\n}\n",
            ),
            policy(
                "reads_the_subject",
                "unmonitor_season if {\n  input.subject.kind == \"season\"\n  input.season.id == input.subject.subject_id\n  input.season.facts.monitored\n}\nunmonitor_episode if {\n  input.episode.episode_number == 7\n  not input.episode.facts.monitored\n}\n",
            ),
        ];
        let engine = LifecycleRulesEngine::build(&policies).expect("policies compile");
        let mut outcomes = BTreeSet::new();
        for (title, nested) in nested_inputs() {
            let prepared = LifecycleTitleDocument::prepare(&title).expect("title prepares");
            let (_, narrow) = narrow_of(&nested);
            let whole = engine
                .evaluator()
                .evaluate(&nested)
                .expect("the whole input evaluates");
            let beside = engine
                .evaluator()
                .evaluate_beside_title(&prepared, &nested.subject, narrow)
                .expect("the composed input evaluates");
            assert_eq!(format!("{whole:?}"), format!("{beside:?}"));
            assert_eq!(whole.records.len() + whole.errors.len(), policies.len());
            outcomes.extend(
                whole
                    .records
                    .iter()
                    .map(|record| format!("{:?}", record.decision.outcome)),
            );
        }
        assert_eq!(
            outcomes.len(),
            3,
            "match, no-match and held all occur: {outcomes:?}"
        );
    }

    #[test]
    fn a_title_subject_is_not_evaluated_beside_its_own_document() {
        let title = synthetic_title_input();
        let nested = synthetic_lifecycle_input();
        assert!(LifecycleTitleDocument::prepare(&nested).is_none());
        let prepared = LifecycleTitleDocument::prepare(&title).expect("title prepares");
        let engine = LifecycleRulesEngine::build(&[policy("any", "unmonitor := true\n")])
            .expect("policy compiles");
        let narrow = nested.season.as_ref().expect("synthetic season");
        assert!(
            engine
                .evaluator()
                .evaluate_beside_title(&prepared, &title.subject, narrow)
                .is_err()
        );
    }
}
