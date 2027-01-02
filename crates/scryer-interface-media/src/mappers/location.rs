//! Projections between the location subsystem's application types and the
//! GraphQL location surface (US2, FR-080 to FR-083).
//!
//! Nothing here derives a fact the application did not state. An unprobed
//! free-space estimate stays unknown, a plan section's sample stays a sample
//! beside its complete count, and paths are converted from their stored
//! encoding to the real filesystem spelling on the way out.

use graphql_turbo::ID;
use scryer_application::AppError;
use scryer_application::location::asset_listing::{
    DeduplicatedAsset, LocationOperationAssetListing, RenamedAsset, TitleAssetListing,
};
use scryer_application::location::classify::{
    DestinationRequest, SelectionClassification, TitleClassification, TitleLocationClass,
};
use scryer_application::location::identity::{DestinationIdentityOutcome, MetadataIdentity};
use scryer_application::location::merge::summary::MergePreviewSummary;
use scryer_application::location::model::{
    LocationExecutionMode, LocationOperation, LocationOperationCounters, LocationOperationType,
    TitleCheckpoint, VerificationDepth,
};
use scryer_application::location::operations::{LocationRetrySelection, RootMovePreview};
use scryer_application::location::preview::{
    FreeSpaceEstimate, LocationPlan, PLAN_SECTION_SAMPLE_LIMIT, PlanConfirmation, PlanCounts,
    PlanFingerprint, PlanItem, PlanItemKind, PlanSection, VerificationStatement,
};
use scryer_application::location::root_scope::{
    BlockedTitle, ClassifiedRootEntry, PlannedRootScope, RootContentClass, RootContentInventory,
    RootIdentityRetention, RootRetirementContract, TitleAccounting,
};
use scryer_application::location::root_scope_execution::RootScopeCallDestination;
use scryer_application::location::transfer_effects::{FILES_KEEP_THEIR_NAMES, FacetConversion};

use crate::types::{
    AbandonLocationOperationPayload, CancelLocationOperationPayload,
    LocationAmbiguousDestinationCandidatePayload, LocationBlockedTitlePayload,
    LocationClassificationGroupPayload, LocationClassifiedTitlePayload,
    LocationConsolidationClassificationPayload, LocationDefaultRootTransferPayload,
    LocationDestinationInput, LocationExecutionModeInput, LocationFacetConversionPayload,
    LocationFacetConvertedSettingPayload, LocationFreeSpaceEstimatePayload,
    LocationMergeBlockedRecordPayload, LocationMergePreviewPayload,
    LocationMergeQualityProfileBlockPayload, LocationMergeRoleChangePayload,
    LocationOperationAssetListingPayload, LocationOperationCountersPayload,
    LocationOperationDeduplicatedAssetPayload, LocationOperationPayload,
    LocationOperationPreviewPayload, LocationOperationRenamedAssetPayload,
    LocationOperationTitleAssetsPayload, LocationPlanConfirmationPayload,
    LocationPlanCountsPayload, LocationPlanItemPayload, LocationPlanKindCountPayload,
    LocationPlanSectionPayload, LocationRetrySelectionPayload, LocationRetryTitlePayload,
    LocationRootContentBucketPayload, LocationRootContentEntryPayload,
    LocationRootContentInventoryPayload, LocationRootIdentityRetentionPayload,
    LocationRootRetirementBlockerPayload, LocationRootRetirementContractPayload,
    LocationRootScopePreviewPayload, LocationSampledPathsPayload,
    LocationSelectionClassificationPayload, LocationTitleAccountingPayload,
    LocationTitleCheckpointPayload, LocationVerificationStatementPayload, Long, MediaFacetValue,
    ResumeLocationOperationPayload, StartLocationOperationPayload, VerificationDepthValue,
};

/// Plan-item kinds in the order the preview presents them; the same order the
/// plan builder emits its sections in.
const PLAN_ITEM_KINDS: [PlanItemKind; 10] = [
    PlanItemKind::Move,
    PlanItemKind::Rename,
    PlanItemKind::Merge,
    PlanItemKind::Dedup,
    PlanItemKind::CatalogChange,
    PlanItemKind::RoleChange,
    PlanItemKind::NoOp,
    PlanItemKind::Blocked,
    PlanItemKind::UnmanagedContent,
    PlanItemKind::Warning,
];

/// Old journals may contain technical diagnostics. Keep them in storage/logs,
/// while projecting the same plain-language copy through queries and streams.
pub fn transfer_message(detail: &str) -> String {
    let lower = detail.to_ascii_lowercase();
    let technical = lower
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|word| {
            matches!(word, "blake3" | "crc" | "crc64_nvme" | "crc32c" | "crc64")
                || (word.starts_with("0x") && word.len() > 8)
                || (word.len() >= 32 && word.bytes().all(|c| c.is_ascii_hexdigit()))
        });
    if technical {
        "A file could not be verified. Its source was preserved. Retry the transfer; detailed diagnostics are available in the logs.".into()
    } else {
        detail.to_string()
    }
}

/// A title's outcome as the API gives it: the detail in the same plain
/// language as `transfer_message`, and the refusal's code and facts verbatim.
pub fn from_location_transfer_title_outcome(
    outcome: scryer_application::location::live::TransferTitleOutcome,
) -> crate::types::LocationTransferTitleOutcomePayload {
    use scryer_application::location::live::TitleRefusalFact;
    let (refusal_reason, refusal_facts) = match outcome.refusal {
        Some(refusal) => {
            let facts = (!refusal.facts.is_empty()).then(|| {
                graphql_turbo::Json(serde_json::Value::Object(
                    refusal
                        .facts
                        .into_iter()
                        .map(|(key, value)| {
                            let value = match value {
                                TitleRefusalFact::Text(text) => serde_json::Value::String(text),
                                TitleRefusalFact::List(items) => serde_json::Value::Array(
                                    items.into_iter().map(serde_json::Value::String).collect(),
                                ),
                            };
                            (key, value)
                        })
                        .collect(),
                ))
            });
            (Some(refusal.reason), facts)
        }
        None => (None, None),
    };
    crate::types::LocationTransferTitleOutcomePayload {
        detail: outcome.detail.as_deref().map(transfer_message),
        refusal_reason,
        refusal_facts,
    }
}

