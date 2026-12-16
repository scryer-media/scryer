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

use scryer_transcode_link::exit;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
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
}

/// The local worker's supervisor: running while it is wanted, started again
/// after it ends, and stopped when it is no longer wanted.
#[derive(Default)]
pub struct LocalWorker {
    running: Mutex<Option<(LocalWorkerWanted, CancellationToken)>>,
    /// How the last process ended, while one has.
    last_exit: Mutex<Option<LocalWorkerExit>>,
}

impl LocalWorker {
    /// How the last local worker process ended.
    pub fn last_exit(&self) -> Option<LocalWorkerExit> {
        *self.last_exit.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Whether the local worker is wanted, as the last dispatch pass found.
    pub fn is_wanted(&self) -> bool {
        self.lock().is_some()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<(LocalWorkerWanted, CancellationToken)>> {
        self.running.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn note_exit(&self, exit: LocalWorkerExit) {
        *self.last_exit.lock().unwrap_or_else(|p| p.into_inner()) = Some(exit);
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
        let Some(wanted) = wanted else {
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
            let started = tokio::time::Instant::now();
            match self.run_local_worker_once(&wanted, seat, &stop).await {
                Ok(exit) => {
                    self.transcode_queue().local.worker.note_exit(exit);
                    match exit {
                        LocalWorkerExit::Ended => info!("the local transcode worker ended"),
                        exit => warn!(exit = ?exit, "the local transcode worker stopped"),
                    }
                }
                Err(error) => warn!(error = %error, "the local transcode worker could not run"),
            }
            if stop.is_cancelled() {
                return;
            }
            if started.elapsed() >= STEADY_RUN {
                backoff = FIRST_BACKOFF;
            }
            tokio::select! {
                () = stop.cancelled() => return,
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
