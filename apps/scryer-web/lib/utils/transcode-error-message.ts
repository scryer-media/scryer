import type { Translate } from "@/components/root/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";

/** The host turned transcoding off with `SCRYER_DISABLE_TRANSCODING`. */
export const TRANSCODE_DISABLED_BY_ENVIRONMENT =
  "TRANSCODE_DISABLED_BY_ENVIRONMENT";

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
  TRANSCODE_PROFILE_FORMAT_NOT_OFFERED_BY_ENCODER:
    "transcoding.refusal.formatNotOffered",
  TRANSCODE_PROFILE_HARDWARE_NOT_OFFERED_BY_ENCODER:
    "transcoding.refusal.hardwareNotOffered",
  TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL:
    "transcoding.refusal.settingNotAtLevel",
  TRANSCODE_PROFILE_SETTING_REQUIRED: "transcoding.refusal.settingRequired",
  TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT:
    "transcoding.refusal.settingNotCarriedOut",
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
  TRANSCODE_PROFILE_ORIGINAL_NOT_CHOSEN:
    "transcoding.refusal.originalNotChosen",
  TRANSCODE_PROFILE_BUFFER_WITHOUT_RATE_CAP:
    "transcoding.refusal.bufferWithoutRateCap",
  TRANSCODE_PROFILE_RATE_CAP_NOT_HONOURED:
    "transcoding.refusal.rateCapNotHonoured",
  TRANSCODE_PROFILE_ENCODER_NOT_AVAILABLE_ON_HOST:
    "transcoding.refusal.encoderNotAvailableOnHost",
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
  TRANSCODE_WORKER_PARKED_AFTER_FAILED_PASSES:
    "transcoding.refusal.parkedAfterFailedPasses",
  // The host turned transcoding off (`transcoding/availability.rs`).
  TRANSCODE_DISABLED_BY_ENVIRONMENT:
    "transcoding.refusal.disabledByEnvironment",
  // Jobs (`transcoding/jobs/refusal.rs`).
  TRANSCODE_JOB_SUBTITLE_UNSUPPORTED: "transcoding.refusal.subtitleUnsupported",
  // Storage mappings (`transcoding/storage_mappings/refusal.rs`).
  TRANSCODE_STORAGE_MAPPING_TOO_MANY: "transcoding.refusal.mappingTooMany",
  TRANSCODE_STORAGE_MAPPING_PATH_REQUIRED:
    "transcoding.refusal.mappingPathRequired",
  TRANSCODE_STORAGE_MAPPING_PATH_TOO_LONG:
    "transcoding.refusal.mappingPathTooLong",
  TRANSCODE_STORAGE_MAPPING_PATH_NOT_ABSOLUTE:
    "transcoding.refusal.mappingPathNotAbsolute",
  TRANSCODE_STORAGE_MAPPING_PATH_INVALID:
    "transcoding.refusal.mappingPathInvalid",
  TRANSCODE_STORAGE_MAPPING_DUPLICATE_SCRYER_PREFIX:
    "transcoding.refusal.mappingDuplicate",
  // Executor thread settings (`transcoding/threads.rs`).
  TRANSCODE_THREADS_OUT_OF_BOUNDS: "transcoding.refusal.threadsOutOfBounds",
  TRANSCODE_THREADS_COUNT_MISMATCH: "transcoding.refusal.threadsCountMismatch",
  // SSH hosts (`transcoding/ssh_hosts/refusal.rs`).
  TRANSCODE_SSH_HOST_NAME_REQUIRED: "transcoding.refusal.nameRequired",
  TRANSCODE_SSH_HOST_NAME_TOO_LONG: "transcoding.refusal.nameTooLong",
  TRANSCODE_SSH_HOST_NAME_TAKEN: "transcoding.refusal.sshHostNameTaken",
  TRANSCODE_SSH_HOST_NOT_FOUND: "transcoding.refusal.sshHostNotFound",
  TRANSCODE_SSH_HOST_LIMIT_REACHED: "transcoding.refusal.sshHostLimitReached",
  TRANSCODE_SSH_HOST_PROXY_REQUIRED: "transcoding.refusal.sshHostProxyRequired",
  TRANSCODE_SSH_HOST_PROXY_NOT_FOUND:
    "transcoding.refusal.sshHostProxyNotFound",
  TRANSCODE_SSH_HOST_PROXY_NOT_SSH_TUNNEL:
    "transcoding.refusal.sshHostProxyNotSshTunnel",
  TRANSCODE_SSH_HOST_PROXY_DISABLED: "transcoding.refusal.sshHostProxyDisabled",
  TRANSCODE_SSH_HOST_FFMPEG_PATH_INVALID:
    "transcoding.refusal.sshHostFfmpegPathInvalid",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_REQUIRED:
    "transcoding.refusal.sshHostScratchDirRequired",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID:
    "transcoding.refusal.sshHostScratchDirInvalid",
  // Connecting to an SSH host and testing its ffmpeg (`ssh_hosts/refusal.rs`).
  TRANSCODE_SSH_HOST_PROXY_UNUSABLE: "transcoding.refusal.sshHostProxyUnusable",
  TRANSCODE_SSH_HOST_HOST_KEY_MISMATCH:
    "transcoding.refusal.sshHostKeyMismatch",
  TRANSCODE_SSH_HOST_CONNECT_FAILED: "transcoding.refusal.sshHostConnectFailed",
  TRANSCODE_SSH_HOST_AUTH_FAILED: "transcoding.refusal.sshHostAuthFailed",
  TRANSCODE_SSH_HOST_EXEC_REFUSED: "transcoding.refusal.sshHostExecRefused",
  TRANSCODE_SSH_HOST_FORWARD_REFUSED:
    "transcoding.refusal.sshHostForwardRefused",
  TRANSCODE_SSH_HOST_FORWARD_TIMED_OUT:
    "transcoding.refusal.sshHostForwardTimedOut",
  TRANSCODE_SSH_HOST_CHANNEL_CLOSED: "transcoding.refusal.sshHostChannelClosed",
  TRANSCODE_SSH_HOST_CONNECTION_LOST:
    "transcoding.refusal.sshHostConnectionLost",
  TRANSCODE_SSH_HOST_FFMPEG_NOT_FOUND:
    "transcoding.refusal.sshHostFfmpegNotFound",
  TRANSCODE_SSH_HOST_FFMPEG_NOT_EXECUTABLE:
    "transcoding.refusal.sshHostFfmpegNotExecutable",
  TRANSCODE_SSH_HOST_FFMPEG_EXITED_NON_ZERO:
    "transcoding.refusal.sshHostFfmpegExited",
  TRANSCODE_SSH_HOST_FFMPEG_SIGNALLED:
    "transcoding.refusal.sshHostFfmpegSignalled",
  TRANSCODE_SSH_HOST_FFMPEG_NO_VERSION:
    "transcoding.refusal.sshHostFfmpegNoVersion",
  TRANSCODE_SSH_HOST_PROBE_OUTPUT_TOO_LARGE:
    "transcoding.refusal.sshHostProbeOutputTooLarge",
  TRANSCODE_SSH_HOST_PROBE_TIMED_OUT:
    "transcoding.refusal.sshHostProbeTimedOut",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_MISSING:
    "transcoding.refusal.sshHostScratchDirMissing",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_NOT_WRITABLE:
    "transcoding.refusal.sshHostScratchDirNotWritable",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_UNSAFE:
    "transcoding.refusal.sshHostScratchDirUnsafe",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_UNVERIFIED:
    "transcoding.refusal.sshHostScratchDirUnverified",
  TRANSCODE_SSH_HOST_FFMPEG_TOO_OLD: "transcoding.refusal.sshHostFfmpegTooOld",
  TRANSCODE_SSH_HOST_SHELL_UNSUPPORTED:
    "transcoding.refusal.sshHostShellUnsupported",
  TRANSCODE_SSH_HOST_OS_UNSUPPORTED: "transcoding.refusal.sshHostOsUnsupported",
  // Running a pass on an SSH host.
  TRANSCODE_SSH_HOST_RUN_SIDE_WRITE_FAILED:
    "transcoding.refusal.sshHostRunSideWriteFailed",
  TRANSCODE_SSH_HOST_RUN_DIR_UNUSABLE:
    "transcoding.refusal.sshHostRunDirUnusable",
  TRANSCODE_SSH_HOST_RUN_PID_FILE_UNWRITABLE:
    "transcoding.refusal.sshHostRunPidFileUnwritable",
  TRANSCODE_SSH_HOST_RUN_TIMED_OUT: "transcoding.refusal.sshHostRunTimedOut",
  TRANSCODE_SSH_HOST_HOST_ANSWER_UNREADABLE:
    "transcoding.refusal.sshHostAnswerUnreadable",
  TRANSCODE_SSH_HOST_PRIOR_RUN_UNVERIFIED:
    "transcoding.refusal.sshHostPriorRunUnverified",
  TRANSCODE_SSH_HOST_PRIOR_RUN_STUCK:
    "transcoding.refusal.sshHostPriorRunStuck",
  TRANSCODE_SSH_HOST_SCRATCH_LOW: "transcoding.refusal.sshHostScratchLow",
  TRANSCODE_SSH_HOST_RUN_SCRATCH_FULL:
    "transcoding.refusal.sshHostRunScratchFull",
  TRANSCODE_SSH_HOST_RUN_STALLED: "transcoding.refusal.sshHostRunStalled",
  TRANSCODE_SSH_HOST_FORWARD_UNAVAILABLE:
    "transcoding.refusal.sshHostForwardUnavailable",
  TRANSCODE_SSH_HOST_MAPPED_SOURCE_DIFFERS:
    "transcoding.refusal.sshHostMappedSourceDiffers",
  TRANSCODE_SSH_HOST_MAPPED_SOURCE_UNREADABLE:
    "transcoding.refusal.sshHostMappedSourceUnreadable",
  TRANSCODE_SSH_HOST_READINESS_NOT_CHECKED:
    "transcoding.refusal.sshHostReadinessNotChecked",
  // Scryer's own ffmpeg (`transcoding/local_ffmpeg/refusal.rs`).
  TRANSCODE_LOCAL_FFMPEG_HOST_TOO_SMALL:
    "transcoding.refusal.managedFfmpegHostTooSmall",
  TRANSCODE_LOCAL_FFMPEG_NOT_INSTALLED:
    "transcoding.refusal.managedFfmpegNotInstalled",
  TRANSCODE_LOCAL_FFMPEG_PLATFORM_UNSUPPORTED:
    "transcoding.refusal.managedFfmpegPlatformUnsupported",
  TRANSCODE_LOCAL_FFMPEG_INSTALL_IN_PROGRESS:
    "transcoding.refusal.managedFfmpegInstallInProgress",
  TRANSCODE_LOCAL_FFMPEG_ALREADY_INSTALLED:
    "transcoding.refusal.managedFfmpegAlreadyInstalled",
  TRANSCODE_LOCAL_FFMPEG_NO_UPDATE: "transcoding.refusal.managedFfmpegNoUpdate",
  TRANSCODE_LOCAL_FFMPEG_RELEASE_UNREACHABLE:
    "transcoding.refusal.managedFfmpegReleaseUnreachable",
  TRANSCODE_LOCAL_FFMPEG_RELEASE_SIGNATURE_INVALID:
    "transcoding.refusal.managedFfmpegSignatureInvalid",
  TRANSCODE_LOCAL_FFMPEG_RELEASE_MANIFEST_INVALID:
    "transcoding.refusal.managedFfmpegManifestInvalid",
  TRANSCODE_LOCAL_FFMPEG_ARCHIVE_MISMATCH:
    "transcoding.refusal.managedFfmpegArchiveMismatch",
  TRANSCODE_LOCAL_FFMPEG_ARCHIVE_UNSAFE:
    "transcoding.refusal.managedFfmpegArchiveUnsafe",
  TRANSCODE_LOCAL_FFMPEG_BINARY_MISMATCH:
    "transcoding.refusal.managedFfmpegBinaryMismatch",
  TRANSCODE_LOCAL_FFMPEG_INSTALL_WRITE_FAILED:
    "transcoding.refusal.managedFfmpegWriteFailed",
  TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD:
    "transcoding.refusal.managedFfmpegGlibcTooOld",
  TRANSCODE_LOCAL_FFMPEG_INSTALL_FAILED:
    "transcoding.refusal.managedFfmpegInstallFailed",
  TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED:
    "transcoding.refusal.managedFfmpegNewBinaryDidNotRun",
  TRANSCODE_LOCAL_FFMPEG_STOP_TIMED_OUT:
    "transcoding.refusal.localFfmpegStopTimedOut",
  TRANSCODE_LOCAL_FFMPEG_VERIFICATION_NOT_COMPILED:
    "transcoding.refusal.managedFfmpegVerificationNotCompiled",
};

