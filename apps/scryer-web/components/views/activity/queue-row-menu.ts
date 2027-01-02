import {
  BellOff,
  BellRing,
  ChevronDown,
  ChevronUp,
  CircleOff,
  FileInput,
  FileX,
  Link2,
  ListX,
  PackageOpen,
  Pause,
  Play,
  Replace,
  RotateCcw,
} from "lucide-react";

import type { ItemMenuEntry, ItemMenuRequest } from "@/components/ui/item-menu";
import type { QueueRowItemProps } from "@/components/views/activity/queue-row-item";
import { canRetryDownloadPassword } from "@/lib/hooks/use-download-password-retry";
import { canReleaseHeldSources } from "@/lib/hooks/use-release-held-sources";

/** What the queue's selection offers, as its bulk bar does. */
export type QueueMenuSelection = {
  /** At least one row is selected. */
  selecting: boolean;
  count: number;
  /** The entries that act on every selected row. */
  entries: readonly ItemMenuEntry[];
};

/**
 * A queue row's menu, the same on the table and the cards.
 *
 * - Nothing selected: the row's own actions.
 * - Selecting, on a selected row: the selection's actions, for all of it.
 * - Selecting, on any other row: open its title or add the row.
 */
export function queueRowMenuContents({
  rowProps,
  selectable,
  selection,
  onOpen,
}: {
  rowProps: QueueRowItemProps;
  /** The tab offers a selection. */
  selectable: boolean;
  selection: QueueMenuSelection;
  /** Goes where the row's title links to; null when it links nowhere. */
  onOpen: (() => void) | null;
}): Pick<ItemMenuRequest, "heading" | "entries"> {
  const { queueItem, row, t, isExpanded, isImportSelected } = rowProps;
  const disabled = rowProps.isRowFullyBusy;
  const open: ItemMenuEntry[] = onOpen
    ? [
        {
          kind: "action",
          id: "open",
          label: t("title.menuOpen"),
          onSelect: onOpen,
        },
      ]
    : [];
  const select: ItemMenuEntry[] = selectable
    ? [
        {
          kind: "action",
          id: isImportSelected ? "deselect" : "select",
          label: t(
            isImportSelected ? "title.menuDeselect" : "title.menuSelect",
          ),
          onSelect: rowProps.onToggleImportSelected,
        },
      ]
    : [];

  if (selection.selecting && isImportSelected) {
    return {
      heading: t("activity.selectedImportCount", { count: selection.count }),
      entries: [...selection.entries, { kind: "separator" }, ...select],
    };
  }
  if (selection.selecting) {
    return { heading: row.displayTitle, entries: [...open, ...select] };
  }

  const actions: ItemMenuEntry[] = [];
  if (row.hasExpandableDetails) {
    actions.push({
      kind: "action",
      id: "details",
      label: t(isExpanded ? "queue.hideDetails" : "queue.showDetails"),
      icon: isExpanded ? ChevronUp : ChevronDown,
      onSelect: rowProps.onToggleExpanded,
    });
  }
  if (row.canPause) {
    actions.push({
      kind: "action",
      id: "pause",
      label: t("queue.pause"),
      icon: Pause,
      disabled,
      onSelect: rowProps.onPause,
    });
  }
  const retriesPassword = canRetryDownloadPassword(queueItem);
  if (row.canResume || retriesPassword) {
    actions.push({
      kind: "action",
      id: "resume",
      label: t(
        retriesPassword ? "importHistory.retryWithPassword" : "queue.resume",
      ),
      icon: Play,
      disabled,
      onSelect: rowProps.onResume,
    });
  }
  if (row.canInteractiveManualImport || row.canDirectManualImport) {
    actions.push({
      kind: "action",
      id: "manual-import",
      label: t(
        rowProps.isManualImportPending
          ? "queue.manualImporting"
          : "queue.manualImport",
      ),
      icon: FileInput,
      disabled,
      onSelect: rowProps.onManualImport,
    });
  }
  if (row.canRetryImportNow) {
    actions.push({
      kind: "action",
      id: "retry-import-now",
      label: t("queue.retryImportNow"),
      icon: RotateCcw,
      disabled,
      onSelect: rowProps.onRetryImportNow,
    });
  }
  if (row.canAssignTitle) {
    actions.push({
      kind: "action",
      id: "assign-title",
      label: t(
        row.trackedMatchTypeKey === "UNMATCHED" || !queueItem.titleId
          ? "queue.assignTitle"
          : "queue.reassignTitle",
      ),
      icon: Link2,
      disabled,
      onSelect: rowProps.onAssignTitle,
    });
  }
  if (row.canDismissImport || row.canResumeImportTracking) {
    actions.push({
      kind: "action",
      id: "import-tracking",
      label: t(
        row.canResumeImportTracking
          ? "queue.resumeImportTracking"
          : "queue.dismissImportWarning",
      ),
      icon: row.canResumeImportTracking ? BellRing : BellOff,
      disabled,
      onSelect: rowProps.onSetImportDismissed,
    });
  }
  if (row.canIgnore) {
    actions.push({
      kind: "action",
      id: "ignore",
      label: t("queue.ignore"),
      icon: CircleOff,
      disabled,
      onSelect: rowProps.onIgnore,
    });
  }
  if (canReleaseHeldSources(queueItem)) {
    actions.push({
      kind: "action",
      id: "release-held-sources",
      label: t("queue.releaseHeldSources"),
      icon: PackageOpen,
      disabled,
      onSelect: rowProps.onReleaseHeldSources,
    });
  }

  const destructive: ItemMenuEntry[] = [
    {
      kind: "action",
      id: "delete",
      label: t("queue.removeFromDownloader"),
      icon: ListX,
      tone: "danger",
      disabled,
      onSelect: rowProps.onRequestDelete,
    },
  ];
  if (row.canMarkFailed) {
    destructive.push(
      {
        kind: "action",
        id: "mark-failed-search-again",
        label: t("queue.markFailedSearchAgain"),
        icon: Replace,
        tone: "danger",
        disabled,
        onSelect: rowProps.onMarkFailedSearchAgain,
      },
      {
        kind: "action",
        id: "mark-failed-only",
        label: t("queue.markFailedOnly"),
        icon: FileX,
        tone: "danger",
        disabled,
        onSelect: rowProps.onMarkFailedOnly,
      },
    );
  }

  const entries: ItemMenuEntry[] = [];
  for (const group of [open, actions, select, destructive]) {
    if (group.length === 0) continue;
    if (entries.length > 0) entries.push({ kind: "separator" });
    entries.push(...group);
  }
  return { heading: row.displayTitle, entries };
}
