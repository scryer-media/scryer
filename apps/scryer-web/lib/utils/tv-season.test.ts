import assert from "node:assert/strict";
import { test } from "node:test";

import {
  tvEpisodeCount,
  tvEpisodeMark,
  tvEpisodes,
  type TvEpisode,
} from "./tv-season.ts";

function episode(
  number: string | null,
  state: TvEpisode["mediaAvailability"]["state"],
  airDate: string | null = "2026-12-01",
): TvEpisode {
  return {
    id: `e${number ?? "x"}-${state}`,
    episodeNumber: number,
    title: null,
    airDate,
    mediaAvailability: { state },
  };
}

test("an episode with a file is on disk whatever its date", () => {
  assert.equal(
    tvEpisodeMark(episode("1", "AVAILABLE", "2027-06-01"), "2026-12-22"),
    "have",
  );
  assert.equal(
    tvEpisodeMark(episode("1", "AVAILABLE", null), "2026-12-22"),
    "have",
  );
});

test("an episode without a file is missing once its day has come", () => {
  const today = "2026-12-22";
  assert.equal(tvEpisodeMark(episode("1", "MISSING", today), today), "missing");
  assert.equal(
    tvEpisodeMark(episode("1", "MISSING", "2026-12-23"), today),
    "coming",
  );
  assert.equal(tvEpisodeMark(episode("1", "MISSING", null), today), "undated");
  assert.equal(
    tvEpisodeMark(episode("1", "MISSING", "2026"), today),
    "undated",
  );
  assert.equal(
    tvEpisodeMark(episode("1", "SCAN_FAILED", "2026-01-01"), today),
    "missing",
  );
  assert.equal(
    tvEpisodeMark(episode("1", "SOMETHING_NEW" as never, "2026-01-01"), today),
    "missing",
  );
});

test("episodes are listed by number, the unnumbered last", () => {
  const listed = tvEpisodes([
    episode("10", "MISSING"),
    episode(null, "MISSING"),
    episode("2", "MISSING"),
    episode("1", "AVAILABLE"),
  ]);
  assert.deepEqual(
    listed.map((item) => item.episodeNumber),
    ["1", "2", "10", null],
  );
});

test("the count is of every aired episode, not only the ones on disk", () => {
  const today = "2026-12-22";
  // Seven of eight on disk: the missing one must be in the count.
  const seven = Array.from({ length: 7 }, (_, index) =>
    episode(String(index + 1), "AVAILABLE"),
  );
  assert.deepEqual(tvEpisodeCount([...seven, episode("8", "MISSING")], today), {
    have: 7,
    aired: 8,
  });
  // Episodes still to come, or with no date, are not counted as missing.
  assert.deepEqual(
    tvEpisodeCount(
      [
        episode("1", "MISSING"),
        episode("2", "MISSING", "2027-01-05"),
        episode("3", "MISSING", null),
      ],
      today,
    ),
    { have: 0, aired: 1 },
  );
});
