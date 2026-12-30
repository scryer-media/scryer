import type { Subsystem } from "@/lib/subsystems/subsystems";
import type { Facet } from "./titles";

/** Which hearing-impaired subtitles satisfy a wanted language. */
export type SubtitleHearingImpairedMode = "EXCLUDE" | "ACCEPT" | "REQUIRE";

export type SubtitleLanguagePreference = {
  code: string;
  hearingImpairedMode: SubtitleHearingImpairedMode;
  forced: boolean;
};

/** When a profile's language is wanted, given the file's audio. */
export type SubtitleAudioCondition =
  "ANY" | "SKIP_WHEN_AUDIO_MATCHES" | "ONLY_WHEN_AUDIO_MATCHES";

/** Where a profile stops wanting further languages. */
export type SubtitleProfileCutoff = "NONE" | "ANY" | "ITEM";

export type SubtitleProfileItem = {
  language: SubtitleLanguagePreference;
  audioCondition: SubtitleAudioCondition;
};

export type SubtitleLanguageProfile = {
  id: string;
  name: string;
  isDefault: boolean;
  items: SubtitleProfileItem[];
  cutoff: SubtitleProfileCutoff;
  cutoffPosition: number | null;
};

/** A library that names a profile. A library with none uses the default. */
export type LibrarySubtitleLanguageProfile = {
  libraryId: string;
  profileId: string;
  profileName: string;
};

/** The most subtitle language profiles one page holds; the server's own
 *  maximum. */
export const SUBTITLE_PROFILE_PAGE_SIZE = 200;

export type SubtitleSettings = {
  enabled: boolean;
  languages: SubtitleLanguagePreference[];
  autoDownloadOnImport: boolean;
  minimumScoreSeries: number;
  minimumScoreMovie: number;
  searchIntervalHours: number;
  includeAiTranslated: boolean;
  includeMachineTranslated: boolean;
  countEmbeddedImageSubtitles: boolean;
  upgradeEnabled: boolean;
  upgradeWindowDays: number;
  cleanDownloadedSubtitles: boolean;
  ocrEnabled: boolean;
  /** Local time of day the nightly OCR run starts, as HH:MM. */
  ocrBacklogTime: string;
  /** How many hours the nightly OCR run may take, 1 to 24. */
  ocrBacklogHours: number;
  syncEnabled: boolean;
  syncThresholdSeries: number;
  syncThresholdMovie: number;
  syncMaxOffsetSeconds: number;
};

export const MOVIE_AVAILABILITY_VALUES = [
  "announced",
  "in_cinemas",
  "released",
] as const;

export type MovieAvailabilityValue = (typeof MOVIE_AVAILABILITY_VALUES)[number];

export function isMovieAvailabilityValue(
  value: string | null | undefined,
): value is MovieAvailabilityValue {
  return MOVIE_AVAILABILITY_VALUES.some((candidate) => candidate === value);
}

/** The Movie facet's availability gate settings, from `mediaSettings(scope: MOVIE)`. */
export type MovieAvailabilitySettings = {
  scope?: string;
  defaultMovieAvailability: string | null;
  movieReleaseMarket: string | null;
  movieAvailabilityDelayDays: number | null;
};

export type AcquisitionWalkIntensity = "QUIET" | "NORMAL" | "EAGER";

export type AcquisitionSettings = {
  enabled: boolean;
  pollIntervalSeconds: number;
  walkIntervalSeconds: number;
  walkIntensity: AcquisitionWalkIntensity;
  syncIntervalSeconds: number;
  batchSize: number;
};

