use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::AppResult;
use scryer_application::transcoding::threads::ExecutorThreads;
use scryer_application::transcoding::workers::{
    FfmpegRelease, FfmpegSource, MAX_WORKERS, ParkStored, ParkedJob, ParkedJobState,
    StoredWorkerCapabilities, TranscodeWorker, TranscodeWorkerRepository, WorkerCheckInRecord,
    WorkerEnrolOutcome, WorkerEnrolment, limit_reached, name_taken, not_found,
};
use scryer_infrastructure_crypto::EncryptionKey;

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore, repo_err};
use crate::settings::crypto::{current_encryption_key, decrypt_value, encrypt_value};
use scryer_application::transcoding::started_workers::is_started_worker_id;

/// How the link identity seed is named in encryption errors.
const LINK_SEED_LABEL: &str = "transcode link identity";

const WORKER_COLUMNS: &str = "id, name, enrolment_state, enrolment_expires_at, public_key, \
     created_at, revoked_at, last_heartbeat_at, worker_version, protocol_version, \
     protocol_min_version, ffmpeg_release_major, ffmpeg_release_minor, ffmpeg_source, \
     current_run_id, check_in_json, cpu_threads, \
     (SELECT COUNT(*) FROM transcode_worker_enrolment_tokens t \
       WHERE t.worker_id = transcode_workers.id AND t.burned_by_key IS NOT NULL) AS bound_tokens";

const PARKED_COLUMNS: &str =
    "worker_id, job_id, run, reason, strikes, error, parked_at, received_at";

/// Released parked jobs deleted per statement.
const PARKED_DELETE_CHUNK: usize = 500;

/// Worker ids bound per capabilities read.
const CAPABILITIES_READ_CHUNK: usize = 500;

/// Transcode workers, their enrolment tokens and Scryer's link identity.
#[derive(Clone)]
pub struct TranscodeWorkerStore {
    datastore: StoreDatastore,
    encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
}

