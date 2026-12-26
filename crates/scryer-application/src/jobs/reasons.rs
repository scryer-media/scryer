//! Reasons of the jobs area.

crate::reason_codes! {
    /// Why a job, a scheduled script or a run of one was refused or stopped.
    pub enum JobsReason {
        /// This script is not a scheduled script.
        ScriptNotScheduledScript => "JOB_SCRIPT_NOT_SCHEDULED_SCRIPT",
        /// This scheduled script is disabled.
        ScheduledScriptDisabled => "JOB_SCHEDULED_SCRIPT_DISABLED",
        /// Script was not found.
        ScriptNotFound => "JOB_SCRIPT_NOT_FOUND",
        /// This job is already running.
        AlreadyRunning => "JOB_ALREADY_RUNNING",
        /// This scheduled script is already running.
        ScheduledScriptAlreadyRunning => "JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING",
        /// Custom job run does not name a script.
        CustomJobRunDoesNotNameScript => "JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT",
        /// This scheduled script no longer exists.
        ScheduledScriptNoLongerExists => "JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS",
        /// You do not have permission to perform this action.
        ActionPermissionDenied => "JOB_ACTION_PERMISSION_DENIED",
        /// A custom job run needs the id of the scheduled script to run.
        CustomJobRunNeedsIdScheduledScriptRun => "JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN",
        /// Full-hash backfill is shutting down.
        FullHashBackfillShuttingDown => "JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN",
        /// Artwork encoding is shutting down.
        ArtworkEncodingShuttingDown => "JOB_ARTWORK_ENCODING_SHUTTING_DOWN",
        /// This job can only run on its configured schedule.
        OnlyRunConfiguredSchedule => "JOB_ONLY_RUN_CONFIGURED_SCHEDULE",
        /// This job has no libraries to run on.
        NoLibraries => "JOB_NO_LIBRARIES",
        /// Background library refresh is temporarily disabled.
        BackgroundLibraryRefreshTemporarilyDisabled => "JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED",
        /// Title deletion jobs must be started from the title deletion mutation.
        TitleDeletionJobsInvalid => "JOB_TITLE_DELETION_JOBS_INVALID",
        /// Title rename jobs must be started from the rename mutation.
        TitleRenameJobsInvalid => "JOB_TITLE_RENAME_JOBS_INVALID",
        /// Library deletion jobs must be started from the library deletion mutation.
        LibraryDeletionJobsInvalid => "JOB_LIBRARY_DELETION_JOBS_INVALID",
        /// Media file deletion jobs must be started from the media file deletion mutation.
        MediaFileDeletionJobsInvalid => "JOB_MEDIA_FILE_DELETION_JOBS_INVALID",
        /// Select files, seasons, or titles to refresh scores.
        SelectFilesSeasonsTitlesRefreshScores => "JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES",
        /// Recycle restore jobs must be started from the recycle restore mutation.
        RecycleRestoreJobsInvalid => "JOB_RECYCLE_RESTORE_JOBS_INVALID",
        /// Recycle purge jobs must be started from the recycle bin mutation.
        RecyclePurgeJobsInvalid => "JOB_RECYCLE_PURGE_JOBS_INVALID",
        /// Acquisition search jobs must be started from the acquisition search mutation.
        AcquisitionSearchJobsInvalid => "JOB_ACQUISITION_SEARCH_JOBS_INVALID",
        /// Release grab jobs must be started from the grab mutation.
        ReleaseGrabJobsInvalid => "JOB_RELEASE_GRAB_JOBS_INVALID",
        /// Application upgrade jobs must be started from the application upgrade mutation.
        ApplicationUpgradeJobsInvalid => "JOB_APPLICATION_UPGRADE_JOBS_INVALID",
        /// Location operations must be started from the location operation mutation.
        LocationOperationsInvalid => "JOB_LOCATION_OPERATIONS_INVALID",
        /// Imports run when a download completes or a manual import is queued.
        ImportJobsInvalid => "JOB_IMPORT_JOBS_INVALID",
        /// A pass of a background service runs when that service starts it.
        ServicePassJobsInvalid => "JOB_SERVICE_PASS_JOBS_INVALID",
        /// A restore, an interactive search or an import read starts from its
        /// own screen, not from the job list.
        OwnFlowJobsInvalid => "JOB_OWN_FLOW_JOBS_INVALID",
        /// Discovery incremental requires an active generation.
        DiscoveryIncrementalRequiresActiveGeneration => "JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION",
        /// Discovery incremental requires a previous fingerprint.
        DiscoveryIncrementalRequiresPreviousFingerprint => "JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT",
        /// Select at least one recycle-bin item.
        RecycleBinItemRequired => "JOB_RECYCLE_BIN_ITEM_REQUIRED",
        /// Recycle bin batches are limited to 250 items.
        RecycleBinBatchesLimitedItems => "JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS",
        /// Recycle-bin batches cannot include the same item more than once.
        RecycleBinBatchesCannotIncludeSameItemMoreOnce => "JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE",
        /// Refusing to replace the restore destination because it is a symlink.
        SymlinkRefused => "JOB_SYMLINK_REFUSED",
        /// Refusing to replace the restore destination because it is not a regular file.
        RegularFileRequired => "JOB_REGULAR_FILE_REQUIRED",
        /// Refusing to replace the file because the recycle bin is unavailable.
        ReplaceRecycleBinUnavailable => "JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE",
        /// You do not have permission to view the recycle bin.
        ViewRecycleBinPermissionDenied => "JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED",
        /// A restore is already running for this recycle bin entry.
        RecycleRestoreAlreadyRunning => "JOB_RECYCLE_RESTORE_ALREADY_RUNNING",
        /// Selected recycle entries cannot share the same restore destination.
        SelectedRecycleEntriesCannotShareSameRestoreDestination => "JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION",
        /// Recycle restore preview is stale; review the conflict choice again.
        RecycleRestorePreviewStale => "JOB_RECYCLE_RESTORE_PREVIEW_STALE",
        /// A recycle restore is already running for one of the selected destinations.
        RecycleRestoreAlreadyRunningOneSelectedDestinations => "JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS",
        /// Recycle entry was not found.
        RecycleEntryNotFound => "JOB_RECYCLE_ENTRY_NOT_FOUND",
        /// An operation is already running for this recycle bin entry.
        RecycleOperationAlreadyRunning => "JOB_RECYCLE_OPERATION_ALREADY_RUNNING",
        /// You do not have access to this library.
        LibraryAccessDenied => "JOB_LIBRARY_ACCESS_DENIED",
        /// Refusing to restore this recycle bin entry because its original path is outside the library roots.
        PathOutsideLibraryRoot => "JOB_PATH_OUTSIDE_LIBRARY_ROOT",
        /// Restore destination changed after confirmation; preview and retry this item.
        RestoreDestinationChangedAfterConfirmation => "JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION",
        /// Emptying the recycle bin is already running.
        EmptyingRecycleBinAlreadyRunning => "JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING",
        /// The requested background task failed.
        TaskFailed => "JOB_TASK_FAILED",
        /// The run is not active in this process.
        RunNotActive => "JOB_RUN_NOT_ACTIVE",
        /// The run does not honour a cancel.
        RunNotCancellable => "JOB_RUN_NOT_CANCELLABLE",
        /// The run does not honour pause and resume.
        RunNotPausable => "JOB_RUN_NOT_PAUSABLE",
        /// Resume was asked for a run that is not paused.
        RunNotPaused => "JOB_RUN_NOT_PAUSED",
        /// A cancel was already asked for, so the run cannot be paused or resumed.
        RunCancelRequested => "JOB_RUN_CANCEL_REQUESTED",
        /// Only the run's owner or a system-settings manager may control it.
        RunControlDenied => "JOB_RUN_CONTROL_DENIED",
        /// The run is shared by every user, so only a system-settings manager may
        /// cancel it, its owner included.
        RunSharedCancelDenied => "JOB_RUN_SHARED_CANCEL_DENIED",
        /// The run's work ended without reporting an outcome.
        RunAbandoned => "JOB_RUN_ABANDONED",
        /// The run stopped because a cancel was asked for.
        RunCancelled => "JOB_RUN_CANCELLED",
    }
}
