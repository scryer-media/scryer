//! Dismissed titles against a real sqlite database.

use super::*;
use crate::queries::sql_runtime::StoreDatastore;
use chrono::{DateTime, Duration, TimeZone, Utc};
use sqlx::sqlite::SqlitePoolOptions;

const USER: &str = "user-a";
const OTHER: &str = "user-b";

fn day(offset: i64) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0)
        .single()
        .expect("fixture day")
        + Duration::days(offset)
}

fn dismissed(id: i64, on: i64) -> DiscoveryDismissalRecord {
    DiscoveryDismissalRecord {
        target_key: format!("tmdb:movie:{id}"),
        facet: MediaFacet::Movie,
        display_title: format!("Example Film {id}"),
        year: Some(2001),
        dismissed_at: day(on),
    }
}

async fn write(store: &DiscoveryStore, sql: &str, args: Vec<SqlArg>) {
    SqlRuntime::execute_write(store.datastore(), "dismissals_fixture", sql, args)
        .await
        .expect("fixture write");
}

async fn store() -> DiscoveryStore {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .expect("fresh migrations should apply");
    let store = DiscoveryStore::new(StoreDatastore::Sqlite {
        pool,
        writer_gate: Arc::new(tokio::sync::Mutex::new(())),
    });
    write(&store, "PRAGMA foreign_keys = ON", Vec::new()).await;
    for user in [USER, OTHER] {
        write(
            &store,
            "INSERT INTO users (id, username) VALUES ({}, {})",
            vec![text(user), text(user)],
        )
        .await;
    }
    store
}

async fn keys(store: &DiscoveryStore, user: &str) -> Vec<String> {
    store
        .dismissed_discovery_target_keys(user, 100)
        .await
        .expect("keys")
}

#[tokio::test]
async fn a_user_keeps_the_newest_and_only_their_own() {
    let store = store().await;
    store
        .dismiss_discovery_titles(USER, &[dismissed(1, 1), dismissed(2, 2)], 2)
        .await
        .expect("dismiss");
    store
        .dismiss_discovery_titles(OTHER, &[dismissed(1, 1)], 2)
        .await
        .expect("dismiss");
    // Dismissed again, a title is the newest and has no second row.
    store
        .dismiss_discovery_titles(USER, &[dismissed(1, 3)], 2)
        .await
        .expect("dismiss");
    assert_eq!(keys(&store, USER).await, ["tmdb:movie:1", "tmdb:movie:2"]);
    store
        .dismiss_discovery_titles(USER, &[dismissed(3, 4)], 2)
        .await
        .expect("dismiss");
    assert_eq!(keys(&store, USER).await, ["tmdb:movie:3", "tmdb:movie:1"]);
    assert_eq!(keys(&store, OTHER).await, ["tmdb:movie:1"]);

    let page = store
        .list_dismissed_discovery_titles(USER, 1, 1)
        .await
        .expect("page");
    assert_eq!(page.total_count, 2);
    assert_eq!(page.items, [dismissed(1, 3)]);
}

#[tokio::test]
async fn restoring_takes_back_one_users_titles_only() {
    let store = store().await;
    for user in [USER, OTHER] {
        store
            .dismiss_discovery_titles(user, &[dismissed(1, 1), dismissed(2, 2)], 10)
            .await
            .expect("dismiss");
    }
    let restored = store
        .restore_discovery_titles(USER, &["tmdb:movie:1".to_string()])
        .await
        .expect("restore");
    assert_eq!(restored, 1);
    assert_eq!(keys(&store, USER).await, ["tmdb:movie:2"]);
    assert_eq!(
        store
            .restore_all_discovery_titles(USER)
            .await
            .expect("restore"),
        1
    );
    assert!(keys(&store, USER).await.is_empty());
    assert_eq!(keys(&store, OTHER).await.len(), 2);

    write(&store, "DELETE FROM users WHERE id = {}", vec![text(OTHER)]).await;
    assert!(keys(&store, OTHER).await.is_empty());
}

#[tokio::test]
async fn the_key_read_is_answered_from_its_index_alone() {
    let store = store().await;
    let plan = SqlRuntime::fetch_all(
        store.datastore().read_exec(),
        "EXPLAIN QUERY PLAN
         SELECT target_key
         FROM user_discovery_dismissals
         WHERE user_id = {}
         ORDER BY dismissed_at DESC, target_key
         LIMIT {}",
        &[text(USER), SqlArg::I64(10)],
    )
    .await
    .expect("query plan")
    .iter()
    .map(|row| row.text("detail").expect("plan detail"))
    .collect::<Vec<_>>();
    assert_eq!(plan.len(), 1, "{plan:?}");
    assert!(
        plan[0].contains("USING COVERING INDEX idx_user_discovery_dismissals_recent (user_id=?)"),
        "{plan:?}"
    );
}
