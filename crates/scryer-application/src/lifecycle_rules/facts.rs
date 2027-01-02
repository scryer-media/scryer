//! Fact snapshots for lifecycle rule evaluation.
//!
//! Every fact the matcher can read is built here, from ports Scryer already
//! has. A fact Scryer cannot resolve becomes [`Observation::unknown`] with a
//! stable code rather than a plausible-looking default: the engine holds any
//! rule that reads an unknown fact, which is the fail-closed behaviour
//! lifecycle depends on. Guessing `false`, `0`, or "the newest file" would silently
//! authorize a destructive action on evidence Scryer never had.
//!
//! The distinction between `absent` and `unknown` is what drives that, so it is
//! decided here and nowhere else. `absent` is an answer — the source replied
//! and there is nothing there — and rules see it as a missing key they may act
//! on. `unknown` is a gap, and rules never see it at all on `input.facts`;
//! they get held instead.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use scryer_domain::{
    LifecycleClaim, LifecycleClaimState, LifecycleRuleSubjectKind as Scope, MediaFacet, Title,
    UserMediaSignal,
};
use scryer_rules::lifecycle::{
    LIFECYCLE_INPUT_SCHEMA_VERSION, LifecycleFactsDoc, LifecycleFileDoc, LifecycleInput,
    LifecycleLibraryDoc, LifecycleQualityProfileDoc, LifecycleSeasonProgressDoc,
    LifecycleSeriesMovieDoc, LifecycleSubjectDoc, LifecycleSubjectKind, LifecycleWatchProgressDoc,
    LifecycleWatcherDoc, Observation,
};

use crate::ports::AudiencePlay;
use crate::types::TitleMediaFile;

/// Stable reason codes for facts Scryer cannot observe.
///
/// These are part of the rule-authoring contract twice over: they are the
/// reason codes recorded on a candidate the engine held, and a matcher reading
/// `input.observations.<fact>.reason` compares against exactly these strings.
pub mod unknown_reason {
    crate::reason_codes! {
        /// Why a fact is unknown, or known to be absent.
        pub enum UnknownReason {
            /// Scryer does not record this signal yet. Applies to `last_upgraded_at`
            /// (no distinct upgrade event exists — the newest file timestamp is a
            /// different fact and must not stand in for it), `active_downloads`
            /// (download-state wiring does not exist yet).
            NotYetCollected => "not_yet_collected",
            /// The title has files, but none of their rows carry a parseable
            /// timestamp, so the first-import instant is genuinely unavailable.
            FileTimestampsUnavailable => "file_timestamps_unavailable",
            /// The title carries no `created_by`, which is what a scan- or
            /// discovery-created title looks like: nobody added it through the add
            /// flow. This is an *absence* reason, not an unknown one — the source
            /// answered, and the answer is that there is no adding user.
            TitleAddedBySystem => "title_added_by_system",
            /// A user id Scryer holds no longer resolves to a user row. The id itself
            /// stays known; only the name is unavailable, so a rule matching on names
            /// is held rather than told the wrong one.
            UserNotFound => "user_not_found",
            /// Watch signals are recorded per movie and per episode, never per show.
            /// A caller that bypasses the scoped builder has no complete show inventory
            /// to intersect, and a silent `false` would let "delete what nobody
            /// watched" fire on every show in the library.
            ShowWatchRollupUnavailable => "show_watch_rollup_unavailable",
            /// A whole-show or season completion set cannot be determined because at
            /// least one episode has no parseable air date.
            EpisodeAirDateUnresolved => "episode_air_date_unresolved",
            /// No longer raised: once the watch gate is fresh, an aired episode with
            /// no row in the media-server snapshot counts as unwatched. Kept because a
            /// released code is never reused.
            EpisodeWatchHistoryMissing => "episode_watch_history_missing",
            /// A played episode lacks a timestamp. `last_watched_at` is informative,
            /// never a synthetic completion timestamp, and therefore stays unknown.
            EpisodePlayTimeMissing => "episode_play_time_missing",
            /// A played movie row lacks a timestamp. The title was watched, so
            /// `last_watched_at` cannot be absent ("never watched"), and with one play
            /// time missing the newest one is not known either.
            PlayTimeMissing => "play_time_missing",
            /// A requested episode/season rank cannot be proven from current eligible
            /// downloaded coverage. This includes missing, unreadable, shared, future,
            /// special, and unresolved-air-date episodes. Unknown keeps a negated rank
            /// matcher from treating a missing rank as deletion permission.
            RetentionRankUnavailable => "retention_rank_unavailable",
            /// A media-file path could not be inspected, so an episode download count
            /// cannot honestly say how many episode files are present.
            EpisodeFileCoverageUnresolved => "episode_file_coverage_unresolved",
            /// No enabled media-server connection of a signal-sync provider exists, so
            /// nothing could have reported a play. Distinct from "nobody watched it".
            NoMediaServerConnection => "no_media_server_connection",
            /// An enabled signal-sync connection has never completed a clean sweep, so
            /// its part of the watch picture has never been read at all.
            SignalSyncNeverSucceeded => "signal_sync_never_succeeded",
            SignalSyncIncomplete => "signal_sync_incomplete",
            /// An enabled signal-sync connection last swept cleanly longer ago than
            /// [`super::WATCH_SIGNAL_FRESHNESS_HOURS`], so what it reported may no
            /// longer be true.
            SignalsStale => "signals_stale",
            /// A played row carries no Scryer user id. Participants are verified links,
            /// so this should not occur — but an unattributable watcher must fail
            /// closed rather than silently vanish from the watcher set.
            SignalIdentityMissing => "signal_identity_missing",
            /// The gate passed and no play was ever recorded for the subject. An
            /// *absence* reason: the signal store answered, and the answer is nothing.
            NeverWatched => "never_watched",
            /// The subject has no requesters, so "did the requesters watch it" has no
            /// subject set to be true or false over. An absence reason, not an unknown:
            /// Scryer looked and there is nobody to ask about.
            TitleNotRequested => "title_not_requested",
            /// The fact is no longer collected. It stays in the document as unknown
            /// so a saved rule that still reads it is held, never matched on a
            /// missing value.
            FactRetired => "fact_retired",
            /// A requester holds no verified linked account on any enabled signal-sync
            /// connection. Their watch state is unknowable, so neither requester
            /// rollup can be honest about them.
            RequesterNotLinked => "requester_not_linked",
            /// Every enabled signal-sync connection swept cleanly, but not one of them
            /// carries a verified linked account — so nobody in the instance is
            /// observable at all. A clean sweep over an empty roster reports no plays
            /// for every subject, which is "Scryer can see nobody", not "nobody watched
            /// it", and the difference is what a "delete what nobody watched" rule
            /// deletes on.
            NoLinkedParticipants => "no_linked_participants",
            /// Every enabled signal-sync connection swept cleanly and someone holds a
            /// verified linked account, but no sweep has yet read any of those links:
            /// they were all made after the last sweep listed its participants (or
            /// before the first sweep after an upgrade). Scryer has read nobody's
            /// plays, so it reports no watch picture until a sweep reads them.
            ParticipantsNotYetSwept => "participants_not_yet_swept",
            /// A requester holds a verified linked account that no sweep has read
            /// yet, so their plays on it have never been seen. Distinct from
            /// [`REQUESTER_NOT_LINKED`]: the requester is linked, and the next sweep
            /// makes them observable.
            RequesterNotYetSwept => "requester_not_yet_swept",
            /// The lifecycle-claim store could not be read for this pass, so nothing is
            /// known about the title's leases. Every claim fact is
            /// unknown together, for the whole chunk, exactly like the watch gate: a
            /// rule that deletes on "the lease expired" must be held rather than told
            /// there is no lease.
            ClaimStoreUnreadable => "claim_store_unreadable",
            /// The claim store answered and no live lease holds the title, so there is
            /// no expiry to report. An *absence* reason: `not
            /// input.facts.request_lease_expires_at` is a decisive "nothing is holding
            /// this", which is why it is not unknown.
            NoLiveLease => "no_live_lease",
            /// The list store could not be read for this pass, so nothing is known
            /// about which lists hold the title. Every list fact is unknown together:
            /// a rule that removes titles no list wants must be held rather than told
            /// nothing lists them.
            ListStoreUnreadable => "list_store_unreadable",
            /// The title is still on a list, or was never on one, so there is no
            /// departure time. An *absence* reason.
            NotLeftEveryList => "not_left_every_list",
            /// No public list has dropped the title, so there is no list name to
            /// report. An *absence* reason; personal list names are never reported.
            NoPublicListLeft => "no_public_list_left",
            /// No list holds the title now, so there is no first or last sighting
            /// and no time on a list to report. An *absence* reason.
            NotOnAList => "not_on_a_list",
            /// No list that holds the title ranks it. An *absence* reason.
            NoListRank => "no_list_rank",
            /// No list has dropped the title, so there is no departure to have been
            /// handled. An *absence* reason.
            NoListLeft => "no_list_left",
            /// The media-request store could not be read for this pass, so where the
            /// title's request came from is unknown.
            RequestStoreUnreadable => "request_store_unreadable",
            /// The title's request did not come from a public list the store still
            /// holds, so there is no list name to report. An *absence* reason;
            /// personal list names are never reported.
            NoPublicRequestList => "no_public_request_list",
            /// The anonymous "anyone watched it" facts need every account's plays,
            /// and at least one enabled connection has no recent complete read of
            /// them: none has run yet, the last one failed, or it is older than the
            /// freshness window.
            AudienceNotRead => "audience_not_read",
            /// A member's watchlist subscription has not synced successfully: it has
            /// never run, its last run failed, or it is switched off, set not to
            /// sync, or has lost the account it reads through. The watchlist facts
            /// need every watchlist read, so they are unknown for every title.
            WatchlistNotSynced => "watchlist_not_synced",
            /// A member's watchlist subscription last synced longer ago than its
            /// freshness window, so what it holds now is not known.
            WatchlistStale => "watchlist_stale",
            /// No member's watchlist holds the title, so there is no time it was
            /// added. An *absence* reason.
            NotOnAWatchlist => "not_on_a_watchlist",
            /// The title's stored metadata could not be read for this pass, so its
            /// genres and ratings are unknown.
            MetadataUnreadable => "metadata_unreadable",
            /// The episode store could not be read for this pass, so the shape of
            /// the show's episode list is unknown.
            EpisodeStoreUnreadable => "episode_store_unreadable",
            /// No regular episode of the show has aired, so there is no latest air
            /// date and no share of aired episodes. An *absence* reason.
            NoAiredEpisode => "no_aired_episode",
            /// No regular episode of the show has an air date after the evaluation
            /// day. An *absence* reason.
            NoScheduledEpisode => "no_scheduled_episode",
            /// The show has no regular episode stored. That is how a show looks
            /// before its episode list has been read from metadata, and nothing
            /// stored says it truly has none, so its episode-list shape is unknown.
            EpisodeListEmpty => "episode_list_empty",
            /// Every enabled media server is Plex, which Scryer cannot read favourites
            /// from, so nobody's favourites are known. An *unknown* reason: a rule
            /// that reads a favourite fact is held, never told nobody favourited.
            FavoritesUnsupported => "favorites_unsupported",
            /// A linked member can only be observed through Plex, which has no
            /// favourites, so whether they favourited the subject is not known.
            FavoriteMemberUnobservable => "favorite_member_unobservable",
            /// The stored favourites could not be read for this pass.
            FavoritesUnreadable => "favorites_unreadable",
            /// `favorited_by_anyone` needs every account's favourites on every
            /// enabled Jellyfin and Emby server, and at least one account has no
            /// recent read of them in full: no sweep has read them yet, the last read
            /// failed or left a favourite Scryer could not place, or it is older than
            /// the freshness window.
            AudienceFavoritesNotRead => "audience_favorites_not_read",
            /// A member's favourites on a Jellyfin or Emby account they linked have
            /// no recent read in full: no sweep has read them yet, the last read
            /// failed or left a favourite Scryer could not place, or it is older than
            /// the freshness window. Only that member's answer is unknown.
            FavoritesMemberNotRead => "favorites_member_not_read",
            /// An enabled Plex server's accounts could have favourited the subject if
            /// Plex had favourites, so `favorited_by_anyone` cannot be false while
            /// one is enabled beside Jellyfin or Emby.
            AudienceFavoritesUnsupported => "audience_favorites_unsupported",
            /// The title's content ratings or awards are not stored: it has not been
            /// hydrated since Scryer began keeping them, or it was rematched and the
            /// new match has not been hydrated yet. Nothing says it has none.
            MetadataNotStored => "metadata_not_stored",
            /// No stored content rating gives a minimum age. An *absence* reason.
            NoAgeRating => "no_age_rating",
            /// The stored content ratings carry no certification. An *absence*
            /// reason.
            NoCertifications => "no_certifications",
            /// No stored content rating gives a US certification. An *absence*
            /// reason.
            NoUsCertification => "no_us_certification",
            /// The US certification is not on Scryer's certification ladder, so it
            /// has no rank. An *absence* reason.
            UnrankableCertification => "unrankable_certification",
            /// The subject is a movie, so it has no seasons or episodes to make
            /// progress through. An *absence* reason.
            NotASeries => "not_a_series",
        }
    }
}

/// The four values `request_lease_state` can take. Part of the authoring
/// contract: a matcher compares against exactly these strings.
pub mod request_lease_state {
    /// No retention claim has ever been written for the title (or every one of
    /// them was released or converted, which withdraws it rather than spends
    /// it).
    pub const NONE: &str = "none";
    /// A lease exists but its clock has not started: the title has not been
    /// imported yet. Dormant is *live* — deleting a title whose lease has not
    /// even arrived is the worst of the failure modes here.
    pub const DORMANT: &str = "dormant";
    /// A lease is running.
    pub const ACTIVE: &str = "active";
    /// Every retention claim on the title has run out.
    pub const EXPIRED: &str = "expired";
}

/// How recently every enabled signal-sync connection must have swept cleanly
/// before watch facts may be reported at all.
///
/// Watch facts are what a "delete what nobody watched" rule deletes on, so the
/// window is a freshness *floor*, not a cache hint: past it, Scryer says it
/// does not know rather than reporting a play count that may be two days out of
/// date. The signal sync job runs every six hours, so 48 hours tolerates seven
/// consecutive missed sweeps before rules stop deciding.
pub const WATCH_SIGNAL_FRESHNESS_HOURS: i64 = 48;

/// Whether a clean sweep finished at `last_success_at` is still inside
/// [`WATCH_SIGNAL_FRESHNESS_HOURS`] at `now`. The one definition the watch
/// gate and the settings surface both answer from.
pub fn watch_signal_sweep_is_fresh(last_success_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    last_success_at >= now - chrono::Duration::hours(WATCH_SIGNAL_FRESHNESS_HOURS)
}

/// Whether media-server watch signals may be reported for this run at all.
///
/// Deliberately whole-instance and all-or-nothing: one stale or never-swept
/// connection poisons the gate for every subject, because a partial watch
/// picture makes "nobody watched this" a lie rather than an approximation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchSignalFreshness {
    /// Every enabled signal-sync connection swept cleanly inside the window.
    Fresh,
    /// Watch facts are unknown, for this stable reason code.
    Unavailable(unknown_reason::UnknownReason),
}

impl Default for WatchSignalFreshness {
    /// An unconfigured context reports the most conservative answer there is:
    /// a caller that forgot to resolve the gate must not get `Fresh`.
    fn default() -> Self {
        Self::Unavailable(unknown_reason::UnknownReason::NoMediaServerConnection)
    }
}

/// Watch-signal state resolved once per evaluation run, shared by every subject
/// in it.
///
/// Both members are run-scoped on purpose. Re-reading the sync states or the
/// participant roster per title would make the job's cost scale with the
/// library, and — worse — would let two subjects in one run disagree about
/// whether the signal picture is fresh.
#[derive(Clone, Debug, Default)]
pub struct LifecycleWatchContext {
    pub freshness: WatchSignalFreshness,
    /// Every Scryer user with a verified linked account on some enabled
    /// signal-sync connection. A requester outside this set is a participant
    /// Scryer cannot observe.
    pub linked_user_ids: HashSet<String>,
    /// Scryer users holding a verified link that no sweep has read yet. They
    /// are left out of `linked_user_ids`, and a requester among them is held
    /// with [`unknown_reason::UnknownReason::RequesterNotYetSwept`].
    pub unswept_user_ids: HashSet<String>,
    /// The enabled signal-sync connections this run observes.
    ///
    /// The gate and the roster are both built from exactly these connections, so
    /// the facts have to be too: a row left behind by a since-disabled
    /// connection would otherwise fold into the watcher set the gate never
    /// waited for, and the two halves of the watch picture would disagree about
    /// which servers count.
    pub enabled_connection_ids: HashSet<String>,
    /// Whether every enabled connection's full audience (every account's
    /// plays, linked or not) was read recently. Only the anonymous facts
    /// answer from it, and only once [`Self::freshness`] has passed too.
    pub audience: WatchSignalFreshness,
    /// The enabled connections that have favourites (Jellyfin and Emby).
    /// Plex has none, so a Plex connection is never in this set.
    pub favorite_connection_ids: HashSet<String>,
    /// The linked users with a link read on one of
    /// [`Self::favorite_connection_ids`]. A linked user outside it can only be
    /// observed through Plex, so whether they favourited anything is unknown.
    pub favorite_user_ids: HashSet<String>,
    /// The Scryer users behind each account a read link reaches on one of
    /// [`Self::favorite_connection_ids`], keyed by connection and the
    /// server's account id. The audience favourites are attributed through
    /// it.
    pub favorite_accounts: HashMap<(String, String), BTreeSet<String>>,
    /// Users in [`Self::favorite_user_ids`] with a linked account whose
    /// favourites have no recent read in full. Their favourites are unknown.
    pub favorite_unread_user_ids: HashSet<String>,
    /// Whether every account on every favourite connection had its
    /// favourites read in full recently. `favorited_by_anyone` is false only
    /// then.
    pub audience_favorites: WatchSignalFreshness,
    /// Whether an enabled Plex connection is part of the picture: its
    /// accounts' favourites cannot be read.
    pub plex_connected: bool,
    /// The Scryer users behind each account a read link reaches, on every
    /// enabled connection, keyed by connection and the server's account id.
    /// Live sessions are attributed through it.
    pub linked_accounts: HashMap<(String, String), BTreeSet<String>>,
    /// How far each linked user is seen playing each series right now, by
    /// title and user. Set only once the watch gate has passed. It counts
    /// toward how far a user has got and when they last watched, never
    /// toward how many episodes they watched.
    pub live_reach: Arc<super::live_reach::LiveReachByTitle>,
}

impl LifecycleWatchContext {
    /// Whether a signal row written by `connection_id` is part of this run's
    /// watch picture.
    fn observes(&self, connection_id: &str) -> bool {
        self.enabled_connection_ids.contains(connection_id)
    }

    /// The gate answer, or `None` when watch facts may be reported.
    pub(crate) fn unavailable_reason(&self) -> Option<unknown_reason::UnknownReason> {
        match self.freshness {
            WatchSignalFreshness::Fresh => None,
            WatchSignalFreshness::Unavailable(reason) => Some(reason),
        }
    }

    /// The anonymous facts' gate: the watch gate first, then the audience
    /// read.
    ///
    /// A watch gate closed only because no linked user's plays have been
    /// read does not close this one: the audience read is every account's,
    /// linked or not, so "anyone watched it" stands without a linked user.
    pub(crate) fn audience_unavailable_reason(&self) -> Option<unknown_reason::UnknownReason> {
        let watch_gate = match self.unavailable_reason() {
            Some(
                unknown_reason::UnknownReason::NoLinkedParticipants
                | unknown_reason::UnknownReason::ParticipantsNotYetSwept,
            ) => None,
            other => other,
        };
        watch_gate.or(match self.audience {
            WatchSignalFreshness::Fresh => None,
            WatchSignalFreshness::Unavailable(reason) => Some(reason),
        })
    }
}

/// The watch signals for one title, resolved by the caller in batch.
#[derive(Clone, Copy, Debug)]
pub struct LifecycleTitleWatch<'a> {
    pub context: &'a LifecycleWatchContext,
    /// This title's movie-level signals. `None` means the store held no rows
    /// for it, which — once the gate has passed — is a confirmed "nobody
    /// watched it", not a gap.
    pub signals: Option<&'a [UserMediaSignal]>,
    /// Every account's plays of this title (movie and episode rows), linked
    /// or not. `None` is "no plays recorded" once the audience gate passes.
    pub audience: Option<&'a [AudiencePlay]>,
}

/// One title's plays grouped by the episode they belong to, built once per
/// title so that none of its seasons or episodes scans every play of the show
/// for its own.
///
/// Only plays on connections the run observes are kept, in the order the
/// stores returned them; a play with no episode is not in it.
#[derive(Debug, Default)]
pub(crate) struct LifecycleEpisodeWatchIndex<'a> {
    signals: HashMap<&'a str, Vec<UserMediaSignal>>,
    audience: HashMap<&'a str, Vec<&'a AudiencePlay>>,
}

impl<'a> LifecycleEpisodeWatchIndex<'a> {
    pub(crate) fn new(watch: LifecycleTitleWatch<'a>) -> Self {
        let mut index = Self::default();
        for signal in watch
            .signals
            .unwrap_or_default()
            .iter()
            .filter(|signal| watch.context.observes(&signal.connection_id))
        {
            if let Some(episode_id) = signal.scryer_episode_id.as_deref() {
                index
                    .signals
                    .entry(episode_id)
                    .or_default()
                    .push(signal.clone());
            }
        }
        for play in watch
            .audience
            .unwrap_or_default()
            .iter()
            .filter(|play| watch.context.observes(&play.connection_id))
        {
            if let Some(episode_id) = play.scryer_episode_id.as_deref() {
                index.audience.entry(episode_id).or_default().push(play);
            }
        }
        index
    }

    fn signals(&self, episode_id: &str) -> &[UserMediaSignal] {
        self.signals.get(episode_id).map_or(&[], Vec::as_slice)
    }

    fn audience(&self, episode_id: &str) -> &[&'a AudiencePlay] {
        self.audience.get(episode_id).map_or(&[], Vec::as_slice)
    }
}

/// Everything the builder needs about one library, resolved once per run.
#[derive(Clone, Debug)]
pub struct LifecycleLibraryRef {
    pub id: String,
    pub name: String,
}

/// The people signals for one title, resolved by the caller in batch.
///
/// Both fields are prefetched once per evaluation run, exactly like the media
/// files: resolving them per title would make the job's cost scale with the
/// library.
#[derive(Clone, Copy, Debug)]
pub struct LifecycleTitlePeople<'a> {
    /// Every user linked to this title through a media request — the original
    /// submitter plus any additional requesters — deduped, in a stable order.
    /// `None` means no media request created this title, which is a confirmed
    /// answer and becomes `requested = false`, not an unknown.
    pub requester_user_ids: Option<&'a [String]>,
    /// When the oldest of those requests was made. Read by the same batched
    /// load as `requester_user_ids`, so it is `Some` exactly when they are.
    pub requested_at: Option<DateTime<Utc>>,
    /// Username by user id for every user that existed when the run started.
    /// A missing id is a user that no longer exists, not a lookup that failed.
    pub usernames: &'a HashMap<String, String>,
}

impl<'a> LifecycleTitlePeople<'a> {
    /// The people context for one title from the batched requester load.
    pub fn from_requesters(
        requesters: Option<&'a crate::types::TitleRequesters>,
        usernames: &'a HashMap<String, String>,
    ) -> Self {
        Self {
            requester_user_ids: requesters.map(|requesters| requesters.user_ids.as_slice()),
            requested_at: requesters.map(|requesters| requesters.first_requested_at),
            usernames,
        }
    }
}

/// The lifecycle claims on one title, resolved by the caller in batch.
///
/// `claims` is the union of the title's live claims (every kind) and its
/// expired retention claims: the lease facts have to tell "this lease ran out"
/// apart from "this title never had one", and only the expired rows carry that
/// difference. Released and converted claims are not in it — they were
/// withdrawn rather than spent.
///
/// `store_readable` is the gate, and it is run-scoped for the same reason the
/// watch gate is: a claim store that could not be read makes every claim fact
/// unknown rather than empty, and two subjects in one chunk must not disagree
/// about whether Scryer can see claims at all.
#[derive(Clone, Copy, Debug)]
pub struct LifecycleTitleClaims<'a> {
    /// This title's claims. `None` with a readable store is a confirmed "no
    /// claims", not a gap.
    pub claims: Option<&'a [LifecycleClaim]>,
    pub store_readable: bool,
}

impl Default for LifecycleTitleClaims<'_> {
    /// An unconfigured context reports the most conservative answer there is:
    /// a caller that forgot to resolve claims must not get "no claims".
    fn default() -> Self {
        Self {
            claims: None,
            store_readable: false,
        }
    }
}

impl LifecycleTitleClaims<'_> {
    /// The claims context for a readable store that holds nothing for this
    /// title.
    pub fn none() -> Self {
        Self {
            claims: None,
            store_readable: true,
        }
    }
}

