import * as React from "react";
import { useNavigate } from "react-router";
import { useClient } from "urql";

import { facetById } from "@/lib/facets/registry";
import { resolveFacetId } from "@/lib/facets/visibility";
import { tvSeasonPlacesQuery } from "@/lib/graphql/queries";
import type { EpisodeMediaAvailability } from "@/lib/utils/episode-media-availability";
import {
  selectBackdropVariantUrl,
  selectMediaImageVariantUrl,
  selectPosterVariantUrl,
} from "@/lib/utils/poster-images";
import { tvTitlePath } from "@/lib/utils/tv-app";
import {
  tvSeasonIdFor,
  type TvCalendarEntry,
  type TvSeasonPlace,
} from "@/lib/utils/tv-calendar";

/** A calendar entry with the artwork the TV draws for it. */
export type TvCalendarItem = TvCalendarEntry & {
  imageUrl: string | null;
  titleBackgroundUrl: string | null;
  mediaAvailability: Pick<EpisodeMediaAvailability, "state">;
};

export type TvCalendarData = { calendarEpisodes?: TvCalendarItem[] | null };

/** The kind of title an entry belongs to, and whether it is a single film. */
export function tvEntryFacet(item: TvCalendarEntry) {
  const id = resolveFacetId(item.titleFacet);
  const facet = id ? facetById(id) : undefined;
  return { facet, film: facet != null && !facet.hasEpisodes };
}

/** An entry's pictures, best first: its still, then the show's own artwork. */
export function tvEntryArt(item: TvCalendarItem, film: boolean) {
  return film
    ? [selectPosterVariantUrl(item.imageUrl, "w250")]
    : [
        selectMediaImageVariantUrl(item.imageUrl, "w300"),
        selectBackdropVariantUrl(item.titleBackgroundUrl, "w1280"),
      ];
}

/**
 * Opens a calendar entry: its season when the show lists it, else the title.
 * The season's id is looked up on the press, not for every entry listed.
 */
export function useOpenEntry(): (item: TvCalendarEntry) => void {
  const client = useClient();
  const navigate = useNavigate();
  const opening = React.useRef(false);
  const live = React.useRef(true);
  React.useEffect(() => {
    live.current = true;
    return () => {
      live.current = false;
    };
  }, []);
  return React.useCallback(
    (item) => {
      const { facet, film } = tvEntryFacet(item);
      if (!facet || opening.current) return;
      const path = tvTitlePath(facet.viewId, item.titleId);
      if (film || !item.seasonNumber) {
        navigate(path);
        return;
      }
      opening.current = true;
      void client
        .query<{ title?: { collections: TvSeasonPlace[] } | null }>(
          tvSeasonPlacesQuery,
          { id: item.titleId },
        )
        .toPromise()
        .then((result) => {
          opening.current = false;
          // The viewer went somewhere else in the meantime.
          if (!live.current) return;
          const seasonId = tvSeasonIdFor(
            result.data?.title?.collections ?? [],
            item.seasonNumber,
          );
          navigate(
            path,
            seasonId ? { state: { tvSeason: seasonId } } : undefined,
          );
        });
    },
    [client, navigate],
  );
}
