//! What the managed ffmpeg can do: its version line, then its listings,
//! read with the worker link's own reader as an SSH host's are.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use scryer_transcode_command::Os;
use scryer_transcode_link::checkin::FfmpegSource as LinkFfmpegSource;
use scryer_transcode_link::listings::{self, LISTINGS, MAX_LISTING, Query};
use tokio::io::{AsyncRead, AsyncReadExt};

use super::refusal;
use crate::transcoding::ssh_hosts::executor::{
    LISTING_CONCURRENCY, ListingRun, capabilities_of, read_encoder_help, read_listings,
    version_line, version_only_capabilities,
};
use crate::transcoding::workers::capabilities::WorkerCapabilities;

/// How long one probe command may run. One that runs past it is ended and
/// its listing named as unavailable.
pub const PROBE_COMMAND_TIMEOUT: Duration = Duration::from_secs(20);

/// What a probe of the managed ffmpeg found.
#[derive(Clone, Debug)]
pub struct LocalProbe {
    /// The ffmpeg probed.
    pub path: PathBuf,
    /// Why it cannot run passes; `None` when it can.
    pub refused: Option<&'static str>,
    /// The first line `-version` printed.
    pub version: Option<String>,
    /// What its listings said; `None` when `-version` did not run.
    pub capabilities: Option<Arc<WorkerCapabilities>>,
}

impl LocalProbe {
    pub fn ok(&self) -> bool {
        self.refused.is_none()
    }
}

/// Probe the ffmpeg at `path`: `-version`, then the nine listings and the
/// encoder help for each encoder a pass may name, [`LISTING_CONCURRENCY`]
/// at a time, each within `limit`.
pub async fn probe_local_ffmpeg(path: &Path, limit: Duration) -> LocalProbe {
    let ran = run_listing(path, Query::Version.args(), limit).await;
    let Some(ran) = ran else {
        return LocalProbe {
            path: path.to_path_buf(),
            refused: Some(refusal::PROBE_FAILED),
            version: None,
            capabilities: None,
        };
    };
    let line = version_line(&ran.stdout);
    let version = listings::read_version(Some(ran.output()));
    let (Some(line), Ok(version), true) = (line, version, ran.success) else {
        return LocalProbe {
            path: path.to_path_buf(),
            refused: Some(refusal::PROBE_FAILED),
            version: None,
            capabilities: Some(Arc::new(version_only_capabilities())),
        };
    };
    let too_old = version
        .release()
        .is_none_or(|release| !release.meets_floor());
    let dialect = version.dialect(Os::this_build());
    let runs = run_listings(path, &LISTINGS, limit).await;
    let mut read = read_listings(&runs);
    let help = listings::encoder_help_queries(
        dialect.as_ref(),
        read.encoders.as_deref().unwrap_or_default(),
    );
    let help_runs = run_listings(path, &help, limit).await;
    read.encoder_help = read_encoder_help(&help, &help_runs);
    let capabilities = capabilities_of(LinkFfmpegSource::Bundled, &version, read);
    LocalProbe {
        path: path.to_path_buf(),
        refused: too_old.then_some(refusal::FFMPEG_TOO_OLD),
        version: Some(line),
        capabilities: Some(Arc::new(capabilities)),
    }
}

/// Run each query, [`LISTING_CONCURRENCY`] at a time, and give what each
/// printed in the queries' order.
async fn run_listings(path: &Path, queries: &[Query], limit: Duration) -> Vec<Option<ListingRun>> {
    use futures_util::stream::{self, StreamExt};
    // Each run owns what it is given, so the probe stays `Send` in a task.
    let runs: Vec<_> = queries
        .iter()
        .map(|query| {
            let path = path.to_path_buf();
            let args = query.args();
            async move { run_listing(&path, args, limit).await }
        })
        .collect();
    stream::iter(runs)
        .buffered(LISTING_CONCURRENCY)
        .collect()
        .await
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