/// Build the title-scoped input document for one title.
///
/// `files` must be this title's files only; callers batch-load for the whole
/// selection and group by `title_id` rather than querying per title. The same
/// holds for [`LifecycleTitlePeople`] and [`LifecycleTitleClaims`].
#[expect(
    clippy::too_many_arguments,
    reason = "fact-source bundles stay explicit at the shared builder boundary"
)]
pub fn build_title_input(
    evaluation_time: DateTime<Utc>,
    title: &Title,
    library: &LifecycleLibraryRef,
    files: &[TitleMediaFile],
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
    claims: LifecycleTitleClaims<'_>,
    series_movies: &[LifecycleSeriesMovieDoc],
) -> LifecycleInput {
    LifecycleInput {
        schema_version: LIFECYCLE_INPUT_SCHEMA_VERSION,
        evaluation_time,
        subject: LifecycleSubjectDoc {
            subject_id: title.id.clone(),
            collection_id: None,
            kind: LifecycleSubjectKind::Title,
            title_id: title.id.clone(),
            season_number: None,
            episode_id: None,
            facet: title.facet.as_str().to_string(),
            name: title.name.clone(),
            year: title.year,
        },
        library: LifecycleLibraryDoc {
            id: library.id.clone(),
            name: library.name.clone(),
        },
        // The evaluation that knows the title's quality profiles names the
        // one it is for; until then it is the main profile the title names.
        quality_profile: LifecycleQualityProfileDoc::main(title_quality_profile_id(title), None),
        facts: build_facts(
            evaluation_time,
            title,
            files,
            people,
            watch,
            claims,
            series_movies,
        ),
        season: None,
        episode: None,
    }
}

fn build_facts(
    evaluation_time: DateTime<Utc>,
    title: &Title,
    files: &[TitleMediaFile],
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
    claims: LifecycleTitleClaims<'_>,
    series_movies: &[LifecycleSeriesMovieDoc],
) -> LifecycleFactsDoc {
    let file_docs: Vec<LifecycleFileDoc> = files.iter().map(file_doc).collect();
    let total_size: i64 = files.iter().map(|file| file.size_bytes).sum();
    let (added_by_user_id, added_by_username) =
        added_by_observations(title.created_by.as_deref(), people.usernames);
    let (requested, requested_by_user_ids, requested_by_usernames) =
        requested_observations(people.requester_user_ids, people.usernames);
    let watched = watch_observations(
        &title.facet,
        people.requester_user_ids,
        people.usernames,
        watch,
    );
    let claim_facts = claim_observations(evaluation_time, claims);
    // A show's progress needs its episodes, which the subject builder lays
    // over this; a movie has none to make progress through.
    let progress = if !crate::facet_definition(&title.facet).has_episodes {
        WatchProgressObservations::all_absent(unknown_reason::UnknownReason::NotASeries)
    } else {
        WatchProgressObservations::all_unknown(
            unknown_reason::UnknownReason::ShowWatchRollupUnavailable,
        )
    };

    LifecycleFactsDoc {
        monitored: Observation::known(title.monitored),
        tags: Observation::known(title.tags.clone()),
        quality_profile_id: quality_profile_observation(title),
        added_at: Observation::known(title.created_at.to_rfc3339()),
        added_by_user_id,
        added_by_username,
        requested,
        requested_by_user_ids,
        requested_by_usernames,
        requested_at: requested_at_observation(people),
        first_imported_at: first_imported_observation(files),
        // Scryer records no distinct upgrade event. Approximating it with the
        // newest file timestamp would make "upgraded" and "imported" the same
        // fact, so rules asking about upgrades are held instead.
        last_upgraded_at: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        // An empty file set is a confirmed answer, not a missing one.
        has_file: Observation::known(!files.is_empty()),
        file_count: Observation::known(files.len() as i64),
        total_file_size_bytes: Observation::known(total_size),
        files: Observation::known(file_docs),
        episode_count: episode_count_observation(&title.facet),
        episode_file_count: episode_count_observation(&title.facet),
        monitored_episode_count: episode_count_observation(&title.facet),
        policy_skipped_episode_count: episode_count_observation(&title.facet),
        episode_position_by_air_date: Observation::unknown(
            unknown_reason::UnknownReason::RetentionRankUnavailable.code(),
        ),
        season_position_by_air_date: Observation::unknown(
            unknown_reason::UnknownReason::RetentionRankUnavailable.code(),
        ),
        active_downloads: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        watched_by_user_ids: watched.watched_by_user_ids,
        watched_by_usernames: watched.watched_by_usernames,
        watched_by_users: watched.watched_by_users,
        last_watched_at: watched.last_watched_at,
        watched_by_any_requester: watched.watched_by_any_requester,
        watched_by_all_requesters: watched.watched_by_all_requesters,
        watched_by_anyone: watched.watched_by_anyone,
        last_watched_by_anyone_at: watched.last_watched_by_anyone_at,
        request_lease_state: claim_facts.request_lease_state,
        request_lease_expires_at: claim_facts.request_lease_expires_at,
        active_retention_claims: claim_facts.active_retention_claims,
        // List membership is loaded per batch and applied by the caller;
        // a caller that did not load it leaves these unknown.
        lists_added_by_list: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_on_enabled_list: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_names: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        lists_left_all: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        lists_left_at: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        lists_last_list_name: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_enabled_ids: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_public_count: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_personal_count: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_first_seen_at: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_last_seen_at: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_days_on_list: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_best_rank: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_on_leave: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        lists_left_handled: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        lists_membership_states: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        request_origin: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        request_list_name: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        series_movies: series_movies_observation(&title.facet, series_movies),
        // The roots the files are on, with their capacity, are applied by the
        // caller from one pass-wide root and capacity read. A caller that did
        // not apply them leaves them unknown, never a made-up figure.
        storage_roots: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        runtime_minutes: optional_known(title.runtime_minutes.map(i64::from)),
        original_language: optional_text(title.language.as_deref()),
        series_status: if !crate::facet_definition(&title.facet).has_episodes {
            Observation::absent()
        } else {
            optional_text(title.content_status.as_deref())
        },
        first_aired: if !crate::facet_definition(&title.facet).has_episodes {
            Observation::absent()
        } else {
            optional_text(title.first_aired.as_deref())
        },
        network: optional_text(title.network.as_deref()),
        studio: optional_text(title.studio.as_deref()),
        country: optional_text(title.country.as_deref()),
        popularity: optional_known(title.popularity.filter(|value| value.is_finite())),
        release_date: release_date_observation(title),
        theatrical_release_date: Observation::unknown(
            unknown_reason::UnknownReason::FactRetired.code(),
        ),
        digital_release_date: Observation::unknown(
            unknown_reason::UnknownReason::FactRetired.code(),
        ),
        physical_release_date: Observation::unknown(
            unknown_reason::UnknownReason::FactRetired.code(),
        ),
        days_since_added: days_since(evaluation_time, title.created_at),
        max_video_height: max_video_height_observation(files),
        season_count: episode_shape_default(&title.facet),
        aired_episode_count: episode_shape_default(&title.facet),
        unaired_episode_count: episode_shape_default(&title.facet),
        missing_episode_count: episode_shape_default(&title.facet),
        aired_episode_file_percent: episode_shape_default(&title.facet),
        latest_season_number: episode_shape_default(&title.facet),
        latest_aired_episode_date: episode_shape_default(&title.facet),
        next_episode_air_date: episode_shape_default(&title.facet),
        // Tag, rating and watchlist facts are loaded per batch, only for a
        // rule that reads them, and applied by the caller; a caller that did
        // not load them leaves them unknown.
        genres: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        rating: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        ratings: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        age_rating: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        certifications: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        certification_label: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        certification_rank: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        award_count: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        awards: Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
        play_count_total: if !crate::facet_definition(&title.facet).has_episodes {
            play_count_total_observation(watch, |play| {
                play.kind == scryer_domain::MediaServerSignalKind::Movie
            })
        } else {
            Observation::unknown(unknown_reason::UnknownReason::ShowWatchRollupUnavailable.code())
        },
        watchlisted_by_user_ids: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        watchlisted_by_usernames: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        watchlisted_by_anyone: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        watchlisted_by_any_requester: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        watchlist_added_at: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        watchlist_origins: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        favorited_by_user_ids: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        favorited_by_usernames: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        favorited_by_anyone: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        favorited_by_any_requester: Observation::unknown(
            unknown_reason::UnknownReason::NotYetCollected.code(),
        ),
        season_progress: progress.season_progress,
        requester_furthest_season_number: progress.requester_furthest_season_number,
        requester_furthest_episode_number: progress.requester_furthest_episode_number,
        requester_furthest_season_progress_percent: progress
            .requester_furthest_season_progress_percent,
        requester_last_watched_season_number: progress.requester_last_watched_season_number,
        requester_last_watched_episode_number: progress.requester_last_watched_episode_number,
        watch_progress_by_user: progress.watch_progress_by_user,
    }
}

/// Absent for a movie, which has no episodes. A show's shape is read per
/// batch, only for a rule that reads it, and laid over this by the caller.
fn episode_shape_default<T: serde::Serialize>(facet: &MediaFacet) -> Observation<T> {
    if crate::facet_definition(facet).has_episodes {
        Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code())
    } else {
        Observation::absent()
    }
}

/// A stored value, or a confirmed absence when the provider gave none.
fn optional_known<T: serde::Serialize>(value: Option<T>) -> Observation<T> {
    value.map_or_else(Observation::absent, Observation::known)
}

/// Stored text, trimmed; blank is the same as none.
fn optional_text(value: Option<&str>) -> Observation<String> {
    optional_known(
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
    )
}

/// Whole days from `since` to the evaluation clock, never negative.
pub(crate) fn days_since(evaluation_time: DateTime<Utc>, since: DateTime<Utc>) -> Observation<i64> {
    Observation::known((evaluation_time - since).num_days().max(0))
}

/// The tallest video among the files. Unknown while any file has no
/// completed scan, whether it is waiting, failed or needs review: the height
/// of that file is not known, so neither is the largest.
fn max_video_height_observation(files: &[TitleMediaFile]) -> Observation<i64> {
    if files
        .iter()
        .any(|file| file.scan_status != crate::MediaFileScanStatus::Scanned)
    {
        return Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code());
    }
    optional_known(
        files
            .iter()
            .filter_map(|file| file.video_height)
            .map(i64::from)
            .max(),
    )
}

/// A movie's release date: the earliest release date Scryer knows for it, of
/// any kind and from any market, including the TMDB primary date the title
/// row carries. Absent for a show and for a movie whose fetched dates hold
/// none; unknown for a movie with no date on the row whose release dates were
/// never fetched.
fn release_date_observation(title: &Title) -> Observation<String> {
    if !crate::facet_definition(&title.facet).has_release_windows {
        return Observation::absent();
    }
    let fetched = title
        .movie_release_dates
        .as_ref()
        .filter(|dates| dates.fetched);
    let fetched_dates = fetched.into_iter().flat_map(|dates| {
        [
            &dates.theatrical_dates,
            &dates.digital_dates,
            &dates.physical_dates,
            &dates.any_market_theatrical_dates,
            &dates.any_market_digital_dates,
            &dates.any_market_physical_dates,
        ]
        .into_iter()
        .flatten()
    });
    let earliest = fetched_dates
        .map(String::as_str)
        .chain(title.digital_release_date.as_deref())
        .filter_map(|date| {
            let day = date.trim().get(..10)?;
            chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()
        })
        .min();
    match earliest {
        Some(day) => Observation::known(day.format("%Y-%m-%d").to_string()),
        None if fetched.is_some() => Observation::absent(),
        None => Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code()),
    }
}

/// Plays of the subject by every account, summed, behind the audience gate.
/// No play is a known zero, not an absence.
fn play_count_total_observation(
    watch: LifecycleTitleWatch<'_>,
    in_scope: impl Fn(&AudiencePlay) -> bool,
) -> Observation<i64> {
    if let Some(reason) = watch.context.audience_unavailable_reason() {
        return Observation::unknown(reason.code());
    }
    Observation::known(
        watch
            .audience
            .unwrap_or_default()
            .iter()
            .filter(|play| watch.context.observes(&play.connection_id))
            .filter(|play| in_scope(play))
            .map(|play| play.play_count.max(0))
            .sum(),
    )
}

/// The three lifecycle-claim facts for one subject.
struct ClaimObservations {
    request_lease_state: Observation<String>,
    request_lease_expires_at: Observation<String>,
    active_retention_claims: Observation<i64>,
}

impl ClaimObservations {
    /// Every claim fact unknown for one reason. Used when the store could not
    /// be read at all: reporting "no claims" there is how a rule deletes a
    /// title a lease was holding.
    fn all_unknown(reason: unknown_reason::UnknownReason) -> Self {
        Self {
            request_lease_state: Observation::unknown(reason.code()),
            request_lease_expires_at: Observation::unknown(reason.code()),
            active_retention_claims: Observation::unknown(reason.code()),
        }
    }
}

/// Whether a claim's lease is still running at `evaluation_time`.
///
/// Expiry is derived here as well as swept by the scheduled pass, and that is
/// deliberate: the sweep runs every eight hours, so between two sweeps an
/// `active` row can already be past its window. Reading the row's state alone
/// would make the lease facts disagree with the clock for up to a whole cycle.
pub(crate) fn claim_is_live_at(claim: &LifecycleClaim, evaluation_time: DateTime<Utc>) -> bool {
    match claim.state {
        LifecycleClaimState::Dormant => true,
        LifecycleClaimState::Active => claim
            .expires_at
            .is_none_or(|expires_at| expires_at > evaluation_time),
        LifecycleClaimState::Expired
        | LifecycleClaimState::Released
        | LifecycleClaimState::Converted => false,
    }
}

/// The lease facts (spec 0003 FR-043).
///
/// `active` beats `dormant` when a title carries both: a running lease is the
/// stronger statement, and the aggregate exists so a rule can ask "is a lease
/// still running", not "how many".
fn claim_observations(
    evaluation_time: DateTime<Utc>,
    claims: LifecycleTitleClaims<'_>,
) -> ClaimObservations {
    if !claims.store_readable {
        return ClaimObservations::all_unknown(unknown_reason::UnknownReason::ClaimStoreUnreadable);
    }

    let retention = claims.claims.unwrap_or_default();
    let live_retention: Vec<&LifecycleClaim> = retention
        .iter()
        .filter(|claim| claim_is_live_at(claim, evaluation_time))
        .collect();

    let state = if live_retention
        .iter()
        .any(|claim| claim.state == LifecycleClaimState::Active)
    {
        request_lease_state::ACTIVE
    } else if !live_retention.is_empty() {
        // Everything live that is not active is dormant, by construction.
        request_lease_state::DORMANT
    } else if retention.is_empty() {
        request_lease_state::NONE
    } else {
        // Retention claims exist, none of them still holds: released and
        // converted rows never reach this builder, so what is left ran out.
        request_lease_state::EXPIRED
    };

    let expires_at = live_retention
        .iter()
        .filter_map(|claim| claim.expires_at)
        .max()
        .map_or_else(
            || Observation::absent_because(unknown_reason::UnknownReason::NoLiveLease.code()),
            |latest| Observation::known(latest.to_rfc3339()),
        );

    ClaimObservations {
        request_lease_state: Observation::known(state.to_string()),
        request_lease_expires_at: expires_at,
        active_retention_claims: Observation::known(live_retention.len() as i64),
    }
}

/// The show's series movies, or a confirmed absence for a movie subject.
///
/// A movie has no series movies the way a movie has no episodes: the question
/// does not apply, the source answered, and the rule sees a missing key rather
/// than being held. A show with no linked movies is a known-empty list, so
/// `count(input.facts.series_movies) == 0` is a decisive answer instead of
/// something the engine holds on.
fn series_movies_observation(
    facet: &MediaFacet,
    series_movies: &[LifecycleSeriesMovieDoc],
) -> Observation<Vec<LifecycleSeriesMovieDoc>> {
    if crate::facet_definition(facet).has_episodes {
        Observation::known(series_movies.to_vec())
    } else {
        Observation::absent()
    }
}

/// Known when the title names its own quality profile; absent when it
/// inherits one, which is a confirmed "no profile assigned" rather than a
/// lookup Scryer failed to perform.
pub(super) fn quality_profile_observation(title: &Title) -> Observation<String> {
    title_quality_profile_id(title).map_or_else(Observation::absent, Observation::known)
}

/// The quality profile a title names for itself, if any. Inheriting is no
/// profile id.
pub(crate) fn title_quality_profile_id(title: &Title) -> Option<String> {
    title
        .options
        .quality_profile_id
        .as_deref()
        .map(str::trim)
        .filter(|profile_id| {
            !profile_id.is_empty() && *profile_id != crate::QUALITY_PROFILE_INHERIT_VALUE
        })
        .map(str::to_string)
}

/// Who added the title, as an id and as a name.
///
/// No `created_by` is a confirmed answer, not a gap: the title arrived from a
/// scan or from discovery rather than through the add flow, so both facts are
/// absent and carry [`unknown_reason::UnknownReason::TitleAddedBySystem`]. An id that no
/// longer resolves is the opposite case — the id is still known, but the name
/// is genuinely unavailable, so the name is unknown rather than falling back
/// to the raw id, which a rule comparing usernames would read as a real name.
fn added_by_observations(
    created_by: Option<&str>,
    usernames: &HashMap<String, String>,
) -> (Observation<String>, Observation<String>) {
    let Some(user_id) = created_by.map(str::trim).filter(|id| !id.is_empty()) else {
        return (
            Observation::absent_because(unknown_reason::UnknownReason::TitleAddedBySystem.code()),
            Observation::absent_because(unknown_reason::UnknownReason::TitleAddedBySystem.code()),
        );
    };

    let username = usernames.get(user_id).map_or_else(
        || Observation::unknown(unknown_reason::UnknownReason::UserNotFound.code()),
        |username| Observation::known(username.clone()),
    );
    (Observation::known(user_id.to_string()), username)
}

/// Whether a media request created this title, and who asked for it.
///
/// `requested` is never absent: "no media request is linked to this title" is
/// something Scryer looked up and confirmed, so it is a known `false`, and the
/// two lists are then known-empty rather than absent.
///
/// Username resolution is deliberately all-or-nothing: if any requester id
/// fails to resolve, `requested_by_usernames` is unknown instead of a shorter
/// list. A partial list is worse than no list, because the rule cannot tell it
/// apart from a complete one — `not "alice" in input.facts.requested_by_usernames`
/// would silently pass on a run where alice's user row is the one that is
/// missing. Unknown instead means the engine holds the subject. The ids stay
/// known in that case, so a rule that wants to proceed can match on those.
fn requested_observations(
    requester_user_ids: Option<&[String]>,
    usernames: &HashMap<String, String>,
) -> (
    Observation<bool>,
    Observation<Vec<String>>,
    Observation<Vec<String>>,
) {
    let Some(user_ids) = requester_user_ids else {
        return (
            Observation::known(false),
            Observation::known(Vec::new()),
            Observation::known(Vec::new()),
        );
    };

    let resolved: Option<Vec<String>> = user_ids
        .iter()
        .map(|user_id| usernames.get(user_id).cloned())
        .collect();

    (
        Observation::known(true),
        Observation::known(user_ids.to_vec()),
        resolved.map_or_else(
            || Observation::unknown(unknown_reason::UnknownReason::UserNotFound.code()),
            Observation::known,
        ),
    )
}

/// When the title was first requested. Absent for a title no request
/// created, like the requester rollups; unknown for a caller that supplied
/// the requesters without the time, rather than a made-up one.
fn requested_at_observation(people: LifecycleTitlePeople<'_>) -> Observation<String> {
    match (people.requester_user_ids, people.requested_at) {
        (None, _) => {
            Observation::absent_because(unknown_reason::UnknownReason::TitleNotRequested.code())
        }
        (Some(_), Some(at)) => Observation::known(at.to_rfc3339()),
        (Some(_), None) => {
            Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code())
        }
    }
}

/// One watcher's plays of a subject, folded across their rows.
#[derive(Clone, Debug, Default)]
struct WatcherPlays {
    latest: Option<DateTime<Utc>>,
    /// A played row with no time: the latest of the rest is then not known.
    untimed: bool,
    play_count: i64,
}

impl WatcherPlays {
    fn add(&mut self, signal: &UserMediaSignal) {
        match signal.last_played_at {
            Some(at) => self.latest = self.latest.max(Some(at)),
            None => self.untimed = true,
        }
        self.play_count = self.play_count.saturating_add(signal.play_count.max(0));
    }
}

/// The attributed Scryer user of a played row, the way the watcher set reads
/// it.
fn signal_user_id(signal: &UserMediaSignal) -> Option<&str> {
    signal
        .scryer_user_id
        .as_deref()
        .map(str::trim)
        .filter(|user_id| !user_id.is_empty())
}

/// `watched_by_usernames` and `watched_by_users` for a known watcher set.
///
/// All-or-nothing like `requested_by_usernames`: one watcher whose user row
/// is gone makes both unknown, because a shorter list reads as complete.
fn watcher_observations<'a>(
    watchers: impl Iterator<Item = &'a str>,
    plays: &BTreeMap<String, WatcherPlays>,
    usernames: &HashMap<String, String>,
) -> (
    Observation<Vec<String>>,
    Observation<Vec<LifecycleWatcherDoc>>,
) {
    let mut names = Vec::new();
    let mut users = Vec::new();
    for user_id in watchers {
        let Some(username) = usernames.get(user_id) else {
            return (
                Observation::unknown(unknown_reason::UnknownReason::UserNotFound.code()),
                Observation::unknown(unknown_reason::UnknownReason::UserNotFound.code()),
            );
        };
        let played = plays.get(user_id).cloned().unwrap_or_default();
        names.push(username.clone());
        users.push(LifecycleWatcherDoc {
            user_id: user_id.to_string(),
            username: username.clone(),
            last_played_at: (!played.untimed)
                .then_some(played.latest)
                .flatten()
                .map(|at| at.to_rfc3339()),
            play_count: played.play_count,
        });
    }
    (Observation::known(names), Observation::known(users))
}

/// The watch facts for one subject.
struct WatchObservations {
    watched_by_user_ids: Observation<Vec<String>>,
    watched_by_usernames: Observation<Vec<String>>,
    watched_by_users: Observation<Vec<LifecycleWatcherDoc>>,
    last_watched_at: Observation<String>,
    watched_by_any_requester: Observation<bool>,
    watched_by_all_requesters: Observation<bool>,
    watched_by_anyone: Observation<bool>,
    last_watched_by_anyone_at: Observation<String>,
}

impl WatchObservations {
    /// Every watch fact unknown for one reason. Used wherever Scryer has no
    /// watch picture at all for the subject, rather than an empty one.
    fn all_unknown(reason: unknown_reason::UnknownReason) -> Self {
        Self {
            watched_by_user_ids: Observation::unknown(reason.code()),
            watched_by_usernames: Observation::unknown(reason.code()),
            watched_by_users: Observation::unknown(reason.code()),
            last_watched_at: Observation::unknown(reason.code()),
            watched_by_any_requester: Observation::unknown(reason.code()),
            watched_by_all_requesters: Observation::unknown(reason.code()),
            watched_by_anyone: Observation::unknown(reason.code()),
            last_watched_by_anyone_at: Observation::unknown(reason.code()),
        }
    }

    /// Replace the anonymous pair, keeping the rest.
    fn with_audience(mut self, (anyone, last): (Observation<bool>, Observation<String>)) -> Self {
        self.watched_by_anyone = anyone;
        self.last_watched_by_anyone_at = last;
        self
    }
}

/// `watched_by_anyone` and `last_watched_by_anyone_at` over a set of plays.
///
/// `linked` and `audience` are the subject's plays from the two stores,
/// already narrowed to the subject and to observed connections. Both count:
/// a linked user's play is a play by someone. A play with no time keeps
/// `last_watched_by_anyone_at` unknown for the same reason as
/// `last_watched_at`: the newest time among the rest may be older than it.
fn anyone_observations<'a>(
    linked: impl Iterator<Item = &'a UserMediaSignal>,
    audience: impl Iterator<Item = &'a AudiencePlay>,
    untimed_reason: unknown_reason::UnknownReason,
) -> (Observation<bool>, Observation<String>) {
    let times: Vec<Option<DateTime<Utc>>> = linked
        .filter(|signal| signal.played)
        .map(|signal| signal.last_played_at)
        .chain(audience.map(|play| play.last_played_at))
        .collect();
    let last = if times.iter().any(Option::is_none) {
        Observation::unknown(untimed_reason.code())
    } else {
        times.iter().flatten().max().map_or_else(
            || Observation::absent_because(unknown_reason::UnknownReason::NeverWatched.code()),
            |latest| Observation::known(latest.to_rfc3339()),
        )
    };
    (Observation::known(!times.is_empty()), last)
}

/// The anonymous pair for a movie subject.
fn movie_anyone_observations(
    watch: LifecycleTitleWatch<'_>,
) -> (Observation<bool>, Observation<String>) {
    if let Some(reason) = watch.context.audience_unavailable_reason() {
        return (
            Observation::unknown(reason.code()),
            Observation::unknown(reason.code()),
        );
    }
    anyone_observations(
        watch
            .signals
            .unwrap_or_default()
            .iter()
            .filter(|signal| watch.context.observes(&signal.connection_id))
            .filter(|signal| signal.kind == scryer_domain::MediaServerSignalKind::Movie),
        watch
            .audience
            .unwrap_or_default()
            .iter()
            .filter(|play| watch.context.observes(&play.connection_id))
            .filter(|play| play.kind == scryer_domain::MediaServerSignalKind::Movie),
        unknown_reason::UnknownReason::PlayTimeMissing,
    )
}

/// The anonymous pair for an episode, season, or show subject: any play of
/// any of `episode_ids`.
fn scoped_anyone_observations(
    watch: LifecycleTitleWatch<'_>,
    by_episode: &LifecycleEpisodeWatchIndex<'_>,
    episode_ids: &HashSet<&str>,
) -> (Observation<bool>, Observation<String>) {
    if let Some(reason) = watch.context.audience_unavailable_reason() {
        return (
            Observation::unknown(reason.code()),
            Observation::unknown(reason.code()),
        );
    }
    anyone_observations(
        episode_ids.iter().flat_map(|id| by_episode.signals(id)),
        episode_ids
            .iter()
            .flat_map(|id| by_episode.audience(id).iter().copied()),
        unknown_reason::UnknownReason::EpisodePlayTimeMissing,
    )
}

