import type { DownloadAttentionReasonCode } from "../constants/download-attention-reasons.ts";
import type { ReleaseQueueScope } from "./releases";
import type { Facet } from "./titles";

export type DownloadQueueState =
  | "QUEUED"
  | "DOWNLOADING"
  | "VERIFYING"
  | "REPAIRING"
  | "EXTRACTING"
  | "PAUSED"
  | "COMPLETED"
  | "IMPORT_PENDING"
  | "WARNING"
  | "FAILED";

export type ImportStatus =
  "PENDING" | "RUNNING" | "PROCESSING" | "COMPLETED" | "FAILED" | "SKIPPED";

export type ImportErrorCode =
  | "FILE_NOT_FOUND"
  | "EPISODE_NOT_FOUND"
  | "EPISODE_LOOKUP_FAILED"
  | "SOURCE_JOB_FAILED"
  | "POLICY_MISMATCH"
  | "IO_FAILED"
  | "PERMISSION_DENIED"
  | "DISK_FULL"
  | "SCENE_SUBTITLE_PENDING"
  | "UNKNOWN";

export type DownloadQueueDeleteStatus =
  "QUEUED" | "RUNNING" | "COMPLETED" | "FAILED";

export type TrackedDownloadState =
  | "MISSING"
  | "DOWNLOADING"
  | "IMPORT_PENDING"
  | "IMPORTING"
  | "IMPORTED"
  | "IMPORTED_SEEDING"
  | "IMPORT_BLOCKED"
  | "IMPORT_DISMISSED"
  | "FAILED_PENDING"
  | "FAILED"
  | "IGNORED";

export type TrackedDownloadStatus = "OK" | "WARNING" | "ERROR";

export type DownloadSeedingState =
  "NONE" | "SEEDING" | "GOAL_MET" | "HELD_PRIVATE" | "NEVER_REMOVE";

/** `UNKNOWN` stands for a state the server sent that this client does not know. */
export type DownloadDisplayState =
  | "QUEUED"
  | "DOWNLOADING"
  | "PAUSED"
  | "POST_PROCESSING"
  | "COMPLETED"
  | "IMPORTED_SEEDING"
  | "FAILED"
  | "WARNING"
  | "IMPORTING"
  | "IMPORT_PENDING"
  | "IMPORT_BLOCKED"
  | "IMPORT_FAILED"
  | "IGNORED"
  | "REMOVING"
  | "REMOVE_FAILED"
  | "UNKNOWN";

export type DownloadActivityFilter =
  | "ALL"
  | "DOWNLOADING"
  | "QUEUED"
  | "PAUSED"
  | "POST_PROCESSING"
  | "SEEDING"
  | "WARNING";

export type DownloadImportFilter =
  | "ALL"
  | "ATTENTION"
  | "IMPORTING"
  | "PENDING"
  | "BLOCKED"
  | "FAILED"
  | "DISMISSED";

export type DownloadActivityStatus = Exclude<DownloadActivityFilter, "ALL">;
export type DownloadImportStatus = Exclude<
  DownloadImportFilter,
  "ALL" | "ATTENTION"
>;
export type ActivitySortKey =
  "TITLE" | "CLIENT" | "STATUS" | "PROGRESS" | "SIZE";
export type SortDirection = "ASC" | "DESC";
export type SortConfig = {
  key: ActivitySortKey;
  direction: SortDirection;
};

export type TitleMatchType =
  "SUBMISSION" | "CLIENT_PARAMETER" | "TITLE_PARSE" | "ID_ONLY" | "UNMATCHED";

export type HeldImportSourcesReason =
  | "SUBTITLES_PENDING"
  | "SOURCE_CLEANUP_INCOMPLETE"
  | "UNKNOWN"
  | "ARCHIVE_EXTRACTION_FAILED";

export type HeldDownloadClientPolicy =
  "REMOVES" | "REMOVES_AFTER_SEEDING" | "KEEPS" | "UNKNOWN";

export type HeldImportSourcesSettlement =
  | "IMPORTED"
  | "AWAITING_IMPORT"
  | "UNCHANGED"
  | "UNTRACKED"
  | "UNPROVEN"
  | "NOT_SETTLED";

export type HeldWorkspacePreservedReason =
  | "NOT_OWNED"
  | "UNSAFE"
  | "HOLDS_UNIMPORTED_VIDEO"
  | "IN_USE"
  | "UNVERIFIED"
  | "REMOVAL_FAILED"
  | "DOWNLOAD_NOT_IMPORTED";

/** Held sources of a download: every import and title a release covers. */
export type HeldImportSources = {
  importId: string;
  importIds: string[];
  titleNames: string[];
  reason: HeldImportSourcesReason;
  clientPolicy: HeldDownloadClientPolicy;
};

/** Outcome of releasing a download's held sources. */
export type HeldImportSourcesReleased = {
  importId: string;
  releasedImportIds: string[];
  settlement: HeldImportSourcesSettlement;
  clientPolicy: HeldDownloadClientPolicy;
  workspaceRemoved: boolean;
  workspacesRemoved: number;
  preservedWorkspaceReasons: HeldWorkspacePreservedReason[];
  workspaceLookupIncomplete: boolean;
};

