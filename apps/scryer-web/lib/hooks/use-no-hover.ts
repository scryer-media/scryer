import { useSyncExternalStore } from "react";

const NO_HOVER_QUERY = "(hover: none)";

function subscribe(onChange: () => void) {
  const query = window.matchMedia(NO_HOVER_QUERY);
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}

/** Whether nothing can be hovered here, as on a phone or tablet. */
export function useNoHover(): boolean {
  return useSyncExternalStore(
    subscribe,
    () => window.matchMedia(NO_HOVER_QUERY).matches,
    () => false,
  );
}
