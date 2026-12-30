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

/** The toasts on screen for each stable id, so a caller can take them down. */
const openToasts = new Map<string, Set<string | number>>();

function forgetToast(toastId: string, id: string | number) {
  const open = openToasts.get(toastId);
  open?.delete(id);
  if (open?.size === 0) {
    openToasts.delete(toastId);
  }
}

/** Takes down every toast shown with this `toastId`, once it no longer applies. */
export function dismissGlobalStatusToast(toastId: string) {
  for (const id of openToasts.get(toastId) ?? []) {
    toast.dismiss(id);
  }
  openToasts.delete(toastId);
}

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
      const toastId = options?.toastId;
      const toastOptions = {
        ...(options?.history === false ? { history: false as const } : {}),
        ...(toastId
          ? {
              onDismiss: (closed: { id: string | number }) =>
                forgetToast(toastId, closed.id),
              onAutoClose: (closed: { id: string | number }) =>
                forgetToast(toastId, closed.id),
            }
          : {}),
      };

      const shown =
        toastLevel === "SUCCESS"
          ? toast.success(content, toastOptions)
          : toastLevel === "ERROR"
            ? toast.error(content, toastOptions)
            : toast.warning(content, toastOptions);
      if (toastId) {
        const open = openToasts.get(toastId) ?? new Set<string | number>();
        openToasts.set(toastId, open.add(shown));
      }

      lastToastRef.current = { key, at: now };
    },
    [dedupeMs, setGlobalStatus],
  );
}
