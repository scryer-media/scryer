//! A disc import's copied title goes into the library through the import it
//! came from, as any downloaded movie file does. The disc download itself is
//! only ever read here. Once its title is in the library and the quality
//! profile deletes originals, it is handed to the download cleanup, which
//! removes it only when the removal settings say so.

use super::{
    ImportVideoFile, ManualImportRequestPayload, ReleaseEvidence,
    StoredCompletedImportRequestPayload, base_completed_import_result, import_movie_download,
    resolve_live_manual_import_source,
};
use crate::error_reasons::disc::{DiscHoldReason, DiscImportReason};
use crate::optical::refusal::OpticalReason;
use crate::transcode_profiles::TranscodeOriginal;
#[cfg(feature = "runtime-media-analysis")]
use crate::transcoding::jobs::refusal::JobReason;
use crate::{AppError, AppResult, AppUseCase, ClientJobLocator};
use chrono::Utc;
use scryer_domain::{
    CompletedDownload, DiscImportTitleChange, DiscImportTitleState, ImportDecision, ImportResult,
    ImportStatus, ImportType, OpticalDiscType, User,
};
use std::path::Path;

/// What placing a disc import's title came to.
#[derive(Debug)]
pub(crate) enum DiscImportPlacement {
    /// The import placed the title, or had placed it already before Scryer
    /// stopped. `released` says its download was handed to the cleanup.
    Placed { released: bool },
    /// The import judged the title and did not place it; its result says why.
    NotPlaced(Box<ImportResult>),
}

/// Place the copied title `output` of the disc import `import_id` in the
/// title `title_id`. The file is Scryer's own, in the transcode job's scratch
/// folder. A movie's file goes in as a move: linked or copied into the
/// library, then removed from scratch by the import. A read disc's
/// series title goes in by the library's import mode, so its file can stay
/// in scratch after it is placed. Whatever is left of it there, the
/// transcode job removes once it records the title placed, or once it ends
/// without placing it. The download keeps its sources unless `original` lets
/// them go once the title is placed.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn complete_disc_import(
    app: &AppUseCase,
    import_id: &str,
    disc_title_id: &str,
    title_id: &str,
    output: &Path,
    disc: Option<&crate::transcoding::jobs::disc::DiscRemux>,
    encoded: Option<&crate::contracts::MediaAnalysisLabels>,
    original: &DiscOriginalChoice,
) -> AppResult<DiscImportPlacement> {
    let imports = &app.services.workflow.imports;
    let record = imports.get_import_by_id(import_id).await?.ok_or_else(|| {
        AppError::not_found_reason(
            crate::ImportReason::ResourceNotFound,
            format!("import {import_id}"),
        )
    })?;
    if record.import_type == ImportType::OpticalDisc {
        return complete_optical_title(app, &record, disc_title_id, output, disc, encoded).await;
    }
    let title_placed = imports
        .disc_import_titles(import_id)
        .await?
        .iter()
        .any(|title| {
            title.disc_title_id == disc_title_id && title.state == DiscImportTitleState::Placed
        });
    if title_placed || record.status == ImportStatus::Completed {
        // A stop after the import was written may have left the download
        // unmarked and its row unsettled; both are safe to repeat. One that
        // was already let go is not held again.
        if !disc_download_released(&record)
            && let Err(error) = imports.keep_disc_download(import_id).await
        {
            tracing::warn!(import_id, error = %error, "could not keep an already placed disc import's download");
        }
        let released = release_placed_disc_download(app, import_id, original).await;
        settle_placed_disc_download(app, import_id, SettleRow::Now).await;
        return Ok(DiscImportPlacement::Placed { released });
    }
    let source = disc_import_source(app, &record).await?;
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(title_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::CatalogReason::TitleNotFound,
                format!("title {title_id}"),
            )
        })?;
    imports
        .set_archive_processing_pending(import_id, true)
        .await?;
    // From here the library holds a file copied from the download: keep it
    // marked as kept, and refuse placement when source cleanup already holds
    // the download.
    imports.keep_disc_download(import_id).await?;
    let _location_guard = app
        .acquire_location_title_mutation(
            &crate::location::ownership_guard::COMPLETED_IMPORT_ENTRY,
            &title.id,
        )
        .await?;
    let logical_name = source
        .release_evidence
        .release_title(None)
        .map(|name| format!("{name}.mkv"));
    let video = ImportVideoFile::working_file(output.to_path_buf(), logical_name);
    let actor = crate::identity::scryer_caller();
    let runtime_sample_mode = if source.operator_initiated {
        crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck
    } else {
        crate::post_download_gate::RuntimeSampleValidationMode::EnforceAutomatic
    };
    let started_at = Utc::now();
    let result =
        crate::seeding_gate::with_import_seeding_observations(Box::pin(import_movie_download(
            app,
            &actor,
            &title,
            import_id,
            &source.completed,
            &source.release_evidence,
            std::slice::from_ref(&video),
            started_at,
            runtime_sample_mode,
        )))
        .await;
    let result = match result {
        Ok(result) => result,
        // The job tries the placement again; the import keeps waiting for
        // the copy, and the job's end settles it if no try places it.
        Err(error) if crate::transcoding::jobs::placement_error_may_pass(&error) => {
            return Err(error);
        }
        Err(error) => {
            let failed = ImportResult {
                decision: ImportDecision::Failed,
                skip_reason: super::completed_import_error_skip_reason(&error),
                error_message: Some(error.to_string()),
                reason_code: error.reason().map(str::to_string),
                source_fault: error.import_source_fault(),
                title_id: Some(title.id.clone()),
                ..base_completed_import_result(
                    import_id,
                    &source.completed,
                    &source.release_evidence,
                    started_at,
                )
            };
            app.update_import_status_and_notify(
                import_id,
                super::completed_import_status_for_result(&failed, ImportStatus::Failed),
                scryer_codec::json::to_string(&failed).ok(),
            )
            .await?;
            return Err(error);
        }
    };
    if result.decision != ImportDecision::Imported {
        if placed_by_this_download(&result) {
            // The title already holds the file this download placed: the
            // import is complete, and this copy is not used.
            let settled = ImportResult {
                error_message: Some(DISC_TITLE_ALREADY_PLACED_MESSAGE.to_string()),
                ..result
            };
            app.update_import_status_and_notify(
                import_id,
                ImportStatus::Completed,
                scryer_codec::json::to_string(&settled).ok(),
            )
            .await?;
            settle_placed_disc_download(app, import_id, SettleRow::Now).await;
            return Ok(DiscImportPlacement::NotPlaced(Box::new(settled)));
        }
        return Ok(DiscImportPlacement::NotPlaced(Box::new(result)));
    }
    note_title_placed(app, import_id, disc_title_id, &result).await;
    let released = release_placed_disc_download(app, import_id, original).await;
    settle_placed_disc_download(app, import_id, SettleRow::Now).await;
    Ok(DiscImportPlacement::Placed { released })
}

/// Mark the title `disc_title_id` of the import placed, with its result. A
/// failed write is logged: the import's own record still says it placed.
async fn note_title_placed(
    app: &AppUseCase,
    import_id: &str,
    disc_title_id: &str,
    result: &ImportResult,
) {
    let change = DiscImportTitleChange {
        import_id: import_id.to_string(),
        disc_title_id: disc_title_id.to_string(),
        from: vec![DiscImportTitleState::Pending, DiscImportTitleState::Running],
        state: DiscImportTitleState::Placed,
        job_id: None,
        reason_code: None,
        reason_facts_json: None,
        result_json: scryer_codec::json::to_string(result).ok(),
        at: Utc::now(),
    };
    if let Err(error) = app
        .services
        .workflow
        .imports
        .change_disc_import_title(&change)
        .await
    {
        tracing::warn!(import_id, disc_title_id, error = %error, "could not mark a disc import's title placed");
    }
}

/// Mark the title `disc_title_id` of the import cancelled, as a cancel of
/// the optical import ends its titles. A failed write is logged: the
/// cancel ends every title still open again once the placements stopped.
async fn note_title_cancelled(app: &AppUseCase, import_id: &str, disc_title_id: &str) {
    let change = DiscImportTitleChange {
        import_id: import_id.to_string(),
        disc_title_id: disc_title_id.to_string(),
        from: vec![DiscImportTitleState::Pending, DiscImportTitleState::Running],
        state: DiscImportTitleState::Cancelled,
        job_id: None,
        reason_code: Some(
            crate::optical::refusal::OpticalReason::ImportCancelled
                .code()
                .to_string(),
        ),
        reason_facts_json: None,
        result_json: None,
        at: Utc::now(),
    };
    if let Err(error) = app
        .services
        .workflow
        .imports
        .change_disc_import_title(&change)
        .await
    {
        tracing::warn!(import_id, disc_title_id, error = %error, "could not mark a disc import's title cancelled");
    }
}

/// The state of the optical import `id`, if it is stored.
async fn optical_import_state(
    app: &AppUseCase,
    id: &str,
) -> AppResult<Option<scryer_domain::OpticalImportState>> {
    Ok(app
        .services
        .workflow
        .imports
        .optical_import(id)
        .await?
        .map(|row| row.state))
}

