import type { Translate } from "@/components/root/types";
import type {
  Facet,
  JobKey,
  JobRunStatus,
  JobTriggerSource,
} from "@/lib/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";
import {
  isTerminalJobRunStatus,
  normalizeCustomJobId,
  normalizeJobRunStatus,
  normalizeTriggerSource,
} from "./job-runs.ts";

/** The run controls the section offers. */
export type JobRunControl = "cancel" | "pause" | "resume";

export type JobProgressUnit =
  "ITEMS" | "FILES" | "TITLES" | "BYTES" | "FRAMES" | "SECONDS";

/** One run as the Jobs section of Activity shows it. */
export type JobRunSourceMode = "LINK" | "MAPPED";

export type ActivityJobRun = {
  id: string;
  jobKey: JobKey;
  customJobId: string | null;
  displayName: string;
  status: JobRunStatus;
  triggerSource: JobTriggerSource;
  startedAt: string;
  completedAt: string | null;
  summaryText: string | null;
  errorText: string | null;
  outcomeReason: string | null;
  /** The worker the run executes on; null when it runs in Scryer itself. */
  worker: string | null;
  progress: {
    done: number | null;
    total: number | null;
    unit: JobProgressUnit | null;
    estimatedFinishAt: string | null;
    /** Stable code for the step the run is on. */
    phase: string | null;
  };
  /** Where a waiting or held run stands, or null when it is not waiting. */
  queue: { position: number | null; waitingFor: string } | null;
  /**
   * How a transcode run reads its source, or null when it reads over the
   * link with nothing more to say.
   */
  sourceRead: { mode: JobRunSourceMode; fallback: string | null } | null;
  controls: { cancellable: boolean; pausable: boolean };
  /** A routine pass of a background service, left out of history by default. */
  servicePass: boolean;
  /**
   * The transcode job, for a job no run shows yet: queued or paused before
   * its first start. Its controls are the transcode job's own, and
   * `startedAt` holds when it was queued. Null for a run.
   */
  transcodeJobId: string | null;
  /**
   * The transcode job an active transcode run shows, so the job's waiting
   * row leaves once its run is listed. Null for a waiting row and any other
   * run.
   */
  runOfTranscodeJob: string | null;
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function optionalString(value: unknown): string | null {
  return typeof value === "string" && value !== "" ? value : null;
}

/** A `Long` arrives as a number or, past the safe range, as a string. */
function optionalCount(value: unknown): number | null {
  const count =
    typeof value === "string" && value.trim() !== "" ? Number(value) : value;
  return typeof count === "number" && Number.isFinite(count) ? count : null;
}

/** Media time as a clock reading: `1:02:03`, or `2:03` under an hour. */
export function formatMediaTime(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor((whole % 3600) / 60);
  const rest = String(whole % 60).padStart(2, "0");
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, "0")}:${rest}`
    : `${minutes}:${rest}`;
}

function normalizeUnit(value: unknown): JobProgressUnit | null {
  switch (value) {
    case "ITEMS":
    case "FILES":
    case "TITLES":
    case "BYTES":
    case "FRAMES":
    case "SECONDS":
      return value;
    default:
      return null;
  }
}

export function normalizeActivityJobRun(value: unknown): ActivityJobRun | null {
  if (
    !isRecord(value) ||
    typeof value.id !== "string" ||
    typeof value.jobKey !== "string"
  ) {
    return null;
  }
  const progress = isRecord(value.progress) ? value.progress : {};
  const controls = isRecord(value.controls) ? value.controls : {};
  const runsOn = isRecord(value.runsOn) ? value.runsOn : {};
  const queue = isRecord(value.queue) ? value.queue : null;
  const waitingFor = queue ? optionalString(queue.waitingFor) : null;
  const sourceRead = isRecord(value.sourceRead) ? value.sourceRead : null;
  const sourceMode =
    sourceRead?.mode === "LINK" || sourceRead?.mode === "MAPPED"
      ? sourceRead.mode
      : null;
  return {
    id: value.id,
    jobKey: value.jobKey as JobKey,
    customJobId: normalizeCustomJobId(value.customJobId),
    displayName:
      typeof value.displayName === "string" ? value.displayName : value.jobKey,
    status: normalizeJobRunStatus(value.status),
    triggerSource: normalizeTriggerSource(value.triggerSource),
    startedAt: typeof value.startedAt === "string" ? value.startedAt : "",
    completedAt: optionalString(value.completedAt),
    summaryText: optionalString(value.summaryText),
    errorText: optionalString(value.errorText),
    outcomeReason: optionalString(value.outcomeReason),
    worker: optionalString(runsOn.worker),
    progress: {
      done: optionalCount(progress.done),
      total: optionalCount(progress.total),
      unit: normalizeUnit(progress.unit),
      estimatedFinishAt: optionalString(progress.estimatedFinishAt),
      phase: optionalString(progress.phase),
    },
    queue:
      queue && waitingFor !== null
        ? { position: optionalCount(queue.position), waitingFor }
        : null,
    sourceRead:
      sourceRead && sourceMode !== null
        ? { mode: sourceMode, fallback: optionalString(sourceRead.fallback) }
        : null,
    controls: {
      cancellable: controls.cancellable === true,
      pausable: controls.pausable === true,
    },
    servicePass: value.servicePass === true,
    transcodeJobId: null,
    runOfTranscodeJob: optionalString(value.transcodeJobId),
  };
}

/** The row id of a transcode job no run shows yet, apart from every run id. */
export function waitingTranscodeJobRowId(jobId: string): string {
  return `transcode-job:${jobId}`;
}

/**
 * A transcode job no run shows yet, from `waitingTranscodeJobs`, as a row of
 * the running list: waiting, or held, with what it waits for or why it is
 * held, and the job's own pause, resume and cancel.
 */
export function normalizeWaitingTranscodeJob(
  value: unknown,
): ActivityJobRun | null {
  if (!isRecord(value) || typeof value.id !== "string") return null;
  const status: JobRunStatus = value.state === "PAUSED" ? "PAUSED" : "QUEUED";
  const waitingFor =
    optionalString(value.waitingFor) ?? optionalString(value.reason);
  const queuedAt = typeof value.queuedAt === "string" ? value.queuedAt : "";
  return {
    id: waitingTranscodeJobRowId(value.id),
    jobKey: "TRANSCODE",
    customJobId: null,
    displayName: "TRANSCODE",
    status,
    // A job queued with nothing named started it is the system's, as its
    // run will say.
    triggerSource: normalizeTriggerSource(value.startedBy ?? "SYSTEM_INTERNAL"),
    startedAt: queuedAt,
    completedAt: null,
    summaryText: null,
    errorText: null,
    outcomeReason: null,
    worker: null,
    progress: {
      done: null,
      total: null,
      unit: null,
      estimatedFinishAt: null,
      phase: null,
    },
    queue: waitingFor === null ? null : { position: null, waitingFor },
    sourceRead: null,
    controls: { cancellable: true, pausable: true },
    servicePass: false,
    transcodeJobId: value.id,
    runOfTranscodeJob: null,
  };
}

export function normalizeWaitingTranscodeJobs(
  value: unknown,
): ActivityJobRun[] {
  return (Array.isArray(value) ? (value as unknown[]) : [])
    .map(normalizeWaitingTranscodeJob)
    .filter((run): run is ActivityJobRun => run !== null);
}

/**
 * The running list: the active runs, oldest first, then the transcode jobs no
 * run shows yet in queue order. A row id shows once, the run's first, and a
 * waiting job whose run is listed shows only as that run.
 */
export function mergeActivityJobRuns(
  runs: readonly ActivityJobRun[],
  waiting: readonly ActivityJobRun[],
): ActivityJobRun[] {
  const seen = new Set(runs.map((run) => run.id));
  const shownJobs = new Set(
    runs.flatMap((run) =>
      run.runOfTranscodeJob === null ? [] : [run.runOfTranscodeJob],
    ),
  );
  return [
    ...runs,
    ...waiting.filter(
      (job) =>
        !seen.has(job.id) &&
        (job.transcodeJobId === null || !shownJobs.has(job.transcodeJobId)),
    ),
  ];
}

/**
 * Run one read, then, if a refresh was asked for while it was in flight,
 * the refresh: a change seen during a read is never lost.
 */
export async function readThenCatchUp(
  read: () => Promise<void>,
  refreshPending: () => boolean,
  refresh: () => Promise<void>,
): Promise<void> {
  await read();
  if (refreshPending()) await refresh();
}

/**
 * Fold a page of waiting transcode jobs into what is shown. The first page
 * replaces the list; a later page is appended, without a job the list
 * already holds.
 */
export function applyWaitingTranscodePage(
  current: readonly ActivityJobRun[],
  page: readonly ActivityJobRun[],
  offset: number,
): ActivityJobRun[] {
  if (offset === 0) return [...page];
  const kept = current.slice(0, offset);
  const seen = new Set(kept.map((job) => job.id));
  return [...kept, ...page.filter((job) => !seen.has(job.id))];
}

export function normalizeActivityJobRuns(value: unknown): ActivityJobRun[] {
  return (Array.isArray(value) ? (value as unknown[]) : [])
    .map(normalizeActivityJobRun)
    .filter((run): run is ActivityJobRun => run !== null);
}

/** Whether a run has ended; an ended run leaves the running list for history. */
export function activityJobRunEnded(
  run: Pick<ActivityJobRun, "status" | "completedAt">,
): boolean {
  return isTerminalJobRunStatus(run.status) || run.completedAt !== null;
}

export const JOB_RUN_STATUS_KEYS: Readonly<Record<JobRunStatus, string>> = {
  QUEUED: "jobs.status.queued",
  DISCOVERING: "jobs.status.discovering",
  RUNNING: "jobs.status.running",
  COMPLETED: "jobs.status.completed",
  WARNING: "jobs.status.warning",
  FAILED: "jobs.status.failed",
  PAUSED: "jobs.status.paused",
  CANCELLING: "jobs.status.cancelling",
  CANCELLED: "jobs.status.cancelled",
};

export const JOB_TRIGGER_SOURCE_KEYS: Readonly<
  Record<JobTriggerSource, string>
> = {
  MANUAL: "jobs.triggerSource.manual",
  SCHEDULED_STARTUP: "jobs.triggerSource.scheduledStartup",
  SCHEDULED_INTERVAL: "jobs.triggerSource.scheduledInterval",
  SCHEDULED_DAILY: "jobs.triggerSource.scheduledDaily",
  SYSTEM_INTERNAL: "jobs.triggerSource.systemInternal",
  RULE: "jobs.triggerSource.rule",
  QUALITY_PROFILE: "jobs.triggerSource.qualityProfile",
};

/** Who or what started a run, as the starter filter groups it. */
export type JobStarter =
  "USER" | "SCHEDULE" | "RULE" | "QUALITY_PROFILE" | "SYSTEM";

export const JOB_STARTERS: readonly JobStarter[] = [
  "USER",
  "SCHEDULE",
  "RULE",
  "QUALITY_PROFILE",
  "SYSTEM",
];

const STARTER_SOURCES: Readonly<
  Record<JobStarter, readonly JobTriggerSource[]>
> = {
  USER: ["MANUAL"],
  SCHEDULE: ["SCHEDULED_STARTUP", "SCHEDULED_INTERVAL", "SCHEDULED_DAILY"],
  RULE: ["RULE"],
  QUALITY_PROFILE: ["QUALITY_PROFILE"],
  SYSTEM: ["SYSTEM_INTERNAL"],
};

export const JOB_STARTER_KEYS: Readonly<Record<JobStarter, string>> = {
  USER: "activity.jobs.starter.user",
  SCHEDULE: "activity.jobs.starter.schedule",
  RULE: "jobs.triggerSource.rule",
  QUALITY_PROFILE: "jobs.triggerSource.qualityProfile",
  SYSTEM: "activity.jobs.starter.system",
};

/** A state the state filter offers; running covers every not-yet-ended step. */
export type JobStateFilter =
  | "RUNNING"
  | "PAUSED"
  | "CANCELLING"
  | "COMPLETED"
  | "WARNING"
  | "FAILED"
  | "CANCELLED";

export const JOB_STATE_FILTERS: readonly JobStateFilter[] = [
  "RUNNING",
  "PAUSED",
  "CANCELLING",
  "COMPLETED",
  "WARNING",
  "FAILED",
  "CANCELLED",
];

const STATE_STATUSES: Readonly<
  Record<JobStateFilter, readonly JobRunStatus[]>
> = {
  RUNNING: ["QUEUED", "DISCOVERING", "RUNNING"],
  PAUSED: ["PAUSED"],
  CANCELLING: ["CANCELLING"],
  COMPLETED: ["COMPLETED"],
  WARNING: ["WARNING"],
  FAILED: ["FAILED"],
  CANCELLED: ["CANCELLED"],
};

export const JOB_STATE_FILTER_KEYS: Readonly<Record<JobStateFilter, string>> = {
  RUNNING: "jobs.status.running",
  PAUSED: "jobs.status.paused",
  CANCELLING: "jobs.status.cancelling",
  COMPLETED: "jobs.status.completed",
  WARNING: "jobs.status.warning",
  FAILED: "jobs.status.failed",
  CANCELLED: "jobs.status.cancelled",
};

const ENDED_STATUSES: readonly JobRunStatus[] = [
  "COMPLETED",
  "WARNING",
  "FAILED",
  "CANCELLED",
];

/**
 * The job kinds the kind filter offers, in the order shown. This is data the
 * server filters on, not a display of facets: facet-specific kinds are passed
 * through `useFacets().filter` with {@link jobKindFacet} before they are shown.
 */
export const JOB_KIND_OPTIONS: readonly JobKey[] = [
  "LIBRARY_SCAN_MOVIES",
  "LIBRARY_SCAN_SERIES",
  "LIBRARY_SCAN_ANIME",
  "BACKGROUND_LIBRARY_REFRESH_MOVIES",
  "BACKGROUND_LIBRARY_REFRESH_SERIES",
  "BACKGROUND_LIBRARY_REFRESH_ANIME",
  "RSS_SYNC",
  "WANTED_WALK",
  "ACQUISITION_SEARCH",
  "INTERACTIVE_RELEASE_SEARCH",
  "RELEASE_GRAB",
  "DOWNLOAD_IMPORT",
  "MANUAL_IMPORT",
  "PENDING_RELEASE_PROCESSING",
  "SUBTITLE_SEARCH",
  "TITLE_RENAME",
  "LOCATION_OPERATION",
  "TRANSCODE",
  "MEDIA_FILE_RESCORE",
  "MEDIA_FILE_DELETION",
  "TITLE_DELETION",
  "LIBRARY_DELETION",
  "RECYCLE_BIN_RESTORE",
  "RECYCLE_BIN_PURGE",
  "LIFECYCLE_RULE_EVALUATION",
  "LIST_SYNC",
  "DISCOVERY_SYNC",
  "MEDIA_SERVER_SIGNAL_SYNC",
  "MEDIA_SERVER_PLAYBACK_RECONCILE",
  "PROWLARR_SYNC",
  "SOURCE_IMPORT",
  "EXTERNAL_IMPORT_WARMUP",
  "EXTERNAL_RULE_IMPORT",
  "FULL_HASH_BACKFILL",
  "TITLE_HYDRATION",
  "TITLE_IMAGE_CACHE_REFRESH",
  "ARTWORK_ENCODING",
  "POSTER_OVERLAY_RECONCILE",
  "STAGED_NZB_PRUNE",
  "PLUGIN_REGISTRY_REFRESH",
  "HOUSEKEEPING",
  "HEALTH_CHECKS",
  "AUTO_BACKUP",
  "BACKUP_RESTORE",
  "APPLICATION_UPGRADE",
  "CUSTOM_JOB",
];

/** The facet a job kind works on, or null for kinds that span every facet. */
export function jobKindFacet(jobKey: JobKey): Facet | null {
  switch (jobKey) {
    case "LIBRARY_SCAN_MOVIES":
    case "BACKGROUND_LIBRARY_REFRESH_MOVIES":
      return "MOVIE";
    case "LIBRARY_SCAN_SERIES":
    case "BACKGROUND_LIBRARY_REFRESH_SERIES":
      return "SERIES";
    case "LIBRARY_SCAN_ANIME":
    case "BACKGROUND_LIBRARY_REFRESH_ANIME":
      return "ANIME";
    default:
      return null;
  }
}

export type ActivityJobFilters = {
  kind: JobKey | null;
  states: readonly JobStateFilter[];
  starters: readonly JobStarter[];
  /** Whether history shows routine passes of background services. */
  servicePasses: boolean;
};

export const EMPTY_ACTIVITY_JOB_FILTERS: ActivityJobFilters = {
  kind: null,
  states: [],
  starters: [],
  servicePasses: false,
};

/**
 * Whether history leaves service passes out: when they are not asked for and
 * no kind is chosen, since choosing a service pass's kind asks for its runs.
 */
function hidesServicePasses(filters: ActivityJobFilters): boolean {
  return !filters.servicePasses && filters.kind === null;
}

function selectedStatuses(states: readonly JobStateFilter[]): JobRunStatus[] {
  return states.flatMap((state) => STATE_STATUSES[state]);
}

function selectedSources(starters: readonly JobStarter[]): JobTriggerSource[] {
  return starters.flatMap((starter) => STARTER_SOURCES[starter]);
}

/** Whether a run passes the filters; an empty filter keeps every value. */
export function matchesActivityJobFilters(
  run: Pick<ActivityJobRun, "jobKey" | "status" | "triggerSource">,
  filters: ActivityJobFilters,
): boolean {
  if (filters.kind !== null && run.jobKey !== filters.kind) return false;
  if (
    filters.states.length > 0 &&
    !selectedStatuses(filters.states).includes(run.status)
  ) {
    return false;
  }
  return (
    filters.starters.length === 0 ||
    selectedSources(filters.starters).includes(run.triggerSource)
  );
}

export type JobRunHistoryFilterVariables = {
  jobKey?: JobKey;
  statuses: JobRunStatus[];
  triggerSources?: JobTriggerSource[];
  excludeServicePasses?: boolean;
};

/**
 * The server filter for the history list, which holds ended runs only. Null
 * when the chosen states are all ones a run is in before it ends, so there is
 * no history to ask for.
 */
export function activityJobHistoryFilter(
  filters: ActivityJobFilters,
): JobRunHistoryFilterVariables | null {
  const statuses =
    filters.states.length === 0
      ? [...ENDED_STATUSES]
      : selectedStatuses(filters.states).filter((status) =>
          ENDED_STATUSES.includes(status),
        );
  if (statuses.length === 0) return null;
  return {
    ...(filters.kind !== null ? { jobKey: filters.kind } : {}),
    statuses,
    ...(filters.starters.length > 0
      ? { triggerSources: selectedSources(filters.starters) }
      : {}),
    ...(hidesServicePasses(filters) ? { excludeServicePasses: true } : {}),
  };
}

/** The `before` cursor that asks for the page after `history`. */
export function activityJobHistoryCursor(
  history: readonly Pick<ActivityJobRun, "id" | "startedAt">[],
): { startedAt: string; id: string } | null {
  const last = history.at(-1);
  return last ? { startedAt: last.startedAt, id: last.id } : null;
}

export type ActivityJobsState = {
  active: ActivityJobRun[];
  history: ActivityJobRun[];
};

function byStartedAt(left: ActivityJobRun, right: ActivityJobRun): number {
  return left.startedAt.localeCompare(right.startedAt);
}

/**
 * Fold one run from the event stream into the section. The running list keeps
 * every active run and is filtered when shown, since the server lists them
 * all at once. A run that ended leaves it and, when it passes the filters and
 * history is shown, goes to the top of history. An event for a run history
 * already holds as ended is older than what is shown, so it changes nothing.
 */
export function applyActivityJobEvent(
  state: ActivityJobsState,
  run: ActivityJobRun,
  filters: ActivityJobFilters,
  historyShown: boolean,
): ActivityJobsState {
  const active = state.active.filter((candidate) => candidate.id !== run.id);
  if (activityJobRunEnded(run)) {
    const keep =
      historyShown &&
      ENDED_STATUSES.includes(run.status) &&
      matchesActivityJobFilters(run, filters) &&
      !(run.servicePass && hidesServicePasses(filters));
    const history = state.history.filter(
      (candidate) => candidate.id !== run.id,
    );
    return {
      active,
      history: keep ? [run, ...history] : state.history,
    };
  }
  if (state.history.some((candidate) => candidate.id === run.id)) {
    return state;
  }
  return {
    active: [...active, run].sort(byStartedAt),
    history: state.history,
  };
}

/**
 * The server names why it refused to cancel, pause or resume a run as
 * `extensions.reason`, beside the English sentence. Each reason listed here is
 * said in the viewer's language; any other failure shows the server's
 * sentence.
 */
export const JOB_RUN_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  JOB_RUN_NOT_ACTIVE: "activity.jobs.refusal.notActive",
  JOB_RUN_NOT_CANCELLABLE: "activity.jobs.refusal.notCancellable",
  JOB_RUN_NOT_PAUSABLE: "activity.jobs.refusal.notPausable",
  JOB_RUN_NOT_PAUSED: "activity.jobs.refusal.notPaused",
  JOB_RUN_CANCEL_REQUESTED: "activity.jobs.refusal.cancelRequested",
  JOB_RUN_CONTROL_DENIED: "activity.jobs.refusal.controlDenied",
  JOB_RUN_SHARED_CANCEL_DENIED: "activity.jobs.refusal.sharedCancelDenied",
  TRANSCODE_DISABLED_BY_ENVIRONMENT:
    "transcoding.refusal.disabledByEnvironment",
};

/**
 * Runs whose work serves every user. Only a system-settings manager may
 * cancel one, the user who started it included; the server refuses anyone
 * else with `JOB_RUN_SHARED_CANCEL_DENIED`.
 */
const SHARED_CANCEL_JOB_KEYS: ReadonlySet<string> = new Set([
  "LIST_SYNC",
  "TRANSCODE",
]);

/** Whether the viewer is offered cancel for a run that declares it. */
export function jobRunCancelOffered(
  run: Pick<ActivityJobRun, "jobKey" | "controls">,
  canManageSystemSettings: boolean,
): boolean {
  if (!run.controls.cancellable) return false;
  return canManageSystemSettings || !SHARED_CANCEL_JOB_KEYS.has(run.jobKey);
}

/**
 * Whether the viewer is offered resume for a paused run. A transcode run
 * resumes only while transcoding is offered; it can still be cancelled.
 */
export function jobRunResumeOffered(
  run: Pick<ActivityJobRun, "jobKey" | "controls">,
  transcodingAvailable: boolean,
): boolean {
  if (!run.controls.pausable) return false;
  return transcodingAvailable || run.jobKey !== "TRANSCODE";
}

/** The translation key for the reason a run control was refused, if known. */
export function jobRunRefusalKey(error: unknown): string | null {
  const reason =
    graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") ??
    graphQlErrorExtension(error, "NOT_FOUND", "reason") ??
    graphQlErrorExtension(error, "UNAUTHORIZED", "reason");
  return reason !== null && Object.hasOwn(JOB_RUN_REFUSAL_KEYS, reason)
    ? JOB_RUN_REFUSAL_KEYS[reason]
    : null;
}

/**
 * What to show for a refused run control: the translated reason when the
 * server named one this client knows, otherwise the server's own sentence,
 * and `fallback` when the failure carries no usable sentence.
 */
export function jobRunErrorMessage(
  error: unknown,
  t: Translate,
  fallback: string,
): string {
  const key = jobRunRefusalKey(error);
  return key ? t(key) : userFacingGraphQlErrorMessage(error, fallback, t);
}

/** How a run ended, by the reason code it recorded. */
export const JOB_RUN_OUTCOME_KEYS: Readonly<Record<string, string>> = {
  JOB_RUN_CANCELLED: "activity.jobs.outcome.cancelled",
  JOB_RUN_ABANDONED: "activity.jobs.outcome.abandoned",
};

/**
 * Why an image processing run (artwork encoding, the title image cache
 * refresh, the poster overlay pass) fell short, by the reason code it
 * recorded (`crates/scryer-application/src/error_reasons.rs`, `image_jobs`).
 */
export const IMAGE_JOB_REASON_KEYS: Readonly<Record<string, string>> = {
  IMAGE_JOB_OUTSIDE_WINDOW: "activity.jobs.imageOutcome.outsideWindow",
  IMAGE_JOB_IMAGES_FAILED: "activity.jobs.imageOutcome.imagesFailed",
  IMAGE_JOB_COLLECTION_SYNC_FAILED:
    "activity.jobs.imageOutcome.collectionSyncFailed",
};

/**
 * What a transcode job waits for, why it is held, or why it ended, by the
 * reason code the server records
 * (`crates/scryer-application/src/transcoding/jobs/refusal.rs`).
 */
export const TRANSCODE_JOB_REASON_KEYS: Readonly<Record<string, string>> = {
  TRANSCODE_JOB_PASS_FAILED: "transcoding.job.reason.passFailed",
  // How the last pass of a job that kept failing ended, as its run shows.
  PASS_FFMPEG_FAILED: "transcoding.job.reason.passEnd.ffmpegFailed",
  PASS_STALLED: "transcoding.job.reason.passEnd.stalled",
  PASS_UPLOAD_FAILED: "transcoding.job.reason.passEnd.uploadFailed",
  PASS_WORKER_ERROR: "transcoding.job.reason.passEnd.workerError",
  PASS_SOURCE_FAILED: "transcoding.job.reason.passEnd.sourceFailed",
  PASS_SCRATCH_LOW: "transcoding.job.reason.passEnd.scratchLow",
  PASS_WORKER_PANICKED: "transcoding.job.reason.passEnd.workerPanicked",
  TRANSCODE_SSH_HOST_RUN_STALLED:
    "transcoding.job.reason.passEnd.sshRunStalled",
  TRANSCODE_SSH_HOST_RUN_SCRATCH_FULL:
    "transcoding.job.reason.passEnd.sshRunScratchFull",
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
  TRANSCODE_JOB_SCRATCH_UNAVAILABLE:
    "transcoding.job.reason.scratchUnavailable",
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
  TRANSCODE_JOB_NOT_WORTH_ENCODING: "transcoding.job.reason.notWorthEncoding",
  TRANSCODE_JOB_OUTPUT_REJECTED: "transcoding.job.reason.outputRejected",
  TRANSCODE_JOB_PLACEMENT_FAILED: "transcoding.job.reason.placementFailed",
  TRANSCODE_JOB_DESTINATION_TAKEN: "transcoding.job.reason.destinationTaken",
  TRANSCODE_JOB_ORIGINAL_NOT_CHOSEN: "transcoding.job.reason.originalNotChosen",
  TRANSCODE_JOB_EPISODE_UNLINKED: "transcoding.job.reason.episodeUnlinked",
  TRANSCODE_JOB_DIED_WITH_SCRYER: "transcoding.job.reason.diedWithScryer",
  TRANSCODE_JOB_RUN_PANICKED: "transcoding.job.reason.runPanicked",
  TRANSCODE_JOB_FFMPEG_CRASHED: "transcoding.job.reason.ffmpegCrashed",
  TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED:
    "transcoding.job.reason.discSeamCheckFailed",
  TRANSCODE_JOB_DISC_TRACK_MISMATCH: "transcoding.job.reason.discTrackMismatch",
  TRANSCODE_JOB_DISC_SOURCE_CHANGED: "transcoding.job.reason.discSourceChanged",
  TRANSCODE_JOB_DISC_APPEND_FAILED: "transcoding.job.reason.discAppendFailed",
  TRANSCODE_JOB_DISC_DOLBY_VISION_NOT_CARRIED:
    "transcoding.job.reason.discDolbyVisionNotCarried",
  TRANSCODE_JOB_DOLBY_VISION_SOURCE_UNSUPPORTED:
    "transcoding.job.reason.dolbyVisionSourceUnsupported",
  TRANSCODE_JOB_DOLBY_VISION_SETTING_UNSUPPORTED:
    "transcoding.job.reason.dolbyVisionSettingUnsupported",
  TRANSCODE_JOB_DOLBY_VISION_LOST: "transcoding.job.reason.dolbyVisionLost",
  // A queued job whose facet was turned off for the instance.
  SETTINGS_FACET_DISABLED: "error.reason.SETTINGS_FACET_DISABLED",
};

/** Why a transcode run reads its source over the link, by its code. */
export const JOB_RUN_SOURCE_FALLBACK_KEYS: Readonly<Record<string, string>> = {
  MAPPED_INVALID: "transcoding.job.sourceFallback.invalid",
  MAPPED_IN_SCRATCH: "transcoding.job.sourceFallback.inScratch",
  MAPPED_NOT_FOUND: "transcoding.job.sourceFallback.notFound",
  MAPPED_NOT_A_FILE: "transcoding.job.sourceFallback.notAFile",
  MAPPED_PERMISSION_DENIED: "transcoding.job.sourceFallback.permissionDenied",
  MAPPED_SIZE_DIFFERS: "transcoding.job.sourceFallback.sizeDiffers",
  MAPPED_SAMPLE_DIFFERS: "transcoding.job.sourceFallback.sampleDiffers",
  MAPPED_IO_ERROR: "transcoding.job.sourceFallback.ioError",
  MAPPED_TIMED_OUT: "transcoding.job.sourceFallback.timedOut",
  MAPPED_READ_FAILED: "transcoding.job.sourceFallback.readFailed",
  MAPPED_FAILED_EARLIER: "transcoding.job.sourceFallback.failedEarlier",
  TRANSCODE_MAPPED_SOURCE_SOURCE_UNREADABLE:
    "transcoding.job.sourceFallback.sourceUnreadable",
  TRANSCODE_MAPPED_SOURCE_PROOF_MALFORMED:
    "transcoding.job.sourceFallback.proofMalformed",
};

/** The step a run is on, by the phase code it reports. */
export const JOB_RUN_PHASE_KEYS: Readonly<Record<string, string>> = {
  TRANSCODE_ENCODING: "transcoding.job.phase.encoding",
  TRANSCODE_APPENDING: "transcoding.job.phase.appending",
  TRANSCODE_ASSEMBLING: "transcoding.job.phase.assembling",
  TRANSCODE_PLACING: "transcoding.job.phase.placing",
  IMAGE_JOB_WAITING_FOR_SCANS: "activity.jobs.imagePhase.waitingForScans",
  IMAGE_JOB_ENCODING: "activity.jobs.imagePhase.encoding",
  IMAGE_JOB_REFRESHING_URLS: "activity.jobs.imagePhase.refreshingUrls",
  IMAGE_JOB_CLEARING_CACHE: "activity.jobs.imagePhase.clearingCache",
  IMAGE_JOB_RENDERING: "activity.jobs.imagePhase.rendering",
};

function keyFor(
  table: Readonly<Record<string, string>>,
  code: string | null,
): string | null {
  return code !== null && Object.hasOwn(table, code) ? table[code] : null;
}

/** The translation key for a run's outcome reason, or null when unknown. */
export function jobRunOutcomeKey(reason: string | null): string | null {
  return (
    keyFor(JOB_RUN_OUTCOME_KEYS, reason) ??
    keyFor(IMAGE_JOB_REASON_KEYS, reason) ??
    keyFor(TRANSCODE_JOB_REASON_KEYS, reason)
  );
}

/** The translation key for the step a run is on, or null when unknown. */
export function jobRunPhaseKey(phase: string | null): string | null {
  return keyFor(JOB_RUN_PHASE_KEYS, phase);
}

/**
 * Why a queued transcode job's last run on an SSH host did not hold, by the
 * SSH host code the job carries until its next run starts
 * (`crates/scryer-application/src/transcoding/ssh_hosts/refusal.rs`). Each
 * sentence takes no values: the queue slot carries the code alone.
 */
export const SSH_HOST_RUN_WAIT_KEYS: Readonly<Record<string, string>> = {
  TRANSCODE_SSH_HOST_NOT_FOUND: "transcoding.refusal.sshHostNotFound",
  TRANSCODE_SSH_HOST_PROXY_UNUSABLE: "transcoding.refusal.sshHostProxyUnusable",
  TRANSCODE_SSH_HOST_HOST_KEY_MISMATCH:
    "transcoding.refusal.sshHostKeyMismatch",
  TRANSCODE_SSH_HOST_CONNECT_FAILED: "transcoding.refusal.sshHostConnectFailed",
  TRANSCODE_SSH_HOST_AUTH_FAILED: "transcoding.refusal.sshHostAuthFailed",
  TRANSCODE_SSH_HOST_EXEC_REFUSED: "transcoding.refusal.sshHostExecRefused",
  TRANSCODE_SSH_HOST_FORWARD_REFUSED:
    "transcoding.refusal.sshHostForwardRefused",
  TRANSCODE_SSH_HOST_CHANNEL_CLOSED: "transcoding.refusal.sshHostChannelClosed",
  TRANSCODE_SSH_HOST_CONNECTION_LOST:
    "transcoding.refusal.sshHostConnectionLost",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_UNSAFE:
    "transcoding.refusal.sshHostScratchDirUnsafe",
  TRANSCODE_SSH_HOST_OS_UNSUPPORTED: "transcoding.refusal.sshHostOsUnsupported",
  TRANSCODE_SSH_HOST_RUN_DIR_UNUSABLE:
    "transcoding.refusal.sshHostRunDirUnusable",
  TRANSCODE_SSH_HOST_RUN_TIMED_OUT: "transcoding.refusal.sshHostRunTimedOut",
  TRANSCODE_SSH_HOST_HOST_ANSWER_UNREADABLE:
    "transcoding.refusal.sshHostAnswerUnreadable",
  TRANSCODE_SSH_HOST_PRIOR_RUN_UNVERIFIED:
    "transcoding.refusal.sshHostPriorRunUnverified",
  TRANSCODE_SSH_HOST_PRIOR_RUN_STUCK:
    "transcoding.refusal.sshHostPriorRunStuck",
  TRANSCODE_SSH_HOST_SCRATCH_LOW: "transcoding.refusal.sshHostScratchLow",
};

/** SSH host codes whose sentence needs values the queue slot lacks. */
const SSH_HOST_RUN_WAIT_GENERIC = new Set([
  "TRANSCODE_SSH_HOST_FFMPEG_EXITED_NON_ZERO",
  "TRANSCODE_SSH_HOST_FFMPEG_SIGNALLED",
  "TRANSCODE_SSH_HOST_PROBE_OUTPUT_TOO_LARGE",
  "TRANSCODE_SSH_HOST_PROBE_TIMED_OUT",
]);

function sshHostRunWaitText(code: string, t: Translate): string | null {
  if (code === "TRANSCODE_SSH_HOST_FORWARD_UNAVAILABLE") {
    // Said the same whether a run found it or the queue kept the job off a
    // host that cannot open one.
    return t("transcoding.job.reason.waitingForSourceForward");
  }
  const key = keyFor(SSH_HOST_RUN_WAIT_KEYS, code);
  if (key !== null) {
    return t("transcoding.job.reason.waitingAfterSshHostRun", {
      reason: t(key),
    });
  }
  return SSH_HOST_RUN_WAIT_GENERIC.has(code)
    ? t("transcoding.job.reason.sshHostRunNotHeld")
    : null;
}

/**
 * What a waiting or held run waits for, in the viewer's language, with its
 * place in line when it has one. A code this client does not know shows the
 * run's own summary sentence, and nothing when it has none.
 */
export function jobRunWaitingText(
  run: Pick<ActivityJobRun, "queue" | "summaryText">,
  t: Translate,
): string | null {
  if (run.queue === null) return null;
  const key = keyFor(TRANSCODE_JOB_REASON_KEYS, run.queue.waitingFor);
  const reason = key
    ? t(key)
    : (sshHostRunWaitText(run.queue.waitingFor, t) ?? run.summaryText);
  if (reason === null) return null;
  return run.queue.position === null
    ? reason
    : t("activity.jobs.queuePosition", {
        position: run.queue.position,
        reason,
      });
}

/**
 * How a transcode run reads its source, in the viewer's language. A run
 * whose mapped source was not used, or stopped being used, reads over the
 * link and says why; a code this client does not know says only that.
 */
export function jobRunSourceText(
  run: Pick<ActivityJobRun, "sourceRead">,
  t: Translate,
): string | null {
  const read = run.sourceRead;
  if (read === null) return null;
  if (read.fallback === null) {
    return read.mode === "MAPPED"
      ? t("transcoding.job.source.mapped")
      : t("transcoding.job.source.link");
  }
  const key = keyFor(JOB_RUN_SOURCE_FALLBACK_KEYS, read.fallback);
  return key
    ? t("transcoding.job.source.linkFallback", { reason: t(key) })
    : t("transcoding.job.source.link");
}
