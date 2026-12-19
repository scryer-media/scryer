import type { Translate } from "@/components/root/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";

/**
 * Optical import refusals the server names with `extensions.reason`
 * (`crates/scryer-application/src/optical/refusal.rs`). Each is said in the
 * viewer's language; any other failure shows the server's sentence.
 */
export const OPTICAL_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  OPTICAL_DISABLED: "optical.refusal.disabled",
  OPTICAL_DRIVE_NOT_FOUND: "optical.refusal.driveNotFound",
  OPTICAL_DRIVE_BUSY: "optical.refusal.driveBusy",
  OPTICAL_DRIVE_PERMISSION_DENIED: "optical.refusal.drivePermissionDenied",
  OPTICAL_DISC_CHANGED: "optical.refusal.discChanged",
  OPTICAL_DISC_REMOVED: "optical.refusal.discRemoved",
  OPTICAL_DISC_UNREADABLE: "optical.refusal.discUnreadable",
  OPTICAL_DISC_FORMAT_UNSUPPORTED: "optical.refusal.discFormatUnsupported",
  OPTICAL_NAVIGATION_TOO_LARGE: "optical.refusal.navigationTooLarge",
  OPTICAL_READER_UNAVAILABLE: "optical.refusal.readerUnavailable",
  OPTICAL_READER_KEYS_MISSING: "optical.refusal.readerKeysMissing",
  OPTICAL_READER_REGISTRATION_REQUIRED:
    "optical.refusal.readerRegistrationRequired",
  OPTICAL_READER_CANNOT_OPEN: "optical.refusal.readerCannotOpen",
  OPTICAL_READER_FAILED: "optical.refusal.readerFailed",
  OPTICAL_WORKER_SCRATCH_INSUFFICIENT:
    "optical.refusal.workerScratchInsufficient",
  OPTICAL_SCRATCH_INSUFFICIENT: "optical.refusal.scratchInsufficient",
  OPTICAL_WORKER_DISCONNECTED: "optical.refusal.workerDisconnected",
  OPTICAL_NAVIGATION_TIMED_OUT: "optical.refusal.navigationTimedOut",
  OPTICAL_READ_INCOMPLETE: "optical.refusal.readIncomplete",
  OPTICAL_UPLOAD_VERIFICATION_FAILED:
    "optical.refusal.uploadVerificationFailed",
  OPTICAL_SELECTION_STALE: "optical.refusal.selectionStale",
  OPTICAL_SELECTION_TOO_LARGE: "optical.refusal.selectionTooLarge",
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
  OPTICAL_KEY_FILE_NAME_INVALID: "optical.refusal.keyFileNameInvalid",
  OPTICAL_KEY_FILE_EMPTY: "optical.refusal.keyFileEmpty",
  OPTICAL_KEY_FILE_TOO_LARGE: "optical.refusal.keyFileTooLarge",
  OPTICAL_KEY_FILE_LIMIT: "optical.refusal.keyFileLimit",
  OPTICAL_KEY_FILE_NOT_FOUND: "optical.refusal.keyFileNotFound",
  OPTICAL_MENU_PICTURE_NOT_FOUND: "optical.refusal.menuPictureNotFound",
  OPTICAL_PREVIEW_NOT_FOUND: "optical.refusal.previewNotFound",
};

/** An optical refusal's reason, when the server named one. */
export function opticalRefusalReason(error: unknown): string | null {
  return (
    graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") ??
    graphQlErrorExtension(error, "NOT_FOUND", "reason")
  );
}

/**
 * The message for a reason code alone, as an import's stored attention code
 * carries it. Null for a code this client does not know.
 */
export function opticalReasonMessage(
  reason: string,
  t: Translate,
): string | null {
  return Object.hasOwn(OPTICAL_REFUSAL_KEYS, reason)
    ? t(OPTICAL_REFUSAL_KEYS[reason])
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
  const known = reason === null ? null : opticalReasonMessage(reason, t);
  return known ?? userFacingGraphQlErrorMessage(error, fallback, t);
}
