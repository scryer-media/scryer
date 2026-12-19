import { Images, Play, RotateCcw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import type { Translate } from "@/components/root/types";
import type { OpticalPreviews } from "@/components/containers/optical-disc-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type { OpticalPreview } from "@/lib/graphql/optical";
import { useOpticalFileUrl } from "@/lib/hooks/use-optical-file-url";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalReasonMessage } from "@/lib/utils/optical-error-message";
import {
  clipStartMs,
  opticalFileGone,
  previewCanRemake,
  titlePreview,
} from "@/lib/utils/optical-previews";

/**
 * Why a preview failed. A preview that found files missing from the disc's
 * copy says so for the preview; the read's own wording would say the disc
 * was not read whole.
 */
function previewFailureMessage(reasonCode: string | null, t: Translate) {
  if (reasonCode === "OPTICAL_READ_INCOMPLETE") {
    return t("optical.preview.readIncomplete");
  }
  return (
    (reasonCode ? opticalReasonMessage(reasonCode, t) : null) ??
    t("optical.preview.failed")
  );
}

function RemakeButton({ id, onRemake }: { id: string; onRemake: () => void }) {
  const t = useTranslate();
  return (
    <Button id={id} type="button" variant="ghost" size="xs" onClick={onRemake}>
      <RotateCcw aria-hidden="true" />
      {t("optical.preview.remake")}
    </Button>
  );
}

/**
 * Where a preview stands. A failed one names its reason and, unless its
 * import or copy ended, can be made again; a ready one whose files are no
 * longer kept says so and can be made again too.
 */
function PreviewState({
  id,
  preview,
  gone,
  blocked,
  onRemake,
}: {
  id: string;
  preview: OpticalPreview | null;
  gone: boolean;
  /** No preview of the import can be asked for any more. */
  blocked: boolean;
  onRemake: () => void;
}) {
  const t = useTranslate();
  if (!preview) return null;
  if (preview.state === "READY") {
    if (!gone) return null;
    return (
      <div className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
        <p>{t("optical.preview.gone")}</p>
        {blocked ? null : (
          <RemakeButton id={selectorId(id, "remake")} onRemake={onRemake} />
        )}
      </div>
    );
  }
  if (preview.state === "FAILED") {
    return (
      <div className="flex flex-wrap items-center gap-2 text-xs">
        <p className="text-[var(--scry-warning-text)]">
          {previewFailureMessage(preview.reasonCode, t)}
        </p>
        {previewCanRemake(preview) && !blocked ? (
          <RemakeButton id={selectorId(id, "remake")} onRemake={onRemake} />
        ) : null}
      </div>
    );
  }
  return (
    <p className="flex items-center gap-2 text-xs text-muted-foreground">
      <LoadingMark className="h-3.5 w-3.5" />
      {preview.state === "WAITING"
        ? t("optical.preview.waiting")
        : t("optical.preview.running")}
    </p>
  );
}

/** Reports once when the route says a file is no longer kept. */
function useGoneReport(
  file: ReturnType<typeof useOpticalFileUrl>,
  onGone: () => void,
) {
  const gone = file.state === "failed" && opticalFileGone(file.reason);
  useEffect(() => {
    if (gone) onGone();
  }, [gone, onGone]);
}

function StillSheet({
  path,
  label,
  onGone,
}: {
  path: string;
  label: string;
  onGone: () => void;
}) {
  const file = useOpticalFileUrl(path);
  useGoneReport(file, onGone);
  return file.state === "ready" ? (
    <img
      src={file.url}
      alt={label}
      className="h-auto max-w-none shrink-0 rounded-sm"
      draggable={false}
    />
  ) : (
    <div
      role="img"
      aria-label={label}
      className="flex h-20 w-64 shrink-0 items-center justify-center rounded-sm bg-muted"
    >
      {file.state === "loading" ? <LoadingMark className="h-4 w-4" /> : null}
    </div>
  );
}