impl TranscodeWorkerStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self {
            datastore,
            encryption_key: Arc::new(RwLock::new(None)),
        }
    }

    /// Encrypt the link identity seed with the master key when one is set.
    pub fn with_encryption_key(
        mut self,
        encryption_key: Arc<RwLock<Option<EncryptionKey>>>,
    ) -> Self {
        self.encryption_key = encryption_key;
        self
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

    async fn create_for_key(
        &self,
        worker: TranscodeWorker,
        token_hash: String,
        bound_key: Option<String>,
    ) -> AppResult<()> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_transcode_worker", move |tx| {
            let worker = worker.clone();
            let token_hash = token_hash.clone();
            let bound_key = bound_key.clone();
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
                // A worker Scryer starts counts against its own kind's limit.
                if !is_started_worker_id(&worker.id) && count.max(0) as usize >= MAX_WORKERS {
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
                    "INSERT INTO transcode_worker_enrolment_tokens (
                         token_hash, worker_id, expires_at, burned_by_key
                     ) VALUES ({}, {}, {}, {})",
                    &[
                        SqlArg::Text(token_hash),
                        SqlArg::Text(worker.id.clone()),
                        SqlArg::Timestamp(expires_at),
                        SqlArg::OptText(bound_key),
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

    async fn set_cpu_threads(&self, id: &str, threads: ExecutorThreads) -> AppResult<()> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "set_transcode_worker_cpu_threads",
            "UPDATE transcode_workers SET cpu_threads = {} WHERE id = {}",
            vec![
                SqlArg::OptI32(threads.stored().map(i32::from)),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await?;
        if rows == 0 {
            return Err(not_found(id));
        }
        Ok(())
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
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_worker_parked_jobs WHERE worker_id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_worker_capabilities WHERE worker_id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_storage_mappings
                     WHERE executor_kind = 'worker' AND executor_id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_worker_schedules
                     WHERE executor_kind = 'worker' AND executor_id = {}",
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

    async fn get_by_key_fingerprint(
        &self,
        fingerprint: &str,
    ) -> AppResult<Option<TranscodeWorker>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {WORKER_COLUMNS} FROM transcode_workers WHERE key_fingerprint = {{}}"),
            &[SqlArg::Text(fingerprint.to_string())],
        )
        .await?
        .as_ref()
        .map(row_to_worker)
        .transpose()
    }

    async fn enrol(
        &self,
        token_hash: &str,
        key_fingerprint: &str,
        public_key: &str,
        now: DateTime<Utc>,
    ) -> AppResult<WorkerEnrolOutcome> {
        let token_hash = token_hash.to_string();
        let key_fingerprint = key_fingerprint.to_string();
        let public_key = public_key.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "enrol_transcode_worker", move |tx| {
            let token_hash = token_hash.clone();
            let key_fingerprint = key_fingerprint.clone();
            let public_key = public_key.clone();
            Box::pin(async move {
                let Some(token) = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT t.worker_id, t.expires_at, t.burned_by_key, w.revoked_at
                     FROM transcode_worker_enrolment_tokens t
                     JOIN transcode_workers w ON w.id = t.worker_id
                     WHERE t.token_hash = {}",
                    &[SqlArg::Text(token_hash.clone())],
                )
                .await?
                else {
                    return Ok(WorkerEnrolOutcome::TokenUnknown);
                };
                let worker_id = token.text("worker_id")?;
                if token.opt_timestamp("revoked_at")?.is_some() {
                    return Ok(WorkerEnrolOutcome::TokenUnknown);
                }
                if token.timestamp("expires_at")? <= now {
                    return Ok(WorkerEnrolOutcome::TokenExpired);
                }
                if token
                    .opt_text("burned_by_key")?
                    .is_some_and(|burned| burned != key_fingerprint)
                {
                    return Ok(WorkerEnrolOutcome::TokenUsed);
                }
                let held_elsewhere = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT id FROM transcode_workers WHERE key_fingerprint = {} AND id <> {}",
                    &[
                        SqlArg::Text(key_fingerprint.clone()),
                        SqlArg::Text(worker_id.clone()),
                    ],
                )
                .await?;
                if held_elsewhere.is_some() {
                    return Ok(WorkerEnrolOutcome::TokenUsed);
                }
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE transcode_worker_enrolment_tokens SET burned_by_key = {}
                     WHERE token_hash = {}",
                    &[
                        SqlArg::Text(key_fingerprint.clone()),
                        SqlArg::Text(token_hash),
                    ],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE transcode_workers SET
                         enrolment_state = {}, enrolment_expires_at = NULL,
                         public_key = {}, key_fingerprint = {}
                     WHERE id = {}",
                    &[
                        SqlArg::Text(WorkerEnrolment::Enrolled.as_str().to_string()),
                        SqlArg::Text(public_key),
                        SqlArg::Text(key_fingerprint),
                        SqlArg::Text(worker_id.clone()),
                    ],
                )
                .await?;
                Ok(WorkerEnrolOutcome::Enrolled(worker_id))
            })
        })
        .await
    }

    async fn record_heartbeat(&self, id: &str, at: DateTime<Utc>) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_transcode_worker_heartbeat",
            move |tx| {
                let id = id.clone();
                Box::pin(async move {
                    let rows = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE transcode_workers SET last_heartbeat_at = {} WHERE id = {}",
                        &[SqlArg::Timestamp(at), SqlArg::Text(id.clone())],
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

    async fn link_identity_seed(&self, candidate: String) -> AppResult<String> {
        let key = current_encryption_key(&self.encryption_key)?;
        // Read first, so every start after the first writes nothing.
        if let Some(stored) = read_link_seed(self.datastore.read_exec()).await? {
            return decrypt_value(key.as_ref(), stored, LINK_SEED_LABEL, false);
        }
        let sealed = encrypt_value(key.as_ref(), &candidate, LINK_SEED_LABEL, false)?;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "store_transcode_link_identity",
            move |tx| {
                let sealed = sealed.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO transcode_link_identity (id, seed, created_at)
                         VALUES (1, {}, {}) ON CONFLICT (id) DO NOTHING",
                        &[SqlArg::Text(sealed), SqlArg::Timestamp(Utc::now())],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await?;
        // Another start may have stored its own first; that one is kept.
        let stored = read_link_seed(self.datastore.read_exec())
            .await?
            .ok_or_else(|| repo_err("the link identity was not stored".to_string()))?;
        decrypt_value(key.as_ref(), stored, LINK_SEED_LABEL, false)
    }

    async fn record_parked_job(&self, job: ParkedJob) -> AppResult<ParkStored> {
        // One statement: a new report inserts, a changed one or one for a
        // released job updates, and the same report again matches nothing,
        // so a resend writes nothing.
        let rows = SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_transcode_worker_parked_job",
            move |tx| {
                let job = job.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO transcode_worker_parked_jobs (
                             worker_id, job_id, run, reason, strikes, error, parked_at,
                             received_at, released_at
                         ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, NULL)
                         ON CONFLICT (worker_id, job_id) DO UPDATE SET
                             run = excluded.run,
                             reason = excluded.reason,
                             strikes = excluded.strikes,
                             error = excluded.error,
                             parked_at = excluded.parked_at,
                             received_at = CASE
                                 WHEN transcode_worker_parked_jobs.released_at IS NULL
                                 THEN transcode_worker_parked_jobs.received_at
                                 ELSE excluded.received_at
                             END,
                             released_at = NULL
                         WHERE transcode_worker_parked_jobs.released_at IS NOT NULL
                            OR transcode_worker_parked_jobs.run <> excluded.run
                            OR transcode_worker_parked_jobs.reason <> excluded.reason
                            OR transcode_worker_parked_jobs.strikes <> excluded.strikes
                            OR transcode_worker_parked_jobs.error <> excluded.error
                            OR transcode_worker_parked_jobs.parked_at <> excluded.parked_at",
                        &[
                            SqlArg::Text(job.worker_id),
                            SqlArg::Text(job.job_id),
                            SqlArg::I64(i64::from(job.run)),
                            SqlArg::Text(job.reason),
                            SqlArg::I64(i64::from(job.strikes)),
                            SqlArg::Text(job.error),
                            SqlArg::Timestamp(job.parked_at),
                            SqlArg::Timestamp(job.received_at),
                        ],
                    )
                    .await
                })
            },
        )
        .await?;
        Ok(if rows > 0 {
            ParkStored::Recorded
        } else {
            ParkStored::Unchanged
        })
    }

    async fn parked_job_count(&self, worker_id: &str) -> AppResult<usize> {
        let count = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS parked FROM transcode_worker_parked_jobs
             WHERE worker_id = {} AND released_at IS NULL",
            &[SqlArg::Text(worker_id.to_string())],
        )
        .await?
        .map(|row| row.i64("parked"))
        .transpose()?
        .unwrap_or(0);
        Ok(count.max(0) as usize)
    }

    async fn parked_job_counts(&self) -> AppResult<HashMap<String, usize>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT worker_id, COUNT(*) AS parked FROM transcode_worker_parked_jobs
             WHERE released_at IS NULL GROUP BY worker_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| Ok((row.text("worker_id")?, row.i64("parked")?.max(0) as usize)))
        .collect()
    }

    async fn list_parked_jobs(
        &self,
        worker_id: &str,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<ParkedJob>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {PARKED_COLUMNS} FROM transcode_worker_parked_jobs
                 WHERE worker_id = {{}} AND released_at IS NULL
                 ORDER BY parked_at DESC, job_id ASC
                 LIMIT {{}} OFFSET {{}}"
            ),
            &[
                SqlArg::Text(worker_id.to_string()),
                SqlArg::I64(limit as i64),
                SqlArg::I64(offset.min(i64::MAX as usize) as i64),
            ],
        )
        .await?
        .iter()
        .map(row_to_parked_job)
        .collect()
    }

    async fn recent_parked_jobs(&self, limit: usize) -> AppResult<Vec<ParkedJob>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {PARKED_COLUMNS} FROM transcode_worker_parked_jobs
                 WHERE released_at IS NULL
                 ORDER BY worker_id ASC, parked_at DESC, job_id ASC
                 LIMIT {{}}"
            ),
            &[SqlArg::I64(limit as i64)],
        )
        .await?
        .iter()
        .map(row_to_parked_job)
        .collect()
    }

    async fn release_parked_job(
        &self,
        worker_id: &str,
        job_id: &str,
        at: DateTime<Utc>,
    ) -> AppResult<bool> {
        let worker_id = worker_id.to_string();
        let job_id = job_id.to_string();
        let rows = SqlRuntime::run_in_transaction(
            &self.datastore,
            "release_transcode_worker_parked_job",
            move |tx| {
                let worker_id = worker_id.clone();
                let job_id = job_id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE transcode_worker_parked_jobs SET released_at = {}
                         WHERE worker_id = {} AND job_id = {} AND released_at IS NULL",
                        &[
                            SqlArg::Timestamp(at),
                            SqlArg::Text(worker_id),
                            SqlArg::Text(job_id),
                        ],
                    )
                    .await
                })
            },
        )
        .await?;
        Ok(rows > 0)
    }

    async fn parked_job_states(
        &self,
        worker_id: &str,
        limit: usize,
    ) -> AppResult<Vec<ParkedJobState>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT job_id, released_at FROM transcode_worker_parked_jobs
             WHERE worker_id = {} ORDER BY job_id ASC LIMIT {}",
            &[
                SqlArg::Text(worker_id.to_string()),
                SqlArg::I64(limit as i64),
            ],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(ParkedJobState {
                job_id: row.text("job_id")?,
                released: row.opt_timestamp("released_at")?.is_some(),
            })
        })
        .collect()
    }

    async fn delete_released_parked_jobs(
        &self,
        worker_id: &str,
        job_ids: &[String],
    ) -> AppResult<()> {
        if job_ids.is_empty() {
            return Ok(());
        }
        let worker_id = worker_id.to_string();
        let job_ids = job_ids.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_released_transcode_worker_parked_jobs",
            move |tx| {
                let worker_id = worker_id.clone();
                let job_ids = job_ids.clone();
                Box::pin(async move {
                    for chunk in job_ids.chunks(PARKED_DELETE_CHUNK) {
                        let placeholders = vec!["{}"; chunk.len()].join(", ");
                        let mut args = vec![SqlArg::Text(worker_id.clone())];
                        args.extend(chunk.iter().cloned().map(SqlArg::Text));
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!(
                                "DELETE FROM transcode_worker_parked_jobs
                                 WHERE worker_id = {{}} AND released_at IS NOT NULL
                                   AND job_id IN ({placeholders})"
                            ),
                            &args,
                        )
                        .await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn record_capabilities(
        &self,
        worker_id: &str,
        capabilities: StoredWorkerCapabilities,
        at: DateTime<Utc>,
    ) -> AppResult<bool> {
        // Read first, so a check-in that carries the same document writes
        // nothing.
        let held = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT digest FROM transcode_worker_capabilities WHERE worker_id = {}",
            &[SqlArg::Text(worker_id.to_string())],
        )
        .await?
        .map(|row| row.text("digest"))
        .transpose()?;
        if held.as_deref() == Some(capabilities.digest.as_str()) {
            return Ok(false);
        }
        let worker_id = worker_id.to_string();
        let rows = SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_transcode_worker_capabilities",
            move |tx| {
                let worker_id = worker_id.clone();
                let capabilities = capabilities.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO transcode_worker_capabilities
                             (worker_id, digest, capabilities_json, received_at)
                         VALUES ({}, {}, {}, {})
                         ON CONFLICT (worker_id) DO UPDATE SET
                             digest = excluded.digest,
                             capabilities_json = excluded.capabilities_json,
                             received_at = excluded.received_at
                         WHERE transcode_worker_capabilities.digest <> excluded.digest",
                        &[
                            SqlArg::Text(worker_id),
                            SqlArg::Text(capabilities.digest),
                            SqlArg::Text(capabilities.json),
                            SqlArg::Timestamp(at),
                        ],
                    )
                    .await
                })
            },
        )
        .await?;
        Ok(rows > 0)
    }

    async fn capabilities_for(&self, worker_ids: &[String]) -> AppResult<HashMap<String, String>> {
        let mut found = HashMap::new();
        for chunk in worker_ids.chunks(CAPABILITIES_READ_CHUNK) {
            let placeholders = vec!["{}"; chunk.len()].join(", ");
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "SELECT worker_id, capabilities_json FROM transcode_worker_capabilities
                     WHERE worker_id IN ({placeholders})"
                ),
                &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
            )
            .await?;
            for row in &rows {
                found.insert(row.text("worker_id")?, row.text("capabilities_json")?);
            }
        }
        Ok(found)
    }
}

