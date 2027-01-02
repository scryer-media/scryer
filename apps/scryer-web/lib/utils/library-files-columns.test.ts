import assert from "node:assert/strict";
import test from "node:test";

import {
  defaultHiddenLibraryFileColumns,
  hiddenLibraryFileColumns,
  libraryFileColumnWidths,
  libraryFilesTableFits,
  parseLibraryFileColumnChoices,
  shownLibraryFileColumns,
} from "./library-files-columns.ts";

const SERIES = {
  hasEpisodes: true,
  selectable: true,
  showReleaseGroup: true,
};
const MOVIES = {
  hasEpisodes: false,
  selectable: true,
  showReleaseGroup: true,
};

function totalWidth(columns: { width: number }[]): number {
  return columns.reduce((sum, { width }) => sum + width, 0);
}

test("the default table fits from 860px up, and keeps Video there", () => {
  for (const context of [SERIES, MOVIES]) {
    for (let width = 860; width <= 2400; width += 1) {
      const hidden = new Set(defaultHiddenLibraryFileColumns(width, context));
      const columns = shownLibraryFileColumns(context, hidden);
      assert.equal(hidden.has("video"), false);
      assert.equal(
        totalWidth(libraryFileColumnWidths(columns, width)),
        width,
        `${width}px`,
      );
    }
  }
});

test("Audio and Added show by default only where they leave the title room", () => {
  const withoutBoth = ["audio", "added"];
  assert.deepEqual(defaultHiddenLibraryFileColumns(1169, SERIES), withoutBoth);
  assert.deepEqual(defaultHiddenLibraryFileColumns(1170, SERIES), []);
  assert.deepEqual(defaultHiddenLibraryFileColumns(1081, MOVIES), withoutBoth);
  assert.deepEqual(defaultHiddenLibraryFileColumns(1082, MOVIES), []);
});

test("a narrower table hides Video by default too", () => {
  const all = ["video", "audio", "added"];
  assert.deepEqual(defaultHiddenLibraryFileColumns(857, SERIES), all);
  assert.deepEqual(defaultHiddenLibraryFileColumns(769, MOVIES), all);
});

test("a column the viewer chose wins over the width's default", () => {
  assert.deepEqual(
    [
      ...hiddenLibraryFileColumns({ audio: true, video: false }, [
        "audio",
        "added",
      ]),
    ],
    ["video", "added"],
  );
});

test("columns that cannot fit keep their width, so the table scrolls", () => {
  const columns = shownLibraryFileColumns(SERIES, new Set());
  const widths = libraryFileColumnWidths(columns, 860);
  assert.equal(totalWidth(widths), 1050);
  assert.equal(widths.find(({ column }) => column === "title")?.width, 100);
});

test("room goes to the headings, then to the title until a name can be read", () => {
  const columns = shownLibraryFileColumns(MOVIES, new Set(["audio", "added"]));
  const at = (width: number) =>
    new Map(
      libraryFileColumnWidths(columns, width).map((entry) => [
        entry.column,
        entry.width,
      ]),
    );
  assert.equal(at(824).get("releaseGroup"), 150);
  assert.equal(at(824).get("title"), 100);
  assert.equal(at(1164).get("title"), 440);
  assert.equal(at(1164).get("video"), 104);
  assert.ok((at(1300).get("video") ?? 0) > 104);
});

test("Size and the row menu come last, whatever else shows", () => {
  for (const hidden of [new Set<never>(), new Set(["added"] as const)]) {
    for (const context of [SERIES, MOVIES]) {
      assert.deepEqual(shownLibraryFileColumns(context, hidden).slice(-2), [
        "size",
        "menu",
      ]);
    }
  }
});

test("a viewer who may not see release groups has no column for them", () => {
  const viewer = { ...SERIES, selectable: false, showReleaseGroup: false };
  const columns = shownLibraryFileColumns(viewer, new Set());
  assert.equal(columns.includes("releaseGroup"), false);
  assert.equal(totalWidth(libraryFileColumnWidths(columns, 1200)), 1200);
});

test("stored column choices keep only what is one", () => {
  assert.deepEqual(
    parseLibraryFileColumnChoices('{"title":false,"added":false,"audio":1}'),
    { added: false },
  );
  assert.deepEqual(parseLibraryFileColumnChoices('["added"]'), {});
  assert.deepEqual(parseLibraryFileColumnChoices("null"), {});
  assert.deepEqual(parseLibraryFileColumnChoices("{"), {});
  assert.deepEqual(parseLibraryFileColumnChoices(null), {});
});

test("the table fits where its fixed columns do", () => {
  assert.equal(libraryFilesTableFits(754, SERIES), true);
  assert.equal(libraryFilesTableFits(753, SERIES), false);
  assert.equal(libraryFilesTableFits(666, MOVIES), true);
  assert.equal(libraryFilesTableFits(665, MOVIES), false);
});
