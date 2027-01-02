import assert from "node:assert/strict";
import test from "node:test";

import type { TranscodeWindow } from "../graphql/transcoding.ts";
import { shownScheduleRefusal } from "./transcode-schedule-refusal.ts";

test("a refusal goes once a window is added or the mode is changed", () => {
  const windows: TranscodeWindow[] = [];
  const refusal = {
    mode: "OWN_WINDOWS",
    windows,
    message: "none yet",
  } as const;
  assert.equal(
    shownScheduleRefusal(refusal, { mode: "OWN_WINDOWS", windows }),
    "none yet",
  );
  assert.equal(
    shownScheduleRefusal(refusal, {
      mode: "OWN_WINDOWS",
      windows: [{ days: [], startLocal: "01:00", endLocal: "05:00" }],
    }),
    null,
  );
  assert.equal(
    shownScheduleRefusal(refusal, { mode: "ALWAYS", windows }),
    null,
  );
  assert.equal(
    shownScheduleRefusal(null, { mode: "OWN_WINDOWS", windows }),
    null,
  );
});
