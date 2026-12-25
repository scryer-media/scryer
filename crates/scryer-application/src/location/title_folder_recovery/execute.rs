use super::*;
use crate::disk::Parents;
use crate::disk::reason::DISK_DESTINATION_EXISTS;
use crate::domain_events::{DomainEventActor, new_title_domain_event, title_context_snapshot};
use crate::location::execution::{ImportFilePermissionsApplier, PlacedContentPermissions};
use crate::location::executor::*;
use crate::location::ownership_guard::LiveRunnerGuard;
use crate::location::verify::{CopyProgress, VerifiedFile, hash_existing_file_with_progress};
use async_trait::async_trait;
use chrono::Utc;
use scryer_domain::{DomainEventPayload, TitleUpdatedEventData};

#[cfg(all(test, unix))]
#[path = "share_tests.rs"]
mod share_tests;
#[cfg(all(test, unix))]
#[path = "execute_tests.rs"]
mod tests;

impl RecoveryPlan {
    pub fn operation_id(&self) -> String {
        format!("{RECOVERY_VERSION}:{}", self.title.id)
    }
    pub fn work(&self) -> OperationWorkPlan {
        OperationWorkPlan::new(vec![PlannedTitle {
            title_id: self.title.id.clone(),
            sequence: 0,
            classification: None,
            placement: TitleCheckpointPlacement {
                source_library_id: Some(self.title.library_id.clone()),
                source_root_id: Some(self.title.root_folder_id.clone()),
                source_folder_path: self.title.folder_path.clone(),
                destination_library_id: Some(self.title.library_id.clone()),
                destination_root_id: self.destination_root.as_ref().map(|r| r.id.clone()),
                destination_folder_path: self.destination.clone(),
                ..Default::default()
            },
            files: self
                .files
                .iter()
                .map(|f| PlannedFile {
                    media_file_id: Some(f.media.id.clone()),
                    source_path: stored_path_to_path_buf(&f.media.file_path),
                    destination_path: stored_path_to_path_buf(&f.destination),
                    size_bytes: f.media.size_bytes.max(0) as u64,
                    source_content: None,
                })
                .collect(),
            outcomes: Default::default(),
            planned_rename_sources: Default::default(),
        }])
    }
}