pub fn from_location_transfer(
    snapshot: scryer_application::location::live::TransferSnapshot,
) -> crate::types::LocationTransferSnapshotPayload {
    use crate::types::{LocationTransferSnapshotPayload, LocationTransferTitlePayload};
    use scryer_application::location::model::TitleCheckpointState;
    LocationTransferSnapshotPayload {
        generation: Long(snapshot.version.generation),
        revision: Long(snapshot.version.revision),
        operation: from_location_operation(&snapshot.operation, &[]),
        progress_basis_points: snapshot.progress_basis_points as i32,
        eta_seconds: snapshot.eta_seconds.map(Long),
        total_count: Long(snapshot.total_count),
        has_more: snapshot.has_more,
        files: snapshot
            .files
            .into_iter()
            .map(|file| crate::types::LocationTransferFilePayload {
                reason_code: file.reason_code,
                original_destination_path: display_path(&file.original_destination_path),
                verification_total_bytes: Long(
                    file.verification_total_bytes.min(i64::MAX as u64) as i64
                ),
                source_path: display_path(&file.source_path),
                destination_path: display_path(&file.destination_path),
                size_bytes: bytes(file.size_bytes),
                state: file.state,
                copy_bytes: bytes(file.copy_bytes),
                verification_bytes: bytes(file.verification_bytes),
                detail: file.detail.as_deref().map(transfer_message),
            })
            .collect(),
        titles: snapshot
            .titles
            .into_iter()
            .map(|row| LocationTransferTitlePayload {
                // A completed title's detail holds the plan's own statements
                // (the merge it promised, a companion kept under a new name),
                // not an exception; a detail on any other state is one.
                has_exception: (row.detail.is_some()
                    && row.state != TitleCheckpointState::Completed)
                    || matches!(
                        row.state,
                        TitleCheckpointState::Failed
                            | TitleCheckpointState::Blocked
                            | TitleCheckpointState::CompletedWithWarnings
                    ),
                title_id: ID(row.title_id),
                name: row.name,
                state: row.state.into(),
                files_total: Long(row.files_total),
                files_done: Long(row.files_done),
                bytes_total: bytes(row.bytes_total),
                copy_bytes: bytes(row.copy_bytes),
                verification_bytes: bytes(row.verification_bytes),
                copying: row.copying.min(i32::MAX as usize) as i32,
                verifying: row.verifying.min(i32::MAX as usize) as i32,
                recording: row.recording.min(i32::MAX as usize) as i32,
                current_file: row.current_file.as_deref().map(display_path),
            })
            .collect(),
    }
}

/// Every class a selection is grouped into, so the preview can present all six
/// groups whether or not the selection populated them (FR-015).
const TITLE_LOCATION_CLASSES: [TitleLocationClass; 6] = [
    TitleLocationClass::CrossLibraryTransfer,
    TitleLocationClass::RootMove,
    TitleLocationClass::NoOp,
    TitleLocationClass::CatalogOnly,
    TitleLocationClass::Incompatible,
    TitleLocationClass::NeedsResolution,
];

/// Stored paths carry an internal escape form for names the platform cannot
/// spell in UTF-8; the API always hands back the real path.
fn display_path(path: &str) -> String {
    scryer_application::stored_paths::stored_path_to_display_string(path)
}

/// Byte counts are unsigned in the planner and signed on the wire; a value that
/// cannot be represented is clamped rather than wrapped into a negative size.
fn bytes(value: u64) -> Long {
    Long::from_u64_saturating(value)
}

pub fn pending_import_conflict_request(
    input: crate::types::PendingImportConflictInput,
) -> scryer_application::location::conflicts::ConflictRequest {
    use crate::types::{PendingImportConflictLeftovers, PendingImportConflictPolicy};
    use scryer_application::location::conflicts::{
        ConflictLeftovers, ConflictPolicy, ConflictRequest,
    };
    ConflictRequest {
        pending_import_ids: input
            .pending_import_ids
            .into_iter()
            .map(|id| id.to_string())
            .collect(),
        policy: match input.policy {
            PendingImportConflictPolicy::AdoptAll => ConflictPolicy::AdoptAll,
            PendingImportConflictPolicy::KeepOne => ConflictPolicy::KeepOne,
        },
        leftovers: match input.leftovers {
            PendingImportConflictLeftovers::PreserveAll => ConflictLeftovers::PreserveAll,
            PendingImportConflictLeftovers::MediaOnly => ConflictLeftovers::MediaOnly,
        },
    }
}

