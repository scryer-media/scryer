import { useState } from "react";
import { AlertCircle } from "lucide-react";

import { DownloadClientTypeLogo } from "@/components/common/download-client-type-logo";
import { ActivityProgressBar } from "@/components/views/activity-progress-bar";
import { ActivityQueueSeedingProgress } from "@/components/views/activity/queue-row-presentation";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  DownloadDisplayState,
  DownloadQueueItem,
} from "@/lib/types/download-queue";
import { cn } from "@/lib/utils";
import {
  queueStateClasses,
  queueStateLabels,
} from "@/lib/utils/activity-utils";
import { formatByteCount } from "@/lib/utils/byte-size";
import { movieOverviewProgress } from "@/lib/utils/movie-overview-progress";
import {
  buildQueueStatusDetail,
  downloadQueueItemIdentityKey,
} from "@/lib/utils/download-queue";
import { episodeQueueProgressIsIndeterminate } from "@/lib/utils/episode-download-activity";

function formatProgress(progressPercent: number): number {
  if (!Number.isFinite(progressPercent)) {
    return 0;
  }
  if (progressPercent < 0) {
    return 0;
  }
  if (progressPercent > 100) {
    return 100;
  }
  return Math.round(progressPercent);
}

function parseByteCount(sizeBytes: number | string | null): number | null {
  if (sizeBytes === null || sizeBytes === "") {
    return null;
  }
  const bytes =
    typeof sizeBytes === "number" ? sizeBytes : Number.parseFloat(sizeBytes);
  if (!Number.isFinite(bytes) || bytes < 0) {
    return null;
  }
  return bytes;
}

function queueItemProgress(item: DownloadQueueItem): {
  percent: number;
  remainingLabel: string | null;
} {
  const transferBytes = parseByteCount(item.importTransferBytes);
  const transferTotalBytes = parseByteCount(item.importTransferTotalBytes);
  if (
    item.displayState === "IMPORTING" &&
    item.importTransferPhase !== null &&
    transferBytes !== null &&
    transferTotalBytes !== null &&
    transferTotalBytes > 0
  ) {
    return {
      percent: formatProgress((transferBytes / transferTotalBytes) * 100),
      remainingLabel: `${formatByteCount(transferBytes)} / ${formatByteCount(transferTotalBytes)}`,
    };
  }
  return {
    percent: formatProgress(item.progressPercent),
    remainingLabel: formatRemainingDuration(item.remainingSeconds),
  };
}

