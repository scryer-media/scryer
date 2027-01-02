import assert from "node:assert/strict";
import test from "node:test";

import type { OpticalTitleNotOffered } from "../graphql/optical.ts";
import {
  type DiscListEntry,
  inDiscOrder,
  longestFirst,
  withWithheldTitles,
} from "./optical-withheld-rows.ts";

const listed = (id: string, durationSeconds: number | null = 1400) => ({
  id,
  durationSeconds,
});
const withheld = (
  discTitleId: string,
  durationSeconds: number | null = 1400,
): OpticalTitleNotOffered => ({
  discTitleId,
  durationSeconds,
  reason: "OPTICAL_TITLE_UNSUPPORTED",
  navigation: [],
  unsupportedCauses: [],
});
/** Each line's title id, a withheld one in brackets. */
const lines = (entries: DiscListEntry<{ id: string }>[]) =>
  entries.map((entry) =>
    entry.kind === "LISTED" ? entry.title.id : `[${entry.title.discTitleId}]`,
  );

test("withheld titles stand at their place in the disc's order", () => {
  const entries = withWithheldTitles(
    [listed("2"), listed("2.1"), listed("2.2"), listed("10")],
    [withheld("11"), withheld("9"), withheld("1")],
    inDiscOrder,
  );
  assert.deepEqual(lines(entries), [
    "[1]",
    "2",
    "2.1",
    "2.2",
    "[9]",
    "10",
    "[11]",
  ]);
  // A listed title's place counts listed titles alone.
  assert.deepEqual(
    entries.flatMap((entry) => (entry.kind === "LISTED" ? [entry.index] : [])),
    [0, 1, 2, 3],
  );
});

test("withheld titles of a film's list stand by their length", () => {
  const entries = withWithheldTitles(
    [listed("3", 7200), listed("1", 5400)],
    [withheld("4", null), withheld("2", 6000)],
    longestFirst,
  );
  assert.deepEqual(lines(entries), ["3", "[2]", "1", "[4]"]);
});

test("a withheld title that is listed has one line", () => {
  assert.deepEqual(
    lines(withWithheldTitles([listed("1")], [withheld("1")], inDiscOrder)),
    ["1"],
  );
});
