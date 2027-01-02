import { ERROR_REASON_KEYS } from "../graphql/error-message.ts";

/** Reasons of a blocked rename plan item that are not GraphQL error reasons. */
const RENAME_BLOCKED_REASON_KEYS: Readonly<Record<string, string>> = {
  quality_profile_names_unavailable:
    "rename.blocked.qualityProfileNamesUnavailable",
};

/** Why a rename plan leaves an item alone. */
const RENAME_SKIP_REASON_KEYS: Readonly<Record<string, string>> = {
  RENAME_EPISODE_TYPE_UNKNOWN: "rename.blocked.episodeTypeUnknown",
  RENAME_EPISODE_OUTSIDE_ORDER: "rename.blocked.episodeOutsideOrder",
};

/**
 * The copy for why a plan does not rename an item. Undefined for an item it
 * does rename and for a code without copy, which stays silent.
 */
export function renamePlanItemReasonKey(item: {
  writeAction?: string | null;
  reasonCode?: string | null;
}): string | undefined {
  if (!item.reasonCode) return undefined;
  switch (item.writeAction) {
    case "error":
      return (
        RENAME_BLOCKED_REASON_KEYS[item.reasonCode] ??
        ERROR_REASON_KEYS[item.reasonCode]
      );
    case "skip":
      return RENAME_SKIP_REASON_KEYS[item.reasonCode];
    default:
      return undefined;
  }
}
