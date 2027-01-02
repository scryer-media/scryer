import type { Translate } from "@/components/root/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";
import { PUBLIC_ERROR_REASON_KEYS } from "../graphql/public-error-reason-keys.ts";
import { formatByteCount } from "./byte-size.ts";
import { knownCode } from "./known-code.ts";
import {
  TRANSCODE_JOB_REASON_KEYS,
  type TranscodeJobReasonCode,
} from "./transcode-job-reasons.ts";

/**
 * An Expert profile's ffmpeg arguments refused, by the server's reason (the
 * transcode worker's guard names them `GUARD_EXPERT_*`). Renaming a reason is
 * a change to its line here. Each key has a `Named` form that shows the
 * `argument` fact, and the spelling refusal has `As` and `NamedAs` forms that
 * also show the `accepted` fact.
 */
export const TRANSCODE_EXPERT_REFUSAL_KEYS = {
  GUARD_EXPERT_ARGUMENTS: "transcoding.refusal.expertArguments",
  GUARD_EXPERT_TEXT: "transcoding.refusal.expertText",
  GUARD_EXPERT_TOO_LONG: "transcoding.refusal.expertTooLong",
  GUARD_EXPERT_WORD: "transcoding.refusal.expertWord",
  GUARD_EXPERT_OPTION: "transcoding.refusal.expertOption",
  GUARD_EXPERT_NO_VALUE: "transcoding.refusal.expertNoValue",
  GUARD_EXPERT_SPELLING: "transcoding.refusal.expertSpelling",
  GUARD_EXPERT_FILTERS: "transcoding.refusal.expertFilters",
  GUARD_EXPERT_STREAMS: "transcoding.refusal.expertStreams",
  GUARD_EXPERT_ENCODER: "transcoding.refusal.expertEncoder",
} as const satisfies Readonly<Record<string, string>>;

/** The Expert refusal whose copy can also name the accepted spelling. */
const EXPERT_SPELLING_KEY = "transcoding.refusal.expertSpelling";

/**
 * An Expert arguments refusal in the viewer's language, naming the argument
 * at fault and, for a spelling, the accepted one, when the server sent them.
 * Null for a reason that is not an Expert arguments refusal.
 */
export function transcodeExpertRefusalMessage(
  reason: string,
  facts: { argument?: unknown; accepted?: unknown },
  t: Translate,
): string | null {
  const known = knownCode(TRANSCODE_EXPERT_REFUSAL_KEYS, reason);
  if (known === null) return null;
  const key = TRANSCODE_EXPERT_REFUSAL_KEYS[known];
  const text = (value: unknown) =>
    typeof value === "string" && value !== "" ? value : null;
  const argument = text(facts.argument);
  const accepted = key === EXPERT_SPELLING_KEY ? text(facts.accepted) : null;
  return t(`${key}${argument ? "Named" : ""}${accepted ? "As" : ""}`, {
    argument: argument ?? "",
    accepted: accepted ?? "",
  });
}

/**
 * Transcoding refusals the server names with `extensions.reason`
 * (`crates/scryer-application/src/transcode_profiles/refusal.rs`,
 * `transcoding/refusal.rs` and `transcoding/workers/refusal.rs`). Each is said
 * in the viewer's language; any other failure shows the server's sentence.
 */