export type GeneralSettings = {
  apiExplorerEnabled: boolean;
  experimentalFeaturesEnabled: boolean;
  personalizedDiscoveryEnabled: boolean;
  /** ISO 3166-1 alpha-2 code of the country discovery is read for. */
  discoveryCountry: string;
  srrdbFilenameRecoveryEnabled: boolean;
  thediscdbLookupEnabled: boolean;
  keepHistoryForever: boolean;
  historyRetentionDays: number;
  imageCacheMaxSizeMb: number;
  effectiveImageCacheMaxSizeBytes: number;
  effectiveImageCacheMaxSizeMb: number;
  imageCacheMaxSizeEnvOverrideActive: boolean;
  pluginHttpCaBundlePem: string;
  pluginHttpTrustedCertificates: TrustedCertificateEntry[];
  /** Facets turned off for every user; they run no background work. */
  disabledFacets: Facet[];
  /** Whether each user may opt in to adult titles at all. */
  adultContentAllowed: boolean;
  /**
   * Whether Scryer announces itself on the local network, for the transcode
   * app to find. Has no effect while transcoding is off.
   */
  localNetworkAnnounceEnabled: boolean;
  /**
   * Subsystems hidden in the web app for every user. For all but transcoding
   * that is display only; while transcoding is off, new workers cannot pair
   * and Scryer does not announce itself on the local network.
   */
  hiddenSubsystems: Subsystem[];
  /**
   * Instance-wide metadata language (ISO 639-3). Read-only here; it changes
   * through `rehydrateAllMetadata`.
   */
  metadataLanguage: string;
};

export type GeneralSettingsUpdate = Partial<
  Pick<
    GeneralSettings,
    | "disabledFacets"
    | "adultContentAllowed"
    | "localNetworkAnnounceEnabled"
    | "hiddenSubsystems"
    | "apiExplorerEnabled"
    | "experimentalFeaturesEnabled"
    | "personalizedDiscoveryEnabled"
    | "discoveryCountry"
    | "srrdbFilenameRecoveryEnabled"
    | "thediscdbLookupEnabled"
    | "keepHistoryForever"
    | "historyRetentionDays"
    | "imageCacheMaxSizeMb"
    | "pluginHttpCaBundlePem"
  >
>;

/**
 * Instance-wide feature switches, readable by any signed-in user.
 *
 * These come from the actor-only `instanceFeatures` query rather than
 * `generalSettings`, which is limited to system-settings administrators.
 */
export type InstanceFeatures = {
  apiExplorerEnabled: boolean;
  experimentalFeaturesEnabled: boolean;
  personalizedDiscoveryEnabled: boolean;
  /**
   * The server's host turned transcoding off with
   * `SCRYER_DISABLE_TRANSCODING`. Nothing in the app can turn it back on.
   */
  transcodingDisabledByEnvironment: boolean;
  /** Facets an administrator turned off for every user of the instance. */
  disabledFacets: Facet[];
  /**
   * Whether an administrator lets users opt in to adult titles. While false,
   * a user's saved `discoveryShowAdult` has no effect.
   */
  adultContentAllowed: boolean;
  /** Subsystems an administrator hid in the web app for the instance. */
  hiddenSubsystems: Subsystem[];
  /**
   * Facets the signed-in user can view, request into, add to or manage a
   * library of. Null until read, when every catalog entry is shown.
   */
  viewableFacets: Facet[] | null;
};

export type UiDateTimeFormat = "LOCALE" | "ISO24H";

/**
 * How thoroughly a copied file is proven before its source may be touched.
 *
 * The preference governs download-client import copies and location
 * operations (library moves, root changes, consolidations) alike.
 */
export type VerificationDepth = "FULL" | "QUICK";

export type UiDeviceClass = "DESKTOP" | "MOBILE";

export type UiCatalogViewMode = "COMPACT" | "POSTER_TABLE" | "POSTER" | "GRAPH";

export type UiTableColumnSetting = {
  deviceClass: UiDeviceClass;
  facet: string;
  tableViewMode: string;
  columnId: string;
  columnOrder: number;
  visible: boolean;
};

export type UiPalette =
  | "CLASSIC"
  | "SCRYER_DEFAULT"
  | "SLATE"
  | "OCEAN"
  | "FOREST"
  | "PLUM"
  | "EMBER"
  | "GRAPHITE"
  | "PAPYRUS"
  | "TERMINAL"
  | "ARCTIC"
  | "HIGH_CONTRAST"
  | "DUNE"
  | "SEQUOIA"
  | "DUSK"
  | "LAGOON"
  | "PSYCHOSIS"
  | "NEON"
  | "REACTOR"
  | "ACID"
  | "SYNTHWAVE";

