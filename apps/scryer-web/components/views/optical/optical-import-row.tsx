import type { ReactNode } from "react";
import { ActivityProgressBar } from "@/components/views/activity-progress-bar";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { OpticalReadOutcomeDetails } from "@/components/views/optical/optical-read-failure";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { OpticalDiscFormat } from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import {
  getProgressBarColor,
  queueStateClasses,
} from "@/lib/utils/activity-utils";
import { formatUiDate } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { OPTICAL_DISC_FORMAT_KEYS } from "@/lib/utils/optical-drives";
import type { OpticalReadOutcome } from "@/lib/utils/optical-read-outcome";
import {
  type OpticalImportAction,
  type OpticalImportPresentation,
  type OpticalReadProgress,
  type OpticalStatusTone,
  opticalAttentionMessage,
  opticalProgressPercent,
  opticalReadProgressLabel,
} from "@/lib/utils/optical-import-status";

/** The status chip classes, from the queue's own token classes. */
export const OPTICAL_STATUS_TONE_CLASS: Record<OpticalStatusTone, string> = {
  info: queueStateClasses.downloading,
  warning: queueStateClasses.queued,
  success: queueStateClasses.completed,
  danger: queueStateClasses.failed,
  accent: queueStateClasses.import_pending,
  neutral: "border-border bg-muted text-muted-foreground",
};

const ACTION_KEYS: Record<Exclude<OpticalImportAction, null>, string> = {
  VIEW: "optical.action.view",
  REVIEW: "optical.action.review",
  TRY_MAKEMKV: "optical.action.tryMakemkv",
  RETRY: "label.retry",
};

/** An import's status as a chip. */
export function OpticalStatusChip({
  presentation,
}: {
  presentation: OpticalImportPresentation;
}) {
  const t = useTranslate();
  return (
    <span
      data-status={presentation.status}
      className={cn(
        "inline-flex w-fit items-center rounded-md border px-2 py-0.5 text-xs font-medium whitespace-nowrap",
        OPTICAL_STATUS_TONE_CLASS[presentation.tone],
      )}
    >
      {t(presentation.labelKey)}
    </span>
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
      colorClass={getProgressBarColor("downloading")}
      compact
      indeterminate={progress.fraction === null}
    />
  );
}

/** The disc imports table: the frame its rows go in, scrolling when narrow. */
export function OpticalImportsTable({
  id,
  children,
}: {
  id: string;
  children: ReactNode;
}) {
  const t = useTranslate();
  return (
    <Table id={id} className="min-w-[44rem]">
      <TableHeader>
        <TableRow>
          <TableHead>{t("optical.import.disc")}</TableHead>
          <TableHead>{t("label.title")}</TableHead>
          <TableHead>{t("label.status")}</TableHead>
          <TableActionsHead>{t("label.actions")}</TableActionsHead>
        </TableRow>
      </TableHeader>
      <TableBody>{children}</TableBody>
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
  progress,
  discRelease = null,
  outcome = null,
  expiresAt,
  busy = false,
  onAction,
}: {
  id: string;
  discLabel: string | null;
  discFormat: OpticalDiscFormat | null;
  /** The library title the disc is read for, once one is chosen. */
  libraryTitle: string | null;
  /** Whether a library title is chosen, when its name is not at hand. */
  titleChosen?: boolean;
  presentation: OpticalImportPresentation;
  progress: OpticalReadProgress | null;
  /** What to say of the disc once its read ended; null while it is needed. */
  discRelease?: string | null;
  /** How a read that did not end well ended. */
  outcome?: OpticalReadOutcome | null;
  /** When an idle copy of the disc lapses. */
  expiresAt: string | null;
  busy?: boolean;
  onAction?: (action: Exclude<OpticalImportAction, null>) => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const attention = opticalAttentionMessage(presentation.attentionCode, t);
  const closed =
    presentation.status === "completed" ||
    presentation.status === "cancelled" ||
    presentation.status === "expired";
  const { action } = presentation;
  return (
    <TableRow id={id} data-status={presentation.status}>
      <TableCell className="align-top">
        <div className="font-medium text-[var(--scry-ink2)]">
          {discLabel ?? t("optical.import.unlabelled")}
        </div>
        {discFormat && discFormat !== "UNKNOWN" ? (
          <div className="text-xs text-muted-foreground">
            {t(OPTICAL_DISC_FORMAT_KEYS[discFormat])}
          </div>
        ) : null}
      </TableCell>
      <TableCell className="align-top">
        {libraryTitle ??
          (titleChosen ? null : (
            <span className="text-muted-foreground">
              {t("optical.import.noTitle")}
            </span>
          ))}
      </TableCell>
      <TableCell className="space-y-1 align-top">
        <OpticalStatusChip presentation={presentation} />
        {progress ? (
          <div className="max-w-xs">
            <OpticalReadProgressBar progress={progress} />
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
      <TableActionsCell className="align-top">
        {action && onAction ? (
          <Button
            id={selectorId(id, "action")}
            type="button"
            variant={action === "VIEW" ? "outline" : "primary"}
            size="sm"
            disabled={busy}
            onClick={() => onAction(action)}
          >
            {t(ACTION_KEYS[action])}
          </Button>
        ) : null}
      </TableActionsCell>
    </TableRow>
  );
}
