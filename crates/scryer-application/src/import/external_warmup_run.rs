//! An import-source read (the Sonarr, Radarr or Prowlarr warm-up) as a job
//! run. The run is recorded beside the read, on its own task, and follows the
//! read's progress channel; the read itself is unchanged. The run's cancel is
//! the read's own cancel, so the read stops only at the stop points it has.

use std::sync::Arc;
use std::time::Duration;

use crate::domain_events::DomainEventActor;
use crate::{
    AppResult, AppUseCase, ExternalImportMonitorWarmupPhase,
    ExternalImportMonitorWarmupProgressSnapshot, ExternalImportMonitorWarmupStatus, JobKey,
    JobProgressUnit, JobRunControlHooks, JobRunOutcome, JobRunProgress, JobRunRegistration,
    JobTriggerSource,
};

/// Least time between two progress updates the run shows.
const PROGRESS_SHOW_INTERVAL: Duration = Duration::from_millis(500);

/// The run's cancel: the read's own cancel, for its owner.
struct WarmupRunCancel {
    app: AppUseCase,
    owner_user_id: String,
    session_id: String,
}

#[async_trait::async_trait]
impl JobRunControlHooks for WarmupRunCancel {
    async fn cancel(&self) -> AppResult<()> {
        self.app
            .runtime
            .imports
            .external_import_warmup_orchestrator
            .cancel(&self.owner_user_id, &self.session_id)
            .await;
        Ok(())
    }
}

impl AppUseCase {
    /// Record a newly begun import-source read as a run, on its own task.
    pub(crate) fn record_external_import_warmup_run(
        &self,
        owner_user_id: String,
        session_id: String,
    ) {
        let app = self.clone();
        self.restore_coordinator().spawn_task(async move {
            app.external_import_warmup_run(owner_user_id, session_id)
                .await;
        });
    }

    async fn external_import_warmup_run(&self, owner_user_id: String, session_id: String) {
        let orchestrator = &self.runtime.imports.external_import_warmup_orchestrator;
        let Some(mut progress) = orchestrator.subscribe(&owner_user_id, &session_id).await else {
            return;
        };
        let registration = JobRunRegistration::new(
            JobKey::ExternalImportWarmup,
            JobTriggerSource::Manual,
            DomainEventActor::from(Some(owner_user_id.clone())),
        )
        // The run carries the session's id, so the two are found together.
        .run_id(session_id.clone())
        .owner(Some(owner_user_id.clone()))
        .cancel_hooks(Arc::new(WarmupRunCancel {
            app: self.clone(),
            owner_user_id,
            session_id: session_id.clone(),
        }));
        let mut handle = match self.register_job_run(registration).await {
            Ok(handle) => handle,
            Err(error) => {
                tracing::warn!(%session_id, error = %error, "could not record the import-source read's job run");
                return;
            }
        };

        let stop = self.restore_coordinator().shutdown_workers.clone();
        let mut shown_at: Option<tokio::time::Instant> = None;
        let last = loop {
            let snapshot = progress.borrow_and_update().clone();
            if snapshot.status.is_terminal() {
                break WarmupRunEnd::Read(snapshot);
            }
            if shown_at.is_none_or(|at| at.elapsed() >= PROGRESS_SHOW_INTERVAL) {
                shown_at = Some(tokio::time::Instant::now());
                handle.show_progress(warmup_progress(&snapshot)).await;
            }
            tokio::select! {
                changed = progress.changed() => {
                    if changed.is_err() {
                        break WarmupRunEnd::SessionClosed;
                    }
                }
                () = stop.cancelled() => {
                    // A restore is draining the workers, and nothing follows
                    // the read after this. The run ends here, so a restore
                    // that fails without a restart leaves no run open; the
                    // drain waits for this write.
                    break WarmupRunEnd::Drained;
                }
            }
        };

        let outcome = match last {
            WarmupRunEnd::SessionClosed => JobRunOutcome::Cancelled {
                summary_text: Some("the session was closed before the read finished".to_string()),
                summary_json: None,
            },
            WarmupRunEnd::Drained => JobRunOutcome::Cancelled {
                summary_text: Some("stopped following the read for a backup restore".to_string()),
                summary_json: None,
            },
            WarmupRunEnd::Read(snapshot) => {
                handle.set_final_progress(warmup_progress(&snapshot));
                match snapshot.status {
                    ExternalImportMonitorWarmupStatus::Canceled => JobRunOutcome::Cancelled {
                        summary_text: None,
                        summary_json: None,
                    },
                    ExternalImportMonitorWarmupStatus::Failed => JobRunOutcome::Failed {
                        error_text: snapshot
                            .error_message
                            .unwrap_or_else(|| "the read failed".to_string()),
                    },
                    _ => JobRunOutcome::Finished {
                        summary_text: Some(format!(
                            "matched {} movies and {} series",
                            snapshot.matched_movie_count, snapshot.matched_series_count
                        )),
                        summary_json: None,
                        library_scan_progress: None,
                        status: None,
                    },
                }
            }
        };
        let run_id = handle.id().to_string();
        if let Err(error) = handle.finish(outcome).await {
            tracing::warn!(%session_id, %run_id, error = %error, "could not end the import-source read's job run");
        }
    }
}

/// Why the run stopped following the read.
#[allow(clippy::large_enum_variant)]
enum WarmupRunEnd {
    /// The read reached its end, with its last progress.
    Read(ExternalImportMonitorWarmupProgressSnapshot),
    /// The session was closed before the read ended.
    SessionClosed,
    /// A restore drained the workers.
    Drained,
}

fn warmup_progress(snapshot: &ExternalImportMonitorWarmupProgressSnapshot) -> JobRunProgress {
    let overall = &snapshot.overall_progress;
    JobRunProgress {
        done: Some(i64::from(overall.completed) + i64::from(overall.failed)),
        total: snapshot
            .overall_total_known
            .then_some(i64::from(overall.total)),
        unit: Some(JobProgressUnit::Items),
        phase: Some(
            match snapshot.phase {
                ExternalImportMonitorWarmupPhase::LoadingIndexers => "LOADING_INDEXERS",
                ExternalImportMonitorWarmupPhase::LoadingMovies => "LOADING_MOVIES",
                ExternalImportMonitorWarmupPhase::LoadingSeries => "LOADING_SERIES",
                ExternalImportMonitorWarmupPhase::LoadingEpisodes => "LOADING_EPISODES",
                ExternalImportMonitorWarmupPhase::BuildingSnapshot => "BUILDING_SNAPSHOT",
                ExternalImportMonitorWarmupPhase::Ready => "READY",
            }
            .to_string(),
        ),
        ..JobRunProgress::default()
    }
}
