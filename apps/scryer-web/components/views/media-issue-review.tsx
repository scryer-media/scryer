import { useState } from "react";
import { Ban, RefreshCw } from "lucide-react";
import { useClient, useQuery } from "urql";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { DeletePreviewSummary } from "@/components/common/delete-preview-summary";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  approveMediaIssueMutation,
  approveMediaIssueRecycleSearchMutation,
  rejectMediaIssueMutation,
} from "@/lib/graphql/mutations";
import {
  mediaIssueRecyclePreviewQuery,
  mediaIssueRecycleSettingsQuery,
  mediaIssuesQuery,
} from "@/lib/graphql/queries";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "@/lib/graphql/error-message";
import { useDeletePreview } from "@/lib/hooks/use-delete-preview";
import type {
  MediaIssue,
  MediaIssueExecutionStatus,
  MediaIssueRecyclePreviewPayload,
  MediaIssueRemediation,
  MediaIssueStatus,
} from "@/lib/types/media-issues";
import type { LibraryRecord } from "@/lib/types/titles";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { formatHistoryEpisodeLabel } from "@/lib/utils/history-episodes";
import { deleteErrorMessage } from "@/lib/utils/delete-error-message";
import {
  MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
  mediaIssueReasonKey,
  mediaIssueRefusalKey,
  mediaIssueRecycleApprovalVariables,
  mediaIssueRecycleOffered,
} from "@/lib/utils/media-issue-review";

function selectMediaIssueRecyclePreview(
  payload: MediaIssueRecyclePreviewPayload,
) {
  return payload.preview;
}

const PAGE_SIZE = 25;
const selectClass =
  "h-9 max-w-full rounded-md border border-input bg-background px-2 text-sm focus-visible:outline-2 focus-visible:outline-ring";

const reviewStatusKeys = {
  PENDING: "mediaIssue.pending",
  APPROVED: "mediaIssue.approved",
  REJECTED: "mediaIssue.rejected",
  CANCELED: "mediaIssue.canceled",
} as const satisfies Record<MediaIssueStatus, string>;

const executionKeys = {
  NONE: "mediaIssue.notStarted",
  BLOCKED: "mediaIssue.blocked",
  RECYCLING: "mediaIssue.recycling",
  RECYCLE_FAILED: "mediaIssue.recycleFailed",
  NO_ELIGIBLE_RELEASE: "mediaIssue.noEligibleRelease",
  DOWNLOAD_QUEUED: "mediaIssue.downloadQueued",
  REPLACEMENT_IMPORTED: "mediaIssue.replacementImported",
  SEARCHING: "mediaIssue.searching",
} as const satisfies Record<MediaIssueExecutionStatus, string>;

const remediationKeys = {
  MARK_BAD: "mediaFile.markBadOnly",
  RECYCLE_AND_SEARCH: "mediaFile.markBadRecycleSearch",
} as const satisfies Record<MediaIssueRemediation, string>;

type ReviewAction = "approve" | "recycle" | "reject";

const confirmationKeys = {
  recycle: {
    title: "mediaIssue.recycleTitle",
    hint: "mediaIssue.recycleHint",
    confirm: "mediaIssue.recycleAndSearch",
  },
  approve: {
    title: "mediaIssue.markBadTitle",
    hint: "mediaIssue.markBadHint",
    confirm: "mediaFile.markBad",
  },
  reject: {
    title: "mediaIssue.rejectTitle",
    hint: "mediaIssue.rejectHint",
    confirm: "mediaIssue.reject",
  },
} as const satisfies Record<
  ReviewAction,
  { title: string; hint: string; confirm: string }
>;

