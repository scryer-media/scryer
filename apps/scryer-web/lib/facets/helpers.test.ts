import assert from "node:assert/strict";
import test from "node:test";

import type { Facet } from "../types/titles.ts";
import { facetBadgeLabelKey, viewFromFacet } from "./helpers.ts";

test("a facet has its own label, and an unknown one a generic label", () => {
  assert.equal(facetBadgeLabelKey("MOVIE"), "search.facetMovie");
  assert.equal(facetBadgeLabelKey("SERIES"), "search.facetSeries");
  assert.equal(facetBadgeLabelKey("ANIME"), "search.facetAnime");
  assert.equal(facetBadgeLabelKey("BOOK" as Facet), "label.unknown");
});

test("a facet links to its own catalog, and an unknown one to none", () => {
  assert.equal(viewFromFacet("MOVIE"), "movies");
  assert.equal(viewFromFacet("SERIES"), "series");
  assert.equal(viewFromFacet("ANIME"), "anime");
  for (const facet of ["MUSIC", "", null, undefined]) {
    assert.equal(viewFromFacet(facet), null);
  }
});
