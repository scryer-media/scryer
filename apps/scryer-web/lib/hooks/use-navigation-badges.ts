import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";

import { backendClient } from "@/lib/graphql/urql-client";
import {
  navigationBadgeCountsQuery,
  scryerVersionQuery,
} from "@/lib/graphql/queries";
import { opticalImportChangedSubscription } from "@/lib/graphql/optical";
import { transcodeWorkersChangedSubscription } from "@/lib/graphql/transcoding";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import { useMediaRequestsSubscription } from "@/lib/hooks/use-media-requests-subscription";
import { usePageVisible } from "@/lib/hooks/use-refresh-on-change";
import { RefreshWindow } from "@/lib/utils/refresh-window";
import { scheduleAfterFirstPaint } from "@/lib/utils/scheduling";
import {
  dispatchNavigationBadgesRefresh,
  NAVIGATION_BADGES_REFRESH_EVENT,
  type NavigationBadgesRefreshDetail,
} from "@/lib/events/navigation-badges";
import type { PendingImportCounts } from "@/lib/types";
import { boundedQuery } from "@/lib/graphql/bounded-query";
import { useQueryAuthScope } from "@/lib/hooks/use-query-auth-scope";
import { getAuthToken } from "@/lib/hooks/use-auth";

type NavigationBadgeCountsPayload = {
  pendingImportCounts?: PendingImportCounts | null;
  pendingMediaRequestCounts?: PendingImportCounts | null;
  activityImportCount?: number | null;
  pluginUpdateCount?: number | null;
  pluginBlockedCount?: number | null;
  opticalDiscsWaitingCount?: number | null;
};

const EMPTY_PENDING_IMPORT_COUNTS: PendingImportCounts = {
  movie: 0,
  series: 0,
  anime: 0,
};

function samePendingImportCounts(
  current: PendingImportCounts | null,
  next: PendingImportCounts,
) {
  return (
    current !== null &&
    current.movie === next.movie &&
    current.series === next.series &&
    current.anime === next.anime
  );
}

const BADGE_REFRESH_COALESCE_MS = 2_000;

/**
 * Workers check in and reads move on many times a minute, and most of it
 * leaves the count of waiting discs as it was: one read answers all the
 * rings of this long, the last one included.
 */
const DISC_REFRESH_COALESCE_MS = 5_000;

/** Calls `onChanged` once for the rings of a while, after its last. */
function useWaitingDiscRings(onChanged: () => void, paused: boolean) {
  const enabled = usePageVisible() && !paused;
  const onChangedRef = useRef(onChanged);
  const timerRef = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => {
    onChangedRef.current = onChanged;
  });
  useEffect(() => {
    if (!enabled) return;
    return () => {
      clearTimeout(timerRef.current);
      timerRef.current = undefined;
    };
  }, [enabled]);
  const ring = () => {
    if (timerRef.current !== undefined) return;
    timerRef.current = setTimeout(() => {
      timerRef.current = undefined;
      onChangedRef.current();
    }, DISC_REFRESH_COALESCE_MS);
  };
  useDeferredWsSubscription<unknown>({
    enabled,
    requestKey: "navigationBadgesWorkers",
    request: { query: transcodeWorkersChangedSubscription },
    onNext: ring,
    onError(error) {
      console.error("[navigation-badges] worker subscription error:", error);
    },
  });
  useDeferredWsSubscription<unknown>({
    enabled,
    requestKey: "navigationBadgesOpticalImports",
    request: { query: opticalImportChangedSubscription },
    onNext: ring,
    onError(error) {
      console.error("[navigation-badges] import subscription error:", error);
    },
  });
}

