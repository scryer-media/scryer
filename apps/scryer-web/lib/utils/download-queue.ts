import type {
  DownloadActivityStatus,
  DownloadClientFilterOption,
  DownloadDisplayState,
  DownloadImportStatus,
  DownloadQueueItem,
  DownloadQueueState,
} from "@/lib/types";
import type { KnownDownloadAttentionReasonCode } from "@/lib/constants/download-attention-reasons";
import type { Translate } from "@/components/root/types";
import {
  MEDIA_REFUSAL_KEYS,
  containerTruncatedDetail,
} from "./media-error-message.ts";
import { importSourceFaultLabelKey } from "./import-source-fault.ts";
import { HTTP_RELEASE_REFUSAL_KEYS } from "./http-release-error-message.ts";
import { TORBOX_REFUSAL_KEYS } from "./torbox-error-message.ts";

export function importRetrySucceeded(
  result: { decision?: string; skipReason?: string | null } | null | undefined,
): boolean {
  return (
    result?.decision === "IMPORTED" ||
    (result?.decision === "SKIPPED" && result.skipReason === "ALREADY_IMPORTED")
  );
}

export type DownloadQueueDisplayStateInput = Pick<
  DownloadQueueItem,
  | "state"
  | "attentionReason"
  | "attentionReasonCode"
  | "attentionDeclaredExtent"
  | "attentionSourceFault"
  | "importStatus"
  | "importErrorMessage"
  | "deleteStatus"
  | "deleteErrorMessage"
  | "trackedState"
  | "trackedStatusMessages"
>;

type QueueItemValueKey = Exclude<
  keyof DownloadQueueItem,
  | "trackedStatusMessages"
  | "queueScope"
  | "heldImportSources"
  | "attentionDeclaredExtent"
>;

const QUEUE_ITEM_VALUE_KEYS: readonly QueueItemValueKey[] = [
  "id",
  "titleId",
  "episodeId",
  "titleName",
  "facet",
  "isScryerOrigin",
  "sourceProvider",
  "clientId",
  "clientName",
  "clientType",
  "state",
  "displayState",
  "progressPercent",
  "importTransferPhase",
  "importTransferBytes",
  "importTransferTotalBytes",
  "importTransferStartedAt",
  "importTransferUpdatedAt",
  "sizeBytes",
  "remainingSeconds",
  "queuedAt",
  "lastUpdatedAt",
  "attentionRequired",
  "attentionReason",
  "attentionReasonCode",
  "attentionSourceFault",
  "downloadClientItemId",
  "downloadId",
  "passwordFailureCode",
  "passwordRetryImportId",
  "importStatus",
  "importErrorCode",
  "importErrorMessage",
  "importedAt",
  "deleteStatus",
  "deleteErrorMessage",
  "trackedState",
  "trackedStatus",
  "trackedMatchType",
  "seedingState",
  "seedRatio",
  "seedRatioGoal",
  "seedTimeSeconds",
  "seedTimeGoalSeconds",
  "isPrivate",
];

export function sameDownloadQueueItem(
  current: DownloadQueueItem,
  next: DownloadQueueItem,
): boolean {
  const currentStatusMessages = current.trackedStatusMessages ?? [];
  const nextStatusMessages = next.trackedStatusMessages ?? [];
  return (
    current === next ||
    (QUEUE_ITEM_VALUE_KEYS.every((key) => current[key] === next[key]) &&
      currentStatusMessages.length === nextStatusMessages.length &&
      currentStatusMessages.every(
        (message, index) => message === nextStatusMessages[index],
      ) &&
      JSON.stringify(current.queueScope) === JSON.stringify(next.queueScope) &&
      JSON.stringify(current.heldImportSources ?? null) ===
        JSON.stringify(next.heldImportSources ?? null) &&
      JSON.stringify(current.attentionDeclaredExtent ?? null) ===
        JSON.stringify(next.attentionDeclaredExtent ?? null))
  );
}

export function reconcileDownloadQueueItems(
  current: DownloadQueueItem[],
  next: readonly DownloadQueueItem[],
): DownloadQueueItem[] {
  if (current.length === 0) {
    return [...next];
  }

  const currentByIdentity = new Map(
    current.map((item) => [downloadQueueItemIdentityKey(item), item]),
  );
  let changed = current.length !== next.length;
  const reconciled = next.map((item, index) => {
    const currentItem = currentByIdentity.get(
      downloadQueueItemIdentityKey(item),
    );
    if (currentItem && sameDownloadQueueItem(currentItem, item)) {
      if (current[index] !== currentItem) {
        changed = true;
      }
      return currentItem;
    }

    changed = true;
    return item;
  });

  return changed ? reconciled : current;
}

