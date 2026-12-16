//! "Transcode on this machine": Scryer runs the transcode worker itself, as
//! a child of its own executable in a hidden mode ([`WORKER_MODE`]), with
//! the worker's link on the child's standard input and output. The child is
//! pointed at the managed ffmpeg and at a folder of its own in Scryer's
//! transcode scratch, and is served as one worker connection, so probing,
//! encoder offers, supervision, cleanup and trials all come from the worker.
//!
//! The child ends with Scryer on every platform: on Linux by a parent-death
//! signal, on Windows by a job object whose only handle Scryer holds, and
//! everywhere by its standard input closing, which ends the worker.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use chrono::{DateTime, Utc};

use scryer_transcode_link::exit;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::AppUseCase;
use crate::transcoding::local_ffmpeg::{LOCAL_EXECUTOR_ID, LOCAL_EXECUTOR_NAME, available_on};
use crate::transcoding::started_workers::StartedWorkerSeat;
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
/// scratch, and Scryer's scratch floor in whole GiB, rounded up.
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
    ]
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

/// Start `executable` in [`WORKER_MODE`] with `args`. Call it from an async
/// task, never from a blocking thread: on Linux the parent-death signal
/// follows the thread that started the child, and the runtime's worker
/// threads live as long as Scryer does.
pub fn spawn_worker(executable: &Path, args: &[OsString]) -> io::Result<WorkerChild> {
    let mut cmd = Command::new(executable);
    cmd.arg(WORKER_MODE)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(target_os = "linux")]
    {
        let parent = std::process::id() as libc::pid_t;
        // SAFETY: only async-signal-safe calls between fork and exec.
        unsafe {
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(io::Error::last_os_error());
                }
                // Scryer ended before the signal was armed.
                if libc::getppid() != parent {
                    return Err(io::Error::other("Scryer ended while starting the worker"));
                }
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    let group = crate::child_process::ProcessGroup::new()?;
    #[cfg(windows)]
    cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_SUSPENDED);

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

