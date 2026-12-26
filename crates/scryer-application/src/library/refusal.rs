//! Stable names for the conditions a request about a library, its folders or
//! its files is refused on: scanning, renaming, deleting and organising.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.
//!
//! A library scan's own outcomes are [`LibraryScanReason`](crate::LibraryScanReason),
//! and a linked folder's are [`LinkedFolderReason`](crate::LinkedFolderReason).

crate::reason_codes! {
    /// Every reason a library refusal can name. Clients key translations
    /// on the codes, so adding, renaming, or removing one must be deliberate.
    pub enum LibraryReason {
        /// A library scan is already running.
        ScanAlreadyRunning => "LIBRARY_SCAN_ALREADY_RUNNING",
        /// Library roots must be unique within a library.
        RootDuplicated => "LIBRARY_ROOT_DUPLICATED",
        /// This library root is already used by another library.
        RootAlreadyAssigned => "LIBRARY_ROOT_ALREADY_ASSIGNED",
        /// This library root cannot be used.
        RootCannotUsed => "LIBRARY_ROOT_CANNOT_USED",
        /// Library was not found.
        ResourceNotFound => "LIBRARY_RESOURCE_NOT_FOUND",
        /// Library name is required.
        NameRequired => "LIBRARY_NAME_REQUIRED",
        /// Libraries require at least one root folder.
        RootRequired => "LIBRARY_ROOT_REQUIRED",
        /// A title under a root being removed is held by a location operation or an in-flight deletion.
        RootTitlesBusy => "LIBRARY_ROOT_TITLES_BUSY",
        /// A stored library root was resubmitted by path without its id.
        RootIdRequired => "LIBRARY_ROOT_ID_REQUIRED",
        /// An edit drops stored roots it did not list as removed. Carries
        /// [`crate::error_reasons::library::ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT`] and
        /// [`crate::error_reasons::library::ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT`].
        RootRemovalNotAcknowledged => "LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED",
        /// An edit lists as removed a root it keeps or the library does not have.
        /// Carries [`crate::error_reasons::library::ROOT_REMOVAL_MISMATCHED_IDS_FACT`].
        RootRemovalMismatch => "LIBRARY_ROOT_REMOVAL_MISMATCH",
        /// One edit names the same stored root id more than once.
        RootIdDuplicated => "LIBRARY_ROOT_ID_DUPLICATED",
        /// Another library of the same facet already has this name.
        NameTaken => "LIBRARY_NAME_TAKEN",
        /// Default libraries cannot be deleted.
        DefaultLibrariesCannotDeleted => "LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED",
        /// The library is already being deleted by a running job.
        DeletionAlreadyRunning => "LIBRARY_DELETION_ALREADY_RUNNING",
        /// Library scan session was not found.
        ScanSessionNotFound => "LIBRARY_SCAN_SESSION_NOT_FOUND",
        /// Library scan session is not cancelable.
        ScanCancelUnavailable => "LIBRARY_SCAN_CANCEL_UNAVAILABLE",
        /// No library roots are configured for this media type.
        RootsNotConfigured => "LIBRARY_ROOTS_NOT_CONFIGURED",
        /// Library path is not a directory.
        PathNotDirectory => "LIBRARY_PATH_NOT_DIRECTORY",
        /// Default  library was not found.
        DefaultLibraryNotFound => "LIBRARY_DEFAULT_LIBRARY_NOT_FOUND",
        /// Requested facet does not match title facet.
        RequestedFacetDoesNotMatchTitleFacet => "LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET",
        /// Renamer_disabled.
        RenamerDisabled => "LIBRARY_RENAMER_DISABLED",
        /// Rename_stale_plan.
        RenameStalePlan => "LIBRARY_RENAME_STALE_PLAN",
        /// A title with files changes Library numbering only together with the
        /// rename that moves its files to the new numbering.
        NumberingChangeRequiresRename => "LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME",
        /// The rename for the new Library numbering has a file it cannot move, so
        /// the numbering is left as it was.
        NumberingSwitchPlanBlocked => "LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED",
        /// The episode layout for the title's new Library numbering could not be
        /// written, so its files are not recorded as following it.
        LayoutNotWritten => "LIBRARY_LAYOUT_NOT_WRITTEN",
        /// The episode layout for the title's new Library numbering could not be
        /// written, and putting the previous numbering back failed too: the new
        /// numbering stays saved without its layout, and no file moved.
        NumberingRestoreFailed => "LIBRARY_NUMBERING_RESTORE_FAILED",
        /// The pending import is not a first scan waiting for its Library
        /// numbering to be chosen.
        NumberingChoiceNotPending => "LIBRARY_NUMBERING_CHOICE_NOT_PENDING",
        /// Destination folder already contains other title folders; it is an organizing folder, not a title folder.
        FolderNotTitleBoundary => "LIBRARY_FOLDER_NOT_TITLE_BOUNDARY",
        /// Refusing to delete or restore this path because it is outside the configured media roots.
        PathOutsideLibraryRoot => "LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT",
        /// The path or naming template contains an invalid path component; use only relative, non-empty components other than . and ..
        PathComponentInvalid => "LIBRARY_PATH_COMPONENT_INVALID",
        /// The naming template must include an identity token.
        TemplateIdentityTokenRequired => "LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED",
        /// Invalid episode folder optional group.
        EpisodeFolderOptionalGroupInvalid => "LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID",
        /// Unclosed episode folder token.
        UnclosedEpisodeFolderToken => "LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN",
        /// Invalid episode folder pattern.
        EpisodeFolderPatternInvalid => "LIBRARY_EPISODE_FOLDER_PATTERN_INVALID",
        /// The naming template contains an unmatched brace.
        TemplateBracesUnbalanced => "LIBRARY_TEMPLATE_BRACES_UNBALANCED",
        /// The naming template uses an unsupported token.
        TemplateTokenUnsupported => "LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED",
        /// Rename template is required.
        TemplateRequired => "LIBRARY_TEMPLATE_REQUIRED",
        /// Pending import path is missing or invalid.
        PendingImportPathInvalid => "LIBRARY_PENDING_IMPORT_PATH_INVALID",
        /// Pending import file is unavailable.
        PendingImportFileUnavailable => "LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE",
        /// Pending import path is not a file.
        PendingImportPathNotFile => "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE",
        /// Folder ownership conflicts cannot be bound or adopted.
        FolderOwnershipConflict => "LIBRARY_FOLDER_OWNERSHIP_CONFLICT",
        /// This pending import is already being resolved.
        PendingImportAlreadyBeingResolved => "LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED",
        /// Pending import path is a folder, not a file, so it cannot be bound to episodes; its stale title link was cleared, so reload pending imports and attach the folder to a title again.
        PendingImportPathFolderNotFileSoCannotBoundEpisodes => "LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES",
        /// Pending import id is required.
        PendingImportIdRequired => "LIBRARY_PENDING_IMPORT_ID_REQUIRED",
        /// One bulk ignore names more distinct pending imports than it accepts.
        /// Carries [`crate::error_reasons::library::PENDING_IMPORT_IGNORE_MAX_IDS_FACT`] and
        /// [`crate::error_reasons::library::PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT`].
        PendingImportIgnoreBatchTooLarge => "LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE",
        /// Pending import was not found.
        PendingImportNotFound => "LIBRARY_PENDING_IMPORT_NOT_FOUND",
        /// Pending import requires explicit episode binding.
        PendingImportRequiresExplicitEpisodeBinding => "LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING",
        /// A title identity is required.
        TitleIdentityRequired => "LIBRARY_TITLE_IDENTITY_REQUIRED",
        /// Title already exists in this library.
        TitleAlreadyExistsLibrary => "LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY",
        /// Pending import path is unavailable.
        PendingImportPathUnavailable => "LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE",
        /// Pending import path is not a file or directory.
        PendingImportPathNotFileDirectory => "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY",
        /// Pending import directory contains no files to attach.
        PendingImportDirectoryContainsNoFilesAttach => "LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH",
        /// Pending import path has no parent folder.
        PendingImportPathNoParentFolder => "LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER",
        /// Failed to attach pending import file to selected movie.
        FailedAttachPendingImportFileSelectedMovie => "LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE",
        /// Pending import does not have a known title.
        PendingImportDoesNotKnownTitle => "LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE",
        /// The collection does not belong to this title.
        CollectionDoesNotBelongTitle => "LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE",
        /// At least one episode must be selected.
        EpisodeSelectionRequired => "LIBRARY_EPISODE_SELECTION_REQUIRED",
        /// One or more selected episodes do not belong to the target title.
        OneMoreSelectedEpisodesDoNotBelongTargetTitle => "LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE",
        /// Failed to bind pending import file to selected episodes.
        FailedBindPendingImportFileSelectedEpisodes => "LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES",
        /// Recycle entry id is not a valid opaque id.
        RecycleEntryIdNotValidOpaqueId => "LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID",
        /// Refusing to delete or restore this file because it is a symlink.
        SymlinkRefused => "LIBRARY_SYMLINK_REFUSED",
        /// Refusing to delete or restore this file because it is not a regular file.
        RegularFileRequired => "LIBRARY_REGULAR_FILE_REQUIRED",
        /// Refusing to recycle this file because the recycle bin path is unsafe.
        RecycleBinPathUnsafe => "LIBRARY_RECYCLE_BIN_PATH_UNSAFE",
        /// Refusing to delete or restore this file because no configured media roots are available.
        MediaRootRequired => "LIBRARY_MEDIA_ROOT_REQUIRED",
        /// Refusing to restore this recycled file because its destination is occupied.
        DestinationOccupied => "LIBRARY_DESTINATION_OCCUPIED",
        /// At least one episode id is required.
        EpisodeIdRequired => "LIBRARY_EPISODE_ID_REQUIRED",
        /// Scoped policy deletion cannot remove directories.
        ScopedPolicyDeletionCannotRemoveDirectories => "LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES",
        /// Lifecycle deletion targets changed; re-evaluation required.
        LifecycleDeletionTargetsChanged => "LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED",
        /// Lifecycle deletion file changed; re-evaluation required.
        LifecycleDeletionFileChanged => "LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED",
        /// Lifecycle deletion fingerprint changed.
        LifecycleDeletionFingerprintChanged => "LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED",
        /// External subtitle was not found.
        ExternalSubtitleNotFound => "LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND",
        /// Only provider-backed downloaded subtitles can be blocklisted.
        OnlyProviderBackedDownloadedSubtitlesBlocklisted => "LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED",
        /// Media file was not found.
        MediaFileNotFound => "LIBRARY_MEDIA_FILE_NOT_FOUND",
        /// Recorded media path is outside its title's owned folder.
        RecordedMediaPathOutsideTitleSOwnedFolder => "LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER",
        /// Title folder overlaps another title; refusing media deletion.
        TitleFolderOverlapsAnotherTitle => "LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE",
        /// Recorded subtitle path is outside its title's owned folder.
        RecordedSubtitlePathOutsideTitleSOwnedFolder => "LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER",
        /// Recorded media path has no folder.
        RecordedMediaPathNoFolder => "LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER",
        /// Title has no recorded media.
        TitleNoRecordedMedia => "LIBRARY_TITLE_NO_RECORDED_MEDIA",
        /// Batch size must be positive.
        BatchSizeOutOfRange => "LIBRARY_BATCH_SIZE_OUT_OF_RANGE",
        /// Title directory is not a directory.
        TitleDirectoryNotDirectory => "LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY",
        /// Title has no owned folder.
        TitleNoOwnedFolder => "LIBRARY_TITLE_NO_OWNED_FOLDER",
        /// Owned folder is unavailable.
        OwnedFolderUnavailable => "LIBRARY_OWNED_FOLDER_UNAVAILABLE",
        /// Library scan is not supported for this facet.
        ScanUnsupported => "LIBRARY_SCAN_UNSUPPORTED",
        /// Title library scan is only supported for episodic titles.
        TitleLibraryScanOnlySupportedEpisodicTitles => "LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES",
        /// Selected folder is an organizing folder or mixed title layout; select the title folder containing its media.
        SelectedFolderOrganizingFolderMixedTitleLayout => "LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT",
        /// Media identity conflicts with the proposed title folder.
        MediaIdentityConflictsProposedTitleFolder => "LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER",
        /// Linked folder requires explicit ownership resolution before scanning.
        LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning => "LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING",
        /// Automatic title discovery depth limit reached.
        AutomaticTitleDiscoveryDepthLimitReached => "LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED",
        /// Destination folder contains an independent or unresolved title boundary.
        DestinationFolderContainsIndependentUnresolvedTitleBoundary => "LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY",
        /// At least one title is required for renaming.
        TitleRequired => "LIBRARY_TITLE_REQUIRED",
        /// Duplicate title id in rename request.
        TitleIdRenameRequestDuplicated => "LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED",
        /// A rename is already running for this title.
        RenameAlreadyRunning => "LIBRARY_RENAME_ALREADY_RUNNING",
        /// Refusing to delete this path because it has no parent directory.
        DeleteTargetParentRequired => "LIBRARY_DELETE_TARGET_PARENT_REQUIRED",
        /// Refusing to delete this path because it is outside the configured root folders.
        DeleteTargetOutsideRoots => "LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS",
        /// A configured root folder is invalid.
        ConfiguredRootFolderInvalid => "LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID",
        /// No configured root folders are available for safe deletion.
        NoRootFoldersUnavailable => "LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE",
        /// Path must be absolute.
        PathInvalid => "LIBRARY_PATH_INVALID",
        /// Path cannot escape its root.
        PathCannotEscapeRoot => "LIBRARY_PATH_CANNOT_ESCAPE_ROOT",
        /// Refusing to delete a directory from a single-file delete.
        DeleteTargetNotFile => "LIBRARY_DELETE_TARGET_NOT_FILE",
        /// The proposed rename path lies outside its library root.
        RenamePathOutsideRoot => "LIBRARY_RENAME_PATH_OUTSIDE_ROOT",
        /// The selected title folders overlap.
        RenameFoldersOverlap => "LIBRARY_RENAME_FOLDERS_OVERLAP",
        /// An Additional movie or its companion cannot safely follow a folder rename.
        RenameAdditionalFolderMoveBlocked => "LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED",
        /// The template optional group is invalid.
        TemplateOptionalGroupInvalid => "LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID",
        /// The folder is not a valid title boundary for scanning.
        ScanFolderBoundaryInvalid => "LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID",
        /// The requested default monitoring choice is not supported for the library's facet.
        DefaultMonitorTypeInvalid => "LIBRARY_DEFAULT_MONITOR_TYPE_INVALID",
        /// The library keeps an added quality profile's files beside the main profile's, so its file name template must use the quality profile token.
        TemplateQualityProfileTokenRequired => "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED",
        /// The file name template puts the quality profile token, or the optional group holding it, directly after a dot.
        TemplateQualityProfileTokenAfterDot => "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT",
    }
}
