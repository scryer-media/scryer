//! Trials of Expert arguments on a worker: a few seconds of a generated
//! pattern encoded with the operator's arguments into a file nobody keeps
//! ([`scryer_transcode_command::translate_trial`]), pushed down the link and
//! its end awaited.
//!
//! A trial holds its worker's dispatch slot for as long as it may run, so
//! the dispatcher gives that worker no job meanwhile, and one trial at a
//! time runs on a worker.

use std::sync::Arc;
use std::time::Duration;

use scryer_transcode_command::trial::TRIAL_WALL_SECONDS;
use scryer_transcode_command::{TrialEnd, TrialSpec};
use scryer_transcode_link::messages::TRIAL_WORKER_BUSY;
use tracing::info;

use crate::AppResult;
use crate::AppUseCase;
use crate::transcoding::jobs::TranscodeQueue;

/// How long a caller waits for a trial's end: above the wall-clock limit
/// the worker gives the trial's ffmpeg, so a trial that ran is never given
/// up on before its end arrives.
pub const TRIAL_DEADLINE: Duration = Duration::from_secs(TRIAL_WALL_SECONDS + 30);

/// Why a trial did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrialUnavailable {
    /// No such worker, or it was revoked.
    UnknownWorker,
    /// The worker has no live connection, has not checked in on it, or has
    /// no open control stream.
    NotConnected,
    /// The worker's check-in did not say it runs trials.
    TooOld,
    /// A job runs on the worker, or it holds one Scryer did not give it.
    BusyWithJob,
    /// Another trial holds the worker.
    BusyWithTrial,
    /// The connection the trial went down closed before its end came back.
    LinkDropped,
    /// The trial's end did not come back before the caller's deadline.
    DeadlinePassed,
}

/// A worker held for a trial. Dropping it lets the worker go and asks the
/// dispatcher for a pass.
pub struct TrialSlot {
    queue: Arc<TranscodeQueue>,
    executor_id: String,
}

impl TrialSlot {
    pub(crate) fn new(queue: Arc<TranscodeQueue>, executor_id: &str) -> Self {
        Self {
            queue,
            executor_id: executor_id.to_string(),
        }
    }
}

impl Drop for TrialSlot {
    fn drop(&mut self) {
        self.queue.release_trial(&self.executor_id);
    }
}

impl std::fmt::Debug for TrialSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrialSlot")
            .field("executor_id", &self.executor_id)
            .finish()
    }
}

impl AppUseCase {
    /// Run a trial of `spec` on a connected worker and wait up to
    /// `deadline` ([`TRIAL_DEADLINE`]) for its end. The worker is held for
    /// the trial until its end arrives or the deadline passes, also when the
    /// caller stops waiting first. The outer error is the worker store's.
    /// No permission check: the caller makes it.
    pub async fn run_trial_on_worker(
        &self,
        worker_id: &str,
        spec: TrialSpec,
        deadline: Duration,
    ) -> AppResult<Result<TrialEnd, TrialUnavailable>> {
        let worker = self
            .services
            .config
            .transcode_workers
            .get(worker_id)
            .await?;
        if worker.is_none_or(|worker| worker.revoked_at.is_some()) {
            return Ok(Err(TrialUnavailable::UnknownWorker));
        }
        let connections = self.services.config.transcode_worker_connections.clone();
        match connections.live().get(worker_id) {
            None => return Ok(Err(TrialUnavailable::NotConnected)),
            Some(live) if !live.trials => return Ok(Err(TrialUnavailable::TooOld)),
            Some(_) => {}
        }
        let slot = match self.hold_transcode_trial_slot(worker_id).await {
            Ok(slot) => slot,
            Err(unavailable) => return Ok(Err(unavailable)),
        };
        let trial_id = uuid::Uuid::new_v4().to_string();
        let worker_id = worker_id.to_string();
        info!(worker_id = %worker_id, trial_id = %trial_id, "pushing a trial of Expert arguments to a transcode worker");
        // The wait runs on its own, holding the slot, so a caller that goes
        // away does not free the worker while the trial may still run there.
        let waited = tokio::spawn(async move {
            let _slot = slot;
            connections
                .run_trial(&worker_id, &trial_id, &spec, deadline)
                .await
        });
        Ok(match waited.await {
            Ok(Ok(end)) if worker_busy(&end) => Err(TrialUnavailable::BusyWithJob),
            Ok(answer) => answer,
            Err(_) => Err(TrialUnavailable::LinkDropped),
        })
    }
}

/// Whether a worker refused a trial because it runs a job.
fn worker_busy(end: &TrialEnd) -> bool {
    matches!(end, TrialEnd::Refused { code, .. } if code == TRIAL_WORKER_BUSY)
}
