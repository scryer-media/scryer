//! Transcode jobs: one media file encoded with one transcode profile.
//!
//! A job is queued by an administrator and kept in its own table from then
//! on. A job that has not started yet is no run: Activity reads it from the
//! queue's own page of waiting jobs, with what it waits for, and cancels,
//! pauses and resumes it through the job's own operations. Its first start
//! makes it a run in Scryer's activity, which it stays until it ends: the run
//! shows its progress and the worker it runs on, what it waits for when it
//! goes back to the queue, and its reason when it fails or is refused. A
//! restart takes the run back rather than starting another. Cancel is the
//! run's common cancel; pause and resume are the run's pause hooks. The
//! schedule and the pause switch pause running jobs and hold queued ones;
//! they never cancel.
//!
//! The queue is driven by [`TranscodeQueue`]: nothing polls it. Every path
//! that creates work for it (a job queued, resumed or released, a worker
//! connecting or ending a pass, the settings changing) rings its wake, and
//! the dispatcher otherwise waits for the next instant the schedule changes.
//!
//! A job runs on a remote worker, an SSH host or Scryer's own managed
//! ffmpeg; [`TranscodeExecutorKind`] names the kind it was last given to.

pub mod disc;
pub mod expert;
pub mod notice;
pub mod output_check;
pub mod pass_spec;
mod place;
pub mod plan;
pub mod preview;
mod queue;
pub mod read_progress;
pub mod refusal;
pub mod resume;
pub mod served_taps;
pub mod worker_title;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

#[cfg(test)]
pub(crate) use place::transcode_destination;
#[cfg(all(test, unix))]
pub(crate) use place::{PlacedTranscode, PlacementFailure, place_transcode_output};
pub(crate) use place::{PlacementRequest, placement_error_may_pass};
pub(crate) use plan::copies_disc_titles;
pub use plan::{TranscodePass, TranscodePlan};
pub(crate) use queue::HeldTitleWork;
#[cfg(test)]
pub(crate) use queue::ProofGate;
pub(crate) use queue::TranscodeJobOrigin;
#[cfg(feature = "runtime-media-analysis")]
pub(crate) use queue::bounded_detail;
pub(crate) use queue::executor_ref;
pub(crate) use queue::scratch_free_bytes;
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(unused_imports))]
pub(crate) use queue::{DeliveredTitle, DiscImportJob};
#[cfg(test)]
pub(crate) use queue::{LOST_RUN_LIMIT, SCRYER_DEATHS_ALLOWED};
pub use queue::{
    RunningTranscodeJob, TranscodeAssignment, TranscodeJobCounts, TranscodeJobList,
    TranscodeJobQuery, TranscodePassEnd, TranscodePassGuard, TranscodePassOutcome, TranscodeQueue,
    TranscodeRunAnswer, TranscodeStart, TranscodeWaitingCount, TranscodeWaitingFor,
    TranscodeWorkerRefusal, WORKER_FAILED_PASS_LIMIT, WaitingTranscodeJobList,
};

use crate::transcode_profiles::TranscodeOriginal;
use crate::transcoding::record::{RunArguments, RunReport, TranscodeRecord};
use crate::{AppError, AppResult, JobTriggerSource, RefusalFact};

/// How many runs a job may start before a pass that keeps failing fails it.
pub const MAX_RUNS: u32 = 3;
/// The most jobs one list read returns.
pub const MAX_LIST_LIMIT: usize = 500;
/// The list page size when none is asked for.
pub const DEFAULT_LIST_LIMIT: usize = 50;

/// Where a job's encode runs: the kind of executor the job was last given
/// to. A job that has not started yet holds `RemoteWorker`, and its run is 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscodeExecutorKind {
    /// Scryer's own managed ffmpeg, in the Scryer process's host.
    ScryerFfmpeg,
    /// ffmpeg on an SSH transcode host.
    SshHost,
    /// ffmpeg on an enrolled remote worker, over the worker link.
    RemoteWorker,
}

impl TranscodeExecutorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ScryerFfmpeg => "scryer_ffmpeg",
            Self::SshHost => "ssh_host",
            Self::RemoteWorker => "remote_worker",
        }
    }

    pub fn from_stored(value: &str) -> Option<Self> {
        match value {
            "scryer_ffmpeg" => Some(Self::ScryerFfmpeg),
            "ssh_host" => Some(Self::SshHost),
            "remote_worker" => Some(Self::RemoteWorker),
            _ => None,
        }
    }

    /// The kind of the executor the dispatcher knows by `executor_id`, by
    /// the rule the run record names it with.
    pub fn of(executor_id: &str) -> Self {
        match crate::transcoding::record::RecordExecutor::of(executor_id) {
            crate::transcoding::record::RecordExecutor::ScryerFfmpeg => Self::ScryerFfmpeg,
            crate::transcoding::record::RecordExecutor::SshHost => Self::SshHost,
            crate::transcoding::record::RecordExecutor::RemoteWorker => Self::RemoteWorker,
        }
    }
}

/// Where a job is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeJobState {
    /// Waiting for a worker, the schedule or the jobs ahead of it.
    Queued,
    /// Given to a worker. A worker that drops off leaves the job waiting
    /// for it here.
    Running,
    /// Stopped by an administrator, a blocked schedule window or the pause
    /// switch. It goes back to the queue when resumed or allowed again.
    Paused,
    /// Every piece is in Scryer's scratch; they are being joined.
    Assembling,
    /// The joined file passed verification and is in the library as the
    /// title's file. The `placedMediaFile` and `original` facts say which
    /// file it became and what happened to the original.
    Placed,
    Failed,
    /// Refused before it ran: the profile or the source cannot be served.
    Refused,
    Cancelled,
}

impl TranscodeJobState {
    pub const ALL: [Self; 8] = [
        Self::Queued,
        Self::Running,
        Self::Paused,
        Self::Assembling,
        Self::Placed,
        Self::Failed,
        Self::Refused,
        Self::Cancelled,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Assembling => "assembling",
            Self::Placed => "placed",
            Self::Failed => "failed",
            Self::Refused => "refused",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_stored(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == value)
    }

    /// Whether the job has not ended. A media file has at most one job that
    /// has not ended.
    pub fn is_open(self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Running | Self::Paused | Self::Assembling
        )
    }
}

/// One output piece of a run, as Scryer holds it in its scratch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodePiece {
    pub run: u32,
    /// The encoded video's segment number; `None` for the run's side
    /// stream (the copied and Opus tracks).
    pub segment: Option<u32>,
    /// The exact path Scryer wrote it to. Only this path is ever deleted.
    pub path: String,
    pub size: u64,
    /// CRC64-NVMe of the piece, as the worker sent and Scryer checked it.
    /// `None` when Scryer's own ffmpeg wrote it into the job's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crc: Option<u64>,
    /// The play item a disc job's copy piece is of; `None` for every other
    /// piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<u32>,
    /// The BLAKE3 in hex of a file or title a disc read brought, as the
    /// worker sent and Scryer checked it; `None` for every other piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blake3: Option<String>,
}

/// Where a pass read its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscodeSourceMode {
    /// Over the link, through the source handle.
    Link,
    /// The mapped file on the worker's own host.
    Mapped,
    /// The worker's own copy of the disc the title is on.
    Kept,
    /// A mode a newer worker reported that this build does not know.
    #[serde(other)]
    Unknown,
}

/// How a pass read its source, as its worker reported it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeSourceUse {
    pub mode: TranscodeSourceMode,
    /// The worker's code for why it did not use, or stopped using, the
    /// mapped source; `None` when there was nothing to report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
}

/// How one run's pass read its source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodePassSource {
    pub run: u32,
    #[serde(flatten)]
    pub used: TranscodeSourceUse,
}

/// A mapped source as a job keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptMappedSource {
    pub host_path: String,
    pub size_bytes: u64,
    pub sample_bytes: u64,
    /// BLAKE3 of the sample windows, hex.
    pub sample_blake3: String,
}

impl KeptMappedSource {
    pub fn from_mapped(source: &crate::transcoding::storage_mappings::MappedSource) -> Self {
        Self {
            host_path: source.host_path.clone(),
            size_bytes: source.size_bytes,
            sample_bytes: source.sample_bytes,
            sample_blake3: blake3::Hash::from_bytes(source.sample_blake3)
                .to_hex()
                .to_string(),
        }
    }

    pub fn to_mapped(&self) -> Option<crate::transcoding::storage_mappings::MappedSource> {
        Some(crate::transcoding::storage_mappings::MappedSource {
            host_path: self.host_path.clone(),
            size_bytes: self.size_bytes,
            sample_bytes: self.sample_bytes,
            sample_blake3: *blake3::Hash::from_hex(&self.sample_blake3).ok()?.as_bytes(),
        })
    }
}

/// The mapped source chosen for a job on one worker, taken once and kept:
/// the source the worker is sent, or the code of why it is sent none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeMappedChoice {
    pub worker_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<KeptMappedSource>,
    /// Why the worker is sent none, or the worker's own code once a mapped
    /// read failed during a pass, kept as it was sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<
        crate::reason_codes::StoredReason<
            crate::transcoding::storage_mappings::refusal::unavailable::MappedSourceReason,
        >,
    >,
}

