import assert from "node:assert/strict";
import test from "node:test";

import { RAV1E_KEYS, expertEntries } from "./transcode-record-rows.ts";

test("only listed settings show, so __typename never becomes a row", () => {
  const settings = {
    __typename: "Rav1eSettings",
    speed: 6,
    quantizer: 80,
    tiles: null,
    lowLatency: true,
  };
  assert.deepEqual(expertEntries(settings, RAV1E_KEYS), [
    { key: "speed", value: 6 },
    { key: "quantizer", value: 80 },
    { key: "lowLatency", value: true },
  ]);
});

test("unset, false and missing settings are left out", () => {
  const settings = {
    __typename: "Rav1eSettings",
    speed: 4,
    tune: "PSYCHOVISUAL",
    lowLatency: false,
    filmGrain: null,
  };
  assert.deepEqual(expertEntries(settings, RAV1E_KEYS), [
    { key: "speed", value: 4 },
    { key: "tune", value: "PSYCHOVISUAL" },
  ]);
  assert.deepEqual(expertEntries(null, RAV1E_KEYS), []);
});

test("rows follow the key list's order, not the response's", () => {
  const settings = {
    __typename: "Rav1eSettings",
    lowLatency: true,
    speed: 2,
  };
  assert.deepEqual(
    expertEntries(settings, RAV1E_KEYS).map((entry) => entry.key),
    ["speed", "lowLatency"],
  );
});
