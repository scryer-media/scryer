import assert from "node:assert/strict";
import test from "node:test";

import {
  parseNotificationFacetScope,
  serializeNotificationFacetScope,
} from "./notification-facet-scope.ts";

test("picked facets are stored as lowercase ids in registry order", () => {
  assert.equal(
    serializeNotificationFacetScope(["ANIME", "MOVIE"]),
    "movie,anime",
  );
  assert.equal(serializeNotificationFacetScope(["SERIES"]), "series");
});

test("no picked facet stores an empty scope", () => {
  assert.equal(serializeNotificationFacetScope([]), "");
});

test("a stored scope reads back as the facets the picker ticks", () => {
  assert.deepEqual(parseNotificationFacetScope("movie,series"), [
    "MOVIE",
    "SERIES",
  ]);
  assert.deepEqual(parseNotificationFacetScope(" Anime , MOVIE "), [
    "MOVIE",
    "ANIME",
  ]);
});

test("unknown ids and an empty scope name no facet", () => {
  assert.deepEqual(parseNotificationFacetScope("music,,movie"), ["MOVIE"]);
  assert.deepEqual(parseNotificationFacetScope(""), []);
  assert.deepEqual(parseNotificationFacetScope(null), []);
});

test("what the picker stores is what it reads back", () => {
  const picked = ["MOVIE", "SERIES", "ANIME"] as const;
  assert.deepEqual(
    parseNotificationFacetScope(serializeNotificationFacetScope(picked)),
    [...picked],
  );
});
