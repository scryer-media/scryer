import type { Facet } from "./titles";

export type ImportType =
  | "MOVIE_DOWNLOAD"
  | "SERIES_DOWNLOAD"
  | "MANUAL_IMPORT"
  | "RENAME_PREVIEW"
  | "RENAME_APPLY_TITLE"
  | "RENAME_APPLY_FACET"
  | "RENAME_APPLY_RESULT"
  | "RENAME_IO_FAILED"
  | "RENAME_MOVE"
  | "RENAME_STALE_PLAN";

export type ImportRecordStatus =
  "PENDING" | "RUNNING" | "PROCESSING" | "COMPLETED" | "FAILED" | "SKIPPED";

export type ImportDecision =
  "IMPORTED" | "REJECTED" | "SKIPPED" | "CONFLICT" | "UNMATCHED" | "FAILED";

export type ImportSkipReason =
  | "ALREADY_IMPORTED"
  | "DUPLICATE_FILE"
  | "POST_DOWNLOAD_RULE_BLOCKED"
  | "POLICY_MISMATCH"
  | "UNRESOLVED_IDENTITY"
  | "UNPARSEABLE_EPISODE"
  | "NO_VIDEO_FILES"
  | "UNWANTED_EXECUTABLES"
  | "DOWNLOAD_IN_PROGRESS"
  | "SOURCE_CHANGED"
  | "SOURCE_UNAVAILABLE"
  | "SCENE_SUBTITLE_PENDING"
  | "DISK_FULL"
  | "PERMISSION_DENIED"
  | "PASSWORD_REQUIRED"
  | "ARCHIVE_EXTRACTION_PLUGIN_REQUIRED"
  | "ARCHIVE_EXTRACTION_TIMED_OUT"
  | "ARCHIVE_EXTRACTION_BLOCKED"
  | "TITLE_FOLDER_CONFLICT";

/** Why an import could not read its source. */
export type ImportSourceFault =
  | "IMPORT_SOURCE_MISSING"
  | "IMPORT_SOURCE_ACCESS_DENIED"
  | "IMPORT_SOURCE_SHARE_NOT_CONNECTED"
  | "IMPORT_SOURCE_HOST_UNREACHABLE"
  | "IMPORT_SOURCE_CONNECTION_REFUSED"
  | "IMPORT_SOURCE_TIMED_OUT"
  | "IMPORT_SOURCE_CONNECTION_LOST"
  | "IMPORT_SOURCE_SIGN_IN_REFUSED"
  | "IMPORT_SOURCE_SHARE_NOT_FOUND"
  | "IMPORT_SOURCE_FOLDER_SHARED"
  | "IMPORT_SOURCE_FILES_NOT_REPORTED"
  | "IMPORT_SOURCE_UNREADABLE";

export type ImportRecord = {
  id: string;
  sourceSystem: string;
  sourceRef: string;
  sourceTitle: string | null;
  facet: Facet | null;
  importType: ImportType;
  status: ImportRecordStatus;
  errorMessage: string | null;
  decision: ImportDecision | null;
  skipReason: ImportSkipReason | null;
  sourceFault?: ImportSourceFault | null;
  titleId: string | null;
  sourcePath: string | null;
  destPath: string | null;
  startedAt: string | null;
  finishedAt: string | null;
  createdAt: string;
};
