import type { Translate } from "@/components/root/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";
import { knownCode } from "./known-code.ts";

/**
 * Optical import refusals the server names with `extensions.reason`
 * (`crates/scryer-application/src/optical/refusal.rs`). Each is said in the
 * viewer's language; any other failure shows the server's sentence.
 */
export const OPTICAL_REFUSAL_KEYS = {
  OPTICAL_DISABLED: "optical.refusal.disabled",
  OPTICAL_DRIVE_NOT_FOUND: "optical.refusal.driveNotFound",
  OPTICAL_DRIVE_BUSY: "optical.refusal.driveBusy",
  OPTICAL_DRIVE_PERMISSION_DENIED: "optical.refusal.drivePermissionDenied",
  OPTICAL_DISC_CHANGED: "optical.refusal.discChanged",
  OPTICAL_DISC_REMOVED: "optical.refusal.discRemoved",
  OPTICAL_DISC_UNREADABLE: "optical.refusal.discUnreadable",
  OPTICAL_DISC_COPY_PROTECTED: "optical.refusal.discCopyProtected",
  OPTICAL_READ_UNVOUCHED: "optical.refusal.readUnvouched",
  OPTICAL_READ_NOT_DESCRAMBLED: "optical.refusal.readNotDescrambled",
  OPTICAL_READ_INCOMPLETE_TITLE: "optical.refusal.readIncompleteTitle",
  OPTICAL_EXISTING_FILES_UNANSWERED: "optical.refusal.existingFilesUnanswered",
  OPTICAL_EXISTING_FILE_KEPT: "optical.refusal.existingFileKept",
  OPTICAL_DOLBY_VISION_LOST: "optical.refusal.dolbyVisionLost",
  OPTICAL_PROFILE_NOT_ENCODABLE: "optical.refusal.profileNotEncodable",
  OPTICAL_TITLE_FAILED: "optical.refusal.titleFailed",
  OPTICAL_DISC_FORMAT_UNSUPPORTED: "optical.refusal.discFormatUnsupported",
  OPTICAL_NAVIGATION_TOO_LARGE: "optical.refusal.navigationTooLarge",
  OPTICAL_READER_UNAVAILABLE: "optical.refusal.readerUnavailable",
  OPTICAL_READER_KEYS_MISSING: "optical.refusal.readerKeysMissing",
  OPTICAL_READER_REGISTRATION_REQUIRED:
    "optical.refusal.readerRegistrationRequired",
  OPTICAL_READER_CANNOT_OPEN: "optical.refusal.readerCannotOpen",
  OPTICAL_READER_FAILED: "optical.refusal.readerFailed",
  OPTICAL_DRIVE_READ_ERROR: "optical.refusal.driveReadError",
  OPTICAL_READ_HASH_MISMATCH: "optical.refusal.readHashMismatch",
  OPTICAL_READS_DISAGREE: "optical.refusal.readsDisagree",
  OPTICAL_READER_AUTH_REFUSED: "optical.refusal.readerAuthRefused",
  OPTICAL_READER_DRIVE_UNRESOLVED: "optical.refusal.readerDriveUnresolved",
  OPTICAL_TITLE_NOT_MAPPED: "optical.refusal.titleNotMapped",
  OPTICAL_TITLE_TOO_LARGE: "optical.refusal.titleTooLarge",
  OPTICAL_TITLES_MODE_UNAVAILABLE: "optical.refusal.titlesModeUnavailable",
  OPTICAL_TITLE_SCAN_REQUIRED: "optical.refusal.titleScanRequired",
  OPTICAL_TITLE_SCAN_TIMED_OUT: "optical.refusal.titleScanTimedOut",
  OPTICAL_TITLE_NOT_OFFERED: "optical.refusal.titleNotOffered",
  OPTICAL_TITLE_NOT_LISTED: "optical.refusal.titleNotListed",
  OPTICAL_TITLE_CLIP_NOT_OFFERED: "optical.refusal.titleClipNotOffered",
  OPTICAL_TITLE_LISTED_MORE_THAN_ONCE:
    "optical.refusal.titleListedMoreThanOnce",
  OPTICAL_TITLE_CLIPS_DIFFER: "optical.refusal.titleClipsDiffer",
  OPTICAL_TITLE_CLIPS_UNKNOWN: "optical.refusal.titleUndescribed",
  OPTICAL_TITLE_OUTPUT_UNNAMED: "optical.refusal.titleUndescribed",
  OPTICAL_TITLE_PART_OF_CLIP: "optical.refusal.titlePartOfClip",
  OPTICAL_TITLE_READ_ERROR: "optical.refusal.titleReadError",
  OPTICAL_TITLE_HASH_MISMATCH: "optical.refusal.titleHashMismatch",
  OPTICAL_TITLE_READ_FAILED: "optical.refusal.titleReadFailed",
  OPTICAL_TITLE_READ_SKIPPED: "optical.refusal.titleNotRead",
  OPTICAL_TITLE_NOT_READ: "optical.refusal.titleNotRead",
  OPTICAL_TITLE_NOT_DECRYPTED: "optical.refusal.titleNotDecrypted",
  OPTICAL_TITLE_SYNC_LOST: "optical.refusal.titleSyncLost",
  OPTICAL_TITLE_LIBRARY_ENDED: "optical.refusal.titleLibraryEnded",
  OPTICAL_TITLE_LIBRARY_MISSING: "optical.refusal.titleLibraryMissing",
  OPTICAL_TITLE_LIBRARY_NOT_LOADED: "optical.refusal.titleLibraryNotLoaded",
  OPTICAL_TITLE_DISC_NOT_OPENED: "optical.refusal.titleDiscNotOpened",
  OPTICAL_TITLE_DISC_CHANGED: "optical.refusal.discChanged",
  OPTICAL_TITLE_NO_REGISTRATION: "optical.refusal.titleNoRegistration",
  OPTICAL_TITLE_NOT_ON_DISC: "optical.refusal.titleNotOnDisc",
  OPTICAL_TITLE_READ_STOPPED: "optical.refusal.titleReadStopped",
  OPTICAL_TITLE_READ_TIMED_OUT: "optical.refusal.titleReadTimedOut",
  OPTICAL_TITLE_NO_ROOM: "optical.refusal.titleNoRoom",
  OPTICAL_TITLE_NOT_WRITTEN: "optical.refusal.titleNotWritten",
  OPTICAL_TITLE_HELPER_FAILED: "optical.refusal.titleHelperFailed",
  OPTICAL_START_FAILED: "optical.refusal.startFailed",
  OPTICAL_WORKER_SCRATCH_INSUFFICIENT:
    "optical.refusal.workerScratchInsufficient",
  OPTICAL_SCRATCH_INSUFFICIENT: "optical.refusal.scratchInsufficient",
  OPTICAL_WORKER_DISCONNECTED: "optical.refusal.workerDisconnected",
  OPTICAL_WORKER_BUSY: "optical.refusal.workerBusy",
  OPTICAL_NAVIGATION_TIMED_OUT: "optical.refusal.navigationTimedOut",
  OPTICAL_READ_INCOMPLETE: "optical.refusal.readIncomplete",
  OPTICAL_READ_UPLOAD_FAILED: "optical.refusal.uploadFailed",
  OPTICAL_READER_STALLED: "optical.refusal.readerStalled",
  OPTICAL_WORKER_FAILED: "optical.refusal.workerFailed",
  OPTICAL_WORKER_REFUSED: "optical.refusal.workerRefused",
  OPTICAL_UPLOAD_VERIFICATION_FAILED:
    "optical.refusal.uploadVerificationFailed",
  OPTICAL_SELECTION_STALE: "optical.refusal.selectionStale",
  OPTICAL_SELECTION_TOO_LARGE: "optical.refusal.selectionTooLarge",
  OPTICAL_SELECTION_LOCKED: "optical.refusal.selectionLocked",
  OPTICAL_SELECTION_INVALID: "optical.refusal.selectionInvalid",
  OPTICAL_EPISODES_REQUIRED: "optical.refusal.episodesRequired",
  OPTICAL_EPISODE_CHOSEN_TWICE: "optical.refusal.episodeChosenTwice",
  OPTICAL_EPISODE_NOT_IN_TITLE: "optical.refusal.episodeNotInTitle",
  OPTICAL_EPISODE_SEASONS_MIXED: "optical.refusal.episodeSeasonsMixed",
  OPTICAL_TITLE_PLAY_ALL: "optical.refusal.titlePlayAll",
  OPTICAL_TITLE_DUPLICATE: "optical.refusal.titleDuplicate",
  OPTICAL_TITLE_UNSUPPORTED: "optical.refusal.titleUnsupported",
  OPTICAL_TITLE_NAVIGATION_UNSUPPORTED:
    "optical.refusal.titleNavigationUnsupported",
  OPTICAL_TITLE_STILL: "optical.refusal.titleStill",
  OPTICAL_TITLE_REPEATS_CLIP: "optical.refusal.titleRepeatsClip",
  OPTICAL_TITLE_DELETED: "optical.refusal.titleDeleted",
  OPTICAL_IMPORT_CANCELLED: "optical.refusal.importCancelled",
  OPTICAL_TITLE_NOT_RETRYABLE: "optical.refusal.titleNotRetryable",
  OPTICAL_READ_NOT_ACCEPTABLE: "optical.refusal.readNotAcceptable",
  OPTICAL_ANOTHER_DISC_IN_DRIVE: "optical.refusal.anotherDisc",
  OPTICAL_PROFILE_NOT_FOUND: "optical.refusal.profileNotFound",
  OPTICAL_COPY_EXPIRED: "optical.refusal.copyExpired",
  OPTICAL_PREVIEW_UNAVAILABLE: "optical.refusal.previewUnavailable",
  OPTICAL_PREVIEW_LIMIT: "optical.refusal.previewLimit",
  OPTICAL_SETTING_INVALID: "optical.refusal.settingInvalid",
  OPTICAL_IMPORT_NOT_FOUND: "optical.refusal.importNotFound",
  OPTICAL_IMPORT_NOT_READY: "optical.refusal.importNotReady",
  OPTICAL_IMPORT_ENDED: "optical.refusal.importEnded",
  OPTICAL_CURSOR_INVALID: "optical.refusal.cursorInvalid",
  OPTICAL_EJECT_FAILED: "optical.refusal.ejectFailed",
  OPTICAL_WORKER_DISABLED: "optical.refusal.workerDisabled",
  OPTICAL_WORKER_FFMPEG_UNSUPPORTED: "optical.refusal.workerFfmpegUnsupported",
  OPTICAL_WORKER_PAUSED: "optical.refusal.workerPaused",
  OPTICAL_KEY_FILE_NAME_INVALID: "optical.refusal.keyFileNameInvalid",
  // `OpticalPieceReason` in `crates/scryer-domain/src/optical.rs`.
  OPTICAL_PIECE_RANGE_INVALID: "optical.refusal.pieceRangeInvalid",
  OPTICAL_PIECES_OVERLAP: "optical.refusal.piecesOverlap",
  OPTICAL_PIECE_MULTI_ANGLE: "optical.refusal.pieceMultiAngle",
  OPTICAL_PIECE_CUT_INSIDE_CLIP: "optical.refusal.pieceCutInsideClip",
  OPTICAL_PIECE_START_UNCLEAR: "optical.refusal.pieceStartUnclear",
  OPTICAL_WORKER_COPY_GONE: "optical.refusal.workerCopyGone",
  OPTICAL_WORKER_COPY_DAMAGED: "optical.refusal.workerCopyDamaged",
  OPTICAL_KEY_FILE_EMPTY: "optical.refusal.keyFileEmpty",
  OPTICAL_KEY_FILE_TOO_LARGE: "optical.refusal.keyFileTooLarge",
  OPTICAL_KEY_FILE_LIMIT: "optical.refusal.keyFileLimit",
  OPTICAL_KEY_FILE_NOT_FOUND: "optical.refusal.keyFileNotFound",
  OPTICAL_KEY_FILE_UPLOAD_BUSY: "optical.refusal.keyFileUploadBusy",
  OPTICAL_MAKEMKV_KEY_INVALID: "optical.refusal.makemkvKeyInvalid",
  OPTICAL_MENU_PICTURE_NOT_FOUND: "optical.refusal.menuPictureNotFound",
  OPTICAL_PREVIEW_NOT_FOUND: "optical.refusal.previewNotFound",
  OPTICAL_PREVIEW_CANNOT_BE_REMADE: "optical.refusal.previewCannotBeRemade",
  OPTICAL_PREVIEW_TIMED_OUT: "optical.refusal.previewTimedOut",
  OPTICAL_PREVIEW_TICKET_INVALID: "optical.refusal.previewTicketInvalid",
  OPTICAL_PREVIEW_TICKET_EXPIRED: "optical.refusal.previewTicketExpired",
  // A preview's pass failed on a fault ffmpeg named; the job's reason
  // (`crates/scryer-application/src/transcoding/jobs/refusal.rs`) says why.
  TRANSCODE_JOB_INPUT_SEEK_FAILED: "transcoding.job.reason.inputSeekFailed",
  TRANSCODE_JOB_INPUT_SEEK_LANDED_LATE:
    "transcoding.job.reason.inputSeekLandedLate",
  // Previews and menus are refused while the host turned transcoding off.
  TRANSCODE_DISABLED_BY_ENVIRONMENT:
    "transcoding.refusal.disabledByEnvironment",
} as const satisfies Readonly<Record<string, string>>;

