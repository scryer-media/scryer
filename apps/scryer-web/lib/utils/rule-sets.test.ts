import assert from "node:assert/strict";
import test from "node:test";

import ruleInputContract from "../contracts/rule-input-contract.json" with { type: "json" };
import type { RuleSetRecord } from "../types/rule-sets.ts";
import { SCORING_CONTRACT_SCHEMA } from "./rule-builder-contract-fixture.ts";
import {
  copyRuleSetDraft,
  createRuleSetInput,
  isMissingRuleSetFacets,
  isUserOwnedRuleSet,
  scoringRuleBuilder,
} from "./rule-sets.ts";

const scoring = scoringRuleBuilder(SCORING_CONTRACT_SCHEMA);

const managedRule: RuleSetRecord = {
  id: "managed-1",
  name: "Built-in quality guard",
  description: "Prefer reliable releases.",
  managedTagFilter: null,
  regoSource: "package scryer.rules.managed.quality_guard",
  enabled: false,
  priority: 42,
  appliedFacets: ["movies", "series"],
  isManaged: true,
  managedKey: "quality_guard",
  createdAt: "2026-01-01T00:00:00Z",
  updatedAt: "2026-01-01T00:00:00Z",
};

test("copying a managed rule creates a user-owned draft without managed metadata", () => {
  const draft = copyRuleSetDraft(managedRule, scoring);

  assert.deepEqual(draft, {
    name: "Copy of Built-in quality guard",
    description: managedRule.description,
    regoSource: managedRule.regoSource,
    enabled: false,
    priority: managedRule.priority,
    appliedFacets: ["movies", "series"],
    builderModel: null,
  });
  assert.equal(Object.hasOwn(draft, "id"), false);
  assert.equal(Object.hasOwn(draft, "managedKey"), false);
  assert.notEqual(draft.appliedFacets, managedRule.appliedFacets);
});

test("create input round-trips enabled and omits managed metadata", () => {
  const input = createRuleSetInput(
    copyRuleSetDraft(managedRule, scoring),
    scoring,
  );

  assert.equal(input.enabled, false);
  assert.deepEqual(input.appliedFacets, ["movies", "series"]);
  assert.equal(Object.hasOwn(input, "id"), false);
  assert.equal(Object.hasOwn(input, "isManaged"), false);
  assert.equal(Object.hasOwn(input, "managedKey"), false);
});

test("a copy of a rule with unreadable facets needs facets before it is saved", () => {
  const unreadable = {
    ...managedRule,
    appliedFacets: [],
    facetsUnreadable: true,
  };
  const draft = copyRuleSetDraft(unreadable, scoring);
  assert.equal(isMissingRuleSetFacets(draft), true);
  assert.equal(
    isMissingRuleSetFacets({ ...draft, appliedFacets: ["movie"] }),
    false,
  );

  // An empty list that was read as written still means every facet.
  const everyFacet = copyRuleSetDraft(
    { ...managedRule, appliedFacets: [], facetsUnreadable: false },
    scoring,
  );
  assert.equal(isMissingRuleSetFacets(everyFacet), false);
});

test("community copies format only the draft and preserve source until explicitly saved", () => {
  const record = {
    ...managedRule,
    regoSource:
      'score_entry["bonus"] := 200 if { input.release.is_remux; true }',
  };
  const original = structuredClone(record);
  const draft = copyRuleSetDraft(record, scoring);
  assert.equal(
    draft.regoSource,
    'score_entry["bonus"] := 200 if {\n  input.release.is_remux\n  true\n}',
  );
  assert.deepEqual(record, original);
  assert.equal(createRuleSetInput(draft, scoring).regoSource, draft.regoSource);
});

test("managed rules remain guarded from user-owned edit and delete actions", () => {
  assert.equal(isUserOwnedRuleSet(managedRule), false);
  assert.equal(isUserOwnedRuleSet({ ...managedRule, isManaged: false }), true);
});

test("rule input reference exposes parser tokens and retires guide facts", () => {
  const releaseSection = ruleInputContract.sections.find(
    (section) => section.path === "input.release",
  );
  const guideFacts = releaseSection?.fields.find(
    (field) => field.field === "guide_facts",
  );

  assert.equal(guideFacts, undefined);
  assert.deepEqual(
    releaseSection?.fields.find((field) => field.field === "normalized_tokens"),
    {
      field: "normalized_tokens",
      type: "string[]",
      descKey: "settings.refReleaseNormalizedTokens",
    },
  );
});
