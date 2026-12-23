import assert from "node:assert/strict";
import { test } from "node:test";

import { tvEpisodeMark, tvEpisodes, type TvEpisode } from "./tv-season.ts";

function episode(
  number: string | null,
  state: string,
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
    tvEpisodeMark(episode("1", "SCAN_FAILED", "2026-01-01"), today),
    "missing",
  );
  assert.equal(
    tvEpisodeMark(episode("1", "SOMETHING_NEW", "2026-01-01"), today),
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
