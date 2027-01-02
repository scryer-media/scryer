import assert from "node:assert/strict";
import { test } from "node:test";

import {
  TV_FINISHED_EVENTS,
  TV_FINISHED_KEYS,
  tvFinishedEvent,
  tvFinishedTone,
  tvIsToday,
  tvSomethingEnded,
} from "./tv-activity.ts";

test("a history row's event is known by its code", () => {
  assert.equal(tvFinishedEvent("imported"), "IMPORTED");
  assert.equal(tvFinishedEvent("import_failed"), "IMPORT_FAILED");
  assert.equal(tvFinishedEvent("something_new"), null);
  assert.equal(
    new Set(TV_FINISHED_EVENTS.map((event) => TV_FINISHED_KEYS[event])).size,
    TV_FINISHED_EVENTS.length,
  );
  assert.equal(tvFinishedTone("IMPORTED"), "done");
  assert.equal(tvFinishedTone("DOWNLOAD_FAILED"), "bad");
});

test("only a download that left the list counts as ended", () => {
  assert.equal(tvSomethingEnded([], ["a"]), false);
  assert.equal(tvSomethingEnded(["a"], ["b", "a"]), false);
  assert.equal(tvSomethingEnded(["a", "b"], ["b"]), true);
});

test("today is the viewer's own day", () => {
  const now = new Date(2026, 5, 2, 0, 30);
  assert.equal(tvIsToday(new Date(2026, 5, 2, 0, 5).toISOString(), now), true);
  assert.equal(
    tvIsToday(new Date(2026, 5, 1, 23, 55).toISOString(), now),
    false,
  );
});
