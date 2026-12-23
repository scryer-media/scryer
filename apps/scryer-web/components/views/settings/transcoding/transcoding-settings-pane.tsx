import { Plus, CircleMinus } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import { InfoHelp } from "@/components/common/info-help";
import { LoadingMark } from "@/components/common/loading-mark";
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
  STATUS_TONE_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
  SwitchRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  transcodeSettingsQuery,
  updateTranscodeSettingsMutation,
  type TranscodeSettings,
  type TranscodeWindow,
} from "@/lib/graphql/transcoding";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import { SCHEDULE_WEEKDAYS } from "@/lib/types/scripts";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import {
  sameWeekWindows,
  segmentPercent,
  transcodeWeekSegments,
  windowsAfterSave,
} from "@/lib/utils/transcode-schedule-week";

/** The most windows a schedule holds; the server refuses more. */
const MAX_WINDOWS = 28;
/** The longest delay a browser timer holds, about 24.8 days. */
const MAX_TIMER_MS = 2_147_483_647;
/** How long after the status's change time to read it again. */
const STATUS_CHANGE_GRACE_MS = 1_000;
/** The hours the week chart's axis marks. */
const AXIS_HOURS = [0, 6, 12, 18, 24] as const;

type SettingsResult = { transcodeSettings?: TranscodeSettings | null };
type UpdateResult = { updateTranscodeSettings?: TranscodeSettings | null };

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
 * windows cover filled. With no windows, every day is lightly filled:
 * transcoding may run at any time. It only shows the schedule; the windows
 * table below edits it.
 */
