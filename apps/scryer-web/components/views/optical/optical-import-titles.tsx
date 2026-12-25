import type { ComponentProps } from "react";
import { Check, RotateCcw } from "lucide-react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { SECTION_FRAME_CLASS } from "@/components/views/settings/transcoding/transcode-section-card";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  OpticalImportTitle,
  OpticalTitleStage,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { importHoldReasonKey } from "@/lib/utils/download-queue";
import {
  OPTICAL_READ_DOUBT_KEYS,
  OPTICAL_TITLE_STAGE_KEYS,
  OPTICAL_VERDICT_KEYS,
  opticalTitleBadAt,
  opticalTitleBar,
  opticalTitleReadDoubt,
  opticalTitleReasonKey,
  opticalTitleRetryable,
  opticalTitleUnreadableFiles,
  opticalTitlesPlaced,
} from "@/lib/utils/optical-import-titles";
import { opticalTitleNotDelivered } from "@/lib/utils/optical-read-failure";

/** Whether trying a title again can help: not without its disc. */
function retryable(title: OpticalImportTitle): boolean {
  return opticalTitleRetryable(title.state) && !opticalTitleNotDelivered(title);
}

const STAGE_TONE: Record<
  OpticalTitleStage,
  ComponentProps<typeof Badge>["tone"]
> = {
  WAITING_FOR_DISC: "neutral",
  QUEUED: "neutral",
  PAUSED: "warning",
  COPYING: "info",
  ENCODING: "info",
  JOINING: "info",
  PLACING: "info",
  PLACED: "positive",
  HELD: "warning",
  FAILED: "negative",
  CANCELLED: "neutral",
};

/**
 * The titles confirmed for an import: the stage each is at, why one is
 * held or failed, and trying one again, or all of them, once it ended
 * without its file. What the worker's look at a title's bytes found is said
 * with it. A title held because it plays a file its read could
 * not read whole names those files, and its read can be accepted as it is.
 */
