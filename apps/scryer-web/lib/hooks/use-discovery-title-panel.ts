import * as React from "react";
import { useClient } from "urql";

import {
  discoveryCollectionMemberCardsQuery,
  discoveryNeighborCardsQuery,
  discoveryPanelDetailQuery,
  discoveryTitleMediaQuery,
} from "@/lib/graphql/queries";
import type {
  CatalogDiscoveryItem,
  DiscoveryItem,
  DiscoveryTopReason,
} from "@/lib/types/discovery";
import type { TitleCreditRecord } from "@/lib/types/titles";
import {
  discoveryItemFacet,
  normalizedDiscoveryItemFacet,
} from "@/lib/utils/discovery-actions";
import { discoveryLookUpFacet } from "@/lib/utils/discovery-target-keys";
import type { TitleTrailer } from "@/lib/utils/discovery-trailer";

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

/** What the panel shows of the title's discovery item beyond its card. */
export type DiscoveryPanelDetail = Pick<
  DiscoveryItem,
  | "targetKey"
  | "targetKind"
  | "backgroundUrl"
  | "overview"
  | "rating"
  | "ratingSources"
  | "externalRatings"
  | "externalIds"
  | "sourceTags"
  | "matchedSubjectTitles"
  | "tmdbCollectionId"
  | "tmdbCollectionName"
> & {
  canonicalTags: Array<{ category: string; name: string }>;
};

/** GraphQL `TitleWatchAccessValue`. */
export type TitleWatchAccess = "STREAM" | "RENT" | "BUY";

/** One service offering the title in the instance's discovery country. */
export type TitleWatchProvider = {
  providerId: number;
  name: string;
  access: TitleWatchAccess;
};

/** GraphQL `DiscoveryTitleMediaPayload`: what the metadata gateway adds. */
export type DiscoveryTitleMedia = {
  slug: string | null;
  status: string | null;
  runtimeMinutes: number | null;
  /** A movie's studio or a series' network. */
  studio: string | null;
  /** Numbered seasons of a series, specials left out; null for a movie. */
  seasonCount: number | null;
  certificationLabel: string | null;
  credits: TitleCreditRecord[];
  trailers: TitleTrailer[];
  watchProviders: TitleWatchProvider[];
};

/** One part of the panel, read on its own and shown as soon as it arrives. */
export type DiscoveryPanelPart<T> =
  { state: "loading" } | { state: "failed" } | { state: "ready"; value: T };

/** The other films of the collection a film belongs to. */
export type DiscoveryPanelCollection =
  /** Not a film of a known collection, or not known yet. */
  { state: "none" } | DiscoveryPanelPart<CatalogDiscoveryItem[]>;

export type DiscoveryTitlePanelData = {
  /** The item's own detail; a null value when there is none. */
  detail: DiscoveryPanelPart<DiscoveryPanelDetail | null>;
  /** Facts, cast, trailers and offers; a null value when there are none. */
  media: DiscoveryPanelPart<DiscoveryTitleMedia | null>;
  related: DiscoveryPanelPart<CatalogDiscoveryItem[]>;
  collection: DiscoveryPanelCollection;
  /** Each asks again for its own part only. */
  retryDetail: () => void;
  retryMedia: () => void;
  retryRelated: () => void;
  retryCollection: () => void;
};

const RELATED_LIMIT = 12;
const LOADING = { state: "loading" } as const;

/** The field a part reads from its answer; undefined when it is missing. */
type PartReader<T> = (data: Record<string, unknown>) => T | undefined;

const readDetail: PartReader<DiscoveryPanelDetail | null> = (data) =>
  data.discoveryItemDetail as DiscoveryPanelDetail | null | undefined;
const readMedia: PartReader<DiscoveryTitleMedia | null> = (data) =>
  data.discoveryTitleMedia as DiscoveryTitleMedia | null | undefined;
const readRelated: PartReader<CatalogDiscoveryItem[]> = (data) =>
  (data.discoveryNeighbors as { items: CatalogDiscoveryItem[] } | null)?.items;