export type DownloadQueueItem = {
  id: string;
  titleId: string | null;
  episodeId: string | null;
  titleName: string;
  facet: Facet | null;
  isScryerOrigin: boolean;
  sourceProvider: string | null;
  clientId: string;
  clientName: string;
  clientType: string;
  state: DownloadQueueState;
  displayState: DownloadDisplayState;
  progressPercent: number;
  /** Whether the download client can pause this item as it stands. */
  supportsPause: boolean;
  /** Whether the download client can resume this item once it is paused. */
  supportsResume: boolean;
  importTransferPhase:
    "WAITING" | "EXTRACTING" | "COPYING" | "VERIFYING" | "FINALIZING" | null;
  importTransferBytes: number | null;
  importTransferTotalBytes: number | null;
  importTransferStartedAt: string | null;
  importTransferUpdatedAt: string | null;
  sizeBytes: number | null;
  remainingSeconds: number | null;
  queuedAt: string | null;
  lastUpdatedAt: string | null;
  attentionRequired: boolean;
  attentionReasonCode?: DownloadAttentionReasonCode | null;
  /** The structure behind a `MEDIA_PROBE_CONTAINER_TRUNCATED` hold. */
  attentionDeclaredExtent?: MediaDeclaredExtent | null;
  /** Why the import could not read the finished download. */
  attentionSourceFault?:
    import("./import-history").ImportSourceFault | null;
  attentionReason: string | null;
  passwordFailureCode?:
    "ARCHIVE_PASSWORD_REQUIRED" | "ARCHIVE_PASSWORD_OR_CORRUPTION" | null;
  passwordRetryImportId?: string | null;
  /** Held sources of this download that the viewer may release. */
  heldImportSources?: HeldImportSources | null;
  downloadClientItemId: string;
  downloadId: string | null;
  importStatus: ImportStatus | null;
  importErrorCode: ImportErrorCode | null;
  importErrorMessage: string | null;
  importedAt: string | null;
  deleteStatus: DownloadQueueDeleteStatus | null;
  deleteErrorMessage: string | null;
  trackedState: TrackedDownloadState | null;
  trackedStatus: TrackedDownloadStatus | null;
  trackedStatusMessages: string[];
  trackedMatchType: TitleMatchType | null;
  // Seeding progress. Every queue document selects these, so they are always
  // present on the wire; each is nullable because the observation, the goal and
  // the private flag are independently unknowable. `null` means "not observed"
  // and must never be rendered as zero, and `isPrivate: null` never means public.
  seedingState: DownloadSeedingState | null;
  seedRatio: number | null;
  seedRatioGoal: number | null;
  seedTimeSeconds: number | null;
  seedTimeGoalSeconds: number | null;
  isPrivate: boolean | null;
  queueScope: ReleaseQueueScope | null;
  /**
   * Which import actions this download offers. The server decides once, so the
   * activity rows, the dashboard rows and the title overviews cannot each
   * answer it differently for the same download.
   */
  importActions: DownloadImportActions;
};

/** What removing one download from its client may do with its files. */
export type DownloadRemovalOptions = {
  deleteFilesAvailable: boolean;
  /** Reason code when the files cannot be deleted with the removal. */
  deleteFilesUnavailableReason: string | null;
  /** Whether "delete downloaded files" starts ticked. */
  deleteFilesByDefault: boolean;
};

export type DownloadImportActions = {
  /** Manual import that opens the file-mapping dialog first (series, anime). */
  manualImportInteractive: boolean;
  /** Manual import that runs without the dialog (movie). */
  manualImportDirect: boolean;
  assignTitle: boolean;
  ignore: boolean;
  markFailed: boolean;
  dismissImportWarning?: boolean;
  resumeImportTracking?: boolean;
  /** Run the automatic import now instead of waiting out its retry backoff. */
  retryImportNow?: boolean;
};

export type ActiveImportStream = {
  id: string;
  importId: string;
  libraryId: string;
  /** `null` for a facet this client does not know. */
  facet: Facet | null;
  sourcePath: string;
  destinationPath: string;
  phase:
    | "QUEUED"
    | "EXTRACTING"
    | "PLACING"
    | "COPYING"
    | "VERIFYING"
    | "FINALIZING";
  bytes: number;
  totalBytes: number;
  queuedAt: string;
  startedAt: string | null;
  updatedAt: string;
  cancellable: boolean;
  cancellationRequested: boolean;
};

export type DownloadHistoryPage = {
  items: DownloadQueueItem[];
  hasMore: boolean;
  totalCount: number;
  availableClients: DownloadClientFilterOption[];
};

export type DownloadImportPage = {
  items: DownloadQueueItem[];
  hasMore: boolean;
  totalCount: number;
};

export type DownloadClientFilterOption = {
  clientId: string;
  clientName: string;
  clientType: string;
};

/** The container structure behind a declared extent. */
export type MediaExtentStructure =
  | "MATROSKA_SEGMENT"
  | "MATROSKA_SEEK_ENTRY"
  | "MP4_TOP_LEVEL_BOX"
  | "MP4_SAMPLE_TABLE"
  | "RIFF_SIZE"
  | "AVI_MOVI"
  | "AVI_INDEX"
  | "UNKNOWN";

/** A container structure that declares the file reaches further than it does. */
export type MediaDeclaredExtent = {
  structure: MediaExtentStructure;
  declaredEnd: number;
  fileLength: number;
  missingBytes: number;
};
