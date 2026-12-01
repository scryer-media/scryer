/**
 * The lifecycle deletion countdown drawn over a title's poster, as the server
 * sends it: the deletion day in the server's local calendar, the days left
 * when the response was built, and the server's next local midnight, when
 * that count drops by one. Counting from `rolloverAt` keeps the browser on the
 * server's calendar whatever zone the browser is in, so the band agrees with
 * the posters pushed to media servers.
 */
export type PosterCountdown = {
  dueDate: string;
  daysLeft: number;
  rolloverAt: string;
};

const DAY_MS = 24 * 60 * 60 * 1000;
// Browsers fire a longer timeout at once.
const MAX_TIMEOUT_MS = 2_147_483_647;

/** Server midnights passed between the response and `nowMs`. */
function rolloversPassed(rolloverMs: number, nowMs: number): number {
  return nowMs < rolloverMs ? 0 : 1 + Math.floor((nowMs - rolloverMs) / DAY_MS);
}

function rolloverMs(countdown: PosterCountdown): number | null {
  const parsed = Date.parse(countdown.rolloverAt);
  return Number.isFinite(parsed) && Number.isFinite(countdown.daysLeft)
    ? parsed
    : null;
}

/**
 * Days left at `nowMs`. A date already reached counts as today, the way the
 * server counts it until the title is gone. `null` for a countdown that
 * cannot be read.
 */
export function posterCountdownDaysLeft(
  countdown: PosterCountdown,
  nowMs: number,
): number | null {
  const rollover = rolloverMs(countdown);
  if (rollover === null) {
    return null;
  }
  return Math.max(
    0,
    Math.trunc(countdown.daysLeft) - rolloversPassed(rollover, nowMs),
  );
}

/** When the count next drops, at or after `nowMs`. */
export function nextPosterCountdownRollover(
  countdown: PosterCountdown,
  nowMs: number,
): number | null {
  const rollover = rolloverMs(countdown);
  if (rollover === null) {
    return null;
  }
  return rollover + rolloversPassed(rollover, nowMs) * DAY_MS;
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
