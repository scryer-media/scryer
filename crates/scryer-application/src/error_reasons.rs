//! Stable conditions owned by application policy. Sentences remain display-only.

pub mod metadata_gateway {
    /// The system clock is outside the metadata gateway's request-signing window.
    pub const CLOCK_SKEW: &str = "METADATA_GATEWAY_CLOCK_SKEW";
    /// The gateway refused the request because every slot for that work is
    /// busy; it is transient and carries a retry hint when the gateway sends one.
    pub const QUEUE_FULL: &str = "METADATA_GATEWAY_QUEUE_FULL";
    pub const ALL: &[&str] = &[CLOCK_SKEW, QUEUE_FULL];
}

pub mod indexer_clients {
    /// Client management requires an authenticated interactive session.
    pub const INTERACTIVE_SESSION_REQUIRED: &str = "INDEXER_CLIENTS_INTERACTIVE_SESSION_REQUIRED";
    /// The acting user does not hold every application permission.
    pub const ALL_PERMISSIONS_REQUIRED: &str = "INDEXER_CLIENTS_ALL_PERMISSIONS_REQUIRED";
    /// A client whose key was revoked cannot be enabled until a key is rotated in.
    pub const ENABLE_REQUIRES_KEY: &str = "INDEXER_CLIENTS_ENABLE_REQUIRES_KEY";
    /// The submitted client key is malformed or does not verify.
    pub const KEY_INVALID: &str = "INDEXER_CLIENTS_KEY_INVALID";
    /// The client repository is unavailable in this runtime.
    pub const UNAVAILABLE: &str = "INDEXER_CLIENTS_UNAVAILABLE";
    /// A management target no longer exists.
    pub const NOT_FOUND: &str = "INDEXER_CLIENTS_NOT_FOUND";
    /// A concurrent management mutation changed the expected revision.
    pub const CONFIGURATION_CHANGED: &str = "INDEXER_CLIENTS_CONFIGURATION_CHANGED";
    /// A label is empty, too long, or contains a control character.
    pub const NAME_INVALID: &str = "INDEXER_CLIENTS_NAME_INVALID";
    /// A grant is duplicated, missing, targets a manager, or has an invalid category.
    pub const GRANT_INVALID: &str = "INDEXER_CLIENTS_GRANT_INVALID";
    /// The persistent revision counter cannot advance further.
    pub const REVISION_EXHAUSTED: &str = "INDEXER_CLIENTS_REVISION_EXHAUSTED";
    /// This client is not granted the requested compatibility protocol.
    pub const PROTOCOL_FORBIDDEN: &str = "INDEXER_CLIENTS_PROTOCOL_FORBIDDEN";
    /// No granted source can honor the complete operation and parameter set.
    pub const SEARCH_UNSUPPORTED: &str = "INDEXER_CLIENTS_SEARCH_UNSUPPORTED";
    /// A compatibility request contains a non-numeric category identifier.
    pub const CATEGORY_INVALID: &str = "INDEXER_CLIENTS_CATEGORY_INVALID";
    /// Source configuration changed while a page was being produced.
    pub const SOURCE_CHANGED: &str = "INDEXER_CLIENTS_SOURCE_CHANGED";
    /// Compatibility parameters cannot be parsed without changing their meaning.
    pub const REQUEST_INVALID: &str = "INDEXER_CLIENTS_REQUEST_INVALID";
    /// More than one credential transport supplied different key values.
    pub const CREDENTIALS_AMBIGUOUS: &str = "INDEXER_CLIENTS_CREDENTIALS_AMBIGUOUS";
    /// The retrieval reference is malformed, unauthenticated or no longer authorized.
    pub const REFERENCE_INVALID: &str = "INDEXER_CLIENTS_REFERENCE_INVALID";
    pub const ALL: &[&str] = &[
        INTERACTIVE_SESSION_REQUIRED,
        ALL_PERMISSIONS_REQUIRED,
        ENABLE_REQUIRES_KEY,
        KEY_INVALID,
        UNAVAILABLE,
        NOT_FOUND,
        CONFIGURATION_CHANGED,
        NAME_INVALID,
        GRANT_INVALID,
        REVISION_EXHAUSTED,
        PROTOCOL_FORBIDDEN,
        SEARCH_UNSUPPORTED,
        CATEGORY_INVALID,
        SOURCE_CHANGED,
        REQUEST_INVALID,
        CREDENTIALS_AMBIGUOUS,
        REFERENCE_INVALID,
    ];

    #[cfg(test)]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("INDEXER_CLIENTS_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

pub mod raw_search {
    /// Retaining the complete source page would exceed the shared byte budget.
    pub const RETAINED_STATE_FULL: &str = "RAW_SEARCH_RETAINED_STATE_FULL";
    /// The source returned a continuation already consumed by this generation.
    pub const CURSOR_REPEATED: &str = "RAW_SEARCH_CURSOR_REPEATED";
    /// The source continuation is empty or exceeds the existing cursor byte bound.
    pub const CURSOR_INVALID: &str = "RAW_SEARCH_CURSOR_INVALID";
    /// A requested offset cannot be represented by this server.
    pub const OFFSET_INVALID: &str = "RAW_SEARCH_OFFSET_INVALID";
    /// The owner explicitly cancelled this generation.
    pub const CANCELLED: &str = "RAW_SEARCH_CANCELLED";
    /// The requested earlier page must be rebuilt from upstream sources.
    pub const HISTORY_EXPIRED: &str = "RAW_SEARCH_HISTORY_EXPIRED";
    /// Every eligible source is currently limited by its existing quota rules.
    pub const ALL_SOURCES_LIMITED: &str = "RAW_SEARCH_ALL_SOURCES_LIMITED";
    /// No eligible source produced a successful response.
    pub const NO_SOURCE_SUCCEEDED: &str = "RAW_SEARCH_NO_SOURCE_SUCCEEDED";
    /// The raw search coordinator could not complete the page.
    pub const SEARCH_FAILED: &str = "RAW_SEARCH_FAILED";
    /// A plugin search asked for recent paging and an RSS catch-up marker at
    /// once; the host refuses it before the plugin runs.
    pub const RECENT_PAGING_WITH_RSS_CATCH_UP: &str = "RAW_SEARCH_RECENT_PAGING_WITH_RSS_CATCH_UP";
    pub const ALL: &[&str] = &[
        RETAINED_STATE_FULL,
        CURSOR_REPEATED,
        CURSOR_INVALID,
        OFFSET_INVALID,
        CANCELLED,
        HISTORY_EXPIRED,
        ALL_SOURCES_LIMITED,
        NO_SOURCE_SUCCEEDED,
        SEARCH_FAILED,
        RECENT_PAGING_WITH_RSS_CATCH_UP,
    ];

    #[cfg(test)]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("RAW_SEARCH_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

pub mod library {
    /// A condition a library request is refused on: one variant per condition, each with its stable wire code.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum LibraryReason {
        /// The library keeps an added quality profile's files beside the main profile's, so its file name template must use the quality profile token.
        TemplateQualityProfileTokenRequired,
        /// The file name template puts the quality profile token, or the optional group holding it, directly after a dot.
        TemplateQualityProfileTokenAfterDot,
        /// A library scan is already running.
        ScanAlreadyRunning,
        /// Library roots must be unique within a library.
        RootDuplicated,
        /// This library root is already used by another library.
        RootAlreadyAssigned,
        /// This library root cannot be used.
        RootCannotUsed,
        /// Library was not found.
        ResourceNotFound,
        /// Library name is required.
        NameRequired,
        /// Libraries require at least one root folder.
        RootRequired,
        /// A title under a root being removed is held by a location operation or an in-flight deletion.
        RootTitlesBusy,
        /// A stored library root was resubmitted by path without its id.
        RootIdRequired,
        /// An edit drops stored roots it did not list as removed. Carries
        /// [`ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT`] and
        /// [`ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT`].
        RootRemovalNotAcknowledged,
        /// An edit lists as removed a root it keeps or the library does not have.
        /// Carries [`ROOT_REMOVAL_MISMATCHED_IDS_FACT`].
        RootRemovalMismatch,
        /// One edit names the same stored root id more than once.
        RootIdDuplicated,
        /// Another library of the same facet already has this name.
        NameTaken,
        /// Default libraries cannot be deleted.
        DefaultLibrariesCannotDeleted,
        /// The library is already being deleted by a running job.
        DeletionAlreadyRunning,
        /// Library scan session was not found.
        ScanSessionNotFound,
        /// Library scan session is not cancelable.
        ScanCancelUnavailable,
        /// No library roots are configured for this media type.
        RootsNotConfigured,
        /// Library path is not a directory.
        PathNotDirectory,
        /// Default  library was not found.
        DefaultLibraryNotFound,
        /// Requested facet does not match title facet.
        RequestedFacetDoesNotMatchTitleFacet,
        /// Renamer_disabled.
        RenamerDisabled,
        /// Rename_stale_plan.
        RenameStalePlan,
        /// A title with files changes Library numbering only together with the
        /// rename that moves its files to the new numbering.
        NumberingChangeRequiresRename,
        /// The rename for the new Library numbering has a file it cannot move, so
        /// the numbering is left as it was.
        NumberingSwitchPlanBlocked,
        /// The episode layout for the title's new Library numbering could not be
        /// written, so its files are not recorded as following it.
        LayoutNotWritten,
        /// The episode layout for the title's new Library numbering could not be
        /// written, and putting the previous numbering back failed too: the new
        /// numbering stays saved without its layout, and no file moved.
        NumberingRestoreFailed,
        /// The pending import is not a first scan waiting for its Library
        /// numbering to be chosen.
        NumberingChoiceNotPending,
        /// Destination folder already contains other title folders; it is an organizing folder, not a title folder.
        FolderNotTitleBoundary,
        /// Refusing to delete or restore this path because it is outside the configured media roots.
        PathOutsideLibraryRoot,
        /// The path or naming template contains an invalid path component; use only relative, non-empty components other than . and ..
        PathComponentInvalid,
        /// The naming template must include an identity token.
        TemplateIdentityTokenRequired,
        /// Invalid episode folder optional group.
        EpisodeFolderOptionalGroupInvalid,
        /// Unclosed episode folder token.
        UnclosedEpisodeFolderToken,
        /// Invalid episode folder pattern.
        EpisodeFolderPatternInvalid,
        /// The naming template contains an unmatched brace.
        TemplateBracesUnbalanced,
        /// The naming template uses an unsupported token.
        TemplateTokenUnsupported,
        /// Rename template is required.
        TemplateRequired,
        /// Pending import path is missing or invalid.
        PendingImportPathInvalid,
        /// Pending import file is unavailable.
        PendingImportFileUnavailable,
        /// Pending import path is not a file.
        PendingImportPathNotFile,
        /// Folder ownership conflicts cannot be bound or adopted.
        FolderOwnershipConflict,
        /// This pending import is already being resolved.
        PendingImportAlreadyBeingResolved,
        /// Pending import path is a folder, not a file, so it cannot be bound to episodes; its stale title link was cleared, so reload pending imports and attach the folder to a title again.
        PendingImportPathFolderNotFileSoCannotBoundEpisodes,
        /// Pending import id is required.
        PendingImportIdRequired,
        /// One bulk ignore names more distinct pending imports than it accepts.
        /// Carries [`PENDING_IMPORT_IGNORE_MAX_IDS_FACT`] and
        /// [`PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT`].
        PendingImportIgnoreBatchTooLarge,
        /// Pending import was not found.
        PendingImportNotFound,
        /// Pending import requires explicit episode binding.
        PendingImportRequiresExplicitEpisodeBinding,
        /// A title identity is required.
        TitleIdentityRequired,
        /// Title already exists in this library.
        TitleAlreadyExistsLibrary,
        /// Pending import path is unavailable.
        PendingImportPathUnavailable,
        /// Pending import path is not a file or directory.
        PendingImportPathNotFileDirectory,
        /// Pending import directory contains no files to attach.
        PendingImportDirectoryContainsNoFilesAttach,
        /// Pending import path has no parent folder.
        PendingImportPathNoParentFolder,
        /// Failed to attach pending import file to selected movie.
        FailedAttachPendingImportFileSelectedMovie,
        /// Pending import does not have a known title.
        PendingImportDoesNotKnownTitle,
        /// The collection does not belong to this title.
        CollectionDoesNotBelongTitle,
        /// At least one episode must be selected.
        EpisodeSelectionRequired,
        /// One or more selected episodes do not belong to the target title.
        OneMoreSelectedEpisodesDoNotBelongTargetTitle,
        /// Failed to bind pending import file to selected episodes.
        FailedBindPendingImportFileSelectedEpisodes,
        /// Recycle entry id is not a valid opaque id.
        RecycleEntryIdNotValidOpaqueId,
        /// Refusing to delete or restore this file because it is a symlink.
        SymlinkRefused,
        /// Refusing to delete or restore this file because it is not a regular file.
        RegularFileRequired,
        /// Refusing to recycle this file because the recycle bin path is unsafe.
        RecycleBinPathUnsafe,
        /// Refusing to delete or restore this file because no configured media roots are available.
        MediaRootRequired,
        /// Refusing to restore this recycled file because its destination is occupied.
        DestinationOccupied,
        /// At least one episode id is required.
        EpisodeIdRequired,
        /// Scoped policy deletion cannot remove directories.
        ScopedPolicyDeletionCannotRemoveDirectories,
        /// Lifecycle deletion targets changed; re-evaluation required.
        LifecycleDeletionTargetsChanged,
        /// Lifecycle deletion file changed; re-evaluation required.
        LifecycleDeletionFileChanged,
        /// Lifecycle deletion fingerprint changed.
        LifecycleDeletionFingerprintChanged,
        /// External subtitle was not found.
        ExternalSubtitleNotFound,
        /// Only provider-backed downloaded subtitles can be blocklisted.
        OnlyProviderBackedDownloadedSubtitlesBlocklisted,
        /// Media file was not found.
        MediaFileNotFound,
        /// Recorded media path is outside its title's owned folder.
        RecordedMediaPathOutsideTitleSOwnedFolder,
        /// Title folder overlaps another title; refusing media deletion.
        TitleFolderOverlapsAnotherTitle,
        /// Recorded subtitle path is outside its title's owned folder.
        RecordedSubtitlePathOutsideTitleSOwnedFolder,
        /// Recorded media path has no folder.
        RecordedMediaPathNoFolder,
        /// Title has no recorded media.
        TitleNoRecordedMedia,
        /// Batch size must be positive.
        BatchSizeOutOfRange,
        /// Title directory is not a directory.
        TitleDirectoryNotDirectory,
        /// Title has no owned folder.
        TitleNoOwnedFolder,
        /// Owned folder is unavailable.
        OwnedFolderUnavailable,
        /// Library scan is not supported for this facet.
        ScanUnsupported,
        /// Title library scan is only supported for episodic titles.
        TitleLibraryScanOnlySupportedEpisodicTitles,
        /// Selected folder is an organizing folder or mixed title layout; select the title folder containing its media.
        SelectedFolderOrganizingFolderMixedTitleLayout,
        /// Media identity conflicts with the proposed title folder.
        MediaIdentityConflictsProposedTitleFolder,
        /// Linked folder requires explicit ownership resolution before scanning.
        LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning,
        /// Automatic title discovery depth limit reached.
        AutomaticTitleDiscoveryDepthLimitReached,
        /// Destination folder contains an independent or unresolved title boundary.
        DestinationFolderContainsIndependentUnresolvedTitleBoundary,
        /// At least one title is required for renaming.
        TitleRequired,
        /// Duplicate title id in rename request.
        TitleIdRenameRequestDuplicated,
        /// A rename is already running for this title.
        RenameAlreadyRunning,
        /// Refusing to delete this path because it has no parent directory.
        DeleteTargetParentRequired,
        /// Refusing to delete this path because it is outside the configured root folders.
        DeleteTargetOutsideRoots,
        /// A configured root folder is invalid.
        ConfiguredRootFolderInvalid,
        /// No configured root folders are available for safe deletion.
        NoRootFoldersUnavailable,
        /// Path must be absolute.
        PathInvalid,
        /// Path cannot escape its root.
        PathCannotEscapeRoot,
        /// Refusing to delete a directory from a single-file delete.
        DeleteTargetNotFile,
        /// The proposed rename path lies outside its library root.
        RenamePathOutsideRoot,
        /// The selected title folders overlap.
        RenameFoldersOverlap,
        /// The template optional group is invalid.
        TemplateOptionalGroupInvalid,
        /// The folder is not a valid title boundary for scanning.
        ScanFolderBoundaryInvalid,
        /// The requested default monitoring choice is not supported for the library's facet.
        DefaultMonitorTypeInvalid,
    }

    impl LibraryReason {
        /// Every variant, in the order the codes are listed.
        pub const ALL: [Self; 107] = [
            Self::TemplateQualityProfileTokenRequired,
            Self::TemplateQualityProfileTokenAfterDot,
            Self::ScanAlreadyRunning,
            Self::RootDuplicated,
            Self::RootAlreadyAssigned,
            Self::RootCannotUsed,
            Self::ResourceNotFound,
            Self::NameRequired,
            Self::RootRequired,
            Self::RootTitlesBusy,
            Self::RootIdRequired,
            Self::RootRemovalNotAcknowledged,
            Self::RootRemovalMismatch,
            Self::RootIdDuplicated,
            Self::NameTaken,
            Self::DefaultLibrariesCannotDeleted,
            Self::DeletionAlreadyRunning,
            Self::ScanSessionNotFound,
            Self::ScanCancelUnavailable,
            Self::RootsNotConfigured,
            Self::PathNotDirectory,
            Self::DefaultLibraryNotFound,
            Self::RequestedFacetDoesNotMatchTitleFacet,
            Self::RenamerDisabled,
            Self::RenameStalePlan,
            Self::NumberingChangeRequiresRename,
            Self::NumberingSwitchPlanBlocked,
            Self::LayoutNotWritten,
            Self::NumberingRestoreFailed,
            Self::NumberingChoiceNotPending,
            Self::FolderNotTitleBoundary,
            Self::PathOutsideLibraryRoot,
            Self::PathComponentInvalid,
            Self::TemplateIdentityTokenRequired,
            Self::EpisodeFolderOptionalGroupInvalid,
            Self::UnclosedEpisodeFolderToken,
            Self::EpisodeFolderPatternInvalid,
            Self::TemplateBracesUnbalanced,
            Self::TemplateTokenUnsupported,
            Self::TemplateRequired,
            Self::PendingImportPathInvalid,
            Self::PendingImportFileUnavailable,
            Self::PendingImportPathNotFile,
            Self::FolderOwnershipConflict,
            Self::PendingImportAlreadyBeingResolved,
            Self::PendingImportPathFolderNotFileSoCannotBoundEpisodes,
            Self::PendingImportIdRequired,
            Self::PendingImportIgnoreBatchTooLarge,
            Self::PendingImportNotFound,
            Self::PendingImportRequiresExplicitEpisodeBinding,
            Self::TitleIdentityRequired,
            Self::TitleAlreadyExistsLibrary,
            Self::PendingImportPathUnavailable,
            Self::PendingImportPathNotFileDirectory,
            Self::PendingImportDirectoryContainsNoFilesAttach,
            Self::PendingImportPathNoParentFolder,
            Self::FailedAttachPendingImportFileSelectedMovie,
            Self::PendingImportDoesNotKnownTitle,
            Self::CollectionDoesNotBelongTitle,
            Self::EpisodeSelectionRequired,
            Self::OneMoreSelectedEpisodesDoNotBelongTargetTitle,
            Self::FailedBindPendingImportFileSelectedEpisodes,
            Self::RecycleEntryIdNotValidOpaqueId,
            Self::SymlinkRefused,
            Self::RegularFileRequired,
            Self::RecycleBinPathUnsafe,
            Self::MediaRootRequired,
            Self::DestinationOccupied,
            Self::EpisodeIdRequired,
            Self::ScopedPolicyDeletionCannotRemoveDirectories,
            Self::LifecycleDeletionTargetsChanged,
            Self::LifecycleDeletionFileChanged,
            Self::LifecycleDeletionFingerprintChanged,
            Self::ExternalSubtitleNotFound,
            Self::OnlyProviderBackedDownloadedSubtitlesBlocklisted,
            Self::MediaFileNotFound,
            Self::RecordedMediaPathOutsideTitleSOwnedFolder,
            Self::TitleFolderOverlapsAnotherTitle,
            Self::RecordedSubtitlePathOutsideTitleSOwnedFolder,
            Self::RecordedMediaPathNoFolder,
            Self::TitleNoRecordedMedia,
            Self::BatchSizeOutOfRange,
            Self::TitleDirectoryNotDirectory,
            Self::TitleNoOwnedFolder,
            Self::OwnedFolderUnavailable,
            Self::ScanUnsupported,
            Self::TitleLibraryScanOnlySupportedEpisodicTitles,
            Self::SelectedFolderOrganizingFolderMixedTitleLayout,
            Self::MediaIdentityConflictsProposedTitleFolder,
            Self::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning,
            Self::AutomaticTitleDiscoveryDepthLimitReached,
            Self::DestinationFolderContainsIndependentUnresolvedTitleBoundary,
            Self::TitleRequired,
            Self::TitleIdRenameRequestDuplicated,
            Self::RenameAlreadyRunning,
            Self::DeleteTargetParentRequired,
            Self::DeleteTargetOutsideRoots,
            Self::ConfiguredRootFolderInvalid,
            Self::NoRootFoldersUnavailable,
            Self::PathInvalid,
            Self::PathCannotEscapeRoot,
            Self::DeleteTargetNotFile,
            Self::RenamePathOutsideRoot,
            Self::RenameFoldersOverlap,
            Self::TemplateOptionalGroupInvalid,
            Self::ScanFolderBoundaryInvalid,
            Self::DefaultMonitorTypeInvalid,
        ];

        /// The stable wire code.
        pub const fn code(self) -> &'static str {
            match self {
                Self::TemplateQualityProfileTokenRequired => {
                    "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED"
                }
                Self::TemplateQualityProfileTokenAfterDot => {
                    "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT"
                }
                Self::ScanAlreadyRunning => "LIBRARY_SCAN_ALREADY_RUNNING",
                Self::RootDuplicated => "LIBRARY_ROOT_DUPLICATED",
                Self::RootAlreadyAssigned => "LIBRARY_ROOT_ALREADY_ASSIGNED",
                Self::RootCannotUsed => "LIBRARY_ROOT_CANNOT_USED",
                Self::ResourceNotFound => "LIBRARY_RESOURCE_NOT_FOUND",
                Self::NameRequired => "LIBRARY_NAME_REQUIRED",
                Self::RootRequired => "LIBRARY_ROOT_REQUIRED",
                Self::RootTitlesBusy => "LIBRARY_ROOT_TITLES_BUSY",
                Self::RootIdRequired => "LIBRARY_ROOT_ID_REQUIRED",
                Self::RootRemovalNotAcknowledged => "LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED",
                Self::RootRemovalMismatch => "LIBRARY_ROOT_REMOVAL_MISMATCH",
                Self::RootIdDuplicated => "LIBRARY_ROOT_ID_DUPLICATED",
                Self::NameTaken => "LIBRARY_NAME_TAKEN",
                Self::DefaultLibrariesCannotDeleted => "LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED",
                Self::DeletionAlreadyRunning => "LIBRARY_DELETION_ALREADY_RUNNING",
                Self::ScanSessionNotFound => "LIBRARY_SCAN_SESSION_NOT_FOUND",
                Self::ScanCancelUnavailable => "LIBRARY_SCAN_CANCEL_UNAVAILABLE",
                Self::RootsNotConfigured => "LIBRARY_ROOTS_NOT_CONFIGURED",
                Self::PathNotDirectory => "LIBRARY_PATH_NOT_DIRECTORY",
                Self::DefaultLibraryNotFound => "LIBRARY_DEFAULT_LIBRARY_NOT_FOUND",
                Self::RequestedFacetDoesNotMatchTitleFacet => {
                    "LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET"
                }
                Self::RenamerDisabled => "LIBRARY_RENAMER_DISABLED",
                Self::RenameStalePlan => "LIBRARY_RENAME_STALE_PLAN",
                Self::NumberingChangeRequiresRename => "LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME",
                Self::NumberingSwitchPlanBlocked => "LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED",
                Self::LayoutNotWritten => "LIBRARY_LAYOUT_NOT_WRITTEN",
                Self::NumberingRestoreFailed => "LIBRARY_NUMBERING_RESTORE_FAILED",
                Self::NumberingChoiceNotPending => "LIBRARY_NUMBERING_CHOICE_NOT_PENDING",
                Self::FolderNotTitleBoundary => "LIBRARY_FOLDER_NOT_TITLE_BOUNDARY",
                Self::PathOutsideLibraryRoot => "LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT",
                Self::PathComponentInvalid => "LIBRARY_PATH_COMPONENT_INVALID",
                Self::TemplateIdentityTokenRequired => "LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED",
                Self::EpisodeFolderOptionalGroupInvalid => {
                    "LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID"
                }
                Self::UnclosedEpisodeFolderToken => "LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN",
                Self::EpisodeFolderPatternInvalid => "LIBRARY_EPISODE_FOLDER_PATTERN_INVALID",
                Self::TemplateBracesUnbalanced => "LIBRARY_TEMPLATE_BRACES_UNBALANCED",
                Self::TemplateTokenUnsupported => "LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED",
                Self::TemplateRequired => "LIBRARY_TEMPLATE_REQUIRED",
                Self::PendingImportPathInvalid => "LIBRARY_PENDING_IMPORT_PATH_INVALID",
                Self::PendingImportFileUnavailable => "LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE",
                Self::PendingImportPathNotFile => "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE",
                Self::FolderOwnershipConflict => "LIBRARY_FOLDER_OWNERSHIP_CONFLICT",
                Self::PendingImportAlreadyBeingResolved => {
                    "LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED"
                }
                Self::PendingImportPathFolderNotFileSoCannotBoundEpisodes => {
                    "LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES"
                }
                Self::PendingImportIdRequired => "LIBRARY_PENDING_IMPORT_ID_REQUIRED",
                Self::PendingImportIgnoreBatchTooLarge => {
                    "LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE"
                }
                Self::PendingImportNotFound => "LIBRARY_PENDING_IMPORT_NOT_FOUND",
                Self::PendingImportRequiresExplicitEpisodeBinding => {
                    "LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING"
                }
                Self::TitleIdentityRequired => "LIBRARY_TITLE_IDENTITY_REQUIRED",
                Self::TitleAlreadyExistsLibrary => "LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY",
                Self::PendingImportPathUnavailable => "LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE",
                Self::PendingImportPathNotFileDirectory => {
                    "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY"
                }
                Self::PendingImportDirectoryContainsNoFilesAttach => {
                    "LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH"
                }
                Self::PendingImportPathNoParentFolder => {
                    "LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER"
                }
                Self::FailedAttachPendingImportFileSelectedMovie => {
                    "LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE"
                }
                Self::PendingImportDoesNotKnownTitle => {
                    "LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE"
                }
                Self::CollectionDoesNotBelongTitle => "LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE",
                Self::EpisodeSelectionRequired => "LIBRARY_EPISODE_SELECTION_REQUIRED",
                Self::OneMoreSelectedEpisodesDoNotBelongTargetTitle => {
                    "LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE"
                }
                Self::FailedBindPendingImportFileSelectedEpisodes => {
                    "LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES"
                }
                Self::RecycleEntryIdNotValidOpaqueId => {
                    "LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID"
                }
                Self::SymlinkRefused => "LIBRARY_SYMLINK_REFUSED",
                Self::RegularFileRequired => "LIBRARY_REGULAR_FILE_REQUIRED",
                Self::RecycleBinPathUnsafe => "LIBRARY_RECYCLE_BIN_PATH_UNSAFE",
                Self::MediaRootRequired => "LIBRARY_MEDIA_ROOT_REQUIRED",
                Self::DestinationOccupied => "LIBRARY_DESTINATION_OCCUPIED",
                Self::EpisodeIdRequired => "LIBRARY_EPISODE_ID_REQUIRED",
                Self::ScopedPolicyDeletionCannotRemoveDirectories => {
                    "LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES"
                }
                Self::LifecycleDeletionTargetsChanged => {
                    "LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED"
                }
                Self::LifecycleDeletionFileChanged => "LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED",
                Self::LifecycleDeletionFingerprintChanged => {
                    "LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED"
                }
                Self::ExternalSubtitleNotFound => "LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND",
                Self::OnlyProviderBackedDownloadedSubtitlesBlocklisted => {
                    "LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED"
                }
                Self::MediaFileNotFound => "LIBRARY_MEDIA_FILE_NOT_FOUND",
                Self::RecordedMediaPathOutsideTitleSOwnedFolder => {
                    "LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER"
                }
                Self::TitleFolderOverlapsAnotherTitle => {
                    "LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE"
                }
                Self::RecordedSubtitlePathOutsideTitleSOwnedFolder => {
                    "LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER"
                }
                Self::RecordedMediaPathNoFolder => "LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER",
                Self::TitleNoRecordedMedia => "LIBRARY_TITLE_NO_RECORDED_MEDIA",
                Self::BatchSizeOutOfRange => "LIBRARY_BATCH_SIZE_OUT_OF_RANGE",
                Self::TitleDirectoryNotDirectory => "LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY",
                Self::TitleNoOwnedFolder => "LIBRARY_TITLE_NO_OWNED_FOLDER",
                Self::OwnedFolderUnavailable => "LIBRARY_OWNED_FOLDER_UNAVAILABLE",
                Self::ScanUnsupported => "LIBRARY_SCAN_UNSUPPORTED",
                Self::TitleLibraryScanOnlySupportedEpisodicTitles => {
                    "LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES"
                }
                Self::SelectedFolderOrganizingFolderMixedTitleLayout => {
                    "LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT"
                }
                Self::MediaIdentityConflictsProposedTitleFolder => {
                    "LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER"
                }
                Self::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning => {
                    "LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING"
                }
                Self::AutomaticTitleDiscoveryDepthLimitReached => {
                    "LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED"
                }
                Self::DestinationFolderContainsIndependentUnresolvedTitleBoundary => {
                    "LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY"
                }
                Self::TitleRequired => "LIBRARY_TITLE_REQUIRED",
                Self::TitleIdRenameRequestDuplicated => {
                    "LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED"
                }
                Self::RenameAlreadyRunning => "LIBRARY_RENAME_ALREADY_RUNNING",
                Self::DeleteTargetParentRequired => "LIBRARY_DELETE_TARGET_PARENT_REQUIRED",
                Self::DeleteTargetOutsideRoots => "LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS",
                Self::ConfiguredRootFolderInvalid => "LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID",
                Self::NoRootFoldersUnavailable => "LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE",
                Self::PathInvalid => "LIBRARY_PATH_INVALID",
                Self::PathCannotEscapeRoot => "LIBRARY_PATH_CANNOT_ESCAPE_ROOT",
                Self::DeleteTargetNotFile => "LIBRARY_DELETE_TARGET_NOT_FILE",
                Self::RenamePathOutsideRoot => "LIBRARY_RENAME_PATH_OUTSIDE_ROOT",
                Self::RenameFoldersOverlap => "LIBRARY_RENAME_FOLDERS_OVERLAP",
                Self::TemplateOptionalGroupInvalid => "LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID",
                Self::ScanFolderBoundaryInvalid => "LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID",
                Self::DefaultMonitorTypeInvalid => "LIBRARY_DEFAULT_MONITOR_TYPE_INVALID",
            }
        }

        /// The variant a code names; `None` for a code this build does not know.
        pub fn from_code(code: &str) -> Option<Self> {
            Self::ALL.into_iter().find(|variant| variant.code() == code)
        }
    }

    /// The code of [`LibraryReason::ScanAlreadyRunning`].
    pub const SCAN_ALREADY_RUNNING: &str = LibraryReason::ScanAlreadyRunning.code();
    /// The code of [`LibraryReason::RootDuplicated`].
    pub const ROOT_DUPLICATED: &str = LibraryReason::RootDuplicated.code();
    /// The code of [`LibraryReason::RootAlreadyAssigned`].
    pub const ROOT_ALREADY_ASSIGNED: &str = LibraryReason::RootAlreadyAssigned.code();
    /// The code of [`LibraryReason::RootCannotUsed`].
    pub const ROOT_CANNOT_USED: &str = LibraryReason::RootCannotUsed.code();
    /// The code of [`LibraryReason::ResourceNotFound`].
    pub const RESOURCE_NOT_FOUND: &str = LibraryReason::ResourceNotFound.code();
    /// The code of [`LibraryReason::NameRequired`].
    pub const NAME_REQUIRED: &str = LibraryReason::NameRequired.code();
    /// The code of [`LibraryReason::RootRequired`].
    pub const ROOT_REQUIRED: &str = LibraryReason::RootRequired.code();
    /// The code of [`LibraryReason::RootTitlesBusy`].
    pub const ROOT_TITLES_BUSY: &str = LibraryReason::RootTitlesBusy.code();
    /// The code of [`LibraryReason::RootIdRequired`].
    pub const ROOT_ID_REQUIRED: &str = LibraryReason::RootIdRequired.code();
    /// The code of [`LibraryReason::RootRemovalNotAcknowledged`].
    pub const ROOT_REMOVAL_NOT_ACKNOWLEDGED: &str =
        LibraryReason::RootRemovalNotAcknowledged.code();
    /// The code of [`LibraryReason::RootRemovalMismatch`].
    pub const ROOT_REMOVAL_MISMATCH: &str = LibraryReason::RootRemovalMismatch.code();
    /// The code of [`LibraryReason::RootIdDuplicated`].
    pub const ROOT_ID_DUPLICATED: &str = LibraryReason::RootIdDuplicated.code();
    /// The code of [`LibraryReason::NameTaken`].
    pub const NAME_TAKEN: &str = LibraryReason::NameTaken.code();
    /// The code of [`LibraryReason::DefaultLibrariesCannotDeleted`].
    pub const DEFAULT_LIBRARIES_CANNOT_DELETED: &str =
        LibraryReason::DefaultLibrariesCannotDeleted.code();
    /// The code of [`LibraryReason::DeletionAlreadyRunning`].
    pub const DELETION_ALREADY_RUNNING: &str = LibraryReason::DeletionAlreadyRunning.code();
    /// The code of [`LibraryReason::ScanSessionNotFound`].
    pub const SCAN_SESSION_NOT_FOUND: &str = LibraryReason::ScanSessionNotFound.code();
    /// The code of [`LibraryReason::ScanCancelUnavailable`].
    pub const SCAN_CANCEL_UNAVAILABLE: &str = LibraryReason::ScanCancelUnavailable.code();
    /// The code of [`LibraryReason::RootsNotConfigured`].
    pub const ROOTS_NOT_CONFIGURED: &str = LibraryReason::RootsNotConfigured.code();
    /// The code of [`LibraryReason::PathNotDirectory`].
    pub const PATH_NOT_DIRECTORY: &str = LibraryReason::PathNotDirectory.code();
    /// The code of [`LibraryReason::DefaultLibraryNotFound`].
    pub const DEFAULT_LIBRARY_NOT_FOUND: &str = LibraryReason::DefaultLibraryNotFound.code();
    /// The code of [`LibraryReason::RequestedFacetDoesNotMatchTitleFacet`].
    pub const REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET: &str =
        LibraryReason::RequestedFacetDoesNotMatchTitleFacet.code();
    /// The code of [`LibraryReason::RenamerDisabled`].
    pub const RENAMER_DISABLED: &str = LibraryReason::RenamerDisabled.code();
    /// The code of [`LibraryReason::RenameStalePlan`].
    pub const RENAME_STALE_PLAN: &str = LibraryReason::RenameStalePlan.code();
    /// The code of [`LibraryReason::NumberingChangeRequiresRename`].
    pub const NUMBERING_CHANGE_REQUIRES_RENAME: &str =
        LibraryReason::NumberingChangeRequiresRename.code();
    /// The code of [`LibraryReason::NumberingSwitchPlanBlocked`].
    pub const NUMBERING_SWITCH_PLAN_BLOCKED: &str =
        LibraryReason::NumberingSwitchPlanBlocked.code();
    /// The code of [`LibraryReason::LayoutNotWritten`].
    pub const LAYOUT_NOT_WRITTEN: &str = LibraryReason::LayoutNotWritten.code();
    /// The code of [`LibraryReason::NumberingRestoreFailed`].
    pub const NUMBERING_RESTORE_FAILED: &str = LibraryReason::NumberingRestoreFailed.code();
    /// The code of [`LibraryReason::NumberingChoiceNotPending`].
    pub const NUMBERING_CHOICE_NOT_PENDING: &str = LibraryReason::NumberingChoiceNotPending.code();
    /// The code of [`LibraryReason::FolderNotTitleBoundary`].
    pub const FOLDER_NOT_TITLE_BOUNDARY: &str = LibraryReason::FolderNotTitleBoundary.code();
    /// The code of [`LibraryReason::PathOutsideLibraryRoot`].
    pub const PATH_OUTSIDE_LIBRARY_ROOT: &str = LibraryReason::PathOutsideLibraryRoot.code();
    /// The code of [`LibraryReason::PathComponentInvalid`].
    pub const PATH_COMPONENT_INVALID: &str = LibraryReason::PathComponentInvalid.code();
    /// The code of [`LibraryReason::TemplateIdentityTokenRequired`].
    pub const TEMPLATE_IDENTITY_TOKEN_REQUIRED: &str =
        LibraryReason::TemplateIdentityTokenRequired.code();
    /// The code of [`LibraryReason::EpisodeFolderOptionalGroupInvalid`].
    pub const EPISODE_FOLDER_OPTIONAL_GROUP_INVALID: &str =
        LibraryReason::EpisodeFolderOptionalGroupInvalid.code();
    /// The code of [`LibraryReason::UnclosedEpisodeFolderToken`].
    pub const UNCLOSED_EPISODE_FOLDER_TOKEN: &str =
        LibraryReason::UnclosedEpisodeFolderToken.code();
    /// The code of [`LibraryReason::EpisodeFolderPatternInvalid`].
    pub const EPISODE_FOLDER_PATTERN_INVALID: &str =
        LibraryReason::EpisodeFolderPatternInvalid.code();
    /// The code of [`LibraryReason::TemplateBracesUnbalanced`].
    pub const TEMPLATE_BRACES_UNBALANCED: &str = LibraryReason::TemplateBracesUnbalanced.code();
    /// The code of [`LibraryReason::TemplateTokenUnsupported`].
    pub const TEMPLATE_TOKEN_UNSUPPORTED: &str = LibraryReason::TemplateTokenUnsupported.code();
    /// The code of [`LibraryReason::TemplateRequired`].
    pub const TEMPLATE_REQUIRED: &str = LibraryReason::TemplateRequired.code();
    /// The code of [`LibraryReason::PendingImportPathInvalid`].
    pub const PENDING_IMPORT_PATH_INVALID: &str = LibraryReason::PendingImportPathInvalid.code();
    /// The code of [`LibraryReason::PendingImportFileUnavailable`].
    pub const PENDING_IMPORT_FILE_UNAVAILABLE: &str =
        LibraryReason::PendingImportFileUnavailable.code();
    /// The code of [`LibraryReason::PendingImportPathNotFile`].
    pub const PENDING_IMPORT_PATH_NOT_FILE: &str = LibraryReason::PendingImportPathNotFile.code();
    /// The code of [`LibraryReason::FolderOwnershipConflict`].
    pub const FOLDER_OWNERSHIP_CONFLICT: &str = LibraryReason::FolderOwnershipConflict.code();
    /// The code of [`LibraryReason::PendingImportAlreadyBeingResolved`].
    pub const PENDING_IMPORT_ALREADY_BEING_RESOLVED: &str =
        LibraryReason::PendingImportAlreadyBeingResolved.code();
    /// The code of [`LibraryReason::PendingImportPathFolderNotFileSoCannotBoundEpisodes`].
    pub const PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES: &str =
        LibraryReason::PendingImportPathFolderNotFileSoCannotBoundEpisodes.code();
    /// The code of [`LibraryReason::PendingImportIdRequired`].
    pub const PENDING_IMPORT_ID_REQUIRED: &str = LibraryReason::PendingImportIdRequired.code();
    /// The code of [`LibraryReason::PendingImportIgnoreBatchTooLarge`].
    pub const PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE: &str =
        LibraryReason::PendingImportIgnoreBatchTooLarge.code();
    /// The code of [`LibraryReason::PendingImportNotFound`].
    pub const PENDING_IMPORT_NOT_FOUND: &str = LibraryReason::PendingImportNotFound.code();
    /// The code of [`LibraryReason::PendingImportRequiresExplicitEpisodeBinding`].
    pub const PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING: &str =
        LibraryReason::PendingImportRequiresExplicitEpisodeBinding.code();
    /// The code of [`LibraryReason::TitleIdentityRequired`].
    pub const TITLE_IDENTITY_REQUIRED: &str = LibraryReason::TitleIdentityRequired.code();
    /// The code of [`LibraryReason::TitleAlreadyExistsLibrary`].
    pub const TITLE_ALREADY_EXISTS_LIBRARY: &str = LibraryReason::TitleAlreadyExistsLibrary.code();
    /// The code of [`LibraryReason::PendingImportPathUnavailable`].
    pub const PENDING_IMPORT_PATH_UNAVAILABLE: &str =
        LibraryReason::PendingImportPathUnavailable.code();
    /// The code of [`LibraryReason::PendingImportPathNotFileDirectory`].
    pub const PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY: &str =
        LibraryReason::PendingImportPathNotFileDirectory.code();
    /// The code of [`LibraryReason::PendingImportDirectoryContainsNoFilesAttach`].
    pub const PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH: &str =
        LibraryReason::PendingImportDirectoryContainsNoFilesAttach.code();
    /// The code of [`LibraryReason::PendingImportPathNoParentFolder`].
    pub const PENDING_IMPORT_PATH_NO_PARENT_FOLDER: &str =
        LibraryReason::PendingImportPathNoParentFolder.code();
    /// The code of [`LibraryReason::FailedAttachPendingImportFileSelectedMovie`].
    pub const FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE: &str =
        LibraryReason::FailedAttachPendingImportFileSelectedMovie.code();
    /// The code of [`LibraryReason::PendingImportDoesNotKnownTitle`].
    pub const PENDING_IMPORT_DOES_NOT_KNOWN_TITLE: &str =
        LibraryReason::PendingImportDoesNotKnownTitle.code();
    /// The code of [`LibraryReason::CollectionDoesNotBelongTitle`].
    pub const COLLECTION_DOES_NOT_BELONG_TITLE: &str =
        LibraryReason::CollectionDoesNotBelongTitle.code();
    /// The code of [`LibraryReason::EpisodeSelectionRequired`].
    pub const EPISODE_SELECTION_REQUIRED: &str = LibraryReason::EpisodeSelectionRequired.code();
    /// The code of [`LibraryReason::OneMoreSelectedEpisodesDoNotBelongTargetTitle`].
    pub const ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE: &str =
        LibraryReason::OneMoreSelectedEpisodesDoNotBelongTargetTitle.code();
    /// The code of [`LibraryReason::FailedBindPendingImportFileSelectedEpisodes`].
    pub const FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES: &str =
        LibraryReason::FailedBindPendingImportFileSelectedEpisodes.code();
    /// The code of [`LibraryReason::RecycleEntryIdNotValidOpaqueId`].
    pub const RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID: &str =
        LibraryReason::RecycleEntryIdNotValidOpaqueId.code();
    /// The code of [`LibraryReason::SymlinkRefused`].
    pub const SYMLINK_REFUSED: &str = LibraryReason::SymlinkRefused.code();
    /// The code of [`LibraryReason::RegularFileRequired`].
    pub const REGULAR_FILE_REQUIRED: &str = LibraryReason::RegularFileRequired.code();
    /// The code of [`LibraryReason::RecycleBinPathUnsafe`].
    pub const RECYCLE_BIN_PATH_UNSAFE: &str = LibraryReason::RecycleBinPathUnsafe.code();
    /// The code of [`LibraryReason::MediaRootRequired`].
    pub const MEDIA_ROOT_REQUIRED: &str = LibraryReason::MediaRootRequired.code();
    /// The code of [`LibraryReason::DestinationOccupied`].
    pub const DESTINATION_OCCUPIED: &str = LibraryReason::DestinationOccupied.code();
    /// The code of [`LibraryReason::EpisodeIdRequired`].
    pub const EPISODE_ID_REQUIRED: &str = LibraryReason::EpisodeIdRequired.code();
    /// The code of [`LibraryReason::ScopedPolicyDeletionCannotRemoveDirectories`].
    pub const SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES: &str =
        LibraryReason::ScopedPolicyDeletionCannotRemoveDirectories.code();
    /// The code of [`LibraryReason::LifecycleDeletionTargetsChanged`].
    pub const LIFECYCLE_DELETION_TARGETS_CHANGED: &str =
        LibraryReason::LifecycleDeletionTargetsChanged.code();
    /// The code of [`LibraryReason::LifecycleDeletionFileChanged`].
    pub const LIFECYCLE_DELETION_FILE_CHANGED: &str =
        LibraryReason::LifecycleDeletionFileChanged.code();
    /// The code of [`LibraryReason::LifecycleDeletionFingerprintChanged`].
    pub const LIFECYCLE_DELETION_FINGERPRINT_CHANGED: &str =
        LibraryReason::LifecycleDeletionFingerprintChanged.code();
    /// The code of [`LibraryReason::ExternalSubtitleNotFound`].
    pub const EXTERNAL_SUBTITLE_NOT_FOUND: &str = LibraryReason::ExternalSubtitleNotFound.code();
    /// The code of [`LibraryReason::OnlyProviderBackedDownloadedSubtitlesBlocklisted`].
    pub const ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED: &str =
        LibraryReason::OnlyProviderBackedDownloadedSubtitlesBlocklisted.code();
    /// The code of [`LibraryReason::MediaFileNotFound`].
    pub const MEDIA_FILE_NOT_FOUND: &str = LibraryReason::MediaFileNotFound.code();
    /// The code of [`LibraryReason::RecordedMediaPathOutsideTitleSOwnedFolder`].
    pub const RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER: &str =
        LibraryReason::RecordedMediaPathOutsideTitleSOwnedFolder.code();
    /// The code of [`LibraryReason::TitleFolderOverlapsAnotherTitle`].
    pub const TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE: &str =
        LibraryReason::TitleFolderOverlapsAnotherTitle.code();
    /// The code of [`LibraryReason::RecordedSubtitlePathOutsideTitleSOwnedFolder`].
    pub const RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER: &str =
        LibraryReason::RecordedSubtitlePathOutsideTitleSOwnedFolder.code();
    /// The code of [`LibraryReason::RecordedMediaPathNoFolder`].
    pub const RECORDED_MEDIA_PATH_NO_FOLDER: &str = LibraryReason::RecordedMediaPathNoFolder.code();
    /// The code of [`LibraryReason::TitleNoRecordedMedia`].
    pub const TITLE_NO_RECORDED_MEDIA: &str = LibraryReason::TitleNoRecordedMedia.code();
    /// The code of [`LibraryReason::BatchSizeOutOfRange`].
    pub const BATCH_SIZE_OUT_OF_RANGE: &str = LibraryReason::BatchSizeOutOfRange.code();
    /// The code of [`LibraryReason::TitleDirectoryNotDirectory`].
    pub const TITLE_DIRECTORY_NOT_DIRECTORY: &str =
        LibraryReason::TitleDirectoryNotDirectory.code();
    /// The code of [`LibraryReason::TitleNoOwnedFolder`].
    pub const TITLE_NO_OWNED_FOLDER: &str = LibraryReason::TitleNoOwnedFolder.code();
    /// The code of [`LibraryReason::OwnedFolderUnavailable`].
    pub const OWNED_FOLDER_UNAVAILABLE: &str = LibraryReason::OwnedFolderUnavailable.code();
    /// The code of [`LibraryReason::ScanUnsupported`].
    pub const SCAN_UNSUPPORTED: &str = LibraryReason::ScanUnsupported.code();
    /// The code of [`LibraryReason::TitleLibraryScanOnlySupportedEpisodicTitles`].
    pub const TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES: &str =
        LibraryReason::TitleLibraryScanOnlySupportedEpisodicTitles.code();
    /// The code of [`LibraryReason::SelectedFolderOrganizingFolderMixedTitleLayout`].
    pub const SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT: &str =
        LibraryReason::SelectedFolderOrganizingFolderMixedTitleLayout.code();
    /// The code of [`LibraryReason::MediaIdentityConflictsProposedTitleFolder`].
    pub const MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER: &str =
        LibraryReason::MediaIdentityConflictsProposedTitleFolder.code();
    /// The code of [`LibraryReason::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning`].
    pub const LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING: &str =
        LibraryReason::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning.code();
    /// A linked title folder points at a library root, at a folder that holds
    /// one, or at a folder inside one, so it is not converted.
    pub const LINKED_FOLDER_TARGET_IN_LIBRARY: &str =
        crate::LinkedFolderReason::TargetInLibrary.code();
    /// A linked title folder points at a title's recorded folder, at a folder
    /// inside one, or at a folder that holds one, so it is not converted.
    pub const LINKED_FOLDER_TARGET_IN_TITLE_FOLDER: &str =
        crate::LinkedFolderReason::TargetInTitleFolder.code();
    /// The folder a linked title folder points at cannot be read.
    pub const LINKED_FOLDER_TARGET_UNAVAILABLE: &str =
        crate::LinkedFolderReason::TargetUnavailable.code();
    /// The library's filesystem cannot hold the links a linked title folder
    /// is converted into.
    pub const LINKED_FOLDER_LINKS_NOT_SUPPORTED: &str =
        crate::LinkedFolderReason::LinksNotSupported.code();
    /// Converting a linked title folder failed and was undone.
    pub const LINKED_FOLDER_CONVERSION_FAILED: &str =
        crate::LinkedFolderReason::ConversionFailed.code();
    /// The code of [`LibraryReason::AutomaticTitleDiscoveryDepthLimitReached`].
    pub const AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED: &str =
        LibraryReason::AutomaticTitleDiscoveryDepthLimitReached.code();
    /// The code of [`LibraryReason::DestinationFolderContainsIndependentUnresolvedTitleBoundary`].
    pub const DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY: &str =
        LibraryReason::DestinationFolderContainsIndependentUnresolvedTitleBoundary.code();
    /// The code of [`LibraryReason::TitleRequired`].
    pub const TITLE_REQUIRED: &str = LibraryReason::TitleRequired.code();
    /// The code of [`LibraryReason::TitleIdRenameRequestDuplicated`].
    pub const TITLE_ID_RENAME_REQUEST_DUPLICATED: &str =
        LibraryReason::TitleIdRenameRequestDuplicated.code();
    /// The code of [`LibraryReason::RenameAlreadyRunning`].
    pub const RENAME_ALREADY_RUNNING: &str = LibraryReason::RenameAlreadyRunning.code();
    /// The code of [`LibraryReason::DeleteTargetParentRequired`].
    pub const DELETE_TARGET_PARENT_REQUIRED: &str =
        LibraryReason::DeleteTargetParentRequired.code();
    /// The code of [`LibraryReason::DeleteTargetOutsideRoots`].
    pub const DELETE_TARGET_OUTSIDE_ROOTS: &str = LibraryReason::DeleteTargetOutsideRoots.code();
    /// The code of [`LibraryReason::ConfiguredRootFolderInvalid`].
    pub const CONFIGURED_ROOT_FOLDER_INVALID: &str =
        LibraryReason::ConfiguredRootFolderInvalid.code();
    /// The code of [`LibraryReason::NoRootFoldersUnavailable`].
    pub const NO_ROOT_FOLDERS_UNAVAILABLE: &str = LibraryReason::NoRootFoldersUnavailable.code();
    /// The code of [`LibraryReason::PathInvalid`].
    pub const PATH_INVALID: &str = LibraryReason::PathInvalid.code();
    /// The code of [`LibraryReason::PathCannotEscapeRoot`].
    pub const PATH_CANNOT_ESCAPE_ROOT: &str = LibraryReason::PathCannotEscapeRoot.code();
    /// The code of [`LibraryReason::DeleteTargetNotFile`].
    pub const DELETE_TARGET_NOT_FILE: &str = LibraryReason::DeleteTargetNotFile.code();
    /// The code of [`LibraryReason::RenamePathOutsideRoot`].
    pub const RENAME_PATH_OUTSIDE_ROOT: &str = LibraryReason::RenamePathOutsideRoot.code();
    /// The code of [`LibraryReason::RenameFoldersOverlap`].
    pub const RENAME_FOLDERS_OVERLAP: &str = LibraryReason::RenameFoldersOverlap.code();
    /// The code of [`crate::RenameReason::AdditionalFolderMoveBlocked`].
    pub const RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED: &str =
        crate::RenameReason::AdditionalFolderMoveBlocked.code();
    /// The code of [`LibraryReason::TemplateOptionalGroupInvalid`].
    pub const TEMPLATE_OPTIONAL_GROUP_INVALID: &str =
        LibraryReason::TemplateOptionalGroupInvalid.code();
    /// The code of [`LibraryReason::ScanFolderBoundaryInvalid`].
    pub const SCAN_FOLDER_BOUNDARY_INVALID: &str = LibraryReason::ScanFolderBoundaryInvalid.code();
    /// The code of [`LibraryReason::DefaultMonitorTypeInvalid`].
    pub const DEFAULT_MONITOR_TYPE_INVALID: &str = LibraryReason::DefaultMonitorTypeInvalid.code();
    /// The code of [`LibraryReason::TemplateQualityProfileTokenRequired`].
    pub const TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED: &str =
        LibraryReason::TemplateQualityProfileTokenRequired.code();
    /// The code of [`LibraryReason::TemplateQualityProfileTokenAfterDot`].
    pub const TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT: &str =
        LibraryReason::TemplateQualityProfileTokenAfterDot.code();
    /// What a library or root still holds that keeps it from being removed.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum HeldLibraryReason {
        /// A title of the library, or of the root being removed, has a stored
        /// media type this version cannot read.
        UnreadableTitles,
    }

    impl HeldLibraryReason {
        pub const ALL: &[Self] = &[Self::UnreadableTitles];

        pub const fn as_str(self) -> &'static str {
            match self {
                Self::UnreadableTitles => "LIBRARY_HOLDS_UNREADABLE_TITLES",
            }
        }

        /// The reason a wire string names, or `None` for one this version does
        /// not know.
        pub fn parse(value: &str) -> Option<Self> {
            Self::ALL
                .iter()
                .copied()
                .find(|reason| reason.as_str() == value)
        }
    }
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        HeldLibraryReason::UnreadableTitles.as_str(),
        TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED,
        TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT,
        SCAN_ALREADY_RUNNING,
        ROOT_DUPLICATED,
        ROOT_ALREADY_ASSIGNED,
        ROOT_CANNOT_USED,
        RESOURCE_NOT_FOUND,
        NAME_REQUIRED,
        ROOT_REQUIRED,
        ROOT_TITLES_BUSY,
        ROOT_ID_REQUIRED,
        ROOT_REMOVAL_NOT_ACKNOWLEDGED,
        ROOT_REMOVAL_MISMATCH,
        ROOT_ID_DUPLICATED,
        NAME_TAKEN,
        DEFAULT_LIBRARIES_CANNOT_DELETED,
        DELETION_ALREADY_RUNNING,
        SCAN_SESSION_NOT_FOUND,
        SCAN_CANCEL_UNAVAILABLE,
        ROOTS_NOT_CONFIGURED,
        PATH_NOT_DIRECTORY,
        DEFAULT_LIBRARY_NOT_FOUND,
        REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET,
        RENAMER_DISABLED,
        RENAME_STALE_PLAN,
        NUMBERING_CHANGE_REQUIRES_RENAME,
        NUMBERING_SWITCH_PLAN_BLOCKED,
        LAYOUT_NOT_WRITTEN,
        NUMBERING_RESTORE_FAILED,
        NUMBERING_CHOICE_NOT_PENDING,
        FOLDER_NOT_TITLE_BOUNDARY,
        PATH_OUTSIDE_LIBRARY_ROOT,
        PATH_COMPONENT_INVALID,
        TEMPLATE_IDENTITY_TOKEN_REQUIRED,
        EPISODE_FOLDER_OPTIONAL_GROUP_INVALID,
        UNCLOSED_EPISODE_FOLDER_TOKEN,
        EPISODE_FOLDER_PATTERN_INVALID,
        TEMPLATE_BRACES_UNBALANCED,
        TEMPLATE_TOKEN_UNSUPPORTED,
        TEMPLATE_REQUIRED,
        PENDING_IMPORT_PATH_INVALID,
        PENDING_IMPORT_FILE_UNAVAILABLE,
        PENDING_IMPORT_PATH_NOT_FILE,
        FOLDER_OWNERSHIP_CONFLICT,
        PENDING_IMPORT_ALREADY_BEING_RESOLVED,
        PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES,
        PENDING_IMPORT_ID_REQUIRED,
        PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE,
        PENDING_IMPORT_NOT_FOUND,
        PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING,
        TITLE_IDENTITY_REQUIRED,
        TITLE_ALREADY_EXISTS_LIBRARY,
        PENDING_IMPORT_PATH_UNAVAILABLE,
        PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY,
        PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH,
        PENDING_IMPORT_PATH_NO_PARENT_FOLDER,
        FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE,
        PENDING_IMPORT_DOES_NOT_KNOWN_TITLE,
        COLLECTION_DOES_NOT_BELONG_TITLE,
        EPISODE_SELECTION_REQUIRED,
        ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE,
        FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES,
        RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID,
        SYMLINK_REFUSED,
        REGULAR_FILE_REQUIRED,
        RECYCLE_BIN_PATH_UNSAFE,
        MEDIA_ROOT_REQUIRED,
        DESTINATION_OCCUPIED,
        EPISODE_ID_REQUIRED,
        SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES,
        LIFECYCLE_DELETION_TARGETS_CHANGED,
        LIFECYCLE_DELETION_FILE_CHANGED,
        LIFECYCLE_DELETION_FINGERPRINT_CHANGED,
        EXTERNAL_SUBTITLE_NOT_FOUND,
        ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED,
        MEDIA_FILE_NOT_FOUND,
        RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER,
        TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE,
        RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER,
        RECORDED_MEDIA_PATH_NO_FOLDER,
        TITLE_NO_RECORDED_MEDIA,
        BATCH_SIZE_OUT_OF_RANGE,
        TITLE_DIRECTORY_NOT_DIRECTORY,
        TITLE_NO_OWNED_FOLDER,
        OWNED_FOLDER_UNAVAILABLE,
        SCAN_UNSUPPORTED,
        TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES,
        SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT,
        MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER,
        LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING,
        LINKED_FOLDER_TARGET_IN_LIBRARY,
        LINKED_FOLDER_TARGET_IN_TITLE_FOLDER,
        LINKED_FOLDER_TARGET_UNAVAILABLE,
        LINKED_FOLDER_LINKS_NOT_SUPPORTED,
        LINKED_FOLDER_CONVERSION_FAILED,
        AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED,
        DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY,
        TITLE_REQUIRED,
        TITLE_ID_RENAME_REQUEST_DUPLICATED,
        RENAME_ALREADY_RUNNING,
        DELETE_TARGET_PARENT_REQUIRED,
        DELETE_TARGET_OUTSIDE_ROOTS,
        CONFIGURED_ROOT_FOLDER_INVALID,
        NO_ROOT_FOLDERS_UNAVAILABLE,
        PATH_INVALID,
        PATH_CANNOT_ESCAPE_ROOT,
        DELETE_TARGET_NOT_FILE,
        RENAME_PATH_OUTSIDE_ROOT,
        RENAME_FOLDERS_OVERLAP,
        RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED,
        TEMPLATE_OPTIONAL_GROUP_INVALID,
        SCAN_FOLDER_BOUNDARY_INVALID,
        DEFAULT_MONITOR_TYPE_INVALID,
    ];

    /// Ids of the stored roots an edit drops without listing them as removed.
    pub const ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT: &str = "unacknowledgedRootIds";
    /// Paths of those roots, in the same order as their ids.
    pub const ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT: &str = "unacknowledgedRootPaths";
    /// Ids listed as removed that the edit keeps or the library does not have.
    pub const ROOT_REMOVAL_MISMATCHED_IDS_FACT: &str = "mismatchedRootIds";
    /// The most distinct pending imports one bulk ignore accepts.
    pub const PENDING_IMPORT_IGNORE_MAX_IDS_FACT: &str = "maxPendingImportIds";
    /// How many distinct pending imports the refused bulk ignore named.
    pub const PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT: &str = "requestedPendingImportIds";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT,
        ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT,
        ROOT_REMOVAL_MISMATCHED_IDS_FACT,
        PENDING_IMPORT_IGNORE_MAX_IDS_FACT,
        PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT,
    ];

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod external_import {
    /// The import session no longer exists. Connect again.
    pub const SESSION_GONE: &str = "EXTERNAL_IMPORT_SESSION_GONE";
    /// Could not determine the version of the external application.
    pub const COULD_NOT_DETERMINE_VERSION: &str = "EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION";
    /// This version of the external application is not supported; a newer major version is required.
    pub const VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED: &str =
        "EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED";
    /// The external application did not report an API version.
    pub const DID_NOT_REPORT_API_VERSION: &str = "EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION";
    /// The external application's API version is not supported.
    pub const API_VERSION_EXPECTED_ONE_UNSUPPORTED: &str =
        "EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED";
    /// The source URL must not include a query string or fragment.
    pub const SOURCE_URL_QUERY_OR_FRAGMENT: &str = "EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT";
    /// The source URL has an invalid host.
    pub const INVALID_HOST: &str = "EXTERNAL_IMPORT_INVALID_HOST";
    /// The source URL belongs to a different application.
    pub const SOURCE_APPLICATION_MISMATCH: &str = "EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH";
    /// The source URL is invalid.
    pub const SOURCE_URL_INVALID: &str = "EXTERNAL_IMPORT_SOURCE_URL_INVALID";
    /// The source could not be reached: refused, timed out, or the name did not resolve.
    pub const SOURCE_UNREACHABLE: &str = "EXTERNAL_IMPORT_SOURCE_UNREACHABLE";
    /// The source rejected the supplied API key.
    pub const SOURCE_UNAUTHORIZED: &str = "EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED";
    /// The source kept answering that requests were rate limited.
    pub const SOURCE_RATE_LIMITED: &str = "EXTERNAL_IMPORT_SOURCE_RATE_LIMITED";
    /// The source has no such endpoint, usually because its version predates it.
    pub const SOURCE_ENDPOINT_MISSING: &str = "EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING";
    /// The source answered with an error status, a body that is not JSON, or JSON of the wrong shape.
    pub const SOURCE_UNEXPECTED_RESPONSE: &str = "EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE";
    /// The source's response exceeded the size Scryer reads from it.
    pub const SOURCE_RESPONSE_TOO_LARGE: &str = "EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        SOURCE_UNREACHABLE,
        SOURCE_UNAUTHORIZED,
        SOURCE_RATE_LIMITED,
        SOURCE_ENDPOINT_MISSING,
        SOURCE_UNEXPECTED_RESPONSE,
        SOURCE_RESPONSE_TOO_LARGE,
        SESSION_GONE,
        COULD_NOT_DETERMINE_VERSION,
        VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED,
        DID_NOT_REPORT_API_VERSION,
        API_VERSION_EXPECTED_ONE_UNSUPPORTED,
        SOURCE_URL_QUERY_OR_FRAGMENT,
        INVALID_HOST,
        SOURCE_APPLICATION_MISMATCH,
        SOURCE_URL_INVALID,
    ];
}

pub mod catalog {
    /// The title was not found.
    pub const TITLE_NOT_FOUND: &str = "TITLE_NOT_FOUND";
    /// The artwork is not one of the title's stored artworks of that kind.
    pub const TITLE_ARTWORK_NOT_FOUND: &str = "TITLE_ARTWORK_NOT_FOUND";
    /// The image host no longer serves the artwork, so it cannot be used.
    pub const TITLE_ARTWORK_UNAVAILABLE: &str = "TITLE_ARTWORK_UNAVAILABLE";
    /// The artwork could not be fetched right now; nothing changed.
    pub const TITLE_ARTWORK_FETCH_FAILED: &str = "TITLE_ARTWORK_FETCH_FAILED";
    /// Search query is required.
    pub const SEARCH_QUERY_REQUIRED: &str = "CATALOG_SEARCH_QUERY_REQUIRED";
    /// A raw page read must explicitly select exactly one source.
    pub const RAW_SEARCH_PAGE_REQUIRES_SINGLE_INDEXER: &str =
        "CATALOG_RAW_SEARCH_PAGE_REQUIRES_SINGLE_INDEXER";
    /// The adapter does not implement raw page continuation.
    pub const RAW_SEARCH_PAGING_UNSUPPORTED: &str = "CATALOG_RAW_SEARCH_PAGING_UNSUPPORTED";
    /// Provide exactly one of title id or query.
    pub const PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY: &str =
        "CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY";
    /// One of the selected indexers is unknown.
    pub const INDEXER_UNKNOWN: &str = "CATALOG_INDEXER_UNKNOWN";
    /// Too many concurrent interactive searches.
    pub const TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES: &str =
        "CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES";
    /// Release has no usable download source.
    pub const RELEASE_NO_USABLE_DOWNLOAD_SOURCE: &str = "CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE";
    /// The selected download client does not exist.
    pub const DOWNLOAD_CLIENT_DOES_NOT_EXIST: &str = "CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST";
    /// The selected download client is disabled.
    pub const DOWNLOAD_CLIENT_DISABLED: &str = "CATALOG_DOWNLOAD_CLIENT_DISABLED";
    /// Select at least one release to download.
    pub const RELEASE_DOWNLOAD_REQUIRED: &str = "CATALOG_RELEASE_DOWNLOAD_REQUIRED";
    /// At most 50 releases can be downloaded at once.
    pub const MOST_RELEASES_DOWNLOADED_ONCE: &str = "CATALOG_MOST_RELEASES_DOWNLOADED_ONCE";
    /// This release has no usable download source.
    pub const NO_USABLE_DOWNLOAD_SOURCE: &str = "CATALOG_NO_USABLE_DOWNLOAD_SOURCE";
    /// This release is a magnet link and has no file to download.
    pub const MAGNET_LINK_NO_FILE_DOWNLOAD: &str = "CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD";
    /// Selected release files exceed the 64 MiB download bundle limit.
    pub const SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT: &str =
        "CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT";
    /// Interactive release search was not found.
    pub const INTERACTIVE_RELEASE_SEARCH_NOT_FOUND: &str =
        "CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND";
    /// Release is no longer in this search was not found.
    pub const RELEASE_NO_LONGER_SEARCH_NOT_FOUND: &str =
        "CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND";
    /// Movie searches cannot include season or episode.
    pub const MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE: &str =
        "CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE";
    /// Series movie was not found.
    pub const SERIES_MOVIE_NOT_FOUND: &str = "CATALOG_SERIES_MOVIE_NOT_FOUND";
    /// Series movie does not belong to title.
    pub const SERIES_MOVIE_DOES_NOT_BELONG_TITLE: &str =
        "CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE";
    /// Episode searches require a season.
    pub const EPISODE_SEARCHES_REQUIRE_SEASON: &str = "CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON";
    /// Series movie searches cannot include season or episode.
    pub const SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE: &str =
        "CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE";
    /// Titles of this type have no series metadata.
    pub const TITLES_NO_SERIES_METADATA: &str = "CATALOG_TITLES_NO_SERIES_METADATA";
    /// Media file was not found.
    pub const MEDIA_FILE_NOT_FOUND: &str = "CATALOG_MEDIA_FILE_NOT_FOUND";
    /// The media file does not hold the episode it was chosen for.
    pub const MEDIA_FILE_NOT_LINKED_TO_EPISODE: &str = "CATALOG_MEDIA_FILE_NOT_LINKED_TO_EPISODE";
    /// Additional-file title queueing supports only movie titles.
    pub const ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES: &str =
        "CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES";
    /// Additional-file queueing supports only title and single-episode scopes.
    pub const ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES: &str =
        "CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES";
    /// Additional-file queueing does not support collection scopes yet.
    pub const ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET: &str =
        "CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET";
    /// Additional-file queueing requires a title or episode scope.
    pub const ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE: &str =
        "CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE";
    /// Blocklist entry was not found.
    pub const BLOCKLIST_ENTRY_NOT_FOUND: &str = "CATALOG_BLOCKLIST_ENTRY_NOT_FOUND";
    /// Additional-file queueing cannot replace existing media.
    pub const ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA: &str =
        "CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA";
    /// Release size does not match the signed candidate.
    pub const RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE: &str =
        "CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE";
    /// Release has no protocol.
    pub const RELEASE_NO_PROTOCOL: &str = "CATALOG_RELEASE_NO_PROTOCOL";
    /// Selected download client is not eligible.
    pub const DOWNLOAD_CLIENT_UNAVAILABLE: &str = "CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE";
    /// A download is already queued for this title.
    pub const DOWNLOAD_ALREADY_QUEUED_TITLE: &str = "CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE";
    /// Episode was not found.
    pub const EPISODE_NOT_FOUND: &str = "CATALOG_EPISODE_NOT_FOUND";
    /// Episode is missing season number.
    pub const EPISODE_MISSING_SEASON_NUMBER: &str = "CATALOG_EPISODE_MISSING_SEASON_NUMBER";
    /// Episode is missing episode number.
    pub const EPISODE_MISSING_EPISODE_NUMBER: &str = "CATALOG_EPISODE_MISSING_EPISODE_NUMBER";
    /// Best-release search is not supported for collection scopes.
    pub const BEST_RELEASE_SEARCH_UNSUPPORTED: &str = "CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED";
    /// Series movie link was not found.
    pub const SERIES_MOVIE_LINK_NOT_FOUND: &str = "CATALOG_SERIES_MOVIE_LINK_NOT_FOUND";
    /// Invalid snapshot JSON.
    pub const SNAPSHOT_JSON_COLUMN_INVALID: &str = "CATALOG_SNAPSHOT_JSON_COLUMN_INVALID";
    /// The metadata language is not one Scryer offers.
    pub const METADATA_LANGUAGE_INVALID: &str = "CATALOG_METADATA_LANGUAGE_INVALID";
    /// At least one title field must be provided.
    pub const TITLE_FIELD_REQUIRED: &str = "CATALOG_TITLE_FIELD_REQUIRED";
    /// Changing a title facet is not supported because titles cannot move between libraries.
    pub const CHANGING_TITLE_FACET_UNSUPPORTED: &str = "CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED";
    /// Minimum availability is only valid for movie titles.
    pub const MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES: &str =
        "CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES";
    /// Minimum availability must be announced, in_cinemas, or released.
    pub const MINIMUM_AVAILABILITY_INVALID: &str = "CATALOG_MINIMUM_AVAILABILITY_INVALID";
    /// Primary movie file can only be set for movie titles, series movie files, or episode files.
    pub const PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES: &str =
        "CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES";
    /// Movie title does not have a canonical folder path.
    pub const MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH: &str =
        "CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH";
    /// Selected file is outside the title's canonical movie folder.
    pub const SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER: &str =
        "CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER";
    /// Tvdb id must be numeric.
    pub const TVDB_ID_INVALID: &str = "CATALOG_TVDB_ID_INVALID";
    /// Smg id must be positive.
    pub const SMG_ID_OUT_OF_RANGE: &str = "CATALOG_SMG_ID_OUT_OF_RANGE";
    /// A title identity is required.
    pub const TITLE_IDENTITY_REQUIRED: &str = "CATALOG_TITLE_IDENTITY_REQUIRED";
    /// Movie metadata response missing title was not found.
    pub const MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND: &str =
        "CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND";
    /// This external id is already assigned to another title.
    pub const ID_ALREADY_ASSIGNED_TITLE: &str = "CATALOG_ID_ALREADY_ASSIGNED_TITLE";
    /// Unsupported title facet.
    pub const TITLE_FACET_UNSUPPORTED: &str = "CATALOG_TITLE_FACET_UNSUPPORTED";
    /// A deletion is already running for this media file.
    pub const MEDIA_FILE_DELETION_ALREADY_RUNNING: &str =
        "CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING";
    /// Delete preview confirmation is required before deleting files on disk.
    pub const DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK: &str =
        "CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK";
    /// Library was not found.
    pub const LIBRARY_NOT_FOUND: &str = "CATALOG_LIBRARY_NOT_FOUND";
    /// RootFolderId must reference a root on the title library.
    pub const ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY: &str =
        "CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY";
    /// Title library must have at least one root folder.
    pub const ROOT_REQUIRED: &str = "CATALOG_ROOT_REQUIRED";
    /// A pending rename refers to a title tag that no longer exists.
    pub const PENDING_RENAME_REFERS_MISSING_TITLE_TAG: &str =
        "CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG";
    /// A title tag changed while its rename was pending.
    pub const TITLE_TAG_CHANGED_WHILE_RENAME_PENDING: &str =
        "CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING";
    /// At least one tag to add or remove must be provided.
    pub const TAG_ADD_REMOVE_REQUIRED: &str = "CATALOG_TAG_ADD_REMOVE_REQUIRED";
    /// At least one title must be provided.
    pub const TITLE_REQUIRED: &str = "CATALOG_TITLE_REQUIRED";
    /// At least one series movie must be provided.
    pub const SERIES_MOVIE_REQUIRED: &str = "CATALOG_SERIES_MOVIE_REQUIRED";
    /// This is not a defined tag; an administrator has to add it in Settings before it can be applied.
    pub const NOT_DEFINED_TAG: &str = "CATALOG_NOT_DEFINED_TAG";
    /// A tag is listed both to add and to remove; choose one.
    pub const LISTED_BOTH_ADD_REMOVE: &str = "CATALOG_LISTED_BOTH_ADD_REMOVE";
    /// A title can carry at most 50 tags; this change would leave it with more.
    pub const TITLE_CARRY_MOST_TAGS: &str = "CATALOG_TITLE_CARRY_MOST_TAGS";
    /// Collection was not found.
    pub const COLLECTION_NOT_FOUND: &str = "CATALOG_COLLECTION_NOT_FOUND";
    /// A configured quality profile is missing from the catalog.
    pub const CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG: &str =
        "CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG";
    /// No quality profile is configured; choose a global, category, library, or title profile.
    pub const NO_QUALITY_PROFILE_NOT_CONFIGURED: &str = "CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED";
    /// The existing download is no longer safe to replace.
    pub const EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE: &str =
        "CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE";
    /// Snapshot title is missing or ambiguous.
    pub const SNAPSHOT_TITLE_MISSING_AMBIGUOUS: &str = "CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS";
    /// Snapshot title no longer exists.
    pub const SNAPSHOT_TITLE_NO_LONGER_EXISTS: &str = "CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS";
    /// Collection type is required.
    pub const COLLECTION_TYPE_REQUIRED: &str = "CATALOG_COLLECTION_TYPE_REQUIRED";
    /// Unknown collection type.
    pub const COLLECTION_TYPE_UNKNOWN: &str = "CATALOG_COLLECTION_TYPE_UNKNOWN";
    /// Collection index is required.
    pub const COLLECTION_INDEX_REQUIRED: &str = "CATALOG_COLLECTION_INDEX_REQUIRED";
    /// At least one collection field must be provided.
    pub const COLLECTION_FIELD_REQUIRED: &str = "CATALOG_COLLECTION_FIELD_REQUIRED";
    /// Episode type is required.
    pub const EPISODE_TYPE_REQUIRED: &str = "CATALOG_EPISODE_TYPE_REQUIRED";
    /// Unknown episode type.
    pub const EPISODE_TYPE_UNKNOWN: &str = "CATALOG_EPISODE_TYPE_UNKNOWN";
    /// At least one episode field must be provided.
    pub const EPISODE_FIELD_REQUIRED: &str = "CATALOG_EPISODE_FIELD_REQUIRED";
    /// Title name is required.
    pub const TITLE_NAME_REQUIRED: &str = "CATALOG_TITLE_NAME_REQUIRED";
    /// SMG has no series for this title.
    pub const SMG_NO_SERIES_NOT_FOUND: &str = "CATALOG_SMG_NO_SERIES_NOT_FOUND";
    /// Movie entity was not found.
    pub const MOVIE_ENTITY_NOT_FOUND: &str = "CATALOG_MOVIE_ENTITY_NOT_FOUND";
    /// The title tag is invalid.
    pub const TAG_INVALID: &str = "CATALOG_TAG_INVALID";
    /// One episode monitoring change named more distinct episodes than it
    /// accepts. Carries [`EPISODE_MONITOR_BATCH_MAX_IDS_FACT`] and
    /// [`EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT`].
    pub const EPISODE_MONITOR_BATCH_TOO_LARGE: &str = "CATALOG_EPISODE_MONITOR_BATCH_TOO_LARGE";
    /// One episode monitoring change named episodes that do not exist.
    /// Carries [`EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT`].
    pub const EPISODE_MONITOR_BATCH_UNKNOWN_EPISODES: &str =
        "CATALOG_EPISODE_MONITOR_BATCH_UNKNOWN_EPISODES";
    crate::reason_codes! {
        /// Why SMG has no metadata yet for a series that only the anime
        /// catalogues know.
        pub enum AnimeSeriesReason {
            /// SMG is fetching the series; its metadata comes later.
            Pending => "CATALOG_ANIME_SERIES_PENDING",
            /// AniDB lists the id but serves no record for it now. SMG asks
            /// again by itself.
            AniDbRecordUnavailable => "CATALOG_ANIME_SERIES_ANIDB_RECORD_UNAVAILABLE",
            /// AniDB has no anime with this id.
            AniDbIdUnknown => "CATALOG_ANIME_SERIES_ANIDB_ID_UNKNOWN",
            /// MyAnimeList has no anime with this id.
            MalIdUnknown => "CATALOG_ANIME_SERIES_MAL_ID_UNKNOWN",
            /// SMG does not add series from the anime catalogues for now.
            CreateDisabled => "CATALOG_ANIME_SERIES_CREATE_DISABLED",
        }
    }

    impl AnimeSeriesReason {
        /// The reason behind an unresolved title resolution; `None` when the
        /// answer says nothing about an anime-only series.
        pub fn from_resolution(
            reference: &crate::SeriesTitleRef,
            reason: crate::TitleResolutionReason,
        ) -> Option<Self> {
            use crate::TitleResolutionReason as Resolution;
            match reason {
                Resolution::AnimePending => Some(Self::Pending),
                Resolution::AniDbRecordUnavailable => Some(Self::AniDbRecordUnavailable),
                Resolution::AniDbUnknown => Some(Self::AniDbIdUnknown),
                Resolution::MalUnknown => Some(Self::MalIdUnknown),
                Resolution::AnimeCreateDisabled => Some(Self::CreateDisabled),
                // Shared with series of the other catalogues: only a series SMG
                // would have started from this ref is one to wait for.
                Resolution::TemporarilyUnavailable | Resolution::CreateLimit => {
                    reference.is_anime_creatable().then_some(Self::Pending)
                }
                Resolution::Id
                | Resolution::ExternalId
                | Resolution::Created
                | Resolution::NotFound
                | Resolution::KindMismatch
                | Resolution::CreateDisabled
                | Resolution::TmdbNotFound
                | Resolution::Unknown => None,
            }
        }

        /// Whether the series can still arrive without anyone acting.
        pub const fn is_waiting(self) -> bool {
            match self {
                Self::Pending | Self::AniDbRecordUnavailable | Self::CreateDisabled => true,
                Self::AniDbIdUnknown | Self::MalIdUnknown => false,
            }
        }

        /// The refusal that carries this reason.
        pub fn refusal(self) -> crate::AppError {
            self.refusal_with(self.sentence().to_string())
        }

        /// The refusal that carries this reason, with a sentence already
        /// written for it.
        pub(crate) fn refusal_with(self, message: String) -> crate::AppError {
            match self.retry_after() {
                Some(retry_after) => crate::AppError::TemporaryUnavailable {
                    message,
                    reason: Some(self.code()),
                    retry_after: Some(retry_after),
                    rate_limit_cooldown: crate::RateLimitCooldownAction::None,
                },
                None => crate::AppError::not_found_reason(self.code(), message),
            }
        }

        /// How long to leave the series alone before asking SMG again; `None`
        /// when asking again cannot help.
        const fn retry_after(self) -> Option<std::time::Duration> {
            match self {
                Self::Pending => Some(std::time::Duration::from_mins(5)),
                Self::AniDbRecordUnavailable | Self::CreateDisabled => {
                    Some(std::time::Duration::from_hours(24))
                }
                Self::AniDbIdUnknown | Self::MalIdUnknown => None,
            }
        }

        const fn sentence(self) -> &'static str {
            match self {
                Self::Pending => "the metadata service is still fetching this series",
                Self::AniDbRecordUnavailable => "AniDB has no record to serve for this series now",
                Self::AniDbIdUnknown => "AniDB has no anime with this id",
                Self::MalIdUnknown => "MyAnimeList has no anime with this id",
                Self::CreateDisabled => {
                    "the metadata service does not add series from the anime catalogues for now"
                }
            }
        }
    }

    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        AnimeSeriesReason::Pending.code(),
        AnimeSeriesReason::AniDbRecordUnavailable.code(),
        AnimeSeriesReason::AniDbIdUnknown.code(),
        AnimeSeriesReason::MalIdUnknown.code(),
        AnimeSeriesReason::CreateDisabled.code(),
        EPISODE_MONITOR_BATCH_TOO_LARGE,
        EPISODE_MONITOR_BATCH_UNKNOWN_EPISODES,
        TAG_INVALID,
        TITLE_NOT_FOUND,
        SEARCH_QUERY_REQUIRED,
        RAW_SEARCH_PAGE_REQUIRES_SINGLE_INDEXER,
        RAW_SEARCH_PAGING_UNSUPPORTED,
        PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY,
        INDEXER_UNKNOWN,
        TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES,
        RELEASE_NO_USABLE_DOWNLOAD_SOURCE,
        DOWNLOAD_CLIENT_DOES_NOT_EXIST,
        DOWNLOAD_CLIENT_DISABLED,
        RELEASE_DOWNLOAD_REQUIRED,
        MOST_RELEASES_DOWNLOADED_ONCE,
        NO_USABLE_DOWNLOAD_SOURCE,
        MAGNET_LINK_NO_FILE_DOWNLOAD,
        SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT,
        INTERACTIVE_RELEASE_SEARCH_NOT_FOUND,
        RELEASE_NO_LONGER_SEARCH_NOT_FOUND,
        MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE,
        SERIES_MOVIE_NOT_FOUND,
        SERIES_MOVIE_DOES_NOT_BELONG_TITLE,
        EPISODE_SEARCHES_REQUIRE_SEASON,
        SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE,
        TITLES_NO_SERIES_METADATA,
        MEDIA_FILE_NOT_FOUND,
        MEDIA_FILE_NOT_LINKED_TO_EPISODE,
        ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES,
        ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES,
        ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET,
        ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE,
        BLOCKLIST_ENTRY_NOT_FOUND,
        ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA,
        TITLE_ARTWORK_NOT_FOUND,
        TITLE_ARTWORK_UNAVAILABLE,
        TITLE_ARTWORK_FETCH_FAILED,
        RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE,
        RELEASE_NO_PROTOCOL,
        DOWNLOAD_CLIENT_UNAVAILABLE,
        DOWNLOAD_ALREADY_QUEUED_TITLE,
        EPISODE_NOT_FOUND,
        EPISODE_MISSING_SEASON_NUMBER,
        EPISODE_MISSING_EPISODE_NUMBER,
        BEST_RELEASE_SEARCH_UNSUPPORTED,
        SERIES_MOVIE_LINK_NOT_FOUND,
        SNAPSHOT_JSON_COLUMN_INVALID,
        METADATA_LANGUAGE_INVALID,
        TITLE_FIELD_REQUIRED,
        CHANGING_TITLE_FACET_UNSUPPORTED,
        MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES,
        MINIMUM_AVAILABILITY_INVALID,
        PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES,
        MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH,
        SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER,
        TVDB_ID_INVALID,
        SMG_ID_OUT_OF_RANGE,
        TITLE_IDENTITY_REQUIRED,
        MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND,
        ID_ALREADY_ASSIGNED_TITLE,
        TITLE_FACET_UNSUPPORTED,
        MEDIA_FILE_DELETION_ALREADY_RUNNING,
        DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK,
        LIBRARY_NOT_FOUND,
        ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY,
        ROOT_REQUIRED,
        PENDING_RENAME_REFERS_MISSING_TITLE_TAG,
        TITLE_TAG_CHANGED_WHILE_RENAME_PENDING,
        TAG_ADD_REMOVE_REQUIRED,
        TITLE_REQUIRED,
        SERIES_MOVIE_REQUIRED,
        NOT_DEFINED_TAG,
        LISTED_BOTH_ADD_REMOVE,
        TITLE_CARRY_MOST_TAGS,
        COLLECTION_NOT_FOUND,
        CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG,
        NO_QUALITY_PROFILE_NOT_CONFIGURED,
        EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE,
        SNAPSHOT_TITLE_MISSING_AMBIGUOUS,
        SNAPSHOT_TITLE_NO_LONGER_EXISTS,
        COLLECTION_TYPE_REQUIRED,
        COLLECTION_TYPE_UNKNOWN,
        COLLECTION_INDEX_REQUIRED,
        COLLECTION_FIELD_REQUIRED,
        EPISODE_TYPE_REQUIRED,
        EPISODE_TYPE_UNKNOWN,
        EPISODE_FIELD_REQUIRED,
        TITLE_NAME_REQUIRED,
        SMG_NO_SERIES_NOT_FOUND,
        MOVIE_ENTITY_NOT_FOUND,
    ];

    /// The most distinct episodes one monitoring change accepts.
    pub const EPISODE_MONITOR_BATCH_MAX_IDS_FACT: &str = "maxEpisodeIds";
    /// How many distinct episodes the refused monitoring change named.
    pub const EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT: &str = "requestedEpisodeIds";
    /// The requested episode ids that match no episode, in request order.
    pub const EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT: &str = "unknownEpisodeIds";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        EPISODE_MONITOR_BATCH_MAX_IDS_FACT,
        EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT,
        EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT,
    ];

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod security {
    /// The search results expired. Search again.
    pub const RELEASE_TOKEN_EXPIRED: &str = crate::SecurityReason::ReleaseTokenExpired.code();
    /// The release selection could not be verified. Search again.
    pub const RELEASE_TOKEN_INVALID: &str = crate::SecurityReason::ReleaseTokenInvalid.code();
    /// This account is already linked to another user.
    pub const EXTERNAL_ACCOUNT_LINKED_ELSEWHERE: &str =
        crate::SecurityReason::ExternalAccountLinkedElsewhere.code();
    /// This account is linked to another provider identity.
    pub const EXTERNAL_ACCOUNT_IDENTITY_MISMATCH: &str =
        crate::SecurityReason::ExternalAccountIdentityMismatch.code();
    /// This sign-in connection is not configured for external sign-in.
    pub const CONNECTION_NOT_CONFIGURED: &str =
        crate::SecurityReason::ConnectionNotConfigured.code();
    /// This sign-in connection is disabled.
    pub const CONNECTION_DISABLED: &str = crate::SecurityReason::ConnectionDisabled.code();
    /// This sign-in provider is not enabled for this use.
    pub const NOT_ENABLED: &str = crate::SecurityReason::NotEnabled.code();
    /// Plex server discovery is required before using Plex for auth.
    pub const PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH: &str =
        crate::SecurityReason::PlexServerDiscoveryRequiredBeforeUsingPlexAuth.code();
    /// Verified external identity provider did not match the requested provider.
    pub const VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER: &str =
        crate::SecurityReason::VerifiedExternalIdentityProviderDidNotMatchRequestedProvider.code();
    /// Verified external identity connection did not match the requested connection.
    pub const VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION: &str =
        crate::SecurityReason::VerifiedExternalIdentityConnectionDidNotMatchRequestedConnection
            .code();
    /// User was not found.
    pub const USER_NOT_FOUND: &str = crate::SecurityReason::UserNotFound.code();
    /// Jellyfin invites require selecting a Jellyfin user from the picker.
    pub const JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER: &str =
        crate::SecurityReason::JellyfinInvitesRequireSelectingJellyfinUserPicker.code();
    /// Jellyfin invites require a saved Jellyfin API key so Scryer can resolve the immutable user id.
    pub const JELLYFIN_INVITE_API_KEY_REQUIRED: &str =
        crate::SecurityReason::JellyfinInviteApiKeyRequired.code();
    /// Selected Jellyfin user was not found on the configured server.
    pub const SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER: &str =
        crate::SecurityReason::SelectedJellyfinUserNotFoundConfiguredServer.code();
    /// Jellyfin account is already linked or invited.
    pub const JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED: &str =
        crate::SecurityReason::JellyfinAccountAlreadyLinkedInvited.code();
    /// Plex invites require selecting a Plex user from the picker.
    pub const PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER: &str =
        crate::SecurityReason::PlexInvitesRequireSelectingPlexUserPicker.code();
    /// Plex invites require a saved Plex token so Scryer can resolve the immutable user id.
    pub const PLEX_INVITE_TOKEN_REQUIRED: &str =
        crate::SecurityReason::PlexInviteTokenRequired.code();
    /// Selected Plex user was not found on the configured account.
    pub const SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT: &str =
        crate::SecurityReason::SelectedPlexUserNotFoundConfiguredAccount.code();
    /// Plex account is already linked or invited.
    pub const PLEX_ACCOUNT_ALREADY_LINKED_INVITED: &str =
        crate::SecurityReason::PlexAccountAlreadyLinkedInvited.code();
    /// Emby invites require selecting an Emby user from the picker.
    pub const EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER: &str =
        crate::SecurityReason::EmbyInvitesRequireSelectingEmbyUserPicker.code();
    /// Emby invites require a saved integration API key.
    pub const EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY: &str =
        crate::SecurityReason::EmbyInvitesRequireSavedIntegrationApiKey.code();
    /// Selected Emby user was not found on the configured server.
    pub const SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER: &str =
        crate::SecurityReason::SelectedEmbyUserNotFoundConfiguredServer.code();
    /// Emby account is already linked or invited.
    pub const EMBY_ACCOUNT_ALREADY_LINKED_INVITED: &str =
        crate::SecurityReason::EmbyAccountAlreadyLinkedInvited.code();
    /// Emby sign-in failed.
    pub const EMBY_SIGN_FAILED: &str = crate::SecurityReason::EmbySignFailed.code();
    /// Emby connection has no verified server identity.
    pub const EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY: &str =
        crate::SecurityReason::EmbyConnectionNoVerifiedServerIdentity.code();
    /// Emby Connect sign-in is disabled for this connection.
    pub const EMBY_CONNECT_SIGN_DISABLED_CONNECTION: &str =
        crate::SecurityReason::EmbyConnectSignDisabledConnection.code();
    /// External account is disabled and must be repaired by an administrator.
    pub const EXTERNAL_ACCOUNT_DISABLED_INVALID: &str =
        crate::SecurityReason::ExternalAccountDisabledInvalid.code();
    /// Jellyfin user ID is invalid.
    pub const JELLYFIN_USER_ID_INVALID: &str = crate::SecurityReason::JellyfinUserIdInvalid.code();
    /// OAuth grant is not eligible for Jellyfin linking.
    pub const OAUTH_GRANT_UNAVAILABLE: &str = crate::SecurityReason::OauthGrantUnavailable.code();
    /// OAuth client is unavailable.
    pub const OAUTH_CLIENT_UNAVAILABLE: &str = crate::SecurityReason::OauthClientUnavailable.code();
    /// Jellyfin connection is unavailable.
    pub const JELLYFIN_CONNECTION_UNAVAILABLE: &str =
        crate::SecurityReason::JellyfinConnectionUnavailable.code();
    /// Jellyfin connection authorization changed.
    pub const JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED: &str =
        crate::SecurityReason::JellyfinConnectionAuthorizationChanged.code();
    /// Jellyfin user verification failed.
    pub const JELLYFIN_USER_VERIFICATION_FAILED: &str =
        crate::SecurityReason::JellyfinUserVerificationFailed.code();
    /// Jellyfin link authorization changed.
    pub const JELLYFIN_LINK_AUTHORIZATION_CHANGED: &str =
        crate::SecurityReason::JellyfinLinkAuthorizationChanged.code();
    /// Invalid Jellyfin credentials.
    pub const JELLYFIN_CREDENTIALS_INVALID: &str =
        crate::SecurityReason::JellyfinCredentialsInvalid.code();
    /// External account is not invited.
    pub const EXTERNAL_ACCOUNT_NOT_INVITED: &str =
        crate::SecurityReason::ExternalAccountNotInvited.code();
    /// Credentials unavailable.
    pub const CREDENTIALS_UNAVAILABLE: &str = crate::SecurityReason::CredentialsUnavailable.code();
    /// External account is disabled.
    pub const EXTERNAL_ACCOUNT_DISABLED: &str =
        crate::SecurityReason::ExternalAccountDisabled.code();
    /// Could not allocate a Scryer username for the external account.
    pub const COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT: &str =
        crate::SecurityReason::CouldNotAllocateScryerUsernameExternalAccount.code();
    /// External account was not found.
    pub const EXTERNAL_ACCOUNT_NOT_FOUND: &str =
        crate::SecurityReason::ExternalAccountNotFound.code();
    /// Cannot unlink the last external login without a local password or passkey.
    pub const LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN: &str =
        crate::SecurityReason::LastExternalLoginRemovalForbidden.code();
    /// Password is required.
    pub const PASSWORD_REQUIRED: &str = crate::SecurityReason::PasswordRequired.code();
    /// Release candidate expired; search again.
    pub const RELEASE_CANDIDATE_EXPIRED: &str =
        crate::SecurityReason::ReleaseCandidateExpired.code();
    /// Password must be at least the configured minimum length.
    pub const PASSWORD_OUT_OF_RANGE: &str = crate::SecurityReason::PasswordOutOfRange.code();
    /// Invalid v2 password hash.
    pub const V2_PASSWORD_HASH_INVALID: &str = crate::SecurityReason::V2PasswordHashInvalid.code();
    /// Unsupported password hash version.
    pub const PASSWORD_HASH_VERSION_UNSUPPORTED: &str =
        crate::SecurityReason::PasswordHashVersionUnsupported.code();
    /// Unknown actor capability claim.
    pub const ACTOR_CAPABILITY_CLAIM_UNKNOWN: &str =
        crate::SecurityReason::ActorCapabilityClaimUnknown.code();
    /// Token subject no longer exists.
    pub const TOKEN_SUBJECT_NO_LONGER_EXISTS: &str =
        crate::SecurityReason::TokenSubjectNoLongerExists.code();
    /// Session duration must be between 1 and 365 days.
    pub const SESSION_DURATION_OUT_OF_RANGE: &str =
        crate::SecurityReason::SessionDurationOutOfRange.code();
    /// Authentication session was invalidated.
    pub const AUTHENTICATION_SESSION_INVALIDATED: &str =
        crate::SecurityReason::AuthenticationSessionInvalidated.code();
    /// Cannot resolve the backup download signing key for this user.
    pub const CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR: &str =
        crate::SecurityReason::CannotResolveBackupDownloadSigningKeyActor.code();
    /// Cannot resolve the release candidate signing key for this user.
    pub const CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR: &str =
        crate::SecurityReason::CannotResolveReleaseCandidateSigningKeyActor.code();
    /// Release candidate token missing episode scope id.
    pub const RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID: &str =
        crate::SecurityReason::ReleaseCandidateTokenMissingEpisodeScopeId.code();
    /// Release candidate token missing episode-set scope id.
    pub const RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID: &str =
        crate::SecurityReason::ReleaseCandidateTokenMissingEpisodeSetScopeId.code();
    /// Release candidate token has empty episode-set scope.
    pub const RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE: &str =
        crate::SecurityReason::ReleaseCandidateTokenEmptyEpisodeSetScope.code();
    /// Release candidate token missing collection scope id.
    pub const RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID: &str =
        crate::SecurityReason::ReleaseCandidateTokenMissingCollectionScopeId.code();
    /// Release candidate token missing series movie scope id.
    pub const RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID: &str =
        crate::SecurityReason::ReleaseCandidateTokenMissingSeriesMovieScopeId.code();
    /// Release candidate token has unknown scope.
    pub const RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE: &str =
        crate::SecurityReason::ReleaseCandidateTokenUnknownScope.code();
    /// Release candidate token requires a source hint.
    pub const RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT: &str =
        crate::SecurityReason::ReleaseCandidateTokenRequiresSourceHint.code();
    /// Release candidate token requires a source title.
    pub const RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE: &str =
        crate::SecurityReason::ReleaseCandidateTokenRequiresSourceTitle.code();
    /// Release candidate token scope does not match request.
    pub const RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST: &str =
        crate::SecurityReason::ReleaseCandidateTokenScopeDoesNotMatchRequest.code();
    /// Malformed backup download token.
    pub const MALFORMED_BACKUP_DOWNLOAD_TOKEN: &str =
        crate::SecurityReason::MalformedBackupDownloadToken.code();
    /// Backup download token subject is empty.
    pub const BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY: &str =
        crate::SecurityReason::BackupDownloadTokenSubjectEmpty.code();
    /// Invalid backup download token.
    pub const BACKUP_DOWNLOAD_TOKEN_INVALID: &str =
        crate::SecurityReason::BackupDownloadTokenInvalid.code();
    /// Invalid backup download token kind.
    pub const BACKUP_DOWNLOAD_TOKEN_KIND_INVALID: &str =
        crate::SecurityReason::BackupDownloadTokenKindInvalid.code();
    /// Backup download token subject does not match actor.
    pub const BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR: &str =
        crate::SecurityReason::BackupDownloadTokenSubjectDoesNotMatchActor.code();
    /// Backup download token filename does not match request.
    pub const BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST: &str =
        crate::SecurityReason::BackupDownloadTokenFilenameDoesNotMatchRequest.code();
    /// Unknown backup download subject.
    pub const BACKUP_DOWNLOAD_SUBJECT_UNKNOWN: &str =
        crate::SecurityReason::BackupDownloadSubjectUnknown.code();
    /// Invalid release candidate token kind.
    pub const RELEASE_CANDIDATE_TOKEN_KIND_INVALID: &str =
        crate::SecurityReason::ReleaseCandidateTokenKindInvalid.code();
    /// Release candidate token subject does not match actor.
    pub const RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR: &str =
        crate::SecurityReason::ReleaseCandidateTokenSubjectDoesNotMatchActor.code();
    /// Release candidate token title does not match request.
    pub const RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST: &str =
        crate::SecurityReason::ReleaseCandidateTokenTitleDoesNotMatchRequest.code();
    /// The release reports fewer seeders than the minimum for this indexer.
    pub const RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER: &str =
        crate::SecurityReason::ReleaseReportsSeedersBelowMinimumIndexer.code();
    /// Malformed token.
    pub const MALFORMED_TOKEN: &str = crate::SecurityReason::MalformedToken.code();
    /// Unknown token subject.
    pub const TOKEN_SUBJECT_UNKNOWN: &str = crate::SecurityReason::TokenSubjectUnknown.code();
    /// Invalid token.
    pub const TOKEN_INVALID: &str = crate::SecurityReason::TokenInvalid.code();
    /// Invalid OAuth token claims.
    pub const OAUTH_TOKEN_CLAIMS_INVALID: &str =
        crate::SecurityReason::OauthTokenClaimsInvalid.code();
    /// OAuth tokens cannot carry app permissions.
    pub const OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS: &str =
        crate::SecurityReason::OauthTokensCannotCarryAppPermissions.code();
    /// Invalid password-change enrollment token claims.
    pub const PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID: &str =
        crate::SecurityReason::PasswordChangeEnrollmentTokenClaimsInvalid.code();
    /// OAuth tokens cannot carry actor capabilities.
    pub const OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES: &str =
        crate::SecurityReason::OauthTokensCannotCarryActorCapabilities.code();
    /// Restricted authentication tokens cannot carry actor capabilities.
    pub const RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES: &str =
        crate::SecurityReason::RestrictedAuthenticationTokensCannotCarryActorCapabilities.code();
    /// Username is required.
    pub const USERNAME_REQUIRED: &str = crate::SecurityReason::UsernameRequired.code();
    /// Invalid credentials.
    pub const CREDENTIALS_INVALID: &str = crate::SecurityReason::CredentialsInvalid.code();
    /// Current password is required for reauthentication.
    pub const CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION: &str =
        crate::SecurityReason::CurrentPasswordRequiredReauthentication.code();
    /// Password reauthentication is unavailable for this account.
    pub const PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT: &str =
        crate::SecurityReason::PasswordReauthenticationUnavailableAccount.code();
    /// Invalid current password.
    pub const CURRENT_PASSWORD_INVALID: &str = crate::SecurityReason::CurrentPasswordInvalid.code();
    /// TOTP is already enabled.
    pub const TOTP_ALREADY_ENABLED: &str = crate::SecurityReason::TotpAlreadyEnabled.code();
    /// Totp challenge was not found.
    pub const TOTP_CHALLENGE_NOT_FOUND: &str = crate::SecurityReason::TotpChallengeNotFound.code();
    /// TOTP enrollment challenge has expired.
    pub const TOTP_ENROLLMENT_CHALLENGE_EXPIRED: &str =
        crate::SecurityReason::TotpEnrollmentChallengeExpired.code();
    /// Backup password is required for full backups.
    pub const BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS: &str =
        crate::SecurityReason::BackupPasswordRequiredFullBackups.code();
    /// Backup export requires a configured encryption master key.
    pub const BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY: &str =
        crate::SecurityReason::BackupExportRequiresConfiguredEncryptionMasterKey.code();
    /// A manual backup is already running.
    pub const MANUAL_BACKUP_ALREADY_RUNNING: &str =
        crate::SecurityReason::ManualBackupAlreadyRunning.code();
    /// Invalid backup filename.
    pub const BACKUP_FILENAME_INVALID: &str = crate::SecurityReason::BackupFilenameInvalid.code();
    /// Backup metadata was not found.
    pub const BACKUP_METADATA_NOT_FOUND: &str =
        crate::SecurityReason::BackupMetadataNotFound.code();
    /// Backup bundle is still being created.
    pub const BACKUP_BUNDLE_STILL_BEING_CREATED: &str =
        crate::SecurityReason::BackupBundleStillBeingCreated.code();
    /// Backup bundle was not found.
    pub const BACKUP_BUNDLE_NOT_FOUND: &str = crate::SecurityReason::BackupBundleNotFound.code();
    /// Failed to resolve the configured local backup time.
    pub const FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME: &str =
        crate::SecurityReason::FailedResolveConfiguredLocalBackupTime.code();
    /// Failed to compute next backup day.
    pub const FAILED_COMPUTE_NEXT_BACKUP_DAY: &str =
        crate::SecurityReason::FailedComputeNextBackupDay.code();
    /// Backup encryption metadata is invalid.
    pub const BACKUP_ENCRYPTION_METADATA_INVALID: &str =
        crate::SecurityReason::BackupEncryptionMetadataInvalid.code();
    /// Encrypted backup payload is truncated or invalid.
    pub const ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID: &str =
        crate::SecurityReason::EncryptedBackupPayloadTruncatedInvalid.code();
    /// Failed to decrypt backup bundle: wrong password or corrupted data.
    pub const FAILED_DECRYPT_BACKUP_BUNDLE: &str =
        crate::SecurityReason::FailedDecryptBackupBundle.code();
    /// The backup's tables do not match what this version of Scryer can restore.
    pub const BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG: &str =
        crate::SecurityReason::BackupBundleTableSetDoesNotMatchCurrentRestoreCatalog.code();
    /// Backup export requires a non-empty password.
    pub const BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD: &str =
        crate::SecurityReason::BackupExportRequiresNonEmptyPassword.code();
    /// This backup bundle is encrypted and requires a password.
    pub const BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD: &str =
        crate::SecurityReason::BackupBundleEncryptedRequiresPassword.code();
    /// A backup payload has more entries than a backup bundle holds.
    pub const BACKUP_BUNDLE_TOO_MANY_ENTRIES: &str =
        crate::SecurityReason::BackupBundleTooManyEntries.code();
    /// A backup payload holds an entry that is not a regular file or directory.
    pub const BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED: &str =
        crate::SecurityReason::BackupBundleEntryTypeUnsupported.code();
    /// Unpacking a backup would leave too little free space for restore scratch.
    pub const BACKUP_BUNDLE_SCRATCH_SPACE_LOW: &str =
        crate::SecurityReason::BackupBundleScratchSpaceLow.code();
    /// Login verification challenge is unavailable.
    pub const LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE: &str =
        crate::SecurityReason::LoginVerificationChallengeUnavailable.code();
    /// Login verification challenge has expired.
    pub const LOGIN_VERIFICATION_CHALLENGE_EXPIRED: &str =
        crate::SecurityReason::LoginVerificationChallengeExpired.code();
    /// Requested login verification factor is unavailable.
    pub const REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE: &str =
        crate::SecurityReason::RequestedLoginVerificationFactorUnavailable.code();
    /// Login verification user is unavailable.
    pub const LOGIN_VERIFICATION_USER_UNAVAILABLE: &str =
        crate::SecurityReason::LoginVerificationUserUnavailable.code();
    /// Login verification challenge was invalidated.
    pub const LOGIN_VERIFICATION_CHALLENGE_INVALIDATED: &str =
        crate::SecurityReason::LoginVerificationChallengeInvalidated.code();
    /// Login verification challenge was already used.
    pub const LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED: &str =
        crate::SecurityReason::LoginVerificationChallengeAlreadyUsed.code();
    /// Passkey authentication is not configured.
    pub const PASSKEY_AUTHENTICATION_NOT_CONFIGURED: &str =
        crate::SecurityReason::PasskeyAuthenticationNotConfigured.code();
    /// Passkey authentication is unavailable while form login is disabled.
    pub const PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED: &str =
        crate::SecurityReason::PasskeyAuthenticationUnavailableWhileFormLoginDisabled.code();
    /// Failed to start passkey registration.
    pub const FAILED_START_PASSKEY_REGISTRATION: &str =
        crate::SecurityReason::FailedStartPasskeyRegistration.code();
    /// Passkey challenge was not found.
    pub const PASSKEY_CHALLENGE_NOT_FOUND: &str =
        crate::SecurityReason::PasskeyChallengeNotFound.code();
    /// Passkey challenge does not belong to the current user.
    pub const PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER: &str =
        crate::SecurityReason::PasskeyChallengeDoesNotBelongCurrentUser.code();
    /// Passkey challenge is not a registration ceremony.
    pub const PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY: &str =
        crate::SecurityReason::PasskeyChallengeNotRegistrationCeremony.code();
    /// Passkey challenge has an unexpected registration purpose.
    pub const PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE: &str =
        crate::SecurityReason::PasskeyChallengeUnexpectedRegistrationPurpose.code();
    /// Passkey challenge has expired.
    pub const PASSKEY_CHALLENGE_EXPIRED: &str =
        crate::SecurityReason::PasskeyChallengeExpired.code();
    /// Invalid passkey registration response payload.
    pub const PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID: &str =
        crate::SecurityReason::PasskeyRegistrationResponsePayloadInvalid.code();
    /// Passkey challenge stored an authentication ceremony.
    pub const PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY: &str =
        crate::SecurityReason::PasskeyChallengeStoredAuthenticationCeremony.code();
    /// Failed to finish passkey registration.
    pub const FAILED_FINISH_PASSKEY_REGISTRATION: &str =
        crate::SecurityReason::FailedFinishPasskeyRegistration.code();
    /// A passkey with this credential id is already registered.
    pub const PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED: &str =
        crate::SecurityReason::PasskeyCredentialIdAlreadyRegistered.code();
    /// Passkey reauthentication is unavailable for this account.
    pub const PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT: &str =
        crate::SecurityReason::PasskeyReauthenticationUnavailableAccount.code();
    /// Failed to start passkey authentication.
    pub const FAILED_START_PASSKEY_AUTHENTICATION: &str =
        crate::SecurityReason::FailedStartPasskeyAuthentication.code();
    /// Failed to start discoverable passkey authentication.
    pub const FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION: &str =
        crate::SecurityReason::FailedStartDiscoverablePasskeyAuthentication.code();
    /// Passkey reauthentication challenge belongs to another user.
    pub const PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER: &str =
        crate::SecurityReason::PasskeyReauthenticationChallengeBelongsAnotherUser.code();
    /// Passkey challenge is not an authentication ceremony.
    pub const PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY: &str =
        crate::SecurityReason::PasskeyChallengeNotAuthenticationCeremony.code();
    /// Passkey challenge has an unexpected authentication purpose.
    pub const PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE: &str =
        crate::SecurityReason::PasskeyChallengeUnexpectedAuthenticationPurpose.code();
    /// Passkey challenge does not belong to this login verification.
    pub const PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION: &str =
        crate::SecurityReason::PasskeyChallengeDoesNotBelongLoginVerification.code();
    /// Passkey challenge is not actor-bound.
    pub const PASSKEY_CHALLENGE_NOT_ACTOR_BOUND: &str =
        crate::SecurityReason::PasskeyChallengeNotActorBound.code();
    /// Passkey challenge session has been invalidated.
    pub const PASSKEY_CHALLENGE_SESSION_INVALIDATED: &str =
        crate::SecurityReason::PasskeyChallengeSessionInvalidated.code();
    /// Invalid passkey authentication response payload.
    pub const PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID: &str =
        crate::SecurityReason::PasskeyAuthenticationResponsePayloadInvalid.code();
    /// Passkey challenge stored a registration ceremony.
    pub const PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY: &str =
        crate::SecurityReason::PasskeyChallengeStoredRegistrationCeremony.code();
    /// Passkey credential was not found.
    pub const PASSKEY_CREDENTIAL_NOT_FOUND: &str =
        crate::SecurityReason::PasskeyCredentialNotFound.code();
    /// Passkey credential does not belong to the challenge user.
    pub const PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER: &str =
        crate::SecurityReason::PasskeyCredentialDoesNotBelongChallengeUser.code();
    /// Failed to finish passkey authentication.
    pub const FAILED_FINISH_PASSKEY_AUTHENTICATION: &str =
        crate::SecurityReason::FailedFinishPasskeyAuthentication.code();
    /// Passkey credential changed during authentication.
    pub const PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION: &str =
        crate::SecurityReason::PasskeyCredentialChangedDuringAuthentication.code();
    /// Failed to identify discoverable passkey authentication.
    pub const FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION: &str =
        crate::SecurityReason::FailedIdentifyDiscoverablePasskeyAuthentication.code();
    /// Discoverable passkey credential was not found.
    pub const DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND: &str =
        crate::SecurityReason::DiscoverablePasskeyCredentialNotFound.code();
    /// Discoverable passkey credential does not belong to the resolved user.
    pub const DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER: &str =
        crate::SecurityReason::DiscoverablePasskeyCredentialDoesNotBelongResolvedUser.code();
    /// Failed to finish discoverable passkey authentication.
    pub const FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION: &str =
        crate::SecurityReason::FailedFinishDiscoverablePasskeyAuthentication.code();
    /// Discoverable passkey credential changed during authentication.
    pub const DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION: &str =
        crate::SecurityReason::DiscoverablePasskeyCredentialChangedDuringAuthentication.code();
    /// Passkey factor is no longer available.
    pub const PASSKEY_FACTOR_UNAVAILABLE: &str =
        crate::SecurityReason::PasskeyFactorUnavailable.code();
    /// Passkey credential does not belong to this login verification.
    pub const PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION: &str =
        crate::SecurityReason::PasskeyCredentialDoesNotBelongLoginVerification.code();
    /// Anonymous is reserved for authless audit attribution.
    pub const ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION: &str =
        crate::SecurityReason::AnonymousReservedAuthlessAuditAttribution.code();
    /// The username recovery-admin is reserved for instance recovery.
    pub const RESERVED_INSTANCE_RECOVERY: &str =
        crate::SecurityReason::ReservedInstanceRecovery.code();
    /// Admin username is required.
    pub const ADMIN_USERNAME_REQUIRED: &str = crate::SecurityReason::AdminUsernameRequired.code();
    /// Admin password is required.
    pub const ADMIN_PASSWORD_REQUIRED: &str = crate::SecurityReason::AdminPasswordRequired.code();
    /// Admin is disabled by SCRYER_DISABLE_DEFAULT_ADMIN; remove that setting and restart before using the default administrator.
    pub const ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN: &str =
        crate::SecurityReason::AdminDisabledScryerDisableDefaultAdmin.code();
    /// SCRYER_ADMIN_USERNAME must name a non-reserved local administrator.
    pub const SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR: &str =
        crate::SecurityReason::ScryerAdminUsernameMustNameNonReservedLocalAdministrator.code();
    /// SCRYER_ADMIN_PASSWORD_RESET requires SCRYER_ADMIN_PASSWORD or SCRYER_ADMIN_PASSWORD_FILE.
    pub const ADMIN_RESET_PASSWORD_REQUIRED: &str =
        crate::SecurityReason::AdminResetPasswordRequired.code();
    /// Cannot provision or select admin while SCRYER_DISABLE_DEFAULT_ADMIN is true.
    pub const CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE: &str =
        crate::SecurityReason::CannotProvisionSelectAdminWhileScryerDisableDefaultAdminTrue.code();
    /// SCRYER_ADMIN_USERNAME conflicts with an existing username; use its exact stored spelling.
    pub const SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME: &str =
        crate::SecurityReason::ScryerAdminUsernameConflictsExistingUsername.code();
    /// Selected bootstrap account must already be an enabled local full administrator; use recovery for lockouts.
    pub const SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR: &str =
        crate::SecurityReason::SelectedBootstrapAccountMustAlreadyEnabledLocalFullAdministrator
            .code();
    /// New bootstrap administrator requires SCRYER_ADMIN_PASSWORD or SCRYER_ADMIN_PASSWORD_FILE.
    pub const BOOTSTRAP_ADMIN_PASSWORD_REQUIRED: &str =
        crate::SecurityReason::BootstrapAdminPasswordRequired.code();
    /// SCRYER_DISABLE_DEFAULT_ADMIN requires another enabled local full administrator with a usable password.
    pub const ALTERNATIVE_LOCAL_ADMIN_REQUIRED: &str =
        crate::SecurityReason::AlternativeLocalAdminRequired.code();
    /// Bootstrap administrator has no usable credentials.
    pub const BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS: &str =
        crate::SecurityReason::BootstrapAdministratorNoUsableCredentials.code();
    /// Cannot disable admin without another usable administrator.
    pub const CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR: &str =
        crate::SecurityReason::CannotDisableAdminWithoutAnotherUsableAdministrator.code();
    /// Recovery admin user is externally managed and cannot be repaired for local login.
    pub const RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN: &str =
        crate::SecurityReason::RecoveryAdminUserExternallyManagedCannotRepairedLocalLogin.code();
    /// Cannot create admin while SCRYER_DISABLE_DEFAULT_ADMIN is true.
    pub const CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE: &str =
        crate::SecurityReason::CannotCreateAdminWhileScryerDisableDefaultAdminTrue.code();
    /// This user already exists.
    pub const USER_ALREADY_EXISTS: &str = crate::SecurityReason::UserAlreadyExists.code();
    /// Externally managed users cannot set a Scryer password.
    pub const EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD: &str =
        crate::SecurityReason::ExternallyManagedUsersCannotSetScryerPassword.code();
    /// Account has no password set.
    pub const ACCOUNT_NO_PASSWORD_SET: &str = crate::SecurityReason::AccountNoPasswordSet.code();
    /// Current password is incorrect.
    pub const CURRENT_PASSWORD_INCORRECT: &str =
        crate::SecurityReason::CurrentPasswordIncorrect.code();
    /// Current password is required.
    pub const CURRENT_PASSWORD_REQUIRED: &str =
        crate::SecurityReason::CurrentPasswordRequired.code();
    /// Use change_own_password to update your own password.
    pub const USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD: &str =
        crate::SecurityReason::UseChangeOwnPasswordUpdateOwnPassword.code();
    /// New password must differ from the temporary password.
    pub const NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD: &str =
        crate::SecurityReason::NewPasswordMustDifferTemporaryPassword.code();
    /// Cannot remove your own user-management or permission-management access.
    pub const CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS: &str =
        crate::SecurityReason::CannotRemoveOwnUserManagementPermissionManagementAccess.code();
    /// Cannot demote the last full administrator.
    pub const CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR: &str =
        crate::SecurityReason::CannotDemoteLastFullAdministrator.code();
    /// Cannot change login status for the current user.
    pub const CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER: &str =
        crate::SecurityReason::CannotChangeLoginStatusCurrentUser.code();
    /// Recovery-admin login is managed by the environment.
    pub const RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT: &str =
        crate::SecurityReason::RecoveryAdminLoginManagedEnvironment.code();
    /// Cannot disable the last usable full administrator.
    pub const CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR: &str =
        crate::SecurityReason::CannotDisableLastUsableFullAdministrator.code();
    /// Cannot delete current user.
    pub const CANNOT_DELETE_CURRENT_USER: &str =
        crate::SecurityReason::CannotDeleteCurrentUser.code();
    /// Cannot delete the default admin; disable its login instead.
    pub const CANNOT_DELETE_DEFAULT_ADMIN: &str =
        crate::SecurityReason::CannotDeleteDefaultAdmin.code();
    /// Cannot delete the last full administrator.
    pub const CANNOT_DELETE_LAST_FULL_ADMINISTRATOR: &str =
        crate::SecurityReason::CannotDeleteLastFullAdministrator.code();
    /// Cannot reset your own authentication factors.
    pub const CANNOT_RESET_OWN_AUTHENTICATION_FACTORS: &str =
        crate::SecurityReason::CannotResetOwnAuthenticationFactors.code();
    /// Encrypted backup header is truncated.
    pub const ENCRYPTED_BACKUP_HEADER_TRUNCATED: &str =
        crate::SecurityReason::EncryptedBackupHeaderTruncated.code();
    /// This encrypted backup version is not supported.
    pub const ENCRYPTED_BACKUP_VERSION_UNSUPPORTED: &str =
        crate::SecurityReason::EncryptedBackupVersionUnsupported.code();
    /// Encrypted backup metadata header is truncated.
    pub const ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED: &str =
        crate::SecurityReason::EncryptedBackupMetadataHeaderTruncated.code();
    /// Encrypted backup metadata is truncated.
    pub const ENCRYPTED_BACKUP_METADATA_TRUNCATED: &str =
        crate::SecurityReason::EncryptedBackupMetadataTruncated.code();
    /// Failed to derive backup encryption key from password.
    pub const FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD: &str =
        crate::SecurityReason::FailedDeriveBackupEncryptionKeyPassword.code();
    /// Encrypted backup payload length is invalid.
    pub const ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID: &str =
        crate::SecurityReason::EncryptedBackupPayloadLengthInvalid.code();
    /// Encrypted backup payload length is truncated.
    pub const ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED: &str =
        crate::SecurityReason::EncryptedBackupPayloadLengthTruncated.code();
    /// Backup manifest missing.
    pub const BACKUP_MANIFEST_MISSING: &str = crate::SecurityReason::BackupManifestMissing.code();
    /// Backup manifest is invalid.
    pub const BACKUP_MANIFEST_INVALID: &str = crate::SecurityReason::BackupManifestInvalid.code();
    /// Backup secrets payload missing.
    pub const BACKUP_SECRETS_PAYLOAD_MISSING: &str =
        crate::SecurityReason::BackupSecretsPayloadMissing.code();
    /// Backup secrets payload is invalid.
    pub const BACKUP_SECRETS_PAYLOAD_INVALID: &str =
        crate::SecurityReason::BackupSecretsPayloadInvalid.code();
    /// The prepared backup directory contains an unsupported entry.
    pub const PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY: &str =
        crate::SecurityReason::PreparedBackupDirectoryContainsUnsupportedEntry.code();
    /// This backup format version is not supported.
    pub const BACKUP_FORMAT_VERSION_UNSUPPORTED: &str =
        crate::SecurityReason::BackupFormatVersionUnsupported.code();
    /// Backup part path must be a regular file.
    pub const BACKUP_PART_PATH_INVALID: &str = crate::SecurityReason::BackupPartPathInvalid.code();
    /// Backup part path escapes the bundle root.
    pub const BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT: &str =
        crate::SecurityReason::BackupPartPathEscapesBundleRoot.code();
    /// Backup part path is unreadable.
    pub const BACKUP_PART_PATH_UNREADABLE: &str =
        crate::SecurityReason::BackupPartPathUnreadable.code();
    /// A backup checksum does not match.
    pub const BACKUP_CHECKSUM_MISMATCH: &str = crate::SecurityReason::BackupChecksumMismatch.code();
    /// The backup checksum manifest is incomplete.
    pub const BACKUP_CHECKSUM_MANIFEST_INCOMPLETE: &str =
        crate::SecurityReason::BackupChecksumManifestIncomplete.code();
    /// The backup could not be created.
    pub const BACKUP_CREATION_FAILED: &str = crate::SecurityReason::BackupCreationFailed.code();
    /// The backup bundle is invalid.
    pub const BACKUP_BUNDLE_INVALID: &str = crate::SecurityReason::BackupBundleInvalid.code();
    /// The external account could not be linked.
    pub const EXTERNAL_ACCOUNT_LINK_FAILED: &str =
        crate::SecurityReason::ExternalAccountLinkFailed.code();
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        EXTERNAL_ACCOUNT_LINK_FAILED,
        RELEASE_TOKEN_EXPIRED,
        RELEASE_TOKEN_INVALID,
        EXTERNAL_ACCOUNT_LINKED_ELSEWHERE,
        EXTERNAL_ACCOUNT_IDENTITY_MISMATCH,
        CONNECTION_NOT_CONFIGURED,
        CONNECTION_DISABLED,
        NOT_ENABLED,
        PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH,
        VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER,
        VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION,
        USER_NOT_FOUND,
        JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER,
        JELLYFIN_INVITE_API_KEY_REQUIRED,
        SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER,
        JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED,
        PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER,
        PLEX_INVITE_TOKEN_REQUIRED,
        SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT,
        PLEX_ACCOUNT_ALREADY_LINKED_INVITED,
        EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER,
        EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY,
        SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER,
        EMBY_ACCOUNT_ALREADY_LINKED_INVITED,
        EMBY_SIGN_FAILED,
        EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY,
        EMBY_CONNECT_SIGN_DISABLED_CONNECTION,
        EXTERNAL_ACCOUNT_DISABLED_INVALID,
        JELLYFIN_USER_ID_INVALID,
        OAUTH_GRANT_UNAVAILABLE,
        OAUTH_CLIENT_UNAVAILABLE,
        JELLYFIN_CONNECTION_UNAVAILABLE,
        JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED,
        JELLYFIN_USER_VERIFICATION_FAILED,
        JELLYFIN_LINK_AUTHORIZATION_CHANGED,
        JELLYFIN_CREDENTIALS_INVALID,
        EXTERNAL_ACCOUNT_NOT_INVITED,
        CREDENTIALS_UNAVAILABLE,
        EXTERNAL_ACCOUNT_DISABLED,
        COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT,
        EXTERNAL_ACCOUNT_NOT_FOUND,
        LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN,
        PASSWORD_REQUIRED,
        RELEASE_CANDIDATE_EXPIRED,
        PASSWORD_OUT_OF_RANGE,
        V2_PASSWORD_HASH_INVALID,
        PASSWORD_HASH_VERSION_UNSUPPORTED,
        ACTOR_CAPABILITY_CLAIM_UNKNOWN,
        TOKEN_SUBJECT_NO_LONGER_EXISTS,
        SESSION_DURATION_OUT_OF_RANGE,
        AUTHENTICATION_SESSION_INVALIDATED,
        CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR,
        CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR,
        RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID,
        RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID,
        RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE,
        RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID,
        RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID,
        RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE,
        RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT,
        RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE,
        RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST,
        MALFORMED_BACKUP_DOWNLOAD_TOKEN,
        BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY,
        BACKUP_DOWNLOAD_TOKEN_INVALID,
        BACKUP_DOWNLOAD_TOKEN_KIND_INVALID,
        BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR,
        BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST,
        BACKUP_DOWNLOAD_SUBJECT_UNKNOWN,
        RELEASE_CANDIDATE_TOKEN_KIND_INVALID,
        RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR,
        RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST,
        RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER,
        MALFORMED_TOKEN,
        TOKEN_SUBJECT_UNKNOWN,
        TOKEN_INVALID,
        OAUTH_TOKEN_CLAIMS_INVALID,
        OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS,
        PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID,
        OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES,
        RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES,
        USERNAME_REQUIRED,
        CREDENTIALS_INVALID,
        CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION,
        PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT,
        CURRENT_PASSWORD_INVALID,
        TOTP_ALREADY_ENABLED,
        TOTP_CHALLENGE_NOT_FOUND,
        TOTP_ENROLLMENT_CHALLENGE_EXPIRED,
        BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS,
        BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY,
        MANUAL_BACKUP_ALREADY_RUNNING,
        BACKUP_FILENAME_INVALID,
        BACKUP_METADATA_NOT_FOUND,
        BACKUP_BUNDLE_STILL_BEING_CREATED,
        BACKUP_BUNDLE_NOT_FOUND,
        FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME,
        FAILED_COMPUTE_NEXT_BACKUP_DAY,
        BACKUP_ENCRYPTION_METADATA_INVALID,
        ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID,
        FAILED_DECRYPT_BACKUP_BUNDLE,
        BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG,
        BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD,
        BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD,
        BACKUP_BUNDLE_TOO_MANY_ENTRIES,
        BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED,
        BACKUP_BUNDLE_SCRATCH_SPACE_LOW,
        LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE,
        LOGIN_VERIFICATION_CHALLENGE_EXPIRED,
        REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE,
        LOGIN_VERIFICATION_USER_UNAVAILABLE,
        LOGIN_VERIFICATION_CHALLENGE_INVALIDATED,
        LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED,
        PASSKEY_AUTHENTICATION_NOT_CONFIGURED,
        PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED,
        FAILED_START_PASSKEY_REGISTRATION,
        PASSKEY_CHALLENGE_NOT_FOUND,
        PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER,
        PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY,
        PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE,
        PASSKEY_CHALLENGE_EXPIRED,
        PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID,
        PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY,
        FAILED_FINISH_PASSKEY_REGISTRATION,
        PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED,
        PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT,
        FAILED_START_PASSKEY_AUTHENTICATION,
        FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION,
        PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER,
        PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY,
        PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE,
        PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION,
        PASSKEY_CHALLENGE_NOT_ACTOR_BOUND,
        PASSKEY_CHALLENGE_SESSION_INVALIDATED,
        PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID,
        PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY,
        PASSKEY_CREDENTIAL_NOT_FOUND,
        PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER,
        FAILED_FINISH_PASSKEY_AUTHENTICATION,
        PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION,
        FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION,
        DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND,
        DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER,
        FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION,
        DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION,
        PASSKEY_FACTOR_UNAVAILABLE,
        PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION,
        ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION,
        RESERVED_INSTANCE_RECOVERY,
        ADMIN_USERNAME_REQUIRED,
        ADMIN_PASSWORD_REQUIRED,
        ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN,
        SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR,
        ADMIN_RESET_PASSWORD_REQUIRED,
        CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE,
        SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME,
        SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR,
        BOOTSTRAP_ADMIN_PASSWORD_REQUIRED,
        ALTERNATIVE_LOCAL_ADMIN_REQUIRED,
        BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS,
        CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR,
        RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN,
        CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE,
        USER_ALREADY_EXISTS,
        EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD,
        ACCOUNT_NO_PASSWORD_SET,
        CURRENT_PASSWORD_INCORRECT,
        CURRENT_PASSWORD_REQUIRED,
        USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD,
        NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD,
        CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS,
        CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR,
        CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER,
        RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT,
        CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR,
        CANNOT_DELETE_CURRENT_USER,
        CANNOT_DELETE_DEFAULT_ADMIN,
        CANNOT_DELETE_LAST_FULL_ADMINISTRATOR,
        CANNOT_RESET_OWN_AUTHENTICATION_FACTORS,
        ENCRYPTED_BACKUP_HEADER_TRUNCATED,
        ENCRYPTED_BACKUP_VERSION_UNSUPPORTED,
        ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED,
        ENCRYPTED_BACKUP_METADATA_TRUNCATED,
        FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD,
        ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID,
        ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED,
        BACKUP_MANIFEST_MISSING,
        BACKUP_MANIFEST_INVALID,
        BACKUP_SECRETS_PAYLOAD_MISSING,
        BACKUP_SECRETS_PAYLOAD_INVALID,
        PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY,
        BACKUP_FORMAT_VERSION_UNSUPPORTED,
        BACKUP_PART_PATH_INVALID,
        BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT,
        BACKUP_PART_PATH_UNREADABLE,
        BACKUP_CHECKSUM_MISMATCH,
        BACKUP_CHECKSUM_MANIFEST_INCOMPLETE,
        BACKUP_CREATION_FAILED,
        BACKUP_BUNDLE_INVALID,
    ];
}

pub mod rules {
    /// The rule pack is already up to date.
    pub const PACK_UP_TO_DATE: &str = "RULE_PACK_UP_TO_DATE";
    /// The rule uses a retired input field.
    pub const INPUT_RETIRED: &str = "RULE_INPUT_RETIRED";
    /// Request rules cannot target a person.
    pub const TARGETS_PERSON: &str = "RULE_TARGETS_PERSON";
    /// Rule validation failed.
    pub const VALIDATION_FAILED: &str = "RULE_VALIDATION_FAILED";
    /// At least one rule set field must be provided.
    pub const SET_FIELD_REQUIRED: &str = "RULE_SET_FIELD_REQUIRED";
    /// Rule set was not found.
    pub const SET_NOT_FOUND: &str = "RULE_SET_NOT_FOUND";
    /// This rule is tracked by a community pack. Change its settings through the tracked pack so membership revisions remain atomic, or copy it to customize its content.
    pub const TRACKED_COMMUNITY_PACK: &str = "RULE_TRACKED_COMMUNITY_PACK";
    /// This rule is managed by a convenience setting. Change the setting instead of editing the rule directly.
    pub const MANAGED_CONVENIENCE_SETTING: &str = "RULE_MANAGED_CONVENIENCE_SETTING";
    /// Managed TRaSH Guides locale packs use their predefined locale policy and cannot be filtered.
    pub const MANAGED_LOCALE_FILTER_FORBIDDEN: &str = "RULE_MANAGED_LOCALE_FILTER_FORBIDDEN";
    /// A tag filter only applies to managed rule sets.
    pub const TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS: &str =
        "RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS";
    /// Rule validation error.
    pub const VALIDATION_ERROR: &str = "RULE_VALIDATION_ERROR";
    /// Only one enabled rule may use an exclusive group.
    pub const ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP: &str =
        "RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP";
    /// Failed to build rules engine.
    pub const FAILED_BUILD_RULES_ENGINE: &str = "RULE_FAILED_BUILD_RULES_ENGINE";
    /// Media file  of title was not found.
    pub const MEDIA_FILE_NOT_FOUND: &str = "RULE_MEDIA_FILE_NOT_FOUND";
    /// The media file does not cover this episode.
    pub const MEDIA_FILE_DOES_NOT_COVER_EPISODE: &str = "RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE";
    /// Episode was not found.
    pub const EPISODE_NOT_FOUND: &str = "RULE_EPISODE_NOT_FOUND";
    /// The episode does not belong to this title.
    pub const EPISODE_DOES_NOT_BELONG_TITLE: &str = "RULE_EPISODE_DOES_NOT_BELONG_TITLE";
    /// An episode cannot be selected when testing a movie rule.
    pub const EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE: &str =
        "RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE";
    /// An episode is required when testing a series or anime rule.
    pub const EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE: &str =
        "RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE";
    /// Testing a saved rule cannot include a draft, edit, or copy context.
    pub const TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT: &str =
        "RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT";
    /// A preview requires either a draft or a saved rule set.
    pub const PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET: &str =
        "RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET";
    /// A preview cannot edit and copy a rule at the same time.
    pub const PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME: &str =
        "RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME";
    /// Copy_disables_source requires a copy source rule set.
    pub const COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET: &str =
        "RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET";
    /// Managed or tracked rules must be copied before editing.
    pub const MANAGED_TRACKED_RULES_INVALID: &str = "RULE_MANAGED_TRACKED_RULES_INVALID";
    /// Rules from this pack cannot be copied.
    pub const RULES_PACK_CANNOT_COPIED: &str = "RULE_RULES_PACK_CANNOT_COPIED";
    /// Copying a tracked rule requires disabling its source.
    pub const COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE: &str =
        "RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE";
    /// Rule source uses retired fields.
    pub const SOURCE_USES_RETIRED_FIELDS: &str = "RULE_SOURCE_USES_RETIRED_FIELDS";
    /// A title is required.
    pub const TITLE_REQUIRED: &str = "RULE_TITLE_REQUIRED";
    /// Test either a release name or a stored media file, not both.
    pub const TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH: &str =
        "RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH";
    /// Title and either a release name or a stored media file are required.
    pub const TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED: &str =
        "RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED";
    /// Release name is too large for a scoring preview.
    pub const RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW: &str =
        "RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW";
    /// A stored media file is scored from its own size and listing facts; size and listing inputs apply only to a release name.
    pub const STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS: &str =
        "RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS";
    /// Size bytes cannot be negative.
    pub const SIZE_BYTES_CANNOT_NEGATIVE: &str = "RULE_SIZE_BYTES_CANNOT_NEGATIVE";
    /// Published at must be an RFC 2822 or RFC 3339 timestamp.
    pub const PUBLISHED_INVALID: &str = "RULE_PUBLISHED_INVALID";
    /// Votes cannot be negative.
    pub const VOTES_CANNOT_NEGATIVE: &str = "RULE_VOTES_CANNOT_NEGATIVE";
    /// Indexer languages are too large for a scoring preview.
    pub const INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW: &str =
        "RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW";
    /// Bundled rule pack installation conflicted with another change.
    pub const BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE: &str =
        "RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE";
    /// Enabled templates must be unique members of the selected pack.
    pub const ENABLED_TEMPLATES_INVALID: &str = "RULE_ENABLED_TEMPLATES_INVALID";
    /// This rule pack is already installed.
    pub const PACK_ALREADY_INSTALLED: &str = "RULE_PACK_ALREADY_INSTALLED";
    /// Rule pack installation conflicted with another change.
    pub const PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE: &str =
        "RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE";
    /// Rule pack version or digest did not match the verified catalog release.
    pub const PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE: &str =
        "RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE";
    /// Tracked rule pack was not found.
    pub const TRACKED_RULE_PACK_NOT_FOUND: &str = "RULE_TRACKED_RULE_PACK_NOT_FOUND";
    /// Duplicate rule pack template ID.
    pub const PACK_TEMPLATE_ID_DUPLICATED: &str = "RULE_PACK_TEMPLATE_ID_DUPLICATED";
    /// Duplicate rule pack priority template ID.
    pub const PACK_PRIORITY_TEMPLATE_ID_DUPLICATED: &str =
        "RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED";
    /// Duplicate rule pack tag filter template ID.
    pub const PACK_TAG_FILTER_TEMPLATE_ID_DUPLICATED: &str =
        "RULE_PACK_TAG_FILTER_TEMPLATE_ID_DUPLICATED";
    /// Rule pack settings reference an unknown or removed template.
    pub const PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE: &str =
        "RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE";
    /// A tracked rule is missing.
    pub const TRACKED_RULE_REQUIRED: &str = "RULE_TRACKED_RULE_REQUIRED";
    /// Rule set is not tracked by a rule pack.
    pub const SET_NOT_TRACKED_RULE_PACK: &str = "RULE_SET_NOT_TRACKED_RULE_PACK";
    /// Tracked rule pack automatic updates are disabled.
    pub const TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED: &str =
        "RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED";
    /// Rule pack update must be a newer version.
    pub const PACK_UPDATE_INVALID: &str = "RULE_PACK_UPDATE_INVALID";
    /// Automatic rule pack updates require a stable patch on the installed major/minor.
    pub const AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR: &str =
        "RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR";
    /// The version is not a valid semantic version.
    pub const VERSION_INVALID: &str = "RULE_VERSION_INVALID";
    /// Cannot adopt duplicate legacy locale rules for this template.
    pub const CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES: &str =
        "RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES";
    /// The rule pack facet is invalid.
    pub const PACK_FACET_INVALID: &str = "RULE_PACK_FACET_INVALID";
    /// Tracked rule pack changed; reload and retry.
    pub const TRACKED_RULE_PACK_CHANGED: &str = "RULE_TRACKED_RULE_PACK_CHANGED";
    /// Invalid bundled TRaSH pack.
    pub const BUNDLED_TRASH_PACK_INVALID: &str = "RULE_BUNDLED_TRASH_PACK_INVALID";
    /// Bundled TRaSH pack has an unsupported identity or schema.
    pub const BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA: &str =
        "RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA";
    /// Bundled TRaSH pack contains no templates.
    pub const BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES: &str =
        "RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES";
    /// The rule source is invalid.
    pub const SOURCE_INVALID: &str = "RULE_SOURCE_INVALID";
    /// A builder document is not an object naming this rule's family and a
    /// document version.
    pub const BUILDER_MODEL_INVALID: &str = "RULE_BUILDER_MODEL_INVALID";
    /// A builder document is larger than a rule may store.
    pub const BUILDER_MODEL_TOO_LARGE: &str = "RULE_BUILDER_MODEL_TOO_LARGE";
    /// The rule builder has no schema for the asked family.
    pub const BUILDER_FAMILY_UNKNOWN: &str = "RULE_BUILDER_FAMILY_UNKNOWN";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        BUILDER_MODEL_INVALID,
        BUILDER_MODEL_TOO_LARGE,
        BUILDER_FAMILY_UNKNOWN,
        PACK_UP_TO_DATE,
        INPUT_RETIRED,
        TARGETS_PERSON,
        VALIDATION_FAILED,
        SET_FIELD_REQUIRED,
        SET_NOT_FOUND,
        TRACKED_COMMUNITY_PACK,
        MANAGED_CONVENIENCE_SETTING,
        MANAGED_LOCALE_FILTER_FORBIDDEN,
        TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS,
        VALIDATION_ERROR,
        ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP,
        FAILED_BUILD_RULES_ENGINE,
        MEDIA_FILE_NOT_FOUND,
        MEDIA_FILE_DOES_NOT_COVER_EPISODE,
        EPISODE_NOT_FOUND,
        EPISODE_DOES_NOT_BELONG_TITLE,
        EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE,
        EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE,
        TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT,
        PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET,
        PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME,
        COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET,
        MANAGED_TRACKED_RULES_INVALID,
        RULES_PACK_CANNOT_COPIED,
        COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE,
        SOURCE_USES_RETIRED_FIELDS,
        TITLE_REQUIRED,
        TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH,
        TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED,
        RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW,
        STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS,
        SIZE_BYTES_CANNOT_NEGATIVE,
        PUBLISHED_INVALID,
        VOTES_CANNOT_NEGATIVE,
        INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW,
        BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE,
        ENABLED_TEMPLATES_INVALID,
        PACK_ALREADY_INSTALLED,
        PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE,
        PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE,
        TRACKED_RULE_PACK_NOT_FOUND,
        PACK_TEMPLATE_ID_DUPLICATED,
        PACK_PRIORITY_TEMPLATE_ID_DUPLICATED,
        PACK_TAG_FILTER_TEMPLATE_ID_DUPLICATED,
        PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE,
        TRACKED_RULE_REQUIRED,
        SET_NOT_TRACKED_RULE_PACK,
        TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED,
        PACK_UPDATE_INVALID,
        AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR,
        VERSION_INVALID,
        CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES,
        PACK_FACET_INVALID,
        TRACKED_RULE_PACK_CHANGED,
        BUNDLED_TRASH_PACK_INVALID,
        BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA,
        BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES,
        SOURCE_INVALID,
    ];
}

pub mod oauth {
    /// The requested authorization scope is not supported.
    pub const INVALID_SCOPE: &str = "OAUTH_INVALID_SCOPE";
    /// Unknown OAuth client.
    pub const CLIENT_UNKNOWN: &str = "OAUTH_CLIENT_UNKNOWN";
    /// Invalid OAuth redirect URI.
    pub const REDIRECT_URI_INVALID: &str = "OAUTH_REDIRECT_URI_INVALID";
    /// Redirect_uri is not allowed for this OAuth client.
    pub const REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT: &str =
        "OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT";
    /// Oauth client was not found.
    pub const CLIENT_NOT_FOUND: &str = "OAUTH_CLIENT_NOT_FOUND";
    /// OAuth client is disabled or unavailable.
    pub const CLIENT_DISABLED_UNAVAILABLE: &str = "OAUTH_CLIENT_DISABLED_UNAVAILABLE";
    /// OAuth grant is revoked or unavailable.
    pub const GRANT_REVOKED_UNAVAILABLE: &str = "OAUTH_GRANT_REVOKED_UNAVAILABLE";
    /// Code_challenge_method must be S256.
    pub const CODE_CHALLENGE_METHOD_INVALID: &str = "OAUTH_CODE_CHALLENGE_METHOD_INVALID";
    /// Authorization code is invalid.
    pub const AUTHORIZATION_CODE_INVALID: &str = "OAUTH_AUTHORIZATION_CODE_INVALID";
    /// Authorization code is expired or already used.
    pub const AUTHORIZATION_CODE_EXPIRED_ALREADY_USED: &str =
        "OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED";
    /// Authorization code binding mismatch.
    pub const AUTHORIZATION_CODE_BINDING_MISMATCH: &str =
        "OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH";
    /// Authless authorization code is no longer allowed.
    pub const AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED: &str =
        "OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED";
    /// PKCE verification failed.
    pub const PKCE_VERIFICATION_FAILED: &str = "OAUTH_PKCE_VERIFICATION_FAILED";
    /// OAuth user no longer exists.
    pub const USER_NO_LONGER_EXISTS: &str = "OAUTH_USER_NO_LONGER_EXISTS";
    /// Authorization code session is no longer valid.
    pub const AUTHORIZATION_CODE_SESSION_UNAVAILABLE: &str =
        "OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE";
    /// Authorization code is no longer valid.
    pub const AUTHORIZATION_CODE_UNAVAILABLE: &str = "OAUTH_AUTHORIZATION_CODE_UNAVAILABLE";
    /// Refresh token is invalid.
    pub const REFRESH_TOKEN_INVALID: &str = "OAUTH_REFRESH_TOKEN_INVALID";
    /// Refresh token client mismatch.
    pub const REFRESH_TOKEN_CLIENT_MISMATCH: &str = "OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH";
    /// Refresh token is revoked.
    pub const REFRESH_TOKEN_REVOKED: &str = "OAUTH_REFRESH_TOKEN_REVOKED";
    /// Authless refresh grant is no longer allowed.
    pub const AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED: &str =
        "OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED";
    /// Refresh token was reused.
    pub const REFRESH_TOKEN_REUSED: &str = "OAUTH_REFRESH_TOKEN_REUSED";
    /// Refresh token session is no longer valid.
    pub const REFRESH_TOKEN_SESSION_UNAVAILABLE: &str = "OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE";
    /// OAuth client display name is required.
    pub const CLIENT_DISPLAY_NAME_REQUIRED: &str = "OAUTH_CLIENT_DISPLAY_NAME_REQUIRED";
    /// OAuth client display name must not exceed 120 characters.
    pub const CLIENT_DISPLAY_NAME_TOO_LONG: &str = "OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG";
    /// At least one OAuth redirect URI is required.
    pub const REDIRECT_URI_REQUIRED: &str = "OAUTH_REDIRECT_URI_REQUIRED";
    /// Custom OAuth redirect URIs must be absolute HTTPS URLs without credentials.
    pub const CUSTOM_OAUTH_REDIRECT_URIS_INVALID: &str = "OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID";
    /// OAuth redirect URIs must be unique.
    pub const REDIRECT_URIS_INVALID: &str = "OAUTH_REDIRECT_URIS_INVALID";
    /// OAuth token is malformed.
    pub const TOKEN_MALFORMED: &str = "OAUTH_TOKEN_MALFORMED";
    /// Code_challenge must be a valid S256 base64url value.
    pub const CODE_CHALLENGE_INVALID: &str = "OAUTH_CODE_CHALLENGE_INVALID";
    /// Code_verifier must be 43-128 RFC7636 unreserved characters.
    pub const CODE_VERIFIER_INVALID: &str = "OAUTH_CODE_VERIFIER_INVALID";
    /// Redirect_uri must not contain a fragment.
    pub const REDIRECT_URI_FRAGMENT_FORBIDDEN: &str = "OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN";
    /// More than one Jellyfin connection matches. Choose a connection.
    pub const JELLYFIN_CONNECTION_AMBIGUOUS: &str = "OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        INVALID_SCOPE,
        CLIENT_UNKNOWN,
        REDIRECT_URI_INVALID,
        REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT,
        CLIENT_NOT_FOUND,
        CLIENT_DISABLED_UNAVAILABLE,
        GRANT_REVOKED_UNAVAILABLE,
        CODE_CHALLENGE_METHOD_INVALID,
        AUTHORIZATION_CODE_INVALID,
        AUTHORIZATION_CODE_EXPIRED_ALREADY_USED,
        AUTHORIZATION_CODE_BINDING_MISMATCH,
        AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED,
        PKCE_VERIFICATION_FAILED,
        USER_NO_LONGER_EXISTS,
        AUTHORIZATION_CODE_SESSION_UNAVAILABLE,
        AUTHORIZATION_CODE_UNAVAILABLE,
        REFRESH_TOKEN_INVALID,
        REFRESH_TOKEN_CLIENT_MISMATCH,
        REFRESH_TOKEN_REVOKED,
        AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED,
        REFRESH_TOKEN_REUSED,
        REFRESH_TOKEN_SESSION_UNAVAILABLE,
        CLIENT_DISPLAY_NAME_REQUIRED,
        CLIENT_DISPLAY_NAME_TOO_LONG,
        REDIRECT_URI_REQUIRED,
        CUSTOM_OAUTH_REDIRECT_URIS_INVALID,
        REDIRECT_URIS_INVALID,
        TOKEN_MALFORMED,
        CODE_CHALLENGE_INVALID,
        CODE_VERIFIER_INVALID,
        REDIRECT_URI_FRAGMENT_FORBIDDEN,
        JELLYFIN_CONNECTION_AMBIGUOUS,
    ];
}

pub mod lifecycle {
    /// The candidate count changed. Review the current count before arming.
    pub const ARM_COUNT_MISMATCH: &str = "LIFECYCLE_ARM_COUNT_MISMATCH";
    /// Lifecycle exclusion was not found.
    pub const EXCLUSION_NOT_FOUND: &str = "LIFECYCLE_EXCLUSION_NOT_FOUND";
    /// The lifecycle rule failed to compile.
    pub const RULE_COMPILE_FAILED: &str = "LIFECYCLE_RULE_COMPILE_FAILED";
    /// Ambiguous lifecycle file coverage.
    pub const FILE_COVERAGE_AMBIGUOUS: &str = "LIFECYCLE_FILE_COVERAGE_AMBIGUOUS";
    /// Child deletion requires an episode or season.
    pub const CHILD_DELETION_SUBJECT_REQUIRED: &str = "LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED";
    /// Lifecycle unmonitoring candidate identity does not match its title.
    pub const CANDIDATE_TITLE_MISMATCH: &str = "LIFECYCLE_CANDIDATE_TITLE_MISMATCH";
    /// Lifecycle file targets changed; another evaluation is required.
    pub const FILE_TARGETS_CHANGED: &str = "LIFECYCLE_FILE_TARGETS_CHANGED";
    /// Lifecycle file ownership changed.
    pub const FILE_OWNERSHIP_CHANGED: &str = "LIFECYCLE_FILE_OWNERSHIP_CHANGED";
    /// This rule ships with Scryer and cannot be edited. It can be viewed, and its state changed.
    pub const SYSTEM_RULE_READ_ONLY: &str = "LIFECYCLE_SYSTEM_RULE_READ_ONLY";
    /// This rule ships with Scryer and cannot be renamed.
    pub const SYSTEM_RULE_RENAME_REFUSED: &str = "LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED";
    /// This rule ships with Scryer and cannot be deleted. Set it to Disabled instead.
    pub const SYSTEM_RULE_DELETE_REFUSED: &str = "LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED";
    /// This rule has already run actions on your library, and deleting it would erase the record of what it did. Set it to Disabled instead: the rule stops immediately and its history is kept.
    pub const RULE_DELETE_HAS_ACTION_HISTORY: &str = "LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY";
    /// This rule is acting on a title right now. Set it to Disabled, then delete it once that action finishes.
    /// Raised only while one of the rule's candidates is executing; otherwise a rule that never acted is deleted with its candidates.
    pub const RULE_DELETE_HAS_ACTIVE_CANDIDATES: &str =
        "LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES";
    /// Rule validation failed.
    pub const RULE_VALIDATION_FAILED: &str = "LIFECYCLE_RULE_VALIDATION_FAILED";
    /// Preview requires between one and fifty subjects.
    pub const PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE: &str =
        "LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE";
    /// Rule evaluation failed.
    pub const RULE_EVALUATION_FAILED: &str = "LIFECYCLE_RULE_EVALUATION_FAILED";
    /// Preview subject is missing, outside the rule libraries, or does not belong to the selected titles and scope.
    pub const PREVIEW_SUBJECT_OUTSIDE_LIBRARIES: &str =
        "LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES";
    /// This rule reads facts about specific people, so saving it needs permission to manage permissions. Ask an administrator to save it, or rewrite the rule without those facts.
    pub const PERSON_TARGETING_PERMISSION_REQUIRED: &str =
        "LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED";
    /// Lifecycle rule set was not found.
    pub const RULE_SET_NOT_FOUND: &str = "LIFECYCLE_RULE_SET_NOT_FOUND";
    /// Preview accepts at most 50 titles.
    pub const PREVIEW_TITLE_LIMIT_EXCEEDED: &str = "LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED";
    /// Grace period must be zero or more days.
    pub const GRACE_PERIOD_INVALID: &str = "LIFECYCLE_GRACE_PERIOD_INVALID";
    /// Grace period must be at most 3650 days (ten years).
    pub const GRACE_PERIOD_OUT_OF_RANGE: &str = "LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE";
    /// The rule's current revision stores its action the way builds before
    /// rules declared their own actions did. It is never evaluated or run
    /// until a revision that declares its actions replaces it.
    pub const RULE_ACTIONS_UNREADABLE: &str = "LIFECYCLE_RULE_ACTIONS_UNREADABLE";
    /// The rule is armed to run an action that deletes but has no most titles
    /// per run. It still evaluates and previews; its actions do not run until
    /// a maximum is set or the rule is disarmed.
    pub const RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN: &str =
        "LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN";
    /// Another save gave the rule a new revision first; this save wrote
    /// nothing and can be retried against the current revision.
    pub const RULE_REVISION_CONFLICT: &str = "LIFECYCLE_RULE_REVISION_CONFLICT";
    /// A previewed subject got neither a decision nor an error from the rule.
    pub const PREVIEW_NO_DECISION: &str = "LIFECYCLE_PREVIEW_NO_DECISION";
    /// A required field is empty.
    pub const FIELD_REQUIRED: &str = "LIFECYCLE_FIELD_REQUIRED";
    /// Movie titles do not have an episode inventory.
    pub const MOVIE_HAS_NO_EPISODES: &str = "LIFECYCLE_MOVIE_HAS_NO_EPISODES";
    /// Invalid lifecycle subject kind.
    pub const SUBJECT_KIND_INVALID: &str = "LIFECYCLE_SUBJECT_KIND_INVALID";
    /// Lifecycle subject ID is required.
    pub const SUBJECT_ID_REQUIRED: &str = "LIFECYCLE_SUBJECT_ID_REQUIRED";
    /// Lifecycle subject no longer belongs to this title was not found.
    pub const SUBJECT_NOT_FOUND: &str = "LIFECYCLE_SUBJECT_NOT_FOUND";
    /// This rule's action never changes anything, so it can only run as a dry run.
    pub const RULE_HAS_NO_EFFECT: &str = "LIFECYCLE_RULE_HAS_NO_EFFECT";
    /// The rule configuration must be reviewed again before arming deletion; reopen the confirmation.
    pub const ARM_CONFIRMATION_STALE: &str = "LIFECYCLE_ARM_CONFIRMATION_STALE";
    /// The rule changed while confirming; review it again before arming deletion.
    pub const RULE_CHANGED_WHILE_CONFIRMING: &str = "LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING";
    /// Lifecycle sequence step parameters are invalid.
    pub const SEQUENCE_STEP_PARAMETERS_INVALID: &str = "LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID";
    /// DeleteFiles requires an earlier Unmonitor step.
    pub const DELETE_FILES_UNMONITOR_STEP_MISSING: &str =
        "LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING";
    /// DeleteFiles has an incompatible Unmonitor prerequisite.
    pub const DELETE_FILES_UNMONITOR_STEP_MISMATCH: &str =
        "LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH";
    /// The lifecycle rule source is invalid.
    pub const RULE_SOURCE_INVALID: &str = "LIFECYCLE_RULE_SOURCE_INVALID";
    /// The rule source defines no action head, so it could never do anything.
    pub const ACTION_HEAD_REQUIRED: &str = "LIFECYCLE_ACTION_HEAD_REQUIRED";
    /// A `set_quality_profile` literal names no existing quality profile.
    pub const QUALITY_PROFILE_NOT_FOUND: &str = "LIFECYCLE_QUALITY_PROFILE_NOT_FOUND";
    /// A `move_to_library` literal names no library.
    pub const MOVE_LIBRARY_NOT_FOUND: &str = "LIFECYCLE_MOVE_LIBRARY_NOT_FOUND";
    /// A `move_to_library` literal names a library of another media kind
    /// than the rule's libraries.
    pub const MOVE_LIBRARY_FACET_MISMATCH: &str = "LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH";
    /// A `move_to_root` literal names no configured library root.
    pub const MOVE_ROOT_NOT_FOUND: &str = "LIFECYCLE_MOVE_ROOT_NOT_FOUND";
    /// A transcode head's literal names no transcode profile.
    pub const TRANSCODE_PROFILE_NOT_FOUND: &str = "LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND";
    /// A rule that can delete was saved or armed without the most titles it
    /// may act on in one run. The `destructiveActions` extension names the
    /// delete actions that require it.
    pub const RULE_MAX_TITLES_PER_RUN_REQUIRED: &str = "LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED";
    /// The most titles a rule acts on in one run is below one.
    pub const RULE_MAX_TITLES_PER_RUN_INVALID: &str = "LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID";
    /// A request to act now named no rule. Rules act only through their own
    /// fires, so acting now needs the rule to act for.
    pub const ACTION_RUN_RULE_REQUIRED: &str = "LIFECYCLE_ACTION_RUN_RULE_REQUIRED";
    /// A season's or an episode's files were to be deleted for an added
    /// quality profile. Only the whole title's files of an added profile can
    /// be deleted, which switches that profile off for the title.
    pub const QUALITY_PROFILE_PARTIAL_DELETE_UNSUPPORTED: &str =
        "LIFECYCLE_QUALITY_PROFILE_PARTIAL_DELETE_UNSUPPORTED";
    /// An evaluation of the whole title reached a file deletion. Files are
    /// deleted only per quality profile.
    pub const WHOLE_TITLE_FILE_DELETE_REFUSED: &str = "LIFECYCLE_WHOLE_TITLE_FILE_DELETE_REFUSED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        ARM_COUNT_MISMATCH,
        EXCLUSION_NOT_FOUND,
        RULE_COMPILE_FAILED,
        FILE_COVERAGE_AMBIGUOUS,
        CHILD_DELETION_SUBJECT_REQUIRED,
        CANDIDATE_TITLE_MISMATCH,
        FILE_TARGETS_CHANGED,
        FILE_OWNERSHIP_CHANGED,
        SYSTEM_RULE_READ_ONLY,
        SYSTEM_RULE_RENAME_REFUSED,
        SYSTEM_RULE_DELETE_REFUSED,
        RULE_DELETE_HAS_ACTION_HISTORY,
        RULE_DELETE_HAS_ACTIVE_CANDIDATES,
        RULE_VALIDATION_FAILED,
        PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE,
        RULE_EVALUATION_FAILED,
        PREVIEW_SUBJECT_OUTSIDE_LIBRARIES,
        PERSON_TARGETING_PERMISSION_REQUIRED,
        RULE_SET_NOT_FOUND,
        PREVIEW_TITLE_LIMIT_EXCEEDED,
        GRACE_PERIOD_INVALID,
        GRACE_PERIOD_OUT_OF_RANGE,
        RULE_ACTIONS_UNREADABLE,
        RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN,
        RULE_REVISION_CONFLICT,
        PREVIEW_NO_DECISION,
        FIELD_REQUIRED,
        MOVIE_HAS_NO_EPISODES,
        SUBJECT_KIND_INVALID,
        SUBJECT_ID_REQUIRED,
        SUBJECT_NOT_FOUND,
        RULE_HAS_NO_EFFECT,
        ARM_CONFIRMATION_STALE,
        RULE_CHANGED_WHILE_CONFIRMING,
        SEQUENCE_STEP_PARAMETERS_INVALID,
        DELETE_FILES_UNMONITOR_STEP_MISSING,
        DELETE_FILES_UNMONITOR_STEP_MISMATCH,
        RULE_SOURCE_INVALID,
        ACTION_HEAD_REQUIRED,
        QUALITY_PROFILE_NOT_FOUND,
        MOVE_LIBRARY_NOT_FOUND,
        MOVE_LIBRARY_FACET_MISMATCH,
        MOVE_ROOT_NOT_FOUND,
        TRANSCODE_PROFILE_NOT_FOUND,
        RULE_MAX_TITLES_PER_RUN_REQUIRED,
        RULE_MAX_TITLES_PER_RUN_INVALID,
        ACTION_RUN_RULE_REQUIRED,
        QUALITY_PROFILE_PARTIAL_DELETE_UNSUPPORTED,
        WHOLE_TITLE_FILE_DELETE_REFUSED,
    ];

    /// The deleting action heads that make a rule's per-run maximum required.
    pub const RULE_MAX_TITLES_PER_RUN_DESTRUCTIVE_ACTIONS_FACT: &str = "destructiveActions";
}

pub mod acquisition {
    /// An acquisition search is already running.
    pub const SEARCH_RUNNING: &str = "ACQUISITION_SEARCH_RUNNING";
    /// The indexer resolved a different item; refusing to submit.
    pub const INDEXER_RESOLVED_DIFFERENT_ITEM: &str = "ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM";
    /// The indexer resolved a different page; refusing to submit.
    pub const INDEXER_RESOLVED_DIFFERENT_PAGE: &str = "ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE";
    /// Canonical download submission requires a download id.
    pub const CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID: &str =
        "ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID";
    /// The selected library is unavailable or incompatible with this endpoint.
    pub const SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT: &str =
        "ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT";
    /// Matched title was not found.
    pub const MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND: &str =
        "ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND";
    /// Release URL or flag list exceeds the input limit.
    pub const RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT: &str =
        "ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT";
    /// Release name and source are required and must be bounded.
    pub const RELEASE_NAME_SOURCE_REQUIRED_INVALID: &str =
        "ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID";
    /// Release size must not be negative.
    pub const RELEASE_SIZE_OUT_OF_RANGE: &str = "ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE";
    /// A magnet requires the torrent protocol.
    pub const MAGNET_REQUIRES_TORRENT_PROTOCOL: &str =
        "ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL";
    /// Release download URL is invalid.
    pub const RELEASE_DOWNLOAD_URL_INVALID: &str = "ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID";
    /// Release URL must use HTTP, HTTPS, or a valid magnet.
    pub const RELEASE_URL_INVALID: &str = "ACQUISITION_RELEASE_URL_INVALID";
    /// Unsupported release flag.
    pub const RELEASE_FLAG_UNSUPPORTED: &str = "ACQUISITION_RELEASE_FLAG_UNSUPPORTED";
    /// Download submission was not found.
    pub const DOWNLOAD_SUBMISSION_NOT_FOUND: &str = "ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND";
    /// Wanted item was not found.
    pub const WANTED_ITEM_NOT_FOUND: &str = "ACQUISITION_WANTED_ITEM_NOT_FOUND";
    /// Title was not found.
    pub const TITLE_NOT_FOUND: &str = "ACQUISITION_TITLE_NOT_FOUND";
    /// Acquisition is paused for content covered by this release. Resume it before searching.
    pub const PAUSED_CONTENT_COVERED_RELEASE: &str = "ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE";
    /// Title has no name or external IDs.
    pub const TITLE_NO_NAME_EXTERNAL_IDS: &str = "ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS";
    /// Season and episode are required.
    pub const SEASON_EPISODE_REQUIRED: &str = "ACQUISITION_SEASON_EPISODE_REQUIRED";
    /// Season and episode must include numeric values.
    pub const SEASON_EPISODE_INVALID: &str = "ACQUISITION_SEASON_EPISODE_INVALID";
    /// Invalid season value.
    pub const SEASON_VALUE_INVALID: &str = "ACQUISITION_SEASON_VALUE_INVALID";
    /// Invalid episode value.
    pub const EPISODE_VALUE_INVALID: &str = "ACQUISITION_EPISODE_VALUE_INVALID";
    /// Season pack search subject has no searchable title or external IDs.
    pub const SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS: &str =
        "ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS";
    /// Series movie search subject has no searchable title.
    pub const SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE: &str =
        "ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE";
    /// Season must be a whole number.
    pub const SEASON_INVALID: &str = "ACQUISITION_SEASON_INVALID";
    /// Automatic search requires a title and cannot select a Wanted item.
    pub const AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM: &str =
        "ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM";
    /// Another search is running. Wait for it to finish or cancel it before starting this search.
    pub const ANOTHER_SEARCH_RUNNING: &str = "ACQUISITION_ANOTHER_SEARCH_RUNNING";
    /// Lifecycle Search dispatch requires a preallocated job run id.
    pub const LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID: &str =
        "ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID";
    /// Lifecycle Search dispatch requires an accepted receipt intent.
    pub const LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT: &str =
        "ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT";
    /// Recovery search job was not found.
    pub const RECOVERY_SEARCH_JOB_NOT_FOUND: &str = "ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND";
    /// Unsupported saved search version.
    pub const SEARCH_VERSION_UNSUPPORTED: &str = "ACQUISITION_SEARCH_VERSION_UNSUPPORTED";
    /// Invalid saved wanted kind.
    pub const WANTED_KIND_INVALID: &str = "ACQUISITION_WANTED_KIND_INVALID";
    /// Invalid saved search facet.
    pub const SEARCH_FACET_INVALID: &str = "ACQUISITION_SEARCH_FACET_INVALID";
    /// Search actor is unavailable.
    pub const SEARCH_ACTOR_UNAVAILABLE: &str = "ACQUISITION_SEARCH_ACTOR_UNAVAILABLE";
    /// Search actor no longer exists.
    pub const SEARCH_ACTOR_NO_LONGER_EXISTS: &str = "ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS";
    /// Search actor is disabled.
    pub const SEARCH_ACTOR_DISABLED: &str = "ACQUISITION_SEARCH_ACTOR_DISABLED";
    /// Automatic search requires a title.
    pub const AUTOMATIC_SEARCH_REQUIRES_TITLE: &str = "ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE";
    /// The selected title was not found.
    pub const TITLE_NO_LONGER_EXISTS_NOT_FOUND: &str =
        "ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND";
    /// This title is being moved. Search is available when the move finishes.
    pub const TITLE_BEING_MOVED_SEARCH_UNAVAILABLE: &str =
        "ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE";
    /// The selected season no longer matches this title. Refresh the title and try again.
    pub const SELECTED_SEASON_NO_LONGER_MATCHES_TITLE: &str =
        "ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE";
    /// The matching episodes are paused or already downloading. Resume paused acquisition or wait for the download to finish.
    pub const MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING: &str =
        "ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING";
    /// No acquisition scope for was not found.
    pub const SCOPE_NOT_FOUND: &str = "ACQUISITION_SCOPE_NOT_FOUND";
    /// Acquisition was paused while this search was waiting. Resume it before searching.
    pub const PAUSED_WHILE_SEARCH_WAITING: &str = "ACQUISITION_PAUSED_WHILE_SEARCH_WAITING";
    /// The download client is still finishing an earlier operation that holds this entry, such as its own delete.
    pub const DOWNLOAD_CLIENT_DELETE_IN_PROGRESS: &str =
        "ACQUISITION_DOWNLOAD_CLIENT_DELETE_IN_PROGRESS";
    /// A search named both a title and a wanted item, and the wanted item
    /// belongs to another title.
    pub const WANTED_ITEM_OTHER_TITLE: &str = "ACQUISITION_WANTED_ITEM_OTHER_TITLE";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        SEARCH_RUNNING,
        INDEXER_RESOLVED_DIFFERENT_ITEM,
        INDEXER_RESOLVED_DIFFERENT_PAGE,
        CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID,
        SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT,
        MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND,
        RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT,
        RELEASE_NAME_SOURCE_REQUIRED_INVALID,
        RELEASE_SIZE_OUT_OF_RANGE,
        MAGNET_REQUIRES_TORRENT_PROTOCOL,
        RELEASE_DOWNLOAD_URL_INVALID,
        RELEASE_URL_INVALID,
        RELEASE_FLAG_UNSUPPORTED,
        DOWNLOAD_SUBMISSION_NOT_FOUND,
        WANTED_ITEM_NOT_FOUND,
        TITLE_NOT_FOUND,
        PAUSED_CONTENT_COVERED_RELEASE,
        TITLE_NO_NAME_EXTERNAL_IDS,
        SEASON_EPISODE_REQUIRED,
        SEASON_EPISODE_INVALID,
        SEASON_VALUE_INVALID,
        EPISODE_VALUE_INVALID,
        SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS,
        SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE,
        SEASON_INVALID,
        AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM,
        ANOTHER_SEARCH_RUNNING,
        LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID,
        LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT,
        RECOVERY_SEARCH_JOB_NOT_FOUND,
        SEARCH_VERSION_UNSUPPORTED,
        WANTED_KIND_INVALID,
        SEARCH_FACET_INVALID,
        SEARCH_ACTOR_UNAVAILABLE,
        SEARCH_ACTOR_NO_LONGER_EXISTS,
        SEARCH_ACTOR_DISABLED,
        AUTOMATIC_SEARCH_REQUIRES_TITLE,
        TITLE_NO_LONGER_EXISTS_NOT_FOUND,
        TITLE_BEING_MOVED_SEARCH_UNAVAILABLE,
        SELECTED_SEASON_NO_LONGER_MATCHES_TITLE,
        MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING,
        SCOPE_NOT_FOUND,
        PAUSED_WHILE_SEARCH_WAITING,
        DOWNLOAD_CLIENT_DELETE_IN_PROGRESS,
        WANTED_ITEM_OTHER_TITLE,
    ];
}

/// Refusals of an operator's "queue now" on a saved standby candidate.
pub mod standby {
    /// The saved candidate no longer exists.
    pub const NOT_FOUND: &str = "STANDBY_NOT_FOUND";
    /// Another workflow owns or has retired this candidate.
    pub const NOT_AVAILABLE: &str = "STANDBY_NOT_AVAILABLE";
    /// Current coverage cannot safely identify what to queue.
    pub const NOT_QUEUEABLE: &str = "STANDBY_NOT_QUEUEABLE";
    /// The release is on this title's blocklist.
    pub const RELEASE_BLOCKLISTED: &str = "STANDBY_RELEASE_BLOCKLISTED";
    /// The same release is already active in a download client.
    pub const ALREADY_ACTIVE: &str = "STANDBY_ALREADY_ACTIVE";
    /// An operator search or another queue action holds this title; try again once it finishes.
    pub const TITLE_BUSY: &str = "STANDBY_TITLE_BUSY";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        NOT_FOUND,
        NOT_AVAILABLE,
        NOT_QUEUEABLE,
        RELEASE_BLOCKLISTED,
        ALREADY_ACTIVE,
        TITLE_BUSY,
    ];
}

pub mod location {
    /// The plan changed. Preview it again.
    pub const STALE_PLAN: &str = "LOCATION_STALE_PLAN";
    /// The merge has no valid identity mapping.
    pub const MERGE_UNAVAILABLE: &str = "LOCATION_MERGE_UNAVAILABLE";
    /// The destination did not pass verification.
    pub const VERIFICATION_MISMATCH: &str = "LOCATION_VERIFICATION_MISMATCH";
    /// Library was not found.
    pub const LIBRARY_NOT_FOUND: &str = "LOCATION_LIBRARY_NOT_FOUND";
    /// Root  in library was not found.
    pub const ROOT_NOT_FOUND: &str = "LOCATION_ROOT_NOT_FOUND";
    /// Choose a new path for this root.
    pub const ROOT_NEW_PATH_REQUIRED: &str = "LOCATION_ROOT_NEW_PATH_REQUIRED";
    /// Library root was not found.
    pub const LIBRARY_ROOT_NOT_FOUND: &str = "LOCATION_LIBRARY_ROOT_NOT_FOUND";
    /// Location operation was not found.
    pub const OPERATION_NOT_FOUND: &str = "LOCATION_OPERATION_NOT_FOUND";
    /// Verification of the transferred file failed.
    pub const VERIFICATION_FAILED: &str = "LOCATION_VERIFICATION_FAILED";
    /// The transferred file needs to be verified again before its catalog entry can be updated.
    pub const TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED: &str =
        "LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED";
    /// The transferred file has not finished verification. Its catalog entry was left unchanged.
    pub const TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION: &str =
        "LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION";
    /// The destination staging path is occupied by a file this move did not write. Both files were preserved; move or remove that file and try again.
    pub const DESTINATION_OCCUPIED: &str = "LOCATION_DESTINATION_OCCUPIED";
    /// Path was not found.
    pub const PATH_NOT_FOUND: &str = "LOCATION_PATH_NOT_FOUND";
    /// This selection has nothing to move.
    pub const SELECTION_NOTHING_MOVE: &str = "LOCATION_SELECTION_NOTHING_MOVE";
    /// This location operation is still running; cancel it or wait for it to stop first.
    pub const OPERATION_STILL_RUNNING: &str = "LOCATION_OPERATION_STILL_RUNNING";
    /// Location operation source libraries are unavailable.
    pub const OPERATION_SOURCE_LIBRARIES_UNAVAILABLE: &str =
        "LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE";
    /// Select at least one title to move.
    pub const TITLE_SELECTION_REQUIRED: &str = "LOCATION_TITLE_SELECTION_REQUIRED";
    /// Choose a destination library or root.
    pub const DESTINATION_REQUIRED: &str = "LOCATION_DESTINATION_REQUIRED";
    /// A root move spans one library; choose a destination library for a selection that spans several.
    pub const ROOT_MOVE_SPANS_ONE_LIBRARY: &str = "LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY";
    /// The catalog cannot map a file outside the title's recorded folder. Correct its folder mapping first.
    pub const CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER: &str =
        "LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER";
    /// The catalog path for this title is ambiguous. Correct its folder mapping before moving it.
    pub const CATALOG_PATH_AMBIGUOUS: &str = "LOCATION_CATALOG_PATH_AMBIGUOUS";
    /// More than one catalog record would point at the same path. Resolve that catalog conflict before confirming the manual move.
    pub const MORE_ONE_CATALOG_RECORD_WOULD_POINT: &str =
        "LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT";
    /// Destination title was not found.
    pub const DESTINATION_TITLE_NOT_FOUND: &str = "LOCATION_DESTINATION_TITLE_NOT_FOUND";
    /// Folder path is required.
    pub const FOLDER_PATH_REQUIRED: &str = "LOCATION_FOLDER_PATH_REQUIRED";
    /// The folder must not contain . or .. components.
    pub const PATH_COMPONENT_INVALID: &str = "LOCATION_PATH_COMPONENT_INVALID";
    /// The folder is not inside a root of this library.
    pub const FOLDER_NOT_INSIDE_ROOT_LIBRARY: &str = "LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY";
    /// The folder is a library root, not a title folder.
    pub const FOLDER_NOT_TITLE_BOUNDARY: &str = "LOCATION_FOLDER_NOT_TITLE_BOUNDARY";
    /// Selected folder resolves outside its library root.
    pub const PATH_OUTSIDE_LIBRARY_ROOT: &str = "LOCATION_PATH_OUTSIDE_LIBRARY_ROOT";
    /// Selected folder overlaps another title's folder; no ownership was changed.
    pub const SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER: &str =
        "LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER";
    /// The folder is not owned by another title, so this resolution does not apply.
    pub const FOLDER_NOT_OWNED_ANOTHER_TITLE: &str = "LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE";
    /// The folder is already owned by another title; choose swap or take over.
    pub const FOLDER_ALREADY_OWNED_TITLE: &str = "LOCATION_FOLDER_ALREADY_OWNED_TITLE";
    /// This title owns no folder to swap; take over the folder instead.
    pub const TITLE_OWNS_NO_FOLDER_SWAP: &str = "LOCATION_TITLE_OWNS_NO_FOLDER_SWAP";
    /// The title's recorded folder is a library root, not a folder to swap; take over the folder instead.
    pub const RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP: &str =
        "LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP";
    /// Merging these titles is blocked.
    pub const MERGE_TITLE_INTO_BLOCKED: &str = "LOCATION_MERGE_TITLE_INTO_BLOCKED";
    /// Source and destination are the same path.
    pub const SOURCE_DESTINATION_SAME_PATH: &str = "LOCATION_SOURCE_DESTINATION_SAME_PATH";
    /// Source changed during file placement.
    pub const SOURCE_CHANGED_DURING_FILE_PLACEMENT: &str =
        "LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT";
    /// A hard link made at the destination could not be proven to be the source and could not be removed. It is left at the path named by [`LEFT_BEHIND_PATH_FACT`]; the source was kept.
    pub const UNPROVEN_LINK_NOT_REMOVED: &str = "LOCATION_UNPROVEN_LINK_NOT_REMOVED";
    /// A cleanup set the move's source aside to tell it from its copy, and it could not be put back at its own name. It is kept at the path named by [`LEFT_BEHIND_PATH_FACT`]; nothing was removed.
    pub const SET_ASIDE_SOURCE_NOT_PUT_BACK: &str = "LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK";
    /// The destination has no room for the file. The source was kept.
    pub const DESTINATION_NO_SPACE: &str = "LOCATION_DESTINATION_NO_SPACE";
    /// Scryer is not allowed to write the file there. The source was kept.
    pub const DESTINATION_PERMISSION_DENIED: &str = "LOCATION_DESTINATION_PERMISSION_DENIED";
    /// The confirmed plan has no instructions for this title.
    pub const CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE: &str =
        "LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE";
    /// A file changed before source cleanup. The source was preserved; retry to compare it again.
    pub const FILE_CHANGED_BEFORE_SOURCE_CLEANUP: &str =
        "LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP";
    /// The destination copy no longer holds the content this move proved identical to the source. The source was preserved; retry to compare the files again.
    pub const DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE: &str =
        "LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE";
    /// Source or destination changed before cleanup.
    pub const SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP: &str =
        "LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP";
    /// Source changed before cleanup; preserved it.
    pub const SOURCE_CHANGED_BEFORE_CLEANUP: &str = "LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP";
    /// The related media file could not be transferred. Its companion files were preserved.
    pub const RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED: &str =
        "LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED";
    /// The related media transfer was interrupted. The source was preserved.
    pub const RELATED_MEDIA_TRANSFER_INTERRUPTED: &str =
        "LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED";
    /// The destination changed during comparison. The source was preserved; try again when the files are no longer changing.
    pub const DESTINATION_CHANGED_DURING_COMPARISON: &str =
        "LOCATION_DESTINATION_CHANGED_DURING_COMPARISON";
    /// The source changed during transfer. It was preserved; try again when the file is no longer changing.
    pub const SOURCE_CHANGED_DURING_TRANSFER: &str = "LOCATION_SOURCE_CHANGED_DURING_TRANSFER";
    /// Could not compare the files. Check that they are readable and try again; the source was preserved.
    pub const COULD_NOT_COMPARE: &str = "LOCATION_COULD_NOT_COMPARE";
    /// An existing path is not a regular file. Resolve the conflicting path and try again; the source was preserved.
    pub const EXISTING_PATH_NOT_REGULAR_FILE: &str = "LOCATION_EXISTING_PATH_NOT_REGULAR_FILE";
    /// A file changed while it was being compared. The source was preserved; try again when the files are no longer changing.
    pub const FILE_CHANGED_WHILE_BEING_COMPARED: &str =
        "LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED";
    /// Full-hash backfill is already running.
    pub const FULL_HASH_BACKFILL_ALREADY_RUNNING: &str =
        "LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING";
    /// Full-hash backfill cancelled.
    pub const FULL_HASH_BACKFILL_CANCELLED: &str = "LOCATION_FULL_HASH_BACKFILL_CANCELLED";
    /// File changed while hashing.
    pub const FILE_CHANGED_WHILE_HASHING: &str = "LOCATION_FILE_CHANGED_WHILE_HASHING";
    /// The file on disk is not the size the catalog recorded, so the full-hash
    /// backfill refused it without reading it.
    pub const BACKFILL_SIZE_MISMATCH: &str = "LOCATION_BACKFILL_SIZE_MISMATCH";
    /// A location operation currently owns these items.
    pub const OWNERSHIP_BUSY: &str = "LOCATION_OWNERSHIP_BUSY";
    /// Library roots changed; recovery needs a new plan.
    pub const RECOVERY_ROOTS_CHANGED: &str = "LOCATION_RECOVERY_ROOTS_CHANGED";
    /// Title was not found.
    pub const RECOVERY_TITLE_NOT_FOUND: &str = "LOCATION_RECOVERY_TITLE_NOT_FOUND";
    /// Title ownership changed; originals are preserved.
    pub const RECOVERY_OWNERSHIP_CHANGED: &str = "LOCATION_RECOVERY_OWNERSHIP_CHANGED";
    /// Tracked media changed; originals are preserved.
    pub const RECOVERY_TRACKED_MEDIA_CHANGED: &str = "LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED";
    /// No proven destination.
    pub const RECOVERY_DESTINATION_UNPROVEN: &str = "LOCATION_RECOVERY_DESTINATION_UNPROVEN";
    /// No proven destination root.
    pub const RECOVERY_DESTINATION_ROOT_UNPROVEN: &str =
        "LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN";
    /// Recovery destination is not a valid title folder.
    pub const RECOVERY_DESTINATION_BOUNDARY_INVALID: &str =
        "LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID";
    /// Another title owns an overlapping destination folder.
    pub const RECOVERY_DESTINATION_OWNERSHIP_CONFLICT: &str =
        "LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT";
    /// Another title tracks a source or destination file.
    pub const RECOVERY_FILE_OWNERSHIP_CONFLICT: &str = "LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT";
    /// A destination is already associated with another media record.
    pub const RECOVERY_DESTINATION_RECORD_CONFLICT: &str =
        "LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT";
    /// Recovery file destinations collide or escape the title folder.
    pub const RECOVERY_DESTINATION_PATH_INVALID: &str =
        "LOCATION_RECOVERY_DESTINATION_PATH_INVALID";
    /// Recovery requires an absolute native filesystem path.
    pub const RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED: &str =
        "LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED";
    /// Recovery does not follow dot-segment paths.
    pub const RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN: &str =
        "LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN";
    /// Recovery does not follow reparse points.
    pub const RECOVERY_REPARSE_POINT_FORBIDDEN: &str = "LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN";
    /// Recovery does not follow symbolic links.
    pub const RECOVERY_SYMLINK_FORBIDDEN: &str = "LOCATION_RECOVERY_SYMLINK_FORBIDDEN";
    /// Recovery path is unavailable.
    pub const RECOVERY_PATH_UNAVAILABLE: &str = "LOCATION_RECOVERY_PATH_UNAVAILABLE";
    /// Recovery requires a regular file.
    pub const RECOVERY_REGULAR_FILE_REQUIRED: &str = "LOCATION_RECOVERY_REGULAR_FILE_REQUIRED";
    /// Filesystem identity is unavailable.
    pub const RECOVERY_FILE_IDENTITY_UNAVAILABLE: &str =
        "LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE";
    /// Filesystem identity is unsupported.
    pub const RECOVERY_FILE_IDENTITY_UNSUPPORTED: &str =
        "LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED";
    /// Identity sidecar is unsupported or too large.
    pub const RECOVERY_IDENTITY_SIDECAR_INVALID: &str =
        "LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID";
    /// Folder identity evidence conflicts.
    pub const RECOVERY_IDENTITY_EVIDENCE_CONFLICT: &str =
        "LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT";
    /// Tracked folder identity contradicts the title.
    pub const RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH: &str =
        "LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH";
    /// Content discovery limit reached.
    pub const RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED: &str =
        "LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED";
    /// Destination changed during content discovery.
    pub const RECOVERY_DESTINATION_CHANGED: &str = "LOCATION_RECOVERY_DESTINATION_CHANGED";
    /// Multiple destination files match the missing source hash.
    pub const RECOVERY_DESTINATION_HASH_AMBIGUOUS: &str =
        "LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS";
    /// No destination matches the missing source's full-content hash was not found.
    pub const RECOVERY_DESTINATION_HASH_NOT_FOUND: &str =
        "LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND";
    /// Title ownership is not a root corruption case.
    pub const RECOVERY_ROOT_CORRUPTION_REQUIRED: &str =
        "LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED";
    /// Title library has no configured roots.
    pub const RECOVERY_ROOTS_REQUIRED: &str = "LOCATION_RECOVERY_ROOTS_REQUIRED";
    /// Folder discovery limit reached; no automatic repair.
    pub const RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED: &str =
        "LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED";
    /// Multiple folders identify this title.
    pub const RECOVERY_FOLDER_IDENTITY_AMBIGUOUS: &str =
        "LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS";
    /// No media or exact-ID folder establishes ownership.
    pub const RECOVERY_FOLDER_OWNERSHIP_UNPROVEN: &str =
        "LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN";
    /// Selected root was not found.
    pub const RECOVERY_SELECTED_ROOT_NOT_FOUND: &str = "LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND";
    /// Selected root is not below the corrupt ancestor.
    pub const RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR: &str =
        "LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR";
    /// Media has no parent folder.
    pub const RECOVERY_MEDIA_PARENT_REQUIRED: &str = "LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED";
    /// Media is not loose at the corrupt ancestor.
    pub const RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR: &str =
        "LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR";
    /// Recovery destination overlaps configured recycle storage.
    pub const RECOVERY_RECYCLE_STORAGE_OVERLAP: &str = "LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP";
    /// Destination is outside the title library.
    pub const RECOVERY_DESTINATION_OUTSIDE_LIBRARY: &str =
        "LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY";
    /// Source parent is unavailable.
    pub const RECOVERY_SOURCE_PARENT_UNAVAILABLE: &str =
        "LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE";
    /// Tracked source is neither in the proven folder nor loose at the corrupt ancestor.
    pub const RECOVERY_SOURCE_LOCATION_UNPROVEN: &str =
        "LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN";
    /// Source filename is unavailable.
    pub const RECOVERY_SOURCE_FILENAME_REQUIRED: &str =
        "LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED";
    /// Source changed while verifying.
    pub const RECOVERY_SOURCE_CHANGED: &str = "LOCATION_RECOVERY_SOURCE_CHANGED";
    /// Missing source has no attested full hash.
    pub const RECOVERY_SOURCE_FULL_HASH_REQUIRED: &str =
        "LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED";
    /// Missing full hash.
    pub const RECOVERY_FULL_HASH_REQUIRED: &str = "LOCATION_RECOVERY_FULL_HASH_REQUIRED";
    /// A missing source in a library with the full-hash job off has no file
    /// of its name and catalog length in the destination.
    pub const RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND: &str =
        "LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND";
    /// A missing source in a library with the full-hash job off has more than
    /// one file of its name and catalog length in the destination.
    pub const RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS: &str =
        "LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS";
    /// Recovery destination missing was not found.
    pub const RECOVERY_DESTINATION_NOT_FOUND: &str = "LOCATION_RECOVERY_DESTINATION_NOT_FOUND";
    /// Generated destination is not a directory.
    pub const RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY: &str =
        "LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY";
    /// Generated destination already exists without ownership evidence.
    pub const RECOVERY_GENERATED_DESTINATION_UNCLAIMED: &str =
        "LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED";
    /// Generated destination is not this recovery's recorded folder.
    pub const RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH: &str =
        "LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH";
    /// Generated destination inventory limit exceeded.
    pub const RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED: &str =
        "LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED";
    /// Generated destination contains unrelated content; ownership remains unresolved.
    pub const RECOVERY_DESTINATION_UNRELATED_CONTENT: &str =
        "LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT";
    /// Recovery is already running.
    pub const RECOVERY_ALREADY_RUNNING: &str = "LOCATION_RECOVERY_ALREADY_RUNNING";
    /// Recovery plan was not found.
    pub const RECOVERY_PLAN_NOT_FOUND: &str = "LOCATION_RECOVERY_PLAN_NOT_FOUND";
    /// Unsupported recovery plan.
    pub const RECOVERY_PLAN_UNSUPPORTED: &str = "LOCATION_RECOVERY_PLAN_UNSUPPORTED";
    /// Recovery root missing was not found.
    pub const RECOVERY_ROOT_NOT_FOUND: &str = "LOCATION_RECOVERY_ROOT_NOT_FOUND";
    /// Exact folder identity changed; ownership remains unresolved.
    pub const RECOVERY_FOLDER_IDENTITY_CHANGED: &str = "LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED";
    /// Recovery already committed; a missing receipt cannot authorize another copy.
    pub const RECOVERY_COMMIT_RECEIPT_REQUIRED: &str = "LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED";
    /// Recovery file is not in the persisted plan.
    pub const RECOVERY_FILE_NOT_IN_PLAN: &str = "LOCATION_RECOVERY_FILE_NOT_IN_PLAN";
    /// Both source and destination are missing was not found.
    pub const RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND: &str =
        "LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND";
    /// Destination has no parent.
    pub const RECOVERY_DESTINATION_PARENT_REQUIRED: &str =
        "LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED";
    /// Destination could not be claimed; original and staged files preserved.
    pub const RECOVERY_DESTINATION_CLAIM_FAILED: &str =
        "LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED";
    /// Recovery destination parent is not a directory.
    pub const RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY: &str =
        "LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY";
    /// Recovery destination has no existing ancestor was not found.
    pub const RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND: &str =
        "LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND";
    /// Recovery requires an independent destination copy, not a hardlink.
    pub const RECOVERY_INDEPENDENT_COPY_REQUIRED: &str =
        "LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED";
    /// Missing source has no full-content proof.
    pub const RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED: &str =
        "LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED";
    /// Destination content does not match; both files preserved.
    pub const RECOVERY_DESTINATION_CONTENT_MISMATCH: &str =
        "LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH";
    /// Title changed during recovery; original mappings preserved.
    pub const RECOVERY_TITLE_CHANGED: &str = "LOCATION_RECOVERY_TITLE_CHANGED";
    /// The merge would move files kept for a quality profile the destination title's library does not add.
    pub const MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION: &str =
        "LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION";
    /// What the destination of a title move holds that keeps the move from
    /// being planned.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum HeldDestinationReason {
        /// A title of the destination library, or of the destination root of a
        /// move inside one library, has a stored media type this version
        /// cannot read, so it cannot be compared with the titles moved.
        UnreadableTitles,
    }

    impl HeldDestinationReason {
        pub const ALL: &[Self] = &[Self::UnreadableTitles];

        pub const fn as_str(self) -> &'static str {
            match self {
                Self::UnreadableTitles => "LOCATION_DESTINATION_HOLDS_UNREADABLE_TITLES",
            }
        }

        /// The reason a wire string names, or `None` for one this version does
        /// not know.
        pub fn parse(value: &str) -> Option<Self> {
            Self::ALL
                .iter()
                .copied()
                .find(|reason| reason.as_str() == value)
        }
    }

    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        HeldDestinationReason::UnreadableTitles.as_str(),
        MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION,
        STALE_PLAN,
        MERGE_UNAVAILABLE,
        VERIFICATION_MISMATCH,
        LIBRARY_NOT_FOUND,
        ROOT_NOT_FOUND,
        ROOT_NEW_PATH_REQUIRED,
        LIBRARY_ROOT_NOT_FOUND,
        OPERATION_NOT_FOUND,
        VERIFICATION_FAILED,
        TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED,
        TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION,
        DESTINATION_OCCUPIED,
        PATH_NOT_FOUND,
        SELECTION_NOTHING_MOVE,
        OPERATION_STILL_RUNNING,
        OPERATION_SOURCE_LIBRARIES_UNAVAILABLE,
        TITLE_SELECTION_REQUIRED,
        DESTINATION_REQUIRED,
        ROOT_MOVE_SPANS_ONE_LIBRARY,
        CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER,
        CATALOG_PATH_AMBIGUOUS,
        MORE_ONE_CATALOG_RECORD_WOULD_POINT,
        DESTINATION_TITLE_NOT_FOUND,
        FOLDER_PATH_REQUIRED,
        PATH_COMPONENT_INVALID,
        FOLDER_NOT_INSIDE_ROOT_LIBRARY,
        FOLDER_NOT_TITLE_BOUNDARY,
        PATH_OUTSIDE_LIBRARY_ROOT,
        SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER,
        FOLDER_NOT_OWNED_ANOTHER_TITLE,
        FOLDER_ALREADY_OWNED_TITLE,
        TITLE_OWNS_NO_FOLDER_SWAP,
        RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP,
        MERGE_TITLE_INTO_BLOCKED,
        SOURCE_DESTINATION_SAME_PATH,
        SOURCE_CHANGED_DURING_FILE_PLACEMENT,
        UNPROVEN_LINK_NOT_REMOVED,
        SET_ASIDE_SOURCE_NOT_PUT_BACK,
        DESTINATION_NO_SPACE,
        DESTINATION_PERMISSION_DENIED,
        CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE,
        FILE_CHANGED_BEFORE_SOURCE_CLEANUP,
        DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE,
        SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP,
        SOURCE_CHANGED_BEFORE_CLEANUP,
        RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED,
        RELATED_MEDIA_TRANSFER_INTERRUPTED,
        DESTINATION_CHANGED_DURING_COMPARISON,
        SOURCE_CHANGED_DURING_TRANSFER,
        COULD_NOT_COMPARE,
        EXISTING_PATH_NOT_REGULAR_FILE,
        FILE_CHANGED_WHILE_BEING_COMPARED,
        FULL_HASH_BACKFILL_ALREADY_RUNNING,
        FULL_HASH_BACKFILL_CANCELLED,
        FILE_CHANGED_WHILE_HASHING,
        BACKFILL_SIZE_MISMATCH,
        OWNERSHIP_BUSY,
        RECOVERY_ROOTS_CHANGED,
        RECOVERY_TITLE_NOT_FOUND,
        RECOVERY_OWNERSHIP_CHANGED,
        RECOVERY_TRACKED_MEDIA_CHANGED,
        RECOVERY_DESTINATION_UNPROVEN,
        RECOVERY_DESTINATION_ROOT_UNPROVEN,
        RECOVERY_DESTINATION_BOUNDARY_INVALID,
        RECOVERY_DESTINATION_OWNERSHIP_CONFLICT,
        RECOVERY_FILE_OWNERSHIP_CONFLICT,
        RECOVERY_DESTINATION_RECORD_CONFLICT,
        RECOVERY_DESTINATION_PATH_INVALID,
        RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED,
        RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN,
        RECOVERY_REPARSE_POINT_FORBIDDEN,
        RECOVERY_SYMLINK_FORBIDDEN,
        RECOVERY_PATH_UNAVAILABLE,
        RECOVERY_REGULAR_FILE_REQUIRED,
        RECOVERY_FILE_IDENTITY_UNAVAILABLE,
        RECOVERY_FILE_IDENTITY_UNSUPPORTED,
        RECOVERY_IDENTITY_SIDECAR_INVALID,
        RECOVERY_IDENTITY_EVIDENCE_CONFLICT,
        RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH,
        RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED,
        RECOVERY_DESTINATION_CHANGED,
        RECOVERY_DESTINATION_HASH_AMBIGUOUS,
        RECOVERY_DESTINATION_HASH_NOT_FOUND,
        RECOVERY_ROOT_CORRUPTION_REQUIRED,
        RECOVERY_ROOTS_REQUIRED,
        RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED,
        RECOVERY_FOLDER_IDENTITY_AMBIGUOUS,
        RECOVERY_FOLDER_OWNERSHIP_UNPROVEN,
        RECOVERY_SELECTED_ROOT_NOT_FOUND,
        RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR,
        RECOVERY_MEDIA_PARENT_REQUIRED,
        RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR,
        RECOVERY_RECYCLE_STORAGE_OVERLAP,
        RECOVERY_DESTINATION_OUTSIDE_LIBRARY,
        RECOVERY_SOURCE_PARENT_UNAVAILABLE,
        RECOVERY_SOURCE_LOCATION_UNPROVEN,
        RECOVERY_SOURCE_FILENAME_REQUIRED,
        RECOVERY_SOURCE_CHANGED,
        RECOVERY_SOURCE_FULL_HASH_REQUIRED,
        RECOVERY_FULL_HASH_REQUIRED,
        RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND,
        RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS,
        RECOVERY_DESTINATION_NOT_FOUND,
        RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY,
        RECOVERY_GENERATED_DESTINATION_UNCLAIMED,
        RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH,
        RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED,
        RECOVERY_DESTINATION_UNRELATED_CONTENT,
        RECOVERY_ALREADY_RUNNING,
        RECOVERY_PLAN_NOT_FOUND,
        RECOVERY_PLAN_UNSUPPORTED,
        RECOVERY_ROOT_NOT_FOUND,
        RECOVERY_FOLDER_IDENTITY_CHANGED,
        RECOVERY_COMMIT_RECEIPT_REQUIRED,
        RECOVERY_FILE_NOT_IN_PLAN,
        RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND,
        RECOVERY_DESTINATION_PARENT_REQUIRED,
        RECOVERY_DESTINATION_CLAIM_FAILED,
        RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY,
        RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND,
        RECOVERY_INDEPENDENT_COPY_REQUIRED,
        RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED,
        RECOVERY_DESTINATION_CONTENT_MISMATCH,
        RECOVERY_TITLE_CHANGED,
    ];

    /// The path a file was left at: an unproven link that could not be
    /// removed, or a source a cleanup set aside and could not put back.
    pub const LEFT_BEHIND_PATH_FACT: &str = "leftBehindPath";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[LEFT_BEHIND_PATH_FACT];

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod plugins {
    /// This plugin is already installed.
    pub const ALREADY_INSTALLED: &str = crate::PluginReason::AlreadyInstalled.code();
    /// Plugin  not installed was not found.
    pub const RESOURCE_NOT_FOUND: &str = crate::PluginReason::ResourceNotFound.code();
    /// Unknown plugin setting.
    pub const SETTING_UNKNOWN: &str = crate::PluginReason::SettingUnknown.code();
    /// Installed plugin settings descriptor is unavailable.
    pub const INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE: &str =
        crate::PluginReason::InstalledPluginSettingsDescriptorUnavailable.code();
    /// Required plugin setting is missing.
    pub const REQUIRED_PLUGIN_SETTING_REQUIRED: &str =
        crate::PluginReason::RequiredPluginSettingRequired.code();
    /// Invalid plugin setting value.
    pub const SETTING_VALUE_INVALID: &str = crate::PluginReason::SettingValueInvalid.code();
    /// Component replacement changed plugin identity.
    pub const COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY: &str =
        crate::PluginReason::ComponentReplacementChangedPluginIdentity.code();
    /// Component descriptor differs from its persisted metadata.
    pub const COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA: &str =
        crate::PluginReason::ComponentDescriptorDiffersPersistedMetadata.code();
    /// This plugin is blocked on this version of Scryer, so it cannot be tested.
    pub const BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED: &str =
        crate::PluginReason::BlockedVersionScryerSoCannotTested.code();
    /// A manual plugin repository must publish exactly one plugin entry.
    pub const MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY: &str =
        crate::PluginReason::ManualPluginRepoMustPublishExactlyOnePluginEntry.code();
    /// The manual plugin repository published a plugin from a different source repository.
    pub const MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO: &str =
        crate::PluginReason::ManualPluginRepoPublishedPluginSourceRepo.code();
    /// Manual plugin upload must be a .wasm or .wasm.zst file.
    pub const MANUAL_PLUGIN_UPLOAD_INVALID: &str =
        crate::PluginReason::ManualPluginUploadInvalid.code();
    /// The manual plugin repository has no SDK-compatible release.
    pub const MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE: &str =
        crate::PluginReason::ManualPluginRepoNoSdkCompatibleRelease.code();
    /// Manual plugin catalog is not UTF-8.
    pub const MANUAL_PLUGIN_CATALOG_NOT_UTF_8: &str =
        crate::PluginReason::ManualPluginCatalogNotUtf8.code();
    /// Manual plugin upload requires explicit risk acknowledgement.
    pub const MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT: &str =
        crate::PluginReason::ManualPluginUploadRequiresExplicitRiskAcknowledgement.code();
    /// Manual plugin upload file name is required.
    pub const MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED: &str =
        crate::PluginReason::ManualPluginUploadFileNameRequired.code();
    /// Manual plugin upload payload is not valid base64.
    pub const MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID: &str =
        crate::PluginReason::ManualPluginUploadPayloadInvalid.code();
    /// This provider type is reserved for first-party code.
    pub const PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE: &str =
        crate::PluginReason::ProviderTypeReservedFirstPartyCode.code();
    /// This is a bundled plugin; uninstall any downloaded override before uploading a local build.
    pub const BUNDLED_PLUGIN: &str = crate::PluginReason::BundledPlugin.code();
    /// Rule pack catalog changed during download.
    pub const RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD: &str =
        crate::PluginReason::RulePackCatalogChangedDuringDownload.code();
    /// This plugin type is not supported for built-in preparation.
    pub const TYPE_BUILT_PREPARATION_UNSUPPORTED: &str =
        crate::PluginReason::TypeBuiltPreparationUnsupported.code();
    /// This plugin type is not supported for built-in restore.
    pub const TYPE_BUILT_RESTORE_UNSUPPORTED: &str =
        crate::PluginReason::TypeBuiltRestoreUnsupported.code();
    /// The plugin artifact does not include a blake3 digest.
    pub const DOES_NOT_INCLUDE_BLAKE3_DIGEST: &str =
        crate::PluginReason::DoesNotIncludeBlake3Digest.code();
    /// The plugin is missing its stored WASM digest algorithm.
    pub const MISSING_PERSISTED_WASM_DIGEST_ALGORITHM: &str =
        crate::PluginReason::MissingPersistedWasmDigestAlgorithm.code();
    /// The plugin is missing its stored WASM digest value.
    pub const MISSING_PERSISTED_WASM_DIGEST_VALUE: &str =
        crate::PluginReason::MissingPersistedWasmDigestValue.code();
    /// The plugin is missing its stored descriptor.
    pub const MISSING_PERSISTED_DESCRIPTOR_JSON: &str =
        crate::PluginReason::MissingPersistedDescriptorJson.code();
    /// The plugin's stored descriptor is invalid.
    pub const INVALID_PERSISTED_DESCRIPTOR_JSON: &str =
        crate::PluginReason::InvalidPersistedDescriptorJson.code();
    /// The plugin requests the host-process capability, which is reserved for official plugins.
    pub const REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS: &str =
        crate::PluginReason::RequestsHostProcessCapabilityWhichReservedOfficialPlugins.code();
    /// The downloaded plugin's descriptor id does not match the registry id.
    pub const DESCRIPTOR_ID_MISMATCH: &str = crate::PluginReason::DescriptorIdMismatch.code();
    /// The downloaded plugin's plugin type does not match what the registry expects.
    pub const DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS: &str =
        crate::PluginReason::DownloadedPluginPluginTypeButRegistryExpects.code();
    /// The downloaded plugin's provider type does not match what the registry expects.
    pub const DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS: &str =
        crate::PluginReason::DownloadedPluginProviderTypeButRegistryExpects.code();
    /// The downloaded plugin's version does not match the selected release.
    pub const DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE: &str =
        crate::PluginReason::DownloadedPluginVersionButSelectedRelease.code();
    /// The downloaded plugin's SDK version does not match the selected release.
    pub const DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE: &str =
        crate::PluginReason::DownloadedPluginSdkVersionButSelectedRelease.code();
    /// The plugin no longer has a release compatible with this Scryer version.
    pub const NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION: &str =
        crate::PluginReason::NoLongerHostCompatibleReleaseScryerVersion.code();
    /// The plugin is missing its stored WASM payload.
    pub const MISSING_PERSISTED_WASM_PAYLOAD: &str =
        crate::PluginReason::MissingPersistedWasmPayload.code();
    /// This plugin type is not supported for runtime removal.
    pub const TYPE_RUNTIME_REMOVAL_UNSUPPORTED: &str =
        crate::PluginReason::TypeRuntimeRemovalUnsupported.code();
    /// Plugin  is not available from the plugin catalog was not found.
    pub const NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND: &str =
        crate::PluginReason::NotAvailablePluginCatalogNotFound.code();
    /// The plugin's WASM artifact is larger than the 128 MiB limit.
    pub const WASM_ARTIFACT_TOO_LARGE: &str = crate::PluginReason::WasmArtifactTooLarge.code();
    /// The plugin's selected artifact has an unsupported encoding.
    pub const SELECTED_ARTIFACT_UNSUPPORTED_ENCODING: &str =
        crate::PluginReason::SelectedArtifactUnsupportedEncoding.code();
    /// The plugin's selected artifact is too large to validate.
    pub const SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES: &str =
        crate::PluginReason::SelectedArtifactTooLargeValidateBytes.code();
    /// The plugin's selected artifact is not the size the catalog lists.
    pub const SELECTED_ARTIFACT_BYTES_MISMATCH: &str =
        crate::PluginReason::SelectedArtifactBytesMismatch.code();
    /// The catalog version is invalid.
    pub const CATALOG_VERSION_INVALID: &str = crate::PluginReason::CatalogVersionInvalid.code();
    /// The installed version is invalid.
    pub const INSTALLED_VERSION_INVALID: &str = crate::PluginReason::InstalledVersionInvalid.code();
    /// The plugin is already at the selected release's version.
    pub const ALREADY_VERSION_SELECTED_RELEASE: &str =
        crate::PluginReason::AlreadyVersionSelectedRelease.code();
    /// Official nzbgeek plugin is not available for builtin migration.
    pub const OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND: &str =
        crate::PluginReason::OfficialNzbgeekPluginNotAvailableBuiltinMigrationNotFound.code();
    /// The manual plugin is missing its source repository.
    pub const MANUAL_PLUGIN_MISSING_SOURCE_REPO: &str =
        crate::PluginReason::ManualPluginMissingSourceRepo.code();
    /// This plugin type is not supported for runtime install or update.
    pub const TYPE_RUNTIME_UPSERT_UNSUPPORTED: &str =
        crate::PluginReason::TypeRuntimeUpsertUnsupported.code();
    /// Plugin is no longer installed was not found.
    pub const NO_LONGER_INSTALLED_NOT_FOUND: &str =
        crate::PluginReason::NoLongerInstalledNotFound.code();
    /// Plugin changed while its runtime was being prepared.
    pub const CHANGED_WHILE_RUNTIME_BEING_PREPARED: &str =
        crate::PluginReason::ChangedWhileRuntimeBeingPrepared.code();
    /// Cannot uninstall built-in plugins; disable them instead.
    pub const CANNOT_UNINSTALL_BUILT_PLUGINS: &str =
        crate::PluginReason::CannotUninstallBuiltPlugins.code();
    /// Cannot revert this built-in plugin because no bundled definition is available.
    pub const CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE: &str =
        crate::PluginReason::CannotRevertBuiltPluginNoBundledDefinitionUnavailable.code();
    /// Proxy configuration was not found.
    pub const PROXY_CONFIGURATION_NOT_FOUND: &str =
        crate::PluginReason::ProxyConfigurationNotFound.code();
    /// Proxy is disabled for this download client.
    pub const PROXY_DISABLED_DOWNLOAD_CLIENT: &str =
        crate::PluginReason::ProxyDisabledDownloadClient.code();
    /// Test connection is not supported for this client type.
    pub const TEST_CONNECTION_UNSUPPORTED: &str =
        crate::PluginReason::TestConnectionUnsupported.code();
    /// Invalid client config_json.
    pub const CLIENT_CONFIG_JSON_INVALID: &str =
        crate::PluginReason::ClientConfigJsonInvalid.code();
    /// Invalid GitHub repository URL.
    pub const GITHUB_REPOSITORY_URL_INVALID: &str =
        crate::PluginReason::GithubRepositoryUrlInvalid.code();
    /// Manual plugin repositories must be hosted on github.com.
    pub const MANUAL_PLUGIN_REPOSITORIES_INVALID: &str =
        crate::PluginReason::ManualPluginRepositoriesInvalid.code();
    /// GitHub owner is missing.
    pub const GITHUB_OWNER_REQUIRED: &str = crate::PluginReason::GithubOwnerRequired.code();
    /// GitHub repo name is missing.
    pub const GITHUB_REPO_NAME_REQUIRED: &str = crate::PluginReason::GithubRepoNameRequired.code();
    /// GitHub repository must include owner and repo.
    pub const GITHUB_REPOSITORY_INVALID: &str = crate::PluginReason::GithubRepositoryInvalid.code();
    /// Invalid plugin catalog v3 JSON.
    pub const CATALOG_V3_JSON_INVALID: &str = crate::PluginReason::CatalogV3JsonInvalid.code();
    /// Invalid plugin catalog redirect JSON.
    pub const CATALOG_REDIRECT_JSON_INVALID: &str =
        crate::PluginReason::CatalogRedirectJsonInvalid.code();
    /// Plugin signature verification is not compiled into this target.
    pub const SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET: &str =
        crate::PluginReason::SignatureVerificationNotCompiledIntoTarget.code();
    /// The decompressed size limit exceeds this platform's maximum buffer size.
    pub const DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE: &str =
        crate::PluginReason::DecompressedSizeLimitExceedsPlatformSMaximumBufferSize.code();
    /// The decompressed payload exceeds its maximum size.
    pub const DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES: &str =
        crate::PluginReason::DecompressedPayloadExceedsMaximumSizeBytes.code();
    /// The payload is too large to validate its decompressed size.
    pub const PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE: &str =
        crate::PluginReason::PayloadTooLargeValidateDecompressedSize.code();
    /// The payload exceeds its maximum size.
    pub const PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES: &str =
        crate::PluginReason::PayloadExceedsMaximumSizeBytes.code();
    /// Plugin zstd decompression is not compiled into this target.
    pub const ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET: &str =
        crate::PluginReason::ZstdDecompressionNotCompiledIntoTarget.code();
    /// Plugin brotli decompression is not compiled into this target.
    pub const BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET: &str =
        crate::PluginReason::BrotliDecompressionNotCompiledIntoTarget.code();
    /// Plugin zstd compression is not compiled into this target.
    pub const ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET: &str =
        crate::PluginReason::ZstdCompressionNotCompiledIntoTarget.code();
    /// The digest string is invalid.
    pub const DIGEST_STRING_INVALID: &str = crate::PluginReason::DigestStringInvalid.code();
    /// Digest algorithm is missing.
    pub const DIGEST_ALGORITHM_REQUIRED: &str = crate::PluginReason::DigestAlgorithmRequired.code();
    /// The plugin artifact's blake3 digest does not match.
    pub const DIGEST_MISMATCH: &str = crate::PluginReason::DigestMismatch.code();
    /// The digest uses an unsupported algorithm.
    pub const USES_UNSUPPORTED_DIGEST_ALGORITHM: &str =
        crate::PluginReason::UsesUnsupportedDigestAlgorithm.code();
    /// The plugin artifact is missing a usable blake3 digest.
    pub const MISSING_USABLE_BLAKE3_DIGEST: &str =
        crate::PluginReason::MissingUsableBlake3Digest.code();
    /// The plugin artifact must include at least one digest.
    pub const ARTIFACT_DIGEST_REQUIRED: &str = crate::PluginReason::ArtifactDigestRequired.code();
    /// The plugin catalog redirect uses an unsupported schema.
    pub const CATALOG_REDIRECT_SCHEMA_UNSUPPORTED: &str =
        crate::PluginReason::CatalogRedirectSchemaUnsupported.code();
    /// Plugin catalog redirect catalog_version must be greater than zero.
    pub const CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE: &str =
        crate::PluginReason::CatalogRedirectCatalogVersionOutOfRange.code();
    /// Plugin catalog redirect must include at least one artifact.
    pub const CATALOG_REDIRECT_OUT_OF_RANGE: &str =
        crate::PluginReason::CatalogRedirectOutOfRange.code();
    /// The plugin catalog uses an unsupported schema.
    pub const CATALOG_SCHEMA_UNSUPPORTED: &str =
        crate::PluginReason::CatalogSchemaUnsupported.code();
    /// Plugin catalog version must be greater than zero.
    pub const CATALOG_VERSION_OUT_OF_RANGE: &str =
        crate::PluginReason::CatalogVersionOutOfRange.code();
    /// The plugin catalog lists the same plugin id more than once.
    pub const ID_PLUGIN_CATALOG_DUPLICATED: &str =
        crate::PluginReason::IdPluginCatalogDuplicated.code();
    /// The plugin's signer repository does not match its source repository.
    pub const SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO: &str =
        crate::PluginReason::SignerRepoDoesNotMatchSourceRepo.code();
    /// A community source's support tier must be verified_community.
    pub const COMMUNITY_SOURCE_SUPPORT_TIER_INVALID: &str =
        crate::PluginReason::CommunitySourceSupportTierInvalid.code();
    /// The plugin catalog lists the same community source id more than once.
    pub const COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED: &str =
        crate::PluginReason::CommunitySourceIdPluginCatalogDuplicated.code();
    /// The plugin catalog lists the same rule pack id more than once.
    pub const RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED: &str =
        crate::PluginReason::RulePackIdPluginCatalogDuplicated.code();
    /// A rule pack lists the same release version more than once.
    pub const RULE_PACK_RELEASE_VERSION_DUPLICATED: &str =
        crate::PluginReason::RulePackReleaseVersionDuplicated.code();
    /// A rule pack has an invalid min_scryer_version.
    pub const RULE_PACK_INVALID_MIN_SCRYER_VERSION: &str =
        crate::PluginReason::RulePackInvalidMinScryerVersion.code();
    /// A rule pack release must include rule_pack_digests.
    pub const RULE_PACK_RELEASE_INVALID: &str = crate::PluginReason::RulePackReleaseInvalid.code();
    /// A plugin has an invalid sdk_constraint.
    pub const SDK_CONSTRAINT_PLUGIN_INVALID: &str =
        crate::PluginReason::SdkConstraintPluginInvalid.code();
    /// A plugin release has an invalid min_scryer_version.
    pub const RELEASE_INVALID_MIN_SCRYER_VERSION: &str =
        crate::PluginReason::ReleaseInvalidMinScryerVersion.code();
    /// A plugin release has an invalid max_scryer_version.
    pub const RELEASE_INVALID_MAX_SCRYER_VERSION: &str =
        crate::PluginReason::ReleaseInvalidMaxScryerVersion.code();
    /// A plugin release has a min_scryer_version greater than its max_scryer_version.
    pub const RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION: &str =
        crate::PluginReason::ReleaseMinScryerVersionGreaterMaxScryerVersion.code();
    /// A plugin lists the same release version more than once.
    pub const RELEASE_VERSION_PLUGIN_DUPLICATED: &str =
        crate::PluginReason::ReleaseVersionPluginDuplicated.code();
    /// A release must include at least one artifact.
    pub const RELEASE_OUT_OF_RANGE: &str = crate::PluginReason::ReleaseOutOfRange.code();
    /// A plugin release has duplicate artifact variant and encoding rows.
    pub const RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS: &str =
        crate::PluginReason::ReleaseDuplicateArtifactVariantEncodingRows.code();
    /// A plugin release artifact must include wasm_digests.
    pub const RELEASE_ARTIFACT_INVALID: &str = crate::PluginReason::ReleaseArtifactInvalid.code();
    /// A plugin release artifact's size must be greater than zero.
    pub const RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE: &str =
        crate::PluginReason::ReleaseArtifactBytesOutOfRange.code();
    /// The URL is invalid; it must use http or https.
    pub const URL_INVALID: &str = crate::PluginReason::UrlInvalid.code();
    /// A required field is empty.
    pub const FIELD_REQUIRED: &str = crate::PluginReason::FieldRequired.code();
    /// The plugin release version is invalid.
    pub const RELEASE_VERSION_INVALID: &str = crate::PluginReason::ReleaseVersionInvalid.code();
    /// A digest must use a supported <algorithm>:<hex> format.
    pub const MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST: &str =
        crate::PluginReason::MustUseSupportedAlgorithmHexDigest.code();
    /// Digest value is missing.
    pub const DIGEST_VALUE_REQUIRED: &str = crate::PluginReason::DigestValueRequired.code();
    /// The digest value must be hexadecimal.
    pub const DIGEST_VALUE_INVALID: &str = crate::PluginReason::DigestValueInvalid.code();
    /// The rule pack's selected artifact has an unsupported encoding.
    pub const RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING: &str =
        crate::PluginReason::RulePackSelectedArtifactUnsupportedEncoding.code();
    /// A community catalog source's approved tier must be verified_community.
    pub const COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID: &str =
        crate::PluginReason::CommunityCatalogSourceApprovedTierInvalid.code();
    /// A community catalog source must publish exactly one plugin.
    pub const COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN: &str =
        crate::PluginReason::CommunityCatalogSourceMustPublishExactlyOnePlugin.code();
    /// A community catalog source must not publish rule packs.
    pub const COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN: &str =
        crate::PluginReason::CommunityRulePackPublishForbidden.code();
    /// A community catalog source must not publish nested community sources.
    pub const COMMUNITY_SOURCE_NESTING_FORBIDDEN: &str =
        crate::PluginReason::CommunitySourceNestingForbidden.code();
    /// The community catalog source published a plugin other than the one it was approved for.
    pub const COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN: &str =
        crate::PluginReason::CommunityCatalogSourcePublishedPlugin.code();
    /// The community catalog source's support tier does not match its approved tier.
    pub const COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER: &str =
        crate::PluginReason::CommunityCatalogSourceSupportTierDoesNotMatchApprovedTier.code();
    /// The community catalog source's signer repository does not match its approved repository.
    pub const COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO: &str =
        crate::PluginReason::CommunityCatalogSourceSignerRepoDoesNotMatchApprovedRepo.code();
    /// The community catalog source's source repository does not match its approved repository.
    pub const COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO: &str =
        crate::PluginReason::CommunityCatalogSourceSourceRepoDoesNotMatchApprovedRepo.code();
    /// The manual plugin catalog source is missing its GitHub repository.
    pub const MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO: &str =
        crate::PluginReason::ManualPluginCatalogSourceMissingGithubRepo.code();
    /// Plugin catalog redirect did not contain any artifacts.
    pub const CATALOG_ARTIFACTS_MISSING: &str = crate::PluginReason::CatalogArtifactsMissing.code();
    /// Plugin catalog redirect did not yield a usable catalog.
    pub const CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG: &str =
        crate::PluginReason::CatalogRedirectDidNotYieldUsableCatalog.code();
    /// Invalid installed pack version.
    pub const INSTALLED_PACK_VERSION_INVALID: &str =
        crate::PluginReason::InstalledPackVersionInvalid.code();
    /// Rule pack was not found.
    pub const RULE_PACK_NOT_FOUND: &str = crate::PluginReason::RulePackNotFound.code();
    /// The rule pack has no compatible artifact.
    pub const RULE_PACK_NO_COMPATIBLE_ARTIFACT: &str =
        crate::PluginReason::RulePackNoCompatibleArtifact.code();
    /// The rule pack uses an unsupported schema version.
    pub const RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION: &str =
        crate::PluginReason::RulePackUsesUnsupportedSchemaVersion.code();
    /// The rule pack does not match the catalog id and version.
    pub const RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION: &str =
        crate::PluginReason::RulePackDoesNotMatchCatalogIdVersion.code();
    /// The rule pack has an empty required field.
    pub const RULE_PACK_EMPTY: &str = crate::PluginReason::RulePackEmpty.code();
    /// The rule pack contains no rules.
    pub const RULE_PACK_CONTAINS_NO_RULES: &str =
        crate::PluginReason::RulePackContainsNoRules.code();
    /// The rule pack contains a rule with required fields missing.
    pub const RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING: &str =
        crate::PluginReason::RulePackContainsRuleRequiredFieldsMissing.code();
    /// The rule pack contains a duplicate rule id.
    pub const RULE_PACK_CONTAINS_DUPLICATE_RULE_ID: &str =
        crate::PluginReason::RulePackContainsDuplicateRuleId.code();
    /// Redirects are not allowed for this plugin artifact.
    pub const ARTIFACT_REDIRECTS_NOT_ALLOWED: &str =
        crate::PluginReason::ArtifactRedirectsNotAllowed.code();
    /// The plugin artifact download was redirected too many times.
    pub const ARTIFACT_REDIRECT_LIMIT_EXCEEDED: &str =
        crate::PluginReason::ArtifactRedirectLimitExceeded.code();
    /// A plugin artifact redirect did not include a Location header.
    pub const ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER: &str =
        crate::PluginReason::ArtifactRedirectDidNotIncludeLocationHeader.code();
    /// A plugin artifact redirect included an invalid Location header.
    pub const ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER: &str =
        crate::PluginReason::ArtifactRedirectIncludedInvalidLocationHeader.code();
    /// A plugin artifact redirect included an invalid Location URL.
    pub const ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL: &str =
        crate::PluginReason::ArtifactRedirectIncludedInvalidLocationUrl.code();
    /// The plugin artifact could not be trusted.
    pub const ARTIFACT_UNTRUSTED: &str = crate::PluginReason::ArtifactUntrusted.code();
    /// The plugin upgrade is blocked by installed components.
    pub const COMPONENT_UPGRADE_BLOCKED: &str = crate::PluginReason::ComponentUpgradeBlocked.code();
    /// The artifact URL resolves to a destination that policy forbids.
    pub const ARTIFACT_DESTINATION_FORBIDDEN: &str =
        crate::PluginReason::ArtifactDestinationForbidden.code();
    /// The artifact host could not be resolved.
    pub const ARTIFACT_HOST_UNAVAILABLE: &str = crate::PluginReason::ArtifactHostUnavailable.code();
    /// The plugin descriptor is incompatible with this SDK.
    pub const DESCRIPTOR_SDK_INCOMPATIBLE: &str =
        crate::PluginReason::DescriptorSdkIncompatible.code();
    /// The plugin descriptor requests invalid host permissions.
    pub const DESCRIPTOR_HOST_PERMISSIONS_INVALID: &str =
        crate::PluginReason::DescriptorHostPermissionsInvalid.code();
    /// A subtitle generator declares a resource that is not acceptable: a
    /// bad id, a URL that is not https, a bad hash or size, or a repeated id.
    pub const DESCRIPTOR_RESOURCES_INVALID: &str =
        crate::PluginReason::DescriptorResourcesInvalid.code();
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        DESCRIPTOR_SDK_INCOMPATIBLE,
        DESCRIPTOR_HOST_PERMISSIONS_INVALID,
        DESCRIPTOR_RESOURCES_INVALID,
        ARTIFACT_DESTINATION_FORBIDDEN,
        ARTIFACT_HOST_UNAVAILABLE,
        ALREADY_INSTALLED,
        RESOURCE_NOT_FOUND,
        SETTING_UNKNOWN,
        INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE,
        REQUIRED_PLUGIN_SETTING_REQUIRED,
        SETTING_VALUE_INVALID,
        COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY,
        COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA,
        BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED,
        MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY,
        MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO,
        MANUAL_PLUGIN_UPLOAD_INVALID,
        MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE,
        MANUAL_PLUGIN_CATALOG_NOT_UTF_8,
        MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT,
        MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED,
        MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID,
        PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE,
        BUNDLED_PLUGIN,
        RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD,
        TYPE_BUILT_PREPARATION_UNSUPPORTED,
        TYPE_BUILT_RESTORE_UNSUPPORTED,
        DOES_NOT_INCLUDE_BLAKE3_DIGEST,
        MISSING_PERSISTED_WASM_DIGEST_ALGORITHM,
        MISSING_PERSISTED_WASM_DIGEST_VALUE,
        MISSING_PERSISTED_DESCRIPTOR_JSON,
        INVALID_PERSISTED_DESCRIPTOR_JSON,
        REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS,
        DESCRIPTOR_ID_MISMATCH,
        DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS,
        DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS,
        DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE,
        DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE,
        NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION,
        MISSING_PERSISTED_WASM_PAYLOAD,
        TYPE_RUNTIME_REMOVAL_UNSUPPORTED,
        NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND,
        WASM_ARTIFACT_TOO_LARGE,
        SELECTED_ARTIFACT_UNSUPPORTED_ENCODING,
        SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES,
        SELECTED_ARTIFACT_BYTES_MISMATCH,
        CATALOG_VERSION_INVALID,
        INSTALLED_VERSION_INVALID,
        ALREADY_VERSION_SELECTED_RELEASE,
        OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND,
        MANUAL_PLUGIN_MISSING_SOURCE_REPO,
        TYPE_RUNTIME_UPSERT_UNSUPPORTED,
        NO_LONGER_INSTALLED_NOT_FOUND,
        CHANGED_WHILE_RUNTIME_BEING_PREPARED,
        CANNOT_UNINSTALL_BUILT_PLUGINS,
        CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE,
        PROXY_CONFIGURATION_NOT_FOUND,
        PROXY_DISABLED_DOWNLOAD_CLIENT,
        TEST_CONNECTION_UNSUPPORTED,
        CLIENT_CONFIG_JSON_INVALID,
        GITHUB_REPOSITORY_URL_INVALID,
        MANUAL_PLUGIN_REPOSITORIES_INVALID,
        GITHUB_OWNER_REQUIRED,
        GITHUB_REPO_NAME_REQUIRED,
        GITHUB_REPOSITORY_INVALID,
        CATALOG_V3_JSON_INVALID,
        CATALOG_REDIRECT_JSON_INVALID,
        SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET,
        DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE,
        DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES,
        PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE,
        PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES,
        ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET,
        BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET,
        ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET,
        DIGEST_STRING_INVALID,
        DIGEST_ALGORITHM_REQUIRED,
        DIGEST_MISMATCH,
        USES_UNSUPPORTED_DIGEST_ALGORITHM,
        MISSING_USABLE_BLAKE3_DIGEST,
        ARTIFACT_DIGEST_REQUIRED,
        CATALOG_REDIRECT_SCHEMA_UNSUPPORTED,
        CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE,
        CATALOG_REDIRECT_OUT_OF_RANGE,
        CATALOG_SCHEMA_UNSUPPORTED,
        CATALOG_VERSION_OUT_OF_RANGE,
        ID_PLUGIN_CATALOG_DUPLICATED,
        SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO,
        COMMUNITY_SOURCE_SUPPORT_TIER_INVALID,
        COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED,
        RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED,
        RULE_PACK_RELEASE_VERSION_DUPLICATED,
        RULE_PACK_INVALID_MIN_SCRYER_VERSION,
        RULE_PACK_RELEASE_INVALID,
        SDK_CONSTRAINT_PLUGIN_INVALID,
        RELEASE_INVALID_MIN_SCRYER_VERSION,
        RELEASE_INVALID_MAX_SCRYER_VERSION,
        RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION,
        RELEASE_VERSION_PLUGIN_DUPLICATED,
        RELEASE_OUT_OF_RANGE,
        RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS,
        RELEASE_ARTIFACT_INVALID,
        RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE,
        URL_INVALID,
        FIELD_REQUIRED,
        RELEASE_VERSION_INVALID,
        MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST,
        DIGEST_VALUE_REQUIRED,
        DIGEST_VALUE_INVALID,
        RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING,
        COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID,
        COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN,
        COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN,
        COMMUNITY_SOURCE_NESTING_FORBIDDEN,
        COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN,
        COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER,
        COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO,
        COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO,
        MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO,
        CATALOG_ARTIFACTS_MISSING,
        CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG,
        INSTALLED_PACK_VERSION_INVALID,
        RULE_PACK_NOT_FOUND,
        RULE_PACK_NO_COMPATIBLE_ARTIFACT,
        RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION,
        RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION,
        RULE_PACK_EMPTY,
        RULE_PACK_CONTAINS_NO_RULES,
        RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING,
        RULE_PACK_CONTAINS_DUPLICATE_RULE_ID,
        ARTIFACT_REDIRECTS_NOT_ALLOWED,
        ARTIFACT_REDIRECT_LIMIT_EXCEEDED,
        ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER,
        ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER,
        ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL,
        ARTIFACT_UNTRUSTED,
        COMPONENT_UPGRADE_BLOCKED,
        crate::PluginUpdateRefusalReason::BuiltIntoHost.as_str(),
    ];
}

pub mod ports {
    /// Multiple titles found for slug lookup.
    pub const MULTIPLE_TITLES_FOUND_SLUG_LOOKUP: &str = "PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP";
    /// Cached JPEG encoding is unavailable.
    pub const CACHED_JPEG_ENCODING_UNAVAILABLE: &str = "PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE";
    /// Indexer configuration was not found.
    pub const INDEXER_CONFIGURATION_NOT_FOUND: &str = "PORTS_INDEXER_CONFIGURATION_NOT_FOUND";
    /// Indexer settings changed during validation; reload and try again.
    pub const INDEXER_SETTINGS_CHANGED_DURING_VALIDATION: &str =
        "PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION";
    /// Structural diagnostics are unsupported by this analyzer.
    pub const STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER: &str =
        "PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER";
    /// Disc title selection is unsupported by this analyzer.
    pub const DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER: &str =
        "PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER";
    /// Select a download client.
    pub const SELECT_DOWNLOAD_CLIENT: &str = "PORTS_SELECT_DOWNLOAD_CLIENT";
    /// Category must be at most 255 bytes without control characters.
    pub const CATEGORY_OUT_OF_RANGE: &str = "PORTS_CATEGORY_OUT_OF_RANGE";
    /// Client routing discovery is unsupported.
    pub const CLIENT_ROUTING_DISCOVERY_UNSUPPORTED: &str =
        "PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED";
    /// Artifact download is not supported by this client.
    pub const ARTIFACT_DOWNLOAD_UNSUPPORTED: &str = "PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        MULTIPLE_TITLES_FOUND_SLUG_LOOKUP,
        CACHED_JPEG_ENCODING_UNAVAILABLE,
        INDEXER_CONFIGURATION_NOT_FOUND,
        INDEXER_SETTINGS_CHANGED_DURING_VALIDATION,
        STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER,
        DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER,
        SELECT_DOWNLOAD_CLIENT,
        CATEGORY_OUT_OF_RANGE,
        CLIENT_ROUTING_DISCOVERY_UNSUPPORTED,
        ARTIFACT_DOWNLOAD_UNSUPPORTED,
    ];
}

pub mod folder_ownership {
    /// A condition folder ownership refuses on: one variant per condition, each with its stable wire code.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum FolderOwnershipReason {
        /// Title folder must be an absolute path without parent traversal.
        TitleFolderInvalid,
        /// Cannot resolve the title folder.
        CannotResolveTitleFolder,
        /// The drive or volume of the title folder is missing.
        TitleFolderNoExistingAncestor,
        /// Cannot inspect the title folder.
        CannotInspectTitleFolder,
        /// Cannot claim a title folder outside its library roots.
        PathOutsideLibraryRoot,
        /// The title's recorded folder is a library root, not a title folder; correct the title's folder first.
        FolderNotTitleBoundary,
        /// Cannot inspect a folder owned by another title.
        CannotInspectFolderOwnedAnotherTitle,
        /// Title folder path is required.
        TitleFolderPathRequired,
        /// Cannot compare the folder with a folder owned by another title.
        CannotCompareFolderFolderOwnedTitle,
        /// The folder overlaps a folder owned by another title.
        FolderOverlapsFolderOwnedTitle,
        /// Recycle restore path is outside the title's current owned folder; resolve the folder change before restoring.
        RecycleRestorePathOutsideTitleSCurrentOwnedFolder,
        /// Recycle restore destination overlaps another title's owned folder; recycled files were preserved.
        RecycleRestoreDestinationOverlapsAnotherTitleSOwnedFolder,
        /// The folder is already owned by another title.
        FolderAlreadyOwnedTitle,
        /// This title already owns another folder.
        TitleAlreadyOwnsAnotherFolder,
        /// Cannot claim a library root as a title folder.
        CannotClaimLibraryRootTitleFolder,
        /// The title's recorded folder changed between reading it and writing a new one.
        TitleFolderChanged,
    }

    impl FolderOwnershipReason {
        /// Every variant, in the order the codes are listed.
        pub const ALL: [Self; 16] = [
            Self::TitleFolderInvalid,
            Self::CannotResolveTitleFolder,
            Self::TitleFolderNoExistingAncestor,
            Self::CannotInspectTitleFolder,
            Self::PathOutsideLibraryRoot,
            Self::FolderNotTitleBoundary,
            Self::CannotInspectFolderOwnedAnotherTitle,
            Self::TitleFolderPathRequired,
            Self::CannotCompareFolderFolderOwnedTitle,
            Self::FolderOverlapsFolderOwnedTitle,
            Self::RecycleRestorePathOutsideTitleSCurrentOwnedFolder,
            Self::RecycleRestoreDestinationOverlapsAnotherTitleSOwnedFolder,
            Self::FolderAlreadyOwnedTitle,
            Self::TitleAlreadyOwnsAnotherFolder,
            Self::CannotClaimLibraryRootTitleFolder,
            Self::TitleFolderChanged,
        ];

        /// The stable wire code.
        pub const fn code(self) -> &'static str {
            match self {
                Self::TitleFolderInvalid => "FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID",
                Self::CannotResolveTitleFolder => "FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER",
                Self::TitleFolderNoExistingAncestor => {
                    "FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR"
                }
                Self::CannotInspectTitleFolder => "FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER",
                Self::PathOutsideLibraryRoot => "FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT",
                Self::FolderNotTitleBoundary => "FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY",
                Self::CannotInspectFolderOwnedAnotherTitle => {
                    "FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE"
                }
                Self::TitleFolderPathRequired => "FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED",
                Self::CannotCompareFolderFolderOwnedTitle => {
                    "FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE"
                }
                Self::FolderOverlapsFolderOwnedTitle => {
                    "FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE"
                }
                Self::RecycleRestorePathOutsideTitleSCurrentOwnedFolder => {
                    "FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER"
                }
                Self::RecycleRestoreDestinationOverlapsAnotherTitleSOwnedFolder => {
                    "FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER"
                }
                Self::FolderAlreadyOwnedTitle => "FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE",
                Self::TitleAlreadyOwnsAnotherFolder => {
                    "FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER"
                }
                Self::CannotClaimLibraryRootTitleFolder => {
                    "FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER"
                }
                Self::TitleFolderChanged => "FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED",
            }
        }

        /// The variant a code names; `None` for a code this build does not know.
        pub fn from_code(code: &str) -> Option<Self> {
            Self::ALL.into_iter().find(|variant| variant.code() == code)
        }
    }

    /// The code of [`FolderOwnershipReason::TitleFolderInvalid`].
    pub const TITLE_FOLDER_INVALID: &str = FolderOwnershipReason::TitleFolderInvalid.code();
    /// The code of [`FolderOwnershipReason::CannotResolveTitleFolder`].
    pub const CANNOT_RESOLVE_TITLE_FOLDER: &str =
        FolderOwnershipReason::CannotResolveTitleFolder.code();
    /// The code of [`FolderOwnershipReason::TitleFolderNoExistingAncestor`].
    pub const TITLE_FOLDER_NO_EXISTING_ANCESTOR: &str =
        FolderOwnershipReason::TitleFolderNoExistingAncestor.code();
    /// The extension naming the title folder on a
    /// [`TITLE_FOLDER_NO_EXISTING_ANCESTOR`] refusal.
    pub const MISSING_DRIVE_TITLE_FOLDER_FACT: &str = "titleFolder";
    /// The extension naming the missing drive or volume on a
    /// [`TITLE_FOLDER_NO_EXISTING_ANCESTOR`] refusal.
    pub const MISSING_DRIVE_FACT: &str = "missingDrive";
    /// The code of [`FolderOwnershipReason::CannotInspectTitleFolder`].
    pub const CANNOT_INSPECT_TITLE_FOLDER: &str =
        FolderOwnershipReason::CannotInspectTitleFolder.code();
    /// The code of [`FolderOwnershipReason::PathOutsideLibraryRoot`].
    pub const PATH_OUTSIDE_LIBRARY_ROOT: &str =
        FolderOwnershipReason::PathOutsideLibraryRoot.code();
    /// The code of [`FolderOwnershipReason::FolderNotTitleBoundary`].
    pub const FOLDER_NOT_TITLE_BOUNDARY: &str =
        FolderOwnershipReason::FolderNotTitleBoundary.code();
    /// The code of [`FolderOwnershipReason::CannotInspectFolderOwnedAnotherTitle`].
    pub const CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE: &str =
        FolderOwnershipReason::CannotInspectFolderOwnedAnotherTitle.code();
    /// The code of [`FolderOwnershipReason::TitleFolderPathRequired`].
    pub const TITLE_FOLDER_PATH_REQUIRED: &str =
        FolderOwnershipReason::TitleFolderPathRequired.code();
    /// The code of [`FolderOwnershipReason::CannotCompareFolderFolderOwnedTitle`].
    pub const CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE: &str =
        FolderOwnershipReason::CannotCompareFolderFolderOwnedTitle.code();
    /// The code of [`FolderOwnershipReason::FolderOverlapsFolderOwnedTitle`].
    pub const FOLDER_OVERLAPS_FOLDER_OWNED_TITLE: &str =
        FolderOwnershipReason::FolderOverlapsFolderOwnedTitle.code();
    /// The code of [`FolderOwnershipReason::RecycleRestorePathOutsideTitleSCurrentOwnedFolder`].
    pub const RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER: &str =
        FolderOwnershipReason::RecycleRestorePathOutsideTitleSCurrentOwnedFolder.code();
    /// The code of [`FolderOwnershipReason::RecycleRestoreDestinationOverlapsAnotherTitleSOwnedFolder`].
    pub const RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER: &str =
        FolderOwnershipReason::RecycleRestoreDestinationOverlapsAnotherTitleSOwnedFolder.code();
    /// The code of [`FolderOwnershipReason::FolderAlreadyOwnedTitle`].
    pub const FOLDER_ALREADY_OWNED_TITLE: &str =
        FolderOwnershipReason::FolderAlreadyOwnedTitle.code();
    /// The code of [`FolderOwnershipReason::TitleAlreadyOwnsAnotherFolder`].
    pub const TITLE_ALREADY_OWNS_ANOTHER_FOLDER: &str =
        FolderOwnershipReason::TitleAlreadyOwnsAnotherFolder.code();
    /// The code of [`FolderOwnershipReason::CannotClaimLibraryRootTitleFolder`].
    pub const CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER: &str =
        FolderOwnershipReason::CannotClaimLibraryRootTitleFolder.code();
    /// The code of [`FolderOwnershipReason::TitleFolderChanged`].
    pub const TITLE_FOLDER_CHANGED: &str = FolderOwnershipReason::TitleFolderChanged.code();
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        TITLE_FOLDER_INVALID,
        CANNOT_RESOLVE_TITLE_FOLDER,
        TITLE_FOLDER_NO_EXISTING_ANCESTOR,
        CANNOT_INSPECT_TITLE_FOLDER,
        PATH_OUTSIDE_LIBRARY_ROOT,
        FOLDER_NOT_TITLE_BOUNDARY,
        CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE,
        TITLE_FOLDER_PATH_REQUIRED,
        CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE,
        FOLDER_OVERLAPS_FOLDER_OWNED_TITLE,
        RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER,
        RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER,
        FOLDER_ALREADY_OWNED_TITLE,
        TITLE_ALREADY_OWNS_ANOTHER_FOLDER,
        CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER,
        TITLE_FOLDER_CHANGED,
    ];
}

pub mod indexer_category {
    /// The indexer category does not match the release subject.
    pub const MISMATCH: &str = "INDEXER_CATEGORY_MISMATCH";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[MISMATCH];
}

pub mod download_client_path_mappings {
    /// Each remote path mapping line must use the REMOTE => LOCAL format.
    pub const REMOTE_PATH_MAPPINGS_LINE_INVALID: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID";
    /// A remote path mapping line is missing its local path.
    pub const REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH";
    /// A remote path mapping's local path must be absolute.
    pub const REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID";
    /// A remote path mapping line repeats a remote path that is already mapped.
    pub const REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT";
    /// Invalid download client config JSON.
    pub const DOWNLOAD_CLIENT_CONFIG_JSON_INVALID: &str =
        "DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID";
    /// Remote_path_mappings must be a string.
    pub const REMOTE_PATH_MAPPINGS_INVALID: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID";
    /// A remote path mapping line is missing its remote path.
    pub const REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH";
    /// A remote path mapping's remote path cannot start with whitespace.
    pub const REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE";
    /// A remote path mapping's remote path cannot end with whitespace.
    pub const REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE: &str =
        "DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        REMOTE_PATH_MAPPINGS_LINE_INVALID,
        REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH,
        REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID,
        REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT,
        DOWNLOAD_CLIENT_CONFIG_JSON_INVALID,
        REMOTE_PATH_MAPPINGS_INVALID,
        REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH,
        REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE,
        REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE,
    ];
}

pub mod media_requests {
    /// External ids map to multiple titles.
    pub const EXTERNAL_IDS_MAP_MULTIPLE_TITLES: &str =
        "MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES";
    /// Title is being modified; retry approval.
    pub const TITLE_BEING_MODIFIED: &str = "MEDIA_REQUEST_TITLE_BEING_MODIFIED";
    /// Title changed during approval; retry.
    pub const TITLE_CHANGED_DURING_APPROVAL: &str = "MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL";
    /// Request title is required.
    pub const REQUEST_TITLE_REQUIRED: &str = "MEDIA_REQUEST_REQUEST_TITLE_REQUIRED";
    /// Media requests must include a searchable SMG identifier.
    pub const MEDIA_REQUESTS_INVALID: &str = "MEDIA_REQUEST_MEDIA_REQUESTS_INVALID";
    /// Library was not found.
    pub const LIBRARY_NOT_FOUND: &str = "MEDIA_REQUEST_LIBRARY_NOT_FOUND";
    /// Library facet does not match requested media facet.
    pub const LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET: &str =
        "MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET";
    /// A list movie approval must retain its selected movie.
    pub const LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE: &str =
        "MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE";
    /// Media request id is required.
    pub const ID_REQUIRED: &str = "MEDIA_REQUEST_ID_REQUIRED";
    /// Media request was not found.
    pub const RESOURCE_NOT_FOUND: &str = "MEDIA_REQUEST_RESOURCE_NOT_FOUND";
    /// Only a dismissed media request can be reopened.
    pub const ONLY_DISMISSED_MEDIA_REQUEST_REOPENED: &str =
        "MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED";
    /// A list movie request must retain its selected movie.
    pub const LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE: &str =
        "MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE";
    /// Approved quality profile is required.
    pub const APPROVED_QUALITY_PROFILE_REQUIRED: &str =
        "MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED";
    /// Approved quality profile name is required.
    pub const APPROVED_QUALITY_PROFILE_NAME_REQUIRED: &str =
        "MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED";
    /// Title was not found.
    pub const TITLE_NOT_FOUND: &str = "MEDIA_REQUEST_TITLE_NOT_FOUND";
    /// Claim extension must lengthen a finite lease into the future.
    pub const CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE: &str =
        "MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE";
    /// A release reason is required.
    pub const RELEASE_REASON_REQUIRED: &str = "MEDIA_REQUEST_RELEASE_REASON_REQUIRED";
    /// Lifecycle claim was not found.
    pub const LIFECYCLE_CLAIM_NOT_FOUND: &str = "MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND";
    /// Media request is no longer pending.
    pub const NO_LONGER_PENDING: &str = "MEDIA_REQUEST_NO_LONGER_PENDING";
    /// You do not own this media request.
    pub const DO_NOT_OWN_MEDIA_REQUEST: &str = "MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST";
    /// Title already exists in the target library.
    pub const TITLE_ALREADY_EXISTS_TARGET_LIBRARY: &str =
        "MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY";
    /// Requested quality profile is not allowed for this library.
    pub const REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY: &str =
        "MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY";
    /// Quality profile id is required.
    pub const QUALITY_PROFILE_ID_REQUIRED: &str = "MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED";
    /// The selected quality profile is unknown.
    pub const QUALITY_PROFILE_UNKNOWN: &str = "MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN";
    /// Movie metadata response missing title was not found.
    pub const MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND: &str =
        "MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND";
    /// Advanced monitoring is only valid for series and anime titles.
    pub const ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES: &str =
        "MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES";
    /// The request monitor type is not supported.
    pub const REQUEST_MONITOR_TYPE_UNSUPPORTED: &str =
        "MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED";
    /// Advanced monitoring requires at least one season or series movie.
    pub const MONITORING_TARGET_REQUIRED: &str = "MEDIA_REQUEST_MONITORING_TARGET_REQUIRED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        EXTERNAL_IDS_MAP_MULTIPLE_TITLES,
        TITLE_BEING_MODIFIED,
        TITLE_CHANGED_DURING_APPROVAL,
        REQUEST_TITLE_REQUIRED,
        MEDIA_REQUESTS_INVALID,
        LIBRARY_NOT_FOUND,
        LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET,
        LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE,
        ID_REQUIRED,
        RESOURCE_NOT_FOUND,
        ONLY_DISMISSED_MEDIA_REQUEST_REOPENED,
        LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE,
        APPROVED_QUALITY_PROFILE_REQUIRED,
        APPROVED_QUALITY_PROFILE_NAME_REQUIRED,
        TITLE_NOT_FOUND,
        CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE,
        RELEASE_REASON_REQUIRED,
        LIFECYCLE_CLAIM_NOT_FOUND,
        NO_LONGER_PENDING,
        DO_NOT_OWN_MEDIA_REQUEST,
        TITLE_ALREADY_EXISTS_TARGET_LIBRARY,
        REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY,
        QUALITY_PROFILE_ID_REQUIRED,
        QUALITY_PROFILE_UNKNOWN,
        MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND,
        ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES,
        REQUEST_MONITOR_TYPE_UNSUPPORTED,
        MONITORING_TARGET_REQUIRED,
    ];
}

pub mod api_keys {
    /// Environment-seeded API keys are managed by SCRYER_DEV_API_KEYS.
    pub const ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS: &str =
        "API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS";
    /// Invalid API key.
    pub const VALUE_INVALID: &str = "API_KEY_VALUE_INVALID";
    /// API key is expired or revoked.
    pub const EXPIRED_REVOKED: &str = "API_KEY_EXPIRED_REVOKED";
    /// API key owner no longer exists.
    pub const OWNER_NO_LONGER_EXISTS: &str = "API_KEY_OWNER_NO_LONGER_EXISTS";
    /// API key owner is disabled.
    pub const OWNER_DISABLED: &str = "API_KEY_OWNER_DISABLED";
    /// Invalid development API key declaration.
    pub const DEVELOPMENT_API_KEY_DECLARATION_INVALID: &str =
        "API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID";
    /// Development API key declarations must have unique lookup IDs.
    pub const DEVELOPMENT_API_KEY_DECLARATIONS_INVALID: &str =
        "API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID";
    /// Development API key owner does not exist.
    pub const DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST: &str =
        "API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST";
    /// Development API key lookup ID collides with a user-managed key.
    pub const DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY: &str =
        "API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY";
    /// Development API key lookup ID has a different secret.
    pub const DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET: &str =
        "API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET";
    /// API keys are restricted to users who manage system settings.
    pub const API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS: &str =
        "API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS";
    /// API key label is required.
    pub const LABEL_REQUIRED: &str = "API_KEY_LABEL_REQUIRED";
    /// API key label must not exceed 120 characters.
    pub const LABEL_TOO_LONG: &str = "API_KEY_LABEL_TOO_LONG";
    /// API key label must not contain control characters.
    pub const LABEL_CONTROL_CHARACTER: &str = "API_KEY_LABEL_CONTROL_CHARACTER";
    /// A key was given a permission its owner does not hold.
    pub const PERMISSION_NOT_HELD: &str = "API_KEY_PERMISSION_NOT_HELD";
    /// A key was given Manage Users or Manage Permissions, which no key may
    /// hold.
    pub const PERMISSION_NOT_OFFERED: &str = "API_KEY_PERMISSION_NOT_OFFERED";
    /// A library named in a key's permissions does not exist.
    pub const LIBRARY_NOT_FOUND: &str = "API_KEY_LIBRARY_NOT_FOUND";
    /// The owner has no unrevoked key of their own with this id.
    pub const NOT_FOUND: &str = "API_KEY_NOT_FOUND";
    /// The request needs a permission the key was not given, though its
    /// owner may hold it.
    pub const OUTSIDE_KEY_PERMISSIONS: &str = "API_KEY_OUTSIDE_KEY_PERMISSIONS";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS,
        VALUE_INVALID,
        EXPIRED_REVOKED,
        OWNER_NO_LONGER_EXISTS,
        OWNER_DISABLED,
        DEVELOPMENT_API_KEY_DECLARATION_INVALID,
        DEVELOPMENT_API_KEY_DECLARATIONS_INVALID,
        DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST,
        DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY,
        DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET,
        API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS,
        LABEL_REQUIRED,
        LABEL_TOO_LONG,
        LABEL_CONTROL_CHARACTER,
        PERMISSION_NOT_HELD,
        PERMISSION_NOT_OFFERED,
        LIBRARY_NOT_FOUND,
        NOT_FOUND,
        OUTSIDE_KEY_PERMISSIONS,
    ];
}

pub mod fs_safety {
    /// A configured media root is unavailable.
    pub const CONFIGURED_MEDIA_ROOT_UNAVAILABLE: &str =
        "FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE";
    /// A configured media root is a symlink.
    pub const CONFIGURED_MEDIA_ROOT_SYMLINK: &str = "FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK";
    /// A configured media root is not a directory.
    pub const CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY: &str =
        "FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY";
    /// A configured media root is unreadable.
    pub const CONFIGURED_MEDIA_ROOT_UNREADABLE: &str = "FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE";
    /// A configured media root is empty.
    pub const CONFIGURED_MEDIA_ROOT_EMPTY: &str = "FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        CONFIGURED_MEDIA_ROOT_UNAVAILABLE,
        CONFIGURED_MEDIA_ROOT_SYMLINK,
        CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY,
        CONFIGURED_MEDIA_ROOT_UNREADABLE,
        CONFIGURED_MEDIA_ROOT_EMPTY,
    ];
}

/// Why the folder picker could not create a new folder. Every way the
/// operating system can refuse lands on one of these, so a client never sees
/// raw OS error text.
pub mod folder_create {
    /// No name was given, or only spaces.
    pub const NAME_REQUIRED: &str = "FOLDER_CREATE_NAME_REQUIRED";
    /// The name is `.`, `..` or a device name Windows reserves (CON, NUL, COM1 and the like).
    pub const NAME_RESERVED: &str = "FOLDER_CREATE_NAME_RESERVED";
    /// The name holds a path separator, a character Windows, SMB or FAT/exFAT
    /// drives reject, or a control character.
    pub const NAME_INVALID_CHARACTERS: &str = "FOLDER_CREATE_NAME_INVALID_CHARACTERS";
    /// The name ends with a dot, which Windows and SMB shares silently drop.
    pub const NAME_TRAILING_DOT: &str = "FOLDER_CREATE_NAME_TRAILING_DOT";
    /// The name starts with a dot, so the folder would be hidden from the picker.
    pub const NAME_HIDDEN: &str = "FOLDER_CREATE_NAME_HIDDEN";
    /// The name, or the path it makes, is longer than the drive allows.
    pub const NAME_TOO_LONG: &str = "FOLDER_CREATE_NAME_TOO_LONG";
    /// The drive's file system refused the name for its own rules.
    pub const NAME_NOT_ALLOWED: &str = "FOLDER_CREATE_NAME_NOT_ALLOWED";
    /// The folder to create in is not an absolute path.
    pub const PARENT_NOT_ABSOLUTE: &str = "FOLDER_CREATE_PARENT_NOT_ABSOLUTE";
    /// The folder to create in no longer exists or cannot be reached.
    pub const PARENT_MISSING: &str = "FOLDER_CREATE_PARENT_MISSING";
    /// The path to create in is a file, not a folder.
    pub const PARENT_NOT_DIRECTORY: &str = "FOLDER_CREATE_PARENT_NOT_DIRECTORY";
    /// A file or folder with that name is already there.
    pub const ALREADY_EXISTS: &str = "FOLDER_CREATE_ALREADY_EXISTS";
    /// The user Scryer runs as may not write in that folder.
    pub const PERMISSION_DENIED: &str = "FOLDER_CREATE_PERMISSION_DENIED";
    /// The drive or mount is read-only.
    pub const READ_ONLY: &str = "FOLDER_CREATE_READ_ONLY";
    /// The drive is full, or a storage quota is used up.
    pub const DISK_FULL: &str = "FOLDER_CREATE_DISK_FULL";
    /// The folder already holds as many subfolders as its file system allows.
    pub const FOLDER_FULL: &str = "FOLDER_CREATE_FOLDER_FULL";
    /// The location does not support creating folders.
    pub const NOT_SUPPORTED: &str = "FOLDER_CREATE_NOT_SUPPORTED";
    /// The drive or network share is disconnected, not responding or failing.
    pub const DRIVE_UNAVAILABLE: &str = "FOLDER_CREATE_DRIVE_UNAVAILABLE";
    /// The folder could not be created for a reason none of the others name.
    pub const FAILED: &str = "FOLDER_CREATE_FAILED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        NAME_REQUIRED,
        NAME_RESERVED,
        NAME_INVALID_CHARACTERS,
        NAME_TRAILING_DOT,
        NAME_HIDDEN,
        NAME_TOO_LONG,
        NAME_NOT_ALLOWED,
        PARENT_NOT_ABSOLUTE,
        PARENT_MISSING,
        PARENT_NOT_DIRECTORY,
        ALREADY_EXISTS,
        PERMISSION_DENIED,
        READ_ONLY,
        DISK_FULL,
        FOLDER_FULL,
        NOT_SUPPORTED,
        DRIVE_UNAVAILABLE,
        FAILED,
    ];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("FOLDER_CREATE_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

pub mod authorization {
    /// You do not have permission to perform this action.
    pub const ACTION_PERMISSION_DENIED: &str = "AUTHORIZATION_ACTION_PERMISSION_DENIED";
    /// You do not have access to this library.
    pub const LIBRARY_ACCESS_DENIED: &str = "AUTHORIZATION_LIBRARY_ACCESS_DENIED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[ACTION_PERMISSION_DENIED, LIBRARY_ACCESS_DENIED];
}

pub mod download_client_config {
    /// Invalid download client config JSON.
    pub const JSON_INVALID: &str = "DOWNLOAD_CLIENT_CONFIG_JSON_INVALID";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[JSON_INVALID];
}

pub mod settings {
    /// Catalog view columns must match the saved device class and facet.
    pub const CATALOG_VIEW_COLUMNS_INVALID: &str = "SETTINGS_CATALOG_VIEW_COLUMNS_INVALID";
    /// A catalog sort key is not one the catalog can sort by.
    pub const CATALOG_SORT_KEY_UNSUPPORTED: &str = "SETTINGS_CATALOG_SORT_KEY_UNSUPPORTED";
    /// A catalog sort was saved for a device class and facet with no saved layout; a view mode creates one.
    pub const CATALOG_VIEW_MODE_REQUIRED: &str = "SETTINGS_CATALOG_VIEW_MODE_REQUIRED";
    /// A dashboard layout's column count is outside the supported range.
    pub const DASHBOARD_LAYOUT_COLUMNS_OUT_OF_RANGE: &str =
        "SETTINGS_DASHBOARD_LAYOUT_COLUMNS_OUT_OF_RANGE";
    /// A dashboard layout has more panels than one layout may hold.
    pub const DASHBOARD_LAYOUT_TOO_MANY_ITEMS: &str = "SETTINGS_DASHBOARD_LAYOUT_TOO_MANY_ITEMS";
    /// A dashboard panel id is empty, too long, or uses characters other than lowercase letters, digits and hyphens.
    pub const DASHBOARD_PANEL_ID_INVALID: &str = "SETTINGS_DASHBOARD_PANEL_ID_INVALID";
    /// A dashboard layout places the same panel more than once.
    pub const DASHBOARD_PANEL_ID_DUPLICATED: &str = "SETTINGS_DASHBOARD_PANEL_ID_DUPLICATED";
    /// A dashboard panel starts at a negative row or column.
    pub const DASHBOARD_ITEM_POSITION_OUT_OF_RANGE: &str =
        "SETTINGS_DASHBOARD_ITEM_POSITION_OUT_OF_RANGE";
    /// A dashboard panel is less than one cell wide or tall.
    pub const DASHBOARD_ITEM_SIZE_OUT_OF_RANGE: &str = "SETTINGS_DASHBOARD_ITEM_SIZE_OUT_OF_RANGE";
    /// A dashboard panel extends past the layout's last column.
    pub const DASHBOARD_ITEM_EXCEEDS_COLUMNS: &str = "SETTINGS_DASHBOARD_ITEM_EXCEEDS_COLUMNS";
    /// A dashboard panel's settings are not a JSON object, or are larger than one panel may store.
    pub const DASHBOARD_PANEL_SETTINGS_INVALID: &str = "SETTINGS_DASHBOARD_PANEL_SETTINGS_INVALID";
    /// Language must be a language code of at most 16 letters, digits or hyphens.
    pub const LANGUAGE_OUT_OF_RANGE: &str = "SETTINGS_LANGUAGE_OUT_OF_RANGE";
    /// A tour id is empty, too long, or uses characters other than lowercase letters, digits, dots and hyphens.
    pub const UI_TOUR_ID_INVALID: &str = "SETTINGS_UI_TOUR_ID_INVALID";
    /// Hidden facets would hide every facet; at least one must stay visible.
    pub const UI_ALL_FACETS_HIDDEN: &str = "SETTINGS_UI_ALL_FACETS_HIDDEN";
    /// Disabled facets would turn off every facet; at least one must stay on.
    pub const ALL_FACETS_DISABLED: &str = "SETTINGS_ALL_FACETS_DISABLED";
    /// The work belongs to a facet an administrator turned off for this instance.
    pub const FACET_DISABLED: &str = "SETTINGS_FACET_DISABLED";
    /// The discovery country is not an assigned ISO 3166-1 alpha-2 country code.
    pub const DISCOVERY_COUNTRY_INVALID: &str = "SETTINGS_DISCOVERY_COUNTRY_INVALID";
    /// A tour progress update names no tour, or more tours than one update may record.
    pub const UI_TOUR_COUNT_OUT_OF_RANGE: &str = "SETTINGS_UI_TOUR_COUNT_OUT_OF_RANGE";
    /// The color must be a #RRGGBB hex color.
    pub const MUST_RRGGBB_HEX_COLOR: &str = "SETTINGS_MUST_RRGGBB_HEX_COLOR";
    /// A table's column settings list the same column more than once.
    pub const UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED: &str =
        "SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED";
    /// Table column order must be greater than or equal to 0.
    pub const TABLE_COLUMN_ORDER_OUT_OF_RANGE: &str = "SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE";
    /// A table column is not supported.
    pub const TABLE_COLUMN_UNSUPPORTED: &str = "SETTINGS_TABLE_COLUMN_UNSUPPORTED";
    /// Movies table settings cannot include the episodes column.
    pub const MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN: &str =
        "SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN";
    /// Title image cache refresh is already running.
    pub const TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING: &str =
        "SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING";
    /// Session duration must be between 1 and 365 days.
    pub const SESSION_DURATION_OUT_OF_RANGE: &str = "SETTINGS_SESSION_DURATION_OUT_OF_RANGE";
    /// Password minimum length must be at least 8.
    pub const PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE: &str =
        "SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE";
    /// Change the default admin password before enabling form login.
    pub const CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN: &str =
        "SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN";
    /// Configure an enabled full administrator login before enabling form login.
    pub const CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN: &str =
        "SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN";
    /// Form login cannot be turned off while SCRYER_DISABLE_DEFAULT_ADMIN is true, because running without login uses the default admin account; remove that setting and restart first.
    pub const FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED: &str =
        "SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED";
    /// Cannot save and reset trusted proxies together.
    pub const CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER: &str =
        "SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER";
    /// Default movie availability must be announced, in_cinemas, or released.
    pub const DEFAULT_MOVIE_AVAILABILITY_INVALID: &str =
        "SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID";
    /// Movie release market must be a two-letter ISO-3166 country code.
    pub const MOVIE_RELEASE_MARKET_INVALID: &str = "SETTINGS_MOVIE_RELEASE_MARKET_INVALID";
    /// Root folder path is required.
    pub const ROOT_FOLDER_PATH_REQUIRED: &str = "SETTINGS_ROOT_FOLDER_PATH_REQUIRED";
    /// At least one root folder is required.
    pub const ROOT_REQUIRED: &str = "SETTINGS_ROOT_REQUIRED";
    /// The interpreter must be an absolute path or a command name without path separators.
    pub const MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS: &str =
        "SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS";
    /// You do not have permission to view verification settings.
    pub const VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED: &str =
        "SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED";
    /// Subtitle search interval must be at least 1 hour.
    pub const SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE: &str =
        "SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE";
    /// Subtitle minimum score percentages must be between 0 and 100.
    pub const SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE: &str =
        "SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE";
    /// Subtitle sync threshold percentages must be between 0 and 100.
    pub const SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE: &str =
        "SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE";
    /// Subtitle sync max offset cannot be negative.
    pub const SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE: &str =
        "SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE";
    /// The subtitle upgrade window is outside 1 to 30 days.
    pub const SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE: &str =
        "SETTINGS_SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE";
    /// The nightly OCR start time is not a 24-hour `HH:MM` time.
    pub const SUBTITLE_OCR_BACKLOG_TIME_INVALID: &str =
        "SETTINGS_SUBTITLE_OCR_BACKLOG_TIME_INVALID";
    /// The nightly OCR run length is outside 1 to 24 hours.
    pub const SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE: &str =
        "SETTINGS_SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE";
    /// This setting value is invalid. A permissions mask takes a 3 or 4 digit octal number.
    pub const SETTING_VALUE_INVALID: &str = "SETTINGS_SETTING_VALUE_INVALID";
    /// The permissions group is invalid: its numeric group id is out of range.
    pub const PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID: &str =
        "SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID";
    /// Season folder templates are only supported for series and anime.
    pub const SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME: &str =
        "SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME";
    /// Movie availability settings require scope movie.
    pub const MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE: &str =
        "SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE";
    /// Plexmatch_write_on_import is only valid for series and anime.
    pub const PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME: &str =
        "SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME";
    /// Anime-specific settings require scope anime.
    pub const ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME: &str =
        "SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME";
    /// At least one media setting change is required.
    pub const MEDIA_SETTING_CHANGE_REQUIRED: &str = "SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED";
    /// Automatic backup key must be at least 8 non-whitespace characters.
    pub const AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE: &str =
        "SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE";
    /// Automatic backup key cannot be replaced and cleared in the same request.
    pub const AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST: &str =
        "SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST";
    /// Automatic backup key cannot be cleared while automatic backups are enabled.
    pub const AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED: &str =
        "SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED";
    /// Automatic backups require a backup key.
    pub const AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY: &str =
        "SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY";
    /// Trusted certificate bundle must contain PEM-encoded X.509 certificates.
    pub const TRUSTED_CERTIFICATE_BUNDLE_INVALID: &str =
        "SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID";
    /// Trusted certificate bundle may only contain X.509 certificate PEM blocks.
    pub const TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS: &str =
        "SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS";
    /// Trusted certificate bundle did not contain a readable X.509 certificate.
    pub const CERTIFICATE_BUNDLE_EMPTY: &str = "SETTINGS_CERTIFICATE_BUNDLE_EMPTY";
    /// Failed to parse trusted certificate PEM block.
    pub const FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK: &str =
        "SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK";
    /// Failed to parse trailing PEM content for trusted certificate.
    pub const FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE: &str =
        "SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE";
    /// Each trusted certificate entry must contain exactly one X.509 certificate.
    pub const EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID: &str =
        "SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID";
    /// Backup path must be a directory.
    pub const BACKUP_PATH_INVALID: &str = "SETTINGS_BACKUP_PATH_INVALID";
    /// Failed to create backup directory.
    pub const FAILED_CREATE_BACKUP_DIRECTORY: &str = "SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY";
    /// Backup path is not writable.
    pub const BACKUP_PATH_NOT_WRITABLE: &str = "SETTINGS_BACKUP_PATH_NOT_WRITABLE";
    /// Failed to remove backup path probe.
    pub const FAILED_REMOVE_BACKUP_PATH_PROBE: &str = "SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE";
    /// History retention days must be at least 1.
    pub const HISTORY_RETENTION_DAYS_OUT_OF_RANGE: &str =
        "SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE";
    /// Image cache maximum size must be at least 1 MiB.
    pub const IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE: &str =
        "SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE";
    /// Acquisition thresholds cannot be negative.
    pub const ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE: &str =
        "SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE";
    /// Acquisition poll interval must be at least 1 second.
    pub const ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE: &str =
        "SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE";
    /// Acquisition walk interval must be at least 1 second.
    pub const ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE: &str =
        "SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE";
    /// The stalled torrent timeout must be between 1 and 720 hours.
    pub const STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE: &str =
        "SETTINGS_STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE";
    /// Convergence per-cycle scope ceiling must be at least 1.
    pub const CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE: &str =
        "SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE";
    /// Re-converge backstop cannot be negative.
    pub const RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE: &str =
        "SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE";
    /// This quality profile id is ambiguous because profile ids differ only by letter case.
    pub const QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE: &str =
        "SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE";
    /// Quality profile id is required.
    pub const QUALITY_PROFILE_ID_REQUIRED: &str = "SETTINGS_QUALITY_PROFILE_ID_REQUIRED";
    /// Two quality profile ids differ only by letter case.
    pub const QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE: &str =
        "SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE";
    /// A delay profile names an unknown library.
    pub const DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY: &str =
        "SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY";
    /// You do not have permission to view quality profiles.
    pub const VIEW_QUALITY_PROFILES_PERMISSION_DENIED: &str =
        "SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED";
    /// The quality profile is unknown.
    pub const QUALITY_PROFILE_UNKNOWN: &str = "SETTINGS_QUALITY_PROFILE_UNKNOWN";
    /// Cannot remove this quality profile because it is the global default.
    pub const CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT: &str =
        "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT";
    /// Cannot remove this quality profile because it is the configured profile for a media type.
    pub const CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED: &str =
        "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED";
    /// Cannot remove this quality profile because a library uses it.
    pub const CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES: &str =
        "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES";
    /// Cannot remove this quality profile because a library allows it for requests.
    pub const CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS: &str =
        "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS";
    /// Cannot remove this quality profile because titles use it.
    pub const CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE: &str =
        "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE";
    /// Cannot remove this quality profile because pending media requests use it.
    pub const CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE: &str =
        "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE";
    /// Cannot remove this quality profile because a library adds it beside
    /// its main one, or a title fills an added quality profile with it.
    pub const CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES: &str =
        "SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES";
    /// Fact on an added-profile reference refusal: the quality profile that
    /// is still in use.
    pub const ADDED_PROFILE_REFERENCE_QUALITY_PROFILE_ID_FACT: &str = "qualityProfileId";
    /// Fact on an added-profile reference refusal: the library that adds the
    /// quality profile; absent when a title's own choice holds it.
    pub const ADDED_PROFILE_REFERENCE_LIBRARY_ID_FACT: &str = "libraryId";
    /// Profile_id is required when inherit_global is false.
    pub const PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE: &str =
        "SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE";
    /// Persona is required when inherit_global is false.
    pub const PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE: &str =
        "SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE";
    /// Profile_id is required.
    pub const PROFILE_ID_REQUIRED: &str = "SETTINGS_PROFILE_ID_REQUIRED";
    /// Quality profile was not found.
    pub const QUALITY_PROFILE_NOT_FOUND: &str = "SETTINGS_QUALITY_PROFILE_NOT_FOUND";
    /// Delay profile id is required.
    pub const DELAY_PROFILE_ID_REQUIRED: &str = "SETTINGS_DELAY_PROFILE_ID_REQUIRED";
    /// Delay profile was not found.
    pub const DELAY_PROFILE_NOT_FOUND: &str = "SETTINGS_DELAY_PROFILE_NOT_FOUND";
    /// Download client routing entry requires client_id.
    pub const DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID: &str =
        "SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID";
    /// Indexer routing entry requires indexer_id.
    pub const INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID: &str =
        "SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID";
    /// You do not have permission to view recycle bin settings.
    pub const VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED: &str =
        "SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED";
    /// Recycle bin retention must be between 1 and 3650 days.
    pub const RECYCLE_BIN_RETENTION_OUT_OF_RANGE: &str =
        "SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE";
    /// The free space the recycle bin keeps clear is outside the range its
    /// unit allows.
    pub const RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE: &str =
        "SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE";
    /// Limit is required and must be greater than zero.
    pub const LIMIT_REQUIRED_OUT_OF_RANGE: &str = "SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE";
    /// Source is required.
    pub const SOURCE_REQUIRED: &str = "SETTINGS_SOURCE_REQUIRED";
    /// Default  library was not found.
    pub const DEFAULT_LIBRARY_NOT_FOUND: &str = "SETTINGS_DEFAULT_LIBRARY_NOT_FOUND";
    /// Library was not found.
    pub const LIBRARY_NOT_FOUND: &str = "SETTINGS_LIBRARY_NOT_FOUND";
    /// You do not have access to this library.
    pub const LIBRARY_ACCESS_DENIED: &str = "SETTINGS_LIBRARY_ACCESS_DENIED";
    /// Monitor_specials is only valid for anime libraries. No longer raised:
    /// series libraries take it too, and movies get
    /// [`MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES`].
    pub const MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES: &str =
        "SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES";
    /// Monitor specials applies to series and anime; movies have no specials.
    pub const MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES: &str =
        "SETTINGS_MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES";
    /// Plexmatch_write_on_import is only valid for series and anime libraries.
    pub const PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES: &str =
        "SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES";
    /// The metadata language is not one Scryer offers.
    pub const METADATA_LANGUAGE_INVALID: &str = "SETTINGS_METADATA_LANGUAGE_INVALID";
    /// Anime-specific settings require an anime library.
    pub const ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY: &str =
        "SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY";
    /// Season folders are only valid for series and anime libraries.
    pub const SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES: &str =
        "SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES";
    /// Movie availability settings require a movie library.
    pub const MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY: &str =
        "SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY";
    /// A request quality profile is unknown.
    pub const REQUEST_QUALITY_PROFILE_UNKNOWN: &str = "SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN";
    /// The recycle bin path is unsafe or overlaps managed media.
    pub const RECYCLE_BIN_PATH_UNSAFE: &str = "SETTINGS_RECYCLE_BIN_PATH_UNSAFE";
    /// The delay profile catalog is invalid.
    pub const DELAY_PROFILE_CATALOG_INVALID: &str = "SETTINGS_DELAY_PROFILE_CATALOG_INVALID";
    /// The trusted proxy policy is invalid.
    pub const TRUSTED_PROXY_POLICY_INVALID: &str = "SETTINGS_TRUSTED_PROXY_POLICY_INVALID";
    /// An allowed-host entry is not a host name or IP literal, or the list is
    /// longer than the limit.
    pub const LOCAL_TRUST_HOST_INVALID: &str = "SETTINGS_LOCAL_TRUST_HOST_INVALID";
    /// The allowed-host list would refuse the host the saving request used.
    pub const LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT: &str = "SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT";
    /// Restricting local trust to listed proxies needs a non-empty trusted
    /// proxy list.
    pub const LOCAL_TRUST_PROXY_LIST_EMPTY: &str = "SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY";
    /// A required, preferred or optional audio language list names a language
    /// Scryer does not know.
    pub const AUDIO_LANGUAGE_UNKNOWN: &str = "SETTINGS_AUDIO_LANGUAGE_UNKNOWN";
    /// The extension naming the rejected code on an
    /// [`AUDIO_LANGUAGE_UNKNOWN`] refusal, and on the list route refusal that
    /// relays it.
    pub const AUDIO_LANGUAGE_FACT: &str = "audioLanguage";
    /// A saved filter was submitted with a blank name.
    pub const SAVED_FILTER_NAME_REQUIRED: &str = "SETTINGS_SAVED_FILTER_NAME_REQUIRED";
    /// A saved filter name is longer than the allowed length.
    pub const SAVED_FILTER_NAME_TOO_LONG: &str = "SETTINGS_SAVED_FILTER_NAME_TOO_LONG";
    /// The user already has a saved filter with this name in the same scope.
    pub const SAVED_FILTER_NAME_TAKEN: &str = "SETTINGS_SAVED_FILTER_NAME_TAKEN";
    /// The user already holds the maximum number of saved filters in this scope.
    pub const SAVED_FILTER_LIMIT_REACHED: &str = "SETTINGS_SAVED_FILTER_LIMIT_REACHED";
    /// No saved filter with this id belongs to the user.
    pub const SAVED_FILTER_NOT_FOUND: &str = "SETTINGS_SAVED_FILTER_NOT_FOUND";
    /// The saved filter's conditions or view are larger than allowed.
    pub const SAVED_FILTER_TOO_LARGE: &str = "SETTINGS_SAVED_FILTER_TOO_LARGE";
    /// The saved filter's conditions or view are not a JSON object.
    pub const SAVED_FILTER_INVALID: &str = "SETTINGS_SAVED_FILTER_INVALID";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        SAVED_FILTER_NAME_REQUIRED,
        SAVED_FILTER_NAME_TOO_LONG,
        SAVED_FILTER_NAME_TAKEN,
        SAVED_FILTER_LIMIT_REACHED,
        SAVED_FILTER_NOT_FOUND,
        SAVED_FILTER_TOO_LARGE,
        SAVED_FILTER_INVALID,
        DELAY_PROFILE_CATALOG_INVALID,
        TRUSTED_PROXY_POLICY_INVALID,
        LOCAL_TRUST_HOST_INVALID,
        LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT,
        LOCAL_TRUST_PROXY_LIST_EMPTY,
        AUDIO_LANGUAGE_UNKNOWN,
        CATALOG_VIEW_COLUMNS_INVALID,
        CATALOG_SORT_KEY_UNSUPPORTED,
        CATALOG_VIEW_MODE_REQUIRED,
        DASHBOARD_LAYOUT_COLUMNS_OUT_OF_RANGE,
        DASHBOARD_LAYOUT_TOO_MANY_ITEMS,
        DASHBOARD_PANEL_ID_INVALID,
        DASHBOARD_PANEL_ID_DUPLICATED,
        DASHBOARD_ITEM_POSITION_OUT_OF_RANGE,
        DASHBOARD_ITEM_SIZE_OUT_OF_RANGE,
        DASHBOARD_ITEM_EXCEEDS_COLUMNS,
        DASHBOARD_PANEL_SETTINGS_INVALID,
        LANGUAGE_OUT_OF_RANGE,
        UI_TOUR_ID_INVALID,
        UI_ALL_FACETS_HIDDEN,
        ALL_FACETS_DISABLED,
        FACET_DISABLED,
        DISCOVERY_COUNTRY_INVALID,
        UI_TOUR_COUNT_OUT_OF_RANGE,
        MUST_RRGGBB_HEX_COLOR,
        UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED,
        TABLE_COLUMN_ORDER_OUT_OF_RANGE,
        TABLE_COLUMN_UNSUPPORTED,
        MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN,
        TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING,
        SESSION_DURATION_OUT_OF_RANGE,
        PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE,
        CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN,
        CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN,
        FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED,
        CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER,
        DEFAULT_MOVIE_AVAILABILITY_INVALID,
        MOVIE_RELEASE_MARKET_INVALID,
        ROOT_FOLDER_PATH_REQUIRED,
        ROOT_REQUIRED,
        MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS,
        VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED,
        SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE,
        SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE,
        SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE,
        SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE,
        SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE,
        SUBTITLE_OCR_BACKLOG_TIME_INVALID,
        SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE,
        SETTING_VALUE_INVALID,
        PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID,
        SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME,
        MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE,
        PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME,
        ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME,
        MEDIA_SETTING_CHANGE_REQUIRED,
        AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE,
        AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST,
        AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED,
        AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY,
        TRUSTED_CERTIFICATE_BUNDLE_INVALID,
        TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS,
        CERTIFICATE_BUNDLE_EMPTY,
        FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK,
        FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE,
        EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID,
        BACKUP_PATH_INVALID,
        FAILED_CREATE_BACKUP_DIRECTORY,
        BACKUP_PATH_NOT_WRITABLE,
        FAILED_REMOVE_BACKUP_PATH_PROBE,
        HISTORY_RETENTION_DAYS_OUT_OF_RANGE,
        IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE,
        ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE,
        ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE,
        ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE,
        STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE,
        CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE,
        RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE,
        QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE,
        QUALITY_PROFILE_ID_REQUIRED,
        QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE,
        DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY,
        VIEW_QUALITY_PROFILES_PERMISSION_DENIED,
        QUALITY_PROFILE_UNKNOWN,
        CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT,
        CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED,
        CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES,
        CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS,
        CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE,
        CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE,
        CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES,
        PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE,
        PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE,
        PROFILE_ID_REQUIRED,
        QUALITY_PROFILE_NOT_FOUND,
        DELAY_PROFILE_ID_REQUIRED,
        DELAY_PROFILE_NOT_FOUND,
        DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID,
        INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID,
        VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED,
        RECYCLE_BIN_RETENTION_OUT_OF_RANGE,
        RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE,
        LIMIT_REQUIRED_OUT_OF_RANGE,
        SOURCE_REQUIRED,
        DEFAULT_LIBRARY_NOT_FOUND,
        LIBRARY_NOT_FOUND,
        LIBRARY_ACCESS_DENIED,
        MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES,
        MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES,
        PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES,
        METADATA_LANGUAGE_INVALID,
        ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY,
        SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES,
        MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY,
        REQUEST_QUALITY_PROFILE_UNKNOWN,
        RECYCLE_BIN_PATH_UNSAFE,
    ];
}

pub mod request_rules {
    /// Rule validation failed.
    pub const RULE_VALIDATION_FAILED: &str = "REQUEST_RULE_RULE_VALIDATION_FAILED";
    /// Sample requester was not found.
    pub const SAMPLE_REQUESTER_NOT_FOUND: &str = "REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND";
    /// Sample library was not found.
    pub const SAMPLE_LIBRARY_NOT_FOUND: &str = "REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND";
    /// Rule failed to compile.
    pub const COMPILE_FAILED: &str = "REQUEST_RULE_COMPILE_FAILED";
    /// Rule evaluation failed.
    pub const RULE_EVALUATION_FAILED: &str = "REQUEST_RULE_RULE_EVALUATION_FAILED";
    /// This rule reads facts about specific people, so saving it needs permission to manage permissions. Ask an administrator to save it, or rewrite the rule without those facts.
    pub const PERSON_TARGETING_PERMISSION_REQUIRED: &str =
        "REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED";
    /// Request rule set was not found.
    pub const SET_NOT_FOUND: &str = "REQUEST_RULE_SET_NOT_FOUND";
    /// A required field is empty.
    pub const FIELD_REQUIRED: &str = "REQUEST_RULE_FIELD_REQUIRED";
    /// A request may carry at most 16 tags.
    pub const TAG_LIMIT_EXCEEDED: &str = "REQUEST_RULE_TAG_LIMIT_EXCEEDED";
    /// Tag must not be empty.
    pub const TAG_REQUIRED: &str = "REQUEST_RULE_TAG_REQUIRED";
    /// A tag may be at most 64 characters long.
    pub const TAG_TOO_LONG: &str = "REQUEST_RULE_TAG_TOO_LONG";
    /// A tag may not start with the reserved prefix 'scryer:'.
    pub const TAG_USES_RESERVED_PREFIX: &str = "REQUEST_RULE_TAG_USES_RESERVED_PREFIX";
    /// A tag contains an unsupported character; use letters, digits, '.', '_', '-', or spaces.
    pub const TAG_CONTAINS_UNSUPPORTED_CHARACTER: &str =
        "REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER";
    /// A lease must be from 1 to 3650 days (ten years), or forever.
    pub const LEASE_OUT_OF_RANGE: &str = "REQUEST_RULE_LEASE_OUT_OF_RANGE";
    /// Library was not found.
    pub const LIBRARY_NOT_FOUND: &str = "REQUEST_RULE_LIBRARY_NOT_FOUND";
    /// Library facet does not match requested media facet.
    pub const LIBRARY_FACET_MISMATCH: &str = "REQUEST_RULE_LIBRARY_FACET_MISMATCH";
    /// Media requests must include SMG external identifiers.
    pub const MEDIA_REQUESTS_INVALID: &str = "REQUEST_RULE_MEDIA_REQUESTS_INVALID";
    /// Media request id is required.
    pub const MEDIA_REQUEST_ID_REQUIRED: &str = "REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED";
    /// Media request was not found.
    pub const MEDIA_REQUEST_NOT_FOUND: &str = "REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND";
    /// You may not read this request's decision.
    pub const DECISION_READ_FORBIDDEN: &str = "REQUEST_RULE_DECISION_READ_FORBIDDEN";
    /// Failed to build the request rules engine.
    pub const ENGINE_BUILD_FAILED: &str = "REQUEST_RULE_ENGINE_BUILD_FAILED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        RULE_VALIDATION_FAILED,
        SAMPLE_REQUESTER_NOT_FOUND,
        SAMPLE_LIBRARY_NOT_FOUND,
        COMPILE_FAILED,
        RULE_EVALUATION_FAILED,
        PERSON_TARGETING_PERMISSION_REQUIRED,
        SET_NOT_FOUND,
        FIELD_REQUIRED,
        TAG_LIMIT_EXCEEDED,
        TAG_REQUIRED,
        TAG_TOO_LONG,
        TAG_USES_RESERVED_PREFIX,
        TAG_CONTAINS_UNSUPPORTED_CHARACTER,
        LEASE_OUT_OF_RANGE,
        LIBRARY_NOT_FOUND,
        LIBRARY_FACET_MISMATCH,
        MEDIA_REQUESTS_INVALID,
        MEDIA_REQUEST_ID_REQUIRED,
        MEDIA_REQUEST_NOT_FOUND,
        DECISION_READ_FORBIDDEN,
        ENGINE_BUILD_FAILED,
    ];
}

pub mod quality {
    /// Score refresh user no longer exists.
    pub const SCORE_REFRESH_USER_NO_LONGER_EXISTS: &str =
        "QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS";
    /// Media file was not found.
    pub const MEDIA_FILE_NOT_FOUND: &str = "QUALITY_MEDIA_FILE_NOT_FOUND";
    /// Media title was not found.
    pub const MEDIA_TITLE_NOT_FOUND: &str = "QUALITY_MEDIA_TITLE_NOT_FOUND";
    /// File score evaluation failed; previous evaluation retained.
    pub const FILE_SCORE_EVALUATION_FAILED: &str = "QUALITY_FILE_SCORE_EVALUATION_FAILED";
    /// File scoring inputs changed; refresh again.
    pub const FILE_SCORING_INPUTS_CHANGED: &str = "QUALITY_FILE_SCORING_INPUTS_CHANGED";
    /// Select between 1 and 1000 files, seasons, or titles.
    pub const SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES: &str =
        "QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES";
    /// Selected file was not found.
    pub const FILE_NOT_FOUND: &str = "QUALITY_FILE_NOT_FOUND";
    /// Selected season was not found.
    pub const SEASON_NOT_FOUND: &str = "QUALITY_SEASON_NOT_FOUND";
    /// Selected title was not found.
    pub const TITLE_NOT_FOUND: &str = "QUALITY_TITLE_NOT_FOUND";
    /// Score refresh queue is full.
    pub const SCORE_REFRESH_QUEUE_FULL: &str = "QUALITY_SCORE_REFRESH_QUEUE_FULL";
    /// Score refresh belongs to another user.
    pub const SCORE_REFRESH_BELONGS_ANOTHER_USER: &str =
        "QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        SCORE_REFRESH_USER_NO_LONGER_EXISTS,
        MEDIA_FILE_NOT_FOUND,
        MEDIA_TITLE_NOT_FOUND,
        FILE_SCORE_EVALUATION_FAILED,
        FILE_SCORING_INPUTS_CHANGED,
        SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES,
        FILE_NOT_FOUND,
        SEASON_NOT_FOUND,
        TITLE_NOT_FOUND,
        SCORE_REFRESH_QUEUE_FULL,
        SCORE_REFRESH_BELONGS_ANOTHER_USER,
    ];
}

pub mod lists {
    /// List owner was not found.
    pub const OWNER_NOT_FOUND: &str = "LIST_OWNER_NOT_FOUND";
    /// List owner is disabled.
    pub const OWNER_DISABLED: &str = "LIST_OWNER_DISABLED";
    /// Title was not found.
    pub const TITLE_NOT_FOUND: &str = "LIST_TITLE_NOT_FOUND";
    /// List provider was not found.
    pub const PROVIDER_NOT_FOUND: &str = "LIST_PROVIDER_NOT_FOUND";
    /// List subscription was not found.
    pub const SUBSCRIPTION_NOT_FOUND: &str = "LIST_SUBSCRIPTION_NOT_FOUND";
    /// List exclusion was not found.
    pub const EXCLUSION_NOT_FOUND: &str = "LIST_EXCLUSION_NOT_FOUND";
    /// User was not found.
    pub const USER_NOT_FOUND: &str = "LIST_USER_NOT_FOUND";
    /// List subscription changed was not found.
    pub const SUBSCRIPTION_CHANGED_NOT_FOUND: &str = "LIST_SUBSCRIPTION_CHANGED_NOT_FOUND";
    /// Add and search need title management permission.
    pub const ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION: &str =
        "LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION";
    /// Departure changes need title management permission.
    pub const DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION: &str =
        "LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION";
    /// List account was not found.
    pub const ACCOUNT_NOT_FOUND: &str = "LIST_ACCOUNT_NOT_FOUND";
    /// List account link was not found.
    pub const ACCOUNT_LINK_NOT_FOUND: &str = "LIST_ACCOUNT_LINK_NOT_FOUND";
    /// Could not start account link.
    pub const COULD_NOT_START_ACCOUNT_LINK: &str = "LIST_COULD_NOT_START_ACCOUNT_LINK";
    /// Account is disabled.
    pub const ACCOUNT_DISABLED: &str = "LIST_ACCOUNT_DISABLED";
    /// Personal lists are not allowed for this member.
    pub const PERSONAL_LISTS_NOT_ALLOWED_MEMBER: &str = "LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER";
    /// The list provider asked for fewer requests.
    pub const SOURCE_RATE_LIMITED: &str = "LIST_SOURCE_RATE_LIMITED";
    /// The list provider could not be reached.
    pub const SOURCE_UNAVAILABLE: &str = "LIST_SOURCE_UNAVAILABLE";
    /// The provider did not return a readable list.
    pub const SOURCE_FAILED: &str = "LIST_SOURCE_FAILED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        SOURCE_RATE_LIMITED,
        SOURCE_UNAVAILABLE,
        SOURCE_FAILED,
        OWNER_NOT_FOUND,
        OWNER_DISABLED,
        TITLE_NOT_FOUND,
        PROVIDER_NOT_FOUND,
        SUBSCRIPTION_NOT_FOUND,
        EXCLUSION_NOT_FOUND,
        USER_NOT_FOUND,
        SUBSCRIPTION_CHANGED_NOT_FOUND,
        ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION,
        DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION,
        ACCOUNT_NOT_FOUND,
        ACCOUNT_LINK_NOT_FOUND,
        COULD_NOT_START_ACCOUNT_LINK,
        ACCOUNT_DISABLED,
        PERSONAL_LISTS_NOT_ALLOWED_MEMBER,
    ];
}

pub mod media_servers {
    /// Media server base URL is required.
    pub const BASE_URL_REQUIRED: &str = "MEDIA_SERVER_BASE_URL_REQUIRED";
    /// Media server base URL must be an HTTP or HTTPS URL.
    pub const BASE_URL_INVALID: &str = "MEDIA_SERVER_BASE_URL_INVALID";
    /// Media server base URL must not include a query or fragment.
    pub const BASE_URL_QUERY_OR_FRAGMENT: &str = "MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT";
    /// Media server external URL must be an HTTP or HTTPS URL.
    pub const EXTERNAL_URL_INVALID: &str = "MEDIA_SERVER_EXTERNAL_URL_INVALID";
    /// Media server external URL must not include credentials.
    pub const EXTERNAL_URL_CREDENTIALS_FORBIDDEN: &str =
        "MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN";
    /// Media server external URL must not include a query or fragment.
    pub const EXTERNAL_URL_QUERY_OR_FRAGMENT: &str = "MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT";
    /// Media server path mappings must have unique source paths.
    pub const PATH_MAPPINGS_INVALID: &str = "MEDIA_SERVER_PATH_MAPPINGS_INVALID";
    /// The Silo API address is not an HTTP or HTTPS URL without credentials,
    /// query or fragment.
    pub const SILO_API_URL_INVALID: &str = "MEDIA_SERVER_SILO_API_URL_INVALID";
    /// The Silo API address did not answer as Silo's native v2 API.
    pub const SILO_NOT_DETECTED: &str = "MEDIA_SERVER_SILO_NOT_DETECTED";
    /// Plex did not return any accessible servers for that account.
    pub const PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT: &str =
        "MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT";
    /// The selected Plex server was not returned by Plex discovery.
    pub const SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY: &str =
        "MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY";
    /// Select a Plex server before saving this connection.
    pub const SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION: &str =
        "MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION";
    /// Sign in with Plex before selecting a Plex server.
    pub const SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER: &str =
        "MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER";
    /// Media server connection id is required.
    pub const CONNECTION_ID_REQUIRED: &str = "MEDIA_SERVER_CONNECTION_ID_REQUIRED";
    /// Media server connection was not found.
    pub const CONNECTION_NOT_FOUND: &str = "MEDIA_SERVER_CONNECTION_NOT_FOUND";
    /// Cannot change provider for a connection with linked accounts.
    pub const CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS: &str =
        "MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS";
    /// An enabled Emby connection must retain a verified API key.
    pub const ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY: &str =
        "MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY";
    /// Changing an Emby server URL requires a stored API key.
    pub const CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY: &str =
        "MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY";
    /// Emby Connect login requires a verified server identity.
    pub const EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY: &str =
        "MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY";
    /// Media server connection is referenced by linked accounts; disable it instead.
    pub const CONNECTION_REFERENCED_LINKED_ACCOUNTS: &str =
        "MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS";
    /// Media server connection is referenced by notification channels; disable it instead.
    pub const CONNECTION_REFERENCED_NOTIFICATION_CHANNELS: &str =
        "MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS";
    /// Emby connection test requires a saved integration API key.
    pub const EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY: &str =
        "MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY";
    /// Discover and select a Plex server before enabling login, linking, or auto-add.
    pub const DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD: &str =
        "MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD";
    /// Sign in with Plex to test this connection.
    pub const SIGN_PLEX_TEST_CONNECTION: &str = "MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION";
    /// Plex account does not have access to the selected server.
    pub const PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER: &str =
        "MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER";
    /// Emby connection requires a verified integration API key.
    pub const EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY: &str =
        "MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY";
    /// Emby server identity does not match the saved connection.
    pub const EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION: &str =
        "MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION";
    /// Episode was not found.
    pub const EPISODE_NOT_FOUND: &str = "MEDIA_SERVER_EPISODE_NOT_FOUND";
    /// Jellyfin user listing requires a Jellyfin connection.
    pub const JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION: &str =
        "MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION";
    /// Jellyfin user listing requires a saved API key; save an API key to load Jellyfin users.
    pub const JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY: &str =
        "MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY";
    /// Choose either a Jellyfin API key or Jellyfin admin login credentials, not both.
    pub const CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH: &str =
        "MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH";
    /// Both Jellyfin admin username and password are required.
    pub const BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED: &str =
        "MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED";
    /// Emby Connect test requires an Emby connection.
    pub const EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION: &str =
        "MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION";
    /// Emby Connect sign-in is disabled for this connection.
    pub const EMBY_CONNECT_SIGN_DISABLED_CONNECTION: &str =
        "MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION";
    /// Emby connection has no verified server identity.
    pub const EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY: &str =
        "MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY";
    /// Emby user listing requires an Emby connection.
    pub const EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION: &str =
        "MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION";
    /// Emby user listing requires a saved integration API key.
    pub const EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY: &str =
        "MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY";
    /// Choosing an account from the server's list needs a Jellyfin or Emby
    /// connection; Plex accounts are linked by signing in with Plex.
    pub const ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION: &str =
        "MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION";
    /// Emby avatar was not found.
    pub const EMBY_AVATAR_NOT_FOUND: &str = "MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND";
    /// Local Emby setup does not accept Emby Connect credentials.
    pub const LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS: &str =
        "MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS";
    /// Choose either an Emby API key or local administrator credentials, not both.
    pub const CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH: &str =
        "MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH";
    /// Emby API key is required.
    pub const EMBY_API_KEY_REQUIRED: &str = "MEDIA_SERVER_EMBY_API_KEY_REQUIRED";
    /// Both Emby administrator username and password are required.
    pub const BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED: &str =
        "MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED";
    /// Emby Connect setup does not accept a pasted API key or local administrator credentials.
    pub const EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN: &str =
        "MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN";
    /// Emby Connect username or email is required.
    pub const EMBY_CONNECT_USERNAME_EMAIL_REQUIRED: &str =
        "MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED";
    /// Emby Connect password is required.
    pub const EMBY_CONNECT_PASSWORD_REQUIRED: &str = "MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED";
    /// Select an Emby Connect server.
    pub const SELECT_EMBY_CONNECT_SERVER: &str = "MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER";
    /// Selected Emby Connect server identity does not match the reachable server.
    pub const SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER: &str =
        "MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        BASE_URL_REQUIRED,
        BASE_URL_INVALID,
        BASE_URL_QUERY_OR_FRAGMENT,
        EXTERNAL_URL_INVALID,
        EXTERNAL_URL_CREDENTIALS_FORBIDDEN,
        EXTERNAL_URL_QUERY_OR_FRAGMENT,
        PATH_MAPPINGS_INVALID,
        SILO_API_URL_INVALID,
        SILO_NOT_DETECTED,
        PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT,
        SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY,
        SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION,
        SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER,
        CONNECTION_ID_REQUIRED,
        CONNECTION_NOT_FOUND,
        CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS,
        ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY,
        CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY,
        EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY,
        CONNECTION_REFERENCED_LINKED_ACCOUNTS,
        CONNECTION_REFERENCED_NOTIFICATION_CHANNELS,
        EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY,
        DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD,
        SIGN_PLEX_TEST_CONNECTION,
        PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER,
        EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY,
        EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION,
        EPISODE_NOT_FOUND,
        JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION,
        JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY,
        CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH,
        BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED,
        EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION,
        EMBY_CONNECT_SIGN_DISABLED_CONNECTION,
        EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY,
        EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION,
        EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY,
        ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION,
        EMBY_AVATAR_NOT_FOUND,
        LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS,
        CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH,
        EMBY_API_KEY_REQUIRED,
        BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED,
        EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN,
        EMBY_CONNECT_USERNAME_EMAIL_REQUIRED,
        EMBY_CONNECT_PASSWORD_REQUIRED,
        SELECT_EMBY_CONNECT_SERVER,
        SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER,
    ];
}

pub mod indexer_caps {
    /// Capability discovery failed; the previous snapshot remains usable.
    pub const REFRESH_FAILED: &str = "INDEXER_CAPS_REFRESH_FAILED";
    /// Discovery did not provide a usable replacement for missing or stale caps.
    pub const REFRESH_DEFERRED: &str = "INDEXER_CAPS_REFRESH_DEFERRED";
    /// Every reason owned by capability resolution.
    pub const ALL: &[&str] = &[REFRESH_FAILED, REFRESH_DEFERRED];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("INDEXER_CAPS_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Why an interactive search did not wait for an indexer's query budget.
pub mod indexer_query_budget {
    /// The indexer's next request slot lay beyond the longest wait an
    /// interactive search allows, so nothing was sent to it.
    pub const NOT_SEARCHED: &str = "INDEXER_QUERY_BUDGET_NOT_SEARCHED";
    /// Some of the indexer's requests were sent; the next slot for the rest
    /// lay beyond the longest wait an interactive search allows.
    pub const PARTLY_SEARCHED: &str = "INDEXER_QUERY_BUDGET_PARTLY_SEARCHED";
    /// Every reason owned by interactive query-budget pacing.
    pub const ALL: &[&str] = &[NOT_SEARCHED, PARTLY_SEARCHED];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("INDEXER_QUERY_BUDGET_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

pub mod indexer_monthly_quota {
    /// The configured local monthly request limit has been reached.
    pub const REQUEST_LIMIT_REACHED: &str = "INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED";
    /// The configured local monthly grab limit has been reached.
    pub const GRAB_LIMIT_REACHED: &str = "INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED";
    /// Durable monthly usage could not be checked or recorded.
    pub const ACCOUNTING_UNAVAILABLE: &str = "INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE";
    /// A configured monthly request or grab limit is outside the supported range.
    pub const CONFIGURATION_INVALID: &str = "INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID";
    /// Every reason owned by local indexer monthly quota admission.
    pub const ALL: &[&str] = &[
        REQUEST_LIMIT_REACHED,
        GRAB_LIMIT_REACHED,
        ACCOUNTING_UNAVAILABLE,
        CONFIGURATION_INVALID,
    ];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("INDEXER_MONTHLY_QUOTA_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Local per-indexer daily limits, counted over the UTC calendar day beside the
/// monthly ones.
pub mod indexer_daily_quota {
    /// The configured local daily request limit has been reached.
    pub const REQUEST_LIMIT_REACHED: &str = "INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED";
    /// The configured local daily grab limit has been reached.
    pub const GRAB_LIMIT_REACHED: &str = "INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED";
    /// Durable daily usage could not be checked or recorded for an indexer that
    /// has only daily limits.
    pub const ACCOUNTING_UNAVAILABLE: &str = "INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE";
    /// A configured daily request or grab limit is outside the supported range.
    pub const CONFIGURATION_INVALID: &str = "INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID";
    /// Every reason owned by local indexer daily quota admission.
    pub const ALL: &[&str] = &[
        REQUEST_LIMIT_REACHED,
        GRAB_LIMIT_REACHED,
        ACCOUNTING_UNAVAILABLE,
        CONFIGURATION_INVALID,
    ];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL
                .iter()
                .chain(super::super::indexer_monthly_quota::ALL)
            {
                assert!(
                    reason.starts_with("INDEXER_DAILY_QUOTA_")
                        || reason.starts_with("INDEXER_MONTHLY_QUOTA_")
                );
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Why a title search removed an indexer's releases before scoring them.
pub mod release_search {
    /// No enabled download client accepts Usenet releases (NZB files or links).
    pub const NO_USENET_CLIENT: &str = "RELEASE_SEARCH_NO_USENET_CLIENT";
    /// No enabled download client accepts torrent releases (torrent files or magnets).
    pub const NO_TORRENT_CLIENT: &str = "RELEASE_SEARCH_NO_TORRENT_CLIENT";
    /// No enabled download client accepts direct HTTP downloads.
    pub const NO_HTTP_CLIENT: &str = "RELEASE_SEARCH_NO_HTTP_CLIENT";
    /// No loaded download client accepts Usenet releases, and an enabled
    /// client's plugin is blocked or uninstalled.
    pub const USENET_CLIENT_PLUGIN_UNAVAILABLE: &str =
        "RELEASE_SEARCH_USENET_CLIENT_PLUGIN_UNAVAILABLE";
    /// No loaded download client accepts torrent releases, and an enabled
    /// client's plugin is blocked or uninstalled.
    pub const TORRENT_CLIENT_PLUGIN_UNAVAILABLE: &str =
        "RELEASE_SEARCH_TORRENT_CLIENT_PLUGIN_UNAVAILABLE";
    /// No loaded download client accepts direct HTTP downloads, and an
    /// enabled client's plugin is blocked or uninstalled.
    pub const HTTP_CLIENT_PLUGIN_UNAVAILABLE: &str =
        "RELEASE_SEARCH_HTTP_CLIENT_PLUGIN_UNAVAILABLE";
    /// An automatic search set a release aside because its indexer has used
    /// its whole grab allowance.
    pub const INDEXER_GRAB_QUOTA_EXHAUSTED: &str = "RELEASE_SEARCH_INDEXER_GRAB_QUOTA_EXHAUSTED";
    /// Every reason a title search reports for removed releases.
    pub const ALL: &[&str] = &[
        NO_USENET_CLIENT,
        NO_TORRENT_CLIENT,
        NO_HTTP_CLIENT,
        USENET_CLIENT_PLUGIN_UNAVAILABLE,
        TORRENT_CLIENT_PLUGIN_UNAVAILABLE,
        HTTP_CLIENT_PLUGIN_UNAVAILABLE,
        INDEXER_GRAB_QUOTA_EXHAUSTED,
    ];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("RELEASE_SEARCH_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

pub mod integration {
    /// Indexer provider is unavailable.
    pub const INDEXER_PROVIDER_UNAVAILABLE: &str =
        crate::IntegrationReason::IndexerProviderUnavailable.code();
    /// Plugin returned invalid config fields.
    pub const PLUGIN_RETURNED_INVALID_CONFIG_FIELDS: &str =
        crate::IntegrationReason::PluginReturnedInvalidConfigFields.code();
    /// Indexer settings changed during validation; reload and test again.
    pub const INDEXER_SETTINGS_CHANGED_DURING_VALIDATION: &str =
        crate::IntegrationReason::IndexerSettingsChangedDuringValidation.code();
    /// No indexer management client is available for this provider type.
    pub const NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE: &str =
        crate::IntegrationReason::NoIndexerManagementClientAvailableProviderType.code();
    /// No indexer provider is available for this provider type.
    pub const NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE: &str =
        crate::IntegrationReason::NoIndexerProviderAvailableProviderType.code();
    /// Indexer connection test did not return a valid Newznab caps document.
    pub const INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT: &str =
        crate::IntegrationReason::IndexerConnectionTestDidNotReturnValidNewznabCapsDocument.code();
    /// API key appears to be a masked placeholder — enter the real key.
    pub const API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY: &str =
        crate::IntegrationReason::ApiKeyAppearsMaskedPlaceholderEnterRealKey.code();
    /// Proxy configuration was not found.
    pub const PROXY_CONFIGURATION_NOT_FOUND: &str =
        crate::IntegrationReason::ProxyConfigurationNotFound.code();
    /// Proxy is disabled for this indexer.
    pub const PROXY_DISABLED_INDEXER: &str = crate::IntegrationReason::ProxyDisabledIndexer.code();
    /// Prowlarr indexers cannot use challenge solvers; Prowlarr owns challenge handling.
    pub const PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS: &str =
        crate::IntegrationReason::ProwlarrIndexersCannotUseChallengeSolvers.code();
    /// This provider type does not support managed child sync.
    pub const PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC: &str =
        crate::IntegrationReason::ProviderTypeDoesNotSupportManagedChildSync.code();
    /// Indexer connection test failed.
    pub const INDEXER_CONNECTION_TEST_FAILED: &str =
        crate::IntegrationReason::IndexerConnectionTestFailed.code();
    /// A built-in download client's connection test failed in a way the client did not classify.
    pub const DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED: &str =
        crate::IntegrationReason::DownloadClientConnectionTestFailed.code();
    /// A folder named in a download client's settings, which its plugin needs
    /// to reach, is not an absolute path to a folder Scryer can open. The
    /// refusal names the setting and the folder as facts.
    pub const DOWNLOAD_CLIENT_FOLDER_UNREACHABLE: &str =
        crate::IntegrationReason::DownloadClientFolderUnreachable.code();
    /// A folder a download client's plugin may only read lies inside a folder
    /// of the same client it may write, so it would be writable after all.
    /// The refusal names the read-only setting and its folder as facts.
    pub const DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE: &str =
        crate::IntegrationReason::DownloadClientReadOnlyFolderInsideWritable.code();
    /// Base URL must use http or https.
    pub const BASE_URL_INVALID: &str = crate::IntegrationReason::BaseUrlInvalid.code();
    /// Base URL must include a host.
    pub const BASE_URL_HOST_REQUIRED: &str = crate::IntegrationReason::BaseUrlHostRequired.code();
    /// Base URL must not include embedded credentials.
    pub const BASE_URL_CREDENTIALS_FORBIDDEN: &str =
        crate::IntegrationReason::BaseUrlCredentialsForbidden.code();
    /// Download submission was not found.
    pub const DOWNLOAD_SUBMISSION_NOT_FOUND: &str =
        crate::IntegrationReason::DownloadSubmissionNotFound.code();
    /// This download client does not support password retries.
    pub const DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES: &str =
        crate::IntegrationReason::DownloadClientDoesNotSupportPasswordRetries.code();
    /// Password retry requires an exact download client.
    pub const PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT: &str =
        crate::IntegrationReason::PasswordRetryRequiresExactDownloadClient.code();
    /// Download is no longer available for manual import.
    pub const DOWNLOAD_UNAVAILABLE: &str = crate::IntegrationReason::DownloadUnavailable.code();
    /// Seeding profile id is required.
    pub const SEEDING_PROFILE_ID_REQUIRED: &str =
        crate::IntegrationReason::SeedingProfileIdRequired.code();
    /// At least one seeding profile field must be provided.
    pub const SEEDING_PROFILE_FIELD_REQUIRED: &str =
        crate::IntegrationReason::SeedingProfileFieldRequired.code();
    /// Seeding profile was not found.
    pub const SEEDING_PROFILE_NOT_FOUND: &str =
        crate::IntegrationReason::SeedingProfileNotFound.code();
    /// The seeding profile is still assigned to an indexer or download client.
    pub const SEEDING_PROFILE_STILL_ASSIGNED: &str =
        crate::IntegrationReason::SeedingProfileStillAssigned.code();
    /// Indexer id is required.
    pub const INDEXER_ID_REQUIRED: &str = crate::IntegrationReason::IndexerIdRequired.code();
    /// Indexer config was not found.
    pub const INDEXER_CONFIG_NOT_FOUND: &str =
        crate::IntegrationReason::IndexerConfigNotFound.code();
    /// Prowlarr management parents cannot be assigned a seeding profile.
    pub const PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE: &str =
        crate::IntegrationReason::ProwlarrManagementParentsCannotAssignedSeedingProfile.code();
    /// The indexer provider does not declare a supported protocol family.
    pub const INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY: &str =
        crate::IntegrationReason::IndexerProviderDoesNotDeclareSupportedProtocolFamily.code();
    /// This indexer does not support torrents, so a seeding profile cannot be assigned to it.
    pub const INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED: &str =
        crate::IntegrationReason::IndexerDoesNotSupportTorrentsSoSeedingProfileCannotAssigned
            .code();
    /// Minimum seeders floor cannot be negative.
    pub const MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE: &str =
        crate::IntegrationReason::MinimumSeedersFloorCannotNegative.code();
    /// You do not have access to this library.
    pub const LIBRARY_ACCESS_DENIED: &str = crate::IntegrationReason::LibraryAccessDenied.code();
    /// Client type is required.
    pub const CLIENT_TYPE_REQUIRED: &str = crate::IntegrationReason::ClientTypeRequired.code();
    /// This download client type is not supported.
    pub const DOWNLOAD_CLIENT_TYPE_UNSUPPORTED: &str =
        crate::IntegrationReason::DownloadClientTypeUnsupported.code();
    /// You do not have permission to perform this action.
    pub const ACTION_PERMISSION_DENIED: &str =
        crate::IntegrationReason::ActionPermissionDenied.code();
    /// Client id is required.
    pub const CLIENT_ID_REQUIRED: &str = crate::IntegrationReason::ClientIdRequired.code();
    /// Proxy config id is required.
    pub const PROXY_CONFIG_ID_REQUIRED: &str =
        crate::IntegrationReason::ProxyConfigIdRequired.code();
    /// Proxy is disabled for this download client.
    pub const PROXY_DISABLED_DOWNLOAD_CLIENT: &str =
        crate::IntegrationReason::ProxyDisabledDownloadClient.code();
    /// Download client name is required.
    pub const DOWNLOAD_CLIENT_NAME_REQUIRED: &str =
        crate::IntegrationReason::DownloadClientNameRequired.code();
    /// At least one download client field must be provided.
    pub const DOWNLOAD_CLIENT_FIELD_REQUIRED: &str =
        crate::IntegrationReason::DownloadClientFieldRequired.code();
    /// Client name cannot be empty.
    pub const CLIENT_NAME_REQUIRED: &str = crate::IntegrationReason::ClientNameRequired.code();
    /// Download client config was not found.
    pub const DOWNLOAD_CLIENT_CONFIG_NOT_FOUND: &str =
        crate::IntegrationReason::DownloadClientConfigNotFound.code();
    /// Manual import selection is unavailable; reopen the import dialog.
    pub const MANUAL_IMPORT_SELECTION_UNAVAILABLE: &str =
        crate::IntegrationReason::ManualImportSelectionUnavailable.code();
    /// Manual import selection title is unavailable.
    pub const MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE: &str =
        crate::IntegrationReason::ManualImportSelectionTitleUnavailable.code();
    /// Manual import title does not match the Scryer submission that grabbed this download.
    pub const MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD: &str =
        crate::IntegrationReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload
            .code();
    /// Manual import files are no longer available.
    pub const MANUAL_IMPORT_FILES_UNAVAILABLE: &str =
        crate::IntegrationReason::ManualImportFilesUnavailable.code();
    /// Manual import selection changed; reopen the import dialog.
    pub const MANUAL_IMPORT_SELECTION_CHANGED: &str =
        crate::IntegrationReason::ManualImportSelectionChanged.code();
    /// Another manual import of the same download is queued or runs with other choices, so this one was not queued.
    pub const MANUAL_IMPORT_OTHER_PICK_QUEUED: &str =
        crate::IntegrationReason::ManualImportOtherPickQueued.code();
    /// Manual import candidate is unavailable.
    pub const MANUAL_IMPORT_CANDIDATE_UNAVAILABLE: &str =
        crate::IntegrationReason::ManualImportCandidateUnavailable.code();
    /// Download client item id is required.
    pub const DOWNLOAD_CLIENT_ITEM_ID_REQUIRED: &str =
        crate::IntegrationReason::DownloadClientItemIdRequired.code();
    /// This download is not in a state that can be imported by hand right now.
    pub const DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW: &str =
        crate::IntegrationReason::DownloadNotStateImportedHandRightNow.code();
    /// Stored proxy protocol does not match its provider.
    pub const STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER: &str =
        crate::IntegrationReason::StoredProxyProtocolDoesNotMatchProvider.code();
    /// At least one proxy field must be provided.
    pub const PROXY_FIELD_REQUIRED: &str = crate::IntegrationReason::ProxyFieldRequired.code();
    /// Proxy config was not found.
    pub const PROXY_CONFIG_NOT_FOUND: &str = crate::IntegrationReason::ProxyConfigNotFound.code();
    /// The proxy is assigned to enabled indexers.
    pub const PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S: &str =
        crate::IntegrationReason::ProxyConfigAssignedEnabledIndexerS.code();
    /// The proxy is assigned to enabled download clients.
    pub const PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S: &str =
        crate::IntegrationReason::ProxyConfigAssignedEnabledDownloadClientS.code();
    /// Proxy config is assigned to one or more indexers.
    pub const PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS: &str =
        crate::IntegrationReason::ProxyConfigAssignedOneMoreIndexers.code();
    /// Proxy config is assigned to one or more download clients.
    pub const PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS: &str =
        crate::IntegrationReason::ProxyConfigAssignedOneMoreDownloadClients.code();
    /// A solver's reach-through names another challenge solver; only a
    /// transport proxy or tunnel can carry a solver's traffic.
    pub const PROXY_REACH_THROUGH_IS_SOLVER: &str =
        crate::IntegrationReason::ProxyReachThroughIsSolver.code();
    /// A solver's reach-through names the solver itself.
    pub const PROXY_REACH_THROUGH_SELF: &str =
        crate::IntegrationReason::ProxyReachThroughSelf.code();
    /// A solver's reach-through names a proxy config that does not exist.
    pub const PROXY_REACH_THROUGH_NOT_FOUND: &str =
        crate::IntegrationReason::ProxyReachThroughNotFound.code();
    /// A solver's reach-through names a disabled proxy config.
    pub const PROXY_REACH_THROUGH_DISABLED: &str =
        crate::IntegrationReason::ProxyReachThroughDisabled.code();
    /// A reach-through was set on a proxy config that is not a challenge solver.
    pub const PROXY_REACH_THROUGH_REQUIRES_SOLVER: &str =
        crate::IntegrationReason::ProxyReachThroughRequiresSolver.code();
    /// The proxy config is how one or more challenge solvers are reached, so
    /// it cannot be deleted, or disabled while any of them is enabled.
    pub const PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS: &str =
        crate::IntegrationReason::ProxyConfigReachedThroughBySolvers.code();
    /// Fact on `PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS`: how many solvers
    /// stand in the way.
    pub const PROXY_REACHED_THROUGH_SOLVER_COUNT_FACT: &str = "solverCount";
    /// The proxy config is how one or more SSH transcode hosts are reached, so
    /// it cannot be deleted.
    pub const PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS: &str =
        crate::IntegrationReason::ProxyConfigUsedByTranscodeSshHosts.code();
    /// The proxy config is how one or more enabled SSH transcode hosts are
    /// reached, so it cannot be disabled.
    pub const PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS: &str =
        crate::IntegrationReason::ProxyConfigUsedByEnabledTranscodeSshHosts.code();
    /// Fact on the SSH transcode host guards: the name of the first such host.
    pub const TRANSCODE_SSH_HOST_NAME_FACT: &str = "hostName";
    /// Fact on the SSH transcode host guards: how many such hosts there are.
    pub const TRANSCODE_SSH_HOST_COUNT_FACT: &str = "hostCount";
    /// Only SSH tunnel proxies pin a host key.
    pub const ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY: &str =
        crate::IntegrationReason::OnlySshTunnelProxiesPinHostKey.code();
    /// WireGuard tunnels have no host key to reset.
    pub const WIREGUARD_TUNNELS_NO_HOST_KEY_RESET: &str =
        crate::IntegrationReason::WireguardTunnelsNoHostKeyReset.code();
    /// Enable this proxy before testing its outbound route.
    pub const ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE: &str =
        crate::IntegrationReason::EnableProxyBeforeTestingOutboundRoute.code();
    /// Assign an indexer to test HTTP/3 CONNECT through its destination.
    pub const ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION: &str =
        crate::IntegrationReason::AssignIndexerTestHttp3ConnectThroughDestination.code();
    /// Test URL must use HTTP or HTTPS and contain no credentials.
    pub const TEST_URL_INVALID: &str = crate::IntegrationReason::TestUrlInvalid.code();
    /// Proxy name is required.
    pub const PROXY_NAME_REQUIRED: &str = crate::IntegrationReason::ProxyNameRequired.code();
    /// Proxy base URL is required.
    pub const PROXY_BASE_URL_REQUIRED: &str = crate::IntegrationReason::ProxyBaseUrlRequired.code();
    /// Proxy base URL must include a port.
    pub const PROXY_BASE_URL_INVALID: &str = crate::IntegrationReason::ProxyBaseUrlInvalid.code();
    /// Proxy base URL must include a host.
    pub const PROXY_BASE_URL_HOST_REQUIRED: &str =
        crate::IntegrationReason::ProxyBaseUrlHostRequired.code();
    /// Proxy base URL must not embed credentials; use the username and password fields.
    pub const PROXY_URL_CREDENTIALS_FORBIDDEN: &str =
        crate::IntegrationReason::ProxyUrlCredentialsForbidden.code();
    /// HTTP/3 CONNECT endpoint must be https://host[:port] without a path, query or fragment.
    pub const HTTP_3_CONNECT_ENDPOINT_INVALID: &str =
        crate::IntegrationReason::Http3ConnectEndpointInvalid.code();
    /// HTTP/3 CONNECT requires an https endpoint.
    pub const HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT: &str =
        crate::IntegrationReason::Http3ConnectRequiresHttpsEndpoint.code();
    /// SSH tunnel base URL must use ssh.
    pub const SSH_TUNNEL_BASE_URL_INVALID: &str =
        crate::IntegrationReason::SshTunnelBaseUrlInvalid.code();
    /// WireGuard base URL must use wireguard.
    pub const WIREGUARD_BASE_URL_INVALID: &str =
        crate::IntegrationReason::WireguardBaseUrlInvalid.code();
    /// HTTP proxy base URL must use http or https.
    pub const HTTP_PROXY_BASE_URL_INVALID: &str =
        crate::IntegrationReason::HttpProxyBaseUrlInvalid.code();
    /// SOCKS4 proxy base URL must use socks4 or socks4a.
    pub const SOCKS4_PROXY_BASE_URL_INVALID: &str =
        crate::IntegrationReason::Socks4ProxyBaseUrlInvalid.code();
    /// SOCKS5 proxy base URL must use socks5 or socks5h.
    pub const SOCKS5_PROXY_BASE_URL_INVALID: &str =
        crate::IntegrationReason::Socks5ProxyBaseUrlInvalid.code();
    /// Proxies of this type do not use a challenge-solver protocol.
    pub const PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL: &str =
        crate::IntegrationReason::ProxiesDoNotUseChallengeSolverProtocol.code();
    /// Challenge-solver proxies do not accept a username or password.
    pub const CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD: &str =
        crate::IntegrationReason::ChallengeSolverProxiesDoNotAcceptUsernamePassword.code();
    /// SOCKS4 proxies do not carry credentials; use SOCKS5 for an authenticated proxy.
    pub const SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS: &str =
        crate::IntegrationReason::Socks4ProxiesDoNotCarryCredentials.code();
    /// Proxy password requires a username.
    pub const PROXY_PASSWORD_REQUIRES_USERNAME: &str =
        crate::IntegrationReason::ProxyPasswordRequiresUsername.code();
    /// Private key must be a PEM block beginning with -----BEGIN and ending with -----.
    pub const PRIVATE_KEY_INVALID: &str = crate::IntegrationReason::PrivateKeyInvalid.code();
    /// Only WireGuard tunnels take a peer public key, preshared key, tunnel addresses, DNS servers, MTU or keepalive.
    pub const WIREGUARD_FIELDS_WRONG_TUNNEL_KIND: &str =
        crate::IntegrationReason::WireguardFieldsWrongTunnelKind.code();
    /// Only SSH tunnels take a private key passphrase.
    pub const ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE: &str =
        crate::IntegrationReason::OnlySshTunnelsTakePrivateKeyPassphrase.code();
    /// Only tunnels take a private key.
    pub const ONLY_TUNNELS_TAKE_PRIVATE_KEY: &str =
        crate::IntegrationReason::OnlyTunnelsTakePrivateKey.code();
    /// SSH tunnels require a username.
    pub const SSH_TUNNELS_REQUIRE_USERNAME: &str =
        crate::IntegrationReason::SshTunnelsRequireUsername.code();
    /// SSH tunnels do not accept passwords; use an Ed25519 or ML-DSA private key.
    pub const SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS: &str =
        crate::IntegrationReason::SshTunnelsDoNotAcceptPasswords.code();
    /// SSH tunnels require a private key, Ed25519 or ML-DSA. The name predates
    /// ML-DSA and stays, as the code is released.
    pub const SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY: &str =
        crate::IntegrationReason::SshTunnelsRequireEd25519PrivateKey.code();
    /// WireGuard tunnels authenticate with keys, not a username or password.
    pub const WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD: &str =
        crate::IntegrationReason::WireguardTunnelsAuthenticateKeysNotUsernamePassword.code();
    /// WireGuard tunnels require a private key; WireGuard keys are 32 bytes of base64, exactly as `wg genkey` prints them (44 characters ending in `=`).
    pub const WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY: &str =
        crate::IntegrationReason::WireguardTunnelsRequirePrivateKey.code();
    /// WireGuard tunnels require the peer's public key from the `[Peer]` section.
    pub const WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION: &str =
        crate::IntegrationReason::WireguardTunnelsRequirePeerSPublicKeyPeerSection.code();
    /// WireGuard tunnels require at least one interface address; copy the `Address` line from the WireGuard configuration (for example `10.6.0.2/32`).
    pub const WIREGUARD_ADDRESS_REQUIRED: &str =
        crate::IntegrationReason::WireguardAddressRequired.code();
    /// A DNS entry is not a DNS server address; the `DNS` line takes IP addresses.
    pub const NOT_DNS_SERVER_ADDRESS: &str = crate::IntegrationReason::NotDnsServerAddress.code();
    /// The tunnel MTU is outside the allowed range.
    pub const TUNNEL_MTU_OUT_OF_RANGE: &str = crate::IntegrationReason::TunnelMtuOutOfRange.code();
    /// Socks5h:// and socks4a:// resolve names at the proxy; use socks5:// or socks4:// to resolve them locally.
    pub const SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY: &str =
        crate::IntegrationReason::Socks5hSocks4aResolveNamesProxy.code();
    /// Remote DNS applies only to SOCKS proxies.
    pub const REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES: &str =
        crate::IntegrationReason::RemoteDnsAppliesOnlySocksProxies.code();
    /// Proxy timeout must be between 1 and 120 seconds.
    pub const PROXY_TIMEOUT_OUT_OF_RANGE: &str =
        crate::IntegrationReason::ProxyTimeoutOutOfRange.code();
    /// The download is already resolved; nothing to ignore.
    pub const DOWNLOAD_ALREADY_RESOLVED: &str =
        crate::IntegrationReason::DownloadAlreadyResolved.code();
    /// Manual failure cleanup requires verified grab history for this download.
    pub const DOWNLOAD_NOT_GRABBED: &str = crate::IntegrationReason::DownloadNotGrabbed.code();
    /// Only blocked imports can be dismissed, and only dismissed imports can be resumed.
    pub const IMPORT_TRACKING_STATE_NOT_ELIGIBLE: &str =
        crate::IntegrationReason::ImportTrackingStateNotEligible.code();
    /// The client item named in a dismiss or resume request now belongs to another download.
    pub const IMPORT_TRACKING_DOWNLOAD_CHANGED: &str =
        crate::IntegrationReason::ImportTrackingDownloadChanged.code();
    /// The download was already imported, failed or ignored, so its warning cannot change.
    pub const IMPORT_TRACKING_ALREADY_RESOLVED: &str =
        crate::IntegrationReason::ImportTrackingAlreadyResolved.code();
    /// Tracked download was not found.
    pub const TRACKED_DOWNLOAD_NOT_FOUND: &str =
        crate::IntegrationReason::TrackedDownloadNotFound.code();
    /// This tracked download is busy processing.
    pub const TRACKED_DOWNLOAD_BUSY_PROCESSING: &str =
        crate::IntegrationReason::TrackedDownloadBusyProcessing.code();
    /// The tracked download is not in a state that can be ignored: only a
    /// download whose import is blocked or failed can be.
    pub const TRACKED_DOWNLOAD_NOT_IGNORABLE: &str =
        crate::IntegrationReason::TrackedDownloadNotIgnorable.code();
    /// The tracked download's automatic import is not waiting out a retry
    /// backoff, so there is no waiting attempt to run now.
    pub const TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY: &str =
        crate::IntegrationReason::TrackedDownloadNotWaitingForImportRetry.code();
    /// Max queries per minute must be at least 1, or empty for no budget.
    pub const MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE: &str =
        crate::IntegrationReason::MaxQueriesPerMinuteOutOfRange.code();
    /// Max queries per minute is set on each managed indexer, not on the indexer that syncs them.
    pub const MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM: &str =
        crate::IntegrationReason::MaxQueriesPerMinuteSetEachManagedIndexerNotIndexerSyncsThem
            .code();
    /// Indexer config_json must be a JSON object.
    pub const INDEXER_CONFIG_JSON_INVALID: &str =
        crate::IntegrationReason::IndexerConfigJsonInvalid.code();
    /// Indexer provider declares multiple connection_url config fields.
    pub const INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS: &str =
        crate::IntegrationReason::IndexerProviderDeclaresMultipleConnectionUrlConfigFields.code();
    /// Indexer connection URL is required.
    pub const INDEXER_CONNECTION_URL_REQUIRED: &str =
        crate::IntegrationReason::IndexerConnectionUrlRequired.code();
    /// A required field is empty.
    pub const FIELD_REQUIRED: &str = crate::IntegrationReason::FieldRequired.code();
    /// This indexer provider type is not supported.
    pub const INDEXER_PROVIDER_TYPE_UNSUPPORTED: &str =
        crate::IntegrationReason::IndexerProviderTypeUnsupported.code();
    /// Indexer name cannot be empty.
    pub const INDEXER_NAME_REQUIRED: &str = crate::IntegrationReason::IndexerNameRequired.code();
    /// Provider type cannot be empty.
    pub const PROVIDER_TYPE_REQUIRED: &str = crate::IntegrationReason::ProviderTypeRequired.code();
    /// Indexer config id is required.
    pub const INDEXER_CONFIG_ID_REQUIRED: &str =
        crate::IntegrationReason::IndexerConfigIdRequired.code();
    /// At least one indexer field must be provided.
    pub const INDEXER_FIELD_REQUIRED: &str = crate::IntegrationReason::IndexerFieldRequired.code();
    /// Managed child indexers are controlled by their parent sync and cannot be edited directly.
    pub const MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY: &str =
        crate::IntegrationReason::ManagedChildIndexersControlledTheirParentSyncCannotEditedDirectly
            .code();
    /// Managed indexers cannot use a proxy; the managing application owns challenge solving.
    pub const MANAGED_INDEXERS_CANNOT_USE_PROXY: &str =
        crate::IntegrationReason::ManagedIndexersCannotUseProxy.code();
    /// A mapped download client no longer exists.
    pub const MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS: &str =
        crate::IntegrationReason::MappedDownloadClientNoLongerExists.code();
    /// Managed child indexers are controlled by their parent sync.
    pub const MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC: &str =
        crate::IntegrationReason::ManagedChildIndexersControlledTheirParentSync.code();
    /// Managed child indexers cannot be synced directly.
    pub const MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY: &str =
        crate::IntegrationReason::ManagedChildIndexersCannotSyncedDirectly.code();
    /// Managed child indexer requires a parent.
    pub const MANAGED_CHILD_INDEXER_REQUIRES_PARENT: &str =
        crate::IntegrationReason::ManagedChildIndexerRequiresParent.code();
    /// Managed child indexer requires a child key.
    pub const MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY: &str =
        crate::IntegrationReason::ManagedChildIndexerRequiresChildKey.code();
    /// Prowlarr management parents cannot be mapped to a download client.
    pub const PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT: &str =
        crate::IntegrationReason::ProwlarrManagementParentsCannotMappedDownloadClient.code();
    /// The download client does not support every protocol family the indexer requires.
    pub const DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER: &str =
        crate::IntegrationReason::DownloadClientDoesNotSupportAllProtocolFamiliesRequiredIndexer
            .code();
    /// A managed child routing scope is not supported.
    pub const MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED: &str =
        crate::IntegrationReason::ManagedChildRoutingScopeUnsupported.code();
    /// Managed child routing lists the same scope more than once.
    pub const MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE: &str =
        crate::IntegrationReason::ManagedChildRoutingContainsDuplicateScope.code();
    /// Managed child plan entries require child_key.
    pub const MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY: &str =
        crate::IntegrationReason::ManagedChildPlanEntriesRequireChildKey.code();
    /// The managed child plan lists the same child key more than once.
    pub const MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY: &str =
        crate::IntegrationReason::ManagedChildPlanContainsDuplicateChildKey.code();
    /// A managed child requires a name.
    pub const MANAGED_CHILD_REQUIRES_NAME: &str =
        crate::IntegrationReason::ManagedChildRequiresName.code();
    /// A managed child requires a provider type.
    pub const MANAGED_CHILD_REQUIRES_PROVIDER_TYPE: &str =
        crate::IntegrationReason::ManagedChildRequiresProviderType.code();
    /// This download is already being processed.
    pub const DOWNLOAD_ALREADY_BEING_PROCESSED: &str =
        crate::IntegrationReason::DownloadAlreadyBeingProcessed.code();
    /// Held sources could not be settled.
    pub const HELD_SOURCES_COULD_NOT_SETTLED: &str =
        crate::IntegrationReason::HeldSourcesCouldNotSettled.code();
    /// The indexer configuration is invalid.
    pub const INDEXER_CONFIG_INVALID: &str = crate::IntegrationReason::IndexerConfigInvalid.code();
    /// The indexer could not be reached.
    pub const INDEXER_CONNECTION_UNREACHABLE: &str =
        crate::IntegrationReason::IndexerConnectionUnreachable.code();
    /// The indexer rejected the request.
    pub const INDEXER_REQUEST_REJECTED: &str =
        crate::IntegrationReason::IndexerRequestRejected.code();
    /// The download client configuration is invalid.
    pub const DOWNLOAD_CLIENT_CONFIG_INVALID: &str =
        crate::IntegrationReason::DownloadClientConfigInvalid.code();
    /// The proxy credentials are invalid.
    pub const PROXY_CREDENTIALS_INVALID: &str =
        crate::IntegrationReason::ProxyCredentialsInvalid.code();
    /// The SSH private key could not be read.
    pub const SSH_PRIVATE_KEY_INVALID: &str = crate::IntegrationReason::SshPrivateKeyInvalid.code();
    /// The WireGuard keys are invalid.
    pub const WIREGUARD_KEYS_INVALID: &str = crate::IntegrationReason::WireguardKeysInvalid.code();
    /// The WireGuard interface address is invalid.
    pub const WIREGUARD_ADDRESS_INVALID: &str =
        crate::IntegrationReason::WireguardAddressInvalid.code();
    /// The seeding profile is invalid.
    pub const SEEDING_PROFILE_INVALID: &str =
        crate::IntegrationReason::SeedingProfileInvalid.code();
    /// The download client cannot be asked to delete a download's files.
    pub const DOWNLOAD_FILES_DELETE_UNSUPPORTED: &str =
        crate::IntegrationReason::DownloadFilesDeleteUnsupported.code();
    /// The download's files are, or may be, the library's own files.
    pub const DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES: &str =
        crate::IntegrationReason::DownloadFilesMayBeLibraryFiles.code();
    /// An import is still using the download's files.
    pub const DOWNLOAD_FILES_IN_USE: &str = crate::IntegrationReason::DownloadFilesInUse.code();
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        SEEDING_PROFILE_INVALID,
        DOWNLOAD_FILES_DELETE_UNSUPPORTED,
        DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES,
        DOWNLOAD_FILES_IN_USE,
        INDEXER_PROVIDER_UNAVAILABLE,
        PLUGIN_RETURNED_INVALID_CONFIG_FIELDS,
        INDEXER_SETTINGS_CHANGED_DURING_VALIDATION,
        NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE,
        NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE,
        INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT,
        API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY,
        PROXY_CONFIGURATION_NOT_FOUND,
        PROXY_DISABLED_INDEXER,
        PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS,
        PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC,
        INDEXER_CONNECTION_TEST_FAILED,
        DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED,
        DOWNLOAD_CLIENT_FOLDER_UNREACHABLE,
        DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE,
        BASE_URL_INVALID,
        BASE_URL_HOST_REQUIRED,
        BASE_URL_CREDENTIALS_FORBIDDEN,
        DOWNLOAD_SUBMISSION_NOT_FOUND,
        DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES,
        PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT,
        DOWNLOAD_UNAVAILABLE,
        SEEDING_PROFILE_ID_REQUIRED,
        SEEDING_PROFILE_FIELD_REQUIRED,
        SEEDING_PROFILE_NOT_FOUND,
        SEEDING_PROFILE_STILL_ASSIGNED,
        INDEXER_ID_REQUIRED,
        INDEXER_CONFIG_NOT_FOUND,
        PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE,
        INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY,
        INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED,
        MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE,
        LIBRARY_ACCESS_DENIED,
        CLIENT_TYPE_REQUIRED,
        DOWNLOAD_CLIENT_TYPE_UNSUPPORTED,
        ACTION_PERMISSION_DENIED,
        CLIENT_ID_REQUIRED,
        PROXY_CONFIG_ID_REQUIRED,
        PROXY_DISABLED_DOWNLOAD_CLIENT,
        DOWNLOAD_CLIENT_NAME_REQUIRED,
        DOWNLOAD_CLIENT_FIELD_REQUIRED,
        CLIENT_NAME_REQUIRED,
        DOWNLOAD_CLIENT_CONFIG_NOT_FOUND,
        MANUAL_IMPORT_SELECTION_UNAVAILABLE,
        MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE,
        MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD,
        MANUAL_IMPORT_FILES_UNAVAILABLE,
        MANUAL_IMPORT_SELECTION_CHANGED,
        MANUAL_IMPORT_OTHER_PICK_QUEUED,
        MANUAL_IMPORT_CANDIDATE_UNAVAILABLE,
        DOWNLOAD_CLIENT_ITEM_ID_REQUIRED,
        DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW,
        STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER,
        PROXY_FIELD_REQUIRED,
        PROXY_CONFIG_NOT_FOUND,
        PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S,
        PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S,
        PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS,
        PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS,
        PROXY_REACH_THROUGH_IS_SOLVER,
        PROXY_REACH_THROUGH_SELF,
        PROXY_REACH_THROUGH_NOT_FOUND,
        PROXY_REACH_THROUGH_DISABLED,
        PROXY_REACH_THROUGH_REQUIRES_SOLVER,
        PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS,
        PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS,
        PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS,
        ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY,
        WIREGUARD_TUNNELS_NO_HOST_KEY_RESET,
        ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE,
        ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION,
        TEST_URL_INVALID,
        PROXY_NAME_REQUIRED,
        PROXY_BASE_URL_REQUIRED,
        PROXY_BASE_URL_INVALID,
        PROXY_BASE_URL_HOST_REQUIRED,
        PROXY_URL_CREDENTIALS_FORBIDDEN,
        HTTP_3_CONNECT_ENDPOINT_INVALID,
        HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT,
        SSH_TUNNEL_BASE_URL_INVALID,
        WIREGUARD_BASE_URL_INVALID,
        HTTP_PROXY_BASE_URL_INVALID,
        SOCKS4_PROXY_BASE_URL_INVALID,
        SOCKS5_PROXY_BASE_URL_INVALID,
        PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL,
        CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD,
        SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS,
        PROXY_PASSWORD_REQUIRES_USERNAME,
        PRIVATE_KEY_INVALID,
        WIREGUARD_FIELDS_WRONG_TUNNEL_KIND,
        ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE,
        ONLY_TUNNELS_TAKE_PRIVATE_KEY,
        SSH_TUNNELS_REQUIRE_USERNAME,
        SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS,
        SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY,
        WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD,
        WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY,
        WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION,
        WIREGUARD_ADDRESS_REQUIRED,
        NOT_DNS_SERVER_ADDRESS,
        TUNNEL_MTU_OUT_OF_RANGE,
        SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY,
        REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES,
        PROXY_TIMEOUT_OUT_OF_RANGE,
        DOWNLOAD_ALREADY_RESOLVED,
        DOWNLOAD_NOT_GRABBED,
        TRACKED_DOWNLOAD_NOT_FOUND,
        TRACKED_DOWNLOAD_BUSY_PROCESSING,
        TRACKED_DOWNLOAD_NOT_IGNORABLE,
        TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY,
        IMPORT_TRACKING_STATE_NOT_ELIGIBLE,
        IMPORT_TRACKING_DOWNLOAD_CHANGED,
        IMPORT_TRACKING_ALREADY_RESOLVED,
        MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE,
        MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM,
        INDEXER_CONFIG_JSON_INVALID,
        INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS,
        INDEXER_CONNECTION_URL_REQUIRED,
        FIELD_REQUIRED,
        INDEXER_PROVIDER_TYPE_UNSUPPORTED,
        INDEXER_NAME_REQUIRED,
        PROVIDER_TYPE_REQUIRED,
        INDEXER_CONFIG_ID_REQUIRED,
        INDEXER_FIELD_REQUIRED,
        MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY,
        MANAGED_INDEXERS_CANNOT_USE_PROXY,
        MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS,
        MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC,
        MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY,
        MANAGED_CHILD_INDEXER_REQUIRES_PARENT,
        MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY,
        PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT,
        DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER,
        MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED,
        MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE,
        MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY,
        MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY,
        MANAGED_CHILD_REQUIRES_NAME,
        MANAGED_CHILD_REQUIRES_PROVIDER_TYPE,
        DOWNLOAD_ALREADY_BEING_PROCESSED,
        HELD_SOURCES_COULD_NOT_SETTLED,
        INDEXER_CONFIG_INVALID,
        INDEXER_CONNECTION_UNREACHABLE,
        INDEXER_REQUEST_REJECTED,
        DOWNLOAD_CLIENT_CONFIG_INVALID,
        PROXY_CREDENTIALS_INVALID,
        SSH_PRIVATE_KEY_INVALID,
        WIREGUARD_KEYS_INVALID,
        WIREGUARD_ADDRESS_INVALID,
    ];

    /// The key of the download-client setting whose folder is refused.
    pub const DOWNLOAD_CLIENT_FOLDER_FIELD_FACT: &str = "fieldKey";
    /// The folder that setting names, as saved.
    pub const DOWNLOAD_CLIENT_FOLDER_FACT: &str = "folder";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        DOWNLOAD_CLIENT_FOLDER_FIELD_FACT,
        DOWNLOAD_CLIENT_FOLDER_FACT,
    ];

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod discovery {
    /// A pending discovery removal is missing its subject key.
    pub const PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY: &str =
        "DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY";
    /// A pending discovery rematch is missing its previous subject key.
    pub const PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY: &str =
        "DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY";
    /// A pending discovery change is missing its subject key.
    pub const PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY: &str =
        "DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY";
    /// A pending discovery change is missing its raw subject JSON.
    pub const PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON: &str =
        "DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON";
    /// A pending discovery change has invalid raw subject JSON.
    pub const PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON: &str =
        "DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON";
    /// A pending discovery change has invalid previous subject JSON.
    pub const PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON: &str =
        "DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON";
    /// A discovery context change type is not supported.
    pub const CONTEXT_CHANGE_TYPE_UNSUPPORTED: &str = "DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED";
    /// Discovery home hero was not found.
    pub const HOME_HERO_NOT_FOUND: &str = "DISCOVERY_HOME_HERO_NOT_FOUND";
    /// The discovery incremental reload resolves to more than 250 changed subjects, above the SMG limit.
    pub const INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT: &str =
        "DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT";
    /// A neighbours anchor is not a discovery target key the server knows.
    pub const NEIGHBOR_TARGET_KEY_UNSUPPORTED: &str = "DISCOVERY_NEIGHBOR_TARGET_KEY_UNSUPPORTED";
    /// A neighbours anchor names a movie for a series facet, or a series for
    /// the movie facet.
    pub const NEIGHBOR_TARGET_KEY_FACET_MISMATCH: &str =
        "DISCOVERY_NEIGHBOR_TARGET_KEY_FACET_MISMATCH";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY,
        PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY,
        PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY,
        PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON,
        PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON,
        PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON,
        CONTEXT_CHANGE_TYPE_UNSUPPORTED,
        HOME_HERO_NOT_FOUND,
        INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT,
        NEIGHBOR_TARGET_KEY_UNSUPPORTED,
        NEIGHBOR_TARGET_KEY_FACET_MISMATCH,
    ];
}

pub mod library_graph {
    /// The gateway was at capacity for library graphs; a later sync run
    /// retries once the backoff, or the wait the gateway asked for, has passed.
    pub const GATEWAY_QUEUE_FULL: &str = "LIBRARY_GRAPH_GATEWAY_QUEUE_FULL";
    /// The gateway was temporarily unreachable or unavailable; retried like
    /// [`GATEWAY_QUEUE_FULL`].
    pub const GATEWAY_UNAVAILABLE: &str = "LIBRARY_GRAPH_GATEWAY_UNAVAILABLE";
    /// The gateway answered the library graph request with an error.
    pub const GATEWAY_FAILED: &str = "LIBRARY_GRAPH_GATEWAY_FAILED";
    /// The graph came back but could not be stored.
    pub const STORE_FAILED: &str = "LIBRARY_GRAPH_STORE_FAILED";
    /// A newer graph replaced the stored one twice while it was being read.
    pub const READ_SUPERSEDED: &str = "LIBRARY_GRAPH_READ_SUPERSEDED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        GATEWAY_QUEUE_FULL,
        GATEWAY_UNAVAILABLE,
        GATEWAY_FAILED,
        STORE_FAILED,
        READ_SUPERSEDED,
    ];
}

pub mod application_upgrade {
    /// Invalid installer digest.
    pub const INSTALLER_DIGEST_INVALID: &str = "APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID";
    /// ExpectedTag must not be empty.
    pub const EXPECTEDTAG_REQUIRED: &str = "APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED";
    /// ExpectedVersion must not be empty.
    pub const EXPECTEDVERSION_REQUIRED: &str = "APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED";
    /// No application update notice is available.
    pub const NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE: &str =
        "APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE";
    /// The application update notice is not available.
    pub const APPLICATION_UPDATE_NOTICE_UNAVAILABLE: &str =
        "APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE";
    /// ExpectedTag does not match the current application update notice.
    pub const EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE: &str =
        "APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE";
    /// ExpectedVersion does not match the current application update notice.
    pub const EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE: &str =
        "APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE";
    /// ExpectedVersion must be strictly newer than the running version.
    pub const EXPECTEDVERSION_INVALID: &str = "APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID";
    /// Application upgrade installation is not eligible.
    pub const INSTALLATION_UNAVAILABLE: &str = "APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE";
    /// An application upgrade job is already running.
    pub const JOB_ALREADY_RUNNING: &str = "APPLICATION_UPGRADE_JOB_ALREADY_RUNNING";
    /// Upgrade manifest tag does not match expectedTag.
    pub const UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG: &str =
        "APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG";
    /// Upgrade manifest version does not match expectedVersion.
    pub const UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION: &str =
        "APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION";
    /// Running executable has no parent directory.
    pub const RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY: &str =
        "APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY";
    /// Refusing to overwrite an existing application backup.
    pub const BACKUP_ALREADY_EXISTS: &str = "APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS";
    /// The application upgrade journal uses an unsupported schema.
    pub const JOURNAL_SCHEMA_UNSUPPORTED: &str = "APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED";
    /// The application upgrade journal records an unsupported phase.
    pub const JOURNAL_PHASE_UNSUPPORTED: &str = "APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED";
    /// Application upgrade run was not found.
    pub const RUN_NOT_FOUND: &str = "APPLICATION_UPGRADE_RUN_NOT_FOUND";
    /// There is not enough free space for the application upgrade.
    pub const INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE: &str =
        "APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        INSTALLER_DIGEST_INVALID,
        EXPECTEDTAG_REQUIRED,
        EXPECTEDVERSION_REQUIRED,
        NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE,
        APPLICATION_UPDATE_NOTICE_UNAVAILABLE,
        EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE,
        EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE,
        EXPECTEDVERSION_INVALID,
        INSTALLATION_UNAVAILABLE,
        JOB_ALREADY_RUNNING,
        UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG,
        UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION,
        RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY,
        BACKUP_ALREADY_EXISTS,
        JOURNAL_SCHEMA_UNSUPPORTED,
        JOURNAL_PHASE_UNSUPPORTED,
        RUN_NOT_FOUND,
        INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE,
    ];
}

pub mod subtitles {
    /// Select between one and 1000 episodes from the same series.
    pub const BATCH_SELECTION_INVALID: &str = "SUBTITLES_BATCH_SELECTION_INVALID";
    /// Subtitle handling is disabled.
    pub const BATCH_DISABLED: &str = "SUBTITLES_BATCH_DISABLED";
    /// No wanted subtitle languages are configured.
    pub const BATCH_LANGUAGES_REQUIRED: &str = "SUBTITLES_BATCH_LANGUAGES_REQUIRED";
    /// An episode subtitle batch is already running.
    pub const BATCH_ALREADY_RUNNING: &str = "SUBTITLES_BATCH_ALREADY_RUNNING";

    /// Invalid subtitle language code.
    pub const SUBTITLE_LANGUAGE_CODE_INVALID: &str = "SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID";
    /// Unsupported subtitle format.
    pub const SUBTITLE_FORMAT_UNSUPPORTED: &str = "SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED";
    /// Subtitle provider config name must not be empty.
    pub const SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED: &str =
        "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED";
    /// Subtitle provider type must not be empty.
    pub const SUBTITLE_PROVIDER_TYPE_REQUIRED: &str = "SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED";
    /// At least one subtitle provider config field must be provided.
    pub const SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED: &str =
        "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED";
    /// Subtitle provider config was not found.
    pub const SUBTITLE_PROVIDER_CONFIG_NOT_FOUND: &str =
        "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND";
    /// No subtitle plugin for provider type was not found.
    pub const SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND: &str =
        "SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND";
    /// Subtitle provider config_json must be a JSON object.
    pub const SUBTITLE_PROVIDER_CONFIG_JSON_INVALID: &str =
        "SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID";
    /// File too small for subtitle file hash.
    pub const FILE_TOO_SMALL_SUBTITLE_FILE_HASH: &str =
        "SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH";
    /// Unsupported subtitle artifact format.
    pub const SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED: &str =
        "SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED";
    /// Subtitle sidecar must not be a symlink.
    pub const SIDECAR_SYMLINK_FORBIDDEN: &str = "SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN";
    /// Subtitle sidecar must be a regular file.
    pub const SUBTITLE_SIDECAR_INVALID: &str = "SUBTITLES_SUBTITLE_SIDECAR_INVALID";
    /// Subtitle sidecar exceeds content probe size limit.
    pub const SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT: &str =
        "SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT";
    /// Subtitle sidecar changed during content probe.
    pub const SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE: &str =
        "SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE";
    /// No enabled subtitle providers are configured.
    pub const NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED: &str =
        "SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED";
    /// Subtitle provider  is not configured was not found.
    pub const SUBTITLE_PROVIDER_NOT_NOT_FOUND: &str = "SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND";
    /// Media file was not found.
    pub const MEDIA_FILE_NOT_FOUND: &str = "SUBTITLES_MEDIA_FILE_NOT_FOUND";
    /// Title was not found.
    pub const TITLE_NOT_FOUND: &str = "SUBTITLES_TITLE_NOT_FOUND";
    /// Subtitle archive did not contain a supported subtitle file.
    pub const ARCHIVE_SUBTITLE_NOT_FOUND: &str = "SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND";
    /// Subtitle artifact exceeds nesting or input limits.
    pub const SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS: &str =
        "SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS";
    /// Subtitle artifacts contain too many files.
    pub const SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES: &str =
        "SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES";
    /// Archive plugin does not support this subtitle archive format.
    pub const ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT: &str =
        "SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT";
    /// Subtitle archive has multiple equally ranked subtitle files.
    pub const SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES: &str =
        "SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES";
    /// Subtitle archive contains too many files.
    pub const SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES: &str =
        "SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES";
    /// Archive plugin output escaped output root.
    pub const ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT: &str =
        "SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT";
    /// The subtitle artifact expands beyond the 128 MiB limit.
    pub const SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT: &str =
        "SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT";
    /// A subtitle Scryer did not download already sits where the download
    /// would be saved, and Scryer does not overwrite it.
    pub const EXISTING_SUBTITLE_NOT_DOWNLOADED: &str = "SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED";
    /// No subtitle language profile has this id.
    pub const PROFILE_NOT_FOUND: &str = "SUBTITLES_PROFILE_NOT_FOUND";
    /// A library or title uses the subtitle language profile, so it is not
    /// deleted.
    pub const PROFILE_IN_USE: &str = "SUBTITLES_PROFILE_IN_USE";
    /// The default subtitle language profile cannot be deleted.
    pub const PROFILE_DEFAULT_NOT_DELETABLE: &str = "SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE";
    /// A subtitle language profile needs a name.
    pub const PROFILE_NAME_REQUIRED: &str = "SUBTITLES_PROFILE_NAME_REQUIRED";
    /// Another subtitle language profile already has this name.
    pub const PROFILE_NAME_TAKEN: &str = "SUBTITLES_PROFILE_NAME_TAKEN";
    /// The profile's cutoff names a language the profile does not list.
    pub const PROFILE_CUTOFF_NOT_IN_PROFILE: &str = "SUBTITLES_PROFILE_CUTOFF_NOT_IN_PROFILE";
    /// The cursor of a page of files missing a subtitle is not one the
    /// server handed out.
    pub const MISSING_CURSOR_INVALID: &str = "SUBTITLES_MISSING_CURSOR_INVALID";
    /// No subtitle is recorded with this id.
    pub const SUBTITLE_NOT_FOUND: &str = "SUBTITLES_SUBTITLE_NOT_FOUND";
    /// An uploaded subtitle has no content.
    pub const UPLOAD_EMPTY: &str = "SUBTITLES_UPLOAD_EMPTY";
    /// The uploaded file could not be read from the request.
    pub const UPLOAD_UNREADABLE: &str = "SUBTITLES_UPLOAD_UNREADABLE";
    /// An uploaded subtitle could not be recorded; the file it wrote was
    /// taken back out when nothing else had changed it.
    pub const UPLOAD_NOT_RECORDED: &str = "SUBTITLES_UPLOAD_NOT_RECORDED";
    /// Another subtitle operation is working on this media file; applying a
    /// shift or re-sync waits for nothing and is refused.
    pub const APPLY_BUSY: &str = "SUBTITLES_APPLY_BUSY";
    /// Applying a shift or re-sync needs the recycle bin for the old file,
    /// and it is off or cannot take files. Nothing was touched.
    pub const APPLY_RECYCLE_BIN_UNAVAILABLE: &str = "SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE";
    /// The subtitle file changed or went away while a shift or re-sync was
    /// applied. Nothing was replaced.
    pub const APPLY_FILE_CHANGED: &str = "SUBTITLES_APPLY_FILE_CHANGED";
    /// The shift or re-sync would leave the subtitle exactly as it is.
    pub const APPLY_UNCHANGED: &str = "SUBTITLES_APPLY_UNCHANGED";
    /// The sync engine did not find a new timing, so there is nothing to
    /// apply.
    pub const APPLY_RESYNC_NOT_ALIGNED: &str = "SUBTITLES_APPLY_RESYNC_NOT_ALIGNED";
    /// The result worked out for an apply differs from the one previewed.
    pub const APPLY_PREVIEW_CHANGED: &str = "SUBTITLES_APPLY_PREVIEW_CHANGED";
    /// An uploaded subtitle is larger than an upload may be.
    pub const UPLOAD_TOO_LARGE: &str = "SUBTITLES_UPLOAD_TOO_LARGE";
    /// An uploaded file is not a text subtitle Scryer reads (SRT, ASS, SSA
    /// or WebVTT).
    pub const UPLOAD_FORMAT_UNSUPPORTED: &str = "SUBTITLES_UPLOAD_FORMAT_UNSUPPORTED";
    /// A file already sits where the uploaded subtitle would be saved, and
    /// an upload never replaces one.
    pub const UPLOAD_DESTINATION_TAKEN: &str = "SUBTITLES_UPLOAD_DESTINATION_TAKEN";
    /// The subtitle is not in a timing format Scryer can shift or re-sync.
    pub const TIMING_FORMAT_UNSUPPORTED: &str = "SUBTITLES_TIMING_FORMAT_UNSUPPORTED";
    /// A timing shift is larger than a shift may be.
    pub const SHIFT_OUT_OF_RANGE: &str = "SUBTITLES_SHIFT_OUT_OF_RANGE";
    /// A re-sync reference subtitle is the subtitle being re-synced, or
    /// belongs to another media file.
    pub const RESYNC_REFERENCE_INVALID: &str = "SUBTITLES_RESYNC_REFERENCE_INVALID";
    /// The chosen audio track does not exist on the media file, or has no
    /// language tag to pick it out by.
    pub const RESYNC_AUDIO_TRACK_INVALID: &str = "SUBTITLES_RESYNC_AUDIO_TRACK_INVALID";
    /// The chosen embedded subtitle track could not be read within the
    /// part of the video a re-sync reads for a reference.
    pub const RESYNC_EMBEDDED_READ_LIMIT: &str = "SUBTITLES_RESYNC_EMBEDDED_READ_LIMIT";
    /// The subtitle sync plugin is not installed, or too old, so nothing
    /// can be re-synced.
    pub const SYNC_PLUGIN_UNAVAILABLE: &str = "SUBTITLES_SYNC_PLUGIN_UNAVAILABLE";
    /// The chosen source is not an image subtitle (a PGS or VobSub track, a
    /// `.sup` file, or an `.idx` and `.sub` pair) of the media file.
    pub const GENERATE_SOURCE_INVALID: &str = "SUBTITLES_GENERATE_SOURCE_INVALID";
    /// The image track is stored in a way that is not read: an encoding
    /// other than zlib or header stripping, or VobSub without its header.
    pub const GENERATE_TRACK_UNSUPPORTED: &str = "SUBTITLES_GENERATE_TRACK_UNSUPPORTED";
    /// The image subtitle could not be read: the file is damaged or not
    /// what its name says.
    pub const GENERATE_INPUT_UNREADABLE: &str = "SUBTITLES_GENERATE_INPUT_UNREADABLE";
    /// The image subtitle holds no pictures.
    pub const GENERATE_INPUT_EMPTY: &str = "SUBTITLES_GENERATE_INPUT_EMPTY";
    /// The image subtitle is larger than a generator reads.
    pub const GENERATE_INPUT_TOO_LARGE: &str = "SUBTITLES_GENERATE_INPUT_TOO_LARGE";
    /// Reading the track would read more of the video than generation reads.
    pub const GENERATE_READ_LIMIT: &str = "SUBTITLES_GENERATE_READ_LIMIT";
    /// No installed subtitle generator reads this codec in this language.
    pub const GENERATE_GENERATOR_UNAVAILABLE: &str = "SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE";
    /// A subtitle is already being generated for this media file.
    pub const GENERATE_ALREADY_RUNNING: &str = "SUBTITLES_GENERATE_ALREADY_RUNNING";
    /// A file already exists where the generated subtitle would be saved.
    pub const GENERATE_DESTINATION_TAKEN: &str = "SUBTITLES_GENERATE_DESTINATION_TAKEN";
    /// The generated subtitle was written but could not be recorded, so it
    /// was taken back out.
    pub const GENERATE_NOT_RECORDED: &str = "SUBTITLES_GENERATE_NOT_RECORDED";
    /// The track names no language and none was chosen.
    pub const GENERATE_LANGUAGE_REQUIRED: &str = "SUBTITLES_GENERATE_LANGUAGE_REQUIRED";
    /// A file the generator needs, such as a recognition model, could not
    /// be fetched or did not match its declared size and hash.
    pub const GENERATE_RESOURCE_UNAVAILABLE: &str = "SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE";
    /// Image subtitle OCR is turned off in the subtitle settings.
    pub const GENERATE_DISABLED: &str = "SUBTITLES_GENERATE_DISABLED";
    /// Recognition found no text in the image subtitle.
    pub const GENERATE_NO_TEXT: &str = "SUBTITLES_GENERATE_NO_TEXT";
    /// The generated subtitle is larger than a subtitle Scryer writes.
    pub const GENERATE_OUTPUT_TOO_LARGE: &str = "SUBTITLES_GENERATE_OUTPUT_TOO_LARGE";
    /// The generator did not finish within its time budget.
    pub const GENERATE_TIMED_OUT: &str = "SUBTITLES_GENERATE_TIMED_OUT";
    /// The generator failed for a reason it did not name more closely.
    pub const GENERATE_FAILED: &str = "SUBTITLES_GENERATE_FAILED";
    /// No installed plugin has text correction rules for the subtitle's
    /// language.
    pub const CLEANUP_LANGUAGE_UNSUPPORTED: &str = "SUBTITLES_CLEANUP_LANGUAGE_UNSUPPORTED";
    /// Text correction reads only SRT subtitles.
    pub const CLEANUP_FORMAT_UNSUPPORTED: &str = "SUBTITLES_CLEANUP_FORMAT_UNSUPPORTED";
    /// The text correction plugin failed.
    pub const CLEANUP_FAILED: &str = "SUBTITLES_CLEANUP_FAILED";
    /// The nightly OCR run stopped at the end of its run length with files
    /// still waiting.
    pub const OCR_BACKLOG_WINDOW_ENDED: &str = "SUBTITLES_OCR_BACKLOG_WINDOW_ENDED";
    /// The nightly OCR run could not make a subtitle for some files.
    pub const OCR_BACKLOG_FILES_FAILED: &str = "SUBTITLES_OCR_BACKLOG_FILES_FAILED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        BATCH_SELECTION_INVALID,
        BATCH_DISABLED,
        BATCH_LANGUAGES_REQUIRED,
        BATCH_ALREADY_RUNNING,
        SUBTITLE_LANGUAGE_CODE_INVALID,
        SUBTITLE_FORMAT_UNSUPPORTED,
        SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED,
        SUBTITLE_PROVIDER_TYPE_REQUIRED,
        SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED,
        SUBTITLE_PROVIDER_CONFIG_NOT_FOUND,
        SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND,
        SUBTITLE_PROVIDER_CONFIG_JSON_INVALID,
        FILE_TOO_SMALL_SUBTITLE_FILE_HASH,
        SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED,
        SIDECAR_SYMLINK_FORBIDDEN,
        SUBTITLE_SIDECAR_INVALID,
        SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT,
        SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE,
        NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED,
        SUBTITLE_PROVIDER_NOT_NOT_FOUND,
        MEDIA_FILE_NOT_FOUND,
        TITLE_NOT_FOUND,
        ARCHIVE_SUBTITLE_NOT_FOUND,
        SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS,
        SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES,
        ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT,
        SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES,
        SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES,
        ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT,
        SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT,
        EXISTING_SUBTITLE_NOT_DOWNLOADED,
        PROFILE_NOT_FOUND,
        PROFILE_IN_USE,
        PROFILE_DEFAULT_NOT_DELETABLE,
        PROFILE_NAME_REQUIRED,
        PROFILE_NAME_TAKEN,
        PROFILE_CUTOFF_NOT_IN_PROFILE,
        MISSING_CURSOR_INVALID,
        SUBTITLE_NOT_FOUND,
        UPLOAD_EMPTY,
        UPLOAD_UNREADABLE,
        UPLOAD_NOT_RECORDED,
        UPLOAD_TOO_LARGE,
        UPLOAD_FORMAT_UNSUPPORTED,
        UPLOAD_DESTINATION_TAKEN,
        TIMING_FORMAT_UNSUPPORTED,
        SHIFT_OUT_OF_RANGE,
        RESYNC_REFERENCE_INVALID,
        RESYNC_AUDIO_TRACK_INVALID,
        RESYNC_EMBEDDED_READ_LIMIT,
        SYNC_PLUGIN_UNAVAILABLE,
        GENERATE_SOURCE_INVALID,
        GENERATE_TRACK_UNSUPPORTED,
        GENERATE_INPUT_UNREADABLE,
        GENERATE_INPUT_EMPTY,
        GENERATE_INPUT_TOO_LARGE,
        GENERATE_READ_LIMIT,
        GENERATE_GENERATOR_UNAVAILABLE,
        GENERATE_ALREADY_RUNNING,
        GENERATE_DESTINATION_TAKEN,
        GENERATE_NOT_RECORDED,
        GENERATE_LANGUAGE_REQUIRED,
        GENERATE_RESOURCE_UNAVAILABLE,
        GENERATE_DISABLED,
        GENERATE_NO_TEXT,
        GENERATE_OUTPUT_TOO_LARGE,
        GENERATE_TIMED_OUT,
        GENERATE_FAILED,
        CLEANUP_LANGUAGE_UNSUPPORTED,
        CLEANUP_FORMAT_UNSUPPORTED,
        CLEANUP_FAILED,
        OCR_BACKLOG_WINDOW_ENDED,
        OCR_BACKLOG_FILES_FAILED,
        APPLY_BUSY,
        APPLY_RECYCLE_BIN_UNAVAILABLE,
        APPLY_FILE_CHANGED,
        APPLY_UNCHANGED,
        APPLY_RESYNC_NOT_ALIGNED,
        APPLY_PREVIEW_CHANGED,
    ];
}

pub mod jobs {
    /// This script is not a scheduled script.
    pub const SCRIPT_NOT_SCHEDULED_SCRIPT: &str = "JOB_SCRIPT_NOT_SCHEDULED_SCRIPT";
    /// This scheduled script is disabled.
    pub const SCHEDULED_SCRIPT_DISABLED: &str = "JOB_SCHEDULED_SCRIPT_DISABLED";
    /// Script was not found.
    pub const SCRIPT_NOT_FOUND: &str = "JOB_SCRIPT_NOT_FOUND";
    /// This job is already running.
    pub const ALREADY_RUNNING: &str = "JOB_ALREADY_RUNNING";
    /// This scheduled script is already running.
    pub const SCHEDULED_SCRIPT_ALREADY_RUNNING: &str = "JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING";
    /// Custom job run does not name a script.
    pub const CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT: &str = "JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT";
    /// This scheduled script no longer exists.
    pub const SCHEDULED_SCRIPT_NO_LONGER_EXISTS: &str = "JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS";
    /// You do not have permission to perform this action.
    pub const ACTION_PERMISSION_DENIED: &str = "JOB_ACTION_PERMISSION_DENIED";
    /// A custom job run needs the id of the scheduled script to run.
    pub const CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN: &str =
        "JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN";
    /// Full-hash backfill is shutting down.
    pub const FULL_HASH_BACKFILL_SHUTTING_DOWN: &str = "JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN";
    /// Artwork encoding is shutting down.
    pub const ARTWORK_ENCODING_SHUTTING_DOWN: &str = "JOB_ARTWORK_ENCODING_SHUTTING_DOWN";
    /// This job can only run on its configured schedule.
    pub const ONLY_RUN_CONFIGURED_SCHEDULE: &str = "JOB_ONLY_RUN_CONFIGURED_SCHEDULE";
    /// This job has no libraries to run on.
    pub const NO_LIBRARIES: &str = "JOB_NO_LIBRARIES";
    /// Background library refresh is temporarily disabled.
    pub const BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED: &str =
        "JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED";
    /// Title deletion jobs must be started from the title deletion mutation.
    pub const TITLE_DELETION_JOBS_INVALID: &str = "JOB_TITLE_DELETION_JOBS_INVALID";
    /// Title rename jobs must be started from the rename mutation.
    pub const TITLE_RENAME_JOBS_INVALID: &str = "JOB_TITLE_RENAME_JOBS_INVALID";
    /// Library deletion jobs must be started from the library deletion mutation.
    pub const LIBRARY_DELETION_JOBS_INVALID: &str = "JOB_LIBRARY_DELETION_JOBS_INVALID";
    /// Media file deletion jobs must be started from the media file deletion mutation.
    pub const MEDIA_FILE_DELETION_JOBS_INVALID: &str = "JOB_MEDIA_FILE_DELETION_JOBS_INVALID";
    /// Select files, seasons, or titles to refresh scores.
    pub const SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES: &str =
        "JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES";
    /// Recycle restore jobs must be started from the recycle restore mutation.
    pub const RECYCLE_RESTORE_JOBS_INVALID: &str = "JOB_RECYCLE_RESTORE_JOBS_INVALID";
    /// Recycle purge jobs must be started from the recycle bin mutation.
    pub const RECYCLE_PURGE_JOBS_INVALID: &str = "JOB_RECYCLE_PURGE_JOBS_INVALID";
    /// Acquisition search jobs must be started from the acquisition search mutation.
    pub const ACQUISITION_SEARCH_JOBS_INVALID: &str = "JOB_ACQUISITION_SEARCH_JOBS_INVALID";
    /// Release grab jobs must be started from the grab mutation.
    pub const RELEASE_GRAB_JOBS_INVALID: &str = "JOB_RELEASE_GRAB_JOBS_INVALID";
    /// Application upgrade jobs must be started from the application upgrade mutation.
    pub const APPLICATION_UPGRADE_JOBS_INVALID: &str = "JOB_APPLICATION_UPGRADE_JOBS_INVALID";
    /// Location operations must be started from the location operation mutation.
    pub const LOCATION_OPERATIONS_INVALID: &str = "JOB_LOCATION_OPERATIONS_INVALID";
    /// Imports run when a download completes or a manual import is queued.
    pub const IMPORT_JOBS_INVALID: &str = "JOB_IMPORT_JOBS_INVALID";
    /// A pass of a background service runs when that service starts it.
    pub const SERVICE_PASS_JOBS_INVALID: &str = "JOB_SERVICE_PASS_JOBS_INVALID";
    /// A restore, an interactive search or an import read starts from its
    /// own screen, not from the job list.
    pub const OWN_FLOW_JOBS_INVALID: &str = "JOB_OWN_FLOW_JOBS_INVALID";
    /// Discovery incremental requires an active generation.
    pub const DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION: &str =
        "JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION";
    /// Discovery incremental requires a previous fingerprint.
    pub const DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT: &str =
        "JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT";
    /// Select at least one recycle-bin item.
    pub const RECYCLE_BIN_ITEM_REQUIRED: &str = "JOB_RECYCLE_BIN_ITEM_REQUIRED";
    /// Recycle bin batches are limited to 250 items.
    pub const RECYCLE_BIN_BATCHES_LIMITED_ITEMS: &str = "JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS";
    /// Recycle-bin batches cannot include the same item more than once.
    pub const RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE: &str =
        "JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE";
    /// Refusing to replace the restore destination because it is a symlink.
    pub const SYMLINK_REFUSED: &str = "JOB_SYMLINK_REFUSED";
    /// Refusing to replace the restore destination because it is not a regular file.
    pub const REGULAR_FILE_REQUIRED: &str = "JOB_REGULAR_FILE_REQUIRED";
    /// Refusing to replace the file because the recycle bin is unavailable.
    pub const REPLACE_RECYCLE_BIN_UNAVAILABLE: &str = "JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE";
    /// You do not have permission to view the recycle bin.
    pub const VIEW_RECYCLE_BIN_PERMISSION_DENIED: &str = "JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED";
    /// A restore is already running for this recycle bin entry.
    pub const RECYCLE_RESTORE_ALREADY_RUNNING: &str = "JOB_RECYCLE_RESTORE_ALREADY_RUNNING";
    /// Selected recycle entries cannot share the same restore destination.
    pub const SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION: &str =
        "JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION";
    /// Recycle restore preview is stale; review the conflict choice again.
    pub const RECYCLE_RESTORE_PREVIEW_STALE: &str = "JOB_RECYCLE_RESTORE_PREVIEW_STALE";
    /// A recycle restore is already running for one of the selected destinations.
    pub const RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS: &str =
        "JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS";
    /// Recycle entry was not found.
    pub const RECYCLE_ENTRY_NOT_FOUND: &str = "JOB_RECYCLE_ENTRY_NOT_FOUND";
    /// An operation is already running for this recycle bin entry.
    pub const RECYCLE_OPERATION_ALREADY_RUNNING: &str = "JOB_RECYCLE_OPERATION_ALREADY_RUNNING";
    /// You do not have access to this library.
    pub const LIBRARY_ACCESS_DENIED: &str = "JOB_LIBRARY_ACCESS_DENIED";
    /// Refusing to restore this recycle bin entry because its original path is outside the library roots.
    pub const PATH_OUTSIDE_LIBRARY_ROOT: &str = "JOB_PATH_OUTSIDE_LIBRARY_ROOT";
    /// Restore destination changed after confirmation; preview and retry this item.
    pub const RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION: &str =
        "JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION";
    /// Emptying the recycle bin is already running.
    pub const EMPTYING_RECYCLE_BIN_ALREADY_RUNNING: &str =
        "JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING";
    /// The requested background task failed.
    pub const TASK_FAILED: &str = "JOB_TASK_FAILED";
    /// The run is not active in this process.
    pub const RUN_NOT_ACTIVE: &str = "JOB_RUN_NOT_ACTIVE";
    /// The run does not honour a cancel.
    pub const RUN_NOT_CANCELLABLE: &str = "JOB_RUN_NOT_CANCELLABLE";
    /// The run does not honour pause and resume.
    pub const RUN_NOT_PAUSABLE: &str = "JOB_RUN_NOT_PAUSABLE";
    /// Resume was asked for a run that is not paused.
    pub const RUN_NOT_PAUSED: &str = "JOB_RUN_NOT_PAUSED";
    /// A cancel was already asked for, so the run cannot be paused or resumed.
    pub const RUN_CANCEL_REQUESTED: &str = "JOB_RUN_CANCEL_REQUESTED";
    /// Only the run's owner or a system-settings manager may control it.
    pub const RUN_CONTROL_DENIED: &str = "JOB_RUN_CONTROL_DENIED";
    /// The run is shared by every user, so only a system-settings manager may
    /// cancel it, its owner included.
    pub const RUN_SHARED_CANCEL_DENIED: &str = "JOB_RUN_SHARED_CANCEL_DENIED";
    /// The run's work ended without reporting an outcome.
    pub const RUN_ABANDONED: &str = "JOB_RUN_ABANDONED";
    /// The run stopped because a cancel was asked for.
    pub const RUN_CANCELLED: &str = "JOB_RUN_CANCELLED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        SCRIPT_NOT_SCHEDULED_SCRIPT,
        SCHEDULED_SCRIPT_DISABLED,
        SCRIPT_NOT_FOUND,
        ALREADY_RUNNING,
        SCHEDULED_SCRIPT_ALREADY_RUNNING,
        CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT,
        SCHEDULED_SCRIPT_NO_LONGER_EXISTS,
        ACTION_PERMISSION_DENIED,
        CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN,
        FULL_HASH_BACKFILL_SHUTTING_DOWN,
        ARTWORK_ENCODING_SHUTTING_DOWN,
        ONLY_RUN_CONFIGURED_SCHEDULE,
        NO_LIBRARIES,
        BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED,
        TITLE_DELETION_JOBS_INVALID,
        TITLE_RENAME_JOBS_INVALID,
        LIBRARY_DELETION_JOBS_INVALID,
        MEDIA_FILE_DELETION_JOBS_INVALID,
        SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES,
        RECYCLE_RESTORE_JOBS_INVALID,
        RECYCLE_PURGE_JOBS_INVALID,
        ACQUISITION_SEARCH_JOBS_INVALID,
        RELEASE_GRAB_JOBS_INVALID,
        APPLICATION_UPGRADE_JOBS_INVALID,
        LOCATION_OPERATIONS_INVALID,
        IMPORT_JOBS_INVALID,
        SERVICE_PASS_JOBS_INVALID,
        OWN_FLOW_JOBS_INVALID,
        DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION,
        DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT,
        RECYCLE_BIN_ITEM_REQUIRED,
        RECYCLE_BIN_BATCHES_LIMITED_ITEMS,
        RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE,
        SYMLINK_REFUSED,
        REGULAR_FILE_REQUIRED,
        REPLACE_RECYCLE_BIN_UNAVAILABLE,
        VIEW_RECYCLE_BIN_PERMISSION_DENIED,
        RECYCLE_RESTORE_ALREADY_RUNNING,
        SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION,
        RECYCLE_RESTORE_PREVIEW_STALE,
        RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS,
        RECYCLE_ENTRY_NOT_FOUND,
        RECYCLE_OPERATION_ALREADY_RUNNING,
        LIBRARY_ACCESS_DENIED,
        PATH_OUTSIDE_LIBRARY_ROOT,
        RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION,
        EMPTYING_RECYCLE_BIN_ALREADY_RUNNING,
        TASK_FAILED,
        RUN_NOT_ACTIVE,
        RUN_NOT_CANCELLABLE,
        RUN_NOT_PAUSABLE,
        RUN_NOT_PAUSED,
        RUN_CANCEL_REQUESTED,
        RUN_CONTROL_DENIED,
        RUN_SHARED_CANCEL_DENIED,
        RUN_ABANDONED,
        RUN_CANCELLED,
    ];
}

pub mod events {
    /// You do not have access to this library.
    pub const LIBRARY_ACCESS_DENIED: &str = "EVENTS_LIBRARY_ACCESS_DENIED";
    /// No active plugin install progress for was not found.
    pub const ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND: &str =
        "EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND";
    /// Episode was not found.
    pub const EPISODE_NOT_FOUND: &str = "EVENTS_EPISODE_NOT_FOUND";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        LIBRARY_ACCESS_DENIED,
        ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND,
        EPISODE_NOT_FOUND,
    ];
}

/// Conditions of the one extraction a tracked download's archives get.
pub mod archive_extraction {
    /// Another import pass of the same download is extracting its archives,
    /// or its extraction folder is being cleared, now; this pass waits and
    /// is retried.
    pub const IN_PROGRESS: &str = "ARCHIVE_EXTRACTION_IN_PROGRESS";
    /// An extraction was found unfinished from an earlier run of Scryer; it
    /// does not count as a failed attempt, and its partial output is removed.
    pub const INTERRUPTED: &str = "ARCHIVE_EXTRACTION_INTERRUPTED";
    /// The download's workspace path is taken by a folder Scryer cannot prove
    /// it created for this extraction, so nothing is extracted there; the
    /// download is held until an operator retries the import.
    pub const WORKSPACE_OCCUPIED: &str = "ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED";
    /// The archive extraction failed; the archives are untouched.
    pub const FAILED: &str = "ARCHIVE_EXTRACTION_FAILED";
    /// The archives need a password none of the candidates supplied.
    pub const PASSWORD_REQUIRED: &str = "ARCHIVE_EXTRACTION_PASSWORD_REQUIRED";
    /// The extractor ran past its execution budget.
    pub const TIMED_OUT: &str = "ARCHIVE_EXTRACTION_TIMED_OUT";
    /// An earlier attempt failed and the next one is not due yet; this pass
    /// extracts nothing and is retried.
    pub const WAITING: &str = "ARCHIVE_EXTRACTION_WAITING";
    /// Every allowed attempt failed; no further attempt is made until an
    /// operator retries the import.
    pub const BLOCKED: &str = "ARCHIVE_EXTRACTION_BLOCKED";
    /// The extraction was blocked before the cause of its failures was
    /// recorded; it stays blocked until an operator retries the import.
    pub const HELD: &str = "ARCHIVE_EXTRACTION_HELD";
    pub const ALL: &[&str] = &[
        IN_PROGRESS,
        INTERRUPTED,
        WORKSPACE_OCCUPIED,
        FAILED,
        PASSWORD_REQUIRED,
        TIMED_OUT,
        WAITING,
        BLOCKED,
        HELD,
    ];

    #[cfg(test)]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("ARCHIVE_EXTRACTION_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

/// The kinds of download failure Scryer classifies itself, rather than
/// relaying the download client's report.
pub mod download_failure {
    /// The download holds nothing but executables. The release itself is bad,
    /// so it is blocked on every indexer rather than only the one that
    /// served it.
    pub const UNWANTED_EXECUTABLES: &str = "DOWNLOAD_FAILURE_UNWANTED_EXECUTABLES";
    /// A torrent of Scryer's own grab completed, and import took nothing from
    /// it: every file lost to the library, or its archives could not be
    /// extracted. It is failed so it seeds to its goal and is removed, and its
    /// scope is searched again.
    pub const IMPORT_REFUSED: &str = "DOWNLOAD_FAILURE_IMPORT_REFUSED";
    /// A torrent of Scryer's own grab made no download progress for the
    /// configured time.
    pub const STALLED: &str = "DOWNLOAD_FAILURE_STALLED";
    /// A torrent that stalled before it finished stays in the download client
    /// with its data: its seeding profile never removes, or the client reports
    /// it as private. Scryer does nothing more with it.
    pub const STALLED_ENTRY_KEPT: &str = "DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT";
    pub const ALL: &[&str] = &[
        UNWANTED_EXECUTABLES,
        IMPORT_REFUSED,
        STALLED,
        STALLED_ENTRY_KEPT,
    ];
}

/// Why Scryer itself wrote a blocklist entry. Stored as the entry's reason.
pub mod blocklist {
    /// The grab finished, but import refused its file as no better than the
    /// one the title already has, so grabbing it again would only repeat the
    /// download. The entry names no indexer.
    pub const IMPORT_NOT_AN_UPGRADE: &str = "BLOCKLIST_IMPORT_NOT_AN_UPGRADE";
    pub const ALL: &[&str] = &[IMPORT_NOT_AN_UPGRADE];
}

/// Why automatic grab admission refused a candidate, where the refusal has a
/// code of its own.
pub mod admission {
    /// The candidate beats the release already downloading for its scope, but
    /// an automatic grab is never submitted beside a download the client is
    /// still working, so it is refused before it is parked or sent.
    pub const QUEUED_ITEM_BLOCKS_UPGRADE: &str = "ADMISSION_QUEUED_ITEM_BLOCKS_UPGRADE";
    /// The candidate is the very release the title already holds, downloads
    /// or keeps waiting for another of its quality profiles, so it is not
    /// fetched a second time.
    pub const HELD_FOR_OTHER_PROFILE: &str = "ADMISSION_HELD_FOR_OTHER_PROFILE";
    /// The candidate sits in a better tier than the quality profile's
    /// archival quality, and the scope already holds a file, so the
    /// replacement is refused: replacements never go above the archival
    /// quality.
    pub const ABOVE_ARCHIVAL_QUALITY: &str = "ADMISSION_ABOVE_ARCHIVAL_QUALITY";
    pub const ALL: &[&str] = &[
        QUEUED_ITEM_BLOCKS_UPGRADE,
        HELD_FOR_OTHER_PROFILE,
        ABOVE_ARCHIVAL_QUALITY,
    ];
}

/// What the archive workspace health check reports. Each result carries its
/// counts as facts beside the sentence.
pub mod archive_workspace_health {
    /// Downloads' extraction workspaces hold scratch on disk; facts
    /// `workspaces` and `bytes`.
    pub const SCRATCH_IN_USE: &str = "ARCHIVE_WORKSPACE_SCRATCH_IN_USE";
    /// Downloads whose extraction failed on every attempt and waits for an
    /// operator retry; fact `blocked`.
    pub const EXTRACTIONS_BLOCKED: &str = "ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED";
    /// Entries in a library root's extraction folder that Scryer cannot
    /// prove it made, found by the last sweep and left in place; fact
    /// `unmarked`.
    pub const UNMARKED_ENTRIES: &str = "ARCHIVE_WORKSPACE_UNMARKED_ENTRIES";
    pub const ALL: &[&str] = &[SCRATCH_IN_USE, EXTRACTIONS_BLOCKED, UNMARKED_ENTRIES];

    #[cfg(test)]
    #[test]
    fn reasons_are_distinct_and_area_prefixed() {
        let mut seen = std::collections::HashSet::new();
        for reason in ALL {
            assert!(reason.starts_with("ARCHIVE_WORKSPACE_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
            assert!(seen.insert(reason));
        }
    }
}

pub mod disc;
#[cfg(test)]
mod released_codes_tests;

pub mod import {
    use super::disc::DiscImportReason;

    /// Cannot safely upgrade this file because no configured media root could be resolved.
    pub const MEDIA_ROOT_REQUIRED: &str = crate::ImportReason::MediaRootRequired.code();
    /// Refusing to upgrade because the old file is outside the current media roots; keep the old root configured until existing files are moved, replaced, or deleted.
    pub const PATH_OUTSIDE_LIBRARY_ROOT: &str = crate::ImportReason::PathOutsideLibraryRoot.code();
    /// Refusing to upgrade because no recycle bin settings could be resolved for the old file's root.
    pub const RECYCLE_BIN_CONFIG_REQUIRED: &str =
        crate::ImportReason::RecycleBinConfigRequired.code();
    /// Refusing to replace the old file during the upgrade because it is a symlink.
    pub const SYMLINK_REFUSED: &str = crate::ImportReason::SymlinkRefused.code();
    /// Refusing to replace the old file during the upgrade because it is not a regular file.
    pub const REGULAR_FILE_REQUIRED: &str = crate::ImportReason::RegularFileRequired.code();
    /// Refusing to upgrade because the recycle bin path is unsafe.
    pub const UPGRADE_RECYCLE_BIN_PATH_UNSAFE: &str =
        crate::ImportReason::UpgradeRecycleBinPathUnsafe.code();
    /// The destination holds something this import did not place: a file that appeared before the copy, or one in the way of restoring the old file's backup. Nothing there was replaced.
    pub const DESTINATION_OCCUPIED: &str = crate::ImportReason::DestinationOccupied.code();
    /// A script's trigger cannot be changed after it is created.
    pub const SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED: &str =
        crate::ImportReason::ScriptSTriggerCannotChangedAfterCreated.code();
    /// Script was not found.
    pub const SCRIPT_NOT_FOUND: &str = crate::ImportReason::ScriptNotFound.code();
    /// Scheduled scripts require a schedule.
    pub const SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE: &str =
        crate::ImportReason::ScheduledScriptsRequireSchedule.code();
    /// No arr source warmup result was not found.
    pub const ARR_SOURCE_WARMUP_RESULT_NOT_FOUND: &str =
        crate::ImportReason::ArrSourceWarmupResultNotFound.code();
    /// No prowlarr warmup result was not found.
    pub const PROWLARR_WARMUP_RESULT_NOT_FOUND: &str =
        crate::ImportReason::ProwlarrWarmupResultNotFound.code();
    /// External import setup secret draft cannot be empty; clear the draft instead.
    pub const EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY: &str =
        crate::ImportReason::ExternalImportSetupSecretDraftCannotEmpty.code();
    /// The external import setup supports at most 25 instance API keys.
    pub const EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS: &str =
        crate::ImportReason::ExternalImportSetupSecretDraftSupportsMostInstanceApiKeys.code();
    /// The external import setup supports at most 500 overrides of each kind.
    pub const EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST: &str =
        crate::ImportReason::ExternalImportSetupSecretDraftSupportsMost.code();
    /// Duplicate external import setup instanceId.
    pub const EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED: &str =
        crate::ImportReason::ExternalImportSetupInstanceidDuplicated.code();
    /// The external import setup lists the same entry more than once.
    pub const EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED: &str =
        crate::ImportReason::ExternalImportSetupDedupkeyDuplicated.code();
    /// An external import setup secret cannot be empty.
    pub const EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED: &str =
        crate::ImportReason::ExternalImportSetupSecretDraftRequired.code();
    /// An external import setup secret is too long.
    pub const EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE: &str =
        crate::ImportReason::ExternalImportSetupSecretDraftOutOfRange.code();
    /// The completed download has not been observed yet; release again once it has.
    pub const COMPLETED_DOWNLOAD_NOT_OBSERVED_YET: &str =
        crate::ImportReason::CompletedDownloadNotObservedYet.code();
    /// The grab this download came from could not be resolved; release again once it can.
    pub const GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED: &str =
        crate::ImportReason::GrabDownloadCameCouldNotResolved.code();
    /// Manual import path is not accessible.
    pub const MANUAL_IMPORT_PATH_UNAVAILABLE: &str =
        crate::ImportReason::ManualImportPathUnavailable.code();
    /// Manual import file must have a file name.
    pub const MANUAL_IMPORT_FILE_INVALID: &str =
        crate::ImportReason::ManualImportFileInvalid.code();
    /// Manual import source root is not accessible.
    pub const MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE: &str =
        crate::ImportReason::ManualImportSourceRootUnavailable.code();
    /// Manual import file is not accessible.
    pub const MANUAL_IMPORT_FILE_UNAVAILABLE: &str =
        crate::ImportReason::ManualImportFileUnavailable.code();
    /// Manual import file is outside the trusted source root.
    pub const MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT: &str =
        crate::ImportReason::ManualImportFileOutsideTrustedSourceRoot.code();
    /// Manual import source root is not a file or directory.
    pub const MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY: &str =
        crate::ImportReason::ManualImportSourceRootNotFileDirectory.code();
    /// Manual import file path is outside the trusted source root.
    pub const MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT: &str =
        crate::ImportReason::ManualImportFilePathOutsideTrustedSourceRoot.code();
    /// Manual import source is not a file.
    pub const MANUAL_IMPORT_SOURCE_NOT_FILE: &str =
        crate::ImportReason::ManualImportSourceNotFile.code();
    /// Disc import targets must exactly match its explicit episode mappings.
    pub const DISC_IMPORT_TARGETS_INVALID: &str =
        crate::ImportReason::DiscImportTargetsInvalid.code();
    /// Import was not found.
    pub const RESOURCE_NOT_FOUND: &str = crate::ImportReason::ResourceNotFound.code();
    /// Only failed or skipped imports can be retried.
    pub const STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED: &str =
        crate::ImportReason::StatusOnlyFailedSkippedImportsRetried.code();
    /// You do not have access to this library.
    pub const LIBRARY_ACCESS_DENIED: &str = crate::ImportReason::LibraryAccessDenied.code();
    /// This download is already being imported.
    pub const DOWNLOAD_ALREADY_BEING_IMPORTED: &str =
        crate::ImportReason::DownloadAlreadyBeingImported.code();
    /// The import changed while retry was requested; refresh its history.
    pub const CHANGED_WHILE_RETRY_REQUESTED: &str =
        crate::ImportReason::ChangedWhileRetryRequested.code();
    /// The manual import source is unavailable.
    pub const SOURCE_UNAVAILABLE: &str = crate::ImportReason::SourceUnavailable.code();
    /// The download is busy or the import changed; refresh and retry.
    pub const DOWNLOAD_BUSY_IMPORT_CHANGED: &str =
        crate::ImportReason::DownloadBusyImportChanged.code();
    /// An import of this download has no title to authorize its release against.
    pub const DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST: &str =
        crate::ImportReason::DownloadNoTitleAuthorizeReleaseAgainst.code();
    /// Releasing these sources also releases an import for a title you may not resolve imports for.
    pub const RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS: &str =
        crate::ImportReason::ReleasingTheseSourcesAlsoReleasesImportTitleMayNotResolveImports
            .code();
    /// This download has no stable identity yet; its sources stay held.
    pub const DOWNLOAD_NO_STABLE_IDENTITY_YET: &str =
        crate::ImportReason::DownloadNoStableIdentityYet.code();
    /// This download is still being imported; release its sources once that finishes.
    pub const DOWNLOAD_STILL_BEING_IMPORTED: &str =
        crate::ImportReason::DownloadStillBeingImported.code();
    /// This import is not holding its sources.
    pub const NOT_HOLDING_SOURCES: &str = crate::ImportReason::NotHoldingSources.code();
    /// The archive matched a title, but its extracted files could not be moved to the title's destination without copying.
    pub const ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING: &str =
        crate::ImportReason::ArchiveMatchedTitleButExtractedWorkspaceCouldNotMovedWithoutCopying
            .code();
    /// The archive matched a title but could not be extracted again under the title's destination.
    pub const ARCHIVE_REEXTRACTION_FAILED: &str =
        crate::ImportReason::ArchiveReextractionFailed.code();
    /// The manually chosen title is not the title this download was submitted for.
    pub const MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE: &str =
        crate::ImportReason::ManualTitleOutsideDurableScryerSubmissionTitle.code();
    /// Scene subtitle file count limit exceeded; workspace preserved.
    pub const SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED: &str =
        crate::ImportReason::SceneSubtitleFileCountLimitExceeded.code();
    /// Scene subtitle aggregate size limit exceeded; workspace preserved.
    pub const SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED: &str =
        crate::ImportReason::SceneSubtitleAggregateSizeLimitExceeded.code();
    /// Scene subtitle delivery context is unavailable.
    pub const SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE: &str =
        crate::ImportReason::SceneSubtitleDeliveryContextUnavailable.code();
    /// Imported video has no filename stem.
    pub const IMPORTED_VIDEO_NO_FILENAME_STEM: &str =
        crate::ImportReason::ImportedVideoNoFilenameStem.code();
    /// Imported video has no parent directory.
    pub const IMPORTED_VIDEO_NO_PARENT_DIRECTORY: &str =
        crate::ImportReason::ImportedVideoNoParentDirectory.code();
    /// Multiple scene subtitles map to the same destination; sources preserved.
    pub const MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION: &str =
        crate::ImportReason::MultipleSceneSubtitlesMapSameDestination.code();
    /// Scene subtitle staging workspace is unavailable.
    pub const SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE: &str =
        crate::ImportReason::SceneSubtitleStagingWorkspaceUnavailable.code();
    /// Insufficient disk allowance for scene subtitles; workspace preserved.
    pub const INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES: &str =
        crate::ImportReason::InsufficientDiskAllowanceSceneSubtitles.code();
    /// Scene subtitle lies outside its owned workspace.
    pub const SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE: &str =
        crate::ImportReason::SceneSubtitleLiesOutsideOwnedWorkspace.code();
    /// Scene subtitle workspace identity changed.
    pub const SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED: &str =
        crate::ImportReason::SceneSubtitleWorkspaceIdentityChanged.code();
    /// Invalid scene subtitle path component.
    pub const SCENE_SUBTITLE_PATH_COMPONENT_INVALID: &str =
        crate::ImportReason::SceneSubtitlePathComponentInvalid.code();
    /// Invalid scene subtitle path.
    pub const SCENE_SUBTITLE_PATH_INVALID: &str =
        crate::ImportReason::SceneSubtitlePathInvalid.code();
    /// Scene subtitle is not a regular file.
    pub const SCENE_SUBTITLE_NOT_REGULAR_FILE: &str =
        crate::ImportReason::SceneSubtitleNotRegularFile.code();
    /// Scene subtitle path has no filename.
    pub const SCENE_SUBTITLE_PATH_NO_FILENAME: &str =
        crate::ImportReason::SceneSubtitlePathNoFilename.code();
    /// Scene subtitle handle lies outside its owned workspace or is a reparse point.
    pub const SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT: &str =
        crate::ImportReason::SceneSubtitleHandleLiesOutsideOwnedWorkspaceReparsePoint.code();
    /// Scene subtitle handle path is invalid UTF-16.
    pub const SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16: &str =
        crate::ImportReason::SceneSubtitleHandlePathInvalidUtf16.code();
    /// Scene subtitle path contains a symlink.
    pub const SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK: &str =
        crate::ImportReason::SceneSubtitlePathContainsSymlink.code();
    /// Client-reported subtitle is a reparse point.
    pub const CLIENT_REPORTED_SUBTITLE_REPARSE_POINT: &str =
        crate::ImportReason::ClientReportedSubtitleReparsePoint.code();
    /// Client-reported subtitle is not a regular file.
    pub const CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE: &str =
        crate::ImportReason::ClientReportedSubtitleNotRegularFile.code();
    /// Scene subtitle directory nesting limit exceeded.
    pub const SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED: &str =
        crate::ImportReason::SceneSubtitleDirectoryNestingLimitExceeded.code();
    /// Scene subtitle directory entry limit exceeded.
    pub const SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED: &str =
        crate::ImportReason::SceneSubtitleDirectoryEntryLimitExceeded.code();
    /// Scene subtitle staging requires an owned archive workspace.
    pub const SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE: &str =
        crate::ImportReason::SceneSubtitleStagingRequiresOwnedArchiveWorkspace.code();
    /// Scene subtitle is not a bounded regular file.
    pub const SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE: &str =
        crate::ImportReason::SceneSubtitleNotBoundedRegularFile.code();
    /// Scene subtitle size limit exceeded.
    pub const SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED: &str =
        crate::ImportReason::SceneSubtitleSizeLimitExceeded.code();
    /// Scene subtitle destination already exists with different contents; source preserved.
    pub const SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS: &str =
        crate::ImportReason::SceneSubtitleDestinationAlreadyExistsDifferentContents.code();
    /// The import record conflicts with its completed source identity; use manual import.
    pub const RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY: &str =
        crate::ImportReason::RecordConflictsCompletedSourceIdentity.code();
    /// The completed source has no trustworthy download identity; use manual import.
    pub const COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY: &str =
        crate::ImportReason::CompletedSourceNoTrustworthyDownloadIdentity.code();
    /// The client job ID now belongs to a different download; use manual import for the retained files.
    pub const CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD: &str =
        crate::ImportReason::ClientJobIdNowBelongsDifferentDownload.code();
    /// This import retry is already running or awaiting reconciliation.
    pub const RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION: &str =
        crate::ImportReason::RetryAlreadyRunningAwaitingReconciliation.code();
    /// The download failed; retry the download before importing.
    pub const DOWNLOAD_FAILED: &str = crate::ImportReason::DownloadFailed.code();
    /// The download is already settled; refresh its history.
    pub const DOWNLOAD_ALREADY_SETTLED: &str = crate::ImportReason::DownloadAlreadySettled.code();
    /// The download client configuration no longer matches this source; use manual import.
    pub const DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE: &str =
        crate::ImportReason::DownloadClientConfigurationNoLongerMatchesSource.code();
    /// The client returned a different download identity; refresh and retry.
    pub const CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY: &str =
        crate::ImportReason::ClientReturnedDifferentDownloadIdentity.code();
    /// The client does not report a completed download; import retry cannot restart a failed or active download.
    pub const CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD: &str =
        crate::ImportReason::ClientDoesNotReportCompletedDownload.code();
    /// The client's current download state could not be established; try again when its history is available.
    pub const DOWNLOAD_STATE_UNAVAILABLE: &str =
        crate::ImportReason::DownloadStateUnavailable.code();
    /// No completed import attempt is available to retry; use manual import.
    pub const NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE: &str =
        crate::ImportReason::NoCompletedImportAttemptUnavailable.code();
    /// A newer import attempt owns this download; refresh its history.
    pub const NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD: &str =
        crate::ImportReason::NewerImportAttemptOwnsDownload.code();
    /// Retry import record was not found.
    pub const RETRY_IMPORT_RECORD_NOT_FOUND: &str =
        crate::ImportReason::RetryImportRecordNotFound.code();
    /// This download is awaiting import retry reconciliation.
    pub const DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION: &str =
        crate::ImportReason::DownloadAwaitingImportRetryReconciliation.code();
    /// Media file was not found.
    pub const MEDIA_FILE_NOT_FOUND: &str = crate::ImportReason::MediaFileNotFound.code();
    /// Saved disc selection changed before import metadata was published.
    pub const SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED: &str =
        crate::ImportReason::SavedDiscSelectionChangedBeforeImportMetadataPublished.code();
    /// Media file changed before import metadata was published.
    pub const MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED: &str =
        crate::ImportReason::MediaFileChangedBeforeImportMetadataPublished.code();
    /// Archive extraction requires a resolved import destination before staging output.
    pub const ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT: &str =
        crate::ImportReason::ArchiveExtractionRequiresResolvedImportDestinationBeforeStagingOutput
            .code();
    /// The archive holds archives nested more than 2 levels deep.
    pub const ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP: &str =
        crate::ImportReason::ArchiveHoldsArchivesNestedMoreLevelsDeep.code();
    /// The archive holds more than 16 nested archives.
    pub const ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES: &str =
        crate::ImportReason::ArchiveHoldsMoreNestedArchives.code();
    /// The archive output directory is not inside the staging workspace.
    pub const ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE: &str =
        crate::ImportReason::ArchiveOutputDirectoryNotInsideStagingWorkspace.code();
    /// The archive staging output directory is not empty.
    pub const ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY: &str =
        crate::ImportReason::ArchiveStagingOutputDirectoryNotEmpty.code();
    /// The archive source lies inside its own extraction output.
    pub const ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT: &str =
        crate::ImportReason::ArchiveSourceLiesInsideOwnExtractionOutput.code();
    /// Archive source must not be a symlink.
    pub const ARCHIVE_SOURCE_SYMLINK_FORBIDDEN: &str =
        crate::ImportReason::ArchiveSourceSymlinkForbidden.code();
    /// The download holds more than 256 archive sets.
    pub const DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS: &str =
        crate::ImportReason::DownloadHoldsMoreArchiveSets.code();
    /// Archive source metadata exceeds entry limit.
    pub const ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT: &str =
        crate::ImportReason::ArchiveSourceMetadataExceedsEntryLimit.code();
    /// Archive source metadata must identify a regular file.
    pub const ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE: &str =
        crate::ImportReason::ArchiveSourceMetadataMustIdentifyRegularFile.code();
    /// Archive source metadata escapes its source directory.
    pub const ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY: &str =
        crate::ImportReason::ArchiveSourceMetadataEscapesSourceDirectory.code();
    /// The archive plugin does not support extracting this archive format.
    pub const ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION: &str =
        crate::ImportReason::ArchivePluginDoesNotSupportExtraction.code();
    /// Archive plugin manifest output is not a regular file.
    pub const ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE: &str =
        crate::ImportReason::ArchivePluginManifestOutputNotRegularFile.code();
    /// The archive plugin's manifest lists a different size for an extracted file.
    pub const ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH: &str =
        crate::ImportReason::ArchivePluginManifestSizeMismatch.code();
    /// Archive plugin output contains too many entries.
    pub const ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES: &str =
        crate::ImportReason::ArchivePluginOutputContainsTooManyEntries.code();
    /// Archive plugin output contains a symlink.
    pub const ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK: &str =
        crate::ImportReason::ArchivePluginOutputContainsSymlink.code();
    /// Archive plugin output contains too many directories.
    pub const ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES: &str =
        crate::ImportReason::ArchivePluginOutputContainsTooManyDirectories.code();
    /// Archive plugin output is not a regular file.
    pub const ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE: &str =
        crate::ImportReason::ArchivePluginOutputNotRegularFile.code();
    /// Archive plugin output contains too many files.
    pub const ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES: &str =
        crate::ImportReason::ArchivePluginOutputContainsTooManyFiles.code();
    /// Archive plugin output is too large.
    pub const ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE: &str =
        crate::ImportReason::ArchivePluginOutputTooLarge.code();
    /// The archive plugin's output exceeds the 2 TiB limit.
    pub const ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES: &str =
        crate::ImportReason::ArchivePluginOutputExceedsBytes.code();
    /// Unsafe archive entry path.
    pub const UNSAFE_ARCHIVE_ENTRY_PATH: &str = crate::ImportReason::UnsafeArchiveEntryPath.code();
    /// Archive entry escapes extraction directory.
    pub const ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY: &str =
        crate::ImportReason::ArchiveEntryEscapesExtractionDirectory.code();
    /// Archive source is not a regular directory.
    pub const ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY: &str =
        crate::ImportReason::ArchiveSourceNotRegularDirectory.code();
    /// Archive discovery entry limit exceeded.
    pub const ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED: &str =
        crate::ImportReason::ArchiveDiscoveryEntryLimitExceeded.code();
    /// Archive discovery directory or depth limit exceeded.
    pub const ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED: &str =
        crate::ImportReason::ArchiveDiscoveryDirectoryDepthLimitExceeded.code();
    /// Manual import source has a conflicting canonical download identity.
    pub const MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY: &str =
        crate::ImportReason::ManualImportSourceConflictingCanonicalDownloadIdentity.code();
    /// Manual import title does not match the Scryer submission that grabbed this download.
    pub const MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD: &str =
        crate::ImportReason::ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload.code();
    /// Extracted archive workspace is not accessible.
    pub const EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE: &str =
        crate::ImportReason::ExtractedArchiveWorkspaceUnavailable.code();
    /// Disc selection cannot include a separate episode or series-movie target.
    pub const DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET: &str =
        crate::ImportReason::DiscSelectionCannotIncludeSeparateEpisodeSeriesMovieTarget.code();
    /// Invalid disc selection or mapping limit exceeded.
    pub const DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID: &str =
        crate::ImportReason::DiscSelectionMappingLimitExceededInvalid.code();
    /// Disc titles require distinct, explicit single-episode mappings.
    pub const DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS: &str =
        crate::ImportReason::DiscTitlesRequireDistinctExplicitSingleEpisodeMappings.code();
    /// Episodic discs require playback-title mappings; movie discs cannot map episodes.
    pub const EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS: &str =
        crate::ImportReason::EpisodicDiscsRequirePlaybackTitleMappings.code();
    /// Manual import mapping requires episode_id or series_movie_link_id.
    pub const MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID: &str =
        crate::ImportReason::ManualImportMappingRequiresEpisodeIdSeriesMovieLinkId.code();
    /// Manual import mapping cannot include both episode_id and series_movie_link_id.
    pub const MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID: &str =
        crate::ImportReason::ManualImportMappingCannotIncludeBothEpisodeIdSeriesMovieLinkId.code();
    /// At least one manual import candidate is required.
    pub const MANUAL_IMPORT_CANDIDATE_REQUIRED: &str =
        crate::ImportReason::ManualImportCandidateRequired.code();
    /// Manual import candidate id is required.
    pub const MANUAL_IMPORT_CANDIDATE_ID_REQUIRED: &str =
        crate::ImportReason::ManualImportCandidateIdRequired.code();
    /// Manual import candidate ids must be unique.
    pub const MANUAL_IMPORT_CANDIDATE_IDS_INVALID: &str =
        crate::ImportReason::ManualImportCandidateIdsInvalid.code();
    /// Manual import episode target is unavailable.
    pub const MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE: &str =
        crate::ImportReason::ManualImportEpisodeTargetUnavailable.code();
    /// A manual import episode target does not belong to this title.
    pub const MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE: &str =
        crate::ImportReason::ManualImportEpisodeTargetDoesNotBelongTitle.code();
    /// Manual import series movie target is unavailable.
    pub const MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE: &str =
        crate::ImportReason::ManualImportSeriesMovieTargetUnavailable.code();
    /// A manual import series movie target does not belong to this title.
    pub const MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE: &str =
        crate::ImportReason::ManualImportSeriesMovieTargetDoesNotBelongTitle.code();
    /// Manual import source root is required.
    pub const MANUAL_IMPORT_SOURCE_ROOT_REQUIRED: &str =
        crate::ImportReason::ManualImportSourceRootRequired.code();
    /// A mapped disc episode no longer belongs to the import title.
    pub const MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE: &str =
        crate::ImportReason::MappedDiscEpisodeNoLongerBelongsImportTitle.code();
    /// Manual import request is missing an actor.
    pub const MANUAL_IMPORT_REQUEST_MISSING_ACTOR: &str =
        crate::ImportReason::ManualImportRequestMissingActor.code();
    /// Manual import request actor no longer exists.
    pub const MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS: &str =
        crate::ImportReason::ManualImportRequestActorNoLongerExists.code();
    /// Cleanup locator is reused or identity is ambiguous.
    pub const CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS: &str =
        crate::ImportReason::CleanupLocatorReusedIdentityAmbiguous.code();
    /// The download client's completed download is unavailable for payload cleanup.
    pub const DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND: &str =
        crate::ImportReason::DownloadClientCompletedDownloadNotFound.code();
    /// The download payload directory has too many entries to inventory safely.
    pub const DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY: &str =
        crate::ImportReason::DownloadPayloadDirectoryTooManyEntriesInventorySafely.code();
    /// The download payload directory is no longer a real directory.
    pub const DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY: &str =
        crate::ImportReason::DownloadPayloadDirectoryNoLongerRealDirectory.code();
    /// A download payload inventory entry is not a safe relative path.
    pub const DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH: &str =
        crate::ImportReason::DownloadPayloadInventoryEntryNotSafeRelativePath.code();
    /// NZBGet cleanup identity changed.
    pub const NZBGET_CLEANUP_IDENTITY_CHANGED: &str =
        crate::ImportReason::NzbgetCleanupIdentityChanged.code();
    /// Nzbget terminal cleanup metadata is unavailable was not found.
    pub const NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND: &str =
        crate::ImportReason::NzbgetTerminalCleanupMetadataNotFound.code();
    /// NZBGet native deletion path is unverified.
    pub const NZBGET_NATIVE_DELETION_PATH_UNVERIFIED: &str =
        crate::ImportReason::NzbgetNativeDeletionPathUnverified.code();
    /// NZBGet native deletion parent is unavailable.
    pub const NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE: &str =
        crate::ImportReason::NzbgetNativeDeletionParentUnavailable.code();
    /// NZBGet history removal would delete retained or unverified data.
    pub const NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA: &str =
        crate::ImportReason::NzbgetHistoryRemovalWouldDeleteRetainedUnverifiedData.code();
    /// Download client payload cleanup requires a configured client id.
    pub const DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID: &str =
        crate::ImportReason::DownloadClientPayloadCleanupRequiresConfiguredClientId.code();
    /// Download client was not found.
    pub const DOWNLOAD_CLIENT_NOT_FOUND: &str = crate::ImportReason::DownloadClientNotFound.code();
    /// Download client path mapping has an unusable local root.
    pub const DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT: &str =
        crate::ImportReason::DownloadClientPathMappingUnusableLocalRoot.code();
    /// Download client payload path must be absolute.
    pub const DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID: &str =
        crate::ImportReason::DownloadClientPayloadPathInvalid.code();
    /// Download client payload path must not be a filesystem root or contain traversal.
    pub const PAYLOAD_PATH_UNSAFE: &str = crate::ImportReason::PayloadPathUnsafe.code();
    /// Refusing to delete the download client's output root.
    pub const CLEANUP_TARGET_IS_OUTPUT_ROOT: &str =
        crate::ImportReason::CleanupTargetIsOutputRoot.code();
    /// Payload overlaps a recycle root.
    pub const PAYLOAD_OVERLAPS_RECYCLE_ROOT: &str =
        crate::ImportReason::PayloadOverlapsRecycleRoot.code();
    /// Refusing to delete the download client payload because it overlaps a configured library root.
    pub const CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT: &str =
        crate::ImportReason::CleanupTargetOverlapsLibraryRoot.code();
    /// File payload cleanup requires durable job ownership.
    pub const FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP: &str =
        crate::ImportReason::FilePayloadCleanupRequiresDurableJobOwnership.code();
    /// File payload ownership is unverified; retaining source and client entry.
    pub const FILE_PAYLOAD_OWNERSHIP_UNVERIFIED: &str =
        crate::ImportReason::FilePayloadOwnershipUnverified.code();
    /// File payload changed since import; retaining source and client entry.
    pub const FILE_PAYLOAD_CHANGED_SINCE_IMPORT: &str =
        crate::ImportReason::FilePayloadChangedSinceImport.code();
    /// Payload directory ownership is unverified; refusing shared-directory deletion.
    pub const PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED: &str =
        crate::ImportReason::PayloadDirectoryOwnershipUnverified.code();
    /// The download client payload path is not a file, directory, or symlink.
    pub const DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK: &str =
        crate::ImportReason::DownloadClientPayloadPathNotFileDirectorySymlink.code();
    /// The download client payload cleanup checkpoint is not a directory.
    pub const DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY: &str =
        crate::ImportReason::DownloadClientPayloadCleanupCheckpointNotDirectory.code();
    /// The download client payload path is outside the client's output root.
    pub const DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT: &str =
        crate::ImportReason::DownloadClientPayloadPathOutsideOutputRoot.code();
    /// The download client payload path passes through a symlink.
    pub const DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK: &str =
        crate::ImportReason::DownloadClientPayloadPathTraversesSymlink.code();
    /// You do not have access to any libraries.
    pub const DO_NOT_ACCESS_ANY_LIBRARIES: &str =
        crate::ImportReason::DoNotAccessAnyLibraries.code();
    /// Active import stream was not found.
    pub const ACTIVE_IMPORT_STREAM_NOT_FOUND: &str =
        crate::ImportReason::ActiveImportStreamNotFound.code();
    /// The import is no longer cancellable.
    pub const UNAVAILABLE: &str = crate::ImportReason::Unavailable.code();
    /// The recorded cleanup state is invalid.
    pub const CLEANUP_STATE_INVALID: &str = crate::ImportReason::CleanupStateInvalid.code();
    /// The recorded cleanup has no valid routing attribution.
    pub const CLEANUP_ATTRIBUTION_MISSING: &str =
        crate::ImportReason::CleanupAttributionMissing.code();
    /// The source file was not found.
    pub const FILE_NOT_FOUND: &str = crate::ImportReason::FileNotFound.code();
    /// The filesystem denied access to the import.
    pub const PERMISSION_DENIED: &str = crate::ImportReason::PermissionDenied.code();
    /// There is not enough disk space to import the file.
    pub const DISK_FULL: &str = crate::ImportReason::DiskFull.code();
    /// The filesystem operation failed.
    pub const IO_FAILED: &str = crate::ImportReason::IoFailed.code();
    /// The episode was not found.
    pub const EPISODE_NOT_FOUND: &str = crate::ImportReason::EpisodeNotFound.code();
    /// The episode could not be loaded.
    pub const EPISODE_LOOKUP_FAILED: &str = crate::ImportReason::EpisodeLookupFailed.code();
    /// The source download failed.
    pub const SOURCE_JOB_FAILED: &str = crate::ImportReason::SourceJobFailed.code();
    /// The existing destination is the source's own entry, so removing the source would remove the only copy. Nothing was removed. An import of a download ends on that file, and the client may remove its entry but not its data; the import is held only when that could not be recorded.
    pub const DESTINATION_IS_SOURCE: &str = crate::ImportReason::DestinationIsSource.code();
    /// Could not tell whether the existing destination, or the library file a re-run found already imported, is the source's own entry: a read failed, the source could not be set aside or its set-aside name was taken, or it could not be put back. Nothing was removed. An import that holds no sources fails and is retried; it stops for reconciliation where it holds its sources, or where a set-aside source could not be put back at its name, which [`KEPT_PATH_FACT`] then names.
    pub const DESTINATION_ALIAS_UNKNOWN: &str = crate::ImportReason::DestinationAliasUnknown.code();
    /// A copy that failed was kept at its destination, named by [`KEPT_PATH_FACT`], because the source no longer holds the file.
    pub const COPY_KEPT_SOURCE_GONE: &str = crate::ImportReason::CopyKeptSourceGone.code();
    /// A file this import did not record already holds the destination name, and its content is not the source's at the operator's verification depth. Both files were kept.
    pub const DESTINATION_CONTENT_DIFFERS: &str =
        crate::ImportReason::DestinationContentDiffers.code();
    /// The library file an import would replace could not be compared with the source, so it was left in place and the import is retried.
    pub const INCUMBENT_IDENTITY_UNDECIDED: &str =
        crate::ImportReason::IncumbentIdentityUndecided.code();
    /// Automatic import of a download ran several passes in a row that ended the same way and imported nothing new, so it stopped retrying. Retrying the import starts the count again.
    pub const RETRY_LIMIT_REACHED: &str = crate::ImportReason::RetryLimitReached.code();
    /// The library file a re-run would replace was placed by this same download, so it was kept and counted as already present.
    pub const INCUMBENT_PLACED_BY_THIS_DOWNLOAD: &str =
        crate::ImportReason::IncumbentPlacedByThisDownload.code();
    /// An extra video beside the download's episode names no episode; it was left in the download and not imported.
    pub const UNPARSEABLE_EPISODE_MEMBER: &str =
        crate::ImportReason::UnparseableEpisodeMember.code();
    /// A file's number resolved to one episode, but its name carries the title of exactly one other episode of the series and not that episode's own, so it is held for manual import rather than filed by number or remapped.
    pub const EPISODE_TITLE_NAMES_ANOTHER_EPISODE: &str =
        crate::ImportReason::EpisodeTitleNamesAnotherEpisode.code();
    /// The destination folder no longer resolved to the folder the import approved once the file was placed, so the placed file was not catalogued and the import is retried.
    pub const DESTINATION_PARENT_CHANGED: &str =
        crate::ImportReason::DestinationParentChanged.code();
    /// Preparing to replace the library file failed, so the new file was not placed and the existing file was kept.
    pub const UPGRADE_PREPARATION_FAILED: &str =
        crate::ImportReason::UpgradePreparationFailed.code();
    /// A manual-import verdict request named more files, or more episodes for one file, than one request may carry.
    pub const MANUAL_IMPORT_VERDICT_REQUEST_TOO_LARGE: &str =
        crate::ImportReason::ManualImportVerdictRequestTooLarge.code();
    /// The library file an upgrade would replace is kept for another quality profile of the title, so it was left in place.
    pub const INCUMBENT_OTHER_QUALITY_PROFILE: &str =
        crate::ImportReason::IncumbentOtherQualityProfile.code();
    /// The import's destination path is already catalogued for another quality profile of the title.
    pub const DESTINATION_OTHER_QUALITY_PROFILE: &str =
        crate::ImportReason::DestinationOtherQualityProfile.code();
    /// The import names a quality profile the title does not have, or no longer has, so it is held for manual import.
    pub const QUALITY_PROFILE_NOT_ON_TITLE: &str =
        crate::ImportReason::QualityProfileNotOnTitle.code();
    /// The disc does not say which of its titles is the film: no title, too many, several of similar length, or a DVD title whose play order, and so whose length, is not known. Carries [`DISC_CANDIDATE_COUNT_FACT`] and [`DISC_TOP_DURATIONS_FACT`], and [`DISC_TITLE_FACT`] for such a DVD title.
    pub const DISC_TITLE_UNCLEAR: &str = DiscImportReason::TitleUnclear.code();
    /// The chosen title's stream list is not the same for every clip it plays, names a stream that cannot be carried over, or (on a DVD) has subpictures without a palette or a video object file missing from the folder. Carries [`DISC_PLAY_ITEM_FACT`], [`DISC_STREAM_CATEGORY_FACT`] and [`DISC_STREAM_POSITION_FACT`].
    pub const DISC_STREAMS_UNCLEAR: &str = DiscImportReason::StreamsUnclear.code();
    /// A title long enough to be the film is still scrambled. Carries [`DISC_TITLE_FACT`].
    pub const DISC_SCRAMBLED: &str = DiscImportReason::Scrambled.code();
    /// The disc's index or one of its playlists is missing or cannot be read. Carries [`DISC_TITLE_FACT`] when a playlist is the cause.
    pub const DISC_NAVIGATION_INCOMPLETE: &str = DiscImportReason::NavigationIncomplete.code();
    /// The title that would be the film has more than one camera angle. Carries [`DISC_ANGLE_COUNT_FACT`].
    pub const DISC_MULTI_ANGLE: &str = DiscImportReason::MultiAngle.code();
    /// The disc starts its titles from Java programs and no disc lookup named the film's title.
    pub const DISC_BDJ_UNRESOLVED: &str = DiscImportReason::BdjUnresolved.code();
    /// The only titles long enough to be the film hold on a still or wait for input. Carries [`DISC_TITLE_FACT`].
    pub const DISC_STILL_OR_INTERACTIVE: &str = DiscImportReason::StillOrInteractive.code();
    /// The disc is not a Blu-ray or a DVD, so it cannot be turned into one movie file. Carries [`DISC_FORMAT_FACT`].
    pub const DISC_FORMAT_UNSUPPORTED: &str = DiscImportReason::FormatUnsupported.code();
    /// The disc's film is clear and its quality profile names a transcode profile, so a transcode job turns it into one Matroska file; the import is processing until that job places it.
    pub const DISC_REMUX_QUEUED: &str = DiscImportReason::RemuxQueued.code();
    /// The transcode job that copied the disc's film ended without placing it: it failed, was refused or was cancelled. The import is held as it was before the copy, for the operator to copy it again or pick a title in Manual Import; the result's `disc_copy_end` carries the job and its own reason.
    pub const DISC_REMUX_ENDED: &str = DiscImportReason::RemuxEnded.code();
    /// The disc's film is clear, but the title's quality profile names no transcode profile, so nothing can turn the disc into one file and the import is held.
    pub const DISC_NO_REMUX_POLICY: &str = DiscImportReason::NoRemuxPolicy.code();
    /// A play item of the chosen title starts or ends inside a program sequence of its clip other than the one it plays, or a DVD cell of it has no presentation times, so it cannot be copied as one byte range. Carries [`DISC_PLAY_ITEM_FACT`].
    pub const DISC_SEAM_UNALIGNED: &str = DiscImportReason::SeamUnaligned.code();
    /// The chosen title needs more byte ranges than one source carries, or a range that does not fit in 64 bits.
    pub const DISC_LAYOUT_TOO_LARGE: &str = DiscImportReason::LayoutTooLarge.code();
    /// The chosen title has a Dolby Vision enhancement layer that cannot be carried: it does not play exactly one layer path over the same clips as the title, or a clip does not hold exactly one layer stream on the same packet id. The title is held rather than copied without it. Carries [`DISC_DOLBY_VISION_CHECK_FACT`], and [`DISC_PLAY_ITEM_FACT`] when one play item is the cause.
    pub const DISC_DOLBY_VISION_UNCLEAR: &str = DiscImportReason::DolbyVisionUnclear.code();
    /// The chosen title has Dolby Vision and the transcode profile would lose it: the profile copies the video and converts the audio, or it keeps Dolby Vision but encodes with settings that rule out every encoder that writes it (GPU only, a pinned encoder other than SVT-AV1, libaom or x265, or 8 bits). A profile that copies every track, or encodes to 10-bit AV1 with SVT-AV1 or libaom or to 10-bit HEVC with x265, keeps it, so the title is held rather than written without it.
    pub const DISC_DOLBY_VISION_NEEDS_REMUX: &str = DiscImportReason::DolbyVisionNeedsRemux.code();
    /// Another title of this download's disc, or the title of another of its discs, is already being copied into a movie file for this import, so this pick was not copied.
    pub const DISC_OTHER_TITLE_QUEUED: &str = DiscImportReason::OtherTitleQueued.code();
    /// This download's disc import already placed a movie file copied from the disc, so no other pick of the download is queued or copied. The library file is kept.
    pub const DISC_TITLE_ALREADY_PLACED: &str = DiscImportReason::TitleAlreadyPlaced.code();
    /// The download is a Blu-ray folder, but the host that runs Scryer turned transcoding off with `SCRYER_DISABLE_TRANSCODING`, so nothing can turn the disc into a movie file and the import is held for review. The download and its files are kept.
    pub const DISC_TRANSCODING_DISABLED: &str = DiscImportReason::TranscodingDisabled.code();
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        DISC_TITLE_UNCLEAR,
        DISC_STREAMS_UNCLEAR,
        DISC_SCRAMBLED,
        DISC_NAVIGATION_INCOMPLETE,
        DISC_MULTI_ANGLE,
        DISC_BDJ_UNRESOLVED,
        DISC_STILL_OR_INTERACTIVE,
        DISC_FORMAT_UNSUPPORTED,
        DISC_REMUX_QUEUED,
        DISC_REMUX_ENDED,
        DISC_NO_REMUX_POLICY,
        DISC_SEAM_UNALIGNED,
        DISC_LAYOUT_TOO_LARGE,
        DISC_DOLBY_VISION_UNCLEAR,
        DISC_DOLBY_VISION_NEEDS_REMUX,
        DISC_OTHER_TITLE_QUEUED,
        DISC_TITLE_ALREADY_PLACED,
        DISC_TRANSCODING_DISABLED,
        INCUMBENT_OTHER_QUALITY_PROFILE,
        DESTINATION_OTHER_QUALITY_PROFILE,
        QUALITY_PROFILE_NOT_ON_TITLE,
        MANUAL_IMPORT_VERDICT_REQUEST_TOO_LARGE,
        INCUMBENT_IDENTITY_UNDECIDED,
        RETRY_LIMIT_REACHED,
        INCUMBENT_PLACED_BY_THIS_DOWNLOAD,
        UNPARSEABLE_EPISODE_MEMBER,
        EPISODE_TITLE_NAMES_ANOTHER_EPISODE,
        DESTINATION_PARENT_CHANGED,
        UPGRADE_PREPARATION_FAILED,
        MEDIA_ROOT_REQUIRED,
        PATH_OUTSIDE_LIBRARY_ROOT,
        RECYCLE_BIN_CONFIG_REQUIRED,
        SYMLINK_REFUSED,
        REGULAR_FILE_REQUIRED,
        UPGRADE_RECYCLE_BIN_PATH_UNSAFE,
        DESTINATION_OCCUPIED,
        SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED,
        SCRIPT_NOT_FOUND,
        SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE,
        ARR_SOURCE_WARMUP_RESULT_NOT_FOUND,
        PROWLARR_WARMUP_RESULT_NOT_FOUND,
        EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY,
        EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS,
        EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST,
        EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED,
        EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED,
        EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED,
        EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE,
        COMPLETED_DOWNLOAD_NOT_OBSERVED_YET,
        GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED,
        MANUAL_IMPORT_PATH_UNAVAILABLE,
        MANUAL_IMPORT_FILE_INVALID,
        MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE,
        MANUAL_IMPORT_FILE_UNAVAILABLE,
        MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT,
        MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY,
        MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT,
        MANUAL_IMPORT_SOURCE_NOT_FILE,
        DISC_IMPORT_TARGETS_INVALID,
        RESOURCE_NOT_FOUND,
        STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED,
        LIBRARY_ACCESS_DENIED,
        DOWNLOAD_ALREADY_BEING_IMPORTED,
        CHANGED_WHILE_RETRY_REQUESTED,
        SOURCE_UNAVAILABLE,
        DOWNLOAD_BUSY_IMPORT_CHANGED,
        DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST,
        RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS,
        DOWNLOAD_NO_STABLE_IDENTITY_YET,
        DOWNLOAD_STILL_BEING_IMPORTED,
        NOT_HOLDING_SOURCES,
        ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING,
        ARCHIVE_REEXTRACTION_FAILED,
        MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE,
        SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED,
        SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED,
        SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE,
        IMPORTED_VIDEO_NO_FILENAME_STEM,
        IMPORTED_VIDEO_NO_PARENT_DIRECTORY,
        MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION,
        SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE,
        INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES,
        SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE,
        SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED,
        SCENE_SUBTITLE_PATH_COMPONENT_INVALID,
        SCENE_SUBTITLE_PATH_INVALID,
        SCENE_SUBTITLE_NOT_REGULAR_FILE,
        SCENE_SUBTITLE_PATH_NO_FILENAME,
        SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT,
        SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16,
        SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK,
        CLIENT_REPORTED_SUBTITLE_REPARSE_POINT,
        CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE,
        SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED,
        SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED,
        SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE,
        SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE,
        SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED,
        SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS,
        RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY,
        COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY,
        CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD,
        RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION,
        DOWNLOAD_FAILED,
        DOWNLOAD_ALREADY_SETTLED,
        DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE,
        CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY,
        CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD,
        DOWNLOAD_STATE_UNAVAILABLE,
        NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE,
        NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD,
        RETRY_IMPORT_RECORD_NOT_FOUND,
        DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION,
        MEDIA_FILE_NOT_FOUND,
        SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED,
        MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED,
        ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT,
        ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP,
        ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES,
        ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE,
        ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY,
        ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT,
        ARCHIVE_SOURCE_SYMLINK_FORBIDDEN,
        DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS,
        ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT,
        ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE,
        ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY,
        ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION,
        ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE,
        ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH,
        ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES,
        ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK,
        ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES,
        ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE,
        ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES,
        ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE,
        ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES,
        UNSAFE_ARCHIVE_ENTRY_PATH,
        ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY,
        ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY,
        ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED,
        ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED,
        MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY,
        MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD,
        EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE,
        DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET,
        DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID,
        DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS,
        EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS,
        MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID,
        MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID,
        MANUAL_IMPORT_CANDIDATE_REQUIRED,
        MANUAL_IMPORT_CANDIDATE_ID_REQUIRED,
        MANUAL_IMPORT_CANDIDATE_IDS_INVALID,
        MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE,
        MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE,
        MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE,
        MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE,
        MANUAL_IMPORT_SOURCE_ROOT_REQUIRED,
        MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE,
        MANUAL_IMPORT_REQUEST_MISSING_ACTOR,
        MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS,
        CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS,
        DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND,
        DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY,
        DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY,
        DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH,
        NZBGET_CLEANUP_IDENTITY_CHANGED,
        NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND,
        NZBGET_NATIVE_DELETION_PATH_UNVERIFIED,
        NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE,
        NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA,
        DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID,
        DOWNLOAD_CLIENT_NOT_FOUND,
        DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT,
        DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID,
        PAYLOAD_PATH_UNSAFE,
        CLEANUP_TARGET_IS_OUTPUT_ROOT,
        PAYLOAD_OVERLAPS_RECYCLE_ROOT,
        CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT,
        FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP,
        FILE_PAYLOAD_OWNERSHIP_UNVERIFIED,
        FILE_PAYLOAD_CHANGED_SINCE_IMPORT,
        PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED,
        DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK,
        DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY,
        DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT,
        DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK,
        DO_NOT_ACCESS_ANY_LIBRARIES,
        ACTIVE_IMPORT_STREAM_NOT_FOUND,
        UNAVAILABLE,
        CLEANUP_STATE_INVALID,
        CLEANUP_ATTRIBUTION_MISSING,
        FILE_NOT_FOUND,
        PERMISSION_DENIED,
        DISK_FULL,
        IO_FAILED,
        EPISODE_NOT_FOUND,
        EPISODE_LOOKUP_FAILED,
        SOURCE_JOB_FAILED,
        DESTINATION_IS_SOURCE,
        DESTINATION_ALIAS_UNKNOWN,
        COPY_KEPT_SOURCE_GONE,
        DESTINATION_CONTENT_DIFFERS,
    ];

    /// The path where a failed copy was kept.
    pub const KEPT_PATH_FACT: &str = "keptPath";
    /// The quality profile key a refusal is about; empty for the main profile.
    pub const PROFILE_SLOT_FACT: &str = "profileSlot";

    /// How many titles on the disc are long enough to be the film.
    pub const DISC_CANDIDATE_COUNT_FACT: &str = "discCandidateCount";
    /// The durations of the two longest such titles, in whole seconds, longest first.
    pub const DISC_TOP_DURATIONS_FACT: &str = "discTopDurationsSeconds";
    /// The disc title a hold is about, by its playlist id.
    pub const DISC_TITLE_FACT: &str = "discTitle";
    /// The position, from 0, of the play item whose stream list is the cause.
    pub const DISC_PLAY_ITEM_FACT: &str = "discPlayItem";
    /// The stream list a hold is about: `video`, `audio`, `subtitle` or `table`.
    pub const DISC_STREAM_CATEGORY_FACT: &str = "discStreamCategory";
    /// The position, from 0, of the stream in its list.
    pub const DISC_STREAM_POSITION_FACT: &str = "discStreamPosition";
    /// How many camera angles the title has.
    pub const DISC_ANGLE_COUNT_FACT: &str = "discAngleCount";
    /// The disc format found, for example `dvd`.
    pub const DISC_FORMAT_FACT: &str = "discFormat";
    /// Which Dolby Vision check a disc failed: `layer_paths` (not exactly one enhancement-layer path), `layer_clips` (its clips are not the title's), `layer_stream` (a clip does not hold exactly one layer stream) or `layer_packet_id` (the layer's packet id changes between clips).
    pub const DISC_DOLBY_VISION_CHECK_FACT: &str = "discDolbyVisionCheck";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[
        KEPT_PATH_FACT,
        PROFILE_SLOT_FACT,
        DISC_CANDIDATE_COUNT_FACT,
        DISC_TOP_DURATIONS_FACT,
        DISC_TITLE_FACT,
        DISC_PLAY_ITEM_FACT,
        DISC_STREAM_CATEGORY_FACT,
        DISC_STREAM_POSITION_FACT,
        DISC_ANGLE_COUNT_FACT,
        DISC_FORMAT_FACT,
        DISC_DOLBY_VISION_CHECK_FACT,
    ];

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

pub mod notifications {
    /// Unknown notification event type.
    pub const EVENT_TYPE_UNKNOWN: &str = "NOTIFICATION_EVENT_TYPE_UNKNOWN";
    /// Notification event type is not subscribable.
    pub const EVENT_TYPE_NOT_SUBSCRIBABLE: &str = "NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE";
    /// Channel name must not be empty.
    pub const CHANNEL_NAME_REQUIRED: &str = "NOTIFICATION_CHANNEL_NAME_REQUIRED";
    /// Invalid channel type.
    pub const CHANNEL_TYPE_INVALID: &str = "NOTIFICATION_CHANNEL_TYPE_INVALID";
    /// Media server notification targets must be managed in Media Servers.
    pub const MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID: &str =
        "NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID";
    /// Notification channels cannot reference media server connections.
    pub const CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS: &str =
        "NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS";
    /// Notification channel was not found.
    pub const CHANNEL_NOT_FOUND: &str = "NOTIFICATION_CHANNEL_NOT_FOUND";
    /// This notification provider does not support test notifications.
    pub const PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS: &str =
        "NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS";
    /// No notification plugin for channel type was not found.
    pub const PLUGIN_CHANNEL_TYPE_NOT_FOUND: &str = "NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND";
    /// Notification subscription was not found.
    pub const SUBSCRIPTION_NOT_FOUND: &str = "NOTIFICATION_SUBSCRIPTION_NOT_FOUND";
    /// Notification channel is disabled.
    pub const CHANNEL_DISABLED: &str = "NOTIFICATION_CHANNEL_DISABLED";
    /// Media server notification providers must be targeted through media server connections.
    pub const MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID: &str =
        "NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID";
    /// Media server connection was not found.
    pub const MEDIA_SERVER_CONNECTION_NOT_FOUND: &str =
        "NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND";
    /// Media server connection is disabled.
    pub const MEDIA_SERVER_CONNECTION_DISABLED: &str =
        "NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED";
    /// This notification provider is not available.
    pub const PROVIDER_UNAVAILABLE: &str = "NOTIFICATION_PROVIDER_UNAVAILABLE";
    /// This notification provider does not support one of the selected events.
    pub const PROVIDER_DOES_NOT_SUPPORT_EVENT: &str =
        "NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT";
    /// The media server provider is invalid.
    pub const MEDIA_SERVER_PROVIDER_INVALID: &str = "NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID";
    /// Notification channel media server connection provider does not match channel type.
    pub const CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE: &str =
        "NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE";
    /// The Plex media server base URL is invalid.
    pub const PLEX_MEDIA_SERVER_BASE_URL_INVALID: &str =
        "NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID";
    /// Notification configuration must be a JSON object.
    pub const CONFIGURATION_INVALID: &str = "NOTIFICATION_CONFIGURATION_INVALID";
    /// This notification provider is missing a required setting.
    pub const PROVIDER_REQUIRES: &str = "NOTIFICATION_PROVIDER_REQUIRES";
    /// Invalid notification target kind.
    pub const TARGET_KIND_INVALID: &str = "NOTIFICATION_TARGET_KIND_INVALID";
    /// A notification target id is required for this target kind.
    pub const TARGET_ID_REQUIRED_TARGET_KIND: &str = "NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND";
    /// Notification target kind is required when target id is provided.
    pub const TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED: &str =
        "NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED";
    /// Notification subscription target is required.
    pub const SUBSCRIPTION_TARGET_REQUIRED: &str = "NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        EVENT_TYPE_UNKNOWN,
        EVENT_TYPE_NOT_SUBSCRIBABLE,
        CHANNEL_NAME_REQUIRED,
        CHANNEL_TYPE_INVALID,
        MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID,
        CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS,
        CHANNEL_NOT_FOUND,
        PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS,
        PLUGIN_CHANNEL_TYPE_NOT_FOUND,
        SUBSCRIPTION_NOT_FOUND,
        CHANNEL_DISABLED,
        MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID,
        MEDIA_SERVER_CONNECTION_NOT_FOUND,
        MEDIA_SERVER_CONNECTION_DISABLED,
        PROVIDER_UNAVAILABLE,
        PROVIDER_DOES_NOT_SUPPORT_EVENT,
        MEDIA_SERVER_PROVIDER_INVALID,
        CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE,
        PLEX_MEDIA_SERVER_BASE_URL_INVALID,
        CONFIGURATION_INVALID,
        PROVIDER_REQUIRES,
        TARGET_KIND_INVALID,
        TARGET_ID_REQUIRED_TARGET_KIND,
        TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED,
        SUBSCRIPTION_TARGET_REQUIRED,
    ];
}

pub mod services {
    /// Maintenance operation in progress.
    pub const MAINTENANCE_OPERATION_PROGRESS: &str = "SERVICES_MAINTENANCE_OPERATION_PROGRESS";
    /// You do not have permission to perform this action.
    pub const ACTION_PERMISSION_DENIED: &str = "SERVICES_ACTION_PERMISSION_DENIED";
    /// You do not have access to this library.
    pub const LIBRARY_ACCESS_DENIED: &str = "SERVICES_LIBRARY_ACCESS_DENIED";
    /// A title identity is required.
    pub const TITLE_IDENTITY_REQUIRED: &str = "SERVICES_TITLE_IDENTITY_REQUIRED";
    /// Movie metadata response missing title was not found.
    pub const MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND: &str =
        "SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND";
    /// Title ids must be positive.
    pub const TITLE_IDS_OUT_OF_RANGE: &str = "SERVICES_TITLE_IDS_OUT_OF_RANGE";
    /// Download client item id is required.
    pub const DOWNLOAD_CLIENT_ITEM_ID_REQUIRED: &str = "SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED";
    /// Completed download was not found.
    pub const COMPLETED_DOWNLOAD_NOT_FOUND: &str = "SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND";
    /// Download client  references proxy configuration , which was not found.
    pub const DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND: &str =
        "SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND";
    /// The download client is assigned a proxy that is disabled.
    pub const DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED: &str =
        "SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        MAINTENANCE_OPERATION_PROGRESS,
        ACTION_PERMISSION_DENIED,
        LIBRARY_ACCESS_DENIED,
        TITLE_IDENTITY_REQUIRED,
        MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND,
        TITLE_IDS_OUT_OF_RANGE,
        DOWNLOAD_CLIENT_ITEM_ID_REQUIRED,
        COMPLETED_DOWNLOAD_NOT_FOUND,
        DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND,
        DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED,
    ];
}

pub mod media {
    /// The file's content matches one of the title's bad-file blocklist entries.
    pub const IMPORT_MATCHES_BAD_FILE: &str = "MEDIA_IMPORT_MATCHES_BAD_FILE";
    /// The title's bad-file entries could not be read, so the import waits for review.
    pub const BAD_FILE_LOOKUP_FAILED: &str = "MEDIA_BAD_FILE_LOOKUP_FAILED";
    /// An upgrade would replace a file marked bad, so it waits for review.
    pub const UPGRADE_REPLACES_BAD_FILE: &str = "MEDIA_UPGRADE_REPLACES_BAD_FILE";
    /// The report is not, or is no longer, an authorized delete.
    pub const REMEDIATION_NOT_AVAILABLE: &str = "MEDIA_REMEDIATION_NOT_AVAILABLE";
    /// A confirmed delete stopped before it finished.
    pub const RECYCLE_FAILED: &str = "MEDIA_RECYCLE_FAILED";
    /// A report's details are longer than the limit.
    pub const DETAILS_TOO_LONG: &str = "MEDIA_DETAILS_TOO_LONG";
    /// A report with the reason `other` needs details.
    pub const REASON_REQUIRES_DETAILS: &str = "MEDIA_REASON_REQUIRES_DETAILS";
    /// A report reason is not one of the known reasons.
    pub const REASON_UNKNOWN: &str = "MEDIA_REASON_UNKNOWN";
    /// The reported file has other hard links, so deleting it would not free it.
    pub const RECYCLE_HARDLINKED_FILE: &str = "MEDIA_RECYCLE_HARDLINKED_FILE";
    /// The reported file's only other name is its copy in the download folder;
    /// the delete takes both names only when the operator chooses that.
    pub const RECYCLE_HARDLINKED_DOWNLOAD_COPY: &str = "MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY";
    /// A title manager's delete of a file they mark bad needs its confirmed
    /// recycle preview.
    pub const RECYCLE_CONFIRMATION_REQUIRED: &str = "MEDIA_RECYCLE_CONFIRMATION_REQUIRED";
    /// Deleting a reported file is not supported on this platform.
    pub const RECYCLE_UNSUPPORTED_PLATFORM: &str = "MEDIA_RECYCLE_UNSUPPORTED_PLATFORM";
    /// The recycled item is a file marked bad; confirm to restore it and clear the mark.
    pub const RESTORE_MATCHES_BAD_FILE: &str = "MEDIA_RESTORE_MATCHES_BAD_FILE";
    /// Unavailable media analysis cannot authorize replacement of an existing file.
    pub const UNVERIFIED_REPLACEMENT: &str = "MEDIA_UNVERIFIED_REPLACEMENT";
    /// References or companion files cannot safely survive relocation.
    pub const REFERENCES_REQUIRE_REVIEW: &str = "MEDIA_REFERENCES_REQUIRE_REVIEW";
    /// The source could not be read during media analysis.
    pub const PROBE_IO_FAILED: &str = "MEDIA_PROBE_IO_FAILED";
    /// The source has malformed media structure.
    pub const PROBE_MALFORMED: &str = "MEDIA_PROBE_MALFORMED";
    /// Encrypted media requires manual review.
    pub const PROBE_ENCRYPTED: &str = "MEDIA_PROBE_ENCRYPTED";
    /// The file is shorter than its container declares, so part of it is
    /// missing; it is held for review instead of imported.
    pub const PROBE_CONTAINER_TRUNCATED: &str = "MEDIA_PROBE_CONTAINER_TRUNCATED";
    /// Media file was not found.
    pub const FILE_NOT_FOUND: &str = "MEDIA_FILE_NOT_FOUND";
    /// Registered media path changed before inspection.
    pub const REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION: &str =
        "MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION";
    /// Media source changed during inspection.
    pub const SOURCE_CHANGED_DURING_INSPECTION: &str = "MEDIA_SOURCE_CHANGED_DURING_INSPECTION";
    /// Disc episode mapping limit exceeded.
    pub const DISC_EPISODE_MAPPING_LIMIT_EXCEEDED: &str =
        "MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED";
    /// Map each complete disc title to one episode; combined episodes require separate authored playback titles.
    pub const MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE: &str =
        "MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE";
    /// A mapped disc title no longer exists; review the mapping.
    pub const MAPPED_DISC_TITLE_NO_LONGER_EXISTS: &str = "MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS";
    /// A mapped disc title has incomplete or unsupported analysis.
    pub const MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS: &str =
        "MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS";
    /// Each episode and distinct playback title can occur in only one mapping.
    pub const EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING: &str =
        "MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING";
    /// Mapped episode does not belong to this title.
    pub const MAPPED_EPISODE_DOES_NOT_BELONG_TITLE: &str =
        "MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE";
    /// A mapped disc title has no established runtime.
    pub const MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME: &str =
        "MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME";
    /// A disc title's runtime is implausible for the episode it is mapped to.
    pub const DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE: &str =
        "MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE";
    /// Image has no recognized disc titles.
    pub const IMAGE_NO_RECOGNIZED_DISC_TITLES: &str = "MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES";
    /// Episode mappings require a series title.
    pub const EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE: &str =
        "MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE";
    /// Disc episode mappings require an ISO image.
    pub const DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE: &str =
        "MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE";
    /// Disc analysis requires review before episodes can be made available.
    pub const DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE: &str =
        "MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE";
    /// Media source or selection changed during mapping; refresh and retry.
    pub const SOURCE_SELECTION_CHANGED_DURING_MAPPING: &str =
        "MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING";
    /// Disc selection requires an ISO image.
    pub const DISC_SELECTION_REQUIRES_ISO_IMAGE: &str = "MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE";
    /// A disc title was chosen for a source that is not a disc: neither an
    /// ISO image nor a clip of a Blu-ray folder.
    pub const DISC_SELECTION_REQUIRES_DISC: &str = "MEDIA_DISC_SELECTION_REQUIRES_DISC";
    /// Invalid numeric disc title identity.
    pub const NUMERIC_DISC_TITLE_IDENTITY_INVALID: &str =
        "MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID";
    /// The requested disc title could not be established; review its inspection status.
    pub const REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED: &str =
        "MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED";
    /// The requested disc title does not exist.
    pub const REQUESTED_DISC_TITLE_DOES_NOT_EXIST: &str =
        super::disc::DiscImportReason::RequestedTitleMissing.code();
    /// Media source or selection changed during inspection; refresh and retry.
    pub const SOURCE_SELECTION_CHANGED_DURING_INSPECTION: &str =
        "MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION";
    /// A search language is unknown; choose a language offered by the search language picker.
    pub const SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN: &str =
        "MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN";
    /// At most 16 search languages are allowed.
    pub const MOST_SEARCH_LANGUAGES_ALLOWED: &str = "MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED";
    /// Native diagnostics are not compiled into this target.
    pub const NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET: &str =
        "MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET";
    /// No video stream was found in the selected media.
    pub const VIDEO_NOT_FOUND: &str = "MEDIA_VIDEO_NOT_FOUND";
    /// The media analysis result is invalid.
    pub const ANALYSIS_INVALID: &str = "MEDIA_ANALYSIS_INVALID";
    /// An image host answered that the address no longer serves an image
    /// (HTTP 403, 404 or 410).
    pub const IMAGE_SOURCE_GONE: &str = "MEDIA_IMAGE_SOURCE_GONE";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        IMAGE_SOURCE_GONE,
        IMPORT_MATCHES_BAD_FILE,
        BAD_FILE_LOOKUP_FAILED,
        UPGRADE_REPLACES_BAD_FILE,
        REMEDIATION_NOT_AVAILABLE,
        RECYCLE_FAILED,
        DETAILS_TOO_LONG,
        REASON_REQUIRES_DETAILS,
        REASON_UNKNOWN,
        RECYCLE_HARDLINKED_FILE,
        RECYCLE_HARDLINKED_DOWNLOAD_COPY,
        RECYCLE_CONFIRMATION_REQUIRED,
        RECYCLE_UNSUPPORTED_PLATFORM,
        RESTORE_MATCHES_BAD_FILE,
        UNVERIFIED_REPLACEMENT,
        REFERENCES_REQUIRE_REVIEW,
        PROBE_IO_FAILED,
        PROBE_MALFORMED,
        PROBE_ENCRYPTED,
        PROBE_CONTAINER_TRUNCATED,
        FILE_NOT_FOUND,
        REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION,
        SOURCE_CHANGED_DURING_INSPECTION,
        DISC_EPISODE_MAPPING_LIMIT_EXCEEDED,
        MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE,
        MAPPED_DISC_TITLE_NO_LONGER_EXISTS,
        MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS,
        EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING,
        MAPPED_EPISODE_DOES_NOT_BELONG_TITLE,
        MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME,
        DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE,
        IMAGE_NO_RECOGNIZED_DISC_TITLES,
        EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE,
        DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE,
        DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE,
        SOURCE_SELECTION_CHANGED_DURING_MAPPING,
        DISC_SELECTION_REQUIRES_ISO_IMAGE,
        DISC_SELECTION_REQUIRES_DISC,
        NUMERIC_DISC_TITLE_IDENTITY_INVALID,
        REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED,
        REQUESTED_DISC_TITLE_DOES_NOT_EXIST,
        SOURCE_SELECTION_CHANGED_DURING_INSPECTION,
        SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN,
        MOST_SEARCH_LANGUAGES_ALLOWED,
        NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET,
        VIDEO_NOT_FOUND,
        ANALYSIS_INVALID,
    ];
}

pub mod network {
    /// The listening address is not an IPv4 or IPv6 address.
    pub const BIND_HOST_INVALID: &str = "NETWORK_BIND_HOST_INVALID";
    /// `SCRYER_BIND` sets the listening address, so the saved one cannot change it.
    pub const BIND_ENV_PINNED: &str = "NETWORK_BIND_ENV_PINNED";
    /// A request asked to save and to clear the listening address together.
    pub const BIND_SAVE_AND_RESET: &str = "NETWORK_BIND_SAVE_AND_RESET";
    /// The configured address could not be listened on, so loopback is used.
    pub const BIND_FALLBACK_UNBINDABLE: &str = "NETWORK_BIND_FALLBACK_UNBINDABLE";
    /// The saved listening address is not a valid address, so the default is used.
    pub const BIND_STORED_HOST_INVALID: &str = "NETWORK_BIND_STORED_HOST_INVALID";
    /// The saved listening address could not be read at startup, so the default is used.
    pub const BIND_STORED_HOST_UNREADABLE: &str = "NETWORK_BIND_STORED_HOST_UNREADABLE";
    /// Nothing about the listening address waits for a restart.
    pub const RESTART_NOT_REQUIRED: &str = "NETWORK_RESTART_NOT_REQUIRED";
    /// This process cannot restart itself.
    pub const RESTART_UNAVAILABLE: &str = "NETWORK_RESTART_UNAVAILABLE";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        BIND_HOST_INVALID,
        BIND_ENV_PINNED,
        BIND_SAVE_AND_RESET,
        BIND_FALLBACK_UNBINDABLE,
        BIND_STORED_HOST_INVALID,
        BIND_STORED_HOST_UNREADABLE,
        RESTART_NOT_REQUIRED,
        RESTART_UNAVAILABLE,
    ];
}

pub mod scripts {
    /// The script schedule is invalid.
    pub const SCHEDULE_INVALID: &str = "SCRIPTS_SCHEDULE_INVALID";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[SCHEDULE_INVALID];
}

pub mod download_origin {
    /// The read that says whether Scryer submitted a download failed, so the
    /// download keeps the origin it was last known to have.
    pub const LOOKUP_FAILED: &str = "DOWNLOAD_ORIGIN_LOOKUP_FAILED";
    /// Every reason owned by this area.
    pub const ALL: &[&str] = &[LOOKUP_FAILED];
}

pub mod arr_custom_formats {
    /// The pasted custom-format JSON is larger than the import accepts.
    pub const JSON_TOO_LARGE: &str = "ARR_CUSTOM_FORMAT_JSON_TOO_LARGE";
    /// The pasted text is not valid JSON.
    pub const JSON_INVALID: &str = "ARR_CUSTOM_FORMAT_JSON_INVALID";
    /// The pasted JSON is an empty array.
    pub const FORMATS_EMPTY: &str = "ARR_CUSTOM_FORMAT_FORMATS_EMPTY";
    /// The pasted JSON holds more custom formats than one import accepts.
    pub const FORMATS_TOO_MANY: &str = "ARR_CUSTOM_FORMAT_FORMATS_TOO_MANY";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        JSON_TOO_LARGE,
        JSON_INVALID,
        FORMATS_EMPTY,
        FORMATS_TOO_MANY,
    ];

    /// The largest accepted paste, in UTF-8 bytes.
    pub const MAX_BYTES_FACT: &str = "maxBytes";
    /// The most custom formats one import accepts.
    pub const MAX_FORMATS_FACT: &str = "maxFormats";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[MAX_BYTES_FACT, MAX_FORMATS_FACT];

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

/// Reasons for the hard link between a series movie and the movie title of the
/// same film.
pub mod film_link {
    /// The movie title is not the film this series movie names.
    pub const NOT_SAME_FILM: &str = "FILM_LINK_NOT_SAME_FILM";
    /// The movie title or the series movie is already paired with another film entry.
    pub const ALREADY_PAIRED: &str = "FILM_LINK_ALREADY_PAIRED";
    /// Both sides hold their own, different file, so there is nothing to link without replacing one.
    pub const BOTH_SIDES_HAVE_FILES: &str = "FILM_LINK_BOTH_SIDES_HAVE_FILES";
    /// A side holds more than one file for the film, so the file to share is not clear.
    pub const AMBIGUOUS_FILES: &str = "FILM_LINK_AMBIGUOUS_FILES";
    /// The two titles live on different volumes, where a hard link cannot be made.
    pub const CROSS_VOLUME: &str = "FILM_LINK_CROSS_VOLUME";
    /// The filesystem holding the titles has no hard links.
    pub const NOT_SUPPORTED: &str = "FILM_LINK_NOT_SUPPORTED";
    /// A hard link was made but did not read back as the same file, and was removed.
    pub const UNVERIFIABLE: &str = "FILM_LINK_UNVERIFIABLE";
    /// Another file already holds the name the link would take.
    pub const DESTINATION_OCCUPIED: &str = "FILM_LINK_DESTINATION_OCCUPIED";
    /// The hard link could not be placed.
    pub const PLACEMENT_FAILED: &str = "FILM_LINK_PLACEMENT_FAILED";
    /// The link was placed on disk but its file record could not be written.
    pub const RECORD_FAILED: &str = "FILM_LINK_RECORD_FAILED";
    /// The other title's profile did not take the new file, so it kept its own.
    pub const OTHER_SIDE_DECLINED: &str = "FILM_LINK_OTHER_SIDE_DECLINED";
    /// The other title's facet is turned off, so its file was left as it was.
    pub const FACET_DISABLED: &str = "FILM_LINK_FACET_DISABLED";
    /// One title was moved to another volume, so the two no longer share a file.
    pub const MOVED_ACROSS_VOLUMES: &str = "FILM_LINK_MOVED_ACROSS_VOLUMES";
    /// The two names no longer hold the same file.
    pub const NOT_SHARED: &str = "FILM_LINK_NOT_SHARED";
    /// Deleting a linked file or title with its files needs a choice of which names go.
    pub const DELETE_CHOICE_REQUIRED: &str = "FILM_LINK_DELETE_CHOICE_REQUIRED";
    /// A file-only delete named a film file another title shares; which names
    /// go is a choice the caller has no way to make there.
    pub const FILE_ONLY_DELETE_SHARED_FILE: &str = "FILM_LINK_FILE_ONLY_DELETE_SHARED_FILE";
    /// Deleting both names needs the delete permission on the other title too.
    pub const DELETE_OTHER_PERMISSION_DENIED: &str = "FILM_LINK_DELETE_OTHER_PERMISSION_DENIED";
    /// The first removal was done, but the other title's file was kept.
    pub const SECOND_DELETE_FAILED: &str = "FILM_LINK_SECOND_DELETE_FAILED";
    /// The other title was being deleted, moved or changed, so the follow was skipped.
    pub const OTHER_TITLE_BUSY: &str = "FILM_LINK_OTHER_TITLE_BUSY";
    /// Whether the two names hold one file could not be read.
    pub const SHARING_UNKNOWN: &str = "FILM_LINK_SHARING_UNKNOWN";
    /// The actor lacks a permission the film link needs.
    pub const PERMISSION_DENIED: &str = "FILM_LINK_PERMISSION_DENIED";
    /// A title, file or series movie of the pair no longer exists.
    pub const NOT_FOUND: &str = "FILM_LINK_NOT_FOUND";
    /// The film link stopped on an unexpected failure, such as a database error.
    pub const UNEXPECTED_FAILURE: &str = "FILM_LINK_UNEXPECTED_FAILURE";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        NOT_SAME_FILM,
        ALREADY_PAIRED,
        BOTH_SIDES_HAVE_FILES,
        AMBIGUOUS_FILES,
        CROSS_VOLUME,
        NOT_SUPPORTED,
        UNVERIFIABLE,
        DESTINATION_OCCUPIED,
        PLACEMENT_FAILED,
        RECORD_FAILED,
        OTHER_SIDE_DECLINED,
        FACET_DISABLED,
        MOVED_ACROSS_VOLUMES,
        NOT_SHARED,
        DELETE_CHOICE_REQUIRED,
        FILE_ONLY_DELETE_SHARED_FILE,
        DELETE_OTHER_PERMISSION_DENIED,
        SECOND_DELETE_FAILED,
        OTHER_TITLE_BUSY,
        SHARING_UNKNOWN,
        PERMISSION_DENIED,
        NOT_FOUND,
        UNEXPECTED_FAILURE,
    ];

    /// The other title of a pair a refusal or partial result is about.
    pub const OTHER_TITLE_ID_FACT: &str = "otherTitleId";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[OTHER_TITLE_ID_FACT];
}

pub mod maintainerr_import {
    /// A Maintainerr export is larger than the import accepts.
    pub const JSON_TOO_LARGE: &str = "MAINTAINERR_IMPORT_JSON_TOO_LARGE";
    /// The Maintainerr rule groups are not valid JSON in the expected shape.
    pub const GROUPS_JSON_INVALID: &str = "MAINTAINERR_IMPORT_GROUPS_JSON_INVALID";
    /// The Maintainerr rule constants are not valid JSON in the expected shape.
    pub const CONSTANTS_JSON_INVALID: &str = "MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID";
    /// The export holds more rule groups than one import accepts.
    pub const GROUPS_TOO_MANY: &str = "MAINTAINERR_IMPORT_GROUPS_TOO_MANY";
    /// A Sonarr or Radarr quality profile list is not valid JSON in the
    /// expected shape.
    pub const PROFILES_JSON_INVALID: &str = "MAINTAINERR_IMPORT_PROFILES_JSON_INVALID";
    /// Every reason owned by this policy area.
    pub const ALL: &[&str] = &[
        JSON_TOO_LARGE,
        GROUPS_JSON_INVALID,
        CONSTANTS_JSON_INVALID,
        GROUPS_TOO_MANY,
        PROFILES_JSON_INVALID,
    ];

    /// The largest accepted export document, in UTF-8 bytes.
    pub const MAX_BYTES_FACT: &str = "maxBytes";
    /// The most rule groups one import accepts.
    pub const MAX_GROUPS_FACT: &str = "maxGroups";

    /// Every refusal fact key this area publishes.
    pub const ALL_FACTS: &[&str] = &[MAX_BYTES_FACT, MAX_GROUPS_FACT];

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeSet;

        #[test]
        fn every_fact_key_is_a_distinct_camel_case_extension_name() {
            let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
            assert_eq!(
                distinct.len(),
                ALL_FACTS.len(),
                "a fact key is listed twice"
            );
            for key in ALL_FACTS {
                assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
                assert!(
                    key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                    "{key}"
                );
                assert!(!matches!(*key, "code" | "reason"), "{key}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_slots_reasons_read_back_and_keep_their_released_codes() {
        assert_eq!(
            profile_slots::ProfileSlotsReason::ALL.len(),
            profile_slots::ALL.len()
        );
        for (reason, code) in profile_slots::ProfileSlotsReason::ALL
            .into_iter()
            .zip(profile_slots::ALL)
        {
            assert_eq!(reason.code(), *code);
            assert_eq!(
                profile_slots::ProfileSlotsReason::from_code(code),
                Some(reason)
            );
        }
        assert_eq!(
            profile_slots::ProfileSlotsReason::from_code("SYNTHETIC_UNKNOWN_REASON"),
            None
        );
        let codes: Vec<&str> = profile_slots::ProfileSlotsReason::ALL
            .into_iter()
            .map(profile_slots::ProfileSlotsReason::code)
            .collect();
        assert_eq!(
            codes,
            [
                "PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY",
                "PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE",
                "PROFILE_SLOTS_BULK_TOO_MANY_TITLES",
                "PROFILE_SLOTS_KEY_MISMATCH",
                "PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE",
                "PROFILE_SLOTS_SAME_AS_MAIN_PROFILE",
                "PROFILE_SLOTS_DUPLICATE_PROFILE",
                "PROFILE_SLOTS_UNKNOWN_PROFILE",
                "PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE",
                "PROFILE_SLOTS_INVALID_KEY",
                "PROFILE_SLOTS_UNKNOWN_KEY",
                "PROFILE_SLOTS_LIBRARY_NOT_FOUND",
                "PROFILE_SLOTS_TITLE_NOT_FOUND",
                "PROFILE_SLOTS_MAIN_KEY_NOT_ADDED",
                "PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE",
            ]
        );
    }

    #[test]
    fn folder_ownership_reasons_read_back_and_keep_their_released_codes() {
        assert_eq!(
            folder_ownership::FolderOwnershipReason::ALL.len(),
            folder_ownership::ALL.len()
        );
        for (reason, code) in folder_ownership::FolderOwnershipReason::ALL
            .into_iter()
            .zip(folder_ownership::ALL)
        {
            assert_eq!(reason.code(), *code);
            assert_eq!(
                folder_ownership::FolderOwnershipReason::from_code(code),
                Some(reason)
            );
        }
        assert_eq!(
            folder_ownership::FolderOwnershipReason::from_code("SYNTHETIC_UNKNOWN_REASON"),
            None
        );
        let codes: Vec<&str> = folder_ownership::FolderOwnershipReason::ALL
            .into_iter()
            .map(folder_ownership::FolderOwnershipReason::code)
            .collect();
        assert_eq!(
            codes,
            [
                "FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID",
                "FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER",
                "FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR",
                "FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER",
                "FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT",
                "FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY",
                "FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE",
                "FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED",
                "FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE",
                "FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE",
                "FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER",
                "FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER",
                "FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE",
                "FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER",
                "FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER",
                "FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED",
            ]
        );
    }

    #[test]
    fn library_reasons_read_back_and_keep_their_released_codes() {
        for reason in library::LibraryReason::ALL {
            assert!(library::ALL.contains(&reason.code()));
            assert_eq!(
                library::LibraryReason::from_code(reason.code()),
                Some(reason)
            );
        }
        // Every other code of the area belongs to exactly one narrower enum.
        for code in library::ALL {
            let owners = [
                library::LibraryReason::from_code(code).is_some(),
                library::HeldLibraryReason::parse(code).is_some(),
                crate::LinkedFolderReason::parse(code).is_some(),
                crate::RenameReason::parse(code).is_some(),
            ];
            assert_eq!(owners.into_iter().filter(|owns| *owns).count(), 1, "{code}");
        }
        assert_eq!(
            library::LibraryReason::from_code("SYNTHETIC_UNKNOWN_REASON"),
            None
        );
        let codes: Vec<&str> = library::LibraryReason::ALL
            .into_iter()
            .map(library::LibraryReason::code)
            .collect();
        assert_eq!(
            codes,
            [
                "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED",
                "LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT",
                "LIBRARY_SCAN_ALREADY_RUNNING",
                "LIBRARY_ROOT_DUPLICATED",
                "LIBRARY_ROOT_ALREADY_ASSIGNED",
                "LIBRARY_ROOT_CANNOT_USED",
                "LIBRARY_RESOURCE_NOT_FOUND",
                "LIBRARY_NAME_REQUIRED",
                "LIBRARY_ROOT_REQUIRED",
                "LIBRARY_ROOT_TITLES_BUSY",
                "LIBRARY_ROOT_ID_REQUIRED",
                "LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED",
                "LIBRARY_ROOT_REMOVAL_MISMATCH",
                "LIBRARY_ROOT_ID_DUPLICATED",
                "LIBRARY_NAME_TAKEN",
                "LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED",
                "LIBRARY_DELETION_ALREADY_RUNNING",
                "LIBRARY_SCAN_SESSION_NOT_FOUND",
                "LIBRARY_SCAN_CANCEL_UNAVAILABLE",
                "LIBRARY_ROOTS_NOT_CONFIGURED",
                "LIBRARY_PATH_NOT_DIRECTORY",
                "LIBRARY_DEFAULT_LIBRARY_NOT_FOUND",
                "LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET",
                "LIBRARY_RENAMER_DISABLED",
                "LIBRARY_RENAME_STALE_PLAN",
                "LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME",
                "LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED",
                "LIBRARY_LAYOUT_NOT_WRITTEN",
                "LIBRARY_NUMBERING_RESTORE_FAILED",
                "LIBRARY_NUMBERING_CHOICE_NOT_PENDING",
                "LIBRARY_FOLDER_NOT_TITLE_BOUNDARY",
                "LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT",
                "LIBRARY_PATH_COMPONENT_INVALID",
                "LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED",
                "LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID",
                "LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN",
                "LIBRARY_EPISODE_FOLDER_PATTERN_INVALID",
                "LIBRARY_TEMPLATE_BRACES_UNBALANCED",
                "LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED",
                "LIBRARY_TEMPLATE_REQUIRED",
                "LIBRARY_PENDING_IMPORT_PATH_INVALID",
                "LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE",
                "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE",
                "LIBRARY_FOLDER_OWNERSHIP_CONFLICT",
                "LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED",
                "LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES",
                "LIBRARY_PENDING_IMPORT_ID_REQUIRED",
                "LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE",
                "LIBRARY_PENDING_IMPORT_NOT_FOUND",
                "LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING",
                "LIBRARY_TITLE_IDENTITY_REQUIRED",
                "LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY",
                "LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE",
                "LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY",
                "LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH",
                "LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER",
                "LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE",
                "LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE",
                "LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE",
                "LIBRARY_EPISODE_SELECTION_REQUIRED",
                "LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE",
                "LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES",
                "LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID",
                "LIBRARY_SYMLINK_REFUSED",
                "LIBRARY_REGULAR_FILE_REQUIRED",
                "LIBRARY_RECYCLE_BIN_PATH_UNSAFE",
                "LIBRARY_MEDIA_ROOT_REQUIRED",
                "LIBRARY_DESTINATION_OCCUPIED",
                "LIBRARY_EPISODE_ID_REQUIRED",
                "LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES",
                "LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED",
                "LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED",
                "LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED",
                "LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND",
                "LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED",
                "LIBRARY_MEDIA_FILE_NOT_FOUND",
                "LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER",
                "LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE",
                "LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER",
                "LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER",
                "LIBRARY_TITLE_NO_RECORDED_MEDIA",
                "LIBRARY_BATCH_SIZE_OUT_OF_RANGE",
                "LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY",
                "LIBRARY_TITLE_NO_OWNED_FOLDER",
                "LIBRARY_OWNED_FOLDER_UNAVAILABLE",
                "LIBRARY_SCAN_UNSUPPORTED",
                "LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES",
                "LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT",
                "LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER",
                "LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING",
                "LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED",
                "LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY",
                "LIBRARY_TITLE_REQUIRED",
                "LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED",
                "LIBRARY_RENAME_ALREADY_RUNNING",
                "LIBRARY_DELETE_TARGET_PARENT_REQUIRED",
                "LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS",
                "LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID",
                "LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE",
                "LIBRARY_PATH_INVALID",
                "LIBRARY_PATH_CANNOT_ESCAPE_ROOT",
                "LIBRARY_DELETE_TARGET_NOT_FILE",
                "LIBRARY_RENAME_PATH_OUTSIDE_ROOT",
                "LIBRARY_RENAME_FOLDERS_OVERLAP",
                "LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID",
                "LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID",
                "LIBRARY_DEFAULT_MONITOR_TYPE_INVALID",
            ]
        );
    }
    #[test]
    fn every_area_reason_is_distinct_and_screaming_snake() {
        let areas: &[(&str, &[&str])] = &[
            ("METADATA_GATEWAY_", metadata_gateway::ALL),
            ("SCRIPTS_", scripts::ALL),
            ("NETWORK_", network::ALL),
            ("LIBRARY_", library::ALL),
            ("EXTERNAL_IMPORT_", external_import::ALL),
            ("CATALOG_", catalog::ALL),
            ("SECURITY_", security::ALL),
            ("RULE_", rules::ALL),
            ("OAUTH_", oauth::ALL),
            ("LIFECYCLE_", lifecycle::ALL),
            ("ACQUISITION_", acquisition::ALL),
            ("STANDBY_", standby::ALL),
            ("LOCATION_", location::ALL),
            ("PLUGIN_", plugins::ALL),
            ("PORTS_", ports::ALL),
            ("FOLDER_OWNERSHIP_", folder_ownership::ALL),
            ("INDEXER_CATEGORY_", indexer_category::ALL),
            ("DOWNLOAD_PATH_MAPPING_", download_client_path_mappings::ALL),
            ("MEDIA_REQUEST_", media_requests::ALL),
            ("API_KEY_", api_keys::ALL),
            ("FS_SAFETY_", fs_safety::ALL),
            ("AUTHORIZATION_", authorization::ALL),
            ("DOWNLOAD_CLIENT_CONFIG_", download_client_config::ALL),
            ("SETTINGS_", settings::ALL),
            ("REQUEST_RULE_", request_rules::ALL),
            ("QUALITY_", quality::ALL),
            ("LIST_", lists::ALL),
            ("GROUP_", crate::identity::refusal::ALL),
            ("MEDIA_SERVER_", media_servers::ALL),
            ("INTEGRATION_", integration::ALL),
            ("DISCOVERY_", discovery::ALL),
            ("LIBRARY_GRAPH_", library_graph::ALL),
            ("APPLICATION_UPGRADE_", application_upgrade::ALL),
            ("SUBTITLES_", subtitles::ALL),
            ("JOB_", jobs::ALL),
            ("IMAGE_JOB_", image_jobs::ALL),
            ("EVENTS_", events::ALL),
            ("IMPORT_", import::ALL),
            ("ARCHIVE_EXTRACTION_", archive_extraction::ALL),
            ("DOWNLOAD_FAILURE_", download_failure::ALL),
            ("BLOCKLIST_", blocklist::ALL),
            ("ADMISSION_", admission::ALL),
            ("NOTIFICATION_", notifications::ALL),
            ("SERVICES_", services::ALL),
            ("MEDIA_", media::ALL),
            ("ARR_CUSTOM_FORMAT_", arr_custom_formats::ALL),
            ("MAINTAINERR_IMPORT_", maintainerr_import::ALL),
            ("FILM_LINK_", film_link::ALL),
            ("DOWNLOAD_ORIGIN_", download_origin::ALL),
            (
                "TRANSCODE_PROFILE_",
                crate::transcode_profiles::refusal::TranscodeProfileReason::CODES,
            ),
            ("TRANSCODE_SCHEDULE_", crate::transcoding::refusal::ScheduleReason::CODES),
            (
                "TRANSCODE_DISABLED_",
                crate::transcoding::availability::refusal::AvailabilityReason::CODES,
            ),
            (
                "TRANSCODE_WORKER_",
                crate::transcoding::workers::refusal::WorkerReason::CODES,
            ),
            (
                "TRANSCODE_WORKER_SCHEDULE_",
                crate::transcoding::worker_schedule::WorkerScheduleRefusal::CODES,
            ),
            ("TRANSCODE_JOB_", crate::transcoding::jobs::refusal::JobReason::CODES),
            (
                "TRANSCODE_STORAGE_MAPPING_",
                crate::transcoding::storage_mappings::refusal::StorageMappingReason::CODES,
            ),
            (
                "TRANSCODE_MAPPED_SOURCE_",
                crate::transcoding::storage_mappings::refusal::unavailable::MappedSourceReason::CODES,
            ),
            (
                "TRANSCODE_SSH_HOST_",
                crate::transcoding::ssh_hosts::refusal::SshHostReason::CODES,
            ),
            (
                "TRANSCODE_STARTED_WORKER_",
                crate::transcoding::started_workers::refusal::StartedWorkerReason::CODES,
            ),
            (
                "TRANSCODE_SSH_WORKER_",
                crate::transcoding::ssh_workers::refusal::SshWorkerReason::CODES,
            ),
            (
                "TRANSCODE_LOCAL_FFMPEG_",
                crate::transcoding::local_ffmpeg::refusal::LocalFfmpegReason::CODES,
            ),
            (
                "TRANSCODE_MANAGED_WORKER_",
                crate::transcoding::local_ffmpeg::refusal::worker::ManagedWorkerReason::CODES,
            ),
            (
                "TRANSCODE_LOCAL_WORKER_EXIT_",
                crate::transcoding::local_worker::LocalWorkerExit::CODES,
            ),
            (
                "TRANSCODE_LOCAL_WORKER_",
                crate::transcoding::local_worker::LocalWorkerRestartRefusal::CODES,
            ),
            (
                "TRANSCODE_TEST_",
                crate::transcode_profiles::arguments_test::refusal::ArgumentsTestReason::CODES,
            ),
            // The worker link's own health codes, passed through unchanged.
            ("WORKER_", scryer_transcode_link::checkin::codes::ALL),
        ];
        let mut distinct = std::collections::BTreeSet::new();
        for (prefix, codes) in areas {
            for code in *codes {
                assert!(distinct.insert(*code), "duplicate reason {code}");
                // These resource/auth families predate the area registry.
                assert!(
                    code.starts_with(prefix)
                        || code.starts_with("TITLE_")
                        || code.starts_with("RELEASE_TOKEN_")
                        || code.starts_with("EXTERNAL_ACCOUNT_"),
                    "{code}"
                );
                assert!(
                    code.chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                    "{code}"
                );
                assert!(!code.ends_with('_') && !code.contains("__"), "{code}");
            }
        }
    }
}

/// Why a library's added quality profile, or a title's choice for one, was
/// refused.
pub mod profile_slots {
    /// A condition an added quality profile request is refused on or a title is left alone for: one variant per condition, each with its stable wire code.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum ProfileSlotsReason {
        /// The title's library does not add the quality profile a bulk change
        /// switches on or off.
        NotAddedByLibrary,
        /// The title chose another quality profile for the key under which its
        /// library adds the quality profile a bulk change switches on or off.
        TitleChoseOtherProfile,
        /// A bulk change names more titles than one request may change.
        BulkTooManyTitles,
        /// The request names another quality profile than the one the wanted
        /// item or search result it acts on belongs to.
        KeyMismatch,
        /// The facet's file name template cannot tell an added quality profile's
        /// files from the main profile's in the same folder.
        SameFolderTemplateLacksQualityProfile,
        /// The added quality profile is the library's main quality profile.
        SameAsMainProfile,
        /// The library already adds this quality profile under another key.
        DuplicateProfile,
        /// No quality profile has the given id.
        UnknownProfile,
        /// Files under a second root folder are not available yet.
        SecondRootUnavailable,
        /// The key is not one an added quality profile was given.
        InvalidKey,
        /// The library does not add a quality profile under this key.
        UnknownKey,
        /// The library was not found.
        LibraryNotFound,
        /// The title was not found.
        TitleNotFound,
        /// The main quality profile's key was given where only an added
        /// quality profile's key is stored.
        MainKeyNotAdded,
        /// An upgrade's replacement file is kept for another quality profile
        /// than the file it would replace.
        ReplacementOtherProfile,
    }

    impl ProfileSlotsReason {
        /// Every variant, in the order the codes are listed.
        pub const ALL: [Self; 15] = [
            Self::NotAddedByLibrary,
            Self::TitleChoseOtherProfile,
            Self::BulkTooManyTitles,
            Self::KeyMismatch,
            Self::SameFolderTemplateLacksQualityProfile,
            Self::SameAsMainProfile,
            Self::DuplicateProfile,
            Self::UnknownProfile,
            Self::SecondRootUnavailable,
            Self::InvalidKey,
            Self::UnknownKey,
            Self::LibraryNotFound,
            Self::TitleNotFound,
            Self::MainKeyNotAdded,
            Self::ReplacementOtherProfile,
        ];

        /// The stable wire code.
        pub const fn code(self) -> &'static str {
            match self {
                Self::NotAddedByLibrary => "PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY",
                Self::TitleChoseOtherProfile => "PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE",
                Self::BulkTooManyTitles => "PROFILE_SLOTS_BULK_TOO_MANY_TITLES",
                Self::KeyMismatch => "PROFILE_SLOTS_KEY_MISMATCH",
                Self::SameFolderTemplateLacksQualityProfile => {
                    "PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE"
                }
                Self::SameAsMainProfile => "PROFILE_SLOTS_SAME_AS_MAIN_PROFILE",
                Self::DuplicateProfile => "PROFILE_SLOTS_DUPLICATE_PROFILE",
                Self::UnknownProfile => "PROFILE_SLOTS_UNKNOWN_PROFILE",
                Self::SecondRootUnavailable => "PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE",
                Self::InvalidKey => "PROFILE_SLOTS_INVALID_KEY",
                Self::UnknownKey => "PROFILE_SLOTS_UNKNOWN_KEY",
                Self::LibraryNotFound => "PROFILE_SLOTS_LIBRARY_NOT_FOUND",
                Self::TitleNotFound => "PROFILE_SLOTS_TITLE_NOT_FOUND",
                Self::MainKeyNotAdded => "PROFILE_SLOTS_MAIN_KEY_NOT_ADDED",
                Self::ReplacementOtherProfile => "PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE",
            }
        }

        /// The variant a code names; `None` for a code this build does not know.
        pub fn from_code(code: &str) -> Option<Self> {
            Self::ALL.into_iter().find(|variant| variant.code() == code)
        }
    }

    /// The code of [`ProfileSlotsReason::SameAsMainProfile`].
    pub const SAME_AS_MAIN_PROFILE: &str = ProfileSlotsReason::SameAsMainProfile.code();
    /// The code of [`ProfileSlotsReason::DuplicateProfile`].
    pub const DUPLICATE_PROFILE: &str = ProfileSlotsReason::DuplicateProfile.code();
    /// The code of [`ProfileSlotsReason::UnknownProfile`].
    pub const UNKNOWN_PROFILE: &str = ProfileSlotsReason::UnknownProfile.code();
    /// The code of [`ProfileSlotsReason::SecondRootUnavailable`].
    pub const SECOND_ROOT_UNAVAILABLE: &str = ProfileSlotsReason::SecondRootUnavailable.code();
    /// The code of [`ProfileSlotsReason::InvalidKey`].
    pub const INVALID_KEY: &str = ProfileSlotsReason::InvalidKey.code();
    /// The code of [`ProfileSlotsReason::UnknownKey`].
    pub const UNKNOWN_KEY: &str = ProfileSlotsReason::UnknownKey.code();
    /// The code of [`ProfileSlotsReason::LibraryNotFound`].
    pub const LIBRARY_NOT_FOUND: &str = ProfileSlotsReason::LibraryNotFound.code();
    /// The code of [`ProfileSlotsReason::TitleNotFound`].
    pub const TITLE_NOT_FOUND: &str = ProfileSlotsReason::TitleNotFound.code();
    /// The code of [`ProfileSlotsReason::MainKeyNotAdded`].
    pub const MAIN_KEY_NOT_ADDED: &str = ProfileSlotsReason::MainKeyNotAdded.code();
    /// The code of [`ProfileSlotsReason::ReplacementOtherProfile`].
    pub const REPLACEMENT_OTHER_PROFILE: &str = ProfileSlotsReason::ReplacementOtherProfile.code();
    /// The code of [`ProfileSlotsReason::SameFolderTemplateLacksQualityProfile`].
    pub const SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE: &str =
        ProfileSlotsReason::SameFolderTemplateLacksQualityProfile.code();
    /// The code of [`ProfileSlotsReason::KeyMismatch`].
    pub const KEY_MISMATCH: &str = ProfileSlotsReason::KeyMismatch.code();
    /// The code of [`ProfileSlotsReason::NotAddedByLibrary`].
    pub const NOT_ADDED_BY_LIBRARY: &str = ProfileSlotsReason::NotAddedByLibrary.code();
    /// The code of [`ProfileSlotsReason::TitleChoseOtherProfile`].
    pub const TITLE_CHOSE_OTHER_PROFILE: &str = ProfileSlotsReason::TitleChoseOtherProfile.code();
    /// The code of [`ProfileSlotsReason::BulkTooManyTitles`].
    pub const BULK_TOO_MANY_TITLES: &str = ProfileSlotsReason::BulkTooManyTitles.code();
    /// Every reason owned by added quality profiles.
    pub const ALL: &[&str] = &[
        NOT_ADDED_BY_LIBRARY,
        TITLE_CHOSE_OTHER_PROFILE,
        BULK_TOO_MANY_TITLES,
        KEY_MISMATCH,
        SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE,
        SAME_AS_MAIN_PROFILE,
        DUPLICATE_PROFILE,
        UNKNOWN_PROFILE,
        SECOND_ROOT_UNAVAILABLE,
        INVALID_KEY,
        UNKNOWN_KEY,
        LIBRARY_NOT_FOUND,
        TITLE_NOT_FOUND,
        MAIN_KEY_NOT_ADDED,
        REPLACEMENT_OTHER_PROFILE,
    ];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("PROFILE_SLOTS_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}

/// Why an image processing run (artwork encoding, the title image cache
/// refresh, the poster overlay pass) ended the way it did.
pub mod image_jobs {
    /// A scheduled artwork run stopped because the nightly window closed;
    /// the remaining artwork waits for the next window.
    pub const OUTSIDE_WINDOW: &str = "IMAGE_JOB_OUTSIDE_WINDOW";
    /// The run finished, but some images failed and stay pending for a
    /// later run.
    pub const IMAGES_FAILED: &str = "IMAGE_JOB_IMAGES_FAILED";
    /// The poster overlay pass finished, but syncing overlay collections to
    /// the media servers failed.
    pub const COLLECTION_SYNC_FAILED: &str = "IMAGE_JOB_COLLECTION_SYNC_FAILED";
    /// Every reason owned by image processing runs.
    pub const ALL: &[&str] = &[OUTSIDE_WINDOW, IMAGES_FAILED, COLLECTION_SYNC_FAILED];

    #[cfg(test)]
    mod tests {
        #[test]
        fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
            let mut unique = std::collections::HashSet::new();
            for reason in super::ALL {
                assert!(reason.starts_with("IMAGE_JOB_"));
                assert!(
                    reason
                        .bytes()
                        .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
                );
                assert!(unique.insert(reason));
            }
        }
    }
}
