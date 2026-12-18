/**
 * Where toasts go while a modal is open. Toasts stay above every modal so a
 * dialog's own messages are never hidden; instead they move off the modal's
 * buttons: into the clear band above or below the modal when there is one,
 * otherwise just above the modal's footer.
 */

/** The vertical side a toaster stacks from. */
export type ToastSide = "top" | "bottom";

export type ToastPlacement = {
  side: ToastSide;
  /** Distance of the toast stack from the bottom edge, when it is moved. */
  bottomOffset: number | null;
};

/** Height a toast needs to sit clear of a modal, margins included. */
export const TOAST_BAND = 96;
/** Space left between a moved toast and the modal's footer. */
export const FOOTER_GAP = 12;

type VerticalRect = { top: number; bottom: number };

/**
 * The placement for a toaster that normally stacks from `preferred`, given
 * the open modal's box and the top of its footer, if it has one. With no
 * modal the toaster stays where it is.
 */
export function toastPlacementForModal(
  preferred: ToastSide,
  viewportHeight: number,
  modal: VerticalRect | null,
  footerTop: number | null,
): ToastPlacement {
  if (!modal) {
    return { side: preferred, bottomOffset: null };
  }
  const room: Record<ToastSide, number> = {
    top: modal.top,
    bottom: viewportHeight - modal.bottom,
  };
  const other: ToastSide = preferred === "top" ? "bottom" : "top";
  if (room[preferred] >= TOAST_BAND) {
    return { side: preferred, bottomOffset: null };
  }
  if (room[other] >= TOAST_BAND) {
    return { side: other, bottomOffset: null };
  }
  if (footerTop !== null) {
    return {
      side: "bottom",
      bottomOffset: Math.max(0, viewportHeight - footerTop) + FOOTER_GAP,
    };
  }
  return { side: preferred, bottomOffset: null };
}
