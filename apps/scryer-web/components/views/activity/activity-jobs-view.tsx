import { memo, useMemo, useState, type ReactNode } from "react";
import {
  ActivitySquare,
  ChevronRight,
  Filter,
  Pause,
  Play,
  X,
} from "lucide-react";

import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { Progress } from "@/components/ui/progress";
import { SingleSelectField } from "@/components/ui/select";
import {
  Table,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useFacets } from "@/lib/facets/use-facets";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { jobRunDisplayName } from "@/lib/i18n/native-jobs";
import type { JobKey, JobRunStatus } from "@/lib/types";
import { cn } from "@/lib/utils";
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
  jobRunPhaseKey,
  jobRunSourceText,
  jobRunWaitingText,
  type ActivityJobFilters,
  type ActivityJobRun,
  type JobRunControl,
  type JobProgressUnit,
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

/** The frame the other Activity tables sit in. */
const TABLE_SHELL_CLASS = "overflow-hidden rounded-xl border border-border/60";

/**
 * Below this container width a table row folds into a stacked card, as the
 * history table does, so a phone never scrolls sideways.
 */
const STACKED_TABLE = "@max-[60rem]/jobs:block";
const STACKED_ROW =
  "@max-[60rem]/jobs:grid @max-[60rem]/jobs:grid-cols-[minmax(0,1fr)_auto] @max-[60rem]/jobs:gap-x-3 @max-[60rem]/jobs:gap-y-2 @max-[60rem]/jobs:p-3 @max-[60rem]/jobs:[&>td]:min-w-0 @max-[60rem]/jobs:[&>td]:p-0";
const STACKED_FULL = "@max-[60rem]/jobs:col-span-2";
/** The status leads a wide row, beside the name; stacked, it sits top right. */
const STACKED_STATUS =
  "align-top @max-[60rem]/jobs:col-start-2 @max-[60rem]/jobs:row-start-1 @max-[60rem]/jobs:text-right";
const STACKED_ONLY = "hidden @max-[60rem]/jobs:inline";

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