export function downloadQueueItemIdentityKey(
  item: Pick<
    DownloadQueueItem,
    "id" | "clientId" | "clientType" | "downloadClientItemId"
  >,
): string {
  if (!item.clientType.trim() && !item.downloadClientItemId.trim()) {
    return item.id;
  }

  if (item.clientId.trim()) {
    return `${item.clientId}::${item.downloadClientItemId}`;
  }

  return `${item.clientType}::${item.downloadClientItemId}`;
}

function parseQueueSortTimestamp(value: string | null | undefined): number {
  const parsed = Date.parse(value ?? "");
  return Number.isFinite(parsed) ? parsed : 0;
}

/**
 * Rows sort by what the client is doing. `WARNING` and `FAILED` both want the
 * operator's attention, so they sort together at the end; only their handling
 * differs.
 */
const QUEUE_STATE_SORT_RANK: Record<DownloadQueueState, number> = {
  DOWNLOADING: 0,
  VERIFYING: 0,
  REPAIRING: 0,
  EXTRACTING: 0,
  QUEUED: 1,
  PAUSED: 2,
  IMPORT_PENDING: 3,
  COMPLETED: 3,
  WARNING: 4,
  FAILED: 4,
};

/** Where a state this client does not know sorts: after every known one. */
const UNKNOWN_QUEUE_STATE_SORT_RANK = 5;

function queueStateSortRank(state: DownloadQueueState): number {
  return QUEUE_STATE_SORT_RANK[state] ?? UNKNOWN_QUEUE_STATE_SORT_RANK;
}

/** Whether the client is done with a download in this state. */
export function isHistoryQueueState(state: DownloadQueueState): boolean {
  switch (state) {
    case "COMPLETED":
    case "FAILED":
    case "IMPORT_PENDING":
      return true;
    case "QUEUED":
    case "DOWNLOADING":
    case "VERIFYING":
    case "REPAIRING":
    case "EXTRACTING":
    case "PAUSED":
    case "WARNING":
      return false;
    default:
      return unknownQueueState(state, false);
  }
}

/** What to answer for a state only a newer server knows. */
function unknownQueueState<T>(_state: never, answer: T): T {
  return answer;
}

/** States a row passes through, which the merges keep until superseded. */
const TRANSIENT_DISPLAY_STATE: Record<DownloadDisplayState, boolean> = {
  QUEUED: true,
  DOWNLOADING: true,
  PAUSED: true,
  POST_PROCESSING: true,
  IMPORTING: true,
  IMPORT_PENDING: true,
  COMPLETED: false,
  IMPORTED_SEEDING: false,
  FAILED: false,
  WARNING: false,
  IMPORT_BLOCKED: false,
  IMPORT_FAILED: false,
  IGNORED: false,
  REMOVING: false,
  REMOVE_FAILED: false,
  UNKNOWN: false,
};

export function isTransientQueueDisplayState(
  displayState: DownloadDisplayState,
): boolean {
  return TRANSIENT_DISPLAY_STATE[displayState];
}

export function compareDownloadQueueItems(
  left: DownloadQueueItem,
  right: DownloadQueueItem,
): number {
  const leftRank = queueStateSortRank(left.state);
  const rightRank = queueStateSortRank(right.state);
  if (leftRank !== rightRank) {
    return leftRank - rightRank;
  }

  if (leftRank === QUEUE_STATE_SORT_RANK.DOWNLOADING) {
    return (
      right.progressPercent - left.progressPercent ||
      left.id.localeCompare(right.id)
    );
  }

  if (left.state === "QUEUED" || left.state === "PAUSED") {
    return (
      parseQueueSortTimestamp(left.queuedAt) -
        parseQueueSortTimestamp(right.queuedAt) ||
      left.id.localeCompare(right.id)
    );
  }

  return (
    parseQueueSortTimestamp(right.lastUpdatedAt) -
      parseQueueSortTimestamp(left.lastUpdatedAt) ||
    left.id.localeCompare(right.id)
  );
}

export function sortDownloadQueueItems(
  items: DownloadQueueItem[],
): DownloadQueueItem[] {
  return [...items].sort(compareDownloadQueueItems);
}