pub fn from_pending_import_conflict_preview(
    preview: scryer_application::location::conflicts::ConflictPreview,
) -> crate::types::PendingImportConflictPreviewPayload {
    use crate::types::{PendingImportConflictPreviewPayload, PendingImportConflictRowPayload};
    PendingImportConflictPreviewPayload {
        plan_fingerprint: preview.plan_fingerprint,
        total_count: preview.total_count,
        actionable_count: preview.actionable_count,
        failed_count: preview.failed_count,
        sampled: preview.sampled,
        rows: preview
            .rows
            .into_iter()
            .map(|row| PendingImportConflictRowPayload {
                pending_import_id: ID(row.pending_import_id),
                title_id: ID(row.title_id),
                title_name: row.title_name,
                survivor_path: display_path(&row.survivor_path),
                primary_path: display_path(&row.primary_path),
                move_bytes: bytes(row.move_bytes),
                recycle_bytes: bytes(row.recycle_bytes),
                recycle_count: row.recycle_count,
                collision_renames: row.collision_renames,
                collision_rename_samples: row
                    .collision_rename_samples
                    .into_iter()
                    .map(|rename| crate::types::PendingImportConflictRenamePayload {
                        source_path: display_path(&rename.source_path),
                        destination_path: display_path(&rename.destination_path),
                    })
                    .collect(),
                leftover_count: row.leftover_count,
                leftover_bytes: bytes(row.leftover_bytes),
                leftover_paths: row
                    .leftover_paths
                    .iter()
                    .map(|path| display_path(path))
                    .collect(),
                recycle_paths: row
                    .recycle_paths
                    .iter()
                    .map(|path| display_path(path))
                    .collect(),
                files_sampled: row.files_sampled,
                error_reason: row.error_reason,
                error_message: row.error_message,
            })
            .collect(),
        permanent_delete_count: preview.permanent_delete_count,
        permanent_delete_bytes: bytes(preview.permanent_delete_bytes),
        permanent_delete_paths: preview
            .permanent_delete_paths
            .iter()
            .map(|path| display_path(path))
            .collect(),
        permanent_delete_sampled: preview.permanent_delete_sampled,
        requires_permanent_delete_confirmation: preview.requires_permanent_delete_confirmation,
    }
}

pub fn from_pending_import_conflict_task(
    task: scryer_application::location::conflicts::ConflictTask,
) -> crate::types::PendingImportConflictTaskPayload {
    crate::types::PendingImportConflictTaskPayload {
        job_run_id: ID(task.job_run_id),
        total_count: task.total_count,
        settled_count: task.settled_count,
        failed_count: task.failed_count,
        operation_ids: task.operation_ids.into_iter().map(ID).collect(),
        completed: task.completed,
    }
}

fn from_verification_depth(value: VerificationDepth) -> VerificationDepthValue {
    match value {
        VerificationDepth::Full => VerificationDepthValue::Full,
        VerificationDepth::Quick => VerificationDepthValue::Quick,
    }
}

/// The destination a client asked for. Both fields stay optional: the classifier
/// is what decides where a title with no explicit root ends up.
/// The execution mode a request asked for.
///
/// Omitting the field is the managed move, so a client that names no mode keeps
/// the behavior it already had. `CATALOG_ONLY` is not in the input enum at all:
/// it is the server's own conclusion about a fileless selection (FR-076), never
/// something a caller may claim.
pub fn location_execution_mode_into_application(
    input: Option<LocationExecutionModeInput>,
) -> LocationExecutionMode {
    match input {
        Some(LocationExecutionModeInput::UserMovedFiles) => LocationExecutionMode::UserMovedFiles,
        Some(LocationExecutionModeInput::MoveWithScryer) | None => {
            LocationExecutionMode::MoveWithScryer
        }
    }
}

// `CATALOG_ONLY` stays unrequestable everywhere: it is the server's own
// conclusion about a root with no files on it (FR-076).

/// FR-020's one destination, in the two forms a client may name it.
///
/// The schema cannot say "exactly one of these two", so this is where that is
/// said — for the preview query and the start mutation alike, so a confirmation
/// is refused for the same reason and in the same words as the preview it
/// claims to confirm. Which of the two forms it is does **not** decide the
/// branch: a path that resolves to a configured root of the library is planned
/// as a fold, which is the application's call to make, not the interface's.
pub fn root_scope_destination(
    destination_path: Option<String>,
    destination_root_id: Option<ID>,
) -> Result<RootScopeCallDestination, AppError> {
    match (destination_path, destination_root_id) {
        (Some(path), None) => Ok(RootScopeCallDestination::Path(path)),
        (None, Some(root_id)) => Ok(RootScopeCallDestination::Root(root_id.to_string())),
        _ => Err(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::LocationDestinationInvalid,
            "name exactly one of a destination path or a destination root",
        )),
    }
}

pub fn location_destination_into_application(
    input: LocationDestinationInput,
) -> DestinationRequest {
    DestinationRequest {
        library_id: input.library_id.map(|id| id.to_string()),
        root_id: input.root_id.map(|id| id.to_string()),
    }
}

fn from_plan_item(item: &PlanItem) -> LocationPlanItemPayload {
    LocationPlanItemPayload {
        kind: item.kind.into(),
        title_id: item.title_id.clone().map(ID::from),
        media_file_id: item.media_file_id.clone().map(ID::from),
        source_path: item.source_path.as_deref().map(display_path),
        destination_path: item.destination_path.as_deref().map(display_path),
        size_bytes: bytes(item.size_bytes),
        same_volume: item.same_volume,
        reason_code: item.reason_code.clone(),
        detail: item.detail.as_deref().map(transfer_message),
    }
}

fn from_plan_section(section: &PlanSection) -> LocationPlanSectionPayload {
    LocationPlanSectionPayload {
        kind: section.kind.into(),
        items_total: Long(section.items.total),
        bytes_total: Long(section.bytes_total),
        complete: section.items.is_complete(),
        items: section.items.items.iter().map(from_plan_item).collect(),
    }
}

fn from_plan_counts(counts: &PlanCounts) -> LocationPlanCountsPayload {
    LocationPlanCountsPayload {
        items_total: Long(counts.items_total),
        titles_total: Long(counts.titles_total),
        files_total: Long(counts.files_total),
        bytes_total: Long(counts.bytes_total),
        by_kind: PLAN_ITEM_KINDS
            .iter()
            .map(|kind| LocationPlanKindCountPayload {
                kind: (*kind).into(),
                count: Long(counts.for_kind(*kind)),
            })
            .collect(),
    }
}

