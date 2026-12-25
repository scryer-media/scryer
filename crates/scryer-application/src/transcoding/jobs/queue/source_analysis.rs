//! Plans a transcode from a current analysis of its source. An analysis an
//! older release wrote can lack facts the plan rests on: object audio, which
//! an Opus encode would drop, Dolby Vision, or the picture scan. Such a file
//! is analysed again first and the whole plan composed from what that reads.
//!
//! A job queued with others ([`plan::compose_scan_later`]) has its source
//! read when it is about to start, a few jobs at a time, so a rule's batch
//! never reads the library in one pass ([`super::source_reads`]).
//!
//! What the read says decides what happens. A file that gives no analysis is
//! refused, and the attempt kept with it, so it is not read again for the
//! same answer. A file that could not be read just now says nothing: its job
//! waits and is tried again ([`super::source_wait`]).
//!
//! The new plan uses the profile as it was when the job was queued, which
//! the job keeps, and the title's languages to keep as they are when the
//! source is read: a language added to the title meanwhile is kept.

use std::time::Duration as StdDuration;

use tracing::{info, warn};

use super::super::refusal::{self, TranscodeReason};
use super::super::{TranscodeJob, TranscodeJobState, TranscodeSubject, plan};
use super::source_wait::{RoundRoots, SourceRoot};
use crate::media::refresh::{AnalysisRefreshFailure, recently_failed_analysis};
use crate::transcode_profiles::TranscodeProfile;
use crate::{
    AppError, AppResult, AppUseCase, MediaAnalysisOutcome, MediaSourceUnreadable,
    MediaSourceUnreadableCause, TitleMediaFile,
};

/// The longest a queued job's source may take to analyze: a hung share
/// makes the job wait, not the queue.
pub(super) const QUEUED_ANALYSIS_LIMIT: StdDuration = StdDuration::from_secs(10 * 60);
/// The longest a source may take to analyze while someone waits for the
/// answer.
const REQUESTED_ANALYSIS_LIMIT: StdDuration = StdDuration::from_secs(2 * 60);

/// Whether a job's plan must be composed again before the job starts: it
/// waits on the picture scan, or the job holds no pieces and its plan is
/// from an analysis of an older revision. A job with pieces keeps the plan
/// they were made with.
pub(super) fn plan_is_provisional(job: &TranscodeJob) -> bool {
    matches!(job.subject, TranscodeSubject::MediaFile { .. })
        && (job.plan.scan_pending.is_some()
            || (job.ledger.pieces.is_empty()
                && job.plan.analysis_revision < scryer_media_types::ANALYSIS_REVISION))
}

/// Why a source that was read gives no analysis to plan from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceNotPlannable {
    NoVideo,
    Invalid,
    Inconclusive,
    /// A disc, whose analysis the library refresh owns.
    Disc,
}

impl SourceNotPlannable {
    fn refused(self) -> AppError {
        match self {
            Self::NoVideo | Self::Invalid | Self::Inconclusive => plan::source_analysis_failed(),
            Self::Disc => AppError::validation_refused(
                refusal::JobReason::SourceFormatUnsupported,
                "The media file is a disc, which is not transcoded as a file.",
            ),
        }
    }
}

/// Who a plan is made for, which decides what an earlier attempt to analyze
/// its source is worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlanFor {
    /// Someone who asked for this file and waits: it is read, whatever an
    /// earlier attempt found.
    Request,
    /// A job queued with others: a recent attempt that read these bytes and
    /// got no analysis answers for them.
    QueuedJob,
}

/// What analyzing a source again gave.
enum SourceReanalysis {
    /// The file as it now stands, with a current analysis.
    Renewed(Box<TitleMediaFile>),
    CannotPlan(SourceNotPlannable),
    /// The source could not be read just now.
    UnreadableNow(MediaSourceUnreadable),
    /// The analyzer itself failed, whatever the file.
    Failed(AppError),
}

/// What planning from a current analysis gave, unless what is stored alone
/// refused it.
enum CurrentPlan {
    Planned {
        file: Box<TitleMediaFile>,
        plan: Box<plan::TranscodePlan>,
        source_read: bool,
    },
    /// Refused by what a read of the source gave.
    RefusedOnceRead(AppError),
    UnreadableNow(MediaSourceUnreadable),
    Failed(AppError),
}

/// What became of a queued job whose source was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SettledPlan {
    /// The job has a current plan and can start.
    Renewed,
    /// The job was refused, waits, or needed nothing: its worker can take
    /// the next job.
    NotToStart,
}

