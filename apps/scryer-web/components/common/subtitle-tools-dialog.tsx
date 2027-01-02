import * as React from "react";
import { useClient } from "urql";

import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { SingleSelectField } from "@/components/ui/select";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { SubtitleLanguagePicker } from "@/components/common/subtitle-language-picker";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { startSubtitleGenerationMutation } from "@/lib/graphql/mutations";
import {
  applySubtitleCleanupMutation,
  applySubtitleResyncMutation,
  imageSubtitleSourcesQuery,
  applySubtitleShiftMutation,
  subtitleCleanupPreviewQuery,
  subtitlePreviewQuery,
  subtitleResyncPreviewQuery,
  subtitleShiftPreviewQuery,
  uploadSubtitleMutation,
} from "@/lib/graphql/queries";
import { postGraphqlUpload } from "@/lib/graphql/upload-request";
import type {
  ExternalSubtitleRecord,
  ImageSubtitleSource,
  SubtitleResyncPreview,
  SubtitleSyncSkipReason,
  SubtitleTextPreview,
  SubtitleToolsMediaFile,
} from "@/lib/types/subtitles";
import {
  subtitleToolApplyFailed,
  subtitleToolFailed,
  subtitleToolFinished,
  subtitleToolStarted,
  type SubtitleResyncInput,
  type SubtitleToolChange,
  type SubtitleToolMode,
  type SubtitleToolResults,
} from "@/lib/utils/subtitle-tool-results";

const EMBEDDED_TEXT_CODECS = new Set([
  "subrip",
  "srt",
  "ass",
  "ssa",
  "webvtt",
  "text",
]);
const MATROSKA_CONTAINERS = ["matroska", "webm", "mkv"];
const NO_CHOICE = "none";

/** Sync engine skip reasons, grouped by what the operator can do about them. */
const SKIP_REASON_KEYS: Readonly<Record<SubtitleSyncSkipReason, string>> = {
  DISABLED: "subtitle.tools.skip.noMatch",
  FORCED_SUBTITLE: "subtitle.tools.skip.noMatch",
  SCORE_ABOVE_THRESHOLD: "subtitle.tools.skip.noMatch",
  SUBTITLE_SYNC_PLUGIN_NOT_INSTALLED: "subtitle.tools.skip.pluginMissing",
  SUBTITLE_SYNC_PLUGIN_REQUIRED: "subtitle.tools.skip.pluginMissing",
  UNSUPPORTED_SUBTITLE_FORMAT: "subtitle.tools.skip.formatUnsupported",
  AUDIO_DECODE_FAILED: "subtitle.tools.skip.audioUnreadable",
  NOT_ENOUGH_REFERENCE_SPANS: "subtitle.tools.skip.noMatch",
  WEAK_ALIGNMENT: "subtitle.tools.skip.noMatch",
  LOW_ALIGNMENT_CONSISTENCY: "subtitle.tools.skip.noMatch",
  OFFSET_EXCEEDS_MAXIMUM: "subtitle.tools.skip.offsetTooLarge",
  OFFSET_TOO_SMALL: "subtitle.tools.skip.alreadyInSync",
};

function isEmbeddedTextReference(
  mediaFile: SubtitleToolsMediaFile,
  codec: string | null,
): boolean {
  const container = mediaFile.containerFormat?.toLowerCase() ?? "";
  return (
    MATROSKA_CONTAINERS.some((name) => container.includes(name)) &&
    EMBEDDED_TEXT_CODECS.has((codec ?? "").toLowerCase())
  );
}

/** Cleanup rules read SRT only. */
function isSrt(subtitle: ExternalSubtitleRecord): boolean {
  return subtitle.filePath.toLowerCase().endsWith(".srt");
}

