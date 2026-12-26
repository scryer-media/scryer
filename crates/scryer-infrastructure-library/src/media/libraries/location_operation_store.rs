//! Persistence for location operations (migration 0218, plan D5/D7).
//!
//! One store behind all six operation types: the operation row, its per-title
//! checkpoints, its per-file verification records, and the ownership registry
//! the concurrency guard reads. Dual-engine through [`SqlRuntime`], following
//! the `workflow_operation_store` precedent.
//!
//! # Column mappings worth knowing
//!
//! - A checkpoint row is written when its title *starts*, so `created_at` is the
//!   title's start instant and `checkpointed_at` is the instant it settled.
//! - One explanation, one column. A checkpoint's detail goes to `blocked_reason`
//!   for a blocked title, to `failure_reason` for a failed one, and to `note`
//!   otherwise (the completed-with-warnings case). A verification's detail goes
//!   to `fallback_reason` when the quick floor was a fallback, to
//!   `failure_reason` when the outcome refuses source removal, and to `detail`
//!   otherwise. Reads take whichever column is populated, so a row written with
//!   any of them NULL still reads back.
//! - The operation row carries the FR-091 outcome counters (`merge_count`,
//!   `dedup_count`, `rename_count`, `no_op_count`, `unresolved_count`) next to
//!   the volume counters, so `LocationOperationCounters` round-trips whole.
//! - `move_crc` is TEXT: the CRC is a `u64` and would not survive a signed
//!   64-bit integer column, so it is stored as its decimal string.

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::location::classify::TitleLocationClass;
use scryer_application::location::model::{
    AppliedVerificationDepth, FileVerificationOutcome, FileVerificationRecord,
    LocationExecutionMode, LocationOperation, LocationOperationCounters, LocationOperationState,
    LocationOperationType, LocationReasonCode, MoveCrcAlgorithm, StreamedContentHashes,
    TitleCheckpoint, TitleCheckpointPlacement, TitleCheckpointState, VerificationDepth,
};
use scryer_application::location::ownership_guard::{
    GuardedAction, OwnedEntity, OwnershipConflict,
};
use scryer_application::{
    AppError, AppResult, LocationOperationProgress, LocationOperationRepository,
    LocationOwnershipClaim, LocationOwnershipOutcome,
};
use std::collections::BTreeSet;

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

const OPERATION_COLUMNS: &str = "id, operation_type, execution_mode, state, initiated_by_user_id,
    source_library_id, source_root_id, destination_library_id, destination_root_id,
    plan_fingerprint, verification_depth, verification_fallback_count,
    title_total, title_completed_count, title_blocked_count,
    file_total, file_completed_count, bytes_total, bytes_completed,
    merge_count, dedup_count, rename_count, no_op_count, unresolved_count,
    job_run_id, workflow_operation_id, cancel_requested, cancel_requested_at,
    failure_reason, reason_code, confirmed_at, started_at, completed_at, created_at, updated_at";

const CHECKPOINT_COLUMNS: &str =
    "c.operation_id, c.title_id, c.sequence, c.state, c.classification,
    c.source_library_id, c.source_root_id, c.source_folder_path,
    c.destination_library_id, c.destination_root_id, c.destination_folder_path,
    c.merged_into_title_id, c.file_total, c.file_completed_count, c.bytes_total,
    c.bytes_completed, c.blocked_reason, c.failure_reason, c.note, c.reason_code,
    c.checkpointed_at, c.created_at, c.updated_at";

const VERIFICATION_COLUMNS: &str = "id, operation_id, title_id, media_file_id, source_path,
    destination_path, size_bytes, requested_depth, applied_depth, fell_back, fallback_reason,
    outcome, move_crc, move_crc_algorithm, full_blake3, failure_reason, detail, content_matched,
    verified_at";

/// States an operation can no longer be cancelled or resumed from.
const TERMINAL_STATES: &str = "'completed', 'completed_with_warnings', 'canceled', 'failed'";

use scryer_infrastructure_sql::compressed_blob::LOCATION_PLAN_MAX_BYTES as PLAN_MAX_BYTES;

/// Compresses a confirmed plan off the async runtime: a large plan is
/// megabytes of JSON.
async fn encode_plan(plan_json: String) -> AppResult<Vec<u8>> {
    tokio::task::spawn_blocking(move || {
        scryer_infrastructure_sql::compressed_blob::compress_text(&plan_json, PLAN_MAX_BYTES)
    })
    .await
    .map_err(|error| AppError::Repository(format!("plan compression task failed: {error}")))?
}

/// Restores a stored plan off the async runtime. Plans copied by the
/// migration are plain JSON bytes; every later one is a zstd frame.
async fn decode_plan(stored: Vec<u8>) -> AppResult<String> {
    tokio::task::spawn_blocking(move || {
        scryer_infrastructure_sql::compressed_blob::decompress_text(&stored, PLAN_MAX_BYTES)
    })
    .await
    .map_err(|error| AppError::Repository(format!("plan decompression task failed: {error}")))?
}

const CREATE_LOCATION_OPERATION_SQL: &str = "INSERT INTO location_operations
     (id, operation_type, execution_mode, state, initiated_by_user_id,
      source_library_id, source_root_id, destination_library_id, destination_root_id,
      plan_fingerprint, verification_depth, verification_fallback_count,
      title_total, title_completed_count, title_blocked_count,
      file_total, file_completed_count, bytes_total, bytes_completed,
      merge_count, dedup_count, rename_count, no_op_count, unresolved_count,
      job_run_id, workflow_operation_id, cancel_requested, cancel_requested_at,
      failure_reason, reason_code, confirmed_at, started_at, completed_at, created_at,
      updated_at, recovery_key)
     VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {},
             {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})";

const PLAN_UPSERT: &str =
    "INSERT INTO location_operation_plans (operation_id, plan) VALUES ({}, {})
     ON CONFLICT(operation_id) DO UPDATE SET plan = excluded.plan";

#[derive(Clone)]
pub struct LocationOperationStore {
    datastore: StoreDatastore,
}

/// One verification record's upsert, idempotent on (operation, destination
/// path) — the 0206 unique index.
const VERIFICATION_UPSERT: &str = "INSERT INTO location_operation_verifications
             (id, operation_id, title_id, media_file_id, source_path, destination_path,
              size_bytes, requested_depth, applied_depth, fell_back, fallback_reason,
              outcome, move_crc, move_crc_algorithm, full_blake3, failure_reason, detail,
              content_matched, verified_at)
             VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
             ON CONFLICT(operation_id, destination_path) DO UPDATE SET
                title_id = excluded.title_id,
                media_file_id = excluded.media_file_id,
                source_path = excluded.source_path,
                size_bytes = excluded.size_bytes,
                requested_depth = excluded.requested_depth,
                applied_depth = excluded.applied_depth,
                fell_back = excluded.fell_back,
                fallback_reason = excluded.fallback_reason,
                outcome = excluded.outcome,
                move_crc = excluded.move_crc,
                move_crc_algorithm = excluded.move_crc_algorithm,
                full_blake3 = excluded.full_blake3,
                failure_reason = excluded.failure_reason,
                detail = excluded.detail,
                content_matched = excluded.content_matched,
                verified_at = excluded.verified_at";

fn verification_upsert_args(record: &FileVerificationRecord) -> Vec<SqlArg> {
    let fell_back = record.depth.fell_back;
    // One explanation, one column: why the quick floor was used, why the
    // destination was not accepted, or how a clean verification was proven.
    let (fallback_reason, failure_reason, detail) = if fell_back {
        (record.detail.clone(), None, None)
    } else if record.outcome.permits_source_removal() {
        (None, None, record.detail.clone())
    } else {
        (None, record.detail.clone(), None)
    };
    let hashes = record.hashes.as_ref();

    vec![
        SqlArg::Text(uuid::Uuid::new_v4().to_string()),
        SqlArg::Text(record.operation_id.clone()),
        SqlArg::Text(record.title_id.clone()),
        SqlArg::OptText(record.media_file_id.clone()),
        SqlArg::Text(record.source_path.clone()),
        SqlArg::Text(record.destination_path.clone()),
        SqlArg::I64(hashes.map_or_default(|hashes| hashes.size_bytes as i64)),
        SqlArg::Text(record.depth.requested.as_str().to_string()),
        SqlArg::Text(record.depth.applied.as_str().to_string()),
        SqlArg::Bool(fell_back),
        SqlArg::OptText(fallback_reason),
        SqlArg::Text(record.outcome.as_str().to_string()),
        SqlArg::OptText(hashes.map(|hashes| hashes.move_crc.to_string())),
        SqlArg::OptText(hashes.map(|hashes| hashes.crc_algorithm.as_str().to_string())),
        SqlArg::OptText(hashes.map(|hashes| hashes.full_blake3.clone())),
        SqlArg::OptText(failure_reason),
        SqlArg::OptText(detail),
        SqlArg::Bool(record.content_matched),
        SqlArg::Timestamp(record.verified_at),
    ]
}

#[cfg(test)]
#[path = "location_operation_store/tests.rs"]
mod resolution_tests;

/// How many times a recovery commit reads the stored plan before it gives up
/// on one that keeps being replaced underneath it.
const RECOVERY_PLAN_EVIDENCE_READS: usize = 3;

/// What a stored recovery plan proves about the plan a caller wants to
/// commit, worked out before the writer gate is taken.
struct StoredRecoveryPlanEvidence {
    /// The stored bytes the verdict was reached from. It holds for these
    /// bytes and no others.
    stored: Vec<u8>,
    /// Whether the stored plan decodes to the caller's plan, or why it could
    /// not be decoded.
    matches: AppResult<bool>,
}

enum RecoveryCommitStep {
    /// The commit ran to its end: the stored event, or `None` for a recovery
    /// that was already committed.
    Settled(Option<Box<scryer_domain::DomainEvent>>),
    /// The stored plan is not the one the evidence was read from, so nothing
    /// was decided.
    StoredPlanChanged,
}

impl LocationOperationStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }

    /// Reads the stored plan and compares it with `plan` off the writer gate
    /// and off the async runtime. `None` when no plan is stored.
    async fn stored_recovery_plan_evidence(
        &self,
        operation_id: &str,
        plan: &std::sync::Arc<scryer_application::location::title_folder_recovery::RecoveryPlan>,
    ) -> AppResult<Option<StoredRecoveryPlanEvidence>> {
        let Some(stored) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT plan FROM location_operation_plans WHERE operation_id = {}",
            &[SqlArg::Text(operation_id.to_owned())],
        )
        .await?
        .and_then(|row| row.opt_bytes("plan").transpose())
        .transpose()?
        else {
            return Ok(None);
        };
        let plan = std::sync::Arc::clone(plan);
        let (stored, matches) = tokio::task::spawn_blocking(move || {
            let matches = scryer_infrastructure_sql::compressed_blob::decompress_text(
                &stored,
                PLAN_MAX_BYTES,
            )
            .and_then(|json| {
                scryer_codec::json::from_str::<
                    scryer_application::location::title_folder_recovery::RecoveryPlan,
                >(&json)
                .map_err(|e| AppError::Validation(e.to_string()))
            })
            .map(|persisted| persisted == *plan);
            (stored, matches)
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("plan decompression task failed: {error}"))
        })?;
        Ok(Some(StoredRecoveryPlanEvidence { stored, matches }))
    }
}

#[async_trait]
impl LocationOperationRepository for LocationOperationStore {
    async fn recovery_catalog(
        &self,
    ) -> AppResult<scryer_application::location::title_folder_recovery::RecoveryCatalog> {
        SqlRuntime::run_in_transaction(&self.datastore, "read_recovery_catalog", |tx| {
            Box::pin(async move { recovery_catalog_tx(tx).await })
        })
        .await
    }

