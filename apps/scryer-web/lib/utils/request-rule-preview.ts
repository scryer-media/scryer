import { resolveFacetId } from "../facets/visibility.ts";
import type { Facet } from "@/lib/types/titles";

/** What the request rule preview searches for while no library is chosen. */
export const REQUEST_PREVIEW_DEFAULT_FACET: Facet = "MOVIE";

/**
 * The kind of title the request rule preview searches for: the chosen
 * library's facet, or `null` when that facet cannot be read, so nothing is
 * searched under a facet the library does not have.
 */
export function requestPreviewSearchFacet(
  library: { facet: string } | null,
): Facet | null {
  return library
    ? resolveFacetId(library.facet)
    : REQUEST_PREVIEW_DEFAULT_FACET;
}
