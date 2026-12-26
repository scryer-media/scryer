//! User-defined scheduled scripts run as jobs ("custom jobs").
//!
//! Every scheduled script shares [`JobKey::CustomJob`]; its runs are told
//! apart by the operation type `custom_job:<script id>`. The in-memory
//! schedule lives in [`crate::scripts::scheduler`]; this module starts runs
//! for it and executes them.

use super::*;
use crate::import::post_processing::{script_run_record, script_source};
use crate::scripts::runner::{
    SCRIPT_TERMINATE_GRACE, ScriptExecution, ScriptInvocation, ScriptOutcome,
    run_script_cancellable,
};
use crate::scripts::scheduler::{
    CustomJobDispatcher, CustomJobSource, CustomJobTarget, DueCustomJob, ScheduledLifecycleRule,
    run_custom_job_scheduler,
};
use async_trait::async_trait;
use scryer_domain::{
    ExecutionMode, PostProcessingScript, PostProcessingScriptRun, ScriptRunStatus, ScriptTrigger,
};
use std::time::Duration;

/// `SCRYER_EVENT` for a scheduled script.
const CUSTOM_JOB_EVENT: &str = "scheduled_job";

fn ensure_runnable_custom_job(script: &PostProcessingScript) -> AppResult<()> {
    if script.trigger != ScriptTrigger::Schedule {
        return Err(AppError::validation_refused(
            crate::error_reasons::jobs::SCRIPT_NOT_SCHEDULED_SCRIPT,
            format!("script \"{}\" is not a scheduled script", script.name),
        ));
    }
    if !script.is_effective() {
        return Err(AppError::validation_refused(
            crate::error_reasons::jobs::SCHEDULED_SCRIPT_DISABLED,
            format!("scheduled script \"{}\" is disabled", script.name),
        ));
    }
    Ok(())
}

/// `SCRYER_TRIGGER_SOURCE` for a run.
fn custom_job_trigger_label(trigger_source: JobTriggerSource) -> &'static str {
    match trigger_source {
        JobTriggerSource::Manual => "manual",
        JobTriggerSource::ScheduledStartup => "startup",
        JobTriggerSource::ScheduledInterval
        | JobTriggerSource::ScheduledDaily
        | JobTriggerSource::SystemInternal => "schedule",
        JobTriggerSource::Rule => "rule",
        JobTriggerSource::QualityProfile => "quality_profile",
    }
}

fn custom_job_schedule_info(entry: &crate::scripts::scheduler::CustomJobEntry) -> JobScheduleInfo {
    use scryer_domain::ScriptSchedule;
    let (kind, interval_seconds) = match &entry.schedule {
        ScriptSchedule::Manual => (JobScheduleKind::Manual, None),
        ScriptSchedule::Interval { every_seconds } => (
            if entry.run_on_startup {
                JobScheduleKind::StartupAndInterval
            } else {
                JobScheduleKind::Interval
            },
            Some(*every_seconds),
        ),
        ScriptSchedule::Daily { .. } => (JobScheduleKind::DailyAtTime, None),
        ScriptSchedule::Weekly { .. } => (JobScheduleKind::WeeklyAtTime, None),
        ScriptSchedule::Cron { .. } => (JobScheduleKind::Cron, None),
    };
    JobScheduleInfo {
        kind,
        description: entry.schedule_description.clone(),
        interval_seconds,
        initial_delay_seconds: None,
        basis: None,
        window: None,
        host_clock: None,
        next_run_at: entry.next_run_at(),
        last_idle_check_at: None,
        error_reason: entry.schedule_error.map(|reason| reason.code().to_string()),
    }
}

