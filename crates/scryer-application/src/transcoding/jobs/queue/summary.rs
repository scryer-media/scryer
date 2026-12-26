//! What the transcode queue holds now, in numbers and in its running jobs,
//! for a view that shows it at a glance.
//!
//! Everything but the failures comes from the queue's memory: no read here
//! loads a list to count it. Reads of discs share the queue but are shown
//! with the imports they belong to, so they are left out.

use std::cmp::Reverse;
use std::collections::HashMap;

use scryer_domain::User;

use super::super::refusal::TranscodeReason;
use super::super::{TranscodeJobStage, TranscodeJobState, TranscodeSubject, refusal};
use super::QueueState;
use crate::transcoding::availability::refusal::AvailabilityReason;
use crate::{AppResult, AppUseCase, JobKey, JobRunProgress};

/// The running jobs listed when no number is asked for.
const DEFAULT_RUNNING_LIMIT: usize = 5;
/// The most running jobs one read lists.
const MAX_RUNNING_LIMIT: usize = 25;

/// How many open jobs are in each state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscodeJobCounts {
    /// Being encoded, copied, joined or placed.
    pub running: u64,
    pub queued: u64,
    pub paused: u64,
    /// What the queued jobs wait for, most jobs first. A job the dispatcher
    /// has not looked at yet is in no entry.
    pub waiting: Vec<TranscodeWaitingCount>,
}

/// What a queued job waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TranscodeWaitingFor {
    /// An allowed weekly window, of Scryer or of the workers that could run it.
    Schedule,
    /// The pause switch to be turned off.
    PauseSwitch,
    /// A worker that is connected and takes jobs.
    Worker,
    /// A worker that could run it to be free.
    FreeWorker,
    /// A worker that can run the profile's encoder.
    CapableWorker,
    /// A worker whose encoder lists 10-bit output.
    TenBitEncoder,
    /// A worker whose encoder lists Dolby Vision coding.
    DolbyVisionEncoder,
    /// A worker new enough to read what the job asks of it.
    NewerWorker,
    /// A worker whose ffmpeg has the fixes the job needs.
    FfmpegFix,
    /// The jobs ahead of it in the queue.
    EarlierJobs,
    /// Its own worker to connect again.
    WorkerReturn,
    /// Free space in the transcode scratch folder.
    ScratchSpace,
    /// Its next run, after the last one lost its host or connection.
    LostRunRetry,
    /// Its disc to be put back in the drive.
    Disc,
    /// The next attempt of a disc read that failed.
    DiscReadRetry,
    /// The worker that holds its disc to connect and offer the copy.
    DiscCopyWorker,
    /// Room in the scratch folder of the worker that holds its disc.
    WorkerScratch,
    /// Free space in the library folder its file goes to.
    PlacementSpace,
    /// The next try at placing its file in the library.
    PlacementRetry,
    /// Its source file to be readable again.
    Source,
    /// Its source file to be read again and the job planned from it.
    Planning,
    /// Transcoding to be allowed: the host turned it off.
    TranscodingDisabled,
    /// A reason this list does not name, or one its next look at the queue
    /// replaces.
    Unknown,
}

impl TranscodeWaitingFor {
    /// What a waiting job's code names; [`Self::Unknown`] for a code this
    /// build does not know.
    pub fn from_code(code: &str) -> Self {
        TranscodeReason::parse(code).map_or(Self::Unknown, Self::of)
    }

    /// What a waiting job's reason names.
    pub fn of(reason: TranscodeReason) -> Self {
        match reason {
            TranscodeReason::Job(reason) => Self::of_job(reason),
            TranscodeReason::Availability(AvailabilityReason::DisabledByEnvironment) => {
                Self::TranscodingDisabled
            }
            // Why the last run ended or was refused; the next look at the
            // queue replaces it.
            TranscodeReason::SshHost(_)
            | TranscodeReason::SshWorker(_)
            | TranscodeReason::Optical(_)
            | TranscodeReason::Worker(_)
            | TranscodeReason::Profile(_)
            | TranscodeReason::Facet(_) => Self::Unknown,
        }
    }