/** Storage mapping refusals whose copy names the mapping and its side. */
const MAPPING_PATH_REASONS = new Set([
  "TRANSCODE_STORAGE_MAPPING_PATH_REQUIRED",
  "TRANSCODE_STORAGE_MAPPING_PATH_TOO_LONG",
  "TRANSCODE_STORAGE_MAPPING_PATH_NOT_ABSOLUTE",
  "TRANSCODE_STORAGE_MAPPING_PATH_INVALID",
]);

/** The label of each side a storage mapping refusal names. */
const MAPPING_SIDE_KEYS: Readonly<Record<string, string>> = {
  scryer: "transcoding.mappings.scryerPath",
  host: "transcoding.mappings.hostPath",
};

/** A refusal's numeric fact, or `fallback` when it is missing or malformed. */
function numberFact(value: unknown, fallback: number): number {
  const number = Number(value);
  return Number.isSafeInteger(number) && number >= 0 ? number : fallback;
}

/**
 * The storage mapping a refusal is about, as its 0-based position in the list
 * sent, if it names one.
 */
export function transcodeRefusalMappingIndex(error: unknown): number | null {
  const index = transcodeRefusal(error)?.facts.mappingIndex;
  if (index === undefined || index === null || index === "") return null;
  const number = Number(index);
  return Number.isSafeInteger(number) && number >= 0 ? number : null;
}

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
  "video.byContent": "transcoding.field.byContent",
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
  "TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT",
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
  return transcodeExecutorRefusalMessage(refusal.reason, key, refusal.facts, t);
}

