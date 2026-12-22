import assert from "node:assert/strict";
import { test } from "node:test";

import {
  menuPointFor,
  movedPastSlop,
  pointOutside,
  wantsNativeMenu,
} from "./item-menu.ts";

const ITEM = { left: 100, top: 200, width: 300, height: 40 };

test("a pointer inside the item opens the menu where it is", () => {
  assert.deepEqual(menuPointFor({ x: 250, y: 220 }, ITEM), { x: 250, y: 220 });
  assert.equal(pointOutside({ x: 250, y: 220 }, ITEM), false);
});

test("a keyboard request opens the menu just inside the item", () => {
  assert.deepEqual(menuPointFor({ x: 0, y: 0 }, ITEM), { x: 124, y: 220 });
  assert.equal(pointOutside({ x: 0, y: 0 }, ITEM), true);
});

test("a small item is entered at its middle", () => {
  const small = { left: 10, top: 10, width: 20, height: 16 };
  assert.deepEqual(menuPointFor({ x: 0, y: 0 }, small), { x: 20, y: 18 });
});

test("a drifting finger still holds; a moving one does not", () => {
  assert.equal(movedPastSlop({ x: 0, y: 0 }, { x: 6, y: 6 }), false);
  assert.equal(movedPastSlop({ x: 0, y: 0 }, { x: 0, y: 11 }), true);
});

test("the browser keeps its menu for shift, fields, links and selections", () => {
  const none = {
    shiftKey: false,
    onEditable: false,
    onLink: false,
    onSelectedText: false,
  };
  assert.equal(wantsNativeMenu(none), false);
  for (const key of Object.keys(none) as (keyof typeof none)[]) {
    assert.equal(wantsNativeMenu({ ...none, [key]: true }), true, key);
  }
});
