import * as React from "react";

import {
  useScopedSavedFilters,
  type ScopedSavedFiltersBinding,
} from "@/lib/hooks/use-scoped-saved-filters";
import type { Facet } from "@/lib/types";
import type { SavedFilterRecord } from "@/lib/types/settings";
import {
  discoveryFilterSignature,
  discoverySavedFilterApplicable,
  emptyDiscoveryFilterState,
  type DiscoveryFilterState,
} from "@/lib/utils/discovery-filter-state";
import {
  discoverStateFromPortable,
  portableFromDiscover,
  readSavedFilter,
  savedFilterConditions,
} from "@/lib/utils/saved-filter-conditions";

/** What a filter saved on any page holds on Discover. */
function discoverFromSaved(record: SavedFilterRecord) {
  const portable = readSavedFilter(record.conditions, record.scope);
  return portable ? discoverStateFromPortable(portable, record.scope) : null;
}

function discoverConditions(state: DiscoveryFilterState) {
  return savedFilterConditions(portableFromDiscover(state));
}

/**
 * Saved filters for Discover: what its filters bar needs. Discover keeps its
 * filters only while it is open, so each time it opens it shows the saved
 * filter last chosen; the first time in a page session, the default wins.
 * Nothing is restored until `ready` says which facets the user can discover;
 * when they cannot be loaded (`readyFailed`), Discover settles without one.
 */
export function useDiscoverySavedFilters({
  state,
  replaceState,
  discoverableFacets,
  ready,
  readyFailed,
}: {
  state: DiscoveryFilterState;
  replaceState: (next: DiscoveryFilterState) => void;
  discoverableFacets: readonly Facet[];
  ready: boolean;
  readyFailed: boolean;
}): ScopedSavedFiltersBinding {
  const applicable = React.useCallback(
    (saved: DiscoveryFilterState) =>
      discoverySavedFilterApplicable(saved, discoverableFacets),
    [discoverableFacets],
  );
  // Every discoverable facet chosen reads as none chosen, the way the page
  // sends it, so a filter that names the only facet the viewer can discover
  // does not show as changed once it is applied.
  const signature = React.useCallback(
    (saved: DiscoveryFilterState) => {
      const chosen = saved.contentTypes.filter((facet) =>
        discoverableFacets.includes(facet),
      );
      return discoveryFilterSignature({
        ...saved,
        contentTypes: chosen.length === discoverableFacets.length ? [] : chosen,
      });
    },
    [discoverableFacets],
  );
  return useScopedSavedFilters({
    scope: "DISCOVER",
    state,
    replaceState,
    empty: emptyDiscoveryFilterState,
    fromSaved: discoverFromSaved,
    signature,
    conditions: discoverConditions,
    ready,
    readyFailed,
    applicable,
  });
}