impl AppUseCase {
    /// Enroll once. The operation ID and unique recovery key are durable across restarts.
    pub async fn enroll_title_folder_recovery(&self) -> AppResult<()> {
        let store = &self.services.library.location_operations;
        let catalog = store.recovery_catalog().await?;
        let mut plans = Vec::new();
        for owner in &catalog.owners {
            if !eligible(owner.folder_path.as_deref(), &catalog.roots) {
                continue;
            }
            let id = format!("{RECOVERY_VERSION}:{}", owner.id);
            if store.get_location_operation(&id).await?.is_some() {
                continue;
            }
            if let Some(title) = self.services.catalog.titles.get_by_id(&owner.id).await? {
                plans.push(self.plan_title_folder_recovery(&title).await?);
            }
        }
        // No iteration-order winner when two damaged titles propose overlapping folders.
        let collisions: BTreeSet<_> = plans
            .iter()
            .filter_map(|p| {
                p.destination
                    .as_deref()
                    .filter(|d| {
                        plans.iter().any(|q| {
                            q.title.id != p.title.id
                                && q.destination
                                    .as_deref()
                                    .is_some_and(|other| overlaps(d, other))
                        })
                    })
                    .map(|_| p.title.id.clone())
            })
            .collect();
        // The user's setting, read once for every plan enrolled now.
        let depth = self.resolve_verification_depth().await;
        for mut plan in plans {
            if collisions.contains(&plan.title.id) {
                plan.unresolved =
                    Some("Multiple recovery candidates propose overlapping folders".into());
                plan.files.clear();
            }
            let work = plan.work();
            let now = Utc::now();
            let json = serde_json::to_string(&plan).map_err(|e| relay_failure(e.to_string()))?;
            let operation = LocationOperation {
                id: plan.operation_id(),
                operation_type: LocationOperationType::TitleFolderRecovery,
                mode: LocationExecutionMode::CopyPreserveSources,
                state: LocationOperationState::Queued,
                initiated_by_user_id: None,
                source_library_id: Some(plan.title.library_id.clone()),
                destination_library_id: Some(plan.title.library_id.clone()),
                source_root_id: Some(plan.title.root_folder_id.clone()),
                destination_root_id: plan.destination_root.as_ref().map(|r| r.id.clone()),
                plan_fingerprint: blake3::hash(json.as_bytes()).to_hex().to_string(),
                verification_depth: depth,
                verification_fallback_count: 0,
                counters: LocationOperationCounters {
                    titles_total: 1,
                    files_total: work.files_total(),
                    bytes_total: work.bytes_total(),
                    ..Default::default()
                },
                detail: plan.unresolved.clone(),
                reason_code: None,
                job_run_id: None,
                workflow_operation_id: None,
                cancel_requested: false,
                cancel_requested_at: None,
                confirmed_at: None,
                started_at: None,
                created_at: now,
                updated_at: now,
                completed_at: None,
            };
            // Reserve liveness before the queued row becomes visible to the
            // FIFO. Slow enrollment must never look like a lost runner.
            let Some(guard) = self.runtime.library.location_runners.begin(&operation.id) else {
                continue;
            };
            if let Err(error) = store
                .create_location_operation(&operation, Some(&json))
                .await
            {
                let Some(existing) = store.get_location_operation(&operation.id).await? else {
                    return Err(error);
                };
                if existing.state.is_terminal() {
                    continue;
                }
                let existing_plan = self.read_title_folder_recovery_plan(&existing).await?;
                self.spawn_registered_title_folder_recovery(existing.id, existing_plan, guard);
            } else {
                self.spawn_registered_title_folder_recovery(operation.id, plan, guard);
            }
        }
        for operation in store.list_active_location_operations().await? {
            if operation.operation_type == LocationOperationType::TitleFolderRecovery
                && !self.runtime.library.location_runners.is_live(&operation.id)
            {
                let plan = self.resume_title_folder_recovery(&operation).await?;
                self.spawn_title_folder_recovery(operation.id, plan);
            }
        }
        Ok(())
    }

