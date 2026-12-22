import type { ExternalId, Facet, MonitorType } from "./titles";

export type ListScope = "PUBLIC" | "PERSONAL";
export type ListMode = "ADD" | "HOLD" | "REQUEST" | "DISCOVER";
export type ListOnLeave = "KEEP" | "LOG" | "UNMONITOR" | "TAG";
export type ListSyncState = "OK" | "NEW" | "FAIL" | "OFF";
export type ListPolicy = "AUTO" | "APPROVAL" | "NONE";
export type ListExclusionScopeKind = "ALL_LISTS" | "LIST";
export type ListSyncRunOutcome = "SUCCEEDED" | "FAILED" | "SKIPPED";
export type ListMembershipState =
  | "IN_LIBRARY"
  | "ADDED"
  | "REQUESTED"
  | "HELD"
  | "REJECTED"
  | "FILTERED"
  | "EXCLUDED"
  | "UNRESOLVED"
  | "BLOCKED_PERMISSION"
  | "DISCOVER"
  | "PENDING";
export type ListFilterKind =
  | "MONITOR_SPECIALS"
  | "FILLER_POLICY"
  | "RECAP_POLICY"
  | "RATINGS"
  | "EXCLUDE_CANONICAL_TAGS"
  | "EXCLUDE_ADULT"
  | "RATING_AT_LEAST"
  | "RELEASE_YEAR"
  | "EXCLUDE_GENRES"
  | "FORMAT"
  | "LANGUAGE"
  | "SKIP_ON_MY_STREAMING_SERVICES"
  | "RELEASED_ONLY"
  | "DIRECTOR_CREDITS_ONLY"
  | "NOT_SEQUEL_WITHOUT_BASE";
export type ListAuthBadge =
  "NO_ACCOUNT" | "NO_ACCOUNT_NEEDS_VALUE" | "MEMBER_ACCOUNT" | "SERVER_API_KEY";
export type ListSourceParamType = "TEXT" | "URL" | "ENUM" | "SEASON";
export type ListNoteTone = "INFO" | "WARN" | "BAD";

export type ListParam = { key: string; value: string };

export type ListProviderTile = { bg: string; ink: string; abbr: string };

export type ListSourceParamDefinition = {
  key: string;
  label: string;
  type: ListSourceParamType;
  options: string[];
  required: boolean;
};

export type ListProviderItem = {
  id: string;
  name: string;
  description: string | null;
  kinds: Facet[];
  sourceType: string;
  params: ListSourceParamDefinition[];
  personal: boolean;
  defaultIntervalSeconds: number;
};

export type ListProviderGroup = {
  label: string;
  authBadge: ListAuthBadge;
  items: ListProviderItem[];
};

export type ListUrlPattern = {
  pattern: string;
  sourceType: string;
  captures: Array<{ group: string; param: string }>;
};

export type ListProviderManifest = {
  providerType: string;
  name: string;
  summary: string | null;
  blurb: string | null;
  tile: ListProviderTile | null;
  coverage: Facet[];
  groups: ListProviderGroup[];
  notes: Array<{ tone: ListNoteTone; textKey: string }>;
  urlPatterns: ListUrlPattern[];
  configFields: ListProviderSettingField[];
  /** The key each member supplies to connect their own account, when the provider takes one. */
  memberKey: ListMemberKey | null;
};

export type ListMemberKey = {
  label: string;
  helpText: string | null;
  helpUrl: string | null;
  /** The member still approves at the provider once the key is accepted. */
  approval: boolean;
};

export type ListProviderSettingFieldType =
  | "STRING"
  | "PASSWORD"
  | "MULTILINE"
  | "BOOL"
  | "SELECT"
  | "FILTERED_SELECT"
  | "NUMBER"
  | "PATH"
  | "TAG";

export type ListProviderSettingField = {
  key: string;
  label: string;
  helpText: string | null;
  type: ListProviderSettingFieldType;
  required: boolean;
  secret: boolean;
  isSet: boolean;
  value: string | null;
  /** The choices of a select field, in the provider's order. */
  options: Array<{ value: string; label: string }>;
};

export type ListProviderSettings = {
  providerType: string;
  fields: ListProviderSettingField[];
};

export type ListProviderSettingChange = { key: string; value: string | null };

export type TitleListMembership = {
  subscriptionId: string;
  name: string;
  state: ListMembershipState;
  addedByList: boolean;
  leftAt: string | null;
};

export type ListRoute = {
  kind: Facet;
  libraryId: string;
  qualityProfileId: string | null;
  rootFolderId: string | null;
  /** Preserve values from older or newer servers when editing other route fields. */
  monitorType: MonitorType | { wireValue: string };
  minAvailability: string | null;
  useSeasonFolders: boolean | null;
  releaseNumbering: string | null;
  tags: string[];
  /** Null inherits the library's and facet's; an empty list requires none. */
  requiredAudioLanguages?: string[] | null;
  /** In order; null or an empty list inherits. */
  preferredAudioLanguages?: string[] | null;
};

