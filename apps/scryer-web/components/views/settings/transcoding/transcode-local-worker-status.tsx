import { useCallback, useState } from "react";
import { RefreshCw } from "lucide-react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { STATUS_TONE_CLASS } from "@/components/views/settings/transcoding/transcode-section-card";
import { TranscodeManagedWorkerInstall } from "@/components/views/settings/transcoding/transcode-managed-worker-install";
import { TranscodeWorkerCapabilitiesDialog } from "@/components/views/settings/transcoding/transcode-worker-capabilities-dialog";
import {
  TranscodeWorkerDetail,
  transcodeWorkerStatus,
} from "@/components/views/settings/transcoding/transcode-worker-detail";
import { TranscodeWorkerParkedJobsDialog } from "@/components/views/settings/transcoding/transcode-worker-parked-jobs-dialog";
import {
  TranscodeWorkerScheduleDialog,
  TranscodeWorkerScheduleStatus,
} from "@/components/views/settings/transcoding/transcode-worker-schedule-dialog";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  localTranscodeWorkerChangedSubscription,
  restartTranscodeLocalWorkerMutation,
  transcodeLocalWorkerQuery,
  type TranscodeLocalWorker,
  type TranscodeWorker,
} from "@/lib/graphql/transcoding";
import { useRefreshAt } from "@/lib/hooks/use-refresh-at";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  transcodeErrorMessage,
  transcodeLocalWorkerEndedCleanly,
  transcodeLocalWorkerExitMessage,
} from "@/lib/utils/transcode-error-message";

const ID = "settings-transcoding-local-worker";

/**
 * Scryer's own worker: the managed worker's installed release and install
 * state, then the worker detail every worker has. The detail is read again
 * when the server says it changed, while the tab is visible, and once on
 * return to the tab.
 */
