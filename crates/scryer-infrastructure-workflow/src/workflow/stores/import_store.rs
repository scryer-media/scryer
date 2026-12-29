use super::*;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, ClientJobLocator, DownloadSubmissionIdentity, ImportArtifact,
    ImportArtifactRepository, ImportRepository, ImportStatusUpdate, ManualImportSelection,
    ManualImportSelectionCandidate,
};
use scryer_domain::{ImportRecord, ImportStatus, ImportTransferPhase, ImportType};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

include!("import_retry.rs");

fn import_payload_json(row: &SqlRow) -> AppResult<String> {
    json_text_from_row(row, "payload_json")?
        .ok_or_else(|| AppError::Repository("import preservation metadata is unavailable".into()))
}

pub(super) fn archive_import_has_pending_sources(row: &SqlRow) -> AppResult<bool> {
    payload_text_holds_sources(&import_payload_json(row)?)
}

/// Whether the import's payload says an archive or subtitle delivery of the
/// download is still pending: the hold that waits, as opposed to a disc
/// import's mark that keeps the download for good.
pub(super) fn import_delivery_pending(row: &SqlRow) -> AppResult<bool> {
    let payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(row)?)
        .map_err(|_| AppError::Repository("import preservation metadata is unavailable".into()))?;
    Ok(payload["archive_processing_pending"].as_bool() == Some(true))
}

/// Whether the import holds the download against cleanup for a disc import
/// that placed, or will place, a file copied from it: this one, or another of
/// the client job.
pub(super) fn import_keeps_disc_download(row: &SqlRow) -> AppResult<bool> {
    let payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(row)?)
        .map_err(|_| AppError::Repository("import preservation metadata is unavailable".into()))?;
    Ok(payload_keeps_disc_download(&payload))
}

// Import payloads stay `serde_json::Value` here: the application owns their
// open shape and its readers (`disc_download_held`, `UnsettledLibraryFile`)
// take a `Value`; this store only adds or removes its own marks and must keep
// every other key byte for byte. Decode and encode go through the codec.
fn payload_text_holds_sources(payload: &str) -> AppResult<bool> {
    let payload: serde_json::Value = scryer_codec::json::from_str(payload)
        .map_err(|_| AppError::Repository("import preservation metadata is unavailable".into()))?;
    Ok(payload_holds_sources(&payload))
}

/// Whether an import payload holds its download's sources: an archive or
/// subtitle delivery is pending, or a disc import placed, or will place, a
/// file copied from the download.
fn payload_holds_sources(payload: &serde_json::Value) -> bool {
    payload["archive_processing_pending"].as_bool() == Some(true)
        || payload_keeps_disc_download(payload)
}

fn payload_keeps_disc_download(payload: &serde_json::Value) -> bool {
    scryer_application::disc_download_held(payload)
}

/// The payload of every import of one client job. Not limited: a mark left out
/// would release files it keeps, and a client job has a handful of imports.
pub(super) const CLIENT_JOB_IMPORT_PAYLOADS_SQL: &str = "SELECT payload_json FROM imports
     WHERE COALESCE(source_client_id, '') = {} AND source_system = {} AND source_ref = {}";

/// [`CLIENT_JOB_IMPORT_PAYLOADS_SQL`] with the imports of one download, which
/// may have been recorded under another client entry.
pub(super) const DOWNLOAD_IMPORT_PAYLOADS_SQL: &str = "SELECT payload_json FROM imports
     WHERE (COALESCE(source_client_id, '') = {} AND source_system = {} AND source_ref = {})
        OR canonical_download_id = {}";

/// Identities per import lookup query: far below SQLite's 1000-deep expression
/// limit, and at three parameters per identity below even the legacy 999
/// bound-parameter limit.
const IMPORT_IDENTITY_CHUNK: usize = 200;

#[derive(Clone)]
pub struct ImportStore {
    datastore: StoreDatastore,
}

impl ImportStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

async fn active_binding_download_id(
    datastore: &StoreDatastore,
    locator: &ClientJobLocator,
) -> AppResult<Option<scryer_domain::download_identity::DownloadId>> {
    let row = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT download_id FROM download_client_bindings
         WHERE ended_at IS NULL
           AND native_item_id IS NOT NULL
           AND COALESCE(client_config_id, '') = {}
           AND LOWER(COALESCE(client_type_snapshot, '')) = {}
           AND native_item_id = {}
         ORDER BY created_at, download_id
         LIMIT 1",
        &[
            SqlArg::Text(locator.client_id_or_empty().to_string()),
            SqlArg::Text(locator.client_type.clone()),
            SqlArg::Text(locator.item_id.clone()),
        ],
    )
    .await?;
    row.map(|row| {
        let value = row.text("download_id")?;
        scryer_domain::download_identity::DownloadId::parse(&value).ok_or_else(|| {
            AppError::Repository(format!(
                "invalid canonical download id {value:?} in binding"
            ))
        })
    })
    .transpose()
}

#[path = "disc_import_titles.rs"]
mod disc_import_titles;
#[path = "optical_draft.rs"]
mod optical_draft;
#[path = "optical_early_previews.rs"]
mod optical_early_previews;
#[path = "optical_import.rs"]
mod optical_import;
#[path = "optical_key_files.rs"]
mod optical_key_files;
#[path = "optical_previews.rs"]
mod optical_previews;
#[path = "optical_read_evidence.rs"]
mod optical_read_evidence;

#[async_trait]
impl ImportRepository for ImportStore {
    async fn create_optical_import(&self, row: &scryer_domain::OpticalImport) -> AppResult<bool> {
        optical_import::create(&self.datastore, row).await
    }

    async fn optical_import(&self, id: &str) -> AppResult<Option<scryer_domain::OpticalImport>> {
        optical_import::get(&self.datastore, id).await
    }

    async fn optical_drive_busy(&self, worker_id: &str, drive_id: &str) -> AppResult<bool> {
        optical_import::busy(&self.datastore, worker_id, drive_id).await
    }

    async fn finish_optical_navigation(
        &self,
        row: &scryer_domain::OpticalImport,
    ) -> AppResult<bool> {
        optical_import::finish(&self.datastore, row).await
    }

