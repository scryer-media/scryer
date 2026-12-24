import assert from "node:assert/strict";
import test from "node:test";

import {
  discoveryLookUpFacet,
  discoveryTargetKeys,
  discoveryTitlePath,
} from "./discovery-target-keys.ts";

test("a movie's ids name movie keys, TVDB first", () => {
  assert.deepEqual(
    discoveryTargetKeys("MOVIE", [
      { source: "smg", kind: "title", value: "9" },
      { source: "imdb", value: "TT0000219" },
      { source: "tmdb", kind: "movie", value: "42" },
      { source: "TVDB", value: "219" },
    ]),
    ["tvdb:movie:219", "tmdb:movie:42", "imdb:title:tt0000219"],
  );
});

test("series and anime use series keys, and anime sources name anime", () => {
  assert.deepEqual(
    discoveryTargetKeys("SERIES", [{ source: "tvdb", value: "219" }]),
    ["tvdb:series:219"],
  );
  assert.deepEqual(
    discoveryTargetKeys("ANIME", [
      { source: "anilist", value: "3" },
      { source: "anidb", value: "2" },
      { source: "mal", kind: "anime", value: "1" },
      { source: "tvdb", kind: "series", value: "219" },
    ]),
    ["tvdb:series:219", "mal:anime:1", "anidb:anime:2", "anilist:anime:3"],
  );
});

test("an id of the other kind never names the title", () => {
  assert.deepEqual(
    discoveryTargetKeys("ANIME", [
      { source: "tmdb", kind: "movie", value: "7070" },
      { source: "tmdb", kind: "series", value: "42" },
      { source: "tvdb", kind: "movie", value: "219" },
    ]),
    ["tmdb:series:42"],
  );
});

test("a source naming two ids gives no key, a repeated id gives one", () => {
  assert.deepEqual(
    discoveryTargetKeys("ANIME", [
      { source: "mal", value: "1" },
      { source: "mal", value: "2" },
      { source: "tvdb", value: "219" },
      { source: "tvdb", kind: "series", value: "219" },
    ]),
    ["tvdb:series:219"],
  );
});

test("ids that name nothing give no key", () => {
  assert.deepEqual(
    discoveryTargetKeys("MOVIE", [
      { source: "smg", value: "9" },
      { source: "tvdb", value: "0" },
      { source: "tmdb", value: "4294967296" },
      { source: "mal", value: "" },
      { source: "imdb", value: "nm0000001" },
    ]),
    [],
  );
});

test("a key that names its kind is looked up as that, another as asked", () => {
  assert.equal(discoveryLookUpFacet("tmdb:movie:42", "ANIME"), "MOVIE");
  assert.equal(discoveryLookUpFacet("tvdb:series:219"), "SERIES");
  assert.equal(discoveryLookUpFacet("mal:anime:7"), "ANIME");
  assert.equal(discoveryLookUpFacet("imdb:title:tt0000219", "MOVIE"), "MOVIE");
  assert.equal(discoveryLookUpFacet("imdb:title:tt0000219"), undefined);
});

test("the path opens the discovery panel on the key", () => {
  const url = new URL(discoveryTitlePath("tvdb:movie:219"), "http://localhost");
  assert.equal(url.pathname, "/discovery");
  assert.equal(url.searchParams.get("title"), "tvdb:movie:219");
});
