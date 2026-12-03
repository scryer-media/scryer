// Discover's filter panel state, its wire form, and the form a saved filter
// keeps. Rows stay as typed until they reach the wire, so a row still being
// typed neither reloads the page nor draws a refusal.

import type { Facet } from "../types/index.ts";
import type {
  DiscoveryHomeFilters,
  DiscoveryTextField,
  DiscoveryValueField,
} from "../types/discovery.ts";
import {
  filterNumberInRange,
  filterNumberRow,
  filterRatingRow,
  filterRecord,
  filterRows,
  filterStrings,
  filterTextRow,
  filterValueSelections,
} from "./catalog-filter-persistence.ts";
import {
  TITLE_CONTENT_RATING_NUMBER_FIELDS,
  titleCatalogCompleteRows,
  titleCatalogNumberInput,
  titleCatalogRatingInput,
  titleCatalogSortedUnique,
  titleCatalogTextInput,
  titleCatalogValueConditions,
  type TitleCatalogMatch,
  type TitleCatalogNumberRow,
  type TitleCatalogRatingRow,
  type TitleContentRatingNumberField,
  type TitleCatalogTextRow,
  type TitleCatalogValueSelection,
} from "./title-catalog-query.ts";

export const DISCOVERY_VALUE_FIELDS: readonly DiscoveryValueField[] = [
  "ORIGINAL_LANGUAGE",
  "COUNTRY",
  "AGE_RATING",
];
export const DISCOVERY_TEXT_FIELDS: readonly DiscoveryTextField[] = [
  "TITLE",
  "ORIGINAL_TITLE",
];
const DISCOVERY_FACETS: readonly Facet[] = ["MOVIE", "SERIES", "ANIME"];

export type DiscoveryTextRow = Omit<TitleCatalogTextRow, "field"> & {
  field: DiscoveryTextField;
};

/** A number row over the content ratings, the ones Discover compares. */
export type DiscoveryNumberRow = Omit<TitleCatalogNumberRow, "field"> & {
  field: TitleContentRatingNumberField;
};

export type DiscoveryFilterState = {
  /** The facets chosen; empty means every facet the viewer can discover. */
  contentTypes: Facet[];
  genreTagKeys: string[];
  excludeGenreTagKeys: string[];
  themeTagKeys: string[];
  excludeThemeTagKeys: string[];
  studioSlugs: string[];
  /** Null leaves the year open on that side. */
  minimumYear: number | null;
  maximumYear: number | null;
  ratings: TitleCatalogRatingRow[];
  ratingsMatch: TitleCatalogMatch;
  ratingsIncludeUnrated: boolean;
  values: Partial<Record<DiscoveryValueField, TitleCatalogValueSelection>>;
  texts: DiscoveryTextRow[];
  numbers: DiscoveryNumberRow[];
};

export function emptyDiscoveryFilterState(): DiscoveryFilterState {
  return {
    contentTypes: [],
    genreTagKeys: [],
    excludeGenreTagKeys: [],
    themeTagKeys: [],
    excludeThemeTagKeys: [],
    studioSlugs: [],
    minimumYear: null,
    maximumYear: null,
    ratings: [],
    ratingsMatch: "ALL",
    ratingsIncludeUnrated: false,
    values: {},
    texts: [],
    numbers: [],
  };
}

/** A filter state read from storage; unreadable parts drop out. */
export function normalizeDiscoveryFilterState(
  value: unknown,
): DiscoveryFilterState {
  const state = filterRecord(value);
  return {
    contentTypes: filterStrings(state.contentTypes).filter(
      (facet): facet is Facet =>
        (DISCOVERY_FACETS as readonly string[]).includes(facet),
    ),
    genreTagKeys: filterStrings(state.genreTagKeys),
    excludeGenreTagKeys: filterStrings(state.excludeGenreTagKeys),
    themeTagKeys: filterStrings(state.themeTagKeys),
    excludeThemeTagKeys: filterStrings(state.excludeThemeTagKeys),
    studioSlugs: filterStrings(state.studioSlugs),
    minimumYear: filterNumberInRange(state.minimumYear, 9999, true),
    maximumYear: filterNumberInRange(state.maximumYear, 9999, true),
    ratings: filterRows(state.ratings, filterRatingRow),
    ratingsMatch: state.ratingsMatch === "ANY" ? "ANY" : "ALL",
    ratingsIncludeUnrated: state.ratingsIncludeUnrated === true,
    values: filterValueSelections(state.values, DISCOVERY_VALUE_FIELDS),
    texts: filterRows(state.texts, filterTextRow(DISCOVERY_TEXT_FIELDS)),
    numbers: filterRows(
      state.numbers,
      filterNumberRow(TITLE_CONTENT_RATING_NUMBER_FIELDS),
    ),
  };
}

