import assert from "node:assert/strict";
import test from "node:test";
import {
  withSetupStepOutcome,
  type SetupStepOutcomes,
} from "./setup-step-outcomes.ts";

test("a skipped step stays skipped until it is saved", () => {
  let outcomes: SetupStepOutcomes = {};
  outcomes = withSetupStepOutcome(outcomes, "indexer", "skipped");
  assert.deepEqual(outcomes, { indexer: "skipped" });
  outcomes = withSetupStepOutcome(outcomes, "indexer", "saved");
  assert.deepEqual(outcomes, { indexer: "saved" });
});

test("skipping past a saved step leaves it saved", () => {
  const saved: SetupStepOutcomes = { downloadClient: "saved" };
  assert.deepEqual(
    withSetupStepOutcome(saved, "downloadClient", "skipped"),
    saved,
  );
});
