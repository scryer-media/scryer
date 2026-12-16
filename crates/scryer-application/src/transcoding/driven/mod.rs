//! What the runs Scryer drives itself share: the job layer a run reports
//! to ([`JobSink`]), the pieces it writes into Scryer's scratch
//! ([`Pieces`]), the hold on an executor a run's end can set
//! ([`HostHold`]), how a pass's context is built from an ffmpeg's listings,
//! the source server ffmpeg reads its source from, and the reading of those
//! listings ([`listings`]).

pub mod listings;
pub mod source_server;

use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use async_trait::async_trait;
use scryer_transcode_command::{Codecs, Filters, ForkLevel, Input, PassContext};
use scryer_transcode_link::messages::PassEnd;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tracing::warn;

use crate::disk::{Disk, Open, Parents, Remove};
use crate::transcoding::jobs::{
    TranscodePassEnd, TranscodePassOutcome, TranscodePiece, TranscodeSourceUse,
};
use crate::transcoding::workers::capabilities::{WorkerCapabilities, WorkerFfmpegListing};
use crate::transcoding::workers::check_in::{
    ScratchWriteTest, WorkerDistribution, WorkerFfmpeg, WorkerRuntime,
};
use crate::transcoding::workers::{FfmpegRelease, FfmpegSource, WorkerCheckIn};
use crate::{AppUseCase, RefusalFact};

/// How long to wait before asking again whether Scryer's scratch has room.
pub const ROOM_RETRY: Duration = Duration::from_secs(30);

/// The longest job id a run folder is named with.
const MAX_JOB_ID_CHARS: usize = 64;

/// How long a host whose scratch fell below the floor is left before it is
/// tried again; its next run reads the space again before it starts.
pub const SCRATCH_LOW_HOLD: Duration = Duration::from_secs(10 * 60);

/// How long after a failed probe a host is probed again.
pub const PROBE_RETRY: Duration = Duration::from_secs(60);

/// What a run asks of the job layer.
#[async_trait]
pub trait PassSink: Send + Sync {
    /// How much media time the pass has encoded: ffmpeg's output time, in
    /// microseconds.
    async fn encoded_progress(&self, encoded_us: u64);
    /// Keep a piece written and checked in Scryer's scratch. `false` when
    /// the job no longer wants it: the run deletes it again.
    async fn record_piece(&self, piece: TranscodePiece) -> bool;
    /// Whether Scryer's scratch has room for another piece.
    async fn scratch_room(&self) -> bool;
    /// The host scratch floor as it stands now, read at each space check in
    /// place of the run's own limit; `None` keeps the limit.
    fn scratch_floor(&self) -> Option<u64> {
        None
    }
    /// The run built ffmpeg's command: its shown arguments, with the source
    /// and devices replaced by placeholders, for the transcode's record.
    async fn command_built(&self, arguments: &[String]) {
        let _ = arguments;
    }
}

/// Why a host is given no further job for now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostHold {
    pub reason: &'static str,
    pub facts: Vec<RefusalFact>,
    /// The hold lasts until the host is probed again; otherwise until its
    /// scratch is read again later.
    pub until_probe: bool,
}

/// A pass end with only an outcome, a code and a detail.
pub(crate) fn simple_end(
    outcome: TranscodePassOutcome,
    code: &str,
    detail: String,
) -> TranscodePassEnd {
    TranscodePassEnd {
        ran: None,
        outcome,
        code: code.to_string(),
        facts: Vec::new(),
        guard: None,
        detail,
        source: None,
        attachments: None,
        guard_filter: None,
        guard_stream: None,
        exit_code: None,
    }
}

/// The end of a pass the pass builder refused.
pub(crate) fn refused_end(refused: scryer_transcode_command::Refusal) -> TranscodePassEnd {
    TranscodePassEnd {
        guard: Some(refused.code.to_string()),
        guard_filter: refused.filter,
        guard_stream: refused.stream,
        ..simple_end(
            TranscodePassOutcome::Refused,
            PassEnd::PassRefused.code(),
            refused.detail,
        )
    }
}

/// The end of a cancelled pass, with the source it used.
pub(crate) fn cancelled_end(used: TranscodeSourceUse, detail: String) -> TranscodePassEnd {
    TranscodePassEnd {
        source: Some(used),
        ..simple_end(
            TranscodePassOutcome::Cancelled,
            PassEnd::PassCancelled.code(),
            detail,
        )
    }
}

