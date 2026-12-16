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

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::transcoding::threads::ExecutorThreads;
use crate::transcoding::workers::{
    ENROLMENT_TOKEN_LIFETIME, FfmpegSource, TranscodeWorker, WorkerEnrolment, enrolment_token_hash,
    new_enrolment_token,
};
use crate::{AppError, AppResult, AppUseCase};

/// Reason codes for serving a worker Scryer started.
pub mod refusal {
    /// Scryer's worker link is not up, so there is nothing to serve a
    /// started worker on.
    pub const LINK_DOWN: &str = "TRANSCODE_STARTED_WORKER_LINK_DOWN";
    /// The worker's record was revoked; it is not started.
    pub const REVOKED: &str = "TRANSCODE_STARTED_WORKER_REVOKED";
    /// The worker presented a key other than the one its record keeps.
    pub const KEY_MISMATCH: &str = "TRANSCODE_STARTED_WORKER_KEY_MISMATCH";
    /// The worker speaks a link protocol Scryer does not.
    pub const PROTOCOL_MISMATCH: &str = "TRANSCODE_STARTED_WORKER_PROTOCOL_MISMATCH";
    /// The worker's link handshake failed for another reason.
    pub const HANDSHAKE_FAILED: &str = "TRANSCODE_STARTED_WORKER_HANDSHAKE_FAILED";
    /// There is no started worker with this executor id.
    pub const NOT_FOUND: &str = "TRANSCODE_STARTED_WORKER_NOT_FOUND";

    pub const ALL: &[&str] = &[
        LINK_DOWN,
        REVOKED,
        KEY_MISMATCH,
        PROTOCOL_MISMATCH,
        HANDSHAKE_FAILED,
        NOT_FOUND,
    ];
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
}

impl StartedWorkerSeat {
    pub fn new(executor_id: String, cpu_threads: ExecutorThreads) -> Self {
        Self {
            executor_id,
            cpu_threads: Mutex::new(cpu_threads),
            minted: Mutex::new(None),
        }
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
        refusal::LINK_DOWN,
        "The transcode worker link is not running, so a started worker cannot be served.",
    )
}

pub fn revoked() -> AppError {
    AppError::validation_refused(refusal::REVOKED, "This worker was revoked.")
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
                });
            }
            if let Some(token) = seat.minted() {
                return Ok(StartedWorker {
                    worker_id: worker.id.clone(),
                    token: Some(token),
                });
            }
            // A first start that never finished, whose token is no longer in
            // hand, is made again with a fresh token.
            workers.remove(&seat.executor_id).await?;
        }
        let token = new_enrolment_token()?;
        let now = Utc::now();
        let expires = now + ENROLMENT_TOKEN_LIFETIME;
        let worker = TranscodeWorker {
            id: seat.executor_id.clone(),
            name: seat.executor_id.clone(),
            enrolment: WorkerEnrolment::Awaiting,
            enrolment_expires_at: Some(expires),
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
            workers
                .set_cpu_threads(&seat.executor_id, cpu_threads)
                .await?;
        }
        seat.keep(token.clone(), expires);
        Ok(StartedWorker {
            worker_id: seat.executor_id.clone(),
            token: Some(token),
        })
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
    /// takes the key that worker presents then. Its live connection ends.
    /// The caller checks the actor's permission.
    pub(crate) async fn reset_started_worker_key(&self, executor_id: &str) -> AppResult<()> {
        let workers = &self.services.config.transcode_workers;
        match workers.get(executor_id).await? {
            None => Err(AppError::validation_refused(
                refusal::NOT_FOUND,
                "There is no started worker to reset.",
            )),
            Some(worker) if worker.revoked_at.is_some() => Err(revoked()),
            Some(_) => {
                self.services
                    .config
                    .transcode_worker_connections
                    .end_connections(executor_id)
                    .await;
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
/// How long a worker being stopped is given to end before its task is
/// dropped.
const STOP_WAIT: Duration = Duration::from_secs(30);

/// How one run of a started worker ended.
pub enum RunOnce<E> {
    /// The stop token was cancelled and the worker is ended: the loop
    /// returns.
    Stopped,
    /// The worker ended, or could not be started: it is started again after
    /// a wait.
    Exited(E),
    /// The worker ended and must not be started again (its record was
    /// revoked): the loop returns.
    Final(E),
}

/// How a started worker is run: over an SSH session, as a child process, or
/// any other way that yields a stream. The supervising loop owns only the
/// waits between runs.
#[async_trait]
pub trait StartedWorkerRunner: Send + Sync + 'static {
    /// How one run ended; the loop logs it once and hands it to
    /// [`Self::exited`].
    type Exit: std::fmt::Display + Send;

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
    pub last_exit_reason: Option<String>,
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
}

struct Running {
    /// What the launch depends on: a change starts the worker again.
    key: String,
    seat: Arc<StartedWorkerSeat>,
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
    /// Stopping the old one can take up to the stop grace (30 seconds), so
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
        self.stop_started_worker(&seat.executor_id).await;
        let seat = Arc::new(seat);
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
                    stop,
                    task,
                },
            );
        // Two keeps of one worker at once: the later one wins.
        if let Some(previous) = previous {
            previous.stop.cancel();
        }
    }

    /// Stop a started worker Scryer keeps running, and wait for it to end:
    /// up to the stop grace (30 seconds), after which its task is dropped.
    /// Do not await this on a dispatch pass or a request path; spawn it.
    pub async fn stop_started_worker(&self, executor_id: &str) {
        let Some(running) = self.transcode_queue().started.take(executor_id) else {
            return;
        };
        running.stop.cancel();
        let mut task = running.task;
        if tokio::time::timeout(STOP_WAIT, &mut task).await.is_err() {
            warn!(worker_id = %executor_id, "a started transcode worker did not stop in time");
            task.abort();
        }
        self.transcode_queue().started.forget_state(executor_id);
    }

    /// Stop every started worker Scryer keeps running: Scryer is stopping.
    pub async fn stop_started_workers(&self) {
        for executor_id in self.transcode_queue().started.ids() {
            self.stop_started_worker(&executor_id).await;
        }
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
    while !stop.is_cancelled() {
        seat.set_cpu_threads(runner.cpu_threads(seat).await);
        let started = tokio::time::Instant::now();
        match runner.run_once(seat, stop).await {
            RunOnce::Stopped => return,
            RunOnce::Exited(exit) => {
                info!(worker_id = %seat.executor_id, exit = %exit, "a started transcode worker ended");
                runner.exited(&exit);
            }
            RunOnce::Final(exit) => {
                warn!(worker_id = %seat.executor_id, exit = %exit, "a started transcode worker ended and is not started again");
                runner.exited(&exit);
                return;
            }
        }
        if started.elapsed() >= STEADY_RUN {
            backoff = FIRST_BACKOFF;
        }
        runner.waiting(chrono::TimeDelta::from_std(backoff).ok().map(|wait| Utc::now() + wait));
        tokio::select! {
            () = stop.cancelled() => return,
            () = tokio::time::sleep(backoff) => {}
        }
        runner.waiting(None);
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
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

#[cfg(test)]
mod tests {
    use super::refusal;

    #[test]
    fn reason_codes_are_distinct_and_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for code in refusal::ALL {
            assert!(code.starts_with("TRANSCODE_STARTED_WORKER_"), "{code}");
            assert!(seen.insert(code), "{code} twice");
        }
    }
}
