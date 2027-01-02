//! Adult titles leave every suggestion of a viewer who did not opt in to them,
//! and every viewer's while the instance does not allow them.

use super::dismissals::{catalog_keys, suggested_on_home};
use super::hidden_facets::{ViewerSettings, allow_adult_content};
use super::watched_rails::movie_viewer;
use super::*;
use scryer_domain::User;

/// The pool's two best titles; the first leads the home.
const ADULT: [&str; 2] = ["tmdb:movie:20000", "tmdb:movie:20001"];

fn settings_showing_adult_to(user: &User) -> Arc<ViewerSettings> {
    Arc::new(ViewerSettings {
        hidden_facets: Vec::new(),
        hide_watched: true,
        adult_shown_to: vec![user.id.clone()],
    })
}

/// The section fixture with its two best titles adult on an instance that
/// allows adult content, a viewer who leaves the setting alone and one who
/// opted in.
async fn adult_fixture(username: &str) -> (DiscoverySectionFixture, User, User) {
    let mut fixture = discovery_section_fixture(username, 60).await;
    let default_viewer = movie_viewer(&fixture, &format!("{username}-default"));
    let showing = movie_viewer(&fixture, &format!("{username}-showing"));
    let settings = settings_showing_adult_to(&showing);
    fixture.app = fixture
        .app
        .with_test_overrides(|builder| builder.with_user_ui_settings_store(settings));
    allow_adult_content(&fixture.app, true).await;
    for item in &mut fixture.discovery.items.lock().await[..ADULT.len()] {
        assert!(ADULT.contains(&item.target_key.as_str()));
        item.is_adult = true;
    }
    (fixture, default_viewer, showing)
}

/// Every title of one section, over all its pages, and the total it reports.
async fn section(
    fixture: &DiscoverySectionFixture,
    viewer: &User,
    section_id: &str,
) -> (HashSet<String>, i64) {
    let (pages, total) = discovery_section_pages_for(&fixture.app, viewer, |offset| {
        discovery_section_items_query(section_id, 25, offset, 25)
    })
    .await;
    (pages.into_iter().flatten().collect(), total)
}

fn holds_adult(keys: &[String]) -> bool {
    keys.iter().any(|key| ADULT.contains(&key.as_str()))
}

#[tokio::test]
async fn adult_titles_leave_the_home_and_the_catalog_until_the_viewer_shows_them() {
    let (fixture, default_viewer, showing) = adult_fixture("adult-home").await;

    // The viewer who shows them reads first, so nothing they were served may
    // reach the other one.
    assert!(holds_adult(&suggested_on_home(&fixture, &showing).await));
    assert!(holds_adult(&catalog_keys(&fixture, &showing).await));

    let home = suggested_on_home(&fixture, &default_viewer).await;
    assert!(!home.is_empty());
    assert!(!holds_adult(&home));
    let catalog = catalog_keys(&fixture, &default_viewer).await;
    assert!(!catalog.is_empty());
    assert!(!holds_adult(&catalog));

    assert!(holds_adult(&suggested_on_home(&fixture, &showing).await));
}

#[tokio::test]
async fn a_viewer_who_opted_in_is_shown_none_until_the_instance_allows_them() {
    let (fixture, default_viewer, showing) = adult_fixture("adult-instance").await;
    for (allowed, expected) in [(false, false), (true, true), (false, false)] {
        allow_adult_content(&fixture.app, allowed).await;
        assert_eq!(
            holds_adult(&suggested_on_home(&fixture, &showing).await),
            expected,
            "home, instance {allowed}"
        );
        assert_eq!(
            holds_adult(&catalog_keys(&fixture, &showing).await),
            expected,
            "catalog, instance {allowed}"
        );
        let (keys, _) = section(&fixture, &showing, "browse_all").await;
        assert_eq!(
            ADULT.iter().any(|key| keys.contains(*key)),
            expected,
            "section, instance {allowed}"
        );
        assert!(!holds_adult(
            &suggested_on_home(&fixture, &default_viewer).await
        ));
    }
}

