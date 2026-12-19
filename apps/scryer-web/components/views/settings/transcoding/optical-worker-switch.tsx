import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import {
  OpticalReaderLine,
  type OpticalReaderStatus,
} from "@/components/views/optical/optical-drive-row";
import { STATUS_TONE_CLASS } from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalWorkerQuery,
  setOpticalWorkerEnabledMutation,
  type OpticalWorker,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";

/** The readers a worker reports, as the reader line shows them. */
function readerStatuses(worker: OpticalWorker): OpticalReaderStatus[] {
  return worker.readers.map((reader) => ({
    kind: reader.kind,
    missing:
      reader.missing === "NONE" || reader.missing === "UNKNOWN"
        ? null
        : reader.missing,
  }));
}

/**
 * A worker's disc reading on its detail: Scryer's switch for it, the same
 * for every worker, and the readers it reports. Read when the detail opens
 * and again when `revision` changes.
 */
export function OpticalWorkerSwitch({
  workerId,
  idPrefix,
  canManage,
  revision,
}: {
  workerId: string;
  idPrefix: string;
  canManage: boolean;
  revision: number;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [worker, setWorker] = useState<OpticalWorker | null>(null);
  const [saving, setSaving] = useState(false);

  const load = useCallback(async () => {
    const { data, error } = await client
      .query<{ opticalWorker?: OpticalWorker | null }>(
        opticalWorkerQuery,
        { workerId },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    // A failed read keeps what is on screen; the next change reads again.
    if (!error) setWorker(data?.opticalWorker ?? null);
  }, [client, workerId]);

  useEffect(() => {
    void load();
  }, [load, revision]);

  // Nothing to switch on a worker that does not read discs at all.
  if (!worker || worker.reading === "NOT_UNDERSTOOD") return null;

  // The worker itself was started without disc reading.
  const switchId = selectorId(idPrefix, "optical-read-discs");
  const startedWithout = worker.reading === "OFF";
  const change = async (enabled: boolean) => {
    setSaving(true);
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
      setSaving(false);
    }
  };

  return (
    <div id={selectorId(idPrefix, "optical")} className="space-y-1">
      <div className="flex items-center gap-2">
        <SettingsToggleSwitch
          id={switchId}
          checked={worker.enabled}
          disabled={!canManage || saving || startedWithout}
          onChange={(on) => void change(on)}
        />
        <label htmlFor={switchId} className="text-sm">
          {t("optical.workers.readDiscs")}
        </label>
      </div>
      {startedWithout ? (
        <p className={cn("text-xs", STATUS_TONE_CLASS.warn)}>
          {t("optical.workers.startedWithout")}
        </p>
      ) : (
        <OpticalReaderLine readers={readerStatuses(worker)} />
      )}
    </div>
  );
}
