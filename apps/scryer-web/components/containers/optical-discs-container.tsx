import { Disc3 } from "lucide-react";
import { useCallback, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  STATUS_TONE_CLASS,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  inspectOpticalDiscMutation,
  opticalDrivesQuery,
  type OpticalDrive,
} from "@/lib/graphql/optical";
import { transcodeWorkersChangedSubscription } from "@/lib/graphql/transcoding";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  groupOpticalDrivesByWorker,
  OPTICAL_DISC_FORMAT_KEYS,
  OPTICAL_DRIVE_STATE_KEYS,
  opticalDriveCanInspect,
  opticalDriveTone,
} from "@/lib/utils/optical-drives";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";

type DrivesResult = { opticalDrives?: OpticalDrive[] | null };

/**
 * Activity → Optical discs: the drives on connected workers, grouped by
 * worker, with Inspect on a drive that holds a disc ready to read.
 */
export function OpticalDiscsContainer() {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [drives, setDrives] = useState<OpticalDrive[] | null>(null);
  /** The drive whose disc is being inspected, by id. */
  const [inspecting, setInspecting] = useState<string | null>(null);
  const shown = useRef(false);

  const load = useCallback(async () => {
    try {
      const { data, error } = await client
        .query<DrivesResult>(
          opticalDrivesQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      setDrives(data?.opticalDrives ?? []);
      shown.current = true;
    } catch (error) {
      // The drives on screen stay, and the next check-in reads them again.
      if (shown.current) return;
      setDrives([]);
      setGlobalStatus(opticalErrorMessage(error, t, t("status.failedToLoad")), {
        level: "ERROR",
      });
    }
  }, [client, setGlobalStatus, t]);

  // Drives arrive with each worker check-in, which rings this change.
  useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: "transcodeWorkersChanged.opticalDrives",
    refresh: load,
  });

  const groups = useMemo(
    () => (drives ? groupOpticalDrivesByWorker(drives) : []),
    [drives],
  );

  const inspect = async (drive: OpticalDrive) => {
    setInspecting(drive.id);
    try {
      const { error } = await client
        .mutation(inspectOpticalDiscMutation, { driveId: drive.id })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("optical.inspected"), { level: "SUCCESS" });
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setInspecting(null);
    }
  };

  if (drives === null) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  if (groups.length === 0) {
    return (
      <div
        id="optical-discs-empty"
        className="flex flex-col items-center gap-2 py-12 text-center text-sm text-muted-foreground"
      >
        <Disc3 className="h-8 w-8" aria-hidden="true" />
        <p>{t("optical.noDrives")}</p>
        <p>{t("optical.noDrivesHelp")}</p>
      </div>
    );
  }

  return (
    <div id="optical-discs" className="space-y-4 text-sm">
      {groups.map((group, groupIndex) => {
        const groupId = selectorId("optical-worker", String(groupIndex));
        return (
          <TranscodeSectionCard
            key={group.workerId}
            id={groupId}
            title={group.workerName}
          >
            <ul className="divide-y divide-[var(--scry-border3)]">
              {group.drives.map((drive, driveIndex) => {
                const rowId = selectorId(groupId, "drive", String(driveIndex));
                const tone = opticalDriveTone(drive.state);
                const formats = drive.formats
                  .filter((format) => format !== "UNKNOWN")
                  .map((format) => t(OPTICAL_DISC_FORMAT_KEYS[format]))
                  .join(", ");
                const busy = inspecting === drive.id;
                return (
                  <li
                    key={drive.id}
                    id={rowId}
                    data-state={drive.state}
                    className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
                  >
                    <div className="min-w-0 space-y-0.5">
                      <div className="font-medium text-[var(--scry-ink2)]">
                        {drive.label ??
                          t("optical.driveNumber", {
                            number: driveIndex + 1,
                          })}
                      </div>
                      <div className="flex flex-wrap gap-x-2 text-xs">
                        <span
                          className={cn(tone ? STATUS_TONE_CLASS[tone] : null)}
                        >
                          {t(OPTICAL_DRIVE_STATE_KEYS[drive.state])}
                        </span>
                        {formats ? (
                          <span className="text-muted-foreground">
                            {formats}
                          </span>
                        ) : null}
                      </div>
                    </div>
                    {opticalDriveCanInspect(drive) ? (
                      <Button
                        id={selectorId(rowId, "inspect")}
                        type="button"
                        variant="outline"
                        size="sm"
                        disabled={inspecting !== null}
                        onClick={() => void inspect(drive)}
                      >
                        {busy ? <LoadingMark className="h-3.5 w-3.5" /> : null}
                        {busy ? t("optical.inspecting") : t("optical.inspect")}
                      </Button>
                    ) : null}
                  </li>
                );
              })}
            </ul>
          </TranscodeSectionCard>
        );
      })}
    </div>
  );
}
