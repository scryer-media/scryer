import assert from "node:assert/strict";
import test from "node:test";

import { mergeBulkAddedQualityProfiles } from "./title-quality-profiles.ts";

test("a bulk edit offers each added quality profile once across libraries", () => {
  const merged = mergeBulkAddedQualityProfiles([
    [
      { qualityProfileId: "profile-uhd", qualityProfileName: "Synthetic UHD" },
      { qualityProfileId: "profile-gone", qualityProfileName: null },
    ],
    [
      { qualityProfileId: "profile-uhd", qualityProfileName: "Synthetic UHD" },
      {
        qualityProfileId: "profile-gone",
        qualityProfileName: "Synthetic Gone",
      },
      { qualityProfileId: "profile-af", qualityProfileName: "Synthetic Anime" },
    ],
    [],
  ]);
  assert.deepEqual(merged, [
    { qualityProfileId: "profile-af", qualityProfileName: "Synthetic Anime" },
    { qualityProfileId: "profile-gone", qualityProfileName: "Synthetic Gone" },
    { qualityProfileId: "profile-uhd", qualityProfileName: "Synthetic UHD" },
  ]);
});
