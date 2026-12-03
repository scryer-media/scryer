import assert from "node:assert/strict";
import test from "node:test";

import {
  catalogFilterConditionCount,
  catalogFilterSignature,
  catalogFiltersFromSaved,
  emptyCatalogFilters,
  normalizeCatalogFilters,
  savedCatalogFilterConditions,
  type CatalogFilterState,
} from "./catalog-filter-persistence.ts";
import { TITLE_CATALOG_MAX_CONDITIONS_PER_KIND } from "./title-catalog-query.ts";

function withAdvanced(
  advanced: Partial<CatalogFilterState["advanced"]>,
  rest: Partial<Omit<CatalogFilterState, "advanced">> = {},
): CatalogFilterState {
  const empty = emptyCatalogFilters();
  return { ...empty, ...rest, advanced: { ...empty.advanced, ...advanced } };
}

test("normalization drops unknown sources, operators and fields and caps rows", () => {
  const state = normalizeCatalogFilters({
    advanced: {
      ratings: [
        { id: "a", source: "imdb", operator: "AT_LEAST", value: "7" },
        { id: "b", source: "unknown-source", operator: "AT_LEAST", value: "7" },
        { id: "c", source: "tmdb", operator: "SIDEWAYS", value: "7" },
      ],
      dates: [{ id: "d", kind: "NOT_A_KIND", operator: "IN_LAST", days: "7" }],
      texts: [{ id: "e", field: "TITLE", operator: "CONTAINS", value: "x" }],
      numbers: Array.from(
        { length: TITLE_CATALOG_MAX_CONDITIONS_PER_KIND + 5 },
        (_, i) => ({
          id: `n${i}`,
          field: "RUNTIME",
          operator: "AT_LEAST",
          value: "10",
        }),
      ),
      values: {
        COUNTRY: { include: ["US", "US", ""], exclude: ["GB"] },
        NOT_A_FIELD: { include: ["x"] },
      },
      ratingsMatch: "SOMETIMES",
      seasonsMonitored: ["ALL", "MOST"],
      hasMissingSeason: "yes",
    },
  });
  assert.deepEqual(
    state.advanced.ratings.map((row) => row.id),
    ["a"],
  );
  assert.equal(state.advanced.dates.length, 0);
  assert.equal(state.advanced.texts.length, 1);
  assert.equal(
    state.advanced.numbers.length,
    TITLE_CATALOG_MAX_CONDITIONS_PER_KIND,
  );
  assert.deepEqual(state.advanced.values, {
    COUNTRY: { include: ["US"], exclude: ["GB"] },
  });
  assert.equal(state.advanced.ratingsMatch, "ALL");
  assert.deepEqual(state.advanced.seasonsMonitored, ["ALL"]);
  assert.equal(state.advanced.hasMissingSeason, null);
});

test("normalization gives duplicate row ids fresh ones", () => {
  const state = normalizeCatalogFilters({
    advanced: {
      texts: [
        { id: "same", field: "TITLE", operator: "CONTAINS", value: "a" },
        { id: "same", field: "PATH", operator: "CONTAINS", value: "b" },
      ],
    },
  });
  const [first, second] = state.advanced.texts;
  assert.equal(first?.id, "same");
  assert.ok(second && second.id !== "same");
});

test("a row still being typed does not change the signature", () => {
  const base = withAdvanced({
    texts: [{ id: "t1", field: "TITLE", operator: "CONTAINS", value: "alpha" }],
  });
  const typing = withAdvanced({
    texts: [
      { id: "t1", field: "TITLE", operator: "CONTAINS", value: "alpha" },
      { id: "t2", field: "PATH", operator: "CONTAINS", value: "" },
    ],
  });
  assert.equal(catalogFilterSignature(typing), catalogFilterSignature(base));
  const changed = withAdvanced({
    texts: [{ id: "t9", field: "TITLE", operator: "CONTAINS", value: "beta" }],
  });
  assert.notEqual(
    catalogFilterSignature(changed),
    catalogFilterSignature(base),
  );
});

