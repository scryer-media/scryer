import type { Translate } from "@/components/root/types";
import type { JobKey, JobRunStatus, JobTriggerSource } from "@/lib/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";
import { OPTICAL_REFUSAL_KEYS } from "./optical-error-message.ts";
import {
  transcodeErrorMessage,
  transcodeJobReasonMessage,
  type TranscodeJobReasonFact,
} from "./transcode-error-message.ts";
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

export type JobRunSourceMode = "LINK" | "MAPPED";

/** The title a run works on, and the episode when it works on one. */
export type JobSubject = {
  titleName: string;
  seasonNumber: string | null;
  episodeNumber: string | null;
};

/** One run as Activity shows it. */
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
  /** The facts behind `outcomeReason`; empty when it has none. */
  outcomeFacts: TranscodeJobReasonFact[];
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
  /**
   * Where a waiting or held run stands, or null when it is not waiting,
   * with the facts behind what it waits for.
   */
  queue: {
    position: number | null;
    waitingFor: string;
    reasonFacts: TranscodeJobReasonFact[];
  } | null;
  /**
   * How a transcode run reads its source, or null when it reads over the
   * link with nothing more to say.
   */
  sourceRead: { mode: JobRunSourceMode; fallback: string | null } | null;
  controls: { cancellable: boolean; pausable: boolean };
  /** Work people wait for, which Activity shows. */
  longRunning: boolean;
  /** What the run works on, or null when it names no title. */
  subject: JobSubject | null;
  /**
   * The transcode job, for a job no run shows yet: queued or paused before
   * its first start. Its controls are the transcode job's own, and
   * `startedAt` holds when it was queued. Null for a run.
   */
  transcodeJobId: string | null;
  /**
   * The transcode job a transcode run shows, kept once the run has ended so
   * the job can be retried from it, and so the job's waiting row leaves once
   * its run is listed. Null for a waiting row, any other run, and a job that
   * is gone.
   */
  runOfTranscodeJob: string | null;
};

/** Facts as `TranscodeJobFact` carries them; malformed entries are dropped. */
function normalizeFacts(value: unknown): TranscodeJobReasonFact[] {
  if (!Array.isArray(value)) return [];
  return value.flatMap((entry: unknown) => {
    if (!isRecord(entry) || typeof entry.key !== "string") return [];
    const values = Array.isArray(entry.values)
      ? entry.values.filter((item): item is string => typeof item === "string")
      : undefined;
    return [
      {
        key: entry.key,
        value: typeof entry.value === "string" ? entry.value : null,
        ...(values && values.length > 0 ? { values } : {}),
      },
    ];
  });
}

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