    async fn end_stale_optical_navigation(
        &self,
        worker_id: Option<&str>,
        running: &std::collections::HashSet<String>,
        code: scryer_application::optical::refusal::OpticalReason,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<scryer_domain::EndedOpticalNavigation>> {
        optical_import::end_stale_navigation(&self.datastore, worker_id, running, code.code(), at)
            .await
    }

    async fn start_optical_title_scan(
        &self,
        id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<scryer_domain::OpticalTitleScanStart> {
        optical_import::start_title_scan(&self.datastore, id, at).await
    }

    async fn finish_optical_title_scan(
        &self,
        id: &str,
        failed: Option<scryer_application::optical::refusal::OpticalReason>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::finish_title_scan(
            &self.datastore,
            id,
            failed.map(|reason| reason.code()),
            at,
        )
        .await
    }

    async fn queue_optical_read(
        &self,
        reservation: &scryer_domain::OpticalReadReservation,
    ) -> AppResult<scryer_domain::OpticalReadQueued> {
        optical_import::queue_read(&self.datastore, reservation).await
    }

    async fn change_optical_read(
        &self,
        change: &scryer_domain::OpticalReadChange,
    ) -> AppResult<bool> {
        optical_import::change_read(&self.datastore, change).await
    }

    async fn note_optical_read_held(
        &self,
        id: &str,
        job_id: &str,
        held_bytes: u64,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::note_read_held(&self.datastore, id, job_id, held_bytes, at).await
    }

    async fn unqueue_optical_read(
        &self,
        id: &str,
        job_id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::unqueue_read(&self.datastore, id, job_id, at).await
    }

    async fn expire_optical_imports(
        &self,
        now: chrono::DateTime<chrono::Utc>,
        code: scryer_application::optical::refusal::OpticalReason,
    ) -> AppResult<Vec<String>> {
        optical_import::expire(&self.datastore, now, code.code()).await
    }

    async fn optical_drafts(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<(String, scryer_domain::OpticalDraft)>> {
        optical_draft::drafts(&self.datastore, ids).await
    }

    async fn optical_import_access(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<scryer_domain::OpticalImportAccess>> {
        optical_draft::access(&self.datastore, ids).await
    }

    async fn save_optical_draft(
        &self,
        id: &str,
        change: &scryer_domain::OpticalDraftChange,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_draft::save(&self.datastore, id, change, at).await
    }

    async fn wait_optical_start(
        &self,
        wait: &scryer_domain::OpticalStartWait,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_draft::wait_start(&self.datastore, wait, at).await
    }

    async fn end_optical_start_wait(
        &self,
        id: &str,
        refused: Option<(
            scryer_application::optical::refusal::OpticalReason,
            Option<String>,
        )>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        let refused = refused.map(|(reason, facts)| (reason.code(), facts));
        optical_draft::end_start_wait(&self.datastore, id, refused, at).await
    }

    async fn optical_starts_waiting(&self) -> AppResult<Vec<(String, String)>> {
        optical_draft::starts_waiting(&self.datastore).await
    }

    async fn optical_imports_in_drives(
        &self,
        discs: &[scryer_domain::OpticalDriveDisc],
    ) -> AppResult<Vec<scryer_domain::OpticalDriveImport>> {
        optical_draft::in_drives(&self.datastore, discs).await
    }

    async fn open_optical_imports_on_drives(
        &self,
        drives: &[(String, String)],
    ) -> AppResult<Vec<scryer_domain::OpticalOpenImportDisc>> {
        optical_draft::open_on_drives(&self.datastore, drives).await
    }

    async fn open_optical_import_of_disc(
        &self,
        worker_id: &str,
        drive_id: &str,
        fingerprint: &str,
        except: &str,
    ) -> AppResult<Option<String>> {
        optical_draft::open_of_disc(&self.datastore, worker_id, drive_id, fingerprint, except).await
    }

    async fn continue_optical_import(
        &self,
        id: &str,
        kept: &str,
        generation: Option<u64>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_draft::give_way(&self.datastore, id, kept, generation, at).await
    }

    async fn optical_reads_without_job(&self) -> AppResult<Vec<String>> {
        optical_import::reads_without_job(&self.datastore).await
    }

    async fn fail_optical_reads_without_job(
        &self,
        ids: &[String],
        code: scryer_application::optical::refusal::OpticalReason,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<String>> {
        optical_import::fail_reads_without_job(&self.datastore, ids, code.code(), at).await
    }

    async fn insert_optical_preview(
        &self,
        preview: &scryer_application::optical::previews::OpticalPreviewRecord,
    ) -> AppResult<()> {
        optical_previews::insert(&self.datastore, preview).await
    }

    async fn change_optical_previews(
        &self,
        changes: &[scryer_application::optical::previews::OpticalPreviewChange],
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<usize> {
        optical_previews::change(&self.datastore, changes, at).await
    }

    async fn delete_optical_preview(&self, job_id: &str) -> AppResult<()> {
        optical_previews::delete(&self.datastore, job_id).await
    }

    async fn delete_optical_previews_of(&self, import_id: &str) -> AppResult<()> {
        optical_previews::delete_of(&self.datastore, import_id).await
    }

    async fn end_open_optical_previews(
        &self,
        code: scryer_application::optical::refusal::OpticalReason,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<scryer_application::optical::previews::OpticalPreviewRecord>> {
        optical_previews::end_open(&self.datastore, code.code(), at).await
    }

    async fn optical_previews(
        &self,
    ) -> AppResult<Vec<scryer_application::optical::previews::OpticalPreviewRecord>> {
        optical_previews::list(&self.datastore).await
    }

    async fn keep_optical_early_preview(
        &self,
        import_id: &str,
        still: &scryer_domain::OpticalEarlyStill,
    ) -> AppResult<bool> {
        optical_early_previews::keep(&self.datastore, import_id, still).await
    }

    async fn end_optical_early_previews(
        &self,
        import_id: &str,
        end: &scryer_domain::OpticalEarlyPreviewsEnd,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        optical_early_previews::end(&self.datastore, import_id, end, at).await
    }

    async fn optical_early_previews(
        &self,
        import_id: &str,
    ) -> AppResult<scryer_domain::OpticalEarlyPreviews> {
        optical_early_previews::of(&self.datastore, import_id).await
    }

    async fn optical_early_preview(
        &self,
        import_id: &str,
        id: scryer_domain::OpticalEarlyStillId,
    ) -> AppResult<Option<scryer_domain::OpticalEarlyStill>> {
        optical_early_previews::one(&self.datastore, import_id, id).await
    }

    async fn delete_optical_early_previews_of(&self, import_id: &str) -> AppResult<()> {
        optical_early_previews::delete_of(&self.datastore, import_id).await
    }

    async fn optical_import_summary(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::OpticalImport>> {
        optical_import::summary(&self.datastore, id).await
    }

    async fn list_optical_imports(
        &self,
        listing: &scryer_domain::OpticalImportListing,
    ) -> AppResult<Vec<scryer_domain::OpticalImport>> {
        optical_import::list(&self.datastore, listing).await
    }

    async fn open_optical_import_on_drive(
        &self,
        worker_id: &str,
        drive_id: &str,
    ) -> AppResult<Option<(String, String, scryer_domain::OpticalReadPhase)>> {
        optical_import::open_on_drive(&self.datastore, worker_id, drive_id).await
    }

    async fn cancel_optical_import(
        &self,
        id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::cancel(&self.datastore, id, at).await
    }

    async fn note_optical_read_report(
        &self,
        job_id: &str,
        report: &scryer_domain::OpticalReadReport,
        delivered: bool,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::note_read_report(&self.datastore, job_id, report, delivered, at).await
    }

    async fn select_optical_reader(
        &self,
        id: &str,
        reader: Option<scryer_domain::OpticalReaderKind>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::select_reader(&self.datastore, id, reader, at).await
    }

    async fn optical_key_files(&self) -> AppResult<Vec<scryer_domain::OpticalKeyFile>> {
        optical_key_files::list(&self.datastore).await
    }

    async fn insert_optical_key_file(
        &self,
        file: &scryer_domain::OpticalKeyFile,
    ) -> AppResult<bool> {
        optical_key_files::insert(&self.datastore, file).await
    }

    async fn delete_optical_key_file(&self, id: &str) -> AppResult<bool> {
        optical_key_files::delete(&self.datastore, id).await
    }

    async fn ready_optical_imports(
        &self,
    ) -> AppResult<Vec<scryer_application::ReadyOpticalImport>> {
        optical_import::ready(&self.datastore).await
    }

    async fn ended_optical_imports_among(&self, ids: &[String]) -> AppResult<Vec<String>> {
        optical_import::ended_among(&self.datastore, ids).await
    }

    async fn disc_import_titles(
        &self,
        import_id: &str,
    ) -> AppResult<Vec<scryer_domain::DiscImportTitle>> {
        disc_import_titles::list(&self.datastore, import_id).await
    }

    async fn insert_disc_import_title(
        &self,
        title: &scryer_domain::DiscImportTitle,
    ) -> AppResult<bool> {
        disc_import_titles::insert(&self.datastore, title).await
    }

    async fn confirm_optical_selection(
        &self,
        optical_id: &str,
        import_id: &str,
        titles: &[scryer_domain::DiscImportTitle],
        answers: Option<&scryer_domain::OpticalAnswersGiven>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        disc_import_titles::confirm_selection(
            &self.datastore,
            optical_id,
            import_id,
            titles,
            answers,
            at,
        )
        .await
    }

    async fn disc_import_title_counts(
        &self,
        import_ids: &[String],
    ) -> AppResult<Vec<scryer_domain::DiscImportTitleCount>> {
        disc_import_titles::count_states(&self.datastore, import_ids).await
    }

    async fn optical_import_of_record(
        &self,
        import_id: &str,
    ) -> AppResult<Option<scryer_application::optical::OpticalImportChanged>> {
        optical_import::of_record(&self.datastore, import_id).await
    }

    async fn answer_optical_import(
        &self,
        optical_id: &str,
        answers: &scryer_domain::OpticalAnswersGiven,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Option<u64>> {
        disc_import_titles::answer(&self.datastore, optical_id, answers, at).await
    }

    async fn return_optical_selection(
        &self,
        optical_id: &str,
        code: scryer_application::optical::refusal::OpticalReason,
        facts_json: Option<String>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        disc_import_titles::return_to_review(
            &self.datastore,
            optical_id,
            code.code(),
            facts_json,
            at,
        )
        .await
    }

    async fn change_disc_import_title(
        &self,
        change: &scryer_domain::DiscImportTitleChange,
    ) -> AppResult<bool> {
        disc_import_titles::change(&self.datastore, change).await
    }

    async fn change_disc_import_titles(
        &self,
        changes: &[scryer_domain::DiscImportTitleChange],
    ) -> AppResult<Vec<bool>> {
        disc_import_titles::change_many(&self.datastore, changes).await
    }

    async fn reset_disc_import_titles(
        &self,
        import_id: &str,
        disc_title_id: Option<&str>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        disc_import_titles::reset(&self.datastore, import_id, disc_title_id, at).await
    }

    async fn accept_unreadable_disc_import_titles(
        &self,
        import_id: &str,
        disc_title_id: Option<&str>,
        accepted_by: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        disc_import_titles::accept_unreadable(
            &self.datastore,
            import_id,
            disc_title_id,
            accepted_by,
            at,
        )
        .await
    }

    async fn note_optical_disc_eject(
        &self,
        id: &str,
        eject: scryer_domain::OpticalDiscEject,
        code: Option<scryer_domain::OpticalEjectCode>,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::note_disc_eject(&self.datastore, id, eject, code, at).await
    }

    async fn note_optical_menu_fetch(
        &self,
        id: &str,
        outcome: scryer_domain::OpticalMenuFetch,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        optical_import::note_menu_fetch(&self.datastore, id, outcome, at).await
    }

    async fn optical_unreadable_files(
        &self,
        optical_id: &str,
    ) -> AppResult<Vec<scryer_domain::OpticalUnreadableFile>> {
        optical_import::unreadable_files(&self.datastore, optical_id).await
    }

    async fn optical_read_evidence(
        &self,
        optical_id: &str,
    ) -> AppResult<Option<scryer_domain::OpticalReadEvidence>> {
        optical_read_evidence::read(&self.datastore, optical_id).await
    }

    async fn complete_optical_import(
        &self,
        optical_id: &str,
        at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        disc_import_titles::complete_optical(&self.datastore, optical_id, at).await
    }

    async fn link_optical_import_record(
        &self,
        optical_id: &str,
        record: &scryer_domain::ImportRecord,
    ) -> AppResult<Option<String>> {
        disc_import_titles::link_record(&self.datastore, optical_id, record).await
    }

    async fn set_archive_processing_pending(
        &self,
        import_id: &str,
        pending: bool,
    ) -> AppResult<()> {
        let import_id = import_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "archive_import_preservation", move |tx| {
            let import_id = import_id.clone();
            Box::pin(async move {
                let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT canonical_download_id, payload_json FROM imports WHERE id = {}",
                    &[SqlArg::Text(import_id.clone())]).await?
                    .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::WorkflowStoreReason::ImportNotFound, "import not found"))?;
                if let Some(download_id) = row.opt_text("canonical_download_id")? {
                    lock_retry_download(tx, &download_id).await?;
                    if pending && SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                        "SELECT download_id FROM download_cleanup WHERE download_id = {} AND (lease_until IS NOT NULL OR payload_checkpoint IS NOT NULL OR (attempts > 0 AND (status <> 'completed' OR outcome IS NULL OR outcome NOT IN ('policy_retained', 'client_removed', 'client_unresolved', 'cleanup_abandoned', 'entry_absent_payload_unverified'))))",
                        &[SqlArg::Text(download_id)]).await?.is_some() {
                        return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::SourceCleanupAlreadyClaimed, "source cleanup already owns this download"));
                    }
                }
                let mut payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(&row)?)
                    .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
                let object = payload.as_object_mut().ok_or_else(|| AppError::Repository("invalid import payload".into()))?;
                if pending {
                    object.insert("archive_processing_pending".into(), serde_json::Value::Bool(true));
                    object.remove(scryer_application::ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY);
                }
                else {
                    object.remove("archive_processing_pending");
                    object.remove(scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY);
                }
                let encoded = scryer_codec::json::to_string(&payload).map_err(|error| AppError::Repository(error.to_string()))?;
                let payload = json_arg_for_tx(tx, Some(&encoded))?;
                SqlRuntime::execute(SqlExec::Tx(tx), "UPDATE imports SET payload_json = {} WHERE id = {}",
                    &[payload, SqlArg::Text(import_id)]).await?;
                Ok(())
            })
        }).await
    }

    async fn keep_disc_download(&self, import_id: &str) -> AppResult<()> {
        let import_id = import_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "keep_disc_download", move |tx| {
            let import_id = import_id.clone();
            Box::pin(async move {
                let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT canonical_download_id, payload_json FROM imports WHERE id = {}",
                    &[SqlArg::Text(import_id.clone())]).await?
                    .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::WorkflowStoreReason::ImportNotFound, "import not found"))?;
                if let Some(download_id) = row.opt_text("canonical_download_id")? {
                    // The lock the cleanup claim takes: the claim sees the
                    // mark, or the mark is refused because cleanup owns it.
                    lock_retry_download(tx, &download_id).await?;
                    if SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                        "SELECT download_id FROM download_cleanup WHERE download_id = {} AND (lease_until IS NOT NULL OR payload_checkpoint IS NOT NULL OR (attempts > 0 AND (status <> 'completed' OR outcome IS NULL OR outcome NOT IN ('policy_retained', 'client_removed', 'client_unresolved', 'cleanup_abandoned', 'entry_absent_payload_unverified'))))",
                        &[SqlArg::Text(download_id)]).await?.is_some() {
                        return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::SourceCleanupAlreadyClaimed, "source cleanup already owns this download"));
                    }
                }
                let mut payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(&row)?)
                    .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
                if scryer_application::own_disc_download_held(&payload) {
                    return Ok(());
                }
                payload
                    .as_object_mut()
                    .ok_or_else(|| AppError::Repository("invalid import payload".into()))?
                    .insert(scryer_application::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY.into(), serde_json::Value::Bool(true));
                // A new copy holds a download an earlier one let go.
                if let Some(object) = payload.as_object_mut() {
                    object.remove(scryer_application::DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY);
                }
                let encoded = scryer_codec::json::to_string(&payload).map_err(|error| AppError::Repository(error.to_string()))?;
                let payload = json_arg_for_tx(tx, Some(&encoded))?;
                SqlRuntime::execute(SqlExec::Tx(tx), "UPDATE imports SET payload_json = {} WHERE id = {}",
                    &[payload, SqlArg::Text(import_id)]).await?;
                Ok(())
            })
        }).await
    }

    async fn release_disc_download(&self, import_id: &str) -> AppResult<bool> {
        let import_id = import_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "release_disc_download", move |tx| {
            let import_id = import_id.clone();
            Box::pin(async move {
                let Some(row) = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT canonical_download_id FROM imports WHERE id = {}",
                    &[SqlArg::Text(import_id.clone())]).await?
                else {
                    return Ok(false);
                };
                // Without a canonical download there is no lock to take, so
                // the download stays held.
                let Some(download_id) = row.opt_text("canonical_download_id")? else {
                    return Ok(false);
                };
                lock_retry_download(tx, &download_id).await?;
                let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx),
                    "SELECT id, status, payload_json, result_json FROM imports WHERE canonical_download_id = {}",
                    &[SqlArg::Text(download_id.clone())]).await?;
                let mut imports = Vec::with_capacity(rows.len());
                for row in &rows {
                    let payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(row)?)
                        .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
                    imports.push((row.text("id")?, row.text("status")?, payload, json_text_from_row(row, "result_json")?));
                }
                let Some((_, status, payload, result)) = imports.iter().find(|(id, ..)| id == &import_id) else {
                    return Ok(false);
                };
                if ImportStatus::parse(status) != Some(ImportStatus::Completed)
                    || payload[scryer_application::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY].as_bool() != Some(true)
                {
                    return Ok(false);
                }
                if !scryer_application::own_disc_download_held(payload) {
                    return Ok(true);
                }
                let placed = result.clone().unwrap_or_default();
                for (id, status, mut payload, result) in imports {
                    let released = id == import_id
                        || (scryer_application::own_disc_download_held(&payload)
                            && scryer_application::ended_disc_copy_for_same_title(
                                &status,
                                result.as_deref(),
                                &placed,
                            ));
                    if !released {
                        continue;
                    }
                    let object = payload.as_object_mut().ok_or_else(|| AppError::Repository("invalid import payload".into()))?;
                    // The disc import set this beside its mark.
                    object.remove("archive_processing_pending");
                    object.remove(scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY);
                    object.insert(scryer_application::DISC_DOWNLOAD_RELEASED_PAYLOAD_KEY.into(), serde_json::Value::Bool(true));
                    let encoded = scryer_codec::json::to_string(&payload).map_err(|error| AppError::Repository(error.to_string()))?;
                    let payload = json_arg_for_tx(tx, Some(&encoded))?;
                    SqlRuntime::execute(SqlExec::Tx(tx), "UPDATE imports SET payload_json = {} WHERE id = {}",
                        &[payload, SqlArg::Text(id)]).await?;
                }
                // A cleanup that ran between the placement and this release
                // settled as retained because of the hold. It decides again,
                // by the removal settings.
                let now = Utc::now();
                SqlRuntime::execute(SqlExec::Tx(tx),
                    "UPDATE download_cleanup SET status = 'pending', outcome = NULL, next_attempt_at = {}, updated_at = {}
                     WHERE download_id = {} AND status = 'completed' AND outcome = 'policy_retained'",
                    &[SqlArg::Timestamp(now), SqlArg::Timestamp(now), SqlArg::Text(download_id)]).await?;
                Ok(true)
            })
        }).await
    }

    async fn record_archive_hold_reason(&self, import_id: &str, reason: &str) -> AppResult<()> {
        let import_id = import_id.to_string();
        let reason = reason.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "archive_import_hold_reason", move |tx| {
            let import_id = import_id.clone();
            let reason = reason.clone();
            Box::pin(async move {
                let Some(row) = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT payload_json FROM imports WHERE id = {}",
                    &[SqlArg::Text(import_id.clone())],
                )
                .await?
                else {
                    return Ok(());
                };
                let mut payload: serde_json::Value =
                    scryer_codec::json::from_str(&import_payload_json(&row)?).map_err(|_| {
                        AppError::Repository("import payload is unavailable".into())
                    })?;
                // Annotates an existing hold only; never creates one.
                if payload["archive_processing_pending"].as_bool() != Some(true) {
                    return Ok(());
                }
                // A later, milder reason never hides a more severe one
                // already recorded for the same hold.
                let reason =
                    match payload[scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY].as_str() {
                        Some(stored) => scryer_application::HeldSourcesReason::parse(Some(stored))
                            .max(scryer_application::HeldSourcesReason::parse(Some(&reason)))
                            .as_str()
                            .to_string(),
                        None => reason,
                    };
                let object = payload
                    .as_object_mut()
                    .ok_or_else(|| AppError::Repository("invalid import payload".into()))?;
                object.insert(
                    scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY.into(),
                    serde_json::Value::String(reason),
                );
                let encoded = scryer_codec::json::to_string(&payload)
                    .map_err(|error| AppError::Repository(error.to_string()))?;
                let payload = json_arg_for_tx(tx, Some(&encoded))?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE imports SET payload_json = {} WHERE id = {}",
                    &[payload, SqlArg::Text(import_id)],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn release_archive_holds(
        &self,
        source: &ClientJobLocator,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        import_ids: &[String],
    ) -> AppResult<()> {
        let source = source.clone();
        let canonical_download_id = canonical_download_id.map(ToString::to_string);
        let import_ids = import_ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "release_archive_holds", move |tx| {
            let source = source.clone();
            let canonical_download_id = canonical_download_id.clone();
            let import_ids = import_ids.clone();
            Box::pin(async move {
                // The same lock the cleanup claim takes, so the claim sees
                // either every hold or none of them. Without a canonical
                // download there is no lock to take, so nothing is released.
                let Some(download_id) = canonical_download_id.as_deref() else {
                    return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::DownloadIdentityUnresolved, "this download has no stable identity yet; its sources stay held"));
                };
                lock_retry_download(tx, download_id).await?;
                let rows = SqlRuntime::fetch_all(SqlExec::Tx(tx),
                    "SELECT id, status, payload_json FROM imports
                     WHERE (canonical_download_id = {})
                        OR (COALESCE(source_client_id, '') = {} AND source_system = {} AND source_ref = {})",
                    &[SqlArg::Text(canonical_download_id.clone().unwrap_or_default()),
                      SqlArg::Text(source.client_id_or_empty().to_string()),
                      SqlArg::Text(source.client_type.clone()), SqlArg::Text(source.item_id.clone())]).await?;
                let mut releasable = Vec::new();
                for row in &rows {
                    let id = row.text("id")?;
                    let status = row.text("status")?;
                    if matches!(status.as_str(), "pending" | "running" | "processing" | "queued") {
                        return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::ImportRunning, "this download is still being imported; release its sources once that finishes"));
                    }
                    let listed = import_ids.contains(&id);
                    let held = archive_import_has_pending_sources(row)?;
                    if held && scryer_codec::json::from_str::<serde_json::Value>(&import_payload_json(row)?)
                        .map_err(|_| AppError::Repository("import payload is unavailable".into()))
                        .map(|payload| payload_keeps_disc_download(&payload))?
                    {
                        return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::DiscDownloadKept, "a disc import of this download placed a file copied from it, so its sources stay; remove the download to let it go"));
                    }
                    if listed {
                        if ImportStatus::parse(&status) != Some(ImportStatus::Completed) {
                            return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::ImportReleaseStale, "the import changed while its release was requested; refresh the queue"));
                        }
                        if held {
                            releasable.push(id);
                        }
                    } else if held {
                        return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::ImportSourcesHeld, "another import of this download holds its sources; refresh the queue"));
                    }
                }
                if import_ids.iter().any(|id| !rows.iter().any(|row| row.text("id").is_ok_and(|row_id| &row_id == id))) {
                    return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::ImportReleaseStale, "the import changed while its release was requested; refresh the queue"));
                }
                for id in releasable {
                    let row = rows.iter().find(|row| row.text("id").is_ok_and(|row_id| row_id == id))
                        .ok_or_else(|| AppError::Repository("released import disappeared".into()))?;
                    let mut payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(row)?)
                        .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
                    let object = payload.as_object_mut().ok_or_else(|| AppError::Repository("invalid import payload".into()))?;
                    object.remove("archive_processing_pending");
                    object.remove(scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY);
                    object.insert(scryer_application::ARCHIVE_HOLD_RELEASED_PAYLOAD_KEY.into(), serde_json::Value::Bool(true));
                    let encoded = scryer_codec::json::to_string(&payload).map_err(|error| AppError::Repository(error.to_string()))?;
                    let payload = json_arg_for_tx(tx, Some(&encoded))?;
                    SqlRuntime::execute(SqlExec::Tx(tx), "UPDATE imports SET payload_json = {} WHERE id = {}",
                        &[payload, SqlArg::Text(id)]).await?;
                }
                Ok(())
            })
        }).await
    }

    async fn open_manual_selection_roots(&self) -> AppResult<Vec<String>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT trusted_source_root, archive_workspace_root FROM manual_import_selections
             WHERE consumed_at IS NULL",
            &[],
        )
        .await?;
        let mut roots = Vec::with_capacity(rows.len() * 2);
        for row in rows {
            roots.push(row.text("trusted_source_root")?);
            if let Some(root) = row.opt_text("archive_workspace_root")? {
                roots.push(root);
            }
        }
        Ok(roots)
    }

    async fn archive_processing_pending_for_download(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<bool> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT payload_json FROM imports WHERE canonical_download_id = {}",
            &[SqlArg::Text(download_id.to_string())],
        )
        .await?;
        for row in rows {
            if archive_import_has_pending_sources(&row)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn download_import_sources(
        &self,
        download_id: Option<&scryer_domain::download_identity::DownloadId>,
        job: &ClientJobLocator,
    ) -> AppResult<scryer_application::DownloadImportSources> {
        let mut args = vec![
            SqlArg::Text(normalize_download_client_id(job.client_id.as_deref())),
            SqlArg::Text(job.client_type.clone()),
            SqlArg::Text(job.item_id.clone()),
        ];
        let sql = match download_id {
            Some(download_id) => {
                args.push(SqlArg::Text(download_id.to_string()));
                DOWNLOAD_IMPORT_PAYLOADS_SQL
            }
            None => CLIENT_JOB_IMPORT_PAYLOADS_SQL,
        };
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), sql, &args).await?;
        let mut answer = scryer_application::DownloadImportSources::default();
        for row in rows {
            let payload: serde_json::Value =
                scryer_codec::json::from_str(&import_payload_json(&row)?).map_err(|_| {
                    AppError::Repository("import preservation metadata is unavailable".into())
                })?;
            answer.add_payload(&payload);
        }
        Ok(answer)
    }

    async fn record_library_files_unsettled(
        &self,
        import_id: &str,
        files: &[scryer_application::UnsettledLibraryFile],
    ) -> AppResult<bool> {
        let import_id = import_id.to_string();
        let files = files.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "import_library_files_unsettled", move |tx| {
            let import_id = import_id.clone();
            let files = files.clone();
            Box::pin(async move {
                let Some(row) = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT canonical_download_id, payload_json FROM imports WHERE id = {}",
                    &[SqlArg::Text(import_id.clone())]).await?
                else {
                    return Ok(false);
                };
                let Some(download_id) = row.opt_text("canonical_download_id")? else {
                    return Ok(false);
                };
                lock_retry_download(tx, &download_id).await?;
                // A cleanup that already owns the download may be removing its
                // data, so the question could come too late to settle.
                if SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT download_id FROM download_cleanup WHERE download_id = {} AND (lease_until IS NOT NULL OR payload_checkpoint IS NOT NULL)",
                    &[SqlArg::Text(download_id)]).await?.is_some() {
                    return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::SourceCleanupAlreadyClaimed, "source cleanup already owns this download"));
                }
                let mut payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(&row)?)
                    .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
                let mut recorded = scryer_application::UnsettledLibraryFile::from_payload(&payload);
                for file in files {
                    if !recorded.contains(&file) {
                        recorded.push(file);
                    }
                }
                // Inserted into the open payload object above, so it must be a `Value`.
                let entries = serde_json::to_value(&recorded).map_err(|error| AppError::Repository(error.to_string()))?;
                let object = payload.as_object_mut().ok_or_else(|| AppError::Repository("invalid import payload".into()))?;
                object.insert(scryer_application::LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY.into(), entries);
                let encoded = scryer_codec::json::to_string(&payload).map_err(|error| AppError::Repository(error.to_string()))?;
                let payload = json_arg_for_tx(tx, Some(&encoded))?;
                SqlRuntime::execute(SqlExec::Tx(tx), "UPDATE imports SET payload_json = {} WHERE id = {}",
                    &[payload, SqlArg::Text(import_id)]).await?;
                Ok(true)
            })
        }).await
    }

    async fn settle_library_files_unsettled(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
        library_holds_payload: bool,
    ) -> AppResult<()> {
        let download_id = download_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "import_library_files_settled", move |tx| {
            let download_id = download_id.clone();
            Box::pin(async move {
                lock_retry_download(tx, &download_id).await?;
                let rows = SqlRuntime::fetch_all(
                    SqlExec::Tx(tx),
                    "SELECT id, payload_json FROM imports WHERE canonical_download_id = {}",
                    &[SqlArg::Text(download_id.clone())],
                )
                .await?;
                // Only the imports of this one download that left the
                // question open are rewritten, in this one transaction.
                for row in rows {
                    let mut payload: serde_json::Value = scryer_codec::json::from_str(
                        &import_payload_json(&row)?,
                    )
                    .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
                    let Some(object) = payload.as_object_mut() else {
                        continue;
                    };
                    if object
                        .remove(scryer_application::LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY)
                        .is_none()
                    {
                        continue;
                    }
                    if library_holds_payload {
                        object.insert(
                            scryer_application::LIBRARY_HOLDS_PAYLOAD_KEY.into(),
                            serde_json::Value::Bool(true),
                        );
                    }
                    let encoded = scryer_codec::json::to_string(&payload)
                        .map_err(|error| AppError::Repository(error.to_string()))?;
                    let payload = json_arg_for_tx(tx, Some(&encoded))?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE imports SET payload_json = {} WHERE id = {}",
                        &[payload, SqlArg::Text(row.text("id")?)],
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn record_library_holds_download_payload(&self, import_id: &str) -> AppResult<bool> {
        let import_id = import_id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "import_library_holds_payload", move |tx| {
            let import_id = import_id.clone();
            Box::pin(async move {
                let Some(row) = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT canonical_download_id, payload_json FROM imports WHERE id = {}",
                    &[SqlArg::Text(import_id.clone())]).await?
                else {
                    return Ok(false);
                };
                let Some(download_id) = row.opt_text("canonical_download_id")? else {
                    return Ok(false);
                };
                lock_retry_download(tx, &download_id).await?;
                // A cleanup that already owns the download may be removing its
                // data, so the mark could come too late to keep it.
                if SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT download_id FROM download_cleanup WHERE download_id = {} AND (lease_until IS NOT NULL OR payload_checkpoint IS NOT NULL)",
                    &[SqlArg::Text(download_id)]).await?.is_some() {
                    return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::SourceCleanupAlreadyClaimed, "source cleanup already owns this download"));
                }
                let mut payload: serde_json::Value = scryer_codec::json::from_str(&import_payload_json(&row)?)
                    .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
                let object = payload.as_object_mut().ok_or_else(|| AppError::Repository("invalid import payload".into()))?;
                object.insert(scryer_application::LIBRARY_HOLDS_PAYLOAD_KEY.into(), serde_json::Value::Bool(true));
                let encoded = scryer_codec::json::to_string(&payload).map_err(|error| AppError::Repository(error.to_string()))?;
                let payload = json_arg_for_tx(tx, Some(&encoded))?;
                SqlRuntime::execute(SqlExec::Tx(tx), "UPDATE imports SET payload_json = {} WHERE id = {}",
                    &[payload, SqlArg::Text(import_id)]).await?;
                Ok(true)
            })
        }).await
    }

    async fn queue_import_request(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
    ) -> AppResult<String> {
        queue_import_request(&self.datastore, source_identity, import_type, payload_json).await
    }

    async fn queue_import_request_with_identity(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
        submission_identity: Option<DownloadSubmissionIdentity>,
    ) -> AppResult<String> {
        queue_import_request_with_identity(
            &self.datastore,
            source_identity,
            import_type,
            payload_json,
            submission_identity,
        )
        .await
    }

    async fn queue_import_request_with_identity_for_download(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
        submission_identity: Option<DownloadSubmissionIdentity>,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    ) -> AppResult<String> {
        queue_import_request_with_identity_for_download(
            &self.datastore,
            source_identity,
            import_type,
            payload_json,
            submission_identity,
            canonical_download_id,
        )
        .await
    }

    async fn get_import_by_id(&self, id: &str) -> AppResult<Option<ImportRecord>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {IMPORT_COLUMNS} FROM imports WHERE id = {{}} LIMIT 1"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        row.map(|row| import_record_from_row(&row)).transpose()
    }

    async fn canonical_download_id_for_import(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::download_identity::DownloadId>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT canonical_download_id FROM imports WHERE id = {} LIMIT 1",
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        Ok(row
            .map(|row| row.opt_text("canonical_download_id"))
            .transpose()?
            .flatten()
            .as_deref()
            .and_then(scryer_domain::download_identity::DownloadId::parse))
    }

    async fn canonical_download_ids_for_imports(
        &self,
        ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, scryer_domain::download_identity::DownloadId>>
    {
        // Well under both engines' bind limits per statement.
        const IDS_PER_STATEMENT: usize = 500;
        let mut found = std::collections::HashMap::new();
        for chunk in ids.chunks(IDS_PER_STATEMENT) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "SELECT id, canonical_download_id FROM imports
                     WHERE id IN ({placeholders}) AND canonical_download_id IS NOT NULL"
                ),
                &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
            )
            .await?;
            for row in rows {
                if let Some(download_id) = row
                    .opt_text("canonical_download_id")?
                    .as_deref()
                    .and_then(scryer_domain::download_identity::DownloadId::parse)
                {
                    found.insert(row.text("id")?, download_id);
                }
            }
        }
        Ok(found)
    }

    async fn list_imports_for_canonical_download(
        &self,
        canonical_download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Vec<ImportRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!("SELECT {IMPORT_COLUMNS} FROM imports WHERE canonical_download_id = {{}}"),
            &[SqlArg::Text(canonical_download_id.to_string())],
        )
        .await?;
        rows.iter().map(import_record_from_row).collect()
    }

    async fn claim_import_retry(
        &self,
        claim: &scryer_application::ImportRetryClaim,
        expected_updated_at: chrono::DateTime<Utc>,
        payload_json: &str,
    ) -> AppResult<scryer_application::ImportRetryClaimOutcome> {
        self.claim_retry(claim, expected_updated_at, payload_json)
            .await
    }

    async fn finish_import_retry(
        &self,
        claim: &scryer_application::ImportRetryClaim,
        state: scryer_domain::TrackedDownloadState,
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<scryer_application::ImportRetryFinishOutcome> {
        self.finish_retry(claim, state, reason, detail).await
    }

    async fn get_import_retry_claim(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<scryer_application::ImportRetryClaim>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT detail FROM download_identity_states WHERE identity_key = {} AND reason = {}",
            &[
                SqlArg::Text(format!("download:{download_id}")),
                SqlArg::Text(IMPORT_RETRY_TRACKED_STATE_REASON.into()),
            ],
        )
        .await?;
        row.map(|row| {
            scryer_codec::json::from_str(&row.text("detail")?)
                .map_err(|e| AppError::Repository(format!("invalid import retry marker: {e}")))
        })
        .transpose()
    }

    async fn list_import_retry_recovery(
        &self,
        after_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        limit: usize,
    ) -> AppResult<Vec<scryer_application::ImportRetryClaim>> {
        self.retry_recovery(after_download_id, limit).await
    }

    async fn update_import_status(
        &self,
        import_id: &str,
        status: ImportStatus,
        result_json: Option<String>,
    ) -> AppResult<()> {
        self.update_import_statuses(&[ImportStatusUpdate {
            import_id: import_id.to_string(),
            status,
            result_json,
            keep_completed: false,
        }])
        .await
    }

    async fn update_import_statuses(&self, updates: &[ImportStatusUpdate]) -> AppResult<()> {
        if updates.is_empty() {
            return Ok(());
        }
        let updates = updates.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "update_import_status", move |tx| {
            let updates = updates.clone();
            Box::pin(async move {
                let now = Utc::now();
                for update in updates {
                    let is_terminal = update.status.is_terminal();
                    let result_arg = json_arg_for_tx(tx, update.result_json.as_deref())?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE imports
                         SET status = {},
                             result_json = {},
                             import_transfer_phase = CASE WHEN {} THEN NULL ELSE import_transfer_phase END,
                             started_at = CASE WHEN started_at IS NULL THEN {} ELSE started_at END,
                             finished_at = CASE WHEN {} THEN {} ELSE finished_at END,
                             updated_at = {}
                         WHERE id = {}
                           AND NOT ({} AND status = {})",
                        &[
                            SqlArg::Text(update.status.as_str().to_string()),
                            result_arg,
                            SqlArg::Bool(is_terminal),
                            SqlArg::Timestamp(now),
                            SqlArg::Bool(is_terminal),
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                            SqlArg::Text(update.import_id),
                            SqlArg::Bool(update.keep_completed),
                            SqlArg::Text(ImportStatus::Completed.as_str().to_string()),
                        ],
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn update_import_transfer_progress(
        &self,
        import_id: &str,
        phase: ImportTransferPhase,
        bytes: i64,
        total_bytes: i64,
    ) -> AppResult<()> {
        let import_id = import_id.to_string();
        let bytes = bytes.max(0);
        let total_bytes = total_bytes.max(bytes);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_import_transfer_progress",
            move |tx| {
                let import_id = import_id.clone();
                Box::pin(async move {
                    let now = Utc::now();
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE imports
                     SET import_transfer_phase = {},
                         import_transfer_bytes = {},
                         import_transfer_total_bytes = {},
                         import_transfer_started_at = CASE
                             WHEN import_transfer_started_at IS NULL THEN {}
                             ELSE import_transfer_started_at
                         END,
                         import_transfer_updated_at = {},
                         updated_at = {}
                     WHERE id = {}
                       AND status IN ('pending', 'running', 'processing')",
                        &[
                            SqlArg::Text(phase.as_str().to_string()),
                            SqlArg::I64(bytes),
                            SqlArg::I64(total_bytes),
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                            SqlArg::Text(import_id),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn recover_stale_processing_imports(&self, stale_seconds: i64) -> AppResult<u64> {
        recover_stale_processing_imports(&self.datastore, None, stale_seconds).await
    }

    async fn recover_stale_processing_imports_for_type(
        &self,
        import_type: ImportType,
        stale_seconds: i64,
    ) -> AppResult<u64> {
        recover_stale_processing_imports(&self.datastore, Some(import_type), stale_seconds).await
    }

    async fn list_pending_imports(&self) -> AppResult<Vec<ImportRecord>> {
        fetch_imports(
            self.datastore.read_exec(),
            &format!(
                "SELECT {IMPORT_COLUMNS} FROM imports
                 WHERE status IN ('queued', 'pending', 'running', 'processing')
                 ORDER BY created_at ASC"
            ),
            &[],
        )
        .await
    }

    async fn list_pending_imports_for_type(
        &self,
        import_type: ImportType,
    ) -> AppResult<Vec<ImportRecord>> {
        fetch_imports(
            self.datastore.read_exec(),
            &format!(
                "SELECT {IMPORT_COLUMNS} FROM imports
                 WHERE import_type = {{}}
                   AND status IN ('queued', 'pending', 'running', 'processing')
                 ORDER BY created_at ASC"
            ),
            &[SqlArg::Text(import_type.as_str().to_string())],
        )
        .await
    }

    async fn list_untracked_pending_imports(
        &self,
        cutoffs: &scryer_application::ImportExpiryCutoffs,
        after: Option<&scryer_application::PendingImportCursor>,
        limit: usize,
    ) -> AppResult<scryer_application::UntrackedPendingImports> {
        super::import_expiry::list_untracked_pending_imports(&self.datastore, cutoffs, after, limit)
            .await
    }

    async fn expire_untracked_pending_imports(
        &self,
        cutoffs: &scryer_application::ImportExpiryCutoffs,
        expired: &[scryer_application::ExpiredImport],
    ) -> AppResult<u64> {
        super::import_expiry::expire_untracked_pending_imports(&self.datastore, cutoffs, expired)
            .await
    }

    async fn list_imports_for_identities(
        &self,
        identities: &[ClientJobLocator],
    ) -> AppResult<Vec<ImportRecord>> {
        let identities = dedupe_identities(identities);
        if identities.is_empty() {
            return Ok(Vec::new());
        }
        // SQLite rejects an OR chain deeper than 1000 terms and caps bound
        // parameters, so the identities are queried in chunks.
        let mut records = Vec::new();
        for chunk in identities.chunks(IMPORT_IDENTITY_CHUNK) {
            let mut args = Vec::with_capacity(chunk.len() * 3);
            let clauses = chunk
                .iter()
                .map(|identity| {
                    args.push(SqlArg::Text(normalize_download_client_id(
                        identity.client_id.as_deref(),
                    )));
                    args.push(SqlArg::Text(identity.client_type.clone()));
                    args.push(SqlArg::Text(identity.item_id.clone()));
                    "(COALESCE(source_client_id, '') = {} AND source_system = {} AND source_ref = {})"
                })
                .collect::<Vec<_>>()
                .join(" OR ");
            records.extend(
                fetch_imports(
                    self.datastore.read_exec(),
                    &format!(
                        "SELECT {IMPORT_COLUMNS} FROM imports WHERE {clauses} ORDER BY updated_at DESC"
                    ),
                    &args,
                )
                .await?,
            );
        }
        // Callers keep the first record per identity, so the merged rows must
        // keep the single-query contract: newest `updated_at` first overall.
        if identities.len() > IMPORT_IDENTITY_CHUNK {
            records.sort_by_cached_key(|record| {
                let parsed = chrono::DateTime::parse_from_rfc3339(&record.updated_at).ok();
                std::cmp::Reverse((parsed.is_some(), parsed, record.updated_at.clone()))
            });
        }
        Ok(records)
    }

    async fn list_completed_manual_imports(
        &self,
        updated_after: chrono::DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Vec<ImportRecord>> {
        fetch_imports(
            self.datastore.read_exec(),
            &format!(
                "SELECT {IMPORT_COLUMNS} FROM imports
                 WHERE import_type = {{}} AND status = 'completed'
                   AND updated_at >= {{}}
                 ORDER BY updated_at DESC LIMIT {{}}"
            ),
            &[
                SqlArg::Text(ImportType::ManualImport.as_str().to_string()),
                SqlArg::Timestamp(updated_after),
                SqlArg::I64((limit as i64).clamp(1, 500)),
            ],
        )
        .await
    }

    async fn list_completed_manual_import_ids(
        &self,
        updated_after: chrono::DateTime<Utc>,
        limit: usize,
    ) -> AppResult<Option<Vec<String>>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id FROM imports
             WHERE import_type = {} AND status = 'completed'
               AND updated_at >= {}
             ORDER BY updated_at DESC LIMIT {}",
            &[
                SqlArg::Text(ImportType::ManualImport.as_str().to_string()),
                SqlArg::Timestamp(updated_after),
                SqlArg::I64((limit as i64).clamp(1, 500)),
            ],
        )
        .await?;
        rows.iter()
            .map(|row| row.text("id"))
            .collect::<AppResult<Vec<_>>>()
            .map(Some)
    }

    async fn get_imports_by_ids(&self, ids: &[String]) -> AppResult<Vec<ImportRecord>> {
        // Well under both engines' bind limits per statement.
        const IDS_PER_STATEMENT: usize = 500;
        let mut records = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(IDS_PER_STATEMENT) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            records.extend(
                fetch_imports(
                    self.datastore.read_exec(),
                    &format!("SELECT {IMPORT_COLUMNS} FROM imports WHERE id IN ({placeholders})"),
                    &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
                )
                .await?,
            );
        }
        Ok(records)
    }

    async fn replace_manual_import_selection(
        &self,
        selection: ManualImportSelection,
    ) -> AppResult<()> {
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_manual_import_selection",
            move |tx| {
                let selection = selection.clone();
                Box::pin(async move {
                    let identity = &selection.source_identity;
                    let identity_args = [
                        SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
                        SqlArg::Text(identity.client_type.clone()),
                        SqlArg::Text(identity.item_id.clone()),
                    ];
                    let existing_canonical_download_id = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT canonical_download_id FROM manual_import_selections
                         WHERE actor_user_id = {} AND title_id = {}
                           AND source_client_id = {} AND source_system = {} AND source_ref = {}",
                        &[
                            SqlArg::Text(selection.actor_user_id.clone()),
                            SqlArg::Text(selection.title_id.clone()),
                            identity_args[0].clone(),
                            identity_args[1].clone(),
                            identity_args[2].clone(),
                        ],
                    )
                    .await?
                    .map(|row| row.opt_text("canonical_download_id"))
                    .transpose()?
                    .flatten();
                    let canonical_download_id = selection
                        .canonical_download_id
                        .map(|download_id| download_id.to_string())
                        .or(existing_canonical_download_id);
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM manual_import_selection_candidates
                         WHERE selection_id IN (
                           SELECT id FROM manual_import_selections
                           WHERE actor_user_id = {} AND title_id = {}
                             AND source_client_id = {} AND source_system = {} AND source_ref = {}
                         )",
                        &[
                            SqlArg::Text(selection.actor_user_id.clone()),
                            SqlArg::Text(selection.title_id.clone()),
                            identity_args[0].clone(),
                            identity_args[1].clone(),
                            identity_args[2].clone(),
                        ],
                    )
                    .await?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM manual_import_selections
                         WHERE actor_user_id = {} AND title_id = {}
                           AND source_client_id = {} AND source_system = {} AND source_ref = {}",
                        &[
                            SqlArg::Text(selection.actor_user_id.clone()),
                            SqlArg::Text(selection.title_id.clone()),
                            identity_args[0].clone(),
                            identity_args[1].clone(),
                            identity_args[2].clone(),
                        ],
                    )
                    .await?;

                    let now = Utc::now();
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO manual_import_selections
                         (id, actor_user_id, title_id, source_client_id, source_system, source_ref,
                          canonical_download_id,
                          release_evidence_json, trusted_source_root, archive_workspace_root,
                          consumed_at, created_at, updated_at)
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, NULL, {}, {})",
                        &[
                            SqlArg::Text(selection.id.clone()),
                            SqlArg::Text(selection.actor_user_id.clone()),
                            SqlArg::Text(selection.title_id.clone()),
                            identity_args[0].clone(),
                            identity_args[1].clone(),
                            identity_args[2].clone(),
                            SqlArg::OptText(canonical_download_id),
                            SqlArg::OptText(selection.release_evidence_json.clone()),
                            SqlArg::Text(selection.trusted_source_root.clone()),
                            SqlArg::OptText(selection.archive_workspace_root.clone()),
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                        ],
                    )
                    .await?;
                    for candidate in &selection.candidates {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "INSERT INTO manual_import_selection_candidates
                             (id, selection_id, canonical_path, quality, size_bytes, created_at)
                             VALUES ({}, {}, {}, {}, {}, {})",
                            &[
                                SqlArg::Text(candidate.id.clone()),
                                SqlArg::Text(selection.id.clone()),
                                SqlArg::Text(candidate.canonical_path.clone()),
                                // Retain the legacy column for already-created
                                // databases, but never persist filename-derived
                                // quality as manual-import score evidence.
                                SqlArg::OptText(None),
                                SqlArg::OptI64(candidate.size_bytes),
                                SqlArg::Timestamp(now),
                            ],
                        )
                        .await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn find_manual_import_selection(
        &self,
        actor_user_id: &str,
        title_id: &str,
        source_identity: &ClientJobLocator,
    ) -> AppResult<Option<ManualImportSelection>> {
        let selection = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id, actor_user_id, title_id, source_client_id, source_system, source_ref,
                    canonical_download_id, release_evidence_json, trusted_source_root, archive_workspace_root
             FROM manual_import_selections
             WHERE actor_user_id = {} AND title_id = {}
               AND source_client_id = {} AND source_system = {} AND source_ref = {}
               AND consumed_at IS NULL",
            &[
                SqlArg::Text(actor_user_id.to_string()),
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(normalize_download_client_id(
                    source_identity.client_id.as_deref(),
                )),
                SqlArg::Text(source_identity.client_type.clone()),
                SqlArg::Text(source_identity.item_id.clone()),
            ],
        )
        .await?;
        let Some(selection) = selection else {
            return Ok(None);
        };
        let selection_id = selection.text("id")?;
        let candidates = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, canonical_path, quality, size_bytes
             FROM manual_import_selection_candidates
             WHERE selection_id = {}",
            &[SqlArg::Text(selection_id)],
        )
        .await?;
        manual_import_selection_from_rows(selection, candidates).map(Some)
    }

    async fn find_manual_import_selection_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        actor_user_id: &str,
        title_id: &str,
        source_identity: &ClientJobLocator,
    ) -> AppResult<Option<ManualImportSelection>> {
        let canonical_download_id = match canonical_download_id {
            Some(id) => Some(id.to_string()),
            None => active_binding_download_id(&self.datastore, source_identity)
                .await?
                .map(|id| id.to_string()),
        };
        let Some(canonical_download_id) = canonical_download_id else {
            return Ok(None);
        };
        let canonical = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id, actor_user_id, title_id, source_client_id, source_system, source_ref,
                    canonical_download_id, release_evidence_json, trusted_source_root, archive_workspace_root
             FROM manual_import_selections
             WHERE canonical_download_id = {} AND actor_user_id = {} AND title_id = {}
               AND consumed_at IS NULL
             ORDER BY updated_at DESC, id DESC
             LIMIT 1",
            &[
                SqlArg::Text(canonical_download_id),
                SqlArg::Text(actor_user_id.to_string()),
                SqlArg::Text(title_id.to_string()),
            ],
        )
        .await?;
        let canonical = if let Some(selection) = canonical {
            let selection_id = selection.text("id")?;
            let candidates = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                "SELECT id, canonical_path, quality, size_bytes
                 FROM manual_import_selection_candidates
                 WHERE selection_id = {}",
                &[SqlArg::Text(selection_id)],
            )
            .await?;
            Some(manual_import_selection_from_rows(selection, candidates)?)
        } else {
            None
        };
        Ok(canonical)
    }

    async fn get_manual_import_selection(
        &self,
        selection_id: &str,
        actor_user_id: &str,
    ) -> AppResult<Option<ManualImportSelection>> {
        let selection = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id, actor_user_id, title_id, source_client_id, source_system, source_ref,
                    canonical_download_id, release_evidence_json, trusted_source_root, archive_workspace_root
             FROM manual_import_selections
             WHERE id = {} AND actor_user_id = {} AND consumed_at IS NULL",
            &[
                SqlArg::Text(selection_id.to_string()),
                SqlArg::Text(actor_user_id.to_string()),
            ],
        )
        .await?;
        let Some(selection) = selection else {
            return Ok(None);
        };
        let candidates = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, canonical_path, quality, size_bytes
             FROM manual_import_selection_candidates
             WHERE selection_id = {}",
            &[SqlArg::Text(selection_id.to_string())],
        )
        .await?;
        manual_import_selection_from_rows(selection, candidates).map(Some)
    }

    async fn consume_manual_import_selection(
        &self,
        selection_id: &str,
        actor_user_id: &str,
        candidate_ids: &[String],
    ) -> AppResult<Option<ManualImportSelection>> {
        if candidate_ids.is_empty() {
            return Ok(None);
        }
        let selection_id = selection_id.to_string();
        let actor_user_id = actor_user_id.to_string();
        let candidate_ids = candidate_ids.to_vec();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "consume_manual_import_selection",
            move |tx| {
                let selection_id = selection_id.clone();
                let actor_user_id = actor_user_id.clone();
                let candidate_ids = candidate_ids.clone();
                Box::pin(async move {
                    let selection = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT id, actor_user_id, title_id, source_client_id, source_system, source_ref,
                                canonical_download_id, release_evidence_json, trusted_source_root, archive_workspace_root
                         FROM manual_import_selections
                         WHERE id = {} AND actor_user_id = {} AND consumed_at IS NULL",
                        &[
                            SqlArg::Text(selection_id.clone()),
                            SqlArg::Text(actor_user_id),
                        ],
                    )
                    .await?;
                    let Some(selection) = selection else {
                        return Ok(None);
                    };
                    let placeholders = Vec::from_fn(candidate_ids.len(), |_| "{}")
                        .join(", ");
                    let mut candidate_args = Vec::with_capacity(candidate_ids.len() + 1);
                    candidate_args.push(SqlArg::Text(selection_id.clone()));
                    candidate_args.extend(candidate_ids.iter().cloned().map(SqlArg::Text));
                    let candidates = SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        &format!(
                            "SELECT id, canonical_path, quality, size_bytes
                             FROM manual_import_selection_candidates
                             WHERE selection_id = {{}} AND id IN ({placeholders})"
                        ),
                        &candidate_args,
                    )
                    .await?;
                    if candidates.len() != candidate_ids.len() {
                        return Ok(None);
                    }
                    let consumed = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE manual_import_selections
                         SET consumed_at = {}, updated_at = {}
                         WHERE id = {} AND consumed_at IS NULL",
                        &[
                            SqlArg::Timestamp(Utc::now()),
                            SqlArg::Timestamp(Utc::now()),
                            SqlArg::Text(selection_id),
                        ],
                    )
                    .await?;
                    if consumed != 1 {
                        return Ok(None);
                    }
                    manual_import_selection_from_rows(selection, candidates).map(Some)
                })
            },
        )
        .await
    }

    async fn delete_manual_import_selections_for_source(
        &self,
        source_identity: &ClientJobLocator,
    ) -> AppResult<()> {
        let identity = source_identity.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_manual_import_selections_for_source",
            move |tx| {
                let identity = identity.clone();
                Box::pin(async move {
                    let args = [
                        SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
                        SqlArg::Text(identity.client_type),
                        SqlArg::Text(identity.item_id),
                    ];
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM manual_import_selection_candidates
                         WHERE selection_id IN (
                           SELECT id FROM manual_import_selections
                           WHERE source_client_id = {} AND source_system = {} AND source_ref = {}
                         )",
                        &args,
                    )
                    .await?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM manual_import_selections
                         WHERE source_client_id = {} AND source_system = {} AND source_ref = {}",
                        &args,
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn delete_manual_import_selections_for_title(&self, title_id: &str) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_manual_import_selections_for_title",
            move |tx| {
                let title_id = title_id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM manual_import_selection_candidates
                         WHERE selection_id IN (
                           SELECT id FROM manual_import_selections WHERE title_id = {}
                         )",
                        &[SqlArg::Text(title_id.clone())],
                    )
                    .await?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM manual_import_selections WHERE title_id = {}",
                        &[SqlArg::Text(title_id)],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn delete_unfinished_imports(&self, import_ids: &[String]) -> AppResult<u64> {
        let mut import_ids = import_ids.to_vec();
        import_ids.sort_unstable();
        import_ids.dedup();
        if import_ids.is_empty() {
            return Ok(0);
        }
        SqlRuntime::run_in_transaction(&self.datastore, "delete_unfinished_imports", move |tx| {
            let import_ids = import_ids.clone();
            Box::pin(async move {
                let mut deleted = 0u64;
                for chunk in import_ids.chunks(256) {
                    let placeholders = vec!["{}"; chunk.len()].join(", ");
                    let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
                    deleted += SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "DELETE FROM imports
                             WHERE id IN ({placeholders})
                               AND status IN ('queued', 'pending', 'running', 'processing')"
                        ),
                        &args,
                    )
                    .await?;
                }
                Ok(deleted)
            })
        })
        .await
    }

    async fn list_imports(&self, limit: usize) -> AppResult<Vec<ImportRecord>> {
        fetch_imports(
            self.datastore.read_exec(),
            &newest_imports_sql(),
            &[SqlArg::I64((limit as i64).clamp(1, 500))],
        )
        .await
    }
}

