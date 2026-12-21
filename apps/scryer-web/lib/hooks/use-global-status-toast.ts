import { createElement, useCallback, useRef } from "react";
import { toast } from "@/components/ui/sonner";

import type {
  GlobalStatusOptions,
  SetGlobalStatus,
} from "@/lib/context/global-status-context";
import { normalizeGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { resolveStatusToastLevel } from "@/lib/utils/status-toast";

type UseGlobalStatusToastOptions = {
  dedupeMs?: number;
};

const DEFAULT_DEDUPE_MS = 1200;

export function useGlobalStatusToast(
  setGlobalStatus: SetGlobalStatus,
  { dedupeMs = DEFAULT_DEDUPE_MS }: UseGlobalStatusToastOptions = {},
) {
  const lastToastRef = useRef({
    key: "",
    at: 0,
  });

  return useCallback(
    (rawStatus: string, options?: GlobalStatusOptions) => {
      setGlobalStatus(rawStatus);

      if (options?.suppressToast) {
        return;
      }

      const toastLevel = resolveStatusToastLevel(rawStatus, options);
      if (!toastLevel) {
        return;
      }

      const displayStatus =
        normalizeGraphQlErrorMessage(rawStatus) || rawStatus.trim();

      const now = Date.now();
      const key = `${toastLevel}:${displayStatus.trim()}`;
      if (
        lastToastRef.current.key === key &&
        now - lastToastRef.current.at < dedupeMs
      ) {
        return;
      }

      const toastMessage = displayStatus;
      const content = options?.toastId
        ? createElement("span", { id: options.toastId }, toastMessage)
        : toastMessage;
      // The stable id lives on the rendered span only. Handing it to sonner as
      // the toast id re-uses one toast slot across saves: a dismissal sonner
      // still has in flight for the previous toast (its exit runs on a deferred
      // frame) then lands on the freshly created one, which vanishes within a
      // frame or two and never gets read. Fresh sonner ids keep every toast
      // independent while the span id stays a stable DOM contract.
      const toastOptions = {};

      if (toastLevel === "SUCCESS") {
        toast.success(content, toastOptions);
      } else if (toastLevel === "ERROR") {
        toast.error(content, toastOptions);
      } else {
        toast.warning(content, toastOptions);
      }

      lastToastRef.current = { key, at: now };
    },
    [dedupeMs, setGlobalStatus],
  );
}