fn custom_job_summary_text(outcome: &ScriptOutcome) -> String {
    match outcome {
        ScriptOutcome::Exited {
            code: Some(code), ..
        } => format!("Exited with code {code}"),
        ScriptOutcome::Exited { code: None, .. } => "Exited without a code".to_string(),
        ScriptOutcome::TimedOut => "Timed out".to_string(),
        ScriptOutcome::Cancelled => "Stopped at shutdown".to_string(),
        ScriptOutcome::SpawnFailed { reason } => format!("Failed to start: {reason}"),
        ScriptOutcome::IoError { reason } => format!("I/O error: {reason}"),
    }
}

impl AppUseCase {
    /// Reload the in-memory schedule from the script store. Called when a
    /// scheduled script is created, updated, toggled or deleted. A failed
    /// reload leaves the scheduler retrying it.
    pub(crate) async fn reload_custom_job_schedule(&self) -> AppResult<()> {
        self.runtime
            .jobs
            .custom_job_scheduler
            .reload_from(self)
            .await
    }

    /// Fail script runs a previous process left running, such as a
    /// fire-and-forget scheduled script cut off by a restart. Call once at
    /// startup, before the scheduler starts.
    pub async fn reconcile_interrupted_script_runs(&self) -> AppResult<u64> {
        let reconciled = self
            .services
            .customization
            .pp_scripts
            .reconcile_interrupted_runs()
            .await?;
        if reconciled > 0 {
            warn!(
                reconciled,
                "failed script runs left running by a previous process"
            );
        }
        Ok(reconciled)
    }

    /// One job definition per enabled scheduled script, read from the
    /// in-memory schedule.
    pub(super) fn custom_job_definitions(&self) -> Vec<JobDefinition> {
        self.runtime
            .jobs
            .custom_job_scheduler
            .entries()
            .into_iter()
            .map(|entry| {
                let mut definition = JobDefinition::from_key(JobKey::CustomJob, None);
                definition.custom_job_id = Some(entry.script_id.clone());
                definition.display_name = entry.name.clone();
                if !entry.description.trim().is_empty() {
                    definition.description = entry.description.clone();
                }
                definition.schedule = custom_job_schedule_info(&entry);
                definition
            })
            .collect()
    }

