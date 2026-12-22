import * as React from "react";
import { useClient } from "urql";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { DeletePreviewSummary } from "@/components/common/delete-preview-summary";
import { StopMonitoringField } from "@/components/common/stop-monitoring-field";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { deleteErrorMessage } from "@/lib/utils/delete-error-message";
import {
  deleteMediaFilesMutation,
  deleteMediaFilesPreviewQuery,
} from "@/lib/graphql/library-files";
import { deleteMediaFileMutation } from "@/lib/graphql/mutations";
import { deleteMediaFilePreviewQuery } from "@/lib/graphql/queries";
import { useDeletePreview } from "@/lib/hooks/use-delete-preview";
import { useTrackedJobRuns } from "@/lib/hooks/use-tracked-job-runs";
import {
  linkedFilmDeleteInput,
  mediaFileDisposalChoices,
  stopMonitoringInput,
  type DeletePreview,
  type LinkedFilmChoice,
  type MediaFileDisposal,
  type StopMonitoringDefault,
} from "@/lib/types/delete-preview";
import type { JobRun } from "@/lib/types/jobs";
import type {
  DeleteMediaFilesPreview,
  DeleteMediaFilesResult,
} from "@/lib/types/library-files";
import { normalizeJobRun } from "@/lib/utils/job-runs";
import {
  deleteExclusionReasonKey,
  excludedReasonKeys,
  splitDeletePreview,
  totalFileSize,
} from "@/lib/utils/library-files";
import {
  formatMediaFileSize,
  mediaFileBaseName,
} from "@/lib/utils/media-info-format";
import { deletedMediaFileIds } from "@/lib/utils/media-file-owners";

export type DeletableMediaFile = {
  id: string;
  filePath?: string | null;
};

/**
 * The confirmation every media-file delete shows: what goes, the typed
 * confirmation when the preview asks for one, and the choice between the
 * recycle bin and a permanent delete when the bin is on.
 */
function MediaFileDeletionDialog({
  open,
  title,
  description,
  recycleHint,
  busy,
  blocked = false,
  preview,
  previewLoading,
  previewError,
  typedConfirmation,
  onTypedConfirmationChange,
  linkedFilm,
  stopMonitoringDefault,
  stopMonitoring,
  onStopMonitoringChange,
  children,
  onConfirm,
  onCancel,
}: {
  open: boolean;
  title: string;
  description: string;
  recycleHint: string;
  busy: boolean;
  /** Nothing in the preview can be deleted. */
  blocked?: boolean;
  preview: DeletePreview | null;
  previewLoading: boolean;
  previewError: string | null;
  typedConfirmation: string;
  onTypedConfirmationChange: (value: string) => void;
  linkedFilm?: React.ComponentProps<typeof DeletePreviewSummary>["linkedFilm"];
  /** Null until a preview that can be confirmed has loaded. */
  stopMonitoringDefault: StopMonitoringDefault | null;
  stopMonitoring: boolean | null;
  onStopMonitoringChange: (choice: boolean) => void;
  /** Shown under the preview. */
  children?: React.ReactNode;
  onConfirm: (disposal: MediaFileDisposal) => Promise<void> | void;
  onCancel: () => void;
}) {
  const t = useTranslate();
  const confirmDisabled =
    blocked ||
    previewLoading ||
    Boolean(previewError) ||
    !preview ||
    (Boolean(preview.linkedFilm) && !linkedFilm?.choice) ||
    (preview.requiresTypedConfirmation &&
      typedConfirmation.trim() !== "DELETE");
  const choices = mediaFileDisposalChoices(preview);
  const secondaryDisposal = choices.secondary;

  return (
    <ConfirmDialog
      open={open}
      title={title}
      description={description}
      confirmLabel={t("label.delete")}
      cancelLabel={t("label.cancel")}
      confirmButtonVariant={
        choices.primary === "RECYCLE" ? "default" : "destructive"
      }
      contentId="media-file-delete-dialog"
      confirmButtonId="media-file-delete-confirm"
      cancelButtonId="media-file-delete-cancel"
      isBusy={busy}
      confirmDisabled={confirmDisabled}
      onConfirm={() => onConfirm(choices.primary)}
      onCancel={onCancel}
      secondaryAction={
        secondaryDisposal
          ? {
              id: "media-file-delete-permanently",
              label: t("mediaFile.deletePermanently"),
              variant: "destructive",
              onClick: () => onConfirm(secondaryDisposal),
            }
          : undefined
      }
    >
      {choices.primary === "RECYCLE" ? (
        <p className="mb-3 text-xs text-muted-foreground">{recycleHint}</p>
      ) : null}
      <DeletePreviewSummary
        preview={preview}
        loading={previewLoading}
        error={previewError}
        typedConfirmation={typedConfirmation}
        onTypedConfirmationChange={onTypedConfirmationChange}
        linkedFilm={linkedFilm}
      />
      {stopMonitoringDefault && !previewLoading ? (
        <div className="mt-3">
          <StopMonitoringField
            id="media-file-delete-stop-monitoring"
            settingsDefault={stopMonitoringDefault}
            choice={stopMonitoring}
            onChoiceChange={onStopMonitoringChange}
            disabled={busy}
          />
        </div>
      ) : null}
      {children}
    </ConfirmDialog>
  );
}

