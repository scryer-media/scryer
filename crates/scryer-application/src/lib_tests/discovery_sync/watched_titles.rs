//! What a viewer already watched leaves what is picked for them, and stays in
//! public lists, in browse and for everyone else.

use super::dismissals::{catalog_keys, section_page, suggested_on_home};
use super::hidden_facets::ViewerSettings;
use super::watched_rails::{WatchHistory, movie_viewer, watched_fixture};
use super::*;
use crate::media_server_signals::{
    WatchedDiscoveryIdentities, WatchedIdentityKey, WatchedIdentitySource, WatchedMediaKind,
};
use scryer_domain::User;

/// The pool's best title, which leads the home.
const LEADING: &str = "tmdb:movie:20000";

async fn finish(history: &WatchHistory, user: &User) {
    history.watched.lock().await.insert(
        user.id.clone(),
        WatchedDiscoveryIdentities {
            movies: vec![WatchedIdentityKey {
                kind: WatchedMediaKind::Movie,
                source: WatchedIdentitySource::Tmdb,
                external_id: "20000".to_string(),
            }],
            series: Vec::new(),
        },
    );
}

#[tokio::test]
async fn a_watched_movie_leaves_the_viewers_own_picks_only() {
    let (fixture, history) = watched_fixture("watched-title", 60).await;
    let viewer = movie_viewer(&fixture, "watched-title-a");
    let other = movie_viewer(&fixture, "watched-title-b");
    let leading = LEADING.to_string();
    assert!(
        suggested_on_home(&fixture, &viewer)
            .await
            .contains(&leading)
    );
    let browse = section_page(&fixture, &viewer, "browse_all", 0).await;
    assert!(browse.0.contains(&leading));

    finish(&history, &viewer).await;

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
    assert_eq!(
        section_page(&fixture, &viewer, "browse_all", 0).await,
        browse,
        "browse lists everything"
    );
    assert!(suggested_on_home(&fixture, &other).await.contains(&leading));
}

#[tokio::test]
async fn a_viewer_who_wants_watched_titles_keeps_them() {
    let (mut fixture, history) = watched_fixture("watched-title-shown", 60).await;
    fixture.app = fixture.app.with_test_overrides(|builder| {
        builder.with_user_ui_settings_store(Arc::new(ViewerSettings {
            hidden_facets: Vec::new(),
            hide_watched: false,
            adult_shown_to: Vec::new(),
        }))
    });
    let viewer = movie_viewer(&fixture, "watched-title-shown-a");
    finish(&history, &viewer).await;
    assert!(
        suggested_on_home(&fixture, &viewer)
            .await
            .contains(&LEADING.to_string())
    );
}

#[tokio::test]
async fn unreadable_watched_titles_do_not_fail_the_home() {
    let (fixture, history) = watched_fixture("watched-title-unreadable", 60).await;
    let viewer = movie_viewer(&fixture, "watched-title-unreadable-a");
    finish(&history, &viewer).await;
    history
        .unreadable
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(
        suggested_on_home(&fixture, &viewer)
            .await
            .contains(&LEADING.to_string())
    );
}
