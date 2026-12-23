import type {
  PendingReleaseItem,
  ReleaseDecisionCode,
  ReleaseDecisionItem,
  WantedItem,
} from "../types/wanted.ts";
import { wantedDecisionCode } from "./wanted-decision-code.ts";

/** Codes only a held release that was dropped carries; the UI shows them as sent. */
export const HELD_RELEASE_DECISION_CODES = [
  "WANTED_ITEM_MISSING",
  "PENDING_RELEASE_REJECTED",
  "PENDING_RELEASE_PROCESSING_ERROR",
  "GRABBED_OVERLAP_RETIRED",
] as const;

/**
 * The stored code a typed decision names. A decision the server could not
 * type, or one this build does not know, keeps the string that was sent.
 */
export function storedDecisionCode<T extends string | null>(
  decision: ReleaseDecisionCode | null | undefined,
  sent: T,
): string | T {
  return wantedDecisionCode(decision?.toLowerCase()) ?? sent;
}

export function wantedItemsFromWire(
  items: readonly WantedItem[] | null | undefined,
): WantedItem[] {
  return (items ?? []).map((item) => {
    const latest = item.latestReleaseDecision;
    return latest
      ? {
          ...item,
          latestReleaseDecision: {
            ...latest,
            decisionCode: storedDecisionCode(
              latest.decision,
              latest.decisionCode,
            ),
          },
        }
      : item;
  });
}

export function releaseDecisionsFromWire(
  items: readonly ReleaseDecisionItem[] | null | undefined,
): ReleaseDecisionItem[] {
  return (items ?? []).map((item) => ({
    ...item,
    decisionCode: storedDecisionCode(item.decision, item.decisionCode),
  }));
}

export function pendingReleasesFromWire(
  items: readonly PendingReleaseItem[] | null | undefined,
): PendingReleaseItem[] {
  return (items ?? []).map((item) => ({
    ...item,
    lastDecisionCode: storedDecisionCode(
      item.lastDecision,
      item.lastDecisionCode,
    ),
  }));
}
