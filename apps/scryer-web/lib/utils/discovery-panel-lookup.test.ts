import assert from "node:assert/strict";
import test from "node:test";

import {
  discoveryMetadataInputFromKey,
  pickDiscoveryTrailer,
  type TitleTrailer,
} from "./discovery-panel-lookup.ts";

function video(patch: Partial<TitleTrailer>): TitleTrailer {
  return {
    site: "YOUTUBE",
    key: "k",
    url: "https://videos.example/k",
    language: null,
    name: null,
    kind: null,
    official: null,
    ...patch,
  };
}

test("a video of unstated kind is offered when nothing is labelled", () => {
  const only = video({ key: "plain" });
  assert.equal(pickDiscoveryTrailer([only]), only);
});

test("a labelled trailer is preferred to a video of unstated kind", () => {
  const plain = video({ key: "plain" });
  const trailer = video({ key: "full", kind: "TRAILER" });
  const official = video({ key: "official", kind: "TRAILER", official: true });
  assert.equal(pickDiscoveryTrailer([plain, trailer, official]), official);
  assert.equal(pickDiscoveryTrailer([plain, trailer]), trailer);
});

test("an unofficial teaser and a video with no link are left out", () => {
  const picked = pickDiscoveryTrailer([
    video({ kind: "TEASER" }),
    video({ url: " " }),
  ]);
  assert.equal(picked, null);
});

test("a key of the title's own kind names its identity", () => {
  assert.deepEqual(discoveryMetadataInputFromKey("tmdb:movie:42", true), {
    tmdbId: 42,
  });
  assert.deepEqual(discoveryMetadataInputFromKey("tvdb:series:219", false), {
    tvdbId: "219",
  });
  assert.deepEqual(
    discoveryMetadataInputFromKey("imdb:title:tt0000001", true),
    { imdbId: "tt0000001" },
  );
});

test("the other kind, another source or a bad id names nothing", () => {
  for (const [key, movie] of [
    ["tmdb:series:42", true],
    ["mal:anime:7", false],
    ["tmdb:movie:0", true],
    ["tmdb:movie:4x", true],
    ["tmdb:movie:1:2", true],
    ["imdb:title:42", true],
  ] as const) {
    assert.equal(discoveryMetadataInputFromKey(key, movie), null, key);
  }
});