export function SubtitleToolsDialog({
  subtitle,
  siblings,
  mediaFile,
  onClose,
  onApplied,
}: {
  subtitle: ExternalSubtitleRecord;
  /** Other external subtitles of the same media file, offered as references. */
  siblings: ExternalSubtitleRecord[];
  mediaFile: SubtitleToolsMediaFile | null;
  onClose: () => void;
  onApplied?: () => void | Promise<void>;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [results, setResults] = React.useState<SubtitleToolResults>({});
  const lastRun = React.useRef(0);
  const [confirmOpen, setConfirmOpen] = React.useState(false);
  const [applying, setApplying] = React.useState(false);
  const [mode, setMode] = React.useState<SubtitleToolMode>("view");
  const [offsetMs, setOffsetMs] = React.useState("0");
  const [audioChoice, setAudioChoice] = React.useState(NO_CHOICE);
  const [referenceChoice, setReferenceChoice] = React.useState(NO_CHOICE);
  const shown = results[mode];
  const loading = shown?.loading ?? false;
  const error = shown?.error ?? null;
  const preview = shown?.preview ?? null;
  const resync = shown?.resync ?? null;
  const previewed = shown?.previewed ?? null;

  const audioOptions = React.useMemo(
    () => [
      { value: NO_CHOICE, label: t("subtitle.tools.defaultAudio") },
      ...(mediaFile?.audioStreams ?? []).flatMap((stream, index) =>
        stream.language
          ? [
              {
                value: String(index),
                label: [stream.language, stream.codec, stream.name]
                  .filter(Boolean)
                  .join(" · "),
              },
            ]
          : [],
      ),
    ],
    [mediaFile, t],
  );

  const referenceOptions = React.useMemo(() => {
    const options = [
      { value: NO_CHOICE, label: t("subtitle.tools.noReference") },
    ];
    for (const sibling of siblings) {
      if (sibling.id === subtitle.id) continue;
      options.push({
        value: `file:${sibling.id}`,
        label: `${sibling.language} · ${sibling.filePath.split(/[\\/]/).pop() ?? sibling.filePath}`,
      });
    }
    (mediaFile?.subtitleStreams ?? []).forEach((stream, index) => {
      if (!mediaFile || !isEmbeddedTextReference(mediaFile, stream.codec)) {
        return;
      }
      options.push({
        value: `embedded:${index}`,
        label: [
          t("subtitle.tools.embeddedTrack", { number: index + 1 }),
          stream.language,
          stream.name,
        ]
          .filter(Boolean)
          .join(" · "),
      });
    });
    return options;
  }, [mediaFile, siblings, subtitle.id, t]);

  const run = React.useCallback(
    async (nextMode: SubtitleToolMode) => {
      const runId = ++lastRun.current;
      const finish = (outcome: {
        preview: SubtitleTextPreview | null;
        resync?: SubtitleResyncPreview | null;
        previewed: SubtitleToolChange | null;
      }) =>
        setResults((current) =>
          subtitleToolFinished(current, nextMode, runId, outcome),
        );
      setResults((current) => subtitleToolStarted(current, nextMode, runId));
      try {
        if (nextMode === "resync") {
          const [kind, value] = referenceChoice.split(":");
          const input: SubtitleResyncInput = {
            externalSubtitleId: subtitle.id,
            audioStream: audioChoice === NO_CHOICE ? null : Number(audioChoice),
            referenceSubtitleId: kind === "file" ? value : null,
            embeddedSubtitleStream: kind === "embedded" ? Number(value) : null,
          };
          const { data, error: queryError } = await client
            .query<{ subtitleResyncPreview: SubtitleResyncPreview }>(
              subtitleResyncPreviewQuery,
              { input },
              { requestPolicy: "network-only" },
            )
            .toPromise();
          if (queryError) throw queryError;
          const result = data?.subtitleResyncPreview ?? null;
          finish({
            preview: result?.preview ?? null,
            resync: result,
            previewed:
              result?.aligned && result.preview
                ? {
                    kind: "resync",
                    input,
                    contentHash: result.preview.contentHash,
                  }
                : null,
          });
          return;
        }
        if (nextMode === "cleanup") {
          const { data, error: queryError } = await client
            .query<{ subtitleCleanupPreview: SubtitleTextPreview }>(
              subtitleCleanupPreviewQuery,
              { externalSubtitleId: subtitle.id },
              { requestPolicy: "network-only" },
            )
            .toPromise();
          if (queryError) throw queryError;
          const result = data?.subtitleCleanupPreview ?? null;
          finish({
            preview: result,
            previewed:
              result && (result.cleanupChanges ?? 0) > 0
                ? { kind: "cleanup", contentHash: result.contentHash }
                : null,
          });
          return;
        }
        const shift = nextMode === "shift";
        const shiftMs = Math.trunc(Number(offsetMs) || 0);
        const { data, error: queryError } = await client
          .query<{
            subtitlePreview?: SubtitleTextPreview;
            subtitleShiftPreview?: SubtitleTextPreview;
          }>(
            shift ? subtitleShiftPreviewQuery : subtitlePreviewQuery,
            shift
              ? { externalSubtitleId: subtitle.id, offsetMs: shiftMs }
              : { externalSubtitleId: subtitle.id },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (queryError) throw queryError;
        const result =
          (shift ? data?.subtitleShiftPreview : data?.subtitlePreview) ?? null;
        finish({
          preview: result,
          previewed:
            result && shift && shiftMs !== 0 && (result.shiftedCues ?? 0) > 0
              ? {
                  kind: "shift",
                  offsetMs: shiftMs,
                  contentHash: result.contentHash,
                }
              : null,
        });
      } catch (nextError) {
        const message = userFacingGraphQlErrorMessage(
          nextError,
          t("status.apiError"),
          t,
        );
        setResults((current) =>
          subtitleToolFailed(current, nextMode, runId, message),
        );
      }
    },
    [audioChoice, client, offsetMs, referenceChoice, subtitle.id, t],
  );

  React.useEffect(() => {
    void run("view");
    // The plain text loads once when the dialog opens; the other modes wait
    // for the operator to press Preview.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [subtitle.id]);

  const apply = React.useCallback(async () => {
    if (!previewed) return;
    setApplying(true);
    setResults((current) =>
      subtitleToolApplyFailed(current, previewed.kind, null),
    );
    try {
      const { error: mutationError } =
        previewed.kind === "cleanup"
          ? await client
              .mutation(applySubtitleCleanupMutation, {
                input: {
                  externalSubtitleId: subtitle.id,
                  previewedContentHash: previewed.contentHash,
                },
              })
              .toPromise()
          : previewed.kind === "shift"
            ? await client
                .mutation(applySubtitleShiftMutation, {
                  input: {
                    externalSubtitleId: subtitle.id,
                    offsetMs: previewed.offsetMs,
                    previewedContentHash: previewed.contentHash,
                  },
                })
                .toPromise()
            : await client
                .mutation(applySubtitleResyncMutation, {
                  input: {
                    resync: previewed.input,
                    previewedContentHash: previewed.contentHash,
                  },
                })
                .toPromise();
      if (mutationError) throw mutationError;
      setGlobalStatus(t("subtitle.tools.applied"), { level: "SUCCESS" });
      setConfirmOpen(false);
      await onApplied?.();
      onClose();
    } catch (nextError) {
      setConfirmOpen(false);
      const message = userFacingGraphQlErrorMessage(
        nextError,
        t("status.apiError"),
        t,
      );
      setResults((current) =>
        subtitleToolApplyFailed(current, previewed.kind, message),
      );
    } finally {
      setApplying(false);
    }
  }, [client, onApplied, onClose, previewed, setGlobalStatus, subtitle.id, t]);

  // A reason this build does not know has no key and reads as no match.
  const skippedReason = resync?.skippedReason;
  const skipKey =
    skippedReason && Object.hasOwn(SKIP_REASON_KEYS, skippedReason)
      ? SKIP_REASON_KEYS[skippedReason]
      : null;

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
    >
      <DialogContent className="sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{t("subtitle.tools.open")}</DialogTitle>
          <DialogDescription className="break-all font-[family-name:var(--font-code)] text-xs">
            {subtitle.filePath}
          </DialogDescription>
        </DialogHeader>
        <div className="flex flex-wrap gap-2">
          {(isSrt(subtitle)
            ? (["view", "shift", "resync", "cleanup"] as const)
            : (["view", "shift", "resync"] as const)
          ).map((entry) => (
            <Button
              key={entry}
              id={`subtitle-tools-mode-${entry}`}
              size="sm"
              variant={mode === entry ? "primary" : "secondary"}
              onClick={() => {
                setMode(entry);
                if (entry === "view") void run("view");
              }}
            >
              {t(`subtitle.tools.${entry}`)}
            </Button>
          ))}
        </div>
        {mode === "shift" ? (
          <div className="flex flex-wrap items-end gap-2">
            <label className="flex flex-col gap-1.5 text-sm font-medium text-[var(--scry-ink2)]">
              {t("subtitle.tools.offsetMs")}
              <Input
                id="subtitle-tools-offset"
                type="number"
                step={100}
                value={offsetMs}
                onChange={(event) => setOffsetMs(event.target.value)}
                className="w-40"
              />
            </label>
            <Button
              id="subtitle-tools-shift-preview"
              size="sm"
              disabled={loading}
              onClick={() => void run("shift")}
            >
              {t("subtitle.tools.runPreview")}
            </Button>
          </div>
        ) : null}
        {mode === "resync" ? (
          <div className="flex flex-wrap items-end gap-2">
            <SingleSelectField
              id="subtitle-tools-audio"
              label={t("subtitle.tools.audioTrack")}
              options={audioOptions}
              value={audioChoice}
              onValueChange={setAudioChoice}
              size="sm"
              className="min-w-48"
            />
            <SingleSelectField
              id="subtitle-tools-reference"
              label={t("subtitle.tools.reference")}
              options={referenceOptions}
              value={referenceChoice}
              onValueChange={setReferenceChoice}
              size="sm"
              className="min-w-48"
            />
            <Button
              id="subtitle-tools-resync-preview"
              size="sm"
              disabled={loading}
              onClick={() => void run("resync")}
            >
              {t("subtitle.tools.runPreview")}
            </Button>
          </div>
        ) : null}
        {mode === "cleanup" ? (
          <div className="flex flex-wrap items-end gap-2">
            <p className="text-sm text-[var(--scry-ink2)]">
              {t("subtitle.tools.cleanupHelp")}
            </p>
            <Button
              id="subtitle-tools-cleanup-preview"
              size="sm"
              disabled={loading}
              onClick={() => void run("cleanup")}
            >
              {t("subtitle.tools.runPreview")}
            </Button>
          </div>
        ) : null}
        <p className="text-xs text-muted-foreground">
          {t("subtitle.tools.previewOnly")}
        </p>
        {previewed ? (
          <div>
            <Button
              id="subtitle-tools-apply"
              size="sm"
              disabled={loading || applying}
              onClick={() => setConfirmOpen(true)}
            >
              {t("subtitle.tools.apply")}
            </Button>
          </div>
        ) : null}
        {loading ? <LoadingMark className="h-4 w-4" /> : null}
        {error ? (
          <p className="text-sm text-[var(--scry-danger-text)]">{error}</p>
        ) : null}
        {resync ? (
          <p className="text-sm text-[var(--scry-ink2)]">
            {resync.aligned
              ? t("subtitle.tools.aligned", { offset: resync.offsetMs })
              : t(skipKey ?? "subtitle.tools.skip.noMatch")}
          </p>
        ) : null}
        {preview ? (
          <div className="space-y-1">
            {preview.shiftedCues != null ? (
              <p className="text-xs text-muted-foreground">
                {t("subtitle.tools.shiftedCues", {
                  count: preview.shiftedCues,
                })}
              </p>
            ) : null}
            {preview.cleanupChanges != null ? (
              <p className="text-xs text-muted-foreground">
                {t("subtitle.tools.cleanupChanges", {
                  count: preview.cleanupChanges,
                })}
              </p>
            ) : null}
            <pre className="max-h-[50dvh] overflow-auto whitespace-pre-wrap rounded-md border border-border/70 bg-background/40 p-3 font-[family-name:var(--font-code)] text-[11px] leading-5">
              {preview.text}
            </pre>
            {preview.truncated ? (
              <p className="text-xs text-muted-foreground">
                {t("subtitle.tools.truncated")}
              </p>
            ) : null}
          </div>
        ) : null}
      </DialogContent>
      <ConfirmDialog
        open={confirmOpen}
        title={t("subtitle.tools.apply")}
        description={t("subtitle.tools.applyConfirm")}
        confirmLabel={t("subtitle.tools.apply")}
        cancelLabel={t("label.cancel")}
        isBusy={applying}
        onConfirm={() => void apply()}
        onCancel={() => setConfirmOpen(false)}
      />
    </Dialog>
  );
}

export function SubtitleUploadDialog({
  mediaFileId,
  onClose,
  onUploaded,
}: {
  mediaFileId: string;
  onClose: () => void;
  onUploaded?: () => void | Promise<void>;
}) {
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const [file, setFile] = React.useState<File | null>(null);
  const [language, setLanguage] = React.useState("");
  const [forced, setForced] = React.useState(false);
  const [hearingImpaired, setHearingImpaired] = React.useState(false);
  const [submitting, setSubmitting] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  const submit = React.useCallback(async () => {
    if (!file || !language) return;
    setSubmitting(true);
    setError(null);
    try {
      await postGraphqlUpload(
        uploadSubtitleMutation,
        {
          input: {
            mediaFileId,
            language,
            forced,
            hearingImpaired,
          },
        },
        "file",
        file,
        t("status.apiError"),
        { reason: "SUBTITLES_UPLOAD_TOO_LARGE" },
      );
      setGlobalStatus(t("subtitle.tools.uploaded"), { level: "SUCCESS" });
      await onUploaded?.();
      onClose();
    } catch (nextError) {
      setError(
        userFacingGraphQlErrorMessage(nextError, t("status.apiError"), t),
      );
    } finally {
      setSubmitting(false);
    }
  }, [
    file,
    forced,
    hearingImpaired,
    language,
    mediaFileId,
    onClose,
    onUploaded,
    setGlobalStatus,
    t,
  ]);

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !submitting) onClose();
      }}
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("subtitle.tools.upload")}</DialogTitle>
          <DialogDescription>
            {t("subtitle.tools.uploadHint")}
          </DialogDescription>
        </DialogHeader>
        <label className="flex flex-col gap-1.5 text-sm font-medium text-[var(--scry-ink2)]">
          {t("subtitle.tools.file")}
          <Input
            id="subtitle-upload-file"
            type="file"
            accept=".srt,.ass,.ssa,.vtt"
            onChange={(event) => setFile(event.target.files?.[0] ?? null)}
          />
        </label>
        <div className="flex flex-col gap-1.5 text-sm font-medium text-[var(--scry-ink2)]">
          {t("label.language")}
          <SubtitleLanguagePicker
            value={language ? [language] : []}
            onChange={(codes) => setLanguage(codes[0] ?? "")}
            singleSelect
            modal
            disabled={submitting}
            triggerId="subtitle-upload-language"
            searchInputId="subtitle-upload-language-search"
            optionIdPrefix="subtitle-upload-language-option"
            ariaLabel={t("label.language")}
          />
        </div>
        <CheckboxField
          id="subtitle-upload-forced"
          label={t("subtitle.forced")}
          checked={forced}
          onCheckedChange={(value) => setForced(value === true)}
        />
        <CheckboxField
          id="subtitle-upload-hearing-impaired"
          label={t("subtitle.hearingImpaired")}
          checked={hearingImpaired}
          onCheckedChange={(value) => setHearingImpaired(value === true)}
        />
        {error ? (
          <p className="text-sm text-[var(--scry-danger-text)]">{error}</p>
        ) : null}
        <DialogFooter>
          <Button variant="secondary" onClick={onClose} disabled={submitting}>
            {t("label.cancel")}
          </Button>
          <Button
            id="subtitle-upload-submit"
            onClick={() => void submit()}
            disabled={submitting || !file || !language}
          >
            {submitting ? <LoadingMark className="mr-1 h-4 w-4" /> : null}
            {t("subtitle.tools.upload")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

const SOURCE_KIND_KEYS: Readonly<Record<ImageSubtitleSource["kind"], string>> =
  {
    EMBEDDED: "subtitle.generate.kindEmbedded",
    SUP: "subtitle.generate.kindSup",
    IDX_SUB: "subtitle.generate.kindIdxSub",
  };

/** Makes a text subtitle from one of the media file's image subtitles. */
export function SubtitleGenerateDialog({
  mediaFileId,
  onClose,
}: {
  mediaFileId: string;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [sources, setSources] = React.useState<ImageSubtitleSource[] | null>(
    null,
  );
  const [sourceId, setSourceId] = React.useState(NO_CHOICE);
  const [language, setLanguage] = React.useState("");
  const [submitting, setSubmitting] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  React.useEffect(() => {
    let active = true;
    void client
      .query<{ imageSubtitleSources: ImageSubtitleSource[] }>(
        imageSubtitleSourcesQuery,
        { mediaFileId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error: queryError }) => {
        if (!active) return;
        if (queryError) {
          setError(
            userFacingGraphQlErrorMessage(queryError, t("status.apiError"), t),
          );
          setSources([]);
          return;
        }
        const list = data?.imageSubtitleSources ?? [];
        setSources(list);
        const first = list.find((source) => source.generatorAvailable);
        if (first) {
          setSourceId(first.sourceId);
          setLanguage(first.language ?? "");
        }
      });
    return () => {
      active = false;
    };
  }, [client, mediaFileId, t]);

  const options = React.useMemo(
    () =>
      (sources ?? []).map((source) => ({
        value: source.sourceId,
        label: [
          t(SOURCE_KIND_KEYS[source.kind]),
          source.codec,
          source.language,
          source.label,
          source.forced ? t("subtitle.forced") : null,
          source.generatorAvailable ? null : t("subtitle.generate.noPlugin"),
        ]
          .filter(Boolean)
          .join(" · "),
        disabled: !source.generatorAvailable,
      })),
    [sources, t],
  );

  const submit = React.useCallback(async () => {
    if (sourceId === NO_CHOICE) return;
    setSubmitting(true);
    setError(null);
    try {
      const { error: mutationError } = await client
        .mutation(startSubtitleGenerationMutation, {
          input: {
            mediaFileId,
            sourceId,
            language: language.trim() || null,
          },
        })
        .toPromise();
      if (mutationError) throw mutationError;
      setGlobalStatus(t("subtitle.generate.started"), { level: "SUCCESS" });
      onClose();
    } catch (nextError) {
      setError(
        userFacingGraphQlErrorMessage(nextError, t("status.apiError"), t),
      );
    } finally {
      setSubmitting(false);
    }
  }, [client, language, mediaFileId, onClose, setGlobalStatus, sourceId, t]);

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !submitting) onClose();
      }}
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("subtitle.generate.title")}</DialogTitle>
          <DialogDescription>{t("subtitle.generate.hint")}</DialogDescription>
        </DialogHeader>
        {sources === null ? <LoadingMark className="h-4 w-4" /> : null}
        {sources !== null && sources.length === 0 && !error ? (
          <p className="text-sm text-muted-foreground">
            {t("subtitle.generate.none")}
          </p>
        ) : null}
        {sources !== null && sources.length > 0 ? (
          <>
            <SingleSelectField
              id="subtitle-generate-source"
              label={t("subtitle.generate.source")}
              options={options}
              value={sourceId}
              onValueChange={(value) => {
                setSourceId(value);
                const chosen = sources.find(
                  (source) => source.sourceId === value,
                );
                setLanguage(chosen?.language ?? "");
              }}
              size="sm"
            />
            <label className="flex flex-col gap-1.5 text-sm font-medium text-[var(--scry-ink2)]">
              {t("subtitle.tools.language")}
              <Input
                id="subtitle-generate-language"
                value={language}
                maxLength={3}
                placeholder="en"
                onChange={(event) => setLanguage(event.target.value)}
                className="w-32"
              />
            </label>
          </>
        ) : null}
        {error ? (
          <p className="text-sm text-[var(--scry-danger-text)]">{error}</p>
        ) : null}
        <DialogFooter>
          <Button variant="secondary" onClick={onClose} disabled={submitting}>
            {t("label.cancel")}
          </Button>
          <Button
            id="subtitle-generate-submit"
            onClick={() => void submit()}
            disabled={submitting || sourceId === NO_CHOICE}
          >
            {submitting ? <LoadingMark className="mr-1 h-4 w-4" /> : null}
            {t("subtitle.generate.start")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