/** Copy for the storage mapping and SSH host refusals, filled from their facts. */
function transcodeExecutorRefusalMessage(
  reason: string,
  key: string,
  facts: Record<string, unknown>,
  t: Translate,
): string {
  const {
    mappingIndex,
    side,
    maxMappings,
    maxPathChars,
    maxSshHosts,
    exitStatus,
    signal,
    maxOutputBytes,
    timeoutSeconds,
    maxThreads,
    hostGlibc,
    requiredGlibc,
  } = facts;
  if (MAPPING_PATH_REASONS.has(reason)) {
    const sideKey =
      typeof side === "string" && Object.hasOwn(MAPPING_SIDE_KEYS, side)
        ? MAPPING_SIDE_KEYS[side]
        : null;
    return t(key, {
      row: numberFact(mappingIndex, -1) + 1 || "?",
      side: sideKey ? t(sideKey) : t("transcoding.mappings.path"),
      max: numberFact(maxPathChars, 4096),
    });
  }
  if (reason === "TRANSCODE_STORAGE_MAPPING_DUPLICATE_SCRYER_PREFIX") {
    return t(key, { row: numberFact(mappingIndex, -1) + 1 || "?" });
  }
  if (reason === "TRANSCODE_STORAGE_MAPPING_TOO_MANY") {
    return t(key, { max: numberFact(maxMappings, 64) });
  }
  if (reason === "TRANSCODE_THREADS_OUT_OF_BOUNDS") {
    return t(key, { max: numberFact(maxThreads, 1024) });
  }
  if (reason === "TRANSCODE_SSH_HOST_LIMIT_REACHED") {
    return t(key, { max: numberFact(maxSshHosts, 256) });
  }
  if (
    reason === "TRANSCODE_SSH_HOST_FFMPEG_PATH_INVALID" ||
    reason === "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID"
  ) {
    return t(key, {
      max: numberFact(
        maxPathChars,
        reason === "TRANSCODE_SSH_HOST_FFMPEG_PATH_INVALID" ? 1024 : 4096,
      ),
    });
  }
  if (reason === "TRANSCODE_SSH_HOST_FFMPEG_EXITED_NON_ZERO") {
    const status = numberFact(exitStatus, -1);
    return t(key, { status: status < 0 ? "?" : status });
  }
  if (reason === "TRANSCODE_SSH_HOST_FFMPEG_SIGNALLED") {
    return t(key, {
      signal: typeof signal === "string" && signal !== "" ? signal : "?",
    });
  }
  if (reason === "TRANSCODE_SSH_HOST_PROBE_OUTPUT_TOO_LARGE") {
    return t(key, { max: numberFact(maxOutputBytes, 16 * 1024 * 1024) });
  }
  if (reason === "TRANSCODE_SSH_HOST_PROBE_TIMED_OUT") {
    return t(key, { seconds: numberFact(timeoutSeconds, 60) });
  }
  if (reason === "TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD") {
    const version = (value: unknown) =>
      typeof value === "string" && value !== "" ? value : "?";
    return t(key, {
      host: version(hostGlibc),
      required: version(requiredGlibc),
    });
  }
  return t(key);
}

