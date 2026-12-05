import type { HistoryEpisodeDisplay } from "../utils/history-episodes.ts";
import type { DeletePreview } from "./delete-preview.ts";

export type MediaIssueRemediation = "MARK_BAD" | "RECYCLE_AND_SEARCH";

/** The recycle preview, and why its file's other name changes the choice. */
export type MediaIssueRecyclePreviewPayload = {
  preview: DeletePreview;
  hardLinkReason: string | null;
  /** The recycle bin is turned off, so the files are deleted for good. */
  permanent: boolean;
};

export type MediaIssueReason =
  | "corrupted"
  | "wrong_content"
  | "wrong_language"
  | "audio_out_of_sync"
  | "poor_quality"
  | "other";

export type MediaIssueStatus = "PENDING" | "APPROVED" | "REJECTED" | "CANCELED";

export type MediaIssueExecutionStatus =
  | "NONE"
  | "BLOCKED"
  | "RECYCLING"
  | "RECYCLE_FAILED"
  | "NO_ELIGIBLE_RELEASE"
  | "DOWNLOAD_QUEUED"
  | "REPLACEMENT_IMPORTED"
  | "SEARCHING";

export type MediaIssue = {
  id: string;
  libraryId: string;
  title: {
    name: string;
    year: number | null;
    posterUrl: string | null;
    backgroundUrl: string | null;
  } | null;
  /** The reported file's name without its folder. */
  fileName: string | null;
  affectedEpisodes: HistoryEpisodeDisplay[];
  reasonCode: string;
  remediation: MediaIssueRemediation;
  authorizedRemediation: MediaIssueRemediation | null;
  status: MediaIssueStatus;
  executionStatus: MediaIssueExecutionStatus;
  executionErrorCode: string | null;
  details: string | null;
  createdAt: string;
  updatedAt: string;
};
