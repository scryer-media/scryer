import { useEffect, useState, type ReactNode } from "react";
import {
  BookOpen,
  Check,
  History,
  ScrollText,
  SlidersVertical,
  TriangleAlert,
  Replace,
  ThumbsDown,
} from "lucide-react";
import { useClient, useQuery } from "urql";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { DeletePreviewSummary } from "@/components/common/delete-preview-summary";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  ITEM_MENU_HOLD_CLASS,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import {
  RequestQueueCard,
  RequestQueueFact,
  RequestQueueFacts,
  RequestQueueStatus,
} from "@/components/views/request-queue-card";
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
  mediaIssueQueueQuery,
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
import type { LibraryRecord, MediaRequestRecord } from "@/lib/types/titles";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { formatHistoryEpisodeLabel } from "@/lib/utils/history-episodes";
import { deleteErrorMessage } from "@/lib/utils/delete-error-message";
import {
  MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
  mergeRequestQueue,
  mediaIssueReasonKey,
  mediaIssueRefusalKey,
  mediaIssueDeleteVariables,
  mediaIssueDeleteOffered,
} from "@/lib/utils/media-issue-review";

function selectMediaIssueRecyclePreview(
  payload: MediaIssueRecyclePreviewPayload,
) {
  return payload.preview;
}

const PAGE_SIZE = 25;

/**
 * One report's menu. A report keeps its open details and its confirmation to
 * itself, so it supplies its own menu and the screen, which has the gesture,
 * looks it up by the report's id.
 */
export type MediaIssueMenu = {
  name: string;
  entries: readonly ItemMenuEntry[];
};

/** Holds a report's menu until the returned function is called. */
export type RegisterMediaIssueMenu = (
  issueId: string,
  menu: MediaIssueMenu,
) => () => void;

const executionKeys = {
  NONE: "mediaIssue.notStarted",
  BLOCKED: "mediaIssue.blocked",
  RECYCLING: "mediaIssue.deleting",
  RECYCLE_FAILED: "mediaIssue.deleteFailed",
  NO_ELIGIBLE_RELEASE: "mediaIssue.noEligibleRelease",
  DOWNLOAD_QUEUED: "mediaIssue.downloadQueued",
  REPLACEMENT_IMPORTED: "mediaIssue.replacementImported",
  SEARCHING: "mediaIssue.searching",
} as const satisfies Record<MediaIssueExecutionStatus, string>;

const remediationKeys = {
  MARK_BAD: "mediaFile.markBadOnly",
  RECYCLE_AND_SEARCH: "mediaFile.markBadDeleteSearch",
} as const satisfies Record<MediaIssueRemediation, string>;

type ReviewAction = "approve" | "delete" | "reject";