/// Keep that the import's copy of `disc_title_id` runs as `job_id`: a new
/// title, or one an earlier copy ended.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) async fn note_title_running(
    app: &AppUseCase,
    import_id: &str,
    disc_title_id: &str,
    episode_ids: Vec<String>,
    job_id: &str,
) {
    let imports = &app.services.workflow.imports;
    let now = Utc::now();
    let title = scryer_domain::DiscImportTitle {
        job_id: Some(job_id.to_string()),
        state: DiscImportTitleState::Running,
        ..scryer_domain::DiscImportTitle::pending(
            import_id.to_string(),
            scryer_domain::OpticalSelectedTitle {
                disc_title_id: disc_title_id.to_string(),
                episode_ids,
            },
            now,
        )
    };
    let stored = match imports.insert_disc_import_title(&title).await {
        Ok(true) => Ok(true),
        Ok(false) => {
            imports
                .change_disc_import_title(&DiscImportTitleChange {
                    import_id: import_id.to_string(),
                    disc_title_id: disc_title_id.to_string(),
                    from: vec![
                        DiscImportTitleState::Pending,
                        DiscImportTitleState::Running,
                        DiscImportTitleState::Held,
                        DiscImportTitleState::Failed,
                        DiscImportTitleState::Cancelled,
                    ],
                    state: DiscImportTitleState::Running,
                    job_id: Some(job_id.to_string()),
                    reason_code: None,
                    reason_facts_json: None,
                    result_json: None,
                    at: now,
                })
                .await
        }
        Err(error) => Err(error),
    };
    if let Err(error) = stored {
        tracing::warn!(import_id, disc_title_id, error = %error, "could not keep a disc import's running title");
    }
}

/// What was chosen for the disc a title is copied from.
#[derive(Clone, Debug, Default)]
pub(crate) struct DiscOriginalChoice {
    /// The choice the copy was queued with.
    pub(crate) original: Option<TranscodeOriginal>,
    /// The quality profile that queued it.
    pub(crate) quality_profile_id: Option<String>,
}

/// Whether the import placed its disc title and let its download go.
pub(crate) fn disc_download_released(record: &crate::ImportRecord) -> bool {
    scryer_codec::json::from_str::<serde_json::Value>(&record.payload_json)
        .is_ok_and(|payload| payload[crate::DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY] == true)
}

/// Let the cleanup have the disc download of the placed import `import_id`,
/// and say whether it has it. The download is let go only when all of this
/// holds:
///
/// - the copy was queued to delete its original, and the quality profile
///   that queued it still says so;
/// - the import placed this copy, and the catalog lists the file it placed
///   for that movie.
///
/// The cleanup then removes it only when "Remove completed" is on for its
/// client and, for a torrent, its seeding goal is met. Anything that cannot
/// be read, and every other case, keeps the download.
pub(crate) async fn release_placed_disc_download(
    app: &AppUseCase,
    import_id: &str,
    original: &DiscOriginalChoice,
) -> bool {
    if original.original != Some(TranscodeOriginal::Delete) {
        return false;
    }
    let Some(quality_profile_id) = original.quality_profile_id.as_deref() else {
        return false;
    };
    let released = async {
        let still_deletes = app
            .services
            .config
            .transcode_profiles
            .list_quality_profile_transcodings()
            .await?
            .into_iter()
            .any(|choice| {
                choice.quality_profile_id == quality_profile_id
                    && choice.original == TranscodeOriginal::Delete
            });
        if !still_deletes {
            return Ok::<bool, AppError>(false);
        }
        let Some(title) = placed_title(app, import_id).await? else {
            return Ok(false);
        };
        let Some(download_id) = app
            .services
            .workflow
            .imports
            .canonical_download_id_for_import(import_id)
            .await?
        else {
            return Ok(false);
        };
        // The removal settings are looked up by the title's facet. A download
        // added outside Scryer has none until an import gives it its title.
        app.services
            .workflow
            .download_submissions
            .set_download_cleanup_attribution(&download_id, &title.id, title.facet.as_str())
            .await?;
        app.services
            .workflow
            .imports
            .release_disc_download(import_id)
            .await
    }
    .await;
    match released {
        Ok(released) => {
            if released {
                tracing::info!(
                    import_id,
                    "a disc download's title is in the library; the download follows the removal settings"
                );
            }
            released
        }
        Err(error) => {
            tracing::warn!(import_id, error = %error, "could not let a placed disc import's download go; it is kept");
            false
        }
    }
}

/// The movie the import `import_id` placed a file for, when the catalog lists
/// that file for it.
async fn placed_title(
    app: &AppUseCase,
    import_id: &str,
) -> AppResult<Option<scryer_domain::Title>> {
    let Some(result) = app
        .services
        .workflow
        .imports
        .get_import_by_id(import_id)
        .await?
        .filter(|record| record.status == ImportStatus::Completed)
        .and_then(|record| {
            scryer_codec::json::from_str::<ImportResult>(record.result_json.as_deref()?).ok()
        })
        .filter(|result| result.decision == ImportDecision::Imported)
    else {
        return Ok(None);
    };
    let (Some(title_id), Some(placed)) = (result.title_id, result.dest_path) else {
        return Ok(None);
    };
    let cataloged = app
        .services
        .library
        .media_files
        .get_media_file_summary_by_path(&placed)
        .await?
        .is_some_and(|file| file.title_id == title_id);
    if !cataloged {
        return Ok(None);
    }
    app.services.catalog.titles.get_by_id(&title_id).await
}

/// Whether an import of a disc download, given its stored status and result,
/// ended its own copy without a file for the movie that the stored result
/// `placed` placed. Such an import has no more use for the download. One
/// that runs, waits for a copy, is completed, or is for another movie does.
pub fn ended_disc_copy_for_same_title(
    status: &str,
    result_json: Option<&str>,
    placed: &str,
) -> bool {
    #[derive(serde::Deserialize)]
    struct Titled {
        title_id: Option<String>,
    }
    let title = |json: &str| {
        scryer_codec::json::from_str::<Titled>(json)
            .ok()
            .and_then(|result| result.title_id)
    };
    let Some(result) = result_json else {
        return false;
    };
    ImportStatus::parse(status)
        .is_some_and(|status| !status.is_active() && status != ImportStatus::Completed)
        && recorded_disc_copy_end(result).is_some()
        && !result_waits_for_disc_copy(result)
        && title(result).is_some_and(|ended| title(placed).as_deref() == Some(&ended))
}

/// The tracked-state reason a disc download's row is recorded imported
/// under once its import placed the copied title.
pub(crate) const DISC_IMPORT_PLACED_TRACKED_STATE_REASON: &str = "disc_import_placed";

/// The import's word for a disc title whose movie already holds the file
/// this download placed.
const DISC_TITLE_ALREADY_PLACED_MESSAGE: &str = "This download already placed a file for this movie, so the title copied from its disc was not imported. The file in the library was kept.";

/// Whether the import judged that the movie already holds a file this
/// download placed.
fn placed_by_this_download(result: &ImportResult) -> bool {
    result.skip_reason == Some(scryer_domain::ImportSkipReason::AlreadyImported)
        && result
            .reason_code
            .as_deref()
            .and_then(crate::ImportReason::parse)
            == Some(crate::ImportReason::IncumbentPlacedByThisDownload)
}

/// How [`settle_placed_disc_download`] tells the tracked row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SettleRow {
    /// Wait for the tracked-download service's answer.
    Now,
    /// Ask without waiting, for a caller that may run before that service
    /// does, as the settling of a job that died with Scryer can.
    Later,
}

/// Record the disc download of the placed import `import_id` as imported:
/// durably, so a restart restores the row imported, then on the tracked row.
/// While the import's mark holds the download, no cleanup removes or changes
/// it, so its row ends with nothing left to do. A failure is logged; the
/// import's own recovery asks again.
pub(crate) async fn settle_placed_disc_download(app: &AppUseCase, import_id: &str, how: SettleRow) {
    let imports = &app.services.workflow.imports;
    let record = match imports.get_import_by_id(import_id).await {
        Ok(Some(record)) => record,
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(import_id, error = %error, "could not read a placed disc import to settle its download");
            return;
        }
    };
    let locator = ClientJobLocator::new(
        record.source_client_id.as_deref(),
        &record.source_system,
        &record.source_ref,
    );
    let canonical_download_id = match imports.canonical_download_id_for_import(import_id).await {
        Ok(id) => id,
        Err(error) => {
            tracing::warn!(import_id, error = %error, "could not read a placed disc import's download");
            None
        }
    };
    // Without the import's canonical id the store finds the download by
    // its client entry's live binding.
    if let Err(error) = app
        .services
        .workflow
        .download_submissions
        .record_identity_tracked_state_for_download(
            canonical_download_id.as_ref(),
            &crate::DownloadSubmissionIdentity::default(),
            Some(&locator),
            scryer_domain::TrackedDownloadState::Imported.as_str(),
            Some(DISC_IMPORT_PLACED_TRACKED_STATE_REASON),
            None,
        )
        .await
    {
        tracing::warn!(import_id, error = %error, "could not record a placed disc import's download as imported");
    }
    app.runtime
        .acquisition
        .invalidate_download_registry_observations();
    let Some(handle) = app.runtime.acquisition.tracked_download_handle.clone() else {
        return;
    };
    let completed_at = Utc::now();
    let mark = async move {
        if let Err(error) = handle
            .mark_imported_if_awaiting_import_for_download(
                locator,
                canonical_download_id,
                completed_at,
                true,
            )
            .await
        {
            tracing::warn!(error = %error, "could not mark a placed disc import's download imported");
        }
    };
    match how {
        SettleRow::Now => mark.await,
        SettleRow::Later => {
            tokio::spawn(mark);
        }
    }
}

