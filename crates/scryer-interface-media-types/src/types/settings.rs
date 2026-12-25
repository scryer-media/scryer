use super::{
    AfterFileDeleteValue, ContentScopeValue, DelayProfilePreferredProtocolValue, FillerPolicyValue,
    ImportModeValue, Long, MediaFacetValue, QualityDecisionGateValue, RecapPolicyValue,
    RenameCollisionPolicyValue, RenameMissingMetadataPolicyValue, RootFolderPayload,
    ScoringPersonaValue, SortDirectionValue, SubsystemValue, VerificationDepthValue,
};
use async_graphql::{Enum, ID, InputObject, Json, MaybeUndefined, SimpleObject};
use chrono::{DateTime, Utc};

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Whether a wanted subtitle language takes hearing-impaired subtitles.
pub enum SubtitleHearingImpairedModeValue {
    /// Only subtitles that are not hearing-impaired.
    Exclude,
    /// Either kind; a normal subtitle is preferred and a hearing-impaired one
    /// is taken when nothing else is found.
    Accept,
    /// Only hearing-impaired subtitles.
    Require,
}

impl From<scryer_application::subtitles::wanted::SubtitleHearingImpaired>
    for SubtitleHearingImpairedModeValue
{
    fn from(mode: scryer_application::subtitles::wanted::SubtitleHearingImpaired) -> Self {
        use scryer_application::subtitles::wanted::SubtitleHearingImpaired as Mode;
        match mode {
            Mode::Exclude => Self::Exclude,
            Mode::Accept => Self::Accept,
            Mode::Require => Self::Require,
        }
    }
}

impl From<SubtitleHearingImpairedModeValue>
    for scryer_application::subtitles::wanted::SubtitleHearingImpaired
{
    fn from(mode: SubtitleHearingImpairedModeValue) -> Self {
        match mode {
            SubtitleHearingImpairedModeValue::Exclude => Self::Exclude,
            SubtitleHearingImpairedModeValue::Accept => Self::Accept,
            SubtitleHearingImpairedModeValue::Require => Self::Require,
        }
    }
}

#[derive(SimpleObject, Clone)]
/// Subtitle language preference with hearing-impaired and forced flags.
pub struct SubtitleLanguagePreferencePayload {
    /// Language code.
    pub code: String,
    /// Whether only hearing-impaired subtitles are wanted (the REQUIRE mode).
    /// `hearingImpairedMode` also tells EXCLUDE from ACCEPT.
    pub hearing_impaired: bool,
    /// Whether hearing-impaired subtitles are excluded, accepted or required.
    pub hearing_impaired_mode: SubtitleHearingImpairedModeValue,
    /// Whether forced subtitles are preferred.
    pub forced: bool,
}

impl From<scryer_application::subtitles::wanted::SubtitleLanguagePref>
    for SubtitleLanguagePreferencePayload
{
    fn from(language: scryer_application::subtitles::wanted::SubtitleLanguagePref) -> Self {
        Self {
            code: language.code,
            hearing_impaired: language.hearing_impaired
                == scryer_application::subtitles::wanted::SubtitleHearingImpaired::Require,
            hearing_impaired_mode: language.hearing_impaired.into(),
            forced: language.forced,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where a file missing a subtitle stands with the automatic search.
pub enum SubtitleMissingStateValue {
    /// The next automatic search looks for it.
    SearchDue,
    /// The last searches found nothing; the automatic search waits until
    /// `nextSearchAt`. A search an operator starts does not wait.
    NothingFound,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where a file missing a subtitle stands with image subtitle OCR.
pub enum SubtitleOcrStateValue {
    /// The file just arrived; OCR makes its subtitles now.
    Immediate,
    /// The nightly OCR run makes its subtitles.
    Backlog,
    /// OCR could not make its subtitles; providers are searched instead.
    Failed,
}

impl From<scryer_application::subtitles::missing::SubtitleOcrState> for SubtitleOcrStateValue {
    fn from(state: scryer_application::subtitles::missing::SubtitleOcrState) -> Self {
        use scryer_application::subtitles::missing::SubtitleOcrState;
        match state {
            SubtitleOcrState::Immediate => Self::Immediate,
            SubtitleOcrState::Backlog => Self::Backlog,
            SubtitleOcrState::Failed => Self::Failed,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Default)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Which files missing a subtitle a list keeps by their image subtitle OCR
/// state.
pub enum SubtitleMissingOcrFilterValue {
    /// Every file.
    #[default]
    Any,
    /// Files OCR makes subtitles for now.
    Immediate,
    /// Files waiting for the nightly OCR run.
    Backlog,
    /// Files OCR could not make subtitles for.
    Failed,
    /// Files OCR does not serve.
    None,
}

impl SubtitleMissingOcrFilterValue {
    pub fn into_application(
        self,
    ) -> scryer_application::subtitles::missing::SubtitleMissingOcrFilter {
        use scryer_application::subtitles::missing::{SubtitleMissingOcrFilter, SubtitleOcrState};
        match self {
            Self::Any => SubtitleMissingOcrFilter::Any,
            Self::Immediate => SubtitleMissingOcrFilter::State(SubtitleOcrState::Immediate),
            Self::Backlog => SubtitleMissingOcrFilter::State(SubtitleOcrState::Backlog),
            Self::Failed => SubtitleMissingOcrFilter::State(SubtitleOcrState::Failed),
            Self::None => SubtitleMissingOcrFilter::None,
        }
    }
}

#[derive(SimpleObject, Clone)]
/// A monitored media file that misses a wanted subtitle language.
pub struct SubtitleMissingFilePayload {
    /// The media file.
    pub media_file_id: ID,
    /// The file's title.
    pub title_id: ID,
    /// The title's name.
    pub title_name: String,
    /// The title's library.
    pub library_id: ID,
    /// The title's facet.
    pub facet: MediaFacetValue,
    /// The file's name, without its folder.
    pub file_name: String,
    /// The wanted languages the file misses, in profile order.
    pub missing: Vec<SubtitleLanguagePreferencePayload>,
    /// Where the file stands with the automatic search.
    pub state: SubtitleMissingStateValue,
    /// When the automatic search next looks for the file, while it waits.
    pub next_search_at: Option<DateTime<Utc>>,
    /// Where the file stands with image subtitle OCR; null when OCR does not
    /// serve it.
    pub ocr_state: Option<SubtitleOcrStateValue>,
    /// Why OCR failed, as a stable reason code, when it did.
    pub ocr_failure_reason: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// A page of the files missing a subtitle.
pub struct SubtitleMissingFilesPayload {
    /// The files of this page, by library, title and file.
    pub items: Vec<SubtitleMissingFilePayload>,
    /// The cursor of the next page; null on the last page.
    pub next_cursor: Option<String>,
    /// How many files match, counted only when selected.
    pub total_count: Option<i64>,
}

#[derive(SimpleObject, Clone)]
/// Effective subtitle search, download, and synchronization settings.
pub struct SubtitleSettingsPayload {
    /// Whether subtitle processing is enabled.
    pub enabled: bool,
    /// Ordered subtitle language preferences.
    pub languages: Vec<SubtitleLanguagePreferencePayload>,
    /// Whether subtitles are downloaded automatically after import.
    pub auto_download_on_import: bool,
    /// Minimum subtitle score for series, on the provider score scale.
    pub minimum_score_series: i32,
    /// Minimum subtitle score for movies, on the provider score scale.
    pub minimum_score_movie: i32,
    /// Search interval in hours.
    pub search_interval_hours: i32,
    /// Whether AI-translated subtitles are eligible.
    pub include_ai_translated: bool,
    /// Whether machine-translated subtitles are eligible.
    pub include_machine_translated: bool,
    /// Whether subtitle synchronization is enabled.
    pub sync_enabled: bool,
    /// Synchronization threshold for series, on the provider score scale.
    pub sync_threshold_series: i32,
    /// Synchronization threshold for movies, on the provider score scale.
    pub sync_threshold_movie: i32,
    /// Maximum subtitle offset correction in seconds.
    pub sync_max_offset_seconds: i32,
    /// Whether image-based embedded tracks (PGS, VobSub) satisfy a wanted
    /// language. Commentary tracks never do.
    pub count_embedded_image_subtitles: bool,
    /// Whether a subtitle Scryer chose below a full match is searched again,
    /// every 12 hours, and replaced by a clearly better one.
    pub upgrade_enabled: bool,
    /// Days after its download during which such a subtitle is searched
    /// again, 1 to 30.
    pub upgrade_window_days: i32,
    /// Whether downloaded and uploaded text subtitles go through an
    /// installed plugin's cleanup rules before they are written. Off by
    /// default.
    pub clean_downloaded_subtitles: bool,
    /// Whether text subtitles are made from image subtitles (PGS, VobSub)
    /// without an operator asking. Off by default; while off, generation is
    /// refused.
    pub ocr_enabled: bool,
    /// Local 24-hour `HH:MM` time the nightly OCR run starts.
    pub ocr_backlog_time: String,
    /// Hours the nightly OCR run may work, 1 to 24.
    pub ocr_backlog_hours: i32,
}

#[derive(SimpleObject, Clone)]
/// Recycle-bin settings and the bin locations they resolve to.
pub struct RecycleBinSettingsPayload {
    /// Whether deleted media is moved to the recycle bin.
    pub enabled: bool,
    /// Custom recycle-bin directory; null means `.scryer-recycle` under each library root.
    pub path: Option<String>,
    /// Days a recycled item is kept before it is purged.
    pub retention_days: i32,
    /// Whether, and below how much free space, the oldest recycled items are purged before their retention ends.
    pub free_space: RecycleBinFreeSpaceClearingPayload,
    /// Directories deleted media is currently moved to, one per distinct bin.
    pub effective_paths: Vec<String>,
    /// Why the configured bin is never purged, when the path is invalid for the current library roots.
    pub validation_error: Option<String>,
    /// On the result of a save that changed the location: what happened to entries found in the previous location. Null when nothing was there to move.
    pub relocation: Option<RecycleBinRelocationPayload>,
}

#[derive(SimpleObject, Clone)]
/// Entries moved from the previous recycle-bin location after a location change.
pub struct RecycleBinRelocationPayload {
    /// Entries now in the new location.
    pub moved_count: i32,
    /// Entries that were not moved, or not fully cleaned up, with the reason. An entry that did not move stays in the previous location.
    pub failures: Vec<RecycleBinRelocationFailurePayload>,
}

#[derive(SimpleObject, Clone)]
/// One recycle-bin entry a location change could not move.
pub struct RecycleBinRelocationFailurePayload {
    /// Entry directory name; empty when the previous location itself could not be read.
    pub entry_id: String,
    /// Where the entry is now.
    pub from_path: String,
    /// Why it was not moved.
    pub reason: String,
}

#[derive(SimpleObject, Clone)]
/// Verification depth applied to download-client completed-download copies
/// and to location operations (library moves, root changes, consolidations).
pub struct VerificationSettingsPayload {
    /// Depth applied when proving a copied file before its source is touched.
    pub depth: VerificationDepthValue,
}

#[derive(SimpleObject, Clone)]
/// Automatic official-plugin patch update setting.
pub struct PluginAutoUpdateSettingsPayload {
    /// Whether the scheduled plugin catalog refresh installs official patch updates automatically.
    pub enabled: bool,
}

#[derive(SimpleObject, Clone)]
/// Acquisition worker enablement and polling or convergence limits.
pub struct AcquisitionSettingsPayload {
    /// Whether automatic acquisition is enabled.
    pub enabled: bool,
    /// Deprecated and inert. There is no upgrade cooldown; this always
    /// returns 0 and the value carries no meaning.
    #[graphql(
        deprecation = "Inert: the stored value is no longer read; removed in the next minor."
    )]
    pub upgrade_cooldown_hours: i32,
    /// Deprecated and inert. The same-tier upgrade delta is set per quality
    /// profile through `QualityProfileCriteria.minUpgradeScoreDelta`; this
    /// always returns 0 and the value carries no meaning.
    #[graphql(
        deprecation = "Moved to QualityProfileCriteria.minUpgradeScoreDelta; always returns 0. Removed in the next minor."
    )]
    pub same_tier_min_delta: i32,
    /// Deprecated and inert. Quality tier is compared before score, so no
    /// cross-tier delta is consulted; this always returns 0 and the value
    /// carries no meaning.
    #[graphql(
        deprecation = "Inert: the stored value is no longer read; removed in the next minor."
    )]
    pub cross_tier_min_delta: i32,
    /// Deprecated and inert. There is no upgrade cooldown to bypass; this
    /// always returns 0 and the value carries no meaning.
    #[graphql(
        deprecation = "Inert: the stored value is no longer read; removed in the next minor."
    )]
    pub forced_upgrade_delta_bypass: i32,
    /// How often, in seconds, download clients are checked for failed grabs.
    pub poll_interval_seconds: i32,
    /// How often, in seconds, the catalog is walked for missing and
    /// upgradable media. Changes that wake acquisition still walk at once.
    pub walk_interval_seconds: i32,
    /// How much of the machine the walk may take.
    pub walk_intensity: AcquisitionWalkIntensityValue,
    /// Maximum long-tail scopes processed per cycle.
    pub long_tail_backfill_max_scopes_per_cycle: i32,
    /// Number of days before long-tail scopes are reconverged.
    pub long_tail_reconverge_days: i32,
    /// Whether a torrent Scryer grabbed is failed and its release replaced after `stalledTorrentTimeoutHours` without download progress. Off by default.
    pub stalled_torrent_recovery_enabled: bool,
    /// Hours without download progress before a torrent is failed, from 1 to 720.
    pub stalled_torrent_timeout_hours: i32,
    /// Deprecated: the Movie facet's default availability threshold, now
    /// read from `mediaSettings(scope: MOVIE)`. Removed in the next minor.
    #[graphql(
        deprecation = "Moved to MediaSettings.defaultMovieAvailability on the Movie facet; returns that value. Removed in the next minor."
    )]
    pub default_movie_availability: String,
    /// Deprecated: the Movie facet's release market, now read from
    /// `mediaSettings(scope: MOVIE)`. Removed in the next minor.
    #[graphql(
        deprecation = "Moved to MediaSettings.movieReleaseMarket on the Movie facet; returns that value. Removed in the next minor."
    )]
    pub movie_release_market: String,
    /// Deprecated: the Movie facet's availability delay, now read from
    /// `mediaSettings(scope: MOVIE)`. Removed in the next minor.
    #[graphql(
        deprecation = "Moved to MediaSettings.movieAvailabilityDelayDays on the Movie facet; returns that value. Removed in the next minor."
    )]
    pub movie_availability_delay_days: i32,
}

