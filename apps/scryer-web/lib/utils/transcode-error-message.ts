import type { Translate } from "@/components/root/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";

/**
 * Transcoding refusals the server names with `extensions.reason`
 * (`crates/scryer-application/src/transcode_profiles/refusal.rs`,
 * `transcoding/refusal.rs` and `transcoding/workers/refusal.rs`). Each is said
 * in the viewer's language; any other failure shows the server's sentence.
 */
export const TRANSCODE_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  TRANSCODE_PROFILE_NAME_REQUIRED: "transcoding.refusal.nameRequired",
  TRANSCODE_PROFILE_NAME_TOO_LONG: "transcoding.refusal.nameTooLong",
  TRANSCODE_PROFILE_NAME_TAKEN: "transcoding.refusal.profileNameTaken",
  TRANSCODE_PROFILE_NOT_FOUND: "transcoding.refusal.profileNotFound",
  TRANSCODE_PROFILE_NOTHING_TO_CONVERT: "transcoding.refusal.nothingToConvert",
  TRANSCODE_PROFILE_FORMAT_NOT_OFFERED_BY_ENCODER:
    "transcoding.refusal.formatNotOffered",
  TRANSCODE_PROFILE_HARDWARE_NOT_OFFERED_BY_ENCODER:
    "transcoding.refusal.hardwareNotOffered",
  TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL:
    "transcoding.refusal.settingNotAtLevel",
  TRANSCODE_PROFILE_SETTING_REQUIRED: "transcoding.refusal.settingRequired",
  TRANSCODE_PROFILE_QUALITY_OUT_OF_RANGE:
    "transcoding.refusal.qualityOutOfRange",
  TRANSCODE_PROFILE_AUDIO_BITRATE_NOT_OFFERED:
    "transcoding.refusal.audioBitrateNotOffered",
  TRANSCODE_PROFILE_EXPERT_SETTINGS_FOR_OTHER_ENCODER:
    "transcoding.refusal.expertSettingsForOtherEncoder",
  TRANSCODE_PROFILE_EXPERT_VALUE_INVALID:
    "transcoding.refusal.expertValueInvalid",
  TRANSCODE_PROFILE_IN_USE: "transcoding.refusal.profileInUse",
  TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_FOUND:
    "transcoding.refusal.qualityProfileNotFound",
  TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_SAVED:
    "transcoding.refusal.qualityProfileNotSaved",
  TRANSCODE_SCHEDULE_TOO_MANY_WINDOWS: "transcoding.refusal.tooManyWindows",
  TRANSCODE_SCHEDULE_WINDOW_WITHOUT_DAYS:
    "transcoding.refusal.windowWithoutDays",
  TRANSCODE_SCHEDULE_WINDOW_TIME_INVALID:
    "transcoding.refusal.windowTimeInvalid",
  TRANSCODE_WORKER_NAME_REQUIRED: "transcoding.refusal.nameRequired",
  TRANSCODE_WORKER_NAME_TOO_LONG: "transcoding.refusal.nameTooLong",
  TRANSCODE_WORKER_NAME_TAKEN: "transcoding.refusal.workerNameTaken",
  TRANSCODE_WORKER_NOT_FOUND: "transcoding.refusal.workerNotFound",
  TRANSCODE_WORKER_ALREADY_REVOKED: "transcoding.refusal.workerAlreadyRevoked",
  TRANSCODE_WORKER_LIMIT_REACHED: "transcoding.refusal.workerLimitReached",
  TRANSCODE_WORKER_TOO_MANY_PARKED_JOBS:
    "transcoding.refusal.tooManyParkedJobs",
  TRANSCODE_WORKER_PARKED_JOB_NOT_FOUND:
    "transcoding.refusal.parkedJobNotFound",
};

/**
 * The label of each profile setting a refusal can name in its `field` fact,
 * by the setting's path in the profile input. A path missing here is shown
 * as sent.
 */