/// The import's word for a disc copy that ended without its file.
const DISC_COPY_ENDED_MESSAGE: &str = "This download is a disc folder. Its film's copy ended before the movie file was made, so nothing was imported. Use Manual Import to copy it again or pick another title.";

/// A disc job that ended without placing its title, and the import it copied
/// for.
#[derive(Debug, Clone)]
pub(crate) struct EndedDiscCopy {
    pub import_id: String,
    /// The disc title the copy was of.
    pub disc_title_id: String,
    pub end: scryer_domain::DiscCopyEnd,
}

/// Settle the imports whose disc copies ended without placing their titles.
///
/// An import that still waits for the copy (its copy queued, or another
/// title refused while it ran), or that an earlier end of the same job
/// settled, now says the copy ended, with the job's end beside the code.
/// Anything else is left as it is: an import the copy placed, one the
/// import judged and recorded itself, or one a later attempt rewrote. The
/// import stays held as it was before the copy: its status, the download's
/// sources and the release's standing do not change. One read and one write
/// for all of them. Runs under the transcode queue's lock, as every write of
/// a wait does, so the two never cross.
pub(crate) async fn settle_ended_disc_copies(
    app: &AppUseCase,
    ended: &[EndedDiscCopy],
) -> AppResult<()> {
    if ended.is_empty() {
        return Ok(());
    }
    let ids: Vec<String> = ended.iter().map(|copy| copy.import_id.clone()).collect();
    let records = app
        .services
        .workflow
        .imports
        .get_imports_by_ids(&ids)
        .await?;
    end_disc_titles(app, ended).await;
    for record in &records {
        if record.import_type == ImportType::OpticalDisc {
            finish_optical_import(app, &record.id).await;
        }
    }
    let ends: std::collections::HashMap<&str, &scryer_domain::DiscCopyEnd> = ended
        .iter()
        .map(|copy| (copy.import_id.as_str(), &copy.end))
        .collect();
    let updates: Vec<crate::ImportStatusUpdate> = records
        .iter()
        .filter(|record| record.status != ImportStatus::Completed)
        .filter_map(|record| {
            let end = ends.get(record.id.as_str())?;
            let result_json = ended_disc_copy_result(
                record.import_type,
                record.result_json.as_deref()?,
                Some(end),
            )?;
            Some(crate::ImportStatusUpdate {
                import_id: record.id.clone(),
                status: record.status,
                result_json: Some(result_json),
                keep_completed: true,
            })
        })
        .collect();
    if updates.is_empty() {
        return Ok(());
    }
    for update in &updates {
        tracing::info!(
            import_id = %update.import_id,
            "a disc copy ended without its file; the import is held for review"
        );
    }
    app.update_import_statuses_and_notify(updates).await
}

/// The titles whose copies ended without a file end with them: cancelled
/// for a cancel, held for their disc to be read again when its worker lost
/// its copy, failed with the job's reason otherwise. A title another job
/// runs now is left as it is.
async fn end_disc_titles(app: &AppUseCase, ended: &[EndedDiscCopy]) {
    let at = Utc::now();
    let changes: Vec<DiscImportTitleChange> = ended
        .iter()
        .map(|copy| {
            let cancelled = copy.end.state == scryer_domain::DiscCopyEndState::Cancelled;
            let lost = copy
                .end
                .reason_code
                .as_deref()
                .and_then(crate::transcoding::jobs::refusal::JobReason::parse)
                .and_then(crate::transcoding::jobs::refusal::JobReason::lost_copy)
                .filter(|_| !cancelled);
            // A failed title always says something of why.
            let reason_code = copy.end.reason_code.clone().or_else(|| {
                (!cancelled).then(|| {
                    crate::optical::OpticalReason::TitleFailed
                        .code()
                        .to_string()
                })
            });
            let (state, reason_code) = match lost {
                Some(lost) => (DiscImportTitleState::Held, Some(lost.code().to_string())),
                None if cancelled => (DiscImportTitleState::Cancelled, reason_code),
                None => (DiscImportTitleState::Failed, reason_code),
            };
            DiscImportTitleChange {
                import_id: copy.import_id.clone(),
                disc_title_id: copy.disc_title_id.clone(),
                from: vec![DiscImportTitleState::Pending, DiscImportTitleState::Running],
                state,
                job_id: Some(copy.end.job_id.clone()),
                reason_code,
                reason_facts_json: None,
                result_json: None,
                at,
            }
        })
        .collect();
    if let Err(error) = app
        .services
        .workflow
        .imports
        .change_disc_import_titles(&changes)
        .await
    {
        tracing::warn!(titles = changes.len(), error = %error, "could not end disc imports' titles");
    }
}

/// Whether a stored reason waits for the import's disc copy: its copy is
/// queued, or another pick was refused while the copy ran.
fn waits_for_disc_copy(reason_code: Option<&str>) -> bool {
    matches!(
        reason_code.and_then(DiscImportReason::parse),
        Some(DiscImportReason::RemuxQueued | DiscImportReason::OtherTitleQueued)
    )
}

/// Whether a stored reason is settled by `end`: it waits for the copy, or
/// the same job's end settled it before.
fn settles_with(
    reason_code: Option<&str>,
    copy_end: Option<&scryer_domain::DiscCopyEnd>,
    end: Option<&scryer_domain::DiscCopyEnd>,
) -> bool {
    if waits_for_disc_copy(reason_code) {
        return true;
    }
    reason_code.and_then(DiscImportReason::parse) == Some(DiscImportReason::RemuxEnded)
        && copy_end
            .zip(end)
            .is_some_and(|(earlier, end)| earlier.job_id == end.job_id)
}

/// The reasons of a stored result, read without the rest of it: the
/// automatic result's own, and a manual result's per file.
#[derive(serde::Deserialize)]
struct StoredReasons {
    reason_code: Option<String>,
    #[serde(default)]
    file_results: Vec<StoredFileReason>,
}

#[derive(serde::Deserialize)]
struct StoredFileReason {
    reason_code: Option<String>,
}

/// Whether `result_json` says the import waits for its disc copy. Such a
/// write goes through [`AppUseCase::write_disc_import_wait`].
pub(crate) fn result_waits_for_disc_copy(result_json: &str) -> bool {
    scryer_codec::json::from_str::<StoredReasons>(result_json).is_ok_and(|reasons| {
        waits_for_disc_copy(reasons.reason_code.as_deref())
            || reasons
                .file_results
                .iter()
                .any(|file| waits_for_disc_copy(file.reason_code.as_deref()))
    })
}

/// The disc copy's end recorded on a stored result that says it ended.
pub(crate) fn recorded_disc_copy_end(result_json: &str) -> Option<scryer_domain::DiscCopyEnd> {
    #[derive(serde::Deserialize)]
    struct Recorded {
        disc_copy_end: Option<scryer_domain::DiscCopyEnd>,
    }
    scryer_codec::json::from_str::<Recorded>(result_json)
        .ok()?
        .disc_copy_end
}

/// `json`, an import's result, with its wait for the disc copy turned into
/// the copy's end, or `None` when it does not wait for it. `end` is the
/// job's end when it is known.
pub(crate) fn ended_disc_copy_result(
    import_type: ImportType,
    json: &str,
    end: Option<&scryer_domain::DiscCopyEnd>,
) -> Option<String> {
    if import_type == ImportType::ManualImport
        && let Ok(mut result) =
            scryer_codec::json::from_str::<super::ManualImportExecutionResult>(json)
    {
        let earlier = result.disc_copy_end.clone();
        let top = settles_with(result.reason_code.as_deref(), earlier.as_ref(), end);
        let mut any = top;
        for file in &mut result.file_results {
            if settles_with(file.reason_code.as_deref(), earlier.as_ref(), end) {
                file.reason_code = Some(DiscImportReason::RemuxEnded.code().to_string());
                file.error_message = Some(DISC_COPY_ENDED_MESSAGE.to_string());
                any = true;
            }
        }
        if !any {
            return None;
        }
        if top {
            result.reason_code = Some(DiscImportReason::RemuxEnded.code().to_string());
        }
        // A skipped manual import's own sentence is its queued file's: it
        // says the copy ended as that file now does. A failure beside the
        // copy fails the import and keeps that failure's sentence.
        if top || result.status == ImportStatus::Skipped {
            result.error_message = Some(DISC_COPY_ENDED_MESSAGE.to_string());
        }
        result.disc_copy_end = end.cloned();
        return scryer_codec::json::to_string(&result).ok();
    }
    let mut result = scryer_codec::json::from_str::<ImportResult>(json).ok()?;
    if !settles_with(
        result.reason_code.as_deref(),
        result.disc_copy_end.as_ref(),
        end,
    ) {
        return None;
    }
    result.reason_code = Some(DiscImportReason::RemuxEnded.code().to_string());
    result.error_message = Some(DISC_COPY_ENDED_MESSAGE.to_string());
    result.disc_copy_end = end.cloned();
    result.completed_at = Utc::now();
    scryer_codec::json::to_string(&result).ok()
}