/// The context ffmpeg's command is resolved against: the host's listings
/// where the last probe read them, and nothing claimed where it did not.
pub(crate) fn pass_context<'a>(
    input: Input<'a>,
    capabilities: Option<&'a WorkerCapabilities>,
    devices: &'a std::collections::HashMap<String, String>,
    names: &'a ListedNames,
    fork: Option<ForkLevel>,
) -> PassContext<'a> {
    let listed = |listing: WorkerFfmpegListing| {
        capabilities.is_some_and(|caps| !caps.ffmpeg.unavailable.contains(&listing))
    };
    PassContext {
        input,
        devices,
        filters: if listed(WorkerFfmpegListing::Filters) {
            Filters::Listed(&names.filters)
        } else {
            Filters::Unknown
        },
        decoders: if listed(WorkerFfmpegListing::Decoders) {
            Codecs::Listed(&names.decoders)
        } else {
            Codecs::Unknown
        },
        encoders: if listed(WorkerFfmpegListing::Encoders) {
            Codecs::Listed(&names.encoders)
        } else {
            Codecs::Unknown
        },
        fork,
    }
}

/// The names the host's listings hold.
#[derive(Default)]
pub(crate) struct ListedNames {
    filters: Vec<String>,
    decoders: Vec<String>,
    encoders: Vec<String>,
}

impl ListedNames {
    pub(crate) fn of(capabilities: Option<&WorkerCapabilities>) -> Self {
        let Some(caps) = capabilities else {
            return Self::default();
        };
        Self {
            filters: caps.ffmpeg.filters.clone(),
            decoders: caps
                .ffmpeg
                .decoders
                .iter()
                .map(|codec| codec.name.clone())
                .collect(),
            encoders: caps
                .ffmpeg
                .encoders
                .iter()
                .map(|codec| codec.name.clone())
                .collect(),
        }
    }
}

/// Wait until Scryer's scratch has room. `false` when cancelled first.
pub(crate) async fn wait_for_room(sink: &dyn PassSink, stop: &CancellationToken) -> bool {
    loop {
        if stop.is_cancelled() {
            return false;
        }
        if sink.scratch_room().await {
            return true;
        }
        tokio::select! {
            () = tokio::time::sleep(ROOM_RETRY) => {}
            () = stop.cancelled() => return false,
        }
    }
}

/// Piece files of one run in the job's folder in Scryer's scratch. Only the
/// files this run creates are ever deleted, each by its exact path.
pub(crate) struct Pieces {
    dir: PathBuf,
    run: u32,
}

impl Pieces {
    pub(crate) fn new(dir: &Path, run: u32) -> Self {
        Self {
            dir: dir.to_path_buf(),
            run,
        }
    }

    /// The part file of the side stream (`None`) or of a segment, named as
    /// the link names its uploads.
    pub(crate) fn part(&self, segment: Option<u32>) -> PathBuf {
        let name = match segment {
            Some(index) => format!("r{}-v{index}", self.run),
            None => format!("r{}-side", self.run),
        };
        self.dir.join(format!("{name}.part"))
    }

    pub(crate) async fn create(&self, path: &Path) -> io::Result<tokio::fs::File> {
        let disk = Disk::process();
        disk.create_dir(self.dir.clone(), Parents::Create).await?;
        Ok(disk.open(path, Open::create()).await?)
    }

    /// Delete a part file this run created.
    pub(crate) async fn discard(&self, path: &Path) {
        if let Err(error) = Disk::process().remove(path, Remove::File).await {
            tracing::warn!(path = %path.display(), reason = error.reason(), error = %error, "could not delete a pass's piece file");
        }
    }

    /// Check a written part file's size, sync it, rename it to its piece
    /// name and record it. A piece the job does not take is deleted.
    ///
    /// `sent` is the size and CRC64-NVMe the bytes had as they arrived, when
    /// they crossed a stream Scryer read; the piece must hold that many
    /// bytes. A piece Scryer's own ffmpeg wrote into the job's folder has
    /// none, and its size is what the file holds. Returns the size kept.
    pub(crate) async fn commit(
        &self,
        part: &Path,
        segment: Option<u32>,
        sent: Option<(u64, u64)>,
        sink: &dyn PassSink,
    ) -> Result<u64, String> {
        let checked = async {
            let disk = Disk::process();
            let file = disk.open(part, Open::write_existing()).await?;
            let len = file.metadata().await?.len();
            if let Some((size, _)) = sent
                && len != size
            {
                return Err(io::Error::other(format!(
                    "the piece holds {len} bytes, not {size}"
                )));
            }
            // A piece is kept only when the disk confirms it is stored.
            disk.finish(part, file).await?.required()?;
            Ok(len)
        }
        .await;
        let size = match checked {
            Ok(len) => len,
            Err(error) => {
                self.discard(part).await;
                return Err(error.to_string());
            }
        };
        let piece_path = part.with_extension("mkv");
        // The piece name is this run's own: a piece an earlier attempt left
        // under it is replaced.
        if let Err(error) = Disk::process().move_replacing(part, &piece_path).await {
            self.discard(part).await;
            return Err(error.to_string());
        }
        let piece = TranscodePiece {
            run: self.run,
            segment,
            path: piece_path.to_string_lossy().into_owned(),
            size,
            crc: sent.map(|(_, crc)| crc),
            item: None,
        };
        if sink.record_piece(piece).await {
            Ok(size)
        } else {
            self.discard(&piece_path).await;
            Err("the job no longer takes this run's pieces".to_string())
        }
    }
}

