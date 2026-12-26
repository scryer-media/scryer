use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::reason_codes::StoredReason;
use scryer_application::transcode_profiles::TranscodeOriginal;
use scryer_application::transcoding::jobs::refusal::StoredTranscodeReason;
use scryer_application::transcoding::jobs::{
    TranscodeExecutorKind, TranscodeJob, TranscodeJobFailure, TranscodeJobFilter,
    TranscodeJobRepository, TranscodeJobState, TranscodeJobSubjectIds, TranscodeLedger,
    TranscodeOpenChoice, TranscodeSubject, WaitingTranscodeJob, disc_subject, facts_from_stored,
    facts_to_stored, not_found, run_record_matches,
};
use scryer_application::transcoding::record::{RunArguments, RunReport, TranscodeRecord};
use scryer_application::{AppResult, JobTriggerSource};
use scryer_domain::MediaFacet;

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore, repo_err};

const JOB_COLUMNS: &str = "id, media_file_id, import_id, disc_title_id, optical_import_id, title_id, facet, episode_id, profile_id, profile_revision, \
     executor, state, worker_id, run, failed_runs, confirmed_segments, plan_json, ledger_json, \
     disc_json, optical_json, source_path, source_size, output_path, output_size, output_blake3, reason, \
     reason_facts_json, detail, failure_pass_end, failure_exit_code, job_run_id, queued_by, \
     queued_at, started_at, updated_at, finished_at, original_choice, started_by, \
     started_by_ref_id, placement_settle";

/// The states of a job that has not ended, as the open-job indexes name
/// them. Kept literal so each statement matches the partial indexes.
const OPEN_STATES: &str = "('queued', 'running', 'paused', 'assembling')";

/// The states of a job that may wait without a run, as the waiting-job
/// indexes name them.
const WAITING_STATES: &str = "('queued', 'paused')";

/// The states housekeeping deletes past history retention.
const PURGED_STATES: &str = "('placed', 'failed', 'refused', 'cancelled')";

/// Ended jobs deleted per statement.
const PURGE_CHUNK: i64 = 500;

/// Jobs whose run id one statement sets: three binds each.
const RUN_ID_CHUNK: usize = 500;

/// Jobs whose subject one statement reads.
const SUBJECT_CHUNK: usize = 500;

/// Transcode jobs.
#[derive(Clone)]
pub struct TranscodeJobStore {
    datastore: StoreDatastore,
}

impl TranscodeJobStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

fn json<T: serde::Serialize>(value: &T, what: &str) -> AppResult<String> {
    scryer_codec::json::to_string(value)
        .map_err(|error| repo_err(format!("could not encode {what}: {error}")))
}

fn opt_u64(value: Option<u64>) -> SqlArg {
    SqlArg::OptI64(value.map(|value| i64::try_from(value).unwrap_or(i64::MAX)))
}

/// Every column but the id, the subject and the queue time, in the order
/// [`UPDATE_TEMPLATE`] binds them.
///
/// An optical read has no profile and no catalog source: those columns are
/// NULL for it, and its drive and files go in `optical_json`.
fn mutable_args(job: &TranscodeJob) -> AppResult<Vec<SqlArg>> {
    let catalog = job.subject.optical_import_id().is_none();
    Ok(vec![
        SqlArg::Text(job.title_id.clone()),
        SqlArg::OptText(job.episode_id.clone()),
        SqlArg::OptText(catalog.then(|| job.profile_id.clone())),
        SqlArg::I64(job.profile_revision),
        SqlArg::Text(job.executor.as_str().to_string()),
        SqlArg::Text(job.state.as_str().to_string()),
        SqlArg::OptText(job.worker_id.clone()),
        SqlArg::I64(i64::from(job.run)),
        SqlArg::I64(i64::from(job.failed_runs)),
        SqlArg::I64(i64::from(job.confirmed_segments)),
        SqlArg::Text(json(&job.plan, "a transcode plan")?),
        SqlArg::Text(json(&job.ledger, "a transcode ledger")?),
        SqlArg::OptText(
            job.disc
                .as_ref()
                .map(|disc| json(disc, "a disc job's title"))
                .transpose()?,
        ),
        SqlArg::OptText(
            job.optical
                .as_ref()
                .map(|read| json(read, "an optical read"))
                .transpose()?,
        ),
        SqlArg::OptText(catalog.then(|| job.source_path.clone())),
        SqlArg::OptI64(catalog.then(|| i64::try_from(job.source_size).unwrap_or(i64::MAX))),
        SqlArg::OptText(job.output_path.clone()),
        opt_u64(job.output_size),
        SqlArg::OptText(job.output_blake3.clone()),
        SqlArg::OptText(job.reason.as_ref().map(|reason| reason.code().to_string())),
        SqlArg::OptText(facts_to_stored(&job.reason_facts)),
        SqlArg::OptText(job.detail.clone()),
        SqlArg::OptText(
            job.failure
                .as_ref()
                .map(|failure| failure.pass_end.code().to_string()),
        ),
        SqlArg::OptI32(job.failure.as_ref().and_then(|failure| failure.exit_code)),
        SqlArg::OptText(job.job_run_id.clone()),
        SqlArg::OptText(job.queued_by.clone()),
        SqlArg::OptTimestamp(job.started_at),
        SqlArg::Timestamp(job.updated_at),
        SqlArg::OptTimestamp(job.finished_at),
        SqlArg::Bool(job.placement_settle),
    ])
}

