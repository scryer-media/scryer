//! The checks a newly installed managed ffmpeg or worker runs before it is made
//! active: that it starts, prints its version line, and is a release passes
//! run with. What it can do is read by the local transcode worker, as any
//! worker reads its ffmpeg.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use scryer_transcode_command::ForkLevel;
use scryer_transcode_link::listings::{self, MAX_LISTING, Query};
use tokio::io::{AsyncRead, AsyncReadExt};

use super::refusal;
use crate::transcoding::driven::listings::{ListingRun, version_line};

/// How long the check may run. One that runs past it is ended and fails.
pub const PROBE_COMMAND_TIMEOUT: Duration = Duration::from_secs(20);

/// What the check of a managed ffmpeg found.
#[derive(Clone, Debug)]
pub struct LocalProbe {
    /// The ffmpeg checked.
    pub path: PathBuf,
    /// Why it cannot run passes; `None` when it can.
    pub refused: Option<refusal::LocalFfmpegReason>,
    /// The first line `-version` printed.
    pub version: Option<String>,
}

impl LocalProbe {
    pub fn ok(&self) -> bool {
        self.refused.is_none()
    }
}

/// Check the ffmpeg at `path`: run `-version` within `limit`, and refuse it
/// when it did not run, printed no version line, is older than the oldest
/// release passes run with, or is below the level disc and menu work needs.
pub async fn probe_local_ffmpeg(path: &Path, limit: Duration) -> LocalProbe {
    let refused = |refused, version| LocalProbe {
        path: path.to_path_buf(),
        refused: Some(refused),
        version,
    };
    let Some(ran) = run_listing(path, Query::Version.args(), limit).await else {
        return refused(refusal::LocalFfmpegReason::ProbeFailed, None);
    };
    let line = version_line(&ran.stdout);
    let version = listings::read_version(Some(ran.output()));
    let (Some(line), Ok(version), true) = (line, version, ran.success) else {
        return refused(refusal::LocalFfmpegReason::ProbeFailed, None);
    };
    if version
        .release()
        .is_none_or(|release| !release.meets_floor())
    {
        return refused(refusal::LocalFfmpegReason::FfmpegTooOld, Some(line));
    }
    if !ForkLevel::DISC_AND_MENU_WORK.reached_by(version.fork()) {
        return refused(refusal::LocalFfmpegReason::Outdated, Some(line));
    }
    LocalProbe {
        path: path.to_path_buf(),
        refused: None,
        version: Some(line),
    }
}

/// Run ffmpeg with `args`: standard output kept up to [`MAX_LISTING`]` + 1`
/// bytes and the rest read and dropped, standard error dropped. `None` when
/// it did not start or did not finish within `limit`; it is then ended.
async fn run_listing(path: &Path, args: Vec<String>, limit: Duration) -> Option<ListingRun> {
    let mut command = scryer_transcode_run::process::ffmpeg_command(path);
    command
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    scryer_transcode_run::process::lower_priority(&mut command);
    let mut child = scryer_transcode_run::process::start(&mut command).ok()?;
    let stdout = child.stdout.take()?;
    let finished = tokio::time::timeout(limit, async {
        let stdout = read_capped(stdout, MAX_LISTING + 1).await;
        let exit = child.wait().await;
        (stdout, exit)
    })
    .await;
    match finished {
        Ok((stdout, Ok(exit))) => Some(ListingRun {
            success: exit.success(),
            stdout,
        }),
        Ok((_, Err(_))) => None,
        Err(_) => {
            // Killed and not waited for: one stuck in the kernel cannot be
            // reaped, and the probe must still end. The runtime reaps it
            // once it ends.
            let _ = child.start_kill();
            None
        }
    }
}

/// Read `stream` to its end, keeping its first `keep` bytes.
async fn read_capped(mut stream: impl AsyncRead + Unpin, keep: usize) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match stream.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let room = keep.saturating_sub(kept.len());
                kept.extend_from_slice(&buf[..n.min(room)]);
            }
        }
    }
    kept
}

/// Check a newly installed worker at `path`: run `--version` within `limit`
/// with a cleared environment, and refuse it when it did not run, exited
/// with a status other than 0, or its banner
/// (`scryer-transcode-worker <version> (link protocol <n>)`) does not name
/// `version`. `None` when it passed.
pub async fn probe_worker(
    path: &Path,
    version: &str,
    limit: Duration,
) -> Option<refusal::worker::ManagedWorkerReason> {
    use super::refusal::worker;
    let mut command = tokio::process::Command::new(path);
    command
        .arg("--version")
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let Ok(mut child) = command.spawn() else {
        return Some(worker::ManagedWorkerReason::NewBinaryDidNotRun);
    };
    let Some(stdout) = child.stdout.take() else {
        return Some(worker::ManagedWorkerReason::NewBinaryDidNotRun);
    };
    let finished = tokio::time::timeout(limit, async {
        let stdout = read_capped(stdout, MAX_LISTING + 1).await;
        let exit = child.wait().await;
        (stdout, exit)
    })
    .await;
    let Ok((stdout, Ok(exit))) = finished else {
        return Some(worker::ManagedWorkerReason::NewBinaryDidNotRun);
    };
    let banner = String::from_utf8_lossy(&stdout);
    let Some(line) = banner.lines().next().filter(|_| exit.success()) else {
        return Some(worker::ManagedWorkerReason::NewBinaryDidNotRun);
    };
    let mut words = line.split_whitespace();
    match (words.next(), words.next()) {
        (Some("scryer-transcode-worker"), Some(reported)) if reported == version => None,
        (Some("scryer-transcode-worker"), Some(_)) => {
            Some(worker::ManagedWorkerReason::NewBinaryWrongVersion)
        }
        _ => Some(worker::ManagedWorkerReason::NewBinaryDidNotRun),
    }
}
