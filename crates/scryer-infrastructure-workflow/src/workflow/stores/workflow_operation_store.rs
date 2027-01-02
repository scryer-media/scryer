use super::*;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, JobKey, JobRunProgress, JobRunRecord, JobRunRepository, JobRunStatus,
    LifecycleSearchJobRunCreation, WorkflowOperationInfo, WorkflowOperationRepository,
};
use scryer_domain::{LifecycleActionJobReceipt, LifecycleActionJobReceiptState};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};
use scryer_application::transcoding::jobs::facts_to_stored;

#[derive(Clone)]
pub struct WorkflowOperationStore {
    datastore: StoreDatastore,
    encryption_key: std::sync::Arc<std::sync::RwLock<Option<crate::encryption::EncryptionKey>>>,
}

impl WorkflowOperationStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self {
            datastore,
            encryption_key: Default::default(),
        }
    }

    /// The startup reconcile with the spared ids bound at most `chunk` to a
    /// statement, so a test reaches the long-list path with a short list.
    pub async fn reconcile_interrupted_job_runs_in_chunks(
        &self,
        excluded_run_ids: &[String],
        chunk: usize,
    ) -> AppResult<u64> {
        reconcile_interrupted_job_runs_in_chunks(&self.datastore, excluded_run_ids, chunk).await
    }

    pub fn with_encryption_key(
        mut self,
        key: std::sync::Arc<std::sync::RwLock<Option<crate::encryption::EncryptionKey>>>,
    ) -> Self {
        self.encryption_key = key;
        self
    }
}

#[async_trait]
impl WorkflowOperationRepository for WorkflowOperationStore {
    async fn create_workflow_operation(
        &self,
        operation_type: String,
        status: String,
        actor_user_id: Option<String>,
        progress_json: Option<String>,
        started_at: Option<String>,
        completed_at: Option<String>,
    ) -> AppResult<WorkflowOperationInfo> {
        let record = create_workflow_operation(
            &self.datastore,
            NewWorkflowOperation {
                operation_type,
                status,
                job_key: None,
                trigger_source: None,
                actor_user_id,
                progress_json,
                summary_json: None,
                summary_text: None,
                error_text: None,
                started_at,
                completed_at,
                activity: Default::default(),
            },
        )
        .await?;
        Ok(workflow_operation_info(record))
    }
}

fn new_job_run_operation(run: &JobRunRecord) -> NewWorkflowOperation {
    NewWorkflowOperation {
        operation_type: run.operation_type.clone(),
        status: run.status.as_str().to_string(),
        job_key: Some(run.job_key.as_str().to_string()),
        trigger_source: Some(run.trigger_source.as_str().to_string()),
        actor_user_id: run.actor_user_id.clone(),
        progress_json: run.progress_json.clone(),
        summary_json: run.summary_json.clone(),
        summary_text: run.summary_text.clone(),
        error_text: run.error_text.clone(),
        started_at: Some(run.started_at.to_rfc3339()),
        completed_at: run.completed_at.map(|value| value.to_rfc3339()),
        activity: run.activity.clone(),
    }
}

/// The tests of the failed runs of `job_keys` nobody dismissed, and their
/// arguments.
///
/// The status and dismissal tests are literal, so a statement with them
/// matches the partial index of undismissed failures, which is walked in
/// start-time order. The job and owner tests are expressions, so their own
/// indexes do not compete with it.
fn undismissed_failures(job_keys: &[JobKey], actor_user_id: Option<&str>) -> (String, Vec<SqlArg>) {
    let mut tests = format!(
        "job_key IS NOT NULL AND status = 'failed' AND dismissed_at IS NULL
           AND (job_key || '') IN ({})",
        vec!["{}"; job_keys.len()].join(", ")
    );
    let mut args: Vec<SqlArg> = job_keys
        .iter()
        .map(|key| SqlArg::Text(key.as_str().to_owned()))
        .collect();
    if let Some(actor_user_id) = actor_user_id {
        tests.push_str(" AND (actor_user_id || '') = {}");
        args.push(SqlArg::Text(actor_user_id.to_owned()));
    }
    (tests, args)
}

