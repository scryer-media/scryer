import {
  episodeNumberLabel,
  groupEpisodeRuns,
  type CalendarRunEpisode,
  type WithRun,
} from "./calendar-episode-runs.ts";
import { TV_APP_ROOT, TV_CALENDAR_SEGMENT } from "./tv-app.ts";

/** Where what is coming up is listed. */
export const TV_CALENDAR_PATH = `${TV_APP_ROOT}/${TV_CALENDAR_SEGMENT}`;

/** Days listed, today included. */
export const TV_CALENDAR_DAYS = 14;

/** Rows drawn at most; days are kept whole, so the last one may pass it. */
export const TV_CALENDAR_ROWS = 200;

/** A date as the calendar query takes it, in the viewer's own time zone. */
export function tvDayKey(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

/** The local day a key names, at noon so no clock change moves it. */
export function tvDayDate(key: string): Date | null {
  const [year, month, day] = key.slice(0, 10).split("-").map(Number);
  if (!year || !month || !day) return null;
  return new Date(year, month - 1, day, 12);
}

export type TvCalendarRange = {
  startDate: string;
  endDate: string;
  /** The day after `startDate`. */
  nextDate: string;
};

export function tvCalendarRange(now: Date): TvCalendarRange {
  const at = (days: number) =>
    tvDayKey(new Date(now.getFullYear(), now.getMonth(), now.getDate() + days));
  return {
    startDate: at(0),
    endDate: at(TV_CALENDAR_DAYS - 1),
    nextDate: at(1),
  };
}

export type TvCalendarDayName = "today" | "tomorrow" | "later";

export function tvCalendarDayName(
  key: string,
  range: TvCalendarRange,
): TvCalendarDayName {
  if (key === range.startDate) return "today";
  return key === range.nextDate ? "tomorrow" : "later";
}

export type TvCalendarEntry = CalendarRunEpisode & {
  id: string;
  titleName: string;
};

export type TvCalendarDay<T> = { key: string; entries: WithRun<T>[] };

/**
 * The entries of the range by day, earliest first, each day by title. Entries
 * without a date, outside the range, or of a kind `shown` turns down are left
 * out, and a season released in one go reads as one entry.
 */
export function tvCalendarDays<T extends TvCalendarEntry>(
  entries: readonly T[],
  range: TvCalendarRange,
  shown: (titleFacet: string) => boolean,
  rows: number = TV_CALENDAR_ROWS,
): TvCalendarDay<T>[] {
  const byDay = new Map<string, T[]>();
  for (const entry of entries) {
    const key = entry.airDate?.slice(0, 10);
    if (!key || key < range.startDate || key > range.endDate) continue;
    if (!shown(entry.titleFacet)) continue;
    const day = byDay.get(key);
    if (day) day.push(entry);
    else byDay.set(key, [entry]);
  }
  const days: TvCalendarDay<T>[] = [];
  let drawn = 0;
  for (const key of [...byDay.keys()].sort()) {
    if (drawn >= rows) break;
    const grouped = groupEpisodeRuns(byDay.get(key) ?? []).sort(
      (a, b) =>
        a.titleName.localeCompare(b.titleName) ||
        Number(a.seasonNumber) - Number(b.seasonNumber) ||
        Number(a.episodeNumber) - Number(b.episodeNumber),
    );
    drawn += grouped.length;
    days.push({ key, entries: grouped });
  }
  return days;
}

/** What the server says about an episode's file. */
export const TV_MEDIA_STATES = [
  "AVAILABLE",
  "PENDING_SCAN",
  "SCAN_FAILED",
  "REVIEW_REQUIRED",
  "MISSING",
] as const;
export type TvMediaState = (typeof TV_MEDIA_STATES)[number];

export function tvMediaState(value: string): TvMediaState | null {
  return (TV_MEDIA_STATES as readonly string[]).includes(value)
    ? (value as TvMediaState)
    : null;
}

/** Whether an entry, with every episode of its run, is ready to watch. */
export function tvCalendarReady(states: readonly string[]): boolean {
  if (states.length === 0) return false;
  return states.every((value) => {
    const state = tvMediaState(value);
    if (state === null) return false;
    switch (state) {
      case "AVAILABLE":
        return true;
      case "PENDING_SCAN":
      case "SCAN_FAILED":
      case "REVIEW_REQUIRED":
      case "MISSING":
        return false;
    }
  });
}

/** A show's season as the calendar needs it: enough to find it by number. */
export type TvSeasonPlace = {
  id: string;
  collectionType: string;
  collectionIndex: string;
};

/** The id of the season an episode belongs to; null when it is not listed. */
export function tvSeasonIdFor(
  seasons: readonly TvSeasonPlace[],
  seasonNumber: string | null,
): string | null {
  const wanted = seasonNumber?.trim() ? Number(seasonNumber) : NaN;
  if (!Number.isInteger(wanted)) return null;
  const match = seasons.find((season) =>
    wanted === 0
      ? season.collectionType === "SPECIALS"
      : season.collectionType === "SEASON" &&
        Number(season.collectionIndex) === wanted,
  );
  return match?.id ?? null;
}

/** `S2E5`, `S2E5-7` for a run, `E5` without a season; null without a number. */
export function tvEpisodeCode<T extends CalendarRunEpisode>(
  entry: WithRun<T>,
): string | null {
  const number = episodeNumberLabel(entry);
  if (!number) return null;
  return entry.seasonNumber ? `S${entry.seasonNumber}E${number}` : `E${number}`;
}
