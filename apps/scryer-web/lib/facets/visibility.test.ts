import assert from "node:assert/strict";
import test from "node:test";

import { discoveryItemFacet } from "../utils/discovery-actions.ts";
import { FACET_REGISTRY } from "./registry.ts";
import {
  catalogRedirectView,
  combineHiddenFacets,
  filterVisibleFacets,
  hiddenFacetsFromUiSettings,
  hiddenFacetsToUiSettings,
  hideUnusableCatalogFacets,
  isFacetVisible,
  NO_HIDDEN_FACETS,
  resolveFacetId,
  visibleFacetOr,
  visibleFacets,
  visibleFacetValues,
} from "./visibility.ts";

const ANIME_HIDDEN = hiddenFacetsFromUiSettings(["ANIME"]);

test("saved hidden facets drop unknown values and never hide every facet", () => {
  assert.deepEqual(
    [...hiddenFacetsFromUiSettings(["ANIME", "CARTOONS", "ANIME"])],
    ["ANIME"],
  );
  assert.equal(
    hiddenFacetsFromUiSettings(["MOVIES", "SERIES", "ANIME"]).size,
    0,
  );
  assert.deepEqual(
    hiddenFacetsToUiSettings(hiddenFacetsFromUiSettings(["ANIME", "MOVIES"])),
    ["MOVIES", "ANIME"],
  );
});

test("visible facets keep registry order and accept every facet spelling", () => {
  assert.deepEqual(
    visibleFacets(ANIME_HIDDEN).map((facet) => facet.id),
    ["MOVIE", "SERIES"],
  );
  for (const spelling of ["ANIME", "anime", " Anime "]) {
    assert.equal(isFacetVisible(spelling, ANIME_HIDDEN), false, spelling);
  }
  for (const spelling of ["MOVIE", "MOVIES", "movies", "movie", "series"]) {
    assert.equal(isFacetVisible(spelling, ANIME_HIDDEN), true, spelling);
  }
  assert.equal(isFacetVisible(null, ANIME_HIDDEN), true);
  assert.equal(isFacetVisible("music", ANIME_HIDDEN), true);
});

test("filters keep facet-less items and values a caller must still show", () => {
  const rows = [
    { id: 1, facet: "ANIME" },
    { id: 2, facet: "MOVIE" },
    { id: 3, facet: null },
  ];
  assert.deepEqual(
    filterVisibleFacets(rows, (row) => row.facet, ANIME_HIDDEN).map(
      (row) => row.id,
    ),
    [2, 3],
  );
  assert.deepEqual(
    visibleFacetValues(["movie", "series", "anime"], ANIME_HIDDEN),
    ["movie", "series"],
  );
  assert.deepEqual(
    visibleFacetValues(["movie", "series", "anime"], ANIME_HIDDEN, ["ANIME"]),
    ["movie", "series", "anime"],
  );
});

test("a hidden facet falls back to the first visible facet", () => {
  assert.equal(visibleFacetOr("ANIME", ANIME_HIDDEN), "MOVIE");
  assert.equal(visibleFacetOr("SERIES", ANIME_HIDDEN), "SERIES");
  assert.equal(
    visibleFacetOr("MOVIE", hiddenFacetsFromUiSettings(["MOVIES"])),
    "SERIES",
  );
});

test("an anime film is a Movie while Anime is hidden and Anime otherwise", () => {
  const spiritedAwayShaped = { contentType: "anime", targetKind: "movie" };
  assert.equal(discoveryItemFacet(spiritedAwayShaped), "ANIME");
  assert.equal(
    discoveryItemFacet(spiritedAwayShaped, NO_HIDDEN_FACETS),
    "ANIME",
  );
  assert.equal(discoveryItemFacet(spiritedAwayShaped, ANIME_HIDDEN), "MOVIE");
});

