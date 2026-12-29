//! A disc title that the worker holding its disc makes and encodes in its
//! own scratch. The worker first makes the title's file and says what it
//! measured of it; the job is then planned from that as any source is, and
//! its encode runs on that worker. Scryer receives the encoded pieces.
//!
//! A worker that holds a disc but cannot encode its titles with their profile
//! copies them instead: Scryer receives each title, and any worker encodes it
//! from there.

use std::time::Duration as StdDuration;

use chrono::{DateTime, Utc};
use scryer_transcode_link::kept_title::TitleFacts;
use scryer_transcode_link::kept_title::TitleUse;
use serde::Deserialize as _;
use tracing::{debug, info, warn};

use super::super::disc::{DiscRemux, DiscStage};
use super::super::plan::{self, EncoderDepths, PlannedEncoder, TranscodePass};
use super::super::worker_title::{PassTitle, WorkerTitle};
use super::super::{TranscodeJob, TranscodeJobState, TranscodePhase, refusal};
use super::{
    QueueState, TranscodeRunAnswer, bounded_detail, drops_dolby_vision, encoded_progress,
    known_validation_reason,
};
use crate::transcoding::workers::{TranscodeWorkerView, WorkerCheckIn};
use crate::{AppError, AppResult, AppUseCase, JobProgressUnit, JobRunProgress, JobRunStatus};

/// How long a title waits after its worker said it has no room for the
/// title's file: only the worker can tell when it has.
pub(super) const ROOM_RETRY: StdDuration = StdDuration::from_secs(5 * 60);

/// Whether the job's next pass makes its title's file on its worker.
pub(super) fn builds_title(job: &TranscodeJob) -> bool {
    job.disc
        .as_ref()
        .is_some_and(|disc| disc.stage == DiscStage::Title)
}

/// The job's title, when its worker made the file the job encodes.
pub(super) fn encoded_title(job: &TranscodeJob) -> Option<&DiscRemux> {
    job.disc
        .as_ref()
        .filter(|disc| disc.stage == DiscStage::Encode && disc.is_worker_title())
}

/// The pass of a job that is not copying a play item: the one that makes
/// its title's file, or the encode `resolve` gives, of that file when only
/// the worker has it.
pub(super) fn title_pass(
    job: &TranscodeJob,
    resolve: impl FnOnce() -> TranscodePass,
) -> TranscodePass {
    if builds_title(job) {
        return plan::title_build_pass(&job.plan);
    }
    let mut pass = resolve();
    pass.title = encoded_title(job)
        .and_then(|disc| disc.worker_title.as_ref())
        .map(|title| {
            PassTitle::Use(TitleUse {
                file: title.file,
                phases: Vec::new(),
            })
        });
    pass
}

/// The encoder a worker takes for the job's next pass, `Some(None)` for a
/// pass that uses none, or `None` when it cannot run it. Whatever a worker
/// encodes with, it reads its own copy of a disc: no other can.
pub(super) fn job_encoder(
    job: &TranscodeJob,
    check_in: &WorkerCheckIn,
    depths: Option<&EncoderDepths>,
) -> Option<Option<PlannedEncoder>> {
    let reads_own_disc = job
        .disc
        .as_ref()
        .is_some_and(|disc| disc.worker_copy.is_some() && disc.stage != DiscStage::Encode);
    if reads_own_disc {
        return Some(None);
    }
    plan::choose_encoder(&job.plan, check_in, depths)
}

/// The progress of a pass that makes a title's file.
pub(super) fn build_progress(done: u64, total: u64) -> JobRunProgress {
    super::byte_progress(TranscodePhase::Appending, done, total)
}

/// What a run of the job shows as it starts: a title's encode goes on from
/// the items earlier runs copied.
pub(super) fn started_progress(job: &TranscodeJob) -> JobRunProgress {
    if let Some(disc) = job.disc.as_ref().filter(|_| builds_title(job)) {
        return build_progress(0, disc.total_bytes());
    }
    let started = encoded_progress(super::done_before_run_us(job), job.plan.duration_us);
    JobRunProgress {
        done: Some(started.done),
        total: started.total,
        unit: Some(JobProgressUnit::Seconds),
        phase: Some(TranscodePhase::Encoding.code().to_string()),
        ..JobRunProgress::default()
    }
}

/// What a worker does with the titles of a disc it holds, whose profile
/// encodes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeldTitleWork {
    /// It makes each title's file and encodes it.
    Encodes,
    /// It cannot encode them, but copies each title for Scryer, from which
    /// another worker encodes it.
    Copies,
    /// It can do neither.
    Neither,
}

