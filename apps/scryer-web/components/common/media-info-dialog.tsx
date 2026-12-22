import * as React from "react";
import { FileScoreSummary } from "@/components/common/score-breakdown";
import { Info } from "lucide-react";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { formatUiDate } from "@/lib/utils/date-format";
import {
  attachmentRows,
  audioTrackRows,
  captionRows,
  chapterRows,
  mediaFileBaseName,
  mediaInfoSections,
  subtitleTrackRows,
  type MediaInfoFileDetails,
  type MediaInfoSection,
} from "@/lib/utils/media-info-format";
import { probeWarningText } from "@/lib/utils/probe-warning";
import { cn } from "@/lib/utils";

type Translate = (
  key: string,
  values?: Record<string, string | number>,
) => string;

/**
 * The file row's "everything we know" affordance: one pill that opens the full
 * record. Styled to sit in whichever pill rail it was dropped into.
 */
export function MediaInfoButton({
  file,
  id,
  presentation = "default",
}: {
  file: MediaInfoFileDetails;
  id?: string;
  presentation?: "default" | "selected-title";
}) {
  const t = useTranslate();
  const [open, setOpen] = React.useState(false);
  return (
    <>
      <button
        id={id}
        type="button"
        title={t("mediaFile.allInfo")}
        aria-label={t("mediaFile.allInfo")}
        onClick={() => setOpen(true)}
        className={
          presentation === "selected-title"
            ? "inline-flex cursor-pointer items-center gap-1 rounded-[6px] bg-[var(--scry-chip)] px-[9px] py-[3px] text-[10.5px] font-semibold text-[var(--scry-muted2)] hover:bg-[var(--scry-hover)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-focus)]"
            : "inline-flex cursor-pointer items-center gap-1 rounded border border-border bg-muted/50 px-1.5 py-0.5 text-[11px] font-medium text-muted-foreground hover:bg-muted dark:hover:bg-muted/80"
        }
      >
        <Info className="h-3 w-3 opacity-70" />
        {t("mediaFile.allInfo")}
      </button>
      {open ? (
        <MediaInfoDialog open onOpenChange={setOpen} file={file} />
      ) : null}
    </>
  );
}

/** Every recovered fact about one media file, as plain tables. */
/** Scan status codes the dialog names; any other code is shown as it is. */
const SCAN_STATUS_KEYS: Record<string, string> = {
  imported: "mediaFile.pendingScan",
  scanned: "history.scanned",
  scan_failed: "mediaFile.scanFailed",
  review_required: "mediaFile.reviewRequired",
};

const FILE_ROLE_KEYS: Record<string, string> = {
  primary: "mediaFile.primary",
  additional: "mediaFile.additional",
};

/**
 * Below `sm` a track table drops its header row and each row becomes a block
 * of lines, every cell showing its column's name beside the value.
 */
const STACKED_TABLE_CLASS = "max-sm:block";
const STACKED_HEADER_CLASS = "max-sm:hidden";
const STACKED_BODY_CLASS = "max-sm:block";
const STACKED_ROW_CLASS = "max-sm:block max-sm:py-2";
const STACKED_CELL_CLASS =
  "max-sm:[overflow-wrap:anywhere] max-sm:grid max-sm:grid-cols-[7rem_minmax(0,1fr)] max-sm:gap-3 max-sm:py-1 max-sm:before:font-medium max-sm:before:text-muted-foreground max-sm:before:content-[attr(data-label)]";
const STACKED_NAME_CELL_CLASS = cn(
  STACKED_CELL_CLASS,
  "[overflow-wrap:anywhere] sm:min-w-32",
);

