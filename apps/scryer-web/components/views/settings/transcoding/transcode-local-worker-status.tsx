import { useCallback, useState } from "react";
import { useClient } from "urql";
import { Button } from "@/components/ui/button";
import { STATUS_TONE_CLASS } from "@/components/views/settings/transcoding/transcode-section-card";
import { TranscodeManagedWorkerInstall } from "@/components/views/settings/transcoding/transcode-managed-worker-install";
import { TranscodeWorkerCapabilitiesDialog } from "@/components/views/settings/transcoding/transcode-worker-capabilities-dialog";
import {
  TranscodeWorkerDetail,
  transcodeWorkerStatus,
} from "@/components/views/settings/transcoding/transcode-worker-detail";
import { TranscodeWorkerParkedJobsDialog } from "@/components/views/settings/transcoding/transcode-worker-parked-jobs-dialog";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  localTranscodeWorkerChangedSubscription,
  transcodeLocalWorkerQuery,
  type TranscodeLocalWorker,
  type TranscodeWorker,
} from "@/lib/graphql/transcoding";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { transcodeLocalWorkerExitMessage } from "@/lib/utils/transcode-error-message";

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
  const [dialog, setDialog] = useState<"capabilities" | "parked" | null>(null);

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

  if (!status) return <TranscodeManagedWorkerInstall />;
  const worker = status.worker;
  const connected = worker?.connected ?? false;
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
          <p className="text-sm font-medium text-foreground">
            {t("transcoding.localWorker.heading")}
          </p>
          <p
            id={`${ID}-status`}
            className={cn(
              "text-sm",
              state.tone && STATUS_TONE_CLASS[state.tone],
            )}
          >
            {state.text}
          </p>
          {!connected && status.lastExitReason ? (
            <p
              id={`${ID}-exit`}
              data-code={status.lastExitReason}
              className={cn(
                "text-xs",
                status.lastExitReason === "TRANSCODE_LOCAL_WORKER_EXIT_ENDED"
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
