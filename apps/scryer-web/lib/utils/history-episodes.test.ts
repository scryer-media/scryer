import assert from "node:assert/strict";
import test from "node:test";

import {
  compareHistoryEpisodes,
  formatHistoryEpisodeLabel,
  historyComparisonLabel,
  type HistoryEpisodeDisplay,
} from "./history-episodes.ts";

function episode(
  id: string,
  seasonNumber: number,
  episodeNumber: number,
  title: string,
): HistoryEpisodeDisplay {
  return {
    id,
    seasonNumber,
    episodeNumber,
    episodeLabel: title,
    title,
  };
}

const t = (key: string) => (key === "episode.titleTba" ? "TBA" : key);

test("history episode labels use SxxEyy and show the title once", () => {
  const item = episode("episode-1", 2, 3, "The Substitute");

  assert.equal(formatHistoryEpisodeLabel(item, t), "S02E03 · The Substitute");
});

test("history episode labels show TBA for an episode without a title", () => {
  const item = {
    ...episode("episode-1", 2, 3, ""),
    episodeLabel: null,
    title: null,
  };

  assert.equal(formatHistoryEpisodeLabel(item, t), "S02E03 · TBA");
});

test("history episodes sort numerically by season then episode", () => {
  const items = [
    episode("s10e2", 10, 2, "Season Ten"),
    episode("s2e10", 2, 10, "Episode Ten"),
    episode("s2e1", 2, 1, "Episode One"),
  ];

  assert.deepEqual(
    items.sort(compareHistoryEpisodes).map((item) => item.id),
    ["s2e1", "s2e10", "s10e2"],
  );
});

test("a compared file is named by its episodes and never by an id", () => {
  const translate = (key: string, values?: Record<string, string | number>) =>
    values ? `${key}:${values.count}` : t(key);
  const known = new Map(
    [episode("id-2", 1, 2, "Second"), episode("id-1", 1, 1, "First")].map(
      (item) => [item.id, item],
    ),
  );
  assert.equal(
    historyComparisonLabel(["id-2", "id-1"], known, translate),
    "S01E01 · First, S01E02 · Second",
  );
  assert.equal(
    historyComparisonLabel(["id-1", "id-9"], known, translate),
    "history.episodeCountMultiple:2",
  );
  assert.equal(
    historyComparisonLabel(["id-9"], new Map(), translate),
    "history.episodeCountSingle",
  );
  assert.equal(
    historyComparisonLabel([], known, translate),
    "mediaInfo.sectionFile",
  );
  assert.equal(formatHistoryEpisodeLabel(null, t), "pageFilters.itemEpisode");
});
