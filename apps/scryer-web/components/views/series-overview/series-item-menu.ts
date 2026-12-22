import * as React from "react";
import type { ItemMenuEntry, ItemMenuRequest } from "@/components/ui/item-menu";
import type { TitleMenuSelection } from "@/components/views/media-content/title-item-menu";
import type { TranslateFn } from "./season-section-utils";

type SeriesMenuItemKind = "season" | "episode" | "series-movie";
type MenuContents = Pick<ItemMenuRequest, "heading" | "entries">;

/**
 * One season, episode or series movie's menu. An item keeps its open panel,
 * search dialog and busy state to itself, so it supplies its own menu and the
 * screen, which has the gesture, looks it up by key.
 */
export type SeriesItemMenu = {
  name: string;
  /** The item's focusable control, which takes focus back. */
  openerId: string;
  contents: (selection: TitleMenuSelection) => MenuContents;
};

/** Holds an item's menu until the returned function is called. */
export type RegisterSeriesItemMenu = (
  key: string,
  menu: SeriesItemMenu,
) => () => void;

export const SERIES_MENU_ITEM_SELECTOR = "[data-series-menu-item]";

/** The value of an item's `data-series-menu-item`. */
export function seriesMenuItemKey(
  kind: SeriesMenuItemKind,
  id: string,
): string {
  return `${kind}:${id}`;
}

/** Keeps the screen's copy of an item's menu as fresh as its last render. */
export function useRegisterSeriesItemMenu(
  register: RegisterSeriesItemMenu | undefined,
  key: string,
  menu: SeriesItemMenu,
) {
  React.useEffect(() => register?.(key, menu));
}

/** Lines groups of entries up with a separator between those that have any. */
export function joinMenuGroups(
  groups: readonly (readonly ItemMenuEntry[])[],
): ItemMenuEntry[] {
  return groups
    .filter((group) => group.length > 0)
    .flatMap((group, index) =>
      index === 0 ? group : [{ kind: "separator" } as const, ...group],
    );
}

/** The first entry of an item whose click opens it; none once it is open. */
export function openMenuEntries(
  t: TranslateFn,
  isOpen: boolean,
  onOpen: () => void,
): ItemMenuEntry[] {
  return isOpen
    ? []
    : [
        {
          kind: "action",
          id: "open",
          label: t("title.menuOpen"),
          onSelect: onOpen,
        },
      ];
}

/** Adds an item to the selection, or takes it out. */
export function selectMenuEntry(
  t: TranslateFn,
  selected: boolean,
  disabled: boolean,
  onToggle: () => void,
): ItemMenuEntry {
  return {
    kind: "action",
    id: selected ? "deselect" : "select",
    label: t(selected ? "title.menuDeselect" : "title.menuSelect"),
    disabled,
    onSelect: onToggle,
  };
}

/**
 * An episode's menu follows the library's selection rule: the selection's
 * actions on a selected episode, open and select on any other one while
 * selecting, and the episode's own actions otherwise.
 */
export function episodeMenuContents({
  t,
  name,
  selected,
  selection,
  open,
  actions,
  select,
}: {
  t: TranslateFn;
  name: string;
  selected: boolean;
  selection: TitleMenuSelection;
  open: readonly ItemMenuEntry[];
  actions: readonly ItemMenuEntry[];
  select: readonly ItemMenuEntry[];
}): MenuContents {
  if (selection.selecting && selected) {
    return {
      heading: t("title.bulkSelectionCount", { count: selection.count }),
      entries: joinMenuGroups([selection.entries, select]),
    };
  }
  if (selection.selecting) {
    return { heading: name, entries: [...open, ...select] };
  }
  return { heading: name, entries: joinMenuGroups([open, actions, select]) };
}