/**
 * Delete one media file from disk, confirmed against a preview. Both title
 * overviews use this, so the confirmation, the guard against deleting a file
 * twice, and the progress and outcome reports are the same on each. The file is
 * deleted by a job; the title is refreshed only once that job has finished.
 * With the recycle bin on, Delete moves the file to the bin and a second
 * button deletes it permanently; with it off, Delete is permanent.
 */
export function useMediaFileDeletion<
  TFile extends DeletableMediaFile,
  TContext,
>({
  captureContext,
  onQueued,
  onBeforeDelete,
  onFinished,
}: {
  /** Read whatever the finish handler needs before the file is gone. */
  captureContext: (file: TFile) => TContext;
  onQueued?: (file: TFile, context: TContext) => void;
  /** Runs just before the delete request is sent. */
  onBeforeDelete?: () => void;
  /** Refreshes the title once the deletion job has finished. */
  onFinished: (
    run: JobRun,
    file: TFile,
    context: TContext,
  ) => Promise<void> | void;
}): {
  deletingFileIds: ReadonlySet<string>;
  requestDelete: (file: TFile) => void;
  dialog: React.ReactNode;
} {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const trackJobRun = useTrackedJobRuns();
  const [target, setTarget] = React.useState<TFile | null>(null);
  const [typedConfirmation, setTypedConfirmation] = React.useState("");
  const [stopMonitoring, setStopMonitoring] = React.useState<boolean | null>(
    null,
  );
  const [linkedFilmChoice, setLinkedFilmChoice] =
    React.useState<LinkedFilmChoice | null>(null);
  const [loading, setLoading] = React.useState(false);
  const [deletingFileIds, setDeletingFileIds] = React.useState<
    ReadonlySet<string>
  >(() => new Set());
  const previewVariables = React.useMemo(
    () => (target ? { fileId: target.id } : null),
    [target],
  );
  const {
    preview,
    loading: previewLoading,
    error: previewError,
  } = useDeletePreview(
    deleteMediaFilePreviewQuery,
    "deleteMediaFilePreview",
    previewVariables,
    target !== null,
  );
  const handlersRef = React.useRef({
    captureContext,
    onQueued,
    onBeforeDelete,
    onFinished,
  });
  React.useEffect(() => {
    handlersRef.current = {
      captureContext,
      onQueued,
      onBeforeDelete,
      onFinished,
    };
  });

  const requestDelete = React.useCallback(
    (file: TFile) => {
      if (deletingFileIds.has(file.id)) {
        return;
      }
      setTarget(file);
      setTypedConfirmation("");
      setLinkedFilmChoice(null);
      setStopMonitoring(null);
    },
    [deletingFileIds],
  );

  const cancel = React.useCallback(() => {
    if (loading) {
      return;
    }
    setTarget(null);
    setTypedConfirmation("");
  }, [loading]);

  const confirm = React.useCallback(
    async (disposal: MediaFileDisposal) => {
      if (!target || !preview) {
        return;
      }
      const file = target;
      const context = handlersRef.current.captureContext(file);
      setLoading(true);
      try {
        handlersRef.current.onBeforeDelete?.();
        const { data, error } = await client
          .mutation<{ deleteMediaFile?: { jobRun?: unknown } }>(
            deleteMediaFileMutation,
            {
              input: {
                fileId: file.id,
                deleteFromDisk: true,
                previewFingerprint: preview.fingerprint,
                typedConfirmation: typedConfirmation.trim() || undefined,
                disposal,
                ...stopMonitoringInput(stopMonitoring),
                ...linkedFilmDeleteInput(
                  preview.linkedFilm,
                  linkedFilmChoice,
                  "file",
                ),
              },
            },
          )
          .toPromise();
        if (error) {
          throw error;
        }
        const run = normalizeJobRun(data?.deleteMediaFile?.jobRun);
        if (!run) {
          throw new Error(t("status.apiError"));
        }
        setDeletingFileIds((current) => new Set(current).add(file.id));
        handlersRef.current.onQueued?.(file, context);
        trackJobRun(run, (terminalRun) => {
          setDeletingFileIds((current) => {
            const next = new Set(current);
            next.delete(file.id);
            return next;
          });
          void Promise.resolve()
            .then(() =>
              handlersRef.current.onFinished(terminalRun, file, context),
            )
            .catch((refreshError: unknown) => {
              console.error(
                "[media-file-deletion] refresh after deletion failed:",
                refreshError,
              );
            })
            .finally(() => {
              setGlobalStatus(
                terminalRun.status === "COMPLETED"
                  ? t("status.mediaFileDeleted")
                  : (terminalRun.errorText ??
                      terminalRun.summaryText ??
                      t("status.apiError")),
                {
                  level:
                    terminalRun.status === "COMPLETED" ? "SUCCESS" : "ERROR",
                },
              );
            });
        });
        setGlobalStatus(t("status.mediaFileDeleteQueued"), {
          level: "SUCCESS",
        });
        setTarget(null);
        setTypedConfirmation("");
      } catch (error: unknown) {
        setGlobalStatus(deleteErrorMessage(error, t, t("status.apiError")), {
          level: "ERROR",
        });
      } finally {
        setLoading(false);
      }
    },
    [
      client,
      linkedFilmChoice,
      preview,
      setGlobalStatus,
      stopMonitoring,
      t,
      target,
      trackJobRun,
      typedConfirmation,
    ],
  );

  const dialog = (
    <MediaFileDeletionDialog
      open={target !== null}
      title={t("mediaFile.delete")}
      description={target?.filePath ?? t("mediaFile.delete")}
      recycleHint={t("mediaFile.deleteRecycleHint")}
      busy={loading}
      preview={preview}
      previewLoading={previewLoading}
      previewError={previewError}
      typedConfirmation={typedConfirmation}
      onTypedConfirmationChange={setTypedConfirmation}
      linkedFilm={{
        target: "file",
        choice: linkedFilmChoice,
        onChoiceChange: setLinkedFilmChoice,
      }}
      stopMonitoringDefault={preview?.stopMonitoringDefault ?? null}
      stopMonitoring={stopMonitoring}
      onStopMonitoringChange={setStopMonitoring}
      onConfirm={confirm}
      onCancel={cancel}
    />
  );

  return { deletingFileIds, requestDelete, dialog };
}