export const TRANSCODE_REFUSAL_KEYS = {
  ...TRANSCODE_EXPERT_REFUSAL_KEYS,
  TRANSCODE_PROFILE_NAME_REQUIRED: "transcoding.refusal.nameRequired",
  TRANSCODE_PROFILE_NAME_TOO_LONG: "transcoding.refusal.nameTooLong",
  TRANSCODE_PROFILE_NAME_TAKEN: "transcoding.refusal.profileNameTaken",
  TRANSCODE_PROFILE_NOT_FOUND: "transcoding.refusal.profileNotFound",
  TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL:
    "transcoding.refusal.settingNotAtLevel",
  TRANSCODE_PROFILE_SETTING_REQUIRED: "transcoding.refusal.settingRequired",
  TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT:
    "transcoding.refusal.settingNotCarriedOut",
  TRANSCODE_PROFILE_SDR_ONLY_FORMAT: "transcoding.refusal.sdrOnlyFormat",
  TRANSCODE_PROFILE_QUALITY_OUT_OF_RANGE:
    "transcoding.refusal.qualityOutOfRange",
  TRANSCODE_PROFILE_AUDIO_BITRATE_NOT_OFFERED:
    "transcoding.refusal.audioBitrateNotOffered",
  TRANSCODE_PROFILE_IN_USE: "transcoding.refusal.profileInUse",
  TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_FOUND:
    "transcoding.refusal.qualityProfileNotFound",
  TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_SAVED:
    "transcoding.refusal.qualityProfileNotSaved",
  TRANSCODE_PROFILE_ORIGINAL_NOT_CHOSEN:
    "transcoding.refusal.originalNotChosen",
  TRANSCODE_PROFILE_SETTING_NOT_FOR_KIND:
    "transcoding.refusal.settingNotForKind",
  TRANSCODE_PROFILE_NOTHING_TO_ENCODE: "transcoding.refusal.nothingToEncode",
  // Filled with the permission's name by `transcodeErrorMessage`.
  TRANSCODE_PROFILE_EXPERT_NOT_PERMITTED: "transcoding.expert.needsPermission",
  TRANSCODE_JOB_SOURCE_INTERLACED: "transcoding.job.reason.sourceInterlaced",
  TRANSCODE_JOB_SOURCE_SCAN_UNKNOWN: "transcoding.job.reason.sourceScanUnknown",
  TRANSCODE_SCHEDULE_TOO_MANY_WINDOWS: "transcoding.refusal.tooManyWindows",
  TRANSCODE_SCHEDULE_WINDOW_WITHOUT_DAYS:
    "transcoding.refusal.windowWithoutDays",
  TRANSCODE_SCHEDULE_WINDOW_TIME_INVALID:
    "transcoding.refusal.windowTimeInvalid",
  TRANSCODE_WORKER_SCHEDULE_NO_WINDOWS: "transcoding.workerSchedule.noWindows",
  TRANSCODE_WORKER_SCHEDULE_WINDOWS_NOT_TAKEN:
    "transcoding.refusal.workerScheduleWindowsNotTaken",
  TRANSCODE_WORKER_NAME_REQUIRED: "transcoding.refusal.nameRequired",
  TRANSCODE_WORKER_NAME_TOO_LONG: "transcoding.refusal.nameTooLong",
  TRANSCODE_WORKER_NAME_TAKEN: "transcoding.refusal.workerNameTaken",
  TRANSCODE_WORKER_NAME_RESERVED: "transcoding.refusal.workerNameReserved",
  TRANSCODE_WORKER_STARTED_BY_SCRYER:
    "transcoding.refusal.workerStartedByScryer",
  TRANSCODE_WORKER_NOT_FOUND: "transcoding.refusal.workerNotFound",
  // Deciding on a waiting worker (`transcoding/workers/pairing.rs`). The
  // other pairing reasons answer the waiting worker itself, never the web.
  TRANSCODE_PAIRING_NOT_FOUND: "transcoding.refusal.pairingNotFound",
  TRANSCODE_PAIRING_ALREADY_REGISTERED:
    "transcoding.refusal.pairingAlreadyRegistered",
  TRANSCODE_PAIRING_DISABLED: "transcoding.refusal.pairingDisabled",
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
  TRANSCODE_JOB_SOURCE_UNREADABLE: "transcoding.job.reason.sourceUnreadable",
  TRANSCODE_JOB_SOURCE_NOT_ANALYZED: "transcoding.job.reason.sourceNotAnalyzed",
  TRANSCODE_JOB_SOURCE_ANALYSIS_FAILED:
    "transcoding.job.reason.sourceAnalysisFailed",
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
  TRANSCODE_SSH_HOST_WORKER_PATH_REQUIRED:
    "transcoding.refusal.sshHostWorkerPathRequired",
  TRANSCODE_SSH_HOST_WORKER_PATH_INVALID:
    "transcoding.refusal.sshHostWorkerPathInvalid",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_REQUIRED:
    "transcoding.refusal.sshHostScratchDirRequired",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID:
    "transcoding.refusal.sshHostScratchDirInvalid",
  // Connecting to an SSH host (`ssh_hosts/refusal.rs`).
  TRANSCODE_SSH_HOST_PROXY_UNUSABLE: "transcoding.refusal.sshHostProxyUnusable",
  TRANSCODE_SSH_HOST_HOST_KEY_MISMATCH:
    "transcoding.refusal.sshHostKeyMismatch",
  TRANSCODE_SSH_HOST_CONNECT_FAILED: "transcoding.refusal.sshHostConnectFailed",
  TRANSCODE_SSH_HOST_AUTH_FAILED: "transcoding.refusal.sshHostAuthFailed",
  TRANSCODE_SSH_HOST_EXEC_REFUSED: "transcoding.refusal.sshHostExecRefused",
  TRANSCODE_SSH_HOST_CHANNEL_CLOSED: "transcoding.refusal.sshHostChannelClosed",
  TRANSCODE_SSH_HOST_CONNECTION_LOST:
    "transcoding.refusal.sshHostConnectionLost",
  TRANSCODE_SSH_HOST_SCRATCH_DIR_UNSAFE:
    "transcoding.refusal.sshHostScratchDirUnsafe",
  // Serving a worker Scryer started (`transcoding/started_workers.rs`).
  TRANSCODE_STARTED_WORKER_LINK_DOWN:
    "transcoding.refusal.startedWorkerLinkDown",
  TRANSCODE_STARTED_WORKER_REVOKED: "transcoding.refusal.startedWorkerRevoked",
  TRANSCODE_STARTED_WORKER_KEY_MISMATCH:
    "transcoding.refusal.startedWorkerKeyMismatch",
  TRANSCODE_STARTED_WORKER_PROTOCOL_MISMATCH:
    "transcoding.refusal.startedWorkerProtocolMismatch",
  TRANSCODE_STARTED_WORKER_HANDSHAKE_FAILED:
    "transcoding.refusal.startedWorkerHandshakeFailed",
  TRANSCODE_STARTED_WORKER_LINK_TIMEOUT:
    "transcoding.refusal.startedWorkerLinkTimeout",
  TRANSCODE_STARTED_WORKER_NOT_FOUND:
    "transcoding.refusal.startedWorkerNotFound",
  // Starting an SSH host's worker (`transcoding/ssh_workers.rs`).
  TRANSCODE_SSH_WORKER_STREAMS_MISSING:
    "transcoding.refusal.sshWorkerStreamsMissing",
  TRANSCODE_SSH_WORKER_NOT_FOUND: "transcoding.refusal.sshWorkerNotFound",
  TRANSCODE_SSH_WORKER_NOT_EXECUTABLE:
    "transcoding.refusal.sshWorkerNotExecutable",
  TRANSCODE_SSH_WORKER_USAGE: "transcoding.refusal.sshWorkerUsage",
  TRANSCODE_SSH_WORKER_STATE_UNUSABLE:
    "transcoding.refusal.sshWorkerStateUnusable",
  TRANSCODE_SSH_WORKER_SCRATCH_UNUSABLE:
    "transcoding.refusal.sshWorkerScratchUnusable",
  TRANSCODE_SSH_WORKER_SCRATCH_LOCKED:
    "transcoding.refusal.sshWorkerScratchLocked",
  TRANSCODE_SSH_WORKER_NOT_ENROLLED: "transcoding.refusal.sshWorkerNotEnrolled",
  TRANSCODE_SSH_WORKER_REFUSED: "transcoding.refusal.sshWorkerRefused",
  TRANSCODE_SSH_WORKER_CORE_NOT_TRUSTED:
    "transcoding.refusal.sshWorkerCoreNotTrusted",
  TRANSCODE_SSH_WORKER_STREAM_NOT_CLEAN:
    "transcoding.refusal.sshWorkerStreamNotClean",
  TRANSCODE_SSH_WORKER_FAILED: "transcoding.refusal.sshWorkerFailed",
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
  TRANSCODE_LOCAL_FFMPEG_REMOVE_FAILED:
    "transcoding.refusal.managedFfmpegRemoveFailed",
  TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED:
    "transcoding.refusal.managedFfmpegNewBinaryDidNotRun",
  TRANSCODE_LOCAL_FFMPEG_VERIFICATION_NOT_COMPILED:
    "transcoding.refusal.managedFfmpegVerificationNotCompiled",
  // Restarting Scryer's own worker (`transcoding/local_worker.rs`).
  TRANSCODE_LOCAL_WORKER_SWITCHED_OFF:
    "transcoding.refusal.localWorkerSwitchedOff",
  TRANSCODE_LOCAL_WORKER_NO_SCRATCH: "transcoding.refusal.localWorkerNoScratch",
  // The managed transcode worker (`transcoding/local_ffmpeg/refusal.rs`).
  TRANSCODE_MANAGED_WORKER_NOT_INSTALLED:
    "transcoding.refusal.managedWorkerNotInstalled",
  TRANSCODE_MANAGED_WORKER_PLATFORM_UNSUPPORTED:
    "transcoding.managedWorker.unavailable",
  TRANSCODE_MANAGED_WORKER_INSTALL_IN_PROGRESS:
    "transcoding.refusal.managedWorkerInstallInProgress",
  TRANSCODE_MANAGED_WORKER_ALREADY_INSTALLED:
    "transcoding.refusal.managedWorkerAlreadyInstalled",
  TRANSCODE_MANAGED_WORKER_NO_UPDATE:
    "transcoding.refusal.managedWorkerNoUpdate",
  TRANSCODE_MANAGED_WORKER_RELEASE_UNREACHABLE:
    "transcoding.refusal.managedWorkerReleaseUnreachable",
  TRANSCODE_MANAGED_WORKER_RELEASE_SIGNATURE_INVALID:
    "transcoding.refusal.managedWorkerSignatureInvalid",
  TRANSCODE_MANAGED_WORKER_RELEASE_MANIFEST_INVALID:
    "transcoding.refusal.managedWorkerManifestInvalid",
  TRANSCODE_MANAGED_WORKER_ARCHIVE_MISMATCH:
    "transcoding.refusal.managedWorkerArchiveMismatch",
  TRANSCODE_MANAGED_WORKER_ARCHIVE_UNSAFE:
    "transcoding.refusal.managedWorkerArchiveUnsafe",
  TRANSCODE_MANAGED_WORKER_BINARY_MISMATCH:
    "transcoding.refusal.managedWorkerBinaryMismatch",
  TRANSCODE_MANAGED_WORKER_INSTALL_WRITE_FAILED:
    "transcoding.refusal.managedWorkerWriteFailed",
  TRANSCODE_MANAGED_WORKER_VERIFICATION_NOT_COMPILED:
    "transcoding.refusal.managedWorkerVerificationNotCompiled",
  TRANSCODE_MANAGED_WORKER_GLIBC_TOO_OLD:
    "transcoding.refusal.managedWorkerGlibcTooOld",
  TRANSCODE_MANAGED_WORKER_INSTALL_FAILED:
    "transcoding.refusal.managedWorkerInstallFailed",
  TRANSCODE_MANAGED_WORKER_REMOVE_FAILED:
    "transcoding.refusal.managedWorkerRemoveFailed",
  TRANSCODE_MANAGED_WORKER_NEW_BINARY_CHECK_FAILED:
    "transcoding.refusal.managedWorkerNewBinaryDidNotRun",
  TRANSCODE_TEST_NOTHING_TO_TEST: "transcoding.refusal.testNothingToTest",
  TRANSCODE_TEST_MACHINE_NOT_FOUND: "transcoding.refusal.testMachineNotFound",
  TRANSCODE_TEST_MACHINE_NOT_CONNECTED:
    "transcoding.refusal.testMachineNotConnected",
  TRANSCODE_TEST_MACHINE_TOO_OLD: "transcoding.refusal.testMachineTooOld",
  TRANSCODE_TEST_MACHINE_BUSY: "transcoding.refusal.testMachineBusy",
  TRANSCODE_TEST_MACHINE_TESTING: "transcoding.refusal.testMachineTesting",
  TRANSCODE_TEST_CONNECTION_LOST: "transcoding.refusal.testConnectionLost",
  TRANSCODE_TEST_NO_ANSWER: "transcoding.refusal.testNoAnswer",
  TRANSCODE_TEST_MACHINE_UNABLE: "transcoding.refusal.testMachineUnable",
  TRANSCODE_TEST_TIMED_OUT: "transcoding.refusal.testTimedOut",
  TRANSCODE_TEST_CANCELLED: "jobs.status.cancelled",
  TRANSCODE_TEST_NO_VIDEO_ENCODE: "transcoding.refusal.testNoVideoEncode",
  TRANSCODE_TEST_SOURCE_NOT_PLAYABLE:
    "transcoding.refusal.testSourceNotPlayable",
  TRANSCODE_TEST_SOURCE_DOLBY_VISION:
    "transcoding.refusal.testSourceDolbyVision",
  TRANSCODE_TEST_START_OUT_OF_RANGE: "transcoding.refusal.testStartOutOfRange",
  TRANSCODE_TEST_MACHINE_CANNOT_ENCODE:
    "transcoding.refusal.testMachineCannotEncode",
  TRANSCODE_TEST_SOURCE_CHANGED: "transcoding.refusal.testSourceChanged",
} as const satisfies Readonly<Record<string, string>>;

