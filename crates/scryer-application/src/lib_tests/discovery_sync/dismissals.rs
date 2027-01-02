//! "Not interested": what one viewer dismissed leaves their suggestions, and
//! only theirs.

use super::watched_rails::home_for;
use super::*;
use crate::{
    DiscoveryDismissalPage, DiscoveryDismissalRecord, DiscoveryDismissalRefusal,
    DiscoveryDismissalRepository,
};
use scryer_domain::{LibraryPermission, User};

/// The pool's best title, which leads the home.
const LEADING: &str = "tmdb:movie:20000";

/// Dismissed titles in memory, newest first per user.
#[derive(Default)]
pub(super) struct MemoryDismissals {
    rows: Mutex<HashMap<String, Vec<DiscoveryDismissalRecord>>>,
}

#[async_trait]
impl DiscoveryDismissalRepository for MemoryDismissals {
    async fn dismiss_discovery_titles(
        &self,
        user_id: &str,
        dismissals: &[DiscoveryDismissalRecord],
        keep: i64,
    ) -> AppResult<()> {
        let mut rows = self.rows.lock().await;
        let mine = rows.entry(user_id.to_string()).or_default();
        for dismissal in dismissals {
            mine.retain(|row| row.target_key != dismissal.target_key);
            mine.insert(0, dismissal.clone());
        }
        mine.truncate(keep as usize);
        Ok(())
    }

    async fn restore_discovery_titles(
        &self,
        user_id: &str,
        target_keys: &[String],
    ) -> AppResult<u64> {
        let mut rows = self.rows.lock().await;
        let mine = rows.entry(user_id.to_string()).or_default();
        let before = mine.len();
        mine.retain(|row| !target_keys.contains(&row.target_key));
        Ok((before - mine.len()) as u64)
    }

    async fn restore_all_discovery_titles(&self, user_id: &str) -> AppResult<u64> {
        Ok(self
            .rows
            .lock()
            .await
            .remove(user_id)
            .map_or(0, |rows| rows.len() as u64))
    }

    async fn list_dismissed_discovery_titles(
        &self,
        user_id: &str,
        limit: i64,
        offset: i64,
    ) -> AppResult<DiscoveryDismissalPage> {
        let rows = self.rows.lock().await;
        let mine = rows.get(user_id).cloned().unwrap_or_default();
        Ok(DiscoveryDismissalPage {
            total_count: mine.len() as i64,
            items: mine
                .into_iter()
                .skip(offset as usize)
                .take(limit as usize)
                .collect(),
        })
    }

    async fn dismissed_discovery_target_keys(
        &self,
        user_id: &str,
        limit: i64,
    ) -> AppResult<Vec<String>> {
        Ok(self
            .list_dismissed_discovery_titles(user_id, limit, 0)
            .await?
            .items
            .into_iter()
            .map(|row| row.target_key)
            .collect())
    }
}

pub(super) async fn dismissal_fixture(username: &str) -> (DiscoverySectionFixture, User, User) {
    let mut fixture = discovery_section_fixture(username, 60).await;
    fixture.app = fixture.app.with_test_overrides(|builder| {
        builder.with_discovery_dismissal_store(Arc::new(MemoryDismissals::default()))
    });
    let viewer = |name: String| {
        library_permission_user(
            &name,
            &fixture.movie_library_id,
            &[LibraryPermission::View, LibraryPermission::Request],
        )
    };
    let (mine, other) = (
        viewer(format!("{username}-a")),
        viewer(format!("{username}-b")),
    );
    (fixture, mine, other)
}

