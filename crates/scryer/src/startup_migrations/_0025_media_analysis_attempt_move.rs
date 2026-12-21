//! Moves failed analysis attempts out of `media_files.analysis_attempt_json`
//! into `media_file_analysis_attempts`, compressed as new writes store them.
//!
//! It runs in the background after startup, one bounded batch at a time, as
//! the payload compression pass does: one read of candidate sizes, one read of
//! their documents, the compression off the async runtime, and one write
//! transaction that stores each attempt row and clears the old column. The
//! scan pages by primary key from a cursor. A row a normal write changed in
//! the meantime no longer holds the text the pass read, so neither statement
//! matches it and the newer value stays. Every batch commits on its own, so an
//! interrupted pass loses nothing and the next start continues it; readers
//! fall back to the old column for a row the pass has not reached. The runner
//! records completion once a whole pass has run.

use std::future::Future;
use std::ops::ControlFlow;

use scryer_infrastructure_sql::compressed_blob::{MEDIA_ANALYSIS_MAX_BYTES, compress_text};
use scryer_infrastructure_sql::runtime::{SqlArg, SqlExec, SqlRuntime, StoreDatastore};

pub(crate) const ID: &str = "0025_media_analysis_attempt_move";
pub(crate) const DESCRIPTION: &str =
    "move failed media analysis attempts into their own compressed table";

/// How much one batch may hold. A batch always takes at least one row, so a
/// document larger than the byte budget goes alone.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BatchLimits {
    pub(crate) rows: i64,
    pub(crate) bytes: i64,
}

pub(crate) const DEFAULT_LIMITS: BatchLimits = BatchLimits {
    rows: 64,
    bytes: 4 * 1024 * 1024,
};

/// Points inside a batch where a caller may observe or stop the pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Stage {
    /// The batch is read and compressed, and its write has not started.
    BeforeWrite,
    /// The batch's write has committed.
    AfterBatch,
}

const CANDIDATES_SQL: &str = "SELECT id, length(analysis_attempt_json) AS document_size
       FROM media_files
      WHERE id > {} AND analysis_attempt_json IS NOT NULL
      ORDER BY id LIMIT {}";

const DOCUMENTS_SQL: &str = "SELECT id, analysis_attempt_json
       FROM media_files
      WHERE id > {} AND id <= {} AND analysis_attempt_json IS NOT NULL
      ORDER BY id";

pub(crate) async fn migrate(datastore: &StoreDatastore) -> Result<(), String> {
    run(datastore, DEFAULT_LIMITS, |_| async {
        ControlFlow::Continue(())
    })
    .await
    .map(|_| ())
}

/// One pass over the media files. Returns `true` when the pass reached the
/// end, and `false` when `hook` stopped it early.
pub(crate) async fn run<H, F>(
    datastore: &StoreDatastore,
    limits: BatchLimits,
    mut hook: H,
) -> Result<bool, String>
where
    H: FnMut(Stage) -> F,
    F: Future<Output = ControlFlow<()>>,
{
    let mut cursor = String::new();
    let mut moved = 0_u64;
    loop {
        let candidates = SqlRuntime::fetch_all(
            datastore.read_exec(),
            CANDIDATES_SQL,
            &[
                SqlArg::Text(cursor.clone()),
                SqlArg::I64(limits.rows.max(1)),
            ],
        )
        .await
        .map_err(|error| error.to_string())?;
        let mut last = None;
        let mut batch_bytes = 0_i64;
        for row in &candidates {
            let size = row
                .i64("document_size")
                .map_err(|error| error.to_string())?;
            if last.is_some() && batch_bytes.saturating_add(size) > limits.bytes {
                break;
            }
            batch_bytes = batch_bytes.saturating_add(size);
            last = Some(row.text("id").map_err(|error| error.to_string())?);
        }
        let Some(last) = last else {
            break;
        };

        let rows = SqlRuntime::fetch_all(
            datastore.read_exec(),
            DOCUMENTS_SQL,
            &[SqlArg::Text(cursor.clone()), SqlArg::Text(last.clone())],
        )
        .await
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|row| Ok((row.text("id")?, row.text("analysis_attempt_json")?)))
        .collect::<scryer_application::AppResult<Vec<(String, String)>>>()
        .map_err(|error| error.to_string())?;
        cursor = last;

        let moves = tokio::task::spawn_blocking(move || compress_rows(rows))
            .await
            .map_err(|error| error.to_string())?;

        if hook(Stage::BeforeWrite).await.is_break() {
            return Ok(false);
        }
        if !moves.is_empty() {
            moved = moved.saturating_add(write_moves(datastore, moves).await?);
        }
        if hook(Stage::AfterBatch).await.is_break() {
            return Ok(false);
        }
        // Let the writers queued behind this batch go first.
        tokio::task::yield_now().await;
    }
    if moved > 0 {
        tracing::info!(
            migration_id = ID,
            moved,
            "moved failed media analysis attempts into their own table"
        );
    }
    Ok(true)
}

