import assert from "node:assert/strict";
import test from "node:test";

import { workerLinkProblem } from "./transcode-worker-link.ts";

test("only a link that could not open is a problem", () => {
  assert.equal(workerLinkProblem({ state: "OFF", failure: null }), null);
  assert.equal(workerLinkProblem({ state: "OPEN", failure: null }), null);
  assert.equal(
    workerLinkProblem({ state: "FAILED", failure: "IDENTITY_UNAVAILABLE" }),
    "transcoding.link.failed",
  );
});