export const TRANSCODE_FIELD_LABEL_KEYS: Readonly<Record<string, string>> = {
  name: "label.name",
  "video.format": "transcoding.field.format",
  "video.resolution": "transcoding.field.resolution",
  "video.qualityPreset": "transcoding.field.quality",
  "video.qualityScale": "transcoding.field.qualityScale",
  "video.hdr": "transcoding.field.hdr",
  "video.bitDepth": "transcoding.field.bitDepth",
  "video.effort": "transcoding.field.effort",
  "video.hardware": "transcoding.field.hardware",
  "video.ffmpeg": "transcoding.field.ffmpegVideo",
  "video.rav1e": "transcoding.field.rav1e",
  "audio.format": "transcoding.field.format",
  "audio.qualityPreset": "transcoding.field.quality",
  "audio.bitratePerChannelKbps": "transcoding.field.bitratePerChannel",
  "audio.channels": "transcoding.field.channels",
  "audio.lossless": "transcoding.field.lossless",
  "audio.languages": "transcoding.field.languages",
  "audio.ffmpeg": "transcoding.field.ffmpegAudio",
};

/** Reasons whose copy names the setting from the `field` fact. */
const FIELD_REASONS = new Set([
  "TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL",
  "TRANSCODE_PROFILE_SETTING_REQUIRED",
  "TRANSCODE_PROFILE_EXPERT_VALUE_INVALID",
]);

/** Reasons whose copy names the schedule window from the `windowIndex` fact. */
const WINDOW_REASONS = new Set([
  "TRANSCODE_SCHEDULE_WINDOW_WITHOUT_DAYS",
  "TRANSCODE_SCHEDULE_WINDOW_TIME_INVALID",
]);

/** The reason and facts of the first transcoding refusal in an error. */
function transcodeRefusal(
  error: unknown,
): { reason: string; facts: Record<string, unknown> } | null {
  const reason =
    graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") ??
    graphQlErrorExtension(error, "NOT_FOUND", "reason");
  if (reason === null || !Object.hasOwn(TRANSCODE_REFUSAL_KEYS, reason)) {
    return null;
  }
  const errors =
    typeof error === "object" && error !== null && "graphQLErrors" in error
      ? (error as { graphQLErrors?: unknown }).graphQLErrors
      : null;
  const entry = Array.isArray(errors)
    ? errors.find(
        (candidate: unknown) =>
          typeof candidate === "object" &&
          candidate !== null &&
          (candidate as { extensions?: { reason?: unknown } }).extensions
            ?.reason === reason,
      )
    : null;
  const facts =
    (entry as { extensions?: Record<string, unknown> } | null)?.extensions ??
    {};
  return { reason, facts };
}

/** The label for a profile setting's input path, or the path as sent. */
export function transcodeFieldLabel(path: string, t: Translate): string {
  if (Object.hasOwn(TRANSCODE_FIELD_LABEL_KEYS, path)) {
    return t(TRANSCODE_FIELD_LABEL_KEYS[path]);
  }
  // Expert settings name their own flag; the editor labels them the same way.
  const expert = /^(?:video|audio)\.(?:ffmpeg|rav1e)\.(\w+)$/.exec(path);
  if (expert) {
    const key = `transcoding.expert.${expert[1]}`;
    const label = t(key);
    if (label !== key) return label;
  }
  return path;
}

/** The setting a profile refusal is about, as its input path, if it names one. */
export function transcodeRefusalField(error: unknown): string | null {
  const field = transcodeRefusal(error)?.facts.field;
  return typeof field === "string" && field !== "" ? field : null;
}

/**
 * What to show for a failed transcoding request: the translated reason, with
 * the setting or schedule window it names, when the server named a reason
 * this client knows; otherwise the server's own sentence, and `fallback`
 * when the failure carries no usable sentence.
 */
export function transcodeErrorMessage(
  error: unknown,
  t: Translate,
  fallback: string,
): string {
  const refusal = transcodeRefusal(error);
  if (!refusal) {
    return userFacingGraphQlErrorMessage(error, fallback, t);
  }
  const key = TRANSCODE_REFUSAL_KEYS[refusal.reason];
  const { field, windowIndex, maxWindows, maxWorkers } = refusal.facts;
  if (FIELD_REASONS.has(refusal.reason)) {
    return t(key, {
      field:
        typeof field === "string" && field !== ""
          ? transcodeFieldLabel(field, t)
          : t("transcoding.refusal.unnamedSetting"),
    });
  }
  if (WINDOW_REASONS.has(refusal.reason)) {
    const index = Number(windowIndex);
    return t(key, {
      window: Number.isSafeInteger(index) && index >= 0 ? index + 1 : "?",
    });
  }
  if (refusal.reason === "TRANSCODE_SCHEDULE_TOO_MANY_WINDOWS") {
    return t(key, { max: Number(maxWindows) || 28 });
  }
  if (refusal.reason === "TRANSCODE_WORKER_LIMIT_REACHED") {
    return t(key, { max: Number(maxWorkers) || 256 });
  }
  return t(key);
}

