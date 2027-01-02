import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";

import { memo, useCallback, useEffect, useMemo, useState } from "react";
import { useClient, useMutation } from "urql";
import { useSearchParams } from "react-router";

import { AssignTrackedDownloadTitleDialog } from "@/components/dialogs/assign-tracked-download-title-dialog";
import { useManualImportLauncher } from "@/components/common/manual-import-launcher";
import { ActivityView } from "@/components/views/activity-view";
import { OpticalDiscsPanel } from "@/components/containers/optical-discs-panel";
import { RunningJobsContainer } from "@/components/containers/running-jobs-container";
import { LocationOperationPanel } from "@/components/views/activity/location-operation-panel";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import {
  assignTrackedDownloadTitleMutation,
  buildDeleteDownloadBatchMutation,
  buildIgnoreTrackedDownloadBatchMutation,
  setTrackedDownloadImportDismissedMutation,
  ignoreTrackedDownloadMutation,
  markTrackedDownloadFailedMutation,
  retryTrackedDownloadImportMutation,
  cancelActiveImportMutation,
  pauseDownloadMutation,
  resumeDownloadMutation,
  deleteDownloadMutation,
} from "@/lib/graphql/mutations";
import { downloadClientsQuery } from "@/lib/graphql/queries";
import { useDownloadImport } from "@/lib/hooks/use-download-import";
import {
  canRetryDownloadPassword,
  useDownloadPasswordRetry,
} from "@/lib/hooks/use-download-password-retry";
import { useActiveImportStreams } from "@/lib/hooks/use-active-import-streams";
import { useDownloadQueuePage } from "@/lib/hooks/use-download-queue-page";
import { useImportHistorySubscription } from "@/lib/hooks/use-import-history-subscription";
import { dispatchNavigationBadgesRefresh } from "@/lib/events/navigation-badges";
import type { ActivitySection } from "@/components/root/types";
import type {
  DownloadClientRecord,
  DownloadActivityStatus,
  ActiveImportStream,
  DownloadClientFilterOption,
  DownloadImportStatus,
  DownloadQueueItem,
  SortConfig,
} from "@/lib/types";
import { reconcileActivityClientSelection } from "@/lib/utils/activity-client-selection";
import {
  downloadQueueItemIdentityKey,
  IMPORT_ATTENTION_STATUSES,
  isHistoryQueueState,
  matchesImportStatuses,
} from "@/lib/utils/download-queue";

type ActivityTab = Exclude<ActivitySection, "history" | "jobs" | "optical">;
type SortConfigByTab = Record<ActivityTab, SortConfig>;

const ACTIVITY_STATUS_OPTIONS: DownloadActivityStatus[] = [
  "DOWNLOADING",
  "QUEUED",
  "PAUSED",
  "POST_PROCESSING",
  "SEEDING",
  "WARNING",
];
const ACTIVITY_QUEUE_SORT: SortConfig = { key: "PROGRESS", direction: "DESC" };
const DEFAULT_SORT_CONFIG_BY_TAB: SortConfigByTab = {
  import: { key: "STATUS", direction: "ASC" },
  activity: ACTIVITY_QUEUE_SORT,
};

function toggleSelectedValue<T extends string>(
  current: T[],
  nextValue: T,
): T[] {
  return current.includes(nextValue)
    ? current.filter((value) => value !== nextValue)
    : [...current, nextValue];
}

function uniqueQueueItems(items: DownloadQueueItem[]): DownloadQueueItem[] {
  const seen = new Set<string>();
  const uniqueItems: DownloadQueueItem[] = [];
  for (const item of items) {
    const key = downloadQueueItemIdentityKey(item);
    if (seen.has(key)) {
      continue;
    }
    seen.add(key);
    uniqueItems.push(item);
  }
  return uniqueItems;
}

