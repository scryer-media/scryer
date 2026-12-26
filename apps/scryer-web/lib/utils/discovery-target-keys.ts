import type { ExternalId, Facet } from "@/lib/types/titles";

/** The address parameter that names the title the discovery panel is open on. */
export const DISCOVERY_PANEL_PARAM = "title";

/** The discovery page with its title panel open on `targetKey`. */
export function discoveryTitlePath(targetKey: string): string {
  return `/discovery?${new URLSearchParams({ [DISCOVERY_PANEL_PARAM]: targetKey })}`;
}

/**
 * The facet to look a title discovery does not hold up as, from its key. A key
 * that names a movie, a series or an anime says so itself; one that does not,
 * such as an IMDb key, takes `facet`, the one the caller knows the title by.
 */
export function discoveryLookUpFacet(
  targetKey: string,
  facet?: Facet,
): Facet | undefined {
  switch (targetKey.split(":")[1]?.trim().toLowerCase()) {
    case "movie":
      return "MOVIE";
    case "series":
      return "SERIES";
    case "anime":
      return "ANIME";
    default:
      return facet;
  }
}

type TitleKind = "movie" | "series";

const MAX_NUMERIC_ID = 2_147_483_647;

function titleKind(kind: string): TitleKind | null {
  switch (kind) {
    case "movie":
      return "movie";
    case "series":
    case "tv":
    case "show":
      return "series";
    default:
      return null;
  }
}

function numericId(value: string): string | null {
  const parsed = /^\d+$/.test(value) ? Number(value) : 0;
  return parsed > 0 && parsed <= MAX_NUMERIC_ID ? String(parsed) : null;
}

function imdbId(value: string): string | null {
  const id = value.toLowerCase();
  return /^tt\d+$/.test(id) ? id : null;
}

/**
 * The discovery target keys a title's external ids name, best first, in the
 * server's vocabulary: `tvdb:movie:219`, `tmdb:series:42`, `mal:anime:7`,
 * `imdb:title:tt0000001`. Empty when no id names one.
 *
 * TVDB and TMDB number movies and series separately, so an id of the other
 * kind (an anime series lists its films' TMDB ids) is left out. An id with no
 * kind is the title's own. A source naming two ids says nothing certain about
 * which is this title, so it gives no key.
 */
export function discoveryTargetKeys(
  facet: Facet,
  externalIds: readonly ExternalId[],
): string[] {
  const kind: TitleKind = facet === "MOVIE" ? "movie" : "series";
  const only = (
    source: string,
    parse: (value: string) => string | null,
    byKind = false,
  ): string | null => {
    const values = new Set<string>();
    for (const externalId of externalIds) {
      if (externalId.source.trim().toLowerCase() !== source) continue;
      const idKind = externalId.kind?.trim().toLowerCase();
      if (byKind && idKind && titleKind(idKind) !== kind) continue;
      const value = parse(externalId.value.trim());
      if (value) values.add(value);
    }
    const [value] = values;
    return values.size === 1 && value ? value : null;
  };

  const keys: string[] = [];
  for (const source of ["tvdb", "tmdb"]) {
    const value = only(source, numericId, true);
    if (value) keys.push(`${source}:${kind}:${value}`);
  }
  for (const source of ["mal", "anidb", "anilist"]) {
    const value = only(source, numericId);
    if (value) keys.push(`${source}:anime:${value}`);
  }
  const imdb = only("imdb", imdbId);
  if (imdb) keys.push(`imdb:title:${imdb}`);
  return keys;
}