/**
 * Health problems a worker reports, by stable code
 * (`crates/scryer-application/src/transcoding/workers/check_in.rs`). A code
 * this client does not know is shown as sent.
 */
export const TRANSCODE_WORKER_HEALTH_KEYS: Readonly<Record<string, string>> = {
  WORKER_CLOCK_SKEW: "transcoding.health.clockSkew",
  WORKER_FFMPEG_MISSING: "transcoding.health.ffmpegMissing",
  WORKER_HARDWARE_ONLY_WITHOUT_HARDWARE:
    "transcoding.health.hardwareOnlyWithoutHardwareEncoder",
  WORKER_NO_USABLE_ENCODER: "transcoding.health.noUsableEncoder",
  WORKER_SCRATCH_BELOW_FLOOR: "transcoding.health.scratchBelowFloor",
  WORKER_SCRATCH_NOT_WRITABLE: "transcoding.health.scratchNotWritable",
  WORKER_SOURCE_GUARD_UNAVAILABLE: "transcoding.health.sourceGuardUnavailable",
};

/**
 * Problems Scryer judges from a worker's check-in, by stable code
 * (`crates/scryer-application/src/transcoding/workers/check_in.rs`). Each
 * carries its facts in fields; the variant is chosen by which facts are
 * present.
 */
export const TRANSCODE_WORKER_PROBLEM_KEYS: Readonly<
  Record<string, { withRelease: string; withoutRelease: string }>
> = {
  WORKER_FFMPEG_TOO_OLD: {
    withRelease: "transcoding.health.ffmpegTooOld",
    withoutRelease: "transcoding.health.ffmpegReleaseUnknown",
  },
};

export function transcodeWorkerProblemMessage(
  problem: {
    code: string;
    ffmpegRelease: string | null;
    minimumFfmpegRelease: string;
  },
  t: Translate,
): string {
  if (!Object.hasOwn(TRANSCODE_WORKER_PROBLEM_KEYS, problem.code)) {
    return transcodeWorkerHealthMessage(problem.code, t);
  }
  const keys = TRANSCODE_WORKER_PROBLEM_KEYS[problem.code];
  return problem.ffmpegRelease
    ? t(keys.withRelease, {
        release: problem.ffmpegRelease,
        minimum: problem.minimumFfmpegRelease,
      })
    : t(keys.withoutRelease, { minimum: problem.minimumFfmpegRelease });
}

export function transcodeWorkerHealthMessage(
  code: string,
  t: Translate,
): string {
  return Object.hasOwn(TRANSCODE_WORKER_HEALTH_KEYS, code)
    ? t(TRANSCODE_WORKER_HEALTH_KEYS[code])
    : code;
}

/**
 * Why Scryer gives a worker no jobs, from `dispatchRefusalReason`. The field
 * carries only the code, so a code this client does not know is shown as
 * sent.
 */
export function transcodeWorkerDispatchRefusalMessage(
  code: string,
  t: Translate,
): string {
  return Object.hasOwn(TRANSCODE_REFUSAL_KEYS, code)
    ? t(TRANSCODE_REFUSAL_KEYS[code])
    : code;
}

/**
 * Why a worker parked a job, by the worker's stable code
 * (`TranscodeWorkerParkedJob.reason`). A code this client does not know is
 * shown as sent.
 */
export const TRANSCODE_PARKED_REASON_KEYS: Readonly<Record<string, string>> =
  {
    WORKER_PANIC_LOOP: "transcoding.workers.parkedReason.panicLoop",
    WORKER_CRASH_LOOP: "transcoding.workers.parkedReason.crashLoop",
    UNKNOWN: "transcoding.workers.parkedReason.unknown",
  };

export function transcodeParkedReasonMessage(
  code: string,
  t: Translate,
): string {
  return Object.hasOwn(TRANSCODE_PARKED_REASON_KEYS, code)
    ? t(TRANSCODE_PARKED_REASON_KEYS[code])
    : code;
}
