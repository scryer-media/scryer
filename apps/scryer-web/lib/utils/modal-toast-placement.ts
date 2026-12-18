/**
 * Where toasts go while a modal is open. Toasts stay above every modal so a
 * dialog's own messages are never hidden; instead they move off the modal's
 * buttons: into the clear band above or below the modal when there is one,
 * otherwise to the top of the screen, away from the footer's buttons.
 */

/** The vertical side a toaster stacks from. */
export type ToastSide = "top" | "bottom";

export type ToastPlacement = {
  side: ToastSide;
};

/** Height a toast needs to sit clear of a modal, margins included. */
export const TOAST_BAND = 96;

type VerticalRect = { top: number; bottom: number };

/**
 * The placement for a toaster that normally stacks from `preferred`, given
 * the open modal's box as laid out once its opening animation is over. With
 * no modal the toaster stays where it is.
 */
export function toastPlacementForModal(
  preferred: ToastSide,
  viewportHeight: number,
  modal: VerticalRect | null,
): ToastPlacement {
  if (!modal) {
    return { side: preferred };
  }
  const room: Record<ToastSide, number> = {
    top: modal.top,
    bottom: viewportHeight - modal.bottom,
  };
  const other: ToastSide = preferred === "top" ? "bottom" : "top";
  if (room[preferred] >= TOAST_BAND) {
    return { side: preferred };
  }
  if (room[other] >= TOAST_BAND) {
    return { side: other };
  }
  // No clear band: a modal's actions sit in its footer, so the top of the
  // screen is the side that leaves them uncovered.
  return { side: "top" };
}
