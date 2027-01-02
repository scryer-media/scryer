use sqlx::sqlite::SqlitePoolOptions;

const SQLITE: &str =
    include_str!("../../../scryer/src/db/migrations/0401_media_file_page_covering.sql");
const POSTGRES: &str =
    include_str!("../../../scryer/src/db/postgres/migrations/0401_media_file_page_covering.sql");

/// Each index with its columns, `None` for an expression.
const INDEXES: [(&str, &[Option<&str>]); 6] = [
    (
        "idx_media_files_created_order",
        &[Some("created_at"), Some("id"), Some("title_id")],
    ),
    ("idx_media_files_not_live", &[Some("id")]),
    (
        "idx_media_files_quality_order",
        &[None, None, Some("id"), Some("title_id")],
    ),
    (
        "idx_media_files_release_group",
        &[Some("release_group"), Some("id"), Some("title_id")],
    ),
    (
        "idx_media_files_release_group_order",
        &[None, Some("id"), Some("title_id")],
    ),
    (
        "idx_media_files_size_order",
        &[Some("size_bytes"), Some("id"), Some("title_id")],
    ),
];

const SEED: &str = "PRAGMA foreign_keys = OFF;
     INSERT INTO titles (id, name, facet, created_at, root_folder_id, library_id)
     VALUES ('title-1', 'Emberfall', 'series', '2026-01-01T00:00:00Z', 'root-1', 'library-1');
     WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
     INSERT INTO media_files (id, title_id, file_path, size_bytes, created_at)
     SELECT 'file-' || i, 'title-1',
            CASE i % 100 WHEN 0 THEN '/media/.scryer-recycle/' WHEN 1 THEN '/media/.scry-ur-'
                         WHEN 2 THEN '/media/.scryer-upgrade-replacement-'
                         ELSE '/media/Emberfall/' END || i || '.mkv',
            i, '2026-01-01T00:00:00Z'
       FROM n;
     PRAGMA foreign_keys = ON;";

async fn memory_pool() -> sqlx::SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap()
}

async fn assert_indexes(pool: &sqlx::SqlitePool) {
    for (name, expected) in INDEXES {
        let columns: Vec<Option<String>> =
            sqlx::query_scalar("SELECT name FROM pragma_index_info(?) ORDER BY seqno")
                .bind(name)
                .fetch_all(pool)
                .await
                .unwrap();
        let columns = columns.iter().map(Option::as_deref).collect::<Vec<_>>();
        assert_eq!(columns, expected, "{name}");
    }
}

async fn stored_files(pool: &sqlx::SqlitePool) -> Vec<(String, String, i64)> {
    sqlx::query_as("SELECT id, file_path, size_bytes FROM media_files ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn media_file_page_covering_upgrades_a_catalog_and_keeps_its_files() {
    // PostgreSQL keeps the files that are not live out of each index, and so
    // needs no list of them.
    let created = |sql: &str| {
        sql.lines()
            .filter_map(|line| line.strip_prefix("CREATE INDEX IF NOT EXISTS "))
            .filter_map(|line| line.split_whitespace().next().map(str::to_string))
            .collect::<std::collections::BTreeSet<_>>()
    };
    let mut both = created(SQLITE);
    assert!(both.remove("idx_media_files_not_live"));
    assert_eq!(created(POSTGRES), both);
    let pool = memory_pool().await;
    super::replay_source_catalog_for_fresh_install(&pool, Some(400), true)
        .await
        .expect("pre-upgrade catalog should apply");
    sqlx::raw_sql(SEED).execute(&pool).await.unwrap();
    let before = stored_files(&pool).await;
    assert_eq!(before.len(), 500);

    for _ in 0..2 {
        super::run_migrations(&pool, crate::MigrationMode::Apply)
            .await
            .expect("upgrade must apply over stored files, once");
        assert_indexes(&pool).await;
        assert_eq!(stored_files(&pool).await, before);
    }
    // Its statements are safe to run again over their result.
    sqlx::raw_sql(SQLITE).execute(&pool).await.unwrap();
    assert_indexes(&pool).await;
    let not_live: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM media_files INDEXED BY idx_media_files_not_live
          WHERE NOT (instr(file_path, '/.scryer-recycle/') = 0
                     AND instr(file_path, '/.scry-ur-') = 0
                     AND instr(file_path, '/.scryer-upgrade-replacement-') = 0)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(not_live, 15);
}

#[tokio::test]
async fn media_file_page_covering_applies_to_a_fresh_catalog() {
    let pool = memory_pool().await;
    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("fresh migration catalog should apply");
    assert_indexes(&pool).await;
}
