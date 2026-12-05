import { useId, useState } from "react";
import { useClient } from "urql";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { DeletePreviewSummary } from "@/components/common/delete-preview-summary";
import { Textarea } from "@/components/ui/textarea";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { graphQlErrorExtension } from "@/lib/graphql/error-message";
import { submitMediaIssueMutation } from "@/lib/graphql/mutations";
import { mediaFileBadRecyclePreviewQuery } from "@/lib/graphql/queries";
import { useDeletePreview } from "@/lib/hooks/use-delete-preview";
import type {
  MediaIssueReason,
  MediaIssueRecyclePreviewPayload,
  MediaIssueRemediation,
  MediaIssueStatus,
} from "@/lib/types/media-issues";
import {
  MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
  MEDIA_ISSUE_REASONS,
  mediaRecycleConfirmation,
  mediaIssueReasonKey,
  mediaIssueRefusalKey,
} from "@/lib/utils/media-issue-review";

const selectClass =
  "h-9 max-w-full rounded-md border border-input bg-background px-2 text-sm focus-visible:outline-2 focus-visible:outline-ring";

type SubmittedIssue = { id: string; status: MediaIssueStatus };

type RecycleConfirmation = {
  previewFingerprint: string;
  recycleBothNames?: boolean;
};

function selectRecyclePreview(payload: MediaIssueRecyclePreviewPayload) {
  return payload.preview;
}

/**
 * Marks a file bad. A title manager's mark is their own decision and never
 * becomes a request: marking it bad applies at once, and deleting it first
 * shows the delete preview to confirm. Anyone else files a report that
 * waits for review.
 */
export function ReportMediaIssueDialog({
  file,
  canManage,
  onClose,
}: {
  file: { id: string; label: string };
  canManage: boolean;
  onClose: () => void;
}) {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const choiceId = useId();
  const [remediation, setRemediation] =
    useState<MediaIssueRemediation>("RECYCLE_AND_SEARCH");
  const [reason, setReason] = useState<MediaIssueReason>("corrupted");
  const [details, setDetails] = useState("");
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const [confirmingDelete, setConfirmingDelete] = useState(false);
  const detailsRequired = reason === "other" && details.trim() === "";
  const ownDelete = canManage && remediation === "RECYCLE_AND_SEARCH";

  function refusalMessage(error?: unknown) {
    // The raw server error can contain a path to the reported file, so only
    // a known refusal code is shown.
    const key = mediaIssueRefusalKey(
      error ? graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") : null,
    );
    return t(key ?? "mediaFile.markBadSubmitFailed");
  }

  /** Sends the mark; resolves to a refusal message, or null once done. */
  async function send(
    confirmation: RecycleConfirmation | null,
  ): Promise<string | null> {
    try {
      const { data, error } = await client
        .mutation<{ submitMediaIssue?: SubmittedIssue }>(
          submitMediaIssueMutation,
          {
            input: {
              mediaFileId: file.id,
              reasonCode: reason,
              details: details.trim() || null,
              remediation,
              ...confirmation,
            },
          },
        )
        .toPromise();
      const issue = data?.submitMediaIssue;
      if (error || !issue?.id) return refusalMessage(error);
      setGlobalStatus(
        t(
          issue.status !== "APPROVED"
            ? "mediaFile.markBadSubmitted"
            : confirmation
              ? "mediaFile.markBadDeleting"
              : "mediaFile.markBadApplied",
        ),
        { level: "SUCCESS" },
      );
      onClose();
      return null;
    } catch (error) {
      return refusalMessage(error);
    }
  }

  async function submit() {
    if (busy || detailsRequired) return;
    setFailure(null);
    if (ownDelete) {
      // Nothing is recorded until the delete preview is confirmed.
      setConfirmingDelete(true);
      return;
    }
    setBusy(true);
    try {
      setFailure(await send(null));
    } finally {
      setBusy(false);
    }
  }

  if (confirmingDelete) {
    return (
      <OwnDeleteConfirmation
        mediaFileId={file.id}
        onConfirm={send}
        onCancel={() => setConfirmingDelete(false)}
      />
    );
  }

  return (
    <ConfirmDialog
      open
      title={t("mediaFile.markBad")}
      description={t("mediaFile.markBadDescription", { file: file.label })}
      confirmLabel={t(
        canManage ? "mediaFile.markBad" : "mediaFile.submitBadReport",
      )}
      confirmButtonVariant="default"
      cancelLabel={t("label.cancel")}
      isBusy={busy}
      confirmDisabled={detailsRequired}
      onConfirm={submit}
      onCancel={() => {
        if (!busy) onClose();
      }}
    >
      <div className="space-y-4">
        <label className="grid gap-1.5 text-sm font-medium">
          {t("mediaIssue.reasonLabel")}
          <select
            className={selectClass}
            value={reason}
            disabled={busy}
            onChange={(event) =>
              setReason(event.target.value as MediaIssueReason)
            }
          >
            {MEDIA_ISSUE_REASONS.map((value) => (
              <option key={value} value={value}>
                {t(mediaIssueReasonKey(value))}
              </option>
            ))}
          </select>
        </label>
        <fieldset disabled={busy} className="space-y-2">
          <legend className="mb-2 text-sm font-medium">
            {t("mediaIssue.requestedAction")}
          </legend>
          {(
            [
              [
                "RECYCLE_AND_SEARCH",
                "mediaFile.markBadDeleteSearch",
                "mediaFile.markBadDeleteSearchHint",
              ],
              [
                "MARK_BAD",
                "mediaFile.markBadOnly",
                "mediaFile.markBadOnlyHint",
              ],
            ] as const
          ).map(([value, label, hint]) => (
            <label
              key={value}
              className="flex items-start gap-3 rounded-md border border-border p-3 has-[:checked]:border-primary"
            >
              <input
                type="radio"
                name={choiceId}
                className="mt-1 accent-primary"
                checked={remediation === value}
                onChange={() => setRemediation(value)}
              />
              <span className="grid gap-1 text-sm font-medium">
                {t(label)}
                <span className="text-xs font-normal text-muted-foreground">
                  {t(hint)}
                </span>
              </span>
            </label>
          ))}
        </fieldset>
        <label className="grid gap-1.5 text-sm font-medium">
          {t("mediaFile.markBadReason")}
          <Textarea
            value={details}
            onChange={(event) => setDetails(event.target.value)}
            disabled={busy}
          />
        </label>
        {detailsRequired ? (
          <p className="text-xs text-muted-foreground">
            {t("error.reason.MEDIA_REASON_REQUIRES_DETAILS")}
          </p>
        ) : null}
        {failure ? (
          <p role="alert" className="text-sm text-destructive">
            {failure}
          </p>
        ) : null}
      </div>
    </ConfirmDialog>
  );
}

