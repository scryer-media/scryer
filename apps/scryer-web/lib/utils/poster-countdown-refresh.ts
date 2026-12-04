// Countdowns read again after the page loaded: when a lifecycle rule's dates
// move, and once after the server's midnight. Framework-agnostic so the
// timing can be tested with `node --test`.

import type {
  DomainEvent,
  DomainEventPredicate,
} from "../reactive/domain-event-feed.ts";
import type { PosterCountdown } from "./poster-countdown.ts";

export const LIFECYCLE_DELETION_DATES_CHANGED =
  "LIFECYCLE_DELETION_DATES_CHANGED";

/** What a countdown is drawn over. */
export type PosterCountdownSubject = "title" | "season" | "episode";

export function posterCountdownKey(
  subject: PosterCountdownSubject,
  id: string,
): string {
  return `${subject}:${id}`;
}

/**
 * The dates of some of `titleIds` may have moved. An event that names no
 * title (a rule's settings changed, or the server's midnight passed) may move
 * any of them. `titleIds` must stay the same set for as long as the predicate
 * is registered.
 */
export function lifecycleDeletionDatesChangedFor(
  titleIds: ReadonlySet<string>,
): DomainEventPredicate {
  return (event: DomainEvent) => {
    if (event.eventType !== LIFECYCLE_DELETION_DATES_CHANGED) {
      return false;
    }
    if (titleIds.size === 0) {
      return false;
    }
    const payload = event.payloadJson as
      | { data?: { title_ids?: unknown } }
      | null
      | undefined;
    const named = payload?.data?.title_ids;
    if (!Array.isArray(named) || named.length === 0) {
      return true;
    }
    return named.some(
      (titleId) => typeof titleId === "string" && titleIds.has(titleId),
    );
  };
}

// ---------------------------------------------------------------------------
// Countdowns read again, shared by every poster on the page
// ---------------------------------------------------------------------------

type Entry = { countdown: PosterCountdown | null; owners: Set<string> };

const entries = new Map<string, Entry>();
const listeners = new Set<() => void>();

function notify() {
  for (const listener of [...listeners]) {
    listener();
  }
}

/**
 * Store what `owner` read again. A subject not in `countdowns` but among
 * `keys` is no longer dated.
 */
export function storeRefreshedPosterCountdowns(
  owner: string,
  keys: Iterable<string>,
  countdowns: ReadonlyMap<string, PosterCountdown>,
) {
  let changed = false;
  for (const key of keys) {
    const countdown = countdowns.get(key) ?? null;
    const entry = entries.get(key);
    if (!entry) {
      entries.set(key, { countdown, owners: new Set([owner]) });
      changed = true;
      continue;
    }
    entry.owners.add(owner);
    if (!samePosterCountdown(entry.countdown, countdown)) {
      entry.countdown = countdown;
      changed = true;
    }
  }
  if (changed) {
    notify();
  }
}

/** Drop what `owner` read again, once no other surface shares it. */
export function forgetRefreshedPosterCountdowns(owner: string) {
  let changed = false;
  for (const [key, entry] of entries) {
    if (entry.owners.delete(owner) && entry.owners.size === 0) {
      entries.delete(key);
      changed = true;
    }
  }
  if (changed) {
    notify();
  }
}

/**
 * The countdown read again for `key`: `undefined` when it was not, `null`
 * when the subject is no longer dated. The same object until it changes.
 */
export function refreshedPosterCountdown(
  key: string,
): PosterCountdown | null | undefined {
  const entry = entries.get(key);
  return entry ? entry.countdown : undefined;
}

export function subscribeRefreshedPosterCountdowns(
  listener: () => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function samePosterCountdown(
  a: PosterCountdown | null,
  b: PosterCountdown | null,
): boolean {
  return (
    a === b ||
    (a !== null &&
      b !== null &&
      a.dueDate === b.dueDate &&
      a.daysLeft === b.daysLeft &&
      a.rolloverAt === b.rolloverAt)
  );
}

// ---------------------------------------------------------------------------
// When to read again
// ---------------------------------------------------------------------------

type Scheduler = {
  setTimeout: (handler: () => void, timeoutMs: number) => unknown;
  clearTimeout: (handle: unknown) => void;
};

/**
 * How long after the server's midnight a surface waits for the server to
 * announce it before reading its countdowns again on its own.
 */
export const POSTER_COUNTDOWN_ROLLOVER_GRACE_MS = 2 * 60 * 1000;

export type PosterCountdownRefresher = {
  /** The server says dates may have moved. */
  changed: () => void;
  /** The server's midnight at `deadlineMs` has passed. */
  rolledOver: (deadlineMs: number) => void;
  /** The tab became visible again. */
  visible: () => void;
  dispose: () => void;
};

/**
 * Reads countdowns again once per change: never while the tab is hidden (one
 * read on return instead), never twice at once, and after a midnight only
 * when no read has started since it.
 */
export function createPosterCountdownRefresher(options: {
  refresh: () => Promise<unknown> | unknown;
  isHidden: () => boolean;
  now: () => number;
  scheduler?: Scheduler;
  graceMs?: number;
}): PosterCountdownRefresher {
  const scheduler: Scheduler = options.scheduler ?? {
    setTimeout: (handler, timeoutMs) => setTimeout(handler, timeoutMs),
    clearTimeout: (handle) =>
      clearTimeout(handle as ReturnType<typeof setTimeout>),
  };
  const graceMs = options.graceMs ?? POSTER_COUNTDOWN_ROLLOVER_GRACE_MS;
  let disposed = false;
  let missedWhileHidden = false;
  let inFlight = false;
  let again = false;
  let lastStartedMs = Number.NEGATIVE_INFINITY;
  let backstop: unknown = null;

  const clearBackstop = () => {
    if (backstop !== null) {
      scheduler.clearTimeout(backstop);
      backstop = null;
    }
  };

  const run = () => {
    if (disposed) {
      return;
    }
    if (options.isHidden()) {
      missedWhileHidden = true;
      return;
    }
    if (inFlight) {
      again = true;
      return;
    }
    inFlight = true;
    lastStartedMs = options.now();
    clearBackstop();
    void Promise.resolve()
      .then(() => options.refresh())
      .catch((error: unknown) => {
        console.error("[poster-countdown] refresh failed:", error);
      })
      .finally(() => {
        inFlight = false;
        if (again) {
          again = false;
          run();
        }
      });
  };

  return {
    changed: run,
    rolledOver(deadlineMs) {
      if (disposed) {
        return;
      }
      clearBackstop();
      backstop = scheduler.setTimeout(() => {
        backstop = null;
        if (lastStartedMs < deadlineMs) {
          run();
        }
      }, graceMs);
    },
    visible() {
      if (missedWhileHidden) {
        missedWhileHidden = false;
        run();
      }
    },
    dispose() {
      disposed = true;
      clearBackstop();
    },
  };
}
