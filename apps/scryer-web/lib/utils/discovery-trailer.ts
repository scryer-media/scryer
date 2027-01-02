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

/**
 * What the player's frame may do: run its own scripts under its own origin,
 * which every site's player needs to load and play. It may not take the page
 * elsewhere, open windows, submit forms or start downloads.
 */
export const TRAILER_PLAYER_SANDBOX = "allow-scripts allow-same-origin";

/** The key shape each site gives its videos; a key of another shape is not one. */
const YOUTUBE_KEY = /^[A-Za-z0-9_-]{6,20}$/;
const VIMEO_KEY = /^[0-9]{1,15}$/;
const DAILYMOTION_KEY = /^[A-Za-z0-9]{3,20}$/;

/**
 * The address of the site's embedded player for `trailer`, set to start at
 * once: the viewer has pressed play by the time it loads. It is built from the
 * site and the key alone, never from the gateway's link. Null when the site has
 * no player here; the trailer can then only be opened at its own address.
 */
export function trailerEmbedUrl(
  trailer: Pick<TitleTrailer, "site" | "key">,
): string | null {
  const key = trailer.key.trim();
  switch (trailer.site) {
    case "YOUTUBE":
      return YOUTUBE_KEY.test(key)
        ? `https://www.youtube-nocookie.com/embed/${key}?autoplay=1&rel=0`
        : null;
    case "VIMEO":
      return VIMEO_KEY.test(key)
        ? `https://player.vimeo.com/video/${key}?autoplay=1&dnt=1`
        : null;
    case "DAILYMOTION":
      return DAILYMOTION_KEY.test(key)
        ? `https://www.dailymotion.com/embed/video/${key}?autoplay=1`
        : null;
    case "OTHER":
      return null;
  }
}

/** The trailer's own address, when it is one a link may open. */
export function trailerLinkUrl(
  trailer: Pick<TitleTrailer, "url">,
): string | null {
  const url = trailer.url.trim();
  return /^https?:\/\//i.test(url) ? url : null;
}

/**
 * The first official full trailer, then any full trailer, then an official
 * teaser, then a video whose kind the gateway does not state. Providers list
 * television spots and clips first for some titles, so the first entry is
 * often not the trailer. Some sources name a title's one trailer without
 * saying what kind of video it is; that one is still the trailer to offer.
 * Among equals, one that plays in the panel comes before one that is a link.
 */
export function pickDiscoveryTrailer(
  trailers: readonly TitleTrailer[],
): TitleTrailer | null {
  const usable = trailers.filter(
    (trailer) =>
      trailerEmbedUrl(trailer) !== null || trailerLinkUrl(trailer) !== null,
  );
  const ranks: ReadonlyArray<(trailer: TitleTrailer) => boolean> = [
    ({ kind, official }) => kind === "TRAILER" && official === true,
    ({ kind }) => kind === "TRAILER",
    ({ kind, official }) => kind === "TEASER" && official === true,
    ({ kind }) => kind === null,
  ];
  for (const rank of ranks) {
    const ranked = usable.filter(rank);
    const picked =
      ranked.find((trailer) => trailerEmbedUrl(trailer) !== null) ?? ranked[0];
    if (picked) return picked;
  }
  return null;
}