/// The first wait before the local worker is started again.
const FIRST_BACKOFF: Duration = Duration::from_secs(1);
/// The longest wait before the local worker is started again.
const MAX_BACKOFF: Duration = Duration::from_secs(60);
/// A worker that ran at least this long starts again after the first wait.
const STEADY_RUN: Duration = Duration::from_secs(60);
/// How long a worker whose link closed is given to end its passes and exit
/// before it is killed.
const STOP_GRACE: Duration = Duration::from_secs(30);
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
    pub fn reason(self) -> &'static str {
        match self {
            Self::Ended => exit_reason::ENDED,
            Self::Usage => exit_reason::USAGE,
            Self::StateUnusable => exit_reason::STATE_UNUSABLE,
            Self::ScratchUnusable => exit_reason::SCRATCH_UNUSABLE,
            Self::ScratchLocked => exit_reason::SCRATCH_LOCKED,
            Self::Failed => exit_reason::FAILED,
            Self::Killed => exit_reason::KILLED,
            Self::StartFailed => exit_reason::START_FAILED,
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

/// The local worker's supervisor: running while it is wanted, started again
/// after it ends, and stopped when it is no longer wanted.
pub struct LocalWorker {
    running: Mutex<Option<(LocalWorkerWanted, CancellationToken)>>,
    state: Mutex<LocalWorkerState>,
    /// Counts up whenever what the settings page shows of the local worker
    /// may have changed: a start, an end, a wait, a check-in.
    changed: watch::Sender<u64>,
}

impl Default for LocalWorker {
    fn default() -> Self {
        Self {
            running: Mutex::new(None),
            state: Mutex::new(LocalWorkerState::default()),
            changed: watch::channel(0).0,
        }
    }
}

impl LocalWorker {
    /// How the last process ended and when the next start is due.
    pub fn state(&self) -> LocalWorkerState {
        *self.state.lock().unwrap_or_else(|p| p.into_inner())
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

    fn update(&self, change: impl FnOnce(&mut LocalWorkerState)) {
        let changed = {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            let before = *state;
            change(&mut state);
            *state != before
        };
        if changed {
            self.ring();
        }
    }

    /// Whether the local worker is wanted, as the last dispatch pass found.
    pub fn is_wanted(&self) -> bool {
        self.lock().is_some()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<(LocalWorkerWanted, CancellationToken)>> {
        self.running.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn note_exit(&self, exit: LocalWorkerExit) {
        self.update(|state| state.last_exit = Some(exit));
        // The worker's link ended with it: its record is no longer live.
        self.ring();
    }

    fn note_wait(&self, until: Option<DateTime<Utc>>) {
        self.update(|state| state.restarting_at = until);
    }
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
        Ok(Some(LocalWorkerWanted {
            executable,
            ffmpeg,
            scratch,
        }))
    }

    /// Start, start again or stop the local worker to match what is wanted.
    /// Called by each dispatch pass; it does nothing when nothing changed.
    pub(crate) fn sync_local_worker(&self, wanted: Option<LocalWorkerWanted>) {
        let supervisor = self.transcode_queue().local.worker.clone();
        let mut running = supervisor.lock();
        if running.as_ref().map(|(was, _)| was) == wanted.as_ref() {
            return;
        }
        if let Some((_, stop)) = running.take() {
            stop.cancel();
            info!("stopping the local transcode worker");
        }
        supervisor.note_wait(None);
        let Some(wanted) = wanted else {
            supervisor.ring();
            return;
        };
        let stop = CancellationToken::new();
        *running = Some((wanted.clone(), stop.clone()));
        drop(running);
        let app = self.clone();
        tokio::spawn(async move { app.supervise_local_worker(wanted, stop).await });
    }

    /// Keep the local worker running until `stop`: start it, serve it, and
    /// start it again after a wait that grows while it keeps ending.
    async fn supervise_local_worker(&self, wanted: LocalWorkerWanted, stop: CancellationToken) {
        // One seat while the thread setting stays: a worker that keeps
        // failing before its first handshake does not write its record again.
        let mut seat: Option<StartedWorkerSeat> = None;
        let mut backoff = FIRST_BACKOFF;
        while !stop.is_cancelled() {
            let threads = match self.local_ffmpeg_threads().await {
                Ok(threads) => threads,
                Err(error) => {
                    warn!(error = %error, "could not read the local transcode worker's thread setting");
                    ExecutorThreads::default()
                }
            };
            if seat.as_ref().is_none_or(|seat| seat.cpu_threads != threads) {
                seat = Some(StartedWorkerSeat::new(
                    LOCAL_EXECUTOR_ID.to_string(),
                    LOCAL_EXECUTOR_NAME.to_string(),
                    threads,
                ));
            }
            let Some(seat) = seat.as_ref() else {
                return;
            };
            let supervisor = self.transcode_queue().local.worker.clone();
            supervisor.note_wait(None);
            let started = tokio::time::Instant::now();
            let exit = match self.run_local_worker_once(&wanted, seat, &stop).await {
                Ok(exit) => {
                    match exit {
                        LocalWorkerExit::Ended => info!("the local transcode worker ended"),
                        exit => warn!(exit = ?exit, "the local transcode worker stopped"),
                    }
                    exit
                }
                Err(error) => {
                    warn!(error = %error, "the local transcode worker could not run");
                    LocalWorkerExit::StartFailed
                }
            };
            supervisor.note_exit(exit);
            if stop.is_cancelled() {
                return;
            }
            if started.elapsed() >= STEADY_RUN {
                backoff = FIRST_BACKOFF;
            }
            let until = chrono::Duration::from_std(backoff)
                .ok()
                .map(|wait| Utc::now() + wait);
            supervisor.note_wait(until);
            // A stop that came in meanwhile has cleared the wait already, or
            // clears it here.
            if stop.is_cancelled() {
                supervisor.note_wait(None);
                return;
            }
            tokio::select! {
                () = stop.cancelled() => {
                    supervisor.note_wait(None);
                    return;
                }
                () = tokio::time::sleep(backoff) => {}
            }
            backoff = (backoff * 2).min(MAX_BACKOFF);
        }
    }

    /// Start the local worker once and serve it until its link ends or
    /// `stop`; then let it end, or end it, and say how it ended.
    async fn run_local_worker_once(
        &self,
        wanted: &LocalWorkerWanted,
        seat: &StartedWorkerSeat,
        stop: &CancellationToken,
    ) -> crate::AppResult<LocalWorkerExit> {
        let core = self.started_worker_core_fingerprint()?;
        let scratch = local_worker_scratch(&wanted.scratch);
        crate::disk::Disk::process()
            .create_dir(scratch.clone(), crate::disk::Parents::Create)
            .await
            .map_err(|error| {
                crate::AppError::Repository(format!(
                    "could not make the local transcode worker's scratch folder: {error}"
                ))
            })?;
        let floor = self.services.config.transcode_scratch_floor;
        let args = worker_args(&core, &scratch, &wanted.ffmpeg, floor);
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
            served = self.serve_started_worker(seat, "this machine", io) => Some(served),
            () = stop.cancelled() => None,
        };
        // The link's stream is dropped: the worker sees its input close,
        // ends its passes and exits.
        if let Some(Err(error)) = &served {
            warn!(error = %error, "the local transcode worker's link ended");
        }
        let status = match tokio::time::timeout(STOP_GRACE, child.wait()).await {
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
        if line.last() != Some(&b'\n') {
            // A cut line: drop the rest of it.
            let mut rest = Vec::new();
            let _ = reader.read_until(b'\n', &mut rest).await;
        }
        let text = String::from_utf8_lossy(&line);
        info!(target: "scryer::transcode_worker", executor_id = LOCAL_EXECUTOR_ID, "{}", text.trim_end());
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
            ]
        );
        assert_eq!(
            worker_args("k", Path::new("s"), Path::new("f"), 0)
                .last()
                .unwrap(),
            "0"
        );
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
        ];
        let reasons: Vec<&str> = ends.iter().map(|end| end.reason()).collect();
        assert_eq!(reasons, exit_reason::ALL);
    }

    #[test]
    fn the_status_signal_rings_on_a_change_and_not_on_a_repeat() {
        let worker = LocalWorker::default();
        let mut changed = worker.subscribe();
        changed.borrow_and_update();

        worker.note_wait(None);
        assert!(!changed.has_changed().unwrap(), "nothing changed");

        let until = Utc::now();
        worker.note_wait(Some(until));
        assert!(changed.has_changed().unwrap(), "a wait is signalled");
        changed.borrow_and_update();
        assert_eq!(worker.state().restarting_at, Some(until));

        worker.note_exit(LocalWorkerExit::Failed);
        assert!(changed.has_changed().unwrap(), "an end is signalled");
        changed.borrow_and_update();
        worker.note_exit(LocalWorkerExit::Failed);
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
