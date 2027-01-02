//! The previews of optical imports that wait, run or failed. The table is
//! small by its bounds: at most `MAX_OPEN_PREVIEWS` open and
//! [`MAX_FAILED_PREVIEWS`] failed, and an import's rows go with its folder.
use scryer_application::optical::previews::{
    MAX_FAILED_PREVIEWS, MAX_RECORDED_PREVIEWS, OpticalPreviewChange, OpticalPreviewRecord,
};
use scryer_application::optical::refusal::StoredPreviewReason;
use scryer_application::optical::{OpticalPreviewRequest, OpticalPreviewState};
use scryer_application::{AppError, AppResult};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

const COLUMNS: &str = "job_id, optical_import_id, number, request_json, state, worker_id,
    reason, expected, deadline_at, created_at";

const INSERT: &str = "INSERT INTO optical_previews
    (job_id, optical_import_id, number, request_json, state, worker_id, reason, expected,
     deadline_at, created_at, updated_at)
    VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})";

const CHANGE: &str = "UPDATE optical_previews
    SET state = {}, worker_id = {}, reason = {}, updated_at = {}
    WHERE job_id = {} AND state IN ('waiting', 'running')";

/// Keeps the failures that ended last.
const TRIM: &str = "DELETE FROM optical_previews
    WHERE state = 'failed' AND job_id NOT IN (
        SELECT job_id FROM optical_previews WHERE state = 'failed'
        ORDER BY updated_at DESC, job_id DESC LIMIT {})";

fn invalid(field: &str) -> AppError {
    AppError::Repository(format!("invalid optical preview {field}"))
}

fn decode(row: &SqlRow) -> AppResult<OpticalPreviewRecord> {
    let request: OpticalPreviewRequest =
        scryer_codec::json::from_str(&row.text("request_json")?).map_err(|_| invalid("request"))?;
    Ok(OpticalPreviewRecord {
        job_id: row.text("job_id")?,
        optical_import_id: row.text("optical_import_id")?,
        number: u32::try_from(row.i64("number")?).map_err(|_| invalid("number"))?,
        request,
        state: OpticalPreviewState::parse(&row.text("state")?).ok_or_else(|| invalid("state"))?,
        worker_id: row.opt_text("worker_id")?,
        reason: row
            .opt_text("reason")?
            .map(|code| StoredPreviewReason::parse(&code)),
        expected: u32::try_from(row.i64("expected")?).map_err(|_| invalid("expected"))?,
        deadline_at: row.timestamp("deadline_at")?,
        created_at: row.timestamp("created_at")?,
    })
}

fn limit(bound: usize) -> SqlArg {
    SqlArg::I64(i64::try_from(bound).unwrap_or(i64::MAX))
}

pub(super) async fn insert(db: &StoreDatastore, preview: &OpticalPreviewRecord) -> AppResult<()> {
    let request =
        scryer_codec::json::to_string(&preview.request).map_err(|_| invalid("request"))?;
    SqlRuntime::execute_write(
        db,
        "insert_optical_preview",
        INSERT,
        vec![
            SqlArg::Text(preview.job_id.clone()),
            SqlArg::Text(preview.optical_import_id.clone()),
            SqlArg::I64(i64::from(preview.number)),
            SqlArg::Text(request),
            SqlArg::Text(preview.state.as_str().into()),
            SqlArg::OptText(preview.worker_id.clone()),
            SqlArg::OptText(
                preview
                    .reason
                    .as_ref()
                    .map(|reason| reason.code().to_owned()),
            ),
            SqlArg::I64(i64::from(preview.expected)),
            SqlArg::Timestamp(preview.deadline_at),
            SqlArg::Timestamp(preview.created_at),
            SqlArg::Timestamp(preview.created_at),
        ],
    )
    .await
    .map(|_| ())
}