/** Shape and material of the interface, apart from its colours. */
export type UiStyle = "STANDARD" | "SQUARE" | "GLASS";

/** Facet spelling of the UI settings API (`UiSettingsFacetValue`). */
export type UiSettingsFacet = "MOVIES" | "SERIES" | "ANIME";

export type UiSettings = {
  palette: UiPalette;
  style: UiStyle;
  theme: "LIGHT" | "DARK" | "SYSTEM";
  dateTimeFormat: UiDateTimeFormat;
  highlightColor: string | null;
  secondaryColor: string | null;
  highContrastMode: boolean;
  reduceMotion: boolean;
  hideSponsorButton: boolean;
  /** Whether discovery section grids leave out titles already in a library. */
  discoveryGridHideOwned: boolean;
  /** Whether discovery section grids leave out titles with a pending request. */
  discoveryGridHideRequested: boolean;
  /** Whether personal suggestions leave out what the viewer watched. */
  discoveryHideWatched: boolean;
  /** Whether discovery suggests titles known to be adult. */
  discoveryShowAdult: boolean;
  density: "COMPACT" | "COMFORTABLE";
  sidebarMode: "EXPANDED" | "COLLAPSED";
  defaultLandingView:
    | "MOVIES"
    | "SERIES"
    | "ANIME"
    | "ACTIVITY"
    | "CALENDAR"
    | "WANTED"
    | "HISTORY"
    | "SETTINGS"
    | "SYSTEM";
  /**
   * Facets hidden from navigation, discovery and pickers. Never every facet.
   * Read it through `useFacets()`, not directly.
   */
  hiddenFacets: UiSettingsFacet[];
  /**
   * Where a catalog has no default saved filter, whether it reopens with the
   * filters and sort last used. False opens it unfiltered in the default sort.
   */
  restoreLastCatalogFilters: boolean;
  /** Interface language saved on the profile; null follows the browser. */
  language: string | null;
  tableColumns: UiTableColumnSetting[];
  catalogViews: UiCatalogViewSetting[];
  /**
   * Dashboard grid layouts saved per breakpoint. A breakpoint with no entry
   * shows the default layout.
   */
  dashboardLayouts: UiDashboardLayout[];
  /** Guided tours already finished or skipped; a tour with no entry has not been shown. */
  tours: UiTourProgress[];
};

/** How a guided tour was left. Either way it is not offered again. */
export type UiTourOutcome = "COMPLETED" | "SKIPPED";

export type UiTourProgress = {
  tourId: string;
  outcome: UiTourOutcome;
};

export type RecordMyUiToursInput = {
  tourIds: string[];
  outcome: UiTourOutcome;
};

/** Dashboard grid breakpoints, keyed on the viewport width as the old media queries were. */
export type UiDashboardBreakpoint = "XS" | "SM" | "MD" | "LG";

/** One panel's place on the dashboard grid, in grid units. */
export type UiDashboardLayoutItem = {
  panelId: string;
  x: number;
  y: number;
  w: number;
  h: number;
  /** The panel's own settings, a JSON object, or null when it has none. */
  settings?: Record<string, unknown> | null;
};

export type UiDashboardLayout = {
  breakpoint: UiDashboardBreakpoint;
  /** Column count the items were laid out against. */
  columns: number;
  items: UiDashboardLayoutItem[];
};

/** Replaces the saved layout for one breakpoint, leaving the others alone. */
export type SetMyDashboardLayoutInput = UiDashboardLayout;

/** The order a catalog is listed in; the key is a title sort the web offers. */
export type UiCatalogSort = {
  key: string;
  direction: "ASC" | "DESC";
};

export type UiCatalogViewSetting = {
  deviceClass: UiDeviceClass;
  facet: string;
  viewMode: UiCatalogViewMode;
  /** Null when no sort was saved. */
  sort: UiCatalogSort | null;
};

/**
 * The whole-settings save. Language and table columns are omitted unless a
 * caller changes them, so a save from one tab or device cannot overwrite what
 * another saved meanwhile.
 */
