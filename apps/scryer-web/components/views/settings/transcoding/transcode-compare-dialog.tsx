import {
  CircleX,
  Columns2,
  Maximize2,
  Minimize2,
  Pause,
  Play,
  SplitSquareHorizontal,
  X,
} from "lucide-react";
import * as React from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { TitleAutocompletePicker } from "@/components/common/title-autocomplete-picker";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Progress } from "@/components/ui/progress";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import {
  cancelTranscodeComparisonMutation,
  startTranscodeComparisonMutation,
  transcodeComparisonFilesQuery,
  transcodeComparisonQuery,
  type TranscodeComparison,
} from "@/lib/graphql/transcoding";
import { scryerFetch } from "@/lib/graphql/urql-client";
import { useBackoffPoller } from "@/lib/hooks/use-backoff-poller";
import { getAuthToken } from "@/lib/hooks/use-auth";
import { getRuntimeBasePath } from "@/lib/runtime-config";
import type { TitleRecord } from "@/lib/types";
import { cn } from "@/lib/utils";
import { formatBytes } from "@/lib/utils/activity-utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  transcodeProfileInput,
  type TranscodeProfileDraft,
} from "@/lib/utils/transcode-profile-form";
import {
  clampFraction,
  comparisonAfterPoll,
  fetchTranscodeComparisonFile,
  fileNameOf,
  parseStartSeconds,
  type TranscodeComparisonHalf,
} from "@/lib/utils/transcode-compare";
import {
  TRANSCODE_REFUSAL_KEYS,
  transcodeErrorMessage,
} from "@/lib/utils/transcode-error-message";
import { useTranscodeTestMachines } from "./transcode-expert-command";

/** How long to wait between reads of a running comparison, backing off. */
const POLL_DELAYS_MS = [1000, 2000] as const;
/** Two players further apart than this are brought back together. */
const DRIFT_SECONDS = 0.15;

type ComparisonFile = { id: string; filePath: string };

type HalfSource =
  { state: "loading" } | { state: "ready"; url: string } | { state: "failed" };

type Layout = "side" | "divider";

/**
 * Compare a profile's encode with its source: pick a library file, a start
 * and a machine; the machine copies 30 seconds of the video and encodes the
 * copy with the form's settings as they stand, saved or not, and the two
 * play here together.
 */
