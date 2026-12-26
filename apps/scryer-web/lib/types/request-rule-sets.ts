/// Request rules decide what happens to a media request the moment it is
/// submitted. An enabled rule covering the library decides; with none, the
/// requester's library permission does. A rule is created disabled, so
/// enabling one is always a deliberate second step.

/// What a decision came to. `MANUAL_REVIEW` is the domain default, so an
/// unreadable verdict never reads back as an approval or a denial.
export type RequestDecisionOutcome = "AUTO_APPROVE" | "MANUAL_REVIEW" | "DENY";

/// One rule's vote. Null on a vote record means the rule errored rather than
/// abstaining, which is why the wire type is nullable.
export type RequestVote = "APPROVE" | "DENY" | "MANUAL" | "ABSTAIN";

/// What wrote a lifecycle claim: the finite window a request asked for. A
/// request approved without a lease writes no claim.
export type LifecycleClaimProducer = "REQUEST_LEASE";

/// A lifecycle claim is only ever a time to delete.
export type LifecycleClaimKind = "RETAIN_UNTIL";

/// Where a claim is in its life. `DORMANT` is a lease that exists but has not
/// started, because the title has not imported yet; `CONVERTED` is a lease that
/// was replaced by a permanent hold and kept as history.
export type LifecycleClaimState =
  "DORMANT" | "ACTIVE" | "EXPIRED" | "RELEASED" | "CONVERTED";

/// A head a request rule's source can define, as the API names it
/// (`SET_LEASE_DAYS`). The heads a build knows come from the served output
/// descriptors, so this is any string the server sends.
export type RequestActionHead = string;

/// What a request rule's source can do, read from the source by the server:
/// the heads it defines and every literal each valued head can produce.
export type RequestDeclaredActions = {
  heads: RequestActionHead[];
  qualityProfiles: string[];
  /// `0` is forever.
  leaseDays: number[];
  monitors: string[];
  /// Season numbers `set_monitor_seasons` can pick.
  monitorSeasons: number[];
  requiredAudioLanguages: string[];
  preferredAudioLanguages: string[];
  /// Names of the added quality profiles `disable_quality_profiles` can
  /// switch off.
  disabledQualityProfiles: string[];
  addTags: string[];
  notifications: string[];
};

/// One shaped value and the name of the rule set that set it. The requester's
/// own pre-flight selects only the value.
export type RequestShapedValue<T> = {
  value: T;
  ruleSetName?: string;
};

/// What an approval of this request would be changed to. Applied on
/// auto-approve, offered to the approver as suggestions on manual review, and
/// trace only on deny. A head two rules disagreed on is in `conflicts` and
/// carries no value.
export type RequestShaping = {
  qualityProfile: RequestShapedValue<string> | null;
  /// `0` is forever.
  leaseDays: RequestShapedValue<number> | null;
  monitor: RequestShapedValue<string> | null;
  /// Season numbers, sorted; an approval monitors only these.
  monitorSeasons: RequestShapedValue<number[]> | null;
  requiredAudioLanguages: RequestShapedValue<string[]> | null;
  preferredAudioLanguages: RequestShapedValue<string[]> | null;
  /// Names of the added quality profiles the created title starts with
  /// switched off. Not selected on the requester's pre-flight.
  disabledQualityProfiles?: RequestShapedValue<string[]> | null;
  /// Not selected on the requester's pre-flight.
  notifications?: RequestShapedValue<string>[];
  conflicts: RequestActionHead[];
};

export type RequestRuleSetRecord = {
  id: string;
  name: string;
  description: string;
  enabled: boolean;
  libraryIds: string[];
  /// Absent on payloads that do not select it.
  declaredActions?: RequestDeclaredActions;
  createdAt: string;
  updatedAt: string;
};

export type RequestRuleRevision = {
  id: string;
  ruleSetId: string;
  revisionNumber: number;
  /// Editor-stripped source: the API removes the package and import lines it
  /// generates, so what round-trips through the editor is what the author wrote.
  regoSource: string;
  sourceContentHash: string;
  createdBy: string | null;
  createdAt: string;
};

