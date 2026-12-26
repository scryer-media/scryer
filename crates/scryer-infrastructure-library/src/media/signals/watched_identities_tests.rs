//! Watched identities against a real sqlite database.

use super::super::MediaServerSignalStore;
use super::*;
use chrono::{Duration, TimeZone};
use scryer_application::MediaServerSignalRepository;
use sqlx::sqlite::SqlitePoolOptions;

const CONNECTION: &str = "connection-a";
const OTHER_CONNECTION: &str = "connection-b";
const ACCOUNT: &str = "account-a";
const VIEWER: &str = "viewer-a";
const OTHER_VIEWER: &str = "viewer-b";

fn day(offset: i64) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0)
        .single()
        .expect("fixture day")
        + Duration::days(offset)
}

async fn write(store: &MediaServerSignalStore, sql: &str, args: Vec<SqlArg>) -> u64 {
    SqlRuntime::execute_write(&store.datastore, "watched_identities_fixture", sql, args)
        .await
        .expect("fixture write")
}

async fn store() -> MediaServerSignalStore {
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
    let store = MediaServerSignalStore::new(StoreDatastore::Sqlite {
        pool,
        writer_gate: Arc::new(tokio::sync::Mutex::new(())),
    });
    write(&store, "PRAGMA foreign_keys = ON", Vec::new()).await;
    for connection in [CONNECTION, OTHER_CONNECTION] {
        write(
            &store,
            "INSERT INTO media_server_connections
                (id, provider, display_name, base_url, created_at, updated_at)
             VALUES ({}, 'jellyfin', {}, {}, {}, {})",
            vec![
                text(connection),
                text(connection),
                text(&format!("http://{connection}.example.test")),
                SqlArg::Timestamp(day(0)),
                SqlArg::Timestamp(day(0)),
            ],
        )
        .await;
    }
    for user in [VIEWER, OTHER_VIEWER] {
        write(
            &store,
            "INSERT INTO users (id, username) VALUES ({}, {})",
            vec![text(user), text(user)],
        )
        .await;
    }
    store
}

fn watched(
    kind: WatchedMediaKind,
    id: &str,
    finished_items: i64,
    played: Option<i64>,
) -> WatchedIdentity {
    WatchedIdentity {
        key: WatchedIdentityKey {
            kind,
            source: WatchedIdentitySource::Tmdb,
            external_id: id.to_string(),
        },
        finished_items,
        last_played_at: played.map(day),
    }
}

fn movie(id: &str, played: i64) -> WatchedIdentity {
    watched(WatchedMediaKind::Movie, id, 1, Some(played))
}

async fn merge_as(
    store: &MediaServerSignalStore,
    connection: &str,
    user: &str,
    seen: &[WatchedIdentity],
    seen_on: i64,
) -> u64 {
    store
        .merge_watched_identities(connection, ACCOUNT, user, seen, day(seen_on))
        .await
        .expect("merge")
}

async fn read(store: &MediaServerSignalStore, user: &str) -> (Vec<String>, Vec<String>) {
    let found = store
        .watched_discovery_identities(user, 100, 3, 100)
        .await
        .expect("read");
    let keys = |identities: Vec<WatchedIdentityKey>| {
        identities
            .iter()
            .map(WatchedIdentityKey::discovery_key)
            .collect::<Vec<_>>()
    };
    (keys(found.movies), keys(found.series))
}

async fn total_changes(store: &MediaServerSignalStore) -> i64 {
    SqlRuntime::fetch_optional(
        store.datastore.read_exec(),
        "SELECT total_changes() AS changes",
        &[],
    )
    .await
    .expect("read the change counter")
    .expect("one row")
    .i64("changes")
    .expect("a count")
}

#[tokio::test]
async fn a_viewers_titles_come_newest_first_bounded_and_only_their_own() {
    let store = store().await;
    merge_as(
        &store,
        CONNECTION,
        VIEWER,
        &[
            movie("1", 1),
            movie("2", 5),
            watched(WatchedMediaKind::Movie, "3", 1, None),
            watched(WatchedMediaKind::Series, "4", 3, Some(2)),
            watched(WatchedMediaKind::Series, "5", 2, Some(6)),
        ],
        10,
    )
    .await;
    merge_as(&store, OTHER_CONNECTION, OTHER_VIEWER, &[movie("9", 7)], 10).await;

    assert_eq!(
        read(&store, VIEWER).await,
        (
            vec![
                "tmdb:movie:2".to_string(),
                "tmdb:movie:1".to_string(),
                "tmdb:movie:3".to_string(),
            ],
            vec!["tmdb:series:4".to_string()]
        )
    );
    assert_eq!(read(&store, OTHER_VIEWER).await.0, ["tmdb:movie:9"]);
    let newest = store
        .watched_discovery_identities(VIEWER, 1, 3, 1)
        .await
        .expect("read");
    assert_eq!(newest.movies.len(), 1);
    assert_eq!(newest.movies[0].discovery_key(), "tmdb:movie:2");
}

