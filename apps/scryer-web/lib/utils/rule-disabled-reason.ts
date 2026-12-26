import type { RuleDisabledReason, RuleSetRecord } from "../types/rule-sets.ts";

type Translate = (key: string) => string;

/** Labels for the reasons Scryer turns a rule off on its own. */
export const RULE_DISABLED_REASON_KEYS: Record<RuleDisabledReason, string> = {
  INPUT_RETIRED: "settings.ruleDisabledReason.RULE_INPUT_RETIRED",
  FACETS_UNREADABLE: "error.reason.RULE_FACETS_UNREADABLE",
  TAG_FILTER_UNREADABLE: "error.reason.RULE_TAG_FILTER_UNREADABLE",
  EVALUATION_PHASE_UNREADABLE: "error.reason.RULE_EVALUATION_PHASE_UNREADABLE",
  UNRECOGNIZED: "settings.ruleDisabledReason.UNRECOGNIZED",
};

/** Whether the server reports the reason in a sentence it stored earlier. */
const HAS_STORED_SENTENCE: Record<RuleDisabledReason, boolean> = {
  INPUT_RETIRED: true,
  FACETS_UNREADABLE: false,
  TAG_FILTER_UNREADABLE: false,
  EVALUATION_PHASE_UNREADABLE: false,
  UNRECOGNIZED: true,
};

/**
 * Why a rule was turned off. A stored sentence is shown as it is, since it can
 * hold an earlier reason too; the label covers every other case. Null for a
 * rule that was not turned off by Scryer.
 */
export function ruleDisabledReasonMessage(
  rule: Pick<RuleSetRecord, "disabledReason" | "disabledReasonCode">,
  t: Translate,
): string | null {
  const code = rule.disabledReasonCode;
  if (!code) return rule.disabledReason || null;
  if (HAS_STORED_SENTENCE[code] && rule.disabledReason) {
    return rule.disabledReason;
  }
  return t(RULE_DISABLED_REASON_KEYS[code]);
}
