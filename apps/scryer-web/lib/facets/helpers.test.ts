import assert from "node:assert/strict";
import test from "node:test";

import { viewFromFacet } from "./helpers.ts";

test("a facet links to its own catalog, and an unknown one to none", () => {
  assert.equal(viewFromFacet("MOVIE"), "movies");
  assert.equal(viewFromFacet("SERIES"), "series");
  assert.equal(viewFromFacet("ANIME"), "anime");
  for (const facet of ["MUSIC", "", null, undefined]) {
    assert.equal(viewFromFacet(facet), null);
  }
});
