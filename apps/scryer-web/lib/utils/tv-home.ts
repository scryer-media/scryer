import type { WithRun } from "./calendar-episode-runs.ts";
import {
  tvCalendarDays,
  type TvCalendarEntry,
  type TvCalendarRange,
} from "./tv-calendar.ts";

/** Cards in the home screen's row of what comes out next. */
export const TV_COMING_UP = 12;

export type TvComingUp<T> = { day: string; entry: WithRun<T> };

/** The first entries of the calendar, earliest first, each with its day. */
export function tvComingUp<T extends TvCalendarEntry>(
  entries: readonly T[],
  range: TvCalendarRange,
  shown: (titleFacet: string) => boolean,
  limit: number = TV_COMING_UP,
): TvComingUp<T>[] {
  const cards: TvComingUp<T>[] = [];
  for (const day of tvCalendarDays(entries, range, shown, limit)) {
    for (const entry of day.entries) {
      if (cards.length >= limit) return cards;
      cards.push({ day: day.key, entry });
    }
  }
  return cards;
}

/**
 * Where the view starts when the remote is on part `focused` of a screen: at
 * the top of the earliest part that still leaves the focused one whole. So no
 * part is ever cut by the top edge, and what came before stays in view while
 * it fits. `end` is where the focused part ends, in the pixels of `tops`.
 */
export function tvTopPart(
  tops: readonly number[],
  end: number,
  focused: number,
  viewport: number,
): number {
  for (let part = 0; part < focused; part += 1) {
    if (end - tops[part] <= viewport) return part;
  }
  return focused;
}
