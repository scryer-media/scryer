//! The application-level root-move API: preview, confirm-and-start, cancel, and
//! restart resume (US2, FR-030–033, FR-076, FR-083).
//!
//! These are the use-case methods T034's GraphQL calls. Nothing here knows about
//! GraphQL; everything here knows about the catalog, the settings the operator
//! chose, and the filesystem the plan describes.
//!
//! # The shape of a root move
//!
//! ```text
//! preview_root_move  ─▶ classify every selected title (FR-015)
//!                       calculate destination folders (FR-013)
//!                       walk sources, probe volumes, detect hardlinks
//!                       ─▶ LocationPlan (fingerprinted) + RootMoveExecutionPlan
//!
//! start_root_move    ─▶ re-preview, compare fingerprints (FR-081)
//!                       persist the operation row + the execution plan JSON
//!                       spawn the runner  ─▶ LocationOperationRunner
//!
//! cancel_location_operation ─▶ persists the request; stops file admission and
//!                              drains in-flight work to safe boundaries
//!
//! resume_interrupted_location_operations ─▶ boot hook: every non-terminal
//!                              operation picks up from its checkpoints (FR-033)
//! ```
//!
//! # What a resume refuses, and what it declines
//!
//! Resuming twice is the dangerous mistake: the persisted ownership claim is
//! idempotent for the same operation — which is what lets a resume re-claim
//! what it already holds — so nothing in the store would stop a second runner
//! from walking the same checkpoints. An in-process runner registry is what
//! refuses that, as an error.
//!
//! Everything else a resume cannot do it *declines*, with a reason, leaving the
//! operation exactly as interrupted as it found it: already finished, no stored
//! plan, or a root whose volume is not mounted. That last one is the boot case
//! that matters — spawning into an unmounted share would fail every copy and
//! drive the operation terminally `Failed`, turning a boot-order accident into
//! a permanent one.
//!
//! # Why the preview is rebuilt on start
//!
//! The confirmation the client sends back is a fingerprint, not a plan. Trusting
//! a client-supplied plan would let a caller confirm one thing and execute
//! another, so start rebuilds the preview from current state and only proceeds
//! when the fingerprint still matches (FR-081, C2). That also means the
//! execution plan persisted with the operation is always one Scryer derived
//! itself.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_domain::{
    DomainEventPayload, JobRunCompletedEventData, JobRunFailedEventData, LibraryPermission,
    MediaFacet, Title, User,
};

use crate::disk::{Disk, EntryKind};
use crate::domain_events::{DomainEventActor, new_job_run_domain_event};

use crate::location::classify::{
    DestinationLibraryFacts, DestinationRequest, SelectionClassification, TitleClassificationFacts,
    TitleLocationClass, classify_selection, reason_codes,
};
use crate::location::collisions::{CollisionNaming, ContentFacts, DestinationItem, PathCaseRule};
use crate::location::execution::{
    ImportFilePermissionsApplier, MergedSourceRetirement, MergedSourceRetirer, RootMoveAdmission,
    RootMoveCatalog, RootMoveFileMover, RootMoveReconciler, TitlePlacementSnapshot,
};
use crate::location::executor::{LocationOperationRunner, OperationRunOutcome};
use crate::location::hardlinks::{HardlinkFact, detect_hardlinks};
use crate::location::identity::{
    DestinationIdentityOutcome, DestinationTitleCandidate, IdentityRedirects, SourceTitleIdentity,
    detect_destination_titles,
};
use crate::location::media_server_refresh::{
    LocationMediaServerRefresh, MediaServerRefreshRequest, notify_media_servers_for_operation,
};
use crate::location::merge::engine::{MergePlan, plan_merge};
use crate::location::model::{
    LocationExecutionMode, LocationOperation, LocationOperationCounters, LocationOperationState,
    LocationOperationType, LocationReasonCode, VerificationDepth,
};
use crate::location::ownership_guard::OwnedEntity;
use crate::location::preview::{
    FreeSpaceEstimate, FreeSpaceRequest, LocationPlan, PlanConfirmationError,
    PlanConfirmationRequest, SystemVolumeProbe, estimate_free_space_off_runtime,
};
use crate::location::root_move::{
    PlannedRootMove, RootMoveExecutionPlan, RootMovePlanRequest, RootMoveTitleDraft, SourceFile,
    build_root_move_plan,
};
use crate::location::transfer_effects::{TitleAssociationFacts, converts_facet};
use crate::location::verify::same_filesystem;
use crate::ports::LocationOperationProgress;
use crate::services::AppUseCase;
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::{AppError, AppResult};
use futures_util::{StreamExt, stream};

/// Default depth for location plans before a workflow resolves the setting.
pub const LOCATION_OPERATION_VERIFICATION_DEPTH: VerificationDepth = VerificationDepth::Quick;

/// How many titles a root-move preview gathers folder facts for at once.
///
/// The work is stat and read-dir round trips, so the bound is about not
/// hammering one mount with a selection's worth of walkers, not about CPU.
/// Small enough that a single slow mount cannot pin the whole blocking pool.
pub const LOCATION_PREVIEW_TITLE_CONCURRENCY: usize = 8;

/// Ids per batched read while planning a location operation: under SQLite's
/// historical 999-variable ceiling, so a selection of any size is read in
/// bounded queries.
pub const LOCATION_PLAN_READ_CHUNK: usize = 500;

/// What the per-title draft builder borrows from the selection-wide facts
/// `plan_root_move` gathered once, before fanning the titles out.
#[derive(Clone, Copy)]
struct RootMoveDraftContext<'a> {
    classification: &'a SelectionClassification,
    libraries: &'a BTreeMap<String, scryer_domain::Library>,
    destination_library: &'a scryer_domain::Library,
    merge_plans: &'a BTreeMap<String, MergePlan>,
    merge_destination_titles: &'a BTreeMap<String, Title>,
    folder_template: &'a str,
    media_files_by_title: &'a BTreeMap<String, Vec<crate::TitleMediaFile>>,
    /// Every configured root of every library, for the source-folder check.
    all_root_paths: &'a [String],
    mode: LocationExecutionMode,
}

/// Why a title's recorded folder cannot be the source of a move, if it cannot.
///
/// Planning walks the source folder and treats everything inside it as the
/// title's. A recorded folder that is a library root, contains one, or lies
/// outside every root of the title's library would hand the move every title
/// beneath it, so the title is held back for the operator instead. This only
/// ever removes a title from what a move selects.
pub(super) fn source_folder_refusal(
    title: &Title,
    library: Option<&scryer_domain::Library>,
    all_root_paths: &[String],
) -> Option<String> {
    let folder = title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())?;
    let library_roots = library.map_or_default(|library| {
        library
            .roots
            .iter()
            .map(|root| root.path.clone())
            .collect::<Vec<_>>()
    });
    // A library with no roots of its own falls back to the facet defaults
    // elsewhere; here the folder only has to be inside some configured root.
    let library_roots = if library_roots.is_empty() {
        all_root_paths
    } else {
        library_roots.as_slice()
    };
    let violation = crate::title_folder_rules::title_folder_root_violation(
        folder,
        library_roots,
        all_root_paths,
    )?;
    let display = crate::stored_paths::stored_path_to_display_string(folder);
    let detail = match violation {
        crate::title_folder_rules::TitleFolderRootViolation::EqualsRoot => {
            "is a library root".to_string()
        }
        crate::title_folder_rules::TitleFolderRootViolation::ContainsRoot => {
            "contains a library root".to_string()
        }
        crate::title_folder_rules::TitleFolderRootViolation::OutsideLibraryRoots => {
            "is outside every root of its library".to_string()
        }
    };
    Some(format!(
        "the recorded folder for \"{}\" ({display}) {detail}, so moving it would take other \
         titles' files with it; correct the title's folder before moving it",
        title.name
    ))
}

/// One title's draft plus the selection-wide state it contributes, applied in
/// selection order once the bounded gather hands it back.
struct RootMoveTitleOutcome {
    draft: RootMoveTitleDraft,
    /// The reason code the draft was downgraded to needs-resolution under, so
    /// the selection's classification (its groups and its counts) follows the
    /// drafts. The reason itself is the draft's `blocked_reason`.
    downgraded: Option<reason_codes::TitleLocationReason>,
    /// Bytes this title writes at the destination (zero for a same-volume
    /// rename and for titles that move nothing).
    moved_bytes: u64,
    /// A source and destination path on the volumes the free-space estimate
    /// probes, from a title that actually moves files.
    anchor_source: Option<PathBuf>,
    anchor_destination: Option<PathBuf>,
    /// The source root whose recycle-bin configuration the estimate costs.
    recycle_source_root: Option<String>,
}

impl RootMoveTitleOutcome {
    fn settled(
        draft: RootMoveTitleDraft,
        downgraded: Option<reason_codes::TitleLocationReason>,
    ) -> Self {
        Self {
            draft,
            downgraded,
            moved_bytes: 0,
            anchor_source: None,
            anchor_destination: None,
            recycle_source_root: None,
        }
    }
}

/// What the caller asks to preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootMovePreviewRequest {
    /// The selection, in the order the client submitted it.
    pub title_ids: Vec<String>,
    pub destination: DestinationRequest,
}

/// Everything a preview returns: the fingerprinted plan the user confirms, the
/// grouped classification (FR-015), and the instruction set start would run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootMovePreview {
    pub plan: LocationPlan,
    pub classification: SelectionClassification,
    pub warnings: Vec<String>,
    /// Kept out of the client payload; start rebuilds it rather than trusting a
    /// round-trip.
    pub execution: RootMoveExecutionPlan,
}

/// The confirmation a client sends back with the fingerprint it previewed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartRootMoveRequest {
    pub title_ids: Vec<String>,
    pub destination: DestinationRequest,
    pub confirmation: PlanConfirmationRequest,
}

/// A started operation. Asynchronous by contract: the caller gets an identifier
/// and watches Activity (FR-030).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationOperationAccepted {
    pub operation: LocationOperation,
    pub plan: LocationPlan,
}

/// What one title's draft needs from the filesystem and the catalog.
///
/// The default is what a title the planner will not walk contributes: nothing
/// on either side.
#[derive(Default)]
pub(super) struct TitleMoveFacts {
    pub files: Vec<SourceFile>,
    /// Directories beneath the source folder, deepest first, that cleanup may
    /// remove once they are empty (FR-028).
    pub source_directories: Vec<PathBuf>,
    pub hardlinks: Vec<HardlinkFact>,
    pub destination_entries: Vec<DestinationItem>,
}

/// A confirmed plan, on its way to becoming a persisted operation.
pub(super) struct LocationOperationAdmission<'a> {
    pub actor: &'a User,
    pub plan: LocationPlan,
    pub execution: RootMoveExecutionPlan,
    /// The population Activity reports against: a selection's startable titles
    /// (FR-091), or a root-scoped operation's every-title ledger (FR-023).
    pub titles_total: i64,
    /// What Activity says if the operation row could not be written.
    pub failure_message: &'static str,
}

impl AppUseCase {
    /// Build the shared preview for a root move (FR-012, FR-080–082).
    pub async fn preview_root_move(
        &self,
        actor: &User,
        request: RootMovePreviewRequest,
    ) -> AppResult<RootMovePreview> {
        self.preview_location_change(actor, request, LocationExecutionMode::MoveWithScryer)
            .await
    }

    pub async fn preview_manual_move(
        &self,
        actor: &User,
        request: RootMovePreviewRequest,
    ) -> AppResult<RootMovePreview> {
        self.preview_location_change(actor, request, LocationExecutionMode::UserMovedFiles)
            .await
    }

    pub async fn start_manual_move(
        &self,
        actor: &User,
        request: StartRootMoveRequest,
    ) -> AppResult<LocationOperationAccepted> {
        self.start_location_change(actor, request, LocationExecutionMode::UserMovedFiles, None)
            .await
    }

    async fn preview_location_change(
        &self,
        actor: &User,
        request: RootMovePreviewRequest,
        mode: LocationExecutionMode,
    ) -> AppResult<RootMovePreview> {
        let planned = self.plan_root_move(actor, &request, mode, None).await?;
        Ok(RootMovePreview {
            plan: planned.planned.plan,
            classification: planned.classification,
            warnings: planned.planned.warnings,
            execution: planned.planned.execution,
        })
    }

    /// Confirm a previewed root move and start it (FR-030, FR-081).
    ///
    /// A blocked or unresolved title in the selection stops the start (FR-016);
    /// a fingerprint that no longer matches stops it too, and the caller must
    /// re-preview.
    pub async fn start_root_move(
        &self,
        actor: &User,
        request: StartRootMoveRequest,
    ) -> AppResult<LocationOperationAccepted> {
        self.start_location_change(actor, request, LocationExecutionMode::MoveWithScryer, None)
            .await
    }

    /// [`Self::start_root_move`] with the id the operation is created with,
    /// chosen by a caller that records it before the operation exists.
    pub(crate) async fn start_root_move_as(
        &self,
        actor: &User,
        request: StartRootMoveRequest,
        operation_id: Option<String>,
    ) -> AppResult<LocationOperationAccepted> {
        self.start_location_change(
            actor,
            request,
            LocationExecutionMode::MoveWithScryer,
            operation_id,
        )
        .await
    }

    async fn start_location_change(
        &self,
        actor: &User,
        request: StartRootMoveRequest,
        mode: LocationExecutionMode,
        operation_id: Option<String>,
    ) -> AppResult<LocationOperationAccepted> {
        let preview_request = RootMovePreviewRequest {
            title_ids: request.title_ids.clone(),
            destination: request.destination.clone(),
        };
        let planned = self
            .plan_root_move(
                actor,
                &preview_request,
                mode,
                Some(&request.confirmation.fingerprint),
            )
            .await?;
        let plan = planned.planned.plan;

        plan.confirm(&request.confirmation)
            .map_err(confirmation_error)?;

        if planned.planned.execution.titles.is_empty() {
            return Err(AppError::validation_refused(
                crate::LocationReason::SelectionNothingMove,
                "this selection has nothing to move".to_string(),
            ));
        }

        let titles_total = planned.planned.execution.titles.len() as i64;
        self.admit_location_operation_dispatch(
            LocationOperationAdmission {
                actor,
                plan,
                execution: planned.planned.execution,
                titles_total,
                failure_message: "The location operation could not be started.",
            },
            operation_id,
            true,
        )
        .await
    }

    /// Open the Activity run, write the operation row, and spawn the runner —
    /// for every location operation there is.
    ///
    /// Activity's job run is opened before the row it belongs to, so the
    /// accepted payload can name it and the client can follow the operation from
    /// the jobs list the moment the mutation returns (FR-091). The confirmation
    /// has already been checked: by the time an admission is built, the plan the
    /// user confirmed is the plan being persisted.
    pub(super) async fn admit_location_operation(
        &self,
        admission: LocationOperationAdmission<'_>,
    ) -> AppResult<LocationOperationAccepted> {
        self.admit_location_operation_dispatch(admission, None, true)
            .await
    }

    pub(super) async fn admit_location_operation_dispatch(
        &self,
        admission: LocationOperationAdmission<'_>,
        operation_id: Option<String>,
        dispatch: bool,
    ) -> AppResult<LocationOperationAccepted> {
        let LocationOperationAdmission {
            actor,
            plan,
            execution,
            titles_total,
            failure_message,
        } = admission;

        let operation_id = operation_id.unwrap_or_else(|| scryer_domain::Id::new().0);
        let job_run = self
            .open_location_operation_job_run(
                &operation_id,
                titles_total,
                LocationJobRunActor::Confirmed(actor),
                true,
            )
            .await?;

        let now = chrono::Utc::now();
        let operation = LocationOperation {
            id: operation_id,
            // The planner decides this: a selection that changes library is a
            // cross-library transfer in Activity, and a root-scoped operation is
            // a root change or a consolidation, even though every type walks the
            // same runner (FR-091).
            operation_type: plan.header.operation_type,
            mode: plan.header.mode,
            state: LocationOperationState::Queued,
            // The synthetic system actor (a lifecycle rule's move) has no
            // `users` row for this column to reference.
            initiated_by_user_id: (!actor.is_system_execution_actor()).then(|| actor.id.clone()),
            source_library_id: plan.header.source_library_id.clone(),
            destination_library_id: plan.header.destination_library_id.clone(),
            source_root_id: plan.header.source_root_id.clone(),
            destination_root_id: plan.header.destination_root_id.clone(),
            plan_fingerprint: plan.fingerprint.0.clone(),
            verification_depth: plan.verification.depth,
            verification_fallback_count: 0,
            counters: LocationOperationCounters {
                titles_total,
                files_total: execution
                    .titles
                    .iter()
                    .map(|title| title.files.len() as i64)
                    .sum(),
                bytes_total: execution.moved_bytes() as i64,
                // The two counters the instruction set cannot carry: titles the
                // preview called no-ops or could not resolve produce no work,
                // but Activity still reports them (FR-091). The runner
                // recomputes the row from the same plan on its first progress
                // write, so these never drift from what it will report.
                no_ops: execution.no_op_titles,
                unresolved: execution.unresolved_titles,
                ..LocationOperationCounters::default()
            },
            detail: None,
            reason_code: None,
            // Activity reads the operation through this run (FR-091). The
            // column stays nullable because an operation created before T036 —
            // or one driven by an administrative path with no run — is still a
            // valid row.
            job_run_id: Some(job_run.id.clone()),
            // Location operations are their own subsystem with their own
            // persisted row and checkpoints; nothing reads them through the
            // workflow-operation ledger, so this stays unset.
            workflow_operation_id: None,
            cancel_requested: false,
            cancel_requested_at: None,
            confirmed_at: Some(now),
            started_at: None,
            created_at: now,
            updated_at: now,
            completed_at: None,
        };

        let persisted = async {
            // A root-scoped operation's tail rides inside this JSON (see
            // `RootScopeTail`): resume needs the recycle allowlist and the
            // retirement contract, and neither can be re-derived once the
            // configuration has changed.
            let plan_json = scryer_codec::json::to_string(&execution)
                .map_err(|error| AppError::Repository(error.to_string()))?;
            self.services
                .library
                .location_operations
                .create_location_operation(&operation, Some(&plan_json))
                .await?;
            self.seed_transfer_titles(&operation.id, &execution, &plan.header.selection)
                .await?;
            self.services
                .library
                .location_operations
                .mark_transfer_titles_initialized(&operation.id)
                .await
        }
        .await;
        if let Err(error) = persisted {
            // A partially accepted request must not occupy FIFO indefinitely.
            let _ = self
                .services
                .library
                .location_operations
                .request_location_operation_cancel(&operation.id)
                .await;
            // The run was opened first so the payload could name it; an
            // operation that never reached the database must not leave a
            // running row in Activity forever.
            self.close_location_operation_job_run(
                &job_run,
                crate::JobRunStatus::Failed,
                failure_message.to_string(),
                Some(error.to_string()),
                None,
            )
            .await;
            return Err(error);
        }
        // A cancel of the run that came before the operation row existed
        // found nothing to cancel; carry it to the operation now.
        if self
            .runtime
            .jobs
            .job_run_tracker
            .control_entry(&job_run.id)
            .await
            .is_some_and(|entry| entry.is_cancel_requested())
        {
            self.cancel_location_operation_unchecked(&operation.id)
                .await?;
        }

        self.runtime.library.location_runners.transfers.changed();
        if dispatch {
            self.spawn_location_operation(operation.id.clone(), execution);
        }

        Ok(LocationOperationAccepted { operation, plan })
    }

