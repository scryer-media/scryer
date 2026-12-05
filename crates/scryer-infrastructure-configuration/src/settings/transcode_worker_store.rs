use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::AppResult;
use scryer_application::transcoding::workers::{
    FfmpegRelease, FfmpegSource, MAX_WORKERS, TranscodeWorker, TranscodeWorkerRepository,
    WorkerCheckInRecord, WorkerEnrolment, limit_reached, name_taken, not_found,
};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore, repo_err};

const WORKER_COLUMNS: &str = "id, name, enrolment_state, enrolment_expires_at, public_key, \
     created_at, revoked_at, last_heartbeat_at, worker_version, protocol_version, \
     protocol_min_version, ffmpeg_release_major, ffmpeg_release_minor, ffmpeg_source, \
     current_run_id, check_in_json";

/// Transcode workers and their enrolment tokens.
#[derive(Clone)]
pub struct TranscodeWorkerStore {
    datastore: StoreDatastore,
}

impl TranscodeWorkerStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl TranscodeWorkerRepository for TranscodeWorkerStore {
    async fn list(&self) -> AppResult<Vec<TranscodeWorker>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {WORKER_COLUMNS} FROM transcode_workers
                 ORDER BY LOWER(name) ASC, id ASC LIMIT {MAX_WORKERS}"
            ),
            &[],
        )
        .await?
        .iter()
        .map(row_to_worker)
        .collect()
    }

    async fn count(&self) -> AppResult<usize> {
        let count = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS workers FROM transcode_workers",
            &[],
        )
        .await?
        .map(|row| row.i64("workers"))
        .transpose()?
        .unwrap_or(0);
        Ok(count.max(0) as usize)
    }

    async fn get(&self, id: &str) -> AppResult<Option<TranscodeWorker>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {WORKER_COLUMNS} FROM transcode_workers WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .as_ref()
        .map(row_to_worker)
        .transpose()
    }

    async fn create(&self, worker: TranscodeWorker, token_hash: String) -> AppResult<()> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_transcode_worker", move |tx| {
            let worker = worker.clone();
            let token_hash = token_hash.clone();
            Box::pin(async move {
                let count = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT COUNT(*) AS workers FROM transcode_workers",
                    &[],
                )
                .await?
                .map(|row| row.i64("workers"))
                .transpose()?
                .unwrap_or(0);
                if count.max(0) as usize >= MAX_WORKERS {
                    return Err(limit_reached());
                }
                ensure_unique_name(SqlExec::Tx(tx), &worker.name, &worker.id).await?;
                let expires_at = worker.enrolment_expires_at.ok_or_else(|| {
                    repo_err("a new transcode worker needs an enrolment expiry".to_string())
                })?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO transcode_workers (
                         id, name, enrolment_state, enrolment_expires_at, created_at
                     ) VALUES ({}, {}, {}, {}, {})",
                    &[
                        SqlArg::Text(worker.id.clone()),
                        SqlArg::Text(worker.name.clone()),
                        SqlArg::Text(worker.enrolment.as_str().to_string()),
                        SqlArg::Timestamp(expires_at),
                        SqlArg::Timestamp(worker.created_at),
                    ],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO transcode_worker_enrolment_tokens (token_hash, worker_id, expires_at)
                     VALUES ({}, {}, {})",
                    &[
                        SqlArg::Text(token_hash),
                        SqlArg::Text(worker.id.clone()),
                        SqlArg::Timestamp(expires_at),
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn rename(&self, id: &str, name: &str) -> AppResult<()> {
        let id = id.to_string();
        let name = name.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "rename_transcode_worker", move |tx| {
            let id = id.clone();
            let name = name.clone();
            Box::pin(async move {
                ensure_unique_name(SqlExec::Tx(tx), &name, &id).await?;
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE transcode_workers SET name = {} WHERE id = {}",
                    &[SqlArg::Text(name), SqlArg::Text(id.clone())],
                )
                .await?;
                if rows == 0 {
                    return Err(not_found(&id));
                }
                Ok(())
            })
        })
        .await
    }

    async fn revoke(&self, id: &str, at: DateTime<Utc>) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "revoke_transcode_worker", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE transcode_workers SET revoked_at = {} WHERE id = {}",
                    &[SqlArg::Timestamp(at), SqlArg::Text(id.clone())],
                )
                .await?;
                if rows == 0 {
                    return Err(not_found(&id));
                }
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_worker_enrolment_tokens WHERE worker_id = {}",
                    &[SqlArg::Text(id)],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn remove(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "remove_transcode_worker", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_worker_enrolment_tokens WHERE worker_id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_workers WHERE id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                if rows == 0 {
                    return Err(not_found(&id));
                }
                Ok(())
            })
        })
        .await
    }

    async fn record_check_in(&self, id: &str, record: WorkerCheckInRecord) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_transcode_worker_check_in",
            move |tx| {
                let id = id.clone();
                let record = record.clone();
                Box::pin(async move {
                    let rows = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE transcode_workers SET
                             last_heartbeat_at = {}, worker_version = {}, protocol_version = {},
                             protocol_min_version = {}, ffmpeg_release_major = {},
                             ffmpeg_release_minor = {}, ffmpeg_source = {},
                             current_run_id = {}, check_in_json = {}
                         WHERE id = {}",
                        &[
                            SqlArg::Timestamp(record.at),
                            SqlArg::OptText(record.worker_version),
                            SqlArg::OptI64(record.protocol_version),
                            SqlArg::OptI64(record.protocol_min_version),
                            SqlArg::OptI64(record.ffmpeg_release.map(|r| i64::from(r.major))),
                            SqlArg::OptI64(record.ffmpeg_release.map(|r| i64::from(r.minor))),
                            SqlArg::Text(record.ffmpeg_source.as_str().to_string()),
                            SqlArg::OptText(record.current_run_id),
                            SqlArg::Text(record.check_in_json),
                            SqlArg::Text(id.clone()),
                        ],
                    )
                    .await?;
                    if rows == 0 {
                        return Err(not_found(&id));
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn delete_expired_enrolment_tokens(&self, now: DateTime<Utc>) -> AppResult<u64> {
        // Read first, so a pass with nothing expired writes nothing.
        let expired = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT 1 AS expired FROM transcode_worker_enrolment_tokens
             WHERE expires_at < {} LIMIT 1",
            &[SqlArg::Timestamp(now)],
        )
        .await?;
        if expired.is_none() {
            return Ok(0);
        }
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_expired_transcode_worker_enrolment_tokens",
            move |tx| {
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM transcode_worker_enrolment_tokens WHERE expires_at < {}",
                        &[SqlArg::Timestamp(now)],
                    )
                    .await
                })
            },
        )
        .await
    }
}