/** A transcoding refusal reason this client knows. */
export type TranscodeRefusalReason = keyof typeof TRANSCODE_REFUSAL_KEYS;

/** The host turned transcoding off with `SCRYER_DISABLE_TRANSCODING`. */
export const TRANSCODE_DISABLED_BY_ENVIRONMENT =
  "TRANSCODE_DISABLED_BY_ENVIRONMENT" satisfies TranscodeRefusalReason;

/** An arguments test stopped on request: there is no verdict to show. */
export const TRANSCODE_TEST_CANCELLED =
  "TRANSCODE_TEST_CANCELLED" satisfies TranscodeRefusalReason;

/** The sentence for a refusal reason sent alone; null for an unknown one. */
export function transcodeRefusalReasonMessage(
  code: string | null | undefined,
  t: Translate,
): string | null {
  const reason = knownCode(TRANSCODE_REFUSAL_KEYS, code);
  return reason === null ? null : t(TRANSCODE_REFUSAL_KEYS[reason]);
}

/** Storage mapping refusals whose copy names the mapping and its side. */
const MAPPING_PATH_REASONS = new Set<TranscodeRefusalReason>([
  "TRANSCODE_STORAGE_MAPPING_PATH_REQUIRED",
  "TRANSCODE_STORAGE_MAPPING_PATH_TOO_LONG",
  "TRANSCODE_STORAGE_MAPPING_PATH_NOT_ABSOLUTE",
  "TRANSCODE_STORAGE_MAPPING_PATH_INVALID",
]);

/** The label of each side a storage mapping refusal names. */
const MAPPING_SIDE_KEYS = {
  scryer: "transcoding.mappings.scryerPath",
  host: "transcoding.mappings.hostPath",
} as const satisfies Readonly<Record<string, string>>;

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
export const TRANSCODE_FIELD_LABEL_KEYS = {
  name: "label.name",
  kind: "transcoding.field.output",
  level: "transcoding.field.level",
  "video.format": "transcoding.field.format",
  "video.resolution": "transcoding.field.resolution",
  "video.qualityPreset": "transcoding.field.quality",
  "video.qualityScale": "transcoding.field.qualityScale",
  "video.hdr": "transcoding.field.hdr",
  "video.bitDepth": "transcoding.field.bitDepth",
  "video.effort": "transcoding.field.effort",
  "video.hardware": "transcoding.field.hardware",
  "video.byContent": "transcoding.field.byContent",
  "audio.format": "transcoding.field.format",
  "audio.qualityPreset": "transcoding.field.quality",
  "audio.bitratePerChannelKbps": "transcoding.field.bitratePerChannel",
  "audio.channels": "transcoding.field.channels",
  "audio.lossless": "transcoding.field.lossless",
  "audio.languages": "transcoding.field.languages",
  video: "transcoding.profile.video",
  audio: "transcoding.profile.audio",
  expert: "transcoding.level.EXPERT",
  "expert.videoArguments": "transcoding.expert.videoArguments",
  "expert.audioArguments": "transcoding.expert.audioArguments",
} as const satisfies Readonly<Record<string, string>>;

/** Reasons whose copy names the setting from the `field` fact. */
const FIELD_REASONS = new Set<TranscodeRefusalReason>([
  "TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL",
  "TRANSCODE_PROFILE_SETTING_REQUIRED",
  "TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT",
  "TRANSCODE_PROFILE_SETTING_NOT_FOR_KIND",
]);

/** Reasons whose copy names the schedule window from the `windowIndex` fact. */
const WINDOW_REASONS = new Set<TranscodeRefusalReason>([
  "TRANSCODE_SCHEDULE_WINDOW_WITHOUT_DAYS",
  "TRANSCODE_SCHEDULE_WINDOW_TIME_INVALID",
]);

