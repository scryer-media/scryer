import * as React from "react";
import { useClient } from "urql";
import { Copy, Sparkles } from "lucide-react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Table, TableBody, TableCell, TableRow } from "@/components/ui/table";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  mediaFileTranscodeRecordQuery,
  type TranscodeRecord,
  type TranscodeRecordArgumentsOrigin,
  type TranscodeRecordFilmRate,
} from "@/lib/graphql/transcoding";
import { useSessionUser } from "@/lib/hooks/use-auth";
import { copyText } from "@/lib/utils/clipboard";
import { APP_PERMISSIONS, hasAppPermission } from "@/lib/utils/permissions";
import {
  transcodeErrorMessage,
  transcodePlanNoticeMessage,
} from "@/lib/utils/transcode-error-message";

type Translate = ReturnType<typeof useTranslate>;

type Row = { label: string; value: React.ReactNode };

/**
 * The file row's "how was this made" pill, beside Media info on a file
 * Scryer transcoded. The record is read only when the dialog opens.
 */
export function TranscodeInfoButton({
  mediaFileId,
  id,
  presentation = "default",
}: {
  mediaFileId: string;
  id?: string;
  presentation?: "default" | "selected-title";
}) {
  const t = useTranslate();
  const user = useSessionUser();
  const [open, setOpen] = React.useState(false);
  if (!hasAppPermission(user, APP_PERMISSIONS.manageSystemSettings)) {
    return null;
  }
  return (
    <>
      <button
        id={id}
        type="button"
        title={t("transcoding.record.button")}
        aria-label={t("transcoding.record.button")}
        onClick={() => setOpen(true)}
        className={
          presentation === "selected-title"
            ? "inline-flex cursor-pointer items-center gap-1 rounded-[6px] bg-[var(--scry-chip)] px-[9px] py-[3px] text-[10.5px] font-semibold text-[var(--scry-muted2)] hover:bg-[var(--scry-hover)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-focus)]"
            : "inline-flex cursor-pointer items-center gap-1 rounded border border-border bg-muted/50 px-1.5 py-0.5 text-[11px] font-medium text-muted-foreground hover:bg-muted dark:hover:bg-muted/80"
        }
      >
        <Sparkles className="h-3 w-3 opacity-70" />
        {t("transcoding.record.button")}
      </button>
      {open ? (
        <TranscodeInfoDialog mediaFileId={mediaFileId} onOpenChange={setOpen} />
      ) : null}
    </>
  );
}