#[derive(SimpleObject, Clone)]
/// Trusted plugin HTTP certificate identified by SHA-256 fingerprint.
pub struct PluginHttpTrustedCertificatePayload {
    /// Lower-level certificate SHA-256 fingerprint.
    pub fingerprint_sha256: String,
    /// PEM-encoded certificate body.
    pub pem: String,
}

#[derive(SimpleObject, Clone)]
/// General service settings, including effective image-cache limits and trusted certificate data.
pub struct GeneralSettingsPayload {
    /// Whether administrators may use the API explorer.
    pub api_explorer_enabled: bool,
    /// Whether surfaces that are still being finished are shown on this instance.
    pub experimental_features_enabled: bool,
    /// Facets turned off for the whole instance. They are hidden for every user and their background work does not run; their titles and files stay.
    pub disabled_facets: Vec<MediaFacetValue>,
    /// Subsystems hidden in the web app for the whole instance. What is set up keeps running. While TRANSCODING is hidden, no new worker can pair with Scryer and Scryer does not announce itself on the local network.
    pub hidden_subsystems: Vec<SubsystemValue>,
    /// Whether this instance sends its library context to the metadata gateway for personalized discovery.
    pub personalized_discovery_enabled: bool,
    /// Country (ISO 3166-1 alpha-2) that discovery lists and watch availability are read for.
    pub discovery_country: String,
    /// Whether automatic SABnzbd and NZBGet imports may ask srrdb.com to recover obfuscated filenames.
    pub srrdb_filename_recovery_enabled: bool,
    /// Whether automatic imports of Blu-ray disc folders may ask TheDiscDB which title is the film.
    pub thediscdb_lookup_enabled: bool,
    /// Whether adult content is allowed on this instance. Allowing it shows nobody an adult title by itself: each user still opts in for themselves.
    pub adult_content_allowed: bool,
    /// Whether Scryer announces its web address on the local network, so that the desktop transcode app can offer it. It does so only while transcoding is on.
    pub local_network_announce_enabled: bool,
    /// Whether import history is retained indefinitely.
    pub keep_history_forever: bool,
    /// History retention period in days when indefinite retention is false.
    pub history_retention_days: i32,
    /// Configured image-cache maximum in megabytes.
    pub image_cache_max_size_mb: i32,
    /// Effective image-cache maximum in bytes after environment overrides.
    pub effective_image_cache_max_size_bytes: Long,
    /// Effective image-cache maximum in megabytes after environment overrides.
    pub effective_image_cache_max_size_mb: f64,
    /// Whether an environment variable overrides the configured image-cache limit.
    pub image_cache_max_size_env_override_active: bool,
    /// PEM CA bundle used for plugin HTTP requests.
    pub plugin_http_ca_bundle_pem: String,
    /// Additional trusted plugin HTTP certificates.
    pub plugin_http_trusted_certificates: Vec<PluginHttpTrustedCertificatePayload>,
    /// Instance-wide metadata language (ISO 639-3) that discovery and title metadata are fetched in. Change it with `rehydrateAllMetadata`.
    pub metadata_language: String,
}

#[derive(SimpleObject, Clone)]
/// Automatic backup schedule and encryption-key readiness.
pub struct AutoBackupSettingsPayload {
    /// Whether automatic backups are enabled.
    pub enabled: bool,
    /// Daily local-time schedule in the service's configured time format.
    pub daily_time_local: String,
    /// Whether the automatic-backup encryption key is present.
    pub auto_backup_key_present: bool,
    /// Whether automatic backup is disabled because the key is missing.
    pub auto_backup_disabled_missing_key_notice: bool,
    /// Next scheduled run in UTC, or null when no run is scheduled.
    pub next_run_at: Option<DateTime<Utc>>,
}

#[derive(SimpleObject, Clone)]
/// Configured, default, and effective backup paths.
pub struct BackupSettingsPayload {
    /// Custom backup path, or null when the default path is used.
    pub custom_backup_path: Option<String>,
    /// Service default backup path.
    pub default_backup_path: String,
    /// Effective path selected after applying the custom override.
    pub effective_backup_path: String,
}

