import type { Translate } from "@/components/root/types";

/** How a grab's score comparison was settled, as history records it. */
export const GRAB_DECISIONS = [
  "initial",
  "upgrade",
  "manual_override",
] as const;

export type GrabDecision = (typeof GRAB_DECISIONS)[number];

const GRAB_DECISION_KEYS: Record<GrabDecision, string> = {
  initial: "history.initial",
  upgrade: "history.upgrade",
  manual_override: "scoring.manualOverride",
};

/** The server's code as a known grab decision, or `null` for any other. */
export function grabDecision(
  code: string | null | undefined,
): GrabDecision | null {
  return GRAB_DECISIONS.find((decision) => decision === code) ?? null;
}

/**
 * A grab decision in the viewer's language. A code this build does not know
 * is shown as sent.
 */
export function grabDecisionText(code: string, t: Translate): string {
  const decision = grabDecision(code);
  return decision ? t(GRAB_DECISION_KEYS[decision]) : code;
}

/**
 * The automatic-search decisions the release list treats specially. Every
 * other decision only travels with its summary.
 */
export const RELEASE_HOLD_DECISIONS = [
  "minimum_seeders",
  "movie_availability_blocked",
] as const;

export type ReleaseHoldDecision = (typeof RELEASE_HOLD_DECISIONS)[number];

/** The server's code as a decision the list acts on, or `null` for any other. */
export function releaseHoldDecision(
  code: string | null | undefined,
): ReleaseHoldDecision | null {
  return RELEASE_HOLD_DECISIONS.find((decision) => decision === code) ?? null;
}
