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

export type JobScheduleInfo = {
  kind: JobScheduleKind;
  description: string;
  intervalSeconds: number | null;
  initialDelaySeconds: number | null;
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
