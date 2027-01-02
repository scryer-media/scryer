import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { PageFilterBuilder } from "@/components/common/page-filter-builder";
import { WantedFilterSections } from "@/components/common/page-filter-sections";
import { useFacets } from "@/lib/facets/use-facets";
import { usePageFilters, WANTED_FILTERS } from "@/lib/hooks/use-page-filters";
import { pageOptionLibraryIds } from "@/lib/utils/page-filter-state";
import {
  pendingReleasesFromWire,
  releaseDecisionsFromWire,
  wantedItemsFromWire,
} from "@/lib/utils/release-decision-wire";
import type {
  OverviewTitleTarget,
  ViewId,
  WantedSection,
} from "@/components/root/types";
import { useClient, useMutation } from "urql";
import { useGrab } from "@/lib/hooks/use-grab";
import { WantedView } from "@/components/views/wanted-view";
import type { CutoffUnmetItem } from "@/components/views/cutoff-unmet-view";
import {
  acquisitionSearchJobQuery,
  cutoffUnmetTitlesPageQuery,
  librariesQuery,
  pendingReleasesQuery,
  releaseDecisionsQuery,
  wantedItemsQuery,
  wantedNavigationCountsQuery,
} from "@/lib/graphql/queries";
import {
  isInteractiveReleaseSearchLifecycleError,
  runIterativeReleaseSearch,
} from "@/lib/graphql/release-search";
import {
  cancelAcquisitionSearchMutation,
  triggerAcquisitionSearchMutation,
  triggerTitleMismatchRecoverySearchMutation,
  pauseWantedItemMutation,
  resumeWantedItemMutation,
  dismissPendingReleaseMutation,
} from "@/lib/graphql/mutations";
import type {
  AcquisitionSearchJob,
  PendingReleaseItem,
  LibraryRecord,
  Release,
  ReleaseDecisionItem,
  TitleRecord,
  WantedItem,
  WantedKind,
} from "@/lib/types";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useDownloadConflictConfirmation } from "@/components/common/download-conflict-confirmation";
import {
  assertNoReplaceConflict,
  retryWithReplaceOnConflict,
} from "@/lib/utils/download-conflicts";
import {
  normalizeLibraryFilterSelection,
  selectedLibraryIdsToQueryValue,
} from "@/lib/utils/library-filter";
import { grabErrorMessage } from "@/lib/utils/http-release-error-message";
import { releaseQueueScopeInput } from "@/lib/utils/release-queue-scope";
import { createWantedNavigationCountsCache } from "@/lib/utils/wanted-navigation-counts";
import { createWantedDetailsRequests } from "@/lib/utils/wanted-details-request";

type WantedContainerProps = {
  authorizationSignature: string;
  wantedSection: WantedSection;
  onOpenOverview?: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
    episodeId?: string,
  ) => void;
};

const PENDING_RELEASE_PAGE_SIZE = 300;
const CUTOFF_PAGE_SIZE = 50;

// Switching Wanted sections remounts this container. The sidebar keeps the
// last counts it showed until the refreshed counts replace them, instead of
// dropping to zero while the query is in flight.
const navigationCountsForScope = createWantedNavigationCountsCache();
// The interactive acquisition-search job runs server-side; its id
// is kept in sessionStorage so progress survives navigation and reload.
const ACQUISITION_SEARCH_JOB_STORAGE_KEY = "scryer.acquisitionSearchJobId";
const ACQUISITION_SEARCH_POLL_INTERVAL_MS = 2_000;

function storedAcquisitionSearchJobId(): string | null {
  try {
    return window.sessionStorage.getItem(ACQUISITION_SEARCH_JOB_STORAGE_KEY);
  } catch {
    return null;
  }
}

function storeAcquisitionSearchJobId(id: string | null) {
  try {
    if (id) {
      window.sessionStorage.setItem(ACQUISITION_SEARCH_JOB_STORAGE_KEY, id);
    } else {
      window.sessionStorage.removeItem(ACQUISITION_SEARCH_JOB_STORAGE_KEY);
    }
  } catch {
    // sessionStorage unavailable — progress simply will not survive reloads.
  }
}

function cutoffItemKey(item: CutoffUnmetItem) {
  // A title with more than one quality profile has a row for each.
  const profileKey = item.qualityProfile?.key;
  const scopeKey = item.episodeId?.trim() || item.titleId;
  return profileKey ? `${scopeKey}:${profileKey}` : scopeKey;
}

