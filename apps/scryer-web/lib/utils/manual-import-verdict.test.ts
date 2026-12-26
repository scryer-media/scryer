import assert from "node:assert/strict";
import test from "node:test";
import {
  MANUAL_IMPORT_VERDICT_MAX_EPISODES_PER_ROW,
  MANUAL_IMPORT_VERDICT_MAX_ROWS,
  chunkManualImportVerdictRequests,
  currentManualImportVerdict,
  manualImportVerdictKey,
  pendingManualImportVerdictRequests,
} from "./manual-import-verdict.ts";
import {
  UNASSIGNED_IMPORT_TARGET,
  episodesImportTarget,
  type ManualImportTarget,
} from "./manual-import-target.ts";

test("only episode mappings that changed since their last request are asked about", () => {
  const mappings: Record<string, ManualImportTarget> = {
    a: episodesImportTarget(["e1"]),
    b: episodesImportTarget(["e2", "e3"]),
    c: UNASSIGNED_IMPORT_TARGET,
    d: { kind: "seriesMovie", seriesMovieLinkId: "link-1" },
  };
  assert.deepEqual(pendingManualImportVerdictRequests(mappings, {}), [
    { candidateId: "a", episodeIds: ["e1"] },
    { candidateId: "b", episodeIds: ["e2", "e3"] },
  ]);
  assert.deepEqual(
    pendingManualImportVerdictRequests(mappings, {
      a: manualImportVerdictKey(["e1"]),
      b: manualImportVerdictKey(["e3", "e2"]),
    }),
    [],
  );
  assert.deepEqual(
    pendingManualImportVerdictRequests(
      { ...mappings, a: episodesImportTarget(["e4"]) },
      {
        a: manualImportVerdictKey(["e1"]),
        b: manualImportVerdictKey(["e2", "e3"]),
      },
    ),
    [{ candidateId: "a", episodeIds: ["e4"] }],
  );
});

test("a changed quality profile asks again about that file alone", () => {
  const mappings: Record<string, ManualImportTarget> = {
    a: episodesImportTarget(["e1"]),
    b: episodesImportTarget(["e2"]),
  };
  const requested = {
    a: manualImportVerdictKey(["e1"]),
    b: manualImportVerdictKey(["e2"]),
  };
  assert.deepEqual(
    pendingManualImportVerdictRequests(mappings, requested, {
      a: "q00000000000000a1",
    }),
    [
      {
        candidateId: "a",
        episodeIds: ["e1"],
        qualityProfileKey: "q00000000000000a1",
      },
    ],
  );
  assert.deepEqual(
    pendingManualImportVerdictRequests(
      mappings,
      { ...requested, a: manualImportVerdictKey(["e1"], "") },
      { a: "" },
    ),
    [],
    "the main profile chosen and asked about is not asked again",
  );
  assert.deepEqual(
    pendingManualImportVerdictRequests(
      mappings,
      { ...requested, a: manualImportVerdictKey(["e1"], "") },
      {},
    ),
    [{ candidateId: "a", episodeIds: ["e1"] }],
    "going back to the download's own profile asks again",
  );
  const estimate = {
    key: manualImportVerdictKey(["e1"], "q00000000000000a1"),
    verdict: "UPGRADE" as const,
    episodeCount: 1,
  };
  assert.equal(
    currentManualImportVerdict(
      estimate,
      episodesImportTarget(["e1"]),
      "q00000000000000a1",
    ),
    estimate,
  );
  assert.equal(
    currentManualImportVerdict(estimate, episodesImportTarget(["e1"])),
    null,
  );
});

test("an estimate is shown only for the mapping it was asked for", () => {
  const estimate = {
    key: manualImportVerdictKey(["e1", "e2"]),
    verdict: "DOWNGRADE" as const,
    episodeCount: 2,
  };
  assert.equal(
    currentManualImportVerdict(estimate, episodesImportTarget(["e2", "e1"])),
    estimate,
  );
  assert.equal(
    currentManualImportVerdict(estimate, episodesImportTarget(["e1"])),
    null,
  );
  assert.equal(
    currentManualImportVerdict(estimate, UNASSIGNED_IMPORT_TARGET),
    null,
  );
  assert.equal(
    currentManualImportVerdict(
      { ...estimate, verdict: null },
      episodesImportTarget(["e1", "e2"]),
    ),
    null,
  );
});

test("requests go out in batches the server accepts", () => {
  const requests = Array.from(
    { length: MANUAL_IMPORT_VERDICT_MAX_ROWS * 2 + 1 },
    (_, index) => ({ candidateId: `c${index}`, episodeIds: ["e1"] }),
  );
  const chunks = chunkManualImportVerdictRequests(requests);
  assert.deepEqual(
    chunks.map((chunk) => chunk.length),
    [MANUAL_IMPORT_VERDICT_MAX_ROWS, MANUAL_IMPORT_VERDICT_MAX_ROWS, 1],
  );
  assert.deepEqual(chunks.flat(), requests);
  assert.deepEqual(chunkManualImportVerdictRequests([]), []);
});

test("a file mapped to more episodes than the server estimates is not asked about", () => {
  const tooMany = Array.from(
    { length: MANUAL_IMPORT_VERDICT_MAX_EPISODES_PER_ROW + 1 },
    (_, index) => `e${index}`,
  );
  assert.deepEqual(
    pendingManualImportVerdictRequests(
      { a: episodesImportTarget(tooMany), b: episodesImportTarget(["e1"]) },
      {},
    ),
    [{ candidateId: "b", episodeIds: ["e1"] }],
  );
});
