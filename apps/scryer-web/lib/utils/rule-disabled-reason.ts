type Translate = (key: string) => string;

/** Labels for the reasons Scryer turns a rule off on its own. */
export const RULE_DISABLED_REASON_KEYS: Record<string, string> = {
  RULE_INPUT_RETIRED: "settings.ruleDisabledReason.RULE_INPUT_RETIRED",
  RULE_FACETS_UNREADABLE: "error.reason.RULE_FACETS_UNREADABLE",
};

/**
 * Why a rule was turned off: its reason's label, or the server's sentence for
 * a rule whose reason has no code this client knows. Null for a rule that was
 * not turned off by Scryer.
 */
export function ruleDisabledReasonMessage(
  rule: { disabledReason?: string | null; disabledReasonCode?: string | null },
  t: Translate,
): string | null {
  const code = rule.disabledReasonCode;
  if (code && Object.hasOwn(RULE_DISABLED_REASON_KEYS, code)) {
    return t(RULE_DISABLED_REASON_KEYS[code]);
  }
  return rule.disabledReason || code || null;
}
