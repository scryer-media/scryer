import type { SavedFilterRecord, SavedFilterScope } from "../types/settings.ts";

/**
 * What a page's opening restore does now: `wait` while either input is still
 * loading, `restore` once the saved filters and the data that judges them
 * have both loaded, and `skip` when either failed, so the page goes on with
 * the filters it has instead of waiting forever.
 */
export type SavedFilterRestoreStep = "wait" | "restore" | "skip";

export function savedFilterRestoreStep({
  savedFilters,
  ready,
  readyFailed,
}: {
  savedFilters: "idle" | "loading" | "loaded" | "error";
  /** The data `usable` reads has loaded. */
  ready: boolean;
  /** That data could not be loaded. */
  readyFailed: boolean;
}): SavedFilterRestoreStep {
  if (savedFilters === "error") return "skip";
  if (ready) return savedFilters === "loaded" ? "restore" : "wait";
  return readyFailed ? "skip" : "wait";
}

/**
 * The saved filter a page restores when it opens. On the first open in a page
 * session the page's default wins, whichever page it was saved on; otherwise
 * the filter last chosen does. Only a
 * filter `usable` accepts qualifies: one this version cannot read, or one
 * whose facets the user cannot use, is shown but never applied.
 */
export function savedFilterToRestore({
  scope,
  items,
  activeId,
  firstOpen,
  usable,
}: {
  scope: SavedFilterScope;
  items: readonly SavedFilterRecord[];
  activeId: string | null;
  firstOpen: boolean;
  usable: (item: SavedFilterRecord) => boolean;
}): SavedFilterRecord | null {
  return (
    (firstOpen
      ? items.find((item) => item.defaultFor.includes(scope) && usable(item))
      : undefined) ??
    items.find((item) => item.id === activeId && usable(item)) ??
    null
  );
}