/// How many runs' source reads a job keeps, newest last.
pub const MAX_PASS_SOURCES: usize = 16;

/// What a job holds of its output so far: the pieces of its current run
/// that Scryer confirmed. Beside them, the mapped source chosen for its
/// worker and how its recent passes read their source.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeLedger {
    pub pieces: Vec<TranscodePiece>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mapped: Option<TranscodeMappedChoice>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<TranscodePassSource>,
    /// The runs whose executor had a thread count it does not read, so the
    /// pass ran without it; newest last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threads_not_sent: Vec<TranscodeThreadsNotSent>,
    /// The runs lost to their host or connection in a row without new
    /// finished segments; `None` once a run kept some, or before any loss.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lost: Option<TranscodeLostRuns>,
    /// The times Scryer stopped without shutting down while it ran a part
    /// of the job itself, by part.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scryer_deaths: Vec<TranscodePhaseDeaths>,
    /// What the next run goes on from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume: Option<resume::TranscodeResume>,
    /// The grid of the source stream each Opus track is made from, by
    /// index in the plan's tracks, measured once for the job; `None` until
    /// it is. A track missing here has no measurable grid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opus_grids: Option<BTreeMap<usize, resume::OpusGrid>>,
    /// The failed tries to make the job's plan from its source; `None` once
    /// it has one, or before any failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_delay: Option<TranscodePlanDelay>,
}

/// The tries in a row that gave a queued job no plan, for reasons that may
/// pass.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodePlanDelay {
    pub attempts: u32,
    /// Set while the source cannot be read although its library folder is
    /// there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<TranscodeSourceUnreadable>,
}

/// A source that cannot be read although its library folder is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeSourceUnreadable {
    /// When the first try found it so.
    pub since: DateTime<Utc>,
    /// The tries that found it so, in a row.
    pub tries: u32,
}

/// Runs of a job lost in a row to their host or connection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeLostRuns {
    pub count: u32,
    /// When the last one was lost: the next run waits from here.
    pub at: DateTime<Utc>,
}

/// The times Scryer died while it ran one part of a job itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodePhaseDeaths {
    /// The part, as the `phase` fact names it.
    pub phase: crate::reason_codes::StoredReason<refusal::InProcessPhase>,
    pub count: u32,
}

/// A run whose pass ran without its executor's thread count, because the
/// executor does not read the field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeThreadsNotSent {
    pub run: u32,
    pub threads: u16,
}

impl TranscodeJob {
    /// The job's reason, when this build knows it.
    pub fn known_reason(&self) -> Option<refusal::TranscodeReason> {
        self.reason.as_ref().and_then(|reason| reason.known())
    }
}

impl TranscodeLedger {
    /// The times Scryer stopped without shutting down under any part of
    /// the job it ran itself.
    pub fn scryer_deaths(&self) -> u32 {
        self.scryer_deaths
            .iter()
            .fold(0, |sum, deaths| sum.saturating_add(deaths.count))
    }

    /// Keep that a run's pass ran without the executor's thread count,
    /// replacing an earlier note of the same run.
    pub fn record_threads_not_sent(&mut self, run: u32, threads: u16) {
        self.threads_not_sent.retain(|note| note.run != run);
        self.threads_not_sent
            .push(TranscodeThreadsNotSent { run, threads });
        if self.threads_not_sent.len() > MAX_PASS_SOURCES {
            let excess = self.threads_not_sent.len() - MAX_PASS_SOURCES;
            self.threads_not_sent.drain(..excess);
        }
    }

    /// Keep how a run's pass read its source, replacing an earlier report
    /// of the same run.
    pub fn record_source(&mut self, run: u32, used: TranscodeSourceUse) {
        self.sources.retain(|source| source.run != run);
        self.sources.push(TranscodePassSource { run, used });
        if self.sources.len() > MAX_PASS_SOURCES {
            let excess = self.sources.len() - MAX_PASS_SOURCES;
            self.sources.drain(..excess);
        }
    }

    pub fn video_segments(&self, run: u32) -> Vec<&TranscodePiece> {
        let mut segments: Vec<&TranscodePiece> = self
            .pieces
            .iter()
            .filter(|piece| piece.run == run && piece.segment.is_some())
            .collect();
        segments.sort_by_key(|piece| piece.segment);
        segments
    }

    /// The held video segments, in order: each number once, from the run
    /// that made it.
    pub fn held_segments(&self) -> Vec<&TranscodePiece> {
        let mut segments: Vec<&TranscodePiece> = self
            .pieces
            .iter()
            .filter(|piece| piece.segment.is_some())
            .collect();
        segments.sort_by_key(|piece| (piece.segment, std::cmp::Reverse(piece.run)));
        segments.dedup_by_key(|piece| piece.segment);
        segments
    }

    pub fn side(&self, run: u32) -> Option<&TranscodePiece> {
        self.pieces
            .iter()
            .find(|piece| piece.run == run && piece.segment.is_none())
    }
}

/// What a job makes its file for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeSubject {
    /// A media file in the library, encoded into its replacement.
    MediaFile { media_file_id: String },
    /// A disc import's title, copied into one file that the import then
    /// places. One import may copy several titles, each by its own job.
    DiscImport {
        import_id: String,
        disc_title_id: String,
    },
    /// An inspected optical disc, read from its drive into Scryer's scratch.
    /// The job makes no file of its own: the disc folder it leaves is what
    /// the import's later jobs read.
    OpticalDisc { optical_import_id: String },
}

impl TranscodeSubject {
    pub fn media_file(media_file_id: impl Into<String>) -> Self {
        Self::MediaFile {
            media_file_id: media_file_id.into(),
        }
    }

    pub fn media_file_id(&self) -> Option<&str> {
        match self {
            Self::MediaFile { media_file_id } => Some(media_file_id),
            Self::DiscImport { .. } | Self::OpticalDisc { .. } => None,
        }
    }

    pub fn import_id(&self) -> Option<&str> {
        match self {
            Self::DiscImport { import_id, .. } => Some(import_id),
            Self::MediaFile { .. } | Self::OpticalDisc { .. } => None,
        }
    }

    /// The disc title a disc import's job copies.
    pub fn disc_title_id(&self) -> Option<&str> {
        match self {
            Self::DiscImport { disc_title_id, .. } => Some(disc_title_id),
            Self::MediaFile { .. } | Self::OpticalDisc { .. } => None,
        }
    }

    pub fn optical_import_id(&self) -> Option<&str> {
        match self {
            Self::OpticalDisc { optical_import_id } => Some(optical_import_id),
            Self::MediaFile { .. } | Self::DiscImport { .. } => None,
        }
    }
}

/// What the read of an optical disc needs from its drive. A read runs only
/// on the worker that holds the drive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalRead {
    pub worker_id: String,
    pub drive_id: String,
    /// The disc's BLAKE3 fingerprint as it was inspected, hex. The worker
    /// refuses a read of any other disc.
    pub fingerprint: String,
    /// The readers to try, in order.
    pub readers: Vec<scryer_domain::OpticalReaderKind>,
    /// The files the read uploads, in their order: the disc's stream files,
    /// or one for each of `titles`.
    pub files: Vec<OpticalReadFile>,
    /// What MakeMKV is asked for when only chosen titles are read, one for
    /// each of `files`, whose path is then the disc title's id and whose
    /// length is the most its MKV may hold. Empty when the read takes the
    /// whole disc.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub titles: Vec<scryer_transcode_command::TitleRequest>,
    /// Set when only the stretches of the clips the chosen titles play are
    /// read: one of `files` for each merged stretch, by its clip's path on
    /// the disc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranges: Option<OpticalRangesRead>,
    /// Whether the files are sent to Scryer, or stay on the worker that
    /// reads them.
    #[serde(default, skip_serializing_if = "sends_its_files")]
    pub place: scryer_domain::OpticalDiscPlace,
    /// What the worker said it holds, at the end of the last run of a read
    /// whose files stay there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<scryer_domain::OpticalHeldCopy>,
    /// Set while the read waits for its disc: a run stopped because the
    /// disc left the drive or another took its place. No run starts until
    /// the disc in the drive is found to be the read's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disc_hold: Option<DiscHold>,
    /// Runs started because the read's own disc came back to its drive.
    /// They are not among the [`Self::MOST_AUTOMATIC_RUNS`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub disc_returns: u32,
    /// Runs the worker did not take because it held another job: nothing of
    /// them ran, so they are not among the [`Self::MOST_AUTOMATIC_RUNS`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub refused_runs: u32,
    /// Attempts at the read that ended with a reader's own failure, at most
    /// [`scryer_domain::MOST_OPTICAL_READ_ATTEMPTS`]. The runs that followed
    /// them are not among the [`Self::MOST_AUTOMATIC_RUNS`].
    #[serde(default, skip_serializing_if = "is_zero")]
    pub failed_attempts: u32,
    /// How the last of them failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_failure: Option<scryer_domain::OpticalReadFailure>,
    /// When the next attempt may start; `None` unless one waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<DateTime<Utc>>,
    /// The drive's disc generation the last run started at: the disc the
    /// read's files came from. Only that disc is ejected after the read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_generation: Option<u64>,
    /// Bytes of the disc's files that a read of the whole disc does not send,
    /// as they came with its inspection. 0 for a read of chosen titles, and
    /// for one stored before they were counted.
    #[serde(default, skip_serializing_if = "is_no_bytes")]
    pub inspected_bytes: u64,
    /// Bytes of the disc's files its import holds from earlier runs, as last
    /// counted: the next run goes on from them.
    #[serde(default, skip_serializing_if = "is_no_bytes")]
    pub held_bytes: u64,
    /// The files of those held whole.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub held_files: u32,
    /// Set once every file was delivered, or for chosen titles what will be
    /// was, and they go into the import's folder: a start that finds it
    /// finishes that instead of reading again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<OpticalPlacement>,
    /// How each chosen title ended, kept while its files are placed: what a
    /// start that finishes the placement goes by.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_ends: Vec<scryer_domain::OpticalTitleRead>,
    /// The resource the read holds on its worker, `drive:<drive id>`.
    #[serde(skip)]
    resource: String,
}

