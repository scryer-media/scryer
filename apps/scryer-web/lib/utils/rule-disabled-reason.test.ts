import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  RULE_DISABLED_REASON_KEYS,
  ruleDisabledReasonMessage,
} from "./rule-disabled-reason.ts";

test("a known reason is translated", () => {
  for (const [disabledReasonCode, key] of Object.entries(
    RULE_DISABLED_REASON_KEYS,
  )) {
    assert.ok(Object.hasOwn(en, key), key);
    assert.equal(
      ruleDisabledReasonMessage(
        { disabledReasonCode, disabledReason: "server sentence" },
        (key) => `translated ${key}`,
      ),
      `translated ${key}`,
    );
  }
});

test("a reason without a known code shows the server sentence", () => {
  for (const disabledReasonCode of [undefined, null, "RULE_SOMETHING_NEW"]) {
    assert.equal(
      ruleDisabledReasonMessage(
        { disabledReasonCode, disabledReason: "server sentence" },
        (key) => key,
      ),
      "server sentence",
    );
  }
});

test("an unknown code without a sentence is shown as it is", () => {
  assert.equal(
    ruleDisabledReasonMessage(
      { disabledReasonCode: "RULE_SOMETHING_NEW" },
      (key) => key,
    ),
    "RULE_SOMETHING_NEW",
  );
});

test("a rule that was not turned off by Scryer has no reason", () => {
  assert.equal(
    ruleDisabledReasonMessage({ disabledReason: null }, (key) => key),
    null,
  );
});
