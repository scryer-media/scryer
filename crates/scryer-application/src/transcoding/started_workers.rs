//! Workers Scryer starts itself, whose link runs on a stream Scryer already
//! holds (the standard streams of a command it ran over SSH, or an
//! in-memory pipe to a worker in its own process), rather than a connection
//! the worker dialled.
//!
//! Each such worker has a seat: the worker record it is, under an executor
//! id the caller owns, and the thread setting the record copies. The record
//! is named after the executor id and is never listed with the enrolled
//! workers; enrolled workers may not take such a name. There is no
//! enrolment step. The first start makes the record and
//! keeps the key the worker presents; every later start must present that
//! same key, until an operator resets it.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

use crate::reason_codes::StoredReason;
use crate::transcoding::threads::ExecutorThreads;
use crate::transcoding::workers::{
    ENROLMENT_TOKEN_LIFETIME, FfmpegSource, TranscodeWorker, WorkerEnrolment, enrolment_token_hash,
    new_enrolment_token,
};
use crate::{AppError, AppResult, AppUseCase};

/// Reason codes for serving a worker Scryer started.
pub mod refusal {
    crate::reason_codes! {
        /// Why a worker Scryer started is not connected.
        pub enum StartedWorkerReason {
            /// Scryer's worker link is not up, so there is nothing to serve a
            /// started worker on.
            LinkDown => "TRANSCODE_STARTED_WORKER_LINK_DOWN",
            /// The worker's record was revoked; it is not started.
            Revoked => "TRANSCODE_STARTED_WORKER_REVOKED",
            /// The worker presented a key other than the one its record keeps.
            KeyMismatch => "TRANSCODE_STARTED_WORKER_KEY_MISMATCH",
            /// The worker speaks a link protocol Scryer does not.
            ProtocolMismatch => "TRANSCODE_STARTED_WORKER_PROTOCOL_MISMATCH",
            /// The worker's link handshake failed for another reason.
            HandshakeFailed => "TRANSCODE_STARTED_WORKER_HANDSHAKE_FAILED",
            /// The worker did not answer on its link in time.
            LinkTimeout => "TRANSCODE_STARTED_WORKER_LINK_TIMEOUT",
            /// There is no started worker with this executor id.
            NotFound => "TRANSCODE_STARTED_WORKER_NOT_FOUND",
        }
    }
}

/// The argument a worker Scryer starts itself gets for disc reading, or
/// `None` for no argument: `optical` is whether Scryer reads discs on it.
pub fn optical_argument(optical: bool) -> Option<&'static str> {
    match optical {
        true => Some("--optical"),
        false => None,
    }
}

/// The executor id of a worker Scryer starts: `<kind>:<id>`. An enrolled
/// worker's id is a UUID, which never holds a colon, so the two never meet.
pub fn started_worker_id(kind: &str, id: &str) -> String {
    format!("{kind}:{id}")
}

/// Whether an executor id names a worker Scryer starts: one over SSH
/// (`<kind>:<id>`) or the local one.
pub fn is_started_worker_id(id: &str) -> bool {
    id.contains(':') || crate::transcoding::local_ffmpeg::is_local(id)
}

/// A stream a started worker's link runs on.
pub trait WorkerStream: AsyncRead + AsyncWrite + Unpin + Send + 'static {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send + 'static> WorkerStream for T {}

/// Which worker record a started worker is, and the token that ties its
/// key to that record on its first start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartedWorker {
    pub worker_id: String,
    /// `Some` until the record holds a key: the worker's key is given to
    /// the record with it. `None` afterwards, when only the record's own
    /// key is taken.
    pub token: Option<String>,
    /// What a key other than the record's does.
    pub key_policy: StartedKeyPolicy,
}

/// What a started worker presenting a key other than its record's does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartedKeyPolicy {
    /// It is refused (`TRANSCODE_STARTED_WORKER_KEY_MISMATCH`) until an
    /// operator resets the record's key. For a worker on another machine.
    #[default]
    FirstKey,
    /// The record takes the presented key. Only for a worker that is
    /// Scryer's own child on a private pipe, whose key lives in a scratch
    /// folder that can be lost.
    PresentedKey,
}

