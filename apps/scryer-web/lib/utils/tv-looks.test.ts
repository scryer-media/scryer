import assert from "node:assert/strict";
import { test } from "node:test";

import { PALETTES } from "../palettes.ts";
import { isTvLook, TV_LOOKS, tvLookSwatch } from "./tv-looks.ts";

test("every look is a known palette, listed once, with a dark form", () => {
  const seen = new Set<string>();
  for (const look of TV_LOOKS) {
    assert.ok(!seen.has(look.palette), look.palette);
    seen.add(look.palette);
    const palette = PALETTES.find((entry) => entry.id === look.palette);
    assert.ok(palette, look.palette);
    assert.notEqual(palette.mode, "light", look.palette);
  }
});

test("a palette made for Glass is offered with Glass", () => {
  for (const look of TV_LOOKS) {
    const palette = PALETTES.find((entry) => entry.id === look.palette)!;
    if ("glassOnly" in palette) assert.equal(look.style, "GLASS", look.palette);
  }
});

test("a honeycomb look is drawn in its night ground and neon", () => {
  assert.deepEqual(tvLookSwatch({ palette: "NEON", style: "GLASS" }), {
    labelKey: "palette.neon",
    ground: "#05070d",
    marks: ["#22e5ff", "#ff2fb4"],
  });
});

test("a plain look is drawn in its own colours", () => {
  assert.deepEqual(tvLookSwatch({ palette: "OCEAN", style: "STANDARD" }), {
    labelKey: "palette.ocean",
    ground: "#061b26",
    marks: ["#087e98", "#0b2937", "#e1f5fa"],
  });
});

test("the saved look is recognised by palette and style together", () => {
  const neon = { palette: "NEON", style: "GLASS" } as const;
  assert.ok(isTvLook(neon, { palette: "NEON", style: "GLASS" }));
  assert.ok(!isTvLook(neon, { palette: "NEON", style: "STANDARD" }));
  assert.ok(!isTvLook(neon, { palette: "ACID", style: "GLASS" }));
});