    /// Cancel queued work immediately; executing work drains admitted files
    /// to safe boundaries while completed titles stay consistent.
    pub async fn cancel_location_operation(
        &self,
        actor: &User,
        operation_id: &str,
    ) -> AppResult<bool> {
        let operation = self
            .location_operation(operation_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LocationReason::OperationNotFound,
                    format!("location operation {operation_id}"),
                )
            })?;
        self.require_location_operation_permission(actor, &operation)
            .await?;
        if let Some(job_run_id) = operation.job_run_id.as_deref() {
            self.mark_job_run_cancel_requested(job_run_id).await;
        }
        self.cancel_location_operation_unchecked(operation_id).await
    }

    /// Cancel for a caller that already checked permission: the `cancelJobRun`
    /// hook of an operation's run, and [`Self::cancel_location_operation`].
    pub(super) async fn cancel_location_operation_unchecked(
        &self,
        operation_id: &str,
    ) -> AppResult<bool> {
        let requested = self
            .services
            .library
            .location_operations
            .request_location_operation_cancel(operation_id)
            .await?;
        // A queued task may wait hours for the execution slot. Close its
        // Activity run as soon as the store confirms it never started.
        if requested
            && let Some(canceled) = self.location_operation(operation_id).await?
            && canceled.state == LocationOperationState::Canceled
            && canceled.started_at.is_none()
            && let Some(job_run_id) = canceled.job_run_id.as_deref()
            && let Some(run) = self.location_operation_job_run(job_run_id).await
        {
            self.close_location_operation_job_run(
                &run,
                crate::JobRunStatus::Warning,
                "The queued location operation was canceled.".into(),
                None,
                Some(&canceled.counters),
            )
            .await;
        }
        self.runtime.library.location_runners.transfers.changed();
        Ok(requested)
    }

    /// Give up on an operation nobody is running (recovery plan, P1 Abandon).
    ///
    /// The case this exists for: a runner that died mid-move on a root whose
    /// volume never came back. The row sits non-terminal for as long as the
    /// root is missing, and while it does it owns its titles and roots, so
    /// every scan, import, rename, and later move over them is refused. A
    /// restart does not help — the boot resume declines an unavailable root,
    /// on purpose — so the user needs a way out that does not wait for
    /// storage that may be gone for good.
    ///
    /// Abandon writes `Failed` with the `abandoned` reason and a detail that
    /// says who did it, in what state, and what the operation last reported;
    /// closes the Activity run; and releases the ownership claims. Nothing on
    /// disk is touched, so the settled titles stay where the operation put
    /// them and Retry re-enters the rest once the storage is back — an
    /// abandoned operation is terminal, and terminal is what Retry accepts.
    ///
    /// A live runner is refused as an error, the way a second resume is: it
    /// owns those checkpoints, and pulling the row out from under it would
    /// leave a running process writing to a row Activity says is over. Cancel
    /// is the tool for a run that is still alive. A finished or already
    /// stopped operation is declined with a reason rather than rewritten.
    pub async fn abandon_location_operation(
        &self,
        actor: &User,
        operation_id: &str,
    ) -> AppResult<LocationAbandonDecision> {
        let operation = self
            .location_operation(operation_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LocationReason::OperationNotFound,
                    format!("location operation {operation_id}"),
                )
            })?;
        self.require_location_operation_permission(actor, &operation)
            .await?;
        if operation.state.is_terminal() {
            return Ok(LocationAbandonDecision::NotAbandoned(format!(
                "this operation has already stopped ({}), so there is nothing to abandon",
                operation.state.as_str()
            )));
        }
        // The reservation a runner takes, held across every write below: a
        // Resume racing this Abandon cannot start a runner on a row that is
        // being closed, and a runner that already holds it is refused the
        // way a second resume is.
        let Some(_reservation) = self.runtime.library.location_runners.begin(operation_id) else {
            return Err(AppError::validation_refused(
                crate::LocationReason::OperationStillRunning,
                format!(
                    "location operation {operation_id} is still running; cancel it instead of abandoning it"
                ),
            ));
        };

        let now = chrono::Utc::now();
        let mut detail = format!(
            "Abandoned by {} while {}.",
            actor.username,
            operation.state.as_str()
        );
        if let Some(last) = operation.detail.as_deref().filter(|last| !last.is_empty()) {
            detail.push_str(" Last reported: ");
            detail.push_str(last);
        }
        detail.push_str(
            " Abandoning changed nothing on disk: finished titles stay where they are, unfinished ones are left as the run left them, and Retry moves the rest once the storage is back.",
        );
        self.services
            .library
            .location_operations
            .update_location_operation_progress(&LocationOperationProgress {
                operation_id: operation.id.clone(),
                state: LocationOperationState::Failed,
                counters: operation.counters,
                verification_fallback_count: operation.verification_fallback_count,
                detail: Some(detail.clone()),
                clear_detail: false,
                reason_code: Some(LocationReasonCode::Abandoned),
                started_at: operation.started_at,
                completed_at: Some(now),
            })
            .await?;

        if let Some(job_run_id) = operation.job_run_id.as_deref() {
            let outcome = Ok(OperationRunOutcome {
                operation_id: operation.id.clone(),
                state: LocationOperationState::Failed,
                stop_reason: Some(crate::location::executor::StopReason::Error),
                reason_code: Some(LocationReasonCode::Abandoned),
                counters: operation.counters,
                cursor: crate::location::executor::ResumeCursor {
                    operation_id: operation.id.clone(),
                    last_settled_sequence: 0,
                },
                warnings: Vec::new(),
                detail: Some(detail),
            });
            self.close_location_operation_job_run_for(job_run_id, &outcome)
                .await;
        }
        // The claims are the whole point: an abandoned operation must not keep
        // refusing work over titles it will never touch again. The store is
        // the source of truth and the in-process cache mirrors it, in that
        // order, exactly as the runner's own release does.
        self.services
            .library
            .location_operations
            .release_location_operation_ownership(operation_id)
            .await?;
        self.runtime
            .library
            .location_ownership
            .release_operation(operation_id);
        self.runtime.library.location_runners.transfers.changed();
        Ok(LocationAbandonDecision::Abandoned)
    }

    /// Read one operation row.
    pub async fn location_operation(
        &self,
        operation_id: &str,
    ) -> AppResult<Option<LocationOperation>> {
        self.services
            .library
            .location_operations
            .get_location_operation(operation_id)
            .await
    }

    /// What a fresh plan for this operation's unfinished work would select
    /// (recovery plan, P1 "Plan again").
    ///
    /// Retry re-enters the *same* plan, which is the right answer for every
    /// failure the plan itself survived. It is the wrong answer when the plan
    /// went stale — a title changed under it, a merge target moved — because
    /// the runner checks the fingerprint again and stops in the same place.
    /// "Plan again" is the other way out: the ordinary start dialog, prefilled
    /// with this operation's destination and the titles it did not finish, so
    /// a new preview reclassifies them (finished titles come out as no-ops and
    /// verified files dedup) and the user confirms a new operation.
    ///
    /// The selection is read from the persisted plan joined with the
    /// checkpoints. A title is unfinished when it has no checkpoint (the run
    /// never reached it), a `pending` one, a `failed` one, or one left mid-step
    /// by a runner that died. Settled titles — completed, skipped, and blocked —
    /// are left out; a blocked title was refused by the planner for a reason
    /// the user has to clear first. A title whose failure was a catalog write
    /// is reported separately and *not* selected: its files are already on the
    /// destination while its catalog row still points at the source, and a
    /// fresh plan refuses that shape ("same path"); only Retry converges it.
    ///
    /// `None` for an unknown operation and for the root-scoped types (a root
    /// change or consolidation is re-planned from the root, not from titles).
    pub async fn location_operation_retry_selection(
        &self,
        operation_id: &str,
    ) -> AppResult<Option<LocationRetrySelection>> {
        let Some(operation) = self.location_operation(operation_id).await? else {
            return Ok(None);
        };
        if !matches!(
            operation.operation_type,
            LocationOperationType::RootMove | LocationOperationType::CrossLibraryTransfer
        ) {
            return Ok(None);
        }
        let store = &self.services.library.location_operations;
        let Some(plan_json) = store.get_location_operation_plan_json(operation_id).await? else {
            return Ok(None);
        };
        let plan: RootMoveExecutionPlan = match scryer_codec::json::from_str(&plan_json) {
            Ok(plan) => plan,
            Err(error) => {
                tracing::warn!(
                    operation_id = %operation_id,
                    error = %error,
                    "a location operation's stored plan could not be read, so nothing can be planned again from it"
                );
                return Ok(None);
            }
        };
        let checkpoints: BTreeMap<String, crate::location::model::TitleCheckpoint> = store
            .list_location_title_checkpoints(operation_id)
            .await?
            .into_iter()
            .map(|checkpoint| (checkpoint.title_id.clone(), checkpoint))
            .collect();

        let mut titles = Vec::new();
        let mut catalog_blocked_title_ids = Vec::new();
        for title in &plan.titles {
            let checkpoint = checkpoints.get(&title.title_id);
            if checkpoint.is_some_and(|checkpoint| checkpoint.state.is_settled()) {
                continue;
            }
            // A title the run left mid-reconcile or mid-cleanup is in the
            // same half-flipped shape as one whose catalog write failed, only
            // without a code to say so: the process died. Retry alone
            // converges it.
            if checkpoint.is_some_and(|checkpoint| {
                checkpoint.reason_code == Some(LocationReasonCode::CatalogWriteFailed)
                    || matches!(
                        checkpoint.state,
                        crate::location::model::TitleCheckpointState::Reconciling
                            | crate::location::model::TitleCheckpointState::CleaningUp
                    )
            }) {
                catalog_blocked_title_ids.push(title.title_id.clone());
                continue;
            }
            titles.push(LocationRetryTitle {
                title_id: title.title_id.clone(),
                title_name: title.title_name.clone(),
                source_library_id: title.source_library_id.clone(),
                source_root_id: title.source_root_id.clone(),
                source_folder_path: title.source_folder_path.clone(),
            });
        }
        // The row's destination is authoritative when it has one; a transfer
        // whose titles fan out records none, and then the first unfinished
        // title's own destination is as good a prefill as any.
        let first = plan
            .titles
            .iter()
            .find(|title| titles.iter().any(|kept| kept.title_id == title.title_id));
        Ok(Some(LocationRetrySelection {
            operation_id: operation.id.clone(),
            mode: operation.mode,
            verification_depth: operation.verification_depth,
            destination_library_id: operation
                .destination_library_id
                .clone()
                .or_else(|| first.map(|title| title.destination_library_id.clone())),
            destination_root_id: operation
                .destination_root_id
                .clone()
                .or_else(|| first.map(|title| title.destination_root_id.clone())),
            titles,
            catalog_blocked_title_ids,
        }))
    }

    /// Per-title checkpoints in plan order, for the operation's Activity view
    /// (FR-091).
    pub async fn location_operation_checkpoints(
        &self,
        operation_id: &str,
    ) -> AppResult<Vec<crate::location::model::TitleCheckpoint>> {
        self.services
            .library
            .location_operations
            .list_location_title_checkpoints(operation_id)
            .await
    }

    /// Resume one persisted operation from its last verified checkpoint
    /// (FR-033), or retry a failed or canceled one from the same place.
    ///
    /// The two are one path: the runner always reads the persisted checkpoints
    /// and skips what settled, so a retry of a `failed` operation repeats only
    /// the titles that did not finish. The difference is bookkeeping — a
    /// terminal row is reopened (back to `queued`, its explanation cleared,
    /// failed titles back to `pending`) so the runner does not refuse it as
    /// already over. Both routes re-claim ownership in `Preparing`, so a title
    /// somebody else has claimed since the failure stops the retry there.
    ///
    /// Reports [`LocationResumeDecision::NotResumable`] — never an error, and
    /// never a silent nothing — when the operation is unknown, finished (with
    /// or without warnings), stored without a plan this build can read, or
    /// sitting on a volume that is not mounted right now.
    /// The one case that *is* an error is a second resume of an operation whose
    /// runner is still alive: that is a caller mistake with a real consequence
    /// (two runners over one set of checkpoints), so it is refused rather than
    /// quietly reported as "nothing to do".
    ///
    /// A resumable operation gets a *fresh* Activity job run before the plan is
    /// handed back, and the operation row is repointed at it. Job runs are
    /// per-execution everywhere else in Scryer — the boot reconciler fails every
    /// non-terminal run it finds, so the run an interrupted operation started
    /// under is already `failed` by the time a resume happens, and reopening it
    /// would rewrite a settled Activity row. One run per attempt also keeps the
    /// jobs list honest about how many times a move was picked back up. It is
    /// opened last, after every refusal, so a refused resume leaves no run
    /// behind.
    pub async fn resume_location_operation(
        &self,
        operation_id: &str,
    ) -> AppResult<LocationResumeDecision> {
        let Some(operation) = self.location_operation(operation_id).await? else {
            return Ok(LocationResumeDecision::not_resumable(
                "this operation no longer exists",
            ));
        };
        // Finished is over: every title settled and ownership was released.
        // Failed and canceled are terminal too, but they are the states a
        // retry exists for, so they pass and are reopened below.
        if matches!(
            operation.state,
            LocationOperationState::Completed | LocationOperationState::CompletedWithWarnings
        ) {
            return Ok(LocationResumeDecision::not_resumable(
                "this operation has already finished, so there is nothing to retry",
            ));
        }
        if operation.operation_type == LocationOperationType::TitleFolderRecovery {
            return self
                .resume_title_folder_recovery(&operation)
                .await
                .map(|plan| LocationResumeDecision::Recovery(Box::new(plan)));
        }
        // A cross-library transfer is a root move that also flips catalog
        // ownership (FR-056): both are planned by the same planner, persisted
        // as the same `RootMoveExecutionPlan`, and walked by the same runner, so
        // they resume here. Every *other* type resumes through its own phase and
        // must not be run under these rules.
        //
        // A root change joins them (US4): its instruction set *is* a
        // `RootMoveExecutionPlan` whose two sides carry the same root id, and
        // its root-scoped tail rides on the same JSON and re-runs idempotently
        // (FR-087).
        if !crate::location::root_scope_execution::resumes_through_root_move_runner(
            operation.operation_type,
        ) {
            return Ok(LocationResumeDecision::not_resumable(format!(
                "a {} operation does not resume through the root-move runner",
                operation.operation_type.as_str()
            )));
        }
        // A runner that is still alive owns these checkpoints. Re-claiming
        // ownership is idempotent for the same operation, so nothing further
        // down would stop a second runner from walking the same plan.
        if self.runtime.library.location_runners.is_live(operation_id) {
            return Err(AppError::validation_refused(
                crate::LocationReason::OperationStillRunning,
                format!(
                    "location operation {operation_id} is still running; wait for it to stop before resuming it"
                ),
            ));
        }

        let Some(plan_json) = self
            .services
            .library
            .location_operations
            .get_location_operation_plan_json(operation_id)
            .await?
        else {
            return Ok(LocationResumeDecision::not_resumable(
                "this operation was stored without its plan, so there is nothing to pick back up",
            ));
        };
        // A stored plan this build cannot read is the same situation for the
        // user as one that was never stored at all: there is nothing to carry
        // on from. Raising a repository error at somebody who pressed "resume"
        // would say "something broke" about a row that is merely unreadable
        // *here* — and the boot hook, which logs errors and moves on, would
        // report it as a failure to read rather than as a move left for the
        // user. The row stays interrupted either way, so a build that can read
        // the plan still resumes it.
        let plan: RootMoveExecutionPlan = match scryer_codec::json::from_str(&plan_json) {
            Ok(plan) => plan,
            Err(error) => {
                tracing::warn!(
                    operation_id = %operation_id,
                    error = %error,
                    "an interrupted location operation's stored plan could not be read; it stays interrupted"
                );
                return Ok(LocationResumeDecision::not_resumable(
                    "this operation's stored plan cannot be read, so there is nothing to pick back up",
                ));
            }
        };

        // FR-033 is about picking work back up, not about deciding it is over.
        // A root whose volume has not mounted yet — the ordinary shape of a
        // boot — would fail every copy and drive the operation to a terminal
        // Failed, turning a boot-order accident into a permanent one.
        if let Some(unavailable) = unavailable_plan_root(&plan, operation.mode).await {
            let reason = if operation.state.is_terminal() {
                format!(
                    "{unavailable} is not available right now, so this operation cannot be retried until it is back"
                )
            } else {
                format!(
                    "{unavailable} is not available right now, so this operation stays interrupted and can be resumed once it is back"
                )
            };
            self.record_resume_refusal(&operation, &reason, LocationReasonCode::RootUnavailable)
                .await;
            return Ok(LocationResumeDecision::not_resumable(reason));
        }

        // Nothing has been reopened or moved yet, so the operation stays as it
        // was found and can be resumed by a version that reads every title.
        if let Some(tail) = plan.root_change.as_ref()
            && let Some(held) = self.unreadable_titles_holding_resume(tail).await?
        {
            let reason = if operation.state.is_terminal() {
                format!("{held}, so this operation cannot be retried by this version")
            } else {
                format!(
                    "{held}, so this operation stays interrupted and can be resumed by a version that reads them"
                )
            };
            self.record_resume_refusal(&operation, &reason, LocationReasonCode::UnreadableTitles)
                .await;
            return Ok(LocationResumeDecision::not_resumable(reason));
        }

        // A retry reopens the terminal row now that every refusal is behind
        // it: the runner refuses a terminal operation before it does anything,
        // and Activity should show the reopened row as queued rather than as
        // failed with an explanation that is about to be superseded. Reopening
        // is a conditional write, so a row that stopped being failed or
        // canceled between the read above and this write is left alone and the
        // retry is reported as nothing to do rather than started twice.
        if operation.state.is_terminal()
            && !self
                .services
                .library
                .location_operations
                .reopen_location_operation(operation_id)
                .await?
        {
            return Ok(LocationResumeDecision::not_resumable(
                "this operation changed while the retry was being prepared; look at its current state and try again",
            ));
        }

        // The resumed attempt gets its own run, and the operation points at the
        // latest one. A resume is a continuation of work the user already
        // confirmed, so the run is attributed to that user but triggered by the
        // system — the boot hook has no actor at all, and a resume mutation is
        // asking Scryer to carry on rather than to start something new.
        let job_run = self
            .open_location_operation_job_run(
                operation_id,
                operation.counters.titles_total,
                LocationJobRunActor::Resumed(operation.initiated_by_user_id.clone()),
                true,
            )
            .await?;
        self.point_location_operation_at_job_run(operation_id, &job_run)
            .await?;

        Ok(LocationResumeDecision::Resume(Box::new(plan)))
    }

    /// Put the reason an interrupted operation was not resumed onto its row,
    /// so Activity can say why the operation is sitting there instead of
    /// "Moving" with nothing moving. The state is untouched, a terminal row
    /// keeps the explanation it stopped with, and a write failure is logged
    /// rather than raised: the decline itself is the answer the caller needs.
    async fn record_resume_refusal(
        &self,
        operation: &LocationOperation,
        reason: &str,
        reason_code: LocationReasonCode,
    ) {
        if operation.state.is_terminal() {
            return;
        }
        if let Err(error) = self
            .services
            .library
            .location_operations
            .update_location_operation_progress(&LocationOperationProgress {
                operation_id: operation.id.clone(),
                state: operation.state,
                counters: operation.counters,
                verification_fallback_count: operation.verification_fallback_count,
                detail: Some(reason.to_string()),
                clear_detail: false,
                reason_code: Some(reason_code),
                started_at: operation.started_at,
                completed_at: None,
            })
            .await
        {
            tracing::warn!(
                operation_id = %operation.id,
                error = %error,
                "could not record why an interrupted location operation was not resumed"
            );
        }
    }

    /// Boot hook, first half: let go of ownership claims whose operation has
    /// already settled (FR-084).
    ///
    /// [`crate::location::executor::LocationOperationRunner::run`] writes the
    /// terminal state and *then* releases ownership, so a process that dies
    /// between those two writes — or a release that fails on its own — leaves a
    /// finished operation still owning its titles and roots. Nothing else ever
    /// lets go of them: a terminal operation is not resumable, so the stale
    /// claims would refuse scans, imports, renames, and every later location
    /// operation over those entities for the life of the installation. A claim
    /// whose operation row is gone entirely is released for the same reason.
    ///
    /// Non-terminal operations keep their claims: those are the ones a resume
    /// is about to re-claim, and re-claiming is idempotent for the same
    /// operation.
    ///
    /// Returns how many operations were released.
    async fn release_settled_location_ownership_claims(&self) -> AppResult<usize> {
        let claims = self.location_ownership_open_claims().await?;
        if claims.is_empty() {
            return Ok(0);
        }
        let mut operation_ids: Vec<String> =
            claims.into_iter().map(|claim| claim.operation_id).collect();
        operation_ids.sort();
        operation_ids.dedup();

        let mut released = 0usize;
        for operation_id in operation_ids {
            let settled = match self.location_operation(&operation_id).await? {
                Some(operation) => operation.state.is_terminal(),
                None => true,
            };
            if !settled {
                continue;
            }
            let entities = self
                .services
                .library
                .location_operations
                .release_location_operation_ownership(&operation_id)
                .await?;
            self.runtime
                .library
                .location_ownership
                .release_operation(&operation_id);
            if entities > 0 {
                tracing::info!(
                    operation_id = %operation_id,
                    entities,
                    "released ownership claims left behind by a location operation that had already finished"
                );
                released += 1;
            }
        }
        Ok(released)
    }

    /// Boot hook, run *before* generic interrupted-job reconciliation: the
    /// Activity job run ids of the location operations this boot may still
    /// pick up (FR-033).
    ///
    /// A location operation outlives the process on purpose, so its linked
    /// `workflow_operations` row is not an abandoned job. Reconciling it would
    /// mark it `Failed` while the runner is still moving files, and the
    /// progress and completion writers refuse to update a terminal run — so
    /// Activity would report a failed operation forever. A read failure here
    /// is the caller's to handle; reconciliation must be skipped rather than
    /// run with an incomplete exclusion list.
    pub async fn resumable_location_operation_job_run_ids(&self) -> AppResult<Vec<String>> {
        let operations = LocationOperationRunner::resumable_operations(
            self.services.library.location_operations.as_ref(),
        )
        .await?;
        let mut runs = operations
            .into_iter()
            .filter_map(|operation| operation.job_run_id)
            .collect::<Vec<_>>();
        runs.extend(self.resumable_conflict_task_job_run_ids().await?);
        Ok(runs)
    }

    /// Boot hook: pick every interrupted location operation back up (FR-033).
    ///
    /// Returns how many were resumed. Operations whose plan cannot be read are
    /// left alone and logged rather than failed here, because a startup path
    /// must not decide on its own that a user's half-finished move is over.
    pub async fn resume_interrupted_location_operations(&self) -> AppResult<usize> {
        self.initialize_transfer_generation().await?;
        // Before anything is picked back up: claims held by operations that
        // already finished are nobody's, and no later path releases them
        // (FR-084). A failure here is logged rather than propagated — it must
        // not stop the resumes this hook exists for.
        if let Err(error) = self.release_settled_location_ownership_claims().await {
            tracing::warn!(
                error = %error,
                "could not release the ownership claims left behind by finished location operations"
            );
        }

        let operations = LocationOperationRunner::resumable_operations(
            self.services.library.location_operations.as_ref(),
        )
        .await?;

        let mut resumed = 0usize;
        for operation in operations {
            match self.resume_location_operation(&operation.id).await {
                Ok(LocationResumeDecision::Resume(plan)) => {
                    tracing::info!(
                        operation_id = %operation.id,
                        state = operation.state.as_str(),
                        "resuming an interrupted location operation from its last verified checkpoint"
                    );
                    self.spawn_location_operation(operation.id.clone(), *plan);
                    resumed += 1;
                }
                // Deliberately left interrupted, not failed. The operation
                // stays resumable — by the next boot, or by the user from
                // Activity once whatever is missing is back. Nothing here
                // schedules a retry: a startup path that decided on its own
                // that a user's half-finished move was over would be worse than
                // one that waits to be asked.
                Ok(LocationResumeDecision::Recovery(plan)) => {
                    self.spawn_title_folder_recovery(operation.id.clone(), *plan);
                    resumed += 1;
                }
                Ok(LocationResumeDecision::NotResumable(reason)) => tracing::warn!(
                    operation_id = %operation.id,
                    operation_type = operation.operation_type.as_str(),
                    reason = %reason,
                    "an interrupted location operation was not resumed and is left for the user"
                ),
                Err(error) => tracing::warn!(
                    operation_id = %operation.id,
                    error = %error,
                    "failed to read an interrupted location operation's plan"
                ),
            }
        }
        // Every runner this boot intends to spawn has been spawned. From here
        // on, an accepted row nobody is running is stranded, not pending.
        self.runtime
            .library
            .location_runners
            .mark_boot_resume_settled();
        self.resume_pending_import_conflict_tasks().await?;
        Ok(resumed)
    }

    /// Finish off the rows the FIFO failed for having no runner: close their
    /// Activity runs and release the ownership claims their acceptance took,
    /// neither of which the registry can reach. Best effort; nothing here may
    /// stop the operation that is about to run.
    async fn settle_stranded_location_operations(&self) {
        for stranded in self.runtime.library.location_runners.take_stranded() {
            if let Some(job_run_id) = stranded.job_run_id.as_deref() {
                let outcome = Ok(OperationRunOutcome {
                    operation_id: stranded.operation_id.clone(),
                    state: LocationOperationState::Failed,
                    stop_reason: Some(crate::location::executor::StopReason::Error),
                    reason_code: Some(crate::location::model::LocationReasonCode::Stranded),
                    counters: stranded.counters,
                    cursor: crate::location::executor::ResumeCursor {
                        operation_id: stranded.operation_id.clone(),
                        last_settled_sequence: 0,
                    },
                    warnings: Vec::new(),
                    detail: Some(stranded.detail.clone()),
                });
                self.close_location_operation_job_run_for(job_run_id, &outcome)
                    .await;
            }
            match self
                .services
                .library
                .location_operations
                .release_location_operation_ownership(&stranded.operation_id)
                .await
            {
                Ok(_) => self
                    .runtime
                    .library
                    .location_ownership
                    .release_operation(&stranded.operation_id),
                Err(error) => tracing::warn!(
                    operation_id = %stranded.operation_id,
                    error = %error,
                    "could not release the ownership claims of a stranded location operation"
                ),
            }
        }
    }

    /// Run one root move to a terminal state or a safe stop.
    ///
    /// Public so a test — and, later, a synchronous administrative path — can
    /// drive an operation without a background task.
    ///
    /// Whatever the run settles on is also what closes the operation's Activity
    /// job run (FR-091). The run id is read once, before any work starts, so a
    /// resume that repoints the operation partway through cannot make this call
    /// finalize somebody else's row.
    pub async fn run_root_move(
        &self,
        operation_id: &str,
        plan: &RootMoveExecutionPlan,
    ) -> AppResult<OperationRunOutcome> {
        // Every workflow using this execution entry point shares the same
        // instance slot, including synchronous callers and resumed work.
        let _execution = self
            .runtime
            .library
            .location_runners
            .wait_for_turn(
                self.services.library.location_operations.as_ref(),
                operation_id,
            )
            .await?;
        self.settle_stranded_location_operations().await;
        let row = self
            .location_operation(operation_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LocationReason::OperationNotFound,
                    format!("location operation {operation_id} not found"),
                )
            })?;
        let job_run_id = row.job_run_id.clone();
        // The mode is read off the persisted row rather than re-derived, so a
        // resumed run runs in the mode the user confirmed.
        let mode = row.mode;

        let outcome = self
            .execute_root_move(operation_id, plan, mode, job_run_id.as_deref())
            .await;
        if let Some(job_run_id) = job_run_id {
            self.close_location_operation_job_run_for(&job_run_id, &outcome)
                .await;
        }
        // FR-088, last: the operation has settled and its Activity row is
        // closed, so nothing below can change either. A run that stopped short
        // of terminal notifies nothing — its checkpoints are durable and the
        // terminal run that follows covers them.
        if mode != LocationExecutionMode::UserMovedFiles
            && let Ok(outcome) = outcome.as_ref()
        {
            notify_media_servers_for_operation(
                self.services.library.location_operations.as_ref(),
                &AppUseCaseMediaServerRefresh { app: self.clone() },
                operation_id,
                outcome.state,
            )
            .await;
        }
        outcome
    }

    async fn execute_root_move(
        &self,
        operation_id: &str,
        plan: &RootMoveExecutionPlan,
        mode: LocationExecutionMode,
        job_run_id: Option<&str>,
    ) -> AppResult<OperationRunOutcome> {
        let catalog = AppUseCaseRootMoveCatalog { app: self.clone() };
        let manual = mode == LocationExecutionMode::UserMovedFiles;
        let permissions: Arc<dyn crate::location::execution::PlacedContentPermissions> = if manual {
            Arc::new(crate::location::execution::NoPlacedContentPermissions)
        } else {
            self.root_move_permissions(plan).await?
        };
        // The mover gets its own catalog handle so each verified copy's hashes
        // land on the media file as they are produced (FR-041, migration 0205),
        // instead of the backfill job reading every moved file a second time.
        //
        // Bound here rather than boxed so the runner keeps borrowing a concrete
        // `&dyn TitleFileMover` for the whole run.
        let mut contexts = BTreeMap::new();
        for title in plan.titles.iter().filter(|_| !manual) {
            let label = self
                .services
                .catalog
                .libraries
                .get_by_id(&title.source_library_id)
                .await?
                .map(|library| library.name)
                .unwrap_or_else(|| "source".into());
            contexts.insert(title.title_id.clone(), label);
        }
        // One memory of settled folder pairs for the whole operation.
        let folders = super::execution::FolderPairs::default();
        let copy_mover = RootMoveFileMover::new(Disk::process(), permissions.clone())
            .with_catalog(Arc::new(AppUseCaseRootMoveCatalog { app: self.clone() }))
            .with_folder_pairs(folders.clone())
            .with_resolver(Arc::new(
                super::resolution::ConflictResolver::new(
                    self.services.library.location_operations.clone(),
                    contexts,
                )
                .with_folder_pairs(folders.clone()),
            ));
        let mover: &dyn crate::location::executor::TitleFileMover = &copy_mover;
        let admission = RootMoveAdmission::new(plan, &catalog);
        let reconciler = RootMoveReconciler::new(
            plan,
            &catalog,
            self.services.library.location_operations.as_ref(),
        )
        .with_folder_pairs(folders)
        .with_permissions(permissions)
        // US7: the merge engine, and the delete path the retired source title is
        // handed to once the merge transaction commits.
        .with_merges(self.services.library.title_merges.as_ref())
        .with_merged_source_retirer(Arc::new(AppUseCaseMergedSourceRetirer {
            app: self.clone(),
        }));

        // Activity's run mirrors the same pulse the operation row gets, so a
        // long copy shows a moving row in the jobs list instead of "queued"
        // until it finishes (FR-091).
        let observer = job_run_id.map(|job_run_id| LocationJobRunProgress {
            app: self.clone(),
            job_run_id: job_run_id.to_string(),
        });

        // US4: the one act a root change performs that is not about a title —
        // retiring the source location and flipping the root's configured path
        // once every title has recycled (FR-087). Bound to the run rather than
        // performed after it, so the operation is never readable as finished
        // before its root has actually moved.
        let epilogue = plan.root_change.as_ref().map(|tail| {
            crate::location::root_scope_execution::RootScopeEpilogue { app: self, tail }
        });

        let history = super::history::LocationTitleHistory::new(self, plan).await?;
        let mut runner = LocationOperationRunner::new(
            self.services.library.location_operations.as_ref(),
            mover,
            &admission,
            &reconciler,
        )
        .with_ownership_registry(&self.runtime.library.location_ownership)
        .with_transfers(&self.runtime.library.location_runners.transfers)
        .with_completion_recorder(&history);
        if let Some(observer) = observer.as_ref() {
            runner = runner.with_progress_observer(observer);
        }
        if let Some(epilogue) = epilogue.as_ref() {
            runner = runner.with_epilogue(epilogue);
        }
        runner.run(operation_id, &plan.to_work_plan()).await
    }

    /// Start the background runner for an operation, unless one is already
    /// alive for it in this process (FR-033).
    pub fn spawn_location_operation(&self, operation_id: String, plan: RootMoveExecutionPlan) {
        let Some(guard) = self.runtime.library.location_runners.begin(&operation_id) else {
            tracing::warn!(
                operation_id = %operation_id,
                "refused to start a second runner for a location operation that is already running"
            );
            return;
        };

        let app = self.clone();
        self.restore_coordinator().clone().spawn_worker(async move {
            // The guard releases the slot when this task ends, however it ends
            // — including a panic — so a crashed runner never leaves an
            // operation permanently unresumable.
            let _guard = guard;
            if let Err(error) = app.run_root_move(&operation_id, &plan).await {
                tracing::error!(
                    operation_id = %operation_id,
                    error = %error,
                    "a location operation stopped with an error"
                );
            }
        });
    }

    // ── Activity job runs (FR-091) ───────────────────────────────────────────
    //
    // Location operations are started from their own mutation and never from
    // the generic job trigger, so they open and close their own runs the way
    // the title-rename and application-upgrade jobs do
    // (`AppUseCase::start_rename_titles_job`,
    // `AppUseCase::start_application_upgrade_job`). Everything Activity needs —
    // the tracker entry, the started/completed/failed domain events — is
    // written here rather than by the jobs engine, which never sees these runs.

    /// Point the operation at the run its new execution reports through, and
    /// close the run that one replaces.
    ///
    /// Boot reconciliation spares an interrupted operation's run so it is not
    /// failed under a move that is about to resume. The resume then opens a
    /// fresh run, so this is the only place left that can settle the old one;
    /// without it the old row would read as running forever. A replaced run
    /// that something already settled is left as it is.
    pub(super) async fn point_location_operation_at_job_run(
        &self,
        operation_id: &str,
        job_run: &crate::JobRunRecord,
    ) -> AppResult<()> {
        let replaced = self
            .location_operation(operation_id)
            .await?
            .and_then(|operation| {
                operation
                    .job_run_id
                    .filter(|run_id| run_id != &job_run.id)
                    .map(|run_id| (run_id, operation.counters))
            });
        self.services
            .library
            .location_operations
            .set_location_operation_job_run(operation_id, &job_run.id)
            .await?;
        if let Some((run_id, counters)) = replaced
            && let Some(run) = self.location_operation_job_run(&run_id).await
        {
            self.close_location_operation_job_run(
                &run,
                crate::JobRunStatus::Failed,
                "Interrupted before it finished; the operation continues in a new run.".to_string(),
                Some("interrupted; resumed in a new run".to_string()),
                Some(&counters),
            )
            .await;
        }
        Ok(())
    }

    /// Open the run one execution of a location operation reports through.
    ///
    /// A `cancellable` run cancels the operation through `cancelJobRun`, the
    /// same way `cancelLocationOperation` does.
    pub(super) async fn open_location_operation_job_run(
        &self,
        operation_id: &str,
        titles_total: i64,
        actor: LocationJobRunActor<'_>,
        cancellable: bool,
    ) -> AppResult<crate::JobRunRecord> {
        let hooks = cancellable.then(|| {
            std::sync::Arc::new(LocationOperationCancel {
                app: self.clone(),
                operation_id: operation_id.to_string(),
            }) as std::sync::Arc<dyn crate::JobRunControlHooks>
        });
        self.open_location_job_run(
            operation_id,
            titles_total,
            actor,
            format!("location_operation:{operation_id}"),
            hooks,
        )
        .await
    }

    pub(super) async fn open_location_job_run(
        &self,
        operation_id: &str,
        titles_total: i64,
        actor: LocationJobRunActor<'_>,
        operation_type: String,
        cancel_hooks: Option<std::sync::Arc<dyn crate::JobRunControlHooks>>,
    ) -> AppResult<crate::JobRunRecord> {
        let mut registration = crate::JobRunRegistration::new(
            crate::JobKey::LocationOperation,
            actor.trigger_source(),
            actor.event_actor(),
        )
        .operation_type(operation_type)
        .owner(actor.actor_user_id())
        .initial_status(crate::JobRunStatus::Running)
        .progress_json(
            scryer_codec::json::to_string(&serde_json::json!({
                "status": crate::JobRunStatus::Running.as_str(),
                "phase": "queued",
                "operationId": operation_id,
                "titlesTotal": titles_total,
                "titlesProcessed": 0,
            }))
            .ok(),
        );
        if let Some(hooks) = cancel_hooks {
            registration = registration.cancel_hooks(hooks);
        }
        let handle = self.register_job_run(registration).await?;
        let run = handle.record().clone();
        // The operation's durable state ends this run, through the close
        // functions below, including after a restart.
        handle.release();
        Ok(run)
    }

    /// Close the run for an execution that has settled, translating the
    /// operation's terminal state into the job vocabulary Activity speaks.
    ///
    /// A cancel is a *warning*, not a failure: the user asked the move to stop
    /// and everything it had finished is intact, which is the same reading a
    /// canceled library scan gets (`JobRun::from_record`). Only an error — or a
    /// run that never returned an outcome at all — is a failure.
    pub(super) async fn close_location_operation_job_run_for(
        &self,
        job_run_id: &str,
        outcome: &AppResult<OperationRunOutcome>,
    ) {
        let Some(run) = self.location_operation_job_run(job_run_id).await else {
            return;
        };

        let (status, summary_text, error_text, counters) = match outcome {
            Ok(outcome) => {
                let summary = describe_location_operation_outcome(outcome);
                match outcome.state {
                    LocationOperationState::Completed => (
                        crate::JobRunStatus::Completed,
                        summary,
                        None,
                        Some(outcome.counters),
                    ),
                    LocationOperationState::CompletedWithWarnings => (
                        crate::JobRunStatus::Warning,
                        summary,
                        None,
                        Some(outcome.counters),
                    ),
                    LocationOperationState::Canceled => (
                        crate::JobRunStatus::Warning,
                        summary,
                        None,
                        Some(outcome.counters),
                    ),
                    LocationOperationState::Failed => (
                        crate::JobRunStatus::Failed,
                        summary,
                        Some(outcome.detail.clone().unwrap_or_else(|| {
                            "the location operation stopped on an error".to_string()
                        })),
                        Some(outcome.counters),
                    ),
                    // A non-terminal outcome means the runner handed the
                    // operation back for someone else to continue; the run stays
                    // open so the next execution reports on it.
                    _ => return,
                }
            }
            Err(error) => (
                crate::JobRunStatus::Failed,
                "The location operation stopped with an error.".to_string(),
                Some(error.to_string()),
                None,
            ),
        };

        self.close_location_operation_job_run(
            &run,
            status,
            summary_text,
            error_text,
            counters.as_ref(),
        )
        .await;
    }

    /// Mirror one progress pulse onto the operation's Activity run.
    ///
    /// Everything here is best effort and nothing here returns: the jobs list
    /// showing a slightly stale row is a cosmetic problem, and failing a move
    /// over one would not be.
    async fn write_location_operation_job_run_progress(
        &self,
        job_run_id: &str,
        snapshot: &crate::location::executor::OperationProgressSnapshot<'_>,
    ) {
        let Some(mut run) = self.location_operation_job_run(job_run_id).await else {
            return;
        };
        if run.status.is_terminal() {
            // Something already settled this run; a pulse must not reopen it.
            return;
        }

        let counters = &snapshot.counters;
        run.progress_json = scryer_codec::json::to_string(&serde_json::json!({
            "status": run.status.as_str(),
            "phase": snapshot.state.as_str(),
            "operationId": snapshot.operation_id,
            "titlesTotal": counters.titles_total,
            "titlesProcessed": counters.titles_processed,
            "filesTotal": counters.files_total,
            "filesProcessed": counters.files_processed,
            "bytesTotal": counters.bytes_total,
            "bytesProcessed": counters.bytes_processed,
        }))
        .ok();
        run.updated_at = chrono::Utc::now();

        match self.services.events.job_runs.update_job_run(&run).await {
            Ok(updated) => {
                self.runtime
                    .jobs
                    .job_run_tracker
                    .upsert_active_run(crate::JobRun::from_record(&updated, None))
                    .await;
            }
            Err(error) => tracing::warn!(
                job_run_id = %job_run_id,
                error = %error,
                "could not mirror a location operation's progress onto its job run"
            ),
        }
    }

    /// The persisted run, when the repository still has it. A missing run is
    /// logged and skipped: a finished move must never fail because Activity
    /// could not be updated.
    async fn location_operation_job_run(&self, job_run_id: &str) -> Option<crate::JobRunRecord> {
        match self.services.events.job_runs.get_job_run(job_run_id).await {
            Ok(Some(run)) => Some(run),
            Ok(None) => None,
            Err(error) => {
                tracing::warn!(
                    job_run_id = %job_run_id,
                    error = %error,
                    "could not read the job run for a location operation"
                );
                None
            }
        }
    }

    /// Write a terminal status onto a location-operation run, mirror it into the
    /// tracker, and announce it.
    pub(super) async fn close_location_operation_job_run(
        &self,
        run: &crate::JobRunRecord,
        status: crate::JobRunStatus,
        summary_text: String,
        error_text: Option<String>,
        counters: Option<&LocationOperationCounters>,
    ) {
        let mut run = run.clone();
        if run.status.is_terminal() {
            // Something already settled this run — the boot reconciler, or a
            // second execution. Rewriting a finished Activity row would lose
            // whichever outcome the user already saw.
            return;
        }

        let now = chrono::Utc::now();
        run.status = status;
        if run.operation_type != "pending_import_conflicts" {
            run.progress_json = scryer_codec::json::to_string(&serde_json::json!({
                "status": status.as_str(),
                "phase": "completed",
                "titlesTotal": counters.map_or_default(|counters| counters.titles_total),
                "titlesProcessed": counters.map_or_default(|counters| counters.titles_processed),
            }))
            .ok();
        }
        run.summary_json =
            counters.and_then(|counters| scryer_codec::json::to_string(counters).ok());
        run.summary_text = Some(summary_text.clone());
        run.error_text = error_text.clone();
        run.completed_at = Some(now);
        run.updated_at = now;

        let updated = match self.services.events.job_runs.update_job_run(&run).await {
            Ok(updated) => updated,
            Err(error) => {
                tracing::warn!(
                    job_run_id = %run.id,
                    error = %error,
                    "could not finalize the job run for a location operation"
                );
                return;
            }
        };
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(crate::JobRun::from_record(&updated, None))
            .await;

        let payload = if status == crate::JobRunStatus::Failed {
            DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text,
            })
        } else {
            DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                summary_text: Some(summary_text),
            })
        };
        let _ = self
            .append_domain_event(new_job_run_domain_event(
                DomainEventActor::system(),
                updated.id.clone(),
                payload,
            ))
            .await;
    }

    /// The operator's configured modes for the destination library, applied to
    /// placed content (FR-031).
    async fn root_move_permissions(
        &self,
        plan: &RootMoveExecutionPlan,
    ) -> AppResult<Arc<dyn crate::location::execution::PlacedContentPermissions>> {
        let Some(title) = plan.titles.first() else {
            return Ok(Arc::new(
                crate::location::execution::NoPlacedContentPermissions,
            ));
        };
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(&title.destination_library_id)
            .await?;
        let Some(library) = library else {
            return Ok(Arc::new(
                crate::location::execution::NoPlacedContentPermissions,
            ));
        };
        let permissions = self
            .resolve_import_file_permissions(Some(&library.id), &library.facet)
            .await?;
        Ok(Arc::new(ImportFilePermissionsApplier::new(
            self.services.workflow.file_importer.clone(),
            permissions,
        )))
    }

    /// FR-083: the initiating user must hold management permission for the
    /// source library and every destination library involved.
    pub async fn require_location_operation_permission(
        &self,
        actor: &User,
        operation: &LocationOperation,
    ) -> AppResult<()> {
        let mut library_ids = [
            operation.source_library_id.clone(),
            operation.destination_library_id.clone(),
        ]
        .into_iter()
        .flatten()
        .collect::<std::collections::BTreeSet<_>>();
        if operation.source_library_id.is_none() {
            let plan_json = self
                .services
                .library
                .location_operations
                .get_location_operation_plan_json(&operation.id)
                .await?
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::LocationReason::OperationSourceLibrariesUnavailable,
                        "location operation source libraries are unavailable",
                    )
                })?;
            let plan: RootMoveExecutionPlan =
                scryer_codec::json::from_str(&plan_json).map_err(|error| {
                    AppError::Repository(format!("cannot read location operation scope: {error}"))
                })?;
            if plan.titles.is_empty() {
                return Err(AppError::validation_refused(
                    crate::LocationReason::OperationSourceLibrariesUnavailable,
                    "location operation source libraries are unavailable",
                ));
            }
            for title in plan.titles {
                library_ids.insert(title.source_library_id);
                library_ids.insert(title.destination_library_id);
            }
        }
        for library_id in library_ids {
            self.require_library_permission(actor, &library_id, LibraryPermission::ManageTitles)
                .await?;
        }
        Ok(())
    }
}