#[tokio::test]
async fn an_unchanged_sweep_writes_nothing() {
    let store = store().await;
    let seen = [movie("1", 1)];
    let participants = [(ACCOUNT.to_string(), VIEWER.to_string())];
    assert_eq!(merge_as(&store, CONNECTION, VIEWER, &seen, 10).await, 1);
    let before = total_changes(&store).await;
    assert_eq!(merge_as(&store, CONNECTION, VIEWER, &seen, 11).await, 0);
    assert_eq!(merge_as(&store, CONNECTION, VIEWER, &[], 11).await, 0);
    store
        .retain_connection_participants(CONNECTION, &participants)
        .await
        .expect("retain");
    assert_eq!(
        store
            .prune_watched_identities(day(10))
            .await
            .expect("prune"),
        0
    );
    assert_eq!(total_changes(&store).await, before);
}

#[tokio::test]
async fn a_title_gone_from_the_server_stays_watched_until_no_sweep_saw_it_for_long() {
    let store = store().await;
    merge_as(
        &store,
        CONNECTION,
        VIEWER,
        &[movie("1", 1), movie("2", 1)],
        10,
    )
    .await;
    merge_as(&store, CONNECTION, VIEWER, &[movie("2", 1)], 60).await;
    assert_eq!(read(&store, VIEWER).await.0.len(), 2);
    assert_eq!(
        store
            .prune_watched_identities(day(50))
            .await
            .expect("prune"),
        1
    );
    assert_eq!(read(&store, VIEWER).await.0, ["tmdb:movie:2"]);
}

#[tokio::test]
async fn an_ended_link_takes_its_rows_and_no_other() {
    let store = store().await;
    merge_as(&store, CONNECTION, VIEWER, &[movie("1", 1)], 10).await;
    merge_as(&store, OTHER_CONNECTION, VIEWER, &[movie("2", 1)], 10).await;
    store
        .retain_connection_participants(CONNECTION, &[])
        .await
        .expect("retain");
    assert_eq!(read(&store, VIEWER).await.0, ["tmdb:movie:2"]);
}

#[tokio::test]
async fn a_deleted_connection_or_user_takes_its_rows() {
    let store = store().await;
    merge_as(&store, CONNECTION, VIEWER, &[movie("1", 1)], 10).await;
    merge_as(&store, OTHER_CONNECTION, VIEWER, &[movie("2", 1)], 10).await;
    write(
        &store,
        "DELETE FROM media_server_connections WHERE id = {}",
        vec![text(CONNECTION)],
    )
    .await;
    assert_eq!(read(&store, VIEWER).await.0, ["tmdb:movie:2"]);
    write(
        &store,
        "DELETE FROM users WHERE id = {}",
        vec![text(VIEWER)],
    )
    .await;
    assert!(read(&store, VIEWER).await.0.is_empty());
}

async fn plan(store: &MediaServerSignalStore, sql: &str, args: &[SqlArg]) -> Vec<String> {
    SqlRuntime::fetch_all(
        store.datastore.read_exec(),
        &format!("EXPLAIN QUERY PLAN {sql}"),
        args,
    )
    .await
    .expect("query plan")
    .iter()
    .map(|row| row.text("detail").expect("plan detail"))
    .collect()
}

#[tokio::test]
async fn both_reads_walk_the_viewers_index_alone_without_sorting() {
    let store = store().await;
    for (sql, args) in [
        (
            WATCHED_MOVIES_SQL,
            vec![text(VIEWER), text("movie"), SqlArg::I64(10)],
        ),
        (
            WATCHED_SERIES_SQL,
            vec![
                text(VIEWER),
                text("series"),
                SqlArg::I64(3),
                SqlArg::I64(10),
            ],
        ),
    ] {
        let plan = plan(&store, sql, &args).await;
        assert_eq!(plan.len(), 1, "{plan:?}");
        assert!(
            plan[0].contains(
                "USING COVERING INDEX idx_media_server_watched_identities_user \
                 (scryer_user_id=? AND media_kind=?)"
            ),
            "{plan:?}"
        );
    }
}
