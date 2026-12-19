import assert from "node:assert/strict";
import test from "node:test";

import type { OpticalWorker } from "../graphql/optical.ts";
import { opticalWorkerRows } from "./optical-workers.ts";

function worker(
  workerId: string,
  name: string | null,
  reading: OpticalWorker["reading"],
  { own = false, enabled = true } = {},
): OpticalWorker {
  return {
    workerId,
    name,
    own,
    enabled,
    reading,
    readers: [
      { kind: "FREE_MKV", missing: "NONE" },
      { kind: "MAKE_MKV", missing: "REGISTRATION" },
    ],
  };
}

test("the disc reading list puts Scryer's own worker first, then names in order", () => {
  const rows = opticalWorkerRows(
    [
      worker("w-zulu", "zulu", "ON"),
      worker("w-local", "scryer", "ON", { own: true }),
      worker("w-alpha", "alpha", "OFF", { enabled: false }),
      worker("w-old", "old", "NOT_UNDERSTOOD"),
      worker("w-gone", null, "DISCONNECTED"),
    ],
  );
  assert.deepEqual(
    rows.map((row) => [row.name, row.builtIn]),
    [
      ["scryer", true],
      [null, false],
      ["alpha", false],
      ["zulu", false],
    ],
  );
  const alpha = rows.find((row) => row.workerId === "w-alpha");
  assert.equal(alpha?.startedWithout, true);
  assert.equal(alpha?.enabled, false);
  assert.deepEqual(alpha?.readers, [
    { kind: "FREE_MKV", missing: null },
    { kind: "MAKE_MKV", missing: "REGISTRATION" },
  ]);
});

test("with no built-in worker running none is tagged", () => {
  const rows = opticalWorkerRows([worker("w-a", "a", "ON")]);
  assert.equal(rows[0].builtIn, false);
});
