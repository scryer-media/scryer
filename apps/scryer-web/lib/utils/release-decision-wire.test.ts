import assert from "node:assert/strict";
import test from "node:test";
import type { ReleaseDecisionCode } from "../types/wanted.ts";
import {
  HELD_RELEASE_DECISION_CODES,
  storedDecisionCode,
} from "./release-decision-wire.ts";
import { WANTED_DECISION_CODES } from "./wanted-decision-code.ts";

test("a typed decision names its stored code", () => {
  for (const code of WANTED_DECISION_CODES) {
    assert.equal(
      storedDecisionCode(code.toUpperCase() as Uppercase<typeof code>, "sent"),
      code,
    );
  }
});

test("a decision the UI has no code for keeps the string it was sent", () => {
  for (const decision of HELD_RELEASE_DECISION_CODES) {
    assert.equal(storedDecisionCode(decision, "sent"), "sent");
  }
  assert.equal(storedDecisionCode(null, "newer_code"), "newer_code");
  assert.equal(
    storedDecisionCode("NEWER_CODE" as ReleaseDecisionCode, "newer_code"),
    "newer_code",
  );
  assert.equal(storedDecisionCode(undefined, null), null);
});
