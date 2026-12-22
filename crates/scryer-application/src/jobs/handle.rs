//! The one way a job run starts: register it, get a handle, report progress
//! through the handle, and end it with a typed outcome.
//!
//! Registration creates the stored row, enters the run in the tracker with
//! its controls, and announces it. The handle owns the run's cancellation
//! token. Progress is held in memory and pushed to subscribers; the store
//! sees it only on a state change and at most once per
//! [`PROGRESS_PERSIST_INTERVAL`]. A handle dropped before its run ended (an
//! early return, a panic) ends the run, so no run is left active by work that
//! is gone.
//!
//! A run registered to be recorded only when it does work
//! ([`JobRunRegistration::recorded_only_with_work`]) is in the tracker from
//! its start, so it shows as active and can be controlled, but its row and its
//! started event are written when it ends. One that found nothing to do ends
//! with [`JobRunHandle::finish_idle`] and writes nothing.

use super::*;
use crate::domain_events::{DomainEventActor, new_job_run_domain_event};
use scryer_domain::{DomainEventPayload, Id, JobRunStartedEventData};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// Least time between two stored progress writes of one run.
pub(crate) const PROGRESS_PERSIST_INTERVAL: Duration = Duration::from_secs(30);

/// Everything a run is registered with.
pub struct JobRunRegistration {
    job_key: JobKey,
    trigger_source: JobTriggerSource,
    event_actor: DomainEventActor,
    operation_type: Option<String>,
    actor_user_id: Option<String>,
    initial_status: Option<JobRunStatus>,
    progress_json: Option<String>,
    summary_json: Option<String>,
    activity: JobRunActivity,
    cancellable: bool,
    hooks: Option<Arc<dyn JobRunControlHooks>>,
    pausable: bool,
    cancellation: Option<CancellationToken>,
    run_id: Option<String>,
    recorded_only_with_work: bool,
}

impl JobRunRegistration {
    pub fn new(
        job_key: JobKey,
        trigger_source: JobTriggerSource,
        event_actor: DomainEventActor,
    ) -> Self {
        Self {
            job_key,
            trigger_source,
            event_actor,
            operation_type: None,
            actor_user_id: None,
            initial_status: None,
            progress_json: None,
            summary_json: None,
            activity: JobRunActivity::default(),
            cancellable: false,
            hooks: None,
            pausable: false,
            cancellation: None,
            run_id: None,
            recorded_only_with_work: false,
        }
    }

    /// Operation type of the stored row; the job key's own name otherwise.
    pub fn operation_type(mut self, operation_type: impl Into<String>) -> Self {
        self.operation_type = Some(operation_type.into());
        self
    }

    /// The user the run belongs to. The owner may control the run.
    pub fn owner(mut self, actor_user_id: Option<String>) -> Self {
        self.actor_user_id = actor_user_id;
        self
    }

    pub fn initial_status(mut self, status: JobRunStatus) -> Self {
        self.initial_status = Some(status);
        self
    }

    pub fn progress_json(mut self, progress_json: Option<String>) -> Self {
        self.progress_json = progress_json;
        self
    }

    pub fn summary_json(mut self, summary_json: Option<String>) -> Self {
        self.summary_json = summary_json;
        self
    }

    /// Trigger reference, subject, where it runs, and starting progress.
    pub fn activity(mut self, activity: JobRunActivity) -> Self {
        self.activity = activity;
        self
    }

    /// The work stops when the handle's token is cancelled.
    pub fn cancellable(mut self) -> Self {
        self.cancellable = true;
        self
    }

    /// Hooks for the parts of cancel the token cannot carry. Declares the
    /// run cancellable.
    pub fn cancel_hooks(mut self, hooks: Arc<dyn JobRunControlHooks>) -> Self {
        self.cancellable = true;
        self.hooks = Some(hooks);
        self
    }

    /// Hooks that pause and resume the work. Declares the run pausable and
    /// cancellable.
    pub fn pause_hooks(mut self, hooks: Arc<dyn JobRunControlHooks>) -> Self {
        self.cancellable = true;
        self.pausable = true;
        self.hooks = Some(hooks);
        self
    }

    /// Use this token as the run's token, for work that must also stop on a
    /// wider shutdown (pass a child of the shutdown token).
    pub fn cancellation(mut self, token: CancellationToken) -> Self {
        self.cancellation = Some(token);
        self
    }

    /// Use a run id chosen before registration.
    pub fn run_id(mut self, run_id: impl Into<String>) -> Self {
        self.run_id = Some(run_id.into());
        self
    }

    /// Hold the run's row and started event until it ends, so a scheduled run
    /// that finds nothing to do leaves no trace in the database. A process
    /// that dies during such a run leaves no record of it.
    pub(crate) fn recorded_only_with_work(mut self) -> Self {
        self.recorded_only_with_work = true;
        self
    }