function queueItemRecencyValue(
  item: Pick<DownloadQueueItem, "lastUpdatedAt" | "queuedAt">,
): number {
  return (
    parseQueueSortTimestamp(item.lastUpdatedAt) ||
    parseQueueSortTimestamp(item.queuedAt)
  );
}

/**
 * How far along a display state is, for the merges to keep the later of two
 * observations.
 *
 * `WARNING` ranks with the terminal states: a client that starts reporting a
 * problem is the fresher, more specific observation, exactly as `FAILED` was
 * before it had its own state. Without a rank here the merge keeps the stale
 * downloading row and the badge never catches up. `WARNING` deliberately
 * stays out of `isTransientQueueDisplayState`: a warned row that disappears
 * from the authoritative list is gone, and must not be resurrected.
 */
const TRANSIENT_QUEUE_STATE_RANK: Record<DownloadDisplayState, number> = {
  COMPLETED: 6,
  FAILED: 6,
  REMOVE_FAILED: 6,
  IMPORT_FAILED: 6,
  IMPORT_BLOCKED: 6,
  WARNING: 6,
  IMPORT_PENDING: 5,
  IMPORTING: 4,
  POST_PROCESSING: 3,
  DOWNLOADING: 2,
  QUEUED: 1,
  PAUSED: 0,
  IMPORTED_SEEDING: -1,
  IGNORED: -1,
  REMOVING: -1,
  UNKNOWN: -1,
};

function fillMissingQueueItemFields(
  primary: DownloadQueueItem,
  secondary: DownloadQueueItem,
): DownloadQueueItem {
  const primaryHasImportOverlay = primary.importStatus !== null;
  return {
    ...primary,
    titleId: primary.titleId ?? secondary.titleId,
    episodeId: primary.episodeId ?? secondary.episodeId,
    titleName:
      primary.titleName.trim().length > 0
        ? primary.titleName
        : secondary.titleName,
    facet: primary.facet ?? secondary.facet,
    isScryerOrigin: primary.isScryerOrigin || secondary.isScryerOrigin,
    clientId:
      primary.clientId.trim().length > 0
        ? primary.clientId
        : secondary.clientId,
    clientName:
      primary.clientName.trim().length > 0
        ? primary.clientName
        : secondary.clientName,
    clientType:
      primary.clientType.trim().length > 0
        ? primary.clientType
        : secondary.clientType,
    sizeBytes: primary.sizeBytes ?? secondary.sizeBytes,
    remainingSeconds: primary.remainingSeconds ?? secondary.remainingSeconds,
    queuedAt: primary.queuedAt ?? secondary.queuedAt,
    lastUpdatedAt: primary.lastUpdatedAt ?? secondary.lastUpdatedAt,
    attentionRequired: primary.attentionRequired || secondary.attentionRequired,
    attentionReason: primary.attentionReason ?? secondary.attentionReason,
    attentionReasonCode:
      primary.attentionReasonCode ?? secondary.attentionReasonCode,
    attentionDeclaredExtent:
      primary.attentionDeclaredExtent ?? secondary.attentionDeclaredExtent,
    attentionSourceFault:
      primary.attentionSourceFault ?? secondary.attentionSourceFault,
    importStatus: primary.importStatus ?? secondary.importStatus,
    importTransferPhase: primaryHasImportOverlay
      ? primary.importTransferPhase
      : (primary.importTransferPhase ?? secondary.importTransferPhase),
    importTransferBytes: primaryHasImportOverlay
      ? primary.importTransferBytes
      : (primary.importTransferBytes ?? secondary.importTransferBytes),
    importTransferTotalBytes: primaryHasImportOverlay
      ? primary.importTransferTotalBytes
      : (primary.importTransferTotalBytes ??
        secondary.importTransferTotalBytes),
    importTransferStartedAt: primaryHasImportOverlay
      ? primary.importTransferStartedAt
      : (primary.importTransferStartedAt ?? secondary.importTransferStartedAt),
    importTransferUpdatedAt: primaryHasImportOverlay
      ? primary.importTransferUpdatedAt
      : (primary.importTransferUpdatedAt ?? secondary.importTransferUpdatedAt),
    importErrorCode: primary.importErrorCode ?? secondary.importErrorCode,
    importErrorMessage:
      primary.importErrorMessage ?? secondary.importErrorMessage,
    importedAt: primary.importedAt ?? secondary.importedAt,
    deleteStatus: primary.deleteStatus ?? secondary.deleteStatus,
    deleteErrorMessage:
      primary.deleteErrorMessage ?? secondary.deleteErrorMessage,
    trackedState: primary.trackedState ?? secondary.trackedState,
    trackedStatus: primary.trackedStatus ?? secondary.trackedStatus,
    trackedStatusMessages:
      primary.trackedStatusMessages.length > 0
        ? primary.trackedStatusMessages
        : secondary.trackedStatusMessages,
    trackedMatchType: primary.trackedMatchType ?? secondary.trackedMatchType,
    // A present observation always wins and an absent one inherits the last
    // known value, matching how the tracker retains seeding observations
    // server-side: a row that blinks to "unknown" between two sources would
    // make the badge and the numbers flicker on every poll.
    seedingState: primary.seedingState ?? secondary.seedingState,
    seedRatio: primary.seedRatio ?? secondary.seedRatio,
    seedRatioGoal: primary.seedRatioGoal ?? secondary.seedRatioGoal,
    seedTimeSeconds: primary.seedTimeSeconds ?? secondary.seedTimeSeconds,
    seedTimeGoalSeconds:
      primary.seedTimeGoalSeconds ?? secondary.seedTimeGoalSeconds,
    isPrivate: primary.isPrivate ?? secondary.isPrivate,
    queueScope: primary.queueScope ?? secondary.queueScope,
  };
}