// ── Activity job runs ────────────────────────────────────────────────────────

/// Mirrors the runner's throttled progress pulse onto one Activity job run.
pub(super) struct LocationJobRunProgress {
    pub(super) app: AppUseCase,
    pub(super) job_run_id: String,
}

#[async_trait::async_trait]
impl crate::location::executor::OperationProgressObserver for LocationJobRunProgress {
    async fn observe(&self, snapshot: crate::location::executor::OperationProgressSnapshot<'_>) {
        self.app
            .write_location_operation_job_run_progress(&self.job_run_id, &snapshot)
            .await;
    }
}

/// The start-dialog prefill for planning an operation's unfinished work again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationRetrySelection {
    pub operation_id: String,
    pub mode: LocationExecutionMode,
    pub verification_depth: VerificationDepth,
    pub destination_library_id: Option<String>,
    pub destination_root_id: Option<String>,
    /// Titles a fresh plan should select, in plan order.
    pub titles: Vec<LocationRetryTitle>,
    /// Unfinished titles a fresh plan must *not* select: their catalog update
    /// failed after the files were verified on the destination, and only Retry
    /// finishes that.
    pub catalog_blocked_title_ids: Vec<String>,
}

/// One title in a [`LocationRetrySelection`], with what the start dialog shows
/// about where it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationRetryTitle {
    pub title_id: String,
    pub title_name: String,
    pub source_library_id: String,
    pub source_root_id: String,
    pub source_folder_path: Option<String>,
}