    /// Start a run of a scheduled script now.
    pub async fn trigger_custom_job(&self, actor: &User, script_id: &str) -> AppResult<JobRun> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let script = self
            .services
            .customization
            .pp_scripts
            .get_script(script_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::jobs::SCRIPT_NOT_FOUND,
                    format!("script {script_id} not found"),
                )
            })?;
        ensure_runnable_custom_job(&script)?;
        self.start_custom_job_run(
            &script.id,
            script.execution_mode,
            JobTriggerSource::Manual,
            Some(actor),
        )
        .await?
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::jobs::ALREADY_RUNNING,
                format!("\"{}\" is already running", script.name),
            )
        })
    }

    /// Runs of one scheduled script, newest first.
    pub async fn list_custom_job_runs(
        &self,
        actor: &User,
        script_id: &str,
        limit: usize,
    ) -> AppResult<Vec<JobRun>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let active_by_id = self
            .runtime
            .jobs
            .job_run_tracker
            .list_active()
            .await
            .into_iter()
            .map(|run| (run.id.clone(), run))
            .collect::<HashMap<_, _>>();
        let records = self
            .services
            .events
            .job_runs
            .list_job_runs_by_operation_type(
                JobKey::CustomJob,
                &custom_job_operation_type(script_id),
                limit.max(1),
            )
            .await?;
        let mut runs = records
            .into_iter()
            .map(|record| {
                active_by_id
                    .get(&record.id)
                    .cloned()
                    .unwrap_or_else(|| JobRun::from_record(&record, None))
            })
            .collect::<Vec<_>>();
        self.name_custom_job_runs(&mut runs);
        Ok(runs)
    }

    /// The latest run of each scheduled script, in one read.
    pub(super) async fn latest_custom_job_runs(
        &self,
        active_by_id: &HashMap<String, JobRun>,
    ) -> AppResult<Vec<JobRun>> {
        let records = self
            .services
            .events
            .job_runs
            .list_latest_job_run_per_operation_type(JobKey::CustomJob)
            .await?;
        let mut runs = records
            .into_iter()
            .map(|record| {
                active_by_id
                    .get(&record.id)
                    .cloned()
                    .unwrap_or_else(|| JobRun::from_record(&record, None))
            })
            .collect::<Vec<_>>();
        self.name_custom_job_runs(&mut runs);
        Ok(runs)
    }

    /// Show each run under its script's name where the script is scheduled,
    /// read from the in-memory schedule.
    fn name_custom_job_runs(&self, runs: &mut [JobRun]) {
        let names = self
            .runtime
            .jobs
            .custom_job_scheduler
            .entries()
            .into_iter()
            .map(|entry| (entry.script_id, entry.name))
            .collect::<HashMap<_, _>>();
        for run in runs {
            if let Some(name) = run.custom_job_id().and_then(|id| names.get(id)) {
                run.display_name = name.clone();
            }
        }
    }

    /// Start a run. A blocking script never overlaps itself: a manual start
    /// is refused and a scheduled fire is skipped (`Ok(None)`). A
    /// fire-and-forget script may overlap.
    async fn start_custom_job_run(
        &self,
        script_id: &str,
        execution_mode: ExecutionMode,
        trigger_source: JobTriggerSource,
        actor: Option<&User>,
    ) -> AppResult<Option<JobRun>> {
        let operation_type = custom_job_operation_type(script_id);
        let start_guard = self.runtime.jobs.custom_job_start_lock.lock().await;
        if execution_mode == ExecutionMode::Blocking
            && self
                .runtime
                .jobs
                .job_run_tracker
                .has_active_operation(JobKey::CustomJob, &operation_type)
                .await
        {
            if actor.is_some() {
                return Err(AppError::validation_refused(
                    crate::error_reasons::jobs::SCHEDULED_SCRIPT_ALREADY_RUNNING,
                    "this scheduled script is already running".to_string(),
                ));
            }
            info!(
                script_id,
                trigger_source = trigger_source.as_str(),
                "skipping scheduled script fire: its previous run is still running"
            );
            return Ok(None);
        }
        let (principal, event_actor, log_actor) = match actor {
            Some(actor) => (
                JobExecutionPrincipal::User(actor.clone()),
                DomainEventActor::from(actor),
                actor.clone(),
            ),
            None => (
                JobExecutionPrincipal::System,
                DomainEventActor::system(),
                crate::identity::scryer_caller(),
            ),
        };
        // A child of the script shutdown token, so stopping Scryer still
        // stops the script while a cancel stops only this run.
        let handle = self
            .register_job_run(
                generic_job_registration(
                    JobKey::CustomJob,
                    trigger_source,
                    actor.map(|actor| actor.id.clone()),
                    Some(operation_type),
                    event_actor,
                )
                .cancellation(self.runtime.jobs.script_shutdown.child_token()),
            )
            .await?;
        drop(start_guard);
        let run_payload = self.registered_run_payload(&handle).await;

        let log_span = job_log_span(handle.record(), &log_actor);
        let app = self.clone();
        let script_id = script_id.to_string();
        tokio::spawn(
            async move {
                if let Err(error) = app.run_job_run(handle, principal).await {
                    warn!(script_id = %script_id, error = %error, "scheduled script run failed");
                }
            }
            .instrument(log_span),
        );
        Ok(Some(run_payload))
    }

    /// Job body for a scheduled script. Loads the script row and the
    /// interpreter settings once for this run.
    pub(super) async fn execute_custom_job(
        &self,
        run: &JobRunRecord,
        cancellation: &tokio_util::sync::CancellationToken,
    ) -> AppResult<JobExecutionOutcome> {
        let script_id =
            custom_job_id_from_operation_type(&run.operation_type).ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::jobs::CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT,
                    "custom job run does not name a script".to_string(),
                )
            })?;
        let script = self
            .services
            .customization
            .pp_scripts
            .get_script(script_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::jobs::SCHEDULED_SCRIPT_NO_LONGER_EXISTS,
                    format!("scheduled script {script_id} no longer exists"),
                )
            })?;
        ensure_runnable_custom_job(&script)?;

        let scripts_dir = self.services.config.scripts_dir.clone();
        crate::disk::Disk::process()
            .create_dir(&scripts_dir, crate::disk::Parents::Create)
            .await
            .map_err(|error| {
                AppError::Repository(format!(
                    "could not create scripts directory {}: {error}",
                    scripts_dir.display()
                ))
            })?;

        let trigger = custom_job_trigger_label(run.trigger_source);
        let metadata = json!({
            "event": CUSTOM_JOB_EVENT,
            "job_id": script.id,
            "job_name": script.name,
            "run_id": run.id,
            "trigger_source": trigger,
        });
        let env_json = metadata.to_string();
        let invocation = ScriptInvocation {
            script_id: script.id.clone(),
            source: script_source(&script),
            env: vec![
                ("SCRYER_METADATA".to_string(), env_json.clone()),
                ("SCRYER_EVENT".to_string(), CUSTOM_JOB_EVENT.to_string()),
                ("SCRYER_JOB_ID".to_string(), script.id.clone()),
                ("SCRYER_JOB_NAME".to_string(), script.name.clone()),
                ("SCRYER_RUN_ID".to_string(), run.id.clone()),
                ("SCRYER_TRIGGER_SOURCE".to_string(), trigger.to_string()),
            ],
            cwd: scripts_dir.clone(),
            timeout: Duration::from_secs(script.timeout_secs.max(1) as u64),
            capture_output: true,
            interpreters: self.script_interpreter_config().await,
            materialize_root: scripts_dir,
            terminate_grace: SCRIPT_TERMINATE_GRACE,
        };
        info!(script_id = %script.id, script_name = %script.name, trigger, "running scheduled script");

        let script_run_id = Id::new().0;
        match script.execution_mode {
            ExecutionMode::Blocking => {
                let execution = self
                    .run_script_until_cancelled(invocation, cancellation)
                    .await;
                let outcome = execution.outcome.clone();
                let record =
                    script_run_record(&script, true, &env_json, script_run_id.clone(), execution);
                let summary_text = custom_job_summary_text(&outcome);
                let succeeded = record.status == ScriptRunStatus::Success;
                let summary_json = json!({
                    "exit_code": record.exit_code,
                    "duration_ms": record.duration_ms,
                    "script_run_id": script_run_id,
                })
                .to_string();
                self.services
                    .customization
                    .pp_scripts
                    .record_run(record)
                    .await?;
                let mut outcome = JobExecutionOutcome::new(Some(summary_text), Some(summary_json));
                if !succeeded {
                    outcome.status_override = Some(JobRunStatus::Failed);
                }
                Ok(outcome)
            }
            ExecutionMode::FireAndForget => {
                let started_at = Utc::now().to_rfc3339();
                self.services
                    .customization
                    .pp_scripts
                    .record_run(PostProcessingScriptRun {
                        id: script_run_id.clone(),
                        script_id: script.id.clone(),
                        script_name: script.name.clone(),
                        title_id: None,
                        title_name: None,
                        facet: None,
                        file_path: None,
                        status: ScriptRunStatus::Running,
                        exit_code: None,
                        stdout_tail: None,
                        stderr_tail: None,
                        duration_ms: None,
                        env_payload_json: Some(env_json.clone()),
                        started_at: started_at.clone(),
                        completed_at: None,
                    })
                    .await?;
                let app = self.clone();
                let detached_run_id = script_run_id.clone();
                tokio::spawn(
                    async move {
                        let execution = app.run_script_until_shutdown(invocation).await;
                        let record = PostProcessingScriptRun {
                            started_at,
                            ..script_run_record(
                                &script,
                                true,
                                &env_json,
                                detached_run_id,
                                execution,
                            )
                        };
                        if let Err(error) = app
                            .services
                            .customization
                            .pp_scripts
                            .update_run(record)
                            .await
                        {
                            warn!(
                                script_id = %script.id,
                                error = %error,
                                "failed to record the end of a scheduled script run"
                            );
                        }
                    }
                    .in_current_span(),
                );
                Ok(JobExecutionOutcome::new(
                    Some("Started".to_string()),
                    Some(json!({ "script_run_id": script_run_id }).to_string()),
                ))
            }
        }
    }
}