const confirmationKeys = {
  delete: {
    title: "mediaIssue.deleteTitle",
    hint: "mediaIssue.deleteHint",
    confirm: "mediaIssue.deleteAndSearch",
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

export function MixedRequestQueue({
  libraries,
  status,
  reporterUserId,
  requests,
  renderRequest,
  loading,
  empty,
  registerIssueMenu,
}: {
  libraries: Pick<LibraryRecord, "id" | "name">[];
  status: MediaIssueStatus | null;
  reporterUserId: string | null;
  requests: MediaRequestRecord[];
  renderRequest: (request: MediaRequestRecord) => ReactNode;
  loading: boolean;
  empty: ReactNode;
  registerIssueMenu?: RegisterMediaIssueMenu;
}) {
  const t = useTranslate();
  const [previousPages, setPreviousPages] = useState<MediaIssue[]>([]);
  const offset = previousPages.length;
  const [{ data, fetching, error, operation }, refresh] = useQuery<{
    mediaIssueQueue: MediaIssue[];
  }>({
    query: mediaIssueQueueQuery,
    variables: {
      libraryIds: libraries.map(({ id }) => id),
      status,
      reporterUserId,
      limit: PAGE_SIZE + 1,
      offset,
    },
    pause: libraries.length === 0,
    requestPolicy: "network-only",
  });
  const page =
    operation?.variables?.offset === offset ? data?.mediaIssueQueue : undefined;
  const issues = [...previousPages, ...(page?.slice(0, PAGE_SIZE) ?? [])];
  const queue = mergeRequestQueue(requests, issues);
  const libraryNames = new Map(libraries.map(({ id, name }) => [id, name]));

  function reload() {
    if (offset > 0) setPreviousPages([]);
    else refresh({ requestPolicy: "network-only" });
  }

  return (
    <>
      {error ? (
        <ReviewError
          message={userFacingGraphQlErrorMessage(
            error,
            t("mediaIssue.reportsFailed"),
            t,
          )}
        />
      ) : null}
      {queue.map((entry) =>
        entry.kind === "request" ? (
          renderRequest(entry.record)
        ) : (
          <IssueRow
            key={`report:${entry.record.id}`}
            issue={entry.record}
            libraryName={libraryNames.get(entry.record.libraryId)}
            onReviewed={reload}
            onFailed={reload}
            registerMenu={registerIssueMenu}
          />
        ),
      )}
      {fetching ? (
        <p role="status" className="text-sm text-muted-foreground">
          {t("label.loading")}
        </p>
      ) : !loading && !error && queue.length === 0 ? (
        empty
      ) : null}
      {page && page.length > PAGE_SIZE ? (
        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="sm"
            variant="outline"
            disabled={fetching}
            onClick={() => setPreviousPages(issues)}
          >
            {t("requests.loadOlderReports")}
          </Button>
        </div>
      ) : null}
    </>
  );
}

/** A report with its actions: the file it names, then delete, reject or read it. */
function IssueRow({
  issue,
  libraryName,
  onReviewed,
  onFailed,
  registerMenu,
}: {
  issue: MediaIssue;
  libraryName?: string;
  onReviewed: () => void;
  onFailed: () => void;
  registerMenu?: RegisterMediaIssueMenu;
}) {
  const t = useTranslate();
  const dateFormat = useUiDateTimeFormat();
  const [expanded, setExpanded] = useState(false);
  const [action, setAction] = useState<ReviewAction | null>(null);
  const pending = issue.status === "PENDING";
  // A file marked bad and kept, or one whose delete failed, can still be
  // deleted.
  const deleteOffered = mediaIssueDeleteOffered(issue);
  const markOnlyRequested = pending && issue.remediation === "MARK_BAD";
  const title = issue.title?.name ?? issue.fileName ?? t("label.unknown");
  const menuEntries: ItemMenuEntry[] = [];
  if (pending) {
    menuEntries.push(
      {
        kind: "action",
        id: "mark-bad",
        label: t("mediaIssue.markBadKeepFile"),
        icon: Check,
        onSelect: () => setAction("approve"),
      },
      {
        kind: "action",
        id: "reject",
        label: t("mediaIssue.reject"),
        icon: ThumbsDown,
        onSelect: () => setAction("reject"),
      },
    );
  }
  menuEntries.push({
    kind: "action",
    id: "view-report",
    label: t(expanded ? "mediaIssue.hideReport" : "mediaIssue.viewReport"),
    icon: ScrollText,
    onSelect: () => setExpanded(!expanded),
  });
  if (deleteOffered) {
    menuEntries.push(
      { kind: "separator" },
      {
        kind: "action",
        id: "delete-and-search",
        label: t("mediaIssue.deleteAndSearch"),
        icon: Replace,
        tone: "danger",
        onSelect: () => setAction("delete"),
      },
    );
  }
  // Keeps the screen's copy of the menu as fresh as the last render.
  useEffect(() =>
    registerMenu?.(issue.id, { name: title, entries: menuEntries }),
  );

  return (
    <RequestQueueCard
      title={title}
      poster={issue.title?.posterUrl}
      background={issue.title?.backgroundUrl}
      data-ui="media-issue-row"
      data-media-issue-id={issue.id}
      className={registerMenu ? ITEM_MENU_HOLD_CLASS : undefined}
    >
      <div className="flex flex-col gap-3 xl:flex-row xl:items-start xl:justify-between">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <h2 className="break-words text-[19px] font-semibold leading-tight text-[var(--scry-ink2)]">
              {title}
            </h2>
            <RequestQueueStatus status={issue.status} />
            <Badge tone="info">{t("requests.type.report")}</Badge>
          </div>
          {issue.title ? (
            <p className="mt-1 text-xs text-[var(--scry-muted3)]">
              {issue.title.year ?? t("label.yearUnknown")}
            </p>
          ) : null}
        </div>
        <div
          data-request-actions
          className="flex flex-wrap gap-2 xl:justify-end"
        >
          {deleteOffered ? (
            <Button
              type="button"
              size="sm"
              variant={markOnlyRequested ? "secondary" : "primary"}
              data-ui="media-issue-delete"
              onClick={() => setAction("delete")}
            >
              <Replace className="h-4 w-4" aria-hidden="true" />
              {t("mediaIssue.deleteAndSearch")}
            </Button>
          ) : null}
          {pending ? (
            <Button
              type="button"
              size="sm"
              variant={markOnlyRequested ? "primary" : "secondary"}
              onClick={() => setAction("approve")}
            >
              <Check className="h-4 w-4" aria-hidden="true" />
              {t("mediaIssue.markBadKeepFile")}
            </Button>
          ) : null}
          {pending ? (
            <Button
              type="button"
              size="sm"
              variant="secondary"
              data-ui="media-issue-reject"
              onClick={() => setAction("reject")}
            >
              <ThumbsDown className="h-4 w-4" aria-hidden="true" />
              {t("mediaIssue.reject")}
            </Button>
          ) : null}
          <Button
            type="button"
            size="sm"
            variant="secondary"
            data-ui="media-issue-view-report"
            aria-expanded={expanded}
            onClick={() => setExpanded(!expanded)}
          >
            <ScrollText className="h-4 w-4" aria-hidden="true" />
            {t(expanded ? "mediaIssue.hideReport" : "mediaIssue.viewReport")}
          </Button>
        </div>
        {issue.fileName && issue.title ? (
          <p className="break-words text-sm leading-6 text-[var(--scry-muted2)]">
            {issue.fileName}
          </p>
        ) : null}
        <RequestQueueFacts>
          <RequestQueueFact
            icon={TriangleAlert}
            label={t("mediaIssue.reasonLabel")}
          >
            {t(mediaIssueReasonKey(issue.reasonCode))}
          </RequestQueueFact>
          <RequestQueueFact icon={BookOpen} label={t("nav.library")}>
            {libraryName ?? issue.libraryId}
          </RequestQueueFact>
          <RequestQueueFact
            icon={SlidersVertical}
            label={t("mediaIssue.requestedAction")}
          >
            {t(remediationKeys[issue.remediation])}
          </RequestQueueFact>
          <RequestQueueFact icon={History} label={t("requests.updated")}>
            {formatUiDateTime(issue.updatedAt, dateFormat)}
          </RequestQueueFact>
        </RequestQueueFacts>
        {issue.executionStatus !== "NONE" ? (
          <p className="text-xs text-[var(--scry-muted2)]">
            {t(executionKeys[issue.executionStatus])}
          </p>
        ) : null}
      </div>
      {expanded ? <ReportDetails issue={issue} /> : null}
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
    </RequestQueueCard>
  );
}

function ReportDetails({ issue }: { issue: MediaIssue }) {
  const t = useTranslate();
  const executionErrorKey = mediaIssueRefusalKey(issue.executionErrorCode);

  return (
    <div className="mt-3 space-y-3 border-l-2 border-[var(--scry-baccent)] pl-3">
      <dl className="grid grid-cols-1 gap-x-4 gap-y-1 text-xs sm:grid-cols-[auto_1fr]">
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
  const remove = action === "delete";
  const actionOpen = remove
    ? mediaIssueDeleteOffered(issue)
    : issue.status === "PENDING";
  const { preview, payload, loading, error, errorReason } = useDeletePreview<
    { issueId: string },
    MediaIssueRecyclePreviewPayload
  >(
    mediaIssueRecyclePreviewQuery,
    "mediaIssueRecyclePreview",
    remove ? { issueId: issue.id } : null,
    remove,
    selectMediaIssueRecyclePreview,
  );
  const hardLinkReason =
    loading || error ? null : (payload?.hardLinkReason ?? null);
  const linkedPair = hardLinkReason === MEDIA_ISSUE_HARD_LINKED_COPY_REASON;
  const deleteVariables = mediaIssueDeleteVariables(
    issue,
    loading || error ? null : preview,
    hardLinkReason,
  );
  const previewRefusalKey = mediaIssueRefusalKey(errorReason);
  const { title, hint, confirm: confirmLabel } = confirmationKeys[action];
  // Where the files go is known once the preview answers.
  const removalHint =
    payload && !loading && !error
      ? payload.permanent
        ? "mediaIssue.deletePermanentHint"
        : "mediaIssue.deleteRecycleHint"
      : null;

  async function confirm() {
    if (busy || !actionOpen || (remove && !deleteVariables)) {
      return;
    }
    setBusy(true);
    setFailure(null);
    try {
      const mutation =
        action === "delete"
          ? approveMediaIssueRecycleSearchMutation
          : action === "approve"
            ? approveMediaIssueMutation
            : rejectMediaIssueMutation;
      const { data, error: mutationError } = await client
        .mutation<Record<string, { id: string } | null>>(mutation, {
          ...(deleteVariables ?? { issueId: issue.id }),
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
      description={t(removalHint ?? hint)}
      cancelLabel={t("label.cancel")}
      confirmLabel={t(linkedPair ? "mediaIssue.deleteBothNames" : confirmLabel)}
      confirmButtonVariant={action === "approve" ? "default" : "destructive"}
      isBusy={busy}
      confirmDisabled={
        !actionOpen || (remove && (!deleteVariables || failure !== null))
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
        {issue.fileName && !remove ? (
          <p className="break-words text-sm font-medium">{issue.fileName}</p>
        ) : null}
        {remove ? (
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
            {previewRefusalKey ? (
              <ReviewError message={t(previewRefusalKey)} />
            ) : (
              <DeletePreviewSummary
                preview={preview}
                loading={loading || (!preview && !error)}
                error={error}
                typedConfirmation=""
                onTypedConfirmationChange={() => {}}
              />
            )}
          </>
        ) : null}
        {failure ? <ReviewError message={failure} /> : null}
      </div>
    </ConfirmDialog>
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
