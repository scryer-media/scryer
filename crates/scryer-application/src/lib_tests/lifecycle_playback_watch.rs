//! The playback watcher: a rule that reads watch progress acts on the episode
//! a linked user is playing now, before any sweep has read a play.
//!
//! Every test drives explicit watcher ticks against a probe whose sessions it
//! chooses, and asserts what the rule did to the show.

use super::*;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::lib_tests::lifecycle_evaluation::InMemoryLifecycleEvaluationRepo;
use crate::lib_tests::lifecycle_rules::InMemoryLifecycleRuleRepo;
use crate::lib_tests::lifecycle_watch_facts::{link, record_sweep, request_for};
use crate::lib_tests::media_server_signals::{
    CONNECTION_ID, InMemorySignalRepo, StubExternalAccounts, StubSignalConnections,
    jellyfin_connection,
};
use crate::lifecycle_rules::live_reach::LiveReachSighting;
use crate::lifecycle_rules::{LifecycleRuleDraft, execution_reason};
use crate::ports::{
    ConnectionPlaybackActivity, MediaServerPlaybackProbe, PlaybackActivitySnapshot,
    PlaybackProbeStatus, PlayingMedia, ProviderPlayedItem,
};
use scryer_domain::{LifecycleRuleState, MediaServerProvider, MediaServerSignalKind};

/// The shipped rolling-seasons template, as the web editor saves it.
const ROLLING_SEASONS: &str = "package rules\nimport rego.v1\n\nmonitor_season if {\n\tnot input.season.facts.monitored\n\tprevious_season_nearly_done\n\tnot leave_this_season_alone\n}\n\nprevious_season_nearly_done if {\n\tsome prev in input.facts.season_progress\n\tprev.season_number == input.season.season_number - 1\n\tis_number(prev.aired_episode_count)\n\tprev.aired_episode_count > 0\n\tis_number(prev.requester_furthest_episode_number)\n\tprev.requester_furthest_episode_number * 10 >= prev.aired_episode_count * 8\n}\n\nleave_this_season_alone if {\n\tsome cur in input.facts.season_progress\n\tcur.season_number == input.season.season_number\n\tis_number(cur.aired_episode_count)\n\tcur.aired_episode_count > 0\n\tis_number(cur.requester_watched_episode_count)\n\tcur.requester_watched_episode_count >= cur.aired_episode_count\n}\n\nleave_this_season_alone if {\n\tsome cur in input.facts.season_progress\n\tcur.season_number == input.season.season_number\n\tnot is_number(cur.aired_episode_count)\n\tis_number(cur.requester_furthest_episode_number)\n}\n";

/// Tags the show once the friend has reached S1E8, read from the per-user
/// progress rows.
const FRIEND_REACHED_SOURCE: &str = "\n\
     add_tags := [\"friend-reached-s1e8\"] if {\n\
     \tsome row in input.facts.watch_progress_by_user\n\
     \trow.user_id == \"user-friend\"\n\
     \trow.furthest_season_number == 1\n\
     \trow.furthest_episode_number == 8\n\
     \trow.watched_episode_count == 0\n\
     }\n";

/// Monitors season 2 whatever anyone watched.
const SEASON_TWO_ONLY: &str = "package rules\nimport rego.v1\n\nmonitor_season if {\n\tnot input.season.facts.monitored\n\tinput.subject.season_number == 2\n}\n";

/// Reads no progress fact: the watcher has nothing to do for it.
const MONITORED_ONLY: &str = "package rules\nimport rego.v1\n\nunmonitor if {\n\tinput.facts.monitored\n\t\"never\" in input.facts.tags\n}\n";

const REQUESTER: &str = "user-requester";
const REQUESTER_ACCOUNT: &str = "jf-requester";
const FRIEND: &str = "user-friend";
const FRIEND_ACCOUNT: &str = "jf-friend";
const STRANGER_ACCOUNT: &str = "jf-stranger";
const TVDB: &str = "7350001";
/// A second fixture show's TVDB id.
const OTHER_TVDB: &str = "7350002";

/// A probe reporting the sessions the test sets on the one connection, and
/// counting how often it was asked.
struct SessionProbe {
    sessions: Arc<std::sync::Mutex<Vec<PlayingMedia>>>,
    probes: Arc<AtomicUsize>,
}

#[async_trait]
impl MediaServerPlaybackProbe for SessionProbe {
    async fn active_playback(&self) -> AppResult<PlaybackActivitySnapshot> {
        self.probes.fetch_add(1, Ordering::SeqCst);
        let sessions = self.sessions.lock().expect("sessions").clone();
        Ok(PlaybackActivitySnapshot {
            connections: vec![ConnectionPlaybackActivity {
                connection_id: CONNECTION_ID.to_string(),
                provider: MediaServerProvider::Jellyfin,
                path_mappings: Vec::new(),
                status: if sessions.is_empty() {
                    PlaybackProbeStatus::Idle
                } else {
                    PlaybackProbeStatus::Playing(sessions)
                },
            }],
            observed_at: Utc::now(),
        })
    }
}

struct WatcherFixture {
    app: AppUseCase,
    user: User,
    signals: Arc<InMemorySignalRepo>,
    evaluation: Arc<InMemoryLifecycleEvaluationRepo>,
    media_requests: Arc<MockMediaRequestRepo>,
    sessions: Arc<std::sync::Mutex<Vec<PlayingMedia>>>,
    probes: Arc<AtomicUsize>,
    rules: Arc<InMemoryLifecycleRuleRepo>,
}

/// A show with a ten-episode first season and an unmonitored second season,
/// all aired.
struct Show {
    title: Title,
    season_two: String,
    season_two_episode: String,
}

fn watcher_app() -> WatcherFixture {
    let (app, user) = bootstrap();
    let links = vec![
        link(REQUESTER, CONNECTION_ID, REQUESTER_ACCOUNT),
        link(FRIEND, CONNECTION_ID, FRIEND_ACCOUNT),
    ];
    let signals = Arc::new(InMemorySignalRepo::swept(&links));
    let evaluation = Arc::new(InMemoryLifecycleEvaluationRepo::default());
    let media_requests = Arc::new(MockMediaRequestRepo::default());
    let sessions = Arc::new(std::sync::Mutex::new(Vec::new()));
    let probes = Arc::new(AtomicUsize::new(0));
    let rules = Arc::new(InMemoryLifecycleRuleRepo::default());
    let job_runs = Arc::new(RecordingJobRunRepo::with_lifecycle_action_job_receipts(
        evaluation.action_job_receipts.clone(),
    ));
    let app = app.with_test_overrides(|services| {
        services
            .with_lifecycle_rule_set_store(rules.clone())
            .with_lifecycle_evaluation_store(evaluation.clone())
            .with_media_files(Arc::new(MockMediaFileRepo::default()))
            .with_media_requests(media_requests.clone())
            .with_job_runs(job_runs.clone())
            .with_media_server_connection_store(Arc::new(StubSignalConnections {
                connections: vec![jellyfin_connection(true)],
                fail_list: false,
                ..Default::default()
            }))
            .with_external_account_store(Arc::new(StubExternalAccounts { accounts: links }))
            .with_media_server_signal_store(signals.clone())
            .with_media_server_playback_probe(Arc::new(SessionProbe {
                sessions: sessions.clone(),
                probes: probes.clone(),
            }))
    });
    WatcherFixture {
        app,
        user,
        signals,
        evaluation,
        media_requests,
        sessions,
        probes,
        rules,
    }
}