#[derive(SimpleObject, Clone)]
/// Security settings and effective environment overrides.
pub struct SecuritySettingsPayload {
    /// Whether form-based login is enabled by configuration.
    pub form_login_enabled: bool,
    /// Instance-wide lifetime of new sign-in sessions, in days.
    pub session_duration_days: i32,
    /// Minimum accepted password length.
    pub password_min_length: i32,
    /// Whether local IPs may skip login.
    pub skip_login_for_local_ips: bool,
    /// Whether API keys are restricted to users with system-settings permission.
    pub api_keys_restrict_to_system_settings_users: bool,
    /// The saved MCP switch.
    pub mcp_enabled: bool,
    /// The value SCRYER_MCP_ENABLED forces over the saved switch; null when unset.
    pub mcp_enabled_env_override: Option<bool>,
    /// Whether configuration changes require MFA step-up.
    pub mfa_require_config_step_up: bool,
    /// Whether password login is required alongside MFA.
    pub mfa_require_password_login: bool,
    /// Whether Jellyfin login requires an enrolled authentication factor.
    pub mfa_require_jellyfin_login: bool,
    /// Whether Emby login requires an enrolled authentication factor.
    pub mfa_require_emby_login: bool,
    /// Deprecated alias for `mfaRequireJellyfinLogin`.
    #[graphql(deprecation = "Use mfaRequireJellyfinLogin.")]
    pub totp_require_jellyfin_login: bool,
    /// Deprecated alias for `mfaRequireEmbyLogin`.
    #[graphql(deprecation = "Use mfaRequireEmbyLogin.")]
    pub totp_require_emby_login: bool,
    /// Effective form-login state after environment overrides.
    pub effective_form_login_enabled: bool,
    /// Whether an environment override is active.
    pub env_override_active: bool,
    /// Description of the active override, or null when none is active.
    pub env_override_description: Option<String>,
    /// Host names a request served without a login must use, beside IP
    /// addresses, localhost and the public URL host. Empty when the check is off.
    pub local_trust_allowed_hosts: Vec<String>,
    /// Whether forwarding headers count for local trust only from a listed trusted proxy.
    pub restrict_local_trust_to_trusted_proxies: bool,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How much of the machine the background acquisition walk may take.
pub enum AcquisitionWalkIntensityValue {
    /// About a tenth of the time, one title at a time, one indexer page per
    /// long-tail scope.
    Quiet,
    /// About a fifth of the time, two titles at a time, two pages per
    /// long-tail scope. Walks as quiet once more than 10,000 scopes are
    /// missing or below cutoff.
    Normal,
    /// About half the time, four titles at a time, five pages per long-tail
    /// scope, whatever the backlog.
    Eager,
}

impl From<scryer_application::AcquisitionWalkIntensity> for AcquisitionWalkIntensityValue {
    fn from(value: scryer_application::AcquisitionWalkIntensity) -> Self {
        match value {
            scryer_application::AcquisitionWalkIntensity::Quiet => Self::Quiet,
            scryer_application::AcquisitionWalkIntensity::Normal => Self::Normal,
            scryer_application::AcquisitionWalkIntensity::Eager => Self::Eager,
        }
    }
}

impl From<AcquisitionWalkIntensityValue> for scryer_application::AcquisitionWalkIntensity {
    fn from(value: AcquisitionWalkIntensityValue) -> Self {
        match value {
            AcquisitionWalkIntensityValue::Quiet => Self::Quiet,
            AcquisitionWalkIntensityValue::Normal => Self::Normal,
            AcquisitionWalkIntensityValue::Eager => Self::Eager,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Origin of an OAuth client registration.
#[graphql(name = "OauthClientSourceValue")]
pub enum OAuthClientSourceValue {
    /// Registration managed by Scryer and not editable through settings.
    Managed,
    /// Registration created and maintained by an administrator.
    Custom,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What a registered OAuth client is for. Set at creation and immutable afterwards.
#[graphql(name = "OauthClientKindValue")]
pub enum OAuthClientKindValue {
    /// A generic third-party application an administrator registered by hand.
    Custom,
    /// The Jellyfin Scryer plugin. Only this kind can be granted the `jellyfin-link` scope.
    JellyfinPlugin,
}

#[derive(SimpleObject, Clone)]
/// An OAuth application allowed to receive Scryer authorization codes.
#[graphql(name = "OauthClientRegistrationPayload")]
pub struct OAuthClientRegistrationPayload {
    /// Immutable OAuth client identifier.
    pub client_id: String,
    /// Name shown to users on the authorization screen.
    pub display_name: String,
    /// Exact callback URL allowlist. Managed native clients may use an empty list.
    pub redirect_uris: Vec<String>,
    /// Whether the application can authorize or refresh tokens.
    pub enabled: bool,
    /// Whether the application is managed by Scryer or an administrator.
    pub source: OAuthClientSourceValue,
    /// What the application is for. Immutable after creation.
    pub kind: OAuthClientKindValue,
}

#[derive(SimpleObject, Clone)]
/// Public authorization-screen identity for a validated OAuth request.
#[graphql(name = "OauthAuthorizationClientPayload")]
pub struct OAuthAuthorizationClientPayload {
    /// Requested OAuth client identifier.
    pub client_id: String,
    /// Client name safe to display after callback validation.
    pub display_name: String,
    /// Server-validated, canonical requested scope set for this authorization decision.
    pub scope: String,
}

#[derive(SimpleObject, Clone)]
/// Result of deleting a custom OAuth application.
pub struct DeleteOAuthClientRegistrationPayload {
    /// Deleted OAuth client identifier.
    pub client_id: String,
    /// Whether a persisted custom registration was removed.
    pub deleted: bool,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Theme preference for the caller's settings.
pub enum UiThemeValue {
    /// Light theme.
    Light,
    /// Dark theme.
    Dark,
    /// Follow the system theme.
    System,
}

/// Curated appearance saved on the caller's profile.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum UiPaletteValue {
    /// The original Scryer look, following the selected light or dark theme.
    Classic,
    /// The Scryer indigo palette, always dark.
    ScryerDefault,
    /// Cool grey with a blue accent, always light.
    Slate,
    /// Deep blue-green with a teal accent, always dark.
    Ocean,
    /// Dark green with a green accent, always dark.
    Forest,
    /// Dark purple with a violet accent, always dark.
    Plum,
    /// Warm cream with a burnt-orange accent, always light.
    Ember,
    /// Neutral charcoal with a sea-green accent, always dark.
    Graphite,
    /// Warm parchment with a sepia accent, always light.
    Papyrus,
    /// Black with a terminal-green accent, always dark.
    Terminal,
    /// Ice grey and steel blue, light or dark; layered waves in the Glass style.
    Arctic,
    /// Black and white with strong borders, light or dark.
    HighContrast,
    /// Warm sand, light or dark; layered waves in the Glass style.
    Dune,
    /// Forest green, light or dark; layered waves in the Glass style.
    Sequoia,
    /// Twilight violet, light or dark; layered waves in the Glass style.
    Dusk,
    /// Sea teal, light or dark; layered waves in the Glass style.
    Lagoon,
    /// Yellow and green with cyan and hot pink sparks on a green night; a drifting neon honeycomb in the Glass style.
    Psychosis,
    /// Cyan and magenta; a drifting neon honeycomb in the Glass style.
    Neon,
    /// Amber and red; a drifting neon honeycomb in the Glass style.
    Reactor,
    /// Acid green and teal; a drifting neon honeycomb in the Glass style.
    Acid,
    /// Violet and pink; a drifting neon honeycomb in the Glass style.
    Synthwave,
}

/// Shape and material of the interface, chosen apart from its colours.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum UiStyleValue {
    /// Rounded panels with soft depth.
    Standard,
    /// Square corners and flat surfaces.
    Square,
    /// Translucent, blurred panels with large radii.
    Glass,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Date and time display format preference.
pub enum UiDateTimeFormatValue {
    /// Use locale-specific formatting.
    Locale,
    #[graphql(name = "ISO24H")]
    /// Use ISO date and 24-hour time formatting.
    Iso24h,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Density preference for settings and data presentation.
pub enum UiDensityValue {
    /// Compact density.
    Compact,
    /// Comfortable density.
    Comfortable,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Sidebar expansion preference.
pub enum UiSidebarModeValue {
    /// Keep the sidebar collapsed.
    Collapsed,
    /// Keep the sidebar expanded.
    Expanded,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Default landing content area.
pub enum UiDefaultLandingViewValue {
    /// Movies view.
    Movies,
    /// Series view.
    Series,
    /// Anime view.
    Anime,
    /// Activity view.
    Activity,
    /// Calendar view.
    Calendar,
    /// Wanted view.
    Wanted,
    /// History view.
    History,
    /// Settings view.
    Settings,
    /// System view.
    System,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Media facet used by table-column settings.
pub enum UiSettingsFacetValue {
    /// Movies facet.
    Movies,
    /// Series facet.
    Series,
    /// Anime facet.
    Anime,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Table presentation mode.
pub enum UiTableViewModeValue {
    /// Compact table mode.
    Compact,
    /// Poster table mode.
    PosterTable,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Screen class a catalog layout was chosen on; each class keeps its own layout.
pub enum UiDeviceClassValue {
    /// Desktop and tablet-sized screens.
    Desktop,
    /// Phone-sized screens.
    Mobile,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Catalog presentation mode.
pub enum UiCatalogViewModeValue {
    /// Compact table.
    Compact,
    /// Table with posters.
    PosterTable,
    /// Poster grid.
    Poster,
    /// Graph of how the library's titles relate.
    Graph,
}

#[derive(SimpleObject, Clone)]
/// One persisted table-column preference for a device class, facet and table mode.
pub struct UiTableColumnSettingPayload {
    /// Device class to which the column setting applies.
    pub device_class: UiDeviceClassValue,
    /// Media facet to which the column setting applies.
    pub facet: UiSettingsFacetValue,
    /// Table mode to which the column setting applies.
    pub table_view_mode: UiTableViewModeValue,
    /// Stable column identifier.
    pub column_id: String,
    /// Zero-based display order.
    pub column_order: i32,
    /// Whether the column is visible.
    pub visible: bool,
}

#[derive(SimpleObject, Clone)]
/// Persisted caller presentation preferences and table-column settings.
pub struct UiSettingsPayload {
    /// Selected curated color palette.
    pub palette: UiPaletteValue,
    /// Selected interface style.
    pub style: UiStyleValue,
    /// Selected theme.
    pub theme: UiThemeValue,
    /// Selected date and time format.
    pub date_time_format: UiDateTimeFormatValue,
    /// Primary highlight color, or null when using the default.
    pub highlight_color: Option<String>,
    /// Secondary color, or null when using the default.
    pub secondary_color: Option<String>,
    /// Whether high-contrast presentation is enabled.
    pub high_contrast_mode: bool,
    /// Whether motion-reduction behavior is enabled.
    pub reduce_motion: bool,
    /// Whether the sponsor button is hidden.
    pub hide_sponsor_button: bool,
    /// Whether discovery section grids leave out titles already in a library.
    pub discovery_grid_hide_owned: bool,
    /// Whether discovery section grids leave out titles with a pending request.
    pub discovery_grid_hide_requested: bool,
    /// Whether discovery suggestions leave out movies the user watched and rank
    /// series they are well into lower.
    pub discovery_hide_watched: bool,
    /// Whether the user asked for adult titles in discovery suggestions, title
    /// searches and lists. It takes effect only while the instance allows adult
    /// content.
    pub discovery_show_adult: bool,
    /// Whether a catalog with no default saved filter reopens with the filters
    /// and sort last used.
    pub restore_last_catalog_filters: bool,
    /// Selected density.
    pub density: UiDensityValue,
    /// Selected sidebar mode.
    pub sidebar_mode: UiSidebarModeValue,
    /// Content area opened by default.
    pub default_landing_view: UiDefaultLandingViewValue,
    /// Facets the caller hid from navigation, discovery and pickers; never every facet.
    pub hidden_facets: Vec<UiSettingsFacetValue>,
    /// Interface language code saved on the caller's profile, or null to follow the browser.
    pub language: Option<String>,
    /// Persisted table-column settings.
    pub table_columns: Vec<UiTableColumnSettingPayload>,
    /// Persisted catalog view modes, per device class and facet.
    pub catalog_views: Vec<UiCatalogViewSettingPayload>,
    /// Saved dashboard layouts, one per breakpoint that has one; a breakpoint without an entry uses the default layout.
    pub dashboard_layouts: Vec<UiDashboardLayout>,
    /// Guided tours (onboarding and release highlights) the caller has finished or skipped; a tour without an entry has not been shown.
    pub tours: Vec<UiTourProgressPayload>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// How the caller left a guided tour. Either way the tour is not offered again.
pub enum UiTourOutcomeValue {
    /// The caller reached the last step.
    Completed,
    /// The caller dismissed the tour before the end.
    Skipped,
}

#[derive(SimpleObject, Clone)]
/// A guided tour the caller has finished or skipped.
pub struct UiTourProgressPayload {
    /// Tour identifier from the web's tour registry, e.g. `onboarding`.
    pub tour_id: String,
    /// How the caller left the tour.
    pub outcome: UiTourOutcomeValue,
    /// When the outcome was recorded.
    pub recorded_at: DateTime<Utc>,
}

#[derive(InputObject, Clone)]
/// Guided tours to record for the caller, all with one outcome.
pub struct RecordMyUiToursInput {
    /// Tour identifiers: 1 to 32 ids of 1 to 64 lowercase letters, digits, dots or hyphens. Repeated ids count once.
    pub tour_ids: Vec<String>,
    /// How the caller left these tours.
    pub outcome: UiTourOutcomeValue,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Responsive breakpoint a dashboard layout was arranged for; each keeps its own layout.
pub enum UiDashboardBreakpoint {
    /// Extra-small screens.
    Xs,
    /// Small screens.
    Sm,
    /// Medium screens.
    Md,
    /// Large screens.
    Lg,
}

#[derive(SimpleObject, Clone)]
/// One panel's place on a saved dashboard grid.
pub struct UiDashboardLayoutItem {
    /// Identifier of the panel, defined by the web client.
    pub panel_id: String,
    /// Zero-based column the panel starts at.
    pub x: i32,
    /// Zero-based row the panel starts at.
    pub y: i32,
    /// Width in grid columns.
    pub w: i32,
    /// Height in grid rows.
    pub h: i32,
    /// The panel's own settings as saved by the web client, a JSON object, or
    /// null when the panel has none.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub settings: Option<Json<serde_json::Value>>,
}

#[derive(SimpleObject, Clone)]
/// The dashboard layout saved for one breakpoint. An empty item list means every panel was removed.
pub struct UiDashboardLayout {
    /// Breakpoint the layout was arranged for.
    pub breakpoint: UiDashboardBreakpoint,
    /// Number of grid columns the layout was arranged on.
    pub columns: i32,
    /// Panels placed on the grid.
    pub items: Vec<UiDashboardLayoutItem>,
}

#[derive(SimpleObject, Clone)]
/// The order a catalog is listed in.
pub struct UiCatalogSortPayload {
    /// Stable identifier of the title sort, as the web names it.
    pub key: String,
    /// Direction of the sort.
    pub direction: SortDirectionValue,
}

#[derive(SimpleObject, Clone)]
/// The catalog view mode saved for one device class and facet.
pub struct UiCatalogViewSettingPayload {
    /// Device class the view mode was chosen on.
    pub device_class: UiDeviceClassValue,
    /// Media facet the view mode applies to.
    pub facet: UiSettingsFacetValue,
    /// Saved view mode.
    pub view_mode: UiCatalogViewModeValue,
    /// Saved sort; null when none was saved.
    pub sort: Option<UiCatalogSortPayload>,
}

#[derive(InputObject, Clone)]
/// Input form for one table-column preference.
pub struct UiTableColumnSettingInput {
    /// Device class to which the setting applies; null means desktop.
    pub device_class: Option<UiDeviceClassValue>,
    /// Media facet to which the setting applies.
    pub facet: UiSettingsFacetValue,
    /// Table mode to which the setting applies.
    pub table_view_mode: UiTableViewModeValue,
    /// Stable column identifier.
    pub column_id: String,
    /// Zero-based display order.
    pub column_order: i32,
    /// Whether the column should be visible.
    pub visible: bool,
}

#[derive(InputObject, Clone)]
/// Complete caller presentation-preferences update.
pub struct SetMyUiSettingsInput {
    /// Curated color palette; omitted or null preserves the existing selection.
    pub palette: Option<UiPaletteValue>,
    /// Interface style; omitted or null preserves the existing selection.
    pub style: Option<UiStyleValue>,
    /// Selected theme.
    pub theme: UiThemeValue,
    /// Optional date and time format; null preserves the existing value.
    pub date_time_format: Option<UiDateTimeFormatValue>,
    /// Optional primary highlight color; null preserves the existing value.
    pub highlight_color: Option<String>,
    /// Optional secondary color; null preserves the existing value.
    pub secondary_color: Option<String>,
    /// Whether high-contrast presentation should be enabled.
    pub high_contrast_mode: bool,
    /// Whether motion-reduction behavior should be enabled.
    pub reduce_motion: bool,
    /// Whether the sponsor button should be hidden.
    pub hide_sponsor_button: bool,
    /// Whether discovery section grids leave out titles already in a library;
    /// omitted or null preserves the saved value.
    pub discovery_grid_hide_owned: Option<bool>,
    /// Whether discovery section grids leave out titles with a pending
    /// request; omitted or null preserves the saved value.
    pub discovery_grid_hide_requested: Option<bool>,
    /// Whether discovery suggestions leave out movies the user watched and rank
    /// series they are well into lower; omitted or null preserves the saved
    /// value.
    pub discovery_hide_watched: Option<bool>,
    /// Whether discovery suggestions, title searches and lists include adult
    /// titles; omitted or null preserves the saved value. Turning it on is
    /// refused with `SETTINGS_ADULT_CONTENT_NOT_ALLOWED` while the instance does
    /// not allow adult content.
    pub discovery_show_adult: Option<bool>,
    /// Whether a catalog with no default saved filter reopens with the filters
    /// and sort last used; omitted or null preserves the saved value.
    pub restore_last_catalog_filters: Option<bool>,
    /// Selected density.
    pub density: UiDensityValue,
    /// Selected sidebar mode.
    pub sidebar_mode: UiSidebarModeValue,
    /// Content area to open by default.
    pub default_landing_view: UiDefaultLandingViewValue,
    /// Facets to hide from navigation, discovery and pickers; omitted or null preserves the saved list and an empty list shows every facet. At least one facet must stay visible.
    pub hidden_facets: Option<Vec<UiSettingsFacetValue>>,
    /// Optional interface language code; null preserves the saved value and an empty string clears it.
    pub language: Option<String>,
    /// Optional complete table-column setting list; null preserves the saved columns and an empty list clears them.
    pub table_columns: Option<Vec<UiTableColumnSettingInput>>,
}

#[derive(InputObject, Clone)]
/// One column of a catalog layout saved with setMyCatalogView.
pub struct UiCatalogColumnInput {
    /// Table mode to which the setting applies.
    pub table_view_mode: UiTableViewModeValue,
    /// Stable column identifier.
    pub column_id: String,
    /// Zero-based display order.
    pub column_order: i32,
    /// Whether the column should be visible.
    pub visible: bool,
}

#[derive(InputObject, Clone)]
/// The order a catalog is listed in, saved with setMyCatalogView.
pub struct UiCatalogSortInput {
    /// Stable identifier of the title sort, as the web names it.
    pub key: String,
    /// Direction of the sort.
    pub direction: SortDirectionValue,
}

#[derive(InputObject, Clone)]
/// The caller's catalog layout for one device class and facet.
pub struct SetMyCatalogViewInput {
    /// Device class the layout was chosen on.
    pub device_class: UiDeviceClassValue,
    /// Media facet the layout applies to.
    pub facet: UiSettingsFacetValue,
    /// Optional view mode; null preserves the saved value.
    pub view_mode: Option<UiCatalogViewModeValue>,
    /// Optional complete column list for this device class and facet; null preserves the saved columns.
    pub columns: Option<Vec<UiCatalogColumnInput>>,
    /// Optional sort; null preserves the saved sort. A sort alone updates a saved layout; include a view mode to create one.
    pub sort: Option<UiCatalogSortInput>,
}

#[derive(InputObject, Clone)]
/// One panel's place in a dashboard layout saved with setMyDashboardLayout.
pub struct UiDashboardLayoutItemInput {
    /// Identifier of the panel: 1 to 64 lowercase letters, digits or hyphens.
    pub panel_id: String,
    /// Zero-based column the panel starts at.
    pub x: i32,
    /// Zero-based row the panel starts at.
    pub y: i32,
    /// Width in grid columns, at least 1; x plus w may not exceed the layout's columns.
    pub w: i32,
    /// Height in grid rows, at least 1.
    pub h: i32,
    /// The panel's own settings: a JSON object of at most 2048 bytes when
    /// serialized, stored as given. Omitted or null saves the panel without
    /// settings.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub settings: Option<Json<serde_json::Value>>,
}

#[derive(InputObject, Clone)]
/// The caller's complete dashboard layout for one breakpoint.
pub struct SetMyDashboardLayoutInput {
    /// Breakpoint the layout was arranged for.
    pub breakpoint: UiDashboardBreakpoint,
    /// Number of grid columns, from 1 to 24.
    pub columns: i32,
    /// Every panel on the grid, at most 64; an empty list saves a layout with no panels.
    pub items: Vec<UiDashboardLayoutItemInput>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// A page whose filters can be saved. Saved filters apply on all of them.
pub enum SavedFilterScopeValue {
    /// The movies catalog.
    Movies,
    /// The series catalog.
    Series,
    /// The anime catalog.
    Anime,
    /// The Discover page.
    Discover,
    /// The Wanted page.
    Wanted,
    /// The Calendar.
    Calendar,
    /// The History page.
    History,
    /// The Files page of every catalog.
    Files,
}

#[derive(SimpleObject, Clone)]
/// A named filter the authenticated user saved. Private to that user.
pub struct SavedFilterPayload {
    /// Identifier of the saved filter.
    pub id: ID,
    /// The page the filter was saved on. It applies on every page.
    pub scope: SavedFilterScopeValue,
    /// Name the user gave the filter; unique per scope, ignoring case.
    pub name: String,
    /// The filter as the web client saved it, a JSON object.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub conditions: Json<serde_json::Value>,
    /// The sort and layout saved with the filter, a JSON object, or null when
    /// the filter keeps the catalog's current view.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub view: Option<Json<serde_json::Value>>,
    /// The pages that open with this filter. Each page has at most one default.
    pub default_for: Vec<SavedFilterScopeValue>,
    /// When the filter was saved.
    pub created_at: DateTime<Utc>,
    /// When the filter last changed.
    pub updated_at: DateTime<Utc>,
}

#[derive(InputObject, Clone)]
/// A filter to save for the authenticated user.
pub struct CreateSavedFilterInput {
    /// The page the filter is saved on.
    pub scope: SavedFilterScopeValue,
    /// Name, 1 to 120 characters after trimming; unique per scope, ignoring case.
    pub name: String,
    /// The catalog filter, a JSON object of at most 64 KiB when serialized.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub conditions: Json<serde_json::Value>,
    /// The sort and layout to restore with the filter, a JSON object of at most
    /// 8 KiB when serialized. Omitted or null keeps the catalog's view.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub view: Option<Json<serde_json::Value>>,
    /// Whether the page it is saved on opens with this filter; replaces that
    /// page's previous default. Omitted means false.
    pub is_default: Option<bool>,
}

#[derive(InputObject, Clone)]
/// Changes to one of the authenticated user's saved filters.
pub struct UpdateSavedFilterInput {
    /// Identifier of the saved filter.
    pub id: ID,
    /// New name; omitted or null keeps the current name.
    pub name: Option<String>,
    /// New catalog filter; omitted or null keeps the current conditions.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub conditions: Option<Json<serde_json::Value>>,
    /// New view; omitted keeps it, null stops restoring a view.
    // async-graphql's JSON scalar is built on serde_json::Value.
    pub view: MaybeUndefined<Json<serde_json::Value>>,
}

#[derive(InputObject, Clone)]
/// Chooses the saved filter a page opens with.
pub struct SetDefaultSavedFilterInput {
    /// The page the default applies to.
    pub scope: SavedFilterScopeValue,
    /// Saved filter to open with, saved on any page; null clears the page's default.
    pub id: Option<ID>,
}

#[derive(SimpleObject, Clone)]
/// Effective authentication runtime flags after configuration and environment overrides.
pub struct AuthRuntimeStatePayload {
    /// Initial authentication stage; null means this predates mandatory setup.
    pub initial_authentication_stage: Option<String>,
    /// Whether the pending initial choice requires the operator's console code.
    pub initial_authentication_code_required: bool,
    /// Whether initial setup may choose who can reach this instance. False
    /// outside the pending initial choice and while SCRYER_BIND sets the address.
    pub bind_editable: bool,
    /// What sets the listening address during the pending initial choice;
    /// null when setup may choose it or setup is not pending.
    pub bind_pinned_by: Option<BindPinValue>,
    /// Minimum length for the administrator's new password.
    pub password_min_length: i32,
    /// Effective form-login state.
    pub effective_form_login_enabled: bool,
    /// Whether local IPs may skip login.
    pub skip_login_for_local_ips: bool,
    /// Whether passkey authentication is enabled.
    pub passkey_enabled: bool,
    /// Whether this request's network provenance defaults sessions to persistent storage.
    pub default_persist_session: bool,
    /// Whether an environment override is active.
    pub env_override_active: bool,
    /// Whether password login is required alongside MFA.
    pub mfa_require_password_login: bool,
    /// Whether configuration changes require MFA step-up.
    pub mfa_require_config_step_up: bool,
    /// Whether Jellyfin login requires an enrolled authentication factor.
    pub mfa_require_jellyfin_login: bool,
    /// Whether Emby login requires an enrolled authentication factor.
    pub mfa_require_emby_login: bool,
    /// Deprecated alias for `mfaRequireJellyfinLogin`.
    #[graphql(deprecation = "Use mfaRequireJellyfinLogin.")]
    pub totp_require_jellyfin_login: bool,
    /// Deprecated alias for `mfaRequireEmbyLogin`.
    #[graphql(deprecation = "Use mfaRequireEmbyLogin.")]
    pub totp_require_emby_login: bool,
}

#[derive(SimpleObject, Clone)]
/// Delay profile controlling protocol timing and acquisition bypass rules.
pub struct DelayProfilePayload {
    /// Delay-profile ID.
    pub id: ID,
    /// Delay-profile name.
    pub name: String,
    /// Usenet delay in minutes.
    pub usenet_delay_minutes: i32,
    /// Torrent delay in minutes.
    pub torrent_delay_minutes: i32,
    /// Whether Usenet releases are eligible for this profile.
    pub enable_usenet: bool,
    /// Whether torrent releases are eligible for this profile.
    pub enable_torrent: bool,
    /// Preferred protocol after delay eligibility.
    pub preferred_protocol: DelayProfilePreferredProtocolValue,
    /// Minimum release age in minutes.
    pub min_age_minutes: i32,
    /// Score threshold that bypasses delay, or null when disabled.
    pub bypass_score_threshold: Option<i32>,
    /// Whether the highest-quality release bypasses its eligible delay.
    pub bypass_if_highest_quality: bool,
    /// Media facets to which the profile applies.
    pub applies_to_facets: Vec<MediaFacetValue>,
    /// Whether the profile is limited to facets and none of them can be read.
    /// It then applies to no title, unlike one with an empty list, and is off
    /// until facets are chosen.
    pub facets_unreadable: bool,
    /// Tags used to select this profile.
    pub tags: Vec<String>,
    /// Libraries the profile is limited to; empty applies it to every library.
    pub library_ids: Vec<ID>,
    /// Lower values run with higher priority according to service ordering.
    pub priority: i32,
    /// Whether the profile is enabled.
    pub enabled: bool,
}

#[derive(SimpleObject, Clone)]
/// Identifier returned after requesting delay-profile deletion.
pub struct DelayProfileDeletionPayload {
    /// Deleted delay-profile ID.
    pub id: ID,
}

#[derive(SimpleObject, Clone)]
/// Administrator-defined title tag and how many titles currently carry it.
pub struct TitleTagDefinitionPayload {
    /// Title-tag definition ID.
    pub id: ID,
    /// Normalized label stored on every title carrying this tag; lowercase, with internal whitespace collapsed.
    pub label: String,
    /// Operator-facing note about what the tag is for, or null when none was written.
    pub description: Option<String>,
    /// Number of titles currently carrying the label.
    pub title_count: i32,
    /// Number of series movies currently carrying the label. Counted separately from `titleCount`: a series movie is a link inside a series, not a title of its own.
    pub series_movie_count: i32,
    /// Time the tag was defined, in UTC.
    pub created_at: DateTime<Utc>,
    /// Time the tag was last renamed or re-described, in UTC.
    pub updated_at: DateTime<Utc>,
}

#[derive(SimpleObject, Clone)]
/// What a title-tag rename or deletion rewrote, and what it only found.
pub struct TitleTagRewriteCountsPayload {
    /// Titles whose tag list was rewritten.
    pub titles: i32,
    /// Series movies whose tag list was rewritten.
    pub series_movies: i32,
    /// Delay profiles whose tag list was rewritten.
    pub delay_profiles: i32,
    /// Lifecycle rule sets whose current rule source names the old label; rule sources are never rewritten, so these rules stop matching.
    pub lifecycle_rule_sets: i32,
    /// Release rule sets whose rule source names the old label; rule sources are never rewritten, so these rules stop matching.
    pub release_rule_sets: i32,
    /// Managed rule sets whose tag filter lists the old label; managed filters belong to their pack and are never rewritten.
    pub managed_tag_filters: i32,
    /// Request rule sets whose current rule source emits the old label; rule sources are never rewritten, so those rules stop applying the tag.
    pub request_rule_sets: i32,
}

#[derive(SimpleObject, Clone)]
/// A saved title-tag definition together with what the save rewrote.
pub struct TitleTagDefinitionMutationPayload {
    /// The definition as it now stands.
    pub definition: TitleTagDefinitionPayload,
    /// Rewrite and reference counts; all zero when a tag is created or only its description changed.
    pub counts: TitleTagRewriteCountsPayload,
}

#[derive(SimpleObject, Clone)]
/// Identity of a deleted title tag and what the deletion cleaned up.
pub struct TitleTagDefinitionDeletionPayload {
    /// Deleted title-tag definition ID.
    pub id: ID,
    /// Label the deleted tag carried.
    pub label: String,
    /// Rewrite and reference counts for the deletion.
    pub counts: TitleTagRewriteCountsPayload,
}

#[derive(InputObject, Clone)]
/// New title tag to define.
pub struct CreateTitleTagDefinitionInput {
    /// Label to define; trimmed, lowercased, and whitespace-collapsed before it is stored, and rejected when it uses the reserved `scryer:` prefix.
    pub label: String,
    /// Optional operator-facing note about what the tag is for.
    pub description: Option<String>,
}

#[derive(InputObject, Clone)]
/// Title-tag rename or description change.
pub struct UpdateTitleTagDefinitionInput {
    /// Title-tag definition to change.
    pub id: ID,
    /// Replacement label; omitted or null leaves the label alone. A rename rewrites every title and delay profile carrying the old label.
    pub label: Option<String>,
    /// Replacement description; omitted leaves it alone, and null clears it.
    pub description: MaybeUndefined<String>,
}

#[derive(SimpleObject, Clone)]
/// Optional boolean scoring overrides for quality evaluation.
pub struct ScoringOverridesPayload {
    /// Whether non-4K x265 releases are allowed.
    #[graphql(name = "allowX265Non4K")]
    pub allow_x265_non4k: Option<bool>,
    /// Whether Dolby Vision without a fallback is blocked.
    pub block_dv_without_fallback: Option<bool>,
    /// Whether compact encodes are preferred.
    pub prefer_compact_encodes: Option<bool>,
    /// Whether lossless audio is preferred.
    pub prefer_lossless_audio: Option<bool>,
    /// Whether upscaled releases are blocked.
    pub block_upscaled: Option<bool>,
}

#[derive(SimpleObject, Clone)]
/// Quality acceptance criteria and scoring controls.
pub struct QualityProfileCriteriaPayload {
    /// Ordered quality tiers accepted by the profile.
    pub quality_tiers: Vec<String>,
    /// Archival quality label, or null when not configured.
    pub archival_quality: Option<String>,
    /// Whether unknown quality values are accepted.
    pub allow_unknown_quality: bool,
    /// Allowed source labels.
    pub source_allowlist: Vec<String>,
    /// Blocked source labels.
    pub source_blocklist: Vec<String>,
    /// Allowed video codec labels.
    pub video_codec_allowlist: Vec<String>,
    /// Blocked video codec labels.
    pub video_codec_blocklist: Vec<String>,
    /// Allowed audio codec labels.
    pub audio_codec_allowlist: Vec<String>,
    /// Blocked audio codec labels.
    pub audio_codec_blocklist: Vec<String>,
    /// Whether Dolby Vision is accepted.
    pub dolby_vision_allowed: bool,
    /// Whether detected HDR is accepted.
    pub detected_hdr_allowed: bool,
    /// Whether remux releases are preferred.
    pub prefer_remux: bool,
    /// Whether Blu-ray disc releases are accepted.
    pub allow_bd_disk: bool,
    /// Whether quality upgrades are allowed.
    pub allow_upgrades: bool,
    /// Let scores decide without automatic PROPER/REPACK preference.
    pub ignore_proper_repack: bool,
    /// Optional boolean scoring overrides.
    pub scoring_overrides: ScoringOverridesPayload,
    /// Cutoff quality tier, or null when no cutoff is configured.
    pub cutoff_tier: Option<String>,
    /// Minimum score required to grab, or null when no threshold is configured
    /// (Sonarr's `MinFormatScore`).
    pub min_score_to_grab: Option<i32>,
    /// Score past which a file is good enough and same-tier upgrades stop, or
    /// null when upgrades never stop (Sonarr's `CutoffFormatScore`).
    pub cutoff_score: Option<i32>,
    /// Score a same-tier candidate must beat the current file by to count as
    /// an upgrade. Profiles that never set it report the default, 120.
    pub min_upgrade_score_delta: i32,
    /// Wanted episodes that must be missing before an automatic search takes
    /// a pack. At 1, a search for one missing episode may take a pack.
    /// Profiles that never set it report the default, 2. Changing it does
    /// not re-open searches already covered.
    pub min_missing_episodes_for_pack: i32,
    /// A multi-season pack is taken only when more than this percentage of
    /// its monitored, aired episodes is missing. Profiles that never set it
    /// report the default, 30. Changing it does not re-open searches already
    /// covered.
    pub min_missing_percent_for_series_pack: i32,
    /// The steps releases are compared on, in order, before the score
    /// decides. Profiles that never set it report `QUALITY_TIER, REVISION,
    /// PREFERRED_LANGUAGE, OPTIONAL_LANGUAGES`; an empty list ranks on score
    /// alone. Never lists `REVISION` while `ignoreProperRepack` is true.
    pub decision_pipeline: Vec<QualityDecisionGateValue>,
}

#[derive(SimpleObject, Clone)]
/// Named quality profile and its acceptance criteria.
pub struct QualityProfilePayload {
    /// Quality-profile ID.
    pub id: ID,
    /// Quality-profile name.
    pub name: String,
    /// Acceptance criteria and scoring controls.
    pub criteria: QualityProfileCriteriaPayload,
}

#[derive(SimpleObject, Clone)]
/// Effective quality-profile selection for one content scope.
pub struct QualityProfileSelectionPayload {
    /// Content scope to which the selection applies.
    pub scope: ContentScopeValue,
    /// Scope-specific profile override ID, or null when inherited.
    pub override_profile_id: Option<ID>,
    /// Quality-profile ID selected after applying inheritance and overrides.
    pub effective_profile_id: ID,
    /// Whether the effective profile comes from the global setting.
    pub inherits_global: bool,
}

#[derive(SimpleObject, Clone)]
/// Effective scoring-persona selection for one content scope.
pub struct FacetScoringPersonaSelectionPayload {
    /// Content scope to which the selection applies.
    pub scope: ContentScopeValue,
    /// Scope-specific persona override, or null when inherited.
    pub override_persona: Option<ScoringPersonaValue>,
    /// Effective scoring persona.
    pub effective_persona: ScoringPersonaValue,
    /// Whether the effective persona comes from the global setting.
    pub inherits_global: bool,
}

#[derive(SimpleObject, Clone)]
/// Quality profiles, global defaults, and per-content-scope selections.
pub struct QualityProfileSettingsPayload {
    /// Available quality profiles.
    pub profiles: Vec<QualityProfilePayload>,
    /// Global quality-profile ID.
    pub global_profile_id: ID,
    /// Scoring persona inherited by content scopes without an override.
    pub global_scoring_persona: ScoringPersonaValue,
    /// Effective profile selection by content scope.
    pub category_selections: Vec<QualityProfileSelectionPayload>,
    /// Effective scoring-persona selection by content scope.
    pub category_persona_selections: Vec<FacetScoringPersonaSelectionPayload>,
}

#[derive(SimpleObject, Clone)]
/// Download-client routing behavior for one client.
pub struct DownloadClientRoutingEntryPayload {
    /// Download-client ID.
    pub client_id: ID,
    /// Whether this route is enabled.
    pub enabled: bool,
    /// Optional category assigned to recent downloads.
    pub category: Option<String>,
    /// Priority for recent queue items, or null when unspecified.
    pub recent_queue_priority: Option<String>,
    /// Priority for older queue items, or null when unspecified.
    pub older_queue_priority: Option<String>,
    /// Whether completed items are removed from the client.
    pub remove_completed: bool,
    /// Whether failed items are removed from the client.
    pub remove_failed: bool,
    /// Optional seeding profile ID applied to torrents routed to this client.
    pub seeding_profile_id: Option<ID>,
}

#[derive(SimpleObject, Clone)]
/// Indexer routing behavior for one indexer.
pub struct IndexerRoutingEntryPayload {
    /// Indexer configuration ID.
    pub indexer_id: ID,
    /// Whether this route is enabled.
    pub enabled: bool,
    /// Categories accepted by this route.
    pub categories: Vec<String>,
    /// Relative routing priority.
    pub priority: i32,
}

#[derive(SimpleObject, Clone)]
/// Effective media path, naming, import, permission, and monitoring settings for one content scope.
pub struct MediaSettingsPayload {
    /// Content scope to which these settings apply.
    pub scope: ContentScopeValue,
    /// Primary library path.
    pub library_path: String,
    /// Configured root folders.
    pub root_folders: Vec<RootFolderPayload>,
    /// Effective configured requirements; `original` remains unchanged.
    pub required_audio_languages: Vec<String>,
    /// Ordered preferred audio languages; the first one a release carries sets
    /// its rank. Unlike required languages they never reject a release.
    pub preferred_audio_languages: Vec<String>,
    /// Optional audio languages; among releases of equal quality, more of them
    /// rank higher.
    pub optional_audio_languages: Vec<String>,
    /// Whether a file missing optional languages stays an upgrade target.
    pub optional_audio_languages_keep_searching: bool,
    /// Whether episodic titles use season folders.
    pub use_season_folders: bool,
    /// Folder naming template.
    pub folder_template: String,
    /// Season-folder template, or null for facets without seasons.
    pub season_folder_template: Option<String>,
    /// Specials-folder template, or null when not configured.
    pub specials_folder_template: Option<String>,
    /// Whether automatic renaming is enabled.
    pub rename_enabled: bool,
    /// Rename filename template.
    pub rename_template: String,
    /// Collision policy for renames.
    pub rename_collision_policy: RenameCollisionPolicyValue,
    /// Missing-metadata policy for renames.
    pub rename_missing_metadata_policy: RenameMissingMetadataPolicyValue,
    /// Effective filler policy, or null when unset.
    pub filler_policy: Option<FillerPolicyValue>,
    /// Effective recap policy, or null when unset.
    pub recap_policy: Option<RecapPolicyValue>,
    /// Whether specials are monitored, or null when unset.
    pub monitor_specials: Option<bool>,
    /// Whether inter-season movies are monitored, or null when unset.
    pub inter_season_movies: Option<bool>,
    /// Whether filler movies are monitored, or null when unset.
    pub monitor_filler_movies: Option<bool>,
    /// Whether NFO files are written on import.
    pub nfo_write_on_import: bool,
    /// Whether Plex match files are written on import, or null when unset.
    pub plexmatch_write_on_import: Option<bool>,
    /// Import mode applied to this scope.
    pub import_mode: ImportModeValue,
    /// What deleting a library file does to monitoring in this scope.
    pub after_file_delete: AfterFileDeleteValue,
    /// Whether Linux permissions are updated after import.
    pub set_permissions_linux: bool,
    /// File chmod mode, or null when unset.
    pub file_chmod: Option<String>,
    /// Folder chmod mode, or null when unset.
    pub folder_chmod: Option<String>,
    /// Chown group, or null when unset.
    pub chown_group: Option<String>,
    /// Availability threshold for movies without their own: `announced`,
    /// `in_cinemas` or `released`. Null for facets other than Movie.
    pub default_movie_availability: Option<String>,
    /// ISO-3166-1 alpha-2 market whose release dates are read first. Null for
    /// facets other than Movie.
    pub movie_release_market: Option<String>,
    /// Signed offset in days from the applicable release date. Null for
    /// facets other than Movie.
    pub movie_availability_delay_days: Option<i32>,
}

#[derive(SimpleObject, Clone)]
/// Filesystem paths used by the three supported media facets.
pub struct LibraryPathsPayload {
    /// Movie library path.
    pub movie_path: String,
    /// Series library path.
    pub series_path: String,
    /// Anime library path.
    pub anime_path: String,
}

#[derive(SimpleObject, Clone)]
/// TLS certificate and private-key paths used by the service.
pub struct ServiceSettingsPayload {
    /// Filesystem path to the TLS certificate.
    pub tls_cert_path: String,
    /// Filesystem path to the TLS private key.
    pub tls_key_path: String,
    /// Effective trusted proxy addresses for rate limiting only.
    pub trusted_proxy_ips: Vec<String>,
    /// Saved override; null uses environment, an empty list trusts nobody.
    pub trusted_proxy_override: Option<Vec<String>>,
    /// Whether the effective policy comes from settings or environment.
    pub trusted_proxy_source: String,
    /// Effective public URL; null when unset or invalid.
    pub public_url: Option<String>,
    /// Where the public URL comes from.
    pub public_url_source: ConfigValueSourceValue,
    /// Saved public URL, shown even while the environment overrides it.
    pub public_url_saved: Option<String>,
    /// Why the configured public URL is not in effect, when it is invalid.
    pub public_url_error: Option<String>,
    /// Stable reason for public_url_error, for localized messages.
    pub public_url_error_code: Option<PublicUrlErrorCodeValue>,
    /// False while SCRYER_PUBLIC_URL is set, because the environment wins.
    pub public_url_editable: bool,
    /// Base path the instance serves under; empty at the root.
    pub base_path: String,
    /// Where the base path comes from; never the saved settings.
    pub base_path_source: ConfigValueSourceValue,
    /// Address and port the server is listening on now.
    pub bind_address: String,
    /// Where the listening address comes from.
    pub bind_source: ConfigValueSourceValue,
    /// Saved listening host, shown even while SCRYER_BIND overrides it.
    pub bind_saved_host: Option<String>,
    /// False while SCRYER_BIND sets the listening address.
    pub bind_editable: bool,
    /// What pins the listening address; null when it can be changed here.
    pub bind_pinned_by: Option<BindPinValue>,
    /// Address and port the next start listens on.
    pub bind_pending: String,
    /// Whether a restart is needed for the saved listening address to apply.
    pub bind_restart_required: bool,
    /// Stable reason the server is not listening where configured; null when it is.
    pub bind_fallback_code: Option<String>,
    /// Address that could not be used, when there was one.
    pub bind_fallback_address: Option<String>,
    /// Operating-system or parse detail for the fallback, for display only.
    pub bind_fallback_reason: Option<String>,
    /// Passkey relying-party ID in effect since startup.
    pub passkey_rp_id: Option<String>,
    /// Passkey relying-party origin in effect since startup.
    pub passkey_rp_origin: Option<String>,
    /// Where the passkey relying party comes from.
    pub passkey_rp_source: PasskeyRelyingPartySourceValue,
    /// Users with at least one passkey; null when the count could not be read.
    pub passkey_user_count: Option<i64>,
    /// Users whose only second factor is a passkey; null when unknown.
    pub passkey_only_user_count: Option<i64>,
}

#[derive(SimpleObject, Clone)]
/// What saving a proposed public URL would do, without saving it.
pub struct PublicUrlChangePreviewPayload {
    /// The value as it would be stored; null for a reset or a rejected value.
    pub normalized_public_url: Option<String>,
    /// Why the value would be refused.
    pub error: Option<String>,
    /// Stable reason for error, for localized messages.
    pub error_code: Option<PublicUrlErrorCodeValue>,
    /// Effect on passkeys after the next restart.
    pub passkey_impact: PasskeyImpactValue,
    /// Passkey relying-party ID in effect now.
    pub current_passkey_rp_id: Option<String>,
    /// Passkey relying-party ID after the next restart; null when passkeys would be off.
    pub next_passkey_rp_id: Option<String>,
    /// Users with at least one passkey; null when the count could not be read.
    pub passkey_user_count: Option<i64>,
    /// Users whose only second factor is a passkey; null when unknown.
    pub passkey_only_user_count: Option<i64>,
    /// Whether the save must set acknowledgePasskeyImpact.
    pub acknowledgement_required: bool,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What sets the listening address when it cannot be changed from Scryer.
pub enum BindPinValue {
    /// The SCRYER_BIND environment variable.
    Environment,
    /// SCRYER_BIND inside a container; its published ports decide who can reach Scryer.
    Container,
}

impl BindPinValue {
    pub fn from_application(pin: scryer_application::network_bind::BindPin) -> Self {
        match pin {
            scryer_application::network_bind::BindPin::Environment => Self::Environment,
            scryer_application::network_bind::BindPin::Container => Self::Container,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where an effective addressing value comes from.
pub enum ConfigValueSourceValue {
    /// An environment variable.
    Environment,
    /// The saved setting.
    Settings,
    /// The built-in default.
    Default,
}

impl ConfigValueSourceValue {
    pub fn from_application(value: scryer_application::public_url::ConfigValueSource) -> Self {
        use scryer_application::public_url::ConfigValueSource;
        match value {
            ConfigValueSource::Environment => Self::Environment,
            ConfigValueSource::Settings => Self::Settings,
            ConfigValueSource::Default => Self::Default,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where the running passkey relying party comes from.
pub enum PasskeyRelyingPartySourceValue {
    /// The SCRYER_WEBAUTHN_RP_ID and SCRYER_WEBAUTHN_RP_ORIGIN variables.
    Environment,
    /// Derived from the public URL because both variables were unset.
    PublicUrl,
    /// Passkeys are not configured.
    None,
}

impl PasskeyRelyingPartySourceValue {
    pub fn from_application(
        value: scryer_application::public_url::PasskeyRelyingPartySource,
    ) -> Self {
        use scryer_application::public_url::PasskeyRelyingPartySource;
        match value {
            PasskeyRelyingPartySource::Environment => Self::Environment,
            PasskeyRelyingPartySource::PublicUrl => Self::PublicUrl,
            PasskeyRelyingPartySource::None => Self::None,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What saving a public URL would do to passkeys after the next restart.
pub enum PasskeyImpactValue {
    /// Passkeys do not come from the public URL, so the change cannot affect them.
    Unaffected,
    /// The relying party stays the same.
    Unchanged,
    /// Passkeys move to a different domain; existing passkeys stop working.
    Changed,
    /// The new value cannot carry passkeys; passkeys turn off.
    Disabled,
}

impl PasskeyImpactValue {
    pub fn from_application(value: scryer_application::public_url::PasskeyImpact) -> Self {
        use scryer_application::public_url::PasskeyImpact;
        match value {
            PasskeyImpact::Unaffected => Self::Unaffected,
            PasskeyImpact::Unchanged => Self::Unchanged,
            PasskeyImpact::Changed => Self::Changed,
            PasskeyImpact::Disabled => Self::Disabled,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Stable reason a public URL is rejected, for localized messages.
pub enum PublicUrlErrorCodeValue {
    /// Not an absolute http or https URL with a host.
    InvalidUrl,
    /// The host contains a wildcard.
    WildcardHost,
    /// The URL carries a username or password.
    Credentials,
    /// The URL carries a query or fragment.
    QueryOrFragment,
    /// A path was given while the instance is served at the root.
    PathNotAllowed,
    /// The path differs from the base path the instance serves under.
    PathMismatch,
    /// SCRYER_PUBLIC_URL sets the public URL, so it cannot be changed here.
    EnvironmentLocked,
    /// A save and a reset were requested together.
    SaveAndReset,
    /// The change breaks registered passkeys and was not acknowledged.
    PasskeyAcknowledgementRequired,
}

impl PublicUrlErrorCodeValue {
    pub fn from_application(value: scryer_application::public_url::PublicUrlErrorCode) -> Self {
        use scryer_application::public_url::PublicUrlErrorCode;
        match value {
            PublicUrlErrorCode::InvalidUrl => Self::InvalidUrl,
            PublicUrlErrorCode::WildcardHost => Self::WildcardHost,
            PublicUrlErrorCode::Credentials => Self::Credentials,
            PublicUrlErrorCode::QueryOrFragment => Self::QueryOrFragment,
            PublicUrlErrorCode::PathNotAllowed => Self::PathNotAllowed,
            PublicUrlErrorCode::PathMismatch => Self::PathMismatch,
            PublicUrlErrorCode::EnvironmentLocked => Self::EnvironmentLocked,
            PublicUrlErrorCode::SaveAndReset => Self::SaveAndReset,
            PublicUrlErrorCode::PasskeyAcknowledgementRequired => {
                Self::PasskeyAcknowledgementRequired
            }
        }
    }
}

#[derive(InputObject, Clone)]
/// Subtitle language preference with optional hearing-impaired and forced flags.
pub struct SubtitleLanguagePreferenceInput {
    /// BCP 47 or provider language code.
    pub code: String,
    /// Whether only hearing-impaired subtitles are wanted. Read only when
    /// `hearingImpairedMode` is omitted: true is REQUIRE, false is EXCLUDE.
    pub hearing_impaired: Option<bool>,
    /// Whether hearing-impaired subtitles are excluded, accepted or required.
    pub hearing_impaired_mode: Option<SubtitleHearingImpairedModeValue>,
    /// Whether forced subtitles are preferred.
    pub forced: Option<bool>,
}

impl SubtitleLanguagePreferenceInput {
    /// Whether this language came from a client that sent only the old
    /// flag, set false (or omitted), and no mode: it reads as Exclude but
    /// keeps a stored Accept.
    pub fn is_legacy_exclude(&self) -> bool {
        self.hearing_impaired_mode.is_none() && self.hearing_impaired != Some(true)
    }
}

impl From<SubtitleLanguagePreferenceInput>
    for scryer_application::subtitles::wanted::SubtitleLanguagePref
{
    fn from(language: SubtitleLanguagePreferenceInput) -> Self {
        Self {
            code: language.code,
            hearing_impaired: language.hearing_impaired_mode.map(Into::into).unwrap_or_else(|| {
                scryer_application::subtitles::wanted::SubtitleHearingImpaired::from_legacy_flag(
                    language.hearing_impaired.unwrap_or(false),
                )
            }),
            forced: language.forced.unwrap_or(false),
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// When a language of a subtitle profile is wanted, given the file's audio.
pub enum SubtitleAudioConditionValue {
    /// Wanted whatever the audio.
    Any,
    /// Not wanted when the file has an audio track in this language.
    SkipWhenAudioMatches,
    /// Wanted only when the file has an audio track in this language.
    OnlyWhenAudioMatches,
}

impl From<scryer_application::subtitles::profiles::SubtitleAudioCondition>
    for SubtitleAudioConditionValue
{
    fn from(value: scryer_application::subtitles::profiles::SubtitleAudioCondition) -> Self {
        use scryer_application::subtitles::profiles::SubtitleAudioCondition as App;
        match value {
            App::Any => Self::Any,
            App::SkipWhenAudioMatches => Self::SkipWhenAudioMatches,
            App::OnlyWhenAudioMatches => Self::OnlyWhenAudioMatches,
        }
    }
}

impl From<SubtitleAudioConditionValue>
    for scryer_application::subtitles::profiles::SubtitleAudioCondition
{
    fn from(value: SubtitleAudioConditionValue) -> Self {
        match value {
            SubtitleAudioConditionValue::Any => Self::Any,
            SubtitleAudioConditionValue::SkipWhenAudioMatches => Self::SkipWhenAudioMatches,
            SubtitleAudioConditionValue::OnlyWhenAudioMatches => Self::OnlyWhenAudioMatches,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// Where a subtitle profile stops wanting further languages.
pub enum SubtitleProfileCutoffValue {
    /// Every language of the profile is wanted.
    None,
    /// Once a file has any language of the profile, no other is wanted.
    Any,
    /// Once a file has the language at `cutoffPosition`, the languages after
    /// it are not wanted.
    Item,
}

#[derive(SimpleObject, Clone)]
/// One language of a subtitle profile.
pub struct SubtitleProfileItemPayload {
    /// The language and its hearing-impaired and forced preferences.
    pub language: SubtitleLanguagePreferencePayload,
    /// When the language is wanted, given the file's audio.
    pub audio_condition: SubtitleAudioConditionValue,
}

#[derive(SimpleObject, Clone)]
/// An ordered list of wanted subtitle languages, used by libraries and titles.
pub struct SubtitleLanguageProfilePayload {
    /// Profile identity. The default profile's is `default`.
    pub id: ID,
    /// Display name.
    pub name: String,
    /// Whether this is the profile libraries use until they name another.
    pub is_default: bool,
    /// Wanted languages, in order.
    pub items: Vec<SubtitleProfileItemPayload>,
    /// Where the profile stops wanting further languages.
    pub cutoff: SubtitleProfileCutoffValue,
    /// Index into `items` of the cutoff language when `cutoff` is ITEM.
    pub cutoff_position: Option<i32>,
    /// Libraries that name this profile.
    pub library_ids: Vec<ID>,
}

impl SubtitleLanguageProfilePayload {
    pub fn from_profile(
        profile: scryer_application::subtitles::profiles::SubtitleLanguageProfile,
        library_ids: Vec<String>,
    ) -> Self {
        use scryer_application::subtitles::profiles::SubtitleProfileCutoff;
        let (cutoff, cutoff_position) = match profile.cutoff {
            SubtitleProfileCutoff::None => (SubtitleProfileCutoffValue::None, None),
            SubtitleProfileCutoff::Any => (SubtitleProfileCutoffValue::Any, None),
            SubtitleProfileCutoff::Item(position) => (
                SubtitleProfileCutoffValue::Item,
                i32::try_from(position).ok(),
            ),
        };
        Self {
            is_default: profile.is_default(),
            id: ID::from(profile.id),
            name: profile.name,
            items: profile
                .items
                .into_iter()
                .map(|item| SubtitleProfileItemPayload {
                    language: item.language.into(),
                    audio_condition: item.audio.into(),
                })
                .collect(),
            cutoff,
            cutoff_position,
            library_ids: library_ids.into_iter().map(ID::from).collect(),
        }
    }
}

#[derive(InputObject, Clone)]
/// One language of a subtitle profile.
pub struct SubtitleProfileItemInput {
    /// The language and its hearing-impaired and forced preferences.
    pub language: SubtitleLanguagePreferenceInput,
    /// When the language is wanted, given the file's audio. Omitted is ANY.
    pub audio_condition: Option<SubtitleAudioConditionValue>,
}

#[derive(InputObject, Clone)]
/// A subtitle profile's name, languages and cutoff.
pub struct SubtitleLanguageProfileInput {
    /// Display name; must be unique.
    pub name: String,
    /// Wanted languages, in order. A language listed twice is kept once.
    pub items: Vec<SubtitleProfileItemInput>,
    /// Where the profile stops wanting further languages. Omitted is NONE.
    pub cutoff: Option<SubtitleProfileCutoffValue>,
    /// Index into `items` of the cutoff language; read only when `cutoff`
    /// is ITEM.
    pub cutoff_position: Option<i32>,
}

impl From<SubtitleLanguageProfileInput>
    for scryer_application::subtitles::profiles::SubtitleProfileInput
{
    fn from(input: SubtitleLanguageProfileInput) -> Self {
        use scryer_application::subtitles::profiles::{SubtitleProfileCutoff, SubtitleProfileItem};
        let cutoff = match input.cutoff.unwrap_or(SubtitleProfileCutoffValue::None) {
            SubtitleProfileCutoffValue::None => SubtitleProfileCutoff::None,
            SubtitleProfileCutoffValue::Any => SubtitleProfileCutoff::Any,
            // A negative or missing position names no item; validation
            // refuses it as outside the profile.
            SubtitleProfileCutoffValue::Item => SubtitleProfileCutoff::Item(
                input
                    .cutoff_position
                    .and_then(|position| usize::try_from(position).ok())
                    .unwrap_or(usize::MAX),
            ),
        };
        Self {
            name: input.name,
            items: input
                .items
                .into_iter()
                .map(|item| SubtitleProfileItem {
                    language: item.language.into(),
                    audio: item.audio_condition.map(Into::into).unwrap_or_default(),
                })
                .collect(),
            cutoff,
        }
    }
}

#[derive(SimpleObject, Clone)]
/// The subtitle profile a title names, and the one it uses.
pub struct TitleSubtitleProfilePayload {
    /// Title identity.
    pub title_id: ID,
    /// The profile the title names; null when it uses its library's.
    pub assigned_profile_id: Option<ID>,
    /// The profile the title uses: its own, else its library's, else the
    /// default.
    pub effective_profile_id: ID,
}

#[derive(InputObject, Clone)]
/// Delay and routing policy for a download source.
pub struct DelayProfileInput {
    /// Existing delay-profile identity to update.
    pub id: ID,
    /// Display name of the delay profile.
    pub name: String,
    /// Usenet delay in minutes.
    pub usenet_delay_minutes: i32,
    /// Torrent delay in minutes.
    pub torrent_delay_minutes: i32,
    /// Whether Usenet releases are eligible. Defaults to enabled for existing clients.
    pub enable_usenet: Option<bool>,
    /// Whether torrent releases are eligible. Defaults to enabled for existing clients.
    pub enable_torrent: Option<bool>,
    /// Preferred protocol when both delayed sources qualify.
    pub preferred_protocol: DelayProfilePreferredProtocolValue,
    /// Minimum release age in minutes.
    pub min_age_minutes: i32,
    /// Optional score threshold that bypasses the delay.
    pub bypass_score_threshold: Option<i32>,
    /// Whether the highest-quality release bypasses its eligible delay. Defaults to disabled.
    pub bypass_if_highest_quality: Option<bool>,
    /// Facets to which the profile applies.
    pub applies_to_facets: Vec<MediaFacetValue>,
    /// Tags restricting the profile's scope.
    pub tags: Vec<String>,
    /// Libraries the profile is limited to; an empty list applies it to every library. Null keeps the libraries an existing profile already has.
    pub library_ids: Option<Vec<ID>>,
    /// Relative priority among delay profiles.
    pub priority: i32,
    /// Whether this delay profile is active.
    pub enabled: bool,
}

#[derive(InputObject, Clone)]
/// Optional media-settings values applied to a content scope.
pub struct UpdateMediaSettingsInput {
    /// Content scope receiving the settings.
    pub scope: ContentScopeValue,
    /// Optional required audio-language codes; use `original` to resolve per title.
    pub required_audio_languages: Option<Vec<String>>,
    /// Optional ordered preferred audio-language codes; an empty list clears them.
    pub preferred_audio_languages: Option<Vec<String>>,
    /// Optional audio-language codes that rank higher when present; an empty list clears them.
    pub optional_audio_languages: Option<Vec<String>>,
    /// Whether a file missing optional languages stays an upgrade target.
    pub optional_audio_languages_keep_searching: Option<bool>,
    /// Whether episodic titles use season folders.
    pub use_season_folders: Option<bool>,
    /// Optional title folder template.
    pub folder_template: Option<String>,
    /// Optional season folder template.
    pub season_folder_template: Option<String>,
    /// Optional specials folder template.
    pub specials_folder_template: Option<String>,
    /// Whether automatic renaming is enabled.
    pub rename_enabled: Option<bool>,
    /// Optional file and folder rename template.
    pub rename_template: Option<String>,
    /// Collision policy for generated paths.
    pub rename_collision_policy: Option<RenameCollisionPolicyValue>,
    /// Behavior when metadata needed for renaming is missing.
    pub rename_missing_metadata_policy: Option<RenameMissingMetadataPolicyValue>,
    /// Filler monitoring policy.
    pub filler_policy: Option<FillerPolicyValue>,
    /// Recap monitoring policy.
    pub recap_policy: Option<RecapPolicyValue>,
    /// Whether specials are monitored.
    pub monitor_specials: Option<bool>,
    /// Whether inter-season movies are monitored.
    pub inter_season_movies: Option<bool>,
    /// Whether filler movies are monitored.
    pub monitor_filler_movies: Option<bool>,
    /// Whether NFO metadata is written during import.
    pub nfo_write_on_import: Option<bool>,
    /// Whether Plex match metadata is written during import.
    pub plexmatch_write_on_import: Option<bool>,
    /// Import mode used for files in this scope.
    pub import_mode: Option<ImportModeValue>,
    /// What deleting a library file does to monitoring in this scope.
    pub after_file_delete: Option<AfterFileDeleteValue>,
    /// Whether Linux ownership and mode changes are applied.
    pub set_permissions_linux: Option<bool>,
    /// File chmod mode in numeric or accepted symbolic notation.
    pub file_chmod: Option<String>,
    /// Folder chmod mode in numeric or accepted symbolic notation.
    pub folder_chmod: Option<String>,
    /// Optional Unix group name for imported paths.
    pub chown_group: Option<String>,
    /// Availability threshold for movies without their own: `announced`,
    /// `in_cinemas` or `released`. Movie scope only.
    pub default_movie_availability: Option<String>,
    /// ISO-3166-1 alpha-2 market whose release dates are read first. Movie
    /// scope only.
    pub movie_release_market: Option<String>,
    /// Signed offset in days from the applicable release date. Movie scope only.
    pub movie_availability_delay_days: Option<i32>,
}

#[derive(InputObject, Clone)]
/// TLS certificate and private-key filesystem paths.
pub struct UpdateServiceSettingsInput {
    /// Absolute TLS certificate path. Omission preserves the saved path.
    pub tls_cert_path: Option<String>,
    /// Absolute TLS private-key path. Omission preserves the saved path.
    pub tls_key_path: Option<String>,
    /// Save a trusted-proxy override. Omission preserves the existing policy.
    pub trusted_proxy_ips: Option<Vec<String>>,
    /// Clear the saved override and use environment configuration.
    pub reset_trusted_proxy_ips: Option<bool>,
    /// Save the instance public URL. Omission preserves the saved value.
    pub public_url: Option<String>,
    /// Clear the saved public URL.
    pub reset_public_url: Option<bool>,
    /// Confirm that registered passkeys stop working after the next restart.
    /// Required when the public URL change moves or disables passkeys while
    /// any are registered.
    pub acknowledge_passkey_impact: Option<bool>,
    /// Save the listening host (an IPv4 or IPv6 address, no port); applies on
    /// the next start. Omission preserves the saved value.
    pub bind_host: Option<String>,
    /// Clear the saved listening host so the next start listens on loopback.
    pub reset_bind_host: Option<bool>,
}

#[derive(InputObject, Clone)]
/// General retention, cache, and plugin trust settings.
pub struct UpdateGeneralSettingsInput {
    /// Whether administrators may use the API explorer. Omission preserves the saved setting.
    pub api_explorer_enabled: Option<bool>,
    /// Whether surfaces that are still being finished are shown on this instance. Omission preserves the saved setting.
    pub experimental_features_enabled: Option<bool>,
    /// Facets to turn off for the whole instance; at least one must stay on. Omission preserves the saved list.
    pub disabled_facets: Option<Vec<MediaFacetValue>>,
    /// Subsystems to hide in the web app for the whole instance. Omission preserves the saved list.
    pub hidden_subsystems: Option<Vec<SubsystemValue>>,
    /// Whether this instance sends its library context to the metadata gateway for personalized discovery. Omission preserves the saved setting.
    pub personalized_discovery_enabled: Option<bool>,
    /// Country (ISO 3166-1 alpha-2) that discovery lists and watch availability are read for. Omission preserves the saved country.
    pub discovery_country: Option<String>,
    /// Whether automatic SABnzbd and NZBGet imports may ask srrdb.com to recover obfuscated filenames. Omission preserves the saved setting.
    pub srrdb_filename_recovery_enabled: Option<bool>,
    /// Whether automatic imports of Blu-ray disc folders may ask TheDiscDB which title is the film. Omission preserves the saved setting.
    pub thediscdb_lookup_enabled: Option<bool>,
    /// Whether adult content is allowed on this instance. While it is not, no user is shown adult titles and no user can opt in; choices saved earlier are kept and apply again once it is allowed. Omission preserves the saved setting.
    pub adult_content_allowed: Option<bool>,
    /// Whether Scryer announces its web address on the local network, so that the desktop transcode app can offer it. It does so only while transcoding is on. Omission preserves the saved setting.
    pub local_network_announce_enabled: Option<bool>,
    /// Whether history is retained without expiry.
    pub keep_history_forever: Option<bool>,
    /// History retention period in days when not retained forever.
    pub history_retention_days: Option<i32>,
    /// Maximum image-cache size in megabytes.
    pub image_cache_max_size_mb: Option<i32>,
    /// PEM bundle path or contents used to trust plugin HTTP certificates.
    pub plugin_http_ca_bundle_pem: Option<String>,
}

#[derive(InputObject, Clone)]
/// Automatic-backup schedule and key-management settings.
pub struct UpdateAutoBackupSettingsInput {
    /// Whether automatic backups are enabled.
    pub enabled: bool,
    /// Daily backup time in local time format.
    pub daily_time_local: String,
    /// New automatic-backup encryption key, when rotating or setting one.
    pub set_auto_backup_key: Option<String>,
    /// Whether the stored automatic-backup key should be cleared.
    pub clear_auto_backup_key: bool,
}

#[derive(InputObject, Clone)]
/// Optional custom backup destination.
pub struct UpdateBackupSettingsInput {
    /// Filesystem path used for custom backups.
    pub custom_backup_path: Option<String>,
}

#[derive(InputObject, Clone)]
/// Authentication and local-access security settings.
pub struct UpdateSecuritySettingsInput {
    /// Session lifetime in days (1–365). Omission preserves the saved instance setting.
    pub session_duration_days: Option<i32>,
    /// Whether form login is enabled.
    pub form_login_enabled: bool,
    /// Minimum accepted password length.
    pub password_min_length: i32,
    /// Whether local IPs may skip login.
    pub skip_login_for_local_ips: bool,
    /// Whether API keys are restricted to users with system-settings permission.
    pub api_keys_restrict_to_system_settings_users: Option<bool>,
    /// Whether the built-in MCP endpoint answers. Needs system-settings permission; omission preserves the saved setting.
    pub mcp_enabled: Option<bool>,
    /// Whether sensitive configuration changes require MFA step-up.
    pub mfa_require_config_step_up: bool,
    /// Whether password login requires MFA.
    pub mfa_require_password_login: bool,
    /// Whether Jellyfin login requires an enrolled authentication factor.
    pub mfa_require_jellyfin_login: Option<bool>,
    /// Whether Emby login requires an enrolled authentication factor. Omission preserves the saved setting.
    pub mfa_require_emby_login: Option<bool>,
    /// Deprecated alias for `mfaRequireJellyfinLogin`.
    #[graphql(deprecation = "Use mfaRequireJellyfinLogin.")]
    pub totp_require_jellyfin_login: Option<bool>,
    /// Deprecated alias for `mfaRequireEmbyLogin`. Omission preserves the saved setting.
    #[graphql(deprecation = "Use mfaRequireEmbyLogin.")]
    pub totp_require_emby_login: Option<bool>,
    /// Host names a request served without a login must use, beside IP
    /// addresses, localhost and the public URL host. An empty list turns the
    /// check off. Needs system-settings permission; omission preserves the saved list.
    pub local_trust_allowed_hosts: Option<Vec<String>>,
    /// Whether forwarding headers count for local trust only from a listed
    /// trusted proxy. Needs system-settings permission; omission preserves the saved setting.
    pub restrict_local_trust_to_trusted_proxies: Option<bool>,
}

#[derive(InputObject, Clone)]
/// Custom public OAuth application details. Authorization-code plus S256 PKCE is required.
pub struct CreateOAuthClientRegistrationInput {
    /// Name displayed to users during authorization.
    pub display_name: String,
    /// Exact HTTPS callback URLs permitted for this application.
    pub redirect_uris: Vec<String>,
    /// What the application is for. Omission registers a generic `CUSTOM` application.
    pub kind: Option<OAuthClientKindValue>,
}

#[derive(InputObject, Clone)]
/// Replacement details for a custom OAuth application.
pub struct UpdateOAuthClientRegistrationInput {
    /// Name displayed to users during authorization.
    pub display_name: String,
    /// Exact HTTPS callback URLs permitted for this application.
    pub redirect_uris: Vec<String>,
    /// Whether the application is active. Disabling revokes its existing grants.
    pub enabled: bool,
}

#[derive(InputObject, Clone)]
/// Subtitle acquisition, translation, and synchronization settings.
pub struct UpdateSubtitleSettingsInput {
    /// Whether subtitle processing is enabled.
    pub enabled: bool,
    /// Ordered language preferences.
    pub languages: Vec<SubtitleLanguagePreferenceInput>,
    /// Whether subtitles are downloaded automatically after import.
    pub auto_download_on_import: bool,
    /// Minimum provider score for series subtitles.
    pub minimum_score_series: i32,
    /// Minimum provider score for movie subtitles.
    pub minimum_score_movie: i32,
    /// Search interval in hours.
    pub search_interval_hours: i32,
    /// Whether AI-translated subtitles are accepted.
    pub include_ai_translated: bool,
    /// Whether machine-translated subtitles are accepted.
    pub include_machine_translated: bool,
    /// Whether subtitle synchronization is enabled.
    pub sync_enabled: bool,
    /// Synchronization threshold for series subtitles.
    pub sync_threshold_series: i32,
    /// Synchronization threshold for movie subtitles.
    pub sync_threshold_movie: i32,
    /// Maximum synchronization offset in seconds.
    pub sync_max_offset_seconds: i32,
    /// Whether image-based embedded tracks (PGS, VobSub) satisfy a wanted
    /// language. Omitted keeps the saved value.
    pub count_embedded_image_subtitles: Option<bool>,
    /// Whether subtitles Scryer chose below a full match are searched again.
    /// Omitted keeps the saved value.
    pub upgrade_enabled: Option<bool>,
    /// Days after a download during which it is searched again, 1 to 30.
    /// Omitted keeps the saved value.
    pub upgrade_window_days: Option<i32>,
    /// Whether downloaded and uploaded text subtitles are cleaned before
    /// they are written. Omitted keeps the saved value.
    pub clean_downloaded_subtitles: Option<bool>,
    /// Whether text subtitles are made from image subtitles automatically.
    /// Omitted keeps the saved value.
    pub ocr_enabled: Option<bool>,
    /// Local 24-hour `HH:MM` the nightly OCR run starts. Omitted keeps the
    /// saved value.
    pub ocr_backlog_time: Option<String>,
    /// Hours the nightly OCR run may work, 1 to 24. Omitted keeps the saved
    /// value.
    pub ocr_backlog_hours: Option<i32>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
/// What the recycle bin's free-space threshold is measured in.
pub enum RecycleBinFreeSpaceUnitValue {
    /// A share of the disk's total size, from 1 to 95.
    Percent,
    /// A fixed amount in gibibytes, from 1 to 10000000.
    Gigabytes,
}

#[derive(SimpleObject, Clone)]
/// Purging the oldest recycled items early when the recycle bin's disk runs low on free space.
pub struct RecycleBinFreeSpaceClearingPayload {
    /// Whether the oldest items are purged while the disk is under the threshold. Off by default.
    pub enabled: bool,
    /// What `value` is measured in.
    pub unit: RecycleBinFreeSpaceUnitValue,
    /// How much of the disk is kept free, in `unit`.
    pub value: i32,
}

#[derive(InputObject, Clone)]
/// The free-space clearing choice to save. All three fields are saved together.
pub struct RecycleBinFreeSpaceClearingInput {
    /// Whether the oldest items are purged while the disk is under the threshold.
    pub enabled: bool,
    /// What `value` is measured in.
    pub unit: RecycleBinFreeSpaceUnitValue,
    /// How much of the disk is kept free: 1 to 95 for `PERCENT`, 1 to 10000000 for `GIGABYTES`.
    pub value: i32,
}

#[derive(InputObject, Clone)]
/// Recycle-bin settings to save. Omitted fields keep their stored value.
pub struct UpdateRecycleBinSettingsInput {
    /// Whether deleted media is retained in the recycle bin; omit to keep the current value.
    pub enabled: Option<bool>,
    /// Absolute recycle-bin directory outside every library root; null or blank restores `.scryer-recycle` under each library root, omit to keep the current value.
    pub path: MaybeUndefined<String>,
    /// Days a recycled item is kept before it is purged, from 1 to 3650; omit to keep the current value.
    pub retention_days: Option<i32>,
    /// Purging the oldest items early when the disk runs low on free space; omit to keep the current choice.
    pub free_space: Option<RecycleBinFreeSpaceClearingInput>,
}

#[derive(InputObject, Clone)]
/// Verification depth applied to download-client completed-download copies
/// and to location operations (library moves, root changes, consolidations).
pub struct UpdateVerificationSettingsInput {
    /// Depth applied when proving a copied file before its source is touched.
    pub depth: VerificationDepthValue,
}

#[derive(InputObject, Clone)]
/// Automatic official-plugin patch update setting.
pub struct UpdatePluginAutoUpdateSettingsInput {
    /// Whether the scheduled plugin catalog refresh installs official patch updates automatically.
    pub enabled: bool,
}

#[derive(InputObject, Clone)]
/// Acquisition scheduler timing and scoring thresholds.
pub struct UpdateAcquisitionSettingsInput {
    /// Whether acquisition scheduling is enabled.
    pub enabled: bool,
    /// Deprecated and inert: accepted and ignored; nothing is read or stored.
    /// Removed in the next minor.
    #[graphql(
        deprecation = "Inert: the stored value is no longer read; removed in the next minor."
    )]
    pub upgrade_cooldown_hours: Option<i32>,
    /// Deprecated and inert: accepted and ignored; nothing is read or stored.
    /// Set `minUpgradeScoreDelta` on the quality profile instead. Removed in
    /// the next minor.
    #[graphql(
        deprecation = "Ignored: set minUpgradeScoreDelta on the quality profile through saveQualityProfileSettings. Removed in the next minor."
    )]
    pub same_tier_min_delta: Option<i32>,
    /// Deprecated and inert: accepted and ignored; nothing is read or stored.
    /// Removed in the next minor.
    #[graphql(
        deprecation = "Inert: the stored value is no longer read; removed in the next minor."
    )]
    pub cross_tier_min_delta: Option<i32>,
    /// Deprecated and inert: accepted and ignored; nothing is read or stored.
    /// Removed in the next minor.
    #[graphql(
        deprecation = "Inert: the stored value is no longer read; removed in the next minor."
    )]
    pub forced_upgrade_delta_bypass: Option<i32>,
    /// How often, in seconds, download clients are checked for failed grabs.
    pub poll_interval_seconds: i32,
    /// How often, in seconds, the catalog is walked for missing and
    /// upgradable media. Omitted by older clients, which keeps the stored
    /// value.
    pub walk_interval_seconds: Option<i32>,
    /// How much of the machine the walk may take. Omitted by older clients,
    /// which keeps the stored value.
    pub walk_intensity: Option<AcquisitionWalkIntensityValue>,
    /// Maximum long-tail scopes processed per cycle.
    pub long_tail_backfill_max_scopes_per_cycle: i32,
    /// Days between long-tail reconvergence passes.
    pub long_tail_reconverge_days: i32,
    /// Whether a torrent Scryer grabbed is failed and its release replaced after `stalledTorrentTimeoutHours` without download progress. Omitted by older clients, which keeps the stored value.
    pub stalled_torrent_recovery_enabled: Option<bool>,
    /// Hours without download progress before a torrent is failed, from 1 to 720. Omitted by older clients, which keeps the stored value.
    pub stalled_torrent_timeout_hours: Option<i32>,
    /// Deprecated and ignored: set `defaultMovieAvailability` through
    /// `updateMediaSettings` for the Movie facet. Removed in the next minor.
    #[graphql(
        deprecation = "Ignored: set defaultMovieAvailability through updateMediaSettings for the Movie facet. Removed in the next minor."
    )]
    pub default_movie_availability: Option<String>,
    /// Deprecated and ignored: set `movieReleaseMarket` through
    /// `updateMediaSettings` for the Movie facet. Removed in the next minor.
    #[graphql(
        deprecation = "Ignored: set movieReleaseMarket through updateMediaSettings for the Movie facet. Removed in the next minor."
    )]
    pub movie_release_market: Option<String>,
    /// Deprecated and ignored: set `movieAvailabilityDelayDays` through
    /// `updateMediaSettings` for the Movie facet. Removed in the next minor.
    #[graphql(
        deprecation = "Ignored: set movieAvailabilityDelayDays through updateMediaSettings for the Movie facet. Removed in the next minor."
    )]
    pub movie_availability_delay_days: Option<i32>,
}

#[derive(InputObject, Clone)]
/// Per-title scoring behavior overrides.
pub struct ScoringOverridesInput {
    /// Whether non-4K x265 releases are allowed.
    #[graphql(name = "allowX265Non4K")]
    pub allow_x265_non4k: Option<bool>,
    /// Whether Dolby Vision without a fallback is blocked.
    pub block_dv_without_fallback: Option<bool>,
    /// Whether compact encodes are preferred.
    pub prefer_compact_encodes: Option<bool>,
    /// Whether lossless audio is preferred.
    pub prefer_lossless_audio: Option<bool>,
    /// Whether upscaled releases are blocked.
    pub block_upscaled: Option<bool>,
}

#[derive(InputObject, Clone)]
/// Quality constraints and scoring rules for release selection.
pub struct QualityProfileCriteriaInput {
    /// Ordered quality-tier identifiers.
    pub quality_tiers: Vec<String>,
    /// Optional archival quality tier.
    pub archival_quality: Option<String>,
    /// Whether releases with unknown quality are allowed.
    pub allow_unknown_quality: bool,
    /// Allowed release-source identifiers.
    pub source_allowlist: Vec<String>,
    /// Blocked release-source identifiers.
    pub source_blocklist: Vec<String>,
    /// Allowed video-codec identifiers.
    pub video_codec_allowlist: Vec<String>,
    /// Blocked video-codec identifiers.
    pub video_codec_blocklist: Vec<String>,
    /// Allowed audio-codec identifiers.
    pub audio_codec_allowlist: Vec<String>,
    /// Blocked audio-codec identifiers.
    pub audio_codec_blocklist: Vec<String>,
    /// Whether Dolby Vision is allowed.
    pub dolby_vision_allowed: bool,
    /// Whether detected HDR is allowed.
    pub detected_hdr_allowed: bool,
    /// Whether remux releases are preferred.
    pub prefer_remux: bool,
    /// Whether Blu-ray disk releases are allowed.
    pub allow_bd_disk: bool,
    /// Whether upgrades above the current file are allowed.
    pub allow_upgrades: bool,
    /// Let scores decide without automatic PROPER/REPACK preference.
    /// Omission preserves the stored policy when updating a profile.
    pub ignore_proper_repack: Option<bool>,
    /// Additional scoring preferences.
    pub scoring_overrides: ScoringOverridesInput,
    /// Optional cutoff quality tier.
    pub cutoff_tier: Option<String>,
    /// Optional minimum score required to grab a release.
    pub min_score_to_grab: Option<i32>,
    /// Optional score past which same-tier upgrades stop. Omitting it keeps the
    /// stored value rather than clearing it, so a UI save cannot wipe a value
    /// set through the API before the editor exposes the field.
    pub cutoff_score: Option<i32>,
    /// Optional score a same-tier candidate must beat the current file by to
    /// count as an upgrade; must not be negative. Omitting it keeps the stored
    /// value, and sending the default (120) stores the profile as using the
    /// default.
    pub min_upgrade_score_delta: Option<i32>,
    /// Optional count of wanted episodes that must be missing before an
    /// automatic search takes a pack; at least 1. Omitting it keeps the stored
    /// value, and sending the default (2) stores the profile as using the
    /// default.
    pub min_missing_episodes_for_pack: Option<i32>,
    /// Optional percentage, 0 to 100, of a multi-season pack's monitored,
    /// aired episodes that must be exceeded by the missing ones. Omitting it
    /// keeps the stored value, and sending the default (30) stores the profile
    /// as using the default.
    pub min_missing_percent_for_series_pack: Option<i32>,
    /// Optional decision order; each step at most once. Omitting it keeps the
    /// stored order, and an empty list ranks on score alone. When sent,
    /// whether it lists `REVISION` sets `ignoreProperRepack`.
    pub decision_pipeline: Option<Vec<QualityDecisionGateValue>>,
}

#[derive(InputObject, Clone)]
/// Named quality profile definition.
pub struct QualityProfileInput {
    /// Quality profile identity.
    pub id: ID,
    /// Display name of the profile.
    pub name: String,
    /// Constraints used to accept and score releases.
    pub criteria: QualityProfileCriteriaInput,
}

#[derive(InputObject, Clone)]
/// Quality profile selection for a content scope.
pub struct QualityProfileSelectionInput {
    /// Content scope receiving the selection.
    pub scope: ContentScopeValue,
    /// Quality profile identity; null uses inherited or global behavior.
    pub profile_id: Option<ID>,
    /// Whether the scope inherits the global profile.
    pub inherit_global: bool,
}

#[derive(InputObject, Clone)]
/// Scoring-persona selection for a content scope.
pub struct FacetScoringPersonaSelectionInput {
    /// Content scope receiving the selection.
    pub scope: ContentScopeValue,
    /// Optional scoring persona override.
    pub persona: Option<ScoringPersonaValue>,
    /// Whether the scope inherits the global persona.
    pub inherit_global: bool,
}

#[derive(InputObject, Clone)]
/// Complete quality-profile and scoring-persona settings replacement.
pub struct SaveQualityProfileSettingsInput {
    /// Quality profiles to store.
    pub profiles: Vec<QualityProfileInput>,
    /// Global quality profile identity, when configured.
    pub global_profile_id: Option<ID>,
    /// Global scoring persona, when configured.
    pub global_scoring_persona: Option<ScoringPersonaValue>,
    /// Per-category quality-profile selections.
    pub category_selections: Vec<QualityProfileSelectionInput>,
    /// Per-category scoring-persona selections.
    pub category_persona_selections: Vec<FacetScoringPersonaSelectionInput>,
    /// Whether existing stored profiles and selections are replaced.
    pub replace_existing: bool,
}

#[derive(InputObject, Clone)]
/// Routing settings for one download client.
pub struct DownloadClientRoutingEntryInput {
    /// Download-client identity.
    pub client_id: ID,
    /// Whether this client participates in routing.
    pub enabled: bool,
    /// Optional category sent to the client.
    pub category: Option<String>,
    /// Priority label for recent queue items.
    pub recent_queue_priority: Option<String>,
    /// Priority label for older queue items.
    pub older_queue_priority: Option<String>,
    /// Whether completed items are removed from the client.
    pub remove_completed: bool,
    /// Whether failed items are removed from the client.
    pub remove_failed: bool,
    /// Optional seeding profile ID applied to torrents routed to this client.
    pub seeding_profile_id: Option<ID>,
}

#[derive(InputObject, Clone)]
/// Download-client routing entries for a content scope.
pub struct UpdateDownloadClientRoutingInput {
    /// Content scope receiving the routing rules.
    pub scope: ContentScopeValue,
    /// Routing entries keyed by download-client identity.
    pub entries: Vec<DownloadClientRoutingEntryInput>,
}

#[derive(InputObject, Clone)]
/// Routing settings for one indexer.
pub struct IndexerRoutingEntryInput {
    /// Indexer identity.
    pub indexer_id: ID,
    /// Whether this indexer participates in routing.
    pub enabled: bool,
    /// Indexer categories to request.
    pub categories: Vec<String>,
    /// Relative indexer priority.
    pub priority: i32,
}

#[derive(InputObject, Clone)]
/// Indexer routing entries for a content scope.
pub struct UpdateIndexerRoutingInput {
    /// Content scope receiving the routing rules.
    pub scope: ContentScopeValue,
    /// Routing entries keyed by indexer identity.
    pub entries: Vec<IndexerRoutingEntryInput>,
}
