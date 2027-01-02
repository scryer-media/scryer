//! Stable names for the conditions an import, or a request about one, is
//! refused or held on.
//!
//! Each one travels beside the English sentence as `extensions.reason`, and an
//! import's result stores it in its reason code, so a client can say the same
//! thing in its own language instead of showing or matching the sentence. A
//! name states the condition, never the wording, and is API once released:
//! reword a sentence freely, but do not rename or reuse its reason.
//!
//! The reasons a disc is held for are
//! [`DiscImportReason`](crate::error_reasons::disc::DiscImportReason).

crate::reason_codes! {
    /// Every reason of the import area that is not about a disc's titles.
    /// Clients key translations on the codes, so adding, renaming, or removing
    /// one must be deliberate.
    pub enum ImportReason {
        /// Cannot safely upgrade this file because no configured media root could be resolved.
        MediaRootRequired => "IMPORT_MEDIA_ROOT_REQUIRED",
        /// Refusing to upgrade because the old file is outside the current media roots; keep the old root configured until existing files are moved, replaced, or deleted.
        PathOutsideLibraryRoot => "IMPORT_PATH_OUTSIDE_LIBRARY_ROOT",
        /// Refusing to upgrade because no recycle bin settings could be resolved for the old file's root.
        RecycleBinConfigRequired => "IMPORT_RECYCLE_BIN_CONFIG_REQUIRED",
        /// Refusing to replace the old file during the upgrade because it is a symlink.
        SymlinkRefused => "IMPORT_SYMLINK_REFUSED",
        /// Refusing to replace the old file during the upgrade because it is not a regular file.
        RegularFileRequired => "IMPORT_REGULAR_FILE_REQUIRED",
        /// Refusing to upgrade because the recycle bin path is unsafe.
        UpgradeRecycleBinPathUnsafe => "IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE",
        /// The destination holds something this import did not place: a file that appeared before the copy, or one in the way of restoring the old file's backup. Nothing there was replaced.
        DestinationOccupied => "IMPORT_DESTINATION_OCCUPIED",
        /// A script's trigger cannot be changed after it is created.
        ScriptSTriggerCannotChangedAfterCreated => "IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED",
        /// Script was not found.
        ScriptNotFound => "IMPORT_SCRIPT_NOT_FOUND",
        /// Scheduled scripts require a schedule.
        ScheduledScriptsRequireSchedule => "IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE",
        /// No arr source warmup result was not found.
        ArrSourceWarmupResultNotFound => "IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND",
        /// No prowlarr warmup result was not found.
        ProwlarrWarmupResultNotFound => "IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND",
        /// External import setup secret draft cannot be empty; clear the draft instead.
        ExternalImportSetupSecretDraftCannotEmpty => "IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY",
        /// The external import setup supports at most 25 instance API keys.
        ExternalImportSetupSecretDraftSupportsMostInstanceApiKeys => "IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS",
        /// The external import setup supports at most 500 overrides of each kind.
        ExternalImportSetupSecretDraftSupportsMost => "IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST",
        /// Duplicate external import setup instanceId.
        ExternalImportSetupInstanceidDuplicated => "IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED",
        /// The external import setup lists the same entry more than once.
        ExternalImportSetupDedupkeyDuplicated => "IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED",
        /// An external import setup secret cannot be empty.
        ExternalImportSetupSecretDraftRequired => "IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED",
        /// An external import setup secret is too long.
        ExternalImportSetupSecretDraftOutOfRange => "IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE",
        /// The completed download has not been observed yet; release again once it has.
        CompletedDownloadNotObservedYet => "IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET",
        /// The grab this download came from could not be resolved; release again once it can.
        GrabDownloadCameCouldNotResolved => "IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED",
        /// Manual import path is not accessible.
        ManualImportPathUnavailable => "IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE",
        /// Manual import file must have a file name.
        ManualImportFileInvalid => "IMPORT_MANUAL_IMPORT_FILE_INVALID",
        /// Manual import source root is not accessible.
        ManualImportSourceRootUnavailable => "IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE",
        /// Manual import file is not accessible.
        ManualImportFileUnavailable => "IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE",
        /// Manual import file is outside the trusted source root.
        ManualImportFileOutsideTrustedSourceRoot => "IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT",
        /// Manual import source root is not a file or directory.
        ManualImportSourceRootNotFileDirectory => "IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY",
        /// Manual import file path is outside the trusted source root.
        ManualImportFilePathOutsideTrustedSourceRoot => "IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT",
        /// Manual import source is not a file.
        ManualImportSourceNotFile => "IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE",
        /// Disc import targets must exactly match its explicit episode mappings.
        DiscImportTargetsInvalid => "IMPORT_DISC_IMPORT_TARGETS_INVALID",
        /// Import was not found.
        ResourceNotFound => "IMPORT_RESOURCE_NOT_FOUND",
        /// Only failed or skipped imports can be retried.
        StatusOnlyFailedSkippedImportsRetried => "IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED",
        /// You do not have access to this library.
        LibraryAccessDenied => "IMPORT_LIBRARY_ACCESS_DENIED",
        /// This download is already being imported.
        DownloadAlreadyBeingImported => "IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED",
        /// The import changed while retry was requested; refresh its history.
        ChangedWhileRetryRequested => "IMPORT_CHANGED_WHILE_RETRY_REQUESTED",
        /// The manual import source is unavailable.
        SourceUnavailable => "IMPORT_SOURCE_UNAVAILABLE",
        /// The download is busy or the import changed; refresh and retry.
        DownloadBusyImportChanged => "IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED",
        /// An import of this download has no title to authorize its release against.
        DownloadNoTitleAuthorizeReleaseAgainst => "IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST",
        /// Releasing these sources also releases an import for a title you may not resolve imports for.
        ReleasingTheseSourcesAlsoReleasesImportTitleMayNotResolveImports => "IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS",
        /// This download has no stable identity yet; its sources stay held.
        DownloadNoStableIdentityYet => "IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET",
        /// This download is still being imported; release its sources once that finishes.
        DownloadStillBeingImported => "IMPORT_DOWNLOAD_STILL_BEING_IMPORTED",
        /// This import is not holding its sources.
        NotHoldingSources => "IMPORT_NOT_HOLDING_SOURCES",
        /// The archive matched a title, but its extracted files could not be moved to the title's destination without copying.
        ArchiveMatchedTitleButExtractedWorkspaceCouldNotMovedWithoutCopying => "IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING",
        /// The archive matched a title but could not be extracted again under the title's destination.
        ArchiveReextractionFailed => "IMPORT_ARCHIVE_REEXTRACTION_FAILED",
        /// The manually chosen title is not the title this download was submitted for.
        ManualTitleOutsideDurableScryerSubmissionTitle => "IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE",
        /// Scene subtitle file count limit exceeded; workspace preserved.
        SceneSubtitleFileCountLimitExceeded => "IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED",
        /// Scene subtitle aggregate size limit exceeded; workspace preserved.
        SceneSubtitleAggregateSizeLimitExceeded => "IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED",
        /// Scene subtitle delivery context is unavailable.
        SceneSubtitleDeliveryContextUnavailable => "IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE",
        /// Imported video has no filename stem.
        ImportedVideoNoFilenameStem => "IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM",
        /// Imported video has no parent directory.
        ImportedVideoNoParentDirectory => "IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY",
        /// Multiple scene subtitles map to the same destination; sources preserved.
        MultipleSceneSubtitlesMapSameDestination => "IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION",
        /// Scene subtitle staging workspace is unavailable.
        SceneSubtitleStagingWorkspaceUnavailable => "IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE",
        /// Insufficient disk allowance for scene subtitles; workspace preserved.
        InsufficientDiskAllowanceSceneSubtitles => "IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES",
        /// Scene subtitle lies outside its owned workspace.
        SceneSubtitleLiesOutsideOwnedWorkspace => "IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE",
        /// Scene subtitle workspace identity changed.
        SceneSubtitleWorkspaceIdentityChanged => "IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED",
        /// Invalid scene subtitle path component.
        SceneSubtitlePathComponentInvalid => "IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID",
        /// Invalid scene subtitle path.
        SceneSubtitlePathInvalid => "IMPORT_SCENE_SUBTITLE_PATH_INVALID",
        /// Scene subtitle is not a regular file.
        SceneSubtitleNotRegularFile => "IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE",
        /// Scene subtitle path has no filename.
        SceneSubtitlePathNoFilename => "IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME",
        /// Scene subtitle handle lies outside its owned workspace or is a reparse point.
        SceneSubtitleHandleLiesOutsideOwnedWorkspaceReparsePoint => "IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT",
        /// Scene subtitle handle path is invalid UTF-16.
        SceneSubtitleHandlePathInvalidUtf16 => "IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16",
        /// Scene subtitle path contains a symlink.
        SceneSubtitlePathContainsSymlink => "IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK",
        /// Client-reported subtitle is a reparse point.
        ClientReportedSubtitleReparsePoint => "IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT",
        /// Client-reported subtitle is not a regular file.
        ClientReportedSubtitleNotRegularFile => "IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE",
        /// Scene subtitle directory nesting limit exceeded.
        SceneSubtitleDirectoryNestingLimitExceeded => "IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED",
        /// Scene subtitle directory entry limit exceeded.
        SceneSubtitleDirectoryEntryLimitExceeded => "IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED",
        /// Scene subtitle staging requires an owned archive workspace.
        SceneSubtitleStagingRequiresOwnedArchiveWorkspace => "IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE",
        /// Scene subtitle is not a bounded regular file.
        SceneSubtitleNotBoundedRegularFile => "IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE",
        /// Scene subtitle size limit exceeded.
        SceneSubtitleSizeLimitExceeded => "IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED",
        /// Scene subtitle destination already exists with different contents; source preserved.
        SceneSubtitleDestinationAlreadyExistsDifferentContents => "IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS",
        /// The import record conflicts with its completed source identity; use manual import.
        RecordConflictsCompletedSourceIdentity => "IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY",
        /// The completed source has no trustworthy download identity; use manual import.
        CompletedSourceNoTrustworthyDownloadIdentity => "IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY",
        /// The client job ID now belongs to a different download; use manual import for the retained files.
        ClientJobIdNowBelongsDifferentDownload => "IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD",
        /// This import retry is already running or awaiting reconciliation.
        RetryAlreadyRunningAwaitingReconciliation => "IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION",
        /// The download failed; retry the download before importing.
        DownloadFailed => "IMPORT_DOWNLOAD_FAILED",
        /// The download is already settled; refresh its history.
        DownloadAlreadySettled => "IMPORT_DOWNLOAD_ALREADY_SETTLED",
        /// The download client configuration no longer matches this source; use manual import.
        DownloadClientConfigurationNoLongerMatchesSource => "IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE",
        /// The client returned a different download identity; refresh and retry.
        ClientReturnedDifferentDownloadIdentity => "IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY",
        /// The client does not report a completed download; import retry cannot restart a failed or active download.
        ClientDoesNotReportCompletedDownload => "IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD",
        /// The client's current download state could not be established; try again when its history is available.
        DownloadStateUnavailable => "IMPORT_DOWNLOAD_STATE_UNAVAILABLE",
        /// No completed import attempt is available to retry; use manual import.
        NoCompletedImportAttemptUnavailable => "IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE",
        /// A newer import attempt owns this download; refresh its history.
        NewerImportAttemptOwnsDownload => "IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD",
        /// Retry import record was not found.
        RetryImportRecordNotFound => "IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND",
        /// This download is awaiting import retry reconciliation.
        DownloadAwaitingImportRetryReconciliation => "IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION",
        /// Media file was not found.
        MediaFileNotFound => "IMPORT_MEDIA_FILE_NOT_FOUND",
        /// Saved disc selection changed before import metadata was published.
        SavedDiscSelectionChangedBeforeImportMetadataPublished => "IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED",
        /// Media file changed before import metadata was published.
        MediaFileChangedBeforeImportMetadataPublished => "IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED",
        /// Archive extraction requires a resolved import destination before staging output.
        ArchiveExtractionRequiresResolvedImportDestinationBeforeStagingOutput => "IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT",
        /// The archive holds archives nested more than 2 levels deep.
        ArchiveHoldsArchivesNestedMoreLevelsDeep => "IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP",
        /// The archive holds more than 16 nested archives.
        ArchiveHoldsMoreNestedArchives => "IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES",
        /// The archive output directory is not inside the staging workspace.
        ArchiveOutputDirectoryNotInsideStagingWorkspace => "IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE",
        /// The archive staging output directory is not empty.
        ArchiveStagingOutputDirectoryNotEmpty => "IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY",
        /// The archive source lies inside its own extraction output.
        ArchiveSourceLiesInsideOwnExtractionOutput => "IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT",
        /// Archive source must not be a symlink.
        ArchiveSourceSymlinkForbidden => "IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN",
        /// The archives lie on a network share, where they cannot be extracted.
        ArchiveSourceOnNetworkShare => "IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE",
        /// The download holds more than 256 archive sets.
        DownloadHoldsMoreArchiveSets => "IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS",
        /// Archive source metadata exceeds entry limit.
        ArchiveSourceMetadataExceedsEntryLimit => "IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT",
        /// Archive source metadata must identify a regular file.
        ArchiveSourceMetadataMustIdentifyRegularFile => "IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE",
        /// Archive source metadata escapes its source directory.
        ArchiveSourceMetadataEscapesSourceDirectory => "IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY",
        /// The archive plugin does not support extracting this archive format.
        ArchivePluginDoesNotSupportExtraction => "IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION",
        /// Archive plugin manifest output is not a regular file.
        ArchivePluginManifestOutputNotRegularFile => "IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE",
        /// The archive plugin's manifest lists a different size for an extracted file.
        ArchivePluginManifestSizeMismatch => "IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH",
        /// Archive plugin output contains too many entries.
        ArchivePluginOutputContainsTooManyEntries => "IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES",
        /// Archive plugin output contains a symlink.
        ArchivePluginOutputContainsSymlink => "IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK",
        /// Archive plugin output contains too many directories.
        ArchivePluginOutputContainsTooManyDirectories => "IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES",
        /// Archive plugin output is not a regular file.
        ArchivePluginOutputNotRegularFile => "IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE",
        /// Archive plugin output contains too many files.
        ArchivePluginOutputContainsTooManyFiles => "IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES",
        /// Archive plugin output is too large.
        ArchivePluginOutputTooLarge => "IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE",
        /// The archive plugin's output exceeds the 2 TiB limit.
        ArchivePluginOutputExceedsBytes => "IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES",
        /// Unsafe archive entry path.
        UnsafeArchiveEntryPath => "IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH",
        /// Archive entry escapes extraction directory.
        ArchiveEntryEscapesExtractionDirectory => "IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY",
        /// Archive source is not a regular directory.
        ArchiveSourceNotRegularDirectory => "IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY",
        /// Archive discovery entry limit exceeded.
        ArchiveDiscoveryEntryLimitExceeded => "IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED",
        /// Archive discovery directory or depth limit exceeded.
        ArchiveDiscoveryDirectoryDepthLimitExceeded => "IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED",
        /// Manual import source has a conflicting canonical download identity.
        ManualImportSourceConflictingCanonicalDownloadIdentity => "IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY",
        /// Manual import title does not match the Scryer submission that grabbed this download.
        ManualImportTitleDoesNotMatchScryerSubmissionGrabbedDownload => "IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD",
        /// Extracted archive workspace is not accessible.
        ExtractedArchiveWorkspaceUnavailable => "IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE",
        /// Disc selection cannot include a separate episode or series-movie target.
        DiscSelectionCannotIncludeSeparateEpisodeSeriesMovieTarget => "IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET",
        /// Invalid disc selection or mapping limit exceeded.
        DiscSelectionMappingLimitExceededInvalid => "IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID",
        /// Disc titles require distinct, explicit single-episode mappings.
        DiscTitlesRequireDistinctExplicitSingleEpisodeMappings => "IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS",
        /// Episodic discs require playback-title mappings; movie discs cannot map episodes.
        EpisodicDiscsRequirePlaybackTitleMappings => "IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS",
        /// Manual import mapping requires episode_id or series_movie_link_id.
        ManualImportMappingRequiresEpisodeIdSeriesMovieLinkId => "IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID",
        /// Manual import mapping cannot include both episode_id and series_movie_link_id.
        ManualImportMappingCannotIncludeBothEpisodeIdSeriesMovieLinkId => "IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID",
        /// At least one manual import candidate is required.
        ManualImportCandidateRequired => "IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED",
        /// Manual import candidate id is required.
        ManualImportCandidateIdRequired => "IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED",
        /// Manual import candidate ids must be unique.
        ManualImportCandidateIdsInvalid => "IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID",
        /// Manual import episode target is unavailable.
        ManualImportEpisodeTargetUnavailable => "IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE",
        /// A manual import episode target does not belong to this title.
        ManualImportEpisodeTargetDoesNotBelongTitle => "IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE",
        /// Manual import series movie target is unavailable.
        ManualImportSeriesMovieTargetUnavailable => "IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE",
        /// A manual import series movie target does not belong to this title.
        ManualImportSeriesMovieTargetDoesNotBelongTitle => "IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE",
        /// Manual import source root is required.
        ManualImportSourceRootRequired => "IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED",
        /// A mapped disc episode no longer belongs to the import title.
        MappedDiscEpisodeNoLongerBelongsImportTitle => "IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE",
        /// Manual import request is missing an actor.
        ManualImportRequestMissingActor => "IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR",
        /// Manual import request actor no longer exists.
        ManualImportRequestActorNoLongerExists => "IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS",
        /// Cleanup locator is reused or identity is ambiguous.
        CleanupLocatorReusedIdentityAmbiguous => "IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS",
        /// The download client's completed download is unavailable for payload cleanup.
        DownloadClientCompletedDownloadNotFound => "IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND",
        /// The download payload directory has too many entries to inventory safely.
        DownloadPayloadDirectoryTooManyEntriesInventorySafely => "IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY",
        /// The download payload directory is no longer a real directory.
        DownloadPayloadDirectoryNoLongerRealDirectory => "IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY",
        /// A download payload inventory entry is not a safe relative path.
        DownloadPayloadInventoryEntryNotSafeRelativePath => "IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH",
        /// NZBGet cleanup identity changed.
        NzbgetCleanupIdentityChanged => "IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED",
        /// Nzbget terminal cleanup metadata is unavailable was not found.
        NzbgetTerminalCleanupMetadataNotFound => "IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND",
        /// NZBGet native deletion path is unverified.
        NzbgetNativeDeletionPathUnverified => "IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED",
        /// NZBGet native deletion parent is unavailable.
        NzbgetNativeDeletionParentUnavailable => "IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE",
        /// NZBGet history removal would delete retained or unverified data.
        NzbgetHistoryRemovalWouldDeleteRetainedUnverifiedData => "IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA",
        /// Download client payload cleanup requires a configured client id.
        DownloadClientPayloadCleanupRequiresConfiguredClientId => "IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID",
        /// Download client was not found.
        DownloadClientNotFound => "IMPORT_DOWNLOAD_CLIENT_NOT_FOUND",
        /// Download client path mapping has an unusable local root.
        DownloadClientPathMappingUnusableLocalRoot => "IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT",
        /// Download client payload path must be absolute.
        DownloadClientPayloadPathInvalid => "IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID",
        /// Download client payload path must not be a filesystem root or contain traversal.
        PayloadPathUnsafe => "IMPORT_PAYLOAD_PATH_UNSAFE",
        /// Refusing to delete the download client's output root.
        CleanupTargetIsOutputRoot => "IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT",
        /// Payload overlaps a recycle root.
        PayloadOverlapsRecycleRoot => "IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT",
        /// Refusing to delete the download client payload because it overlaps a configured library root.
        CleanupTargetOverlapsLibraryRoot => "IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT",
        /// File payload cleanup requires durable job ownership.
        FilePayloadCleanupRequiresDurableJobOwnership => "IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP",
        /// File payload ownership is unverified; retaining source and client entry.
        FilePayloadOwnershipUnverified => "IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED",
        /// File payload changed since import; retaining source and client entry.
        FilePayloadChangedSinceImport => "IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT",
        /// Payload directory ownership is unverified; refusing shared-directory deletion.
        PayloadDirectoryOwnershipUnverified => "IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED",
        /// The network share folder a download was imported from no longer resolves to the location that was saved, so its files are kept.
        PayloadShareLocationUnresolved => "IMPORT_PAYLOAD_SHARE_LOCATION_UNRESOLVED",
        /// The download client payload path is not a file, directory, or symlink.
        DownloadClientPayloadPathNotFileDirectorySymlink => "IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK",
        /// The download client payload cleanup checkpoint is not a directory.
        DownloadClientPayloadCleanupCheckpointNotDirectory => "IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY",
        /// The download client payload path is outside the client's output root.
        DownloadClientPayloadPathOutsideOutputRoot => "IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT",
        /// The download client payload path passes through a symlink.
        DownloadClientPayloadPathTraversesSymlink => "IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK",
        /// You do not have access to any libraries.
        DoNotAccessAnyLibraries => "IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES",
        /// Active import stream was not found.
        ActiveImportStreamNotFound => "IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND",
        /// The import is no longer cancellable.
        Unavailable => "IMPORT_UNAVAILABLE",
        /// The recorded cleanup state is invalid.
        CleanupStateInvalid => "IMPORT_CLEANUP_STATE_INVALID",
        /// The recorded cleanup has no valid routing attribution.
        CleanupAttributionMissing => "IMPORT_CLEANUP_ATTRIBUTION_MISSING",
        /// The source file was not found.
        FileNotFound => "IMPORT_FILE_NOT_FOUND",
        /// The filesystem denied access to the import.
        PermissionDenied => "IMPORT_PERMISSION_DENIED",
        /// There is not enough disk space to import the file.
        DiskFull => "IMPORT_DISK_FULL",
        /// The filesystem operation failed.
        IoFailed => "IMPORT_IO_FAILED",
        /// The episode was not found.
        EpisodeNotFound => "IMPORT_EPISODE_NOT_FOUND",
        /// The episode could not be loaded.
        EpisodeLookupFailed => "IMPORT_EPISODE_LOOKUP_FAILED",
        /// The source download failed.
        SourceJobFailed => "IMPORT_SOURCE_JOB_FAILED",
        /// The existing destination is the source's own entry, so removing the source would remove the only copy. Nothing was removed. An import of a download ends on that file, and the client may remove its entry but not its data; the import is held only when that could not be recorded.
        DestinationIsSource => "IMPORT_DESTINATION_IS_SOURCE",
        /// Could not tell whether the existing destination, or the library file a re-run found already imported, is the source's own entry: a read failed, the source could not be set aside or its set-aside name was taken, or it could not be put back. Nothing was removed. An import that holds no sources fails and is retried; it stops for reconciliation where it holds its sources, or where a set-aside source could not be put back at its name, which [`crate::error_reasons::import::KEPT_PATH_FACT`] then names.
        DestinationAliasUnknown => "IMPORT_DESTINATION_ALIAS_UNKNOWN",
        /// A copy that failed was kept at its destination, named by [`crate::error_reasons::import::KEPT_PATH_FACT`], because the source no longer holds the file.
        CopyKeptSourceGone => "IMPORT_COPY_KEPT_SOURCE_GONE",
        /// A file this import did not record already holds the destination name, and its content is not the source's at the operator's verification depth. Both files were kept.
        DestinationContentDiffers => "IMPORT_DESTINATION_CONTENT_DIFFERS",
        /// The library file an import would replace could not be compared with the source, so it was left in place and the import is retried.
        IncumbentIdentityUndecided => "IMPORT_INCUMBENT_IDENTITY_UNDECIDED",
        /// Automatic import of a download ran several passes in a row that ended the same way and imported nothing new, so it stopped retrying. Retrying the import starts the count again.
        RetryLimitReached => "IMPORT_RETRY_LIMIT_REACHED",
        /// The library file a re-run would replace was placed by this same download, so it was kept and counted as already present.
        IncumbentPlacedByThisDownload => "IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD",
        /// An extra video beside the download's episode names no episode; it was left in the download and not imported.
        UnparseableEpisodeMember => "IMPORT_UNPARSEABLE_EPISODE_MEMBER",
        /// A file's number resolved to one episode, but its name carries the title of exactly one other episode of the series and not that episode's own, so it is held for manual import rather than filed by number or remapped.
        EpisodeTitleNamesAnotherEpisode => "IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE",
        /// The destination folder no longer resolved to the folder the import approved once the file was placed, so the placed file was not catalogued and the import is retried.
        DestinationParentChanged => "IMPORT_DESTINATION_PARENT_CHANGED",
        /// Preparing to replace the library file failed, so the new file was not placed and the existing file was kept.
        UpgradePreparationFailed => "IMPORT_UPGRADE_PREPARATION_FAILED",
        /// A manual-import verdict request named more files, or more episodes for one file, than one request may carry.
        ManualImportVerdictRequestTooLarge => "IMPORT_MANUAL_IMPORT_VERDICT_REQUEST_TOO_LARGE",
        /// The library file an upgrade would replace is kept for another quality profile of the title, so it was left in place.
        IncumbentOtherQualityProfile => "IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE",
        /// The import's destination path is already catalogued for another quality profile of the title.
        DestinationOtherQualityProfile => "IMPORT_DESTINATION_OTHER_QUALITY_PROFILE",
        /// The import names a quality profile the title does not have, or no longer has, so it is held for manual import.
        QualityProfileNotOnTitle => "IMPORT_QUALITY_PROFILE_NOT_ON_TITLE",
        /// The download client reported a file the library already has for another title, so nothing was imported and the file was left where it is.
        ReportedSourceIsLibraryFile => "IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE",
        /// The download client reported a file that lies in a recycle folder, so nothing was imported and the file was left where it is.
        ReportedSourceInRecycleFolder => "IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER",
    }
}