function shouldPreferPreviousTransientItem(
  authoritative: DownloadQueueItem,
  previous: DownloadQueueItem,
): boolean {
  if (!isTransientQueueDisplayState(previous.displayState)) {
    return false;
  }

  const authoritativeRank =
    TRANSIENT_QUEUE_STATE_RANK[authoritative.displayState];
  const previousRank = TRANSIENT_QUEUE_STATE_RANK[previous.displayState];

  if (authoritativeRank > previousRank) {
    return false;
  }

  if (previousRank > authoritativeRank) {
    return true;
  }

  const authoritativeRecency = queueItemRecencyValue(authoritative);
  const previousRecency = queueItemRecencyValue(previous);
  if (previousRecency > authoritativeRecency) {
    return true;
  }
  if (authoritativeRecency > previousRecency) {
    return false;
  }

  if (previous.progressPercent > authoritative.progressPercent) {
    return true;
  }
  if (authoritative.progressPercent > previous.progressPercent) {
    return false;
  }

  return (
    TRANSIENT_QUEUE_STATE_RANK[previous.displayState] >
    TRANSIENT_QUEUE_STATE_RANK[authoritative.displayState]
  );
}

export function mergeLiveQueueItems(
  liveItems: DownloadQueueItem[],
  previousItems: DownloadQueueItem[],
): DownloadQueueItem[] {
  const previousById = new Map(
    previousItems.map((item) => [downloadQueueItemIdentityKey(item), item]),
  );
  const merged = liveItems.map((item) => {
    const previous = previousById.get(downloadQueueItemIdentityKey(item));
    return previous ? fillMissingQueueItemFields(item, previous) : item;
  });

  return sortDownloadQueueItems(merged);
}

export function mergeAuthoritativeQueueItems(
  authoritativeItems: DownloadQueueItem[],
  previousItems: DownloadQueueItem[],
): DownloadQueueItem[] {
  const previousById = new Map(
    previousItems.map((item) => [downloadQueueItemIdentityKey(item), item]),
  );
  const authoritativeById = new Map(
    authoritativeItems.map((item) => [
      downloadQueueItemIdentityKey(item),
      item,
    ]),
  );
  const merged = authoritativeItems.map((item) => {
    const previous = previousById.get(downloadQueueItemIdentityKey(item));
    if (!previous) {
      return item;
    }
    if (shouldPreferPreviousTransientItem(item, previous)) {
      return fillMissingQueueItemFields(previous, item);
    }
    return item;
  });

  for (const item of previousItems) {
    if (
      isTransientQueueDisplayState(item.displayState) &&
      !authoritativeById.has(downloadQueueItemIdentityKey(item))
    ) {
      merged.push(item);
    }
  }

  return sortDownloadQueueItems(merged);
}

type AttentionReasonKeys = Readonly<
  Partial<Record<KnownDownloadAttentionReasonCode, string>>
>;