function formatRemainingDuration(
  remainingSeconds: number | null,
): string | null {
  if (remainingSeconds === null || !Number.isFinite(remainingSeconds)) {
    return null;
  }
  const totalSeconds = Math.max(0, Math.floor(remainingSeconds));
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, "0")}:${seconds
      .toString()
      .padStart(2, "0")}`;
  }
  return `${minutes}:${seconds.toString().padStart(2, "0")}`;
}

const PROGRESS_BAR_COLORS: Record<DownloadDisplayState, string> = {
  QUEUED: "bg-gray-400",
  DOWNLOADING: "bg-[var(--scry-info-solid)]",
  PAUSED: "bg-[var(--scry-warning-solid)]",
  POST_PROCESSING: "bg-[var(--scry-info-solid)]",
  COMPLETED: "bg-[var(--scry-success-solid)]",
  IMPORTED_SEEDING: "bg-[var(--scry-success-solid)]",
  FAILED: "bg-[var(--scry-danger-solid)]",
  WARNING: "bg-[var(--scry-warning-solid)]",
  IMPORTING: "bg-[var(--scry-info-solid)]",
  IMPORT_PENDING: "bg-[rgb(var(--scry-accent-rgb))]",
  IMPORT_BLOCKED: "bg-muted-foreground",
  IMPORT_FAILED: "bg-muted-foreground",
  IGNORED: "bg-muted-foreground",
  REMOVING: "bg-[var(--scry-info-solid)]",
  REMOVE_FAILED: "bg-[var(--scry-danger-solid)]",
  UNKNOWN: "bg-muted-foreground",
};

function queueStatusLabel(
  queueItem: DownloadQueueItem,
  t: ReturnType<typeof useTranslate>,
): string {
  const stateKey = queueItem.displayState;
  const stageLabel =
    queueItem.attentionReason?.trim() ??
    queueItem.trackedStatusMessages[0]?.trim() ??
    "";
  if (stateKey === "POST_PROCESSING" && stageLabel.length > 0) {
    return stageLabel;
  }
  if (queueItem.importTransferPhase === "COPYING") {
    return t("queue.transfer.copying");
  }
  if (queueItem.importTransferPhase === "EXTRACTING") {
    return t("queue.transfer.extracting");
  }
  if (queueItem.importTransferPhase === "FINALIZING") {
    return t("queue.transfer.finalizing");
  }
  if (queueItem.importTransferPhase === "VERIFYING") {
    return t("move.checkpointState.VERIFYING");
  }
  if (queueItem.importTransferPhase === "WAITING") {
    return t("move.checkpointState.PENDING");
  }
  return t(queueStateLabels[stateKey]);
}

export function MovieOverviewDownloadList({
  items,
  className,
}: {
  items: DownloadQueueItem[];
  className?: string;
}) {
  const t = useTranslate();

  return (
    <div className={cn("space-y-3", className)}>
      {items.map((item) => {
        const detail = buildQueueStatusDetail(item, t);
        const rowId = downloadQueueItemIdentityKey(item);

        return (
          <div
            key={rowId}
            className="rounded-xl border border-border/70 bg-card/70 px-4 py-3"
          >
            <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
              <div className="min-w-0 flex-1 space-y-2">
                <div className="flex items-start gap-3">
                  <div className="mt-0.5 rounded-md border border-border/70 bg-background/80 p-1.5">
                    <DownloadClientTypeLogo
                      typeValue={item.clientType}
                      className="h-4 w-4"
                    />
                  </div>
                  <div className="min-w-0 flex-1 space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <span
                        className={cn(
                          "inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-medium",
                          queueStateClasses[item.displayState],
                        )}
                      >
                        {queueStatusLabel(item, t)}
                      </span>
                      <span className="text-xs text-muted-foreground">
                        {item.clientName}
                      </span>
                    </div>
                    <p className="truncate text-sm font-medium text-card-foreground">
                      {item.titleName}
                    </p>
                    <ActivityQueueSeedingProgress queueItem={item} t={t} />
                    {detail ? (
                      <p className="flex items-start gap-1 text-xs text-muted-foreground">
                        <AlertCircle className="mt-0.5 h-3 w-3 shrink-0" />
                        <span className="line-clamp-2 whitespace-pre-wrap">
                          {detail}
                        </span>
                      </p>
                    ) : null}
                  </div>
                </div>
                <MovieOverviewProgressBar item={item} />
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}

function MovieOverviewProgressBar({ item }: { item: DownloadQueueItem }) {
  const [snapshot, setSnapshot] = useState(() => ({
    item,
    progress: movieOverviewProgress(item),
  }));
  let progress = snapshot.progress;
  if (snapshot.item !== item) {
    progress = movieOverviewProgress(item, snapshot.progress);
    setSnapshot({ item, progress });
  }
  const remainingLabel = progress.indeterminate
    ? null
    : progress.measuredTransfer
      ? `${formatByteCount(progress.bytes!)} / ${formatByteCount(progress.total!)}`
      : formatRemainingDuration(item.remainingSeconds);
  return (
    <ActivityProgressBar
      key={progress.phaseKey}
      percent={progress.percent}
      remainingLabel={remainingLabel}
      colorClass={PROGRESS_BAR_COLORS[item.displayState]}
      indeterminate={progress.indeterminate}
    />
  );
}

export function EpisodeQueueIndicator({
  item,
  className,
}: {
  item: DownloadQueueItem;
  className?: string;
}) {
  const progress = queueItemProgress(item);

  return (
    <div className={cn("w-24", className)}>
      <ActivityProgressBar
        percent={progress.percent}
        remainingLabel={progress.remainingLabel}
        colorClass={PROGRESS_BAR_COLORS[item.displayState]}
        compact
        hideLabel
        indeterminate={episodeQueueProgressIsIndeterminate(item)}
      />
    </div>
  );
}