/** The reason and facts of the first transcoding refusal in an error. */
function transcodeRefusal(
  error: unknown,
): { reason: TranscodeRefusalReason; facts: Record<string, unknown> } | null {
  const sent =
    graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") ??
    graphQlErrorExtension(error, "NOT_FOUND", "reason") ??
    graphQlErrorExtension(error, "UNAUTHORIZED", "reason");
  const reason = knownCode(TRANSCODE_REFUSAL_KEYS, sent);
  if (reason === null) return null;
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
  const known = knownCode(TRANSCODE_FIELD_LABEL_KEYS, path);
  return known === null ? path : t(TRANSCODE_FIELD_LABEL_KEYS[known]);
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
  const expert = transcodeExpertRefusalMessage(
    refusal.reason,
    refusal.facts,
    t,
  );
  if (expert !== null) return expert;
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
  if (refusal.reason === "TRANSCODE_PROFILE_EXPERT_NOT_PERMITTED") {
    return t(key, { permission: t("permissions.MANAGE_SYSTEM_SETTINGS") });
  }
  if (refusal.reason === "TRANSCODE_TEST_SOURCE_NOT_PLAYABLE") {
    return t(key, { codec: String(refusal.facts.codec ?? "?") });
  }
  if (refusal.reason === "TRANSCODE_TEST_SOURCE_DOLBY_VISION") {
    return t(key, { profile: String(refusal.facts.profile ?? "?") });
  }
  if (refusal.reason === "TRANSCODE_TEST_START_OUT_OF_RANGE") {
    return t(key, { seconds: Number(refusal.facts.durationSeconds) || 0 });
  }
  if (refusal.reason === "TRANSCODE_SCHEDULE_TOO_MANY_WINDOWS") {
    return t(key, { max: Number(maxWindows) || 28 });
  }
  if (refusal.reason === "TRANSCODE_WORKER_LIMIT_REACHED") {
    return t(key, { max: Number(maxWorkers) || 256 });
  }
  const fromFacts = transcodeJobReasonMessage(
    refusal.reason,
    Object.entries(refusal.facts).map(([factKey, value]) => ({
      key: factKey,
      value: value === null || value === undefined ? null : String(value),
    })),
    t,
    (value) => value,
  );
  if (fromFacts !== null) return fromFacts;
  return transcodeExecutorRefusalMessage(refusal.reason, key, refusal.facts, t);
}