/// An episode session of the show, played by `account`.
fn episode_session(season: i64, episode: i64, account: &str) -> PlayingMedia {
    episode_session_of(TVDB, "jf", season, episode, account)
}

/// An episode session of the show with `tvdb`, whose server item ids start
/// with `item_prefix`.
fn episode_session_of(
    tvdb: &str,
    item_prefix: &str,
    season: i64,
    episode: i64,
    account: &str,
) -> PlayingMedia {
    PlayingMedia::video_by(
        ProviderPlayedItem {
            provider_item_id: format!("{item_prefix}-episode-{season}-{episode}"),
            kind: MediaServerSignalKind::Episode,
            series_external_ids: BTreeMap::from([("tvdb".to_string(), tvdb.to_string())]),
            series_provider_item_id: Some(format!("{item_prefix}-series")),
            season_number: Some(season),
            episode_number: Some(episode),
            ..ProviderPlayedItem::default()
        },
        Some(account.to_string()),
    )
}

impl WatcherFixture {
    async fn seed_show(&self) -> Show {
        self.seed_show_as(MediaFacet::Series, Vec::new()).await
    }

    /// [`Self::seed_show`] in `facet`, tagged with `tags`.
    async fn seed_show_as(&self, facet: MediaFacet, tags: Vec<String>) -> Show {
        self.seed_named_show(facet, tags, "Synthetic Rolling Show", TVDB)
            .await
    }

    /// [`Self::seed_show_as`] named `name`, with `tvdb` as its TVDB id.
    async fn seed_named_show(
        &self,
        facet: MediaFacet,
        tags: Vec<String>,
        name: &str,
        tvdb: &str,
    ) -> Show {
        // The bag's settings entries become the title's typed settings.
        let settings = scryer_domain::TitleSettings::from_tag_bag(&tags);
        let title = self
            .app
            .add_title(
                &self.user,
                NewTitle {
                    name: name.to_string(),
                    facet,
                    monitored: true,
                    tags: settings.labels,
                    options: settings.options,
                    external_ids: vec![ExternalId::new("tvdb".to_string(), tvdb.to_string())],
                    ..Default::default()
                },
            )
            .await
            .expect("create title");
        let mut season_two = None;
        let mut season_two_episode = None;
        for season_number in 1..=2 {
            let season = self
                .app
                .create_collection(
                    &self.user,
                    title.id.clone(),
                    "season".into(),
                    season_number.to_string(),
                    None,
                    None,
                    None,
                    None,
                )
                .await
                .expect("season");
            for number in 1..=10 {
                let episode = self
                    .app
                    .create_episode(
                        &self.user,
                        title.id.clone(),
                        Some(season.id.clone()),
                        "standard".into(),
                        Some(number.to_string()),
                        Some(season_number.to_string()),
                        None,
                        Some(format!("Episode {season_number}-{number}")),
                        Some("2020-01-01".into()),
                        None,
                        false,
                        false,
                    )
                    .await
                    .expect("episode");
                if season_number == 2 && number == 1 {
                    season_two_episode = Some(episode.id);
                }
            }
            if season_number == 2 {
                self.app
                    .set_collection_monitored(
                        &self.user,
                        &season.id,
                        false,
                        scryer_domain::EpisodeSkipPolicy::NONE,
                    )
                    .await
                    .expect("unmonitor season 2");
                season_two = Some(season.id);
            }
        }
        let mut request = request_for(&title.id, REQUESTER);
        request.facet = MediaFacet::Series;
        self.media_requests.requests.lock().await.push(request);
        Show {
            title,
            season_two: season_two.expect("season 2"),
            season_two_episode: season_two_episode.expect("season 2 episode"),
        }
    }

    /// A rule with `rego_source`, armed live, with every gate open and the
    /// connection freshly swept.
    async fn live_rule(&self, rego_source: &str) -> String {
        self.live_rule_acknowledging(rego_source, None).await
    }

    /// `live_rule` for a rule that deletes, which acknowledges the
    /// candidate count it is armed over.
    async fn live_rule_acknowledging(&self, rego_source: &str, ack: Option<i64>) -> String {
        let created = self
            .app
            .create_lifecycle_rule_set(
                &self.user,
                LifecycleRuleDraft {
                    max_titles_per_run: Some(100),
                    name: "Rolling seasons".to_string(),
                    description: String::new(),
                    rego_source: rego_source.to_string(),
                    grace_days: 0,
                    library_ids: Vec::new(),
                },
            )
            .await
            .expect("create rule set");
        let rule_id = created.rule_set.id;
        super::lifecycle_rules::set_rule_state(
            &self.app,
            &self.user,
            &rule_id,
            LifecycleRuleState::DryRun,
            None,
        )
        .await;
        super::lifecycle_rules::open_lifecycle_gates(&self.app, true, ack.is_some()).await;
        super::lifecycle_rules::arm_rule(
            &self.app,
            &self.user,
            &rule_id,
            LifecycleRuleState::Enabled,
            ack,
        )
        .await;
        record_sweep(&self.signals, CONNECTION_ID, Some(Utc::now())).await;
        rule_id
    }

    fn play(&self, sessions: Vec<PlayingMedia>) {
        *self.sessions.lock().expect("sessions") = sessions;
    }

    /// One watcher tick, with the probe asked afresh.
    async fn tick(&self) -> crate::lifecycle_rules::playback_watch::LifecyclePlaybackWatchTick {
        self.tick_at(Utc::now()).await
    }

    /// One watcher tick at `now`, with the probe asked afresh.
    async fn tick_at(
        &self,
        now: chrono::DateTime<Utc>,
    ) -> crate::lifecycle_rules::playback_watch::LifecyclePlaybackWatchTick {
        self.app
            .runtime
            .integrations
            .lifecycle_playback
            .clear()
            .await;
        self.app.run_lifecycle_playback_watch_tick_at(now).await
    }

    async fn season_monitored(&self, season_id: &str) -> bool {
        self.app
            .services
            .catalog
            .shows
            .get_collection_by_id(season_id)
            .await
            .expect("read season")
            .expect("season exists")
            .monitored
    }

    async fn title_tags(&self, title_id: &str) -> Vec<String> {
        self.app
            .get_title(&self.user, title_id)
            .await
            .expect("read title")
            .expect("title exists")
            .tags
    }
}

