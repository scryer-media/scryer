import assert from "node:assert/strict";
import test from "node:test";
import type { Release } from "../types/releases.ts";
import {
  distinctReleaseCount,
  releasesForSearchQualityProfile,
  releasesFromSearchSnapshot,
  searchQualityProfileOptions,
} from "./release-search-profiles.ts";

function release(title: string): Release {
  return {
    source: "synthetic-indexer",
    title,
    link: null,
    downloadUrl: `https://indexer.invalid/${title}`,
    sizeBytes: null,
    publishedAt: null,
  } as Release;
}

const job = {
  results: [
    release("Synthetic.Harbor.2024.720p"),
    release("Synthetic.Harbor.2024.1080p"),
  ],
  mainQualityProfileName: "Everyday",
  qualityProfileResults: [
    {
      qualityProfileKey: "q00000000000000a1",
      qualityProfileName: "Archive",
      results: [
        release("Synthetic.Harbor.2024.1080p"),
        release("Synthetic.Harbor.2024.720p"),
      ],
    },
  ],
};

test("a main-only search keeps its rows untagged and offers no filter", () => {
  const rows = releasesFromSearchSnapshot({ results: job.results });
  assert.deepEqual(rows, job.results);
  assert.deepEqual(searchQualityProfileOptions(rows), []);
  assert.equal(releasesForSearchQualityProfile(rows, "").length, 2);
});

test("every profile's rows are tagged, main first", () => {
  const rows = releasesFromSearchSnapshot(job);
  assert.equal(rows.length, 4);
  assert.deepEqual(searchQualityProfileOptions(rows), [
    { key: "", isMain: true, qualityProfileName: "Everyday" },
    { key: "q00000000000000a1", isMain: false, qualityProfileName: "Archive" },
  ]);
  assert.deepEqual(
    releasesForSearchQualityProfile(rows, "q00000000000000a1").map(
      (row) => row.title,
    ),
    ["Synthetic.Harbor.2024.1080p", "Synthetic.Harbor.2024.720p"],
  );
  assert.equal(distinctReleaseCount(rows), 2);
});

test("a named profile returns its list alone", () => {
  assert.deepEqual(releasesFromSearchSnapshot(job, ""), job.results);
  assert.deepEqual(
    releasesFromSearchSnapshot(job, "q00000000000000a1"),
    job.qualityProfileResults[0].results,
  );
  assert.deepEqual(releasesFromSearchSnapshot(job, "q00000000000000ff"), []);
});
