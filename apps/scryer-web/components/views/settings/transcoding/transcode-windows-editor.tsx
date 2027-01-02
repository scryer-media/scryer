import { Plus, CircleMinus } from "lucide-react";
import { useMemo, type ReactNode } from "react";
import { InfoHelp } from "@/components/common/info-help";
import { WeekdayToggles } from "@/components/common/script-schedule-editor";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { Input } from "@/components/ui/input";
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_FOOTER_CLASS,
  SECTION_TABLE_ROW_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { TranscodeWindow } from "@/lib/graphql/transcoding";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import { SCHEDULE_WEEKDAYS } from "@/lib/types/scripts";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  segmentPercent,
  transcodeWeekSegments,
} from "@/lib/utils/transcode-schedule-week";

/** The most windows a schedule holds; the server refuses more. */
const MAX_WINDOWS = 28;
/** The hours the week chart's axis marks. */
const AXIS_HOURS = [0, 6, 12, 18, 24] as const;

function axisLabel(hour: number, format: UiDateTimeFormat): string {
  // The axis ends at the close of the day, which a 24-hour clock writes 24:00.
  if (format === "ISO24H") return `${String(hour).padStart(2, "0")}:00`;
  const atHour = hour % 24;
  return new Intl.DateTimeFormat(
    typeof document === "undefined"
      ? undefined
      : document.documentElement.lang || undefined,
    { hour: "numeric" },
  ).format(new Date(2000, 0, 1, atHour));
}

/**
 * The week as seven short day rows over a 24-hour axis, with the hours the
 * windows cover filled. Where no windows means any time, a schedule
 * without them has every day filled. While the schedule is paused the fill is
 * grey. It only shows the schedule; the windows table below edits it.
 */
function WeekChart({
  id,
  windows,
  format,
  emptyIsAnyTime,
  paused,
}: {
  id: string;
  windows: readonly TranscodeWindow[];
  format: UiDateTimeFormat;
  emptyIsAnyTime: boolean;
  paused: boolean;
}) {
  const t = useTranslate();
  const week = useMemo(() => transcodeWeekSegments(windows), [windows]);
  const anyTime = emptyIsAnyTime && windows.length === 0;
  return (
    <div
      id={id}
      aria-hidden="true"
      className="space-y-1 border-b border-[var(--scry-border3)] px-4 py-2.5"
    >
      {SCHEDULE_WEEKDAYS.map((day) => (
        <div key={day} className="flex items-center gap-2">
          <span className="w-8 shrink-0 text-[10px] max-sm:text-[11px] leading-none text-muted-foreground">
            {t(`script.schedule.day.${day.toLowerCase()}`)}
          </span>
          <div className="relative h-[10px] min-w-0 flex-1 rounded-[3px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] bg-[linear-gradient(to_right,rgba(123,140,255,0.10)_1px,transparent_1px)] bg-[length:calc(100%/24)_100%]">
            {(anyTime ? [{ start: 0, end: 24 * 60 }] : week[day]).map(
              (segment) => {
                const { left, width } = segmentPercent(segment);
                return (
                  <span
                    key={segment.start}
                    className={cn(
                      "absolute inset-y-px rounded-[2px]",
                      paused
                        ? "bg-[var(--scry-muted3)] opacity-40"
                        : anyTime
                          ? "bg-[rgba(var(--scry-accent-rgb),0.55)]"
                          : "bg-primary",
                    )}
                    style={{ left: `${left}%`, width: `${width}%` }}
                  />
                );
              },
            )}
          </div>
        </div>
      ))}
      <div className="flex justify-between pl-10 text-[10px] max-sm:text-[11px] leading-none text-muted-foreground">
        {AXIS_HOURS.map((hour) => (
          <span key={hour}>{axisLabel(hour, format)}</span>
        ))}
      </div>
    </div>
  );
}

/**
 * The weekly windows of a transcoding schedule, the instance's or a worker's:
 * the week they cover, a row to edit each, and a button to add one. It holds
 * no state; the caller keeps the windows and saves them.
 */