/// Why a queued job's plan is not made yet.
enum PlanDelay {
    Source(MediaSourceUnreadable, SourceRoot),
    Failed(AppError),
}

impl AppUseCase {
    /// [`MediaAnalyzer::analyze_file`](crate::MediaAnalyzer::analyze_file)
    /// for a file a transcode wrote to Scryer's scratch, for at most `limit`.
    pub(super) async fn analyze_transcode_file(
        &self,
        path: std::path::PathBuf,
        limit: StdDuration,
    ) -> AppResult<MediaAnalysisOutcome> {
        let read = self.services.library.media_analyzer.analyze_file(path);
        match tokio::time::timeout(limit, read).await {
            Ok(outcome) => outcome,
            Err(_) => Ok(MediaAnalysisOutcome::Unreadable(MediaSourceUnreadable {
                cause: MediaSourceUnreadableCause::TimedOut,
                message: format!("the analysis did not end within {} s", limit.as_secs()),
            })),
        }
    }

    /// The plan `compose` makes for `file` with `profile`, for someone who
    /// waits for it: [`Self::plan_from_source`], with a source that cannot
    /// be read just now refused as such
    /// ([`refusal::JobReason::SourceUnreadable`]).
    pub(in crate::transcoding) async fn plan_from_current_analysis(
        &self,
        file: TitleMediaFile,
        profile: &TranscodeProfile,
        compose: impl Fn(&TitleMediaFile) -> AppResult<plan::TranscodePlan> + Send + Sync,
    ) -> AppResult<(TitleMediaFile, plan::TranscodePlan)> {
        let source = file.file_path.clone();
        match self
            .plan_from_source(file, profile, PlanFor::Request, compose)
            .await?
        {
            CurrentPlan::Planned { file, plan, .. } => Ok((*file, *plan)),
            CurrentPlan::RefusedOnceRead(error) => Err(error),
            CurrentPlan::UnreadableNow(unreadable) => {
                let root = self
                    .source_root(&source, unreadable.cause, &RoundRoots::default())
                    .await;
                warn!(cause = unreadable.cause.code(), error = %unreadable.message, "a transcode's source could not be read");
                Err(AppError::validation_refused_with_facts(
                    refusal::JobReason::SourceUnreadable,
                    "The media file could not be read just now.",
                    std::iter::once(unreadable.fact())
                        .chain(root.fact())
                        .collect(),
                ))
            }
            CurrentPlan::Failed(error) => Err(error),
        }
    }

    /// The plan `compose` makes for `file`, from a current analysis. A file
    /// whose analysis is outdated or lacks the picture scan the plan needs
    /// is analysed again, once, and planned from the file as it then stands,
    /// which comes back with the plan. Any other file is not read, and
    /// neither is one no read can change the answer for.
    async fn plan_from_source(
        &self,
        file: TitleMediaFile,
        profile: &TranscodeProfile,
        plan_for: PlanFor,
        compose: impl Fn(&TitleMediaFile) -> AppResult<plan::TranscodePlan> + Send + Sync,
    ) -> AppResult<CurrentPlan> {
        plan::refuse_whatever_is_read(profile, &file)?;
        let limit = match plan_for {
            PlanFor::Request => REQUESTED_ANALYSIS_LIMIT,
            PlanFor::QueuedJob => {
                plan::refuse_once_read_in_vain(&file)?;
                QUEUED_ANALYSIS_LIMIT
            }
        };
        if !plan::analysis_outdated(&file) {
            match compose(&file) {
                Ok(plan) => {
                    return Ok(CurrentPlan::Planned {
                        file: Box::new(file),
                        plan: Box::new(plan),
                        source_read: false,
                    });
                }
                Err(error)
                    if super::known_validation_reason(&error)
                        == Some(refusal::JobReason::SourceScanUnknown.into()) =>
                {
                    // A read that gave no analysis since then gives no
                    // picture scan either.
                    if plan_for == PlanFor::QueuedJob
                        && recently_failed_analysis(&file, chrono::Utc::now())
                    {
                        return Err(error);
                    }
                }
                Err(error) => return Err(error),
            }
        }
        match self.analyze_transcode_source_again(&file, limit).await? {
            SourceReanalysis::Renewed(file) => Ok(match compose(&file) {
                Ok(plan) => CurrentPlan::Planned {
                    file,
                    plan: Box::new(plan),
                    source_read: true,
                },
                Err(error) => CurrentPlan::RefusedOnceRead(error),
            }),
            SourceReanalysis::CannotPlan(why) => Ok(CurrentPlan::RefusedOnceRead(why.refused())),
            SourceReanalysis::UnreadableNow(unreadable) => {
                Ok(CurrentPlan::UnreadableNow(unreadable))
            }
            SourceReanalysis::Failed(error) => Ok(CurrentPlan::Failed(error)),
        }
    }

