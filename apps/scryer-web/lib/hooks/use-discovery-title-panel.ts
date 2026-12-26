import * as React from "react";
import { useClient } from "urql";

import {
  discoveryCollectionMemberCardsQuery,
  discoveryItemDetailQuery,
  discoveryNeighborCardsQuery,
  metadataMoviePanelQuery,
  metadataMovieTrailersQuery,
  metadataMovieWatchProvidersQuery,
  metadataSeriesPanelQuery,
  metadataSeriesTrailersQuery,
  metadataSeriesWatchProvidersQuery,
} from "@/lib/graphql/queries";
import type {
  CatalogDiscoveryItem,
  DiscoveryItem,
  DiscoveryTopReason,
} from "@/lib/types/discovery";
import type { TitleCreditRecord } from "@/lib/types/titles";
import {
  discoveryItemFacet,
  externalIdsFromDiscoverySignals,
  normalizedDiscoveryItemFacet,
} from "@/lib/utils/discovery-actions";
import { discoveryLookUpFacet } from "@/lib/utils/discovery-target-keys";

/** What a card must carry for the panel to open on it. */
export type DiscoveryPanelSubject = Pick<
  CatalogDiscoveryItem,
  | "id"
  | "targetKey"
  | "targetKind"
  | "displayTitle"
  | "originalTitle"
  | "sortTitle"
  | "year"
  | "posterUrl"
  | "contentType"
  | "isAdult"
  | "ownedInInput"
> & {
  /** Why the card was suggested, when its rail gave a reason. */
  topReason?: DiscoveryTopReason | null;
};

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

/** GraphQL `TitleWatchAccessValue`. */
export type TitleWatchAccess = "STREAM" | "RENT" | "BUY";

/** One service offering the title in the instance's discovery country. */
export type TitleWatchProvider = {
  providerId: number;
  name: string;
  access: TitleWatchAccess;
};

/** What the metadata lookup adds to a discovery item. */
export type DiscoveryPanelFacts = {
  slug: string | null;
  status: string | null;
  runtimeMinutes: number | null;
  /** A movie's studio or a series' network. */
  studioOrNetwork: string | null;
  /** ISO date of a movie's release or a series' first airing. */
  releaseDate: string | null;
  /** Numbered seasons of a series, specials left out; null for a movie. */
  seasonCount: number | null;
  credits: TitleCreditRecord[];
};

/** The other films of the collection a film belongs to. */
export type DiscoveryPanelCollection =
  /** Not a film of a known collection, or not known yet. */
  | { state: "none" }
  | { state: "loading" }
  | { state: "failed" }
  | { state: "ready"; items: CatalogDiscoveryItem[] };

export type DiscoveryTitlePanelData = {
  /** The item's own detail; null until read, and when it cannot be read. */
  detail: DiscoveryItem | null;
  detailLoading: boolean;
  detailFailed: boolean;
  facts: DiscoveryPanelFacts | null;
  /** The trailer to offer, or null when there is none worth offering. */
  trailer: TitleTrailer | null;
  /** Where the title can be watched; empty when unknown or nowhere. */
  watchProviders: TitleWatchProvider[];
  /** Related titles; null while they load. */
  related: CatalogDiscoveryItem[] | null;
  collection: DiscoveryPanelCollection;
  retry: () => void;
  /** Asks again for the collection's films only. */
  retryCollection: () => void;
};

type PanelState = Omit<
  DiscoveryTitlePanelData,
  "retry" | "collection" | "retryCollection"
>;

type MetadataInput = {
  smgId?: number;
  tvdbId?: string;
  tmdbId?: number;
  imdbId?: string;
};

const RELATED_LIMIT = 12;
const NO_COLLECTION: DiscoveryPanelCollection = { state: "none" };

/**
 * The first official full trailer, then any full trailer, then an official
 * teaser. Providers list television spots and clips first for some titles, so
 * the first entry is often not the trailer.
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
    null
  );
}

/** The identity the metadata lookup takes, or null when the item names none. */
export function discoveryMetadataInput(
  item: Parameters<typeof externalIdsFromDiscoverySignals>[0],
): MetadataInput | null {
  const ids = externalIdsFromDiscoverySignals(item);
  const value = (source: string) =>
    ids.find((id) => id.source === source)?.value?.trim() || undefined;
  const positive = (text: string | undefined) => {
    const parsed = Number(text);
    return Number.isInteger(parsed) && parsed > 0 ? parsed : undefined;
  };
  const input: MetadataInput = {
    smgId: positive(value("smg")),
    tvdbId: value("tvdb"),
    tmdbId: positive(value("tmdb")),
    imdbId: value("imdb"),
  };
  return input.smgId || input.tvdbId || input.tmdbId || input.imdbId
    ? input
    : null;
}

function isMovieTarget(subject: Pick<DiscoveryPanelSubject, "targetKind">) {
  return normalizedDiscoveryItemFacet(subject.targetKind) === "MOVIE";
}

const EMPTY = {
  detail: null,
  detailLoading: false,
  detailFailed: false,
  facts: null,
  trailer: null,
  watchProviders: [],
  related: null,
} satisfies PanelState;

/**
 * Everything the discovery title panel shows beyond the card it opened on.
 * Nothing is read while `subject` is null. Each part loads and fails alone:
 * the item's detail first, then the facts and the trailer its identity
 * unlocks, with the related titles beside them.
 */
