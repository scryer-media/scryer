import assert from "node:assert/strict";
import test from "node:test";

import {
  episodeNumberLabel,
  groupEpisodeRuns,
  hasRealEpisodeTitle,
  realText,
  type CalendarRunEpisode,
} from "./calendar-episode-runs.ts";

function episode(
  episodeNumber: string | null,
  overrides: Partial<CalendarRunEpisode> = {},
): CalendarRunEpisode {
  return {
    titleId: "example-show",
    libraryId: "series",
    titleFacet: "series",
    seasonNumber: "6",
    episodeNumber,
    episodeTitle: null,
    airDate: "2026-12-24",
    monitored: true,
    ...overrides,
  };
}

const labels = (episodes: CalendarRunEpisode[]) =>
  groupEpisodeRuns(episodes).map(episodeNumberLabel);

test("a season released at once is one item, in episode order", () => {
  const items = groupEpisodeRuns(["1", "10", "2", "3"].map((n) => episode(n)));
  assert.deepEqual(items.map(episodeNumberLabel), ["1-3", "10"]);
  assert.deepEqual(
    items[0].run?.map((item) => item.episodeNumber),
    ["1", "2", "3"],
  );
  assert.equal(items[1].run, undefined);
});

test("episodes of another title, library, season, day or monitoring stay apart", () => {
  for (const other of [
    { titleId: "other-show" },
    { libraryId: "other-library" },
    { seasonNumber: "7" },
    { airDate: "2026-12-25" },
    { airDateEstimated: true },
    { monitored: false },
  ]) {
    assert.deepEqual(labels([episode("1"), episode("2", other)]), ["1", "2"]);
  }
});

test("movies and episodes with no usable number are never joined", () => {
  const items = [
    episode(null, { titleFacet: "movie" }),
    episode(null, { titleFacet: "movie" }),
    episode(null),
    episode("1a"),
    episode("2", { airDate: null }),
  ];
  assert.deepEqual(groupEpisodeRuns(items), items);
});

test("placeholder episode titles are not real titles", () => {
  const real = (episodeTitle: string | null, episodeNumber = "13") =>
    hasRealEpisodeTitle({ episodeTitle, episodeNumber });
  assert.equal(real(null), false);
  assert.equal(real(" TBA "), false);
  assert.equal(real("Episode 13"), false);
  assert.equal(real("Puntata 13"), false);
  assert.equal(real("Station 14"), true);
  assert.equal(real("An Example Title"), true);
});

test("a description that only says TBA is no description", () => {
  assert.equal(realText("TBA"), null);
  assert.equal(realText(" tba. "), null);
  assert.equal(realText(null), null);
  assert.equal(realText(" The finale. "), "The finale.");
});
