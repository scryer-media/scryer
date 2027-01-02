import { useEffect, useRef } from "react";

/** The longest delay a browser timer holds, about 24.8 days. */
const MAX_TIMER_MS = 2_147_483_647;
/** How long after the change time to read again. */
const CHANGE_GRACE_MS = 1_000;

/**
 * Calls `refresh` once, just after the time given. A hidden tab calls it when
 * it is shown again; nothing polls.
 */
export function useRefreshAt(at: string | null, refresh: () => Promise<void>) {
  const refreshRef = useRef(refresh);
  useEffect(() => {
    refreshRef.current = refresh;
  });

  useEffect(() => {
    if (!at) return;
    const time = Date.parse(at);
    if (!Number.isFinite(time)) return;
    const delay = Math.max(0, time - Date.now()) + CHANGE_GRACE_MS;
    if (delay > MAX_TIMER_MS) return;
    let due = false;
    const onDue = () => {
      if (document.hidden) {
        due = true;
        return;
      }
      void refreshRef.current();
    };
    const onVisible = () => {
      if (!due || document.hidden) return;
      due = false;
      void refreshRef.current();
    };
    const timer = window.setTimeout(onDue, delay);
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      window.clearTimeout(timer);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [at]);
}