export type RequestRuleSetDetail = {
  ruleSet: RequestRuleSetRecord;
  revision: RequestRuleRevision;
  /// The stored builder document, read only by the single-rule query. Opaque
  /// until `parseRuleBuilderModel` reads it.
  builderModel?: unknown;
};

export type RequestRuleValidationResult = {
  valid: boolean;
  errors: string[];
  diagnostics?: import("../utils/rego-diagnostics").RuleValidationDiagnostic[];
  /// Findings that never block saving.
  warnings?: import("../utils/rego-diagnostics").RuleValidationDiagnostic[];
  /// Null when the source could not be read.
  declaredActions?: RequestDeclaredActions | null;
  unavailable?: boolean;
};

/// Why Scryer could not read a fact a rule asks for, so the request was held
/// for a person.
export const REQUEST_HOLD_REASONS = [
  "METADATA_UNAVAILABLE",
  "NOT_YET_COLLECTED",
  "CATALOG_UNAVAILABLE",
  "REQUESTER_TITLES_UNAVAILABLE",
  "REQUEST_HISTORY_UNAVAILABLE",
  "LIFECYCLE_CLAIMS_UNAVAILABLE",
  "QUALITY_PROFILE_UNAVAILABLE",
  "WATCHLIST_NOT_SYNCED",
  "WATCHLIST_STALE",
  "LIST_STORE_UNREADABLE",
  "LIST_EXCLUSIONS_UNAVAILABLE",
  "STORAGE_ROOT_UNAVAILABLE",
  "STORAGE_NOT_SAMPLED",
  "STORAGE_SAMPLE_STALE",
  "STORAGE_CAPACITY_UNAVAILABLE",
] as const;
export type RequestHoldReason = (typeof REQUEST_HOLD_REASONS)[number];

/// Why no rule decided a request outright.
export const REQUEST_FALLBACKS = [
  "RULE_MANUAL",
  "HELD",
  "ERROR",
  "NO_RULE_MATCHED",
  "LIBRARY_PERMISSION",
  "SHAPING_CONFLICT",
  "SHAPING_INVALID",
  "REPORT_CONFLICT",
] as const;
export type RequestFallback = (typeof REQUEST_FALLBACKS)[number];

/// The whole vocabulary a requester is permitted to see about why a rule
/// decided what it did: a stable code and the name of the rule that raised it.
export type RequestPreflightReason = {
  code: string;
  /// Set when Scryer itself held the request; null for a code a rule's author
  /// wrote, and for a hold this build does not know.
  holdReason: RequestHoldReason | null;
  ruleName: string;
};

/// One rule's contribution to a decision. Only a manager of the request's
/// library ever receives these; a requester reading their own request gets the
/// same decision with `votes` emptied.
export type RequestRuleVoteRecord = {
  ruleSetId: string;
  ruleSetName: string;
  /// `0` on a preview's synthesised vote: a preview result carries no revision
  /// and a guess would be worse than nothing. Never render it as a revision.
  revisionNumber: number;
  vote: RequestVote | null;
  held: boolean;
  reasonCodes: string[];
  tags: string[];
  error: string | null;
};

export type RequestRuleDecisionRecord = {
  /// Null on a preview, which persists no trace and so has nothing to point at.
  id: string | null;
  requestId: string | null;
  evaluatedAt: string;
  /// What actually happened. `policyOutcome` is what the rules alone came to;
  /// the two differ only when the rules approved, the tag registry could not
  /// be read, and the request was held. Traces from 0.22 and earlier may also differ when the
  /// facts could not be assembled and the Auto-Approve permission decided.
  effectiveOutcome: RequestDecisionOutcome;
  policyOutcome: RequestDecisionOutcome;
  /// `fallbackReason` typed; null when there is none or it is not known.
  fallback: RequestFallback | null;
  fallbackReason: string | null;
  votes: RequestRuleVoteRecord[];
  reasons: RequestPreflightReason[];
  tags: string[];
  /// Absent where a view does not select it.
  shaping?: RequestShaping | null;
  inputSchemaVersion: number;
};

