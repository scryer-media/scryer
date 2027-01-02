/// Why Scryer turned a rule off, as the server sends it.
export type RuleDisabledReason =
  | "INPUT_RETIRED"
  | "FACETS_UNREADABLE"
  | "TAG_FILTER_UNREADABLE"
  | "EVALUATION_PHASE_UNREADABLE"
  | "UNRECOGNIZED";

export type RuleSetRecord = {
  id: string;
  name: string;
  description: string;
  regoSource: string;
  enabled: boolean;
  priority: number;
  evaluationPhase?: "baseline" | "additional";
  disabledReason?: string | null;
  /// The reason behind `disabledReason`, when it has one.
  disabledReasonCode?: RuleDisabledReason | null;
  exclusiveGroup?: string | null;
  appliedFacets: string[];
  isManaged: boolean;
  managedKey: string | null;
  managedTagFilter: string[] | null;
  createdAt: string;
  updatedAt: string;
  /// The stored builder document, read only by the single-rule query. Opaque
  /// until `parseRuleBuilderModel` reads it.
  builderModel?: unknown;
  /// None of the rule's stored facets can be read, so its empty list does not
  /// mean every facet. Read only by the single-rule query.
  facetsUnreadable?: boolean;
};

export type RuleSetDraft = {
  name: string;
  description: string;
  regoSource: string;
  enabled: boolean;
  priority: number;
  appliedFacets: string[];
  /// The draft copies a rule whose facets cannot be read: saving it without
  /// choosing any would make a rule for every facet.
  facetsRequired?: true;
  /// Set while the draft is still exactly what the builder writes.
  builderModel: import("../utils/rule-builder").RuleBuilderModel | null;
};

export type RuleValidationResult = {
  valid: boolean;
  errors: string[];
  diagnostics?: import("../utils/rego-diagnostics").RuleValidationDiagnostic[];
};