    pub async fn resume_title_folder_recovery(
        &self,
        operation: &LocationOperation,
    ) -> AppResult<RecoveryPlan> {
        if self.runtime.library.location_runners.is_live(&operation.id) {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_ALREADY_RUNNING,
                "Recovery is already running",
            ));
        }
        let mut plan = self.read_title_folder_recovery_plan(operation).await?;
        if matches!(
            operation.state,
            LocationOperationState::Failed | LocationOperationState::Canceled
        ) {
            if !self
                .services
                .library
                .location_operations
                .recovery_committed(&operation.id)
                .await?
            {
                let title = self
                    .services
                    .catalog
                    .titles
                    .get_by_id(&plan.title.id)
                    .await?
                    .ok_or_else(|| {
                        fail(
                            crate::error_reasons::location::RECOVERY_TITLE_NOT_FOUND,
                            "Title no longer exists",
                        )
                    })?;
                plan = self.plan_title_folder_recovery(&title).await?;
                let json =
                    serde_json::to_string(&plan).map_err(|e| relay_failure(e.to_string()))?;
                self.services
                    .library
                    .location_operations
                    .replace_recovery_plan(&operation.id, &json)
                    .await?;
            }
            self.services
                .library
                .location_operations
                .reopen_location_operation(&operation.id)
                .await?;
        }
        Ok(plan)
    }

    async fn read_title_folder_recovery_plan(
        &self,
        operation: &LocationOperation,
    ) -> AppResult<RecoveryPlan> {
        let json = self
            .services
            .library
            .location_operations
            .get_location_operation_plan_json(&operation.id)
            .await?
            .ok_or_else(|| {
                fail(
                    crate::error_reasons::location::RECOVERY_PLAN_NOT_FOUND,
                    "Recovery plan is missing",
                )
            })?;
        let plan: RecoveryPlan =
            serde_json::from_str(&json).map_err(|e| relay_failure(e.to_string()))?;
        if plan.version != RECOVERY_VERSION
            || plan.operation_id() != operation.id
            || operation.mode != LocationExecutionMode::CopyPreserveSources
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_PLAN_UNSUPPORTED,
                "Unsupported recovery plan",
            ));
        }
        Ok(plan)
    }

    pub fn spawn_title_folder_recovery(&self, operation_id: String, plan: RecoveryPlan) {
        let Some(guard) = self.runtime.library.location_runners.begin(&operation_id) else {
            return;
        };
        self.spawn_registered_title_folder_recovery(operation_id, plan, guard);
    }

    fn spawn_registered_title_folder_recovery(
        &self,
        operation_id: String,
        plan: RecoveryPlan,
        guard: LiveRunnerGuard,
    ) {
        let app = self.clone();
        self.restore_coordinator().clone().spawn_worker(async move {
            let _guard = guard;
            if let Err(error) = app.run_title_folder_recovery(&operation_id, &plan).await {
                tracing::warn!(operation_id, %error, "Title folder recovery stopped; original files preserved");
            }
        });
    }

    pub(crate) async fn run_title_folder_recovery(
        &self,
        operation_id: &str,
        plan: &RecoveryPlan,
    ) -> AppResult<OperationRunOutcome> {
        let _slot = self
            .runtime
            .library
            .location_runners
            .wait_for_turn(
                self.services.library.location_operations.as_ref(),
                operation_id,
            )
            .await?;
        let job = self
            .open_location_operation_job_run(
                operation_id,
                1,
                super::super::operations::LocationJobRunActor::Resumed(None),
                false,
            )
            .await?;
        self.point_location_operation_at_job_run(operation_id, &job)
            .await?;
        let observer = super::super::operations::LocationJobRunProgress {
            app: self.clone(),
            job_run_id: job.id.clone(),
        };
        let permissions = self
            .resolve_import_file_permissions(Some(&plan.title.library_id), &plan.title.facet)
            .await?;
        let seams = RecoveryExecution {
            app: self,
            plan,
            permissions: ImportFilePermissionsApplier::new(
                self.services.workflow.file_importer.clone(),
                permissions,
            ),
        };
        let work = plan.work();
        self.services
            .library
            .location_operations
            .seed_transfer_titles(
                operation_id,
                &[super::super::live::TransferTitle {
                    title_id: plan.title.id.clone(),
                    name: plan.title.name.clone(),
                    sequence: 0,
                    state: TitleCheckpointState::Pending,
                    files_total: work.files_total(),
                    files_done: 0,
                    bytes_total: work.bytes_total().max(0) as u64,
                    copy_bytes: 0,
                    verification_bytes: 0,
                    current_file: None,
                    copying: 0,
                    verifying: 0,
                    recording: 0,
                    detail: plan.unresolved.clone(),
                    refusal: None,
                }],
            )
            .await?;
        // The catalog transaction requires every durable receipt. On restart
        // the runner counts those receipts without repeating filesystem work.
        let result = LocationOperationRunner::new(
            self.services.library.location_operations.as_ref(),
            &seams,
            &seams,
            &seams,
        )
        .with_ownership_registry(&self.runtime.library.location_ownership)
        .with_progress_observer(&observer)
        .with_transfers(&self.runtime.library.location_runners.transfers)
        .with_file_move_retry(FileMoveRetry {
            attempts: 1,
            base_delay: std::time::Duration::ZERO,
        })
        .run(operation_id, &work)
        .await;
        self.close_location_operation_job_run_for(&job.id, &result)
            .await;
        result
    }
}

struct RecoveryExecution<'a> {
    app: &'a AppUseCase,
    plan: &'a RecoveryPlan,
    permissions: ImportFilePermissionsApplier,
}