/// A check-in for the dispatcher from an ffmpeg Scryer probed itself: its
/// version line and what its listings said. Hardware is not probed: only
/// software encoders are offered. The pass is built in this build, so every
/// field it reads is known.
pub(crate) fn probed_check_in(
    version: Option<&str>,
    capabilities: Option<&WorkerCapabilities>,
    source: FfmpegSource,
    scratch_low: bool,
) -> WorkerCheckIn {
    let release = version
        .and_then(scryer_transcode_command::FfmpegRelease::from_version_line)
        .map(|release| FfmpegRelease::new(release.major, release.minor));
    let encoders = capabilities
        .map(|caps| {
            caps.ffmpeg
                .encoders
                .iter()
                .map(|codec| codec.name.clone())
                .collect()
        })
        .unwrap_or_default();
    WorkerCheckIn {
        runtime: WorkerRuntime::Native,
        distribution: WorkerDistribution::Unknown,
        scratch_write_test: ScratchWriteTest::Passed,
        scratch_below_floor: scratch_low,
        ffmpeg: WorkerFfmpeg {
            found: true,
            version: version.map(str::to_string),
            release,
            source,
            encoders,
            fork_level: version
                .and_then(scryer_transcode_command::ForkLevel::from_version_line)
                .map(|level| level.0),
        },
        hardware_encoders_passed: Vec::new(),
        hardware_only: false,
        pass_fields: scryer_transcode_command::fields::ALL
            .iter()
            .map(|field| (*field).to_string())
            .collect(),
        ..WorkerCheckIn::default()
    }
}

/// The job layer, as a run Scryer drives (on an SSH host or on its own
/// machine) reports to it.
pub(crate) struct JobSink {
    pub(crate) app: AppUseCase,
    pub(crate) executor_id: String,
    pub(crate) job_id: String,
    /// The job's run this pass belongs to.
    pub(crate) run: u32,
}

#[async_trait]
impl PassSink for JobSink {
    async fn encoded_progress(&self, encoded_us: u64) {
        self.app
            .transcode_job_encoded_progress(&self.executor_id, &self.job_id, self.run, encoded_us)
            .await;
    }

    async fn record_piece(&self, piece: TranscodePiece) -> bool {
        match self
            .app
            .record_transcode_piece(&self.executor_id, &self.job_id, piece)
            .await
        {
            Ok(kept) => kept,
            Err(error) => {
                warn!(job_id = %self.job_id, executor_id = %self.executor_id, error = %error, "could not record a piece of a run Scryer drives");
                false
            }
        }
    }

    async fn scratch_room(&self) -> bool {
        self.app.transcode_scratch_room(&self.job_id).await
    }

    fn scratch_floor(&self) -> Option<u64> {
        Some(self.app.transcode_queue().ssh.scratch_floor())
    }

    async fn command_built(&self, arguments: &[String]) {
        self.app
            .record_transcode_arguments(&self.job_id, self.run, arguments.to_vec())
            .await;
    }
}

/// A task that is aborted when its handle is dropped, so nothing a probe or a
/// run started outlives it.
pub(crate) struct AbortOnDrop<T>(JoinHandle<T>);

impl<T> AbortOnDrop<T> {
    pub(crate) fn spawn<F>(task: F) -> Self
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        Self(tokio::spawn(task))
    }
}

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl<T> Future for AbortOnDrop<T> {
    type Output = Result<T, tokio::task::JoinError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0).poll(cx)
    }
}

/// Whether `job_id` is one a run folder is named with: plain letters,
/// digits and dashes, and not too long.
pub(crate) fn plain_job_id(job_id: &str) -> bool {
    !job_id.is_empty()
        && job_id.len() <= MAX_JOB_ID_CHARS
        && job_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}