/// The word for a pick refused, or held, while another pick of the same
/// download waits for its disc copy.
const DISC_OTHER_TITLE_QUEUED_MESSAGE: &str = "Another title of this download is already being turned into a movie file for this import. This pick was not used: wait for that copy to finish, or cancel it, then pick again.";

/// The word for a pick refused because the download's disc import already
/// placed its movie file.
const DISC_TITLE_ALREADY_PLACED_PICK_MESSAGE: &str = "This download's disc already placed a movie file in the library, so no other title is copied from it. The library file is kept.";

/// Whether a manual pick may be queued over `existing`, an import of the same
/// download, and the refusal when it may not. Decided from the stored import
/// alone, so the queue's own transaction can decide it again where it claims
/// the import, and two picks queued at once cannot both land:
///
/// - an import whose disc copy placed its file is never reopened;
/// - an import that waits for its disc copy, or runs a pick of a disc that
///   copies, takes no other pick until that ends.
///
/// `pick_is_disc` says the new pick maps a file of a disc folder; a
/// running import is then refused before its own copy has started. An
/// import whose copy failed or was cancelled takes a new pick as before.
pub fn disc_pick_refusal(
    status: ImportStatus,
    payload_json: Option<&str>,
    result_json: Option<&str>,
    pick_is_disc: bool,
) -> Option<AppError> {
    let kept = payload_json
        .and_then(|payload| scryer_codec::json::from_str::<serde_json::Value>(payload).ok())
        .is_some_and(|payload| payload[crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY] == true);
    if kept && status == ImportStatus::Completed {
        return Some(AppError::validation_refused(
            DiscImportReason::TitleAlreadyPlaced,
            DISC_TITLE_ALREADY_PLACED_PICK_MESSAGE,
        ));
    }
    let result = result_json
        .and_then(|result| scryer_codec::json::from_str::<serde_json::Value>(result).ok());
    // An active import that asks for reconciliation takes a new pick, as it
    // always has.
    let reconciles = result
        .as_ref()
        .is_some_and(|result| result["requires_reconciliation"] == true);
    if (kept && (status.is_active() || result_json.is_some_and(result_waits_for_disc_copy)))
        || (pick_is_disc && status.is_active() && !reconciles)
    {
        return Some(AppError::validation_refused(
            DiscImportReason::OtherTitleQueued,
            DISC_OTHER_TITLE_QUEUED_MESSAGE,
        ));
    }
    None
}

/// Whether a manual pick payload maps a file of a Blu-ray or DVD folder.
pub fn manual_pick_payload_is_disc(payload_json: &str) -> bool {
    scryer_codec::json::from_str::<ManualImportRequestPayload>(payload_json).is_ok_and(|payload| {
        payload.files.iter().any(|file| {
            let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
            crate::import::disc_folder_pick::disc_folder_root(&path).is_some()
        })
    })
}

/// What an import does with a download whose largest file is a clip of a
/// disc folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DiscStart {
    /// A disc job copies the film's title; the import is held until the job
    /// places it.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    Queued,
    /// The import is held for review; the reason, when there is one.
    Held(Option<DiscHoldReason>),
}

impl DiscStart {
    /// The reason and the sentence the import is held with.
    pub(super) fn hold(&self) -> (Option<DiscHoldReason>, &'static str) {
        match self {
            Self::Queued => (
                Some(DiscImportReason::RemuxQueued.into()),
                "This download is a disc folder. Its film is being copied into one movie file, which this import places when the copy ends.",
            ),
            Self::Held(held @ Some(DiscHoldReason::Disc(DiscImportReason::OtherTitleQueued))) => {
                (*held, DISC_OTHER_TITLE_QUEUED_MESSAGE)
            }
            Self::Held(
                held @ Some(DiscHoldReason::Disc(DiscImportReason::TranscodingDisabled)),
            ) => (
                *held,
                "This download is a disc folder, and transcoding is turned off on this server, so it cannot be turned into a movie file. Automatic import is held; the download is kept.",
            ),
            Self::Held(detail) => (
                *detail,
                "This download is a disc folder, not a single movie file. Automatic import is held; use Manual Import to review it.",
            ),
        }
    }
}

#[cfg(feature = "runtime-media-analysis")]
use crate::import::disc_folder_pick::MAX_DISC_FOLDERS_READ;

/// Starts the copy of the film of the disc folder that holds `clip`, the
/// download's largest file:
/// reads the disc, establishes its film's title and streams, and queues a
/// disc job when `quality_profile_id` names a transcode profile.
///
/// The title is the one `disc_selection` picks, or the disc's own
/// choice. Without a pick, every disc folder among `video_files` is read
/// once, up to [`MAX_DISC_FOLDERS_READ`], and more than one that could hold
/// the film is a hold. With a pick, only the picked clip's folder is read.
/// The chosen folder's clip directory is then listed once. The disc download
/// is only read.
#[allow(clippy::too_many_arguments)]
pub(super) async fn start_disc_import(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    video_files: &[ImportVideoFile],
    clip: &Path,
    disc_selection: Option<&scryer_media_types::DiscSelection>,
    quality_profile_id: &str,
) -> AppResult<DiscStart> {
    let Some(root) = crate::import::disc_folder_pick::disc_folder_root(clip) else {
        // An HD DVD folder.
        return Ok(DiscStart::Held(Some(
            DiscImportReason::FormatUnsupported.into(),
        )));
    };
    // While the host turned transcoding off, no copy is queued and the disc
    // is not read. An import whose copy was queued before keeps waiting for
    // it, as it would with transcoding on.
    if app.transcoding_disabled_by_environment()
        && app.open_disc_import_copy(import_id).await?.is_none()
    {
        return Ok(DiscStart::Held(Some(
            DiscImportReason::TranscodingDisabled.into(),
        )));
    }
    #[cfg(feature = "runtime-media-analysis")]
    {
        let remux = match film_remux(app, title, video_files, disc_selection, root).await {
            Ok(remux) => remux,
            Err(hold) => return Ok(DiscStart::Held(Some(hold))),
        };
        let policy = app
            .services
            .config
            .transcode_profiles
            .list_quality_profile_transcodings()
            .await?
            .into_iter()
            .find(|choice| choice.quality_profile_id == quality_profile_id);
        let Some(policy) = policy else {
            return Ok(DiscStart::Held(Some(
                DiscImportReason::NoRemuxPolicy.into(),
            )));
        };
        let Some(profile) = app
            .services
            .config
            .transcode_profiles
            .get(&policy.transcode_profile_id)
            .await?
        else {
            return Ok(DiscStart::Held(Some(
                DiscImportReason::NoRemuxPolicy.into(),
            )));
        };
        // A 10-bit AV1 or HEVC encode by a software encoder carries Dolby
        // Vision, and a copy keeps it. A profile
        // that encodes with settings no Dolby Vision encoder meets, or that
        // rewrites the file only to convert audio, would lose it.
        if remux.has_dolby_vision()
            && crate::transcoding::jobs::disc::dolby_vision_lost_by(&profile)
        {
            return Ok(DiscStart::Held(Some(
                DiscImportReason::DolbyVisionNeedsRemux.into(),
            )));
        }
        // One disc copy per import. A retry of the pick that copy makes waits
        // for it; any other pick is refused, never answered by a copy of
        // another title.
        let wanted = (remux.root.clone(), remux.title_id.clone());
        let same_copy = |open: Option<(String, String)>| open.map(|open| open == wanted);
        let open = app.open_disc_import_copy(import_id).await?;
        let queued = match same_copy(open) {
            Some(false) => {
                return Ok(DiscStart::Held(Some(
                    DiscImportReason::OtherTitleQueued.into(),
                )));
            }
            Some(true) => Ok(None),
            // The download is kept before its copy can start, and no copy
            // starts without the mark.
            None => match app
                .services
                .workflow
                .imports
                .keep_disc_download(import_id)
                .await
            {
                Err(error) => Err(error),
                Ok(()) => app
                    .queue_disc_import_job(
                        crate::transcoding::jobs::DiscImportJob {
                            import_id: import_id.to_string(),
                            title_id: title.id.clone(),
                            facet: Some(title.facet.clone()),
                            disc: remux,
                            sole_copy: true,
                            delivered: None,
                        },
                        &profile,
                        crate::transcoding::jobs::TranscodeJobOrigin {
                            queued_by: crate::WorkOwner::of(actor).user_id().map(str::to_string),
                            original: Some(policy.original),
                            trigger: crate::JobTriggerSource::QualityProfile,
                            trigger_ref_id: Some(quality_profile_id.to_string()),
                        },
                    )
                    .await
                    .map(|job| Some(job.id)),
            },
        };
        match queued {
            Ok(Some(job_id)) => {
                note_title_running(app, import_id, &wanted.1, Vec::new(), &job_id).await;
            }
            Ok(None) => {}
            // Another start of this import queued its copy meanwhile.
            Err(error) if JobReason::of(&error) == Some(JobReason::AlreadyQueued) => {
                if same_copy(app.open_disc_import_copy(import_id).await?) != Some(true) {
                    return Ok(DiscStart::Held(Some(
                        DiscImportReason::OtherTitleQueued.into(),
                    )));
                }
            }
            // A clip the title plays did not read: the disc cannot be read
            // whole, which may hide the film.
            Err(error) if JobReason::of(&error) == Some(JobReason::SourceUnreadable) => {
                return Ok(DiscStart::Held(Some(
                    DiscImportReason::NavigationIncomplete.into(),
                )));
            }
            Err(error) => return Err(error),
        }
        app.services
            .workflow
            .imports
            .set_archive_processing_pending(import_id, true)
            .await?;
        Ok(DiscStart::Queued)
    }
    #[cfg(not(feature = "runtime-media-analysis"))]
    {
        let _ = (
            app,
            actor,
            title,
            import_id,
            video_files,
            disc_selection,
            quality_profile_id,
            root,
        );
        Ok(DiscStart::Held(None))
    }
}