impl RecoveryExecution<'_> {
    async fn revalidate_folder_identity(&self) -> AppResult<()> {
        let root = self.plan.destination_root.as_ref().ok_or_else(|| {
            fail(
                crate::error_reasons::location::RECOVERY_ROOT_NOT_FOUND,
                "Recovery root missing",
            )
        })?;
        inspect_path(&stored_path_to_path_buf(&root.path), false).await?;
        let destination =
            stored_path_to_path_buf(self.plan.destination.as_deref().ok_or_else(|| {
                fail(
                    crate::error_reasons::location::RECOVERY_DESTINATION_NOT_FOUND,
                    "Recovery destination missing",
                )
            })?);
        inspect_path(&destination, !self.plan.files.is_empty()).await?;
        self.app
            .validate_generated_recovery_destination(self.plan)
            .await?;
        let matched = folder_identity_matches(&self.plan.title, &destination, true).await?;
        if self.plan.files.is_empty() && !matched {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_FOLDER_IDENTITY_CHANGED,
                "Exact folder identity changed; ownership remains unresolved",
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl TitleAdmissionCheck for RecoveryExecution<'_> {
    async fn admit_title(&self, context: TitleAdmissionContext<'_>) -> AppResult<TitleAdmission> {
        if self
            .app
            .services
            .library
            .location_operations
            .recovery_committed(&context.operation.id)
            .await?
        {
            return Ok(TitleAdmission::Proceed);
        }
        if let Some(reason) = &self.plan.unresolved {
            return Ok(TitleAdmission::Stale(reason.clone()));
        }
        let catalog = self
            .app
            .services
            .library
            .location_operations
            .recovery_catalog()
            .await?;
        if let Err(error) = validate_catalog(self.plan, &catalog) {
            return Ok(TitleAdmission::Stale(error.to_string()));
        }
        self.revalidate_folder_identity().await?;
        // The commit records the destination through the checked folder
        // write; ask it now, so a folder the title cannot own is refused
        // before the first copy rather than after every file is copied.
        if let Some(destination) = &self.plan.destination {
            self.app
                .services
                .catalog
                .titles
                .check_title_folder_writes(&[crate::TitleFolderWrite::assign(
                    &self.plan.title.id,
                    destination,
                )])
                .await?;
        }
        if let Some(reason) = self
            .app
            .active_work_blocking_a_move(&self.plan.title)
            .await?
        {
            return Ok(TitleAdmission::Stale(reason));
        }
        for file in &self.plan.files {
            if let Some(expected) = &file.source_version {
                let path = stored_path_to_path_buf(&file.media.file_path);
                inspect_before_version(&path).await?;
                if !recovery_file_holds(&path, expected).await? {
                    return Ok(TitleAdmission::Stale(
                        "Source changed; originals preserved".into(),
                    ));
                }
            }
        }
        Ok(TitleAdmission::Proceed)
    }
}

#[async_trait]
impl TitleFileMover for RecoveryExecution<'_> {
    async fn move_file(&self, request: FileMoveRequest<'_>) -> AppResult<VerifiedFile> {
        if self
            .app
            .services
            .library
            .location_operations
            .recovery_committed(request.operation_id)
            .await?
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_COMMIT_RECEIPT_REQUIRED,
                "Recovery already committed; a missing receipt cannot authorize another copy",
            ));
        }
        let file = self
            .plan
            .files
            .iter()
            .find(|f| Some(&f.media.id) == request.file.media_file_id.as_ref())
            .ok_or_else(|| {
                fail(
                    crate::error_reasons::location::RECOVERY_FILE_NOT_IN_PLAN,
                    "Recovery file is not in the persisted plan",
                )
            })?;
        let source = &request.file.source_path;
        let destination = &request.file.destination_path;
        // On a share the inspection's last read says whether it is there.
        let found = inspect(destination, true).await?;
        if file.source_version.is_some() {
            inspect_before_version(source).await?;
            if !recovery_file_holds(source, file.source_version.as_deref().unwrap_or_default())
                .await?
            {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_SOURCE_CHANGED,
                    "Source changed before copying",
                ));
            }
        }
        let destination_missing = match found {
            Inspected::Local => settled_reading(destination).await?.exists() == Some(false),
            Inspected::ShareMissing => true,
            Inspected::ShareFound(_) => false,
        };
        if destination_missing {
            if file.source_version.is_none() {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND,
                    "Both source and destination are missing",
                ));
            }
            let parent = destination.parent().ok_or_else(|| {
                fail(
                    crate::error_reasons::location::RECOVERY_DESTINATION_PARENT_REQUIRED,
                    "Destination has no parent",
                )
            })?;
            create_recovery_destination_directories(parent, &self.permissions).await?;
            // Each attempt gets its own durably recorded staging name. An
            // interrupted attempt is never mistaken for permission to delete it.
            let staging = parent.join(format!(
                "{}{}",
                super::RECOVERY_STAGING_PREFIX,
                scryer_domain::Id::new().0
            ));
            self.app
                .services
                .library
                .location_operations
                .reserve_recovery_staging(
                    request.operation_id,
                    file,
                    &path_to_stored_string(&staging),
                )
                .await?;
            crate::location::verify::recorded_copy(
                &Disk::process(),
                source,
                &staging,
                crate::disk::placement::journaled_staging_copy(),
                request.progress,
            )
            .await?;
            let staged_file = RecoveryFile {
                destination: path_to_stored_string(&staging),
                ..file.clone()
            };
            prove_file(&staged_file, request.progress.clone(), request.depth).await?;
            inspect_path(parent, false).await?;
            crate::fs_safety::promote_recovery_staged_file(&staging, destination)
                .await
                .map_err(|e| {
                    fail(crate::error_reasons::location::RECOVERY_DESTINATION_CLAIM_FAILED, format!(
                        "Destination could not be claimed; original and staged files preserved: {e}"
                    ))
                })?;
            crate::location::verify::sync_parent_directory_after_promotion(destination).await;
        }
        let hashes = prove_and_apply_recovery_permissions(
            file,
            request.progress.clone(),
            request.depth,
            &self.permissions,
        )
        .await?;
        // A file proven by its full hash is recorded at full depth, whatever
        // the setting: a missing source has no other proof.
        let (depth, detail) = match hashes {
            Some(_) => (
                VerificationDepth::Full,
                "Full content verified; original source preserved",
            ),
            None if file.source_version.is_none() && file.matched_by_name_and_size => (
                VerificationDepth::Quick,
                "Missing source matched by file name and size; its library keeps the full-hash job off",
            ),
            None => (
                VerificationDepth::Quick,
                "Quick content check passed; original source preserved",
            ),
        };
        Ok(VerifiedFile {
            source_path: source.clone(),
            destination_path: destination.clone(),
            // At quick depth the destination was matched by the quick check,
            // not linked to the source.
            content_matched: hashes.is_none(),
            hashes,
            depth: AppliedVerificationDepth::exact(depth),
            outcome: FileVerificationOutcome::Verified,
            detail: Some(detail.into()),
            destination_mark: None,
        })
    }
}

