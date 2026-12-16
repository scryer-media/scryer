import { useCallback } from "react";
import { useSearchParams } from "react-router";

import { OPEN_ITEM_PARAM } from "@/lib/utils/routing";

/// The item a list page was asked to open through `?open=<id>`, and a callback
/// that drops the parameter once the page has acted on it. Dropping it keeps a
/// later reload or a return through history from opening the item again.
export function useOpenItemParam(): [string | null, () => void] {
  const [searchParams, setSearchParams] = useSearchParams();
  const openId = searchParams.get(OPEN_ITEM_PARAM)?.trim() || null;
  const clear = useCallback(() => {
    setSearchParams(
      (current) => {
        if (!current.has(OPEN_ITEM_PARAM)) return current;
        const next = new URLSearchParams(current);
        next.delete(OPEN_ITEM_PARAM);
        return next;
      },
      { replace: true },
    );
  }, [setSearchParams]);
  return [openId, clear];
}
