import type { LibraryScanProgress } from "./library-scans";

export type JobCategory =
  "LIBRARY" | "ACQUISITION" | "MAINTENANCE" | "SUBTITLES" | "SYSTEM";

export type JobSection = "PRIMARY" | "MAINTENANCE";

export type JobScheduleKind =
  | "MANUAL"
  | "INTERVAL"
  | "STARTUP_AND_INTERVAL"
  | "DAILY_AT_TIME"
  | "CRON"
  | "WEEKLY_AT_TIME";

export type JobTriggerSource =
  | "MANUAL"
  | "SCHEDULED_STARTUP"
  | "SCHEDULED_INTERVAL"
  | "SCHEDULED_DAILY"
  | "SYSTEM_INTERNAL"
  | "RULE"
  | "QUALITY_PROFILE";

export type JobRunStatus =
  | "QUEUED"
  | "DISCOVERING"
  | "RUNNING"
  | "COMPLETED"
  | "WARNING"
  | "FAILED"
  | "PAUSED"
  | "CANCELLING"
  | "CANCELLED";

/**
 * `UNKNOWN` stands for a key this client does not know. It names no job: such a
 * run is shown under the name the server sent, and nothing is asked of the
 * server by it.
 */
export type JobKey =
  | "LIBRARY_SCAN_MOVIES"
  | "LIBRARY_SCAN_SERIES"
  | "LIBRARY_SCAN_ANIME"
  | "BACKGROUND_LIBRARY_REFRESH_MOVIES"
  | "BACKGROUND_LIBRARY_REFRESH_SERIES"
  | "BACKGROUND_LIBRARY_REFRESH_ANIME"
  | "RSS_SYNC"
  | "SUBTITLE_SEARCH"
  | "SUBTITLE_OCR_BACKLOG"
  | "PLUGIN_REGISTRY_REFRESH"
  | "HOUSEKEEPING"
  | "HEALTH_CHECKS"
  | "PENDING_RELEASE_PROCESSING"
  | "STAGED_NZB_PRUNE"
  | "FULL_HASH_BACKFILL"
  | "MEDIA_SERVER_SIGNAL_SYNC"
  | "TITLE_IMAGE_CACHE_REFRESH"
  | "ARTWORK_ENCODING"
  | "TITLE_DELETION"
  | "LIBRARY_DELETION"
  | "MEDIA_FILE_DELETION"
  | "MEDIA_FILE_RESCORE"
  | "RECYCLE_BIN_RESTORE"
  | "RECYCLE_BIN_PURGE"
  | "ACQUISITION_SEARCH"
  | "RELEASE_GRAB"
  | "AUTO_BACKUP"
  | "PROWLARR_SYNC"
  | "DISCOVERY_SYNC"
  | "LIFECYCLE_RULE_EVALUATION"
  | "LIST_SYNC"
  | "TITLE_RENAME"
  | "APPLICATION_UPGRADE"
  | "LOCATION_OPERATION"
  | "SOURCE_IMPORT"
  | "EXTERNAL_RULE_IMPORT"
  | "DOWNLOAD_IMPORT"
  | "MANUAL_IMPORT"
  | "WANTED_WALK"
  | "POSTER_OVERLAY_RECONCILE"
  | "MEDIA_SERVER_PLAYBACK_RECONCILE"
  | "TITLE_HYDRATION"
  | "BACKUP_RESTORE"
  | "INTERACTIVE_RELEASE_SEARCH"
  | "EXTERNAL_IMPORT_WARMUP"
  | "TRANSCODE"
  | "CUSTOM_JOB"
  | "UNKNOWN";

/** What decides when a built-in job runs. */
export const JOB_SCHEDULE_BASES = [
  "MANUAL",
  "FIXED_INTERVAL",
  "INDEXER_PACED",
  "SUBTITLE_SETTINGS",
  "OCR_SETTINGS",
  "BACKUP_SETTINGS",
  "DAILY_WINDOW",
  "RSS_SYNC",
  "DISCOVERY_EVALUATOR",
  "OVERLAY_SETTINGS",
] as const;
export type JobScheduleBasis = (typeof JOB_SCHEDULE_BASES)[number];

/** Why a job is waiting instead of running. */
export const JOB_WAIT_REASONS = [
  "NIGHTLY_WINDOW",
  "LIBRARY_SCANS",
  "PENDING_WORK",
  "RETRY_AFTER_ERROR",
  "REPEATED_ERRORS",
] as const;
export type JobWaitReason = (typeof JOB_WAIT_REASONS)[number];

/** Host-local opening and closing times, each `HH:MM`. */
export type JobScheduleWindow = {
  startTimeLocal: string;
  endTimeLocal: string;
};

export type JobHostClock = { now: string; utcOffsetMinutes: number };

export type JobScheduleInfo = {
  kind: JobScheduleKind;
  description: string;
  intervalSeconds: number | null;
  initialDelaySeconds: number | null;
  /** Null for a user script, or a basis this build does not know. */
  basis: JobScheduleBasis | null;
  window: JobScheduleWindow | null;
  hostClock: JobHostClock | null;
  nextRunAt: string | null;
  /** The scheduler's last visit that found nothing to do and recorded no run. */
  lastIdleCheckAt: string | null;
  /** Reason code when the stored schedule cannot be evaluated; null when healthy. */
  errorReason: string | null;
};

export type JobDefinition = {
  key: JobKey;
  /** The script id of a user-defined job; null for built-in jobs. */
  customJobId: string | null;
  displayName: string;
  description: string;
  category: JobCategory;
  section: JobSection;
  manualTriggerAllowed: boolean;
  usesLibraryScanProgress: boolean;
  waitReason: JobWaitReason | null;
  schedule: JobScheduleInfo;
};

export type JobRun = {
  id: string;
  jobKey: JobKey;
  /** The script id of a user-defined job; null for built-in jobs. */
  customJobId: string | null;
  displayName: string;
  category: JobCategory;
  section: JobSection;
  status: JobRunStatus;
  triggerSource: JobTriggerSource;
  startedAt: string;
  completedAt: string | null;
  summaryJson: unknown;
  summaryText: string | null;
  errorText: string | null;
  progressJson: unknown;
  libraryScanProgress: LibraryScanProgress | null;
};

/**
 * Identifies one job instance. Built-in jobs are identified by their key alone;
 * every user-defined job shares the CUSTOM_JOB key and is told apart by its id.
 */
export type JobTarget = {
  jobKey: JobKey;
  customJobId: string | null;
};
