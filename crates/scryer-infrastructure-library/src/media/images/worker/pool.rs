//! The server side: one supervisor task per lane.
//!
//! The supervisor owns the lane's worker process and every job submitted to
//! the lane. It is a single task, so all of its state changes in one place:
//! it reacts to submissions, to frames from the worker, and to the one timer
//! that is due next (handshake, job deadline, respawn gap, idle retirement or
//! a memory sample). With no worker and nothing queued it waits on
//! submissions alone.

use super::frame::{self, Frame, FrameError, FrameLimits, MAX_BLOBS, MAX_INPUT_BYTES};
use super::memo::{self, PoisonMemo, Verdict};
use super::protocol::{
    self, Done, Hello, JobHeader, JobRef, KIND_CANCEL, KIND_DONE, KIND_DROPPED, KIND_HELLO,
    KIND_JOB, KIND_REFUSED, KIND_STARTED, Refused,
};
use super::{
    BreakerConfig, ImageJob, ImageJobOutput, InputDigest, JobSpec, Lane, LaneConfig, WORKER_ARG,
    child, limits,
};
use crate::error_reasons::{
    self, MEDIA_IMAGE_WORKER_CRASHED, MEDIA_IMAGE_WORKER_TIMED_OUT, MEDIA_IMAGE_WORKER_UNAVAILABLE,
};
use scryer_application::{AppError, AppResult, RefusalFact};
use std::collections::{BTreeMap, VecDeque};
use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;

/// How long the supervisor waits for a worker it stopped or retired to be
/// reaped before it kills it outright.
const REAP_BOUND: Duration = Duration::from_secs(10);
/// Frames buffered between the reader task and the supervisor.
const READER_BUFFER: usize = 8;

/// Why a new worker never became ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnFailure {
    /// The process could not be started.
    Spawn,
    /// The handshake did not arrive in time.
    HelloTimeout,
    /// The handshake named another protocol version or build.
    VersionMismatch,
    /// The worker sent something other than a valid handshake.
    BadHandshake,
    /// The worker exited before its handshake.
    ExitedBeforeHello,
}

/// A lane's observable state, published whenever it changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaneStatus {
    pub supervisor_running: bool,
    pub pid: Option<u32>,
    pub worker_ready: bool,
    /// Worker processes started so far.
    pub spawns: u64,
    /// Workers retired after their idle period.
    pub idle_exits: u64,
    /// Jobs refused because their worker stopped while running them.
    pub crashes: u64,
    /// Jobs refused because they passed their deadline.
    pub timeouts: u64,
    /// Jobs refused from the poison memo without reaching a worker.
    pub memo_refusals: u64,
    pub completed: u64,
    pub breaker_open: bool,
    pub last_spawn_failure: Option<SpawnFailure>,
    pub queued: usize,
    pub suspects: usize,
    pub in_flight: usize,
    pub started: usize,
}

/// The background and request lanes together.
pub struct ImageWorkerPool {
    background: WorkerLane,
    request: WorkerLane,
}

impl ImageWorkerPool {
    pub fn new(background: LaneConfig, request: LaneConfig) -> Self {
        Self {
            background: WorkerLane::new(LaneConfig {
                lane: Lane::Background,
                ..background
            }),
            request: WorkerLane::new(LaneConfig {
                lane: Lane::Request,
                ..request
            }),
        }
    }

    pub fn lane(&self, lane: Lane) -> &WorkerLane {
        match lane {
            Lane::Background => &self.background,
            Lane::Request => &self.request,
        }
    }

    pub async fn submit(&self, lane: Lane, job: ImageJob) -> AppResult<ImageJobOutput> {
        self.lane(lane).submit(job).await
    }

    pub async fn digest(&self, lane: Lane, bytes: Arc<[u8]>) -> AppResult<InputDigest> {
        self.lane(lane).digest(bytes).await
    }
}

/// One supervised worker and its queue. Dropping the lane retires its worker
/// once every outstanding submission has finished or been dropped.
pub struct WorkerLane {
    commands: mpsc::UnboundedSender<LaneRequest>,
    status: watch::Receiver<LaneStatus>,
    unstarted: std::sync::Mutex<Option<Supervisor>>,
    next_id: AtomicU64,
}