function WeekChart({
  windows,
  format,
}: {
  windows: TranscodeWindow[];
  format: UiDateTimeFormat;
}) {
  const t = useTranslate();
  const week = useMemo(() => transcodeWeekSegments(windows), [windows]);
  const anyTime = windows.length === 0;
  return (
    <div
      id="settings-transcoding-week"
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
                      anyTime
                        ? "bg-[rgba(var(--scry-accent-rgb),0.14)]"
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
 * The pause switch and the weekly windows transcoding may run in. Pausing
 * saves at once; the windows save together.
 */
export function TranscodingSettingsPane({ canManage }: { canManage: boolean }) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [settings, setSettings] = useState<TranscodeSettings | null>(null);
  const [windows, setWindows] = useState<TranscodeWindow[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const { data, error } = await client
        .query<SettingsResult>(
          transcodeSettingsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const next = data?.transcodeSettings ?? null;
      setSettings(next);
      setWindows(next?.windows ?? []);
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToLoad")),
        {
          level: "ERROR",
        },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    void load();
  }, [load]);

  // The saved windows, for a status refresh to tell an unsaved draft apart.
  const savedWindowsRef = useRef<TranscodeWindow[]>([]);
  useEffect(() => {
    savedWindowsRef.current = settings?.windows ?? [];
  }, [settings]);

  // Read the status again once, when it says it changes. A hidden tab reads it
  // when it is shown again; nothing polls.
  const changesAt = settings?.changesAt ?? null;
  useEffect(() => {
    if (!changesAt) return;
    const at = Date.parse(changesAt);
    if (!Number.isFinite(at)) return;
    const delay = Math.max(0, at - Date.now()) + STATUS_CHANGE_GRACE_MS;
    if (delay > MAX_TIMER_MS) return;
    let due = false;
    const refresh = async () => {
      const { data, error } = await client
        .query<SettingsResult>(
          transcodeSettingsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const next = data?.transcodeSettings;
      if (error || !next) return;
      setSettings(next);
      setWindows((current) =>
        windowsAfterSave(current, savedWindowsRef.current, next.windows),
      );
    };
    const onDue = () => {
      if (document.hidden) {
        due = true;
        return;
      }
      void refresh();
    };
    const onVisible = () => {
      if (!due || document.hidden) return;
      due = false;
      void refresh();
    };
    const timer = window.setTimeout(onDue, delay);
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      window.clearTimeout(timer);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [changesAt, client]);

  const save = useCallback(
    async (paused: boolean, nextWindows: TranscodeWindow[]) => {
      setSaving(true);
      try {
        const { data, error } = await client
          .mutation<UpdateResult>(updateTranscodeSettingsMutation, {
            input: {
              paused,
              windows: nextWindows.map(({ days, startLocal, endLocal }) => ({
                days,
                startLocal,
                endLocal,
              })),
            },
          })
          .toPromise();
        if (error) throw error;
        const next = data?.updateTranscodeSettings ?? null;
        if (next) {
          setSettings(next);
          setWindows((current) =>
            windowsAfterSave(current, nextWindows, next.windows),
          );
        }
        setGlobalStatus(t("transcoding.settings.saved"), { level: "SUCCESS" });
      } catch (error) {
        setGlobalStatus(
          transcodeErrorMessage(error, t, t("status.failedToUpdate")),
          { level: "ERROR" },
        );
      } finally {
        setSaving(false);
      }
    },
    [client, setGlobalStatus, t],
  );

  if (loading || !settings) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  const disabled = !canManage || saving;
  const dirty = !sameWeekWindows(windows, settings.windows);
  const changesAtLabel = changesAt
    ? formatUiDateTime(changesAt, dateTimeFormat)
    : null;
  const status = settings.allowedNow
    ? changesAtLabel
      ? t("transcoding.settings.allowedUntil", { time: changesAtLabel })
      : t("transcoding.settings.allowedAlways")
    : settings.blockedBy === "PAUSED"
      ? t("transcoding.settings.blockedPaused")
      : changesAtLabel
        ? t("transcoding.settings.blockedUntil", { time: changesAtLabel })
        : t("transcoding.settings.blockedOutsideWindow");

  const updateWindow = (index: number, patch: Partial<TranscodeWindow>) =>
    setWindows((current) =>
      current.map((window, at) =>
        at === index ? { ...window, ...patch } : window,
      ),
    );

  return (
    <TranscodeSectionCard
      id="settings-transcoding-settings"
      title={t("transcoding.settings.schedule")}
      help={t("transcoding.settings.scheduleHelp")}
      aside={
        <p
          id="settings-transcoding-status"
          role="status"
          className={cn(
            "text-sm",
            settings.allowedNow ? STATUS_TONE_CLASS.ok : STATUS_TONE_CLASS.warn,
          )}
        >
          {status}
        </p>
      }
    >
      <SwitchRow
        id="settings-transcoding-paused-toggle"
        label={t("transcoding.settings.paused")}
        help={t("transcoding.settings.pausedHelp")}
        checked={settings.paused}
        disabled={disabled}
        onChange={(paused) => void save(paused, settings.windows)}
        first
        className="border-b border-[var(--scry-border3)] px-4 py-2.5"
      />

      <WeekChart windows={windows} format={dateTimeFormat} />

      <Table stacked id="settings-transcoding-windows">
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
                id="settings-transcoding-no-windows"
                colSpan={4}
                className="text-muted-foreground"
              >
                {t("transcoding.settings.noWindows")}
              </TableCell>
            </TableRow>
          ) : (
            windows.map((window, index) => {
              const idPrefix = selectorId("settings-transcoding-window", index);
              return (
                <TableRow
                  key={index}
                  id={idPrefix}
                  className={SECTION_TABLE_ROW_CLASS}
                >
                  <TableCell className="py-1.5">
                    <WeekdayToggles
                      idPrefix={idPrefix}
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
                      id={selectorId(idPrefix, "start")}
                      type="time"
                      className="h-8 pointer-coarse:h-10 w-32"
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
                      id={selectorId(idPrefix, "end")}
                      type="time"
                      className="h-8 pointer-coarse:h-10 w-32"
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
                        id={selectorId(idPrefix, "remove")}
                        tone="delete"
                        label={t("transcoding.settings.removeWindow")}
                        disabled={disabled}
                        onClick={() =>
                          setWindows((current) =>
                            current.filter((_, at) => at !== index),
                          )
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
          id="settings-transcoding-add-window"
          type="button"
          variant="outline"
          size="sm"
          disabled={disabled || windows.length >= MAX_WINDOWS}
          onClick={() =>
            setWindows((current) => [
              ...current,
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
        <div className="flex flex-wrap gap-2">
          {dirty ? (
            <Button
              id="settings-transcoding-reset-schedule"
              type="button"
              variant="ghost"
              size="sm"
              disabled={saving}
              onClick={() => setWindows(settings.windows)}
            >
              {t("label.cancel")}
            </Button>
          ) : null}
          <Button
            id="settings-transcoding-save-schedule"
            type="button"
            size="sm"
            disabled={disabled || !dirty}
            onClick={() => void save(settings.paused, windows)}
          >
            {saving ? t("label.saving") : t("label.save")}
          </Button>
        </div>
      </div>
    </TranscodeSectionCard>
  );
}