/// How far a delivered read's files are on their way into its import's
/// folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalPlacement {
    /// Some may be there already, the others where they were accepted.
    Moving,
    /// All are there.
    Moved,
}

fn sends_its_files(place: &scryer_domain::OpticalDiscPlace) -> bool {
    *place == scryer_domain::OpticalDiscPlace::Scryer
}

fn is_no_bytes(bytes: &u64) -> bool {
    *bytes == 0
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// Why a read waits for its disc, and the drive's insertion already found
/// not to be it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscHold {
    pub cause: DiscHoldCause,
}

/// What a read waiting for its disc last found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscHoldCause {
    /// The disc left the drive during a run.
    Removed,
    /// Another disc took the place of the read's own during a run.
    Changed,
    /// The disc put in the drive since is another disc.
    OtherDisc,
    /// The disc put in the drive since could not be checked.
    Unchecked,
}

impl DiscHoldCause {
    /// The optical import's attention code while its read waits.
    pub fn reason(self) -> crate::optical::refusal::OpticalReason {
        use crate::optical::refusal;
        match self {
            Self::Removed => refusal::OpticalReason::DiscRemoved,
            Self::Changed => refusal::OpticalReason::DiscChanged,
            Self::OtherDisc => refusal::OpticalReason::AnotherDiscInDrive,
            Self::Unchecked => refusal::OpticalReason::DiscUnreadable,
        }
    }
}

/// One file a read uploads: a stream file by its path on the disc, or a
/// chosen title's MKV by the title's id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalReadFile {
    pub path: String,
    pub length: u64,
}

/// What a read of only the clip stretches its chosen titles play asks for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalRangesRead {
    /// The stretches, as the titles' play items name them.
    pub clips: Vec<scryer_transcode_command::ClipRange>,
    pub titles: Vec<OpticalRangeTitle>,
}

/// One title of such a read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalRangeTitle {
    pub disc_title_id: String,
    /// The files of the read it plays, by their place in it.
    pub files: Vec<u32>,
}

impl OpticalRangesRead {
    /// The files the read sends, as its worker merges the stretches.
    pub fn merged(&self) -> Option<Vec<scryer_transcode_command::MergedRange>> {
        self.request().merged()
    }

    /// The read as its worker is asked for it.
    pub fn request(&self) -> scryer_transcode_command::RangeRead {
        scryer_transcode_command::RangeRead {
            ranges: self.clips.clone(),
        }
    }
}

/// One run of an optical read, as the link gives it to the drive's worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalReadStart {
    pub job_id: String,
    pub run: u32,
    pub drive_id: String,
    /// The drive's disc generation the worker reports now.
    pub generation: u64,
    pub fingerprint: [u8; 32],
    pub readers: Vec<scryer_domain::OpticalReaderKind>,
    pub files: Vec<OpticalReadFile>,
    /// As the read's own `titles`.
    pub titles: Vec<scryer_transcode_command::TitleRequest>,
    /// As the read's own `ranges`.
    pub ranges: Option<OpticalRangesRead>,
    /// As the read's own `place`.
    pub place: scryer_domain::OpticalDiscPlace,
    /// The import whose scratch folder keeps what the read sends across its
    /// runs; `None` keeps nothing past the run.
    pub keep: Option<OpticalReadKeep>,
    /// The menu language, a two-letter code, its worker is asked to draw the
    /// disc's menu in. No part of what the read is.
    pub menu_language: Option<&'static str>,
}

/// Whose and until when what a disc read sent is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalReadKeep {
    pub import_id: String,
    /// When the import expires, and what is kept for it with it.
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// What a disc read's worker sent of what it kept from an earlier run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpticalReadKept {
    /// Files sent whole from the worker's copy.
    pub files: u32,
    /// Files whose copy no longer matched and were read from the disc again.
    pub damaged: u32,
    pub chunks_sent: u64,
    /// Chunks Scryer already held.
    pub chunks_held: u64,
}

/// What an import holds of its read's files.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpticalReadHeld {
    /// Bytes, those of unfinished files included.
    pub bytes: u64,
    /// Files held whole.
    pub files: u32,
}

impl OpticalReadStart {
    /// The most bytes of the disc the run uploads: every stream file once, or
    /// every title at its largest. The menu's pages come beside them.
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|file| file.length).sum()
    }
}

impl OpticalRead {
    /// The run `run` of this read of job `job_id`, at the drive's current
    /// `generation`. What it sends is kept for the import `import_id` until
    /// that expires, which every change of a read puts off from `now`.
    /// `None` when the stored fingerprint is not a BLAKE3 digest in hex.
    pub fn start(
        &self,
        job_id: &str,
        import_id: &str,
        run: u32,
        generation: u64,
        now: DateTime<Utc>,
    ) -> Option<OpticalReadStart> {
        let mut fingerprint = [0u8; 32];
        if self.fingerprint.len() != 64 {
            return None;
        }
        for (byte, pair) in fingerprint
            .iter_mut()
            .zip(self.fingerprint.as_bytes().chunks(2))
        {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
        }
        Some(OpticalReadStart {
            job_id: job_id.to_string(),
            run,
            drive_id: self.drive_id.clone(),
            generation,
            fingerprint,
            readers: self.readers.clone(),
            files: self.files.clone(),
            titles: self.titles.clone(),
            ranges: self.ranges.clone(),
            place: self.place,
            keep: Some(OpticalReadKeep {
                import_id: import_id.to_owned(),
                expires_at: scryer_domain::optical_copy_expires_at(now),
            }),
            menu_language: None,
        })
    }

    /// Most new runs Scryer starts by itself for one read, after the
    /// worker restarted or the link was lost. The operator starts the first.
    pub const MOST_AUTOMATIC_RUNS: u32 = 2;

    /// Most runs Scryer starts by itself because the read's disc came back.
    /// A drive that keeps losing its disc ends the read after them.
    pub const MOST_DISC_RETURNS: u32 = 5;

    /// Whether the read may wait for its disc once more.
    pub fn may_wait_for_disc(&self) -> bool {
        self.disc_returns < Self::MOST_DISC_RETURNS
    }

    /// Most runs the worker may refuse as busy before the read ends. Each
    /// waits for the worker to report the drive free, so only a worker that
    /// reports it free and refuses it again and again gets there.
    pub const MOST_REFUSED_RUNS: u32 = 50;

    /// Whether the job's run `run` may start: the first, one started
    /// because the read's disc came back, one in place of a run the worker
    /// refused, the next attempt after a failed one, or one of the automatic
    /// ones.
    pub fn may_start(&self, run: u32) -> bool {
        u64::from(run)
            <= 1 + u64::from(self.disc_returns)
                + u64::from(self.refused_runs)
                + u64::from(self.failed_attempts)
                + u64::from(Self::MOST_AUTOMATIC_RUNS)
    }

    /// Count an attempt that ended with `failure` at `now`. Returns whether
    /// another may follow, which then waits a short while: a drive that
    /// failed is left to settle, longer the second time.
    pub fn attempt_failed(
        &mut self,
        failure: scryer_domain::OpticalReadFailure,
        now: DateTime<Utc>,
    ) -> bool {
        self.failed_attempts = self.failed_attempts.saturating_add(1);
        self.last_failure = Some(failure);
        let again = !self.out_of_attempts();
        self.retry_at = again.then(|| {
            now + if self.failed_attempts == 1 {
                chrono::Duration::seconds(30)
            } else {
                chrono::Duration::minutes(2)
            }
        });
        again
    }

    /// Whether every attempt of the read failed: only the operator starts
    /// another.
    pub fn out_of_attempts(&self) -> bool {
        self.failed_attempts >= scryer_domain::MOST_OPTICAL_READ_ATTEMPTS
    }

    /// Where the read stands over its attempts, with `finished` of its files
    /// here.
    pub fn attempts(&self, finished: u32) -> scryer_domain::OpticalReadAttempts {
        scryer_domain::OpticalReadAttempts {
            attempt: self
                .failed_attempts
                .saturating_add(1)
                .min(scryer_domain::MOST_OPTICAL_READ_ATTEMPTS),
            finished_files: finished,
            total_files: u32::try_from(self.files.len()).unwrap_or(u32::MAX),
            last_failure: self.last_failure,
            retry_at: self.retry_at,
        }
    }