#[async_trait]
impl CustomJobSource for AppUseCase {
    async fn load_scheduled_scripts(&self) -> AppResult<Vec<PostProcessingScript>> {
        self.services
            .customization
            .pp_scripts
            .list_enabled_scheduled()
            .await
    }

    /// Rules that can run on a schedule, each with what its schedule anchors
    /// on. A rule whose current revision cannot be acted on (saved before
    /// rules declared their actions, or unreadable) is not scheduled: every
    /// fire would only refuse. Three reads in all, whatever the rule count.
    async fn load_scheduled_lifecycle_rules(&self) -> AppResult<Vec<ScheduledLifecycleRule>> {
        let repo = &self.services.customization.lifecycle_rule_sets;
        let rules: Vec<_> = repo
            .list_rule_sets()
            .await?
            .into_iter()
            .filter(|rule| rule.evaluates())
            .collect();
        if rules.is_empty() {
            return Ok(Vec::new());
        }
        let keys: Vec<(String, i64)> = rules
            .iter()
            .map(|rule| (rule.id.clone(), rule.current_revision_number))
            .collect();
        let revisions = repo.get_revisions(&keys).await?;
        let mut loadable = Vec::with_capacity(rules.len());
        for (rule, revision) in rules.into_iter().zip(revisions) {
            let declared = revision.as_ref().map(|revision| {
                crate::lifecycle_rules::LifecycleDeclaredActions::from_persisted_json(
                    &revision.declared_actions_json,
                )
            });
            match declared {
                Some(Ok(Some(_))) => loadable.push(rule),
                Some(Ok(None)) => info!(
                    rule_set_id = %rule.id,
                    reason = crate::error_reasons::lifecycle::RULE_ACTIONS_UNREADABLE,
                    "lifecycle rule is not scheduled until its source is saved again"
                ),
                Some(Err(error)) => warn!(
                    rule_set_id = %rule.id,
                    error = %error,
                    "lifecycle rule is not scheduled: its stored actions are unreadable"
                ),
                None => warn!(
                    rule_set_id = %rule.id,
                    revision = rule.current_revision_number,
                    "lifecycle rule is not scheduled: its current revision is missing"
                ),
            }
        }
        let ids: Vec<String> = loadable.iter().map(|rule| rule.id.clone()).collect();
        let mut anchors = self
            .services
            .customization
            .lifecycle_evaluation
            .rule_schedule_anchors(&ids)
            .await?;
        Ok(loadable
            .into_iter()
            .map(|rule| {
                let anchor = anchors.remove(&rule.id).unwrap_or_default();
                ScheduledLifecycleRule {
                    id: rule.id,
                    name: rule.name,
                    schedule: rule.schedule,
                    last_run_at: anchor.last_run_at,
                    in_flight: anchor.in_flight,
                }
            })
            .collect())
    }
}

