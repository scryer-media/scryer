import { memo, useMemo } from "react";
import { Pause, Play, X } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import { Progress } from "@/components/ui/progress";
import { SingleSelectField } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { useFacets } from "@/lib/facets/use-facets";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { jobRunDisplayName } from "@/lib/i18n/native-jobs";
import type { JobKey, JobRunStatus } from "@/lib/types";
import {
  JOB_KIND_OPTIONS,
  JOB_RUN_STATUS_KEYS,
  JOB_STARTER_KEYS,
  JOB_STARTERS,
  JOB_STATE_FILTER_KEYS,
  JOB_STATE_FILTERS,
  JOB_TRIGGER_SOURCE_KEYS,
  jobKindFacet,
  jobRunCancelOffered,
  jobRunOutcomeKey,
  jobRunResumeOffered,
  jobRunPhaseKey,
  jobRunSourceText,
  jobRunWaitingText,
  type ActivityJobFilters,
  type ActivityJobRun,
  type JobRunControl,
  type JobStarter,
  type JobProgressUnit,
  type JobStateFilter,
  formatMediaTime,
} from "@/lib/utils/activity-jobs";
import {
  SERVICE_NAME_KEYS,
  SERVICE_STATE_KEYS,
  type ServiceState,
  type ServiceStatus,
} from "@/lib/utils/activity-services";
import { formatByteCount } from "@/lib/utils/byte-size";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";

type Translate = ReturnType<typeof useTranslate>;

const ALL_KINDS = "__all__";

