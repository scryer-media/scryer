import { createContext, useContext } from "react";

import type { StatusToastKind } from "@/lib/utils/status-toast";

export type GlobalStatusOptions = {
  toastId?: string;
  /** Set when the caller renders its own richer toast for the same event. */
  suppressToast?: boolean;
  /**
   * The level this status toasts at. Leave it out and the status shows no
   * toast at all, which is right only for progress notes and for a message the
   * form already shows beside the field.
   *
   * Nothing infers a level from the wording, so state it from the code path:
   * a catch block or an error result is "ERROR", the success branch is
   * "SUCCESS", and an outcome that went through with a caveat is "WARNING".
   */
  level?: StatusToastKind;
  /**
   * `false` keeps the toast out of the notification history. For messages that
   * stop mattering once read; `FORM_VALIDATION_STATUS` sets it for a form that
   * was not filled in correctly.
   */
  history?: false;
};

export type SetGlobalStatus = (
  status: string,
  options?: GlobalStatusOptions,
) => void;

export const GlobalStatusContext = createContext<SetGlobalStatus | null>(null);

export function useGlobalStatus(): SetGlobalStatus {
  const fn = useContext(GlobalStatusContext);
  if (!fn)
    throw new Error(
      "useGlobalStatus must be used within GlobalStatusContext.Provider",
    );
  return fn;
}