#[async_trait]
impl CustomJobDispatcher for AppUseCase {
    async fn dispatch(&self, due: DueCustomJob) {
        if due.target == CustomJobTarget::LifecycleBadgeRollover {
            if self.restore_coordinator().shutdown_workers.is_cancelled()
                || self.restore_coordinator().blocks_application()
            {
                return;
            }
            let app = self.clone();
            self.restore_coordinator().spawn_task(
                async move { app.announce_lifecycle_badge_rollover().await }.in_current_span(),
            );
            return;
        }
        if due.target == CustomJobTarget::LifecycleRule {
            // A restore or shutdown drain has begun: no new rule work starts,
            // and work already running is tracked so the drain waits for it.
            if self.restore_coordinator().shutdown_workers.is_cancelled()
                || self.restore_coordinator().blocks_application()
            {
                info!(rule_set_id = %due.script_id, "background work is stopping; skipping this lifecycle rule fire");
                return;
            }
            let Some(guard) = self
                .runtime
                .jobs
                .custom_job_scheduler
                .begin_lifecycle_rule_fire(&due.script_id)
            else {
                info!(rule_set_id = %due.script_id, "lifecycle rule is still running; skipping this fire");
                return;
            };
            let app = self.clone();
            self.restore_coordinator().spawn_task(
                async move {
                    let _guard = guard;
                    if let Err(error) = app.run_scheduled_lifecycle_rule(&due.script_id).await {
                        warn!(rule_set_id = %due.script_id, error = %error, "scheduled lifecycle rule run failed");
                    }
                }
                .in_current_span(),
            );
            return;
        }
        if let Err(error) = self
            .start_custom_job_run(&due.script_id, due.execution_mode, due.trigger_source, None)
            .await
        {
            warn!(script_id = %due.script_id, error = %error, "could not start scheduled script");
        }
    }
}