/// Store a job unless its media file or its import has one that has not
/// ended: the unique indexes on open jobs per media file and per import
/// refuse a second one, and the insert then writes nothing.
const INSERT_IF_NONE_OPEN: &str = "INSERT INTO transcode_jobs (
                 id, media_file_id, import_id, disc_title_id, optical_import_id, queued_at, title_id, episode_id, profile_id,
                 profile_revision, executor, state, worker_id, run, failed_runs,
                 confirmed_segments, plan_json, ledger_json, disc_json, optical_json, source_path, source_size,
                 output_path, output_size, output_blake3, reason, reason_facts_json, detail,
                 failure_pass_end, failure_exit_code, job_run_id, queued_by, started_at,
                 updated_at, finished_at, placement_settle, original_choice, started_by, started_by_ref_id, facet
             ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {},
                       {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {},
                       {}, {}, {}, {})
             ON CONFLICT DO NOTHING";

/// [`INSERT_IF_NONE_OPEN`] for many jobs, its `VALUES` list left to the
/// batch helper: each statement returns the ids it stored.
const INSERT_MANY_PREFIX: &str = "INSERT INTO transcode_jobs (
                 id, media_file_id, import_id, disc_title_id, optical_import_id, queued_at, title_id, episode_id, profile_id,
                 profile_revision, executor, state, worker_id, run, failed_runs,
                 confirmed_segments, plan_json, ledger_json, disc_json, optical_json, source_path, source_size,
                 output_path, output_size, output_blake3, reason, reason_facts_json, detail,
                 failure_pass_end, failure_exit_code, job_run_id, queued_by, started_at,
                 updated_at, finished_at, placement_settle, original_choice, started_by, started_by_ref_id, facet
             )";

/// The binds of one job in [`INSERT_MANY_PREFIX`].
const INSERT_WIDTH: usize = 40;

/// The arguments of [`INSERT_IF_NONE_OPEN`] for a job. The original-file
/// choice, what queued the job and its title's facet are written once, here.
fn insert_args(job: &TranscodeJob) -> AppResult<Vec<SqlArg>> {
    let mut args = vec![
        SqlArg::Text(job.id.clone()),
        SqlArg::OptText(job.subject.media_file_id().map(str::to_string)),
        SqlArg::OptText(job.subject.import_id().map(str::to_string)),
        SqlArg::OptText(job.subject.disc_title_id().map(str::to_string)),
        SqlArg::OptText(job.subject.optical_import_id().map(str::to_string)),
        SqlArg::Timestamp(job.queued_at),
    ];
    args.extend(mutable_args(job)?);
    args.push(SqlArg::OptText(
        job.original.map(|original| original.as_str().to_string()),
    ));
    args.push(SqlArg::Text(job.started_by.as_str().to_string()));
    args.push(SqlArg::OptText(job.started_by_ref_id.clone()));
    args.push(SqlArg::OptText(
        job.facet.as_ref().map(|facet| facet.as_str().to_string()),
    ));
    Ok(args)
}

const UPDATE_TEMPLATE: &str = "UPDATE transcode_jobs SET
     title_id = {}, episode_id = {}, profile_id = {}, profile_revision = {}, executor = {},
     state = {}, worker_id = {}, run = {}, failed_runs = {}, confirmed_segments = {},
     plan_json = {}, ledger_json = {}, disc_json = {}, optical_json = {}, source_path = {}, source_size = {}, output_path = {},
     output_size = {}, output_blake3 = {}, reason = {}, reason_facts_json = {}, detail = {},
     failure_pass_end = {}, failure_exit_code = {}, job_run_id = {}, queued_by = {}, started_at = {}, updated_at = {}, finished_at = {}, placement_settle = {}
     WHERE id = {}";

