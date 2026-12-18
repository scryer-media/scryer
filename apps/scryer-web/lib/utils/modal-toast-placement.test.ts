import test from "node:test";
import assert from "node:assert/strict";
import { FOOTER_GAP, toastPlacementForModal } from "./modal-toast-placement.ts";

test("with no modal open the toaster keeps its side", () => {
  assert.deepEqual(toastPlacementForModal("bottom", 800, null, null), {
    side: "bottom",
    bottomOffset: null,
  });
});

test("a modal with room below or above leaves toasts in that clear band", () => {
  const small = { top: 250, bottom: 550 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, small, 500), {
    side: "bottom",
    bottomOffset: null,
  });
  // A modal that reaches the bottom moves bottom toasts to the top band.
  const low = { top: 300, bottom: 790 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, low, 740), {
    side: "top",
    bottomOffset: null,
  });
});

test("a modal that fills the screen gets its toasts just above its footer", () => {
  const tall = { top: 16, bottom: 784 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, tall, 720), {
    side: "bottom",
    bottomOffset: 80 + FOOTER_GAP,
  });
  assert.deepEqual(toastPlacementForModal("top", 800, tall, 720), {
    side: "bottom",
    bottomOffset: 80 + FOOTER_GAP,
  });
  // Without a footer the toaster stays on its own side.
  assert.deepEqual(toastPlacementForModal("top", 800, tall, null), {
    side: "top",
    bottomOffset: null,
  });
});
