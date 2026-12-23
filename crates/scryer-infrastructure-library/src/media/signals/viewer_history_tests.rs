//! The viewer title history read against a real sqlite database.

use std::sync::Arc;

use chrono::{DateTime, Duration, TimeZone, Utc};
use scryer_application::{
    AudienceFavorite, AudienceFavoriteAccount, AudienceFavoriteAccountRead,
    MediaServerSignalRepository, SignalRosterLink, ViewerTitleHistory,
};
use scryer_domain::{MediaServerProvider, MediaServerSignalKind, NewUserMediaSignal};
use sqlx::sqlite::SqlitePoolOptions;

use super::{
    MediaServerSignalStore, RECENT_PLAY_ROWS, RECENTLY_PLAYED_TITLES_SQL, VIEWER_FAVORITE_ROWS,
    VIEWER_FAVORITE_TITLES_SQL, viewer_title_totals_sql,
};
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
        "viewer_history_fixture",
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

/// A movie played once, the last time at `last_played_at`.
fn title(title_id: &str, last_played_at: DateTime<Utc>) -> ViewerTitleHistory {
    ViewerTitleHistory {
        title_id: title_id.to_string(),
        last_played_at: Some(last_played_at),
        finished_episodes: 0,
        movie_play_count: 1,
        is_favorite: false,
    }
}

fn series(title_id: &str, last_played_at: DateTime<Utc>, episodes: i64) -> ViewerTitleHistory {
    ViewerTitleHistory {
        finished_episodes: episodes,
        movie_play_count: 0,
        ..title(title_id, last_played_at)
    }
}

fn audience_favorite(account: &str, item: &str, title: Option<&str>) -> AudienceFavorite {
    AudienceFavorite {
        connection_id: CONNECTION.to_string(),
        external_account_id: account.to_string(),
        provider_item_id: item.to_string(),
        kind: MediaServerSignalKind::Series,
        scryer_title_id: title.map(str::to_string),
        scryer_episode_id: None,
        season_number: None,
    }
}

async fn query_plan(store: &MediaServerSignalStore, sql: &str, args: &[SqlArg]) -> Vec<String> {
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
        series("title-series", day(15), 2),
        title("title-movie", day(12)),
        title("title-edge", day(5)),
    ];
    assert_eq!(
        store
            .viewer_title_history(VIEWER, day(5), 30)
            .await
            .expect("viewer history"),
        expected
    );
    assert_eq!(
        store
            .viewer_title_history(VIEWER, day(5), 2)
            .await
            .expect("viewer history"),
        expected[..2]
    );
    assert_eq!(
        store
            .viewer_title_history(OTHER_VIEWER, day(5), 30)
            .await
            .expect("viewer history"),
        vec![title("title-other", day(18))]
    );
    for (user, limit) in [("viewer-unknown", 30), (VIEWER, 0)] {
        assert_eq!(
            store
                .viewer_title_history(user, day(5), limit)
                .await
                .expect("viewer history"),
            Vec::new()
        );
    }
}

