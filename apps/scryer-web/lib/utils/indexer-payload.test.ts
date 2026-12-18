import assert from "node:assert/strict";
import test from "node:test";

import type { IndexerDraft } from "@/lib/types/indexers";

import {
  buildIndexerSavePayload,
  indexerDailyGrabLimitDraftValue,
  indexerDailyRequestLimitDraftValue,
  indexerMonthlyGrabLimitDraftValue,
  indexerMonthlyRequestLimitDraftValue,
  indexerQueryBudgetDraftValue,
  indexerRateLimitSecondsDraftValue,
  parseIndexerMonthlyLimit,
  parseIndexerQueryBudget,
  parseIndexerRateLimitSeconds,
} from "./indexer-payload.ts";

function draft(overrides: Partial<IndexerDraft> = {}): IndexerDraft {
  return {
    name: "  Synthetic Indexer  ",
    providerType: "newznab",
    proxyConfigId: null,
    downloadClientId: null,
    seedingProfileId: null,
    storedSecretKeys: [],
    rateLimitSeconds: "",
    maxQueriesPerMinute: "",
    maxRequestsPerMonth: "",
    maxGrabsPerMonth: "",
    maxRequestsPerDay: "",
    maxGrabsPerDay: "",
    isEnabled: true,
    enableInteractiveSearch: true,
    enableAutoSearch: true,
    configValues: {},
    ...overrides,
  };
}

test("the save payload carries the typed query budget", () => {
  const payload = buildIndexerSavePayload(
    draft({ maxQueriesPerMinute: " 12 " }),
    "newznab",
    undefined,
  );
  assert.equal(payload.maxQueriesPerMinute, 12);
  assert.equal(payload.name, "Synthetic Indexer");
});

test("a blank query budget saves as null so an update clears it", () => {
  const payload = buildIndexerSavePayload(draft(), "newznab", undefined);
  assert.equal(payload.maxQueriesPerMinute, null);
});

test("monthly request and grab limits are included in the save payload", () => {
  const payload = buildIndexerSavePayload(
    draft({ maxRequestsPerMonth: "12", maxGrabsPerMonth: "4" }),
    "newznab",
    undefined,
  );
  assert.equal(payload.maxRequestsPerMonth, 12);
  assert.equal(payload.maxGrabsPerMonth, 4);
});

test("blank monthly limits save as unlimited, and invalid values are rejected", () => {
  const payload = buildIndexerSavePayload(draft(), "newznab", undefined);
  assert.equal(payload.maxRequestsPerMonth, null);
  assert.equal(payload.maxGrabsPerMonth, null);
  assert.deepEqual(parseIndexerMonthlyLimit(""), { valid: true, value: null });
  assert.deepEqual(parseIndexerMonthlyLimit("8"), { valid: true, value: 8 });
  for (const raw of ["0", "-1", "1.5", "many"]) {
    assert.deepEqual(parseIndexerMonthlyLimit(raw), { valid: false }, raw);
  }
});

test("saved monthly limits seed their editor fields", () => {
  assert.equal(
    indexerMonthlyRequestLimitDraftValue({ maxRequestsPerMonth: 45 }),
    "45",
  );
  assert.equal(
    indexerMonthlyRequestLimitDraftValue({ maxRequestsPerMonth: null }),
    "",
  );
  assert.equal(indexerMonthlyGrabLimitDraftValue({ maxGrabsPerMonth: 9 }), "9");
  assert.equal(
    indexerMonthlyGrabLimitDraftValue({ maxGrabsPerMonth: null }),
    "",
  );
});

test("only whole numbers of at least one are budgets", () => {
  assert.deepEqual(parseIndexerQueryBudget(""), { valid: true, value: null });
  assert.deepEqual(parseIndexerQueryBudget("30"), { valid: true, value: 30 });
  for (const raw of ["0", "-3", "2.5", "ten", "1e3"]) {
    assert.deepEqual(parseIndexerQueryBudget(raw), { valid: false }, raw);
  }
});

test("a saved budget seeds the editor and a missing one leaves it blank", () => {
  assert.equal(indexerQueryBudgetDraftValue({ maxQueriesPerMinute: 45 }), "45");
  assert.equal(indexerQueryBudgetDraftValue({ maxQueriesPerMinute: null }), "");
});

test("the save payload carries the typed request interval", () => {
  const payload = buildIndexerSavePayload(
    draft({ rateLimitSeconds: " 15 " }),
    "newznab",
    undefined,
  );
  assert.equal(payload.rateLimitSeconds, 15);
});

test("a blank request interval saves as zero so an update clears it", () => {
  const payload = buildIndexerSavePayload(draft(), "newznab", undefined);
  assert.equal(payload.rateLimitSeconds, 0);
});

test("only whole non-negative numbers are request intervals", () => {
  assert.deepEqual(parseIndexerRateLimitSeconds(""), { valid: true, value: 0 });
  assert.deepEqual(parseIndexerRateLimitSeconds("0"), {
    valid: true,
    value: 0,
  });
  assert.deepEqual(parseIndexerRateLimitSeconds("30"), {
    valid: true,
    value: 30,
  });
  for (const raw of ["-3", "2.5", "ten", "1e3"]) {
    assert.deepEqual(parseIndexerRateLimitSeconds(raw), { valid: false }, raw);
  }
});

test("a saved interval seeds the editor and zero or none leaves it blank", () => {
  assert.equal(
    indexerRateLimitSecondsDraftValue({ rateLimitSeconds: 15 }),
    "15",
  );
  assert.equal(indexerRateLimitSecondsDraftValue({ rateLimitSeconds: 0 }), "");
  assert.equal(
    indexerRateLimitSecondsDraftValue({ rateLimitSeconds: null }),
    "",
  );
});

test("daily request and grab limits are saved and seed their editor fields", () => {
  const payload = buildIndexerSavePayload(
    draft({ maxRequestsPerDay: "90", maxGrabsPerDay: "3" }),
    "newznab",
    undefined,
  );
  assert.equal(payload.maxRequestsPerDay, 90);
  assert.equal(payload.maxGrabsPerDay, 3);
  const blank = buildIndexerSavePayload(draft(), "newznab", undefined);
  assert.equal(blank.maxRequestsPerDay, null);
  assert.equal(blank.maxGrabsPerDay, null);
  assert.equal(
    indexerDailyRequestLimitDraftValue({ maxRequestsPerDay: 90 }),
    "90",
  );
  assert.equal(
    indexerDailyRequestLimitDraftValue({ maxRequestsPerDay: null }),
    "",
  );
  assert.equal(indexerDailyGrabLimitDraftValue({ maxGrabsPerDay: 3 }), "3");
  assert.equal(indexerDailyGrabLimitDraftValue({ maxGrabsPerDay: null }), "");
});
