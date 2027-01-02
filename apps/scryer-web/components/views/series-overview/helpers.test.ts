import assert from "node:assert/strict";
import test from "node:test";

import type {
  CollectionEpisode,
  MovieEntity,
  SeriesMovieLink,
  TitleCollection,
} from "@/components/containers/series-overview-container";
import {
  buildSeriesTimelineItems,
  compareEpisodesNewestFirst,
  episodeDisplayNumber,
  episodeSearchScope,
  episodeSortValue,
  layoutSeasonHeadings,
  seasonHeading,
} from "./helpers.ts";

function collection(
  id: string,
  collectionIndex: string,
  collectionType = "season",
): TitleCollection {
  return {
    id,
    titleId: "title-1",
    collectionType,
    collectionIndex,
    label: collectionIndex === "0" ? "Specials" : `Season ${collectionIndex}`,
    orderedPath: null,
    narrativeOrder: null,
    fileSizeBytes: null,
    firstEpisodeNumber: null,
    lastEpisodeNumber: null,
    monitored: true,
    episodesOwned: null,
    episodesMonitored: null,
    episodesTotal: null,
    episodesOnDisk: null,
    episodesExpected: null,
    episodeRecordsTotal: null,
    createdAt: "2026-01-01T00:00:00Z",
  };
}

function movieEntity(id: string, title: string): MovieEntity {
  return {
    id,
    title,
    sortTitle: null,
    slug: null,
    year: 2019,
    overview: null,
    posterUrl: null,
    backgroundUrl: null,
    language: null,
    runtimeMinutes: 60,
    contentStatus: null,
    studio: null,
    digitalReleaseDate: null,
    imdbId: null,
    tvdbId: null,
    tmdbId: null,
    malId: null,
    anidbId: null,
    createdAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-01T00:00:00Z",
  };
}

function link(
  id: string,
  overrides: Partial<SeriesMovieLink> = {},
): SeriesMovieLink {
  return {
    id,
    seriesTitleId: "title-1",
    movie: movieEntity(`${id}-movie`, id),
    placement: null,
    narrativeOrder: null,
    afterSeason: null,
    beforeSeason: null,
    linkedEpisodeId: null,
    associationConfidence: null,
    continuityStatus: null,
    movieForm: null,
    confidence: null,
    signalSummary: null,
    source: null,
    monitoringOverride: null,
    metadataActive: true,
    monitored: true,
    createdAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-01T00:00:00Z",
    ...overrides,
  };
}

function itemIds(items: ReturnType<typeof buildSeriesTimelineItems>) {
  return items.map((item) =>
    item.kind === "collection" ? item.collection.id : item.link.id,
  );
}

test("buildSeriesTimelineItems places narrative movies between seasons", () => {
  const items = buildSeriesTimelineItems(
    [collection("season-2", "2"), collection("season-3", "3")],
    [link("movie-2-5", { narrativeOrder: "2.5" })],
  );

  assert.deepEqual(itemIds(items), ["season-3", "movie-2-5", "season-2"]);
});

test("buildSeriesTimelineItems keeps specials-placement movies above Specials", () => {
  const items = buildSeriesTimelineItems(
    [collection("specials", "0", "specials"), collection("season-1", "1")],
    [link("movie-specials", { placement: "specials", afterSeason: 0 })],
  );

  assert.deepEqual(itemIds(items), ["season-1", "movie-specials", "specials"]);
});

test("seasonHeading localizes Specials regardless of an upstream label", () => {
  const t = (
    key: string,
    values?: Record<string, string | number | boolean | null | undefined>,
  ) =>
    key === "title.specials"
      ? "Specials"
      : `Season ${String(values?.number ?? "")}`.trim();

  assert.equal(
    seasonHeading(
      { ...collection("specials", "0", "SPECIALS"), label: "特別編" },
      t,
    ),
    "Specials",
  );
  assert.equal(
    seasonHeading(
      { ...collection("season-zero", "0", "SEASON"), label: "特別編" },
      t,
    ),
    "Specials",
  );
  assert.equal(
    seasonHeading(
      { ...collection("season-2", "2"), label: "Hidden Inventory" },
      t,
    ),
    "Season 2: Hidden Inventory",
  );
});