    pub fn new(
        worker_id: String,
        drive_id: String,
        fingerprint: String,
        readers: Vec<scryer_domain::OpticalReaderKind>,
        files: Vec<OpticalReadFile>,
    ) -> Self {
        let resource = format!("drive:{drive_id}");
        Self {
            worker_id,
            drive_id,
            fingerprint,
            readers,
            files,
            titles: Vec::new(),
            ranges: None,
            place: scryer_domain::OpticalDiscPlace::Scryer,
            held: None,
            disc_hold: None,
            disc_returns: 0,
            refused_runs: 0,
            failed_attempts: 0,
            last_failure: None,
            retry_at: None,
            read_generation: None,
            inspected_bytes: 0,
            held_bytes: 0,
            held_files: 0,
            placement: None,
            title_ends: Vec::new(),
            resource,
        }
    }

    /// The same read, of chosen titles alone: each its id, what MakeMKV is
    /// asked for and, with that, the most its MKV may hold.
    pub fn of_titles(
        worker_id: String,
        drive_id: String,
        fingerprint: String,
        titles: Vec<(String, scryer_transcode_command::TitleRequest)>,
    ) -> Self {
        let (files, titles) = titles
            .into_iter()
            .map(|(id, request)| {
                (
                    OpticalReadFile {
                        path: id,
                        length: request.max_bytes,
                    },
                    request,
                )
            })
            .unzip();
        Self {
            titles,
            ..Self::new(
                worker_id,
                drive_id,
                fingerprint,
                vec![scryer_domain::OpticalReaderKind::MakeMkv],
                files,
            )
        }
    }

    /// The same read, of the stretches of the clips the chosen titles play.
    /// `None` when the stretches do not merge.
    pub fn of_ranges(
        worker_id: String,
        drive_id: String,
        fingerprint: String,
        ranges: OpticalRangesRead,
    ) -> Option<Self> {
        let files = ranges
            .merged()?
            .into_iter()
            .map(|range| OpticalReadFile {
                path: range.path,
                length: range.length,
            })
            .collect();
        Some(Self {
            ranges: Some(ranges),
            ..Self::new(
                worker_id,
                drive_id,
                fingerprint,
                vec![scryer_domain::OpticalReaderKind::MakeMkv],
                files,
            )
        })
    }

    /// Whether MakeMKV writes an MKV of each chosen title.
    pub fn reads_titles(&self) -> bool {
        !self.titles.is_empty()
    }

    /// Whether only chosen titles of the disc are read, as MKVs or as the
    /// stretches of the clips they play.
    pub fn reads_chosen(&self) -> bool {
        self.reads_titles() || self.ranges.is_some()
    }

    /// Whether the files stay on the worker that reads them.
    pub fn stays_on_worker(&self) -> bool {
        match self.place {
            scryer_domain::OpticalDiscPlace::Worker => true,
            scryer_domain::OpticalDiscPlace::Scryer => false,
        }
    }

    /// Take what the worker says it holds, with its counts.
    pub fn hold(&mut self, held: Option<scryer_domain::OpticalHeldCopy>) {
        let files = held.as_ref().map_or(&[][..], |held| held.files.as_slice());
        self.held_bytes = files
            .iter()
            .fold(0u64, |sum, file| sum.saturating_add(file.size))
            .min(self.total_bytes());
        self.held_files = u32::try_from(files.len().min(self.files.len())).unwrap_or(u32::MAX);
        self.held = held;
    }

    /// Whether the worker said it holds every file of the read whole.
    pub fn held_whole(&self) -> bool {
        let Some(held) = self.held.as_ref() else {
            return false;
        };
        let sizes: std::collections::HashMap<u32, (&str, u64)> = held
            .files
            .iter()
            .map(|file| (file.index, (file.path.as_str(), file.size)))
            .collect();
        !self.files.is_empty()
            && self.files.iter().enumerate().all(|(index, file)| {
                u32::try_from(index)
                    .ok()
                    .and_then(|index| sizes.get(&index))
                    == Some(&(file.path.as_str(), file.length))
            })
    }

    /// Decode a stored read; the resource is derived from its drive.
    pub fn from_stored(json: &str) -> Result<Self, scryer_codec::json::JsonError> {
        let mut read: Self = scryer_codec::json::from_str(json)?;
        read.resource = format!("drive:{}", read.drive_id);
        Ok(read)
    }

    pub fn resource(&self) -> &str {
        &self.resource
    }

    /// The room a worker needs beside the stretches it holds to make any one
    /// of the chosen titles of them: the title's file, and a play item's
    /// piece. `None` for a read that is not of stretches.
    pub fn title_room(&self) -> Option<u64> {
        let titles = self.ranges.as_ref()?.titles.iter();
        titles
            .map(|title| {
                let lengths = title
                    .files
                    .iter()
                    .filter_map(|file| self.files.get(usize::try_from(*file).ok()?))
                    .map(|file| file.length);
                let largest = lengths.clone().max().unwrap_or(0);
                lengths.fold(largest, u64::saturating_add)
            })
            .max()
    }

    /// Bytes every stream file holds together, or the most the chosen
    /// titles may.
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|file| file.length).sum()
    }

    /// [`Self::total_bytes`] of a read of chosen titles; `None` for the
    /// whole disc, whose size its import has.
    pub fn chosen_bytes(&self) -> Option<u64> {
        self.reads_chosen().then(|| self.total_bytes())
    }

    /// Bytes of the disc Scryer has once it `received` that much of the
    /// read: 0 before the first, and the whole disc's at the read's end.
    pub fn with_inspected(&self, received: u64) -> u64 {
        if received == 0 {
            0
        } else {
            received.saturating_add(self.inspected_bytes)
        }
    }
}

/// How a disc read's run ends when all of its files are held already and
/// nothing more is to be said of them.
#[derive(Clone, Debug)]
pub struct SettledOpticalRead {
    /// Every file, as the run's accepted pieces.
    pub pieces: Vec<TranscodePiece>,
    pub end: TranscodePassEnd,
    /// The import's reason; `None` for a read that ended well.
    pub reason: Option<crate::optical::refusal::PassReason>,
    /// What was said of the files when they were read.
    pub report: scryer_domain::OpticalReadReport,
}

impl TranscodeJob {
    /// The current run of the disc read this job is, at the drive's current
    /// `generation`; `None` for any other job.
    pub fn optical_start(&self, generation: u64) -> Option<OpticalReadStart> {
        self.optical.as_ref()?.start(
            &self.id,
            self.subject.optical_import_id()?,
            self.run,
            generation,
            Utc::now(),
        )
    }
}

/// A transcode job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeJob {
    pub id: String,
    pub subject: TranscodeSubject,
    pub title_id: String,
    /// The title's facet when the job was queued; `None` when the title was
    /// not found then.
    pub facet: Option<scryer_domain::MediaFacet>,
    pub episode_id: Option<String>,
    pub profile_id: String,
    /// The profile's revision the plan was made from.
    pub profile_revision: i64,
    pub executor: TranscodeExecutorKind,
    pub state: TranscodeJobState,
    pub worker_id: Option<String>,
    /// The current run; 0 until the job first starts. Every start or
    /// restart takes the next number.
    pub run: u32,
    /// Runs that ended in a failure a new run may get past.
    pub failed_runs: u32,
    /// Video segments of the current run Scryer holds.
    pub confirmed_segments: u32,
    pub plan: TranscodePlan,
    pub ledger: TranscodeLedger,
    /// A disc job's title and play items; `None` for a media file's job.
    pub disc: Option<disc::DiscRemux>,
    /// An optical read's drive and files; `None` for every other job.
    pub optical: Option<OpticalRead>,
    /// The catalog path the source is read from.
    pub source_path: String,
    pub source_size: u64,
    /// The joined file in Scryer's scratch, once assembled.
    pub output_path: Option<String>,
    pub output_size: Option<u64>,
    /// BLAKE3 of the joined file, hex.
    pub output_blake3: Option<String>,
    /// A code from [`refusal`]: why the job failed, was refused, paused or
    /// waits. A queued job whose last run an SSH host could not start or
    /// lost carries that run's code from the SSH hosts' refusal list until
    /// its next run starts.
    pub reason: Option<refusal::StoredTranscodeReason>,
    pub reason_facts: Vec<RefusalFact>,
    /// For people: a worker's or the join's own words. Never matched.
    pub detail: Option<String>,
    /// How the pass that failed the job ended, when a pass did.
    pub failure: Option<TranscodeJobFailure>,
    /// The activity run that shows the job now.
    pub job_run_id: Option<String>,
    pub queued_by: Option<String>,
    pub queued_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    /// What placement does with the source once the output is placed, as
    /// the job was queued with it. `None` when no choice was made: placement
    /// then follows the title's quality profile, and keeps the source when
    /// the profile names no choice.
    pub original: Option<TranscodeOriginal>,
    /// What queued the job: a person, a rule or a quality profile.
    pub started_by: JobTriggerSource,
    /// The rule or quality profile that queued the job.
    pub started_by_ref_id: Option<String>,
    /// Scryer died while it placed this job's file, and a start has begun
    /// checking whether that placement landed. Written with the load's one
    /// write for the jobs Scryer died under; a start that finds it set fails
    /// the job without checking again.
    pub placement_settle: bool,
}

