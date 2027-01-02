import { memo, useMemo, useState } from "react";
import { ChevronRight, Pause, Play, RotateCcw, XCircle } from "lucide-react";
import { Link, useNavigate } from "react-router";

import { OpticalWorkerSaid } from "@/components/views/optical/optical-read-failure";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuAsk,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import { Progress } from "@/components/ui/progress";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { jobRunDisplayName } from "@/lib/i18n/native-jobs";
import type { JobRunStatus } from "@/lib/types";
import { cn } from "@/lib/utils";
import {
  formatMediaTime,
  JOB_RUN_STATUS_KEYS,
  JOB_TRIGGER_SOURCE_KEYS,
  jobRunCancelOffered,
  jobRunOutcomeText,
  jobRunWorkerSaid,
  jobRunPhaseKey,
  jobRunRetryOffered,
  jobRunResumeOffered,
  jobRunSourceText,
  jobRunWaitingText,
  jobSubjectText,
  type ActivityJobRun,
  type JobProgressUnit,
  type JobRunControl,
} from "@/lib/utils/activity-jobs";
import { formatByteCount } from "@/lib/utils/byte-size";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";

type Translate = ReturnType<typeof useTranslate>;

/** How many failures show before the rest are asked for. */
const FAILURES_SHOWN = 3;

/** One row: a card on a narrow block, columns on a wide one. */
const ROW_CLASS =
  "grid grid-cols-[minmax(0,1fr)_auto] items-start gap-x-4 gap-y-2 px-3 py-2.5 @min-[56rem]/running:grid-cols-[6.5rem_minmax(0,1fr)_minmax(0,18rem)_14rem] @min-[56rem]/running:items-center";
const STATUS_CLASS =
  "col-start-2 row-start-1 justify-self-end @min-[56rem]/running:col-start-1 @min-[56rem]/running:justify-self-start";
const NAME_CLASS =
  "col-start-1 row-start-1 min-w-0 @min-[56rem]/running:col-start-2";
const FULL_CLASS = "col-span-2 min-w-0 @min-[56rem]/running:col-span-1";
const ACTIONS_CLASS =
  "flex flex-wrap gap-2 @min-[56rem]/running:col-start-4 @min-[56rem]/running:justify-end";

/** Rows with actions; a job that offers none keeps the browser's menu. */
const ACTIVE_JOB_SELECTOR = "[data-active-job-id]";
const FAILED_JOB_SELECTOR = "[data-failed-job-id]";
const JOB_MENU_ITEMS = {
  items: `${ACTIVE_JOB_SELECTOR}, ${FAILED_JOB_SELECTOR}`,
};
/** The control on a row that takes focus back when its menu closes. */
const ROW_CONTROL_SELECTOR = "a[href], button:not(:disabled)";

export type RunningJobsViewState = {
  /** Active runs, oldest first. */
  activeRuns: readonly ActivityJobRun[];
  /** How many transcode jobs wait for their first start. */
  waitingCount: number;
  /** The waiting jobs, or null while the list is closed. */
  waitingJobs: readonly ActivityJobRun[] | null;
  waitingHasMore: boolean;
  waitingLoading: boolean;
  onToggleWaiting: () => void;
  onLoadMoreWaiting: () => void;
  /** Failures nobody dismissed, newest first. */
  failedRuns: readonly ActivityJobRun[];
  busyRunIds: ReadonlySet<string>;
  /**
   * Whether the viewer manages system settings: who may cancel shared runs
   * and open a run in System > Jobs.
   */
  canManageSystemSettings: boolean;
  /** Whether transcoding is offered, for a paused transcode run's resume. */
  transcodingAvailable: boolean;
  onControl: (run: ActivityJobRun, control: JobRunControl) => void;
  onDismiss: (runs: readonly ActivityJobRun[]) => void;
  /** Queue a failed or cancelled transcode run's job again. */
  onRetry: (run: ActivityJobRun) => void;
};

function statusTone(
  status: JobRunStatus,
): "neutral" | "positive" | "warning" | "negative" | "info" {
  switch (status) {
    case "COMPLETED":
      return "positive";
    case "WARNING":
    case "PAUSED":
    case "CANCELLING":
      return "warning";
    case "FAILED":
      return "negative";
    case "CANCELLED":
      return "neutral";
    default:
      return "info";
  }
}

const PROGRESS_KEYS: Readonly<
  Record<JobProgressUnit, { done: string; of: string }>