/// What the disc reader reports for each folder of `roots`, in order: `None`
/// for a folder that holds no disc it understands, or for every folder when
/// the read could not run. All folders are read in one task off the async
/// runtime; the downloads are only read.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) async fn read_disc_folders(
    roots: &[std::path::PathBuf],
) -> Vec<Option<scryer_media_types::DiscMetadata>> {
    #[cfg(test)]
    if let Some(discs) = disc_read_override::read(roots) {
        return discs;
    }
    let read = roots.to_vec();
    tokio::task::spawn_blocking(move || {
        crate::nice_thread();
        read.iter()
            .map(|root| crate::media::disc_folder::probe_blocking(root, Default::default()).disc)
            .collect::<Vec<_>>()
    })
    .await
    .unwrap_or_else(|_| vec![None; roots.len()])
}

/// What TheDiscDB says the film of the disc in `root` is, for `title`: the
/// lookup runs when this assembly has it and the operator turned it on, and
/// its answer counts only when it is for this movie. `None` otherwise, and
/// on an outage, which leaves the disc judged on its own evidence. The disc's
/// `BDMV/STREAM` folder is listed only when the lookup runs.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) async fn disc_lookup_evidence(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    root: &Path,
) -> Option<crate::media::disc_selection::LookedUpTitle> {
    // The port is absent in every assembly that does not wire the production
    // adapter; then the setting is not read either.
    let lookup = app.services.integrations.disc_db_lookup.available()?;
    if !app.thediscdb_lookup_enabled().await.unwrap_or(false) {
        return None;
    }
    let files = stream_folder(root).await?.files;
    disc_lookup_for_files(lookup.as_ref(), title, &files).await
}

#[cfg(feature = "runtime-media-analysis")]
async fn disc_lookup_for_files(
    lookup: &dyn crate::ports::DiscDbLookup,
    title: &scryer_domain::Title,
    files: &[(String, u64)],
) -> Option<crate::media::disc_selection::LookedUpTitle> {
    // TheDiscDB keys Blu-rays by their clips; a DVD's listing has none.
    let has_clips = files.iter().any(|(name, _)| {
        name.rsplit_once('.')
            .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("m2ts"))
    });
    if !has_clips {
        return None;
    }
    let hash = crate::import::thediscdb::content_hash(files);
    // An outage is a miss: the disc is judged on its own evidence.
    let record = lookup.lookup(&hash).await.ok().flatten()?;
    let (tmdb_id, imdb_id) = crate::import::thediscdb::lookup_ids(title);
    crate::import::thediscdb::main_title(&record, tmdb_id, imdb_id)
}

/// The movie's runtime as disc evidence, when Scryer knows one.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) fn title_runtime_seconds(title: &scryer_domain::Title) -> Option<f64> {
    title
        .runtime_minutes
        .filter(|minutes| *minutes > 0)
        .map(|minutes| f64::from(minutes) * 60.0)
}

/// The disc folder's `BDMV/STREAM` or `VIDEO_TS` directory as listed on
/// disk, off the async runtime.
#[cfg(feature = "runtime-media-analysis")]
async fn stream_folder(root: &Path) -> Option<crate::media::disc_folder::StreamFolder> {
    let listed_root = root.to_path_buf();
    tokio::task::spawn_blocking(move || {
        crate::nice_thread();
        crate::media::disc_folder::stream_folder_blocking(&listed_root)
    })
    .await
    .ok()
    .and_then(Result::ok)
    .flatten()
}

/// The copy of the film of the download's disc, or the import reason that
/// holds it.
#[cfg(feature = "runtime-media-analysis")]
async fn film_remux(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    video_files: &[ImportVideoFile],
    picked: Option<&scryer_media_types::DiscSelection>,
    largest_root: &Path,
) -> Result<crate::transcoding::jobs::disc::DiscRemux, DiscHoldReason> {
    use crate::media::disc_selection;
    let picked_title = picked.and_then(|selection| selection.title_id.as_deref());
    let mut roots: Vec<std::path::PathBuf> = vec![largest_root.to_path_buf()];
    if picked.is_none() {
        for video in video_files {
            if let Some(root) = crate::import::disc_folder_pick::disc_folder_root(&video.physical)
                && !roots.iter().any(|known| known == root)
            {
                if roots.len() == MAX_DISC_FOLDERS_READ {
                    return Err(DiscImportReason::TitleUnclear.into());
                }
                roots.push(root.to_path_buf());
            }
        }
    }
    // A disc that cannot be read may be the film.
    let discs = read_disc_folders(&roots)
        .await
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .ok_or(DiscImportReason::NavigationIncomplete)?;
    let mut films = discs
        .iter()
        .zip(&roots)
        .filter(|(disc, _)| disc_selection::could_hold_film(disc));
    let (disc, root) = match (films.next(), films.next()) {
        (Some(_), Some(_)) => return Err(DiscImportReason::TitleUnclear.into()),
        (Some(film), None) => film,
        // No disc holds a film; the largest clip's disc says why.
        (None, _) => (&discs[0], &roots[0]),
    };

    let folder = stream_folder(root)
        .await
        .ok_or(DiscImportReason::NavigationIncomplete)?;
    let looked_up = match app.services.integrations.disc_db_lookup.available() {
        // The port is absent in every assembly that does not wire the
        // production adapter; then the setting is not read either.
        Some(lookup)
            if picked_title.is_none() && app.thediscdb_lookup_enabled().await.unwrap_or(false) =>
        {
            disc_lookup_for_files(lookup.as_ref(), title, &folder.files).await
        }
        _ => None,
    };
    let evidence = disc_selection::DiscEvidence {
        runtime_seconds: title_runtime_seconds(title),
        lookup: looked_up.as_ref(),
    };
    let choice =
        disc_selection::film_title(disc, &evidence, picked_title).map_err(|hold| hold.reason)?;
    disc_selection::remux(
        disc,
        &choice,
        crate::stored_paths::path_to_stored_string(root),
        &folder.dir,
        &folder.files,
    )
    .map_err(|hold| hold.reason)
}

/// The download and release a disc import came from, as its record keeps
/// them.
struct DiscImportSource {
    completed: CompletedDownload,
    release_evidence: ReleaseEvidence,
    operator_initiated: bool,
}

async fn disc_import_source(
    app: &AppUseCase,
    record: &scryer_domain::ImportRecord,
) -> AppResult<DiscImportSource> {
    let unavailable = || {
        AppError::validation_refused(
            crate::ImportReason::SourceUnavailable,
            "the disc import's download is no longer known",
        )
    };
    if record.import_type == ImportType::ManualImport {
        let payload: ManualImportRequestPayload =
            scryer_codec::json::from_str(&record.payload_json).map_err(|_| unavailable())?;
        let release_evidence = payload.release_evidence.clone().ok_or_else(unavailable)?;
        let identity = ClientJobLocator::new(
            payload.client_id.as_deref(),
            &payload.client_type,
            &payload.download_client_item_id,
        );
        let completed = resolve_live_manual_import_source(app, &identity).await?;
        crate::import::source::ImportSource::of(&completed).ensure_readable()?;
        return Ok(DiscImportSource {
            completed,
            release_evidence,
            operator_initiated: true,
        });
    }
    match scryer_codec::json::from_str::<StoredCompletedImportRequestPayload>(&record.payload_json)
    {
        Ok(StoredCompletedImportRequestPayload::Current(payload)) => {
            let operator_initiated = payload.release_evidence.purpose().is_manual_replacement();
            Ok(DiscImportSource {
                completed: payload.completed,
                release_evidence: payload.release_evidence,
                operator_initiated,
            })
        }
        _ => Err(unavailable()),
    }
}

/// What the disc reader reports for each disc folder, in place of reading
/// it, for the import tests on this thread.
#[cfg(all(test, feature = "runtime-media-analysis"))]
pub(crate) mod disc_read_override {
    use scryer_media_types::DiscMetadata;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    #[derive(Default)]
    struct Installed {
        discs: HashMap<PathBuf, DiscMetadata>,
        reads: Vec<PathBuf>,
    }