/// How the pass that failed a job ended, kept with the job so why it failed
/// can be shown and translated after a restart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeJobFailure {
    /// The pass's end code, as the worker reported it
    /// (`PASS_FFMPEG_FAILED`, `PASS_STALLED` and the rest).
    pub pass_end: crate::reason_codes::StoredReason<refusal::PassEndCode>,
    /// ffmpeg's exit status, when it exited with one.
    pub exit_code: Option<i32>,
}

/// Which jobs a list read returns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscodeJobFilter {
    /// Only jobs in these states; all states when empty.
    pub states: Vec<TranscodeJobState>,
    pub media_file_id: Option<String>,
}

/// What an open job does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscodeJobStage {
    /// It waits for a worker.
    Queued,
    /// It waits to be resumed.
    Paused,
    /// A disc title's streams are copied out of the disc and added to its
    /// file, here or by the worker that holds the disc.
    Copying,
    /// A worker encodes its source.
    Encoding,
    /// Scryer joins its finished parts and checks the file.
    Joining,
    /// Its joined file is verified and placed, or waits to be tried again.
    Placing,
}

impl TranscodeJobStage {
    /// What `job` does; `None` for a job that has ended.
    pub(crate) fn of(job: &TranscodeJob) -> Option<Self> {
        let copies = job.disc.as_ref().is_some_and(|disc| match disc.stage {
            disc::DiscStage::Remux | disc::DiscStage::Title => true,
            disc::DiscStage::Encode => false,
        });
        match job.state {
            TranscodeJobState::Queued => Some(Self::Queued),
            TranscodeJobState::Paused => Some(Self::Paused),
            TranscodeJobState::Running if copies => Some(Self::Copying),
            TranscodeJobState::Running => Some(Self::Encoding),
            TranscodeJobState::Assembling if job.output_blake3.is_some() => Some(Self::Placing),
            // Each copied item is added to the title's file before the next
            // one is copied.
            TranscodeJobState::Assembling if copies => Some(Self::Copying),
            TranscodeJobState::Assembling => Some(Self::Joining),
            TranscodeJobState::Placed
            | TranscodeJobState::Failed
            | TranscodeJobState::Refused
            | TranscodeJobState::Cancelled => None,
        }
    }
}

/// What an open job does now, and what its run last reported of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TranscodeJobStanding {
    pub(crate) stage: TranscodeJobStage,
    /// `None` before the job's first run.
    pub(crate) progress: Option<crate::JobRunProgress>,
}

/// The title and episode a job transcodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeJobSubjectIds {
    pub job_id: String,
    pub title_id: String,
    pub episode_id: Option<String>,
}

/// What a job that has not ended holds for its media file: the profile and
/// the original-file choice it was queued with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeOpenChoice {
    pub media_file_id: String,
    pub profile_id: String,
    pub original: Option<crate::transcode_profiles::TranscodeOriginal>,
}

/// A job no run shows yet: queued, or paused before its first start. Only
/// what Activity shows of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingTranscodeJob {
    pub id: String,
    pub subject: TranscodeSubject,
    pub title_id: String,
    pub episode_id: Option<String>,
    /// [`TranscodeJobState::Queued`] or [`TranscodeJobState::Paused`].
    pub state: TranscodeJobState,
    /// Why a paused job is paused, or why a queued one waits when its last
    /// try left a code.
    pub reason: Option<refusal::StoredTranscodeReason>,
    /// The facts behind the reason.
    pub reason_facts: Vec<RefusalFact>,
    pub queued_by: Option<String>,
    pub queued_at: DateTime<Utc>,
    pub started_by: JobTriggerSource,
    /// A code from [`refusal`] for what a queued job waits for, as the last
    /// dispatch pass found it. Kept in memory, so `None` until a pass after
    /// a restart decided it. Never read from the store.
    pub waiting_for: Option<refusal::TranscodeReason>,
}

impl WaitingTranscodeJob {
    pub fn of(job: &TranscodeJob) -> Self {
        Self {
            id: job.id.clone(),
            subject: job.subject.clone(),
            title_id: job.title_id.clone(),
            episode_id: job.episode_id.clone(),
            state: job.state,
            reason: job.reason.clone(),
            reason_facts: job.reason_facts.clone(),
            queued_by: job.queued_by.clone(),
            queued_at: job.queued_at,
            started_by: job.started_by,
            waiting_for: None,
        }
    }
}

/// What a job transcodes, as people name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeJobSubject {
    pub title_name: String,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
}