export type ListFilter = {
  facet?: Facet | null;
  matchAny?: boolean;
  minimums?: Array<{ source: string; value: number }>;
  unresolvedLabels?: string[];
  kind: ListFilterKind;
  scale: string | null;
  value: number | null;
  from: number | null;
  to: number | null;
  values: string[];
};

export type ListCounts = {
  total: number;
  inLibrary: number;
  added: number;
  requested: number;
  held: number;
  filtered: number;
  excluded: number;
  unresolved: number;
};

export type ListSyncStatus = {
  state: ListSyncState;
  lastAt: string | null;
  nextAt: string | null;
  errorMessage: string | null;
  errorAt: string | null;
  pausedUntil: string | null;
};

export type ListSubscription = {
  id: string;
  scope: ListScope;
  name: string;
  providerUrl: string | null;
  source: {
    provider: string;
    sourceType: string;
    params: ListParam[];
  };
  kinds: Facet[];
  enabled: boolean;
  mode: ListMode;
  routes: ListRoute[];
  filters: ListFilter[];
  maxPerSync: number | null;
  onLeave: ListOnLeave;
  intervalSeconds: number;
  sync: ListSyncStatus;
  counts: ListCounts;
  createdAt: string;
  updatedAt: string;
  /** The linked account a personal list is read through; null for a public list. */
  accountId: string | null;
};

export type ListPreviewItem = {
  canonicalSmgId: number | null;
  seriesMovieParentSmgId: number | null;
  externalRatings: import("@/lib/utils/title-ratings").TitleExternalRating[];
  genresAndThemes: string[];
  originalLanguage: string | null;
  releaseDate: string | null;
  itemKey: string;
  displayTitle: string;
  year: number | null;
  kind: Facet | null;
  posterUrl: string | null;
};

export type ListPreview = {
  recognized: boolean;
  provider: string | null;
  sourceType: string | null;
  params: ListParam[];
  name: string | null;
  kinds: Facet[];
  total: number;
  inLibrary: number;
  filtered: number;
  excluded: number;
  unresolved: number;
  wouldAdd: ListPreviewItem[];
};

export type ListMembership = {
  seriesMovieLinkId: string | null;
  itemKey: string;
  rank: number | null;
  season: number | null;
  kind: Facet;
  state: ListMembershipState;
  stateReason: string | null;
  displayTitle: string | null;
  year: number | null;
  /** Metadata service title the entry was matched to. */
  smgTitleId: number | null;
  externalIds: ExternalId[];
  titleId: string | null;
  requestId: string | null;
  addedByList: boolean;
  firstSeenAt: string;
  lastSeenAt: string;
};

export type ListMembershipPage = {
  totalCount: number;
  items: ListMembership[];
};

export type ListSyncRun = {
  id: string;
  startedAt: string;
  finishedAt: string | null;
  outcome: ListSyncRunOutcome;
  counts: ListCounts;
  errorMessage: string | null;
};

export type ListExclusion = {
  id: string;
  kind: Facet;
  externalIds: ExternalId[];
  displayTitle: string;
  year: number | null;
  scope: ListExclusionScopeKind;
  subscriptionId: string | null;
  subscriptionName: string | null;
  createdAt: string;
};

export type MemberListPolicy = {
  user: { id: string; username: string };
  policy: ListPolicy;
  listRequestsLast30d: number;
};

/** The editable part of a subscription, shared by follow and edit. */
export type ListSubscriptionDraft = {
  name: string;
  kinds: Facet[];
  mode: ListMode;
  routes: ListRoute[];
  filters: ListFilter[];
  maxPerSync: number | null;
  onLeave: ListOnLeave;
};

/** Where a new subscription reads from: a manifest item or a recognised URL. */
export type ListSourceDraft = {
  /** An account-discovered source already supplies its identity parameters. */
  fixedParams?: boolean;
  previewFilters?: ListFilter[];
  previewKinds?: Facet[];
  previewMaxPerSync?: number | null;
  provider: string;
  sourceType: string;
  params: ListParam[];
  url: string | null;
  credentialId?: string;
};

export type ListAccount = {
  id: string;
  provider: string;
  externalUserId: string;
  username: string | null;
  displayName: string | null;
  status: "ACTIVE" | "EXPIRED" | "REVOKED";
  errorMessage: string | null;
  linkedAt: string;
  lastUsedAt: string | null;
  ownedLists: Array<{
    id: string;
    name: string;
    kinds: Facet[];
    sourceType: string;
    params: ListParam[];
  }>;
  statuses: Array<{
    key: string;
    label: string;
    kinds: Facet[];
    sourceType: string;
    params: ListParam[];
  }>;
};

export type ListAccountLinkSession = {
  sessionId: string;
  state: string;
  authorizeUrl: string;
  authorizationOrigin: string;
  expiresAt: string;
  pollRequired: boolean;
};

export type ListProviderApp = {
  provider: string;
  clientId: string | null;
  redirectUri: string | null;
  clientSecretSet: boolean;
  enabled: boolean;
};
