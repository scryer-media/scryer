import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  DISCOVERY_TOP_REASON_KEYS,
  discoveryTopReasonKey,
} from "./discovery-display.ts";

const dictionary = en as Record<string, string>;

test("every top reason maps to an English string", () => {
  for (const key of Object.values(DISCOVERY_TOP_REASON_KEYS)) {
    assert.equal(typeof dictionary[key], "string", key);
  }
});

test("a known top reason resolves to its key", () => {
  assert.equal(
    discoveryTopReasonKey("SIMILAR_STORY"),
    "discovery.topReason.similarStory",
  );
});

test("no reason, or one this client does not know, shows nothing", () => {
  assert.equal(discoveryTopReasonKey(null), null);
  assert.equal(discoveryTopReasonKey(undefined), null);
  assert.equal(discoveryTopReasonKey("FIXTURE_FUTURE_REASON"), null);
  assert.equal(discoveryTopReasonKey("toString"), null);
});
