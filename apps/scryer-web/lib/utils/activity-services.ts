/** A background loop of the server, as `ServiceKeyValue` names it. */
export type ServiceKey =
  | "WANTED_WALK"
  | "TITLE_HYDRATION"
  | "POSTER_OVERLAYS"
  | "MEDIA_SERVER_PLAYBACK"
  | "DOWNLOAD_QUEUE"
  | "WEAVER_BRIDGE"
  | "JOB_SCHEDULER"
  | "LIBRARY_REFRESH"
  | "ARTWORK_SCHEDULE"
  | "FULL_HASH_BACKFILL"
  | "SUBTITLE_SCHEDULE"
  | "SUBTITLE_OCR_SCHEDULE"
  | "AUTO_BACKUP_SCHEDULE"
  | "CUSTOM_JOB_SCHEDULE"
  | "MANUAL_IMPORTS"
  | "DOWNLOAD_DELETES"
  | "NOTIFICATIONS"
  | "NAVIGATION_BADGES"
  | "STORAGE_CAPACITY"
  | "LIFECYCLE_PLAYBACK_WATCH"
  | "RUNTIME_HEALTH"
  | "IMAGE_CACHE";

/** What a background service is doing, as `ServiceStateValue` names it. */
export type ServiceState = "IDLE" | "WORKING" | "WAITING" | "FAILING";

export type ServiceStatus = {
  key: ServiceKey;
  state: ServiceState;
  lastActivityAt: string | null;
  nextWakeAt: string | null;
  lastError: string | null;
  activeRunId: string | null;
};

/** The services in the order the list shows them. */
export const SERVICE_KEYS: readonly ServiceKey[] = [
  "WANTED_WALK",
  "TITLE_HYDRATION",
  "POSTER_OVERLAYS",
  "MEDIA_SERVER_PLAYBACK",
  "DOWNLOAD_QUEUE",
  "WEAVER_BRIDGE",
  "JOB_SCHEDULER",
  "LIBRARY_REFRESH",
  "ARTWORK_SCHEDULE",
  "FULL_HASH_BACKFILL",
  "SUBTITLE_SCHEDULE",
  "SUBTITLE_OCR_SCHEDULE",
  "AUTO_BACKUP_SCHEDULE",
  "CUSTOM_JOB_SCHEDULE",
  "MANUAL_IMPORTS",
  "DOWNLOAD_DELETES",
  "NOTIFICATIONS",
  "NAVIGATION_BADGES",
  "STORAGE_CAPACITY",
  "LIFECYCLE_PLAYBACK_WATCH",
  "RUNTIME_HEALTH",
  "IMAGE_CACHE",
];

export const SERVICE_NAME_KEYS: Readonly<Record<ServiceKey, string>> = {
  WANTED_WALK: "activity.jobs.services.wantedWalk",
  TITLE_HYDRATION: "activity.jobs.services.titleHydration",
  POSTER_OVERLAYS: "activity.jobs.services.posterOverlays",
  MEDIA_SERVER_PLAYBACK: "activity.jobs.services.mediaServerPlayback",
  DOWNLOAD_QUEUE: "activity.jobs.services.downloadQueue",
  WEAVER_BRIDGE: "activity.jobs.services.weaverBridge",
  JOB_SCHEDULER: "activity.jobs.services.jobScheduler",
  LIBRARY_REFRESH: "activity.jobs.services.libraryRefresh",
  ARTWORK_SCHEDULE: "activity.jobs.services.artworkSchedule",
  FULL_HASH_BACKFILL: "activity.jobs.services.fullHashBackfill",
  SUBTITLE_SCHEDULE: "activity.jobs.services.subtitleSchedule",
  SUBTITLE_OCR_SCHEDULE: "activity.jobs.services.subtitleOcrSchedule",
  AUTO_BACKUP_SCHEDULE: "activity.jobs.services.autoBackupSchedule",
  CUSTOM_JOB_SCHEDULE: "activity.jobs.services.customJobSchedule",
  MANUAL_IMPORTS: "activity.jobs.services.manualImports",
  DOWNLOAD_DELETES: "activity.jobs.services.downloadDeletes",
  NOTIFICATIONS: "activity.jobs.services.notifications",
  NAVIGATION_BADGES: "activity.jobs.services.navigationBadges",
  STORAGE_CAPACITY: "activity.jobs.services.storageCapacity",
  LIFECYCLE_PLAYBACK_WATCH: "activity.jobs.services.lifecyclePlaybackWatch",
  RUNTIME_HEALTH: "activity.jobs.services.runtimeHealth",
  IMAGE_CACHE: "activity.jobs.services.imageCache",
};

export const SERVICE_STATE_KEYS: Readonly<Record<ServiceState, string>> = {
  IDLE: "activity.jobs.services.state.idle",
  WORKING: "activity.jobs.services.state.working",
  WAITING: "activity.jobs.services.state.waiting",
  FAILING: "activity.jobs.services.state.failing",
};

const SERVICE_STATES: readonly ServiceState[] = [
  "IDLE",
  "WORKING",
  "WAITING",
  "FAILING",
];

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function optionalString(value: unknown): string | null {
  return typeof value === "string" && value.length > 0 ? value : null;
}

/** One service status from the server, or null when it is not one this client knows. */
export function normalizeServiceStatus(value: unknown): ServiceStatus | null {
  if (!isRecord(value)) return null;
  const key = SERVICE_KEYS.find((known) => known === value.key);
  const state = SERVICE_STATES.find((known) => known === value.state);
  if (!key || !state) return null;
  return {
    key,
    state,
    lastActivityAt: optionalString(value.lastActivityAt),
    nextWakeAt: optionalString(value.nextWakeAt),
    lastError: optionalString(value.lastError),
    activeRunId: optionalString(value.activeRunId),
  };
}

export function normalizeServiceStatuses(value: unknown): ServiceStatus[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap((item) => normalizeServiceStatus(item) ?? []);
}

/**
 * The list with `status` in place of its service's previous status, in
 * {@link SERVICE_KEYS} order. Returns the same list when nothing changed.
 */
export function applyServiceStatus(
  current: readonly ServiceStatus[],
  status: ServiceStatus,
): readonly ServiceStatus[] {
  const previous = current.find((item) => item.key === status.key);
  if (
    previous &&
    previous.state === status.state &&
    previous.lastActivityAt === status.lastActivityAt &&
    previous.nextWakeAt === status.nextWakeAt &&
    previous.lastError === status.lastError &&
    previous.activeRunId === status.activeRunId
  ) {
    return current;
  }
  const byKey = new Map(current.map((item) => [item.key, item]));
  byKey.set(status.key, status);
  return SERVICE_KEYS.flatMap((key) => byKey.get(key) ?? []);
}
