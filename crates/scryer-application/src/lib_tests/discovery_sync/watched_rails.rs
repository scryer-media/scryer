//! "Because you watched" on the home and on its own page, read through the
//! use cases the API calls.

use super::*;
use crate::ports::{MediaServerSignalRepository, SignalRosterLink, ViewerTitleHistory};
use scryer_domain::{
    LibraryPermission, MediaServerSignalSyncState, NewUserMediaSignal, User, UserMediaSignal,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const WATCHED_TITLE_ID: &str = "section-library-title";
const WATCHED_RAIL_ID: &str = "because_you_watched_section-library-title";

struct Play {
    user_id: String,
    title_id: String,
    played_at: DateTime<Utc>,
}

/// The one read the rail needs, with a count of how often it was asked for.
#[derive(Default)]
pub(super) struct WatchHistory {
    plays: Mutex<Vec<Play>>,
    reads: AtomicUsize,
    /// What each user finished, by user id.
    pub(super) watched:
        Mutex<HashMap<String, crate::media_server_signals::WatchedDiscoveryIdentities>>,
    pub(super) unreadable: AtomicBool,
    /// How often finished titles were asked for.
    watched_reads: AtomicUsize,
}

impl WatchHistory {
    async fn play(&self, user: &User, title_id: &str, age: chrono::Duration) {
        self.plays.lock().await.push(Play {
            user_id: user.id.clone(),
            title_id: title_id.to_string(),
            played_at: Utc::now() - age,
        });
    }
}

#[async_trait]
impl MediaServerSignalRepository for WatchHistory {
    async fn replace_participant_signals(
        &self,
        _: &str,
        _: &str,
        _: &[NewUserMediaSignal],
        _: Option<&SignalRosterLink>,
    ) -> AppResult<u64> {
        Err(AppError::Repository("not used here".into()))
    }

    async fn merge_watched_identities(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &[crate::media_server_signals::WatchedIdentity],
        _: DateTime<Utc>,
    ) -> AppResult<u64> {
        Err(AppError::Repository("not used here".into()))
    }

    async fn prune_watched_identities(&self, _: DateTime<Utc>) -> AppResult<u64> {
        Err(AppError::Repository("not used here".into()))
    }

    async fn watched_discovery_identities(
        &self,
        scryer_user_id: &str,
        _: usize,
        _: i64,
        _: usize,
    ) -> AppResult<crate::media_server_signals::WatchedDiscoveryIdentities> {
        self.watched_reads.fetch_add(1, Ordering::SeqCst);
        if self.unreadable.load(Ordering::SeqCst) {
            return Err(AppError::Repository("synthetic store failure".into()));
        }
        Ok(self
            .watched
            .lock()
            .await
            .get(scryer_user_id)
            .cloned()
            .unwrap_or_default())
    }

    async fn movie_signals_for_titles(
        &self,
        _: &[String],
    ) -> AppResult<HashMap<String, Vec<UserMediaSignal>>> {
        Err(AppError::Repository("not used here".into()))
    }

    async fn episode_signals_for_titles(
        &self,
        _: &[String],
    ) -> AppResult<HashMap<String, Vec<UserMediaSignal>>> {
        Err(AppError::Repository("not used here".into()))
    }

    async fn viewer_title_history(
        &self,
        scryer_user_id: &str,
        since: DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<ViewerTitleHistory>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if self.unreadable.load(Ordering::SeqCst) {
            return Err(AppError::Repository("synthetic store failure".into()));
        }
        let mut titles = self
            .plays
            .lock()
            .await
            .iter()
            .filter(|play| play.user_id == scryer_user_id && play.played_at >= since)
            .map(|play| ViewerTitleHistory {
                title_id: play.title_id.clone(),
                last_played_at: Some(play.played_at),
                finished_episodes: 0,
                movie_play_count: 1,
                is_favorite: false,
            })
            .collect::<Vec<_>>();
        titles.sort_by_key(|title| std::cmp::Reverse(title.last_played_at));
        titles.truncate(limit);
        Ok(titles)
    }

    async fn signal_sync_states(&self) -> AppResult<Vec<MediaServerSignalSyncState>> {
        Ok(Vec::new())
    }

    async fn upsert_signal_sync_state(&self, _: &MediaServerSignalSyncState) -> AppResult<()> {
        Err(AppError::Repository("not used here".into()))
    }
}

/// The section fixture, whose every card was found through one library title,
/// with a watch history nobody has added to yet.
pub(super) async fn watched_fixture(
    username: &str,
    count: usize,
) -> (DiscoverySectionFixture, Arc<WatchHistory>) {
    let mut fixture = discovery_section_fixture(username, count).await;
    let history = Arc::new(WatchHistory::default());
    fixture.app = fixture
        .app
        .with_test_overrides(|builder| builder.with_media_server_signal_store(history.clone()));
    (fixture, history)
}

/// Adds a library title the context submitted, and makes every item whose
/// position `picks` a recommendation for it as well.
async fn add_seed(
    fixture: &DiscoverySectionFixture,
    title_id: &str,
    library_id: &str,
    picks: impl Fn(usize) -> bool,
) {
    let subject_key = format!("tmdb:movie:{title_id}");
    fixture
        .discovery
        .submitted_subjects
        .lock()
        .await
        .push(DiscoverySubmittedSubjectRecord {
            run_id: "section-run".to_string(),
            subject_key: subject_key.clone(),
            title_id: Some(title_id.to_string()),
            library_id: Some(library_id.to_string()),
            library_facet: Some("movie".to_string()),
            title_kind: Some("movie".to_string()),
            display_title: Some(format!("Example {title_id}")),
            external_ids_json: "[]".to_string(),
            raw_subject_json: "{}".to_string(),
        });
    for (index, item) in fixture.discovery.items.lock().await.iter_mut().enumerate() {
        if picks(index) {
            item.matched_subjects
                .push(DiscoveryMatchedSubject::unmeasured(subject_key.clone()));
            item.library_provenance
                .push(DiscoveryItemLibraryProvenanceRecord {
                    subject_key: subject_key.clone(),
                    title_id: Some(title_id.to_string()),
                    library_id: Some(library_id.to_string()),
                });
        }
    }
}

pub(super) async fn home_for(
    fixture: &DiscoverySectionFixture,
    viewer: &User,
) -> crate::ports::DiscoveryHomeResult {
    fixture
        .app
        .discovery_home(
            viewer,
            DiscoveryHomeQuery {
                include_public: false,
                include_personalized: true,
                include_unresolved: true,
                limit_per_section: 25,
                filters: DiscoveryHomeFilters::default(),
                apply_my_hidden_facets: false,
            },
        )
        .await
        .expect("home should load")
}

fn watched_rail_ids(home: &crate::ports::DiscoveryHomeResult) -> Vec<&str> {
    home.personalized_sections
        .iter()
        .filter(|section| section.section_type == "BECAUSE_YOU_WATCHED" || section.seed.is_some())
        .map(|section| section.section_id.as_str())
        .collect()
}

pub(super) async fn store_setting(fixture: &DiscoverySectionFixture, key: &str, value: &str) {
    fixture
        .app
        .services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            key,
            None,
            value.to_string(),
            "test",
            None,
        )
        .await
        .expect("store the setting");
}

