import { grabDecisionText } from "@/lib/utils/release-decision-code";
import { importSkipReasonLabelKey } from "@/lib/utils/import-skip-reason";
import { importSourceFaultLabelKey } from "@/lib/utils/import-source-fault";
import type { TitleHistoryEvent } from "@/lib/types";
import { ScoreStat, ScoreValue } from "@/components/common/score-log";
import { toScoreLogEntries } from "@/lib/utils/score-log";
import { useTranslate } from "@/lib/context/translate-context";
import {
  historyComparisonLabel,
  type HistoryEpisodeDisplay,
} from "@/lib/utils/history-episodes";
import {
  historyEventEnvelopeData,
  historyEventFacts,
  type HistoryEventFact,
} from "@/lib/utils/history-event-facts";
import { formatSanitizedHistoryValue } from "@/lib/utils/history-redaction";
import { cn } from "@/lib/utils";
import { titleMoveHistoryDetails } from "@/lib/utils/history-moves";
import { selectorId } from "@/lib/utils/dom-ids";
import { DecidedByBadge } from "@/components/common/decided-by-badge";
import {
  importLinkFallbackLabelKey,
  importPlacementLabelKey,
} from "@/lib/utils/history-placements";

const friendlyKeys: Record<string, string> = {
  import_id: "Import ID",
  client_id: "Client ID",
  client_name: "Client Name",
  client_type: "Client Type",
  indexer: "Indexer",
  download_client: "Download Client",
  download_client_name: "Client Name",
  download_id: "Download ID",
  download_url: "Download URL",
  nzb_info_url: "NZB Info",
  release_group: "Release Group",
  size: "Size",
  source_path: "Source Path",
  source_ref: "Source Ref",
  source_hint: "Source Hint",
  dest_path: "Destination",
  dropped_path: "Dropped Path",
  imported_path: "Imported Path",
  reason: "Reason",
  message: "Message",
  age: "Age",
  protocol: "Protocol",
  indexer_flags: "Indexer Flags",
  release_type: "Release Type",
  source_system: "Source System",
  skip_reason: "Skip Reason",
  error_message: "Error",
  blocklist_reason: "Blocklist Reason",
};

const structuredDataKeys = new Set([
  "import_id",
  "download_id",
  "client_id",
  "client_name",
  "source_system",
  "source_ref",
  "source_hint",
  "skip_reason",
  "source_path",
  "dest_path",
  "reason",
  "blocklist_reason",
  "file_placements",
]);

function formatKey(key: string): string {
  return (
    friendlyKeys[key] ??
    key.replace(/_/g, " ").replace(/\b\w/g, (c) => c.toUpperCase())
  );
}

function formatValue(value: unknown, key?: string): string {
  return formatSanitizedHistoryValue(value, key);
}

function parseDataJson(raw: unknown): Record<string, unknown> | null {
  if (!raw) return null;
  try {
    const parsed = raw;
    if (
      typeof parsed === "object" &&
      parsed !== null &&
      !Array.isArray(parsed)
    ) {
      return parsed as Record<string, unknown>;
    }
    return null;
  } catch {
    return null;
  }
}

type HistoryEventDetailEntry = {
  key: string;
  value: string;
  /** Stable code beside the reason; the reason text is the fallback. */
  code?: string | null;
  /** The reason's label, when the client knows its cause. */
  labelKey?: string | null;
};

const DOWNLOAD_REASON_KEYS: Readonly<Record<string, string>> = {
  DOWNLOAD_CLIENT_ITEM_MISSING: "history.downloadMissing",
};

const REASON_CODE_KEYS: Readonly<Record<string, string>> = {
  MEDIA_IMPORT_MATCHES_BAD_FILE: "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE",
  DOWNLOAD_FAILURE_STALLED: "error.reason.DOWNLOAD_FAILURE_STALLED",
};

