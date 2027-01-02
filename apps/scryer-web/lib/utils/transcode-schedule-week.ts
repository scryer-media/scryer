import {
  SCHEDULE_WEEKDAYS,
  type ScheduleWeekdayValue,
} from "../types/scripts.ts";

/** One window's stretch of one day, in minutes from midnight; end is exclusive. */
export type DaySegment = { start: number; end: number };

/** The windows a schedule's week chart draws: start and end as `HH:MM`. */
export type WeekWindow = {
  days: readonly ScheduleWeekdayValue[];
  startLocal: string;
  endLocal: string;
};

const DAY_MINUTES = 24 * 60;

function minutesOf(value: string): number | null {
  const match = /^(\d{1,2}):(\d{2})/.exec(value);
  if (!match) return null;
  const hours = Number(match[1]);
  const minutes = Number(match[2]);
  if (hours > 23 || minutes > 59) return null;
  return hours * 60 + minutes;
}

/**
 * The stretches of each weekday the windows cover, for the schedule's week
 * chart. A window whose end is not after its start runs past midnight and
 * continues on the next day (Sunday continues on Monday); the same start and
 * end covers a full 24 hours from the start, so 00:00 to 00:00 is the whole
 * day and 09:15 to 09:15 runs into 09:15 the next day. Overlapping stretches of a day are merged, and
 * each day's list is in time order. A window with an unreadable time draws
 * nothing.
 */
export function transcodeWeekSegments(
  windows: readonly WeekWindow[],
): Record<ScheduleWeekdayValue, DaySegment[]> {
  const raw = new Map<ScheduleWeekdayValue, DaySegment[]>(
    SCHEDULE_WEEKDAYS.map((day) => [day, []]),
  );
  for (const window of windows) {
    const start = minutesOf(window.startLocal);
    const end = minutesOf(window.endLocal);
    if (start === null || end === null) continue;
    for (const day of new Set(window.days)) {
      const today = raw.get(day);
      if (!today) continue;
      if (end > start) {
        today.push({ start, end });
      } else {
        today.push({ start, end: DAY_MINUTES });
        if (end > 0) {
          const next =
            SCHEDULE_WEEKDAYS[
              (SCHEDULE_WEEKDAYS.indexOf(day) + 1) % SCHEDULE_WEEKDAYS.length
            ];
          raw.get(next)?.push({ start: 0, end });
        }
      }
    }
  }
  const out = {} as Record<ScheduleWeekdayValue, DaySegment[]>;
  for (const day of SCHEDULE_WEEKDAYS) {
    const sorted = (raw.get(day) ?? []).sort(
      (a, b) => a.start - b.start || a.end - b.end,
    );
    const merged: DaySegment[] = [];
    for (const segment of sorted) {
      const last = merged[merged.length - 1];
      if (last && segment.start <= last.end) {
        last.end = Math.max(last.end, segment.end);
      } else {
        merged.push({ ...segment });
      }
    }
    out[day] = merged;
  }
  return out;
}

/** Whether two window lists name the same days and times, in the same order. */
export function sameWeekWindows(
  a: readonly WeekWindow[],
  b: readonly WeekWindow[],
): boolean {
  return (
    a.length === b.length &&
    a.every(
      (window, index) =>
        window.startLocal === b[index].startLocal &&
        window.endLocal === b[index].endLocal &&
        window.days.length === b[index].days.length &&
        window.days.every((day, at) => day === b[index].days[at]),
    )
  );
}

/**
 * The windows the editor shows once a save returns. When the editor still
 * holds the windows that were sent, it takes the saved ones; when it holds
 * other windows, such as unsaved edits while only the pause switch was saved,
 * it keeps them.
 */
export function windowsAfterSave<W extends WeekWindow>(
  current: W[],
  sent: readonly WeekWindow[],
  saved: W[],
): W[] {
  return sameWeekWindows(current, sent) ? saved : current;
}

/** A segment's left edge and width as percentages of the day. */
export function segmentPercent(segment: DaySegment): {
  left: number;
  width: number;
} {
  return {
    left: (segment.start / DAY_MINUTES) * 100,
    width: ((segment.end - segment.start) / DAY_MINUTES) * 100,
  };
}

/**
 * The earliest time one of the schedules says it changes; null when none
 * does.
 */
export function nextScheduleChange(
  schedules: readonly { changesAt: string | null }[],
): string | null {
  let earliest: { at: number; value: string } | null = null;
  for (const { changesAt } of schedules) {
    if (!changesAt) continue;
    const at = Date.parse(changesAt);
    if (!Number.isFinite(at)) continue;
    if (!earliest || at < earliest.at) earliest = { at, value: changesAt };
  }
  return earliest?.value ?? null;
}