function mergeDownloadClientFilterOptions(
  configuredOptions: DownloadClientFilterOption[],
  visibleOptions: DownloadClientFilterOption[],
): DownloadClientFilterOption[] {
  const merged = new Map<string, DownloadClientFilterOption>();

  for (const option of visibleOptions) {
    merged.set(option.clientId, option);
  }

  for (const option of configuredOptions) {
    if (!merged.has(option.clientId)) {
      merged.set(option.clientId, option);
    }
  }

  return Array.from(merged.values()).sort((left, right) =>
    (left.clientName || left.clientType).localeCompare(
      right.clientName || right.clientType,
      undefined,
      {
        sensitivity: "base",
      },
    ),
  );
}

export const ActivityContainer = memo(function ActivityContainer({
  activitySection,
  canManageSystemSettings = false,
}: {
  activitySection: ActivityTab;
  /** Who may cancel shared runs and open a run in System > Jobs. */
  canManageSystemSettings?: boolean;
}) {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const [searchParams, setSearchParams] = useSearchParams();
  const locationOperationId = searchParams.get("operation")?.trim() || null;
  const clearLocationOperation = useCallback(() => {
    const next = new URLSearchParams(searchParams.toString());
    next.delete("operation");
    setSearchParams(next, { replace: true });
  }, [searchParams, setSearchParams]);
  const [, executeAssignTrackedDownloadTitle] = useMutation(
    assignTrackedDownloadTitleMutation,
  );
  const [, executeIgnoreTrackedDownload] = useMutation(
    ignoreTrackedDownloadMutation,
  );
  const [, executeSetImportDismissed] = useMutation(
    setTrackedDownloadImportDismissedMutation,
  );
  const [, executeMarkTrackedDownloadFailed] = useMutation(
    markTrackedDownloadFailedMutation,
  );
  const [, executeRetryTrackedDownloadImport] = useMutation(
    retryTrackedDownloadImportMutation,
  );
  const [, executePauseDownload] = useMutation(pauseDownloadMutation);
  const [, executeResumeDownload] = useMutation(resumeDownloadMutation);
  const [, executeDeleteDownload] = useMutation(deleteDownloadMutation);
  const [, executeCancelActiveImport] = useMutation(cancelActiveImportMutation);
  const { request: requestPasswordRetry, dialog: passwordRetryDialog } =
    useDownloadPasswordRetry();

  const activeTab = activitySection;
  const importTabActive = activeTab === "import";
  const activityTabActive = activeTab === "activity";
  const { streams: activeImportStreams } =
    useActiveImportStreams(activityTabActive);
  const [selectedImportStatuses, setSelectedImportStatuses] = useState<
    DownloadImportStatus[]
  >([...IMPORT_ATTENTION_STATUSES]);
  const [selectedActivityStatuses, setSelectedActivityStatuses] = useState<
    DownloadActivityStatus[]
  >([...ACTIVITY_STATUS_OPTIONS]);
  const [activityScryerSubmittedOnly, setActivityScryerSubmittedOnly] =
    useState(true);
  const [selectedActivityClientIds, setSelectedActivityClientIds] = useState<
    string[] | null
  >(null);
  const [sortConfigByTab, setSortConfigByTab] = useState<SortConfigByTab>(
    DEFAULT_SORT_CONFIG_BY_TAB,
  );
  const [configuredClientOptions, setConfiguredClientOptions] = useState<
    DownloadClientFilterOption[]
  >([]);
  const [assignTitleItem, setAssignTitleItem] =
    useState<DownloadQueueItem | null>(null);
  const [optimisticallyRemovedKeys, setOptimisticallyRemovedKeys] = useState<
    Record<string, true>
  >({});
  const [optimisticQueueStates, setOptimisticQueueStates] = useState<
    Record<string, Pick<DownloadQueueItem, "state" | "displayState">>
  >({});

  const {
    queueItems: activityQueueItems,
    queueLoading,
    queueLoadingMore,
    queueError,
    queueHasMore,
    queueAvailableClients,
    queueStale,
    lastRefreshedAt: queueLastRefreshedAt,
    refreshQueue,
    loadMoreQueue,
    setVisibleQueueOffset,
  } = useDownloadQueuePage({
    enabled: activityTabActive,
    filters: selectedActivityStatuses,
    clientIds: selectedActivityClientIds,
    scryerSubmittedOnly: activityScryerSubmittedOnly,
    sort: ACTIVITY_QUEUE_SORT,
  });
  const {
    importItems,
    importLoading,
    importLoadingMore,
    importError,
    importHasMore,
    lastRefreshedAt: importLastRefreshedAt,
    refreshImport,
    loadMoreImport,
  } = useDownloadImport({
    enabled: importTabActive,
    filter: selectedImportStatuses.includes("DISMISSED")
      ? "DISMISSED"
      : "ATTENTION",
  });
  const filteredImportItems = useMemo(() => {
    return importItems.filter((item) =>
      matchesImportStatuses(item, selectedImportStatuses),
    );
  }, [importItems, selectedImportStatuses]);
  const activityAvailableClients = useMemo<DownloadClientFilterOption[]>(() => {
    return mergeDownloadClientFilterOptions(
      configuredClientOptions,
      queueAvailableClients,
    );
  }, [configuredClientOptions, queueAvailableClients]);
  const visibleItems = useMemo(() => {
    const sourceItems =
      activeTab === "import" ? filteredImportItems : activityQueueItems;
    return sourceItems
      .filter(
        (item) =>
          !optimisticallyRemovedKeys[downloadQueueItemIdentityKey(item)],
      )
      .map((item) => {
        const optimistic =
          optimisticQueueStates[downloadQueueItemIdentityKey(item)];
        return optimistic ? { ...item, ...optimistic } : item;
      });
  }, [
    activeTab,
    activityQueueItems,
    filteredImportItems,
    optimisticQueueStates,
    optimisticallyRemovedKeys,
  ]);
  const initialImportLoading =
    importLoading &&
    filteredImportItems.length === 0 &&
    importLastRefreshedAt === null;
  const initialActivityLoading =
    queueLoading &&
    activityQueueItems.length === 0 &&
    queueLastRefreshedAt === null;
  const visibleLoading =
    activeTab === "import" ? initialImportLoading : initialActivityLoading;
  const visibleLoadingMore =
    activeTab === "import"
      ? importLoadingMore
      : activeTab === "activity"
        ? queueLoadingMore
        : false;
  const visibleHasMore =
    activeTab === "import"
      ? importHasMore
      : activeTab === "activity"
        ? queueHasMore
        : false;
  const visibleError = activeTab === "import" ? importError : queueError;

  const refreshConfiguredClients = useCallback(async () => {
    try {
      const { data, error } = await client
        .query(downloadClientsQuery, {})
        .toPromise();
      if (error) {
        throw error;
      }
      const configuredClients: DownloadClientRecord[] =
        data?.downloadClientConfigs || [];
      setConfiguredClientOptions(
        configuredClients
          .filter((downloadClient) => downloadClient.isEnabled)
          .map((downloadClient) => ({
            clientId: downloadClient.id,
            clientName: downloadClient.name,
            clientType: downloadClient.clientType,
          })),
      );
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    if (!activityTabActive) {
      return;
    }
    void refreshConfiguredClients();
  }, [activityTabActive, refreshConfiguredClients]);

  useEffect(() => {
    const availableClientIds = activityAvailableClients.map(
      (client) => client.clientId,
    );
    setSelectedActivityClientIds((current) =>
      reconcileActivityClientSelection(current, availableClientIds),
    );
  }, [activityAvailableClients]);

  const refreshVisibleTab = useCallback(async () => {
    switch (activeTab) {
      case "activity":
        await Promise.all([refreshQueue(), refreshConfiguredClients()]);
        break;
      case "import":
      default:
        await refreshImport();
        break;
    }
  }, [activeTab, refreshConfiguredClients, refreshImport, refreshQueue]);

  const refreshImportDrivenViews = useCallback(async () => {
    if (importTabActive) {
      await refreshImport();
      return;
    }
  }, [importTabActive, refreshImport]);

  useImportHistorySubscription(
    () => {
      void refreshImportDrivenViews();
    },
    { pause: activityTabActive },
  );

  useEffect(() => {
    if (Object.keys(optimisticallyRemovedKeys).length === 0) {
      return;
    }

    const authoritativeItems = [...activityQueueItems, ...importItems];
    const authoritativeByKey = new Map(
      authoritativeItems.map((item) => [
        downloadQueueItemIdentityKey(item),
        item,
      ]),
    );

    setOptimisticallyRemovedKeys((current) => {
      const next = Object.fromEntries(
        Object.entries(current).filter(([key]) => {
          const item = authoritativeByKey.get(key);
          if (!item) {
            return false;
          }

          return item.deleteStatus !== "FAILED";
        }),
      );

      return Object.keys(next).length === Object.keys(current).length
        ? current
        : next;
    });
  }, [activityQueueItems, importItems, optimisticallyRemovedKeys]);

  useEffect(() => {
    if (Object.keys(optimisticQueueStates).length === 0) {
      return;
    }
    const authoritativeByKey = new Map(
      [...activityQueueItems, ...importItems].map((item) => [
        downloadQueueItemIdentityKey(item),
        item,
      ]),
    );
    setOptimisticQueueStates((current) => {
      const next = Object.fromEntries(
        Object.entries(current).filter(([key, optimistic]) => {
          const authoritative = authoritativeByKey.get(key);
          if (!authoritative) {
            return false;
          }
          return (
            authoritative.state !== optimistic.state ||
            authoritative.displayState !== optimistic.displayState
          );
        }),
      );
      return Object.keys(next).length === Object.keys(current).length
        ? current
        : next;
    });
  }, [activityQueueItems, importItems, optimisticQueueStates]);

  const decrementImportBadges = useCallback((count = 1) => {
    dispatchNavigationBadgesRefresh({ delta: -Math.max(1, count) });
  }, []);

  // Series and anime open the mapper dialog; movies import straight away.
  const manualImport = useManualImportLauncher({
    onImportRetried: () => {
      void refreshVisibleTab();
    },
    onImportQueued: (item) => {
      setOptimisticQueueStates((current) => ({
        ...current,
        [downloadQueueItemIdentityKey(item)]: {
          state: item.state,
          displayState: "IMPORT_PENDING",
        },
      }));
      void refreshVisibleTab();
    },
  });

  const requestAssignTitle = useCallback(
    async (item: DownloadQueueItem, titleId: string) => {
      const result = await executeAssignTrackedDownloadTitle({
        input: {
          clientId: item.clientId,
          clientType: item.clientType,
          downloadClientItemId: item.downloadClientItemId,
          titleId,
          scope: { title: true },
        },
      });
      if (result.error) {
        const message = userFacingGraphQlErrorMessage(
          result.error,
          t("queue.assignTitleFailed"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
        throw result.error;
      }
      setGlobalStatus(t("queue.assignTitleQueued"));
      await refreshVisibleTab();
    },
    [executeAssignTrackedDownloadTitle, refreshVisibleTab, setGlobalStatus, t],
  );

  const requestIgnore = useCallback(
    async (item: DownloadQueueItem) => {
      const result = await executeIgnoreTrackedDownload({
        input: {
          clientId: item.clientId,
          clientType: item.clientType,
          downloadClientItemId: item.downloadClientItemId,
        },
      });
      if (result.error) {
        const message = userFacingGraphQlErrorMessage(
          result.error,
          t("queue.ignoreFailed"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
        throw result.error;
      }
      setGlobalStatus(t("queue.ignoreSuccess"));
      await refreshVisibleTab();
    },
    [executeIgnoreTrackedDownload, refreshVisibleTab, setGlobalStatus, t],
  );

  const requestRetryImportNow = useCallback(
    async (item: DownloadQueueItem) => {
      const result = await executeRetryTrackedDownloadImport({
        input: {
          clientId: item.clientId,
          clientType: item.clientType,
          downloadClientItemId: item.downloadClientItemId,
        },
      });
      if (result.error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("queue.retryImportNowFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      setGlobalStatus(t("queue.retryImportNowSuccess"), { level: "SUCCESS" });
      await refreshVisibleTab();
    },
    [executeRetryTrackedDownloadImport, refreshVisibleTab, setGlobalStatus, t],
  );

  const requestSetImportDismissed = useCallback(
    async (item: DownloadQueueItem, dismissed: boolean) => {
      if (!item.downloadId) return;
      const result = await executeSetImportDismissed({
        input: {
          downloadId: item.downloadId,
          clientId: item.clientId,
          clientType: item.clientType,
          downloadClientItemId: item.downloadClientItemId,
          dismissed,
        },
      });
      if (result.error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("queue.importTrackingFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      setGlobalStatus(
        t(
          dismissed
            ? "queue.importDismissedSuccess"
            : "queue.importTrackingResumed",
        ),
      );
      await refreshVisibleTab();
      dispatchNavigationBadgesRefresh();
    },
    [executeSetImportDismissed, refreshVisibleTab, setGlobalStatus, t],
  );

  const requestMarkFailed = useCallback(
    async (item: DownloadQueueItem, skipReacquire: boolean) => {
      const result = await executeMarkTrackedDownloadFailed({
        input: {
          clientId: item.clientId,
          clientType: item.clientType,
          downloadClientItemId: item.downloadClientItemId,
          skipReacquire,
        },
      });
      if (result.error) {
        const message = userFacingGraphQlErrorMessage(
          result.error,
          t("queue.markFailedFailed"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
        throw result.error;
      }
      setGlobalStatus(
        skipReacquire
          ? t("queue.markFailedOnlySuccess")
          : t("queue.markFailedSearchSuccess"),
        { level: "SUCCESS" },
      );
      await refreshVisibleTab();
    },
    [executeMarkTrackedDownloadFailed, refreshVisibleTab, setGlobalStatus, t],
  );

  const requestIgnoreItems = useCallback(
    async (items: DownloadQueueItem[]) => {
      const targets = uniqueQueueItems(items);
      if (targets.length === 0) {
        return;
      }

      const variables = Object.fromEntries(
        targets.map((item, index) => [
          `input${index}`,
          {
            clientId: item.clientId,
            clientType: item.clientType,
            downloadClientItemId: item.downloadClientItemId,
          },
        ]),
      );
      const result = await client
        .mutation<Record<string, unknown>>(
          buildIgnoreTrackedDownloadBatchMutation(targets.length),
          variables,
        )
        .toPromise();
      const data = result.data ?? {};
      const succeeded = targets.filter((_, index) =>
        Boolean(data[`item${index}`]),
      ).length;
      const failed = targets.length - succeeded;

      if (succeeded === 0) {
        setGlobalStatus(t("queue.bulkIgnoreFailed"), { level: "ERROR" });
      } else if (failed > 0) {
        setGlobalStatus(
          t("queue.bulkIgnorePartial", { count: succeeded, failed }),
          { level: "ERROR" },
        );
      } else {
        setGlobalStatus(t("queue.bulkIgnoreSuccess", { count: succeeded }));
      }
      await refreshVisibleTab();
    },
    [client, refreshVisibleTab, setGlobalStatus, t],
  );

  const requestPause = useCallback(
    async (item: DownloadQueueItem) => {
      const itemKey = downloadQueueItemIdentityKey(item);
      setOptimisticQueueStates((current) => ({
        ...current,
        [itemKey]: { state: "PAUSED", displayState: "PAUSED" },
      }));
      const result = await executePauseDownload({
        input: {
          clientId: item.clientId,
          downloadClientItemId: item.downloadClientItemId,
        },
      });
      if (result.error) {
        setOptimisticQueueStates((current) => {
          const { [itemKey]: _removed, ...next } = current;
          return next;
        });
        const message = userFacingGraphQlErrorMessage(
          result.error,
          t("queue.pauseFailed"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
        throw result.error;
      }
      setGlobalStatus(t("queue.pauseSuccess"));
      await refreshVisibleTab();
    },
    [executePauseDownload, refreshVisibleTab, setGlobalStatus, t],
  );

  const requestResume = useCallback(
    async (item: DownloadQueueItem) => {
      if (canRetryDownloadPassword(item)) {
        await requestPasswordRetry(item);
        await refreshVisibleTab();
        return;
      }
      const itemKey = downloadQueueItemIdentityKey(item);
      setOptimisticQueueStates((current) => ({
        ...current,
        [itemKey]: { state: "DOWNLOADING", displayState: "DOWNLOADING" },
      }));
      const result = await executeResumeDownload({
        input: {
          clientId: item.clientId,
          downloadClientItemId: item.downloadClientItemId,
        },
      });
      if (result.error) {
        setOptimisticQueueStates((current) => {
          const { [itemKey]: _removed, ...next } = current;
          return next;
        });
        const message = userFacingGraphQlErrorMessage(
          result.error,
          t("queue.resumeFailed"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
        throw result.error;
      }
      setGlobalStatus(t("queue.resumeSuccess"));
      await refreshVisibleTab();
    },
    [
      executeResumeDownload,
      requestPasswordRetry,
      refreshVisibleTab,
      setGlobalStatus,
      t,
    ],
  );

  const requestDelete = useCallback(
    async (item: DownloadQueueItem, removeData: boolean) => {
      const result = await executeDeleteDownload({
        input: {
          clientId: item.clientId,
          clientType: item.clientType,
          downloadClientItemId: item.downloadClientItemId,
          isHistory: isHistoryQueueState(item.state),
          removeData,
        },
      });
      if (result.error) {
        const message = userFacingGraphQlErrorMessage(
          result.error,
          t("queue.deleteFailed"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
        throw result.error;
      }
      setOptimisticallyRemovedKeys((current) => ({
        ...current,
        [downloadQueueItemIdentityKey(item)]: true,
      }));
      if (matchesImportStatuses(item, IMPORT_ATTENTION_STATUSES)) {
        decrementImportBadges();
      }
      setGlobalStatus(t("queue.deleteQueued"), { level: "SUCCESS" });
      void refreshQueue();
      void refreshImport();
    },
    [
      decrementImportBadges,
      executeDeleteDownload,
      refreshImport,
      refreshQueue,
      setGlobalStatus,
      t,
    ],
  );

  const requestDeleteItems = useCallback(
    async (items: DownloadQueueItem[]) => {
      const targets = uniqueQueueItems(items);
      if (targets.length === 0) {
        return;
      }

      const variables = Object.fromEntries(
        targets.map((item, index) => [
          `input${index}`,
          {
            clientId: item.clientId,
            clientType: item.clientType,
            downloadClientItemId: item.downloadClientItemId,
            isHistory: isHistoryQueueState(item.state),
          },
        ]),
      );
      const result = await client
        .mutation<Record<string, unknown>>(
          buildDeleteDownloadBatchMutation(targets.length),
          variables,
        )
        .toPromise();
      const data = result.data ?? {};
      const succeededItems = targets.filter((_, index) =>
        Boolean(data[`item${index}`]),
      );

      const succeeded = succeededItems.length;
      const failed = targets.length - succeeded;

      if (succeeded > 0) {
        setOptimisticallyRemovedKeys((current) => {
          const next = { ...current };
          for (const item of succeededItems) {
            next[downloadQueueItemIdentityKey(item)] = true;
          }
          return next;
        });
        const importSucceeded = succeededItems.filter((item) =>
          matchesImportStatuses(item, IMPORT_ATTENTION_STATUSES),
        ).length;
        if (importSucceeded > 0) {
          decrementImportBadges(importSucceeded);
        }
      }

      if (succeeded === 0) {
        setGlobalStatus(t("queue.bulkDeleteFailed"), { level: "ERROR" });
      } else if (failed > 0) {
        setGlobalStatus(
          t("queue.bulkDeletePartial", { count: succeeded, failed }),
          { level: "ERROR" },
        );
      } else {
        setGlobalStatus(t("queue.bulkDeleteQueued", { count: succeeded }), {
          level: "SUCCESS",
        });
      }

      void refreshQueue();
      void refreshImport();
    },
    [
      client,
      decrementImportBadges,
      refreshImport,
      refreshQueue,
      setGlobalStatus,
      t,
    ],
  );

  const requestCancelActiveImport = useCallback(
    async (stream: ActiveImportStream) => {
      const result = await executeCancelActiveImport({ streamId: stream.id });
      if (result.error) {
        const message = userFacingGraphQlErrorMessage(
          result.error,
          t("error.fallback.unableToCancelImport"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
        throw result.error;
      }
      setGlobalStatus(t("queue.importCancelRequested"));
    },
    [executeCancelActiveImport, setGlobalStatus, t],
  );

  return (
    <>
      <ActivityView
        operationPanel={
          locationOperationId ? (
            <LocationOperationPanel
              operationId={locationOperationId}
              onDismiss={clearLocationOperation}
            />
          ) : null
        }
        discs={<OpticalDiscsPanel id="activity-optical-discs" />}
        runningJobs={
          activeTab === "activity" ? (
            <RunningJobsContainer
              canManageSystemSettings={canManageSystemSettings}
            />
          ) : null
        }
        state={{
          queueItems: visibleItems,
          queueLoading: visibleLoading,
          queueRefreshing:
            activeTab === "import" ? importLoading : queueLoading,
          requestRefresh: activeTab === "import" ? refreshImport : refreshQueue,
          queueLoadingMore: visibleLoadingMore,
          queueError: visibleError,
          queueStale:
            activeTab === "activity"
              ? queueStale
              : Boolean(importError && importLastRefreshedAt),
          activeImportStreams,
          onVisibleQueueOffsetChange:
            activeTab === "activity" ? setVisibleQueueOffset : undefined,
          requestManualImport: manualImport.launch,
          requestAssignTitle: async (item) => {
            setAssignTitleItem(item);
          },
          requestIgnore,
          requestRetryImportNow,
          requestSetImportDismissed,
          requestMarkFailed,
          requestIgnoreItems,
          requestPause,
          requestResume,
          requestDelete,
          requestDeleteItems,
          requestCancelActiveImport,
          activeTab,
          sortConfigByTab,
          toggleSort: (tab, nextKey) => {
            if (tab === "activity") {
              return;
            }
            setSortConfigByTab((current) => {
              const currentConfig = current[tab];
              return {
                ...current,
                [tab]:
                  currentConfig.key === nextKey
                    ? {
                        key: nextKey,
                        direction:
                          currentConfig.direction === "ASC" ? "DESC" : "ASC",
                      }
                    : DEFAULT_SORT_CONFIG_BY_TAB[tab].key === nextKey
                      ? DEFAULT_SORT_CONFIG_BY_TAB[tab]
                      : { key: nextKey, direction: "ASC" },
              };
            });
          },
          activityScryerSubmittedOnly,
          toggleActivityScryerSubmittedOnly: () => {
            setActivityScryerSubmittedOnly((current) => !current);
          },
          selectedImportStatuses,
          toggleImportStatus: (status) => {
            setSelectedImportStatuses((current) =>
              status === "DISMISSED"
                ? current.includes("DISMISSED")
                  ? [...IMPORT_ATTENTION_STATUSES]
                  : ["DISMISSED"]
                : toggleSelectedValue(
                    current.filter((value) => value !== "DISMISSED"),
                    status,
                  ),
            );
          },
          selectedActivityStatuses,
          toggleActivityStatus: (status) => {
            setSelectedActivityStatuses((current) =>
              toggleSelectedValue(current, status),
            );
          },
          activityAvailableClients,
          selectedActivityClientIds:
            selectedActivityClientIds ??
            activityAvailableClients.map((client) => client.clientId),
          toggleActivityClientId: (clientId) => {
            setSelectedActivityClientIds((current) =>
              toggleSelectedValue(
                current ??
                  activityAvailableClients.map((client) => client.clientId),
                clientId,
              ),
            );
          },
          visibleHasMore,
          requestMoreItems:
            activeTab === "import" ? loadMoreImport : loadMoreQueue,
        }}
      />
      {manualImport.dialog}
      {passwordRetryDialog}
      <AssignTrackedDownloadTitleDialog
        open={assignTitleItem !== null}
        onOpenChange={(open) => {
          if (!open) {
            setAssignTitleItem(null);
          }
        }}
        queueItem={assignTitleItem}
        onAssign={requestAssignTitle}
      />
    </>
  );
});