export function useNavigationBadges({
  serviceRestarting,
  canManageTitle,
  canRequestMedia,
  canResolveImports,
}: {
  serviceRestarting: boolean;
  canManageTitle: boolean;
  canRequestMedia: boolean;
  canResolveImports: boolean;
}) {
  const authScope = useQueryAuthScope();
  const scope = JSON.stringify([
    authScope,
    canManageTitle,
    canRequestMedia,
    canResolveImports,
  ]);
  const scopeRef = useRef(scope);
  useLayoutEffect(() => {
    scopeRef.current = scope;
  }, [scope]);
  const activeRequestRef = useRef<AbortController | null>(null);
  const epochRef = useRef(0);
  const pendingRef = useRef(false);
  const [loadedAuth, setLoadedAuth] = useState<string | null>(null);
  const [manualImportCountStale, setManualImportCountStale] = useState(false);
  const [pendingImportCounts, setPendingImportCounts] =
    useState<PendingImportCounts | null>(null);
  const [pendingMediaRequestCounts, setPendingMediaRequestCounts] =
    useState<PendingImportCounts | null>(null);
  const [manualImportRequiredCount, setManualImportRequiredCount] = useState(0);
  const [pluginUpdateCount, setPluginUpdateCount] = useState(0);
  const [pluginBlockedCount, setPluginBlockedCount] = useState(0);
  const [opticalDiscsWaitingCount, setOpticalDiscsWaitingCount] = useState(0);
  const [scryerVersion, setScryerVersion] = useState<string | null>(null);

  const refreshScryerVersion = useCallback(async () => {
    try {
      const { data, error } = await backendClient
        .query<{ scryerVersion?: string | null }>(scryerVersionQuery, {})
        .toPromise();
      if (error) {
        throw error;
      }
      setScryerVersion(data?.scryerVersion ?? null);
    } catch (error) {
      console.warn("Failed to refresh Scryer version", error);
    }
  }, []);

  useEffect(() => {
    if (!serviceRestarting) {
      return scheduleAfterFirstPaint(() => {
        void refreshScryerVersion();
      });
    }
  }, [refreshScryerVersion, serviceRestarting]);

  const [refreshWindow] = useState(
    () => new RefreshWindow(BADGE_REFRESH_COALESCE_MS),
  );

  // A request action reaches this hook twice: the explicit dispatch from the
  // page that ran the mutation and the subscription echo, in either order and
  // up to a second apart. Triggers inside the window ride the earlier fetch;
  // the delayed delta confirmation forces through, and a request change inside
  // it is read when the window closes.
  const refreshNavigationBadges = useCallback(
    async (options?: { force?: boolean }) => {
      if (activeRequestRef.current) {
        pendingRef.current = true;
        return;
      }
      if (!options?.force && refreshWindow.isOpen()) return;
      refreshWindow.open();
      const epoch = epochRef.current;
      const current = () =>
        epochRef.current === epoch &&
        getAuthToken() === authScope &&
        scopeRef.current === scope;
      do {
        pendingRef.current = false;
        const controller = new AbortController();
        activeRequestRef.current = controller;
        let succeeded = false;
        try {
          const badgeCountsResult = await boundedQuery(
            backendClient.query(navigationBadgeCountsQuery, {}),
            controller.signal,
          );
          if (!current()) return;

          if (badgeCountsResult.error) {
            throw badgeCountsResult.error;
          }

          const badgeCounts = badgeCountsResult.data?.navigationBadgeCounts as
            NavigationBadgeCountsPayload | undefined;
          if (
            !badgeCounts ||
            !Number.isSafeInteger(badgeCounts.activityImportCount) ||
            (badgeCounts.activityImportCount ?? -1) < 0
          ) {
            throw new Error("Invalid navigation badge response.");
          }
          const nextPendingImportCounts =
            badgeCounts?.pendingImportCounts ?? EMPTY_PENDING_IMPORT_COUNTS;
          const nextPendingMediaRequestCounts =
            badgeCounts?.pendingMediaRequestCounts ??
            EMPTY_PENDING_IMPORT_COUNTS;
          setPendingImportCounts((current) =>
            samePendingImportCounts(current, nextPendingImportCounts)
              ? current
              : nextPendingImportCounts,
          );
          setPendingMediaRequestCounts((current) =>
            samePendingImportCounts(current, nextPendingMediaRequestCounts)
              ? current
              : nextPendingMediaRequestCounts,
          );
          setManualImportRequiredCount(
            Number(badgeCounts?.activityImportCount ?? 0),
          );
          setPluginUpdateCount(Number(badgeCounts?.pluginUpdateCount ?? 0));
          setPluginBlockedCount(Number(badgeCounts?.pluginBlockedCount ?? 0));
          setOpticalDiscsWaitingCount(
            Number(badgeCounts?.opticalDiscsWaitingCount ?? 0),
          );
          setLoadedAuth(scope);
          setManualImportCountStale(false);
          succeeded = true;
        } catch (error) {
          if (!current()) return;
          setManualImportCountStale(true);
          console.warn("Failed to refresh navigation badges", error);
        } finally {
          if (current()) activeRequestRef.current = null;
        }
        if (!current() || !succeeded) break;
      } while (pendingRef.current);
    },
    [authScope, refreshWindow, scope],
  );

  useEffect(() => {
    epochRef.current += 1;
    refreshWindow.reset();
    setLoadedAuth(null);
    setPendingImportCounts(null);
    setPendingMediaRequestCounts(null);
    setManualImportRequiredCount(0);
    setOpticalDiscsWaitingCount(0);
    setManualImportCountStale(false);
    const cancelScheduled = scheduleAfterFirstPaint(() => {
      void refreshNavigationBadges();
    });
    return () => {
      epochRef.current += 1;
      activeRequestRef.current?.abort();
      activeRequestRef.current = null;
      pendingRef.current = false;
      refreshWindow.reset();
      cancelScheduled();
    };
  }, [refreshNavigationBadges, refreshWindow]);

  useEffect(() => {
    let confirmationTimer: ReturnType<typeof setTimeout> | undefined;
    const refreshFromPulse = () => {
      dispatchNavigationBadgesRefresh({ source: "poll" });
    };
    const refreshFromFocus = () => {
      dispatchNavigationBadgesRefresh({ source: "focus" });
    };
    const handleVisibilityChange = () => {
      if (document.visibilityState === "visible") {
        refreshFromFocus();
      }
    };
    const handleNavigationBadgeRefresh = (event: Event) => {
      const delta =
        event instanceof CustomEvent &&
        typeof (event as CustomEvent<NavigationBadgesRefreshDetail>).detail
          ?.delta === "number"
          ? Number(
              (event as CustomEvent<NavigationBadgesRefreshDetail>).detail
                ?.delta,
            )
          : 0;
      if (delta !== 0) {
        clearTimeout(confirmationTimer);
        confirmationTimer = setTimeout(() => {
          void refreshNavigationBadges({ force: true });
        }, 2_000);
        return;
      }
      void refreshNavigationBadges();
    };
    window.addEventListener(
      NAVIGATION_BADGES_REFRESH_EVENT,
      handleNavigationBadgeRefresh,
    );
    window.addEventListener("focus", refreshFromFocus);
    document.addEventListener("visibilitychange", handleVisibilityChange);
    // A hidden tab skips the pulse; becoming visible refreshes once above.
    const intervalId = window.setInterval(() => {
      if (document.hidden) return;
      refreshFromPulse();
    }, 30_000);
    return () => {
      window.removeEventListener(
        NAVIGATION_BADGES_REFRESH_EVENT,
        handleNavigationBadgeRefresh,
      );
      window.removeEventListener("focus", refreshFromFocus);
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      window.clearInterval(intervalId);
      clearTimeout(confirmationTimer);
    };
  }, [refreshNavigationBadges]);

  useMediaRequestsSubscription(
    () => {
      // Several requests can arrive together. The read under way may have
      // counted only the first of them.
      if (refreshWindow.isOpen()) {
        refreshWindow.whenClosed(() => {
          void refreshNavigationBadges({ force: true });
        });
        return;
      }
      void refreshNavigationBadges();
    },
    { pause: !canManageTitle && !canRequestMedia },
  );
  useWaitingDiscRings(() => {
    void refreshNavigationBadges({ force: true });
  }, !canResolveImports);

  return {
    pendingImportCounts: loadedAuth === scope ? pendingImportCounts : null,
    pendingMediaRequestCounts:
      loadedAuth === scope ? pendingMediaRequestCounts : null,
    manualImportRequiredCount:
      loadedAuth === scope ? manualImportRequiredCount : 0,
    manualImportCountKnown: loadedAuth === scope,
    manualImportCountStale: loadedAuth === scope && manualImportCountStale,
    pluginUpdateCount: loadedAuth === scope ? pluginUpdateCount : 0,
    pluginBlockedCount: loadedAuth === scope ? pluginBlockedCount : 0,
    opticalDiscsWaitingCount:
      loadedAuth === scope ? opticalDiscsWaitingCount : 0,
    scryerVersion,
  };
}