/** The acquisition search input naming a row's added quality profile; empty for the main one. */
function cutoffQualityProfileInput(item: CutoffUnmetItem): {
  qualityProfileKey?: string;
} {
  const key = item.qualityProfile?.key;
  return key ? { qualityProfileKey: key } : {};
}

function cutoffConflictMessage(item: CutoffUnmetItem) {
  return item.episodeId
    ? "A download is already in progress for this episode."
    : "A download is already in progress for this title.";
}

function cutoffQueueScope(item: CutoffUnmetItem) {
  return item.episodeId?.trim()
    ? { episode: item.episodeId.trim() }
    : { title: true };
}

export const WantedContainer = memo(function WantedContainer({
  authorizationSignature,
  wantedSection,
  onOpenOverview,
}: WantedContainerProps) {
  const [lastNavigationCounts] = useState(() =>
    navigationCountsForScope(authorizationSignature),
  );
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const { confirmReplaceConflict, replaceConflictDialog } =
    useDownloadConflictConfirmation();

  // --- Wanted items state ---
  // Missing and Waiting share the list; the section picks the wanted kind.
  const listedKind: WantedKind =
    wantedSection === "waiting" ? "AWAITING_AVAILABILITY" : "MISSING";
  const [items, setItems] = useState<WantedItem[]>([]);
  const [total, setTotal] = useState(() => lastNavigationCounts.wanted);
  const [waitingTotal, setWaitingTotal] = useState(
    () => lastNavigationCounts.waiting,
  );
  const [loading, setLoading] = useState(false);
  const [selectedTitle, setSelectedTitle] = useState<TitleRecord | null>(null);
  const [libraries, setLibraries] = useState<LibraryRecord[]>([]);
  const [librariesLoading, setLibrariesLoading] = useState(false);
  const [selectedLibraryIds, setSelectedLibraryIds] = useState<string[]>([]);
  const [offset, setOffset] = useState(0);
  const limit = 50;

  // The Missing and Waiting lists narrowed by the page's filters. The
  // signature is the variables as JSON, so a row still being typed reloads
  // nothing.
  const wantedFilters = usePageFilters(WANTED_FILTERS);
  const filterSignature = wantedFilters.signature;
  const filterVariables = useMemo(
    () =>
      JSON.parse(filterSignature) as {
        titleFilter: Record<string, unknown> | null;
        itemTypes: string[] | null;
        excludeItemTypes: string[] | null;
      },
    [filterSignature],
  );
  // A new filter starts the list from its first page.
  const [pagedSignature, setPagedSignature] = useState(filterSignature);
  if (pagedSignature !== filterSignature) {
    setPagedSignature(filterSignature);
    setOffset(0);
  }
  const { isVisible } = useFacets();

  const [expandedItemId, setExpandedItemId] = useState<string | null>(null);
  const detailsRequests = useRef(createWantedDetailsRequests());
  const [decisions, setDecisions] = useState<ReleaseDecisionItem[]>([]);
  const [decisionsLoading, setDecisionsLoading] = useState(false);
  const [standbyReleases, setStandbyReleases] = useState<PendingReleaseItem[]>(
    [],
  );
  const [standbyLoading, setStandbyLoading] = useState(false);

  const [, executeTriggerAcquisitionSearch] = useMutation(
    triggerAcquisitionSearchMutation,
  );
  const [, executeCancelAcquisitionSearch] = useMutation(
    cancelAcquisitionSearchMutation,
  );
  const [, executePause] = useMutation(pauseWantedItemMutation);
  const [, executeResume] = useMutation(resumeWantedItemMutation);
  const [, executeMismatchRecovery] = useMutation(
    triggerTitleMismatchRecoverySearchMutation,
  );

  // --- Cutoff (Upgrades) state ---
  const [cutoffItems, setCutoffItems] = useState<CutoffUnmetItem[]>([]);
  const [cutoffTotal, setCutoffTotal] = useState(
    () => lastNavigationCounts.cutoff,
  );
  const [cutoffOffset, setCutoffOffset] = useState(0);
  const [cutoffLoading, setCutoffLoading] = useState(false);
  const [cutoffFacetFilter, setCutoffFacetFilter] = useState<
    string | undefined
  >(undefined);
  const [cutoffAutoSearchingId, setCutoffAutoSearchingId] = useState<
    string | null
  >(null);
  const [cutoffInteractiveSearchingId, setCutoffInteractiveSearchingId] =
    useState<string | null>(null);
  const [cutoffActiveInteractiveItemId, setCutoffActiveInteractiveItemId] =
    useState<string | null>(null);
  const [cutoffSearchResultsByItemId, setCutoffSearchResultsByItemId] =
    useState<Record<string, Release[]>>({});

  // --- Interactive acquisition-search job ---
  const [searchJob, setSearchJob] = useState<AcquisitionSearchJob | null>(null);
  const [searchJobStarting, setSearchJobStarting] = useState(false);
  const searchJobIdRef = useRef<string | null>(null);

  // --- Pending releases state ---
  const [pendingItems, setPendingItems] = useState<PendingReleaseItem[]>([]);
  const [pendingTotal, setPendingTotal] = useState(
    () => lastNavigationCounts.pending,
  );
  const [pendingHasMore, setPendingHasMore] = useState(false);
  const [pendingNextOffset, setPendingNextOffset] = useState(0);
  const [pendingLoading, setPendingLoading] = useState(false);
  const [pendingLoadingMore, setPendingLoadingMore] = useState(false);
  const pendingLoadInFlightRef = useRef(false);
  const grab = useGrab();
  const [, executeDismiss] = useMutation(dismissPendingReleaseMutation);

  useEffect(() => {
    lastNavigationCounts.wanted = total;
    lastNavigationCounts.waiting = waitingTotal;
    lastNavigationCounts.cutoff = cutoffTotal;
    lastNavigationCounts.pending = pendingTotal;
  }, [lastNavigationCounts, total, waitingTotal, cutoffTotal, pendingTotal]);

  // The counts and the Missing and Waiting lists wait for the opening
  // restore, so the page never loads them for filters it is about to replace.
  const filtersSettled = wantedFilters.settled;
  const refreshWantedNavigationCounts = useCallback(async () => {
    if (!filtersSettled) return;
    try {
      const { data, error } = await client
        .query(
          wantedNavigationCountsQuery,
          {
            libraryIds: selectedLibraryIdsToQueryValue(selectedLibraryIds),
            titleSearch: selectedTitle?.name?.trim() || null,
            ...filterVariables,
            cutoffFacet: cutoffFacetFilter ?? null,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;

      setTotal(Number(data?.wantedItems?.totalCount ?? 0));
      setCutoffTotal(Number(data?.cutoffUnmetTitlesPage?.totalCount ?? 0));
      setPendingTotal(Number(data?.pendingReleases?.totalCount ?? 0));
    } catch (error) {
      console.warn("Failed to refresh wanted navigation counts", error);
    }
  }, [
    client,
    cutoffFacetFilter,
    filterVariables,
    filtersSettled,
    selectedLibraryIds,
    selectedTitle,
  ]);

  useEffect(() => {
    void refreshWantedNavigationCounts();
  }, [refreshWantedNavigationCounts]);

  const refreshPending = useCallback(async () => {
    pendingLoadInFlightRef.current = false;
    setPendingLoading(true);
    try {
      const { data, error } = await client
        .query(
          pendingReleasesQuery,
          {
            filter: null,
            limit: PENDING_RELEASE_PAGE_SIZE,
            offset: 0,
            includeQualityProfile: true,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const page = data?.pendingReleases ?? {};
      const nextItems = pendingReleasesFromWire(page.items);
      setPendingItems(nextItems);
      setPendingTotal(
        typeof page.totalCount === "number"
          ? page.totalCount
          : nextItems.length,
      );
      setPendingHasMore(Boolean(page.hasMore));
      setPendingNextOffset(nextItems.length);
    } catch (error) {
      const message = userFacingGraphQlErrorMessage(
        error,
        t("status.failedToLoad"),
        t,
      );
      setGlobalStatus(message, { level: "ERROR" });
    } finally {
      setPendingLoading(false);
    }
  }, [client, t, setGlobalStatus]);

  const loadMorePending = useCallback(async () => {
    if (
      !pendingHasMore ||
      pendingLoadingMore ||
      pendingLoadInFlightRef.current
    ) {
      return;
    }

    pendingLoadInFlightRef.current = true;
    setPendingLoadingMore(true);
    try {
      const { data, error } = await client
        .query(
          pendingReleasesQuery,
          {
            filter: null,
            limit: PENDING_RELEASE_PAGE_SIZE,
            offset: pendingNextOffset,
            includeQualityProfile: true,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;

      const page = data?.pendingReleases ?? {};
      const nextItems = pendingReleasesFromWire(page.items);
      setPendingItems((current) => {
        const seen = new Set(current.map((item) => item.id));
        return [...current, ...nextItems.filter((item) => !seen.has(item.id))];
      });
      setPendingTotal(
        typeof page.totalCount === "number" ? page.totalCount : pendingTotal,
      );
      setPendingHasMore(Boolean(page.hasMore));
      setPendingNextOffset(pendingNextOffset + nextItems.length);
    } catch (error) {
      const message = userFacingGraphQlErrorMessage(
        error,
        t("status.failedToLoad"),
        t,
      );
      setGlobalStatus(message, { level: "ERROR" });
    } finally {
      pendingLoadInFlightRef.current = false;
      setPendingLoadingMore(false);
    }
  }, [
    client,
    pendingHasMore,
    pendingLoadingMore,
    pendingNextOffset,
    pendingTotal,
    setGlobalStatus,
    t,
  ]);

  useEffect(() => {
    if (wantedSection === "pending") {
      void refreshPending();
    }
  }, [refreshPending, wantedSection]);

  const forceGrabPending = useCallback(
    async (id: string) => {
      try {
        const outcome = await grab({ pending: id });
        if (outcome.pending?.grabbed === false) {
          setGlobalStatus(t("pending.grabRejected"), { level: "ERROR" });
        } else {
          setGlobalStatus(t("pending.grabbed"));
        }
        void refreshPending();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      }
    },
    [grab, refreshPending, setGlobalStatus, t],
  );

  const dismissPending = useCallback(
    async (id: string) => {
      const { error } = await executeDismiss({ id });
      if (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } else {
        setGlobalStatus(t("pending.dismissed"));
        void refreshPending();
      }
    },
    [executeDismiss, refreshPending, setGlobalStatus, t],
  );

  // --- Shared library filters ---

  useEffect(() => {
    if (
      wantedSection !== "wanted" &&
      wantedSection !== "waiting" &&
      wantedSection !== "cutoff" &&
      wantedSection !== "subtitles"
    ) {
      return;
    }
    let cancelled = false;
    setLibrariesLoading(true);
    void client
      .query(
        librariesQuery,
        {
          facet: null,
          // The subtitles list holds only libraries whose subtitles the
          // viewer manages.
          permission:
            wantedSection === "subtitles" ? "MANAGE_SUBTITLES" : "VIEW",
        },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) {
          return;
        }
        if (error) {
          throw error;
        }
        const nextLibraries = (data?.libraries ?? []) as LibraryRecord[];
        setLibraries(nextLibraries);
        setSelectedLibraryIds((current) =>
          normalizeLibraryFilterSelection(current, nextLibraries),
        );
      })
      .catch((error) => {
        if (!cancelled) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
            { level: "ERROR" },
          );
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLibrariesLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [client, setGlobalStatus, t, wantedSection]);

  const refreshItems = useCallback(async () => {
    if (!filtersSettled) return;
    setLoading(true);
    try {
      // The derived Missing or Waiting view: the state-row status/media-type
      // filters are gone; the title picker narrows via the name-based titleSearch.
      const { data, error } = await client
        .query(wantedItemsQuery, {
          wantedKind: listedKind,
          facet: null,
          libraryIds: selectedLibraryIdsToQueryValue(selectedLibraryIds),
          titleSearch: selectedTitle?.name?.trim() || null,
          ...filterVariables,
          limit,
          offset,
        })
        .toPromise();
      if (error) throw error;
      setItems(wantedItemsFromWire(data?.wantedItems?.items));
      const nextTotal = data?.wantedItems?.totalCount ?? 0;
      if (listedKind === "AWAITING_AVAILABILITY") {
        setWaitingTotal(nextTotal);
      } else {
        setTotal(nextTotal);
      }
    } catch (error) {
      const message = userFacingGraphQlErrorMessage(
        error,
        t("status.failedToLoad"),
        t,
      );
      setGlobalStatus(message, { level: "ERROR" });
    } finally {
      setLoading(false);
    }
  }, [
    client,
    filterVariables,
    filtersSettled,
    listedKind,
    selectedTitle,
    selectedLibraryIds,
    offset,
    t,
    setGlobalStatus,
  ]);

  useEffect(() => {
    if (wantedSection === "wanted" || wantedSection === "waiting") {
      void refreshItems();
    }
  }, [refreshItems, wantedSection]);

  const handleSelectedTitleChange = useCallback((title: TitleRecord | null) => {
    setOffset(0);
    setSelectedTitle(title);
  }, []);

  // --- Cutoff data fetching ---

  const refreshCutoff = useCallback(async () => {
    setCutoffLoading(true);
    try {
      const { data, error } = await client
        .query(cutoffUnmetTitlesPageQuery, {
          facet: cutoffFacetFilter ?? null,
          libraryIds: selectedLibraryIdsToQueryValue(selectedLibraryIds),
          limit: CUTOFF_PAGE_SIZE,
          offset: cutoffOffset,
        })
        .toPromise();
      if (error) throw error;
      setCutoffItems(data?.cutoffUnmetTitlesPage?.items ?? []);
      setCutoffTotal(data?.cutoffUnmetTitlesPage?.totalCount ?? 0);
    } catch (error) {
      const message = userFacingGraphQlErrorMessage(
        error,
        t("status.failedToLoad"),
        t,
      );
      setGlobalStatus(message, { level: "ERROR" });
    } finally {
      setCutoffLoading(false);
    }
  }, [
    client,
    cutoffFacetFilter,
    cutoffOffset,
    selectedLibraryIds,
    t,
    setGlobalStatus,
  ]);

  useEffect(() => {
    if (wantedSection === "cutoff") {
      void refreshCutoff();
    }
  }, [refreshCutoff, wantedSection]);

  // --- Wanted actions ---

  const refreshStandby = useCallback(async () => {
    const request = expandedItemId
      ? detailsRequests.current.refresh(expandedItemId)
      : null;
    await Promise.all([refreshItems(), refreshWantedNavigationCounts()]);
    if (!request || !detailsRequests.current.isCurrent(request)) return;
    try {
      const [standbyResult, decisionsResult] = await Promise.all([
        client
          .query(
            pendingReleasesQuery,
            {
              filter: { wantedItemId: request.itemId, statuses: ["STANDBY"] },
              limit: 300,
              offset: 0,
            },
            { requestPolicy: "network-only" },
          )
          .toPromise(),
        client
          .query(
            releaseDecisionsQuery,
            { wantedItemId: request.itemId, limit: 20 },
            { requestPolicy: "network-only" },
          )
          .toPromise(),
      ]);
      if (!detailsRequests.current.isCurrent(request)) return;
      if (standbyResult.error) throw standbyResult.error;
      if (decisionsResult.error) throw decisionsResult.error;
      setStandbyReleases(
        pendingReleasesFromWire(standbyResult.data?.pendingReleases?.items),
      );
      setDecisions(
        releaseDecisionsFromWire(
          decisionsResult.data?.wantedItem?.releaseDecisions?.items,
        ),
      );
    } finally {
      if (detailsRequests.current.isCurrent(request)) {
        setDecisionsLoading(false);
        setStandbyLoading(false);
      }
    }
  }, [client, expandedItemId, refreshItems, refreshWantedNavigationCounts]);

  const loadItemDetails = useCallback(
    async (wantedItemId: string, standbyCount: number) => {
      if (expandedItemId === wantedItemId) {
        detailsRequests.current.select(null);
        setExpandedItemId(null);
        return;
      }
      const request = detailsRequests.current.select(wantedItemId);
      setExpandedItemId(wantedItemId);
      setDecisions([]);
      setStandbyReleases([]);
      setDecisionsLoading(true);
      setStandbyLoading(standbyCount > 0);
      try {
        const [decisionsResult, standbyResult] = await Promise.all([
          client
            .query(releaseDecisionsQuery, { wantedItemId, limit: 20 })
            .toPromise(),
          standbyCount > 0
            ? client
                .query(pendingReleasesQuery, {
                  filter: { wantedItemId, statuses: ["STANDBY"] },
                  limit: Math.min(standbyCount, 300),
                  offset: 0,
                })
                .toPromise()
            : Promise.resolve({ data: null, error: null }),
        ]);
        if (!detailsRequests.current.isCurrent(request)) return;
        if (decisionsResult.error) throw decisionsResult.error;
        if (standbyResult.error) throw standbyResult.error;
        setDecisions(
          releaseDecisionsFromWire(
            decisionsResult.data?.wantedItem?.releaseDecisions?.items,
          ),
        );
        setStandbyReleases(
          pendingReleasesFromWire(standbyResult.data?.pendingReleases?.items),
        );
      } catch {
        if (!detailsRequests.current.isCurrent(request)) return;
        setDecisions([]);
        setStandbyReleases([]);
      } finally {
        if (detailsRequests.current.isCurrent(request)) {
          setDecisionsLoading(false);
          setStandbyLoading(false);
        }
      }
    },
    [client, expandedItemId],
  );

  // --- Interactive acquisition-search job ---

  const applySearchJobSnapshot = useCallback(
    (job: AcquisitionSearchJob | null) => {
      setSearchJob(job);
      if (!job || job.state !== "RUNNING") {
        searchJobIdRef.current = null;
        storeAcquisitionSearchJobId(null);
      }
      if (job && job.state !== "RUNNING") {
        setGlobalStatus(
          job.state === "CANCELLED"
            ? t("wanted.searchJobCancelled", {
                processed: job.processed,
                grabbed: job.grabbedCount,
              })
            : t("wanted.searchJobComplete", {
                processed: job.processed,
                grabbed: job.grabbedCount,
                failed: job.failedCount,
              }),
          job.state === "CANCELLED"
            ? undefined
            : { level: job.failedCount > 0 ? "ERROR" : "SUCCESS" },
        );
      }
    },
    [setGlobalStatus, t],
  );

  const startAcquisitionSearch = useCallback(
    async (input: {
      wantedKind?: Exclude<WantedKind, "AWAITING_AVAILABILITY">;
      facet?: string | null;
      libraryIds?: string[] | null;
      wantedItemId?: string;
      qualityProfileKey?: string;
    }) => {
      setSearchJobStarting(true);
      try {
        const { data, error } = await executeTriggerAcquisitionSearch({
          input,
        });
        if (error) throw error;
        const job = data?.triggerAcquisitionSearch as
          AcquisitionSearchJob | undefined;
        if (job) {
          searchJobIdRef.current = job.id;
          storeAcquisitionSearchJobId(job.id);
          setSearchJob(job);
          setGlobalStatus(t("wanted.searchJobStarted"));
        }
      } catch (error) {
        setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
          level: "ERROR",
        });
      } finally {
        setSearchJobStarting(false);
      }
    },
    [executeTriggerAcquisitionSearch, setGlobalStatus, t],
  );

  // Poll the running job (2s) so progress survives navigation; the id is
  // rehydrated from sessionStorage on mount.
  useEffect(() => {
    const activeId = searchJob?.state === "RUNNING" ? searchJob.id : null;
    if (!activeId) {
      return;
    }
    let cancelled = false;
    const poll = async () => {
      try {
        const { data, error } = await client
          .query(
            acquisitionSearchJobQuery,
            { id: activeId },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (cancelled) return;
        if (error) throw error;
        const job = (data?.acquisitionSearchJob ??
          null) as AcquisitionSearchJob | null;
        applySearchJobSnapshot(job);
        if (job && job.state !== "RUNNING") {
          void refreshItems();
          void refreshCutoff();
        }
      } catch {
        // transient poll failure — keep polling
      }
    };
    const interval = window.setInterval(
      () => void poll(),
      ACQUISITION_SEARCH_POLL_INTERVAL_MS,
    );
    return () => {
      cancelled = true;
      window.clearInterval(interval);
    };
  }, [
    applySearchJobSnapshot,
    client,
    refreshCutoff,
    refreshItems,
    searchJob?.id,
    searchJob?.state,
  ]);

  useEffect(() => {
    const storedId = storedAcquisitionSearchJobId();
    if (!storedId || searchJobIdRef.current === storedId) {
      return;
    }
    searchJobIdRef.current = storedId;
    void client
      .query(
        acquisitionSearchJobQuery,
        { id: storedId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        const job = (data?.acquisitionSearchJob ??
          null) as AcquisitionSearchJob | null;
        if (job && job.state === "RUNNING") {
          setSearchJob(job);
        } else {
          searchJobIdRef.current = null;
          storeAcquisitionSearchJobId(null);
        }
      })
      .catch(() => {
        searchJobIdRef.current = null;
        storeAcquisitionSearchJobId(null);
      });
  }, [client]);

  const cancelAcquisitionSearch = useCallback(async () => {
    const id = searchJob?.id ?? searchJobIdRef.current;
    if (!id) {
      return;
    }
    const { error } = await executeCancelAcquisitionSearch({ id });
    if (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
        { level: "ERROR" },
      );
    }
  }, [executeCancelAcquisitionSearch, searchJob?.id, setGlobalStatus, t]);

  // Per-item "Search now": one-scope interactive job — the id is the scope
  // identity (state-row id or convergence scope key), resolved server-side.
  const triggerSearch = useCallback(
    async (id: string) => {
      await startAcquisitionSearch({ wantedItemId: id });
    },
    [startAcquisitionSearch],
  );

  const pauseItem = useCallback(
    async (id: string) => {
      const { error } = await executePause({ id });
      if (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } else {
        void refreshItems();
      }
    },
    [executePause, refreshItems, setGlobalStatus, t],
  );

  const resumeItem = useCallback(
    async (id: string) => {
      const { error } = await executeResume({ id });
      if (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } else {
        void refreshItems();
      }
    },
    [executeResume, refreshItems, setGlobalStatus, t],
  );

  const triggerMismatchRecovery = useCallback(
    async (titleId: string) => {
      const { data, error } = await executeMismatchRecovery({ titleId });
      if (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } else {
        setGlobalStatus(
          t("status.mismatchRecoveryQueued", {
            count: data?.triggerTitleMismatchRecoverySearch?.queuedCount ?? 0,
          }),
          { level: "SUCCESS" },
        );
        void refreshItems();
      }
    },
    [executeMismatchRecovery, refreshItems, setGlobalStatus, t],
  );

  // --- Cutoff search actions ---

  // A row's automatic search runs as the background search job: a search
  // waits on its indexers, so it never holds a request open.
  const cutoffTriggerAutoSearch = useCallback(
    async (item: CutoffUnmetItem) => {
      const itemKey = cutoffItemKey(item);
      const episodeId = item.episodeId?.trim();
      setCutoffAutoSearchingId(itemKey);
      try {
        await startAcquisitionSearch({
          wantedItemId: episodeId
            ? `episode:${episodeId}`
            : `title:${item.titleId}`,
          ...cutoffQualityProfileInput(item),
        });
      } finally {
        // Only this row's flag: a search started since keeps its own.
        setCutoffAutoSearchingId((current) =>
          current === itemKey ? null : current,
        );
      }
    },
    [startAcquisitionSearch],
  );

  const cutoffTriggerInteractiveSearch = useCallback(
    async (item: CutoffUnmetItem) => {
      const itemKey = cutoffItemKey(item);
      setCutoffInteractiveSearchingId(itemKey);
      // Stream partial results into the picker as indexers complete; the
      // picker opens on the first non-empty partial, the toast at completion.
      const onUpdate = (snapshot: { releases: Release[] }) => {
        setCutoffSearchResultsByItemId((current) => ({
          ...current,
          [itemKey]: snapshot.releases,
        }));
        if (snapshot.releases.length > 0) {
          setCutoffActiveInteractiveItemId(itemKey);
        }
      };
      let searchFailed = false;
      const onError = () => {
        searchFailed = true;
        setGlobalStatus(t("nzb.searchFailed"), { level: "ERROR" });
      };
      try {
        if (item.episodeId) {
          const season = item.seasonNumber?.trim();
          const episode = item.episodeNumber?.trim();
          if (!season || !episode) {
            throw new Error(
              "Episode search is unavailable because the episode numbers are missing.",
            );
          }
          const results = await runIterativeReleaseSearch(
            client,
            {
              titleId: item.titleId,
              season,
              episode,
            },
            {
              onUpdate,
              onError,
              qualityProfileKey: item.qualityProfile?.key ?? "",
            },
          );
          setCutoffSearchResultsByItemId((current) => ({
            ...current,
            [itemKey]: results,
          }));
          setCutoffActiveInteractiveItemId(itemKey);
          if (!searchFailed) {
            setGlobalStatus(t("status.foundNzb", { count: results.length }));
          }
        } else {
          const results = await runIterativeReleaseSearch(
            client,
            { titleId: item.titleId },
            {
              onUpdate,
              onError,
              qualityProfileKey: item.qualityProfile?.key ?? "",
            },
          );
          setCutoffSearchResultsByItemId((current) => ({
            ...current,
            [itemKey]: results,
          }));
          setCutoffActiveInteractiveItemId(itemKey);
          if (!searchFailed) {
            setGlobalStatus(t("status.foundNzb", { count: results.length }));
          }
        }
      } catch (error) {
        setGlobalStatus(
          isInteractiveReleaseSearchLifecycleError(error)
            ? t("nzb.searchFailed")
            : userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setCutoffInteractiveSearchingId((current) =>
          current === itemKey ? null : current,
        );
      }
    },
    [client, setGlobalStatus, t],
  );

  const cutoffQueueRelease = useCallback(
    async (item: CutoffUnmetItem, release: Release) => {
      if (!release.candidateToken) {
        const message = t("status.releaseMissingCandidateToken");
        setGlobalStatus(message);
        throw new Error(message);
      }

      const conflictMessage = cutoffConflictMessage(item);
      const input = {
        titleId: item.titleId,
        scope: releaseQueueScopeInput(release, cutoffQueueScope(item)),
        candidateToken: release.candidateToken,
        sizeBytes: release.sizeBytes ?? null,
      };

      try {
        const payload = await retryWithReplaceOnConflict(
          input,
          async (nextInput) => {
            const outcome = await grab({ replacement: nextInput });
            return outcome.queued;
          },
          conflictMessage,
          confirmReplaceConflict,
        );
        assertNoReplaceConflict(payload, conflictMessage);
        setGlobalStatus(t("status.queueSuccess", { name: release.title }), {
          level: "SUCCESS",
        });
      } catch (error) {
        setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
          level: "ERROR",
        });
        // The release row stays queueable only if it hears of the failure.
        throw error;
      }
    },
    [confirmReplaceConflict, grab, setGlobalStatus, t],
  );

  // "Search All" is one server job over the filtered Upgrades scope set
  // — progress/cancel survive navigation and reload.
  const cutoffBulkSearch = useCallback(() => {
    void startAcquisitionSearch({
      wantedKind: "CUTOFF_UPGRADE",
      facet: cutoffFacetFilter ?? null,
      libraryIds: selectedLibraryIdsToQueryValue(selectedLibraryIds),
    });
  }, [cutoffFacetFilter, selectedLibraryIds, startAcquisitionSearch]);

  const handleCutoffFacetFilterChange = useCallback(
    (value: string | undefined) => {
      setCutoffOffset(0);
      setCutoffFacetFilter(value);
    },
    [],
  );

  const handleCutoffLibraryIdsChange = useCallback((libraryIds: string[]) => {
    setCutoffOffset(0);
    setSelectedLibraryIds(libraryIds);
  }, []);

  const optionLibraryIds = useMemo(
    () => pageOptionLibraryIds(libraries, selectedLibraryIds, isVisible),
    [isVisible, libraries, selectedLibraryIds],
  );

  return (
    <>
      <div className="flex h-full min-h-0 flex-col">
        <WantedView
          section={wantedSection}
          onOpenOverview={onOpenOverview}
          wantedState={{
            items,
            total:
              listedKind === "AWAITING_AVAILABILITY" ? waitingTotal : total,
            loading,
            selectedTitle,
            setSelectedTitle: handleSelectedTitleChange,
            libraries,
            librariesLoading,
            selectedLibraryIds,
            setSelectedLibraryIds,
            offset,
            setOffset,
            limit,
            refreshItems,
            expandedItemId,
            decisions,
            decisionsLoading,
            standbyReleases,
            standbyLoading,
            refreshStandby,
            loadItemDetails,
            triggerSearch,
            pauseItem,
            resumeItem,
            triggerMismatchRecovery,
            filterControl: (
              <PageFilterBuilder
                count={wantedFilters.count}
                onClear={wantedFilters.clear}
                binding={wantedFilters.savedFilters}
              >
                <WantedFilterSections
                  state={wantedFilters.state}
                  onChange={wantedFilters.setState}
                  libraryIds={optionLibraryIds}
                />
              </PageFilterBuilder>
            ),
          }}
          cutoffState={{
            items: cutoffItems,
            total: cutoffTotal,
            offset: cutoffOffset,
            setOffset: setCutoffOffset,
            limit: CUTOFF_PAGE_SIZE,
            loading: cutoffLoading,
            facetFilter: cutoffFacetFilter,
            setFacetFilter: handleCutoffFacetFilterChange,
            libraries,
            librariesLoading,
            selectedLibraryIds,
            setSelectedLibraryIds: handleCutoffLibraryIdsChange,
            autoSearchingId: cutoffAutoSearchingId,
            interactiveSearchingId: cutoffInteractiveSearchingId,
            activeInteractiveItemId: cutoffActiveInteractiveItemId,
            searchResultsByItemId: cutoffSearchResultsByItemId,
            searchJob,
            searchJobStarting,
            triggerBulkSearch: cutoffBulkSearch,
            cancelBulkSearch: cancelAcquisitionSearch,
            triggerAutoSearch: cutoffTriggerAutoSearch,
            triggerInteractiveSearch: cutoffTriggerInteractiveSearch,
            queueRelease: cutoffQueueRelease,
          }}
          pendingState={{
            items: pendingItems,
            total: pendingTotal,
            loading: pendingLoading,
            hasMore: pendingHasMore,
            loadingMore: pendingLoadingMore,
            refreshItems: refreshPending,
            loadMoreItems: loadMorePending,
            forceGrab: forceGrabPending,
            dismiss: dismissPending,
          }}
        />
      </div>
      {replaceConflictDialog}
    </>
  );
});