export function TranscodeWindowsEditor({
  idPrefix,
  windows,
  onChange,
  disabled,
  emptyText,
  emptyIsAnyTime = false,
  paused = false,
  actions = null,
}: {
  idPrefix: string;
  windows: readonly TranscodeWindow[];
  onChange: (windows: TranscodeWindow[]) => void;
  disabled: boolean;
  /** Shown in place of the rows while there are none. */
  emptyText: string;
  /** Whether a schedule without windows allows any time. */
  emptyIsAnyTime?: boolean;
  /** Whether the schedule is paused, so that its hours do not count. */
  paused?: boolean;
  /** Shown beside the add button. */
  actions?: ReactNode;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const updateWindow = (index: number, patch: Partial<TranscodeWindow>) =>
    onChange(
      windows.map((window, at) =>
        at === index ? { ...window, ...patch } : window,
      ),
    );
  return (
    <>
      <WeekChart
        id={selectorId(idPrefix, "week")}
        windows={windows}
        format={dateTimeFormat}
        emptyIsAnyTime={emptyIsAnyTime}
        paused={paused}
      />

      <Table stacked id={selectorId(idPrefix, "windows")}>
        <TableHeader>
          <SectionTableHeadRow>
            <SectionTableHead className="h-9">
              {t("script.schedule.days")}
            </SectionTableHead>
            <SectionTableHead className="h-9 w-40">
              {t("transcoding.settings.windowStart")}
            </SectionTableHead>
            <SectionTableHead className="h-9 w-40">
              <span className="inline-flex items-center gap-1">
                {t("transcoding.settings.windowEnd")}
                <InfoHelp
                  text={t("transcoding.settings.windowHelp")}
                  ariaLabel={t("transcoding.settings.windowEnd")}
                />
              </span>
            </SectionTableHead>
            <SectionTableHead className="h-9 w-20 text-right">
              {t("label.actions")}
            </SectionTableHead>
          </SectionTableHeadRow>
        </TableHeader>
        <TableBody>
          {windows.length === 0 ? (
            <TableRow className={SECTION_TABLE_ROW_CLASS}>
              <TableCell
                id={selectorId(idPrefix, "no-windows")}
                colSpan={4}
                className="text-muted-foreground"
              >
                {emptyText}
              </TableCell>
            </TableRow>
          ) : (
            windows.map((window, index) => {
              const rowId = selectorId(idPrefix, "window", index);
              return (
                <TableRow
                  key={index}
                  id={rowId}
                  className={SECTION_TABLE_ROW_CLASS}
                >
                  <TableCell className="py-1.5">
                    <WeekdayToggles
                      idPrefix={rowId}
                      days={window.days}
                      disabled={disabled}
                      hideLabel
                      onChange={(days) => updateWindow(index, { days })}
                    />
                  </TableCell>
                  <TableCell
                    data-label={t("transcoding.settings.windowStart")}
                    className="py-1.5"
                  >
                    <Input
                      id={selectorId(rowId, "start")}
                      type="time"
                      className="h-8 w-32 max-sm:w-40 pointer-coarse:h-10 pointer-coarse:w-40"
                      aria-label={t("transcoding.settings.windowStartFor", {
                        number: index + 1,
                      })}
                      value={window.startLocal}
                      disabled={disabled}
                      onChange={(event) => {
                        if (event.target.value)
                          updateWindow(index, {
                            startLocal: event.target.value,
                          });
                      }}
                    />
                  </TableCell>
                  <TableCell
                    data-label={t("transcoding.settings.windowEnd")}
                    className="py-1.5"
                  >
                    <Input
                      id={selectorId(rowId, "end")}
                      type="time"
                      className="h-8 w-32 max-sm:w-40 pointer-coarse:h-10 pointer-coarse:w-40"
                      aria-label={t("transcoding.settings.windowEndFor", {
                        number: index + 1,
                      })}
                      value={window.endLocal}
                      disabled={disabled}
                      onChange={(event) => {
                        if (event.target.value)
                          updateWindow(index, { endLocal: event.target.value });
                      }}
                    />
                  </TableCell>
                  <TableCell className="py-1.5 text-right">
                    <div className="flex justify-end">
                      <IconButton
                        id={selectorId(rowId, "remove")}
                        tone="delete"
                        label={t("transcoding.settings.removeWindow")}
                        disabled={disabled}
                        onClick={() =>
                          onChange(windows.filter((_, at) => at !== index))
                        }
                      >
                        <CircleMinus className="h-4 w-4" />
                      </IconButton>
                    </div>
                  </TableCell>
                </TableRow>
              );
            })
          )}
        </TableBody>
      </Table>

      <div
        className={cn(
          SECTION_FOOTER_CLASS,
          "flex flex-wrap items-center justify-between gap-2 py-2.5",
        )}
      >
        <Button
          id={selectorId(idPrefix, "add-window")}
          type="button"
          variant="outline"
          size="sm"
          disabled={disabled || windows.length >= MAX_WINDOWS}
          onClick={() =>
            onChange([
              ...windows,
              {
                days: [...SCHEDULE_WEEKDAYS],
                startLocal: "01:00",
                endLocal: "07:00",
              },
            ])
          }
        >
          <Plus className="h-4 w-4" />
          {t("transcoding.settings.addWindow")}
        </Button>
        {actions}
      </div>
    </>
  );
}
