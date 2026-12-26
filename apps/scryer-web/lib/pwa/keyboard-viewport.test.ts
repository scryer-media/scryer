import assert from "node:assert/strict";
import test from "node:test";

import { stripAboveKeyboard } from "./keyboard-viewport.ts";

const page = { layoutHeight: 812, visibleTop: 0, zoom: 1 };

test("a keyboard leaves the strip above it", () => {
  assert.deepEqual(
    stripAboveKeyboard({ ...page, visibleHeight: 476.4, visibleTop: 30.6 }),
    { top: 31, height: 476 },
  );
});

test("browser bars and an unobstructed page are not a keyboard", () => {
  assert.equal(stripAboveKeyboard({ ...page, visibleHeight: 812 }), null);
  assert.equal(stripAboveKeyboard({ ...page, visibleHeight: 720 }), null);
});

test("a pinch-zoomed page is not a keyboard", () => {
  assert.equal(
    stripAboveKeyboard({ ...page, visibleHeight: 406, zoom: 2 }),
    null,
  );
});
