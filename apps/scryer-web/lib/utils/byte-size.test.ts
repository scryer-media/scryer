import assert from "node:assert/strict";
import test from "node:test";

import { formatByteCount, scaleByteCount } from "./byte-size.ts";

test("sizes carry binary unit labels", () => {
  assert.equal(formatByteCount(0), "0 B");
  assert.equal(formatByteCount(512), "512 B");
  assert.equal(formatByteCount(1536), "1.5 KiB");
  assert.equal(formatByteCount(900 * 1024 ** 2), "900 MiB");
  assert.equal(formatByteCount(1.5 * 1024 ** 3), "1.5 GiB");
  assert.equal(formatByteCount(2 * 1024 ** 4), "2.0 TiB");
  assert.equal(formatByteCount(3 * 1024 ** 5), "3.0 PiB");
});

test("unusable counts print a dash", () => {
  assert.equal(formatByteCount(-1), "—");
  assert.equal(formatByteCount(Number.NaN), "—");
  assert.equal(scaleByteCount(Number.POSITIVE_INFINITY), null);
});

test("fraction digits can be fixed or chosen per unit", () => {
  assert.equal(formatByteCount(1024 ** 3, { fractionDigits: 2 }), "1.00 GiB");
  const perUnit = {
    fractionDigits: (_: number, unit: string) => (unit === "GiB" ? 2 : 1),
  };
  assert.equal(formatByteCount(1.25 * 1024 ** 3, perUnit), "1.25 GiB");
  assert.equal(formatByteCount(700 * 1024 ** 2, perUnit), "700.0 MiB");
  // Bytes always print whole.
  assert.equal(formatByteCount(100, { fractionDigits: 2 }), "100 B");
});

test("the unit range bounds the scale", () => {
  assert.equal(
    formatByteCount(1500 * 1024 ** 3, { fractionDigits: 1, maxUnit: "GiB" }),
    "1500.0 GiB",
  );
  assert.deepEqual(
    scaleByteCount(512 * 1024 ** 3, {
      fractionDigits: 1,
      minUnit: "TiB",
      maxUnit: "TiB",
    }),
    { value: "0.5", unit: "TiB" },
  );
});