/**
 * What Discover asks the server for. Only complete rows are sent, lists are
 * sorted, and empty parts are left out, so two states that show the same
 * titles send the same filters.
 */
export function discoveryHomeFiltersFromState(
  state: DiscoveryFilterState,
  discoverableFacets: readonly Facet[],
): DiscoveryHomeFilters {
  const contentTypes = discoverableFacets.filter((facet) =>
    state.contentTypes.includes(facet),
  );
  const ratings = titleCatalogCompleteRows(
    state.ratings,
    titleCatalogRatingInput,
  );
  const values = titleCatalogValueConditions(
    state.values,
    DISCOVERY_VALUE_FIELDS,
  );
  const texts = titleCatalogCompleteRows(state.texts, titleCatalogTextInput);
  const numbers = titleCatalogCompleteRows(
    state.numbers,
    titleCatalogNumberInput,
  );
  const excludeGenreTagKeys = titleCatalogSortedUnique(
    state.excludeGenreTagKeys,
  );
  const excludeThemeTagKeys = titleCatalogSortedUnique(
    state.excludeThemeTagKeys,
  );
  return {
    // Every discoverable facet chosen is the same as none.
    contentTypes:
      contentTypes.length === discoverableFacets.length ? [] : contentTypes,
    genreTagKeys: state.genreTagKeys,
    themeTagKeys: state.themeTagKeys,
    studioSlugs: state.studioSlugs,
    ...(state.minimumYear !== null ? { minimumYear: state.minimumYear } : {}),
    ...(state.maximumYear !== null ? { maximumYear: state.maximumYear } : {}),
    ...(excludeGenreTagKeys.length > 0 ? { excludeGenreTagKeys } : {}),
    ...(excludeThemeTagKeys.length > 0 ? { excludeThemeTagKeys } : {}),
    ...(ratings.length > 0
      ? {
          ratings,
          ...(state.ratingsMatch === "ANY"
            ? { ratingsMatch: "ANY" as const }
            : {}),
          ...(state.ratingsIncludeUnrated
            ? { ratingsIncludeUnrated: true }
            : {}),
        }
      : {}),
    ...(values.length > 0 ? { values } : {}),
    ...(texts.length > 0 ? { texts } : {}),
    ...(numbers.length > 0 ? { numbers } : {}),
  };
}

/**
 * What a state would ask for, independent of which facets the viewer can
 * discover. Two states with one signature show the same titles, so a row
 * still being typed is not an unsaved change.
 */
export function discoveryFilterSignature(state: DiscoveryFilterState): string {
  const filters = discoveryHomeFiltersFromState(state, DISCOVERY_FACETS);
  // Text rows are ANDed, so their order changes nothing.
  const texts = filters.texts
    ? [...filters.texts].sort((left, right) =>
        JSON.stringify(left).localeCompare(JSON.stringify(right)),
      )
    : undefined;
  return JSON.stringify({
    ...filters,
    ...(texts ? { texts } : {}),
    contentTypes: DISCOVERY_FACETS.filter((facet) =>
      state.contentTypes.includes(facet),
    ),
    genreTagKeys: [...state.genreTagKeys].sort(),
    themeTagKeys: [...state.themeTagKeys].sort(),
    studioSlugs: [...state.studioSlugs].sort(),
  });
}

/**
 * How many conditions a state applies, for a short summary: each row and each
 * narrowed field counts once.
 */
export function discoveryFilterConditionCount(
  state: DiscoveryFilterState,
): number {
  const filters: Record<string, unknown> = discoveryHomeFiltersFromState(
    state,
    DISCOVERY_FACETS,
  );
  let count = state.contentTypes.length > 0 ? 1 : 0;
  for (const [key, value] of Object.entries(filters)) {
    if (
      key === "contentTypes" ||
      key === "ratingsMatch" ||
      key === "ratingsIncludeUnrated"
    ) {
      continue;
    }
    if (Array.isArray(value)) {
      const perRow =
        key === "ratings" ||
        key === "values" ||
        key === "texts" ||
        key === "numbers";
      count += perRow ? value.length : value.length > 0 ? 1 : 0;
    } else if (value !== null && value !== undefined) {
      count += 1;
    }
  }
  return count;
}

/**
 * Whether a saved filter can apply for a viewer who can discover
 * `discoverableFacets`. One limited to facets the viewer cannot discover,
 * hidden or turned off, would show nothing, so it is never applied.
 */
export function discoverySavedFilterApplicable(
  state: DiscoveryFilterState,
  discoverableFacets: readonly Facet[],
): boolean {
  if (discoverableFacets.length === 0) return false;
  return (
    state.contentTypes.length === 0 ||
    state.contentTypes.some((facet) => discoverableFacets.includes(facet))
  );
}
