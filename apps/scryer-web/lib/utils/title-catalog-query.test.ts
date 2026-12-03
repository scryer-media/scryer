import assert from "node:assert/strict";
import test from "node:test";

import {
  EMPTY_TITLE_ADVANCED_FILTERS,
  loadTitleCatalogSelection,
  EMPTY_TITLE_QUICK_FILTERS,
  buildTitleCatalogQueryVariables,
  titleCatalogProjectionForTable,
  titleCatalogQueryKey,
  titleCatalogAdvancedFiltersActive,
  titleCatalogFilterInput,
  titleCatalogFilterWithViewerDays,
  titleCatalogNumberInput,
  titleCatalogRatingInput,
  titleCatalogSortInput,
  type TitleCatalogAdvancedFilters,
} from "./title-catalog-query.ts";

test("select all materializes off-page records with their action context", async () => {
  const records = Array.from({ length: 5 }, (_, index) => ({
    id: `title-${index}`,
    libraryId: `library-${index % 2}`,
    monitored: index % 2 === 0,
    rootFolderId: `root-${index}`,
  }));
  const offsets: number[] = [];
  const selected = await loadTitleCatalogSelection(
    2,
    async (offset) => {
      offsets.push(offset);
      return {
        items: records.slice(offset, offset + 2),
        hasMore: offset + 2 < records.length,
      };
    },
    () => true,
  );
  assert.deepEqual(offsets, [0, 2, 4]);
  assert.deepEqual(selected, records);
});

test("selection discards stale pages and never returns partial records on failure", async () => {
  let calls = 0;
  const stale = await loadTitleCatalogSelection(
    2,
    async () => {
      calls += 1;
      return { items: [{ id: "old-title" }], hasMore: true };
    },
    () => false,
  );
  assert.equal(stale, null);
  assert.equal(calls, 1);
  await assert.rejects(
    loadTitleCatalogSelection(
      2,
      async (offset) => {
        if (offset) throw new Error("page failed");
        return { items: [{ id: "first-title" }], hasMore: true };
      },
      () => true,
    ),
    /page failed/,
  );
  await assert.rejects(
    loadTitleCatalogSelection(
      2,
      async () => ({
        items: [],
        hasMore: true,
      }),
      () => true,
    ),
  );
});

test("title catalog variables include quick filters like 0.16.6", () => {
  const variables = buildTitleCatalogQueryVariables({
    facet: "series",
    libraryIds: ["series-main"],
    query: " Fringe ",
    filters: {
      monitored: true,
      unmonitored: false,
      continuing: true,
      ended: false,
    },
    sort: { key: "name", direction: "asc" },
    limit: 300,
    offset: 0,
  });

  assert.deepEqual(variables, {
    facet: "series",
    libraryIds: ["series-main"],
    query: "Fringe",
    filter: {
      monitored: true,
      contentStatuses: ["CONTINUING"],
    },
    sort: { key: "TITLE", direction: "ASC" },
    limit: 300,
    offset: 0,
  });
});

test("title catalog variables include normalized advanced filters", () => {
  const variables = buildTitleCatalogQueryVariables({
    facet: "movie",
    libraryIds: ["library-1"],
    query: "",
    filters: EMPTY_TITLE_QUICK_FILTERS,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      rootFolderIds: ["root-2", "root-1"],
      genreTagKeys: ["canonical:genre:beta", "canonical:genre:alpha"],
      themeTagKeys: ["canonical:theme:sample"],
      userTagLabels: ["Needs  Review", "keep"],
      minimumYear: 2000,
      maximumYear: 2020,
      minimumRating: 7.5,
      presences: [],
      needsAttention: false,
    },
    sort: { key: "name", direction: "asc" },
    limit: 72,
    offset: 0,
  });

  assert.deepEqual(variables.filter, {
    monitored: null,
    contentStatuses: [],
    rootFolderIds: ["root-1", "root-2"],
    genreTagKeys: ["canonical:genre:alpha", "canonical:genre:beta"],
    themeTagKeys: ["canonical:theme:sample"],
    tags: ["keep", "needs review"],
    minimumYear: 2000,
    maximumYear: 2020,
    minimumRating: 7.5,
  });
});

test("a user-tag filter alone is enough to send a filter input", () => {
  const variables = buildTitleCatalogQueryVariables({
    facet: "series",
    libraryIds: [],
    query: "",
    filters: EMPTY_TITLE_QUICK_FILTERS,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      userTagLabels: ["keep"],
    },
    sort: { key: "name", direction: "asc" },
    limit: 72,
    offset: 0,
  });

  assert.deepEqual(variables.filter, {
    monitored: null,
    contentStatuses: [],
    tags: ["keep"],
  });
});

