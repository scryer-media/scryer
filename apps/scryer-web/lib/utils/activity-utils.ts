import type { ActivitySection } from "@/components/root/types";
import type {
  DownloadDisplayState,
  DownloadQueueItem,
  DownloadQueueState,
  TitleMatchType,
  TrackedDownloadState,
} from "@/lib/types";
import { useTranslate } from "@/lib/context/translate-context";
import { buildQueueStatusDetail } from "@/lib/utils/download-queue";
import { downloadImportActions } from "@/lib/utils/manual-import-actions";
import { isWaitingForDiskSpace } from "@/lib/utils/import-row";
import { formatByteCount } from "@/lib/utils/byte-size";

export { formatByteCount };

export type TranslateFn = ReturnType<typeof useTranslate>;

export type ActivityTab = Exclude<
  ActivitySection,
  "history" | "jobs" | "optical"
>;

export const queueStateClasses: Record<DownloadDisplayState, string> = {
  QUEUED:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  DOWNLOADING:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  POST_PROCESSING:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  PAUSED:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  COMPLETED:
    "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]",
  // Imported and still seeding is a healthy post-import state, so it stays in
  // the success family that `completed` uses; the stronger border is what makes
  // it legible as its own thing rather than a warning.
  IMPORTED_SEEDING:
    "border-[var(--scry-success-border-strong)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]",
  IMPORTING:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  REMOVING:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  IMPORT_PENDING:
    "border-[rgba(var(--scry-accent-rgb),0.4)] bg-[rgba(var(--scry-accent-rgb),0.1)] text-[var(--scry-accent-text)]",
  IMPORT_BLOCKED:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  IMPORT_FAILED:
    "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
  IGNORED:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  REMOVE_FAILED:
    "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
  // A recoverable client problem: loud enough to be noticed, not dressed as a
  // dead grab.
  WARNING:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  FAILED:
    "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
  UNKNOWN: "border-border bg-muted text-card-foreground",
};

export const queueStateLabels: Record<DownloadDisplayState, string> = {
  QUEUED: "queue.state.queued",
  DOWNLOADING: "queue.state.downloading",
  POST_PROCESSING: "queue.state.postProcessing",
  PAUSED: "queue.state.paused",
  COMPLETED: "queue.state.completed",
  IMPORTED_SEEDING: "queue.state.importedSeeding",
  IMPORTING: "queue.state.importing",
  REMOVING: "queue.deleting",
  IMPORT_PENDING: "queue.state.importPending",
  IMPORT_BLOCKED: "queue.state.importBlocked",
  IMPORT_FAILED: "queue.manualImportFailed",
  IGNORED: "queue.state.ignored",
  REMOVE_FAILED: "queue.removeFailed",
  WARNING: "queue.state.warning",
  FAILED: "queue.state.failed",
  UNKNOWN: "queue.state.unknown",
};

/** Display states that ask for the operator. */
const DISPLAY_STATE_NEEDS_ATTENTION: Record<DownloadDisplayState, boolean> = {
  QUEUED: false,
  DOWNLOADING: false,
  PAUSED: false,
  POST_PROCESSING: false,
  COMPLETED: false,
  IMPORTED_SEEDING: false,
  FAILED: true,
  WARNING: true,
  IMPORTING: true,
  IMPORT_PENDING: true,
  IMPORT_BLOCKED: true,
  IMPORT_FAILED: true,
  IGNORED: false,
  REMOVING: true,
  REMOVE_FAILED: true,
  UNKNOWN: false,
};

/** What the download client itself reports that asks for the operator. */
function clientStateNeedsAttention(state: DownloadQueueState): boolean {
  return (
    state === "WARNING" || state === "FAILED" || state === "IMPORT_PENDING"
  );
}

/**
 * Whether the row's import ended by queueing a disc job that copies the
 * disc's title, which the job places when it is done.
 */