/// The rows to move: each id with the text it was read with and its
/// compressed form. A document larger than readers decode stays in the old
/// column, where readers still find it.
fn compress_rows(rows: Vec<(String, String)>) -> Vec<(String, String, Vec<u8>)> {
    rows.into_iter()
        .filter_map(|(id, document)| {
            if document.len() > MEDIA_ANALYSIS_MAX_BYTES {
                return None;
            }
            let compressed = compress_text(&document, MEDIA_ANALYSIS_MAX_BYTES).ok()?;
            Some((id, document, compressed))
        })
        .collect()
}

/// One transaction for the batch: store the attempt row and clear the old
/// column, each only while the row still holds the text the pass read.
/// Returns how many rows moved.
async fn write_moves(
    datastore: &StoreDatastore,
    moves: Vec<(String, String, Vec<u8>)>,
) -> Result<u64, String> {
    let mut matches = String::new();
    let mut match_args = Vec::with_capacity(moves.len() * 2);
    let mut insert = String::from(
        "INSERT INTO media_file_analysis_attempts (media_file_id, analysis)
         SELECT id, CASE id",
    );
    let mut insert_args = Vec::with_capacity(moves.len() * 4);
    for (index, (id, document, compressed)) in moves.into_iter().enumerate() {
        insert.push_str(" WHEN {} THEN {}");
        insert_args.push(SqlArg::Text(id.clone()));
        insert_args.push(SqlArg::OptBytes(Some(compressed)));
        if index > 0 {
            matches.push_str(" OR ");
        }
        matches.push_str("(id = {} AND analysis_attempt_json = {})");
        match_args.push(SqlArg::Text(id));
        match_args.push(SqlArg::Text(document));
    }
    insert.push_str(&format!(
        " END FROM media_files WHERE {matches}
         ON CONFLICT (media_file_id) DO NOTHING"
    ));
    insert_args.extend(match_args.iter().cloned());
    let clear = format!("UPDATE media_files SET analysis_attempt_json = NULL WHERE {matches}");
    SqlRuntime::run_in_transaction(datastore, "move_media_analysis_attempts", move |tx| {
        let (insert, insert_args, clear, match_args) = (
            insert.clone(),
            insert_args.clone(),
            clear.clone(),
            match_args.clone(),
        );
        Box::pin(async move {
            SqlRuntime::execute(SqlExec::Tx(tx), &insert, &insert_args).await?;
            SqlRuntime::execute(SqlExec::Tx(tx), &clear, &match_args).await
        })
    })
    .await
    .map_err(|error| error.to_string())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use scryer_infrastructure_datastore::{MigrationMode, SqliteServices};
    use scryer_infrastructure_sql::compressed_blob::{decompress_text, is_compressed_text};

    /// Five media files: four hold an attempt in the old column, one has
    /// none. Returns the expected `(id, document)` of every attempt.
    pub(crate) async fn seeded() -> (tempfile::TempDir, SqliteServices, Vec<(String, String)>) {
        let temp = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new_with_mode(
            temp.path().join("scryer.db").to_string_lossy().to_string(),
            MigrationMode::Apply,
        )
        .await
        .expect("sqlite services");
        let pool = services.pool().clone();
        let library_id =
            scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Series);
        let (root_folder_id,): (String,) =
            sqlx::query_as("SELECT id FROM library_roots WHERE library_id = ?1 LIMIT 1")
                .bind(&library_id)
                .fetch_one(&pool)
                .await
                .expect("default series root");
        sqlx::query(
            "INSERT INTO titles (id, name, name_normalized, library_id, root_folder_id, facet, created_at)
             VALUES ('attempt-title', 'Attempt Fixture', 'attempt fixture', ?1, ?2, 'series', '2026-01-01T00:00:00Z')",
        )
        .bind(&library_id)
        .bind(&root_folder_id)
        .execute(&pool)
        .await
        .expect("title fixture");

        let mut expected = Vec::new();
        for index in 0..5 {
            let id = format!("media-{index}");
            let document = (index != 2).then(|| {
                format!(
                    r#"{{"details":{{"report":{{"status":"malformed","warnings":[]}}}},"pad":"{}"}}"#,
                    "x".repeat(index * 100)
                )
            });
            sqlx::query(
                "INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, created_at,
                                          analysis_attempt_revision, analysis_attempted_at,
                                          analysis_attempt_status, analysis_attempt_json)
                 VALUES (?1, 'attempt-title', '/synthetic/' || ?1 || '.mkv', 100, 'complete',
                         '2026-01-01T00:00:00Z', 4, '2026-01-02T00:00:00Z', 'malformed', ?2)",
            )
            .bind(&id)
            .bind(&document)
            .execute(&pool)
            .await
            .expect("media file fixture");
            if let Some(document) = document {
                expected.push((id, document));
            }
        }
        (temp, services, expected)
    }

    /// Every attempt as readers see it, the moved row first and the old
    /// column as the fallback, and how many are still in the old column.
    pub(crate) async fn stored(services: &SqliteServices) -> (Vec<(String, String)>, usize) {
        let rows: Vec<(String, Option<Vec<u8>>, Option<String>)> = sqlx::query_as(
            "SELECT mf.id, mfat.analysis, mf.analysis_attempt_json
               FROM media_files mf
               LEFT JOIN media_file_analysis_attempts mfat ON mfat.media_file_id = mf.id
              ORDER BY mf.id",
        )
        .fetch_all(services.pool())
        .await
        .expect("read attempts");
        let mut left = 0;
        let mut documents = Vec::new();
        for (id, moved, old) in rows {
            assert!(moved.is_none() || old.is_none(), "{id} is in both places");
            if let Some(moved) = moved {
                assert!(is_compressed_text(&moved), "{id} is stored as a frame");
                documents.push((
                    id,
                    decompress_text(&moved, MEDIA_ANALYSIS_MAX_BYTES).unwrap(),
                ));
            } else if let Some(old) = old {
                left += 1;
                documents.push((id, old));
            }
        }
        (documents, left)
    }

    fn continue_always(_: Stage) -> std::future::Ready<ControlFlow<()>> {
        std::future::ready(ControlFlow::Continue(()))
    }

    #[tokio::test]
    async fn a_pass_moves_every_attempt_and_keeps_every_document() {
        let (_temp, services, expected) = seeded().await;
        assert_eq!(stored(&services).await, (expected.clone(), 4));
        let finished = run(
            &services.datastore(),
            BatchLimits {
                rows: 2,
                bytes: 150,
            },
            continue_always,
        )
        .await
        .expect("pass");
        assert!(finished);
        assert_eq!(stored(&services).await, (expected, 0));
        let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_file_analysis_attempts")
            .fetch_one(services.pool())
            .await
            .unwrap();
        assert_eq!(rows, 4, "the file without an attempt gets no row");
        // The attempt's other columns stay on the media file row.
        let statuses: Vec<(String, i64)> = sqlx::query_as(
            "SELECT analysis_attempt_status, analysis_attempt_revision FROM media_files ORDER BY id",
        )
        .fetch_all(services.pool())
        .await
        .unwrap();
        assert_eq!(statuses, vec![("malformed".to_string(), 4); 5]);
    }

    #[tokio::test]
    async fn an_interrupted_pass_keeps_its_batches_and_the_next_pass_finishes() {
        let (_temp, services, expected) = seeded().await;
        let mut batches = 0;
        let finished = run(
            &services.datastore(),
            BatchLimits { rows: 1, bytes: 1 },
            |stage| {
                if stage == Stage::AfterBatch {
                    batches += 1;
                }
                std::future::ready(if batches == 2 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                })
            },
        )
        .await
        .expect("interrupted pass");
        assert!(!finished);
        assert_eq!(
            stored(&services).await,
            (expected.clone(), 2),
            "two one-row batches committed"
        );

        // Killed between a batch's read and its write: nothing of it lands.
        let finished = run(&services.datastore(), DEFAULT_LIMITS, |stage| {
            std::future::ready(if stage == Stage::BeforeWrite {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            })
        })
        .await
        .expect("killed pass");
        assert!(!finished);
        assert_eq!(stored(&services).await, (expected.clone(), 2));

        let finished = run(&services.datastore(), DEFAULT_LIMITS, continue_always)
            .await
            .expect("resumed pass");
        assert!(finished);
        assert_eq!(stored(&services).await, (expected, 0));
    }

    #[tokio::test]
    async fn an_attempt_written_during_a_batch_keeps_the_newer_value() {
        let (_temp, services, expected) = seeded().await;
        let pool = services.pool().clone();
        let newer = r#"{"details":{"report":{"status":"encrypted"}}}"#;
        let mut rewritten = false;
        let finished = run(&services.datastore(), DEFAULT_LIMITS, |stage| {
            let pool = pool.clone();
            let first = stage == Stage::BeforeWrite && !rewritten;
            if first {
                rewritten = true;
            }
            async move {
                if first {
                    // A new attempt lands between the batch's read and its
                    // write, as the attempt writer stores it.
                    sqlx::query("UPDATE media_files SET analysis_attempt_json = NULL WHERE id = 'media-0'")
                        .execute(&pool)
                        .await
                        .expect("concurrent write");
                    sqlx::query(
                        "INSERT INTO media_file_analysis_attempts (media_file_id, analysis) VALUES ('media-0', ?1)",
                    )
                    .bind(compress_text(newer, MEDIA_ANALYSIS_MAX_BYTES).unwrap())
                    .execute(&pool)
                    .await
                    .expect("concurrent attempt row");
                }
                ControlFlow::Continue(())
            }
        })
        .await
        .expect("pass");
        assert!(finished);
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(id, document)| {
                if id == "media-0" {
                    (id, newer.to_string())
                } else {
                    (id, document)
                }
            })
            .collect();
        assert_eq!(stored(&services).await, (expected, 0));
    }

    #[test]
    fn documents_over_the_bound_stay_in_the_old_column() {
        let big = "x".repeat(MEDIA_ANALYSIS_MAX_BYTES + 1);
        let moves = compress_rows(vec![
            ("big".to_string(), big),
            ("small".to_string(), "{}".to_string()),
        ]);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].0, "small");
        assert!(is_compressed_text(&moves[0].2));
    }
}