pub(super) fn movie_viewer(fixture: &DiscoverySectionFixture, username: &str) -> User {
    library_permission_user(
        username,
        &fixture.movie_library_id,
        &[LibraryPermission::View, LibraryPermission::Request],
    )
}

#[tokio::test]
async fn a_watched_rail_is_shown_to_the_viewer_who_watched_and_to_nobody_else() {
    let (fixture, history) = watched_fixture("watched-rail-owner", 60).await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::hours(1),
        )
        .await;

    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(watched_rail_ids(&home), [WATCHED_RAIL_ID]);
    let rail = &home.personalized_sections[0];
    assert_eq!(rail.section_id, WATCHED_RAIL_ID, "it leads the shelf");
    let seed = rail.seed.as_ref().expect("a watched rail names its title");
    assert_eq!(seed.title_id, WATCHED_TITLE_ID);
    assert_eq!(seed.title, "Section Library Title");
    assert_eq!(seed.facet, MediaFacet::Movie);

    let other = movie_viewer(&fixture, "watched-rail-other");
    let other_home = home_for(&fixture, &other).await;
    assert!(
        !other_home.personalized_sections.is_empty(),
        "the other viewer reads the same library"
    );
    assert_eq!(watched_rail_ids(&other_home), Vec::<&str>::new());
}

