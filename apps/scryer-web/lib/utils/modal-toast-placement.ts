/**
 * Where toasts go while a modal is open. Toasts stay above every modal so a
 * dialog's own messages are never hidden; instead they move off the modal's
 * buttons: into the clear band above or below the modal when there is one,
 * otherwise to the top of the screen, away from the footer's buttons, and
 * below the modal's header and close button.
 */

/** The vertical side a toaster stacks from. */
export type ToastSide = "top" | "bottom";

export type ToastPlacement = {
  side: ToastSide;
  /** Distance of the toast stack from the top edge, when it is moved. */
  topOffset: number | null;
};

/** Height a toast needs to sit clear of a modal, margins included. */
export const TOAST_BAND = 96;
/** Space left between a moved toast and the modal's header. */
export const HEADER_GAP = 12;

type VerticalRect = { top: number; bottom: number };

/**
 * The placement for a toaster that normally stacks from `preferred`, given
 * the open modal's box as laid out once its opening animation is over, and
 * the lowest edge of its header and close button, if it has them. With no
 * modal the toaster stays where it is.
 */
export function toastPlacementForModal(
  preferred: ToastSide,
  viewportHeight: number,
  modal: VerticalRect | null,
  headerBottom: number | null,
): ToastPlacement {
  if (!modal) {
    return { side: preferred, topOffset: null };
  }
  const room: Record<ToastSide, number> = {
    top: modal.top,
    bottom: viewportHeight - modal.bottom,
  };
  const other: ToastSide = preferred === "top" ? "bottom" : "top";
  if (room[preferred] >= TOAST_BAND) {
    return { side: preferred, topOffset: null };
  }
  if (room[other] >= TOAST_BAND) {
    return { side: other, topOffset: null };
  }
  // No clear band: a modal's actions sit in its footer, so the top of the
  // screen is the side that leaves them uncovered, below the header so its
  // title and close button stay reachable.
  // The offset never pushes the stack below the band a toast needs above the
  // bottom of the screen.
  if (headerBottom === null || headerBottom <= 0) {
    return { side: "top", topOffset: null };
  }
  return {
    side: "top",
    topOffset: Math.max(
      0,
      Math.min(headerBottom + HEADER_GAP, viewportHeight - TOAST_BAND),
    ),
  };
}