/// The requester is on S1E8 of a ten-episode first season, and no sweep has
/// read a single play: one tick monitors season 2 while the episode plays.
/// The candidate goes through execution, whose rebuilt input reads the same
/// live reach.
#[tokio::test]
async fn a_requester_playing_s1e8_gets_season_two_monitored_in_one_tick() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]);

    let tick = fixture.tick().await;
    assert_eq!(tick.progress_rules, 1, "{tick:?}");
    assert!(tick.probed, "{tick:?}");
    assert_eq!(tick.sightings, 1, "{tick:?}");
    assert_eq!(tick.titles_advanced, 1, "{tick:?}");
    assert_eq!(tick.titles_evaluated, 1, "{tick:?}");
    assert_eq!(tick.rules_evaluated, 1, "{tick:?}");

    assert!(
        fixture.season_monitored(&show.season_two).await,
        "season 2 is monitored while S1E8 still plays"
    );
    let candidates = fixture.evaluation.all_candidates().await;
    let candidate = candidates
        .iter()
        .find(|candidate| candidate.subject_id == show.season_two)
        .unwrap_or_else(|| panic!("a season 2 candidate: {candidates:?}"));
    assert_eq!(
        candidate.state,
        scryer_domain::LifecycleCandidateState::Succeeded,
        "{candidate:?}"
    );
}

/// S1E7 of ten is short of the template's 80 per cent: nothing is monitored.
#[tokio::test]
async fn a_requester_playing_s1e7_changes_nothing() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 7, REQUESTER_ACCOUNT)]);

    let tick = fixture.tick().await;
    assert_eq!(tick.titles_evaluated, 1, "{tick:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);
    assert!(
        fixture
            .evaluation
            .all_candidates()
            .await
            .iter()
            .all(|candidate| candidate.subject_id != show.season_two)
    );
}

/// A linked user who did not request the show moves their own progress row
/// and nothing a requester fact reads.
#[tokio::test]
async fn a_non_requester_moves_their_own_row_and_no_requester_fact() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture
        .app
        .create_title_tag_definition(&fixture.user, "friend-reached-s1e8", None)
        .await
        .expect("define title tag");
    // A progress row names its user, so the friend is a Scryer user.
    let mut friend = User::new_admin("friend");
    friend.id = FRIEND.to_string();
    fixture
        .app
        .services
        .identity
        .users
        .create(friend, Default::default())
        .await
        .expect("create the friend");
    fixture
        .live_rule(&format!("{ROLLING_SEASONS}{FRIEND_REACHED_SOURCE}"))
        .await;
    fixture.play(vec![episode_session(1, 8, FRIEND_ACCOUNT)]);

    let tick = fixture.tick().await;
    assert_eq!(tick.sightings, 1, "{tick:?}");
    assert_eq!(tick.titles_evaluated, 1, "{tick:?}");
    assert!(
        !fixture.season_monitored(&show.season_two).await,
        "the requester has not reached anything"
    );
    assert!(
        fixture
            .title_tags(&show.title.id)
            .await
            .contains(&"friend-reached-s1e8".to_string()),
        "the friend's own row reads S1E8 with nothing watched: {:?}",
        fixture.evaluation.all_candidates().await
    );
}

/// An account no Scryer user is linked to is not anyone's progress.
#[tokio::test]
async fn an_unlinked_account_is_ignored() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 9, STRANGER_ACCOUNT)]);

    let tick = fixture.tick().await;
    assert!(tick.probed, "{tick:?}");
    assert_eq!(tick.sightings, 0, "{tick:?}");
    assert_eq!(tick.titles_advanced, 0, "{tick:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);
    assert!(fixture.evaluation.all_runs().await.is_empty());
}

/// The same session seen again is no move further: the second tick
/// evaluates nothing and writes nothing.
#[tokio::test]
async fn a_second_tick_on_the_same_session_writes_nothing() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 7, REQUESTER_ACCOUNT)]);
    fixture.tick().await;
    let runs = fixture.evaluation.all_runs().await;
    let candidates = fixture.evaluation.all_candidates().await;
    let action_runs = fixture.evaluation.all_action_runs().await;
    assert_eq!(runs.len(), 1, "the first tick evaluated: {runs:?}");

    let tick = fixture.tick().await;
    assert!(tick.probed, "{tick:?}");
    assert_eq!(tick.sightings, 1, "{tick:?}");
    assert_eq!(tick.titles_advanced, 0, "{tick:?}");
    assert_eq!(tick.rules_evaluated, 0, "{tick:?}");
    assert_eq!(fixture.evaluation.all_runs().await, runs);
    assert_eq!(fixture.evaluation.all_candidates().await, candidates);
    assert_eq!(fixture.evaluation.all_action_runs().await, action_runs);
    assert!(!fixture.season_monitored(&show.season_two).await);
}

/// The pairs the watcher still owes, by rule.
fn owed(fixture: &WatcherFixture) -> BTreeMap<String, std::collections::BTreeSet<String>> {
    fixture
        .app
        .runtime
        .integrations
        .lifecycle_playback_pending
        .owed()
}

/// A rule another run holds is not evaluated by the tick, and the advance
/// is not lost: the next tick, with the same session still playing and so
/// no new advance, evaluates the title and monitors season 2.
#[tokio::test]
async fn an_advance_seen_while_the_rule_runs_is_evaluated_next_tick() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    let rule_id = fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]);

    let claim = fixture
        .app
        .claim_lifecycle_rule_run(&rule_id)
        .expect("claim the rule");
    let held = fixture.tick().await;
    assert_eq!(held.titles_advanced, 1, "{held:?}");
    assert_eq!(held.rules_evaluated, 0, "{held:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);
    assert_eq!(
        owed(&fixture).get(&rule_id).map(|titles| titles.len()),
        Some(1)
    );
    drop(claim);

    let next = fixture.tick().await;
    assert_eq!(next.titles_advanced, 0, "same session: {next:?}");
    assert_eq!(next.titles_pending, 1, "{next:?}");
    assert_eq!(next.rules_evaluated, 1, "{next:?}");
    assert!(fixture.season_monitored(&show.season_two).await);
    assert!(owed(&fixture).is_empty());

    let quiet = fixture.tick().await;
    assert_eq!(quiet.titles_pending, 0, "{quiet:?}");
    assert_eq!(quiet.rules_evaluated, 0, "{quiet:?}");
}

/// When `rule_id`'s owed evaluation of `title_id` is next tried.
fn next_attempt_at(
    fixture: &WatcherFixture,
    rule_id: &str,
    title_id: &str,
) -> Option<chrono::DateTime<Utc>> {
    fixture
        .app
        .runtime
        .integrations
        .lifecycle_playback_pending
        .next_attempt_at(rule_id, title_id)
}