/// What an abandon decided to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocationAbandonDecision {
    /// The operation is now `Failed` with the `abandoned` reason, its Activity
    /// run is closed, and its ownership claims are released.
    Abandoned,
    /// Nothing was changed, and why: the operation had already stopped on its
    /// own.
    NotAbandoned(String),
}

/// What a resume decided to do (FR-033).
#[derive(Debug, Clone, PartialEq)]
pub enum LocationResumeDecision {
    /// Pick the operation back up with this plan.
    ///
    /// Boxed because the execution plan is much larger than the refusal, and an
    /// enum sized by its biggest variant would be paid for on every call.
    Resume(Box<RootMoveExecutionPlan>),
    Recovery(Box<super::title_folder_recovery::RecoveryPlan>),
    /// Nothing was started, and why. The operation keeps its state — an
    /// interrupted one stays interrupted and resumable later, a failed or
    /// canceled one stays terminal and retryable later. The one refusal that
    /// touches the row is an unavailable root, which writes this reason onto
    /// it so Activity can show it.
    NotResumable(String),
}

impl LocationResumeDecision {
    fn not_resumable(reason: impl Into<String>) -> Self {
        Self::NotResumable(reason.into())
    }

    /// The plan, when the resume decided to run.
    pub fn plan(self) -> Option<RootMoveExecutionPlan> {
        match self {
            Self::Resume(plan) => Some(*plan),
            Self::NotResumable(_) | Self::Recovery(_) => None,
        }
    }
}

/// The first root path in `plan` that is not a directory right now, described
/// so the reason a resume gives names it.
///
/// The parent-first stat the full-hash backfill job uses is the same idea: an
/// unmounted share answers "no such directory" immediately, where opening
/// content under it can block on a dead mount.
///
async fn unavailable_plan_root(
    plan: &RootMoveExecutionPlan,
    mode: LocationExecutionMode,
) -> Option<String> {
    if mode == LocationExecutionMode::UserMovedFiles {
        return None;
    }
    let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    if let Some(conflict) = &plan.conflict {
        for root in conflict.roots.iter().filter(|root| {
            conflict.folders.iter().any(|folder| {
                crate::title_folder_rules::path_is_strictly_within(folder, &root.path)
            })
        }) {
            if seen.insert(&root.path)
                && !Disk::process()
                    .follow(stored_path_to_path_buf(&root.path))
                    .await
                    .is(EntryKind::Directory)
            {
                return Some(format!("a conflict root {}", root.path));
            }
        }
    }
    for title in &plan.titles {
        for (label, root) in [
            ("the source root", title.source_root_path.as_deref()),
            (
                "the destination root",
                title.destination_root_path.as_deref(),
            ),
        ] {
            let Some(root) = root else {
                continue;
            };
            if !seen.insert(root) {
                continue;
            }
            let path = stored_path_to_path_buf(root);
            if !Disk::process().follow(&path).await.is(EntryKind::Directory) {
                return Some(format!("{label} {root}"));
            }
        }
    }
    None
}

/// Who a location-operation job run belongs to, and why it was opened.
pub(super) enum LocationJobRunActor<'a> {
    /// A user confirmed a previewed plan: a manual trigger, attributed to them.
    Confirmed(&'a User),
    /// An execution picked back up. The user who confirmed the operation still
    /// owns it, but Scryer — a resume mutation or the boot hook — is what
    /// started this attempt, and the boot hook has no actor to speak of.
    Resumed(Option<String>),
}

impl LocationJobRunActor<'_> {
    fn trigger_source(&self) -> crate::JobTriggerSource {
        match self {
            Self::Confirmed(_) => crate::JobTriggerSource::Manual,
            Self::Resumed(_) => crate::JobTriggerSource::SystemInternal,
        }
    }

    fn actor_user_id(&self) -> Option<String> {
        match self {
            Self::Confirmed(actor) => {
                (!actor.is_system_execution_actor()).then(|| actor.id.clone())
            }
            Self::Resumed(user_id) => user_id.clone(),
        }
    }

    fn event_actor(&self) -> DomainEventActor {
        match self {
            Self::Confirmed(actor) => DomainEventActor::from(*actor),
            Self::Resumed(_) => DomainEventActor::system(),
        }
    }
}