async fn create_recovery_destination_directories(
    parent: &Path,
    permissions: &dyn PlacedContentPermissions,
) -> AppResult<()> {
    inspect_path(parent, true).await?;
    let mut missing = Vec::new();
    let mut current = parent;
    let disk = Disk::process();
    loop {
        let reading = settled_reading(current).await?;
        match reading.exists() {
            Some(true) if reading.is(EntryKind::Directory) => break,
            Some(true) => {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY,
                    "Recovery destination parent is not a directory",
                ));
            }
            Some(false) => {
                missing.push(current.to_path_buf());
                current = current.parent().ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND,
                        "Recovery destination has no existing ancestor",
                    )
                })?;
            }
            None => return Err(unreadable(reading)),
        }
    }
    for directory in missing.into_iter().rev() {
        match disk.create_dir(&directory, Parents::MustExist).await {
            Ok(()) => {
                inspect_path(&directory, false).await?;
                permissions.apply_to_directory(&directory).await?;
            }
            Err(error) if error.reason() == DISK_DESTINATION_EXISTS => {
                inspect_path(&directory, false).await?;
                let reading = settled_reading(&directory).await?;
                if reading.exists().is_none() {
                    return Err(unreadable(reading));
                }
                if !reading.is(EntryKind::Directory) {
                    return Err(fail(
                        crate::error_reasons::location::RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY,
                        "Recovery destination parent is not a directory",
                    ));
                }
            }
            Err(error) => return Err(relay_disk_failure(&error)),
        }
    }
    inspect_path(parent, false).await
}

async fn prove_and_apply_recovery_permissions(
    file: &RecoveryFile,
    progress: CopyProgress,
    depth: VerificationDepth,
    permissions: &dyn PlacedContentPermissions,
) -> AppResult<Option<StreamedContentHashes>> {
    let hashes = prove_file(file, progress, depth).await?;
    // In-place files are originals. Only a verified independent copy may have
    // destination permissions applied; source modes remain untouched.
    if !folder_paths_match(&file.media.file_path, &file.destination) {
        permissions
            .apply_to_file(&stored_path_to_path_buf(&file.destination))
            .await?;
    }
    Ok(hashes)
}