/// The changes of one dispatch, in one transaction: each preview's own
/// update, then one trim when any failed. Bounded by the previews Scryer
/// holds open.
pub(super) async fn change(
    db: &StoreDatastore,
    changes: &[OpticalPreviewChange],
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<usize> {
    if changes.is_empty() {
        return Ok(0);
    }
    let rows: Vec<(bool, Vec<SqlArg>)> = changes
        .iter()
        .map(|change| {
            (
                change.state == OpticalPreviewState::Failed,
                vec![
                    SqlArg::Text(change.state.as_str().into()),
                    SqlArg::OptText(change.worker_id.clone()),
                    SqlArg::OptText(
                        change
                            .reason
                            .as_ref()
                            .map(|reason| reason.code().to_owned()),
                    ),
                    SqlArg::Timestamp(at),
                    SqlArg::Text(change.job_id.clone()),
                ],
            )
        })
        .collect();
    SqlRuntime::run_in_transaction(db, "change_optical_previews", move |tx| {
        let rows = rows.clone();
        Box::pin(async move {
            let (mut changed, mut failed) = (0_usize, false);
            for (fails, args) in &rows {
                if SqlRuntime::execute(SqlExec::Tx(&mut *tx), CHANGE, args).await? == 1 {
                    changed += 1;
                    failed |= *fails;
                }
            }
            if failed {
                SqlRuntime::execute(SqlExec::Tx(tx), TRIM, &[limit(MAX_FAILED_PREVIEWS)]).await?;
            }
            Ok(changed)
        })
    })
    .await
}

pub(super) async fn delete(db: &StoreDatastore, job_id: &str) -> AppResult<()> {
    SqlRuntime::execute_write(
        db,
        "delete_optical_preview",
        "DELETE FROM optical_previews WHERE job_id = {}",
        vec![SqlArg::Text(job_id.to_owned())],
    )
    .await
    .map(|_| ())
}

pub(super) async fn delete_of(db: &StoreDatastore, import_id: &str) -> AppResult<()> {
    // Reads first, through the import index, so an import without previews
    // writes nothing.
    let any = SqlRuntime::fetch_optional(
        db.read_exec(),
        "SELECT job_id FROM optical_previews WHERE optical_import_id = {} LIMIT 1",
        &[SqlArg::Text(import_id.to_owned())],
    )
    .await?;
    if any.is_none() {
        return Ok(());
    }
    SqlRuntime::execute_write(
        db,
        "delete_optical_previews_of",
        "DELETE FROM optical_previews WHERE optical_import_id = {}",
        vec![SqlArg::Text(import_id.to_owned())],
    )
    .await
    .map(|_| ())
}

pub(super) async fn end_open(
    db: &StoreDatastore,
    code: &str,
    at: chrono::DateTime<chrono::Utc>,
) -> AppResult<Vec<OpticalPreviewRecord>> {
    let open = SqlRuntime::fetch_all(
        db.read_exec(),
        &format!(
            "SELECT {COLUMNS} FROM optical_previews WHERE state IN ('waiting', 'running')
             ORDER BY created_at, job_id LIMIT {{}}"
        ),
        &[limit(MAX_RECORDED_PREVIEWS)],
    )
    .await?
    .iter()
    .map(decode)
    .collect::<AppResult<Vec<_>>>()?;
    if open.is_empty() {
        return Ok(open);
    }
    let code = code.to_owned();
    SqlRuntime::run_in_transaction(db, "end_open_optical_previews", move |tx| {
        let code = code.clone();
        Box::pin(async move {
            SqlRuntime::execute(
                SqlExec::Tx(&mut *tx),
                "UPDATE optical_previews SET state = 'failed', reason = {}, updated_at = {}
                 WHERE state IN ('waiting', 'running')",
                &[SqlArg::Text(code), SqlArg::Timestamp(at)],
            )
            .await?;
            SqlRuntime::execute(SqlExec::Tx(tx), TRIM, &[limit(MAX_FAILED_PREVIEWS)]).await?;
            Ok(())
        })
    })
    .await?;
    Ok(open)
}

pub(super) async fn list(db: &StoreDatastore) -> AppResult<Vec<OpticalPreviewRecord>> {
    SqlRuntime::fetch_all(
        db.read_exec(),
        &format!("SELECT {COLUMNS} FROM optical_previews ORDER BY created_at, job_id LIMIT {{}}"),
        &[limit(MAX_RECORDED_PREVIEWS)],
    )
    .await?
    .iter()
    .map(decode)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::stores::ImportStore;
    use scryer_application::ImportRepository;
    use scryer_application::optical::refusal::OpticalReason;
    use sqlx::sqlite::SqlitePoolOptions;

    const SQLITE: &str =
        include_str!("../../../../scryer/src/db/migrations/0429_optical_previews.sql");
    const POSTGRES: &str =
        include_str!("../../../../scryer/src/db/postgres/migrations/0429_optical_previews.sql");

    #[test]
    fn the_preview_schema_is_the_same_on_both_engines() {
        let translated = POSTGRES
            .replace("timestamp with time zone", "TEXT")
            .replace(" integer", " INTEGER")
            .replace(" text", " TEXT");
        assert_eq!(translated, SQLITE);
    }

    fn record(job: &str, import: &str, at: chrono::DateTime<chrono::Utc>) -> OpticalPreviewRecord {
        OpticalPreviewRecord {
            job_id: job.into(),
            optical_import_id: import.into(),
            number: 3,
            request: OpticalPreviewRequest::Clip {
                title_id: "00001".into(),
                start_ms: 1_000,
            },
            state: OpticalPreviewState::Waiting,
            worker_id: None,
            reason: None,
            expected: 1,
            deadline_at: at + chrono::Duration::minutes(15),
            created_at: at,
        }
    }

    #[tokio::test]
    async fn previews_are_kept_moved_ended_and_forgotten_with_their_import() {
        tokio::time::timeout(std::time::Duration::from_secs(60), async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            sqlx::query("PRAGMA foreign_keys = ON")
                .execute(&pool)
                .await
                .unwrap();
            sqlx::query("CREATE TABLE optical_imports (id TEXT PRIMARY KEY NOT NULL)")
                .execute(&pool)
                .await
                .unwrap();
            for id in ["disc", "other"] {
                sqlx::query("INSERT INTO optical_imports (id) VALUES (?)")
                    .bind(id)
                    .execute(&pool)
                    .await
                    .unwrap();
            }
            sqlx::raw_sql(SQLITE).execute(&pool).await.unwrap();
            let store = ImportStore::new(StoreDatastore::sqlite(pool.clone(), Default::default()));
            let now = chrono::DateTime::from_timestamp(1_750_000_000, 0).unwrap();

            let first = record("first", "disc", now);
            let second = record("second", "disc", now + chrono::Duration::seconds(1));
            let beside = record("beside", "other", now + chrono::Duration::seconds(2));
            for preview in [&first, &second, &beside] {
                store.insert_optical_preview(preview).await.unwrap();
            }
            assert_eq!(
                store.optical_previews().await.unwrap(),
                [first.clone(), second.clone(), beside.clone()]
            );

            let change = |job: &str, state, worker: Option<&str>, reason: Option<OpticalReason>| {
                OpticalPreviewChange {
                    job_id: job.into(),
                    state,
                    worker_id: worker.map(str::to_owned),
                    reason: reason.map(Into::into),
                }
            };
            let failed = |job: &str| {
                change(
                    job,
                    OpticalPreviewState::Failed,
                    None,
                    Some(OpticalReason::PreviewUnavailable),
                )
            };
            // One dispatch's changes are stored together.
            assert_eq!(
                store
                    .change_optical_previews(
                        &[
                            change("first", OpticalPreviewState::Running, Some("w"), None),
                            failed("second"),
                        ],
                        now
                    )
                    .await
                    .unwrap(),
                2
            );
            assert_eq!(store.change_optical_previews(&[], now).await.unwrap(), 0);
            // A failed preview does not change again; the others of the
            // same write still do.
            assert_eq!(
                store
                    .change_optical_previews(
                        &[
                            change("second", OpticalPreviewState::Running, Some("w"), None),
                            change("first", OpticalPreviewState::Running, Some("w"), None),
                        ],
                        now
                    )
                    .await
                    .unwrap(),
                1
            );

            // At start-up the open ones end, and are returned as they were.
            let ended = store
                .end_open_optical_previews(OpticalReason::WorkerDisconnected, now)
                .await
                .unwrap();
            assert_eq!(
                ended
                    .iter()
                    .map(|preview| (preview.job_id.as_str(), preview.state))
                    .collect::<Vec<_>>(),
                [
                    ("first", OpticalPreviewState::Running),
                    ("beside", OpticalPreviewState::Waiting)
                ]
            );
            assert_eq!(ended[0].worker_id.as_deref(), Some("w"));
            assert!(
                store
                    .end_open_optical_previews(OpticalReason::WorkerDisconnected, now)
                    .await
                    .unwrap()
                    .is_empty()
            );
            let all = store.optical_previews().await.unwrap();
            assert!(
                all.iter()
                    .all(|preview| preview.state == OpticalPreviewState::Failed)
            );
            assert_eq!(
                all[1].reason.as_ref().map(StoredPreviewReason::code),
                Some("OPTICAL_PREVIEW_UNAVAILABLE")
            );

            store.delete_optical_previews_of("disc").await.unwrap();
            store.delete_optical_previews_of("none").await.unwrap();
            let left = store.optical_previews().await.unwrap();
            assert_eq!(left.len(), 1);
            assert_eq!(left[0].job_id, "beside");
            store.delete_optical_preview("beside").await.unwrap();
            assert!(store.optical_previews().await.unwrap().is_empty());

            // Failures past the bound drop the oldest.
            for index in 0..MAX_FAILED_PREVIEWS + 3 {
                let at = now + chrono::Duration::seconds(index as i64);
                let job = format!("failed-{index:03}");
                store
                    .insert_optical_preview(&record(&job, "disc", at))
                    .await
                    .unwrap();
                store
                    .change_optical_previews(&[failed(&job)], at)
                    .await
                    .unwrap();
            }
            let kept = store.optical_previews().await.unwrap();
            assert_eq!(kept.len(), MAX_FAILED_PREVIEWS);
            assert_eq!(kept[0].job_id, "failed-003");

            // An import's rows go with it.
            sqlx::query("DELETE FROM optical_imports WHERE id = 'disc'")
                .execute(&pool)
                .await
                .unwrap();
            assert!(store.optical_previews().await.unwrap().is_empty());
        })
        .await
        .unwrap();
    }
}