#[tokio::test]
async fn a_watched_title_in_a_library_the_viewer_cannot_read_is_never_named() {
    let (fixture, history) = watched_fixture("watched-rail-unreadable", 60).await;
    let hidden_library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    add_seed(&fixture, "hidden-title", &hidden_library_id, |_| true).await;
    let viewer = movie_viewer(&fixture, "movies-only");
    history
        .play(&viewer, "hidden-title", chrono::Duration::hours(1))
        .await;

    let home = home_for(&fixture, &viewer).await;
    assert!(!home.personalized_sections.is_empty());
    assert_eq!(watched_rail_ids(&home), Vec::<&str>::new());
    let page = fixture
        .app
        .discovery_items(
            &viewer,
            discovery_section_items_query("because_you_watched_hidden-title", 25, 0, 25),
        )
        .await
        .expect("an unknown section loads as nothing");
    assert!(page.items.is_empty());
    assert!(page.section.is_none());
    assert_eq!(page.total_count, 0);
}

#[tokio::test]
async fn personalized_discovery_switched_off_never_reads_the_watch_history() {
    let (fixture, history) = watched_fixture("watched-rail-off", 60).await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::hours(1),
        )
        .await;
    store_setting(&fixture, DISCOVERY_PERSONALIZED_ENABLED_KEY, "false").await;

    let home = home_for(&fixture, &fixture.viewer).await;
    assert!(home.personalized_sections.is_empty());
    let page = fixture
        .app
        .discovery_items(
            &fixture.viewer,
            discovery_section_items_query(WATCHED_RAIL_ID, 25, 0, 25),
        )
        .await
        .expect("a section page loads");
    assert!(page.items.is_empty());
    assert_eq!(history.reads.load(Ordering::SeqCst), 0);
    assert_eq!(history.watched_reads.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_title_of_a_switched_off_facet_names_no_rail() {
    let (fixture, history) = watched_fixture("watched-rail-facet", 60).await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::hours(1),
        )
        .await;
    store_setting(&fixture, crate::DISABLED_FACETS_KEY, "[\"movie\"]").await;

    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(watched_rail_ids(&home), Vec::<&str>::new());
}