#[tokio::test]
async fn an_adult_title_opens_and_is_dismissed_by_its_key_only_for_a_viewer_shown_them() {
    let (fixture, default_viewer, showing) = adult_fixture("adult-detail").await;
    let ask = || crate::DiscoveryItemDetailQuery {
        target_key: ADULT[0].to_string(),
        include_unresolved: true,
        look_up_facet: None,
    };
    for (allowed, viewer, expected) in [
        (true, &showing, true),
        (true, &default_viewer, false),
        (false, &showing, false),
    ] {
        allow_adult_content(&fixture.app, allowed).await;
        let detail = fixture
            .app
            .discovery_item_detail(viewer, ask())
            .await
            .expect("detail should load");
        assert_eq!(detail.is_some(), expected, "instance {allowed}");
        let dismissed = fixture
            .app
            .dismiss_my_discovery_items(viewer, &[ADULT[0].to_string()], true)
            .await
            .expect("dismissing should answer");
        assert_eq!(
            dismissed.dismissed_target_keys.len(),
            usize::from(expected),
            "instance {allowed}"
        );
    }
}

#[tokio::test]
async fn section_pages_and_totals_lose_the_adult_titles_and_nothing_else() {
    let (fixture, default_viewer, showing) = adult_fixture("adult-sections").await;
    let (shown, shown_total) = section(&fixture, &showing, "browse_all").await;
    let (filtered, filtered_total) = section(&fixture, &default_viewer, "browse_all").await;
    for key in ADULT {
        assert!(shown.contains(key), "{key}");
    }
    assert_eq!(filtered_total, shown_total - 2);
    let others = shown
        .into_iter()
        .filter(|key| !ADULT.contains(&key.as_str()))
        .collect::<HashSet<_>>();
    assert_eq!(filtered, others);

    // A rail leaves out what the rails before it show, so only its total and
    // what it may not hold are compared.
    let (_, shown_total) = section(&fixture, &showing, "top_rated").await;
    let (filtered, filtered_total) = section(&fixture, &default_viewer, "top_rated").await;
    assert_eq!(filtered_total, shown_total - 2);
    assert!(ADULT.iter().all(|key| !filtered.contains(*key)));
}

#[tokio::test]
async fn a_discovery_search_finds_an_adult_title_only_for_a_viewer_who_shows_them() {
    let (fixture, default_viewer, showing) = adult_fixture("adult-search").await;
    for (viewer, title, expected) in [
        (&showing, "Section Candidate 0", 1),
        (&default_viewer, "Section Candidate 0", 0),
        (&default_viewer, "Section Candidate 59", 1),
    ] {
        let page = fixture
            .app
            .discovery_items(
                viewer,
                DiscoveryItemsQuery {
                    query: Some(title.to_string()),
                    include_unresolved: true,
                    limit: 25,
                    ..DiscoveryItemsQuery::default()
                },
            )
            .await
            .expect("the search should load");
        assert_eq!(page.total_count, expected, "{title}");
        assert_eq!(page.items.len() as i64, expected, "{title}");
    }
}

#[tokio::test]
async fn lists_around_one_title_follow_each_viewer_over_a_shared_cache() {
    let gateway = Arc::new(SnapshotMetadataGateway::default());
    let (app, _admin, titles) = bootstrap_with_metadata_gateway_and_titles(gateway.clone());
    let discovery = Arc::new(RecordingDiscoveryRepository::default());
    let library_id = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let viewer = |name| {
        library_permission_user(
            name,
            &library_id,
            &[
                scryer_domain::LibraryPermission::View,
                scryer_domain::LibraryPermission::Request,
            ],
        )
    };
    let (default_viewer, showing) = (viewer("adult-related-a"), viewer("adult-related-b"));
    let settings = settings_showing_adult_to(&showing);
    let app = app.with_test_overrides(|builder| {
        builder
            .with_discovery_store(discovery.clone())
            .with_user_ui_settings_store(settings)
    });
    allow_adult_content(&app, true).await;
    let mut source = test_title(
        "source-title",
        "Synthetic Source Movie",
        MediaFacet::Movie,
        vec![("tmdb_movie", "100")],
    );
    source.library_id = library_id.clone();
    titles.store.lock().await.push(source);

    let related = ["tmdb:movie:605", "tmdb:movie:606"];
    let is_adult = |key: &str| key == related[0];
    let name = |key: &str| {
        if is_adult(key) {
            "Synthetic Adult Movie"
        } else {
            "Synthetic Other Movie"
        }
    };
    *gateway.title_recommendation_results.lock().await = related
        .iter()
        .map(|key| DiscoveryTitle {
            group_id: Some(0),
            is_adult: is_adult(key),
            relation_subtypes: vec!["collection:tmdb:500".to_string()],
            ..neighbor_discovery_title(key, name(key))
        })
        .collect();
    // Grouped, so the answer is cached at once.
    *gateway.title_recommendation_groups.lock().await = vec![crate::DiscoveryRelatedGroup {
        id: 0,
        label_key: None,
        label: "Drama".to_string(),
        medoid: related[0].to_string(),
        size: 2,
    }];
    let stored = related
        .iter()
        .map(|key| {
            let mut item = discovery_item_record(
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
            );
            item.updated_at = Utc::now();
            item.is_adult = is_adult(key);
            item
        })
        .collect::<Vec<_>>();
    discovery
        .title_more_like_this_items
        .lock()
        .await
        .insert("source-title".to_string(), stored);

    // The viewer who hides them reads first, then again after the other one:
    // the shared cache holds every title either way.
    let mut asked = None;
    for (actor, expected) in [
        (&default_viewer, &related[1..]),
        (&showing, &related[..]),
        (&default_viewer, &related[1..]),
    ] {
        let expected = expected.iter().copied().collect::<HashSet<_>>();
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
                .collect::<HashSet<_>>(),
            expected
        );
        let members = app
            .discovery_collection_members(
                actor,
                crate::DiscoveryCollectionMembersQuery {
                    target_key: "tmdb:movie:100".to_string(),
                    facet: MediaFacet::Movie,
                    limit: 10,
                },
            )
            .await
            .expect("collection members should load");
        assert_eq!(
            members
                .iter()
                .map(|item| item.target_key.as_str())
                .collect::<HashSet<_>>(),
            expected
        );
        let more = app
            .title_more_like_this(actor, "source-title", 10)
            .await
            .expect("more like this should load");
        assert_eq!(
            more.iter()
                .map(|item| item.target_key.as_str())
                .collect::<HashSet<_>>(),
            expected
        );
        let inputs = gateway.title_recommendation_inputs.lock().await.len();
        assert_eq!(
            *asked.get_or_insert(inputs),
            inputs,
            "one cached answer serves both viewers"
        );
    }
}