/// Names are unique ignoring case. The unique index is the backstop; this
/// check turns a collision into a refusal a client can act on.
async fn ensure_unique_name(exec: SqlExec<'_, '_>, name: &str, id: &str) -> AppResult<()> {
    let conflict = SqlRuntime::fetch_optional(
        exec,
        "SELECT id FROM transcode_workers WHERE LOWER(name) = LOWER({}) AND id <> {}",
        &[SqlArg::Text(name.to_string()), SqlArg::Text(id.to_string())],
    )
    .await?;
    if conflict.is_some() {
        return Err(name_taken(name));
    }
    Ok(())
}

fn row_to_worker(row: &SqlRow) -> AppResult<TranscodeWorker> {
    let enrolment = row.text("enrolment_state")?;
    Ok(TranscodeWorker {
        id: row.text("id")?,
        name: row.text("name")?,
        enrolment: WorkerEnrolment::from_stored(&enrolment)
            .ok_or_else(|| repo_err(format!("unknown stored worker enrolment {enrolment:?}")))?,
        enrolment_expires_at: row.opt_timestamp("enrolment_expires_at")?,
        public_key: row.opt_text("public_key")?,
        created_at: row.timestamp("created_at")?,
        revoked_at: row.opt_timestamp("revoked_at")?,
        last_heartbeat_at: row.opt_timestamp("last_heartbeat_at")?,
        worker_version: row.opt_text("worker_version")?,
        protocol_version: row.opt_i64("protocol_version")?,
        protocol_min_version: row.opt_i64("protocol_min_version")?,
        ffmpeg_release: FfmpegRelease::from_stored(
            row.opt_i64("ffmpeg_release_major")?,
            row.opt_i64("ffmpeg_release_minor")?,
        ),
        ffmpeg_source: FfmpegSource::from_stored(row.opt_text("ffmpeg_source")?.as_deref()),
        current_run_id: row.opt_text("current_run_id")?,
        // A check-in that no longer decodes is shown as none rather than
        // failing the whole list.
        check_in: row
            .opt_text("check_in_json")?
            .and_then(|json| serde_json::from_str(&json).ok()),
    })
}

#[cfg(test)]
mod tests;