function runPlace(run: ActivityJobRun, t: Translate): string {
  return run.worker
    ? t("activity.jobs.runsOnWorker", { worker: run.worker })
    : t("activity.jobs.runsInScryer");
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

function TableMessage({
  id,
  colSpan,
  loading,
  children,
}: {
  id: string;
  colSpan: number;
  loading: boolean;
  children: string;
}) {
  return (
    <TableRow>
      <TableCell
        id={id}
        colSpan={colSpan}
        className="py-6 text-sm text-muted-foreground"
      >
        {loading ? (
          <span className="inline-flex items-center gap-2">
            <LoadingMark className="h-4 w-4" />
            {children}
          </span>
        ) : (
          children
        )}
      </TableCell>
    </TableRow>
  );
}

function SectionHeading({
  title,
  count,
  children,
}: {
  title: string;
  count?: number;
  children?: ReactNode;
}) {
  return (
    <div className="mb-2 flex min-h-7 flex-wrap items-center gap-2">
      <h2 className="text-[15px] font-semibold text-[var(--scry-ink2)]">
        {title}
      </h2>
      {count !== undefined && count > 0 && (
        <span className="rounded-full bg-muted px-2 py-0.5 text-xs font-medium tabular-nums text-muted-foreground">
          {count.toLocaleString()}
        </span>
      )}
      {children}
    </div>
  );
}

const RunningJobRow = memo(function RunningJobRow({
  run,
  busy,
  canManageSystemSettings,
  onControl,
}: {
  run: ActivityJobRun;
  busy: boolean;
  canManageSystemSettings: boolean;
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
  const startedAt = formatUiDateTime(run.startedAt, dateTimeFormat, {
    fallback: run.startedAt,
  });
  const progressDetail = [phaseKey ? t(phaseKey) : null, progress]
    .filter((part) => part !== null)
    .join(" · ");
  const showProgress = !notStarted && (progress !== null || !paused);
  const showPause = run.controls.pausable && !paused && !cancelling;
  const showResume = run.controls.pausable && paused;
  const showCancel =
    jobRunCancelOffered(run, canManageSystemSettings) && !cancelling;
  return (
    <TableRow id={rowId} data-status={run.status} className={STACKED_ROW}>
      <TableCell className={STACKED_STATUS}>
        <Badge tone={statusTone(run.status)}>
          {t(JOB_RUN_STATUS_KEYS[run.status])}
        </Badge>
      </TableCell>
      <TableCell className="align-top">
        <div className="font-medium text-[var(--scry-ink2)]">
          {runName(run, t)}
        </div>
        <div className="mt-0.5 text-xs text-muted-foreground">
          {[
            notStarted ? null : runPlace(run, t),
            t(JOB_TRIGGER_SOURCE_KEYS[run.triggerSource]),
          ]
            .filter((part) => part !== null)
            .join(" · ")}
        </div>
        {waiting && (
          <p
            id={`${rowId}-waiting`}
            className="mt-0.5 break-words text-xs text-muted-foreground"
          >
            {waiting}
          </p>
        )}
        {source && (
          <p
            id={`${rowId}-source`}
            className="mt-0.5 break-words text-xs text-muted-foreground"
          >
            {source}
          </p>
        )}
      </TableCell>
      <TableCell
        className={cn(
          "align-top",
          STACKED_FULL,
          !showProgress && "@max-[60rem]/jobs:hidden",
        )}
      >
        {showProgress && (
          <div className="space-y-1 pt-1.5">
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
                      value: formatUiDateTime(
                        run.progress.estimatedFinishAt,
                        dateTimeFormat,
                        { fallback: run.progress.estimatedFinishAt },
                      ),
                    })}
                  </span>
                )}
              </div>
            )}
          </div>
        )}
      </TableCell>
      <TableCell
        className={cn(
          "align-top text-xs text-muted-foreground @min-[60rem]/jobs:pt-2.5",
          STACKED_FULL,
        )}
      >
        {notStarted ? (
          t("activity.jobs.queuedAt", { value: startedAt })
        ) : (
          <>
            <span className={STACKED_ONLY}>
              {t("jobs.startedAt", { value: startedAt })}
            </span>
            <span className="@max-[60rem]/jobs:hidden">{startedAt}</span>
          </>
        )}
      </TableCell>
      <TableCell
        className={cn(
          "align-top",
          STACKED_FULL,
          !(showPause || showResume || showCancel) &&
            "@max-[60rem]/jobs:hidden",
        )}
      >
        <div className="flex flex-wrap justify-center gap-2 @max-[60rem]/jobs:justify-start">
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
      </TableCell>
    </TableRow>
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
    <TableRow
      id={selectorId("activity-job-history", run.id)}
      data-status={run.status}
      className={STACKED_ROW}
    >
      <TableCell className={STACKED_STATUS}>
        <Badge tone={statusTone(run.status)}>
          {t(JOB_RUN_STATUS_KEYS[run.status])}
        </Badge>
      </TableCell>
      <TableCell className="align-top">
        <div className="font-medium text-[var(--scry-ink2)]">
          {runName(run, t)}
        </div>
        {reason && (
          <p
            className={cn(
              "mt-0.5 break-words text-xs",
              run.status === "FAILED"
                ? "text-[var(--scry-danger-text)]"
                : "text-muted-foreground",
            )}
          >
            {reason}
          </p>
        )}
      </TableCell>
      <TableCell
        className={cn(
          "align-top text-xs text-muted-foreground @min-[60rem]/jobs:pt-2.5",
          STACKED_FULL,
          "@max-[60rem]/jobs:col-span-1",
        )}
      >
        {t(JOB_TRIGGER_SOURCE_KEYS[run.triggerSource])}
        {" · "}
        {runPlace(run, t)}
      </TableCell>
      <TableCell className="align-top text-xs whitespace-nowrap text-muted-foreground @min-[60rem]/jobs:pt-2.5 @max-[60rem]/jobs:text-right">
        {formatUiDateTime(endedAt, dateTimeFormat, { fallback: endedAt })}
      </TableCell>
    </TableRow>
  );
});

