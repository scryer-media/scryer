import assert from "node:assert/strict";
import test from "node:test";

import {
  catalogFilterSignature,
  emptyCatalogFilters,
  normalizeCatalogFilters,
  type CatalogFilterState,
} from "./catalog-filter-persistence.ts";
import {
  discoveryFilterSignature,
  discoveryHomeFiltersFromState,
  emptyDiscoveryFilterState,
  type DiscoveryFilterState,
} from "./discovery-filter-state.ts";
import {
  libraryFilesConditionSignature,
  normalizeLibraryFilesConditions,
  type LibraryFilesConditions,
} from "./library-files-saved-filter.ts";
import {
  calendarFilterSignature,
  emptyCalendarFilters,
  emptyHistoryFilters,
  emptyWantedFilters,
  historyFilterSignature,
  wantedFilterSignature,
  type CalendarFilterState,
  type HistoryFilterState,
  type WantedFilterState,
} from "./page-filter-state.ts";
import {
  SAVED_FILTER_VERSION,
  calendarStateFromPortable,
  catalogStateFromPortable,
  discoverStateFromPortable,
  filesStateFromPortable,
  historyStateFromPortable,
  portableFromCalendar,
  portableFromCatalog,
  portableFromDiscover,
  portableFromFiles,
  portableFromHistory,
  portableFromWanted,
  readSavedFilter,
  savedFilterConditionCount,
  savedFilterConditions,
  wantedStateFromPortable,
  type LibraryFilesFilterReader,
} from "./saved-filter-conditions.ts";
import type { TitleCatalogAdvancedFilters } from "./title-catalog-query.ts";

/** What a filter stores, as it comes back from the server. */
function stored(conditions: Record<string, unknown>): unknown {
  return JSON.parse(JSON.stringify(conditions));
}

const RATING_ROW = {
  id: "r1",
  source: "imdb",
  operator: "AT_LEAST" as const,
  value: "7",
  maximum: "",
  minimumVotes: null,
};

const CERTIFICATION_ROW = {
  id: "n1",
  field: "CERTIFICATION_LEVEL" as const,
  operator: "AT_MOST" as const,
  value: "2",
  maximum: "",
};

function title(
  updates: Partial<TitleCatalogAdvancedFilters>,
): TitleCatalogAdvancedFilters {
  return { ...emptyWantedFilters().title, ...updates };
}

function catalog(
  advanced: Partial<TitleCatalogAdvancedFilters>,
  rest: Partial<Omit<CatalogFilterState, "advanced">> = {},
): CatalogFilterState {
  return { ...emptyCatalogFilters(), ...rest, advanced: title(advanced) };
}

