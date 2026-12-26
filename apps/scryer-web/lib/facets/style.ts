import type { CSSProperties } from "react";

import type { Facet } from "@/lib/types/titles";

/**
 * Facet identity colors, mirroring the design hand-off's `facetColor()`:
 *   Movies → themeable accent · Series → sky · Anime → violet.
 * Movies uses the runtime-tunable `--scry-accent*` vars (never hardcode the
 * brand hex); Series/Anime use literal tints from the design tokens.
 */
export interface FacetStyle {
  dot: string;
  bg: string;
  border: string;
  text: string;
}

const FACET_STYLES: Record<Facet, FacetStyle> = {
  MOVIE: {
    dot: "var(--scry-facet-movie)",
    bg: "var(--scry-facet-movie-bg)",
    border: "var(--scry-facet-movie-border)",
    text: "var(--scry-facet-movie-text)",
  },
  SERIES: {
    dot: "var(--scry-facet-series)",
    bg: "var(--scry-facet-series-bg)",
    border: "var(--scry-facet-series-border)",
    text: "var(--scry-facet-series-text)",
  },
  ANIME: {
    dot: "var(--scry-facet-anime)",
    bg: "var(--scry-facet-anime-bg)",
    border: "var(--scry-facet-anime-border)",
    text: "var(--scry-facet-anime-text)",
  },
};

/** A facet this build does not know borrows no facet's identity. */
const NEUTRAL_FACET_STYLE: FacetStyle = {
  dot: "var(--scry-muted2)",
  bg: "var(--scry-inset)",
  border: "var(--scry-border3)",
  text: "var(--scry-muted2)",
};

export function facetStyle(facet: Facet | null | undefined): FacetStyle {
  return (facet && FACET_STYLES[facet]) || NEUTRAL_FACET_STYLE;
}

/** Inline style for a facet pill (dot + label chip). */
export function facetPillStyle(facet: Facet | null | undefined): CSSProperties {
  const style = facetStyle(facet);
  return {
    background: style.bg,
    border: `1px solid ${style.border}`,
    color: style.text,
  };
}

const FACET_BADGE_CLASSES: Record<Facet, string> = {
  MOVIE:
    "bg-[linear-gradient(135deg,rgba(var(--scry-facet-movie-rgb),0.96),rgba(var(--scry-facet-movie-rgb),0.72))] text-white",
  SERIES:
    "bg-[linear-gradient(135deg,rgba(var(--scry-facet-series-rgb),0.96),rgba(var(--scry-facet-series-rgb),0.72))] text-white",
  ANIME:
    "bg-[linear-gradient(135deg,rgba(var(--scry-facet-anime-rgb),0.96),rgba(var(--scry-facet-anime-rgb),0.72))] text-white",
};

const NEUTRAL_FACET_BADGE_CLASS =
  "bg-[rgba(4,6,12,0.82)] text-[var(--scry-muted2)]";

/** Classes of the solid facet badge worn over artwork. */
export function facetBadgeClass(facet: Facet | null | undefined): string {
  return (facet && FACET_BADGE_CLASSES[facet]) || NEUTRAL_FACET_BADGE_CLASS;
}
