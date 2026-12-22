use std::collections::BTreeSet;

use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

/// The last migration of 0.24.0.
const RELEASE_0_24_0: i64 = 385;
/// The migration that added the facets a rule pack's rule is limited to.
const RULE_FACET_SCOPE: i64 = 400;
/// The last migration before titles' tags leave their JSON column.
const BEFORE_TITLE_ROWS: i64 = 402;

async fn pool_at(through: Option<i64>) -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory SQLite should open");
    super::replay_source_catalog_for_fresh_install(&pool, through, true)
        .await
        .expect("the catalog should apply");
    pool
}

/// Every column (`table.column type notnull pk`) and every named index.
async fn schema(pool: &SqlitePool) -> BTreeSet<String> {
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT m.name || '.' || c.name || ' ' || c.type || ' ' || c.\"notnull\" || ' ' || c.pk
           FROM sqlite_master m JOIN pragma_table_info(m.name) c
          WHERE m.type = 'table' AND m.name NOT LIKE 'sqlite_%'",
    )
    .fetch_all(pool)
    .await
    .expect("columns should read");
    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT 'index ' || tbl_name || '.' || name FROM sqlite_master
          WHERE type = 'index' AND sql IS NOT NULL",
    )
    .fetch_all(pool)
    .await
    .expect("indexes should read");
    columns.into_iter().chain(indexes).collect()
}

async fn upgrade_from(through: i64) -> SqlitePool {
    let pool = pool_at(Some(through)).await;
    // The fixture title stands alone: no library or root folder.
    sqlx::raw_sql(
        r#"PRAGMA foreign_keys = OFF;
           INSERT INTO titles (id, name, facet, monitored, root_folder_id, library_id, created_at, tags)
           VALUES ('title-1', 'Harbor Lights', 'series', 1, 'root-1', 'library-1',
                   '2026-01-01T00:00:00Z',
                   '["scryer:quality-profile:profile-1","kids"]');
           INSERT INTO title_content_ratings (title_id, sort_index, country, certifications_json)
           VALUES ('title-1', 0, 'US', '[{"value":"TV-PG","source":"tvdb"}]');"#,
    )
    .execute(&pool)
    .await
    .expect("the earlier release's rows should insert");

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("the upgrade should apply");
    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("a later startup should change nothing");
    pool
}

async fn assert_upgraded(through: i64) {
    let upgraded = upgrade_from(through).await;
    let fresh = pool_at(None).await;
    let (upgraded_schema, fresh_schema) = (schema(&upgraded).await, schema(&fresh).await);
    assert_eq!(
        upgraded_schema
            .symmetric_difference(&fresh_schema)
            .collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "an upgrade from {through} must end at the schema of a new install"
    );

    let title: (String, Option<String>) =
        sqlx::query_as("SELECT name, quality_profile_id FROM titles WHERE id = 'title-1'")
            .fetch_one(&upgraded)
            .await
            .expect("the title should survive");
    assert_eq!(title, ("Harbor Lights".into(), Some("profile-1".into())));
    let labels: Vec<String> = sqlx::query_scalar(
        "SELECT d.label FROM title_tags t JOIN title_tag_definitions d ON d.id = t.tag_id
          WHERE t.title_id = 'title-1' ORDER BY t.position",
    )
    .fetch_all(&upgraded)
    .await
    .expect("labels should read");
    assert_eq!(labels, ["kids"]);
    let certifications: Vec<(String, String)> = sqlx::query_as(
        "SELECT country, value FROM title_content_certifications WHERE title_id = 'title-1'",
    )
    .fetch_all(&upgraded)
    .await
    .expect("certifications should read");
    assert_eq!(certifications, [("US".into(), "TV-PG".into())]);
}

#[tokio::test]
async fn an_upgrade_from_0_24_0_ends_at_a_new_installs_schema() {
    assert_upgraded(RELEASE_0_24_0).await;
}

#[tokio::test]
async fn an_upgrade_from_rule_facet_scope_ends_at_a_new_installs_schema() {
    assert_upgraded(RULE_FACET_SCOPE).await;
}

#[tokio::test]
async fn an_upgrade_from_before_title_rows_ends_at_a_new_installs_schema() {
    assert_upgraded(BEFORE_TITLE_ROWS).await;
}