export function TranscodeLocalWorkerStatus() {
  const t = useTranslate();
  const client = useClient();
  const dateTimeFormat = useUiDateTimeFormat();
  const [status, setStatus] = useState<TranscodeLocalWorker | null>(null);
  const setGlobalStatus = useGlobalStatus();
  const [dialog, setDialog] = useState<
    "capabilities" | "parked" | "schedule" | "restart" | null
  >(null);
  const [restarting, setRestarting] = useState(false);

  const refresh = useCallback(async () => {
    const { data } = await client
      .query<{ transcodeLocalWorker?: TranscodeLocalWorker | null }>(
        transcodeLocalWorkerQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (data?.transcodeLocalWorker) setStatus(data.transcodeLocalWorker);
  }, [client]);

  useRefreshOnChange({
    subscription: localTranscodeWorkerChangedSubscription,
    requestKey: "localTranscodeWorkerChanged.settings",
    refresh,
  });

  // Its schedule opens or closes without anything ringing.
  useRefreshAt(status?.schedule.changesAt ?? null, refresh);

  const restart = async () => {
    setRestarting(true);
    try {
      const { data, error } = await client
        .mutation<{
          restartTranscodeLocalWorker?: TranscodeLocalWorker | null;
        }>(restartTranscodeLocalWorkerMutation, {})
        .toPromise();
      if (error) throw error;
      if (data?.restartTranscodeLocalWorker) {
        setStatus(data.restartTranscodeLocalWorker);
      }
      setGlobalStatus(t("transcoding.localWorker.restartStarted"), {
        level: "SUCCESS",
      });
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setRestarting(false);
      setDialog(null);
    }
  };

  if (!status) return <TranscodeManagedWorkerInstall />;
  const worker = status.worker;
  const connected = worker?.connected ?? false;
  // Once it has run or tried to, there is a worker to restart.
  const started = Boolean(
    worker || status.lastExitReason || status.restartingAt,
  );
  const state = worker
    ? transcodeWorkerStatus(worker, t)
    : { text: t("transcoding.localWorker.notStarted"), tone: "muted" as const };
  const replaceWorker = (next: TranscodeWorker) =>
    setStatus((current) => (current ? { ...current, worker: next } : current));

  return (
    <>
      <TranscodeManagedWorkerInstall />
      <div id={ID} className="space-y-3 pb-4">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <p className="text-sm font-medium text-foreground">
              {t("transcoding.localWorker.heading")}
            </p>
            <div className="flex flex-wrap gap-2">
              <Button
                id={`${ID}-schedule`}
                type="button"
                variant="outline"
                size="sm"
                onClick={() => setDialog("schedule")}
              >
                {t("transcoding.settings.schedule")}
              </Button>
              {started ? (
                <Button
                  id={`${ID}-restart`}
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={restarting}
                  onClick={() =>
                    worker?.busy ? setDialog("restart") : void restart()
                  }
                >
                  {restarting ? (
                    <LoadingMark className="h-4 w-4" />
                  ) : (
                    <RefreshCw className="h-4 w-4" />
                  )}
                  {t("transcoding.localWorker.restart")}
                </Button>
              ) : null}
            </div>
          </div>
          <p
            id={`${ID}-status`}
            className={cn(
              "text-sm",
              state.tone && STATUS_TONE_CLASS[state.tone],
            )}
          >
            {state.text}
          </p>
          <TranscodeWorkerScheduleStatus
            id={`${ID}-outside-schedule`}
            schedule={status.schedule}
          />
          {!connected && status.lastExitReason ? (
            <p
              id={`${ID}-exit`}
              data-code={status.lastExitReason}
              className={cn(
                "text-xs",
                transcodeLocalWorkerEndedCleanly(status.lastExitReason)
                  ? "text-muted-foreground"
                  : STATUS_TONE_CLASS.warn,
              )}
            >
              {transcodeLocalWorkerExitMessage(status.lastExitReason, t)}
            </p>
          ) : null}
          {!connected && status.restartingAt ? (
            <p
              id={`${ID}-restarting`}
              className="text-xs text-muted-foreground"
            >
              {t("transcoding.localWorker.restartingAt", {
                time: formatUiDateTime(status.restartingAt, dateTimeFormat),
              })}
            </p>
          ) : null}
        </div>
        {worker ? (
          <TranscodeWorkerDetail
            worker={worker}
            idPrefix={ID}
            t={t}
            lastExit={
              connected && status.lastExitReason
                ? transcodeLocalWorkerExitMessage(status.lastExitReason, t)
                : null
            }
            actions={
              <>
                {worker.status === "SEEN" ? (
                  <Button
                    id={`${ID}-capabilities`}
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => setDialog("capabilities")}
                  >
                    {t("transcoding.workers.capabilities")}
                  </Button>
                ) : null}
                {worker.parkedJobCount > 0 ? (
                  <Button
                    id={`${ID}-parked`}
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => setDialog("parked")}
                  >
                    {t("transcoding.workers.parkedJobs")}
                  </Button>
                ) : null}
              </>
            }
          />
        ) : null}
        <ConfirmDialog
          open={dialog === "restart"}
          title={t("transcoding.localWorker.restartConfirmTitle")}
          description={t("transcoding.localWorker.restartConfirm")}
          confirmLabel={t("transcoding.localWorker.restart")}
          cancelLabel={t("label.cancel")}
          contentId={`${ID}-restart-confirm`}
          confirmButtonId={`${ID}-restart-confirm-button`}
          isBusy={restarting}
          onConfirm={restart}
          onCancel={() => setDialog(null)}
        />
        {dialog === "schedule" ? (
          <TranscodeWorkerScheduleDialog
            workerName={worker?.name ?? t("transcoding.localWorker.heading")}
            schedule={status.schedule}
            canManage
            onSaved={(schedule) =>
              setStatus((current) =>
                current ? { ...current, schedule } : current,
              )
            }
            onClose={() => setDialog(null)}
          />
        ) : null}
        {worker && dialog === "capabilities" ? (
          <TranscodeWorkerCapabilitiesDialog
            worker={worker}
            onClose={() => setDialog(null)}
          />
        ) : null}
        {worker && dialog === "parked" ? (
          <TranscodeWorkerParkedJobsDialog
            worker={worker}
            canManage
            onWorkerChange={replaceWorker}
            onClose={() => setDialog(null)}
          />
        ) : null}
      </div>
    </>
  );
}
