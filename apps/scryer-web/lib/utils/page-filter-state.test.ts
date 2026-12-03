import assert from "node:assert/strict";
import test from "node:test";

import {
  SAVED_PAGE_FILTER_VERSION,
  calendarFilterConditionCount,
  calendarFilterInput,
  calendarFilterSignature,
  emptyCalendarFilters,
  emptyHistoryFilters,
  emptyWantedFilters,
  historyFilterConditionCount,
  historyFilterFields,
  historyFilterSignature,
  normalizeCalendarFilters,
  normalizeHistoryFilters,
  normalizeWantedFilters,
  pageFiltersFromSaved,
  pageOptionLibraryIds,
  savedPageFilterConditions,
  wantedFilterConditionCount,
  wantedFilterSignature,
  wantedFilterVariables,
  type CalendarFilterState,
  type HistoryFilterState,
  type WantedFilterState,
} from "./page-filter-state.ts";

test("empty page filters narrow nothing", () => {
  assert.deepEqual(wantedFilterVariables(emptyWantedFilters()), {
    titleFilter: null,
    itemTypes: null,
    excludeItemTypes: null,
  });
  assert.equal(calendarFilterInput(emptyCalendarFilters()), null);
  assert.deepEqual(historyFilterFields(emptyHistoryFilters()), {});
  assert.equal(wantedFilterConditionCount(emptyWantedFilters()), 0);
  assert.equal(calendarFilterConditionCount(emptyCalendarFilters()), 0);
  assert.equal(historyFilterConditionCount(emptyHistoryFilters()), 0);
});

test("wanted item types reach the wire in a fixed order", () => {
  const state: WantedFilterState = {
    ...emptyWantedFilters(),
    itemTypes: { include: ["SPECIAL", "MOVIE"], exclude: ["EPISODE"] },
  };
  assert.deepEqual(wantedFilterVariables(state), {
    titleFilter: null,
    itemTypes: ["MOVIE", "SPECIAL"],
    excludeItemTypes: ["EPISODE"],
  });
  assert.equal(wantedFilterConditionCount(state), 2);
});

test("wanted title conditions use the catalog's wire form", () => {
  const state: WantedFilterState = {
    ...emptyWantedFilters(),
    title: {
      ...emptyWantedFilters().title,
      texts: [
        { id: "a", field: "TITLE", operator: "CONTAINS", value: " Alpha " },
        { id: "b", field: "TITLE", operator: "CONTAINS", value: "   " },
      ],
    },
  };
  const variables = wantedFilterVariables(state);
  assert.deepEqual(variables.titleFilter?.texts, [
    { field: "TITLE", operator: "CONTAINS", value: "Alpha" },
  ]);
  assert.equal(wantedFilterConditionCount(state), 1);
});

test("a row still being typed does not change the signature", () => {
  const typed: CalendarFilterState = {
    ...emptyCalendarFilters(),
    episodeTitles: [
      { id: "a", field: "EPISODE_TITLE", operator: "CONTAINS", value: "" },
    ],
  };
  assert.equal(
    calendarFilterSignature(typed),
    calendarFilterSignature(emptyCalendarFilters()),
  );
  assert.equal(calendarFilterInput(typed), null);
});

test("calendar filter carries kinds and episode titles", () => {
  const state: CalendarFilterState = {
    ...emptyCalendarFilters(),
    kinds: { include: ["SEASON_FINALE"], exclude: ["SPECIAL"] },
    episodeTitles: [
      {
        id: "a",
        field: "EPISODE_TITLE",
        operator: "STARTS_WITH",
        value: "Pilot",
      },
    ],
  };
  assert.deepEqual(calendarFilterInput(state), {
    kinds: ["SEASON_FINALE"],
    excludeKinds: ["SPECIAL"],
    episodeTitle: [{ operator: "STARTS_WITH", value: "Pilot" }],
  });
  assert.equal(calendarFilterConditionCount(state), 3);
});

test("history event time is sent only once complete", () => {
  const typing: HistoryFilterState = {
    ...emptyHistoryFilters(),
    eventTime: {
      id: "a",
      operator: "IN_LAST",
      days: "",
      date: "",
      endDate: "",
    },
  };
  assert.deepEqual(historyFilterFields(typing), {});
  assert.equal(
    historyFilterSignature(typing),
    historyFilterSignature(emptyHistoryFilters()),
  );

  const complete: HistoryFilterState = {
    eventTime: { ...typing.eventTime!, days: "7" },
    actorKinds: { include: ["USER"], exclude: [] },
  };
  // Days are the viewer's: the browser's offset from UTC goes with them.
  assert.deepEqual(historyFilterFields(complete, -420), {
    eventTime: { operator: "IN_LAST", days: 7, utcOffsetMinutes: -420 },
    actorKinds: ["USER"],
  });
  assert.equal(historyFilterConditionCount(complete), 2);

  const between: HistoryFilterState = {
    ...emptyHistoryFilters(),
    eventTime: {
      id: "b",
      operator: "BETWEEN",
      days: "",
      date: "2026-03-10",
      endDate: "2026-03-01",
    },
  };
  assert.deepEqual(historyFilterFields(between), {});
});

