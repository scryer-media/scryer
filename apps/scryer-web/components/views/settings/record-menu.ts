import * as React from "react";

import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenuGesture,
  type ItemMenu,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import { useTranslate } from "@/lib/context/translate-context";

const RECORD_SELECTOR = "[data-settings-record-id]";
const RECORD_ITEMS = { items: RECORD_SELECTOR };
const FOCUSABLE = "button:not(:disabled), a[href]";

/** Marks a row or card as a record whose container has the menu's gesture. */
export function recordMenuItem(id: string) {
  return { "data-settings-record-id": id };
}

/** Put on every element marked with `recordMenuItem`. */
export const RECORD_MENU_CLASS = ITEM_MENU_HOLD_CLASS;

/**
 * The gesture of a list of saved records, to spread on the list's container.
 * It finds the record under the pointer and opens the screen's one menu.
 */
export function useRecordMenuGesture<T>({
  menu,
  records,
  recordId,
  contents,
}: {
  menu: Pick<ItemMenu, "open">;
  records: readonly T[];
  /** A module constant, so the lookup is built once per list. */
  recordId: (record: T, index: number) => string;
  /** The record's name and actions; `index` is its place in `records`. */
  contents: (
    record: T,
    index: number,
  ) => { name: string; heading?: string; entries: readonly ItemMenuEntry[] };
}) {
  const t = useTranslate();
  const recordsById = React.useMemo(
    () =>
      new Map(
        records.map((record, index) => [
          recordId(record, index),
          { record, index },
        ]),
      ),
    [records, recordId],
  );
  return useItemMenuGesture((ask) => {
    const item = ask.target.closest<HTMLElement>(RECORD_SELECTOR);
    const id = item?.getAttribute("data-settings-record-id");
    const found = id ? recordsById.get(id) : undefined;
    if (!item || !found) return;
    const { name, heading, entries } = contents(found.record, found.index);
    if (entries.length === 0) return;
    menu.open({
      heading: heading ?? name,
      entries,
      label: t("title.menuActionsFor", { name }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: item.querySelector<HTMLElement>(FOCUSABLE),
    });
  }, RECORD_ITEMS);
}

/**
 * A menu fades out after a choice, and a pointer still moving over it takes
 * focus. For a field or popover the choice opened, which closes when it loses
 * focus: whether focus went to the menu that is closing.
 */
export function focusWentToItemMenu(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest("#item-menu") !== null;
}