/// Plays of any of `episode_ids` by every account, summed, behind the
/// audience gate. No play is a known zero, not an absence.
fn scoped_play_count_total_observation(
    watch: LifecycleTitleWatch<'_>,
    by_episode: &LifecycleEpisodeWatchIndex<'_>,
    episode_ids: &HashSet<&str>,
) -> Observation<i64> {
    if let Some(reason) = watch.context.audience_unavailable_reason() {
        return Observation::unknown(reason.code());
    }
    Observation::known(
        episode_ids
            .iter()
            .flat_map(|id| by_episode.audience(id))
            .map(|play| play.play_count.max(0))
            .sum(),
    )
}

/// Who watched the subject, when it was last watched, and whether its
/// requesters have.
///
/// Three gates run before any signal is read, in this order, because each one
/// makes the next question meaningless rather than merely harder:
///
/// 1. **Facet.** Signals exist per movie and per episode; there is no
///    show-level rollup in this MVP, so a series or anime title has no watch
///    answer at all.
/// 2. **Freshness.** Resolved once per run by the caller. A missing, never-swept,
///    or stale connection means the watch picture is incomplete, and an
///    incomplete picture reported as complete is what turns "nobody watched
///    this" into a deletion of something somebody did watch.
/// 3. **Attribution.** A played row with no Scryer user id is a watcher Scryer
///    cannot name, so the watcher set — and anything computed from it — fails
///    closed rather than quietly omitting them.
///
/// Past those, an empty signal set is an *answer*: a known-empty watcher list
/// and an absent `last_watched_at`, so `not input.facts.last_watched_at` is a
/// decisive "never watched" rather than something the engine holds on.
fn watch_observations(
    facet: &MediaFacet,
    requester_user_ids: Option<&[String]>,
    usernames: &HashMap<String, String>,
    watch: LifecycleTitleWatch<'_>,
) -> WatchObservations {
    if crate::facet_definition(facet).has_episodes {
        return WatchObservations::all_unknown(
            unknown_reason::UnknownReason::ShowWatchRollupUnavailable,
        );
    }
    if let Some(reason) = watch.context.unavailable_reason() {
        // The anonymous pair has its own gate: the audience read is every
        // account's, so it can stand while the per-user facts cannot.
        return WatchObservations::all_unknown(reason)
            .with_audience(movie_anyone_observations(watch));
    }

    // Before anything is read off a row: only the connections this run actually
    // observes count. A disabled connection is dropped from the roster and from
    // the freshness gate, so its leftover rows are not evidence of anything
    // this run swept.
    let played: Vec<&UserMediaSignal> = watch
        .signals
        .unwrap_or_default()
        .iter()
        .filter(|signal| watch.context.observes(&signal.connection_id))
        .filter(|signal| signal.played)
        .collect();

    let mut watchers: BTreeSet<&str> = BTreeSet::new();
    let mut plays: BTreeMap<String, WatcherPlays> = BTreeMap::new();
    let mut unattributed = false;
    for signal in &played {
        match signal_user_id(signal) {
            Some(user_id) => {
                watchers.insert(user_id);
                plays.entry(user_id.to_string()).or_default().add(signal);
            }
            None => unattributed = true,
        }
    }

    let (watched_by_user_ids, watched_by_usernames, watched_by_users) = if unattributed {
        (
            Observation::unknown(unknown_reason::UnknownReason::SignalIdentityMissing.code()),
            Observation::unknown(unknown_reason::UnknownReason::SignalIdentityMissing.code()),
            Observation::unknown(unknown_reason::UnknownReason::SignalIdentityMissing.code()),
        )
    } else {
        let (names, users) = watcher_observations(watchers.iter().copied(), &plays, usernames);
        (
            Observation::known(watchers.iter().map(|id| (*id).to_string()).collect()),
            names,
            users,
        )
    };

    // A play with no time is still a play: "never watched" would let a
    // `not last_watched_at` rule act on a title someone has seen, and the
    // newest time among the rest may be older than the untimed one.
    let last_watched_at = if played.iter().any(|signal| signal.last_played_at.is_none()) {
        Observation::unknown(unknown_reason::UnknownReason::PlayTimeMissing.code())
    } else {
        played
            .iter()
            .filter_map(|signal| signal.last_played_at)
            .max()
            .map_or_else(
                || Observation::absent_because(unknown_reason::UnknownReason::NeverWatched.code()),
                |latest| Observation::known(latest.to_rfc3339()),
            )
    };

    let (watched_by_any_requester, watched_by_all_requesters) =
        requester_watch_observations(requester_user_ids, &watchers, unattributed, watch.context);
    let (watched_by_anyone, last_watched_by_anyone_at) = movie_anyone_observations(watch);

    WatchObservations {
        watched_by_user_ids,
        watched_by_usernames,
        watched_by_users,
        last_watched_at,
        watched_by_any_requester,
        watched_by_all_requesters,
        watched_by_anyone,
        last_watched_by_anyone_at,
    }
}

/// The two requester rollups.
///
/// A subject nobody requested makes both facts *absent* rather than false: with
/// an empty requester set, "all of them watched it" is vacuously true and "any
/// of them watched it" is vacuously false, and a rule that deletes on either
/// would then fire on every unrequested title in the library. Absence says the
/// question does not apply, which a rule can test for with `not`.
///
/// A requester with no verified link on any enabled signal-sync connection is
/// an unknown participant: Scryer never sees their plays, so it cannot honestly
/// answer either rollup and both are held.
fn requester_watch_observations(
    requester_user_ids: Option<&[String]>,
    watchers: &BTreeSet<&str>,
    unattributed: bool,
    context: &LifecycleWatchContext,
) -> (Observation<bool>, Observation<bool>) {
    if requester_user_ids.unwrap_or_default().is_empty() {
        return (
            Observation::absent_because(unknown_reason::UnknownReason::TitleNotRequested.code()),
            Observation::absent_because(unknown_reason::UnknownReason::TitleNotRequested.code()),
        );
    }
    // An unnamed watcher could be any of these requesters, so neither rollup
    // can be computed without possibly attributing a play to the wrong person.
    if unattributed {
        return (
            Observation::unknown(unknown_reason::UnknownReason::SignalIdentityMissing.code()),
            Observation::unknown(unknown_reason::UnknownReason::SignalIdentityMissing.code()),
        );
    }
    let requesters = match observed_requesters(requester_user_ids, context) {
        Ok(requesters) => requesters.unwrap_or_default(),
        Err(reason) => {
            return (
                Observation::unknown(reason.code()),
                Observation::unknown(reason.code()),
            );
        }
    };

    (
        Observation::known(
            requesters
                .iter()
                .any(|requester| watchers.contains(requester.as_str())),
        ),
        Observation::known(
            requesters
                .iter()
                .all(|requester| watchers.contains(requester.as_str())),
        ),
    )
}

/// Earliest file timestamp. Absent when the title has no files at all; unknown
/// only when files exist but carry no readable timestamp.
fn first_imported_observation(files: &[TitleMediaFile]) -> Observation<String> {
    if files.is_empty() {
        return Observation::absent();
    }

    first_imported_instant(files).map_or_else(
        || Observation::unknown(unknown_reason::UnknownReason::FileTimestampsUnavailable.code()),
        |earliest| Observation::known(earliest.to_rfc3339()),
    )
}

/// The instant behind `first_imported_at`, for callers that need the timestamp
/// rather than the observation — the dormant-claim sweep starts a lease's clock
/// at exactly this moment.
///
/// Shared with [`first_imported_observation`] on purpose: a lease backdated to
/// one definition of "first import" while a rule reads another is a lease that
/// expires on a day nobody can explain.
pub(crate) fn first_imported_instant(files: &[TitleMediaFile]) -> Option<DateTime<Utc>> {
    files
        .iter()
        .filter_map(|file| parse_timestamp(&file.created_at))
        .min()
}

/// Absent for movies — a movie has no episodes, and that is a fact, not a gap.
/// Unknown for series and anime until an episode-count port exists that a
/// batched preview can afford.
fn episode_count_observation(facet: &MediaFacet) -> Observation<i64> {
    if crate::facet_definition(facet).has_episodes {
        Observation::unknown(unknown_reason::UnknownReason::NotYetCollected.code())
    } else {
        Observation::absent()
    }
}

/// Fields the media-file row does not carry stay `None`; the file document
/// declares them optional, so a rule reading one gets undefined rather than a
/// fabricated value.
fn file_doc(file: &TitleMediaFile) -> LifecycleFileDoc {
    let encoded = file.source.as_deref();
    let transcoded =
        encoded.is_some_and(|source| source.kind == crate::MediaFileSourceKind::Transcode);
    LifecycleFileDoc {
        is_3d: file.analysis_details.is_3d(),
        size_bytes: Some(file.size_bytes),
        quality: file.quality_label.clone(),
        video_codec: file
            .video_codec
            .or(file.video_codec_parsed)
            .map(|codec| codec.as_str().to_string()),
        video_width: file.video_width,
        video_height: file.video_height,
        audio_languages: file.audio_languages.clone(),
        subtitle_languages: file.subtitle_languages.clone(),
        audio_codec: file.audio_codec.clone(),
        audio_channels: file.audio_channels,
        audio_bitrate_kbps: file.audio_bitrate_kbps,
        video_bitrate_kbps: file.video_bitrate_kbps,
        video_bit_depth: file.video_bit_depth,
        video_hdr_format: file.video_hdr_format.clone(),
        added_at: parse_timestamp(&file.created_at).map(|added| added.to_rfc3339()),
        transcoded,
        transcode_profile: encoded
            .filter(|_| transcoded)
            .and_then(|source| source.transcode_profile_name.clone()),
        source: match encoded {
            Some(source) => file_source_doc(source),
            None => scryer_rules::lifecycle::LifecycleFileSourceDoc {
                quality: file.quality_label.clone(),
                video_codec: file
                    .video_codec
                    .or(file.video_codec_parsed)
                    .map(|codec| codec.as_str().to_string()),
                video_height: file.video_height,
                video_bit_depth: file.video_bit_depth,
                video_hdr_format: file.video_hdr_format.clone(),
                audio_codec: file.audio_codec.clone(),
                audio_channels: file.audio_channels,
                size_bytes: Some(file.size_bytes),
            },
        },
    }
}

/// The source facts a media file read carries, as the rule sees them: its
/// analysis where it had one, else what its name said.
fn file_source_doc(
    source: &crate::MediaFileSourceFacts,
) -> scryer_rules::lifecycle::LifecycleFileSourceDoc {
    let analysis = source.analysis.as_ref();
    scryer_rules::lifecycle::LifecycleFileSourceDoc {
        quality: source.quality_label.clone(),
        video_codec: analysis
            .and_then(|analysis| analysis.video_codec)
            .or(source.video_codec_parsed)
            .map(|codec| codec.as_str().to_string()),
        video_height: analysis.and_then(|analysis| analysis.video_height),
        video_bit_depth: analysis.and_then(|analysis| analysis.video_bit_depth),
        video_hdr_format: analysis.and_then(|analysis| analysis.video_hdr_format.clone()),
        audio_codec: analysis
            .and_then(|analysis| analysis.audio_codec.clone())
            .or_else(|| source.audio_codec_parsed.clone()),
        audio_channels: analysis.and_then(|analysis| analysis.audio_channels),
        size_bytes: Some(source.size_bytes),
    }
}

fn parse_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw.trim())
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

/// Parent tags, quality profile, requesters, and retention claims are inherited;
/// file and monitoring facts describe only this subject.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_subject_input(
    evaluation_time: DateTime<Utc>,
    title: &Title,
    library: &LifecycleLibraryRef,
    subject: &super::subjects::LifecycleSubject,
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
    claims: LifecycleTitleClaims<'_>,
    series_movies: &[LifecycleSeriesMovieDoc],
) -> LifecycleInput {
    build_subject_input_with_completed_retention_episodes(
        evaluation_time,
        title,
        library,
        subject,
        people,
        watch,
        claims,
        series_movies,
        None,
    )
}

/// Build a fresh fact snapshot with only this candidate's completed deletion
/// coverage overlaid for retention ranks. The overlay never replaces live
/// inventory, so concurrent imports and other candidates stay visible.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_subject_input_with_completed_retention_episodes(
    evaluation_time: DateTime<Utc>,
    title: &Title,
    library: &LifecycleLibraryRef,
    subject: &super::subjects::LifecycleSubject,
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
    claims: LifecycleTitleClaims<'_>,
    series_movies: &[LifecycleSeriesMovieDoc],
    completed_retention_episode_ids: Option<&BTreeSet<String>>,
) -> LifecycleInput {
    build_subject_input_with_episode_watch(
        evaluation_time,
        title,
        library,
        subject,
        people,
        watch,
        None,
        claims,
        series_movies,
        completed_retention_episode_ids,
    )
}

/// [`build_subject_input_with_completed_retention_episodes`] for a caller
/// that builds many subjects of one title: `by_episode` is that title's
/// `watch` grouped once, and gives the facts a per-subject grouping would.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_subject_input_with_episode_watch(
    evaluation_time: DateTime<Utc>,
    title: &Title,
    library: &LifecycleLibraryRef,
    subject: &super::subjects::LifecycleSubject,
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
    by_episode: Option<&LifecycleEpisodeWatchIndex<'_>>,
    claims: LifecycleTitleClaims<'_>,
    series_movies: &[LifecycleSeriesMovieDoc],
    completed_retention_episode_ids: Option<&BTreeSet<String>>,
) -> LifecycleInput {
    let mut input = build_title_input(
        evaluation_time,
        title,
        library,
        &subject.files,
        people,
        watch,
        claims,
        series_movies,
    );
    if subject.kind != Scope::Title {
        input.subject.kind = match subject.kind {
            Scope::Season => LifecycleSubjectKind::Season,
            Scope::Episode => LifecycleSubjectKind::Episode,
            Scope::Title => unreachable!(),
        };
        input.subject.season_number = subject
            .collection
            .as_ref()
            .and_then(|collection| collection.collection_index.parse().ok())
            .or_else(|| {
                subject
                    .episodes
                    .first()
                    .and_then(|episode| episode.season_number.as_ref()?.parse().ok())
            });
        input.subject.subject_id = subject.id.clone();
        input.subject.collection_id = subject
            .collection
            .as_ref()
            .map(|collection| collection.id.clone());
        input.subject.episode_id = (subject.kind == Scope::Episode).then(|| subject.id.clone());
        input.subject.name = subject.label.clone();
    }
    input.facts.monitored = Observation::known(subject.monitored);
    if let Some(created_at) = subject
        .collection
        .as_ref()
        .filter(|_| subject.kind == Scope::Season)
        .map(|collection| collection.created_at)
        .or_else(|| {
            (subject.kind == Scope::Episode)
                .then(|| subject.episodes.first().map(|episode| episode.created_at))
                .flatten()
        })
    {
        input.facts.added_at = Observation::known(created_at.to_rfc3339());
        input.facts.days_since_added = days_since(evaluation_time, created_at);
    }
    let has_episode_inventory =
        subject.kind != Scope::Title || crate::facet_definition(&title.facet).has_episodes;
    if has_episode_inventory {
        input.facts.episode_count = Observation::known(subject.episodes.len() as i64);
        input.facts.monitored_episode_count = Observation::known(
            subject
                .episodes
                .iter()
                .filter(|episode| episode.monitored)
                .count() as i64,
        );
        let skips = subject.episode_skips();
        input.facts.policy_skipped_episode_count = Observation::known(
            subject
                .episodes
                .iter()
                .filter(|episode| !episode.monitored && skips.skips(episode))
                .count() as i64,
        );
        input.facts.episode_file_count = if subject.episode_file_count_unresolved {
            Observation::unknown(
                unknown_reason::UnknownReason::EpisodeFileCoverageUnresolved.code(),
            )
        } else {
            Observation::known(subject.episode_file_count)
        };
        let grouped_here;
        let by_episode = match by_episode {
            Some(by_episode) => by_episode,
            None => {
                grouped_here = LifecycleEpisodeWatchIndex::new(watch);
                &grouped_here
            }
        };
        let watched =
            scoped_watch_observations_from(evaluation_time, subject, people, watch, by_episode);
        input.facts.watched_by_user_ids = watched.watched_by_user_ids;
        input.facts.watched_by_usernames = watched.watched_by_usernames;
        input.facts.watched_by_users = watched.watched_by_users;
        input.facts.last_watched_at = watched.last_watched_at;
        input.facts.watched_by_any_requester = watched.watched_by_any_requester;
        input.facts.watched_by_all_requesters = watched.watched_by_all_requesters;
        input.facts.watched_by_anyone = watched.watched_by_anyone;
        input.facts.last_watched_by_anyone_at = watched.last_watched_by_anyone_at;
        let episode_ids: HashSet<&str> = subject
            .episodes
            .iter()
            .map(|episode| episode.id.as_str())
            .collect();
        input.facts.play_count_total =
            scoped_play_count_total_observation(watch, by_episode, &episode_ids);
        if crate::facet_definition(&title.facet).has_episodes {
            watch_progress_observations(
                evaluation_time,
                &title.id,
                &subject.episodes,
                people,
                watch,
                by_episode,
            )
            .apply(&mut input.facts);
        }
    }
    let (episode_position_by_air_date, season_position_by_air_date) =
        retention_rank_observations(evaluation_time, subject, completed_retention_episode_ids);
    input.facts.episode_position_by_air_date = episode_position_by_air_date;
    input.facts.season_position_by_air_date = season_position_by_air_date;
    input
}

/// The input a season or episode is evaluated with: the title's own input,
/// with the subject's identity and the subject's facts beside the title's
/// under `season` or `episode`. A title subject's input is returned as built.
pub(crate) fn nest_subject_input(
    title_input: LifecycleInput,
    subject_input: LifecycleInput,
    subject: &super::subjects::LifecycleSubject,
) -> LifecycleInput {
    let kind = subject_input.subject.kind;
    if kind == LifecycleSubjectKind::Title {
        return subject_input;
    }
    let mut input = title_input;
    let (subject_doc, narrow) = narrow_subject_parts(subject_input, subject);
    input.subject = subject_doc;
    match kind {
        LifecycleSubjectKind::Season => input.season = Some(narrow),
        LifecycleSubjectKind::Episode => input.episode = Some(narrow),
        LifecycleSubjectKind::Title => unreachable!(),
    }
    input
}

/// The two parts a season's or episode's own input adds to its title's: the
/// subject's identity, and its facts as the section that sits beside the
/// title's. [`nest_subject_input`] puts them into a copy of the title's
/// input; an evaluation pass hands them to the evaluator beside a title
/// document it prepared once.
pub(crate) fn narrow_subject_parts(
    subject_input: LifecycleInput,
    subject: &super::subjects::LifecycleSubject,
) -> (
    LifecycleSubjectDoc,
    scryer_rules::lifecycle::LifecycleNarrowSubjectDoc,
) {
    let kind = subject_input.subject.kind;
    let narrow = scryer_rules::lifecycle::LifecycleNarrowSubjectDoc {
        id: subject_input.subject.subject_id.clone(),
        collection_id: subject_input.subject.collection_id.clone(),
        season_number: subject_input.subject.season_number,
        episode_number: (kind == LifecycleSubjectKind::Episode)
            .then(|| {
                subject
                    .episodes
                    .first()
                    .and_then(|episode| episode.episode_number.as_deref()?.trim().parse().ok())
            })
            .flatten(),
        facts: subject_input.facts,
    };
    (subject_input.subject, narrow)
}

fn retention_rank_observations(
    evaluation_time: DateTime<Utc>,
    subject: &super::subjects::LifecycleSubject,
    completed_retention_episode_ids: Option<&BTreeSet<String>>,
) -> (Observation<i64>, Observation<i64>) {
    let unavailable =
        || Observation::unknown(unknown_reason::UnknownReason::RetentionRankUnavailable.code());
    let Some(inventory) = subject.inventory.as_ref() else {
        return (unavailable(), unavailable());
    };
    let ranks = completed_retention_episode_ids
        .filter(|ids| !ids.is_empty())
        .map(|ids| inventory.retention_ranks_with_completed_episode_coverage(evaluation_time, ids))
        .unwrap_or_else(|| inventory.retention_ranks_at(evaluation_time));
    match subject.kind {
        Scope::Episode => (
            ranks
                .episode_positions
                .get(&subject.id)
                .copied()
                .map_or_else(unavailable, Observation::known),
            unavailable(),
        ),
        Scope::Season => (
            unavailable(),
            ranks
                .season_positions
                .get(&subject.id)
                .copied()
                .map_or_else(unavailable, Observation::known),
        ),
        // Title-scoped deletion has no singular episode or season rank. Hold a
        // rank-reading policy instead of exposing an absent field it could
        // negate into a destructive match.
        Scope::Title => (unavailable(), unavailable()),
    }
}

/// Whether an episode with this stored air date has aired by the evaluation
/// day: the calendar day the air date is written with, its first ten
/// characters, is on or before that day. This is the one definition of
/// "aired" for lifecycle rules; the episode-shape read in the title store
/// applies the same day comparison in SQL. `None` is a date this cannot read.
/// An episode with no air date at all is the caller's to place: the shape
/// facts count it as not aired, and the scoped watch facts hold.
pub(crate) fn air_date_has_aired(
    air_date: &str,
    evaluation_day: chrono::NaiveDate,
) -> Option<bool> {
    let day = air_date.trim().get(..10)?;
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .ok()
        .map(|day| day <= evaluation_day)
}

/// The scoped watch facts with the title's plays grouped here, for one
/// subject on its own.
#[cfg(test)]
fn scoped_watch_observations(
    evaluation_time: DateTime<Utc>,
    subject: &super::subjects::LifecycleSubject,
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
) -> WatchObservations {
    scoped_watch_observations_from(
        evaluation_time,
        subject,
        people,
        watch,
        &LifecycleEpisodeWatchIndex::new(watch),
    )
}

fn scoped_watch_observations_from(
    evaluation_time: DateTime<Utc>,
    subject: &super::subjects::LifecycleSubject,
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
    by_episode: &LifecycleEpisodeWatchIndex<'_>,
) -> WatchObservations {
    let requesters = people.requester_user_ids;
    let mut episodes = Vec::new();
    for episode in &subject.episodes {
        if matches!(
            subject.kind,
            scryer_domain::LifecycleRuleSubjectKind::Season
                | scryer_domain::LifecycleRuleSubjectKind::Title
        ) {
            let Some(air_date) = episode.air_date.as_deref() else {
                return WatchObservations::all_unknown(
                    unknown_reason::UnknownReason::EpisodeAirDateUnresolved,
                );
            };
            let Some(aired) = air_date_has_aired(air_date, evaluation_time.date_naive()) else {
                return WatchObservations::all_unknown(
                    unknown_reason::UnknownReason::EpisodeAirDateUnresolved,
                );
            };
            if !aired {
                continue;
            }
        }
        episodes.push(episode);
    }
    // The anonymous pair covers every aired episode in scope, whatever the
    // per-person rollup below concludes about them.
    let episode_ids: HashSet<&str> = episodes
        .iter()
        .map(|&episode| episode.id.as_str())
        .collect();
    let anyone = scoped_anyone_observations(watch, by_episode, &episode_ids);
    // The per-user facts need the watch gate; the anonymous pair has its own.
    if let Some(reason) = watch.context.unavailable_reason() {
        return WatchObservations::all_unknown(reason).with_audience(anyone);
    }
    // Empty seasons are never vacuously completed.
    if episodes.is_empty() {
        return WatchObservations {
            watched_by_user_ids: Observation::known(vec![]),
            watched_by_usernames: Observation::known(vec![]),
            watched_by_users: Observation::known(vec![]),
            last_watched_at: Observation::absent_because(
                unknown_reason::UnknownReason::NoAiredEpisode.code(),
            ),
            watched_by_any_requester: Observation::known(false),
            watched_by_all_requesters: Observation::known(false),
            watched_by_anyone: anyone.0,
            last_watched_by_anyone_at: anyone.1,
        };
    }
    let mut complete: Option<BTreeSet<String>> = None;
    let mut plays: BTreeMap<String, WatcherPlays> = BTreeMap::new();
    let mut latest = None;
    let mut missing_play_time = false;
    for episode in episodes {
        // The watch gate above is fresh, and sync reads every played item. An
        // aired episode with no row was not played by anyone it observes, so
        // it counts as unwatched: it has no watchers and breaks completion.
        let signals = by_episode.signals(&episode.id);
        let observed = watch_observations(
            &MediaFacet::Movie,
            requesters,
            people.usernames,
            LifecycleTitleWatch {
                context: watch.context,
                signals: Some(signals),
                audience: None,
            },
        );
        let Observation::Known {
            value: watchers, ..
        } = observed.watched_by_user_ids
        else {
            return WatchObservations::all_unknown(
                unknown_reason::UnknownReason::SignalIdentityMissing,
            )
            .with_audience(anyone);
        };
        let watchers: BTreeSet<String> = watchers.into_iter().collect();
        complete = Some(match complete {
            None => watchers,
            Some(previous) => previous.intersection(&watchers).cloned().collect(),
        });
        for signal in signals {
            if signal.played
                && let Some(user_id) = signal_user_id(signal)
            {
                plays.entry(user_id.to_string()).or_default().add(signal);
            }
            missing_play_time |= signal.played && signal.last_played_at.is_none();
            if signal.played && signal.last_played_at > latest {
                latest = signal.last_played_at;
            }
        }
    }
    let complete = complete.unwrap_or_default();
    let watchers: BTreeSet<&str> = complete.iter().map(String::as_str).collect();
    let (any, all) = requester_watch_observations(requesters, &watchers, false, watch.context);
    let (watched_by_usernames, watched_by_users) =
        watcher_observations(watchers.iter().copied(), &plays, people.usernames);
    WatchObservations {
        watched_by_user_ids: Observation::known(complete.iter().cloned().collect()),
        watched_by_usernames,
        watched_by_users,
        last_watched_at: if missing_play_time {
            Observation::unknown(unknown_reason::UnknownReason::EpisodePlayTimeMissing.code())
        } else {
            latest.map_or_else(
                || Observation::absent_because(unknown_reason::UnknownReason::NeverWatched.code()),
                |at| Observation::known(at.to_rfc3339()),
            )
        },
        watched_by_any_requester: any,
        watched_by_all_requesters: all,
        watched_by_anyone: anyone.0,
        last_watched_by_anyone_at: anyone.1,
    }
}