    async fn reserve_recovery_staging(
        &self,
        operation_id: &str,
        file: &scryer_application::location::title_folder_recovery::RecoveryFile,
        staging_path: &str,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(&self.datastore, "reserve_recovery_staging",
            "INSERT INTO location_recovery_staging (id, operation_id, media_file_id, source_path, destination_path, staging_path) VALUES ({}, {}, {}, {}, {}, {})",
            vec![SqlArg::Text(scryer_domain::Id::new().0), SqlArg::Text(operation_id.into()), SqlArg::Text(file.media.id.clone()),
                 SqlArg::Text(file.media.file_path.clone()), SqlArg::Text(file.destination.clone()), SqlArg::Text(staging_path.into())]).await?;
        Ok(())
    }
    async fn recovery_staging_paths(&self, operation_id: &str) -> AppResult<Vec<String>> {
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(),
            "SELECT staging_path FROM location_recovery_staging WHERE operation_id = {} LIMIT 100001",
            &[SqlArg::Text(operation_id.into())]).await?;
        if rows.len() > 100000 {
            return Err(AppError::validation_refused(
                crate::error_reasons::RecoveryReason::StagingEvidenceLimitExceeded,
                "Recovery staging evidence limit exceeded",
            ));
        }
        rows.into_iter()
            .map(|row| row.text("staging_path"))
            .collect()
    }
    async fn replace_recovery_plan(&self, operation_id: &str, plan_json: &str) -> AppResult<()> {
        use scryer_application::location::title_folder_recovery::RecoveryPlan;
        let plan: RecoveryPlan = scryer_codec::json::from_str(plan_json)
            .map_err(|e| AppError::Validation(e.to_string()))?;
        if plan.operation_id() != operation_id {
            return Err(AppError::validation_refused(
                crate::error_reasons::RecoveryReason::IdentityChanged,
                "Recovery identity changed",
            ));
        }
        let work = plan.work();
        let operation_id = operation_id.to_owned();
        let fingerprint = blake3::hash(plan_json.as_bytes()).to_hex().to_string();
        let stored_plan = encode_plan(plan_json.to_owned()).await?;
        SqlRuntime::run_in_transaction(&self.datastore, "replace_recovery_plan", move |tx| {
            let plan = plan.clone(); let work = work.clone(); let operation_id = operation_id.clone();
            let fingerprint = fingerprint.clone(); let stored_plan = stored_plan.clone();
            Box::pin(async move {
        let changed = SqlRuntime::execute(SqlExec::Tx(tx),
            "UPDATE location_operations SET plan_fingerprint = {}, source_root_id = {}, destination_root_id = {}, file_total = {}, bytes_total = {}, updated_at = {} WHERE id = {} AND operation_type = 'title_folder_recovery' AND recovery_committed_at IS NULL AND state IN ('failed', 'canceled')",
            &[SqlArg::Text(fingerprint),
                SqlArg::Text(plan.title.root_folder_id), SqlArg::OptText(plan.destination_root.map(|root| root.id)),
                SqlArg::I64(work.files_total()), SqlArg::I64(work.bytes_total()), SqlArg::Timestamp(Utc::now()), SqlArg::Text(operation_id.clone())]).await?;
        if changed != 1 {
            return Err(AppError::validation_refused(crate::error_reasons::RecoveryReason::NotReplannable, "Recovery cannot be replanned in its current state"));
        }
        SqlRuntime::execute(SqlExec::Tx(tx), PLAN_UPSERT,
            &[SqlArg::Text(operation_id.clone()), SqlArg::OptBytes(Some(stored_plan))]).await?;
        // Retain destination bytes and staging evidence, but never let an old
        // receipt skip verification under a newly accepted plan.
        SqlRuntime::execute(SqlExec::Tx(tx), "DELETE FROM location_operation_verifications WHERE operation_id = {}",
            &[SqlArg::Text(operation_id)]).await?;
        Ok(())
            })
        }).await
    }

    async fn recovery_committed(&self, operation_id: &str) -> AppResult<bool> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT recovery_committed_at FROM location_operations WHERE id = {}",
            &[SqlArg::Text(operation_id.into())],
        )
        .await?;
        row.map(|row| {
            row.opt_timestamp("recovery_committed_at")
                .map(|t| t.is_some())
        })
        .transpose()
        .map(|v| v.unwrap_or(false))
    }

    async fn commit_title_folder_recovery(
        &self,
        operation_id: &str,
        plan: &scryer_application::location::title_folder_recovery::RecoveryPlan,
        event: &scryer_domain::NewDomainEvent,
    ) -> AppResult<Option<scryer_domain::DomainEvent>> {
        let operation_id = operation_id.to_owned();
        let plan = std::sync::Arc::new(plan.clone());
        // Serialized and compressed here so the transaction only binds it.
        let event = std::sync::Arc::new(crate::workflow::stores::prepare_domain_event(event)?);
        let scope = crate::media::titles::store::TitleFolderWriteScope::open();
        let proof = scope.proof();
        let mut evidence_reads_left = RECOVERY_PLAN_EVIDENCE_READS;
        let result = loop {
            // Decoding and comparing the stored plan is megabytes of work, so
            // it happens before the writer gate is taken. The transaction
            // then only has to find the same stored bytes.
            let evidence = match self
                .stored_recovery_plan_evidence(&operation_id, &plan)
                .await
            {
                Ok(evidence) => std::sync::Arc::new(evidence),
                Err(error) => break Err(error),
            };
            evidence_reads_left -= 1;
            let step = SqlRuntime::run_in_transaction(&self.datastore, "commit_title_folder_recovery", |tx| {
            let operation_id = operation_id.clone();
            let plan = std::sync::Arc::clone(&plan);
            let event = std::sync::Arc::clone(&event);
            let proof = proof.clone();
            let evidence = std::sync::Arc::clone(&evidence);
            Box::pin(async move {
                // Acquire the write lock before taking the validation snapshot.
                SqlRuntime::execute(SqlExec::Tx(tx),
                    "UPDATE location_operations SET updated_at = updated_at WHERE id = {}",
                    &[SqlArg::Text(operation_id.clone())]).await?;
                let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT recovery_committed_at, operation_type, execution_mode, cancel_requested, verification_depth FROM location_operations WHERE id = {}",
                    &[SqlArg::Text(operation_id.clone())]).await?
                    .ok_or_else(|| AppError::validation_refused(crate::error_reasons::RecoveryReason::OperationNotFound, "Recovery operation no longer exists"))?;
                if row.text("operation_type")? != "title_folder_recovery" || row.text("execution_mode")? != "copy_preserve_sources" {
                    return Err(AppError::validation_refused(crate::error_reasons::RecoveryReason::OperationInvalid, "Invalid recovery operation"));
                }
                if row.opt_timestamp("recovery_committed_at")?.is_some() { return Ok(RecoveryCommitStep::Settled(None)); }
                if row.bool("cancel_requested")? { return Err(AppError::validation_refused(crate::error_reasons::RecoveryReason::CanceledBeforeCommit, "Recovery canceled before catalog commit; original mappings preserved")); }
                // A receipt is applied at the operation's depth or deeper: a
                // full receipt always counts, a quick one only for a quick
                // operation. A full receipt carries its full hash.
                let operation_depth = row.text("verification_depth")?;
                let stored_plan = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT plan FROM location_operation_plans WHERE operation_id = {}",
                    &[SqlArg::Text(operation_id.clone())]).await?
                    .and_then(|row| row.opt_bytes("plan").transpose())
                    .transpose()?
                    .ok_or_else(|| AppError::Repository(format!("location operation {operation_id} has no stored plan")))?;
                // The evidence speaks only for the bytes it was read from. A
                // plan stored since then is judged again outside the gate.
                let evidence = match &*evidence {
                    Some(evidence) if evidence.stored == stored_plan => evidence,
                    _ => return Ok(RecoveryCommitStep::StoredPlanChanged),
                };
                if !evidence.matches.clone()? || plan.unresolved.is_some() {
                    return Err(AppError::validation_refused(crate::error_reasons::RecoveryReason::PlanUnresolved, "Recovery plan changed or remains unresolved"));
                }
                if matches!(tx, crate::queries::sql_runtime::SqlTx::Postgres(_)) {
                    // The folder write lock comes before the table locks, in the
                    // order every other folder writer takes it.
                    crate::media::titles::store::lock_title_folder_writes_tx(tx, &plan.title.id).await?;
                    SqlRuntime::execute(SqlExec::Tx(tx), "LOCK TABLE titles, library_roots, media_files IN SHARE ROW EXCLUSIVE MODE", &[]).await?;
                }
                let catalog = recovery_catalog_tx(tx).await?;
                scryer_application::location::title_folder_recovery::validate_catalog(&plan, &catalog)?;
                let root = plan.destination_root.as_ref().ok_or_else(|| AppError::validation_refused(crate::error_reasons::RecoveryReason::RootMissing, "Missing recovery root"))?;
                let title = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT root_folder_id FROM titles WHERE id = {}", &[SqlArg::Text(plan.title.id.clone())]).await?
                    .ok_or_else(|| AppError::validation_refused(crate::error_reasons::RecoveryReason::TitleNotFound, "Title no longer exists"))?;
                if title.text("root_folder_id")? != plan.title.root_folder_id {
                    return Err(AppError::validation_refused(crate::error_reasons::RecoveryReason::SelectedRootChanged, "Selected root changed"));
                }
                for file in &plan.files {
                    let receipt = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                        "SELECT media_file_id, source_path, size_bytes, applied_depth, fell_back, outcome, full_blake3 FROM location_operation_verifications WHERE operation_id = {} AND title_id = {} AND destination_path = {}",
                        &[SqlArg::Text(operation_id.clone()), SqlArg::Text(plan.title.id.clone()), SqlArg::Text(file.destination.clone())]).await?
                        .ok_or_else(|| AppError::validation_refused(crate::error_reasons::RecoveryReason::VerificationReceiptRequired, "Recovery file has no durable verification receipt"))?;
                    if receipt.opt_text("media_file_id")?.as_deref() != Some(file.media.id.as_str())
                        || receipt.text("source_path")? != file.media.file_path
                        || !receipt_depth_holds(
                            &receipt.text("applied_depth")?,
                            &operation_depth,
                            receipt.opt_text("full_blake3")?.as_deref(),
                            receipt.i64("size_bytes")? == file.media.size_bytes,
                        )
                        || receipt.bool("fell_back")?
                        || receipt.text("outcome")? != "verified" {
                        return Err(AppError::validation_refused(crate::error_reasons::RecoveryReason::VerificationMismatch, "Recovery requires matching full verification receipts"));
                    }
                    let changed = SqlRuntime::execute(SqlExec::Tx(tx),
                        "UPDATE media_files SET file_path = {} WHERE id = {} AND title_id = {} AND file_path = {} AND size_bytes = {}",
                        &[SqlArg::Text(file.destination.clone()), SqlArg::Text(file.media.id.clone()),
                          SqlArg::Text(plan.title.id.clone()), SqlArg::Text(file.media.file_path.clone()), SqlArg::I64(file.media.size_bytes)]).await?;
                    if changed != 1 { return Err(AppError::validation_refused(crate::error_reasons::RecoveryReason::MediaChanged, "Media changed during recovery")); }
                }
                let folder_write = match plan.destination.clone() {
                    Some(destination) => scryer_application::TitleFolderWrite::assign(&plan.title.id, destination),
                    None => scryer_application::TitleFolderWrite::clear(&plan.title.id),
                };
                crate::media::titles::store::assign_title_folders_tx(tx, &proof, &[folder_write]).await?;
                SqlRuntime::execute(SqlExec::Tx(tx),
                    "UPDATE titles SET root_folder_id = {}, updated_at = {} WHERE id = {}",
                    &[SqlArg::Text(root.id.clone()), SqlArg::Timestamp(Utc::now()), SqlArg::Text(plan.title.id.clone())]).await?;
                // Only the conflict at the now-authoritatively owned folder is
                // obsolete. Other pending items and ignored decisions survive.
                SqlRuntime::execute(SqlExec::Tx(tx),
                    "DELETE FROM library_scan_unmatched_items WHERE library_id = {} AND title_id = {} AND item_path = {} AND status = 'pending' AND reason_code = 'title_already_owns_another_folder'",
                    &[SqlArg::Text(plan.title.library_id.clone()), SqlArg::Text(plan.title.id.clone()), SqlArg::OptText(plan.destination.clone())]).await?;
                let stored = crate::workflow::stores::append_prepared_domain_event_tx(tx, &event).await?;
                SqlRuntime::execute(SqlExec::Tx(tx),
                    "UPDATE location_operations SET recovery_committed_at = {} WHERE id = {}",
                    &[SqlArg::Timestamp(Utc::now()), SqlArg::Text(operation_id)]).await?;
                Ok(RecoveryCommitStep::Settled(Some(Box::new(stored))))
            })
            }).await;
            match step {
                Ok(RecoveryCommitStep::Settled(stored)) => break Ok(stored.map(|event| *event)),
                Ok(RecoveryCommitStep::StoredPlanChanged) if evidence_reads_left > 0 => {}
                Ok(RecoveryCommitStep::StoredPlanChanged) => {
                    break Err(AppError::validation_refused(
                        crate::error_reasons::RecoveryReason::PlanUnresolved,
                        "Recovery plan changed or remains unresolved",
                    ));
                }
                Err(error) => break Err(error),
            }
        };
        drop(scope);
        result
    }

    async fn save_file_resolution(
        &self,
        record: &scryer_application::location::resolution::FileResolution,
    ) -> AppResult<()> {
        let json = scryer_codec::json::to_string(record)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        SqlRuntime::execute_write(&self.datastore, "save_file_resolution",
            "INSERT INTO location_file_resolutions (operation_id, title_id, source_path, resolution_json) VALUES ({}, {}, {}, {}) ON CONFLICT (operation_id, title_id, source_path) DO UPDATE SET resolution_json = excluded.resolution_json",
            vec![SqlArg::Text(record.operation_id.clone()), SqlArg::Text(record.title_id.clone()), SqlArg::Text(record.source_path.clone()), SqlArg::Text(json)]).await?;
        Ok(())
    }

    async fn file_resolutions_for_sources(
        &self,
        operation_id: &str,
        title_id: &str,
        sources: &[String],
    ) -> AppResult<Vec<scryer_application::location::resolution::FileResolution>> {
        if sources.is_empty() {
            return Ok(Vec::new());
        }
        let mut args = vec![
            SqlArg::Text(operation_id.into()),
            SqlArg::Text(title_id.into()),
        ];
        args.extend(sources.iter().cloned().map(SqlArg::Text));
        let placeholders = vec!["{}"; sources.len()].join(", ");
        SqlRuntime::fetch_all(self.datastore.read_exec(), &format!("SELECT resolution_json FROM location_file_resolutions WHERE operation_id = {{}} AND title_id = {{}} AND source_path IN ({placeholders})"), &args).await?
            .into_iter().map(|row| scryer_codec::json::from_str(&row.text("resolution_json")?).map_err(|error| AppError::Repository(error.to_string()))).collect()
    }

    async fn file_resolutions(
        &self,
        operation_id: &str,
        title_id: &str,
    ) -> AppResult<Vec<scryer_application::location::resolution::FileResolution>> {
        SqlRuntime::fetch_all(self.datastore.read_exec(),
            "SELECT resolution_json FROM location_file_resolutions WHERE operation_id = {} AND title_id = {}",
            &[SqlArg::Text(operation_id.into()), SqlArg::Text(title_id.into())]).await?
            .into_iter().map(|row| scryer_codec::json::from_str(&row.text("resolution_json")?).map_err(|error| AppError::Repository(error.to_string()))).collect()
    }
    async fn allocate_transfer_generation(&self) -> AppResult<i64> {
        SqlRuntime::execute_write(
            &self.datastore,
            "advance_transfer_generation",
            "UPDATE location_transfer_runtime SET generation = generation + 1 WHERE id = 1",
            vec![],
        )
        .await?;
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT generation FROM location_transfer_runtime WHERE id = 1",
            &[],
        )
        .await?
        .ok_or_else(|| AppError::Repository("transfer generation is missing".into()))?;
        row.i64("generation")
    }

    async fn transfer_titles_initialized(&self, operation_id: &str) -> AppResult<bool> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT titles_initialized FROM location_transfer_progress WHERE operation_id = {}",
            &[SqlArg::Text(operation_id.to_owned())],
        )
        .await?
        .map(|row| row.bool("titles_initialized"))
        .transpose()
        .map(|value| value.unwrap_or(false))
    }

    async fn mark_transfer_titles_initialized(&self, operation_id: &str) -> AppResult<()> {
        SqlRuntime::execute_write(&self.datastore, "mark_transfer_titles_initialized",
            "INSERT INTO location_transfer_progress (operation_id, progress_basis_points, titles_initialized) VALUES ({}, 0, TRUE)
             ON CONFLICT(operation_id) DO UPDATE SET titles_initialized = TRUE", vec![SqlArg::Text(operation_id.to_owned())]).await?;
        Ok(())
    }

    async fn transfer_high_water(&self, operation_id: &str) -> AppResult<i64> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT progress_basis_points FROM location_transfer_progress WHERE operation_id = {}",
            &[SqlArg::Text(operation_id.to_owned())],
        )
        .await?;
        row.map(|row| row.i64("progress_basis_points"))
            .transpose()
            .map(|value| value.unwrap_or(0))
    }

    async fn save_transfer_high_water(
        &self,
        operation_id: &str,
        basis_points: i64,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(&self.datastore, "save_transfer_high_water",
            "INSERT INTO location_transfer_progress (operation_id, progress_basis_points) VALUES ({}, {})
             ON CONFLICT(operation_id) DO UPDATE SET progress_basis_points = CASE
             WHEN excluded.progress_basis_points > location_transfer_progress.progress_basis_points
             THEN excluded.progress_basis_points ELSE location_transfer_progress.progress_basis_points END",
            vec![SqlArg::Text(operation_id.to_owned()), SqlArg::I64(basis_points.clamp(0, 10_000))]).await?;
        Ok(())
    }

    async fn seed_transfer_titles(
        &self,
        operation_id: &str,
        titles: &[scryer_application::location::live::TransferTitle],
    ) -> AppResult<()> {
        // Five binds per row; stay below SQLite's conservative bind limit.
        for chunk in titles.chunks(100) {
            let mut args = Vec::with_capacity(chunk.len() * 5);
            for title in chunk {
                let json = scryer_codec::json::to_string(title)
                    .map_err(|error| AppError::Repository(error.to_string()))?;
                args.extend([
                    SqlArg::Text(operation_id.to_owned()),
                    SqlArg::Text(title.title_id.clone()),
                    SqlArg::I64(title.sequence),
                    SqlArg::I64(title.rank()),
                    SqlArg::Text(json),
                ]);
            }
            let values = vec!["({}, {}, {}, {}, {})"; chunk.len()].join(", ");
            SqlRuntime::execute_write(
                &self.datastore,
                "seed_transfer_titles",
                &format!(
                    "INSERT INTO location_transfer_titles
                     (operation_id, title_id, sequence, hot_rank, summary_json)
                     VALUES {values} ON CONFLICT(operation_id, title_id) DO NOTHING"
                ),
                args,
            )
            .await?;
        }
        Ok(())
    }

    async fn upsert_transfer_title(
        &self,
        operation_id: &str,
        title: &scryer_application::location::live::TransferTitle,
    ) -> AppResult<()> {
        let json = scryer_codec::json::to_string(title)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        SqlRuntime::execute_write(&self.datastore, "upsert_transfer_title",
            "INSERT INTO location_transfer_titles (operation_id, title_id, sequence, hot_rank, summary_json)
             VALUES ({}, {}, {}, {}, {}) ON CONFLICT(operation_id, title_id) DO UPDATE SET
             sequence = excluded.sequence, hot_rank = excluded.hot_rank, summary_json = excluded.summary_json",
            vec![SqlArg::Text(operation_id.to_owned()), SqlArg::Text(title.title_id.clone()),
                SqlArg::I64(title.sequence), SqlArg::I64(title.rank()), SqlArg::Text(json)]).await?;
        Ok(())
    }

    async fn upsert_transfer_titles(
        &self,
        operation_id: &str,
        titles: &[scryer_application::location::live::TransferTitle],
    ) -> AppResult<()> {
        // Five binds per row; stay below SQLite's conservative bind limit.
        for chunk in titles.chunks(100) {
            let mut args = Vec::with_capacity(chunk.len() * 5);
            for title in chunk {
                let json = scryer_codec::json::to_string(title)
                    .map_err(|error| AppError::Repository(error.to_string()))?;
                args.extend([
                    SqlArg::Text(operation_id.to_owned()),
                    SqlArg::Text(title.title_id.clone()),
                    SqlArg::I64(title.sequence),
                    SqlArg::I64(title.rank()),
                    SqlArg::Text(json),
                ]);
            }
            let values = vec!["({}, {}, {}, {}, {})"; chunk.len()].join(", ");
            SqlRuntime::execute_write(
                &self.datastore,
                "upsert_transfer_titles",
                &format!(
                    "INSERT INTO location_transfer_titles
                     (operation_id, title_id, sequence, hot_rank, summary_json)
                     VALUES {values} ON CONFLICT(operation_id, title_id) DO UPDATE SET
                     sequence = excluded.sequence, hot_rank = excluded.hot_rank,
                     summary_json = excluded.summary_json"
                ),
                args,
            )
            .await?;
        }
        Ok(())
    }

    async fn transfer_title_page(
        &self,
        operation_id: &str,
        offset: i64,
        limit: i64,
    ) -> AppResult<Vec<scryer_application::location::live::TransferTitle>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT summary_json FROM location_transfer_titles WHERE operation_id = {}
             ORDER BY hot_rank, sequence, title_id LIMIT {} OFFSET {}",
            &[
                SqlArg::Text(operation_id.to_owned()),
                SqlArg::I64(limit.clamp(1, 200)),
                SqlArg::I64(offset.max(0)),
            ],
        )
        .await?
        .iter()
        .map(|row| {
            scryer_codec::json::from_str(&row.text("summary_json")?)
                .map_err(|error| AppError::Repository(error.to_string()))
        })
        .collect()
    }

    async fn transfer_title_count(&self, operation_id: &str) -> AppResult<i64> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM location_transfer_titles WHERE operation_id = {}",
            &[SqlArg::Text(operation_id.to_owned())],
        )
        .await?
        .ok_or_else(|| AppError::Repository("transfer title count is missing".into()))?
        .i64("count")
    }

    async fn transfer_title(
        &self,
        operation_id: &str,
        title_id: &str,
    ) -> AppResult<Option<scryer_application::location::live::TransferTitle>> {
        SqlRuntime::fetch_optional(self.datastore.read_exec(),
            "SELECT summary_json FROM location_transfer_titles WHERE operation_id = {} AND title_id = {}",
            &[SqlArg::Text(operation_id.to_owned()), SqlArg::Text(title_id.to_owned())]).await?
            .map(|row| scryer_codec::json::from_str(&row.text("summary_json")?).map_err(|error| AppError::Repository(error.to_string()))).transpose()
    }

    async fn create_location_operation(
        &self,
        operation: &LocationOperation,
        plan_json: Option<&str>,
    ) -> AppResult<()> {
        let plan_args: Option<std::sync::Arc<[SqlArg]>> = match plan_json {
            Some(plan_json) => Some(std::sync::Arc::from(vec![
                SqlArg::Text(operation.id.clone()),
                SqlArg::OptBytes(Some(encode_plan(plan_json.to_owned()).await?)),
            ])),
            None => None,
        };
        let operation_args: std::sync::Arc<[SqlArg]> = std::sync::Arc::from(vec![
            SqlArg::Text(operation.id.clone()),
            SqlArg::Text(operation.operation_type.as_str().to_string()),
            SqlArg::Text(operation.mode.as_str().to_string()),
            SqlArg::Text(operation.state.as_str().to_string()),
            SqlArg::OptText(operation.initiated_by_user_id.clone()),
            SqlArg::OptText(operation.source_library_id.clone()),
            SqlArg::OptText(operation.source_root_id.clone()),
            SqlArg::OptText(operation.destination_library_id.clone()),
            SqlArg::OptText(operation.destination_root_id.clone()),
            SqlArg::Text(operation.plan_fingerprint.clone()),
            SqlArg::Text(operation.verification_depth.as_str().to_string()),
            SqlArg::I64(operation.verification_fallback_count),
            SqlArg::I64(operation.counters.titles_total),
            SqlArg::I64(operation.counters.titles_processed),
            SqlArg::I64(operation.counters.titles_blocked),
            SqlArg::I64(operation.counters.files_total),
            SqlArg::I64(operation.counters.files_processed),
            SqlArg::I64(operation.counters.bytes_total),
            SqlArg::I64(operation.counters.bytes_processed),
            SqlArg::I64(operation.counters.merges),
            SqlArg::I64(operation.counters.dedups),
            SqlArg::I64(operation.counters.renames),
            SqlArg::I64(operation.counters.no_ops),
            SqlArg::I64(operation.counters.unresolved),
            SqlArg::OptText(operation.job_run_id.clone()),
            SqlArg::OptText(operation.workflow_operation_id.clone()),
            SqlArg::Bool(operation.cancel_requested),
            SqlArg::OptTimestamp(operation.cancel_requested_at),
            SqlArg::OptText(operation.detail.clone()),
            SqlArg::OptText(operation.reason_code.map(|code| code.as_str().to_string())),
            SqlArg::OptTimestamp(operation.confirmed_at),
            SqlArg::OptTimestamp(operation.started_at),
            SqlArg::OptTimestamp(operation.completed_at),
            SqlArg::Timestamp(operation.created_at),
            SqlArg::Timestamp(operation.updated_at),
            SqlArg::OptText(
                (operation.operation_type == LocationOperationType::TitleFolderRecovery)
                    .then(|| operation.id.clone()),
            ),
        ]);
        // The operation and its plan land together or not at all.
        SqlRuntime::run_in_transaction(&self.datastore, "create_location_operation", move |tx| {
            let operation_args = std::sync::Arc::clone(&operation_args);
            let plan_args = plan_args.clone();
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    CREATE_LOCATION_OPERATION_SQL,
                    operation_args.as_ref(),
                )
                .await?;
                if let Some(plan_args) = plan_args {
                    SqlRuntime::execute(SqlExec::Tx(tx), PLAN_UPSERT, plan_args.as_ref()).await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn get_location_operation(
        &self,
        operation_id: &str,
    ) -> AppResult<Option<LocationOperation>> {
        let sql = format!("SELECT {OPERATION_COLUMNS} FROM location_operations WHERE id = {{}}");
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(operation_id.to_string())],
        )
        .await?
        .as_ref()
        .map(row_to_operation)
        .transpose()
    }

    async fn get_location_operation_plan_json(
        &self,
        operation_id: &str,
    ) -> AppResult<Option<String>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT plan FROM location_operation_plans WHERE operation_id = {}",
            &[SqlArg::Text(operation_id.to_string())],
        )
        .await?;
        match row.map(|row| row.opt_bytes("plan")).transpose()?.flatten() {
            Some(stored) => decode_plan(stored).await.map(Some),
            None => Ok(None),
        }
    }

    async fn list_active_location_operations(&self) -> AppResult<Vec<LocationOperation>> {
        let sql = format!(
            "SELECT {OPERATION_COLUMNS} FROM location_operations
             WHERE state NOT IN ({TERMINAL_STATES})
             ORDER BY created_at ASC, id ASC"
        );
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &[])
            .await?
            .iter()
            .map(row_to_operation)
            .collect()
    }

    async fn update_location_operation_progress(
        &self,
        progress: &LocationOperationProgress,
    ) -> AppResult<()> {
        // `started_at` is only ever set once: a resume must not rewrite when the
        // operation first began. `completed_at` is only set when a terminal
        // state supplies one.
        // The code travels with the detail: a write that supplies or clears
        // the detail sets the code to whatever it supplies (a new explanation
        // never keeps an old code), and a write that says nothing about the
        // detail leaves both alone.
        let detail_clause = if progress.clear_detail || progress.detail.is_some() {
            "failure_reason = {}, reason_code = {}"
        } else {
            "failure_reason = COALESCE({}, failure_reason), reason_code = COALESCE({}, reason_code)"
        };
        let sql = format!(
            "UPDATE location_operations
             SET state = {{}},
                 title_total = {{}},
                 title_completed_count = {{}},
                 title_blocked_count = {{}},
                 file_total = {{}},
                 file_completed_count = {{}},
                 bytes_total = {{}},
                 bytes_completed = {{}},
                 merge_count = {{}},
                 dedup_count = {{}},
                 rename_count = {{}},
                 no_op_count = {{}},
                 unresolved_count = {{}},
                 verification_fallback_count = {{}},
                 {detail_clause},
                 started_at = COALESCE(started_at, {{}}),
                 completed_at = COALESCE({{}}, completed_at),
                 updated_at = {{}}
             WHERE id = {{}} AND NOT (state = 'canceled' AND started_at IS NULL)"
        );

        let args = vec![
            SqlArg::Text(progress.state.as_str().to_string()),
            SqlArg::I64(progress.counters.titles_total),
            SqlArg::I64(progress.counters.titles_processed),
            SqlArg::I64(progress.counters.titles_blocked),
            SqlArg::I64(progress.counters.files_total),
            SqlArg::I64(progress.counters.files_processed),
            SqlArg::I64(progress.counters.bytes_total),
            SqlArg::I64(progress.counters.bytes_processed),
            SqlArg::I64(progress.counters.merges),
            SqlArg::I64(progress.counters.dedups),
            SqlArg::I64(progress.counters.renames),
            SqlArg::I64(progress.counters.no_ops),
            SqlArg::I64(progress.counters.unresolved),
            SqlArg::I64(progress.verification_fallback_count),
            SqlArg::OptText(progress.detail.clone()),
            SqlArg::OptText(progress.reason_code.map(|code| code.as_str().to_string())),
            SqlArg::OptTimestamp(progress.started_at),
            SqlArg::OptTimestamp(progress.completed_at),
            SqlArg::Timestamp(Utc::now()),
            SqlArg::Text(progress.operation_id.clone()),
        ];

        // The plan row is left alone: it lives as long as the operation row,
        // which the foreign key cascade removes it with. A completed
        // operation's activity detail still lists its files from the plan.
        let updated = SqlRuntime::execute_write(
            &self.datastore,
            "update_location_operation_progress",
            &sql,
            args,
        )
        .await?;

        if updated == 0 {
            return Err(AppError::not_found_reason(
                crate::error_reasons::LibraryStoreReason::LocationOperationNotFound,
                format!("location operation {}", progress.operation_id),
            ));
        }
        Ok(())
    }

    async fn set_location_operation_job_run(
        &self,
        operation_id: &str,
        job_run_id: &str,
    ) -> AppResult<()> {
        let updated = SqlRuntime::execute_write(
            &self.datastore,
            "set_location_operation_job_run",
            "UPDATE location_operations
             SET job_run_id = {}, updated_at = {}
             WHERE id = {}",
            vec![
                SqlArg::Text(job_run_id.to_string()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(operation_id.to_string()),
            ],
        )
        .await?;

        if updated == 0 {
            return Err(AppError::not_found_reason(
                crate::error_reasons::LibraryStoreReason::LocationOperationNotFound,
                format!("location operation {operation_id}"),
            ));
        }
        Ok(())
    }

    async fn request_location_operation_cancel(&self, operation_id: &str) -> AppResult<bool> {
        let sql = format!(
            "UPDATE location_operations
             SET cancel_requested = {{}}, cancel_requested_at = {{}}, updated_at = {{}},
                 completed_at = CASE WHEN state = 'queued' THEN {{}} ELSE completed_at END,
                 reason_code = CASE WHEN state = 'queued' THEN 'canceled' ELSE reason_code END,
                 state = CASE WHEN state = 'queued' THEN 'canceled' ELSE state END
             WHERE id = {{}} AND state NOT IN ({TERMINAL_STATES})"
        );
        let now = Utc::now();
        let updated = SqlRuntime::execute_write(
            &self.datastore,
            "request_location_operation_cancel",
            &sql,
            vec![
                SqlArg::Bool(true),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
                SqlArg::Text(operation_id.to_string()),
            ],
        )
        .await?;
        Ok(updated > 0)
    }

    async fn reopen_location_operation(&self, operation_id: &str) -> AppResult<bool> {
        let operation_id = operation_id.to_string();
        // One transaction: a crash between the two writes must not leave a
        // queued operation explaining itself with a failed title.
        SqlRuntime::run_in_transaction(&self.datastore, "reopen_location_operation", move |tx| {
            let operation_id = operation_id.clone();
            Box::pin(async move {
                let now = Utc::now();
                let reopened = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE location_operations
                         SET state = 'queued',
                             failure_reason = NULL,
                             reason_code = NULL,
                             completed_at = NULL,
                             cancel_requested = {},
                             cancel_requested_at = NULL,
                             updated_at = {}
                         WHERE id = {} AND state IN ('failed', 'canceled')",
                    &[
                        SqlArg::Bool(false),
                        SqlArg::Timestamp(now),
                        SqlArg::Text(operation_id.clone()),
                    ],
                )
                .await?;
                if reopened == 0 {
                    return Ok(false);
                }
                // Neither a failed title nor one the run left mid-copy is
                // settled, so the runner re-enters both anyway; the reset
                // is so Activity shows them as waiting rather than as
                // failed, or as moving under an operation nothing is
                // running, until the runner reaches them. A title left
                // reconciling or cleaning up keeps its state: it says
                // where the catalog stands, which Plan again reads.
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE location_operation_title_checkpoints
                         SET state = 'pending',
                             failure_reason = NULL,
                             note = NULL,
                             reason_code = NULL,
                             checkpointed_at = NULL,
                             updated_at = {}
                         WHERE operation_id = {} AND state IN ('failed', 'moving', 'verifying')",
                    &[SqlArg::Timestamp(now), SqlArg::Text(operation_id)],
                )
                .await?;
                Ok(true)
            })
        })
        .await
    }

    async fn location_operation_cancel_requested(&self, operation_id: &str) -> AppResult<bool> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT cancel_requested FROM location_operations WHERE id = {}",
            &[SqlArg::Text(operation_id.to_string())],
        )
        .await?;
        match row {
            Some(row) => row.bool("cancel_requested"),
            None => Ok(false),
        }
    }

    async fn upsert_location_title_checkpoint(
        &self,
        checkpoint: &TitleCheckpoint,
    ) -> AppResult<()> {
        // One explanation, one column: why the title could not start, why it
        // failed, or what a finished-with-warnings title still has to say.
        let (blocked_reason, failure_reason, note) = match checkpoint.state {
            TitleCheckpointState::Blocked => (checkpoint.detail.clone(), None, None),
            TitleCheckpointState::Failed => (None, checkpoint.detail.clone(), None),
            _ => (None, None, checkpoint.detail.clone()),
        };
        let started_at = checkpoint.started_at.unwrap_or(checkpoint.updated_at);

        SqlRuntime::execute_write(
            &self.datastore,
            "upsert_location_title_checkpoint",
            "INSERT INTO location_operation_title_checkpoints
             (operation_id, title_id, sequence, state, classification,
              source_library_id, source_root_id, source_folder_path,
              destination_library_id, destination_root_id, destination_folder_path,
              merged_into_title_id, file_total, file_completed_count, bytes_total, bytes_completed,
              blocked_reason, failure_reason, note, reason_code, checkpointed_at, created_at,
              updated_at)
             VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
             ON CONFLICT(operation_id, title_id) DO UPDATE SET
                sequence = excluded.sequence,
                state = excluded.state,
                classification = excluded.classification,
                source_library_id = excluded.source_library_id,
                source_root_id = excluded.source_root_id,
                source_folder_path = excluded.source_folder_path,
                destination_library_id = excluded.destination_library_id,
                destination_root_id = excluded.destination_root_id,
                destination_folder_path = excluded.destination_folder_path,
                merged_into_title_id = excluded.merged_into_title_id,
                file_total = excluded.file_total,
                file_completed_count = excluded.file_completed_count,
                bytes_total = excluded.bytes_total,
                bytes_completed = excluded.bytes_completed,
                blocked_reason = excluded.blocked_reason,
                failure_reason = excluded.failure_reason,
                note = excluded.note,
                reason_code = excluded.reason_code,
                checkpointed_at = excluded.checkpointed_at,
                updated_at = excluded.updated_at",
            vec![
                SqlArg::Text(checkpoint.operation_id.clone()),
                SqlArg::Text(checkpoint.title_id.clone()),
                SqlArg::I64(checkpoint.sequence),
                SqlArg::Text(checkpoint.state.as_str().to_string()),
                SqlArg::OptText(
                    checkpoint
                        .classification
                        .map(|class| class.as_str().to_string()),
                ),
                SqlArg::OptText(checkpoint.placement.source_library_id.clone()),
                SqlArg::OptText(checkpoint.placement.source_root_id.clone()),
                SqlArg::OptText(checkpoint.placement.source_folder_path.clone()),
                SqlArg::OptText(checkpoint.placement.destination_library_id.clone()),
                SqlArg::OptText(checkpoint.placement.destination_root_id.clone()),
                SqlArg::OptText(checkpoint.placement.destination_folder_path.clone()),
                SqlArg::OptText(checkpoint.placement.merged_into_title_id.clone()),
                SqlArg::I64(checkpoint.files_total),
                SqlArg::I64(checkpoint.files_verified),
                SqlArg::I64(checkpoint.bytes_total),
                SqlArg::I64(checkpoint.bytes_verified),
                SqlArg::OptText(blocked_reason),
                SqlArg::OptText(failure_reason),
                SqlArg::OptText(note),
                SqlArg::OptText(checkpoint.reason_code.map(|code| code.as_str().to_string())),
                SqlArg::OptTimestamp(checkpoint.completed_at),
                SqlArg::Timestamp(started_at),
                SqlArg::Timestamp(checkpoint.updated_at),
            ],
        )
        .await?;
        Ok(())
    }

    async fn list_location_title_checkpoints(
        &self,
        operation_id: &str,
    ) -> AppResult<Vec<TitleCheckpoint>> {
        // US7: `merged_into_title_id` alone reads out as an opaque string in
        // Activity. 0206 has no column for the surviving title's name and this
        // campaign's migrations are immutable, so it is resolved here — in the
        // same statement, against the title the merge left standing (FR-067
        // deletes the *source*, so the destination is the row that survives).
        //
        // LEFT, never INNER: this table is deliberately foreign-key-free so its
        // rows outlive a deleted catalog entity (0206 header). A destination
        // deleted after the merge must still yield its checkpoint, with a null
        // name the reader falls back from — not a vanished row.
        let sql = format!(
            "SELECT {CHECKPOINT_COLUMNS}, t.name AS merged_into_title_name
             FROM location_operation_title_checkpoints c
             LEFT JOIN titles t ON t.id = c.merged_into_title_id
             WHERE c.operation_id = {{}}
             ORDER BY c.sequence ASC, c.title_id ASC"
        );
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(operation_id.to_string())],
        )
        .await?
        .iter()
        .map(row_to_checkpoint)
        .collect()
    }

    async fn record_location_file_verification(
        &self,
        record: &FileVerificationRecord,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "record_location_file_verification",
            VERIFICATION_UPSERT,
            verification_upsert_args(record),
        )
        .await?;
        Ok(())
    }

    async fn record_location_file_verifications(
        &self,
        records: &[FileVerificationRecord],
    ) -> AppResult<()> {
        if records.is_empty() {
            return Ok(());
        }
        let batch: std::sync::Arc<Vec<Vec<SqlArg>>> =
            std::sync::Arc::new(records.iter().map(verification_upsert_args).collect());
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_location_file_verifications",
            move |tx| {
                let batch = batch.clone();
                Box::pin(async move {
                    for args in batch.iter() {
                        tx.execute(VERIFICATION_UPSERT, args).await?;
                    }
                    Ok(())
                })
            },
        )
        .await
    }

    async fn location_file_verifications_for_paths(
        &self,
        operation_id: &str,
        title_id: &str,
        paths: &[String],
    ) -> AppResult<Vec<FileVerificationRecord>> {
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["{}"; paths.len()].join(", ");
        let sql = format!(
            "SELECT {VERIFICATION_COLUMNS} FROM location_operation_verifications
            WHERE operation_id = {{}} AND title_id = {{}} AND destination_path IN ({placeholders})"
        );
        let mut args = vec![
            SqlArg::Text(operation_id.to_owned()),
            SqlArg::Text(title_id.to_owned()),
        ];
        args.extend(paths.iter().cloned().map(SqlArg::Text));
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(row_to_verification)
            .collect()
    }

    async fn list_location_file_verifications(
        &self,
        operation_id: &str,
        title_id: Option<&str>,
    ) -> AppResult<Vec<FileVerificationRecord>> {
        let mut sql = format!(
            "SELECT {VERIFICATION_COLUMNS} FROM location_operation_verifications
             WHERE operation_id = {{}}"
        );
        let mut args = vec![SqlArg::Text(operation_id.to_string())];
        if let Some(title_id) = title_id {
            sql.push_str(" AND title_id = {}");
            args.push(SqlArg::Text(title_id.to_string()));
        }
        sql.push_str(" ORDER BY verified_at ASC, destination_path ASC");

        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
            .await?
            .iter()
            .map(row_to_verification)
            .collect()
    }

    async fn verified_destination_paths(
        &self,
        operation_id: &str,
        title_id: &str,
    ) -> AppResult<BTreeSet<String>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT destination_path FROM location_operation_verifications
             WHERE operation_id = {} AND title_id = {} AND outcome = {}",
            &[
                SqlArg::Text(operation_id.to_string()),
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(FileVerificationOutcome::Verified.as_str().to_string()),
            ],
        )
        .await?
        .iter()
        .map(|row| row.text("destination_path"))
        .collect()
    }

    async fn claim_location_operation_ownership(
        &self,
        operation_id: &str,
        entities: &[OwnedEntity],
    ) -> AppResult<LocationOwnershipOutcome> {
        if entities.is_empty() {
            return Ok(LocationOwnershipOutcome::Claimed);
        }

        let conflicts = self.conflicting_claims(operation_id, entities).await?;
        if !conflicts.is_empty() {
            return Ok(LocationOwnershipOutcome::Conflict(conflicts));
        }

        let operation = operation_id.to_string();
        let requested: Vec<OwnedEntity> = entities.to_vec();
        let entities: Vec<OwnedEntity> = entities.to_vec();
        let claim = SqlRuntime::run_in_transaction(
            &self.datastore,
            "claim_location_operation_ownership",
            move |tx| {
                let operation = operation.clone();
                let entities = entities.clone();
                Box::pin(async move {
                    let now = Utc::now();
                    for entity in &entities {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "INSERT INTO location_operation_owned_entities
                             (operation_id, entity_type, entity_id, ownership_mode, acquired_at, released_at)
                             VALUES ({}, {}, {}, {}, {}, NULL)
                             ON CONFLICT(operation_id, entity_type, entity_id) DO UPDATE SET
                                ownership_mode = excluded.ownership_mode,
                                acquired_at = excluded.acquired_at,
                                released_at = NULL",
                            &[
                                SqlArg::Text(operation.clone()),
                                SqlArg::Text(entity.kind_str().to_string()),
                                SqlArg::Text(entity.id().to_string()),
                                SqlArg::Text("exclusive".to_string()),
                                SqlArg::Timestamp(now),
                            ],
                        )
                        .await?;
                    }
                    Ok(())
                })
            },
        )
        .await;

        match claim {
            Ok(()) => Ok(LocationOwnershipOutcome::Claimed),
            // The partial unique index is what makes a lost race fail rather
            // than interleave. Re-read who won so the caller gets the same typed
            // conflict it would have got from the pre-check.
            Err(error) if is_unique_violation(&error) => {
                let conflicts = self.conflicting_claims(operation_id, requested).await?;
                if conflicts.is_empty() {
                    Err(error)
                } else {
                    Ok(LocationOwnershipOutcome::Conflict(conflicts))
                }
            }
            Err(error) => Err(error),
        }
    }

    async fn release_location_operation_ownership(&self, operation_id: &str) -> AppResult<u64> {
        SqlRuntime::execute_write(
            &self.datastore,
            "release_location_operation_ownership",
            "UPDATE location_operation_owned_entities
             SET released_at = {}
             WHERE operation_id = {} AND released_at IS NULL",
            vec![
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(operation_id.to_string()),
            ],
        )
        .await
    }

    async fn location_ownership_holder(&self, entity: &OwnedEntity) -> AppResult<Option<String>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT operation_id FROM location_operation_owned_entities
             WHERE entity_type = {} AND entity_id = {} AND released_at IS NULL",
            &[
                SqlArg::Text(entity.kind_str().to_string()),
                SqlArg::Text(entity.id().to_string()),
            ],
        )
        .await?;
        match row {
            Some(row) => row.text("operation_id").map(Some),
            None => Ok(None),
        }
    }

    async fn location_ownership_holders(
        &self,
        entities: &[OwnedEntity],
    ) -> AppResult<Vec<Option<String>>> {
        let mut holders = std::collections::HashMap::<(String, String), String>::new();
        let mut kinds = std::collections::BTreeMap::<&str, Vec<String>>::new();
        for entity in entities {
            kinds
                .entry(entity.kind_str())
                .or_default()
                .push(entity.id().to_string());
        }
        for (kind, ids) in kinds {
            // Well under either engine's bind limit per statement.
            for chunk in ids.chunks(900) {
                let placeholders = std::iter::repeat_n("{}", chunk.len())
                    .collect::<Vec<_>>()
                    .join(", ");
                let mut args = vec![SqlArg::Text(kind.to_string())];
                args.extend(chunk.iter().cloned().map(SqlArg::Text));
                let rows = SqlRuntime::fetch_all(
                    self.datastore.read_exec(),
                    &format!(
                        "SELECT entity_id, operation_id FROM location_operation_owned_entities
                         WHERE entity_type = {{}} AND entity_id IN ({placeholders})
                           AND released_at IS NULL"
                    ),
                    &args,
                )
                .await?;
                for row in rows {
                    holders
                        .entry((kind.to_string(), row.text("entity_id")?))
                        .or_insert(row.text("operation_id")?);
                }
            }
        }
        Ok(entities
            .iter()
            .map(|entity| {
                holders
                    .get(&(entity.kind_str().to_string(), entity.id().to_string()))
                    .cloned()
            })
            .collect())
    }

    async fn list_location_ownership_claims(&self) -> AppResult<Vec<LocationOwnershipClaim>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT operation_id, entity_type, entity_id, acquired_at
             FROM location_operation_owned_entities
             WHERE released_at IS NULL
             ORDER BY acquired_at ASC, entity_type ASC, entity_id ASC",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(LocationOwnershipClaim {
                operation_id: row.text("operation_id")?,
                entity: parse_owned_entity(&row.text("entity_type")?, row.text("entity_id")?)?,
                acquired_at: row.timestamp("acquired_at")?,
            })
        })
        .collect()
    }
}

