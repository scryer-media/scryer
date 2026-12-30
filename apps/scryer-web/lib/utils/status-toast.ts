export type StatusToastKind = "SUCCESS" | "ERROR" | "WARNING";

/**
 * The status options for a form that was not filled in correctly: an error the
 * person sees at once and corrects, so the notification history leaves it out.
 */
export const FORM_VALIDATION_STATUS = {
  level: "ERROR",
  history: false,
} as const satisfies { level: StatusToastKind; history: false };

/**
 * The level a status toasts at: the one its caller stated, or none.
 *
 * The wording is never consulted. The code raising a status knows whether it
 * is reporting a failure, a success or a caveat; the sentence does not, in
 * English or in any other locale, and a server message can say anything. A
 * status raised without a level is deliberately silent (progress notes, and
 * messages the form already shows). An empty status never toasts.
 */
export function resolveStatusToastLevel(
  message: string,
  options?: { level?: StatusToastKind },
): StatusToastKind | null {
  if (!message.trim()) {
    return null;
  }
  return options?.level ?? null;
}
