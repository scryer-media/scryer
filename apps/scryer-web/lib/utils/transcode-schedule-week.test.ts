import test from "node:test";
import assert from "node:assert/strict";
import {
  nextScheduleChange,
  sameWeekWindows,
  segmentPercent,
  transcodeWeekSegments,
  windowsAfterSave,
} from "./transcode-schedule-week.ts";

const EMPTY = {
  MONDAY: [],
  TUESDAY: [],
  WEDNESDAY: [],
  THURSDAY: [],
  FRIDAY: [],
  SATURDAY: [],
  SUNDAY: [],
};

test("no windows draws an empty week", () => {
  assert.deepEqual(transcodeWeekSegments([]), EMPTY);
});

test("a same-day window covers its stretch of each chosen day", () => {
  const week = transcodeWeekSegments([
    { days: ["MONDAY", "WEDNESDAY"], startLocal: "01:00", endLocal: "07:30" },
  ]);
  assert.deepEqual(week, {
    ...EMPTY,
    MONDAY: [{ start: 60, end: 450 }],
    WEDNESDAY: [{ start: 60, end: 450 }],
  });
});

test("a window past midnight continues on the next day, Sunday into Monday", () => {
  const week = transcodeWeekSegments([
    { days: ["FRIDAY", "SUNDAY"], startLocal: "22:00", endLocal: "06:00" },
  ]);
  assert.deepEqual(week, {
    ...EMPTY,
    MONDAY: [{ start: 0, end: 360 }],
    FRIDAY: [{ start: 1320, end: 1440 }],
    SATURDAY: [{ start: 0, end: 360 }],
    SUNDAY: [{ start: 1320, end: 1440 }],
  });
});

test("a window ending at midnight stays on its own day", () => {
  const week = transcodeWeekSegments([
    { days: ["TUESDAY"], startLocal: "18:00", endLocal: "00:00" },
  ]);
  assert.deepEqual(week, { ...EMPTY, TUESDAY: [{ start: 1080, end: 1440 }] });
});

test("the same start and end runs a full 24 hours from the start", () => {
  const week = transcodeWeekSegments([
    { days: ["SATURDAY"], startLocal: "09:15", endLocal: "09:15" },
  ]);
  assert.deepEqual(week, {
    ...EMPTY,
    SATURDAY: [{ start: 555, end: 1440 }],
    SUNDAY: [{ start: 0, end: 555 }],
  });
});

test("midnight to midnight fills its own day only", () => {
  const week = transcodeWeekSegments([
    { days: ["SATURDAY"], startLocal: "00:00", endLocal: "00:00" },
  ]);
  assert.deepEqual(week, { ...EMPTY, SATURDAY: [{ start: 0, end: 1440 }] });
});

test("overlapping stretches merge and each day is in time order", () => {
  const week = transcodeWeekSegments([
    { days: ["MONDAY"], startLocal: "20:00", endLocal: "23:00" },
    { days: ["MONDAY"], startLocal: "02:00", endLocal: "05:00" },
    { days: ["MONDAY"], startLocal: "04:00", endLocal: "06:00" },
    { days: ["SUNDAY"], startLocal: "23:00", endLocal: "03:00" },
  ]);
  assert.deepEqual(week.MONDAY, [
    { start: 0, end: 360 },
    { start: 1200, end: 1380 },
  ]);
});

test("a window with an unreadable time draws nothing", () => {
  const week = transcodeWeekSegments([
    { days: ["MONDAY"], startLocal: "", endLocal: "06:00" },
    { days: ["MONDAY"], startLocal: "25:00", endLocal: "06:00" },
  ]);
  assert.deepEqual(week, EMPTY);
});

const NIGHTS = {
  days: ["MONDAY", "TUESDAY"] as const,
  startLocal: "01:00",
  endLocal: "07:00",
};
const EVENINGS = {
  days: ["SATURDAY"] as const,
  startLocal: "18:00",
  endLocal: "23:00",
};

test("windows compare by days and times in order", () => {
  assert.equal(sameWeekWindows([NIGHTS], [{ ...NIGHTS }]), true);
  assert.equal(sameWeekWindows([NIGHTS], [NIGHTS, EVENINGS]), false);
  assert.equal(
    sameWeekWindows([NIGHTS], [{ ...NIGHTS, endLocal: "06:00" }]),
    false,
  );
  assert.equal(
    sameWeekWindows([NIGHTS], [{ ...NIGHTS, days: ["MONDAY"] }]),
    false,
  );
});

test("a save takes the saved windows when the editor holds what was sent", () => {
  const saved = [{ ...NIGHTS }];
  assert.equal(windowsAfterSave([NIGHTS], [NIGHTS], saved), saved);
});

test("pausing keeps unsaved window edits", () => {
  const draft = [NIGHTS, EVENINGS];
  assert.equal(windowsAfterSave(draft, [NIGHTS], [{ ...NIGHTS }]), draft);
});

test("segments map to percentages of the day", () => {
  assert.deepEqual(segmentPercent({ start: 360, end: 720 }), {
    left: 25,
    width: 25,
  });
});

test("the next change is the earliest of the schedules that have one", () => {
  assert.equal(
    nextScheduleChange([
      { changesAt: null },
      { changesAt: "2026-01-02T07:00:00Z" },
      { changesAt: "2026-01-02T01:00:00+00:00" },
    ]),
    "2026-01-02T01:00:00+00:00",
  );
  assert.equal(nextScheduleChange([{ changesAt: null }]), null);
  assert.equal(nextScheduleChange([]), null);
});
