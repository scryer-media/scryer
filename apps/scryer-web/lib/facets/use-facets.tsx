import * as React from "react";

import { useInstanceFeatures } from "@/lib/context/instance-features-context";
import { useUiSettings } from "@/lib/context/ui-settings-context";
import type { FacetDefinition } from "@/lib/facets/registry";
import {
  catalogRedirectView,
  combineHiddenFacets,
  filterVisibleFacets,
  hiddenFacetsFromUiSettings,
  hideUnusableCatalogFacets,
  isFacetVisible,
  visibleFacetOr,
  visibleFacets,
  visibleFacetValues,
  type HiddenFacets,
} from "@/lib/facets/visibility";
import type { Facet } from "@/lib/types/titles";
import type { CatalogDiscoveryItem } from "@/lib/types";
import { discoveryItemFacet } from "@/lib/utils/discovery-actions";

export type FacetVisibility = {
  /** Visible facets in registry order. Enumerate these, never the registry. */
  facets: FacetDefinition[];
  /** Domain ids of the visible facets (`MOVIE`, `SERIES`, `ANIME`). */
  ids: Facet[];
  /** View ids of the visible facets (`movies`, `series`, `anime`). */
  viewIds: string[];
  hidden: HiddenFacets;
  /** Whether a facet in any spelling is visible; unknown values are. */
  isVisible: (value: string | null | undefined) => boolean;
  /** Keeps items whose facet is visible; items with no facet are kept. */
  filter: <T>(
    items: readonly T[],
    facetOf: (item: T) => string | null | undefined,
  ) => T[];
  /** Filters fixed facet values, keeping any listed in `keep`. */
  values: <T extends string>(
    values: readonly T[],
    keep?: readonly string[],
  ) => T[];
  /** `facet` when visible, else the first visible facet. */
  visibleOr: (facet: Facet) => Facet;
  /** See `catalogRedirectView`. */
  redirectFor: (view: string) => string | null;
};

export function facetVisibility(hidden: HiddenFacets): FacetVisibility {
  const facets = visibleFacets(hidden);
  return {
    facets,
    ids: facets.map((facet) => facet.id),
    viewIds: facets.map((facet) => facet.viewId),
    hidden,
    isVisible: (value) => isFacetVisible(value, hidden),
    filter: (items, facetOf) => filterVisibleFacets(items, facetOf, hidden),
    values: (values, keep) => visibleFacetValues(values, hidden, keep),
    visibleOr: (facet) => visibleFacetOr(facet, hidden),
    redirectFor: (view) => catalogRedirectView(view, hidden),
  };
}

/**
 * The one way UI code learns which facets to offer. Any list, tab, chip,
 * picker, nav entry or search section that enumerates facets reads it here so
 * the facets an administrator turned off and the ones the user hid apply
 * everywhere at once.
 */
export function useFacets(): FacetVisibility {
  const { hiddenFacets } = useUiSettings().uiSettings;
  const { disabledFacets } = useInstanceFeatures();
  const key = hiddenFacets.join(",");
  const disabledKey = disabledFacets.join(",");
  return React.useMemo(
    () =>
      facetVisibility(
        combineHiddenFacets(
          hiddenFacetsFromUiSettings(key ? key.split(",") : []),
          disabledKey ? disabledKey.split(",") : [],
        ),
      ),
    [key, disabledKey],
  );
}

/**
 * `useFacets()` narrowed for the catalog entries only (navigation, route
 * commands and the redirect to a catalog): it also leaves out the facets the
 * user cannot view, request into, add to or manage. Pickers, discovery and
 * search keep using `useFacets()`.
 */
export function useCatalogFacets(): FacetVisibility {
  const base = useFacets();
  const { viewableFacets } = useInstanceFeatures();
  const viewableKey = viewableFacets ? viewableFacets.join(",") : null;
  return React.useMemo(() => {
    const viewable =
      viewableKey === null ? null : viewableKey ? viewableKey.split(",") : [];
    const hidden = hideUnusableCatalogFacets(base.hidden, viewable);
    return hidden === base.hidden ? base : facetVisibility(hidden);
  }, [base, viewableKey]);
}

/** Facets an administrator turned off for the whole instance. */
export function useInstanceDisabledFacets(): ReadonlySet<Facet> {
  const { disabledFacets } = useInstanceFeatures();
  const key = disabledFacets.join(",");
  return React.useMemo(
    () => combineHiddenFacets(new Set(), key ? key.split(",") : []),
    [key],
  );
}

/** Renders `children` once per visible facet, in registry order. */
export function ForEachFacet({
  children,
}: {
  children: (facet: FacetDefinition, index: number) => React.ReactNode;
}) {
  const { facets } = useFacets();
  return <>{facets.map((facet, index) => children(facet, index))}</>;
}

/** Renders `children` only while `facet` (any spelling) is visible. */
export function FacetGate({
  facet,
  children,
  fallback = null,
}: {
  facet: string | null | undefined;
  children: React.ReactNode;
  fallback?: React.ReactNode;
}) {
  const { isVisible } = useFacets();
  return <>{isVisible(facet) ? children : fallback}</>;
}

/**
 * `discoveryItemFacet` bound to the user's hidden facets, so an anime film is
 * offered as a Movie while Anime is hidden. Use it for every discovery or
 * recommendation item instead of reading `contentType` directly.
 */
export function useDiscoveryItemFacet(): (
  item: Pick<CatalogDiscoveryItem, "contentType" | "targetKind">,
) => Facet | null {
  const { hidden } = useFacets();
  return React.useCallback(
    (item) => discoveryItemFacet(item, hidden),
    [hidden],
  );
}
