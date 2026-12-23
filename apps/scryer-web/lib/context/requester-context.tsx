import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useClient } from "urql";

import {
  NAVIGATION_BADGES_REFRESH_EVENT,
  type NavigationBadgesRefreshDetail,
} from "@/lib/events/navigation-badges";
import { ownMediaRequestStatesQuery } from "@/lib/graphql/queries";
import { useMediaRequestsSubscription } from "@/lib/hooks/use-media-requests-subscription";
import { useSearchContext } from "@/lib/context/search-context";
import type { Facet, LibraryRecord } from "@/lib/types";
import {
  indexOwnRequests,
  ownRequestPresentation,
  requestKeyForTargetKey,
  type OwnMediaRequest,
  type OwnRequestPresentation,
  type OwnTitleState,
} from "@/lib/utils/own-request-state";
import {
  isRequestOnlyUser,
  type PermissionUser,
} from "@/lib/utils/permissions";
import {
  createTrailingThrottle,
  type TrailingThrottle,
} from "@/lib/utils/trailing-throttle";

/** The most requests one read returns, newest first. */
const OWN_REQUEST_LIMIT = 1000;
const REFRESH_MIN_INTERVAL_MS = 1_000;
const NO_REQUESTS: readonly OwnMediaRequest[] = [];

export type RequesterContextValue = {
  /** The viewer gets the discovery-first experience. */
  requestOnly: boolean;
  /** The viewer's own requests still waiting for an answer. */
  pendingCount: number;
  /**
   * How the viewer's own requests bear on a title named by these keys. For
   * anyone else it leaves the libraries as they are and names no state.
   */
  presentationFor: (
    keys: readonly string[],
    requestableLibraries: LibraryRecord[],
  ) => OwnRequestPresentation;
  /**
   * What a discovery card tells the viewer, and whether it still offers a
   * request. For anyone else it names no state and changes no offer.
   */
  discoveryTitle: (
    item: { targetKey: string; ownedInInput: boolean },
    facet: Facet | null,
    canRequest: boolean,
  ) => { state: OwnTitleState | null; canRequest: boolean };
  refresh: () => void;
};

const RequesterContext = createContext<RequesterContextValue>({
  requestOnly: false,
  pendingCount: 0,
  presentationFor: (_keys, requestableLibraries) => ({
    state: null,
    requestableLibraries,
  }),
  discoveryTitle: (_item, _facet, canRequest) => ({ state: null, canRequest }),
  refresh: () => {},
});

export function useRequester(): RequesterContextValue {
  return useContext(RequesterContext);
}

/**
 * Holds a request-only viewer's own requests for the navigation badge, the
 * search results, Discovery and the request dialog, so they share one read.
 * It reads nothing for anyone else.
 */
export function RequesterProvider({
  user,
  children,
}: {
  user: (PermissionUser & { id: string }) | null | undefined;
  children: ReactNode;
}) {
  const client = useClient();
  const { requestableLibrariesByFacet } = useSearchContext();
  const requestOnly = isRequestOnlyUser(user);
  const scope = requestOnly ? (user?.id ?? null) : null;
  const [loaded, setLoaded] = useState<{
    scope: string;
    requests: OwnMediaRequest[];
  } | null>(null);
  const throttleRef = useRef<TrailingThrottle | null>(null);

  useEffect(() => {
    if (scope === null) return undefined;
    let readId = 0;
    let stale = false;
    const read = async () => {
      if (document.hidden) {
        stale = true;
        return;
      }
      stale = false;
      const id = ++readId;
      const { data, error } = await client
        .query(
          ownMediaRequestStatesQuery,
          { limit: OWN_REQUEST_LIMIT },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (id !== readId) return;
      if (error) {
        // The badges keep the last answer; the server still refuses a repeat.
        console.warn("[requester] own requests could not be read");
        return;
      }
      setLoaded({
        scope,
        requests: (data?.myMediaRequests ?? []) as OwnMediaRequest[],
      });
    };
    const throttle = createTrailingThrottle(
      () => void read(),
      REFRESH_MIN_INTERVAL_MS,
    );
    throttleRef.current = throttle;
    const handleVisibilityChange = () => {
      if (!document.hidden && stale) throttle.request();
    };
    // Every request action announces itself here, so a cancel shows at once.
    const handleRequestAction = (event: Event) => {
      const detail =
        event instanceof CustomEvent
          ? (event as CustomEvent<NavigationBadgesRefreshDetail | null>).detail
          : null;
      if (!detail?.source) throttle.request();
    };
    document.addEventListener("visibilitychange", handleVisibilityChange);
    window.addEventListener(
      NAVIGATION_BADGES_REFRESH_EVENT,
      handleRequestAction,
    );
    throttle.request();
    return () => {
      readId += 1;
      throttle.cancel();
      throttleRef.current = null;
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      window.removeEventListener(
        NAVIGATION_BADGES_REFRESH_EVENT,
        handleRequestAction,
      );
    };
  }, [client, scope]);

  const refresh = useCallback(() => throttleRef.current?.request(), []);
  useMediaRequestsSubscription(refresh, { pause: !requestOnly });

  const requests =
    loaded !== null && loaded.scope === scope ? loaded.requests : NO_REQUESTS;
  const value = useMemo<RequesterContextValue>(() => {
    const index = indexOwnRequests(requests);
    const discoveryTitle: RequesterContextValue["discoveryTitle"] = (
      item,
      facet,
      canRequest,
    ) => {
      if (!requestOnly || facet === null) return { state: null, canRequest };
      if (item.ownedInInput) return { state: "IN_LIBRARY", canRequest: false };
      const own = ownRequestPresentation(
        index,
        [requestKeyForTargetKey(item.targetKey)],
        requestableLibrariesByFacet[facet] ?? [],
      );
      return {
        state: own.state,
        canRequest: canRequest && own.requestableLibraries.length > 0,
      };
    };
    return {
      discoveryTitle,
      requestOnly,
      pendingCount: requests.filter(({ status }) => status === "PENDING")
        .length,
      presentationFor: (keys, requestableLibraries) =>
        ownRequestPresentation(index, keys, requestableLibraries),
      refresh,
    };
  }, [refresh, requestOnly, requestableLibrariesByFacet, requests]);

  return (
    <RequesterContext.Provider value={value}>
      {children}
    </RequesterContext.Provider>
  );
}
