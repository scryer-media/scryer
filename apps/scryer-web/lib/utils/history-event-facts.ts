// Relative imports so this module stays loadable by plain `node --test`.
import { formatByteCount } from "./byte-size.ts";
import { historyHoverData, historyHoverString } from "./history-hover.ts";

/** One fact of an event, under the text key that names it. */
export type HistoryEventFact = { labelKey: string; value: string };

type EventPayload = Record<string, unknown>;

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
 * Ids and codes are left out. `shownPaths` are the paths shown already.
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
  add("label.language", historyHoverString(data, "language"));
  add(
    "mediaInfo.path",
    updatedPaths(data)
      .filter((path) => !shownPaths.has(path))
      .join("\n"),
  );
  return facts;
}