impl LocationOperationStore {
    /// Entities among `entities` that another operation currently owns.
    async fn conflicting_claims(
        &self,
        operation_id: &str,
        entities: impl AsRef<[OwnedEntity]>,
    ) -> AppResult<Vec<OwnershipConflict>> {
        let entities = entities.as_ref();
        if entities.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders = vec!["{}"; entities.len()].join(", ");
        let sql = format!(
            "SELECT operation_id, entity_type, entity_id FROM location_operation_owned_entities
             WHERE released_at IS NULL AND operation_id <> {{}} AND entity_id IN ({placeholders})"
        );
        let mut args = vec![SqlArg::Text(operation_id.to_string())];
        args.extend(
            entities
                .iter()
                .map(|entity| SqlArg::Text(entity.id().to_string())),
        );

        let mut conflicts = Vec::new();
        for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
            let entity_type = row.text("entity_type")?;
            let entity_id = row.text("entity_id")?;
            // The id filter can match an entity of another kind; only a
            // (kind, id) match is a real conflict.
            if entities
                .iter()
                .any(|entity| entity.kind_str() == entity_type && entity.id() == entity_id)
            {
                conflicts.push(OwnershipConflict {
                    operation_id: row.text("operation_id")?,
                    entity: parse_owned_entity(&entity_type, entity_id)?,
                    action: GuardedAction::LocationOperation,
                });
            }
        }
        Ok(conflicts)
    }
}

