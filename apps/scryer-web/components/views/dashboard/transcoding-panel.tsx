import { useCallback, useState } from "react";
import { Link } from "react-router";
import { useClient } from "urql";

import { DashboardPanelLoad } from "@/components/views/dashboard-view";
import { DashboardPanel, DashboardPanelEmpty } from "./dashboard-panel";
import { DASHBOARD_PANEL_ICONS } from "./dashboard-panel-icons";
import { Badge } from "@/components/ui/badge";
import { Progress } from "@/components/ui/progress";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  activityWaitingTranscodeJobsChangedSubscription,
  dashboardTranscodeCapacityQuery,
  dashboardTranscodeJobsQuery,
  dashboardTranscodeRunEventsSubscription,
} from "@/lib/graphql/queries";
import {
  transcodeWorkersChangedSubscription,
  type TranscodeSettings,
} from "@/lib/graphql/transcoding";
import { useSessionUser } from "@/lib/hooks/use-auth";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import { useRefreshAt } from "@/lib/hooks/use-refresh-at";
import {
  usePageVisible,
  useRefreshOnChange,
} from "@/lib/hooks/use-refresh-on-change";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import { jobSubjectText } from "@/lib/utils/activity-jobs";
import { getProgressBarColor } from "@/lib/utils/activity-utils";
import type { DashboardTier } from "@/lib/utils/dashboard-layout";
import {
  createTranscodeRunFollower,
  dashboardCount,
  dashboardTranscodeCounts,
  TRANSCODE_JOB_STAGE_KEYS,
  TRANSCODE_WAITING_FOR_KEYS,
  transcodePercent,
  withTranscodeProgress,
  type DashboardRunningTranscode,
  type DashboardTranscodeJobs,
  type TranscodeRunEvent,
} from "@/lib/utils/dashboard-transcoding";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { APP_PERMISSIONS, hasAppPermission } from "@/lib/utils/permissions";
import { buildTranscodingPath } from "@/lib/utils/routing";
import { transcodeScheduleStatusText } from "@/lib/utils/transcode-schedule-status";

/** How many running jobs a panel lists. */
const RUNNING_LIMIT: Record<DashboardTier, number> = {
  compact: 3,
  regular: 5,
  expanded: 10,
};

const ID = "dashboard-transcoding";
const COUNT_LINK_CLASS =
  "rounded-sm underline-offset-2 hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)]";

/**
 * The transcode queue at a glance: the jobs that run, how many wait and for
 * what, and what needs a look. Mounted only for a placed panel, and reads
 * nothing while transcoding is off.
 */
export function TranscodingPanel({ tier }: { tier: DashboardTier }) {
  const t = useTranslate();
  if (!useTranscodingAvailable()) {
    return (
      <DashboardPanel
        icon={DASHBOARD_PANEL_ICONS.transcoding}
        title={t("transcoding.title")}
      >
        <DashboardPanelEmpty message={t("dashboard.transcodingOff")} />
      </DashboardPanel>
    );
  }
  return <TranscodingJobs tier={tier} />;
}

