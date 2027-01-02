import assert from "node:assert/strict";
import test from "node:test";

import { prefixMatchesFirst } from "./prefix-first.ts";

const names = ["American Samoa", "Canada", "Dominican Republic", "Cancun"];
const label = (name: string) => name;

test("names starting with the text come first, each group in its own order", () => {
  assert.deepEqual(prefixMatchesFirst(names, " can ", label), [
    "Canada",
    "Cancun",
    "American Samoa",
    "Dominican Republic",
  ]);
});

test("a blank search keeps the order", () => {
  assert.deepEqual(prefixMatchesFirst(names, "  ", label), names);
});