/// Whether a recovery receipt applied at `applied` answers for an operation
/// at `operation` depth: a full receipt always does, when it carries its full
/// hash and the length it hashed is the planned one (`sized`); a quick one
/// only for a quick operation. A quick receipt records no length: the quick
/// proof held the destination to the catalog's length before it was written.
fn receipt_depth_holds(
    applied: &str,
    operation: &str,
    full_blake3: Option<&str>,
    sized: bool,
) -> bool {
    let full = VerificationDepth::Full.as_str();
    let quick = VerificationDepth::Quick.as_str();
    match applied {
        _ if applied == full => sized && full_blake3.is_some_and(|hash| hash.len() == 64),
        _ if applied == quick => operation == quick,
        _ => false,
    }
}

/// Driver-provided unique facts cover both datastore engines.
fn is_unique_violation(error: &AppError) -> bool {
    matches!(
        error.repository_kind(),
        Some(
            scryer_application::RepositoryErrorKind::UniqueViolation
                | scryer_application::RepositoryErrorKind::TitleExternalIdConflict
        )
    )
}

fn parse_owned_entity(entity_type: &str, entity_id: String) -> AppResult<OwnedEntity> {
    match entity_type {
        "title" => Ok(OwnedEntity::Title(entity_id)),
        "root" => Ok(OwnedEntity::Root(entity_id)),
        other => Err(AppError::Repository(format!(
            "location operation owns an unknown entity type '{other}'"
        ))),
    }
}

/// A code this build does not know reads back as `None`: the row still lists,
/// and its `failure_reason` still explains itself.
fn parse_reason_code(raw: Option<String>) -> Option<LocationReasonCode> {
    let raw = raw?;
    let parsed = LocationReasonCode::parse(&raw);
    if parsed.is_none() {
        tracing::warn!(
            reason_code = %raw,
            "a location operation row carries a reason code this build does not know"
        );
    }
    parsed
}

fn row_to_operation(row: &SqlRow) -> AppResult<LocationOperation> {
    let operation_type_raw = row.text("operation_type")?;
    let operation_type = LocationOperationType::parse(&operation_type_raw).ok_or_else(|| {
        AppError::Repository(format!(
            "location operation has an unknown type '{operation_type_raw}'"
        ))
    })?;
    let mode_raw = row.text("execution_mode")?;
    let mode = LocationExecutionMode::parse(&mode_raw).ok_or_else(|| {
        AppError::Repository(format!(
            "location operation has an unknown execution mode '{mode_raw}'"
        ))
    })?;
    let state_raw = row.text("state")?;
    let state = LocationOperationState::parse(&state_raw).ok_or_else(|| {
        AppError::Repository(format!(
            "location operation has an unknown state '{state_raw}'"
        ))
    })?;
    let depth_raw = row.text("verification_depth")?;
    let verification_depth = VerificationDepth::from_setting(&depth_raw)
        .map_err(|message| AppError::Repository(format!("location operation {message}")))?;

    Ok(LocationOperation {
        id: row.text("id")?,
        operation_type,
        mode,
        state,
        initiated_by_user_id: row.opt_text("initiated_by_user_id")?,
        source_library_id: row.opt_text("source_library_id")?,
        destination_library_id: row.opt_text("destination_library_id")?,
        source_root_id: row.opt_text("source_root_id")?,
        destination_root_id: row.opt_text("destination_root_id")?,
        plan_fingerprint: row.text("plan_fingerprint")?,
        verification_depth,
        verification_fallback_count: row.i64("verification_fallback_count")?,
        counters: LocationOperationCounters {
            titles_total: row.i64("title_total")?,
            titles_processed: row.i64("title_completed_count")?,
            titles_blocked: row.i64("title_blocked_count")?,
            files_total: row.i64("file_total")?,
            files_processed: row.i64("file_completed_count")?,
            bytes_total: row.i64("bytes_total")?,
            bytes_processed: row.i64("bytes_completed")?,
            merges: row.i64("merge_count")?,
            dedups: row.i64("dedup_count")?,
            renames: row.i64("rename_count")?,
            no_ops: row.i64("no_op_count")?,
            unresolved: row.i64("unresolved_count")?,
        },
        detail: row.opt_text("failure_reason")?,
        reason_code: parse_reason_code(row.opt_text("reason_code")?),
        job_run_id: row.opt_text("job_run_id")?,
        workflow_operation_id: row.opt_text("workflow_operation_id")?,
        cancel_requested: row.bool("cancel_requested")?,
        cancel_requested_at: row.opt_timestamp("cancel_requested_at")?,
        confirmed_at: row.opt_timestamp("confirmed_at")?,
        started_at: row.opt_timestamp("started_at")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
        completed_at: row.opt_timestamp("completed_at")?,
    })
}

fn row_to_checkpoint(row: &SqlRow) -> AppResult<TitleCheckpoint> {
    let state_raw = row.text("state")?;
    let state = TitleCheckpointState::parse(&state_raw).ok_or_else(|| {
        AppError::Repository(format!(
            "location operation checkpoint has an unknown state '{state_raw}'"
        ))
    })?;
    let classification = match row.opt_text("classification")? {
        Some(raw) => Some(TitleLocationClass::parse(&raw).ok_or_else(|| {
            AppError::Repository(format!(
                "location operation checkpoint has an unknown classification '{raw}'"
            ))
        })?),
        None => None,
    };
    // Whichever of the three explanation columns this row actually carries; a
    // checkpoint may carry none of them.
    let detail = row
        .opt_text("blocked_reason")?
        .or(row.opt_text("failure_reason")?)
        .or(row.opt_text("note")?);

    Ok(TitleCheckpoint {
        operation_id: row.text("operation_id")?,
        title_id: row.text("title_id")?,
        sequence: row.i64("sequence")?,
        state,
        classification,
        placement: TitleCheckpointPlacement {
            source_library_id: row.opt_text("source_library_id")?,
            source_root_id: row.opt_text("source_root_id")?,
            source_folder_path: row.opt_text("source_folder_path")?,
            destination_library_id: row.opt_text("destination_library_id")?,
            destination_root_id: row.opt_text("destination_root_id")?,
            destination_folder_path: row.opt_text("destination_folder_path")?,
            merged_into_title_id: row.opt_text("merged_into_title_id")?,
            // Joined, not stored. Blank-filtered so an empty catalog name never
            // renders as an empty pair of quotation marks.
            merged_into_title_name: row
                .opt_text("merged_into_title_name")?
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty()),
        },
        files_total: row.i64("file_total")?,
        files_verified: row.i64("file_completed_count")?,
        bytes_total: row.i64("bytes_total")?,
        bytes_verified: row.i64("bytes_completed")?,
        detail,
        reason_code: parse_reason_code(row.opt_text("reason_code")?),
        started_at: Some(row.timestamp("created_at")?),
        updated_at: row.timestamp("updated_at")?,
        completed_at: row.opt_timestamp("checkpointed_at")?,
    })
}