/// Storage for transcode jobs.
#[async_trait]
pub trait TranscodeJobRepository: Send + Sync {
    /// Store a new job unless its media file has a job that has not ended.
    /// Returns whether it was stored.
    async fn insert_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool>;
    /// Store a new disc job unless its import has a job that has not ended.
    /// Returns whether it was stored; a job whose subject is not a disc
    /// import is refused.
    async fn insert_disc_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool>;
    /// [`Self::insert_if_none_open`] for each job, in one write; whether
    /// each was stored, in the order given.
    async fn insert_many_if_none_open(&self, jobs: &[TranscodeJob]) -> AppResult<Vec<bool>> {
        let mut stored = Vec::with_capacity(jobs.len());
        for job in jobs {
            stored.push(self.insert_if_none_open(job).await?);
        }
        Ok(stored)
    }
    /// Write every column of the job but its id, media file, queue time,
    /// original-file choice and what queued it. With `run_record`, the same
    /// statement writes it as the job's transcode record and drops the
    /// arguments and report kept for an earlier run; the record must be for
    /// the job's run.
    async fn update(
        &self,
        job: &TranscodeJob,
        run_record: Option<&TranscodeRecord>,
    ) -> AppResult<()>;
    /// [`Self::update`] for each job, with no record, in one write: every
    /// job is written or none is.
    async fn update_many(&self, jobs: &[TranscodeJob]) -> AppResult<()> {
        for job in jobs {
            self.update(job, None).await?;
        }
        Ok(())
    }
    /// Write only the job's ledger, its confirmed segment count and its
    /// update time: what keeping an output piece changes.
    async fn update_ledger(&self, job: &TranscodeJob) -> AppResult<()>;
    /// Point each job at the activity run that shows it now, `(job id, run
    /// id)`, in one write. Jobs that no longer exist are skipped.
    async fn set_job_run_ids(&self, runs: &[(String, String)]) -> AppResult<()>;
    async fn get(&self, id: &str) -> AppResult<Option<TranscodeJob>>;
    /// What each listed job transcodes, `(job id, title id, episode id)`, in
    /// no particular order. Ids with no job are left out.
    async fn subjects(&self, ids: &[String]) -> AppResult<Vec<TranscodeJobSubjectIds>>;
    /// Jobs that have not ended, oldest queued first and then by id; at
    /// most `limit`.
    async fn list_open(&self, limit: usize) -> AppResult<Vec<TranscodeJob>>;
    /// The profile and original-file choice of each job that has not ended
    /// for any of the listed media files, in no particular order. At most
    /// one per file.
    async fn open_choices_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<TranscodeOpenChoice>>;
    /// A page of jobs, newest queued first and then by id descending.
    async fn list(
        &self,
        filter: &TranscodeJobFilter,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<TranscodeJob>>;
    /// A page of the jobs no run shows yet: queued or paused before their
    /// first start, oldest queued first and then by id. Only the jobs
    /// `queued_by` queued, when given.
    async fn list_waiting(
        &self,
        queued_by: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<WaitingTranscodeJob>>;
    /// How many jobs [`Self::list_waiting`] lists over every page.
    async fn count_waiting(&self, queued_by: Option<&str>) -> AppResult<u64>;
    /// The run ids of the jobs that have not ended and have a run.
    async fn open_job_run_ids(&self) -> AppResult<Vec<String>>;
    /// Mark the listed jobs as stopped by a clean shutdown while Scryer ran
    /// part of them itself, in one write. Job updates leave the mark as it
    /// is.
    async fn mark_clean_stops(&self, ids: &[String]) -> AppResult<()>;
    /// The jobs that have not ended and carry a clean shutdown's mark, with
    /// every mark cleared. One read, and one write only when a job is
    /// marked.
    async fn take_clean_stops(&self) -> AppResult<HashSet<String>>;
    /// Delete placed, failed, refused and cancelled jobs that ended before
    /// `before`.
    async fn delete_ended_before(&self, before: DateTime<Utc>) -> AppResult<u64>;
    /// Keep the arguments a run Scryer drives started with, in one write,
    /// only while the job's stored run is theirs and has a record. `false`
    /// when it is not.
    async fn set_record_arguments(&self, id: &str, arguments: &RunArguments) -> AppResult<bool>;
    /// Keep what a worker reported running, in one write, only while the
    /// job's stored run is the report's and has a record. `false` when it is
    /// not: a later run has superseded this one.
    async fn set_record_report(&self, id: &str, report: &RunReport) -> AppResult<bool>;
    /// The job's transcode record, once a run has written one, with the
    /// arguments its run kept and what its worker reported, each only when
    /// it is for the record's run; a job that has ended reads as
    /// [`TranscodeRecord::ended`]. Read only by itself: job reads and lists
    /// leave it out.
    async fn record(&self, id: &str) -> AppResult<Option<TranscodeRecord>>;
}

/// The most jobs that may wait or run at once; also the most read back at
/// startup.
pub const MAX_OPEN_JOBS: usize = 100_000;
/// Free bytes Scryer's transcode scratch keeps beyond what a job writes
/// next. Below it, a job does not start, a worker's new upload waits and a
/// join does not start.
pub const SCRATCH_FREE_FLOOR: u64 = 4 << 30;
/// How often a join that waits for scratch space reads the free space again.
pub const SCRATCH_RECHECK: std::time::Duration = std::time::Duration::from_secs(60);
crate::reason_codes! {
    /// The step a running transcode job's activity shows.
    pub enum TranscodePhase {
        /// The step a running job's activity shows while a worker encodes it.
        Encoding => "TRANSCODE_ENCODING",
        /// The step a disc job's activity shows while its copied pieces are added
        /// to the film's file, one play item at a time.
        Appending => "TRANSCODE_APPENDING",
        /// The step a job's activity shows while its pieces are joined.
        Assembling => "TRANSCODE_ASSEMBLING",
        /// The step a job's activity shows while its joined file is verified and
        /// placed.
        Placing => "TRANSCODE_PLACING",
    }
}

pub fn not_found(id: &str) -> AppError {
    AppError::not_found_reason(refusal::JobReason::NotFound, format!("transcode job {id}"))
}

/// A job's reason facts as stored: a JSON object of fact key to value.
pub fn facts_to_stored(facts: &[RefusalFact]) -> Option<String> {
    if facts.is_empty() {
        return None;
    }
    let map: serde_json::Map<String, serde_json::Value> = facts
        .iter()
        .map(|fact| {
            let value = match &fact.value {
                crate::RefusalFactValue::Text(text) => serde_json::Value::from(text.clone()),
                crate::RefusalFactValue::List(values) => serde_json::Value::from(values.clone()),
            };
            (fact.key.to_string(), value)
        })
        .collect();
    scryer_codec::json::to_string(&map).ok()
}

/// Stored reason facts read back. A key this build does not know is left
/// out.
pub fn facts_from_stored(stored: Option<&str>) -> Vec<RefusalFact> {
    let Some(map) = stored.and_then(|json| {
        scryer_codec::json::from_str::<serde_json::Map<String, serde_json::Value>>(json).ok()
    }) else {
        return Vec::new();
    };
    map.into_iter()
        .filter_map(|(key, value)| {
            let key = refusal::ALL_FACTS
                .iter()
                .chain(crate::transcoding::ssh_hosts::refusal::ALL_FACTS)
                .find(|known| **known == key)?;
            match value {
                serde_json::Value::String(text) => Some(RefusalFact::new(key, text)),
                serde_json::Value::Array(values) => Some(RefusalFact::list(
                    key,
                    values
                        .into_iter()
                        .filter_map(|value| value.as_str().map(str::to_string))
                        .collect(),
                )),
                _ => None,
            }
        })
        .collect()
}

/// A JSON body the worker link carries, decoded for the link adapter, which
/// has no JSON codec of its own. `None` when it does not parse.
pub fn decode_link_json<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    scryer_codec::json::from_slice(bytes).ok()
}

/// A JSON body the worker link carries, encoded for the link adapter.
pub fn encode_link_json<T: Serialize>(value: &T) -> Option<Vec<u8>> {
    scryer_codec::json::to_vec(value).ok()
}

/// Whether `path` lies inside the transcode scratch folder `root`, judged on
/// the paths alone: no stat, no symlink resolution. Both must be absolute,
/// `path` must name something below `root` by whole components, and neither
/// may hold `.` or `..`. A transcode deletes only paths this accepts.
pub fn inside_transcode_scratch(root: &std::path::Path, path: &std::path::Path) -> bool {
    use std::path::Component;
    let plain = |p: &std::path::Path| {
        p.is_absolute()
            && p.components()
                .all(|part| !matches!(part, Component::ParentDir | Component::CurDir))
    };
    plain(root) && plain(path) && path != root && path.starts_with(root)
}

/// What joining a finished run's pieces needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssemblyRequest {
    pub job_id: String,
    /// The video segments in order; empty when the video was copied.
    pub video_segments: Vec<PathBuf>,
    /// The side streams in order: the kept part of each stopped run's,
    /// then the finished run's.
    pub side: Vec<AssemblySide>,
    /// How many tracks the side stream holds, numbered from 1 in the
    /// plan's order.
    pub side_tracks: u32,
    /// Where the joined file goes. It does not exist yet.
    pub output: PathBuf,
    /// The source whose header gives the chapters and attachments, when no
    /// side stream carries them.
    pub metadata: Option<AssemblyMetadata>,
    /// The display turn the joined video track carries: the plan's
    /// [`plan::PlannedVideo::turn`]. `None` leaves the segments' own pose.
    pub video_turn: Option<plan::PlannedTurn>,
    /// What the joined file's tracks are checked against.
    pub check: Option<AssemblyCheck>,
}

/// The check of a joined file, and the source it reads the head and tail
/// of when the first test cannot settle it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssemblyCheck {
    pub check: output_check::OutputCheck,
    /// The catalog path of the source; read, never written.
    pub source: PathBuf,
    /// The source's edges as its worker measured them, for a source only
    /// the worker has: [`Self::source`] is then not read.
    pub worker_edges: Option<output_check::SourceEdges>,
    /// The run whose served source bytes the copied tracks are checked
    /// against.
    pub run: u32,
    /// The joined file's copied tracks.
    pub copies: Vec<output_check::CopiedTrack>,
}

/// One side stream of a join, and what it gives of each track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssemblySide {
    pub path: PathBuf,
    /// Per side track, in the plan's order.
    pub tracks: Vec<AssemblySideTrack>,
}

/// What one side stream gives of one track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssemblySideTrack {
    /// The track starts at this place; `None` at the stream's start.
    pub start: Option<resume::TrackMark>,
    /// The stream gives the track's packets before this place.
    pub end: AssemblySideEnd,
}

/// Where a side stream's part of a track ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssemblySideEnd {
    /// At the stream's end.
    All,
    /// Before this place.
    Before(resume::TrackMark),
    /// The stream gives nothing of the track.
    Nothing,
}

impl AssemblySide {
    /// Every track of a side stream, whole.
    pub fn whole(path: PathBuf, tracks: u32) -> Self {
        Self {
            path,
            tracks: (0..tracks)
                .map(|_| AssemblySideTrack {
                    start: None,
                    end: AssemblySideEnd::All,
                })
                .collect(),
        }
    }
}

/// Where the joined file's chapters and attachments come from when no side
/// stream carries them: FFmpeg cannot write one with no track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssemblyMetadata {
    /// A Matroska source, which the join reads only the header of.
    File {
        /// The catalog path of the source; read, never written.
        source: PathBuf,
        /// The source has attachments the joined file must carry.
        attachments: bool,
    },
    /// The chapters of a disc's title whose file only its worker has. Such a
    /// file has no attachments.
    Chapters(Vec<disc::DiscChapter>),
}

/// The joined file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssembledFile {
    pub size: u64,
    /// BLAKE3, hex.
    pub blake3: String,
    /// The joined file's tracks in order, as the join wrote them or as the
    /// copied side stream holds them; `None` for a disc title, whose pieces
    /// the append checks at each seam.
    pub tracks: Option<Vec<output_check::OutputTrackTiming>>,
    /// The source's track edges, read when the first test of
    /// [`AssemblyRequest::check`] asked for them.
    pub source_edges: Option<output_check::SourceEdges>,
    /// The first copied track that does not hold the packets served of its
    /// source track.
    pub copy_mismatch: Option<output_check::TrackMismatch>,
}

/// Why a join failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssemblyFailure {
    /// The join's own reason code, when it gave one.
    pub code: Option<refusal::StoredJoinReason>,
    pub detail: String,
}

/// What adding a disc job's play-item piece to its title's file needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscAppendRequest {
    pub job_id: String,
    /// The title, its play items and its tracks.
    pub disc: disc::DiscRemux,
    /// The play item the piece is of.
    pub item: usize,
    /// The piece; `None` when no piece of the item is held, which is
    /// right only when the title's file already holds the item.
    pub piece: Option<PathBuf>,
    /// A DVD title's pieces, one per play item in order, appended together
    /// once every item is copied; empty for a Blu-ray title, which adds
    /// [`Self::piece`] alone.
    pub title_pieces: Vec<PathBuf>,
    /// The title's file in Scryer's scratch; created when missing.
    pub output: PathBuf,
    /// The file's progress record beside it; created when missing.
    pub record: PathBuf,
}

/// What an append left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscAppended {
    /// The file holds the items before `next`, and `next` is copied next.
    Appended { next: usize },
    /// The file holds every item and is finished.
    Finished(AssembledFile),
}