fn from_classified_title(title: &TitleClassification) -> LocationClassifiedTitlePayload {
    let identity = title.destination_identity.as_ref();
    LocationClassifiedTitlePayload {
        title_id: ID::from(title.title_id.clone()),
        class: title.class.into(),
        source_library_id: ID::from(title.source_library_id.clone()),
        source_root_id: ID::from(title.source_root_id.clone()),
        source_folder_path: title.source_folder_path.as_deref().map(display_path),
        destination_library_id: ID::from(title.destination_library_id.clone()),
        destination_root_id: ID::from(title.destination_root_id.clone()),
        reason_code: title.reason_code.clone(),
        reason: title.reason.clone(),
        blocks_start: title.blocks_start(),
        destination_identity_match: identity.map(|outcome| outcome.match_kind.into()),
        merge_target_title_id: title
            .merge_target_title_id()
            .map(|id| ID::from(id.to_string())),
        // US7: detection already named the title that survives, so the merge
        // statement reads "merges into “X”" instead of quoting an id. Sourced
        // from the same outcome as the id beside it — the two can never disagree.
        merge_target_title_name: title.merge_target_title_name().map(ToString::to_string),
        same_named_destination_title_id: title
            .same_named_destination_title_id()
            .map(|id| ID::from(id.to_string())),
        same_named_destination_title_name: identity
            .and_then(|outcome| outcome.same_name_title_name.clone()),
        ambiguous_destination_title_ids: identity
            .map_or_default(DestinationIdentityOutcome::ambiguous_title_ids)
            .into_iter()
            .map(ID::from)
            .collect(),
        // FR-055: the ids alone cannot be chosen between. The candidates carry
        // the name the user reads and the identities that put each one on the
        // list, and they are emitted only for an outcome that actually needs
        // resolving — `ambiguous_title_ids` is empty for every other one, so
        // the two lists always agree.
        ambiguous_destination_candidates: identity
            .filter(|outcome| outcome.needs_resolution())
            .map_or_default(|outcome| {
                outcome
                    .candidates
                    .iter()
                    .map(|candidate| LocationAmbiguousDestinationCandidatePayload {
                        title_id: ID::from(candidate.title_id.clone()),
                        title_name: candidate.title_name.clone(),
                        shared_identities: candidate
                            .shared_identities
                            .iter()
                            .map(MetadataIdentity::display)
                            .collect(),
                    })
                    .collect()
            }),
        facet_conversion: title.facet_conversion.as_ref().map(from_facet_conversion),
    }
}

/// FR-057/FR-058: the conversion, its affected settings, and the sentence that
/// says file names are not part of it.
fn from_facet_conversion(conversion: &FacetConversion) -> LocationFacetConversionPayload {
    LocationFacetConversionPayload {
        from_facet: MediaFacetValue::from_domain(conversion.from.clone()),
        to_facet: MediaFacetValue::from_domain(conversion.to.clone()),
        settings: conversion
            .settings
            .iter()
            .map(|setting| LocationFacetConvertedSettingPayload {
                setting: setting.setting.clone(),
                label: setting.label.clone(),
                value: setting.value.clone(),
                disposition: setting.disposition.into(),
                detail: setting.detail.clone(),
            })
            .collect(),
        files_keep_their_names: FILES_KEEP_THEIR_NAMES.to_string(),
    }
}

/// Groups the selection into all six classes, in a stable order, counting
/// every selected title (FR-015, SC-005). Each group lists its titles the way
/// plan sections are sampled.
fn from_selection_classification(
    classification: &SelectionClassification,
) -> LocationSelectionClassificationPayload {
    let groups = TITLE_LOCATION_CLASSES
        .iter()
        .map(|class| {
            let sampled = classification.sampled_titles_in(*class, PLAN_SECTION_SAMPLE_LIMIT);
            LocationClassificationGroupPayload {
                class: (*class).into(),
                count: Long(sampled.total),
                complete: sampled.is_complete(),
                titles: sampled
                    .items
                    .iter()
                    .map(|title| from_classified_title(title))
                    .collect(),
            }
        })
        .collect();
    LocationSelectionClassificationPayload {
        groups,
        titles_total: Long(classification.titles.len() as i64),
        blocks_start: classification.blocks_start(),
    }
}

fn from_free_space_estimate(estimate: &FreeSpaceEstimate) -> LocationFreeSpaceEstimatePayload {
    LocationFreeSpaceEstimatePayload {
        destination_required_bytes: bytes(estimate.destination_required_bytes),
        destination_total_required_bytes: bytes(estimate.destination_total_required_bytes()),
        destination_available_bytes: estimate.destination_available_bytes.map(bytes),
        recycle_required_bytes: bytes(estimate.recycle_required_bytes),
        recycle_available_bytes: estimate.recycle_available_bytes.map(bytes),
        same_volume_move: estimate.same_volume_move,
        recycle_on_other_volume: estimate.recycle_on_other_volume,
        recycle_shares_destination_volume: estimate.recycle_shares_destination_volume,
        recycling_available: estimate.recycling_available,
        probed: estimate.probed,
        sufficient: estimate.sufficient(),
    }
}

fn from_verification_statement(
    statement: &VerificationStatement,
) -> LocationVerificationStatementPayload {
    LocationVerificationStatementPayload {
        depth: from_verification_depth(statement.depth),
        files: Long(statement.files),
        bytes: Long(statement.bytes),
        applies: statement.applies(),
    }
}

fn from_plan_confirmation(confirmation: &PlanConfirmation) -> LocationPlanConfirmationPayload {
    LocationPlanConfirmationPayload {
        requirement: confirmation.requirement.into(),
        typed_phrase: confirmation.typed_phrase.clone(),
        typed_prompt: confirmation.typed_prompt.clone(),
    }
}

