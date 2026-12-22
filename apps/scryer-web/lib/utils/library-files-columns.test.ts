import assert from "node:assert/strict";
import test from "node:test";

import {
  defaultHiddenLibraryFileColumns,
  hiddenLibraryFileColumns,
  libraryFileColumnWidths,
  parseLibraryFileColumnChoices,
  shownLibraryFileColumns,
} from "./library-files-columns.ts";

const SERIES = { hasEpisodes: true, selectable: true };
const MOVIES = { hasEpisodes: false, selectable: true };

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
  assert.deepEqual(defaultHiddenLibraryFileColumns(1167, SERIES), withoutBoth);
  assert.deepEqual(defaultHiddenLibraryFileColumns(1168, SERIES), []);
  assert.deepEqual(defaultHiddenLibraryFileColumns(1075, MOVIES), withoutBoth);
  assert.deepEqual(defaultHiddenLibraryFileColumns(1076, MOVIES), []);
});

test("a narrower table hides Video by default too", () => {
  const all = ["video", "audio", "added"];
  assert.deepEqual(defaultHiddenLibraryFileColumns(859, SERIES), all);
  assert.deepEqual(defaultHiddenLibraryFileColumns(767, MOVIES), all);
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
  assert.equal(totalWidth(widths), 1052);
  assert.equal(widths.find(({ column }) => column === "title")?.width, 104);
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