    fn of_job(reason: refusal::JobReason) -> Self {
        use refusal::JobReason;
        match reason {
            JobReason::WaitingForSchedule => Self::Schedule,
            JobReason::WaitingForPauseSwitch => Self::PauseSwitch,
            JobReason::WaitingForWorker => Self::Worker,
            JobReason::WaitingForFreeWorker => Self::FreeWorker,
            JobReason::WaitingForCapableWorker => Self::CapableWorker,
            JobReason::WaitingForTenBitEncoder => Self::TenBitEncoder,
            JobReason::WaitingForDolbyVisionEncoder => Self::DolbyVisionEncoder,
            JobReason::WaitingForNewerWorker => Self::NewerWorker,
            JobReason::WaitingForFfmpegFix => Self::FfmpegFix,
            JobReason::WaitingInQueue => Self::EarlierJobs,
            JobReason::WaitingForWorkerReturn => Self::WorkerReturn,
            JobReason::WaitingForScratchSpace => Self::ScratchSpace,
            JobReason::WaitingAfterLostRun => Self::LostRunRetry,
            JobReason::PlacementWaitingForSpace => Self::PlacementSpace,
            JobReason::PlacementWaiting => Self::PlacementRetry,
            JobReason::WaitingForSource => Self::Source,
            JobReason::WaitingToPlan => Self::Planning,
            JobReason::WaitingForDisc => Self::Disc,
            JobReason::WaitingToReadAgain => Self::DiscReadRetry,
            JobReason::WaitingForDiscCopyWorker => Self::DiscCopyWorker,
            JobReason::WaitingForWorkerScratch => Self::WorkerScratch,
            // Reasons a job ends, is paused or is refused with, which no
            // waiting job keeps past its next look at the queue.
            JobReason::NotFound
            | JobReason::MediaFileNotFound
            | JobReason::ProfileNotFound
            | JobReason::AlreadyQueued
            | JobReason::QueueFull
            | JobReason::SourceNotAnalyzed
            | JobReason::SourceFormatUnsupported
            | JobReason::NothingToChange
            | JobReason::AttachmentsWithoutSideTrack
            | JobReason::AttachmentsLost
            | JobReason::SubtitleUnsupported
            | JobReason::SettingUnsupported
            | JobReason::StateConflict
            | JobReason::PassFailed
            | JobReason::PassRefused
            | JobReason::WorkerRefused
            | JobReason::SourceSizeOutOfRange
            | JobReason::SourceUnreadable
            | JobReason::SourceAnalysisFailed
            | JobReason::AssemblyUnavailable
            | JobReason::AssemblyFailed
            | JobReason::OutputTrackMismatch
            | JobReason::PausedByOperator
            | JobReason::PausedBySchedule
            | JobReason::PausedByPauseSwitch
            | JobReason::SourceChanged
            | JobReason::SourceMoved
            | JobReason::ScratchPathOutside
            | JobReason::RunsKeptBeingLost
            | JobReason::WorkerAwayTooLong
            | JobReason::NotWorthEncoding
            | JobReason::OutputRejected
            | JobReason::PlacementFailed
            | JobReason::DestinationTaken
            | JobReason::OriginalNotChosen
            | JobReason::EpisodeUnlinked
            | JobReason::DiedWithScryer
            | JobReason::RunPanicked
            | JobReason::FfmpegCrashed
            | JobReason::DiscSeamCheckFailed
            | JobReason::DiscTrackMismatch
            | JobReason::DiscSourceChanged
            | JobReason::DiscAppendFailed
            | JobReason::DiscDolbyVisionNotCarried
            | JobReason::DiscVideoNotCarried
            | JobReason::DiscAudioNotCarried
            | JobReason::DolbyVisionSourceUnsupported
            | JobReason::DolbyVisionSettingUnsupported
            | JobReason::DolbyVisionLost
            | JobReason::TonemapDolbyVisionIpt
            | JobReason::TonemapSourceUnknown
            | JobReason::RetryUnsupportedSubject
            | JobReason::ResumeSettingsChanged
            | JobReason::SourceInterlaced
            | JobReason::SourceScanUnknown
            | JobReason::DolbyVisionNeedsMasteringDisplay
            | JobReason::InputSeekFailed
            | JobReason::InputSeekLandedLate
            | JobReason::ResumeOpusNoGrid
            | JobReason::ResumeOpusNoCues
            | JobReason::ResumeOpusPhaseBreak
            | JobReason::ExpertEncoderUnknown
            | JobReason::ExpertDurationUnknown
            | JobReason::ExpertOutputFormat
            | JobReason::DiscTitleChanged
            | JobReason::DiscCopyGone
            | JobReason::DiscCopyDamaged => Self::Unknown,
        }
    }
}

/// How many queued jobs wait for the same thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscodeWaitingCount {
    pub waiting_for: TranscodeWaitingFor,
    pub jobs: u64,
}

/// A job a worker or Scryer works on now.
#[derive(Clone, Debug, PartialEq)]
pub struct RunningTranscodeJob {
    pub id: String,
    pub job_run_id: Option<String>,
    pub title_id: String,
    pub episode_id: Option<String>,
    pub stage: TranscodeJobStage,
    /// What its run last reported; `None` before the run has a report.
    pub progress: Option<JobRunProgress>,
}

