import type { HELD_RELEASE_DECISION_CODES } from "../utils/release-decision-wire.ts";
import type { WantedDecisionCode } from "../utils/wanted-decision-code.ts";
import type { MovieAvailabilityRecord } from "./titles";
import type { QualityProfileAssignment } from "./title-quality-profiles";

export type WantedMediaType = "MOVIE" | "EPISODE" | "SERIES_MOVIE";
export type WantedStatus = "WANTED" | "GRABBED" | "PAUSED" | "COMPLETED";
export type ConvergenceState =
  "QUEUED" | "SEARCHING" | "CONVERGED" | "DEFERRED";
export type RecencyLane = "HOT" | "COLD";
export type WantedKind = "MISSING" | "CUTOFF_UPGRADE" | "AWAITING_AVAILABILITY";
export type PendingReleaseStatus =
  | "WAITING"
  | "STANDBY"
  | "PROCESSING"
  | "GRABBED"
  | "SUPERSEDED"
  | "EXPIRED"
  | "DISMISSED"
  | "NEEDS_REVIEW";

/** Why a stored release decision or a held release ended up as it did. */
export type ReleaseDecisionCode =
  Uppercase<WantedDecisionCode> | (typeof HELD_RELEASE_DECISION_CODES)[number];

export type WantedItem = {
  id: string;
  titleId: string;
  titleName: string | null;
  titleSlug: string | null;
  titleFacet: string | null;
  libraryId: string | null;
  libraryName: string | null;
  librarySlug: string | null;
  episodeId: string | null;
  collectionId: string | null;
  seasonNumber: string | null;
  episodeNumber: string | null;
  mediaType: WantedMediaType;
  lastSearchAt: string | null;
  status: WantedStatus;
  sourceProvider: string | null;
  currentScore: number | null;
  latestReleaseDecision?: {
    /** Null for a code the server does not know. */
    decision?: ReleaseDecisionCode | null;
    decisionCode: string;
    createdAt: string;
  } | null;
  standbyCount: number;
  /** The quality profile the item searches for. */
  qualityProfile?: QualityProfileAssignment | null;
  mismatchRecoveryEligible?: boolean;
  convergenceState: ConvergenceState;
  indexersCovered: number;
  indexersRouted: number;
  recencyLane: RecencyLane;
  createdAt: string;
  updatedAt: string;
  /**
   * Why automatic search is waiting on this movie, when it is. Null for
   * every scope search acts on; the Wanted query selects only what the row
   * shows.
   */
  movieAvailability?: Pick<
    MovieAvailabilityRecord,
    "status" | "effectiveDate" | "estimated" | "reason"
  > | null;
};

// Progress snapshot of the server-side interactive acquisition-search job
// — survives navigation/refresh, polled by id.
export type AcquisitionSearchJob = {
  id: string;
  state: "RUNNING" | "COMPLETED" | "CANCELLED" | "FAILED";
  total: number;
  processed: number;
  grabbedCount: number;
  failedCount: number;
  currentTitle: string | null;
  startedAt: string;
  finishedAt: string | null;
};

export type PendingReleaseItem = {
  id: string;
  wantedItemId: string;
  titleId: string;
  releaseTitle: string;
  releaseUrl: string | null;
  releaseSizeBytes: number | null;
  releaseScore: number;
  scoringLogJson: unknown;
  indexerSource: string | null;
  publishedAt: string | null;
  seeders: number | null;
  addedAt: string;
  delayUntil: string;
  /** Null when there is none, or for a code the server does not know. */
  lastDecision?: ReleaseDecisionCode | null;
  lastDecisionCode: string | null;
  role: "PRIMARY" | "FALLBACK";
  status: PendingReleaseStatus;
  /** The quality profile the release is held for; selected only by the
   * pending releases list. */
  qualityProfile?: QualityProfileAssignment | null;
};

export type ReleaseDecisionItem = {
  id: string;
  wantedItemId: string;
  titleId: string;
  releaseTitle: string;
  releaseUrl: string | null;
  releaseSizeBytes: number | null;
  /** Null for a code the server does not know. */
  decision?: ReleaseDecisionCode | null;
  decisionCode: string;
  candidateScore: number;
  currentScore: number | null;
  scoreDelta: number | null;
  explanationJson: unknown;
  /** Decision-order step that settled the comparison; null when none. */
  decidedBy?: string | null;
  createdAt: string;
};

export type TitleAcquisitionDiagnostics = {
  recentDecisions: ReleaseDecisionItem[];
  decisionCounts: { code: string; count: number }[];
  wantedStatusCounts: { status: WantedStatus; count: number }[];
  pendingReleaseCounts: { status: PendingReleaseStatus; count: number }[];
  mismatchRecoveryEligibleCount: number;
  latestDecisionAt: string | null;
  latestWantedSearchAt: string | null;
};
