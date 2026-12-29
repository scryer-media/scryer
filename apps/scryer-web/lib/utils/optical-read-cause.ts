import type { Translate } from "@/components/root/types";
import type {
  OpticalReadCause,
  OpticalReadCauseKind,
  OpticalUploadFaultKind,
  OpticalUploadRefusal,
} from "../graphql/optical.ts";
import { formatByteCount } from "./byte-size.ts";

/** What each cause says, in plain words; null for one this client cannot name. */
export const OPTICAL_READ_CAUSE_KEYS: Readonly<
  Record<OpticalReadCauseKind, string | null>
> = {
  READ_DRIVE_CHECK_FAILED: "optical.cause.driveCheck",
  READ_NAVIGATION_FAILED: "optical.cause.navigation",
  READ_MENU_CLIPS_FAILED: "optical.cause.menuClips",
  READ_SCRATCH_ROOM: "optical.cause.scratchRoom",
  READ_REREAD_ROOM: "optical.cause.rereadRoom",
  READ_SCRATCH_FOLDER: "optical.cause.scratchFolder",
  READ_READER_NOT_STARTED: "optical.cause.notStarted",
  READ_READER_OUTPUT_OVERLONG: "optical.cause.output",
  READ_READER_OUTPUT_GARBLED: "optical.cause.output",
  READ_READER_MESSAGE: "optical.cause.message",
  READ_READER_ERROR: "optical.cause.error",
  READ_READER_EXITED: "optical.cause.exited",
  READ_READER_KILLED: "optical.cause.killed",
  READ_READER_NO_END: "optical.cause.noEnd",
  READ_READER_NO_TREE: "optical.cause.noTree",
  READ_IMAGE_UNREADABLE: "optical.cause.noTree",
  READ_IMAGE_NOT_UNPACKED: "optical.cause.imageNotUnpacked",
  READ_DVD_NOT_OPENED: "optical.cause.dvdNotOpened",
  READ_DVD_KEY_NOT_FOUND: "optical.cause.dvdKeyNotFound",
  READ_DVD_STILL_SCRAMBLED: "optical.cause.dvdStillScrambled",
  READ_DVD_KEY_WRONG: "optical.cause.dvdKeyWrong",
  READ_DVD_NOT_PLACED: "optical.cause.dvdNotPlaced",
  READ_DVD_SECTOR_NOT_READ: "optical.cause.dvdSectorNotRead",
  READ_DVD_CHECKS_FAILED: "optical.cause.dvdChecksFailed",
  READ_SCAN_TIMED_OUT: "optical.cause.scanTimedOut",
  READ_SCAN_TOO_LONG: "optical.cause.scanTooLarge",
  READ_SCAN_TOO_MANY: "optical.cause.scanTooLarge",
  READ_FILE_NOT_REPORTED: "optical.cause.fileNotReported",
  READ_FILE_INCOMPLETE: "optical.cause.fileIncomplete",
  READ_FILE_MISSING: "optical.cause.fileMissing",
  READ_FILE_AMBIGUOUS: "optical.cause.fileAmbiguous",
  READ_FILE_SHARED: "optical.cause.fileAmbiguous",
  READ_FILE_LENGTH: "optical.cause.fileLength",
  READ_FILE_UNOPENED: "optical.cause.fileUnopened",
  READ_FOLDER_TOO_MANY: "optical.cause.folder",
  READ_FOLDER_UNLISTABLE: "optical.cause.folder",
  READ_UPLOAD_FAILED: "optical.cause.upload",
  READ_FILE_KEPT: "optical.cause.fileKept",
  READ_KEPT_IN_USE: "optical.cause.keptInUse",
  READ_DAMAGED: "optical.cause.damaged",
  READ_UNVOUCHED: "optical.cause.unvouched",
  READ_READS_DISAGREE: "optical.cause.readsDisagree",
  READ_DISC_NOT_HELD: "optical.cause.notHeld",
  READ_TITLE_NOT_SENT: "optical.cause.titleNotSent",
  READ_TITLE_NOT_MAPPED: "optical.cause.titleNotMapped",
  READ_TITLE_ESTIMATE_TOO_LARGE: "optical.cause.titleTooLarge",
  READ_TITLE_TOO_LARGE: "optical.cause.titleTooLarge",
  READ_TITLE_UNNAMED: "optical.cause.titleNoFile",
  READ_TITLE_NO_FILE: "optical.cause.titleNoFile",
  READ_RANGES_NOT_READ: "optical.cause.rangesNotRead",
  UNKNOWN: null,
};