#[tokio::test]
async fn an_unreadable_watch_history_leaves_the_rest_of_the_home_as_it_was() {
    let (fixture, history) = watched_fixture("watched-rail-failure", 60).await;
    let without_plays = home_for(&fixture, &fixture.viewer).await;
    history.unreadable.store(true, Ordering::SeqCst);
    let unreadable = home_for(&fixture, &fixture.viewer).await;

    let rails = |home: &crate::ports::DiscoveryHomeResult| {
        home.personalized_sections
            .iter()
            .map(|section| {
                (
                    section.section_id.clone(),
                    section
                        .items
                        .iter()
                        .map(|item| item.target_key.clone())
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert!(!rails(&without_plays).is_empty());
    assert_eq!(rails(&unreadable), rails(&without_plays));
    assert_eq!(history.reads.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_play_older_than_ninety_days_names_no_rail() {
    let (fixture, history) = watched_fixture("watched-rail-age", 60).await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::days(91),
        )
        .await;
    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(watched_rail_ids(&home), Vec::<&str>::new());

    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::days(89),
        )
        .await;
    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(watched_rail_ids(&home), [WATCHED_RAIL_ID]);
}

#[tokio::test]
async fn a_watched_rails_page_starts_with_the_home_rail_and_lists_only_its_titles_cards() {
    let (fixture, history) = watched_fixture("watched-rail-paging", 140).await;
    // Every second item was found through the newer title too.
    add_seed(&fixture, "newer", &fixture.movie_library_id, |index| {
        index % 2 == 0
    })
    .await;
    history
        .play(&fixture.viewer, "newer", chrono::Duration::hours(1))
        .await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::hours(2),
        )
        .await;

    let home = home_for(&fixture, &fixture.viewer).await;
    let newer_rail_id = "because_you_watched_newer";
    assert_eq!(watched_rail_ids(&home), [newer_rail_id, WATCHED_RAIL_ID]);

    let mut newer_home_keys = HashSet::new();
    for rail in &home.personalized_sections[..2] {
        let home_keys = rail
            .items
            .iter()
            .map(|item| item.target_key.clone())
            .collect::<Vec<_>>();
        let (pages, total_count) = discovery_section_pages(&fixture, |offset| {
            discovery_section_items_query(&rail.section_id, 25, offset, 25)
        })
        .await;
        assert_eq!(pages.first(), Some(&home_keys));
        assert!(pages.len() > 1, "the page goes on past the home rail");
        let all = pages.into_iter().flatten().collect::<Vec<_>>();
        assert_eq!(all.len() as i64, total_count);
        let unique = all.iter().cloned().collect::<HashSet<_>>();
        assert_eq!(unique.len(), all.len(), "no title repeats across pages");

        if rail.section_id == newer_rail_id {
            let newer_only = fixture
                .discovery
                .items
                .lock()
                .await
                .iter()
                .filter(|item| {
                    item.matched_subjects
                        .iter()
                        .any(|subject| subject.key == "tmdb:movie:newer")
                })
                .map(|item| item.target_key.clone())
                .collect::<HashSet<_>>();
            assert!(unique.is_subset(&newer_only));
            newer_home_keys = home_keys.into_iter().collect();
        } else {
            assert!(
                unique.is_disjoint(&newer_home_keys),
                "a later rail never lists a title the earlier one shows"
            );
        }
    }
}

/// The cards of the watched title's rail, then those of its whole page.
async fn watched_rail_and_page_keys(
    fixture: &DiscoverySectionFixture,
) -> (Vec<String>, Vec<String>) {
    let home = home_for(fixture, &fixture.viewer).await;
    let rail_keys = home
        .personalized_sections
        .iter()
        .find(|section| section.section_id == WATCHED_RAIL_ID)
        .expect("the watched title names a rail")
        .items
        .iter()
        .map(|item| item.target_key.clone())
        .collect();
    let (pages, total_count) = discovery_section_pages(fixture, |offset| {
        discovery_section_items_query(WATCHED_RAIL_ID, 25, offset, 25)
    })
    .await;
    let page_keys = pages.into_iter().flatten().collect::<Vec<_>>();
    assert_eq!(page_keys.len() as i64, total_count);
    (rail_keys, page_keys)
}

/// A pool of sixty cards in relevance order, all found through the watched
/// title and the twenty best through another title as well.
async fn shared_pool_fixture(username: &str) -> DiscoverySectionFixture {
    let (fixture, history) = watched_fixture(username, 60).await;
    add_seed(&fixture, "other", &fixture.movie_library_id, |index| {
        index < 20
    })
    .await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::hours(1),
        )
        .await;
    fixture
}

/// Records how close the card at `index` is to the title submitted as `key`.
async fn measure_closeness(
    fixture: &DiscoverySectionFixture,
    index: usize,
    key: &str,
    closeness: f64,
) {
    fixture.discovery.items.lock().await[index]
        .matched_subjects
        .iter_mut()
        .find(|subject| subject.key == key)
        .expect("the card was found through this title")
        .closeness = Some(closeness);
}

#[tokio::test]
async fn a_watched_rail_leads_with_what_is_closest_to_its_title() {
    let fixture = shared_pool_fixture("watched-rail-closest").await;
    for (index, closeness) in [(50, 0.9), (30, 0.6), (10, 0.6), (55, 0.0)] {
        measure_closeness(&fixture, index, "tmdb:movie:9000", closeness).await;
    }
    // Close to another title, which says nothing about this one.
    measure_closeness(&fixture, 5, "tmdb:movie:other", 0.95).await;

    let (rail_keys, page_keys) = watched_rail_and_page_keys(&fixture).await;

    // Closest first and the more relevant of two equals first. The cards with
    // no closeness to this title follow, those only it leads to before the
    // rest.
    let measured = [50, 10, 30, 55];
    let expected = item_keys(
        measured.into_iter().chain(
            (20..60)
                .chain(0..20)
                .filter(|index| !measured.contains(index)),
        ),
    );
    assert_eq!(rail_keys, expected[..25]);
    assert_eq!(page_keys, expected);
}

#[tokio::test]
async fn a_watched_rail_nothing_was_measured_for_leads_with_what_only_its_title_leads_to() {
    let fixture = shared_pool_fixture("watched-rail-unmeasured").await;

    let (rail_keys, page_keys) = watched_rail_and_page_keys(&fixture).await;

    assert_eq!(rail_keys, item_keys(20..45));
    assert_eq!(page_keys, item_keys((20..60).chain(0..20)));
}

#[tokio::test]
async fn a_watched_page_opens_only_for_a_title_its_viewer_watched() {
    let (fixture, history) = watched_fixture("watched-rail-access", 60).await;
    let other = movie_viewer(&fixture, "watched-rail-access-other");
    history
        .play(&other, WATCHED_TITLE_ID, chrono::Duration::hours(1))
        .await;

    for (viewer, section_id, listed) in [
        (&other, WATCHED_RAIL_ID, true),
        // Another viewer's play, in a library this viewer reads.
        (&fixture.viewer, WATCHED_RAIL_ID, false),
        (&other, "because_you_watched_never-played", false),
        (&other, "because_you_watched_", false),
    ] {
        let page = fixture
            .app
            .discovery_items(viewer, discovery_section_items_query(section_id, 25, 0, 25))
            .await
            .expect("a section page loads");
        assert_eq!(!page.items.is_empty(), listed, "{section_id}");
        assert_eq!(page.section.is_some(), listed, "{section_id}");
    }
}

#[tokio::test]
async fn a_watched_page_still_opens_after_two_newer_plays() {
    let (fixture, history) = watched_fixture("watched-rail-pushed-out", 100).await;
    for title_id in ["newer-a", "newer-b"] {
        add_seed(&fixture, title_id, &fixture.movie_library_id, |index| {
            index % 2 == usize::from(title_id == "newer-b")
        })
        .await;
    }
    history
        .play(&fixture.viewer, "newer-a", chrono::Duration::hours(1))
        .await;
    history
        .play(&fixture.viewer, "newer-b", chrono::Duration::hours(2))
        .await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::hours(3),
        )
        .await;

    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(
        watched_rail_ids(&home),
        ["because_you_watched_newer-a", "because_you_watched_newer-b"]
    );
    let page = fixture
        .app
        .discovery_items(
            &fixture.viewer,
            discovery_section_items_query(WATCHED_RAIL_ID, 25, 0, 25),
        )
        .await
        .expect("a section page loads");
    assert_eq!(page.items.len(), 25);
    assert_eq!(
        page.section
            .and_then(|section| section.seed)
            .map(|seed| seed.title_id),
        Some(WATCHED_TITLE_ID.to_string())
    );
}

/// Gives the fixture's cards a relevance score each, best first, close enough
/// together that a watched lift can move them.
pub(super) async fn score_items(fixture: &DiscoverySectionFixture) {
    for (index, item) in fixture.discovery.items.lock().await.iter_mut().enumerate() {
        item.recommendation_score = Some(100.0 - index as f64 * 0.1);
    }
}

pub(super) fn for_you_keys(home: &crate::ports::DiscoveryHomeResult) -> Vec<String> {
    home.personalized_sections
        .iter()
        .find(|section| section.section_id == "for_you")
        .expect("the home has a For You rail")
        .items
        .iter()
        .map(|item| item.target_key.clone())
        .collect()
}

pub(super) fn item_keys(indexes: impl IntoIterator<Item = usize>) -> Vec<String> {
    indexes
        .into_iter()
        .map(|index| format!("tmdb:movie:{}", 20_000 + index))
        .collect()
}

#[tokio::test]
async fn what_a_viewer_watched_leads_their_rail_and_its_page_and_nobody_elses() {
    let (fixture, history) = watched_fixture("watched-weight", 60).await;
    score_items(&fixture).await;
    add_seed(&fixture, "older", &fixture.movie_library_id, |index| {
        index % 10 == 9
    })
    .await;
    let other = movie_viewer(&fixture, "watched-weight-other");
    let unweighted = item_keys(0..25);
    assert_eq!(
        for_you_keys(&home_for(&fixture, &fixture.viewer).await),
        unweighted
    );

    // Too long ago to name a rail, and still a reason to prefer its cards.
    history
        .play(&fixture.viewer, "older", chrono::Duration::days(120))
        .await;
    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(watched_rail_ids(&home), Vec::<&str>::new());
    let related = [9, 19, 29, 39, 49, 59];
    let whole_order = item_keys(
        related
            .into_iter()
            .chain((0..60).filter(|index| !related.contains(index))),
    );
    assert_eq!(for_you_keys(&home), whole_order[..25]);

    let (pages, total_count) = discovery_section_pages(&fixture, |offset| {
        discovery_section_items_query("for_you", 25, offset, 25)
    })
    .await;
    assert_eq!(pages.into_iter().flatten().collect::<Vec<_>>(), whole_order);
    assert_eq!(total_count, 60);

    assert_eq!(for_you_keys(&home_for(&fixture, &other).await), unweighted);

    store_setting(&fixture, "discovery.viewer_weighting", "false").await;
    assert_eq!(
        for_you_keys(&home_for(&fixture, &fixture.viewer).await),
        unweighted
    );
}

#[tokio::test]
async fn for_you_and_its_page_follow_the_medium_a_viewer_watches() {
    let (fixture, history) = watched_fixture("watched-medium", 120).await;
    score_items(&fixture).await;
    for item in fixture.discovery.items.lock().await.iter_mut().skip(60) {
        item.content_type = Some("anime".to_string());
    }
    // Thirty more live-action titles and ten anime, so the library alone asks
    // for a rail of live action.
    for index in 0..40 {
        let facet = if index < 30 {
            MediaFacet::Movie
        } else {
            MediaFacet::Anime
        };
        let title_id = format!("owned-{index}");
        let mut title = test_title(&title_id, &format!("Owned {index}"), facet, Vec::new());
        title.library_id = fixture.movie_library_id.clone();
        fixture
            .app
            .services
            .catalog
            .titles
            .create(title)
            .await
            .expect("add a library title");
        add_seed(&fixture, &title_id, &fixture.movie_library_id, |_| false).await;
    }
    let other = movie_viewer(&fixture, "watched-medium-other");
    let by_score = item_keys(0..25);
    assert_eq!(
        for_you_keys(&home_for(&fixture, &fixture.viewer).await),
        by_score
    );

    // Too long ago to name a rail.
    for index in 30..40 {
        history
            .play(
                &fixture.viewer,
                &format!("owned-{index}"),
                chrono::Duration::days(120),
            )
            .await;
    }
    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(for_you_keys(&home), item_keys((0..10).chain(60..75)));

    let (pages, total_count) = discovery_section_pages(&fixture, |offset| {
        discovery_section_items_query("for_you", 25, offset, 25)
    })
    .await;
    assert_eq!(pages[0], for_you_keys(&home));
    assert_eq!(total_count, 120);
    let mut listed = pages.into_iter().flatten().collect::<Vec<_>>();
    listed.sort();
    assert_eq!(listed, item_keys(0..120));

    assert_eq!(for_you_keys(&home_for(&fixture, &other).await), by_score);
}

#[tokio::test]
async fn one_home_reads_the_watch_history_once() {
    let (fixture, history) = watched_fixture("watched-one-read", 60).await;
    history
        .play(
            &fixture.viewer,
            WATCHED_TITLE_ID,
            chrono::Duration::hours(1),
        )
        .await;
    let home = home_for(&fixture, &fixture.viewer).await;
    assert_eq!(watched_rail_ids(&home), [WATCHED_RAIL_ID]);
    assert_eq!(history.reads.load(Ordering::SeqCst), 1);
}
