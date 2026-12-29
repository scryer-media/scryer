import assert from "node:assert/strict";
import { test } from "node:test";
import { isWholeNumberInRange } from "./whole-number-range.ts";

test("both ends of the range are accepted", () => {
  assert.equal(isWholeNumberInRange("1", 1, 30), true);
  assert.equal(isWholeNumberInRange("30", 1, 30), true);
});

test("a number outside the range, or no number, is refused", () => {
  for (const digits of ["0", "31", "90", "", "3.5", "-1"]) {
    assert.equal(isWholeNumberInRange(digits, 1, 30), false, digits);
  }
});
