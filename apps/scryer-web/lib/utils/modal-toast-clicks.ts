/**
 * Toasts render outside every modal, so a click in one is an outside click to
 * an open dialog or sheet. These helpers keep that click from closing it.
 */

/** Sonner's toaster list; every toast and its buttons are inside it. */
export const TOASTER_SELECTOR = "[data-sonner-toaster]";

type OutsideEvent = CustomEvent<{ originalEvent: Event }>;

/** Whether an outside interaction of a modal started inside a toast. */
export function startedInToast(event: OutsideEvent): boolean {
  const target = event.detail.originalEvent.target as {
    closest?: (selector: string) => unknown;
  } | null;
  return typeof target?.closest === "function"
    ? Boolean(target.closest(TOASTER_SELECTOR))
    : false;
}

/**
 * Wraps a modal's outside-interaction handler so a click in a toast never
 * closes the modal; any other outside interaction goes to `handler` as before.
 */
export function ignoringToasts<Outside extends OutsideEvent>(
  handler?: (event: Outside) => void,
): (event: Outside) => void {
  return (event) => {
    if (startedInToast(event)) {
      event.preventDefault();
      return;
    }
    handler?.(event);
  };
}