export function OpticalImportTitles({
  id,
  titles,
  labelOf,
  canRetry,
  retrying,
  onRetry,
  accepting,
  onAccept,
}: {
  id: string;
  titles: readonly OpticalImportTitle[];
  /** The disc title's label, or null when the disc no longer lists it. */
  labelOf: (discTitleId: string) => string | null;
  canRetry: boolean;
  /** The title being tried again; "" while all are. */
  retrying: string | null;
  /** Try one title again, or every one that ended without its file. */
  onRetry: (discTitleId: string | null) => void;
  /** The title whose read is being accepted; "" while all are. */
  accepting: string | null;
  /**
   * Accept the read for one title held for files it could not read whole,
   * or for every such title.
   */
  onAccept: (discTitleId: string | null) => void;
}) {
  const t = useTranslate();
  if (titles.length === 0) return null;
  const { placed, total } = opticalTitlesPlaced(titles);
  const retryableCount = titles.filter(retryable).length;
  const acceptable = titles.filter(
    (title) => opticalTitleUnreadableFiles(title) !== null,
  ).length;
  const busy = retrying !== null || accepting !== null;
  return (
    <section id={id} className="space-y-2">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="font-semibold text-[var(--scry-ink2)]">
          {t("optical.import.chosenTitles")}
        </h3>
        <div className="flex flex-wrap items-center gap-2">
          <span
            id={selectorId(id, "placed")}
            className="text-xs text-muted-foreground"
          >
            {t("optical.import.titlesPlaced", { placed, total })}
          </span>
          {canRetry && acceptable > 1 ? (
            <Button
              id={selectorId(id, "accept-all")}
              type="button"
              variant="outline"
              size="sm"
              disabled={busy}
              onClick={() => onAccept(null)}
            >
              {accepting === "" ? (
                <LoadingMark className="h-3.5 w-3.5" />
              ) : (
                <Check aria-hidden="true" />
              )}
              {t("optical.import.acceptReadAll")}
            </Button>
          ) : null}
          {canRetry && retryableCount > 1 ? (
            <Button
              id={selectorId(id, "retry-all")}
              type="button"
              variant="outline"
              size="sm"
              disabled={busy}
              onClick={() => onRetry(null)}
            >
              {retrying === "" ? (
                <LoadingMark className="h-3.5 w-3.5" />
              ) : (
                <RotateCcw aria-hidden="true" />
              )}
              {t("optical.import.retryAll")}
            </Button>
          ) : null}
        </div>
      </div>
      <ul
        className={cn(
          SECTION_FRAME_CLASS,
          "divide-y divide-[var(--scry-border3)]",
        )}
      >
        {titles.map((title, index) => {
          const rowId = selectorId(id, "title", index);
          const doubt = opticalTitleReadDoubt(title);
          const unreadable = opticalTitleUnreadableFiles(title);
          const reasonKey = title.reasonCode
            ? opticalTitleReasonKey(title.reasonCode, importHoldReasonKey)
            : null;
          const { stage } = title.progress;
          const bar = opticalTitleBar(title.progress);
          const badAt = opticalTitleBadAt(title);
          return (
            <li
              key={title.discTitleId}
              id={rowId}
              className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-3 py-1.5"
            >
              <div className="min-w-0 flex-1 space-y-0.5">
                <div className="text-[var(--scry-ink2)]">
                  {labelOf(title.discTitleId) ??
                    t("optical.import.unlistedTitle")}
                </div>
                {doubt && unreadable ? (
                  <p
                    id={selectorId(rowId, "unreadable")}
                    className="text-xs text-muted-foreground"
                  >
                    {t(OPTICAL_READ_DOUBT_KEYS[doubt], {
                      files: unreadable.join(", "),
                    })}
                  </p>
                ) : reasonKey ? (
                  <p className="text-xs text-muted-foreground">
                    {t(reasonKey)}
                  </p>
                ) : null}
                {title.evidence && !(doubt && unreadable) ? (
                  <p
                    id={selectorId(rowId, "verdict")}
                    data-verdict={title.evidence.verdict}
                    className="text-xs text-muted-foreground"
                  >
                    {t(OPTICAL_VERDICT_KEYS[title.evidence.verdict])}
                  </p>
                ) : null}
                {badAt ? (
                  <p
                    id={selectorId(rowId, "bad-at")}
                    className="break-words text-xs text-muted-foreground"
                  >
                    {t("optical.evidence.badAt", badAt)}
                  </p>
                ) : null}
              </div>
              <div className="flex flex-wrap items-center justify-end gap-2">
                <Badge
                  id={selectorId(rowId, "state")}
                  data-stage={stage}
                  tone={STAGE_TONE[stage]}
                >
                  {bar ? <LoadingMark className="h-3 w-3" /> : null}
                  {t(OPTICAL_TITLE_STAGE_KEYS[stage])}
                </Badge>
                {bar && bar.percent !== null ? (
                  <span
                    id={selectorId(rowId, "percent")}
                    className="text-xs tabular-nums text-muted-foreground"
                  >
                    {bar.percent}%
                  </span>
                ) : null}
                {canRetry && unreadable ? (
                  <Button
                    id={selectorId(rowId, "accept")}
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={busy}
                    onClick={() => onAccept(title.discTitleId)}
                  >
                    {accepting === title.discTitleId ? (
                      <LoadingMark className="h-3.5 w-3.5" />
                    ) : (
                      <Check aria-hidden="true" />
                    )}
                    {t("optical.import.acceptRead")}
                  </Button>
                ) : null}
                {canRetry && retryable(title) ? (
                  <Button
                    id={selectorId(rowId, "retry")}
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={busy}
                    onClick={() => onRetry(title.discTitleId)}
                  >
                    {retrying === title.discTitleId ? (
                      <LoadingMark className="h-3.5 w-3.5" />
                    ) : (
                      <RotateCcw aria-hidden="true" />
                    )}
                    {t("optical.import.retry")}
                  </Button>
                ) : null}
              </div>
              {bar ? (
                <Progress
                  id={selectorId(rowId, "progress")}
                  aria-label={t(OPTICAL_TITLE_STAGE_KEYS[stage])}
                  value={bar.percent ?? 0}
                  indeterminate={bar.percent === null}
                  className="h-1.5 basis-full"
                />
              ) : null}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