> = {
  ITEMS: {
    done: "activity.jobs.progressDone.items",
    of: "activity.jobs.progress.items",
  },
  FILES: {
    done: "activity.jobs.progressDone.files",
    of: "activity.jobs.progress.files",
  },
  TITLES: {
    done: "activity.jobs.progressDone.titles",
    of: "activity.jobs.progress.titles",
  },
  BYTES: {
    done: "activity.jobs.progressDone.bytes",
    of: "activity.jobs.progress.bytes",
  },
  FRAMES: {
    done: "activity.jobs.progressDone.frames",
    of: "activity.jobs.progress.frames",
  },
  SECONDS: {
    done: "activity.jobs.progressDone.seconds",
    of: "activity.jobs.progress.seconds",
  },
};

function formatProgressValue(value: number, unit: JobProgressUnit): string {
  switch (unit) {
    case "BYTES":
      return formatByteCount(value);
    case "SECONDS":
      return formatMediaTime(value);
    default:
      return value.toLocaleString();
  }
}

function progressText(run: ActivityJobRun, t: Translate): string | null {
  const { done, total, unit } = run.progress;
  if (done === null || unit === null) return null;
  const format = (value: number) => formatProgressValue(value, unit);
  const keys = PROGRESS_KEYS[unit];
  return total === null
    ? t(keys.done, { done: format(done) })
    : t(keys.of, { done: format(done), total: format(total) });
}

function progressPercent(run: ActivityJobRun): number | null {
  const { done, total } = run.progress;
  if (done === null || total === null || total <= 0) return null;
  return Math.min(100, (done / total) * 100);
}

function jobRunName(run: ActivityJobRun, t: Translate): string {
  const subject = jobSubjectText(run.subject);
  const name = jobRunDisplayName(run, t);
  return subject ? `${name} · ${subject}` : name;
}

/** Where a failed run opens in System > Jobs. */
function failedJobHref(run: ActivityJobRun): string {
  return `/system/jobs?job=${encodeURIComponent(run.jobKey)}&jobRun=${encodeURIComponent(run.id)}`;
}

/** Which controls an active job's row offers, as buttons and in its menu. */
function activeJobControls(
  run: ActivityJobRun,
  canManageSystemSettings: boolean,
  transcodingAvailable: boolean,
) {
  const paused = run.status === "PAUSED";
  const cancelling = run.status === "CANCELLING";
  return {
    pause: run.controls.pausable && !paused && !cancelling,
    resume: jobRunResumeOffered(run, transcodingAvailable) && paused,
    cancel: jobRunCancelOffered(run, canManageSystemSettings) && !cancelling,
  };
}

function JobName({ run }: { run: ActivityJobRun }) {
  const t = useTranslate();
  const subject = jobSubjectText(run.subject);
  return (
    <div className="break-words text-sm font-medium text-[var(--scry-ink2)]">
      {jobRunDisplayName(run, t)}
      {subject && (
        <span className="font-normal text-[var(--scry-body)]">
          {" · "}
          {subject}
        </span>
      )}
    </div>
  );
}

