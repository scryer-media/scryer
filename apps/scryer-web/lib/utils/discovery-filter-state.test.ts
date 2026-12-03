import assert from "node:assert/strict";
import test from "node:test";

import type { Facet } from "../types/index.ts";
import {
  SAVED_DISCOVERY_FILTER_VERSION,
  discoveryFilterConditionCount,
  discoveryFilterSignature,
  discoveryFiltersFromSaved,
  discoveryHomeFiltersFromState,
  discoverySavedFilterApplicable,
  emptyDiscoveryFilterState,
  normalizeDiscoveryFilterState,
  savedDiscoveryFilterConditions,
  type DiscoveryFilterState,
} from "./discovery-filter-state.ts";

const ALL_FACETS: readonly Facet[] = ["MOVIE", "SERIES", "ANIME"];

function state(
  updates: Partial<DiscoveryFilterState> = {},
): DiscoveryFilterState {
  return { ...emptyDiscoveryFilterState(), ...updates };
}

const RATING_ROW = {
  id: "r1",
  source: "imdb",
  operator: "AT_LEAST" as const,
  value: "7",
  maximum: "",
  minimumVotes: null,
};

test("an empty state sends no conditions", () => {
  assert.deepEqual(discoveryHomeFiltersFromState(state(), ALL_FACETS), {
    contentTypes: [],
    genreTagKeys: [],
    themeTagKeys: [],
    studioSlugs: [],
  });
  assert.equal(discoveryFilterConditionCount(state()), 0);
});

test("choosing every discoverable facet is the same as choosing none", () => {
  const all = discoveryHomeFiltersFromState(
    state({ contentTypes: ["MOVIE", "SERIES"] }),
    ["MOVIE", "SERIES"],
  );
  assert.deepEqual(all.contentTypes, []);
  const some = discoveryHomeFiltersFromState(
    state({ contentTypes: ["SERIES"] }),
    ["MOVIE", "SERIES"],
  );
  assert.deepEqual(some.contentTypes, ["SERIES"]);
  // A facet the viewer cannot discover is never sent.
  const hidden = discoveryHomeFiltersFromState(
    state({ contentTypes: ["ANIME", "MOVIE"] }),
    ["MOVIE", "SERIES"],
  );
  assert.deepEqual(hidden.contentTypes, ["MOVIE"]);
});

test("only complete rows reach the wire, with sorted value lists", () => {
  const filters = discoveryHomeFiltersFromState(
    state({
      excludeGenreTagKeys: ["horror", "comedy", "horror"],
      ratings: [RATING_ROW, { ...RATING_ROW, id: "r2", value: "" }],
      ratingsMatch: "ANY",
      ratingsIncludeUnrated: true,
      values: {
        COUNTRY: { include: ["XB", "XA"], exclude: [] },
        AGE_RATING: { include: [], exclude: [] },
      },
      texts: [
        {
          id: "t1",
          field: "ORIGINAL_TITLE",
          operator: "CONTAINS",
          value: " zulu ",
        },
        { id: "t2", field: "TITLE", operator: "CONTAINS", value: "  " },
      ],
    }),
    ALL_FACETS,
  );
  assert.deepEqual(filters.excludeGenreTagKeys, ["comedy", "horror"]);
  assert.equal(filters.excludeThemeTagKeys, undefined);
  assert.deepEqual(filters.ratings, [
    { source: "imdb", operator: "AT_LEAST", value: 7 },
  ]);
  assert.equal(filters.ratingsMatch, "ANY");
  assert.equal(filters.ratingsIncludeUnrated, true);
  assert.deepEqual(filters.values, [
    { field: "COUNTRY", include: ["XA", "XB"] },
  ]);
  assert.deepEqual(filters.texts, [
    { field: "ORIGINAL_TITLE", operator: "CONTAINS", value: "zulu" },
  ]);
});

test("rating options are not sent without a complete rating row", () => {
  const filters = discoveryHomeFiltersFromState(
    state({
      ratings: [{ ...RATING_ROW, value: "" }],
      ratingsMatch: "ANY",
      ratingsIncludeUnrated: true,
    }),
    ALL_FACETS,
  );
  assert.equal(filters.ratings, undefined);
  assert.equal(filters.ratingsMatch, undefined);
  assert.equal(filters.ratingsIncludeUnrated, undefined);
});

