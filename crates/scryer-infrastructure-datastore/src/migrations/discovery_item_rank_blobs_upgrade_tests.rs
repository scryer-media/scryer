use sqlx::sqlite::SqlitePoolOptions;

/// The migration that adds the top reason column and the rank blob table.
const MIGRATION_VERSION: i64 = 404;

const POSTGRES: &str =
    include_str!("../../../scryer/src/db/postgres/migrations/0404_discovery_item_rank_blobs.sql");

#[tokio::test]
async fn rank_blob_upgrade_keeps_items_and_cascades_blobs_with_their_item() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    super::replay_source_catalog_for_fresh_install(&pool, Some(MIGRATION_VERSION - 1), true)
        .await
        .expect("pre-upgrade catalog should apply");
    // The fixture items stand alone; their parent run and title are not part
    // of what this migration touches.
    sqlx::raw_sql(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO discovery_items (id, run_id, discovery_title_id, source_run_kind)
         VALUES ('item-before', 'run-fixture', 'title-fixture', 'context_snapshot'),
                ('item-after', 'run-fixture', 'title-fixture', 'context_snapshot');",
    )
    .execute(&pool)
    .await
    .expect("pre-upgrade items should insert");

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade must apply");

    let reason: Option<i64> =
        sqlx::query_scalar("SELECT top_reason FROM discovery_items WHERE id = 'item-before'")
            .fetch_one(&pool)
            .await
            .expect("existing item should survive the upgrade");
    assert_eq!(reason, None);

    sqlx::raw_sql(
        "PRAGMA foreign_keys = ON;
         UPDATE discovery_items SET top_reason = 9 WHERE id = 'item-after';
         INSERT INTO discovery_item_rank_blobs (item_id, components)
         VALUES ('item-before', X'0100'), ('item-after', X'01010200000000');",
    )
    .execute(&pool)
    .await
    .expect("rank blobs should insert");
    let reason: Option<i64> =
        sqlx::query_scalar("SELECT top_reason FROM discovery_items WHERE id = 'item-after'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reason, Some(9));

    let duplicate = sqlx::query(
        "INSERT INTO discovery_item_rank_blobs (item_id, components) VALUES ('item-after', X'01')",
    )
    .execute(&pool)
    .await;
    assert!(duplicate.is_err(), "one blob per item");
    let orphan = sqlx::query(
        "INSERT INTO discovery_item_rank_blobs (item_id, components) VALUES ('item-missing', X'01')",
    )
    .execute(&pool)
    .await;
    assert!(orphan.is_err(), "a blob needs its item");

    sqlx::query("DELETE FROM discovery_items WHERE id = 'item-after'")
        .execute(&pool)
        .await
        .unwrap();
    let remaining: Vec<String> =
        sqlx::query_scalar("SELECT item_id FROM discovery_item_rank_blobs ORDER BY item_id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(remaining, ["item-before"]);

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("later startup must be idempotent");
}

#[tokio::test]
async fn rank_blob_postgres_upgrade_adds_column_and_cascading_table() {
    let Ok(url) = std::env::var("SCRYER_TEST_POSTGRES_URL") else {
        eprintln!("skipped: SCRYER_TEST_POSTGRES_URL must name an isolated test database");
        return;
    };
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    // Temporary tables keep this migration fixture isolated from persistent
    // data; the migration's own CREATE TABLE lands in the same session.
    sqlx::raw_sql(
        "CREATE TEMP TABLE discovery_items (id TEXT PRIMARY KEY NOT NULL);
         INSERT INTO discovery_items VALUES ('item-before');",
    )
    .execute(&pool)
    .await
    .unwrap();
    // The fixed migration text with one fixed substitution; no outside input.
    sqlx::raw_sql(sqlx::AssertSqlSafe(POSTGRES.replace(
        "CREATE TABLE discovery_item_rank_blobs",
        "CREATE TEMP TABLE discovery_item_rank_blobs",
    )))
    .execute(&pool)
    .await
    .unwrap();

    let reason: Option<i16> =
        sqlx::query_scalar("SELECT top_reason FROM discovery_items WHERE id = 'item-before'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reason, None);
    sqlx::raw_sql(
        "UPDATE discovery_items SET top_reason = 9;
         INSERT INTO discovery_item_rank_blobs VALUES ('item-before', '\\x0100'::bytea);
         DELETE FROM discovery_items WHERE id = 'item-before';",
    )
    .execute(&pool)
    .await
    .unwrap();
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM discovery_item_rank_blobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining, 0);
}