/// The watch-progress facts for one subject.
pub(crate) struct WatchProgressObservations {
    season_progress: Observation<Vec<LifecycleSeasonProgressDoc>>,
    requester_furthest_season_number: Observation<i64>,
    requester_furthest_episode_number: Observation<i64>,
    requester_furthest_season_progress_percent: Observation<f64>,
    requester_last_watched_season_number: Observation<i64>,
    requester_last_watched_episode_number: Observation<i64>,
    watch_progress_by_user: Observation<Vec<LifecycleWatchProgressDoc>>,
}

impl WatchProgressObservations {
    fn all_unknown(reason: unknown_reason::UnknownReason) -> Self {
        Self {
            season_progress: Observation::unknown(reason.code()),
            requester_furthest_season_number: Observation::unknown(reason.code()),
            requester_furthest_episode_number: Observation::unknown(reason.code()),
            requester_furthest_season_progress_percent: Observation::unknown(reason.code()),
            requester_last_watched_season_number: Observation::unknown(reason.code()),
            requester_last_watched_episode_number: Observation::unknown(reason.code()),
            watch_progress_by_user: Observation::unknown(reason.code()),
        }
    }

    fn all_absent(reason: unknown_reason::UnknownReason) -> Self {
        Self {
            season_progress: Observation::absent_because(reason.code()),
            requester_furthest_season_number: Observation::absent_because(reason.code()),
            requester_furthest_episode_number: Observation::absent_because(reason.code()),
            requester_furthest_season_progress_percent: Observation::absent_because(reason.code()),
            requester_last_watched_season_number: Observation::absent_because(reason.code()),
            requester_last_watched_episode_number: Observation::absent_because(reason.code()),
            watch_progress_by_user: Observation::absent_because(reason.code()),
        }
    }

    /// The five requester scalars, all with one answer.
    fn with_requester_scalars(
        mut self,
        observation: impl Fn() -> (Observation<i64>, Observation<f64>),
    ) -> Self {
        let (number, percent) = observation();
        self.requester_furthest_season_number = number.clone();
        self.requester_furthest_episode_number = number.clone();
        self.requester_furthest_season_progress_percent = percent;
        self.requester_last_watched_season_number = number.clone();
        self.requester_last_watched_episode_number = number;
        self
    }

    fn apply(self, facts: &mut LifecycleFactsDoc) {
        facts.season_progress = self.season_progress;
        facts.requester_furthest_season_number = self.requester_furthest_season_number;
        facts.requester_furthest_episode_number = self.requester_furthest_episode_number;
        facts.requester_furthest_season_progress_percent =
            self.requester_furthest_season_progress_percent;
        facts.requester_last_watched_season_number = self.requester_last_watched_season_number;
        facts.requester_last_watched_episode_number = self.requester_last_watched_episode_number;
        facts.watch_progress_by_user = self.watch_progress_by_user;
    }
}

/// A season and episode number, ordered as a show is watched.
type EpisodePlace = (i64, i64);

/// One linked user's plays of the episodes in scope.
#[derive(Default)]
struct UserProgress<'a> {
    /// Played episodes by season: their ids, across every connection.
    watched: BTreeMap<i64, HashSet<&'a str>>,
    furthest: Option<EpisodePlace>,
    /// The most recent play and its episode; a tie goes to the later episode.
    last: Option<(DateTime<Utc>, EpisodePlace)>,
    /// A played row with no time: the most recent play is then not known.
    untimed: bool,
    /// The furthest episode the user is seen playing now. It counts toward
    /// how far they have got, never toward what they watched.
    live: Option<EpisodePlace>,
}

impl UserProgress<'_> {
    /// Played episodes of `season` that have aired.
    fn watched_aired_in(&self, season: i64, aired: &HashSet<&str>) -> i64 {
        self.watched
            .get(&season)
            .map_or_default(|ids| ids.iter().filter(|id| aired.contains(*id)).count() as i64)
    }

    fn furthest_in(&self, season: i64, places: &HashMap<&str, EpisodePlace>) -> Option<i64> {
        let played = self
            .watched
            .get(&season)
            .into_iter()
            .flatten()
            .filter_map(|id| places.get(id).map(|place| place.1))
            .max();
        let live = self
            .live
            .filter(|place| place.0 == season)
            .map(|place| place.1);
        played.max(live)
    }

    fn last_place(&self) -> Option<(DateTime<Utc>, EpisodePlace)> {
        (!self.untimed).then_some(self.last).flatten()
    }
}

/// Whose watching the requester facts are about: `Ok(None)` for a title no
/// request created, `Err` with the reason a requester cannot be observed.
/// The same gate, in the same order, as the requester rollups.
fn observed_requesters<'a>(
    requester_user_ids: Option<&'a [String]>,
    context: &LifecycleWatchContext,
) -> Result<Option<&'a [String]>, unknown_reason::UnknownReason> {
    let requesters = requester_user_ids.unwrap_or_default();
    if requesters.is_empty() {
        return Ok(None);
    }
    // A requester with no verified link on any enabled connection is one
    // Scryer never sees play anything.
    if requesters.iter().any(|requester| {
        !context.linked_user_ids.contains(requester.as_str())
            && !context.unswept_user_ids.contains(requester.as_str())
    }) {
        return Err(unknown_reason::UnknownReason::RequesterNotLinked);
    }
    // Linked, but through a link no sweep has read: their plays there have
    // never been seen, so "did not watch" would be a guess.
    if requesters
        .iter()
        .any(|requester| context.unswept_user_ids.contains(requester.as_str()))
    {
        return Err(unknown_reason::UnknownReason::RequesterNotYetSwept);
    }
    Ok(Some(requesters))
}