impl WorkerLane {
    pub fn new(mut config: LaneConfig) -> Self {
        config.threads = config.threads.clamp(1, child::MAX_THREADS);
        let (commands, receiver) = mpsc::unbounded_channel();
        let (status_tx, status) = watch::channel(LaneStatus::default());
        let supervisor = Supervisor {
            memo: PoisonMemo::new(config.poison_memo_capacity),
            breaker: Breaker::new(config.breaker.clone()),
            config,
            commands: receiver,
            status: status_tx,
            counters: LaneStatus::default(),
            queue: VecDeque::new(),
            suspects: VecDeque::new(),
            worker: None,
            next_spawn_at: None,
            generation: 0,
            replies: Vec::new(),
        };
        Self {
            commands,
            status,
            unstarted: std::sync::Mutex::new(Some(supervisor)),
            next_id: AtomicU64::new(1),
        }
    }

    /// A receiver of the lane's status.
    pub fn status(&self) -> watch::Receiver<LaneStatus> {
        self.status.clone()
    }

    /// Run `job` on the lane's worker.
    pub async fn submit(&self, job: ImageJob) -> AppResult<ImageJobOutput> {
        if job.inputs.len() > MAX_BLOBS || memo::input_len(&job.inputs) > MAX_INPUT_BYTES {
            return Err(AppError::Repository(format!(
                "image worker inputs exceed {MAX_BLOBS} blobs or {MAX_INPUT_BYTES} bytes"
            )));
        }
        let supervisor = self
            .unstarted
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if let Some(supervisor) = supervisor {
            tokio::spawn(supervisor.run());
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (reply, result) = oneshot::channel();
        if self
            .commands
            .send(LaneRequest::Submit(Pending { id, job, reply }))
            .is_err()
        {
            return Err(supervisor_stopped());
        }
        let mut guard = CancelOnDrop {
            id,
            commands: Some(self.commands.clone()),
        };
        let outcome = result.await;
        guard.commands = None;
        outcome.unwrap_or_else(|_| Err(supervisor_stopped()))
    }

    /// Length and BLAKE3 digest of `bytes`, computed by the worker.
    pub async fn digest(&self, bytes: Arc<[u8]>) -> AppResult<InputDigest> {
        let output = self
            .submit(ImageJob::new(JobSpec::Digest, vec![bytes]))
            .await?;
        InputDigest::from_meta(&output.meta)
            .ok_or_else(|| AppError::Repository("image worker digest result malformed".into()))
    }
}

fn supervisor_stopped() -> AppError {
    AppError::Repository("image worker supervisor stopped".into())
}

/// Tells the supervisor a submission was abandoned, so a queued job is not
/// run and an unstarted one is withdrawn from the worker.
struct CancelOnDrop {
    id: u64,
    commands: Option<mpsc::UnboundedSender<LaneRequest>>,
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if let Some(commands) = self.commands.take() {
            let _ = commands.send(LaneRequest::Cancel(self.id));
        }
    }
}

enum LaneRequest {
    Submit(Pending),
    Cancel(u64),
}

struct Pending {
    id: u64,
    job: ImageJob,
    reply: oneshot::Sender<AppResult<ImageJobOutput>>,
}

type Reply = (
    oneshot::Sender<AppResult<ImageJobOutput>>,
    AppResult<ImageJobOutput>,
);

impl Pending {
    /// Queue the job's answer. The supervisor delivers queued answers only
    /// after it has published the status that the answer follows from, so a
    /// caller that reads the status once its job is answered sees it.
    fn answer(self, replies: &mut Vec<Reply>, result: AppResult<ImageJobOutput>) {
        replies.push((self.reply, result));
    }
}

struct InFlight {
    pending: Pending,
    started: Option<Instant>,
    /// Sent alone to find which of several jobs stopped a worker.
    isolated: bool,
}

struct OutFrame {
    prefix: Vec<u8>,
    blobs: Vec<Arc<[u8]>>,
}

enum ReaderEvent {
    Frame(Frame),
    Closed(Option<FrameError>),
}

