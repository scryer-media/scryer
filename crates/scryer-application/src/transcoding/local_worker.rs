//! "Transcode on this machine": Scryer runs the transcode worker itself, as
//! a child of its own executable in a hidden mode ([`WORKER_MODE`]), with
//! the worker's link on the child's standard input and output. The child is
//! pointed at the managed ffmpeg and at a folder of its own in Scryer's
//! transcode scratch, and is served as one worker connection, so probing,
//! encoder offers, supervision, cleanup and trials all come from the worker.
//!
//! The child ends with Scryer on every platform by its standard input
//! closing, which ends the worker, and on Windows also by a job object whose
//! only handle Scryer holds. There is no parent-death signal: on Linux it
//! follows the thread that started the child, and runtime threads can be
//! retired while the child runs.
//!
//! The child gets only the environment the worker and its ffmpeg need
//! ([`WORKER_ENV`]): Scryer's own settings and secrets stay with Scryer.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use scryer_transcode_link::exit;
use scryer_transcode_run::process::FFMPEG_ENV;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::AppUseCase;
use crate::transcoding::local_ffmpeg::{LOCAL_EXECUTOR_ID, available_on};
use crate::transcoding::started_workers::{
    RunOnce, STOP_GRACE, StartedKeyPolicy, StartedWorkerExit, StartedWorkerRunner,
    StartedWorkerSeat,
};
use crate::transcoding::threads::ExecutorThreads;

/// The first argument that starts Scryer's executable as the transcode
/// worker instead of as Scryer.
pub const WORKER_MODE: &str = "__transcode-worker";

/// The folder in Scryer's transcode scratch the local worker is given as
/// its own scratch. It keeps its state (its key) inside it.
pub const LOCAL_WORKER_SCRATCH: &str = "local-worker";

/// The local worker's scratch folder inside Scryer's transcode scratch.
pub fn local_worker_scratch(scratch: &Path) -> PathBuf {
    scratch.join(LOCAL_WORKER_SCRATCH)
}

/// The arguments after [`WORKER_MODE`]: the link on the standard streams,
/// pinned to Scryer's key, with the managed ffmpeg, the local worker's
/// scratch, and Scryer's scratch floor in whole GiB, rounded up. Its local
/// log keeps warnings and errors only: what it logs once linked reaches
/// Scryer over the link, so standard error carries what happens before the
/// link is up, and panics.
pub fn worker_args(
    core_fingerprint: &str,
    scratch: &Path,
    ffmpeg: &Path,
    scratch_floor_bytes: u64,
) -> Vec<OsString> {
    vec![
        "--link-stdio".into(),
        "--core-fingerprint".into(),
        core_fingerprint.into(),
        "--scratch".into(),
        scratch.as_os_str().to_owned(),
        "--ffmpeg".into(),
        ffmpeg.as_os_str().to_owned(),
        "--scratch-floor-gib".into(),
        scratch_floor_bytes.div_ceil(1 << 30).to_string().into(),
        "--log-level".into(),
        "warn".into(),
    ]
}

/// The environment variables the local worker keeps; everything else of
/// Scryer's is cleared. Those its ffmpeg keeps ([`FFMPEG_ENV`]), and these.
pub const WORKER_ENV: &[&str] = &["HOME", "LANG", "LC_ALL", "TZ", "TMPDIR", "USERPROFILE"];

/// Whether `name` is the variable `kept`: names are case-blind on Windows.
fn same_variable(name: &std::ffi::OsStr, kept: &str) -> bool {
    if cfg!(windows) {
        name.eq_ignore_ascii_case(kept)
    } else {
        name == kept
    }
}