export function isQueuedDiscCopy(
  queueItem: Pick<DownloadQueueItem, "displayState" | "attentionReasonCode">,
): boolean {
  return (
    queueItem.attentionReasonCode === "IMPORT_DISC_REMUX_QUEUED" &&
    (queueItem.displayState === "IMPORT_FAILED" ||
      queueItem.displayState === "IMPORT_BLOCKED")
  );
}

export function compareStrings(left: string, right: string): number {
  return left.localeCompare(right, undefined, { sensitivity: "base" });
}

/** Where a state sorts on each tab; a state the tab does not list sorts last. */
const STATUS_RANKS: Record<
  ActivityTab,
  Partial<Record<DownloadDisplayState, number>>
> = {
  import: {
    IMPORTING: 0,
    IMPORT_PENDING: 1,
    IMPORT_BLOCKED: 2,
    IMPORT_FAILED: 3,
  },
  activity: {
    DOWNLOADING: 0,
    QUEUED: 1,
    PAUSED: 2,
    POST_PROCESSING: 3,
    WARNING: 4,
  },
};
const UNRANKED_STATUS = 99;

export function activityStatusRank(
  tab: ActivityTab,
  displayState: DownloadDisplayState,
): number {
  return STATUS_RANKS[tab][displayState] ?? UNRANKED_STATUS;
}

export type QueueRowPresentation = {
  stateKey: DownloadQueueState;
  trackedStateKey: TrackedDownloadState | null;
  trackedMatchTypeKey: TitleMatchType | null;
  displayStateKey: DownloadDisplayState;
  /** Key the status badge renders under; normally the projected display state. */
  statusBadgeKey: DownloadDisplayState;
  percent: number;
  remainingLabel: string | null;
  hasTransferProgress: boolean;
  needsManualImport: boolean;
  statusLabel: string;
  failureReason: string;
  hasStatusDetails: boolean;
  hasExpandableDetails: boolean;
  displayTitle: string;
  releaseTitle: string;
  canPause: boolean;
  canResume: boolean;
  canAssignTitle: boolean;
  canIgnore: boolean;
  canDismissImport: boolean;
  canResumeImportTracking: boolean;
  canRetryImportNow: boolean;
  canMarkFailed: boolean;
  canInteractiveManualImport: boolean;
  canDirectManualImport: boolean;
};