/// How far the linked users have got through `episodes`, the episodes of
/// one show subject. Specials and episodes with no season or episode number
/// are left out. A played episode counts toward how far a user has got
/// whatever its air date says; air dates only decide each season's aired
/// counts, so an episode whose airing cannot be told blanks the counts of
/// its own season and nothing else. `by_episode`
/// is the title's plays, grouped once for all of its subjects, so the work
/// here is linear in the subject's own episodes and their plays.
///
/// An episode a linked user is playing now (the context's live reach for
/// `title_id`) counts toward how far they have got and when they last
/// watched, at the time it was seen playing, whatever its air date. It never
/// counts as a watched episode, so no watched count, aired count or share
/// moves with it, and it is read only once the watch gate has passed.
fn watch_progress_observations(
    evaluation_time: DateTime<Utc>,
    title_id: &str,
    episodes: &[scryer_domain::Episode],
    people: LifecycleTitlePeople<'_>,
    watch: LifecycleTitleWatch<'_>,
    by_episode: &LifecycleEpisodeWatchIndex<'_>,
) -> WatchProgressObservations {
    let evaluation_day = evaluation_time.date_naive();
    // Aired episodes by season, `None` once one of the season's episodes has
    // an airing that cannot be told; where each episode sits; and which have
    // aired.
    let mut aired_by_season: BTreeMap<i64, Option<i64>> = BTreeMap::new();
    let mut places: HashMap<&str, EpisodePlace> = HashMap::new();
    let mut aired_ids: HashSet<&str> = HashSet::new();
    for episode in episodes {
        let number = |raw: Option<&str>| raw?.trim().parse::<i64>().ok();
        let (Some(season), Some(number)) = (
            number(episode.season_number.as_deref()),
            number(episode.episode_number.as_deref()),
        ) else {
            continue;
        };
        if season <= 0 {
            continue;
        }
        let aired = episode
            .air_date
            .as_deref()
            .and_then(|air_date| air_date_has_aired(air_date, evaluation_day));
        places.insert(episode.id.as_str(), (season, number));
        let count = aired_by_season.entry(season).or_insert(Some(0));
        match aired {
            Some(true) => {
                aired_ids.insert(episode.id.as_str());
                if let Some(count) = count {
                    *count += 1;
                }
            }
            Some(false) => {}
            None => *count = None,
        }
    }
    let season_resolved = |season: i64| aired_by_season.get(&season).copied().flatten();
    if let Some(reason) = watch.context.unavailable_reason() {
        return WatchProgressObservations::all_unknown(reason);
    }

    let mut users: BTreeMap<&str, UserProgress<'_>> = BTreeMap::new();
    for (&episode_id, &place) in &places {
        for signal in by_episode
            .signals(episode_id)
            .iter()
            .filter(|signal| signal.played)
        {
            let Some(user_id) = signal_user_id(signal) else {
                return WatchProgressObservations::all_unknown(
                    unknown_reason::UnknownReason::SignalIdentityMissing,
                );
            };
            let user = users.entry(user_id).or_default();
            user.watched.entry(place.0).or_default().insert(episode_id);
            user.furthest = user.furthest.max(Some(place));
            match signal.last_played_at {
                Some(at) => user.last = user.last.max(Some((at, place))),
                None => user.untimed = true,
            }
        }
    }
    if let Some(live) = watch.context.live_reach.get(title_id) {
        // Only an episode of this subject counts, placed as the catalog
        // places it.
        let subject_places: HashSet<EpisodePlace> = places.values().copied().collect();
        for (user_id, point) in live {
            if !subject_places.contains(&point.place) {
                continue;
            }
            let user = users.entry(user_id.as_str()).or_default();
            user.furthest = user.furthest.max(Some(point.place));
            user.live = user.live.max(Some(point.place));
            user.last = user.last.max(Some((point.seen_at, point.place)));
        }
    }

    let watch_progress_by_user = users
        .iter()
        .map(|(&user_id, user)| {
            let username = people.usernames.get(user_id)?;
            let furthest = user.furthest.unwrap_or_default();
            let last = user.last_place();
            Some(LifecycleWatchProgressDoc {
                user_id: user_id.to_string(),
                username: username.clone(),
                is_requester: people
                    .requester_user_ids
                    .unwrap_or_default()
                    .iter()
                    .any(|requester| requester == user_id),
                watched_episode_count: user.watched.values().map(|ids| ids.len() as i64).sum(),
                furthest_season_number: furthest.0,
                furthest_episode_number: furthest.1,
                last_watched_season_number: last.map(|(_, place)| place.0),
                last_watched_episode_number: last.map(|(_, place)| place.1),
                last_played_at: last.map(|(at, _)| at.to_rfc3339()),
            })
        })
        .collect::<Option<Vec<_>>>()
        .map_or_else(
            || Observation::unknown(unknown_reason::UnknownReason::UserNotFound.code()),
            Observation::known,
        );

    let requesters = match observed_requesters(people.requester_user_ids, watch.context) {
        Ok(requesters) => requesters,
        Err(reason) => {
            return WatchProgressObservations {
                watch_progress_by_user,
                ..WatchProgressObservations::all_unknown(reason)
            };
        }
    };
    let requester_progress: Vec<&UserProgress<'_>> = requesters
        .unwrap_or_default()
        .iter()
        .filter_map(|requester| users.get(requester.as_str()))
        .collect();

    let season_progress = Observation::known(
        aired_by_season
            .iter()
            .map(|(&season, &aired)| {
                // Counts are over aired episodes only, so a season whose
                // airing cannot be told has none.
                let anyone = aired.map(|_| {
                    users
                        .values()
                        .filter_map(|user| user.watched.get(&season))
                        .flatten()
                        .filter(|id| aired_ids.contains(*id))
                        .collect::<HashSet<_>>()
                        .len() as i64
                });
                LifecycleSeasonProgressDoc {
                    season_number: season,
                    aired_episode_count: aired,
                    requester_watched_episode_count: requesters.and(aired).map(|_| {
                        requester_progress
                            .iter()
                            .map(|user| user.watched_aired_in(season, &aired_ids))
                            .max()
                            .unwrap_or(0)
                    }),
                    requester_furthest_episode_number: requester_progress
                        .iter()
                        .filter_map(|user| user.furthest_in(season, &places))
                        .max(),
                    anyone_linked_watched_episode_count: anyone,
                }
            })
            .collect(),
    );

    let progress = WatchProgressObservations {
        season_progress,
        watch_progress_by_user,
        ..WatchProgressObservations::all_unknown(unknown_reason::UnknownReason::NotYetCollected)
    };
    if requesters.is_none() {
        return progress.with_requester_scalars(|| {
            (
                Observation::absent_because(
                    unknown_reason::UnknownReason::TitleNotRequested.code(),
                ),
                Observation::absent_because(
                    unknown_reason::UnknownReason::TitleNotRequested.code(),
                ),
            )
        });
    }
    let Some(furthest) = requester_progress
        .iter()
        .filter_map(|user| user.furthest)
        .max()
    else {
        return progress.with_requester_scalars(|| {
            (
                Observation::absent_because(unknown_reason::UnknownReason::NeverWatched.code()),
                Observation::absent_because(unknown_reason::UnknownReason::NeverWatched.code()),
            )
        });
    };
    // The share needs the furthest season's aired count.
    let furthest_season_progress = match season_resolved(furthest.0) {
        Some(aired) => {
            let watched = requester_progress
                .iter()
                .filter(|user| user.furthest == Some(furthest))
                .map(|user| user.watched_aired_in(furthest.0, &aired_ids))
                .max()
                .unwrap_or(0);
            Observation::known((watched as f64 * 100.0) / aired.max(1) as f64)
        }
        None => {
            Observation::unknown(unknown_reason::UnknownReason::EpisodeAirDateUnresolved.code())
        }
    };
    let (last_season, last_episode) = if requester_progress.iter().any(|user| user.untimed) {
        (
            Observation::unknown(unknown_reason::UnknownReason::EpisodePlayTimeMissing.code()),
            Observation::unknown(unknown_reason::UnknownReason::EpisodePlayTimeMissing.code()),
        )
    } else {
        // Someone reached `furthest`, so there is a timed play.
        let last = requester_progress.iter().filter_map(|user| user.last).max();
        match last {
            Some((_, place)) => (Observation::known(place.0), Observation::known(place.1)),
            None => (
                Observation::absent_because(unknown_reason::UnknownReason::NeverWatched.code()),
                Observation::absent_because(unknown_reason::UnknownReason::NeverWatched.code()),
            ),
        }
    };
    WatchProgressObservations {
        requester_furthest_season_number: Observation::known(furthest.0),
        requester_furthest_episode_number: Observation::known(furthest.1),
        requester_furthest_season_progress_percent: furthest_season_progress,
        requester_last_watched_season_number: last_season,
        requester_last_watched_episode_number: last_episode,
        ..progress
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::assert_matches;

    /// The people context for a scoped watch test that reads no names.
    fn people_without_names(requester_user_ids: Option<&[String]>) -> LifecycleTitlePeople<'_> {
        static NO_NAMES: std::sync::LazyLock<HashMap<String, String>> =
            std::sync::LazyLock::new(HashMap::new);
        LifecycleTitlePeople {
            requester_user_ids,
            requested_at: None,
            usernames: &NO_NAMES,
        }
    }

    pub(crate) fn title(created_by: Option<&str>) -> Title {
        faceted_title(created_by, MediaFacet::Movie)
    }

    pub(crate) fn faceted_title(created_by: Option<&str>, facet: MediaFacet) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".to_string(),
            library_id: scryer_domain::default_library_id_for_facet(&facet),
            name: "Provenance Fixture".to_string(),
            facet,
            monitored: true,
            tags: vec![],
            external_ids: vec![],
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/Movies"),
            created_by: created_by.map(str::to_string),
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
            canonical_tags: vec![],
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

    fn usernames(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(id, username)| ((*id).to_string(), (*username).to_string()))
            .collect()
    }

    fn library() -> LifecycleLibraryRef {
        LifecycleLibraryRef {
            id: "library-1".to_string(),
            name: "Movies".to_string(),
        }
    }

    /// The serialized input document, which is what a rule actually reads:
    /// bare values under `facts`, full envelopes under `observations`.
    fn document(
        title: &Title,
        requester_user_ids: Option<&[String]>,
        usernames: &HashMap<String, String>,
    ) -> serde_json::Value {
        watch_document(
            title,
            requester_user_ids,
            usernames,
            &LifecycleWatchContext::default(),
            None,
        )
    }

    /// The same document with the watch inputs spelled out, so a test can pin
    /// one gate, one signal set, or one participant roster at a time.
    fn watch_document(
        title: &Title,
        requester_user_ids: Option<&[String]>,
        usernames: &HashMap<String, String>,
        context: &LifecycleWatchContext,
        signals: Option<&[UserMediaSignal]>,
    ) -> serde_json::Value {
        let input = build_title_input(
            Utc::now(),
            title,
            &library(),
            &[],
            LifecycleTitlePeople {
                requester_user_ids,
                requested_at: None,
                usernames,
            },
            LifecycleTitleWatch {
                context,
                signals,
                audience: None,
            },
            LifecycleTitleClaims::none(),
            &[],
        );
        serde_json::to_value(input).expect("input serializes")
    }

    /// The serialized document with the claim context spelled out, for the
    /// lease facts.
    fn claim_document(
        evaluation_time: DateTime<Utc>,
        title: &Title,
        claims: &[LifecycleClaim],
        store_readable: bool,
    ) -> serde_json::Value {
        let usernames = HashMap::new();
        let input = build_title_input(
            evaluation_time,
            title,
            &library(),
            &[],
            LifecycleTitlePeople {
                requester_user_ids: None,
                requested_at: None,
                usernames: &usernames,
            },
            LifecycleTitleWatch {
                context: &LifecycleWatchContext::default(),
                signals: None,
                audience: None,
            },
            LifecycleTitleClaims {
                claims: (!claims.is_empty()).then_some(claims),
                store_readable,
            },
            &[],
        );
        serde_json::to_value(input).expect("input serializes")
    }

    const WATCH_FACTS: [&str; 8] = [
        "watched_by_user_ids",
        "watched_by_usernames",
        "watched_by_users",
        "last_watched_at",
        "watched_by_any_requester",
        "watched_by_all_requesters",
        "watched_by_anyone",
        "last_watched_by_anyone_at",
    ];

    /// The one connection the fixtures' signals are written by.
    const ENABLED_CONNECTION: &str = "connection-1";

    fn fresh_context(linked: &[&str]) -> LifecycleWatchContext {
        LifecycleWatchContext {
            freshness: WatchSignalFreshness::Fresh,
            linked_user_ids: linked.iter().map(|id| (*id).to_string()).collect(),
            unswept_user_ids: HashSet::new(),
            enabled_connection_ids: [ENABLED_CONNECTION.to_string()].into_iter().collect(),
            audience: WatchSignalFreshness::Fresh,
            favorite_connection_ids: HashSet::new(),
            favorite_user_ids: HashSet::new(),
            ..LifecycleWatchContext::default()
        }
    }

    fn signal(scryer_user_id: Option<&str>, played: bool, watched_at: &str) -> UserMediaSignal {
        signal_from(ENABLED_CONNECTION, scryer_user_id, played, watched_at)
    }

    fn signal_from(
        connection_id: &str,
        scryer_user_id: Option<&str>,
        played: bool,
        watched_at: &str,
    ) -> UserMediaSignal {
        UserMediaSignal {
            id: scryer_domain::Id::new().0,
            connection_id: connection_id.to_string(),
            provider: scryer_domain::MediaServerProvider::Jellyfin,
            external_user_id: "jf-user".to_string(),
            scryer_user_id: scryer_user_id.map(str::to_string),
            provider_item_id: "jf-item".to_string(),
            kind: scryer_domain::MediaServerSignalKind::Movie,
            scryer_title_id: Some("title-1".to_string()),
            scryer_episode_id: None,
            season_number: None,
            played,
            play_count: i64::from(played),
            last_played_at: Some(
                DateTime::parse_from_rfc3339(watched_at)
                    .expect("fixture timestamp parses")
                    .with_timezone(&Utc),
            ),
            is_favorite: false,
            observed_at: Utc::now(),
            sync_generation: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// Assert every watch fact is missing from the simple surface and unknown
    /// with `reason` on the envelope one.
    fn assert_watch_facts_unknown(doc: &serde_json::Value, reason: &str) {
        for fact in WATCH_FACTS {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][fact]["status"], "unknown", "{fact}");
            assert_eq!(doc["observations"][fact]["reason"], reason, "{fact}");
        }
    }

    fn scanned_file(status: &str, height: Option<i32>) -> TitleMediaFile {
        TitleMediaFile {
            scan_status: crate::MediaFileScanStatus::from_stored(status.to_string()),
            video_height: height,
            ..Default::default()
        }
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn video_height_is_unknown_while_any_file_has_no_completed_scan() {
        for status in ["pending", "failed", "scan_failed", "review_required", ""] {
            let files = [
                scanned_file("scanned", Some(2160)),
                scanned_file(status, None),
            ];
            let observation = serde_json::to_value(max_video_height_observation(&files))
                .expect("observation serializes");
            assert_eq!(observation["status"], "unknown", "{status}");
            assert_eq!(
                observation["reason"],
                unknown_reason::UnknownReason::NotYetCollected.code(),
                "{status}"
            );
        }

        let files = [
            scanned_file("scanned", Some(1080)),
            scanned_file("scanned", Some(2160)),
        ];
        let observation = serde_json::to_value(max_video_height_observation(&files))
            .expect("observation serializes");
        assert_eq!(observation["status"], "known");
        assert_eq!(observation["value"], 2160);

        // Scanned with no video stream, and no files at all, are both answers.
        let audio_only = [scanned_file("scanned", None)];
        let observation = serde_json::to_value(max_video_height_observation(&audio_only))
            .expect("observation serializes");
        assert_eq!(observation["status"], "absent");
        let observation = serde_json::to_value(max_video_height_observation(&[]))
            .expect("observation serializes");
        assert_eq!(observation["status"], "absent");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_title_added_through_the_add_flow_reports_who_added_it() {
        let names = usernames(&[("user-1", "operator-one")]);
        let doc = document(&title(Some("user-1")), None, &names);

        assert_eq!(doc["facts"]["added_by_user_id"], "user-1");
        assert_eq!(doc["facts"]["added_by_username"], "operator-one");
        assert_eq!(doc["observations"]["added_by_user_id"]["status"], "known");
        assert_eq!(doc["observations"]["added_by_user_id"]["value"], "user-1");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_scan_created_title_is_absent_with_the_system_reason_not_unknown() {
        let doc = document(&title(None), None, &usernames(&[]));

        // Absent, not unknown: Scryer looked and confirmed nobody added it, so
        // `not input.facts.added_by_user_id` is a decisive match rather than
        // something the engine holds the title on.
        for fact in ["added_by_user_id", "added_by_username"] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][fact]["status"], "absent", "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"], "title_added_by_system",
                "{fact}"
            );
            assert!(doc["observations"][fact].get("value").is_none(), "{fact}");
        }
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_blank_created_by_reads_as_system_added() {
        let doc = document(&title(Some("   ")), None, &usernames(&[]));

        assert!(doc["facts"].get("added_by_user_id").is_none());
        assert_eq!(doc["observations"]["added_by_user_id"]["status"], "absent");
        assert_eq!(
            doc["observations"]["added_by_user_id"]["reason"],
            "title_added_by_system"
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_adding_user_that_no_longer_exists_leaves_the_name_unknown() {
        let doc = document(&title(Some("user-gone")), None, &usernames(&[]));

        // The id is still a fact Scryer holds; only the name is unavailable,
        // so only the name disappears from the simple surface.
        assert_eq!(doc["facts"]["added_by_user_id"], "user-gone");
        assert!(doc["facts"].get("added_by_username").is_none());
        assert_eq!(
            doc["observations"]["added_by_username"]["status"],
            "unknown"
        );
        assert_eq!(
            doc["observations"]["added_by_username"]["reason"],
            "user_not_found"
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_title_no_request_created_is_a_known_false_with_empty_lists() {
        let doc = document(&title(Some("user-1")), None, &usernames(&[]));

        // Known false, not missing: `input.facts.requested` is present and
        // false, which is a different thing from a fact Scryer could not read.
        assert_eq!(doc["facts"]["requested"], false);
        assert_eq!(doc["facts"]["requested_by_user_ids"], serde_json::json!([]));
        assert_eq!(
            doc["facts"]["requested_by_usernames"],
            serde_json::json!([])
        );
        assert_eq!(doc["observations"]["requested"]["status"], "known");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_requested_title_carries_every_requester_in_the_order_it_was_given() {
        let names = usernames(&[("user-1", "operator-one"), ("user-2", "viewer-two")]);
        let ids = vec!["user-1".to_string(), "user-2".to_string()];
        let doc = document(&title(Some("user-1")), Some(&ids), &names);

        assert_eq!(doc["facts"]["requested"], true);
        assert_eq!(
            doc["facts"]["requested_by_user_ids"],
            serde_json::json!(["user-1", "user-2"])
        );
        assert_eq!(
            doc["facts"]["requested_by_usernames"],
            serde_json::json!(["operator-one", "viewer-two"])
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_empty_requester_list_still_reports_the_title_as_requested() {
        // Key presence is the answer, not list length: a linked request with no
        // resolvable requester rows is still a request.
        let doc = document(&title(None), Some(&[]), &usernames(&[]));

        assert_eq!(doc["facts"]["requested"], true);
        assert_eq!(doc["facts"]["requested_by_user_ids"], serde_json::json!([]));
        assert_eq!(
            doc["facts"]["requested_by_usernames"],
            serde_json::json!([])
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn one_unresolvable_requester_makes_the_whole_username_list_unknown() {
        let names = usernames(&[("user-1", "operator-one")]);
        let ids = vec!["user-1".to_string(), "user-gone".to_string()];
        let doc = document(&title(Some("user-1")), Some(&ids), &names);

        // A partial list is indistinguishable from a complete one, so it is
        // withheld entirely; the ids stay known for rules that can use them.
        assert!(doc["facts"].get("requested_by_usernames").is_none());
        assert_eq!(
            doc["observations"]["requested_by_usernames"]["status"],
            "unknown"
        );
        assert_eq!(
            doc["observations"]["requested_by_usernames"]["reason"],
            "user_not_found"
        );
        assert_eq!(
            doc["facts"]["requested_by_user_ids"],
            serde_json::json!(["user-1", "user-gone"])
        );
    }

    // ── Watch signals ───────────────────────────────────────────────────────

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_show_has_no_watch_answer_at_all() {
        // No show-level rollup exists, and a silent false here is exactly what
        // would delete a series somebody is halfway through.
        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            let doc = watch_document(
                &faceted_title(Some("user-1"), facet),
                Some(&["user-1".to_string()]),
                &usernames(&[("user-1", "operator-one")]),
                &fresh_context(&["user-1"]),
                Some(&[signal(Some("user-1"), true, "2024-05-01T00:00:00Z")]),
            );

            assert_watch_facts_unknown(&doc, "show_watch_rollup_unavailable");
        }
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn watch_facts_are_unknown_without_a_media_server_connection() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &LifecycleWatchContext {
                freshness: WatchSignalFreshness::Unavailable(
                    unknown_reason::UnknownReason::NoMediaServerConnection,
                ),
                ..Default::default()
            },
            None,
        );

        assert_watch_facts_unknown(&doc, "no_media_server_connection");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn watch_facts_are_unknown_while_a_connection_has_never_swept_cleanly() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &LifecycleWatchContext {
                freshness: WatchSignalFreshness::Unavailable(
                    unknown_reason::UnknownReason::SignalSyncNeverSucceeded,
                ),
                ..Default::default()
            },
            None,
        );

        assert_watch_facts_unknown(&doc, "signal_sync_never_succeeded");
    }

    /// Stale signals are held even when rows exist: the rows may simply be old,
    /// and "watched two days ago, according to a sweep two days old" is not
    /// evidence a deletion may run on.
    #[cfg_attr(unit_test_group = "7", test)]
    fn stale_signals_hold_even_though_rows_exist() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &LifecycleWatchContext {
                freshness: WatchSignalFreshness::Unavailable(
                    unknown_reason::UnknownReason::SignalsStale,
                ),
                ..Default::default()
            },
            Some(&[signal(Some("user-1"), true, "2024-05-01T00:00:00Z")]),
        );

        assert_watch_facts_unknown(&doc, "signals_stale");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_title_nobody_watched_reports_an_empty_watcher_list_and_no_watch_time() {
        // Known-empty, not unknown: the gate passed, so "nobody watched it" is
        // an answer a rule may act on.
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &fresh_context(&[]),
            None,
        );

        assert_eq!(
            doc["facts"]["watched_by_user_ids"],
            serde_json::json!([]),
            "an absent signal row set is a confirmed empty watcher list"
        );
        assert!(doc["facts"].get("last_watched_at").is_none());
        assert_eq!(doc["observations"]["last_watched_at"]["status"], "absent");
        assert_eq!(
            doc["observations"]["last_watched_at"]["reason"],
            "never_watched"
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn watchers_are_deduplicated_sorted_and_dated_by_the_latest_play() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &fresh_context(&[]),
            Some(&[
                signal(Some("viewer-two"), true, "2024-05-01T00:00:00Z"),
                signal(Some("operator-one"), true, "2024-06-01T00:00:00Z"),
                signal(Some("viewer-two"), true, "2024-04-01T00:00:00Z"),
            ]),
        );

        assert_eq!(
            doc["facts"]["watched_by_user_ids"],
            serde_json::json!(["operator-one", "viewer-two"])
        );
        assert_eq!(
            doc["facts"]["last_watched_at"], "2024-06-01T00:00:00+00:00",
            "the newest play is the one a rule ages against"
        );
    }

    /// The roster and the gate both drop a disabled connection, so its rows
    /// must not keep answering for it: a play left behind by a server the
    /// operator turned off would otherwise hold a title a "delete if nobody
    /// watched it" rule has already stopped observing.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_row_from_a_connection_this_run_does_not_observe_is_not_a_watcher() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &fresh_context(&[]),
            Some(&[
                signal_from(
                    "connection-retired",
                    Some("viewer-two"),
                    true,
                    "2024-05-01T00:00:00Z",
                ),
                signal_from("connection-retired", None, true, "2024-05-02T00:00:00Z"),
            ]),
        );

        assert_eq!(
            doc["facts"]["watched_by_user_ids"],
            serde_json::json!([]),
            "a disabled connection's leftover play is not part of this run's watch picture"
        );
        assert_eq!(
            doc["observations"]["last_watched_at"]["reason"], "never_watched",
            "and it carries no watch time either"
        );
        assert!(
            doc["facts"].get("watched_by_user_ids").is_some(),
            "the unnamed watcher on a connection this run does not observe does not \
             make the watcher set unknown"
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unplayed_row_is_not_a_watcher() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &fresh_context(&[]),
            Some(&[signal(Some("viewer-two"), false, "2024-05-01T00:00:00Z")]),
        );

        assert_eq!(doc["facts"]["watched_by_user_ids"], serde_json::json!([]));
        assert_eq!(
            doc["observations"]["last_watched_at"]["reason"], "never_watched",
            "a row that was never played carries no watch time"
        );
    }

    /// Participants are verified links, so this should not happen — but a
    /// watcher Scryer cannot name has to fail closed rather than disappear from
    /// the list and make it look shorter than it is.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unattributable_play_makes_the_watcher_set_unknown() {
        let doc = watch_document(
            &title(Some("user-1")),
            Some(&["user-1".to_string()]),
            &usernames(&[("user-1", "operator-one")]),
            &fresh_context(&["user-1"]),
            Some(&[
                signal(Some("user-1"), true, "2024-05-01T00:00:00Z"),
                signal(None, true, "2024-05-02T00:00:00Z"),
            ]),
        );

        for fact in [
            "watched_by_user_ids",
            "watched_by_usernames",
            "watched_by_users",
            "watched_by_any_requester",
            "watched_by_all_requesters",
        ] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"], "signal_identity_missing",
                "{fact}"
            );
        }
        // The anonymous aggregate is still answerable: something was played,
        // and when is not a question about who.
        assert_eq!(doc["facts"]["last_watched_at"], "2024-05-02T00:00:00+00:00");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unrequested_title_has_no_requester_rollup_to_report() {
        for requesters in [None, Some(&[] as &[String])] {
            let doc = watch_document(
                &title(Some("user-1")),
                requesters,
                &usernames(&[]),
                &fresh_context(&[]),
                Some(&[signal(Some("viewer-two"), true, "2024-05-01T00:00:00Z")]),
            );

            // Absent, not a vacuous true: "all of nobody watched it" would
            // otherwise match every unrequested title in the library.
            for fact in ["watched_by_any_requester", "watched_by_all_requesters"] {
                assert!(doc["facts"].get(fact).is_none(), "{fact}");
                assert_eq!(doc["observations"][fact]["status"], "absent", "{fact}");
                assert_eq!(
                    doc["observations"][fact]["reason"], "title_not_requested",
                    "{fact}"
                );
            }
        }
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unlinked_requester_holds_both_rollups() {
        let doc = watch_document(
            &title(Some("user-1")),
            Some(&["user-1".to_string(), "user-2".to_string()]),
            &usernames(&[("user-1", "operator-one"), ("user-2", "viewer-two")]),
            // user-2 never linked an account, so Scryer never sees their plays.
            &fresh_context(&["user-1"]),
            Some(&[signal(Some("user-1"), true, "2024-05-01T00:00:00Z")]),
        );

        for fact in ["watched_by_any_requester", "watched_by_all_requesters"] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][fact]["status"], "unknown", "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"], "requester_not_linked",
                "{fact}"
            );
        }
        // The watcher list itself is unaffected: it reports who Scryer saw.
        assert_eq!(
            doc["facts"]["watched_by_user_ids"],
            serde_json::json!(["user-1"])
        );
    }

    /// A requester whose link no sweep has read yet is linked, so
    /// `requester_not_linked` would misdescribe them; their plays are simply
    /// not read yet, and both rollups hold under their own reason.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_requester_whose_link_is_not_yet_swept_holds_both_rollups() {
        let mut context = fresh_context(&["user-1"]);
        context.unswept_user_ids.insert("user-2".to_string());
        let doc = watch_document(
            &title(Some("user-1")),
            Some(&["user-1".to_string(), "user-2".to_string()]),
            &usernames(&[("user-1", "operator-one"), ("user-2", "viewer-two")]),
            &context,
            Some(&[signal(Some("user-1"), true, "2024-05-01T00:00:00Z")]),
        );

        for fact in ["watched_by_any_requester", "watched_by_all_requesters"] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][fact]["status"], "unknown", "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"],
                unknown_reason::UnknownReason::RequesterNotYetSwept.code(),
                "{fact}"
            );
        }
    }

    /// Not being linked at all is the more fundamental gap, so it wins over a
    /// second requester who is merely waiting for a sweep.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unlinked_requester_outranks_one_not_yet_swept() {
        let mut context = fresh_context(&["user-1"]);
        context.unswept_user_ids.insert("user-2".to_string());
        let doc = watch_document(
            &title(Some("user-1")),
            Some(&["user-2".to_string(), "user-3".to_string()]),
            &usernames(&[("user-2", "viewer-two"), ("user-3", "viewer-three")]),
            &context,
            None,
        );

        assert_eq!(
            doc["observations"]["watched_by_any_requester"]["reason"],
            unknown_reason::UnknownReason::RequesterNotLinked.code()
        );
    }

    /// A played movie whose play carries no time was watched: the last-watched
    /// fact must hold, never read as "never watched".
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_played_movie_without_a_play_time_holds_last_watched_at() {
        let mut untimed = signal(Some("user-1"), true, "2024-05-01T00:00:00Z");
        untimed.last_played_at = None;
        for signals in [
            vec![untimed.clone()],
            vec![
                untimed.clone(),
                signal(Some("user-2"), true, "2024-04-01T00:00:00Z"),
            ],
        ] {
            let doc = watch_document(
                &title(Some("user-1")),
                None,
                &usernames(&[("user-1", "operator-one"), ("user-2", "viewer-two")]),
                &fresh_context(&["user-1", "user-2"]),
                Some(&signals),
            );
            assert!(doc["facts"].get("last_watched_at").is_none());
            assert_eq!(doc["observations"]["last_watched_at"]["status"], "unknown");
            assert_eq!(
                doc["observations"]["last_watched_at"]["reason"],
                unknown_reason::UnknownReason::PlayTimeMissing.code()
            );
            // Who watched it is still known.
            assert!(
                doc["facts"]["watched_by_user_ids"]
                    .as_array()
                    .is_some_and(|ids| ids.iter().any(|id| id == "user-1"))
            );
        }
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn unknown_reason_codes_are_distinct_lowercase_and_complete() {
        let mut seen = HashSet::new();
        for code in unknown_reason::UnknownReason::CODES {
            assert!(seen.insert(*code), "duplicate unknown reason {code}");
            assert!(
                !code.is_empty()
                    && code
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                "unknown reason {code} is not lowercase snake case"
            );
        }
        for code in [
            unknown_reason::UnknownReason::ParticipantsNotYetSwept.code(),
            unknown_reason::UnknownReason::RequesterNotYetSwept.code(),
            unknown_reason::UnknownReason::NoLinkedParticipants.code(),
            unknown_reason::UnknownReason::RequesterNotLinked.code(),
        ] {
            assert!(
                unknown_reason::UnknownReason::CODES.contains(&code),
                "{code} missing from ALL"
            );
        }
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn one_of_two_linked_requesters_watching_is_any_but_not_all() {
        let doc = watch_document(
            &title(Some("user-1")),
            Some(&["user-1".to_string(), "user-2".to_string()]),
            &usernames(&[("user-1", "operator-one"), ("user-2", "viewer-two")]),
            &fresh_context(&["user-1", "user-2"]),
            Some(&[signal(Some("user-1"), true, "2024-05-01T00:00:00Z")]),
        );

        assert_eq!(doc["facts"]["watched_by_any_requester"], true);
        assert_eq!(doc["facts"]["watched_by_all_requesters"], false);
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn every_linked_requester_watching_satisfies_both_rollups() {
        let doc = watch_document(
            &title(Some("user-1")),
            Some(&["user-1".to_string(), "user-2".to_string()]),
            &usernames(&[("user-1", "operator-one"), ("user-2", "viewer-two")]),
            &fresh_context(&["user-1", "user-2"]),
            Some(&[
                signal(Some("user-1"), true, "2024-05-01T00:00:00Z"),
                signal(Some("user-2"), true, "2024-05-03T00:00:00Z"),
            ]),
        );

        assert_eq!(doc["facts"]["watched_by_any_requester"], true);
        assert_eq!(doc["facts"]["watched_by_all_requesters"], true);
    }

    /// A watcher who is not a requester counts towards nothing on the rollups:
    /// the rollups are about the people who asked for the title.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_non_requester_watching_does_not_satisfy_the_requester_rollups() {
        let doc = watch_document(
            &title(Some("user-1")),
            Some(&["user-1".to_string()]),
            &usernames(&[("user-1", "operator-one")]),
            &fresh_context(&["user-1"]),
            Some(&[signal(Some("user-9"), true, "2024-05-01T00:00:00Z")]),
        );

        assert_eq!(doc["facts"]["watched_by_any_requester"], false);
        assert_eq!(doc["facts"]["watched_by_all_requesters"], false);
    }

    // ── Lifecycle claims (spec 0003 FR-043) ─────────────────────────────────

    fn claim(id: &str, state: LifecycleClaimState, expires_at: Option<&str>) -> LifecycleClaim {
        LifecycleClaim {
            id: id.to_string(),
            title_id: "title-1".to_string(),
            library_id: "library-1".to_string(),
            producer: scryer_domain::LifecycleClaimProducer::RequestLease,
            producer_ref: Some(format!("request-{id}")),
            kind: scryer_domain::LifecycleClaimKind::RetainUntil,
            state,
            duration_days: Some(30),
            starts_at: None,
            expires_at: expires_at.map(instant),
            created_by: None,
            created_at: instant("2024-01-01T00:00:00Z"),
            updated_at: instant("2024-01-01T00:00:00Z"),
            released_reason: None,
        }
    }

    fn instant(value: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(value)
            .expect("fixture timestamp parses")
            .with_timezone(&Utc)
    }

    const CLAIM_FACTS: [&str; 3] = [
        "request_lease_state",
        "request_lease_expires_at",
        "active_retention_claims",
    ];

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_title_with_no_claims_reports_no_lease() {
        let doc = claim_document(instant("2024-06-01T00:00:00Z"), &title(None), &[], true);

        assert_eq!(doc["facts"]["request_lease_state"], "none");
        assert_eq!(doc["facts"]["active_retention_claims"], 0);
        // Absent, not unknown: the store answered, and the answer is that
        // nothing is holding this title, which a rule may act on with `not`.
        assert!(doc["facts"].get("request_lease_expires_at").is_none());
        assert_eq!(
            doc["observations"]["request_lease_expires_at"]["status"],
            "absent"
        );
        assert_eq!(
            doc["observations"]["request_lease_expires_at"]["reason"],
            unknown_reason::UnknownReason::NoLiveLease.code()
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_dormant_lease_reports_dormant_and_counts_as_live() {
        let doc = claim_document(
            instant("2024-06-01T00:00:00Z"),
            &title(None),
            &[claim("claim-1", LifecycleClaimState::Dormant, None)],
            true,
        );

        assert_eq!(doc["facts"]["request_lease_state"], "dormant");
        assert_eq!(doc["facts"]["active_retention_claims"], 1);
        assert!(doc["facts"].get("request_lease_expires_at").is_none());
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_active_lease_reports_active_and_its_expiry() {
        let doc = claim_document(
            instant("2024-06-01T00:00:00Z"),
            &title(None),
            &[claim(
                "claim-1",
                LifecycleClaimState::Active,
                Some("2024-07-01T00:00:00Z"),
            )],
            true,
        );

        assert_eq!(doc["facts"]["request_lease_state"], "active");
        assert_eq!(doc["facts"]["active_retention_claims"], 1);
        assert_eq!(
            doc["facts"]["request_lease_expires_at"],
            instant("2024-07-01T00:00:00Z").to_rfc3339()
        );
    }

    /// The sweep runs every eight hours; the clock does not wait for it.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_active_lease_past_its_window_reads_expired_before_the_sweep() {
        let doc = claim_document(
            instant("2024-08-01T00:00:00Z"),
            &title(None),
            &[claim(
                "claim-1",
                LifecycleClaimState::Active,
                Some("2024-07-01T00:00:00Z"),
            )],
            true,
        );

        assert_eq!(doc["facts"]["request_lease_state"], "expired");
        assert_eq!(doc["facts"]["active_retention_claims"], 0);
        assert!(doc["facts"].get("request_lease_expires_at").is_none());
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn two_live_leases_report_the_latest_expiry_and_both_counts() {
        let doc = claim_document(
            instant("2024-06-01T00:00:00Z"),
            &title(None),
            &[
                claim(
                    "claim-1",
                    LifecycleClaimState::Active,
                    Some("2024-07-01T00:00:00Z"),
                ),
                claim(
                    "claim-2",
                    LifecycleClaimState::Active,
                    Some("2024-09-01T00:00:00Z"),
                ),
            ],
            true,
        );

        assert_eq!(doc["facts"]["request_lease_state"], "active");
        assert_eq!(doc["facts"]["active_retention_claims"], 2);
        assert_eq!(
            doc["facts"]["request_lease_expires_at"],
            instant("2024-09-01T00:00:00Z").to_rfc3339(),
            "the title is held until the last lease on it lapses"
        );
    }

    /// `active` is the stronger statement, so it wins the aggregate.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_active_lease_beats_a_dormant_one() {
        let doc = claim_document(
            instant("2024-06-01T00:00:00Z"),
            &title(None),
            &[
                claim("claim-1", LifecycleClaimState::Dormant, None),
                claim(
                    "claim-2",
                    LifecycleClaimState::Active,
                    Some("2024-07-01T00:00:00Z"),
                ),
            ],
            true,
        );

        assert_eq!(doc["facts"]["request_lease_state"], "active");
        assert_eq!(doc["facts"]["active_retention_claims"], 2);
    }

    /// The whole point of the gate: "Scryer cannot see claims" must never read
    /// as "there are no claims".
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unreadable_claim_store_makes_every_claim_fact_unknown() {
        let doc = claim_document(instant("2024-06-01T00:00:00Z"), &title(None), &[], false);

        for fact in CLAIM_FACTS {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][fact]["status"], "unknown", "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"],
                unknown_reason::UnknownReason::ClaimStoreUnreadable.code(),
                "{fact}"
            );
        }
    }

    /// `input.facts.tags` is the rule author's tag vocabulary, and reserved
    /// `scryer:` entries are settings that happen to share the storage. A rule
    /// must never be able to read a quality profile or a monitor type through a
    /// fact named "tags", and the structured entries must not push the user's
    /// own labels around either.
    #[cfg_attr(unit_test_group = "7", test)]
    fn structured_settings_entries_never_appear_in_the_tags_fact() {
        let mut subject = title(Some("user-1"));
        subject.assign_from_tag_bag(&[
            "scryer:quality-profile:profile-one".to_string(),
            "keep".to_string(),
            "scryer:monitor-type:all".to_string(),
            "needs review".to_string(),
        ]);

        let doc = document(&subject, None, &usernames(&[]));

        assert_eq!(
            doc["facts"]["tags"],
            serde_json::json!(["keep", "needs review"])
        );
        // The settings themselves are still readable through the fact that
        // exists for them, so nothing is lost by filtering the bag.
        assert_eq!(doc["facts"]["quality_profile_id"], "profile-one");
    }

    /// A title that inherits its quality profile reports no profile id. Rows
    /// written before the split stored the inherit choice as the literal
    /// `__inherit__`, which the fact used to report as if it were a profile.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_inherited_quality_profile_is_not_reported_as_a_profile_id() {
        let mut subject = title(Some("user-1"));
        subject.assign_from_tag_bag(&["scryer:quality-profile:__inherit__".to_string()]);
        let doc = document(&subject, None, &usernames(&[]));
        assert_ne!(doc["facts"]["quality_profile_id"], "__inherit__");
        assert!(title_quality_profile_id(&subject).is_none());

        subject.options.quality_profile_id = Some("__inherit__".to_string());
        assert!(
            title_quality_profile_id(&subject).is_none(),
            "an inherit choice that reached the row unparsed is still no profile"
        );
    }

    /// A title carrying settings and no user labels reports an empty list, not
    /// a hold: "this title has no tags" is a confirmed answer.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_title_with_only_structured_entries_reports_an_empty_tags_fact() {
        let mut subject = title(Some("user-1"));
        subject.assign_from_tag_bag(&["scryer:monitor-specials:false".to_string()]);

        let doc = document(&subject, None, &usernames(&[]));

        assert_eq!(doc["facts"]["tags"], serde_json::json!([]));
    }

    fn scoped_season(dates: &[Option<&str>]) -> super::super::subjects::LifecycleSubject {
        use scryer_domain::{Episode, EpisodeType, LifecycleRuleSubjectKind};
        super::super::subjects::LifecycleSubject {
            kind: LifecycleRuleSubjectKind::Season,
            id: "season-1".into(),
            collection: None,
            files: vec![],
            episode_file_count: 0,
            episode_file_count_unresolved: false,
            ambiguous_files: false,
            inventory: None,
            monitored: true,
            label: "Season 1".into(),
            episodes: dates
                .iter()
                .enumerate()
                .map(|(index, date)| Episode {
                    layout: None,
                    id: format!("episode-{index}"),
                    title_id: "title-1".into(),
                    collection_id: Some("season-1".into()),
                    episode_type: EpisodeType::Standard,
                    episode_number: Some(index.to_string()),
                    season_number: Some("1".into()),
                    episode_label: None,
                    title: None,
                    air_date: date.map(str::to_string),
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
                })
                .collect(),
        }
    }

    fn episode_signal(episode: usize, user: Option<&str>, played: bool) -> UserMediaSignal {
        let mut row = signal(user, played, "2026-01-03T12:00:00Z");
        row.scryer_episode_id = Some(format!("episode-{episode}"));
        row.kind = scryer_domain::MediaServerSignalKind::Episode;
        row
    }

    fn scoped_title(dates: &[Option<&str>]) -> super::super::subjects::LifecycleSubject {
        let mut subject = scoped_season(dates);
        subject.kind = scryer_domain::LifecycleRuleSubjectKind::Title;
        subject.id = "title-1".into();
        subject.label = "Title 1".into();
        subject
    }

    /// Which facts a movie answers and a show leaves to its episodes, and the
    /// other way round. A rule that deletes reads these.
    #[cfg_attr(unit_test_group = "7", test)]
    fn each_facet_answers_the_same_facts_it_always_did() {
        for (facet, movie) in [
            (MediaFacet::Movie, true),
            (MediaFacet::Series, false),
            (MediaFacet::Anime, false),
        ] {
            let mut title = faceted_title(None, facet.clone());
            title.content_status = Some("Ended".into());
            title.first_aired = Some("2001-02-03".into());
            title.digital_release_date = Some("2001-02-03".into());
            let context = fresh_context(&["alice"]);
            let doc = watch_document(&title, None, &HashMap::new(), &context, Some(&[]));
            for (fact, of_movie, of_show) in [
                ("series_status", "absent", "known"),
                ("first_aired", "absent", "known"),
                ("release_date", "known", "absent"),
                ("episode_count", "absent", "unknown"),
                ("season_count", "absent", "unknown"),
                ("series_movies", "absent", "known"),
                ("play_count_total", "known", "unknown"),
                ("watched_by_user_ids", "known", "unknown"),
                ("season_progress", "absent", "unknown"),
            ] {
                assert_eq!(
                    doc["observations"][fact]["status"],
                    if movie { of_movie } else { of_show },
                    "{facet:?} {fact}"
                );
            }

            let usernames = HashMap::new();
            let watch = LifecycleTitleWatch {
                context: &context,
                signals: Some(&[]),
                audience: None,
            };
            let scoped = build_subject_input(
                Utc::now(),
                &title,
                &library(),
                &scoped_title(&[Some("2001-02-03")]),
                LifecycleTitlePeople {
                    requester_user_ids: None,
                    requested_at: None,
                    usernames: &usernames,
                },
                watch,
                LifecycleTitleClaims::none(),
                &[],
            );
            let scoped = serde_json::to_value(scoped).expect("input serializes");
            assert_eq!(
                scoped["observations"]["episode_count"]["status"],
                if movie { "absent" } else { "known" },
                "{facet:?}"
            );
        }
    }

    /// The per-episode pass reads the signal rows a second time, so it has to
    /// apply the same roster as the title pass: a play a since-disabled
    /// connection left behind for an episode is not this run's evidence, and
    /// with nothing else on record the episode is unwatched, not complete.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_retired_connections_episode_play_does_not_complete_a_season() {
        let subject = scoped_season(&[Some("2024-01-01")]);
        let context = fresh_context(&["alice"]);
        let mut retired = episode_signal(0, Some("alice"), true);
        retired.connection_id = "connection-retired".to_string();

        let observed = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(Some(&["alice".to_string()])),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&[retired]),
                audience: None,
            },
        );
        assert_matches!(
            observed.watched_by_user_ids,
            Observation::Known { ref value, .. } if value.is_empty(),
            "a disabled connection's row is not evidence for this run: {:?}",
            observed.watched_by_user_ids
        );
    }

    /// Sync reads every played item, so once the watch gate is fresh an aired
    /// episode with no row is unwatched: it breaks completion instead of
    /// holding the whole season as unknown.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_aired_episode_with_no_row_is_unwatched() {
        let subject = scoped_season(&[Some("2024-01-01"), Some("2024-01-02")]);
        let context = fresh_context(&["alice"]);
        let requesters = vec!["alice".to_string()];

        let observed = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(Some(&requesters)),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&[episode_signal(0, Some("alice"), true)]),
                audience: None,
            },
        );
        assert_matches!(
            observed.watched_by_user_ids,
            Observation::Known { ref value, .. } if value.is_empty(),
            "alice has not watched the second episode: {:?}",
            observed.watched_by_user_ids
        );
        assert_matches!(
            observed.watched_by_all_requesters,
            Observation::Known { value: false, .. },
            "{:?}",
            observed.watched_by_all_requesters
        );
        assert_matches!(
            observed.last_watched_at,
            Observation::Known { .. },
            "the first episode's play still dates the season: {:?}",
            observed.last_watched_at
        );

        let mut episode = scoped_season(&[Some("2024-01-02")]);
        episode.kind = scryer_domain::LifecycleRuleSubjectKind::Episode;
        let observed = scoped_watch_observations(
            Utc::now(),
            &episode,
            people_without_names(Some(&requesters)),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&[]),
                audience: None,
            },
        );
        assert_matches!(
            observed.watched_by_user_ids,
            Observation::Known { ref value, .. } if value.is_empty(),
            "{:?}",
            observed.watched_by_user_ids
        );
        assert_matches!(
            observed.last_watched_at,
            Observation::Absent { ref reason, .. }
                if reason.as_deref() == Some(unknown_reason::UnknownReason::NeverWatched.code()),
            "an episode nobody played was never watched: {:?}",
            observed.last_watched_at
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn whole_show_watch_completion_requires_one_person_for_every_aired_episode() {
        let mut subject =
            scoped_title(&[Some("2024-01-01"), Some("2024-01-02"), Some("2099-01-01")]);
        // The whole-show inventory intentionally has no files. Aired specials
        // still participate in completion; future episodes do not.
        subject.episodes[1].episode_type = scryer_domain::EpisodeType::Special;
        let context = fresh_context(&["alice", "bob"]);
        let requesters = vec!["alice".to_string()];
        let mut signals = vec![
            episode_signal(0, Some("alice"), true),
            episode_signal(1, Some("bob"), true),
        ];

        let incomplete = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(Some(&requesters)),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            incomplete.watched_by_user_ids,
            Observation::Known { value, .. } if value.is_empty()
        );
        assert_matches!(
            incomplete.watched_by_all_requesters,
            Observation::Known { value: false, .. }
        );

        signals.push(episode_signal(1, Some("alice"), true));
        let complete = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(Some(&requesters)),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            complete.watched_by_user_ids,
            Observation::Known { value, .. } if value == vec!["alice"]
        );
        assert_matches!(
            complete.watched_by_all_requesters,
            Observation::Known { value: true, .. }
        );

        let mut show = faceted_title(Some("alice"), MediaFacet::Series);
        show.created_at = instant("2020-01-01T00:00:00Z");
        let input = build_subject_input(
            Utc::now(),
            &show,
            &library(),
            &subject,
            LifecycleTitlePeople {
                requester_user_ids: Some(&requesters),
                requested_at: None,
                usernames: &usernames(&[("alice", "Alice")]),
            },
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
            LifecycleTitleClaims::none(),
            &[],
        );
        assert_matches!(
            input.facts.episode_count,
            Observation::Known { value: 3, .. }
        );
        assert_matches!(
            input.facts.episode_file_count,
            Observation::Known { value: 0, .. }
        );
        assert_matches!(
            input.facts.watched_by_all_requesters,
            Observation::Known { value: true, .. }
        );
        assert_matches!(
            input.facts.added_at,
            Observation::Known { value, .. } if value == "2020-01-01T00:00:00+00:00"
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn whole_show_watch_completion_holds_for_an_unresolved_aired_inventory() {
        let subject = scoped_title(&[Some("2024-01-01"), None]);
        let context = fresh_context(&["alice"]);
        let signals = vec![episode_signal(0, Some("alice"), true)];

        let facts = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            facts.watched_by_user_ids,
            Observation::Unknown { reason, .. }
                if reason == unknown_reason::UnknownReason::EpisodeAirDateUnresolved.code()
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn lifecycle_scope_watch_completion_intersects_people_including_missing_files() {
        let subject = scoped_season(&[Some("2026-01-01"), Some("2026-01-02"), Some("2099-01-01")]);
        let context = fresh_context(&["alice", "bob"]);
        let requesters = vec!["alice".into()];
        let mut signals = vec![
            episode_signal(0, Some("alice"), true),
            episode_signal(1, Some("bob"), true),
        ];
        let facts = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(Some(&requesters)),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            facts.watched_by_user_ids, Observation::Known { value, .. } if value.is_empty()
        );
        assert_matches!(
            facts.watched_by_any_requester,
            Observation::Known { value: false, .. }
        );
        signals.push(episode_signal(1, Some("alice"), true));
        let facts = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(Some(&requesters)),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            facts.watched_by_user_ids, Observation::Known { value, .. } if value == vec!["alice"]
        );
        assert_matches!(
            facts.watched_by_all_requesters,
            Observation::Known { value: true, .. }
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn lifecycle_scope_watch_unknown_is_distinct_from_unplayed_and_empty_seasons() {
        let mut subject = scoped_season(&[Some("2026-01-01")]);
        let context = fresh_context(&["alice"]);
        // No rows at all for the title, behind a fresh gate, is a confirmed
        // "nobody watched it", the same as for a movie.
        let no_rows = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: None,
                audience: None,
            },
        );
        assert_matches!(
            no_rows.watched_by_user_ids,
            Observation::Known { ref value, .. } if value.is_empty()
        );
        let signals = vec![episode_signal(0, Some("alice"), false)];
        let confirmed = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            confirmed.watched_by_user_ids, Observation::Known { value, .. } if value.is_empty()
        );
        subject.episodes[0].air_date = None;
        let unknown = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(unknown.watched_by_user_ids, Observation::Unknown { .. });
        subject.episodes.clear();
        let empty = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            empty.watched_by_all_requesters,
            Observation::Known { value: false, .. }
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn lifecycle_scope_episode_watch_rejects_stale_and_unattributed_signals() {
        let mut subject = scoped_season(&[None]);
        subject.kind = scryer_domain::LifecycleRuleSubjectKind::Episode;
        let signals = vec![episode_signal(0, None, true)];
        let fresh = fresh_context(&["alice"]);
        let unknown = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &fresh,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(unknown.watched_by_user_ids, Observation::Unknown { .. });
        let stale = LifecycleWatchContext::default();
        let signals = vec![episode_signal(0, Some("alice"), true)];
        let unknown = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &stale,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(unknown.watched_by_user_ids, Observation::Unknown { .. });
        let known = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &fresh,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            known.watched_by_user_ids, Observation::Known { value, .. } if value == vec!["alice"]
        );
    }

    fn audience_row(
        connection_id: &str,
        account: &str,
        episode: Option<usize>,
        watched_at: Option<&str>,
    ) -> AudiencePlay {
        AudiencePlay {
            connection_id: connection_id.to_string(),
            external_account_id: account.to_string(),
            provider_item_id: format!("item-{account}-{episode:?}"),
            kind: if episode.is_some() {
                scryer_domain::MediaServerSignalKind::Episode
            } else {
                scryer_domain::MediaServerSignalKind::Movie
            },
            scryer_title_id: Some("title-1".to_string()),
            scryer_episode_id: episode.map(|index| format!("episode-{index}")),
            play_count: 1,
            last_played_at: watched_at.map(|at| {
                DateTime::parse_from_rfc3339(at)
                    .expect("fixture timestamp parses")
                    .with_timezone(&Utc)
            }),
        }
    }

    fn audience_document(
        context: &LifecycleWatchContext,
        signals: Option<&[UserMediaSignal]>,
        audience: Option<&[AudiencePlay]>,
    ) -> serde_json::Value {
        let usernames = HashMap::new();
        let input = build_title_input(
            Utc::now(),
            &title(None),
            &library(),
            &[],
            LifecycleTitlePeople {
                requester_user_ids: None,
                requested_at: None,
                usernames: &usernames,
            },
            LifecycleTitleWatch {
                context,
                signals,
                audience,
            },
            LifecycleTitleClaims::none(),
            &[],
        );
        serde_json::to_value(input).expect("input serializes")
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_play_by_an_unlinked_account_counts_for_anyone_but_names_nobody() {
        let context = fresh_context(&["alice"]);
        let linked = [signal(Some("alice"), true, "2024-05-01T00:00:00Z")];
        let audience = [audience_row(
            ENABLED_CONNECTION,
            "account-unlinked",
            None,
            Some("2024-06-01T00:00:00Z"),
        )];

        let doc = audience_document(&context, Some(&linked), Some(&audience));

        assert_eq!(doc["facts"]["watched_by_anyone"], true);
        assert_eq!(
            doc["facts"]["last_watched_by_anyone_at"],
            "2024-06-01T00:00:00+00:00"
        );
        // The person-targeted facts still answer from linked plays alone.
        assert_eq!(
            doc["facts"]["watched_by_user_ids"],
            serde_json::json!(["alice"])
        );
        assert_eq!(doc["facts"]["last_watched_at"], "2024-05-01T00:00:00+00:00");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn nobody_having_played_it_is_a_known_false_and_an_absent_time() {
        let doc = audience_document(&fresh_context(&["alice"]), None, None);

        assert_eq!(doc["facts"]["watched_by_anyone"], false);
        assert!(doc["facts"].get("last_watched_by_anyone_at").is_none());
        assert_eq!(
            doc["observations"]["last_watched_by_anyone_at"]["status"],
            "absent"
        );
        assert_eq!(
            doc["observations"]["last_watched_by_anyone_at"]["reason"],
            unknown_reason::UnknownReason::NeverWatched.code()
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unread_audience_makes_only_the_anonymous_pair_unknown() {
        let context = LifecycleWatchContext {
            audience: WatchSignalFreshness::Unavailable(
                unknown_reason::UnknownReason::AudienceNotRead,
            ),
            ..fresh_context(&["alice"])
        };
        let linked = [signal(Some("alice"), true, "2024-05-01T00:00:00Z")];

        let doc = audience_document(&context, Some(&linked), None);

        for fact in ["watched_by_anyone", "last_watched_by_anyone_at"] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][fact]["status"], "unknown", "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"],
                unknown_reason::UnknownReason::AudienceNotRead.code(),
                "{fact}"
            );
        }
        assert_eq!(
            doc["facts"]["watched_by_user_ids"],
            serde_json::json!(["alice"])
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_closed_watch_gate_reports_its_own_reason_for_the_anonymous_pair() {
        let context = LifecycleWatchContext {
            freshness: WatchSignalFreshness::Unavailable(
                unknown_reason::UnknownReason::SignalsStale,
            ),
            ..fresh_context(&["alice"])
        };
        let doc = audience_document(&context, None, None);
        assert_watch_facts_unknown(&doc, unknown_reason::UnknownReason::SignalsStale.code());
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_untimed_audience_play_still_counts_but_hides_the_latest_time() {
        let audience = [audience_row(
            ENABLED_CONNECTION,
            "account-unlinked",
            None,
            None,
        )];

        let doc = audience_document(&fresh_context(&["alice"]), None, Some(&audience));

        assert_eq!(doc["facts"]["watched_by_anyone"], true);
        assert_eq!(
            doc["observations"]["last_watched_by_anyone_at"]["reason"],
            unknown_reason::UnknownReason::PlayTimeMissing.code()
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_audience_play_from_a_disabled_connection_is_not_evidence() {
        let audience = [audience_row(
            "connection-retired",
            "account-unlinked",
            None,
            Some("2024-06-01T00:00:00Z"),
        )];

        let doc = audience_document(&fresh_context(&["alice"]), None, Some(&audience));

        assert_eq!(doc["facts"]["watched_by_anyone"], false);
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_season_was_watched_by_anyone_when_any_aired_episode_was_played() {
        let subject = scoped_season(&[Some("2024-01-01"), Some("2024-01-02"), Some("2099-01-01")]);
        let context = fresh_context(&["alice"]);
        // Episode 0 has only an unplayed linked row; episode 1 an unlinked
        // play; episode 2 has not aired, so a play recorded for it is not in
        // the rollup.
        let signals = [episode_signal(0, Some("alice"), false)];
        let aired_play = audience_row(
            ENABLED_CONNECTION,
            "account-unlinked",
            Some(1),
            Some("2024-02-01T00:00:00Z"),
        );
        let unaired_play = audience_row(
            ENABLED_CONNECTION,
            "account-unlinked",
            Some(2),
            Some("2024-03-01T00:00:00Z"),
        );

        let observed = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: Some(&[aired_play, unaired_play.clone()]),
            },
        );
        assert_matches!(
            observed.watched_by_anyone,
            Observation::Known { value: true, .. }
        );
        assert_matches!(
            observed.last_watched_by_anyone_at,
            Observation::Known { ref value, .. } if value == "2024-02-01T00:00:00+00:00"
        );

        let only_unaired = scoped_watch_observations(
            Utc::now(),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: Some(&[unaired_play]),
            },
        );
        assert_matches!(
            only_unaired.watched_by_anyone,
            Observation::Known { value: false, .. }
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn stored_title_metadata_becomes_facts() {
        let mut movie = title(None);
        movie.runtime_minutes = Some(118);
        movie.language = Some(" en ".to_string());
        movie.studio = Some("Fixture Studio".to_string());
        movie.country = Some(String::new());
        movie.popularity = Some(12.5);
        movie.created_at = Utc::now() - chrono::Duration::days(40);
        // The title row carries TMDB's primary date; it counts as a known
        // release date alongside the fetched ones.
        movie.digital_release_date = Some("2024-02-10".to_string());
        movie.movie_release_dates = Some(scryer_domain::MovieReleaseDates {
            market: "US".to_string(),
            fetched: true,
            theatrical_dates: vec!["2024-03-08".to_string()],
            digital_dates: vec![],
            physical_dates: vec![],
            any_market_theatrical_dates: vec![],
            any_market_digital_dates: vec!["2024-02-01".to_string()],
            any_market_physical_dates: vec![],
            any_market_home_dates_unusable: false,
        });
        let doc = document(&movie, None, &HashMap::new());
        let facts = &doc["facts"];
        assert_eq!(facts["runtime_minutes"], 118);
        assert_eq!(facts["original_language"], "en");
        assert_eq!(facts["studio"], "Fixture Studio");
        assert_eq!(doc["observations"]["country"]["status"], "absent");
        assert_eq!(facts["popularity"], 12.5);
        assert_eq!(facts["days_since_added"], 40);
        assert_eq!(
            facts["release_date"], "2024-02-01",
            "the earliest known date of any kind and market"
        );
        for retired in [
            "theatrical_release_date",
            "digital_release_date",
            "physical_release_date",
        ] {
            assert_eq!(
                doc["observations"][retired]["reason"],
                unknown_reason::UnknownReason::FactRetired.code(),
                "{retired} holds a saved rule instead of reading as missing"
            );
            assert!(facts.get(retired).is_none(), "{retired}");
        }
        assert_eq!(
            doc["observations"]["series_status"]["status"], "absent",
            "a movie has no series status"
        );

        movie.movie_release_dates = None;
        let doc = document(&movie, None, &HashMap::new());
        assert_eq!(
            doc["facts"]["release_date"], "2024-02-10",
            "the row's date stands before the release dates are fetched"
        );

        movie.digital_release_date = None;
        let doc = document(&movie, None, &HashMap::new());
        assert_eq!(
            doc["observations"]["release_date"]["reason"],
            unknown_reason::UnknownReason::NotYetCollected.code(),
            "no date and nothing fetched is unknown, not absent"
        );

        movie.movie_release_dates = Some(scryer_domain::MovieReleaseDates {
            market: "US".to_string(),
            fetched: true,
            theatrical_dates: vec![],
            digital_dates: vec![],
            physical_dates: vec![],
            any_market_theatrical_dates: vec![],
            any_market_digital_dates: vec![],
            any_market_physical_dates: vec![],
            any_market_home_dates_unusable: false,
        });
        let doc = document(&movie, None, &HashMap::new());
        assert_eq!(
            doc["observations"]["release_date"]["status"], "absent",
            "fetched dates with none at all have no release date"
        );

        let mut show = faceted_title(None, MediaFacet::Series);
        show.content_status = Some("continuing".to_string());
        show.network = Some("Fixture Network".to_string());
        let doc = document(&show, None, &HashMap::new());
        assert_eq!(doc["facts"]["series_status"], "continuing");
        assert_eq!(doc["facts"]["network"], "Fixture Network");
        assert_eq!(doc["observations"]["release_date"]["status"], "absent");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn play_count_total_sums_every_accounts_plays_behind_the_audience_gate() {
        let mut first = audience_row(ENABLED_CONNECTION, "account-one", None, None);
        first.play_count = 3;
        let second = audience_row(ENABLED_CONNECTION, "account-two", None, None);
        let mut elsewhere = audience_row("connection-disabled", "account-three", None, None);
        elsewhere.play_count = 50;
        let audience = [first, second, elsewhere];
        let context = fresh_context(&["alice"]);

        let doc = audience_document(&context, None, Some(&audience));
        assert_eq!(
            doc["facts"]["play_count_total"], 4,
            "plays on a connection that is not observed do not count"
        );

        let doc = audience_document(&context, None, None);
        assert_eq!(
            doc["facts"]["play_count_total"], 0,
            "no plays is a known zero"
        );

        let unread = LifecycleWatchContext {
            audience: WatchSignalFreshness::Unavailable(
                unknown_reason::UnknownReason::AudienceNotRead,
            ),
            ..fresh_context(&["alice"])
        };
        let doc = audience_document(&unread, None, Some(&audience));
        assert_eq!(
            doc["observations"]["play_count_total"]["reason"],
            unknown_reason::UnknownReason::AudienceNotRead.code()
        );
    }

    fn requested_document(
        requester_user_ids: Option<&[String]>,
        requested_at: Option<DateTime<Utc>>,
    ) -> serde_json::Value {
        let names = usernames(&[]);
        let input = build_title_input(
            instant("2025-06-01T00:00:00Z"),
            &title(Some("user-1")),
            &library(),
            &[],
            LifecycleTitlePeople {
                requester_user_ids,
                requested_at,
                usernames: &names,
            },
            LifecycleTitleWatch {
                context: &LifecycleWatchContext::default(),
                signals: None,
                audience: None,
            },
            LifecycleTitleClaims::none(),
            &[],
        );
        serde_json::to_value(input).expect("input serializes")
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn requested_at_is_the_first_request_time_and_absent_for_an_unrequested_title() {
        let requesters = vec!["user-1".to_string()];
        let requested =
            requested_document(Some(&requesters), Some(instant("2025-02-03T04:05:06Z")));
        assert_eq!(
            requested["facts"]["requested_at"],
            "2025-02-03T04:05:06+00:00"
        );

        let unrequested = requested_document(None, None);
        assert!(unrequested["facts"].get("requested_at").is_none());
        assert_eq!(
            unrequested["observations"]["requested_at"]["status"],
            "absent"
        );
        assert_eq!(
            unrequested["observations"]["requested_at"]["reason"],
            unknown_reason::UnknownReason::TitleNotRequested.code()
        );

        // Requesters without their time is a caller gap, never a made-up time.
        let gap = requested_document(Some(&requesters), None);
        assert!(gap["facts"].get("requested_at").is_none());
        assert_eq!(gap["observations"]["requested_at"]["status"], "unknown");
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn people_from_the_batched_requester_load_carry_the_first_request_time() {
        let requesters = crate::types::TitleRequesters {
            user_ids: vec!["user-1".to_string(), "user-2".to_string()],
            first_requested_at: instant("2025-02-03T04:05:06Z"),
        };
        let names = usernames(&[]);
        let people = LifecycleTitlePeople::from_requesters(Some(&requesters), &names);
        assert_eq!(
            people.requester_user_ids,
            Some(requesters.user_ids.as_slice())
        );
        assert_eq!(people.requested_at, Some(requesters.first_requested_at));

        let none = LifecycleTitlePeople::from_requesters(None, &names);
        assert!(none.requester_user_ids.is_none() && none.requested_at.is_none());
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn watchers_resolve_to_usernames_and_fold_their_plays_across_connections() {
        let mut context = fresh_context(&["viewer-a", "viewer-b"]);
        context
            .enabled_connection_ids
            .insert("connection-2".to_string());
        let mut first = signal(Some("viewer-b"), true, "2024-05-01T00:00:00Z");
        first.play_count = 2;
        let mut second = signal_from(
            "connection-2",
            Some("viewer-b"),
            true,
            "2024-06-01T00:00:00Z",
        );
        second.play_count = 3;
        let mut ignored = signal_from(
            "connection-off",
            Some("viewer-b"),
            true,
            "2024-07-01T00:00:00Z",
        );
        ignored.play_count = 40;
        let other = signal(Some("viewer-a"), true, "2024-04-01T00:00:00Z");

        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[("viewer-a", "sample-alpha"), ("viewer-b", "sample-beta")]),
            &context,
            Some(&[first, second, ignored, other]),
        );

        assert_eq!(
            doc["facts"]["watched_by_usernames"],
            serde_json::json!(["sample-alpha", "sample-beta"])
        );
        assert_eq!(
            doc["facts"]["watched_by_users"],
            serde_json::json!([
                {
                    "user_id": "viewer-a",
                    "username": "sample-alpha",
                    "last_played_at": "2024-04-01T00:00:00+00:00",
                    "play_count": 1
                },
                {
                    "user_id": "viewer-b",
                    "username": "sample-beta",
                    "last_played_at": "2024-06-01T00:00:00+00:00",
                    "play_count": 5
                }
            ])
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn one_unresolvable_watcher_makes_both_named_watch_facts_unknown() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[("viewer-a", "sample-alpha")]),
            &fresh_context(&["viewer-a", "viewer-gone"]),
            Some(&[
                signal(Some("viewer-a"), true, "2024-05-01T00:00:00Z"),
                signal(Some("viewer-gone"), true, "2024-05-02T00:00:00Z"),
            ]),
        );

        for fact in ["watched_by_usernames", "watched_by_users"] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][fact]["status"], "unknown", "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"],
                unknown_reason::UnknownReason::UserNotFound.code(),
                "{fact}"
            );
        }
        assert_eq!(
            doc["facts"]["watched_by_user_ids"],
            serde_json::json!(["viewer-a", "viewer-gone"]),
            "the ids stay known"
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn nobody_watching_is_a_known_empty_list_of_names_and_users() {
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[]),
            &fresh_context(&["viewer-a"]),
            Some(&[signal(Some("viewer-a"), false, "2024-05-01T00:00:00Z")]),
        );
        assert_eq!(doc["facts"]["watched_by_usernames"], serde_json::json!([]));
        assert_eq!(doc["facts"]["watched_by_users"], serde_json::json!([]));
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_watcher_with_an_untimed_play_has_no_latest_play_time() {
        let mut untimed = signal(Some("viewer-a"), true, "2024-05-01T00:00:00Z");
        untimed.last_played_at = None;
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[("viewer-a", "sample-alpha")]),
            &fresh_context(&["viewer-a"]),
            Some(&[
                untimed,
                signal(Some("viewer-a"), true, "2024-04-01T00:00:00Z"),
            ]),
        );
        assert_eq!(
            doc["facts"]["watched_by_users"],
            serde_json::json!([{
                "user_id": "viewer-a",
                "username": "sample-alpha",
                "last_played_at": null,
                "play_count": 2
            }])
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn named_watch_facts_follow_the_watcher_gate() {
        let closed = LifecycleWatchContext {
            freshness: WatchSignalFreshness::Unavailable(
                unknown_reason::UnknownReason::SignalsStale,
            ),
            ..fresh_context(&["viewer-a"])
        };
        let doc = watch_document(
            &title(Some("user-1")),
            None,
            &usernames(&[("viewer-a", "sample-alpha")]),
            &closed,
            Some(&[signal(Some("viewer-a"), true, "2024-05-01T00:00:00Z")]),
        );
        for fact in [
            "watched_by_user_ids",
            "watched_by_usernames",
            "watched_by_users",
        ] {
            assert!(doc["facts"].get(fact).is_none(), "{fact}");
            assert_eq!(
                doc["observations"][fact]["reason"],
                unknown_reason::UnknownReason::SignalsStale.code(),
                "{fact}"
            );
        }

        let show = watch_document(
            &faceted_title(Some("user-1"), MediaFacet::Series),
            None,
            &usernames(&[("viewer-a", "sample-alpha")]),
            &fresh_context(&["viewer-a"]),
            None,
        );
        for fact in ["watched_by_usernames", "watched_by_users"] {
            assert_eq!(
                show["observations"][fact]["reason"],
                unknown_reason::UnknownReason::ShowWatchRollupUnavailable.code(),
                "{fact}"
            );
        }
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_season_names_only_the_people_who_watched_every_aired_episode() {
        let subject = scoped_season(&[Some("2024-01-01"), Some("2024-01-02"), Some("2099-01-01")]);
        let context = fresh_context(&["viewer-a", "viewer-b"]);
        let mut repeat = episode_signal(1, Some("viewer-a"), true);
        repeat.play_count = 4;
        repeat.last_played_at = Some(instant("2026-02-01T00:00:00Z"));
        let signals = vec![
            episode_signal(0, Some("viewer-a"), true),
            repeat,
            episode_signal(1, Some("viewer-b"), true),
            // A future episode is out of scope, so its play counts for nothing.
            episode_signal(2, Some("viewer-a"), true),
        ];
        let names = usernames(&[("viewer-a", "sample-alpha"), ("viewer-b", "sample-beta")]);
        let observed = scoped_watch_observations(
            instant("2025-06-01T00:00:00Z"),
            &subject,
            LifecycleTitlePeople {
                requester_user_ids: None,
                requested_at: None,
                usernames: &names,
            },
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            observed.watched_by_usernames,
            Observation::Known { ref value, .. } if value == &vec!["sample-alpha".to_string()]
        );
        let Observation::Known { value: users, .. } = observed.watched_by_users else {
            panic!("watched_by_users is known: {:?}", observed.watched_by_users);
        };
        assert_eq!(
            users,
            vec![LifecycleWatcherDoc {
                user_id: "viewer-a".to_string(),
                username: "sample-alpha".to_string(),
                last_played_at: Some("2026-02-01T00:00:00+00:00".to_string()),
                play_count: 5,
            }]
        );

        let missing_name = scoped_watch_observations(
            instant("2025-06-01T00:00:00Z"),
            &subject,
            people_without_names(None),
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: None,
            },
        );
        assert_matches!(
            missing_name.watched_by_users,
            Observation::Unknown { ref reason, .. } if reason == unknown_reason::UnknownReason::UserNotFound.code()
        );
    }

    /// A show's plays grouped once give every season and episode the facts a
    /// scan of all the show's plays gives it.
    #[cfg_attr(unit_test_group = "7", test)]
    fn plays_grouped_once_per_title_give_each_subject_the_facts_a_full_scan_does() {
        let title = faceted_title(None, MediaFacet::Series);
        let context = fresh_context(&["alice", "bob"]);
        let names = usernames(&[("alice", "alice-name"), ("bob", "bob-name")]);
        let requesters = vec!["alice".to_string()];
        let people = LifecycleTitlePeople {
            requester_user_ids: Some(&requesters),
            requested_at: None,
            usernames: &names,
        };
        // Twelve episodes in three seasons; the last has not aired.
        let dates: Vec<Option<&str>> = (0..11)
            .map(|_| Some("2024-01-01"))
            .chain([Some("2099-01-01")])
            .collect();
        let all = scoped_title(&dates);
        let mut subjects = vec![all.clone()];
        for season in 0..3 {
            let mut subject = scoped_season(&[]);
            subject.id = format!("season-{season}");
            subject.episodes = all.episodes[season * 4..season * 4 + 4].to_vec();
            subjects.push(subject);
        }
        for episode in &all.episodes {
            let mut subject = scoped_season(&[]);
            subject.kind = scryer_domain::LifecycleRuleSubjectKind::Episode;
            subject.id = episode.id.clone();
            subject.episodes = vec![episode.clone()];
            subjects.push(subject);
        }

        let mut signals = Vec::new();
        for episode in 0..8 {
            signals.push(episode_signal(episode, Some("alice"), true));
        }
        for episode in [0, 1, 2, 3, 5, 9] {
            let mut row = episode_signal(episode, Some("bob"), true);
            row.last_played_at = row
                .last_played_at
                .map(|at| at + chrono::Duration::days(episode as i64));
            signals.push(row);
        }
        // An unplayed row, a play with no time, a play Scryer cannot place,
        // and a play a connection this run does not observe left behind.
        signals.push(episode_signal(8, Some("alice"), false));
        let mut untimed = episode_signal(10, Some("bob"), true);
        untimed.last_played_at = None;
        signals.push(untimed);
        let mut unplaced = episode_signal(0, Some("bob"), true);
        unplaced.scryer_episode_id = None;
        signals.push(unplaced);
        let mut retired = episode_signal(9, Some("alice"), true);
        retired.connection_id = "connection-retired".to_string();
        signals.push(retired);

        let mut audience = Vec::new();
        for (episode, account, count) in [(0, "guest", 3), (0, "kid", 2), (6, "guest", 1)] {
            let mut play = audience_row(
                ENABLED_CONNECTION,
                account,
                Some(episode),
                Some("2026-02-01T00:00:00Z"),
            );
            play.play_count = count;
            audience.push(play);
        }
        let mut negative = audience_row(ENABLED_CONNECTION, "odd", Some(4), None);
        negative.play_count = -5;
        audience.push(negative);
        audience.push(audience_row(
            "connection-retired",
            "guest",
            Some(7),
            Some("2026-03-01T00:00:00Z"),
        ));
        audience.push(audience_row(
            ENABLED_CONNECTION,
            "guest",
            None,
            Some("2026-03-01T00:00:00Z"),
        ));

        let watch = LifecycleTitleWatch {
            context: &context,
            signals: Some(&signals),
            audience: Some(&audience),
        };
        let grouped = LifecycleEpisodeWatchIndex::new(watch);
        let evaluation_time = Utc::now();
        let mut play_counts = Vec::new();
        for subject in &subjects {
            let build = |by_episode| {
                serde_json::to_value(build_subject_input_with_episode_watch(
                    evaluation_time,
                    &title,
                    &library(),
                    subject,
                    people,
                    watch,
                    by_episode,
                    LifecycleTitleClaims::none(),
                    &[],
                    None,
                ))
                .expect("input serializes")
            };
            let shared = build(Some(&grouped));
            assert_eq!(shared, build(None), "{}", subject.id);

            // The same two facts, restated as a scan of every play.
            let in_scope = |episode_id: Option<&str>| {
                episode_id.is_some_and(|id| subject.episodes.iter().any(|episode| episode.id == id))
            };
            let plays: i64 = audience
                .iter()
                .filter(|play| play.connection_id == ENABLED_CONNECTION)
                .filter(|play| in_scope(play.scryer_episode_id.as_deref()))
                .map(|play| play.play_count.max(0))
                .sum();
            assert_eq!(shared["facts"]["play_count_total"], plays, "{}", subject.id);
            play_counts.push(plays);
            let aired =
                |episode_id: Option<&str>| in_scope(episode_id) && episode_id != Some("episode-11");
            let anyone = signals
                .iter()
                .filter(|signal| signal.connection_id == ENABLED_CONNECTION && signal.played)
                .any(|signal| aired(signal.scryer_episode_id.as_deref()))
                || audience
                    .iter()
                    .filter(|play| play.connection_id == ENABLED_CONNECTION)
                    .any(|play| aired(play.scryer_episode_id.as_deref()));
            assert_eq!(
                shared["facts"]["watched_by_anyone"], anyone,
                "{}",
                subject.id
            );
        }
        assert_eq!(play_counts[..4], [6, 5, 1, 0]);

        // Alice finished the first two seasons, Bob only the first.
        let season = |index: usize| {
            serde_json::to_value(build_subject_input_with_episode_watch(
                evaluation_time,
                &title,
                &library(),
                &subjects[index],
                people,
                watch,
                Some(&grouped),
                LifecycleTitleClaims::none(),
                &[],
                None,
            ))
            .expect("input serializes")
        };
        assert_eq!(
            season(1)["facts"]["watched_by_user_ids"],
            serde_json::json!(["alice", "bob"])
        );
        assert_eq!(
            season(2)["facts"]["watched_by_user_ids"],
            serde_json::json!(["alice"])
        );
        assert_eq!(
            season(3)["facts"]["watched_by_user_ids"],
            serde_json::json!([])
        );
    }

    // ── Watch progress ──────────────────────────────────────────────────

    const PROGRESS_FACTS: [&str; 7] = [
        "season_progress",
        "requester_furthest_season_number",
        "requester_furthest_episode_number",
        "requester_furthest_season_progress_percent",
        "requester_last_watched_season_number",
        "requester_last_watched_episode_number",
        "watch_progress_by_user",
    ];

    const REQUESTER_PROGRESS_FACTS: [&str; 5] = [
        "requester_furthest_season_number",
        "requester_furthest_episode_number",
        "requester_furthest_season_progress_percent",
        "requester_last_watched_season_number",
        "requester_last_watched_episode_number",
    ];

    /// One episode of a progress fixture: `(season, episode, air date)`.
    type EpisodeSpec<'a> = (i64, i64, Option<&'a str>);

    /// A show's episodes, each with the id `s{season}e{episode}`.
    fn progress_episodes(specs: &[EpisodeSpec<'_>]) -> Vec<scryer_domain::Episode> {
        let template = scoped_season(&[Some("2024-01-01")]).episodes.remove(0);
        specs
            .iter()
            .map(|(season, episode, air_date)| scryer_domain::Episode {
                id: format!("s{season}e{episode}"),
                collection_id: Some(format!("season-{season}")),
                episode_number: Some(episode.to_string()),
                season_number: Some(season.to_string()),
                air_date: air_date.map(str::to_string),
                ..template.clone()
            })
            .collect()
    }

    /// Seasons of aired episodes, `counts[i]` episodes in season `i + 1`.
    fn aired_seasons(counts: &[i64]) -> Vec<scryer_domain::Episode> {
        let specs: Vec<EpisodeSpec<'_>> = counts
            .iter()
            .enumerate()
            .flat_map(|(index, &count)| {
                (1..=count).map(move |episode| (index as i64 + 1, episode, Some("2024-01-01")))
            })
            .collect();
        progress_episodes(&specs)
    }

    fn progress_title_subject(
        episodes: Vec<scryer_domain::Episode>,
    ) -> super::super::subjects::LifecycleSubject {
        let mut subject = scoped_title(&[]);
        subject.episodes = episodes;
        subject
    }

    fn progress_season_subject(
        title: &super::super::subjects::LifecycleSubject,
        season: i64,
        monitored: bool,
    ) -> super::super::subjects::LifecycleSubject {
        let mut subject = scoped_season(&[]);
        subject.id = format!("season-{season}");
        subject.label = format!("Season {season}");
        subject.monitored = monitored;
        subject.inventory = title.inventory.clone();
        subject.episodes = title
            .episodes
            .iter()
            .filter(|episode| episode.season_number.as_deref() == Some(&season.to_string()))
            .cloned()
            .collect();
        subject
    }

    /// `user` played `episode_id`, last at `day` days past a fixed instant.
    fn play(user: &str, episode_id: &str, day: i64) -> UserMediaSignal {
        let mut row = signal(Some(user), true, "2026-01-01T12:00:00Z");
        row.scryer_episode_id = Some(episode_id.to_string());
        row.kind = scryer_domain::MediaServerSignalKind::Episode;
        row.last_played_at = row
            .last_played_at
            .map(|at| at + chrono::Duration::days(day));
        row
    }

    /// `user` played season `season`, episodes `1..=through`, one a day.
    fn plays_through(user: &str, season: i64, through: i64) -> Vec<UserMediaSignal> {
        (1..=through)
            .map(|episode| play(user, &format!("s{season}e{episode}"), episode))
            .collect()
    }

    fn progress_input(
        subject: &super::super::subjects::LifecycleSubject,
        context: &LifecycleWatchContext,
        requesters: Option<&[String]>,
        signals: &[UserMediaSignal],
    ) -> LifecycleInput {
        let names = usernames(&[
            ("alice", "alice-name"),
            ("bob", "bob-name"),
            ("carol", "carol-name"),
        ]);
        let people = LifecycleTitlePeople {
            requester_user_ids: requesters,
            requested_at: None,
            usernames: &names,
        };
        let watch = LifecycleTitleWatch {
            context,
            signals: Some(signals),
            audience: Some(&[]),
        };
        build_subject_input_with_episode_watch(
            Utc::now(),
            &faceted_title(None, MediaFacet::Series),
            &library(),
            subject,
            people,
            watch,
            None,
            LifecycleTitleClaims::none(),
            &[],
            None,
        )
    }

    fn progress_doc(
        subject: &super::super::subjects::LifecycleSubject,
        context: &LifecycleWatchContext,
        requesters: Option<&[String]>,
        signals: &[UserMediaSignal],
    ) -> serde_json::Value {
        serde_json::to_value(progress_input(subject, context, requesters, signals))
            .expect("input serializes")
    }

    fn assert_progress_unknown(doc: &serde_json::Value, facts: &[&str], reason: &str) {
        for fact in facts {
            assert!(doc["facts"].get(*fact).is_none(), "{fact}");
            assert_eq!(doc["observations"][*fact]["status"], "unknown", "{fact}");
            assert_eq!(doc["observations"][*fact]["reason"], reason, "{fact}");
        }
    }

    fn assert_progress_absent(doc: &serde_json::Value, facts: &[&str], reason: &str) {
        for fact in facts {
            assert_eq!(doc["observations"][*fact]["status"], "absent", "{fact}");
            assert_eq!(doc["observations"][*fact]["reason"], reason, "{fact}");
        }
    }

    fn alice_requested() -> Vec<String> {
        vec!["alice".to_string()]
    }

    /// The shipped rolling-seasons rule.
    const ROLLING_SEASONS: &str = "package rules\nimport rego.v1\n\nmonitor_season if {\n\tnot input.season.facts.monitored\n\tprevious_season_nearly_done\n\tnot leave_this_season_alone\n}\n\nprevious_season_nearly_done if {\n\tsome prev in input.facts.season_progress\n\tprev.season_number == input.season.season_number - 1\n\tis_number(prev.aired_episode_count)\n\tprev.aired_episode_count > 0\n\tis_number(prev.requester_furthest_episode_number)\n\tprev.requester_furthest_episode_number * 10 >= prev.aired_episode_count * 8\n}\n\nleave_this_season_alone if {\n\tsome cur in input.facts.season_progress\n\tcur.season_number == input.season.season_number\n\tis_number(cur.aired_episode_count)\n\tcur.aired_episode_count > 0\n\tis_number(cur.requester_watched_episode_count)\n\tcur.requester_watched_episode_count >= cur.aired_episode_count\n}\n\nleave_this_season_alone if {\n\tsome cur in input.facts.season_progress\n\tcur.season_number == input.season.season_number\n\tnot is_number(cur.aired_episode_count)\n\tis_number(cur.requester_furthest_episode_number)\n}\n";

    fn rolling_seasons_engine() -> scryer_rules::lifecycle::LifecycleRulesEngine {
        scryer_rules::lifecycle::LifecycleRulesEngine::build(&[
            scryer_rules::lifecycle::LifecyclePolicy {
                id: "rolling_seasons".to_string(),
                name: "Rolling seasons".to_string(),
                rego_source: scryer_rules::lifecycle::rewrite_package_declaration(
                    ROLLING_SEASONS,
                    "rolling_seasons",
                ),
            },
        ])
        .expect("template compiles")
    }

    /// The rolling-seasons decision for one season of `title`, alice the
    /// requester, through the same beside-the-title path a pass takes.
    fn rolling_seasons_decision(
        engine: &scryer_rules::lifecycle::LifecycleRulesEngine,
        title: &super::super::subjects::LifecycleSubject,
        signals: &[UserMediaSignal],
        season: i64,
        monitored: bool,
    ) -> scryer_rules::lifecycle::LifecycleDecision {
        season_decision(
            engine,
            title,
            signals,
            season,
            monitored,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
        )
    }

    /// `engine`'s decision for one season of `title` under `context`, with
    /// `requesters` the title's requesters (`None` for a title no request
    /// created), through the same beside-the-title path a pass takes.
    fn season_decision(
        engine: &scryer_rules::lifecycle::LifecycleRulesEngine,
        title: &super::super::subjects::LifecycleSubject,
        signals: &[UserMediaSignal],
        season: i64,
        monitored: bool,
        context: &LifecycleWatchContext,
        requesters: Option<&[String]>,
    ) -> scryer_rules::lifecycle::LifecycleDecision {
        let title_input = progress_input(title, context, requesters, signals);
        let document = scryer_rules::lifecycle::LifecycleTitleDocument::prepare(&title_input)
            .expect("title document prepares");
        let subject = progress_season_subject(title, season, monitored);
        let season_input = progress_input(&subject, context, requesters, signals);
        let (subject_doc, narrow) = narrow_subject_parts(season_input, &subject);
        let result = engine
            .evaluator()
            .evaluate_beside_title(&document, &subject_doc, &narrow)
            .expect("rule runs");
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        result.records[0].decision.clone()
    }

    /// A requester at episode 8 of 10 in season 1 monitors season 2; at
    /// episode 7 it does not, and a season already monitored is left alone.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_requester_at_eight_of_ten_monitors_the_next_season() {
        let engine = rolling_seasons_engine();
        let title = progress_title_subject(aired_seasons(&[10, 10, 10]));
        let decide = |through: i64, season: i64, monitored: bool| {
            rolling_seasons_decision(
                &engine,
                &title,
                &plays_through("alice", 1, through),
                season,
                monitored,
            )
        };

        let eight = decide(8, 2, false);
        assert_eq!(
            eight.outcome,
            scryer_rules::lifecycle::LifecycleOutcome::Match
        );
        assert!(eight.actions.monitor);
        let seven = decide(7, 2, false);
        assert_eq!(
            seven.outcome,
            scryer_rules::lifecycle::LifecycleOutcome::NoMatch
        );
        assert!(!seven.actions.monitor);
        // Season 3 follows season 2, not season 1.
        assert!(!decide(8, 3, false).actions.monitor);
        assert!(!decide(8, 2, true).actions.monitor);
    }

    /// A season its requester has finished is never monitored again, so an
    /// unmonitored, fully watched season does not download once more; the
    /// season after it still follows.
    #[cfg_attr(unit_test_group = "7", test)]
    fn rolling_seasons_leaves_a_season_the_requester_finished() {
        let engine = rolling_seasons_engine();
        let title = progress_title_subject(aired_seasons(&[10, 10, 10]));
        let mut signals = plays_through("alice", 1, 10);
        signals.extend(plays_through("alice", 2, 10));
        assert!(
            !rolling_seasons_decision(&engine, &title, &signals, 2, false)
                .actions
                .monitor
        );
        assert!(
            rolling_seasons_decision(&engine, &title, &signals, 3, false)
                .actions
                .monitor
        );
    }

    /// A next season with nothing aired yet has a zero row, which is not a
    /// finished season: it is monitored once season 1 is at 8 of 10.
    #[cfg_attr(unit_test_group = "7", test)]
    fn rolling_seasons_monitors_a_season_with_nothing_aired_yet() {
        let engine = rolling_seasons_engine();
        let mut episodes = aired_seasons(&[10]);
        episodes.extend(progress_episodes(&[(2, 1, Some("2999-01-01"))]));
        let title = progress_title_subject(episodes);
        let signals = plays_through("alice", 1, 8);
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &signals,
        );
        assert_eq!(doc["facts"]["season_progress"][1]["aired_episode_count"], 0);
        assert!(
            rolling_seasons_decision(&engine, &title, &signals, 2, false)
                .actions
                .monitor
        );
    }

    /// An undated placeholder in a later season leaves the earlier seasons'
    /// counts known, so the rule still monitors season 2.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_undated_later_episode_does_not_hold_the_rolling_rule() {
        let engine = rolling_seasons_engine();
        let mut episodes = aired_seasons(&[10, 10]);
        episodes.extend(progress_episodes(&[(3, 1, None)]));
        let title = progress_title_subject(episodes);
        let signals = plays_through("alice", 1, 8);
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &signals,
        );
        let rows = &doc["facts"]["season_progress"];
        assert_eq!(rows[0]["aired_episode_count"], 10);
        assert_eq!(rows[2]["aired_episode_count"], serde_json::Value::Null);
        assert_eq!(
            doc["facts"]["requester_furthest_season_progress_percent"],
            80.0
        );
        assert!(
            rolling_seasons_decision(&engine, &title, &signals, 2, false)
                .actions
                .monitor
        );
    }

    /// An undated placeholder in season 2 nulls its aired count, so whether
    /// the requester finished it cannot be told. A season they already
    /// started is left alone, so a fully watched, unmonitored season 2 does
    /// not download again; one they have not started is still monitored.
    #[cfg_attr(unit_test_group = "7", test)]
    fn rolling_seasons_leaves_a_started_season_whose_aired_count_is_unknown() {
        let engine = rolling_seasons_engine();
        let mut episodes = aired_seasons(&[10, 10]);
        episodes.extend(progress_episodes(&[(2, 11, None)]));
        let title = progress_title_subject(episodes);

        let mut finished = plays_through("alice", 1, 10);
        finished.extend(plays_through("alice", 2, 10));
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &finished,
        );
        let season_two = &doc["facts"]["season_progress"][1];
        assert_eq!(season_two["aired_episode_count"], serde_json::Value::Null);
        assert_eq!(season_two["requester_furthest_episode_number"], 10);
        assert!(
            !rolling_seasons_decision(&engine, &title, &finished, 2, false)
                .actions
                .monitor
        );

        let started_only_season_one = plays_through("alice", 1, 8);
        assert!(
            rolling_seasons_decision(&engine, &title, &started_only_season_one, 2, false)
                .actions
                .monitor
        );
    }

    /// An undated episode in season 1 nulls season 1's aired count, so the
    /// rule cannot tell 80% and leaves season 2 alone.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_undated_episode_in_the_previous_season_holds_the_rolling_rule() {
        let engine = rolling_seasons_engine();
        let mut episodes = aired_seasons(&[10, 10]);
        episodes[9].air_date = None;
        let title = progress_title_subject(episodes);
        let signals = plays_through("alice", 1, 8);
        let decision = rolling_seasons_decision(&engine, &title, &signals, 2, false);
        assert_eq!(
            decision.outcome,
            scryer_rules::lifecycle::LifecycleOutcome::NoMatch
        );
        assert!(!decision.actions.monitor);
    }

    fn web_template_engine(id: &str) -> scryer_rules::lifecycle::LifecycleRulesEngine {
        let source = super::super::service::web_template_tests::web_template_source(id);
        scryer_rules::lifecycle::LifecycleRulesEngine::build(&[
            scryer_rules::lifecycle::LifecyclePolicy {
                id: id.replace('-', "_"),
                name: id.to_string(),
                rego_source: scryer_rules::lifecycle::rewrite_package_declaration(
                    source,
                    &id.replace('-', "_"),
                ),
            },
        ])
        .expect("template compiles")
    }

    /// Ten aired episodes in each of `seasons` seasons, monitored only where
    /// `monitored(season, episode)` says so.
    fn partly_monitored_title(
        seasons: usize,
        monitored: impl Fn(i64, i64) -> bool,
    ) -> super::super::subjects::LifecycleSubject {
        let mut episodes = aired_seasons(&vec![10; seasons]);
        for episode in &mut episodes {
            let season: i64 = episode.season_number.as_deref().unwrap().parse().unwrap();
            let number: i64 = episode.episode_number.as_deref().unwrap().parse().unwrap();
            episode.monitored = monitored(season, number);
        }
        progress_title_subject(episodes)
    }

    /// Whether `engine` monitors `season` of `title` while bob, a linked
    /// viewer, has played `signals`, for a title no request created.
    fn bob_monitors(
        engine: &scryer_rules::lifecycle::LifecycleRulesEngine,
        title: &super::super::subjects::LifecycleSubject,
        signals: &[UserMediaSignal],
        season: i64,
    ) -> bool {
        season_decision(
            engine,
            title,
            signals,
            season,
            true,
            &fresh_context(&["bob"]),
            None,
        )
        .actions
        .monitor
    }

    /// Pilot Rolling: a show added with only its pilot monitored gets the
    /// rest of season 1 once anyone starts the pilot, and season 2 once a
    /// viewer is two episodes from the end of season 1. A fully monitored or
    /// finished season is left alone.
    #[cfg_attr(unit_test_group = "7", test)]
    fn pulsarr_pilot_rolling_follows_the_pilot_then_the_seasons() {
        let engine = web_template_engine("pulsarr-pilot-rolling");
        let pilot_only = partly_monitored_title(3, |season, episode| season == 1 && episode == 1);

        assert!(!bob_monitors(&engine, &pilot_only, &[], 1));
        assert!(bob_monitors(
            &engine,
            &pilot_only,
            &plays_through("bob", 1, 1),
            1
        ));
        assert!(!bob_monitors(
            &engine,
            &pilot_only,
            &plays_through("bob", 1, 1),
            2
        ));
        assert!(bob_monitors(
            &engine,
            &pilot_only,
            &plays_through("bob", 1, 8),
            2
        ));
        assert!(!bob_monitors(
            &engine,
            &pilot_only,
            &plays_through("bob", 1, 7),
            2
        ));
        assert!(!bob_monitors(
            &engine,
            &pilot_only,
            &plays_through("bob", 1, 10),
            1
        ));

        let season_one_monitored = partly_monitored_title(3, |season, _| season == 1);
        assert!(!bob_monitors(
            &engine,
            &season_one_monitored,
            &plays_through("bob", 1, 1),
            1
        ));
    }

    /// First Season Rolling: season 2 follows a viewer two episodes from the
    /// end of season 1, by episode counts rather than the season's flag, and
    /// a fully monitored or finished season is left alone.
    #[cfg_attr(unit_test_group = "7", test)]
    fn pulsarr_first_season_rolling_uses_episode_counts_not_the_flag() {
        let engine = web_template_engine("pulsarr-first-season-rolling");
        let season_one = partly_monitored_title(3, |season, _| season == 1);
        let at = |through| plays_through("bob", 1, through);

        assert!(bob_monitors(&engine, &season_one, &at(8), 2));
        assert!(!bob_monitors(&engine, &season_one, &at(7), 2));
        assert!(!bob_monitors(&engine, &season_one, &at(8), 3));
        assert!(!bob_monitors(
            &engine,
            &partly_monitored_title(3, |season, _| season < 3),
            &at(8),
            2
        ));
        let mut finished = at(10);
        finished.extend(plays_through("bob", 2, 10));
        assert!(!bob_monitors(&engine, &season_one, &finished, 2));
        assert!(bob_monitors(&engine, &season_one, &finished, 3));
    }

    /// All Season Pilot Rolling: each season with only its first episode
    /// monitored gets the rest once anyone starts that episode.
    #[cfg_attr(unit_test_group = "7", test)]
    fn pulsarr_all_season_pilot_rolling_follows_each_seasons_first_episode() {
        let engine = web_template_engine("pulsarr-all-season-pilot-rolling");
        let pilots = partly_monitored_title(3, |_, episode| episode == 1);
        let mut signals = plays_through("bob", 1, 10);
        signals.push(play("bob", "s2e1", 11));

        assert!(!bob_monitors(&engine, &pilots, &signals, 1));
        assert!(bob_monitors(&engine, &pilots, &signals, 2));
        assert!(!bob_monitors(&engine, &pilots, &signals, 3));
        assert!(!bob_monitors(
            &engine,
            &partly_monitored_title(3, |_, _| true),
            &signals,
            2
        ));
    }

    /// A viewer who starts at season 3 opens season 3 only: no template
    /// fetches the seasons they skipped.
    #[cfg_attr(unit_test_group = "7", test)]
    fn pulsarr_templates_leave_skipped_seasons_alone() {
        let signals = plays_through("bob", 3, 1);
        for (id, title) in [
            (
                "pulsarr-pilot-rolling",
                partly_monitored_title(3, |season, episode| season == 1 && episode == 1),
            ),
            (
                "pulsarr-first-season-rolling",
                partly_monitored_title(3, |season, episode| season == 1 && episode == 1),
            ),
            (
                "pulsarr-all-season-pilot-rolling",
                partly_monitored_title(3, |_, episode| episode == 1),
            ),
        ] {
            let engine = web_template_engine(id);
            let opened: Vec<bool> = (1..=3)
                .map(|season| bob_monitors(&engine, &title, &signals, season))
                .collect();
            assert_eq!(opened, vec![false, false, true], "{id}");
        }
    }

    /// Three seasons, season 2 monitored but for its filler S2E2, under
    /// `skips`.
    fn season_two_short_of_its_filler(
        skips: scryer_domain::EpisodeSkipPolicy,
    ) -> super::super::subjects::LifecycleSubject {
        let mut title = partly_monitored_title(3, |season, episode| {
            season == 1 || (season == 2 && episode != 2)
        });
        for episode in &mut title.episodes {
            episode.is_filler = episode.id == "s2e2";
        }
        title.inventory = Some(
            super::super::subjects::LifecycleTitleEpisodeInventory::skipping_for_tests(
                "title-1", skips,
            ),
        );
        title
    }

    /// A season the policy leaves short of its filler counts the filler as
    /// skipped, not as missing: no Pulsarr template monitors it again, while
    /// the same season with nothing skipped is still monitored.
    #[cfg_attr(unit_test_group = "7", test)]
    fn pulsarr_templates_leave_a_season_short_only_of_its_skipped_filler() {
        let skip_filler = scryer_domain::EpisodeSkipPolicy {
            filler: true,
            recap: false,
        };
        let skipped = season_two_short_of_its_filler(skip_filler);
        let unskipped = season_two_short_of_its_filler(scryer_domain::EpisodeSkipPolicy::NONE);
        let mut signals = plays_through("bob", 1, 8);
        signals.push(play("bob", "s2e1", 9));
        for id in [
            "pulsarr-pilot-rolling",
            "pulsarr-first-season-rolling",
            "pulsarr-all-season-pilot-rolling",
        ] {
            let engine = web_template_engine(id);
            assert!(!bob_monitors(&engine, &skipped, &signals, 2), "{id}");
            assert!(bob_monitors(&engine, &unskipped, &signals, 2), "{id}");
        }
    }

    /// The fact counts the season's unmonitored episodes the policy skips:
    /// a monitored filler, an unmonitored ordinary episode and another
    /// season's filler are not one.
    #[cfg_attr(unit_test_group = "7", test)]
    fn policy_skipped_episode_count_counts_unmonitored_skipped_episodes() {
        let skip_filler = scryer_domain::EpisodeSkipPolicy {
            filler: true,
            recap: false,
        };
        let count = |skips, monitored_filler: bool| {
            let mut title = season_two_short_of_its_filler(skips);
            for episode in &mut title.episodes {
                if episode.id == "s1e1" {
                    episode.is_filler = true;
                }
                if episode.id == "s2e3" {
                    episode.monitored = false;
                }
                if episode.id == "s2e2" {
                    episode.monitored = monitored_filler;
                }
            }
            let season = progress_season_subject(&title, 2, true);
            let doc = progress_doc(&season, &fresh_context(&["bob"]), None, &[]);
            doc["facts"]["policy_skipped_episode_count"].clone()
        };
        assert_eq!(count(skip_filler, false), 1);
        assert_eq!(count(skip_filler, true), 0);
        assert_eq!(count(scryer_domain::EpisodeSkipPolicy::NONE, false), 0);
    }

    /// Each Pulsarr template holds while the watch picture is incomplete,
    /// and while a request's requester cannot be observed, since that blanks
    /// `season_progress`; it never acts on what it cannot see.
    #[cfg_attr(unit_test_group = "7", test)]
    fn pulsarr_templates_hold_on_an_incomplete_watch_picture() {
        let pilots = partly_monitored_title(3, |_, episode| episode == 1);
        let mut signals = plays_through("bob", 1, 8);
        signals.push(play("bob", "s2e1", 9));
        let unavailable = LifecycleWatchContext {
            freshness: WatchSignalFreshness::Unavailable(
                unknown_reason::UnknownReason::NotYetCollected,
            ),
            ..fresh_context(&["bob"])
        };
        let unlinked_requester = vec!["carol".to_string()];
        for id in [
            "pulsarr-pilot-rolling",
            "pulsarr-first-season-rolling",
            "pulsarr-all-season-pilot-rolling",
        ] {
            let engine = web_template_engine(id);
            for (context, requesters) in [
                (&unavailable, None),
                (
                    &fresh_context(&["bob"]),
                    Some(unlinked_requester.as_slice()),
                ),
            ] {
                let decision =
                    season_decision(&engine, &pilots, &signals, 2, true, context, requesters);
                assert_eq!(
                    decision.outcome,
                    scryer_rules::lifecycle::LifecycleOutcome::Unknown,
                    "{id}"
                );
                assert!(!decision.actions.monitor, "{id}");
            }
        }
    }

    /// A played episode needs no air date: one dated in the future and one
    /// with no date both move how far the requester reached.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_played_episode_moves_furthest_whatever_its_air_date() {
        let mut episodes = aired_seasons(&[10]);
        episodes.extend(progress_episodes(&[
            (2, 1, Some("2999-01-01")),
            (2, 2, None),
        ]));
        let title = progress_title_subject(episodes);
        let mut signals = plays_through("alice", 1, 10);
        signals.push(play("alice", "s2e1", 11));
        signals.push(play("alice", "s2e2", 12));
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &signals,
        );
        let facts = &doc["facts"];
        assert_eq!(facts["requester_furthest_season_number"], 2);
        assert_eq!(facts["requester_furthest_episode_number"], 2);
        assert_eq!(facts["requester_last_watched_season_number"], 2);
        assert_eq!(facts["requester_last_watched_episode_number"], 2);
        let season_two = &facts["season_progress"][1];
        assert_eq!(season_two["aired_episode_count"], serde_json::Value::Null);
        assert_eq!(season_two["requester_furthest_episode_number"], 2);
        let alice = &facts["watch_progress_by_user"][0];
        assert_eq!(alice["watched_episode_count"], 12);
        assert_eq!(alice["furthest_season_number"], 2);
        assert_eq!(alice["furthest_episode_number"], 2);
        assert_progress_unknown(
            &doc,
            &["requester_furthest_season_progress_percent"],
            unknown_reason::UnknownReason::EpisodeAirDateUnresolved.code(),
        );
    }

    /// A rewatch is a later play of an earlier episode: it moves where the
    /// requester last watched, never how far they have reached.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_rewatch_moves_last_watched_but_not_furthest() {
        let title = progress_title_subject(aired_seasons(&[10]));
        let mut signals = plays_through("alice", 1, 8);
        signals[0] = play("alice", "s1e1", 30);
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &signals,
        );
        let facts = &doc["facts"];
        assert_eq!(facts["requester_furthest_season_number"], 1);
        assert_eq!(facts["requester_furthest_episode_number"], 8);
        assert_eq!(facts["requester_furthest_season_progress_percent"], 80.0);
        assert_eq!(facts["requester_last_watched_season_number"], 1);
        assert_eq!(facts["requester_last_watched_episode_number"], 1);
        assert_eq!(
            facts["season_progress"],
            serde_json::json!([{
                "season_number": 1,
                "aired_episode_count": 10,
                "requester_watched_episode_count": 8,
                "requester_furthest_episode_number": 8,
                "anyone_linked_watched_episode_count": 8,
            }])
        );
        let alice = &facts["watch_progress_by_user"][0];
        assert_eq!(alice["user_id"], "alice");
        assert_eq!(alice["username"], "alice-name");
        assert_eq!(alice["is_requester"], true);
        assert_eq!(alice["watched_episode_count"], 8);
        assert_eq!(alice["furthest_episode_number"], 8);
        assert_eq!(alice["last_watched_episode_number"], 1);
    }

    /// Two requesters are judged one at a time: the best single requester's
    /// figures, never episodes pooled across them.
    #[cfg_attr(unit_test_group = "7", test)]
    fn two_requesters_give_the_best_single_requester_not_a_union() {
        let title = progress_title_subject(aired_seasons(&[10]));
        let mut signals = plays_through("alice", 1, 5);
        signals.extend((6..=8).map(|episode| play("bob", &format!("s1e{episode}"), episode)));
        let requesters = vec!["alice".to_string(), "bob".to_string()];
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice", "bob"]),
            Some(&requesters),
            &signals,
        );
        let facts = &doc["facts"];
        let season = &facts["season_progress"][0];
        assert_eq!(season["requester_watched_episode_count"], 5);
        assert_eq!(season["requester_furthest_episode_number"], 8);
        assert_eq!(season["anyone_linked_watched_episode_count"], 8);
        // Bob reached episode 8 having watched three episodes of ten.
        assert_eq!(facts["requester_furthest_episode_number"], 8);
        assert_eq!(facts["requester_furthest_season_progress_percent"], 30.0);
        assert_eq!(
            facts["watch_progress_by_user"]
                .as_array()
                .expect("rows")
                .iter()
                .map(|row| row["user_id"].clone())
                .collect::<Vec<_>>(),
            [serde_json::json!("alice"), serde_json::json!("bob")]
        );
    }

    /// Someone who did not request the title shows in the per-user rows and
    /// the anyone count, and moves none of the requester figures.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_non_requesters_plays_do_not_move_the_requester_facts() {
        let title = progress_title_subject(aired_seasons(&[10]));
        let mut signals = plays_through("carol", 1, 9);
        signals.extend(plays_through("alice", 1, 2));
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice", "carol"]),
            Some(&alice_requested()),
            &signals,
        );
        let facts = &doc["facts"];
        assert_eq!(facts["requester_furthest_episode_number"], 2);
        assert_eq!(facts["requester_furthest_season_progress_percent"], 20.0);
        let season = &facts["season_progress"][0];
        assert_eq!(season["requester_watched_episode_count"], 2);
        assert_eq!(season["requester_furthest_episode_number"], 2);
        assert_eq!(season["anyone_linked_watched_episode_count"], 9);
        let carol = &facts["watch_progress_by_user"][1];
        assert_eq!(carol["user_id"], "carol");
        assert_eq!(carol["is_requester"], false);
        assert_eq!(carol["furthest_episode_number"], 9);
    }

    /// Specials are neither counted nor reached, whoever played them. A
    /// played episode that has not aired moves how far the requester
    /// reached, and stays out of the aired counts.
    #[cfg_attr(unit_test_group = "7", test)]
    fn specials_are_ignored_and_unaired_plays_count_only_as_reach() {
        let mut episodes = aired_seasons(&[3]);
        episodes.extend(progress_episodes(&[
            (0, 1, Some("2024-01-01")),
            (1, 4, Some("2099-01-01")),
        ]));
        let title = progress_title_subject(episodes);
        let mut signals = plays_through("alice", 1, 2);
        signals.push(play("alice", "s0e1", 10));
        signals.push(play("alice", "s1e4", 11));
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &signals,
        );
        let facts = &doc["facts"];
        assert_eq!(
            facts["season_progress"],
            serde_json::json!([{
                "season_number": 1,
                "aired_episode_count": 3,
                "requester_watched_episode_count": 2,
                "requester_furthest_episode_number": 4,
                "anyone_linked_watched_episode_count": 2,
            }])
        );
        assert_eq!(facts["requester_furthest_episode_number"], 4);
        assert_eq!(facts["requester_last_watched_episode_number"], 4);
        assert_eq!(
            facts["watch_progress_by_user"][0]["watched_episode_count"],
            3
        );
    }

    /// A season with nothing aired yet still has a row, so a rule can tell
    /// "not aired" from "not known".
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_season_with_nothing_aired_has_a_row_of_zeros() {
        let mut episodes = aired_seasons(&[2]);
        episodes.extend(progress_episodes(&[(2, 1, Some("2099-01-01"))]));
        let title = progress_title_subject(episodes);
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &[],
        );
        let rows = doc["facts"]["season_progress"]
            .as_array()
            .expect("rows")
            .clone();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1]["season_number"], 2);
        assert_eq!(rows[1]["aired_episode_count"], 0);
        assert_eq!(rows[1]["requester_watched_episode_count"], 0);
        assert!(rows[1]["requester_furthest_episode_number"].is_null());
    }

    /// A season or episode reports progress over its own episodes, while the
    /// title's facts beside it cover the whole show.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_season_reports_progress_over_its_own_episodes() {
        let title = progress_title_subject(aired_seasons(&[4, 4]));
        let mut signals = plays_through("alice", 1, 4);
        signals.extend(plays_through("alice", 2, 1));
        let context = fresh_context(&["alice"]);
        let season = progress_season_subject(&title, 1, true);
        let doc = progress_doc(&season, &context, Some(&alice_requested()), &signals);
        assert_eq!(
            doc["facts"]["season_progress"]
                .as_array()
                .expect("rows")
                .len(),
            1
        );
        assert_eq!(doc["facts"]["requester_furthest_episode_number"], 4);
        assert_eq!(
            doc["facts"]["requester_furthest_season_progress_percent"],
            100.0
        );
        let whole = progress_doc(&title, &context, Some(&alice_requested()), &signals);
        assert_eq!(whole["facts"]["requester_furthest_season_number"], 2);
        assert_eq!(whole["facts"]["requester_furthest_episode_number"], 1);
        assert_eq!(
            whole["facts"]["requester_furthest_season_progress_percent"],
            25.0
        );
    }

    /// Nothing played: the counts are known zeros, and where the requester
    /// reached is absent because they never watched.
    #[cfg_attr(unit_test_group = "7", test)]
    fn nothing_played_gives_zero_counts_and_never_watched() {
        let title = progress_title_subject(aired_seasons(&[10]));
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &[],
        );
        assert_eq!(
            doc["facts"]["season_progress"][0]["requester_watched_episode_count"],
            0
        );
        assert_eq!(
            doc["facts"]["season_progress"][0]["anyone_linked_watched_episode_count"],
            0
        );
        assert_eq!(
            doc["facts"]["watch_progress_by_user"],
            serde_json::json!([])
        );
        assert_progress_absent(
            &doc,
            &REQUESTER_PROGRESS_FACTS,
            unknown_reason::UnknownReason::NeverWatched.code(),
        );
    }

    /// A title no request created has no requester: its requester figures
    /// are absent for that reason and the season rows leave them null.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unrequested_title_has_no_requester_progress() {
        let title = progress_title_subject(aired_seasons(&[10]));
        let signals = plays_through("alice", 1, 8);
        let doc = progress_doc(&title, &fresh_context(&["alice"]), None, &signals);
        assert_progress_absent(
            &doc,
            &REQUESTER_PROGRESS_FACTS,
            unknown_reason::UnknownReason::TitleNotRequested.code(),
        );
        let season = &doc["facts"]["season_progress"][0];
        assert!(season["requester_watched_episode_count"].is_null());
        assert!(season["requester_furthest_episode_number"].is_null());
        assert_eq!(season["anyone_linked_watched_episode_count"], 8);
        assert_eq!(
            doc["facts"]["watch_progress_by_user"][0]["is_requester"],
            false
        );
    }

    /// Each reason the requester's progress cannot be read holds the
    /// requester facts, and the reasons nobody's can be read hold them all.
    #[cfg_attr(unit_test_group = "7", test)]
    fn each_gate_holds_the_progress_facts_for_its_reason() {
        let title = progress_title_subject(aired_seasons(&[10]));
        let requesters = alice_requested();
        let signals = plays_through("alice", 1, 8);
        let requester_scoped: Vec<&str> = PROGRESS_FACTS
            .iter()
            .copied()
            .filter(|fact| *fact != "watch_progress_by_user")
            .collect();

        // The requester has no linked media-server account.
        let doc = progress_doc(
            &title,
            &fresh_context(&["bob"]),
            Some(&requesters),
            &signals,
        );
        assert_progress_unknown(
            &doc,
            &requester_scoped,
            unknown_reason::UnknownReason::RequesterNotLinked.code(),
        );
        assert_eq!(
            doc["observations"]["watch_progress_by_user"]["status"],
            "known"
        );

        // The requester is linked but their plays have not been read yet.
        let mut unswept = fresh_context(&[]);
        unswept.unswept_user_ids = ["alice".to_string()].into_iter().collect();
        let doc = progress_doc(&title, &unswept, Some(&requesters), &signals);
        assert_progress_unknown(
            &doc,
            &requester_scoped,
            unknown_reason::UnknownReason::RequesterNotYetSwept.code(),
        );

        // The watch gate itself is closed.
        let mut closed = fresh_context(&["alice"]);
        closed.freshness = WatchSignalFreshness::Unavailable(
            unknown_reason::UnknownReason::NoMediaServerConnection,
        );
        let doc = progress_doc(&title, &closed, Some(&requesters), &signals);
        assert_progress_unknown(
            &doc,
            &PROGRESS_FACTS,
            unknown_reason::UnknownReason::NoMediaServerConnection.code(),
        );

        // A play Scryer cannot attribute to anyone.
        let mut anonymous = signals.clone();
        anonymous.push_mut(play("alice", "s1e9", 9)).scryer_user_id = None;
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&requesters),
            &anonymous,
        );
        assert_progress_unknown(
            &doc,
            &PROGRESS_FACTS,
            unknown_reason::UnknownReason::SignalIdentityMissing.code(),
        );

        // An episode whose air date cannot be read.
        let mut episodes = aired_seasons(&[10]);
        episodes[9].air_date = None;
        let unresolved = progress_title_subject(episodes);
        let doc = progress_doc(
            &unresolved,
            &fresh_context(&["alice"]),
            Some(&requesters),
            &signals,
        );
        // It only nulls that season's counts and, it being the furthest
        // season, the percent; where the requester reached stays known.
        let row = &doc["facts"]["season_progress"][0];
        assert_eq!(row["aired_episode_count"], serde_json::Value::Null);
        assert_eq!(
            row["requester_watched_episode_count"],
            serde_json::Value::Null
        );
        assert_eq!(
            row["anyone_linked_watched_episode_count"],
            serde_json::Value::Null
        );
        assert_eq!(row["requester_furthest_episode_number"], 8);
        assert_eq!(doc["facts"]["requester_furthest_episode_number"], 8);
        assert_eq!(doc["facts"]["requester_last_watched_episode_number"], 8);
        assert_progress_unknown(
            &doc,
            &["requester_furthest_season_progress_percent"],
            unknown_reason::UnknownReason::EpisodeAirDateUnresolved.code(),
        );

        // A requester's play with no time leaves where they last watched
        // unknown, and where they reached known.
        let mut untimed = signals.clone();
        untimed[2].last_played_at = None;
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&requesters),
            &untimed,
        );
        assert_eq!(doc["facts"]["requester_furthest_episode_number"], 8);
        assert_progress_unknown(
            &doc,
            &[
                "requester_last_watched_season_number",
                "requester_last_watched_episode_number",
            ],
            unknown_reason::UnknownReason::EpisodePlayTimeMissing.code(),
        );
    }

    /// A play a connection this run does not observe left behind is not
    /// evidence of progress.
    #[cfg_attr(unit_test_group = "7", test)]
    fn an_unobserved_connections_plays_are_ignored() {
        let title = progress_title_subject(aired_seasons(&[10]));
        let signals: Vec<UserMediaSignal> = plays_through("alice", 1, 8)
            .into_iter()
            .map(|mut row| {
                row.connection_id = "connection-retired".to_string();
                row
            })
            .collect();
        let doc = progress_doc(
            &title,
            &fresh_context(&["alice"]),
            Some(&alice_requested()),
            &signals,
        );
        assert_progress_absent(
            &doc,
            &REQUESTER_PROGRESS_FACTS,
            unknown_reason::UnknownReason::NeverWatched.code(),
        );
        assert_eq!(
            doc["facts"]["season_progress"][0]["anyone_linked_watched_episode_count"],
            0
        );
    }

    /// A film has no seasons to progress through.
    #[cfg_attr(unit_test_group = "7", test)]
    fn a_movie_has_no_watch_progress() {
        let context = fresh_context(&["alice"]);
        let requesters = alice_requested();
        let names = usernames(&[("alice", "alice-name")]);
        let signals = [signal(Some("alice"), true, "2026-01-01T12:00:00Z")];
        let doc = serde_json::to_value(build_subject_input_with_episode_watch(
            Utc::now(),
            &faceted_title(None, MediaFacet::Movie),
            &library(),
            &scoped_title(&[]),
            LifecycleTitlePeople {
                requester_user_ids: Some(&requesters),
                requested_at: None,
                usernames: &names,
            },
            LifecycleTitleWatch {
                context: &context,
                signals: Some(&signals),
                audience: Some(&[]),
            },
            None,
            LifecycleTitleClaims::none(),
            &[],
            None,
        ))
        .expect("input serializes");
        assert_progress_absent(
            &doc,
            &PROGRESS_FACTS,
            unknown_reason::UnknownReason::NotASeries.code(),
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn an_untranscoded_file_is_its_own_source() {
        let file = TitleMediaFile {
            id: "file-plain".to_string(),
            size_bytes: 4_000,
            quality_label: Some("1080p".to_string()),
            video_codec: Some(crate::release_parser::VideoCodec::H264),
            video_height: Some(1080),
            video_bit_depth: Some(8),
            audio_codec: Some("aac".to_string()),
            audio_channels: Some(2),
            ..TitleMediaFile::default()
        };
        let doc = file_doc(&file);
        assert!(!doc.transcoded);
        assert_eq!(doc.transcode_profile, None);
        assert_eq!(
            doc.source,
            scryer_rules::lifecycle::LifecycleFileSourceDoc {
                quality: Some("1080p".to_string()),
                video_codec: doc.video_codec.clone(),
                video_height: Some(1080),
                video_bit_depth: Some(8),
                video_hdr_format: None,
                audio_codec: Some("aac".to_string()),
                audio_channels: Some(2),
                size_bytes: Some(4_000),
            }
        );
    }

    #[cfg_attr(unit_test_group = "7", test)]
    fn a_transcoded_file_names_its_profile_and_the_file_it_came_from() {
        let original = TitleMediaFile {
            id: "file-original".to_string(),
            size_bytes: 9_000,
            quality_label: Some("2160p".to_string()),
            ..TitleMediaFile::default()
        };
        let mut source =
            crate::MediaFileSourceFacts::of(&original, crate::MediaFileSourceKind::Transcode);
        source.transcode_profile_id = Some("profile-archive".to_string());
        source.transcode_profile_revision = Some(2);
        source.transcode_profile_name = Some("Synthetic Archive".to_string());
        source.analysis = Some(crate::MediaFileAnalysis {
            video_height: Some(2160),
            video_bit_depth: Some(10),
            video_hdr_format: Some("HDR10".to_string()),
            audio_codec: Some("truehd".to_string()),
            audio_channels: Some(8),
            ..crate::MediaFileAnalysis::default()
        });
        let encoded = TitleMediaFile {
            id: "file-encoded".to_string(),
            size_bytes: 3_000,
            quality_label: Some("2160p".to_string()),
            video_height: Some(2160),
            source: Some(Box::new(source)),
            ..TitleMediaFile::default()
        };
        let doc = file_doc(&encoded);
        assert!(doc.transcoded);
        assert_eq!(doc.transcode_profile.as_deref(), Some("Synthetic Archive"));
        assert_eq!(doc.size_bytes, Some(3_000));
        assert_eq!(doc.source.size_bytes, Some(9_000));
        assert_eq!(doc.source.quality.as_deref(), Some("2160p"));
        assert_eq!(doc.source.video_bit_depth, Some(10));
        assert_eq!(doc.source.video_hdr_format.as_deref(), Some("HDR10"));
        assert_eq!(doc.source.audio_codec.as_deref(), Some("truehd"));
        assert_eq!(doc.source.audio_channels, Some(8));

        // A file replaced in place by an encode Scryer did not run has a
        // source but no profile.
        let mut external = encoded.clone();
        if let Some(source) = external.source.as_deref_mut() {
            source.kind = crate::MediaFileSourceKind::ExternalEncode;
        }
        let doc = file_doc(&external);
        assert!(!doc.transcoded);
        assert_eq!(doc.transcode_profile, None);
        assert_eq!(doc.source.size_bytes, Some(9_000));
    }
}