test("each page's filter round-trips through what it stores", () => {
  const catalogState = catalog(
    {
      genreTagKeys: ["drama"],
      ratings: [RATING_ROW],
      numbers: [CERTIFICATION_ROW],
      seasonsMonitored: ["SOME"],
    },
    { query: "sample", libraryIds: ["lib-1"] },
  );
  const catalogRead = readSavedFilter(
    stored(savedFilterConditions(portableFromCatalog(catalogState))),
    "MOVIES",
  );
  assert.ok(catalogRead);
  const catalogBack = catalogStateFromPortable(catalogRead, "MOVIES", "MOVIES");
  assert.equal(catalogBack.skipped, 0);
  assert.equal(
    catalogFilterSignature(catalogBack.state),
    catalogFilterSignature(catalogState),
  );

  const discoverState: DiscoveryFilterState = {
    ...emptyDiscoveryFilterState(),
    contentTypes: ["SERIES"],
    studioSlugs: ["studio-a"],
    excludeGenreTagKeys: ["horror"],
    maximumYear: 2010,
    ratings: [RATING_ROW],
    values: { ORIGINAL_LANGUAGE: { include: ["xx"], exclude: [] } },
    texts: [
      { id: "t1", field: "TITLE", operator: "STARTS_WITH", value: "Zulu" },
      { id: "t2", field: "ORIGINAL_TITLE", operator: "CONTAINS", value: "Yan" },
    ],
    numbers: [{ ...CERTIFICATION_ROW, field: "MINIMUM_AGE", value: "12" }],
  };
  const discoverRead = readSavedFilter(
    stored(savedFilterConditions(portableFromDiscover(discoverState))),
    "DISCOVER",
  );
  assert.ok(discoverRead);
  const discoverBack = discoverStateFromPortable(discoverRead, "DISCOVER");
  assert.equal(discoverBack.skipped, 0);
  assert.equal(
    discoveryFilterSignature(discoverBack.state),
    discoveryFilterSignature(discoverState),
  );

  const wantedState: WantedFilterState = {
    ...emptyWantedFilters(),
    title: title({ numbers: [CERTIFICATION_ROW] }),
    itemTypes: { include: ["EPISODE"], exclude: [] },
  };
  const wantedRead = readSavedFilter(
    stored(savedFilterConditions(portableFromWanted(wantedState))),
    "WANTED",
  );
  assert.ok(wantedRead);
  const wantedBack = wantedStateFromPortable(wantedRead, "WANTED");
  assert.equal(wantedBack.skipped, 0);
  assert.equal(
    wantedFilterSignature(wantedBack.state),
    wantedFilterSignature(wantedState),
  );

  const calendarState: CalendarFilterState = {
    ...emptyCalendarFilters(),
    kinds: { include: ["SEASON_FINALE"], exclude: [] },
    episodeTitles: [
      {
        id: "e1",
        field: "EPISODE_TITLE",
        operator: "CONTAINS",
        value: "Pilot",
      },
    ],
  };
  const calendarRead = readSavedFilter(
    stored(savedFilterConditions(portableFromCalendar(calendarState))),
    "CALENDAR",
  );
  assert.ok(calendarRead);
  const calendarBack = calendarStateFromPortable(calendarRead, "CALENDAR");
  assert.equal(calendarBack.skipped, 0);
  assert.equal(
    calendarFilterSignature(calendarBack.state),
    calendarFilterSignature(calendarState),
  );

  const historyState: HistoryFilterState = {
    ...emptyHistoryFilters(),
    title: title({ genreTagKeys: ["drama"] }),
    eventTime: {
      id: "h1",
      operator: "BEFORE",
      days: "",
      date: "2026-01-02",
      endDate: "",
    },
    actorKinds: { include: [], exclude: ["SYSTEM"] },
  };
  const historyRead = readSavedFilter(
    stored(savedFilterConditions(portableFromHistory(historyState))),
    "HISTORY",
  );
  assert.ok(historyRead);
  const historyBack = historyStateFromPortable(historyRead, "HISTORY");
  assert.equal(historyBack.skipped, 0);
  assert.equal(
    historyFilterSignature(historyBack.state),
    historyFilterSignature(historyState),
  );
});

test("a filter saved by one page applies its title conditions on another", () => {
  const conditions = stored(
    savedFilterConditions(
      portableFromWanted({
        ...emptyWantedFilters(),
        title: title({ genreTagKeys: ["drama"], numbers: [CERTIFICATION_ROW] }),
        itemTypes: { include: ["MOVIE"], exclude: [] },
      }),
    ),
  );
  const portable = readSavedFilter(conditions, "WANTED");
  assert.ok(portable);
  // History has no item types: it takes the title conditions and says it
  // left one condition out.
  const history = historyStateFromPortable(portable, "WANTED");
  assert.deepEqual(history.state.title.genreTagKeys, ["drama"]);
  assert.equal(history.state.title.numbers.length, 1);
  assert.equal(history.skipped, 1);
  // Discover asks for both title conditions too.
  const discover = discoverStateFromPortable(portable, "WANTED");
  assert.deepEqual(discover.state.genreTagKeys, ["drama"]);
  assert.deepEqual(
    discoveryHomeFiltersFromState(discover.state, ["MOVIE", "SERIES"]).numbers,
    [{ field: "CERTIFICATION_LEVEL", operator: "AT_MOST", value: 2 }],
  );
  assert.equal(discover.skipped, 1);
});

test("Discover leaves out title conditions it cannot ask for", () => {
  const portable = readSavedFilter(
    stored(
      savedFilterConditions(
        portableFromCatalog(
          catalog({
            genreTagKeys: ["drama"],
            seasonsMonitored: ["SOME"],
            numbers: [
              CERTIFICATION_ROW,
              {
                id: "n2",
                field: "RUNTIME",
                operator: "AT_LEAST",
                value: "90",
                maximum: "",
              },
            ],
          }),
        ),
      ),
    ),
    "SERIES",
  );
  assert.ok(portable);
  const discover = discoverStateFromPortable(portable, "SERIES");
  assert.deepEqual(
    discover.state.numbers.map((row) => row.field),
    ["CERTIFICATION_LEVEL"],
  );
  // Seasons monitored and runtime stay behind.
  assert.equal(discover.skipped, 2);
});

