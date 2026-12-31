import * as React from "react";
import { Ban, FileText, ScanText, Trash2, Upload } from "lucide-react";
import { useClient, useQuery } from "urql";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  SubtitleGenerateDialog,
  SubtitleToolsDialog,
  SubtitleUploadDialog,
} from "@/components/common/subtitle-tools-dialog";
import { DeletePreviewSummary } from "@/components/common/delete-preview-summary";
import { IconButton } from "@/components/ui/icon-button";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  blocklistExternalSubtitleMutation,
  deleteExternalSubtitleMutation,
} from "@/lib/graphql/mutations";
import {
  deleteExternalSubtitlePreviewQuery,
  subtitleGenerationAvailableQuery,
} from "@/lib/graphql/queries";
import { useDeletePreview } from "@/lib/hooks/use-delete-preview";
import { useAuth } from "@/lib/hooks/use-auth";
import { useSubsystemOffered } from "@/lib/subsystems/use-subsystems";
import { canManageLibrarySubtitles } from "@/lib/utils/permissions";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import type {
  ExternalSubtitleRecord,
  SubtitleToolsMediaFile,
} from "@/lib/types/subtitles";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { deleteErrorMessage } from "@/lib/utils/delete-error-message";
import { LoadingMark } from "@/components/common/loading-mark";

function formatDateTime(value: string, dateTimeFormat: UiDateTimeFormat) {
  return formatUiDateTime(value, dateTimeFormat, { fallback: value });
}

function canBlocklistSubtitle(subtitle: ExternalSubtitleRecord) {
  return (
    subtitle.sourceKind !== "discovered" &&
    typeof subtitle.provider === "string" &&
    subtitle.provider.trim().length > 0 &&
    typeof subtitle.providerFileId === "string" &&
    subtitle.providerFileId.trim().length > 0
  );
}

function SubtitleFlag({
  label,
  className,
}: {
  label: string;
  className: string;
}) {
  return (
    <span
      className={`rounded-full px-1.5 py-0.5 text-[10px] font-medium ${className}`}
    >
      {label}
    </span>
  );
}

type PendingSubtitleAction = {
  kind: "delete" | "blocklist";
  subtitle: ExternalSubtitleRecord;
} | null;

