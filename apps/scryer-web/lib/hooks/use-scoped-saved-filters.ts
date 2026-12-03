import * as React from "react";

import type { CatalogSavedFiltersBinding } from "@/components/views/media-content/catalog-saved-filters-bar";
import {
  claimCatalogOpen,
  setActiveSavedFilterId,
  useSavedFilters,
} from "@/lib/hooks/use-saved-filters";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";
import type { SavedFilterReading } from "@/lib/utils/saved-filter-conditions";
import {
  savedFilterRestoreStep,
  savedFilterToRestore,
} from "@/lib/utils/saved-filter-restore";

export type ScopedSavedFiltersBinding = CatalogSavedFiltersBinding & {
  /**
   * True once the opening restore is decided: a saved filter applied, none
   * due, or the saved filters failed to load. A page holds its first
   * filtered load until then, so it never loads a list it would discard.
   */
  settled: boolean;
};

/**
 * Saved filters for a page that keeps its filters only while it is open:
 * what its filters bar needs, and the saved filter it restores on opening.
 *
 * The restore waits for the saved filters and for `ready`, so a filter is
 * judged against loaded data rather than an empty first render. It never
 * overwrites what the user changed before then.
 */
export function useScopedSavedFilters<State>({
  scope,
  state,
  replaceState,
  empty,
  fromSaved,
  signature: signatureOf,
  conditions: conditionsOf,
  ready = true,
  readyFailed = false,
  applicable,
}: {
  scope: SavedFilterScope;
  state: State;
  replaceState: (next: State) => void;
  empty: () => State;
  /**
   * The state a saved filter, from any page, holds here, and how many of its
   * conditions this page leaves out; null when this version cannot read it.
   */
  fromSaved: (record: SavedFilterRecord) => SavedFilterReading<State> | null;
  signature: (state: State) => string;
  conditions: (state: State) => Record<string, unknown>;
  /** False until the data `applicable` reads has loaded. */
  ready?: boolean;
  /** True when that data failed to load; the page settles without a restore. */
  readyFailed?: boolean;
  /** False for a readable filter the user cannot use here. */
  applicable?: (state: State) => boolean;
}): ScopedSavedFiltersBinding {
  const snapshot = useSavedFilters(scope);

  const latest = React.useRef({ fromSaved, signatureOf, applicable });
  React.useLayoutEffect(() => {
    latest.current = { fromSaved, signatureOf, applicable };
  });

  const usableState = React.useCallback(
    (record: SavedFilterRecord): State | null => {
      const { fromSaved: read, applicable: allowed } = latest.current;
      const next = read(record)?.state ?? null;
      return next && (!allowed || allowed(next)) ? next : null;
    },
    [],
  );

  const apply = React.useCallback(
    (saved: SavedFilterRecord | null) => {
      if (!saved) {
        replaceState(empty());
        return;
      }
      // A filter that cannot be read or used here is never applied.
      const next = usableState(saved);
      if (next) replaceState(next);
    },
    [empty, replaceState, usableState],
  );

  const signature = React.useMemo(
    () => signatureOf(state),
    [signatureOf, state],
  );

  // What the page asked for when it opened; a different signature at restore
  // time means the user has already changed the filters.
  const opened = React.useRef(signature);
  const restored = React.useRef(false);
  const [settled, setSettled] = React.useState(false);
  React.useEffect(() => {
    if (restored.current) return;
    const step = savedFilterRestoreStep({
      savedFilters: snapshot.status,
      ready,
      readyFailed,
    });
    if (step === "wait") return;
    if (step === "skip") {
      // Without the saved filters, or the data that judges them, nothing
      // is restored; the page loads with the filters it has.
      restored.current = true;
      setSettled(true);
      return;
    }
    restored.current = true;
    setSettled(true);
    const firstOpen = claimCatalogOpen(scope);
    if (signature !== opened.current) {
      setActiveSavedFilterId(scope, null);
      return;
    }
    const preferred = savedFilterToRestore({
      scope,
      items: snapshot.items,
      activeId: snapshot.activeId,
      firstOpen,
      usable: (item) => usableState(item) !== null,
    });
    setActiveSavedFilterId(scope, preferred?.id ?? null);
    if (preferred) apply(preferred);
  }, [
    apply,
    ready,
    readyFailed,
    scope,
    signature,
    snapshot.activeId,
    snapshot.items,
    snapshot.status,
    usableState,
  ]);

  const conditions = React.useCallback(
    () => conditionsOf(state),
    [conditionsOf, state],
  );
  const savedSignature = React.useCallback((saved: SavedFilterRecord) => {
    const next = latest.current.fromSaved(saved);
    return next ? latest.current.signatureOf(next.state) : null;
  }, []);
  const skipped = React.useCallback(
    (saved: SavedFilterRecord) => latest.current.fromSaved(saved)?.skipped ?? 0,
    [],
  );
  const isApplicable = React.useCallback(
    (saved: SavedFilterRecord) => usableState(saved) !== null,
    [usableState],
  );
  return React.useMemo(
    () => ({
      scope,
      signature,
      savedSignature,
      skipped,
      conditions,
      view: null,
      apply,
      applicable: isApplicable,
      settled,
    }),
    [
      apply,
      conditions,
      isApplicable,
      savedSignature,
      scope,
      settled,
      signature,
      skipped,
    ],
  );
}
