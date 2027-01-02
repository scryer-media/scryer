use super::*;

use async_trait::async_trait;
use scryer_application::{
    AppError, AppResult, ExternalImportMonitorSnapshotChunk,
    ExternalImportMonitorSnapshotEntryKind, ExternalImportMonitorSnapshotRepository,
};
use scryer_domain::MediaFacet;

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, StoreDatastore};

#[derive(Clone)]
pub struct ExternalImportMonitorStore {
    datastore: StoreDatastore,
}

impl ExternalImportMonitorStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl ExternalImportMonitorSnapshotRepository for ExternalImportMonitorStore {
    async fn claim_external_import_monitor_snapshot(
        &self,
        session_id: &str,
        consumed_session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<u64> {
        execute_write(
            &self.datastore,
            "claim_external_import_monitor_snapshot",
            "UPDATE external_import_monitor_snapshot_chunks SET session_id = {}
             WHERE session_id = {} AND facet = {}"
                .to_string(),
            vec![
                SqlArg::Text(consumed_session_id.to_string()),
                SqlArg::Text(session_id.to_string()),
                SqlArg::Text(facet.as_str().to_string()),
            ],
        )
        .await
        .map_err(map_snapshot_chunk_error)
    }

    async fn append_external_import_monitor_snapshot_chunk(
        &self,
        chunk: &ExternalImportMonitorSnapshotChunk,
    ) -> AppResult<()> {
        self.append_external_import_monitor_snapshot_chunks(std::slice::from_ref(chunk))
            .await
    }

    async fn append_external_import_monitor_snapshot_chunks(
        &self,
        chunks: &[ExternalImportMonitorSnapshotChunk],
    ) -> AppResult<()> {
        if chunks.is_empty() {
            return Ok(());
        }
        let chunks = std::sync::Arc::from(chunks);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "append_external_import_monitor_snapshot_chunks",
            move |tx| {
                let chunks = std::sync::Arc::<[ExternalImportMonitorSnapshotChunk]>::clone(&chunks);
                Box::pin(async move {
                    for batch in chunks.chunks(128) {
                        let values = vec!["({}, {}, {}, {}, {}, {})"; batch.len()].join(", ");
                        let args = batch.iter().flat_map(|chunk| [
                            SqlArg::Text(chunk.session_id.clone()),
                            SqlArg::Text(chunk.facet.as_str().to_string()),
                            SqlArg::Text(chunk.entry_kind.as_str().to_string()),
                            SqlArg::I32(chunk.chunk_index),
                            SqlArg::Text(chunk.payload_ndjson.clone()),
                            SqlArg::Timestamp(parse_datetime_or_now(Some(&chunk.created_at))),
                        ]).collect::<Vec<_>>();
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!(
                                "INSERT INTO external_import_monitor_snapshot_chunks
                                 (session_id, facet, entry_kind, chunk_index, payload_ndjson, created_at)
                                 VALUES {values}
                                 ON CONFLICT(session_id, facet, entry_kind, chunk_index) DO UPDATE SET
                                     payload_ndjson = excluded.payload_ndjson,
                                     created_at = excluded.created_at"
                            ),
                            &args,
                        ).await.map_err(map_snapshot_chunk_error)?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_external_import_monitor_snapshot_chunk_batch(
        &self,
        session_id: &str,
        facet: MediaFacet,
        entry_kind: ExternalImportMonitorSnapshotEntryKind,
        after_chunk_index: Option<i32>,
        limit: i32,
    ) -> AppResult<Vec<ExternalImportMonitorSnapshotChunk>> {
        fetch_snapshot_chunks(
            self.datastore.read_exec(),
            "SELECT session_id, facet, entry_kind, chunk_index, payload_ndjson, created_at
             FROM external_import_monitor_snapshot_chunks
             WHERE session_id = {} AND facet = {} AND entry_kind = {} AND ({} IS NULL OR chunk_index > {})
             ORDER BY chunk_index ASC
             LIMIT {}",
            &[
                SqlArg::Text(session_id.to_string()),
                SqlArg::Text(facet.as_str().to_string()),
                SqlArg::Text(entry_kind.as_str().to_string()),
                SqlArg::OptI32(after_chunk_index),
                SqlArg::OptI32(after_chunk_index),
                SqlArg::I32(limit),
            ],
        )
        .await
    }

    async fn list_external_import_monitor_snapshot_chunks_by_index(
        &self,
        session_id: &str,
        facet: MediaFacet,
        entry_kind: ExternalImportMonitorSnapshotEntryKind,
        indices: &[i32],
    ) -> AppResult<Vec<ExternalImportMonitorSnapshotChunk>> {
        if indices.is_empty() {
            return Ok(Vec::new());
        }
        let mut args = vec![
            SqlArg::Text(session_id.to_string()),
            SqlArg::Text(facet.as_str().to_string()),
            SqlArg::Text(entry_kind.as_str().to_string()),
        ];
        args.extend(indices.iter().copied().map(SqlArg::I32));
        let placeholders = vec!["{}"; indices.len()].join(", ");
        fetch_snapshot_chunks(
            self.datastore.read_exec(),
            &format!(
                "SELECT session_id, facet, entry_kind, chunk_index, payload_ndjson, created_at
                 FROM external_import_monitor_snapshot_chunks
                 WHERE session_id = {{}} AND facet = {{}} AND entry_kind = {{}}
                 AND chunk_index IN ({placeholders})"
            ),
            &args,
        )
        .await
    }

    async fn delete_external_import_monitor_snapshot_chunks(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "delete_external_import_monitor_snapshot_chunks",
            "DELETE FROM external_import_monitor_snapshot_chunks WHERE session_id = {} AND facet = {}"
                .to_string(),
            vec![
                SqlArg::Text(session_id.to_string()),
                SqlArg::Text(facet.as_str().to_string()),
            ],
        )
        .await
        .map_err(map_snapshot_chunk_error)?;
        Ok(())
    }

    async fn delete_external_import_monitor_snapshot_chunks_for_session_prefix(
        &self,
        session_prefix: &str,
        facet: MediaFacet,
    ) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "delete_external_import_monitor_snapshot_chunks_for_session_prefix",
            "DELETE FROM external_import_monitor_snapshot_chunks
              WHERE session_id LIKE {} AND facet = {}"
                .to_string(),
            vec![
                SqlArg::Text(format!("{session_prefix}%")),
                SqlArg::Text(facet.as_str().to_string()),
            ],
        )
        .await
        .map_err(map_snapshot_chunk_error)?;
        Ok(())
    }

    async fn earliest_external_import_monitor_snapshot_chunk_time(
        &self,
        session_id: &str,
        facet: MediaFacet,
    ) -> AppResult<Option<chrono::DateTime<chrono::Utc>>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT MIN(created_at) AS staged_at
             FROM external_import_monitor_snapshot_chunks
             WHERE session_id = {} AND facet = {}",
            &[
                SqlArg::Text(session_id.to_string()),
                SqlArg::Text(facet.as_str().to_string()),
            ],
        )
        .await
        .map_err(map_snapshot_chunk_error)?
        .map_or(Ok(None), |row| row.opt_timestamp_or_none("staged_at"))
    }

