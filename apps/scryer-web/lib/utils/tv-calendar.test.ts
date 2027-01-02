import assert from "node:assert/strict";
import { test } from "node:test";

import { parseTvRoute } from "./tv-app.ts";
import {
  TV_CALENDAR_DAYS,
  TV_CALENDAR_PATH,
  tvCalendarDayName,
  tvCalendarDays,
  tvCalendarRange,
  tvCalendarReady,
  tvDayDate,
  tvDayKey,
  tvEpisodeCode,
  tvSeasonIdFor,
  type TvCalendarEntry,
} from "./tv-calendar.ts";

const range = tvCalendarRange(new Date(2026, 11, 30, 23, 30));

function entry(
  id: string,
  airDate: string | null,
  more: Partial<TvCalendarEntry> = {},
): TvCalendarEntry {
  return {
    id,
    titleId: `t-${id}`,
    libraryId: "lib",
    titleName: id,
    titleFacet: "series",
    seasonNumber: "1",
    episodeNumber: "1",
    episodeTitle: null,
    airDate,
    monitored: true,
    ...more,
  };
}

test("the range starts today and crosses the year in local dates", () => {
  assert.equal(range.startDate, "2026-12-30");
  assert.equal(range.nextDate, "2026-12-31");
  assert.equal(range.endDate, "2027-01-12");
  const first = tvDayDate(range.startDate);
  const last = tvDayDate(range.endDate);
  assert.ok(first && last);
  assert.equal(
    Math.round((last.getTime() - first.getTime()) / 86_400_000),
    TV_CALENDAR_DAYS - 1,
  );
  assert.equal(tvDayKey(first), range.startDate);
  assert.equal(tvDayDate("soon"), null);
});

test("days are named today, tomorrow or later", () => {
  assert.equal(tvCalendarDayName("2026-12-30", range), "today");
  assert.equal(tvCalendarDayName("2026-12-31", range), "tomorrow");
  assert.equal(tvCalendarDayName("2027-01-01", range), "later");
});

test("entries are listed by day, then by title", () => {
  const days = tvCalendarDays(
    [
      entry("Zed", "2027-01-02"),
      entry("Beta", "2026-12-30"),
      entry("Alpha", "2026-12-30"),
    ],
    range,
    () => true,
  );
  assert.deepEqual(
    days.map((day) => [day.key, day.entries.map((item) => item.id)]),
    [
      ["2026-12-30", ["Alpha", "Beta"]],
      ["2027-01-02", ["Zed"]],
    ],
  );
});

test("undated, out of range and hidden entries are left out", () => {
  const days = tvCalendarDays(
    [
      entry("none", null),
      entry("early", "2026-12-29"),
      entry("late", "2027-01-13"),
      entry("film", "2026-12-31", { titleFacet: "movie" }),
      entry("kept", "2026-12-31"),
    ],
    range,
    (facet) => facet !== "movie",
  );
  assert.deepEqual(
    days.map((day) => day.entries.map((item) => item.id)),
    [["kept"]],
  );
});

test("a season released in one go is one entry", () => {
  const season = ["1", "2", "3"].map((number) =>
    entry(`e${number}`, "2026-12-31", {
      titleId: "show",
      titleName: "Show",
      episodeNumber: number,
    }),
  );
  const [day] = tvCalendarDays(season, range, () => true);
  assert.equal(day.entries.length, 1);
  assert.deepEqual(
    day.entries[0].run?.map((item) => item.id),
    ["e1", "e2", "e3"],
  );
});

test("days are kept whole when the row limit is reached", () => {
  const days = tvCalendarDays(
    [
      entry("a", "2026-12-30"),
      entry("b", "2026-12-30"),
      entry("c", "2026-12-31"),
    ],
    range,
    () => true,
    1,
  );
  assert.deepEqual(
    days.map((day) => day.entries.length),
    [2],
  );
});

test("an entry is ready only when every episode has a file", () => {
  assert.equal(tvCalendarReady(["AVAILABLE"]), true);
  assert.equal(tvCalendarReady(["AVAILABLE", "MISSING"]), false);
  assert.equal(tvCalendarReady(["PENDING_SCAN"]), false);
  assert.equal(tvCalendarReady(["SOMETHING_NEW" as never]), false);
  assert.equal(tvCalendarReady([]), false);
});

test("the calendar has its own route", () => {
  assert.equal(TV_CALENDAR_PATH, "/tv/calendar");
  assert.deepEqual(
    parseTvRoute(TV_CALENDAR_PATH, [], () => false),
    { kind: "calendar" },
  );
});

test("an episode's season is found by its number", () => {
  const seasons = [
    { id: "arc", collectionType: "ARC", collectionIndex: "2" },
    { id: "two", collectionType: "SEASON", collectionIndex: "2" },
    { id: "extra", collectionType: "SPECIALS", collectionIndex: "0" },
  ];
  assert.equal(tvSeasonIdFor(seasons, "2"), "two");
  assert.equal(tvSeasonIdFor(seasons, "0"), "extra");
  assert.equal(tvSeasonIdFor(seasons, "3"), null);
  assert.equal(tvSeasonIdFor(seasons, null), null);
  assert.equal(tvSeasonIdFor(seasons, ""), null);
});

test("an episode's code names its season when it has one", () => {
  assert.equal(tvEpisodeCode(entry("a", "2026-12-30")), "S1E1");
  assert.equal(
    tvEpisodeCode(entry("a", "2026-12-30", { seasonNumber: null })),
    "E1",
  );
  assert.equal(
    tvEpisodeCode(entry("a", "2026-12-30", { episodeNumber: null })),
    null,
  );
});