/** What one transcode was made with, read when it opens. */
export function TranscodeInfoDialog({
  mediaFileId,
  onOpenChange,
}: {
  mediaFileId: string;
  onOpenChange: (open: boolean) => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [record, setRecord] = React.useState<TranscodeRecord | null>(null);
  const [loading, setLoading] = React.useState(true);

  React.useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const { data, error } = await client
          .query<{ mediaFileTranscodeRecord?: TranscodeRecord | null }>(
            mediaFileTranscodeRecordQuery,
            { mediaFileId },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        if (!cancelled) setRecord(data?.mediaFileTranscodeRecord ?? null);
      } catch (error) {
        if (!cancelled) {
          setGlobalStatus(
            transcodeErrorMessage(error, t, t("status.failedToLoad")),
            { level: "ERROR" },
          );
        }
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [client, mediaFileId, setGlobalStatus, t]);

  return (
    <Dialog open onOpenChange={onOpenChange}>
      <DialogContent
        id="transcode-info-dialog"
        className="sm:max-h-[85dvh] sm:max-w-3xl"
      >
        <DialogHeader>
          <DialogTitle>{t("transcoding.record.title")}</DialogTitle>
          <DialogDescription>
            {t("transcoding.record.description")}
          </DialogDescription>
        </DialogHeader>
        {loading ? (
          <LoadingMark />
        ) : record ? (
          <TranscodeRecordView record={record} t={t} />
        ) : (
          <p id="transcode-info-none" className="text-sm text-muted-foreground">
            {t("transcoding.record.none")}
          </p>
        )}
      </DialogContent>
    </Dialog>
  );
}

function TranscodeRecordView({
  record,
  t,
}: {
  record: TranscodeRecord;
  t: Translate;
}) {
  const { profile, choices, input, tool } = record;
  return (
    <div className="space-y-5 text-sm">
      <FieldTable
        id="transcode-info-profile"
        heading={t("transcoding.record.sectionProfile")}
        rows={profileRows(record, t)}
      />
      {profile.level === "EXPERT" ? (
        // An Expert profile carries its own ffmpeg arguments rather than
        // video and audio settings; the command below shows them.
        <p className="text-xs text-muted-foreground">
          {t("transcoding.profile.customArguments")}
        </p>
      ) : profile.video ? (
        <FieldTable
          id="transcode-info-video"
          heading={t("transcoding.profile.video")}
          rows={videoRows(profile.video, t)}
        />
      ) : (
        <p className="text-xs text-muted-foreground">
          {t("transcoding.profile.videoCopied")}
        </p>
      )}
      {profile.level === "EXPERT" ? null : profile.audio ? (
        <FieldTable
          id="transcode-info-audio"
          heading={t("transcoding.profile.audio")}
          rows={audioRows(profile.audio, t)}
        />
      ) : (
        <p className="text-xs text-muted-foreground">
          {t("transcoding.profile.audioCopied")}
        </p>
      )}
      <FieldTable
        id="transcode-info-choices"
        heading={t("transcoding.record.sectionChoices")}
        rows={choiceRows(choices, t)}
      />
      <Section
        id="transcode-info-input"
        heading={t("transcoding.record.sectionInput")}
      >
        {input ? (
          <EncoderInput input={input} t={t} />
        ) : (
          <p className="text-xs text-muted-foreground">
            {t("transcoding.record.noArguments")}
          </p>
        )}
      </Section>
      {tool ? (
        <FieldTable
          id="transcode-info-tool"
          heading={t("transcoding.record.sectionTool")}
          rows={toolRows(tool, input?.origin ?? null, t)}
          executor={tool.executor}
        />
      ) : null}
    </div>
  );
}

function EncoderInput({
  input,
  t,
}: {
  input: NonNullable<TranscodeRecord["input"]>;
  t: Translate;
}) {
  const [copied, setCopied] = React.useState(false);
  const commandLine = input.arguments
    ? ["ffmpeg", ...input.arguments].map(shellWord).join(" ")
    : null;
  return (
    <div className="space-y-2">
      <p className="text-xs text-muted-foreground">
        {t(`transcoding.record.origin.${input.origin}`)}
      </p>
      {UNREPORTED_ORIGINS.has(input.origin) ? null : commandLine ? (
        <div className="space-y-1">
          {input.cut ? (
            <p className="text-xs text-muted-foreground">
              {input.origin === "REPORTED_BY_WORKER"
                ? t("transcoding.record.argumentsCutByWorker")
                : t("transcoding.record.argumentsCutByScryer")}
            </p>
          ) : null}
          <pre
            id="transcode-info-command"
            aria-label={t("transcoding.record.commandLine")}
            className="max-h-64 overflow-auto whitespace-pre-wrap break-all rounded border border-border bg-muted/50 p-2 font-mono text-xs"
          >
            {commandLine}
          </pre>
          <Button
            id="transcode-info-copy-command"
            type="button"
            size="sm"
            variant="outline"
            onClick={async () => {
              setCopied(await copyText(commandLine));
            }}
          >
            <Copy className="h-4 w-4" />
            {copied ? t("label.copied") : t("label.copy")}
          </Button>
        </div>
      ) : input.refused ? (
        <p className="text-xs text-muted-foreground">
          {t("transcoding.record.refused", { code: input.refused })}
        </p>
      ) : (
        <p className="text-xs text-muted-foreground">
          {t("transcoding.record.noArguments")}
        </p>
      )}
    </div>
  );
}

/** One argument as a POSIX shell reads it back. */
function shellWord(word: string): string {
  if (word !== "" && /^[A-Za-z0-9_@%+=:,./-]+$/.test(word)) return word;
  return `'${word.replaceAll("'", `'\\''`)}'`;
}

function profileRows(record: TranscodeRecord, t: Translate): Row[] {
  const { profile } = record;
  return [
    { label: t("transcoding.record.profile"), value: profile.name },
    ...(profile.level
      ? [
          {
            label: t("transcoding.field.level"),
            value: t(`transcoding.level.${profile.level}`),
          },
        ]
      : []),
    { label: t("transcoding.record.revision"), value: profile.revision },
  ];
}

function videoRows(
  video: NonNullable<TranscodeRecord["profile"]["video"]>,
  t: Translate,
): Row[] {
  const rows: Row[] = [
    {
      label: t("transcoding.field.format"),
      value: t(`transcoding.videoFormat.${video.format}`),
    },
    {
      label: t("transcoding.field.resolution"),
      value: t(`transcoding.resolution.${video.resolution}`),
    },
  ];
  if (video.qualityPreset) {
    rows.push({
      label: t("transcoding.field.quality"),
      value: t(`transcoding.qualityPreset.${video.qualityPreset}`),
    });
  }
  if (video.qualityScale !== null) {
    rows.push({
      label: t("transcoding.field.qualityScale"),
      value: video.qualityScale,
    });
  }
  rows.push(
    {
      label: t("transcoding.field.hdr"),
      value: t(`transcoding.hdr.${video.hdr}`),
    },
    {
      label: t("transcoding.field.bitDepth"),
      value: t(`transcoding.bitDepth.${video.bitDepth}`),
    },
    {
      label: t("transcoding.field.effort"),
      value: t(`transcoding.effort.${video.effort}`),
    },
    {
      label: t("transcoding.field.hardware"),
      value: t(`transcoding.hardware.${video.hardware}`),
    },
    {
      label: t("transcoding.field.byContent"),
      value: video.byContent ? t("label.yes") : t("label.no"),
    },
  );
  return rows;
}

function audioRows(
  audio: NonNullable<TranscodeRecord["profile"]["audio"]>,
  t: Translate,
): Row[] {
  const rows: Row[] = [
    {
      label: t("transcoding.field.audioAction"),
      value: t(`transcoding.audioAction.${audio.action}`),
    },
    {
      label: t("transcoding.field.format"),
      value: t(`transcoding.audioFormat.${audio.format}`),
    },
  ];
  if (audio.qualityPreset) {
    rows.push({
      label: t("transcoding.field.quality"),
      value: t(`transcoding.qualityPreset.${audio.qualityPreset}`),
    });
  }
  if (audio.bitratePerChannelKbps !== null) {
    rows.push({
      label: t("transcoding.field.bitratePerChannel"),
      value: `${audio.bitratePerChannelKbps} kbps`,
    });
  }
  rows.push(
    {
      label: t("transcoding.field.channels"),
      value: t(`transcoding.audioChannels.${audio.channels}`),
    },
    {
      label: t("transcoding.field.lossless"),
      value: t(`transcoding.lossless.${audio.lossless}`),
    },
    {
      label: t("transcoding.field.languages"),
      value: t(`transcoding.audioLanguages.${audio.languages}`),
    },
  );
  return rows;
}

function choiceRows(choices: TranscodeRecord["choices"], t: Translate): Row[] {
  const rows: Row[] = [];
  if (choices.encoder) {
    rows.push({
      label: t("transcoding.record.videoEncoder"),
      value: choices.encoder,
    });
  }
  if (choices.rate) {
    const value =
      choices.rate.kind === "BITRATE"
        ? Math.round(choices.rate.value / 1000)
        : choices.rate.value;
    rows.push({
      label: t("transcoding.record.rate"),
      value: t(`transcoding.record.rate.${choices.rate.kind}`, { value }),
    });
  }
  if (choices.preset !== null) {
    rows.push({
      label: t("transcoding.record.preset"),
      value: choices.presetSource
        ? t(`transcoding.record.presetSource.${choices.presetSource}`, {
            preset: choices.preset,
          })
        : choices.preset,
    });
  }
  if (choices.hdr) {
    rows.push({
      label: t("transcoding.field.hdr"),
      value: t(`transcoding.record.hdr.${choices.hdr}`),
    });
  }
  if (choices.fields) {
    rows.push({
      label: t("transcoding.record.fields"),
      value:
        choices.fields === "SOFT_TELECINE" && choices.filmRate
          ? filmRateText(t, choices.filmRate)
          : t(`transcoding.record.fields.${choices.fields}`),
    });
  }
  if (choices.bitDepth) {
    rows.push({
      label: t("transcoding.field.bitDepth"),
      value:
        choices.bitDepth === "SOURCE"
          ? t("transcoding.record.bitDepth.SOURCE")
          : t(`transcoding.bitDepth.${choices.bitDepth}`),
    });
  }
  if (choices.sourceBitDepth !== null) {
    rows.push({
      label: t("transcoding.record.sourceBitDepth"),
      value: t("transcoding.record.bits", { count: choices.sourceBitDepth }),
    });
  }
  if (choices.content) {
    const evidence = choices.content.evidence.map((code) =>
      codeMessage(CONTENT_EVIDENCE_KEYS, code, t),
    );
    rows.push({
      label: t("transcoding.record.contentType"),
      value: [
        t(`transcoding.record.contentType.${choices.content.contentType}`),
        ...(evidence.length > 0 ? [`(${evidence.join("; ")})`] : []),
      ].join(" "),
    });
  }
  if (choices.tuning.length > 0 || choices.tuningNone) {
    rows.push({
      label: t("transcoding.record.tuning"),
      value:
        choices.tuning.length > 0 ? (
          <ul className="space-y-1">
            {choices.tuning.map((change) => (
              <li key={change.setting}>
                {t("transcoding.record.tuningChange", {
                  setting: codeMessage(TUNING_SETTING_KEYS, change.setting, t),
                  after: change.after,
                  version: change.tableVersion,
                })}
              </li>
            ))}
          </ul>
        ) : (
          codeMessage(TUNING_NONE_KEYS, choices.tuningNone ?? "", t)
        ),
    });
  }
  if (choices.tuningSkipped.length > 0) {
    rows.push({
      label: t("transcoding.record.tuning"),
      value: (
        <ul className="space-y-1">
          {choices.tuningSkipped.map((skip) => (
            <li key={skip.setting}>
              {t("transcoding.record.tuningSkipped", {
                setting: codeMessage(TUNING_SETTING_KEYS, skip.setting, t),
                reason: codeMessage(TUNING_SKIP_KEYS, skip.reason, t),
              })}
            </li>
          ))}
        </ul>
      ),
    });
  }
  if (choices.notices.length > 0) {
    rows.push({
      label: t("transcoding.record.notices"),
      value: (
        <ul className="space-y-1">
          {choices.notices.map((notice) => (
            <li key={notice.code}>
              {transcodePlanNoticeMessage(notice.code, notice.facts, t)}
            </li>
          ))}
        </ul>
      ),
    });
  }
  return rows;
}

/** What decided a title's content type, by the server's evidence code. */
const CONTENT_EVIDENCE_KEYS: Record<string, string> = {
  TRANSCODE_CONTENT_FACET_ANIME:
    "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME",
  TRANSCODE_CONTENT_ANIME_EXTERNAL_ID:
    "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID",
  TRANSCODE_CONTENT_ANIME_TAG:
    "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG",
  TRANSCODE_CONTENT_GENRE_ANIME:
    "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME",
  TRANSCODE_CONTENT_GENRE_ANIMATION:
    "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION",
  TRANSCODE_CONTENT_GENRE_ACTION:
    "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION",
  TRANSCODE_CONTENT_NO_SIGNAL:
    "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL",
};

/** Why no setting was chosen for the content type, by the server's code. */
const TUNING_NONE_KEYS: Record<string, string> = {
  TRANSCODE_TUNING_EXPERT_PROFILE:
    "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE",
  TRANSCODE_TUNING_NONE_FOR_ENCODER:
    "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER",
  TRANSCODE_TUNING_NONE_FOR_CONTENT:
    "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT",
  TRANSCODE_TUNING_BY_CONTENT_OFF:
    "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF",
  TRANSCODE_TUNING_NO_VIDEO_ENCODE:
    "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE",
  TRANSCODE_TUNING_CONTENT_UNKNOWN:
    "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN",
};

/** An encoder setting's name, by the server's stable setting name. */
const TUNING_SETTING_KEYS: Record<string, string> = {
  "x265.tune": "transcoding.record.tuningSetting.x265Tune",
  "svtav1.variance-boost-strength":
    "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength",
};

/** Why a setting chosen for the content type was left out of the run. */
const TUNING_SKIP_KEYS: Record<string, string> = {
  TRANSCODE_TUNING_NOT_SCRYER_FFMPEG:
    "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG",
  TRANSCODE_TUNING_FIELD_NOT_READ:
    "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ",
};

/** What became of film flagged for pulldown, and why it kept its timing. */
function filmRateText(t: Translate, filmRate: TranscodeRecordFilmRate): string {
  if (filmRate.kind !== "KEPT") {
    return t(`transcoding.record.filmRate.${filmRate.kind}`);
  }
  const reason = t(
    `transcoding.record.filmRate.KEPT.${filmRate.keptReason ?? "UNKNOWN"}`,
  );
  return filmRate.frame === null
    ? reason
    : t("transcoding.record.filmRate.atFrame", {
        reason,
        frame: String(filmRate.frame),
      });
}

/** A code in the viewer's language; one this client does not know as sent. */
function codeMessage(
  keys: Record<string, string>,
  code: string,
  t: Translate,
): string {
  return Object.hasOwn(keys, code) ? t(keys[code]) : code;
}

/** Origins of a run whose worker has not said what it ran. */
const UNREPORTED_ORIGINS = new Set<TranscodeRecordArgumentsOrigin>([
  "AWAITING_REPORT",
  "NOT_REPORTED",
]);

const FORK_DISTRIBUTIONS = new Set(["SCRYER_MANAGED", "SCRYER_FORK"]);

function toolRows(
  tool: NonNullable<TranscodeRecord["tool"]>,
  origin: TranscodeRecordArgumentsOrigin | null,
  t: Translate,
): Row[] {
  const rows: Row[] = [
    {
      label: t("transcoding.record.executor"),
      // Scryer's own worker has no name of its own to add.
      value:
        tool.workerName && tool.executor !== "SCRYER_FFMPEG"
          ? `${t(`transcoding.record.executor.${tool.executor}`)} · ${tool.workerName}`
          : t(`transcoding.record.executor.${tool.executor}`),
    },
    {
      label: t("transcoding.record.distribution"),
      value:
        origin === "AWAITING_REPORT"
          ? t("transcoding.record.notReportedYet")
          : origin === "NOT_REPORTED"
            ? t("transcoding.record.notReported")
            : FORK_DISTRIBUTIONS.has(tool.distribution)
              ? t(`transcoding.record.distribution.${tool.distribution}`)
              : t(`transcoding.workers.ffmpegSource.${tool.distribution}`),
    },
  ];
  const optional: Array<[string, string | number | null]> = [
    ["transcoding.record.encoderLibrary", tool.encoderLibrary],
    ["transcoding.record.ffmpegRelease", tool.ffmpegRelease],
    ["transcoding.record.ffmpegVersion", tool.ffmpegVersion],
    ["transcoding.record.forkReleaseTag", tool.forkReleaseTag],
    ["transcoding.record.forkLevel", tool.forkLevel],
  ];
  for (const [key, value] of optional) {
    if (value !== null) rows.push({ label: t(key), value });
  }
  return rows;
}

function Section({
  id,
  heading,
  executor,
  children,
}: {
  id: string;
  heading: string;
  /** The executor a tool section is about, as its `data-executor`. */
  executor?: string;
  children: React.ReactNode;
}) {
  return (
    <section id={id} data-executor={executor} className="space-y-1">
      <h3 className="text-xs font-medium text-muted-foreground">{heading}</h3>
      {children}
    </section>
  );
}

function FieldTable({
  id,
  heading,
  rows,
  executor,
}: {
  id: string;
  heading: string;
  rows: Row[];
  executor?: string;
}) {
  if (rows.length === 0) return null;
  return (
    <Section id={id} heading={heading} executor={executor}>
      <Table density="dense">
        <TableBody>
          {rows.map((row, index) => (
            <TableRow
              key={`${row.label}-${index}`}
              data-ui="transcode-info-row"
            >
              <TableCell className="w-28 align-top font-medium text-muted-foreground [overflow-wrap:anywhere] sm:w-56">
                {row.label}
              </TableCell>
              <TableCell className="break-all">{row.value}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Section>
  );
}