/// Whether a title made by its worker can start there now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TitleStart {
    Ready,
    /// The worker cannot make the title, or not one Scryer can read what it
    /// says of, or cannot encode it: the worker copies the title to Scryer's
    /// scratch instead, for any worker to encode.
    CopyToScryer,
    /// It waits, looked at again at `until`, or at the next recheck.
    Waits {
        reason: refusal::JobReason,
        until: Option<DateTime<Utc>>,
    },
}

/// The bytes a worker's scratch can have free for a title of `disc`, whose
/// copy stays: what is free and what it keeps of other reads. `None` when
/// the worker did not say.
fn room_beside(view: &TranscodeWorkerView, disc: &DiscRemux) -> Option<u64> {
    let free = view.worker.check_in.as_ref()?.scratch_free_bytes?;
    let copy = disc.worker_copy.as_ref()?.files.iter();
    let own = copy.fold(0u64, |sum, file| sum.saturating_add(file.size));
    Some(free.saturating_add(view.scratch_kept_bytes.saturating_sub(own)))
}

impl AppUseCase {
    /// What the worker `worker_id`, which reported `check_in`, does with the
    /// titles of a disc it holds that `profile` encodes. Refuses a profile
    /// whose arguments cannot be read.
    pub(crate) fn held_title_work(
        &self,
        worker_id: &str,
        check_in: &WorkerCheckIn,
        profile: &crate::transcode_profiles::TranscodeProfile,
    ) -> AppResult<HeldTitleWork> {
        let needs = plan::EncoderNeeds::least_of(profile)?;
        let depths = self.transcode_queue().encoder_depths(worker_id);
        let encodes = self.worker_makes_titles(worker_id)
            && plan::choose_encoder_for(needs.as_ref(), check_in, depths.as_deref()).is_some();
        // Scryer measures a copied title itself, so any revision will do.
        let copies =
            self.worker_title_builds(worker_id).is_some() && plan::copies_disc_titles(check_in);
        Ok(match (encodes, copies) {
            (true, _) => HeldTitleWork::Encodes,
            (false, true) => HeldTitleWork::Copies,
            (false, false) => HeldTitleWork::Neither,
        })
    }

    /// Whether the worker of `view` would make the title of `job` only for
    /// another worker to encode. Not said of a worker whose abilities are not
    /// known now, nor of a profile that cannot be read: planning says why.
    fn only_copies_title(&self, job: &TranscodeJob, view: &TranscodeWorkerView) -> bool {
        let Some(check_in) = view
            .worker
            .check_in
            .as_ref()
            .filter(|_| view.given_jobs_unpaused())
        else {
            return false;
        };
        let profile = job.plan.profile.profile(job.queued_at);
        matches!(
            self.held_title_work(&view.worker.id, check_in, &profile),
            Ok(HeldTitleWork::Copies)
        )
    }

    /// Whether the worker `worker_id` makes titles of the discs it holds
    /// and says of them what this Scryer reads.
    fn worker_makes_titles(&self, worker_id: &str) -> bool {
        self.worker_title_builds(worker_id)
            .is_some_and(|analysis| analysis == scryer_media_types::ANALYSIS_REVISION)
    }

    /// The revision of the analysis the worker gives of a title it makes;
    /// `None` when it makes none.
    fn worker_title_builds(&self, worker_id: &str) -> Option<u32> {
        if self.optical_worker_lacks_ffmpeg(worker_id) {
            return None;
        }
        self.services
            .config
            .transcode_worker_connections
            .optical_workers()
            .into_iter()
            .filter(|worker| worker.worker_id == worker_id)
            .filter_map(|worker| worker.optical)
            .find_map(|optical| optical.title_builds)
            .map(|builds| builds.analysis)
    }

    /// Whether `job`, a title its worker makes and encodes, can start on
    /// that worker, which is connected and offers its copy of the disc.
    pub(super) fn worker_title_start(
        &self,
        state: &QueueState,
        job: &TranscodeJob,
        view: &TranscodeWorkerView,
    ) -> TitleStart {
        let Some(disc) = job.disc.as_ref() else {
            return TitleStart::Ready;
        };
        if builds_title(job) {
            if !self.worker_makes_titles(&view.worker.id) || self.only_copies_title(job, view) {
                return TitleStart::CopyToScryer;
            }
        } else if self.worker_title_builds(&view.worker.id).is_none() {
            // Pieces of the title are here, so it is encoded on from the
            // same file, which this version of the worker does not make.
            return TitleStart::Waits {
                reason: refusal::JobReason::WaitingForDiscCopyWorker,
                until: None,
            };
        }
        let until = state
            .title_room_at
            .get(&job.id)
            .copied()
            .filter(|at| *at > self.transcode_queue().now());
        // Once the file is made it may still be there, which only the worker
        // can tell.
        let short = builds_title(job)
            && room_beside(view, disc).is_some_and(|room| room < disc.worker_title_need());
        if until.is_some() || short {
            return TitleStart::Waits {
                reason: refusal::JobReason::WaitingForWorkerScratch,
                until,
            };
        }
        TitleStart::Ready
    }