/// The environment the local worker is started with, from `vars`.
fn worker_env(vars: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<(OsString, OsString)> {
    vars.into_iter()
        .filter(|(name, _)| {
            FFMPEG_ENV
                .iter()
                .chain(WORKER_ENV)
                .any(|kept| same_variable(name, kept))
        })
        .collect()
}

/// A started local worker: its process, its streams, and on Windows the
/// job that ends it with Scryer.
pub struct WorkerChild {
    pub child: Child,
    pub stdin: ChildStdin,
    pub stdout: ChildStdout,
    pub stderr: Option<ChildStderr>,
    #[cfg(windows)]
    _group: crate::child_process::ProcessGroup,
}

/// Start `executable` in [`WORKER_MODE`] with `args` and the environment
/// [`WORKER_ENV`] allows.
pub fn spawn_worker(executable: &Path, args: &[OsString]) -> io::Result<WorkerChild> {
    let mut cmd = Command::new(executable);
    cmd.arg(WORKER_MODE)
        .args(args)
        .env_clear()
        .envs(worker_env(std::env::vars_os()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    let group = crate::child_process::ProcessGroup::new()?;
    // No console window of its own, and held until it is in the job.
    #[cfg(windows)]
    cmd.creation_flags(
        windows_sys::Win32::System::Threading::CREATE_SUSPENDED
            | windows_sys::Win32::System::Threading::CREATE_NO_WINDOW,
    );

    let mut child = cmd.spawn()?;
    #[cfg(windows)]
    if let Err(error) = group.attach_and_resume(&child) {
        let _ = child.start_kill();
        return Err(error);
    }
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.start_kill();
        return Err(io::Error::other("the worker gave no standard streams"));
    };
    let stderr = child.stderr.take();
    Ok(WorkerChild {
        child,
        stdin,
        stdout,
        stderr,
        #[cfg(windows)]
        _group: group,
    })
}

/// The longest line of the worker's standard error kept for the log.
const MAX_STDERR_LINE: u64 = 8 * 1024;

/// What the local worker is started with. A change starts it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LocalWorkerWanted {
    pub executable: PathBuf,
    pub ffmpeg: PathBuf,
    /// Scryer's transcode scratch; the worker gets
    /// [`local_worker_scratch`] inside it.
    pub scratch: PathBuf,
    /// Disc reading, when optical imports and the local worker's disc
    /// reading are both on. `None` passes no optical argument at all.
    pub optical: Option<LocalOptical>,
}

/// The optical arguments of the local worker, from Scryer's optical settings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LocalOptical {
    /// The drives it may read; empty reads every optical drive it finds.
    pub drives: Vec<String>,
    pub keydb: Option<String>,
    pub makemkv: Option<String>,
    pub makemkv_registered: bool,
}

impl LocalOptical {
    /// The worker's arguments, in the order they are passed.
    fn args(&self) -> Vec<OsString> {
        let mut args: Vec<OsString> = vec!["--optical".into()];
        for device in &self.drives {
            args.push("--optical-drive".into());
            args.push(device.into());
        }
        if let Some(keydb) = &self.keydb {
            args.push("--keydb".into());
            args.push(keydb.into());
        }
        if let Some(makemkv) = &self.makemkv {
            args.push("--makemkv".into());
            args.push(makemkv.into());
        }
        if self.makemkv_registered {
            args.push("--makemkv-registered".into());
        }
        args
    }
}

/// Reason codes for how the local worker last ended.
pub mod exit_reason {
    /// It ended cleanly: its link closed.
    pub const ENDED: &str = "TRANSCODE_LOCAL_WORKER_EXIT_ENDED";
    /// Its command line was refused.
    pub const USAGE: &str = "TRANSCODE_LOCAL_WORKER_EXIT_USAGE";
    /// Its state folder could not be used.
    pub const STATE_UNUSABLE: &str = "TRANSCODE_LOCAL_WORKER_EXIT_STATE_UNUSABLE";
    /// Its scratch folder could not be used.
    pub const SCRATCH_UNUSABLE: &str = "TRANSCODE_LOCAL_WORKER_EXIT_SCRATCH_UNUSABLE";
    /// Another worker process holds its scratch folder.
    pub const SCRATCH_LOCKED: &str = "TRANSCODE_LOCAL_WORKER_EXIT_SCRATCH_LOCKED";
    /// It failed after starting.
    pub const FAILED: &str = "TRANSCODE_LOCAL_WORKER_EXIT_FAILED";
    /// It was ended by a signal.
    pub const KILLED: &str = "TRANSCODE_LOCAL_WORKER_EXIT_KILLED";
    /// It could not be started.
    pub const START_FAILED: &str = "TRANSCODE_LOCAL_WORKER_EXIT_START_FAILED";
    /// Its record was revoked, so it is not started again. The started
    /// workers' own code, which every started worker shares; it is listed
    /// with theirs, not in [`ALL`].
    pub const REVOKED: &str = crate::transcoding::started_workers::refusal::REVOKED;

    pub const ALL: &[&str] = &[
        ENDED,
        USAGE,
        STATE_UNUSABLE,
        SCRATCH_UNUSABLE,
        SCRATCH_LOCKED,
        FAILED,
        KILLED,
        START_FAILED,
    ];
}

