use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use super::{JsonColumn, JsonColumnCounts, MigrationProgress, convert_json_column_sqlite};
use crate::migrations::{MigrationStage, RowProgress};

/// The last migration before the first of these.
const BEFORE: i64 = 408;

async fn pool_before() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory SQLite should open");
    super::super::replay_source_catalog_for_fresh_install(&pool, Some(BEFORE), true)
        .await
        .expect("the earlier catalog should apply");
    pool
}

async fn upgrade(pool: &SqlitePool) {
    super::super::run_migrations(pool, crate::MigrationMode::Apply)
        .await
        .expect("the conversions should apply");
}

async fn plan(pool: &SqlitePool, sql: &'static str) -> Vec<String> {
    let rows: Vec<(i64, i64, i64, String)> = sqlx::query_as(sql).fetch_all(pool).await.unwrap();
    rows.into_iter().map(|row| row.3).collect()
}

async fn exec(pool: &SqlitePool, sql: &'static str) {
    sqlx::raw_sql(sql)
        .execute(pool)
        .await
        .expect("fixture statement should run");
}

async fn insert_titles(pool: &SqlitePool, ids: &[&str]) {
    // Fixture titles stand alone: no library or root folder.
    exec(pool, "PRAGMA foreign_keys = OFF;").await;
    for id in ids {
        sqlx::query(
            "INSERT INTO titles (id, name, facet, monitored, root_folder_id, library_id, created_at)
             VALUES (?1, ?1, 'movie', 1, 'root-fixture', 'library-fixture', '2026-01-01T00:00:00Z')",
        )
        .bind(id)
        .execute(pool)
        .await
        .expect("fixture title should insert");
    }
}

/// `(title, sort index, position, country, value, source, release type)`.
type CertificationRow = (String, i64, i64, String, String, String, Option<i64>);

fn certification(
    owner: &str,
    sort_index: i64,
    position: i64,
    country: &str,
    value: &str,
    source: &str,
    release_type: Option<i64>,
) -> CertificationRow {
    (
        owner.into(),
        sort_index,
        position,
        country.into(),
        value.into(),
        source.into(),
        release_type,
    )
}

const TITLE_RATING_ROWS: &str = r#"INSERT INTO title_content_ratings
        (title_id, sort_index, country, certifications_json, age_rating)
     VALUES
        ('title-ashgrove', 0, 'GB', '[{"value":"15","source":"bbfc","release_type":3}]', 15),
        ('title-ashgrove', 1, 'US',
         '[{"value":" ","source":""},{"value":"R","source":"mpa","release_type":null},{"value":"R","source":"mpa","release_type":null}]', 17),
        ('title-cinderwake', 0, 'US', '[]', NULL),
        ('title-cinderwake', 1, 'US', '', NULL),
        ('title-cinderwake', 2, 'US', 'not json', NULL),
        ('title-cinderwake', 3, 'US', '{"value":"R"}', NULL),
        ('title-emberfall', 0, 'us',
         '["PG",{"source":"tmdb"},{"value":13,"release_type":"theatrical"},null]', 13);"#;