test("an anime series stays Anime, and is filtered out, while Anime is hidden", () => {
  const animeSeries = { contentType: "anime", targetKind: "series" };
  const facet = discoveryItemFacet(animeSeries, ANIME_HIDDEN);
  assert.equal(facet, "ANIME");
  assert.equal(isFacetVisible(facet, ANIME_HIDDEN), false);
  assert.equal(
    discoveryItemFacet(
      { contentType: "movie", targetKind: "movie" },
      ANIME_HIDDEN,
    ),
    "MOVIE",
  );
});

test("instance-disabled facets add to the user's hidden ones without hiding all", () => {
  assert.equal(combineHiddenFacets(ANIME_HIDDEN, []), ANIME_HIDDEN);
  assert.deepEqual(
    [...combineHiddenFacets(NO_HIDDEN_FACETS, ["ANIME", "bogus"])],
    ["ANIME"],
  );
  assert.deepEqual(
    [
      ...combineHiddenFacets(hiddenFacetsFromUiSettings(["MOVIES"]), ["ANIME"]),
    ].sort(),
    ["ANIME", "MOVIE"],
  );
  // The user hid the two facets the instance left on: only the instance's stand.
  assert.deepEqual(
    [
      ...combineHiddenFacets(hiddenFacetsFromUiSettings(["MOVIES", "SERIES"]), [
        "ANIME",
      ]),
    ],
    ["ANIME"],
  );
  // A stored list that turns every facet off turns none off.
  assert.equal(
    combineHiddenFacets(ANIME_HIDDEN, ["MOVIE", "SERIES", "ANIME"]),
    ANIME_HIDDEN,
  );
});

test("catalog entries leave the facets the user has no use for", () => {
  // Not read yet: every entry stays, so nothing flashes away.
  assert.equal(hideUnusableCatalogFacets(ANIME_HIDDEN, null), ANIME_HIDDEN);
  assert.deepEqual(
    [...hideUnusableCatalogFacets(NO_HIDDEN_FACETS, ["MOVIE"])].sort(),
    ["ANIME", "SERIES"],
  );
  // The user's own choice still applies on top.
  assert.deepEqual(
    [
      ...hideUnusableCatalogFacets(hiddenFacetsFromUiSettings(["MOVIES"]), [
        "MOVIE",
        "SERIES",
      ]),
    ].sort(),
    ["ANIME", "MOVIE"],
  );
  assert.equal(
    hideUnusableCatalogFacets(ANIME_HIDDEN, ["MOVIE", "SERIES", "ANIME"]),
    ANIME_HIDDEN,
  );
  // Nothing usable leaves the entries to the other permission checks.
  assert.equal(hideUnusableCatalogFacets(ANIME_HIDDEN, []), ANIME_HIDDEN);
  assert.equal(
    hideUnusableCatalogFacets(hiddenFacetsFromUiSettings(["SERIES"]), [
      "SERIES",
    ]).size,
    1,
  );
});

test("a value that names no known facet resolves to no facet", () => {
  for (const [value, facet] of [
    ["MOVIE", "MOVIE"],
    ["movies", "MOVIE"],
    ["series", "SERIES"],
    [" Anime ", "ANIME"],
  ] as const) {
    assert.equal(resolveFacetId(value), facet);
  }
  for (const value of ["MUSIC", "constructor", "", " ", null, undefined]) {
    assert.equal(resolveFacetId(value), null);
  }
});

test("an unknown or hidden catalog opens the first visible one instead", () => {
  const moviesHidden = hiddenFacetsFromUiSettings(["MOVIES"]);
  for (const view of ["movies", "series", "anime"]) {
    assert.equal(catalogRedirectView(view, NO_HIDDEN_FACETS), null);
  }
  assert.equal(catalogRedirectView("anime", ANIME_HIDDEN), "movies");
  assert.equal(catalogRedirectView("music", NO_HIDDEN_FACETS), "movies");
  assert.equal(catalogRedirectView("music", moviesHidden), "series");
  // Nothing visible to open: the shell shows its empty state.
  const allHidden = new Set(FACET_REGISTRY.map((facet) => facet.id));
  assert.equal(catalogRedirectView("music", allHidden), null);
});
