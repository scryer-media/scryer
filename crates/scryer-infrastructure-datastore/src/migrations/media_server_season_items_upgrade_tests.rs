use sqlx::sqlite::SqlitePoolOptions;

/// The migration that lets the library mapping hold season rows.
const SEASON_ITEMS_VERSION: i64 = 378;

const SQLITE_MIGRATION: &str =
    include_str!("../../../scryer/src/db/migrations/0378_media_server_playback_season_items.sql");
const POSTGRES_MIGRATION: &str = include_str!(
    "../../../scryer/src/db/postgres/migrations/0378_media_server_playback_season_items.sql"
);

async fn pool_before_upgrade() -> sqlx::SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    super::replay_source_catalog_for_fresh_install(&pool, Some(SEASON_ITEMS_VERSION - 1), true)
        .await
        .expect("pre-upgrade catalog should apply");
    pool
}

async fn execute(pool: &sqlx::SqlitePool, sql: &str) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
        .execute(pool)
        .await
        .map(|_| ())
}

async fn count(pool: &sqlx::SqlitePool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_string()))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// A synthetic connection with a title row and an episode row.
async fn seed(pool: &sqlx::SqlitePool) {
    execute(
        pool,
        "INSERT INTO media_server_connections
            (id, provider, display_name, base_url, created_at, updated_at)
         VALUES ('connection-1', 'jellyfin', 'Fixture Server', 'http://server.invalid',
             '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .await
    .unwrap();
    execute(
        pool,
        "INSERT INTO media_server_playback_items
            (connection_id, entity_kind, entity_id, provider_item_id, last_seen_at)
         VALUES ('connection-1', 'title', 'title-1', 'srv-series-1', '2026-01-01T00:00:00Z'),
                ('connection-1', 'episode', 'episode-1', 'srv-episode-1', '2026-01-01T00:00:00Z')",
    )
    .await
    .unwrap();
}

async fn rows(pool: &sqlx::SqlitePool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT connection_id || '|' || entity_kind || '|' || entity_id || '|'
                || provider_item_id || '|' || last_seen_at
           FROM media_server_playback_items
          ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn the_upgrade_accepts_season_rows_and_keeps_the_existing_mapping() {
    let pool = pool_before_upgrade().await;
    seed(&pool).await;
    let season_row = "INSERT INTO media_server_playback_items
            (connection_id, entity_kind, entity_id, provider_item_id, last_seen_at)
         VALUES ('connection-1', 'season', 'collection-1', 'srv-season-1', '2026-01-01T00:00:00Z')";
    assert!(
        execute(&pool, season_row).await.is_err(),
        "the old CHECK refuses a season row"
    );
    let kept = rows(&pool).await;

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade should apply");

    assert_eq!(rows(&pool).await, kept, "existing rows are carried over");
    for index in [
        "idx_media_server_playback_items_entity",
        "idx_media_server_playback_items_provider_item",
    ] {
        assert_eq!(
            count(
                &pool,
                &format!(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = '{index}'"
                ),
            )
            .await,
            1,
            "{index}"
        );
    }
    execute(&pool, season_row)
        .await
        .expect("a season row is accepted");
    assert!(
        execute(
            &pool,
            "INSERT INTO media_server_playback_items
                (connection_id, entity_kind, entity_id, provider_item_id, last_seen_at)
             VALUES ('connection-1', 'collection', 'collection-2', 'srv-2', '2026-01-01T00:00:00Z')",
        )
        .await
        .is_err(),
        "other kinds are still refused"
    );

    // Rows still go with their connection.
    execute(&pool, "PRAGMA foreign_keys = ON").await.unwrap();
    execute(
        &pool,
        "DELETE FROM media_server_connections WHERE id = 'connection-1'",
    )
    .await
    .unwrap();
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM media_server_playback_items").await,
        0
    );
}

#[test]
fn both_engines_allow_the_same_kinds() {
    for sql in [SQLITE_MIGRATION, POSTGRES_MIGRATION] {
        assert!(sql.contains("CHECK (entity_kind IN ('title', 'episode', 'season'))"));
    }
    assert!(POSTGRES_MIGRATION.contains("media_server_playback_items_entity_kind_check"));
}
