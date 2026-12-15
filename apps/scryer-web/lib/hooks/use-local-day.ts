import { useEffect, useState } from "react";

import {
  localDateKey,
  msUntilNextLocalDay,
} from "@/lib/utils/episode-media-availability";

/**
 * The viewer's own calendar day, which changes at local midnight. A page left
 * open overnight then moves "Airing today" and "Not aired" on by itself. A tab
 * that was in the background re-reads the day when it is shown again, since its
 * timer may have been delayed.
 */
export function useLocalDay(): string {
  const [day, setDay] = useState(() => localDateKey(new Date()));

  useEffect(() => {
    let timer: number | undefined;
    const sync = () => {
      window.clearTimeout(timer);
      const now = new Date();
      setDay(localDateKey(now));
      // A moment past midnight, so the timer never fires on the old day.
      timer = window.setTimeout(sync, msUntilNextLocalDay(now) + 50);
    };
    const onVisible = () => {
      if (document.visibilityState === "visible") sync();
    };
    sync();
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      window.clearTimeout(timer);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, []);

  return day;
}
