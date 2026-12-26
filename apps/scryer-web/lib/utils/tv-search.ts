/**
 * The TV's search: what counts as a search, which found titles are already
 * in the library, and how the rest are grouped. Nothing here reads settings
 * or the network.
 */
import type { Facet } from "@/lib/types";
import {
  metadataResultCatalogLookupKeys,
  metadataResultIdentityKey,
  type MetadataResultIds,
} from "./metadata-result-identity.ts";
import { TV_APP_ROOT, TV_SEARCH_SEGMENT } from "./tv-app.ts";

/** Where the TV searches. */
export const TV_SEARCH_PATH = `${TV_APP_ROOT}/${TV_SEARCH_SEGMENT}`;

/** Fewer letters than this is not searched. */
export const TV_SEARCH_MIN_LETTERS = 2;
/** Titles read for each row of results. */
export const TV_SEARCH_LIMIT = 14;
/** How long typing rests before a search goes out. */
export const TV_SEARCH_REST_MS = 450;

/** The text to search for, or null when there is too little of it. */
export function tvSearchText(typed: string): string | null {
  const text = typed.trim().replace(/\s+/g, " ");
  return text.length >= TV_SEARCH_MIN_LETTERS ? text : null;
}

/** A library title as the ownership check reads it. */
export type TvOwnedTitle = {
  id: string;
  externalIds?: ReadonlyArray<{ source: string; value: string }> | null;
};

/** The metadata ids the library already holds, as `source:value` keys. */
export function tvOwnedKeys(titles: readonly TvOwnedTitle[]): Set<string> {
  const keys = new Set<string>();
  for (const title of titles) {
    for (const externalId of title.externalIds ?? []) {
      const source = externalId.source.trim().toLowerCase();
      const value = externalId.value.trim();
      if (value && (source === "smg" || source === "tvdb")) {
        keys.add(`${source}:${value}`);
      }
    }
  }
  return keys;
}

export type TvSearchSection<T> = { facet: Facet; items: T[] };

/**
 * The found titles that can be added, one row per library kind in `facets`
 * (the kinds this viewer is shown, in their order). A title the library holds
 * is left out, a show that is also listed as anime appears once, under
 * Anime, and a kind with nothing left has no row.
 */
export function tvSearchSections<T extends MetadataResultIds>(
  found: Readonly<Record<string, readonly T[] | undefined>>,
  facets: ReadonlyArray<{ id: Facet; metadataKey: string }>,
  owned: ReadonlySet<string>,
): TvSearchSection<T>[] {
  const fresh = (items: readonly T[] | undefined) =>
    (items ?? []).filter(
      (item) =>
        !metadataResultCatalogLookupKeys(item).some((key) => owned.has(key)),
    );
  const anime = facets.find((facet) => facet.id === "ANIME");
  const animeKeys = new Set(
    (anime ? fresh(found[anime.metadataKey]) : [])
      .map(metadataResultIdentityKey)
      .filter(Boolean),
  );
  const sections: TvSearchSection<T>[] = [];
  for (const facet of facets) {
    let items = fresh(found[facet.metadataKey]);
    if (facet.id === "SERIES") {
      items = items.filter((item) => {
        const key = metadataResultIdentityKey(item);
        return !key || !animeKeys.has(key);
      });
    }
    if (items.length > 0) sections.push({ facet: facet.id, items });
  }
  return sections;
}

/** Every id the ownership check asks the library about, by source. */
export function tvOwnershipQuestion(
  found: Readonly<Record<string, readonly MetadataResultIds[] | undefined>>,
): { smg: string[]; tvdb: string[] } {
  const smg = new Set<string>();
  const tvdb = new Set<string>();
  for (const items of Object.values(found)) {
    for (const item of items ?? []) {
      for (const key of metadataResultCatalogLookupKeys(item)) {
        const at = key.indexOf(":");
        (key.startsWith("smg:") ? smg : tvdb).add(key.slice(at + 1));
      }
    }
  }
  return { smg: [...smg], tvdb: [...tvdb] };
}

/** Searches kept on the device, newest first. */
export const TV_RECENT_SEARCHES = 8;
/** Longer than any title anyone types; a stored line past it is dropped. */
const RECENT_LETTERS = 120;

/** Each viewer of a shared TV has searches of their own. */
export function tvRecentSearchesKey(userId: string): string {
  return `scryer:tv-recent-searches:${userId}`;
}

/** The stored searches; anything that is not a short list of text is dropped. */
export function parseTvRecentSearches(stored: string | null): string[] {
  if (!stored) return [];
  let value: unknown;
  try {
    value = JSON.parse(stored);
  } catch {
    return [];
  }
  if (!Array.isArray(value)) return [];
  return value
    .filter(
      (text): text is string =>
        typeof text === "string" &&
        text.length <= RECENT_LETTERS &&
        tvSearchText(text) === text,
    )
    .slice(0, TV_RECENT_SEARCHES);
}

/** The searches with `text` newest; the same words in other letters move up. */
export function withTvRecentSearch(
  recent: readonly string[],
  text: string,
): string[] {
  if (text.length > RECENT_LETTERS) return [...recent];
  const same = text.toLocaleLowerCase();
  return [
    text,
    ...recent.filter((held) => held.toLocaleLowerCase() !== same),
  ].slice(0, TV_RECENT_SEARCHES);
}
