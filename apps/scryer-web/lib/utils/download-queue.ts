import type {
  DownloadActivityStatus,
  DownloadClientFilterOption,
  DownloadImportStatus,
  DownloadQueueItem,
} from "@/lib/types";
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

function queueStateSortRank(state: string | null | undefined): number {
  switch (normalizeQueueState(state)) {
    case "downloading":
    case "verifying":
    case "repairing":
    case "extracting":
      return 0;
    case "queued":
      return 1;
    case "paused":
      return 2;
    case "import_pending":
    case "importpending":
    case "completed":
      return 3;
    // Both states want the operator's attention, so they sort together at the
    // end; only their handling differs.
    case "warning":
    case "failed":
      return 4;
    default:
      return 5;
  }
}

export function normalizeQueueState(state: string | null | undefined): string {
  return (state ?? "").trim().toLowerCase();
}

export function isActiveQueueState(state: string | null | undefined): boolean {
  const normalized = normalizeQueueState(state);
  return (
    normalized === "downloading" ||
    normalized === "queued" ||
    normalized === "paused" ||
    normalized === "verifying" ||
    normalized === "repairing" ||
    normalized === "extracting"
  );
}

export function isHistoryQueueState(state: string | null | undefined): boolean {
  const normalized = normalizeQueueState(state);
  return (
    normalized === "completed" ||
    normalized === "failed" ||
    normalized === "import_pending" ||
    normalized === "importpending"
  );
}

export function isTransientQueueDisplayState(
  displayState: string | null | undefined,
): boolean {
  switch (normalizeQueueState(displayState)) {
    case "queued":
    case "downloading":
    case "paused":
    case "post_processing":
    case "importing":
    case "import_pending":
      return true;
    default:
      return false;
  }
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

  const leftState = normalizeQueueState(left.state);
  if (
    leftState === "downloading" ||
    leftState === "verifying" ||
    leftState === "repairing" ||
    leftState === "extracting"
  ) {
    return (
      right.progressPercent - left.progressPercent ||
      left.id.localeCompare(right.id)
    );
  }

  if (leftState === "queued" || leftState === "paused") {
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

function transientQueueStateRank(
  displayState: string | null | undefined,
): number {
  // `warning` ranks with the terminal states: a client that starts reporting a
  // problem is the fresher, more specific observation, exactly as `failed` was
  // before it had its own state — without a rank here the merge keeps the stale
  // downloading row and the badge never catches up. `warning` deliberately
  // stays out of `isTransientQueueDisplayState`: a warned row that disappears
  // from the authoritative list is gone, and must not be resurrected.
  switch (normalizeQueueState(displayState)) {
    case "completed":
    case "failed":
    case "remove_failed":
    case "import_failed":
    case "import_blocked":
    case "warning":
      return 6;
    case "import_pending":
      return 5;
    case "importing":
      return 4;
    case "post_processing":
      return 3;
    case "downloading":
      return 2;
    case "queued":
      return 1;
    case "paused":
      return 0;
    default:
      return -1;
  }
}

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

  const authoritativeRank = transientQueueStateRank(authoritative.displayState);
  const previousRank = transientQueueStateRank(previous.displayState);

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
    transientQueueStateRank(previous.displayState) >
    transientQueueStateRank(authoritative.displayState)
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

/** Import refusals that block a download for reconciliation. */
const IMPORT_ATTENTION_REFUSAL_KEYS: Readonly<Record<string, string>> = {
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
  IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE:
    "error.reason.IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE",
  IMPORT_DESTINATION_PARENT_CHANGED:
    "error.reason.IMPORT_DESTINATION_PARENT_CHANGED",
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
  return Object.hasOwn(IMPORT_ATTENTION_REFUSAL_KEYS, code)
    ? IMPORT_ATTENTION_REFUSAL_KEYS[code]
    : null;
}

/** Scryer's own verdicts on a download that has not been imported. */
const DOWNLOAD_FAILURE_KEYS: Readonly<Record<string, string>> = {
  DOWNLOAD_FAILURE_STALLED: "error.reason.DOWNLOAD_FAILURE_STALLED",
  DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT:
    "error.reason.DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT",
};

const QUEUE_ATTENTION_REASON_KEYS: Readonly<Record<string, string>> = {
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
  const key =
    code && Object.hasOwn(QUEUE_ATTENTION_REASON_KEYS, code)
      ? QUEUE_ATTENTION_REASON_KEYS[code]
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

export function isPostProcessingReason(
  reason: string | null | undefined,
): boolean {
  if (!reason) return false;
  const normalized = reason.toUpperCase();
  return (
    normalized.includes("PP_QUEUED") ||
    normalized.includes("POSTPROCESSING") ||
    normalized.includes("UNPACKING") ||
    normalized.includes("REPAIRING") ||
    normalized.includes("VERIFYING") ||
    normalized.includes("RENAMING") ||
    normalized.includes("MOVING") ||
    normalized.includes("EXECUTING_SCRIPT")
  );
}

export function deriveDownloadQueueDisplayState(
  queueItem: DownloadQueueDisplayStateInput,
): string {
  const stateKey = normalizeQueueState(queueItem.state);
  const trackedStateKey = normalizeQueueState(queueItem.trackedState);
  const failureReason = buildQueueStatusDetail(queueItem);
  const importStatusKey = normalizeQueueState(queueItem.importStatus);
  const deleteStatusKey = normalizeQueueState(queueItem.deleteStatus);

  if (deleteStatusKey === "queued" || deleteStatusKey === "running") {
    return "removing";
  }

  if (deleteStatusKey === "failed") {
    return "remove_failed";
  }

  if (stateKey === "failed") {
    return "failed";
  }

  if (
    importStatusKey === "pending" ||
    importStatusKey === "running" ||
    importStatusKey === "processing"
  ) {
    return "importing";
  }

  // Mirrors the server: an import record on a download Scryer already settled
  // is history, not something left to import.
  if (
    importStatusKey === "skipped" &&
    trackedStateKey === "imported" &&
    stateKey !== "warning"
  ) {
    return "completed";
  }
  if (
    (importStatusKey === "failed" || importStatusKey === "skipped") &&
    trackedStateKey === "failed"
  ) {
    return "failed";
  }

  if (
    (importStatusKey === "failed" || importStatusKey === "skipped") &&
    (trackedStateKey === "import_blocked" ||
      stateKey === "completed" ||
      stateKey === "import_pending")
  ) {
    return "import_failed";
  }

  if (
    trackedStateKey === "import_blocked" ||
    trackedStateKey === "import_pending"
  ) {
    return trackedStateKey;
  }

  const canDeriveBlockedState =
    trackedStateKey.length === 0 &&
    failureReason.length > 0 &&
    (stateKey === "completed" || stateKey === "import_pending") &&
    (importStatusKey === "skipped" || importStatusKey === "failed");
  if (canDeriveBlockedState) {
    return "import_blocked";
  }

  if (
    stateKey === "extracting" ||
    stateKey === "verifying" ||
    stateKey === "repairing"
  ) {
    return "post_processing";
  }

  if (
    stateKey === "downloading" &&
    isPostProcessingReason(queueItem.attentionReason)
  ) {
    return "post_processing";
  }

  return stateKey;
}

export function isManualImportRequiredQueueItem(
  queueItem: DownloadQueueDisplayStateInput,
): boolean {
  const state = deriveDownloadQueueDisplayState(queueItem);
  return state === "import_blocked" || state === "import_failed";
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
