import assert from "node:assert/strict";
import test from "node:test";

import {
  nextPosterCountdownRollover,
  type PosterCountdown,
  posterCountdownDaysLeft,
} from "./poster-countdown.ts";

const DAY_MS = 24 * 60 * 60 * 1000;
// The server's next local midnight, in a zone well away from UTC so the
// browser's own zone plays no part.
const rolloverAt = "2026-03-10T07:00:00Z";
const rolloverMs = Date.parse(rolloverAt);

function countdown(daysLeft: number): PosterCountdown {
  return { dueDate: "2026-03-12", daysLeft, rolloverAt };
}

test("the count holds until the server's midnight and drops at each one", () => {
  const three = countdown(3);
  assert.equal(posterCountdownDaysLeft(three, rolloverMs - 1), 3);
  assert.equal(posterCountdownDaysLeft(three, rolloverMs), 2);
  assert.equal(posterCountdownDaysLeft(three, rolloverMs + DAY_MS - 1), 2);
  assert.equal(posterCountdownDaysLeft(three, rolloverMs + DAY_MS), 1);
  assert.equal(posterCountdownDaysLeft(three, rolloverMs + 2 * DAY_MS), 0);
});

test("a date already reached stays at today", () => {
  assert.equal(
    posterCountdownDaysLeft(countdown(0), rolloverMs + 5 * DAY_MS),
    0,
  );
});

test("the next rollover follows the clock across midnights", () => {
  const three = countdown(3);
  assert.equal(nextPosterCountdownRollover(three, rolloverMs - 1), rolloverMs);
  assert.equal(
    nextPosterCountdownRollover(three, rolloverMs),
    rolloverMs + DAY_MS,
  );
  assert.equal(
    nextPosterCountdownRollover(three, rolloverMs + DAY_MS + 5),
    rolloverMs + 2 * DAY_MS,
  );
});

test("an unreadable countdown shows nothing", () => {
  const broken = { dueDate: "2026-03-12", daysLeft: 3, rolloverAt: "soon" };
  assert.equal(posterCountdownDaysLeft(broken, rolloverMs), null);
  assert.equal(nextPosterCountdownRollover(broken, rolloverMs), null);
});