test("stored state keeps only known values", () => {
  assert.deepEqual(
    normalizeWantedFilters({
      itemTypes: { include: ["MOVIE", "BOGUS", 4], exclude: ["MOVIE"] },
    }).itemTypes,
    { include: [], exclude: ["MOVIE"] },
  );
  assert.deepEqual(
    normalizeCalendarFilters({
      kinds: { include: ["SPECIAL"], exclude: "SPECIAL" },
      episodeTitles: [
        { id: "x", field: "TITLE", operator: "CONTAINS", value: "a" },
        { id: "y", field: "EPISODE_TITLE", operator: "IS", value: "b" },
      ],
    }),
    {
      ...emptyCalendarFilters(),
      kinds: { include: ["SPECIAL"], exclude: [] },
      episodeTitles: [
        { id: "y", field: "EPISODE_TITLE", operator: "IS", value: "b" },
      ],
    },
  );
  assert.equal(
    normalizeHistoryFilters({ eventTime: { operator: "SOMETIME" } }).eventTime,
    null,
  );
  assert.deepEqual(normalizeHistoryFilters(null), emptyHistoryFilters());
});

test("saved page filters round trip and refuse other versions", () => {
  const state: HistoryFilterState = {
    eventTime: {
      id: "a",
      operator: "BEFORE",
      days: "",
      date: "2026-01-02",
      endDate: "",
    },
    actorKinds: { include: [], exclude: ["SYSTEM"] },
  };
  const saved = savedPageFilterConditions(state, normalizeHistoryFilters);
  assert.equal(saved.version, SAVED_PAGE_FILTER_VERSION);
  const restored = pageFiltersFromSaved(saved, normalizeHistoryFilters);
  assert.ok(restored);
  assert.equal(historyFilterSignature(restored), historyFilterSignature(state));
  assert.equal(
    pageFiltersFromSaved(
      { version: SAVED_PAGE_FILTER_VERSION + 1, state },
      normalizeHistoryFilters,
    ),
    null,
  );
  assert.equal(
    wantedFilterSignature(
      pageFiltersFromSaved(
        savedPageFilterConditions(emptyWantedFilters(), normalizeWantedFilters),
        normalizeWantedFilters,
      )!,
    ),
    wantedFilterSignature(emptyWantedFilters()),
  );
});

test("value lists leave out libraries of facets the user does not see", () => {
  const libraries = [
    { id: "lib-movies", facet: "MOVIE" },
    { id: "lib-anime", facet: "ANIME" },
  ];
  const all = () => true;
  const noAnime = (facet: string) => facet !== "ANIME";
  assert.deepEqual(pageOptionLibraryIds(libraries, [], all), []);
  assert.deepEqual(pageOptionLibraryIds(libraries, [], noAnime), [
    "lib-movies",
  ]);
  assert.deepEqual(pageOptionLibraryIds(libraries, ["lib-anime"], noAnime), [
    "lib-anime",
  ]);
});

test("title date conditions on Wanted and Calendar count the viewer's days", () => {
  const title = {
    ...emptyWantedFilters().title,
    dates: [
      {
        id: "a",
        kind: "ADDED" as const,
        operator: "IN_LAST" as const,
        days: "7",
        date: "",
        endDate: "",
      },
    ],
  };
  const wanted = wantedFilterVariables({ ...emptyWantedFilters(), title }, 540);
  assert.equal(
    (wanted.titleFilter as { utcOffsetMinutes?: number }).utcOffsetMinutes,
    540,
  );
  const calendar = calendarFilterInput(
    { ...emptyCalendarFilters(), title },
    -420,
  );
  assert.equal(
    (calendar?.titleFilter as { utcOffsetMinutes?: number }).utcOffsetMinutes,
    -420,
  );
  // A title condition that counts no days sends no offset.
  const named = wantedFilterVariables(
    {
      ...emptyWantedFilters(),
      title: {
        ...emptyWantedFilters().title,
        texts: [
          { id: "b", field: "TITLE", operator: "CONTAINS", value: "Alpha" },
        ],
      },
    },
    540,
  );
  assert.equal("utcOffsetMinutes" in (named.titleFilter ?? {}), false);
});