fn row_to_verification(row: &SqlRow) -> AppResult<FileVerificationRecord> {
    let requested_raw = row.text("requested_depth")?;
    let requested = VerificationDepth::from_setting(&requested_raw)
        .map_err(|message| AppError::Repository(format!("verification record {message}")))?;
    let applied_raw = row.text("applied_depth")?;
    let applied = VerificationDepth::from_setting(&applied_raw)
        .map_err(|message| AppError::Repository(format!("verification record {message}")))?;
    let outcome_raw = row.text("outcome")?;
    let outcome = FileVerificationOutcome::parse(&outcome_raw).ok_or_else(|| {
        AppError::Repository(format!(
            "verification record has an unknown outcome '{outcome_raw}'"
        ))
    })?;
    let fell_back = row.bool("fell_back")?;

    let hashes = match (
        row.opt_text("move_crc")?,
        row.opt_text("move_crc_algorithm")?,
        row.opt_text("full_blake3")?,
    ) {
        (Some(move_crc), Some(algorithm), Some(full_blake3)) => Some(StreamedContentHashes {
            size_bytes: row.i64("size_bytes")? as u64,
            crc_algorithm: MoveCrcAlgorithm::from_setting(&algorithm).map_err(|message| {
                AppError::Repository(format!("verification record {message}"))
            })?,
            move_crc: move_crc.parse::<u64>().map_err(|error| {
                AppError::Repository(format!(
                    "verification record has an unreadable CRC: {error}"
                ))
            })?,
            full_blake3,
        }),
        _ => None,
    };

    Ok(FileVerificationRecord {
        operation_id: row.text("operation_id")?,
        title_id: row.opt_text("title_id")?.unwrap_or_default(),
        media_file_id: row.opt_text("media_file_id")?,
        source_path: row.text("source_path")?,
        destination_path: row.text("destination_path")?,
        hashes,
        depth: AppliedVerificationDepth {
            requested,
            applied,
            fell_back,
        },
        outcome,
        // Whichever of the three explanation columns this row actually carries.
        detail: row
            .opt_text("fallback_reason")?
            .or(row.opt_text("failure_reason")?)
            .or(row.opt_text("detail")?),
        content_matched: row.bool("content_matched")?,
        verified_at: row.timestamp("verified_at")?,
    })
}