    thread_local! {
        static INSTALLED: RefCell<Option<Installed>> = const { RefCell::new(None) };
    }

    /// Report `discs`, by folder, for reads on this thread; a folder not
    /// named reads as no disc.
    #[must_use = "the override is cleared when the guard drops"]
    pub(crate) fn install(
        discs: impl IntoIterator<Item = (PathBuf, DiscMetadata)>,
    ) -> DiscReadOverrideGuard {
        INSTALLED.with(|slot| {
            *slot.borrow_mut() = Some(Installed {
                discs: discs.into_iter().collect(),
                reads: Vec::new(),
            });
        });
        DiscReadOverrideGuard
    }

    /// The folders read since the override was installed, in order.
    pub(crate) fn reads() -> Vec<PathBuf> {
        INSTALLED.with(|slot| {
            slot.borrow()
                .as_ref()
                .map(|installed| installed.reads.clone())
                .unwrap_or_default()
        })
    }

    pub(super) fn read(roots: &[PathBuf]) -> Option<Vec<Option<DiscMetadata>>> {
        INSTALLED.with(|slot| {
            let mut slot = slot.borrow_mut();
            let installed = slot.as_mut()?;
            installed.reads.extend(roots.iter().cloned());
            Some(
                roots
                    .iter()
                    .map(|root: &PathBuf| installed.discs.get(Path::new(root)).cloned())
                    .collect(),
            )
        })
    }

    pub(crate) struct DiscReadOverrideGuard;