/** One titled group of checkboxes, styled as the other Activity filters. */
function CheckboxFilterSection<T extends string>({
  id,
  title,
  options,
  selected,
  onChange,
}: {
  id: string;
  title: string;
  options: readonly { value: T; label: string }[];
  selected: readonly T[];
  onChange: (values: T[]) => void;
}) {
  return (
    <div
      id={id}
      role="group"
      aria-label={title}
      className="flex flex-col gap-2"
    >
      <p className="text-xs font-medium text-muted-foreground">{title}</p>
      <div className="flex flex-col gap-1">
        {options.map((option) => {
          const checked = selected.includes(option.value);
          return (
            <label
              key={option.value}
              className="flex cursor-pointer items-center gap-2 rounded-md px-1.5 py-1 text-sm hover:bg-accent/50"
            >
              <Checkbox
                id={`${id}-${option.value}`}
                checked={checked}
                size="compact"
                onCheckedChange={() =>
                  onChange(
                    options
                      .map((each) => each.value)
                      .filter((value) =>
                        value === option.value
                          ? !checked
                          : selected.includes(value),
                      ),
                  )
                }
              />
              <span>{option.label}</span>
            </label>
          );
        })}
      </div>
    </div>
  );
}

function activeFilterCount(filters: ActivityJobFilters): number {
  return (
    (filters.kind === null ? 0 : 1) +
    filters.states.length +
    filters.starters.length +
    (filters.servicePasses ? 1 : 0)
  );
}

function JobFilters({
  filters,
  onFiltersChange,
}: {
  filters: ActivityJobFilters;
  onFiltersChange: (filters: ActivityJobFilters) => void;
}) {
  const t = useTranslate();
  const [open, setOpen] = useState(false);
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
  const count = activeFilterCount(filters);
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          id="activity-jobs-filter-button"
          type="button"
          variant="outline"
          size="sm"
          className="inline-flex items-center gap-2"
        >
          <Filter className="h-4 w-4" />
          <span>{t("label.filters")}</span>
          {count > 0 && (
            <span className="rounded-full bg-[rgba(var(--scry-accent-rgb),0.2)] px-1.5 text-xs font-semibold tabular-nums text-[var(--scry-accent-text)]">
              {count}
            </span>
          )}
        </Button>
      </PopoverTrigger>
      <PopoverContent
        id="activity-jobs-filters"
        align="end"
        className="flex max-h-[min(80vh,40rem)] w-72 flex-col gap-4 overflow-y-auto p-4"
      >
        <SingleSelectField
          id="activity-jobs-filter-kind"
          label={t("activity.jobs.filter.kind")}
          labelClassName="text-xs font-medium text-muted-foreground"
          size="compact"
          value={filters.kind ?? ALL_KINDS}
          options={kindOptions}
          onValueChange={(value) =>
            onFiltersChange({
              ...filters,
              kind: value === ALL_KINDS ? null : (value as JobKey),
            })
          }
        />
        <CheckboxFilterSection
          id="activity-jobs-filter-state"
          title={t("activity.jobs.filter.state")}
          options={JOB_STATE_FILTERS.map((state) => ({
            value: state,
            label: t(JOB_STATE_FILTER_KEYS[state]),
          }))}
          selected={filters.states}
          onChange={(states) => onFiltersChange({ ...filters, states })}
        />
        <CheckboxFilterSection
          id="activity-jobs-filter-starter"
          title={t("activity.jobs.filter.starter")}
          options={JOB_STARTERS.map((starter) => ({
            value: starter,
            label: t(JOB_STARTER_KEYS[starter]),
          }))}
          selected={filters.starters}
          onChange={(starters) => onFiltersChange({ ...filters, starters })}
        />
        <label className="flex cursor-pointer items-center gap-2 rounded-md px-1.5 py-1 text-sm hover:bg-accent/50">
          <Checkbox
            id="activity-jobs-filter-service-passes"
            checked={filters.servicePasses}
            size="compact"
            onCheckedChange={(checked) =>
              onFiltersChange({ ...filters, servicePasses: checked === true })
            }
          />
          <span>{t("activity.jobs.filter.servicePasses")}</span>
        </label>
        {count > 0 && (
          <Button
            id="activity-jobs-filter-clear"
            type="button"
            variant="ghost"
            size="sm"
            className="self-start"
            onClick={() =>
              onFiltersChange({
                kind: null,
                states: [],
                starters: [],
                servicePasses: false,
              })
            }
          >
            {t("pageFilters.clearAll")}
          </Button>
        )}
      </PopoverContent>
    </Popover>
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

/** The order the state counts are listed in, the most pressing first. */
const SERVICE_STATE_ORDER: readonly ServiceState[] = [
  "FAILING",
  "WORKING",
  "WAITING",
  "IDLE",
];

const ServiceRow = memo(function ServiceRow({
  service,
}: {
  service: ServiceStatus;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const time = (value: string) =>
    formatUiDateTime(value, dateTimeFormat, { fallback: value });
  const idle = service.state === "IDLE";
  return (
    <li
      id={selectorId("activity-service", service.key)}
      data-state={service.state}
      className="min-w-0 border-b border-border/60 px-3 py-2"
    >
      <div className="flex items-center justify-between gap-2">
        <span
          className={cn(
            "min-w-0 truncate text-[13px] font-medium",
            idle ? "text-[var(--scry-body)]" : "text-[var(--scry-ink2)]",
          )}
        >
          {t(SERVICE_NAME_KEYS[service.key])}
        </span>
        <Badge tone={serviceTone(service.state)}>
          {t(SERVICE_STATE_KEYS[service.state])}
        </Badge>
      </div>
      <div className="mt-0.5 flex flex-wrap gap-x-3 text-xs text-[var(--scry-faint)]">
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
        <p className="mt-1 break-words text-xs text-[var(--scry-danger-text)]">
          {service.lastError}
        </p>
      )}
    </li>
  );
});

