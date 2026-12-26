//! Trials of Expert arguments on a worker: a few seconds of a generated
//! pattern encoded with the operator's arguments into a file nobody keeps
//! ([`scryer_transcode_command::translate_trial`]), pushed down the link and
//! its end awaited.
//!
//! A trial holds its worker's dispatch slot for as long as it may run, so
//! the dispatcher gives that worker no job meanwhile, and one trial at a
//! time runs on a worker.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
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

/// Whether a trial's caller asked for it to stop. The link reads it in the
/// step that pushes the trial, so a stop asked for before the trial reached
/// its worker keeps it from running at all.
#[derive(Clone, Debug, Default)]
pub struct TrialStop(Arc<AtomicBool>);

impl TrialStop {
    pub fn ask(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn asked(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// A user's test that has not ended: its trial's id, and what stops it.
#[derive(Clone)]
struct RunningTrial {
    trial_id: String,
    stop: TrialStop,
}

/// Each user's test of Expert arguments that has not ended, by user id. In
/// memory; a user runs one at a time.
#[derive(Default)]
pub struct UserTrials {
    running: Mutex<HashMap<String, RunningTrial>>,
}

impl UserTrials {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, RunningTrial>> {
        self.running
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Note that `trial_id` is the user's test until the returned guard is
    /// dropped.
    pub(crate) fn begin(self: &Arc<Self>, user_id: &str, trial_id: &str) -> UserTrial {
        let stop = TrialStop::default();
        self.lock().insert(
            user_id.to_string(),
            RunningTrial {
                trial_id: trial_id.to_string(),
                stop: stop.clone(),
            },
        );
        UserTrial {
            trials: Arc::clone(self),
            user_id: user_id.to_string(),
            trial_id: trial_id.to_string(),
            stop,
        }
    }

    /// Ask the user's test that has not ended to stop, and return its
    /// trial's id.
    pub(crate) fn ask_to_stop(&self, user_id: &str) -> Option<String> {
        let running = self.lock().get(user_id).cloned()?;
        running.stop.ask();
        Some(running.trial_id)
    }
}

/// A user's test while it runs. Dropping it forgets the test, unless the
/// user has started another since.
pub(crate) struct UserTrial {
    trials: Arc<UserTrials>,
    user_id: String,
    trial_id: String,
    stop: TrialStop,
}

impl UserTrial {
    pub(crate) fn stop(&self) -> &TrialStop {
        &self.stop
    }
}

impl Drop for UserTrial {
    fn drop(&mut self) {
        let mut running = self.trials.lock();
        if running
            .get(&self.user_id)
            .is_some_and(|trial| trial.trial_id == self.trial_id)
        {
            running.remove(&self.user_id);
        }
    }
}

impl AppUseCase {
    /// [`Self::run_trial_as`] under a new trial id.
    pub async fn run_trial_on_worker(
        &self,
        worker_id: &str,
        spec: TrialSpec,
        deadline: Duration,
    ) -> AppResult<Result<TrialEnd, TrialUnavailable>> {
        let trial_id = uuid::Uuid::new_v4().to_string();
        self.run_trial_as(worker_id, &trial_id, spec, deadline, &TrialStop::default())
            .await
    }

    /// Ask the worker running the trial `trial_id` to stop it. Returns
    /// whether the request went out, or `None` when no worker has the trial:
    /// the trial's end still arrives through its own wait, and its worker is
    /// let go then.
    pub(crate) fn cancel_trial(&self, trial_id: &str) -> Option<bool> {
        self.services
            .config
            .transcode_worker_connections
            .cancel_trial(trial_id)
    }

    /// Run a trial of `spec` on a connected worker and wait up to
    /// `deadline` ([`TRIAL_DEADLINE`]) for its end. The worker is held for
    /// the trial until its end arrives or the deadline passes, also when the
    /// caller stops waiting first. A trial whose `stop` was asked for before
    /// it was pushed ends as cancelled and never reaches the worker. The
    /// outer error is the worker store's.
    /// No permission check: the caller makes it.
    pub(crate) async fn run_trial_as(
        &self,
        worker_id: &str,
        trial_id: &str,
        spec: TrialSpec,
        deadline: Duration,
        stop: &TrialStop,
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
            Some(_) if self.transcode_worker_paused(worker_id) => {
                return Ok(Err(TrialUnavailable::BusyWithJob));
            }
            Some(_) => {}
        }
        let slot = match self.hold_transcode_trial_slot(worker_id).await {
            Ok(slot) => slot,
            Err(unavailable) => return Ok(Err(unavailable)),
        };
        let trial_id = trial_id.to_string();
        let worker_id = worker_id.to_string();
        let stop = stop.clone();
        info!(worker_id = %worker_id, trial_id = %trial_id, "pushing a trial of Expert arguments to a transcode worker");
        // The wait runs on its own, holding the slot, so a caller that goes
        // away does not free the worker while the trial may still run there.
        let waited = tokio::spawn(async move {
            let _slot = slot;
            connections
                .run_trial(&worker_id, &trial_id, &spec, deadline, &stop)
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