function normalizeSubject(value: unknown): JobSubject | null {
  if (!isRecord(value) || typeof value.titleName !== "string") return null;
  return {
    titleName: value.titleName,
    seasonNumber: optionalString(value.seasonNumber),
    episodeNumber: optionalString(value.episodeNumber),
  };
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
    outcomeFacts: normalizeFacts(value.outcomeFacts),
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
        ? {
            position: optionalCount(queue.position),
            waitingFor,
            reasonFacts: normalizeFacts(queue.reasonFacts),
          }
        : null,
    sourceRead:
      sourceRead && sourceMode !== null
        ? { mode: sourceMode, fallback: optionalString(sourceRead.fallback) }
        : null,
    controls: {
      cancellable: controls.cancellable === true,
      pausable: controls.pausable === true,
    },
    longRunning: value.longRunning === true,
    subject: normalizeSubject(value.subject),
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
  const reason = optionalString(value.reason);
  const waitingFor = optionalString(value.waitingFor) ?? reason;
  // The facts are the reason's, so they go with it only when it is shown.
  const reasonFacts =
    waitingFor !== null && waitingFor === reason
      ? normalizeFacts(value.reasonFacts)
      : [];
  const queuedAt = typeof value.queuedAt === "string" ? value.queuedAt : "";
  return {
    id: waitingTranscodeJobRowId(value.id),
    jobKey: "TRANSCODE",
    customJobId: null,
    displayName: "TRANSCODE",
    status,
    triggerSource: normalizeTriggerSource(value.startedBy),
    startedAt: queuedAt,
    completedAt: null,
    summaryText: null,
    errorText: null,
    outcomeReason: null,
    outcomeFacts: [],
    worker: null,
    progress: {
      done: null,
      total: null,
      unit: null,
      estimatedFinishAt: null,
      phase: null,
    },
    queue:
      waitingFor === null ? null : { position: null, waitingFor, reasonFacts },
    sourceRead: null,
    controls: { cancellable: true, pausable: true },
    longRunning: true,
    subject: normalizeSubject(value.subject),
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

export function normalizeActivityJobRuns(value: unknown): ActivityJobRun[] {
  return (Array.isArray(value) ? (value as unknown[]) : [])
    .map(normalizeActivityJobRun)
    .filter((run): run is ActivityJobRun => run !== null);
}

/** Whether a run has ended; an ended run leaves the running list. */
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

/** What the block shows of the runs: the active ones and undismissed failures. */
export type RunningJobsState = {
  /** Active long-running runs, oldest first. */
  active: readonly ActivityJobRun[];
  /** Failed long-running runs nobody dismissed, newest first. */
  failed: readonly ActivityJobRun[];
  /** Runs seen to end, so a late progress event does not bring one back. */
  ended: ReadonlySet<string>;
};

export const EMPTY_RUNNING_JOBS: RunningJobsState = {
  active: [],
  failed: [],
  ended: new Set(),
};

/**
 * Fold one run from the event stream into the block. A run that ends leaves
 * the active ones, and one that failed joins the failures. Events do not name
 * the title a run works on, so a run keeps the name it was loaded with.
 */
export function applyRunningJobEvent(
  state: RunningJobsState,
  run: ActivityJobRun,
): RunningJobsState {
  if (!run.longRunning) return state;
  const known =
    state.active.find((candidate) => candidate.id === run.id) ??
    state.failed.find((candidate) => candidate.id === run.id);
  const named = {
    ...run,
    subject: run.subject ?? known?.subject ?? null,
  };
  const others = state.active.filter((candidate) => candidate.id !== run.id);
  if (!activityJobRunEnded(run)) {
    if (state.ended.has(run.id)) return state;
    return {
      ...state,
      active: [...others, named].sort((left, right) =>
        left.startedAt.localeCompare(right.startedAt),
      ),
    };
  }
  // A library scan reports its failure from its progress first and again, with
  // the reason, once the run is closed. The later report updates a failure that
  // is still listed, and leaves out one dismissed in between.
  const listed = state.failed.some((candidate) => candidate.id === run.id);
  let failed = state.failed;
  if (run.status === "FAILED" && listed) {
    failed = state.failed.map((candidate) =>
      candidate.id === run.id
        ? {
            ...named,
            errorText: named.errorText ?? candidate.errorText,
            summaryText: named.summaryText ?? candidate.summaryText,
            outcomeReason: named.outcomeReason ?? candidate.outcomeReason,
          }
        : candidate,
    );
  } else if (run.status === "FAILED" && !state.ended.has(run.id)) {
    failed = [named, ...state.failed];
  }
  return {
    active: others,
    failed,
    ended: new Set(state.ended).add(run.id),
  };
}

/**
 * The block after a load. `events` are the runs the event stream sent while
 * it was read; they are newer than it.
 */
export function loadedRunningJobs(
  current: RunningJobsState,
  active: readonly ActivityJobRun[],
  failed: readonly ActivityJobRun[],
  events: readonly ActivityJobRun[],
): RunningJobsState {
  // A run the events are about is decided by them, not by what was known.
  const ended = new Set(current.ended);
  for (const run of events) ended.delete(run.id);
  return events.reduce(applyRunningJobEvent, {
    active: active.filter((run) => run.longRunning && !ended.has(run.id)),
    failed,
    ended,
  });
}

/** Whether an event is about a long-running run the block has not loaded. */
export function isUnknownRunningJob(
  state: RunningJobsState,
  run: ActivityJobRun,
): boolean {
  return (
    run.longRunning &&
    !activityJobRunEnded(run) &&
    !state.ended.has(run.id) &&
    !state.active.some((candidate) => candidate.id === run.id)
  );
}

/** A run's title, with the episode's number when it works on one. */
export function jobSubjectText(subject: JobSubject | null): string | null {
  if (subject === null) return null;
  const { titleName, seasonNumber, episodeNumber } = subject;
  if (seasonNumber === null || episodeNumber === null) return titleName;
  const season = seasonNumber.padStart(2, "0");
  return `${titleName} S${season}E${episodeNumber.padStart(2, "0")}`;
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

/**
 * What to show for a refused transcode job request (queue, retry): the
 * reason in the viewer's language, filled from the facts the refusal
 * carries when there are some, the transcoding refusal copy for a profile
 * or worker code, and otherwise the server's own sentence.
 */
export function transcodeJobErrorMessage(
  error: unknown,
  t: Translate,
  fallback: string,
  formatTime: (value: string) => string = (value) => value,
): string {
  const reason =
    graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") ??
    graphQlErrorExtension(error, "NOT_FOUND", "reason");
  if (reason !== null && Object.hasOwn(TRANSCODE_JOB_REASON_KEYS, reason)) {
    const filled = transcodeReasonText(
      reason,
      graphQlErrorFacts(error, reason),
      t,
      formatTime,
    );
    return filled ?? t(TRANSCODE_JOB_REASON_KEYS[reason]);
  }
  return transcodeErrorMessage(error, t, fallback);
}

/** The extensions of the error entry that carries `reason`, as facts. */
function graphQlErrorFacts(
  error: unknown,
  reason: string,
): TranscodeJobReasonFact[] {
  const errors =
    typeof error === "object" && error !== null && "graphQLErrors" in error
      ? (error as { graphQLErrors?: unknown }).graphQLErrors
      : null;
  if (!Array.isArray(errors)) return [];
  for (const entry of errors) {
    const extensions = (entry as { extensions?: unknown } | null)?.extensions;
    if (
      typeof extensions !== "object" ||
      extensions === null ||
      (extensions as { reason?: unknown }).reason !== reason
    ) {
      continue;
    }
    return Object.entries(extensions as Record<string, unknown>).flatMap(
      ([key, value]) =>
        typeof value === "string" || typeof value === "number"
          ? [{ key, value: String(value) }]
          : [],
    );
  }
  return [];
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
 * Why a run that made text subtitles from image subtitles fell short: the
 * nightly run's outcome, or the reason one file failed
 * (`crates/scryer-application/src/error_reasons.rs`, `subtitles`).
 */
export const SUBTITLE_OCR_JOB_REASON_KEYS: Readonly<Record<string, string>> = {
  SUBTITLES_OCR_BACKLOG_WINDOW_ENDED:
    "activity.jobs.subtitleOcrOutcome.windowEnded",
  SUBTITLES_OCR_BACKLOG_FILES_FAILED:
    "activity.jobs.subtitleOcrOutcome.filesFailed",
  SUBTITLES_GENERATE_SOURCE_INVALID: "error.reason.SUBTITLES_GENERATE_SOURCE_INVALID",
  SUBTITLES_GENERATE_TRACK_UNSUPPORTED: "error.reason.SUBTITLES_GENERATE_TRACK_UNSUPPORTED",
  SUBTITLES_GENERATE_INPUT_UNREADABLE: "error.reason.SUBTITLES_GENERATE_INPUT_UNREADABLE",
  SUBTITLES_GENERATE_INPUT_EMPTY: "error.reason.SUBTITLES_GENERATE_INPUT_EMPTY",
  SUBTITLES_GENERATE_INPUT_TOO_LARGE: "error.reason.SUBTITLES_GENERATE_INPUT_TOO_LARGE",
  SUBTITLES_GENERATE_READ_LIMIT: "error.reason.SUBTITLES_GENERATE_READ_LIMIT",
  SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE: "error.reason.SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE",
  SUBTITLES_GENERATE_ALREADY_RUNNING: "error.reason.SUBTITLES_GENERATE_ALREADY_RUNNING",
  SUBTITLES_GENERATE_DESTINATION_TAKEN: "error.reason.SUBTITLES_GENERATE_DESTINATION_TAKEN",
  SUBTITLES_GENERATE_NOT_RECORDED: "error.reason.SUBTITLES_GENERATE_NOT_RECORDED",
  SUBTITLES_GENERATE_LANGUAGE_REQUIRED: "error.reason.SUBTITLES_GENERATE_LANGUAGE_REQUIRED",
  SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE: "error.reason.SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE",
  SUBTITLES_GENERATE_DISABLED: "error.reason.SUBTITLES_GENERATE_DISABLED",
  SUBTITLES_GENERATE_NO_TEXT: "error.reason.SUBTITLES_GENERATE_NO_TEXT",
  SUBTITLES_GENERATE_OUTPUT_TOO_LARGE: "error.reason.SUBTITLES_GENERATE_OUTPUT_TOO_LARGE",
  SUBTITLES_GENERATE_TIMED_OUT: "error.reason.SUBTITLES_GENERATE_TIMED_OUT",
  SUBTITLES_GENERATE_FAILED: "error.reason.SUBTITLES_GENERATE_FAILED",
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
    keyFor(SUBTITLE_OCR_JOB_REASON_KEYS, reason) ??
    keyFor(TRANSCODE_JOB_REASON_KEYS, reason) ??
    keyFor(OPTICAL_REFUSAL_KEYS, reason)
  );
}

/**
 * The worker's own words on a disc read that failed, kept with the run's
 * reason: shown as they are, and only when this client cannot name the
 * reason. Null otherwise, and when it said nothing.
 */
export function jobRunWorkerSaid(
  run: Pick<ActivityJobRun, "outcomeReason" | "outcomeFacts">,
): string | null {
  if (jobRunOutcomeKey(run.outcomeReason) !== null) return null;
  const said = run.outcomeFacts.find((fact) => fact.key === "workerSaid");
  return said?.values?.[0] || null;
}

/**
 * How a run ended, in the viewer's language and filled from the facts kept
 * with its reason, or null when this client does not know the reason.
 */
export function jobRunOutcomeText(
  run: Pick<ActivityJobRun, "outcomeReason" | "outcomeFacts">,
  t: Translate,
  formatTime: (value: string) => string = (value) => value,
): string | null {
  const key = jobRunOutcomeKey(run.outcomeReason);
  if (key === null || run.outcomeReason === null) return null;
  return (
    (Object.hasOwn(TRANSCODE_JOB_REASON_KEYS, run.outcomeReason)
      ? transcodeReasonText(run.outcomeReason, run.outcomeFacts, t, formatTime)
      : null) ?? t(key)
  );
}

/**
 * Whether a failed row offers Retry: a transcode run that failed or was
 * cancelled and still names its job, for an administrator while transcoding
 * is offered, as the server's `retryTranscodeJob` allows.
 */
export function jobRunRetryOffered(
  run: Pick<ActivityJobRun, "jobKey" | "status" | "runOfTranscodeJob">,
  canManageSystemSettings: boolean,
  transcodingAvailable: boolean,
): boolean {
  return (
    canManageSystemSettings &&
    transcodingAvailable &&
    run.jobKey === "TRANSCODE" &&
    run.runOfTranscodeJob !== null &&
    (run.status === "FAILED" || run.status === "CANCELLED")
  );
}

/** The part of a job Scryer ran itself, as the `phase` fact names it. */
const SCRYER_PHASE_KEYS: Readonly<Record<string, string>> = {
  PASS: "transcoding.job.phase.encoding",
  JOIN: "transcoding.job.phase.assembling",
  PLACEMENT: "transcoding.job.phase.placing",
};

/**
 * A transcode job reason filled from its facts: the lost-run waits and
 * failures and Scryer's deaths here, which name a pass end, and every other
 * reason through `transcodeJobReasonMessage`. Null when the facts add
 * nothing, so the plain sentence is shown.
 */
export function transcodeReasonText(
  code: string,
  facts: readonly TranscodeJobReasonFact[],
  t: Translate,
  formatTime: (value: string) => string,
): string | null {
  const fact = (key: string) =>
    facts.find((item) => item.key === key)?.value ?? "";
  const count = (key: string) => {
    const number = Number(fact(key));
    return Number.isSafeInteger(number) && number > 0 ? number : 0;
  };
  const retryAt = fact("retryAt");
  const retry =
    retryAt === ""
      ? null
      : t("transcoding.job.reason.placementRetryAt", {
          time: formatTime(retryAt),
        });
  switch (code) {
    case "TRANSCODE_JOB_WAITING_AFTER_LOST_RUN": {
      const lost = count("lostRuns");
      const text =
        lost > 0
          ? t("transcoding.job.reason.waitingAfterLostRunCounted", {
              count: lost.toLocaleString(),
            })
          : t("transcoding.job.reason.waitingAfterLostRun");
      return retry ? `${text} ${retry}` : text;
    }
    case "TRANSCODE_JOB_RUNS_KEPT_BEING_LOST": {
      const lost = count("lostRuns");
      const passEndKey = keyFor(TRANSCODE_JOB_REASON_KEYS, fact("passEnd"));
      if (lost === 0 && passEndKey === null) return null;
      const text =
        lost > 0
          ? t("transcoding.job.reason.runsKeptBeingLostCounted", {
              count: lost.toLocaleString(),
            })
          : t("transcoding.job.reason.runsKeptBeingLost");
      return passEndKey ? `${text} ${t(passEndKey)}` : text;
    }
    case "TRANSCODE_JOB_WORKER_AWAY_TOO_LONG": {
      const away = count("awaySeconds");
      const text =
        away > 0
          ? t("transcoding.job.reason.workerAwayTooLongFor", {
              minutes: Math.max(1, Math.ceil(away / 60)).toLocaleString(),
            })
          : t("transcoding.job.reason.workerAwayTooLong");
      return retry ? `${text} ${retry}` : text;
    }
    case "TRANSCODE_JOB_DIED_WITH_SCRYER": {
      const deaths = count("scryerDeaths");
      const phaseKey = keyFor(SCRYER_PHASE_KEYS, fact("phase"));
      if (deaths === 0 || phaseKey === null) return null;
      return t("transcoding.job.reason.diedWithScryerCounted", {
        count: deaths.toLocaleString(),
        phase: t(phaseKey),
      });
    }
    default:
      return transcodeJobReasonMessage(code, facts, t, formatTime);
  }
}

/** The translation key for the step a run is on, or null when unknown. */
export function jobRunPhaseKey(phase: string | null): string | null {
  return keyFor(JOB_RUN_PHASE_KEYS, phase);
}

/**
 * What a waiting or held run waits for, in the viewer's language, with its
 * place in line when it has one. A code this client does not know shows the
 * run's own summary sentence, and nothing when it has none.
 */
export function jobRunWaitingText(
  run: Pick<ActivityJobRun, "queue" | "summaryText">,
  t: Translate,
  formatTime: (value: string) => string = (value) => value,
): string | null {
  if (run.queue === null) return null;
  const key = keyFor(TRANSCODE_JOB_REASON_KEYS, run.queue.waitingFor);
  const reason = key
    ? (transcodeReasonText(
        run.queue.waitingFor,
        run.queue.reasonFacts,
        t,
        formatTime,
      ) ?? t(key))
    : run.summaryText;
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
