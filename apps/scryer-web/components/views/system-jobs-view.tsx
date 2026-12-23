import {
  jobDescription,
  jobDisplayName,
  jobScheduleDescription,
} from "@/lib/i18n/native-jobs";
import { Panel } from "@/components/common/panel";
import { useFacets } from "@/lib/facets/use-facets";
import { ArrowDown, ArrowUp, Edit, Plus, Power, Trash2 } from "lucide-react";
import {
  useCallback,
  useEffect,
  useMemo,
  useState,
  type Dispatch,
  type FormEvent,
  type SetStateAction,
} from "react";

import { ScriptEditorForm } from "@/components/common/script-editor-form";
import {
  formatScriptRunDuration,
  ScriptOutputFilterGroup,
  scriptRunStatusColor,
  type ScriptOutputFilter,
} from "@/components/common/script-runs-table";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { IconButton } from "@/components/ui/icon-button";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useLibraryScanProgress } from "@/lib/context/library-scan-progress-context";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import {
  joinMenuGroups,
  openMenuEntries,
} from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type {
  Facet,
  JobDefinition,
  JobKey,
  JobRun,
  JobTarget,
  LibraryScanStatus,
  PostProcessingScript,
  PostProcessingScriptDraft,
  PostProcessingScriptRun,
} from "@/lib/types";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import {
  formatUiDate,
  formatUiDateTime,
  formatUiTime,
} from "@/lib/utils/date-format";
import {
  describeScriptSchedule,
  documentUiLanguage,
  isCronDescriptionLocaleLoaded,
  loadCronDescriptionLocale,
} from "@/lib/utils/cron-description";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  JOB_RUN_STATUS_KEYS,
  JOB_TRIGGER_SOURCE_KEYS,
} from "@/lib/utils/activity-jobs";
import {
  type HealthCheckFacts,
  healthCheckMessage,
  parseHealthCheckFacts,
} from "@/lib/utils/health-check-reason";
import {
  isTerminalJobRunStatus,
  jobInstanceKey,
  jobTargetOf,
  parseFullHashBackfillFailures,
  scriptRunForJobRun,
} from "@/lib/utils/job-runs";
import { SystemServicesCard } from "@/components/views/system-services-card";
import { defaultLibraryIdForFacet } from "@/lib/utils/library-scan-sessions";
import { cn } from "@/lib/utils";
import { PANEL_BODY_CLASS, PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

const JOBS_MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";

/** A scheduled script and the job it runs as. */
export type CustomJobEntry = {
  script: PostProcessingScript;
  job: JobDefinition;
};

export type CustomJobEditorState = {
  isOpen: boolean;
  isEditing: boolean;
  draft: PostProcessingScriptDraft;
  setDraft: Dispatch<SetStateAction<PostProcessingScriptDraft>>;
  mutatingScriptId: string | null;
  onSubmit: (event: FormEvent<HTMLFormElement>) => Promise<void> | void;
  onCancel: () => void;
  onAdd: () => void;
  onEdit: (script: PostProcessingScript) => void;
  onToggle: (script: PostProcessingScript) => Promise<void> | void;
  onDelete: (script: PostProcessingScript) => void;
};

/**
 * Per-job maps are keyed by `jobInstanceKey`: the job key for built-in jobs
 * and the script id for user-defined ones.
 */
type SystemJobsViewState = {
  /** Built-in jobs. */
  jobs: JobDefinition[];
  customJobs: CustomJobEntry[];
  activeRuns: JobRun[];
  /** The latest run of each job, loaded per job rather than from a recent-runs window. */
  lastRunsByJob: Partial<Record<string, JobRun>>;
  selectedInstanceKey: string | null;
  selectedJobKey: JobKey | null;
  selectedJobRunId: string | null;
  selectedJobHistory: JobRun[];
  /** Captured script output for a selected user-defined job; null for built-in jobs. */
  selectedScriptRuns: PostProcessingScriptRun[] | null;
  jobHistoryLoading: boolean;
  triggeringKeys: Partial<Record<string, boolean>>;
  onSelectJob: (target: JobTarget | null) => void;
  onTriggerJob: (target: JobTarget) => void;
  onCancelAcquisitionSearch: (runId: string) => void | Promise<void>;
  customJobEditor: CustomJobEditorState;
};

type HealthCheckIssue = {
  source: string;
  status: string;
  message: string;
  reason: string | null;
  facts: HealthCheckFacts;
};

type SortKey = "name" | "nextRun" | "lastRun" | "status";
type SortDirection = "asc" | "desc";

type JobTableRow = {
  instanceKey: string;
  job: JobDefinition;
  activeRun: JobRun | null;
  activeLibraryScan: ReturnType<
    ReturnType<typeof useLibraryScanProgress>["getActiveSession"]
  > | null;
  lastRun: JobRun | null;
  status: JobRun["status"] | "idle";
  isDisabled: boolean;
};

/** A listed job; a user-defined one carries its script. */
type JobMenuRow = JobTableRow & { script?: PostProcessingScript };

const jobMenuRowId = (row: JobMenuRow) => row.instanceKey;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function formatDate(
  value: string | null | undefined,
  t: ReturnType<typeof useTranslate>,
  dateTimeFormat: UiDateTimeFormat,
): string {
  if (!value) {
    return t("jobs.never");
  }
  return formatUiDateTime(value, dateTimeFormat, { fallback: value });
}

function renderTableDateTime(
  value: string | null | undefined,
  t: ReturnType<typeof useTranslate>,
  dateTimeFormat: UiDateTimeFormat,
) {
  if (!value) {
    return t("jobs.never");
  }

  return (
    <div className="space-y-0.5 leading-tight">
      <div>{formatUiDate(value, dateTimeFormat, { fallback: value })}</div>
      <div>{formatUiTime(value, dateTimeFormat, { fallback: "" })}</div>
    </div>
  );
}

function runStatusTone(status: JobRun["status"] | "idle"): string {
  switch (status) {
    case "FAILED":
      return "text-[var(--scry-danger-text-soft)]";
    case "WARNING":
      return "text-[var(--scry-warning-text)]";
    case "COMPLETED":
      return "text-[var(--scry-success-text-soft)]";
    case "QUEUED":
    case "DISCOVERING":
    case "RUNNING":
    case "CANCELLING":
      return "text-[var(--scry-info-text-soft)]";
    case "PAUSED":
      return "text-[var(--scry-warning-text)]";
    default:
      return "text-muted-foreground";
  }
}

function runStatusLabel(
  status: JobRun["status"] | "idle",
  t: ReturnType<typeof useTranslate>,
): string {
  return t(
    status === "idle" ? "jobs.status.idle" : JOB_RUN_STATUS_KEYS[status],
  );
}

function parseHealthCheckIssues(run: JobRun): HealthCheckIssue[] {
  if (run.jobKey !== "HEALTH_CHECKS" || !run.summaryJson) {
    return [];
  }

  try {
    const parsed = run.summaryJson;
    if (!isRecord(parsed) || !Array.isArray(parsed.checks)) {
      return [];
    }

    return parsed.checks.flatMap((check) => {
      if (
        !isRecord(check) ||
        typeof check.source !== "string" ||
        typeof check.status !== "string" ||
        typeof check.message !== "string" ||
        check.status === "ok"
      ) {
        return [];
      }

      return [
        {
          source: check.source,
          status: check.status,
          message: check.message,
          reason: typeof check.reason === "string" ? check.reason : null,
          facts: parseHealthCheckFacts(check.facts),
        },
      ];
    });
  } catch {
    return [];
  }
}

function formatHealthCheckSource(source: string): string {
  const withSpaces = source.replace(/([a-z0-9])([A-Z])/g, "$1 $2").trim();
  return withSpaces.length > 0 ? withSpaces : source;
}

function healthCheckStatusTone(status: string): string {
  switch (status) {
    case "error":
      return "text-[var(--scry-danger-text-soft)]";
    case "warning":
      return "text-[var(--scry-warning-text)]";
    case "ok":
      return "text-[var(--scry-success-text-soft)]";
    default:
      return "text-muted-foreground";
  }
}

function formatHealthCheckStatus(
  status: string,
  t: ReturnType<typeof useTranslate>,
): string {
  if (!status) {
    return t("label.unknown");
  }
  return `${status.charAt(0).toUpperCase()}${status.slice(1)}`;
}

function triggerSourceLabel(
  triggerSource: JobRun["triggerSource"],
  t: ReturnType<typeof useTranslate>,
): string {
  return t(JOB_TRIGGER_SOURCE_KEYS[triggerSource]);
}

function libraryFacetForJob(jobKey: JobKey): Facet | null {
  switch (jobKey) {
    case "LIBRARY_SCAN_MOVIES":
    case "BACKGROUND_LIBRARY_REFRESH_MOVIES":
      return "MOVIE";
    case "LIBRARY_SCAN_SERIES":
    case "BACKGROUND_LIBRARY_REFRESH_SERIES":
      return "SERIES";
    case "LIBRARY_SCAN_ANIME":
    case "BACKGROUND_LIBRARY_REFRESH_ANIME":
      return "ANIME";
    default:
      return null;
  }
}

function isRunButtonDisabled(
  hasActiveExecution: boolean,
  isTriggering: boolean,
): boolean {
  if (isTriggering) {
    return true;
  }

  if (hasActiveExecution) {
    return true;
  }

  return false;
}

function compareText(left: string, right: string): number {
  return left.localeCompare(right, undefined, {
    sensitivity: "base",
    numeric: true,
  });
}

function compareMaybeDates(
  left: string | null | undefined,
  right: string | null | undefined,
): number {
  if (!left && !right) {
    return 0;
  }
  if (!left) {
    return 1;
  }
  if (!right) {
    return -1;
  }

  const leftTime = new Date(left).getTime();
  const rightTime = new Date(right).getTime();

  if (Number.isNaN(leftTime) && Number.isNaN(rightTime)) {
    return compareText(left, right);
  }
  if (Number.isNaN(leftTime)) {
    return 1;
  }
  if (Number.isNaN(rightTime)) {
    return -1;
  }

  return leftTime - rightTime;
}

function statusSortWeight(status: JobRun["status"] | "idle"): number {
  switch (status) {
    case "RUNNING":
    case "DISCOVERING":
    case "QUEUED":
      return 0;
    case "FAILED":
      return 1;
    case "WARNING":
      return 2;
    case "COMPLETED":
      return 3;
    case "idle":
    default:
      return 4;
  }
}

function jobStatusFromLibraryScanStatus(
  status: LibraryScanStatus,
): JobRun["status"] {
  switch (status) {
    case "DISCOVERING":
      return "DISCOVERING";
    case "RUNNING":
      return "RUNNING";
    case "COMPLETED":
      return "COMPLETED";
    case "CANCELED":
    case "WARNING":
      return "WARNING";
    case "FAILED":
      return "FAILED";
  }
}

/** Translation keys for the reasons a job's stored schedule cannot run. */
const JOB_SCHEDULE_REASON_KEYS: Readonly<Record<string, string>> = {
  SCRIPTS_SCHEDULE_INVALID: "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID",
};

/**
 * When the scheduler last found nothing to do for `job`, if that visit is
 * newer than the run shown. Such a visit records no run, so without this the
 * card would show only the last time there was work.
 */
function idleCheckAfterLastRun(
  job: JobDefinition,
  lastRun: JobRun | null | undefined,
): string | null {
  const checkedAt = job.schedule.lastIdleCheckAt;
  if (!checkedAt) {
    return null;
  }
  const runAt = lastRun?.completedAt ?? lastRun?.startedAt ?? null;
  if (runAt && Date.parse(runAt) >= Date.parse(checkedAt)) {
    return null;
  }
  return checkedAt;
}

function isStaleActiveRun(
  activeRun: JobRun | null | undefined,
  lastRun: JobRun | null | undefined,
): boolean {
  if (!activeRun || !lastRun || !isTerminalJobRunStatus(lastRun.status)) {
    return false;
  }

  if (lastRun.id === activeRun.id) {
    return true;
  }

  return lastRun.startedAt.localeCompare(activeRun.startedAt) >= 0;
}

/**
 * Runs of a user-defined job joined to the script runs they produced, with the
 * captured output of the selected run.
 */
function CustomJobCapturedOutput({
  runs,
  scriptRuns,
  initialRunId,
  dateTimeFormat,
}: {
  runs: JobRun[];
  scriptRuns: PostProcessingScriptRun[];
  initialRunId: string | null;
  dateTimeFormat: ReturnType<typeof useUiDateTimeFormat>;
}) {
  const t = useTranslate();
  const [pickedRunId, setPickedRunId] = useState<string | null>(null);
  const [outputFilter, setOutputFilter] =
    useState<ScriptOutputFilter>("combined");

  if (runs.length === 0) {
    return (
      <p
        id="jobs-history-no-output"
        className={`text-sm ${JOBS_MUTED_TEXT_CLASS}`}
      >
        {t("jobs.custom.noOutput")}
      </p>
    );
  }

  const selectedRun =
    runs.find((run) => run.id === pickedRunId) ??
    runs.find((run) => run.id === initialRunId) ??
    runs[0];
  const selectedScriptRun = scriptRunForJobRun(selectedRun, scriptRuns);
  const showStdout = outputFilter !== "stderr";
  const showStderr = outputFilter !== "stdout";
  const showStreamLabels = outputFilter === "combined";
  const isFinished = isTerminalJobRunStatus(selectedRun.status);

  return (
    <div className="space-y-3">
      <Table stacked>
        <TableHeader>
          <TableRow className="border-[var(--scry-border3)]">
            <TableHead>{t("jobs.custom.started")}</TableHead>
            <TableHead>{t("jobs.column.status")}</TableHead>
            <TableHead>{t("jobs.custom.duration")}</TableHead>
            <TableHead>{t("jobs.custom.exitCode")}</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {runs.map((run) => {
            const scriptRun = scriptRunForJobRun(run, scriptRuns);
            const isSelected = run.id === selectedRun.id;
            return (
              <TableRow
                key={run.id}
                id={selectorId("jobs-history-run", run.id)}
                data-state={isSelected ? "selected" : undefined}
                aria-selected={isSelected}
                tabIndex={0}
                className={cn(
                  "cursor-pointer border-[var(--scry-border3)]",
                  isSelected && "bg-[var(--scry-inset)]",
                )}
                onClick={() => setPickedRunId(run.id)}
                onKeyDown={(event) => {
                  if (event.key === "Enter" || event.key === " ") {
                    event.preventDefault();
                    setPickedRunId(run.id);
                  }
                }}
              >
                <TableCell className="text-xs">
                  {formatDate(run.startedAt, t, dateTimeFormat)}
                </TableCell>
                <TableCell
                  data-label={t("jobs.column.status")}
                  className="max-sm:text-xs"
                >
                  <span className={`text-xs ${runStatusTone(run.status)}`}>
                    {runStatusLabel(run.status, t)}
                  </span>
                </TableCell>
                <TableCell
                  data-label={t("jobs.custom.duration")}
                  className="text-xs"
                >
                  {formatScriptRunDuration(scriptRun?.durationMs ?? null)}
                </TableCell>
                <TableCell
                  data-label={t("jobs.custom.exitCode")}
                  className="text-xs"
                >
                  {scriptRun?.exitCode ?? "--"}
                </TableCell>
              </TableRow>
            );
          })}
        </TableBody>
      </Table>

      <div className={`${PANEL_INSET_CLASS} space-y-2 p-3`}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
            {t("jobs.custom.exitCode")}:{" "}
            <span
              id="jobs-history-exit-code"
              className={cn(
                "font-[family-name:var(--font-code)]",
                selectedScriptRun
                  ? scriptRunStatusColor(selectedScriptRun.status)
                  : undefined,
              )}
            >
              {isFinished && selectedScriptRun?.exitCode != null
                ? String(selectedScriptRun.exitCode)
                : "--"}
            </span>
          </p>
          <ScriptOutputFilterGroup
            id="jobs-history-output-filter"
            value={outputFilter}
            onChange={setOutputFilter}
            className="flex gap-1"
          />
        </div>
        {showStdout ? (
          <div>
            {showStreamLabels ? (
              <p className="mb-0.5 text-[10px] max-sm:text-[11px] font-medium text-muted-foreground">
                {t("script.output.stream.stdout")}
              </p>
            ) : null}
            <pre
              id="jobs-history-output-stdout"
              className="max-h-64 overflow-auto whitespace-pre-wrap rounded bg-muted/50 p-2 font-[family-name:var(--font-code)] text-[11px] leading-relaxed text-muted-foreground"
            >
              {selectedScriptRun?.stdoutTail ||
                t("settings.pp.outputNotCaptured")}
            </pre>
          </div>
        ) : null}
        {showStderr ? (
          <div>
            {showStreamLabels ? (
              <p className="mb-0.5 text-[10px] max-sm:text-[11px] font-medium text-muted-foreground">
                {t("script.output.stream.stderr")}
              </p>
            ) : null}
            <pre
              id="jobs-history-output-stderr"
              className="max-h-64 overflow-auto whitespace-pre-wrap rounded bg-[var(--scry-danger-bg)] p-2 font-[family-name:var(--font-code)] text-[11px] leading-relaxed text-[var(--scry-danger-text)]"
            >
              {selectedScriptRun?.stderrTail ||
                t("settings.pp.outputNotCaptured")}
            </pre>
          </div>
        ) : null}
      </div>
    </div>
  );
}

/** A built-in job that is not in the job list, with nothing to run or plan. */
function unscheduledJob(key: JobKey): JobDefinition {
  return {
    key,
    customJobId: null,
    displayName: key,
    description: "",
    category: "MAINTENANCE",
    section: "MAINTENANCE",
    manualTriggerAllowed: false,
    usesLibraryScanProgress: false,
    waitReason: null,
    schedule: {
      kind: "MANUAL",
      description: "",
      intervalSeconds: null,
      initialDelaySeconds: null,
      basis: null,
      window: null,
      hostClock: null,
      nextRunAt: null,
      lastIdleCheckAt: null,
      errorReason: null,
    },
  };
}

export function SystemJobsView({ state }: { state: SystemJobsViewState }) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const { getActiveSession } = useLibraryScanProgress();
  const uiLanguage = documentUiLanguage();
  // Schedule descriptions read the cron locale; rerender once it has loaded.
  const [, setLoadedCronLanguage] = useState<string | null>(null);
  useEffect(() => {
    if (isCronDescriptionLocaleLoaded(uiLanguage)) return;
    let cancelled = false;
    void loadCronDescriptionLocale(uiLanguage).then(() => {
      if (!cancelled) setLoadedCronLanguage(uiLanguage);
    });
    return () => {
      cancelled = true;
    };
  }, [uiLanguage]);
  const [sortKey, setSortKey] = useState<SortKey>("name");
  const [sortDirection, setSortDirection] = useState<SortDirection>("asc");
  const {
    jobs,
    customJobs,
    activeRuns,
    lastRunsByJob,
    selectedInstanceKey,
    selectedJobKey,
    selectedJobRunId,
    selectedJobHistory,
    selectedScriptRuns,
    jobHistoryLoading,
    triggeringKeys,
    onSelectJob,
    onTriggerJob,
    onCancelAcquisitionSearch,
    customJobEditor,
  } = state;

  const scheduledJob = useMemo(
    () =>
      [...jobs, ...customJobs.map((entry) => entry.job)].find(
        (job) => jobInstanceKey(job) === selectedInstanceKey,
      ) ?? null,
    [customJobs, jobs, selectedInstanceKey],
  );
  // A link can open a run of a job that is started elsewhere and has no
  // schedule here, such as a transcode: the sheet then shows its runs alone.
  const selectedJob = useMemo(
    () =>
      scheduledJob ??
      (selectedJobKey && selectedJobKey !== "CUSTOM_JOB"
        ? unscheduledJob(selectedJobKey)
        : null),
    [scheduledJob, selectedJobKey],
  );

  useEffect(() => {
    if (!selectedJobRunId || jobHistoryLoading) {
      return;
    }
    window.requestAnimationFrame(() => {
      document
        .getElementById(`job-run-${selectedJobRunId}`)
        ?.scrollIntoView({ block: "nearest" });
    });
  }, [jobHistoryLoading, selectedJobHistory, selectedJobRunId]);

  const activeRunsByJob = useMemo(
    () =>
      Object.fromEntries(
        activeRuns.map((run) => [jobInstanceKey(run), run]),
      ) as Partial<Record<string, JobRun>>,
    [activeRuns],
  );

  const defaultSortDirectionFor = useCallback((key: SortKey): SortDirection => {
    switch (key) {
      case "lastRun":
        return "desc";
      default:
        return "asc";
    }
  }, []);

  const handleSort = useCallback(
    (nextKey: SortKey) => {
      if (sortKey === nextKey) {
        setSortDirection((currentDirection) =>
          currentDirection === "asc" ? "desc" : "asc",
        );
        return;
      }

      setSortKey(nextKey);
      setSortDirection(defaultSortDirectionFor(nextKey));
    },
    [defaultSortDirectionFor, sortKey],
  );

  const renderSortIcon = useCallback(
    (key: SortKey) => {
      if (sortKey !== key) {
        return null;
      }

      return sortDirection === "asc" ? (
        <ArrowUp className="h-3.5 w-3.5" />
      ) : (
        <ArrowDown className="h-3.5 w-3.5" />
      );
    },
    [sortDirection, sortKey],
  );

  const renderSortableHeader = useCallback(
    (key: SortKey, label: string, className?: string) => (
      <TableHead
        className={className}
        aria-sort={
          sortKey === key
            ? sortDirection === "asc"
              ? "ascending"
              : "descending"
            : "none"
        }
      >
        <button
          type="button"
          className="touch-target inline-flex w-full items-center gap-1 text-left font-semibold text-[var(--scry-muted2)] transition-colors hover:text-[var(--scry-ink2)]"
          onClick={() => handleSort(key)}
        >
          <span>{label}</span>
          {renderSortIcon(key)}
        </button>
      </TableHead>
    ),
    [handleSort, renderSortIcon, sortDirection, sortKey],
  );

  const buildJobRow = useCallback(
    (job: JobDefinition): JobTableRow => {
      const instanceKey = jobInstanceKey(job);
      const rawActiveRun = activeRunsByJob[instanceKey];
      const libraryFacet = libraryFacetForJob(job.key);
      const activeLibraryScan =
        job.usesLibraryScanProgress && libraryFacet
          ? getActiveSession(
              libraryFacet,
              defaultLibraryIdForFacet(libraryFacet),
            )
          : null;
      const recentRun = lastRunsByJob[instanceKey] ?? null;
      const activeRun = isStaleActiveRun(rawActiveRun, recentRun)
        ? null
        : (rawActiveRun ?? null);
      const lastRun = activeRun ?? recentRun;
      const status =
        activeRun?.status ??
        (activeLibraryScan
          ? jobStatusFromLibraryScanStatus(activeLibraryScan.status)
          : null) ??
        lastRun?.status ??
        "idle";
      const isTriggering = Boolean(triggeringKeys[instanceKey]);
      const hasActiveExecution =
        Boolean(activeRun) || Boolean(activeLibraryScan);
      const isDisabled = isRunButtonDisabled(hasActiveExecution, isTriggering);

      return {
        instanceKey,
        job,
        activeRun: activeRun ?? null,
        activeLibraryScan,
        lastRun,
        status,
        isDisabled,
      };
    },
    [activeRunsByJob, getActiveSession, lastRunsByJob, triggeringKeys],
  );

  // A hidden facet's library scan and refresh jobs are not listed.
  const { isVisible: isFacetVisible } = useFacets();
  const jobRows = useMemo<JobTableRow[]>(
    () =>
      jobs
        .filter((job) => {
          const facet = libraryFacetForJob(job.key);
          return facet === null || isFacetVisible(facet);
        })
        .map(buildJobRow),
    [buildJobRow, isFacetVisible, jobs],
  );
  const customJobRows = useMemo(
    () =>
      customJobs
        .map((entry) => ({ ...buildJobRow(entry.job), script: entry.script }))
        .sort((left, right) =>
          compareText(left.job.displayName, right.job.displayName),
        ),
    [buildJobRow, customJobs],
  );

  const sortedJobRows = useMemo(() => {
    const factor = sortDirection === "asc" ? 1 : -1;

    return [...jobRows].sort((left, right) => {
      const delta = (() => {
        switch (sortKey) {
          case "name":
            return compareText(left.job.displayName, right.job.displayName);
          case "nextRun":
            return compareMaybeDates(
              left.job.schedule.nextRunAt,
              right.job.schedule.nextRunAt,
            );
          case "lastRun":
            return compareMaybeDates(
              left.lastRun?.completedAt ?? left.lastRun?.startedAt ?? null,
              right.lastRun?.completedAt ?? right.lastRun?.startedAt ?? null,
            );
          case "status":
            return (
              statusSortWeight(left.status) - statusSortWeight(right.status) ||
              compareText(
                runStatusLabel(left.status, t),
                runStatusLabel(right.status, t),
              )
            );
          default:
            return 0;
        }
      })();

      if (delta !== 0) {
        return delta * factor;
      }

      return compareText(left.job.displayName, right.job.displayName);
    });
  }, [jobRows, sortDirection, sortKey, t]);

  const menuRows = useMemo<JobMenuRow[]>(
    () => [...customJobRows, ...sortedJobRows],
    [customJobRows, sortedJobRows],
  );
  const itemMenu = useItemMenu();
  const jobMenuEntries = ({
    job,
    script,
    activeRun,
    isDisabled,
  }: JobMenuRow): ItemMenuEntry[] => {
    const open = openMenuEntries(t, false, () => onSelectJob(jobTargetOf(job)));
    if (script) {
      const mutating = customJobEditor.mutatingScriptId === script.id;
      return joinMenuGroups([
        open,
        [
          {
            kind: "action",
            id: "run",
            label: t("jobs.action.run"),
            disabled: isDisabled || !script.enabled,
            onSelect: () => onTriggerJob(jobTargetOf(job)),
          },
          {
            kind: "action",
            id: "edit",
            label: t("jobs.custom.edit"),
            icon: Edit,
            disabled: mutating,
            onSelect: () => customJobEditor.onEdit(script),
          },
          {
            kind: "action",
            id: "toggle",
            label: t(
              script.enabled ? "jobs.custom.disable" : "jobs.custom.enable",
            ),
            icon: Power,
            disabled: mutating,
            onSelect: () => void customJobEditor.onToggle(script),
          },
        ],
        [
          {
            kind: "action",
            id: "delete",
            label: t("jobs.custom.delete"),
            icon: Trash2,
            tone: "danger",
            disabled: mutating,
            onSelect: () => customJobEditor.onDelete(script),
          },
        ],
      ]);
    }
    if (activeRun?.jobKey === "ACQUISITION_SEARCH") {
      return joinMenuGroups([
        open,
        [
          {
            kind: "action",
            id: "cancel",
            label: t("label.cancel"),
            tone: "danger",
            onSelect: () => void onCancelAcquisitionSearch(activeRun.id),
          },
        ],
      ]);
    }
    return joinMenuGroups([
      open,
      job.manualTriggerAllowed
        ? [
            {
              kind: "action",
              id: "run",
              label: t(
                job.key === "ARTWORK_ENCODING"
                  ? "jobs.action.runArtworkNow"
                  : "jobs.action.run",
              ),
              disabled: isDisabled,
              onSelect: () => onTriggerJob(jobTargetOf(job)),
            },
          ]
        : [],
    ]);
  };
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: menuRows,
    recordId: jobMenuRowId,
    contents: (row) => ({
      name: row.script?.name ?? jobDisplayName(row.job, t),
      entries: jobMenuEntries(row),
    }),
  });

  const renderIdleCheck = (
    job: JobDefinition,
    lastRun: JobRun | null | undefined,
  ) => {
    const checkedAt = idleCheckAfterLastRun(job, lastRun);
    if (!checkedAt) {
      return null;
    }
    return (
      <p className={`mt-1 text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
        {t("jobs.nothingToDo", {
          value: formatDate(checkedAt, t, dateTimeFormat),
        })}
      </p>
    );
  };

  const renderRows = (rows: JobTableRow[]) =>
    rows.map(({ instanceKey, job, activeRun, lastRun, status, isDisabled }) => (
      <TableRow
        key={instanceKey}
        data-ui="activity-row"
        {...recordMenuItem(instanceKey)}
        className={cn(
          RECORD_MENU_CLASS,
          "cursor-pointer border-[var(--scry-border3)]",
        )}
        onClick={() => onSelectJob(jobTargetOf(job))}
      >
        <TableCell className="min-w-0">
          <div className="space-y-1">
            <p className="font-medium text-[var(--scry-ink2)]">
              {jobDisplayName(job, t)}
            </p>
            <p className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
              {jobDescription(job, t)}
            </p>
            {job.key === "ARTWORK_ENCODING" && lastRun?.summaryText ? (
              <p className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
                {lastRun.summaryText}
              </p>
            ) : null}
          </div>
        </TableCell>
        <TableCell
          className={`w-[14rem] max-w-[14rem] ${JOBS_MUTED_TEXT_CLASS}`}
        >
          {jobScheduleDescription(job, t)}
        </TableCell>
        <TableCell
          className={`w-[10.5rem] min-w-[10.5rem] ${JOBS_MUTED_TEXT_CLASS}`}
        >
          {renderTableDateTime(job.schedule.nextRunAt, t, dateTimeFormat)}
        </TableCell>
        <TableCell
          className={`w-[10.5rem] min-w-[10.5rem] ${JOBS_MUTED_TEXT_CLASS}`}
        >
          {renderTableDateTime(
            lastRun?.completedAt ?? lastRun?.startedAt ?? null,
            t,
            dateTimeFormat,
          )}
          {renderIdleCheck(job, lastRun)}
        </TableCell>
        <TableCell className="w-[7.5rem] min-w-[7.5rem]">
          <span className={runStatusTone(status)}>
            {runStatusLabel(status, t)}
          </span>
        </TableCell>
        <TableCell className="min-w-[6rem] text-right">
          {activeRun?.jobKey === "ACQUISITION_SEARCH" ? (
            <Button
              size="sm"
              variant="destructive"
              aria-label={t("label.cancel")}
              title={t("label.cancel")}
              onClick={(event) => {
                event.stopPropagation();
                void onCancelAcquisitionSearch(activeRun.id);
              }}
            >
              {t("label.cancel")}
            </Button>
          ) : job.manualTriggerAllowed ? (
            <Button
              size="sm"
              variant="primary"
              disabled={isDisabled}
              aria-label={t(
                job.key === "ARTWORK_ENCODING"
                  ? "jobs.action.runArtworkNow"
                  : "jobs.action.run",
              )}
              title={t(
                job.key === "ARTWORK_ENCODING"
                  ? "jobs.action.runArtworkNow"
                  : "jobs.action.run",
              )}
              onClick={(event) => {
                event.stopPropagation();
                onTriggerJob(jobTargetOf(job));
              }}
            >
              {t("jobs.action.run")}
            </Button>
          ) : null}
        </TableCell>
      </TableRow>
    ));

  const renderCustomRows = () =>
    customJobRows.map(
      ({ instanceKey, job, script, lastRun, status, isDisabled }) => {
        const nameId = (part: string) =>
          selectorId(`jobs-custom-${part}`, script.name);
        return (
          <TableRow
            key={instanceKey}
            id={nameId("row")}
            data-ui="activity-row"
            {...recordMenuItem(instanceKey)}
            className={cn(
              RECORD_MENU_CLASS,
              "cursor-pointer border-[var(--scry-border3)]",
            )}
            onClick={() => onSelectJob(jobTargetOf(job))}
          >
            <TableCell className="min-w-0">
              <div className="space-y-1">
                <p className="font-medium text-[var(--scry-ink2)]">
                  {script.name}
                  {!script.enabled ? (
                    <span
                      className={`ml-2 text-xs font-normal ${JOBS_MUTED_TEXT_CLASS}`}
                    >
                      {t("jobs.custom.disabled")}
                    </span>
                  ) : null}
                </p>
                {script.description ? (
                  <p className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
                    {script.description}
                  </p>
                ) : null}
              </div>
            </TableCell>
            <TableCell
              id={nameId("schedule")}
              className={`w-[12rem] max-w-[12rem] ${JOBS_MUTED_TEXT_CLASS}`}
            >
              {describeCustomSchedule(script, job)}
              {renderScheduleError(job)}
            </TableCell>
            <TableCell
              id={nameId("next-run")}
              className={`w-[10.5rem] min-w-[10.5rem] ${JOBS_MUTED_TEXT_CLASS}`}
            >
              {renderTableDateTime(
                script.enabled ? job.schedule.nextRunAt : null,
                t,
                dateTimeFormat,
              )}
            </TableCell>
            <TableCell
              id={nameId("last-run")}
              className={`w-[10.5rem] min-w-[10.5rem] ${JOBS_MUTED_TEXT_CLASS}`}
            >
              {renderTableDateTime(
                lastRun?.completedAt ?? lastRun?.startedAt ?? null,
                t,
                dateTimeFormat,
              )}
              {lastRun ? (
                <span className="block text-xs">
                  {triggerSourceLabel(lastRun.triggerSource, t)}
                </span>
              ) : null}
            </TableCell>
            <TableCell className="w-[7.5rem] min-w-[7.5rem]">
              <span id={nameId("status")} className={runStatusTone(status)}>
                {runStatusLabel(status, t)}
              </span>
            </TableCell>
            <TableCell className="w-[13rem] min-w-[13rem]">
              <div
                className="flex items-center justify-end gap-1"
                onClick={(event) => event.stopPropagation()}
              >
                <Button
                  id={nameId("run")}
                  size="sm"
                  variant="primary"
                  disabled={isDisabled || !script.enabled}
                  onClick={() => onTriggerJob(jobTargetOf(job))}
                >
                  {t("jobs.action.run")}
                </Button>
                {renderCustomJobActions(script, nameId)}
              </div>
            </TableCell>
          </TableRow>
        );
      },
    );

  const describeCustomSchedule = (
    script: PostProcessingScript,
    job: JobTableRow["job"],
  ) =>
    describeScriptSchedule(
      script.schedule,
      script.scheduleDescription || job.schedule.description,
      uiLanguage,
      { use24HourTimeFormat: dateTimeFormat === "ISO24H" ? true : undefined },
    ) ?? "--";

  /** An attention line for a stored schedule the server cannot evaluate. */
  const renderScheduleError = (job: JobTableRow["job"]) => {
    const reason = job.schedule.errorReason;
    if (!reason) {
      return null;
    }
    return (
      <span
        role="status"
        className="mt-1 block text-xs font-medium text-[var(--scry-warning-text)]"
      >
        {t(JOB_SCHEDULE_REASON_KEYS[reason] ?? "jobs.scheduleReason.unknown")}
      </span>
    );
  };

  function renderCustomJobActions(
    script: PostProcessingScript,
    idOf: (part: string) => string,
  ) {
    const isMutating = customJobEditor.mutatingScriptId === script.id;
    return (
      <>
        <IconButton
          id={idOf("edit")}
          label={t("jobs.custom.edit")}
          tone="edit"
          disabled={isMutating}
          onClick={() => customJobEditor.onEdit(script)}
        >
          <Edit className="h-4 w-4" />
        </IconButton>
        <IconButton
          id={idOf("toggle")}
          label={
            script.enabled ? t("jobs.custom.disable") : t("jobs.custom.enable")
          }
          tone={script.enabled ? "disabled" : "enabled"}
          aria-pressed={script.enabled}
          disabled={isMutating}
          onClick={() => void customJobEditor.onToggle(script)}
        >
          <Power className="h-4 w-4" />
        </IconButton>
        <IconButton
          id={idOf("delete")}
          label={t("jobs.custom.delete")}
          tone="delete"
          disabled={isMutating}
          onClick={() => customJobEditor.onDelete(script)}
        >
          <Trash2 className="h-4 w-4" />
        </IconButton>
      </>
    );
  }

  const renderCustomMobileCards = () =>
    customJobRows.map(
      ({ instanceKey, job, script, lastRun, status, isDisabled }) => {
        const cardId = (part?: string) =>
          selectorId(
            part ? `jobs-custom-card-${part}` : "jobs-custom-card",
            script.name,
          );
        return (
          <div
            key={instanceKey}
            id={cardId()}
            {...recordMenuItem(instanceKey)}
            className={cn(
              RECORD_MENU_CLASS,
              PANEL_INSET_CLASS,
              "p-4 max-sm:p-3",
            )}
          >
            <div
              className="cursor-pointer space-y-3"
              onClick={() => onSelectJob(jobTargetOf(job))}
              role="button"
              tabIndex={0}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault();
                  onSelectJob(jobTargetOf(job));
                }
              }}
            >
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0 space-y-1">
                  <p className="text-sm font-semibold text-[var(--scry-ink2)]">
                    {script.name}
                    {!script.enabled ? (
                      <span
                        className={`ml-2 text-xs font-normal ${JOBS_MUTED_TEXT_CLASS}`}
                      >
                        {t("jobs.custom.disabled")}
                      </span>
                    ) : null}
                  </p>
                  {script.description ? (
                    <p
                      className={`text-xs leading-relaxed ${JOBS_MUTED_TEXT_CLASS}`}
                    >
                      {script.description}
                    </p>
                  ) : null}
                </div>
                <span
                  id={cardId("status")}
                  className={cn(
                    "shrink-0 rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2.5 py-1 text-[11px] font-medium",
                    runStatusTone(status),
                  )}
                >
                  {runStatusLabel(status, t)}
                </span>
              </div>

              <div className="grid grid-cols-1 gap-3 max-sm:grid-cols-2 sm:grid-cols-3">
                <div className="space-y-1 max-sm:col-span-2">
                  <p
                    className={`text-[11px] font-semibold uppercase tracking-[0.12em] ${JOBS_MUTED_TEXT_CLASS}`}
                  >
                    {t("jobs.column.schedule")}
                  </p>
                  <p className="text-sm text-[var(--scry-ink2)]">
                    {describeCustomSchedule(script, job)}
                  </p>
                  {renderScheduleError(job)}
                </div>
                <div className="space-y-1">
                  <p
                    className={`text-[11px] font-semibold uppercase tracking-[0.12em] ${JOBS_MUTED_TEXT_CLASS}`}
                  >
                    {t("jobs.column.nextRun")}
                  </p>
                  <p className="text-sm text-[var(--scry-ink2)]">
                    {formatDate(
                      script.enabled ? job.schedule.nextRunAt : null,
                      t,
                      dateTimeFormat,
                    )}
                  </p>
                </div>
                <div className="space-y-1">
                  <p
                    className={`text-[11px] font-semibold uppercase tracking-[0.12em] ${JOBS_MUTED_TEXT_CLASS}`}
                  >
                    {t("jobs.column.lastRun")}
                  </p>
                  <p className="text-sm text-[var(--scry-ink2)]">
                    {formatDate(
                      lastRun?.completedAt ?? lastRun?.startedAt ?? null,
                      t,
                      dateTimeFormat,
                    )}
                  </p>
                  {lastRun ? (
                    <p className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
                      {triggerSourceLabel(lastRun.triggerSource, t)}
                    </p>
                  ) : null}
                </div>
              </div>
            </div>

            <div className="mt-4 flex items-center justify-between gap-3 border-t border-[var(--scry-border3)] pt-3">
              <Button
                id={cardId("run")}
                size="sm"
                variant="primary"
                disabled={isDisabled || !script.enabled}
                onClick={() => onTriggerJob(jobTargetOf(job))}
              >
                {t("jobs.action.run")}
              </Button>
              <div className="flex items-center gap-1">
                {renderCustomJobActions(script, cardId)}
              </div>
            </div>
          </div>
        );
      },
    );

  const selectedCustomScript =
    customJobs.find(
      (entry) => jobInstanceKey(entry.job) === selectedInstanceKey,
    )?.script ?? null;

  const renderMobileCards = (rows: JobTableRow[]) =>
    rows.map(({ instanceKey, job, activeRun, lastRun, status, isDisabled }) => (
      <div
        key={instanceKey}
        {...recordMenuItem(instanceKey)}
        className={cn(RECORD_MENU_CLASS, PANEL_INSET_CLASS, "p-4 max-sm:p-3")}
      >
        <div
          className="cursor-pointer space-y-3"
          onClick={() => onSelectJob(jobTargetOf(job))}
          role="button"
          tabIndex={0}
          onKeyDown={(event) => {
            if (event.key === "Enter" || event.key === " ") {
              event.preventDefault();
              onSelectJob(jobTargetOf(job));
            }
          }}
        >
          <div className="flex items-start justify-between gap-3">
            <div className="min-w-0 space-y-1">
              <p className="text-sm font-semibold text-[var(--scry-ink2)]">
                {jobDisplayName(job, t)}
              </p>
              <p className={`text-xs leading-relaxed ${JOBS_MUTED_TEXT_CLASS}`}>
                {jobDescription(job, t)}
              </p>
              {job.key === "ARTWORK_ENCODING" && lastRun?.summaryText ? (
                <p className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
                  {lastRun.summaryText}
                </p>
              ) : null}
            </div>
            <span
              className={cn(
                "shrink-0 rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2.5 py-1 text-[11px] font-medium",
                runStatusTone(status),
              )}
            >
              {runStatusLabel(status, t)}
            </span>
          </div>

          <div className="grid grid-cols-1 gap-3 max-sm:grid-cols-2 sm:grid-cols-3">
            <div className="space-y-1 max-sm:col-span-2">
              <p
                className={`text-[11px] font-semibold uppercase tracking-[0.12em] ${JOBS_MUTED_TEXT_CLASS}`}
              >
                {t("jobs.column.schedule")}
              </p>
              <p className="text-sm text-[var(--scry-ink2)]">
                {jobScheduleDescription(job, t)}
              </p>
            </div>
            <div className="space-y-1">
              <p
                className={`text-[11px] font-semibold uppercase tracking-[0.12em] ${JOBS_MUTED_TEXT_CLASS}`}
              >
                {t("jobs.column.nextRun")}
              </p>
              <p className="text-sm text-[var(--scry-ink2)]">
                {formatDate(job.schedule.nextRunAt, t, dateTimeFormat)}
              </p>
            </div>
            <div className="space-y-1">
              <p
                className={`text-[11px] font-semibold uppercase tracking-[0.12em] ${JOBS_MUTED_TEXT_CLASS}`}
              >
                {t("jobs.column.lastRun")}
              </p>
              <p className="text-sm text-[var(--scry-ink2)]">
                {formatDate(
                  lastRun?.completedAt ?? lastRun?.startedAt ?? null,
                  t,
                  dateTimeFormat,
                )}
              </p>
              {renderIdleCheck(job, lastRun)}
            </div>
          </div>
        </div>

        <div className="mt-4 flex items-center justify-between gap-3 border-t border-[var(--scry-border3)] pt-3">
          <button
            type="button"
            className={`touch-target text-xs font-medium underline-offset-4 hover:text-[var(--scry-ink2)] hover:underline ${JOBS_MUTED_TEXT_CLASS}`}
            onClick={() => onSelectJob(jobTargetOf(job))}
          >
            {t("jobs.recentRuns")}
          </button>
          {activeRun?.jobKey === "ACQUISITION_SEARCH" ? (
            <Button
              size="sm"
              variant="destructive"
              aria-label={t("label.cancel")}
              title={t("label.cancel")}
              onClick={(event) => {
                event.stopPropagation();
                void onCancelAcquisitionSearch(activeRun.id);
              }}
            >
              {t("label.cancel")}
            </Button>
          ) : job.manualTriggerAllowed ? (
            <Button
              size="sm"
              variant="primary"
              disabled={isDisabled}
              onClick={(event) => {
                event.stopPropagation();
                onTriggerJob(jobTargetOf(job));
              }}
            >
              {t(
                job.key === "ARTWORK_ENCODING"
                  ? "jobs.action.runArtworkNow"
                  : "jobs.action.run",
              )}
            </Button>
          ) : null}
        </div>
      </div>
    ));

  return (
    <>
      <div className="space-y-4 text-sm" {...menuGesture}>
        <Panel
          id="jobs-custom"
          title={t("jobs.custom.title")}
          description={t("jobs.custom.description")}
          flush
          actions={
            <Button
              id="jobs-custom-add"
              type="button"
              size="sm"
              variant="primary"
              onClick={customJobEditor.onAdd}
            >
              <Plus className="h-4 w-4" />
              {t("jobs.custom.add")}
            </Button>
          }
        >
          {customJobRows.length === 0 ? (
            <p
              id="jobs-custom-empty"
              className={`p-4 text-sm ${JOBS_MUTED_TEXT_CLASS}`}
            >
              {t("jobs.custom.empty")}
            </p>
          ) : (
            <>
              <div className={`space-y-3 ${PANEL_BODY_CLASS} md:hidden`}>
                {renderCustomMobileCards()}
              </div>
              <div className="hidden overflow-x-auto md:block">
                <Table className="min-w-[70rem] table-fixed">
                  <TableHeader>
                    <TableRow className="border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]">
                      <TableHead
                        className={`w-[16rem] font-semibold ${JOBS_MUTED_TEXT_CLASS}`}
                      >
                        {t("jobs.column.name")}
                      </TableHead>
                      <TableHead
                        className={`w-[12rem] font-semibold ${JOBS_MUTED_TEXT_CLASS}`}
                      >
                        {t("jobs.column.schedule")}
                      </TableHead>
                      <TableHead
                        className={`w-[10.5rem] font-semibold ${JOBS_MUTED_TEXT_CLASS}`}
                      >
                        {t("jobs.column.nextRun")}
                      </TableHead>
                      <TableHead
                        className={`w-[10.5rem] font-semibold ${JOBS_MUTED_TEXT_CLASS}`}
                      >
                        {t("jobs.column.lastRun")}
                      </TableHead>
                      <TableHead
                        className={`w-[7.5rem] font-semibold ${JOBS_MUTED_TEXT_CLASS}`}
                      >
                        {t("jobs.column.status")}
                      </TableHead>
                      <TableHead className="w-[13rem]" />
                    </TableRow>
                  </TableHeader>
                  <TableBody>{renderCustomRows()}</TableBody>
                </Table>
              </div>
            </>
          )}
        </Panel>

        <Panel title={t("jobs.builtin.title")} flush>
          <div className={`${PANEL_BODY_CLASS} md:p-0`}>
            <div className="space-y-3 md:hidden">
              <div className="flex flex-wrap gap-2">
                {(
                  [
                    ["name", t("jobs.column.name")],
                    ["nextRun", t("jobs.column.nextRun")],
                    ["lastRun", t("jobs.column.lastRun")],
                    ["status", t("jobs.column.status")],
                  ] as const
                ).map(([key, label]) => (
                  <Button
                    key={key}
                    type="button"
                    size="xs"
                    variant={sortKey === key ? "secondary" : "outline"}
                    onClick={() => handleSort(key)}
                  >
                    {label}
                    {renderSortIcon(key)}
                  </Button>
                ))}
              </div>
              <div className="space-y-3">
                {renderMobileCards(sortedJobRows)}
              </div>
            </div>

            <div className="hidden overflow-x-auto md:block">
              <Table className="min-w-[62rem] table-fixed">
                <TableHeader>
                  <TableRow className="border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]">
                    {renderSortableHeader("name", t("jobs.column.name"))}
                    <TableHead
                      className={`w-[14rem] font-semibold ${JOBS_MUTED_TEXT_CLASS}`}
                    >
                      {t("jobs.column.schedule")}
                    </TableHead>
                    {renderSortableHeader(
                      "nextRun",
                      t("jobs.column.nextRun"),
                      "w-[10.5rem]",
                    )}
                    {renderSortableHeader(
                      "lastRun",
                      t("jobs.column.lastRun"),
                      "w-[10.5rem]",
                    )}
                    {renderSortableHeader(
                      "status",
                      t("jobs.column.status"),
                      "w-[7.5rem]",
                    )}
                    <TableHead className="w-[6rem]" />
                  </TableRow>
                </TableHeader>
                <TableBody>{renderRows(sortedJobRows)}</TableBody>
              </Table>
            </div>
          </div>
        </Panel>
        <SystemServicesCard />
      </div>
      {itemMenu.element}

      <Dialog
        open={customJobEditor.isOpen}
        onOpenChange={(open) => {
          if (!open) customJobEditor.onCancel();
        }}
      >
        <DialogContent
          id="jobs-custom-editor"
          className="sm:max-h-[90dvh] sm:max-w-2xl"
        >
          <DialogHeader>
            <DialogTitle>
              {customJobEditor.isEditing
                ? t("jobs.custom.editTitle")
                : t("jobs.custom.addTitle")}
            </DialogTitle>
            <DialogDescription>
              {t("jobs.custom.editorDescription")}
            </DialogDescription>
          </DialogHeader>
          <ScriptEditorForm
            trigger="SCHEDULE"
            formId="jobs-custom-script-form"
            draft={customJobEditor.draft}
            setDraft={customJobEditor.setDraft}
            isEditing={customJobEditor.isEditing}
            isSaving={customJobEditor.mutatingScriptId !== null}
            onSubmit={customJobEditor.onSubmit}
            onCancel={customJobEditor.onCancel}
          />
        </DialogContent>
      </Dialog>

      <Sheet
        open={Boolean(selectedJob)}
        onOpenChange={(open) =>
          onSelectJob(open && selectedJob ? jobTargetOf(selectedJob) : null)
        }
      >
        <SheetContent
          side="right"
          className="border-l border-[var(--scry-border)] bg-[var(--scry-surf)] text-[var(--scry-ink2)] sm:max-w-2xl"
        >
          {selectedJob ? (
            <>
              <SheetHeader className="border-b border-[var(--scry-border3)] bg-[linear-gradient(180deg,rgba(255,255,255,0.035),rgba(255,255,255,0))]">
                <SheetTitle className="text-[var(--scry-ink2)]">
                  {jobDisplayName(selectedJob, t)}
                </SheetTitle>
                <SheetDescription className={JOBS_MUTED_TEXT_CLASS}>
                  {jobDescription(selectedJob, t)}
                </SheetDescription>
              </SheetHeader>

              <div className="flex-1 space-y-4 overflow-y-auto px-4 pb-4">
                {scheduledJob && (
                  <div className={`${PANEL_INSET_CLASS} p-3`}>
                    <p
                      className={`text-xs uppercase tracking-wide ${JOBS_MUTED_TEXT_CLASS}`}
                    >
                      {t("jobs.schedule")}
                    </p>
                    <p className="mt-1 text-sm text-[var(--scry-ink2)]">
                      {selectedCustomScript
                        ? describeCustomSchedule(
                            selectedCustomScript,
                            selectedJob,
                          )
                        : jobScheduleDescription(selectedJob, t)}
                    </p>
                    <p className={`mt-1 text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
                      {t("jobs.nextRunPrefix", {
                        value: formatDate(
                          selectedJob.schedule.nextRunAt,
                          t,
                          dateTimeFormat,
                        ),
                      })}
                    </p>
                  </div>
                )}

                <div className="flex gap-2">
                  {(() => {
                    const selectedKey = jobInstanceKey(selectedJob);
                    const activeRun = activeRunsByJob[selectedKey] ?? null;
                    const recentRun = lastRunsByJob[selectedKey] ?? null;
                    const libraryFacet = libraryFacetForJob(selectedJob.key);
                    const activeLibraryScan =
                      selectedJob.usesLibraryScanProgress && libraryFacet
                        ? getActiveSession(
                            libraryFacet,
                            defaultLibraryIdForFacet(libraryFacet),
                          )
                        : null;
                    const effectiveActiveRun = isStaleActiveRun(
                      activeRun,
                      recentRun,
                    )
                      ? null
                      : activeRun;
                    const isTriggering = Boolean(triggeringKeys[selectedKey]);
                    const isDisabled =
                      isRunButtonDisabled(
                        Boolean(effectiveActiveRun) ||
                          Boolean(activeLibraryScan),
                        isTriggering,
                      ) ||
                      (selectedCustomScript !== null &&
                        !selectedCustomScript.enabled);

                    if (!selectedJob.manualTriggerAllowed) {
                      return null;
                    }

                    return (
                      <Button
                        variant="primary"
                        onClick={() => onTriggerJob(jobTargetOf(selectedJob))}
                        disabled={isDisabled}
                      >
                        {t(
                          selectedJob.key === "ARTWORK_ENCODING"
                            ? "jobs.action.runArtworkNow"
                            : "jobs.action.runNow",
                        )}
                      </Button>
                    );
                  })()}
                </div>

                {selectedCustomScript ? (
                  <div id="jobs-history-output" className="space-y-2">
                    <p className="text-sm font-medium text-[var(--scry-ink2)]">
                      {t("jobs.custom.capturedOutput")}
                    </p>
                    {selectedScriptRuns === null ||
                    (jobHistoryLoading && selectedJobHistory.length === 0) ? (
                      <p className={`text-sm ${JOBS_MUTED_TEXT_CLASS}`}>
                        {t("jobs.loadingRecentRuns")}
                      </p>
                    ) : (
                      <CustomJobCapturedOutput
                        key={selectedInstanceKey ?? ""}
                        runs={selectedJobHistory}
                        scriptRuns={selectedScriptRuns}
                        initialRunId={selectedJobRunId}
                        dateTimeFormat={dateTimeFormat}
                      />
                    )}
                  </div>
                ) : null}

                <div className="space-y-2">
                  <p className="text-sm font-medium text-[var(--scry-ink2)]">
                    {t("jobs.recentRuns")}
                  </p>
                  {jobHistoryLoading ? (
                    <p className={`text-sm ${JOBS_MUTED_TEXT_CLASS}`}>
                      {t("jobs.loadingRecentRuns")}
                    </p>
                  ) : selectedJobHistory.length === 0 ? (
                    <p className={`text-sm ${JOBS_MUTED_TEXT_CLASS}`}>
                      {t("jobs.noRunsYet")}
                    </p>
                  ) : (
                    <div className="space-y-2">
                      {selectedJobHistory.map((run) => {
                        const healthCheckIssues = parseHealthCheckIssues(run);
                        const hashFailures = parseFullHashBackfillFailures(run);

                        return (
                          <div
                            key={run.id}
                            id={`job-run-${run.id}`}
                            className={cn(
                              PANEL_INSET_CLASS,
                              "p-3",
                              run.id === selectedJobRunId &&
                                "ring-1 ring-[var(--scry-accent)]",
                            )}
                          >
                            <div className="flex items-start justify-between gap-3">
                              <div className="space-y-1">
                                <p className={runStatusTone(run.status)}>
                                  {runStatusLabel(run.status, t)}
                                </p>
                                <p
                                  className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}
                                >
                                  {t("jobs.startedAt", {
                                    value: formatDate(
                                      run.startedAt,
                                      t,
                                      dateTimeFormat,
                                    ),
                                  })}
                                </p>
                                <p
                                  className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}
                                >
                                  {t("jobs.completedAt", {
                                    value: formatDate(
                                      run.completedAt,
                                      t,
                                      dateTimeFormat,
                                    ),
                                  })}
                                </p>
                                {run.summaryText ? (
                                  <p className="text-sm text-[var(--scry-ink2)]">
                                    {run.summaryText}
                                  </p>
                                ) : null}
                                {run.errorText ? (
                                  <p className="text-sm text-[var(--scry-danger-text-soft)]">
                                    {run.errorText}
                                  </p>
                                ) : null}
                              </div>
                              <p className={`text-xs ${JOBS_MUTED_TEXT_CLASS}`}>
                                {triggerSourceLabel(run.triggerSource, t)}
                              </p>
                            </div>

                            {healthCheckIssues.length > 0 ? (
                              <div className="mt-3 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] p-3">
                                <p
                                  className={`text-xs uppercase tracking-wide ${JOBS_MUTED_TEXT_CLASS}`}
                                >
                                  {t("jobs.healthCheckIssues")}
                                </p>
                                <div className="mt-2 space-y-2">
                                  {healthCheckIssues.map((issue, index) => (
                                    <div
                                      key={`${run.id}-${issue.source}-${index}`}
                                      className="rounded-[9px] border border-[var(--scry-border3)] bg-[var(--scry-card2)] p-2"
                                    >
                                      <div className="flex items-start justify-between gap-3">
                                        <p className="text-sm font-medium text-[var(--scry-ink2)]">
                                          {formatHealthCheckSource(
                                            issue.source,
                                          )}
                                        </p>
                                        <span
                                          className={`text-xs ${healthCheckStatusTone(issue.status)}`}
                                        >
                                          {formatHealthCheckStatus(
                                            issue.status,
                                            t,
                                          )}
                                        </span>
                                      </div>
                                      <p
                                        className={`mt-1 text-sm ${JOBS_MUTED_TEXT_CLASS}`}
                                      >
                                        {healthCheckMessage(issue, t)}
                                      </p>
                                    </div>
                                  ))}
                                </div>
                              </div>
                            ) : null}

                            {hashFailures.failures.length > 0 ? (
                              <div className="mt-3 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] p-3">
                                <p
                                  className={`text-xs uppercase tracking-wide ${JOBS_MUTED_TEXT_CLASS}`}
                                >
                                  {t("jobs.fullHashBackfillFailures")}
                                </p>
                                <div className="mt-2 space-y-2">
                                  {hashFailures.failures.map(
                                    (failure, index) => (
                                      <div
                                        key={`${run.id}-${failure.mediaFileId}-${index}`}
                                        className="rounded-[9px] border border-[var(--scry-border3)] bg-[var(--scry-card2)] p-2"
                                      >
                                        <p className="break-all text-sm font-medium text-[var(--scry-ink2)]">
                                          {failure.path}
                                        </p>
                                        <p
                                          className={`mt-1 text-sm ${JOBS_MUTED_TEXT_CLASS}`}
                                        >
                                          {failure.reason}
                                        </p>
                                      </div>
                                    ),
                                  )}
                                </div>
                                {hashFailures.notListed > 0 ? (
                                  <p
                                    className={`mt-2 text-xs ${JOBS_MUTED_TEXT_CLASS}`}
                                  >
                                    {t("jobs.fullHashBackfillFailuresMore", {
                                      count: hashFailures.notListed,
                                    })}
                                  </p>
                                ) : null}
                              </div>
                            ) : null}
                          </div>
                        );
                      })}
                    </div>
                  )}
                </div>
              </div>
            </>
          ) : null}
        </SheetContent>
      </Sheet>
    </>
  );
}
