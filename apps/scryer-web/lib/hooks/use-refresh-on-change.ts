import { useCallback, useEffect, useRef, useState } from "react";

import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";

function pageVisible(): boolean {
  return (
    typeof document === "undefined" || document.visibilityState === "visible"
  );
}

/**
 * Reads once at the start, again each time the server says the data changed,
 * and once on return to the tab. A hidden tab holds no subscription and reads
 * nothing. Changes that arrive during a read are answered by one more read
 * after it, so reads never overlap and the last one is the newest.
 */
export function useRefreshOnChange({
  subscription,
  requestKey,
  refresh,
  concerns,
}: {
  /** A subscription that carries no data, only that something changed. */
  subscription: string;
  requestKey: string;
  refresh: () => Promise<void>;
  /** When given, a ring it does not accept reads nothing. */
  concerns?: (result: unknown) => boolean;
}) {
  const [visible, setVisible] = useState(pageVisible);
  const refreshRef = useRef(refresh);
  const concernsRef = useRef(concerns);
  const readingRef = useRef(false);
  const againRef = useRef(false);

  useEffect(() => {
    refreshRef.current = refresh;
    concernsRef.current = concerns;
  });

  useEffect(() => {
    const onVisibility = () => setVisible(pageVisible());
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  }, []);

  const read = useCallback(async () => {
    if (readingRef.current) {
      againRef.current = true;
      return;
    }
    readingRef.current = true;
    try {
      do {
        againRef.current = false;
        await refreshRef.current();
      } while (againRef.current);
    } finally {
      readingRef.current = false;
    }
  }, []);

  useDeferredWsSubscription<unknown>({
    enabled: visible,
    requestKey,
    request: { query: subscription },
    startDelayMs: 0,
    onStart: () => void read(),
    onNext: (result) => {
      if (concernsRef.current && !concernsRef.current(result)) return;
      void read();
    },
    onError(error) {
      console.error(`[${requestKey}] subscription error:`, error);
    },
  });
}