/// Whether the destination holds the recovered file's content, at `depth`.
/// With the source present, quick depth compares the two files by length and
/// live head and tail and returns no hashes; full depth compares their full
/// hashes. A missing source is proven only by the full hash its catalog row
/// recorded, at either depth, since no quick proof of it is kept.
pub(super) async fn prove_file(
    file: &RecoveryFile,
    progress: CopyProgress,
    depth: VerificationDepth,
) -> AppResult<Option<StreamedContentHashes>> {
    if file.source_version.is_none() && file.matched_by_name_and_size {
        return name_and_size_prove_file(file).await.map(|()| None);
    }
    if depth == VerificationDepth::Quick
        && let Some(version) = &file.source_version
    {
        return quick_prove_file(file, version).await.map(|()| None);
    }
    full_prove_file(file, progress).await.map(Some)
}

/// A missing source the plan found by name and length, in a library that
/// keeps the full-hash job off: the destination still has the source's file
/// name and the catalog's length, and did not change while it was looked at.
/// Nothing is read.
async fn name_and_size_prove_file(file: &RecoveryFile) -> AppResult<()> {
    let source = stored_path_to_path_buf(&file.media.file_path);
    let destination = stored_path_to_path_buf(&file.destination);
    inspect_before_version(&destination).await?;
    let before = recovery_file_version(&destination).await?;
    let named = source.file_name().is_some() && destination.file_name() == source.file_name();
    let sized = destination_is_catalog_length(&destination, file).await?;
    if !named || !sized || !recovery_file_holds(&destination, &before).await? {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_CONTENT_MISMATCH,
            "Destination no longer has the missing source's name and size; files preserved",
        ));
    }
    Ok(())
}

/// Whether the destination has the catalog's length. One read of its name.
async fn destination_is_catalog_length(destination: &Path, file: &RecoveryFile) -> AppResult<bool> {
    let reading = settled_reading(destination).await?;
    if reading.exists() != Some(true) {
        return Err(unreadable(reading));
    }
    Ok(reading.size() == Some(file.media.size_bytes.max(0) as u64))
}

async fn quick_prove_file(file: &RecoveryFile, version: &str) -> AppResult<()> {
    let source = stored_path_to_path_buf(&file.media.file_path);
    let destination = stored_path_to_path_buf(&file.destination);
    inspect_before_version(&destination).await?;
    let dest_before = recovery_file_version(&destination).await?;
    inspect_before_version(&source).await?;
    if !folder_paths_match(&file.media.file_path, &file.destination)
        && versions_name_one_file(version, &dest_before)
    {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_INDEPENDENT_COPY_REQUIRED,
            "Recovery requires an independent destination copy, not a hardlink",
        ));
    }
    if !recovery_file_holds(&source, version).await? {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_SOURCE_CHANGED,
            "Source changed during recovery",
        ));
    }
    let check = Disk::process()
        .check(
            crate::disk::CheckSide::new(source.as_path()),
            crate::disk::CheckSide::new(destination.as_path()),
            crate::disk::Depth::Quick,
        )
        .await;
    if !recovery_file_holds(&source, version).await? {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_SOURCE_CHANGED,
            "Source changed while verifying",
        ));
    }
    let same = match check {
        crate::disk::Check::Same => true,
        crate::disk::Check::Differs | crate::disk::Check::Changed => false,
        crate::disk::Check::Unread(why) => return Err(relay_failure(why)),
    };
    // The catalog's length, held to the destination as the full hash's
    // length is at full depth: one read of the destination's name.
    let sized = destination_is_catalog_length(&destination, file).await?;
    if !same || !sized || !recovery_file_holds(&destination, &dest_before).await? {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_CONTENT_MISMATCH,
            "Destination content does not match; both files preserved",
        ));
    }
    Ok(())
}

