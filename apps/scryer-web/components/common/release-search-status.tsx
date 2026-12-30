import * as React from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { Release } from "@/lib/types";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { indexerSkipReasonText } from "@/lib/utils/indexer-skip-reason";
import type { InteractiveSearchPresentation } from "@/lib/utils/interactive-search-presentation";
import { unroutableResultsKey } from "@/lib/utils/unroutable-results";

/**
 * The line above an interactive search's results: a small spinner and the
 * running release and indexer counts while the search runs, then what the run
 * did, with any failed or skipped indexers called out below it. Every
 * interactive search (movie, season, episode) shows the same status.
 */
export function ReleaseSearchSummary({
  presentation,
  results,
  dataUi,
}: {
  presentation: InteractiveSearchPresentation;
  results: Release[];
  dataUi: string;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const description = React.useMemo(() => {
    if (presentation.showProgress) {
      return t("title.contextReleaseSearchProgress", {
        releaseCount: results.length,
        done: presentation.completedIndexerCount,
        total: presentation.totalIndexerCount,
      });
    }
    // Report what the run did, not which sources happened to return
    // results: an indexer that answered with nothing still searched, and one
    // that failed or was skipped is called out on its own line below.
    if (presentation.totalIndexerCount > 0) {
      return t("title.contextReleaseSearchSummaryDetailed", {
        releaseCount: results.length,
        searched: presentation.searchedIndexerCount,
        total: presentation.totalIndexerCount,
      });
    }
    const sourceCount = new Set(
      results
        .map((release) => release.source?.trim())
        .filter((source): source is string => Boolean(source)),
    ).size;
    return t("title.contextReleaseSearchSummary", {
      releaseCount: results.length,
      indexerCount: sourceCount,
    });
  }, [presentation, results, t]);

  if (!presentation.showProgress && !presentation.showFinalSummary) {
    return null;
  }

  return (
    <div className="min-w-0 flex-1">
      <p
        className="flex items-center gap-1.5 truncate text-[11.5px] text-[var(--scry-faint)]"
        data-ui={dataUi}
        data-search-state={presentation.showProgress ? "searching" : "done"}
      >
        {presentation.showProgress ? (
          <LoadingMark
            className="h-3 w-3 shrink-0"
            label={t("label.searching")}
          />
        ) : null}
        <span className="truncate">{description}</span>
      </p>
      {presentation.showFinalSummary &&
      presentation.failedIndexerNames.length > 0 ? (
        <p className="mt-0.5 truncate text-[11.5px] text-[var(--scry-danger-text)]">
          {t("title.contextReleaseSearchIndexerFailures", {
            count: presentation.failedIndexerNames.length,
            names: presentation.failedIndexerNames.join(", "),
          })}
        </p>
      ) : null}
      {presentation.showFinalSummary &&
      presentation.skippedIndexers.length > 0 ? (
        <p
          className="mt-0.5 truncate text-[11.5px] text-[var(--scry-faint)]"
          title={presentation.skippedIndexers
            .map((indexer) => {
              const reason = indexerSkipReasonText(
                { ...indexer, failureReason: indexer.reason },
                t,
                (instant) => formatUiDateTime(instant, dateTimeFormat),
              );
              return reason ? `${indexer.name}: ${reason}` : indexer.name;
            })
            .join("\n")}
        >
          {t("title.contextReleaseSearchIndexerSkipped", {
            count: presentation.skippedIndexers.length,
            names: presentation.skippedIndexers
              .map((indexer) => indexer.name)
              .join(", "),
          })}
        </p>
      ) : null}
      {presentation.showFinalSummary &&
      presentation.partlySearchedIndexers.length > 0 ? (
        <p
          className="mt-0.5 truncate text-[11.5px] text-[var(--scry-faint)]"
          data-ui={`${dataUi}-partly-searched`}
          title={presentation.partlySearchedIndexers
            .map((indexer) =>
              indexer.retryAfterSeconds !== null
                ? t("title.contextReleaseSearchIndexerRetryAfter", {
                    name: indexer.name,
                    seconds: indexer.retryAfterSeconds,
                  })
                : indexer.name,
            )
            .join("\n")}
        >
          {t("title.contextReleaseSearchIndexerPartlySearched", {
            count: presentation.partlySearchedIndexers.length,
            names: presentation.partlySearchedIndexers
              .map((indexer) => indexer.name)
              .join(", "),
          })}
        </p>
      ) : null}
      {presentation.showFinalSummary
        ? presentation.unroutableResults.map((summary) => (
            <p
              key={summary.reason}
              className="mt-0.5 truncate text-[11.5px] text-[var(--scry-warning-text)]"
              data-unroutable-reason={summary.reason}
            >
              {t(unroutableResultsKey(summary.reason), {
                count: summary.count,
                names: summary.indexerNames.join(", "),
              })}
            </p>
          ))
        : null}
    </div>
  );
}

/** The large spinner shown in place of results until the first release arrives. */
export function ReleaseSearchLoader() {
  const t = useTranslate();
  return (
    <div className="flex flex-col items-center justify-center gap-4 py-16">
      <LoadingMark
        size="full"
        className="h-10 w-10 text-[var(--scry-accent-text)]"
      />
      <p className="text-lg text-muted-foreground">{t("label.searching")}</p>
    </div>
  );
}
