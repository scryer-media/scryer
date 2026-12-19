import type { ActivitySection } from "@/components/root/types";
import type { DownloadQueueItem } from "@/lib/types";
import { useTranslate } from "@/lib/context/translate-context";
import {
  buildQueueStatusDetail,
  normalizeQueueState,
} from "@/lib/utils/download-queue";
import { downloadImportActions } from "@/lib/utils/manual-import-actions";
import { isWaitingForDiskSpace } from "@/lib/utils/import-row";
import { formatByteCount } from "@/lib/utils/byte-size";

export { formatByteCount };

export type TranslateFn = ReturnType<typeof useTranslate>;

export type ActivityTab = Exclude<
  ActivitySection,
  "history" | "jobs" | "optical"
>;

export const queueStateClasses: Record<string, string> = {
  queued:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  downloading:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  post_processing:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  paused:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  completed:
    "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]",
  // Imported and still seeding is a healthy post-import state, so it stays in
  // the success family that `completed` uses; the stronger border is what makes
  // it legible as its own thing rather than a warning.
  imported_seeding:
    "border-[var(--scry-success-border-strong)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]",
  importing:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  removing:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  import_pending:
    "border-[rgba(var(--scry-accent-rgb),0.4)] bg-[rgba(var(--scry-accent-rgb),0.1)] text-[var(--scry-accent-text)]",
  import_blocked:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  import_failed:
    "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
  ignored:
    "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
  remove_failed:
    "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
  // A recoverable client problem: loud enough to be noticed, not dressed as a
  // dead grab.
  warning:
    "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  failed:
    "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
};

export const queueStateLabels: Record<string, string> = {
  queued: "queue.state.queued",
  downloading: "queue.state.downloading",
  post_processing: "queue.state.postProcessing",
  paused: "queue.state.paused",
  completed: "queue.state.completed",
  imported_seeding: "queue.state.importedSeeding",
  importing: "queue.state.importing",
  removing: "queue.deleting",
  import_pending: "queue.state.importPending",
  import_blocked: "queue.state.importBlocked",
  import_failed: "queue.manualImportFailed",
  ignored: "queue.state.ignored",
  remove_failed: "queue.removeFailed",
  warning: "queue.state.warning",
  failed: "queue.state.failed",
};

export const queueStateAttention: Record<string, boolean> = {
  warning: true,
  failed: true,
  importing: true,
  removing: true,
  import_pending: true,
  import_blocked: true,
  import_failed: true,
  remove_failed: true,
};

/** The import's code that a disc job is copying the picked disc title. */
const DISC_REMUX_QUEUED_CODE = "IMPORT_DISC_REMUX_QUEUED";

/**
 * Whether the row's import ended by queueing a disc job that copies the
 * disc's title, which the job places when it is done.
 */
export function isQueuedDiscCopy(
  queueItem: Pick<DownloadQueueItem, "displayState" | "attentionReasonCode">,
): boolean {
  const displayStateKey = normalizeQueueState(queueItem.displayState);
  return (
    queueItem.attentionReasonCode === DISC_REMUX_QUEUED_CODE &&
    (displayStateKey === "import_failed" ||
      displayStateKey === "import_blocked")
  );
}

export function compareStrings(left: string, right: string): number {
  return left.localeCompare(right, undefined, { sensitivity: "base" });
}

export function activityStatusRank(
  tab: ActivityTab,
  displayState: string,
): number {
  switch (tab) {
    case "import":
      switch (displayState.toLowerCase()) {
        case "importing":
          return 0;
        case "import_pending":
          return 1;
        case "import_blocked":
          return 2;
        case "import_failed":
          return 3;
        default:
          return 99;
      }
    case "activity":
    default:
      switch (displayState.toLowerCase()) {
        case "downloading":
          return 0;
        case "queued":
          return 1;
        case "paused":
          return 2;
        case "post_processing":
          return 3;
        case "warning":
          return 4;
        default:
          return 99;
      }
  }
}

export type QueueRowPresentation = {
  stateKey: string;
  trackedStateKey: string;
  trackedMatchTypeKey: string;
  displayStateKey: string;
  /** Key the status badge renders under; normally the projected display state. */
  statusBadgeKey: string;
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
  const stateKey = normalizeQueueState(queueItem.state);
  const trackedStateKey = normalizeQueueState(queueItem.trackedState);
  const trackedMatchTypeKey = normalizeQueueState(queueItem.trackedMatchType);
  const displayStateKey = queueItem.displayState;
  // A disc title whose copy a disc job runs has not failed: the job places it
  // when the copy ends, so the badge reads as an import in progress. The
  // projected state, and with it the actions, stay the server's.
  const statusBadgeKey = isQueuedDiscCopy(queueItem)
    ? "IMPORTING"
    : displayStateKey;
  const reportedFailureReason = buildQueueStatusDetail(queueItem, t);
  const facetKey = normalizeQueueState(queueItem.facet);
  const failureReason =
    reportedFailureReason || displayStateKey !== "IMPORT_BLOCKED"
      ? reportedFailureReason
      : !queueItem.titleId
        ? t("queue.blockReasonFallbackUnassigned")
        : facetKey === "series" || facetKey === "anime"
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
    queueStateAttention[stateKey] ||
    queueStateAttention[displayStateKey.toLowerCase()];
  const postProcessingStatusKey =
    stateKey === "verifying"
      ? "queue.state.verifying"
      : stateKey === "repairing"
        ? "queue.state.repairing"
        : stateKey === "extracting"
          ? "queue.state.extracting"
          : "queue.state.postProcessing";
  const statusLabel = isWaitingForDiskSpace(queueItem)
    ? t("queue.state.waitingForDiskSpace")
    : trackedStateKey === "import_dismissed"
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
                    : t(
                        queueStateLabels[statusBadgeKey.toLowerCase()] ??
                          "queue.state.unknown",
                      );
  const hasStatusDetails =
    (stateKey === "failed" ||
      stateKey === "warning" ||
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
      (stateKey === "downloading" || stateKey === "queued"),
    canResume: queueItem.supportsResume && stateKey === "paused",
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
  const displayStateKey = normalizeQueueState(queueItem.displayState);
  return displayStateKey !== "importing" && displayStateKey !== "removing";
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

export function getProgressBarColor(stateKey: string): string {
  switch (stateKey.toLowerCase()) {
    case "completed":
      return "bg-[var(--scry-success-solid)]";
    case "failed":
    case "remove_failed":
      return "bg-[var(--scry-danger-solid)]";
    case "paused":
    case "warning":
      return "bg-[var(--scry-warning-solid)]";
    case "import_pending":
      return "bg-[rgb(var(--scry-accent-rgb))]";
    case "downloading":
    case "removing":
      return "bg-[var(--scry-info-solid)]";
    case "post_processing":
      return "bg-[var(--scry-info-solid)]";
    case "queued":
      return "bg-gray-400";
    default:
      return "bg-muted-foreground";
  }
}
