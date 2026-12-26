import { useCallback, useState } from "react";
import { useClient } from "urql";
import { Button } from "@/components/ui/button";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { OpticalReaderLine } from "@/components/views/optical/optical-drive-row";
import {
  STATUS_TONE_CLASS,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalWorkersQuery,
  setOpticalWorkerEnabledMutation,
  type OpticalWorker,
} from "@/lib/graphql/optical";
import { transcodeWorkersChangedSubscription } from "@/lib/graphql/transcoding";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import {
  OPTICAL_KEY_UNUSED_KEY,
  OPTICAL_REGISTRATION_KEYS,
  opticalWorkerRows,
  type OpticalWorkerRow,
} from "@/lib/utils/optical-workers";

type WorkersResult = { opticalWorkers?: OpticalWorker[] | null };

/**
 * Settings → Transcoding → Optical discs → Disc reading: every worker that
 * reads discs, Scryer's own marked, each with Scryer's switch for it and
 * the readers it reports. Read in one request, and again whenever the
 * workers change.
 */
export function OpticalWorkersSection({
  id = "optical-workers",
  canManage,
  onEnterMakemkvKey,
}: {
  id?: string;
  canManage: boolean;
  /** Opens the field for the MakeMKV key kept in Scryer. */
  onEnterMakemkvKey: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [rows, setRows] = useState<OpticalWorkerRow[] | null>(null);
  const [saving, setSaving] = useState<string | null>(null);

  const load = useCallback(async () => {
    const { data, error } = await client
      .query<WorkersResult>(
        opticalWorkersQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    // A failed read keeps what is on screen; the next change reads again.
    if (error) return;
    setRows(opticalWorkerRows(data?.opticalWorkers ?? []));
  }, [client]);

  useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: "transcodeWorkersChanged.opticalWorkers",
    refresh: load,
  });

  const change = async (workerId: string, enabled: boolean) => {
    setSaving(workerId);
    try {
      const { error } = await client
        .mutation(setOpticalWorkerEnabledMutation, { workerId, enabled })
        .toPromise();
      if (error) throw error;
      await load();
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setSaving(null);
    }
  };

  return (
    <TranscodeSectionCard
      id={id}
      title={t("optical.workers.title")}
      help={t("optical.workers.help")}
    >
      {rows === null ? null : rows.length === 0 ? (
        <p
          id={selectorId(id, "empty")}
          className="px-4 py-3 text-sm text-muted-foreground"
        >
          {t("optical.workers.empty")}
        </p>
      ) : (
        <ul className="divide-y divide-[var(--scry-border3)]">
          {rows.map((row, index) => {
            const rowId = selectorId(id, "worker", index);
            const switchId = selectorId(rowId, "read-discs");
            return (
              <li
                key={row.workerId}
                id={rowId}
                className="flex flex-wrap items-start justify-between gap-3 px-4 py-3"
              >
                <div className="min-w-0 space-y-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-medium text-[var(--scry-ink2)]">
                      {row.name ?? t("optical.workers.unnamed")}
                    </span>
                    {row.builtIn ? (
                      <span
                        id={selectorId(rowId, "built-in")}
                        className="rounded-md border border-border bg-muted px-1.5 py-0.5 text-[11px] text-muted-foreground"
                      >
                        {t("optical.workers.builtIn")}
                      </span>
                    ) : null}
                  </div>
                  {row.startedWithout ? (
                    <p className={cn("text-xs", STATUS_TONE_CLASS.warn)}>
                      {t("optical.workers.startedWithout")}
                    </p>
                  ) : (
                    <>
                      {row.ffmpegUnsupported ? (
                        <p
                          id={selectorId(rowId, "ffmpeg-unsupported")}
                          className={cn("text-xs", STATUS_TONE_CLASS.warn)}
                        >
                          {t("optical.refusal.workerFfmpegUnsupported")}
                        </p>
                      ) : null}
                      <OpticalReaderLine readers={row.readers} />
                      {row.registration ? (
                        <p
                          id={selectorId(rowId, "registration")}
                          className="flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground"
                        >
                          {t(OPTICAL_REGISTRATION_KEYS[row.registration])}
                          {row.keyUnused ? (
                            <span id={selectorId(rowId, "key-unused")}>
                              {t(OPTICAL_KEY_UNUSED_KEY)}
                            </span>
                          ) : null}
                          {row.takesKey && canManage ? (
                            <Button
                              id={selectorId(rowId, "enter-key")}
                              type="button"
                              variant="link"
                              className="h-auto p-0 text-xs"
                              onClick={onEnterMakemkvKey}
                            >
                              {t("optical.registration.enter")}
                            </Button>
                          ) : null}
                        </p>
                      ) : null}
                    </>
                  )}
                </div>
                <div className="flex items-center gap-2">
                  <label htmlFor={switchId} className="text-sm">
                    {t("optical.workers.readDiscs")}
                  </label>
                  <SettingsToggleSwitch
                    id={switchId}
                    checked={row.enabled}
                    disabled={
                      !canManage || saving !== null || row.startedWithout
                    }
                    onChange={(on) => void change(row.workerId, on)}
                  />
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </TranscodeSectionCard>
  );
}
