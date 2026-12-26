/** The least height an on-screen keyboard takes; browser bars take less. */
const KEYBOARD_MIN_HEIGHT = 120;

type ViewportSizes = {
  layoutHeight: number;
  visibleHeight: number;
  visibleTop: number;
  zoom: number;
};

/**
 * The strip of the page an on-screen keyboard leaves in view, or null while
 * no keyboard is up. A page zoomed by pinching also sees less of itself, so a
 * zoomed page never counts.
 */
export function stripAboveKeyboard({
  layoutHeight,
  visibleHeight,
  visibleTop,
  zoom,
}: ViewportSizes): { top: number; height: number } | null {
  if (Math.abs(zoom - 1) > 0.05) return null;
  if (layoutHeight - visibleHeight < KEYBOARD_MIN_HEIGHT) return null;
  return {
    top: Math.max(0, Math.round(visibleTop)),
    height: Math.round(visibleHeight),
  };
}

const LAYER_SELECTOR =
  '[data-slot="dialog-content"], [data-slot="sheet-content"]';

function revealFocusedField() {
  const field = document.activeElement;
  if (field instanceof HTMLElement && field.closest(LAYER_SELECTOR)) {
    field.scrollIntoView({ block: "nearest" });
  }
}

/**
 * Tells the styles where the visible strip is while an on-screen keyboard is
 * up, so dialogs and sheets stay inside it, and keeps the focused field of
 * one in view. The browser shrinks only the visual viewport for a keyboard,
 * so page layout alone never hears of it.
 */
export function trackKeyboardViewport() {
  const viewport = window.visualViewport;
  if (!viewport || !window.matchMedia("(pointer: coarse)").matches) return;
  const root = document.documentElement;
  let shown = "";
  const update = () => {
    const strip = stripAboveKeyboard({
      layoutHeight: root.clientHeight,
      visibleHeight: viewport.height,
      visibleTop: viewport.offsetTop,
      zoom: viewport.scale,
    });
    const next = strip ? `${strip.top}/${strip.height}` : "";
    if (next === shown) return;
    shown = next;
    if (!strip) {
      root.removeAttribute("data-keyboard");
      return;
    }
    root.style.setProperty("--visible-top", `${strip.top}px`);
    root.style.setProperty("--visible-height", `${strip.height}px`);
    root.setAttribute("data-keyboard", "open");
    revealFocusedField();
  };
  viewport.addEventListener("resize", update);
  viewport.addEventListener("scroll", update);
  document.addEventListener("focusin", () => {
    if (shown) revealFocusedField();
  });
  update();
}