export type SetMyUiSettingsInput = Omit<
  UiSettings,
  | "language"
  | "tableColumns"
  | "catalogViews"
  | "dashboardLayouts"
  | "tours"
  | "discoveryGridHideOwned"
  | "discoveryGridHideRequested"
  | "discoveryHideWatched"
  | "discoveryShowAdult"
  | "hiddenFacets"
  | "restoreLastCatalogFilters"
> & {
  language?: string;
  /** Omitted keeps the saved value. */
  hiddenFacets?: UiSettingsFacet[];
  /** Omitted keeps the saved value. */
  restoreLastCatalogFilters?: boolean;
  /** Omitted keeps the saved value. */
  discoveryGridHideOwned?: boolean;
  /** Omitted keeps the saved value. */
  discoveryGridHideRequested?: boolean;
  /** Omitted keeps the saved value. */
  discoveryHideWatched?: boolean;
  /** Omitted keeps the saved value. */
  discoveryShowAdult?: boolean;
};

export type SetMyCatalogViewInput = {
  deviceClass: UiDeviceClass;
  facet: string;
  viewMode?: UiCatalogViewMode;
  columns?: {
    tableViewMode: string;
    columnId: string;
    columnOrder: number;
    visible: boolean;
  }[];
  /** Omitted keeps the saved sort. A sort alone updates a saved layout. */
  sort?: UiCatalogSort;
};

export type TrustedCertificateEntry = {
  fingerprintSha256: string;
  pem: string;
};

export type SecuritySettings = {
  sessionDurationDays: number;
  formLoginEnabled: boolean;
  passwordMinLength: number;
  skipLoginForLocalIps: boolean;
  apiKeysRestrictToSystemSettingsUsers: boolean;
  mcpEnabled: boolean;
  /** The value SCRYER_MCP_ENABLED forces; null when unset. */
  mcpEnabledEnvOverride: boolean | null;
  mfaRequireConfigStepUp: boolean;
  mfaRequirePasswordLogin: boolean;
  mfaRequireJellyfinLogin: boolean;
  mfaRequireEmbyLogin: boolean;
  /** Host names a request trusted only by its network address may use; empty turns the check off. */
  localTrustAllowedHosts: string[];
  /** Local trust follows the trusted proxy list instead of any local peer. */
  restrictLocalTrustToTrustedProxies: boolean;
  effectiveFormLoginEnabled: boolean;
  envOverrideActive: boolean;
  envOverrideDescription: string | null;
};

export type ExternalAccountProvider = "PLEX" | "JELLYFIN" | "EMBY";
export type ExternalAccountStatus = "PENDING_CLAIM" | "ACTIVE" | "DISABLED";
export type MediaServerProvider = "JELLYFIN" | "PLEX" | "EMBY";

export type MediaServerPathMapping = {
  sourcePath: string;
  destinationPath: string;
};

export type MediaServerDefaultLibraryGrant = {
  libraryId: string;
  permissions: string[];
};

export type MediaServerConnection = {
  id: string;
  provider: MediaServerProvider;
  displayName: string;
  baseUrl: string;
  externalUrl: string | null;
  enabled: boolean;
  loginEnabled: boolean;
  linkingEnabled: boolean;
  autoAddEnabled: boolean;
  defaultAppPermissions: string[];
  defaultLibraryGrants: MediaServerDefaultLibraryGrant[];
  machineIdPresent: boolean;
  apiKeyPresent: boolean;
  embyServerIdPresent: boolean;
  embyConnectEnabled: boolean;
  /** Native API address of a Silo server behind a Jellyfin connection. */
  siloApiUrl: string | null;
  /** The server answered as Silo there when the connection was last saved or tested. */
  siloDetected: boolean;
  pathMappings: MediaServerPathMapping[];
  createdAt: string;
  updatedAt: string;
  /** Selected by the connection list only; null until the first sweep. */
  watchSignalSync?: MediaServerWatchSignalSync | null;
};

/** Watch-history sweep state of one media-server connection. */
export type MediaServerWatchSignalSync = {
  lastStartedAt: string | null;
  lastCleanSweepAt: string | null;
  /** Sentence for people; explain the condition from `lastErrorCode`. */
  lastError: string | null;
  /** Stable `WATCH_SYNC_*` code; null on sweeps recorded before codes. */
  lastErrorCode: string | null;
  /** A clean sweep is on record but no longer counts for lifecycle rules. */
  cleanSweepStale: boolean;
  participantCount: number;
  signalCount: number;
};