#[tokio::test]
async fn the_read_walks_the_recent_plays_index_alone() {
    let store = store().await;
    let plan = query_plan(
        &store,
        RECENTLY_PLAYED_TITLES_SQL,
        &[
            SqlArg::Text(VIEWER.to_string()),
            SqlArg::Bool(true),
            SqlArg::Timestamp(day(0)),
            SqlArg::I64(RECENT_PLAY_ROWS),
            SqlArg::I64(30),
        ],
    )
    .await;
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

#[tokio::test]
async fn totals_count_what_the_user_finished_and_favourited_and_nobody_elses() {
    let store = store().await;
    let rewatched = |user: &str, item: &str, play_count: i64| NewUserMediaSignal {
        play_count,
        ..play(user, item, Some("title-movie"), Some(day(12)))
    };
    let favorite_episode = NewUserMediaSignal {
        played: false,
        is_favorite: true,
        ..episode("e3", "title-series", day(3))
    };
    seed(
        &store,
        "account-a",
        &[
            // The same movie known under two items is still one viewing each.
            rewatched(VIEWER, "movie", 1),
            rewatched(VIEWER, "movie-copy", 2),
            episode("e1", "title-series", day(10)),
            // Finished long before the window, and still finished.
            episode("e2", "title-series", day(1)),
            favorite_episode,
        ],
    )
    .await;
    seed(
        &store,
        "account-b",
        &[
            rewatched(OTHER_VIEWER, "movie", 9),
            NewUserMediaSignal {
                scryer_user_id: Some(OTHER_VIEWER.to_string()),
                is_favorite: true,
                ..episode("e4", "title-series", day(20))
            },
        ],
    )
    .await;

    assert_eq!(
        store
            .viewer_title_history(VIEWER, day(5), 30)
            .await
            .expect("viewer history"),
        vec![
            ViewerTitleHistory {
                movie_play_count: 2,
                ..title("title-movie", day(12))
            },
            ViewerTitleHistory {
                is_favorite: true,
                ..series("title-series", day(10), 2)
            },
        ]
    );
}

#[tokio::test]
async fn favourites_with_no_recent_play_follow_the_plays_through_the_users_own_accounts() {
    let store = store().await;
    for (account, user, signals) in [
        (
            "account-a",
            VIEWER,
            vec![
                play(VIEWER, "movie", Some("title-movie"), Some(day(12))),
                play(VIEWER, "old", Some("title-old"), Some(day(1))),
            ],
        ),
        ("account-b", OTHER_VIEWER, Vec::new()),
    ] {
        store
            .replace_participant_signals(
                CONNECTION,
                account,
                &signals,
                Some(&SignalRosterLink {
                    link_id: format!("link-{account}"),
                    scryer_user_id: user.to_string(),
                    link_verified_at: None,
                    sweep_started_at: day(30),
                }),
            )
            .await
            .expect("seed signals and roster");
    }
    let account = |id: &str, favorites: Vec<AudienceFavorite>| AudienceFavoriteAccount {
        external_account_id: id.to_string(),
        read: AudienceFavoriteAccountRead::Read {
            favorites,
            unplaced: None,
        },
    };
    store
        .replace_audience_favorites(
            CONNECTION,
            &[
                account(
                    "account-a",
                    vec![
                        audience_favorite("account-a", "f-movie", Some("title-movie")),
                        audience_favorite("account-a", "f-old", Some("title-old")),
                        audience_favorite("account-a", "f-never", Some("title-never-played")),
                        audience_favorite("account-a", "f-unplaced", None),
                    ],
                ),
                account(
                    "account-b",
                    vec![audience_favorite("account-b", "f-b", Some("title-other"))],
                ),
                account(
                    "account-unlinked",
                    vec![audience_favorite(
                        "account-unlinked",
                        "f-c",
                        Some("title-c"),
                    )],
                ),
            ],
            day(30),
        )
        .await
        .expect("seed favourites");

    let favorite = |title_id: &str, movie_play_count: i64| ViewerTitleHistory {
        title_id: title_id.to_string(),
        last_played_at: None,
        finished_episodes: 0,
        movie_play_count,
        is_favorite: true,
    };
    assert_eq!(
        store
            .viewer_title_history(VIEWER, day(5), 30)
            .await
            .expect("viewer history"),
        vec![
            ViewerTitleHistory {
                is_favorite: true,
                ..title("title-movie", day(12))
            },
            favorite("title-never-played", 0),
            favorite("title-old", 1),
        ]
    );
    assert_eq!(
        store
            .viewer_title_history(OTHER_VIEWER, day(5), 30)
            .await
            .expect("viewer history"),
        vec![favorite("title-other", 0)]
    );
}

#[tokio::test]
async fn the_totals_and_favourites_are_read_through_keys_that_name_the_user() {
    let store = store().await;
    let totals = query_plan(
        &store,
        &viewer_title_totals_sql(2),
        &[
            SqlArg::Text(VIEWER.to_string()),
            SqlArg::Text("title-a".to_string()),
            SqlArg::Text("title-b".to_string()),
        ],
    )
    .await;
    assert!(
        totals.iter().any(|detail| detail.contains(
            "USING COVERING INDEX idx_media_server_signals_viewer_title \
             (scryer_user_id=? AND scryer_title_id=?)"
        )),
        "{totals:?}"
    );

    let favorites = query_plan(
        &store,
        VIEWER_FAVORITE_TITLES_SQL,
        &[
            SqlArg::Text(VIEWER.to_string()),
            SqlArg::I64(VIEWER_FAVORITE_ROWS),
        ],
    )
    .await;
    assert!(
        favorites.iter().any(|detail| detail.contains("favorite")
            && detail.contains("(connection_id=? AND external_account_id=?)")),
        "{favorites:?}"
    );
}