#[async_trait]
impl JobRunRepository for WorkflowOperationStore {
    async fn accept_private_job(
        &self,
        run: &JobRunRecord,
        request_key: &str,
        input: &str,
    ) -> AppResult<(JobRunRecord, bool)> {
        let key = crate::config_store::current_encryption_key(&self.encryption_key)?;
        let encrypted =
            crate::config_store::encrypt_value(key.as_ref(), input, "job private input", true)?;
        let run = run.clone();
        let request_key = request_key.to_owned();
        SqlRuntime::run_in_transaction(&self.datastore, "accept_private_job", move |tx| {
            let run = run.clone(); let request_key = request_key.clone(); let encrypted = encrypted.clone();
            Box::pin(async move {
                let inserted = SqlRuntime::execute(SqlExec::Tx(tx),
                    "INSERT INTO workflow_private_inputs (run_id, actor_user_id, request_key, input_encrypted) VALUES ({}, {}, {}, {}) ON CONFLICT (actor_user_id, request_key) DO NOTHING",
                    &[SqlArg::Text(run.id.clone()), SqlArg::OptText(run.actor_user_id.clone()), SqlArg::Text(request_key.clone()), SqlArg::Text(encrypted)]).await?;
                if inserted == 0 {
                    let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx), "SELECT run_id FROM workflow_private_inputs WHERE actor_user_id = {} AND request_key = {}",
                        &[SqlArg::OptText(run.actor_user_id.clone()), SqlArg::Text(request_key)]).await?.ok_or_else(|| AppError::Repository("private job receipt missing".into()))?;
                    let record = fetch_optional_workflow_operation(SqlExec::Tx(tx), &row.text("run_id")?).await?.ok_or_else(|| AppError::Repository("private job missing".into()))?;
                    return Ok((job_run_record_from_workflow(record)?, false));
                }
                let progress_json = json_arg_for_tx(tx, run.progress_json.as_deref())?;
                // A new private job has no outcome yet.
                let summary_json = json_arg_for_tx(tx, None)?;
                insert_workflow_operation_tx(tx, WorkflowOperationInsert {
                    id: run.id.clone(),
                    operation_type: run.operation_type.clone(),
                    status: run.status.as_str().into(),
                    job_key: Some(run.job_key.as_str().into()),
                    trigger_source: Some(run.trigger_source.as_str().into()),
                    actor_user_id: run.actor_user_id.clone(),
                    progress_json,
                    summary_json,
                    summary_text: None,
                    error_text: None,
                    started_at: SqlArg::Timestamp(run.started_at),
                    completed_at: SqlArg::OptTimestamp(None),
                    created_at: SqlArg::Timestamp(run.created_at),
                    updated_at: SqlArg::Timestamp(run.updated_at),
                    activity: run.activity.clone(),
                }).await?;
                Ok((run, true))
            })
        }).await
    }

    async fn private_job_input(&self, run_id: &str, actor_id: &str) -> AppResult<Option<String>> {
        let key = crate::config_store::current_encryption_key(&self.encryption_key)?;
        SqlRuntime::fetch_optional(self.datastore.read_exec(), "SELECT input_encrypted FROM workflow_private_inputs WHERE run_id = {} AND actor_user_id = {} AND input_encrypted IS NOT NULL", &[SqlArg::Text(run_id.into()), SqlArg::Text(actor_id.into())]).await?
            .map(|row| crate::config_store::decrypt_value(key.as_ref(), row.text("input_encrypted")?, "job private input", true)).transpose()
    }

    async fn update_private_job_input(
        &self,
        run_id: &str,
        actor_id: &str,
        input: &str,
    ) -> AppResult<()> {
        let key = crate::config_store::current_encryption_key(&self.encryption_key)?;
        let encrypted =
            crate::config_store::encrypt_value(key.as_ref(), input, "job private input", true)?;
        let count = SqlRuntime::execute_write(&self.datastore, "update_private_job_input", "UPDATE workflow_private_inputs SET input_encrypted = {} WHERE run_id = {} AND actor_user_id = {} AND input_encrypted IS NOT NULL", vec![SqlArg::Text(encrypted), SqlArg::Text(run_id.into()), SqlArg::Text(actor_id.into())]).await?;
        if count != 1 {
            return Err(AppError::Repository("private job input unavailable".into()));
        }
        Ok(())
    }

    async fn purge_private_job_input(&self, run_id: &str) -> AppResult<()> {
        // The receipt row stays so a replayed request key still finds its run.
        SqlRuntime::execute_write(
            &self.datastore,
            "purge_private_job_input",
            "UPDATE workflow_private_inputs SET input_encrypted = NULL WHERE run_id = {} AND input_encrypted IS NOT NULL",
            vec![SqlArg::Text(run_id.into())],
        )
        .await?;
        Ok(())
    }

    async fn create_job_run(&self, run: &JobRunRecord) -> AppResult<JobRunRecord> {
        // The run keeps the id it was registered with.
        let record = create_workflow_operations(
            &self.datastore,
            vec![(run.id.clone(), new_job_run_operation(run))],
        )
        .await?
        .pop()
        .ok_or_else(|| AppError::Repository("failed to reload job run".into()))?;
        job_run_record_from_workflow(record)
    }

    async fn create_job_runs(&self, runs: &[JobRunRecord]) -> AppResult<Vec<JobRunRecord>> {
        let operations = runs
            .iter()
            .map(|run| (run.id.clone(), new_job_run_operation(run)))
            .collect();
        create_workflow_operations(&self.datastore, operations)
            .await?
            .into_iter()
            .map(job_run_record_from_workflow)
            .collect()
    }

    async fn list_unresolved_private_jobs(&self, job_key: JobKey) -> AppResult<Vec<JobRunRecord>> {
        SqlRuntime::fetch_all(self.datastore.read_exec(), "SELECT workflow_operations.* FROM workflow_operations INNER JOIN workflow_private_inputs ON workflow_operations.id = workflow_private_inputs.run_id WHERE job_key = {} AND status != 'completed' AND workflow_private_inputs.input_encrypted IS NOT NULL ORDER BY started_at ASC LIMIT 1000", &[SqlArg::Text(job_key.as_str().into())]).await?.into_iter().map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow)).collect()
    }

    async fn find_private_job(
        &self,
        actor_id: &str,
        request_key: &str,
    ) -> AppResult<Option<JobRunRecord>> {
        SqlRuntime::fetch_optional(self.datastore.read_exec(), "SELECT workflow_operations.* FROM workflow_operations INNER JOIN workflow_private_inputs ON workflow_operations.id = workflow_private_inputs.run_id WHERE workflow_private_inputs.actor_user_id = {} AND request_key = {}", &[SqlArg::Text(actor_id.into()), SqlArg::Text(request_key.into())]).await?.map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow)).transpose()
    }

    async fn create_lifecycle_search_job_run(
        &self,
        run: &JobRunRecord,
        receipt: &LifecycleActionJobReceipt,
    ) -> AppResult<LifecycleSearchJobRunCreation> {
        receipt
            .validate_schema()
            .map_err(|error| AppError::Validation(error.to_string()))?;
        if receipt.state != LifecycleActionJobReceiptState::Accepted
            || receipt.job_run_id.as_deref() != Some(run.id.as_str())
            || run.job_key != JobKey::AcquisitionSearch
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::WorkflowStoreReason::AcquisitionReceiptRequired,
                "lifecycle Search requires an accepted receipt for its acquisition job run",
            ));
        }

        let run = run.clone();
        let receipt = receipt.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_lifecycle_search_job_run",
            move |tx| {
                let run = run.clone();
                let receipt = receipt.clone();
                Box::pin(async move {
                    if let Some(existing) = find_accepted_lifecycle_search_receipt(tx, &receipt)
                        .await?
                    {
                        return Ok(LifecycleSearchJobRunCreation::Existing { receipt: existing });
                    }
                    if let Some(existing) = find_lifecycle_search_receipt_for_attempt(tx, &receipt)
                        .await?
                    {
                        return Ok(LifecycleSearchJobRunCreation::Existing { receipt: existing });
                    }

                    let inserted = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO lifecycle_action_job_receipts
                         (candidate_id, match_generation, revision_number, step_id, dispatch_attempt,
                          schema_version, logical_request_key, request_hash, job_run_id, state,
                          reconciliation_evidence_json, created_at, updated_at)
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
                         ON CONFLICT DO NOTHING",
                        &lifecycle_search_receipt_args(&receipt),
                    )
                    .await?;
                    if inserted != 1 {
                        let existing = find_accepted_lifecycle_search_receipt(tx, &receipt)
                            .await?
                            .or(find_lifecycle_search_receipt_for_attempt(tx, &receipt).await?)
                            .ok_or_else(|| {
                                AppError::Repository(
                                    "lifecycle Search receipt insert raced without a durable winner".into(),
                                )
                            })?;
                        return Ok(LifecycleSearchJobRunCreation::Existing { receipt: existing });
                    }

                    let progress_json = json_arg_for_tx(tx, run.progress_json.as_deref())?;
                    let summary_json = json_arg_for_tx(tx, run.summary_json.as_deref())?;
                    insert_workflow_operation_tx(
                        tx,
                        WorkflowOperationInsert {
                            id: run.id.clone(),
                            operation_type: run.operation_type.clone(),
                            status: run.status.as_str().to_string(),
                            job_key: Some(run.job_key.as_str().to_string()),
                            trigger_source: Some(run.trigger_source.as_str().to_string()),
                            actor_user_id: run.actor_user_id.clone(),
                            progress_json,
                            summary_json,
                            summary_text: run.summary_text.clone(),
                            error_text: run.error_text.clone(),
                            started_at: SqlArg::Timestamp(run.started_at),
                            completed_at: SqlArg::OptTimestamp(run.completed_at),
                            created_at: SqlArg::Timestamp(run.created_at),
                            updated_at: SqlArg::Timestamp(run.updated_at),
                            activity: run.activity.clone(),
                        },
                    )
                    .await?;
                    let run = fetch_optional_workflow_operation(SqlExec::Tx(tx), &run.id)
                        .await?
                        .ok_or_else(|| {
                            AppError::Repository(
                                "failed to reload atomic lifecycle Search job run".into(),
                            )
                        })?;
                    Ok(LifecycleSearchJobRunCreation::Created {
                        run: Box::new(job_run_record_from_workflow(run)?),
                        receipt,
                    })
                })
            },
        )
        .await
    }

    async fn update_job_run(&self, run: &JobRunRecord) -> AppResult<JobRunRecord> {
        let id = run.id.clone();
        let status = run.status.as_str().to_string();
        let progress_json = run.progress_json.clone();
        let summary_json = run.summary_json.clone();
        let summary_text = run.summary_text.clone();
        let error_text = run.error_text.clone();
        let completed_at = run.completed_at.map(|value| value.to_rfc3339());
        let outcome_reason = run.activity.outcome_reason.clone();
        let outcome_facts = facts_to_stored(&run.activity.outcome_facts);
        let transcode_job_id = run.activity.transcode_job_id.clone();
        // A write without typed progress leaves the stored progress alone, so
        // a job's own write never clears what its handle recorded.
        let progress = (!run.activity.progress.is_empty()).then(|| run.activity.progress.clone());
        let record = SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_job_workflow_operation",
            move |tx| {
                let id = id.clone();
                let status = status.clone();
                let progress_json = progress_json.clone();
                let summary_json = summary_json.clone();
                let summary_text = summary_text.clone();
                let error_text = error_text.clone();
                let completed_at = completed_at.clone();
                let outcome_reason = outcome_reason.clone();
                let outcome_facts = outcome_facts.clone();
                let transcode_job_id = transcode_job_id.clone();
                let progress = progress.clone();
                Box::pin(async move {
                    let now = Utc::now();
                    let progress_arg = json_arg_for_tx(tx, progress_json.as_deref())?;
                    let summary_arg = json_arg_for_tx(tx, summary_json.as_deref())?;
                    // A paused or cancelling run stays so until its control or
                    // its end moves it; a job's own progress write does not.
                    let mut sql = String::from(
                        "UPDATE workflow_operations
                         SET status = CASE
                                 WHEN status IN ('paused', 'cancelling')
                                  AND {} IN ('queued', 'discovering', 'running')
                                 THEN status ELSE {} END,
                             progress_json = {},
                             summary_json = {},
                             summary_text = {},
                             error_text = {},
                             completed_at = {},
                             outcome_reason = {},
                             outcome_facts_json = {},
                             transcode_job_id = COALESCE({}, transcode_job_id),
                             updated_at = {}",
                    );
                    let mut args = vec![
                        SqlArg::Text(status.clone()),
                        SqlArg::Text(status),
                        progress_arg,
                        summary_arg,
                        SqlArg::OptText(summary_text),
                        SqlArg::OptText(error_text),
                        opt_timestamp_arg(completed_at.as_deref()),
                        SqlArg::OptText(outcome_reason),
                        SqlArg::OptText(outcome_facts),
                        SqlArg::OptText(transcode_job_id),
                        SqlArg::Timestamp(now),
                    ];
                    if let Some(progress) = progress {
                        sql.push_str(PROGRESS_SET_SQL);
                        args.extend(progress_args(progress));
                    }
                    sql.push_str(" WHERE id = {}");
                    args.push(SqlArg::Text(id.clone()));
                    SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
                    fetch_optional_workflow_operation(SqlExec::Tx(tx), &id)
                        .await?
                        .ok_or_else(|| {
                            AppError::not_found_reason(
                                crate::error_reasons::WorkflowStoreReason::OperationNotFound,
                                format!("workflow operation {id}"),
                            )
                        })
                })
            },
        )
        .await?;
        job_run_record_from_workflow(record)
    }

    async fn get_job_run(&self, run_id: &str) -> AppResult<Option<JobRunRecord>> {
        fetch_optional_workflow_operation(self.datastore.read_exec(), run_id)
            .await?
            .map(job_run_record_from_workflow)
            .transpose()
    }

    async fn list_job_runs(
        &self,
        job_key: Option<JobKey>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        let limit = limit as i64;
        let (sql, args) = if let Some(job_key) = job_key {
            (
                "SELECT * FROM workflow_operations WHERE job_key = {} ORDER BY started_at DESC LIMIT {}",
                vec![
                    SqlArg::Text(job_key.as_str().to_string()),
                    SqlArg::I64(limit),
                ],
            )
        } else {
            (
                "SELECT * FROM workflow_operations WHERE job_key IS NOT NULL ORDER BY started_at DESC LIMIT {}",
                vec![SqlArg::I64(limit)],
            )
        };
        SqlRuntime::fetch_all(self.datastore.read_exec(), sql, &args)
            .await?
            .into_iter()
            .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
            .collect()
    }

    async fn list_job_runs_for_actor(
        &self,
        job_key: Option<JobKey>,
        actor_user_id: &str,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        let limit = limit as i64;
        let (sql, args) = if let Some(job_key) = job_key {
            (
                "SELECT * FROM workflow_operations WHERE job_key = {} AND actor_user_id = {} ORDER BY started_at DESC LIMIT {}",
                vec![
                    SqlArg::Text(job_key.as_str().to_string()),
                    SqlArg::Text(actor_user_id.to_string()),
                    SqlArg::I64(limit),
                ],
            )
        } else {
            (
                "SELECT * FROM workflow_operations WHERE job_key IS NOT NULL AND actor_user_id = {} ORDER BY started_at DESC LIMIT {}",
                vec![SqlArg::Text(actor_user_id.to_string()), SqlArg::I64(limit)],
            )
        };
        SqlRuntime::fetch_all(self.datastore.read_exec(), sql, &args)
            .await?
            .into_iter()
            .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
            .collect()
    }

    async fn list_job_runs_by_operation_type(
        &self,
        job_key: JobKey,
        operation_type: &str,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT * FROM workflow_operations
             WHERE job_key = {} AND operation_type = {}
             ORDER BY started_at DESC, id DESC LIMIT {}",
            &[
                SqlArg::Text(job_key.as_str().to_string()),
                SqlArg::Text(operation_type.to_string()),
                SqlArg::I64(limit as i64),
            ],
        )
        .await?
        .into_iter()
        .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
        .collect()
    }

    async fn list_job_runs_by_operation_type_before(
        &self,
        job_key: JobKey,
        operation_type: &str,
        before: Option<(chrono::DateTime<chrono::Utc>, String)>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        let mut sql =
            "SELECT * FROM workflow_operations WHERE job_key = {} AND operation_type = {}"
                .to_owned();
        let mut args = vec![
            SqlArg::Text(job_key.as_str().to_owned()),
            SqlArg::Text(operation_type.to_owned()),
        ];
        if let Some((started_at, id)) = before {
            sql.push_str(" AND (started_at < {} OR (started_at = {} AND id < {}))");
            args.extend([
                SqlArg::Timestamp(started_at),
                SqlArg::Timestamp(started_at),
                SqlArg::Text(id),
            ]);
        }
        sql.push_str(" ORDER BY started_at DESC, id DESC LIMIT {}");
        args.push(SqlArg::I64(limit.min(i64::MAX as usize) as i64));
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .into_iter()
            .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
            .collect()
    }

    async fn list_job_run_history(
        &self,
        filter: &scryer_application::JobRunHistoryFilter,
        before: Option<(chrono::DateTime<chrono::Utc>, String)>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        // The page must come from an index walked in start-time order, so the
        // LIMIT bounds the read. A single job_key, status or trigger_source
        // has an index led by its column and ordered by start time, on both
        // engines (Postgres has the job_key and status ones from its
        // baseline); the id tie-break only sorts rows that share a start
        // time. Several
        // values of one column would need a sort of every match, so those
        // terms are written so no index serves them and they filter the walk
        // instead; with nothing else, that walk is the partial index of job
        // runs by start time.
        fn push_one_of(sql: &mut String, args: &mut Vec<SqlArg>, column: &str, values: &[&str]) {
            match values {
                [] => {}
                [value] => {
                    sql.push_str(&format!(" AND {column} = {{}}"));
                    args.push(SqlArg::Text((*value).to_owned()));
                }
                _ => {
                    sql.push_str(&format!(" AND ({column} || '') IN ("));
                    sql.push_str(&vec!["{}"; values.len()].join(", "));
                    sql.push(')');
                    args.extend(values.iter().map(|value| SqlArg::Text((*value).to_owned())));
                }
            }
        }
        let mut sql = "SELECT * FROM workflow_operations WHERE job_key IS NOT NULL".to_owned();
        let mut args = Vec::new();
        if let Some(job_key) = filter.job_key {
            sql.push_str(" AND job_key = {}");
            args.push(SqlArg::Text(job_key.as_str().to_owned()));
        }
        let statuses: Vec<&str> = filter
            .statuses
            .iter()
            .map(|status| status.as_str())
            .collect();
        push_one_of(&mut sql, &mut args, "status", &statuses);
        let sources: Vec<&str> = filter
            .trigger_sources
            .iter()
            .map(|source| source.as_str())
            .collect();
        push_one_of(&mut sql, &mut args, "trigger_source", &sources);
        if filter.excludes_service_passes() {
            // Written like the several-value terms above: it filters the
            // start-time walk and never picks an index of its own.
            let passes: Vec<JobKey> = JobKey::service_passes().collect();
            sql.push_str(" AND (job_key || '') NOT IN (");
            sql.push_str(&vec!["{}"; passes.len()].join(", "));
            sql.push(')');
            args.extend(
                passes
                    .iter()
                    .map(|key| SqlArg::Text(key.as_str().to_owned())),
            );
        }
        if let Some((started_at, id)) = before {
            sql.push_str(" AND (started_at < {} OR (started_at = {} AND id < {}))");
            args.extend([
                SqlArg::Timestamp(started_at),
                SqlArg::Timestamp(started_at),
                SqlArg::Text(id),
            ]);
        }
        sql.push_str(" ORDER BY started_at DESC, id DESC LIMIT {}");
        args.push(SqlArg::I64(limit.min(i64::MAX as usize) as i64));
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .into_iter()
            .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
            .collect()
    }

    async fn list_undismissed_failed_job_runs(
        &self,
        job_keys: &[JobKey],
        actor_user_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<JobRunRecord>> {
        if job_keys.is_empty() {
            return Ok(Vec::new());
        }
        let (tests, mut args) = undismissed_failures(job_keys, actor_user_id);
        let mut sql = format!("SELECT * FROM workflow_operations WHERE {tests}");
        sql.push_str(" ORDER BY started_at DESC, id DESC LIMIT {}");
        args.push(SqlArg::I64(limit.min(i64::MAX as usize) as i64));
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .into_iter()
            .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
            .collect()
    }

    async fn count_undismissed_failed_job_runs(
        &self,
        job_keys: &[JobKey],
        actor_user_id: Option<&str>,
    ) -> AppResult<u64> {
        if job_keys.is_empty() {
            return Ok(0);
        }
        let (tests, args) = undismissed_failures(job_keys, actor_user_id);
        let sql = format!(
            "SELECT CAST(COUNT(*) AS BIGINT) AS failures FROM workflow_operations WHERE {tests}"
        );
        let failures = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .first()
            .map(|row| row.i64("failures"))
            .transpose()?
            .unwrap_or(0);
        Ok(u64::try_from(failures).unwrap_or(0))
    }

    async fn dismiss_failed_job_runs(
        &self,
        run_ids: &[String],
        actor_user_id: Option<&str>,
    ) -> AppResult<u64> {
        let now = Utc::now();
        let mut dismissed = 0;
        for chunk in run_ids.chunks(DISMISS_CHUNK) {
            let mut sql = format!(
                "UPDATE workflow_operations SET dismissed_at = {{}}
                 WHERE id IN ({}) AND job_key IS NOT NULL
                   AND status = 'failed' AND dismissed_at IS NULL",
                vec!["{}"; chunk.len()].join(", ")
            );
            let mut args = vec![SqlArg::Timestamp(now)];
            args.extend(chunk.iter().map(|id| SqlArg::Text(id.clone())));
            if let Some(actor_user_id) = actor_user_id {
                sql.push_str(" AND actor_user_id = {}");
                args.push(SqlArg::Text(actor_user_id.to_owned()));
            }
            dismissed +=
                SqlRuntime::execute_write(&self.datastore, "dismiss_failed_job_runs", &sql, args)
                    .await?;
        }
        Ok(dismissed)
    }

    async fn list_latest_job_run_per_operation_type(
        &self,
        job_key: JobKey,
    ) -> AppResult<Vec<JobRunRecord>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT * FROM (
                 SELECT workflow_operations.*,
                        ROW_NUMBER() OVER (
                            PARTITION BY operation_type
                            ORDER BY started_at DESC, id DESC
                        ) AS operation_rank
                 FROM workflow_operations
                 WHERE job_key = {}
             ) ranked
             WHERE operation_rank = 1
             ORDER BY started_at DESC, id DESC",
            &[SqlArg::Text(job_key.as_str().to_string())],
        )
        .await?
        .into_iter()
        .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
        .collect()
    }

    async fn list_latest_job_run_per_job_key(
        &self,
        job_keys: &[JobKey],
    ) -> AppResult<Vec<JobRunRecord>> {
        if job_keys.is_empty() {
            return Ok(Vec::new());
        }
        // Each arm is the single-key `list_job_runs(Some(key), 1)` read with
        // its own ORDER BY and LIMIT; the arm number keeps the keys' order.
        let arms = Vec::from_fn(job_keys.len(), |arm| {
            format!(
                "SELECT {arm} AS latest_arm, newest.* FROM (
                         SELECT * FROM workflow_operations WHERE job_key = {{}}
                         ORDER BY started_at DESC LIMIT 1
                     ) newest"
            )
        })
        .join(" UNION ALL ");
        let sql = format!("SELECT * FROM ({arms}) latest ORDER BY latest_arm");
        let args = job_keys
            .iter()
            .map(|job_key| SqlArg::Text(job_key.as_str().to_string()))
            .collect::<Vec<_>>();
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .into_iter()
            .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
            .collect()
    }

    async fn update_job_run_control_status(
        &self,
        run_id: &str,
        status: JobRunStatus,
    ) -> AppResult<bool> {
        // Once a run is cancelling, no other control status replaces it.
        let keep_cancelling = if status == JobRunStatus::Cancelling {
            ""
        } else {
            " AND status <> 'cancelling'"
        };
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "update_job_run_control_status",
            &format!(
                "UPDATE workflow_operations SET status = {{}}, updated_at = {{}}
                 WHERE id = {{}} AND status IN ({}){keep_cancelling}",
                active_job_run_status_list()
            ),
            vec![
                SqlArg::Text(status.as_str().to_owned()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(run_id.to_owned()),
            ],
        )
        .await?;
        Ok(rows > 0)
    }

    async fn update_job_run_progress(
        &self,
        run_id: &str,
        progress: &JobRunProgress,
    ) -> AppResult<()> {
        let mut args = vec![SqlArg::Timestamp(Utc::now())];
        args.extend(progress_args(progress.clone()));
        args.push(SqlArg::Text(run_id.to_owned()));
        SqlRuntime::execute_write(
            &self.datastore,
            "update_job_run_progress",
            &format!(
                "UPDATE workflow_operations SET updated_at = {{}}{PROGRESS_SET_SQL}
                 WHERE id = {{}} AND status IN ({})",
                active_job_run_status_list()
            ),
            args,
        )
        .await?;
        Ok(())
    }

    async fn list_active_job_runs(&self) -> AppResult<Vec<JobRunRecord>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT * FROM workflow_operations
                 WHERE job_key IS NOT NULL
                   AND status IN ({})
                 ORDER BY started_at ASC",
                active_job_run_status_list()
            ),
            &[],
        )
        .await?
        .into_iter()
        .map(|row| workflow_operation_from_row(&row).and_then(job_run_record_from_workflow))
        .collect()
    }

    async fn reconcile_interrupted_job_runs(&self, excluded_run_ids: &[String]) -> AppResult<u64> {
        reconcile_interrupted_job_runs(&self.datastore, excluded_run_ids).await
    }
}

