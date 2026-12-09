import { useState } from "react";
import { useQuery } from "urql";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { Checkbox } from "@/components/ui/checkbox";
import { ActivityQueueSeedingProgress } from "@/components/views/activity/queue-row-presentation";
import { useTranslate } from "@/lib/context/translate-context";
import { PUBLIC_ERROR_REASON_KEYS } from "@/lib/graphql/public-error-reason-keys";
import { downloadRemovalOptionsQuery } from "@/lib/graphql/queries";
import type { DownloadQueueItem, DownloadRemovalOptions } from "@/lib/types";
import {
  seedingRemovalWarning,
  seedingRemovalWarningKey,
} from "@/lib/utils/seeding-progress";

type SeedingNoticeItem = Pick<
  DownloadQueueItem,
  | "seedingState"
  | "seedRatio"
  | "seedRatioGoal"
  | "seedTimeSeconds"
  | "seedTimeGoalSeconds"
  | "isPrivate"
  | "progressPercent"
  | "clientType"
>;

/**
 * The torrent's seed time, ratio and goal, with a warning when removing it now
 * stops seeding before its goal is met or while nobody can tell. Read from the
 * queue row the page already holds; renders nothing for usenet.
 */
export function DownloadSeedingRemovalNotice({
  queueItem,
}: {
  queueItem: SeedingNoticeItem;
}) {
  const t = useTranslate();
  const warning = seedingRemovalWarning(queueItem);
  return (
    <div className="space-y-1.5">
      <ActivityQueueSeedingProgress queueItem={queueItem} t={t} />
      {warning ? (
        <p
          role="alert"
          data-ui="download-removal-seeding-warning"
          data-seeding-warning={warning}
          className="rounded border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-2 py-1.5 text-xs text-[var(--scry-warning-text)]"
        >
          {t(seedingRemovalWarningKey(warning))}
        </p>
      ) : null}
    </div>
  );
}

type DownloadRemovalDialogProps = {
  item: DownloadQueueItem | null;
  itemKey: string | null;
  isBusy: boolean;
  contentId?: string;
  confirmButtonId?: string;
  cancelButtonId?: string;
  onConfirm: (removeData: boolean) => Promise<void> | void;
  onCancel: () => void;
};

/**
 * "Remove from downloader" for one download. The files stay unless the
 * operator ticks "Delete downloaded files"; the box starts as the download
 * client's "remove completed" setting says, and is disabled when the client
 * cannot delete the files or they are, or may be, library files.
 */
export function DownloadRemovalDialog({
  item,
  itemKey,
  ...props
}: DownloadRemovalDialogProps) {
  if (!item || !itemKey) {
    return null;
  }
  // Keyed so a choice made for one download never carries to the next.
  return <DownloadRemovalDialogContent key={itemKey} item={item} {...props} />;
}

function DownloadRemovalDialogContent({
  item,
  isBusy,
  contentId,
  confirmButtonId,
  cancelButtonId,
  onConfirm,
  onCancel,
}: Omit<DownloadRemovalDialogProps, "item" | "itemKey"> & {
  item: DownloadQueueItem;
}) {
  const t = useTranslate();
  const [{ data, fetching }] = useQuery<{
    downloadRemovalOptions: DownloadRemovalOptions;
  }>({
    query: downloadRemovalOptionsQuery,
    variables: {
      input: {
        clientId: item.clientId,
        clientType: item.clientType,
        downloadClientItemId: item.downloadClientItemId,
      },
    },
    requestPolicy: "network-only",
  });
  const [choice, setChoice] = useState<boolean | null>(null);
  const options = data?.downloadRemovalOptions ?? null;
  const available = options?.deleteFilesAvailable === true;
  const deleteFiles =
    available && (choice ?? options?.deleteFilesByDefault === true);
  const unavailableReason = options?.deleteFilesUnavailableReason ?? null;
  const unavailableKey = unavailableReason
    ? PUBLIC_ERROR_REASON_KEYS[unavailableReason]
    : undefined;

  return (
    <ConfirmDialog
      open
      contentId={contentId}
      confirmButtonId={confirmButtonId}
      cancelButtonId={cancelButtonId}
      title={t("queue.deleteConfirmTitle")}
      description={t("queue.deleteConfirmDescription")}
      confirmLabel={t("queue.removeFromDownloader")}
      cancelLabel={t("label.cancel")}
      isBusy={isBusy}
      confirmDisabled={fetching}
      onConfirm={() => onConfirm(deleteFiles)}
      onCancel={onCancel}
    >
      <div className="space-y-3 text-xs">
        <label className="flex items-center gap-2 text-sm">
          <Checkbox
            id="download-removal-delete-files"
            size="compact"
            checked={deleteFiles}
            disabled={!available || isBusy}
            onCheckedChange={(checked) => setChoice(checked === true)}
          />
          <span>{t("queue.removeDialog.deleteFiles")}</span>
        </label>
        {unavailableKey ? (
          <p
            data-ui="download-removal-delete-files-unavailable"
            data-reason={unavailableReason ?? undefined}
            className="text-muted-foreground"
          >
            {t(unavailableKey)}
          </p>
        ) : null}
        <p data-ui="download-removal-file-fate" data-delete-files={deleteFiles}>
          {t(
            deleteFiles
              ? "queue.removeDialog.filesDeleted"
              : "queue.removeDialog.filesKept",
          )}
        </p>
        <DownloadSeedingRemovalNotice queueItem={item} />
      </div>
    </ConfirmDialog>
  );
}

type MarkFailedConfirmDialogProps = {
  request: { item: DownloadQueueItem; skipReacquire: boolean } | null;
  isBusy: boolean;
  onConfirm: () => Promise<void> | void;
  onCancel: () => void;
};

/**
 * Confirmation for "Blocklist and Delete Data" and "Blocklist, Delete Data and
 * Search Again" on a torrent that still owes seeding. Rows with nothing to warn
 * about act at once and never open it.
 */
export function MarkFailedSeedingConfirmDialog({
  request,
  isBusy,
  onConfirm,
  onCancel,
}: MarkFailedConfirmDialogProps) {
  const t = useTranslate();
  if (!request) {
    return null;
  }
  const label = t(
    request.skipReacquire
      ? "queue.markFailedOnly"
      : "queue.markFailedSearchAgain",
  );
  return (
    <ConfirmDialog
      open
      contentId="mark-failed-seeding-dialog"
      confirmButtonId="mark-failed-seeding-confirm"
      cancelButtonId="mark-failed-seeding-cancel"
      title={label}
      description={t("queue.markFailedConfirmDescription")}
      confirmLabel={label}
      cancelLabel={t("label.cancel")}
      isBusy={isBusy}
      onConfirm={onConfirm}
      onCancel={onCancel}
    >
      <DownloadSeedingRemovalNotice queueItem={request.item} />
    </ConfirmDialog>
  );
}
