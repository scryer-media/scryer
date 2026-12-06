import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  releaseTranscodeWorkerParkedJobMutation,
  transcodeWorkerParkedJobsQuery,
  type TranscodeWorker,
  type TranscodeWorkerParkedJob,
} from "@/lib/graphql/transcoding";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  transcodeErrorMessage,
  transcodeParkedReasonMessage,
} from "@/lib/utils/transcode-error-message";

/** What a parked job transcodes, as people name it. */
function parkedJobName(
  subject: TranscodeWorkerParkedJob["subject"],
  t: ReturnType<typeof useTranslate>,
): string {
  if (!subject) return t("transcoding.workers.parkedJobGone");
  if (subject.seasonNumber === null || subject.episodeNumber === null) {
    return subject.titleName;
  }
  return `${subject.titleName} · ${t("calendar.seasonEpisode", {
    season: subject.seasonNumber,
    episode: subject.episodeNumber,
  })}`;
}

/** Parked jobs read per page. */
const PAGE_SIZE = 50;

type ParkedJobsResult = {
  transcodeWorkerParkedJobs?: TranscodeWorkerParkedJob[] | null;
};

/**
 * The jobs one worker parked, read a page at a time when the dialog opens,
 * each with a button to release it.
 */
export function TranscodeWorkerParkedJobsDialog({
  worker,
  canManage,
  onWorkerChange,
  onClose,
}: {
  worker: TranscodeWorker;
  canManage: boolean;
  onWorkerChange: (worker: TranscodeWorker) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [jobs, setJobs] = useState<TranscodeWorkerParkedJob[]>([]);
  const [loading, setLoading] = useState(true);
  const [hasMore, setHasMore] = useState(false);
  const [busy, setBusy] = useState(false);
  const [releasing, setReleasing] = useState<TranscodeWorkerParkedJob | null>(
    null,
  );
  const workerId = worker.id;

  const loadPage = useCallback(
    async (offset: number) => {
      setLoading(true);
      try {
        const { data, error } = await client
          .query<ParkedJobsResult>(
            transcodeWorkerParkedJobsQuery,
            { workerId, limit: PAGE_SIZE, offset },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        const page = data?.transcodeWorkerParkedJobs ?? [];
        setJobs((current) => {
          const known = new Set(current.map((job) => job.jobId));
          return [...current, ...page.filter((job) => !known.has(job.jobId))];
        });
        setHasMore(page.length === PAGE_SIZE);
      } catch (error) {
        setGlobalStatus(
          transcodeErrorMessage(error, t, t("status.failedToLoad")),
          { level: "ERROR" },
        );
      } finally {
        setLoading(false);
      }
    },
    [client, setGlobalStatus, t, workerId],
  );

  useEffect(() => {
    void loadPage(0);
  }, [loadPage]);

  const release = async () => {
    if (!releasing) return;
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<{
          releaseTranscodeWorkerParkedJob?: TranscodeWorker | null;
        }>(releaseTranscodeWorkerParkedJobMutation, {
          workerId,
          jobId: releasing.jobId,
        })
        .toPromise();
      if (error) throw error;
      const releasedId = releasing.jobId;
      setJobs((current) => current.filter((job) => job.jobId !== releasedId));
      if (data?.releaseTranscodeWorkerParkedJob) {
        onWorkerChange(data.releaseTranscodeWorkerParkedJob);
      }
      setReleasing(null);
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !busy) onClose();
      }}
    >
      <DialogContent
        id="settings-transcoding-parked-dialog"
        className="max-h-[85vh] overflow-y-auto sm:max-w-3xl"
      >
        <DialogHeader>
          <DialogTitle>
            {t("transcoding.workers.parkedTitle", { name: worker.name })}
          </DialogTitle>
          <DialogDescription>
            {t("transcoding.workers.parkedHelp")}
          </DialogDescription>
        </DialogHeader>

        {jobs.length === 0 && !loading ? (
          <p
            id="settings-transcoding-parked-empty"
            className="text-sm text-muted-foreground"
          >
            {t("transcoding.workers.parkedEmpty")}
          </p>
        ) : (
          <ul className="space-y-3">
            {jobs.map((job) => (
              <li
                key={job.jobId}
                id={selectorId("settings-transcoding-parked-job", job.jobId)}
                data-reason={job.reason}
                className="space-y-2 rounded-md border border-border p-3"
              >
                <div className="flex flex-wrap items-start justify-between gap-2">
                  <dl className="grid min-w-0 flex-1 gap-x-4 gap-y-1 text-sm sm:grid-cols-2">
                    <div className="min-w-0 sm:col-span-2">
                      <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
                        {t("transcoding.workers.parkedJob")}
                      </dt>
                      <dd className="break-words text-foreground">
                        {parkedJobName(job.subject, t)}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
                        {t("transcoding.workers.parkedRun")}
                      </dt>
                      <dd className="text-foreground">{job.run}</dd>
                    </div>
                    <div>
                      <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
                        {t("transcoding.workers.parkedReason")}
                      </dt>
                      <dd className="text-foreground">
                        {transcodeParkedReasonMessage(job.reason, t)}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
                        {t("transcoding.workers.parkedStrikes")}
                      </dt>
                      <dd className="text-foreground">{job.strikes}</dd>
                    </div>
                    <div>
                      <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
                        {t("transcoding.workers.parkedAt")}
                      </dt>
                      <dd className="text-foreground">
                        {formatUiDateTime(job.parkedAt, dateTimeFormat)}
                      </dd>
                    </div>
                  </dl>
                  <Button
                    id={selectorId(
                      "settings-transcoding-parked-job",
                      job.jobId,
                      "release",
                    )}
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={!canManage || busy}
                    onClick={() => setReleasing(job)}
                  >
                    {t("transcoding.workers.parkedRelease")}
                  </Button>
                </div>
                <pre className="max-h-48 overflow-auto whitespace-pre-wrap break-words rounded bg-muted p-2 font-mono text-xs text-foreground">
                  {job.error}
                </pre>
              </li>
            ))}
          </ul>
        )}

        {loading ? (
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </div>
        ) : null}

        <DialogFooter>
          {hasMore && !loading ? (
            <Button
              id="settings-transcoding-parked-load-more"
              type="button"
              variant="outline"
              onClick={() => void loadPage(jobs.length)}
            >
              {t("label.loadMore")}
            </Button>
          ) : null}
          <Button
            id="settings-transcoding-parked-done"
            type="button"
            disabled={busy}
            onClick={onClose}
          >
            {t("label.close")}
          </Button>
        </DialogFooter>

        <ConfirmDialog
          open={releasing !== null}
          title={t("transcoding.workers.parkedReleaseTitle")}
          description={t("transcoding.workers.parkedReleaseHelp", {
            name: worker.name,
          })}
          confirmLabel={t("transcoding.workers.parkedRelease")}
          cancelLabel={t("label.cancel")}
          confirmButtonVariant="default"
          contentId="settings-transcoding-parked-confirm"
          confirmButtonId="settings-transcoding-parked-confirm-button"
          isBusy={busy}
          onConfirm={release}
          onCancel={() => setReleasing(null)}
        />
      </DialogContent>
    </Dialog>
  );
}
