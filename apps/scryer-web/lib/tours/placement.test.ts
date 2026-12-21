import assert from "node:assert/strict";
import test from "node:test";

import {
  MAX_COVERED_SHARE,
  coveredShare,
  menuScrollTop,
  spotlightRect,
  tourCardRect,
} from "./placement.ts";

const viewport = { width: 1440, height: 900 };
const card = { width: 448, height: 260 };

test("the card sits in the middle of the viewport", () => {
  assert.deepEqual(tourCardRect(viewport, card, false), {
    top: 320,
    left: 496,
    width: 448,
    height: 260,
  });
});

test("on a phone the card sits at the bottom", () => {
  const phone = { width: 375, height: 740 };
  const placed = tourCardRect(phone, { width: 343, height: 300 }, true);
  assert.deepEqual(placed, { top: 424, left: 16, width: 343, height: 300 });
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

test("the covered share says which targets the card is in the way of", () => {
  const placed = tourCardRect(viewport, card, false);
  const covered = (target: Parameters<typeof coveredShare>[1]) =>
    coveredShare(placed, target, viewport);
  const menuEntry = { top: 440, left: 12, width: 199, height: 36 };
  const longPage = { top: 208, left: 254, width: 1156, height: 4000 };
  const behindTheCard = { top: 400, left: 520, width: 300, height: 100 };
  const belowTheScreen = { top: 1200, left: 254, width: 1156, height: 100 };
  assert.equal(covered(menuEntry), 0);
  assert.ok(covered(longPage) <= MAX_COVERED_SHARE);
  assert.equal(covered(behindTheCard), 1);
  assert.equal(covered(belowTheScreen), 1);
});

test("the menu scrolls only to an entry that is not clear of its edges", () => {
  const menu = { height: 400, contentHeight: 1000, scrollTop: 0 };
  const entry = (offset: number) => ({ offset, height: 40 });
  assert.equal(menuScrollTop(entry(200), menu), 0);
  // Below the fold, and above it: the entry goes to the middle.
  assert.equal(menuScrollTop(entry(600), menu), 420);
  assert.equal(menuScrollTop(entry(300), { ...menu, scrollTop: 500 }), 120);
  // Cut by the bottom edge.
  assert.equal(menuScrollTop(entry(350), menu), 170);
  // No further than the menu's ends.
  assert.equal(menuScrollTop(entry(10), { ...menu, scrollTop: 500 }), 0);
  assert.equal(menuScrollTop(entry(960), menu), 600);
  // Asked again from where it ended, it stays.
  assert.equal(menuScrollTop(entry(960), { ...menu, scrollTop: 600 }), 600);
});

test("a menu that fits does not scroll", () => {
  assert.equal(
    menuScrollTop(
      { offset: 370, height: 30 },
      { height: 400, contentHeight: 400, scrollTop: 0 },
    ),
    0,
  );
});