/**
 * Why an SSH host's last test failed, from the stored reason and the facts
 * kept beside it, or `null` when it passed. A reason this client does not
 * know shows the server's sentence.
 */
export function transcodeSshProbeProblem(
  probe: {
    reason: string | null;
    message: string | null;
    exitStatus: number | null;
    signal: string | null;
    maxOutputBytes: number | null;
    timeoutSeconds: number | null;
  },
  t: Translate,
): string | null {
  const { reason } = probe;
  if (reason === null) return null;
  if (!Object.hasOwn(TRANSCODE_REFUSAL_KEYS, reason)) {
    return probe.message ?? reason;
  }
  return transcodeExecutorRefusalMessage(
    reason,
    TRANSCODE_REFUSAL_KEYS[reason],
    {
      exitStatus: probe.exitStatus,
      signal: probe.signal,
      maxOutputBytes: probe.maxOutputBytes,
      timeoutSeconds: probe.timeoutSeconds,
    },
    t,
  );
}

/**
 * Why an SSH host is not ready for jobs, from its last test, or `null` when
 * it is: the probe's own failure first, then the readiness checks after it.
 * Scratch space below the floor names both numbers from their fields. A
 * reason this client does not know shows the server's sentence.
 */
export function transcodeSshReadinessProblem(
  probe: {
    reason: string | null;
    message: string | null;
    exitStatus: number | null;
    signal: string | null;
    maxOutputBytes: number | null;
    timeoutSeconds: number | null;
    readyReason: string | null;
    readyMessage: string | null;
    scratchFreeBytes: number | null;
    scratchFloorBytes: number | null;
  },
  t: Translate,
  formatSize: (bytes: number) => string,
): string | null {
  if (probe.reason !== null) return transcodeSshProbeProblem(probe, t);
  const reason = probe.readyReason;
  if (reason === null) return null;
  if (
    reason === "TRANSCODE_SSH_HOST_SCRATCH_LOW" &&
    probe.scratchFreeBytes !== null &&
    probe.scratchFloorBytes !== null
  ) {
    return t("transcoding.sshHosts.readiness.scratchSpaceLow", {
      free: formatSize(probe.scratchFreeBytes),
      floor: formatSize(probe.scratchFloorBytes),
    });
  }
  if (!Object.hasOwn(TRANSCODE_REFUSAL_KEYS, reason)) {
    return probe.readyMessage ?? reason;
  }
  return t(TRANSCODE_REFUSAL_KEYS[reason]);
}

