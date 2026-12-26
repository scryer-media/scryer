import assert from "node:assert/strict";
import test from "node:test";

import type {
  DiscoveryHomePayload,
  DiscoverySectionKind,
} from "../types/discovery.ts";
import {
  browserCacheZstdCodec,
  type BrowserCacheStore,
} from "./browser-cache.ts";
import {
  discoveryHomeCacheKey,
  dropHiddenTitlesFromCachedHome,
  readCachedDiscoveryHome,
  writeCachedDiscoveryHome,
} from "./discovery-home-cache.ts";

function memoryStore(): BrowserCacheStore & { items: Map<string, Uint8Array> } {
  const items = new Map<string, Uint8Array>();
  return {
    items,
    get: async (key) => items.get(key) ?? null,
    set: async (key, value) => void items.set(key, value),
    delete: async (key) => void items.delete(key),
    keys: async () => [...items.keys()],
  };
}

const home = {
  status: "READY",
  heroItem: null,
  publicSections: [],
  personalizedSections: [],
  completeCollection: null,
  browseLabels: [],
  canViewPersonalized: true,
} as unknown as DiscoveryHomePayload;

test("only an unfiltered home of a known viewer is kept", () => {
  assert.equal(discoveryHomeCacheKey(null, "en", "sig", "MOVIE", {}), null);
  assert.equal(
    discoveryHomeCacheKey("v", "en", "sig", "MOVIE", { minimumYear: 1990 }),
    null,
  );
  assert.notEqual(
    discoveryHomeCacheKey("v", "en", "sig", "MOVIE", {
      genreTagKeys: [],
      minimumRating: null,
    }),
    null,
  );
  assert.notEqual(
    discoveryHomeCacheKey("v", "en", "sig", "MOVIE", {}),
    discoveryHomeCacheKey("v", "de", "sig", "MOVIE", {}),
  );
  assert.notEqual(
    discoveryHomeCacheKey("v", "en", "sig", "MOVIE", {}),
    discoveryHomeCacheKey("v", "en", "sig", "MOVIE,ANIME", {}),
  );
});

test("a stored home reads back, and another language replaces it", async () => {
  const store = memoryStore();
  const english = discoveryHomeCacheKey("v", "en", "sig", "MOVIE", {})!;
  const german = discoveryHomeCacheKey("v", "de", "sig", "MOVIE", {})!;
  await writeCachedDiscoveryHome(store, english, home, browserCacheZstdCodec);
  assert.deepEqual(
    await readCachedDiscoveryHome(store, english, browserCacheZstdCodec),
    home,
  );
  await writeCachedDiscoveryHome(store, german, home, browserCacheZstdCodec);
  assert.deepEqual([...store.items.keys()], [german]);
});

test("a dismissed title leaves the kept home, except the watchlist rail", async () => {
  const store = memoryStore();
  const key = discoveryHomeCacheKey("v", "en", "sig", "MOVIE", {})!;
  const card = (targetKey: string) => ({ targetKey });
  const section = (kind: DiscoverySectionKind, ...keys: string[]) => ({
    kind,
    items: keys.map(card),
  });
  const kept = {
    ...home,
    heroItem: card("tmdb:movie:1"),
    publicSections: [section("TRENDING_NOW", "tmdb:movie:1", "tmdb:movie:2")],
    personalizedSections: [
      section("FROM_YOUR_WATCHLIST", "tmdb:movie:1"),
      section("FOR_YOU", "tmdb:movie:1"),
    ],
    completeCollection: section("COMPLETE_THE_COLLECTION", "tmdb:movie:1"),
  } as unknown as DiscoveryHomePayload;
  await writeCachedDiscoveryHome(store, key, kept, browserCacheZstdCodec);
  await dropHiddenTitlesFromCachedHome(
    store,
    key,
    new Set(["tmdb:movie:1"]),
    browserCacheZstdCodec,
  );
  assert.deepEqual(
    await readCachedDiscoveryHome(store, key, browserCacheZstdCodec),
    {
      ...home,
      publicSections: [section("TRENDING_NOW", "tmdb:movie:2")],
      personalizedSections: [section("FROM_YOUR_WATCHLIST", "tmdb:movie:1")],
    },
  );
});

test("a kept home never holds an adult title", async () => {
  const store = memoryStore();
  const key = discoveryHomeCacheKey("v", "en", "sig", "MOVIE", {})!;
  const adult = { targetKey: "tmdb:movie:1", isAdult: true };
  const other = { targetKey: "tmdb:movie:2", isAdult: false };
  await writeCachedDiscoveryHome(
    store,
    key,
    {
      ...home,
      heroItem: adult,
      publicSections: [
        { kind: "TRENDING_NOW", items: [adult, other] },
        { kind: "POPULAR", items: [adult] },
      ],
      personalizedSections: [{ kind: "FROM_YOUR_WATCHLIST", items: [adult] }],
      completeCollection: { kind: "COMPLETE_COLLECTION", items: [adult] },
    } as unknown as DiscoveryHomePayload,
    browserCacheZstdCodec,
  );
  assert.deepEqual(
    await readCachedDiscoveryHome(store, key, browserCacheZstdCodec),
    {
      ...home,
      publicSections: [{ kind: "TRENDING_NOW", items: [other] }],
    },
  );
});

test("a home kept before its sections carried a kind is dropped", async () => {
  const store = memoryStore();
  const key = discoveryHomeCacheKey("v", "en", "sig", "MOVIE", {})!;
  const kindless = { sectionId: "curated", items: [] };
  for (const [rails, kept] of [
    [{ publicSections: [kindless] }, false],
    [{ personalizedSections: [kindless] }, false],
    [{ completeCollection: kindless }, false],
    // A kind the server does not know is still an answer.
    [{ publicSections: [{ ...kindless, kind: null }] }, true],
  ] as const) {
    const stored = { ...home, ...rails } as unknown as DiscoveryHomePayload;
    await writeCachedDiscoveryHome(store, key, stored, browserCacheZstdCodec);
    assert.deepEqual(
      await readCachedDiscoveryHome(store, key, browserCacheZstdCodec),
      kept ? stored : null,
    );
    assert.equal(store.items.has(key), kept);
  }
});
