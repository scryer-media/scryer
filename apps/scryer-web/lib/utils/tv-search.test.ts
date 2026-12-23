import assert from "node:assert/strict";
import { test } from "node:test";

import { parseTvRoute } from "./tv-app.ts";
import {
  parseTvRecentSearches,
  TV_RECENT_SEARCHES,
  TV_SEARCH_PATH,
  tvOwnedKeys,
  tvOwnershipQuestion,
  tvSearchSections,
  tvSearchText,
  withTvRecentSearch,
} from "./tv-search.ts";

const ALL = [
  { id: "MOVIE", metadataKey: "movie" },
  { id: "SERIES", metadataKey: "series" },
  { id: "ANIME", metadataKey: "anime" },
] as const;

test("a search needs two letters and ignores stray spaces", () => {
  assert.equal(tvSearchText(" a "), null);
  assert.equal(tvSearchText("  the   long  road "), "the long road");
});

test("owned keys come from SMG and TVDB ids only", () => {
  const keys = tvOwnedKeys([
    {
      id: "t1",
      externalIds: [
        { source: "SMG", value: " 7 " },
        { source: "tvdb", value: "70" },
        { source: "imdb", value: "tt1" },
        { source: "tvdb", value: " " },
      ],
    },
    { id: "t2", externalIds: null },
  ]);
  assert.deepEqual([...keys].sort(), ["smg:7", "tvdb:70"]);
});

test("owned titles are left out and empty kinds have no row", () => {
  const sections = tvSearchSections<{ tvdbId: string; smgId?: number | null }>(
    {
      movie: [
        { tvdbId: "1", smgId: 11 },
        { tvdbId: "2", smgId: null },
      ],
      series: [{ tvdbId: "3" }],
    },
    ALL,
    new Set(["smg:11", "tvdb:3"]),
  );
  assert.deepEqual(sections, [
    { facet: "MOVIE", items: [{ tvdbId: "2", smgId: null }] },
  ]);
});

test("a show also listed as anime appears once, under Anime", () => {
  const found = {
    series: [{ tvdbId: "5", smgId: 50 }, { tvdbId: "6" }],
    anime: [{ tvdbId: "5", smgId: 50 }],
  };
  assert.deepEqual(tvSearchSections(found, ALL, new Set()), [
    { facet: "SERIES", items: [{ tvdbId: "6" }] },
    { facet: "ANIME", items: [{ tvdbId: "5", smgId: 50 }] },
  ]);
  // With Anime not shown, the show stays under Series and Anime has no row.
  assert.deepEqual(tvSearchSections(found, ALL.slice(0, 2), new Set()), [
    { facet: "SERIES", items: found.series },
  ]);
});

test("the search address is its own screen", () => {
  assert.deepEqual(
    parseTvRoute(TV_SEARCH_PATH, [], () => false),
    { kind: "search" },
  );
});

test("the ownership question names each id once", () => {
  assert.deepEqual(
    tvOwnershipQuestion({
      movie: [{ tvdbId: "1", smgId: 11 }],
      series: [{ tvdbId: "1" }, { tvdbId: " ", smgId: 12 }],
    }),
    { smg: ["11", "12"], tvdb: ["1"] },
  );
});

test("recent searches are bounded, newest first and not repeated", () => {
  assert.deepEqual(withTvRecentSearch(["Low Orbit", "salt"], "low orbit"), [
    "low orbit",
    "salt",
  ]);
  let recent: string[] = [];
  for (let at = 0; at < TV_RECENT_SEARCHES + 3; at += 1) {
    recent = withTvRecentSearch(recent, `search ${at}`);
  }
  assert.equal(recent.length, TV_RECENT_SEARCHES);
  assert.equal(recent[0], `search ${TV_RECENT_SEARCHES + 2}`);
  assert.deepEqual(withTvRecentSearch(["salt"], "x".repeat(500)), ["salt"]);
});

test("stored searches that make no sense are dropped", () => {
  assert.deepEqual(parseTvRecentSearches(null), []);
  assert.deepEqual(parseTvRecentSearches("{"), []);
  assert.deepEqual(parseTvRecentSearches('{"a":1}'), []);
  assert.deepEqual(
    parseTvRecentSearches(JSON.stringify(["salt", 4, "", "a", " pad "])),
    ["salt"],
  );
});
