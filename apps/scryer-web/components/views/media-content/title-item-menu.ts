import { Eye, EyeOff, Search, Trash2, Zap } from "lucide-react";
import type { ItemMenuEntry, ItemMenuRequest } from "@/components/ui/item-menu";
import type { useTranslate } from "@/lib/context/translate-context";
import type { TitleRecord } from "@/lib/types";

/** What the library's selection offers, built once by the screen. */
export type TitleMenuSelection = {
  /** The screen is selecting: a click on a title adds or removes it. */
  selecting: boolean;
  /** How many selected titles the selection's actions reach. */
  count: number;
  /**
   * The entries that act on every selected title, as the bulk bar does. They
   * include the one that clears the selection.
   */
  entries: readonly ItemMenuEntry[];
};

/**
 * What one title's menu can do on the surface that asks. An action the
 * surface has no way to run is left out, and so is its entry.
 */
export type TitleMenuActions = {
  onOpen: () => void;
  onAutoSearch?: () => void;
  autoSearchBusy?: boolean;
  onInteractiveSearch?: () => void;
  onToggleMonitored?: () => void;
  monitorBusy?: boolean;
  onToggleSelected?: () => void;
  onDelete?: () => void;
  deleteBusy?: boolean;
  /** A change to the whole selection is running. */
  busy?: boolean;
};

/**
 * A library title's menu, the same on the poster grid and both tables.
 *
 * - Nothing selected: the title's own actions.
 * - Selecting, on a selected title: the selection's actions, for all of it.
 * - Selecting, on any other title: open it or add it. Its own actions are
 *   off while selecting, as its buttons are.
 */
export function titleMenuContents({
  t,
  title,
  selected,
  selection,
  actions,
}: {
  t: ReturnType<typeof useTranslate>;
  title: TitleRecord;
  /** This title is in the selection. */
  selected: boolean;
  selection: TitleMenuSelection;
  actions: TitleMenuActions;
}): Pick<ItemMenuRequest, "heading" | "entries"> {
  const busy = actions.busy === true;
  const open: ItemMenuEntry = {
    kind: "action",
    id: "open",
    label: t("title.menuOpen"),
    onSelect: actions.onOpen,
  };
  const select = (): ItemMenuEntry[] =>
    actions.onToggleSelected
      ? [
          {
            kind: "action",
            id: selected ? "deselect" : "select",
            label: t(selected ? "title.menuDeselect" : "title.menuSelect"),
            disabled: busy,
            onSelect: actions.onToggleSelected,
          },
        ]
      : [];

  if (selection.selecting && selected) {
    return {
      heading: t("title.bulkSelectionCount", { count: selection.count }),
      entries: selection.entries,
    };
  }
  if (selection.selecting) {
    return { heading: title.name, entries: [open, ...select()] };
  }

  const entries: ItemMenuEntry[] = [open, { kind: "separator" }];
  if (actions.onAutoSearch) {
    entries.push({
      kind: "action",
      id: "auto-search",
      label: t("label.search"),
      icon: Zap,
      disabled: busy || actions.autoSearchBusy === true,
      onSelect: actions.onAutoSearch,
    });
  }
  if (actions.onInteractiveSearch) {
    entries.push({
      kind: "action",
      id: "interactive-search",
      label: t("label.interactiveSearch"),
      icon: Search,
      disabled: busy,
      onSelect: actions.onInteractiveSearch,
    });
  }
  if (actions.onToggleMonitored) {
    entries.push({
      kind: "action",
      id: "monitor",
      label: t(
        title.monitored ? "title.unmonitorAction" : "title.monitorAction",
      ),
      icon: title.monitored ? EyeOff : Eye,
      disabled: busy || actions.monitorBusy === true,
      onSelect: actions.onToggleMonitored,
    });
  }
  const selecting = select();
  if (selecting.length > 0) {
    entries.push({ kind: "separator" }, ...selecting);
  }
  if (actions.onDelete) {
    entries.push(
      { kind: "separator" },
      {
        kind: "action",
        id: "delete",
        label: t("label.delete"),
        icon: Trash2,
        tone: "danger",
        disabled: busy || actions.deleteBusy === true,
        onSelect: actions.onDelete,
      },
    );
  }
  return { heading: title.name, entries };
}