/// [`UPDATE_TEMPLATE`] for many jobs: the jobs' columns, as [`mutable_args`]
/// and the id bind them, are a `VALUES` list the batch helper places between
/// this prefix and [`UPDATE_MANY_SUFFIX`]. Each statement returns the ids it
/// changed.
const UPDATE_MANY_PREFIX: &str = "WITH v (
     title_id, episode_id, profile_id, profile_revision, executor,
     state, worker_id, run, failed_runs, confirmed_segments,
     plan_json, ledger_json, disc_json, optical_json, source_path, source_size, output_path,
     output_size, output_blake3, reason, reason_facts_json, detail,
     failure_pass_end, failure_exit_code, job_run_id, queued_by, started_at, updated_at, finished_at, placement_settle,
     id
   ) AS (";

const UPDATE_MANY_SUFFIX: &str = ") UPDATE transcode_jobs SET
     title_id = v.title_id, episode_id = v.episode_id, profile_id = v.profile_id,
     profile_revision = v.profile_revision, executor = v.executor, state = v.state,
     worker_id = v.worker_id, run = v.run, failed_runs = v.failed_runs,
     confirmed_segments = v.confirmed_segments, plan_json = v.plan_json,
     ledger_json = v.ledger_json, disc_json = v.disc_json, optical_json = v.optical_json,
     source_path = v.source_path,
     source_size = v.source_size, output_path = v.output_path, output_size = v.output_size,
     output_blake3 = v.output_blake3, reason = v.reason, reason_facts_json = v.reason_facts_json,
     detail = v.detail, failure_pass_end = v.failure_pass_end,
     failure_exit_code = v.failure_exit_code, job_run_id = v.job_run_id,
     queued_by = v.queued_by, started_at = v.started_at, updated_at = v.updated_at,
     finished_at = v.finished_at, placement_settle = v.placement_settle
   FROM v WHERE transcode_jobs.id = v.id
   RETURNING transcode_jobs.id";

/// The binds of one job in [`UPDATE_MANY_PREFIX`]: its columns and its id.
const UPDATE_WIDTH: usize = 31;

/// [`UPDATE_TEMPLATE`] for a run that starts: the run's record is written
/// with the job, and what an earlier run kept beside its record is dropped.
const UPDATE_WITH_RECORD_TEMPLATE: &str = "UPDATE transcode_jobs SET
     title_id = {}, episode_id = {}, profile_id = {}, profile_revision = {}, executor = {},
     state = {}, worker_id = {}, run = {}, failed_runs = {}, confirmed_segments = {},
     plan_json = {}, ledger_json = {}, disc_json = {}, optical_json = {}, source_path = {}, source_size = {}, output_path = {},
     output_size = {}, output_blake3 = {}, reason = {}, reason_facts_json = {}, detail = {},
     failure_pass_end = {}, failure_exit_code = {}, job_run_id = {}, queued_by = {}, started_at = {}, updated_at = {}, finished_at = {}, placement_settle = {},
     record_json = {}, record_arguments_json = NULL, record_report_json = NULL
     WHERE id = {}";

#[async_trait]
impl TranscodeJobRepository for TranscodeJobStore {
    async fn insert_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "insert_transcode_job",
            INSERT_IF_NONE_OPEN,
            insert_args(job)?,
        )
        .await?;
        Ok(rows > 0)
    }

    async fn insert_disc_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool> {
        disc_subject(job)?;
        self.insert_if_none_open(job).await
    }

    async fn insert_many_if_none_open(&self, jobs: &[TranscodeJob]) -> AppResult<Vec<bool>> {
        if jobs.is_empty() {
            return Ok(Vec::new());
        }
        let args: Vec<Vec<SqlArg>> = jobs.iter().map(insert_args).collect::<AppResult<_>>()?;
        let args = std::sync::Arc::new(args);
        // Rows in one statement are stored in order, as one statement each
        // would be: a job is refused when an earlier one, stored or in the
        // same batch, holds its media file or import open.
        let stored_ids =
            SqlRuntime::run_in_transaction(&self.datastore, "insert_transcode_jobs", move |tx| {
                let args = std::sync::Arc::clone(&args);
                Box::pin(async move {
                    let rows = SqlRuntime::fetch_batch_values(
                        tx,
                        INSERT_MANY_PREFIX,
                        INSERT_WIDTH,
                        args.as_ref().clone(),
                        "ON CONFLICT DO NOTHING RETURNING id",
                    )
                    .await?;
                    rows.iter()
                        .map(|row| row.text("id"))
                        .collect::<AppResult<std::collections::HashSet<String>>>()
                })
            })
            .await?;
        Ok(jobs
            .iter()
            .map(|job| stored_ids.contains(&job.id))
            .collect())
    }

    async fn update(
        &self,
        job: &TranscodeJob,
        run_record: Option<&TranscodeRecord>,
    ) -> AppResult<()> {
        let mut args = mutable_args(job)?;
        let template = match run_record {
            Some(record) => {
                run_record_matches(job, record)?;
                args.push(SqlArg::Text(json(record, "a transcode record")?));
                UPDATE_WITH_RECORD_TEMPLATE
            }
            None => UPDATE_TEMPLATE,
        };
        args.push(SqlArg::Text(job.id.clone()));
        let rows =
            SqlRuntime::execute_write(&self.datastore, "update_transcode_job", template, args)
                .await?;
        if rows == 0 {
            return Err(not_found(&job.id));
        }
        Ok(())
    }

    async fn update_many(&self, jobs: &[TranscodeJob]) -> AppResult<()> {
        if jobs.is_empty() {
            return Ok(());
        }
        // A job named twice is written once, as its last version, as one
        // statement each in order would leave it.
        let mut last: std::collections::HashMap<&str, &TranscodeJob> =
            std::collections::HashMap::with_capacity(jobs.len());
        let mut order = Vec::with_capacity(jobs.len());
        for job in jobs {
            if last.insert(job.id.as_str(), job).is_none() {
                order.push(job.id.as_str());
            }
        }
        let ids: Vec<String> = order.iter().map(|id| (*id).to_string()).collect();
        let rows: Vec<Vec<SqlArg>> = order
            .iter()
            .filter_map(|id| last.get(id))
            .map(|job| {
                let mut args = mutable_args(job)?;
                args.push(SqlArg::Text(job.id.clone()));
                Ok(args)
            })
            .collect::<AppResult<_>>()?;
        let rows = std::sync::Arc::new(rows);
        let ids = std::sync::Arc::new(ids);
        SqlRuntime::run_in_transaction(&self.datastore, "update_transcode_jobs", move |tx| {
            let rows = std::sync::Arc::clone(&rows);
            let ids = std::sync::Arc::clone(&ids);
            Box::pin(async move {
                // Chunked under the bind limit; a job with no row fails the
                // whole write, which the transaction then undoes.
                let changed = SqlRuntime::fetch_batch_values(
                    tx,
                    UPDATE_MANY_PREFIX,
                    UPDATE_WIDTH,
                    rows.as_ref().clone(),
                    UPDATE_MANY_SUFFIX,
                )
                .await?
                .iter()
                .map(|row| row.text("id"))
                .collect::<AppResult<std::collections::HashSet<String>>>()?;
                match ids.iter().find(|id| !changed.contains(*id)) {
                    Some(missing) => Err(not_found(missing)),
                    None => Ok(()),
                }
            })
        })
        .await
    }

    async fn update_ledger(&self, job: &TranscodeJob) -> AppResult<()> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "update_transcode_job_ledger",
            "UPDATE transcode_jobs SET confirmed_segments = {}, ledger_json = {}, updated_at = {}
             WHERE id = {}",
            vec![
                SqlArg::I64(i64::from(job.confirmed_segments)),
                SqlArg::Text(json(&job.ledger, "a transcode ledger")?),
                SqlArg::Timestamp(job.updated_at),
                SqlArg::Text(job.id.clone()),
            ],
        )
        .await?;
        if rows == 0 {
            return Err(not_found(&job.id));
        }
        Ok(())
    }

    async fn set_job_run_ids(&self, runs: &[(String, String)]) -> AppResult<()> {
        if runs.is_empty() {
            return Ok(());
        }
        let runs = runs.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "set_transcode_job_run_ids", move |tx| {
            let runs = runs.clone();
            Box::pin(async move {
                for chunk in runs.chunks(RUN_ID_CHUNK) {
                    let cases = std::iter::repeat_n("WHEN {} THEN {}", chunk.len())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let ids = std::iter::repeat_n("{}", chunk.len())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let mut args = Vec::with_capacity(chunk.len() * 3);
                    for (job_id, run_id) in chunk {
                        args.push(SqlArg::Text(job_id.clone()));
                        args.push(SqlArg::Text(run_id.clone()));
                    }
                    args.extend(chunk.iter().map(|(job_id, _)| SqlArg::Text(job_id.clone())));
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "UPDATE transcode_jobs SET job_run_id = CASE id {cases} END
                             WHERE id IN ({ids})"
                        ),
                        &args,
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn get(&self, id: &str) -> AppResult<Option<TranscodeJob>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {JOB_COLUMNS} FROM transcode_jobs WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .as_ref()
        .map(row_to_job)
        .transpose()
    }

    async fn subjects(&self, ids: &[String]) -> AppResult<Vec<TranscodeJobSubjectIds>> {
        let mut found = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(SUBJECT_CHUNK) {
            let marks = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let args: Vec<SqlArg> = chunk.iter().map(|id| SqlArg::Text(id.clone())).collect();
            for row in SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "SELECT id, title_id, episode_id FROM transcode_jobs WHERE id IN ({marks})"
                ),
                &args,
            )
            .await?
            {
                found.push(TranscodeJobSubjectIds {
                    job_id: row.text("id")?,
                    title_id: row.text("title_id")?,
                    episode_id: row.opt_text("episode_id")?,
                });
            }
        }
        Ok(found)
    }

    async fn list_open(&self, limit: usize) -> AppResult<Vec<TranscodeJob>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {JOB_COLUMNS} FROM transcode_jobs
                 WHERE state IN {OPEN_STATES}
                 ORDER BY queued_at ASC, id ASC LIMIT {{}}"
            ),
            &[SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX))],
        )
        .await?
        .iter()
        .map(row_to_job)
        .collect()
    }

    async fn list_waiting(
        &self,
        queued_by: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<WaitingTranscodeJob>> {
        let mut args = Vec::with_capacity(3);
        let by_user = match queued_by {
            Some(user_id) => {
                args.push(SqlArg::Text(user_id.to_string()));
                "AND queued_by = {}"
            }
            None => "",
        };
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        args.push(SqlArg::I64(i64::try_from(offset).unwrap_or(i64::MAX)));
        // The state list and the run id test are literal, so the statement
        // matches the waiting jobs' partial indexes.
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT id, media_file_id, import_id, disc_title_id, optical_import_id, title_id, episode_id, state, reason,
                        reason_facts_json, queued_by, queued_at, started_by
                 FROM transcode_jobs
                 WHERE job_run_id IS NULL AND state IN {WAITING_STATES} {by_user}
                 ORDER BY queued_at ASC, id ASC LIMIT {{}} OFFSET {{}}"
            ),
            &args,
        )
        .await?
        .iter()
        .map(row_to_waiting_job)
        .collect()
    }

    async fn count_waiting(&self, queued_by: Option<&str>) -> AppResult<u64> {
        let (by_user, args) = match queued_by {
            Some(user_id) => (
                "AND queued_by = {}",
                vec![SqlArg::Text(user_id.to_string())],
            ),
            None => ("", Vec::new()),
        };
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT COUNT(*) AS waiting FROM transcode_jobs
                 WHERE job_run_id IS NULL AND state IN {WAITING_STATES} {by_user}"
            ),
            &args,
        )
        .await?;
        let count = row.map_or(Ok(0), |row| row.i64("waiting"))?;
        Ok(u64::try_from(count).unwrap_or(0))
    }

    async fn open_job_run_ids(&self) -> AppResult<Vec<String>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT job_run_id FROM transcode_jobs
                 WHERE state IN {OPEN_STATES} AND job_run_id IS NOT NULL"
            ),
            &[],
        )
        .await?
        .iter()
        .map(|row| row.text("job_run_id"))
        .collect()
    }

    async fn mark_clean_stops(&self, ids: &[String]) -> AppResult<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let ids = ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "mark_transcode_clean_stops", move |tx| {
            let ids = ids.clone();
            Box::pin(async move {
                for chunk in ids.chunks(SUBJECT_CHUNK) {
                    let marks = std::iter::repeat_n("{}", chunk.len())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let mut args = vec![SqlArg::Bool(true)];
                    args.extend(chunk.iter().map(|id| SqlArg::Text(id.clone())));
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "UPDATE transcode_jobs SET clean_stop = {{}} WHERE id IN ({marks})"
                        ),
                        &args,
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn take_clean_stops(&self) -> AppResult<std::collections::HashSet<String>> {
        let marked = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT id FROM transcode_jobs WHERE state IN {OPEN_STATES} AND clean_stop = {{}}"
            ),
            &[SqlArg::Bool(true)],
        )
        .await?
        .iter()
        .map(|row| row.text("id"))
        .collect::<AppResult<std::collections::HashSet<String>>>()?;
        if !marked.is_empty() {
            // Only open jobs are read again; a mark left on a job that ended
            // is never read.
            SqlRuntime::execute_write(
                &self.datastore,
                "clear_transcode_clean_stops",
                &format!(
                    "UPDATE transcode_jobs SET clean_stop = {{}}
                     WHERE state IN {OPEN_STATES} AND clean_stop = {{}}"
                ),
                vec![SqlArg::Bool(false), SqlArg::Bool(true)],
            )
            .await?;
        }
        Ok(marked)
    }

    async fn open_choices_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<TranscodeOpenChoice>> {
        let mut found = Vec::new();
        for chunk in media_file_ids.chunks(SUBJECT_CHUNK) {
            let marks = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let args: Vec<SqlArg> = chunk.iter().map(|id| SqlArg::Text(id.clone())).collect();
            for row in SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "SELECT media_file_id, profile_id, original_choice FROM transcode_jobs
                     WHERE media_file_id IN ({marks}) AND state IN {OPEN_STATES}"
                ),
                &args,
            )
            .await?
            {
                found.push(TranscodeOpenChoice {
                    media_file_id: row.text("media_file_id")?,
                    profile_id: row.text("profile_id")?,
                    // A token outside the known choices reads as no choice,
                    // which keeps the source unless the quality profile
                    // says otherwise.
                    original: row
                        .opt_text("original_choice")?
                        .as_deref()
                        .and_then(TranscodeOriginal::from_stored),
                });
            }
        }
        Ok(found)
    }

    async fn list(
        &self,
        filter: &TranscodeJobFilter,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<TranscodeJob>> {
        let mut conditions = Vec::new();
        let mut args = Vec::new();
        if !filter.states.is_empty() {
            let mut states: Vec<&'static str> =
                filter.states.iter().map(|state| state.as_str()).collect();
            states.sort_unstable();
            states.dedup();
            conditions.push(format!(
                "state IN ({})",
                vec!["{}"; states.len()].join(", ")
            ));
            args.extend(
                states
                    .into_iter()
                    .map(|state| SqlArg::Text(state.to_string())),
            );
        }
        if let Some(media_file_id) = &filter.media_file_id {
            conditions.push("media_file_id = {}".to_string());
            args.push(SqlArg::Text(media_file_id.clone()));
        }
        let filter_sql = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };
        args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
        args.push(SqlArg::I64(i64::try_from(offset).unwrap_or(i64::MAX)));
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {JOB_COLUMNS} FROM transcode_jobs {filter_sql}
                 ORDER BY queued_at DESC, id DESC LIMIT {{}} OFFSET {{}}"
            ),
            &args,
        )
        .await?
        .iter()
        .map(row_to_job)
        .collect()
    }

    async fn delete_ended_before(&self, before: DateTime<Utc>) -> AppResult<u64> {
        // Read first, so a pass with nothing to delete writes nothing.
        let any = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT 1 AS ended FROM transcode_jobs
                 WHERE state IN {PURGED_STATES} AND finished_at < {{}} LIMIT 1"
            ),
            &[SqlArg::Timestamp(before)],
        )
        .await?;
        if any.is_none() {
            return Ok(0);
        }
        let mut deleted = 0;
        loop {
            // A chunk at a time: the runs that show its jobs let go of them,
            // and the jobs go, in one transaction.
            let rows = SqlRuntime::run_in_transaction(
                &self.datastore,
                "delete_ended_transcode_jobs",
                move |tx| {
                    Box::pin(async move {
                        let ids: Vec<String> = SqlRuntime::fetch_all(
                            SqlExec::Tx(tx),
                            &format!(
                                "SELECT id FROM transcode_jobs
                                 WHERE state IN {PURGED_STATES} AND finished_at < {{}}
                                 LIMIT {{}}"
                            ),
                            &[SqlArg::Timestamp(before), SqlArg::I64(PURGE_CHUNK)],
                        )
                        .await?
                        .iter()
                        .map(|row| row.text("id"))
                        .collect::<AppResult<_>>()?;
                        if ids.is_empty() {
                            return Ok(0);
                        }
                        let marks = std::iter::repeat_n("{}", ids.len())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let args: Vec<SqlArg> = ids.iter().cloned().map(SqlArg::Text).collect();
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!(
                                "UPDATE workflow_operations SET transcode_job_id = NULL
                                 WHERE transcode_job_id IN ({marks})"
                            ),
                            &args,
                        )
                        .await?;
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            &format!("DELETE FROM transcode_jobs WHERE id IN ({marks})"),
                            &args,
                        )
                        .await
                    })
                },
            )
            .await?;
            deleted += rows;
            if rows < PURGE_CHUNK as u64 {
                return Ok(deleted);
            }
        }
    }

    async fn set_record_arguments(&self, id: &str, arguments: &RunArguments) -> AppResult<bool> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "set_transcode_job_record_arguments",
            "UPDATE transcode_jobs SET record_arguments_json = {}
             WHERE id = {} AND run = {} AND record_json IS NOT NULL",
            vec![
                SqlArg::Text(json(arguments, "a transcode run's arguments")?),
                SqlArg::Text(id.to_string()),
                SqlArg::I64(i64::from(arguments.run)),
            ],
        )
        .await?;
        Ok(rows > 0)
    }

    async fn set_record_report(&self, id: &str, report: &RunReport) -> AppResult<bool> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "set_transcode_job_record_report",
            "UPDATE transcode_jobs SET record_report_json = {}
             WHERE id = {} AND run = {} AND record_json IS NOT NULL",
            vec![
                SqlArg::Text(json(report, "a transcode worker's report")?),
                SqlArg::Text(id.to_string()),
                SqlArg::I64(i64::from(report.run)),
            ],
        )
        .await?;
        Ok(rows > 0)
    }

    async fn record(&self, id: &str) -> AppResult<Option<TranscodeRecord>> {
        let Some(row) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT state, record_json, record_arguments_json, record_report_json
             FROM transcode_jobs WHERE id = {}",
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        else {
            return Ok(None);
        };
        let Some(stored) = row.opt_text("record_json")? else {
            return Ok(None);
        };
        let record: TranscodeRecord = scryer_codec::json::from_str(&stored)
            .map_err(|error| repo_err(format!("could not decode a transcode record: {error}")))?;
        let arguments = row
            .opt_text("record_arguments_json")?
            .map(|kept| {
                scryer_codec::json::from_str::<RunArguments>(&kept).map_err(|error| {
                    repo_err(format!(
                        "could not decode a transcode run's arguments: {error}"
                    ))
                })
            })
            .transpose()?;
        let report = row
            .opt_text("record_report_json")?
            .map(|kept| {
                scryer_codec::json::from_str::<RunReport>(&kept).map_err(|error| {
                    repo_err(format!(
                        "could not decode a transcode worker's report: {error}"
                    ))
                })
            })
            .transpose()?;
        // A run of a job that has ended will not report any more.
        let ended = TranscodeJobState::from_stored(&row.text("state")?)
            .is_some_and(|state| !state.is_open());
        Ok(Some(record.merged(arguments, report, ended)))
    }
}