test("buildSeriesTimelineItems ignores linked S00 episode for movie placement", () => {
  const items = buildSeriesTimelineItems(
    [
      collection("season-2", "2"),
      collection("season-3", "3"),
      collection("specials", "0", "specials"),
    ],
    [
      link("linked-movie", {
        narrativeOrder: "2.5",
        linkedEpisodeId: "episode-s00e13",
      }),
    ],
  );

  assert.deepEqual(itemIds(items), [
    "season-3",
    "linked-movie",
    "season-2",
    "specials",
  ]);
});

test("buildSeriesTimelineItems renders movie-only timelines", () => {
  const items = buildSeriesTimelineItems([], [link("movie-only")]);

  assert.deepEqual(itemIds(items), ["movie-only"]);
});

function episode(
  id: string,
  episodeNumber: string,
  layout?: [number, number, string | null],
): CollectionEpisode {
  return {
    id,
    titleId: "title-1",
    collectionId: "season-1",
    episodeType: "standard",
    episodeNumber,
    seasonNumber: "1",
    episodeLabel: null,
    title: `Fixture Episode ${episodeNumber}`,
    airDate: null,
    durationSeconds: null,
    isFiller: false,
    isRecap: false,
    absoluteNumber: null,
    monitored: true,
    mediaAvailability: { state: "MISSING", primaryQualityLabel: null },
    createdAt: "2026-01-01T00:00:00Z",
    ...(layout
      ? {
          layoutSeasonNumber: layout[0],
          layoutEpisodeNumber: layout[1],
          layoutSeasonName: layout[2],
        }
      : {}),
  };
}

const seasonT = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) =>
  key === "title.seasonNumber" ? `Season ${String(values?.number ?? "")}` : key;

test("episodes without a layout keep the official newest-first order", () => {
  const episodes = [episode("a", "2"), episode("b", "10"), episode("c", "1")];
  const official = [...episodes].sort(
    (left, right) => episodeSortValue(right) - episodeSortValue(left),
  );
  const ordered = [...episodes].sort(compareEpisodesNewestFirst);

  assert.deepEqual(
    ordered.map((item) => item.id),
    official.map((item) => item.id),
  );
  assert.equal(layoutSeasonHeadings(ordered, seasonT).size, 0);
  assert.deepEqual(episodeDisplayNumber(episodes[0]), {
    shown: "2",
    official: null,
  });
});

test("a split season groups by layout season with the official number kept", () => {
  const episodes = [
    episode("e1", "1", [1, 1, null]),
    episode("e13", "13", [2, 1, "Fixture Saga Part 2"]),
    episode("e12", "12", [1, 12, null]),
    episode("e14", "14", [2, 2, "Fixture Saga Part 2"]),
  ];
  const ordered = [...episodes].sort(compareEpisodesNewestFirst);

  assert.deepEqual(
    ordered.map((item) => item.id),
    ["e14", "e13", "e12", "e1"],
  );
  assert.deepEqual(
    [...layoutSeasonHeadings(ordered, seasonT)],
    [
      ["e14", "Season 2: Fixture Saga Part 2"],
      ["e12", "Season 1"],
    ],
  );
  assert.deepEqual(episodeDisplayNumber(episodes[1]), {
    shown: "1",
    official: "S01E13",
  });
});

test("a newly aired episode not mapped yet still sorts first", () => {
  const episodes = [
    episode("e13", "13", [2, 1, "Fixture Saga Part 2"]),
    episode("e15", "15"),
    episode("e14", "14", [2, 2, "Fixture Saga Part 2"]),
    episode("e12", "12", [1, 12, null]),
  ];
  const ordered = [...episodes].sort(compareEpisodesNewestFirst);

  assert.deepEqual(
    ordered.map((item) => item.id),
    ["e15", "e14", "e13", "e12"],
  );
  assert.deepEqual(
    [...layoutSeasonHeadings(ordered, seasonT)],
    [
      ["e15", "seriesOverview.layoutSeasonOther"],
      ["e14", "Season 2: Fixture Saga Part 2"],
      ["e12", "Season 1"],
    ],
  );
});

test("an episode without a number has nothing to search for", () => {
  assert.equal(
    episodeSearchScope({ seasonNumber: null, episodeNumber: null }, "1"),
    null,
  );
  assert.equal(
    episodeSearchScope({ seasonNumber: null, episodeNumber: "4" }, null),
    null,
  );
  assert.deepEqual(
    episodeSearchScope({ seasonNumber: null, episodeNumber: "4" }, "2"),
    { season: "2", episode: "4" },
  );
  assert.deepEqual(
    episodeSearchScope({ seasonNumber: "0", episodeNumber: "3" }, "1"),
    { season: "0", episode: "3" },
  );
});