/// The seat of a worker Scryer starts: its executor id, and the threads its
/// record copies. Keep one for as long as the worker is kept running: it
/// holds the first-start token in memory, so starting again does not write
/// the record again.
#[derive(Debug)]
pub struct StartedWorkerSeat {
    pub executor_id: String,
    cpu_threads: Mutex<ExecutorThreads>,
    minted: Mutex<Option<(String, DateTime<Utc>)>>,
    key_policy: StartedKeyPolicy,
}

impl StartedWorkerSeat {
    pub fn new(executor_id: String, cpu_threads: ExecutorThreads) -> Self {
        Self {
            executor_id,
            cpu_threads: Mutex::new(cpu_threads),
            minted: Mutex::new(None),
            key_policy: StartedKeyPolicy::default(),
        }
    }

    /// The seat, with what a key other than the record's does.
    pub fn with_key_policy(mut self, key_policy: StartedKeyPolicy) -> Self {
        self.key_policy = key_policy;
        self
    }

    /// The threads the record copies.
    pub fn cpu_threads(&self) -> ExecutorThreads {
        *self.cpu_threads.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Change the threads the record copies; the record follows at the next
    /// start, or at once through [`AppUseCase::sync_started_worker`].
    pub fn set_cpu_threads(&self, cpu_threads: ExecutorThreads) {
        *self.cpu_threads.lock().unwrap_or_else(|p| p.into_inner()) = cpu_threads;
    }

    fn minted(&self) -> Option<String> {
        let minted = self.minted.lock().unwrap_or_else(|p| p.into_inner());
        minted
            .as_ref()
            .filter(|(_, expires)| *expires > Utc::now())
            .map(|(token, _)| token.clone())
    }

    fn keep(&self, token: String, expires: DateTime<Utc>) {
        *self.minted.lock().unwrap_or_else(|p| p.into_inner()) = Some((token, expires));
    }
}

pub fn link_down() -> AppError {
    AppError::validation_refused(
        refusal::StartedWorkerReason::LinkDown,
        "The transcode worker link is not running, so a started worker cannot be served.",
    )
}

pub fn revoked() -> AppError {
    AppError::validation_refused(
        refusal::StartedWorkerReason::Revoked,
        "This worker was revoked.",
    )
}

impl AppUseCase {
    /// The worker record the seat's worker is. The first start makes it,
    /// awaiting the worker's key; a record takes the seat's threads when
    /// they changed. Writes only when the record is missing, its first-start
    /// token is not in hand or has expired, or its threads changed. Call it
    /// before the worker is launched, so a revoked worker is not.
    pub async fn started_worker_seat(&self, seat: &StartedWorkerSeat) -> AppResult<StartedWorker> {
        let workers = &self.services.config.transcode_workers;
        let cpu_threads = seat.cpu_threads();
        let record = workers.get(&seat.executor_id).await?;
        if let Some(worker) = &record {
            if worker.revoked_at.is_some() {
                return Err(revoked());
            }
            copy_threads(self, worker, cpu_threads).await?;
            if worker.enrolment == WorkerEnrolment::Enrolled {
                return Ok(StartedWorker {
                    worker_id: worker.id.clone(),
                    token: None,
                    key_policy: seat.key_policy,
                });
            }
            if let Some(token) = seat.minted() {
                return Ok(StartedWorker {
                    worker_id: worker.id.clone(),
                    token: Some(token),
                    key_policy: seat.key_policy,
                });
            }
            // A first start that never finished, whose token is no longer in
            // hand, is made again with a fresh token.
            workers.remove(&seat.executor_id).await?;
        }
        let (token, expires) = self
            .await_started_worker_key(&seat.executor_id, cpu_threads)
            .await?;
        seat.keep(token.clone(), expires);
        Ok(StartedWorker {
            worker_id: seat.executor_id.clone(),
            token: Some(token),
            key_policy: seat.key_policy,
        })
    }

