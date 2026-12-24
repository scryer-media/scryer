import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import type { RuleDisabledReason } from "../types/rule-sets.ts";
import {
  RULE_DISABLED_REASON_KEYS,
  ruleDisabledReasonMessage,
} from "./rule-disabled-reason.ts";

const reasons = Object.keys(RULE_DISABLED_REASON_KEYS) as RuleDisabledReason[];

test("every reason has a label for when there is no sentence", () => {
  for (const disabledReasonCode of reasons) {
    const key = RULE_DISABLED_REASON_KEYS[disabledReasonCode];
    assert.ok(Object.hasOwn(en, key), key);
    assert.equal(
      ruleDisabledReasonMessage(
        { disabledReasonCode },
        (key) => `label ${key}`,
      ),
      `label ${key}`,
    );
  }
});

test("a sentence stored for a rule is shown whole", () => {
  const disabledReason = "earlier reason; retired reason";
  for (const disabledReasonCode of [
    null,
    undefined,
    "INPUT_RETIRED",
    "UNRECOGNIZED",
  ] as const) {
    assert.equal(
      ruleDisabledReasonMessage(
        { disabledReasonCode, disabledReason },
        (key) => key,
      ),
      disabledReason,
    );
  }
});

test("an unreadable rule is explained by its translated label", () => {
  for (const disabledReasonCode of [
    "FACETS_UNREADABLE",
    "TAG_FILTER_UNREADABLE",
    "EVALUATION_PHASE_UNREADABLE",
  ] as const) {
    assert.equal(
      ruleDisabledReasonMessage(
        { disabledReasonCode, disabledReason: "server sentence" },
        (key) => key,
      ),
      RULE_DISABLED_REASON_KEYS[disabledReasonCode],
    );
  }
});

test("a rule that was not turned off by Scryer has no reason", () => {
  assert.equal(
    ruleDisabledReasonMessage({ disabledReason: null }, (key) => key),
    null,
  );
});
