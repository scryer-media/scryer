import assert from "node:assert/strict";
import { test } from "node:test";

import { tvCalendarRange, type TvCalendarEntry } from "./tv-calendar.ts";
import { tvComingUp, tvTopPart } from "./tv-home.ts";

const range = tvCalendarRange(new Date(2026, 4, 1, 9));

function entry(id: string, airDate: string): TvCalendarEntry {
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
  };
}

test("what comes out next is in date order and stops at the limit", () => {
  const cards = tvComingUp(
    [
      entry("later", "2026-05-04"),
      entry("b", "2026-05-01"),
      entry("a", "2026-05-01"),
      entry("past", "2026-04-30"),
    ],
    range,
    () => true,
    2,
  );
  assert.deepEqual(
    cards.map((card) => [card.day, card.entry.id]),
    [
      ["2026-05-01", "a"],
      ["2026-05-01", "b"],
    ],
  );
  assert.deepEqual(
    tvComingUp([entry("a", "2026-05-01")], range, () => false),
    [],
  );
});

test("the view starts at a part and keeps the focused one whole", () => {
  // The large title, then rows of 440.
  const tops = [0, 620, 1060, 1500];
  assert.equal(tvTopPart(tops, 1060, 1, 1080), 0);
  // The second row no longer fits under the large title.
  assert.equal(tvTopPart(tops, 1500, 2, 1080), 1);
  assert.equal(tvTopPart(tops, 1940, 3, 1080), 2);
  // A part taller than the view starts at its own top.
  assert.equal(tvTopPart([0, 200], 2000, 1, 1080), 1);
});
