import { FACET_IDS } from "../facets/registry.ts";
import { resolveFacetId } from "../facets/visibility.ts";
import type { Facet } from "../types/titles.ts";

/**
 * A facet-scoped notification subscription stores its facets as one
 * comma-separated `scopeId` of lowercase ids ("movie,series"). The server
 * matches each id against an event's facet without regard to case. The form
 * and the saved value both go through these two functions, so the picker and
 * the stored scope cannot disagree on spelling.
 */

/** The facets a stored scope names, in registry order. Unknown ids are left out. */
export function parseNotificationFacetScope(
  scopeId: string | null | undefined,
): Facet[] {
  if (!scopeId) {
    return [];
  }

  const selected = new Set<Facet>();
  for (const token of scopeId.split(",")) {
    const facet = resolveFacetId(token);
    if (facet) {
      selected.add(facet);
    }
  }

  return FACET_IDS.filter((facet) => selected.has(facet));
}

/** The stored scope for a set of facets; empty when none is picked. */
export function serializeNotificationFacetScope(
  facets: Iterable<Facet>,
): string {
  const selected = new Set(facets);
  return FACET_IDS.filter((facet) => selected.has(facet))
    .map((facet) => facet.toLowerCase())
    .join(",");
}
