import { Plus, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { WeekdayToggles } from "@/components/common/script-schedule-editor";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  transcodeSettingsQuery,
  updateTranscodeSettingsMutation,
  type TranscodeSettings,
  type TranscodeWindow,
} from "@/lib/graphql/transcoding";
import { SCHEDULE_WEEKDAYS } from "@/lib/types/scripts";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";

/** The most windows a schedule holds; the server refuses more. */
const MAX_WINDOWS = 28;

type SettingsResult = { transcodeSettings?: TranscodeSettings | null };
type UpdateResult = { updateTranscodeSettings?: TranscodeSettings | null };

function sameWindows(a: TranscodeWindow[], b: TranscodeWindow[]): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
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
          setWindows(next.windows);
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
  const dirty = !sameWindows(windows, settings.windows);
  const changesAt = settings.changesAt
    ? formatUiDateTime(settings.changesAt, dateTimeFormat)
    : null;
  const status = settings.allowedNow
    ? changesAt
      ? t("transcoding.settings.allowedUntil", { time: changesAt })
      : t("transcoding.settings.allowedAlways")
    : settings.blockedBy === "PAUSED"
      ? t("transcoding.settings.blockedPaused")
      : changesAt
        ? t("transcoding.settings.blockedUntil", { time: changesAt })
        : t("transcoding.settings.blockedOutsideWindow");

  const updateWindow = (index: number, patch: Partial<TranscodeWindow>) =>
    setWindows((current) =>
      current.map((window, at) =>
        at === index ? { ...window, ...patch } : window,
      ),
    );

  return (
    <section
      id="settings-transcoding-settings"
      className="max-w-[760px] space-y-6"
    >
      <p
        id="settings-transcoding-status"
        className="text-sm text-foreground"
        role="status"
      >
        {status}
      </p>

      <div className="flex flex-col gap-3 border-b border-border pb-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="space-y-1">
          <Label htmlFor="settings-transcoding-paused-toggle">
            {t("transcoding.settings.paused")}
          </Label>
          <p className="max-w-[560px] text-xs text-muted-foreground">
            {t("transcoding.settings.pausedHelp")}
          </p>
        </div>
        <SettingsToggleSwitch
          id="settings-transcoding-paused-toggle"
          checked={settings.paused}
          disabled={disabled}
          onChange={(paused) => void save(paused, settings.windows)}
        />
      </div>

      <div className="space-y-3">
        <div className="space-y-1">
          <h2 className="text-sm font-semibold text-foreground">
            {t("transcoding.settings.schedule")}
          </h2>
          <p className="max-w-[560px] text-xs text-muted-foreground">
            {t("transcoding.settings.scheduleHelp")}
          </p>
        </div>
        {windows.length === 0 ? (
          <p
            id="settings-transcoding-no-windows"
            className="text-sm text-muted-foreground"
          >
            {t("transcoding.settings.noWindows")}
          </p>
        ) : (
          <ol className="space-y-3">
            {windows.map((window, index) => {
              const idPrefix = selectorId("settings-transcoding-window", index);
              return (
                <li
                  key={index}
                  id={idPrefix}
                  className="flex flex-wrap items-end gap-3 rounded-md border border-border p-3"
                >
                  <WeekdayToggles
                    idPrefix={idPrefix}
                    days={window.days}
                    disabled={disabled}
                    onChange={(days) => updateWindow(index, { days })}
                  />
                  <div className="w-32 space-y-1.5">
                    <Label htmlFor={selectorId(idPrefix, "start")}>
                      {t("transcoding.settings.windowStart")}
                    </Label>
                    <Input
                      id={selectorId(idPrefix, "start")}
                      type="time"
                      value={window.startLocal}
                      disabled={disabled}
                      onChange={(event) => {
                        if (event.target.value)
                          updateWindow(index, {
                            startLocal: event.target.value,
                          });
                      }}
                    />
                  </div>
                  <div className="w-32 space-y-1.5">
                    <Label htmlFor={selectorId(idPrefix, "end")}>
                      {t("transcoding.settings.windowEnd")}
                    </Label>
                    <Input
                      id={selectorId(idPrefix, "end")}
                      type="time"
                      value={window.endLocal}
                      disabled={disabled}
                      onChange={(event) => {
                        if (event.target.value)
                          updateWindow(index, { endLocal: event.target.value });
                      }}
                    />
                  </div>
                  <Button
                    id={selectorId(idPrefix, "remove")}
                    type="button"
                    variant="ghost"
                    size="sm"
                    disabled={disabled}
                    aria-label={t("transcoding.settings.removeWindow")}
                    onClick={() =>
                      setWindows((current) =>
                        current.filter((_, at) => at !== index),
                      )
                    }
                  >
                    <Trash2 className="h-4 w-4" />
                  </Button>
                </li>
              );
            })}
          </ol>
        )}
        <p className="max-w-[560px] text-xs text-muted-foreground">
          {t("transcoding.settings.windowHelp")}
        </p>
        <div className="flex flex-wrap gap-2">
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
          <Button
            id="settings-transcoding-save-schedule"
            type="button"
            size="sm"
            disabled={disabled || !dirty}
            onClick={() => void save(settings.paused, windows)}
          >
            {saving ? t("label.saving") : t("label.save")}
          </Button>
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
        </div>
      </div>
    </section>
  );
}
