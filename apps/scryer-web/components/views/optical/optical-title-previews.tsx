import { Images, Play } from "lucide-react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import type { OpticalPreviews } from "@/components/containers/optical-disc-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type { OpticalPreview } from "@/lib/graphql/optical";
import { useOpticalFileUrl } from "@/lib/hooks/use-optical-file-url";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalReasonMessage } from "@/lib/utils/optical-error-message";
import { clipStartMs, titlePreview } from "@/lib/utils/optical-previews";

function PreviewState({ preview }: { preview: OpticalPreview | null }) {
  const t = useTranslate();
  if (!preview || preview.state === "READY") return null;
  if (preview.state === "FAILED") {
    return (
      <p className="text-xs text-[var(--scry-warning-text)]">
        {(preview.reasonCode
          ? opticalReasonMessage(preview.reasonCode, t)
          : null) ?? t("optical.preview.failed")}
      </p>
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

function StillSheet({ path, label }: { path: string; label: string }) {
  const file = useOpticalFileUrl(path);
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

function ClipPlayer({ path }: { path: string }) {
  const file = useOpticalFileUrl(path);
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
  return (
    <div id={id} className="space-y-2 text-sm">
      <div className="flex flex-wrap gap-2">
        <Button
          id={selectorId(id, "frames")}
          type="button"
          variant="outline"
          size="sm"
          disabled={frames?.state === "READY" || busy(frames)}
          onClick={() => previews.request({ chapterFrames: { titleId } })}
        >
          <Images aria-hidden="true" />
          {t("optical.preview.showFrames")}
        </Button>
        <Button
          id={selectorId(id, "clip")}
          type="button"
          variant="outline"
          size="sm"
          disabled={clip?.state === "READY" || busy(clip)}
          onClick={() =>
            previews.request({
              clip: { titleId, startMs: clipStartMs(durationSeconds) },
            })
          }
        >
          <Play aria-hidden="true" />
          {t("optical.mapping.playClip")}
        </Button>
      </div>
      <PreviewState preview={frames} />
      {frames?.state === "READY" && frames.files.length > 0 ? (
        <div
          id={selectorId(id, "sheets")}
          className="flex gap-1 overflow-x-auto pb-1"
        >
          {frames.files.map((file) => (
            <StillSheet
              key={file.index}
              path={file.url}
              label={t("optical.preview.sheet", { number: file.index + 1 })}
            />
          ))}
        </div>
      ) : null}
      <PreviewState preview={clip} />
      {clip?.state === "READY" && clip.files[0] ? (
        <ClipPlayer path={clip.files[0].url} />
      ) : null}
    </div>
  );
}
