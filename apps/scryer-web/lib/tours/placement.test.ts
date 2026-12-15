import assert from "node:assert/strict";
import test from "node:test";

import {
  TOUR_VIEWPORT_MARGIN,
  cardHides,
  spotlightRect,
  tourCardRect,
} from "./placement.ts";

const viewport = { width: 1440, height: 900 };
const card = { width: 448, height: 260 };

test("the card sits at the bottom middle of the viewport", () => {
  assert.deepEqual(tourCardRect(viewport, card), {
    top: 900 - TOUR_VIEWPORT_MARGIN - 260,
    left: 496,
    width: 448,
    height: 260,
  });
});

test("a spotlight is its target grown by the padding", () => {
  assert.deepEqual(
    spotlightRect({ top: 100, left: 200, width: 300, height: 40 }, viewport),
    { top: 94, left: 194, width: 312, height: 52 },
  );
});

test("a spotlight on a target longer than the screen stays on screen", () => {
  const spot = spotlightRect(
    { top: 200, left: 224, width: 1216, height: 4000 },
    viewport,
  );
  assert.ok(spot);
  assert.equal(spot.top, 194);
  assert.ok(spot.top + spot.height < viewport.height);
  assert.ok(spot.left + spot.width < viewport.width);
});

test("a target off screen has no spotlight", () => {
  assert.equal(
    spotlightRect({ top: 77, left: 1460, width: 320, height: 800 }, viewport),
    null,
  );
});

test("the card hides a target only when most of it is behind the card", () => {
  const placed = tourCardRect(viewport, card);
  const sidebarEntry = { top: 800, left: 12, width: 199, height: 36 };
  const longPage = { top: 208, left: 254, width: 1156, height: 4000 };
  const lowSection = { top: 560, left: 686, width: 730, height: 240 };
  const nearTheTop = { top: 120, left: 686, width: 730, height: 240 };
  assert.equal(cardHides(placed, sidebarEntry), false);
  assert.equal(cardHides(placed, longPage), false);
  assert.equal(cardHides(placed, lowSection), true);
  assert.equal(cardHides(placed, nearTheTop), false);
});