    fn controls(&self) -> JobRunControls {
        JobRunControls {
            cancellable: self.cancellable,
            pausable: self.pausable,
        }
    }

    fn into_record(self) -> (JobRunRecord, AttachedControls) {
        let now = Utc::now();
        let status = self.initial_status.unwrap_or_else(|| {
            if self.job_key.uses_library_scan_progress() {
                JobRunStatus::Discovering
            } else {
                JobRunStatus::Running
            }
        });
        let controls = AttachedControls {
            controls: self.controls(),
            hooks: self.hooks,
            cancellation: self.cancellation,
            event_actor: self.event_actor,
        };
        let record = JobRunRecord {
            id: self.run_id.unwrap_or_else(|| Id::new().0),
            job_key: self.job_key,
            operation_type: self
                .operation_type
                .unwrap_or_else(|| self.job_key.as_str().to_string()),
            status,
            trigger_source: self.trigger_source,
            actor_user_id: self.actor_user_id,
            progress_json: self
                .progress_json
                .or_else(|| Some(serde_json::json!({ "status": status.as_str() }).to_string())),
            summary_json: self.summary_json,
            summary_text: None,
            error_text: None,
            started_at: now,
            completed_at: None,
            created_at: now,
            updated_at: now,
            activity: self.activity,
        };
        (record, controls)
    }
}

/// Controls for a run whose row already exists (created with another record
/// in one transaction, or recovered at boot).
pub struct AttachedControls {
    controls: JobRunControls,
    hooks: Option<Arc<dyn JobRunControlHooks>>,
    cancellation: Option<CancellationToken>,
    event_actor: DomainEventActor,
}

impl AttachedControls {
    pub fn new(event_actor: DomainEventActor) -> Self {
        Self {
            controls: JobRunControls::default(),
            hooks: None,
            cancellation: None,
            event_actor,
        }
    }

    pub fn cancellable(mut self) -> Self {
        self.controls.cancellable = true;
        self
    }

    pub fn cancellation(mut self, token: CancellationToken) -> Self {
        self.cancellation = Some(token);
        self
    }

    /// Hooks that pause and resume the work, for a run taken back after a
    /// restart. Declares the run pausable and cancellable.
    pub fn pause_hooks(mut self, hooks: Arc<dyn JobRunControlHooks>) -> Self {
        self.controls.cancellable = true;
        self.controls.pausable = true;
        self.hooks = Some(hooks);
        self
    }
}

/// How a run ended.
#[allow(clippy::large_enum_variant)]
pub enum JobRunOutcome {
    /// The work finished. The status is completed unless `status` says
    /// otherwise or the library-scan session ended in a warning or failure.
    Finished {
        summary_text: Option<String>,
        summary_json: Option<String>,
        library_scan_progress: Option<LibraryScanSession>,
        status: Option<JobRunStatus>,
    },
    /// The work failed.
    Failed { error_text: String },
    /// The work stopped because a cancel was asked for.
    Cancelled {
        summary_text: Option<String>,
        summary_json: Option<String>,
    },
}

/// A registered run. See the module documentation.
pub struct JobRunHandle {
    app: AppUseCase,
    record: JobRunRecord,
    token: CancellationToken,
    cancel_requested: Arc<AtomicBool>,
    event_actor: DomainEventActor,
    progress_persisted_at: Option<Instant>,
    armed: bool,
    /// The run's row and started event are not written yet.
    unrecorded: bool,
}

/// The event that announces `record`'s start, dated when it started.
fn job_run_started_event(record: &JobRunRecord, actor: DomainEventActor) -> NewDomainEvent {
    let mut event = new_job_run_domain_event(
        actor,
        record.id.clone(),
        DomainEventPayload::JobRunStarted(JobRunStartedEventData {
            run_id: record.id.clone(),
            job_key: record.job_key.as_str().to_string(),
            operation_type: record.operation_type.clone(),
            trigger_source: record.trigger_source.as_str().to_string(),
        }),
    );
    event.occurred_at = record.started_at;
    event
}

impl std::fmt::Debug for JobRunHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JobRunHandle")
            .field("run_id", &self.record.id)
            .field("job_key", &self.record.job_key)
            .finish_non_exhaustive()
    }
}

impl AppUseCase {
    /// Create a run, enter it in the tracker with its controls, announce it,
    /// and hand back the handle that owns it.
    pub async fn register_job_run(
        &self,
        registration: JobRunRegistration,
    ) -> AppResult<JobRunHandle> {
        let unrecorded = registration.recorded_only_with_work;
        let (record, controls) = registration.into_record();
        if unrecorded {
            let mut handle = self.attach_job_run(record, controls, false).await;
            handle.unrecorded = true;
            return Ok(handle);
        }
        let record = self
            .services
            .events
            .job_runs
            .create_job_run(&record)
            .await?;
        Ok(self.attach_job_run(record, controls, true).await)
    }

