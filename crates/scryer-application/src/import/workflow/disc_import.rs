//! A disc import's copied title goes into the library through the import it
//! came from, as any downloaded movie file does. The disc download itself is
//! only ever read.

use super::{
    ImportVideoFile, ManualImportRequestPayload, ReleaseEvidence,
    StoredCompletedImportRequestPayload, base_completed_import_result, import_movie_download,
    resolve_live_manual_import_source,
};
use crate::{AppError, AppResult, AppUseCase, ClientJobLocator};
use chrono::Utc;
use scryer_domain::{
    CompletedDownload, ImportDecision, ImportResult, ImportStatus, ImportType, User,
};
use std::path::Path;

/// What placing a disc import's title came to.
#[derive(Debug)]
pub(crate) enum DiscImportPlacement {
    /// The import placed the title.
    Placed,
    /// The import had placed it already, before Scryer stopped.
    AlreadyPlaced,
    /// The import judged the title and did not place it; its result says why.
    NotPlaced(Box<ImportResult>),
}

/// Place the copied title `output` of the disc import `import_id` in the
/// title `title_id`. The file is Scryer's own, in its scratch, and is moved
/// into the library. The download keeps its sources: no cleanup removes the
/// disc download because of this import.
pub(crate) async fn complete_disc_import(
    app: &AppUseCase,
    import_id: &str,
    title_id: &str,
    output: &Path,
) -> AppResult<DiscImportPlacement> {
    let imports = &app.services.workflow.imports;
    let record = imports.get_import_by_id(import_id).await?.ok_or_else(|| {
        AppError::not_found_reason(
            crate::error_reasons::import::RESOURCE_NOT_FOUND,
            format!("import {import_id}"),
        )
    })?;
    if record.status == ImportStatus::Completed {
        return Ok(DiscImportPlacement::AlreadyPlaced);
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
                crate::error_reasons::catalog::TITLE_NOT_FOUND,
                format!("title {title_id}"),
            )
        })?;
    imports
        .set_archive_processing_pending(import_id, true)
        .await?;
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
    let actor = User::system_execution_actor();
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
        Err(error) => {
            let failed = ImportResult {
                decision: ImportDecision::Failed,
                skip_reason: super::completed_import_error_skip_reason(&error),
                error_message: Some(error.to_string()),
                reason_code: error.reason().map(str::to_string),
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
                serde_json::to_string(&failed).ok(),
            )
            .await?;
            return Err(error);
        }
    };
    if result.decision != ImportDecision::Imported {
        return Ok(DiscImportPlacement::NotPlaced(Box::new(result)));
    }
    apply_original_choice_to_disc_download(app, import_id).await;
    Ok(DiscImportPlacement::Placed)
}

async fn apply_original_choice_to_disc_download(_app: &AppUseCase, _import_id: &str) {}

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
            crate::error_reasons::import::SOURCE_UNAVAILABLE,
            "the disc import's download is no longer known",
        )
    };
    if record.import_type == ImportType::ManualImport {
        let payload: ManualImportRequestPayload =
            serde_json::from_str(&record.payload_json).map_err(|_| unavailable())?;
        let release_evidence = payload.release_evidence.clone().ok_or_else(unavailable)?;
        let identity = ClientJobLocator::new(
            payload.client_id.as_deref(),
            &payload.client_type,
            &payload.download_client_item_id,
        );
        let completed = resolve_live_manual_import_source(app, &identity).await?;
        return Ok(DiscImportSource {
            completed,
            release_evidence,
            operator_initiated: true,
        });
    }
    match serde_json::from_str::<StoredCompletedImportRequestPayload>(&record.payload_json) {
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