async fn recovery_catalog_tx(
    tx: &mut crate::queries::sql_runtime::SqlTx<'_>,
) -> AppResult<scryer_application::location::title_folder_recovery::RecoveryCatalog> {
    use scryer_application::location::title_folder_recovery::{
        MAX_CATALOG_ROWS, RecoveryCatalog, RecoveryMedia, RecoveryOwner,
    };
    let root_rows = SqlRuntime::fetch_all(SqlExec::Tx(tx), "SELECT id, library_id, path, is_default, created_at, updated_at FROM library_roots ORDER BY id LIMIT 250001", &[]).await?;
    let owner_rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT id, library_id, folder_path, updated_at FROM titles ORDER BY id LIMIT 250001",
        &[],
    )
    .await?;
    let media_rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT id, title_id, file_path, size_bytes FROM media_files ORDER BY id LIMIT 250001",
        &[],
    )
    .await?;
    if [root_rows.len(), owner_rows.len(), media_rows.len()]
        .into_iter()
        .any(|n| n > MAX_CATALOG_ROWS)
    {
        return Err(AppError::validation_refused(
            crate::error_reasons::RecoveryReason::CatalogEvidenceLimitExceeded,
            "Recovery catalog evidence limit exceeded; no changes made",
        ));
    }
    let roots = root_rows
        .into_iter()
        .map(|r| {
            Ok(scryer_domain::LibraryRoot {
                id: r.text("id")?,
                library_id: r.text("library_id")?,
                path: r.text("path")?,
                is_default: r.bool("is_default")?,
                created_at: r.timestamp("created_at")?,
                updated_at: r.timestamp("updated_at")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    let owners = owner_rows
        .into_iter()
        .map(|r| {
            Ok(RecoveryOwner {
                id: r.text("id")?,
                library_id: r.text("library_id")?,
                folder_path: r.opt_text("folder_path")?,
                revision: r.opt_timestamp("updated_at")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    let media = media_rows
        .into_iter()
        .map(|r| {
            Ok(RecoveryMedia {
                id: r.text("id")?,
                title_id: r.text("title_id")?,
                file_path: r.text("file_path")?,
                size_bytes: r.i64("size_bytes")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok(RecoveryCatalog {
        roots,
        owners,
        media,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    use chrono::DateTime;
    use scryer_application::location::model::MoveCrcAlgorithm;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_store() -> LocationOperationStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
            &pool, None, true,
        )
        .await
        .expect("fresh migrations should apply");
        LocationOperationStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    fn operation(id: &str, state: LocationOperationState) -> LocationOperation {
        let now = timestamp();
        LocationOperation {
            id: id.to_string(),
            operation_type: LocationOperationType::CrossLibraryTransfer,
            mode: LocationExecutionMode::MoveWithScryer,
            state,
            // No user row exists in this fixture, and 0206's actor reference is
            // nullable precisely because the operation outlives its actor.
            initiated_by_user_id: None,
            source_library_id: Some("library-1".to_string()),
            destination_library_id: Some("library-2".to_string()),
            source_root_id: Some("root-1".to_string()),
            destination_root_id: Some("root-2".to_string()),
            plan_fingerprint: "fingerprint-1".to_string(),
            verification_depth: VerificationDepth::Quick,
            verification_fallback_count: 2,
            counters: LocationOperationCounters {
                titles_total: 4,
                titles_processed: 1,
                titles_blocked: 1,
                files_total: 9,
                files_processed: 3,
                bytes_total: 900,
                bytes_processed: 300,
                merges: 1,
                dedups: 2,
                renames: 3,
                no_ops: 4,
                unresolved: 5,
            },
            detail: Some("one title is blocked".to_string()),
            reason_code: None,
            job_run_id: Some("job-1".to_string()),
            workflow_operation_id: Some("workflow-1".to_string()),
            cancel_requested: false,
            cancel_requested_at: None,
            confirmed_at: Some(now),
            started_at: Some(now),
            created_at: now,
            updated_at: now,
            completed_at: None,
        }
    }

    #[tokio::test]
    async fn recovery_operation_round_trips_with_unique_key_and_staging_journal() {
        use scryer_application::location::title_folder_recovery::{RecoveryFile, RecoveryMedia};
        let store = test_store().await;
        let mut op = operation(
            "title-folder-recovery-v1:title",
            LocationOperationState::Queued,
        );
        op.operation_type = LocationOperationType::TitleFolderRecovery;
        op.mode = LocationExecutionMode::CopyPreserveSources;
        store
            .create_location_operation(&op, Some("{}"))
            .await
            .unwrap();
        let loaded = store.get_location_operation(&op.id).await.unwrap().unwrap();
        assert_eq!(
            loaded.operation_type,
            LocationOperationType::TitleFolderRecovery
        );
        assert_eq!(loaded.mode, LocationExecutionMode::CopyPreserveSources);
        assert!(!store.recovery_committed(&op.id).await.unwrap());
        assert!(store.create_location_operation(&op, None).await.is_err());
        let catalog = store.recovery_catalog().await.unwrap();
        assert!(catalog.owners.is_empty());
        let file = RecoveryFile {
            media: RecoveryMedia {
                id: "media".into(),
                title_id: "title".into(),
                file_path: "/original.mkv".into(),
                size_bytes: 10,
            },
            destination: "/library/title/file.mkv".into(),
            source_version: Some("version".into()),
            expected_hash: None,
            matched_by_name_and_size: false,
        };
        store
            .reserve_recovery_staging(&op.id, &file, "/library/title/staging")
            .await
            .unwrap();
        assert!(
            store
                .reserve_recovery_staging(&op.id, &file, "/library/title/staging")
                .await
                .is_err()
        );
        let row = SqlRuntime::fetch_optional(store.datastore.read_exec(),
            "SELECT source_path, destination_path FROM location_recovery_staging WHERE operation_id = {}",
            &[SqlArg::Text(op.id)]).await.unwrap().unwrap();
        assert_eq!(row.text("source_path").unwrap(), file.media.file_path);
        assert_eq!(row.text("destination_path").unwrap(), file.destination);
    }

    const RECOVERY_TITLE: &str = "title-fixture";
    const RECOVERY_OPERATION: &str = "title-folder-recovery-v1:title-fixture";
    const RECOVERY_SOURCE: &str = "/srv/misplaced/fixture.mkv";
    const RECOVERY_DESTINATION: &str = "/srv/fixture-root/Synthetic Title/fixture.mkv";

    /// A title with one tracked file outside any title folder, and the plan
    /// that moves it under `/srv/fixture-root/Synthetic Title`, built from
    /// the catalog the commit validates against.
    async fn recovery_fixture(
        store: &LocationOperationStore,
    ) -> scryer_application::location::title_folder_recovery::RecoveryPlan {
        use scryer_application::TitleRepository;
        use scryer_application::location::title_folder_recovery::{
            RECOVERY_VERSION, RecoveryFile, RecoveryPlan,
        };
        for (sql, args) in [
            (
                "INSERT INTO library_roots
                     (id, library_id, path, normalized_path, is_default, created_at, updated_at)
                 VALUES ('root-fixture', 'movie_default_library', '/srv/fixture-root',
                         '/srv/fixture-root', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                vec![],
            ),
            (
                "INSERT INTO titles
                     (id, library_id, name, facet, monitored, root_folder_id, created_at,
                      updated_at)
                 VALUES ({}, 'movie_default_library', 'Synthetic Title', 'movie', 1,
                         'root-fixture', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                vec![SqlArg::Text(RECOVERY_TITLE.into())],
            ),
            (
                "INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, role,
                                          created_at)
                 VALUES ('media-fixture', {}, {}, 100, 'complete', 'primary',
                         '2026-01-01T00:00:00Z')",
                vec![
                    SqlArg::Text(RECOVERY_TITLE.into()),
                    SqlArg::Text(RECOVERY_SOURCE.into()),
                ],
            ),
        ] {
            SqlRuntime::execute_write(&store.datastore, "recovery_fixture", sql, args)
                .await
                .expect("fixture row should insert");
        }
        let mut title = crate::media::titles::store::TitleStore::new(store.datastore.clone())
            .get_by_id(RECOVERY_TITLE)
            .await
            .expect("fixture title should load")
            .expect("fixture title should exist");
        let catalog = store.recovery_catalog().await.expect("catalog should load");
        let owner = catalog
            .owners
            .iter()
            .find(|owner| owner.id == RECOVERY_TITLE)
            .expect("fixture title should be in the catalog");
        // The plan states ownership exactly as the catalog records it.
        title.library_id = owner.library_id.clone();
        title.folder_path = owner.folder_path.clone();
        title.root_folder_id = "root-fixture".into();
        let media: Vec<_> = catalog
            .media
            .iter()
            .filter(|media| media.title_id == RECOVERY_TITLE)
            .cloned()
            .collect();
        let plan = RecoveryPlan {
            version: RECOVERY_VERSION.into(),
            title,
            owner_revision: owner.revision,
            roots: catalog.roots.clone(),
            expected_media: media.clone(),
            destination_root: catalog
                .roots
                .iter()
                .find(|root| root.id == "root-fixture")
                .cloned(),
            destination: Some("/srv/fixture-root/Synthetic Title".into()),
            generated_destination: false,
            files: media
                .into_iter()
                .map(|media| RecoveryFile {
                    media,
                    destination: RECOVERY_DESTINATION.into(),
                    source_version: None,
                    expected_hash: None,
                    matched_by_name_and_size: false,
                })
                .collect(),
            unresolved: None,
        };
        // The commit compares against the plan as it reads back from storage.
        serde_json::from_str(&serde_json::to_string(&plan).expect("plan should serialize"))
            .expect("plan should deserialize")
    }

    async fn record_recovery_receipt(store: &LocationOperationStore) {
        record_recovery_receipt_at(store, VerificationDepth::Full).await;
    }

    /// A receipt applied at `depth`: a full one carries its full hash, a
    /// quick one none.
    async fn record_recovery_receipt_at(store: &LocationOperationStore, depth: VerificationDepth) {
        store
            .record_location_file_verification(&FileVerificationRecord {
                operation_id: RECOVERY_OPERATION.into(),
                title_id: RECOVERY_TITLE.into(),
                media_file_id: Some("media-fixture".into()),
                source_path: RECOVERY_SOURCE.into(),
                destination_path: RECOVERY_DESTINATION.into(),
                hashes: (depth == VerificationDepth::Full).then(|| StreamedContentHashes {
                    size_bytes: 100,
                    crc_algorithm: MoveCrcAlgorithm::Crc64Nvme,
                    move_crc: 7,
                    full_blake3: "a".repeat(64),
                }),
                depth: AppliedVerificationDepth::exact(depth),
                outcome: FileVerificationOutcome::Verified,
                detail: None,
                content_matched: depth == VerificationDepth::Quick,
                verified_at: timestamp(),
            })
            .await
            .expect("receipt should record");
    }

    fn recovery_event() -> scryer_domain::NewDomainEvent {
        scryer_domain::NewDomainEvent {
            event_id: "event-recovery-fixture".into(),
            occurred_at: timestamp(),
            actor_kind: scryer_domain::DomainEventActorKind::System,
            actor_user_id: None,
            actor_display_name: "System".into(),
            title_id: Some(RECOVERY_TITLE.into()),
            facet: Some(scryer_domain::MediaFacet::Movie),
            correlation_id: None,
            causation_id: None,
            schema_version: 1,
            stream: scryer_domain::DomainEventStream::Title {
                title_id: RECOVERY_TITLE.into(),
            },
            payload: scryer_domain::DomainEventPayload::DownloadIgnored(
                scryer_domain::DownloadIgnoredEventData {
                    title: None,
                    download_client_item_id: "job-fixture".into(),
                    client_id: None,
                    client_type: None,
                    source_provider: None,
                    source_title: None,
                },
            ),
        }
    }

    async fn recovery_media_path(store: &LocationOperationStore) -> String {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT file_path FROM media_files WHERE id = 'media-fixture'",
            &[],
        )
        .await
        .expect("media read should succeed")
        .expect("fixture media should exist")
        .text("file_path")
        .expect("column")
    }

    /// The commit judges the caller's plan against the plan stored at commit
    /// time: a different one is refused with nothing changed, the stored one
    /// commits, and a replan moves which of the two that is.
    #[tokio::test]
    async fn recovery_commit_requires_the_plan_stored_at_commit_time() {
        let store = test_store().await;
        let stored = recovery_fixture(&store).await;
        let mut replanned = stored.clone();
        replanned.generated_destination = true;
        assert_ne!(stored, replanned);

        let mut op = operation(RECOVERY_OPERATION, LocationOperationState::Failed);
        op.operation_type = LocationOperationType::TitleFolderRecovery;
        op.mode = LocationExecutionMode::CopyPreserveSources;
        store
            .create_location_operation(&op, Some(&serde_json::to_string(&stored).unwrap()))
            .await
            .expect("operation should persist");
        record_recovery_receipt(&store).await;
        let event = recovery_event();

        let refused = store
            .commit_title_folder_recovery(RECOVERY_OPERATION, &replanned, &event)
            .await
            .expect_err("a plan other than the stored one must be refused");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::RecoveryReason::PlanUnresolved.code())
        );
        assert!(!store.recovery_committed(RECOVERY_OPERATION).await.unwrap());
        assert_eq!(recovery_media_path(&store).await, RECOVERY_SOURCE);

        // After a replan the roles swap: the old plan is the stale one.
        store
            .replace_recovery_plan(
                RECOVERY_OPERATION,
                &serde_json::to_string(&replanned).unwrap(),
            )
            .await
            .expect("a failed recovery can be replanned");
        record_recovery_receipt(&store).await;
        let refused = store
            .commit_title_folder_recovery(RECOVERY_OPERATION, &stored, &event)
            .await
            .expect_err("the replaced plan must be refused");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::RecoveryReason::PlanUnresolved.code())
        );
        assert_eq!(recovery_media_path(&store).await, RECOVERY_SOURCE);

        let committed = store
            .commit_title_folder_recovery(RECOVERY_OPERATION, &replanned, &event)
            .await
            .expect("the stored plan should commit")
            .expect("a first commit returns its event");
        assert_eq!(committed.event_id, event.event_id);
        assert!(store.recovery_committed(RECOVERY_OPERATION).await.unwrap());
        assert_eq!(recovery_media_path(&store).await, RECOVERY_DESTINATION);

        // A committed recovery answers before its plan is looked at.
        assert_eq!(
            store
                .commit_title_folder_recovery(RECOVERY_OPERATION, &stored, &event)
                .await
                .expect("a committed recovery is not an error"),
            None
        );
    }

    /// A receipt counts at the operation's depth or deeper: a quick receipt
    /// commits a quick recovery, a full one commits either, and a quick one
    /// under a full recovery is refused with nothing changed.
    #[tokio::test]
    async fn recovery_commit_holds_receipts_to_the_operation_depth() {
        for (operation_depth, receipt_depth, commits) in [
            (VerificationDepth::Quick, VerificationDepth::Quick, true),
            (VerificationDepth::Quick, VerificationDepth::Full, true),
            (VerificationDepth::Full, VerificationDepth::Full, true),
            (VerificationDepth::Full, VerificationDepth::Quick, false),
        ] {
            let case = format!("{operation_depth:?} operation, {receipt_depth:?} receipt");
            let store = test_store().await;
            let plan = recovery_fixture(&store).await;
            let mut op = operation(RECOVERY_OPERATION, LocationOperationState::Moving);
            op.operation_type = LocationOperationType::TitleFolderRecovery;
            op.mode = LocationExecutionMode::CopyPreserveSources;
            op.verification_depth = operation_depth;
            store
                .create_location_operation(&op, Some(&serde_json::to_string(&plan).unwrap()))
                .await
                .expect("operation should persist");
            record_recovery_receipt_at(&store, receipt_depth).await;
            let result = store
                .commit_title_folder_recovery(RECOVERY_OPERATION, &plan, &recovery_event())
                .await;
            if commits {
                result.unwrap_or_else(|error| panic!("{case}: {error:?}"));
                assert_eq!(
                    recovery_media_path(&store).await,
                    RECOVERY_DESTINATION,
                    "{case}"
                );
            } else {
                let refused = result.expect_err(&case);
                assert_eq!(
                    refused.validation_reason(),
                    Some(crate::error_reasons::RecoveryReason::VerificationMismatch.code()),
                    "{case}"
                );
                assert!(!store.recovery_committed(RECOVERY_OPERATION).await.unwrap());
                assert_eq!(recovery_media_path(&store).await, RECOVERY_SOURCE, "{case}");
            }
        }
    }

    /// A full receipt needs its full hash and the planned length, whatever
    /// the operation; a quick one counts only for a quick operation.
    #[test]
    fn a_full_receipt_needs_its_full_hash() {
        let hash = "a".repeat(64);
        assert!(receipt_depth_holds("full", "quick", Some(&hash), true));
        assert!(receipt_depth_holds("full", "full", Some(&hash), true));
        assert!(!receipt_depth_holds("full", "full", Some(&hash), false));
        assert!(!receipt_depth_holds("full", "quick", None, true));
        assert!(!receipt_depth_holds("full", "full", Some("short"), true));
        assert!(receipt_depth_holds("quick", "quick", None, false));
        assert!(!receipt_depth_holds("quick", "full", Some(&hash), true));
        assert!(!receipt_depth_holds("other", "quick", Some(&hash), true));
    }

    /// An unresolved plan is refused even when it is the stored one.
    #[tokio::test]
    async fn recovery_commit_refuses_a_stored_plan_that_is_unresolved() {
        let store = test_store().await;
        let mut plan = recovery_fixture(&store).await;
        plan.unresolved = Some("destination could not be proven".into());
        let mut op = operation(RECOVERY_OPERATION, LocationOperationState::Queued);
        op.operation_type = LocationOperationType::TitleFolderRecovery;
        op.mode = LocationExecutionMode::CopyPreserveSources;
        store
            .create_location_operation(&op, Some(&serde_json::to_string(&plan).unwrap()))
            .await
            .expect("operation should persist");
        record_recovery_receipt(&store).await;

        let refused = store
            .commit_title_folder_recovery(RECOVERY_OPERATION, &plan, &recovery_event())
            .await
            .expect_err("an unresolved plan must be refused");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::error_reasons::RecoveryReason::PlanUnresolved.code())
        );
        assert_eq!(recovery_media_path(&store).await, RECOVERY_SOURCE);
    }

    /// Second-resolution instants, so a sqlite text round-trip compares equal.
    #[tokio::test]
    async fn transfer_pages_bound_thousands_of_titles_and_sort_hot_work_durably() {
        use scryer_application::location::live::TransferTitle;
        let store = test_store().await;
        store
            .create_location_operation(
                &operation("op", LocationOperationState::Moving),
                Some("not a plan"),
            )
            .await
            .unwrap();
        let mut row = TransferTitle {
            title_id: String::new(),
            name: "Title".into(),
            sequence: 0,
            state: TitleCheckpointState::Pending,
            files_total: 1,
            files_done: 0,
            bytes_total: 100,
            copy_bytes: 0,
            verification_bytes: 0,
            current_file: None,
            copying: 0,
            verifying: 0,
            recording: 0,
            detail: None,
            refusal: None,
        };
        let mut seeds = Vec::new();
        for index in 0..2000 {
            row.title_id = format!("title-{index:04}");
            row.sequence = index;
            seeds.push(row.clone());
        }
        store.seed_transfer_titles("op", &seeds).await.unwrap();
        row.state = TitleCheckpointState::Verifying;
        row.verifying = 3;
        row.copying = 1;
        store.upsert_transfer_title("op", &row).await.unwrap();
        // A resumed or racing seed must preserve phase and completed facts.
        store.seed_transfer_titles("op", &seeds).await.unwrap();
        store.seed_transfer_titles("op", &[]).await.unwrap();
        let page = store.transfer_title_page("op", 0, 50).await.unwrap();
        assert_eq!(page.len(), 50);
        assert_eq!(page[0].title_id, "title-1999");
        assert_eq!(page[1].title_id, "title-0000");
        assert_eq!(store.transfer_title_count("op").await.unwrap(), 2000);
        assert_eq!(
            store
                .transfer_title_page("op", 1950, 50)
                .await
                .unwrap()
                .len(),
            50
        );
        assert!(
            store
                .transfer_title_page("op", 2000, 50)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            store
                .transfer_title("op", "title-1999")
                .await
                .unwrap()
                .unwrap()
                .verifying,
            3
        );
        store.save_transfer_high_water("op", 8100).await.unwrap();
        store.save_transfer_high_water("op", 100).await.unwrap();
        assert_eq!(store.transfer_high_water("op").await.unwrap(), 8100);
        let first = store.allocate_transfer_generation().await.unwrap();
        assert!(store.allocate_transfer_generation().await.unwrap() > first);

        // A bulk rewrite spanning more than one statement replaces the rows
        // and their sort rank: released rows fall back behind in-flight work.
        let mut released = store.transfer_title_page("op", 0, 150).await.unwrap();
        assert_eq!(released.len(), 150);
        for row in &mut released {
            row.state = TitleCheckpointState::Completed;
            row.copying = 0;
            row.verifying = 0;
        }
        store.upsert_transfer_titles("op", &released).await.unwrap();
        assert_eq!(store.transfer_title_count("op").await.unwrap(), 2000);
        let rewritten = store
            .transfer_title("op", "title-1999")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(rewritten.state, TitleCheckpointState::Completed);
        assert_eq!(rewritten.verifying, 0);
        let page = store.transfer_title_page("op", 0, 1).await.unwrap();
        assert_eq!(page[0].state, TitleCheckpointState::Pending);
        // The page held title-1999 (in flight) and title-0000..=0148.
        assert_eq!(page[0].title_id, "title-0149");
    }

    #[tokio::test]
    async fn transfer_queued_cancel_is_immediate_and_cannot_be_revived_by_preparation() {
        let store = test_store().await;
        let mut operation = operation("queued", LocationOperationState::Queued);
        operation.started_at = None;
        store
            .create_location_operation(&operation, None)
            .await
            .unwrap();
        assert!(
            store
                .request_location_operation_cancel("queued")
                .await
                .unwrap()
        );
        let canceled = store
            .get_location_operation("queued")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(canceled.state, LocationOperationState::Canceled);
        assert!(canceled.completed_at.is_some());
        assert!(
            store
                .list_active_location_operations()
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            !store
                .request_location_operation_cancel("queued")
                .await
                .unwrap()
        );
    }

    fn timestamp() -> DateTime<Utc> {
        DateTime::from_timestamp(1_756_600_000, 0).expect("a valid instant")
    }

    #[tokio::test]
    async fn an_operation_round_trips_through_the_0212_row() {
        let store = test_store().await;
        let operation = operation("op-1", LocationOperationState::Moving);
        store
            .create_location_operation(&operation, Some("{\"titles\":[]}"))
            .await
            .expect("the operation should persist");

        let loaded = store
            .get_location_operation("op-1")
            .await
            .expect("the read should succeed")
            .expect("the operation should exist");
        assert_eq!(loaded, operation);
        // Named explicitly: the outcome counters are the half of FR-091 that
        // used to read back as zero because 0206 had no columns for them.
        assert_eq!(loaded.counters.merges, 1);
        assert_eq!(loaded.counters.dedups, 2);
        assert_eq!(loaded.counters.renames, 3);
        assert_eq!(loaded.counters.no_ops, 4);
        assert_eq!(loaded.counters.unresolved, 5);
        assert_eq!(
            store
                .get_location_operation_plan_json("op-1")
                .await
                .expect("the plan read should succeed")
                .as_deref(),
            Some("{\"titles\":[]}")
        );
    }

    #[tokio::test]
    async fn only_non_terminal_operations_are_resumable() {
        let store = test_store().await;
        for (id, state) in [
            ("op-active", LocationOperationState::Moving),
            ("op-queued", LocationOperationState::Queued),
            ("op-done", LocationOperationState::Completed),
            ("op-failed", LocationOperationState::Failed),
        ] {
            store
                .create_location_operation(&operation(id, state), None)
                .await
                .expect("the operation should persist");
        }

        let active: Vec<String> = store
            .list_active_location_operations()
            .await
            .expect("the read should succeed")
            .into_iter()
            .map(|operation| operation.id)
            .collect();
        assert_eq!(
            active,
            vec!["op-active".to_string(), "op-queued".to_string()]
        );
    }

    #[tokio::test]
    async fn progress_updates_keep_the_first_start_and_land_the_completion() {
        let store = test_store().await;
        let mut queued = operation("op-1", LocationOperationState::Queued);
        queued.started_at = None;
        queued.detail = None;
        store
            .create_location_operation(&queued, None)
            .await
            .expect("the operation should persist");

        let first_start = timestamp();
        store
            .update_location_operation_progress(&LocationOperationProgress {
                operation_id: "op-1".to_string(),
                state: LocationOperationState::Moving,
                counters: LocationOperationCounters {
                    titles_total: 2,
                    files_total: 5,
                    bytes_total: 500,
                    ..LocationOperationCounters::default()
                },
                verification_fallback_count: 0,
                detail: None,
                reason_code: None,
                clear_detail: true,
                started_at: Some(first_start),
                completed_at: None,
            })
            .await
            .expect("the progress write should succeed");

        store
            .update_location_operation_progress(&LocationOperationProgress {
                operation_id: "op-1".to_string(),
                state: LocationOperationState::CompletedWithWarnings,
                counters: LocationOperationCounters {
                    titles_total: 2,
                    titles_processed: 2,
                    titles_blocked: 0,
                    files_total: 5,
                    files_processed: 5,
                    bytes_total: 500,
                    bytes_processed: 500,
                    merges: 1,
                    dedups: 2,
                    renames: 3,
                    no_ops: 4,
                    unresolved: 0,
                },
                verification_fallback_count: 1,
                detail: Some("one file fell back to the quick floor".to_string()),
                reason_code: None,
                clear_detail: false,
                // A later run must not rewrite when the operation began.
                started_at: Some(first_start + chrono::Duration::seconds(60)),
                completed_at: Some(first_start + chrono::Duration::seconds(90)),
            })
            .await
            .expect("the progress write should succeed");

        let loaded = store
            .get_location_operation("op-1")
            .await
            .expect("the read should succeed")
            .expect("the operation should exist");
        assert_eq!(loaded.state, LocationOperationState::CompletedWithWarnings);
        assert_eq!(loaded.started_at, Some(first_start));
        assert_eq!(
            loaded.completed_at,
            Some(first_start + chrono::Duration::seconds(90))
        );
        assert_eq!(loaded.counters.bytes_processed, 500);
        // A progress write owns the outcome counters too: the runner recomputes
        // them from the plan, so the row is replaced, never accumulated.
        assert_eq!(loaded.counters.merges, 1);
        assert_eq!(loaded.counters.dedups, 2);
        assert_eq!(loaded.counters.renames, 3);
        assert_eq!(loaded.counters.no_ops, 4);
        assert_eq!(
            loaded.counters.unresolved, 0,
            "a counter that dropped to zero is written, not left at its old value"
        );
        assert_eq!(loaded.verification_fallback_count, 1);
        assert_eq!(
            loaded.detail.as_deref(),
            Some("one file fell back to the quick floor")
        );

        assert_matches!(
            store
                .update_location_operation_progress(&LocationOperationProgress {
                    operation_id: "missing".to_string(),
                    state: LocationOperationState::Moving,
                    counters: LocationOperationCounters::default(),
                    verification_fallback_count: 0,
                    detail: None,
                    reason_code: None,
                    clear_detail: true,
                    started_at: None,
                    completed_at: None,
                })
                .await,
            Err(AppError::NotFound(_) | AppError::NotFoundReason { .. }),
            "a progress write for an unknown operation must not silently do nothing"
        );
    }

    #[tokio::test]
    async fn a_cancel_is_recorded_until_the_operation_is_terminal() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        assert!(
            !store
                .location_operation_cancel_requested("op-1")
                .await
                .expect("the read should succeed")
        );
        assert!(
            store
                .request_location_operation_cancel("op-1")
                .await
                .expect("the cancel should succeed")
        );
        assert!(
            store
                .location_operation_cancel_requested("op-1")
                .await
                .expect("the read should succeed")
        );

        store
            .create_location_operation(
                &operation("op-done", LocationOperationState::Completed),
                None,
            )
            .await
            .expect("the operation should persist");
        assert!(
            !store
                .request_location_operation_cancel("op-done")
                .await
                .expect("the cancel should succeed"),
            "a finished operation cannot be cancelled"
        );
    }

    /// FR-091: a resumed operation reports through a new Activity run, so the
    /// row has to be repointable after it was created.
    #[tokio::test]
    async fn an_operation_can_be_repointed_at_the_run_for_its_latest_execution() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        store
            .set_location_operation_job_run("op-1", "job-2")
            .await
            .expect("the repoint should succeed");

        let stored = store
            .get_location_operation("op-1")
            .await
            .expect("the read should succeed")
            .expect("the operation should exist");
        assert_eq!(stored.job_run_id.as_deref(), Some("job-2"));

        assert!(
            store
                .set_location_operation_job_run("op-missing", "job-3")
                .await
                .is_err(),
            "an operation that is not there cannot be repointed"
        );
    }

    /// Retry reopens a failed operation in place: the row goes back to
    /// `queued` with its explanation cleared, failed titles go back to
    /// `pending`, and settled titles keep their rows. A finished operation is
    /// left alone.
    #[tokio::test]
    async fn reopening_a_failed_operation_resets_it_and_the_titles_it_left_open() {
        let store = test_store().await;
        let mut failed = operation("op-1", LocationOperationState::Failed);
        failed.detail = Some("1 of 2 title(s) failed: title-1: database is locked".to_string());
        failed.reason_code = Some(LocationReasonCode::CatalogWriteFailed);
        failed.completed_at = Some(timestamp());
        store
            .create_location_operation(&failed, None)
            .await
            .expect("the operation should persist");
        let checkpoint = |title_id: &str, state, detail: Option<&str>, code| TitleCheckpoint {
            operation_id: "op-1".to_string(),
            title_id: title_id.to_string(),
            sequence: 1,
            state,
            classification: None,
            placement: TitleCheckpointPlacement::default(),
            files_total: 1,
            files_verified: 1,
            bytes_total: 10,
            bytes_verified: 10,
            detail: detail.map(str::to_string),
            reason_code: code,
            started_at: Some(timestamp()),
            updated_at: timestamp(),
            completed_at: Some(timestamp()),
        };
        store
            .upsert_location_title_checkpoint(&checkpoint(
                "title-1",
                TitleCheckpointState::Failed,
                Some("database is locked"),
                Some(LocationReasonCode::CatalogWriteFailed),
            ))
            .await
            .expect("the failed checkpoint should persist");
        store
            .upsert_location_title_checkpoint(&checkpoint(
                "title-2",
                TitleCheckpointState::Completed,
                None,
                None,
            ))
            .await
            .expect("the completed checkpoint should persist");
        store
            .upsert_location_title_checkpoint(&checkpoint(
                "title-3",
                TitleCheckpointState::Moving,
                Some("copying /a/b.mkv"),
                None,
            ))
            .await
            .expect("the mid-copy checkpoint should persist");
        store
            .upsert_location_title_checkpoint(&checkpoint(
                "title-4",
                TitleCheckpointState::Reconciling,
                None,
                None,
            ))
            .await
            .expect("the mid-reconcile checkpoint should persist");

        assert!(
            store
                .reopen_location_operation("op-1")
                .await
                .expect("reopen should succeed"),
            "a failed operation reopens"
        );
        let reopened = store
            .get_location_operation("op-1")
            .await
            .expect("read")
            .expect("the row still exists");
        assert_eq!(reopened.state, LocationOperationState::Queued);
        assert_eq!(reopened.detail, None);
        assert_eq!(reopened.reason_code, None);
        assert_eq!(reopened.completed_at, None);
        assert!(!reopened.cancel_requested);
        assert_eq!(
            reopened.started_at, failed.started_at,
            "when the operation first started is history, not state"
        );
        let checkpoints = store
            .list_location_title_checkpoints("op-1")
            .await
            .expect("list checkpoints");
        let by_id = |id: &str| {
            checkpoints
                .iter()
                .find(|row| row.title_id == id)
                .expect("checkpoint present")
        };
        assert_eq!(by_id("title-1").state, TitleCheckpointState::Pending);
        assert_eq!(by_id("title-1").detail, None);
        assert_eq!(by_id("title-1").reason_code, None);
        assert_eq!(by_id("title-1").completed_at, None);
        assert_eq!(by_id("title-2").state, TitleCheckpointState::Completed);
        assert!(by_id("title-2").completed_at.is_some());
        assert_eq!(
            by_id("title-3").state,
            TitleCheckpointState::Pending,
            "a title the run left mid-copy waits again rather than reading as moving"
        );
        assert_eq!(by_id("title-3").detail, None);
        assert_eq!(
            by_id("title-4").state,
            TitleCheckpointState::Reconciling,
            "a title left mid-reconcile keeps the state that says where its catalog stands"
        );

        assert!(
            !store
                .reopen_location_operation("op-1")
                .await
                .expect("a second reopen is answered, not refused"),
            "a queued operation is not reopened again"
        );
        store
            .create_location_operation(&operation("op-2", LocationOperationState::Completed), None)
            .await
            .expect("the finished operation should persist");
        assert!(
            !store
                .reopen_location_operation("op-2")
                .await
                .expect("reopen should answer"),
            "a finished operation never reopens"
        );
    }

    #[tokio::test]
    async fn a_checkpoint_round_trips_and_upserts_in_place() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        let started = timestamp();
        let mut checkpoint = TitleCheckpoint {
            operation_id: "op-1".to_string(),
            title_id: "title-1".to_string(),
            sequence: 3,
            state: TitleCheckpointState::Moving,
            classification: Some(TitleLocationClass::CrossLibraryTransfer),
            placement: TitleCheckpointPlacement {
                source_library_id: Some("library-1".to_string()),
                source_root_id: Some("root-1".to_string()),
                source_folder_path: Some("/media/movies/Arrival (2016)".to_string()),
                destination_library_id: Some("library-2".to_string()),
                destination_root_id: Some("root-2".to_string()),
                destination_folder_path: Some("/archive/movies/Arrival (2016)".to_string()),
                merged_into_title_id: Some("title-99".to_string()),
                // Resolved by the read's join, never written by the upsert.
                // `title-99` is not in the catalog here, so it stays null and
                // the round-trip comparison below still holds.
                merged_into_title_name: None,
            },
            files_total: 3,
            files_verified: 1,
            bytes_total: 300,
            bytes_verified: 100,
            detail: None,
            reason_code: None,
            started_at: Some(started),
            updated_at: started,
            completed_at: None,
        };
        store
            .upsert_location_title_checkpoint(&checkpoint)
            .await
            .expect("the checkpoint should persist");

        let settled_at = started + chrono::Duration::seconds(30);
        checkpoint.state = TitleCheckpointState::CompletedWithWarnings;
        checkpoint.files_verified = 3;
        checkpoint.bytes_verified = 300;
        checkpoint.detail = Some("one companion asset was renamed".to_string());
        checkpoint.updated_at = settled_at;
        checkpoint.completed_at = Some(settled_at);
        store
            .upsert_location_title_checkpoint(&checkpoint)
            .await
            .expect("the checkpoint should update in place");

        let loaded = store
            .list_location_title_checkpoints("op-1")
            .await
            .expect("the read should succeed");
        assert_eq!(loaded.len(), 1, "the upsert must not create a second row");
        let loaded = &loaded[0];
        assert_eq!(loaded.state, TitleCheckpointState::CompletedWithWarnings);
        assert_eq!(loaded.files_verified, 3);
        assert_eq!(loaded.completed_at, Some(settled_at));
        assert_eq!(
            loaded.detail.as_deref(),
            Some("one companion asset was renamed")
        );
        assert_eq!(loaded.classification, checkpoint.classification);
        assert_eq!(loaded.placement, checkpoint.placement);
        // The row is created when the title starts, so its creation instant is
        // the title's start.
        assert_eq!(loaded.started_at, Some(started));
    }

    #[tokio::test]
    async fn a_blocked_checkpoint_keeps_its_reason() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        let now = timestamp();
        store
            .upsert_location_title_checkpoint(&TitleCheckpoint {
                operation_id: "op-1".to_string(),
                title_id: "title-1".to_string(),
                sequence: 1,
                state: TitleCheckpointState::Blocked,
                classification: None,
                placement: TitleCheckpointPlacement::default(),
                files_total: 0,
                files_verified: 0,
                bytes_total: 0,
                bytes_verified: 0,
                detail: Some("an import is running".to_string()),
                reason_code: None,
                started_at: Some(now),
                updated_at: now,
                completed_at: Some(now),
            })
            .await
            .expect("the checkpoint should persist");

        let loaded = store
            .list_location_title_checkpoints("op-1")
            .await
            .expect("the read should succeed");
        assert_eq!(loaded[0].detail.as_deref(), Some("an import is running"));
        assert_eq!(
            checkpoint_columns(&store, "title-1").await,
            (Some("an import is running".to_string()), None, None),
            "a blocked title's reason belongs in blocked_reason and nowhere else"
        );
    }

    /// `(blocked_reason, failure_reason, note)` exactly as 0206 holds them.
    async fn checkpoint_columns(
        store: &LocationOperationStore,
        title_id: &str,
    ) -> (Option<String>, Option<String>, Option<String>) {
        let row = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT blocked_reason, failure_reason, note
               FROM location_operation_title_checkpoints WHERE title_id = {}",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await
        .expect("the read should succeed")
        .expect("the checkpoint should exist");
        (
            row.opt_text("blocked_reason").expect("column"),
            row.opt_text("failure_reason").expect("column"),
            row.opt_text("note").expect("column"),
        )
    }

    /// A catalog title, for the checkpoint read's `merged_into_title_id` join.
    async fn insert_title(store: &LocationOperationStore, id: &str, name: &str) {
        SqlRuntime::execute_write(
            &store.datastore,
            "test_insert_title",
            // `root_folder_id` is non-null by trigger since migration 0136.
            "INSERT INTO titles (id, name, name_normalized, facet, monitored, status, tags,
                                 external_ids, created_at, library_id, root_folder_id)
             VALUES ({}, {}, {}, 'movie', 1, 'active', '[]', '[]',
                     '2026-01-01T00:00:00Z', 'library-2', 'root-2')",
            vec![
                SqlArg::Text(id.to_string()),
                SqlArg::Text(name.to_string()),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await
        .expect("the title should persist");
    }

    /// US7: Activity's "merged into" row states a name, and the name is the
    /// *surviving* title's — resolved when the checkpoint is read, because 0206
    /// has no column to freeze it in.
    #[tokio::test]
    async fn a_merged_checkpoint_reads_back_the_surviving_titles_name() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");
        insert_title(&store, "title-99", "Arrival (Director's Cut)").await;

        let now = timestamp();
        let checkpoint = |title_id: &str, merged_into: Option<&str>| TitleCheckpoint {
            operation_id: "op-1".to_string(),
            title_id: title_id.to_string(),
            sequence: 1,
            state: TitleCheckpointState::Completed,
            classification: Some(TitleLocationClass::CrossLibraryTransfer),
            placement: TitleCheckpointPlacement {
                merged_into_title_id: merged_into.map(str::to_string),
                ..TitleCheckpointPlacement::default()
            },
            files_total: 1,
            files_verified: 1,
            bytes_total: 10,
            bytes_verified: 10,
            detail: None,
            reason_code: None,
            started_at: Some(now),
            updated_at: now,
            completed_at: Some(now),
        };
        for (title_id, merged_into) in [
            ("title-1", Some("title-99")),
            // Merged into a title that has since been deleted.
            ("title-2", Some("title-gone")),
            // Not a merge at all.
            ("title-3", None),
        ] {
            store
                .upsert_location_title_checkpoint(&checkpoint(title_id, merged_into))
                .await
                .expect("the checkpoint should persist");
        }

        let loaded = store
            .list_location_title_checkpoints("op-1")
            .await
            .expect("the read should succeed");
        let named = |title_id: &str| {
            loaded
                .iter()
                .find(|row| row.title_id == title_id)
                .expect("the checkpoint exists")
                .placement
                .clone()
        };

        assert_eq!(
            named("title-1").merged_into_title_name.as_deref(),
            Some("Arrival (Director's Cut)"),
            "the surviving title's name rides the checkpoint read"
        );
        assert_eq!(
            named("title-1").merged_into_title_id.as_deref(),
            Some("title-99"),
            "the id stays beside the name rather than being replaced by it"
        );

        // The join is LEFT on purpose: 0206 keeps these rows free of foreign
        // keys so they outlive a deleted catalog entity. A destination that is
        // gone must still yield its checkpoint, with a null name the reader
        // falls back from.
        assert_eq!(named("title-2").merged_into_title_name, None);
        assert_eq!(
            named("title-2").merged_into_title_id.as_deref(),
            Some("title-gone"),
            "a deleted destination still says which id it was"
        );

        // A non-merging title gains nothing from the join.
        assert_eq!(named("title-3").merged_into_title_id, None);
        assert_eq!(named("title-3").merged_into_title_name, None);
        assert_eq!(loaded.len(), 3, "the join must not multiply rows");
    }

    #[tokio::test]
    async fn each_checkpoint_explanation_lands_in_its_own_column() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        let now = timestamp();
        let checkpoint = |title_id: &str, state, detail: &str| TitleCheckpoint {
            operation_id: "op-1".to_string(),
            title_id: title_id.to_string(),
            sequence: 1,
            state,
            classification: None,
            placement: TitleCheckpointPlacement::default(),
            files_total: 0,
            files_verified: 0,
            bytes_total: 0,
            bytes_verified: 0,
            detail: Some(detail.to_string()),
            reason_code: None,
            started_at: Some(now),
            updated_at: now,
            completed_at: Some(now),
        };

        for (title_id, state, detail) in [
            (
                "warned",
                TitleCheckpointState::CompletedWithWarnings,
                "one companion asset was renamed",
            ),
            (
                "failed",
                TitleCheckpointState::Failed,
                "the destination filesystem is full",
            ),
        ] {
            store
                .upsert_location_title_checkpoint(&checkpoint(title_id, state, detail))
                .await
                .expect("the checkpoint should persist");
        }

        assert_eq!(
            checkpoint_columns(&store, "warned").await,
            (
                None,
                None,
                Some("one companion asset was renamed".to_string())
            ),
            "a warning note is not a failure and must not squat in failure_reason"
        );
        assert_eq!(
            checkpoint_columns(&store, "failed").await,
            (
                None,
                Some("the destination filesystem is full".to_string()),
                None
            )
        );

        // Whichever column holds it, the model reads one detail back.
        let loaded = store
            .list_location_title_checkpoints("op-1")
            .await
            .expect("the read should succeed");
        let details: Vec<Option<&str>> = loaded
            .iter()
            .map(|checkpoint| checkpoint.detail.as_deref())
            .collect();
        assert_eq!(
            details,
            vec![
                Some("the destination filesystem is full"),
                Some("one companion asset was renamed"),
            ]
        );
    }

    #[tokio::test]
    async fn a_checkpoint_that_settles_clean_leaves_every_explanation_null() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        let now = timestamp();
        store
            .upsert_location_title_checkpoint(&TitleCheckpoint {
                operation_id: "op-1".to_string(),
                title_id: "title-1".to_string(),
                sequence: 1,
                state: TitleCheckpointState::Completed,
                classification: None,
                placement: TitleCheckpointPlacement::default(),
                files_total: 1,
                files_verified: 1,
                bytes_total: 100,
                bytes_verified: 100,
                detail: None,
                reason_code: None,
                started_at: Some(now),
                updated_at: now,
                completed_at: Some(now),
            })
            .await
            .expect("the checkpoint should persist");

        assert_eq!(
            checkpoint_columns(&store, "title-1").await,
            (None, None, None)
        );
        assert_eq!(
            store
                .list_location_title_checkpoints("op-1")
                .await
                .expect("the read should succeed")[0]
                .detail,
            None,
            "the read stays tolerant of three NULL explanation columns"
        );
    }

    fn verification(destination: &str, outcome: FileVerificationOutcome) -> FileVerificationRecord {
        FileVerificationRecord {
            operation_id: "op-1".to_string(),
            title_id: "title-1".to_string(),
            media_file_id: Some("file-1".to_string()),
            source_path: "/media/movies/Arrival (2016)/Arrival.mkv".to_string(),
            destination_path: destination.to_string(),
            hashes: Some(StreamedContentHashes {
                size_bytes: 18_446_744_073_709_551_000,
                crc_algorithm: MoveCrcAlgorithm::Crc64Nvme,
                move_crc: 18_446_744_073_709_551_615,
                full_blake3: "abc123".to_string(),
            }),
            depth: AppliedVerificationDepth::exact(VerificationDepth::Full),
            outcome,
            detail: None,
            content_matched: false,
            verified_at: timestamp(),
        }
    }

    #[tokio::test]
    async fn file_page_proofs_are_scoped_to_title_and_requested_paths() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .unwrap();
        for path in ["/destination/a.mkv", "/destination/b.mkv"] {
            store
                .record_location_file_verification(&verification(
                    path,
                    FileVerificationOutcome::Verified,
                ))
                .await
                .unwrap();
        }
        let paths = vec!["/destination/b.mkv".into()];
        let records = store
            .location_file_verifications_for_paths("op-1", "title-1", &paths)
            .await
            .unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].destination_path, paths[0]);
        assert!(
            store
                .location_file_verifications_for_paths("op-1", "other", &paths)
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .location_file_verifications_for_paths("other", "title-1", &paths)
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .location_file_verifications_for_paths("op-1", "title-1", &[])
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn a_verification_round_trips_including_an_unsigned_crc() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        let record = verification("/archive/Arrival.mkv", FileVerificationOutcome::Verified);
        store
            .record_location_file_verification(&record)
            .await
            .expect("the verification should persist");

        let loaded = store
            .list_location_file_verifications("op-1", Some("title-1"))
            .await
            .expect("the read should succeed");
        assert_eq!(loaded.len(), 1);
        assert_eq!(
            loaded[0]
                .hashes
                .as_ref()
                .expect("the hashes should round-trip")
                .move_crc,
            u64::MAX,
            "a CRC above i64::MAX must survive the text column"
        );
        assert_eq!(loaded[0].outcome, FileVerificationOutcome::Verified);
        assert!(!loaded[0].content_matched);
    }

    /// A destination the quick check matched keeps that on its record, so the
    /// cleanup tells it from a rename or a second link, which also has no
    /// hashes.
    #[tokio::test]
    async fn a_content_match_without_hashes_round_trips() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");
        let matched = FileVerificationRecord {
            hashes: None,
            depth: AppliedVerificationDepth::exact(VerificationDepth::Quick),
            content_matched: true,
            ..verification("/archive/Arrival.mkv", FileVerificationOutcome::Verified)
        };
        let linked = FileVerificationRecord {
            hashes: None,
            content_matched: false,
            ..verification("/archive/Arrival.en.srt", FileVerificationOutcome::Verified)
        };
        store
            .record_location_file_verifications(&[matched, linked])
            .await
            .expect("the verifications should persist");

        let loaded = store
            .list_location_file_verifications("op-1", Some("title-1"))
            .await
            .expect("the read should succeed");
        let by_path = |path: &str| {
            loaded
                .iter()
                .find(|record| record.destination_path == path)
                .expect("recorded")
        };
        assert!(by_path("/archive/Arrival.mkv").content_matched);
        assert!(!by_path("/archive/Arrival.mkv").is_link());
        assert!(!by_path("/archive/Arrival.en.srt").content_matched);
        assert!(by_path("/archive/Arrival.en.srt").is_link());
    }

    #[tokio::test]
    async fn a_batch_of_verifications_lands_together_and_re_recording_it_updates_in_place() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        let records: Vec<_> = (1..=3)
            .map(|index| {
                verification(
                    &format!("/archive/Synthetic.Fixture.000{index}.mkv"),
                    FileVerificationOutcome::Verified,
                )
            })
            .collect();
        store
            .record_location_file_verifications(&records)
            .await
            .expect("the batch should persist");
        store
            .record_location_file_verifications(&records)
            .await
            .expect("re-recording the batch should update in place");
        store
            .record_location_file_verifications(&[])
            .await
            .expect("an empty batch writes nothing");

        let mut loaded: Vec<_> = store
            .list_location_file_verifications("op-1", None)
            .await
            .expect("the read should succeed")
            .into_iter()
            .map(|record| record.destination_path)
            .collect();
        loaded.sort();
        assert_eq!(
            loaded,
            records
                .iter()
                .map(|record| record.destination_path.clone())
                .collect::<Vec<_>>()
        );
    }

    #[tokio::test]
    async fn a_fallback_reason_survives_and_re_recording_a_file_does_not_duplicate_it() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        let mut record = verification("/archive/Arrival.mkv", FileVerificationOutcome::Verified);
        record.depth = AppliedVerificationDepth::quick_fallback();
        record.detail = Some("a cache-bypassed read-back could not run".to_string());
        store
            .record_location_file_verification(&record)
            .await
            .expect("the verification should persist");
        store
            .record_location_file_verification(&record)
            .await
            .expect("re-recording the same destination should update in place");

        let loaded = store
            .list_location_file_verifications("op-1", None)
            .await
            .expect("the read should succeed");
        assert_eq!(loaded.len(), 1, "the 0206 unique index is honored");
        assert!(loaded[0].depth.fell_back);
        assert_eq!(
            loaded[0].detail.as_deref(),
            Some("a cache-bypassed read-back could not run")
        );
        assert_eq!(
            verification_columns(&store, "/archive/Arrival.mkv").await,
            (
                Some("a cache-bypassed read-back could not run".to_string()),
                None,
                None
            ),
            "a fallback reason stays in the column named for it"
        );
    }

    /// `(fallback_reason, failure_reason, detail)` exactly as 0206 holds them.
    async fn verification_columns(
        store: &LocationOperationStore,
        destination: &str,
    ) -> (Option<String>, Option<String>, Option<String>) {
        let row = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT fallback_reason, failure_reason, detail
               FROM location_operation_verifications WHERE destination_path = {}",
            &[SqlArg::Text(destination.to_string())],
        )
        .await
        .expect("the read should succeed")
        .expect("the verification should exist");
        (
            row.opt_text("fallback_reason").expect("column"),
            row.opt_text("failure_reason").expect("column"),
            row.opt_text("detail").expect("column"),
        )
    }

    #[tokio::test]
    async fn each_verification_explanation_lands_in_its_own_column() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        // A destination proven at the depth that was asked for: its note is
        // neither a fallback nor a failure (FR-043).
        let mut proven = verification("/archive/proven.mkv", FileVerificationOutcome::Verified);
        proven.detail = Some("verified (full) against the streaming CRC".to_string());
        // A destination that did not match: a failure, and only a failure.
        let mut mismatched =
            verification("/archive/mismatch.mkv", FileVerificationOutcome::Mismatch);
        mismatched.detail = Some("the read-back CRC did not match".to_string());
        for record in [&proven, &mismatched] {
            store
                .record_location_file_verification(record)
                .await
                .expect("the verification should persist");
        }

        assert_eq!(
            verification_columns(&store, "/archive/proven.mkv").await,
            (
                None,
                None,
                Some("verified (full) against the streaming CRC".to_string())
            ),
            "a clean verification's note must not squat in failure_reason"
        );
        assert_eq!(
            verification_columns(&store, "/archive/mismatch.mkv").await,
            (
                None,
                Some("the read-back CRC did not match".to_string()),
                None
            )
        );

        let details: Vec<Option<String>> = store
            .list_location_file_verifications("op-1", None)
            .await
            .expect("the read should succeed")
            .into_iter()
            .map(|record| record.detail)
            .collect();
        assert_eq!(
            details,
            vec![
                Some("the read-back CRC did not match".to_string()),
                Some("verified (full) against the streaming CRC".to_string()),
            ],
            "whichever column holds it, one detail reads back"
        );
    }

    #[tokio::test]
    async fn only_verified_destinations_are_offered_to_a_resume() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");

        store
            .record_location_file_verification(&verification(
                "/archive/verified.mkv",
                FileVerificationOutcome::Verified,
            ))
            .await
            .expect("the verification should persist");
        store
            .record_location_file_verification(&verification(
                "/archive/mismatch.mkv",
                FileVerificationOutcome::Mismatch,
            ))
            .await
            .expect("the verification should persist");
        store
            .record_location_file_verification(&verification(
                "/archive/unavailable.mkv",
                FileVerificationOutcome::Unavailable,
            ))
            .await
            .expect("the verification should persist");

        let verified = store
            .verified_destination_paths("op-1", "title-1")
            .await
            .expect("the read should succeed");
        assert_eq!(
            verified,
            BTreeSet::from(["/archive/verified.mkv".to_string()]),
            "a resume may only skip files that actually verified"
        );
    }

    #[tokio::test]
    async fn ownership_is_exclusive_until_it_is_released() {
        let store = test_store().await;
        for id in ["op-1", "op-2"] {
            store
                .create_location_operation(&operation(id, LocationOperationState::Moving), None)
                .await
                .expect("the operation should persist");
        }

        let entities = vec![
            OwnedEntity::Title("title-1".to_string()),
            OwnedEntity::Root("root-1".to_string()),
        ];
        assert_eq!(
            store
                .claim_location_operation_ownership("op-1", &entities)
                .await
                .expect("the claim should succeed"),
            LocationOwnershipOutcome::Claimed
        );
        // Re-claiming after a restart is idempotent for the same operation.
        assert_eq!(
            store
                .claim_location_operation_ownership("op-1", &entities)
                .await
                .expect("the re-claim should succeed"),
            LocationOwnershipOutcome::Claimed
        );

        let conflict = store
            .claim_location_operation_ownership(
                "op-2",
                &[
                    OwnedEntity::Title("title-1".to_string()),
                    OwnedEntity::Title("title-2".to_string()),
                ],
            )
            .await
            .expect("the claim should be answered");
        match conflict {
            LocationOwnershipOutcome::Conflict(conflicts) => {
                assert_eq!(conflicts.len(), 1);
                assert_eq!(conflicts[0].operation_id, "op-1");
                assert_eq!(
                    conflicts[0].entity,
                    OwnedEntity::Title("title-1".to_string())
                );
                assert_eq!(conflicts[0].action, GuardedAction::LocationOperation);
            }
            other => panic!("expected a conflict, got {other:?}"),
        }
        assert_eq!(
            store
                .location_ownership_holder(&OwnedEntity::Title("title-2".to_string()))
                .await
                .expect("the read should succeed"),
            None,
            "a refused claim must not leave a partial hold behind"
        );

        assert_eq!(
            store
                .location_ownership_holder(&OwnedEntity::Root("root-1".to_string()))
                .await
                .expect("the read should succeed")
                .as_deref(),
            Some("op-1")
        );
        assert_eq!(
            store
                .list_location_ownership_claims()
                .await
                .expect("the read should succeed")
                .len(),
            2
        );

        assert_eq!(
            store
                .release_location_operation_ownership("op-1")
                .await
                .expect("the release should succeed"),
            2
        );
        assert!(
            store
                .list_location_ownership_claims()
                .await
                .expect("the read should succeed")
                .is_empty()
        );
        assert_eq!(
            store
                .claim_location_operation_ownership("op-2", &entities)
                .await
                .expect("the claim should succeed"),
            LocationOwnershipOutcome::Claimed,
            "a released entity is claimable again"
        );
    }

    #[tokio::test]
    async fn a_deleted_operation_takes_its_rows_with_it() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Moving), None)
            .await
            .expect("the operation should persist");
        store
            .record_location_file_verification(&verification(
                "/archive/verified.mkv",
                FileVerificationOutcome::Verified,
            ))
            .await
            .expect("the verification should persist");

        // The checkpoint and verification tables cascade from the operation, so
        // an operation that is purged leaves no orphan history behind.
        SqlRuntime::execute_write(
            &store.datastore,
            "delete_location_operation",
            "DELETE FROM location_operations WHERE id = {}",
            vec![SqlArg::Text("op-1".to_string())],
        )
        .await
        .expect("the delete should succeed");

        assert!(
            store
                .list_location_file_verifications("op-1", None)
                .await
                .expect("the read should succeed")
                .is_empty()
        );
    }

    async fn stored_plan(store: &LocationOperationStore, operation_id: &str) -> Option<Vec<u8>> {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT plan FROM location_operation_plans WHERE operation_id = {}",
            &[SqlArg::Text(operation_id.to_string())],
        )
        .await
        .expect("the plan row read should succeed")
        .map(|row| {
            row.opt_bytes("plan")
                .expect("the plan should decode")
                .expect("a stored plan is never null")
        })
    }

    #[tokio::test]
    async fn a_plan_is_stored_as_a_zstd_frame_beside_its_operation() {
        let store = test_store().await;
        let plan_json = format!(
            "{{\"titles\":[{}]}}",
            vec!["{\"title_id\":\"title-synthetic\",\"files\":[]}"; 2_000].join(",")
        );
        store
            .create_location_operation(
                &operation("op-1", LocationOperationState::Queued),
                Some(&plan_json),
            )
            .await
            .expect("the operation should persist");

        let stored = stored_plan(&store, "op-1")
            .await
            .expect("the plan row should exist");
        assert!(stored.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]));
        assert!(stored.len() < plan_json.len() / 10);
        assert_eq!(
            store
                .get_location_operation_plan_json("op-1")
                .await
                .expect("the plan read should succeed"),
            Some(plan_json)
        );
    }

    #[tokio::test]
    async fn an_operation_without_a_plan_stores_no_plan_row() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Queued), None)
            .await
            .expect("the operation should persist");

        assert_eq!(stored_plan(&store, "op-1").await, None);
        assert_eq!(
            store
                .get_location_operation_plan_json("op-1")
                .await
                .expect("the plan read should succeed"),
            None
        );
        assert_eq!(
            store
                .get_location_operation_plan_json("op-missing")
                .await
                .expect("the plan read should succeed"),
            None
        );
    }

    #[tokio::test]
    async fn a_plan_copied_as_plain_bytes_by_the_migration_reads_back() {
        let store = test_store().await;
        store
            .create_location_operation(&operation("op-1", LocationOperationState::Queued), None)
            .await
            .expect("the operation should persist");
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_legacy_plan",
            "INSERT INTO location_operation_plans (operation_id, plan) VALUES ({}, {})",
            vec![
                SqlArg::Text("op-1".to_string()),
                SqlArg::OptBytes(Some(b"{\"titles\":[]}".to_vec())),
            ],
        )
        .await
        .expect("the legacy plan should insert");

        assert_eq!(
            store
                .get_location_operation_plan_json("op-1")
                .await
                .expect("the plan read should succeed")
                .as_deref(),
            Some("{\"titles\":[]}")
        );
    }

    #[tokio::test]
    async fn progress_and_cancel_writes_leave_the_plan_row_alone_and_delete_takes_it() {
        let store = test_store().await;
        store
            .create_location_operation(
                &operation("op-1", LocationOperationState::Moving),
                Some("{\"titles\":[]}"),
            )
            .await
            .expect("the operation should persist");
        // A sentinel no store write produces: any rewrite of the plan row
        // would replace it.
        SqlRuntime::execute_write(
            &store.datastore,
            "seed_sentinel_plan",
            "UPDATE location_operation_plans SET plan = {} WHERE operation_id = {}",
            vec![
                SqlArg::OptBytes(Some(b"{\"sentinel\":true}".to_vec())),
                SqlArg::Text("op-1".to_string()),
            ],
        )
        .await
        .expect("the sentinel should write");

        store
            .update_location_operation_progress(&LocationOperationProgress {
                operation_id: "op-1".to_string(),
                state: LocationOperationState::Moving,
                counters: LocationOperationCounters {
                    titles_total: 2,
                    files_total: 5,
                    bytes_total: 500,
                    ..LocationOperationCounters::default()
                },
                verification_fallback_count: 0,
                detail: None,
                reason_code: None,
                clear_detail: false,
                started_at: Some(timestamp()),
                completed_at: None,
            })
            .await
            .expect("the progress write should succeed");
        assert!(
            store
                .request_location_operation_cancel("op-1")
                .await
                .expect("the cancel should succeed")
        );
        assert_eq!(
            stored_plan(&store, "op-1").await.as_deref(),
            Some(&b"{\"sentinel\":true}"[..])
        );

        SqlRuntime::execute_write(
            &store.datastore,
            "delete_location_operation",
            "DELETE FROM location_operations WHERE id = {}",
            vec![SqlArg::Text("op-1".to_string())],
        )
        .await
        .expect("the delete should succeed");
        assert_eq!(stored_plan(&store, "op-1").await, None);
    }

    fn terminal_progress(
        operation_id: &str,
        state: LocationOperationState,
    ) -> LocationOperationProgress {
        LocationOperationProgress {
            operation_id: operation_id.to_string(),
            state,
            counters: LocationOperationCounters {
                titles_total: 1,
                titles_processed: 1,
                ..LocationOperationCounters::default()
            },
            verification_fallback_count: 0,
            detail: None,
            reason_code: None,
            clear_detail: true,
            started_at: Some(timestamp()),
            completed_at: Some(timestamp()),
        }
    }

    #[tokio::test]
    async fn completing_an_operation_keeps_its_plan_and_its_row() {
        for state in [
            LocationOperationState::Completed,
            LocationOperationState::CompletedWithWarnings,
        ] {
            let store = test_store().await;
            store
                .create_location_operation(
                    &operation("op-1", LocationOperationState::Moving),
                    Some("{\"titles\":[]}"),
                )
                .await
                .expect("the operation should persist");

            store
                .update_location_operation_progress(&terminal_progress("op-1", state))
                .await
                .expect("the terminal write should succeed");

            assert!(stored_plan(&store, "op-1").await.is_some(), "{state:?}");
            let operation = store
                .get_location_operation("op-1")
                .await
                .expect("the operation read should succeed")
                .expect("the operation row stays");
            assert_eq!(operation.state, state);
            assert!(operation.completed_at.is_some());
            assert_eq!(
                store
                    .get_location_operation_plan_json("op-1")
                    .await
                    .expect("the plan read should succeed")
                    .as_deref(),
                Some("{\"titles\":[]}"),
                "{state:?}"
            );
        }
    }

    #[tokio::test]
    async fn no_terminal_or_progress_write_drops_the_plan() {
        let store = test_store().await;
        let mut multi_source = operation("op-multi-source", LocationOperationState::Moving);
        multi_source.source_library_id = None;
        store
            .create_location_operation(&multi_source, Some("{\"titles\":[]}"))
            .await
            .expect("the operation should persist");
        for id in ["op-failed", "op-canceled", "op-working"] {
            store
                .create_location_operation(
                    &operation(id, LocationOperationState::Moving),
                    Some("{\"titles\":[]}"),
                )
                .await
                .expect("the operation should persist");
        }

        store
            .update_location_operation_progress(&terminal_progress(
                "op-multi-source",
                LocationOperationState::Completed,
            ))
            .await
            .expect("the terminal write should succeed");
        store
            .update_location_operation_progress(&terminal_progress(
                "op-failed",
                LocationOperationState::Failed,
            ))
            .await
            .expect("the terminal write should succeed");
        store
            .update_location_operation_progress(&terminal_progress(
                "op-canceled",
                LocationOperationState::Canceled,
            ))
            .await
            .expect("the terminal write should succeed");
        let mut working = terminal_progress("op-working", LocationOperationState::CleaningUp);
        working.completed_at = None;
        store
            .update_location_operation_progress(&working)
            .await
            .expect("the progress write should succeed");

        for id in ["op-multi-source", "op-failed", "op-canceled", "op-working"] {
            assert_eq!(
                store
                    .get_location_operation_plan_json(id)
                    .await
                    .expect("the plan read should succeed")
                    .as_deref(),
                Some("{\"titles\":[]}"),
                "{id} keeps its plan"
            );
        }
    }

    #[tokio::test]
    async fn a_completion_the_row_refuses_leaves_the_plan() {
        let store = test_store().await;
        let mut queued = operation("op-1", LocationOperationState::Queued);
        queued.started_at = None;
        store
            .create_location_operation(&queued, Some("{\"titles\":[]}"))
            .await
            .expect("the operation should persist");
        // Canceled before it started: a late progress write must not land.
        assert!(
            store
                .request_location_operation_cancel("op-1")
                .await
                .expect("the cancel should succeed")
        );

        let refused = store
            .update_location_operation_progress(&terminal_progress(
                "op-1",
                LocationOperationState::Completed,
            ))
            .await;
        assert!(refused.is_err());
        assert!(stored_plan(&store, "op-1").await.is_some());
        assert_eq!(
            store
                .get_location_operation("op-1")
                .await
                .expect("the operation read should succeed")
                .expect("the operation row stays")
                .state,
            LocationOperationState::Canceled
        );
    }
}