fn from_location_plan(
    plan: &LocationPlan,
    classification: LocationSelectionClassificationPayload,
    warnings: Vec<String>,
) -> LocationOperationPreviewPayload {
    LocationOperationPreviewPayload {
        folders: Vec::new(),
        plan_fingerprint: plan.fingerprint.0.clone(),
        operation_type: plan.header.operation_type.into(),
        mode: plan.header.mode.into(),
        source_library_id: plan.header.source_library_id.clone().map(ID::from),
        destination_library_id: plan.header.destination_library_id.clone().map(ID::from),
        source_root_id: plan.header.source_root_id.clone().map(ID::from),
        destination_root_id: plan.header.destination_root_id.clone().map(ID::from),
        selection: plan
            .header
            .selection
            .iter()
            .cloned()
            .map(ID::from)
            .collect(),
        counts: from_plan_counts(&plan.counts),
        sections: plan.sections.iter().map(from_plan_section).collect(),
        // The plan carries per-class counts only; the grouped per-title entries
        // come from the classification the preview returns beside it.
        classification,
        free_space: from_free_space_estimate(&plan.free_space),
        verification: from_verification_statement(&plan.verification),
        confirmation: from_plan_confirmation(&plan.confirmation),
        warnings: warnings
            .iter()
            .map(|warning| transfer_message(warning))
            .collect(),
        blocks_start: plan.blocks_start(),
        merges: plan.merges.iter().map(from_merge_summary).collect(),
    }
}

// ── US7: the merge preview (FR-071) ─────────────────────────────────────────

fn from_merge_summary(summary: &MergePreviewSummary) -> LocationMergePreviewPayload {
    LocationMergePreviewPayload {
        source_title_id: ID::from(summary.source_title_id.clone()),
        destination_title_id: ID::from(summary.destination_title_id.clone()),
        destination_title_name: summary.destination_title_name.clone(),
        source_library_id: summary.source_library_id.clone().map(ID::from),
        destination_library_id: summary.destination_library_id.clone().map(ID::from),
        blocked: summary.is_blocked(),
        blocked_records: summary
            .blocked
            .iter()
            .map(|record| LocationMergeBlockedRecordPayload {
                table: record.table.clone(),
                reason: record.reason.into(),
                source_id: ID::from(record.source_id.clone()),
                detail: record.detail.clone(),
            })
            .collect(),
        media_files_repointed: Long(summary.media_files_repointed),
        role_changes: summary
            .role_changes
            .iter()
            .map(|change| LocationMergeRoleChangePayload {
                file_id: ID::from(change.file_id.clone()),
                source_episode_id: change.source_episode_id.clone().map(ID::from),
                destination_episode_id: change.destination_episode_id.clone().map(ID::from),
                previous_role: change.previous_role.into(),
                new_role: change.new_role.into(),
                reason: change.reason.into(),
                // Phrased by the application, not here: the plan item and this
                // payload have to say the same thing about the same demotion.
                detail: change.describe(),
                episode_label: change.episode_label.clone(),
                file_name: change.file_name.clone(),
            })
            .collect(),
        role_demotions: Long(summary.role_demotions),
        history_rows_carried: Long(summary.history_rows_carried),
        source_records_dropped: Long(summary.source_records_dropped),
        quality_profile_blocks: summary
            .quality_profile_blocks
            .iter()
            .map(|block| LocationMergeQualityProfileBlockPayload {
                file_id: ID::from(block.file_id.clone()),
                file_name: block.file_name.clone(),
                quality_profile_key: block.profile_slot.as_str().to_string(),
                reason_code:
                    scryer_application::LocationReason::MergeQualityProfileNotOnDestination
                        .code()
                        .to_string(),
            })
            .collect(),
    }
}

/// The complete root-move preview: the fingerprinted plan plus the grouped
/// classification the plan only counts (FR-015, FR-080, FR-081).
pub fn from_root_move_preview(preview: &RootMovePreview) -> LocationOperationPreviewPayload {
    let mut payload = from_location_plan(
        &preview.plan,
        from_selection_classification(&preview.classification),
        preview.warnings.clone(),
    );
    // The classification groups are sampled, so the user-moved-files table
    // cannot read a no-op title's placement from them. A no-op title has no
    // plan entry; its destination is the folder it already occupies.
    let planned: std::collections::HashSet<&str> = preview
        .execution
        .titles
        .iter()
        .map(|title| title.title_id.as_str())
        .collect();
    let no_ops = preview.classification.titles.iter().filter(|title| {
        title.class == TitleLocationClass::NoOp && !planned.contains(title.title_id.as_str())
    });
    let mut folders: Vec<crate::types::LocationTitleFoldersPayload> = preview
        .execution
        .titles
        .iter()
        .map(|title| crate::types::LocationTitleFoldersPayload {
            title_id: ID(title.title_id.clone()),
            source: title.source_folder_path.as_deref().map(display_path),
            destination: title.destination_folder_path.as_deref().map(display_path),
        })
        .collect();
    folders.extend(no_ops.map(|title| {
        let folder = title.source_folder_path.as_deref().map(display_path);
        crate::types::LocationTitleFoldersPayload {
            title_id: ID(title.title_id.clone()),
            source: folder.clone(),
            destination: folder,
        }
    }));
    payload.folders = folders;
    payload
}

// ── US4 and US5: the two root-scoped previews (FR-020 to FR-029) ─────────────