const selectMediaFilesPreview = (
  payload: DeleteMediaFilesPreview,
): DeletePreview => payload.preview;

/**
 * Delete several media files from disk as one job, confirmed against one
 * combined preview in the dialog a single file uses. Files the preview leaves
 * out are named with their reason and are not part of the delete.
 */
export function useMediaFilesDeletion<
  TFile extends { id: string; filePath: string; sizeBytes: number },
>({
  onQueued,
  onFinished,
}: {
  onQueued?: () => void;
  /** Refreshes the list once the deletion job has finished. */
  onFinished: () => Promise<void> | void;
}): {
  deletingFileIds: ReadonlySet<string>;
  requestDelete: (files: readonly TFile[]) => void;
  dialog: React.ReactNode;
} {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const trackJobRun = useTrackedJobRuns();
  const [targets, setTargets] = React.useState<readonly TFile[]>([]);
  const [typedConfirmation, setTypedConfirmation] = React.useState("");
  const [stopMonitoring, setStopMonitoring] = React.useState<boolean | null>(
    null,
  );
  const [loading, setLoading] = React.useState(false);
  const [deletingFileIds, setDeletingFileIds] = React.useState<
    ReadonlySet<string>
  >(() => new Set());
  const open = targets.length > 0;
  const previewVariables = React.useMemo(
    () =>
      open ? { input: { fileIds: targets.map((file) => file.id) } } : null,
    [open, targets],
  );
  const {
    preview,
    payload,
    loading: previewLoading,
    error: previewError,
  } = useDeletePreview<
    { input: { fileIds: string[] } },
    DeleteMediaFilesPreview
  >(
    deleteMediaFilesPreviewQuery,
    "deleteMediaFilesPreview",
    previewVariables,
    open,
    selectMediaFilesPreview,
  );
  const { included, excluded } = React.useMemo(
    () => splitDeletePreview(targets, payload?.items ?? []),
    [payload, targets],
  );
  const handlersRef = React.useRef({ onQueued, onFinished });
  React.useEffect(() => {
    handlersRef.current = { onQueued, onFinished };
  });

  const requestDelete = React.useCallback(
    (files: readonly TFile[]) => {
      setTargets(files.filter((file) => !deletingFileIds.has(file.id)));
      setTypedConfirmation("");
      setStopMonitoring(null);
    },
    [deletingFileIds],
  );

  const cancel = React.useCallback(() => {
    if (loading) {
      return;
    }
    setTargets([]);
    setTypedConfirmation("");
  }, [loading]);

  const confirm = React.useCallback(
    async (disposal: MediaFileDisposal) => {
      if (!preview || included.length === 0) {
        return;
      }
      setLoading(true);
      try {
        const { data, error } = await client
          .mutation<{
            deleteMediaFiles: DeleteMediaFilesResult;
          }>(deleteMediaFilesMutation, {
            input: {
              fileIds: targets.map((file) => file.id),
              deleteFromDisk: true,
              previewFingerprint: preview.fingerprint,
              typedConfirmation: typedConfirmation.trim() || undefined,
              disposal,
              ...stopMonitoringInput(stopMonitoring),
            },
          })
          .toPromise();
        if (error) {
          throw error;
        }
        const run = normalizeJobRun(data?.deleteMediaFiles.jobRun);
        if (!run) {
          throw new Error(t("status.apiError"));
        }
        const acceptedIds = data?.deleteMediaFiles.acceptedFileIds ?? [];
        setDeletingFileIds((current) => new Set([...current, ...acceptedIds]));
        handlersRef.current.onQueued?.();
        trackJobRun(run, (terminalRun) => {
          setDeletingFileIds((current) => {
            const next = new Set(current);
            for (const id of acceptedIds) next.delete(id);
            return next;
          });
          void Promise.resolve()
            .then(() => handlersRef.current.onFinished())
            .catch((refreshError: unknown) => {
              console.error(
                "[media-file-deletion] refresh after deletion failed:",
                refreshError,
              );
            })
            .finally(() => {
              const completed = terminalRun.status === "COMPLETED";
              setGlobalStatus(
                completed
                  ? t("status.mediaFilesDeleted", {
                      count:
                        deletedMediaFileIds(terminalRun)?.size ??
                        acceptedIds.length,
                    })
                  : (terminalRun.errorText ??
                      terminalRun.summaryText ??
                      t("status.apiError")),
                { level: completed ? "SUCCESS" : "ERROR" },
              );
            });
        });
        const leftOut = data?.deleteMediaFiles.excludedFiles ?? [];
        const queued = t("status.mediaFilesDeleteQueued", {
          count: acceptedIds.length,
        });
        if (leftOut.length > 0) {
          setGlobalStatus(
            [
              queued,
              t("libraryFiles.excludedCount", { count: leftOut.length }),
              ...excludedReasonKeys(leftOut).map((key) => t(key)),
            ].join(" · "),
            { level: "WARNING" },
          );
        } else {
          setGlobalStatus(queued, { level: "SUCCESS" });
        }
        setTargets([]);
        setTypedConfirmation("");
      } catch (error: unknown) {
        setGlobalStatus(deleteErrorMessage(error, t, t("status.apiError")), {
          level: "ERROR",
        });
      } finally {
        setLoading(false);
      }
    },
    [
      client,
      included,
      preview,
      setGlobalStatus,
      stopMonitoring,
      t,
      targets,
      trackJobRun,
      typedConfirmation,
    ],
  );

  // Until the preview answers, the dialog names what was asked for.
  const counted = payload ? included : targets;
  const dialog = (
    <MediaFileDeletionDialog
      open={open}
      title={
        targets.length === 1
          ? t("mediaFile.delete")
          : t("libraryFiles.deleteFiles")
      }
      description={
        targets.length === 1
          ? (targets[0]?.filePath ?? "")
          : t("pendingImports.conflict.filesBytes", {
              count: counted.length,
              bytes: formatMediaFileSize(totalFileSize(counted)),
            })
      }
      recycleHint={
        targets.length === 1
          ? t("mediaFile.deleteRecycleHint")
          : t("libraryFiles.deleteRecycleHint")
      }
      busy={loading}
      blocked={included.length === 0}
      preview={preview}
      previewLoading={previewLoading}
      previewError={previewError}
      typedConfirmation={typedConfirmation}
      onTypedConfirmationChange={setTypedConfirmation}
      stopMonitoringDefault={
        payload && included.length > 0 ? payload.stopMonitoringDefault : null
      }
      stopMonitoring={stopMonitoring}
      onStopMonitoringChange={setStopMonitoring}
      onConfirm={confirm}
      onCancel={cancel}
    >
      {payload && excluded.length > 0 ? (
        <div
          id="media-file-delete-excluded"
          className="mt-3 space-y-2 rounded border border-border bg-muted/20 p-3"
        >
          <p className="text-xs font-medium text-foreground">
            {t("libraryFiles.excludedCount", { count: excluded.length })}
          </p>
          <ul className="space-y-1.5">
            {excluded.map(({ file, reason }) => (
              <li key={file.id} className="text-xs text-muted-foreground">
                <span className="block break-all text-foreground">
                  {mediaFileBaseName(file.filePath)}
                </span>
                {t(deleteExclusionReasonKey(reason))}
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </MediaFileDeletionDialog>
  );

  return { deletingFileIds, requestDelete, dialog };
}
