use sqlx::sqlite::SqlitePoolOptions;

const SQLITE: &str = include_str!("../../../scryer/src/db/migrations/0398_media_file_page.sql");
const POSTGRES: &str =
    include_str!("../../../scryer/src/db/postgres/migrations/0398_media_file_page.sql");

const ADDED: [&str; 4] = [
    "idx_media_files_created_order",
    "idx_media_files_quality_order",
    "idx_media_files_release_group_order",
    "idx_media_files_size_order",
];

const SEED: &str = "PRAGMA foreign_keys = OFF;
     INSERT INTO titles (id, name, facet, created_at, root_folder_id, library_id)
     VALUES ('title-1', 'Emberfall', 'series', '2026-01-01T00:00:00Z', 'root-1', 'library-1');
     WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
     INSERT INTO media_files (id, title_id, file_path, size_bytes, quality_id, release_group,
                              created_at)
     SELECT 'file-' || i, 'title-1', '/media/Emberfall/' || i || '.mkv', i,
            CASE i % 3 WHEN 0 THEN NULL WHEN 1 THEN '1080p' ELSE 'SDTV' END,
            CASE i % 2 WHEN 0 THEN NULL ELSE 'Quill' END, '2026-01-01T00:00:00Z'
       FROM n;
     PRAGMA foreign_keys = ON;";

async fn memory_pool() -> sqlx::SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap()
}

async fn indexes_present(pool: &sqlx::SqlitePool) -> Vec<String> {
    let mut present = Vec::new();
    for name in ADDED {
        present.extend(
            sqlx::query_scalar::<_, String>(
                "SELECT name FROM sqlite_master WHERE type = 'index' AND name = ?",
            )
            .bind(name)
            .fetch_optional(pool)
            .await
            .unwrap(),
        );
    }
    present
}

async fn stored_files(pool: &sqlx::SqlitePool) -> Vec<(String, i64, Option<String>)> {
    sqlx::query_as("SELECT id, size_bytes, quality_id FROM media_files ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn media_file_page_upgrades_a_catalog_and_keeps_its_files() {
    assert_eq!(
        SQLITE
            .replace("COLLATE BINARY", "COLLATE \"C\"")
            .replace("ADD COLUMN ", "ADD COLUMN IF NOT EXISTS "),
        POSTGRES,
        "both engines make the same changes, differing only in collation spelling and in \
         how an existing column is tolerated"
    );
    let pool = memory_pool().await;
    super::replay_source_catalog_for_fresh_install(&pool, Some(397), true)
        .await
        .expect("pre-upgrade catalog should apply");
    assert!(indexes_present(&pool).await.is_empty());
    sqlx::raw_sql(SEED).execute(&pool).await.unwrap();
    let before = stored_files(&pool).await;
    assert_eq!(before.len(), 500);

    for _ in 0..2 {
        super::run_migrations(&pool, crate::MigrationMode::Apply)
            .await
            .expect("upgrade must apply over stored files, once");
        assert_eq!(indexes_present(&pool).await, ADDED);
        assert_eq!(stored_files(&pool).await, before);
        let recorded: i64 = sqlx::query_scalar("SELECT COUNT(audio_languages) FROM media_files")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(recorded, 0, "the startup migration records the languages");
    }
}

#[tokio::test]
async fn media_file_page_applies_to_a_fresh_catalog() {
    let pool = memory_pool().await;
    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("fresh migration catalog should apply");
    assert_eq!(indexes_present(&pool).await, ADDED);
}