/** Copy for the storage mapping and SSH host refusals, filled from their facts. */
function transcodeExecutorRefusalMessage(
  reason: TranscodeRefusalReason,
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
    maxThreads,
    hostGlibc,
    requiredGlibc,
  } = facts;
  if (MAPPING_PATH_REASONS.has(reason)) {
    const sideNamed = knownCode(
      MAPPING_SIDE_KEYS,
      typeof side === "string" ? side : null,
    );
    const sideKey = sideNamed === null ? null : MAPPING_SIDE_KEYS[sideNamed];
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
    reason === "TRANSCODE_SSH_HOST_WORKER_PATH_INVALID" ||
    reason === "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID"
  ) {
    return t(key, {
      max: numberFact(
        maxPathChars,
        reason === "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID" ? 4096 : 1024,
      ),
    });
  }
  if (
    reason === "TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD" ||
    reason === "TRANSCODE_MANAGED_WORKER_GLIBC_TOO_OLD"
  ) {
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
 * Health problems a worker reports, by stable code
 * (`crates/scryer-application/src/transcoding/workers/check_in.rs`). A code
 * this client does not know is shown as sent.
 */
export const TRANSCODE_WORKER_HEALTH_KEYS = {
  WORKER_CLOCK_SKEW: "transcoding.health.clockSkew",
  WORKER_FFMPEG_MISSING: "transcoding.health.ffmpegMissing",
  WORKER_HARDWARE_ONLY_WITHOUT_HARDWARE:
    "transcoding.health.hardwareOnlyWithoutHardwareEncoder",
  WORKER_NO_USABLE_ENCODER: "transcoding.health.noUsableEncoder",
  WORKER_PAUSED: "transcoding.health.paused",
  WORKER_PROBING: "transcoding.health.probing",
  WORKER_SCRATCH_BELOW_FLOOR: "transcoding.health.scratchBelowFloor",
  WORKER_SCRATCH_GROUP_WRITABLE: "transcoding.health.scratchGroupWritable",
  WORKER_SCRATCH_NOT_WRITABLE: "transcoding.health.scratchNotWritable",
  WORKER_SOURCE_GUARD_UNAVAILABLE: "transcoding.health.sourceGuardUnavailable",
} as const satisfies Readonly<Record<string, string>>;

/**
 * Problems Scryer judges from a worker's check-in, by stable code
 * (`crates/scryer-application/src/transcoding/workers/check_in.rs`). Each
 * carries its facts in fields; the variant is chosen by which facts are
 * present.
 */
export const TRANSCODE_WORKER_PROBLEM_KEYS = {
  WORKER_FFMPEG_TOO_OLD: {
    withRelease: "transcoding.health.ffmpegTooOld",
    withoutRelease: "transcoding.health.ffmpegReleaseUnknown",
  },
} as const satisfies Readonly<
  Record<string, { withRelease: string; withoutRelease: string }>
>;

export function transcodeWorkerProblemMessage(
  problem: {
    code: string;
    ffmpegRelease: string | null;
    minimumFfmpegRelease: string;
  },
  t: Translate,
): string {
  const known = knownCode(TRANSCODE_WORKER_PROBLEM_KEYS, problem.code);
  if (known === null) return transcodeWorkerHealthMessage(problem.code, t);
  const keys = TRANSCODE_WORKER_PROBLEM_KEYS[known];
  return problem.ffmpegRelease
    ? t(keys.withRelease, {
        release: problem.ffmpegRelease,
        minimum: problem.minimumFfmpegRelease,
      })
    : t(keys.withoutRelease, { minimum: problem.minimumFfmpegRelease });
}

/** How Scryer's own worker last ended, by `TRANSCODE_LOCAL_WORKER_EXIT_*` code. */
export const TRANSCODE_LOCAL_WORKER_EXIT_KEYS = {
  TRANSCODE_LOCAL_WORKER_EXIT_ENDED: "transcoding.localWorker.exit.ended",
  TRANSCODE_LOCAL_WORKER_EXIT_USAGE: "transcoding.localWorker.exit.usage",
  TRANSCODE_LOCAL_WORKER_EXIT_STATE_UNUSABLE:
    "transcoding.localWorker.exit.stateUnusable",
  TRANSCODE_LOCAL_WORKER_EXIT_SCRATCH_UNUSABLE:
    "transcoding.localWorker.exit.scratchUnusable",
  TRANSCODE_LOCAL_WORKER_EXIT_SCRATCH_LOCKED:
    "transcoding.localWorker.exit.scratchLocked",
  TRANSCODE_LOCAL_WORKER_EXIT_NOT_ENROLLED:
    "transcoding.localWorker.exit.notEnrolled",
  TRANSCODE_LOCAL_WORKER_EXIT_REFUSED: "transcoding.localWorker.exit.refused",
  TRANSCODE_LOCAL_WORKER_EXIT_CORE_NOT_TRUSTED:
    "transcoding.localWorker.exit.coreNotTrusted",
  TRANSCODE_LOCAL_WORKER_EXIT_FAILED: "transcoding.localWorker.exit.failed",
  TRANSCODE_LOCAL_WORKER_EXIT_KILLED: "transcoding.localWorker.exit.killed",
  TRANSCODE_LOCAL_WORKER_EXIT_LINK_TIMEOUT:
    "transcoding.localWorker.exit.linkTimeout",
  TRANSCODE_LOCAL_WORKER_EXIT_START_FAILED:
    "transcoding.localWorker.exit.startFailed",
} as const satisfies Readonly<Record<string, string>>;

/** How Scryer's own worker last ended, in words; an unknown code as itself. */
export function transcodeLocalWorkerExitMessage(
  code: string,
  t: Translate,
): string {
  const known = knownCode(TRANSCODE_LOCAL_WORKER_EXIT_KEYS, code);
  return known === null ? code : t(TRANSCODE_LOCAL_WORKER_EXIT_KEYS[known]);
}

/** The local worker's clean end: its link closed. */
const LOCAL_WORKER_ENDED: keyof typeof TRANSCODE_LOCAL_WORKER_EXIT_KEYS =
  "TRANSCODE_LOCAL_WORKER_EXIT_ENDED";

/** Whether Scryer's own worker last ended without a fault. */
export function transcodeLocalWorkerEndedCleanly(code: string): boolean {
  return code === LOCAL_WORKER_ENDED;
}

export function transcodeWorkerHealthMessage(
  code: string,
  t: Translate,
): string {
  const known = knownCode(TRANSCODE_WORKER_HEALTH_KEYS, code);
  return known === null ? code : t(TRANSCODE_WORKER_HEALTH_KEYS[known]);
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
  return transcodeRefusalReasonMessage(code, t) ?? code;
}

/** The checks of a new binary whose failure has a sentence of its own. */
type NewBinaryCheckReason =
  | "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD"
  | "TRANSCODE_LOCAL_FFMPEG_OUTDATED"
  | "TRANSCODE_MANAGED_WORKER_NEW_BINARY_WRONG_VERSION";
/** The checks that found the new ffmpeg older than Scryer needs. */
const FFMPEG_TOO_OLD: Readonly<Partial<Record<string, true>>> = {
  TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD: true,
  TRANSCODE_LOCAL_FFMPEG_OUTDATED: true,
} satisfies Partial<Record<NewBinaryCheckReason, true>>;
const WORKER_WRONG_VERSION: NewBinaryCheckReason =
  "TRANSCODE_MANAGED_WORKER_NEW_BINARY_WRONG_VERSION";

/**
 * Why the last install or update of Scryer's ffmpeg or transcode worker failed, from the stored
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
  const code = knownCode(TRANSCODE_REFUSAL_KEYS, failure.code);
  if (code === null) return failure.message;
  if (code === "TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED") {
    // A check that ran and found the build too old reads differently from
    // one that did not run; any other reason reads as the one that did not.
    const tooOld =
      failure.checkReason !== null &&
      Object.hasOwn(FFMPEG_TOO_OLD, failure.checkReason);
    const kept = failure.keptVersion;
    const key = tooOld
      ? "transcoding.refusal.managedFfmpegNewBinaryTooOld"
      : "transcoding.refusal.managedFfmpegNewBinaryDidNotRun";
    const version = failure.version ?? "?";
    return kept ? t(`${key}Kept`, { version, kept }) : t(key, { version });
  }
  if (code === "TRANSCODE_MANAGED_WORKER_NEW_BINARY_CHECK_FAILED") {
    // A worker that ran and named another release reads differently from
    // one that did not run; any other reason reads as the one that did not.
    const key =
      failure.checkReason === WORKER_WRONG_VERSION
        ? "transcoding.refusal.managedWorkerNewBinaryWrongVersion"
        : "transcoding.refusal.managedWorkerNewBinaryDidNotRun";
    const version = failure.version ?? "?";
    const kept = failure.keptVersion;
    return kept ? t(`${key}Kept`, { version, kept }) : t(key, { version });
  }
  return transcodeExecutorRefusalMessage(
    code,
    TRANSCODE_REFUSAL_KEYS[code],
    { hostGlibc: failure.hostGlibc, requiredGlibc: failure.requiredGlibc },
    t,
  );
}

/**
 * Why the installed managed worker is not started, by its stable code
 * (`TranscodeManagedWorker.heldReason`). A code this client does not know
 * reads as the outdated one: the worker is not started either way.
 */
export const TRANSCODE_MANAGED_WORKER_HELD_KEYS = {
  TRANSCODE_MANAGED_WORKER_OUTDATED: "transcoding.managedWorker.outdated",
} as const satisfies Readonly<Record<string, string>>;

/**
 * What the installed managed ffmpeg does not do, by its stable code
 * (`TranscodeManagedFfmpeg.heldReason`). A code this client does not know
 * reads as the outdated one: an update is offered either way.
 */
export const TRANSCODE_MANAGED_FFMPEG_HELD_KEYS = {
  TRANSCODE_LOCAL_FFMPEG_OUTDATED: "transcoding.managedFfmpeg.outdated",
} as const satisfies Readonly<Record<string, string>>;

/** The sentence for a managed ffmpeg too old for disc and menu work. */
export function transcodeManagedFfmpegHeldMessage(
  state: {
    heldReason: string | null;
    installedVersion: string | null;
    defaultVersion: string;
    updateVersion: string | null;
  },
  t: Translate,
): string {
  const held =
    knownCode(TRANSCODE_MANAGED_FFMPEG_HELD_KEYS, state.heldReason) ??
    "TRANSCODE_LOCAL_FFMPEG_OUTDATED";
  return t(TRANSCODE_MANAGED_FFMPEG_HELD_KEYS[held], {
    installed: state.installedVersion ?? "?",
    required: state.updateVersion ?? state.defaultVersion,
  });
}

/** The sentence for a managed worker Scryer does not start. */
export function transcodeManagedWorkerHeldMessage(
  state: {
    heldReason: string | null;
    installedVersion: string | null;
    defaultVersion: string;
  },
  t: Translate,
): string {
  const held =
    knownCode(TRANSCODE_MANAGED_WORKER_HELD_KEYS, state.heldReason) ??
    "TRANSCODE_MANAGED_WORKER_OUTDATED";
  return t(TRANSCODE_MANAGED_WORKER_HELD_KEYS[held], {
    installed: state.installedVersion ?? "?",
    required: state.defaultVersion,
  });
}

/**
 * Why a worker parked a job, by the worker's stable code
 * (`TranscodeWorkerParkedJob.reason`). A code this client does not know is
 * shown as sent.
 */
export const TRANSCODE_PARKED_REASON_KEYS = {
  WORKER_PANIC_LOOP: "transcoding.workers.parkedReason.panicLoop",
  WORKER_CRASH_LOOP: "transcoding.workers.parkedReason.crashLoop",
  UNKNOWN: "transcoding.workers.parkedReason.unknown",
} as const satisfies Readonly<Record<string, string>>;

export function transcodeParkedReasonMessage(
  code: string,
  t: Translate,
): string {
  const known = knownCode(TRANSCODE_PARKED_REASON_KEYS, code);
  return known === null ? code : t(TRANSCODE_PARKED_REASON_KEYS[known]);
}

/**
 * What a transcode job's output will not carry from its source, by the
 * notice code (`TranscodeJob.notices`, from
 * `crates/scryer-application/src/transcoding/jobs/notice.rs`).
 */
export const TRANSCODE_PLAN_NOTICE_KEYS = {
  TRANSCODE_PLAN_LOSES_HDR10_PLUS: "transcoding.notice.losesHdr10Plus",
  TRANSCODE_PLAN_LOSES_EMBEDDED_CAPTIONS:
    "transcoding.notice.losesEmbeddedCaptions",
  TRANSCODE_PLAN_COVER_NOT_CARRIED: "transcoding.notice.coverNotCarried",
  TRANSCODE_PLAN_SCAN_UNDECIDED: "transcoding.notice.scanUndecided",
  TRANSCODE_PLAN_CHROMA_SUBSAMPLED_TO_420:
    "transcoding.notice.chromaSubsampledTo420",
  TRANSCODE_PLAN_OBJECT_AUDIO_COPIED: "transcoding.notice.objectAudioCopied",
  TRANSCODE_PLAN_HDR_COLOUR_INCOMPLETE:
    "transcoding.notice.hdrColourIncomplete",
  TRANSCODE_PLAN_HDR_MASTERING_NOT_WRITTEN:
    "transcoding.notice.hdrMasteringNotWritten",
} as const satisfies Readonly<Record<string, string>>;

/** The product names of the object audio formats a notice names. */
const OBJECT_AUDIO_NAMES = {
  dolby_atmos: "Dolby Atmos",
  dts_x: "DTS:X",
} as const satisfies Readonly<Record<string, string>>;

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
  const notice = knownCode(TRANSCODE_PLAN_NOTICE_KEYS, code);
  if (notice === null) return code;
  const fact = (key: string) => {
    const found = facts.find((item) => item.key === key);
    return found?.value ?? found?.values?.join(", ") ?? "";
  };
  // With the pictures the analysis read, the scan notice counts them.
  const key =
    notice === "TRANSCODE_PLAN_SCAN_UNDECIDED" && fact("pictures") !== ""
      ? "transcoding.notice.scanUndecidedCounted"
      : TRANSCODE_PLAN_NOTICE_KEYS[notice];
  const objectAudio = fact("objectAudio");
  const objectAudioKnown = knownCode(OBJECT_AUDIO_NAMES, objectAudio);
  return t(key, {
    chroma: fact("chromaSubsampling") || "?",
    objectAudio: objectAudioKnown
      ? OBJECT_AUDIO_NAMES[objectAudioKnown]
      : objectAudio || "?",
    stream: fact("stream"),
    pictures: fact("pictures"),
    progressive: fact("progressivePictures"),
    interlaced: fact("interlacedPictures"),
    standards: fact("captionStandards"),
    missing: fact("missingColour"),
    encoder: fact("encoder"),
  });
}

