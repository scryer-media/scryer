use sqlx::sqlite::SqlitePoolOptions;

/// The migration that adds the numeric column.
const MIGRATION_VERSION: i64 = 396;

const POSTGRES: &str = include_str!(
    "../../../scryer/src/db/postgres/migrations/0396_discovery_rank_component_numeric_value.sql"
);

#[tokio::test]
async fn rank_component_numeric_value_upgrade_keeps_legacy_text_rows() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    super::replay_source_catalog_for_fresh_install(&pool, Some(MIGRATION_VERSION - 1), true)
        .await
        .expect("pre-upgrade catalog should apply");
    // The fixture row stands alone; its parent run and item are not part of
    // what this migration touches.
    sqlx::raw_sql(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO discovery_item_rank_components
            (item_id, run_id, component_index, component_name, component_value)
         VALUES ('item-legacy', 'run-legacy', 0, 'related:score', '0.42');",
    )
    .execute(&pool)
    .await
    .expect("legacy rank component row should insert");

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade must apply");

    let row: (String, String, Option<f64>) = sqlx::query_as(
        "SELECT component_name, component_value, component_numeric_value
         FROM discovery_item_rank_components
         WHERE item_id = 'item-legacy' AND component_index = 0",
    )
    .fetch_one(&pool)
    .await
    .expect("legacy row should survive the upgrade");
    assert_eq!(row, ("related:score".to_string(), "0.42".to_string(), None));

    sqlx::query(
        "INSERT INTO discovery_item_rank_components
            (item_id, run_id, component_index, component_name, component_numeric_value)
         VALUES ('item-new', 'run-new', 0, 'taste:grade', 3.5)",
    )
    .execute(&pool)
    .await
    .expect("typed rank component row should insert");
    let row: (String, Option<f64>) = sqlx::query_as(
        "SELECT component_value, component_numeric_value
         FROM discovery_item_rank_components
         WHERE item_id = 'item-new' AND component_index = 0",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row, (String::new(), Some(3.5)));

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("later startup must be idempotent");
}

#[tokio::test]
async fn rank_component_numeric_value_postgres_keeps_legacy_text_rows() {
    let Ok(url) = std::env::var("SCRYER_TEST_POSTGRES_URL") else {
        eprintln!("skipped: SCRYER_TEST_POSTGRES_URL must name an isolated test database");
        return;
    };
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    // A temporary table keeps this migration fixture isolated from persistent data.
    sqlx::raw_sql(
        "CREATE TEMP TABLE discovery_item_rank_components (
            item_id TEXT NOT NULL, run_id TEXT NOT NULL, component_index INTEGER NOT NULL,
            component_name TEXT NOT NULL DEFAULT '', component_value TEXT NOT NULL DEFAULT '',
            UNIQUE (item_id, component_index));
         INSERT INTO discovery_item_rank_components VALUES
            ('item-legacy', 'run-legacy', 0, 'related:score', '0.42');",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::raw_sql(POSTGRES).execute(&pool).await.unwrap();

    let row: (String, Option<f64>) = sqlx::query_as(
        "SELECT component_value, component_numeric_value
         FROM discovery_item_rank_components WHERE item_id = 'item-legacy'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row, ("0.42".to_string(), None));
    sqlx::query(
        "INSERT INTO discovery_item_rank_components
            (item_id, run_id, component_index, component_name, component_numeric_value)
         VALUES ('item-new', 'run-new', 0, 'taste:grade', 3.5)",
    )
    .execute(&pool)
    .await
    .unwrap();
    let value: Option<f64> = sqlx::query_scalar(
        "SELECT component_numeric_value FROM discovery_item_rank_components
         WHERE item_id = 'item-new'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(value, Some(3.5));
}
