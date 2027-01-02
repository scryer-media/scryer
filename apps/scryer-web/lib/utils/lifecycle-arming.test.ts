import assert from "node:assert/strict";
import test from "node:test";

import type { LifecycleRuleSetRecord } from "../types/lifecycle-rule-sets.ts";
import { LIFECYCLE_CANDIDATE_PAGE_SIZE } from "./lifecycle-candidate-pages.ts";
import {
  openedArming,
  withArmingPage,
  withRefusedArmingCount,
  type LifecycleArmingCandidate,
} from "./lifecycle-arming.ts";

const record = { id: "synthetic-rule" } as LifecycleRuleSetRecord;
const all: LifecycleArmingCandidate[] = Array.from(
  { length: 250 },
  (_, index) => ({
    id: `candidate-${index}`,
    subjectKind: "title",
    subjectLabel: "",
    titleName: `Synthetic Title ${index}`,
  }),
);
const pageAt = (offset: number, total = all.length) => ({
  rows: all.slice(offset, offset + LIFECYCLE_CANDIDATE_PAGE_SIZE),
  total,
  offset,
});

test("the count covers every candidate while the list is read page by page", () => {
  let arming = withArmingPage(openedArming(record), pageAt(0));
  assert.equal(arming.candidateCount, 250);
  assert.equal(arming.pages.rows.length, LIFECYCLE_CANDIDATE_PAGE_SIZE);
  assert.equal(arming.loading, false);

  for (let read = 0; arming.pages.nextOffset !== null && read < 10; read += 1) {
    arming = withArmingPage(arming, pageAt(arming.pages.nextOffset));
  }
  assert.deepEqual(
    arming.pages.rows.map((row) => row.id),
    all.map((row) => row.id),
  );
  assert.equal(arming.candidateCount, 250);
});

test("a later page never changes the count already acknowledged", () => {
  const acknowledged = {
    ...withArmingPage(openedArming(record), pageAt(0)),
    acknowledged: true,
  };
  const grown = withArmingPage(acknowledged, pageAt(100, 251));
  assert.equal(grown.candidateCount, 250);
  assert.equal(grown.acknowledged, true);
});

test("a refused count is asked again and kept when the list is read anew", () => {
  const refused = withRefusedArmingCount(
    {
      ...withArmingPage(openedArming(record), pageAt(0)),
      acknowledged: true,
      loading: true,
    },
    251,
  );
  assert.equal(refused.candidateCount, 251);
  assert.equal(refused.acknowledged, false);
  assert.equal(refused.countChanged, true);

  const reread = withArmingPage(refused, { rows: [], total: 0, offset: 0 });
  assert.equal(reread.candidateCount, 251);
  assert.deepEqual(reread.pages.rows, []);
});