    /// Register many runs at once: one write creates every row, each with its
    /// registration's run id, and one write announces them all. Handles come
    /// back in the order given.
    pub async fn register_job_runs(
        &self,
        registrations: Vec<JobRunRegistration>,
    ) -> AppResult<Vec<JobRunHandle>> {
        if registrations.is_empty() {
            return Ok(Vec::new());
        }
        let (records, controls): (Vec<_>, Vec<_>) = registrations
            .into_iter()
            .map(JobRunRegistration::into_record)
            .unzip();
        let records = self
            .services
            .events
            .job_runs
            .create_job_runs(&records)
            .await?;
        let mut events = Vec::with_capacity(records.len());
        let mut handles = Vec::with_capacity(records.len());
        for (record, controls) in records.into_iter().zip(controls) {
            events.push(job_run_started_event(&record, controls.event_actor.clone()));
            handles.push(self.attach_job_run(record, controls, false).await);
        }
        let _ = self.append_domain_events(events).await;
        Ok(handles)
    }

    /// Take charge of a run whose row already exists: enter its controls and
    /// the run in the tracker, announce it when `announce` is set, and hand
    /// back its handle.
    pub async fn attach_job_run(
        &self,
        record: JobRunRecord,
        controls: AttachedControls,
        announce: bool,
    ) -> JobRunHandle {
        let token = controls.cancellation.unwrap_or_default();
        let cancel_requested = Arc::new(AtomicBool::new(false));
        let tracker = &self.runtime.jobs.job_run_tracker;
        tracker
            .register_controls(
                &record.id,
                JobRunControlEntry {
                    owner_user_id: record.actor_user_id.clone(),
                    token: token.clone(),
                    cancel_requested: cancel_requested.clone(),
                    controls: controls.controls,
                    hooks: controls.hooks,
                },
            )
            .await;
        tracker
            .upsert_active_run(JobRun::from_record(&record, None))
            .await;
        if announce {
            let _ = self
                .append_domain_event(job_run_started_event(&record, controls.event_actor.clone()))
                .await;
        }
        JobRunHandle {
            app: self.clone(),
            record,
            token,
            cancel_requested,
            event_actor: controls.event_actor,
            progress_persisted_at: None,
            armed: true,
            unrecorded: false,
        }
    }

    /// Write the row and the started event a run held back while it ran. Its
    /// end follows and is what reports a store that refuses the run: the end
    /// must reach the tracker whether or not this row was written.
    async fn record_held_job_run_start(&self, record: &JobRunRecord, actor: DomainEventActor) {
        if let Err(error) = self.services.events.job_runs.create_job_run(record).await {
            tracing::warn!(run_id = %record.id, error = %error, "could not store a job run that did work");
            return;
        }
        let _ = self
            .append_domain_event(job_run_started_event(record, actor))
            .await;
    }
}

impl JobRunHandle {
    pub fn id(&self) -> &str {
        &self.record.id
    }

    /// The run as registered, with the latest progress reported here.
    pub fn record(&self) -> &JobRunRecord {
        &self.record
    }

    /// The run's token. Work polls or awaits it to stop.
    pub fn cancellation(&self) -> CancellationToken {
        self.token.clone()
    }

