import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";

import {
  ActivityJobsView,
  type ActivityJobsViewState,
} from "@/components/views/activity/activity-jobs-view";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  cancelJobRunMutation,
  pauseJobRunMutation,
  resumeJobRunMutation,
} from "@/lib/graphql/mutations";
import {
  activityActiveJobRunsQuery,
  activityJobRunEventsSubscription,
  activityJobRunHistoryQuery,
} from "@/lib/graphql/queries";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import { useServiceStatuses } from "@/lib/hooks/use-service-statuses";
import {
  activityJobHistoryCursor,
  activityJobHistoryFilter,
  activityJobRunEnded,
  applyActivityJobEvent,
  EMPTY_ACTIVITY_JOB_FILTERS,
  jobRunErrorMessage,
  matchesActivityJobFilters,
  normalizeActivityJobRun,
  normalizeActivityJobRuns,
  type ActivityJobFilters,
  type ActivityJobRun,
  type ActivityJobsState,
  type JobRunControl,
} from "@/lib/utils/activity-jobs";

const HISTORY_PAGE_SIZE = 25;

const CONTROL_MUTATIONS: Record<
  JobRunControl,
  { mutation: string; field: string }
> = {
  cancel: { mutation: cancelJobRunMutation, field: "cancelJobRun" },
  pause: { mutation: pauseJobRunMutation, field: "pauseJobRun" },
  resume: { mutation: resumeJobRunMutation, field: "resumeJobRun" },
};

/**
 * Jobs in Activity: the background services and what each is doing, the runs
 * going on now with their controls, and ended runs newest first. Runs follow
 * the job-run event stream and services the service event stream; nothing
 * polls. History and services are listed only for callers who manage system
 * settings, as the server requires.
 */
export const ActivityJobsContainer = memo(function ActivityJobsContainer({
  showHistory,
  canManageSystemSettings,
}: {
  showHistory: boolean;
  /** Whether the viewer may cancel runs shared by every user. */
  canManageSystemSettings: boolean;
}) {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const services = useServiceStatuses(showHistory);
  const [filters, setFilters] = useState<ActivityJobFilters>(
    EMPTY_ACTIVITY_JOB_FILTERS,
  );
  const [runs, setRuns] = useState<ActivityJobsState>({
    active: [],
    history: [],
  });
  const [activeLoading, setActiveLoading] = useState(true);
  const [historyLoading, setHistoryLoading] = useState(false);
  const [historyHasMore, setHistoryHasMore] = useState(false);
  const [busyRunIds, setBusyRunIds] = useState<ReadonlySet<string>>(
    () => new Set(),
  );
  const historyFilter = useMemo(
    () => (showHistory ? activityJobHistoryFilter(filters) : null),
    [filters, showHistory],
  );
  const historyShown = historyFilter !== null;
  // The event stream reads the filters as they are when an event lands.
  const filtersRef = useRef({ filters, historyShown });
  useEffect(() => {
    filtersRef.current = { filters, historyShown };
  }, [filters, historyShown]);
  // Only the newest history request may land; an older one answers filters
  // that are no longer chosen.
  const historyRequestRef = useRef(0);

  const reportError = useCallback(
    (error: unknown) =>
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
        { level: "ERROR" },
      ),
    [setGlobalStatus, t],
  );

  useEffect(() => {
    let cancelled = false;
    void client
      .query(activityActiveJobRunsQuery, {}, { requestPolicy: "network-only" })
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) return;
        setActiveLoading(false);
        if (error) {
          reportError(error);
          return;
        }
        const loaded = normalizeActivityJobRuns(data?.activeJobRuns);
        // Events that arrived while this loaded are newer than the load.
        setRuns((current) => {
          const known = new Set(current.active.map((run) => run.id));
          const ended = new Set(current.history.map((run) => run.id));
          const added = loaded.filter(
            (run) => !known.has(run.id) && !ended.has(run.id),
          );
          return added.length === 0
            ? current
            : {
                ...current,
                active: [...current.active, ...added].sort((left, right) =>
                  left.startedAt.localeCompare(right.startedAt),
                ),
              };
        });
      });
    return () => {
      cancelled = true;
    };
  }, [client, reportError]);

  const loadHistory = useCallback(
    async (before: { startedAt: string; id: string } | null) => {
      const request = ++historyRequestRef.current;
      if (historyFilter === null) return;
      setHistoryLoading(true);
      const { data, error } = await client
        .query(
          activityJobRunHistoryQuery,
          {
            limit: HISTORY_PAGE_SIZE,
            filter: historyFilter,
            ...(before ? { before } : {}),
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (request !== historyRequestRef.current) return;
      setHistoryLoading(false);
      if (error) {
        reportError(error);
        return;
      }
      const page = normalizeActivityJobRuns(data?.recentJobRuns);
      setHistoryHasMore(page.length === HISTORY_PAGE_SIZE);
      setRuns((current) => {
        const base = before ? current.history : [];
        const seen = new Set(base.map((run) => run.id));
        return {
          ...current,
          history: [...base, ...page.filter((run) => !seen.has(run.id))],
        };
      });
    },
    [client, historyFilter, reportError],
  );

  useEffect(() => {
    setRuns((current) => ({ ...current, history: [] }));
    setHistoryHasMore(false);
    void loadHistory(null);
  }, [loadHistory]);

  const onLoadMore = useCallback(() => {
    void loadHistory(activityJobHistoryCursor(runs.history));
  }, [loadHistory, runs.history]);

  const applyRun = useCallback((run: ActivityJobRun) => {
    const { filters: current, historyShown: shown } = filtersRef.current;
    setRuns((state) => applyActivityJobEvent(state, run, current, shown));
  }, []);

  useDeferredWsSubscription<{ data?: { jobRunEvents?: unknown } }>({
    requestKey: "jobRunEvents.activityJobs",
    request: { query: activityJobRunEventsSubscription },
    onNext(result) {
      const run = normalizeActivityJobRun(result.data?.jobRunEvents);
      if (run) applyRun(run);
    },
    onError(error) {
      console.error("[activity-jobs] subscription error:", error);
    },
  });

  const onControl = useCallback(
    async (run: ActivityJobRun, control: JobRunControl) => {
      const { mutation, field } = CONTROL_MUTATIONS[control];
      setBusyRunIds((current) => new Set(current).add(run.id));
      try {
        const { data, error } = await client
          .mutation(mutation, { id: run.id })
          .toPromise();
        if (error) {
          setGlobalStatus(
            jobRunErrorMessage(error, t, t("activity.jobs.controlFailed")),
            { level: "ERROR" },
          );
          return;
        }
        const updated = normalizeActivityJobRun(
          (data as Record<string, unknown> | undefined)?.[field],
        );
        if (updated) applyRun(updated);
      } finally {
        setBusyRunIds((current) => {
          const next = new Set(current);
          next.delete(run.id);
          return next;
        });
      }
    },
    [applyRun, client, setGlobalStatus, t],
  );

  const activeRuns = useMemo(
    () =>
      runs.active.filter(
        (run) =>
          !activityJobRunEnded(run) && matchesActivityJobFilters(run, filters),
      ),
    [filters, runs.active],
  );

  const state: ActivityJobsViewState = {
    services: showHistory ? (services ?? []) : null,
    activeRuns,
    activeLoading,
    history: historyShown ? runs.history : null,
    historyLoading,
    historyHasMore,
    filters,
    busyRunIds,
    canManageSystemSettings,
    onFiltersChange: setFilters,
    onLoadMore,
    onControl: (run, control) => void onControl(run, control),
  };
  return <ActivityJobsView state={state} />;
});
