import { resolveDefaultMonitorType } from "../utils/default-monitor-type.ts";
import { facetById, facetForView } from "./registry.ts";
import { resolveFacetId } from "./visibility.ts";
import type { Translate } from "@/components/root/types";
import type { Facet, MonitorType } from "@/lib/types/titles";
import type { ViewId } from "@/components/root/types";
import type { MetadataCatalogMonitorType } from "@/lib/hooks/use-global-search";

export function sectionLabelForFacet(t: Translate, facetId: Facet): string {
  const def = facetById(facetId);
  return def ? t(def.searchLabelKey) : facetId;
}

/** i18n key of a title's facet badge; a generic one for an unknown facet. */
export function facetBadgeLabelKey(facet: Facet): string {
  return facetById(facet)?.searchLabelKey ?? "label.unknown";
}

/**
 * The catalog view of a facet in any spelling. Null for a facet this build
 * does not know: there is no page to open for it.
 */
export function viewFromFacet(facet: string | null | undefined): ViewId | null {
  const facetId = resolveFacetId(facet);
  return facetId
    ? ((facetById(facetId)?.viewId ?? null) as ViewId | null)
    : null;
}

export function defaultMonitorTypeForFacet(
  facetId: Facet,
  saved?: MonitorType | null,
): MetadataCatalogMonitorType {
  return resolveDefaultMonitorType(
    facetId,
    saved,
    facetById(facetId)?.defaultMonitorType ?? "MONITORED",
  );
}

export function facetFromView(viewId: string): Facet | undefined {
  return facetForView(viewId)?.id;
}
