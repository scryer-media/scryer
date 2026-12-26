//! Queue an ended job again as a new job: the same media file and choice
//! for the original, planned with its transcode profile as it is now.

use scryer_domain::User;
use tracing::info;

use super::super::{TranscodeJob, TranscodeJobState, TranscodeSubject, refusal};
use super::TranscodeJobOrigin;
use crate::{AppError, AppResult, AppUseCase};

impl AppUseCase {
    /// Queue the failed or cancelled job `job_id` again, for whoever may
    /// queue a transcode. The new job encodes the same media file with the
    /// ended job's transcode profile as it is now, not as the ended job had
    /// it: an edit since then applies, and a deleted profile is refused. It
    /// carries the same choice for the original, and the same rule or
    /// quality profile behind it, that the ended job carried.
    /// A file that is gone, or that changed since the job was queued, is
    /// refused with its reason; a file Scryer only renamed is encoded at its
    /// new path.
    pub async fn retry_transcode_job(&self, actor: &User, job_id: &str) -> AppResult<TranscodeJob> {
        self.require_transcode_job_admin(actor).await?;
        let ended = self.transcode_job(actor, job_id).await?;
        if !matches!(
            ended.state,
            TranscodeJobState::Failed | TranscodeJobState::Cancelled
        ) {
            return Err(AppError::validation_refused(
                refusal::JobReason::StateConflict.code(),
                "Only a failed or cancelled transcode can be queued again.",
            ));
        }
        let TranscodeSubject::MediaFile { media_file_id } = &ended.subject else {
            return Err(AppError::validation_refused(
                refusal::JobReason::RetryUnsupportedSubject.code(),
                "A disc import's copy is queued again by its import, not here.",
            ));
        };
        let file = self
            .services
            .library
            .media_files
            .get_media_file_summary_by_id(media_file_id)
            .await?
            .filter(|file| file.title_id == ended.title_id)
            .ok_or_else(|| {
                AppError::not_found_reason(
                    refusal::JobReason::MediaFileNotFound.code(),
                    format!("media file {media_file_id}"),
                )
            })?;
        if u64::try_from(file.size_bytes).ok() != Some(ended.source_size) {
            return Err(AppError::validation_refused(
                refusal::JobReason::SourceChanged.code(),
                "The media file changed since the transcode was queued, so it was not queued again.",
            ));
        }
        let job = self
            .queue_transcode_job_from(
                media_file_id,
                &ended.profile_id,
                TranscodeJobOrigin {
                    queued_by: Some(actor.id.clone()),
                    original: ended.original,
                    trigger: ended.started_by,
                    trigger_ref_id: ended.started_by_ref_id.clone(),
                },
            )
            .await?;
        info!(job_id = %job.id, retry_of = %ended.id, "queued a transcode job again");
        Ok(job)
    }
}