/**
 * What kept a source file from being read, by the `sourceCause` fact
 * (`crates/scryer-application/src/media/unreadable.rs`).
 */
const SOURCE_CAUSE_KEYS = {
  DISK_PATH_MISSING: "transcoding.job.sourceCause.missing",
  DISK_PATH_UNREACHABLE: "transcoding.job.sourceCause.unreachable",
  DISK_TIMED_OUT: "transcoding.job.sourceCause.timedOut",
  DISK_PERMISSION_DENIED: "transcoding.job.sourceCause.permissionDenied",
  MEDIA_PROBE_IO_FAILED: "transcoding.job.sourceCause.io",
  MEDIA_READERS_BUSY: "transcoding.job.sourceCause.readersBusy",
  MEDIA_SOURCE_CHANGED_DURING_INSPECTION:
    "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION",
} as const satisfies Readonly<Record<string, string>>;

/** A transcode job's reason fact, as `TranscodeJob.reasonFacts` carries it. */
export type TranscodeJobReasonFact = TranscodePlanNoticeFact;

/** How a field order the server names reads; `interlaced` names none. */
const FIELD_ORDER_KEYS = {
  top_first: "transcoding.job.fieldOrder.topFirst",
  bottom_first: "transcoding.job.fieldOrder.bottomFirst",
} as const satisfies Readonly<Record<string, string>>;

/**
 * The checks of a joined file against its source, by the `check` fact of
 * `TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH`.
 */
const OUTPUT_CHECK_KEYS = {
  tracks: "transcoding.job.outputCheck.tracks",
  start: "transcoding.job.outputCheck.start",
  end: "transcoding.job.outputCheck.end",
  packets: "transcoding.job.outputCheck.packets",
  segments: "transcoding.job.outputCheck.segments",
  content: "transcoding.job.outputCheck.content",
  turn: "transcoding.job.outputCheck.turn",
} as const satisfies Readonly<Record<string, string>>;

/** The checks whose sentence names the source stream. */
const OUTPUT_CHECKS_OF_A_STREAM: ReadonlySet<keyof typeof OUTPUT_CHECK_KEYS> =
  new Set<keyof typeof OUTPUT_CHECK_KEYS>([
    "start",
    "end",
    "packets",
    "content",
  ]);

/**
 * The join's own reason codes, by the `joinReason` fact of a failed
 * assembly or disc append.
 */
