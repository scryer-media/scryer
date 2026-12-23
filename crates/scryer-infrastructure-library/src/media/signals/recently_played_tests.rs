//! The recently played titles read against a real sqlite database.

use std::sync::Arc;

use chrono::{DateTime, Duration, TimeZone, Utc};
use scryer_application::{MediaServerSignalRepository, RecentlyPlayedTitle};
use scryer_domain::{MediaServerProvider, MediaServerSignalKind, NewUserMediaSignal};
use sqlx::sqlite::SqlitePoolOptions;

use super::{MediaServerSignalStore, RECENT_PLAY_ROWS, RECENTLY_PLAYED_TITLES_SQL};
use crate::queries::sql_runtime::{SqlArg, SqlRuntime, StoreDatastore};

const CONNECTION: &str = "connection-a";
const VIEWER: &str = "viewer-a";
const OTHER_VIEWER: &str = "viewer-b";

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
    let datastore = StoreDatastore::Sqlite {
        pool,
        writer_gate: Arc::new(tokio::sync::Mutex::new(())),
    };
    SqlRuntime::execute_write(
        &datastore,
        "recently_played_fixture",
        "INSERT INTO media_server_connections
            (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ({}, 'jellyfin', {}, 'http://media.example.test', {}, {})",
        vec![
            SqlArg::Text(CONNECTION.to_string()),
            SqlArg::Text(CONNECTION.to_string()),
            SqlArg::Timestamp(day(0)),
            SqlArg::Timestamp(day(0)),
        ],
    )
    .await
    .expect("seed connection");
    MediaServerSignalStore::new(datastore)
}

fn day(offset: i64) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0)
        .single()
        .expect("fixture day")
        + Duration::days(offset)
}

fn play(
    user: &str,
    item: &str,
    title: Option<&str>,
    played_at: Option<DateTime<Utc>>,
) -> NewUserMediaSignal {
    NewUserMediaSignal {
        provider: MediaServerProvider::Jellyfin,
        scryer_user_id: Some(user.to_string()),
        provider_item_id: item.to_string(),
        kind: MediaServerSignalKind::Movie,
        scryer_title_id: title.map(str::to_string),
        scryer_episode_id: None,
        season_number: None,
        played: true,
        play_count: 1,
        last_played_at: played_at,
        is_favorite: false,
        observed_at: day(30),
    }
}

fn episode(item: &str, title: &str, played_at: DateTime<Utc>) -> NewUserMediaSignal {
    NewUserMediaSignal {
        kind: MediaServerSignalKind::Episode,
        scryer_episode_id: Some(format!("episode-{item}")),
        ..play(VIEWER, item, Some(title), Some(played_at))
    }
}

async fn seed(store: &MediaServerSignalStore, account: &str, signals: &[NewUserMediaSignal]) {
    store
        .replace_participant_signals(CONNECTION, account, signals, None)
        .await
        .expect("seed signals");
}

fn title(title_id: &str, last_played_at: DateTime<Utc>) -> RecentlyPlayedTitle {
    RecentlyPlayedTitle {
        title_id: title_id.to_string(),
        last_played_at,
    }
}

#[tokio::test]
async fn titles_come_latest_play_first_and_only_the_users_own() {
    let store = store().await;
    let unplayed = NewUserMediaSignal {
        played: false,
        ..play(VIEWER, "unplayed", Some("title-unplayed"), Some(day(20)))
    };
    seed(
        &store,
        "account-a",
        &[
            play(VIEWER, "old", Some("title-old"), Some(day(4))),
            play(VIEWER, "edge", Some("title-edge"), Some(day(5))),
            play(VIEWER, "movie", Some("title-movie"), Some(day(12))),
            // A series is one title, at its latest episode.
            episode("e1", "title-series", day(10)),
            episode("e2", "title-series", day(15)),
            play(VIEWER, "unmapped", None, Some(day(19))),
            play(VIEWER, "undated", Some("title-undated"), None),
            unplayed,
        ],
    )
    .await;
    seed(
        &store,
        "account-b",
        &[play(
            OTHER_VIEWER,
            "other",
            Some("title-other"),
            Some(day(18)),
        )],
    )
    .await;

    let expected = vec![
        title("title-series", day(15)),
        title("title-movie", day(12)),
        title("title-edge", day(5)),
    ];
    assert_eq!(
        store
            .recently_played_titles(VIEWER, day(5), 30)
            .await
            .expect("recent plays"),
        expected
    );
    assert_eq!(
        store
            .recently_played_titles(VIEWER, day(5), 2)
            .await
            .expect("recent plays"),
        expected[..2]
    );
    assert_eq!(
        store
            .recently_played_titles(OTHER_VIEWER, day(5), 30)
            .await
            .expect("recent plays"),
        vec![title("title-other", day(18))]
    );
    for (user, limit) in [("viewer-unknown", 30), (VIEWER, 0)] {
        assert_eq!(
            store
                .recently_played_titles(user, day(5), limit)
                .await
                .expect("recent plays"),
            Vec::new()
        );
    }
}

#[tokio::test]
async fn the_read_walks_the_recent_plays_index_alone() {
    let store = store().await;
    let plan = SqlRuntime::fetch_all(
        store.datastore.read_exec(),
        &format!("EXPLAIN QUERY PLAN {RECENTLY_PLAYED_TITLES_SQL}"),
        &[
            SqlArg::Text(VIEWER.to_string()),
            SqlArg::Bool(true),
            SqlArg::Timestamp(day(0)),
            SqlArg::I64(RECENT_PLAY_ROWS),
            SqlArg::I64(30),
        ],
    )
    .await
    .expect("query plan")
    .iter()
    .map(|row| row.text("detail").expect("plan detail"))
    .collect::<Vec<_>>();
    assert!(
        plan.iter().any(|detail| detail.contains(
            "USING COVERING INDEX idx_media_server_signals_recent_plays \
             (scryer_user_id=? AND played=? AND last_played_at>?)"
        )),
        "{plan:?}"
    );
    // The only sorts are over the bounded inner rows, never over the history.
    let walk = plan
        .iter()
        .position(|detail| detail.contains("idx_media_server_signals_recent_plays"))
        .expect("index walk");
    assert!(
        plan[..walk]
            .iter()
            .all(|detail| !detail.contains("TEMP B-TREE")),
        "{plan:?}"
    );
}