/** The i18n key a table holds for a code, or null for a code it does not hold. */
function attentionReasonKey(
  keys: AttentionReasonKeys,
  code: string,
): string | null {
  return Object.hasOwn(keys, code)
    ? (keys[code as KnownDownloadAttentionReasonCode] ?? null)
    : null;
}

/** Import refusals that block a download for reconciliation. */
const IMPORT_ATTENTION_REFUSAL_KEYS: AttentionReasonKeys = {
  IMPORT_DESTINATION_IS_SOURCE: "error.reason.IMPORT_DESTINATION_IS_SOURCE",
  IMPORT_DESTINATION_ALIAS_UNKNOWN:
    "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN",
  IMPORT_DOWNLOAD_NO_LONGER_TRACKED:
    "error.reason.IMPORT_DOWNLOAD_NO_LONGER_TRACKED",
  // On a queue row the download waits for another grab of its client job.
  IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED: "queue.attention.importWaitsForOther",
  IMPORT_RETRY_LIMIT_REACHED: "error.reason.IMPORT_RETRY_LIMIT_REACHED",
  IMPORT_UPGRADE_PREPARATION_FAILED:
    "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED",
  IMPORT_DESTINATION_OTHER_QUALITY_PROFILE:
    "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE",
  IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE:
    "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE",
  IMPORT_QUALITY_PROFILE_NOT_ON_TITLE:
    "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE",
  IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE:
    "error.reason.IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE",
  IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER:
    "error.reason.IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER",
  IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE:
    "error.reason.IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE",
  IMPORT_DESTINATION_PARENT_CHANGED:
    "error.reason.IMPORT_DESTINATION_PARENT_CHANGED",
  IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE:
    "error.reason.IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE",
  IMPORT_DISC_TITLE_UNCLEAR: "error.reason.IMPORT_DISC_TITLE_UNCLEAR",
  IMPORT_DISC_STREAMS_UNCLEAR: "error.reason.IMPORT_DISC_STREAMS_UNCLEAR",
  IMPORT_DISC_SCRAMBLED: "error.reason.IMPORT_DISC_SCRAMBLED",
  IMPORT_DISC_NAVIGATION_INCOMPLETE:
    "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE",
  IMPORT_DISC_MULTI_ANGLE: "error.reason.IMPORT_DISC_MULTI_ANGLE",
  IMPORT_DISC_BDJ_UNRESOLVED: "error.reason.IMPORT_DISC_BDJ_UNRESOLVED",
  IMPORT_DISC_STILL_OR_INTERACTIVE:
    "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE",
  IMPORT_DISC_FORMAT_UNSUPPORTED: "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED",
  IMPORT_DISC_REMUX_QUEUED: "error.reason.IMPORT_DISC_REMUX_QUEUED",
  IMPORT_DISC_REMUX_ENDED: "error.reason.IMPORT_DISC_REMUX_ENDED",
  IMPORT_DISC_NO_REMUX_POLICY: "error.reason.IMPORT_DISC_NO_REMUX_POLICY",
  IMPORT_DISC_SEAM_UNALIGNED: "error.reason.IMPORT_DISC_SEAM_UNALIGNED",
  IMPORT_DISC_LAYOUT_TOO_LARGE: "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE",
  IMPORT_DISC_DOLBY_VISION_UNCLEAR:
    "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR",
  IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX:
    "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX",
  IMPORT_DISC_OTHER_TITLE_QUEUED: "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED",
  IMPORT_DISC_TITLE_ALREADY_PLACED:
    "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED",
  IMPORT_DISC_TRANSCODING_DISABLED:
    "error.reason.IMPORT_DISC_TRANSCODING_DISABLED",
  IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD:
    "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD",
  MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST:
    "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST",
  ARCHIVE_EXTRACTION_IN_PROGRESS: "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS",
  ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED:
    "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED",
  ARCHIVE_EXTRACTION_WAITING: "error.reason.ARCHIVE_EXTRACTION_WAITING",
  ARCHIVE_EXTRACTION_BLOCKED: "error.reason.ARCHIVE_EXTRACTION_BLOCKED",
  ARCHIVE_EXTRACTION_HELD: "error.reason.ARCHIVE_EXTRACTION_HELD",
  ARCHIVE_EXTRACTION_FAILED: "error.reason.ARCHIVE_EXTRACTION_FAILED",
  ARCHIVE_EXTRACTION_TIMED_OUT: "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT",
};