/// The newest imports first, served by `idx_imports_created_at`.
fn newest_imports_sql() -> String {
    format!("SELECT {IMPORT_COLUMNS} FROM imports ORDER BY created_at DESC LIMIT {{}}")
}

fn manual_import_selection_from_rows(
    row: crate::queries::sql_runtime::SqlRow,
    candidate_rows: Vec<crate::queries::sql_runtime::SqlRow>,
) -> AppResult<ManualImportSelection> {
    let candidates = candidate_rows
        .into_iter()
        .map(|candidate| {
            Ok(ManualImportSelectionCandidate {
                id: candidate.text("id")?,
                canonical_path: candidate.text("canonical_path")?,
                size_bytes: candidate.opt_i64("size_bytes")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok(ManualImportSelection {
        id: row.text("id")?,
        actor_user_id: row.text("actor_user_id")?,
        title_id: row.text("title_id")?,
        canonical_download_id: row
            .opt_text("canonical_download_id")?
            .as_deref()
            .and_then(scryer_domain::download_identity::DownloadId::parse),
        release_evidence_json: row.opt_text("release_evidence_json")?,
        trusted_source_root: row.text("trusted_source_root")?,
        archive_workspace_root: row.opt_text("archive_workspace_root")?,
        source_identity: ClientJobLocator::new(
            row.opt_text("source_client_id")?.as_deref(),
            row.text("source_system")?,
            row.text("source_ref")?,
        ),
        candidates,
    })
}

#[async_trait]
impl ImportArtifactRepository for ImportStore {
    async fn dashboard_import_artifacts(
        &self,
        import_ids: &[String],
        episode_ids: &[String],
    ) -> AppResult<Vec<scryer_application::DashboardImportEvidence>> {
        if import_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut args = import_ids
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        let episode_filter = if episode_ids.is_empty() {
            "episode_id IS NULL".to_string()
        } else {
            args.extend(episode_ids.iter().cloned().map(SqlArg::Text));
            format!(
                "(episode_id IS NULL OR episode_id IN ({}))",
                placeholders(episode_ids.len())
            )
        };
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT import_id, title_id, episode_id,
                MIN(CASE WHEN reason_code = 'upgrade' THEN 1 ELSE 0 END) AS is_upgrade,
                CASE WHEN MIN(imported_media_file_id) = MAX(imported_media_file_id)
                     THEN MIN(imported_media_file_id) ELSE NULL END AS imported_media_file_id
                FROM download_import_artifacts
                WHERE import_id IN ({}) AND {episode_filter} AND result = 'imported'
                GROUP BY import_id, title_id, episode_id",
                placeholders(import_ids.len())
            ),
            &args,
        )
        .await?
        .iter()
        .map(|row| {
            Ok(scryer_application::DashboardImportEvidence {
                import_id: row.opt_text("import_id")?,
                title_id: row.opt_text("title_id")?,
                episode_id: row.opt_text("episode_id")?,
                is_upgrade: row.i64("is_upgrade")? != 0,
                imported_media_file_id: row.opt_text("imported_media_file_id")?,
            })
        })
        .collect()
    }

    async fn insert_artifact(&self, artifact: ImportArtifact) -> AppResult<()> {
        self.insert_artifact_for_download(artifact, None).await
    }

    async fn insert_artifact_for_download(
        &self,
        artifact: ImportArtifact,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    ) -> AppResult<()> {
        let canonical_download_id = canonical_download_id.map(ToString::to_string);
        SqlRuntime::run_in_transaction(&self.datastore, "insert_import_artifact", move |tx| {
            let artifact = artifact.clone();
            let canonical_download_id = canonical_download_id.clone();
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO download_import_artifacts
                     (id, source_client_id, source_system, source_ref, canonical_download_id, import_id, relative_path, workspace_relative_path, normalized_file_name,
                      media_kind, title_id, episode_id, season_number, episode_number,
                      result, reason_code, imported_media_file_id, created_at)
                     VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
                    &[
                        SqlArg::Text(artifact.id),
                        SqlArg::OptText(artifact.source_client_id),
                        SqlArg::Text(artifact.source_system),
                        SqlArg::Text(artifact.source_ref),
                        SqlArg::OptText(canonical_download_id),
                        SqlArg::OptText(artifact.import_id),
                        SqlArg::OptText(artifact.relative_path),
                        SqlArg::OptText(artifact.workspace_relative_path),
                        SqlArg::Text(artifact.normalized_file_name),
                        SqlArg::Text(artifact.media_kind),
                        SqlArg::OptText(artifact.title_id),
                        SqlArg::OptText(artifact.episode_id),
                        SqlArg::OptI32(artifact.season_number),
                        SqlArg::OptI32(artifact.episode_number),
                        SqlArg::Text(artifact.result),
                        SqlArg::OptText(artifact.reason_code),
                        SqlArg::OptText(artifact.imported_media_file_id),
                        SqlArg::Timestamp(artifact.created_at),
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn insert_artifacts_for_download(
        &self,
        artifacts: Vec<ImportArtifact>,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    ) -> AppResult<()> {
        let canonical_download_id = canonical_download_id.map(ToString::to_string);
        SqlRuntime::run_in_transaction(&self.datastore, "insert_import_artifacts", move |tx| {
            let artifacts = artifacts.clone();
            let canonical_download_id = canonical_download_id.clone();
            Box::pin(async move {
                for artifact in artifacts {
                    SqlRuntime::execute(
                        SqlExec::Tx(&mut *tx),
                        "INSERT INTO download_import_artifacts
                         (id, source_client_id, source_system, source_ref, canonical_download_id, import_id, relative_path, workspace_relative_path, normalized_file_name,
                          media_kind, title_id, episode_id, season_number, episode_number,
                          result, reason_code, imported_media_file_id, created_at)
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
                        &[
                            SqlArg::Text(artifact.id),
                            SqlArg::OptText(artifact.source_client_id),
                            SqlArg::Text(artifact.source_system),
                            SqlArg::Text(artifact.source_ref),
                            SqlArg::OptText(canonical_download_id.clone()),
                            SqlArg::OptText(artifact.import_id),
                            SqlArg::OptText(artifact.relative_path),
                        SqlArg::OptText(artifact.workspace_relative_path),
                            SqlArg::Text(artifact.normalized_file_name),
                            SqlArg::Text(artifact.media_kind),
                            SqlArg::OptText(artifact.title_id),
                            SqlArg::OptText(artifact.episode_id),
                            SqlArg::OptI32(artifact.season_number),
                            SqlArg::OptI32(artifact.episode_number),
                            SqlArg::Text(artifact.result),
                            SqlArg::OptText(artifact.reason_code),
                            SqlArg::OptText(artifact.imported_media_file_id),
                            SqlArg::Timestamp(artifact.created_at),
                        ],
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn imported_source_for_media_file(
        &self,
        media_file_id: &str,
    ) -> AppResult<Option<scryer_application::ImportedMediaFileSource>> {
        // Served by idx_download_import_artifacts_imported_media_file on both
        // engines; a file has one artifact row per episode it holds.
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT import_id, relative_path
             FROM download_import_artifacts
             WHERE imported_media_file_id = {}
               AND result = 'imported'
               AND import_id IS NOT NULL
               AND relative_path IS NOT NULL
             ORDER BY created_at DESC
             LIMIT 1",
            &[SqlArg::Text(media_file_id.to_owned())],
        )
        .await?;
        row.map(|row| {
            Ok(scryer_application::ImportedMediaFileSource {
                import_id: row.text("import_id")?,
                relative_path: row.text("relative_path")?,
            })
        })
        .transpose()
    }

    async fn list_by_source_identity(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<ImportArtifact>> {
        let args = [
            SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
            SqlArg::Text(identity.client_type.clone()),
            SqlArg::Text(identity.item_id.clone()),
        ];
        let exact = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, source_client_id, source_system, source_ref, import_id, relative_path, workspace_relative_path,
                    normalized_file_name, media_kind, title_id, episode_id,
                    season_number, episode_number, result, reason_code,
                    imported_media_file_id, created_at
             FROM download_import_artifacts
             WHERE COALESCE(source_client_id, '') = {}
               AND source_system = {}
               AND source_ref = {}
             ORDER BY created_at",
            &args,
        )
        .await?;
        let rows = if exact.is_empty() {
            SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                "SELECT id, source_client_id, source_system, source_ref, import_id, relative_path, workspace_relative_path,
                        normalized_file_name, media_kind, title_id, episode_id,
                        season_number, episode_number, result, reason_code,
                        imported_media_file_id, created_at
                 FROM download_import_artifacts
                 WHERE LOWER(TRIM(COALESCE(source_client_id, ''))) = {}
                   AND LOWER(TRIM(source_system)) = {}
                   AND TRIM(source_ref) = {}
                 ORDER BY created_at",
                &args,
            )
            .await?
        } else {
            exact
        };
        rows.into_iter()
            .map(|row| import_artifact_from_row(&row))
            .collect()
    }

    async fn list_by_source_identity_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<ImportArtifact>> {
        let canonical_download_id = match canonical_download_id {
            Some(id) => Some(id.to_string()),
            None => active_binding_download_id(&self.datastore, identity)
                .await?
                .map(|id| id.to_string()),
        };
        let Some(canonical_download_id) = canonical_download_id else {
            return Ok(Vec::new());
        };
        let canonical = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, source_client_id, source_system, source_ref, import_id, relative_path, workspace_relative_path,
                    normalized_file_name, media_kind, title_id, episode_id,
                    season_number, episode_number, result, reason_code,
                    imported_media_file_id, created_at
             FROM download_import_artifacts
             WHERE canonical_download_id = {}
             ORDER BY created_at",
            &[SqlArg::Text(canonical_download_id)],
        )
        .await?
        .into_iter()
        .map(|row| import_artifact_from_row(&row))
        .collect::<AppResult<Vec<_>>>()?;
        Ok(canonical)
    }

    async fn count_by_result_for_source_identity(
        &self,
        identity: &ClientJobLocator,
        result: &str,
    ) -> AppResult<u64> {
        let args = [
            SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
            SqlArg::Text(identity.client_type.clone()),
            SqlArg::Text(identity.item_id.clone()),
            SqlArg::Text(result.to_string()),
        ];
        let exact = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM download_import_artifacts
             WHERE COALESCE(source_client_id, '') = {}
               AND source_system = {}
               AND source_ref = {}
               AND result = {}",
            &args,
        )
        .await?
        .ok_or_else(|| AppError::Repository("missing import artifact count".into()))?;
        let exact_count = exact.i64("count")? as u64;
        if exact_count > 0 {
            return Ok(exact_count);
        }

        let legacy = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM download_import_artifacts
             WHERE LOWER(TRIM(COALESCE(source_client_id, ''))) = {}
               AND LOWER(TRIM(source_system)) = {}
               AND TRIM(source_ref) = {}
               AND result = {}",
            &args,
        )
        .await?
        .ok_or_else(|| AppError::Repository("missing import artifact count".into()))?;
        Ok(legacy.i64("count")? as u64)
    }

    async fn count_by_result_for_source_identity_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &ClientJobLocator,
        result: &str,
    ) -> AppResult<u64> {
        let canonical_download_id = match canonical_download_id {
            Some(id) => Some(id.to_string()),
            None => active_binding_download_id(&self.datastore, identity)
                .await?
                .map(|id| id.to_string()),
        };
        let Some(canonical_download_id) = canonical_download_id else {
            return Ok(0);
        };
        let canonical = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM download_import_artifacts
             WHERE canonical_download_id = {} AND result = {}",
            &[
                SqlArg::Text(canonical_download_id),
                SqlArg::Text(result.to_string()),
            ],
        )
        .await?
        .ok_or_else(|| AppError::Repository("missing canonical import artifact count".into()))?
        .i64("count")? as u64;
        Ok(canonical)
    }
}

#[cfg(test)]
mod tests {
    include!("import_retry_tests.rs");
    use std::sync::Arc;

    use scryer_application::{ImportArtifactRepository, ImportRepository};
    use sqlx::sqlite::SqlitePoolOptions;

    use super::*;

    async fn store() -> ImportStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        sqlx::query(
            "CREATE TABLE imports (
                 id TEXT PRIMARY KEY,
                 source_client_id TEXT,
                 source_system TEXT NOT NULL,
                 source_ref TEXT NOT NULL,
                 import_type TEXT NOT NULL,
                 status TEXT NOT NULL,
                 payload_json TEXT,
                 rename_plan_json TEXT,
                 result_json TEXT,
                 download_id TEXT,
                 canonical_download_id TEXT,
                 import_transfer_phase TEXT,
                 import_transfer_bytes INTEGER,
                 import_transfer_total_bytes INTEGER,
                 import_transfer_started_at TEXT,
                 import_transfer_updated_at TEXT,
                 started_at TEXT,
                 finished_at TEXT,
                 created_at TEXT NOT NULL,
                 updated_at TEXT NOT NULL,
                 UNIQUE(source_client_id, source_system, source_ref, import_type)
             )",
        )
        .execute(&pool)
        .await
        .expect("imports table should be created");
        sqlx::query(
            "CREATE TABLE download_import_artifacts (
                 id TEXT PRIMARY KEY,
                 source_client_id TEXT,
                 source_system TEXT NOT NULL,
                 source_ref TEXT NOT NULL,
                 canonical_download_id TEXT,
                 import_id TEXT,
                 relative_path TEXT,
                 normalized_file_name TEXT NOT NULL,
                 media_kind TEXT NOT NULL,
                 title_id TEXT,
                 episode_id TEXT,
                 season_number INTEGER,
                 episode_number INTEGER,
                 result TEXT NOT NULL,
                 reason_code TEXT,
                 imported_media_file_id TEXT,
                 created_at TEXT NOT NULL
             )",
        )
        .execute(&pool)
        .await
        .expect("import artifacts table should be created");
        sqlx::query(include_str!(
            "../../../../scryer/src/db/migrations/0275_import_artifact_workspace_relative_path.sql"
        ))
        .execute(&pool)
        .await
        .expect("import artifact workspace path migration should apply");
        sqlx::query(
            "CREATE TABLE manual_import_selections (
                 id TEXT PRIMARY KEY,
                 actor_user_id TEXT NOT NULL,
                 title_id TEXT NOT NULL,
                 source_client_id TEXT NOT NULL,
                 source_system TEXT NOT NULL,
                 source_ref TEXT NOT NULL,
                 canonical_download_id TEXT,
                 release_evidence_json TEXT,
                 trusted_source_root TEXT NOT NULL,
                 archive_workspace_root TEXT,
                 consumed_at TEXT,
                 created_at TEXT NOT NULL,
                 updated_at TEXT NOT NULL
             )",
        )
        .execute(&pool)
        .await
        .expect("manual selections table should be created");
        sqlx::query(
            "CREATE TABLE manual_import_selection_candidates (
                 id TEXT PRIMARY KEY,
                 selection_id TEXT NOT NULL,
                 canonical_path TEXT NOT NULL,
                 quality TEXT,
                 size_bytes INTEGER,
                 created_at TEXT NOT NULL
             )",
        )
        .execute(&pool)
        .await
        .expect("manual selection candidates table should be created");
        ImportStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    fn source_identity(item_id: &str) -> ClientJobLocator {
        ClientJobLocator::new(Some("client-1"), "nzbget", item_id)
    }

    fn artifact(id: &str, source_identity: &ClientJobLocator, result: &str) -> ImportArtifact {
        ImportArtifact {
            id: id.to_string(),
            source_client_id: source_identity.client_id.clone(),
            source_system: source_identity.client_type.clone(),
            source_ref: source_identity.item_id.clone(),
            import_id: None,
            relative_path: None,
            workspace_relative_path: None,
            normalized_file_name: format!("{id}.mkv"),
            media_kind: "episode".to_string(),
            title_id: Some("title-1".to_string()),
            episode_id: Some("episode-1".to_string()),
            season_number: Some(1),
            episode_number: Some(1),
            result: result.to_string(),
            reason_code: None,
            imported_media_file_id: None,
            created_at: Utc::now(),
        }
    }

    #[tokio::test]
    async fn dashboard_import_evidence_is_scoped_to_attempt_episode_and_success() {
        let store = store().await;
        SqlRuntime::execute(
            store.datastore.read_exec(),
            include_str!(
                "../../../../scryer/src/db/migrations/0251_dashboard_import_artifact_index.sql"
            ),
            &[],
        )
        .await
        .unwrap();
        let identity = source_identity("job");
        for (id, import, episode, result) in [
            ("upgrade", "import-1", "episode-1", "imported"),
            ("other-attempt", "import-2", "episode-1", "imported"),
            ("other-episode", "import-1", "episode-2", "imported"),
            ("skipped", "import-1", "episode-1", "skipped"),
        ] {
            let mut row = artifact(id, &identity, result);
            row.import_id = Some(import.into());
            row.episode_id = Some(episode.into());
            row.reason_code = Some("upgrade".into());
            store.insert_artifact(row).await.unwrap();
        }
        assert!(
            store
                .dashboard_import_artifacts(&[], &[])
                .await
                .unwrap()
                .is_empty()
        );
        let rows = store
            .dashboard_import_artifacts(&["import-1".into()], &["episode-1".into()])
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].import_id.as_deref(), Some("import-1"));
        assert!(rows[0].is_upgrade);
        let mut additional = artifact("additional", &identity, "imported");
        additional.import_id = Some("import-1".into());
        store.insert_artifact(additional).await.unwrap();
        let rows = store
            .dashboard_import_artifacts(&["import-1".into()], &["episode-1".into()])
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert!(
            !rows[0].is_upgrade,
            "a new file alongside an upgrade must retain its completion row"
        );
    }

    fn selection(id: &str, source_identity: ClientJobLocator) -> ManualImportSelection {
        ManualImportSelection {
            id: id.to_string(),
            actor_user_id: "user-1".to_string(),
            title_id: "title-1".to_string(),
            source_identity,
            canonical_download_id: None,
            release_evidence_json: None,
            trusted_source_root: "/downloads/release".to_string(),
            archive_workspace_root: None,
            candidates: Vec::new(),
        }
    }

    /// An import queued before its download's canonical id was known takes
    /// the id when it is queued again with one, on both the source upsert and
    /// the active download-id path. Queued again by its source with another
    /// id, as a re-grab of the same client item is, it takes the new id; one
    /// queued again with none keeps what it holds. The active download-id
    /// path only fills an id the import lacks; another download's request is
    /// covered by `import_row_per_download_tests`.
    #[tokio::test]
    async fn a_requeued_import_takes_a_missing_canonical_id_and_keeps_its_own() {
        use scryer_domain::download_identity::DownloadId;
        let store = store().await;
        let first = DownloadId::new();
        let other = DownloadId::new();
        let submission = || {
            Some(scryer_application::DownloadSubmissionIdentity {
                download_id: Some("client-download-7".to_string()),
            })
        };
        for (item, submission, kept) in [
            ("requeued-by-source", None, other),
            ("requeued-by-id", submission(), first),
        ] {
            let queue = |canonical: Option<DownloadId>| {
                let submission = submission.clone();
                let store = &store;
                async move {
                    store
                        .queue_import_request_with_identity_for_download(
                            source_identity(item),
                            "manual_import".to_string(),
                            "{}".to_string(),
                            submission,
                            canonical.as_ref(),
                        )
                        .await
                }
            };
            let id = queue(None).await.expect("queue without an id");
            assert_eq!(
                store.canonical_download_id_for_import(&id).await.unwrap(),
                None
            );
            assert_eq!(queue(Some(first)).await.expect("requeue with an id"), id);
            assert_eq!(
                store.canonical_download_id_for_import(&id).await.unwrap(),
                Some(first)
            );
            if kept == other {
                assert_eq!(queue(Some(other)).await.expect("requeue with another"), id);
            }
            assert_eq!(
                store.canonical_download_id_for_import(&id).await.unwrap(),
                Some(kept),
                "{item}"
            );
            assert_eq!(queue(None).await.expect("requeue without"), id);
            assert_eq!(
                store.canonical_download_id_for_import(&id).await.unwrap(),
                Some(kept),
                "{item}"
            );
        }
    }

    /// The batch read names the download of each import that has one, over
    /// more ids than one statement takes, and leaves the others out.
    #[tokio::test]
    async fn canonical_download_ids_are_read_for_a_batch_of_imports() {
        use scryer_domain::download_identity::DownloadId;
        let store = store().await;
        let first = DownloadId::new();
        let second = DownloadId::new();
        let mut ids = Vec::new();
        for (item, canonical) in [
            ("batch-first", Some(first)),
            ("batch-none", None),
            ("batch-second", Some(second)),
        ] {
            ids.push(
                store
                    .queue_import_request_with_identity_for_download(
                        source_identity(item),
                        "movie_download".to_string(),
                        "{}".to_string(),
                        None,
                        canonical.as_ref(),
                    )
                    .await
                    .expect("queue import"),
            );
        }
        let expected =
            std::collections::HashMap::from([(ids[0].clone(), first), (ids[2].clone(), second)]);
        // Put the last import in a later statement than the first.
        let mut asked = ids[..2].to_vec();
        asked.extend((0..1000).map(|index| format!("missing-{index}")));
        asked.push(ids[2].clone());

        assert_eq!(
            store
                .canonical_download_ids_for_imports(&asked)
                .await
                .expect("batch read"),
            expected
        );
        assert!(
            store
                .canonical_download_ids_for_imports(&[])
                .await
                .expect("empty batch")
                .is_empty()
        );
    }

    #[tokio::test]
    async fn artifact_reads_find_canonical_rows_before_legacy_tuples() {
        let store = store().await;
        let canonical_download_id = scryer_domain::download_identity::DownloadId::new();
        let written_source_identity = source_identity("canonical-artifact");
        store
            .insert_artifact_for_download(
                artifact("canonical-artifact", &written_source_identity, "imported"),
                Some(&canonical_download_id),
            )
            .await
            .expect("canonical artifact should be written");

        let unrelated_source_identity = source_identity("other-artifact");
        let artifacts = store
            .list_by_source_identity_for_download(
                Some(&canonical_download_id),
                &unrelated_source_identity,
            )
            .await
            .expect("canonical artifact lookup should succeed");
        assert_eq!(artifacts.len(), 1);
        assert_eq!(artifacts[0].id, "canonical-artifact");
        assert_eq!(
            store
                .count_by_result_for_source_identity_for_download(
                    Some(&canonical_download_id),
                    &unrelated_source_identity,
                    "imported",
                )
                .await
                .expect("canonical artifact count should succeed"),
            1
        );
    }

    #[tokio::test]
    async fn artifact_workspace_relative_path_round_trips_and_stays_null_when_unset() {
        let store = store().await;
        let canonical_download_id = scryer_domain::download_identity::DownloadId::new();
        let identity = source_identity("workspace-artifacts");
        let mut from_workspace = artifact("from-workspace", &identity, "imported");
        from_workspace.workspace_relative_path = Some("out/Disc.One/quiet.harbor.mkv".into());
        let mut from_download = artifact("from-download", &identity, "imported");
        from_download.relative_path = Some("quiet.harbor.mkv".into());
        let mut single = artifact("single-insert", &identity, "imported");
        single.workspace_relative_path = Some("out/quiet.harbor.extra.mkv".into());
        store
            .insert_artifacts_for_download(
                vec![from_workspace, from_download],
                Some(&canonical_download_id),
            )
            .await
            .unwrap();
        store
            .insert_artifact_for_download(single, Some(&canonical_download_id))
            .await
            .unwrap();

        let mut rows = store
            .list_by_source_identity_for_download(Some(&canonical_download_id), &identity)
            .await
            .unwrap();
        rows.sort_by(|left, right| left.id.cmp(&right.id));
        let paths: Vec<_> = rows
            .iter()
            .map(|row| {
                (
                    row.id.as_str(),
                    row.workspace_relative_path.as_deref(),
                    row.relative_path.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            paths,
            vec![
                ("from-download", None, Some("quiet.harbor.mkv")),
                (
                    "from-workspace",
                    Some("out/Disc.One/quiet.harbor.mkv"),
                    None
                ),
                ("single-insert", Some("out/quiet.harbor.extra.mkv"), None),
            ]
        );
    }

    #[tokio::test]
    async fn manual_selection_reads_find_canonical_rows_before_legacy_tuples() {
        let store = store().await;
        let canonical_download_id = scryer_domain::download_identity::DownloadId::new();
        let written_source_identity = source_identity("canonical-selection");
        store
            .replace_manual_import_selection_for_download(
                selection("canonical-selection", written_source_identity),
                Some(&canonical_download_id),
            )
            .await
            .expect("canonical selection should be written");

        let selection = store
            .find_manual_import_selection_for_download(
                Some(&canonical_download_id),
                "user-1",
                "title-1",
                &source_identity("other-selection"),
            )
            .await
            .expect("canonical selection lookup should succeed")
            .expect("canonical selection should be found");
        assert_eq!(selection.id, "canonical-selection");
        assert_eq!(selection.canonical_download_id, Some(canonical_download_id));
    }

    async fn candidate_count(store: &ImportStore, selection_id: &str) -> i64 {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM manual_import_selection_candidates
             WHERE selection_id = {}",
            &[SqlArg::Text(selection_id.to_string())],
        )
        .await
        .unwrap()
        .unwrap()
        .i64("count")
        .unwrap()
    }

    #[tokio::test]
    async fn batched_status_updates_write_each_listed_import_and_leave_the_rest() {
        let store = store().await;
        let mut ids = Vec::new();
        for item in ["first", "second", "untouched"] {
            ids.push(
                store
                    .queue_import_request(
                        source_identity(item),
                        "manual_import".to_string(),
                        "{}".to_string(),
                    )
                    .await
                    .unwrap(),
            );
        }
        store.update_import_statuses(&[]).await.unwrap();
        store
            .update_import_statuses(&[
                scryer_application::ImportStatusUpdate {
                    import_id: ids[0].clone(),
                    status: ImportStatus::Skipped,
                    result_json: Some("{\"settled\":1}".to_string()),
                    keep_completed: false,
                },
                scryer_application::ImportStatusUpdate {
                    import_id: ids[1].clone(),
                    status: ImportStatus::Failed,
                    result_json: None,
                    keep_completed: false,
                },
            ])
            .await
            .unwrap();
        let first = store.get_import_by_id(&ids[0]).await.unwrap().unwrap();
        assert_eq!(first.status, ImportStatus::Skipped);
        assert_eq!(first.result_json.as_deref(), Some("{\"settled\":1}"));
        let second = store.get_import_by_id(&ids[1]).await.unwrap().unwrap();
        assert_eq!(second.status, ImportStatus::Failed);
        let untouched = store.get_import_by_id(&ids[2]).await.unwrap().unwrap();
        assert_eq!(untouched.status, ImportStatus::Pending);
        assert_eq!(untouched.result_json, None);

        // A write that keeps completed imports leaves a completed one alone
        // and writes the others.
        store
            .update_import_status(&ids[2], ImportStatus::Completed, Some("{}".to_string()))
            .await
            .unwrap();
        store
            .update_import_statuses(&[
                scryer_application::ImportStatusUpdate {
                    import_id: ids[2].clone(),
                    status: ImportStatus::Skipped,
                    result_json: Some("{\"late\":1}".to_string()),
                    keep_completed: true,
                },
                scryer_application::ImportStatusUpdate {
                    import_id: ids[1].clone(),
                    status: ImportStatus::Skipped,
                    result_json: Some("{\"late\":1}".to_string()),
                    keep_completed: true,
                },
            ])
            .await
            .unwrap();
        let completed = store.get_import_by_id(&ids[2]).await.unwrap().unwrap();
        assert_eq!(completed.status, ImportStatus::Completed);
        assert_eq!(completed.result_json.as_deref(), Some("{}"));
        let second = store.get_import_by_id(&ids[1]).await.unwrap().unwrap();
        assert_eq!(second.status, ImportStatus::Skipped);
    }

    #[tokio::test]
    async fn deleted_title_cleanup_removes_only_listed_unfinished_imports_and_its_selections() {
        let store = store().await;
        let mut ids = Vec::new();
        for (item, status) in [
            ("pending", ImportStatus::Pending),
            ("running", ImportStatus::Running),
            ("processing", ImportStatus::Processing),
            ("completed", ImportStatus::Completed),
            ("failed", ImportStatus::Failed),
            ("unlisted", ImportStatus::Pending),
        ] {
            let id = store
                .queue_import_request(
                    source_identity(item),
                    "manual_import".to_string(),
                    "{}".to_string(),
                )
                .await
                .unwrap();
            if status != ImportStatus::Pending {
                store.update_import_status(&id, status, None).await.unwrap();
            }
            ids.push(id);
        }
        let listed = ids[..5].to_vec();
        assert_eq!(store.delete_unfinished_imports(&listed).await.unwrap(), 3);
        for (index, id) in ids.iter().enumerate() {
            let survives = store.get_import_by_id(id).await.unwrap().is_some();
            assert_eq!(survives, index >= 3, "import {index}");
        }
        assert_eq!(store.delete_unfinished_imports(&[]).await.unwrap(), 0);

        let mut deleted = selection("deleted-title-selection", source_identity("sel-a"));
        deleted.candidates = vec![ManualImportSelectionCandidate {
            id: "candidate-a".to_string(),
            canonical_path: "/downloads/release/a.mkv".to_string(),
            size_bytes: None,
        }];
        let mut kept = selection("kept-title-selection", source_identity("sel-b"));
        kept.title_id = "title-2".to_string();
        kept.candidates = vec![ManualImportSelectionCandidate {
            id: "candidate-b".to_string(),
            canonical_path: "/downloads/release/b.mkv".to_string(),
            size_bytes: Some(1_000),
        }];
        store
            .replace_manual_import_selection(deleted)
            .await
            .unwrap();
        store.replace_manual_import_selection(kept).await.unwrap();
        store
            .delete_manual_import_selections_for_title("title-1")
            .await
            .unwrap();
        assert!(
            store
                .get_manual_import_selection("deleted-title-selection", "user-1")
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(candidate_count(&store, "deleted-title-selection").await, 0);
        let kept = store
            .get_manual_import_selection("kept-title-selection", "user-1")
            .await
            .unwrap()
            .expect("another title's selection survives");
        assert_eq!(kept.candidates.len(), 1);
        assert_eq!(
            kept.candidates[0].size_bytes,
            Some(1_000),
            "a candidate keeps the size the preview found"
        );
        assert_eq!(candidate_count(&store, "kept-title-selection").await, 1);
    }

    #[tokio::test]
    async fn imports_load_for_more_identities_than_one_query_allows() {
        let store = store().await;
        let StoreDatastore::Sqlite { pool, .. } = &store.datastore else {
            panic!("fixture store should be sqlite");
        };
        const IDENTITY_COUNT: usize = 1_200;
        let identity = |index: usize| source_identity(&format!("fixture-job-{index:04}"));
        let insert = "INSERT INTO imports
             (id, source_client_id, source_system, source_ref, import_type, status, created_at, updated_at)
             VALUES (?, 'client-1', 'nzbget', ?, ?, 'completed', ?, ?)";
        let mut tx = pool.begin().await.expect("begin fixture insert");
        // The newer record for the doubled identity is written first so the
        // expected order cannot come from insertion order.
        sqlx::query(insert)
            .bind("import-0000-newer")
            .bind("fixture-job-0000")
            .bind("manual_import")
            .bind("2026-01-02T00:00:00+00:00")
            .bind("2026-01-02T00:00:00+00:00")
            .execute(&mut *tx)
            .await
            .expect("insert newer fixture import");
        for index in 0..IDENTITY_COUNT {
            sqlx::query(insert)
                .bind(format!("import-{index:04}"))
                .bind(format!("fixture-job-{index:04}"))
                .bind("series_download")
                .bind("2026-01-01T00:00:00+00:00")
                .bind("2026-01-01T00:00:00+00:00")
                .execute(&mut *tx)
                .await
                .expect("insert fixture import");
        }
        tx.commit().await.expect("commit fixture insert");

        // The doubled identity is requested again at the end so it falls in
        // both the first and the last chunk.
        let mut identities = Vec::from_fn(IDENTITY_COUNT, identity);
        identities.push(identity(0));

        let records = store
            .list_imports_for_identities(&identities)
            .await
            .expect("load imports for every identity");

        assert_eq!(records.len(), IDENTITY_COUNT + 1);
        // Reduce the way the queue enrichment does: first record per identity.
        let mut newest = std::collections::HashMap::new();
        for record in &records {
            let key = ClientJobLocator::new(
                record.source_client_id.as_deref(),
                &record.source_system,
                &record.source_ref,
            );
            newest.entry(key).or_insert(record);
        }
        assert_eq!(newest.len(), IDENTITY_COUNT);
        for index in 0..IDENTITY_COUNT {
            let record = newest
                .get(&identity(index))
                .unwrap_or_else(|| panic!("missing import for identity {index}"));
            let expected_id = if index == 0 {
                "import-0000-newer".to_string()
            } else {
                format!("import-{index:04}")
            };
            assert_eq!(record.id, expected_id);
        }
    }

    #[tokio::test]
    async fn completed_manual_import_ids_and_batched_read_match_the_full_list() {
        let store = store().await;
        let mut n = 0;
        for import_type in [ImportType::ManualImport.as_str(), "tv_download"] {
            for status in ["completed", "pending", "failed"] {
                for minute in [1, 5, 5, 9, 30] {
                    n += 1;
                    sqlx::query(
                        "INSERT INTO imports
                         (id, source_client_id, source_system, source_ref, import_type, status,
                          payload_json, result_json, created_at, updated_at)
                         VALUES (?, 'client-1', 'nzbget', ?, ?, ?, '{}', '{\"ok\":true}', ?, ?)",
                    )
                    .bind(format!("import-{n:03}"))
                    .bind(format!("job-{n:03}"))
                    .bind(import_type)
                    .bind(status)
                    .bind(format!("2026-01-01T00:{minute:02}:00+00:00"))
                    .bind(format!("2026-01-01T00:{minute:02}:00+00:00"))
                    .execute(match &store.datastore {
                        StoreDatastore::Sqlite { pool, .. } => pool,
                        StoreDatastore::Postgres { .. } => unreachable!("sqlite fixture"),
                    })
                    .await
                    .expect("seed import");
                }
            }
        }

        for (updated_after, limit) in [
            ("2026-01-01T00:00:00+00:00", 500),
            ("2026-01-01T00:05:00+00:00", 500),
            ("2026-01-01T00:00:00+00:00", 2),
            ("2026-01-01T01:00:00+00:00", 500),
        ] {
            let updated_after = chrono::DateTime::parse_from_rfc3339(updated_after)
                .unwrap()
                .with_timezone(&Utc);
            let full = store
                .list_completed_manual_imports(updated_after, limit)
                .await
                .expect("full list");
            let ids = store
                .list_completed_manual_import_ids(updated_after, limit)
                .await
                .expect("id list")
                .expect("sql store lists ids");
            let mut by_id = store
                .get_imports_by_ids(&ids)
                .await
                .expect("batched read")
                .into_iter()
                .map(|record| (record.id.clone(), record))
                .collect::<std::collections::HashMap<_, _>>();
            let narrowed = ids
                .iter()
                .filter_map(|id| by_id.remove(id))
                .collect::<Vec<_>>();
            assert_eq!(
                full.iter()
                    .map(|record| record.id.clone())
                    .collect::<Vec<_>>(),
                ids,
                "same ids in the same order"
            );
            assert_eq!(format!("{full:?}"), format!("{narrowed:?}"));
        }
        let absent = store
            .get_imports_by_ids(&["import-absent".to_string()])
            .await
            .expect("batched read");
        assert!(absent.is_empty());
    }

    /// Import history pages the newest imports through the creation-time
    /// index, without sorting the whole table.
    #[tokio::test]
    async fn newest_imports_are_read_through_the_creation_time_index() {
        let store = store().await;
        let migration =
            include_str!("../../../../scryer/src/db/migrations/0357_imports_created_at_index.sql");
        SqlRuntime::execute(store.datastore.read_exec(), migration, &[])
            .await
            .expect("index migration should apply");
        let plan = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {}", newest_imports_sql()),
            &[SqlArg::I64(25)],
        )
        .await
        .expect("query plan should read")
        .iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect::<Vec<_>>();
        assert!(
            plan.iter()
                .any(|line| line == "SCAN imports USING INDEX idx_imports_created_at"),
            "the newest imports must be read through the index: {plan:#?}"
        );
        assert!(
            !plan.iter().any(|line| line.contains("TEMP B-TREE")),
            "the imports must not be sorted: {plan:#?}"
        );
    }
}