test("row ids and library order do not change the signature", () => {
  const a = withAdvanced(
    {
      texts: [
        { id: "x", field: "TITLE", operator: "CONTAINS", value: "alpha" },
      ],
    },
    { libraryIds: ["lib-1", "lib-2"] },
  );
  const b = withAdvanced(
    {
      texts: [
        { id: "y", field: "TITLE", operator: "CONTAINS", value: "alpha" },
      ],
    },
    { libraryIds: ["lib-2", "lib-1"] },
  );
  assert.equal(catalogFilterSignature(a), catalogFilterSignature(b));
});

test("a saved filter round-trips the filter state", () => {
  const state = withAdvanced(
    {
      genreTagKeys: ["drama"],
      excludeGenreTagKeys: ["horror"],
      ratings: [
        {
          id: "r1",
          source: "tomatoes",
          operator: "BETWEEN",
          value: "60",
          maximum: "90",
          minimumVotes: "100",
        },
      ],
      ratingsMatch: "ANY",
      ratingsIncludeUnrated: true,
      values: { ORIGINAL_LANGUAGE: { include: ["ja"], exclude: [] } },
      dates: [
        {
          id: "d1",
          kind: "ADDED",
          operator: "IN_LAST",
          days: "30",
          date: "",
          endDate: "",
        },
      ],
      seasonsMonitored: ["SOME"],
      hasMissingSeason: true,
    },
    { query: "sample", libraryIds: ["lib-1"] },
  );
  const saved = savedCatalogFilterConditions(state);
  assert.equal(saved.version, 1);
  const restored = catalogFiltersFromSaved(JSON.parse(JSON.stringify(saved)));
  assert.ok(restored);
  assert.deepEqual(restored, normalizeCatalogFilters(state));
  assert.equal(catalogFilterSignature(restored), catalogFilterSignature(state));
});

test("saved conditions without readable state restore as no filters", () => {
  assert.deepEqual(
    catalogFiltersFromSaved({ version: 1 }),
    emptyCatalogFilters(),
  );
  assert.deepEqual(
    catalogFiltersFromSaved({ version: 1, state: "nonsense" }),
    emptyCatalogFilters(),
  );
});

test("saved conditions of an unknown version are never read", () => {
  const state = savedCatalogFilterConditions(
    withAdvanced({ seasonsMonitored: ["SOME"] }),
  ).state;
  assert.equal(catalogFiltersFromSaved({ version: 2, state }), null);
  assert.equal(catalogFiltersFromSaved({ version: "1", state }), null);
  assert.equal(catalogFiltersFromSaved({ state }), null);
  assert.equal(catalogFiltersFromSaved(null), null);
  assert.equal(catalogFiltersFromSaved("nonsense"), null);
});

test("the condition count counts each complete row and each narrowed field once", () => {
  assert.equal(catalogFilterConditionCount(emptyCatalogFilters()), 0);
  const state = withAdvanced(
    {
      genreTagKeys: ["drama", "comedy"],
      ratings: [
        {
          id: "r1",
          source: "imdb",
          operator: "AT_LEAST",
          value: "7",
          maximum: "",
          minimumVotes: null,
        },
        {
          id: "r2",
          source: "tmdb",
          operator: "AT_LEAST",
          value: "6",
          maximum: "",
          minimumVotes: null,
        },
        {
          id: "r3",
          source: "trakt",
          operator: "AT_LEAST",
          value: "",
          maximum: "",
          minimumVotes: null,
        },
      ],
      ratingsMatch: "ANY",
    },
    { query: "sample", libraryIds: ["lib-1", "lib-2"] },
  );
  // query, libraries, genres, and the two complete rating rows
  assert.equal(catalogFilterConditionCount(state), 5);
});