    /// Make a started worker's record anew, awaiting the key its worker
    /// presents with the token returned. Its threads are `cpu_threads`.
    async fn await_started_worker_key(
        &self,
        executor_id: &str,
        cpu_threads: ExecutorThreads,
    ) -> AppResult<(String, DateTime<Utc>)> {
        let workers = &self.services.config.transcode_workers;
        let token = new_enrolment_token()?;
        let now = Utc::now();
        let expires = now + ENROLMENT_TOKEN_LIFETIME;
        let worker = TranscodeWorker {
            id: executor_id.to_string(),
            name: executor_id.to_string(),
            enrolment: WorkerEnrolment::Awaiting,
            enrolment_expires_at: Some(expires),
            approved: false,
            public_key: None,
            created_at: now,
            revoked_at: None,
            last_heartbeat_at: None,
            worker_version: None,
            protocol_version: None,
            protocol_min_version: None,
            current_run_id: None,
            ffmpeg_release: None,
            ffmpeg_source: FfmpegSource::Unknown,
            check_in: None,
            cpu_threads,
        };
        workers.create(worker, enrolment_token_hash(&token)).await?;
        if cpu_threads != ExecutorThreads::default() {
            workers.set_cpu_threads(executor_id, cpu_threads).await?;
        }
        Ok((token, expires))
    }

    /// For a started worker whose seat takes the presented key
    /// ([`StartedKeyPolicy::PresentedKey`]): forget its record's key and
    /// return a token that gives the record the key its worker presents.
    /// The record keeps its threads. Called by the link during that
    /// worker's handshake.
    pub async fn rekey_started_worker(&self, executor_id: &str) -> AppResult<String> {
        let workers = &self.services.config.transcode_workers;
        let Some(worker) = workers.get(executor_id).await? else {
            return Err(AppError::validation_refused(
                refusal::StartedWorkerReason::NotFound,
                "There is no started worker to give a new key.",
            ));
        };
        if worker.revoked_at.is_some() {
            return Err(revoked());
        }
        workers.remove(executor_id).await?;
        let (token, _) = self
            .await_started_worker_key(executor_id, worker.cpu_threads)
            .await?;
        info!(worker_id = %executor_id, "a started transcode worker's record took the key it presented");
        Ok(token)
    }

    /// Bring a started worker's record, if it has one, to the threads
    /// given, writing only when they differ.
    pub async fn sync_started_worker(
        &self,
        executor_id: &str,
        cpu_threads: ExecutorThreads,
    ) -> AppResult<()> {
        if let Some(worker) = self
            .services
            .config
            .transcode_workers
            .get(executor_id)
            .await?
        {
            copy_threads(self, &worker, cpu_threads).await?;
        }
        Ok(())
    }

    /// Serve a started worker on `io`, as the record
    /// [`Self::started_worker_seat`] settled, until its stream ends. `peer`
    /// describes the stream for the log.
    pub async fn serve_started_worker(
        &self,
        started: StartedWorker,
        peer: &str,
        io: Box<dyn WorkerStream>,
    ) -> AppResult<()> {
        let connections = self.services.config.transcode_worker_connections.clone();
        if connections.core_fingerprint().is_none() {
            return Err(link_down());
        }
        connections
            .serve_started(started, peer.to_string(), io)
            .await
    }

    /// The fingerprint a started worker pins Scryer's link key to, when the
    /// link is up.
    pub fn started_worker_core_fingerprint(&self) -> AppResult<String> {
        self.services
            .config
            .transcode_worker_connections
            .core_fingerprint()
            .ok_or_else(link_down)
    }

    /// Forget the key a started worker's record keeps, so the next start
    /// takes the key that worker presents then. The caller stops the
    /// worker, which ends its live connection; the link is not told the
    /// worker ended, as that is for good and the record comes back under
    /// the same id. The caller checks the actor's permission.
    pub(crate) async fn reset_started_worker_key(&self, executor_id: &str) -> AppResult<()> {
        let workers = &self.services.config.transcode_workers;
        match workers.get(executor_id).await? {
            None => Err(AppError::validation_refused(
                refusal::StartedWorkerReason::NotFound,
                "There is no started worker to reset.",
            )),
            Some(worker) if worker.revoked_at.is_some() => Err(revoked()),
            Some(_) => {
                workers.remove(executor_id).await?;
                info!(worker_id = %executor_id, "reset a started transcode worker's key");
                self.ring_transcode_queue();
                Ok(())
            }
        }
    }