    /// Analyzes `file` again, once, for at most `limit`, and stores the
    /// result through the analysis path the library refresh uses: the
    /// analysis, or the attempt that gave none. A read that could not be
    /// made stores nothing.
    async fn analyze_transcode_source_again(
        &self,
        file: &TitleMediaFile,
        limit: StdDuration,
    ) -> AppResult<SourceReanalysis> {
        let files = &self.services.library.media_files;
        let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
        let analysis = match self.analyze_transcode_source(path, limit).await {
            Ok(MediaAnalysisOutcome::Valid(analysis)) => analysis,
            Ok(MediaAnalysisOutcome::Inconclusive(analysis)) => {
                info!(media_file_id = %file.id, "a transcode's source gave an incomplete analysis");
                files.record_media_analysis_attempt(file, &analysis).await?;
                return Ok(SourceReanalysis::CannotPlan(
                    SourceNotPlannable::Inconclusive,
                ));
            }
            Ok(MediaAnalysisOutcome::NoVideo) => {
                self.record_failed_analysis_refresh(
                    file,
                    AnalysisRefreshFailure::Rejected,
                    MediaAnalysisOutcome::NO_VIDEO_MESSAGE.to_string(),
                )
                .await?;
                return Ok(SourceReanalysis::CannotPlan(SourceNotPlannable::NoVideo));
            }
            Ok(MediaAnalysisOutcome::Invalid(message)) => {
                info!(media_file_id = %file.id, error = %message, "a transcode's source cannot be analyzed");
                self.record_failed_analysis_refresh(
                    file,
                    AnalysisRefreshFailure::Rejected,
                    message,
                )
                .await?;
                return Ok(SourceReanalysis::CannotPlan(SourceNotPlannable::Invalid));
            }
            Ok(MediaAnalysisOutcome::Unreadable(unreadable)) => {
                return Ok(SourceReanalysis::UnreadableNow(unreadable));
            }
            Err(error) => return Ok(SourceReanalysis::Failed(error)),
        };
        if analysis.details.disc.is_some() {
            return Ok(SourceReanalysis::CannotPlan(SourceNotPlannable::Disc));
        }
        let stored = files
            .update_media_file_analysis_if_unchanged(file, *analysis)
            .await?;
        let Some(read) = files.get_media_file_by_id(&file.id).await? else {
            return Err(media_file_gone());
        };
        // The library refresh may have renewed the analysis meanwhile, which
        // serves as well.
        if stored || !plan::analysis_outdated(&read) {
            Ok(SourceReanalysis::Renewed(Box::new(read)))
        } else {
            Ok(SourceReanalysis::UnreadableNow(
                MediaSourceUnreadable::changed(),
            ))
        }
    }

    /// Composes the provisional plan of queued job `job_id` again from a
    /// current analysis, with the queue unlocked while its source is read.
    /// The job then keeps the new plan, is refused with the reason that plan
    /// or read gives, or waits to be tried again when the source could not
    /// be read or Scryer failed. Whatever happens to this job, the others go
    /// on. The caller rings the dispatcher. The jobs of one `round` share
    /// what they find of their library folders.
    pub(super) async fn settle_transcode_plan(
        &self,
        job_id: &str,
        round: &RoundRoots,
    ) -> SettledPlan {
        let queue = self.transcode_queue();
        let provisional = {
            let state = queue.state.lock().await;
            state.jobs.get(job_id).cloned()
        };
        let Some(job) = provisional.filter(|job| {
            job.state == TranscodeJobState::Queued
                && plan_is_provisional(job)
                && queue.source_hold_of(job).is_none()
        }) else {
            return SettledPlan::NotToStart;
        };
        let mut read = false;
        let refused = match self.renewed_transcode_plan(&job).await {
            Ok(CurrentPlan::Planned {
                plan, source_read, ..
            }) => {
                read = source_read;
                Ok(Ok(plan))
            }
            Ok(CurrentPlan::RefusedOnceRead(error)) => {
                read = true;
                Err(error)
            }
            Ok(CurrentPlan::UnreadableNow(unreadable)) => {
                let root = self
                    .source_root(&job.source_path, unreadable.cause, round)
                    .await;
                Ok(Err(PlanDelay::Source(unreadable, root)))
            }
            Ok(CurrentPlan::Failed(error)) => Ok(Err(PlanDelay::Failed(error))),
            Err(error) => Err(error),
        };
        let planned = match refused {
            Ok(planned) => planned,
            Err(error) => match super::known_validation_reason(&error) {
                Some(reason) => {
                    self.refuse_unplanned_job(&job, reason, error, read).await;
                    return SettledPlan::NotToStart;
                }
                None => Err(PlanDelay::Failed(error)),
            },
        };
        let mut state = queue.state.lock().await;
        let Some(mut current) = unchanged_since(&state, &job) else {
            return SettledPlan::NotToStart;
        };
        let delay = match planned {
            Ok(plan) => {
                end_wait(&queue, &current, read);
                current.plan = *plan;
                current.ledger.plan_delay = None;
                if super::source_wait::is_source_wait(current.reason.as_ref()) {
                    current.reason = None;
                    current.reason_facts.clear();
                    current.detail = None;
                }
                match self.store_transcode_job(&mut state, current.clone()).await {
                    Ok(()) => return SettledPlan::Renewed,
                    Err(error) => PlanDelay::Failed(error),
                }
            }
            Err(delay) => delay,
        };
        match delay {
            PlanDelay::Source(unreadable, root) => {
                self.wait_for_source(&mut state, current, &unreadable, root)
                    .await;
            }
            PlanDelay::Failed(error) => {
                self.wait_to_plan(&mut state, current, &error).await;
            }
        }
        SettledPlan::NotToStart
    }