function TranscodingJobs({ tier }: { tier: DashboardTier }) {
  const t = useTranslate();
  const client = useClient();
  const visible = usePageVisible();
  // Workers and the schedule belong to the Transcoding page.
  const canManageTranscoding = hasAppPermission(
    useSessionUser(),
    APP_PERMISSIONS.manageCatalogSettings,
  );
  const limit = RUNNING_LIMIT[tier];
  const [summary, setSummary] = useState<DashboardTranscodeJobs | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [follower] = useState(createTranscodeRunFollower);

  const load = useCallback(async () => {
    const result = await client
      .query<{ transcodeSummary: DashboardTranscodeJobs }>(
        dashboardTranscodeJobsQuery,
        { limit: RUNNING_LIMIT.expanded },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (result.error || !result.data) {
      setError(
        userFacingGraphQlErrorMessage(
          result.error,
          t("status.failedToLoad"),
          t,
        ),
      );
      return;
    }
    setSummary(result.data.transcodeSummary);
    setError(null);
  }, [client, t]);

  const read = useRefreshOnChange({
    subscription: activityWaitingTranscodeJobsChangedSubscription,
    requestKey: "waitingTranscodeJobsChanged.dashboardTranscoding",
    refresh: load,
  });

  useDeferredWsSubscription<{ data?: { jobRunEvents?: TranscodeRunEvent } }>({
    enabled: visible,
    requestKey: "jobRunEvents.dashboardTranscoding",
    request: { query: dashboardTranscodeRunEventsSubscription },
    startDelayMs: 0,
    onNext(result) {
      const event = result.data?.jobRunEvents;
      if (!event) return;
      setSummary((current) => current && withTranscodeProgress(current, event));
      if (follower.needsRead(event)) void read();
    },
    onError(cause) {
      console.error("[dashboard-transcoding] subscription error:", cause);
    },
  });

  const counts = summary ? dashboardTranscodeCounts(summary) : null;
  const listed = summary?.runningJobs.slice(0, limit) ?? [];
  const more = counts ? Math.max(0, counts.running - listed.length) : 0;

  return (
    <DashboardPanelLoad
      state={{
        loading: summary === null && error === null,
        ready: summary !== null,
        error,
      }}
    >
      <DashboardPanel
        icon={DASHBOARD_PANEL_ICONS.transcoding}
        title={t("transcoding.title")}
        count={counts?.running}
        linkTo={
          canManageTranscoding ? buildTranscodingPath("settings") : "/activity"
        }
        linkLabel={
          canManageTranscoding ? t("transcoding.title") : t("nav.activity")
        }
        bodyClassName="overflow-y-auto"
      >
        {canManageTranscoding ? <TranscodingCapacity /> : null}
        {summary && counts ? (
          counts.idle ? (
            <DashboardPanelEmpty message={t("dashboard.transcodingEmpty")} />
          ) : (
            <>
              <TranscodingCounts
                queued={counts.queued}
                paused={counts.paused}
                failed={counts.failed}
                waiting={tier === "compact" ? [] : summary.jobs.waiting}
              />
              {listed.length > 0 ? (
                <ul id={selectorId(ID, "running")}>
                  {listed.map((job) => (
                    <RunningTranscodeRow key={job.id} job={job} />
                  ))}
                </ul>
              ) : null}
              {more > 0 ? (
                <p
                  id={selectorId(ID, "more")}
                  className="px-3 py-2 text-[11px] text-[var(--scry-muted)]"
                >
                  <Link to="/activity" className={COUNT_LINK_CLASS}>
                    {t("dashboard.moreRows", { count: more.toLocaleString() })}
                  </Link>
                </p>
              ) : null}
            </>
          )
        ) : null}
      </DashboardPanel>
    </DashboardPanelLoad>
  );
}

function TranscodingCounts({
  queued,
  paused,
  failed,
  waiting,
}: {
  queued: number;
  paused: number;
  failed: number;
  waiting: DashboardTranscodeJobs["jobs"]["waiting"];
}) {
  const t = useTranslate();
  const chips = [
    { key: "queued", count: queued, tone: "neutral" },
    { key: "paused", count: paused, tone: "warning" },
    { key: "failed", count: failed, tone: "negative" },
  ] as const;
  const reasons = waiting.flatMap(({ waitingFor, jobs }) => {
    const key = TRANSCODE_WAITING_FOR_KEYS[waitingFor];
    return key === null ? [] : [{ waitingFor, jobs, key }];
  });
  if (queued + paused + failed === 0) return null;
  return (
    <div className="space-y-1 border-b border-border px-3 py-2">
      <div className="flex flex-wrap items-center gap-1.5">
        {chips.map(({ key, count, tone }) =>
          count > 0 ? (
            <Link
              key={key}
              id={selectorId(ID, key)}
              to="/activity"
              className={COUNT_LINK_CLASS}
            >
              <Badge tone={tone} className="tabular-nums">
                {t(`jobs.status.${key}`)}: {count.toLocaleString()}
              </Badge>
            </Link>
          ) : null,
        )}
      </div>
      {reasons.length > 0 ? (
        <ul
          id={selectorId(ID, "waiting")}
          className="text-[11px] text-[var(--scry-muted)]"
        >
          {reasons.map(({ waitingFor, jobs, key }) => (
            <li key={waitingFor} data-code={waitingFor} className="flex gap-2">
              <span className="min-w-0 flex-1">{t(key)}</span>
              <span className="shrink-0 tabular-nums">
                {dashboardCount(jobs).toLocaleString()}
              </span>
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}

function RunningTranscodeRow({ job }: { job: DashboardRunningTranscode }) {
  const t = useTranslate();
  const name = jobSubjectText(job.subject) ?? t("transcoding.title");
  const percent = transcodePercent(job.progress);
  const stage = t(TRANSCODE_JOB_STAGE_KEYS[job.stage]);
  return (
    <li
      id={selectorId(ID, "job", job.id)}
      data-stage={job.stage}
      className="min-w-0 space-y-1 border-b border-border px-3 py-2 last:border-b-0"
    >
      <div className="flex min-w-0 items-center gap-2">
        <span
          className="min-w-0 flex-1 truncate text-[12px] font-medium text-[var(--scry-ink2)]"
          title={name}
        >
          {name}
        </span>
        <span className="shrink-0 text-[11px] tabular-nums text-[var(--scry-muted)]">
          {percent === null ? stage : `${stage} · ${percent}%`}
        </span>
      </div>
      <Progress
        value={percent ?? 0}
        indeterminate={percent === null}
        aria-label={`${name}: ${stage}`}
        className="h-1.5 bg-muted/90"
        indicatorClassName={getProgressBarColor("downloading")}
      />
    </li>
  );
}

type Capacity = {
  transcodeSettings: Pick<
    TranscodeSettings,
    "allowedNow" | "blockedBy" | "changesAt"
  >;
  transcodeSummary: {
    workers: { online: number | string; offline: number | string };
  };
};

/** Whether encodes may run now, and the workers there are to run them. */
function TranscodingCapacity() {
  const t = useTranslate();
  const client = useClient();
  const dateTimeFormat = useUiDateTimeFormat();
  const [capacity, setCapacity] = useState<Capacity | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    const result = await client
      .query<Capacity>(
        dashboardTranscodeCapacityQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (result.error || !result.data) {
      setError(
        userFacingGraphQlErrorMessage(
          result.error,
          t("status.failedToLoad"),
          t,
        ),
      );
      return;
    }
    setCapacity(result.data);
    setError(null);
  }, [client, t]);

  const read = useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: "transcodeWorkersChanged.dashboardTranscoding",
    refresh: load,
  });
  const changesAt = capacity?.transcodeSettings.changesAt ?? null;
  useRefreshAt(changesAt, read);

  if (error) {
    return (
      <p role="alert" className="px-3 py-2 text-[11px] text-destructive">
        {error}
      </p>
    );
  }
  if (!capacity) return null;
  const { transcodeSettings: settings } = capacity;
  const online = dashboardCount(capacity.transcodeSummary.workers.online);
  const offline = dashboardCount(capacity.transcodeSummary.workers.offline);
  return (
    <div className="flex flex-wrap gap-x-3 gap-y-0.5 border-b border-border px-3 py-2 text-[11px]">
      <span
        id={selectorId(ID, "workers")}
        className={
          online === 0 || offline > 0
            ? "tabular-nums text-[var(--scry-warning-text)]"
            : "tabular-nums text-[var(--scry-muted)]"
        }
      >
        {t("dashboard.transcodingWorkers", {
          online: online.toLocaleString(),
          total: (online + offline).toLocaleString(),
        })}
      </span>
      <span
        id={selectorId(ID, "schedule")}
        data-code={settings.blockedBy ?? undefined}
        className={
          settings.allowedNow
            ? "text-[var(--scry-muted)]"
            : "text-[var(--scry-warning-text)]"
        }
      >
        {transcodeScheduleStatusText(
          settings,
          changesAt ? formatUiDateTime(changesAt, dateTimeFormat) : null,
          t,
        )}
      </span>
    </div>
  );
}