fn is_running(state: TranscodeJobState) -> bool {
    match state {
        TranscodeJobState::Running | TranscodeJobState::Assembling => true,
        TranscodeJobState::Queued
        | TranscodeJobState::Paused
        | TranscodeJobState::Placed
        | TranscodeJobState::Failed
        | TranscodeJobState::Refused
        | TranscodeJobState::Cancelled => false,
    }
}

fn reads_disc(subject: &TranscodeSubject) -> bool {
    match subject {
        TranscodeSubject::OpticalDisc { .. } => true,
        TranscodeSubject::MediaFile { .. } | TranscodeSubject::DiscImport { .. } => false,
    }
}

impl QueueState {
    fn counts(&self, waiting_for: &HashMap<String, TranscodeReason>) -> TranscodeJobCounts {
        let mut counts = TranscodeJobCounts::default();
        let mut waiting: HashMap<TranscodeWaitingFor, u64> = HashMap::new();
        for (id, job) in &self.jobs {
            if reads_disc(&job.subject) {
                continue;
            }
            match job.state {
                TranscodeJobState::Running | TranscodeJobState::Assembling => counts.running += 1,
                TranscodeJobState::Paused => counts.paused += 1,
                TranscodeJobState::Queued => {
                    counts.queued += 1;
                    // A job that has started before waits in its run's slot.
                    let waits = match self.runs.get(id) {
                        Some(run) => run
                            .record()
                            .activity
                            .queue
                            .as_ref()
                            .map(|slot| TranscodeWaitingFor::from_code(&slot.waiting_for)),
                        None => waiting_for.get(id).copied().map(TranscodeWaitingFor::of),
                    };
                    let Some(waits) = waits else { continue };
                    *waiting.entry(waits).or_default() += 1;
                }
                TranscodeJobState::Placed
                | TranscodeJobState::Failed
                | TranscodeJobState::Refused
                | TranscodeJobState::Cancelled => {}
            }
        }
        counts.waiting = waiting
            .into_iter()
            .map(|(waiting_for, jobs)| TranscodeWaitingCount { waiting_for, jobs })
            .collect();
        counts
            .waiting
            .sort_by_key(|entry| (Reverse(entry.jobs), entry.waiting_for));
        counts
    }

    fn running(&self, limit: usize) -> Vec<RunningTranscodeJob> {
        let mut jobs: Vec<_> = self
            .active
            .iter()
            .filter_map(|id| self.jobs.get(id))
            .filter(|job| is_running(job.state) && !reads_disc(&job.subject))
            .collect();
        jobs.sort_by(|left, right| (left.started_at, &left.id).cmp(&(right.started_at, &right.id)));
        jobs.into_iter()
            .take(limit)
            .filter_map(|job| {
                Some(RunningTranscodeJob {
                    id: job.id.clone(),
                    job_run_id: job.job_run_id.clone(),
                    title_id: job.title_id.clone(),
                    episode_id: job.episode_id.clone(),
                    stage: TranscodeJobStage::of(job)?,
                    progress: self
                        .runs
                        .get(&job.id)
                        .map(|run| run.record().activity.progress.clone()),
                })
            })
            .collect()
    }
}

impl AppUseCase {
    /// How many open transcode jobs are in each state, and what the queued
    /// ones wait for. For a system settings manager.
    pub async fn transcode_job_counts(&self, actor: &User) -> AppResult<TranscodeJobCounts> {
        self.require_transcode_job_admin(actor).await?;
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        let waiting_for = queue.waiting_for();
        Ok(state.counts(&waiting_for))
    }

    /// The transcode jobs that run now, longest running first. For a system
    /// settings manager.
    pub async fn running_transcode_jobs(
        &self,
        actor: &User,
        limit: Option<usize>,
    ) -> AppResult<Vec<RunningTranscodeJob>> {
        self.require_transcode_job_admin(actor).await?;
        let limit = limit
            .unwrap_or(DEFAULT_RUNNING_LIMIT)
            .clamp(1, MAX_RUNNING_LIMIT);
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        Ok(state.running(limit))
    }

    /// How many failed transcode runs nobody dismissed: those Activity
    /// lists, failed disc reads included. For a system settings manager.
    pub async fn count_failed_transcode_runs(&self, actor: &User) -> AppResult<u64> {
        self.require_transcode_job_admin(actor).await?;
        self.services
            .events
            .job_runs
            .count_undismissed_failed_job_runs(&[JobKey::Transcode], None)
            .await
    }
}