export type PlexServerDiscovery = {
  id: string;
  name: string;
};

export type EmbyConnectAddressStatus =
  "REACHABLE" | "UNREACHABLE" | "INVALID_URL" | "SERVER_ID_MISMATCH";
export type EmbyConnectServer = {
  serverId: string;
  name: string;
  userType: "LINKED_USER" | "GUEST" | "UNKNOWN";
  localAddress: string | null;
  remoteAddress: string | null;
  localApiBaseUrl: string | null;
  remoteApiBaseUrl: string | null;
  localStatus: EmbyConnectAddressStatus;
  remoteStatus: EmbyConnectAddressStatus;
  suggestedBaseUrl: string | null;
};

export type MediaServerUserGroupStatus =
  "READY" | "MISSING_CREDENTIALS" | "ERROR";

export type MediaServerUser = {
  id: string;
  username: string;
  displayName: string | null;
  avatarUrl: string | null;
};

export type MediaServerUserGroup = {
  connectionId: string;
  connectionName: string;
  provider: ExternalAccountProvider;
  status: MediaServerUserGroupStatus;
  errorMessage: string | null;
  users: MediaServerUser[];
};

export type MediaServerConnectionDraft = {
  provider: MediaServerProvider;
  displayName: string;
  baseUrl: string;
  externalUrl: string;
  enabled: boolean;
  loginEnabled: boolean;
  linkingEnabled: boolean;
  autoAddEnabled: boolean;
  defaultAppPermissions: string[];
  defaultLibraryGrants: MediaServerDefaultLibraryGrant[];
  machineIdPresent: boolean;
  plexServerId: string;
  apiKey: string;
  clearApiKey: boolean;
  jellyfinCredentialMode: "apiKey" | "adminLogin";
  embyConnectionMode: "LOCAL" | "CONNECT";
  embyLocalSetupMethod: "API_KEY" | "ADMIN_CREDENTIALS";
  embyConnectEnabled: boolean;
  embyConnectUsernameOrEmail: string;
  embyConnectPassword: string;
  embyConnectServerId: string;
  embyDiscoveredServers: EmbyConnectServer[];
  adminUsername: string;
  adminPassword: string;
  /** Silo's native API address, for a Jellyfin connection served by Silo. */
  siloApiUrl: string;
  pathMappingsText: string;
};

export type ExternalAuthRuntimeConnection = {
  id: string;
  provider: ExternalAccountProvider;
  displayName: string;
  loginEnabled: boolean;
  linkingEnabled: boolean;
  embyConnectEnabled: boolean;
};

/** One account a media-server connection's server knows, as the link form lists it. */
export type MediaServerConnectionAccount = {
  id: string;
  username: string;
  linked: boolean;
};

export type ExternalAuthRuntimeSettings = {
  loginProviders: ExternalAccountProvider[];
  linkingProviders: ExternalAccountProvider[];
  connections: ExternalAuthRuntimeConnection[];
};

export type LinkedAccount = {
  id: string;
  userId: string;
  /** `OIDC` is the single sign-on provider; `connectionId` is its id. */
  provider: ExternalAccountProvider | "OIDC";
  connectionId: string;
  externalUserId: string | null;
  username: string;
  displayName: string | null;
  avatarUrl: string | null;
  status: ExternalAccountStatus;
  verifiedAt: string | null;
  lastLoginAt: string | null;
  createdAt: string;
  updatedAt: string;
};

export type AutoBackupSettings = {
  enabled: boolean;
  dailyTimeLocal: string;
  autoBackupKeyPresent: boolean;
  autoBackupDisabledMissingKeyNotice: boolean;
  nextRunAt: string | null;
};

export type BackupSettings = {
  customBackupPath: string | null;
  defaultBackupPath: string;
  effectiveBackupPath: string;
};

export type PluginAutoUpdateSettings = {
  enabled: boolean;
};

