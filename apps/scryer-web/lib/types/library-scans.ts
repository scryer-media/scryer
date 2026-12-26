import type { Facet, LibraryScanSummary } from "./titles";

export const libraryScanStatusValues = [
  "DISCOVERING",
  "RUNNING",
  "COMPLETED",
  "CANCELED",
  "WARNING",
  "FAILED",
] as const;

export type LibraryScanStatus = (typeof libraryScanStatusValues)[number];

export const libraryScanModeValues = ["FULL", "ADDITIVE", "UNKNOWN"] as const;
export type LibraryScanMode = (typeof libraryScanModeValues)[number];

export type LibraryScanPhaseProgress = {
  total: number;
  completed: number;
  failed: number;
};

export type LibraryScanProgress = {
  sessionId: string;
  /** Null when the scan names a facet this build does not know. */
  facet: Facet | null;
  libraryId?: string | null;
  mode: LibraryScanMode;
  status: LibraryScanStatus;
  startedAt: string;
  updatedAt: string;
  foundTitles: number;
  titleMatchTotalKnown: boolean;
  hydrationTotalKnown: boolean;
  mediaAnalysisTotalKnown: boolean;
  titleMatchProgress: LibraryScanPhaseProgress;
  hydrationProgress: LibraryScanPhaseProgress;
  mediaAnalysisProgress: LibraryScanPhaseProgress;
  summary?: LibraryScanSummary | null;
  warningMessage?: string | null;
  /** The reason code of what ended a failed scan. */
  failureReason?: string | null;
};
