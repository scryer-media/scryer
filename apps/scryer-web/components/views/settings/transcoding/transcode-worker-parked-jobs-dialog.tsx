import { Fragment, useCallback, useEffect, useState } from "react";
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
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_FRAME_CLASS,
  SECTION_TABLE_DETAIL_ROW_CLASS,
  SECTION_TABLE_ROW_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useItemMenu } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  releaseTranscodeWorkerParkedJobMutation,
  transcodeWorkerParkedJobsQuery,
  type TranscodeWorker,
  type TranscodeWorkerParkedJob,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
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

const parkedJobId = (job: TranscodeWorkerParkedJob) => job.jobId;

/** Parked jobs read per page. */
const PAGE_SIZE = 50;
const PARKED_COLUMNS = 6;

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

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: jobs,
    recordId: parkedJobId,
    contents: (job) => ({
      name: parkedJobName(job.subject, t),
      entries: [
        {
          kind: "action",
          id: "release",
          label: t("transcoding.workers.parkedRelease"),
          disabled: !canManage || busy,
          onSelect: () => setReleasing(job),
        },
      ],
    }),
  });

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
        className="sm:max-h-[85dvh] sm:max-w-4xl"
      >
        <DialogHeader>
          <DialogTitle>
            {t("transcoding.workers.parkedTitle", { name: worker.name })}
          </DialogTitle>
          <DialogDescription>
            {t("transcoding.workers.parkedHelp")}
          </DialogDescription>
        </DialogHeader>

        <div className={SECTION_FRAME_CLASS}>
          <Table
            stacked
            id="settings-transcoding-parked-table"
            {...menuGesture}
          >
            <TableHeader>
              <SectionTableHeadRow>
                <SectionTableHead>
                  {t("transcoding.workers.parkedJob")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.workers.parkedRun")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.workers.parkedReason")}
                </SectionTableHead>
                <SectionTableHead className="text-right">
                  {t("transcoding.workers.parkedStrikes")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.workers.parkedAt")}
                </SectionTableHead>
                <SectionTableHead className="text-right">
                  {t("label.actions")}
                </SectionTableHead>
              </SectionTableHeadRow>
            </TableHeader>
            <TableBody>
              {jobs.length === 0 && !loading ? (
                <TableRow className={SECTION_TABLE_ROW_CLASS}>
                  <TableCell
                    id="settings-transcoding-parked-empty"
                    colSpan={PARKED_COLUMNS}
                    className="text-muted-foreground"
                  >
                    {t("transcoding.workers.parkedEmpty")}
                  </TableCell>
                </TableRow>
              ) : null}
              {jobs.map((job) => {
                const rowId = selectorId(
                  "settings-transcoding-parked-job",
                  job.jobId,
                );
                return (
                  <Fragment key={job.jobId}>
                    <TableRow
                      id={rowId}
                      data-reason={job.reason}
                      {...recordMenuItem(job.jobId)}
                      className={cn(
                        SECTION_TABLE_ROW_CLASS,
                        "border-b-0",
                        RECORD_MENU_CLASS,
                      )}
                    >
                      <TableCell className="whitespace-normal break-words font-medium text-[var(--scry-ink2)]">
                        {parkedJobName(job.subject, t)}
                      </TableCell>
                      <TableCell
                        data-label={t("transcoding.workers.parkedRun")}
                      >
                        {job.run}
                      </TableCell>
                      <TableCell
                        data-label={t("transcoding.workers.parkedReason")}
                        className="whitespace-normal"
                      >
                        {transcodeParkedReasonMessage(job.reason, t)}
                      </TableCell>
                      <TableCell
                        data-label={t("transcoding.workers.parkedStrikes")}
                        className="text-right tabular-nums"
                      >
                        {job.strikes}
                      </TableCell>
                      <TableCell data-label={t("transcoding.workers.parkedAt")}>
                        {formatUiDateTime(job.parkedAt, dateTimeFormat)}
                      </TableCell>
                      <TableCell className="text-right">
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
                      </TableCell>
                    </TableRow>
                    <TableRow className={SECTION_TABLE_DETAIL_ROW_CLASS}>
                      <TableCell colSpan={PARKED_COLUMNS} className="pt-0">
                        <pre
                          id={selectorId(
                            "settings-transcoding-parked-job",
                            job.jobId,
                            "error",
                          )}
                          className="max-h-48 overflow-auto whitespace-pre-wrap break-words rounded-[8px] bg-[var(--scry-inset)] p-3 font-mono text-xs text-[var(--scry-ink2)]"
                        >
                          {job.error}
                        </pre>
                      </TableCell>
                    </TableRow>
                  </Fragment>
                );
              })}
              {loading ? (
                <TableRow className={SECTION_TABLE_ROW_CLASS}>
                  <TableCell colSpan={PARKED_COLUMNS}>
                    <span className="flex items-center gap-2 text-muted-foreground">
                      <LoadingMark className="h-4 w-4" />
                      {t("label.loading")}
                    </span>
                  </TableCell>
                </TableRow>
              ) : null}
            </TableBody>
          </Table>
        </div>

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
        {itemMenu.element}
      </DialogContent>
    </Dialog>
  );
}
