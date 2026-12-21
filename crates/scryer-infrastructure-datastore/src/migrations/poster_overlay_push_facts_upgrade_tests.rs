use sqlx::sqlite::SqlitePoolOptions;

/// The migration that stores a push's countdown and a collection poster's
/// logo as facts of their own: release 0.23.4's, which also creates both
/// tables, so no released database holds a row for it to move.
const PUSH_FACTS_VERSION: i64 = 377;

const SQLITE_MIGRATION: &str =
    include_str!("../../../scryer/src/db/migrations/0377_release_0_23_4.sql");
const POSTGRES_MIGRATION: &str =
    include_str!("../../../scryer/src/db/postgres/migrations/0377_release_0_23_4.sql");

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

#[tokio::test]
async fn the_upgrade_stores_the_countdown_and_logo_in_their_own_columns() {
    let pool = pool_before_upgrade().await;

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade should apply");

    let push_columns = columns(&pool, "poster_overlay_push_state").await;
    assert!(push_columns.contains(&"pushed_countdown".to_string()));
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

    let list_columns = columns(&pool, "plex_collection_lists").await;
    assert!(list_columns.contains(&"poster_logo_choice".to_string()));
    for gone in ["poster_logo", "poster_logo_source"] {
        assert!(!list_columns.contains(&gone.to_string()), "{gone}");
    }
    // The list's subscription plays no part in the check.
    execute(&pool, "PRAGMA foreign_keys = OFF").await.unwrap();
    execute(
        &pool,
        "INSERT INTO plex_collection_lists (subscription_id, poster_logo_choice, updated_at)
         VALUES ('list-none', 'none', '2026-01-01T00:00:00Z')",
    )
    .await
    .expect("a stored choice is accepted");
    execute(&pool, "PRAGMA foreign_keys = ON").await.unwrap();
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
