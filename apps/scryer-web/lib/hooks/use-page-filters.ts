import * as React from "react";

import type { CatalogSavedFiltersBinding } from "@/components/views/media-content/catalog-saved-filters-bar";
import { setActiveSavedFilterId } from "@/lib/hooks/use-saved-filters";
import { useScopedSavedFilters } from "@/lib/hooks/use-scoped-saved-filters";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";
import {
  calendarStateFromPortable,
  historyStateFromPortable,
  portableFromCalendar,
  portableFromHistory,
  portableFromWanted,
  readSavedFilter,
  savedFilterConditions,
  wantedStateFromPortable,
  type PortableFilter,
  type SavedFilterReading,
} from "@/lib/utils/saved-filter-conditions";
import {
  calendarFilterConditionCount,
  calendarFilterSignature,
  emptyCalendarFilters,
  emptyHistoryFilters,
  emptyWantedFilters,
  historyFilterConditionCount,
  historyFilterSignature,
  wantedFilterConditionCount,
  wantedFilterSignature,
  type CalendarFilterState,
  type HistoryFilterState,
  type WantedFilterState,
} from "@/lib/utils/page-filter-state";

type PageFilterModel<State> = {
  scope: SavedFilterScope;
  empty: () => State;
  signature: (state: State) => string;
  count: (state: State) => number;
  /** The page's state as the form every page reads. */
  toPortable: (state: State) => PortableFilter;
  /** What a filter saved on any page holds here. */
  fromPortable: (
    portable: PortableFilter,
    origin: SavedFilterScope,
  ) => SavedFilterReading<State>;
};

function pageFilterModel<State>(model: PageFilterModel<State>) {
  return {
    ...model,
    fromSaved: (record: SavedFilterRecord) => {
      const portable = readSavedFilter(record.conditions, record.scope);
      return portable ? model.fromPortable(portable, record.scope) : null;
    },
    conditions: (state: State) =>
      savedFilterConditions(model.toPortable(state)),
  };
}

export const WANTED_FILTERS = pageFilterModel<WantedFilterState>({
  scope: "WANTED",
  empty: emptyWantedFilters,
  signature: wantedFilterSignature,
  count: wantedFilterConditionCount,
  toPortable: portableFromWanted,
  fromPortable: wantedStateFromPortable,
});

export const CALENDAR_FILTERS = pageFilterModel<CalendarFilterState>({
  scope: "CALENDAR",
  empty: emptyCalendarFilters,
  signature: calendarFilterSignature,
  count: calendarFilterConditionCount,
  toPortable: portableFromCalendar,
  fromPortable: calendarStateFromPortable,
});

export const HISTORY_FILTERS = pageFilterModel<HistoryFilterState>({
  scope: "HISTORY",
  empty: emptyHistoryFilters,
  signature: historyFilterSignature,
  count: historyFilterConditionCount,
  toPortable: portableFromHistory,
  fromPortable: historyStateFromPortable,
});

export type PageFilters<State> = {
  state: State;
  setState: (next: State) => void;
  clear: () => void;
  /** Conditions applied now; a row still being typed does not count. */
  count: number;
  /**
   * Changes only when the rows the page asks for change, so a load keyed on
   * it skips rows still being typed.
   */
  signature: string;
  /**
   * False until the opening restore is decided. A load keyed on `signature`
   * waits for it, so the page never loads the unrestored filters first.
   */
  settled: boolean;
  savedFilters: CatalogSavedFiltersBinding;
};

/**
 * A filters popover's working copy of a page's filters. An edit that leaves
 * the signature alone, such as a row still being typed, stays in the copy;
 * the page receives the state only when the rows it asks for change. A new
 * state from the page (a saved filter applied, Clear all) replaces the copy.
 */
export function useFilterDraft<State>(
  state: State,
  commit: (next: State) => void,
  signature: (state: State) => string,
): [State, (next: State) => void] {
  const [draft, setDraft] = React.useState(state);
  const [base, setBase] = React.useState(state);
  if (base !== state) {
    setBase(state);
    setDraft(state);
  }
  const change = React.useCallback(
    (next: State) => {
      setDraft(next);
      if (signature(next) !== signature(state)) commit(next);
    },
    [commit, signature, state],
  );
  return [draft, change];
}

/**
 * One page's filters, kept while the page is open, and its saved filters.
 * The saved filter last chosen, or on first open the default, is restored.
 */
export function usePageFilters<State>(
  model: ReturnType<typeof pageFilterModel<State>>,
): PageFilters<State> {
  const [state, setState] = React.useState<State>(model.empty);
  const savedFilters = useScopedSavedFilters({
    scope: model.scope,
    state,
    replaceState: setState,
    empty: model.empty,
    fromSaved: model.fromSaved,
    signature: model.signature,
    conditions: model.conditions,
  });
  const clear = React.useCallback(() => {
    setActiveSavedFilterId(model.scope, null);
    setState(model.empty());
  }, [model]);
  return {
    state,
    setState,
    clear,
    count: model.count(state),
    signature: savedFilters.signature,
    settled: savedFilters.settled,
    savedFilters,
  };
}