fn row_to_parked_job(row: &SqlRow) -> AppResult<ParkedJob> {
    Ok(ParkedJob {
        worker_id: row.text("worker_id")?,
        job_id: row.text("job_id")?,
        run: u32::try_from(row.i64("run")?).unwrap_or(u32::MAX),
        reason: row.text("reason")?,
        strikes: u32::try_from(row.i64("strikes")?).unwrap_or(u32::MAX),
        error: row.text("error")?,
        parked_at: row.timestamp("parked_at")?,
        received_at: row.timestamp("received_at")?,
    })
}

async fn read_link_seed(exec: SqlExec<'_, '_>) -> AppResult<Option<String>> {
    SqlRuntime::fetch_optional(
        exec,
        "SELECT seed FROM transcode_link_identity WHERE id = 1",
        &[],
    )
    .await?
    .map(|row| row.text("seed"))
    .transpose()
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
    let enrolment = WorkerEnrolment::from_stored(&enrolment)
        .ok_or_else(|| repo_err(format!("unknown stored worker enrolment {enrolment:?}")))?;
    Ok(TranscodeWorker {
        id: row.text("id")?,
        name: row.text("name")?,
        enrolment,
        enrolment_expires_at: row.opt_timestamp("enrolment_expires_at")?,
        // Before enrolling, only an approval ties a token to a key.
        approved: enrolment == WorkerEnrolment::Awaiting && row.i64("bound_tokens")? > 0,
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
            .and_then(|json| scryer_codec::json::from_str(&json).ok()),
        cpu_threads: ExecutorThreads::from_stored(row.opt_i64("cpu_threads")?),
    })
}

#[cfg(test)]
mod tests;
