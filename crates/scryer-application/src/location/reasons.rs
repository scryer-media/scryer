//! Reasons of placing, moving, merging and recovering titles and their files
//! in library folders.

crate::reason_codes! {
    /// Why placing, moving, merging or recovering a title or its files was
    /// refused.
    pub enum LocationReason {
        /// The plan changed. Preview it again.
        StalePlan => "LOCATION_STALE_PLAN",
        /// The merge has no valid identity mapping.
        MergeUnavailable => "LOCATION_MERGE_UNAVAILABLE",
        /// The destination did not pass verification.
        VerificationMismatch => "LOCATION_VERIFICATION_MISMATCH",
        /// Library was not found.
        LibraryNotFound => "LOCATION_LIBRARY_NOT_FOUND",
        /// Root  in library was not found.
        RootNotFound => "LOCATION_ROOT_NOT_FOUND",
        /// Choose a new path for this root.
        RootNewPathRequired => "LOCATION_ROOT_NEW_PATH_REQUIRED",
        /// Library root was not found.
        LibraryRootNotFound => "LOCATION_LIBRARY_ROOT_NOT_FOUND",
        /// Location operation was not found.
        OperationNotFound => "LOCATION_OPERATION_NOT_FOUND",
        /// Verification of the transferred file failed.
        VerificationFailed => "LOCATION_VERIFICATION_FAILED",
        /// The transferred file needs to be verified again before its catalog entry can be updated.
        TransferredFileNeedsVerifiedAgainBeforeCatalogEntryUpdated => "LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED",
        /// The transferred file has not finished verification. Its catalog entry was left unchanged.
        TransferredFileNotFinishedVerification => "LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION",
        /// The destination staging path is occupied by a file this move did not write. Both files were preserved; move or remove that file and try again.
        DestinationOccupied => "LOCATION_DESTINATION_OCCUPIED",
        /// Path was not found.
        PathNotFound => "LOCATION_PATH_NOT_FOUND",
        /// This selection has nothing to move.
        SelectionNothingMove => "LOCATION_SELECTION_NOTHING_MOVE",
        /// This location operation is still running; cancel it or wait for it to stop first.
        OperationStillRunning => "LOCATION_OPERATION_STILL_RUNNING",
        /// Location operation source libraries are unavailable.
        OperationSourceLibrariesUnavailable => "LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE",
        /// Select at least one title to move.
        TitleSelectionRequired => "LOCATION_TITLE_SELECTION_REQUIRED",
        /// Choose a destination library or root.
        DestinationRequired => "LOCATION_DESTINATION_REQUIRED",
        /// A root move spans one library; choose a destination library for a selection that spans several.
        RootMoveSpansOneLibrary => "LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY",
        /// The catalog cannot map a file outside the title's recorded folder. Correct its folder mapping first.
        CatalogCannotMapFileOutsideRecordedFolder => "LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER",
        /// The catalog path for this title is ambiguous. Correct its folder mapping before moving it.
        CatalogPathAmbiguous => "LOCATION_CATALOG_PATH_AMBIGUOUS",
        /// More than one catalog record would point at the same path. Resolve that catalog conflict before confirming the manual move.
        MoreOneCatalogRecordWouldPoint => "LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT",
        /// Destination title was not found.
        DestinationTitleNotFound => "LOCATION_DESTINATION_TITLE_NOT_FOUND",
        /// Folder path is required.
        FolderPathRequired => "LOCATION_FOLDER_PATH_REQUIRED",
        /// The folder must not contain . or .. components.
        PathComponentInvalid => "LOCATION_PATH_COMPONENT_INVALID",
        /// The folder is not inside a root of this library.
        FolderNotInsideRootLibrary => "LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY",
        /// The folder is a library root, not a title folder.
        FolderNotTitleBoundary => "LOCATION_FOLDER_NOT_TITLE_BOUNDARY",
        /// Selected folder resolves outside its library root.
        PathOutsideLibraryRoot => "LOCATION_PATH_OUTSIDE_LIBRARY_ROOT",
        /// Selected folder overlaps another title's folder; no ownership was changed.
        SelectedFolderOverlapsAnotherTitleSFolder => "LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER",
        /// The folder is not owned by another title, so this resolution does not apply.
        FolderNotOwnedAnotherTitle => "LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE",
        /// The folder is already owned by another title; choose swap or take over.
        FolderAlreadyOwnedTitle => "LOCATION_FOLDER_ALREADY_OWNED_TITLE",
        /// This title owns no folder to swap; take over the folder instead.
        TitleOwnsNoFolderSwap => "LOCATION_TITLE_OWNS_NO_FOLDER_SWAP",
        /// The title's recorded folder is a library root, not a folder to swap; take over the folder instead.
        RecordedFolderLibraryRootNotFolderSwap => "LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP",
        /// Merging these titles is blocked.
        MergeTitleIntoBlocked => "LOCATION_MERGE_TITLE_INTO_BLOCKED",
        /// Source and destination are the same path.
        SourceDestinationSamePath => "LOCATION_SOURCE_DESTINATION_SAME_PATH",
        /// Source changed during file placement.
        SourceChangedDuringFilePlacement => "LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT",
        /// A hard link made at the destination could not be proven to be the source and could not be removed. It is left at the path named by [`LEFT_BEHIND_PATH_FACT`](crate::error_reasons::location::LEFT_BEHIND_PATH_FACT); the source was kept.
        UnprovenLinkNotRemoved => "LOCATION_UNPROVEN_LINK_NOT_REMOVED",
        /// A cleanup set the move's source aside to tell it from its copy, and it could not be put back at its own name. It is kept at the path named by [`LEFT_BEHIND_PATH_FACT`](crate::error_reasons::location::LEFT_BEHIND_PATH_FACT); nothing was removed.
        SetAsideSourceNotPutBack => "LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK",
        /// The destination has no room for the file. The source was kept.
        DestinationNoSpace => "LOCATION_DESTINATION_NO_SPACE",
        /// Scryer is not allowed to write the file there. The source was kept.
        DestinationPermissionDenied => "LOCATION_DESTINATION_PERMISSION_DENIED",
        /// The confirmed plan has no instructions for this title.
        ConfirmedPlanNoInstructionsTitle => "LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE",
        /// A file changed before source cleanup. The source was preserved; retry to compare it again.
        FileChangedBeforeSourceCleanup => "LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP",
        /// The destination copy no longer holds the content this move proved identical to the source. The source was preserved; retry to compare the files again.
        DestinationCopyNoLongerHoldsContentMoveProvedIdenticalSource => "LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE",
        /// Source or destination changed before cleanup.
        SourceDestinationChangedBeforeCleanup => "LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP",
        /// Source changed before cleanup; preserved it.
        SourceChangedBeforeCleanup => "LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP",
        /// The related media file could not be transferred. Its companion files were preserved.
        RelatedMediaFileCouldNotTransferred => "LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED",
        /// The related media transfer was interrupted. The source was preserved.
        RelatedMediaTransferInterrupted => "LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED",
        /// The destination changed during comparison. The source was preserved; try again when the files are no longer changing.
        DestinationChangedDuringComparison => "LOCATION_DESTINATION_CHANGED_DURING_COMPARISON",
        /// The source changed during transfer. It was preserved; try again when the file is no longer changing.
        SourceChangedDuringTransfer => "LOCATION_SOURCE_CHANGED_DURING_TRANSFER",
        /// Could not compare the files. Check that they are readable and try again; the source was preserved.
        CouldNotCompare => "LOCATION_COULD_NOT_COMPARE",
        /// An existing path is not a regular file. Resolve the conflicting path and try again; the source was preserved.
        ExistingPathNotRegularFile => "LOCATION_EXISTING_PATH_NOT_REGULAR_FILE",
        /// A file changed while it was being compared. The source was preserved; try again when the files are no longer changing.
        FileChangedWhileBeingCompared => "LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED",
        /// Full-hash backfill is already running.
        FullHashBackfillAlreadyRunning => "LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING",
        /// Full-hash backfill cancelled.
        FullHashBackfillCancelled => "LOCATION_FULL_HASH_BACKFILL_CANCELLED",
        /// File changed while hashing.
        FileChangedWhileHashing => "LOCATION_FILE_CHANGED_WHILE_HASHING",
        /// The file on disk is not the size the catalog recorded, so the full-hash
        /// backfill refused it without reading it.
        BackfillSizeMismatch => "LOCATION_BACKFILL_SIZE_MISMATCH",
        /// A location operation currently owns these items.
        OwnershipBusy => "LOCATION_OWNERSHIP_BUSY",
        /// Library roots changed; recovery needs a new plan.
        RecoveryRootsChanged => "LOCATION_RECOVERY_ROOTS_CHANGED",
        /// Title was not found.
        RecoveryTitleNotFound => "LOCATION_RECOVERY_TITLE_NOT_FOUND",
        /// Title ownership changed; originals are preserved.
        RecoveryOwnershipChanged => "LOCATION_RECOVERY_OWNERSHIP_CHANGED",
        /// Tracked media changed; originals are preserved.
        RecoveryTrackedMediaChanged => "LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED",
        /// No proven destination.
        RecoveryDestinationUnproven => "LOCATION_RECOVERY_DESTINATION_UNPROVEN",
        /// No proven destination root.
        RecoveryDestinationRootUnproven => "LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN",
        /// Recovery destination is not a valid title folder.
        RecoveryDestinationBoundaryInvalid => "LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID",
        /// Another title owns an overlapping destination folder.
        RecoveryDestinationOwnershipConflict => "LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT",
        /// Another title tracks a source or destination file.
        RecoveryFileOwnershipConflict => "LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT",
        /// A destination is already associated with another media record.
        RecoveryDestinationRecordConflict => "LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT",
        /// Recovery file destinations collide or escape the title folder.
        RecoveryDestinationPathInvalid => "LOCATION_RECOVERY_DESTINATION_PATH_INVALID",
        /// Recovery requires an absolute native filesystem path.
        RecoveryNativeAbsolutePathRequired => "LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED",
        /// Recovery does not follow dot-segment paths.
        RecoveryDotSegmentPathForbidden => "LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN",
        /// Recovery does not follow reparse points.
        RecoveryReparsePointForbidden => "LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN",
        /// Recovery does not follow symbolic links.
        RecoverySymlinkForbidden => "LOCATION_RECOVERY_SYMLINK_FORBIDDEN",
        /// Recovery path is unavailable.
        RecoveryPathUnavailable => "LOCATION_RECOVERY_PATH_UNAVAILABLE",
        /// Recovery requires a regular file.
        RecoveryRegularFileRequired => "LOCATION_RECOVERY_REGULAR_FILE_REQUIRED",
        /// Filesystem identity is unavailable.
        RecoveryFileIdentityUnavailable => "LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE",
        /// Filesystem identity is unsupported.
        RecoveryFileIdentityUnsupported => "LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED",
        /// Identity sidecar is unsupported or too large.
        RecoveryIdentitySidecarInvalid => "LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID",
        /// Folder identity evidence conflicts.
        RecoveryIdentityEvidenceConflict => "LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT",
        /// Tracked folder identity contradicts the title.
        RecoveryFolderTitleIdentityMismatch => "LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH",
        /// Content discovery limit reached.
        RecoveryContentDiscoveryLimitReached => "LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED",
        /// Destination changed during content discovery.
        RecoveryDestinationChanged => "LOCATION_RECOVERY_DESTINATION_CHANGED",
        /// Multiple destination files match the missing source hash.
        RecoveryDestinationHashAmbiguous => "LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS",
        /// No destination matches the missing source's full-content hash was not found.
        RecoveryDestinationHashNotFound => "LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND",
        /// Title ownership is not a root corruption case.
        RecoveryRootCorruptionRequired => "LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED",
        /// Title library has no configured roots.
        RecoveryRootsRequired => "LOCATION_RECOVERY_ROOTS_REQUIRED",
        /// Folder discovery limit reached; no automatic repair.
        RecoveryFolderDiscoveryLimitReached => "LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED",
        /// Multiple folders identify this title.
        RecoveryFolderIdentityAmbiguous => "LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS",
        /// No media or exact-ID folder establishes ownership.
        RecoveryFolderOwnershipUnproven => "LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN",
        /// Selected root was not found.
        RecoverySelectedRootNotFound => "LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND",
        /// Selected root is not below the corrupt ancestor.
        RecoverySelectedRootOutsideAncestor => "LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR",
        /// Media has no parent folder.
        RecoveryMediaParentRequired => "LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED",
        /// Media is not loose at the corrupt ancestor.
        RecoveryMediaNotLooseAtAncestor => "LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR",
        /// Recovery destination overlaps configured recycle storage.
        RecoveryRecycleStorageOverlap => "LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP",
        /// Destination is outside the title library.
        RecoveryDestinationOutsideLibrary => "LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY",
        /// Source parent is unavailable.
        RecoverySourceParentUnavailable => "LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE",
        /// Tracked source is neither in the proven folder nor loose at the corrupt ancestor.
        RecoverySourceLocationUnproven => "LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN",
        /// Source filename is unavailable.
        RecoverySourceFilenameRequired => "LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED",
        /// Source changed while verifying.
        RecoverySourceChanged => "LOCATION_RECOVERY_SOURCE_CHANGED",
        /// Missing source has no attested full hash.
        RecoverySourceFullHashRequired => "LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED",
        /// Missing full hash.
        RecoveryFullHashRequired => "LOCATION_RECOVERY_FULL_HASH_REQUIRED",
        /// A missing source in a library with the full-hash job off has no file
        /// of its name and catalog length in the destination.
        RecoveryDestinationNameSizeNotFound => "LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND",
        /// A missing source in a library with the full-hash job off has more than
        /// one file of its name and catalog length in the destination.
        RecoveryDestinationNameSizeAmbiguous => "LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS",
        /// Recovery destination missing was not found.
        RecoveryDestinationNotFound => "LOCATION_RECOVERY_DESTINATION_NOT_FOUND",
        /// Generated destination is not a directory.
        RecoveryGeneratedDestinationNotDirectory => "LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY",
        /// Generated destination already exists without ownership evidence.
        RecoveryGeneratedDestinationUnclaimed => "LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED",
        /// Generated destination is not this recovery's recorded folder.
        RecoveryGeneratedDestinationIdentityMismatch => "LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH",
        /// Generated destination inventory limit exceeded.
        RecoveryDestinationInventoryLimitReached => "LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED",
        /// Generated destination contains unrelated content; ownership remains unresolved.
        RecoveryDestinationUnrelatedContent => "LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT",
        /// Recovery is already running.
        RecoveryAlreadyRunning => "LOCATION_RECOVERY_ALREADY_RUNNING",
        /// Recovery plan was not found.
        RecoveryPlanNotFound => "LOCATION_RECOVERY_PLAN_NOT_FOUND",
        /// Unsupported recovery plan.
        RecoveryPlanUnsupported => "LOCATION_RECOVERY_PLAN_UNSUPPORTED",
        /// Recovery root missing was not found.
        RecoveryRootNotFound => "LOCATION_RECOVERY_ROOT_NOT_FOUND",
        /// Exact folder identity changed; ownership remains unresolved.
        RecoveryFolderIdentityChanged => "LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED",
        /// Recovery already committed; a missing receipt cannot authorize another copy.
        RecoveryCommitReceiptRequired => "LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED",
        /// Recovery file is not in the persisted plan.
        RecoveryFileNotInPlan => "LOCATION_RECOVERY_FILE_NOT_IN_PLAN",
        /// Both source and destination are missing was not found.
        RecoverySourceAndDestinationNotFound => "LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND",
        /// Destination has no parent.
        RecoveryDestinationParentRequired => "LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED",
        /// Destination could not be claimed; original and staged files preserved.
        RecoveryDestinationClaimFailed => "LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED",
        /// Recovery destination parent is not a directory.
        RecoveryDestinationParentNotDirectory => "LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY",
        /// Recovery destination has no existing ancestor was not found.
        RecoveryDestinationAncestorNotFound => "LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND",
        /// Recovery requires an independent destination copy, not a hardlink.
        RecoveryIndependentCopyRequired => "LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED",
        /// Missing source has no full-content proof.
        RecoverySourceContentProofRequired => "LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED",
        /// Destination content does not match; both files preserved.
        RecoveryDestinationContentMismatch => "LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH",
        /// Title changed during recovery; original mappings preserved.
        RecoveryTitleChanged => "LOCATION_RECOVERY_TITLE_CHANGED",
        /// The merge would move files kept for a quality profile the destination title's library does not add.
        MergeQualityProfileNotOnDestination => "LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION",
    }
}
