import type {
  JobDefinition,
  JobHostClock,
  JobScheduleInfo,
  JobWaitReason,
} from "../types/jobs.ts";

type Translate = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) => string;

type JobRunName = { jobKey: string; displayName: string };

/** Display name supplied to job-run notifications. */
export function jobRunDisplayName(run: JobRunName, t: Translate): string {
  return builtinText({ key: run.jobKey }, "name", run.displayName, t);
}

type NativeJob = Pick<JobDefinition, "displayName" | "description"> & {
  key: string;
  waitReason: JobWaitReason | null;
  schedule: Pick<
    JobScheduleInfo,
    "description" | "basis" | "intervalSeconds" | "window" | "hostClock"
  >;
};

/** A waiting artwork job's description, which says what it waits for. */
const WAIT_REASON_KEYS: Record<JobWaitReason, string> = {
  NIGHTLY_WINDOW: "jobs.artworkWait.nightly",
  LIBRARY_SCANS: "jobs.artworkWait.scan",
  PENDING_WORK:
    "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork",
  RETRY_AFTER_ERROR: "jobs.artworkWait.retry",
  REPEATED_ERRORS: "jobs.artworkWait.repeatedErrors",
};

/** `LIBRARY_SCAN_MOVIES` → `LibraryScanMovies`, the name the keys use. */
function jobKind(key: string): string {
  return key
    .toLowerCase()
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join("");
}

function builtinText(
  job: Pick<NativeJob, "key">,
  field: "name" | "description",
  fallback: string,
  t: Translate,
): string {
  if (job.key === "CUSTOM_JOB") return fallback;
  const key = `jobs.builtin.${jobKind(job.key)}.${field}`;
  const translated = t(key);
  return translated === key ? fallback : translated;
}

/** A built-in job's name in the UI language; a user script's name as written. */
export function jobDisplayName(job: NativeJob, t: Translate): string {
  return builtinText(job, "name", job.displayName, t);
}

/** A built-in job's description in the UI language. */
export function jobDescription(job: NativeJob, t: Translate): string {
  if (job.key === "ARTWORK_ENCODING") {
    return job.waitReason
      ? t(WAIT_REASON_KEYS[job.waitReason])
      : job.description;
  }
  return builtinText(job, "description", job.description, t);
}

/** "Every 6 hours", or null when the interval is not whole minutes. */
function intervalText(seconds: number | null, t: Translate): string | null {
  if (!seconds || seconds % 60 !== 0) return null;
  const hours = seconds % 3600 === 0;
  const count = seconds / (hours ? 3600 : 60);
  if (count === 1) {
    return t(`script.schedule.describe.${hours ? "everyHour" : "everyMinute"}`);
  }
  return t(
    `script.schedule.describe.${hours ? "everyHours" : "everyMinutes"}`,
    {
      count,
    },
  );
}

/** `2026-10-31 08:31 (UTC+00:00)`: the host's own wall clock, not the viewer's. */
function hostClockText({ now, utcOffsetMinutes }: JobHostClock): string | null {
  const instant = Date.parse(now);
  if (Number.isNaN(instant)) return null;
  const local = new Date(instant + utcOffsetMinutes * 60_000).toISOString();
  const offset = Math.abs(utcOffsetMinutes);
  const pad = (value: number) => String(value).padStart(2, "0");
  const sign = utcOffsetMinutes < 0 ? "-" : "+";
  return `${local.slice(0, 10)} ${local.slice(11, 16)} (UTC${sign}${pad(Math.floor(offset / 60))}:${pad(offset % 60)})`;
}

/** The schedule's sentence, or null when a part it needs was not sent. */
function builtinScheduleText(
  { basis, intervalSeconds, window, hostClock }: NativeJob["schedule"],
  t: Translate,
): string | null {
  const hours = window && {
    start: window.startTimeLocal,
    end: window.endTimeLocal,
  };
  switch (basis) {
    case null:
      return null;
    case "MANUAL":
      return t("jobs.builtinText.Manual_only");
    case "FIXED_INTERVAL": {
      const interval = intervalText(intervalSeconds, t);
      return interval && hours
        ? t("jobs.scheduleText.intervalInWindow", { interval, ...hours })
        : interval;
    }
    case "INDEXER_PACED":
      return intervalSeconds
        ? t("jobs.scheduleText.indexerPaced", { minutes: intervalSeconds / 60 })
        : null;
    case "SUBTITLE_SETTINGS":
      return t("jobs.builtinText.Based_on_subtitle_settings_interval");
    case "OCR_SETTINGS":
      return t(
        "jobs.builtinText.Daily_at_the_OCR_start_time_for_the_OCR_run_length",
      );
    case "BACKUP_SETTINGS":
      return t("jobs.builtinText.Daily_at_configured_local_time");
    case "DAILY_WINDOW": {
      const clock = hostClock && hostClockText(hostClock);
      return hours && clock
        ? t("jobs.artworkWindow", { ...hours, clock })
        : null;
    }
    case "RSS_SYNC":
      return t("jobs.builtinText.Re_evaluated_during_RSS_sync");
    case "DISCOVERY_EVALUATOR":
      return t(
        "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop",
      );
    case "OVERLAY_SETTINGS":
      return hours ? t("jobs.scheduleText.overlaySettings", hours) : null;
  }
}

/**
 * A built-in job's schedule in the UI language. A user script's schedule, and
 * one this build has no wording for, is shown as the server wrote it.
 */
export function jobScheduleDescription(job: NativeJob, t: Translate): string {
  if (job.key === "CUSTOM_JOB") return job.schedule.description;
  return builtinScheduleText(job.schedule, t) ?? job.schedule.description;
}
