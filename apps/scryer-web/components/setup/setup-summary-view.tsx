import { Check, ClipboardCheck, Minus } from "lucide-react";
import { useQuery } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  SETUP_FOOTER_CLASS,
  SetupBackButton,
  SetupPanel,
  SetupPrimaryButton,
  SetupStepHeader,
} from "./setup-chrome";
import { Card, CardContent } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { useFacets } from "@/lib/facets/use-facets";
import type {
  ExternalImportMonitorWarmupPhaseProgress,
  ExternalImportMonitorWarmupProgress,
} from "@/lib/types/external-import";
import { SCORING_PERSONA_CHOICES } from "@/lib/constants/quality-profiles";
import { setupSummaryQuery } from "@/lib/graphql/queries";
import type { ViewCategoryId } from "@/lib/types/quality-profiles";
import {
  setupSummary,
  type SetupSummary,
  type SetupSummaryData,
} from "@/lib/utils/setup-summary";

interface SummaryItem {
  label: string;
  value: string;
  code?: boolean;
  /** Nothing was set up here, so it gets no tick. */
  notSet?: boolean;
}

interface SetupSummaryViewProps {
  t: (key: string) => string;
  importedDcCount?: number;
  importedIdxCount?: number;
  monitorWarmupProgress?: ExternalImportMonitorWarmupProgress | null;
  monitorWarmupError?: string | null;
  onFinish?: () => void;
  onImportOnly?: () => void;
  onImportAndScan?: () => void;
  onBack: () => void;
  finishing: boolean;
  finishingAction?: "finish" | "importOnly" | "importAndScan" | null;
}

function formatQuality(
  quality: SetupSummary["quality"],
  t: (key: string) => string,
): string {
  const FACET_LABELS: Record<ViewCategoryId, string> = {
    MOVIE: t("setup.facetMovies"),
    SERIES: t("setup.facetSeries"),
    ANIME: t("setup.facetAnime"),
  };
  return quality
    .map(({ facet, quality: target, persona }) => {
      const personaChoice = SCORING_PERSONA_CHOICES.find(
        (choice) => choice.value === persona,
      );
      return `${FACET_LABELS[facet]}: ${target} ${personaChoice ? t(personaChoice.labelKey) : persona}`;
    })
    .join(", ");
}

function activeWarmupPhaseState(
  progress: ExternalImportMonitorWarmupProgress,
  t: (key: string) => string,
): {
  label: string;
  totalKnown: boolean;
  phaseProgress: ExternalImportMonitorWarmupPhaseProgress;
} {
  switch (progress.phase) {
    // Prowlarr discovery sessions report this phase; the monitor warmup this
    // view renders never enters it, but the union must stay exhaustive.
    case "LOADING_INDEXERS":
      return {
        label: t("setup.monitorWarmupLoadingIndexers"),
        totalKnown: progress.overallTotalKnown,
        phaseProgress: progress.overallProgress,
      };
    case "LOADING_MOVIES":
      return {
        label: t("setup.monitorWarmupLoadingMovies"),
        totalKnown: progress.moviesTotalKnown,
        phaseProgress: progress.moviesProgress,
      };
    case "LOADING_SERIES":
      return {
        label: t("setup.monitorWarmupLoadingSeries"),
        totalKnown: progress.seriesTotalKnown,
        phaseProgress: progress.seriesProgress,
      };
    case "LOADING_EPISODES":
      return {
        label: t("setup.monitorWarmupLoadingEpisodes"),
        totalKnown: progress.episodeFetchTotalKnown,
        phaseProgress: progress.episodeFetchProgress,
      };
    case "BUILDING_SNAPSHOT":
      return {
        label: t("setup.monitorWarmupBuildingSnapshot"),
        totalKnown: progress.snapshotBuildTotalKnown,
        phaseProgress: progress.snapshotBuildProgress,
      };
    case "READY":
      return {
        label: t("setup.monitorWarmupReady"),
        totalKnown: progress.overallTotalKnown,
        phaseProgress: progress.overallProgress,
      };
  }
}