    /// The plan of `job` from a current analysis of its source.
    async fn renewed_transcode_plan(&self, job: &TranscodeJob) -> AppResult<CurrentPlan> {
        let TranscodeSubject::MediaFile { media_file_id } = &job.subject else {
            return Err(media_file_gone());
        };
        let Some(file) = self
            .services
            .library
            .media_files
            .get_media_file_by_id(media_file_id)
            .await?
        else {
            return Err(media_file_gone());
        };
        let profile = job.plan.profile.profile(job.queued_at);
        let keep_languages = if super::keeps_user_languages(&profile) {
            match self
                .services
                .catalog
                .titles
                .get_by_id(&job.title_id)
                .await?
            {
                Some(title) => self.transcode_keep_languages(&title).await?,
                None => Vec::new(),
            }
        } else {
            Vec::new()
        };
        let planned = self
            .plan_from_source(file, &profile, PlanFor::QueuedJob, |file| {
                plan::compose_file(&profile, file, &keep_languages)
            })
            .await?;
        Ok(match planned {
            CurrentPlan::Planned {
                file,
                plan,
                source_read,
            } => CurrentPlan::Planned {
                file,
                source_read,
                plan: Box::new(plan::TranscodePlan {
                    content: job.plan.content.clone(),
                    // Settled whatever wrote the analysis: a disc's is taken
                    // as it is.
                    analysis_revision: scryer_media_types::ANALYSIS_REVISION,
                    ..*plan
                }),
            },
            other => other,
        })
    }

    /// Refuse a job no plan can be made for. When the end cannot be stored
    /// the job waits and is tried again.
    async fn refuse_unplanned_job(
        &self,
        job: &TranscodeJob,
        reason: TranscodeReason,
        why: AppError,
        source_read: bool,
    ) {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let Some(current) = unchanged_since(&state, job) else {
            return;
        };
        info!(job_id = %job.id, reason = reason.code(), "a queued transcode job cannot be planned from a current analysis of its source; it is held for review");
        end_wait(&queue, &current, source_read);
        let ended = self
            .end_transcode_job_quietly(
                &mut state,
                &job.id,
                TranscodeJobState::Refused,
                Some(reason),
                why.refusal_facts().to_vec(),
                None,
                "the transcode cannot be planned from a current analysis of its source",
            )
            .await;
        if let Err(error) = ended {
            self.wait_to_plan(&mut state, current, &error).await;
        }
    }
}

/// End the wait of `job`, and when its source was read, which shows its
/// library root is there, the wait of that root.
fn end_wait(queue: &super::TranscodeQueue, job: &TranscodeJob, source_read: bool) {
    if source_read {
        queue.end_source_wait(job);
    } else {
        queue.end_job_source_wait(job);
    }
}

/// The queued job as it stands, unless it was cancelled or changed since
/// `job` was read.
fn unchanged_since(state: &super::QueueState, job: &TranscodeJob) -> Option<TranscodeJob> {
    state
        .jobs
        .get(&job.id)
        .filter(|current| current.state == TranscodeJobState::Queued && current.plan == job.plan)
        .cloned()
}

fn media_file_gone() -> AppError {
    AppError::validation_refused(
        refusal::JobReason::MediaFileNotFound,
        "The media file no longer exists.",
    )
}
