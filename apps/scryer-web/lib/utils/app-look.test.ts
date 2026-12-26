import assert from "node:assert/strict";
import test from "node:test";

import { lookText, parseComputedColour } from "./app-look.ts";

const COMPUTED = {
  ground: "rgb(0, 0, 0)",
  surface: "rgb(11, 41, 55)",
  ink: "rgb(225, 245, 250)",
  muted: "color(srgb 0.5 0.25 1)",
  accent: "rgb(8, 126, 152)",
  onAccent: "rgb(255, 255, 255)",
};

test("the forms a browser computes a colour to are read", () => {
  assert.deepEqual(parseComputedColour("rgb(8, 126, 152)"), [8, 126, 152, 1]);
  assert.deepEqual(
    parseComputedColour("rgba(60, 60, 67, 0.7)"),
    [60, 60, 67, 0.7],
  );
  assert.deepEqual(
    parseComputedColour("rgb(60 60 67 / 0.7)"),
    [60, 60, 67, 0.7],
  );
  assert.deepEqual(
    parseComputedColour("color(srgb 1 0 0.2 / 0.5)"),
    [255, 0, 51, 0.5],
  );
});

test("anything else is not a colour", () => {
  for (const text of [
    "",
    "transparent",
    "#070d1c",
    "color(display-p3 1 0 0)",
    "oklab(0.5 0.1 0.1)",
    "color(srgb none 0 0)",
    "rgb(1, 2)",
  ]) {
    assert.equal(parseComputedColour(text), null, text);
  }
});

test("the look is six colours in the order the app reads them", () => {
  assert.equal(
    lookText((name) => COMPUTED[name]),
    "#000000 #0b2937 #e1f5fa #8040ff #087e98 #ffffff",
  );
});

test("a see-through colour is given as it shows on the ground", () => {
  const look = lookText(
    (name) =>
      ({
        ...COMPUTED,
        ground: "rgb(100, 100, 100)",
        muted: "rgba(200, 0, 100, 0.5)",
      })[name],
  );
  assert.equal(look?.split(" ")[3], "#963264");
});

test("no look without every colour, or without a solid ground", () => {
  assert.equal(
    lookText((name) => (name === "accent" ? "inherit" : COMPUTED[name])),
    null,
  );
  assert.equal(
    lookText((name) =>
      name === "ground" ? "rgba(0, 0, 0, 0)" : COMPUTED[name],
    ),
    null,
  );
});