/// A failed evaluation keeps the title owed and backs off: a tick before the
/// hour is up evaluates nothing and records no run, and the first tick after
/// it evaluates the title.
#[tokio::test]
async fn a_failed_evaluation_is_tried_again_after_an_hour() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    let rule_id = fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]);
    let start = Utc::now();

    fixture
        .evaluation
        .fail_next_run_start
        .store(true, Ordering::SeqCst);
    let failed = fixture.tick_at(start).await;
    assert_eq!(failed.titles_advanced, 1, "{failed:?}");
    assert_eq!(failed.rules_evaluated, 0, "{failed:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);
    assert!(owed(&fixture).contains_key(&rule_id));
    assert_eq!(
        next_attempt_at(&fixture, &rule_id, &show.title.id),
        Some(start + chrono::TimeDelta::hours(1))
    );

    let runs = fixture.evaluation.all_runs().await;
    let early = fixture
        .tick_at(start + chrono::TimeDelta::minutes(45))
        .await;
    assert_eq!(early.titles_pending, 0, "backing off: {early:?}");
    assert_eq!(early.rules_evaluated, 0, "{early:?}");
    assert_eq!(fixture.evaluation.all_runs().await, runs, "no run row");
    assert!(owed(&fixture).contains_key(&rule_id));

    let next = fixture.tick_at(start + chrono::TimeDelta::hours(1)).await;
    assert_eq!(next.titles_advanced, 0, "same session: {next:?}");
    assert_eq!(next.titles_pending, 1, "{next:?}");
    assert_eq!(next.rules_evaluated, 1, "{next:?}");
    assert!(fixture.season_monitored(&show.season_two).await);
    assert!(owed(&fixture).is_empty());
}

/// Each further failure doubles the wait, up to four hours, and a success
/// settles the title.
#[tokio::test]
async fn repeated_failures_back_off_one_two_then_four_hours() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    let rule_id = fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]);
    let start = Utc::now();
    let hours = chrono::TimeDelta::hours;

    let mut at = start;
    for wait in [hours(1), hours(2), hours(4), hours(4)] {
        fixture
            .evaluation
            .fail_next_run_start
            .store(true, Ordering::SeqCst);
        let failed = fixture.tick_at(at).await;
        assert_eq!(failed.rules_evaluated, 0, "{failed:?}");
        assert_eq!(
            next_attempt_at(&fixture, &rule_id, &show.title.id),
            Some(at + wait),
            "after the failure at {at}"
        );
        at += wait;
    }

    let next = fixture.tick_at(at).await;
    assert_eq!(next.rules_evaluated, 1, "{next:?}");
    assert!(fixture.season_monitored(&show.season_two).await);
    assert!(owed(&fixture).is_empty());
}

/// A subject whose write fails keeps its title owed even though the rule
/// itself evaluated; it is evaluated again once its back-off is over.
#[tokio::test]
async fn a_failed_subject_keeps_its_title_owed() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    let other = fixture
        .seed_named_show(
            MediaFacet::Series,
            Vec::new(),
            "Synthetic Second Show",
            OTHER_TVDB,
        )
        .await;
    let rule_id = fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![
        episode_session(1, 8, REQUESTER_ACCOUNT),
        episode_session_of(OTHER_TVDB, "jf-other", 1, 8, REQUESTER_ACCOUNT),
    ]);

    *fixture.evaluation.fail_create_for_subject.lock().unwrap() = Some(show.season_two.clone());
    let start = Utc::now();
    let failed = fixture.tick_at(start).await;
    assert_eq!(failed.titles_advanced, 2, "{failed:?}");
    assert_eq!(failed.rules_evaluated, 1, "{failed:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);
    assert!(fixture.season_monitored(&other.season_two).await);
    let still_owed = owed(&fixture);
    assert_eq!(
        still_owed.get(&rule_id),
        Some(&std::collections::BTreeSet::from([show.title.id.clone()])),
        "only the failed title stays owed"
    );

    assert_eq!(
        next_attempt_at(&fixture, &rule_id, &show.title.id),
        Some(start + chrono::TimeDelta::hours(1)),
        "the failed title backs off"
    );

    *fixture.evaluation.fail_create_for_subject.lock().unwrap() = None;
    let early = fixture.tick_at(start).await;
    assert_eq!(early.rules_evaluated, 0, "still backing off: {early:?}");
    let next = fixture.tick_at(start + chrono::TimeDelta::hours(1)).await;
    assert_eq!(next.titles_advanced, 0, "same session: {next:?}");
    assert_eq!(next.rules_evaluated, 1, "{next:?}");
    assert!(fixture.season_monitored(&show.season_two).await);
    assert!(owed(&fixture).is_empty());
}

/// Work owed to a rule is dropped once the rule is disabled, and the tick
/// then asks no server.
#[tokio::test]
async fn owed_work_is_dropped_when_its_rule_is_disabled() {
    let fixture = watcher_app();
    fixture.seed_show().await;
    let rule_id = fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]);
    let claim = fixture
        .app
        .claim_lifecycle_rule_run(&rule_id)
        .expect("claim the rule");
    fixture.tick().await;
    drop(claim);
    assert!(owed(&fixture).contains_key(&rule_id));

    super::lifecycle_rules::set_rule_state(
        &fixture.app,
        &fixture.user,
        &rule_id,
        LifecycleRuleState::Disabled,
        None,
    )
    .await;
    let probes = fixture.probes.load(Ordering::SeqCst);
    let tick = fixture.tick().await;
    assert_eq!(tick.progress_rules, 0, "{tick:?}");
    assert!(!tick.probed, "{tick:?}");
    assert_eq!(fixture.probes.load(Ordering::SeqCst), probes);
    assert!(owed(&fixture).is_empty());
}

/// Work owed to a rule survives a tick that cannot list the rules: that
/// tick asks no server and drops nothing, and once the rules can be listed
/// again the owed title is evaluated with the same session still playing.
#[tokio::test]
async fn owed_work_is_kept_when_the_rules_cannot_be_listed() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    let rule_id = fixture.live_rule(ROLLING_SEASONS).await;
    fixture.play(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]);
    let claim = fixture
        .app
        .claim_lifecycle_rule_run(&rule_id)
        .expect("claim the rule");
    fixture.tick().await;
    drop(claim);
    assert!(owed(&fixture).contains_key(&rule_id));

    fixture
        .app
        .runtime
        .integrations
        .lifecycle_progress_rules
        .invalidate();
    fixture.rules.fail_listing(true);
    let probes = fixture.probes.load(Ordering::SeqCst);
    let failed = fixture.tick().await;
    assert_eq!(failed.progress_rules, 0, "{failed:?}");
    assert!(!failed.probed, "{failed:?}");
    assert_eq!(fixture.probes.load(Ordering::SeqCst), probes);
    assert!(owed(&fixture).contains_key(&rule_id), "owed work is kept");
    assert!(!fixture.season_monitored(&show.season_two).await);

    fixture.rules.fail_listing(false);
    let next = fixture.tick().await;
    assert_eq!(next.progress_rules, 1, "{next:?}");
    assert_eq!(next.titles_advanced, 0, "same session: {next:?}");
    assert_eq!(next.rules_evaluated, 1, "{next:?}");
    assert!(fixture.season_monitored(&show.season_two).await);
    assert!(owed(&fixture).is_empty());
}