export const TRANSCODE_JOIN_REASON_KEYS = {
  TRANSCODE_JOIN_INPUT_UNREADABLE: "transcoding.join.reason.inputUnreadable",
  TRANSCODE_JOIN_OUTPUT_UNWRITABLE: "transcoding.join.reason.outputUnwritable",
  TRANSCODE_JOIN_NOT_MATROSKA: "transcoding.join.reason.notMatroska",
  TRANSCODE_JOIN_MALFORMED: "transcoding.join.reason.malformed",
  TRANSCODE_JOIN_TRUNCATED: "transcoding.join.reason.truncated",
  TRANSCODE_JOIN_ELEMENT_TOO_LARGE: "transcoding.join.reason.elementTooLarge",
  TRANSCODE_JOIN_JOB_OUT_OF_BOUNDS: "transcoding.join.reason.jobOutOfBounds",
  TRANSCODE_JOIN_TIMESTAMP_SCALE_MISMATCH:
    "transcoding.join.reason.timestampScaleMismatch",
  TRANSCODE_JOIN_TIMESTAMP_OUT_OF_RANGE:
    "transcoding.join.reason.timestampOutOfRange",
  TRANSCODE_JOIN_UNKNOWN_TRACK: "transcoding.join.reason.unknownTrack",
  TRANSCODE_JOIN_SEGMENT_NOT_VIDEO_ONLY:
    "transcoding.join.reason.segmentNotVideoOnly",
  TRANSCODE_JOIN_SEGMENT_TRACK_MISMATCH:
    "transcoding.join.reason.segmentTrackMismatch",
  TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH:
    "transcoding.join.reason.segmentTurnMismatch",
  TRANSCODE_JOIN_SEGMENT_EMPTY: "transcoding.join.reason.segmentEmpty",
  TRANSCODE_JOIN_SEGMENT_NOT_KEY_START:
    "transcoding.join.reason.segmentNotKeyStart",
  TRANSCODE_JOIN_SEGMENT_OVERLAP: "transcoding.join.reason.segmentOverlap",
  TRANSCODE_JOIN_SEGMENT_GAP: "transcoding.join.reason.segmentGap",
  TRANSCODE_JOIN_SEGMENT_TOO_LONG: "transcoding.join.reason.segmentTooLong",
  TRANSCODE_JOIN_SIDE_LAYOUT_MISMATCH:
    "transcoding.join.reason.sideLayoutMismatch",
  TRANSCODE_JOIN_LEDGER_MISMATCH: "transcoding.join.reason.ledgerMismatch",
  TRANSCODE_JOIN_SIDE_RESUME_MISMATCH:
    "transcoding.join.reason.sideResumeMismatch",
  TRANSCODE_JOIN_SIDE_RESUME_NOT_KEY:
    "transcoding.join.reason.sideResumeNotKey",
  TRANSCODE_JOIN_SIDE_OVERLAP: "transcoding.join.reason.sideOverlap",
  TRANSCODE_JOIN_SIDE_PIECE_SHORT: "transcoding.join.reason.sidePieceShort",
  TRANSCODE_JOIN_METADATA_ATTACHMENTS_MISSING:
    "transcoding.join.reason.metadataAttachmentsMissing",
  TRANSCODE_JOIN_APPEND_PLAN_INVALID:
    "transcoding.join.reason.appendPlanInvalid",
  TRANSCODE_JOIN_APPEND_TRACK_MISMATCH:
    "transcoding.join.reason.appendTrackMismatch",
  TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED:
    "transcoding.join.reason.appendSeamCheckFailed",
  TRANSCODE_JOIN_APPEND_DURATION_MISMATCH:
    "transcoding.join.reason.appendDurationMismatch",
  TRANSCODE_JOIN_APPEND_FRAMES_MISSING:
    "transcoding.join.reason.appendFramesMissing",
  TRANSCODE_JOIN_APPEND_NOT_MONOTONIC:
    "transcoding.join.reason.appendNotMonotonic",
  TRANSCODE_JOIN_APPEND_RECORD_MISMATCH:
    "transcoding.join.reason.appendRecordMismatch",
  TRANSCODE_JOIN_APPEND_RECORD_IO: "transcoding.join.reason.appendRecordIo",
  TRANSCODE_JOIN_APPEND_OUTPUT_SHORT:
    "transcoding.join.reason.appendOutputShort",
  TRANSCODE_JOIN_APPEND_INCOMPLETE: "transcoding.join.reason.appendIncomplete",
  TRANSCODE_JOIN_APPEND_DV_LAYER_MISMATCH:
    "transcoding.join.reason.appendDvLayerMismatch",
  TRANSCODE_JOIN_APPEND_DV_LAYER_MALFORMED:
    "transcoding.join.reason.appendDvLayerMalformed",
} as const satisfies Readonly<Record<string, string>>;

/** The job reasons whose `joinReason` fact names the join's own code. */
const JOIN_FAILURE_KEYS = {
  TRANSCODE_JOB_ASSEMBLY_FAILED: "transcoding.job.reason.assemblyFailed",
  TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED:
    "transcoding.job.reason.discSeamCheckFailed",
  TRANSCODE_JOB_DISC_APPEND_FAILED: "transcoding.job.reason.discAppendFailed",
  TRANSCODE_JOB_DISC_DOLBY_VISION_NOT_CARRIED:
    "transcoding.job.reason.discDolbyVisionNotCarried",
} as const satisfies Partial<Readonly<Record<TranscodeJobReasonCode, string>>>;

/** A whole-number fact in the viewer's format, else the value as sent. */
function integerFact(value: string): string {
  const number = Number(value);
  return value !== "" && Number.isSafeInteger(number)
    ? number.toLocaleString()
    : value;
}

/**
 * Which check of a joined file against its source failed, from the facts
 * of `TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH`: `check`, `stream`, and
 * `sourceValue` and `outputValue` (milliseconds for `start`, `end` and
 * `content`, counts for `tracks`, `packets` and `segments`, degrees or
 * `none` for `turn`). Null for a check this client does not know or facts
 * it cannot fill, so the caller says only that the check failed.
 */
export function transcodeOutputCheckText(
  facts: readonly TranscodeJobReasonFact[],
  t: Translate,
): string | null {
  const fact = (key: string) =>
    facts.find((item) => item.key === key)?.value ?? "";
  const check = knownCode(OUTPUT_CHECK_KEYS, fact("check"));
  if (check === null) return null;
  const stream = fact("stream");
  const source = fact("sourceValue");
  const output = fact("outputValue");
  if (OUTPUT_CHECKS_OF_A_STREAM.has(check) && stream === "") return null;
  if (check !== "packets" && source === "") return null;
  let key: string = OUTPUT_CHECK_KEYS[check];
  if (check === "content" && output === "") {
    key = "transcoding.job.outputCheck.contentMissing";
  } else if (check === "turn" && (output === "" || output === "none")) {
    key = "transcoding.job.outputCheck.turnLost";
  } else if (check !== "packets" && output === "") {
    return null;
  }
  return t(key, {
    stream,
    source: integerFact(source),
    output: integerFact(output),
  });
}

/** A byte count fact, formatted, or null when it is missing or malformed. */
function bytesFact(value: string): string | null {
  if (value === "") return null;
  const bytes = Number(value);
  return Number.isSafeInteger(bytes) && bytes >= 0
    ? formatByteCount(bytes)
    : null;
}

/**
 * Why a transcode job is held, waits or was refused, with the facts the
 * server keeps beside the code (`TranscodeJob.reason` and `reasonFacts`):
 * the bytes a wait needs and has, the time a waiting placement is tried
 * again by, how often it was tried, and what the analysis read of an
 * interlaced source. `formatTime` shows an RFC 3339 time in the viewer's
 * format. Null for a code this helper does not fill from facts, so the
 * caller says it from the code alone.
 */
