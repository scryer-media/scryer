/**
 * Shift+click range selection for every list of checkboxes in the app.
 *
 * One document listener serves all lists, so no list wires anything up: a
 * shift+click (or Shift+Space) on a checkbox gives every checkbox between it
 * and the previously clicked one the state the click just gave it. Each
 * checkbox in the range is clicked, so it runs its own handler and obeys its
 * own rules.
 *
 * The range is the checkboxes that sit at the same depth under the nearest
 * common ancestor of the two ends, which is what makes them rows of one list
 * and leaves a list's other controls alone. Disabled checkboxes are skipped.
 * With no earlier click, or one whose checkbox has left the page, a
 * shift+click is a plain click.
 */

const CHECKBOX = 'input[type="checkbox"], [role="checkbox"]';
const DISABLED = ':disabled, [aria-disabled="true"], [data-disabled]';

function isChecked(box: Element): boolean {
  return box instanceof HTMLInputElement
    ? box.checked
    : box.getAttribute("aria-checked") === "true";
}

function checkboxOf(target: EventTarget | null): Element | null {
  return target instanceof Element ? target.closest(CHECKBOX) : null;
}

function commonAncestor(first: Element, second: Element): Element | null {
  let node: Element | null = first.parentElement;
  while (node !== null && !node.contains(second)) {
    node = node.parentElement;
  }
  return node;
}

function depthBelow(ancestor: Element, node: Element): number {
  let depth = 0;
  let current: Element | null = node;
  while (current !== null && current !== ancestor) {
    depth += 1;
    current = current.parentElement;
  }
  return depth;
}

/**
 * The checkboxes from `anchor` to `clicked` inclusive, in document order,
 * that belong to the same list. Empty when the two are not rows of one list.
 */
export function checkboxesInRange(
  anchor: Element,
  clicked: Element,
): Element[] {
  const root = commonAncestor(anchor, clicked);
  if (root === null) {
    return [];
  }
  const depth = depthBelow(root, clicked);
  if (depthBelow(root, anchor) !== depth) {
    return [];
  }
  const all = Array.from(root.querySelectorAll(CHECKBOX));
  const from = all.indexOf(anchor);
  const to = all.indexOf(clicked);
  if (from < 0 || to < 0) {
    return [];
  }
  return all
    .slice(Math.min(from, to), Math.max(from, to) + 1)
    .filter(
      (box) =>
        box.tagName === clicked.tagName &&
        depthBelow(root, box) === depth &&
        !box.matches(DISABLED),
    );
}

/** Starts range selection on `doc`; the returned function stops it. */
export function installShiftClickRange(doc: Document = document): () => void {
  let anchor: WeakRef<Element> | null = null;
  let applying = false;

  // A shift+press would otherwise select the page text between two clicks.
  const onMouseDown = (event: MouseEvent) => {
    if (event.shiftKey && checkboxOf(event.target) !== null) {
      event.preventDefault();
    }
  };

  const onClick = (event: MouseEvent) => {
    if (applying) {
      return;
    }
    const clicked = checkboxOf(event.target);
    if (clicked === null) {
      return;
    }
    const previous = anchor?.deref() ?? null;
    anchor = new WeakRef(clicked);
    if (
      !event.shiftKey ||
      previous === null ||
      previous === clicked ||
      !previous.isConnected
    ) {
      return;
    }
    const range = checkboxesInRange(previous, clicked);
    // After this click has been handled, so the clicked box shows its new state.
    window.setTimeout(() => {
      const wanted = isChecked(clicked);
      applying = true;
      try {
        for (const box of range) {
          if (box !== clicked && box.isConnected && isChecked(box) !== wanted) {
            (box as HTMLElement).click();
          }
        }
      } finally {
        applying = false;
      }
    }, 0);
  };

  doc.addEventListener("mousedown", onMouseDown, true);
  doc.addEventListener("click", onClick, true);
  return () => {
    doc.removeEventListener("mousedown", onMouseDown, true);
    doc.removeEventListener("click", onClick, true);
  };
}
