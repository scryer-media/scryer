import assert from "node:assert/strict";
import test from "node:test";

import type { DeleteMediaFileExclusionReason } from "@/lib/types/library-files";
import { AVAILABLE_LANGUAGES, loadLocaleDictionary } from "../i18n/index.ts";
import {
  DELETE_EXCLUSION_REASON_KEYS,
  deleteExclusionReasonKey,
  excludedReasonKeys,
  fileEpisodeCode,
  splitDeletePreview,
  toggleEveryFile,
  toggleOneFile,
  totalFileSize,
} from "./library-files.ts";

test("a selection's size is the sum of its files", () => {
  assert.equal(totalFileSize([]), 0);
  assert.equal(totalFileSize([{ sizeBytes: 5 }, { sizeBytes: 7 }]), 12);
});

test("the page checkbox ticks every file, then unticks them all", () => {
  const files = [{ id: "a" }, { id: "b" }];
  const all = toggleEveryFile(files, new Set(["a"]));
  assert.deepEqual([...all], ["a", "b"]);
  assert.equal(toggleEveryFile(files, all).size, 0);
});

test("a Shift+click range ticks every file in it and no other", () => {
  const files = ["a", "b", "c", "d", "e"].map((id) => ({ id }));
  // The clicked row ticks first, then the range helper clicks each row between
  // in one go: one update per row, each on the result of the last.
  const tick = (selected: ReadonlySet<string>, ids: string[]) =>
    ids.reduce(
      (current, id) => toggleOneFile(files, current, id),
      selected as ReadonlySet<string>,
    );
  const first = tick(new Set(), ["b"]);
  assert.deepEqual([...tick(first, ["d", "c"])], ["b", "c", "d"]);
  assert.deepEqual(
    [...tick(new Set(["a", "b", "c", "d"]), ["b", "c"])],
    ["a", "d"],
  );
});

test("a tick never selects a file that cannot be deleted", () => {
  const selectable = [{ id: "a" }, { id: "b" }];
  assert.deepEqual(
    [...toggleOneFile(selectable, new Set(["a"]), "locked")],
    ["a"],
  );
  assert.deepEqual(
    [...toggleOneFile(selectable, new Set(["gone"]), "b")],
    ["b"],
  );
});

test("each exclusion reason has its own string in every language", async () => {
  const keys = Object.values(DELETE_EXCLUSION_REASON_KEYS);
  assert.equal(new Set(keys).size, 9);
  for (const { code } of AVAILABLE_LANGUAGES) {
    const dictionary = await loadLocaleDictionary(code);
    for (const key of keys) assert.ok(dictionary[key], `${code}: ${key}`);
  }
});

test("a reason this version does not know still has a label", () => {
  assert.equal(
    deleteExclusionReasonKey(
      "MEDIA_FILE_DELETE_NEWER" as DeleteMediaFileExclusionReason,
    ),
    DELETE_EXCLUSION_REASON_KEYS.MEDIA_FILE_DELETE_PREVIEW_FAILED,
  );
});

test("the reasons files were left out for are named once each", () => {
  assert.deepEqual(
    excludedReasonKeys([
      { reason: "MEDIA_FILE_DELETE_RECYCLE_BIN_DISABLED" },
      { reason: "MEDIA_FILE_DELETE_NOT_FOUND" },
      { reason: "MEDIA_FILE_DELETE_RECYCLE_BIN_DISABLED" },
    ]),
    [
      "libraryFiles.excluded.recycleBinDisabled",
      "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND",
    ],
  );
});

test("a file the preview refuses or does not mention is left out", () => {
  const files = [{ id: "a" }, { id: "b" }, { id: "c" }];
  assert.deepEqual(
    splitDeletePreview(files, [
      { fileId: "a", exclusionReason: null },
      {
        fileId: "b",
        exclusionReason: "MEDIA_FILE_DELETE_SHARED_WITH_ANOTHER_TITLE",
      },
    ]),
    {
      included: [{ id: "a" }],
      excluded: [
        {
          file: { id: "b" },
          reason: "MEDIA_FILE_DELETE_SHARED_WITH_ANOTHER_TITLE",
        },
        { file: { id: "c" }, reason: "MEDIA_FILE_DELETE_PREVIEW_FAILED" },
      ],
    },
  );
});

test("an episode code is padded and copes with missing numbers", () => {
  const code = (
    seasonNumber: string | null,
    episodeNumber: string | null,
    episodeCount = 1,
  ) => fileEpisodeCode({ seasonNumber, episodeNumber, episodeCount });
  assert.equal(code("1", "3"), "S01E03");
  assert.equal(code("0", "112"), "S00E112");
  assert.equal(code("1", "3", 2), "S01E03 +1");
  assert.equal(code("2", null), "S02");
  assert.equal(code(null, "4"), null);
});