function ServicesCard({ services }: { services: readonly ServiceStatus[] }) {
  const t = useTranslate();
  // Only failing services move to the top. The others keep their places, or the
  // rows would jump whenever a service starts or stops working.
  const sorted = useMemo(
    () => [
      ...services.filter((service) => service.state === "FAILING"),
      ...services.filter((service) => service.state !== "FAILING"),
    ],
    [services],
  );
  const counts = useMemo(() => {
    const byState = new Map<ServiceState, number>();
    for (const service of services) {
      byState.set(service.state, (byState.get(service.state) ?? 0) + 1);
    }
    return SERVICE_STATE_ORDER.flatMap((state) => {
      const count = byState.get(state) ?? 0;
      return count > 0 ? [{ state, count }] : [];
    });
  }, [services]);
  return (
    <section id="activity-jobs-services-card" className="min-w-0">
      <SectionHeading title={t("activity.jobs.services.title")}>
        <div className="flex flex-wrap gap-1.5">
          {counts.map(({ state, count }) => (
            <Badge key={state} tone={serviceTone(state)}>
              {t(SERVICE_STATE_KEYS[state])}
              <span className="tabular-nums">{count}</span>
            </Badge>
          ))}
        </div>
      </SectionHeading>
      <div className={TABLE_SHELL_CLASS}>
        {services.length === 0 ? (
          <p
            id="activity-services-empty"
            className="inline-flex items-center gap-2 px-3 py-6 text-sm text-muted-foreground"
          >
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </p>
        ) : (
          <ul
            id="activity-services"
            className="-mb-px grid sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-1"
          >
            {sorted.map((service) => (
              <ServiceRow key={service.key} service={service} />
            ))}
          </ul>
        )}
      </div>
    </section>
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
    onFiltersChange,
    onLoadMore,
    onControl,
  } = state;
  const title = t("activity.jobs");
  return (
    <div className="min-w-0 flex-1 overflow-y-auto bg-transparent">
      <div
        id="activity-jobs-view"
        className="mx-auto flex min-h-0 w-full max-w-none flex-1 flex-col px-4 py-5 sm:px-6 md:px-[30px] md:py-[26px] md:pb-[60px]"
      >
        <div className="mb-4 flex items-center gap-1.5 text-[12.5px] text-[var(--scry-faint)]">
          <span>{t("nav.group.automation")}</span>
          <ChevronRight className="h-3.5 w-3.5" />
          <span className="font-semibold text-[var(--scry-accent-text)]">
            {title}
          </span>
        </div>
        <div className="mb-3 flex flex-wrap items-start justify-between gap-3">
          <div className="flex min-w-0 items-center gap-4">
            <div className="flex h-[46px] w-[46px] shrink-0 items-center justify-center rounded-[13px] border border-[var(--scry-baccent)] bg-[linear-gradient(135deg,rgba(var(--scry-accent-rgb),0.35),rgba(123,91,255,0.22))] text-[var(--scry-accent-text)]">
              <ActivitySquare className="h-[23px] w-[23px]" />
            </div>
            <h1 className="min-w-0 text-[25px] font-bold tracking-normal text-[var(--scry-ink2)]">
              {title}
            </h1>
          </div>
        </div>
        <div className="mb-3 flex justify-end">
          <JobFilters filters={filters} onFiltersChange={onFiltersChange} />
        </div>
        <div
          className={cn(
            "grid min-w-0 gap-6",
            services !== null &&
              "2xl:grid-cols-[minmax(0,1fr)_22rem] 2xl:items-start",
          )}
        >
          <div
            id="activity-jobs-runs"
            className="@container/jobs flex min-w-0 flex-col gap-6"
          >
            <section id="activity-jobs-running-card" className="min-w-0">
              <SectionHeading
                title={t("activity.jobs.running")}
                count={activeRuns.length}
              />
              <div className={TABLE_SHELL_CLASS}>
                <Table
                  overflow="clip"
                  layout="fixed"
                  density="dense"
                  className={STACKED_TABLE}
                >
                  <TableHeader className="@max-[60rem]/jobs:hidden">
                    <TableRow>
                      <TableHead className="w-32">
                        {t("label.status")}
                      </TableHead>
                      <TableHead>{t("activity.jobs.filter.kind")}</TableHead>
                      <TableHead className="w-[24%]">
                        {t("queue.progress")}
                      </TableHead>
                      <TableHead className="w-44">
                        {t("jobs.custom.started")}
                      </TableHead>
                      <TableActionsHead className="w-60">
                        {t("label.actions")}
                      </TableActionsHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody
                    id={
                      activeRuns.length > 0
                        ? "activity-jobs-running"
                        : undefined
                    }
                    className={STACKED_TABLE}
                  >
                    {activeRuns.length === 0 ? (
                      <TableMessage
                        id="activity-jobs-running-empty"
                        colSpan={5}
                        loading={activeLoading}
                      >
                        {activeLoading
                          ? t("label.loading")
                          : t("activity.jobs.noRunning")}
                      </TableMessage>
                    ) : (
                      activeRuns.map((run) => (
                        <RunningJobRow
                          key={run.id}
                          run={run}
                          busy={busyRunIds.has(run.id)}
                          canManageSystemSettings={canManageSystemSettings}
                          onControl={onControl}
                        />
                      ))
                    )}
                  </TableBody>
                </Table>
              </div>
              {waitingHasMore && (
                <Button
                  id="activity-jobs-waiting-load-more"
                  variant="outline"
                  size="sm"
                  className="mt-3"
                  disabled={waitingLoading}
                  onClick={onLoadMoreWaiting}
                >
                  {t("activity.loadMore")}
                </Button>
              )}
            </section>
            {history !== null && (
              <section id="activity-jobs-history-card" className="min-w-0">
                <SectionHeading title={t("jobs.recentRuns")} />
                <div className={TABLE_SHELL_CLASS}>
                  <Table
                    overflow="clip"
                    layout="fixed"
                    density="dense"
                    className={STACKED_TABLE}
                  >
                    <TableHeader className="@max-[60rem]/jobs:hidden">
                      <TableRow>
                        <TableHead className="w-32">
                          {t("label.status")}
                        </TableHead>
                        <TableHead>{t("activity.jobs.filter.kind")}</TableHead>
                        <TableHead className="w-[24%]">
                          {t("activity.jobs.filter.starter")}
                        </TableHead>
                        <TableHead className="w-44">
                          {t("history.date")}
                        </TableHead>
                      </TableRow>
                    </TableHeader>
                    <TableBody
                      id={
                        history.length > 0 ? "activity-jobs-history" : undefined
                      }
                      className={STACKED_TABLE}
                    >
                      {history.length === 0 ? (
                        <TableMessage
                          id="activity-jobs-history-empty"
                          colSpan={4}
                          loading={historyLoading}
                        >
                          {historyLoading
                            ? t("jobs.loadingRecentRuns")
                            : t("activity.jobs.noHistory")}
                        </TableMessage>
                      ) : (
                        history.map((run) => (
                          <HistoryJobRow key={run.id} run={run} />
                        ))
                      )}
                    </TableBody>
                  </Table>
                </div>
                {historyHasMore && history.length > 0 && (
                  <Button
                    id="activity-jobs-history-load-more"
                    variant="outline"
                    size="sm"
                    className="mt-3"
                    disabled={historyLoading}
                    onClick={onLoadMore}
                  >
                    {t("activity.loadMore")}
                  </Button>
                )}
              </section>
            )}
          </div>
          {services !== null && <ServicesCard services={services} />}
        </div>
      </div>
    </div>
  );
});
