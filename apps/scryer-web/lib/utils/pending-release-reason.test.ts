import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  PENDING_RELEASE_REASONS,
  pendingReleaseReason,
  pendingReleaseReasonText,
} from "./pending-release-reason.ts";

// Echoes the key, so a test sees what would be translated.
const t = (key: string) => key;

test("every pending reason has its own translated sentence", () => {
  const keys = PENDING_RELEASE_REASONS.map((reason) =>
    pendingReleaseReasonText(reason, t),
  );
  assert.equal(new Set(keys).size, PENDING_RELEASE_REASONS.length);
  for (const key of keys) {
    assert.ok(key && Object.hasOwn(en, key), `missing English for ${key}`);
  }
});

test("a known code is read as its reason", () => {
  assert.equal(pendingReleaseReason("minimum_age"), "minimum_age");
  assert.equal(
    pendingReleaseReasonText("minimum_age", t),
    "pending.reason.minimumAge",
  );
});

test("an unknown code is shown as sent and no code shows nothing", () => {
  assert.equal(pendingReleaseReason("some_future_code"), null);
  assert.equal(
    pendingReleaseReasonText("some_future_code", t),
    "some_future_code",
  );
  assert.equal(pendingReleaseReasonText(null, t), null);
});