test("the signature ignores order and rows still being typed", () => {
  const base = state({
    genreTagKeys: ["drama", "comedy"],
    ratings: [RATING_ROW],
  });
  const same = state({
    genreTagKeys: ["comedy", "drama"],
    ratings: [RATING_ROW, { ...RATING_ROW, id: "r2", value: "" }],
    texts: [{ id: "t1", field: "TITLE", operator: "CONTAINS", value: "" }],
  });
  assert.equal(discoveryFilterSignature(base), discoveryFilterSignature(same));
  assert.notEqual(
    discoveryFilterSignature(base),
    discoveryFilterSignature({ ...base, ratingsMatch: "ANY" }),
  );
  assert.notEqual(
    discoveryFilterSignature(base),
    discoveryFilterSignature({ ...base, contentTypes: ["MOVIE"] }),
  );
});

test("the condition count counts each row and each narrowed field once", () => {
  assert.equal(
    discoveryFilterConditionCount(
      state({
        contentTypes: ["MOVIE"],
        genreTagKeys: ["drama", "comedy"],
        excludeThemeTagKeys: ["time-travel"],
        minimumYear: 1990,
        ratings: [RATING_ROW, { ...RATING_ROW, id: "r2", source: "tmdb" }],
        ratingsMatch: "ANY",
        values: { COUNTRY: { include: ["XA"], exclude: ["XB"] } },
        texts: [
          { id: "t1", field: "TITLE", operator: "CONTAINS", value: "zulu" },
        ],
      }),
    ),
    // facet + genres + excluded themes + year + two ratings + one value + one text
    8,
  );
});

test("a saved filter round-trips and a newer version is never read", () => {
  const original = state({
    contentTypes: ["SERIES"],
    excludeGenreTagKeys: ["horror"],
    maximumYear: 2010,
    ratings: [RATING_ROW],
    values: { ORIGINAL_LANGUAGE: { include: ["xx"], exclude: [] } },
    texts: [
      { id: "t1", field: "TITLE", operator: "STARTS_WITH", value: "Zulu" },
    ],
  });
  const saved = savedDiscoveryFilterConditions(original);
  assert.equal(saved.version, SAVED_DISCOVERY_FILTER_VERSION);
  const restored = discoveryFiltersFromSaved(JSON.parse(JSON.stringify(saved)));
  assert.ok(restored);
  assert.equal(
    discoveryFilterSignature(restored),
    discoveryFilterSignature(original),
  );
  assert.equal(
    discoveryFiltersFromSaved({ version: SAVED_DISCOVERY_FILTER_VERSION + 1 }),
    null,
  );
  assert.equal(discoveryFiltersFromSaved(null), null);
  assert.equal(discoveryFiltersFromSaved("not a filter"), null);
});

test("normalization drops unknown facets, fields and malformed parts", () => {
  const normalized = normalizeDiscoveryFilterState({
    contentTypes: ["MOVIE", "PODCAST", 3],
    genreTagKeys: ["drama", 5],
    minimumYear: "soon",
    ratingsMatch: "SOMETIMES",
    values: {
      COUNTRY: { include: ["XA"], exclude: [] },
      NETWORK: { include: ["XN"], exclude: [] },
    },
    texts: [
      { id: "t1", field: "TITLE", operator: "CONTAINS", value: "zulu" },
      { id: "t2", field: "OVERVIEW", operator: "CONTAINS", value: "zulu" },
    ],
  });
  assert.deepEqual(normalized.contentTypes, ["MOVIE"]);
  assert.deepEqual(normalized.genreTagKeys, ["drama"]);
  assert.equal(normalized.minimumYear, null);
  assert.equal(normalized.ratingsMatch, "ALL");
  assert.deepEqual(Object.keys(normalized.values), ["COUNTRY"]);
  assert.deepEqual(
    normalized.texts.map((row) => row.field),
    ["TITLE"],
  );
});

test("a saved filter applies only when a facet it asks for is discoverable", () => {
  const animeOnly = state({ contentTypes: ["ANIME"] });
  assert.equal(discoverySavedFilterApplicable(animeOnly, ["MOVIE"]), false);
  assert.equal(
    discoverySavedFilterApplicable(animeOnly, ["MOVIE", "ANIME"]),
    true,
  );
  assert.equal(discoverySavedFilterApplicable(state(), ["SERIES"]), true);
  assert.equal(discoverySavedFilterApplicable(state(), []), false);
});