/// The one-line summary Activity shows for a settled location operation.
fn describe_location_operation_outcome(outcome: &OperationRunOutcome) -> String {
    let counters = &outcome.counters;
    let mut summary = format!(
        "Moved {} of {} title(s) and {} of {} file(s).",
        counters.titles_processed,
        counters.titles_total,
        counters.files_processed,
        counters.files_total
    );
    if counters.titles_blocked > 0 {
        summary.push_str(&format!(" {} blocked.", counters.titles_blocked));
    }
    if counters.no_ops > 0 {
        summary.push_str(&format!(" {} needed no change.", counters.no_ops));
    }
    if counters.unresolved > 0 {
        summary.push_str(&format!(" {} still need a decision.", counters.unresolved));
    }
    match outcome.state {
        LocationOperationState::Canceled => {
            summary.push_str(" Canceled at a title checkpoint; finished titles are unchanged.");
        }
        LocationOperationState::Failed => {
            if let Some(detail) = outcome.detail.as_deref() {
                summary.push(' ');
                summary.push_str(detail);
            }
        }
        _ => {}
    }
    summary
}

// ── Planning ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct RootMovePlanning {
    planned: PlannedRootMove,
    classification: SelectionClassification,
}

/// A previewed plan held for its confirmation (see `plan_cache`).
pub struct CachedRootMovePlan {
    /// Digest of every catalog and configuration fact the plan was built from.
    facts_digest: String,
    mode: LocationExecutionMode,
    planning: RootMovePlanning,
    /// What the free-space probe was asked, so a confirmation re-probes the
    /// volumes rather than trusting a figure from preview time.
    free_space: Option<RootMoveFreeSpaceInputs>,
}

#[derive(Clone)]
struct RootMoveFreeSpaceInputs {
    source_path: PathBuf,
    destination_path: PathBuf,
    moved_bytes: u64,
    recycle_source_root: Option<String>,
}

/// The planning facts, accumulated as one payload for the shared identity
/// digest (`HashDomain::LocationPlanFacts`).
#[derive(Default)]
struct RootMoveFactsPayload(String);

impl RootMoveFactsPayload {
    /// Append one part, length-prefixed so adjacent parts cannot run together.
    fn feed(&mut self, part: &str) {
        use std::fmt::Write as _;
        let _ = write!(self.0, "{}:", part.len());
        self.0.push_str(part);
        self.0.push('\n');
    }

    #[expect(clippy::disallowed_methods, reason = "hashed")]
    fn feed_json(&mut self, part: &impl serde::Serialize) {
        // serde_json on purpose: hashed.
        self.feed(&serde_json::to_string(part).unwrap_or_default());
    }

    fn finish(self) -> String {
        crate::helpers::blake3_identity_hex(crate::helpers::HashDomain::LocationPlanFacts, self.0)
    }
}

/// The catalog half of a root move's facts digest: the selection and its
/// destination, the title rows, their libraries, their tracked media files,
/// who owns them, and what active work blocks them.
#[allow(clippy::too_many_arguments)]
fn digest_root_move_catalog_facts(
    selection: &[String],
    destination: &crate::location::classify::DestinationRequest,
    mode: LocationExecutionMode,
    titles: &[Title],
    libraries: &BTreeMap<String, scryer_domain::Library>,
    destination_library: &scryer_domain::Library,
    media_files_by_title: &BTreeMap<String, Vec<crate::TitleMediaFile>>,
    owners: &BTreeMap<String, String>,
    active_work: &BTreeMap<String, String>,
) -> RootMoveFactsPayload {
    let mut payload = RootMoveFactsPayload::default();
    payload.feed_json(&selection);
    payload.feed_json(destination);
    payload.feed(&format!("{mode:?}"));
    for title in titles {
        payload.feed_json(title);
    }
    payload.feed_json(libraries);
    payload.feed_json(destination_library);
    feed_media_files(&mut payload, media_files_by_title);
    // Only the selection's claims: another operation taking or releasing its
    // own titles says nothing about this plan.
    for title in titles {
        payload.feed_json(&owners.get(&title.id));
    }
    payload.feed_json(active_work);
    payload
}

/// The tracked media files a plan was built from, title by title.
fn feed_media_files(
    payload: &mut RootMoveFactsPayload,
    media_files_by_title: &BTreeMap<String, Vec<crate::TitleMediaFile>>,
) {
    for (title_id, files) in media_files_by_title {
        payload.feed(title_id);
        for file in files {
            payload.feed(&format!(
                "{:?}",
                (
                    &file.id,
                    &file.title_id,
                    &file.episode_id,
                    &file.file_path,
                    file.size_bytes,
                    &file.role,
                    &file.content_hashes,
                    &file.created_at,
                )
            ));
        }
    }
}

