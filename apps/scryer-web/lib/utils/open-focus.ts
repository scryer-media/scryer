/**
 * Whether something that just opened may put the cursor in a text field. On a
 * touch screen that raises the on-screen keyboard over what was opened, so the
 * field waits for a tap there.
 */
export function focusesFieldOnOpen() {
  return !window.matchMedia("(pointer: coarse)").matches;
}

/**
 * Open-focus for a dialog, sheet or popover: on a touch screen the panel takes
 * the focus instead of its first field. A caller's own handler goes first and
 * decides when it prevents the default.
 */
export function focusingPanelOnTouch(handler?: (event: Event) => void) {
  return (event: Event) => {
    handler?.(event);
    if (event.defaultPrevented || focusesFieldOnOpen()) return;
    event.preventDefault();
    if (event.currentTarget instanceof HTMLElement) {
      event.currentTarget.focus({ preventScroll: true });
    }
  };
}