/// How a local worker process ended, from its exit code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalWorkerExit {
    /// It ended cleanly: its link closed.
    Ended,
    /// Its command line was refused: a Scryer defect.
    Usage,
    /// Its state folder could not be used.
    StateUnusable,
    /// Its scratch folder could not be used.
    ScratchUnusable,
    /// Another worker process holds its scratch folder.
    ScratchLocked,
    /// It failed after starting, or ended with a code it does not give.
    Failed,
    /// It was ended by a signal (a panic aborts it).
    Killed,
    /// It could not be started: its scratch folder could not be made, or
    /// the process could not be spawned or waited for.
    StartFailed,
    /// Its record was revoked: it is not started again.
    Revoked,
}

impl LocalWorkerExit {
    pub fn of(status: ExitStatus) -> Self {
        match status.code() {
            Some(0) => Self::Ended,
            Some(code) => match u8::try_from(code).unwrap_or(exit::FAILURE) {
                exit::USAGE => Self::Usage,
                exit::STATE_UNUSABLE => Self::StateUnusable,
                exit::SCRATCH_UNUSABLE => Self::ScratchUnusable,
                exit::SCRATCH_LOCKED => Self::ScratchLocked,
                _ => Self::Failed,
            },
            None => Self::Killed,
        }
    }

    /// The reason code ([`exit_reason`]) for this end.
    pub fn code(self) -> &'static str {
        match self {
            Self::Ended => exit_reason::ENDED,
            Self::Usage => exit_reason::USAGE,
            Self::StateUnusable => exit_reason::STATE_UNUSABLE,
            Self::ScratchUnusable => exit_reason::SCRATCH_UNUSABLE,
            Self::ScratchLocked => exit_reason::SCRATCH_LOCKED,
            Self::Failed => exit_reason::FAILED,
            Self::Killed => exit_reason::KILLED,
            Self::StartFailed => exit_reason::START_FAILED,
            Self::Revoked => exit_reason::REVOKED,
        }
    }
}

impl std::fmt::Display for LocalWorkerExit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

/// A clean end has no reason; a revoked one is never started again.
impl StartedWorkerExit for LocalWorkerExit {
    fn reason(&self) -> Option<&str> {
        match self {
            Self::Ended => None,
            exit => Some(exit.code()),
        }
    }
}

/// What the local worker's supervisor knows besides its record: how the
/// last process ended and when the next start is due. In memory only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LocalWorkerState {
    pub last_exit: Option<LocalWorkerExit>,
    /// Set while the supervisor waits before starting the worker again.
    pub restarting_at: Option<DateTime<Utc>>,
}

/// The local worker's supervisor: what it was last asked to run, and what
/// the settings page shows of it. The worker itself is kept running by the
/// started workers' loop ([`AppUseCase::keep_started_worker`]).
pub struct LocalWorker {
    wanted: Mutex<Option<LocalWorkerWanted>>,
    /// The newest change's task. Each waits for the one before it, so the
    /// worker is started and stopped in the order the changes came.
    task: Mutex<Option<JoinHandle<()>>>,
    /// The supervision the state belongs to, and the state. A supervision
    /// that was replaced writes nothing more.
    state: Mutex<(u64, LocalWorkerState)>,
    /// Counts up whenever what the settings page shows of the local worker
    /// may have changed: a start, an end, a wait, a check-in.
    changed: watch::Sender<u64>,
}

impl Default for LocalWorker {
    fn default() -> Self {
        Self {
            wanted: Mutex::new(None),
            task: Mutex::new(None),
            state: Mutex::new((0, LocalWorkerState::default())),
            changed: watch::channel(0).0,
        }
    }
}

impl LocalWorker {
    /// How the last process ended and when the next start is due.
    pub fn state(&self) -> LocalWorkerState {
        self.state.lock().unwrap_or_else(|p| p.into_inner()).1
    }

    /// Start a new supervision: what the last one knew is dropped and it
    /// writes nothing more. Returns the new one's generation.
    fn next_generation(&self) -> u64 {
        let generation = {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            state.0 = state.0.wrapping_add(1);
            state.1 = LocalWorkerState::default();
            state.0
        };
        self.ring();
        generation
    }

    fn take_task(&self) -> Option<JoinHandle<()>> {
        self.task.lock().unwrap_or_else(|p| p.into_inner()).take()
    }

    fn set_task(&self, task: JoinHandle<()>) {
        *self.task.lock().unwrap_or_else(|p| p.into_inner()) = Some(task);
    }