/// The six classification groups for a plan that has no title selection.
///
/// A root-scoped operation covers every title assigned to the root and offers
/// no way to exclude one, so there is no per-title selection to group: the plan
/// carries per-class counts and nothing else. The groups are still all six, in
/// the same order, so a client renders the same control it renders for a move;
/// the titles that need naming come from the accounting ledger instead
/// (FR-023).
fn from_classification_counts(
    counts: &scryer_application::location::classify::ClassificationCounts,
) -> LocationSelectionClassificationPayload {
    let count_for = |class: TitleLocationClass| match class {
        TitleLocationClass::CrossLibraryTransfer => counts.cross_library_transfer,
        TitleLocationClass::RootMove => counts.root_move,
        TitleLocationClass::NoOp => counts.no_op,
        TitleLocationClass::CatalogOnly => counts.catalog_only,
        TitleLocationClass::Incompatible => counts.incompatible,
        TitleLocationClass::NeedsResolution => counts.needs_resolution,
    };
    LocationSelectionClassificationPayload {
        groups: TITLE_LOCATION_CLASSES
            .iter()
            .map(|class| LocationClassificationGroupPayload {
                class: (*class).into(),
                count: Long(count_for(*class)),
                complete: count_for(*class) == 0,
                titles: Vec::new(),
            })
            .collect(),
        titles_total: Long(counts.total()),
        blocks_start: counts.blocks_start(),
    }
}

fn from_root_content_entry(entry: &ClassifiedRootEntry) -> LocationRootContentEntryPayload {
    LocationRootContentEntryPayload {
        path: display_path(&entry.path),
        size_bytes: bytes(entry.size_bytes),
        class: entry.class.into(),
        canonical_sidecar: entry.canonical_sidecar,
    }
}

/// One content bucket, sampled the way plan sections are: the complete count
/// and byte total always, the entries only up to the shared sample limit.
fn from_root_content_bucket(
    class: RootContentClass,
    entries: &[ClassifiedRootEntry],
) -> LocationRootContentBucketPayload {
    let bytes_total = entries
        .iter()
        .fold(0_u64, |total, entry| total.saturating_add(entry.size_bytes));
    LocationRootContentBucketPayload {
        class: class.into(),
        total: Long(entries.len() as i64),
        bytes_total: bytes(bytes_total),
        complete: entries.len() <= PLAN_SECTION_SAMPLE_LIMIT,
        entries: entries
            .iter()
            .take(PLAN_SECTION_SAMPLE_LIMIT)
            .map(from_root_content_entry)
            .collect(),
    }
}

/// A path list the client renders, with the complete count beside it. Directory
/// lists under a large root are unbounded, so the payload states how many there
/// are rather than shipping all of them.
fn from_sampled_paths(paths: &[String]) -> LocationSampledPathsPayload {
    LocationSampledPathsPayload {
        total: Long(paths.len() as i64),
        complete: paths.len() <= PLAN_SECTION_SAMPLE_LIMIT,
        paths: paths
            .iter()
            .take(PLAN_SECTION_SAMPLE_LIMIT)
            .map(|path| display_path(path))
            .collect(),
    }
}

fn from_blocked_title(title: &BlockedTitle) -> LocationBlockedTitlePayload {
    LocationBlockedTitlePayload {
        title_id: ID::from(title.title_id.clone()),
        title_name: title.title_name.clone(),
        reason: title.reason.clone(),
        reason_code: title.reason_code.clone(),
    }
}

fn from_title_accounting(accounting: &TitleAccounting) -> LocationTitleAccountingPayload {
    LocationTitleAccountingPayload {
        assigned_total: Long(accounting.assigned_total),
        relocating: Long(accounting.relocating),
        catalog_only: Long(accounting.catalog_only),
        blocked: Long(accounting.blocked),
        accounts_for_every_title: accounting.accounts_for_every_title(),
        blocks_start: accounting.blocks_start(),
        blocked_titles: accounting
            .blocked_titles
            .iter()
            .map(from_blocked_title)
            .collect(),
    }
}

fn from_root_identity_retention(
    retention: &RootIdentityRetention,
) -> LocationRootIdentityRetentionPayload {
    LocationRootIdentityRetentionPayload {
        root_id: ID::from(retention.root_id.clone()),
        keeps_root_id: retention.keeps_root_id,
        was_library_default: retention.was_library_default,
        remains_library_default: retention.remains_library_default,
        retained_role: retention.retained_role.clone(),
        retained_title_assignments: Long(retention.retained_title_assignments),
    }
}

fn from_root_content_inventory(
    content: &RootContentInventory,
) -> LocationRootContentInventoryPayload {
    LocationRootContentInventoryPayload {
        managed: from_root_content_bucket(RootContentClass::Managed, &content.managed),
        companions: from_root_content_bucket(RootContentClass::Companion, &content.companions),
        unknown: from_root_content_bucket(RootContentClass::Unknown, &content.unknown),
        unknown_bytes: bytes(content.unknown_bytes()),
        blocks_source_removal: content.blocks_source_removal(),
        entry_count: Long(content.entry_count() as i64),
        prunable_directories: from_sampled_paths(&content.prunable_directories),
        retained_directories: from_sampled_paths(&content.retained_directories),
    }
}

fn from_root_retirement_contract(
    retirement: &RootRetirementContract,
) -> LocationRootRetirementContractPayload {
    LocationRootRetirementContractPayload {
        source_root_path: display_path(&retirement.source_root_path),
        destination_root_path: display_path(&retirement.destination_root_path),
        retire_configuration_after_recycling: retirement.retire_configuration_after_recycling,
        recycle_allowlist_paths: from_sampled_paths(&retirement.recycle_allowlist_paths),
        requires_verification_before_source_removal: retirement
            .requires_verification_before_source_removal,
        empty_directories_only: retirement.empty_directories_only,
        removable_directories: from_sampled_paths(&retirement.removable_directories),
        retained_directories: from_sampled_paths(&retirement.retained_directories),
        permits_source_removal: retirement.permits_source_removal(),
        blockers: retirement
            .blockers
            .iter()
            .map(|blocker| LocationRootRetirementBlockerPayload {
                code: blocker.code.clone(),
                detail: blocker.detail.clone(),
            })
            .collect(),
    }
}