export function useDiscoveryTitlePanel(
  subject: DiscoveryPanelSubject | null,
): DiscoveryTitlePanelData {
  const client = useClient();
  const [state, setState] = React.useState<PanelState>(EMPTY);
  // The film whose detail names a collection. It outlives a change of subject
  // by one render, so it counts only while it is still the open one.
  const [collectionFilmKey, setCollectionFilmKey] = React.useState<
    string | null
  >(null);
  const [collection, setCollection] =
    React.useState<DiscoveryPanelCollection>(NO_COLLECTION);
  const [collectionAttempt, setCollectionAttempt] = React.useState(0);
  const [attempt, setAttempt] = React.useState(0);
  const targetKey = subject?.targetKey ?? null;
  const targetKind = subject?.targetKind ?? null;
  const contentType = subject?.contentType ?? null;

  React.useEffect(() => {
    setCollectionFilmKey(null);
    if (targetKey === null || targetKind === null) {
      setState(EMPTY);
      return;
    }
    let current = true;
    const apply = (patch: Partial<PanelState>) => {
      if (current) setState((previous) => ({ ...previous, ...patch }));
    };
    setState({ ...EMPTY, detailLoading: true });
    const movie = isMovieTarget({ targetKind });

    const facet = discoveryItemFacet({ contentType, targetKind });
    if (facet) {
      void client
        .query(
          discoveryNeighborCardsQuery,
          { input: { targetKey, facet, limit: RELATED_LIMIT } },
          // A title added or requested since an earlier read must not come
          // back from the cache as still addable.
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then(({ data }) => {
          const items: CatalogDiscoveryItem[] =
            data?.discoveryNeighbors?.items ?? [];
          apply({
            related: items.filter((item) => item.targetKey !== targetKey),
          });
        });
    } else {
      apply({ related: [] });
    }

    void client
      .query(discoveryItemDetailQuery, {
        input: {
          targetKey,
          includeUnresolved: true,
          lookUpFacet: discoveryLookUpFacet(targetKey, facet ?? undefined),
        },
      })
      .toPromise()
      .then(({ data, error }) => {
        const detail: DiscoveryItem | null = data?.discoveryItemDetail ?? null;
        apply({
          detail,
          detailLoading: false,
          detailFailed: Boolean(error) && !detail,
        });
        if (current && movie && detail?.tmdbCollectionId) {
          setCollectionFilmKey(targetKey);
        }
        const input = detail ? discoveryMetadataInput(detail) : null;
        if (!input || !current) return;

        void client
          .query(movie ? metadataMoviePanelQuery : metadataSeriesPanelQuery, {
            input: movie ? input : { ...input, includeEpisodes: false },
          })
          .toPromise()
          .then(({ data: factsData }) => {
            const found = movie
              ? factsData?.metadataMovie
              : factsData?.metadataSeries;
            if (!found) return;
            const seasons: Array<{ number: number }> = found.seasons ?? [];
            apply({
              facts: {
                slug: found.slug || null,
                status: found.status || null,
                runtimeMinutes: found.runtimeMinutes ?? null,
                studioOrNetwork: (movie ? found.studio : found.network) || null,
                releaseDate:
                  (movie ? found.tmdbReleaseDate : found.firstAired) || null,
                seasonCount: movie
                  ? null
                  : seasons.filter((season) => season.number > 0).length,
                credits: found.credits ?? [],
              },
            });
          });

        void client
          .query(
            movie ? metadataMovieTrailersQuery : metadataSeriesTrailersQuery,
            { input: movie ? input : { ...input, includeEpisodes: false } },
          )
          .toPromise()
          .then(({ data: trailerData }) => {
            const found = movie
              ? trailerData?.metadataMovie
              : trailerData?.metadataSeries;
            apply({ trailer: pickDiscoveryTrailer(found?.trailers ?? []) });
          });

        // Its own request: a gateway that cannot answer it leaves the rest
        // of the panel as it is.
        void client
          .query(
            movie
              ? metadataMovieWatchProvidersQuery
              : metadataSeriesWatchProvidersQuery,
            { input: movie ? input : { ...input, includeEpisodes: false } },
          )
          .toPromise()
          .then(({ data: watchData }) => {
            const found = movie
              ? watchData?.metadataMovie
              : watchData?.metadataSeries;
            apply({ watchProviders: found?.watchProviders ?? [] });
          });
      });

    return () => {
      current = false;
    };
  }, [attempt, client, contentType, targetKey, targetKind]);

  React.useEffect(() => {
    const facet =
      targetKind === null
        ? null
        : discoveryItemFacet({ contentType, targetKind });
    if (targetKey === null || collectionFilmKey !== targetKey || !facet) {
      setCollection(NO_COLLECTION);
      return;
    }
    let current = true;
    setCollection({ state: "loading" });
    void client
      .query(
        discoveryCollectionMemberCardsQuery,
        { input: { targetKey, facet } },
        // Read afresh for the same reason as the related titles.
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!current) return;
        const items: CatalogDiscoveryItem[] | undefined =
          data?.discoveryCollectionMembers;
        setCollection(
          items
            ? {
                state: "ready",
                items: items.filter((item) => item.targetKey !== targetKey),
              }
            : { state: "failed" },
        );
      });
    return () => {
      current = false;
    };
  }, [
    client,
    collectionAttempt,
    collectionFilmKey,
    contentType,
    targetKey,
    targetKind,
  ]);

  const retry = React.useCallback(() => setAttempt((value) => value + 1), []);
  const retryCollection = React.useCallback(
    () => setCollectionAttempt((value) => value + 1),
    [],
  );
  return { ...state, collection, retry, retryCollection };
}
