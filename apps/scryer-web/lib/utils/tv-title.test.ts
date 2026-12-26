import assert from "node:assert/strict";
import { test } from "node:test";

import {
  tvPrimaryAction,
  tvSeasonCount,
  tvShowCount,
  tvWantedCount,
  type TvSeasonCard,
} from "./tv-title.ts";

function season(
  index: string,
  episodesOnDisk: number | null,
  episodesExpected: number | null,
  episodesAired: number | null,
): TvSeasonCard {
  return {
    id: `s${index}`,
    collectionType: "season",
    collectionIndex: index,
    label: null,
    posterUrl: null,
    monitored: true,
    episodesOnDisk,
    episodesExpected,
    episodesAired,
  };
}

test("an unmonitored season counts every episode that has aired", () => {
  // Nothing in it is expected, and it still has eight episodes to show.
  assert.deepEqual(tvSeasonCount(season("2", 0, 0, 8)), { have: 0, aired: 8 });
});

test("a season with a few files is not counted as complete", () => {
  // One unmonitored season with one file expects only that one file.
  assert.deepEqual(tvSeasonCount(season("1", 1, 1, 10)), {
    have: 1,
    aired: 10,
  });
});

test("a count never has more on disk than aired", () => {
  assert.deepEqual(tvSeasonCount(season("1", 3, 3, null)), {
    have: 3,
    aired: 3,
  });
  assert.deepEqual(tvSeasonCount(season("1", null, null, null)), {
    have: 0,
    aired: 0,
  });
});

test("a show's count is its seasons' counts added up", () => {
  const seasons = [season("1", 7, 8, 8), season("2", 0, 0, 8)];
  assert.deepEqual(tvShowCount(seasons), { have: 7, aired: 16 });
  assert.equal(tvWantedCount(seasons), 1);
});

test("watching comes first, then finding what is missing, then nothing", () => {
  const nothing = { links: 0, canManage: true, onDisk: 0, wanted: 0 };
  assert.equal(tvPrimaryAction({ ...nothing, links: 1 }), "watch");
  assert.equal(tvPrimaryAction(nothing), "search");
  assert.equal(tvPrimaryAction({ ...nothing, onDisk: 7, wanted: 1 }), "search");
  assert.equal(tvPrimaryAction({ ...nothing, onDisk: 8 }), "none");
  assert.equal(tvPrimaryAction({ ...nothing, canManage: false }), "none");
});
