import assert from "node:assert/strict";
import test from "node:test";

import {
  changeLibraryFilesState,
  clearLibraryFilesFilters,
  hasLibraryFilesFilters,
  libraryFilesConditionCount,
  libraryFilesTotalsVariables,
  libraryFilesVariables,
  parseLibraryFilesUrl,
  seasonNumberOfCollection,
  sortLibraryFilesBy,
  titleFilesPath,
  withoutLibraryFilesParams,
  writeLibraryFilesUrl,
} from "./library-files-url.ts";

const parse = (query: string) =>
  parseLibraryFilesUrl(new URLSearchParams(query));
const write = (state: ReturnType<typeof parse>, over = "") =>
  writeLibraryFilesUrl(new URLSearchParams(over), state).toString();

test("the Filters button counts each condition once, and not the search", () => {
  const state = parse("");
  assert.equal(libraryFilesConditionCount({ ...state, search: "dune" }), 0);
  assert.equal(
    libraryFilesConditionCount({
      ...state,
      titleId: "title-1",
      season: 0,
      qualityLabels: ["1080P", "2160P"],
      unassignedOnly: true,
    }),
    4,
  );
});

test("an empty address is the first page of every file, by title", () => {
  const state = parse("");
  assert.deepEqual(state, {
    titleId: null,
    season: null,
    search: "",
    libraryIds: [],
    qualityLabels: [],
    releaseGroups: [],
    roles: [],
    unassignedOnly: false,
    sort: "TITLE",
    direction: "ASC",
    page: 0,
  });
  assert.equal(hasLibraryFilesFilters(state), false);
  assert.equal(write(state), "");
});

test("a full address survives being read and written", () => {
  const query =
    "title=t1&season=0&q=dark+water&library=l1&library=l2&quality=WEB-DL+1080p&group=A%26B&version=primary&version=additional&unassigned=1&sort=size&dir=asc&page=3";
  const state = parse(query);
  assert.deepEqual(state, {
    titleId: "t1",
    season: 0,
    search: "dark water",
    libraryIds: ["l1", "l2"],
    qualityLabels: ["WEB-DL 1080p"],
    releaseGroups: ["A&B"],
    roles: ["PRIMARY", "ADDITIONAL"],
    unassignedOnly: true,
    sort: "SIZE",
    direction: "ASC",
    page: 2,
  });
  assert.equal(write(state), query);
});

test("values the page does not know fall back to its defaults", () => {
  const state = parse(
    "season=2&version=other&sort=toString&dir=up&page=-4&unassigned=yes&quality=+",
  );
  assert.deepEqual(state, parse(""));
  assert.equal(parse("page=0").page, 0);
});

test("writing keeps other parameters and drops stale ones of its own", () => {
  assert.equal(write(parse("q=new"), "keep=1&q=old&page=4"), "keep=1&q=new");
  assert.equal(
    withoutLibraryFilesParams(
      new URLSearchParams("keep=1&title=t1&season=1&sort=size"),
    ).toString(),
    "keep=1",
  );
});

test("any change but a page change starts from the first page", () => {
  const state = parse("page=5&sort=size");
  assert.equal(changeLibraryFilesState(state, { page: 6 }).page, 6);
  assert.equal(changeLibraryFilesState(state, { search: "x" }).page, 0);
  assert.equal(sortLibraryFilesBy(state, "SIZE").page, 0);
});

test("a season leaves with its title", () => {
  const state = parse("title=t1&season=2");
  assert.equal(changeLibraryFilesState(state, { search: "x" }).season, 2);
  assert.equal(changeLibraryFilesState(state, { titleId: null }).season, null);
  assert.equal(changeLibraryFilesState(state, { titleId: "t2" }).season, null);
});

test("picking the active column turns it around, another starts its own way", () => {
  const bySize = sortLibraryFilesBy(parse(""), "SIZE");
  assert.deepEqual([bySize.sort, bySize.direction], ["SIZE", "DESC"]);
  assert.equal(sortLibraryFilesBy(bySize, "SIZE").direction, "ASC");
  assert.equal(sortLibraryFilesBy(bySize, "TITLE").direction, "ASC");
});

test("clearing the filters keeps the sort", () => {
  const cleared = clearLibraryFilesFilters(
    parse("title=t1&season=1&q=x&group=G&unassigned=1&sort=added&page=2"),
  );
  assert.equal(hasLibraryFilesFilters(cleared), false);
  assert.equal(write(cleared), "sort=added");
});

test("the request pages on the server and leaves out unset filters", () => {
  assert.deepEqual(libraryFilesVariables("SERIES", parse("page=3&group=G")), {
    facet: "SERIES",
    libraryIds: null,
    titleId: null,
    seasonNumber: null,
    search: null,
    qualityLabels: null,
    releaseGroups: ["G"],
    roles: null,
    unassignedOnly: false,
    sort: "TITLE",
    direction: "ASC",
    limit: 100,
    offset: 200,
  });
});

test("a title's files link carries its season, the specials season too", () => {
  assert.equal(titleFilesPath("series", "t 1"), "/series/files?title=t+1");
  assert.equal(
    titleFilesPath("anime", "t1", 0),
    "/anime/files?title=t1&season=0",
  );
});

test("only a whole collection index is a season number", () => {
  assert.equal(seasonNumberOfCollection("0"), 0);
  assert.equal(seasonNumberOfCollection("12"), 12);
  assert.equal(seasonNumberOfCollection("1.5"), null);
  assert.equal(seasonNumberOfCollection("movies"), null);
});

test("order and page do not change the totals request, filters do", () => {
  const totals = (query: string) =>
    JSON.stringify(libraryFilesTotalsVariables("SERIES", parse(query)));
  assert.equal(totals("group=G&page=3&sort=SIZE&dir=DESC"), totals("group=G"));
  assert.notEqual(totals("group=G"), totals("group=H"));
  assert.notEqual(totals("group=G"), totals("group=G&q=ember"));
  const request = libraryFilesTotalsVariables("SERIES", parse("group=G"));
  assert.deepEqual(request.releaseGroups, ["G"]);
  assert.equal(request.offset, 0);
});