/** The i18n key for an import hold's reason code, or null for a code the web does not know. */
export function importHoldReasonKey(code: string): string | null {
  return attentionReasonKey(IMPORT_ATTENTION_REFUSAL_KEYS, code);
}

/** Scryer's own verdicts on a download that has not been imported. */
const DOWNLOAD_FAILURE_KEYS: AttentionReasonKeys = {
  DOWNLOAD_FAILURE_STALLED: "error.reason.DOWNLOAD_FAILURE_STALLED",
  DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT:
    "error.reason.DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT",
};

const QUEUE_ATTENTION_REASON_KEYS: AttentionReasonKeys = {
  ...HTTP_RELEASE_REFUSAL_KEYS,
  ...TORBOX_REFUSAL_KEYS,
  ...MEDIA_REFUSAL_KEYS,
  ...IMPORT_ATTENTION_REFUSAL_KEYS,
  ...DOWNLOAD_FAILURE_KEYS,
  download_password_retry: "queue.attention.downloadPasswordRetry",
};

export function buildQueueStatusDetail(
  queueItem: DownloadQueueDisplayStateInput,
  t?: Translate,
): string {
  const sourceFaultKey = importSourceFaultLabelKey(
    queueItem.attentionSourceFault,
  );
  // An unreadable source is the whole reason of its hold, so its label
  // replaces the server's sentences for the same condition.
  if (sourceFaultKey && t) {
    return Array.from(
      new Set(
        [t(sourceFaultKey), queueItem.deleteErrorMessage?.trim()].filter(
          (value): value is string => Boolean(value),
        ),
      ),
    ).join("\n");
  }
  const reason = queueItem.attentionReason;
  const code = queueItem.attentionReasonCode;
  const key = code
    ? attentionReasonKey(QUEUE_ATTENTION_REASON_KEYS, code)
    : null;
  const truncated =
    code === "MEDIA_PROBE_CONTAINER_TRUNCATED" && t
      ? containerTruncatedDetail(queueItem.attentionDeclaredExtent, t)
      : null;
  const messages = [
    // A refusal the web translates replaces the client's own status lines;
    // other attention codes keep them (the password-retry hint is additive).
    ...(code &&
    t &&
    (Object.hasOwn(HTTP_RELEASE_REFUSAL_KEYS, code) ||
      Object.hasOwn(TORBOX_REFUSAL_KEYS, code) ||
      Object.hasOwn(MEDIA_REFUSAL_KEYS, code) ||
      Object.hasOwn(DOWNLOAD_FAILURE_KEYS, code) ||
      Object.hasOwn(IMPORT_ATTENTION_REFUSAL_KEYS, code))
      ? []
      : (queueItem.trackedStatusMessages ?? [])),
    truncated ?? (key && t ? t(key) : reason),
    queueItem.deleteErrorMessage,
    code &&
    t &&
    (Object.hasOwn(MEDIA_REFUSAL_KEYS, code) ||
      Object.hasOwn(IMPORT_ATTENTION_REFUSAL_KEYS, code))
      ? null
      : queueItem.importErrorMessage,
  ]
    .map((value) => value?.trim())
    .filter((value): value is string => Boolean(value));

  return Array.from(new Set(messages)).join("\n");
}

/** The import error of a row: the source fault's label, or the server's sentence. */
export function importErrorText(
  queueItem: Pick<
    DownloadQueueItem,
    "attentionSourceFault" | "importErrorMessage"
  >,
  t: Translate,
): string | null {
  const key = importSourceFaultLabelKey(queueItem.attentionSourceFault);
  return key ? t(key) : queueItem.importErrorMessage;
}

