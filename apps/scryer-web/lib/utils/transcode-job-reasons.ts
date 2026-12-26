/**
 * What a transcode job waits for, why it is held, or why it ended, by the
 * reason code the server records
 * (`crates/scryer-application/src/transcoding/jobs/refusal.rs`).
 */
export const TRANSCODE_JOB_REASON_KEYS = {
  TRANSCODE_JOB_PASS_FAILED: "transcoding.job.reason.passFailed",
  // How the last pass of a job that kept failing ended, as its run shows.
  PASS_FFMPEG_FAILED: "transcoding.job.reason.passEnd.ffmpegFailed",
  PASS_STALLED: "transcoding.job.reason.passEnd.stalled",
  PASS_UPLOAD_FAILED: "transcoding.job.reason.passEnd.uploadFailed",
  PASS_WORKER_ERROR: "transcoding.job.reason.passEnd.workerError",
  PASS_SOURCE_FAILED: "transcoding.job.reason.passEnd.sourceFailed",
  PASS_SCRATCH_LOW: "transcoding.job.reason.passEnd.scratchLow",
  PASS_WORKER_PANICKED: "transcoding.job.reason.passEnd.workerPanicked",
  PASS_STOP_TIMED_OUT: "transcoding.job.reason.passEnd.stopTimedOut",
  PASS_FIELD_SCAN_TIMED_OUT: "transcoding.job.reason.passEnd.fieldScanTimedOut",
  TRANSCODE_JOB_PASS_REFUSED: "transcoding.job.reason.passRefused",
  TRANSCODE_JOB_WORKER_REFUSED: "transcoding.job.reason.workerRefused",
  TRANSCODE_JOB_SOURCE_SIZE_OUT_OF_RANGE:
    "transcoding.job.reason.sourceSizeOutOfRange",
  TRANSCODE_JOB_SOURCE_UNREADABLE: "transcoding.job.reason.sourceUnreadable",
  TRANSCODE_JOB_SOURCE_CHANGED: "transcoding.job.reason.sourceChanged",
  TRANSCODE_JOB_SOURCE_MOVED: "transcoding.job.reason.sourceMoved",
  TRANSCODE_JOB_ASSEMBLY_UNAVAILABLE:
    "transcoding.job.reason.assemblyUnavailable",
  TRANSCODE_JOB_ASSEMBLY_FAILED: "transcoding.job.reason.assemblyFailed",
  TRANSCODE_JOB_WAITING_FOR_FFMPEG_FIX:
    "transcoding.job.reason.waitingForFfmpegFix",
  TRANSCODE_JOB_WAITING_FOR_SCRATCH_SPACE:
    "transcoding.job.reason.waitingForScratchSpace",
  TRANSCODE_JOB_PAUSED_BY_OPERATOR: "transcoding.job.reason.pausedByOperator",
  TRANSCODE_JOB_PAUSED_BY_SCHEDULE: "transcoding.job.reason.pausedBySchedule",
  TRANSCODE_JOB_PAUSED_BY_PAUSE_SWITCH:
    "transcoding.job.reason.pausedByPauseSwitch",
  TRANSCODE_DISABLED_BY_ENVIRONMENT:
    "transcoding.refusal.disabledByEnvironment",
  TRANSCODE_JOB_WAITING_FOR_SCHEDULE:
    "transcoding.job.reason.waitingForSchedule",
  TRANSCODE_JOB_WAITING_FOR_PAUSE_SWITCH:
    "transcoding.job.reason.waitingForPauseSwitch",
  TRANSCODE_JOB_WAITING_FOR_WORKER: "transcoding.job.reason.waitingForWorker",
  TRANSCODE_JOB_WAITING_FOR_FREE_WORKER:
    "transcoding.job.reason.waitingForFreeWorker",
  TRANSCODE_JOB_WAITING_FOR_CAPABLE_WORKER:
    "transcoding.job.reason.waitingForCapableWorker",
  TRANSCODE_JOB_WAITING_FOR_TEN_BIT_ENCODER:
    "transcoding.job.reason.waitingForTenBitEncoder",
  TRANSCODE_JOB_WAITING_FOR_DOLBY_VISION_ENCODER:
    "transcoding.job.reason.waitingForDolbyVisionEncoder",
  TRANSCODE_JOB_WAITING_FOR_NEWER_WORKER:
    "transcoding.job.reason.waitingForNewerWorker",
  TRANSCODE_JOB_ATTACHMENTS_LOST: "transcoding.job.reason.attachmentsLost",
  // A run the worker refused under one of these pass-builder guards records
  // the guard's code as its outcome.
  GUARD_BIT_DEPTH: "transcoding.job.reason.guardBitDepth",
  GUARD_DOLBY_VISION: "transcoding.job.reason.guardDolbyVision",
  GUARD_FILTER: "transcoding.job.reason.guardFilter",
  GUARD_SUBTITLE: "transcoding.job.reason.guardSubtitle",
  TRANSCODE_JOB_WAITING_IN_QUEUE: "transcoding.job.reason.waitingInQueue",
  TRANSCODE_JOB_WAITING_FOR_WORKER_RETURN:
    "transcoding.job.reason.waitingForWorkerReturn",
  TRANSCODE_JOB_WAITING_FOR_DISC: "transcoding.job.reason.waitingForDisc",
  TRANSCODE_JOB_WAITING_FOR_DISC_COPY_WORKER:
    "transcoding.job.reason.waitingForDiscCopyWorker",
  TRANSCODE_JOB_WAITING_FOR_WORKER_SCRATCH:
    "transcoding.job.reason.waitingForWorkerScratch",
  TRANSCODE_JOB_DISC_TITLE_CHANGED: "transcoding.job.reason.discTitleChanged",
  TRANSCODE_JOB_DISC_COPY_GONE: "transcoding.job.reason.discCopyGone",
  TRANSCODE_JOB_DISC_COPY_DAMAGED: "transcoding.job.reason.discCopyDamaged",
  TRANSCODE_JOB_WAITING_TO_READ_AGAIN:
    "transcoding.job.reason.waitingToReadAgain",
  TRANSCODE_JOB_NOT_WORTH_ENCODING: "transcoding.job.reason.notWorthEncoding",
  TRANSCODE_JOB_OUTPUT_REJECTED: "transcoding.job.reason.outputRejected",
  TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH:
    "transcoding.job.reason.outputTrackMismatch",
  TRANSCODE_JOB_PLACEMENT_FAILED: "transcoding.job.reason.placementFailed",
  TRANSCODE_JOB_PLACEMENT_WAITING_FOR_SPACE:
    "transcoding.job.reason.placementWaitingForSpace",
  TRANSCODE_JOB_PLACEMENT_WAITING: "transcoding.job.reason.placementWaiting",
  TRANSCODE_JOB_DESTINATION_TAKEN: "transcoding.job.reason.destinationTaken",
  TRANSCODE_JOB_ORIGINAL_NOT_CHOSEN: "transcoding.job.reason.originalNotChosen",
  TRANSCODE_JOB_EPISODE_UNLINKED: "transcoding.job.reason.episodeUnlinked",
  TRANSCODE_JOB_DIED_WITH_SCRYER: "transcoding.job.reason.diedWithScryer",
  TRANSCODE_JOB_WAITING_AFTER_LOST_RUN:
    "transcoding.job.reason.waitingAfterLostRun",
  TRANSCODE_JOB_RUNS_KEPT_BEING_LOST:
    "transcoding.job.reason.runsKeptBeingLost",
  TRANSCODE_JOB_WORKER_AWAY_TOO_LONG:
    "transcoding.job.reason.workerAwayTooLong",
  TRANSCODE_JOB_RUN_PANICKED: "transcoding.job.reason.runPanicked",
  TRANSCODE_JOB_FFMPEG_CRASHED: "transcoding.job.reason.ffmpegCrashed",
  TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED:
    "transcoding.job.reason.discSeamCheckFailed",
  TRANSCODE_JOB_DISC_TRACK_MISMATCH: "transcoding.job.reason.discTrackMismatch",
  TRANSCODE_JOB_DISC_SOURCE_CHANGED: "transcoding.job.reason.discSourceChanged",
  TRANSCODE_JOB_DISC_APPEND_FAILED: "transcoding.job.reason.discAppendFailed",
  TRANSCODE_JOB_DISC_DOLBY_VISION_NOT_CARRIED:
    "transcoding.job.reason.discDolbyVisionNotCarried",
  TRANSCODE_JOB_DISC_VIDEO_NOT_CARRIED:
    "transcoding.job.reason.discVideoNotCarried",
  TRANSCODE_JOB_DISC_AUDIO_NOT_CARRIED:
    "transcoding.job.reason.discAudioNotCarried",
  TRANSCODE_JOB_DOLBY_VISION_SOURCE_UNSUPPORTED:
    "transcoding.job.reason.dolbyVisionSourceUnsupported",
  TRANSCODE_JOB_DOLBY_VISION_SETTING_UNSUPPORTED:
    "transcoding.job.reason.dolbyVisionSettingUnsupported",
  TRANSCODE_JOB_DOLBY_VISION_LOST: "transcoding.job.reason.dolbyVisionLost",
  TRANSCODE_JOB_TONEMAP_DOLBY_VISION_IPT:
    "transcoding.job.reason.tonemapDolbyVisionIpt",
  TRANSCODE_JOB_TONEMAP_SOURCE_UNKNOWN:
    "transcoding.job.reason.tonemapSourceUnknown",
  TRANSCODE_JOB_DOLBY_VISION_NEEDS_MASTERING_DISPLAY:
    "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay",
  TRANSCODE_JOB_INPUT_SEEK_FAILED: "transcoding.job.reason.inputSeekFailed",
  TRANSCODE_JOB_INPUT_SEEK_LANDED_LATE:
    "transcoding.job.reason.inputSeekLandedLate",
  TRANSCODE_JOB_NOT_FOUND: "transcoding.job.reason.notFound",
  TRANSCODE_JOB_MEDIA_FILE_NOT_FOUND:
    "transcoding.job.reason.mediaFileNotFound",
  TRANSCODE_JOB_PROFILE_NOT_FOUND: "transcoding.job.reason.profileNotFound",
  TRANSCODE_JOB_ALREADY_QUEUED: "transcoding.job.reason.alreadyQueued",
  TRANSCODE_JOB_QUEUE_FULL: "transcoding.job.reason.queueFull",
  TRANSCODE_JOB_SOURCE_NOT_ANALYZED: "transcoding.job.reason.sourceNotAnalyzed",
  TRANSCODE_JOB_SOURCE_ANALYSIS_FAILED:
    "transcoding.job.reason.sourceAnalysisFailed",
  TRANSCODE_JOB_WAITING_FOR_SOURCE: "transcoding.job.reason.waitingForSource",
  TRANSCODE_JOB_WAITING_TO_PLAN: "transcoding.job.reason.waitingToPlan",
  TRANSCODE_JOB_SOURCE_FORMAT_UNSUPPORTED:
    "transcoding.job.reason.sourceFormatUnsupported",
  TRANSCODE_JOB_NOTHING_TO_CHANGE: "transcoding.job.reason.nothingToChange",
  TRANSCODE_JOB_ATTACHMENTS_WITHOUT_SIDE_TRACK:
    "transcoding.job.reason.attachmentsWithoutSideTrack",
  TRANSCODE_JOB_SETTING_UNSUPPORTED:
    "transcoding.job.reason.settingUnsupported",
  TRANSCODE_JOB_STATE_CONFLICT: "transcoding.job.reason.stateConflict",
  TRANSCODE_JOB_SCRATCH_PATH_OUTSIDE:
    "transcoding.job.reason.scratchPathOutside",
  TRANSCODE_JOB_RETRY_UNSUPPORTED_SUBJECT:
    "transcoding.job.reason.retryUnsupportedSubject",
  TRANSCODE_JOB_SOURCE_INTERLACED: "transcoding.job.reason.sourceInterlaced",
  TRANSCODE_JOB_SOURCE_SCAN_UNKNOWN: "transcoding.job.reason.sourceScanUnknown",
  TRANSCODE_JOB_EXPERT_ENCODER_UNKNOWN:
    "transcoding.job.reason.expertEncoderUnknown",
  TRANSCODE_JOB_EXPERT_DURATION_UNKNOWN:
    "transcoding.job.reason.expertDurationUnknown",
  TRANSCODE_JOB_EXPERT_OUTPUT_FORMAT:
    "transcoding.job.reason.expertOutputFormat",
  TRANSCODE_JOB_RESUME_SETTINGS_CHANGED:
    "transcoding.job.reason.resumeSettingsChanged",
  TRANSCODE_JOB_RESUME_OPUS_NO_GRID: "transcoding.job.reason.resumeOpusNoGrid",
  TRANSCODE_JOB_RESUME_OPUS_NO_CUES: "transcoding.job.reason.resumeOpusNoCues",
  TRANSCODE_JOB_RESUME_OPUS_PHASE_BREAK:
    "transcoding.job.reason.resumeOpusPhaseBreak",
  // A queued job whose facet was turned off for the instance.
  SETTINGS_FACET_DISABLED: "error.reason.SETTINGS_FACET_DISABLED",
} as const satisfies Readonly<Record<string, string>>;

/** A transcode job reason, or a pass end, this client knows. */
export type TranscodeJobReasonCode = keyof typeof TRANSCODE_JOB_REASON_KEYS;
