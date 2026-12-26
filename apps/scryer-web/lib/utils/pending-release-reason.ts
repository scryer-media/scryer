import type { Translate } from "@/components/root/types";

/**
 * The decision codes the server records on a release it holds as pending.
 * Other decision codes refuse or grab a release and never reach the list.
 */
export const PENDING_RELEASE_REASONS = [
  "pending_delay",
  "minimum_age",
  "release_age_unknown",
  "download_client_unavailable",
  "ambiguous_identity",
] as const;

export type PendingReleaseReason = (typeof PENDING_RELEASE_REASONS)[number];

const PENDING_RELEASE_REASON_KEYS: Record<PendingReleaseReason, string> = {
  pending_delay: "pending.reason.pendingDelay",
  minimum_age: "pending.reason.minimumAge",
  release_age_unknown: "pending.reason.releaseAgeUnknown",
  download_client_unavailable: "pending.reason.downloadClientUnavailable",
  ambiguous_identity: "pending.reason.ambiguousIdentity",
};

/** The server's code as a known pending reason, or `null` for any other. */
export function pendingReleaseReason(
  code: string | null,
): PendingReleaseReason | null {
  return PENDING_RELEASE_REASONS.find((reason) => reason === code) ?? null;
}

/**
 * Why a release is held, in the viewer's language. A code this build does not
 * know is shown as sent, and a release with no recorded reason shows nothing.
 */
export function pendingReleaseReasonText(
  code: string | null,
  t: Translate,
): string | null {
  const reason = pendingReleaseReason(code);
  return reason ? t(PENDING_RELEASE_REASON_KEYS[reason]) : code;
}