export type ActivityJobsViewState = {
  /** Background services, or null when the caller is not shown them. */
  services: readonly ServiceStatus[] | null;
  /** The active runs, then the transcode jobs no run shows yet. */
  activeRuns: ActivityJobRun[];
  activeLoading: boolean;
  /** Whether more transcode jobs wait than are shown. */
  waitingHasMore: boolean;
  waitingLoading: boolean;
  onLoadMoreWaiting: () => void;
  history: ActivityJobRun[] | null;
  historyLoading: boolean;
  historyHasMore: boolean;
  filters: ActivityJobFilters;
  busyRunIds: ReadonlySet<string>;
  /** Whether the viewer may manage system settings, for shared runs' cancel. */
  canManageSystemSettings: boolean;
  /** Whether transcoding is offered, for a paused transcode run's resume. */
  transcodingAvailable: boolean;
  onFiltersChange: (filters: ActivityJobFilters) => void;
  onLoadMore: () => void;
  onControl: (run: ActivityJobRun, control: JobRunControl) => void;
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

function runName(
  run: Pick<ActivityJobRun, "jobKey" | "displayName">,
  t: Translate,
): string {
  return jobRunDisplayName(run, t);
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

const RunningJobRow = memo(function RunningJobRow({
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
  onControl: ActivityJobsViewState["onControl"];
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const percent = progressPercent(run);
  const progress = progressText(run, t);
  const phaseKey = jobRunPhaseKey(run.progress.phase);
  const waiting = jobRunWaitingText(run, t);
  const source = jobRunSourceText(run, t);
  const paused = run.status === "PAUSED";
  const cancelling = run.status === "CANCELLING";
  // A transcode job no run shows yet has not started anywhere.
  const notStarted = run.transcodeJobId !== null;
  const rowId = selectorId("activity-job-run", run.id);
  return (
    <li
      id={rowId}
      data-status={run.status}
      className="space-y-2 rounded-[12px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] p-3"
    >
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div className="min-w-0 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <span className="font-semibold text-[var(--scry-ink3)]">
              {runName(run, t)}
            </span>
            <Badge tone={statusTone(run.status)}>
              {t(JOB_RUN_STATUS_KEYS[run.status])}
            </Badge>
          </div>
          <div className="flex flex-wrap gap-x-3 text-xs text-muted-foreground">
            {!notStarted && (
              <span>
                {run.worker
                  ? t("activity.jobs.runsOnWorker", { worker: run.worker })
                  : t("activity.jobs.runsInScryer")}
              </span>
            )}
            <span>{t(JOB_TRIGGER_SOURCE_KEYS[run.triggerSource])}</span>
            <span>
              {t(notStarted ? "activity.jobs.queuedAt" : "jobs.startedAt", {
                value: formatUiDateTime(run.startedAt, dateTimeFormat, {
                  fallback: run.startedAt,
                }),
              })}
            </span>
          </div>
          {waiting && (
            <p
              id={`${rowId}-waiting`}
              className="break-words text-xs text-muted-foreground"
            >
              {waiting}
            </p>
          )}
          {source && (
            <p
              id={`${rowId}-source`}
              className="break-words text-xs text-muted-foreground"
            >
              {source}
            </p>
          )}
        </div>
        <div className="flex gap-2">
          {run.controls.pausable && !paused && !cancelling && (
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
          {jobRunResumeOffered(run, transcodingAvailable) && paused && (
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
          {jobRunCancelOffered(run, canManageSystemSettings) && !cancelling && (
            <Button
              id={`${rowId}-cancel`}
              variant="destructive"
              size="sm"
              disabled={busy}
              onClick={() => onControl(run, "cancel")}
            >
              <X aria-hidden="true" />
              {t("activity.jobs.cancel")}
            </Button>
          )}
        </div>
      </div>
      {!notStarted && (progress !== null || !paused) && (
        <div className="space-y-1">
          <Progress
            value={percent ?? 0}
            indeterminate={percent === null && !paused && !cancelling}
            className="h-1.5"
          />
          <div className="flex flex-wrap justify-between gap-2 text-xs text-muted-foreground">
            <span>
              {[phaseKey ? t(phaseKey) : null, progress]
                .filter((part) => part !== null)
                .join(" · ")}
            </span>
            {run.progress.estimatedFinishAt && !paused && (
              <span>
                {t("activity.jobs.finishesAt", {
                  value: formatUiDateTime(
                    run.progress.estimatedFinishAt,
                    dateTimeFormat,
                    { fallback: run.progress.estimatedFinishAt },
                  ),
                })}
              </span>
            )}
          </div>
        </div>
      )}
    </li>
  );
});

const HistoryJobRow = memo(function HistoryJobRow({
  run,
}: {
  run: ActivityJobRun;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const outcomeKey = jobRunOutcomeKey(run.outcomeReason);
  const reason = outcomeKey
    ? t(outcomeKey)
    : (run.errorText ?? run.summaryText ?? null);
  const endedAt = run.completedAt ?? run.startedAt;
  return (
    <li
      id={selectorId("activity-job-history", run.id)}
      data-status={run.status}
      className="flex flex-wrap items-start justify-between gap-2 border-b border-[var(--scry-border2)] py-2 last:border-b-0"
    >
      <div className="min-w-0 space-y-0.5">
        <div className="flex flex-wrap items-center gap-2">
          <span className="font-medium text-[var(--scry-ink2)]">
            {runName(run, t)}
          </span>
          <Badge tone={statusTone(run.status)}>
            {t(JOB_RUN_STATUS_KEYS[run.status])}
          </Badge>
        </div>
        {reason && (
          <p className="break-words text-xs text-muted-foreground">{reason}</p>
        )}
      </div>
      <div className="text-right text-xs text-muted-foreground">
        <div>
          {formatUiDateTime(endedAt, dateTimeFormat, { fallback: endedAt })}
        </div>
        <div>
          {run.worker
            ? t("activity.jobs.runsOnWorker", { worker: run.worker })
            : t("activity.jobs.runsInScryer")}
          {" · "}
          {t(JOB_TRIGGER_SOURCE_KEYS[run.triggerSource])}
        </div>
      </div>
    </li>
  );
});

function JobFilters({
  filters,
  onFiltersChange,
}: {
  filters: ActivityJobFilters;
  onFiltersChange: (filters: ActivityJobFilters) => void;
}) {
  const t = useTranslate();
  const { filter: filterVisibleFacets } = useFacets();
  const kindOptions = useMemo(() => {
    const kinds = filterVisibleFacets(JOB_KIND_OPTIONS, jobKindFacet);
    // A kind already chosen stays offered so it can be cleared.
    if (filters.kind !== null && !kinds.includes(filters.kind)) {
      kinds.push(filters.kind);
    }
    return [
      { value: ALL_KINDS, label: t("activity.jobs.filter.allKinds") },
      ...kinds.map((kind) => ({
        value: kind,
        label:
          kind === "CUSTOM_JOB"
            ? t("jobs.custom.title")
            : runName({ jobKey: kind, displayName: kind }, t),
      })),
    ];
  }, [filterVisibleFacets, filters.kind, t]);
  const stateLabel =
    filters.states.length === 0
      ? t("activity.jobs.filter.allStates")
      : filters.states
          .map((state) => t(JOB_STATE_FILTER_KEYS[state]))
          .join(", ");
  const starterLabel =
    filters.starters.length === 0
      ? t("activity.jobs.filter.allStarters")
      : filters.starters
          .map((starter) => t(JOB_STARTER_KEYS[starter]))
          .join(", ");
  return (
    <div className="flex flex-wrap items-end gap-3">
      <SingleSelectField
        id="activity-jobs-filter-kind"
        label={t("activity.jobs.filter.kind")}
        size="compact"
        chrome="toolbar"
        className="min-w-52"
        value={filters.kind ?? ALL_KINDS}
        options={kindOptions}
        onValueChange={(value) =>
          onFiltersChange({
            ...filters,
            kind: value === ALL_KINDS ? null : (value as JobKey),
          })
        }
      />
      <div className="space-y-1.5">
        <span className="text-sm font-medium">
          {t("activity.jobs.filter.state")}
        </span>
        <MultiSelectDropdown
          id="activity-jobs-filter-state"
          optionIdPrefix="activity-jobs-filter-state"
          size="compact"
          chrome="toolbar"
          triggerLabel={stateLabel}
          ariaLabel={t("activity.jobs.filter.state")}
          options={JOB_STATE_FILTERS.map((state) => ({
            value: state,
            label: t(JOB_STATE_FILTER_KEYS[state]),
          }))}
          selectedValues={[...filters.states]}
          onSelectedValuesChange={(values) =>
            onFiltersChange({
              ...filters,
              states: JOB_STATE_FILTERS.filter((state) =>
                values.includes(state),
              ) as JobStateFilter[],
            })
          }
        />
      </div>
      <div className="space-y-1.5">
        <span className="text-sm font-medium">
          {t("activity.jobs.filter.starter")}
        </span>
        <MultiSelectDropdown
          id="activity-jobs-filter-starter"
          optionIdPrefix="activity-jobs-filter-starter"
          size="compact"
          chrome="toolbar"
          triggerLabel={starterLabel}
          ariaLabel={t("activity.jobs.filter.starter")}
          options={JOB_STARTERS.map((starter) => ({
            value: starter,
            label: t(JOB_STARTER_KEYS[starter]),
          }))}
          selectedValues={[...filters.starters]}
          onSelectedValuesChange={(values) =>
            onFiltersChange({
              ...filters,
              starters: JOB_STARTERS.filter((starter) =>
                values.includes(starter),
              ) as JobStarter[],
            })
          }
        />
      </div>
      <div className="flex h-9 items-center gap-2">
        <Switch
          id="activity-jobs-filter-service-passes"
          checked={filters.servicePasses}
          onCheckedChange={(checked) =>
            onFiltersChange({ ...filters, servicePasses: checked })
          }
        />
        <label
          htmlFor="activity-jobs-filter-service-passes"
          className="text-sm"
        >
          {t("activity.jobs.filter.servicePasses")}
        </label>
      </div>
    </div>
  );
}

function serviceTone(
  state: ServiceState,
): "neutral" | "warning" | "negative" | "info" {
  switch (state) {
    case "WORKING":
      return "info";
    case "WAITING":
      return "warning";
    case "FAILING":
      return "negative";
    default:
      return "neutral";
  }
}

const ServiceRow = memo(function ServiceRow({
  service,
}: {
  service: ServiceStatus;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const time = (value: string) =>
    formatUiDateTime(value, dateTimeFormat, { fallback: value });
  return (
    <li
      id={selectorId("activity-service", service.key)}
      data-state={service.state}
      className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 py-2"
    >
      <div className="flex min-w-0 items-center gap-2">
        <span className="font-medium text-[var(--scry-ink3)]">
          {t(SERVICE_NAME_KEYS[service.key])}
        </span>
        <Badge tone={serviceTone(service.state)}>
          {t(SERVICE_STATE_KEYS[service.state])}
        </Badge>
      </div>
      <div className="flex flex-wrap gap-x-3 text-xs text-muted-foreground">
        <span>
          {service.lastActivityAt
            ? t("activity.jobs.services.lastActivity", {
                value: time(service.lastActivityAt),
              })
            : t("activity.jobs.services.noActivity")}
        </span>
        {service.nextWakeAt && (
          <span>
            {t("activity.jobs.services.nextWake", {
              value: time(service.nextWakeAt),
            })}
          </span>
        )}
      </div>
      {service.state === "FAILING" && service.lastError && (
        <p className="w-full text-xs text-destructive">{service.lastError}</p>
      )}
    </li>
  );
});

function ServicesCard({ services }: { services: readonly ServiceStatus[] }) {
  const t = useTranslate();
  return (
    <Card className="rounded-[14px] border-[var(--scry-border2)] shadow-none">
      <CardContent className="space-y-2 p-4 sm:p-5">
        <h2 className="text-base font-semibold text-[var(--scry-ink3)]">
          {t("activity.jobs.services.title")}
        </h2>
        {services.length === 0 ? (
          <p
            id="activity-services-empty"
            className="text-sm text-muted-foreground"
          >
            {t("label.loading")}
          </p>
        ) : (
          <ul
            id="activity-services"
            className="divide-y divide-[var(--scry-border2)]"
          >
            {services.map((service) => (
              <ServiceRow key={service.key} service={service} />
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  );
}

export const ActivityJobsView = memo(function ActivityJobsView({
  state,
}: {
  state: ActivityJobsViewState;
}) {
  const t = useTranslate();
  const {
    services,
    activeRuns,
    activeLoading,
    waitingHasMore,
    waitingLoading,
    onLoadMoreWaiting,
    history,
    historyLoading,
    historyHasMore,
    filters,
    busyRunIds,
    canManageSystemSettings,
    transcodingAvailable,
    onFiltersChange,
    onLoadMore,
    onControl,
  } = state;
  return (
    <div className="space-y-4">
      {services !== null && <ServicesCard services={services} />}
      <JobFilters filters={filters} onFiltersChange={onFiltersChange} />
      <Card className="rounded-[14px] border-[var(--scry-border2)] shadow-none">
        <CardContent className="space-y-3 p-4 sm:p-5">
          <h2 className="text-base font-semibold text-[var(--scry-ink3)]">
            {t("activity.jobs.running")}
          </h2>
          {activeRuns.length === 0 ? (
            <p
              id="activity-jobs-running-empty"
              className="text-sm text-muted-foreground"
            >
              {activeLoading
                ? t("label.loading")
                : t("activity.jobs.noRunning")}
            </p>
          ) : (
            <ul id="activity-jobs-running" className="space-y-2">
              {activeRuns.map((run) => (
                <RunningJobRow
                  key={run.id}
                  run={run}
                  busy={busyRunIds.has(run.id)}
                  canManageSystemSettings={canManageSystemSettings}
                  transcodingAvailable={transcodingAvailable}
                  onControl={onControl}
                />
              ))}
            </ul>
          )}
          {waitingHasMore && (
            <Button
              id="activity-jobs-waiting-load-more"
              variant="outline"
              size="sm"
              disabled={waitingLoading}
              onClick={onLoadMoreWaiting}
            >
              {t("activity.loadMore")}
            </Button>
          )}
        </CardContent>
      </Card>
      {history !== null && (
        <Card className="rounded-[14px] border-[var(--scry-border2)] shadow-none">
          <CardContent className="space-y-3 p-4 sm:p-5">
            <h2 className="text-base font-semibold text-[var(--scry-ink3)]">
              {t("jobs.recentRuns")}
            </h2>
            {history.length === 0 ? (
              <p
                id="activity-jobs-history-empty"
                className="text-sm text-muted-foreground"
              >
                {historyLoading
                  ? t("jobs.loadingRecentRuns")
                  : t("activity.jobs.noHistory")}
              </p>
            ) : (
              <ul id="activity-jobs-history">
                {history.map((run) => (
                  <HistoryJobRow key={run.id} run={run} />
                ))}
              </ul>
            )}
            {historyHasMore && history.length > 0 && (
              <Button
                id="activity-jobs-history-load-more"
                variant="outline"
                size="sm"
                disabled={historyLoading}
                onClick={onLoadMore}
              >
                {t("activity.loadMore")}
              </Button>
            )}
          </CardContent>
        </Card>
      )}
    </div>
  );
});
