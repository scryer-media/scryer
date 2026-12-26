import assert from "node:assert/strict";
import test from "node:test";

import { requestPreviewSearchFacet } from "./request-rule-preview.ts";

test("the request rule preview searches movies until a library is chosen", () => {
  assert.equal(requestPreviewSearchFacet(null), "MOVIE");
});

test("the request rule preview searches the chosen library's facet", () => {
  assert.equal(requestPreviewSearchFacet({ facet: "MOVIE" }), "MOVIE");
  assert.equal(requestPreviewSearchFacet({ facet: "SERIES" }), "SERIES");
  assert.equal(requestPreviewSearchFacet({ facet: "ANIME" }), "ANIME");
});

test("the request rule preview searches nothing for a library of an unknown facet", () => {
  assert.equal(requestPreviewSearchFacet({ facet: "MUSIC" }), null);
});