test("a presence filter alone is enough to send a filter input", () => {
  const variables = buildTitleCatalogQueryVariables({
    facet: "series",
    libraryIds: [],
    query: "",
    filters: EMPTY_TITLE_QUICK_FILTERS,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      presences: ["PARTIAL"],
    },
    sort: { key: "name", direction: "asc" },
    limit: 72,
    offset: 0,
  });

  assert.deepEqual(variables.filter, {
    monitored: null,
    contentStatuses: [],
    presences: ["PARTIAL"],
  });
});

test("the attention toggle is the only boolean that reaches the wire as true", () => {
  const forAttention = (needsAttention: boolean) =>
    buildTitleCatalogQueryVariables({
      facet: "movie",
      libraryIds: [],
      query: "",
      filters: EMPTY_TITLE_QUICK_FILTERS,
      advancedFilters: { ...EMPTY_TITLE_ADVANCED_FILTERS, needsAttention },
      sort: { key: "name", direction: "asc" },
      limit: 72,
      offset: 0,
    }).filter;

  assert.deepEqual(forAttention(true), {
    monitored: null,
    contentStatuses: [],
    needsAttention: true,
  });
  // Off is the absence of the filter, not a request for titles without problems.
  assert.equal(forAttention(false), null);
});

test("the query key separates presences and ignores picking none", () => {
  const base = {
    facet: "series",
    query: "",
    libraryIds: [],
    filters: EMPTY_TITLE_QUICK_FILTERS,
    sort: { key: "name", direction: "asc" },
  };
  const key = (presences: TitleCatalogAdvancedFilters["presences"]) =>
    titleCatalogQueryKey({
      ...base,
      advancedFilters: { ...EMPTY_TITLE_ADVANCED_FILTERS, presences },
    });

  assert.notEqual(key(["MISSING"]), key([]));
  assert.notEqual(key(["MISSING"]), key(["COMPLETE"]));
  assert.notEqual(key(["MISSING"]), key(["PARTIAL"]));
  // Two picks are one filter however they were clicked, which is why the list is
  // sorted before it reaches the key.
  assert.equal(key(["PARTIAL", "MISSING"]), key(["MISSING", "PARTIAL"]));
  assert.equal(key([]), key([]));
});

test("user-tag filters round-trip through the query key and drop reserved entries", () => {
  const base = {
    facet: "movie",
    query: "",
    libraryIds: [],
    filters: EMPTY_TITLE_QUICK_FILTERS,
    sort: { key: "name", direction: "asc" },
  };

  const unfilteredKey = titleCatalogQueryKey({
    ...base,
    advancedFilters: EMPTY_TITLE_ADVANCED_FILTERS,
  });
  const taggedKey = titleCatalogQueryKey({
    ...base,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      userTagLabels: ["keep"],
    },
  });
  // Selection order and spelling are not part of the filter's identity, but
  // which labels were picked is.
  const reorderedKey = titleCatalogQueryKey({
    ...base,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      userTagLabels: ["archive", "KEEP"],
    },
  });
  const sameSetKey = titleCatalogQueryKey({
    ...base,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      userTagLabels: ["keep", "archive"],
    },
  });
  // A reserved entry can never reach the wire, so it cannot change the key.
  const reservedKey = titleCatalogQueryKey({
    ...base,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      userTagLabels: ["scryer:quality-profile:hd"],
    },
  });

  assert.notEqual(unfilteredKey, taggedKey);
  assert.notEqual(taggedKey, reorderedKey);
  assert.equal(reorderedKey, sameSetKey);
  assert.equal(reservedKey, unfilteredKey);
});

test("title catalog query key changes when advanced filters change", () => {
  const base = {
    facet: "series",
    query: "",
    libraryIds: [],
    filters: EMPTY_TITLE_QUICK_FILTERS,
    sort: { key: "name", direction: "asc" },
  };

  const unfilteredKey = titleCatalogQueryKey({
    ...base,
    advancedFilters: EMPTY_TITLE_ADVANCED_FILTERS,
  });
  const filteredKey = titleCatalogQueryKey({
    ...base,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      rootFolderIds: ["root-1"],
    },
  });

  assert.notEqual(unfilteredKey, filteredKey);
});

