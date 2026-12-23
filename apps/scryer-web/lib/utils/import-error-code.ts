import type { Translate } from "../../components/root/types.ts";
import type { ImportErrorCode } from "../types/download-queue.ts";
import { IMPORT_SKIP_REASON_KEYS } from "./import-skip-reason.ts";

/** What each import error says. `UNKNOWN` says nothing beyond its own code. */
const IMPORT_ERROR_KEYS: Record<ImportErrorCode, string | null> = {
  FILE_NOT_FOUND: "error.reason.IMPORT_FILE_NOT_FOUND",
  EPISODE_NOT_FOUND: "error.reason.IMPORT_EPISODE_NOT_FOUND",
  EPISODE_LOOKUP_FAILED: "error.reason.IMPORT_EPISODE_LOOKUP_FAILED",
  SOURCE_JOB_FAILED: "error.reason.IMPORT_SOURCE_JOB_FAILED",
  POLICY_MISMATCH: IMPORT_SKIP_REASON_KEYS.POLICY_MISMATCH,
  IO_FAILED: "error.reason.IMPORT_IO_FAILED",
  PERMISSION_DENIED: "error.reason.IMPORT_PERMISSION_DENIED",
  DISK_FULL: "error.reason.IMPORT_DISK_FULL",
  SCENE_SUBTITLE_PENDING: IMPORT_SKIP_REASON_KEYS.SCENE_SUBTITLE_PENDING,
  UNKNOWN: null,
};

export const IMPORT_ERROR_CODES = Object.keys(
  IMPORT_ERROR_KEYS,
) as ImportErrorCode[];

/** The error a server code names, or `null` for one this client does not know. */
export function importErrorCodeFromWire(code: string): ImportErrorCode | null {
  return Object.hasOwn(IMPORT_ERROR_KEYS, code)
    ? (code as ImportErrorCode)
    : null;
}

/** An import error in words; a code without any is shown as sent. */
export function importErrorCodeText(code: string, t: Translate): string {
  const known = importErrorCodeFromWire(code);
  const key = known && IMPORT_ERROR_KEYS[known];
  return key ? t(key) : code;
}