/** An optical refusal reason this client knows. */
export type OpticalRefusalReason = keyof typeof OPTICAL_REFUSAL_KEYS;

/** Whether a reason code from the server is one this client knows. */
export function isOpticalRefusalReason(
  reason: string,
): reason is OpticalRefusalReason {
  return Object.hasOwn(OPTICAL_REFUSAL_KEYS, reason);
}

/** The message for a known refusal reason, in the viewer's language. */
export function opticalRefusalMessage(
  reason: OpticalRefusalReason,
  t: Translate,
): string {
  return t(OPTICAL_REFUSAL_KEYS[reason]);
}

/** An optical refusal's reason, when the server named one this client knows. */
export function opticalRefusalReason(
  error: unknown,
): OpticalRefusalReason | null {
  return knownCode(
    OPTICAL_REFUSAL_KEYS,
    graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") ??
      graphQlErrorExtension(error, "NOT_FOUND", "reason"),
  );
}

/**
 * The disc titles and episodes an optical refusal names, from its
 * `titleIds` and `episodeIds` facts; empty when it names none.
 */
export function opticalRefusalFacts(error: unknown): {
  titleIds: string[];
  episodeIds: string[];
} {
  const facts = { titleIds: [] as string[], episodeIds: [] as string[] };
  const errors =
    typeof error === "object" && error !== null && "graphQLErrors" in error
      ? (error as { graphQLErrors: unknown }).graphQLErrors
      : null;
  if (!Array.isArray(errors)) return facts;
  const list = (value: unknown) =>
    Array.isArray(value)
      ? value.filter((item): item is string => typeof item === "string")
      : [];
  for (const entry of errors) {
    const extensions =
      typeof entry === "object" && entry !== null && "extensions" in entry
        ? (entry as { extensions: unknown }).extensions
        : null;
    if (typeof extensions !== "object" || extensions === null) continue;
    const record = extensions as Record<string, unknown>;
    if (typeof record.reason !== "string") continue;
    return {
      titleIds: list(record.titleIds),
      episodeIds: list(record.episodeIds),
    };
  }
  return facts;
}

/**
 * The message for a reason code alone, as an import's stored attention code
 * carries it. Null for a code this client does not know.
 */
export function opticalReasonMessage(
  reason: string,
  t: Translate,
): string | null {
  return isOpticalRefusalReason(reason)
    ? opticalRefusalMessage(reason, t)
    : null;
}

/**
 * What to show for a failed optical request: the translated reason when the
 * server named one this client knows; otherwise the server's own sentence,
 * and `fallback` when the failure carries no usable sentence.
 */
export function opticalErrorMessage(
  error: unknown,
  t: Translate,
  fallback: string,
): string {
  const reason = opticalRefusalReason(error);
  return reason === null
    ? userFacingGraphQlErrorMessage(error, fallback, t)
    : opticalRefusalMessage(reason, t);
}

/**
 * What to show in place of an import that could not be loaded, and whether
 * trying again may help: one that does not exist stays gone.
 */
export function opticalImportLoadFailure(
  error: unknown,
  t: Translate,
): { message: string; canRetry: boolean } {
  return {
    message: opticalErrorMessage(error, t, t("status.failedToLoad")),
    canRetry: opticalRefusalReason(error) !== "OPTICAL_IMPORT_NOT_FOUND",
  };
}