export function transcodeJobReasonMessage(
  code: string,
  facts: readonly TranscodeJobReasonFact[],
  t: Translate,
  formatTime: (value: string) => string,
): string | null {
  const fact = (key: string) => {
    const found = facts.find((item) => item.key === key);
    return found?.value ?? found?.values?.join(", ") ?? "";
  };
  const counts = (key: string) => numberFact(fact(key), -1);
  const reason = knownCode(TRANSCODE_JOB_REASON_KEYS, code);
  switch (reason) {
    case "TRANSCODE_JOB_SOURCE_INTERLACED": {
      const order = knownCode(FIELD_ORDER_KEYS, fact("fieldOrder"));
      const pictures = counts("pictures");
      const interlaced = counts("interlacedPictures");
      if (pictures > 0 && interlaced >= 0) {
        return t("transcoding.job.reason.sourceInterlacedCounted", {
          pictures: pictures.toLocaleString(),
          interlaced: interlaced.toLocaleString(),
        });
      }
      return order
        ? t("transcoding.job.reason.sourceInterlacedOrder", {
            order: t(FIELD_ORDER_KEYS[order]),
          })
        : t("transcoding.job.reason.sourceInterlaced");
    }
    case "TRANSCODE_JOB_SOURCE_SCAN_UNKNOWN": {
      const codec = fact("codec");
      return codec !== "" && codec !== "unknown"
        ? t("transcoding.job.reason.sourceScanUnknownCodec", { codec })
        : t("transcoding.job.reason.sourceScanUnknown");
    }
    case "TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH": {
      const text = t("transcoding.job.reason.outputTrackMismatch");
      const detail = transcodeOutputCheckText(facts, t);
      return detail ? `${text} ${detail}` : text;
    }
    case "TRANSCODE_JOB_ASSEMBLY_FAILED":
    case "TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED":
    case "TRANSCODE_JOB_DISC_APPEND_FAILED":
    case "TRANSCODE_JOB_DISC_DOLBY_VISION_NOT_CARRIED": {
      const join = knownCode(TRANSCODE_JOIN_REASON_KEYS, fact("joinReason"));
      return join
        ? `${t(JOIN_FAILURE_KEYS[reason])} ${t(TRANSCODE_JOIN_REASON_KEYS[join])}`
        : null;
    }
    case "TRANSCODE_JOB_QUEUE_FULL": {
      const max = counts("maxOpenJobs");
      return max > 0
        ? t("transcoding.job.reason.queueFullMax", {
            max: max.toLocaleString(),
          })
        : null;
    }
    case "TRANSCODE_JOB_SETTING_UNSUPPORTED": {
      const setting = fact("setting");
      return setting !== ""
        ? t("transcoding.job.reason.settingUnsupportedNamed", {
            setting: transcodeFieldLabel(setting, t),
          })
        : null;
    }
    case "TRANSCODE_JOB_DESTINATION_TAKEN": {
      const destination = fact("destination");
      return destination !== ""
        ? t("transcoding.job.reason.destinationTakenAt", { destination })
        : null;
    }
    case "TRANSCODE_JOB_WAITING_FOR_SCRATCH_SPACE": {
      const available = bytesFact(fact("availableBytes"));
      const required = bytesFact(fact("requiredBytes"));
      return available && required
        ? t("transcoding.job.reason.waitingForScratchSpaceBytes", {
            available,
            required,
          })
        : t("transcoding.job.reason.waitingForScratchSpace");
    }
    case "TRANSCODE_JOB_PLACEMENT_WAITING_FOR_SPACE":
    case "TRANSCODE_JOB_PLACEMENT_WAITING": {
      const retryAt = fact("retryAt");
      const attempts = counts("placementAttempts");
      const available = bytesFact(fact("availableBytes"));
      const required = bytesFact(fact("requiredBytes"));
      let text: string;
      if (reason === "TRANSCODE_JOB_PLACEMENT_WAITING") {
        text = t("transcoding.job.reason.placementWaiting");
      } else if (available && required) {
        text = t("transcoding.job.reason.placementWaitingForSpaceBytes", {
          available,
          required,
        });
      } else if (required) {
        text = t("transcoding.job.reason.placementWaitingForSpaceNeeds", {
          required,
        });
      } else {
        text = t("transcoding.job.reason.placementWaitingForSpace");
      }
      // The failure it waits on, when this client can say it.
      const cause = fact("placementCause");
      const refusal = knownCode(TRANSCODE_REFUSAL_KEYS, cause);
      const shared = knownCode(PUBLIC_ERROR_REASON_KEYS, cause);
      const causeKey = refusal
        ? TRANSCODE_REFUSAL_KEYS[refusal]
        : shared
          ? PUBLIC_ERROR_REASON_KEYS[shared]
          : null;
      const parts = [text];
      if (causeKey) parts.push(t(causeKey));
      if (retryAt !== "") {
        parts.push(
          t("transcoding.job.reason.placementRetryAt", {
            time: formatTime(retryAt),
          }),
        );
      }
      if (attempts > 0) {
        parts.push(
          t("transcoding.job.reason.placementAttempts", {
            attempts: attempts.toLocaleString(),
          }),
        );
      }
      return parts.join(" ");
    }
    case "TRANSCODE_JOB_SOURCE_UNREADABLE": {
      const cause = knownCode(SOURCE_CAUSE_KEYS, fact("sourceCause"));
      if (cause === null) return null;
      const parts = [
        t("transcoding.job.reason.sourceUnreadable"),
        t(SOURCE_CAUSE_KEYS[cause]),
      ];
      if (fact("sourceFolder") === "AWAY") {
        parts.push(t("transcoding.job.sourceFolderAway"));
      }
      return parts.join(" ");
    }
    case "TRANSCODE_JOB_WAITING_FOR_SOURCE":
    case "TRANSCODE_JOB_WAITING_TO_PLAN": {
      const cause = knownCode(SOURCE_CAUSE_KEYS, fact("sourceCause"));
      const retryAt = fact("retryAt");
      const attempts = counts("sourceAttempts");
      const parts = [
        t(
          code === "TRANSCODE_JOB_WAITING_FOR_SOURCE"
            ? "transcoding.job.reason.waitingForSource"
            : "transcoding.job.reason.waitingToPlan",
        ),
      ];
      if (cause !== null) {
        parts.push(t(SOURCE_CAUSE_KEYS[cause]));
      }
      if (fact("sourceFolder") === "AWAY") {
        parts.push(t("transcoding.job.sourceFolderAway"));
      }
      if (retryAt !== "") {
        parts.push(
          t("transcoding.job.reason.placementRetryAt", {
            time: formatTime(retryAt),
          }),
        );
      }
      const giveUpAt = fact("sourceGiveUpAt");
      if (giveUpAt !== "") {
        parts.push(
          t("transcoding.job.reason.sourceGiveUp", {
            time: formatTime(giveUpAt),
          }),
        );
      }
      if (attempts > 0) {
        parts.push(
          t("transcoding.job.reason.placementAttempts", {
            attempts: attempts.toLocaleString(),
          }),
        );
      }
      return parts.join(" ");
    }
    case "TRANSCODE_JOB_EXPERT_ENCODER_UNKNOWN": {
      const encoder = fact("encoder");
      return encoder !== ""
        ? t("transcoding.job.reason.expertEncoderUnknownNamed", { encoder })
        : null;
    }
    case "TRANSCODE_JOB_EXPERT_OUTPUT_FORMAT": {
      const codec = fact("codec");
      const container = fact("container");
      return codec !== "" && container !== ""
        ? t("transcoding.job.reason.expertOutputFormatNamed", {
            codec,
            container,
          })
        : null;
    }
    default:
      return transcodeExpertRefusalMessage(
        code,
        { argument: fact("argument"), accepted: fact("accepted") },
        t,
      );
  }
}
