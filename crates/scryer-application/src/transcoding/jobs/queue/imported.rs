//! Queue the transcode a quality profile names for the files an import of
//! that profile brought into the library: a completed download, an upgrade
//! or a manual import. Files a library scan finds were not brought in by the
//! profile, and a scan announces no import, so it queues nothing.

use std::collections::HashSet;

use scryer_domain::{DomainEvent, DomainEventPayload, ImportCompletedEventData, MediaUpdateType};
use tracing::{debug, info, warn};

use super::super::refusal::TranscodeReason;
use super::{TranscodeJobOrigin, known_validation_reason};
use crate::domain_events::DomainEventActor;
use crate::{
    AppResult, AppUseCase, JobKey, JobRunActivity, JobRunOutcome, JobRunRegistration, JobRunStatus,
    JobRunSubject, JobTriggerSource, TitleMediaFile,
};

/// What the transcode choice of an import's quality profile queued.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ImportedTranscodes {
    /// Files a job was queued for.
    pub(crate) queued: Vec<String>,
    /// Files the profile could not be queued for, with the refusal code.
    pub(crate) refused: Vec<(String, TranscodeReason)>,
}

impl AppUseCase {
    /// After an import was stored, queue the transcode its quality profile
    /// names for the files it placed. Never fails the import: what could not
    /// be queued is logged, and a refusal is shown as an ended transcode run.
    pub(crate) async fn maybe_queue_transcodes_for_import(&self, event: &DomainEvent) {
        let DomainEventPayload::ImportCompleted(data) = &event.payload else {
            return;
        };
        if self.transcoding_disabled_by_environment() {
            return;
        }
        let Some(title_id) = event
            .title_id
            .as_deref()
            .map(str::trim)
            .filter(|title_id| !title_id.is_empty())
        else {
            return;
        };
        // Boxed: queueing may announce a run, which publishes an event that
        // comes back through this hook.
        if let Err(error) = Box::pin(self.queue_transcodes_for_import(title_id, data)).await {
            warn!(title_id, error = %error, "could not queue the quality profile's transcode for an import");
        }
    }

    /// [`Self::maybe_queue_transcodes_for_import`] for the import `data` of
    /// the title `title_id`. One read of the choices, the title and its
    /// files, and one write for every file of the import, a season pack's
    /// included. Left out: a file Scryer made by transcoding (its own
    /// placement is announced as an import), a disc import's file (its copy
    /// was the transcode), a file that already has an open job (it keeps that
    /// job's choice), a file the profile would leave as it is, and every file
    /// of a facet turned off for the instance.
    pub(crate) async fn queue_transcodes_for_import(
        &self,
        title_id: &str,
        data: &ImportCompletedEventData,
    ) -> AppResult<ImportedTranscodes> {
        let mut outcome = ImportedTranscodes::default();
        if self.transcoding_disabled_by_environment() {
            return Ok(outcome);
        }
        let placed: HashSet<&str> = data
            .media_updates
            .iter()
            .filter(|update| {
                matches!(
                    update.update_type,
                    MediaUpdateType::Created | MediaUpdateType::Modified
                )
            })
            .map(|update| update.path.as_str())
            .collect();
        if placed.is_empty() {
            return Ok(outcome);
        }
        let choices = self
            .services
            .config
            .transcode_profiles
            .list_quality_profile_transcodings()
            .await?;
        if choices.is_empty() {
            return Ok(outcome);
        }
        let Some(title) = self.services.catalog.titles.get_by_id(title_id).await? else {
            return Ok(outcome);
        };
        if self.disabled_facets().await?.contains(&title.facet) {
            debug!(title_id, "no transcode is queued for a facet turned off");
            return Ok(outcome);
        }
        let quality_profile = self
            .resolve_quality_profile_for_kept_file(&title, &data.profile_slot)
            .await?;
        let Some(choice) = choices
            .into_iter()
            .find(|choice| choice.quality_profile_id == quality_profile.id)
        else {
            return Ok(outcome);
        };
        if let Some(import_id) = data.import_id.as_deref()
            && self.is_disc_import(import_id).await?
        {
            return Ok(outcome);
        }
        let Some(profile) = self
            .services
            .config
            .transcode_profiles
            .get(&choice.transcode_profile_id)
            .await?
        else {
            return Ok(outcome);
        };
        // A Remux profile copies Blu-ray and DVD discs only: an imported media file
        // gets no job under it.
        if profile.is_remux() {
            return Ok(outcome);
        }
        let files: Vec<TitleMediaFile> = self
            .services
            .library
            .media_files
            .list_media_files_for_title(title_id)
            .await?
            .into_iter()
            .filter(|file| placed.contains(file.file_path.as_str()) && !made_by_scryer(file))
            .collect();
        if files.is_empty() {
            return Ok(outcome);
        }
        let origin = TranscodeJobOrigin {
            queued_by: None,
            original: Some(choice.original),
            trigger: JobTriggerSource::QualityProfile,
            trigger_ref_id: Some(quality_profile.id.clone()),
        };
        match self
            .queue_rule_transcode_jobs(&files, &profile, origin)
            .await
        {
            Ok(queued) => {
                outcome.queued = queued.queued;
                outcome.refused = queued.refused;
            }
            Err(error) => match known_validation_reason(&error) {
                // Refused as a whole, as when the queue is full.
                Some(reason) => {
                    outcome.refused = files.iter().map(|file| (file.id.clone(), reason)).collect();
                }
                None => return Err(error),
            },
        }
        if !outcome.queued.is_empty() {
            info!(
                title_id,
                quality_profile_id = %quality_profile.id,
                files = outcome.queued.len(),
                "queued the quality profile's transcode for imported files"
            );
        }
        if !outcome.refused.is_empty() {
            self.show_import_transcode_refusal(&title.id, &quality_profile.id, &outcome.refused)
                .await;
        }
        Ok(outcome)
    }

