import assert from "node:assert/strict";
import { test } from "node:test";

import { compareInstants } from "./instants.ts";

test("instants are ordered by time, not by their text", () => {
  // As text, the one without a fraction sorts after the later one.
  assert.ok(
    compareInstants("2026-01-01T00:00:00Z", "2026-01-01T00:00:00.500Z") < 0,
  );
  assert.ok(
    compareInstants(
      "2026-01-01T00:00:00.500Z",
      "2026-01-01T00:00:00.500123Z",
    ) <= 0,
  );
  assert.equal(
    compareInstants("2026-01-01T00:00:00Z", "2026-01-01T00:00:00+00:00"),
    0,
  );
  assert.ok(
    compareInstants("2026-01-02T00:00:00Z", "2026-01-01T23:59:59.999Z") > 0,
  );
});
