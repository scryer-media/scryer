import type { JobSubject } from "./activity-jobs.ts";

/** What a running transcode job does now. */
export type TranscodeJobStage =
  "QUEUED" | "PAUSED" | "COPYING" | "ENCODING" | "JOINING" | "PLACING";

export const TRANSCODE_JOB_STAGE_KEYS: Record<TranscodeJobStage, string> = {
  QUEUED: "jobs.status.queued",
  PAUSED: "jobs.status.paused",
  COPYING: "optical.title.running",
  ENCODING: "transcoding.job.phase.encoding",
  JOINING: "transcoding.job.phase.assembling",
  PLACING: "transcoding.job.phase.placing",
};

/** What a queued transcode job waits for. */
export type TranscodeWaitingFor =
  | "SCHEDULE"
  | "PAUSE_SWITCH"
  | "WORKER"
  | "FREE_WORKER"
  | "CAPABLE_WORKER"
  | "TEN_BIT_ENCODER"
  | "DOLBY_VISION_ENCODER"
  | "NEWER_WORKER"
  | "FFMPEG_FIX"
  | "EARLIER_JOBS"
  | "WORKER_RETURN"
  | "SCRATCH_SPACE"
  | "LOST_RUN_RETRY"
  | "DISC"
  | "DISC_READ_RETRY"
  | "DISC_COPY_WORKER"
  | "WORKER_SCRATCH"
  | "PLACEMENT_SPACE"
  | "PLACEMENT_RETRY"
  | "SOURCE"
  | "PLANNING"
  | "TRANSCODING_DISABLED"
  | "UNKNOWN";

/**
 * What a wait is called, or null for one with no name: the queued count alone
 * covers it.
 */
export const TRANSCODE_WAITING_FOR_KEYS: Record<
  TranscodeWaitingFor,
  string | null
> = {
  SCHEDULE: "transcoding.job.reason.waitingForSchedule",
  PAUSE_SWITCH: "transcoding.job.reason.waitingForPauseSwitch",
  WORKER: "transcoding.job.reason.waitingForWorker",
  FREE_WORKER: "transcoding.job.reason.waitingForFreeWorker",
  CAPABLE_WORKER: "transcoding.job.reason.waitingForCapableWorker",
  TEN_BIT_ENCODER: "transcoding.job.reason.waitingForTenBitEncoder",
  DOLBY_VISION_ENCODER: "transcoding.job.reason.waitingForDolbyVisionEncoder",
  NEWER_WORKER: "transcoding.job.reason.waitingForNewerWorker",
  FFMPEG_FIX: "transcoding.job.reason.waitingForFfmpegFix",
  EARLIER_JOBS: "transcoding.job.reason.waitingInQueue",
  WORKER_RETURN: "transcoding.job.reason.waitingForWorkerReturn",
  SCRATCH_SPACE: "transcoding.job.reason.waitingForScratchSpace",
  LOST_RUN_RETRY: "transcoding.job.reason.waitingAfterLostRun",
  DISC: "transcoding.job.reason.waitingForDisc",
  DISC_READ_RETRY: "transcoding.job.reason.waitingToReadAgain",
  DISC_COPY_WORKER: "transcoding.job.reason.waitingForDiscCopyWorker",
  WORKER_SCRATCH: "transcoding.job.reason.waitingForWorkerScratch",
  PLACEMENT_SPACE: "transcoding.job.reason.placementWaitingForSpace",
  PLACEMENT_RETRY: "transcoding.job.reason.placementWaiting",
  SOURCE: "transcoding.job.reason.waitingForSource",
  PLANNING: "transcoding.job.reason.waitingToPlan",
  TRANSCODING_DISABLED: "transcoding.refusal.disabledByEnvironment",
  UNKNOWN: null,
};

/** Long scalars, as the API sends them. */
type Long = number | string;

export type RunningTranscodeProgress = {
  done: Long | null;
  total: Long | null;
  phase: string | null;
};

export type DashboardRunningTranscode = {
  id: string;
  jobRunId: string | null;
  stage: TranscodeJobStage;
  progress: RunningTranscodeProgress | null;
  subject: JobSubject | null;
};

/** The transcode queue as the dashboard reads it. */
export type DashboardTranscodeJobs = {
  jobs: {
    running: Long;
    queued: Long;
    paused: Long;
    waiting: { waitingFor: TranscodeWaitingFor; jobs: Long }[];
  };
  runningJobs: DashboardRunningTranscode[];
  failedCount: Long;
};

export type DashboardTranscodeCounts = {
  running: number;
  queued: number;
  paused: number;
  failed: number;
  /** Nothing runs, waits, is on hold or failed. */
  idle: boolean;
};

/** A Long the API sent, as a count. */
export function dashboardCount(value: Long): number {
  const count = Number(value);
  return Number.isFinite(count) && count > 0 ? count : 0;
}

export function dashboardTranscodeCounts(
  summary: DashboardTranscodeJobs,
): DashboardTranscodeCounts {
  const running = dashboardCount(summary.jobs.running);
  const queued = dashboardCount(summary.jobs.queued);
  const paused = dashboardCount(summary.jobs.paused);
  const failed = dashboardCount(summary.failedCount);
  return {
    running,
    queued,
    paused,
    failed,
    idle: running + queued + paused + failed === 0,
  };
}

/** How far a job is, a whole percentage; null while its size is unknown. */
export function transcodePercent(
  progress: RunningTranscodeProgress | null,
): number | null {
  if (progress === null || progress.done === null || progress.total === null) {
    return null;
  }
  const done = Number(progress.done);
  const total = Number(progress.total);
  if (!Number.isFinite(done) || !Number.isFinite(total) || total <= 0) {
    return null;
  }
  return Math.round(Math.min(1, Math.max(0, done / total)) * 100);
}

/** What the panel reads of a job run event. */
export type TranscodeRunEvent = {
  id: string;
  jobKey: string;
  status: string;
  completedAt: string | null;
  progress: RunningTranscodeProgress | null;
};

/**
 * Follows the event stream between reads. A progress report changes only the
 * listed job it is about. A run that is new, or whose status or step changed,
 * asks for one read, since the counts and the list may differ; its later
 * reports do not. A run that ended is forgotten.
 */
export function createTranscodeRunFollower() {
  const steps = new Map<string, string>();
  return {
    /** Whether the event asks for a read. */
    needsRead(event: TranscodeRunEvent): boolean {
      if (event.jobKey !== "TRANSCODE") return false;
      if (event.completedAt !== null) {
        steps.delete(event.id);
        return true;
      }
      const step = `${event.status} ${event.progress?.phase ?? ""}`;
      if (steps.get(event.id) === step) return false;
      steps.set(event.id, step);
      return true;
    },
  };
}

/** The summary with the event's progress on the job it is about. */
export function withTranscodeProgress(
  summary: DashboardTranscodeJobs,
  event: TranscodeRunEvent,
): DashboardTranscodeJobs {
  const { progress } = event;
  if (
    progress === null ||
    event.completedAt !== null ||
    !summary.runningJobs.some((job) => job.jobRunId === event.id)
  ) {
    return summary;
  }
  return {
    ...summary,
    runningJobs: summary.runningJobs.map((job) =>
      job.jobRunId === event.id ? { ...job, progress } : job,
    ),
  };
}