    impl Drop for DiscReadOverrideGuard {
        fn drop(&mut self) {
            INSTALLED.with(|slot| slot.borrow_mut().take());
        }
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod ended_copy_tests {
    use super::*;

    const QUEUED: &str = "This download is a disc folder. Its film is being copied into one movie file, which this import places when the copy ends.";

    /// A manual import result as the pick stores it: its own sentence is the
    /// queued file's, beside a second file result when `failure` names one.
    fn manual_result(status: &str, top_message: &str, failure: Option<&str>) -> String {
        let mut files = vec![serde_json::json!({
            "file_path": "/synthetic/Quillon.2026.1080p.BluRay-SYNTH/BDMV/STREAM/00010.m2ts",
            "episode_id": null, "episode_ids": [], "series_movie_link_id": null,
            "success": false, "skipped": false, "dest_path": null,
            "error_code": null, "error_message": QUEUED,
            "reason_code": crate::error_reasons::disc::DiscImportReason::RemuxQueued.code(),
        })];
        if let Some(failure) = failure {
            files.push(serde_json::json!({
                "file_path": "/synthetic/Quillon.2026.1080p.BluRay-SYNTH/other.mkv",
                "episode_id": null, "episode_ids": [], "series_movie_link_id": null,
                "success": false, "skipped": false, "dest_path": null,
                "error_code": "unknown", "error_message": failure,
            }));
        }
        serde_json::json!({
            "import_id": "import-1", "client_type": "sabnzbd",
            "download_client_item_id": "nzo-1", "title_id": "title-1",
            "status": status, "error_code": null, "error_message": top_message,
            "requires_reconciliation": false, "retry_attempts": 0, "next_retry_at": null,
            "file_results": files, "completed_at": "2026-12-15T09:27:42Z",
        })
        .to_string()
    }

    fn end() -> scryer_domain::DiscCopyEnd {
        scryer_domain::DiscCopyEnd {
            job_id: "job-1".to_string(),
            state: scryer_domain::DiscCopyEndState::Cancelled,
            reason_code: None,
        }
    }

    /// A cancelled copy of a picked title: the manual import's own sentence
    /// stops saying the film is being copied, as its file's does.
    #[test]
    fn a_skipped_manual_import_says_its_copy_ended() {
        let json = ended_disc_copy_result(
            ImportType::ManualImport,
            &manual_result("skipped", QUEUED, None),
            Some(&end()),
        )
        .expect("the import waited for the copy");
        let ended: super::super::ManualImportExecutionResult =
            scryer_codec::json::from_str(&json).expect("a manual result");
        assert_eq!(ended.status, ImportStatus::Skipped);
        assert_eq!(
            ended.file_results[0].reason_code.as_deref(),
            Some(crate::error_reasons::disc::DiscImportReason::RemuxEnded.code())
        );
        assert_eq!(
            ended.error_message.as_deref(),
            Some(DISC_COPY_ENDED_MESSAGE)
        );
        assert_eq!(ended.disc_copy_end, Some(end()));
    }

    /// A failure beside the copy failed the import: its sentence stays.
    #[test]
    fn a_failed_manual_import_keeps_its_failure_sentence() {
        let failure = "the other file could not be read";
        let json = ended_disc_copy_result(
            ImportType::ManualImport,
            &manual_result("failed", failure, Some(failure)),
            Some(&end()),
        )
        .expect("the import waited for the copy");
        let ended: super::super::ManualImportExecutionResult =
            scryer_codec::json::from_str(&json).expect("a manual result");
        assert_eq!(ended.error_message.as_deref(), Some(failure));
        assert_eq!(
            ended.file_results[0].error_message.as_deref(),
            Some(DISC_COPY_ENDED_MESSAGE)
        );
    }

    /// Each way a disc import starts holds it with its own code and
    /// sentence; another title already copying is not worded as a disc held
    /// for review.
    #[test]
    fn each_disc_start_is_held_with_its_own_code_and_sentence() {
        let (code, queued) = DiscStart::Queued.hold();
        assert_eq!(code, Some(DiscImportReason::RemuxQueued.into()));
        assert_eq!(queued, QUEUED);
        let (code, other) = DiscStart::Held(Some(DiscImportReason::OtherTitleQueued.into())).hold();
        assert_eq!(code, Some(DiscImportReason::OtherTitleQueued.into()));
        let (code, unclear) = DiscStart::Held(Some(DiscImportReason::TitleUnclear.into())).hold();
        assert_eq!(code, Some(DiscImportReason::TitleUnclear.into()));
        let (code, plain) = DiscStart::Held(None).hold();
        assert_eq!(code, None);
        assert_eq!(unclear, plain);
        assert_ne!(other, plain);
        assert_ne!(other, queued);
    }
}

/// The record of a disc read from a worker's drive, as its payload keeps it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct OpticalImportPayload {
    pub optical_import_id: String,
    pub worker_id: String,
    /// The library title the disc is for.
    pub title_id: String,
    pub facet: scryer_domain::MediaFacet,
    pub quality_profile_id: String,
    /// The disc's type, when its navigation named one.
    #[serde(with = "payload_disc_type")]
    pub disc_type: Option<OpticalDiscType>,
}

/// A record keeps the disc's type as its code, and an empty string for a
/// disc with none.
mod payload_disc_type {
    use super::OpticalDiscType;
    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(
        disc_type: &Option<OpticalDiscType>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(disc_type.map(OpticalDiscType::as_str).unwrap_or_default())
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<OpticalDiscType>, D::Error> {
        let code = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
        Ok(OpticalDiscType::parse(&code))
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod payload_tests {
    use super::*;

    /// A record reads as it was written before its fields were typed, and is
    /// written the same.
    #[test]
    fn a_disc_imports_payload_keeps_its_stored_form() {
        let stored = |facet: &str, disc_type: &str| {
            format!(
                r#"{{"optical_import_id":"optical-1","worker_id":"worker-1","title_id":"title-1","facet":"{facet}","quality_profile_id":"profile-1","disc_type":"{disc_type}"}}"#
            )
        };
        use scryer_domain::MediaFacet;
        for (facet, facet_code) in [
            (MediaFacet::Movie, "movie"),
            (MediaFacet::Series, "series"),
            (MediaFacet::Anime, "anime"),
        ] {
            for (disc_type, type_code) in [
                (Some(OpticalDiscType::BluRay), "blu_ray"),
                (Some(OpticalDiscType::Uhd), "uhd"),
                (Some(OpticalDiscType::Dvd), "dvd"),
                (None, ""),
            ] {
                let json = stored(facet_code, type_code);
                let payload: OpticalImportPayload =
                    scryer_codec::json::from_str(&json).expect("a stored record");
                assert_eq!(payload.facet, facet);
                assert_eq!(payload.disc_type, disc_type);
                assert_eq!(
                    scryer_codec::json::to_string(&payload).expect("a record"),
                    json
                );
            }
        }
        let newer: OpticalImportPayload =
            scryer_codec::json::from_str(&stored("movie", "a_newer_type")).expect("a record");
        assert_eq!(newer.disc_type, None);
    }
}

/// Whether the title `disc_title_id` of the import `import_id` was placed.
pub(crate) async fn disc_title_placed(
    app: &AppUseCase,
    import_id: &str,
    disc_title_id: &str,
) -> AppResult<bool> {
    Ok(app
        .services
        .workflow
        .imports
        .disc_import_titles(import_id)
        .await?
        .iter()
        .any(|title| {
            title.disc_title_id == disc_title_id && title.state == DiscImportTitleState::Placed
        }))
}

/// A release name for a title of a read disc: the film's name and year, a
/// resolution, the disc's source and the first video and audio codecs. It
/// names no group. A copied title takes the resolution its disc's type
/// implies and the copy's codecs, and is a remux. An encoded one is not: it
/// takes what `encoded` measured of the encoder's file, and leaves out what
/// was not.
pub(crate) fn optical_release_name(
    title: &scryer_domain::Title,
    disc_type: Option<OpticalDiscType>,
    disc: Option<&crate::transcoding::jobs::disc::DiscRemux>,
    encoded: Option<&crate::contracts::MediaAnalysisLabels>,
) -> String {
    use crate::transcoding::jobs::disc::{DiscStage, DiscTrackKind};
    let mut parts: Vec<String> = vec![title.name.clone()];
    if let Some(year) = title.year {
        parts.push(year.to_string());
    }
    let (resolution, source) = match disc_type {
        Some(OpticalDiscType::Uhd) => (Some("2160p"), "UHD BluRay"),
        Some(OpticalDiscType::Dvd) => (None, "DVD"),
        Some(OpticalDiscType::BluRay) | None => (Some("1080p"), "BluRay"),
    };
    if disc.is_some_and(|disc| disc.stage == DiscStage::Encode) {
        parts.extend(encoded.and_then(|file| file.resolution.clone()));
        parts.push(source.to_string());
        parts.extend(
            encoded
                .and_then(|file| file.video_codec.as_ref())
                .and_then(crate::media::release_labels::normalize_video_codec_for_release)
                .map(str::to_string),
        );
        parts.extend(encoded.and_then(|file| file.audio_codec.clone()));
    } else {
        parts.extend(resolution.map(str::to_string));
        parts.push(source.to_string());
        parts.push("REMUX".to_string());
        let codec = |kind: DiscTrackKind| {
            disc.and_then(|disc| disc.tracks.iter().find(|track| track.kind == kind))
                .and_then(|track| release_codec(&track.codec_id))
        };
        parts.extend(codec(DiscTrackKind::Video).map(str::to_string));
        parts.extend(codec(DiscTrackKind::Audio).map(str::to_string));
    }
    parts
        .iter()
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join("."))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(".")
}

/// A Matroska codec id as release names spell it; `None` for one they do
/// not name.
fn release_codec(codec_id: &str) -> Option<&'static str> {
    Some(match codec_id {
        "V_MPEGH/ISO/HEVC" => "HEVC",
        "V_MPEG4/ISO/AVC" => "AVC",
        "V_MPEG2" => "MPEG2",
        "V_MS/VFW/FOURCC" => "VC-1",
        "A_TRUEHD" => "TrueHD",
        "A_DTS" => "DTS",
        "A_EAC3" => "DDP",
        "A_AC3" => "DD",
        "A_FLAC" => "FLAC",
        id if id.starts_with("A_PCM") => "LPCM",
        _ => return None,
    })
}

/// Place the copied title `disc_title_id` of the read disc `record`. A
/// title already placed is not placed again. The file goes in as an
/// operator's import: no download stands behind it, so nothing of the disc
/// enters download settlement, original removal or cleanup; the disc folder
/// stays Scryer's until every chosen title has ended.
async fn complete_optical_title(
    app: &AppUseCase,
    record: &crate::ImportRecord,
    disc_title_id: &str,
    output: &Path,
    disc: Option<&crate::transcoding::jobs::disc::DiscRemux>,
    encoded: Option<&crate::contracts::MediaAnalysisLabels>,
) -> AppResult<DiscImportPlacement> {
    let import_id = record.id.as_str();
    if disc_title_placed(app, import_id, disc_title_id).await? {
        return Ok(DiscImportPlacement::Placed { released: false });
    }
    let payload: OpticalImportPayload = scryer_codec::json::from_str(&record.payload_json)
        .map_err(|error| {
            AppError::Repository(format!("reading an optical import's record: {error}"))
        })?;
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&payload.title_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::CatalogReason::TitleNotFound,
                format!("title {}", payload.title_id),
            )
        })?;
    // The disc folder the read assembled, in the scratch in use now.
    let folder_root = app
        .transcode_scratch()
        .and_then(|scratch| {
            crate::optical::folder::tree_folder(scratch, &payload.optical_import_id)
        })
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::optical::refusal::OpticalReason::ReadIncomplete,
                "The optical import has no folder in the transcode scratch.",
            )
        })?;
    let release_name = optical_release_name(&title, payload.disc_type, disc, encoded);
    let release_evidence = ReleaseEvidence::OpticalDisc {
        release_name: release_name.clone(),
        title_id: title.id.clone(),
        facet: payload.facet.as_str().to_string(),
        profile_slot: scryer_domain::ProfileSlot::default(),
    };
    let completed = CompletedDownload {
        client_type: crate::optical::OPTICAL_SOURCE_SYSTEM.to_string(),
        client_id: payload.worker_id.clone(),
        download_client_item_id: payload.optical_import_id.clone(),
        download_id: None,
        name: release_name.clone(),
        release_name: Some(release_name.clone()),
        dest_dir: crate::stored_paths::path_to_stored_string(&folder_root),
        category: None,
        size_bytes: None,
        completed_at: Some(Utc::now()),
        parameters: Vec::new(),
        posted_file_names: Vec::new(),
        subtitle_paths: Vec::new(),
        client_job_protocol: None,
        output_share: None,
        dest_dir_origin: scryer_domain::DestDirOrigin::Client,
        content: scryer_domain::DownloadContent::Own,
    };
    let ended = |reason: OpticalReason| {
        DiscImportPlacement::NotPlaced(Box::new(ImportResult {
            decision: ImportDecision::Failed,
            reason_code: Some(reason.code().to_string()),
            error_message: Some("The optical import has ended.".to_string()),
            title_id: Some(title.id.clone()),
            ..base_completed_import_result(import_id, &completed, &release_evidence, Utc::now())
        }))
    };
    // The placement starts under the import's lock, from an open import,
    // and runs outside it: a cancel closes the import at once and stops
    // the copy, and waits only for this placement to stop or land.
    let locks = &app.runtime.imports.optical_import_locks;
    let _placement = {
        let _titles = locks.lock(&payload.optical_import_id).await;
        if optical_import_state(app, &payload.optical_import_id).await?
            != Some(scryer_domain::OpticalImportState::Open)
        {
            return Ok(ended(OpticalReason::ImportEnded));
        }
        locks.begin_placement(&payload.optical_import_id)
    };
    let _location_guard = app
        .acquire_location_title_mutation(
            &crate::location::ownership_guard::COMPLETED_IMPORT_ENTRY,
            &title.id,
        )
        .await?;
    let actor = crate::identity::scryer_caller();
    let started_at = Utc::now();
    let result = if !crate::facet_definition(&title.facet).has_episodes {
        let video = ImportVideoFile::working_file(
            output.to_path_buf(),
            Some(format!("{release_name}.mkv")),
        );
        Box::pin(import_movie_download(
            app,
            &actor,
            &title,
            import_id,
            &completed,
            &release_evidence,
            std::slice::from_ref(&video),
            started_at,
            crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck,
        ))
        .await
    } else {
        Box::pin(place_optical_episodes(
            app,
            &actor,
            &title,
            import_id,
            disc_title_id,
            &completed,
            &release_evidence,
            output,
            started_at,
        ))
        .await
    };
    if !matches!(&result, Ok(result) if result.decision == ImportDecision::Imported)
        && optical_import_state(app, &payload.optical_import_id).await?
            == Some(scryer_domain::OpticalImportState::Cancelled)
    {
        // The cancel stopped this placement before its file landed: the
        // title ends cancelled with the rest of the import's.
        note_title_cancelled(app, import_id, disc_title_id).await;
        return Ok(ended(OpticalReason::ImportCancelled));
    }
    let result = match result {
        Ok(result) => result,
        Err(error) if crate::transcoding::jobs::placement_error_may_pass(&error) => {
            return Err(error);
        }
        Err(error) => {
            let failed = ImportResult {
                decision: ImportDecision::Failed,
                skip_reason: super::completed_import_error_skip_reason(&error),
                error_message: Some(error.to_string()),
                reason_code: error.reason().map(str::to_string),
                title_id: Some(title.id.clone()),
                ..base_completed_import_result(import_id, &completed, &release_evidence, started_at)
            };
            return Ok(DiscImportPlacement::NotPlaced(Box::new(failed)));
        }
    };
    if result.decision != ImportDecision::Imported
        && !library_already_holds(app, &title.id, &result).await?
    {
        return Ok(DiscImportPlacement::NotPlaced(Box::new(result)));
    }
    note_title_placed(app, import_id, disc_title_id, &result).await;
    finish_optical_import(app, import_id).await;
    Ok(DiscImportPlacement::Placed { released: false })
}

/// Whether the import left the library as it is because the title `title_id`
/// already holds this copy: the result names the file, and the catalog lists
/// it for the title. Nothing is left to place, so the disc's title is done.
async fn library_already_holds(
    app: &AppUseCase,
    title_id: &str,
    result: &ImportResult,
) -> AppResult<bool> {
    let (
        ImportDecision::Skipped,
        Some(scryer_domain::ImportSkipReason::AlreadyImported),
        Some(held),
    ) = (&result.decision, &result.skip_reason, &result.dest_path)
    else {
        return Ok(false);
    };
    Ok(app
        .services
        .library
        .media_files
        .get_media_file_by_path(held)
        .await?
        .is_some_and(|file| file.title_id == title_id))
}