    /// Whether a cancel was asked for through the run's controls. A token
    /// cancelled by a shutdown it inherits does not count.
    pub fn is_cancel_requested(&self) -> bool {
        self.cancel_requested
            .load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn event_actor(&self) -> &DomainEventActor {
        &self.event_actor
    }

    /// Report progress. Subscribers see it at once (coalesced); the store
    /// sees it at most once per [`PROGRESS_PERSIST_INTERVAL`] and when the
    /// run ends.
    pub async fn set_progress(&mut self, progress: JobRunProgress) {
        self.record.activity.progress = progress.clone();
        self.app
            .runtime
            .jobs
            .job_run_tracker
            .set_progress(&self.record.id, progress.clone())
            .await;
        if self.unrecorded {
            return;
        }
        let due = self
            .progress_persisted_at
            .is_none_or(|at| at.elapsed() >= PROGRESS_PERSIST_INTERVAL);
        if !due {
            return;
        }
        self.progress_persisted_at = Some(Instant::now());
        if let Err(error) = self
            .app
            .services
            .events
            .job_runs
            .update_job_run_progress(&self.record.id, &progress)
            .await
        {
            tracing::warn!(run_id = %self.record.id, error = %error, "could not store job run progress");
        }
    }

    /// Change the run's live activity, such as where it runs or its queue
    /// slot, here and in the tracker. The run's end stores what is stored.
    pub(crate) async fn update_activity(&mut self, change: impl Fn(&mut JobRunActivity)) {
        change(&mut self.record.activity);
        self.app
            .runtime
            .jobs
            .job_run_tracker
            .update_activity(&self.record.id, |activity| change(activity))
            .await;
    }

    /// Hold the run's last progress for its end, which stores it in the same
    /// write. Nothing is written here; the tracker already shows it.
    pub(crate) fn set_final_progress(&mut self, progress: JobRunProgress) {
        self.record.activity.progress = progress;
    }

    /// Report progress to subscribers only, for a short run that nothing
    /// resumes after a restart. The run's end stores the last of it in the
    /// same write.
    pub(crate) async fn show_progress(&mut self, progress: JobRunProgress) {
        self.record.activity.progress = progress.clone();
        self.app
            .runtime
            .jobs
            .job_run_tracker
            .set_progress(&self.record.id, progress)
            .await;
    }

    /// End the run: store the outcome, end it in the tracker, announce it,
    /// and start a rerun asked for meanwhile.
    pub async fn finish(mut self, outcome: JobRunOutcome) -> AppResult<()> {
        self.armed = false;
        let app = self.app.clone();
        let mut record = self.record.clone();
        let event_actor = self.event_actor.clone();
        if self.unrecorded {
            app.record_held_job_run_start(&record, event_actor.clone())
                .await;
        }
        match outcome {
            JobRunOutcome::Finished {
                summary_text,
                summary_json,
                library_scan_progress,
                status,
            } => {
                app.finish_job_run(
                    record,
                    event_actor,
                    summary_text,
                    summary_json,
                    library_scan_progress,
                    status,
                )
                .await
            }
            JobRunOutcome::Failed { error_text } => {
                app.fail_job_run(record, event_actor, error_text).await
            }
            JobRunOutcome::Cancelled {
                summary_text,
                summary_json,
            } => {
                record.activity.outcome_reason =
                    Some(crate::error_reasons::jobs::RUN_CANCELLED.to_string());
                app.finish_job_run(
                    record,
                    event_actor,
                    Some(summary_text.unwrap_or_else(|| "Cancelled".to_string())),
                    summary_json,
                    None,
                    Some(JobRunStatus::Cancelled),
                )
                .await
            }
        }
    }

    /// Whether this run may end with [`Self::finish_idle`].
    pub(crate) fn is_recorded_only_with_work(&self) -> bool {
        self.unrecorded
    }

    /// End a run that found nothing to do. It leaves the tracker like any
    /// other finished run, and the jobs view shows it as an idle check.
    /// `summary_text` reaches live subscribers only: no row and no event is
    /// written. A run already recorded cannot end this
    /// way, so it is left to its drop, which ends it.
    pub(crate) async fn finish_idle(mut self, summary_text: Option<String>) {
        if !self.unrecorded {
            return;
        }
        self.armed = false;
        self.record.summary_text = summary_text;
        let app = self.app.clone();
        app.end_idle_job_run(self.record.clone()).await;
    }

    /// Hand the end of the run to code that stores it itself (a run whose
    /// lifetime is held by durable state elsewhere, or a job that writes its
    /// own terminal row). The run keeps its controls until that end.
    pub fn release(mut self) {
        self.armed = false;
    }
}

impl Drop for JobRunHandle {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            tracing::warn!(
                run_id = %self.record.id,
                "a job run handle was dropped outside the runtime; the run is ended at the next start"
            );
            return;
        };
        let app = self.app.clone();
        let mut record = self.record.clone();
        let event_actor = self.event_actor.clone();
        let cancelled = self.is_cancel_requested();
        let unrecorded = self.unrecorded;
        runtime.spawn(async move {
            let tracker = &app.runtime.jobs.job_run_tracker;
            if tracker.active_run(&record.id).await.is_none()
                && tracker.control_entry(&record.id).await.is_none()
            {
                return;
            }
            if unrecorded {
                app.record_held_job_run_start(&record, event_actor.clone())
                    .await;
            }
            let result = if cancelled {
                record.activity.outcome_reason =
                    Some(crate::error_reasons::jobs::RUN_CANCELLED.to_string());
                app.finish_job_run(
                    record.clone(),
                    event_actor,
                    Some("Cancelled".to_string()),
                    None,
                    None,
                    Some(JobRunStatus::Cancelled),
                )
                .await
            } else {
                record.activity.outcome_reason =
                    Some(crate::error_reasons::jobs::RUN_ABANDONED.to_string());
                app.fail_job_run(
                    record.clone(),
                    event_actor,
                    "the run's work ended without reporting an outcome".to_string(),
                )
                .await
            };
            if let Err(error) = result {
                tracing::warn!(run_id = %record.id, error = %error, "could not end an abandoned job run");
            }
        });
    }
}
