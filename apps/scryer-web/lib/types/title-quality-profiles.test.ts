import assert from "node:assert/strict";
import test from "node:test";

import {
  bulkQualityProfileSwitchTitleIds,
  mergeBulkAddedQualityProfiles,
} from "./title-quality-profiles.ts";

test("a bulk edit offers each added quality profile once across libraries", () => {
  const merged = mergeBulkAddedQualityProfiles([
    {
      libraryId: "library-b",
      rows: [
        {
          qualityProfileId: "profile-uhd",
          qualityProfileName: "Synthetic UHD",
        },
        { qualityProfileId: "profile-gone", qualityProfileName: null },
      ],
    },
    {
      libraryId: "library-a",
      rows: [
        {
          qualityProfileId: "profile-uhd",
          qualityProfileName: "Synthetic UHD",
        },
        {
          qualityProfileId: "profile-gone",
          qualityProfileName: "Synthetic Gone",
        },
        {
          qualityProfileId: "profile-af",
          qualityProfileName: "Synthetic Anime",
        },
      ],
    },
    { libraryId: "library-c", rows: [] },
  ]);
  assert.deepEqual(merged, [
    {
      qualityProfileId: "profile-af",
      qualityProfileName: "Synthetic Anime",
      libraryIds: ["library-a"],
    },
    {
      qualityProfileId: "profile-gone",
      qualityProfileName: "Synthetic Gone",
      libraryIds: ["library-a", "library-b"],
    },
    {
      qualityProfileId: "profile-uhd",
      qualityProfileName: "Synthetic UHD",
      libraryIds: ["library-a", "library-b"],
    },
  ]);
});

test("a bulk quality profile switch sends only titles of libraries that add it", () => {
  const titles = [
    { id: "title-managed", libraryId: "library-managed" },
    { id: "title-unmanaged", libraryId: "library-unmanaged" },
    { id: "title-managed-too", libraryId: "library-managed" },
  ];
  assert.deepEqual(
    bulkQualityProfileSwitchTitleIds(titles, ["library-managed"]),
    ["title-managed", "title-managed-too"],
  );
  assert.deepEqual(bulkQualityProfileSwitchTitleIds(titles, []), []);
});