/** How the upload of a file failed; null for a fault this client cannot name. */
export const OPTICAL_UPLOAD_FAULT_KEYS: Readonly<
  Record<OpticalUploadFaultKind, string | null>
> = {
  UPLOAD_REFUSED: "optical.upload.refused",
  UPLOAD_BUSY: "optical.upload.busy",
  UPLOAD_TIMED_OUT: "optical.upload.timedOut",
  UPLOAD_CONNECTION_FAILED: "optical.upload.connection",
  UPLOAD_SOURCE_UNREADABLE: "optical.upload.sourceUnreadable",
  UPLOAD_SOURCE_DAMAGED: "optical.upload.sourceDamaged",
  UPLOAD_STOPPED: "optical.upload.stopped",
  UPLOAD_WORKER_FAILED: "optical.upload.workerFailed",
  UNKNOWN: null,
};

/**
 * Why Scryer did not take a file, where that has a name of its own; null for
 * a reason this client cannot name.
 */
export const OPTICAL_UPLOAD_REFUSAL_KEYS: Readonly<
  Record<OpticalUploadRefusal, string | null>
> = {
  UPLOAD_STORE_FULL: "optical.upload.storeFull",
  UPLOAD_STORE_FAILED: "optical.upload.storeFailed",
  UPLOAD_CHUNK_MISMATCH: "optical.upload.chunkMismatch",
  UPLOAD_INCOMPLETE: "optical.upload.incomplete",
  UNKNOWN: null,
};

/** Bytes the cause names, formatted; null when it names none. */
function size(value: number | string | null): string | null {
  return value === null ? null : formatByteCount(Number(value));
}

/**
 * What a cause says to the operator: its sentences, then its facts, each on
 * its own. Null when this client does not know the cause; the worker's own
 * words then stand alone.
 */
export function opticalReadCauseText(
  cause: OpticalReadCause | null,
  t: Translate,
): { sentences: string[]; facts: string[] } | null {
  // A newer server's cause is not in the table either.
  const key = cause && (OPTICAL_READ_CAUSE_KEYS[cause.kind] ?? null);
  if (!cause || !key) return null;
  const sentences = [t(key)];
  // The reason Scryer gave says more than that the upload was refused.
  const fault =
    (cause.uploadRefusal &&
      (OPTICAL_UPLOAD_REFUSAL_KEYS[cause.uploadRefusal] ?? null)) ||
    (cause.uploadFault &&
      (OPTICAL_UPLOAD_FAULT_KEYS[cause.uploadFault] ?? null));
  if (fault) sentences.push(t(fault));

  const facts: string[] = [];
  if (cause.file) facts.push(t("optical.fact.file", { file: cause.file }));
  if (cause.count !== null && cause.of !== null && Number(cause.of) > 1) {
    facts.push(
      t("optical.fact.affected", {
        count: String(cause.count),
        total: String(cause.of),
      }),
    );
  }
  // Such a read counts its files without how many it looked at.
  if (
    (cause.kind === "READ_DAMAGED" || cause.kind === "READ_UNVOUCHED") &&
    cause.of === null &&
    Number(cause.count) > 0
  ) {
    facts.push(t("optical.fact.files", { count: String(cause.count) }));
  }
  const room =
    cause.kind === "READ_SCRATCH_ROOM" ||
    cause.kind === "READ_REREAD_ROOM" ||
    cause.kind === "READ_MENU_CLIPS_FAILED";
  const wanted = size(cause.expectedBytes);
  const found = size(cause.actualBytes);
  // The size alone says nothing where the file has no other.
  if (wanted && (room || found)) {
    facts.push(
      t(room ? "optical.fact.needed" : "optical.fact.expected", {
        size: wanted,
      }),
    );
  }
  if (found) {
    facts.push(
      t(room ? "optical.fact.free" : "optical.fact.found", { size: found }),
    );
  }
  for (const code of [
    cause.message,
    cause.error,
    cause.exitStatus,
    cause.ioFault === "UNKNOWN" ? null : cause.ioFault,
    cause.uploadStatus === null ? null : `HTTP ${cause.uploadStatus}`,
  ]) {
    if (code !== null) facts.push(t("optical.fact.code", { code }));
  }
  return { sentences, facts };
}
