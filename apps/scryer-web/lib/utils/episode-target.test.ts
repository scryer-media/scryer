import assert from "node:assert/strict";
import test from "node:test";

import type { Translate } from "@/components/root/types";

import {
  UNASSIGNED_TARGET,
  buildEpisodeTargetRows,
  episodeSelectionTargetValue,
  episodeTargetIds,
  episodeTargetLabel,
  episodeTargetValue,
  groupEpisodesBySeason,
  sameEpisodeSelection,
  seriesMovieTargetLabel,
} from "./episode-target.ts";

const t = (key: string) => (key === "episode.titleTba" ? "TBA" : key);
const episode = (
  id: string,
  season: string,
  number: string,
  title: string | null = null,
) => ({
  id,
  seasonNumber: season,
  episodeNumber: number,
  absoluteNumber: null,
  title,
});
const labels = {
  unassigned: "Skip",
  seriesMovies: "Movies",
  seasonGroup: (season: number) => `Season ${season}`,
};

test("an episode target value round-trips several episodes", () => {
  const value = episodeTargetValue(["ep-1", "ep-2"]);
  assert.deepEqual(episodeTargetIds(value), ["ep-1", "ep-2"]);
  assert.deepEqual(episodeTargetIds(UNASSIGNED_TARGET), []);
  assert.equal(episodeSelectionTargetValue([]), UNASSIGNED_TARGET);
  assert.equal(
    episodeSelectionTargetValue(["ep-1"]),
    episodeTargetValue(["ep-1"]),
  );
});

test("episodes group by season in numeric order", () => {
  const groups = groupEpisodesBySeason([
    episode("s1e1", "1", "1"),
    episode("s10e1", "10", "1"),
    episode("s2e2", "2", "2"),
    episode("s20e1", "20", "1"),
    // The same season, written with padding.
    episode("s2e1", "02", "1"),
    { ...episode("special", "", "1"), seasonNumber: null },
  ]);
  assert.deepEqual(Array.from(groups.keys()), [0, 1, 2, 10, 20]);
  assert.deepEqual(
    groups.get(2)?.map((ep) => ep.id),
    ["s2e1", "s2e2"],
  );
});

test("rows filter by label and offer the unassigned option only when labelled", () => {
  const groups = groupEpisodesBySeason([
    episode("ep-1", "1", "1", "Harbor Lights"),
    episode("ep-2", "1", "2", null),
  ]);
  const all = buildEpisodeTargetRows(groups, [], "", t, labels);
  assert.deepEqual(
    all.map((row) => row.label),
    ["Skip", "Season 1", "S01E01 - Harbor Lights", "S01E02 - TBA"],
  );

  const withoutSkip = buildEpisodeTargetRows(groups, [], "", t, {
    ...labels,
    unassigned: undefined,
  });
  assert.equal(
    withoutSkip.some((row) => row.key === UNASSIGNED_TARGET),
    false,
  );

  const filtered = buildEpisodeTargetRows(groups, [], "harbor", t, labels);
  assert.deepEqual(
    filtered.map((row) => row.label),
    ["Season 1", "S01E01 - Harbor Lights"],
  );
  // An untitled episode does not match the translated placeholder.
  assert.deepEqual(buildEpisodeTargetRows(groups, [], "tba", t, labels), []);
});

test("a series movie shows its runtime through the translated minutes unit", () => {
  const translate: Translate = (key, values) =>
    key === "wanted.timeMinutes" ? `${values?.minutes} Min.` : key;
  const movie = {
    seriesMovieLinkId: "link-1",
    movieTitle: "Harbor Lights",
    year: 2020,
    runtimeMinutes: 95,
  };
  assert.equal(
    seriesMovieTargetLabel(movie, translate),
    "Harbor Lights (2020) • 95 Min.",
  );
  assert.equal(
    seriesMovieTargetLabel({ ...movie, runtimeMinutes: null }, translate),
    "Harbor Lights (2020)",
  );
  const rows = buildEpisodeTargetRows(
    new Map(),
    [movie],
    "95 min.",
    translate,
    labels,
  );
  assert.deepEqual(
    rows.map((row) => row.label),
    ["Movies", "Harbor Lights (2020) • 95 Min."],
  );
});

test("labels carry the absolute number when there is one", () => {
  assert.equal(
    episodeTargetLabel(
      { ...episode("ep", "1", "3", "Tide"), absoluteNumber: "27" },
      t,
    ),
    "S01E03 (27) Tide",
  );
});

test("selections compare as sets", () => {
  assert.equal(sameEpisodeSelection(["a", "b"], ["b", "a"]), true);
  assert.equal(sameEpisodeSelection(["a"], ["a", "b"]), false);
});