/// With no enabled rule reading a progress fact, a tick asks no server.
#[tokio::test]
async fn no_progress_rule_means_no_probe() {
    let fixture = watcher_app();
    fixture.seed_show().await;
    fixture.live_rule(MONITORED_ONLY).await;
    fixture.play(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]);

    let tick = fixture.tick().await;
    assert_eq!(tick.progress_rules, 0, "{tick:?}");
    assert!(!tick.probed, "{tick:?}");
    assert_eq!(fixture.probes.load(Ordering::SeqCst), 0);
    assert!(fixture.evaluation.all_runs().await.is_empty());
}

/// A closed watch gate stays closed with live reach present: the connection
/// has never completed a sweep, so nothing about the audience is known and
/// a live sighting does not make it known.
#[tokio::test]
async fn a_closed_gate_stays_closed_with_live_reach_present() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture.live_rule(ROLLING_SEASONS).await;
    record_sweep(&fixture.signals, CONNECTION_ID, None).await;
    fixture.play(vec![episode_session(1, 9, REQUESTER_ACCOUNT)]);

    let tick = fixture.tick().await;
    assert_eq!(tick.sightings, 0, "a closed gate links no one: {tick:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);

    // Live reach kept from before the gate closed is not read either.
    fixture
        .app
        .runtime
        .integrations
        .lifecycle_live_reach
        .record(
            &[LiveReachSighting {
                connection_id: CONNECTION_ID.to_string(),
                title_id: show.title.id.clone(),
                user_id: REQUESTER.to_string(),
                place: (1, 9),
            }],
            Utc::now(),
        );
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    fixture
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("handler pass");
    assert!(!fixture.season_monitored(&show.season_two).await);
    assert!(
        fixture
            .evaluation
            .all_candidates()
            .await
            .iter()
            .all(|candidate| candidate.subject_id != show.season_two)
    );
}

/// Season 2's monitoring through one evaluation and one action pass while
/// `playing` plays, with a file on S2E1. `s2e1_monitored` sets S2E1's own
/// flag with season 2 left unmonitored. Returns the pass's held count,
/// whether season 2 is monitored after, and season 2's candidate reason.
async fn season_two_under_playback(
    rego_source: &str,
    destructive: bool,
    s2e1_monitored: bool,
    playing: PlayingMedia,
) -> (usize, bool, Option<String>) {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    let file_id = fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: show.title.id.clone(),
            file_path: "/media/rolling/Season 02/S02E01.mkv".to_string(),
            size_bytes: 5,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert media file");
    fixture
        .app
        .services
        .library
        .media_files
        .link_file_to_episode(&file_id, &show.season_two_episode)
        .await
        .expect("link file");
    if s2e1_monitored {
        // Straight to the store: monitoring through the app would monitor
        // season 2 as well.
        fixture
            .app
            .services
            .catalog
            .shows
            .update_episode(
                &show.season_two_episode,
                crate::contracts::EpisodeUpdate {
                    monitored: Some(true),
                    ..Default::default()
                },
            )
            .await
            .expect("monitor S2E1");
    }
    // Reads no watch fact, so only the playback hold stands between the
    // match and the action.
    // A delete rule acknowledges the empty candidate list it has before
    // its first evaluation.
    let rule_id = fixture
        .live_rule_acknowledging(rego_source, destructive.then_some(0))
        .await;
    fixture.play(vec![playing]);
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    if destructive {
        // Deletes run only once the candidates found are acknowledged.
        let live = fixture
            .evaluation
            .all_candidates()
            .await
            .iter()
            .filter(|candidate| !candidate.state.is_terminal())
            .count();
        super::lifecycle_rules::arm_rule(
            &fixture.app,
            &fixture.user,
            &rule_id,
            LifecycleRuleState::Enabled,
            Some(i64::try_from(live).expect("candidate count")),
        )
        .await;
    }
    let report = fixture
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("handler pass");
    let reason = fixture
        .evaluation
        .all_candidates()
        .await
        .into_iter()
        .find(|candidate| candidate.subject_id == show.season_two)
        .map(|candidate| candidate.state_reason);
    (
        report.held,
        fixture.season_monitored(&show.season_two).await,
        reason,
    )
}

/// The episode playing is already monitored, so monitoring its season
/// newly monitors only the episodes after it: it runs at once.
#[tokio::test]
async fn monitoring_the_season_of_a_monitored_playing_episode_runs() {
    let (held, monitored, reason) = season_two_under_playback(
        SEASON_TWO_ONLY,
        false,
        true,
        episode_session(2, 1, REQUESTER_ACCOUNT),
    )
    .await;
    assert_eq!(held, 0, "{reason:?}");
    assert!(monitored, "{reason:?}");
}

/// The episode playing is not monitored and has a file: monitoring its
/// season would newly monitor it, which can start an upgrade of what plays.
#[tokio::test]
async fn monitoring_the_season_of_an_unmonitored_playing_episode_is_held() {
    let (held, monitored, reason) = season_two_under_playback(
        SEASON_TWO_ONLY,
        false,
        false,
        episode_session(2, 1, REQUESTER_ACCOUNT),
    )
    .await;
    assert_eq!(held, 1);
    assert!(!monitored);
    assert_eq!(
        reason.as_deref(),
        Some(execution_reason::ExecutionReason::PlaybackHold.code())
    );
}

/// An episode of another season playing does not hold the monitor, though
/// season 2 has a file.
#[tokio::test]
async fn monitoring_a_season_while_another_season_plays_runs() {
    let (held, monitored, reason) = season_two_under_playback(
        SEASON_TWO_ONLY,
        false,
        false,
        episode_session(1, 8, REQUESTER_ACCOUNT),
    )
    .await;
    assert_eq!(held, 0, "{reason:?}");
    assert!(monitored, "{reason:?}");
}

/// A session on the show that cannot be placed on an episode holds a
/// monitor of a subject with files, as before.
#[tokio::test]
async fn an_unplaced_session_holds_a_monitor_of_a_season_with_files() {
    let mut unplaced = episode_session(1, 8, REQUESTER_ACCOUNT);
    if let PlayingMedia::Video { item, .. } = &mut unplaced {
        item.season_number = None;
        item.episode_number = None;
    }
    let (held, monitored, reason) =
        season_two_under_playback(SEASON_TWO_ONLY, false, false, unplaced).await;
    assert_eq!(held, 1);
    assert!(!monitored);
    assert_eq!(
        reason.as_deref(),
        Some(execution_reason::ExecutionReason::PlaybackHold.code())
    );
}

/// Monitors the show itself when it is not monitored.
const MONITOR_THE_TITLE: &str =
    "package rules\nimport rego.v1\n\nmonitor if not input.facts.monitored\n";

