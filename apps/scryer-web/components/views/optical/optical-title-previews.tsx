import { Images, Play, RotateCcw } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import type { Translate } from "@/components/root/types";
import type { OpticalPreviews } from "@/components/containers/optical-disc-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type { OpticalPreview } from "@/lib/graphql/optical";
import { useOpticalFileUrl } from "@/lib/hooks/use-optical-file-url";
import { getRuntimeBasePath } from "@/lib/runtime-config";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalReasonMessage } from "@/lib/utils/optical-error-message";
import {
  clipStartMs,
  opticalFileGone,
  opticalTicketUrl,
  previewCanRemake,
  ticketLapsed,
  titlePreview,
  PREVIEWS_UNAVAILABLE_KEYS,
  PREVIEW_READ_INCOMPLETE,
  type PreviewsUnavailable,
} from "@/lib/utils/optical-previews";

/**
 * Why a preview failed. A preview that found files missing from the disc's
 * copy says so for the preview; the read's own wording would say the disc
 * was not read whole.
 */
function previewFailureMessage(reasonCode: string | null, t: Translate) {
  if (reasonCode === PREVIEW_READ_INCOMPLETE) {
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
  const [undrawable, setUndrawable] = useState<string | null>(null);
  return file.state === "ready" && file.url !== undrawable ? (
    <img
      src={file.url}
      alt={label}
      className="h-auto max-w-none shrink-0 rounded-sm"
      draggable={false}
      onError={() => setUndrawable(file.url)}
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

type ClipSource =
  | { state: "loading" }
  | { state: "ready"; url: string; expiresAt: number }
  | { state: "failed"; reason: string | null };

/**
 * A clip streamed by the browser's player, which sends no session: a
 * short-lived ticket is asked for when the clip is opened, and again once
 * it lapsed, picking up where playback stood.
 */
function ClipPlayer({
  number,
  file,
  ticket,
  onGone,
}: {
  number: number;
  file: { index: number; url: string };
  ticket: OpticalPreviews["ticket"];
  onGone: () => void;
}) {
  const [source, setSource] = useState<ClipSource>({ state: "loading" });
  const asked = useRef(0);
  const resumeAt = useRef(0);
  const video = useRef<HTMLVideoElement>(null);
  const ask = useCallback(() => {
    const request = ++asked.current;
    void ticket(number, file.index).then((issued) => {
      if (request !== asked.current) return;
      setSource(
        "ticket" in issued
          ? {
              state: "ready",
              url: opticalTicketUrl(
                file.url,
                issued.ticket,
                getRuntimeBasePath(),
              ),
              expiresAt: Date.parse(issued.expiresAt),
            }
          : { state: "failed", reason: issued.reason },
      );
    });
  }, [ticket, number, file.index, file.url]);
  useEffect(() => {
    resumeAt.current = 0;
    setSource({ state: "loading" });
    ask();
    return () => {
      asked.current += 1;
    };
  }, [ask]);
  const gone = source.state === "failed" && opticalFileGone(source.reason);
  useEffect(() => {
    if (gone) onGone();
  }, [gone, onGone]);
  // A lapsed ticket is replaced before the player asks for more of the file.
  const renew = useCallback(() => {
    if (source.state !== "ready" || !ticketLapsed(source.expiresAt, Date.now()))
      return false;
    resumeAt.current = video.current?.currentTime ?? 0;
    ask();
    return true;
  }, [source, ask]);
  if (source.state !== "ready") {
    return source.state === "loading" ? (
      <LoadingMark className="h-4 w-4" />
    ) : null;
  }
  return (
    <video
      ref={video}
      src={source.url}
      controls
      preload="metadata"
      className="aspect-video w-full max-w-xl rounded-md bg-black"
      onPlay={renew}
      onSeeking={renew}
      onError={() => {
        if (!renew()) setSource({ state: "failed", reason: null });
      }}
      onLoadedMetadata={(event) => {
        if (resumeAt.current > 0) {
          event.currentTarget.currentTime = resumeAt.current;
          resumeAt.current = 0;
        }
      }}
    />
  );
}

/** Why the import has no previews to ask for, in a line of its own. */
export function OpticalPreviewsUnavailable({
  id,
  reason,
}: {
  id: string;
  reason: PreviewsUnavailable;
}) {
  const t = useTranslate();
  return (
    <p id={id} className="text-xs text-muted-foreground">
      {t(PREVIEWS_UNAVAILABLE_KEYS[reason])}
    </p>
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
        <ClipPlayer
          number={clip.number}
          file={clip.files[0]}
          ticket={previews.ticket}
          onGone={clipGone}
        />
      ) : null}
    </div>
  );
}
