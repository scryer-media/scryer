/**
 * The codes a release decision on a wanted item can carry. The values are the
 * stored wire strings. The last five were written by earlier releases and
 * still appear on stored decisions.
 */
export const WANTED_DECISION_CODES = [
  "eligible",
  "parse_ambiguous",
  "parse_unparseable",
  "numbering_pack_unresolved",
  "title_mismatch",
  "episode_mismatch",
  "episode_not_monitored",
  "episode_availability_blocked",
  "acquisition_paused",
  "acquisition_state_unavailable",
  "category_mismatch",
  "ambiguous_identity",
  "quality_blocked",
  "negative_score",
  "upgrade_rejected",
  "cutoff_reached",
  "proper_for_old_file",
  "already_active",
  "queued_better_or_equal",
  "queued_item_blocks_upgrade",
  "held_for_other_profile",
  "db_blocklisted",
  "pending_delay",
  "minimum_age",
  "release_age_unknown",
  "protocol_disabled",
  "download_client_unavailable",
  "download_source_gone",
  "repack_group_mismatch",
  "minimum_seeders",
  "movie_availability_blocked",
  "pack_below_missing_threshold",
  "subtitles_only",
  "anime_numbering_ambiguous",
  "episodic_release_for_movie",
  "title_year_mismatch",
  "pack_for_single_episode",
  "accept_initial",
  "accept_upgrade",
  "reject_insufficient_delta",
  "reject_cooldown",
  "reject_not_allowed",
] as const;

export type WantedDecisionCode = (typeof WANTED_DECISION_CODES)[number];

export type WantedDecisionTone = "neutral" | "success" | "warning" | "danger";

type WantedDecisionPresentation = {
  tone: WantedDecisionTone;
  labelKey: string;
};

const PRESENTATION: Record<WantedDecisionCode, WantedDecisionPresentation> = {
  eligible: { tone: "success", labelKey: "wanted.decision.eligible" },
  parse_ambiguous: {
    tone: "neutral",
    labelKey: "wanted.decision.parseAmbiguous",
  },
  parse_unparseable: {
    tone: "neutral",
    labelKey: "wanted.decision.parseUnparseable",
  },
  numbering_pack_unresolved: {
    tone: "neutral",
    labelKey: "wanted.decision.numberingPackUnresolved",
  },
  title_mismatch: { tone: "danger", labelKey: "wanted.decision.titleMismatch" },
  episode_mismatch: {
    tone: "danger",
    labelKey: "wanted.decision.episodeMismatch",
  },
  episode_not_monitored: {
    tone: "neutral",
    labelKey: "wanted.decision.episodeNotMonitored",
  },
  episode_availability_blocked: {
    tone: "neutral",
    labelKey: "wanted.decision.episodeAvailabilityBlocked",
  },
  acquisition_paused: {
    tone: "neutral",
    labelKey: "wanted.decision.acquisitionPaused",
  },
  acquisition_state_unavailable: {
    tone: "neutral",
    labelKey: "wanted.decision.acquisitionStateUnavailable",
  },
  category_mismatch: {
    tone: "danger",
    labelKey: "wanted.decision.categoryMismatch",
  },
  ambiguous_identity: {
    tone: "danger",
    labelKey: "wanted.decision.ambiguousIdentity",
  },
  quality_blocked: {
    tone: "danger",
    labelKey: "wanted.decision.qualityBlocked",
  },
  negative_score: {
    tone: "neutral",
    labelKey: "wanted.decision.negativeScore",
  },
  upgrade_rejected: {
    tone: "warning",
    labelKey: "wanted.decision.upgradeRejected",
  },
  cutoff_reached: {
    tone: "neutral",
    labelKey: "wanted.decision.cutoffReached",
  },
  proper_for_old_file: {
    tone: "neutral",
    labelKey: "wanted.decision.properForOldFile",
  },
  already_active: {
    tone: "neutral",
    labelKey: "wanted.decision.alreadyActive",
  },
  queued_better_or_equal: {
    tone: "neutral",
    labelKey: "wanted.decision.queuedBetterOrEqual",
  },
  queued_item_blocks_upgrade: {
    tone: "neutral",
    labelKey: "wanted.decision.queuedItemBlocksUpgrade",
  },
  held_for_other_profile: {
    tone: "neutral",
    labelKey: "wanted.decision.heldForOtherProfile",
  },
  db_blocklisted: { tone: "neutral", labelKey: "history.blocklisted" },
  pending_delay: { tone: "warning", labelKey: "wanted.decision.pendingDelay" },
  minimum_age: { tone: "neutral", labelKey: "pending.reason.minimumAge" },
  release_age_unknown: {
    tone: "neutral",
    labelKey: "pending.reason.releaseAgeUnknown",
  },
  protocol_disabled: {
    tone: "neutral",
    labelKey: "wanted.decision.protocolDisabled",
  },
  download_client_unavailable: {
    tone: "warning",
    labelKey: "pending.reason.downloadClientUnavailable",
  },
  download_source_gone: {
    tone: "neutral",
    labelKey: "wanted.decision.downloadSourceGone",
  },
  repack_group_mismatch: {
    tone: "danger",
    labelKey: "wanted.decision.repackGroupMismatch",
  },
  minimum_seeders: {
    tone: "neutral",
    labelKey: "wanted.decision.minimumSeeders",
  },
  movie_availability_blocked: {
    tone: "neutral",
    labelKey: "wanted.decision.movieAvailabilityBlocked",
  },
  pack_below_missing_threshold: {
    tone: "neutral",
    labelKey: "wanted.decision.packBelowMissingThreshold",
  },
  subtitles_only: {
    tone: "neutral",
    labelKey: "wanted.decision.subtitlesOnly",
  },
  anime_numbering_ambiguous: {
    tone: "neutral",
    labelKey: "wanted.decision.animeNumberingAmbiguous",
  },
  episodic_release_for_movie: {
    tone: "danger",
    labelKey: "wanted.decision.episodicReleaseForMovie",
  },
  title_year_mismatch: {
    tone: "danger",
    labelKey: "wanted.decision.titleYearMismatch",
  },
  pack_for_single_episode: {
    tone: "neutral",
    labelKey: "wanted.decision.packForSingleEpisode",
  },
  accept_initial: {
    tone: "success",
    labelKey: "wanted.decision.acceptInitial",
  },
  accept_upgrade: {
    tone: "success",
    labelKey: "wanted.decision.acceptUpgrade",
  },
  reject_insufficient_delta: {
    tone: "danger",
    labelKey: "wanted.decision.rejectInsufficientDelta",
  },
  reject_cooldown: {
    tone: "warning",
    labelKey: "wanted.decision.rejectCooldown",
  },
  reject_not_allowed: {
    tone: "danger",
    labelKey: "wanted.decision.rejectNotAllowed",
  },
};

/** The decision code a wire value names, or null for one the UI does not know. */
export function wantedDecisionCode(
  code: string | null | undefined,
): WantedDecisionCode | null {
  return WANTED_DECISION_CODES.find((value) => value === code) ?? null;
}

/** The badge tone of a decision; an unknown code is neutral. */
export function wantedDecisionTone(code: string): WantedDecisionTone {
  const known = wantedDecisionCode(code);
  return known ? PRESENTATION[known].tone : "neutral";
}

/** A decision in words; a code this build does not know is shown as sent. */
export function wantedDecisionText(
  code: string,
  t: (key: string) => string,
): string {
  const known = wantedDecisionCode(code);
  return known ? t(PRESENTATION[known].labelKey) : code;
}