export function buildHistoryEventDetail(event: TitleHistoryEvent): {
  structuredDetails: HistoryEventDetailEntry[];
  facts: HistoryEventFact[];
  rawDetails: Array<[string, unknown]>;
  hasDetail: boolean;
} {
  const data = parseDataJson(event.dataJson);
  const moveDetails = titleMoveHistoryDetails(event);
  if (moveDetails) {
    return {
      structuredDetails: moveDetails,
      facts: [],
      rawDetails: [],
      hasDetail: true,
    };
  }
  const entries: Array<HistoryEventDetailEntry | null> = [
    event.importId ? { key: "import_id", value: event.importId } : null,
    event.downloadId ? { key: "download_id", value: event.downloadId } : null,
    event.clientId && !event.clientName
      ? { key: "client_id", value: event.clientId }
      : null,
    event.clientName ? { key: "client_name", value: event.clientName } : null,
    event.sourceSystem
      ? { key: "source_system", value: event.sourceSystem }
      : null,
    event.sourceRef ? { key: "source_ref", value: event.sourceRef } : null,
    event.sourceProvider
      ? { key: "source_provider", value: event.sourceProvider }
      : event.sourceHint
        ? { key: "source_hint", value: event.sourceHint }
        : null,
    event.skipReason ? { key: "skip_reason", value: event.skipReason } : null,
    event.sourcePath ? { key: "source_path", value: event.sourcePath } : null,
    event.destPath ? { key: "dest_path", value: event.destPath } : null,
    event.failureReason || event.importSourceFault
      ? {
          key: "reason",
          value: event.failureReason ?? event.importSourceFault ?? "",
          code: event.failureReasonCode,
          labelKey: importSourceFaultLabelKey(event.importSourceFault),
        }
      : null,
    event.blocklistReason
      ? { key: "blocklist_reason", value: event.blocklistReason }
      : null,
  ];
  const structuredDetails = entries.filter(
    (entry): entry is HistoryEventDetailEntry => entry !== null,
  );
  const facts = historyEventFacts(
    event.dataJson,
    new Set(
      [
        event.sourcePath,
        event.destPath,
        ...(event.filePlacements ?? []).map((placement) => placement.path),
      ].filter((path) => path != null),
    ),
  );
  // An event recorded with its type is told by its fields and facts; the row
  // already names the title and what happened.
  const rawDetails =
    historyEventEnvelopeData(event.dataJson) !== null
      ? []
      : Object.entries(data ?? {}).filter(
          ([key]) => key !== "title" && !structuredDataKeys.has(key),
        );
  const hasDetail =
    Boolean(event.scoring) ||
    (event.filePlacements?.length ?? 0) > 0 ||
    structuredDetails.length > 0 ||
    facts.length > 0 ||
    rawDetails.length > 0;

  return {
    structuredDetails,
    facts,
    rawDetails,
    hasDetail,
  };
}

const NO_EPISODES: ReadonlyMap<string, HistoryEpisodeDisplay> = new Map();