/// Run the scheduler for user-defined scheduled scripts until `token` is
/// cancelled. One task serves every script.
pub async fn start_background_custom_job_scheduler(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
) {
    app.runtime
        .jobs
        .service_tracker
        .register(crate::ServiceKey::CustomJobSchedule);
    let scheduler = app.runtime.jobs.custom_job_scheduler.clone();
    scheduler.enable_lifecycle_badge_rollover();
    run_custom_job_scheduler(scheduler, &app, &app, token).await;
    // The scheduler returns only once `token` is cancelled; from here on no
    // script may keep running. The server's shutdown waits for them through
    // `shutdown_scripts`.
    app.runtime.jobs.script_shutdown.cancel();
}

impl AppUseCase {
    /// Run a script until it ends or shutdown cancels it, tracked so
    /// [`Self::shutdown_scripts`] can wait for it.
    pub(crate) async fn run_script_until_shutdown(
        &self,
        invocation: ScriptInvocation,
    ) -> ScriptExecution {
        let shutdown = self.runtime.jobs.script_shutdown.clone();
        self.run_script_until_cancelled(invocation, &shutdown).await
    }

    /// Run a script until it ends or `cancel` fires. Pass the script
    /// shutdown token or a child of it, so stopping Scryer stops the script.
    pub(crate) async fn run_script_until_cancelled(
        &self,
        invocation: ScriptInvocation,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> ScriptExecution {
        self.runtime
            .jobs
            .script_runs
            .track_future(run_script_cancellable(invocation, cancel))
            .await
    }

    /// Stop every running script and wait for the runs to end. Each run
    /// sends SIGTERM, waits [`SCRIPT_TERMINATE_GRACE`] and then kills its
    /// process group, so the wait is bounded a little beyond that grace.
    /// Runs that still have not ended by then are reported and left.
    pub async fn shutdown_scripts(&self) {
        let jobs = &self.runtime.jobs;
        jobs.script_shutdown.cancel();
        jobs.script_runs.close();
        let running = jobs.script_runs.len();
        if running == 0 {
            return;
        }
        info!(running, "waiting for running scripts to stop");
        if tokio::time::timeout(SCRIPT_SHUTDOWN_WAIT, jobs.script_runs.wait())
            .await
            .is_err()
        {
            warn!(
                still_running = jobs.script_runs.len(),
                "scripts did not stop within the shutdown wait"
            );
        }
    }
}

/// How long shutdown waits for script runs after cancelling them: the
/// SIGTERM grace plus time for the kill and output drain to finish.
const SCRIPT_SHUTDOWN_WAIT: Duration =
    SCRIPT_TERMINATE_GRACE.saturating_add(Duration::from_secs(2));
