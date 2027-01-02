import assert from "node:assert/strict";
import test from "node:test";
import { excludeListState } from "./exclude-list.ts";

test("an exclude list opened with nothing picked can be closed again", () => {
  assert.equal(excludeListState(true, 0), "empty");
  assert.equal(excludeListState(false, 0), "closed");
});

test("an exclude list with values stays open however it was opened", () => {
  assert.equal(excludeListState(false, 1), "filled");
  assert.equal(excludeListState(true, 2), "filled");
});
