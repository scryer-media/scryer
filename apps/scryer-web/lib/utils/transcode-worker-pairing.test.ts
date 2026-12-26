import assert from "node:assert/strict";
import test from "node:test";

import {
  WORKER_NAME_MAX_CHARS,
  groupedPairingCode,
  nextPairingExpiry,
  pairingLabel,
  pairingTimeLeft,
  suggestedWorkerName,
} from "./transcode-worker-pairing.ts";

test("a code keeps its leading zero in two groups", () => {
  assert.equal(groupedPairingCode("095692"), "095 692");
});

test("a worker without a name is known by its platform and address", () => {
  const pairing = {
    name: null,
    platform: "WINDOWS",
    address: "192.0.2.4",
  } as const;
  assert.equal(pairingLabel(pairing), "Windows (192.0.2.4)");
  assert.equal(pairingLabel({ ...pairing, address: null }), "Windows");
  assert.equal(pairingLabel({ ...pairing, name: "Fixture" }), "Fixture");
});

test("the offered name is one no worker has", () => {
  const unnamed = { name: null, platform: "MACOS" } as const;
  assert.equal(suggestedWorkerName(unnamed, []), "macOS");
  assert.equal(suggestedWorkerName(unnamed, ["MacOS", "macOS 2"]), "macOS 3");
  const long = "x".repeat(WORKER_NAME_MAX_CHARS);
  const offered = suggestedWorkerName({ ...unnamed, name: long }, [long]);
  assert.equal(offered.length, WORKER_NAME_MAX_CHARS);
  assert.ok(offered.endsWith(" 2"));
});

test("time left counts down to zero and stays there", () => {
  const at = "2026-12-24T12:05:00Z";
  const start = Date.parse("2026-12-24T12:00:00Z");
  assert.equal(pairingTimeLeft(at, start), "5:00");
  assert.equal(pairingTimeLeft(at, start + 291_500), "0:09");
  assert.equal(pairingTimeLeft(at, start + 400_000), "0:00");
});

test("the list is read again when the first one expires", () => {
  assert.equal(nextPairingExpiry([]), null);
  assert.equal(
    nextPairingExpiry([
      { expiresAt: "2026-12-24T12:05:00Z" },
      { expiresAt: "2026-12-24T12:03:00Z" },
    ]),
    "2026-12-24T12:03:00Z",
  );
});
