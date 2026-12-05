//! A backup restore attempt as a job run. The run carries the attempt's id,
//! shows its phase while it works, and ends with the attempt's outcome. It
//! never decides anything about the restore itself: the coordinator's record
//! stays the restore's own state.
//!
//! An apply ends its run in process, when its stage is ready or it fails. The
//! run's row is written to the database the restore replaces, so after the
//! restart that promotes the stage the restored history does not hold it.
//! Nothing resumes a run across that restart. An attempt cut short by the
//! process ending is ended at the next start, like any interrupted run.

use crate::domain_events::DomainEventActor;
use crate::{
    AppError, AppUseCase, JobKey, JobRunHandle, JobRunOutcome, JobRunProgress, JobRunRegistration,
    JobTriggerSource, RestoreJobKind, RestoreJobPhase,
};

/// A restore attempt's run while the attempt works.
pub struct RestoreRun {
    handle: JobRunHandle,
}

impl RestoreRun {
    /// Register the run for one attempt. The restore goes ahead the same way
    /// when the run cannot be stored, so a failure is logged and yields none.
    pub async fn start(app: &AppUseCase, attempt_id: &str) -> Option<Self> {
        let registration = JobRunRegistration::new(
            JobKey::BackupRestore,
            JobTriggerSource::Manual,
            DomainEventActor::system(),
        )
        .run_id(attempt_id);
        match app.register_job_run(registration).await {
            Ok(handle) => Some(Self { handle }),
            Err(error) => {
                tracing::warn!(attempt_id, error = %error, "could not record the restore's job run");
                None
            }
        }
    }

    /// Show the phase the attempt has reached. Held in memory; the run's end
    /// stores the last one.
    pub async fn phase(&mut self, phase: RestoreJobPhase) {
        self.handle
            .show_progress(JobRunProgress {
                phase: Some(phase_code(phase).to_string()),
                ..JobRunProgress::default()
            })
            .await;
    }

    /// End the run: the attempt finished its work.
    pub async fn succeeded(self, kind: RestoreJobKind) {
        let summary = match kind {
            RestoreJobKind::Inspect => "The backup was checked and can be restored",
            RestoreJobKind::Apply => "The backup is staged; Scryer restarts to apply it",
        };
        self.end(JobRunOutcome::Finished {
            summary_text: Some(summary.to_string()),
            summary_json: None,
            library_scan_progress: None,
            status: None,
        })
        .await;
    }

    /// End the run: the attempt failed.
    pub async fn failed(self, error: &AppError) {
        self.end(JobRunOutcome::Failed {
            error_text: error.to_string(),
        })
        .await;
    }

    async fn end(self, outcome: JobRunOutcome) {
        let run_id = self.handle.id().to_string();
        if let Err(error) = self.handle.finish(outcome).await {
            tracing::warn!(%run_id, error = %error, "could not end the restore's job run");
        }
    }
}

fn phase_code(phase: RestoreJobPhase) -> &'static str {
    match phase {
        RestoreJobPhase::Inspecting => "INSPECTING",
        RestoreJobPhase::Draining => "DRAINING",
        RestoreJobPhase::Restoring => "RESTORING",
        RestoreJobPhase::Cancelling => "CANCELLING",
        RestoreJobPhase::Restarting => "RESTARTING",
        RestoreJobPhase::Complete => "COMPLETE",
        RestoreJobPhase::Failed => "FAILED",
        RestoreJobPhase::Interrupted => "INTERRUPTED",
    }
}