/// A card built from a watchlist row has only the row's stored answer to go by.
#[tokio::test]
async fn watchlist_cards_leave_out_adult_and_unanswered_rows() {
    use scryer_domain::ListMembershipState as State;

    let lists = Arc::new(crate::lists::test_support::MemoryListStore::default());
    let mut fixture =
        discovery_section_fixture_with_lists("adult-watchlist", 60, Some(lists.clone())).await;
    let default_viewer = movie_viewer(&fixture, "adult-watchlist-default");
    let showing = movie_viewer(&fixture, "adult-watchlist-showing");
    let settings = settings_showing_adult_to(&showing);
    fixture.app = fixture
        .app
        .with_test_overrides(|builder| builder.with_user_ui_settings_store(settings));
    // No stored discovery item names any of these.
    const ROWS: [(&str, Option<bool>); 3] = [
        ("29001", Some(true)),
        ("29002", None),
        ("29003", Some(false)),
    ];
    for viewer in [&default_viewer, &showing] {
        let list = format!("list-{}", viewer.id);
        lists
            .subscriptions
            .lock()
            .unwrap()
            .push(watchlist_subscription(&list, &viewer.id));
        lists.insert_rows(
            ROWS.into_iter()
                .map(|(tmdb_id, is_adult)| {
                    let mut row = watchlist_row(&list, tmdb_id, 10, State::Pending);
                    row.is_adult = is_adult;
                    row
                })
                .collect(),
        );
    }

    for (allowed, viewer, expected) in [
        (true, &showing, vec!["29001", "29002", "29003"]),
        (true, &default_viewer, vec!["29003"]),
        (false, &showing, vec!["29003"]),
    ] {
        allow_adult_content(&fixture.app, allowed).await;
        let (keys, total) =
            discovery_section_pages_for(&fixture.app, viewer, |offset| DiscoveryItemsQuery {
                include_unresolved: true,
                ..discovery_section_items_query("from_your_watchlist", 25, offset, 25)
            })
            .await;
        let mut keys = keys.into_iter().flatten().collect::<Vec<_>>();
        keys.sort();
        let wanted = expected
            .iter()
            .map(|id| format!("tmdb:movie:{id}"))
            .collect::<Vec<_>>();
        assert_eq!(keys, wanted, "instance {allowed}, {}", viewer.id);
        assert_eq!(total, wanted.len() as i64);
        for (tmdb_id, _) in ROWS {
            let detail = fixture
                .app
                .discovery_item_detail(
                    viewer,
                    crate::DiscoveryItemDetailQuery {
                        target_key: format!("tmdb:movie:{tmdb_id}"),
                        include_unresolved: true,
                        look_up_facet: None,
                    },
                )
                .await
                .expect("detail should load");
            assert_eq!(detail.is_some(), expected.contains(&tmdb_id), "{tmdb_id}");
        }
    }
}