    /// Remove a started worker's record, ending its live connection. Nothing
    /// to remove is not an error.
    pub(crate) async fn remove_started_worker(&self, executor_id: &str) -> AppResult<()> {
        let workers = &self.services.config.transcode_workers;
        if workers.get(executor_id).await?.is_none() {
            return Ok(());
        }
        self.services
            .config
            .transcode_worker_connections
            .end_connections(executor_id)
            .await;
        workers.remove(executor_id).await?;
        self.services
            .config
            .transcode_worker_metrics
            .forget(executor_id);
        self.ring_transcode_queue();
        Ok(())
    }
}

/// The first wait before a started worker is started again.
const FIRST_BACKOFF: Duration = Duration::from_secs(1);
/// The longest wait before a started worker is started again.
const MAX_BACKOFF: Duration = Duration::from_secs(60);
/// A worker that ran at least this long starts again after the first wait.
const STEADY_RUN: Duration = Duration::from_secs(60);
/// How long a worker told to stop is given to end on its own: the worker's
/// own bound for its passes to end, plus the bound each pass gives its
/// ffmpeg. Ended sooner, a stop Scryer asked for is counted as a crash.
pub const STOP_GRACE: Duration = scryer_transcode_link::exit::STOP_BOUND
    .saturating_add(scryer_transcode_run::supervise::STOP_WAIT);
/// How long past its grace a stopped worker's runner is given to end it by
/// force before its task is dropped.
const STOP_FORCE_WAIT: Duration = Duration::from_secs(10);

/// How one run of a started worker ended.
pub enum RunOnce<E> {
    /// The stop token was cancelled and the worker is ended: the loop
    /// returns.
    Stopped,
    /// The worker ended, or could not be started: it is started again after
    /// a wait.
    Exited(E),
    /// The worker ended and must not be started again: the loop returns.
    /// An exit whose reason is [`refusal::StartedWorkerReason::Revoked`] or
    /// [`refusal::StartedWorkerReason::KeyMismatch`] is final either way.
    Final(E),
}

crate::reason_union! {
    /// Why a started worker's last run ended.
    pub enum ExitReason {
        /// A reason every started worker shares.
        Started(refusal::StartedWorkerReason),
        /// How the local worker's process ended.
        Local(crate::transcoding::local_worker::LocalWorkerExit),
        /// Why an SSH host's worker could not run.
        SshWorker(crate::transcoding::ssh_workers::refusal::SshWorkerReason),
        /// Why the SSH host could not be used.
        SshHost(crate::transcoding::ssh_hosts::refusal::SshHostReason),
    }
}

/// How one run of a started worker ended, as the loop reads it.
pub trait StartedWorkerExit: std::fmt::Display + Send {
    /// The run's reason code, when it failed with one. A run that ended
    /// with [`refusal::StartedWorkerReason::Revoked`] or [`refusal::StartedWorkerReason::KeyMismatch`] is never
    /// started again.
    fn reason(&self) -> Option<StoredReason<ExitReason>>;
}

/// How a started worker is run: over an SSH session, as a child process, or
/// any other way that yields a stream. The supervising loop owns only the
/// waits between runs.
#[async_trait]
pub trait StartedWorkerRunner: Send + Sync + 'static {
    /// How one run ended; the loop logs it once and hands it to
    /// [`Self::exited`].
    type Exit: StartedWorkerExit;

    /// The threads the worker's record copies, read before each start. The
    /// record is written only when they changed. By default, the seat's.
    async fn cpu_threads(&self, seat: &StartedWorkerSeat) -> ExecutorThreads {
        seat.cpu_threads()
    }

    /// Start the worker once and serve it until it ends or `stop` is
    /// cancelled. Ending the worker on a stop, gracefully and then by
    /// force, is the runner's; it returns promptly once `stop` is
    /// cancelled.
    async fn run_once(
        &self,
        seat: &StartedWorkerSeat,
        stop: &CancellationToken,
    ) -> RunOnce<Self::Exit>;

    /// How long the worker is given to end on its own once told to stop,
    /// before the runner ends it by force. By default [`STOP_GRACE`].
    fn stop_grace(&self) -> Duration {
        STOP_GRACE
    }

    /// Told of each exit, to keep the last one for a status.
    fn exited(&self, _exit: &Self::Exit) {}

    /// Told when the loop starts waiting before the next run (`Some`, with
    /// when the wait ends), and when the wait ends or the loop returns
    /// (`None`). For a status only.
    fn waiting(&self, _until: Option<DateTime<Utc>>) {}
}

/// What Scryer knows of a started worker beyond its record, in memory
/// only: why its last run ended, and when it starts again while it waits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartedWorkerState {
    /// The code of the last failed run; `None` after a clean end.
    pub last_exit_reason: Option<StoredReason<ExitReason>>,
    /// That failure's sentence, for people.
    pub last_exit_message: Option<String>,
    /// When the worker is started again, while Scryer waits to.
    pub starting_again_at: Option<DateTime<Utc>>,
}

