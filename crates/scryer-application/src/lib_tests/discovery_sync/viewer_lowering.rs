//! What a viewer left behind ranks its likenesses lower for that viewer: a
//! series they partly watched elsewhere, and titles like the ones they
//! dismissed. Neither needs any play of a library title.

use super::dismissals::{dismissal_fixture, keys};
use super::watched_rails::{
    for_you_keys, home_for, item_keys, movie_viewer, score_items, watched_fixture,
};
use super::*;
use crate::media_server_signals::{
    WatchedDiscoveryIdentities, WatchedIdentityKey, WatchedIdentitySource, WatchedMediaKind,
};

#[tokio::test]
async fn a_series_the_viewer_partly_watched_drops_down_their_picks_and_stays() {
    let (fixture, history) = watched_fixture("lowered-series", 60).await;
    score_items(&fixture).await;
    let partly_watched = "tmdb:series:20000".to_string();
    fixture.discovery.items.lock().await[0].target_key = partly_watched.clone();
    let viewer = movie_viewer(&fixture, "lowered-series-a");
    let other = movie_viewer(&fixture, "lowered-series-b");
    let unlowered = std::iter::once(partly_watched.clone())
        .chain(item_keys(1..25))
        .collect::<Vec<_>>();
    assert_eq!(for_you_keys(&home_for(&fixture, &viewer).await), unlowered);

    history.watched.lock().await.insert(
        viewer.id.clone(),
        WatchedDiscoveryIdentities {
            movies: Vec::new(),
            series: vec![WatchedIdentityKey {
                kind: WatchedMediaKind::Series,
                source: WatchedIdentitySource::Tmdb,
                external_id: "20000".to_string(),
            }],
        },
    );

    assert_eq!(
        for_you_keys(&home_for(&fixture, &viewer).await),
        item_keys(1..26)
    );
    let page = fixture
        .app
        .discovery_items(
            &viewer,
            discovery_section_items_query("for_you", 25, 50, 25),
        )
        .await
        .expect("the last For You page should load");
    assert_eq!(page.total_count, 60);
    assert_eq!(
        page.items.last().map(|item| item.target_key.as_str()),
        Some(partly_watched.as_str())
    );
    assert_eq!(for_you_keys(&home_for(&fixture, &other).await), unlowered);
}

#[tokio::test]
async fn a_title_of_a_dismissed_titles_collection_drops_down_that_viewers_picks() {
    let (fixture, viewer, other) = dismissal_fixture("lowered-collection").await;
    score_items(&fixture).await;
    for item in fixture.discovery.items.lock().await.iter_mut().take(2) {
        item.tmdb_collection_id = Some("900".to_string());
    }
    let unlowered = item_keys(0..25);
    assert_eq!(for_you_keys(&home_for(&fixture, &viewer).await), unlowered);

    fixture
        .app
        .dismiss_my_discovery_items(&viewer, &keys(&["tmdb:movie:20000"]), false)
        .await
        .expect("a listed title can be dismissed");

    // The dismissed title is gone; the other of its collection is last.
    assert_eq!(
        for_you_keys(&home_for(&fixture, &viewer).await),
        item_keys(2..27)
    );
    let page = fixture
        .app
        .discovery_items(
            &viewer,
            discovery_section_items_query("for_you", 25, 50, 25),
        )
        .await
        .expect("the last For You page should load");
    assert_eq!(page.total_count, 59);
    assert_eq!(
        page.items.last().map(|item| item.target_key.as_str()),
        Some("tmdb:movie:20001")
    );
    assert_eq!(for_you_keys(&home_for(&fixture, &other).await), unlowered);
}
