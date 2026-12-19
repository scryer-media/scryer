//! An import runs as a job run. The run is registered when the import starts
//! its work and ended with the import's own outcome; the import itself is
//! unchanged. Its streams report their progress to the run at the streams'
//! own publish rate, and the run's cancel reaches the import through the
//! stop points its streams already have.

use std::sync::Arc;

use scryer_domain::{ImportDecision, ImportResult, ImportStatus};

use crate::domain_events::DomainEventActor;
use crate::services::ActiveImportStreamTracker;
use crate::{
    AppError, AppResult, AppUseCase, JobKey, JobRunActivity, JobRunControlHooks, JobRunHandle,
    JobRunOutcome, JobRunRegistration, JobRunStatus, JobRunSubject, JobTriggerSource,
};

/// The run's cancel: the import's streams stop at their next stop point.
struct ImportRunCancel {
    streams: ActiveImportStreamTracker,
    import_id: String,
}

#[async_trait::async_trait]
impl JobRunControlHooks for ImportRunCancel {
    async fn cancel(&self) -> AppResult<()> {
        self.streams.cancel_import(&self.import_id).await;
        Ok(())
    }
}

/// Who started an import and what it is for.
pub(crate) struct ImportRunStart {
    pub(crate) job_key: JobKey,
    pub(crate) trigger_source: JobTriggerSource,
    pub(crate) owner_user_id: Option<String>,
    pub(crate) title_id: Option<String>,
}

/// How an import ended, as its run reports it.
pub(crate) struct ImportRunEnd {
    pub(crate) status: JobRunStatus,
    pub(crate) summary_text: Option<String>,
    /// Whether the import stopped because it was cancelled.
    pub(crate) stopped_by_cancel: bool,
}

impl ImportRunEnd {
    /// A completed-download import's result.
    pub(crate) fn from_completed(result: &AppResult<ImportResult>) -> Self {
        match result {
            Ok(result) => Self {
                status: match result.decision {
                    ImportDecision::Imported | ImportDecision::Skipped => JobRunStatus::Completed,
                    ImportDecision::Rejected
                    | ImportDecision::Conflict
                    | ImportDecision::Unmatched => JobRunStatus::Warning,
                    ImportDecision::Failed => JobRunStatus::Failed,
                },
                summary_text: Some(
                    result
                        .error_message
                        .clone()
                        .unwrap_or_else(|| result.decision.as_str().to_string()),
                ),
                // A cancelled import is recorded as skipped.
                stopped_by_cancel: result.decision == ImportDecision::Skipped,
            },
            Err(error) => Self::from_error(error),
        }
    }

    /// A manual import pass's outcome: the status its record is left in.
    pub(crate) fn from_manual(status: &ImportStatus) -> Self {
        Self {
            status: match status {
                ImportStatus::Completed | ImportStatus::Skipped => JobRunStatus::Completed,
                ImportStatus::Failed => JobRunStatus::Failed,
                // Left pending or processing: a retry or the operator
                // settles it.
                ImportStatus::Pending | ImportStatus::Running | ImportStatus::Processing => {
                    JobRunStatus::Warning
                }
            },
            summary_text: Some(status.as_str().to_string()),
            stopped_by_cancel: *status != ImportStatus::Completed,
        }
    }

    /// An import that ended in an error.
    pub(crate) fn from_error(error: &AppError) -> Self {
        let status = match error {
            // The import is left for a retry or for the operator.
            AppError::ManualReconciliationRequired(_)
            | AppError::ManualReconciliationRefused { .. }
            | AppError::ImportEvidenceUnavailable(_) => JobRunStatus::Warning,
            _ => JobRunStatus::Failed,
        };
        Self {
            status,
            summary_text: Some(error.to_string()),
            stopped_by_cancel: matches!(error, AppError::Canceled(_)),
        }
    }
}

/// An import's run while the import works. Dropping it without
/// [`ImportJobRun::finish`] ends the run as abandoned.
pub(crate) struct ImportJobRun {
    streams: ActiveImportStreamTracker,
    import_id: String,
    handle: JobRunHandle,
}

impl ImportJobRun {
    /// Register the import's run. The import runs the same way when the run
    /// cannot be stored, so a failure here is logged and yields no run.
    pub(crate) async fn start(
        app: &AppUseCase,
        import_id: &str,
        start: ImportRunStart,
    ) -> Option<Self> {
        let streams = app.runtime.imports.active_streams.clone();
        let run_id = scryer_domain::Id::new().0;
        // Linked before the run exists, so a cancel accepted as soon as the
        // run is visible already reaches the import's streams.
        streams
            .attach_import_run(import_id, &run_id, app.runtime.jobs.job_run_tracker.clone())
            .await;
        let registration = JobRunRegistration::new(
            start.job_key,
            start.trigger_source,
            DomainEventActor::from(start.owner_user_id.clone()),
        )
        .run_id(run_id)
        .owner(start.owner_user_id)
        .activity(JobRunActivity {
            subject: JobRunSubject {
                title_id: start.title_id,
                ..JobRunSubject::default()
            },
            ..JobRunActivity::default()
        })
        .cancel_hooks(Arc::new(ImportRunCancel {
            streams: streams.clone(),
            import_id: import_id.to_string(),
        }));
        match app.register_job_run(registration).await {
            Ok(handle) => Some(Self {
                streams,
                import_id: import_id.to_string(),
                handle,
            }),
            Err(error) => {
                streams.detach_import_run(import_id).await;
                tracing::warn!(import_id, error = %error, "could not record the import's job run");
                None
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn run_id(&self) -> &str {
        self.handle.id()
    }

    /// End the run with the import's outcome. A run whose cancel was asked
    /// for ends cancelled when the import stopped short of completing.
    pub(crate) async fn finish(mut self, end: ImportRunEnd) {
        // The run's last progress is stored by the end's own write.
        let progress = self.streams.detach_import_run(&self.import_id).await;
        if !progress.is_empty() {
            self.handle.set_final_progress(progress);
        }
        let cancelled = self.handle.is_cancel_requested()
            && (end.stopped_by_cancel || end.status != JobRunStatus::Completed);
        let outcome = if cancelled {
            JobRunOutcome::Cancelled {
                summary_text: end.summary_text,
                summary_json: None,
            }
        } else if end.status == JobRunStatus::Failed {
            JobRunOutcome::Failed {
                error_text: end
                    .summary_text
                    .unwrap_or_else(|| "the import failed".to_string()),
            }
        } else {
            JobRunOutcome::Finished {
                summary_text: end.summary_text,
                summary_json: None,
                library_scan_progress: None,
                status: Some(end.status),
            }
        };
        let run_id = self.handle.id().to_string();
        if let Err(error) = self.handle.finish(outcome).await {
            tracing::warn!(import_id = %self.import_id, %run_id, error = %error, "could not end the import's job run");
        }
    }
}

/// Run `work` as the import's job run when one can be recorded, and end the
/// run with what `end` reads from its result.
pub(crate) async fn run_import_as_job<T>(
    app: &AppUseCase,
    import_id: &str,
    start: ImportRunStart,
    work: impl std::future::Future<Output = T>,
    end: impl FnOnce(&T) -> ImportRunEnd,
) -> T {
    let run = ImportJobRun::start(app, import_id, start).await;
    let result = work.await;
    if let Some(run) = run {
        run.finish(end(&result)).await;
    }
    result
}