pub(super) fn keys(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

pub(super) async fn suggested_on_home(
    fixture: &DiscoverySectionFixture,
    viewer: &User,
) -> Vec<String> {
    let home = home_for(fixture, viewer).await;
    home.personalized_sections
        .iter()
        .flat_map(|section| &section.items)
        .chain(home.hero_item.as_ref())
        .map(|item| item.target_key.clone())
        .collect()
}

pub(super) async fn section_page(
    fixture: &DiscoverySectionFixture,
    viewer: &User,
    section_id: &str,
    offset: usize,
) -> (Vec<String>, i64) {
    let page = fixture
        .app
        .discovery_items(
            viewer,
            discovery_section_items_query(section_id, 25, offset, 25),
        )
        .await
        .expect("section page should load");
    (
        page.items.into_iter().map(|item| item.target_key).collect(),
        page.total_count,
    )
}

pub(super) async fn catalog_keys(fixture: &DiscoverySectionFixture, viewer: &User) -> Vec<String> {
    fixture
        .app
        .catalog_discovery(
            viewer,
            CatalogDiscoveryQuery {
                facet: MediaFacet::Movie,
                library_ids: Vec::new(),
                include_unresolved: true,
                limit_per_group: 12,
                max_groups: 6,
            },
        )
        .await
        .expect("catalog discovery should load")
        .groups
        .into_iter()
        .flat_map(|group| group.items)
        .map(|item| item.target_key)
        .collect()
}

fn refusal_code<T: std::fmt::Debug>(result: AppResult<T>) -> &'static str {
    match result {
        Err(AppError::ValidationRefused { reason, .. }) => reason,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[tokio::test]
async fn a_dismissed_title_leaves_every_suggestion_of_that_viewer_only() {
    let (fixture, viewer, other) = dismissal_fixture("dismiss-everywhere").await;
    let leading = LEADING.to_string();
    assert!(
        suggested_on_home(&fixture, &viewer)
            .await
            .contains(&leading)
    );
    assert!(catalog_keys(&fixture, &viewer).await.contains(&leading));
    let (_, browse_total) = section_page(&fixture, &viewer, "browse_all", 0).await;

    let outcome = fixture
        .app
        .dismiss_my_discovery_items(&viewer, &keys(&["TMDB:movie:20000"]), false)
        .await
        .expect("a listed title can be dismissed");
    assert_eq!(outcome.dismissed_target_keys, [LEADING]);
    assert!(outcome.unknown_target_keys.is_empty());

    assert!(
        !suggested_on_home(&fixture, &viewer)
            .await
            .contains(&leading)
    );
    assert!(!catalog_keys(&fixture, &viewer).await.contains(&leading));
    for section_id in ["for_you", "top_rated"] {
        let (page, _) = section_page(&fixture, &viewer, section_id, 0).await;
        assert!(!page.is_empty(), "{section_id}");
        assert!(!page.contains(&leading), "{section_id}");
    }
    let (browse, total) = section_page(&fixture, &viewer, "browse_all", 0).await;
    assert!(!browse.contains(&leading));
    assert_eq!(browse.len(), 25, "another title takes the place");
    assert_eq!(total, browse_total - 1);

    // Asked for by name, it still opens.
    let detail = fixture
        .app
        .discovery_item_detail(
            &viewer,
            DiscoveryItemDetailQuery {
                target_key: leading.clone(),
                include_unresolved: true,
                look_up_facet: None,
            },
        )
        .await
        .expect("detail should load");
    assert_eq!(detail.map(|item| item.target_key), Some(leading.clone()));

    // Nobody else's suggestions or list change.
    assert!(suggested_on_home(&fixture, &other).await.contains(&leading));
    assert_eq!(
        fixture
            .app
            .my_dismissed_discovery_items(&other, None, None)
            .await
            .expect("list")
            .total_count,
        0
    );
    assert_eq!(
        fixture
            .app
            .restore_my_discovery_items(&other, std::slice::from_ref(&leading))
            .await
            .expect("restore"),
        0
    );

    let listed = fixture
        .app
        .my_dismissed_discovery_items(&viewer, None, None)
        .await
        .expect("list");
    assert_eq!(listed.total_count, 1);
    assert_eq!(listed.items[0].display_title, "Section Candidate 0");
    assert_eq!(listed.items[0].facet, MediaFacet::Movie);

    assert_eq!(
        fixture
            .app
            .restore_my_discovery_items(&viewer, std::slice::from_ref(&leading))
            .await
            .expect("undo"),
        1
    );
    assert!(
        suggested_on_home(&fixture, &viewer)
            .await
            .contains(&leading)
    );
}

#[tokio::test]
async fn restoring_everything_returns_every_dismissed_title() {
    let (fixture, viewer, _) = dismissal_fixture("dismiss-restore-all").await;
    let dismissed = keys(&[LEADING, "tmdb:movie:20001"]);
    fixture
        .app
        .dismiss_my_discovery_items(&viewer, &dismissed, false)
        .await
        .expect("dismiss");
    assert_eq!(
        fixture
            .app
            .restore_all_my_discovery_items(&viewer)
            .await
            .expect("restore all"),
        2
    );
    let shown = suggested_on_home(&fixture, &viewer).await;
    assert!(dismissed.iter().all(|key| shown.contains(key)));
}

#[tokio::test]
async fn a_title_the_viewer_cannot_see_reads_the_same_as_a_missing_one() {
    let (fixture, viewer, _) = dismissal_fixture("dismiss-unknown").await;
    {
        let mut items = fixture.discovery.items.lock().await;
        items[1].content_type = Some("series".to_string());
        items[1].target_kind = "series".to_string();
    }
    let missing = "tmdb:movie:1";
    let not_theirs = "tmdb:movie:20001";
    for key in [missing, not_theirs] {
        assert_eq!(
            refusal_code(
                fixture
                    .app
                    .dismiss_my_discovery_items(&viewer, &keys(&[LEADING, key]), false)
                    .await
            ),
            DiscoveryDismissalRefusal::TargetUnknown.code()
        );
    }
    assert!(
        suggested_on_home(&fixture, &viewer)
            .await
            .contains(&LEADING.to_string()),
        "a refused call dismisses nothing"
    );

    let outcome = fixture
        .app
        .dismiss_my_discovery_items(&viewer, &keys(&[missing, LEADING, not_theirs]), true)
        .await
        .expect("unknown titles are skipped");
    assert_eq!(outcome.dismissed_target_keys, [LEADING]);
    assert_eq!(outcome.unknown_target_keys, [missing, not_theirs]);
}

#[tokio::test]
async fn a_later_page_follows_a_dismissal_made_since_the_first() {
    let (fixture, viewer, _) = dismissal_fixture("dismiss-paging").await;
    let (first, total) = section_page(&fixture, &viewer, "for_you", 0).await;
    assert_eq!(first.len(), 25);
    fixture
        .app
        .dismiss_my_discovery_items(&viewer, std::slice::from_ref(&first[3]), false)
        .await
        .expect("dismiss");

    // The page asks from the titles it still shows, one fewer than it loaded.
    let (second, total_after) = section_page(&fixture, &viewer, "for_you", 24).await;
    assert_eq!(total_after, total - 1);
    assert!(second.iter().all(|key| !first.contains(key)));
    let (whole, _) = section_page(&fixture, &viewer, "browse_all", 0).await;
    assert!(!whole.contains(&first[3]));
}

#[tokio::test]
async fn more_like_this_and_neighbours_leave_out_dismissed_titles_for_that_viewer() {
    let gateway = Arc::new(SnapshotMetadataGateway::default());
    let (app, _admin, titles) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let discovery = Arc::new(RecordingDiscoveryRepository::default());
    let dismissals = Arc::new(MemoryDismissals::default());
    let app = app.with_test_overrides(|builder| {
        builder
            .with_discovery_store(discovery.clone())
            .with_discovery_dismissal_store(dismissals.clone())
    });
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let viewer = |name| {
        library_permission_user(
            name,
            &library_id,
            &[LibraryPermission::View, LibraryPermission::Request],
        )
    };
    let (viewer, other) = (viewer("dismiss-related-a"), viewer("dismiss-related-b"));
    let mut source = test_title(
        "source-title",
        "Synthetic Source Movie",
        MediaFacet::Movie,
        vec![("tmdb_movie", "100")],
    );
    source.library_id = library_id.clone();
    titles.store.lock().await.push(source);
    let related = ["tmdb:movie:605", "tmdb:movie:606"];
    let name = |key: &str| match key {
        "tmdb:movie:605" => "Synthetic Related Movie",
        _ => "Synthetic Other Movie",
    };
    // Grouped, so the answer is cached at once.
    *gateway.title_recommendation_results.lock().await = related
        .iter()
        .map(|key| DiscoveryTitle {
            group_id: Some(0),
            ..neighbor_discovery_title(key, name(key))
        })
        .collect();
    *gateway.title_recommendation_groups.lock().await = vec![crate::DiscoveryRelatedGroup {
        id: 0,
        label_key: None,
        label: "Drama".to_string(),
        medoid: related[0].to_string(),
        size: 2,
    }];
    let mut stored = related
        .iter()
        .map(|key| {
            discovery_item_record(
                "related-run",
                "related-run",
                None,
                key,
                name(key),
                "movie",
                90.0,
                &["Drama"],
                &[],
                false,
                true,
            )
        })
        .collect::<Vec<_>>();
    for item in &mut stored {
        item.updated_at = Utc::now();
    }
    discovery
        .title_more_like_this_items
        .lock()
        .await
        .insert("source-title".to_string(), stored);
    dismissals
        .dismiss_discovery_titles(
            &viewer.id,
            &[DiscoveryDismissalRecord {
                target_key: related[0].to_string(),
                facet: MediaFacet::Movie,
                display_title: "Synthetic Related Movie".to_string(),
                year: None,
                dismissed_at: Utc::now(),
            }],
            10,
        )
        .await
        .expect("dismiss");

    // The dismissing viewer reads first, so what they were served would be
    // what the shared cache holds.
    for (actor, expected) in [(&viewer, &related[1..]), (&other, &related[..])] {
        let neighbors = app
            .discovery_neighbors(
                actor,
                crate::DiscoveryNeighborsQuery {
                    target_key: "tmdb:movie:100".to_string(),
                    facet: MediaFacet::Movie,
                    limit: 10,
                },
            )
            .await
            .expect("neighbours should load");
        assert_eq!(
            neighbors
                .items
                .iter()
                .map(|neighbor| neighbor.item.target_key.as_str())
                .collect::<Vec<_>>(),
            expected
        );
        let more = app
            .title_more_like_this(actor, "source-title", 10)
            .await
            .expect("more like this should load");
        assert_eq!(
            more.iter()
                .map(|item| item.target_key.as_str())
                .collect::<Vec<_>>(),
            expected
        );
    }
    assert_eq!(gateway.title_recommendation_inputs.lock().await.len(), 1);
}
