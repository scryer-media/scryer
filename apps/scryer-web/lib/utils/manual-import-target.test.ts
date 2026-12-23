import assert from "node:assert/strict";
import test from "node:test";

import {
  DISC_IMPORT_TARGET,
  MOVIE_IMPORT_TARGET,
  UNASSIGNED_IMPORT_TARGET,
  episodesImportTarget,
  manualImportTargetFromValue,
  manualImportTargetValue,
  sameManualImportTarget,
  type ManualImportTarget,
} from "./manual-import-target.ts";

test("each target converts to its select value and back", () => {
  const cases: [ManualImportTarget, string][] = [
    [UNASSIGNED_IMPORT_TARGET, "__unassigned__"],
    [MOVIE_IMPORT_TARGET, "__movie__"],
    [DISC_IMPORT_TARGET, "__disc__"],
    [episodesImportTarget(["e1"]), "episode:e1"],
    [episodesImportTarget(["e1", "e2"]), "episode:e1,e2"],
    [{ kind: "seriesMovie", seriesMovieLinkId: "m1" }, "series-movie:m1"],
  ];
  for (const [target, value] of cases) {
    assert.equal(manualImportTargetValue(target), value);
    assert.deepEqual(manualImportTargetFromValue(value), target);
  }
});

test("an unknown select value is unassigned", () => {
  for (const value of ["", "movie", "season:1"]) {
    assert.deepEqual(manualImportTargetFromValue(value), {
      kind: "unassigned",
    });
  }
});

test("targets compare by what they name", () => {
  assert.ok(
    sameManualImportTarget(
      episodesImportTarget(["e1"]),
      episodesImportTarget(["e1"]),
    ),
  );
  assert.ok(
    !sameManualImportTarget(
      episodesImportTarget(["e1"]),
      episodesImportTarget(["e2"]),
    ),
  );
  assert.ok(!sameManualImportTarget(undefined, UNASSIGNED_IMPORT_TARGET));
  assert.ok(sameManualImportTarget(undefined, undefined));
});
