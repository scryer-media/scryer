import assert from "node:assert/strict";
import test from "node:test";
import en from "../i18n/locales/en.ts";
import { renamePlanItemReasonKey } from "./rename-plan-reason.ts";

const UNKNOWN_EPISODE_TYPE = "RENAME_EPISODE_TYPE_UNKNOWN";

test("a file left alone for its episode type says why", () => {
  const key = renamePlanItemReasonKey({
    writeAction: "skip",
    reasonCode: UNKNOWN_EPISODE_TYPE,
  });
  assert.equal(key, "rename.blocked.episodeTypeUnknown");
  assert.ok(key in en);
});

test("a file whose episode has no place in the episode order says why", () => {
  const key = renamePlanItemReasonKey({
    writeAction: "skip",
    reasonCode: "RENAME_EPISODE_OUTSIDE_ORDER",
  });
  assert.equal(key, "rename.blocked.episodeOutsideOrder");
  assert.ok(key in en);
});

test("a blocked item keeps its copy and every other item stays silent", () => {
  const profiles = "quality_profile_names_unavailable";
  assert.equal(
    renamePlanItemReasonKey({ writeAction: "error", reasonCode: profiles }),
    "rename.blocked.qualityProfileNamesUnavailable",
  );
  for (const [writeAction, reasonCode] of [
    ["skip", profiles],
    ["skip", "LIBRARY_RENAME_STALE_PLAN"],
    ["skip", null],
    ["noop", UNKNOWN_EPISODE_TYPE],
    ["move", UNKNOWN_EPISODE_TYPE],
    ["error", "not_a_reason"],
  ] as const) {
    assert.equal(
      renamePlanItemReasonKey({ writeAction, reasonCode }),
      undefined,
    );
  }
});
