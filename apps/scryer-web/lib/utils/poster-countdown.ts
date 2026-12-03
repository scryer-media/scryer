/**
 * The lifecycle deletion countdown drawn over a poster or an episode's title
 * card, as the server sends it: the deletion day in the server's local
 * calendar, the days left when the response was built, and the server's next
 * local midnight, when that count drops by one. Only the server knows when
 * the midnight after that falls (a local day can last 23 or 25 hours), so the
 * count moves on once from what was sent, and the data is then read again.
 * This keeps the browser on the server's calendar whatever zone the browser
 * is in, so the dated poster asked for is the one pushed to media servers.
 */
export type PosterCountdown = {
  dueDate: string;
  daysLeft: number;
  rolloverAt: string;
};

// Browsers fire a longer timeout at once.
const MAX_TIMEOUT_MS = 2_147_483_647;

function rolloverMs(countdown: PosterCountdown): number | null {
  const parsed = Date.parse(countdown.rolloverAt);
  return Number.isFinite(parsed) && Number.isFinite(countdown.daysLeft)
    ? parsed
    : null;
}

/**
 * Days left at `nowMs`: as sent until the server's midnight, one fewer from
 * then until fresh data arrives. A date already reached counts as today, the
 * way the server counts it until the title is gone. `null` for a countdown
 * that cannot be read.
 */
export function posterCountdownDaysLeft(
  countdown: PosterCountdown,
  nowMs: number,
): number | null {
  const rollover = rolloverMs(countdown);
  if (rollover === null) {
    return null;
  }
  const sent = Math.trunc(countdown.daysLeft);
  return Math.max(0, nowMs < rollover ? sent : sent - 1);
}

/**
 * When the count next drops, while that is still ahead of `nowMs`. `null`
 * once it has passed: the next one is the server's to say.
 */
export function nextPosterCountdownRollover(
  countdown: PosterCountdown,
  nowMs: number,
): number | null {
  const rollover = rolloverMs(countdown);
  return rollover !== null && nowMs < rollover ? rollover : null;
}

/**
 * The countdown to draw: one read again since the page loaded, unless the
 * page's own data was built after a later midnight. `refreshed` is
 * `undefined` when nothing was read again, and `null` when the subject is no
 * longer dated.
 */
export function shownPosterCountdown(
  fromPage: PosterCountdown | null | undefined,
  refreshed: PosterCountdown | null | undefined,
): PosterCountdown | null {
  if (refreshed === undefined) {
    return fromPage ?? null;
  }
  if (refreshed === null || !fromPage) {
    return refreshed;
  }
  const pageRollover = rolloverMs(fromPage);
  const refreshedRollover = rolloverMs(refreshed);
  return pageRollover !== null &&
    (refreshedRollover === null || pageRollover > refreshedRollover)
    ? fromPage
    : refreshed;
}

/** The earliest rollover still ahead of `nowMs` among `countdowns`. */
export function earliestPosterCountdownRollover(
  countdowns: Iterable<PosterCountdown | null | undefined>,
  nowMs: number,
): number | null {
  let earliest: number | null = null;
  for (const countdown of countdowns) {
    if (!countdown) {
      continue;
    }
    const next = nextPosterCountdownRollover(countdown, nowMs);
    if (next !== null && (earliest === null || next < earliest)) {
      earliest = next;
    }
  }
  return earliest;
}

// One timer for every countdown on the page: it wakes at the earliest
// rollover any mounted countdown waits for, then advances the shared clock.
let clockMs = Date.now();
const waiting = new Map<() => void, number>();
let timer: ReturnType<typeof setTimeout> | null = null;

function reschedule() {
  if (timer !== null) {
    clearTimeout(timer);
    timer = null;
  }
  let next = Number.POSITIVE_INFINITY;
  for (const deadline of waiting.values()) {
    next = Math.min(next, deadline);
  }
  if (!Number.isFinite(next)) {
    return;
  }
  const delay = Math.min(MAX_TIMEOUT_MS, Math.max(0, next - Date.now()));
  timer = setTimeout(wake, delay);
}

function wake() {
  timer = null;
  const now = Date.now();
  const due = [...waiting].filter(([, deadline]) => deadline <= now);
  if (due.length > 0) {
    clockMs = now;
    for (const [listener] of due) {
      waiting.delete(listener);
    }
    for (const [listener] of due) {
      listener();
    }
  }
  reschedule();
}

/** The clock countdowns are drawn at. It moves only at a rollover. */
export function posterCountdownClock(): number {
  return clockMs;
}

/** Call `listener` once the clock passes `deadlineMs`. */
export function watchPosterCountdownRollover(
  deadlineMs: number,
  listener: () => void,
): () => void {
  waiting.set(listener, deadlineMs);
  reschedule();
  return () => {
    if (waiting.delete(listener)) {
      reschedule();
    }
  };
}