impl AppUseCase {
    /// Plan a root move. A preview (`confirming` is `None`) holds its plan for
    /// the confirmation; a confirmation passes the fingerprint it holds and
    /// reuses that plan — skipping the folder walks — when every catalog and
    /// configuration fact the plan was built from reads the same again.
    /// Otherwise it plans from scratch, and the caller's fingerprint check
    /// refuses a plan that changed.
    async fn plan_root_move(
        &self,
        actor: &User,
        request: &RootMovePreviewRequest,
        mode: LocationExecutionMode,
        confirming: Option<&crate::location::preview::PlanFingerprint>,
    ) -> AppResult<RootMovePlanning> {
        let planning_started = std::time::Instant::now();
        if request.title_ids.is_empty() {
            return Err(AppError::validation_refused(
                crate::LocationReason::TitleSelectionRequired,
                "select at least one title to move".to_string(),
            ));
        }
        if request.destination.is_empty() {
            return Err(AppError::validation_refused(
                crate::LocationReason::DestinationRequired,
                "choose a destination library or root".to_string(),
            ));
        }

        // Load the selection, preserving submission order so the preview and the
        // fingerprint see the selection the user made. A repeated id is one
        // title, not two: counting it twice would double its bytes and give it
        // two checkpoints for the same work.
        let mut seen = std::collections::HashSet::with_capacity(request.title_ids.len());
        let selection: Vec<String> = request
            .title_ids
            .iter()
            .filter(|title_id| seen.insert(title_id.as_str()))
            .cloned()
            .collect();
        drop(seen);
        let titles = self.load_selected_titles(&selection).await?;

        let mut libraries: BTreeMap<String, scryer_domain::Library> = BTreeMap::new();
        for title in &titles {
            if !libraries.contains_key(&title.library_id) {
                let library = self
                    .services
                    .catalog
                    .libraries
                    .get_by_id(&title.library_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::LocationReason::LibraryNotFound,
                            format!("library {}", title.library_id),
                        )
                    })?;
                libraries.insert(library.id.clone(), library);
            }
        }

        // The destination library: the requested one, or — when the request only
        // names a root — the single library every selected title already sits in.
        let destination_library = match request.destination.library_id.as_deref() {
            Some(library_id) => self
                .services
                .catalog
                .libraries
                .get_by_id(library_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::LocationReason::LibraryNotFound,
                        format!("library {library_id}"),
                    )
                })?,
            None => {
                let mut ids: Vec<&str> = titles
                    .iter()
                    .map(|title| title.library_id.as_str())
                    .collect();
                ids.sort_unstable();
                ids.dedup();
                match ids.as_slice() {
                    [only] => libraries.get(*only).cloned().ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::LocationReason::LibraryNotFound,
                            format!("library {only}"),
                        )
                    })?,
                    _ => {
                        return Err(AppError::validation_refused(crate::LocationReason::RootMoveSpansOneLibrary, "a root move spans one library; choose a destination library for a selection that spans several"
                                .to_string()));
                    }
                }
            }
        };

        // FR-083, checked before any filesystem work is planned.
        self.require_library_permission(
            actor,
            &destination_library.id,
            LibraryPermission::ManageTitles,
        )
        .await?;
        for library_id in libraries.keys() {
            self.require_library_permission(actor, library_id, LibraryPermission::ManageTitles)
                .await?;
        }

        let destination_facts = DestinationLibraryFacts {
            library_id: destination_library.id.clone(),
            library_name: destination_library.name.clone(),
            facet: destination_library.facet.clone(),
            root_ids: destination_library
                .roots
                .iter()
                .map(|root| root.id.clone())
                .collect(),
            default_root_id: destination_library
                .roots
                .iter()
                .find(|root| root.is_default)
                .or_else(|| destination_library.roots.first())
                .map(|root| root.id.clone()),
        };

        self.refuse_unreadable_titles_at_destination(
            &titles,
            &destination_library.id,
            request.destination.root_id.as_deref(),
        )
        .await?;

        // FR-055: what the destination library already holds, for the titles
        // that are crossing into it. Costs nothing for a same-library root
        // move — the usual US2 case — and one read of the destination library
        // for a transfer, however many titles are selected.
        let destination_identities = self
            .detect_destination_titles_for(&titles, &destination_library.id)
            .await?;

        // FR-060–FR-062: what each crossing title is linked to and what it
        // contains, so the preview can state a disposition instead of leaving
        // the user to wonder. Read only for titles that actually cross a library
        // boundary — a same-library root move changes none of it.
        let association_facts = self
            .transfer_association_facts(&titles, &destination_library)
            .await?;

        // C2 / FR-066 / FR-071: the merge is decided *at preview time*, by the
        // same `plan_merge` the executor runs. A refusal therefore reaches the
        // user before they confirm anything, and the summary they confirm is
        // the decision that will be carried out rather than a description of
        // one.
        let merge_plans = self
            .plan_destination_merges(&titles, &destination_identities)
            .await?;

        // Classification facts, including the FR-086 blockers.
        // Every per-title fact below is read once for the selection, in bounded
        // chunks, rather than as several round trips per title.
        let selected_ids: Vec<String> = titles.iter().map(|title| title.id.clone()).collect();
        let mut media_files_by_title = self.media_files_by_title(&selected_ids).await?;
        let owners = self.title_ownership_holders().await?;
        let mut active_work = self.active_work_blocking_moves(&titles).await?;
        // A plan depends on nothing but these facts, the destination-side facts
        // fed in below, the folder walks, and the configuration read below, so
        // it can be held for its confirmation.
        let mut facts_payload = digest_root_move_catalog_facts(
            &selection,
            &request.destination,
            mode,
            &titles,
            &libraries,
            &destination_library,
            &media_files_by_title,
            &owners,
            &active_work,
        );
        // What a transfer read of the destination library and of the crossing
        // titles' associations. Detection is a pure function of the selected
        // titles (digested above) and the destination candidates, so its
        // outcome stands for every candidate fact the plan consumes; the merge
        // plans likewise stand for the snapshots `plan_merge` read. All three
        // are empty for a same-library root move.
        facts_payload.feed_json(&destination_identities);
        facts_payload.feed_json(&association_facts);
        facts_payload.feed_json(&merge_plans);
        let mut facts = Vec::with_capacity(titles.len());
        for title in &titles {
            let media_files = media_files_by_title.entry(title.id.clone()).or_default();
            let library_name = libraries
                .get(&title.library_id)
                .map_or_default(|library| library.name.clone());
            let owner = owners.get(&title.id).cloned();

            let mut fact = TitleClassificationFacts::new(
                title.id.clone(),
                title.facet.clone(),
                title.library_id.clone(),
                title.root_folder_id.clone(),
            )
            .with_name(title.name.clone())
            .with_library_name(library_name)
            .with_tags(title.legacy_tag_bag())
            .with_associations(
                association_facts
                    .get(&title.id)
                    .copied()
                    .unwrap_or_default(),
            )
            .with_monitored(title.monitored)
            .with_tracked_files(media_files.len() as i64)
            .with_folder_path(
                title
                    .folder_path
                    .as_deref()
                    .map(str::trim)
                    .filter(|path| !path.is_empty())
                    .map(str::to_string),
            );
            if let Some(detail) = active_work.remove(&title.id) {
                fact = fact.with_active_work(detail);
            }
            if let Some(operation_id) = owner {
                fact = fact.with_owned_by_operation(operation_id);
            }
            if let Some(outcome) = destination_identities.get(&title.id) {
                fact = fact.with_destination_identity(outcome.clone());
            }
            // FR-066: the merge engine refused, so the title needs the user
            // before the job can start — with the blocking records named, not
            // just a count.
            if let Some(plan) = merge_plans.get(&title.id)
                && let Some(reason) = plan.summary.blocked_reason()
            {
                fact = fact.with_unresolved_reason(
                    crate::location::classify::reason_codes::TitleLocationReason::MergeRecordsUnmapped.code(),
                    format!(
                        "\"{}\" cannot merge into {}: {reason}",
                        title.name, plan.destination_title_id
                    ),
                );
            }
            facts.push(fact);
        }

        let mut classification =
            classify_selection(&facts, &request.destination, Some(&destination_facts));
        // Draft building below can downgrade a classified title to
        // needs-resolution (a vanished source folder, a destination root with no
        // path). The downgrades are applied to the classification once the
        // drafts are in, so its groups and its counts both follow the drafts:
        // the preview must neither claim a moving title it produced no work for
        // nor count a blocked title it does not list for the user to deselect.
        let mut downgrades: Vec<(String, reason_codes::TitleLocationReason, String)> = Vec::new();

        // The destination titles this selection merges into, read once. Their
        // folders are where the merging titles' files land (FR-063: the
        // destination's naming wins, and it already owns a folder).
        let merge_destination_titles = self
            .merge_destination_titles(&destination_identities)
            .await?;

        // Folder-naming policy for the destination library's facet (FR-013).
        let folder_template = self
            .title_folder_template_for(&destination_library.facet)
            .await?;
        let depth = self.resolve_verification_depth().await;
        let probe = SystemVolumeProbe;
        let all_root_paths = self.all_library_root_paths().await?;

        // The destination titles a merge lands in: their folder and root place
        // the merged files, and their names feed the folder naming.
        facts_payload.feed_json(&merge_destination_titles);
        // Mapping files that were moved by hand into a merge target also reads
        // the files that target already tracks.
        if mode == LocationExecutionMode::UserMovedFiles && !merge_destination_titles.is_empty() {
            let merge_target_ids: Vec<String> = merge_destination_titles.keys().cloned().collect();
            feed_media_files(
                &mut facts_payload,
                &self.media_files_by_title(&merge_target_ids).await?,
            );
        }
        facts_payload.feed(&folder_template);
        facts_payload.feed(&format!("{depth:?}"));
        facts_payload.feed_json(&all_root_paths);
        let facts_digest = facts_payload.finish();

        // The confirmation's cache decision, logged once per confirmation.
        let cache_miss = match confirming {
            None => None,
            Some(fingerprint) => match self
                .runtime
                .library
                .location_plan_cache
                .take(&actor.id, &fingerprint.0)
            {
                None => Some("no_cached_plan"),
                Some(cached) if cached.mode != mode => Some("mode_changed"),
                Some(cached) if cached.facts_digest != facts_digest => Some("facts_changed"),
                Some(cached) => {
                    let mut planning = cached.planning;
                    planning.planned.plan.free_space = match cached.free_space {
                        Some(inputs) => self.root_move_free_space(inputs, probe).await,
                        None => FreeSpaceEstimate::unknown(),
                    };
                    tracing::info!(
                        cache = "hit",
                        actor_id = %actor.id,
                        title_count = titles.len(),
                        elapsed_ms = planning_started.elapsed().as_millis() as u64,
                        "location root move confirmation reused the previewed plan"
                    );
                    return Ok(planning);
                }
            },
        };

        let mut drafts = Vec::with_capacity(titles.len());
        let mut moved_bytes = 0_u64;
        let mut a_source_path: Option<PathBuf> = None;
        let mut a_destination_path: Option<PathBuf> = None;
        let mut source_root_for_recycle: Option<String> = None;

        let context = RootMoveDraftContext {
            classification: &classification,
            libraries: &libraries,
            destination_library: &destination_library,
            merge_plans: &merge_plans,
            merge_destination_titles: &merge_destination_titles,
            folder_template: &folder_template,
            media_files_by_title: &media_files_by_title,
            all_root_paths: &all_root_paths,
            mode,
        };
        // The folder walks, stats, and hashes behind each draft are the
        // preview's cost, and on a network mount they are latency, not
        // bandwidth: a bounded fan-out overlaps them. `buffered` hands the
        // outcomes back in selection order, so the drafts, the counts, and the
        // "first title that moves bytes" anchors below read exactly as the
        // sequential loop did.
        // (The futures are collected first rather than mapped lazily so no
        // closure returning a borrowing future lives across an await: the
        // `Send` bound on the GraphQL resolvers cannot express the lifetime
        // such a closure would need.)
        let pending: Vec<_> = titles
            .iter()
            .map(|title| self.root_move_title_draft(context, title))
            .collect();
        let mut outcomes = stream::iter(pending).buffered(LOCATION_PREVIEW_TITLE_CONCURRENCY);
        while let Some(outcome) = outcomes.next().await {
            let outcome = outcome?;
            if let Some(reason_code) = outcome.downgraded {
                downgrades.push((
                    outcome.draft.title_id.clone(),
                    reason_code,
                    outcome.draft.blocked_reason.clone().unwrap_or_default(),
                ));
            }
            moved_bytes = moved_bytes.saturating_add(outcome.moved_bytes);
            if a_source_path.is_none() {
                a_source_path = outcome.anchor_source;
            }
            if a_destination_path.is_none() {
                a_destination_path = outcome.anchor_destination;
            }
            if source_root_for_recycle.is_none() {
                source_root_for_recycle = outcome.recycle_source_root;
            }
            drafts.push(outcome.draft);
        }
        drop(outcomes);
        for (title_id, reason_code, reason) in downgrades {
            classification.downgrade_to_needs_resolution(&title_id, reason_code, reason);
        }

        // FR-080: free space, including the recycle-copy cost when the bin is on
        // another volume.
        let free_space_inputs = match (a_source_path, a_destination_path) {
            (Some(source_path), Some(destination_path)) => Some(RootMoveFreeSpaceInputs {
                source_path,
                destination_path,
                moved_bytes,
                recycle_source_root: source_root_for_recycle,
            }),
            _ => None,
        };
        let free_space = match free_space_inputs.clone() {
            Some(inputs) => self.root_move_free_space(inputs, probe).await,
            None => FreeSpaceEstimate::unknown(),
        };

        let case_rule = PathCaseRule::platform_default();
        let source_library_id = {
            let mut ids: Vec<&str> = titles
                .iter()
                .map(|title| title.library_id.as_str())
                .collect();
            ids.sort_unstable();
            ids.dedup();
            match ids.as_slice() {
                [only] => Some((*only).to_string()),
                _ => None,
            }
        };
        let source_root_id = {
            let mut ids: Vec<&str> = titles
                .iter()
                .map(|title| title.root_folder_id.as_str())
                .collect();
            ids.sort_unstable();
            ids.dedup();
            match ids.as_slice() {
                [only] => Some((*only).to_string()),
                _ => None,
            }
        };
        let mut library_names = libraries
            .iter()
            .map(|(library_id, library)| (library_id.clone(), library.name.clone()))
            .collect::<BTreeMap<_, _>>();
        library_names.insert(
            destination_library.id.clone(),
            destination_library.name.clone(),
        );

        let planned = build_root_move_plan(&RootMovePlanRequest {
            source_library_id,
            destination_library_id: Some(destination_library.id.clone()),
            library_names,
            source_root_id,
            destination_root_id: request.destination.root_id.clone(),
            selection,
            titles: drafts,
            mode,
            classification: classification.counts,
            verification_depth: depth,
            free_space,
            case_rule,
            naming: CollisionNaming::from_source_library(source_library_label(&libraries)),
        })
        .map_err(super::preview::unconfirmable_plan)?;

        let planning = RootMovePlanning {
            planned,
            classification,
        };
        if let Some(reason) = cache_miss {
            tracing::info!(
                cache = "miss",
                reason,
                actor_id = %actor.id,
                title_count = titles.len(),
                elapsed_ms = planning_started.elapsed().as_millis() as u64,
                "location root move confirmation planned again"
            );
        }
        if confirming.is_none() {
            self.runtime.library.location_plan_cache.store(
                &actor.id,
                &planning.planned.plan.fingerprint.0,
                CachedRootMovePlan {
                    facts_digest,
                    mode,
                    planning: planning.clone(),
                    free_space: free_space_inputs,
                },
            );
        }
        Ok(planning)
    }

    /// FR-080's estimate for a root move: the destination must hold the moved
    /// bytes, plus the recycle copy when the bin is on another volume.
    async fn root_move_free_space(
        &self,
        inputs: RootMoveFreeSpaceInputs,
        probe: SystemVolumeProbe,
    ) -> FreeSpaceEstimate {
        let recycle_config = self
            .recycle_bin_config_for_media_root(inputs.recycle_source_root.as_deref())
            .await;
        estimate_free_space_off_runtime(
            FreeSpaceRequest {
                source_path: inputs.source_path,
                destination_path: inputs.destination_path,
                moved_bytes: inputs.moved_bytes,
                recycled_bytes: inputs.moved_bytes,
                recycle_base_path: recycle_config
                    .enabled
                    .then(|| recycle_config.base_path.clone()),
            },
            probe,
        )
        .await
    }

    /// Destination-title detection for the selected titles that are crossing
    /// into `destination_library_id` (FR-055).
    ///
    /// # One read, not one per title
    ///
    /// The destination library's titles are read **once** and answered against
    /// for every crossing title, which is what
    /// [`detect_destination_titles`] is shaped for. Asking
    /// `find_by_external_id_in_library_and_facet` per identity would be one
    /// query per `(title, identity)` pair and would still not see the
    /// same-name-without-identity case, which needs the destination's title
    /// text. A selection with no crossing title pays nothing at all: the usual
    /// US2 root move never reaches the read.
    ///
    /// The candidate read is deliberately unfiltered by facet. The
    /// series-anime crossover is a legitimate transfer (FR-057) and a movie-kind
    /// title may live in an episodic library (FR-061), so filtering the
    /// candidates by the source facet would hide exactly the matches that
    /// matter. `detect_destination_titles` applies the compatibility rule
    /// itself, on facts it can see.
    ///
    /// # Redirects
    ///
    /// No redirect edges are supplied. Scryer keeps no redirect ledger: SMG
    /// publishes `from_id → to_id` pairs on a metadata fetch and hydration
    /// rewrites the stored id in place, so the edges exist only for as long as
    /// the fetch that carried them. A preview must not reach the metadata
    /// gateway — it would make an interactive, cached, re-derived-on-confirm
    /// operation depend on a network round-trip — so detection compares the
    /// stored ids on both sides. The consequence is bounded and one-directional:
    /// when a redirect was published and only one side has been hydrated since,
    /// a merge that *could* have been offered is not, and the title transfers
    /// instead. That is a missed merge, never a wrong one.
    /// One title's draft for [`Self::plan_root_move`]: the paths it moves
    /// between, the facts read from its folders, and the selection-wide state
    /// it contributes, which the caller applies in selection order.
    ///
    /// Runs under [`LOCATION_PREVIEW_TITLE_CONCURRENCY`] at a time. Everything
    /// it reads was gathered once before the titles were fanned out; the
    /// per-title cost is the folder walks, stats, and hashes behind
    /// [`Self::title_move_facts`], which on a network mount is the preview.
    async fn root_move_title_draft(
        &self,
        context: RootMoveDraftContext<'_>,
        title: &Title,
    ) -> AppResult<RootMoveTitleOutcome> {
        let RootMoveDraftContext {
            classification,
            libraries,
            destination_library,
            merge_plans,
            merge_destination_titles,
            folder_template,
            media_files_by_title,
            all_root_paths,
            mode,
        } = context;
        let mut downgraded = None;
        let classified = classification
            .classification_of(&title.id)
            .expect("every selected title is classified");
        let destination_root_path = destination_library
            .roots
            .iter()
            .find(|root| root.id == classified.destination_root_id)
            .map(|root| PathBuf::from(root.path.clone()));
        let source_root_path = libraries
            .get(&title.library_id)
            .and_then(|library| {
                library
                    .roots
                    .iter()
                    .find(|root| root.id == title.root_folder_id)
            })
            .map(|root| PathBuf::from(root.path.clone()));
        let source_folder_path = title
            .folder_path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(stored_path_to_path_buf);

        let mut draft = RootMoveTitleDraft {
            title_id: title.id.clone(),
            title_name: title.name.clone(),
            class: classified.class,
            source_library_id: title.library_id.clone(),
            source_root_id: title.root_folder_id.clone(),
            source_root_path: source_root_path.clone(),
            source_folder_path: source_folder_path.clone(),
            destination_library_id: classified.destination_library_id.clone(),
            destination_root_id: classified.destination_root_id.clone(),
            destination_root_path: destination_root_path.clone(),
            destination_folder_path: None,
            files: Vec::new(),
            source_directories: Vec::new(),
            same_volume: None,
            hardlinks: Vec::new(),
            destination_entries: Vec::new(),
            blocked_reason: classified.reason.clone(),
            destination_identity: classified.destination_identity.clone(),
            facet_conversion: classified.facet_conversion.clone(),
            associations: classified.associations,
            merge_summary: merge_plans.get(&title.id).map(|plan| plan.summary.clone()),
        };

        let manual_folder_mapping = mode == LocationExecutionMode::UserMovedFiles
            && classified.class == TitleLocationClass::CatalogOnly
            && source_folder_path.is_some();
        if !classified.class.moves_files() && !manual_folder_mapping {
            return Ok(RootMoveTitleOutcome::settled(draft, downgraded));
        }

        // Before anything walks or maps the source folder: a folder that is a
        // root, holds one, or is outside the library is not this title's.
        if let Some(reason) =
            source_folder_refusal(title, libraries.get(&title.library_id), all_root_paths)
        {
            downgraded = Some(reason_codes::TitleLocationReason::SourceFolderNotATitleFolder);
            draft.class = TitleLocationClass::NeedsResolution;
            draft.blocked_reason = Some(reason);
            return Ok(RootMoveTitleOutcome::settled(draft, downgraded));
        }

        let Some(destination_root_path) = destination_root_path else {
            downgraded = Some(reason_codes::TitleLocationReason::DestinationRootUnconfigured);
            draft.class = TitleLocationClass::NeedsResolution;
            draft.blocked_reason = Some(format!(
                "destination root {} has no configured path",
                classified.destination_root_id
            ));
            return Ok(RootMoveTitleOutcome::settled(draft, downgraded));
        };

        // FR-013 for a transfer, FR-063 for a merge.
        //
        // A merge has no destination folder of its own to calculate: the
        // destination title already owns one, and the merged content is
        // that title's content from the moment Groups 1–5 commit. Sending
        // the files anywhere else would leave the surviving title owning a
        // folder that holds half of its media. Routing them into the
        // destination's folder is also what makes FR-073 work here for
        // free: the collision engine reads that folder's entries, and two
        // copies of the same episode dedup against each other instead of
        // landing side by side.
        let merge_destination = classified
            .merge_target_title_id()
            .and_then(|id| merge_destination_titles.get(id));

        // The merged files are routed into the destination title's recorded
        // folder, so that record has to be a title folder too.
        if let Some(destination_title) = merge_destination
            && source_folder_refusal(destination_title, Some(destination_library), all_root_paths)
                .is_some()
        {
            downgraded = Some(reason_codes::TitleLocationReason::SourceFolderNotATitleFolder);
            draft.class = TitleLocationClass::NeedsResolution;
            draft.blocked_reason = Some(format!(
                "the recorded folder for \"{}\", the title being merged into, is not a title \
                 folder; correct that title's folder before merging into it",
                destination_title.name
            ));
            return Ok(RootMoveTitleOutcome::settled(draft, downgraded));
        }

        // A merge also lands on the *destination title's* root, not on the
        // one the request named, when the two differ. FR-063 gives the
        // destination its placement along with everything else, and a
        // checkpoint recording a root that does not contain the folder
        // would be an audit trail nobody can follow.
        let (destination_root_id, destination_root_path) = match merge_destination {
            Some(destination_title)
                if destination_title.root_folder_id != classified.destination_root_id =>
            {
                match destination_library
                    .roots
                    .iter()
                    .find(|root| root.id == destination_title.root_folder_id)
                {
                    Some(root) => (
                        destination_title.root_folder_id.clone(),
                        PathBuf::from(root.path.clone()),
                    ),
                    None => (
                        classified.destination_root_id.clone(),
                        destination_root_path,
                    ),
                }
            }
            _ => (
                classified.destination_root_id.clone(),
                destination_root_path,
            ),
        };
        draft.destination_root_id = destination_root_id;
        draft.destination_root_path = Some(destination_root_path.clone());

        let naming_title = self
            .title_for_naming(merge_destination.unwrap_or(title))
            .await;
        if (merge_destination.is_none()
            || naming_title
                .folder_path
                .as_deref()
                .is_none_or(|path| path.trim().is_empty()))
            && let Err(error) = crate::library::rename::validate_title_folder_rendering(
                &naming_title,
                folder_template,
            )
        {
            draft.class = TitleLocationClass::NeedsResolution;
            draft.blocked_reason = Some(error.to_string());
            return Ok(RootMoveTitleOutcome::settled(
                draft,
                Some(reason_codes::TitleLocationReason::InvalidTitleFolderTemplate),
            ));
        }
        let destination_folder = match merge_destination {
            Some(_) => {
                merge_destination_folder(&naming_title, &destination_root_path, folder_template)
            }
            None => crate::library::rename::configured_title_folder_path(
                &destination_root_path.to_string_lossy(),
                &naming_title,
                folder_template,
                title.year,
            ),
        };
        // US3: nothing is planned to move, because it already did. The
        // destination folder is resolved against what is actually on disk,
        // the tracked media is accounted for against it (FR-050/051), and
        // none of the collision, hardlink, or free-space machinery applies —
        // no bytes are written.
        if mode == LocationExecutionMode::UserMovedFiles {
            draft.destination_folder_path = Some(destination_folder.clone());
            let mut mapped_paths = std::collections::BTreeSet::new();
            if let Some(destination_title) = merge_destination {
                for media in self
                    .services
                    .library
                    .media_files
                    .list_media_file_summaries_for_title(&destination_title.id)
                    .await?
                {
                    mapped_paths.insert(
                        PathCaseRule::platform_default()
                            .fold(&media.file_path)
                            .into_owned(),
                    );
                }
            }
            for media in media_files_by_title.get(&title.id).into_iter().flatten() {
                let path = stored_path_to_path_buf(&media.file_path);
                let relative = source_folder_path
                    .as_ref()
                    .and_then(|folder| path.strip_prefix(folder).ok());
                let Some(relative) = relative else {
                    return Err(AppError::validation_refused(
                        crate::LocationReason::CatalogCannotMapFileOutsideRecordedFolder,
                        format!(
                            "The catalog cannot map a file outside the recorded folder for {}. Correct its folder mapping first.",
                            title.name
                        ),
                    ));
                };
                if relative.is_empty()
                    || relative
                        .components()
                        .any(|component| !matches!(component, std::path::Component::Normal(_)))
                {
                    return Err(AppError::validation_refused(
                        crate::LocationReason::CatalogPathAmbiguous,
                        format!(
                            "The catalog path for {} is ambiguous. Correct its folder mapping before moving it.",
                            title.name
                        ),
                    ));
                }
                let mapped = path_to_stored_string(destination_folder.join(relative));
                if !mapped_paths.insert(PathCaseRule::platform_default().fold(&mapped).into_owned())
                {
                    return Err(AppError::validation_refused(
                        crate::LocationReason::MoreOneCatalogRecordWouldPoint,
                        format!(
                            "More than one catalog record would point at {mapped}. Resolve that catalog conflict before confirming the manual move."
                        ),
                    ));
                }
                draft.files.push(SourceFile {
                    media_file_id: Some(media.id.clone()),
                    relative_path: Some(relative.to_path_buf()),
                    path,
                    size_bytes: media.size_bytes.max(0) as u64,
                    sampled_proof: None,
                    source_content: super::model::KnownSourceContent::from_media_file(media),
                });
            }
            return Ok(RootMoveTitleOutcome::settled(draft, downgraded));
        }
        draft.destination_folder_path = Some(destination_folder.clone());

        let media_files = media_files_by_title
            .get(&title.id)
            .cloned()
            .unwrap_or_default();
        // A source folder that cannot be walked - vanished, unreadable - is
        // that title's problem, not the preview's: erroring here would hide
        // the whole plan behind an opaque failure, and the vanished-folder
        // case is exactly the user who should be offered "Files are already
        // there" (US3). Degrade to a blocked title the preview can name.
        let facts = match self
            .title_move_facts(
                source_folder_path.as_deref(),
                &media_files,
                Some(&destination_folder),
            )
            .await
        {
            Ok(facts) => facts,
            Err(error) => {
                downgraded = Some(reason_codes::TitleLocationReason::SourceFolderUnreadable);
                draft.class = TitleLocationClass::NeedsResolution;
                draft.blocked_reason = Some(format!(
                    "the source folder for \"{}\" could not be read ({}); if its files \
                     were moved by hand, use \"Files are already there\"",
                    title.name, error
                ));
                return Ok(RootMoveTitleOutcome::settled(draft, downgraded));
            }
        };
        draft.files = facts.files;
        draft.source_directories = facts.source_directories;
        draft.hardlinks = facts.hardlinks;
        draft.destination_entries = facts.destination_entries;

        draft.same_volume = match source_folder_path.as_deref() {
            Some(folder) => Some(same_filesystem(folder, &destination_folder).await),
            None => None,
        };
        let moved_bytes = if draft.same_volume == Some(true) {
            0
        } else {
            draft
                .files
                .iter()
                .fold(0_u64, |total, file| total.saturating_add(file.size_bytes))
        };
        Ok(RootMoveTitleOutcome {
            moved_bytes,
            anchor_source: source_folder_path.clone().or(source_root_path.clone()),
            anchor_destination: Some(destination_root_path.clone()),
            recycle_source_root: source_root_path
                .as_deref()
                .map(|path| path.to_string_lossy().to_string()),
            ..RootMoveTitleOutcome::settled(draft, downgraded)
        })
    }

    /// Refuses a title move whose destination holds a title whose facet cannot
    /// be read. No title read returns it, so a transfer would not see that it
    /// is the title being moved and would leave a duplicate beside it. A move
    /// inside one library answers for its destination root only.
    async fn refuse_unreadable_titles_at_destination(
        &self,
        titles: &[Title],
        library_id: &str,
        root_id: Option<&str>,
    ) -> AppResult<()> {
        let crosses = titles.iter().any(|title| title.library_id != library_id);
        if !crosses && root_id.is_none() {
            return Ok(());
        }
        let held = self
            .services
            .catalog
            .libraries
            .unreadable_title_counts_by_root(library_id)
            .await?
            .into_iter()
            .filter(|(held_root_id, _)| crosses || root_id == Some(held_root_id.as_str()))
            .map(|(_, count)| count)
            .sum::<i64>();
        if held == 0 {
            return Ok(());
        }
        Err(AppError::validation_refused(
            crate::error_reasons::location::HeldDestinationReason::UnreadableTitles,
            format!(
                "{held} title(s) at the destination have a media type this version of Scryer cannot read, so titles cannot be moved there"
            ),
        ))
    }

    async fn detect_destination_titles_for(
        &self,
        titles: &[Title],
        destination_library_id: &str,
    ) -> AppResult<BTreeMap<String, DestinationIdentityOutcome>> {
        let sources: Vec<SourceTitleIdentity> = titles
            .iter()
            .filter(|title| title.library_id != destination_library_id)
            .map(|title| {
                SourceTitleIdentity::new(title.id.clone(), title.facet.clone())
                    .with_name(title.name.clone())
                    .with_external_ids(&title.external_ids)
            })
            .collect();
        if sources.is_empty() {
            return Ok(BTreeMap::new());
        }

        let candidates: Vec<DestinationTitleCandidate> = self
            .services
            .catalog
            .titles
            .list_for_libraries(None, &[destination_library_id.to_string()], None)
            .await?
            .into_iter()
            .map(|title| {
                DestinationTitleCandidate::new(title.id, title.facet)
                    .with_name(title.name)
                    .with_external_ids(&title.external_ids)
            })
            .collect();

        Ok(detect_destination_titles(
            &sources,
            &candidates,
            &IdentityRedirects::new(),
        ))
    }

    /// Plan every merge this selection would perform, at preview time
    /// (C2, FR-066, FR-071).
    ///
    /// # Why this is a preview-time read and not an execution-time one
    ///
    /// [`plan_merge`] is a pure function over a Group 0 snapshot, and it is the
    /// *only* thing that decides whether a merge can run at all. Deferring it
    /// to the title checkpoint would mean the user confirms a plan whose
    /// central question — "can these two titles actually be folded together?" —
    /// has not been asked yet, and an FR-066 refusal would arrive as a failed
    /// title halfway through a move instead of as a blocked row in the preview.
    ///
    /// `current_operation_id` is deliberately `None` here: no operation exists
    /// during a preview, and a *second* operation holding the source title is
    /// exactly the OQ7 hazard the snapshot is asked to report.
    async fn plan_destination_merges(
        &self,
        titles: &[Title],
        identities: &BTreeMap<String, DestinationIdentityOutcome>,
    ) -> AppResult<BTreeMap<String, MergePlan>> {
        let mut plans = BTreeMap::new();
        for title in titles {
            let Some(destination_title_id) = identities
                .get(&title.id)
                .and_then(DestinationIdentityOutcome::merge_target)
            else {
                continue;
            };
            let snapshot = self
                .services
                .library
                .title_merges
                .load_merge_snapshot(&title.id, destination_title_id, None)
                .await?;
            plans.insert(title.id.clone(), plan_merge(&snapshot));
        }
        Ok(plans)
    }

    /// The destination titles a selection merges into, keyed by their id.
    async fn merge_destination_titles(
        &self,
        identities: &BTreeMap<String, DestinationIdentityOutcome>,
    ) -> AppResult<BTreeMap<String, Title>> {
        let mut destinations: BTreeMap<String, Title> = BTreeMap::new();
        for outcome in identities.values() {
            let Some(destination_title_id) = outcome.merge_target() else {
                continue;
            };
            if destinations.contains_key(destination_title_id) {
                continue;
            }
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(destination_title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::LocationReason::DestinationTitleNotFound,
                        format!("destination title {destination_title_id}"),
                    )
                })?;
            destinations.insert(destination_title_id.to_string(), title);
        }
        Ok(destinations)
    }

    /// The filesystem facts one title's draft needs, gathered once.
    ///
    /// Every workflow that moves a title asks the same four questions of the
    /// same two paths — what is under the source folder, which of those files
    /// share an inode (FR-085), what the destination folder already holds
    /// (FR-072–075), and which same-named pairs the quick check can already
    /// tell apart (FR-073). Only the destination folder differs, and each caller has already
    /// decided that: the naming policy for a move (FR-013), FR-025/FR-026 for a
    /// root-scoped operation.
    pub(super) async fn title_move_facts(
        &self,
        source_folder: Option<&Path>,
        media_files: &[crate::TitleMediaFile],
        destination_folder: Option<&Path>,
    ) -> AppResult<TitleMoveFacts> {
        let (mut files, source_directories) =
            collect_source_files(source_folder, media_files).await?;
        let hardlinks =
            detect_hardlinks(files.iter().map(|file| file.path.clone()).collect()).await?;
        let mut destination_entries = match destination_folder {
            Some(folder) => read_destination_entries(folder).await?,
            None => Vec::new(),
        };
        // The preview's quick check (FR-073): identity itself is the
        // transfer's call, made in full while both copies exist.
        quick_check_name_collisions(&mut files, &mut destination_entries).await;
        Ok(TitleMoveFacts {
            files,
            source_directories,
            hardlinks,
            destination_entries,
        })
    }

    /// Series-movie links, collections, and episodes for the titles that cross
    /// a library boundary (FR-060–FR-062).
    ///
    /// # Why these three and nothing else
    ///
    /// The schema decides the scope. `series_movie_links.series_title_id`,
    /// `collections.title_id`, and `episodes.title_id`/`collection_id` are keyed
    /// on ids the transfer does not reissue, and none of the three tables has a
    /// library or root column — so a transfer preserves all of it with no
    /// rewrite at all. What the preview needs is therefore a *count*, to say how
    /// much rides along, not a mapping.
    ///
    /// The movie entity at the far end of a link is shared metadata
    /// (`movie_entities` has no owning title and no library), so a linked movie
    /// cannot be orphaned by moving the series that references it — which is why
    /// FR-060's disposition is "move together" rather than a user choice.
    ///
    /// Reads are scoped to crossing episodic titles, and the episode count only
    /// to titles whose facet actually converts, because that is the only case
    /// where the collection statement is emitted.
    async fn transfer_association_facts(
        &self,
        titles: &[Title],
        destination_library: &scryer_domain::Library,
    ) -> AppResult<BTreeMap<String, TitleAssociationFacts>> {
        let crossing: Vec<String> = titles
            .iter()
            .filter(|title| {
                title.library_id != destination_library.id
                    && crate::facet_definition(&title.facet).has_episodes
            })
            .map(|title| title.id.clone())
            .collect();
        if crossing.is_empty() {
            return Ok(BTreeMap::new());
        }

        let mut facts: BTreeMap<String, TitleAssociationFacts> = crossing
            .iter()
            .map(|title_id| (title_id.clone(), TitleAssociationFacts::default()))
            .collect();

        let collections = self
            .services
            .catalog
            .shows
            .list_collections_for_titles(&crossing)
            .await?;
        for (title_id, rows) in collections {
            if let Some(entry) = facts.get_mut(&title_id) {
                entry.collections = rows.len() as i64;
            }
        }

        for link in self
            .services
            .catalog
            .shows
            .list_series_movie_links_for_titles(&crossing)
            .await?
        {
            if let Some(entry) = facts.get_mut(&link.series_title_id) {
                entry.series_movie_links += 1;
            }
        }

        for title in titles
            .iter()
            .filter(|title| converts_facet(&title.facet, &destination_library.facet))
        {
            if let Some(entry) = facts.get_mut(&title.id) {
                entry.episodes = self
                    .services
                    .catalog
                    .shows
                    .list_episodes_for_title(&title.id)
                    .await?
                    .len() as i64;
            }
        }

        Ok(facts)
    }

    /// The destination library's active folder-naming policy (FR-013).
    pub(super) async fn title_folder_template_for(&self, facet: &MediaFacet) -> AppResult<String> {
        let raw = self
            .read_setting_string_value(crate::FOLDER_TEMPLATE_KEY, Some(facet.as_str()))
            .await?;
        Ok(crate::normalize_title_folder_template_or_default(
            raw,
            crate::facet_definition(facet)
                .settings
                .default_folder_template,
            facet.as_str(),
        ))
    }

    /// The selected titles, in selection order, read in bounded chunks. A
    /// selected id with no row refuses the whole selection, as it always has.
    pub(crate) async fn load_selected_titles(&self, selection: &[String]) -> AppResult<Vec<Title>> {
        let mut by_id: std::collections::HashMap<String, Title> =
            std::collections::HashMap::with_capacity(selection.len());
        for chunk in selection.chunks(LOCATION_PLAN_READ_CHUNK) {
            for title in self.services.catalog.titles.get_by_ids(chunk).await? {
                by_id.insert(title.id.clone(), title);
            }
        }
        selection
            .iter()
            .map(|title_id| {
                by_id.remove(title_id).ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {title_id}"),
                    )
                })
            })
            .collect()
    }

    /// Live media files for each title, read in bounded chunks. Every
    /// requested title has an entry, empty when it tracks no files.
    pub(crate) async fn media_files_by_title(
        &self,
        title_ids: &[String],
    ) -> AppResult<BTreeMap<String, Vec<crate::TitleMediaFile>>> {
        let mut by_title: BTreeMap<String, Vec<crate::TitleMediaFile>> = title_ids
            .iter()
            .map(|title_id| (title_id.clone(), Vec::new()))
            .collect();
        for chunk in title_ids.chunks(LOCATION_PLAN_READ_CHUNK) {
            for file in self
                .services
                .library
                .media_files
                .list_media_files_for_titles(chunk)
                .await?
            {
                if let Some(files) = by_title.get_mut(&file.title_id) {
                    files.push(file);
                }
            }
        }
        Ok(by_title)
    }

    /// The operation holding each currently owned title, from one read of the
    /// open claims rather than one holder lookup per title.
    pub(crate) async fn title_ownership_holders(&self) -> AppResult<BTreeMap<String, String>> {
        let mut holders = BTreeMap::new();
        for claim in self
            .services
            .library
            .location_operations
            .list_location_ownership_claims()
            .await?
        {
            if let OwnedEntity::Title(title_id) = claim.entity {
                holders.entry(title_id).or_insert(claim.operation_id);
            }
        }
        Ok(holders)
    }

    /// FR-086: an active download or import on the title blocks it from
    /// entering a move.
    ///
    /// The durable tracked-state ledger is what is consulted, not the download
    /// client: a preview must not depend on a network round-trip, and a
    /// submission Scryer has accepted but not yet bound to a client item is
    /// just as much an in-flight claim as one that is downloading. One the
    /// client never confirms is released by the acquisition failure check
    /// after `UNCONFIRMED_GRAB_RELEASE_GRACE_MINUTES`, which lifts this block.
    pub(crate) async fn active_work_blocking_a_move(
        &self,
        title: &Title,
    ) -> AppResult<Option<String>> {
        Ok(self
            .active_work_blocking_moves(std::slice::from_ref(title))
            .await?
            .remove(&title.id))
    }

    /// `active_work_blocking_a_move` for a whole selection, keyed by title id
    /// (titles with nothing blocking them are absent). The same three ledger
    /// reads, each issued once for the selection instead of once per title.
    pub(crate) async fn active_work_blocking_moves(
        &self,
        titles: &[Title],
    ) -> AppResult<BTreeMap<String, String>> {
        let mut blocked = BTreeMap::new();
        if titles.is_empty() {
            return Ok(blocked);
        }
        let submissions_store = &self.services.workflow.download_submissions;
        let title_ids: Vec<String> = titles.iter().map(|title| title.id.clone()).collect();

        let mut unbound_by_title: BTreeMap<String, usize> = BTreeMap::new();
        for submission in submissions_store
            .list_active_unbound_for_titles(&title_ids)
            .await?
        {
            *unbound_by_title.entry(submission.title_id).or_default() += 1;
        }

        let mut locators_by_title: BTreeMap<String, Vec<crate::contracts::ClientJobLocator>> =
            BTreeMap::new();
        for submission in submissions_store.list_for_titles(&title_ids).await? {
            if unbound_by_title.contains_key(&submission.title_id) {
                continue;
            }
            let locator = crate::contracts::ClientJobLocator::from_submission(&submission);
            let locators = locators_by_title.entry(submission.title_id).or_default();
            // One state lookup per distinct locator, as the per-title query
            // dedupes its own locators.
            if !locators.contains(&locator) {
                locators.push(locator);
            }
        }

        let all_locators: Vec<crate::contracts::ClientJobLocator> =
            locators_by_title.values().flatten().cloned().collect();
        let mut states_by_locator: std::collections::HashMap<
            crate::contracts::ClientJobLocator,
            Vec<String>,
        > = std::collections::HashMap::new();
        if !all_locators.is_empty() {
            for (locator, state) in submissions_store
                .list_identity_tracked_states_for_client_items(&all_locators)
                .await?
            {
                states_by_locator.entry(locator).or_default().push(state);
            }
        }

        for title in titles {
            if let Some(count) = unbound_by_title.get(&title.id) {
                blocked.insert(
                    title.id.clone(),
                    format!(
                        "\"{}\" has {} grab(s) that the download client has not confirmed; Scryer releases unconfirmed grabs after {} minutes, then the move can start",
                        title.name,
                        count,
                        crate::acquisition_workflow::UNCONFIRMED_GRAB_RELEASE_GRACE_MINUTES
                    ),
                );
                continue;
            }
            let Some(locators) = locators_by_title.get(&title.id) else {
                continue;
            };
            let live = locators
                .iter()
                .filter_map(|locator| states_by_locator.get(locator))
                .flatten()
                .filter_map(|state| scryer_domain::TrackedDownloadState::from_str_opt(state))
                .filter(|state| {
                    // The snapshot is deliberately not consulted (see the doc
                    // comment): a submission with no ledger entry is not treated as
                    // live, and the executor's admission check plus the ownership
                    // guard catch anything that starts afterwards.
                    crate::acquisition_workflow::submission_is_queued(Some(*state), false)
                })
                .count();
            if live > 0 {
                blocked.insert(
                    title.id.clone(),
                    format!(
                        "\"{}\" has {live} download(s) or import(s) in flight; the move can start once they finish",
                        title.name
                    ),
                );
            }
        }
        Ok(blocked)
    }
}

