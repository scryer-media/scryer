import assert from "node:assert/strict";
import test from "node:test";

import { hasOpenOverlay } from "./remote-back.ts";

/** A page that holds exactly the elements matching the given marks. */
function page(present: readonly string[]): ParentNode {
  return {
    querySelector: (selector: string) =>
      selector.split(", ").some((each) => present.includes(each)) ? {} : null,
  } as unknown as ParentNode;
}

test("a bare page has nothing open", () => {
  assert.equal(hasOpenOverlay(page([])), false);
});

test("each kind of overlay counts as open", () => {
  for (const mark of [
    '[role="dialog"][data-state="open"]',
    '[role="alertdialog"][data-state="open"]',
    '[role="menu"][data-state="open"]',
    '[role="listbox"][data-state="open"]',
  ]) {
    assert.equal(hasOpenOverlay(page([mark])), true, mark);
  }
});

test("a tooltip on the focused control is not something to close", () => {
  assert.equal(
    hasOpenOverlay(
      page(["[data-radix-popper-content-wrapper]", '[role="tooltip"]']),
    ),
    false,
  );
});
