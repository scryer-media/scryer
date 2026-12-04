import type {
  SetMyCatalogViewInput,
  UiCatalogSort,
  UiCatalogViewMode,
  UiDeviceClass,
  UiSettings,
} from "../types/settings.ts";

export type CatalogContentViewMode =
  "compact" | "poster-table" | "poster" | "graph";
export type CatalogFacet = "MOVIES" | "SERIES" | "ANIME";
export type CatalogTableViewMode = "COMPACT" | "POSTER_TABLE";
export type CatalogColumnsInput = NonNullable<SetMyCatalogViewInput["columns"]>;

/** The view modes the selector offers, in display order. */
export function catalogViewModeOptions(): CatalogContentViewMode[] {
  return ["compact", "poster-table", "poster", "graph"];
}

/** The column choices both table layouts share, in display order. */
const TABLE_VIEW_MODES: readonly CatalogTableViewMode[] = [
  "COMPACT",
  "POSTER_TABLE",
];

export function catalogDeviceClass(isMobile: boolean): UiDeviceClass {
  return isMobile ? "MOBILE" : "DESKTOP";
}

export function catalogFacetForView(view: string): CatalogFacet | null {
  switch (view) {
    case "movies":
      return "MOVIES";
    case "series":
      return "SERIES";
    case "anime":
      return "ANIME";
    default:
      return null;
  }
}

export function catalogViewModeToProfile(
  mode: CatalogContentViewMode,
): UiCatalogViewMode {
  switch (mode) {
    case "compact":
      return "COMPACT";
    case "poster-table":
      return "POSTER_TABLE";
    case "graph":
      return "GRAPH";
    default:
      return "POSTER";
  }
}

function catalogViewModeFromProfile(
  mode: string,
): CatalogContentViewMode | null {
  switch (mode) {
    case "COMPACT":
      return "compact";
    case "POSTER_TABLE":
      return "poster-table";
    case "POSTER":
      return "poster";
    case "GRAPH":
      return "graph";
    default:
      return null;
  }
}

function tableViewModeFor(mode: CatalogContentViewMode): CatalogTableViewMode {
  return mode === "compact" ? "COMPACT" : "POSTER_TABLE";
}

/** The view mode saved on the profile for this device class and facet, if any. */
export function savedCatalogViewMode(
  settings: Pick<UiSettings, "catalogViews">,
  deviceClass: UiDeviceClass,
  facet: CatalogFacet,
): CatalogContentViewMode | null {
  const saved = settings.catalogViews.find(
    (entry) => entry.deviceClass === deviceClass && entry.facet === facet,
  );
  return saved ? catalogViewModeFromProfile(saved.viewMode) : null;
}

/**
 * The sort saved on the profile for this device class and facet, or null when
 * none is saved or the saved key is not one this version sorts by.
 */
export function savedCatalogSort<K extends string>(
  settings: Pick<UiSettings, "catalogViews">,
  deviceClass: UiDeviceClass,
  facet: CatalogFacet,
  isSortKey: (key: string) => key is K,
): { key: K; direction: "asc" | "desc" } | null {
  const saved = settings.catalogViews.find(
    (entry) => entry.deviceClass === deviceClass && entry.facet === facet,
  )?.sort;
  if (!saved || !isSortKey(saved.key)) {
    return null;
  }
  return {
    key: saved.key,
    direction: saved.direction === "DESC" ? "desc" : "asc",
  };
}

/** The saved form of a sort. */
export function catalogSortInput(sort: {
  key: string;
  direction: "asc" | "desc";
}): UiCatalogSort {
  return {
    key: sort.key,
    direction: sort.direction === "desc" ? "DESC" : "ASC",
  };
}

export const CATALOG_SORT_STORAGE_KEY = "scryer:catalog-sort";

/**
 * The sort this browser holds for a catalog scope (device class and view), or
 * null when none is stored or the stored key is not one this version sorts by.
 */
export function readStoredCatalogSort<K extends string>(
  scope: string,
  isSortKey: (key: string) => key is K,
): { key: K; direction: "asc" | "desc" } | null {
  if (typeof window === "undefined") {
    return null;
  }

  try {
    const stored: unknown = JSON.parse(
      window.localStorage.getItem(`${CATALOG_SORT_STORAGE_KEY}:${scope}`) ??
        "null",
    );
    if (!stored || typeof stored !== "object") {
      return null;
    }
    const { key, direction } = stored as { key?: unknown; direction?: unknown };
    if (
      typeof key !== "string" ||
      !isSortKey(key) ||
      (direction !== "asc" && direction !== "desc")
    ) {
      return null;
    }
    return { key, direction };
  } catch {
    return null;
  }
}

/** Store the sort for a catalog scope, or forget it when `sort` is null. */
export function writeStoredCatalogSort(
  scope: string,
  sort: { key: string; direction: "asc" | "desc" } | null,
) {
  if (typeof window === "undefined") {
    return;
  }

  const storageKey = `${CATALOG_SORT_STORAGE_KEY}:${scope}`;
  try {
    if (sort) {
      window.localStorage.setItem(
        storageKey,
        JSON.stringify({ key: sort.key, direction: sort.direction }),
      );
    } else {
      window.localStorage.removeItem(storageKey);
    }
  } catch {
    // Ignore persistence failures.
  }
}

/**
 * The visible columns saved on the profile for this device class and facet, or
 * null when nothing is saved. Rows for the active table layout win; the other
 * layout fills in when only it was saved. Column ids this version does not
 * offer for the facet are ignored, and offered columns without a saved row
 * keep their default.
 */
export function savedCatalogVisibleColumns<K extends string>(
  settings: Pick<UiSettings, "tableColumns">,
  options: {
    deviceClass: UiDeviceClass;
    facet: CatalogFacet;
    viewMode: CatalogContentViewMode;
    columnKeys: readonly K[];
    defaults: Record<K, boolean>;
    isSupported: (key: K) => boolean;
  },
): Record<K, boolean> | null {
  const slice = settings.tableColumns.filter(
    (row) =>
      row.deviceClass === options.deviceClass && row.facet === options.facet,
  );
  const active = tableViewModeFor(options.viewMode);
  const preferred = slice.filter((row) => row.tableViewMode === active);
  const rows = preferred.length > 0 ? preferred : slice;
  const known = new Set<string>(options.columnKeys);
  const visible: Record<K, boolean> = { ...options.defaults };
  let matched = false;
  for (const row of rows) {
    if (!known.has(row.columnId)) {
      continue;
    }
    const key = row.columnId as K;
    if (!options.isSupported(key)) {
      continue;
    }
    visible[key] = row.visible;
    matched = true;
  }
  return matched ? visible : null;
}

/**
 * The saved column slice for one facet: every column the facet offers, in
 * display order, for both table layouts so they stay in step.
 */
export function catalogColumnsInput<K extends string>(
  visible: Record<K, boolean>,
  columnKeys: readonly K[],
  isSupported: (key: K) => boolean,
): CatalogColumnsInput {
  const supported = columnKeys.filter(isSupported);
  return TABLE_VIEW_MODES.flatMap((tableViewMode) =>
    supported.map((columnId, columnOrder) => ({
      tableViewMode,
      columnId,
      columnOrder,
      visible: visible[columnId] === true,
    })),
  );
}