export function deriveQueueRowPresentation(
  queueItem: DownloadQueueItem,
  t: TranslateFn,
): QueueRowPresentation {
  const stateKey = queueItem.state;
  const trackedStateKey = queueItem.trackedState;
  const trackedMatchTypeKey = queueItem.trackedMatchType;
  const displayStateKey = queueItem.displayState;
  // A disc title whose copy a disc job runs has not failed: the job places it
  // when the copy ends, so the badge reads as an import in progress. The
  // projected state, and with it the actions, stay the server's.
  const statusBadgeKey: DownloadDisplayState = isQueuedDiscCopy(queueItem)
    ? "IMPORTING"
    : displayStateKey;
  const reportedFailureReason = buildQueueStatusDetail(queueItem, t);
  const failureReason =
    reportedFailureReason || displayStateKey !== "IMPORT_BLOCKED"
      ? reportedFailureReason
      : !queueItem.titleId
        ? t("queue.blockReasonFallbackUnassigned")
        : queueItem.facet === "SERIES" || queueItem.facet === "ANIME"
          ? t("queue.blockReasonFallbackEpisodic")
          : t("queue.blockReasonFallbackReview");
  const transferBytes = parseByteCount(queueItem.importTransferBytes);
  const transferTotalBytes = parseByteCount(queueItem.importTransferTotalBytes);
  const hasTransferProgress =
    displayStateKey === "IMPORTING" &&
    queueItem.importTransferPhase !== null &&
    transferBytes !== null &&
    transferTotalBytes !== null &&
    transferTotalBytes > 0;
  const percent = hasTransferProgress
    ? formatProgress((transferBytes / transferTotalBytes) * 100)
    : formatProgress(queueItem.progressPercent);
  const remainingLabel = hasTransferProgress
    ? `${formatByteCount(transferBytes)} / ${formatByteCount(transferTotalBytes)}`
    : formatRemainingDuration(queueItem.remainingSeconds);
  const needsManualImport =
    queueItem.attentionRequired ||
    clientStateNeedsAttention(stateKey) ||
    DISPLAY_STATE_NEEDS_ATTENTION[displayStateKey];
  const postProcessingStatusKey =
    stateKey === "VERIFYING"
      ? "queue.state.verifying"
      : stateKey === "REPAIRING"
        ? "queue.state.repairing"
        : stateKey === "EXTRACTING"
          ? "queue.state.extracting"
          : "queue.state.postProcessing";
  const statusLabel = isWaitingForDiskSpace(queueItem)
    ? t("queue.state.waitingForDiskSpace")
    : trackedStateKey === "IMPORT_DISMISSED"
      ? t("queue.state.importDismissed")
      : displayStateKey === "IGNORED"
        ? t("queue.state.ignored")
        : queueItem.importTransferPhase === "EXTRACTING"
          ? t("queue.transfer.extracting")
          : queueItem.importTransferPhase === "COPYING"
            ? t("queue.transfer.copying")
            : queueItem.importTransferPhase === "VERIFYING"
              ? t("move.checkpointState.VERIFYING")
              : queueItem.importTransferPhase === "WAITING"
                ? t("move.checkpointState.PENDING")
                : queueItem.importTransferPhase === "FINALIZING"
                  ? t("queue.transfer.finalizing")
                  : displayStateKey === "POST_PROCESSING"
                    ? t(postProcessingStatusKey)
                    : t(queueStateLabels[statusBadgeKey]);
  const hasStatusDetails =
    (stateKey === "FAILED" ||
      stateKey === "WARNING" ||
      displayStateKey === "REMOVE_FAILED" ||
      displayStateKey === "IMPORT_BLOCKED" ||
      displayStateKey === "IMPORT_FAILED") &&
    failureReason.length > 0;
  // Every action on this row comes from the server's one answer; the row no
  // longer mixes `displayState` for one button with `trackedState` for the
  // next.
  const actions = downloadImportActions(queueItem);
  const releaseTitle =
    queueItem.titleName.trim() || queueItem.downloadClientItemId.trim() || "—";
  const displayTitle = releaseTitle;
  const hasExpandableDetails =
    (displayStateKey === "IMPORT_BLOCKED" ||
      displayStateKey === "IMPORT_FAILED" ||
      displayStateKey === "REMOVE_FAILED" ||
      // The client's message is the whole point of a warning: it is what tells
      // the operator which recoverable problem to go and fix.
      displayStateKey === "WARNING") &&
    (failureReason.length > 0 || releaseTitle !== "—");

  return {
    stateKey,
    trackedStateKey,
    trackedMatchTypeKey,
    displayStateKey,
    statusBadgeKey,
    percent,
    remainingLabel,
    hasTransferProgress,
    needsManualImport,
    statusLabel,
    failureReason,
    hasStatusDetails,
    hasExpandableDetails,
    displayTitle,
    releaseTitle,
    canPause:
      queueItem.supportsPause &&
      (stateKey === "DOWNLOADING" || stateKey === "QUEUED"),
    canResume: queueItem.supportsResume && stateKey === "PAUSED",
    canAssignTitle: actions.assignTitle,
    canIgnore: actions.ignore,
    canDismissImport:
      !!queueItem.downloadId && actions.dismissImportWarning === true,
    canResumeImportTracking:
      !!queueItem.downloadId && actions.resumeImportTracking === true,
    canRetryImportNow: actions.retryImportNow === true,
    canMarkFailed: actions.markFailed,
    canInteractiveManualImport: actions.manualImportInteractive,
    canDirectManualImport: actions.manualImportDirect,
  };
}

