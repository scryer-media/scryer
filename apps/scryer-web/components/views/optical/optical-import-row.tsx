import type { ComponentProps, ReactNode } from "react";
import { ActivityProgressBar } from "@/components/views/activity-progress-bar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { OpticalReadOutcomeDetails } from "@/components/views/optical/optical-read-failure";
import {
  SECTION_TABLE_HEAD_ROW_CLASS,
  SECTION_TABLE_ROW_CLASS,
  SectionTableHead,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type {
  OpticalDiscFormat,
  OpticalImport,
  OpticalImportProgressState,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { getProgressBarColor } from "@/lib/utils/activity-utils";
import { formatUiDate } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { OPTICAL_DISC_FORMAT_KEYS } from "@/lib/utils/optical-drives";
import { opticalTitleStagesLine } from "@/lib/utils/optical-import-titles";
import type { OpticalReadOutcome } from "@/lib/utils/optical-read-outcome";
import {
  type OpticalImportPresentation,
  type OpticalReadProgress,
  type OpticalStatusTone,
  type OpticalImportOpens,
  opticalAttentionMessage,
  opticalProgressPercent,
  opticalReadProgressLabel,
} from "@/lib/utils/optical-import-status";

const BADGE_TONE: Record<
  OpticalStatusTone,
  ComponentProps<typeof Badge>["tone"]
> = {
  info: "info",
  warning: "warning",
  success: "positive",
  danger: "negative",
  accent: "accent",
  neutral: "neutral",
};

/**
 * Whether an import goes on by itself or waits for the operator. One that is
 * done or closed has no chip of its own: its status says so.
 */
const OVERALL_CHIPS: Record<
  OpticalImportProgressState,
  { labelKey: string; tone: ComponentProps<typeof Badge>["tone"] } | null
> = {
  RUNNING: { labelKey: "jobs.status.running", tone: "info" },
  NEEDS_YOU: { labelKey: "optical.progress.needsYou", tone: "warning" },
  DONE: null,
  ENDED: null,
};

/** Where an import stands as a whole, then what it does now. */
export function OpticalImportChips({
  overall,
  presentation,
}: {
  overall: OpticalImportProgressState;
  presentation: OpticalImportPresentation;
}) {
  const t = useTranslate();
  const chip = OVERALL_CHIPS[overall];
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {chip ? (
        <Badge data-overall={overall} tone={chip.tone}>
          {t(chip.labelKey)}
        </Badge>
      ) : null}
      <OpticalStatusChip presentation={presentation} />
    </div>
  );
}

/** An import's status as a chip. */
export function OpticalStatusChip({
  presentation,
}: {
  presentation: OpticalImportPresentation;
}) {
  const t = useTranslate();
  return (
    <Badge
      data-status={presentation.status}
      tone={BADGE_TONE[presentation.tone]}
    >
      {t(presentation.labelKey)}
    </Badge>
  );
}

/** The read's progress bar and its bytes line. */
export function OpticalReadProgressBar({
  progress,
}: {
  progress: OpticalReadProgress;
}) {
  const t = useTranslate();
  return (
    <ActivityProgressBar
      percent={opticalProgressPercent(progress.fraction ?? 0)}
      remainingLabel={opticalReadProgressLabel(progress, t)}
      colorClass={getProgressBarColor("DOWNLOADING")}
      compact
      indeterminate={progress.fraction === null}
    />
  );
}

/** The disc imports table. On a phone each row stacks, its action kept in view. */
export function OpticalImportsTable({
  id,
  children,
}: {
  id: string;
  children: ReactNode;
}) {
  const t = useTranslate();
  return (
    <Table id={id} className="max-md:block">
      <TableHeader className="max-md:sr-only">
        <TableRow className={SECTION_TABLE_HEAD_ROW_CLASS}>
          <SectionTableHead className="w-1/5 ps-4">
            {t("optical.import.disc")}
          </SectionTableHead>
          <SectionTableHead className="w-1/4">
            {t("label.title")}
          </SectionTableHead>
          <SectionTableHead>{t("label.status")}</SectionTableHead>
          <TableActionsHead className="pe-4 text-right font-semibold text-[var(--scry-muted3)]">
            {t("label.actions")}
          </TableActionsHead>
        </TableRow>
      </TableHeader>
      <TableBody className="max-md:block">{children}</TableBody>
    </Table>
  );
}

/** One disc import: what it reads, where it goes, how far it is. */
export function OpticalImportRow({
  id,
  discLabel,
  discFormat,
  libraryTitle,
  titleChosen = libraryTitle !== null,
  presentation,
  overall,
  progress,
  discRelease = null,
  outcome = null,
  attempts = [],
  expiresAt,
  busy = false,
  opens = null,
  onOpen,
  onCancel,
  cancelling = false,
  onEject,
}: {
  id: string;
  discLabel: string | null;
  discFormat: OpticalDiscFormat | null;
  /** The library title the disc is read for, once one is chosen. */
  libraryTitle: string | null;
  /** Whether a library title is chosen, when its name is not at hand. */
  titleChosen?: boolean;
  presentation: OpticalImportPresentation;
  /** Where the whole import stands, and its titles by stage. */
  overall: OpticalImport["progress"];
  progress: OpticalReadProgress | null;
  /** What to say of the disc once its read ended; null while it is needed. */
  discRelease?: string | null;
  /** How a read that did not end well ended. */
  outcome?: OpticalReadOutcome | null;
  /** What to say of the read's attempts, a line each. */
  attempts?: readonly string[];
  /** When an idle copy of the disc lapses. */
  expiresAt: string | null;
  busy?: boolean;
  /** What opening the import does: go on with it, or show how it ended. */
  opens?: OpticalImportOpens;
  onOpen?: () => void;
  /** Cancel an import the viewer may cancel. */
  onCancel?: () => void;
  /** Its cancel is under way. */
  cancelling?: boolean;
  /** Open the tray of the drive its disc is still in. */
  onEject?: () => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const attention = opticalAttentionMessage(presentation.attentionCode, t);
  const titles = opticalTitleStagesLine(overall.stageCounts, t);
  const closed =
    presentation.status === "completed" ||
    presentation.status === "cancelled" ||
    presentation.status === "expired";
  return (
    <TableRow
      id={id}
      data-status={presentation.status}
      aria-busy={cancelling || undefined}
      className={cn(
        SECTION_TABLE_ROW_CLASS,
        "max-md:grid max-md:grid-cols-[minmax(0,1fr)_auto] max-md:gap-y-1.5 max-md:px-4 max-md:py-3",
      )}
    >
      <TableCell className="align-top max-md:p-0 md:ps-4">
        <div className="font-medium text-[var(--scry-ink2)]">
          {discLabel ?? t("optical.import.unlabelled")}
        </div>
        {discFormat && discFormat !== "UNKNOWN" ? (
          <div className="text-xs text-muted-foreground">
            {t(OPTICAL_DISC_FORMAT_KEYS[discFormat])}
          </div>
        ) : null}
      </TableCell>
      <TableCell className="align-top max-md:col-span-2 max-md:row-start-2 max-md:p-0">
        {libraryTitle ??
          (titleChosen ? null : (
            <span className="text-muted-foreground">
              {t("optical.import.noTitle")}
            </span>
          ))}
      </TableCell>
      <TableCell className="space-y-1 align-top max-md:col-span-2 max-md:row-start-3 max-md:p-0">
        <OpticalImportChips
          overall={overall.state}
          presentation={presentation}
        />
        {titles ? (
          <p
            id={selectorId(id, "titles")}
            className="text-xs text-[var(--scry-ink2)]"
          >
            {titles}
          </p>
        ) : null}
        {progress ? (
          <div className="max-w-xs">
            <OpticalReadProgressBar progress={progress} />
          </div>
        ) : null}
        {attempts.length > 0 ? (
          <div
            id={selectorId(id, "attempts")}
            className="text-xs text-muted-foreground"
          >
            {attempts.map((line) => (
              <p key={line}>{line}</p>
            ))}
          </div>
        ) : null}
        {attention ? (
          <p className="text-xs text-[var(--scry-warning-text)]">{attention}</p>
        ) : null}
        {outcome && !closed ? (
          <OpticalReadOutcomeDetails id={id} outcome={outcome} />
        ) : null}
        {discRelease ? (
          <p
            id={selectorId(id, "disc-release")}
            className="text-xs text-muted-foreground"
          >
            {discRelease}
          </p>
        ) : null}
        {expiresAt && !closed ? (
          <p className="text-xs text-muted-foreground">
            {t("optical.import.copyKeptUntil", {
              date: formatUiDate(expiresAt, dateTimeFormat),
            })}
          </p>
        ) : null}
      </TableCell>
      <TableActionsCell className="align-top text-right max-md:w-auto max-md:p-0 max-md:ps-3 md:pe-4">
        <div className="flex flex-wrap justify-end gap-2">
          {opens && onOpen ? (
            <Button
              id={selectorId(id, "open")}
              type="button"
              variant={opens === "CONTINUE" ? "primary" : "outline"}
              size="sm"
              disabled={cancelling}
              onClick={onOpen}
            >
              {opens === "CONTINUE"
                ? t("optical.drive.continueImport")
                : t("optical.action.view")}
            </Button>
          ) : null}
          {onCancel ? (
            <Button
              id={selectorId(id, "cancel")}
              type="button"
              variant="outline"
              size="sm"
              className="border-[var(--scry-danger-border)] text-[var(--scry-danger-text)] hover:bg-[var(--scry-danger-bg)] hover:text-[var(--scry-danger-text)]"
              disabled={busy || cancelling}
              onClick={onCancel}
            >
              {t("uiAttr.Cancel_import")}
            </Button>
          ) : null}
          {onEject ? (
            <Button
              id={selectorId(id, "eject")}
              type="button"
              variant="outline"
              size="sm"
              disabled={busy || cancelling}
              onClick={onEject}
            >
              {t("optical.drive.eject")}
            </Button>
          ) : null}
        </div>
      </TableActionsCell>
    </TableRow>
  );
}