/**
 * Why an SSH host cannot open a forward on its loopback, from the facts kept
 * beside the code: the address it tried and the typed cause. A refused
 * forward names the sshd setting to check; another known cause says its own
 * sentence, and an unknown one adds nothing.
 */
export function transcodeSshForwardProblem(
  condition: {
    reason: string;
    facts: { key: string; value: string | null }[];
  },
  t: Translate,
): string {
  const fact = (key: string) =>
    condition.facts.find((candidate) => candidate.key === key)?.value ?? null;
  const cause = fact("forwardCause");
  let causeText = "";
  if (cause === "TRANSCODE_SSH_HOST_FORWARD_REFUSED") {
    causeText = t("transcoding.sshHosts.forwardRefusedCause");
  } else if (cause !== null && Object.hasOwn(TRANSCODE_REFUSAL_KEYS, cause)) {
    causeText = t(TRANSCODE_REFUSAL_KEYS[cause]);
  }
  return t("transcoding.sshHosts.forwardUnavailable", {
    address: fact("forwardAddress") ?? "127.0.0.1",
    cause: causeText,
  }).trim();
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
 * Why the last install or update of Scryer's ffmpeg failed, from the stored
 * code and the facts beside it. A code this client does not know shows the
 * server's sentence.
 */
export function transcodeManagedFfmpegFailureMessage(
  failure: {
    code: string;
    message: string;
    hostGlibc: string | null;
    requiredGlibc: string | null;
    version: string | null;
    keptVersion: string | null;
    checkReason: string | null;
  },
  t: Translate,
): string {
  if (!Object.hasOwn(TRANSCODE_REFUSAL_KEYS, failure.code)) {
    return failure.message;
  }
  if (failure.code === "TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED") {
    // A check that ran and found the build too old reads differently from
    // one that did not run; any other reason reads as the one that did not.
    const tooOld =
      failure.checkReason === "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD";
    const kept = failure.keptVersion;
    const key = tooOld
      ? "transcoding.refusal.managedFfmpegNewBinaryTooOld"
      : "transcoding.refusal.managedFfmpegNewBinaryDidNotRun";
    const version = failure.version ?? "?";
    return kept ? t(`${key}Kept`, { version, kept }) : t(key, { version });
  }
  return transcodeExecutorRefusalMessage(
    failure.code,
    TRANSCODE_REFUSAL_KEYS[failure.code],
    { hostGlibc: failure.hostGlibc, requiredGlibc: failure.requiredGlibc },
    t,
  );
}

/**
 * Why a worker parked a job, by the worker's stable code
 * (`TranscodeWorkerParkedJob.reason`). A code this client does not know is
 * shown as sent.
 */
export const TRANSCODE_PARKED_REASON_KEYS: Readonly<Record<string, string>> = {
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

/**
 * What a transcode job's output will not carry from its source, by the
 * notice code (`TranscodeJob.notices`, from
 * `crates/scryer-application/src/transcoding/jobs/notice.rs`).
 */
export const TRANSCODE_PLAN_NOTICE_KEYS: Readonly<Record<string, string>> = {
  TRANSCODE_PLAN_LOSES_HDR10_PLUS: "transcoding.notice.losesHdr10Plus",
  TRANSCODE_PLAN_LOSES_EMBEDDED_CAPTIONS:
    "transcoding.notice.losesEmbeddedCaptions",
  TRANSCODE_PLAN_COVER_NOT_CARRIED: "transcoding.notice.coverNotCarried",
  TRANSCODE_PLAN_INTERLACED_SOURCE: "transcoding.notice.interlacedSource",
  TRANSCODE_PLAN_HDR_COLOUR_INCOMPLETE:
    "transcoding.notice.hdrColourIncomplete",
  TRANSCODE_PLAN_HDR_MASTERING_NOT_WRITTEN:
    "transcoding.notice.hdrMasteringNotWritten",
};

/** A notice's fact, as `TranscodeJobNotice.facts` carries it. */
export type TranscodePlanNoticeFact = {
  key: string;
  value?: string | null;
  values?: readonly string[] | null;
};

/** A plan notice in the viewer's language; an unknown code shown as sent. */
export function transcodePlanNoticeMessage(
  code: string,
  facts: readonly TranscodePlanNoticeFact[],
  t: Translate,
): string {
  if (!Object.hasOwn(TRANSCODE_PLAN_NOTICE_KEYS, code)) {
    return code;
  }
  const fact = (key: string) => {
    const found = facts.find((item) => item.key === key);
    return found?.value ?? found?.values?.join(", ") ?? "";
  };
  return t(TRANSCODE_PLAN_NOTICE_KEYS[code], {
    standards: fact("captionStandards"),
    fieldOrder: fact("fieldOrder"),
    missing: fact("missingColour"),
    encoder: fact("encoder"),
  });
}