fn u32_column(row: &SqlRow, column: &str) -> AppResult<u32> {
    let value = row.i64(column)?;
    u32::try_from(value).map_err(|_| repo_err(format!("stored {column} {value} is out of range")))
}

/// A job's subject: its media file, its import or its optical import,
/// exactly one of which the table holds.
fn subject(row: &SqlRow) -> AppResult<TranscodeSubject> {
    match (
        row.opt_text("media_file_id")?,
        row.opt_text("import_id")?,
        row.opt_text("optical_import_id")?,
    ) {
        (Some(media_file_id), None, None) => Ok(TranscodeSubject::MediaFile { media_file_id }),
        (None, Some(import_id), None) => Ok(TranscodeSubject::DiscImport {
            import_id,
            disc_title_id: disc_title_id(row)?,
        }),
        (None, None, Some(optical_import_id)) => {
            Ok(TranscodeSubject::OpticalDisc { optical_import_id })
        }
        _ => Err(repo_err(
            "a stored transcode job does not name exactly one of a media file, an import and an optical import",
        )),
    }
}

/// The disc title a disc import's job copies.
fn disc_title_id(row: &SqlRow) -> AppResult<String> {
    row.opt_text("disc_title_id")?
        .ok_or_else(|| repo_err("a stored disc import job names no disc title"))
}