/// Ids bound by one dismissal statement.
const DISMISS_CHUNK: usize = 500;

/// The typed progress columns, as a `SET` continuation.
const PROGRESS_SET_SQL: &str = ",
                             progress_done = {},
                             progress_total = {},
                             progress_unit = {},
                             progress_rate = {},
                             progress_estimated_finish_at = {},
                             progress_phase = {}";

fn progress_args(progress: JobRunProgress) -> Vec<SqlArg> {
    vec![
        SqlArg::OptI64(progress.done),
        SqlArg::OptI64(progress.total),
        SqlArg::OptText(progress.unit.map(|unit| unit.as_str().to_owned())),
        SqlArg::OptF64(progress.rate),
        SqlArg::OptTimestamp(progress.estimated_finish_at),
        SqlArg::OptText(progress.phase),
    ]
}

fn lifecycle_search_receipt_args(receipt: &LifecycleActionJobReceipt) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(receipt.key.candidate_id.clone()),
        SqlArg::I64(receipt.key.match_generation),
        SqlArg::I64(receipt.key.revision_number),
        SqlArg::Text(receipt.key.step_id.clone()),
        SqlArg::I64(receipt.dispatch_attempt),
        SqlArg::I32(receipt.schema_version as i32),
        SqlArg::Text(receipt.logical_request_key.clone()),
        SqlArg::Text(receipt.request_hash.clone()),
        SqlArg::OptText(receipt.job_run_id.clone()),
        SqlArg::Text(receipt.state.as_storage_str().to_string()),
        SqlArg::Text(receipt.reconciliation_evidence_json.clone()),
        SqlArg::Timestamp(receipt.created_at),
        SqlArg::Timestamp(receipt.updated_at),
    ]
}