export function TranscodeCompareDialog({
  id,
  draft,
  onOpenChange,
}: {
  id: string;
  draft: TranscodeProfileDraft;
  onOpenChange: (open: boolean) => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const { machines, failed: machinesFailed } = useTranscodeTestMachines();
  const [machine, setMachine] = React.useState("");
  const [title, setTitle] = React.useState<TitleRecord | null>(null);
  const [files, setFiles] = React.useState<ComparisonFile[] | null>(null);
  const [fileId, setFileId] = React.useState("");
  const [start, setStart] = React.useState("0");
  const [starting, setStarting] = React.useState(false);
  const [refusal, setRefusal] = React.useState<string | null>(null);
  const [comparison, setComparison] =
    React.useState<TranscodeComparison | null>(null);
  const field = (name: string) => selectorId(id, name);

  React.useEffect(() => {
    if (!machines) return;
    setMachine((chosen) =>
      machines.some((entry) => entry.value === chosen)
        ? chosen
        : (machines[0]?.value ?? ""),
    );
  }, [machines]);

  // A title's files, by name, once one is chosen.
  React.useEffect(() => {
    setFiles(null);
    setFileId("");
    if (!title) return;
    let live = true;
    void client
      .query<{ title?: { mediaFiles: ComparisonFile[] } | null }>(
        transcodeComparisonFilesQuery,
        { id: title.id },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!live) return;
        const found = data?.title?.mediaFiles ?? [];
        setFiles(found);
        setFileId(found[0]?.id ?? "");
      });
    return () => {
      live = false;
    };
  }, [client, title]);

  const read = React.useCallback(async () => {
    const { data, error } = await client
      .query<{ transcodeComparison?: TranscodeComparison | null }>(
        transcodeComparisonQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    // A failed read is retried; only an answer says the comparison ended.
    if (error) throw error;
    const found = data?.transcodeComparison ?? null;
    // Only the comparison this dialog started is shown, and a running one
    // the answer no longer holds is gone.
    setComparison((last) => comparisonAfterPoll(last, found));
    return found?.state === "RUNNING";
  }, [client]);
  const poller = useBackoffPoller(POLL_DELAYS_MS, read);

  // The comparison still running here, which is stopped when the dialog
  // goes away: nothing else shows its result, and it holds its machine.
  const runningId = React.useRef<string | null>(null);
  React.useEffect(() => {
    runningId.current = comparison?.state === "RUNNING" ? comparison.id : null;
  }, [comparison]);
  const stop = React.useCallback(
    (comparisonId: string) =>
      client
        .mutation<{ cancelTranscodeComparison?: boolean | null }>(
          cancelTranscodeComparisonMutation,
          { id: comparisonId },
        )
        .toPromise(),
    [client],
  );
  // Whether the dialog is still open, so a comparison whose start answers
  // after it closed is stopped instead of shown.
  const mounted = React.useRef(true);
  React.useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      if (runningId.current) void stop(runningId.current);
    };
  }, [stop]);
  const cancel = async () => {
    if (comparison?.state !== "RUNNING") return;
    const { error } = await stop(comparison.id);
    if (error) {
      setRefusal(transcodeErrorMessage(error, t, t("status.failedToUpdate")));
      return;
    }
    setComparison((last) => (last?.id === comparison.id ? null : last));
  };

  const startSeconds = parseStartSeconds(start);
  const chosen = machines?.find((entry) => entry.value === machine) ?? null;
  const running = starting || comparison?.state === "RUNNING";

  const run = async () => {
    if (!chosen || !fileId || startSeconds === null) return;
    const profile = transcodeProfileInput(draft);
    if (!profile.ok) {
      setRefusal(
        profile.problem === "NOTHING_ENCODED"
          ? t("transcoding.profile.nothingEncoded")
          : t("transcoding.expert.argumentsBlank"),
      );
      return;
    }
    setStarting(true);
    setRefusal(null);
    try {
      const { data, error } = await client
        .mutation<{ startTranscodeComparison?: TranscodeComparison | null }>(
          startTranscodeComparisonMutation,
          {
            input: {
              mediaFileId: fileId,
              profile: profile.input,
              startSeconds,
              machine: { kind: chosen.kind, id: chosen.id },
            },
          },
        )
        .toPromise();
      if (error) throw error;
      const started = data?.startTranscodeComparison ?? null;
      if (!started) throw new Error("no comparison");
      if (!mounted.current) {
        void stop(started.id);
        return;
      }
      setComparison(started);
      poller.restart();
    } catch (error) {
      setRefusal(transcodeErrorMessage(error, t, t("status.failedToUpdate")));
    } finally {
      setStarting(false);
    }
  };

  return (
    <Dialog open onOpenChange={onOpenChange}>
      <DialogContent id={id} className="sm:max-w-5xl">
        <DialogHeader>
          <DialogTitle>{t("transcoding.compare.title")}</DialogTitle>
          <DialogDescription>
            {t("transcoding.compare.description")}
          </DialogDescription>
        </DialogHeader>
        <p id={field("caveat")} className="text-sm text-muted-foreground">
          {t("transcoding.compare.caveat")}
        </p>
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          <div className="min-w-0 space-y-1.5 lg:col-span-2">
            <Label>{t("transcoding.compare.titleField")}</Label>
            <TitleAutocompletePicker
              id={field("title")}
              selectedTitle={title}
              selectedTitleId={title?.id ?? null}
              ariaLabel={t("transcoding.compare.titleField")}
              placeholder={t("transcoding.compare.titleField")}
              disabled={running}
              onSelectedTitleChange={setTitle}
            />
          </div>
          <div className="min-w-0 space-y-1.5 lg:col-span-2">
            <Label htmlFor={field("file")}>
              {t("transcoding.compare.file")}
            </Label>
            {title && files === null ? (
              <LoadingMark className="h-4 w-4" />
            ) : title && files?.length === 0 ? (
              <p className="text-sm text-muted-foreground">
                {t("transcoding.compare.noFiles")}
              </p>
            ) : (
              <Select
                value={fileId}
                disabled={!files || running}
                onValueChange={setFileId}
              >
                <SelectTrigger
                  id={field("file")}
                  className="w-full min-w-0 *:data-[slot=select-value]:block *:data-[slot=select-value]:truncate"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {(files ?? []).map((file) => (
                    <SelectItem
                      key={file.id}
                      id={field(`file-${file.id}`)}
                      value={file.id}
                    >
                      {fileNameOf(file.filePath)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          </div>
          <div className="space-y-1.5">
            <Label htmlFor={field("start")}>
              {t("transcoding.compare.start")}
            </Label>
            <div className="relative">
              <Input
                id={field("start")}
                inputMode="decimal"
                className="pr-20"
                value={start}
                aria-invalid={startSeconds === null || undefined}
                disabled={running}
                onChange={(event) => setStart(event.target.value)}
              />
              <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-xs text-muted-foreground">
                {t("unit.seconds")}
              </span>
            </div>
          </div>
          <div className="space-y-1.5">
            <Label htmlFor={field("machine")}>
              {t("transcoding.expert.testMachine")}
            </Label>
            {machinesFailed ? (
              <p className="text-sm text-destructive">
                {t("status.failedToLoad")}
              </p>
            ) : machines === null ? (
              <LoadingMark className="h-4 w-4" />
            ) : machines.length === 0 ? (
              <p className="text-sm text-muted-foreground">
                {t("transcoding.expert.noTestMachine")}
              </p>
            ) : (
              <Select
                value={machine}
                disabled={running}
                onValueChange={setMachine}
              >
                <SelectTrigger id={field("machine")}>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {machines.map((entry) => (
                    <SelectItem
                      key={entry.value}
                      id={field(`machine-${entry.value}`)}
                      value={entry.value}
                    >
                      {entry.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          </div>
          <div className="flex items-end gap-2 lg:col-span-2">
            <Button
              id={field("run")}
              type="button"
              disabled={running || !chosen || !fileId || startSeconds === null}
              onClick={() => void run()}
            >
              <Play className="h-4 w-4" />
              {t("transcoding.compare.run")}
            </Button>
            {comparison?.state === "RUNNING" ? (
              <Button
                id={field("cancel")}
                type="button"
                variant="outline"
                onClick={() => void cancel()}
              >
                <X className="h-4 w-4" />
                {t("label.cancel")}
              </Button>
            ) : null}
          </div>
        </div>
        <div
          id={field("result")}
          role="status"
          data-state={
            refusal
              ? "refused"
              : running
                ? "running"
                : (comparison?.state.toLowerCase() ?? "none")
          }
          data-comparison-id={comparison?.id}
        >
          {refusal ? (
            <p className="inline-flex items-center gap-2 text-sm text-destructive">
              <CircleX className="h-4 w-4" />
              {refusal}
            </p>
          ) : running ? (
            <div className="space-y-2">
              <p className="text-sm text-muted-foreground">
                {t("transcoding.compare.running")}
              </p>
              <Progress
                id={field("progress")}
                aria-label={t("transcoding.compare.running")}
                value={
                  comparison?.state === "RUNNING" &&
                  comparison.lengthSeconds > 0
                    ? (comparison.encodedSeconds / comparison.lengthSeconds) *
                      100
                    : 0
                }
              />
            </div>
          ) : comparison?.state === "FAILED" ? (
            <ComparisonFailure comparison={comparison} />
          ) : null}
        </div>
        {comparison?.state === "READY" ? (
          <ComparisonPlayers
            key={comparison.id}
            id={id}
            comparison={comparison}
          />
        ) : null}
      </DialogContent>
    </Dialog>
  );
}

function ComparisonFailure({
  comparison,
}: {
  comparison: TranscodeComparison;
}) {
  const t = useTranslate();
  const reason = comparison.reason;
  const message =
    reason && Object.hasOwn(TRANSCODE_REFUSAL_KEYS, reason)
      ? t(TRANSCODE_REFUSAL_KEYS[reason])
      : t("transcoding.compare.failed");
  return (
    <div className="space-y-2">
      <p className="inline-flex items-center gap-2 text-sm text-destructive">
        <CircleX className="h-4 w-4" />
        {message}
      </p>
      {comparison.errorOutput ? (
        <pre className="max-h-64 overflow-auto rounded-md border border-[var(--scry-border3)] bg-[var(--scry-inset)] p-3 font-mono text-xs whitespace-pre-wrap text-[var(--scry-ink2)] [overflow-wrap:anywhere]">
          {comparison.errorOutput}
        </pre>
      ) : null}
    </div>
  );
}

/** One half's bytes, fetched as the session into an object URL. */
function useHalfSource(id: string, half: TranscodeComparisonHalf): HalfSource {
  const [source, setSource] = React.useState<HalfSource>({ state: "loading" });
  React.useEffect(() => {
    const token = getAuthToken();
    const controller = new AbortController();
    let url: string | null = null;
    setSource({ state: "loading" });
    void fetchTranscodeComparisonFile(
      id,
      half,
      token,
      controller.signal,
      scryerFetch,
      getRuntimeBasePath(),
    )
      .then((blob) => {
        if (controller.signal.aborted) return;
        url = window.URL.createObjectURL(blob);
        setSource({ state: "ready", url });
      })
      .catch(() => {
        if (!controller.signal.aborted) setSource({ state: "failed" });
      });
    return () => {
      controller.abort();
      if (url) window.URL.revokeObjectURL(url);
    };
  }, [id, half]);
  return source;
}

/**
 * The two halves played together: one play and one seek bar drive both,
 * side by side or overlaid with a line to drag between them.
 */
function ComparisonPlayers({
  id,
  comparison,
}: {
  id: string;
  comparison: TranscodeComparison;
}) {
  const t = useTranslate();
  const source = useHalfSource(comparison.id, "source");
  const encode = useHalfSource(comparison.id, "encode");
  const sourceVideo = React.useRef<HTMLVideoElement>(null);
  const encodeVideo = React.useRef<HTMLVideoElement>(null);
  const frame = React.useRef<HTMLDivElement>(null);
  // The controls and both pictures, which fill the screen together.
  const shell = React.useRef<HTMLDivElement>(null);
  const [fullScreen, setFullScreen] = React.useState(false);
  React.useEffect(() => {
    const onChange = () =>
      setFullScreen(
        shell.current !== null && document.fullscreenElement === shell.current,
      );
    document.addEventListener("fullscreenchange", onChange);
    return () => document.removeEventListener("fullscreenchange", onChange);
  }, []);
  const toggleFullScreen = () => {
    if (document.fullscreenElement) {
      void document.exitFullscreen();
    } else {
      void shell.current?.requestFullscreen();
    }
  };
  const [layout, setLayout] = React.useState<Layout>("side");
  const [divider, setDivider] = React.useState(0.5);
  const [playing, setPlaying] = React.useState(false);
  // Whether the pair is playing, for a player that loads after Play.
  const playingNow = React.useRef(false);
  React.useEffect(() => {
    playingNow.current = playing;
  }, [playing]);
  const [time, setTime] = React.useState(0);
  // Where both players stand, for a player the layout mounts afresh.
  const position = React.useRef(0);
  const [duration, setDuration] = React.useState(comparison.lengthSeconds);
  const [unplayable, setUnplayable] = React.useState<
    Record<TranscodeComparisonHalf, boolean>
  >({ source: false, encode: false });
  const field = (name: string) => selectorId(id, "players", name);

  const both = () =>
    [sourceVideo.current, encodeVideo.current].filter(
      (video): video is HTMLVideoElement => video !== null,
    );

  const toggle = () => {
    const videos = both();
    if (playing) {
      for (const video of videos) video.pause();
      setPlaying(false);
      return;
    }
    const at = sourceVideo.current?.currentTime ?? 0;
    for (const video of videos) {
      video.currentTime = at;
      void video.play().catch(() => undefined);
    }
    setPlaying(true);
  };

  const seek = (to: number) => {
    for (const video of both()) video.currentTime = to;
    position.current = to;
    setTime(to);
  };

  const changeLayout = (next: Layout) => {
    for (const video of both()) video.pause();
    setPlaying(false);
    setLayout(next);
  };

  // The source leads; the encode follows it when they drift apart.
  const onTimeUpdate = () => {
    const lead = sourceVideo.current;
    const follow = encodeVideo.current;
    if (!lead) return;
    position.current = lead.currentTime;
    setTime(lead.currentTime);
    if (
      follow &&
      Math.abs(follow.currentTime - lead.currentTime) > DRIFT_SECONDS
    ) {
      follow.currentTime = lead.currentTime;
    }
  };

  const onEnded = () => {
    for (const video of both()) video.pause();
    setPlaying(false);
  };

  const markUnplayable = (half: TranscodeComparisonHalf) =>
    setUnplayable((last) => ({ ...last, [half]: true }));

  const dragTo = (clientX: number) => {
    const box = frame.current?.getBoundingClientRect();
    if (!box || box.width === 0) return;
    setDivider(clampFraction((clientX - box.left) / box.width));
  };

  const half = (
    which: TranscodeComparisonHalf,
    loaded: HalfSource,
    ref: React.RefObject<HTMLVideoElement | null>,
    className: string,
    style?: React.CSSProperties,
  ) => {
    if (loaded.state === "loading") {
      return (
        <div className={cn(className, "flex items-center justify-center")}>
          <LoadingMark className="h-5 w-5" />
        </div>
      );
    }
    if (loaded.state === "failed" || unplayable[which]) {
      return (
        <div
          id={field(`${which}-unplayable`)}
          className={cn(
            className,
            "flex items-center justify-center p-4 text-center text-sm text-destructive",
          )}
        >
          {loaded.state === "failed"
            ? t("transcoding.compare.loadFailed")
            : t("transcoding.compare.cannotPlay")}
        </div>
      );
    }
    return (
      <video
        id={field(which)}
        ref={ref}
        src={loaded.url}
        muted
        playsInline
        preload="auto"
        className={className}
        style={style}
        onError={() => markUnplayable(which)}
        onLoadedMetadata={(event) => {
          event.currentTarget.currentTime = position.current;
          // A player that loads while the other plays joins it.
          if (playingNow.current) {
            void event.currentTarget.play().catch(() => undefined);
          }
          if (
            which === "source" &&
            Number.isFinite(event.currentTarget.duration)
          ) {
            setDuration(event.currentTarget.duration);
          }
        }}
        onTimeUpdate={which === "source" ? onTimeUpdate : undefined}
        onEnded={which === "source" ? onEnded : undefined}
      />
    );
  };

  const caption = (which: TranscodeComparisonHalf, bytes: number | null) =>
    t("transcoding.compare.halfSize", {
      half:
        which === "source"
          ? t("transcoding.compare.source")
          : t("transcoding.compare.encode"),
      size: formatBytes(bytes),
    });

  return (
    <div
      ref={shell}
      className={cn(
        "space-y-3",
        fullScreen && "flex flex-col justify-center bg-background p-4",
      )}
    >
      <div className="flex flex-wrap items-center gap-2">
        <Button
          id={field("play")}
          type="button"
          variant="outline"
          size="sm"
          aria-label={
            playing
              ? t("transcoding.compare.pause")
              : t("transcoding.compare.play")
          }
          disabled={source.state !== "ready" || unplayable.source}
          onClick={toggle}
        >
          {playing ? (
            <Pause className="h-4 w-4" />
          ) : (
            <Play className="h-4 w-4" />
          )}
        </Button>
        <input
          id={field("seek")}
          type="range"
          aria-label={t("transcoding.compare.position")}
          className="min-w-40 flex-1"
          min={0}
          max={duration || comparison.lengthSeconds}
          step={0.04}
          value={time}
          disabled={source.state !== "ready" || unplayable.source}
          onChange={(event) => seek(Number(event.target.value))}
        />
        <Button
          id={field("side")}
          type="button"
          variant={layout === "side" ? "secondary" : "ghost"}
          size="sm"
          aria-pressed={layout === "side"}
          onClick={() => changeLayout("side")}
        >
          <Columns2 className="h-4 w-4" />
          {t("transcoding.compare.sideBySide")}
        </Button>
        <Button
          id={field("divider")}
          type="button"
          variant={layout === "divider" ? "secondary" : "ghost"}
          size="sm"
          aria-pressed={layout === "divider"}
          onClick={() => changeLayout("divider")}
        >
          <SplitSquareHorizontal className="h-4 w-4" />
          {t("transcoding.compare.dividerMode")}
        </Button>
        <Button
          id={field("full-screen")}
          type="button"
          variant="ghost"
          size="sm"
          aria-pressed={fullScreen}
          onClick={toggleFullScreen}
        >
          {fullScreen ? (
            <Minimize2 className="h-4 w-4" />
          ) : (
            <Maximize2 className="h-4 w-4" />
          )}
          {fullScreen
            ? t("transcoding.compare.exitFullScreen")
            : t("transcoding.compare.fullScreen")}
        </Button>
      </div>
      {layout === "side" ? (
        <div className="grid grid-cols-2 gap-0 bg-black">
          {half("source", source, sourceVideo, "aspect-video w-full bg-black")}
          {half("encode", encode, encodeVideo, "aspect-video w-full bg-black")}
          <p className="text-xs text-muted-foreground">
            {caption("source", comparison.sourceBytes)}
          </p>
          <p className="text-xs text-muted-foreground">
            {caption("encode", comparison.encodeBytes)}
          </p>
        </div>
      ) : (
        <div
          className="mx-auto w-full space-y-1"
          style={
            // The picture is as wide as the screen's height allows.
            fullScreen
              ? { maxWidth: "calc((100vh - 7rem) * 16 / 9)" }
              : undefined
          }
        >
          <div
            ref={frame}
            id={field("frame")}
            className="relative aspect-video w-full touch-none overflow-hidden bg-black select-none"
            onPointerDown={(event) => {
              event.currentTarget.setPointerCapture(event.pointerId);
              dragTo(event.clientX);
            }}
            onPointerMove={(event) => {
              if (event.currentTarget.hasPointerCapture(event.pointerId)) {
                dragTo(event.clientX);
              }
            }}
          >
            {half(
              "encode",
              encode,
              encodeVideo,
              "absolute inset-0 h-full w-full",
            )}
            {half(
              "source",
              source,
              sourceVideo,
              "absolute inset-0 h-full w-full",
              { clipPath: `inset(0 ${(1 - divider) * 100}% 0 0)` },
            )}
            <div
              role="slider"
              id={field("divider-line")}
              tabIndex={0}
              aria-label={t("transcoding.compare.dividerMode")}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={Math.round(divider * 100)}
              className="absolute inset-y-0 w-0.5 -translate-x-1/2 cursor-ew-resize bg-white/90"
              style={{ left: `${divider * 100}%` }}
              onKeyDown={(event) => {
                if (event.key === "ArrowLeft")
                  setDivider((d) => clampFraction(d - 0.05));
                if (event.key === "ArrowRight")
                  setDivider((d) => clampFraction(d + 0.05));
              }}
            />
          </div>
          <div className="flex justify-between text-xs text-muted-foreground">
            <span>{caption("source", comparison.sourceBytes)}</span>
            <span>{caption("encode", comparison.encodeBytes)}</span>
          </div>
        </div>
      )}
    </div>
  );
}