/// The complete root-scoped preview, for either of FR-020's destinations.
///
/// One payload, two shapes: a path change fills the retention block and leaves
/// the fold-only blocks null; a fold fills FR-024's seven groups and FR-022's
/// default statement instead. The plan header already says which destination
/// was planned, so the variant is read off the plan rather than passed beside
/// it.
///
/// `PlannedRootScope.execution` is deliberately not projected. The start path
/// rebuilds the plan from current state rather than trusting a round trip
/// (FR-081), so handing the client the instruction set would be shipping
/// something it must never send back.
pub fn from_root_scope_preview(preview: &PlannedRootScope) -> LocationRootScopePreviewPayload {
    let folds = matches!(
        preview.plan.header.operation_type,
        LocationOperationType::RootConsolidation
    );
    let classification = &preview.classification;
    let transfer = &preview.default_transfer;
    LocationRootScopePreviewPayload {
        plan: from_location_plan(
            &preview.plan,
            from_classification_counts(&preview.plan.classification),
            preview.warnings.clone(),
        ),
        accounting: from_title_accounting(&preview.accounting),
        retention: (!folds).then(|| from_root_identity_retention(&preview.retention)),
        classification: folds.then_some(LocationConsolidationClassificationPayload {
            moving_into_unused_folders: Long(classification.moving_into_unused_folders),
            merging_with_destination_titles: Long(classification.merging_with_destination_titles),
            folder_name_collisions: Long(classification.folder_name_collisions),
            media_collisions: Long(classification.media_collisions),
            dedup_eligible_files: Long(classification.dedup_eligible_files),
            companion_collisions: Long(classification.companion_collisions),
            untracked_source_entries: Long(classification.untracked_source_entries),
            catalog_only: Long(classification.catalog_only),
            blocked: Long(classification.blocked),
        }),
        default_transfer: folds.then(|| LocationDefaultRootTransferPayload {
            source_was_default: transfer.source_was_default,
            destination_was_default: transfer.destination_was_default,
            // Both are methods on the application type, resolved here so the
            // client reads a fact rather than re-deriving the rule (FR-022).
            destination_becomes_default: transfer.destination_becomes_default(),
            transfers_the_default: transfer.transfers_the_default(),
        }),
        content: from_root_content_inventory(&preview.content),
        retirement: from_root_retirement_contract(&preview.retirement),
    }
}

fn from_location_operation_counters(
    counters: &LocationOperationCounters,
) -> LocationOperationCountersPayload {
    LocationOperationCountersPayload {
        titles_total: Long(counters.titles_total),
        titles_processed: Long(counters.titles_processed),
        titles_blocked: Long(counters.titles_blocked),
        files_total: Long(counters.files_total),
        files_processed: Long(counters.files_processed),
        bytes_total: Long(counters.bytes_total),
        bytes_processed: Long(counters.bytes_processed),
        merges: Long(counters.merges),
        dedups: Long(counters.dedups),
        renames: Long(counters.renames),
        no_ops: Long(counters.no_ops),
        unresolved: Long(counters.unresolved),
    }
}

fn from_title_checkpoint(checkpoint: &TitleCheckpoint) -> LocationTitleCheckpointPayload {
    let placement = &checkpoint.placement;
    LocationTitleCheckpointPayload {
        title_id: ID::from(checkpoint.title_id.clone()),
        sequence: Long(checkpoint.sequence),
        state: checkpoint.state.into(),
        classification: checkpoint.classification.map(Into::into),
        source_library_id: placement.source_library_id.clone().map(ID::from),
        source_root_id: placement.source_root_id.clone().map(ID::from),
        source_folder_path: placement.source_folder_path.as_deref().map(display_path),
        destination_library_id: placement.destination_library_id.clone().map(ID::from),
        destination_root_id: placement.destination_root_id.clone().map(ID::from),
        destination_folder_path: placement
            .destination_folder_path
            .as_deref()
            .map(display_path),
        merged_into_title_id: placement.merged_into_title_id.clone().map(ID::from),
        merged_into_title_name: placement.merged_into_title_name.clone(),
        files_total: Long(checkpoint.files_total),
        files_verified: Long(checkpoint.files_verified),
        bytes_total: Long(checkpoint.bytes_total),
        bytes_verified: Long(checkpoint.bytes_verified),
        detail: checkpoint.detail.as_deref().map(transfer_message),
        reason_code: checkpoint.reason_code.map(|code| code.as_str().to_string()),
        started_at: checkpoint.started_at,
        updated_at: checkpoint.updated_at,
        completed_at: checkpoint.completed_at,
    }
}

/// One operation row with the per-title checkpoints Activity expands.
pub fn from_location_operation(
    operation: &LocationOperation,
    checkpoints: &[TitleCheckpoint],
) -> LocationOperationPayload {
    LocationOperationPayload {
        id: ID::from(operation.id.clone()),
        operation_type: operation.operation_type.into(),
        mode: operation.mode.into(),
        state: operation.state.into(),
        initiated_by_user_id: operation.initiated_by_user_id.clone().map(ID::from),
        source_library_id: operation.source_library_id.clone().map(ID::from),
        destination_library_id: operation.destination_library_id.clone().map(ID::from),
        source_root_id: operation.source_root_id.clone().map(ID::from),
        destination_root_id: operation.destination_root_id.clone().map(ID::from),
        plan_fingerprint: operation.plan_fingerprint.clone(),
        verification_depth: from_verification_depth(operation.verification_depth),
        verification_fallback_count: Long(operation.verification_fallback_count),
        counters: from_location_operation_counters(&operation.counters),
        detail: operation.detail.as_deref().map(transfer_message),
        reason_code: operation.reason_code.map(|code| code.as_str().to_string()),
        job_run_id: operation.job_run_id.clone().map(ID::from),
        workflow_operation_id: operation.workflow_operation_id.clone().map(ID::from),
        cancel_requested: operation.cancel_requested,
        cancel_requested_at: operation.cancel_requested_at,
        confirmed_at: operation.confirmed_at,
        started_at: operation.started_at,
        created_at: operation.created_at,
        updated_at: operation.updated_at,
        completed_at: operation.completed_at,
        title_checkpoints: checkpoints.iter().map(from_title_checkpoint).collect(),
    }
}

