import type {
  LifecycleCandidate,
  LifecycleRuleSetRecord,
} from "../types/lifecycle-rule-sets.ts";
import {
  NO_LIFECYCLE_CANDIDATES,
  withLifecycleCandidatePage,
  type LifecycleCandidatePages,
} from "./lifecycle-candidate-pages.ts";

export type LifecycleArmingCandidate = Pick<
  LifecycleCandidate,
  "id" | "subjectKind" | "subjectLabel" | "titleName"
>;

/**
 * Enabling a destructive rule in flight. The count is the number the dialog
 * actually showed, and the same number it sends as the acknowledgement, so the
 * server's check compares against what the operator saw rather than a fresher
 * count they never read.
 */
export type PendingArming = {
  record: LifecycleRuleSetRecord;
  /** Every candidate the rule holds, listed yet or not. */
  candidateCount: number;
  pages: LifecycleCandidatePages<LifecycleArmingCandidate>;
  acknowledged: boolean;
  /** The dialog cannot be answered: its count is being read, or its answer is being sent. */
  loading: boolean;
  /** A page of the list is being read; the dialog can still be answered. */
  listLoading: boolean;
  listError: string | null;
  /**
   * Set after the server refused the acknowledgement and the dialog re-asked
   * against the count the server reported.
   */
  countChanged: boolean;
};

export function openedArming(record: LifecycleRuleSetRecord): PendingArming {
  return {
    record,
    candidateCount: 0,
    pages: NO_LIFECYCLE_CANDIDATES,
    acknowledged: false,
    loading: true,
    listLoading: false,
    listError: null,
    countChanged: false,
  };
}

/**
 * Adds a page to the list. Only the read that opens the dialog sets the count:
 * once shown, it changes when the server refuses it and not under the operator
 * as the list grows.
 */
export function withArmingPage(
  arming: PendingArming,
  page: {
    rows: readonly LifecycleArmingCandidate[];
    total: number;
    offset: number;
  },
): PendingArming {
  return {
    ...arming,
    candidateCount: arming.loading ? page.total : arming.candidateCount,
    pages: withLifecycleCandidatePage(arming.pages, page),
    loading: false,
    listLoading: false,
    listError: null,
  };
}

/** The server holds another count: ask again about that one. */
export function withRefusedArmingCount(
  arming: PendingArming,
  serverCount: number,
): PendingArming {
  return {
    ...arming,
    candidateCount: serverCount,
    acknowledged: false,
    loading: false,
    countChanged: true,
  };
}

export function armingCandidateLabel(
  candidate: LifecycleArmingCandidate,
): string {
  return candidate.subjectKind === "title"
    ? candidate.titleName
    : `${candidate.titleName} · ${candidate.subjectLabel}`;
}
