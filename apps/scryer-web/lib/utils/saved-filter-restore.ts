import type { SavedFilterRecord } from "../types/settings.ts";

/**
 * The saved filter a page restores when it opens. On the first open in a page
 * session the default wins; otherwise the filter last chosen does. Only a
 * filter `usable` accepts qualifies: one this version cannot read, or one
 * whose facets the user cannot use, is shown but never applied.
 */
export function savedFilterToRestore({
  items,
  activeId,
  firstOpen,
  usable,
}: {
  items: readonly SavedFilterRecord[];
  activeId: string | null;
  firstOpen: boolean;
  usable: (item: SavedFilterRecord) => boolean;
}): SavedFilterRecord | null {
  return (
    (firstOpen
      ? items.find((item) => item.isDefault && usable(item))
      : undefined) ??
    items.find((item) => item.id === activeId && usable(item)) ??
    null
  );
}