test("a catalog's filter keeps to that catalog's media type on Discover", () => {
  const portable = readSavedFilter(
    stored(
      savedFilterConditions(
        portableFromCatalog(catalog({ genreTagKeys: ["drama"] })),
      ),
    ),
    "ANIME",
  );
  assert.ok(portable);
  const discover = discoverStateFromPortable(portable, "ANIME");
  assert.deepEqual(discover.state.contentTypes, ["ANIME"]);
  assert.equal(discover.skipped, 0);
  // A Discover filter that names no media type stays open to every one.
  const open = readSavedFilter(
    stored(
      savedFilterConditions(portableFromDiscover(emptyDiscoveryFilterState())),
    ),
    "DISCOVER",
  );
  assert.ok(open);
  assert.deepEqual(
    discoverStateFromPortable(open, "DISCOVER").state.contentTypes,
    [],
  );
});

test("libraries carry only within the catalog the filter was saved on", () => {
  const portable = readSavedFilter(
    stored(
      savedFilterConditions(
        portableFromCatalog(
          catalog({ genreTagKeys: ["drama"] }, { libraryIds: ["lib-1"] }),
        ),
      ),
    ),
    "MOVIES",
  );
  assert.ok(portable);
  const same = catalogStateFromPortable(portable, "MOVIES", "MOVIES");
  assert.deepEqual(same.state.libraryIds, ["lib-1"]);
  assert.equal(same.skipped, 0);
  const other = catalogStateFromPortable(portable, "MOVIES", "SERIES");
  assert.deepEqual(other.state.libraryIds, []);
  assert.deepEqual(other.state.advanced.genreTagKeys, ["drama"]);
  assert.equal(other.skipped, 1);
});

test("a filter saved in the page-only form is read with its own page", () => {
  const state = normalizeCatalogFilters(
    catalog({ genreTagKeys: ["drama"] }, { query: "sample" }),
  );
  const portable = readSavedFilter({ version: 1, state }, "MOVIES");
  assert.ok(portable);
  const back = catalogStateFromPortable(portable, "MOVIES", "MOVIES");
  assert.equal(
    catalogFilterSignature(back.state),
    catalogFilterSignature(state),
  );
  // The same filter on History brings its genres along and leaves the search.
  const history = historyStateFromPortable(portable, "MOVIES");
  assert.deepEqual(history.state.title.genreTagKeys, ["drama"]);
  // The search, and keeping to movies, stay behind.
  assert.equal(history.skipped, 2);
  assert.equal(savedFilterConditionCount({ version: 1, state }, "MOVIES"), 2);
});

test("unknown versions and malformed blocks are never applied", () => {
  assert.equal(
    readSavedFilter({ version: SAVED_FILTER_VERSION + 1 }, "MOVIES"),
    null,
  );
  assert.equal(readSavedFilter({ version: "2" }, "MOVIES"), null);
  assert.equal(readSavedFilter(null, "MOVIES"), null);
  assert.equal(readSavedFilter("nonsense", "MOVIES"), null);
  assert.equal(savedFilterConditionCount(null, "WANTED"), null);
  // A readable version with unreadable parts reads as no conditions.
  const portable = readSavedFilter(
    { version: SAVED_FILTER_VERSION, title: "nonsense", wanted: 4 },
    "WANTED",
  );
  assert.ok(portable);
  const wanted = wantedStateFromPortable(portable, "WANTED");
  assert.equal(
    wantedFilterSignature(wanted.state),
    wantedFilterSignature(emptyWantedFilters()),
  );
  assert.equal(wanted.skipped, 0);
});

test("pages that list every media type count a catalog's media type as left out", () => {
  const portable = readSavedFilter(
    stored(
      savedFilterConditions(
        portableFromCatalog(catalog({ numbers: [CERTIFICATION_ROW] })),
      ),
    ),
    "MOVIES",
  );
  assert.ok(portable);
  for (const read of [
    wantedStateFromPortable(portable, "MOVIES"),
    calendarStateFromPortable(portable, "MOVIES"),
    historyStateFromPortable(portable, "MOVIES"),
  ]) {
    assert.equal(read.skipped, 1);
  }
  assert.equal(wantedStateFromPortable(portable, "WANTED").skipped, 0);
});

