import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  GRAB_DECISIONS,
  grabDecision,
  grabDecisionText,
  releaseHoldDecision,
} from "./release-decision-code.ts";

// Echoes the key, so a test sees what would be translated.
const t = (key: string) => key;

test("every grab decision has an English label", () => {
  for (const decision of GRAB_DECISIONS) {
    const key = grabDecisionText(decision, t);
    assert.notEqual(key, decision);
    assert.ok(Object.hasOwn(en, key), `missing English for ${key}`);
  }
});

test("an unknown grab decision is shown as sent", () => {
  assert.equal(grabDecision("some_future_code"), null);
  assert.equal(grabDecisionText("some_future_code", t), "some_future_code");
  assert.equal(grabDecision(null), null);
});

test("only the decisions the release list acts on are recognised", () => {
  assert.equal(releaseHoldDecision("minimum_seeders"), "minimum_seeders");
  assert.equal(
    releaseHoldDecision("movie_availability_blocked"),
    "movie_availability_blocked",
  );
  assert.equal(releaseHoldDecision("eligible"), null);
  assert.equal(releaseHoldDecision(undefined), null);
});
