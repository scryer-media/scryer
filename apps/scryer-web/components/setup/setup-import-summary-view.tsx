import { useState, type CSSProperties } from "react";
import {
  ArrowLeftRight,
  CircleCheckBig,
  Download,
  Eye,
  Library,
  RotateCcw,
  Route,
  Rss,
  Server,
  TriangleAlert,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ERROR_REASON_KEYS } from "@/lib/graphql/error-message";
import { Progress } from "@/components/ui/progress";
import { finalizeProgressPercent } from "@/lib/external-import-wizard-orchestration";
import type { UseExternalImportSetupReturn } from "@/lib/hooks/use-external-import-setup";
import { LoadingMark } from "@/components/common/loading-mark";

const SOURCE_IMPORT_ITEM_FAILED = "SOURCE_IMPORT_ITEM_FAILED";

interface SetupImportSummaryViewProps {
  wizard: UseExternalImportSetupReturn;
  t: (key: string, values?: Record<string, unknown>) => string;
  /** Reset connections and route back to Connect (lost-session recovery). */
  onReconnect: () => void;
}

interface StatRow {
  key: string;
  icon: LucideIcon;
  title: string;
  detail: string;
  count: number;
}

const accentTileStyle: CSSProperties = {
  display: "flex",
  alignItems: "center",
  justifyContent: "center",
  flex: "none",
  width: 38,
  height: 38,
  borderRadius: 10,
  background: "rgba(var(--scry-accent-rgb), 0.12)",
  border: "1px solid var(--scry-baccent)",
  color: "var(--scry-accent-text)",
};

const cardStyle: CSSProperties = {
  border: "1px solid var(--scry-border)",
  borderRadius: 16,
  background: "var(--scry-well, var(--scry-bg))",
  padding: "14px 22px",
};

