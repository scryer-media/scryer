import test from "node:test";
import assert from "node:assert/strict";
import { toastPlacementForModal } from "./modal-toast-placement.ts";

test("with no modal open the toaster keeps its side", () => {
  assert.deepEqual(toastPlacementForModal("bottom", 800, null), {
    side: "bottom",
  });
});

test("a modal with room below or above leaves toasts in that clear band", () => {
  const small = { top: 250, bottom: 550 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, small), {
    side: "bottom",
  });
  // A modal that reaches the bottom moves bottom toasts to the top band.
  const low = { top: 300, bottom: 790 };
  assert.deepEqual(toastPlacementForModal("bottom", 800, low), {
    side: "top",
  });
});

test("a modal that fills the screen sends toasts to the top, off its footer", () => {
  const tall = { top: 16, bottom: 784 };
  for (const preferred of ["top", "bottom"] as const) {
    assert.deepEqual(toastPlacementForModal(preferred, 800, tall), {
      side: "top",
    });
  }
});
