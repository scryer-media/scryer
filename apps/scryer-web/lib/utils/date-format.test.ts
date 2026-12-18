import assert from "node:assert/strict";
import test from "node:test";
import { formatUiDate, formatUiDateTime } from "./date-format.ts";

// West of Greenwich, where a date read as UTC lands on the day before.
process.env.TZ = "America/Argentina/Buenos_Aires";

test("a date without a time is shown as that day", () => {
  const shown = new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
  }).format(new Date(2026, 11, 13));

  assert.equal(formatUiDate("2026-12-13", "LOCALE"), shown);
  assert.equal(formatUiDate("2026-12-13", "ISO24H"), "2026-12-13");
  assert.equal(
    formatUiDateTime("2026-12-13", "ISO24H"),
    "2026-12-13 00:00",
  );
});

test("a date with a time is still converted to the viewer's zone", () => {
  assert.equal(
    formatUiDateTime("2026-12-13T01:30:00Z", "ISO24H"),
    "2026-12-12 22:30",
  );
});
