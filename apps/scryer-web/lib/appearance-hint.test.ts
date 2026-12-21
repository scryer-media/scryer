import assert from "node:assert/strict";
import test from "node:test";
import { parseAppearanceHint } from "./appearance-hint.ts";

test("a stored hint restores the saved appearance", () => {
  assert.deepEqual(
    parseAppearanceHint(
      JSON.stringify({
        theme: "LIGHT",
        palette: "LAGOON",
        style: "GLASS",
        highlightColor: "#2dd4bf",
      }),
    ),
    {
      theme: "LIGHT",
      palette: "LAGOON",
      style: "GLASS",
      highlightColor: "#2dd4bf",
    },
  );
});

test("a missing or unreadable hint is ignored", () => {
  assert.equal(parseAppearanceHint(null), null);
  assert.equal(parseAppearanceHint("{not json"), null);
  assert.equal(parseAppearanceHint("42"), null);
});

test("unknown values in a hint fall back to the defaults", () => {
  assert.deepEqual(
    parseAppearanceHint(
      JSON.stringify({ theme: "PRIDE", palette: "NOPE", style: 3 }),
    ),
    {
      theme: "DARK",
      palette: "CLASSIC",
      style: "STANDARD",
      highlightColor: null,
    },
  );
});