/// Place the copied title `disc_title_id` of a series disc as the episodes
/// the operator assigned it, one file for all of them, through the same
/// episode import an operator's manual mapping uses. An episode with no
/// file gets it as its file. An episode's file of the same quality profile
/// is replaced as that import replaces it: the old file is recycled only
/// once the new one is in place, and the new one takes its role.
#[expect(
    clippy::too_many_arguments,
    reason = "the placement keeps the disc's completion and release evidence apart"
)]
async fn place_optical_episodes(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    disc_title_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    output: &Path,
    started_at: chrono::DateTime<Utc>,
) -> AppResult<ImportResult> {
    use super::EpisodeImportOutcome;
    let failed = |reason: OpticalReason, message: &str| ImportResult {
        decision: ImportDecision::Failed,
        reason_code: Some(reason.code().to_string()),
        error_message: Some(message.to_string()),
        title_id: Some(title.id.clone()),
        ..base_completed_import_result(import_id, completed, release_evidence, started_at)
    };
    let episode_ids = app
        .services
        .workflow
        .imports
        .disc_import_titles(import_id)
        .await?
        .into_iter()
        .find(|row| row.disc_title_id == disc_title_id)
        .map(|row| row.episode_ids)
        .unwrap_or_default();
    if episode_ids.is_empty() {
        return Ok(failed(
            OpticalReason::EpisodesRequired,
            "The disc title carries no episodes.",
        ));
    }
    let mut episodes = app
        .services
        .catalog
        .shows
        .get_episodes_by_ids(&episode_ids)
        .await?;
    // The assignment's own order, which names the file.
    episodes.sort_by_key(|episode| episode_ids.iter().position(|id| *id == episode.id));
    if episodes.len() != episode_ids.len()
        || episodes.iter().any(|episode| episode.title_id != title.id)
    {
        return Ok(failed(
            OpticalReason::EpisodeNotInTitle,
            "An assigned episode is no longer one of the title's.",
        ));
    }
    let seasons: std::collections::HashSet<&str> = episodes
        .iter()
        .map(|episode| episode.season_number.as_deref().unwrap_or_default().trim())
        .collect();
    if seasons.len() > 1 {
        return Ok(failed(
            OpticalReason::EpisodeSeasonsMixed,
            "The title's episodes are in different seasons.",
        ));
    }
    let first = episodes[0].clone();
    let naming = app.title_for_naming(title).await;
    let super::ImportPathSettings {
        media_root,
        rename_enabled,
        rename_template,
        folder_template,
        season_folder_template,
        specials_folder_template,
    } = super::resolve_import_paths(app, &naming).await?;
    let folder = super::effective_title_folder_path(&media_root, &naming, &folder_template, None);
    super::ensure_import_title_folder_available(app, &naming, &folder).await?;
    let profile_slot = release_evidence.profile_slot().clone();
    let quality_profile =
        super::resolve_import_quality_profile(app, &naming, &profile_slot).await?;
    let placed_files =
        super::DownloadPlacedFiles::load_for_manual_import(app, import_id, Some(completed)).await?;
    let bad_files = crate::post_download_gate::TitleBadFiles::for_title(&naming.id);
    let parsed = super::build_augmented_episode_import_metadata_for_title(
        output,
        release_evidence,
        &naming,
        false,
    );
    let season: u32 = first
        .season_number
        .as_deref()
        .and_then(|season| season.trim().parse().ok())
        .unwrap_or(1);
    let number = first.episode_number.clone().unwrap_or_default();
    let outcome = super::execute_resolved_episode_import(
        app,
        actor,
        &naming,
        import_id,
        Some(completed),
        rename_enabled,
        &rename_template,
        &season_folder_template,
        &specials_folder_template,
        &folder,
        output,
        None,
        &parsed,
        &episodes,
        &episodes,
        season,
        &number,
        first.absolute_number.as_deref(),
        first.title.as_deref(),
        &quality_profile,
        None,
        crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck,
        crate::import_decide::ImportOrigin::OperatorQueued,
        None,
        None,
        false,
        None,
        &placed_files,
        &bad_files,
        &profile_slot,
        false,
        false,
    )
    .await?;
    Ok(match outcome {
        EpisodeImportOutcome::Imported {
            dest_path,
            episode_ids,
            imported_media_file_id,
            reason_code,
            link_type,
            source_cleanup,
            size_bytes,
            ..
        } => {
            super::finalize_deferred_import_source_cleanup(
                app,
                source_cleanup.map(|guard| *guard),
                &crate::stored_paths::stored_path_to_path_buf(&dest_path),
                Some(completed),
            )
            .await?;
            // An additional file is not the episode and gets no sidecar,
            // as with an operator's manual import.
            if reason_code.as_deref() != Some("additional_file") {
                super::write_imported_media_nfo(
                    app,
                    &naming,
                    &crate::stored_paths::stored_path_to_path_buf(&dest_path),
                    imported_media_file_id.as_deref(),
                    super::ImportedSidecar::Episodes(&episodes),
                    None,
                )
                .await;
            }
            ImportResult {
                decision: ImportDecision::Imported,
                title_id: Some(title.id.clone()),
                dest_path: Some(dest_path),
                quality: parsed.quality.clone(),
                episode_ids,
                file_size_bytes: size_bytes,
                link_type,
                reason_code,
                ..base_completed_import_result(import_id, completed, release_evidence, started_at)
            }
        }
        EpisodeImportOutcome::Skipped {
            message,
            reason_code,
            skip_reason,
            episode_ids,
            already_present_destination,
            declared_extent,
            ..
        } => ImportResult {
            decision: ImportDecision::Skipped,
            skip_reason,
            // The library file that already covers every assigned episode.
            dest_path: already_present_destination.map(|present| present.path),
            error_message: Some(message),
            reason_code,
            episode_ids,
            declared_extent,
            title_id: Some(title.id.clone()),
            ..base_completed_import_result(import_id, completed, release_evidence, started_at)
        },
        EpisodeImportOutcome::Ignored {
            message,
            reason_code,
            episode_ids,
        } => ImportResult {
            decision: ImportDecision::Skipped,
            error_message: Some(message),
            reason_code: Some(reason_code),
            episode_ids,
            title_id: Some(title.id.clone()),
            ..base_completed_import_result(import_id, completed, release_evidence, started_at)
        },
        EpisodeImportOutcome::Rejected {
            rejection,
            reason_code,
            episode_ids,
            ..
        } => ImportResult {
            decision: ImportDecision::Failed,
            skip_reason: rejection.skip_reason.clone(),
            error_message: Some(rejection.message.clone()),
            reason_code,
            episode_ids,
            title_id: Some(title.id.clone()),
            ..base_completed_import_result(import_id, completed, release_evidence, started_at)
        },
    })
}

/// A title of the read disc `import_id` changed: announce its optical
/// import, and when every chosen title has ended, close its record:
/// completed when every title was placed, failed otherwise, with how many
/// of each. Every title placed also closes the optical import and removes
/// its folder; a title held or failed keeps both, so it can be tried again.
pub(crate) async fn finish_optical_import(app: &AppUseCase, import_id: &str) {
    let finished = async {
        let imports = &app.services.workflow.imports;
        let titles = imports.disc_import_titles(import_id).await?;
        if titles.is_empty() {
            return Ok::<(), AppError>(());
        }
        let Some(record) = imports.get_import_by_id(import_id).await? else {
            return Ok(());
        };
        if record.import_type != ImportType::OpticalDisc {
            return Ok(());
        }
        if !titles.iter().all(|title| title.state.is_ended()) {
            if let Ok(payload) =
                scryer_codec::json::from_str::<OpticalImportPayload>(&record.payload_json)
            {
                app.announce_optical_import(&payload.optical_import_id)
                    .await;
            }
            return Ok(());
        }
        let placed = titles
            .iter()
            .filter(|title| title.state == DiscImportTitleState::Placed)
            .count();
        let all_placed = placed == titles.len();
        let summary = serde_json::json!({
            "placedTitles": placed,
            "endedTitles": titles.len(),
        })
        .to_string();
        let status = if all_placed {
            ImportStatus::Completed
        } else {
            ImportStatus::Failed
        };
        if record.status != status {
            imports
                .update_import_status(import_id, status, Some(summary))
                .await?;
            app.refresh_import_record_queue_snapshot(import_id).await;
            let _ = app.runtime.events.import_history_broadcast.send(());
        }
        let payload: OpticalImportPayload = scryer_codec::json::from_str(&record.payload_json)
            .map_err(|error| {
                AppError::Repository(format!("reading an optical import's record: {error}"))
            })?;
        let optical_id = payload.optical_import_id;
        if all_placed
            && imports
                .complete_optical_import(&optical_id, Utc::now())
                .await?
        {
            app.remove_optical_folder(&optical_id).await;
        }
        app.announce_optical_import(&optical_id).await;
        Ok(())
    }
    .await;
    if let Err(error) = finished {
        tracing::warn!(import_id, error = %error, "could not close a read disc's import");
    }
}