/// The started workers Scryer keeps running, by executor id.
#[derive(Default)]
pub struct StartedWorkers {
    running: Mutex<HashMap<String, Running>>,
    states: Mutex<HashMap<String, StartedWorkerState>>,
    /// Workers Scryer started again with new launch settings since the last
    /// dispatch pass: their running jobs go back without a loss.
    restarted: Mutex<HashSet<String>>,
    /// Held across reading the SSH hosts and bringing their workers in
    /// line, so changes made close together are applied one at a time, in
    /// order, each on what the store holds then.
    pub(crate) ssh_reconcile: tokio::sync::Mutex<()>,
}

struct Running {
    /// What the launch depends on: a change starts the worker again.
    key: String,
    seat: Arc<StartedWorkerSeat>,
    /// The runner's [`StartedWorkerRunner::stop_grace`].
    stop_grace: Duration,
    stop: CancellationToken,
    task: tokio::task::JoinHandle<()>,
}

impl StartedWorkers {
    fn take(&self, executor_id: &str) -> Option<Running> {
        self.running
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(executor_id)
    }

    /// The workers started again with new launch settings since the last
    /// call; the dispatch pass gives their running jobs back.
    pub(crate) fn take_restarted(&self) -> HashSet<String> {
        std::mem::take(&mut *self.restarted.lock().unwrap_or_else(|p| p.into_inner()))
    }

    /// The executor ids kept running.
    pub fn ids(&self) -> Vec<String> {
        self.running
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .keys()
            .cloned()
            .collect()
    }

