import * as React from "react";

import {
  useScopedSavedFilters,
  type ScopedSavedFiltersBinding,
} from "@/lib/hooks/use-scoped-saved-filters";
import type { Facet } from "@/lib/types";
import {
  discoveryFilterSignature,
  discoveryFiltersFromSaved,
  discoverySavedFilterApplicable,
  emptyDiscoveryFilterState,
  savedDiscoveryFilterConditions,
  type DiscoveryFilterState,
} from "@/lib/utils/discovery-filter-state";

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
  return useScopedSavedFilters({
    scope: "DISCOVER",
    state,
    replaceState,
    empty: emptyDiscoveryFilterState,
    fromSaved: discoveryFiltersFromSaved,
    signature: discoveryFilterSignature,
    conditions: savedDiscoveryFilterConditions,
    ready,
    readyFailed,
    applicable,
  });
}