test("title catalog variables send all libraries as null", () => {
  const variables = buildTitleCatalogQueryVariables({
    facet: "movie",
    libraryIds: [],
    query: "",
    filters: EMPTY_TITLE_QUICK_FILTERS,
    sort: { key: "added", direction: "desc" },
    limit: 300,
    offset: 0,
  });

  assert.equal(variables.libraryIds, null);
  assert.equal(variables.query, null);
  assert.equal(variables.filter, null);
  assert.deepEqual(variables.sort, { key: "ADDED", direction: "DESC" });
});

test("title catalog query key changes when quick filters change", () => {
  const base = {
    facet: "anime",
    query: "",
    libraryIds: [],
    sort: { key: "name", direction: "asc" },
  };

  const unfilteredKey = titleCatalogQueryKey({
    ...base,
    filters: EMPTY_TITLE_QUICK_FILTERS,
  });
  const filteredKey = titleCatalogQueryKey({
    ...base,
    filters: {
      ...EMPTY_TITLE_QUICK_FILTERS,
      ended: true,
    },
  });

  assert.notEqual(unfilteredKey, filteredKey);
});

test("title catalog sort input maps optional table columns", () => {
  assert.deepEqual(
    titleCatalogSortInput({ key: "runtime", direction: "desc" }),
    {
      key: "RUNTIME",
      direction: "DESC",
    },
  );
  assert.deepEqual(
    titleCatalogSortInput({ key: "ratingMetacriticUser", direction: "desc" }),
    {
      key: "RATING_METACRITIC_USER",
      direction: "DESC",
    },
  );
  assert.deepEqual(
    titleCatalogSortInput({ key: "audioCodec", direction: "asc" }),
    {
      key: "MEDIA_AUDIO_CODEC",
      direction: "ASC",
    },
  );
});

test("title catalog projection requests only visible or sorted optional fields", () => {
  const movieProjection = titleCatalogProjectionForTable({
    facet: "movie",
    visibleColumns: {
      resolution: true,
      ratingImdb: true,
      episodes: true,
    },
    sort: { key: "popularity", direction: "desc" },
  });

  assert.equal(movieProjection.movieMedia, true);
  assert.equal(movieProjection.ratings, true);
  assert.equal(movieProjection.popularity, true);
  assert.equal(movieProjection.episodes, false);
  assert.equal(movieProjection.quality, false);
  assert.equal(movieProjection.profile, false);

  const seriesProjection = titleCatalogProjectionForTable({
    facet: "series",
    visibleColumns: {
      runtime: true,
      episodes: true,
      popularity: true,
      hdr: true,
    },
    sort: { key: "name", direction: "asc" },
  });

  assert.equal(seriesProjection.runtime, true);
  assert.equal(seriesProjection.episodes, true);
  assert.equal(seriesProjection.popularity, false);
  assert.equal(seriesProjection.movieMedia, false);
});

test("title catalog projection splits media quality from the quality profile", () => {
  const movieProjection = titleCatalogProjectionForTable({
    facet: "movie",
    visibleColumns: { quality: true },
    sort: { key: "profile", direction: "asc" },
  });
  assert.equal(movieProjection.quality, true);
  assert.equal(movieProjection.profile, true);

  // Series and anime have no media Quality column, only Profile.
  const seriesProjection = titleCatalogProjectionForTable({
    facet: "series",
    visibleColumns: { quality: true, profile: true },
    sort: { key: "name", direction: "asc" },
  });
  assert.equal(seriesProjection.quality, false);
  assert.equal(seriesProjection.profile, true);

  assert.deepEqual(
    titleCatalogSortInput({ key: "profile", direction: "asc" }),
    { key: "PROFILE", direction: "ASC" },
  );
  assert.deepEqual(
    titleCatalogSortInput({ key: "quality", direction: "asc" }),
    { key: "QUALITY", direction: "ASC" },
  );
});

test("title catalog projection ignores ratings unsupported by active facet", () => {
  const projection = titleCatalogProjectionForTable({
    facet: "series",
    visibleColumns: {
      ratingAnilist: true,
      ratingAnidb: true,
    },
    sort: { key: "ratingAnilist", direction: "desc" },
  });

  assert.equal(projection.ratings, false);
});