export function ExternalSubtitleSection({
  downloads,
  libraryId,
  onChanged,
  allowBlocklist = false,
  mediaFile = null,
  addActions = true,
}: {
  downloads: ExternalSubtitleRecord[];
  /** Library the media file belongs to; gates the destructive controls. */
  libraryId: string | null;
  onChanged?: () => void | Promise<void>;
  allowBlocklist?: boolean;
  /** The media file the subtitles belong to; enables upload and the tools. */
  mediaFile?: SubtitleToolsMediaFile | null;
  /**
   * Whether the heading offers Upload and Make subtitles. Off where the
   * file's own action row offers them.
   */
  addActions?: boolean;
}) {
  const t = useTranslate();
  const { user } = useAuth();
  const dateTimeFormat = useUiDateTimeFormat();
  const setGlobalStatus = useGlobalStatus();
  const client = useClient();
  const [pendingAction, setPendingAction] =
    React.useState<PendingSubtitleAction>(null);
  const [typedConfirmation, setTypedConfirmation] = React.useState("");
  const [submitting, setSubmitting] = React.useState(false);
  const [toolsSubtitle, setToolsSubtitle] =
    React.useState<ExternalSubtitleRecord | null>(null);
  const [uploadOpen, setUploadOpen] = React.useState(false);
  const [generateOpen, setGenerateOpen] = React.useState(false);

  const deletePreviewVariables = React.useMemo(
    () =>
      pendingAction ? { externalSubtitleId: pendingAction.subtitle.id } : null,
    [pendingAction],
  );
  const {
    preview: deletePreview,
    loading: deletePreviewLoading,
    error: deletePreviewError,
  } = useDeletePreview(
    deleteExternalSubtitlePreviewQuery,
    "deleteExternalSubtitlePreview",
    deletePreviewVariables,
    pendingAction !== null,
  );

  const closeDialog = React.useCallback(() => {
    if (submitting) {
      return;
    }
    setPendingAction(null);
    setTypedConfirmation("");
  }, [submitting]);

  const confirmDisabled =
    submitting ||
    deletePreviewLoading ||
    !!deletePreviewError ||
    !deletePreview ||
    (deletePreview.requiresTypedConfirmation &&
      typedConfirmation.trim() !== "DELETE");

  const handleConfirm = React.useCallback(async () => {
    if (!pendingAction || !deletePreview) {
      return;
    }

    setSubmitting(true);
    try {
      const variables =
        pendingAction.kind === "delete"
          ? {
              input: {
                externalSubtitleId: pendingAction.subtitle.id,
                previewFingerprint: deletePreview.fingerprint,
                typedConfirmation: typedConfirmation.trim() || undefined,
              },
            }
          : {
              input: {
                externalSubtitleId: pendingAction.subtitle.id,
                previewFingerprint: deletePreview.fingerprint,
                typedConfirmation: typedConfirmation.trim() || undefined,
              },
            };
      const mutation =
        pendingAction.kind === "delete"
          ? deleteExternalSubtitleMutation
          : blocklistExternalSubtitleMutation;

      const { error } = await client.mutation(mutation, variables).toPromise();
      if (error) {
        throw error;
      }

      setGlobalStatus(
        pendingAction.kind === "delete"
          ? t("subtitle.deleted")
          : t("subtitle.blocklisted"),
        pendingAction.kind === "delete" ? { level: "SUCCESS" } : undefined,
      );
      setPendingAction(null);
      setTypedConfirmation("");
      await onChanged?.();
    } catch (error) {
      setGlobalStatus(deleteErrorMessage(error, t, t("status.apiError")), {
        level: "ERROR",
      });
    } finally {
      setSubmitting(false);
    }
  }, [
    client,
    deletePreview,
    onChanged,
    pendingAction,
    setGlobalStatus,
    t,
    typedConfirmation,
  ]);

  // The list itself stays visible to anyone who can view the library; only
  // delete and blocklist need Manage Subtitles, exactly as the server guards
  // them. While an administrator hid subtitles for the instance the list
  // of what is on disk still shows, without the actions.
  const subtitlesOffered = useSubsystemOffered("SUBTITLES");
  const canManageSubtitles =
    subtitlesOffered && canManageLibrarySubtitles(user, libraryId);

  const canUpload = addActions && canManageSubtitles && mediaFile !== null;
  // One answer for every file on the page: the query is cached.
  const [{ data: generationData }] = useQuery<{
    subtitleGenerationAvailable: boolean;
  }>({ query: subtitleGenerationAvailableQuery, pause: !canUpload });
  const canGenerate =
    canUpload && generationData?.subtitleGenerationAvailable === true;

  if (downloads.length === 0 && !canUpload) {
    return null;
  }

  return (
    <>
      <div className="space-y-2">
        <div className="flex items-center justify-between gap-2">
          <p className="text-sm font-medium text-muted-foreground">
            {t("subtitle.external")}
          </p>
          {canUpload ? (
            <div className="flex items-center gap-1">
              {canGenerate ? (
                <IconButton
                  label={t("subtitle.generate.title")}
                  onClick={() => setGenerateOpen(true)}
                >
                  <ScanText className="h-3.5 w-3.5" />
                </IconButton>
              ) : null}
              <IconButton
                label={t("subtitle.tools.upload")}
                onClick={() => setUploadOpen(true)}
              >
                <Upload className="h-3.5 w-3.5" />
              </IconButton>
            </div>
          ) : null}
        </div>
        <div className="space-y-2">
          {downloads.map((download) => {
            const canBlocklist =
              allowBlocklist &&
              canManageSubtitles &&
              canBlocklistSubtitle(download);
            const canDelete =
              canManageSubtitles && typeof onChanged === "function";
            return (
              <div
                key={download.id}
                className="rounded-lg border border-border/70 bg-background/40 px-3 py-3"
              >
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="rounded-full border border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] px-1.5 py-0.5 text-[10px] font-medium uppercase tracking-wide text-[var(--scry-info-text)]">
                      {download.language}
                    </span>
                    {download.provider ? (
                      <span className="rounded-full border border-border/60 bg-muted/40 px-1.5 py-0.5 text-[10px] font-medium text-muted-foreground">
                        {download.provider}
                      </span>
                    ) : null}
                    {download.sourceKind === "discovered" ? (
                      <span className="rounded-full border border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] px-1.5 py-0.5 text-[10px] font-medium text-[var(--scry-success-text)]">
                        {t("subtitle.onDisk")}
                      </span>
                    ) : null}
                    {download.sourceKind === "adjusted" ? (
                      <SubtitleFlag
                        label={t("subtitle.adjusted")}
                        className="bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]"
                      />
                    ) : null}
                    {download.sourceKind === "generated" ? (
                      <SubtitleFlag
                        label={t("subtitle.generated")}
                        className="bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]"
                      />
                    ) : null}
                    {download.synced ? (
                      <SubtitleFlag
                        label={t("subtitle.synced")}
                        className="bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]"
                      />
                    ) : null}
                    {download.hearingImpaired ? (
                      <SubtitleFlag
                        label={t("subtitle.hearingImpaired")}
                        className="bg-[var(--scry-warning-bg-strong)] text-[var(--scry-warning-text)]"
                      />
                    ) : null}
                    {download.forced ? (
                      <SubtitleFlag
                        label={t("subtitle.forced")}
                        className="bg-[rgba(var(--scry-accent-rgb),0.2)] text-[var(--scry-accent-text)]"
                      />
                    ) : null}
                    {download.aiTranslated ? (
                      <SubtitleFlag
                        label={t("subtitle.aiTranslated")}
                        className="bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text)]"
                      />
                    ) : null}
                    {download.machineTranslated ? (
                      <SubtitleFlag
                        label={t("subtitle.machineTranslated")}
                        className="bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text)]"
                      />
                    ) : null}
                    {download.scorePercent != null ? (
                      <span className="text-[11px] text-muted-foreground">
                        {t("subtitle.scoreWithValue", {
                          score: `${download.scorePercent}%`,
                        })}
                      </span>
                    ) : null}
                  </div>
                  {canDelete || canBlocklist || canManageSubtitles ? (
                    <div className="flex shrink-0 items-center gap-2">
                      {canManageSubtitles ? (
                        <IconButton
                          label={t("subtitle.tools.open")}
                          onClick={() => setToolsSubtitle(download)}
                        >
                          <FileText className="h-3.5 w-3.5" />
                        </IconButton>
                      ) : null}
                      {canBlocklist ? (
                        <IconButton
                          label={t("subtitle.blocklist")}
                          tone="disabled"
                          onClick={() => {
                            setPendingAction({
                              kind: "blocklist",
                              subtitle: download,
                            });
                            setTypedConfirmation("");
                          }}
                        >
                          <Ban className="h-3.5 w-3.5" />
                        </IconButton>
                      ) : null}
                      {canDelete ? (
                        <IconButton
                          label={t("label.delete")}
                          tone="delete"
                          onClick={() => {
                            setPendingAction({
                              kind: "delete",
                              subtitle: download,
                            });
                            setTypedConfirmation("");
                          }}
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </IconButton>
                      ) : null}
                    </div>
                  ) : null}
                </div>
                <p className="mt-5 [overflow-wrap:anywhere] font-[family-name:var(--font-code)] text-[11px] leading-5 text-muted-foreground">
                  {download.filePath}
                </p>
                <div className="mt-1.5 flex flex-wrap items-center gap-3 text-[11px] text-muted-foreground">
                  <span>
                    {formatDateTime(download.downloadedAt, dateTimeFormat)}
                  </span>
                </div>
              </div>
            );
          })}
        </div>
      </div>
      {toolsSubtitle ? (
        <SubtitleToolsDialog
          subtitle={toolsSubtitle}
          siblings={downloads}
          mediaFile={mediaFile}
          onClose={() => setToolsSubtitle(null)}
          onApplied={onChanged}
        />
      ) : null}
      {generateOpen && mediaFile ? (
        <SubtitleGenerateDialog
          mediaFileId={mediaFile.id}
          onClose={() => setGenerateOpen(false)}
        />
      ) : null}
      {uploadOpen && mediaFile ? (
        <SubtitleUploadDialog
          mediaFileId={mediaFile.id}
          onClose={() => setUploadOpen(false)}
          onUploaded={onChanged}
        />
      ) : null}
      <ConfirmDialog
        open={pendingAction !== null}
        title={
          pendingAction?.kind === "blocklist"
            ? t("subtitle.blocklist")
            : t("subtitle.deleteTitle")
        }
        description={
          pendingAction?.kind === "delete"
            ? t("subtitle.deletePermanentHint")
            : (pendingAction?.subtitle.filePath ?? "")
        }
        confirmLabel={
          pendingAction?.kind === "blocklist"
            ? t("subtitle.blocklist")
            : t("label.delete")
        }
        cancelLabel={t("label.cancel")}
        isBusy={submitting}
        confirmDisabled={confirmDisabled}
        onConfirm={handleConfirm}
        onCancel={closeDialog}
      >
        {pendingAction?.kind === "delete" ? (
          <p className="mb-3 break-all text-sm text-muted-foreground">
            {pendingAction.subtitle.filePath}
          </p>
        ) : null}
        <DeletePreviewSummary
          preview={deletePreview}
          loading={deletePreviewLoading}
          error={deletePreviewError}
          typedConfirmation={typedConfirmation}
          onTypedConfirmationChange={setTypedConfirmation}
        />
        {submitting ? (
          <div className="mt-3 flex items-center gap-2 text-xs text-muted-foreground">
            <LoadingMark className="h-3.5 w-3.5" />
            <span>
              {pendingAction?.kind === "blocklist"
                ? t("subtitle.blocklist")
                : t("label.delete")}
            </span>
          </div>
        ) : null}
      </ConfirmDialog>
    </>
  );
}
