//! Cancel, pause and resume for any registered run, under one permission
//! rule: the run's owner, or a user who may manage system settings.

use super::*;
use crate::error_reasons::jobs as reasons;
use std::sync::atomic::Ordering;

impl AppUseCase {
    /// Ask a run to stop. The run moves to `cancelling` and ends when its
    /// work reaches a safe point.
    pub async fn cancel_job_run(&self, actor: &User, run_id: &str) -> AppResult<JobRun> {
        let entry = self.controllable_job_run(actor, run_id).await?;
        if !entry.controls.cancellable {
            return Err(AppError::validation_refused(
                reasons::RUN_NOT_CANCELLABLE,
                "this run cannot be cancelled",
            ));
        }
        self.cancel_registered_job_run(run_id, &entry).await?;
        self.current_job_run(run_id).await
    }

    /// Pause a run that declared pause and resume.
    pub async fn pause_job_run(&self, actor: &User, run_id: &str) -> AppResult<JobRun> {
        let entry = self.controllable_job_run(actor, run_id).await?;
        let hooks = pause_hooks(&entry)?;
        let run = self.current_job_run(run_id).await?;
        match run.status {
            JobRunStatus::Paused => return Ok(run),
            JobRunStatus::Cancelling => {
                return Err(AppError::validation_refused(
                    reasons::RUN_CANCEL_REQUESTED,
                    "a cancel was already asked for this run",
                ));
            }
            _ => {}
        }
        hooks.pause().await?;
        self.set_job_run_control_status(run_id, JobRunStatus::Paused)
            .await;
        self.current_job_run(run_id).await
    }

    /// Resume a paused run.
    pub async fn resume_job_run(&self, actor: &User, run_id: &str) -> AppResult<JobRun> {
        let entry = self.controllable_job_run(actor, run_id).await?;
        let hooks = pause_hooks(&entry)?;
        let run = self.current_job_run(run_id).await?;
        match run.status {
            JobRunStatus::Paused => {}
            JobRunStatus::Cancelling => {
                return Err(AppError::validation_refused(
                    reasons::RUN_CANCEL_REQUESTED,
                    "a cancel was already asked for this run",
                ));
            }
            _ => {
                return Err(AppError::validation_refused(
                    reasons::RUN_NOT_PAUSED,
                    "this run is not paused",
                ));
            }
        }
        hooks.resume().await?;
        self.set_job_run_control_status(run_id, JobRunStatus::Running)
            .await;
        self.current_job_run(run_id).await
    }

    /// Cancel a registered run for a caller that checked its own permission.
    /// Returns false when no registered run has this id.
    pub(crate) async fn request_job_run_cancel(&self, run_id: &str) -> AppResult<bool> {
        let Some(entry) = self
            .runtime
            .jobs
            .job_run_tracker
            .control_entry(run_id)
            .await
        else {
            return Ok(false);
        };
        self.cancel_registered_job_run(run_id, &entry).await?;
        Ok(true)
    }

    /// Mark a registered run as cancel-requested and cancel its token, without
    /// calling its cancel hook. For a caller that already did the hook's work.
    pub(crate) async fn mark_job_run_cancel_requested(&self, run_id: &str) {
        let Some(entry) = self
            .runtime
            .jobs
            .job_run_tracker
            .control_entry(run_id)
            .await
        else {
            return;
        };
        if entry.cancel_requested.swap(true, Ordering::AcqRel) {
            return;
        }
        entry.token.cancel();
        self.set_job_run_control_status(run_id, JobRunStatus::Cancelling)
            .await;
    }

    async fn cancel_registered_job_run(
        &self,
        run_id: &str,
        entry: &JobRunControlEntry,
    ) -> AppResult<()> {
        if entry.cancel_requested.swap(true, Ordering::AcqRel) {
            // Asked for already; a second request changes nothing.
            return Ok(());
        }
        let was_paused = self
            .runtime
            .jobs
            .job_run_tracker
            .active_run(run_id)
            .await
            .is_some_and(|run| run.status == JobRunStatus::Paused);
        entry.token.cancel();
        self.set_job_run_control_status(run_id, JobRunStatus::Cancelling)
            .await;
        if let Some(hooks) = &entry.hooks {
            // Paused work has to run again to reach the point where it
            // sees the cancel.
            if was_paused && entry.controls.pausable {
                hooks.resume().await?;
            }
            hooks.cancel().await?;
        }
        Ok(())
    }

    /// Move a run to a control status in the tracker and the store. The
    /// store write is skipped once the run has ended.
    async fn set_job_run_control_status(&self, run_id: &str, status: JobRunStatus) {
        self.runtime
            .jobs
            .job_run_tracker
            .set_control_status(run_id, status)
            .await;
        if let Err(error) = self
            .services
            .events
            .job_runs
            .update_job_run_control_status(run_id, status)
            .await
        {
            tracing::warn!(run_id, status = status.as_str(), error = %error, "could not store a job run's control status");
        }
    }

    /// The controls of an active run the actor may control.
    async fn controllable_job_run(
        &self,
        actor: &User,
        run_id: &str,
    ) -> AppResult<JobRunControlEntry> {
        let entry = self
            .runtime
            .jobs
            .job_run_tracker
            .control_entry(run_id)
            .await
            .ok_or_else(|| {
                AppError::not_found_reason(
                    reasons::RUN_NOT_ACTIVE,
                    format!("active job run {run_id}"),
                )
            })?;
        let owner = entry
            .owner_user_id
            .as_deref()
            .is_some_and(|owner| owner == actor.id);
        if !owner
            && !self
                .has_app_permission(actor, AppPermission::ManageSystemSettings)
                .await?
        {
            return Err(AppError::unauthorized_reason(
                reasons::RUN_CONTROL_DENIED,
                "only the run's owner or a system settings manager may control it",
            ));
        }
        Ok(entry)
    }

    async fn current_job_run(&self, run_id: &str) -> AppResult<JobRun> {
        if let Some(run) = self.runtime.jobs.job_run_tracker.active_run(run_id).await {
            return Ok(run);
        }
        let record = self
            .services
            .events
            .job_runs
            .get_job_run(run_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(reasons::RUN_NOT_ACTIVE, format!("job run {run_id}"))
            })?;
        Ok(JobRun::from_record(&record, None))
    }
}

fn pause_hooks(entry: &JobRunControlEntry) -> AppResult<std::sync::Arc<dyn JobRunControlHooks>> {
    match (&entry.hooks, entry.controls.pausable) {
        (Some(hooks), true) => Ok(hooks.clone()),
        _ => Err(AppError::validation_refused(
            reasons::RUN_NOT_PAUSABLE,
            "this run cannot be paused",
        )),
    }
}
