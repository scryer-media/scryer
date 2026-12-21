import test from "node:test";
import assert from "node:assert/strict";
import {
  HEADER_GAP,
  TOAST_BAND,
  toastPlacementForModal,
} from "./modal-toast-placement.ts";

test("with no modal open the toaster keeps its side", () => {
  assert.deepEqual(toastPlacementForModal("bottom", 800, null, null), {
    side: "bottom",
    topOffset: null,
  });
});

test("a modal with room below or above leaves toasts in that clear band", () => {
  const small = { top: 250, bottom: 550 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, small, 300), {
    side: "bottom",
    topOffset: null,
  });
  // A modal that reaches the bottom moves bottom toasts to the top band.
  const low = { top: 300, bottom: 790 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, low, 360), {
    side: "top",
    topOffset: null,
  });
});

test("a modal that fills the screen sends toasts to the top, below its header", () => {
  const tall = { top: 16, bottom: 784 };
  for (const preferred of ["top", "bottom"] as const) {
    assert.deepEqual(toastPlacementForModal(preferred, 800, tall, 80), {
      side: "top",
      topOffset: 80 + HEADER_GAP,
    });
  }
  // A full-height sheet starts at the top edge.
  const sheet = { top: 0, bottom: 800 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, sheet, 64), {
    side: "top",
    topOffset: 64 + HEADER_GAP,
  });
  // Without a header or close button the stack keeps the screen's own offset.
  assert.deepEqual(toastPlacementForModal("bottom", 800, tall, null), {
    side: "top",
    topOffset: null,
  });
});

test("a header reaching the bottom never pushes toasts off the screen", () => {
  const tall = { top: 0, bottom: 800 };
  for (const headerBottom of [790, 800, 5000]) {
    const placement = toastPlacementForModal("bottom", 800, tall, headerBottom);
    assert.equal(placement.side, "top");
    assert.equal(placement.topOffset, 800 - TOAST_BAND);
  }
  // A viewport shorter than a toast keeps the stack at the top edge.
  assert.equal(
    toastPlacementForModal("bottom", 60, { top: 0, bottom: 60 }, 50).topOffset,
    0,
  );
});