struct AbortOnDrop(JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

struct Worker {
    child: Child,
    pid: u32,
    _guard: limits::ProcessGuard,
    writer: Option<mpsc::UnboundedSender<OutFrame>>,
    events: mpsc::Receiver<ReaderEvent>,
    _reader: AbortOnDrop,
    _writer: AbortOnDrop,
    ready: bool,
    hello_deadline: Instant,
    /// Ordered by job id, which is submission order.
    in_flight: BTreeMap<u64, InFlight>,
    idle_since: Option<Instant>,
    next_sample: Option<Instant>,
}

impl Worker {
    fn send(&self, kind: u8, header: &impl serde::Serialize, blobs: Vec<Arc<[u8]>>) {
        let Ok(header) = serde_json::to_vec(header) else {
            return;
        };
        let lens: Vec<u64> = blobs.iter().map(|blob| blob.len() as u64).collect();
        if let Some(writer) = &self.writer {
            // A closed writer means the worker is going away; the reader
            // reports that and the job is requeued then.
            let _ = writer.send(OutFrame {
                prefix: frame::encode_prefix(kind, &header, &lens),
                blobs,
            });
        }
    }

    fn started_count(&self) -> usize {
        self.in_flight
            .values()
            .filter(|job| job.started.is_some())
            .count()
    }
}

/// How a worker was lost.
enum Loss {
    /// It exited or closed its output.
    Exited,
    /// It sent something that breaks the protocol.
    Protocol,
    /// A started job passed its deadline.
    Deadline(u64),
    /// Its sampled footprint passed the memory limit.
    Memory(u64),
    /// It never became ready.
    Handshake(SpawnFailure),
}

struct Breaker {
    config: BreakerConfig,
    failures: VecDeque<Instant>,
    /// Set when the breaker opens. Once the instant passes the breaker is
    /// half open: the next failure reopens it with a doubled backoff, and the
    /// next completed job closes it.
    open_until: Option<Instant>,
    backoff: Duration,
}

impl Breaker {
    fn new(config: BreakerConfig) -> Self {
        Self {
            backoff: config.initial_backoff,
            config,
            failures: VecDeque::new(),
            open_until: None,
        }
    }

    fn is_open(&self, now: Instant) -> bool {
        self.open_until.is_some_and(|until| now < until)
    }

    fn retry_after(&self, now: Instant) -> Duration {
        self.open_until
            .map(|until| until.saturating_duration_since(now))
            .unwrap_or_default()
    }

    /// Records a failure no job explains. Returns whether the breaker opened.
    fn failure(&mut self, now: Instant) -> bool {
        if self.open_until.is_some() {
            self.backoff = (self.backoff * 2).min(self.config.max_backoff);
            self.open_until = Some(now + self.backoff);
            return true;
        }
        self.failures.push_back(now);
        while self
            .failures
            .front()
            .is_some_and(|first| now.duration_since(*first) > self.config.window)
        {
            self.failures.pop_front();
        }
        if self.failures.len() >= self.config.threshold.max(1) {
            self.failures.clear();
            self.open_until = Some(now + self.backoff);
            return true;
        }
        false
    }

    fn success(&mut self) {
        self.failures.clear();
        self.open_until = None;
        self.backoff = self.config.initial_backoff;
    }
}

struct Supervisor {
    config: LaneConfig,
    commands: mpsc::UnboundedReceiver<LaneRequest>,
    status: watch::Sender<LaneStatus>,
    counters: LaneStatus,
    queue: VecDeque<Pending>,
    /// Jobs that were running when a worker died alongside others; each is
    /// run alone until the one responsible is found.
    suspects: VecDeque<Pending>,
    worker: Option<Worker>,
    memo: PoisonMemo,
    breaker: Breaker,
    next_spawn_at: Option<Instant>,
    generation: u64,
    /// Answers waiting for the next status publication.
    replies: Vec<Reply>,
}

enum Event {
    Command(Option<LaneRequest>),
    Worker(Option<ReaderEvent>),
    Timer,
}

async fn sleep_until_some(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

impl Supervisor {
    async fn run(mut self) {
        self.counters.supervisor_running = true;
        loop {
            self.pump();
            self.publish();
            self.deliver();
            let wake = self.next_wakeup();
            let event = {
                let Self {
                    commands, worker, ..
                } = &mut self;
                let worker_event = async {
                    match worker {
                        Some(worker) => worker.events.recv().await,
                        None => std::future::pending().await,
                    }
                };
                tokio::select! {
                    biased;
                    command = commands.recv() => Event::Command(command),
                    event = worker_event => Event::Worker(event),
                    () = sleep_until_some(wake) => Event::Timer,
                }
            };
            match event {
                Event::Command(None) => {
                    self.shutdown().await;
                    return;
                }
                Event::Command(Some(command)) => self.on_command(command),
                Event::Worker(Some(ReaderEvent::Frame(frame))) => self.on_frame(frame).await,
                Event::Worker(Some(ReaderEvent::Closed(None)) | None) => {
                    self.lose(Loss::Exited).await;
                }
                Event::Worker(Some(ReaderEvent::Closed(Some(error)))) => {
                    tracing::warn!(lane = ?self.config.lane, %error, "image worker sent an invalid frame");
                    self.lose(Loss::Protocol).await;
                }
                Event::Timer => self.on_timer().await,
            }
        }
    }

    /// Send the queued answers. Called only after `publish`.
    fn deliver(&mut self) {
        for (reply, result) in self.replies.drain(..) {
            let _ = reply.send(result);
        }
    }

    fn publish(&mut self) {
        let mut next = self.counters.clone();
        next.pid = self.worker.as_ref().map(|worker| worker.pid);
        next.worker_ready = self.worker.as_ref().is_some_and(|worker| worker.ready);
        next.breaker_open = self.breaker.is_open(Instant::now());
        next.queued = self.queue.len();
        next.suspects = self.suspects.len();
        next.in_flight = self.worker.as_ref().map_or(0, |w| w.in_flight.len());
        next.started = self.worker.as_ref().map_or(0, Worker::started_count);
        self.status.send_if_modified(|current| {
            if *current == next {
                return false;
            }
            *current = next;
            true
        });
    }

    fn has_waiting_work(&self) -> bool {
        !self.queue.is_empty() || !self.suspects.is_empty()
    }

    fn next_wakeup(&self) -> Option<Instant> {
        let mut wake: Option<Instant> = None;
        let mut consider = |instant: Instant| {
            wake = Some(wake.map_or(instant, |current| current.min(instant)));
        };
        match &self.worker {
            Some(worker) => {
                if !worker.ready {
                    consider(worker.hello_deadline);
                }
                for job in worker.in_flight.values() {
                    if let Some(started) = job.started {
                        consider(started + self.deadline_of(&job.pending.job));
                    }
                }
                if let Some(since) = worker.idle_since {
                    consider(since + self.config.idle_period);
                }
                if let Some(sample) = worker.next_sample {
                    consider(sample);
                }
            }
            None => {
                if self.has_waiting_work()
                    && let Some(at) = self.next_spawn_at
                {
                    consider(at);
                }
            }
        }
        wake
    }

    fn deadline_of(&self, job: &ImageJob) -> Duration {
        job.deadline.unwrap_or(self.config.job_deadline)
    }

    /// Bring the lane up to date: fail work the breaker refuses, start a
    /// worker when work waits, hand queued jobs to a ready worker and track
    /// whether the worker is idle.
    fn pump(&mut self) {
        let now = Instant::now();
        self.queue.retain(|pending| !pending.reply.is_closed());
        self.suspects.retain(|pending| !pending.reply.is_closed());
        if self.breaker.is_open(now) {
            self.fail_waiting_unavailable(now);
        }
        if self.worker.is_none()
            && self.has_waiting_work()
            && !self.breaker.is_open(now)
            && self.next_spawn_at.is_none_or(|at| at <= now)
        {
            self.spawn(now);
        }
        let Some(worker) = self.worker.as_mut() else {
            return;
        };
        if !worker.ready {
            return;
        }
        loop {
            let isolating =
                !self.suspects.is_empty() || worker.in_flight.values().any(|job| job.isolated);
            let (pending, isolated) = if isolating {
                if !worker.in_flight.is_empty() {
                    break;
                }
                match self.suspects.pop_front() {
                    Some(pending) => (pending, true),
                    None => break,
                }
            } else {
                if worker.in_flight.len() >= self.config.threads {
                    break;
                }
                match self.queue.pop_front() {
                    Some(pending) => (pending, false),
                    None => break,
                }
            };
            worker.send(
                KIND_JOB,
                &JobHeader {
                    job_id: pending.id,
                    spec: pending.job.spec.clone(),
                },
                pending.job.inputs.clone(),
            );
            worker.in_flight.insert(
                pending.id,
                InFlight {
                    pending,
                    started: None,
                    isolated,
                },
            );
        }
        let idle = worker.in_flight.is_empty() && self.queue.is_empty() && self.suspects.is_empty();
        if idle {
            worker.idle_since.get_or_insert(now);
        } else {
            worker.idle_since = None;
        }
    }

    fn fail_waiting_unavailable(&mut self, now: Instant) {
        let retry_after = self.breaker.retry_after(now);
        for pending in self.queue.drain(..).chain(self.suspects.drain(..)) {
            pending.answer(&mut self.replies, Err(unavailable(retry_after)));
        }
    }

    fn spawn(&mut self, now: Instant) {
        self.generation += 1;
        self.counters.spawns += 1;
        let config = &self.config;
        let mut command = Command::new(&config.executable);
        command
            .arg(WORKER_ARG)
            .arg("--lane")
            .arg(config.lane.as_arg())
            .arg("--threads")
            .arg(config.threads.to_string())
            .arg("--generation")
            .arg(self.generation.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true);
        for (name, value) in &config.env {
            command.env(name, value);
        }
        let started = limits::prepare(&mut command, config.memory_limit_bytes).and_then(|setup| {
            let mut child = command.spawn()?;
            match setup.attach(&child) {
                Ok(guard) => Ok((child, guard)),
                Err(error) => {
                    let _ = child.start_kill();
                    Err(error)
                }
            }
        });
        let (mut child, guard) = match started {
            Ok(started) => started,
            Err(error) => {
                tracing::error!(lane = ?self.config.lane, %error, "image worker failed to start");
                self.unexplained_failure(now, SpawnFailure::Spawn);
                return;
            }
        };
        let (Some(pid), Some(stdin), Some(stdout)) =
            (child.id(), child.stdin.take(), child.stdout.take())
        else {
            let _ = child.start_kill();
            self.unexplained_failure(now, SpawnFailure::Spawn);
            return;
        };
        let (writer, frames) = mpsc::unbounded_channel();
        let (events_tx, events) = mpsc::channel(READER_BUFFER);
        self.worker = Some(Worker {
            child,
            pid,
            _guard: guard,
            writer: Some(writer),
            events,
            _reader: AbortOnDrop(tokio::spawn(read_frames(stdout, events_tx))),
            _writer: AbortOnDrop(tokio::spawn(write_frames(stdin, frames))),
            ready: false,
            hello_deadline: now + self.config.hello_timeout,
            in_flight: BTreeMap::new(),
            idle_since: None,
            next_sample: None,
        });
    }

    /// A worker failed in a way no job explains. Counts toward the breaker
    /// and delays the next start by the respawn gap.
    fn unexplained_failure(&mut self, now: Instant, failure: SpawnFailure) {
        self.counters.last_spawn_failure = Some(failure);
        self.record_unexplained(now);
    }

    fn record_unexplained(&mut self, now: Instant) {
        self.next_spawn_at = Some(now + self.config.respawn_gap);
        if self.breaker.failure(now) {
            tracing::warn!(
                lane = ?self.config.lane,
                retry_after = ?self.breaker.retry_after(now),
                "image worker keeps failing; pausing starts"
            );
            self.fail_waiting_unavailable(now);
        }
    }

    fn on_command(&mut self, command: LaneRequest) {
        match command {
            LaneRequest::Submit(pending) => {
                let now = Instant::now();
                if self.breaker.is_open(now) {
                    let retry_after = self.breaker.retry_after(now);
                    pending.answer(&mut self.replies, Err(unavailable(retry_after)));
                    return;
                }
                if let Some(verdict) = self.memo.lookup(&pending.job.spec, &pending.job.inputs) {
                    self.counters.memo_refusals += 1;
                    let error = match verdict {
                        Verdict::Crashed => {
                            crashed(vec![RefusalFact::new("previously_failed", "true")])
                        }
                        Verdict::TimedOut => timed_out(
                            self.deadline_of(&pending.job),
                            vec![RefusalFact::new("previously_failed", "true")],
                        ),
                    };
                    pending.answer(&mut self.replies, Err(error));
                    return;
                }
                self.queue.push_back(pending);
            }
            LaneRequest::Cancel(id) => {
                self.queue.retain(|pending| pending.id != id);
                self.suspects.retain(|pending| pending.id != id);
                if let Some(worker) = &self.worker
                    && worker
                        .in_flight
                        .get(&id)
                        .is_some_and(|job| job.started.is_none())
                {
                    worker.send(KIND_CANCEL, &JobRef { job_id: id }, Vec::new());
                }
            }
        }
    }

    async fn on_frame(&mut self, frame: Frame) {
        let now = Instant::now();
        let Some(worker) = self.worker.as_mut() else {
            return;
        };
        if !worker.ready {
            let failure = match (frame.kind, serde_json::from_slice::<Hello>(&frame.header)) {
                (KIND_HELLO, Ok(hello)) => {
                    if hello.protocol_version != protocol::PROTOCOL_VERSION
                        || hello.build_id != protocol::build_id()
                        || hello.pid != worker.pid
                    {
                        Some(SpawnFailure::VersionMismatch)
                    } else {
                        None
                    }
                }
                _ => Some(SpawnFailure::BadHandshake),
            };
            match failure {
                None => worker.ready = true,
                Some(failure) => self.lose(Loss::Handshake(failure)).await,
            }
            return;
        }
        let valid = match frame.kind {
            KIND_STARTED => serde_json::from_slice::<JobRef>(&frame.header)
                .ok()
                .and_then(|header| worker.in_flight.get_mut(&header.job_id))
                .filter(|job| job.started.is_none())
                .map(|job| {
                    job.started = Some(now);
                    if limits::SAMPLES_FOOTPRINT && self.config.memory_limit_bytes.is_some() {
                        worker.next_sample.get_or_insert(now);
                    }
                })
                .is_some(),
            KIND_DONE => match serde_json::from_slice::<Done>(&frame.header) {
                Ok(done) => match take_started(worker, done.job_id) {
                    Some(job) => {
                        let pid = worker.pid;
                        self.counters.completed += 1;
                        self.breaker.success();
                        job.pending.answer(
                            &mut self.replies,
                            Ok(ImageJobOutput {
                                meta: done.meta,
                                blobs: frame.blobs,
                                worker_pid: pid,
                            }),
                        );
                        true
                    }
                    None => false,
                },
                Err(_) => false,
            },
            KIND_REFUSED => match serde_json::from_slice::<Refused>(&frame.header) {
                Ok(refused) => match take_started(worker, refused.job_id) {
                    Some(job) => {
                        self.breaker.success();
                        job.pending.answer(
                            &mut self.replies,
                            Err(worker_refusal(refused.reason, refused.message)),
                        );
                        true
                    }
                    None => false,
                },
                Err(_) => false,
            },
            KIND_DROPPED => serde_json::from_slice::<JobRef>(&frame.header)
                .ok()
                .filter(|header| {
                    worker
                        .in_flight
                        .get(&header.job_id)
                        .is_some_and(|job| job.started.is_none())
                })
                .and_then(|header| worker.in_flight.remove(&header.job_id))
                .is_some(),
            _ => false,
        };
        if let Some(worker) = self.worker.as_mut()
            && worker.in_flight.is_empty()
        {
            worker.next_sample = None;
        }
        if !valid {
            tracing::warn!(lane = ?self.config.lane, kind = frame.kind, "image worker broke the protocol");
            self.lose(Loss::Protocol).await;
        }
    }

    async fn on_timer(&mut self) {
        let now = Instant::now();
        let Some(worker) = self.worker.as_mut() else {
            return;
        };
        if !worker.ready {
            if now >= worker.hello_deadline {
                self.lose(Loss::Handshake(SpawnFailure::HelloTimeout)).await;
            }
            return;
        }
        let overdue = worker
            .in_flight
            .iter()
            .filter_map(|(id, job)| {
                let started = job.started?;
                (now >= started + job.pending.job.deadline.unwrap_or(self.config.job_deadline))
                    .then_some(*id)
            })
            .next();
        if let Some(id) = overdue {
            self.lose(Loss::Deadline(id)).await;
            return;
        }
        if let Some(sample) = worker.next_sample
            && now >= sample
        {
            let limit = self.config.memory_limit_bytes.unwrap_or(u64::MAX);
            match limits::footprint_bytes(worker.pid) {
                Some(footprint) if footprint > limit => {
                    self.lose(Loss::Memory(footprint)).await;
                    return;
                }
                _ => worker.next_sample = Some(now + self.config.memory_sample_interval),
            }
        }
        if let Some(since) = worker.idle_since
            && now >= since + self.config.idle_period
        {
            self.retire().await;
            self.counters.idle_exits += 1;
        }
    }

    /// Close the worker's stdin so it exits on its own, then reap it.
    async fn retire(&mut self) {
        let Some(mut worker) = self.worker.take() else {
            return;
        };
        worker.writer = None;
        let _ = reap(&mut worker.child, false).await;
        for (_, job) in std::mem::take(&mut worker.in_flight) {
            self.queue.push_front(job.pending);
        }
    }

    async fn shutdown(&mut self) {
        self.retire().await;
        for pending in self.queue.drain(..).chain(self.suspects.drain(..)) {
            pending.answer(&mut self.replies, Err(supervisor_stopped()));
        }
        self.counters.supervisor_running = false;
        self.publish();
        self.deliver();
    }

    /// The worker is gone or is being stopped. Decide what each of its jobs
    /// gets: requeued, isolated, or refused.
    async fn lose(&mut self, loss: Loss) {
        let Some(mut worker) = self.worker.take() else {
            return;
        };
        let now = Instant::now();
        worker.writer = None;
        let kill = !matches!(loss, Loss::Exited);
        let exit = reap(&mut worker.child, kill).await;
        let mut started = Vec::new();
        let mut unstarted = Vec::new();
        for (_, job) in std::mem::take(&mut worker.in_flight) {
            if job.started.is_some() {
                started.push(job.pending);
            } else {
                unstarted.push(job.pending);
            }
        }
        for pending in unstarted.into_iter().rev() {
            self.queue.push_front(pending);
        }
        self.next_spawn_at = Some(now + self.config.respawn_gap);

        if !worker.ready {
            let failure = match loss {
                Loss::Handshake(failure) => failure,
                Loss::Protocol => SpawnFailure::BadHandshake,
                Loss::Exited | Loss::Deadline(_) | Loss::Memory(_) => {
                    SpawnFailure::ExitedBeforeHello
                }
            };
            tracing::warn!(lane = ?self.config.lane, ?failure, ?exit, "image worker failed its handshake");
            self.unexplained_failure(now, failure);
            return;
        }
        match loss {
            Loss::Deadline(id) => {
                for pending in started.into_iter().rev() {
                    if pending.id == id {
                        self.counters.timeouts += 1;
                        let deadline = self.deadline_of(&pending.job);
                        tracing::warn!(lane = ?self.config.lane, ?deadline, "image worker job passed its deadline");
                        self.memo
                            .insert(&pending.job.spec, &pending.job.inputs, Verdict::TimedOut);
                        pending.answer(&mut self.replies, Err(timed_out(deadline, Vec::new())));
                    } else {
                        // Stopped through no fault of its own.
                        self.queue.push_front(pending);
                    }
                }
            }
            Loss::Exited | Loss::Protocol | Loss::Memory(_) | Loss::Handshake(_) => {
                let mut facts = exit_facts(exit);
                if let Loss::Memory(footprint) = loss {
                    facts.push(RefusalFact::new("footprint_bytes", footprint.to_string()));
                    if let Some(limit) = self.config.memory_limit_bytes {
                        facts.push(RefusalFact::new("memory_limit_bytes", limit.to_string()));
                    }
                }
                match started.len() {
                    0 => {
                        tracing::warn!(lane = ?self.config.lane, ?exit, "image worker stopped with no job running");
                        self.record_unexplained(now);
                    }
                    1 => {
                        let pending = started.pop().expect("one started job");
                        self.counters.crashes += 1;
                        tracing::warn!(lane = ?self.config.lane, ?exit, "image worker stopped while running a job");
                        self.memo
                            .insert(&pending.job.spec, &pending.job.inputs, Verdict::Crashed);
                        pending.answer(&mut self.replies, Err(crashed(facts)));
                    }
                    count => {
                        tracing::warn!(lane = ?self.config.lane, count, ?exit, "image worker stopped while running several jobs; isolating them");
                        self.suspects.extend(started);
                    }
                }
            }
        }
    }
}

fn take_started(worker: &mut Worker, id: u64) -> Option<InFlight> {
    worker
        .in_flight
        .get(&id)
        .is_some_and(|job| job.started.is_some())
        .then(|| worker.in_flight.remove(&id))
        .flatten()
}

async fn reap(child: &mut Child, kill: bool) -> Option<ExitStatus> {
    if kill {
        let _ = child.start_kill();
    }
    if let Ok(Ok(status)) = tokio::time::timeout(REAP_BOUND, child.wait()).await {
        return Some(status);
    }
    let _ = child.start_kill();
    tokio::time::timeout(REAP_BOUND, child.wait())
        .await
        .ok()
        .and_then(Result::ok)
}

fn exit_facts(exit: Option<ExitStatus>) -> Vec<RefusalFact> {
    let mut facts = Vec::new();
    let Some(exit) = exit else {
        return facts;
    };
    if let Some(code) = exit.code() {
        facts.push(RefusalFact::new("exit_code", code.to_string()));
    }
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&exit) {
        facts.push(RefusalFact::new("signal", signal.to_string()));
    }
    facts
}

fn crashed(facts: Vec<RefusalFact>) -> AppError {
    AppError::validation_refused_with_facts(
        MEDIA_IMAGE_WORKER_CRASHED,
        "the image worker stopped while processing this image",
        facts,
    )
}

fn timed_out(deadline: Duration, mut facts: Vec<RefusalFact>) -> AppError {
    facts.push(RefusalFact::new(
        "deadline_ms",
        deadline.as_millis().to_string(),
    ));
    AppError::validation_refused_with_facts(
        MEDIA_IMAGE_WORKER_TIMED_OUT,
        "the image worker did not finish this image in time",
        facts,
    )
}

fn unavailable(retry_after: Duration) -> AppError {
    AppError::temporary_unavailable_reason(
        MEDIA_IMAGE_WORKER_UNAVAILABLE,
        "the image worker cannot be started right now",
        Some(retry_after),
    )
}

/// A refusal the worker reported. Its reason is accepted only when it is one
/// of this crate's codes; anything else reaches the caller without a code.
fn worker_refusal(reason: Option<String>, message: String) -> AppError {
    match reason.and_then(|reason| {
        error_reasons::ALL
            .iter()
            .copied()
            .find(|known| *known == reason)
    }) {
        Some(reason) => AppError::validation_refused(reason, message),
        None => AppError::Repository(message),
    }
}

async fn read_frames(stdout: ChildStdout, events: mpsc::Sender<ReaderEvent>) {
    let mut reader = BufReader::new(stdout);
    loop {
        let event = match frame::read_frame_async(&mut reader, FrameLimits::OUTBOUND_RESULT).await {
            Ok(Some(frame)) => ReaderEvent::Frame(frame),
            Ok(None) => ReaderEvent::Closed(None),
            Err(error) => ReaderEvent::Closed(Some(error)),
        };
        let closed = matches!(event, ReaderEvent::Closed(_));
        if events.send(event).await.is_err() || closed {
            return;
        }
    }
}

async fn write_frames(mut stdin: ChildStdin, mut frames: mpsc::UnboundedReceiver<OutFrame>) {
    while let Some(frame) = frames.recv().await {
        if stdin.write_all(&frame.prefix).await.is_err() {
            return;
        }
        for blob in &frame.blobs {
            if stdin.write_all(blob).await.is_err() {
                return;
            }
        }
        if stdin.flush().await.is_err() {
            return;
        }
    }
    // Dropping stdin here closes the pipe; the worker exits on end of input.
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_application::AppError;

    fn breaker() -> Breaker {
        Breaker::new(BreakerConfig {
            threshold: 3,
            window: Duration::from_secs(60),
            initial_backoff: Duration::from_secs(30),
            max_backoff: Duration::from_secs(100),
        })
    }

    #[tokio::test(start_paused = true)]
    async fn breaker_opens_at_threshold_within_window_and_doubles_on_reopen() {
        let mut breaker = breaker();
        let start = Instant::now();
        assert!(!breaker.failure(start));
        assert!(!breaker.failure(start + Duration::from_secs(1)));
        let third = start + Duration::from_secs(2);
        assert!(breaker.failure(third));
        assert!(breaker.is_open(third));
        assert_eq!(breaker.retry_after(third), Duration::from_secs(30));

        let half_open = third + Duration::from_secs(30);
        assert!(!breaker.is_open(half_open));
        assert!(breaker.failure(half_open));
        assert_eq!(breaker.retry_after(half_open), Duration::from_secs(60));
        let again = half_open + Duration::from_secs(60);
        assert!(breaker.failure(again));
        assert_eq!(breaker.retry_after(again), Duration::from_secs(100));

        breaker.success();
        let later = again + Duration::from_secs(100);
        assert!(!breaker.is_open(later));
        assert!(!breaker.failure(later));
    }

    #[tokio::test(start_paused = true)]
    async fn breaker_forgets_failures_outside_the_window() {
        let mut breaker = breaker();
        let start = Instant::now();
        assert!(!breaker.failure(start));
        assert!(!breaker.failure(start + Duration::from_secs(1)));
        assert!(!breaker.failure(start + Duration::from_secs(62)));
        assert!(!breaker.failure(start + Duration::from_secs(63)));
        assert!(breaker.failure(start + Duration::from_secs(64)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_completed_job_resets_the_count() {
        let mut breaker = breaker();
        let start = Instant::now();
        assert!(!breaker.failure(start));
        assert!(!breaker.failure(start));
        breaker.success();
        assert!(!breaker.failure(start));
        assert!(!breaker.failure(start));
    }

    #[test]
    fn worker_refusals_keep_only_known_codes() {
        let known = worker_refusal(
            Some(crate::error_reasons::MEDIA_IMAGE_DECODE_FAILED.to_string()),
            "bad image".into(),
        );
        assert_eq!(
            known.validation_reason(),
            Some(crate::error_reasons::MEDIA_IMAGE_DECODE_FAILED)
        );
        let unknown = worker_refusal(Some("SOMETHING_ELSE".into()), "odd".into());
        assert!(matches!(unknown, AppError::Repository(_)));
        let none = worker_refusal(None, "plain".into());
        assert!(matches!(none, AppError::Repository(_)));
    }

    #[test]
    fn refusal_errors_carry_their_codes() {
        assert_eq!(
            crashed(Vec::new()).validation_reason(),
            Some(MEDIA_IMAGE_WORKER_CRASHED)
        );
        assert_eq!(
            timed_out(Duration::from_secs(1), Vec::new()).validation_reason(),
            Some(MEDIA_IMAGE_WORKER_TIMED_OUT)
        );
        assert_eq!(
            unavailable(Duration::from_secs(5)).reason(),
            Some(MEDIA_IMAGE_WORKER_UNAVAILABLE)
        );
    }
}
