import assert from "node:assert/strict";
import test from "node:test";

import {
  earliestPosterCountdownRollover,
  nextPosterCountdownRollover,
  type PosterCountdown,
  posterCountdownDaysLeft,
  shownPosterCountdown,
} from "./poster-countdown.ts";

const at = (instant: string) => Date.parse(instant);

// The server's next local midnight, in a zone well away from UTC so the
// browser's own zone plays no part.
const rolloverAt = "2026-03-10T07:00:00Z";
const rolloverMs = at(rolloverAt);

function countdown(daysLeft: number, rollover = rolloverAt): PosterCountdown {
  return { dueDate: "2026-03-12", daysLeft, rolloverAt: rollover };
}

test("the count holds until the server's midnight and drops once at it", () => {
  const three = countdown(3);
  assert.equal(posterCountdownDaysLeft(three, rolloverMs - 1), 3);
  assert.equal(posterCountdownDaysLeft(three, rolloverMs), 2);
  // The next midnight is the server's to say: the count waits for fresh data
  // rather than guessing a day's length.
  assert.equal(posterCountdownDaysLeft(three, rolloverMs + 30 * 3600_000), 2);
  assert.equal(nextPosterCountdownRollover(three, rolloverMs - 1), rolloverMs);
  assert.equal(nextPosterCountdownRollover(three, rolloverMs), null);
});

test("a date already reached stays at today", () => {
  assert.equal(posterCountdownDaysLeft(countdown(0), rolloverMs + 1), 0);
  assert.equal(posterCountdownDaysLeft(countdown(0), rolloverMs - 1), 0);
});

test("an unreadable countdown shows nothing", () => {
  const broken = { dueDate: "2026-03-12", daysLeft: 3, rolloverAt: "soon" };
  assert.equal(posterCountdownDaysLeft(broken, rolloverMs), null);
  assert.equal(nextPosterCountdownRollover(broken, rolloverMs), null);
});

// Server in America/Denver. Clocks spring forward at 02:00 on Sunday
// 8 March 2026: that local day lasts 23 hours.
test("the count drops at each server midnight across a spring-forward day", () => {
  // Saturday 7 March, 20:00 MST: three days to Tuesday 10 March.
  const saturday: PosterCountdown = {
    dueDate: "2026-03-10",
    daysLeft: 3,
    rolloverAt: "2026-03-08T07:00:00Z",
  };
  assert.equal(
    posterCountdownDaysLeft(saturday, at("2026-03-08T03:00:00Z")),
    3,
  );
  assert.equal(
    posterCountdownDaysLeft(saturday, at("2026-03-08T06:59:59Z")),
    3,
  );
  assert.equal(
    posterCountdownDaysLeft(saturday, at("2026-03-08T07:00:00Z")),
    2,
  );

  // Read again just after Sunday's midnight: the server names Monday's
  // midnight, 23 hours on, in MDT.
  const sunday: PosterCountdown = {
    dueDate: "2026-03-10",
    daysLeft: 2,
    rolloverAt: "2026-03-09T06:00:00Z",
  };
  assert.equal(shownPosterCountdown(saturday, sunday), sunday);
  assert.equal(
    nextPosterCountdownRollover(sunday, at("2026-03-08T07:00:30Z")),
    at("2026-03-09T06:00:00Z"),
  );
  assert.equal(posterCountdownDaysLeft(sunday, at("2026-03-09T05:59:59Z")), 2);
  // A 24-hour day would hold 2 until 07:00Z.
  assert.equal(posterCountdownDaysLeft(sunday, at("2026-03-09T06:00:00Z")), 1);
  assert.equal(posterCountdownDaysLeft(sunday, at("2026-03-09T06:30:00Z")), 1);
});

// Clocks fall back at 02:00 on Sunday 1 November 2026: that local day lasts
// 25 hours.
test("the count drops at each server midnight across a fall-back day", () => {
  // Read just after Sunday's midnight (MDT): one day to Monday 2 November,
  // whose midnight comes 25 hours later, in MST.
  const sunday: PosterCountdown = {
    dueDate: "2026-11-02",
    daysLeft: 1,
    rolloverAt: "2026-11-02T07:00:00Z",
  };
  // A 24-hour day would already show today at 06:00Z.
  assert.equal(posterCountdownDaysLeft(sunday, at("2026-11-02T06:00:00Z")), 1);
  assert.equal(posterCountdownDaysLeft(sunday, at("2026-11-02T06:59:59Z")), 1);
  assert.equal(posterCountdownDaysLeft(sunday, at("2026-11-02T07:00:00Z")), 0);

  // Read again on Monday: due today, next midnight 24 hours on.
  const monday: PosterCountdown = {
    dueDate: "2026-11-02",
    daysLeft: 0,
    rolloverAt: "2026-11-03T07:00:00Z",
  };
  assert.equal(posterCountdownDaysLeft(monday, at("2026-11-03T08:00:00Z")), 0);
});

test("a countdown read again replaces the page's, unless the page's is newer", () => {
  const morning = countdown(3, "2026-03-10T07:00:00Z");
  const moved = countdown(5, "2026-03-10T07:00:00Z");
  const nextDay = countdown(2, "2026-03-11T06:00:00Z");
  assert.equal(shownPosterCountdown(morning, undefined), morning);
  assert.equal(shownPosterCountdown(undefined, undefined), null);
  assert.equal(shownPosterCountdown(morning, moved), moved);
  assert.equal(shownPosterCountdown(morning, null), null, "no longer dated");
  assert.equal(shownPosterCountdown(null, moved), moved, "newly dated");
  assert.equal(shownPosterCountdown(nextDay, moved), nextDay);
});

test("a surface waits for the earliest midnight still ahead", () => {
  const now = at("2026-03-08T12:00:00Z");
  assert.equal(
    earliestPosterCountdownRollover(
      [
        null,
        countdown(3, "2026-03-08T07:00:00Z"),
        countdown(3, "2026-03-09T06:00:00Z"),
        countdown(3, "2026-03-10T06:00:00Z"),
      ],
      now,
    ),
    at("2026-03-09T06:00:00Z"),
  );
  assert.equal(
    earliestPosterCountdownRollover(
      [countdown(3, "2026-03-08T07:00:00Z")],
      now,
    ),
    null,
  );
});