    /// What is known of a started worker beyond its record.
    pub fn state(&self, executor_id: &str) -> StartedWorkerState {
        self.states
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(executor_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Change what is known of a started worker; a runner calls this from
    /// its [`StartedWorkerRunner::exited`] and
    /// [`StartedWorkerRunner::waiting`].
    pub fn update_state(&self, executor_id: &str, change: impl FnOnce(&mut StartedWorkerState)) {
        let mut states = self.states.lock().unwrap_or_else(|p| p.into_inner());
        change(states.entry(executor_id.to_string()).or_default());
    }

    fn forget_state(&self, executor_id: &str) {
        self.states
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(executor_id);
    }

    /// The seat of a worker kept running.
    pub fn seat(&self, executor_id: &str) -> Option<Arc<StartedWorkerSeat>> {
        self.running
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(executor_id)
            .map(|running| running.seat.clone())
    }
}

impl AppUseCase {
    /// Keep a started worker running, run by `runner`. `key` names what the
    /// run depends on: a worker kept with the same key is left as it is,
    /// even when it ended by itself (a revoked one); one with another key is
    /// stopped and started again. The seat's threads are taken either way.
    /// Stopping the old one can take up to its stop grace (90 seconds), so
    /// do not await this on a dispatch pass or a request path; spawn it.
    pub async fn keep_started_worker<R: StartedWorkerRunner>(
        &self,
        seat: StartedWorkerSeat,
        key: String,
        runner: Arc<R>,
    ) {
        let started = &self.transcode_queue().started;
        {
            let running = started.running.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(kept) = running.get(&seat.executor_id)
                && kept.key == key
            {
                kept.seat.set_cpu_threads(seat.cpu_threads());
                return;
            }
        }
        let replacing = started
            .running
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains_key(&seat.executor_id);
        if replacing {
            started
                .restarted
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .insert(seat.executor_id.clone());
        }
        self.stop_started_worker(&seat.executor_id).await;
        let seat = Arc::new(seat);
        let stop_grace = runner.stop_grace();
        let stop = CancellationToken::new();
        let task = {
            let seat = seat.clone();
            let stop = stop.clone();
            tokio::spawn(async move { run_started_worker(&seat, runner.as_ref(), &stop).await })
        };
        let previous = started
            .running
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(
                seat.executor_id.clone(),
                Running {
                    key,
                    seat,
                    stop_grace,
                    stop,
                    task,
                },
            );
        // Two keeps of one worker at once: the later one wins.
        if let Some(previous) = previous {
            previous.stop.cancel();
        }
        // The dispatcher offers the worker again.
        self.ring_transcode_queue();
    }

    /// Stop a started worker Scryer keeps running, and wait for it to end:
    /// up to its stop grace (90 seconds by default) and a short wait for the runner to end it by force, after which its task is dropped.
    /// Do not await this on a dispatch pass or a request path; spawn it.
    pub async fn stop_started_worker(&self, executor_id: &str) {
        self.stop_started(vec![executor_id.to_string()]).await;
    }

    /// Stop every started worker Scryer keeps running: Scryer is stopping.
    /// Every worker is told at once, and all are given one stop grace.
    pub async fn stop_started_workers(&self) {
        self.stop_started(self.transcode_queue().started.ids())
            .await;
    }

    async fn stop_started(&self, executor_ids: Vec<String>) {
        let started = &self.transcode_queue().started;
        let stopping: Vec<(String, Running)> = executor_ids
            .into_iter()
            .filter_map(|id| started.take(&id).map(|running| (id, running)))
            .collect();
        if stopping.is_empty() {
            return;
        }
        for (_, running) in &stopping {
            running.stop.cancel();
        }
        // The dispatcher no longer offers them: their running jobs go back.
        self.ring_transcode_queue();
        // Every worker is told at once, and all are waited for under the
        // longest grace, with time after it for a runner to end its worker
        // by force.
        let grace = stopping
            .iter()
            .map(|(_, running)| running.stop_grace)
            .max()
            .unwrap_or(STOP_GRACE);
        let deadline = tokio::time::Instant::now() + grace + STOP_FORCE_WAIT;
        for (executor_id, running) in stopping {
            let mut task = running.task;
            if tokio::time::timeout_at(deadline, &mut task).await.is_err() {
                warn!(worker_id = %executor_id, "a started transcode worker did not stop in time");
                task.abort();
            }
            started.forget_state(&executor_id);
        }
        self.transcode_queue().note_workers_changed();
    }
}

/// Run a started worker, and run it again after a wait that grows while
/// runs keep ending soon, until `stop` is cancelled or a run is final. A run
/// that could not start waits the same way. Logs one line per exit and
/// writes nothing itself.
pub async fn run_started_worker<R: StartedWorkerRunner + ?Sized>(
    seat: &StartedWorkerSeat,
    runner: &R,
    stop: &CancellationToken,
) {
    run_started_worker_loop(seat, runner, stop).await;
    runner.waiting(None);
}

async fn run_started_worker_loop<R: StartedWorkerRunner + ?Sized>(
    seat: &StartedWorkerSeat,
    runner: &R,
    stop: &CancellationToken,
) {
    let mut backoff = FIRST_BACKOFF;
    // The last exit's reason: the same one again is logged at debug.
    let mut last_reason: Option<StoredReason<ExitReason>> = None;
    while !stop.is_cancelled() {
        seat.set_cpu_threads(runner.cpu_threads(seat).await);
        let started = tokio::time::Instant::now();
        match runner.run_once(seat, stop).await {
            RunOnce::Stopped => return,
            RunOnce::Exited(exit)
                if !exit.reason().is_some_and(|reason| is_final_reason(&reason)) =>
            {
                let reason = exit.reason();
                if reason.is_some() && reason == last_reason {
                    debug!(worker_id = %seat.executor_id, exit = %exit, "a started transcode worker ended again for the same reason");
                } else {
                    info!(worker_id = %seat.executor_id, exit = %exit, "a started transcode worker ended");
                }
                last_reason = reason;
                runner.exited(&exit);
            }
            RunOnce::Exited(exit) | RunOnce::Final(exit) => {
                warn!(worker_id = %seat.executor_id, exit = %exit, "a started transcode worker ended and is not started again");
                runner.exited(&exit);
                return;
            }
        }
        if started.elapsed() >= STEADY_RUN {
            backoff = FIRST_BACKOFF;
        }
        runner.waiting(
            chrono::TimeDelta::from_std(backoff)
                .ok()
                .map(|wait| Utc::now() + wait),
        );
        tokio::select! {
            () = stop.cancelled() => return,
            () = tokio::time::sleep(backoff) => {}
        }
        runner.waiting(None);
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

/// A run that ended for this reason is never started again by the loop:
/// the record was revoked, or it keeps another key until an administrator
/// resets it.
fn is_final_reason(reason: &StoredReason<ExitReason>) -> bool {
    matches!(
        reason.known(),
        Some(ExitReason::Started(
            refusal::StartedWorkerReason::Revoked | refusal::StartedWorkerReason::KeyMismatch
        ))
    )
}

async fn copy_threads(
    app: &AppUseCase,
    worker: &TranscodeWorker,
    cpu_threads: ExecutorThreads,
) -> AppResult<()> {
    if worker.cpu_threads != cpu_threads {
        app.services
            .config
            .transcode_workers
            .set_cpu_threads(&worker.id, cpu_threads)
            .await?;
    }
    Ok(())
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    /// What the fake runner was told, in order, with the paused clock's
    /// time since the test began.
    #[derive(Debug, PartialEq, Eq)]
    enum Seen {
        Ran(Duration, ExecutorThreads),
        Exited(String),
        Waiting(Duration),
        Waited,
    }

    /// Ends each run as `ends` says, in order; past the end of the list a
    /// run lasts until the stop.
    struct Fake {
        began: tokio::time::Instant,
        ends: Mutex<std::collections::VecDeque<RunOnce<String>>>,
        threads: Mutex<Vec<ExecutorThreads>>,
        seen: Mutex<Vec<Seen>>,
    }

    impl Fake {
        fn new(ends: Vec<RunOnce<String>>, threads: Vec<ExecutorThreads>) -> Self {
            Self {
                began: tokio::time::Instant::now(),
                ends: Mutex::new(ends.into()),
                threads: Mutex::new(threads),
                seen: Mutex::new(Vec::new()),
            }
        }

        fn saw(&self, seen: Seen) {
            self.seen.lock().unwrap().push(seen);
        }

        fn seen(&self) -> Vec<Seen> {
            std::mem::take(&mut *self.seen.lock().unwrap())
        }
    }

    impl StartedWorkerExit for String {
        fn reason(&self) -> Option<StoredReason<ExitReason>> {
            self.strip_prefix("reason:").map(StoredReason::parse)
        }
    }

    #[async_trait]
    impl StartedWorkerRunner for Fake {
        type Exit = String;

        async fn cpu_threads(&self, seat: &StartedWorkerSeat) -> ExecutorThreads {
            let mut threads = self.threads.lock().unwrap();
            if threads.is_empty() {
                seat.cpu_threads()
            } else {
                threads.remove(0)
            }
        }

        async fn run_once(
            &self,
            seat: &StartedWorkerSeat,
            stop: &CancellationToken,
        ) -> RunOnce<String> {
            self.saw(Seen::Ran(self.began.elapsed(), seat.cpu_threads()));
            let end = self.ends.lock().unwrap().pop_front();
            match end {
                Some(end) => end,
                None => {
                    stop.cancelled().await;
                    RunOnce::Stopped
                }
            }
        }

        fn exited(&self, exit: &String) {
            self.saw(Seen::Exited(exit.clone()));
        }

        fn waiting(&self, until: Option<DateTime<Utc>>) {
            self.saw(match until {
                Some(until) => {
                    let wait = (until - Utc::now()).to_std().unwrap_or_default();
                    // Whole seconds: the wall clock moved a little since.
                    Seen::Waiting(Duration::from_secs(
                        (wait.as_millis() as u64).div_ceil(1000),
                    ))
                }
                None => Seen::Waited,
            });
        }
    }

    fn secs(secs: u64) -> Duration {
        Duration::from_secs(secs)
    }

    #[tokio::test(start_paused = true)]
    async fn a_worker_that_keeps_ending_waits_longer_each_time_and_a_final_end_stops_it() {
        let seat = StartedWorkerSeat::new("ssh:synthetic-host".into(), ExecutorThreads::Automatic);
        let runner = Fake::new(
            vec![
                RunOnce::Exited("first".into()),
                RunOnce::Exited("second".into()),
                RunOnce::Final("revoked".into()),
            ],
            vec![
                ExecutorThreads::Automatic,
                ExecutorThreads::Count(2),
                ExecutorThreads::Count(4),
            ],
        );
        let stop = CancellationToken::new();
        run_started_worker(&seat, &runner, &stop).await;
        assert_eq!(
            runner.seen(),
            vec![
                Seen::Ran(secs(0), ExecutorThreads::Automatic),
                Seen::Exited("first".into()),
                Seen::Waiting(secs(1)),
                Seen::Waited,
                // The threads are read again before each start.
                Seen::Ran(secs(1), ExecutorThreads::Count(2)),
                Seen::Exited("second".into()),
                Seen::Waiting(secs(2)),
                Seen::Waited,
                Seen::Ran(secs(3), ExecutorThreads::Count(4)),
                Seen::Exited("revoked".into()),
                // A final end is not started again, and the status is
                // cleared of any wait.
                Seen::Waited,
            ]
        );
        assert_eq!(seat.cpu_threads(), ExecutorThreads::Count(4));
    }

    #[tokio::test(start_paused = true)]
    async fn a_revoked_or_mismatched_key_end_is_never_started_again() {
        for reason in [
            refusal::StartedWorkerReason::Revoked.code(),
            refusal::StartedWorkerReason::KeyMismatch.code(),
        ] {
            let seat =
                StartedWorkerSeat::new("ssh:synthetic-host".into(), ExecutorThreads::Automatic);
            let end = format!("reason:{reason}");
            let runner = Fake::new(vec![RunOnce::Exited(end.clone())], Vec::new());
            let stop = CancellationToken::new();
            run_started_worker(&seat, &runner, &stop).await;
            assert_eq!(
                runner.seen(),
                vec![
                    Seen::Ran(secs(0), ExecutorThreads::Automatic),
                    Seen::Exited(end),
                    Seen::Waited,
                ],
                "{reason}"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn the_wait_doubles_up_to_a_minute() {
        let seat = StartedWorkerSeat::new("ssh:synthetic-host".into(), ExecutorThreads::Automatic);
        let ends = (0..8)
            .map(|run| RunOnce::Exited(format!("run {run}")))
            .chain([RunOnce::Final("revoked".into())])
            .collect();
        let runner = Fake::new(ends, Vec::new());
        let stop = CancellationToken::new();
        run_started_worker(&seat, &runner, &stop).await;
        let waits = runner
            .seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Waiting(wait) => Some(wait.as_secs()),
                _ => None,
            })
            .collect::<Vec<_>>();
        // Every run ended at once, so the wait doubles each time, up to a
        // minute.
        assert_eq!(waits, vec![1, 2, 4, 8, 16, 32, 60, 60]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_stop_during_a_wait_or_a_run_returns_at_once() {
        let seat = StartedWorkerSeat::new("ssh:synthetic-host".into(), ExecutorThreads::Automatic);
        let runner = Arc::new(Fake::new(vec![RunOnce::Exited("ended".into())], Vec::new()));
        let stop = CancellationToken::new();
        let task = {
            let (runner, stop) = (runner.clone(), stop.clone());
            tokio::spawn(async move { run_started_worker(&seat, runner.as_ref(), &stop).await })
        };
        // Wait for the loop to be in its wait, then stop it.
        while !runner
            .seen
            .lock()
            .unwrap()
            .contains(&Seen::Waiting(secs(1)))
        {
            tokio::task::yield_now().await;
        }
        let at = tokio::time::Instant::now();
        stop.cancel();
        task.await.expect("the loop ended");
        assert_eq!(at.elapsed(), Duration::ZERO, "no wait after the stop");
        assert_eq!(runner.seen().last(), Some(&Seen::Waited));

        let seat = StartedWorkerSeat::new("ssh:synthetic-host".into(), ExecutorThreads::Automatic);
        let runner = Arc::new(Fake::new(Vec::new(), Vec::new()));
        let stop = CancellationToken::new();
        let task = {
            let (runner, stop) = (runner.clone(), stop.clone());
            tokio::spawn(async move { run_started_worker(&seat, runner.as_ref(), &stop).await })
        };
        while runner.seen.lock().unwrap().is_empty() {
            tokio::task::yield_now().await;
        }
        stop.cancel();
        task.await.expect("the loop ended");
        assert_eq!(
            runner.seen(),
            vec![Seen::Ran(secs(0), ExecutorThreads::Automatic), Seen::Waited],
            "a stopped run is not started again and logs no exit"
        );
    }

    #[test]
    fn reason_codes_are_distinct_and_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for code in refusal::StartedWorkerReason::CODES {
            assert!(code.starts_with("TRANSCODE_STARTED_WORKER_"), "{code}");
            assert!(seen.insert(code), "{code} twice");
        }
    }
}