    async fn has_external_import_monitor_snapshot_session_prefix(
        &self,
        session_prefix: &str,
    ) -> AppResult<bool> {
        Ok(SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT session_id FROM external_import_monitor_snapshot_chunks
             WHERE session_id LIKE {} LIMIT 1",
            &[SqlArg::Text(format!("{session_prefix}%"))],
        )
        .await
        .map_err(map_snapshot_chunk_error)?
        .is_some())
    }

    async fn delete_external_import_monitor_snapshot_chunks_without_title(
        &self,
        title_session_prefix: &str,
    ) -> AppResult<()> {
        let title_id_start = i32::try_from(title_session_prefix.len().saturating_add(1))
            .map_err(|_| AppError::Repository("title session prefix is too long".into()))?;
        execute_write(
            &self.datastore,
            "delete_external_import_monitor_snapshot_chunks_without_title",
            "DELETE FROM external_import_monitor_snapshot_chunks
              WHERE session_id LIKE {}
                AND NOT EXISTS (
                    SELECT 1 FROM titles
                     WHERE titles.id = substr(
                         external_import_monitor_snapshot_chunks.session_id, {}))"
                .to_string(),
            vec![
                SqlArg::Text(format!("{title_session_prefix}%")),
                SqlArg::I32(title_id_start),
            ],
        )
        .await
        .map_err(map_snapshot_chunk_error)?;
        Ok(())
    }

    async fn delete_external_import_monitor_snapshot_chunks_except_session_prefix(
        &self,
        preserved_session_prefix: &str,
    ) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "delete_external_import_monitor_snapshot_chunks_except_session_prefix",
            "DELETE FROM external_import_monitor_snapshot_chunks WHERE session_id NOT LIKE {}"
                .to_string(),
            vec![SqlArg::Text(format!("{preserved_session_prefix}%"))],
        )
        .await
        .map_err(map_snapshot_chunk_error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;
    use std::sync::Arc;

    async fn assert_snapshot_claim_behavior(store: ExternalImportMonitorStore) {
        let movie = MediaFacet::Movie;
        let series = MediaFacet::Series;
        let chunk = |session: &str, facet: MediaFacet, index| ExternalImportMonitorSnapshotChunk {
            session_id: session.into(),
            entry_kind: if facet == MediaFacet::Movie {
                ExternalImportMonitorSnapshotEntryKind::Movie
            } else {
                ExternalImportMonitorSnapshotEntryKind::Series
            },
            facet,
            chunk_index: index,
            payload_ndjson: "{}".into(),
            created_at: "2026-09-25T12:00:00Z".into(),
        };
        for item in [
            chunk("pending-a", movie.clone(), 0),
            chunk("pending-a", movie.clone(), 1),
            chunk("pending-b", movie.clone(), 0),
            chunk("pending-a", series.clone(), 0),
        ] {
            store
                .append_external_import_monitor_snapshot_chunk(&item)
                .await
                .unwrap();
        }
        // A collision on a later chunk must roll back the entire claim.
        store
            .append_external_import_monitor_snapshot_chunk(&chunk("collision", movie.clone(), 1))
            .await
            .unwrap();
        assert!(
            store
                .claim_external_import_monitor_snapshot("pending-a", "collision", movie.clone())
                .await
                .is_err()
        );
        let remaining = store
            .list_external_import_monitor_snapshot_chunk_batch(
                "pending-a",
                movie.clone(),
                ExternalImportMonitorSnapshotEntryKind::Movie,
                None,
                10,
            )
            .await
            .unwrap();
        assert_eq!(remaining.len(), 2);
        let (a, b) = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            tokio::join!(
                store.claim_external_import_monitor_snapshot(
                    "pending-a",
                    "consumed-a",
                    movie.clone()
                ),
                store.claim_external_import_monitor_snapshot(
                    "pending-a",
                    "consumed-b",
                    movie.clone()
                ),
            )
        })
        .await
        .expect("concurrent claims must complete");
        let (a, b) = (a.unwrap(), b.unwrap());
        assert_matches!((a, b), (2, 0) | (0, 2));
        let winner = if a == 2 { "consumed-a" } else { "consumed-b" };
        assert_eq!(
            store
                .claim_external_import_monitor_snapshot(
                    "pending-a",
                    "another-attempt",
                    movie.clone()
                )
                .await
                .unwrap(),
            0
        );
        store
            .delete_external_import_monitor_snapshot_chunks(winner, movie.clone())
            .await
            .unwrap();
        assert_eq!(
            store
                .list_external_import_monitor_snapshot_chunk_batch(
                    "pending-b",
                    movie.clone(),
                    ExternalImportMonitorSnapshotEntryKind::Movie,
                    None,
                    10
                )
                .await
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            store
                .list_external_import_monitor_snapshot_chunk_batch(
                    "pending-a",
                    series,
                    ExternalImportMonitorSnapshotEntryKind::Series,
                    None,
                    10
                )
                .await
                .unwrap()
                .len(),
            1
        );
        store
            .append_external_import_monitor_snapshot_chunk(&chunk("pending-a", movie.clone(), 0))
            .await
            .unwrap();
        let staged_at = |session: &'static str| {
            store.earliest_external_import_monitor_snapshot_chunk_time(session, movie.clone())
        };
        let mut later = chunk("staged", movie.clone(), 0);
        later.created_at = "2026-09-25T12:00:00.25Z".into();
        for item in [later, chunk("staged", movie.clone(), 1)] {
            store
                .append_external_import_monitor_snapshot_chunk(&item)
                .await
                .unwrap();
        }
        assert_eq!(
            staged_at("staged").await.unwrap(),
            Some("2026-09-25T12:00:00Z".parse().unwrap())
        );
        assert_eq!(staged_at("absent").await.unwrap(), None);
        assert_eq!(
            store
                .claim_external_import_monitor_snapshot("pending-a", "fresh-attempt", movie)
                .await
                .unwrap(),
            1
        );
        assert!(
            !store
                .has_external_import_monitor_snapshot_session_prefix("waiting:")
                .await
                .unwrap()
        );
        for title in ["kept-title", "deleted-title"] {
            store
                .append_external_import_monitor_snapshot_chunk(&chunk(
                    &format!("waiting:{title}"),
                    MediaFacet::Series,
                    0,
                ))
                .await
                .unwrap();
        }
        assert!(
            store
                .has_external_import_monitor_snapshot_session_prefix("waiting:")
                .await
                .unwrap()
        );
        store
            .delete_external_import_monitor_snapshot_chunks_without_title("waiting:")
            .await
            .unwrap();
        for (session, rows) in [
            ("waiting:kept-title", 1),
            ("waiting:deleted-title", 0),
            ("fresh-attempt", 0),
            ("pending-a", 1),
        ] {
            assert_eq!(
                store
                    .list_external_import_monitor_snapshot_chunk_batch(
                        session,
                        MediaFacet::Series,
                        ExternalImportMonitorSnapshotEntryKind::Series,
                        None,
                        10
                    )
                    .await
                    .unwrap()
                    .len(),
                rows,
                "{session}"
            );
        }
    }

    const TITLES: &str = "CREATE TEMP TABLE titles (id TEXT PRIMARY KEY);
        INSERT INTO titles VALUES ('kept-title')";

    #[tokio::test]
    async fn sqlite_external_import_monitor_snapshot_claim_is_atomic_and_scoped() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query(
            "CREATE TABLE external_import_monitor_snapshot_chunks (
            session_id TEXT NOT NULL, facet TEXT NOT NULL, entry_kind TEXT NOT NULL,
            chunk_index INTEGER NOT NULL, payload_ndjson TEXT NOT NULL, created_at TEXT NOT NULL,
            PRIMARY KEY (session_id, facet, entry_kind, chunk_index))",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::raw_sql(TITLES).execute(&pool).await.unwrap();
        assert_snapshot_claim_behavior(ExternalImportMonitorStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(tokio::sync::Mutex::new(())),
        }))
        .await;
    }

    #[tokio::test]
    async fn postgres_external_import_monitor_snapshot_claim_is_atomic_and_scoped() {
        let Ok(url) = std::env::var("SCRYER_TEST_POSTGRES_URL") else {
            eprintln!("skipped: SCRYER_TEST_POSTGRES_URL must name an isolated test database");
            return;
        };
        // One connection owns a temporary table; no persistent schema or user data is touched.
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .unwrap();
        sqlx::query("CREATE TEMP TABLE external_import_monitor_snapshot_chunks (
            session_id TEXT NOT NULL, facet TEXT NOT NULL, entry_kind TEXT NOT NULL,
            chunk_index INTEGER NOT NULL, payload_ndjson TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL,
            PRIMARY KEY (session_id, facet, entry_kind, chunk_index))")
            .execute(&pool).await.unwrap();
        sqlx::raw_sql(TITLES).execute(&pool).await.unwrap();
        assert_snapshot_claim_behavior(ExternalImportMonitorStore::new(StoreDatastore::Postgres {
            pool: pool.clone(),
        }))
        .await;
        pool.close().await;
    }
}
