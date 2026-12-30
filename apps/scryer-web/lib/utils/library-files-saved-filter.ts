// What a saved filter keeps of the Files page: the conditions on its files,
// and the sort as its view. The title or season the page is narrowed to and
// the page number belong to one visit and are never kept.

import type {
  LibraryFileSort,
  LibraryFileSortDirection,
} from "../types/library-files.ts";
import type { SavedFilterRecord, SavedFilterScope } from "../types/settings.ts";
import { filterRecord, filterStrings } from "./catalog-filter-persistence.ts";
import {
  changeLibraryFilesState,
  LIBRARY_FILE_SORT_DIRECTIONS,
  LIBRARY_FILE_SORTS,
  MEDIA_FILE_ROLES,
  type LibraryFilesUrlState,
} from "./library-files-url.ts";

export type LibraryFilesConditions = Pick<
  LibraryFilesUrlState,
  | "search"
  | "libraryIds"
  | "qualityLabels"
  | "releaseGroups"
  | "roles"
  | "unassignedOnly"
>;

export type LibraryFilesSort = {
  key: LibraryFileSort;
  direction: LibraryFileSortDirection;
};

/** The conditions in a page's state or a stored filter; anything unreadable drops out. */
export function normalizeLibraryFilesConditions(
  value: unknown,
): LibraryFilesConditions {
  const state = filterRecord(value);
  const roles = filterStrings(state.roles);
  return {
    search: typeof state.search === "string" ? state.search.trim() : "",
    libraryIds: filterStrings(state.libraryIds),
    qualityLabels: filterStrings(state.qualityLabels),
    releaseGroups: filterStrings(state.releaseGroups),
    roles: MEDIA_FILE_ROLES.filter((role) => roles.includes(role)),
    unassignedOnly: state.unassignedOnly === true,
  };
}

/** Each kind of condition counts once, however many values it holds. */
export function libraryFilesConditionCount(
  state: LibraryFilesConditions,
): number {
  return [
    state.search !== "",
    state.libraryIds.length > 0,
    state.qualityLabels.length > 0,
    state.releaseGroups.length > 0,
    state.roles.length > 0,
    state.unassignedOnly,
  ].filter(Boolean).length;
}

/** Equal for two states whose conditions keep the same files. */
export function libraryFilesConditionSignature(
  state: LibraryFilesConditions,
): string {
  const conditions = normalizeLibraryFilesConditions(state);
  return JSON.stringify({
    ...conditions,
    libraryIds: conditions.libraryIds.sort(),
    qualityLabels: conditions.qualityLabels.sort(),
    releaseGroups: conditions.releaseGroups.sort(),
  });
}

/** The view a saved filter keeps for the Files page. */
export function libraryFilesSavedView(
  state: Pick<LibraryFilesUrlState, "sort" | "direction">,
): { sort: LibraryFilesSort } {
  return { sort: { key: state.sort, direction: state.direction } };
}

/** The sort a saved view keeps, when it is one the Files page knows. */
export function readLibraryFilesSavedSort(
  view: unknown,
): LibraryFilesSort | null {
  const sort = filterRecord(filterRecord(view).sort);
  const key = LIBRARY_FILE_SORTS.find((known) => known === sort.key);
  const direction = LIBRARY_FILE_SORT_DIRECTIONS.find(
    (known) => known === sort.direction,
  );
  return key && direction ? { key, direction } : null;
}

/**
 * The page with a saved filter's conditions in place of its own, from the
 * first page. It stays narrowed to its title and season, and keeps its sort
 * when the filter has none.
 */
export function applyLibraryFilesConditions(
  state: LibraryFilesUrlState,
  conditions: LibraryFilesConditions,
  sort: LibraryFilesSort | null,
): LibraryFilesUrlState {
  return changeLibraryFilesState(state, {
    ...conditions,
    ...(sort ? { sort: sort.key, direction: sort.direction } : {}),
  });
}

/**
 * The saved filter a new address opens with: the page's default, unless the
 * address already names what to show or the filter cannot be read.
 */
export function libraryFilesOpeningFilter({
  scope,
  named,
  items,
  readable,
}: {
  scope: SavedFilterScope;
  named: boolean;
  items: readonly SavedFilterRecord[];
  readable: (item: SavedFilterRecord) => boolean;
}): SavedFilterRecord | null {
  if (named) return null;
  return (
    items.find((item) => item.defaultFor.includes(scope) && readable(item)) ??
    null
  );
}
