import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import { loadAllMediaRequestPages } from "../../lib/utils/media-request-pages.ts";
import * as React from "react";
import { useClient, type CombinedError } from "urql";

import { RequestsView } from "@/components/views/requests-view";
import {
  approveMediaRequestMutation,
  cancelMyMediaRequestMutation,
  convertTitleClaimToPermanentMutation,
  dismissMediaRequestMutation,
  extendTitleClaimMutation,
  releaseTitleClaimMutation,
  reopenMediaRequestMutation,
  updateMyMediaRequestMutation,
} from "@/lib/graphql/mutations";
import {
  mediaRequestAdminLibrariesQuery,
  mediaRequestRequesterLibrariesQuery,
  mediaRequestsQuery,
  myMediaRequestsQuery,
  qualityProfileOptionsQuery,
  titleClaimsQuery,
} from "@/lib/graphql/queries";
import type { RequestEditChanges } from "@/lib/utils/request-edit";
import type { Facet, LibraryRecord, MediaRequestRecord } from "@/lib/types";
import type { TitleClaimRecord } from "@/lib/types/request-rule-sets";
import type { MonitorSelectionDraft } from "@/lib/types/titles";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  dispatchNavigationBadgesRefresh,
  NAVIGATION_BADGES_REFRESH_EVENT,
  type NavigationBadgesRefreshDetail,
} from "@/lib/events/navigation-badges";
import { useAuth } from "@/lib/hooks/use-auth";
import { useMediaRequestsSubscription } from "@/lib/hooks/use-media-requests-subscription";
import {
  hasAnyLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";
import { normalizeLibraryFilterSelection } from "@/lib/utils/library-filter";
import {
  requesterFilterOptions,
  type RequestQueueType,
  type RequesterFilterOption,
} from "@/lib/utils/media-request-filters";
import {
  createTrailingThrottle,
  type TrailingThrottle,
} from "@/lib/utils/trailing-throttle";

type RequestsContainerProps = {
  facet?: Facet | null;
};

type RequestsMode = "admin" | "mine";
type RequestStatusFilter = "all" | MediaRequestRecord["status"];

type QualityProfileOption = {
  id: string;
  name: string;
};

type UpdateRequestValues = {
  requestedQualityProfileId: string;
  requestedMonitorType?: string;
  requestedMonitorSelection?: MonitorSelectionDraft;
} & RequestEditChanges;

type ApproveRequestValues = {
  qualityProfileId: string;
  monitorType?: string;
  monitorSelection?: MonitorSelectionDraft;
  leaseDays?: number;
  leaseForever?: boolean;
  tags?: string[];
  audioLanguages?: {
    requiredAudioLanguages?: string[] | null;
    preferredAudioLanguages?: string[] | null;
  };
  /// Keys of the library's added quality profiles the created title starts
  /// with switched off. Left out, the request's rules decide.
  disabledQualityProfileKeys?: string[];
};

/// A manager-queue row may stand for several overlapping requests of one
/// status; this lists every one of them, earliest first. Rows that were never
/// collapsed (the requester's own list) leave it unset.
type CollapsedMediaRequestRecord = MediaRequestRecord & {
  collapsedRequestIds?: string[];
};

function collapsedRequestIds(request: MediaRequestRecord): string[] {
  const ids = (request as CollapsedMediaRequestRecord).collapsedRequestIds;
  return ids && ids.length > 0 ? ids : [request.id];
}

function sameStringArray(left: string[], right: string[]): boolean {
  return (
    left.length === right.length &&
    left.every((value, index) => value === right[index])
  );
}

function externalIdKey(source: string, value: string): string {
  return `${source.trim().toLowerCase()}:${value.trim()}`;
}

function requestsOverlap(
  left: MediaRequestRecord,
  right: MediaRequestRecord,
): boolean {
  if (left.libraryId !== right.libraryId || left.facet !== right.facet) {
    return false;
  }

  const rightIds = new Set(
    right.externalIds.map((externalId) =>
      externalIdKey(externalId.source, externalId.value),
    ),
  );
  return left.externalIds.some((externalId) =>
    rightIds.has(externalIdKey(externalId.source, externalId.value)),
  );
}

function collapseRequestGroup(
  group: MediaRequestRecord[],
): CollapsedMediaRequestRecord {
  const sorted = [...group].sort(
    (a, b) => Date.parse(a.createdAt) - Date.parse(b.createdAt),
  );
  const base = sorted[0];
  const externalIds = new Map<
    string,
    MediaRequestRecord["externalIds"][number]
  >();
  const requesters = new Map<
    string,
    MediaRequestRecord["requesters"][number]
  >();
  let updatedAt = base.updatedAt;

  for (const request of sorted) {
    if (Date.parse(request.updatedAt) > Date.parse(updatedAt)) {
      updatedAt = request.updatedAt;
    }
    for (const externalId of request.externalIds) {
      externalIds.set(
        externalIdKey(externalId.source, externalId.value),
        externalId,
      );
    }
    for (const requester of request.requesters) {
      const existing = requesters.get(requester.userId);
      if (
        !existing ||
        Date.parse(requester.requestedAt) < Date.parse(existing.requestedAt)
      ) {
        requesters.set(requester.userId, requester);
      }
    }
  }

  return {
    ...base,
    externalIds: Array.from(externalIds.values()).sort((a, b) =>
      externalIdKey(a.source, a.value).localeCompare(
        externalIdKey(b.source, b.value),
      ),
    ),
    requesters: Array.from(requesters.values()).sort(
      (a, b) => Date.parse(a.requestedAt) - Date.parse(b.requestedAt),
    ),
    updatedAt,
    collapsedRequestIds: sorted.map((request) => request.id),
  };
}

function collapseMediaRequests(
  requests: MediaRequestRecord[],
): MediaRequestRecord[] {
  const groups: MediaRequestRecord[][] = [];

  for (const request of requests) {
    const matchingIndexes = groups
      .map((group, index) => ({ group, index }))
      .filter(({ group }) =>
        group.some((candidate) => requestsOverlap(candidate, request)),
      )
      .map(({ index }) => index);

    if (matchingIndexes.length === 0) {
      groups.push([request]);
      continue;
    }

    const targetIndex = matchingIndexes[0];
    groups[targetIndex].push(request);
    for (const index of matchingIndexes.slice(1).reverse()) {
      groups[targetIndex].push(...groups[index]);
      groups.splice(index, 1);
    }
  }

  return groups
    .map(collapseRequestGroup)
    .sort((a, b) => Date.parse(b.updatedAt) - Date.parse(a.updatedAt));
}

/// Overlapping requests only merge within one status: a pending request and an
/// already-approved one for the same media stay separate rows on their own tabs.
function collapseMediaRequestsPerStatus(
  requests: MediaRequestRecord[],
): MediaRequestRecord[] {
  const byStatus = new Map<
    MediaRequestRecord["status"],
    MediaRequestRecord[]
  >();
  for (const request of requests) {
    const group = byStatus.get(request.status);
    if (group) {
      group.push(request);
    } else {
      byStatus.set(request.status, [request]);
    }
  }
  return Array.from(byStatus.values())
    .flatMap(collapseMediaRequests)
    .sort((a, b) => Date.parse(b.updatedAt) - Date.parse(a.updatedAt));
}

const RECENT_ACTION_EVENT_WINDOW_MS = 10_000;
const LIVE_REFRESH_MIN_INTERVAL_MS = 1_000;

export function RequestsContainer({ facet }: RequestsContainerProps) {
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const { user } = useAuth();
  const canManageAnyTitle = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.manageTitles,
  );
  const [mode, setMode] = React.useState<RequestsMode>(
    canManageAnyTitle ? "admin" : "mine",
  );
  const [statusFilter, setStatusFilter] = React.useState<RequestStatusFilter>(
    canManageAnyTitle ? "PENDING" : "all",
  );
  const [queueType, setQueueType] = React.useState<RequestQueueType>("all");
  const [adminLibraries, setAdminLibraries] = React.useState<LibraryRecord[]>(
    [],
  );
  const [requesterLibraries, setRequesterLibraries] = React.useState<
    LibraryRecord[]
  >([]);
  const [selectedLibraryIds, setSelectedLibraryIds] = React.useState<string[]>(
    [],
  );
  /// The queue's requester filter. Only the manager queue offers it: that
  /// queue already shows every requester in the libraries the reader manages,
  /// and the server narrows it further rather than widening it.
  const [selectedRequesterId, setSelectedRequesterId] = React.useState<
    string | null
  >(null);
  const [requesterOptions, setRequesterOptions] = React.useState<
    RequesterFilterOption[]
  >([]);
  const [requests, setRequests] = React.useState<MediaRequestRecord[]>([]);
  const [qualityProfileOptions, setQualityProfileOptions] = React.useState<
    QualityProfileOption[]
  >([]);
  const [loading, setLoading] = React.useState(false);
  const [loadError, setLoadError] = React.useState<string | null>(null);
  const [actionRequestId, setActionRequestId] = React.useState<string | null>(
    null,
  );
  const [claimsByRequestId, setClaimsByRequestId] = React.useState<
    Record<string, TitleClaimRecord[]>
  >({});
  const [claimsLoadingRequestId, setClaimsLoadingRequestId] = React.useState<
    string | null
  >(null);
  const [claimActionId, setClaimActionId] = React.useState<string | null>(null);
  /// Which request each loaded claim list belongs to, so a claim mutation can
  /// reload exactly the panel the operator is looking at.
  const claimRequestIdByClaimIdRef = React.useRef(new Map<string, string>());
  const refreshSeqRef = React.useRef(0);
  const librariesRef = React.useRef<LibraryRecord[]>([]);
  const adminLibrariesRef = React.useRef<LibraryRecord[]>([]);
  const requesterLibrariesRef = React.useRef<LibraryRecord[]>([]);
  const requestFacet = facet ?? null;
  // Every status is loaded at once (the view filters by tab), so switching tabs
  // does not start a new load and each tab's count is read from the same list.
  const refreshContextKey = `${user?.id ?? ""}|${requestFacet ?? "all"}|${mode}`;
  const refreshContextRef = React.useRef(refreshContextKey);
  // Libraries only change with the viewer or the facet, so they are fetched
  // once per key and every other refresh (pulses, subscription events, filter
  // changes, post-action reloads) only re-reads the request list.
  const librariesKey = `${user?.id ?? ""}|${requestFacet ?? "all"}|${canManageAnyTitle}`;
  const loadedLibrariesKeyRef = React.useRef<string | null>(null);
  // Requests this container just acted on. The mutation handler already
  // refreshes the list, so the subscription echo for the same request is
  // redundant and skipped.
  const recentlyActedRequestIdsRef = React.useRef(new Map<string, number>());
  const libraries = mode === "admin" ? adminLibraries : requesterLibraries;
  const canShowAdminMode = adminLibraries.length > 0;
  const canShowRequesterMode = requesterLibraries.length > 0;

  React.useEffect(() => {
    librariesRef.current = libraries;
  }, [libraries]);

  React.useEffect(() => {
    refreshContextRef.current = refreshContextKey;
  }, [refreshContextKey]);

  React.useEffect(() => {
    setMode(canManageAnyTitle ? "admin" : "mine");
    setStatusFilter(canManageAnyTitle ? "PENDING" : "all");
    setQueueType("all");
    setAdminLibraries([]);
    setRequesterLibraries([]);
    adminLibrariesRef.current = [];
    requesterLibrariesRef.current = [];
    loadedLibrariesKeyRef.current = null;
    setRequests([]);
    setRequesterOptions([]);
    // Filters belong to the account that chose them; a requester id from the
    // previous account would leave the next account's queue empty.
    setSelectedLibraryIds([]);
    setSelectedRequesterId(null);
  }, [canManageAnyTitle, facet, user?.id]);

  const markRecentlyActed = React.useCallback((requestId: string) => {
    const now = Date.now();
    const recent = recentlyActedRequestIdsRef.current;
    for (const [id, actedAt] of recent) {
      if (now - actedAt > RECENT_ACTION_EVENT_WINDOW_MS) {
        recent.delete(id);
      }
    }
    recent.set(requestId, now);
  }, []);

  const wasRecentlyActed = React.useCallback((requestId: string) => {
    const actedAt = recentlyActedRequestIdsRef.current.get(requestId);
    if (actedAt === undefined) {
      return false;
    }
    if (Date.now() - actedAt > RECENT_ACTION_EVENT_WINDOW_MS) {
      recentlyActedRequestIdsRef.current.delete(requestId);
      return false;
    }
    return true;
  }, []);

  const reportLoadError = React.useCallback(
    (error: unknown) => {
      const message = userFacingGraphQlErrorMessage(
        error,
        t("status.apiError"),
        t,
      );
      setLoadError(message);
      setGlobalStatus(message, { level: "ERROR" });
    },
    [setGlobalStatus, t],
  );

  const refresh = React.useCallback(
    async (options?: { includeLibraries?: boolean }) => {
      const refreshSeq = ++refreshSeqRef.current;
      const refreshContext = refreshContextKey;
      const includeLibraries =
        options?.includeLibraries === true ||
        loadedLibrariesKeyRef.current !== librariesKey;
      setLoading(true);
      try {
        let nextAdminLibraries = adminLibrariesRef.current;
        let nextRequesterLibraries = requesterLibrariesRef.current;
        if (includeLibraries) {
          const [adminLibrariesResult, requesterLibrariesResult] =
            await Promise.all([
              client
                .query(mediaRequestAdminLibrariesQuery, {
                  facet: requestFacet,
                })
                .toPromise(),
              client
                .query(mediaRequestRequesterLibrariesQuery, {
                  facet: requestFacet,
                })
                .toPromise(),
            ]);
          if (
            refreshSeq !== refreshSeqRef.current ||
            refreshContext !== refreshContextRef.current
          ) {
            return;
          }

          if (adminLibrariesResult.error || requesterLibrariesResult.error) {
            reportLoadError(
              adminLibrariesResult.error ?? requesterLibrariesResult.error,
            );
            return;
          }

          nextAdminLibraries = (adminLibrariesResult.data?.libraries ??
            []) as LibraryRecord[];
          // A title manager files held requests without the Request grant, so
          // their own requests live in the libraries they manage too.
          const requestLibraries = (requesterLibrariesResult.data?.libraries ??
            []) as LibraryRecord[];
          const requestLibraryIds = new Set(
            requestLibraries.map((library) => library.id),
          );
          nextRequesterLibraries = [
            ...requestLibraries,
            ...nextAdminLibraries.filter(
              (library) => !requestLibraryIds.has(library.id),
            ),
          ];
          adminLibrariesRef.current = nextAdminLibraries;
          requesterLibrariesRef.current = nextRequesterLibraries;
          loadedLibrariesKeyRef.current = librariesKey;
          setAdminLibraries(nextAdminLibraries);
          setRequesterLibraries(nextRequesterLibraries);
        }

        const nextMode =
          mode === "admin" &&
          nextAdminLibraries.length === 0 &&
          nextRequesterLibraries.length > 0
            ? "mine"
            : mode === "mine" &&
                nextRequesterLibraries.length === 0 &&
                nextAdminLibraries.length > 0
              ? "admin"
              : mode;
        if (nextMode !== mode) {
          setMode(nextMode);
          setSelectedLibraryIds([]);
          setRequests([]);
          return;
        }

        const nextLibraries =
          nextMode === "admin" ? nextAdminLibraries : nextRequesterLibraries;
        const normalizedSelectedLibraryIds = normalizeLibraryFilterSelection(
          selectedLibraryIds,
          nextLibraries,
        );
        if (
          !sameStringArray(normalizedSelectedLibraryIds, selectedLibraryIds)
        ) {
          setSelectedLibraryIds(normalizedSelectedLibraryIds);
        }

        const requestsQuery =
          nextMode === "admin" ? mediaRequestsQuery : myMediaRequestsQuery;
        const requesterUserId =
          nextMode === "admin" ? selectedRequesterId : null;
        const requestsResult = await loadAllMediaRequestPages<
          MediaRequestRecord,
          CombinedError
        >(async (limit, offset) => {
          const page = await client
            .query(requestsQuery, {
              facet: requestFacet,
              libraryIds:
                normalizedSelectedLibraryIds.length > 0
                  ? normalizedSelectedLibraryIds
                  : null,
              status: null,
              ...(nextMode === "admin" ? { requesterUserId } : {}),
              limit,
              offset,
            })
            .toPromise();
          const rows =
            nextMode === "admin"
              ? page.data?.mediaRequests
              : page.data?.myMediaRequests;
          return {
            rows: (rows ?? []) as MediaRequestRecord[],
            error: page.error,
          };
        });
        if (
          refreshSeq !== refreshSeqRef.current ||
          refreshContext !== refreshContextRef.current
        ) {
          return;
        }
        if (requestsResult.error) {
          reportLoadError(requestsResult.error);
          return;
        }
        setLoadError(null);
        const loadedRequests = requestsResult.rows;
        if (nextMode === "admin") {
          const adminRequests = loadedRequests;
          setRequesterOptions((previous) =>
            requesterFilterOptions(
              adminRequests,
              previous,
              requesterUserId !== null,
            ),
          );
          setRequests(collapseMediaRequestsPerStatus(adminRequests));
        } else {
          setRequests(loadedRequests);
        }
      } catch (error) {
        reportLoadError(error);
      } finally {
        if (
          refreshSeq === refreshSeqRef.current &&
          refreshContext === refreshContextRef.current
        ) {
          setLoading(false);
        }
      }
    },
    [
      client,
      librariesKey,
      mode,
      refreshContextKey,
      requestFacet,
      selectedLibraryIds,
      selectedRequesterId,
      reportLoadError,
    ],
  );

  const refreshQualityProfileOptions = React.useCallback(async () => {
    try {
      const qualityProfilesResult = await client
        .query(qualityProfileOptionsQuery, {})
        .toPromise();
      if (qualityProfilesResult.error) throw qualityProfilesResult.error;
      setQualityProfileOptions(
        (
          qualityProfilesResult.data?.qualityProfileSettings?.profiles ?? []
        ).map((profile: QualityProfileOption) => ({
          id: profile.id,
          name: profile.name || profile.id,
        })),
      );
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  React.useEffect(() => {
    void refresh();
  }, [refresh]);

  // A burst of request events (a bulk approval, several requesters at once)
  // reloads the list at most once a second; the trailing reload still picks up
  // the burst's final state.
  const refreshRef = React.useRef(refresh);
  React.useEffect(() => {
    refreshRef.current = refresh;
  });
  const liveRefreshThrottleRef = React.useRef<TrailingThrottle | null>(null);
  React.useEffect(() => {
    const throttle = createTrailingThrottle(() => {
      void refreshRef.current();
    }, LIVE_REFRESH_MIN_INTERVAL_MS);
    liveRefreshThrottleRef.current = throttle;
    return () => {
      throttle.cancel();
      liveRefreshThrottleRef.current = null;
    };
  }, []);

  useMediaRequestsSubscription((event) => {
    if (event?.requestId && wasRecentlyActed(event.requestId)) {
      return;
    }
    liveRefreshThrottleRef.current?.request();
  });

  React.useEffect(() => {
    const handleNavigationBadgePulse = (event: Event) => {
      if (!(event instanceof CustomEvent)) {
        return;
      }
      const source = (event as CustomEvent<NavigationBadgesRefreshDetail>)
        .detail?.source;
      if (!document.hidden && (source === "poll" || source === "focus")) {
        void refresh();
      }
    };

    window.addEventListener(
      NAVIGATION_BADGES_REFRESH_EVENT,
      handleNavigationBadgePulse,
    );
    return () => {
      window.removeEventListener(
        NAVIGATION_BADGES_REFRESH_EVENT,
        handleNavigationBadgePulse,
      );
    };
  }, [refresh]);

  React.useEffect(() => {
    setSelectedLibraryIds([]);
    setSelectedRequesterId(null);
  }, [facet, mode]);

  const changeMode = React.useCallback((nextMode: RequestsMode) => {
    setMode(nextMode);
    setStatusFilter(nextMode === "admin" ? "PENDING" : "all");
  }, []);

  const approveRequest = React.useCallback(
    async (request: MediaRequestRecord, values: ApproveRequestValues) => {
      if (actionRequestId) {
        return;
      }

      setActionRequestId(request.id);
      markRecentlyActed(request.id);
      try {
        const { data, error } = await client
          .mutation(approveMediaRequestMutation, {
            input: {
              requestId: request.id,
              qualityProfileId: values.qualityProfileId,
              monitorType: values.monitorType ?? null,
              monitorSelection: values.monitorSelection ?? null,
              /// Exactly one of the two, or neither: the API refuses a day
              /// count and a forever flag together, because an approver who
              /// sent both has not said what they want. Neither means "keep
              /// what the requester asked for".
              leaseDays: values.leaseDays ?? null,
              leaseForever: values.leaseForever ?? null,
              tags: values.tags ?? null,
              /// Spread, not defaulted: an omitted field grants what the
              /// requester asked, and `null` inherits the library's.
              ...values.audioLanguages,
              /// Sent only once the approver's switches loaded, an empty
              /// list included; `null` applies what the request's rules
              /// chose.
              disabledQualityProfileKeys:
                values.disabledQualityProfileKeys ?? null,
            },
          })
          .toPromise();
        if (error) throw error;
        const searchError = data?.approveMediaRequest?.searchError;
        /// The approval is deliberately not rolled back when the retention
        /// claim could not be written, so the failure is reported rather than
        /// swallowed: the title exists, and nothing is holding it.
        const claimError = data?.approveMediaRequest?.claimError;
        setGlobalStatus(
          claimError
            ? t("status.requestApprovedClaimFailed", {
                name: request.title,
                error: claimError,
              })
            : searchError
              ? t("status.requestApprovedSearchFailed", {
                  name: request.title,
                  error: searchError,
                })
              : t("status.requestApproved", { name: request.title }),
          claimError || searchError ? { level: "WARNING" } : undefined,
        );
        dispatchNavigationBadgesRefresh();
        await refresh();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setActionRequestId(null);
      }
    },
    [actionRequestId, client, markRecentlyActed, refresh, setGlobalStatus, t],
  );

  const dismissRequest = React.useCallback(
    async (request: MediaRequestRecord) => {
      if (actionRequestId) {
        return;
      }

      setActionRequestId(request.id);
      markRecentlyActed(request.id);
      try {
        const { error } = await client
          .mutation(dismissMediaRequestMutation, { requestId: request.id })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.requestDismissed", { name: request.title }));
        dispatchNavigationBadgesRefresh();
        await refresh();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setActionRequestId(null);
      }
    },
    [actionRequestId, client, markRecentlyActed, refresh, setGlobalStatus, t],
  );

  const reopenRequest = React.useCallback(
    async (request: MediaRequestRecord) => {
      if (actionRequestId) {
        return;
      }

      setActionRequestId(request.id);
      try {
        // The server approves and dismisses a request's whole overlap group,
        // but reopens exactly one request, so a collapsed row reopens each of
        // the requests it stands for.
        let firstError: unknown = null;
        for (const requestId of collapsedRequestIds(request)) {
          markRecentlyActed(requestId);
          const { error } = await client
            .mutation(reopenMediaRequestMutation, { requestId })
            .toPromise();
          if (error && firstError === null) {
            firstError = error;
          }
        }
        dispatchNavigationBadgesRefresh();
        await refresh();
        if (firstError !== null) throw firstError;
        setGlobalStatus(t("status.requestReopened", { name: request.title }));
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setActionRequestId(null);
      }
    },
    [actionRequestId, client, markRecentlyActed, refresh, setGlobalStatus, t],
  );

  const updateRequest = React.useCallback(
    async (request: MediaRequestRecord, values: UpdateRequestValues) => {
      if (actionRequestId) {
        return;
      }

      setActionRequestId(request.id);
      markRecentlyActed(request.id);
      try {
        const { error } = await client
          .mutation(updateMyMediaRequestMutation, {
            input: {
              // The lease and languages left as asked are absent, which keeps
              // them.
              ...values,
              requestId: request.id,
              requestedMonitorType: values.requestedMonitorType ?? null,
              requestedMonitorSelection:
                values.requestedMonitorSelection ?? null,
            },
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.requestUpdated", { name: request.title }), {
          level: "SUCCESS",
        });
        dispatchNavigationBadgesRefresh();
        await refresh();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setActionRequestId(null);
      }
    },
    [actionRequestId, client, markRecentlyActed, refresh, setGlobalStatus, t],
  );

  const cancelRequest = React.useCallback(
    async (request: MediaRequestRecord) => {
      if (actionRequestId) {
        return;
      }

      setActionRequestId(request.id);
      markRecentlyActed(request.id);
      try {
        const { error } = await client
          .mutation(cancelMyMediaRequestMutation, { requestId: request.id })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.requestCanceled", { name: request.title }));
        dispatchNavigationBadgesRefresh();
        await refresh();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setActionRequestId(null);
      }
    },
    [actionRequestId, client, markRecentlyActed, refresh, setGlobalStatus, t],
  );

  /// Read the holds on the title one request created. Only ever called when an
  /// operator opens a row's claims panel: a page of approved requests would
  /// otherwise be one query per row for a panel nobody looked at.
  const loadClaims = React.useCallback(
    async (request: MediaRequestRecord) => {
      const titleId = request.createdTitleId?.trim();
      if (!titleId) {
        setClaimsByRequestId((prev) => ({ ...prev, [request.id]: [] }));
        return;
      }
      setClaimsLoadingRequestId(request.id);
      try {
        const { data, error } = await client
          .query(
            titleClaimsQuery,
            { titleId },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        const claims = (data?.titleClaims ?? []) as TitleClaimRecord[];
        for (const claim of claims) {
          claimRequestIdByClaimIdRef.current.set(claim.id, request.id);
        }
        setClaimsByRequestId((prev) => ({ ...prev, [request.id]: claims }));
      } catch (error) {
        setClaimsByRequestId((prev) => ({ ...prev, [request.id]: [] }));
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setClaimsLoadingRequestId(null);
      }
    },
    [client, setGlobalStatus, t],
  );

  /// One shape for the three claim operations. Each reloads the panel it acted
  /// on rather than patching the row: converting a lease writes a *second*
  /// claim and leaves the first as history, so what the panel should now show
  /// is not derivable from the single claim the mutation returned.
  const runClaimAction = React.useCallback(
    async (
      claim: TitleClaimRecord,
      run: () => Promise<{ error?: unknown }>,
      successKey: string,
    ) => {
      if (claimActionId) {
        return;
      }
      setClaimActionId(claim.id);
      try {
        const { error } = await run();
        if (error) throw error;
        setGlobalStatus(t(successKey));
        const requestId = claimRequestIdByClaimIdRef.current.get(claim.id);
        const request = requestId
          ? requests.find((candidate) => candidate.id === requestId)
          : undefined;
        if (request) {
          await loadClaims(request);
        }
        await refresh();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setClaimActionId(null);
      }
    },
    [claimActionId, loadClaims, refresh, requests, setGlobalStatus, t],
  );

  const extendClaim = React.useCallback(
    (claim: TitleClaimRecord, expiresAt: string) =>
      runClaimAction(
        claim,
        () =>
          client
            .mutation(extendTitleClaimMutation, {
              input: { claimId: claim.id, expiresAt },
            })
            .toPromise(),
        "status.claimExtended",
      ),
    [client, runClaimAction],
  );

  const convertClaim = React.useCallback(
    (claim: TitleClaimRecord) =>
      runClaimAction(
        claim,
        () =>
          client
            .mutation(convertTitleClaimToPermanentMutation, {
              input: { claimId: claim.id },
            })
            .toPromise(),
        "status.claimMadePermanent",
      ),
    [client, runClaimAction],
  );

  const releaseClaim = React.useCallback(
    (claim: TitleClaimRecord, reason: string) =>
      runClaimAction(
        claim,
        () =>
          client
            .mutation(releaseTitleClaimMutation, {
              input: { claimId: claim.id, reason },
            })
            .toPromise(),
        "status.claimReleased",
      ),
    [client, runClaimAction],
  );

  return (
    <RequestsView
      mode={mode}
      canShowAdminMode={canShowAdminMode}
      canShowRequesterMode={canShowRequesterMode}
      canReviewMediaIssues={
        canManageAnyTitle && canShowAdminMode && mode === "admin"
      }
      reportContextKey={librariesKey}
      queueType={queueType}
      onQueueTypeChange={setQueueType}
      onModeChange={changeMode}
      statusFilter={statusFilter}
      onStatusFilterChange={setStatusFilter}
      libraries={libraries}
      selectedLibraryIds={selectedLibraryIds}
      onSelectedLibraryIdsChange={setSelectedLibraryIds}
      requesterOptions={requesterOptions}
      selectedRequesterId={selectedRequesterId}
      onSelectedRequesterIdChange={setSelectedRequesterId}
      requests={requests}
      qualityProfileOptions={qualityProfileOptions}
      loading={loading}
      loadError={loadError}
      actionRequestId={actionRequestId}
      onRefresh={() => void refresh({ includeLibraries: true })}
      onLoadQualityProfileOptions={() => void refreshQualityProfileOptions()}
      onApprove={(request, values) => void approveRequest(request, values)}
      onDismiss={(request) => void dismissRequest(request)}
      onReopen={(request) => void reopenRequest(request)}
      onUpdateRequest={(request, values) => void updateRequest(request, values)}
      onCancelRequest={(request) => void cancelRequest(request)}
      claimsByRequestId={claimsByRequestId}
      claimsLoadingRequestId={claimsLoadingRequestId}
      onLoadClaims={(request) => void loadClaims(request)}
      onExtendClaim={(claim, expiresAt) => void extendClaim(claim, expiresAt)}
      onConvertClaim={(claim) => void convertClaim(claim)}
      onReleaseClaim={(claim, reason) => void releaseClaim(claim, reason)}
      claimActionId={claimActionId}
    />
  );
}