fn from_renamed_asset(asset: &RenamedAsset) -> LocationOperationRenamedAssetPayload {
    LocationOperationRenamedAssetPayload {
        source_path: asset.source_path.as_deref().map(display_path),
        source_name: asset.source_name.clone(),
        destination_path: display_path(&asset.destination_path),
        destination_name: asset.destination_name.clone(),
        provenance_label: asset.provenance_label.clone(),
        media_file_id: asset.media_file_id.clone().map(ID::from),
        size_bytes: bytes(asset.size_bytes),
        done: asset.done,
    }
}

fn from_deduplicated_asset(asset: &DeduplicatedAsset) -> LocationOperationDeduplicatedAssetPayload {
    LocationOperationDeduplicatedAssetPayload {
        source_path: display_path(&asset.source_path),
        source_name: asset.source_name.clone(),
        surviving_path: asset.surviving_path.as_deref().map(display_path),
        surviving_name: asset.surviving_name.clone(),
        done: asset.done,
    }
}

fn from_title_asset_listing(title: &TitleAssetListing) -> LocationOperationTitleAssetsPayload {
    LocationOperationTitleAssetsPayload {
        title_id: ID::from(title.title_id.clone()),
        title_name: title.title_name.clone(),
        sequence: Long(title.sequence),
        settled: title.settled,
        checkpoint_state: title.checkpoint_state.map(Into::into),
        renames: title.renames.iter().map(from_renamed_asset).collect(),
        dedups: title.dedups.iter().map(from_deduplicated_asset).collect(),
    }
}

/// Which files an operation renames and deduplicates, per title (FR-091).
///
/// The done flags come through untouched: the application decides what settled,
/// and presenting a planned rename as a finished one is exactly the silence
/// FR-091 forbids.
pub fn from_location_operation_asset_listing(
    listing: &LocationOperationAssetListing,
) -> LocationOperationAssetListingPayload {
    LocationOperationAssetListingPayload {
        operation_id: ID::from(listing.operation_id.clone()),
        titles: listing
            .titles
            .iter()
            .map(from_title_asset_listing)
            .collect(),
        renames_total: Long(listing.renames_total),
        renames_done: Long(listing.renames_done),
        dedups_total: Long(listing.dedups_total),
        dedups_done: Long(listing.dedups_done),
    }
}

/// Acceptance of a started operation; the plan itself is not echoed back, only
/// the fingerprint the server rebuilt and accepted (FR-081).
pub fn from_started_location_operation(
    operation: &LocationOperation,
    checkpoints: &[TitleCheckpoint],
    fingerprint: &PlanFingerprint,
) -> StartLocationOperationPayload {
    StartLocationOperationPayload {
        operation: from_location_operation(operation, checkpoints),
        plan_fingerprint: fingerprint.0.clone(),
    }
}

pub fn from_canceled_location_operation(
    operation_id: &str,
    cancel_requested: bool,
) -> CancelLocationOperationPayload {
    CancelLocationOperationPayload {
        id: ID::from(operation_id.to_string()),
        cancel_requested,
    }
}

pub fn from_location_retry_selection(
    selection: &LocationRetrySelection,
) -> LocationRetrySelectionPayload {
    LocationRetrySelectionPayload {
        operation_id: ID::from(selection.operation_id.clone()),
        mode: selection.mode.into(),
        verification_depth: from_verification_depth(selection.verification_depth),
        destination_library_id: selection.destination_library_id.clone().map(ID::from),
        destination_root_id: selection.destination_root_id.clone().map(ID::from),
        titles: selection
            .titles
            .iter()
            .map(|title| LocationRetryTitlePayload {
                title_id: ID::from(title.title_id.clone()),
                title_name: title.title_name.clone(),
                source_library_id: ID::from(title.source_library_id.clone()),
                source_root_id: ID::from(title.source_root_id.clone()),
                source_folder_path: title.source_folder_path.clone(),
            })
            .collect(),
        catalog_blocked_title_ids: selection
            .catalog_blocked_title_ids
            .iter()
            .cloned()
            .map(ID::from)
            .collect(),
    }
}

pub fn from_abandoned_location_operation(
    operation_id: &str,
    abandoned: bool,
    detail: Option<String>,
) -> AbandonLocationOperationPayload {
    AbandonLocationOperationPayload {
        id: ID::from(operation_id.to_string()),
        abandoned,
        detail,
    }
}

pub fn from_resumed_location_operation(
    operation_id: &str,
    resumed: bool,
    detail: Option<String>,
) -> ResumeLocationOperationPayload {
    ResumeLocationOperationPayload {
        id: ID::from(operation_id.to_string()),
        resumed,
        detail,
    }
}

#[cfg(test)]
mod message_tests {
    use super::transfer_message;

    #[test]
    fn legacy_diagnostics_are_not_user_facing_transfer_copy() {
        for diagnostic in [
            "destination crc64_nvme is 0xe8b4b63689ee0365",
            "BLAKE3 did not match",
            "CRC read-back failed",
        ] {
            let message = transfer_message(diagnostic);
            assert!(!message.to_ascii_lowercase().contains("crc"));
            assert!(!message.to_ascii_lowercase().contains("blake3"));
            assert!(!message.contains("0x"));
            assert!(message.contains("source was preserved"));
        }
        let warning =
            "Incoming season.nfo was preserved as season (from Anime).nfo to keep both versions.";
        assert_eq!(transfer_message(warning), warning);
    }
}