/// A label for collision renames: the single source library's name when the
/// selection has one, else a neutral fallback (FR-074).
fn source_library_label(libraries: &BTreeMap<String, scryer_domain::Library>) -> String {
    let mut names: Vec<&str> = libraries
        .values()
        .map(|library| library.name.as_str())
        .collect();
    names.sort_unstable();
    names.dedup();
    match names.as_slice() {
        [only] => (*only).to_string(),
        _ => "another library".to_string(),
    }
}

/// Everything beneath the title's folder, plus the tracked media files that
/// live outside it.
///
/// The walk is what makes companion assets travel with their title (FR-027):
/// the media-file table only knows about tracked media, and a title folder
/// holds subtitles, artwork, NFOs, and trickplay directories that belong to it
/// just as much.
/// One walked directory with the size of every file in it, produced inside the
/// walk's blocking task so the stats never hop through the runtime one by one.
struct StattedListing {
    path: PathBuf,
    files: Vec<(PathBuf, u64)>,
}

pub(super) async fn collect_source_files(
    source_folder: Option<&Path>,
    media_files: &[crate::TitleMediaFile],
) -> AppResult<(Vec<SourceFile>, Vec<PathBuf>)> {
    let media_by_path: BTreeMap<&str, &crate::TitleMediaFile> = media_files
        .iter()
        .map(|file| (file.file_path.as_str(), file))
        .collect();

    let mut files = Vec::new();
    let mut directories = Vec::new();
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    if let Some(folder) = source_folder {
        let folder = folder.to_path_buf();
        // The walk and the per-file `stat` share one blocking task: a title
        // folder on a network mount pays one round trip per file either way,
        // but paying it through a runtime hop per file serializes the title
        // behind the blocking pool's scheduling as well as the mount's latency.
        let walked = tokio::task::spawn_blocking({
            let folder = folder.clone();
            move || -> AppResult<Vec<StattedListing>> {
                let listings = crate::library::filesystem_walk::FilesystemWalker::new()
                    .skip_unreadable_subdirectories()
                    .skip_symlinked_directories()
                    .confine_to_root()
                    .walk(&folder)?;
                Ok(listings
                    .into_iter()
                    .map(|listing| StattedListing {
                        files: listing
                            .files
                            .into_iter()
                            .map(|path| {
                                let reading = Disk::process().fresh_blocking(&path);
                                let size_bytes = reading.size().unwrap_or(0);
                                (path, size_bytes)
                            })
                            .collect(),
                        path: listing.path,
                    })
                    .collect())
            }
        })
        .await
        .map_err(|error| AppError::Repository(format!("source walk task panicked: {error}")))??;

        for listing in walked {
            if listing.path != folder {
                directories.push(listing.path.clone());
            }
            for (path, size_bytes) in listing.files {
                let stored = path_to_stored_string(&path);
                let relative = path
                    .strip_prefix(&folder)
                    .ok()
                    .map(std::path::Path::to_path_buf);
                let tracked = media_by_path.get(stored.as_str()).copied();
                seen.insert(stored.clone());
                files.push(SourceFile {
                    media_file_id: tracked.map(|file| file.id.clone()),
                    // Sampled later, and only for a name that collides.
                    sampled_proof: None,
                    path,
                    relative_path: relative,
                    size_bytes,
                    source_content: tracked
                        .and_then(super::model::KnownSourceContent::from_media_file),
                });
            }
        }
    }

    // Tracked media the walk did not see: outside the folder, or the folder is
    // unknown. Leaving it behind would strand a catalog row on the old root.
    let unseen: Vec<&crate::TitleMediaFile> = media_files
        .iter()
        .filter(|media_file| !seen.contains(&media_file.file_path))
        .collect();
    if !unseen.is_empty() {
        let paths: Vec<PathBuf> = unseen
            .iter()
            .map(|media_file| stored_path_to_path_buf(&media_file.file_path))
            .collect();
        let sizes = tokio::task::spawn_blocking(move || {
            paths
                .into_iter()
                .map(|path| {
                    let size_bytes = Disk::process().fresh_blocking(&path).size();
                    (path, size_bytes)
                })
                .collect::<Vec<_>>()
        })
        .await
        .map_err(|error| AppError::Repository(format!("source stat task panicked: {error}")))?;
        for (media_file, (path, size_bytes)) in unseen.into_iter().zip(sizes) {
            files.push(SourceFile {
                media_file_id: Some(media_file.id.clone()),
                sampled_proof: None,
                path,
                relative_path: None,
                size_bytes: size_bytes.unwrap_or_else(|| media_file.size_bytes.max(0) as u64),
                source_content: super::model::KnownSourceContent::from_media_file(media_file),
            });
        }
    }

    files.sort_by(|left, right| left.path.cmp(&right.path));
    directories.sort();
    directories.dedup();
    Ok((files, directories))
}