/// What kind of failure an append met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscAppendFault {
    /// Two items do not meet at their seam, or an item's length is not its
    /// play item's.
    SeamCheck,
    /// The piece's tracks are not the title's.
    Tracks,
    /// The piece's Dolby Vision layers could not be merged into one track.
    DolbyVision,
    Other,
}

/// Why adding a piece failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscAppendFailure {
    pub fault: DiscAppendFault,
    /// The join's own reason code, when it gave one.
    pub code: Option<refusal::StoredJoinReason>,
    /// The output track, from 1, the failure is about, when it is about
    /// one.
    pub track: Option<u32>,
    pub detail: String,
}

/// How far a join or an append has come, shared by the task that does it and
/// the one that shows it. It holds counts only, the latest ones: counting
/// never waits, and a count nobody looked at is lost to the next.
///
/// The work is reading the pieces and then, when the file is finished by it,
/// reading that file back for its digest. Both move [`Self::done`], which is
/// told against the pieces' bytes: with a read back as large as the pieces,
/// half of them are done when the last piece is in.
#[derive(Clone, Debug)]
pub struct JoinProgress(Arc<JoinCounts>);

#[derive(Debug)]
struct JoinCounts {
    pieces: u64,
    read_back: u64,
    joined: AtomicU64,
    checked: AtomicU64,
    finished: AtomicBool,
}

impl JoinProgress {
    /// Of work that reads `pieces` bytes and then reads back about
    /// `read_back` bytes, none when it does not finish the file.
    pub fn new(pieces: u64, read_back: u64) -> Self {
        Self(Arc::new(JoinCounts {
            pieces,
            read_back,
            joined: AtomicU64::new(0),
            checked: AtomicU64::new(0),
            finished: AtomicBool::new(false),
        }))
    }

    /// `bytes` more of the pieces were read, each byte counted once however
    /// often it is read.
    pub fn joined(&self, bytes: u64) {
        self.0.joined.fetch_add(bytes, Ordering::Relaxed);
    }

    /// `bytes` more of the finished file were read back.
    pub fn checked(&self, bytes: u64) {
        self.0.checked.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Everything is done, whatever part of the pieces it had no use for.
    pub fn finish(&self) {
        self.0.finished.store(true, Ordering::Relaxed);
    }

    /// The bytes [`Self::done`] is told against.
    pub fn total(&self) -> u64 {
        match self.0.pieces {
            0 => self.0.read_back,
            pieces => pieces,
        }
    }

    /// How much of [`Self::total`] is done. It never goes back, and is the
    /// total only once the work is finished.
    pub fn done(&self) -> u64 {
        let total = self.total();
        if self.0.finished.load(Ordering::Relaxed) {
            return total;
        }
        // The read back starts when the pieces are in, read to their ends or
        // not.
        let checked = self.0.checked.load(Ordering::Relaxed);
        let joined = match checked {
            0 => self.0.joined.load(Ordering::Relaxed).min(self.0.pieces),
            _ => self.0.pieces,
        };
        let work = u128::from(self.0.pieces) + u128::from(self.0.read_back);
        let done = u128::from(joined) + u128::from(checked.min(self.0.read_back));
        let done = (u128::from(total) * done).checked_div(work).unwrap_or(0);
        u64::try_from(done)
            .unwrap_or(u64::MAX)
            .min(total.saturating_sub(1))
    }
}

/// Joins a finished run's pieces into one Matroska file in Scryer's scratch.
#[async_trait]
pub trait TranscodeAssembler: Send + Sync {
    /// Whether this build can join pieces. A job whose pieces are all in
    /// waits in [`TranscodeJobState::Assembling`] while it cannot.
    fn available(&self) -> bool;
    /// Join the pieces, counting in `progress` as it goes.
    async fn assemble(
        &self,
        request: AssemblyRequest,
        progress: JoinProgress,
    ) -> Result<AssembledFile, AssemblyFailure>;

    /// Where each track of a stopped run's side stream ends. `starts` is,
    /// per side track, where the run started it.
    async fn cut_side_ends(
        &self,
        _path: PathBuf,
        _starts: Vec<Option<resume::TrackMark>>,
    ) -> Result<resume::CutSideEnds, resume::PieceReadFailure> {
        Err(resume::PieceReadFailure {
            code: None,
            detail: "this build cannot read transcode pieces".to_string(),
        })
    }

    /// The first and latest frame time of a held video segment.
    async fn segment_times(
        &self,
        _path: PathBuf,
    ) -> Result<resume::SegmentTimes, resume::PieceReadFailure> {
        Err(resume::PieceReadFailure {
            code: None,
            detail: "this build cannot read transcode pieces".to_string(),
        })
    }

    /// The grid of audio stream `stream` of the Matroska source at
    /// `source`, read from the stream's first packets.
    async fn audio_grid(
        &self,
        _source: PathBuf,
        _stream: u32,
    ) -> Result<resume::OpusGrid, resume::PieceReadFailure> {
        Err(resume::PieceReadFailure {
            code: None,
            detail: "this build cannot read a source's audio packets".to_string(),
        })
    }

    /// The key phase the decoder of audio stream `stream` of the Matroska
    /// source at `source` starts on, for a run that seeks as `ask` says:
    /// the `key_offset` of a grid with `ask.grid`'s spacing and frame size,
    /// read from the source's packets near the seek.
    async fn audio_phase(
        &self,
        _source: PathBuf,
        _stream: u32,
        _ask: resume::PhaseAsk,
    ) -> Result<i64, resume::PhaseMiss> {
        Err(resume::PhaseMiss::StartOver(resume::PieceReadFailure {
            code: None,
            detail: "this build cannot read a source's audio packets".to_string(),
        }))
    }

    /// Add a disc job's play-item piece to its title's file, and finish the
    /// file once it holds every item, counting in `progress` as it goes.
    /// Never writes the piece or the disc.
    async fn append_disc(
        &self,
        _request: DiscAppendRequest,
        _progress: JoinProgress,
    ) -> Result<DiscAppended, DiscAppendFailure> {
        Err(DiscAppendFailure {
            fault: DiscAppendFault::Other,
            code: None,
            track: None,
            detail: "this build cannot add a disc's pieces to its title".to_string(),
        })
    }
}

/// No join in this build.
pub struct UnavailableTranscodeAssembler;

#[async_trait]
impl TranscodeAssembler for UnavailableTranscodeAssembler {
    fn available(&self) -> bool {
        false
    }

    async fn assemble(
        &self,
        _request: AssemblyRequest,
        _progress: JoinProgress,
    ) -> Result<AssembledFile, AssemblyFailure> {
        Err(AssemblyFailure {
            code: None,
            detail: "this build cannot join transcode pieces".to_string(),
        })
    }
}

/// Jobs held in memory, for tests and for builds without a database.
#[derive(Default)]
pub struct InMemoryTranscodeJobRepository {
    jobs: Mutex<HashMap<String, TranscodeJob>>,
    records: Mutex<HashMap<String, KeptRecord>>,
    /// The jobs a clean shutdown marked.
    clean_stops: Mutex<HashSet<String>>,
}

/// A record held in memory with what its run kept beside it.
#[derive(Clone)]
struct KeptRecord {
    record: TranscodeRecord,
    arguments: Option<RunArguments>,
    report: Option<RunReport>,
}

#[async_trait]
impl TranscodeJobRepository for InMemoryTranscodeJobRepository {
    async fn insert_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool> {
        let mut jobs = self.jobs.lock().await;
        if jobs
            .values()
            .any(|held| held.subject == job.subject && held.state.is_open())
        {
            return Ok(false);
        }
        jobs.insert(job.id.clone(), job.clone());
        Ok(true)
    }

    async fn insert_disc_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool> {
        disc_subject(job)?;
        self.insert_if_none_open(job).await
    }

    async fn update(
        &self,
        job: &TranscodeJob,
        run_record: Option<&TranscodeRecord>,
    ) -> AppResult<()> {
        if let Some(record) = run_record {
            run_record_matches(job, record)?;
        }
        let mut jobs = self.jobs.lock().await;
        let held = jobs.get_mut(&job.id).ok_or_else(|| not_found(&job.id))?;
        if let Some(record) = run_record {
            self.records.lock().await.insert(
                job.id.clone(),
                KeptRecord {
                    record: record.clone(),
                    arguments: None,
                    report: None,
                },
            );
        }
        *held = TranscodeJob {
            id: held.id.clone(),
            subject: held.subject.clone(),
            queued_at: held.queued_at,
            original: held.original,
            started_by: held.started_by,
            started_by_ref_id: held.started_by_ref_id.clone(),
            ..job.clone()
        };
        Ok(())
    }

    async fn update_ledger(&self, job: &TranscodeJob) -> AppResult<()> {
        let mut jobs = self.jobs.lock().await;
        let held = jobs.get_mut(&job.id).ok_or_else(|| not_found(&job.id))?;
        held.ledger = job.ledger.clone();
        held.confirmed_segments = job.confirmed_segments;
        held.updated_at = job.updated_at;
        Ok(())
    }