export type AuthRuntimeState = {
  initialAuthenticationStage?:
    "choice" | "password_replacement" | "complete" | null;
  initialAuthenticationCodeRequired?: boolean;
  /** Whether setup may choose who can reach Scryer. */
  bindEditable?: boolean;
  bindPinnedBy?: BindPin | null;
  passwordMinLength?: number;
  effectiveFormLoginEnabled: boolean;
  skipLoginForLocalIps: boolean;
  /** This is the screen of the app that runs the instance; it never signs in. */
  deviceSession?: boolean;
  /** An app runs this instance; other devices pair with a code instead of signing in. */
  pairsDevices?: boolean;
  passkeyEnabled: boolean;
  defaultPersistSession: boolean;
  envOverrideActive: boolean;
  mfaRequirePasswordLogin: boolean;
  mfaRequireConfigStepUp: boolean;
  mfaRequireJellyfinLogin: boolean;
};

export type PasskeySummary = {
  id: string;
  friendlyName: string | null;
  createdAt: string;
  lastUsedAt: string | null;
};

export type OAuthConnectedApp = {
  grantId: string;
  clientId: string;
  clientName: string;
  authorizedAt: string;
  lastUsedAt: string | null;
};

export type ApiKeySummary = {
  id: string;
  label: string;
  actor: string;
  expiresAt: string | null;
  revokedAt: string | null;
  lastUsedAt: string | null;
  createdAt: string;
  provisioningSource: "user" | "environment";
  /** FULL keys carry their owner's access; LIMITED keys only their own. */
  accessKind: "FULL" | "LIMITED";
  mcpAccess: boolean;
  appPermissions: string[];
  allLibrariesPermissions: string[];
  libraryPermissions: { libraryId: string; permissions: string[] }[];
};

export type TotpStatus = {
  enabled: boolean;
  createdAt: string | null;
  lastUsedAt: string | null;
  recoveryCodesRemaining: number;
};

export type TotpEnrollmentStart = {
  challengeId: string;
  otpauthUrl: string;
  secretBase32: string;
  expiresAt: string;
};

export type TotpEnrollmentComplete = {
  status: TotpStatus;
  recoveryCodes: string[];
};

export type ImportMode = "HARDLINK_OR_COPY" | "MOVE";

/** What deleting a media file does to the monitoring of what it held. */
export const AFTER_FILE_DELETE_VALUES = [
  "STOP_MONITORING",
  "KEEP_MONITORING",
] as const;
export type AfterFileDelete = (typeof AFTER_FILE_DELETE_VALUES)[number];
export const AFTER_FILE_DELETE_LABEL_KEYS = {
  STOP_MONITORING: "settings.afterFileDeleteStopMonitoring",
  KEEP_MONITORING: "settings.afterFileDeleteKeepMonitoring",
} as const satisfies Record<AfterFileDelete, string>;

export function isAfterFileDelete(value: string): value is AfterFileDelete {
  return AFTER_FILE_DELETE_VALUES.some((candidate) => candidate === value);
}

export type AudioLanguagePreferences = {
  preferredAudioLanguages: string[];
  optionalAudioLanguages: string[];
  optionalAudioLanguagesKeepSearching: boolean;
};

export type MediaSettings = {
  scope: "MOVIE" | "SERIES" | "ANIME";
  libraryPath: string;
  rootFolders: { path: string; isDefault: boolean }[];
  requiredAudioLanguages: string[];
  preferredAudioLanguages: string[];
  optionalAudioLanguages: string[];
  optionalAudioLanguagesKeepSearching: boolean;
  useSeasonFolders: boolean;
  folderTemplate: string;
  seasonFolderTemplate: string | null;
  specialsFolderTemplate: string | null;
  renameEnabled: boolean;
  renameTemplate: string;
  renameCollisionPolicy: string;
  renameMissingMetadataPolicy: string;
  fillerPolicy: string | null;
  recapPolicy: string | null;
  monitorSpecials: boolean | null;
  interSeasonMovies: boolean | null;
  monitorFillerMovies: boolean | null;
  nfoWriteOnImport: boolean;
  plexmatchWriteOnImport: boolean | null;
  importMode: ImportMode;
  afterFileDelete: AfterFileDelete;
  setPermissionsLinux: boolean;
  fileChmod: string | null;
  folderChmod: string | null;
  chownGroup: string | null;
};