    /// The worker made the title's file: plan its encode from what the
    /// worker measured, with the profile as it stood when the job was
    /// queued, and start that encode on the worker.
    pub(super) async fn worker_title_made(
        &self,
        worker_id: &str,
        job: TranscodeJob,
        facts: Option<Box<TitleFacts>>,
    ) -> AppResult<TranscodeRunAnswer> {
        let (job_id, run) = (job.id.clone(), job.run);
        let drop_it = || TranscodeRunAnswer::Drop {
            job_id: job_id.clone(),
        };
        let Some(facts) = facts else {
            return Ok(TranscodeRunAnswer::Nothing);
        };
        let profile = job.plan.profile.profile(job.queued_at);
        let planned = self.plan_worker_title(&job, &profile, &facts).await;
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let Some(mut job) = state
            .running_job(worker_id, &job_id)
            .filter(|job| job.run == run && builds_title(job))
            .cloned()
        else {
            // Paused, ended or started again meanwhile, by which the worker
            // was told what to do.
            return Ok(TranscodeRunAnswer::Nothing);
        };
        let plan = match planned {
            Ok(plan) => plan,
            Err(error) => {
                let reason = known_validation_reason(&error)
                    .unwrap_or(refusal::JobReason::SourceNotAnalyzed.into());
                self.end_transcode_job(
                    &mut state,
                    &job_id,
                    TranscodeJobState::Failed,
                    Some(reason),
                    error.refusal_facts().to_vec(),
                    bounded_detail(&error.to_string()),
                    "the disc's title cannot be transcoded with the profile",
                )
                .await?;
                return Ok(drop_it());
            }
        };
        let copied = job.plan.clone();
        job.plan = plan;
        if let Some(disc) = job.disc.as_mut() {
            disc.stage = DiscStage::Encode;
            disc.worker_title = Some(WorkerTitle::of(&facts));
        }
        if !self.worker_encodes_job(worker_id, &job).await? {
            // The title is as the profile's least needs did not show it (a
            // bit depth, a tone map). Another worker encodes it, which
            // reads it from Scryer.
            info!(job_id = %job_id, worker_id, "the worker that made a disc's title cannot encode it as planned; Scryer copies the title for another worker");
            job.plan = copied;
            if let Some(disc) = job.disc.as_mut() {
                disc.stage = DiscStage::Remux;
                disc.worker_title = None;
            }
            self.store_transcode_job(&mut state, job).await?;
            self.requeue_transcode_job_for(&mut state, &job_id, false, None)
                .await?;
            return Ok(drop_it());
        }
        job.source_size = facts.file.size;
        job.confirmed_segments = 0;
        self.store_transcode_job(&mut state, job.clone()).await?;
        self.set_transcode_run_status(&state, &job_id, JobRunStatus::Running)
            .await;
        if let Some(handle) = state.runs.get_mut(&job_id) {
            handle.set_progress(started_progress(&job)).await;
        }
        drop(state);
        info!(job_id = %job_id, worker_id, "a worker made a disc's title; it is encoded there");
        self.next_transcode_run_read(worker_id, &job_id, run).await
    }

    /// Whether `worker_id` can run the job's planned encode.
    async fn worker_encodes_job(&self, worker_id: &str, job: &TranscodeJob) -> AppResult<bool> {
        Ok(self.transcode_pass_for(worker_id, job).await?.is_some())
    }

    /// The plan that encodes a title its worker made, by the worker's own
    /// analysis of the file: the same reading Scryer makes of a file it has.
    async fn plan_worker_title(
        &self,
        job: &TranscodeJob,
        profile: &crate::transcode_profiles::TranscodeProfile,
        facts: &TitleFacts,
    ) -> AppResult<plan::TranscodePlan> {
        if drops_dolby_vision(job, profile) {
            return Err(AppError::validation_refused(
                refusal::JobReason::DiscDolbyVisionNotCarried,
                "The profile converts a Dolby Vision disc title's audio and copies its video.",
            ));
        }
        let details =
            scryer_media_types::AnalysisDetails::deserialize(&facts.analysis)
                .map_err(|error| {
                    warn!(job_id = %job.id, error = %error, "a worker's analysis of a title could not be read");
                })
                .ok()
                .filter(scryer_media_types::AnalysisDetails::is_playable_video)
                .ok_or_else(|| {
                    AppError::validation_refused(
                        refusal::JobReason::SourceNotAnalyzed,
                        "The worker's reading of the disc's title gives no video to plan from.",
                    )
                })?;
        let plan = self.plan_disc_title(job, profile, &details).await?;
        debug!(job_id = %job.id, "planned a disc's title from its worker's reading");
        Ok(plan)
    }
}
