import type { ImportSourceFault } from "../types/import-history.ts";
import { knownCode } from "./known-code.ts";

/** Labels for every reason an import could not read its source. */
export const IMPORT_SOURCE_FAULT_KEYS = {
  IMPORT_SOURCE_MISSING: "importHistory.sourceFault.IMPORT_SOURCE_MISSING",
  IMPORT_SOURCE_ACCESS_DENIED:
    "importHistory.sourceFault.IMPORT_SOURCE_ACCESS_DENIED",
  IMPORT_SOURCE_SHARE_NOT_CONNECTED:
    "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_CONNECTED",
  IMPORT_SOURCE_HOST_UNREACHABLE:
    "importHistory.sourceFault.IMPORT_SOURCE_HOST_UNREACHABLE",
  IMPORT_SOURCE_CONNECTION_REFUSED:
    "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_REFUSED",
  IMPORT_SOURCE_TIMED_OUT: "importHistory.sourceFault.IMPORT_SOURCE_TIMED_OUT",
  IMPORT_SOURCE_CONNECTION_LOST:
    "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_LOST",
  IMPORT_SOURCE_SIGN_IN_REFUSED:
    "importHistory.sourceFault.IMPORT_SOURCE_SIGN_IN_REFUSED",
  IMPORT_SOURCE_SHARE_NOT_FOUND:
    "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_FOUND",
  IMPORT_SOURCE_FOLDER_SHARED:
    "importHistory.sourceFault.IMPORT_SOURCE_FOLDER_SHARED",
  IMPORT_SOURCE_FILES_NOT_REPORTED:
    "importHistory.sourceFault.IMPORT_SOURCE_FILES_NOT_REPORTED",
  IMPORT_SOURCE_UNREADABLE:
    "importHistory.sourceFault.IMPORT_SOURCE_UNREADABLE",
} satisfies Record<ImportSourceFault, string>;

/** The label key of a source fault, or null for none or a code the web does not know. */
export function importSourceFaultLabelKey(
  code: string | null | undefined,
): string | null {
  const known = knownCode(IMPORT_SOURCE_FAULT_KEYS, code);
  return known && IMPORT_SOURCE_FAULT_KEYS[known];
}
