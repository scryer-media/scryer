//! Plans a transcode from a current analysis of its source. An analysis an
//! older release wrote can lack facts the plan rests on: object audio, which
//! an Opus encode would drop, Dolby Vision, or the picture scan. Such a file
//! is analysed again first and the whole plan composed from what that reads.
//!
//! A job queued with others ([`plan::compose_scan_later`]) has its source
//! read when it is about to start, one job at a time, so a rule's batch
//! never reads the library in one pass.

use tracing::{info, warn};

use super::super::{TranscodeJob, TranscodeJobState, TranscodeSubject, plan, refusal};
use crate::{AppError, AppResult, AppUseCase, MediaAnalysisOutcome, TitleMediaFile};

/// Whether a job's plan must be composed again before the job starts: it
/// waits on the picture scan, or the job never ran and its plan is from an
/// analysis of an older revision. A job that ran keeps the plan its pieces
/// were made with.
pub(super) fn plan_is_provisional(job: &TranscodeJob) -> bool {
    matches!(job.subject, TranscodeSubject::MediaFile { .. })
        && (job.plan.scan_pending.is_some()
            || (job.started_at.is_none()
                && job.plan.analysis_revision < scryer_media_types::ANALYSIS_REVISION))
}

impl AppUseCase {
    /// The plan `compose` makes for `file`, from a current analysis. A file
    /// whose analysis is outdated, has no streams or lacks the picture scan
    /// the plan needs is analysed again, once, and planned from the file as
    /// it then stands, which comes back with the plan. When that read gives
    /// nothing, the file is refused as its stored analysis was, and with
    /// [`refusal::SOURCE_NOT_ANALYZED`] when that one did plan. Any other
    /// file is not read.
    pub(in crate::transcoding) async fn plan_from_current_analysis(
        &self,
        file: TitleMediaFile,
        compose: impl Fn(&TitleMediaFile) -> AppResult<plan::TranscodePlan> + Send + Sync,
    ) -> AppResult<(TitleMediaFile, plan::TranscodePlan)> {
        let needs_analysis = plan::needs_analysis(&file);
        let refused = match compose(&file) {
            Ok(plan) if !needs_analysis => return Ok((file, plan)),
            Ok(_) => AppError::validation_refused(
                refusal::SOURCE_NOT_ANALYZED,
                "The media file's analysis is from an older version, and the file could not be analyzed again.",
            ),
            Err(error)
                if needs_analysis
                    || error.validation_reason() == Some(refusal::SOURCE_SCAN_UNKNOWN) =>
            {
                error
            }
            Err(error) => return Err(error),
        };
        let Some(file) = self.analyze_transcode_source_again(&file).await? else {
            return Err(refused);
        };
        let plan = compose(&file)?;
        Ok((file, plan))
    }

    /// Analyzes `file` again, once, and stores the result through the
    /// analysis path the library refresh uses. The file as it now stands
    /// comes back, or `None` when the read gives no valid analysis, the file
    /// changed meanwhile, or it is a disc, whose analysis the refresh owns.
    async fn analyze_transcode_source_again(
        &self,
        file: &TitleMediaFile,
    ) -> AppResult<Option<TitleMediaFile>> {
        let library = &self.services.library;
        let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
        let analysis = match library.media_analyzer.analyze_file(path).await {
            Ok(MediaAnalysisOutcome::Valid(analysis)) => analysis,
            Ok(_) => return Ok(None),
            Err(error) => {
                warn!(media_file_id = %file.id, error = %error, "could not analyze a transcode's source again");
                return Ok(None);
            }
        };
        if analysis.details.disc.is_some() {
            return Ok(None);
        }
        let stored = library
            .media_files
            .update_media_file_analysis_if_unchanged(file, *analysis)
            .await?;
        let read = library.media_files.get_media_file_by_id(&file.id).await?;
        // The library refresh may have renewed the analysis meanwhile, which
        // serves as well.
        Ok(read.filter(|read| stored || !plan::needs_analysis(read)))
    }

    /// Composes the provisional plan of queued job `job_id` again from a
    /// current analysis, with the queue unlocked while its source is read.
    /// The job then keeps the new plan or is refused with the reason that
    /// plan or read gives, so it goes to review rather than start from
    /// outdated facts, and no job is read twice.
    pub(super) async fn settle_transcode_plan(&self, job_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let provisional = {
            let state = queue.state.lock().await;
            state.jobs.get(job_id).cloned()
        };
        let Some(job) = provisional
            .filter(|job| job.state == TranscodeJobState::Queued && plan_is_provisional(job))
        else {
            return Ok(());
        };
        let TranscodeSubject::MediaFile { media_file_id } = &job.subject else {
            return Ok(());
        };
        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(media_file_id)
            .await?;
        let settled = match file {
            Some(file) => {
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
                self.plan_from_current_analysis(file, |file| {
                    plan::compose_file(&profile, file, &keep_languages)
                })
                .await
                .map(|(_, plan)| plan::TranscodePlan {
                    content: job.plan.content.clone(),
                    // Settled whatever wrote the analysis: a disc's is taken
                    // as it is.
                    analysis_revision: scryer_media_types::ANALYSIS_REVISION,
                    ..plan
                })
            }
            None => Err(AppError::validation_refused(
                refusal::MEDIA_FILE_NOT_FOUND,
                "The media file no longer exists.",
            )),
        };
        let mut state = queue.state.lock().await;
        // The job may have been cancelled or changed while the source was read.
        let Some(mut current) = state.jobs.get(job_id).cloned().filter(|current| {
            current.state == TranscodeJobState::Queued && current.plan == job.plan
        }) else {
            return Ok(());
        };
        match settled {
            Ok(plan) => {
                current.plan = plan;
                self.store_transcode_job(&mut state, current).await
            }
            Err(error) => {
                let Some(reason) = error.validation_reason() else {
                    return Err(error);
                };
                info!(job_id = %job_id, reason, "a queued transcode job cannot be planned from a current analysis of its source; it is held for review");
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Refused,
                    Some(reason),
                    error.refusal_facts().to_vec(),
                    None,
                    "the transcode cannot be planned from a current analysis of its source",
                )
                .await
            }
        }
    }
}