export function downloadQueueItemRowSelectorKey(
  queueItem: DownloadQueueItem,
  fallbackKey: string,
): string {
  if (queueItem.downloadId?.trim()) {
    return queueItem.downloadId.trim();
  }

  const ownerKey = queueItem.clientId.trim() || queueItem.clientType.trim();
  const itemKey = queueItem.downloadClientItemId.trim() || queueItem.id.trim();
  const queuedAt = queueItem.queuedAt?.trim();
  const selectorParts = [ownerKey, itemKey, queuedAt].filter(Boolean);
  return selectorParts.length >= 2 ? selectorParts.join("::") : fallbackKey;
}

export function canIgnoreImportItem(queueItem: DownloadQueueItem): boolean {
  return downloadImportActions(queueItem).ignore;
}

export function canDeleteImportItem(queueItem: DownloadQueueItem): boolean {
  return (
    queueItem.displayState !== "IMPORTING" &&
    queueItem.displayState !== "REMOVING"
  );
}

export function parseByteCount(
  sizeBytes: number | string | null,
): number | null {
  if (sizeBytes === null || sizeBytes === "") {
    return null;
  }
  const bytes =
    typeof sizeBytes === "number" ? sizeBytes : Number.parseFloat(sizeBytes);
  if (!Number.isFinite(bytes) || bytes < 0) {
    return null;
  }
  return bytes;
}

export function formatBytes(sizeBytes: number | string | null): string {
  const bytes = parseByteCount(sizeBytes);
  return bytes === null ? "—" : formatByteCount(bytes);
}

export function formatProgress(progressPercent: number): number {
  if (!Number.isFinite(progressPercent)) {
    return 0;
  }
  if (progressPercent < 0) {
    return 0;
  }
  if (progressPercent > 100) {
    return 100;
  }
  return Math.round(progressPercent);
}

export function effectiveQueueItemProgress(
  queueItem: DownloadQueueItem,
): number {
  const transferBytes = parseByteCount(queueItem.importTransferBytes);
  const transferTotalBytes = parseByteCount(queueItem.importTransferTotalBytes);
  if (
    queueItem.displayState === "IMPORTING" &&
    queueItem.importTransferPhase !== null &&
    transferBytes !== null &&
    transferTotalBytes !== null &&
    transferTotalBytes > 0
  ) {
    return formatProgress((transferBytes / transferTotalBytes) * 100);
  }
  return formatProgress(queueItem.progressPercent);
}

export function formatRemainingDuration(
  remainingSeconds: number | null,
): string | null {
  if (remainingSeconds === null || !Number.isFinite(remainingSeconds)) {
    return null;
  }
  const totalSeconds = Math.max(0, Math.floor(remainingSeconds));
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, "0")}:${seconds
      .toString()
      .padStart(2, "0")}`;
  }
  return `${minutes}:${seconds.toString().padStart(2, "0")}`;
}

const PROGRESS_BAR_COLORS: Record<DownloadDisplayState, string> = {
  QUEUED: "bg-gray-400",
  DOWNLOADING: "bg-[var(--scry-info-solid)]",
  PAUSED: "bg-[var(--scry-warning-solid)]",
  POST_PROCESSING: "bg-[var(--scry-info-solid)]",
  COMPLETED: "bg-[var(--scry-success-solid)]",
  IMPORTED_SEEDING: "bg-muted-foreground",
  FAILED: "bg-[var(--scry-danger-solid)]",
  WARNING: "bg-[var(--scry-warning-solid)]",
  IMPORTING: "bg-muted-foreground",
  IMPORT_PENDING: "bg-[rgb(var(--scry-accent-rgb))]",
  IMPORT_BLOCKED: "bg-muted-foreground",
  IMPORT_FAILED: "bg-muted-foreground",
  IGNORED: "bg-muted-foreground",
  REMOVING: "bg-[var(--scry-info-solid)]",
  REMOVE_FAILED: "bg-[var(--scry-danger-solid)]",
  UNKNOWN: "bg-muted-foreground",
};

export function getProgressBarColor(
  displayState: DownloadDisplayState,
): string {
  return PROGRESS_BAR_COLORS[displayState];
}