export type LibraryPaths = {
  moviePath: string;
  seriesPath: string;
  animePath: string;
};

export type ServiceSettings = {
  tlsCertPath: string;
  tlsKeyPath: string;
  trustedProxyIps: string[];
  trustedProxyOverride: string[] | null;
  trustedProxySource: "settings" | "environment";
  publicUrl: string | null;
  publicUrlSource: ConfigValueSource;
  publicUrlSaved: string | null;
  publicUrlError: string | null;
  publicUrlErrorCode: PublicUrlErrorCode | null;
  publicUrlEditable: boolean;
  basePath: string;
  basePathSource: ConfigValueSource;
  bindAddress: string;
  bindSource: ConfigValueSource;
  bindSavedHost: string | null;
  bindEditable: boolean;
  bindPinnedBy: BindPin | null;
  bindPending: string;
  bindRestartRequired: boolean;
  bindFallbackCode: string | null;
  bindFallbackAddress: string | null;
  bindFallbackReason: string | null;
  passkeyRpId: string | null;
  passkeyRpOrigin: string | null;
  passkeyRpSource: PasskeyRelyingPartySource;
  passkeyUserCount: number | null;
  passkeyOnlyUserCount: number | null;
};

export type ConfigValueSource = "ENVIRONMENT" | "SETTINGS" | "DEFAULT";

export type BindPin = "ENVIRONMENT" | "CONTAINER";

export type PasskeyRelyingPartySource = "ENVIRONMENT" | "PUBLIC_URL" | "NONE";

export type PublicUrlErrorCode =
  | "INVALID_URL"
  | "WILDCARD_HOST"
  | "CREDENTIALS"
  | "QUERY_OR_FRAGMENT"
  | "PATH_NOT_ALLOWED"
  | "PATH_MISMATCH"
  | "ENVIRONMENT_LOCKED"
  | "SAVE_AND_RESET"
  | "PASSKEY_ACKNOWLEDGEMENT_REQUIRED";

export type PasskeyImpact = "UNAFFECTED" | "UNCHANGED" | "CHANGED" | "DISABLED";

export type PublicUrlChangePreview = {
  normalizedPublicUrl: string | null;
  error: string | null;
  errorCode: PublicUrlErrorCode | null;
  passkeyImpact: PasskeyImpact;
  currentPasskeyRpId: string | null;
  nextPasskeyRpId: string | null;
  passkeyUserCount: number | null;
  passkeyOnlyUserCount: number | null;
  acknowledgementRequired: boolean;
};

/** Where a saved filter applies. */
export type SavedFilterScope =
  | "MOVIES"
  | "SERIES"
  | "ANIME"
  | "DISCOVER"
  | "WANTED"
  | "CALENDAR"
  | "HISTORY"
  | "MOVIE_FILES"
  | "SERIES_FILES"
  | "ANIME_FILES";

/** A named filter kept on the user's profile, private to them. */
export type SavedFilterRecord = {
  id: string;
  scope: SavedFilterScope;
  name: string;
  /** The filter as the web saved it; every page reads it. */
  conditions: unknown;
  /** The sort and layout saved with it, or null to keep the catalog's. */
  view: unknown;
  /** The pages that open with this filter. */
  defaultFor: SavedFilterScope[];
};

export type OidcGroupMapping = {
  providerGroup: string;
  groupId: string;
};

/** The single sign-on provider as settings show it; never the secret. */
export type OidcProvider = {
  id: string;
  displayName: string;
  enabled: boolean;
  issuer: string;
  clientId: string;
  clientSecretSet: boolean;
  groupsClaim: string;
  requiredGroup: string | null;
  addNewUsers: boolean;
  caCertificatePem: string | null;
  requireSecondFactor: boolean;
  callbackUrl: string;
  startingGroupIds: string[];
  mappings: OidcGroupMapping[];
};

export type OidcSettings = {
  callbackUrl: string | null;
  provider: OidcProvider | null;
};

export type OidcProviderTest = {
  ok: boolean;
  failedStep: string | null;
  reason: string | null;
  message: string | null;
};
