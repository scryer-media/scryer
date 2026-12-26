import assert from "node:assert/strict";
import test from "node:test";
import {
  formatUiDate,
  formatUiDateTime,
  formatUiRelativeTime,
} from "./date-format.ts";

// West of Greenwich, where a date read as UTC lands on the day before.
process.env.TZ = "America/Argentina/Buenos_Aires";

test("a date without a time is shown as that day", () => {
  const shown = new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
  }).format(new Date(2026, 11, 13));

  assert.equal(formatUiDate("2026-12-13", "LOCALE"), shown);
  assert.equal(formatUiDate("2026-12-13", "ISO24H"), "2026-12-13");
  assert.equal(formatUiDateTime("2026-12-13", "ISO24H"), "2026-12-13 00:00");
});

test("a date with a time is still converted to the viewer's zone", () => {
  assert.equal(
    formatUiDateTime("2026-12-13T01:30:00Z", "ISO24H"),
    "2026-12-12 22:30",
  );
});

test("a relative time counts whole units in the given language", () => {
  const now = Date.parse("2026-12-13T12:00:00Z");
  const at = (offsetMs: number, locale: string) =>
    formatUiRelativeTime(new Date(now + offsetMs).toISOString(), now, locale);
  const expected = (
    value: number,
    unit: Intl.RelativeTimeFormatUnit,
    locale: string,
  ) =>
    new Intl.RelativeTimeFormat(locale, { style: "short" }).format(value, unit);

  assert.equal(at(-30_000, "en"), "now");
  assert.equal(at(-59.9 * 60_000, "en"), expected(-59, "minute", "en"));
  assert.equal(at(90 * 60_000, "de"), expected(1, "hour", "de"));
  assert.equal(at(-25 * 3_600_000, "ja"), expected(-1, "day", "ja"));
  assert.equal(formatUiRelativeTime("not a date", now, "en"), "not a date");
});
