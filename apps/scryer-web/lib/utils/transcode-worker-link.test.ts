import assert from "node:assert/strict";
import test from "node:test";

import { workerLinkNotice } from "./transcode-worker-link.ts";

test("a listening link names its port and an idle one says nothing", () => {
  assert.equal(
    workerLinkNotice({ state: "OFF", port: null, failure: null }),
    null,
  );
  assert.deepEqual(
    workerLinkNotice({ state: "LISTENING", port: 7000, failure: null }),
    {
      kind: "info",
      key: "transcoding.link.listening",
      values: { port: 7000 },
    },
  );
});

test("each failure is a problem, and one without its own text gets the general one", () => {
  const key = (
    failure: "PORT_IN_USE" | "SETTING_INVALID" | "STOPPED" | "NOT_PERMITTED",
  ) => workerLinkNotice({ state: "FAILED", port: 7000, failure })?.key;
  assert.equal(key("PORT_IN_USE"), "transcoding.link.portInUse");
  assert.equal(key("SETTING_INVALID"), "transcoding.link.settingInvalid");
  assert.equal(key("STOPPED"), "transcoding.link.stopped");
  assert.equal(key("NOT_PERMITTED"), "transcoding.link.failed");
  // A failure a later server names.
  assert.equal(
    workerLinkNotice({
      state: "FAILED",
      port: null,
      failure: "LATER" as "STOPPED",
    })?.key,
    "transcoding.link.failed",
  );
});
