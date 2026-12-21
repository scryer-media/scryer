use scryer_infrastructure_sql::runtime::StoreDatastore;

use super::_0021_title_content_ratings_refresh::queue_hydrated_titles_once;

pub(crate) const ID: &str = "0024_title_artwork_catalog_refresh";
pub(crate) const DESCRIPTION: &str =
    "queue metadata refresh so hydrated titles store the artworks the gateway lists";

/// Queues every hydrated title that has no stored artworks, so its artwork
/// picker fills and its poster and background follow the gateway's ranking
/// without waiting for the title's next scheduled refresh. Runs once: a title
/// the gateway lists no artwork for keeps no rows and is not queued again.
/// The hydration worker makes the requests and paces them.
pub(crate) async fn migrate(datastore: &StoreDatastore) -> Result<(), String> {
    queue_hydrated_titles_once(
        datastore,
        ID,
        DESCRIPTION,
        "AND NOT EXISTS (SELECT 1 FROM title_artworks a WHERE a.title_id = titles.id)",
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[tokio::test]
    async fn queues_hydrated_titles_without_artworks_once() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::raw_sql(
            "CREATE TABLE application_migrations (
            migration_id TEXT PRIMARY KEY, description TEXT, applied_at TEXT, execution_time_ms INTEGER);
            CREATE TABLE titles (id TEXT PRIMARY KEY, metadata_fetched_at TEXT,
            metadata_hydration_next_attempt_at TEXT);
            CREATE TABLE title_artworks (id TEXT PRIMARY KEY, title_id TEXT NOT NULL,
            kind TEXT NOT NULL, rank INTEGER NOT NULL);
            CREATE INDEX idx_title_artworks_title_kind_rank ON title_artworks(title_id, kind, rank);
            INSERT INTO titles VALUES
             ('no-artworks', '2026-01-01', NULL),
             ('has-artworks', '2026-01-01', NULL),
             ('never-hydrated', NULL, NULL),
             ('retrying', '2026-01-01', '2099-01-01');
            INSERT INTO title_artworks VALUES ('artwork-1', 'has-artworks', 'poster', 0);",
        )
        .execute(&pool)
        .await
        .unwrap();
        let datastore = StoreDatastore::sqlite(pool.clone(), Arc::new(tokio::sync::Mutex::new(())));
        let queued = || async {
            sqlx::query_scalar::<_, String>(
                "SELECT id FROM titles WHERE metadata_hydration_next_attempt_at IS NOT NULL
                  ORDER BY id",
            )
            .fetch_all(&pool)
            .await
            .unwrap()
        };

        migrate(&datastore).await.unwrap();
        assert_eq!(queued().await, vec!["no-artworks", "retrying"]);
        let retry: String = sqlx::query_scalar(
            "SELECT metadata_hydration_next_attempt_at FROM titles WHERE id = 'retrying'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(retry, "2099-01-01", "a retry keeps its deadline");

        sqlx::query("UPDATE titles SET metadata_hydration_next_attempt_at = NULL")
            .execute(&pool)
            .await
            .unwrap();
        migrate(&datastore).await.unwrap();
        assert!(queued().await.is_empty(), "the pass runs once");
    }
}