/// What already sits in the destination folder, for the collision planner
/// (FR-072–075). An absent folder simply has nothing in it. Entries carry
/// their size only; a sampled proof is read afterwards for the names that
/// collide ([`quick_check_name_collisions`]).
pub(super) async fn read_destination_entries(
    destination_folder: &Path,
) -> AppResult<Vec<DestinationItem>> {
    let destination_folder = destination_folder.to_path_buf();
    // One blocking task for the listing and every `stat` in it; the folder is
    // usually absent (a fresh move) or one title deep (a merge).
    tokio::task::spawn_blocking(move || {
        let disk = Disk::process();
        let (mut items, mut pending) = (Vec::new(), vec![destination_folder.clone()]);
        while let Some(folder) = pending.pop() {
            // Unreadable folders and entries are skipped.
            let _ = disk.visit_blocking(&folder, |entry| {
                let Ok(entry) = entry else {
                    return ControlFlow::Continue(());
                };
                let reading = disk.fresh_blocking(entry.path());
                if reading.is(EntryKind::Directory) {
                    pending.push(entry.into_path());
                } else if let Some(len) = reading.size() {
                    let name = entry.path().strip_prefix(&destination_folder);
                    let name = name.expect("walked child").to_string_lossy().to_string();
                    let path = path_to_stored_string(entry.path());
                    items.push(
                        DestinationItem::companion(name, len)
                            .with_content(ContentFacts::new(len))
                            .with_path(path),
                    );
                }
                ControlFlow::Continue(())
            });
        }
        items.sort_by(|left, right| left.name.cmp(&right.name));
        items
    })
    .await
    // An empty listing is a positive claim that nothing is there, which the
    // planner takes at face value; a task that died is not that claim.
    .map_err(|error| AppError::Repository(format!("destination listing task failed: {error}")))
}

/// The preview's quick check for every source file that collides by name
/// with a destination entry (FR-072–FR-075): a `stat` on both sides, then the
/// disk service's quick check of the pair when the sizes agree. Nothing is
/// read end to end — a preview is an interactive screen, and identity is the
/// transfer's call, proven at the operator's depth while both copies still
/// exist (FR-073, C4).
///
/// For each colliding pair:
///
/// - the same regular file on both sides (a case-only rename, a hardlink),
///   proven by file numbers, is left unchecked, so it can never read as its
///   own duplicate; a pair they cannot tell apart is checked;
/// - different sizes need no check: the planner rules the pair out on size;
/// - equal sizes get the disk service's check, its answer carried to the
///   planner as one marker per side: the destination's own, which a source
///   the check found the same takes too, and a marker of the source's own
///   otherwise. A pair the check could not settle leaves the source `None`,
///   which the planner reports rather than guessing.
#[allow(clippy::disallowed_methods)] // disk-guard: raw dev/ino same-file check
pub(crate) async fn quick_check_name_collisions(
    files: &mut [SourceFile],
    destination_entries: &mut [DestinationItem],
) {
    let case_rule = PathCaseRule::platform_default();
    // First wins, the way `NameIndex` resolves the same fold, so the entry
    // sampled here is the entry the planner compares against.
    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    for (index, entry) in destination_entries.iter().enumerate() {
        by_name
            .entry(case_rule.fold(&entry.name).into_owned())
            .or_insert(index);
    }
    for (position, file) in files.iter_mut().enumerate() {
        let name = file
            .relative_path
            .as_ref()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_else(|| {
                file.path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            });
        let Some(&index) = by_name.get::<str>(case_rule.fold(&name).as_ref()) else {
            continue;
        };
        let existing = &mut destination_entries[index];
        let Some(stored_destination) = existing.path.as_deref() else {
            continue;
        };
        let destination = stored_path_to_path_buf(stored_destination);
        file.sampled_proof = None;
        // The disk service's read of each name, links not followed: one
        // probe per name, as the std reads it replaces.
        let (Ok(source_read), Ok(destination_read)) = (
            Disk::process().fingerprint(&file.path).await,
            Disk::process().fingerprint(&destination).await,
        ) else {
            continue;
        };
        // One file earns no check: two names for one file are never a
        // duplicate. A pair the file numbers cannot tell apart, or whose
        // names the disk service could not read, is checked like two files:
        // a pair the check cannot settle stays `None` for the planner to report,
        // and the transfer proves the pair in full, one entry refused. A
        // check here never removes anything: a source beside an existing
        // destination is dropped only as `Identical`, which only
        // `compare_existing` sets, and that refuses a pair the reads cannot
        // tell apart unless both names are listed in one folder.
        if super::execution::regular_file_sameness(&source_read, &destination_read)
            == crate::disk::Sameness::Same
        {
            continue;
        }
        // The planner compares the sizes it is handed; a fresh read keeps
        // the destination's honest, and rules the pair out before any read
        // of content.
        let (Some(source_len), Some(destination_len)) = (source_read.len(), destination_read.len())
        else {
            continue;
        };
        existing.content.size_bytes = destination_len;
        if source_len != destination_len {
            continue;
        }
        let destination_marker = format!("destination-{index}");
        match Disk::process()
            .check(
                crate::disk::CheckSide::new(file.path.as_path()),
                crate::disk::CheckSide::new(destination.as_path()),
                crate::disk::Depth::Quick,
            )
            .await
        {
            crate::disk::Check::Same => {
                file.sampled_proof = Some(destination_marker.clone());
                existing.content.sampled_proof = Some(destination_marker);
            }
            crate::disk::Check::Differs => {
                file.sampled_proof = Some(format!("source-{position}"));
                existing
                    .content
                    .sampled_proof
                    .get_or_insert(destination_marker);
            }
            crate::disk::Check::Changed | crate::disk::Check::Unread(_) => {}
        }
    }
}

/// The folder a merging title's content moves into (FR-063).
///
/// The destination title's own folder when it owns one — which is the whole
/// point: its content is already there and stays there. When it owns none (a
/// fileless destination title, which is a perfectly ordinary way to have a
/// wanted-list entry), the destination library's naming policy calculates one
/// from the *destination* title, so the surviving title's folder is named after
/// the surviving title.
fn merge_destination_folder(
    destination_title: &Title,
    destination_root_path: &Path,
    folder_template: &str,
) -> PathBuf {
    destination_title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(stored_path_to_path_buf)
        .unwrap_or_else(|| {
            crate::library::rename::configured_title_folder_path(
                &destination_root_path.to_string_lossy(),
                destination_title,
                folder_template,
                destination_title.year,
            )
        })
}

/// A refused confirmation keeps its prose *and* its code: the client re-previews
/// on a stale plan and unblocks a selection on a blocked one, and it should not
/// have to read a sentence to tell the two apart (FR-016, FR-081).
pub(super) fn confirmation_error(error: PlanConfirmationError) -> AppError {
    let message = match error {
        PlanConfirmationError::Stale => {
            "the preview no longer matches what is on disk or in the catalog; review a fresh preview before confirming"
        }
        PlanConfirmationError::Blocked => {
            "some selected titles still need a decision; resolve or remove them before starting"
        }
        PlanConfirmationError::InsufficientSpace => {
            "the destination does not have enough free space for this move; free space or move fewer titles"
        }
        PlanConfirmationError::TypedConfirmationRequired => {
            "this operation requires typed confirmation"
        }
        PlanConfirmationError::TypedConfirmationMismatch => "the typed confirmation did not match",
    };
    AppError::LocationPlanRefused {
        message: message.to_string(),
        code: error,
    }
}

// ── Catalog adapter ──────────────────────────────────────────────────────────

/// The production [`RootMoveCatalog`]: the real repositories behind the seam the
/// executor path is written against.
struct AppUseCaseRootMoveCatalog {
    app: AppUseCase,
}

#[async_trait::async_trait]
impl RootMoveCatalog for AppUseCaseRootMoveCatalog {
    async fn reconcile_conflict(
        &self,
        operation: &LocationOperation,
        plan: &RootMoveExecutionPlan,
    ) -> AppResult<()> {
        self.app.reconcile_folder_conflict(operation, plan).await
    }
    async fn clean_up_conflict(
        &self,
        operation: &LocationOperation,
        plan: &RootMoveExecutionPlan,
    ) -> AppResult<()> {
        self.app.clean_up_folder_conflict(operation, plan).await
    }
    async fn admit_conflict(
        &self,
        operation: &LocationOperation,
        plan: &RootMoveExecutionPlan,
    ) -> AppResult<()> {
        self.app
            .validate_folder_conflict(plan, Some(&operation.id), operation.verification_depth)
            .await
    }
    async fn has_other_media_at_path(
        &self,
        title_id: &str,
        path: &str,
        excluding_id: &str,
    ) -> AppResult<bool> {
        Ok(self
            .app
            .services
            .library
            .media_files
            .list_media_files_for_title(title_id)
            .await?
            .iter()
            .any(|file| file.id != excluding_id && file.file_path == path))
    }
    async fn media_file_paths_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Option<Vec<(String, String)>>> {
        Ok(Some(
            self.app
                .services
                .library
                .media_files
                .list_media_files_for_title(title_id)
                .await?
                .into_iter()
                .map(|file| (file.id, file.file_path))
                .collect(),
        ))
    }
    async fn set_media_file_paths(&self, paths: &[(String, String)]) -> AppResult<()> {
        self.app
            .services
            .library
            .media_files
            .update_media_file_paths(paths)
            .await
    }
    async fn title_placement(&self, title_id: &str) -> AppResult<Option<TitlePlacementSnapshot>> {
        let Some(title) = self.app.services.catalog.titles.get_by_id(title_id).await? else {
            return Ok(None);
        };
        let media_files = self
            .app
            .services
            .library
            .media_files
            .list_media_file_summaries_for_title(title_id)
            .await?;
        Ok(Some(TitlePlacementSnapshot {
            root_folder_id: title.root_folder_id.clone(),
            library_id: title.library_id.clone(),
            folder_path: title
                .folder_path
                .as_deref()
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(str::to_string),
            media_file_paths: media_files.into_iter().map(|file| file.file_path).collect(),
        }))
    }

    async fn set_media_file_path(&self, media_file_id: &str, stored_path: &str) -> AppResult<()> {
        self.app
            .services
            .library
            .media_files
            .update_media_file_path(media_file_id, stored_path)
            .await
    }

    async fn delete_media_file(&self, media_file_id: &str) -> AppResult<()> {
        match self
            .app
            .services
            .library
            .media_files
            .delete_media_file(media_file_id)
            .await
        {
            Ok(()) => Ok(()),
            // Cleanup is re-entered on resume, so a row that has already gone
            // is a completed removal rather than a failure.
            Err(AppError::NotFound(_) | AppError::NotFoundReason { .. }) => Ok(()),
            Err(error) => Err(error),
        }
    }

    async fn set_media_file_content_hashes(
        &self,
        media_file_id: &str,
        hashes: &crate::location::model::PersistedContentHashes,
    ) -> AppResult<()> {
        if media_file_id.starts_with("conflict-media:") {
            // Anonymous media gets its durable row only after every destination
            // verifies. Reconciliation carries this receipt onto the new row.
            return Ok(());
        }
        self.app
            .services
            .library
            .media_files
            .update_media_file_content_hashes(media_file_id, hashes)
            .await
    }

    async fn set_title_folder_path(&self, title_id: &str, stored_path: &str) -> AppResult<()> {
        self.app
            .services
            .catalog
            .titles
            .assign_title_folders(&[crate::TitleFolderWrite::assign(title_id, stored_path)])
            .await
    }

    async fn check_title_folder_path(&self, title_id: &str, stored_path: &str) -> AppResult<()> {
        self.app
            .services
            .catalog
            .titles
            .check_title_folder_writes(&[crate::TitleFolderWrite::assign(title_id, stored_path)])
            .await
    }

    async fn set_title_root(&self, title_id: &str, root_folder_id: &str) -> AppResult<()> {
        self.app
            .services
            .catalog
            .titles
            .update_metadata(title_id, None, None, None, Some(root_folder_id.to_string()))
            .await
            .map(|_| ())
    }

    async fn set_title_library_and_root(
        &self,
        title_id: &str,
        library_id: &str,
        root_folder_id: &str,
        converted_facet: Option<&MediaFacet>,
        drop_tag_prefixes: &[String],
    ) -> AppResult<()> {
        self.app
            .services
            .catalog
            .titles
            .transfer_to_library(
                title_id,
                library_id,
                root_folder_id,
                converted_facet.cloned(),
                drop_tag_prefixes,
            )
            .await?;
        // A library transfer can convert the facet, and the matcher buckets
        // candidates by facet.
        self.app.invalidate_monitored_title_matcher().await;
        // It also changes the library, and possibly the facet and the profile
        // tag, that the wanted and cutoff views filter and derive from.
        self.app
            .runtime
            .acquisition
            .invalidate_wanted_projection_cache();
        Ok(())
    }
}

// ── Retiring a merged source title ───────────────────────────────────────────

/// The production [`MergedSourceRetirer`]: the merge transaction has already
/// removed the source `titles` row and every cascading dependent, so what is
/// left is the *logical* cleanup the ordinary title delete performs — the rows
/// no foreign key reaches.
///
/// It is the cleanup `delete_title` runs, with the recycle-bin purge off — a
/// merge repoints the source's files, it never removes them, so nothing the
/// source title recycled is the merge's to purge — and with one difference for
/// downloads: the source title's downloads are handed to the destination
/// rather than forgotten, so their seeding cleanup still runs.
///
/// Best effort. A failure here leaves rows referencing a title that no longer
/// exists — exactly what an interrupted title delete leaves — and failing the
/// title over one would undo a committed merge's checkpoint for no gain.
struct AppUseCaseMergedSourceRetirer {
    app: AppUseCase,
}

#[async_trait::async_trait]
impl MergedSourceRetirer for AppUseCaseMergedSourceRetirer {
    async fn retire_merged_source(&self, request: MergedSourceRetirement) -> AppResult<()> {
        // The merge transaction removed the source `titles` row without going
        // through `delete_title_row`, so this is the only place the matcher
        // learns that identity is gone.
        self.app.invalidate_monitored_title_matcher().await;
        // The destination keeps its own per-title settings; the source's
        // name a title that is gone.
        self.app
            .prune_title_scoped_settings(std::slice::from_ref(&request.source_title_id))
            .await;
        self.app
            .purge_merged_source_dependent_records(&request.identity_map)
            .await
    }
}

// ── FR-088 ───────────────────────────────────────────────────────────────────

/// The production [`LocationMediaServerRefresh`]: hands the changed folders to
/// the media-server subsystem, which owns the connections and their path
/// mappings.
///
/// Thin on purpose — the decision about *which* folders is
/// [`crate::location::media_server_refresh`]'s and the decision about *which
/// servers* is [`crate::media_servers`]'s, and neither belongs in the operation
/// runner.
struct AppUseCaseMediaServerRefresh {
    app: AppUseCase,
}

#[async_trait::async_trait]
impl LocationMediaServerRefresh for AppUseCaseMediaServerRefresh {
    async fn refresh_media_servers(&self, request: MediaServerRefreshRequest) -> AppResult<()> {
        self.app
            .refresh_media_server_folders(&request.operation_id, &request.folders)
            .await
    }
}

/// The execution mode a plan with no file-bearing title takes, exposed so a
/// caller can tell the FR-076 fast path from a managed move without inspecting
/// items.
pub fn is_catalog_only(plan: &LocationPlan) -> bool {
    plan.header.mode == LocationExecutionMode::CatalogOnly
}

/// Verification depth a plan will apply, for a caller that only needs the
/// stamp (FR-043).
pub fn verification_depth(plan: &LocationPlan) -> VerificationDepth {
    plan.verification.depth
}

/// Cancels a location operation for its run's `cancelJobRun`.
struct LocationOperationCancel {
    app: AppUseCase,
    operation_id: String,
}

#[async_trait::async_trait]
impl crate::JobRunControlHooks for LocationOperationCancel {
    async fn cancel(&self) -> AppResult<()> {
        self.app
            .cancel_location_operation_unchecked(&self.operation_id)
            .await
            .map(|_| ())
    }
}