const ActiveJobRow = memo(function ActiveJobRow({
  run,
  busy,
  canManageSystemSettings,
  transcodingAvailable,
  onControl,
}: {
  run: ActivityJobRun;
  busy: boolean;
  canManageSystemSettings: boolean;
  transcodingAvailable: boolean;
  onControl: RunningJobsViewState["onControl"];
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const time = (value: string) =>
    formatUiDateTime(value, dateTimeFormat, { fallback: value });
  const percent = progressPercent(run);
  const progress = progressText(run, t);
  const phaseKey = jobRunPhaseKey(run.progress.phase);
  const paused = run.status === "PAUSED";
  const cancelling = run.status === "CANCELLING";
  // A transcode job no run shows yet has not started anywhere.
  const notStarted = run.transcodeJobId !== null;
  const rowId = selectorId("running-job", run.id);
  const progressDetail = [phaseKey ? t(phaseKey) : null, progress]
    .filter((part) => part !== null)
    .join(" · ");
  const showProgress = !notStarted && (progress !== null || !paused);
  const {
    pause: showPause,
    resume: showResume,
    cancel: showCancel,
  } = activeJobControls(run, canManageSystemSettings, transcodingAvailable);
  const hasActions = showPause || showResume || showCancel;
  const details = [
    [
      notStarted
        ? null
        : run.worker
          ? t("activity.jobs.runsOnWorker", { worker: run.worker })
          : t("activity.jobs.runsInScryer"),
      t(JOB_TRIGGER_SOURCE_KEYS[run.triggerSource]),
      t(notStarted ? "activity.jobs.queuedAt" : "jobs.startedAt", {
        value: time(run.startedAt),
      }),
    ]
      .filter((part) => part !== null)
      .join(" · "),
    jobRunWaitingText(run, t, time),
    jobRunSourceText(run, t),
  ].filter((line) => line !== null);
  return (
    <li
      id={rowId}
      data-status={run.status}
      data-active-job-id={hasActions ? run.id : undefined}
      className={cn(ROW_CLASS, hasActions && ITEM_MENU_HOLD_CLASS)}
    >
      <div className={STATUS_CLASS}>
        <Badge tone={statusTone(run.status)}>
          {t(JOB_RUN_STATUS_KEYS[run.status])}
        </Badge>
      </div>
      <div className={NAME_CLASS}>
        <JobName run={run} />
        {details.map((line) => (
          <p
            key={line}
            className="mt-0.5 break-words text-xs text-muted-foreground"
          >
            {line}
          </p>
        ))}
      </div>
      {showProgress && (
        <div
          className={cn(
            FULL_CLASS,
            "space-y-1 pt-1.5 @min-[56rem]/running:col-start-3",
          )}
        >
          <Progress
            value={percent ?? 0}
            indeterminate={percent === null && !paused && !cancelling}
            className="h-1.5"
          />
          {(progressDetail || run.progress.estimatedFinishAt) && (
            <div className="flex flex-wrap justify-between gap-x-2 text-xs text-muted-foreground">
              {progressDetail && <span>{progressDetail}</span>}
              {run.progress.estimatedFinishAt && !paused && (
                <span>
                  {t("activity.jobs.finishesAt", {
                    value: time(run.progress.estimatedFinishAt),
                  })}
                </span>
              )}
            </div>
          )}
        </div>
      )}
      {hasActions && (
        <div className={cn(FULL_CLASS, ACTIONS_CLASS)}>
          {showPause && (
            <Button
              id={`${rowId}-pause`}
              variant="outline"
              size="sm"
              disabled={busy}
              onClick={() => onControl(run, "pause")}
            >
              <Pause aria-hidden="true" />
              {t("activity.jobs.pause")}
            </Button>
          )}
          {showResume && (
            <Button
              id={`${rowId}-resume`}
              variant="outline"
              size="sm"
              disabled={busy}
              onClick={() => onControl(run, "resume")}
            >
              <Play aria-hidden="true" />
              {t("activity.jobs.resume")}
            </Button>
          )}
          {showCancel && (
            <Button
              id={`${rowId}-cancel`}
              variant={notStarted ? "outline" : "destructive"}
              size="sm"
              disabled={busy}
              onClick={() => onControl(run, "cancel")}
            >
              <XCircle aria-hidden="true" />
              {t("activity.jobs.cancel")}
            </Button>
          )}
        </div>
      )}
    </li>
  );
});

const FailedJobRow = memo(function FailedJobRow({
  run,
  busy,
  canOpenRun,
  canRetry,
  onDismiss,
  onRetry,
}: {
  run: ActivityJobRun;
  busy: boolean;
  canOpenRun: boolean;
  canRetry: boolean;
  onDismiss: RunningJobsViewState["onDismiss"];
  onRetry: RunningJobsViewState["onRetry"];
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const reason =
    jobRunOutcomeText(run, t, (value) =>
      formatUiDateTime(value, dateTimeFormat, { fallback: value }),
    ) ??
    run.errorText ??
    run.summaryText;
  const workerSaid = jobRunWorkerSaid(run);
  const endedAt = run.completedAt ?? run.startedAt;
  const rowId = selectorId("failed-job", run.id);
  return (
    <li
      id={rowId}
      data-status={run.status}
      data-failed-job-id={run.id}
      className={cn(ROW_CLASS, ITEM_MENU_HOLD_CLASS)}
    >
      <div className={STATUS_CLASS}>
        <Badge tone={statusTone(run.status)}>
          {t(JOB_RUN_STATUS_KEYS[run.status])}
        </Badge>
      </div>
      <div className={cn(NAME_CLASS, "@min-[56rem]/running:col-span-2")}>
        <JobName run={run} />
        {reason && (
          <p className="mt-0.5 break-words text-xs text-[var(--scry-danger-text)]">
            {reason}
          </p>
        )}
        {workerSaid && (
          <OpticalWorkerSaid id={`${rowId}-worker-said`}>
            {workerSaid}
          </OpticalWorkerSaid>
        )}
        <p className="mt-0.5 text-xs text-muted-foreground">
          {formatUiDateTime(endedAt, dateTimeFormat, { fallback: endedAt })}
        </p>
      </div>
      <div className={cn(FULL_CLASS, ACTIONS_CLASS)}>
        {canRetry && (
          <Button
            id={`${rowId}-retry`}
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => onRetry(run)}
          >
            <RotateCcw aria-hidden="true" />
            {t("label.retry")}
          </Button>
        )}
        {canOpenRun && (
          <Button asChild variant="outline" size="sm">
            <Link id={`${rowId}-open`} to={failedJobHref(run)}>
              {t("activity.running.openRun")}
            </Link>
          </Button>
        )}
        <Button
          id={`${rowId}-dismiss`}
          variant="outline"
          size="sm"
          disabled={busy}
          onClick={() => onDismiss([run])}
        >
          {t("label.dismiss")}
        </Button>
      </div>
    </li>
  );
});

/**
 * What Scryer is working on, above the downloads: long-running jobs with
 * their progress and controls, the transcodes waiting as one line, and the
 * jobs that failed until someone dismisses them. Nothing to say, nothing
 * shown.
 */
export const RunningJobsView = memo(function RunningJobsView({
  state,
}: {
  state: RunningJobsViewState;
}) {
  const t = useTranslate();
  const [allFailures, setAllFailures] = useState(false);
  const {
    activeRuns,
    waitingCount,
    waitingJobs,
    waitingHasMore,
    waitingLoading,
    onToggleWaiting,
    onLoadMoreWaiting,
    failedRuns,
    busyRunIds,
    canManageSystemSettings,
    transcodingAvailable,
    onControl,
    onDismiss,
    onRetry,
  } = state;
  const navigate = useNavigate();
  const itemMenu = useItemMenu();
  const activeJobsById = useMemo(
    () =>
      new Map(
        [...activeRuns, ...(waitingJobs ?? [])].map((run) => [run.id, run]),
      ),
    [activeRuns, waitingJobs],
  );
  const failedJobsById = useMemo(
    () => new Map(failedRuns.map((run) => [run.id, run])),
    [failedRuns],
  );
  const activeJobEntries = (run: ActivityJobRun): ItemMenuEntry[] => {
    const controls = activeJobControls(
      run,
      canManageSystemSettings,
      transcodingAvailable,
    );
    const disabled = busyRunIds.has(run.id);
    const entries: ItemMenuEntry[] = [];
    if (controls.pause) {
      entries.push({
        kind: "action",
        id: "pause",
        label: t("activity.jobs.pause"),
        icon: Pause,
        disabled,
        onSelect: () => onControl(run, "pause"),
      });
    }
    if (controls.resume) {
      entries.push({
        kind: "action",
        id: "resume",
        label: t("activity.jobs.resume"),
        icon: Play,
        disabled,
        onSelect: () => onControl(run, "resume"),
      });
    }
    if (controls.cancel) {
      // Only a job that has started loses work, as its button's tone says.
      const started = run.transcodeJobId === null;
      if (started && entries.length > 0) entries.push({ kind: "separator" });
      entries.push({
        kind: "action",
        id: "cancel",
        label: t("activity.jobs.cancel"),
        icon: XCircle,
        tone: started ? "danger" : "default",
        disabled,
        onSelect: () => onControl(run, "cancel"),
      });
    }
    return entries;
  };
  const failedJobEntries = (run: ActivityJobRun): ItemMenuEntry[] => {
    const disabled = busyRunIds.has(run.id);
    const entries: ItemMenuEntry[] = [];
    if (
      jobRunRetryOffered(run, canManageSystemSettings, transcodingAvailable)
    ) {
      entries.push({
        kind: "action",
        id: "retry",
        label: t("label.retry"),
        icon: RotateCcw,
        disabled,
        onSelect: () => onRetry(run),
      });
    }
    if (canManageSystemSettings) {
      entries.push({
        kind: "action",
        id: "open-run",
        label: t("activity.running.openRun"),
        onSelect: () => void navigate(failedJobHref(run)),
      });
    }
    entries.push({
      kind: "action",
      id: "dismiss",
      label: t("label.dismiss"),
      disabled,
      onSelect: () => onDismiss([run]),
    });
    return entries;
  };
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    const row = ask.target.closest<HTMLElement>(JOB_MENU_ITEMS.items);
    if (!row) return;
    const active = activeJobsById.get(row.dataset.activeJobId ?? "");
    const failed = failedJobsById.get(row.dataset.failedJobId ?? "");
    const run = active ?? failed;
    if (!run) return;
    const name = jobRunName(run, t);
    itemMenu.open({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      heading: name,
      label: t("title.menuActionsFor", { name }),
      entries: active ? activeJobEntries(run) : failedJobEntries(run),
      opener: row.querySelector<HTMLElement>(ROW_CONTROL_SELECTOR),
    });
  }, JOB_MENU_ITEMS);
  if (activeRuns.length + waitingCount + failedRuns.length === 0) return null;
  const failures = allFailures
    ? failedRuns
    : failedRuns.slice(0, FAILURES_SHOWN);
  const hiddenFailures = failedRuns.length - failures.length;
  return (
    <section
      id="activity-running-jobs"
      className="@container/running mb-6 min-w-0"
    >
      <div className="mb-2 flex min-h-7 flex-wrap items-center gap-2">
        <h2 className="text-[15px] font-semibold text-[var(--scry-ink2)]">
          {t("activity.running.title")}
        </h2>
        {activeRuns.length > 0 && (
          <span className="rounded-full bg-muted px-2 py-0.5 text-xs font-medium tabular-nums text-muted-foreground">
            {activeRuns.length.toLocaleString()}
          </span>
        )}
      </div>
      {itemMenu.element}
      <ul
        {...menuGesture}
        className="divide-y divide-border/60 overflow-hidden rounded-xl border border-border/60"
      >
        {activeRuns.map((run) => (
          <ActiveJobRow
            key={run.id}
            run={run}
            busy={busyRunIds.has(run.id)}
            canManageSystemSettings={canManageSystemSettings}
            transcodingAvailable={transcodingAvailable}
            onControl={onControl}
          />
        ))}
        {waitingCount > 0 && (
          <li>
            <button
              id="activity-running-waiting"
              type="button"
              aria-expanded={waitingJobs !== null}
              className="flex w-full items-center gap-2 px-3 py-2.5 text-left text-sm text-[var(--scry-body)] hover:bg-accent/40"
              onClick={onToggleWaiting}
            >
              <ChevronRight
                aria-hidden="true"
                className={cn(
                  "h-3.5 w-3.5 transition-transform",
                  waitingJobs !== null && "rotate-90",
                )}
              />
              {t("activity.running.waiting", {
                count: waitingCount.toLocaleString(),
              })}
            </button>
            {waitingJobs !== null && (
              <ul
                id="activity-running-waiting-list"
                className="max-h-96 divide-y divide-border/60 overflow-y-auto border-t border-border/60"
              >
                {waitingJobs.map((job) => (
                  <ActiveJobRow
                    key={job.id}
                    run={job}
                    busy={busyRunIds.has(job.id)}
                    canManageSystemSettings={canManageSystemSettings}
                    transcodingAvailable={transcodingAvailable}
                    onControl={onControl}
                  />
                ))}
                {waitingHasMore && (
                  <li className="px-3 py-2.5">
                    <Button
                      id="activity-running-waiting-more"
                      variant="outline"
                      size="sm"
                      disabled={waitingLoading}
                      onClick={onLoadMoreWaiting}
                    >
                      {t("activity.loadMore")}
                    </Button>
                  </li>
                )}
              </ul>
            )}
          </li>
        )}
        {failures.map((run) => (
          <FailedJobRow
            key={run.id}
            run={run}
            busy={busyRunIds.has(run.id)}
            canOpenRun={canManageSystemSettings}
            canRetry={jobRunRetryOffered(
              run,
              canManageSystemSettings,
              transcodingAvailable,
            )}
            onDismiss={onDismiss}
            onRetry={onRetry}
          />
        ))}
        {failedRuns.length > 1 && (
          <li className="flex flex-wrap justify-end gap-2 px-3 py-2">
            {hiddenFailures > 0 && (
              <Button
                id="activity-running-failures-all"
                variant="ghost"
                size="sm"
                onClick={() => setAllFailures(true)}
              >
                {t("activity.running.showAllFailures", {
                  count: failedRuns.length.toLocaleString(),
                })}
              </Button>
            )}
            <Button
              id="activity-running-failures-dismiss"
              variant="ghost"
              size="sm"
              disabled={failedRuns.some((run) => busyRunIds.has(run.id))}
              onClick={() => onDismiss(failedRuns)}
            >
              {t("activity.running.dismissAll")}
            </Button>
          </li>
        )}
      </ul>
    </section>
  );
});
