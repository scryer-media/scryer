// The unfiltered discovery home, kept in the browser cache so the page draws
// at once on a return visit while the server is asked again.

import type {
  DiscoveryHomeFilters,
  DiscoveryHomePayload,
} from "../types/discovery.ts";
import {
  discoveryTitleIsHidden,
  sectionsWithoutHiddenTitles,
} from "./discovery-dismissals.ts";
import {
  browserCacheKey,
  readBrowserCache,
  writeBrowserCache,
  type BrowserCacheCodec,
  type BrowserCacheStore,
} from "./browser-cache.ts";

function unfiltered(filters: DiscoveryHomeFilters) {
  return Object.values(filters).every(
    (value) =>
      value === null ||
      value === undefined ||
      (Array.isArray(value) && value.length === 0),
  );
}

/**
 * The key the viewer's home is kept under, or null when it is not kept: with
 * no viewer, or while filters narrow it. The language, the viewer's
 * permissions and their saved choices (the facets they show, whether watched
 * titles are left out) pick the variant, so a change to any of them never
 * shows the old one.
 */
export function discoveryHomeCacheKey(
  viewer: string | null | undefined,
  uiLanguage: string,
  authorizationSignature: string,
  viewerChoices: string,
  filters: DiscoveryHomeFilters,
): string | null {
  if (!viewer || !unfiltered(filters)) return null;
  return browserCacheKey(
    viewer,
    "DISCOVERY",
    "home",
    JSON.stringify([uiLanguage, authorizationSignature, viewerChoices]),
  );
}

export function readCachedDiscoveryHome(
  store: BrowserCacheStore,
  key: string,
  codec: () => Promise<BrowserCacheCodec>,
): Promise<DiscoveryHomePayload | null> {
  return readBrowserCache(store, key, codec, (value) => {
    if (!value || typeof value !== "object" || !("publicSections" in value))
      throw new Error("not a discovery home");
    const home = value as DiscoveryHomePayload;
    // An older version kept sections without their kind, and the page cannot
    // place those.
    const sections = [
      ...home.publicSections,
      ...home.personalizedSections,
      ...(home.completeCollection ? [home.completeCollection] : []),
    ];
    if (!sections.every((section) => "kind" in section))
      throw new Error("a discovery home without section kinds");
    return home;
  });
}

/**
 * The home without its adult titles. A kept home is drawn before the server
 * says what the viewer may still be shown, so it never holds one: the user or
 * an administrator can have turned them off since.
 */
function discoveryHomeWithoutAdultTitles(
  home: DiscoveryHomePayload,
): DiscoveryHomePayload {
  const shown = (sections: DiscoveryHomePayload["publicSections"]) =>
    sections
      // A section of nothing but adult titles goes with them.
      .filter(
        (section) =>
          section.items.length === 0 ||
          section.items.some((item) => !item.isAdult),
      )
      .map((section) => ({
        ...section,
        items: section.items.filter((item) => !item.isAdult),
      }));
  return {
    ...home,
    heroItem: home.heroItem?.isAdult ? null : home.heroItem,
    publicSections: shown(home.publicSections),
    personalizedSections: shown(home.personalizedSections),
    completeCollection: home.completeCollection
      ? (shown([home.completeCollection])[0] ?? null)
      : null,
  };
}

/** Stores the home without its adult titles; a null home clears the entry. */
export function writeCachedDiscoveryHome(
  store: BrowserCacheStore,
  key: string,
  home: DiscoveryHomePayload | null,
  codec: () => Promise<BrowserCacheCodec>,
): Promise<void> {
  return writeBrowserCache(
    store,
    key,
    home && discoveryHomeWithoutAdultTitles(home),
    codec,
  );
}

/** The home without the titles its viewer hid, for keeping. */
export function discoveryHomeWithoutHiddenTitles(
  home: DiscoveryHomePayload,
  hidden: ReadonlySet<string>,
): DiscoveryHomePayload {
  if (hidden.size === 0) return home;
  const shown = (sections: DiscoveryHomePayload["publicSections"]) =>
    sectionsWithoutHiddenTitles(sections, hidden);
  return {
    ...home,
    heroItem:
      home.heroItem && discoveryTitleIsHidden(hidden, home.heroItem.targetKey)
        ? null
        : home.heroItem,
    publicSections: shown(home.publicSections),
    personalizedSections: shown(home.personalizedSections),
    completeCollection: home.completeCollection
      ? (shown([home.completeCollection])[0] ?? null)
      : null,
  };
}

/**
 * Takes hidden titles out of the kept home, so the next visit does not draw
 * them before the server answers.
 */
export async function dropHiddenTitlesFromCachedHome(
  store: BrowserCacheStore,
  key: string,
  hidden: ReadonlySet<string>,
  codec: () => Promise<BrowserCacheCodec>,
): Promise<void> {
  if (hidden.size === 0) return;
  const cached = await readCachedDiscoveryHome(store, key, codec);
  if (!cached) return;
  await writeCachedDiscoveryHome(
    store,
    key,
    discoveryHomeWithoutHiddenTitles(cached, hidden),
    codec,
  );
}