export default function SetupImportSummaryView({
  wizard,
  t,
  onReconnect,
}: SetupImportSummaryViewProps) {
  const {
    summary,
    aggregateProgress,
    warmupComplete,
    warmupFailed,
    warmupErrorMessage,
    warmupSessionLost,
    retryWarmup,
    mappingReady,
    preview,
    previewError,
    loadPreview,
    finalizing,
    finalizeError,
    finalizeProgress,
  } = wizard;

  // The Summary also needs the preview loaded (it yields the root mappings for
  // finalize). If that load fails — distinct endpoint from the warmup, so it can
  // fail even when the warmup itself completed — treat it as a recoverable
  // failure rather than silently leaving Finish disabled with no explanation.
  const previewBlocked = !preview && Boolean(previewError);
  const showFailure = warmupFailed || previewBlocked;
  // A lost session is unrecoverable in place → offer Reconnect (back to Connect)
  // instead of Retry. Other failures are retried in place. Either way, raw
  // GraphQL/transport strings (e.g. "no warmup session …") never reach the UI.
  const rawFailure = warmupErrorMessage ?? previewError;
  const failureTitle = warmupSessionLost
    ? t("setup.importWarmupSessionExpiredTitle")
    : t("setup.importWarmupFailedTitle");
  const failureDetail = warmupSessionLost
    ? t("setup.importWarmupSessionExpired")
    : rawFailure?.replace(/^\[(?:GraphQL|Network)\]\s*/i, "").trim() ||
      t("setup.importWarmupFailedDetail");

  const [retrying, setRetrying] = useState(false);
  const [sourceSecrets, setSourceSecrets] = useState<Record<string, string>>(
    {},
  );
  const handleRetry = async () => {
    setRetrying(true);
    try {
      // Warmup failure → re-warm; preview-only failure → just refetch preview.
      if (warmupFailed) await retryWarmup();
      else await loadPreview();
    } finally {
      setRetrying(false);
    }
  };

  const rows: StatRow[] = [
    {
      key: "libraries",
      icon: Library,
      title: t("setup.summaryLibraries"),
      detail: t("setup.summaryLibrariesDetail"),
      count: summary.libraryCount,
    },
    {
      key: "instances",
      icon: Server,
      title: t("setup.summaryInstancesConnected"),
      detail: t("setup.summaryInstancesConnectedDetail", {
        sonarr: summary.sonarrCount,
        radarr: summary.radarrCount,
      }),
      count: summary.instancesConnected,
    },
    {
      key: "roots",
      icon: Route,
      title: t("setup.summaryRootsMapped"),
      detail: t("setup.summaryRootsMappedDetail"),
      count: summary.rootsMapped,
    },
    ...(summary.pathsRemapped > 0
      ? [
          {
            key: "remapped",
            icon: ArrowLeftRight,
            title: t("setup.summaryPathsRemapped"),
            detail: t("setup.summaryPathsRemappedDetail"),
            count: summary.pathsRemapped,
          },
        ]
      : []),
    {
      key: "clients",
      icon: Download,
      title: t("setup.downloadClients"),
      detail: t("setup.summaryClientsMerged"),
      count: summary.downloadClients,
    },
    {
      key: "indexers",
      icon: Rss,
      title: t("setup.indexers"),
      detail: t("setup.summaryIndexersEnabled"),
      count: summary.indexers,
    },
  ];

  // ── Finalize (background apply) ──────────────────────────────────────────
  // The apply runs server-side after Finish is pressed; show it with the same
  // progress bar the warmup uses, and render its failure in place (the toast
  // alone leaves an operator staring at a dead button).
  const finalizeApplied = finalizeProgress?.completed ?? 0;
  const finalizeTotal = finalizeProgress?.total ?? 0;
  const finalizeDone = finalizeProgress?.status === "COMPLETED";
  const finalizePct = finalizeProgressPercent(
    finalizeApplied,
    finalizeTotal,
    finalizeDone,
  );
  const showFinalizeCard = Boolean(
    finalizing || finalizeProgress || finalizeError,
  );

  const titlesFetched = aggregateProgress?.titlesFetched ?? 0;
  const titlesTotal = aggregateProgress?.titlesTotal ?? 0;
  const pct =
    titlesTotal > 0
      ? Math.round((titlesFetched / titlesTotal) * 100)
      : warmupComplete
        ? 100
        : 0;

  return (
    <div
      id="setup-import-summary-view"
      data-slot="setup-import-summary"
      className="flex flex-col gap-5"
    >
      {preview?.arrSources
        .filter((source) => source.status === "COMPLETED")
        .map((source) => (
          <div key={source.sessionId} style={cardStyle}>
            <p>
              {t("setup.importFileEvidence", {
                source: source.baseUrl,
                direct: source.fileEvidenceDirect,
                history: source.fileEvidenceFromHistory,
              })}
            </p>
            {source.fileEvidencePartial && (
              <p className="text-[var(--scry-warning-text)]">
                {t("setup.importFileEvidencePartial")}
              </p>
            )}
          </div>
        ))}
      <div style={cardStyle} aria-live="polite">
        <h3>{t("setup.sourceImportProgress")}</h3>
        {wizard.executeError && (
          <div role="alert">
            <p>{wizard.executeError}</p>
            <Button onClick={wizard.resumeSourceImport}>
              {t("setup.sourceImportResume")}
            </Button>
          </div>
        )}
        {wizard.sourceRunId && !wizard.sourceJob && (
          <LoadingMark aria-label={t("setup.sourceImportLoading")} />
        )}
        {wizard.sourceJob?.items.map((item) => {
          const unresolved =
            item.state === "failed" || item.state === "interrupted";
          return (
            <div
              key={item.key}
              className="flex flex-wrap items-center gap-3 py-2"
            >
              <span className="min-w-0 flex-1">{item.name}</span>
              <span>{t(`setup.sourceImportState.${item.state}`)}</span>
              {unresolved && (
                <span>
                  {item.reason && ERROR_REASON_KEYS[item.reason]
                    ? t(ERROR_REASON_KEYS[item.reason])
                    : item.message || t("setup.sourceImportItemFailed")}
                </span>
              )}
              {/* The catch-all code carries the server's own connection detail. */}
              {unresolved &&
                item.reason === SOURCE_IMPORT_ITEM_FAILED &&
                item.message && (
                  <span className="basis-full text-sm text-muted-foreground">
                    {item.message}
                  </span>
                )}
              {unresolved && !wizard.sourceJob?.active && (
                <>
                  <Input
                    type="password"
                    autoComplete="off"
                    aria-label={t("setup.sourceImportCredential", {
                      name: item.name,
                    })}
                    placeholder={t("setup.sourceImportCredential", {
                      name: item.name,
                    })}
                    value={sourceSecrets[item.key] ?? ""}
                    onChange={(event) =>
                      setSourceSecrets((previous) => ({
                        ...previous,
                        [item.key]: event.target.value,
                      }))
                    }
                  />
                  <Button
                    disabled={wizard.executing}
                    onClick={() => {
                      void wizard.retrySourceImport(
                        item.key,
                        sourceSecrets[item.key],
                      );
                      setSourceSecrets((previous) => ({
                        ...previous,
                        [item.key]: "",
                      }));
                    }}
                  >
                    {t("setup.sourceImportRetry")}
                  </Button>
                  <Button
                    disabled={wizard.executing}
                    variant="outline"
                    onClick={() => void wizard.skipSourceImport(item.key)}
                  >
                    {t("setup.sourceImportSkip")}
                  </Button>
                </>
              )}
            </div>
          );
        })}
      </div>
      {/* ── Stat list card ─────────────────────────────────────────────── */}
      <div style={cardStyle}>
        {rows.map((row, index) => {
          const Icon = row.icon;
          return (
            <div
              key={row.key}
              style={{
                display: "flex",
                alignItems: "center",
                gap: 14,
                padding: "15px 0",
                borderTop:
                  index === 0 ? undefined : "1px solid var(--scry-hover)",
              }}
            >
              <div style={accentTileStyle}>
                <Icon size={18} strokeWidth={2} aria-hidden />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div
                  style={{
                    fontSize: 14.5,
                    fontWeight: 600,
                    color: "var(--scry-ink2)",
                  }}
                >
                  {row.title}
                </div>
                <div
                  style={{
                    fontSize: 12.5,
                    color: "var(--scry-muted3)",
                  }}
                >
                  {row.detail}
                </div>
              </div>
              <div
                style={{
                  flex: "none",
                  fontFamily: "var(--font-space-grotesk)",
                  fontWeight: 700,
                  fontSize: 22,
                  color: "var(--scry-ink2)",
                  letterSpacing: "-0.02em",
                }}
              >
                {row.count}
              </div>
            </div>
          );
        })}
      </div>

      {/* ── Monitored-status fetch card ────────────────────────────────── */}
      <div style={cardStyle}>
        {showFailure && !retrying ? (
          <div className="flex flex-col gap-3">
            <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
              <div
                style={{
                  ...accentTileStyle,
                  background: "var(--scry-danger-bg)",
                  border: "1px solid var(--scry-danger-border)",
                  color: "var(--scry-danger-text-soft)",
                }}
              >
                <TriangleAlert size={18} strokeWidth={2} aria-hidden />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div
                  style={{
                    fontSize: 14.5,
                    fontWeight: 600,
                    color: "var(--scry-ink2)",
                  }}
                >
                  {failureTitle}
                </div>
                <div style={{ fontSize: 12.5, color: "var(--scry-muted3)" }}>
                  {failureDetail}
                </div>
              </div>
              {warmupSessionLost ? (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={onReconnect}
                >
                  <RotateCcw className="h-4 w-4" />
                  {t("setup.importReconnect")}
                </Button>
              ) : (
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={retrying}
                  onClick={() => void handleRetry()}
                >
                  {retrying ? (
                    <LoadingMark className="h-4 w-4" />
                  ) : (
                    <RotateCcw className="h-4 w-4" />
                  )}
                  {retrying
                    ? t("setup.importWarmupRetrying")
                    : t("setup.retry")}
                </Button>
              )}
            </div>
          </div>
        ) : (
          <>
            <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
              <div style={accentTileStyle}>
                <Eye size={18} strokeWidth={2} aria-hidden />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div
                  style={{
                    fontSize: 14.5,
                    fontWeight: 600,
                    color: "var(--scry-ink2)",
                  }}
                >
                  {warmupComplete
                    ? t("setup.monitoredStatusSynced")
                    : t("setup.fetchingMonitoredStatus")}
                </div>
                <div
                  style={{
                    fontSize: 12.5,
                    color: "var(--scry-muted3)",
                  }}
                >
                  {warmupComplete
                    ? t("setup.monitoredStatusSyncedDetail")
                    : t("setup.fetchingMonitoredStatusDetail")}
                </div>
              </div>
              <div
                style={{
                  flex: "none",
                  fontFamily: "var(--font-space-grotesk)",
                  fontWeight: 700,
                  fontSize: 22,
                  color: warmupComplete
                    ? "var(--scry-success-text-soft)"
                    : "var(--scry-ink2)",
                  letterSpacing: "-0.02em",
                }}
              >
                {pct}%
              </div>
            </div>

            <Progress
              value={pct}
              className="mt-3.5 h-2"
              style={{ background: "var(--scry-page2)" }}
              indicatorClassName={
                warmupComplete ? "bg-[var(--scry-success-solid)]" : undefined
              }
            />

            <div
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
                gap: 12,
                marginTop: 12,
              }}
            >
              <div
                style={{
                  display: "inline-flex",
                  alignItems: "center",
                  gap: 7,
                  fontSize: 12.5,
                  color: warmupComplete
                    ? "var(--scry-success-text-soft)"
                    : "var(--scry-accent-text)",
                }}
              >
                {warmupComplete ? (
                  <CircleCheckBig size={15} strokeWidth={2} aria-hidden />
                ) : (
                  <LoadingMark className="size-[15px]" />
                )}
                <span>
                  {warmupComplete
                    ? t("setup.importGateDoneHint")
                    : t("setup.importGateHint")}
                </span>
              </div>
              <div
                style={{
                  flex: "none",
                  fontFamily: "var(--font-code)",
                  fontSize: 12.5,
                  color: "var(--scry-faint)",
                  whiteSpace: "nowrap",
                }}
              >
                {t("setup.titlesFetched", {
                  fetched: titlesFetched.toLocaleString(),
                  total: titlesTotal.toLocaleString(),
                })}
              </div>
            </div>
          </>
        )}
      </div>

      {/* ── Finalize apply card ────────────────────────────────────────── */}
      {showFinalizeCard ? (
        <div
          id="setup-import-finalize-card"
          data-slot="setup-import-finalize"
          style={cardStyle}
        >
          {finalizeError ? (
            <div
              style={{ display: "flex", alignItems: "center", gap: 14 }}
              data-slot="setup-import-finalize-error"
            >
              <div
                style={{
                  ...accentTileStyle,
                  background: "var(--scry-danger-bg)",
                  border: "1px solid var(--scry-danger-border)",
                  color: "var(--scry-danger-text-soft)",
                }}
              >
                <TriangleAlert size={18} strokeWidth={2} aria-hidden />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div
                  style={{
                    fontSize: 14.5,
                    fontWeight: 600,
                    color: "var(--scry-ink2)",
                  }}
                >
                  {t("setup.importFinalizeFailedTitle")}
                </div>
                <div style={{ fontSize: 12.5, color: "var(--scry-muted3)" }}>
                  {finalizeError
                    .replace(/^\[(?:GraphQL|Network)\]\s*/i, "")
                    .trim() || t("setup.importFinalizeFailed")}
                </div>
              </div>
            </div>
          ) : (
            <>
              <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
                <div style={accentTileStyle}>
                  {finalizeDone ? (
                    <CircleCheckBig size={18} strokeWidth={2} aria-hidden />
                  ) : (
                    <LoadingMark className="size-[18px]" />
                  )}
                </div>
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div
                    style={{
                      fontSize: 14.5,
                      fontWeight: 600,
                      color: "var(--scry-ink2)",
                    }}
                  >
                    {finalizeDone
                      ? t("setup.importApplied")
                      : t("setup.applyingImport")}
                  </div>
                  <div style={{ fontSize: 12.5, color: "var(--scry-muted3)" }}>
                    {finalizeDone
                      ? t("setup.importAppliedDetail")
                      : t("setup.applyingImportDetail")}
                  </div>
                </div>
                <div
                  style={{
                    flex: "none",
                    fontFamily: "var(--font-space-grotesk)",
                    fontWeight: 700,
                    fontSize: 22,
                    color: finalizeDone
                      ? "var(--scry-success-text-soft)"
                      : "var(--scry-ink2)",
                    letterSpacing: "-0.02em",
                  }}
                >
                  {finalizePct}%
                </div>
              </div>

              <Progress
                value={finalizePct}
                className="mt-3.5 h-2"
                style={{ background: "var(--scry-page2)" }}
                indicatorClassName={
                  finalizeDone ? "bg-[var(--scry-success-solid)]" : undefined
                }
              />

              {finalizeTotal > 0 ? (
                <div
                  style={{
                    marginTop: 12,
                    textAlign: "right",
                    fontFamily: "var(--font-code)",
                    fontSize: 12.5,
                    color: "var(--scry-faint)",
                  }}
                >
                  {t("setup.titlesApplied", {
                    applied: finalizeApplied.toLocaleString(),
                    total: finalizeTotal.toLocaleString(),
                  })}
                </div>
              ) : null}
            </>
          )}
        </div>
      ) : null}

      {/* Unmapped-root notice: finalize requires every detected source root to
          be mapped, so explain a disabled Finish instead of failing later. */}
      {warmupComplete && !mappingReady ? (
        <div
          style={{
            ...cardStyle,
            borderColor: "var(--scry-warning-border)",
            display: "flex",
            alignItems: "center",
            gap: 10,
            fontSize: 12.5,
            color: "var(--scry-warning-text)",
          }}
        >
          <TriangleAlert
            size={16}
            strokeWidth={2}
            aria-hidden
            style={{ flex: "none" }}
          />
          <span>{t("setup.importUnmappedRootsNotice")}</span>
        </div>
      ) : null}
    </div>
  );
}
