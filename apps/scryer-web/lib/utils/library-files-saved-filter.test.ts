import assert from "node:assert/strict";
import test from "node:test";

import type { SavedFilterRecord } from "../types/settings.ts";
import {
  applyLibraryFilesConditions,
  libraryFilesConditionSignature,
  libraryFilesOpeningFilter,
  libraryFilesSavedView,
  normalizeLibraryFilesConditions,
  readLibraryFilesSavedSort,
} from "./library-files-saved-filter.ts";
import {
  libraryFilesAddressNamesList,
  parseLibraryFilesUrl,
  writeLibraryFilesUrl,
} from "./library-files-url.ts";

const parse = (query: string) =>
  parseLibraryFilesUrl(new URLSearchParams(query));
const signature = (query: string) =>
  libraryFilesConditionSignature(parse(query));

test("the page number, title, season and sort do not change the signature", () => {
  const conditions = "q=ember&quality=A&group=G";
  assert.equal(
    signature(`${conditions}&page=4&title=t1&season=2&sort=size&dir=asc`),
    signature(conditions),
  );
  assert.equal(signature("title=t1&page=2"), signature(""));
  assert.equal(
    signature("quality=A&quality=B"),
    signature("quality=B&quality=A"),
  );
  for (const query of [
    "q=x",
    "library=l1",
    "quality=A",
    "group=G",
    "version=primary",
    "unassigned=1",
  ]) {
    assert.notEqual(signature(query), signature(""), query);
  }
});

test("a saved filter replaces the conditions and keeps the title", () => {
  const page = parse("title=t1&season=2&q=old&group=G&sort=added&page=5");
  const conditions = normalizeLibraryFilesConditions({
    search: " ember ",
    roles: ["OTHER", "PRIMARY"],
  });
  const write = (sort: ReturnType<typeof readLibraryFilesSavedSort>) =>
    writeLibraryFilesUrl(
      new URLSearchParams(),
      applyLibraryFilesConditions(page, conditions, sort),
    ).toString();
  assert.equal(
    write({ key: "SIZE", direction: "ASC" }),
    "title=t1&season=2&q=ember&version=primary&sort=size&dir=asc",
  );
  assert.equal(
    write(null),
    "title=t1&season=2&q=ember&version=primary&sort=added",
  );
});

test("the sort is the view a saved filter keeps", () => {
  const view: unknown = JSON.parse(
    JSON.stringify(libraryFilesSavedView(parse("sort=quality&dir=asc"))),
  );
  assert.deepEqual(readLibraryFilesSavedSort(view), {
    key: "QUALITY",
    direction: "ASC",
  });
  for (const unknown of [
    null,
    { sort: { key: "year", direction: "asc" } },
    { sort: { key: "SIZE" } },
  ]) {
    assert.equal(readLibraryFilesSavedSort(unknown), null);
  }
});

test("an address that names a filter, a sort or a title opens without the default", () => {
  const preset: SavedFilterRecord = {
    id: "a",
    scope: "MOVIE_FILES",
    name: "a",
    conditions: {},
    view: null,
    defaultFor: ["MOVIE_FILES"],
  };
  const open = (query: string, items = [preset]) =>
    libraryFilesOpeningFilter({
      scope: "MOVIE_FILES",
      named: libraryFilesAddressNamesList(new URLSearchParams(query)),
      items,
      readable: (item) => item.name !== "unreadable",
    })?.id ?? null;
  for (const query of [
    "q=x",
    "library=l1",
    "quality=A",
    "group=G",
    "version=primary",
    "unassigned=1",
    "sort=title",
    "dir=desc",
    "title=t1",
  ]) {
    assert.equal(open(query), null, query);
  }
  for (const query of ["", "page=3", "other=1", "sort=other"]) {
    assert.equal(open(query), "a", query);
  }
  assert.equal(open("", [{ ...preset, defaultFor: ["SERIES_FILES"] }]), null);
  assert.equal(open("", [{ ...preset, name: "unreadable" }]), null);
});
