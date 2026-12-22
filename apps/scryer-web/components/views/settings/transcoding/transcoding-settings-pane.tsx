import { useCallback, useEffect, useRef, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  STATUS_TONE_CLASS,
  SwitchRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { TranscodeWindowsEditor } from "@/components/views/settings/transcoding/transcode-windows-editor";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  transcodeSettingsQuery,
  updateTranscodeSettingsMutation,
  type TranscodeSettings,
  type TranscodeWindow,
} from "@/lib/graphql/transcoding";
import { useRefreshAt } from "@/lib/hooks/use-refresh-at";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import {
  sameWeekWindows,
  windowsAfterSave,
} from "@/lib/utils/transcode-schedule-week";

type SettingsResult = { transcodeSettings?: TranscodeSettings | null };
type UpdateResult = { updateTranscodeSettings?: TranscodeSettings | null };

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

  // The status is read again when it says it changes; an unsaved draft stays.
  const changesAt = settings?.changesAt ?? null;
  useRefreshAt(changesAt, async () => {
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
  });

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

      <TranscodeWindowsEditor
        idPrefix="settings-transcoding"
        windows={windows}
        onChange={setWindows}
        disabled={disabled}
        emptyText={t("transcoding.settings.noWindows")}
        emptyIsAnyTime
        actions={
          <div className="flex gap-2">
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
        }
      />
    </TranscodeSectionCard>
  );
}