export function MediaIssueReview({
  libraries,
}: {
  libraries: Pick<LibraryRecord, "id" | "name">[];
}) {
  const t = useTranslate();
  const [open, setOpen] = useState(false);
  const [selectedLibraryId, setSelectedLibraryId] = useState("");
  const libraryId =
    libraries.find((library) => library.id === selectedLibraryId)?.id ??
    libraries[0]?.id;

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button variant="outline">
          <Ban aria-hidden="true" />
          {t("mediaIssue.reviewTitle")}
        </Button>
      </DialogTrigger>
      <DialogContent className="max-h-[calc(100dvh-2rem)] overflow-y-auto sm:max-w-3xl">
        <DialogHeader className="pr-7">
          <DialogTitle className="font-display text-xl">
            {t("mediaIssue.reviewTitle")}
          </DialogTitle>
          <DialogDescription>{t("mediaIssue.reviewHint")}</DialogDescription>
        </DialogHeader>
        {open && libraryId ? (
          <>
            <label className="grid gap-1.5 text-sm font-medium sm:w-fit">
              {t("mediaIssue.library")}
              <select
                className={selectClass}
                value={libraryId}
                onChange={(event) => setSelectedLibraryId(event.target.value)}
              >
                {libraries.map((library) => (
                  <option key={library.id} value={library.id}>
                    {library.name}
                  </option>
                ))}
              </select>
            </label>
            <LibraryIssueReview key={libraryId} libraryId={libraryId} />
          </>
        ) : null}
      </DialogContent>
    </Dialog>
  );
}

function LibraryIssueReview({ libraryId }: { libraryId: string }) {
  const t = useTranslate();
  const [pendingOnly, setPendingOnly] = useState(true);
  const [page, setPage] = useState(0);
  const [selectedReportId, setSelectedReportId] = useState<string | null>(null);
  const [{ data, fetching, error }, refresh] = useQuery<{
    mediaIssues: MediaIssue[];
  }>({
    query: mediaIssuesQuery,
    variables: {
      libraryId,
      status: pendingOnly ? "PENDING" : null,
      limit: PAGE_SIZE + 1,
      offset: page * PAGE_SIZE,
    },
    requestPolicy: "network-only",
  });
  const issues = data?.mediaIssues?.slice(0, PAGE_SIZE) ?? [];

  function reload() {
    refresh({ requestPolicy: "network-only" });
  }

  return (
    <div className="space-y-3">
      <>
        <div className="flex flex-wrap items-center gap-2">
          <select
            className={selectClass}
            aria-label={t("mediaIssue.reviewStatus")}
            value={pendingOnly ? "pending" : "all"}
            onChange={(event) => {
              setPendingOnly(event.target.value === "pending");
              setPage(0);
              setSelectedReportId(null);
            }}
          >
            <option value="pending">{t("mediaIssue.pending")}</option>
            <option value="all">{t("mediaIssue.allReports")}</option>
          </select>
          <RefreshButton busy={fetching} onClick={reload} />
        </div>
        {error ? (
          <ReviewError
            message={userFacingGraphQlErrorMessage(
              error,
              t("mediaIssue.reportsFailed"),
              t,
            )}
          />
        ) : null}
        {fetching && issues.length === 0 ? (
          <p role="status" className="text-sm text-muted-foreground">
            {t("label.loading")}
          </p>
        ) : !error && issues.length === 0 ? (
          <p className="text-sm text-muted-foreground">
            {t(pendingOnly ? "mediaIssue.noPending" : "mediaIssue.noReports")}
          </p>
        ) : null}
        <ul className="divide-y divide-border rounded-md border border-border empty:hidden">
          {issues.map((issue) => (
            <IssueRow
              key={issue.id}
              issue={issue}
              expanded={selectedReportId === issue.id}
              onToggle={() =>
                setSelectedReportId((current) =>
                  current === issue.id ? null : issue.id,
                )
              }
              onReviewed={() => {
                if (pendingOnly && issues.length === 1 && page > 0) {
                  setPage(page - 1);
                } else {
                  reload();
                }
              }}
              onFailed={reload}
            />
          ))}
        </ul>
        {page > 0 || (data?.mediaIssues?.length ?? 0) > PAGE_SIZE ? (
          <div className="flex justify-between gap-2">
            <Button
              size="sm"
              variant="outline"
              disabled={fetching || page === 0}
              onClick={() => {
                setSelectedReportId(null);
                setPage(page - 1);
              }}
            >
              {t("mediaIssue.previousPage")}
            </Button>
            <Button
              size="sm"
              variant="outline"
              disabled={
                fetching || (data?.mediaIssues?.length ?? 0) <= PAGE_SIZE
              }
              onClick={() => {
                setSelectedReportId(null);
                setPage(page + 1);
              }}
            >
              {t("mediaIssue.nextPage")}
            </Button>
          </div>
        ) : null}
      </>
    </div>
  );
}