export function MediaInfoDialog({
  open,
  onOpenChange,
  file,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  file: MediaInfoFileDetails;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const listing = file.releaseListing;
  const labels = {
    added: file.createdAt
      ? formatUiDate(file.createdAt, dateTimeFormat, {
          fallback: file.createdAt,
        })
      : null,
    grabbedAt: file.grabbedAt
      ? formatUiDate(file.grabbedAt, dateTimeFormat, {
          fallback: file.grabbedAt,
        })
      : null,
    listingPublishedAt: listing?.publishedAt
      ? formatUiDate(listing.publishedAt, dateTimeFormat, {
          fallback: listing.publishedAt,
        })
      : null,
    listingCapturedAt: listing
      ? formatUiDate(listing.capturedAt, dateTimeFormat, {
          fallback: listing.capturedAt,
        })
      : null,
    listingAgeAtGrab:
      listing?.ageDaysAtGrab == null
        ? null
        : t(
            listing.ageDaysAtGrab === 1
              ? "mediaInfo.listingAgeDay"
              : "mediaInfo.listingAgeDays",
            {
              count: listing.ageDaysAtGrab,
            },
          ),
    sourceKind: file.source
      ? t(`transcoding.mediaInfo.kind.${file.source.kind}`)
      : null,
    scanStatus: SCAN_STATUS_KEYS[file.scanStatus]
      ? t(SCAN_STATUS_KEYS[file.scanStatus])
      : null,
    role:
      file.role && FILE_ROLE_KEYS[file.role]
        ? t(FILE_ROLE_KEYS[file.role])
        : null,
    yes: t("label.yes"),
    no: t("label.no"),
  };
  const sections = mediaInfoSections(file, labels);
  const audio = audioTrackRows(file);
  const subtitles = subtitleTrackRows(file);
  const chapters = chapterRows(file);
  const attachments = attachmentRows(file);
  const captions = captionRows(file);
  const attempt = file.analysisAttempt;
  const fileName = mediaFileBaseName(file.filePath);

  const fieldSection = (id: string) =>
    sections.find((entry) => entry.id === id) ?? null;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        id="media-info-dialog"
        className="max-h-[85vh] overflow-y-auto sm:max-w-3xl"
      >
        <DialogHeader className="min-w-0">
          <DialogTitle className="break-all">
            {fileName ?? t("mediaFile.allInfo")}
          </DialogTitle>
          {file.filePath ? (
            <DialogDescription className="break-all">
              {file.filePath}
            </DialogDescription>
          ) : null}
        </DialogHeader>

        <div className="min-w-0 space-y-5 text-sm">
          <FileScoreSummary
            idPrefix="media-info"
            evaluation={file.currentScoreEvaluation}
            acquisitionScore={file.acquisitionScore}
            scoringLog={file.scoringLog}
          />
          <FieldTable section={fieldSection("media-info-file")} t={t} />
          <FieldTable section={fieldSection("media-info-video")} t={t} />

          {audio.length > 0 ? (
            <Section
              id="media-info-audio"
              heading={t("mediaInfo.sectionAudio")}
            >
              <Table density="dense" className={STACKED_TABLE_CLASS}>
                <TableHeader className={STACKED_HEADER_CLASS}>
                  <TableRow>
                    <TableHead>{t("mediaInfo.colIndex")}</TableHead>
                    <TableHead>{t("mediaInfo.colLanguage")}</TableHead>
                    <TableHead>{t("mediaInfo.colCodec")}</TableHead>
                    <TableHead>{t("mediaInfo.colProfile")}</TableHead>
                    <TableHead>{t("mediaInfo.colChannels")}</TableHead>
                    <TableHead>{t("mediaInfo.colBitrate")}</TableHead>
                    <TableHead>{t("mediaInfo.colSampleRate")}</TableHead>
                    <TableHead>{t("mediaInfo.colSampleDepth")}</TableHead>
                    <TableHead>{t("mediaInfo.colRoles")}</TableHead>
                    <TableHead>{t("mediaInfo.colName")}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody className={STACKED_BODY_CLASS}>
                  {audio.map((track) => (
                    <TableRow
                      key={track.index}
                      data-ui="media-info-row"
                      className={STACKED_ROW_CLASS}
                    >
                      <TableCell
                        data-label={t("mediaInfo.colIndex")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.index}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colLanguage")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.languageInferred ? (
                          <em>{track.language}*</em>
                        ) : (
                          track.language
                        )}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colCodec")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.codec ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colProfile")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.profile ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colChannels")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.channels ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colBitrate")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.bitrate ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colSampleRate")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.sampleRate ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colSampleDepth")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.sampleDepth ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colRoles")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.roleKeys.map((key) => t(key)).join(", ") || "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colName")}
                        className={STACKED_NAME_CELL_CLASS}
                      >
                        {track.name ?? "—"}
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
              {audio.some((track) => track.languageInferred) ? (
                <p
                  id="media-info-audio-language-footnote"
                  className="mt-2 text-xs text-muted-foreground"
                >
                  * {t("mediaInfo.inferredLanguageFootnote")}
                </p>
              ) : null}
            </Section>
          ) : null}

          {subtitles.length > 0 ? (
            <Section
              id="media-info-subtitles"
              heading={t("mediaInfo.sectionSubtitles")}
            >
              <Table density="dense" className={STACKED_TABLE_CLASS}>
                <TableHeader className={STACKED_HEADER_CLASS}>
                  <TableRow>
                    <TableHead>{t("mediaInfo.colIndex")}</TableHead>
                    <TableHead>{t("mediaInfo.colLanguage")}</TableHead>
                    <TableHead>{t("mediaInfo.colCodec")}</TableHead>
                    <TableHead>{t("mediaInfo.colForced")}</TableHead>
                    <TableHead>{t("mediaInfo.colDefault")}</TableHead>
                    <TableHead>{t("mediaInfo.colName")}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody className={STACKED_BODY_CLASS}>
                  {subtitles.map((track) => (
                    <TableRow
                      key={track.index}
                      data-ui="media-info-row"
                      className={STACKED_ROW_CLASS}
                    >
                      <TableCell
                        data-label={t("mediaInfo.colIndex")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.index}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colLanguage")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.language}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colCodec")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.codec}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colForced")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.forced ? labels.yes : labels.no}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colDefault")}
                        className={STACKED_CELL_CLASS}
                      >
                        {track.default ? labels.yes : labels.no}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colName")}
                        className={STACKED_NAME_CELL_CLASS}
                      >
                        {track.name ?? "—"}
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </Section>
          ) : null}

          {captions.length > 0 ? (
            <Section
              id="media-info-captions"
              heading={t("mediaInfo.sectionCaptions")}
            >
              <ul className="space-y-1 text-muted-foreground">
                {captions.map((caption) => (
                  <li
                    key={`${caption.streamId}-${caption.standard}-${caption.serviceNumber}`}
                  >
                    {[
                      caption.standard,
                      caption.serviceNumber,
                      caption.language,
                      caption.streamId,
                    ]
                      .filter((part): part is string => Boolean(part))
                      .join(" · ")}
                  </li>
                ))}
              </ul>
            </Section>
          ) : null}

          <FieldTable section={fieldSection("media-info-release")} t={t} />

          <FieldTable
            section={fieldSection("media-info-release-listing")}
            t={t}
          />

          <FieldTable section={fieldSection("media-info-analysis")} t={t} />

          {chapters.length > 0 ? (
            <Section
              id="media-info-chapters"
              heading={t("mediaInfo.sectionChapters")}
            >
              <Table density="dense" className={STACKED_TABLE_CLASS}>
                <TableHeader className={STACKED_HEADER_CLASS}>
                  <TableRow>
                    <TableHead>{t("mediaInfo.colIndex")}</TableHead>
                    <TableHead>{t("mediaInfo.colStart")}</TableHead>
                    <TableHead>{t("mediaInfo.colEnd")}</TableHead>
                    <TableHead>{t("mediaInfo.colTitle")}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody className={STACKED_BODY_CLASS}>
                  {chapters.map((chapter) => (
                    <TableRow
                      key={chapter.index}
                      data-ui="media-info-row"
                      className={STACKED_ROW_CLASS}
                    >
                      <TableCell
                        data-label={t("mediaInfo.colIndex")}
                        className={STACKED_CELL_CLASS}
                      >
                        {chapter.index}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colStart")}
                        className={STACKED_CELL_CLASS}
                      >
                        {chapter.start}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colEnd")}
                        className={STACKED_CELL_CLASS}
                      >
                        {chapter.end ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colTitle")}
                        className={STACKED_NAME_CELL_CLASS}
                      >
                        {chapter.title ?? "—"}
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </Section>
          ) : null}

          {attachments.length > 0 ? (
            <Section
              id="media-info-attachments"
              heading={t("mediaInfo.sectionAttachments")}
            >
              <Table density="dense" className={STACKED_TABLE_CLASS}>
                <TableHeader className={STACKED_HEADER_CLASS}>
                  <TableRow>
                    <TableHead>{t("mediaInfo.colName")}</TableHead>
                    <TableHead>{t("mediaInfo.colType")}</TableHead>
                    <TableHead>{t("mediaInfo.colSize")}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody className={STACKED_BODY_CLASS}>
                  {attachments.map((attachment) => (
                    <TableRow
                      key={attachment.id}
                      data-ui="media-info-row"
                      className={STACKED_ROW_CLASS}
                    >
                      <TableCell
                        data-label={t("mediaInfo.colName")}
                        className={STACKED_NAME_CELL_CLASS}
                      >
                        {attachment.name}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colType")}
                        className={STACKED_CELL_CLASS}
                      >
                        {attachment.mediaType ?? "—"}
                      </TableCell>
                      <TableCell
                        data-label={t("mediaInfo.colSize")}
                        className={STACKED_CELL_CLASS}
                      >
                        {attachment.size ?? "—"}
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </Section>
          ) : null}

          {file.analysis ? null : (
            <p
              id="media-info-no-analysis"
              className="text-xs text-muted-foreground"
            >
              {t("mediaFile.noAnalysis")}
            </p>
          )}
          {attempt && !attempt.succeeded ? (
            <div
              id="media-info-attempt-failed"
              className="space-y-1 rounded border border-amber-500 p-2 text-xs"
              role="status"
            >
              <p>
                {t("mediaFile.analysisLatestInspection", {
                  status: attempt.report.status.toLowerCase(),
                  time: new Date(attempt.attemptedAt).toLocaleString(),
                })}
              </p>
              <p>
                {t(
                  (file.analysis?.revision ?? 0) > 0
                    ? "mediaFile.analysisPreviousRetained"
                    : "mediaFile.analysisNoneSaved",
                )}
              </p>
              {attempt.report.budgetExhausted ? (
                <p>{t("mediaFile.analysisBudgetExhausted")}</p>
              ) : null}
              {attempt.report.warnings.map((warning, index) => (
                <p key={`${warning.code}-${index}`}>
                  {probeWarningText(warning, t)}
                </p>
              ))}
            </div>
          ) : null}
        </div>
      </DialogContent>
    </Dialog>
  );
}

function Section({
  id,
  heading,
  children,
}: {
  id: string;
  heading: string;
  children: React.ReactNode;
}) {
  return (
    <section id={id} className="space-y-1">
      <h3 className="text-xs font-medium text-muted-foreground">{heading}</h3>
      {children}
    </section>
  );
}

function FieldTable({
  section,
  t,
  children,
}: {
  section: MediaInfoSection | null;
  t: Translate;
  children?: React.ReactNode;
}) {
  if (!section) return null;
  return (
    <Section id={section.id} heading={t(section.titleKey)}>
      <Table density="dense">
        <TableBody>
          {section.rows.map((entry, index) => (
            <TableRow
              key={`${entry.labelKey}-${index}`}
              data-ui="media-info-row"
            >
              <TableCell className="w-28 align-top font-medium text-muted-foreground [overflow-wrap:anywhere] sm:w-56">
                {entry.label ?? t(entry.labelKey)}
              </TableCell>
              <TableCell className="align-top [overflow-wrap:anywhere]">
                {entry.value}
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
      {children}
    </Section>
  );
}