#[tokio::test]
async fn title_certifications_move_to_rows() {
    let pool = pool_before().await;
    insert_titles(
        &pool,
        &["title-ashgrove", "title-cinderwake", "title-emberfall"],
    )
    .await;
    exec(&pool, TITLE_RATING_ROWS).await;

    upgrade(&pool).await;

    let rows: Vec<CertificationRow> = sqlx::query_as(
        "SELECT title_id, sort_index, position, country, value, source, release_type
           FROM title_content_certifications ORDER BY title_id, sort_index, position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        vec![
            certification("title-ashgrove", 0, 0, "GB", "15", "bbfc", Some(3)),
            certification("title-ashgrove", 1, 0, "US", " ", "", None),
            certification("title-ashgrove", 1, 1, "US", "R", "mpa", None),
            certification("title-ashgrove", 1, 2, "US", "R", "mpa", None),
            certification("title-emberfall", 0, 1, "us", "", "tmdb", None),
            certification("title-emberfall", 0, 2, "us", "13", "", None),
        ],
        "entries keep their place; what is not a list of objects holds nothing"
    );
    let old: String = sqlx::query_scalar(
        "SELECT certifications_json FROM title_content_ratings
          WHERE title_id = 'title-cinderwake' AND sort_index = 2",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(old, "not json", "the old column is left as it was");

    upgrade(&pool).await;
}

#[tokio::test]
async fn the_conversion_counts_what_it_leaves_out_and_reports_every_row() {
    let pool = pool_before().await;
    insert_titles(
        &pool,
        &["title-ashgrove", "title-cinderwake", "title-emberfall"],
    )
    .await;
    exec(&pool, TITLE_RATING_ROWS).await;
    exec(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0409_title_content_certifications.sql"),
    )
    .await;

    let progress = MigrationProgress::default();
    progress.begin(MigrationStage::Schema, 1);
    progress.begin_step("title content certifications");
    let mut tx = pool.begin().await.unwrap();
    let counts = convert_json_column_sqlite(&mut tx, JsonColumn::TitleCertifications, &progress)
        .await
        .expect("the conversion should run");
    tx.commit().await.unwrap();
    assert_eq!(
        counts,
        JsonColumnCounts {
            source_rows: 7,
            malformed_documents: 2,
            skipped_entries: 2,
        }
    );
    assert_eq!(
        progress.snapshot().and_then(|snapshot| snapshot.rows),
        Some(RowProgress {
            completed: 7,
            total: 7,
        })
    );
}

/// More rows than one batch, with a title's ratings across the boundary.
#[tokio::test]
async fn batches_neither_skip_nor_repeat_a_row() {
    let pool = pool_before().await;
    exec(&pool, "PRAGMA foreign_keys = OFF;").await;
    exec(
        &pool,
        r#"WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 1202)
           INSERT INTO title_content_ratings (title_id, sort_index, country, certifications_json)
           SELECT printf('title-%04d', i / 7), i % 7, 'US',
                  json_array(json_object('value', CAST(i AS TEXT), 'source', 'tmdb'))
             FROM n;"#,
    )
    .await;

    upgrade(&pool).await;

    let (rows, distinct, sum): (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(DISTINCT value), SUM(CAST(value AS INTEGER))
           FROM title_content_certifications",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((rows, distinct, sum), (1_203, 1_203, 723_003));
}

/// A discovery title holding `document`.
async fn insert_discovery_title(pool: &SqlitePool, id: &str, document: &str) {
    sqlx::query(
        "INSERT INTO discovery_titles (id, target_key, target_key_norm, language, target_kind,
                                       display_title, content_ratings_json)
         VALUES (?1, ?1, ?1, 'eng', 'movie', ?1, ?2)",
    )
    .bind(id)
    .bind(document)
    .execute(pool)
    .await
    .expect("fixture discovery title should insert");
}

#[tokio::test]
async fn discovery_content_ratings_move_to_rows() {
    let pool = pool_before().await;
    for (id, document) in [
        (
            "ashgrove",
            r#"[{"country":"GB","age_rating":15,"age_rating_source":"bbfc","certifications":[{"value":"15","source":"bbfc","release_type":3}]},
                {"country":"US","age_rating":null,"certifications":[{"value":"R","source":"mpa"},{"value":"R","source":"mpa"}]}]"#,
        ),
        ("bramblewick", "[]"),
        ("cinderwake", ""),
        ("dunmere", "not json"),
        ("emberfall", r#"{"country":"US"}"#),
        (
            "fenwick",
            r#"["US",{"certifications":"R","age_rating":"17"},{"country":"US","age_rating":13.5,"certifications":["R"]}]"#,
        ),
        (
            "gildmark",
            r#"[{"country":"US","country":"DE","age_rating":16,"note":{"a":[1]},"certifications":[{"value":13.5,"source":true,"release_type":9999999999}]}]"#,
        ),
    ] {
        insert_discovery_title(&pool, id, document).await;
    }

    upgrade(&pool).await;

    type RatingRow = (String, i64, String, Option<i64>, Option<String>);
    let ratings: Vec<RatingRow> = sqlx::query_as(
        "SELECT discovery_title_id, sort_index, country, age_rating, age_rating_source
           FROM discovery_title_content_ratings ORDER BY discovery_title_id, sort_index",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        ratings,
        vec![
            (
                "ashgrove".into(),
                0,
                "GB".into(),
                Some(15),
                Some("bbfc".into())
            ),
            ("ashgrove".into(), 1, "US".into(), None, None),
            ("fenwick".into(), 1, String::new(), None, None),
            ("fenwick".into(), 2, "US".into(), None, None),
            ("gildmark".into(), 0, "DE".into(), Some(16), None),
        ]
    );
    let certifications: Vec<CertificationRow> = sqlx::query_as(
        "SELECT discovery_title_id, sort_index, position, country, value, source, release_type
           FROM discovery_title_content_certifications
          ORDER BY discovery_title_id, sort_index, position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        certifications,
        vec![
            certification("ashgrove", 0, 0, "GB", "15", "bbfc", Some(3)),
            certification("ashgrove", 1, 0, "US", "R", "mpa", None),
            certification("ashgrove", 1, 1, "US", "R", "mpa", None),
            certification("gildmark", 0, 0, "DE", "13.5", "", None),
        ]
    );

    let details = plan(
        &pool,
        "EXPLAIN QUERY PLAN SELECT discovery_title_id FROM discovery_title_content_certifications
          WHERE LOWER(TRIM(country)) IN ('us', 'usa') AND UPPER(TRIM(value)) IN ('R')",
    )
    .await;
    assert!(
        details
            .iter()
            .any(|detail| detail.contains("idx_discovery_title_content_certifications_value")),
        "{details:#?}"
    );
}

#[tokio::test]
async fn facet_learning_titles_move_to_rows() {
    let pool = pool_before().await;
    for (indexer, facet, document) in [
        (
            "indexer-a",
            "movie",
            r#"["title-c","title-a","title-c","title-b"]"#,
        ),
        ("indexer-a", "series", "[]"),
        ("indexer-b", "movie", "not json"),
        ("indexer-b", "series", r#"["title-a",7,null]"#),
        ("indexer-c", "movie", ""),
        // Postgres text cannot hold the NUL, so neither database keeps it.
        (
            "indexer-d",
            "movie",
            r#"["title-d\u0000","title-d","title-\u0000e"]"#,
        ),
    ] {
        sqlx::query(
            "INSERT INTO indexer_facet_learning (indexer_id, facet, empty_title_ids, revision)
             VALUES (?, ?, ?, 4)",
        )
        .bind(indexer)
        .bind(facet)
        .bind(document)
        .execute(&pool)
        .await
        .unwrap();
    }

    upgrade(&pool).await;

    let rows: Vec<(String, String, String, i64)> = sqlx::query_as(
        "SELECT indexer_id, facet, title_id, position FROM indexer_facet_learning_titles
          ORDER BY indexer_id, facet, position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let row = |indexer: &str, facet: &str, title: &str, position| {
        (
            indexer.to_string(),
            facet.to_string(),
            title.to_string(),
            position,
        )
    };
    assert_eq!(
        rows,
        vec![
            row("indexer-a", "movie", "title-c", 0),
            row("indexer-a", "movie", "title-a", 1),
            row("indexer-a", "movie", "title-b", 2),
            row("indexer-b", "series", "title-a", 0),
            row("indexer-d", "movie", "title-d", 0),
            row("indexer-d", "movie", "title-e", 1),
        ]
    );
    let revisions: Vec<i64> = sqlx::query_scalar("SELECT revision FROM indexer_facet_learning")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(revisions, vec![4; 6], "the learning rows are left alone");

    let details = plan(
        &pool,
        "EXPLAIN QUERY PLAN SELECT title_id FROM indexer_facet_learning_titles
          WHERE indexer_id = 'indexer-a' AND facet = 'movie'",
    )
    .await;
    assert!(
        details
            .iter()
            .any(|detail| detail.contains("SEARCH") && detail.contains("PRIMARY KEY")),
        "{details:#?}"
    );
}

#[tokio::test]
async fn indexer_client_protocols_become_bits() {
    let pool = pool_before().await;
    for (id, document) in [
        ("client-a", r#"["newznab"]"#),
        ("client-b", r#"["torznab"]"#),
        ("client-c", r#"["torznab","newznab"]"#),
        ("client-d", "[]"),
        ("client-e", "not json"),
        ("client-f", r#"["newznab","gopher",3,"newznab"]"#),
        ("client-g", ""),
    ] {
        sqlx::query(
            "INSERT INTO indexer_api_clients
                 (id, name, enabled, protocols_json, key_generation, revision, created_at, updated_at)
             VALUES (?1, ?1, 1, ?2, 1, 1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .bind(id)
        .bind(document)
        .execute(&pool)
        .await
        .unwrap();
    }

    upgrade(&pool).await;

    let rows: Vec<(String, i64)> =
        sqlx::query_as("SELECT id, protocols FROM indexer_api_clients ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        rows,
        [
            ("client-a", 1),
            ("client-b", 2),
            ("client-c", 3),
            ("client-d", 0),
            ("client-e", 0),
            ("client-f", 1),
            ("client-g", 0),
        ]
        .map(|(id, bits)| (id.to_string(), bits))
        .to_vec(),
        "what cannot be read grants nothing"
    );
}

#[tokio::test]
async fn the_unread_json_columns_go_and_their_rows_stay() {
    let pool = pool_before().await;
    exec(&pool, "PRAGMA foreign_keys = OFF;").await;
    exec(
        &pool,
        r#"INSERT INTO history_events (id, event_type, message, occurred_at, created_at, metadata_json)
           VALUES ('event-a', 'fixture', 'Message a', '2026-01-01', '2026-01-02', '{"a":1}'),
                  ('event-b', 'fixture', 'Message b', '2026-01-03', '2026-01-04', NULL),
                  ('event-c', 'fixture', 'Message c', '2026-01-05', '2026-01-06', 'not json');"#,
    )
    .await;

    upgrade(&pool).await;

    for (table, column) in [
        ("collections", "special_movies_json"),
        ("collections", "interstitial_genres_json"),
        ("movie_entities", "genres_json"),
        ("history_events", "metadata_json"),
    ] {
        let left: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name = ?2")
                .bind(table)
                .bind(column)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(left, 0, "{table}.{column}");
    }
    let rows: Vec<(String, String, String)> =
        sqlx::query_as("SELECT id, message, occurred_at FROM history_events ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        rows,
        [
            ("event-a", "Message a", "2026-01-01"),
            ("event-b", "Message b", "2026-01-03"),
            ("event-c", "Message c", "2026-01-05"),
        ]
        .map(|(id, message, at)| (id.to_string(), message.to_string(), at.to_string()))
        .to_vec()
    );
}

/// The upgrade screen shows a step under its catalog description, so the slow
/// column drop has to be a step of its own with a name that says what it is.
#[test]
fn the_history_column_drop_is_a_named_step_of_its_own() {
    let catalog = super::super::embedded_catalog().expect("the catalog should decode");
    let named = |version: i64| {
        catalog
            .migrations
            .iter()
            .find(|migration| migration.version == version)
            .map(|migration| migration.description.as_str())
    };
    assert_eq!(named(413), Some("drop unread json columns"));
    assert_eq!(named(414), Some("drop unread history event metadata"));
}

/// Time for the four conversions over 100,000 library and 100,000 discovery
/// titles, each rated in eight countries. Run with
/// `cargo nextest run -p scryer-infrastructure-datastore --run-ignored only json_column_rows_scale`.
#[tokio::test]
#[ignore = "scale measurement; run on demand"]
async fn json_column_rows_scale() {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("sqlite://{}?mode=rwc", dir.path().join("rows.db").display());
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .unwrap();
    exec(
        &pool,
        "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;",
    )
    .await;
    super::super::replay_source_catalog_for_fresh_install(&pool, Some(BEFORE), true)
        .await
        .unwrap();
    exec(&pool, "PRAGMA foreign_keys = OFF;").await;
    exec(
        &pool,
        r#"WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 799999)
           INSERT INTO title_content_ratings (title_id, sort_index, country, certifications_json)
           SELECT printf('title-%06d', i / 8), i % 8, CASE i % 8 WHEN 3 THEN 'US' ELSE 'GB' END,
                  '[{"value":"PG-13","source":"tmdb","release_type":3}]'
             FROM n;
           WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 99999)
           INSERT INTO discovery_titles (id, target_key, target_key_norm, language, target_kind,
                                         display_title, content_ratings_json)
           SELECT printf('title-%06d', i), printf('key-%06d', i), printf('key-%06d', i), 'eng',
                  'movie', printf('Title %d', i),
                  (SELECT json_group_array(json_object('country',
                              CASE value WHEN 3 THEN 'US' ELSE 'GB' END, 'age_rating', 13,
                              'certifications', json('[{"value":"PG-13","source":"tmdb"}]')))
                     FROM json_each('[0,1,2,3,4,5,6,7]'))
             FROM n;"#,
    )
    .await;

    let started = std::time::Instant::now();
    upgrade(&pool).await;
    println!("0409-0414 took {:?}", started.elapsed());

    for (table, expected) in [
        ("title_content_certifications", 800_000),
        ("discovery_title_content_ratings", 800_000),
        ("discovery_title_content_certifications", 800_000),
    ] {
        let rows: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(rows, expected, "{table}");
    }
}
