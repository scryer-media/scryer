import assert from "node:assert/strict";
import test from "node:test";

import { transcodeScheduleStatusText } from "./transcode-schedule-status.ts";

const t = (key: string, values?: Record<string, unknown>) =>
  values ? `${key}(${String(values.time)})` : key;

test("says whether encodes may run, what holds them and until when", () => {
  const text = (
    allowedNow: boolean,
    blockedBy: "PAUSED" | "OUTSIDE_WINDOW" | null,
    at: string | null,
  ) => transcodeScheduleStatusText({ allowedNow, blockedBy }, at, t);
  assert.equal(text(true, null, null), "transcoding.settings.allowedAlways");
  assert.equal(
    text(true, null, "9 PM"),
    "transcoding.settings.allowedUntil(9 PM)",
  );
  assert.equal(
    text(false, "PAUSED", "9 PM"),
    "transcoding.settings.blockedPaused",
  );
  assert.equal(
    text(false, "OUTSIDE_WINDOW", "9 PM"),
    "transcoding.settings.blockedUntil(9 PM)",
  );
  assert.equal(
    text(false, "OUTSIDE_WINDOW", null),
    "transcoding.settings.blockedOutsideWindow",
  );
});