test("title catalog query key changes when projection changes", () => {
  const base = {
    facet: "movie",
    query: "",
    libraryIds: [],
    filters: EMPTY_TITLE_QUICK_FILTERS,
    sort: { key: "name", direction: "asc" },
  };

  const baseKey = titleCatalogQueryKey({
    ...base,
    projection: titleCatalogProjectionForTable({
      facet: "movie",
      visibleColumns: {},
      sort: base.sort,
    }),
  });
  const projectedKey = titleCatalogQueryKey({
    ...base,
    projection: titleCatalogProjectionForTable({
      facet: "movie",
      visibleColumns: { ratingImdb: true },
      sort: base.sort,
    }),
  });

  assert.notEqual(baseKey, projectedKey);
});

test("the default advanced filters send no condition", () => {
  assert.equal(
    buildTitleCatalogQueryVariables({
      facet: "movie",
      libraryIds: [],
      query: "",
      filters: EMPTY_TITLE_QUICK_FILTERS,
      advancedFilters: EMPTY_TITLE_ADVANCED_FILTERS,
      sort: { key: "name", direction: "asc" },
      limit: 72,
      offset: 0,
    }).filter,
    null,
  );
  assert.equal(
    titleCatalogAdvancedFiltersActive(EMPTY_TITLE_ADVANCED_FILTERS),
    false,
  );
  // The match and unrated settings say nothing until a rating row exists.
  assert.equal(
    titleCatalogAdvancedFiltersActive({
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      ratingsMatch: "ANY",
      ratingsIncludeUnrated: true,
      values: { COUNTRY: { include: [], exclude: [] } },
    }),
    false,
  );
});

test("only complete condition rows reach the wire", () => {
  const filter = (advanced: Partial<TitleCatalogAdvancedFilters>) => {
    const sent = buildTitleCatalogQueryVariables({
      facet: "series",
      libraryIds: [],
      query: "",
      filters: EMPTY_TITLE_QUICK_FILTERS,
      advancedFilters: { ...EMPTY_TITLE_ADVANCED_FILTERS, ...advanced },
      sort: { key: "name", direction: "asc" },
      limit: 72,
      offset: 0,
    }).filter;
    if (!sent) return sent;
    // The browser's offset rides along with day conditions; it has its own
    // test below.
    const { utcOffsetMinutes: _offset, ...rest } = sent as typeof sent & {
      utcOffsetMinutes?: number;
    };
    return rest;
  };

  assert.equal(
    filter({
      ratings: [
        {
          id: "row-a",
          source: "imdb",
          operator: "BETWEEN",
          value: "8",
          maximum: "7",
          minimumVotes: null,
        },
      ],
      dates: [
        {
          id: "row-b",
          kind: "ADDED",
          operator: "IN_LAST",
          days: "",
          date: "",
          endDate: "",
        },
      ],
      texts: [
        { id: "row-c", field: "PATH", operator: "CONTAINS", value: "  " },
      ],
    }),
    null,
  );

  assert.deepEqual(
    filter({
      ratings: [
        {
          id: "row-a",
          source: "tomatoes",
          operator: "AT_LEAST",
          value: "90",
          maximum: "",
          minimumVotes: "250",
        },
      ],
      ratingsMatch: "ANY",
      dates: [
        {
          id: "row-b",
          kind: "FIRST_AIRED",
          operator: "BETWEEN",
          days: "",
          date: "2001-02-03",
          endDate: "2002-03-04",
        },
      ],
      texts: [
        {
          id: "row-c",
          field: "RELEASE_GROUP",
          operator: "IS_NOT",
          value: " GRP ",
        },
      ],
      numbers: [
        {
          id: "row-d",
          field: "SIZE_ON_DISK",
          operator: "BETWEEN",
          value: "1.5",
          maximum: "2",
        },
      ],
      values: {
        NETWORK: { include: ["Network B", "Network A"], exclude: [] },
        AGE_RATING: { include: [], exclude: ["TV-MA"] },
      },
      excludeGenreTagKeys: ["canonical:genre:beta", "canonical:genre:alpha"],
      seasonsMonitored: ["NONE", "SOME"],
      hasMissingSeason: false,
    }),
    {
      monitored: null,
      contentStatuses: [],
      excludeGenreTagKeys: ["canonical:genre:alpha", "canonical:genre:beta"],
      ratings: [
        {
          source: "tomatoes",
          operator: "AT_LEAST",
          value: 90,
          minimumVotes: 250,
        },
      ],
      ratingsMatch: "ANY",
      values: [
        { field: "NETWORK", include: ["Network A", "Network B"] },
        { field: "AGE_RATING", exclude: ["TV-MA"] },
      ],
      dates: [
        {
          kind: "FIRST_AIRED",
          operator: "BETWEEN",
          date: "2001-02-03",
          endDate: "2002-03-04",
        },
      ],
      texts: [{ field: "RELEASE_GROUP", operator: "IS_NOT", value: "GRP" }],
      numbers: [
        {
          field: "SIZE_ON_DISK",
          operator: "BETWEEN",
          value: 1.5 * 1024 ** 3,
          maximum: 2 * 1024 ** 3,
        },
      ],
      seasonsMonitored: ["SOME", "NONE"],
      hasMissingSeason: false,
    },
  );
});

