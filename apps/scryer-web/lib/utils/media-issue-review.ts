import type { DeletePreview } from "../types/delete-preview.ts";
import type { MediaIssue, MediaIssueReason } from "../types/media-issues.ts";

type QueueIdentity = { id: string; createdAt: string };

export function mergeRequestQueue<
  Request extends QueueIdentity,
  Report extends QueueIdentity,
>(requests: readonly Request[], reports: readonly Report[]) {
  const distinctReports = new Map(reports.map((report) => [report.id, report]));
  return [
    ...requests.map((record) => ({ kind: "request" as const, record })),
    ...Array.from(distinctReports.values(), (record) => ({
      kind: "report" as const,
      record,
    })),
  ].sort(
    (left, right) =>
      Date.parse(right.record.createdAt) - Date.parse(left.record.createdAt),
  );
}

/** The preview's reason when the reported file's only other name is its
 * download copy: the confirm then deletes both names, or is cancelled. */
export const MEDIA_ISSUE_HARD_LINKED_COPY_REASON =
  "MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY";

type DeleteEligibility = Pick<
  MediaIssue,
  "status" | "authorizedRemediation" | "executionStatus"
>;

/**
 * Whether an operator can confirm delete-and-search for the report: one
 * still pending, one already marked bad and kept, or one whose confirmed
 * delete failed. What the reporter asked for does not limit the operator.
 */
export function mediaIssueDeleteOffered(issue: DeleteEligibility): boolean {
  if (issue.status === "PENDING") return true;
  if (issue.status !== "APPROVED") return false;
  return (
    (issue.authorizedRemediation === "MARK_BAD" &&
      issue.executionStatus === "BLOCKED") ||
    (issue.authorizedRemediation === "RECYCLE_AND_SEARCH" &&
      issue.executionStatus === "RECYCLE_FAILED")
  );
}

export function mediaIssueDeleteVariables(
  issue: Pick<MediaIssue, "id"> & DeleteEligibility,
  preview: Pick<DeletePreview, "fingerprint" | "mediaCount"> | null,
  hardLinkReason: string | null = null,
) {
  if (!mediaIssueDeleteOffered(issue)) return null;
  const confirmation = mediaRecycleConfirmation(preview, hardLinkReason);
  return confirmation ? { issueId: issue.id, ...confirmation } : null;
}

/**
 * What confirms a bad-file delete preview: its fingerprint, and the choice
 * to delete both names of a file hard-linked to its download copy. `null`
 * while the preview is missing or shows anything but the file and at most
 * that copy.
 */
export function mediaRecycleConfirmation(
  preview: Pick<DeletePreview, "fingerprint" | "mediaCount"> | null,
  hardLinkReason: string | null = null,
) {
  const linkedPair = hardLinkReason === MEDIA_ISSUE_HARD_LINKED_COPY_REASON;
  if (
    // The reported file, and at most its copy in the download folder.
    !preview ||
    preview.mediaCount < 1 ||
    preview.mediaCount > 2 ||
    // A reason this client does not know is never confirmed.
    (hardLinkReason !== null && !linkedPair) ||
    (linkedPair && preview.mediaCount !== 2) ||
    !preview.fingerprint.trim()
  ) {
    return null;
  }
  return {
    previewFingerprint: preview.fingerprint,
    ...(linkedPair ? { recycleBothNames: true } : {}),
  };
}

export const MEDIA_ISSUE_REASONS = [
  "corrupted",
  "wrong_content",
  "wrong_language",
  "audio_out_of_sync",
  "poor_quality",
  "other",
] as const satisfies readonly MediaIssueReason[];

const mediaIssueReasonKeys = {
  corrupted: "mediaIssue.reason.corrupted",
  wrong_content: "mediaIssue.reason.wrongContent",
  wrong_language: "mediaIssue.reason.wrongLanguage",
  audio_out_of_sync: "mediaIssue.reason.audioOutOfSync",
  poor_quality: "mediaIssue.reason.poorQuality",
  other: "mediaIssue.reason.other",
} as const satisfies Record<MediaIssueReason, string>;

/** The label key for a report reason; an unknown reason reads as `other`. */
export function mediaIssueReasonKey(reason: string): string {
  return Object.hasOwn(mediaIssueReasonKeys, reason)
    ? mediaIssueReasonKeys[reason as MediaIssueReason]
    : mediaIssueReasonKeys.other;
}

const mediaIssueRefusalKeys: Readonly<Record<string, string>> = {
  MEDIA_REMEDIATION_NOT_AVAILABLE: "mediaIssue.remediationUnavailable",
  MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION:
    "mediaIssue.reportedFileChanged",
  MEDIA_SOURCE_CHANGED_DURING_INSPECTION: "mediaIssue.reportedFileChanged",
  LIBRARY_RECYCLE_BIN_PATH_UNSAFE: "mediaIssue.recycleBinUnavailable",
  MEDIA_RECYCLE_FAILED: "mediaIssue.deleteFailed",
  MEDIA_RECYCLE_HARDLINKED_FILE: "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE",
  MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY:
    "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY",
  FS_SAFETY_NETWORK_SHARE_LINK_COUNT_UNKNOWN:
    "error.reason.FS_SAFETY_NETWORK_SHARE_LINK_COUNT_UNKNOWN",
  MEDIA_RECYCLE_UNSUPPORTED_PLATFORM:
    "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM",
  MEDIA_DETAILS_TOO_LONG: "error.reason.MEDIA_DETAILS_TOO_LONG",
  MEDIA_REASON_REQUIRES_DETAILS: "error.reason.MEDIA_REASON_REQUIRES_DETAILS",
  MEDIA_REASON_UNKNOWN: "error.reason.MEDIA_REASON_UNKNOWN",
};

/** The message key for a bad-file refusal code, or `undefined` for a code
 * this client does not know. */
export function mediaIssueRefusalKey(
  reason: string | null | undefined,
): string | undefined {
  return reason && Object.hasOwn(mediaIssueRefusalKeys, reason)
    ? mediaIssueRefusalKeys[reason]
    : undefined;
}