/// What queued a job, as the row stores it.
fn started_by(row: &SqlRow) -> AppResult<JobTriggerSource> {
    let stored = row.text("started_by")?;
    JobTriggerSource::parse(&stored)
        .ok_or_else(|| repo_err(format!("unknown stored transcode job trigger {stored:?}")))
}

fn row_to_waiting_job(row: &SqlRow) -> AppResult<WaitingTranscodeJob> {
    let state = row.text("state")?;
    Ok(WaitingTranscodeJob {
        id: row.text("id")?,
        subject: subject(row)?,
        title_id: row.text("title_id")?,
        episode_id: row.opt_text("episode_id")?,
        state: TranscodeJobState::from_stored(&state)
            .ok_or_else(|| repo_err(format!("unknown stored transcode job state {state:?}")))?,
        reason: row
            .opt_text("reason")?
            .as_deref()
            .map(StoredTranscodeReason::parse),
        reason_facts: facts_from_stored(row.opt_text("reason_facts_json")?.as_deref()),
        queued_by: row.opt_text("queued_by")?,
        queued_at: row.timestamp("queued_at")?,
        started_by: started_by(row)?,
        waiting_for: None,
    })
}

fn row_to_job(row: &SqlRow) -> AppResult<TranscodeJob> {
    let id = row.text("id")?;
    let executor = row.text("executor")?;
    let state = row.text("state")?;
    let plan = row.text("plan_json")?;
    let facet = row.opt_text("facet")?;
    let subject = subject(row)?;
    // An optical read has no profile and no catalog source; any other job
    // has both.
    let catalog = subject.optical_import_id().is_none();
    let catalog_text = |column: &str| -> AppResult<String> {
        if catalog {
            row.text(column)
        } else {
            Ok(row.opt_text(column)?.unwrap_or_default())
        }
    };
    Ok(TranscodeJob {
        subject,
        title_id: row.text("title_id")?,
        facet: facet
            .map(|facet| {
                MediaFacet::parse(&facet).ok_or_else(|| {
                    repo_err(format!("unknown stored transcode job facet {facet:?}"))
                })
            })
            .transpose()?,
        episode_id: row.opt_text("episode_id")?,
        profile_id: catalog_text("profile_id")?,
        profile_revision: row.i64("profile_revision")?,
        executor: TranscodeExecutorKind::from_stored(&executor)
            .ok_or_else(|| repo_err(format!("unknown stored transcode executor {executor:?}")))?,
        state: TranscodeJobState::from_stored(&state)
            .ok_or_else(|| repo_err(format!("unknown stored transcode job state {state:?}")))?,
        worker_id: row.opt_text("worker_id")?,
        run: u32_column(row, "run")?,
        failed_runs: u32_column(row, "failed_runs")?,
        confirmed_segments: u32_column(row, "confirmed_segments")?,
        plan: scryer_codec::json::from_str(&plan).map_err(|error| {
            repo_err(format!(
                "transcode job {id} has a plan that does not decode: {error}"
            ))
        })?,
        // A ledger that no longer decodes holds nothing: the next run starts
        // over, which is what an empty ledger means.
        ledger: row
            .opt_text("ledger_json")?
            .and_then(|json| scryer_codec::json::from_str(&json).ok())
            .unwrap_or_else(TranscodeLedger::default),
        disc: row
            .opt_text("disc_json")?
            .map(|disc| {
                scryer_codec::json::from_str(&disc).map_err(|error| {
                    repo_err(format!(
                        "transcode job {id} has a disc title that does not decode: {error}"
                    ))
                })
            })
            .transpose()?,
        optical: row
            .opt_text("optical_json")?
            .map(|read| {
                scryer_application::transcoding::jobs::OpticalRead::from_stored(&read).map_err(
                    |error| {
                        repo_err(format!(
                            "transcode job {id} has an optical read that does not decode: {error}"
                        ))
                    },
                )
            })
            .transpose()?,
        source_path: catalog_text("source_path")?,
        source_size: if catalog {
            u64::try_from(row.i64("source_size")?).unwrap_or(0)
        } else {
            row.opt_i64("source_size")?
                .and_then(|size| u64::try_from(size).ok())
                .unwrap_or(0)
        },
        output_path: row.opt_text("output_path")?,
        output_size: row
            .opt_i64("output_size")?
            .and_then(|size| u64::try_from(size).ok()),
        output_blake3: row.opt_text("output_blake3")?,
        reason: row
            .opt_text("reason")?
            .as_deref()
            .map(StoredTranscodeReason::parse),
        reason_facts: facts_from_stored(row.opt_text("reason_facts_json")?.as_deref()),
        detail: row.opt_text("detail")?,
        failure: row
            .opt_text("failure_pass_end")?
            .map(|pass_end| -> AppResult<TranscodeJobFailure> {
                Ok(TranscodeJobFailure {
                    pass_end: StoredReason::parse(&pass_end),
                    exit_code: row
                        .opt_i64("failure_exit_code")?
                        .and_then(|code| i32::try_from(code).ok()),
                })
            })
            .transpose()?,
        job_run_id: row.opt_text("job_run_id")?,
        queued_by: row.opt_text("queued_by")?,
        queued_at: row.timestamp("queued_at")?,
        started_at: row.opt_timestamp("started_at")?,
        updated_at: row.timestamp("updated_at")?,
        finished_at: row.opt_timestamp("finished_at")?,
        // A token outside the known choices reads as no choice, which keeps
        // the source unless the quality profile says otherwise.
        original: row
            .opt_text("original_choice")?
            .as_deref()
            .and_then(TranscodeOriginal::from_stored),
        started_by: started_by(row)?,
        started_by_ref_id: row.opt_text("started_by_ref_id")?,
        placement_settle: row.bool("placement_settle")?,
        id,
    })
}

#[cfg(test)]
mod tests;
