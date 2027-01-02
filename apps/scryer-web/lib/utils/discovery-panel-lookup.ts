/** GraphQL `TitleTrailerSiteValue`. */
export type TitleTrailerSite = "YOUTUBE" | "VIMEO" | "DAILYMOTION" | "OTHER";
/** GraphQL `TitleTrailerKindValue`. */
export type TitleTrailerKind = "TRAILER" | "TEASER";

export type TitleTrailer = {
  site: TitleTrailerSite;
  key: string;
  url: string;
  language: string | null;
  name: string | null;
  kind: TitleTrailerKind | null;
  official: boolean | null;
};

/** The identity the metadata lookup takes. */
export type MetadataInput = {
  smgId?: number;
  tvdbId?: string;
  tmdbId?: number;
  imdbId?: string;
};

/**
 * The first official full trailer, then any full trailer, then an official
 * teaser, then a video whose kind the gateway does not state. Providers list
 * television spots and clips first for some titles, so the first entry is
 * often not the trailer. Some sources name a title's one trailer without
 * saying what kind of video it is; that one is still the trailer to offer.
 */
export function pickDiscoveryTrailer(
  trailers: readonly TitleTrailer[],
): TitleTrailer | null {
  const playable = trailers.filter((trailer) => trailer.url.trim() !== "");
  return (
    playable.find(
      (trailer) => trailer.kind === "TRAILER" && trailer.official === true,
    ) ??
    playable.find((trailer) => trailer.kind === "TRAILER") ??
    playable.find(
      (trailer) => trailer.kind === "TEASER" && trailer.official === true,
    ) ??
    playable.find((trailer) => trailer.kind === null) ??
    null
  );
}

/**
 * The identity a target key names by itself, so the lookup need not wait for
 * the item's detail: `tvdb:movie:219`, `tmdb:series:42`, `imdb:title:tt1`.
 * Null for a key of another shape, or one that names the other kind of title.
 */
export function discoveryMetadataInputFromKey(
  targetKey: string,
  movie: boolean,
): MetadataInput | null {
  const [source, kind, value, ...rest] = targetKey
    .trim()
    .toLowerCase()
    .split(":");
  if (!source || !kind || !value || rest.length > 0) return null;
  if (source === "imdb") {
    return kind === "title" && /^tt\d+$/.test(value) ? { imdbId: value } : null;
  }
  if (kind !== (movie ? "movie" : "series") || !/^\d+$/.test(value))
    return null;
  const id = Number(value);
  if (!Number.isSafeInteger(id) || id <= 0 || id > 2_147_483_647) return null;
  if (source === "tvdb") return { tvdbId: String(id) };
  if (source === "tmdb") return { tmdbId: id };
  return null;
}
