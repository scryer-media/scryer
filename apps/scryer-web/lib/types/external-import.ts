// Result-type companions for the multi-instance external-import flow.
// Keep in sync with the payload types in
// crates/scryer-interface-media-types/src/lib.rs and the selection sets in
// lib/graphql/{mutations,queries}.ts.

import type { JobRunStatus } from "./jobs";

export type ExternalArrSourceKind = "SONARR" | "RADARR";
export type ExternalImportConnectionKind = "SONARR" | "RADARR" | "PROWLARR";

export type ExternalImportConnection = {
  baseUrl: string;
  apiKey: string;
};

export type ExternalImportConnectionValidation = {
  kind: ExternalImportConnectionKind;
  baseUrl: string;
  connected: boolean;
  version: string | null;
  error: string | null;
};

/** One warmed Sonarr/Radarr instance as reflected by `previewExternalImport`. */
export type ExternalImportArrSource = {
  sessionId: string;
  sourceKey: string;
  kind: ExternalArrSourceKind;
  baseUrl: string;
  connected: boolean;
  version: string | null;
  status: ExternalImportMonitorWarmupStatus;
  error: string | null;
  fileEvidenceDirect: number;
  fileEvidenceFromHistory: number;
  fileEvidencePartial: boolean;
};

/** A root folder discovered during a Sonarr/Radarr warmup. */
export type ExternalImportRootFolder = {
  sourceWarmupSessionId: string;
  sourceKey: string;
  kind: ExternalArrSourceKind;
  arrRootPath: string;
};

export type ExternalImportDownloadClient = {
  sourceKeys: string[];
  name: string;
  implementation: string;
  scryerClientType: string | null;
  host: string | null;
  port: string | null;
  useSsl: boolean;
  urlBase: string | null;
  username: string | null;
  apiKeyPresent: boolean;
  dedupKey: string;
  supported: boolean;
  requiresPasswordOverride: boolean;
};

export type ExternalImportIndexer = {
  sourceKeys: string[];
  name: string;
  implementation: string;
  scryerProviderType: string | null;
  baseUrl: string | null;
  apiKeyPresent: boolean;
  dedupKey: string;
  supported: boolean;
  childCount: number;
  childNames: string[];
  requiresApiKeyOverride: boolean;
  apiKeyHelpUrl: string | null;
};

export type ExternalImportPreview = {
  prowlarrConnected: boolean;
  prowlarrVersion: string | null;
  prowlarrError: string | null;
  arrSources: ExternalImportArrSource[];
  rootFolders: ExternalImportRootFolder[];
  downloadClients: ExternalImportDownloadClient[];
  indexers: ExternalImportIndexer[];
};

export type ExternalImportResult = {
  mediaPathsSaved: boolean;
  downloadClientsCreated: number;
  indexersCreated: number;
  pluginsInstalled: string[];
  errors: string[];
};

export type ExternalImportSourceJob = {
  runId: string;
  active: boolean;
  ready: boolean;
  updatedAt: string;
  items: {
    key: string;
    name: string;
    configId: string;
    kind: string;
    state:
      | "queued"
      | "installing"
      | "checking"
      | "saving"
      | "succeeded"
      | "failed"
      | "interrupted"
      | "skipped";
    reason: string | null;
    message: string | null;
  }[];
};

export type ExternalImportMonitorWarmupStatus =
  "QUEUED" | "RUNNING" | "COMPLETED" | "CANCELED" | "FAILED";

export type ExternalImportMonitorWarmupPhase =
  | "LOADING_INDEXERS"
  | "LOADING_MOVIES"
  | "LOADING_SERIES"
  | "LOADING_EPISODES"
  | "BUILDING_SNAPSHOT"
  | "READY";

export type ExternalImportMonitorWarmupPhaseProgress = {
  total: number;
  completed: number;
  failed: number;
};

export type ExternalImportMonitorWarmupProgress = {
  sessionId: string;
  status: ExternalImportMonitorWarmupStatus;
  phase: ExternalImportMonitorWarmupPhase;
  startedAt: string;
  updatedAt: string;
  overallTotalKnown: boolean;
  overallProgress: ExternalImportMonitorWarmupPhaseProgress;
  moviesTotalKnown: boolean;
  moviesProgress: ExternalImportMonitorWarmupPhaseProgress;
  seriesTotalKnown: boolean;
  seriesProgress: ExternalImportMonitorWarmupPhaseProgress;
  episodeFetchTotalKnown: boolean;
  episodeFetchExpectedTotal: number | null;
  episodeFetchExpectedMonitoredTotal: number | null;
  episodeFetchProgress: ExternalImportMonitorWarmupPhaseProgress;
  snapshotBuildTotalKnown: boolean;
  snapshotBuildProgress: ExternalImportMonitorWarmupPhaseProgress;
  matchedMovieCount: number;
  matchedSeriesCount: number;
  unmatchedMovieCount: number;
  unmatchedSeriesCount: number;
  ambiguousMovieCount: number;
  ambiguousSeriesCount: number;
  errorMessage: string | null;
};

/** Aggregated title-fetch progress across all per-instance warmup sessions. */
export type ExternalImportAggregateWarmupProgress = {
  status: ExternalImportMonitorWarmupStatus;
  titlesTotalKnown: boolean;
  titlesFetched: number;
  titlesTotal: number;
  errorMessage: string | null;
};

export type ExternalRuleImportSource = "SONARR" | "RADARR" | "MAINTAINERR";

export type ExternalRuleImportPhase =
  "QUEUED" | "FETCHING" | "PLANNING" | "SAVING" | "FINISHED";

export type ExternalRuleImportItemState =
  | "PENDING"
  | "SAVED"
  | "SAVED_NEEDS_REVIEW"
  | "SAVED_FAILED_TRANSLATION"
  | "SKIPPED_EXISTS"
  | "FAILED";

/** Connection for one rule import. Maintainerr has no API key; it is ignored. */
export type ExternalRuleImportInput = {
  source: ExternalRuleImportSource;
  baseUrl: string;
  apiKey?: string | null;
};

/** A coded observation; `message` is display copy, `code` decides behavior. */
export type ExternalRuleImportFact = {
  code: string;
  message: string;
  details: unknown;
};

export type ExternalRuleImportItem = {
  key: string;
  sourceName: string;
  savedName: string | null;
  ruleSetId: string | null;
  state: ExternalRuleImportItemState;
  reason: string | null;
  message: string | null;
  facts: ExternalRuleImportFact[];
};

export type ExternalRuleImportCounts = {
  total: number;
  pending: number;
  saved: number;
  savedNeedsReview: number;
  savedFailedTranslation: number;
  skippedExists: number;
  failed: number;
};

/** Per-item report of one rule import run. */
export type ExternalRuleImportStatus = {
  runId: string;
  status: JobRunStatus;
  active: boolean;
  revision: number;
  updatedAt: string;
  source: ExternalRuleImportSource;
  baseUrl: string;
  phase: ExternalRuleImportPhase;
  reason: string | null;
  message: string | null;
  counts: ExternalRuleImportCounts;
  items: ExternalRuleImportItem[];
  facts: ExternalRuleImportFact[];
};
