// Relative imports so this module stays loadable by plain `node --test`.
import { formatByteCount } from "./byte-size.ts";
import { historyHoverData, historyHoverString } from "./history-hover.ts";

/**
 * One fact of an event, under the text key that names it. A value recorded as
 * a code has the key of its text; a code without one is told as it is.
 */
export type HistoryEventFact = {
  labelKey: string;
  value: string;
  valueKey?: string;
};

type EventPayload = Record<string, unknown>;

/** Where the text of a seeding event's outcome lives, by its recorded code. */
export const SEEDING_OUTCOME_KEYS: ReadonlyMap<string, string> = new Map([
  ["removed", "history.seedingOutcome.removed"],
  ["paused", "history.seedingOutcome.paused"],
  ["kept", "history.seedingOutcome.kept"],
  ["vanished", "history.seedingOutcome.vanished"],
  ["handed_off", "history.seedingOutcome.handedOff"],
]);

/** Where the text of a seeding event's reason lives, by its recorded code. */
export const SEEDING_REASON_KEYS: ReadonlyMap<string, string> = new Map([
  ["non_torrent_protocol", "history.seedingReason.notTorrent"],
  ["torrent_no_longer_in_client", "history.seedingReason.notInClient"],
  [
    "torrent_blackhole_removal_is_destructive",
    "history.seedingReason.blackhole",
  ],
  ["profile_never_remove", "queue.seeding.stateNeverRemove"],
  [
    "private_torrent_without_resolved_goals",
    "history.seedingReason.privateWithoutGoal",
  ],
  ["profile_goal_met", "queue.seeding.stateGoalMet"],
  ["torrent_gone_from_seeder", "history.seedingReason.notInClient"],
  ["profile_goal_unmet", "history.seedingReason.goalUnmet"],
  [
    "client_reports_seeding_obligation_met",
    "history.seedingReason.clientLimitMet",
  ],
  ["client_reports_unmet_seed_limit", "history.seedingReason.clientLimitUnmet"],
  [
    "no_resolved_goals_and_client_verdict_unknown",
    "history.seedingReason.noVerdict",
  ],
  ["post_import_handoff", "history.seedingReason.handedOff"],
  ["unfinished_private_torrent", "history.seedingReason.unfinishedPrivate"],
  [
    "unfinished_torrent_without_obligation",
    "history.seedingReason.unfinishedNoGoal",
  ],
  [
    "fresh_seeding_observation_unavailable",
    "history.seedingReason.stateUnavailable",
  ],
  [
    "download_client_protocol_unavailable",
    "history.seedingReason.protocolUnavailable",
  ],
  [
    "persisted_seed_goals_unavailable",
    "history.seedingReason.goalsUnavailable",
  ],
  ["removal_not_configured", "history.seedingReason.removalOff"],
]);

/** The events whose outcome and reason are the codes above. */
const SEEDING_EVENT_TYPES: ReadonlySet<string> = new Set([
  "seeding_started",
  "seeding_completed",
]);

/**
 * The payload inside an event's record. A domain event is recorded as
 * `{ type, data }`; rematch and move payloads are recorded bare, and have none.
 */
export function historyEventEnvelopeData(
  dataJson: unknown,
): EventPayload | null {
  const record = historyHoverData(dataJson);
  return typeof record?.type === "string"
    ? historyHoverData(record.data)
    : null;
}

function numberOf(data: EventPayload | null, key: string): number | null {
  const value = data?.[key];
  return typeof value === "number" && Number.isFinite(value) ? value : null;
}

function updatedPaths(data: EventPayload): string[] {
  if (!Array.isArray(data.media_updates)) return [];
  return data.media_updates.flatMap((update) => {
    const path = historyHoverString(historyHoverData(update), "path");
    return path ? [path] : [];
  });
}

/**
 * What an event's payload says beyond the event's own fields, as named facts.
 * Ids are left out, and so are codes that have no text of their own. `shownPaths` are the paths shown already.
 */
export function historyEventFacts(
  dataJson: unknown,
  shownPaths: ReadonlySet<string>,
): HistoryEventFact[] {
  const data = historyEventEnvelopeData(dataJson);
  if (data === null) return [];
  const release = historyHoverData(data.release_facts);
  const facts: HistoryEventFact[] = [];
  const add = (labelKey: string, value: string | null) => {
    if (value) facts.push({ labelKey, value });
  };

  add(
    "episode.quality",
    historyHoverString(data, "quality") ??
      historyHoverString(release, "quality"),
  );
  add("mediaInfo.releaseGroup", historyHoverString(release, "release_group"));
  const languages = release?.audio_languages;
  add(
    "requests.approvedAudioLanguages",
    Array.isArray(languages) ? languages.join(", ") : null,
  );
  const size = numberOf(data, "size_bytes") ?? numberOf(release, "size_bytes");
  add("mediaInfo.size", size === null ? null : formatByteCount(size));
  add("indexerSearch.facet.protocol", historyHoverString(release, "protocol"));
  const oldScore = numberOf(data, "old_score");
  add("scoring.previous", oldScore === null ? null : String(oldScore));
  const newScore = numberOf(data, "new_score");
  add("scoring.score", newScore === null ? null : String(newScore));
  if (SEEDING_EVENT_TYPES.has(String(historyHoverData(dataJson)?.type))) {
    const addCode = (
      labelKey: string,
      code: string | null,
      keys: ReadonlyMap<string, string>,
    ) => {
      if (code) facts.push({ labelKey, value: code, valueKey: keys.get(code) });
    };
    addCode(
      "settings.requestDecisionsColOutcome",
      historyHoverString(data, "action"),
      SEEDING_OUTCOME_KEYS,
    );
    addCode(
      "pending.colReason",
      historyHoverString(data, "reason"),
      SEEDING_REASON_KEYS,
    );
  }
  add("label.language", historyHoverString(data, "language"));
  add(
    "mediaInfo.path",
    updatedPaths(data)
      .filter((path) => !shownPaths.has(path))
      .join("\n"),
  );
  return facts;
}