function ClipPlayer({ path, onGone }: { path: string; onGone: () => void }) {
  const file = useOpticalFileUrl(path);
  useGoneReport(file, onGone);
  if (file.state !== "ready") {
    return file.state === "loading" ? (
      <LoadingMark className="h-4 w-4" />
    ) : null;
  }
  return (
    <video
      src={file.url}
      controls
      className="aspect-video w-full max-w-xl rounded-md bg-black"
    />
  );
}

/**
 * A disc title's chapter frames and a short clip, asked for on demand so
 * the operator can tell titles apart: an episode from another, or one
 * version of a film from the next.
 */
export function OpticalTitlePreviews({
  id,
  titleId,
  durationSeconds,
  previews,
}: {
  id: string;
  titleId: string;
  durationSeconds: number | null;
  previews: OpticalPreviews;
}) {
  const t = useTranslate();
  const frames = titlePreview(previews.previews, "CHAPTER_FRAMES", titleId);
  const clip = titlePreview(previews.previews, "CLIP", titleId);
  const busy = (preview: OpticalPreview | null) =>
    preview?.state === "WAITING" || preview?.state === "RUNNING";
  // Ready previews whose files were dropped to make room, by number; a
  // preview made again has a new number.
  const [gone, setGone] = useState<ReadonlySet<number>>(() => new Set());
  const markGone = useCallback((number: number) => {
    setGone((current) =>
      current.has(number) ? current : new Set(current).add(number),
    );
  }, []);
  const framesNumber = frames?.number ?? null;
  const clipNumber = clip?.number ?? null;
  const framesGone = useCallback(() => {
    if (framesNumber !== null) markGone(framesNumber);
  }, [framesNumber, markGone]);
  const clipGone = useCallback(() => {
    if (clipNumber !== null) markGone(clipNumber);
  }, [clipNumber, markGone]);
  const framesLost = frames !== null && gone.has(frames.number);
  const clipLost = clip !== null && gone.has(clip.number);
  const refusal = previews.refusal;
  const blocked = refusal?.blocked ?? false;
  const refusalHere = refusal && (blocked || refusal.titleId === titleId);
  const requestFrames = () => previews.request({ chapterFrames: { titleId } });
  const requestClip = () =>
    previews.request({
      clip: { titleId, startMs: clipStartMs(durationSeconds) },
    });
  return (
    <div id={id} className="space-y-2 text-sm">
      <div className="flex flex-wrap gap-2">
        <Button
          id={selectorId(id, "frames")}
          type="button"
          variant="outline"
          size="sm"
          disabled={
            blocked ||
            (frames?.state === "READY" && !framesLost) ||
            busy(frames)
          }
          onClick={requestFrames}
        >
          <Images aria-hidden="true" />
          {t("optical.preview.showFrames")}
        </Button>
        <Button
          id={selectorId(id, "clip")}
          type="button"
          variant="outline"
          size="sm"
          disabled={
            blocked || (clip?.state === "READY" && !clipLost) || busy(clip)
          }
          onClick={requestClip}
        >
          <Play aria-hidden="true" />
          {t("optical.mapping.playClip")}
        </Button>
      </div>
      {refusalHere ? (
        <p
          id={selectorId(id, "refused")}
          role="status"
          className="text-xs text-[var(--scry-warning-text)]"
        >
          {refusal.message}
        </p>
      ) : null}
      <PreviewState
        id={selectorId(id, "frames-state")}
        preview={frames}
        gone={framesLost}
        blocked={blocked}
        onRemake={requestFrames}
      />
      {frames?.state === "READY" && !framesLost && frames.files.length > 0 ? (
        <div
          id={selectorId(id, "sheets")}
          className="flex gap-1 overflow-x-auto pb-1"
        >
          {frames.files.map((file) => (
            <StillSheet
              key={file.index}
              path={file.url}
              label={t("optical.preview.sheet", { number: file.index + 1 })}
              onGone={framesGone}
            />
          ))}
        </div>
      ) : null}
      <PreviewState
        id={selectorId(id, "clip-state")}
        preview={clip}
        gone={clipLost}
        blocked={blocked}
        onRemake={requestClip}
      />
      {clip?.state === "READY" && !clipLost && clip.files[0] ? (
        <ClipPlayer path={clip.files[0].url} onGone={clipGone} />
      ) : null}
    </div>
  );
}