    async fn set_job_run_ids(&self, runs: &[(String, String)]) -> AppResult<()> {
        let mut jobs = self.jobs.lock().await;
        for (job_id, run_id) in runs {
            if let Some(job) = jobs.get_mut(job_id) {
                job.job_run_id = Some(run_id.clone());
            }
        }
        Ok(())
    }

    async fn get(&self, id: &str) -> AppResult<Option<TranscodeJob>> {
        Ok(self.jobs.lock().await.get(id).cloned())
    }

    async fn subjects(&self, ids: &[String]) -> AppResult<Vec<TranscodeJobSubjectIds>> {
        let jobs = self.jobs.lock().await;
        Ok(ids
            .iter()
            .filter_map(|id| jobs.get(id))
            .map(|job| TranscodeJobSubjectIds {
                job_id: job.id.clone(),
                title_id: job.title_id.clone(),
                episode_id: job.episode_id.clone(),
            })
            .collect())
    }

    async fn list_open(&self, limit: usize) -> AppResult<Vec<TranscodeJob>> {
        let mut open: Vec<TranscodeJob> = self
            .jobs
            .lock()
            .await
            .values()
            .filter(|job| job.state.is_open())
            .cloned()
            .collect();
        open.sort_by(|a, b| a.queued_at.cmp(&b.queued_at).then_with(|| a.id.cmp(&b.id)));
        open.truncate(limit);
        Ok(open)
    }

    async fn list_waiting(
        &self,
        queued_by: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<WaitingTranscodeJob>> {
        let mut waiting: Vec<WaitingTranscodeJob> = self
            .jobs
            .lock()
            .await
            .values()
            .filter(|job| {
                job.job_run_id.is_none()
                    && matches!(
                        job.state,
                        TranscodeJobState::Queued | TranscodeJobState::Paused
                    )
                    && queued_by.is_none_or(|user| job.queued_by.as_deref() == Some(user))
            })
            .map(WaitingTranscodeJob::of)
            .collect();
        waiting.sort_by(|a, b| a.queued_at.cmp(&b.queued_at).then_with(|| a.id.cmp(&b.id)));
        Ok(waiting.into_iter().skip(offset).take(limit).collect())
    }

    async fn count_waiting(&self, queued_by: Option<&str>) -> AppResult<u64> {
        Ok(self.list_waiting(queued_by, usize::MAX, 0).await?.len() as u64)
    }

    async fn open_job_run_ids(&self) -> AppResult<Vec<String>> {
        Ok(self
            .jobs
            .lock()
            .await
            .values()
            .filter(|job| job.state.is_open())
            .filter_map(|job| job.job_run_id.clone())
            .collect())
    }

    async fn mark_clean_stops(&self, ids: &[String]) -> AppResult<()> {
        let jobs = self.jobs.lock().await;
        self.clean_stops.lock().await.extend(
            ids.iter()
                .filter(|id| jobs.contains_key(id.as_str()))
                .cloned(),
        );
        Ok(())
    }

    async fn take_clean_stops(&self) -> AppResult<HashSet<String>> {
        let jobs = self.jobs.lock().await;
        let marked = std::mem::take(&mut *self.clean_stops.lock().await);
        Ok(marked
            .into_iter()
            .filter(|id| jobs.get(id).is_some_and(|job| job.state.is_open()))
            .collect())
    }

    async fn open_choices_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<TranscodeOpenChoice>> {
        let wanted: std::collections::HashSet<&str> =
            media_file_ids.iter().map(String::as_str).collect();
        Ok(self
            .jobs
            .lock()
            .await
            .values()
            .filter(|job| job.state.is_open())
            .filter_map(|job| {
                let media_file_id = job.subject.media_file_id()?;
                wanted.contains(media_file_id).then(|| TranscodeOpenChoice {
                    media_file_id: media_file_id.to_string(),
                    profile_id: job.profile_id.clone(),
                    original: job.original,
                })
            })
            .collect())
    }

    async fn list(
        &self,
        filter: &TranscodeJobFilter,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<TranscodeJob>> {
        let mut jobs: Vec<TranscodeJob> = self
            .jobs
            .lock()
            .await
            .values()
            .filter(|job| filter.states.is_empty() || filter.states.contains(&job.state))
            .filter(|job| {
                filter
                    .media_file_id
                    .as_ref()
                    .is_none_or(|id| job.subject.media_file_id() == Some(id.as_str()))
            })
            .cloned()
            .collect();
        jobs.sort_by(|a, b| b.queued_at.cmp(&a.queued_at).then_with(|| b.id.cmp(&a.id)));
        Ok(jobs.into_iter().skip(offset).take(limit).collect())
    }

    async fn delete_ended_before(&self, before: DateTime<Utc>) -> AppResult<u64> {
        let mut jobs = self.jobs.lock().await;
        let held = jobs.len();
        jobs.retain(|_, job| {
            !(matches!(
                job.state,
                TranscodeJobState::Placed
                    | TranscodeJobState::Failed
                    | TranscodeJobState::Refused
                    | TranscodeJobState::Cancelled
            ) && job.finished_at.is_some_and(|at| at < before))
        });
        self.records
            .lock()
            .await
            .retain(|id, _| jobs.contains_key(id));
        Ok((held - jobs.len()) as u64)
    }

    async fn set_record_arguments(&self, id: &str, arguments: &RunArguments) -> AppResult<bool> {
        let jobs = self.jobs.lock().await;
        if !jobs.get(id).is_some_and(|job| job.run == arguments.run) {
            return Ok(false);
        }
        match self.records.lock().await.get_mut(id) {
            Some(kept) => {
                kept.arguments = Some(arguments.clone());
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn set_record_report(&self, id: &str, report: &RunReport) -> AppResult<bool> {
        let jobs = self.jobs.lock().await;
        if !jobs.get(id).is_some_and(|job| job.run == report.run) {
            return Ok(false);
        }
        match self.records.lock().await.get_mut(id) {
            Some(kept) => {
                kept.report = Some(report.clone());
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn record(&self, id: &str) -> AppResult<Option<TranscodeRecord>> {
        let jobs = self.jobs.lock().await;
        let ended = jobs.get(id).is_some_and(|job| !job.state.is_open());
        Ok(self
            .records
            .lock()
            .await
            .get(id)
            .cloned()
            .map(|kept| kept.record.merged(kept.arguments, kept.report, ended)))
    }
}

/// The import a disc job is for; a job of any other subject is refused.
/// A byte range of one file: a piece of a source read as the concatenation
/// of its extents.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceExtent {
    pub path: PathBuf,
    /// Where the extent starts in its file.
    pub offset: u64,
    /// How many bytes of the file, from `offset`, the extent holds.
    pub length: u64,
}

/// What a pass reads: a whole file, or extents of files read in order as
/// one source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranscodeSource {
    File {
        path: PathBuf,
        size: u64,
    },
    Extents(Vec<SourceExtent>),
    /// Extents of files the pass's own worker holds; Scryer has no byte of
    /// them and serves none.
    Kept(KeptDiscSource),
}

/// Extents of the copy of a disc its worker holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptDiscSource {
    /// The copy, with the files the extents are of.
    pub copy: scryer_domain::OpticalHeldCopy,
    pub extents: Vec<KeptDiscExtent>,
    /// The title the worker makes of the extents, which are then those of
    /// every play item in order; `None` when a pass reads them as they are.
    pub title: Option<Box<disc::DiscRemux>>,
}

/// `length` bytes from `offset` of one file of a [`KeptDiscSource`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptDiscExtent {
    /// The file's place in the copy's `files`.
    pub file: usize,
    pub offset: u64,
    pub length: u64,
}

impl TranscodeSource {
    /// The source's length: the file's size, or the sum of the extents'
    /// lengths (saturating; a list that overflows is refused where it is
    /// served).
    pub fn size(&self) -> u64 {
        match self {
            Self::File { size, .. } => *size,
            Self::Extents(extents) => extents
                .iter()
                .fold(0u64, |sum, extent| sum.saturating_add(extent.length)),
            Self::Kept(source) => source
                .extents
                .iter()
                .fold(0u64, |sum, extent| sum.saturating_add(extent.length)),
        }
    }

    /// The source as extents of Scryer's own files: a file is the one extent
    /// that covers it. `None` for a source its worker holds.
    pub fn extents(&self) -> Option<std::borrow::Cow<'_, [SourceExtent]>> {
        match self {
            Self::File { path, size } => Some(std::borrow::Cow::Owned(vec![SourceExtent {
                path: path.clone(),
                offset: 0,
                length: *size,
            }])),
            Self::Extents(extents) => Some(std::borrow::Cow::Borrowed(extents)),
            Self::Kept(_) => None,
        }
    }
}

pub fn disc_subject(job: &TranscodeJob) -> AppResult<&str> {
    job.subject.import_id().ok_or_else(|| {
        AppError::Repository(format!(
            "transcode job {} is not a disc import's job",
            job.id
        ))
    })
}

/// Refuse a run record written with a job on another run.
pub fn run_record_matches(job: &TranscodeJob, record: &TranscodeRecord) -> AppResult<()> {
    if record.run == job.run {
        Ok(())
    } else {
        Err(AppError::Repository(format!(
            "transcode job {} is on run {} but its record is for run {}",
            job.id, job.run, record.run
        )))
    }
}
