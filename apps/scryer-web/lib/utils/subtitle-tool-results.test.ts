import assert from "node:assert/strict";
import test from "node:test";

import type { SubtitleTextPreview } from "../types/subtitles.ts";
import {
  subtitleToolApplyFailed,
  subtitleToolFailed,
  subtitleToolFinished,
  subtitleToolStarted,
} from "./subtitle-tool-results.ts";

const preview = (text: string) =>
  ({ text, contentHash: `hash of ${text}` }) as SubtitleTextPreview;

test("a tool's preview shows under that tool only", () => {
  const started = subtitleToolStarted({}, "shift", 1);
  assert.equal(started.shift?.loading, true);
  const results = subtitleToolFinished(started, "shift", 1, {
    preview: preview("shifted"),
    previewed: { kind: "shift", offsetMs: 500, contentHash: "h" },
  });
  assert.equal(results.shift?.preview?.text, "shifted");
  assert.equal(results.shift?.loading, false);
  assert.equal(results.resync, undefined);
  assert.equal(results.cleanup, undefined);
});

test("a tool's error stays with it while another tool runs", () => {
  const failed = subtitleToolFailed(
    subtitleToolStarted({}, "resync", 1),
    "resync",
    1,
    "no reference",
  );
  const results = subtitleToolStarted(failed, "cleanup", 2);
  assert.equal(results.resync?.error, "no reference");
  assert.equal(results.cleanup?.error, null);
});

test("an answer lands on the tool that asked, and an older one is dropped", () => {
  const first = subtitleToolStarted({}, "shift", 1);
  const both = subtitleToolStarted(first, "view", 2);
  const again = subtitleToolStarted(both, "shift", 3);
  assert.equal(
    subtitleToolFinished(again, "shift", 1, {
      preview: preview("old"),
      previewed: null,
    }),
    again,
  );
  assert.equal(subtitleToolFailed(again, "shift", 1, "old"), again);
  const answered = subtitleToolFinished(again, "shift", 3, {
    preview: preview("new"),
    previewed: null,
  });
  assert.equal(answered.shift?.preview?.text, "new");
  assert.equal(answered.view?.preview, null);
  assert.equal(answered.view?.loading, true);
});

test("a refused apply keeps the preview and says so under its tool", () => {
  const shown = subtitleToolFinished(
    subtitleToolStarted({}, "cleanup", 1),
    "cleanup",
    1,
    {
      preview: preview("clean"),
      previewed: { kind: "cleanup", contentHash: "h" },
    },
  );
  const refused = subtitleToolApplyFailed(shown, "cleanup", "changed since");
  assert.equal(refused.cleanup?.error, "changed since");
  assert.equal(refused.cleanup?.preview?.text, "clean");
  assert.equal(
    subtitleToolApplyFailed(refused, "cleanup", null).cleanup?.error,
    null,
  );
});
