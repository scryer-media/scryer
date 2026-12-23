/**
 * The remote's Back button, as the Android app hands it to the page.
 *
 * The app asks the page first. When something is open over the page (a
 * dialog, a sheet, a menu, a list of choices, a popover), Back closes the top
 * one and the app stays on the page. With nothing open the page answers no,
 * and the app goes one page back as before.
 *
 * Closing is done the way a keyboard does it: an Escape key press on the
 * focused element, which every overlay in the design system already obeys.
 */

/** What counts as open over the page, in the design system's own marks. */
const OPEN_OVERLAY = [
  '[role="dialog"][data-state="open"]',
  '[role="alertdialog"][data-state="open"]',
  '[role="menu"][data-state="open"]',
  '[role="listbox"][data-state="open"]',
].join(", ");

/** Whether anything is open over the page. */
export function hasOpenOverlay(root: ParentNode): boolean {
  return root.querySelector(OPEN_OVERLAY) !== null;
}

/** Closes the top overlay. False when nothing was open. */
export function closeTopOverlay(doc: Document): boolean {
  if (!hasOpenOverlay(doc)) return false;
  const target = doc.activeElement ?? doc.body;
  target.dispatchEvent(
    new KeyboardEvent("keydown", {
      key: "Escape",
      code: "Escape",
      bubbles: true,
      cancelable: true,
    }),
  );
  return true;
}

declare global {
  interface Window {
    /** Asked by the Android app on Back; true when the page used the press. */
    scryerRemoteBack?: () => boolean;
  }
}

export function installRemoteBack(): void {
  window.scryerRemoteBack = () => closeTopOverlay(document);
}
