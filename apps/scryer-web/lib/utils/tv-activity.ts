/** What the TV lists once a download is done with, and how it reads. */

/** Finished rows read at once. */
export const TV_FINISHED_LIMIT = 12;

/** How a download ended, as the history query is asked for it. */
export const TV_FINISHED_EVENTS = [
  "IMPORTED",
  "IMPORT_FAILED",
  "DOWNLOAD_FAILED",
] as const;
export type TvFinishedEvent = (typeof TV_FINISHED_EVENTS)[number];

const FINISHED_BY_CODE: ReadonlyMap<string, TvFinishedEvent> = new Map(
  // History rows name their event in lower case.
  TV_FINISHED_EVENTS.map((event) => [event.toLowerCase(), event]),
);

/** The event a history row names; null for one this build does not know. */
export function tvFinishedEvent(eventType: string): TvFinishedEvent | null {
  return FINISHED_BY_CODE.get(eventType) ?? null;
}

export const TV_FINISHED_KEYS: Readonly<Record<TvFinishedEvent, string>> = {
  IMPORTED: "history.imported",
  IMPORT_FAILED: "history.importFailed",
  DOWNLOAD_FAILED: "history.downloadFailed",
};

export function tvFinishedTone(event: TvFinishedEvent): "done" | "bad" {
  switch (event) {
    case "IMPORTED":
      return "done";
    case "IMPORT_FAILED":
    case "DOWNLOAD_FAILED":
      return "bad";
  }
}

/** The history the TV reads: the newest endings, one row per import. */
export const TV_FINISHED_FILTER = {
  eventTypes: TV_FINISHED_EVENTS,
  groupByEvent: true,
  limit: TV_FINISHED_LIMIT,
  offset: 0,
} as const;

/** Whether a download that was running is no longer in the list. */
export function tvSomethingEnded(
  before: readonly string[],
  now: readonly string[],
): boolean {
  const running = new Set(now);
  return before.some((id) => !running.has(id));
}

/** Whether a moment falls on the viewer's own today. */
export function tvIsToday(value: string, now: Date): boolean {
  const at = new Date(value);
  return (
    at.getFullYear() === now.getFullYear() &&
    at.getMonth() === now.getMonth() &&
    at.getDate() === now.getDate()
  );
}
