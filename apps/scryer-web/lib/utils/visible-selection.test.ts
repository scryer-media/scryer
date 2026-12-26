import assert from "node:assert/strict";
import test from "node:test";

import { selectAllState, toggleAllVisible } from "./visible-selection.ts";

test("select-all shows unchecked, indeterminate and checked", () => {
  const visible = ["a", "b"];
  assert.equal(selectAllState({}, visible), false);
  assert.equal(selectAllState({ a: true }, visible), "indeterminate");
  assert.equal(selectAllState({ a: true, b: true }, visible), true);
});

test("select-all ignores selected rows that are not visible", () => {
  assert.equal(selectAllState({ hidden: true }, ["a"]), false);
  assert.equal(selectAllState({ hidden: true }, []), false);
});

test("toggling selects exactly the visible rows, then clears them", () => {
  const visible = ["a", "b"];
  const all = toggleAllVisible({ a: true }, visible);
  assert.deepEqual(all, { a: true, b: true });
  assert.deepEqual(toggleAllVisible(all, visible), {});
});

test("toggling leaves rows that are not visible alone", () => {
  const visible = ["a"];
  const all = toggleAllVisible({ hidden: true }, visible);
  assert.deepEqual(all, { hidden: true, a: true });
  assert.deepEqual(toggleAllVisible(all, visible), { hidden: true });
});

test("toggling an empty list changes nothing", () => {
  const selected = { hidden: true } as const;
  assert.equal(toggleAllVisible(selected, []), selected);
});
