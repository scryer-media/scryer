import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";

import {
  ActivityJobsView,
  type ActivityJobsViewState,
} from "@/components/views/activity/activity-jobs-view";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import {
  activityCancelTranscodeJobMutation,
  cancelJobRunMutation,
  pauseJobRunMutation,
  pauseTranscodeJobMutation,
  resumeJobRunMutation,
  resumeTranscodeJobMutation,
} from "@/lib/graphql/mutations";
import {
  activityActiveJobRunsQuery,
  activityJobRunEventsSubscription,
  activityJobRunHistoryQuery,
  activityWaitingTranscodeJobsChangedSubscription,
  activityWaitingTranscodeJobsQuery,
} from "@/lib/graphql/queries";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import { useServiceStatuses } from "@/lib/hooks/use-service-statuses";
import {
  activityJobHistoryCursor,
  activityJobHistoryFilter,
  activityJobRunEnded,
  applyActivityJobEvent,
  applyWaitingTranscodePage,
  EMPTY_ACTIVITY_JOB_FILTERS,
  jobRunErrorMessage,
  matchesActivityJobFilters,
  mergeActivityJobRuns,
  normalizeActivityJobRun,
  normalizeActivityJobRuns,
  normalizeWaitingTranscodeJobs,
  readThenCatchUp,
  type ActivityJobFilters,
  type ActivityJobRun,
  type ActivityJobsState,
  type JobRunControl,
} from "@/lib/utils/activity-jobs";

const HISTORY_PAGE_SIZE = 25;
const WAITING_PAGE_SIZE = 25;
/** The server's most waiting transcode jobs in one read. */
const WAITING_MAX_PAGE = 500;

const CONTROL_MUTATIONS: Record<
  JobRunControl,
  { mutation: string; field: string }
> = {
  cancel: { mutation: cancelJobRunMutation, field: "cancelJobRun" },
  pause: { mutation: pauseJobRunMutation, field: "pauseJobRun" },
  resume: { mutation: resumeJobRunMutation, field: "resumeJobRun" },
};

/** The controls of a transcode job no run shows yet. */
const WAITING_TRANSCODE_MUTATIONS: Record<JobRunControl, string> = {
  cancel: activityCancelTranscodeJobMutation,
  pause: pauseTranscodeJobMutation,
  resume: resumeTranscodeJobMutation,
};

function pageVisible(): boolean {
  return (
    typeof document === "undefined" || document.visibilityState === "visible"
  );
}

