import assert from "node:assert/strict";
import test from "node:test";

import {
  episodeIdsCoveredByEpisodeFileDelete,
  linkedFilmBothNamesAllowed,
  linkedFilmDeleteInput,
  mediaFileDisposalChoices,
  linkedFilmOthersInput,
  stopMonitoringCheckedState,
  stopMonitoringInput,
  type LinkedFilmPreview,
} from "./delete-preview.ts";

test("a shared multi-episode file counts every episode it covers", () => {
  const covered = episodeIdsCoveredByEpisodeFileDelete([
    {
      fileId: "file-shared",
      episodeId: "episode-4",
      episodeIds: ["episode-4", "episode-5"],
      error: null,
    },
  ]);
  assert.deepEqual([...covered].sort(), ["episode-4", "episode-5"]);
});

test("episodes covered by several files are counted once", () => {
  const covered = episodeIdsCoveredByEpisodeFileDelete([
    {
      fileId: "file-a",
      episodeId: "episode-1",
      episodeIds: ["episode-1"],
      error: null,
    },
    {
      fileId: "file-b",
      episodeId: "episode-1",
      episodeIds: ["episode-1", "episode-2"],
      error: null,
    },
  ]);
  assert.equal(covered.size, 2);
});

const linked: LinkedFilmPreview = {
  others: [
    {
      titleId: "title-series",
      titleName: "Example Show",
      otherVisible: true,
      fileId: "file-series",
      bytesShared: true,
      previewFingerprint: "fp-series",
    },
  ],
  thisNameOnly: { titleIds: [], paths: ["/movies/Film/Film.mkv"] },
  bothNames: {
    titleIds: [],
    paths: ["/movies/Film/Film.mkv", "/tv/Show/Film.mkv"],
  },
};

test("a delete of an unshared file sends no linked-film fields", () => {
  assert.deepEqual(linkedFilmDeleteInput(null, "BOTH_NAMES", "file"), {});
});

test("this name only sends the choice without the other side", () => {
  assert.deepEqual(linkedFilmDeleteInput(linked, "THIS_NAME_ONLY", "file"), {
    linkedFilmChoice: "THIS_NAME_ONLY",
  });
});

test("both names names the other film file for a file delete and the other title for a title delete", () => {
  assert.deepEqual(linkedFilmDeleteInput(linked, "BOTH_NAMES", "file"), {
    linkedFilmChoice: "BOTH_NAMES",
    linkedFilmOthers: [{ id: "file-series", previewFingerprint: "fp-series" }],
  });
  assert.deepEqual(linkedFilmDeleteInput(linked, "BOTH_NAMES", "title"), {
    linkedFilmChoice: "BOTH_NAMES",
    linkedFilmOthers: [{ id: "title-series", previewFingerprint: "fp-series" }],
  });
});

test("both names is not offered when the other title is out of reach", () => {
  assert.equal(linkedFilmBothNamesAllowed(linked), true);
  assert.equal(
    linkedFilmBothNamesAllowed({
      ...linked,
      others: [
        {
          ...linked.others[0],
          otherVisible: false,
          titleName: null,
          previewFingerprint: null,
        },
      ],
    }),
    false,
  );
});

test("with the recycle bin on, a file delete recycles by default and can delete permanently", () => {
  assert.deepEqual(mediaFileDisposalChoices({ recycleBinEnabled: true }), {
    primary: "RECYCLE",
    secondary: "PERMANENT",
  });
});

test("with the recycle bin off or unknown, a file delete stays a single permanent delete", () => {
  for (const preview of [
    { recycleBinEnabled: false },
    { recycleBinEnabled: null },
    {},
    null,
    undefined,
  ]) {
    assert.deepEqual(mediaFileDisposalChoices(preview), {
      primary: "PERMANENT",
      secondary: null,
    });
  }
});

test("a bulk both-names delete names each other film file, even two of one title", () => {
  const other = {
    titleId: "title-series",
    titleName: "Example Show",
    otherVisible: true,
    fileCount: 1,
    sizeBytes: 10,
  };
  assert.deepEqual(
    linkedFilmOthersInput([
      { ...other, fileId: "file-one", previewFingerprint: "fp-one" },
      { ...other, fileId: "file-two", previewFingerprint: "fp-two" },
      {
        ...other,
        fileId: null,
        fileCount: null,
        previewFingerprint: "fp-title",
      },
      { ...other, fileId: "file-hidden", previewFingerprint: null },
    ]),
    [
      { id: "file-one", previewFingerprint: "fp-one" },
      { id: "file-two", previewFingerprint: "fp-two" },
      { id: "title-series", previewFingerprint: "fp-title" },
    ],
  );
});

test("the stop-monitoring box starts from the libraries' settings", () => {
  assert.equal(stopMonitoringCheckedState("STOP", null), true);
  assert.equal(stopMonitoringCheckedState("KEEP", null), false);
  assert.equal(stopMonitoringCheckedState("MIXED", null), "indeterminate");
});

test("the user's choice replaces the default, even when both agree", () => {
  for (const settingsDefault of ["STOP", "KEEP", "MIXED"] as const) {
    for (const choice of [true, false]) {
      assert.equal(stopMonitoringCheckedState(settingsDefault, choice), choice);
      assert.deepEqual(stopMonitoringInput(choice), { stopMonitoring: choice });
    }
  }
});

test("an untouched stop-monitoring box leaves the field out of the request", () => {
  assert.deepEqual(stopMonitoringInput(null), {});
});
