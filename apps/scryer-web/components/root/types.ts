export type ViewId =
  | "api-explorer"
  | "dashboard"
  | "movies"
  | "series"
  | "anime"
  | "discovery"
  | "requests"
  | "activity"
  | "calendar"
  | "lists"
  | "wanted"
  | "settings"
  | "logs"
  | "system";
export type SystemSection = "overview" | "jobs" | "recycleBin";
export type LogsSection = "logs" | "audit";
export type ActivitySection = "activity" | "import" | "history" | "optical";
export type WantedSection =
  | "wanted"
  | "waiting"
  | "cutoff"
  | "pending"
  | "subtitles";
/// Panes of the Lists page. Public lists are the default and have no segment
/// of their own, so `/lists` keeps meaning the list table.
export type ListsSection =
  "public" | "personal" | "exclusions" | "providerApps";
export type SettingsSection =
  | "profile"
  | "general"
  | "backups"
  | "security"
  | "users"
  | "mediaServers"
  | "indexers"
  | "downloadClients"
  | "proxies"
  | "qualityProfiles"
  | "delayProfiles"
  | "titleTags"
  | "acquisition"
  | "rules"
  | "lifecycleRules"
  | "requestRules"
  | "plugins"
  | "scripts"
  | "listProviderApps"
  | "notifications"
  | "post-processing"
  | "subtitles"
  | "transcoding"
  | "posterOverlays"
  | "posterOverlayCollections"
  | "posterOverlaySync";

/// Panes of the Rules page. Scoring, lifecycle and request rules are three
/// kinds of the same subject, so they share one sidebar entry and are listed
/// under it. Each pane keeps its own
/// `SettingsSection` underneath, so permissions and the settings shell are
/// untouched.
export type RulesSection = "scoring" | "lifecycle" | "request";

/// Panes of the Lifecycle Rules page, reached through its route tabs. The
/// rule list is the default, so `/automation/rules/lifecycle` still means
/// what a bare lifecycle-rules link always meant. Exclusions live with the
/// gates because both answer "what is this instance allowed to do", not "what
/// would a rule match".
export type LifecycleRulesSection = "rules" | "try" | "candidates" | "history";

/// Panes of the Scoring Rules page: the operator's own rules, and the community
/// rule packs installed or available to install.
export type ScoringRulesSection = "rules" | "community";

/// Panes of the Request Rules page: the rules themselves, a request to try
/// them against, and the decisions they made.
export type RequestRulesSection = "rules" | "try" | "decisions";

/// Panes of the Indexers settings page. Seeding profiles live here rather than
/// in their own settings section because a profile is only ever reached
/// through the indexer that applies it. Proxies used to be a pane too; they
/// are a settings section of their own now that download clients assign them.
export type IndexerSettingsTab =
  "indexers" | "search" | "clients" | "seedingProfiles";

/// Panes of the Transcoding page: when encodes may run and the machines that
/// run them, and the saved transcode profiles.
export type TranscodingSection = "settings" | "profiles" | "optical";
export type ContentSettingsSection =
  | "overview"
  | "files"
  | "import"
  | "library"
  | "general"
  | "quality"
  | "renaming"
  | "routing";

export type OverviewTitleTarget = {
  id: string;
  slug?: string | null;
  libraryId?: string | null;
  librarySlug?: string | null;
};

export type Translate = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) => string;

export type ActivityEvent = {
  id: string;
  kind: string;
  severity: string;
  channels: string[];
  eventType?: string;
  message: string;
  actorUserId?: string | null;
  titleId?: string | null;
  occurredAt?: string | null;
};

export type IndexerQueryStats = {
  indexerId: string;
  indexerName: string;
  queriesLast24H: number;
  successfulLast24H: number;
  failedLast24H: number;
  lastQueryAt: string | null;
  apiRequestsToday: number;
  apiRequestsWindowStartedAt: string | null;
  apiRequestsObservedSince: string | null;
  apiCurrent: number | null;
  apiMax: number | null;
  grabCurrent: number | null;
  grabMax: number | null;
};

export type SystemHealth = {
  serviceReady: boolean;
  dbPath: string;
  datastoreEngine: string;
  datastoreMigrationKey: string | null;
  runtimePathStyle: "UNIX" | "WINDOWS";
  totalTitles: number;
  monitoredTitles: number;
  totalUsers: number;
  titlesMovie: number;
  titlesSeries: number;
  titlesAnime: number;
  titlesOther: number;
  recentEvents: number;
  recentEventPreview: string[];
  dbMigrationVersion: string | null;
  indexerStats: IndexerQueryStats[];
};

export type SmgVersionCompatibilityNotice = {
  status: string;
  minimumVersion: string;
  yourVersion: string;
  message: string;
  upgradeDeadline: string | null;
};

export type SmgScryerUpdateNotice = {
  available: boolean;
  currentVersion: string;
  latestVersion: string;
  latestTag: string;
  releaseUrl: string | null;
  publishedAt: string | null;
  checkedAt: string;
};
