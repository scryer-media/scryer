use sqlx::sqlite::SqlitePoolOptions;

/// The migration that stores a push's countdown and a collection poster's
/// logo as facts of their own.
const PUSH_FACTS_VERSION: i64 = 400;

const SQLITE_MIGRATION: &str =
    include_str!("../../../scryer/src/db/migrations/0400_poster_overlay_push_facts.sql");
const POSTGRES_MIGRATION: &str =
    include_str!("../../../scryer/src/db/postgres/migrations/0400_poster_overlay_push_facts.sql");

async fn pool_before_upgrade() -> sqlx::SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    super::replay_source_catalog_for_fresh_install(&pool, Some(PUSH_FACTS_VERSION - 1), true)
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

async fn columns(pool: &sqlx::SqlitePool, table: &str) -> Vec<String> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT name FROM pragma_table_info('{table}') ORDER BY name"
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Push records with and without a countdown stamp in their change key, and
/// collection lists with every stored logo setting.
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
        "INSERT INTO poster_overlay_push_state
            (connection_id, title_id, provider_item_id, pushed_input_hash, original_tag,
             original_digest, captured_at, updated_at)
         VALUES ('connection-1', 'title-plain', 'item-1', 'aa11', 'tag', 'digest',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'),
                ('connection-1', 'title-dated', 'item-2', 'bb22+2026-01-01.3.1', NULL, NULL,
                 NULL, '2026-01-01T00:00:00Z'),
                ('connection-1', 'title-unpushed', 'item-3', NULL, NULL, NULL, NULL,
                 '2026-01-01T00:00:00Z')",
    )
    .await
    .unwrap();
    // The lists' subscriptions play no part in the upgrade.
    execute(pool, "PRAGMA foreign_keys = OFF").await.unwrap();
    execute(
        pool,
        "INSERT INTO plex_collection_lists
            (subscription_id, poster_logo, poster_logo_source, updated_at)
         VALUES ('list-provider', 1, NULL, '2026-01-01T00:00:00Z'),
                ('list-none', 0, NULL, '2026-01-01T00:00:00Z'),
                ('list-custom', 1, 'custom', '2026-01-01T00:00:00Z'),
                ('list-custom-switch-off', 0, 'custom', '2026-01-01T00:00:00Z')",
    )
    .await
    .unwrap();
    execute(pool, "PRAGMA foreign_keys = ON").await.unwrap();
}

#[tokio::test]
async fn the_upgrade_moves_the_countdown_and_logo_into_their_own_columns() {
    let pool = pool_before_upgrade().await;
    seed(&pool).await;

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade should apply");

    let pushed: Vec<(String, Option<String>, i64)> = sqlx::query_as(
        "SELECT title_id, pushed_input_hash, pushed_countdown
           FROM poster_overlay_push_state
          ORDER BY title_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        pushed,
        vec![
            (
                "title-dated".to_string(),
                Some("bb22+2026-01-01.3.1".to_string()),
                1
            ),
            ("title-plain".to_string(), Some("aa11".to_string()), 0),
            ("title-unpushed".to_string(), None, 0),
        ]
    );
    let push_columns = columns(&pool, "poster_overlay_push_state").await;
    for gone in ["original_tag", "original_digest", "captured_at"] {
        assert!(!push_columns.contains(&gone.to_string()), "{gone}");
    }
    let index: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM pragma_index_info('idx_poster_overlay_push_state_countdown')
          ORDER BY seqno",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(index, vec!["pushed_countdown", "title_id"]);

    let logos: Vec<(String, String)> = sqlx::query_as(
        "SELECT subscription_id, poster_logo_choice
           FROM plex_collection_lists
          ORDER BY subscription_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        logos,
        vec![
            ("list-custom".to_string(), "custom".to_string()),
            ("list-custom-switch-off".to_string(), "custom".to_string()),
            ("list-none".to_string(), "none".to_string()),
            ("list-provider".to_string(), "provider".to_string()),
        ]
    );
    let list_columns = columns(&pool, "plex_collection_lists").await;
    for gone in ["poster_logo", "poster_logo_source"] {
        assert!(!list_columns.contains(&gone.to_string()), "{gone}");
    }
    assert!(
        execute(
            &pool,
            "UPDATE plex_collection_lists SET poster_logo_choice = 'imdb'
              WHERE subscription_id = 'list-none'",
        )
        .await
        .is_err(),
        "only the three choices are stored"
    );
}

#[test]
fn both_engines_store_the_same_facts() {
    for sql in [SQLITE_MIGRATION, POSTGRES_MIGRATION] {
        assert!(sql.contains("WHERE pushed_input_hash LIKE '%+%'"));
        assert!(sql.contains("ON poster_overlay_push_state(pushed_countdown, title_id)"));
        assert!(sql.contains("CHECK (poster_logo_choice IN ('provider', 'custom', 'none'))"));
        for column in [
            "original_tag",
            "original_digest",
            "captured_at",
            "poster_logo",
            "poster_logo_source",
        ] {
            assert!(sql.contains(&format!("DROP COLUMN {column};")), "{column}");
        }
    }
}