/// Monitoring an unmonitored show, with `playing` on it, and whether the show
/// ended up monitored, with the action pass's held count.
async fn title_monitor_under_playback(playing: Vec<PlayingMedia>) -> (usize, bool) {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture
        .app
        .set_title_monitored(&fixture.user, &show.title.id, false)
        .await
        .expect("unmonitor the show");
    fixture.live_rule(MONITOR_THE_TITLE).await;
    fixture.play(playing);
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    let report = fixture
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("handler pass");
    let monitored = fixture
        .app
        .get_title(&fixture.user, &show.title.id)
        .await
        .expect("read title")
        .expect("title exists")
        .monitored;
    (report.held, monitored)
}

/// Monitoring an unmonitored show makes its monitored episodes wanted at
/// once, which can start an upgrade of the episode playing: it waits.
#[tokio::test]
async fn monitoring_an_unmonitored_show_while_an_episode_plays_is_held() {
    let (held, monitored) =
        title_monitor_under_playback(vec![episode_session(1, 8, REQUESTER_ACCOUNT)]).await;
    assert_eq!(held, 1);
    assert!(!monitored);
}

/// With nothing playing the same monitor runs.
#[tokio::test]
async fn monitoring_an_unmonitored_show_with_nothing_playing_runs() {
    let (held, monitored) = title_monitor_under_playback(Vec::new()).await;
    assert_eq!(held, 0);
    assert!(monitored);
}

/// Deletes stay held title-wide: deleting season 2's files waits while an
/// episode of season 1 plays.
#[tokio::test]
async fn a_delete_is_held_while_a_different_episode_plays() {
    let (held, _, reason) = season_two_under_playback(
        "package rules\nimport rego.v1\n\n\
         delete_season_files if input.subject.season_number == 2\n",
        true,
        false,
        episode_session(1, 8, REQUESTER_ACCOUNT),
    )
    .await;
    assert_eq!(held, 1, "{reason:?}");
    assert_eq!(
        reason.as_deref(),
        Some(execution_reason::ExecutionReason::PlaybackHold.code())
    );
}

/// A title of a facet turned off for the instance is not evaluated, however
/// far someone got.
#[tokio::test]
async fn a_disabled_facets_title_is_not_evaluated() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture.live_rule(ROLLING_SEASONS).await;
    fixture
        .app
        .services
        .config
        .settings
        .upsert_global_settings_json(
            crate::SETTINGS_SCOPE_SYSTEM,
            &[(
                crate::DISABLED_FACETS_KEY.to_string(),
                "[\"series\"]".to_string(),
            )],
            crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
            None,
        )
        .await
        .expect("disable series");
    fixture.play(vec![episode_session(1, 9, REQUESTER_ACCOUNT)]);

    let tick = fixture.tick().await;
    assert_eq!(tick.titles_advanced, 1, "{tick:?}");
    assert_eq!(tick.titles_evaluated, 0, "{tick:?}");
    assert_eq!(tick.rules_evaluated, 0, "{tick:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);
    assert!(fixture.evaluation.all_runs().await.is_empty());
}

async fn turn_series_off(fixture: &WatcherFixture) {
    fixture
        .app
        .services
        .config
        .settings
        .upsert_global_settings_json(
            crate::SETTINGS_SCOPE_SYSTEM,
            &[(
                crate::DISABLED_FACETS_KEY.to_string(),
                "[\"series\"]".to_string(),
            )],
            crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
            None,
        )
        .await
        .expect("disable series");
}

/// A scheduled pass leaves a turned off facet's titles out: no candidate is
/// made for them.
#[tokio::test]
async fn a_scheduled_pass_skips_a_disabled_facets_titles() {
    let fixture = watcher_app();
    let _show = fixture.seed_show().await;
    fixture.live_rule(MONITOR_SEASON_TWO).await;
    fixture.play(Vec::new());
    turn_series_off(&fixture).await;

    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");

    assert!(fixture.evaluation.all_candidates().await.is_empty());
}

/// A candidate made before its facet was turned off is frozen: the next
/// pass neither cancels it as out of scope nor acts on it.
#[tokio::test]
async fn a_disabled_facets_candidate_is_kept_and_not_acted_on() {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    fixture.live_rule(MONITOR_SEASON_TWO).await;
    fixture.play(Vec::new());
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    let before = fixture
        .evaluation
        .all_candidates()
        .await
        .into_iter()
        .find(|candidate| candidate.subject_id == show.season_two)
        .expect("season 2 candidate");
    turn_series_off(&fixture).await;

    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("second evaluation pass");
    let report = fixture
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("handler pass");

    let after = fixture
        .evaluation
        .all_candidates()
        .await
        .into_iter()
        .find(|candidate| candidate.id == before.id)
        .expect("the candidate is still there");
    assert_eq!(after.state, before.state);
    assert_eq!(after.first_matched_at, before.first_matched_at);
    assert_eq!(report.candidates_considered, 0, "{report:?}");
    assert!(!fixture.season_monitored(&show.season_two).await);
}

/// Monitors season 2 whatever it holds, so a monitored season is matched too.
const MONITOR_SEASON_TWO: &str =
    "package rules\nimport rego.v1\n\nmonitor_season if input.subject.season_number == 2\n";

/// Season 2's episode monitoring after one evaluation and one action pass of
/// [`MONITOR_SEASON_TWO`], with nothing playing, once `prepare` has set the
/// season up. Returns the pass report, the monitored episode count, the
/// season's flag and the states of the candidate's steps.
async fn monitor_season_two_after(
    prepare: impl AsyncFnOnce(&WatcherFixture, &Show),
) -> (
    crate::lifecycle_rules::LifecycleActionHandlingReport,
    usize,
    bool,
    Vec<scryer_domain::LifecycleActionStepState>,
) {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    prepare(&fixture, &show).await;
    fixture.live_rule(MONITOR_SEASON_TWO).await;
    fixture.play(Vec::new());
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    let report = fixture
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("handler pass");
    let monitored = fixture
        .app
        .services
        .catalog
        .shows
        .list_episodes_for_collection(&show.season_two)
        .await
        .expect("season 2 episodes")
        .iter()
        .filter(|episode| episode.monitored)
        .count();
    let candidate = fixture
        .evaluation
        .all_candidates()
        .await
        .into_iter()
        .find(|candidate| candidate.subject_id == show.season_two)
        .expect("season 2 candidate");
    let steps = fixture
        .evaluation
        .list_action_steps(
            &candidate.id,
            candidate.match_generation,
            candidate.revision_number,
        )
        .await
        .expect("read steps")
        .into_iter()
        .map(|step| step.state)
        .collect();
    (
        report,
        monitored,
        fixture.season_monitored(&show.season_two).await,
        steps,
    )
}