    /// Whether the import `import_id` placed a title copied from a disc.
    async fn is_disc_import(&self, import_id: &str) -> AppResult<bool> {
        let Some(record) = self
            .services
            .workflow
            .imports
            .get_import_by_id(import_id)
            .await?
        else {
            return Ok(false);
        };
        Ok(
            scryer_codec::json::from_str::<serde_json::Value>(&record.payload_json).is_ok_and(
                |payload| {
                    payload[crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY] == true
                        || payload[crate::DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY] == true
                },
            ),
        )
    }

    /// One ended transcode run for the files of an import that could not be
    /// queued: its reason is the first file's refusal, and its summary lists
    /// each file with its own.
    async fn show_import_transcode_refusal(
        &self,
        title_id: &str,
        quality_profile_id: &str,
        refused: &[(String, TranscodeReason)],
    ) {
        let Some((first_file, first_reason)) = refused.first() else {
            return;
        };
        let summary = serde_json::json!({
            "refused": refused
                .iter()
                .map(|(media_file_id, reason)| serde_json::json!({
                    "mediaFileId": media_file_id,
                    "reason": reason.code(),
                }))
                .collect::<Vec<_>>(),
        })
        .to_string();
        let registration = JobRunRegistration::new(
            JobKey::Transcode,
            JobTriggerSource::QualityProfile,
            DomainEventActor::system(),
        )
        .summary_json(Some(summary.clone()))
        .activity(JobRunActivity {
            trigger_ref_id: Some(quality_profile_id.to_string()),
            subject: JobRunSubject {
                title_id: Some(title_id.to_string()),
                media_file_id: Some(first_file.clone()),
                ..JobRunSubject::default()
            },
            outcome_reason: Some(first_reason.code().to_string()),
            ..JobRunActivity::default()
        });
        let shown = async {
            self.register_job_run(registration)
                .await?
                .finish(JobRunOutcome::Finished {
                    summary_text: Some(
                        "The quality profile's transcode could not be queued for an imported file."
                            .to_string(),
                    ),
                    summary_json: Some(summary),
                    library_scan_progress: None,
                    status: Some(JobRunStatus::Failed),
                })
                .await
        }
        .await;
        if let Err(error) = shown {
            warn!(title_id, reason = first_reason.code(), error = %error, "could not show why an imported file's transcode was not queued");
        }
    }
}

/// Whether Scryer made the file by transcoding another.
fn made_by_scryer(file: &TitleMediaFile) -> bool {
    file.source.as_deref().is_some_and(|source| {
        matches!(
            source.kind,
            crate::MediaFileSourceKind::Transcode | crate::MediaFileSourceKind::KeptTranscode
        )
    })
}
