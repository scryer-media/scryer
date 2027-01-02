import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";

import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import { useTours } from "@/lib/context/tours-context";
import { RunningJobsView } from "@/components/views/activity/running-jobs-view";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { useTranscodingDisabledByEnvironment } from "@/lib/hooks/use-transcoding-available";
import { useFacets } from "@/lib/facets/use-facets";
import {
  activityCancelTranscodeJobMutation,
  cancelJobRunMutation,
  dismissFailedJobRunsMutation,
  pauseJobRunMutation,
  pauseTranscodeJobMutation,
  resumeJobRunMutation,
  resumeTranscodeJobMutation,
  retryTranscodeJobMutation,
} from "@/lib/graphql/mutations";
import {
  activityJobRunEventsSubscription,
  activityRunningJobsQuery,
  activityWaitingTranscodeJobsChangedSubscription,
  activityWaitingTranscodeJobsQuery,
} from "@/lib/graphql/queries";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import {
  applyRunningJobEvent,
  EMPTY_RUNNING_JOBS,
  isUnknownRunningJob,
  jobRunErrorMessage,
  loadedRunningJobs,
  mergeActivityJobRuns,
  normalizeActivityJobRun,
  normalizeActivityJobRuns,
  normalizeWaitingTranscodeJobs,
  transcodeJobErrorMessage,
  type ActivityJobRun,
  type JobRunControl,
  type RunningJobsState,
} from "@/lib/utils/activity-jobs";
import type { Facet } from "@/lib/types";

/** The most undismissed failures loaded at once. */
const FAILED_LIMIT = 100;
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

const SAMPLE_SCANS = {
  MOVIE: "LIBRARY_SCAN_MOVIES",
  SERIES: "LIBRARY_SCAN_SERIES",
  ANIME: "LIBRARY_SCAN_ANIME",
} as const satisfies Record<Facet, string>;

/** The run the tour shows when nothing is running. */
function sampleRun(facet: Facet, startedAt: string): ActivityJobRun | null {
  return normalizeActivityJobRun({
    id: "tour-sample",
    jobKey: SAMPLE_SCANS[facet],
    status: "RUNNING",
    triggerSource: "MANUAL",
    startedAt,
    progress: { done: 1240, total: 3000, unit: "FILES" },
    controls: { cancellable: true },
    longRunning: true,
  });
}

function pageVisible(): boolean {
  return (
    typeof document === "undefined" || document.visibilityState === "visible"
  );
}

/**
 * `read`, one at a time: asked for while one is on its way, it runs once more
 * after it, so a change heard during a read is never lost.
 */
function useSingleRead(read: () => Promise<void>): () => void {
  const readRef = useRef(read);
  useEffect(() => {
    readRef.current = read;
  }, [read]);
  const flight = useRef({ busy: false, again: false });
  return useCallback(() => {
    const state = flight.current;
    if (state.busy) {
      state.again = true;
      return;
    }
    state.busy = true;
    void (async () => {
      try {
        do {
          state.again = false;
          await readRef.current();
        } while (state.again);
      } finally {
        state.busy = false;
      }
    })();
  }, []);
}

/**
 * The jobs people wait for, above the downloads in Activity: the active runs,
 * the transcodes waiting for their first start, and the failures nobody
 * dismissed. Both follow their event streams, which are open while the tab is
 * shown; each start and each reconnect loads once, and nothing polls.
 */
