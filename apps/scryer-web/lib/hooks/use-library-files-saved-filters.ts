import * as React from "react";
import { useLocation, useNavigate, useNavigationType } from "react-router";

import {
  setActiveSavedFilterId,
  useSavedFilters,
} from "@/lib/hooks/use-saved-filters";
import type { ScopedSavedFiltersBinding } from "@/lib/hooks/use-scoped-saved-filters";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";
import {
  applyLibraryFilesConditions,
  libraryFilesConditionSignature,
  libraryFilesOpeningFilter,
  libraryFilesSavedView,
  normalizeLibraryFilesConditions,
  readLibraryFilesSavedSort,
} from "@/lib/utils/library-files-saved-filter";
import type { LibraryFilesUrlState } from "@/lib/utils/library-files-url";
import {
  filesStateFromPortable,
  portableFromFiles,
  readSavedFilter,
  savedFilterConditions,
  type LibraryFilesFilterReader,
} from "@/lib/utils/saved-filter-conditions";
import { savedFilterRestoreStep } from "@/lib/utils/saved-filter-restore";

function entryState(state: unknown): Record<string, unknown> {
  return typeof state === "object" && state !== null
    ? (state as Record<string, unknown>)
    : {};
}

/** The filter a history entry was left with; undefined when none is kept. */
function entrySavedFilter(state: unknown): string | null | undefined {
  const kept = entryState(state).savedFilter;
  return typeof kept === "string" || kept === null ? kept : undefined;
}

/**
 * Saved filters for a Files page. The page keeps its filters in its address,
 * so a saved filter is written there, and an address that already names a
 * list is never replaced by the default.
 */
export function useLibraryFilesSavedFilters({
  scope,
  state,
  changeState,
  named,
  opened,
  reader,
  ready,
  readyFailed,
}: {
  /** The Files page shown. */
  scope: SavedFilterScope;
  state: LibraryFilesUrlState;
  /** `opened` marks the address as one whose opening is decided. */
  changeState: (
    next: LibraryFilesUrlState,
    options?: { replace?: boolean; opened?: boolean },
  ) => void;
  /** The address names a filter, a sort or a title. */
  named: boolean;
  /** The opening of this address is already decided. */
  opened: boolean;
  reader: LibraryFilesFilterReader;
  /** False until everything `reader` reads has loaded. */
  ready: boolean;
  /** True when that could not be loaded. */
  readyFailed: boolean;
}): ScopedSavedFiltersBinding {
  const { status, items, activeId } = useSavedFilters(scope);

  const read = React.useCallback(
    (record: SavedFilterRecord) => {
      const portable = readSavedFilter(record.conditions, record.scope);
      return portable ? filesStateFromPortable(portable, reader) : null;
    },
    [reader],
  );
  const savedSignature = React.useCallback(
    (record: SavedFilterRecord) => {
      const saved = read(record);
      return saved ? libraryFilesConditionSignature(saved.state) : null;
    },
    [read],
  );
  const skipped = React.useCallback(
    (record: SavedFilterRecord) => read(record)?.skipped ?? 0,
    [read],
  );
  /** The page showing a saved filter; null for one that cannot be read. */
  const stateWith = React.useCallback(
    (record: SavedFilterRecord): LibraryFilesUrlState | null => {
      const saved = read(record);
      if (!saved) return null;
      // A view belongs to the page it was saved on.
      const sort =
        record.scope === scope ? readLibraryFilesSavedSort(record.view) : null;
      return applyLibraryFilesConditions(state, saved.state, sort);
    },
    [read, scope, state],
  );
  const apply = React.useCallback(
    (record: SavedFilterRecord | null) => {
      const next = record
        ? stateWith(record)
        : applyLibraryFilesConditions(
            state,
            normalizeLibraryFilesConditions(null),
            null,
          );
      if (next) changeState(next);
    },
    [changeState, state, stateWith],
  );

  const signature = React.useMemo(
    () => libraryFilesConditionSignature(state),
    [state],
  );

  // Decides once what a new address opens with. The decision is kept with the
  // address, so Back and a reload show the list as it was left.
  const active = items.find((item) => item.id === activeId) ?? null;
  const preset = libraryFilesOpeningFilter({
    scope,
    named,
    items,
    readable: (item) => read(item) !== null,
  });
  React.useEffect(() => {
    if (opened) return;
    const step = savedFilterRestoreStep({
      savedFilters: status,
      // Only a filter that has to be read waits for what it is read with.
      ready: ready || (named ? active : preset) === null,
      readyFailed,
    });
    if (step === "wait") return;
    const next = step === "restore" && preset ? stateWith(preset) : null;
    if (next && preset) {
      setActiveSavedFilterId(scope, preset.id);
    } else if (
      step === "restore" &&
      (!active || savedSignature(active) !== signature)
    ) {
      // The filter chosen on an earlier visit is not what this one shows.
      setActiveSavedFilterId(scope, null);
    }
    changeState(next ?? state, { replace: true, opened: true });
  }, [
    active,
    changeState,
    named,
    opened,
    preset,
    ready,
    readyFailed,
    savedSignature,
    scope,
    signature,
    state,
    stateWith,
    status,
  ]);

  // Each history entry keeps the filter chosen while it was shown. Back and
  // Forward bring that choice back with the list, so a filter changed there
  // still reads as changed, and one chosen later does not follow it back.
  const location = useLocation();
  const navigate = useNavigate();
  const arrivedByHistory = useNavigationType() === "POP";
  const entryFilter = entrySavedFilter(location.state);
  const followedKey = React.useRef<string | null>(null);
  React.useEffect(() => {
    if (!opened || status !== "loaded") return;
    if (arrivedByHistory && followedKey.current !== location.key) {
      followedKey.current = location.key;
      const kept =
        entryFilter !== undefined
          ? (items.find((item) => item.id === entryFilter) ?? null)
          : active && savedSignature(active) === signature
            ? active
            : null;
      if ((kept?.id ?? null) !== activeId) {
        setActiveSavedFilterId(scope, kept?.id ?? null);
        return;
      }
    }
    if (entryFilter === activeId) return;
    // Another address is already on its way: its own entry takes the choice.
    if (window.location.search !== location.search) return;
    void navigate(
      { search: location.search, hash: location.hash },
      {
        replace: true,
        state: { ...entryState(location.state), savedFilter: activeId },
      },
    );
  }, [
    active,
    activeId,
    arrivedByHistory,
    entryFilter,
    items,
    location.hash,
    location.key,
    location.search,
    location.state,
    navigate,
    opened,
    savedSignature,
    scope,
    signature,
    status,
  ]);

  const conditions = React.useCallback(
    () => savedFilterConditions(portableFromFiles(state)),
    [state],
  );
  const view = React.useMemo(() => libraryFilesSavedView(state), [state]);
  const settled = opened || named;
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