/// Season 2 flagged monitored with only S2E1 monitored, as a pilot monitor
/// type leaves it, and a file on the unmonitored S2E2, through one
/// evaluation and one action pass of [`MONITOR_SEASON_TWO`] while `playing`
/// plays. Returns the held count and season 2's monitored episode count.
async fn pilot_season_two_under_playback(playing: PlayingMedia) -> (usize, usize) {
    let fixture = watcher_app();
    let show = fixture.seed_show().await;
    let shows = &fixture.app.services.catalog.shows;
    shows
        .update_collection(
            &show.season_two,
            crate::contracts::CollectionUpdate {
                monitored: Some(true),
                ..Default::default()
            },
        )
        .await
        .expect("flag season 2");
    shows
        .update_episode(
            &show.season_two_episode,
            crate::contracts::EpisodeUpdate {
                monitored: Some(true),
                ..Default::default()
            },
        )
        .await
        .expect("monitor S2E1");
    let second = shows
        .list_episodes_for_collection(&show.season_two)
        .await
        .expect("season 2 episodes")
        .into_iter()
        .find(|episode| episode.episode_number.as_deref() == Some("2"))
        .expect("S2E2");
    let media_files = &fixture.app.services.library.media_files;
    let file_id = media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: show.title.id.clone(),
            file_path: "/media/rolling/Season 02/S02E02.mkv".to_string(),
            size_bytes: 5,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .expect("insert media file");
    media_files
        .link_file_to_episode(&file_id, &second.id)
        .await
        .expect("link file");
    fixture.live_rule(MONITOR_SEASON_TWO).await;
    fixture.play(vec![playing]);
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    let report = fixture
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("handler pass");
    let monitored = shows
        .list_episodes_for_collection(&show.season_two)
        .await
        .expect("season 2 episodes")
        .iter()
        .filter(|episode| episode.monitored)
        .count();
    (report.held, monitored)
}

/// A season whose flag is already set still holds for an unmonitored
/// episode it would monitor: with the monitored pilot playing, the rest of
/// the season is monitored at once.
#[tokio::test]
async fn a_flagged_season_runs_while_its_monitored_pilot_plays() {
    let (held, monitored) =
        pilot_season_two_under_playback(episode_session(2, 1, REQUESTER_ACCOUNT)).await;
    assert_eq!(held, 0);
    assert_eq!(monitored, 10);
}

/// The same season is held while its unmonitored S2E2 plays, though the
/// season's flag reads monitored.
#[tokio::test]
async fn a_flagged_season_is_held_while_an_unmonitored_episode_plays() {
    let (held, monitored) =
        pilot_season_two_under_playback(episode_session(2, 2, REQUESTER_ACCOUNT)).await;
    assert_eq!(held, 1);
    assert_eq!(monitored, 1);
}

/// A season that reads monitored with only its first episode monitored, as
/// a pilot monitor type leaves it, is finished by a season monitor.
#[tokio::test]
async fn monitoring_a_partly_monitored_season_monitors_the_rest() {
    let (report, monitored, season, steps) = monitor_season_two_after(async |fixture, show| {
        let shows = &fixture.app.services.catalog.shows;
        shows
            .update_collection(
                &show.season_two,
                crate::contracts::CollectionUpdate {
                    monitored: Some(true),
                    ..Default::default()
                },
            )
            .await
            .expect("flag season 2");
        shows
            .update_episode(
                &show.season_two_episode,
                crate::contracts::EpisodeUpdate {
                    monitored: Some(true),
                    ..Default::default()
                },
            )
            .await
            .expect("monitor S2E1");
    })
    .await;
    assert_eq!((report.executed, report.failed), (1, 0), "{report:?}");
    assert_eq!(
        steps,
        vec![scryer_domain::LifecycleActionStepState::Succeeded]
    );
    assert_eq!(monitored, 10);
    assert!(season);
}

/// A season monitored with every episode has nothing left to monitor: the
/// step is already satisfied and writes nothing.
#[tokio::test]
async fn monitoring_a_fully_monitored_season_changes_nothing() {
    let (report, monitored, season, steps) = monitor_season_two_after(async |fixture, show| {
        fixture
            .app
            .set_collection_monitored(
                &fixture.user,
                &show.season_two,
                true,
                scryer_domain::EpisodeSkipPolicy::NONE,
            )
            .await
            .expect("monitor season 2");
    })
    .await;
    assert_eq!(report.failed, 0, "{report:?}");
    assert_eq!(
        steps,
        vec![scryer_domain::LifecycleActionStepState::AlreadySatisfied]
    );
    assert_eq!(monitored, 10);
    assert!(season);
}

/// Which of season 2's episodes the policy should skip in [`skips_season`].
#[derive(Clone, Copy)]
enum SkippedKind {
    Filler,
    Recap,
}

/// An Anime show tagged `tag`, its season 2 flagged monitored with only
/// S2E1 monitored and S2E2 marked `kind`.
async fn anime_show_with_marked_episode(
    fixture: &WatcherFixture,
    tag: &str,
    kind: SkippedKind,
) -> (Show, String) {
    let show = fixture
        .seed_show_as(MediaFacet::Anime, vec![tag.to_string()])
        .await;
    let shows = &fixture.app.services.catalog.shows;
    shows
        .update_collection(
            &show.season_two,
            crate::contracts::CollectionUpdate {
                monitored: Some(true),
                ..Default::default()
            },
        )
        .await
        .expect("flag season 2");
    shows
        .update_episode(
            &show.season_two_episode,
            crate::contracts::EpisodeUpdate {
                monitored: Some(true),
                ..Default::default()
            },
        )
        .await
        .expect("monitor S2E1");
    let marked = shows
        .list_episodes_for_collection(&show.season_two)
        .await
        .expect("season 2 episodes")
        .into_iter()
        .find(|episode| episode.episode_number.as_deref() == Some("2"))
        .expect("S2E2");
    shows
        .update_episode(
            &marked.id,
            crate::contracts::EpisodeUpdate {
                is_filler: Some(matches!(kind, SkippedKind::Filler)),
                is_recap: Some(matches!(kind, SkippedKind::Recap)),
                ..Default::default()
            },
        )
        .await
        .expect("mark S2E2");
    (show, marked.id)
}

/// Season 2's episodes, by id, with whether each is monitored.
async fn season_two_monitoring(fixture: &WatcherFixture, show: &Show) -> BTreeMap<String, bool> {
    fixture
        .app
        .services
        .catalog
        .shows
        .list_episodes_for_collection(&show.season_two)
        .await
        .expect("season 2 episodes")
        .into_iter()
        .map(|episode| (episode.id, episode.monitored))
        .collect()
}

/// One evaluation and one action pass of every armed rule.
async fn evaluate_and_act(
    fixture: &WatcherFixture,
) -> crate::lifecycle_rules::LifecycleActionHandlingReport {
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    fixture
        .app
        .run_every_rule_action_pass_for_tests()
        .await
        .expect("handler pass")
}

/// Each candidate's id, state, match generation and revision.
async fn candidate_revisions(
    fixture: &WatcherFixture,
) -> Vec<(String, scryer_domain::LifecycleCandidateState, i64, i64)> {
    fixture
        .evaluation
        .all_candidates()
        .await
        .into_iter()
        .map(|candidate| {
            (
                candidate.id,
                candidate.state,
                candidate.match_generation,
                candidate.revision_number,
            )
        })
        .collect()
}

