import { useSyncExternalStore } from "react";

import {
  localDateKey,
  msUntilNextLocalDay,
} from "@/lib/utils/episode-media-availability";

let day = localDateKey(new Date());
const listeners = new Set<() => void>();
let timer: number | undefined;

function sync() {
  window.clearTimeout(timer);
  const now = new Date();
  const next = localDateKey(now);
  // A moment past midnight, so the timer never fires on the old day.
  timer = window.setTimeout(sync, msUntilNextLocalDay(now) + 50);
  if (next !== day) {
    day = next;
    for (const listener of listeners) listener();
  }
}

function onVisible() {
  if (document.visibilityState === "visible") sync();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  if (listeners.size === 1) {
    sync();
    document.addEventListener("visibilitychange", onVisible);
  }
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0) {
      window.clearTimeout(timer);
      timer = undefined;
      document.removeEventListener("visibilitychange", onVisible);
    }
  };
}

function snapshot() {
  return day;
}

/**
 * The viewer's own calendar day as YYYY-MM-DD, which changes at local
 * midnight. Every component shares one timer; a tab that was in the
 * background re-reads the day when it is shown again, since its timer may
 * have been delayed.
 */
export function useLocalDay(): string {
  return useSyncExternalStore(subscribe, snapshot, snapshot);
}