    /// Rung whenever the local worker's state or record may have changed.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.changed.subscribe()
    }

    /// Ring the subscribers.
    pub(crate) fn ring(&self) {
        self.changed
            .send_modify(|version| *version = version.wrapping_add(1));
    }

    /// Change the state of supervision `generation`; `false` when that
    /// supervision was replaced.
    fn update(&self, generation: u64, change: impl FnOnce(&mut LocalWorkerState)) -> bool {
        let changed = {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            if state.0 != generation {
                return false;
            }
            let before = state.1;
            change(&mut state.1);
            state.1 != before
        };
        if changed {
            self.ring();
        }
        true
    }

    /// Whether the local worker is wanted, as the last dispatch pass found.
    pub fn is_wanted(&self) -> bool {
        self.lock().is_some()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<LocalWorkerWanted>> {
        self.wanted.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn note_exit(&self, generation: u64, exit: LocalWorkerExit) {
        if self.update(generation, |state| state.last_exit = Some(exit)) {
            // The worker's link ended with it: its record is no longer live.
            self.ring();
        }
    }

    fn note_wait(&self, generation: u64, until: Option<DateTime<Utc>>) {
        self.update(generation, |state| state.restarting_at = until);
    }
}

/// The seat of Scryer's own worker. Its record takes the key it presents:
/// the key lives in the local worker's scratch folder, which can be lost.
pub(crate) fn local_worker_seat(threads: ExecutorThreads) -> StartedWorkerSeat {
    StartedWorkerSeat::new(LOCAL_EXECUTOR_ID.to_string(), threads)
        .with_key_policy(StartedKeyPolicy::PresentedKey)
}

/// What starting the local worker depends on; a change starts it again.
fn launch_key(wanted: &LocalWorkerWanted) -> String {
    let mut key = [&wanted.executable, &wanted.ffmpeg, &wanted.scratch]
        .map(|path| path.to_string_lossy())
        .join("\n");
    for arg in wanted.optical.iter().flat_map(LocalOptical::args) {
        key.push('\n');
        key.push_str(&arg.to_string_lossy());
    }
    key
}

fn append_optical_args(args: &mut Vec<OsString>, wanted: &LocalWorkerWanted) {
    args.extend(wanted.optical.iter().flat_map(LocalOptical::args));
}

impl AppUseCase {
    /// What the local worker would be started with now: on a host that is
    /// not small, switched on, with a managed ffmpeg installed, a scratch
    /// folder and an executable to start. `None` when it is not wanted.
    pub(crate) async fn local_worker_wanted(&self) -> crate::AppResult<Option<LocalWorkerWanted>> {
        let queue = self.transcode_queue();
        if available_on(queue.local.host_tier()).is_err() {
            return Ok(None);
        }
        let (Some(executable), Some(ffmpeg), Some(scratch)) = (
            self.services.config.transcode_worker_executable.clone(),
            self.managed_ffmpeg(),
            self.transcode_scratch().map(Path::to_path_buf),
        ) else {
            return Ok(None);
        };
        if !self.local_ffmpeg_enabled().await? {
            return Ok(None);
        }
        use crate::optical::settings::{
            FREEMKV_KEYDB_PATH, LOCAL_WORKER_DRIVES, LOCAL_WORKER_ENABLED, MAKEMKV_PATH,
            MAKEMKV_REGISTERED,
        };
        let optical = if self.optical_enabled().await?
            && self
                .read_setting_bool_value(LOCAL_WORKER_ENABLED, None)
                .await?
                .unwrap_or(false)
        {
            Some(LocalOptical {
                drives: self
                    .read_setting_json_value(LOCAL_WORKER_DRIVES, None)
                    .await?
                    .unwrap_or_default(),
                keydb: self
                    .read_setting_string_value(FREEMKV_KEYDB_PATH, None)
                    .await?,
                makemkv: self.read_setting_string_value(MAKEMKV_PATH, None).await?,
                makemkv_registered: self
                    .read_setting_bool_value(MAKEMKV_REGISTERED, None)
                    .await?
                    .unwrap_or(false),
            })
        } else {
            None
        };
        Ok(Some(LocalWorkerWanted {
            optical,
            executable,
            ffmpeg,
            scratch,
        }))
    }

    /// Start, start again or stop the local worker to match what is wanted.
    /// Called by each dispatch pass; it does nothing when nothing changed.
    /// Nothing is started once Scryer is stopping. A change is carried out
    /// on its own task, after the change before it; the receiver, given
    /// when anything changed, is told when the worker before has ended.
    pub(crate) fn sync_local_worker(
        &self,
        wanted: Option<LocalWorkerWanted>,
    ) -> Option<tokio::sync::oneshot::Receiver<()>> {
        let queue = self.transcode_queue();
        let wanted = wanted.filter(|_| !queue.stopping.load(std::sync::atomic::Ordering::SeqCst));
        let supervisor = queue.local.worker.clone();
        let mut kept = supervisor.lock();
        if *kept == wanted {
            return None;
        }
        match &wanted {
            Some(_) => info!("starting the local transcode worker"),
            None => info!("stopping the local transcode worker"),
        }
        kept.clone_from(&wanted);
        let generation = supervisor.next_generation();
        let previous = supervisor.take_task();
        let (ended, ended_rx) = tokio::sync::oneshot::channel();
        let app = self.clone();
        let task = tokio::spawn(async move {
            if let Some(previous) = previous {
                let _ = previous.await;
            }
            match wanted {
                Some(wanted) => {
                    let threads = app.local_worker_threads().await;
                    let key = launch_key(&wanted);
                    let runner = Arc::new(LocalWorkerRunner {
                        app: app.clone(),
                        wanted,
                        generation,
                    });
                    // Stops the worker before when the key changed.
                    app.keep_started_worker(local_worker_seat(threads), key, runner)
                        .await;
                }
                None => app.stop_started_worker(LOCAL_EXECUTOR_ID).await,
            }
            let _ = ended.send(());
        });
        supervisor.set_task(task);
        drop(kept);
        Some(ended_rx)
    }

    /// Start the local worker again on what is wanted now, and wait until
    /// the worker before has ended, so nothing it ran is still in use.
    pub(crate) async fn restart_local_worker(&self) -> crate::AppResult<()> {
        let wanted = self.local_worker_wanted().await?;
        let Some(ended) = self.sync_local_worker(wanted) else {
            return Ok(());
        };
        if tokio::time::timeout(STOP_GRACE + Duration::from_secs(5), ended)
            .await
            .is_err()
        {
            warn!("the local transcode worker did not stop in time");
        }
        Ok(())
    }

    /// Stop the local worker and wait for it to end. For Scryer's own
    /// shutdown, after `stopping` is set.
    pub(crate) async fn stop_local_worker(&self) {
        let _ = self.sync_local_worker(None);
        let Some(task) = self.transcode_queue().local.worker.take_task() else {
            return;
        };
        // The stop is bounded where it is made; this bound is only for a
        // task that never returns.
        if tokio::time::timeout(STOP_GRACE + Duration::from_secs(5), task)
            .await
            .is_err()
        {
            warn!("the local transcode worker did not stop in time");
        }
    }

    /// The local worker's thread setting; the default when it cannot be
    /// read.
    async fn local_worker_threads(&self) -> ExecutorThreads {
        match self.local_ffmpeg_threads().await {
            Ok(threads) => threads,
            Err(error) => {
                warn!(error = %error, "could not read the local transcode worker's thread setting");
                ExecutorThreads::default()
            }
        }
    }
}

/// Runs Scryer's own worker as a child of Scryer's executable, linked over
/// its standard streams.
struct LocalWorkerRunner {
    app: AppUseCase,
    wanted: LocalWorkerWanted,
    /// The supervision this runner reports to.
    generation: u64,
}

#[async_trait]
impl StartedWorkerRunner for LocalWorkerRunner {
    type Exit = LocalWorkerExit;

    async fn cpu_threads(&self, _seat: &StartedWorkerSeat) -> ExecutorThreads {
        self.app.local_worker_threads().await
    }

    async fn run_once(
        &self,
        seat: &StartedWorkerSeat,
        stop: &CancellationToken,
    ) -> RunOnce<LocalWorkerExit> {
        match self.start_and_serve(seat, stop).await {
            Ok(_) if stop.is_cancelled() => RunOnce::Stopped,
            Ok(exit) => RunOnce::Exited(exit),
            Err(error) if error.validation_reason() == Some(exit_reason::REVOKED) => {
                RunOnce::Final(LocalWorkerExit::Revoked)
            }
            Err(error) => {
                warn!(error = %error, "the local transcode worker could not run");
                RunOnce::Exited(LocalWorkerExit::StartFailed)
            }
        }
    }

    fn exited(&self, exit: &LocalWorkerExit) {
        self.app
            .transcode_queue()
            .local
            .worker
            .note_exit(self.generation, *exit);
    }

    fn waiting(&self, until: Option<DateTime<Utc>>) {
        self.app
            .transcode_queue()
            .local
            .worker
            .note_wait(self.generation, until);
    }
}

impl LocalWorkerRunner {
    /// Start the local worker once and serve it until its link ends or
    /// `stop`; then let it end, or end it, and say how it ended.
    async fn start_and_serve(
        &self,
        seat: &StartedWorkerSeat,
        stop: &CancellationToken,
    ) -> crate::AppResult<LocalWorkerExit> {
        let app = &self.app;
        let wanted = &self.wanted;
        let core = app.started_worker_core_fingerprint()?;
        let started = app.started_worker_seat(seat).await?;
        let scratch = local_worker_scratch(&wanted.scratch);
        crate::disk::Disk::process()
            .create_dir(scratch.clone(), crate::disk::Parents::Create)
            .await
            .map_err(|error| {
                crate::AppError::Repository(format!(
                    "could not make the local transcode worker's scratch folder: {error}"
                ))
            })?;
        let floor = app.services.config.transcode_scratch_floor;
        let mut args = worker_args(&core, &scratch, &wanted.ffmpeg, floor);
        append_optical_args(&mut args, &wanted);
        let worker = spawn_worker(&wanted.executable, &args).map_err(|error| {
            crate::AppError::Repository(format!(
                "could not start the local transcode worker: {error}"
            ))
        })?;
        let WorkerChild {
            mut child,
            stdin,
            stdout,
            stderr,
            ..
        } = worker;
        let _stderr =
            stderr.map(|stderr| crate::transcoding::driven::AbortOnDrop::spawn(log_stderr(stderr)));
        info!(pid = child.id(), "started the local transcode worker");
        let io = Box::new(tokio::io::join(stdout, stdin));
        let served = tokio::select! {
            served = app.serve_started_worker(started, "this machine", io) => Some(served),
            () = stop.cancelled() => None,
        };
        // The link's stream is dropped: the worker sees its input close,
        // ends its passes and exits.
        if let Some(Err(error)) = &served {
            warn!(error = %error, "the local transcode worker's link ended");
        }
        let status = match tokio::time::timeout(self.stop_grace(), child.wait()).await {
            Ok(status) => status,
            Err(_) => {
                warn!("the local transcode worker did not end; killing it");
                let _ = child.start_kill();
                child.wait().await
            }
        };
        let status = status.map_err(|error| {
            crate::AppError::Repository(format!(
                "could not wait for the local transcode worker: {error}"
            ))
        })?;
        Ok(LocalWorkerExit::of(status))
    }
}

/// Drop the rest of a cut line without holding it: `false` when the stream
/// ended.
async fn skip_line(reader: &mut (impl AsyncBufRead + Unpin)) -> bool {
    loop {
        let (found, used) = match reader.fill_buf().await {
            Ok([]) | Err(_) => return false,
            Ok(buf) => match buf.iter().position(|&byte| byte == b'\n') {
                Some(at) => (true, at + 1),
                None => (false, buf.len()),
            },
        };
        reader.consume(used);
        if found {
            return true;
        }
    }
}

/// Log the worker's standard error, a line at a time, each cut to
/// [`MAX_STDERR_LINE`] bytes.
async fn log_stderr(stderr: impl AsyncRead + Unpin) {
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();
    loop {
        line.clear();
        match (&mut reader)
            .take(MAX_STDERR_LINE)
            .read_until(b'\n', &mut line)
            .await
        {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let cut = line.last() != Some(&b'\n');
        let text = String::from_utf8_lossy(&line);
        let text = text.trim_end();
        match stderr_level(text) {
            StderrLevel::Error => {
                tracing::error!(target: "scryer::transcode_worker", executor_id = LOCAL_EXECUTOR_ID, "{text}")
            }
            StderrLevel::Warn => {
                warn!(target: "scryer::transcode_worker", executor_id = LOCAL_EXECUTOR_ID, "{text}")
            }
            StderrLevel::Info => {
                info!(target: "scryer::transcode_worker", executor_id = LOCAL_EXECUTOR_ID, "{text}")
            }
        }
        if cut && !skip_line(&mut reader).await {
            return;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StderrLevel {
    Error,
    Warn,
    Info,
}

/// The level of a line of the worker's standard error. Its log lines read
/// `<ms> <Level> <target>: <message>`; anything else (a panic, a refused
/// command line) is a warning.
fn stderr_level(line: &str) -> StderrLevel {
    let mut words = line.split_ascii_whitespace();
    let stamped = words
        .next()
        .is_some_and(|word| word.bytes().all(|byte| byte.is_ascii_digit()));
    match (stamped, words.next()) {
        (true, Some("Error")) => StderrLevel::Error,
        (true, Some("Info" | "Debug" | "Trace")) => StderrLevel::Info,
        _ => StderrLevel::Warn,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::process::ExitStatusExt;

    use super::*;

    #[test]
    fn the_workers_start_up_exit_codes_are_told_apart() {
        let exit_of = |code: i32| LocalWorkerExit::of(ExitStatus::from_raw(code << 8));
        assert_eq!(exit_of(0), LocalWorkerExit::Ended);
        assert_eq!(exit_of(i32::from(exit::FAILURE)), LocalWorkerExit::Failed);
        assert_eq!(exit_of(i32::from(exit::USAGE)), LocalWorkerExit::Usage);
        assert_eq!(
            exit_of(i32::from(exit::STATE_UNUSABLE)),
            LocalWorkerExit::StateUnusable
        );
        assert_eq!(
            exit_of(i32::from(exit::SCRATCH_UNUSABLE)),
            LocalWorkerExit::ScratchUnusable
        );
        assert_eq!(
            exit_of(i32::from(exit::SCRATCH_LOCKED)),
            LocalWorkerExit::ScratchLocked
        );
        // A panic aborts the worker; an unknown code is a failure.
        assert_eq!(exit_of(101), LocalWorkerExit::Failed);
        assert_eq!(exit_of(134), LocalWorkerExit::Failed);
        // Ended by a signal (SIGKILL): no code.
        assert_eq!(
            LocalWorkerExit::of(ExitStatus::from_raw(9)),
            LocalWorkerExit::Killed
        );
    }

    #[test]
    fn optical_launch_follows_every_optical_setting_the_worker_is_given() {
        let mut wanted = LocalWorkerWanted {
            executable: "worker".into(),
            scratch: "scratch".into(),
            ffmpeg: "ffmpeg".into(),
            optical: None,
        };
        let mut args = Vec::new();
        append_optical_args(&mut args, &wanted);
        assert!(args.is_empty());
        let mut keys = vec![launch_key(&wanted)];
        wanted.optical = Some(LocalOptical::default());
        keys.push(launch_key(&wanted));
        let optical = wanted.optical.as_mut().unwrap();
        optical.drives = vec!["/dev/sr0".into(), "/dev/sr2".into()];
        keys.push(launch_key(&wanted));
        let optical = wanted.optical.as_mut().unwrap();
        optical.keydb = Some("/keys/keydb.cfg".into());
        keys.push(launch_key(&wanted));
        let optical = wanted.optical.as_mut().unwrap();
        optical.makemkv = Some("/opt/makemkvcon".into());
        keys.push(launch_key(&wanted));
        let optical = wanted.optical.as_mut().unwrap();
        optical.makemkv_registered = true;
        keys.push(launch_key(&wanted));
        let distinct: std::collections::HashSet<_> = keys.iter().collect();
        assert_eq!(
            distinct.len(),
            keys.len(),
            "each change starts the worker again"
        );
        append_optical_args(&mut args, &wanted);
        assert_eq!(
            args,
            [
                "--optical",
                "--optical-drive",
                "/dev/sr0",
                "--optical-drive",
                "/dev/sr2",
                "--keydb",
                "/keys/keydb.cfg",
                "--makemkv",
                "/opt/makemkvcon",
                "--makemkv-registered",
            ]
            .map(OsString::from)
        );
    }

    #[test]
    fn the_worker_is_given_scryers_key_its_scratch_its_ffmpeg_and_a_whole_gib_floor() {
        let args = worker_args(
            "core-fp",
            Path::new("/scratch/local-worker"),
            Path::new("/ffmpeg/bin/ffmpeg"),
            (1 << 30) + 1,
        );
        let args: Vec<&str> = args.iter().map(|arg| arg.to_str().unwrap()).collect();
        assert_eq!(
            args,
            [
                "--link-stdio",
                "--core-fingerprint",
                "core-fp",
                "--scratch",
                "/scratch/local-worker",
                "--ffmpeg",
                "/ffmpeg/bin/ffmpeg",
                "--scratch-floor-gib",
                "2",
                "--log-level",
                "warn",
            ]
        );
        assert_eq!(worker_args("k", Path::new("s"), Path::new("f"), 0)[8], "0");
    }

    #[test]
    fn a_stop_outlasts_the_workers_own_stop() {
        assert!(STOP_GRACE > exit::STOP_BOUND);
        assert!(STOP_GRACE > scryer_transcode_run::supervise::STOP_WAIT);
        assert!(STOP_GRACE - exit::STOP_BOUND >= scryer_transcode_run::supervise::STOP_WAIT);
    }

    #[test]
    fn the_worker_gets_only_the_environment_it_needs() {
        let vars = [
            ("PATH", "/usr/bin"),
            ("HOME", "/home/scryer"),
            ("LD_LIBRARY_PATH", "/opt/lib"),
            ("SCRYER_ENCRYPTION_KEY", "secret"),
            ("DATABASE_URL", "postgres://secret"),
            ("AWS_SECRET_ACCESS_KEY", "secret"),
        ]
        .map(|(name, value)| (OsString::from(name), OsString::from(value)));
        let kept: Vec<String> = worker_env(vars)
            .into_iter()
            .map(|(name, _)| name.into_string().unwrap())
            .collect();
        assert_eq!(kept, ["PATH", "HOME", "LD_LIBRARY_PATH"]);
    }

    #[test]
    fn the_workers_lines_keep_their_level() {
        assert_eq!(
            stderr_level("1765 Error worker: no scratch"),
            StderrLevel::Error
        );
        assert_eq!(
            stderr_level("1765 Warn worker::link: link down"),
            StderrLevel::Warn
        );
        assert_eq!(stderr_level("1765 Info worker: up"), StderrLevel::Info);
        assert_eq!(
            stderr_level("thread 'main' panicked at src/x.rs:1"),
            StderrLevel::Warn
        );
        assert_eq!(
            stderr_level("Error the core"),
            StderrLevel::Warn,
            "not a log line"
        );
    }

    #[tokio::test]
    async fn a_cut_line_is_dropped_without_being_held() {
        let long = vec![b'x'; 3 * MAX_STDERR_LINE as usize];
        let mut input = long.clone();
        input.extend_from_slice(b"\nnext\n");
        let mut reader = BufReader::with_capacity(64, &input[..]);
        let mut line = Vec::new();
        (&mut reader)
            .take(MAX_STDERR_LINE)
            .read_until(b'\n', &mut line)
            .await
            .unwrap();
        assert_eq!(line.len() as u64, MAX_STDERR_LINE);
        assert!(skip_line(&mut reader).await);
        line.clear();
        reader.read_until(b'\n', &mut line).await.unwrap();
        assert_eq!(line, b"next\n");
        assert!(!skip_line(&mut reader).await, "the stream ended");
    }

    #[test]
    fn a_stopped_supervision_writes_nothing_more() {
        let worker = LocalWorker::default();
        let old = 0;
        let new = worker.next_generation();
        worker.note_exit(old, LocalWorkerExit::Killed);
        worker.note_wait(old, Some(Utc::now()));
        assert_eq!(worker.state(), LocalWorkerState::default());
        worker.note_exit(new, LocalWorkerExit::Failed);
        assert_eq!(worker.state().last_exit, Some(LocalWorkerExit::Failed));
    }

    #[test]
    fn every_end_has_its_own_reason_code() {
        let ends = [
            LocalWorkerExit::Ended,
            LocalWorkerExit::Usage,
            LocalWorkerExit::StateUnusable,
            LocalWorkerExit::ScratchUnusable,
            LocalWorkerExit::ScratchLocked,
            LocalWorkerExit::Failed,
            LocalWorkerExit::Killed,
            LocalWorkerExit::StartFailed,
            LocalWorkerExit::Revoked,
        ];
        let codes: Vec<&str> = ends.iter().map(|end| end.code()).collect();
        let mut own = exit_reason::ALL.to_vec();
        own.push(exit_reason::REVOKED);
        assert_eq!(codes, own);
    }

    #[test]
    fn the_loop_reads_a_clean_end_as_no_failure_and_a_revoked_one_as_final() {
        use crate::transcoding::started_workers::refusal;
        assert_eq!(StartedWorkerExit::reason(&LocalWorkerExit::Ended), None);
        assert_eq!(
            StartedWorkerExit::reason(&LocalWorkerExit::Killed),
            Some(exit_reason::KILLED)
        );
        assert_eq!(
            StartedWorkerExit::reason(&LocalWorkerExit::Revoked),
            Some(refusal::REVOKED)
        );
    }

    #[test]
    fn the_status_signal_rings_on_a_change_and_not_on_a_repeat() {
        let worker = LocalWorker::default();
        let mut changed = worker.subscribe();
        changed.borrow_and_update();

        worker.note_wait(0, None);
        assert!(!changed.has_changed().unwrap(), "nothing changed");

        let until = Utc::now();
        worker.note_wait(0, Some(until));
        assert!(changed.has_changed().unwrap(), "a wait is signalled");
        changed.borrow_and_update();
        assert_eq!(worker.state().restarting_at, Some(until));

        worker.note_exit(0, LocalWorkerExit::Failed);
        assert!(changed.has_changed().unwrap(), "an end is signalled");
        changed.borrow_and_update();
        worker.note_exit(0, LocalWorkerExit::Failed);
        assert!(
            changed.has_changed().unwrap(),
            "a repeated end is signalled too: the record's link ended again"
        );
        assert_eq!(
            worker.state(),
            LocalWorkerState {
                last_exit: Some(LocalWorkerExit::Failed),
                restarting_at: Some(until),
            }
        );
    }
}
