import assert from "node:assert/strict";
import test from "node:test";

import type { Facet } from "../types/titles.ts";
import {
  copiedFacets,
  effectiveFacets,
  facetToggle,
  lockedFacets,
  lockedPackFacets,
  packWideFacets,
  packWideSelection,
  toggledFacetScope,
  toggledPackFacetScopes,
} from "./rule-pack-facet-scope.ts";

const rule = (
  appliedFacets: string[],
  facetScope: Facet[] = [],
  templateId = "rule",
) => ({ templateId, appliedFacets, facetScope });

test("a rule is narrowed only within the facets its pack declares", () => {
  assert.deepEqual(effectiveFacets(rule([])), ["MOVIE", "SERIES", "ANIME"]);
  assert.deepEqual(effectiveFacets(rule(["anime"])), ["ANIME"]);
  assert.deepEqual(effectiveFacets(rule([], ["SERIES"])), ["SERIES"]);
  assert.deepEqual(effectiveFacets(rule(["series", "anime"], ["ANIME"])), [
    "ANIME",
  ]);
  assert.deepEqual(effectiveFacets(rule(["anime"], ["MOVIE"])), []);
});

test("switching a facet saves the narrowest description of the choice", () => {
  assert.deepEqual(toggledFacetScope(rule([]), "ANIME", false), [
    "MOVIE",
    "SERIES",
  ]);
  assert.deepEqual(
    toggledFacetScope(rule([], ["MOVIE", "SERIES"]), "ANIME", true),
    [],
  );
  assert.equal(toggledFacetScope(rule([], ["MOVIE"]), "MOVIE", false), null);
  assert.equal(toggledFacetScope(rule(["anime"]), "ANIME", false), null);
});

test("a scope a pack update stranded can be repaired and cleared", () => {
  const stranded = rule(["series", "anime"], ["MOVIE"]);
  assert.deepEqual(toggledFacetScope(stranded, "ANIME", true), [
    "MOVIE",
    "ANIME",
  ]);
  const repaired = rule(["series", "anime"], ["MOVIE", "ANIME"]);
  assert.deepEqual(toggledFacetScope(repaired, "MOVIE", false), ["ANIME"]);
});

test("a pack is narrowed as a whole when its rules declare the same facets", () => {
  const rules = [rule([], [], "a"), rule([], ["MOVIE", "ANIME"], "b")];
  assert.deepEqual(packWideFacets(rules), ["MOVIE", "SERIES", "ANIME"]);
  assert.deepEqual(packWideSelection(rules), ["MOVIE", "ANIME"]);
  assert.deepEqual(toggledPackFacetScopes(rules, "ANIME", false), [
    { templateId: "a", facets: ["MOVIE", "SERIES"] },
    { templateId: "b", facets: ["MOVIE"] },
  ]);
  assert.equal(
    toggledPackFacetScopes(
      [rule([], [], "a"), rule([], ["ANIME"], "b")],
      "ANIME",
      false,
    ),
    null,
  );
  assert.deepEqual(packWideFacets([rule([]), rule(["movie"])]), []);
  assert.deepEqual(packWideFacets([rule(["anime"]), rule(["anime"])]), []);
});

test("the last facet of a rule or a pack is locked", () => {
  assert.deepEqual(lockedFacets(rule([])), []);
  assert.deepEqual(lockedFacets(rule([], ["MOVIE"])), ["MOVIE"]);
  assert.deepEqual(lockedFacets(rule(["movie", "anime"])), []);
  assert.deepEqual(
    lockedPackFacets([rule([], ["MOVIE"], "a"), rule([], ["MOVIE"], "b")]),
    ["MOVIE"],
  );
  // One rule down to its last facet locks it for the pack.
  assert.deepEqual(
    lockedPackFacets([rule([], [], "a"), rule([], ["ANIME"], "b")]),
    ["ANIME"],
  );
  assert.deepEqual(lockedPackFacets([rule([], [], "a"), rule([])]), []);
});

test("the switched facet is read from the two selections", () => {
  assert.deepEqual(facetToggle(["MOVIE"], ["MOVIE", "ANIME"]), {
    facet: "ANIME",
    selected: true,
  });
  assert.deepEqual(facetToggle(["MOVIE", "ANIME"], ["MOVIE"]), {
    facet: "ANIME",
    selected: false,
  });
  assert.equal(facetToggle(["MOVIE"], ["MOVIE"]), null);
});

test("a copy starts with the facets the rule was narrowed to, never more", () => {
  assert.deepEqual(copiedFacets(rule([])), []);
  assert.deepEqual(copiedFacets(rule([], ["MOVIE"])), ["movie"]);
  assert.deepEqual(copiedFacets(rule(["anime"], ["MOVIE"])), ["movie"]);
});
