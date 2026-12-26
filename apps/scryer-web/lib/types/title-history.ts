export type ImportPlacement =
  | "HARD_LINK"
  | "COPY"
  | "SERVER_COPY"
  | "SYMLINK"
  | "RENAMED"
  | "ALREADY_PRESENT";

export type ImportLinkFallbackCause =
  "FAILED" | "NOT_POSSIBLE" | "UNVERIFIABLE";

export type ImportFilePlacement = {
  path: string;
  placement: ImportPlacement;
  /** Set when the file was copied after a hard link was tried. */
  linkFallback: {
    cause: ImportLinkFallbackCause;
    /** Stable disk reason code. */
    reason: string;
    osErrorCode: number | null;
  } | null;
};

export type TitleHistoryEvent = {
  scoring?: {
    candidateScore: number;
    previousScore: number | null;
    delta: number | null;
    decisionCode: string;
    /** Decision-order step that settled the comparison; null when none. */
    decidedBy?: string | null;
    entries: import("./file-score").ScoreEntry[];
    comparisons: {
      fileId: string;
      episodeIds: string[];
      previousScore: number;
      delta: number;
    }[];
  } | null;
  id: string;
  // Null for an event with no catalog title behind it: an unlinked grab is
  // recorded against the release and the indexer (FR-026).
  titleId: string | null;
  titleName: string | null;
  facet: string | null;
  /** The title's live poster, hydrated by the API; null once the title is gone. */
  posterUrl?: string | null;
  episodeId: string | null;
  episodeIds: string[];
  collectionId: string | null;
  eventType: string;
  actorKind: "USER" | "ANONYMOUS" | "SYSTEM" | null;
  actorUserId: string | null;
  actorDisplayName: string | null;
  sourceTitle: string | null;
  displayTitle: string | null;
  sourceSystem: string | null;
  sourceRef: string | null;
  sourceProvider: string | null;
  sourceHint: string | null;
  quality: string | null;
  downloadId: string | null;
  clientId: string | null;
  clientName: string | null;
  importId: string | null;
  skipReason: string | null;
  retryRequiresPassword: boolean;
  failureReasonCode?: string | null;
  /** Why a failed import could not read its source. */
  importSourceFault?: import("./import-history").ImportSourceFault | null;
  failureReason: string | null;
  blocklistReason: string | null;
  sourcePath: string | null;
  destPath: string | null;
  /** How each imported file was placed; null for other events and for
   * imports recorded before placements were. */
  filePlacements?: ImportFilePlacement[] | null;
  /** The added quality profile the event belongs to; null for the main
   * quality profile. Selected only by views that show it. */
  qualityProfile?:
    import("./title-quality-profiles").QualityProfileAssignment | null;
  dataJson: unknown;
  occurredAt: string;
  createdAt: string;
};

export type TitleHistoryPage = {
  items: TitleHistoryEvent[];
  hasMore: boolean;
};
