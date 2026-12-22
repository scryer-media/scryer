import assert from "node:assert/strict";
import test from "node:test";

import type { DeleteMediaFileExclusionReason } from "@/lib/types/library-files";
import { AVAILABLE_LANGUAGES, loadLocaleDictionary } from "../i18n/index.ts";
import {
  DELETE_EXCLUSION_REASON_KEYS,
  deleteExclusionReasonKey,
  excludedReasonKeys,
  fileEpisodeCode,
  parseHiddenLibraryFileColumns,
  splitDeletePreview,
  toggleEveryFile,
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

test("stored hidden columns keep only the ones that may be hidden", () => {
  assert.deepEqual(parseHiddenLibraryFileColumns('["title","added","x"]'), [
    "added",
  ]);
  assert.deepEqual(parseHiddenLibraryFileColumns("{"), []);
  assert.deepEqual(parseHiddenLibraryFileColumns(null), []);
});