test("the quality profile filter sends profile ids, never names", () => {
  const filter = buildTitleCatalogQueryVariables({
    facet: "movie",
    libraryIds: [],
    query: "",
    filters: EMPTY_TITLE_QUICK_FILTERS,
    advancedFilters: {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      values: {
        QUALITY_PROFILE: {
          include: ["profile-uhd", "profile-hd"],
          exclude: ["profile-sd"],
        },
      },
    },
    sort: { key: "name", direction: "asc" },
    limit: 72,
    offset: 0,
  }).filter;
  assert.deepEqual(filter?.values, [
    {
      field: "QUALITY_PROFILE",
      include: ["profile-hd", "profile-uhd"],
      exclude: ["profile-sd"],
    },
  ]);
});

test("ages and certification levels are whole numbers within their scale", () => {
  const row = {
    id: "n1",
    field: "CERTIFICATION_LEVEL" as const,
    operator: "BETWEEN" as const,
    value: "1",
    maximum: "3",
  };
  assert.deepEqual(titleCatalogNumberInput(row), {
    field: "CERTIFICATION_LEVEL",
    operator: "BETWEEN",
    value: 1,
    maximum: 3,
  });
  assert.equal(titleCatalogNumberInput({ ...row, maximum: "5" }), null);
  assert.equal(titleCatalogNumberInput({ ...row, value: "1.5" }), null);
  const age = {
    ...row,
    field: "MINIMUM_AGE" as const,
    operator: "AT_LEAST" as const,
  };
  assert.deepEqual(titleCatalogNumberInput({ ...age, value: "13" }), {
    field: "MINIMUM_AGE",
    operator: "AT_LEAST",
    value: 13,
  });
  assert.equal(titleCatalogNumberInput({ ...age, value: "120" }), null);
});

test("rating values stay within the source's own scale", () => {
  const row = (source: string, value: string) => ({
    id: "row-a",
    source,
    operator: "AT_LEAST" as const,
    value,
    maximum: "",
    minimumVotes: null,
  });
  assert.equal(titleCatalogRatingInput(row("letterboxd", "6")), null);
  assert.deepEqual(titleCatalogRatingInput(row("letterboxd", "4.5")), {
    source: "letterboxd",
    operator: "AT_LEAST",
    value: 4.5,
  });
  assert.equal(titleCatalogRatingInput(row("unknownsource", "5")), null);
});

test("filters that count days carry the viewer's offset from UTC", () => {
  const wire = (advanced: Partial<TitleCatalogAdvancedFilters>) =>
    titleCatalogFilterInput(EMPTY_TITLE_QUICK_FILTERS, {
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      ...advanced,
    });
  const added = wire({
    dates: [
      {
        id: "row-a",
        kind: "ADDED",
        operator: "IN_LAST",
        days: "7",
        date: "",
        endDate: "",
      },
    ],
  });
  for (const offset of [-420, 0, 540]) {
    assert.equal(
      (
        titleCatalogFilterWithViewerDays(added, offset) as {
          utcOffsetMinutes?: number;
        }
      ).utcOffsetMinutes,
      offset,
    );
  }
  for (const counted of [
    wire({ hasMissingSeason: true }),
    wire({
      numbers: [
        {
          id: "row-b",
          field: "EPISODE_PROGRESS",
          operator: "AT_LEAST",
          value: "50",
          maximum: "",
        },
      ],
    }),
  ]) {
    assert.deepEqual(titleCatalogFilterWithViewerDays(counted, -420), {
      ...counted,
      utcOffsetMinutes: -420,
    });
  }
  // Nothing counts days: the filter goes out as it was.
  const tags = wire({ genreTagKeys: ["canonical:genre:drama"] });
  assert.equal(titleCatalogFilterWithViewerDays(tags, -420), tags);
  assert.equal(titleCatalogFilterWithViewerDays(null, -420), null);
});