/// The states of the steps of season 2's candidate.
async fn season_two_steps(
    fixture: &WatcherFixture,
    show: &Show,
) -> Vec<scryer_domain::LifecycleActionStepState> {
    let candidate = fixture
        .evaluation
        .all_candidates()
        .await
        .into_iter()
        .find(|candidate| candidate.subject_id == show.season_two)
        .expect("season 2 candidate");
    fixture
        .evaluation
        .list_action_steps(
            &candidate.id,
            candidate.match_generation,
            candidate.revision_number,
        )
        .await
        .expect("read steps")
        .into_iter()
        .map(|step| step.state)
        .collect()
}

/// A rule's season monitor on an Anime show whose policy skips S2E2 leaves
/// S2E2 unmonitored and monitors the rest; the step reads satisfied, and a
/// second pass writes nothing and makes no new run.
async fn a_season_monitor_keeps_the_skip(tag: &str, kind: SkippedKind) {
    let fixture = watcher_app();
    let (show, marked) = anime_show_with_marked_episode(&fixture, tag, kind).await;
    fixture.live_rule(MONITOR_SEASON_TWO).await;
    fixture.play(Vec::new());

    let report = evaluate_and_act(&fixture).await;
    assert_eq!((report.executed, report.failed), (1, 0), "{report:?}");
    assert_eq!(
        season_two_steps(&fixture, &show).await,
        vec![scryer_domain::LifecycleActionStepState::Succeeded]
    );
    let monitoring = season_two_monitoring(&fixture, &show).await;
    assert!(!monitoring[&marked], "{tag}: the skipped episode stays");
    assert_eq!(
        monitoring.values().filter(|monitored| **monitored).count(),
        9,
        "{tag}"
    );
    assert!(fixture.season_monitored(&show.season_two).await);

    let candidates = candidate_revisions(&fixture).await;
    let runs = fixture.evaluation.all_action_runs().await.len();
    let attempts = fixture.evaluation.all_step_attempts().await.len();
    let report = evaluate_and_act(&fixture).await;
    assert_eq!((report.executed, report.failed), (0, 0), "{report:?}");
    assert_eq!(season_two_monitoring(&fixture, &show).await, monitoring);
    assert_eq!(candidate_revisions(&fixture).await, candidates);
    assert_eq!(
        fixture.evaluation.all_action_runs().await.len(),
        runs,
        "{tag}"
    );
    assert_eq!(
        fixture.evaluation.all_step_attempts().await.len(),
        attempts,
        "{tag}"
    );
}

#[tokio::test]
async fn a_season_monitor_leaves_skipped_filler_unmonitored() {
    a_season_monitor_keeps_the_skip("scryer:filler-policy:skip_filler", SkippedKind::Filler).await;
}

#[tokio::test]
async fn a_season_monitor_leaves_skipped_recaps_unmonitored() {
    a_season_monitor_keeps_the_skip("scryer:recap-policy:skip_recap", SkippedKind::Recap).await;
}

/// Under download_all the filler is an ordinary episode: the season monitor
/// monitors it with the rest.
#[tokio::test]
async fn a_season_monitor_monitors_filler_under_download_all() {
    let fixture = watcher_app();
    let (show, marked) = anime_show_with_marked_episode(
        &fixture,
        "scryer:filler-policy:download_all",
        SkippedKind::Filler,
    )
    .await;
    fixture.live_rule(MONITOR_SEASON_TWO).await;
    fixture.play(Vec::new());

    let report = evaluate_and_act(&fixture).await;
    assert_eq!((report.executed, report.failed), (1, 0), "{report:?}");
    let monitoring = season_two_monitoring(&fixture, &show).await;
    assert!(monitoring[&marked]);
    assert!(monitoring.values().all(|monitored| *monitored));
}

/// A person's own season toggle monitors every episode, the skipped filler
/// too, as it did before.
#[tokio::test]
async fn the_season_toggle_still_monitors_skipped_filler() {
    let fixture = watcher_app();
    let (show, marked) = anime_show_with_marked_episode(
        &fixture,
        "scryer:filler-policy:skip_filler",
        SkippedKind::Filler,
    )
    .await;
    fixture
        .app
        .set_collection_monitored(
            &fixture.user,
            &show.season_two,
            true,
            scryer_domain::EpisodeSkipPolicy::NONE,
        )
        .await
        .expect("monitor season 2");
    let monitoring = season_two_monitoring(&fixture, &show).await;
    assert!(monitoring[&marked]);
    assert!(monitoring.values().all(|monitored| *monitored));
}

/// Matches season 2 while its policy-skipped count reads `{count}`.
fn skipped_count_probe(count: i64) -> String {
    format!(
        "package rules\nimport rego.v1\n\nmonitor_season if {{\n\tinput.subject.season_number == 2\n\tinput.season.facts.policy_skipped_episode_count == {count}\n}}\n"
    )
}

/// Whether a rule reading season 2's policy-skipped count as `count`
/// matches season 2 of a `facet` show tagged `tag`, its S2E2 filler.
async fn season_two_reads_skipped(facet: MediaFacet, tag: &str, count: i64) -> bool {
    let fixture = watcher_app();
    let show = fixture.seed_show_as(facet, vec![tag.to_string()]).await;
    let marked = fixture
        .app
        .services
        .catalog
        .shows
        .list_episodes_for_collection(&show.season_two)
        .await
        .expect("season 2 episodes")
        .into_iter()
        .find(|episode| episode.episode_number.as_deref() == Some("2"))
        .expect("S2E2");
    fixture
        .app
        .services
        .catalog
        .shows
        .update_episode(
            &marked.id,
            crate::contracts::EpisodeUpdate {
                is_filler: Some(true),
                ..Default::default()
            },
        )
        .await
        .expect("mark S2E2 filler");
    fixture.live_rule(&skipped_count_probe(count)).await;
    fixture.play(Vec::new());
    fixture
        .app
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");
    fixture
        .evaluation
        .all_candidates()
        .await
        .iter()
        .any(|candidate| candidate.subject_id == show.season_two)
}

/// The unmonitored filler of an unmonitored season reads 1 under
/// skip_filler, and 0 under download_all or on a Series show, whose tag no
/// policy reads.
#[tokio::test]
async fn policy_skipped_episode_count_follows_the_policy() {
    let skip = "scryer:filler-policy:skip_filler";
    assert!(season_two_reads_skipped(MediaFacet::Anime, skip, 1).await);
    assert!(!season_two_reads_skipped(MediaFacet::Anime, skip, 0).await);
    let download_all = "scryer:filler-policy:download_all";
    assert!(season_two_reads_skipped(MediaFacet::Anime, download_all, 0).await);
    assert!(season_two_reads_skipped(MediaFacet::Series, skip, 0).await);
}
