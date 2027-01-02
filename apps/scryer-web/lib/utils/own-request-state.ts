import type { ExternalId, LibraryRecord } from "@/lib/types";
import type { Facet, MediaRequestRecord } from "@/lib/types/titles";

/** The part of a request that says which title it is for and how it stands. */
export type OwnMediaRequest = Pick<
  MediaRequestRecord,
  "id" | "libraryId" | "facet" | "status" | "createdTitleId"
> & {
  externalIds: Array<ExternalId & { kind?: string | null }>;
};

/** What a requester is told about a title they already asked for. */
export type OwnRequestState = Exclude<MediaRequestRecord["status"], "CANCELED">;

/** What a requester is told about a title: it is there, or how they asked. */
export type OwnTitleState = OwnRequestState | "IN_LIBRARY";

export const OWN_TITLE_STATE_LABEL_KEY: Record<OwnTitleState, string> = {
  IN_LIBRARY: "lists.membershipState.inLibrary",
  PENDING: "requests.status.pending",
  APPROVED: "requests.status.approved",
  REJECTED: "lists.membershipState.rejected",
};

/** The viewer's own requests, newest first, under every key naming the title. */
export type OwnRequestIndex = ReadonlyMap<string, readonly OwnMediaRequest[]>;

export type OwnRequestPresentation = {
  /** Null when the viewer has no request that still says anything. */
  state: OwnRequestState | null;
  /** Where the title can still be requested. */
  requestableLibraries: LibraryRecord[];
};

/**
 * The discovery target key an external id names, in the shape the server keys
 * its targets. Movies and series share numbers at TMDB and TVDB, so those keys
 * carry the kind: the id's own when it has one, else the facet's.
 */
function externalIdRequestKey(
  externalId: { source: string; kind?: string | null; value: string },
  facet: Facet,
): string | null {
  const source = externalId.source.trim().toLowerCase();
  const value = externalId.value.trim().toLowerCase();
  if (!source || !value) return null;
  switch (source) {
    case "tvdb":
    case "tmdb": {
      const kind = externalId.kind?.trim().toLowerCase();
      const isMovie = kind ? kind === "movie" : facet === "MOVIE";
      return `${source}:${isMovie ? "movie" : "series"}:${value}`;
    }
    case "mal":
    case "anidb":
    case "anilist":
      return `${source}:anime:${value}`;
    case "imdb":
      return `imdb:title:${value}`;
    default:
      return null;
  }
}

export function requestKeysForExternalIds(
  externalIds: ReadonlyArray<{
    source: string;
    kind?: string | null;
    value: string;
  }>,
  facet: Facet,
): string[] {
  const keys = new Set<string>();
  for (const externalId of externalIds) {
    const key = externalIdRequestKey(externalId, facet);
    if (key) keys.add(key);
  }
  return [...keys];
}

/** A discovery card names its title by target key alone. */
export function requestKeyForTargetKey(targetKey: string): string {
  return targetKey.trim().toLowerCase();
}

/** Indexes requests in the order given, which is newest first. */
export function indexOwnRequests(
  requests: readonly OwnMediaRequest[],
): OwnRequestIndex {
  const index = new Map<string, OwnMediaRequest[]>();
  for (const request of requests) {
    for (const key of requestKeysForExternalIds(
      request.externalIds,
      request.facet,
    )) {
      const held = index.get(key);
      if (held) held.push(request);
      else index.set(key, [request]);
    }
  }
  return index;
}

/**
 * The state a request still speaks for. An approved request whose title was
 * removed says nothing any more: the title can be asked for again.
 */
export function liveRequestState(
  request: Pick<OwnMediaRequest, "status" | "createdTitleId">,
): OwnRequestState | null {
  switch (request.status) {
    case "PENDING":
    case "REJECTED":
      return request.status;
    case "APPROVED":
      return request.createdTitleId ? "APPROVED" : null;
    case "CANCELED":
      return null;
  }
}

/**
 * What a page change into the discovery title panel carries when it starts at
 * a request: the title it opens, and how the request for it stands.
 */
export type OpenedRequest = { targetKey: string; state: OwnRequestState };

export function openedRequestLocationState(request: OpenedRequest): {
  openedRequest: OpenedRequest;
} {
  return { openedRequest: request };
}

/**
 * Carried by each history entry of a title panel opened from Requests: how
 * many entries back Requests is. Closing the panel goes there.
 */
type FromRequestsState = { requestsStepsBack: number };

export function openedFromRequestsLocationState(): FromRequestsState {
  return { requestsStepsBack: 1 };
}

/** Entries back to Requests; null when the panel was not opened there. */
export function requestsStepsBack(locationState: unknown): number | null {
  if (typeof locationState !== "object" || locationState === null) return null;
  const { requestsStepsBack: steps } = locationState as Partial<
    Record<keyof FromRequestsState, unknown>
  >;
  return typeof steps === "number" && Number.isInteger(steps) && steps > 0
    ? steps
    : null;
}

/** What the entry of the next title in the panel's walk carries. */
export function nextPanelLocationState(
  locationState: unknown,
): FromRequestsState | null {
  const steps = requestsStepsBack(locationState);
  return steps === null ? null : { requestsStepsBack: steps + 1 };
}

function isOwnRequestState(value: unknown): value is OwnRequestState {
  return value === "PENDING" || value === "APPROVED" || value === "REJECTED";
}

/** How the request `targetKey` was opened from stands; null for any other. */
export function openedRequestState(
  locationState: unknown,
  targetKey: string,
): OwnRequestState | null {
  if (typeof locationState !== "object" || locationState === null) return null;
  const { openedRequest } = locationState as {
    openedRequest?: Partial<Record<keyof OpenedRequest, unknown>> | null;
  };
  return openedRequest?.targetKey === targetKey &&
    isOwnRequestState(openedRequest.state)
    ? openedRequest.state
    : null;
}

/**
 * How the viewer's own requests bear on one title. A request that is pending
 * or approved takes its library off the offer; a declined one does not. An
 * open request outranks an approved one, and both outrank a declined one.
 */
export function ownRequestPresentation(
  index: OwnRequestIndex,
  keys: readonly string[],
  requestableLibraries: LibraryRecord[],
): OwnRequestPresentation {
  const states = new Set<OwnRequestState>();
  const takenLibraryIds = new Set<string>();
  for (const key of keys) {
    for (const request of index.get(key) ?? []) {
      const state = liveRequestState(request);
      if (!state) continue;
      states.add(state);
      if (state !== "REJECTED") takenLibraryIds.add(request.libraryId);
    }
  }
  return {
    state: states.has("PENDING")
      ? "PENDING"
      : states.has("APPROVED")
        ? "APPROVED"
        : states.has("REJECTED")
          ? "REJECTED"
          : null,
    requestableLibraries:
      takenLibraryIds.size === 0
        ? requestableLibraries
        : requestableLibraries.filter(
            (library) => !takenLibraryIds.has(library.id),
          ),
  };
}
