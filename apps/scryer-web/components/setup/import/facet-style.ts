import type { WizardFacet } from "@/lib/hooks/use-external-import-setup";

/**
 * The facet colours themselves now live in `lib/facets/style`, shared with the
 * settings pickers; the wizard keeps importing them from here.
 */
export {
  facetPillStyle,
  facetStyle,
  type FacetStyle,
} from "@/lib/facets/style";

const FACET_LABEL_KEYS: Record<WizardFacet, string> = {
  MOVIE: "setup.facetMovies",
  SERIES: "setup.facetSeries",
  ANIME: "setup.facetAnime",
};

/**
 * i18n key for a facet's display label; a generic one for a facet this build
 * does not know.
 */
export function facetLabelKey(facet: WizardFacet): string {
  return FACET_LABEL_KEYS[facet] ?? "label.unknown";
}
