import type { UseGlobalSearchResult } from "@/lib/hooks/use-global-search";
import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import type { Facet, LibraryRecord } from "@/lib/types";

/** The search result and the facet an Add or Request dialog acts on. */
export type CatalogDialogTarget = {
  result: MetadataTvdbSearchItem;
  facet: Facet;
  /** The libraries to offer, when fewer than the facet's own. */
  libraries?: LibraryRecord[];
};

/**
 * What the Add dialog reads by facet. It takes a real target, so nothing is
 * looked up for a facet nobody chose.
 */
export function addDialogLookups(
  target: CatalogDialogTarget,
  catalog: Pick<
    UseGlobalSearchResult,
    | "librariesByFacet"
    | "resolveDefaultQualityProfileIdForFacet"
    | "rootFoldersByFacet"
  >,
) {
  const { facet, libraries } = target;
  return {
    defaultQualityProfileId:
      catalog.resolveDefaultQualityProfileIdForFacet(facet),
    manageableLibraries: libraries ?? catalog.librariesByFacet[facet] ?? [],
    rootFolderOptions: catalog.rootFoldersByFacet[facet] ?? [],
  };
}

/** What the Request dialog reads by facet, likewise only for a real target. */
export function requestDialogLookups(
  target: CatalogDialogTarget,
  catalog: Pick<UseGlobalSearchResult, "requestableLibrariesByFacet">,
) {
  return {
    requestableLibraries:
      target.libraries ??
      catalog.requestableLibrariesByFacet[target.facet] ??
      [],
  };
}

/**
 * The target a dialog renders: the open one, else the last one it had, so a
 * closing dialog keeps its content while it animates out. Null until the
 * dialog first has a target, and then nothing is rendered or looked up.
 */
export function dialogTargetToRender<T>(
  target: T | null,
  last: T | null,
): T | null {
  return target ?? last;
}