/** The delete preview a title manager confirms before marking a file bad
 * and deleting it: cancel, delete, or delete both names of a file
 * hard-linked to its download copy. */
function OwnDeleteConfirmation({
  mediaFileId,
  onConfirm,
  onCancel,
}: {
  mediaFileId: string;
  onConfirm: (confirmation: RecycleConfirmation) => Promise<string | null>;
  onCancel: () => void;
}) {
  const t = useTranslate();
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const { preview, payload, loading, error, errorReason } = useDeletePreview<
    { mediaFileId: string },
    MediaIssueRecyclePreviewPayload
  >(
    mediaFileBadRecyclePreviewQuery,
    "mediaFileBadRecyclePreview",
    { mediaFileId },
    true,
    selectRecyclePreview,
  );
  const settled = !loading && !error;
  const hardLinkReason = settled ? (payload?.hardLinkReason ?? null) : null;
  const linkedPair = hardLinkReason === MEDIA_ISSUE_HARD_LINKED_COPY_REASON;
  const confirmation = mediaRecycleConfirmation(
    settled ? preview : null,
    hardLinkReason,
  );
  const previewRefusalKey = mediaIssueRefusalKey(errorReason);

  async function confirm() {
    if (busy || !confirmation) return;
    setBusy(true);
    setFailure(null);
    try {
      setFailure(await onConfirm(confirmation));
    } finally {
      setBusy(false);
    }
  }

  return (
    <ConfirmDialog
      open
      title={t("mediaIssue.deleteTitle")}
      description={t(
        payload && settled
          ? payload.permanent
            ? "mediaIssue.deletePermanentHint"
            : "mediaIssue.deleteRecycleHint"
          : "mediaIssue.deleteHint",
      )}
      cancelLabel={t("label.cancel")}
      confirmLabel={t(
        linkedPair
          ? "mediaIssue.deleteBothNames"
          : "mediaIssue.deleteAndSearch",
      )}
      confirmButtonVariant="destructive"
      isBusy={busy}
      confirmDisabled={!confirmation || failure !== null}
      onConfirm={confirm}
      onCancel={() => {
        if (!busy) onCancel();
      }}
    >
      <div className="space-y-3">
        {linkedPair ? (
          <p role="alert" className="text-sm text-destructive">
            {t("mediaIssue.hardLinkedPair")}
          </p>
        ) : null}
        {preview &&
        settled &&
        (preview.mediaCount < 1 || preview.mediaCount > 2) ? (
          <p role="alert" className="text-sm text-destructive">
            {t("mediaIssue.unexpectedPreviewScope")}
          </p>
        ) : null}
        {previewRefusalKey ? (
          <p role="alert" className="text-sm text-destructive">
            {t(previewRefusalKey)}
          </p>
        ) : (
          <DeletePreviewSummary
            preview={preview}
            loading={loading || (!preview && !error)}
            error={error}
            typedConfirmation=""
            onTypedConfirmationChange={() => {}}
          />
        )}
        {failure ? (
          <p role="alert" className="text-sm text-destructive">
            {failure}
          </p>
        ) : null}
      </div>
    </ConfirmDialog>
  );
}
