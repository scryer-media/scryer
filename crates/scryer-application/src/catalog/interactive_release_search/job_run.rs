//! An interactive search as a job run. The run is recorded beside the search,
//! never in front of it: the search starts and answers exactly as before, and
//! a separate task registers the run, waits for the search's own task to end,
//! and ends the run from the search's snapshot. The run's cancel uses the
//! search's own cancel, so the search stops only at the stop points it has.

use std::sync::Arc;

use tokio::sync::oneshot;

use super::{InteractiveReleaseSearchIndexerStatus, InteractiveReleaseSearchState};
use crate::domain_events::DomainEventActor;
use crate::{
    AppResult, AppUseCase, JobKey, JobProgressUnit, JobRunActivity, JobRunControlHooks,
    JobRunOutcome, JobRunProgress, JobRunRegistration, JobRunStatus, JobRunSubject,
    JobTriggerSource,
};

/// The run's cancel: the search's own cancel, for the search's owner.
struct InteractiveSearchRunCancel {
    app: AppUseCase,
    search_id: String,
    owner_user_id: String,
}

#[async_trait::async_trait]
impl JobRunControlHooks for InteractiveSearchRunCancel {
    async fn cancel(&self) -> AppResult<()> {
        self.app
            .cancel_owned_interactive_release_search(&self.owner_user_id, &self.search_id)
            .await;
        Ok(())
    }
}

/// What the run is told when the search starts.
pub(super) struct InteractiveSearchRunStart {
    pub(super) search_id: String,
    pub(super) owner_user_id: String,
    pub(super) title_id: Option<String>,
    /// Sent, or dropped, when the search's own task ends.
    pub(super) search_ended: oneshot::Receiver<()>,
}

impl AppUseCase {
    /// Record the search's run on its own task.
    pub(super) fn record_interactive_search_run(&self, start: InteractiveSearchRunStart) {
        let app = self.clone();
        self.restore_coordinator()
            .spawn_task(async move { app.interactive_search_run(start).await });
    }

    async fn interactive_search_run(&self, start: InteractiveSearchRunStart) {
        let InteractiveSearchRunStart {
            search_id,
            owner_user_id,
            title_id,
            search_ended,
        } = start;
        let registration = JobRunRegistration::new(
            JobKey::InteractiveReleaseSearch,
            JobTriggerSource::Manual,
            DomainEventActor::from(Some(owner_user_id.clone())),
        )
        // The run carries the search's id, so the two are found together.
        .run_id(search_id.clone())
        .owner(Some(owner_user_id.clone()))
        .activity(JobRunActivity {
            subject: JobRunSubject {
                title_id,
                ..JobRunSubject::default()
            },
            ..JobRunActivity::default()
        })
        .cancel_hooks(Arc::new(InteractiveSearchRunCancel {
            app: self.clone(),
            search_id: search_id.clone(),
            owner_user_id,
        }));
        let mut handle = match self.register_job_run(registration).await {
            Ok(handle) => handle,
            Err(error) => {
                tracing::warn!(%search_id, error = %error, "could not record the interactive search's job run");
                return;
            }
        };
        // The search's task ends on its own deadline, its cancel, or a
        // shutdown of the workers; a dropped sender means it ended too.
        let _ = search_ended.await;

        let snapshot = self
            .runtime
            .acquisition
            .interactive_release_searches
            .lock()
            .await
            .get(&search_id)
            .map(|entry| entry.snapshot.clone());
        let outcome = match snapshot {
            None => JobRunOutcome::Finished {
                summary_text: None,
                summary_json: None,
                library_scan_progress: None,
                status: None,
            },
            Some(snapshot) => {
                let total = snapshot.indexers.len() as i64;
                let answered = snapshot
                    .indexers
                    .iter()
                    .filter(|view| {
                        !matches!(
                            view.status,
                            InteractiveReleaseSearchIndexerStatus::Pending
                                | InteractiveReleaseSearchIndexerStatus::Searching
                        )
                    })
                    .count() as i64;
                let failed = snapshot
                    .indexers
                    .iter()
                    .filter(|view| view.status == InteractiveReleaseSearchIndexerStatus::Failed)
                    .count();
                let results: usize = snapshot.indexers.iter().map(|view| view.result_count).sum();
                handle.set_final_progress(JobRunProgress {
                    done: Some(answered),
                    total: Some(total),
                    unit: Some(JobProgressUnit::Items),
                    ..JobRunProgress::default()
                });
                if snapshot.state == InteractiveReleaseSearchState::Cancelled {
                    JobRunOutcome::Cancelled {
                        summary_text: Some(format!("cancelled with {results} results")),
                        summary_json: None,
                    }
                } else {
                    let partial = failed > 0 || snapshot.raw_failure_reason.is_some();
                    JobRunOutcome::Finished {
                        summary_text: Some(if failed > 0 {
                            format!(
                                "{results} results from {answered} of {total} indexers, {failed} failed"
                            )
                        } else {
                            format!("{results} results from {answered} of {total} indexers")
                        }),
                        summary_json: None,
                        library_scan_progress: None,
                        status: partial.then_some(JobRunStatus::Warning),
                    }
                }
            }
        };
        let run_id = handle.id().to_string();
        if let Err(error) = handle.finish(outcome).await {
            tracing::warn!(%search_id, %run_id, error = %error, "could not end the interactive search's job run");
        }
    }
}