export function SetupSummaryView({
  t,
  importedDcCount,
  importedIdxCount,
  monitorWarmupProgress,
  monitorWarmupError,
  onFinish,
  onImportOnly,
  onImportAndScan,
  onBack,
  finishing,
  finishingAction,
}: SetupSummaryViewProps) {
  const isImportPath =
    importedDcCount !== undefined || importedIdxCount !== undefined;
  const { isVisible } = useFacets();
  // Every step has been left by now, so what is saved is the whole answer.
  const [{ data, error, fetching }, reload] = useQuery<SetupSummaryData>({
    query: setupSummaryQuery,
    requestPolicy: "network-only",
  });
  const summary = data && !error ? setupSummary(data, isVisible) : null;
  const warmupPhaseState = monitorWarmupProgress
    ? activeWarmupPhaseState(monitorWarmupProgress, t)
    : null;
  const showWarmupCard = Boolean(
    isImportPath &&
    (monitorWarmupError ||
      (monitorWarmupProgress && monitorWarmupProgress.status !== "COMPLETED")),
  );
  const warmupPercent =
    warmupPhaseState &&
    warmupPhaseState.totalKnown &&
    warmupPhaseState.phaseProgress.total > 0
      ? Math.round(
          (warmupPhaseState.phaseProgress.completed /
            warmupPhaseState.phaseProgress.total) *
            100,
        )
      : null;

  /** A step's line; `empty` stands in when nothing was saved. */
  const stepItem = (
    label: string,
    value: string,
    empty: string,
    code?: boolean,
  ): SummaryItem =>
    value ? { label, value, code } : { label, value: empty, notSet: true };

  const items: SummaryItem[] = summary
    ? [
        stepItem(
          t("setup.summaryPersona"),
          formatQuality(summary.quality, t),
          t("setup.summarySkipped"),
        ),
        stepItem(
          t("setup.summaryMediaPaths"),
          summary.mediaPaths.join(", "),
          t("label.none"),
          true,
        ),
      ]
    : [];

  if (isImportPath) {
    if (importedDcCount !== undefined && importedDcCount > 0) {
      items.push({
        label: t("setup.summaryDownloadClient"),
        value: `${importedDcCount} ${t("setup.summaryImportedClients")}`,
      });
    }
    if (importedIdxCount !== undefined && importedIdxCount > 0) {
      items.push({
        label: t("setup.summaryIndexer"),
        value: `${importedIdxCount} ${t("setup.summaryImportedIndexers")}`,
      });
    }
  } else if (summary) {
    items.push(
      stepItem(
        t("setup.summaryDownloadClient"),
        summary.downloadClients.join(", "),
        t("setup.summarySkipped"),
      ),
      stepItem(
        t("setup.summaryIndexer"),
        summary.indexers.join(", "),
        t("setup.summarySkipped"),
      ),
    );
  }

  return (
    <SetupPanel className="flex flex-col gap-6">
      <SetupStepHeader
        icon={ClipboardCheck}
        title={t("setup.summaryTitle")}
        subtitle={t("setup.summaryDescription")}
      />
      <Card className="mx-auto w-full max-w-md">
        <CardContent className="flex flex-col gap-3 p-5 max-sm:p-0">
          {summary ? null : fetching ? (
            <p
              role="status"
              className="flex items-center gap-2 text-sm text-muted-foreground"
            >
              <LoadingMark className="h-4 w-4" />
              {t("label.loading")}
            </p>
          ) : (
            <div className="flex flex-wrap items-center justify-between gap-3">
              <p
                role="alert"
                className="text-sm text-[var(--scry-danger-text)]"
              >
                {t("status.failedToLoad")}
              </p>
              <Button
                id="setup-summary-retry"
                variant="outline"
                size="sm"
                onClick={() => reload({ requestPolicy: "network-only" })}
              >
                {t("label.retry")}
              </Button>
            </div>
          )}
          {items.map((item) => (
            <div key={item.label} className="flex items-start gap-3">
              {item.notSet ? (
                <Minus className="mt-0.5 h-4 w-4 flex-none text-muted-foreground" />
              ) : (
                <Check className="mt-0.5 h-4 w-4 flex-none text-[var(--scry-success-text-soft)]" />
              )}
              <div className="min-w-0">
                <p className="text-sm font-medium">{item.label}</p>
                <p
                  className={
                    item.code
                      ? "font-[family-name:var(--font-code)] text-sm break-words text-muted-foreground"
                      : "text-sm text-muted-foreground"
                  }
                >
                  {item.value}
                </p>
              </div>
            </div>
          ))}
        </CardContent>
      </Card>
      {showWarmupCard ? (
        <Card className="mx-auto w-full max-w-md border-[var(--scry-success-border)]">
          <CardContent className="flex flex-col gap-3 p-5 max-sm:p-0">
            <div className="space-y-1">
              <p className="text-sm font-medium">
                {t("setup.monitorWarmupTitle")}
              </p>
              <p className="text-sm text-muted-foreground">
                {monitorWarmupError
                  ? t("setup.monitorWarmupFailed")
                  : monitorWarmupProgress?.status === "FAILED"
                    ? t("setup.monitorWarmupFailed")
                    : monitorWarmupProgress?.status === "CANCELED"
                      ? t("setup.monitorWarmupCanceled")
                      : t("setup.monitorWarmupDescription")}
              </p>
            </div>
            {monitorWarmupProgress && warmupPhaseState ? (
              <div className="space-y-2">
                <div className="flex items-center justify-between gap-3 text-sm">
                  <span className="font-medium">{warmupPhaseState.label}</span>
                  {warmupPercent !== null ? (
                    <span>{warmupPercent}%</span>
                  ) : null}
                </div>
                <Progress
                  value={warmupPercent ?? undefined}
                  indeterminate={warmupPercent === null}
                  indicatorClassName="bg-[var(--scry-success-solid)]"
                />
                <p className="text-xs text-muted-foreground">
                  {warmupPhaseState.totalKnown
                    ? `${warmupPhaseState.phaseProgress.completed} / ${warmupPhaseState.phaseProgress.total}`
                    : t("setup.monitorWarmupQueued")}
                </p>
                {monitorWarmupProgress.errorMessage ? (
                  <p className="text-xs text-destructive">
                    {monitorWarmupProgress.errorMessage}
                  </p>
                ) : null}
              </div>
            ) : monitorWarmupError ? (
              <p className="text-xs text-destructive">{monitorWarmupError}</p>
            ) : null}
          </CardContent>
        </Card>
      ) : null}
      <div id="setup-summary-view" className={`${SETUP_FOOTER_CLASS} pt-2`}>
        <SetupBackButton id="setup-summary-back" onClick={onBack}>
          {t("setup.back")}
        </SetupBackButton>
        {isImportPath && onImportOnly && onImportAndScan ? (
          <div className="flex flex-wrap items-center justify-end gap-2">
            <Button
              id="setup-summary-import-only"
              variant="outline"
              onClick={onImportOnly}
              disabled={finishing}
            >
              {finishingAction === "importOnly"
                ? t("setup.importing")
                : t("setup.importOnly")}
            </Button>
            <Button
              id="setup-summary-import-and-scan"
              onClick={onImportAndScan}
              disabled={finishing}
            >
              {finishingAction === "importAndScan"
                ? t("setup.importing")
                : t("setup.importAndScan")}
            </Button>
          </div>
        ) : (
          <SetupPrimaryButton
            id="setup-summary-finish"
            onClick={onFinish}
            disabled={finishing}
          >
            {finishing ? t("label.saving") : t("setup.finish")}
          </SetupPrimaryButton>
        )}
      </div>
    </SetupPanel>
  );
}