const readCollection: PartReader<CatalogDiscoveryItem[]> = (data) =>
  (data.discoveryCollectionMembers as CatalogDiscoveryItem[] | null) ??
  undefined;

/**
 * Reads one part of the panel. Nothing is read while `variables` is null. An
 * answer counts only for the variables and the attempt it was asked with, so a
 * change of title never shows the title before it.
 */
function usePanelPart<T>(
  query: string,
  variables: Record<string, unknown> | null,
  read: PartReader<T>,
): [DiscoveryPanelPart<T>, () => void] {
  const client = useClient();
  const [attempt, setAttempt] = React.useState(0);
  const [answer, setAnswer] = React.useState<{
    variables: Record<string, unknown>;
    attempt: number;
    part: DiscoveryPanelPart<T>;
  } | null>(null);

  React.useEffect(() => {
    if (!variables) return;
    let current = true;
    void client
      // A title added or requested since an earlier read must not come back
      // from the cache as still addable.
      .query(query, variables, { requestPolicy: "network-only" })
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        const value = data ? read(data) : undefined;
        // A null beside an error is the error, not an empty answer.
        const failed = value === undefined || (value === null && error);
        setAnswer({
          variables,
          attempt,
          part: failed ? { state: "failed" } : { state: "ready", value },
        });
      });
    return () => {
      current = false;
    };
  }, [attempt, client, query, read, variables]);

  const retry = React.useCallback(() => setAttempt((value) => value + 1), []);
  const part =
    answer && answer.variables === variables && answer.attempt === attempt
      ? answer.part
      : LOADING;
  return [part, retry];
}

/** A list without the title the panel is open on. */
function without(
  part: DiscoveryPanelPart<CatalogDiscoveryItem[]>,
  targetKey: string,
): DiscoveryPanelPart<CatalogDiscoveryItem[]> {
  return part.state === "ready"
    ? {
        state: "ready",
        value: part.value.filter((item) => item.targetKey !== targetKey),
      }
    : part;
}

/**
 * Everything the discovery title panel shows beyond the card it opened on.
 * The item's detail, what the metadata gateway adds and the related titles are
 * asked for together, and each loads and fails alone. Only the films of a
 * collection wait, for the detail that names the collection.
 */
export function useDiscoveryTitlePanel(
  subject: DiscoveryPanelSubject,
): DiscoveryTitlePanelData {
  const { targetKey, targetKind, contentType } = subject;
  const facet = discoveryItemFacet({ contentType, targetKind });
  const titleVariables = React.useMemo(
    () => ({
      input: {
        targetKey,
        includeUnresolved: true,
        lookUpFacet: discoveryLookUpFacet(targetKey, facet ?? undefined),
      },
    }),
    [facet, targetKey],
  );
  const relatedVariables = React.useMemo(
    () =>
      facet ? { input: { targetKey, facet, limit: RELATED_LIMIT } } : null,
    [facet, targetKey],
  );

  const [detail, retryDetail] = usePanelPart(
    discoveryPanelDetailQuery,
    titleVariables,
    readDetail,
  );
  const [media, retryMedia] = usePanelPart(
    discoveryTitleMediaQuery,
    titleVariables,
    readMedia,
  );
  const [related, retryRelated] = usePanelPart(
    discoveryNeighborCardsQuery,
    relatedVariables,
    readRelated,
  );

  const inCollection =
    normalizedDiscoveryItemFacet(targetKind) === "MOVIE" &&
    detail.state === "ready" &&
    Boolean(detail.value?.tmdbCollectionId);
  const collectionVariables = React.useMemo(
    () => (inCollection && facet ? { input: { targetKey, facet } } : null),
    [facet, inCollection, targetKey],
  );
  const [collection, retryCollection] = usePanelPart(
    discoveryCollectionMemberCardsQuery,
    collectionVariables,
    readCollection,
  );

  return {
    detail,
    media,
    related: relatedVariables
      ? without(related, targetKey)
      : { state: "ready", value: [] },
    collection: collectionVariables
      ? without(collection, targetKey)
      : { state: "none" },
    retryDetail,
    retryMedia,
    retryRelated,
    retryCollection,
  };
}