export type RequestRulePreviewResult = {
  ruleSetId: string;
  sourceContentHash: string;
  decision: RequestRuleDecisionRecord;
  metadataPartial: boolean;
  /// Of the tags the rule emitted, the ones the tag registry does not define.
  /// They are dropped when a request is decided, so the author has to define
  /// them in Settings before the rule can apply them. `decision.tags` still
  /// lists everything the rule emitted.
  undefinedTags: string[];
  /// The document the matcher actually saw, or null when it could not be
  /// re-parsed. The "why did this not match" affordance.
  inputDocument: unknown;
  /// What a report rule said about the sample report; null for a request
  /// rule.
  reportVote?: "ABSTAIN" | "MARK_BAD" | "REJECT" | "CONFLICT" | null;
  /// What submitting the sample report would do with this rule alone; null
  /// for a request rule.
  reportOutcome?: "REVIEW" | "REJECT" | "MARK_BAD" | null;
};

/// What the requester's own pre-flight returns. It has no field a vote could
/// travel in, which is the guarantee rather than a convention.
export type RequestPreflightResult = {
  outcome: RequestDecisionOutcome;
  reasons: RequestPreflightReason[];
  tags: string[];
  metadataPartial: boolean;
  /// Why the verdict fell back to needing approval, when it did. It names the
  /// shape of the fallback and never a rule, so it is safe on the requester's
  /// surface.
  /// `fallbackReason` typed; null when there is none or it is not known.
  fallback: RequestFallback | null;
  fallbackReason: string | null;
  shaping: RequestShaping | null;
};

export type TitleClaimRecord = {
  id: string;
  titleId: string;
  libraryId: string;
  producer: LifecycleClaimProducer;
  producerRef: string | null;
  kind: LifecycleClaimKind;
  state: LifecycleClaimState;
  durationDays: number | null;
  startsAt: string | null;
  expiresAt: string | null;
  createdBy: string | null;
  createdAt: string;
  updatedAt: string;
  releasedReason: string | null;
};

/// The lease holding a request's created title. Null until an approval creates
/// the claim, and `DORMANT` with no window until the title first imports.
export type MediaRequestLeaseRecord = {
  requestedDays: number | null;
  approvedDays: number | null;
  state: LifecycleClaimState;
  startsAt: string | null;
  expiresAt: string | null;
};

/// The metadata a request was decided against, captured at submit time so an
/// approver and the rule that judged them read the same numbers.
export type MediaRequestMetadataRecord = {
  partial: boolean;
  missing: string[];
  genres: string[];
  contentRatings: Array<{ source?: string | null; value?: string | null }>;
  ageRating: number | null;
  certificationLabel: string | null;
  certificationRank: number | null;
  isAdult: boolean;
  tmdbVoteAverage: number | null;
  tmdbVoteCount: number | null;
  popularity: number | null;
  awardCount: number;
};

export type RequestRuleSetDraft = {
  name: string;
  description: string;
  regoSource: string;
  libraryIds: string[];
  /// Set while the draft is still exactly what the builder writes.
  builderModel: import("../utils/rule-builder").RuleBuilderModel | null;
};

/// One account a preview can run as.
export type RequestRuleUserOption = {
  id: string;
  username: string;
};

/// The sample an author previews a matcher against. `leaseForever` and
/// `leaseDays` are mutually exclusive; sending both is refused by the API.
export type RequestRulePreviewSample = {
  userId: string;
  libraryId: string;
  externalIds: Array<{ source: string; value: string }>;
  titleLabel: string;
  qualityProfileId: string;
  monitorType: string;
  leaseForever: boolean;
  leaseDays: number;
};