export function HistoryEventDetailContent({
  event,
  episodesById = NO_EPISODES,
}: {
  event: TitleHistoryEvent;
  /** The event's episodes, once looked up. */
  episodesById?: ReadonlyMap<string, HistoryEpisodeDisplay>;
}) {
  const t = useTranslate();
  const scoring = event.scoring;
  const { structuredDetails, facts, rawDetails, hasDetail } =
    buildHistoryEventDetail(event);

  if (!hasDetail) {
    return null;
  }

  return (
    <div className="@container/history-detail min-w-0 space-y-3 [overflow-wrap:anywhere]">
      {scoring ? (
        <div className="space-y-1 text-xs">
          <ScoreStat
            id={`history-event-score-${event.id}`}
            label={t("scoring.score")}
            score={scoring.candidateScore}
            entries={toScoreLogEntries(scoring.entries)}
            meta={
              scoring.previousScore != null ? (
                <>
                  {t("scoring.previous")}{" "}
                  <ScoreValue score={scoring.previousScore} />
                  {scoring.delta != null ? (
                    <>
                      {" "}
                      · {t("scoring.change")}{" "}
                      <ScoreValue score={scoring.delta} />
                    </>
                  ) : null}
                </>
              ) : scoring.delta != null ? (
                <>
                  {t("scoring.change")} <ScoreValue score={scoring.delta} />
                </>
              ) : null
            }
          />
          <div>
            <span className="text-muted-foreground">
              {t("scoring.decision")}
            </span>{" "}
            {grabDecisionText(scoring.decisionCode, t)}
          </div>
          <DecidedByBadge
            id={selectorId("history-event-decided-by", event.id)}
            step={scoring.decidedBy}
          />
          {scoring.comparisons.length > 1 ? (
            <ul className="space-y-0.5">
              {scoring.comparisons.map((comparison) => (
                <li
                  key={comparison.fileId}
                  className="flex flex-wrap items-baseline gap-x-1.5"
                >
                  <span className="text-muted-foreground">
                    {historyComparisonLabel(
                      comparison.episodeIds,
                      episodesById,
                      t,
                    )}
                  </span>
                  <ScoreValue score={comparison.previousScore} /> →{" "}
                  <ScoreValue score={scoring.candidateScore} />
                  (<ScoreValue score={comparison.delta} />)
                </li>
              ))}
            </ul>
          ) : null}
        </div>
      ) : null}
      {event.filePlacements?.length ? (
        <div
          id={selectorId("history-event-placements", event.id)}
          className="grid min-w-0 grid-cols-1 gap-x-3 gap-y-1 text-xs @min-[28rem]/history-detail:grid-cols-[max-content_minmax(0,1fr)]"
        >
          <span className="text-muted-foreground">
            {t("history.placement")}
          </span>
          <ul className="min-w-0 space-y-0.5">
            {event.filePlacements.map((placement) => {
              const placementKey = importPlacementLabelKey(placement.placement);
              const fallback = placement.linkFallback;
              const fallbackKey = fallback
                ? importLinkFallbackLabelKey(fallback.cause)
                : null;
              return (
                <li key={placement.path} className="min-w-0">
                  <span
                    className={cn(
                      "text-foreground",
                      fallback?.cause === "FAILED" &&
                        "text-[var(--scry-warning-text)]",
                    )}
                  >
                    {fallback
                      ? fallbackKey
                        ? t(fallbackKey)
                        : fallback.cause
                      : placementKey
                        ? t(placementKey)
                        : placement.placement}
                  </span>
                  {fallback ? (
                    <span className="text-muted-foreground">
                      {" "}
                      ({fallback.reason}
                      {fallback.osErrorCode != null
                        ? `, ${t("history.linkFallbackError", { code: fallback.osErrorCode })}`
                        : ""}
                      )
                    </span>
                  ) : null}
                  {event.filePlacements!.length > 1 ? (
                    <div className="font-[family-name:var(--font-code)] text-muted-foreground">
                      {formatValue(placement.path, "dest_path")}
                    </div>
                  ) : null}
                </li>
              );
            })}
          </ul>
        </div>
      ) : null}
      {structuredDetails.map(({ key, value, code, labelKey }) => (
        <div
          key={key}
          className="grid min-w-0 grid-cols-1 gap-x-3 gap-y-1 text-xs @min-[28rem]/history-detail:grid-cols-[max-content_minmax(0,1fr)]"
        >
          <span className="text-muted-foreground">{formatKey(key)}</span>
          <span
            className={cn(
              "min-w-0 text-foreground",
              key.endsWith("_path") && "font-[family-name:var(--font-code)]",
            )}
          >
            {labelKey
              ? t(labelKey)
              : key === "reason" && code && REASON_CODE_KEYS[code]
                ? t(REASON_CODE_KEYS[code])
                : key === "reason" && DOWNLOAD_REASON_KEYS[value]
                  ? t(DOWNLOAD_REASON_KEYS[value])
                  : key === "skip_reason" &&
                      importSkipReasonLabelKey(String(value))
                    ? t(importSkipReasonLabelKey(String(value))!)
                    : formatValue(value, key)}
          </span>
        </div>
      ))}
      {facts.map(({ labelKey, value, valueKey }) => (
        <div
          key={labelKey}
          className="grid min-w-0 grid-cols-1 gap-x-3 gap-y-1 text-xs @min-[28rem]/history-detail:grid-cols-[max-content_minmax(0,1fr)]"
        >
          <span className="text-muted-foreground">{t(labelKey)}</span>
          <span className="min-w-0 whitespace-pre-line text-foreground">
            {valueKey ? t(valueKey) : formatValue(value)}
          </span>
        </div>
      ))}
      {rawDetails.map(([key, value]) => (
        <div
          key={key}
          className="grid min-w-0 grid-cols-1 gap-x-3 gap-y-1 text-xs @min-[28rem]/history-detail:grid-cols-[max-content_minmax(0,1fr)]"
        >
          <span className="text-muted-foreground">{formatKey(key)}</span>
          <span className="min-w-0 text-foreground">
            {key === "skip_reason" && importSkipReasonLabelKey(String(value))
              ? t(importSkipReasonLabelKey(String(value))!)
              : formatValue(value, key)}
          </span>
        </div>
      ))}
    </div>
  );
}
