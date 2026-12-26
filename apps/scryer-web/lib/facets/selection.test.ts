import assert from "node:assert/strict";
import test from "node:test";

import { FACET_IDS } from "./registry.ts";
import {
  facetSelectOptions,
  hasUnknownFacet,
  isFacetSelected,
  LOWERCASE_FACET_IDS,
  toggleFacetValue,
} from "./selection.ts";

test("options resolve in either stored spelling", () => {
  assert.deepEqual(
    facetSelectOptions(LOWERCASE_FACET_IDS).map((option) => [
      option.value,
      option.facet.id,
    ]),
    [
      ["movie", "MOVIE"],
      ["series", "SERIES"],
      ["anime", "ANIME"],
    ],
  );
  assert.deepEqual(
    facetSelectOptions(FACET_IDS).map((option) => option.facet.id),
    ["MOVIE", "SERIES", "ANIME"],
  );
});

test("options follow the registry order, not the stored order", () => {
  assert.deepEqual(
    facetSelectOptions(["ANIME", "MOVIE", "SERIES"]).map(
      (option) => option.value,
    ),
    ["MOVIE", "SERIES", "ANIME"],
  );
});

test("unknown values are dropped rather than rendered", () => {
  assert.deepEqual(
    facetSelectOptions(["movie", "book"]).map((option) => option.value),
    ["movie"],
  );
});

test("a stored facet this build does not know is noticed", () => {
  for (const known of [[], [""], ["movie", "series", "anime"], FACET_IDS]) {
    assert.equal(hasUnknownFacet(known), false);
  }
  assert.equal(hasUnknownFacet(["movie", "book"]), true);
});

test("selection matching ignores the stored spelling", () => {
  assert.equal(isFacetSelected(["MOVIE"], "movie"), true);
  assert.equal(isFacetSelected(["movie"], "MOVIE"), true);
  assert.equal(isFacetSelected(["series"], "movie"), false);
  assert.equal(isFacetSelected([], "movie"), false);
});

test("toggling keeps the caller's spelling and never duplicates", () => {
  assert.deepEqual(toggleFacetValue([], "movie", true), ["movie"]);
  assert.deepEqual(toggleFacetValue(["movie"], "series", true), [
    "movie",
    "series",
  ]);
  assert.deepEqual(toggleFacetValue(["movie", "series"], "movie", false), [
    "series",
  ]);
  // A value stored in the other spelling is replaced, not duplicated.
  assert.deepEqual(toggleFacetValue(["MOVIE"], "movie", true), ["movie"]);
  assert.deepEqual(toggleFacetValue(["MOVIE"], "movie", false), []);
});
