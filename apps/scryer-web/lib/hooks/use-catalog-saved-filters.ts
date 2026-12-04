import * as React from "react";

import type { ContentViewMode } from "@/components/views/media-content/content-view-mode";
import { isTitleTableSortKey } from "@/components/views/media-content/title-table-shared";
import { useUiSettings } from "@/lib/context/ui-settings-context";
import type { CatalogSort } from "@/lib/hooks/use-catalog-view-preferences";
import {
  claimCatalogOpen,
  savedFilterScopeForFacet,
  setActiveSavedFilterId,
  useSavedFilters,
} from "@/lib/hooks/use-saved-filters";
import type { ScopedSavedFiltersBinding } from "@/lib/hooks/use-scoped-saved-filters";
import type { Facet } from "@/lib/types";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";
import {
  catalogFilterSignature,
  emptyCatalogFilters,
  type CatalogFilterState,
} from "@/lib/utils/catalog-filter-persistence";
import {
  catalogStateFromPortable,
  portableFromCatalog,
  readSavedFilter,
  savedFilterConditions,
} from "@/lib/utils/saved-filter-conditions";

/** What a filter saved on any page holds on the catalog of `scope`. */
function catalogFromSaved(record: SavedFilterRecord, scope: SavedFilterScope) {
  const portable = readSavedFilter(record.conditions, record.scope);
  return portable
    ? catalogStateFromPortable(portable, record.scope, scope)
    : null;
}

const VIEW_MODES: readonly ContentViewMode[] = [
  "compact",
  "poster-table",
  "poster",
  "graph",
];

function record(value: unknown): Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}

/** The sort a saved view keeps, when it is one this catalog knows. */
export function savedViewSort(view: unknown): CatalogSort | null {
  const sort = record(record(view).sort);
  return typeof sort.key === "string" &&
    isTitleTableSortKey(sort.key) &&
    (sort.direction === "asc" || sort.direction === "desc")
    ? { key: sort.key, direction: sort.direction }
    : null;
}

/** The layout a saved view keeps, when it is one this catalog knows. */
export function savedViewMode(view: unknown): ContentViewMode | null {
  const mode = record(view).viewMode;
  return typeof mode === "string" &&
    (VIEW_MODES as readonly string[]).includes(mode)
    ? (mode as ContentViewMode)
    : null;
}

/**
 * Saved filters for one catalog: what its filters bar needs, and the default
 * applied the first time the catalog opens in a page session. Without a
 * default, a user who turned off reopening as last left starts unfiltered.
 */
export function useCatalogSavedFilters({
  facet,
  enabled,
  filterState,
  replaceFilters,
  sort,
  setSort,
  viewMode,
  setViewMode,
}: {
  facet: Facet;
  /** False while the catalog is not shown, so nothing applies unseen. */
  enabled: boolean;
  filterState: CatalogFilterState;
  replaceFilters: (facet: Facet, next: CatalogFilterState) => void;
  sort: CatalogSort | null;
  setSort: (sort: CatalogSort) => void;
  viewMode: ContentViewMode;
  setViewMode: (mode: ContentViewMode) => void;
}): ScopedSavedFiltersBinding {
  const scope = savedFilterScopeForFacet(facet);
  const snapshot = useSavedFilters(scope);
  const { uiSettings, uiSettingsLoaded, uiSettingsLoadError } = useUiSettings();

  const view = React.useMemo(
    () => ({ viewMode, ...(sort ? { sort } : {}) }),
    [sort, viewMode],
  );

  const latest = React.useRef({ sort, viewMode, setSort, setViewMode });
  React.useLayoutEffect(() => {
    latest.current = { sort, viewMode, setSort, setViewMode };
  });

  const apply = React.useCallback(
    (saved: SavedFilterRecord | null) => {
      if (!saved) {
        replaceFilters(facet, emptyCatalogFilters());
        return;
      }
      const filters = catalogFromSaved(saved, scope);
      // A filter this version cannot read is never applied.
      if (!filters) return;
      replaceFilters(facet, filters.state);
      // A view and sort belong to the catalog the filter was saved on: its
      // columns and sort keys may not exist on another one.
      if (saved.scope !== scope) return;
      const current = latest.current;
      const nextSort = savedViewSort(saved.view);
      if (
        nextSort &&
        (nextSort.key !== current.sort?.key ||
          nextSort.direction !== current.sort?.direction)
      ) {
        current.setSort(nextSort);
      }
      const nextMode = savedViewMode(saved.view);
      if (nextMode && nextMode !== current.viewMode) {
        current.setViewMode(nextMode);
      }
    },
    [facet, replaceFilters, scope],
  );

  const signature = React.useMemo(
    () => catalogFilterSignature(filterState),
    [filterState],
  );

  // What this catalog showed when it was first shown; a different signature
  // when the default is due means the user has already changed the filters,
  // and their change is kept.
  const opened = React.useRef<{
    scope: string;
    signature: string;
  } | null>(null);
  React.useLayoutEffect(() => {
    if (enabled && opened.current?.scope !== scope) {
      opened.current = { scope, signature };
    }
  }, [enabled, scope, signature]);

  // The scope whose opening default is decided. The catalog holds its first
  // load until then, so it never loads titles for filters it would replace.
  const [settledScope, setSettledScope] = React.useState<string | null>(null);
  React.useEffect(() => {
    if (!enabled) return;
    // A failed load decides too: the catalog opens with the filters it has
    // rather than waiting, and no default lands on it later.
    const uiDecided = uiSettingsLoaded || uiSettingsLoadError !== null;
    const savedDecided =
      snapshot.status === "loaded" || snapshot.status === "error";
    if (!uiDecided || !savedDecided) return;
    setSettledScope(scope);
    if (!claimCatalogOpen(scope)) return;
    if (opened.current?.signature !== signature) return;
    const preferred = snapshot.items.find(
      (item) =>
        item.defaultFor.includes(scope) &&
        catalogFromSaved(item, scope) !== null,
    );
    if (preferred) {
      setActiveSavedFilterId(scope, preferred.id);
      apply(preferred);
    } else if (
      uiSettingsLoaded &&
      uiSettings.restoreLastCatalogFilters === false
    ) {
      setActiveSavedFilterId(scope, null);
      apply(null);
    }
  }, [
    apply,
    enabled,
    scope,
    signature,
    snapshot.items,
    snapshot.status,
    uiSettings.restoreLastCatalogFilters,
    uiSettingsLoadError,
    uiSettingsLoaded,
  ]);
  const settled = settledScope === scope;

  const conditions = React.useCallback(
    () => savedFilterConditions(portableFromCatalog(filterState)),
    [filterState],
  );
  const savedSignature = React.useCallback(
    (record: SavedFilterRecord) => {
      const saved = catalogFromSaved(record, scope);
      return saved ? catalogFilterSignature(saved.state) : null;
    },
    [scope],
  );
  const skipped = React.useCallback(
    (record: SavedFilterRecord) =>
      catalogFromSaved(record, scope)?.skipped ?? 0,
    [scope],
  );
  return React.useMemo(
    () => ({
      scope,
      signature,
      savedSignature,
      skipped,
      conditions,
      view,
      apply,
      settled,
    }),
    [
      apply,
      conditions,
      savedSignature,
      scope,
      settled,
      signature,
      skipped,
      view,
    ],
  );
}