export function RunningJobsContainer({
  canManageSystemSettings,
}: {
  canManageSystemSettings: boolean;
}) {
  const client = useClient();
  const t = useTranslate();
  // Resume and retry act on runs that already exist, so only the host's
  // switch takes them away; hiding transcoding in the web app does not.
  const transcodingAvailable = !useTranscodingDisabledByEnvironment();
  const setGlobalStatus = useGlobalStatus();
  const [visible, setVisible] = useState(pageVisible);
  const [runs, setRuns] = useState<RunningJobsState>(EMPTY_RUNNING_JOBS);
  const [busyRunIds, setBusyRunIds] = useState<ReadonlySet<string>>(
    () => new Set(),
  );
  const [waiting, setWaiting] = useState<{
    count: number;
    jobs: readonly ActivityJobRun[];
    hasMore: boolean;
  }>({ count: 0, jobs: [], hasMore: false });
  // How many waiting jobs to list; none while the list is closed.
  const [waitingLimit, setWaitingLimit] = useState(0);
  const [waitingLoading, setWaitingLoading] = useState(false);

  useEffect(() => {
    const onVisibility = () => setVisible(pageVisible());
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  }, []);

  const reportError = useCallback(
    (error: unknown) =>
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
        { level: "ERROR" },
      ),
    [setGlobalStatus, t],
  );

  // The runs as the last event or load left them, read when an event lands.
  const runsRef = useRef(runs);
  const update = useCallback(
    (change: (current: RunningJobsState) => RunningJobsState) => {
      runsRef.current = change(runsRef.current);
      setRuns(runsRef.current);
    },
    [],
  );
  // What the event stream sent while a load is on its way.
  const duringLoadRef = useRef<ActivityJobRun[] | null>(null);

  const refreshRuns = useSingleRead(
    useCallback(async () => {
      duringLoadRef.current = [];
      const { data, error } = await client
        .query(
          activityRunningJobsQuery,
          { failedLimit: FAILED_LIMIT },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const events = duringLoadRef.current;
      duringLoadRef.current = null;
      if (error) {
        reportError(error);
        return;
      }
      update((current) =>
        loadedRunningJobs(
          current,
          normalizeActivityJobRuns(data?.activeJobRuns),
          normalizeActivityJobRuns(data?.failedJobRuns),
          events,
        ),
      );
    }, [client, reportError, update]),
  );

  const refreshWaiting = useSingleRead(
    useCallback(async () => {
      setWaitingLoading(true);
      const { data, error } = await client
        .query(
          activityWaitingTranscodeJobsQuery,
          {
            limit: Math.max(1, waitingLimit),
            offset: 0,
            withJobs: waitingLimit > 0,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      setWaitingLoading(false);
      if (error) {
        reportError(error);
        return;
      }
      const page = data?.waitingTranscodeJobs;
      setWaiting({
        count: Number(page?.totalCount) || 0,
        jobs: normalizeWaitingTranscodeJobs(page?.jobs),
        hasMore: page?.hasMore === true,
      });
    }, [client, reportError, waitingLimit]),
  );
  // Opening the list, or asking for more of it, reads it.
  useEffect(() => {
    if (waitingLimit > 0) refreshWaiting();
  }, [refreshWaiting, waitingLimit]);

  const applyRun = useCallback(
    (run: ActivityJobRun) => {
      duringLoadRef.current?.push(run);
      // Events do not name the title a new run works on: load it once.
      const unnamed = isUnknownRunningJob(runsRef.current, run);
      update((current) => applyRunningJobEvent(current, run));
      if (unnamed) refreshRuns();
    },
    [refreshRuns, update],
  );

  useDeferredWsSubscription<{ data?: { jobRunEvents?: unknown } }>({
    enabled: visible,
    requestKey: "jobRunEvents.activityRunning",
    request: { query: activityJobRunEventsSubscription },
    startDelayMs: 0,
    onStart: refreshRuns,
    onNext(result) {
      const run = normalizeActivityJobRun(result.data?.jobRunEvents);
      if (run) applyRun(run);
    },
    onError(error) {
      console.error("[running-jobs] subscription error:", error);
    },
  });

  useDeferredWsSubscription<{
    data?: { waitingTranscodeJobsChanged?: unknown };
  }>({
    enabled: visible,
    requestKey: "waitingTranscodeJobsChanged.activityRunning",
    request: { query: activityWaitingTranscodeJobsChangedSubscription },
    startDelayMs: 0,
    onStart: refreshWaiting,
    onNext: refreshWaiting,
    onError(error) {
      console.error("[running-jobs] waiting subscription error:", error);
    },
  });

  const whileBusy = useCallback(
    async (ids: readonly string[], work: () => Promise<void>) => {
      setBusyRunIds((current) => new Set([...current, ...ids]));
      try {
        await work();
      } finally {
        setBusyRunIds((current) => {
          const next = new Set(current);
          for (const id of ids) next.delete(id);
          return next;
        });
      }
    },
    [],
  );

  const onControl = useCallback(
    (run: ActivityJobRun, control: JobRunControl) =>
      void whileBusy([run.id], async () => {
        const { mutation, field } = CONTROL_MUTATIONS[control];
        // A job no run shows yet has its own controls; the queue then says
        // its waiting jobs changed, and they are read again.
        const { data, error } = await client
          .mutation<Record<string, unknown>>(
            run.transcodeJobId === null
              ? mutation
              : WAITING_TRANSCODE_MUTATIONS[control],
            { id: run.transcodeJobId ?? run.id },
          )
          .toPromise();
        if (error) {
          setGlobalStatus(
            jobRunErrorMessage(error, t, t("activity.jobs.controlFailed")),
            { level: "ERROR" },
          );
          return;
        }
        const updated =
          run.transcodeJobId === null
            ? normalizeActivityJobRun(data?.[field])
            : null;
        if (updated) applyRun(updated);
      }),
    [applyRun, client, setGlobalStatus, t, whileBusy],
  );

  const onDismiss = useCallback(
    (dismissed: readonly ActivityJobRun[]) => {
      const ids = dismissed.map((run) => run.id);
      void whileBusy(ids, async () => {
        const { error } = await client
          .mutation(dismissFailedJobRunsMutation, { ids })
          .toPromise();
        if (error) {
          reportError(error);
          return;
        }
        const gone = new Set(ids);
        const more = runsRef.current.failed.length >= FAILED_LIMIT;
        update((current) => ({
          ...current,
          failed: current.failed.filter((run) => !gone.has(run.id)),
          ended: new Set([...current.ended, ...ids]),
        }));
        // Older failures than were loaded may be left.
        if (more) refreshRuns();
      });
    },
    [client, refreshRuns, reportError, update, whileBusy],
  );

  // A retried job is a new job with its own run, so its failure leaves.
  const dateTimeFormat = useUiDateTimeFormat();
  const onRetry = useCallback(
    (run: ActivityJobRun) => {
      const jobId = run.runOfTranscodeJob;
      if (jobId === null) return;
      void whileBusy([run.id], async () => {
        const { error } = await client
          .mutation(retryTranscodeJobMutation, { id: jobId })
          .toPromise();
        if (error) {
          setGlobalStatus(
            transcodeJobErrorMessage(
              error,
              t,
              t("activity.jobs.retryFailed"),
              (value) =>
                formatUiDateTime(value, dateTimeFormat, { fallback: value }),
            ),
            { level: "ERROR" },
          );
          return;
        }
        // The new job uses the transcode profile as it is now.
        setGlobalStatus(t("transcoding.queue.retried"), { level: "SUCCESS" });
        onDismiss([run]);
      });
    },
    [client, dateTimeFormat, onDismiss, setGlobalStatus, t, whileBusy],
  );

  const waitingOpen = waitingLimit > 0;
  const waitingJobs = useMemo(
    () =>
      waitingOpen
        ? mergeActivityJobRuns(runs.active, waiting.jobs).slice(
            runs.active.length,
          )
        : null,
    [runs.active, waiting.jobs, waitingOpen],
  );

  // The tour points here, so it shows a sample when there is nothing to show.
  const facet = useFacets().ids[0];
  const isPreviewed = useTours().shownPanel === "runningJobs";
  const [previewedAt] = useState(() => new Date().toISOString());
  const isEmpty = runs.active.length + runs.failed.length + waiting.count === 0;
  const sample =
    isPreviewed && isEmpty && facet ? sampleRun(facet, previewedAt) : null;

  const view = (
    <RunningJobsView
      state={{
        activeRuns: sample ? [sample] : runs.active,
        waitingCount: waiting.count,
        waitingJobs,
        waitingHasMore: waiting.hasMore && waitingLimit < WAITING_MAX_PAGE,
        waitingLoading,
        onToggleWaiting: () =>
          setWaitingLimit(waitingOpen ? 0 : WAITING_PAGE_SIZE),
        onLoadMoreWaiting: () =>
          setWaitingLimit((limit) =>
            Math.min(WAITING_MAX_PAGE, limit + WAITING_PAGE_SIZE),
          ),
        failedRuns: runs.failed,
        busyRunIds,
        canManageSystemSettings,
        transcodingAvailable,
        onControl,
        onDismiss,
        onRetry,
      }}
    />
  );
  return sample ? <div inert>{view}</div> : view;
}