/** A report with its actions: the file it names, then recycle, reject or read it. */
function IssueRow({
  issue,
  expanded,
  onToggle,
  onReviewed,
  onFailed,
}: {
  issue: MediaIssue;
  expanded: boolean;
  onToggle: () => void;
  onReviewed: () => void;
  onFailed: () => void;
}) {
  const t = useTranslate();
  const dateFormat = useUiDateTimeFormat();
  const [action, setAction] = useState<ReviewAction | null>(null);
  const pending = issue.status === "PENDING";
  // A report a rule marked bad, or one whose recycle failed, is approved
  // and can still be recycled.
  const recycleOffered = mediaIssueRecycleOffered(issue);

  return (
    <li className="p-3" data-ui="media-issue-row">
      <div className="flex flex-wrap items-start justify-between gap-x-4 gap-y-2">
        <div className="min-w-0 flex-1 basis-72 space-y-1">
          <p className="break-words text-sm font-semibold">
            {issue.fileName ?? issue.title?.name ?? t("label.unknown")}
          </p>
          <p className="text-xs text-muted-foreground">
            {issue.title?.name ? `${issue.title.name} · ` : null}
            {t(mediaIssueReasonKey(issue.reasonCode))}
          </p>
          <p className="text-xs text-muted-foreground">
            {formatUiDateTime(issue.createdAt, dateFormat)}
            {" · "}
            {t(reviewStatusKeys[issue.status])}
            {issue.executionStatus === "NONE"
              ? null
              : ` · ${t(executionKeys[issue.executionStatus])}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          {recycleOffered ? (
            <Button
              size="sm"
              data-ui="media-issue-recycle"
              onClick={() => setAction("recycle")}
            >
              {t("mediaIssue.recycle")}
            </Button>
          ) : pending ? (
            <Button
              size="sm"
              data-ui="media-issue-mark-bad"
              onClick={() => setAction("approve")}
            >
              {t("mediaFile.markBad")}
            </Button>
          ) : null}
          {pending ? (
            <Button
              size="sm"
              variant="outline"
              data-ui="media-issue-reject"
              onClick={() => setAction("reject")}
            >
              {t("mediaIssue.reject")}
            </Button>
          ) : null}
          <Button
            size="sm"
            variant="outline"
            data-ui="media-issue-view-report"
            aria-expanded={expanded}
            onClick={onToggle}
          >
            {t(expanded ? "mediaIssue.hideReport" : "mediaIssue.viewReport")}
          </Button>
        </div>
      </div>
      {expanded ? (
        <ReportDetails
          issue={issue}
          // The row offers the requested recycle; marking the file bad
          // instead and keeping it is the less common choice.
          onMarkBad={
            pending && recycleOffered ? () => setAction("approve") : undefined
          }
        />
      ) : null}
      {action ? (
        <ReviewConfirmation
          key={action}
          action={action}
          issue={issue}
          onClose={() => setAction(null)}
          onReviewed={onReviewed}
          onFailed={onFailed}
        />
      ) : null}
    </li>
  );
}

function ReportDetails({
  issue,
  onMarkBad,
}: {
  issue: MediaIssue;
  onMarkBad?: () => void;
}) {
  const t = useTranslate();
  const executionErrorKey = mediaIssueRefusalKey(issue.executionErrorCode);

  return (
    <div className="mt-3 space-y-3 border-l-2 border-[var(--scry-baccent)] pl-3">
      <dl className="grid gap-x-4 gap-y-1 text-xs sm:grid-cols-[auto_1fr]">
        {issue.affectedEpisodes.length > 0 ? (
          <>
            <dt className="text-muted-foreground">
              {t("mediaIssue.episodes")}
            </dt>
            <dd>
              <ul>
                {issue.affectedEpisodes.map((episode) => (
                  <li key={episode.id} className="break-words">
                    {formatHistoryEpisodeLabel(episode, episode.id, t)}
                  </li>
                ))}
              </ul>
            </dd>
          </>
        ) : null}
        <dt className="text-muted-foreground">
          {t("mediaIssue.requestedAction")}
        </dt>
        <dd>{t(remediationKeys[issue.remediation])}</dd>
        {issue.authorizedRemediation ? (
          <>
            <dt className="text-muted-foreground">
              {t("mediaIssue.approvedAction")}
            </dt>
            <dd>{t(remediationKeys[issue.authorizedRemediation])}</dd>
          </>
        ) : null}
        {issue.executionErrorCode ? (
          <>
            <dt className="text-muted-foreground">
              {t("mediaIssue.executionError")}
            </dt>
            <dd className="break-all text-destructive">
              {executionErrorKey
                ? t(executionErrorKey)
                : issue.executionErrorCode}
            </dd>
          </>
        ) : null}
      </dl>
      {issue.details ? (
        <p className="whitespace-pre-wrap break-words rounded bg-muted/60 p-2 text-sm">
          {issue.details}
        </p>
      ) : null}
      {onMarkBad ? (
        <Button size="sm" variant="outline" onClick={onMarkBad}>
          {t("mediaIssue.markBadKeepFile")}
        </Button>
      ) : null}
    </div>
  );
}

function ReviewConfirmation({
  action,
  issue,
  onClose,
  onReviewed,
  onFailed,
}: {
  action: ReviewAction;
  issue: MediaIssue;
  onClose: () => void;
  onReviewed: () => void;
  onFailed: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const recycle = action === "recycle";
  const actionOpen = recycle
    ? mediaIssueRecycleOffered(issue)
    : issue.status === "PENDING";
  const [{ data: settings, fetching: settingsLoading, error: settingsError }] =
    useQuery<{
      recycleBinSettings: { enabled: boolean; validationError: string | null };
    }>({
      query: mediaIssueRecycleSettingsQuery,
      pause: !recycle,
      requestPolicy: "network-only",
    });
  const canRecycle =
    !settingsLoading &&
    !settingsError &&
    settings?.recycleBinSettings.enabled === true &&
    !settings.recycleBinSettings.validationError;
  const { preview, payload, loading, error } = useDeletePreview<
    { issueId: string },
    MediaIssueRecyclePreviewPayload
  >(
    mediaIssueRecyclePreviewQuery,
    "mediaIssueRecyclePreview",
    recycle ? { issueId: issue.id } : null,
    recycle && canRecycle,
    selectMediaIssueRecyclePreview,
  );
  const hardLinkReason =
    loading || error ? null : (payload?.hardLinkReason ?? null);
  const linkedPair = hardLinkReason === MEDIA_ISSUE_HARD_LINKED_COPY_REASON;
  const recycleVariables = mediaIssueRecycleApprovalVariables(
    issue,
    loading || error ? null : preview,
    canRecycle,
    hardLinkReason,
  );
  const { title, hint, confirm: confirmLabel } = confirmationKeys[action];

  async function confirm() {
    if (busy || !actionOpen || (recycle && !recycleVariables)) {
      return;
    }
    setBusy(true);
    setFailure(null);
    try {
      const mutation =
        action === "recycle"
          ? approveMediaIssueRecycleSearchMutation
          : action === "approve"
            ? approveMediaIssueMutation
            : rejectMediaIssueMutation;
      const { data, error: mutationError } = await client
        .mutation<Record<string, { id: string } | null>>(mutation, {
          ...(recycleVariables ?? { issueId: issue.id }),
        })
        .toPromise();
      const updated =
        data?.approveMediaIssueRecycleSearch ??
        data?.approveMediaIssue ??
        data?.rejectMediaIssue;
      if (mutationError || updated?.id !== issue.id) {
        throw mutationError ?? new Error(t("status.apiError"));
      }
      setGlobalStatus(t("mediaIssue.reviewSaved"), { level: "SUCCESS" });
      onClose();
      onReviewed();
    } catch (mutationError) {
      const key = mediaIssueRefusalKey(
        graphQlErrorExtension(mutationError, "VALIDATION_ERROR", "reason"),
      );
      setFailure(
        key
          ? t(key)
          : deleteErrorMessage(mutationError, t, t("status.apiError")),
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <ConfirmDialog
      open
      title={t(title)}
      description={t(hint)}
      cancelLabel={t("label.cancel")}
      confirmLabel={t(
        linkedPair ? "mediaIssue.recycleBothNames" : confirmLabel,
      )}
      confirmButtonVariant={action === "approve" ? "default" : "destructive"}
      isBusy={busy}
      confirmDisabled={
        !actionOpen || (recycle && (!recycleVariables || failure !== null))
      }
      onConfirm={confirm}
      onCancel={() => {
        if (busy) return;
        onClose();
        // The request may have recorded a decision before a transport failure.
        if (failure) onFailed();
      }}
    >
      <div className="space-y-3">
        {issue.fileName && !recycle ? (
          <p className="break-words text-sm font-medium">{issue.fileName}</p>
        ) : null}
        {recycle && settingsLoading ? (
          <p role="status" className="text-sm text-muted-foreground">
            {t("label.loading")}
          </p>
        ) : null}
        {recycle && !settingsLoading && !canRecycle ? (
          <ReviewError
            message={
              settingsError
                ? userFacingGraphQlErrorMessage(
                    settingsError,
                    t("mediaIssue.recycleUnavailable"),
                    t,
                  )
                : t("mediaIssue.recycleUnavailable")
            }
          />
        ) : null}
        {recycle && canRecycle ? (
          <>
            {linkedPair ? (
              <p role="alert" className="text-sm text-destructive">
                {t("mediaIssue.hardLinkedPair")}
              </p>
            ) : null}
            {preview &&
            !loading &&
            !error &&
            (preview.mediaCount < 1 || preview.mediaCount > 2) ? (
              <ReviewError message={t("mediaIssue.unexpectedPreviewScope")} />
            ) : null}
            <DeletePreviewSummary
              preview={preview}
              loading={loading || (!preview && !error)}
              error={error}
              typedConfirmation=""
              onTypedConfirmationChange={() => {}}
            />
          </>
        ) : null}
        {failure ? <ReviewError message={failure} /> : null}
      </div>
    </ConfirmDialog>
  );
}

function RefreshButton({
  busy,
  onClick,
}: {
  busy: boolean;
  onClick: () => void;
}) {
  const t = useTranslate();
  return (
    <Button size="sm" variant="outline" disabled={busy} onClick={onClick}>
      <RefreshCw aria-hidden="true" />
      {t(busy ? "label.refreshing" : "label.refresh")}
    </Button>
  );
}

function ReviewError({ message }: { message: string }) {
  return (
    <p
      role="alert"
      className="break-words rounded border border-destructive/40 bg-destructive/10 p-2 text-sm text-destructive"
    >
      {message}
    </p>
  );
}