/**
 * Jobs in Activity: the background services and what each is doing, the runs
 * going on now with their controls, and ended runs newest first. Runs follow
 * the job-run event stream and services the service event stream; nothing
 * polls. History and services are listed only for callers who manage system
 * settings, as the server requires.
 *
 * A transcode job is a run from its first start. Before that it is read a
 * page at a time from the transcode queue and listed after the runs. The
 * page is read again when the queue says its waiting jobs changed, and once
 * on return to a hidden tab, whose change stream is closed meanwhile.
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
  const transcodingAvailable = useTranscodingAvailable();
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
  const [visible, setVisible] = useState(pageVisible);
  const [waiting, setWaiting] = useState<ActivityJobRun[]>([]);
  const [waitingHasMore, setWaitingHasMore] = useState(false);
  const [waitingLoading, setWaitingLoading] = useState(false);
  const waitingShown = filters.kind === null || filters.kind === "TRANSCODE";
  // How many waiting jobs are shown, so a refresh reads them all back in one
  // page; only the newest waiting read may land; a change while one is read
  // reads again once it lands.
  const waitingCountRef = useRef(0);
  const waitingRequestRef = useRef(0);
  const waitingInFlightRef = useRef(false);
  const waitingAgainRef = useRef(false);
  useEffect(() => {
    waitingCountRef.current = waiting.length;
  }, [waiting]);
  useEffect(() => {
    const onVisibility = () => setVisible(pageVisible());
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  }, []);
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

  const loadWaiting = useCallback(
    async (offset: number, limit: number) => {
      const request = ++waitingRequestRef.current;
      waitingInFlightRef.current = true;
      setWaitingLoading(true);
      try {
        const { data, error } = await client
          .query(
            activityWaitingTranscodeJobsQuery,
            { limit, offset },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (request !== waitingRequestRef.current) return;
        setWaitingLoading(false);
        if (error) {
          reportError(error);
          return;
        }
        const page = data?.waitingTranscodeJobs;
        const jobs = normalizeWaitingTranscodeJobs(page?.jobs);
        setWaitingHasMore(page?.hasMore === true);
        setWaiting((current) =>
          applyWaitingTranscodePage(current, jobs, offset),
        );
      } finally {
        if (request === waitingRequestRef.current) {
          waitingInFlightRef.current = false;
        }
      }
    },
    [client, reportError],
  );

  // Read back every waiting job shown, in one page.
  const refreshWaiting = useCallback(async () => {
    if (waitingInFlightRef.current) {
      waitingAgainRef.current = true;
      return;
    }
    do {
      waitingAgainRef.current = false;
      await loadWaiting(
        0,
        Math.min(
          WAITING_MAX_PAGE,
          Math.max(WAITING_PAGE_SIZE, waitingCountRef.current),
        ),
      );
    } while (waitingAgainRef.current);
  }, [loadWaiting]);

  useEffect(() => {
    if (waitingShown) return;
    // Nothing waiting is shown: drop it and any read on its way.
    waitingRequestRef.current += 1;
    waitingInFlightRef.current = false;
    waitingAgainRef.current = false;
    setWaiting([]);
    setWaitingHasMore(false);
    setWaitingLoading(false);
  }, [waitingShown]);

  // Open while the tab is shown; each start, the first included, and each
  // reconnect reads the page, which covers what changed while it was closed.
  useDeferredWsSubscription<{
    data?: { waitingTranscodeJobsChanged?: unknown };
  }>({
    enabled: waitingShown && visible,
    requestKey: "waitingTranscodeJobsChanged.activityJobs",
    request: { query: activityWaitingTranscodeJobsChangedSubscription },
    startDelayMs: 0,
    onStart() {
      void refreshWaiting();
    },
    onNext() {
      void refreshWaiting();
    },
    onError(error) {
      console.error(
        "[activity-jobs] waiting transcode subscription error:",
        error,
      );
    },
  });

  // A change heard while this page was read is read back once it lands.
  const onLoadMoreWaiting = useCallback(() => {
    if (waitingInFlightRef.current) return;
    void readThenCatchUp(
      () => loadWaiting(waitingCountRef.current, WAITING_PAGE_SIZE),
      () => waitingAgainRef.current,
      refreshWaiting,
    );
  }, [loadWaiting, refreshWaiting]);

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
      setBusyRunIds((current) => new Set(current).add(run.id));
      try {
        if (run.transcodeJobId !== null) {
          // A job no run shows yet: its own controls. The queue says its
          // waiting jobs changed, and the page is read again.
          const { error } = await client
            .mutation(WAITING_TRANSCODE_MUTATIONS[control], {
              id: run.transcodeJobId,
            })
            .toPromise();
          if (error) {
            setGlobalStatus(
              jobRunErrorMessage(error, t, t("activity.jobs.controlFailed")),
              { level: "ERROR" },
            );
          }
          return;
        }
        const { mutation, field } = CONTROL_MUTATIONS[control];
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
      mergeActivityJobRuns(runs.active, waiting).filter(
        (run) =>
          !activityJobRunEnded(run) && matchesActivityJobFilters(run, filters),
      ),
    [filters, runs.active, waiting],
  );

  const state: ActivityJobsViewState = {
    services: showHistory ? (services ?? []) : null,
    activeRuns,
    activeLoading,
    waitingHasMore: waitingShown && waitingHasMore,
    waitingLoading,
    onLoadMoreWaiting,
    history: historyShown ? runs.history : null,
    historyLoading,
    historyHasMore,
    filters,
    busyRunIds,
    canManageSystemSettings,
    transcodingAvailable,
    onFiltersChange: setFilters,
    onLoadMore,
    onControl: (run, control) => void onControl(run, control),
  };
  return <ActivityJobsView state={state} />;
});
