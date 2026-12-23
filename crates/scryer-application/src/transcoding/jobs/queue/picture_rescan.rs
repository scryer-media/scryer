//! Reads a source again when its stored analysis predates the picture scan
//! and the plan needs it, so an older analysis that took a progressive film
//! for interlaced from its sequence header alone does not hold the job.
//!
//! A job queued with others ([`plan::compose_scan_later`]) has its source
//! read when it is about to start, one job at a time, so a rule's batch
//! never reads the library in one pass.

use tracing::{info, warn};

use super::super::{TranscodeJobState, TranscodeSubject, plan, refusal};
use super::known_validation_reason;
use crate::{AppResult, AppUseCase, MediaAnalysisOutcome, TitleMediaFile};

impl AppUseCase {
    /// Analyzes `file` again, once, and stores the result through the
    /// analysis path the library refresh uses. The file as it now stands
    /// comes back, or `None` when the read gives no valid analysis, the file
    /// changed meanwhile, or it is a disc, whose analysis the refresh owns.
    pub(super) async fn read_pictures_again(
        &self,
        file: &TitleMediaFile,
    ) -> AppResult<Option<TitleMediaFile>> {
        let library = &self.services.library;
        let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
        let MediaAnalysisOutcome::Valid(analysis) =
            library.media_analyzer.analyze_file(path).await?
        else {
            return Ok(None);
        };
        if analysis.details.disc.is_some()
            || !library
                .media_files
                .update_media_file_analysis_if_unchanged(file, *analysis)
                .await?
        {
            return Ok(None);
        }
        library.media_files.get_media_file_by_id(&file.id).await
    }

    /// Settles the pending picture scan of queued job `job_id`: reads its
    /// source again with the queue unlocked, then either keeps the plan, with
    /// the scan's notice, or refuses the job with the scan's reason. A read
    /// that gives no answer refuses it too, so the job goes to review rather
    /// than start unsettled, and no job is read twice.
    pub(super) async fn settle_transcode_picture_scan(&self, job_id: &str) {
        if let Err(error) = self.try_settle_transcode_picture_scan(job_id).await {
            warn!(job_id = %job_id, error = %error, "could not settle a transcode job's picture scan");
        }
    }

    async fn try_settle_transcode_picture_scan(&self, job_id: &str) -> AppResult<()> {
        let queue = self.transcode_queue();
        let pending = {
            let state = queue.state.lock().await;
            state.jobs.get(job_id).cloned()
        };
        let Some(job) = pending.filter(|job| {
            job.state == TranscodeJobState::Queued && job.plan.scan_pending.is_some()
        }) else {
            return Ok(());
        };
        let TranscodeSubject::MediaFile { media_file_id } = &job.subject else {
            return Ok(());
        };
        let library = &self.services.library;
        let read = match library
            .media_files
            .get_media_file_by_id(media_file_id)
            .await?
        {
            Some(file) => self.read_pictures_again(&file).await?,
            None => None,
        };
        let settled = match &read {
            Some(file) => plan::settle_picture_scan(job.plan.clone(), &file.analysis_details),
            None => Err(crate::AppError::validation_refused(
                refusal::JobReason::SourceScanUnknown.code(),
                "The source's pictures could not be read again.",
            )),
        };
        let mut state = queue.state.lock().await;
        // The job may have been cancelled or changed while the source was read.
        let Some(current) = state.jobs.get(job_id).cloned().filter(|current| {
            current.state == TranscodeJobState::Queued && current.plan == job.plan
        }) else {
            return Ok(());
        };
        match settled {
            Ok(plan) => {
                let mut current = current;
                current.plan = plan;
                self.store_transcode_job(&mut state, current).await
            }
            Err(error) => {
                let Some(reason) = known_validation_reason(&error) else {
                    return Err(error);
                };
                info!(job_id = %job_id, reason = reason.code(), "a queued transcode job's source is not progressive or cannot be told; it is held for review");
                self.end_transcode_job(
                    &mut state,
                    job_id,
                    TranscodeJobState::Refused,
                    Some(reason),
                    error.refusal_facts().to_vec(),
                    None,
                    "the source's pictures are interlaced or cannot be told apart",
                )
                .await
            }
        }
    }
}