/** The display state a row's own fields add up to, as the server derives it. */
function deriveDownloadQueueDisplayState(
  queueItem: DownloadQueueDisplayStateInput,
): DownloadDisplayState {
  const { state, trackedState, importStatus, deleteStatus } = queueItem;

  if (deleteStatus === "QUEUED" || deleteStatus === "RUNNING") {
    return "REMOVING";
  }

  if (deleteStatus === "FAILED") {
    return "REMOVE_FAILED";
  }

  if (state === "FAILED") {
    return "FAILED";
  }

  if (
    importStatus === "PENDING" ||
    importStatus === "RUNNING" ||
    importStatus === "PROCESSING"
  ) {
    return "IMPORTING";
  }

  // Mirrors the server: an import record on a download Scryer already settled
  // is history, not something left to import.
  if (
    importStatus === "SKIPPED" &&
    trackedState === "IMPORTED" &&
    state !== "WARNING"
  ) {
    return "COMPLETED";
  }
  const importStopped = importStatus === "FAILED" || importStatus === "SKIPPED";
  if (importStopped && trackedState === "FAILED") {
    return "FAILED";
  }

  if (
    importStopped &&
    (trackedState === "IMPORT_BLOCKED" ||
      state === "COMPLETED" ||
      state === "IMPORT_PENDING")
  ) {
    return "IMPORT_FAILED";
  }

  if (trackedState === "IMPORT_BLOCKED" || trackedState === "IMPORT_PENDING") {
    return trackedState;
  }

  switch (state) {
    case "EXTRACTING":
    case "VERIFYING":
    case "REPAIRING":
      return "POST_PROCESSING";
    case "QUEUED":
    case "DOWNLOADING":
    case "PAUSED":
    case "COMPLETED":
    case "IMPORT_PENDING":
    case "WARNING":
      return state;
    default:
      return unknownQueueState(state, "UNKNOWN");
  }
}

export function isManualImportRequiredQueueItem(
  queueItem: DownloadQueueDisplayStateInput,
): boolean {
  const state = deriveDownloadQueueDisplayState(queueItem);
  return state === "IMPORT_BLOCKED" || state === "IMPORT_FAILED";
}

export const IMPORT_ATTENTION_STATUSES: DownloadImportStatus[] = [
  "PENDING",
  "BLOCKED",
  "FAILED",
];

export function downloadQueueClientFilterKey(
  item: Pick<DownloadQueueItem, "id" | "clientId" | "clientType">,
): string {
  const clientId = item.clientId.trim();
  if (clientId.length > 0) {
    return clientId;
  }

  const clientType = item.clientType.trim();
  if (clientType.length > 0) {
    return clientType.toLowerCase();
  }

  return item.id;
}

export function collectDownloadClientFilterOptions(
  items: DownloadQueueItem[],
): DownloadClientFilterOption[] {
  const seen = new Set<string>();
  const clients: DownloadClientFilterOption[] = [];

  for (const item of items) {
    const clientId = downloadQueueClientFilterKey(item);
    if (seen.has(clientId)) {
      continue;
    }
    seen.add(clientId);

    const clientName = item.clientName.trim();
    const clientType = item.clientType.trim();
    clients.push({
      clientId,
      clientName: clientName.length > 0 ? clientName : clientType,
      clientType,
    });
  }

  return clients.sort((left, right) => {
    return (
      left.clientName.localeCompare(right.clientName, undefined, {
        sensitivity: "base",
      }) ||
      left.clientType.localeCompare(right.clientType, undefined, {
        sensitivity: "base",
      }) ||
      left.clientId.localeCompare(right.clientId, undefined, {
        sensitivity: "base",
      })
    );
  });
}

export function matchesImportStatuses(
  item: Pick<DownloadQueueItem, "displayState"> &
    Partial<Pick<DownloadQueueItem, "trackedState">>,
  statuses: DownloadImportStatus[],
): boolean {
  if (statuses.length === 0) {
    return false;
  }

  if (item.trackedState === "IMPORT_DISMISSED")
    return statuses.includes("DISMISSED");
  switch (item.displayState) {
    case "IMPORTING":
      return statuses.includes("IMPORTING");
    case "IMPORT_PENDING":
      return statuses.includes("PENDING");
    case "IMPORT_BLOCKED":
      return statuses.includes("BLOCKED");
    case "IMPORT_FAILED":
      return statuses.includes("FAILED");
    default:
      return false;
  }
}

export function matchesActivityStatuses(
  item: Pick<DownloadQueueItem, "displayState">,
  statuses: DownloadActivityStatus[],
): boolean {
  if (statuses.length === 0) {
    return false;
  }

  switch (item.displayState) {
    case "DOWNLOADING":
      return statuses.includes("DOWNLOADING");
    case "QUEUED":
      return statuses.includes("QUEUED");
    case "PAUSED":
      return statuses.includes("PAUSED");
    case "POST_PROCESSING":
      return statuses.includes("POST_PROCESSING");
    // A warned download is still live in the client, so it belongs with the
    // activity it is part of rather than with the failed history.
    case "WARNING":
      return statuses.includes("WARNING");
    default:
      return false;
  }
}
