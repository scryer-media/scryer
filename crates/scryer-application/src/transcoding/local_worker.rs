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
use std::process::Stdio;

use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};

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
/// pinned to Scryer's key, with the managed ffmpeg and the local worker's
/// scratch.
pub fn worker_args(core_fingerprint: &str, scratch: &Path, ffmpeg: &Path) -> Vec<OsString> {
    vec![
        "--link-stdio".into(),
        "--core-fingerprint".into(),
        core_fingerprint.into(),
        "--scratch".into(),
        scratch.as_os_str().to_owned(),
        "--ffmpeg".into(),
        ffmpeg.as_os_str().to_owned(),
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