async fn full_prove_file(
    file: &RecoveryFile,
    progress: CopyProgress,
) -> AppResult<StreamedContentHashes> {
    let source = stored_path_to_path_buf(&file.media.file_path);
    let destination = stored_path_to_path_buf(&file.destination);
    inspect_before_version(&destination).await?;
    let dest_before = recovery_file_version(&destination).await?;
    let destination_hash = hash_existing_file_with_progress(&destination, progress.clone()).await?;
    let expected = if let Some(version) = &file.source_version {
        inspect_before_version(&source).await?;
        if !folder_paths_match(&file.media.file_path, &file.destination)
            && versions_name_one_file(version, &dest_before)
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_INDEPENDENT_COPY_REQUIRED,
                "Recovery requires an independent destination copy, not a hardlink",
            ));
        }
        if !recovery_file_holds(&source, version).await? {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_SOURCE_CHANGED,
                "Source changed during recovery",
            ));
        }
        let hashes = hash_existing_file_with_progress(&source, progress).await?;
        if !recovery_file_holds(&source, version).await? {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_SOURCE_CHANGED,
                "Source changed while verifying",
            ));
        }
        hashes.full_blake3
    } else {
        file.expected_hash.clone().ok_or_else(|| {
            fail(
                crate::error_reasons::location::RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED,
                "Missing source has no full-content proof",
            )
        })?
    };
    if destination_hash.full_blake3 != expected
        || destination_hash.size_bytes != file.media.size_bytes.max(0) as u64
        || !recovery_file_holds(&destination, &dest_before).await?
    {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_CONTENT_MISMATCH,
            "Destination content does not match; both files preserved",
        ));
    }
    Ok(destination_hash)
}

#[async_trait]
impl TitleReconciler for RecoveryExecution<'_> {
    async fn reconcile_title(
        &self,
        operation: &LocationOperation,
        _title: &PlannedTitle,
    ) -> AppResult<TitleStepOutcome> {
        if !self
            .app
            .services
            .library
            .location_operations
            .recovery_committed(&operation.id)
            .await?
        {
            let current = self
                .app
                .services
                .catalog
                .titles
                .get_by_id(&self.plan.title.id)
                .await?
                .ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_TITLE_NOT_FOUND,
                        "Title no longer exists",
                    )
                })?;
            if current != self.plan.title {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_TITLE_CHANGED,
                    "Title changed during recovery; original mappings preserved",
                ));
            }
            self.revalidate_folder_identity().await?;
            // Receipts do not prove that a destination remained unchanged after a restart.
            for file in &self.plan.files {
                prove_file(file, CopyProgress::none(), operation.verification_depth).await?;
            }
            let mut title = self.plan.title.clone();
            title.folder_path = self.plan.destination.clone();
            title.root_folder_id = self
                .plan
                .destination_root
                .as_ref()
                .ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_ROOT_NOT_FOUND,
                        "Recovery root missing",
                    )
                })?
                .id
                .clone();
            let mut event = new_title_domain_event(
                DomainEventActor::system(),
                &title,
                DomainEventPayload::TitleUpdated(TitleUpdatedEventData {
                    title: title_context_snapshot(&title),
                }),
            );
            event.event_id = format!("{}:committed", operation.id);
            event.correlation_id = Some(operation.id.clone());
            if let Some(stored) = self
                .app
                .services
                .library
                .location_operations
                .commit_title_folder_recovery(&operation.id, self.plan, &event)
                .await?
            {
                self.app.publish_stored_domain_event(&stored).await;
            }
        }
        let preserved: Vec<_> = self
            .plan
            .files
            .iter()
            .filter(|f| {
                f.source_version.is_some()
                    && !folder_paths_match(&f.media.file_path, &f.destination)
            })
            .map(|f| f.media.file_path.as_str())
            .collect();
        Ok(TitleStepOutcome::noted(format!(
            "Recovered title ownership. Original files retained: {}",
            preserved.join("; ")
        )))
    }
    async fn clean_up_title(
        &self,
        _operation: &LocationOperation,
        _title: &PlannedTitle,
    ) -> AppResult<TitleStepOutcome> {
        // No source cleanup. A fileless catalog adopted by exact ID still
        // needs a scoped scan; keep this step resumable if discovery fails.
        if self.plan.expected_media.is_empty() {
            self.app
                .reconcile_title_folder(&crate::identity::scryer_caller(), &self.plan.title.id)
                .await?;
        }
        Ok(TitleStepOutcome::clean())
    }
}