const FILES_CONDITIONS: LibraryFilesConditions = {
  search: "ember",
  libraryIds: ["lib-1", "lib-2"],
  qualityLabels: ["WEB-DL 1080p"],
  releaseGroups: ["GROUP"],
  roles: ["ADDITIONAL"],
  unassignedOnly: true,
};
const FILES_READER: LibraryFilesFilterReader = {
  libraryIds: ["lib-1", "lib-2"],
  hasEpisodes: true,
  canViewReleaseGroup: () => true,
};

function filesFilter() {
  const conditions = stored(
    savedFilterConditions(portableFromFiles(FILES_CONDITIONS)),
  );
  assert.equal(savedFilterConditionCount(conditions, "MOVIE_FILES"), 6);
  const portable = readSavedFilter(conditions, "MOVIE_FILES");
  assert.ok(portable);
  return portable;
}

test("a Files filter round-trips through what it stores", () => {
  const back = filesStateFromPortable(filesFilter(), FILES_READER);
  assert.equal(back.skipped, 0);
  assert.deepEqual(back.state, FILES_CONDITIONS);
  assert.equal(
    libraryFilesConditionSignature(back.state),
    libraryFilesConditionSignature(FILES_CONDITIONS),
  );
});

test("a Files page leaves out and counts what it cannot ask for", () => {
  const read = (reader: Partial<LibraryFilesFilterReader>) =>
    filesStateFromPortable(filesFilter(), { ...FILES_READER, ...reader });

  const oneLibrary = read({ libraryIds: ["lib-2", "lib-3"] });
  assert.deepEqual(oneLibrary.state.libraryIds, ["lib-2"]);
  assert.equal(oneLibrary.skipped, 1);
  const noLibrary = read({ libraryIds: ["lib-3"] });
  assert.deepEqual(noLibrary.state.libraryIds, []);
  assert.equal(noLibrary.skipped, 1);
  // Libraries that could not be loaded are not taken for missing ones.
  assert.equal(read({ libraryIds: null }).skipped, 0);

  const films = read({ hasEpisodes: false });
  assert.equal(films.state.unassignedOnly, false);
  assert.equal(films.skipped, 1);

  // Judged on the libraries that stay, which are the ones the page will show.
  const groups = read({
    libraryIds: ["lib-2"],
    canViewReleaseGroup: (ids) => ids.includes("lib-1"),
  });
  assert.deepEqual(groups.state.releaseGroups, []);
  assert.equal(groups.skipped, 2);

  const nothing = read({
    libraryIds: [],
    hasEpisodes: false,
    canViewReleaseGroup: () => false,
  });
  assert.equal(nothing.skipped, 3);
  assert.equal(nothing.state.search, "ember");
});

test("a Files page takes the search and libraries of a catalog's filter", () => {
  const portable = readSavedFilter(
    stored(
      savedFilterConditions(
        portableFromCatalog(
          catalog(
            { genreTagKeys: ["drama"] },
            { query: "ember", libraryIds: ["lib-1", "lib-9"] },
          ),
        ),
      ),
    ),
    "SERIES",
  );
  assert.ok(portable);
  const files = filesStateFromPortable(portable, FILES_READER);
  assert.deepEqual(
    files.state,
    normalizeLibraryFilesConditions({
      search: "ember",
      libraryIds: ["lib-1"],
    }),
  );
  assert.equal(files.skipped, 2);
});

test("every other page leaves a Files filter's conditions out and counts them", () => {
  const portable = filesFilter();
  for (const reading of [
    catalogStateFromPortable(portable, "MOVIE_FILES", "SERIES"),
    discoverStateFromPortable(portable, "MOVIE_FILES"),
    wantedStateFromPortable(portable, "MOVIE_FILES"),
    calendarStateFromPortable(portable, "MOVIE_FILES"),
    historyStateFromPortable(portable, "MOVIE_FILES"),
  ]) {
    assert.equal(reading.skipped, 6);
  }
  assert.equal(
    catalogFilterSignature(
      catalogStateFromPortable(portable, "MOVIE_FILES", "SERIES").state,
    ),
    catalogFilterSignature(emptyCatalogFilters()),
  );
});