async fn find_accepted_lifecycle_search_receipt(
    tx: &mut SqlTx<'_>,
    receipt: &LifecycleActionJobReceipt,
) -> AppResult<Option<LifecycleActionJobReceipt>> {
    SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT candidate_id, match_generation, revision_number, step_id, dispatch_attempt,
                schema_version, logical_request_key, request_hash, job_run_id, state,
                reconciliation_evidence_json, created_at, updated_at
           FROM lifecycle_action_job_receipts
          WHERE candidate_id = {} AND match_generation = {} AND revision_number = {}
            AND step_id = {} AND request_hash = {} AND state IN ('accepted', 'completed')
          ORDER BY created_at ASC, dispatch_attempt ASC
          LIMIT 1",
        &[
            SqlArg::Text(receipt.key.candidate_id.clone()),
            SqlArg::I64(receipt.key.match_generation),
            SqlArg::I64(receipt.key.revision_number),
            SqlArg::Text(receipt.key.step_id.clone()),
            SqlArg::Text(receipt.request_hash.clone()),
        ],
    )
    .await?
    .as_ref()
    .map(lifecycle_search_receipt_from_row)
    .transpose()
}

async fn find_lifecycle_search_receipt_for_attempt(
    tx: &mut SqlTx<'_>,
    receipt: &LifecycleActionJobReceipt,
) -> AppResult<Option<LifecycleActionJobReceipt>> {
    SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT candidate_id, match_generation, revision_number, step_id, dispatch_attempt,
                schema_version, logical_request_key, request_hash, job_run_id, state,
                reconciliation_evidence_json, created_at, updated_at
           FROM lifecycle_action_job_receipts
          WHERE candidate_id = {} AND match_generation = {} AND revision_number = {}
            AND step_id = {} AND dispatch_attempt = {}
          LIMIT 1",
        &[
            SqlArg::Text(receipt.key.candidate_id.clone()),
            SqlArg::I64(receipt.key.match_generation),
            SqlArg::I64(receipt.key.revision_number),
            SqlArg::Text(receipt.key.step_id.clone()),
            SqlArg::I64(receipt.dispatch_attempt),
        ],
    )
    .await?
    .as_ref()
    .map(lifecycle_search_receipt_from_row)
    .transpose()
}

fn lifecycle_search_receipt_from_row(row: &SqlRow) -> AppResult<LifecycleActionJobReceipt> {
    let state =
        LifecycleActionJobReceiptState::parse_storage(&row.text("state")?).ok_or_else(|| {
            AppError::Repository("lifecycle Search receipt has an invalid state".into())
        })?;
    let receipt = LifecycleActionJobReceipt {
        schema_version: row.i32("schema_version")? as u32,
        key: scryer_domain::LifecycleActionStepKey {
            candidate_id: row.text("candidate_id")?,
            match_generation: row.i64("match_generation")?,
            revision_number: row.i64("revision_number")?,
            step_id: row.text("step_id")?,
        },
        dispatch_attempt: row.i64("dispatch_attempt")?,
        logical_request_key: row.text("logical_request_key")?,
        request_hash: row.text("request_hash")?,
        job_run_id: row.opt_text("job_run_id")?,
        state,
        reconciliation_evidence_json: row.text("reconciliation_evidence_json")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    };
    receipt
        .validate_schema()
        .map_err(|error| AppError::Repository(error.to_string()))?;
    Ok(receipt)
}
