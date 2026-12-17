//! Moving a mirrored list inside its provider's block of Plex collections.

use super::overlay_settings_store::{SettingsOnlyOverlayStore, settings_only_overlays};
use super::*;
use crate::overlays::{LogoChoice, PlexCollectionList};

fn list_manager() -> User {
    let mut manager = User::new_admin("collection-manager");
    manager.authorization = scryer_domain::UserAuthorization {
        app: AppPermissionMask::MANAGE_LISTS,
        loaded: true,
        ..Default::default()
    };
    manager
}

fn mirrored(subscription_id: &str, position: i64) -> PlexCollectionList {
    PlexCollectionList {
        subscription_id: subscription_id.to_string(),
        enabled: true,
        position: Some(position),
        poster_enabled: false,
        poster_background: None,
        poster_text: None,
        poster_logo_source: LogoChoice::Provider,
    }
}

#[tokio::test]
async fn moving_a_list_stores_the_new_order_in_one_write() {
    let harness = bootstrap_media_request_app();
    *harness.lists.subscriptions.lock().unwrap() = ["list-a", "list-b", "list-c"]
        .map(crate::lists::test_support::subscription)
        .to_vec();
    let store = Arc::new(SettingsOnlyOverlayStore::default());
    *store.plex_lists.lock().unwrap() = vec![
        mirrored("list-a", 0),
        mirrored("list-b", 1),
        mirrored("list-c", 2),
    ];
    *store.plex_slots.lock().unwrap() = vec![(crate::lists::test_support::PROVIDER.to_string(), 1)];
    let overlays = settings_only_overlays(store.clone());
    let app = harness
        .app
        .with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));

    app.move_plex_collection_list(&list_manager(), "list-c", true)
        .await
        .expect("move the list up");

    let writes = store.plex_position_writes.lock().unwrap().clone();
    assert_eq!(
        writes,
        vec![vec![
            ("list-a".to_string(), 0),
            ("list-c".to_string(), 1),
            ("list-b".to_string(), 2),
        ]],
        "the whole order is stored in one write"
    );
    let mut stored = store
        .plex_lists
        .lock()
        .unwrap()
        .iter()
        .map(|list| (list.position, list.subscription_id.clone()))
        .collect::<Vec<_>>();
    stored.sort();
    assert_eq!(
        stored,
        vec![
            (Some(0), "list-a".to_string()),
            (Some(1), "list-c".to_string()),
            (Some(2), "list-b".to_string()),
        ]
    );
}
