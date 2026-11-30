import assert from "node:assert/strict";
import test from "node:test";

import type { LibraryRecord } from "../types/index.ts";
import {
  checkedLibraryIds,
  normalizeLibraryFilterSelection,
  toggleAllLibraries,
} from "./library-filter.ts";

const libraries = [
  { id: "lib-a", facet: "MOVIE" },
  { id: "lib-b", facet: "SERIES" },
  { id: "lib-c", facet: "ANIME" },
] as LibraryRecord[];

test("an empty filter checks every library until the user clears them", () => {
  assert.deepEqual(checkedLibraryIds([], libraries, false), [
    "lib-a",
    "lib-b",
    "lib-c",
  ]);
  assert.deepEqual(checkedLibraryIds([], libraries, true), []);
  assert.deepEqual(checkedLibraryIds(["lib-b"], libraries, true), ["lib-b"]);
});

test("the all-libraries option unchecks every library while all are checked", () => {
  assert.deepEqual(toggleAllLibraries([], libraries, false), {
    selectedLibraryIds: [],
    cleared: true,
  });
  assert.deepEqual(
    toggleAllLibraries(["lib-a", "lib-b", "lib-c"], libraries, false),
    { selectedLibraryIds: [], cleared: true },
  );
});

test("the all-libraries option checks every library again otherwise", () => {
  assert.deepEqual(toggleAllLibraries([], libraries, true), {
    selectedLibraryIds: [],
    cleared: false,
  });
  assert.deepEqual(toggleAllLibraries(["lib-b"], libraries, false), {
    selectedLibraryIds: [],
    cleared: false,
  });
  assert.deepEqual(toggleAllLibraries([], [], false), {
    selectedLibraryIds: [],
    cleared: false,
  });
});

test("a full or empty selection normalizes to the every-library filter", () => {
  assert.deepEqual(normalizeLibraryFilterSelection([], libraries), []);
  assert.deepEqual(
    normalizeLibraryFilterSelection(["lib-c", "lib-a", "lib-b"], libraries),
    [],
  );
  assert.deepEqual(
    normalizeLibraryFilterSelection(["lib-c", "missing", " lib-a "], libraries),
    ["lib-a", "lib-c"],
  );
});

test("a form that saves no libraries as every library keeps them all checked", () => {
  for (const [selected, cleared] of [
    [[], false],
    [["lib-a", "lib-b", "lib-c"], false],
    [["lib-b"], false],
    [[], true],
  ] as const) {
    const next = toggleAllLibraries([...selected], libraries, cleared, false);
    assert.deepEqual(next, { selectedLibraryIds: [], cleared: false });
    assert.deepEqual(
      checkedLibraryIds(next.selectedLibraryIds, libraries, next.cleared),
      ["lib-a", "lib-b", "lib-c"],
    );
  }
});
