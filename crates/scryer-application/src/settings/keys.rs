//! Shared settings scopes, keys, and defaults used across application,
//! interface, and bootstrap layers.

pub const SETTINGS_SCOPE_SYSTEM: &str = "system";
pub const SETTINGS_SCOPE_MEDIA: &str = "media";
pub const SETTINGS_SOURCE_TYPED_GRAPHQL: &str = "typed_graphql";

pub const SCORING_PERSONA_KEY: &str = "quality.scoring_persona";
pub const REQUIRED_AUDIO_LANGUAGES_KEY: &str = "audio.required_languages";
pub const SEARCH_LANGUAGES_KEY: &str = "search.languages";
pub const PREFERRED_AUDIO_LANGUAGES_KEY: &str = "audio.preferred_languages";
pub const OPTIONAL_AUDIO_LANGUAGES_KEY: &str = "audio.optional_languages";
pub const OPTIONAL_AUDIO_LANGUAGES_KEEP_SEARCHING_KEY: &str =
    "audio.optional_languages_keep_searching";
pub const TITLE_REQUIRED_AUDIO_OVERRIDE_KEY: &str = "audio.required_languages.title_override";
/// A title's own preferred audio languages, in order. Absent means the title
/// inherits its library's, then its facet's.
pub const TITLE_PREFERRED_AUDIO_OVERRIDE_KEY: &str = "audio.preferred_languages.title_override";
pub const AUDIO_PERSONA_MIGRATION_SENTINEL_KEY: &str = "audio_persona_settings_migrated";

pub const DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY: &str = "download_client.routing";
pub const LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY: &str = "nzbget.client_routing";
pub const DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY: &str = "download_client.default_category";
pub const DEFAULT_SEEDING_PROFILE_SETTING_KEY: &str = "download_client.default_seeding_profile";
/// Fewest seeders a torrent candidate may report when no seeding profile
/// resolves. Sonarr defaults every torrent indexer to 1; this is the same
/// guarantee expressed once instead of per indexer.
pub const MINIMUM_SEEDERS_FLOOR_SETTING_KEY: &str = "download_client.minimum_seeders_floor";
/// Value [`MINIMUM_SEEDERS_FLOOR_SETTING_KEY`] falls back to. Bootstrap seeds
/// the row with it and the resolver reads it when the row is missing or
/// unparseable, so losing the setting cannot silently turn the protection off.
pub const MINIMUM_SEEDERS_FLOOR_DEFAULT: i32 = 1;
/// The same number in the JSON encoding a settings row stores. Rust cannot
/// stringify a constant at compile time without a dependency, so the pair lives
/// here — one place, side by side — and `the_floor_default_json_is_the_floor_default`
/// keeps the two encodings from drifting.
pub const MINIMUM_SEEDERS_FLOOR_DEFAULT_JSON: &str = "1";
pub const LEGACY_NZBGET_CATEGORY_SETTING_KEY: &str = "nzbget.category";
pub const NZBGET_RECENT_PRIORITY_SETTING_KEY: &str = "nzbget.recent_priority";
pub const NZBGET_OLDER_PRIORITY_SETTING_KEY: &str = "nzbget.older_priority";
pub const INDEXER_ROUTING_SETTINGS_KEY: &str = "indexer.routing";
pub(crate) const INDEXER_ROUTING_MOVIE_DEFAULT_CATEGORIES: &[&str] = &["2000"];
pub(crate) const INDEXER_ROUTING_SERIES_DEFAULT_CATEGORIES: &[&str] = &["5000"];
pub(crate) const INDEXER_ROUTING_ANIME_DEFAULT_CATEGORIES: &[&str] = &["5070"];
pub const METADATA_LANGUAGE_KEY: &str = "metadata_language";
pub const TITLE_METADATA_LANGUAGE_OVERRIDE_KEY: &str = "metadata_language.title_override";
/// Every setting stored per title, under [`SETTINGS_SCOPE_SYSTEM`] with the
/// title id as its scope id. A title delete prunes these rows.
pub const TITLE_SCOPED_SETTING_KEYS: &[&str] = &[
    TITLE_REQUIRED_AUDIO_OVERRIDE_KEY,
    TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
    TITLE_METADATA_LANGUAGE_OVERRIDE_KEY,
];
pub const USE_SEASON_FOLDERS_KEY: &str = "rename.use_season_folders";
/// Per-library initial monitoring choice in the Add and Request dialogs.
pub const DEFAULT_MONITOR_TYPE_KEY: &str = "catalog.default_monitor_type";
/// Per-library tag labels every new title in the library is given.
pub const DEFAULT_TITLE_TAGS_KEY: &str = "catalog.default_title_tags";
// Country discovery is read for, set by an administrator for the whole
// instance. Read it through `discovery_country`, which holds the default.
pub const DISCOVERY_REGION_KEY: &str = "discovery.region";
// Instance-wide opt in for surfaces that are still being finished. Absent row
// means disabled, so existing installs keep the unfinished surfaces hidden.
pub const EXPERIMENTAL_FEATURES_ENABLED_KEY: &str = "ui.experimental_features_enabled";
pub const API_EXPLORER_ENABLED_KEY: &str = "ui.api_explorer_enabled";
// Facets an administrator turned off for the whole instance. Absent row or an
// empty list means every facet is on.
pub const DISABLED_FACETS_KEY: &str = "ui.disabled_facets";
// Subsystems an administrator hid in the web app for the whole instance.
// Absent row means the default below; an empty list means nothing is hidden.
pub const HIDDEN_SUBSYSTEMS_KEY: &str = "ui.hidden_subsystems";
/// The bootstrap seed for [`HIDDEN_SUBSYSTEMS_KEY`]: the stored codes of
/// `Subsystem::HIDDEN_BY_DEFAULT`. A test keeps the two equal.
pub const HIDDEN_SUBSYSTEMS_DEFAULT_JSON: &str = r#"["transcoding","post_processing","proxies"]"#;
// Instance-wide opt out for sending the library context to the metadata
// gateway. Stored in the positive sense; absent row means enabled, so existing
// installs keep personalized discovery working with no data change.
pub const DISCOVERY_PERSONALIZED_ENABLED_KEY: &str = "discovery.personalized_enabled";
// Rail-quality rollback levers. All six are unseeded: an absent row means the
// default below, so an install that never touches them gets the new behaviour,
// and an operator who hits a bad interaction can turn one rule off without a
// downgrade.
//
// Excludes mediums the library owns none of, and caps a rail's share of a
// medium at twice the library's. Absent row means enabled.
pub const DISCOVERY_MEDIUM_AFFINITY_GATE_KEY: &str = "discovery.medium_affinity_gate";
// Requires a confident, corroborated canonical genre before a genre rail claims
// an item. Absent row means enabled.
pub const DISCOVERY_GENRE_RAIL_CORROBORATION_KEY: &str = "discovery.genre_rail_corroboration";
// Requires edge, rating or popularity evidence before an item may fill a
// personalized rail. Absent row means enabled.
pub const DISCOVERY_GENRE_RAIL_CREDIBILITY_GATE_KEY: &str = "discovery.genre_rail_credibility_gate";
// "relevance" (default) orders personalized rails by SMG's blended relevance;
// "legacy" restores the pre-154 rank_score ordering.
pub const DISCOVERY_RAIL_ORDER_KEY: &str = "discovery.rail_order";
pub const DISCOVERY_RAIL_ORDER_LEGACY: &str = "legacy";
// Lets what a viewer watched lift related items in that viewer's personalized
// rails and hero. Absent row means enabled.
pub const DISCOVERY_VIEWER_WEIGHTING_KEY: &str = "discovery.viewer_weighting";
// Keeps titles with a known low rating out of the personalized and Top Rated
// rails, and poorly rated ones out of the popular and new rails. Absent row
// means enabled.
pub const DISCOVERY_RATING_FLOOR_KEY: &str = "discovery.rating_floor";
// Instance-wide opt in for asking srrdb.com to recover obfuscated filenames
// during automatic SABnzbd/NZBGet imports. Absent row means disabled, so no
// install talks to the third-party service until an administrator opts in.
pub const SRRDB_FILENAME_RECOVERY_ENABLED_KEY: &str = "imports.srrdb_filename_recovery.enabled";
// Instance-wide opt in for asking TheDiscDB which title of a Blu-ray is the
// film. Absent row means disabled, so no install talks to the third-party
// service until an administrator opts in.
pub const THEDISCDB_LOOKUP_ENABLED_KEY: &str = "imports.thediscdb_lookup.enabled";
// Whether adult content is allowed on this instance at all. Absent row means
// it is not. Allowing it shows nobody an adult title: each user still opts in.
pub const ADULT_CONTENT_ALLOWED_KEY: &str = "content.adult.allowed";
// Whether Scryer announces itself on the local network while transcoding is
// on. Absent row means it does.
pub const LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY: &str = "network.local_announce.enabled";
pub const HISTORY_KEEP_FOREVER_KEY: &str = "history.keep_forever";
pub const HISTORY_RETENTION_DAYS_KEY: &str = "history.retention_days";
pub const IMAGE_CACHE_MAX_SIZE_MB_KEY: &str = "images.cache.max_size_mb";
pub const DEFAULT_IMAGE_CACHE_MAX_SIZE_MB: i32 = 256;
pub const IMAGE_CACHE_MAX_BYTES_ENV: &str = "SCRYER_IMAGE_CACHE_MAX_BYTES";
pub const PLUGIN_HTTP_CA_BUNDLE_PEM_KEY: &str = "plugins.http.ca_bundle_pem";
pub const PLUGIN_AUTO_UPDATE_ENABLED_KEY: &str = "plugins.auto_update.enabled";
pub const AUTO_BACKUP_ENABLED_KEY: &str = "backup.auto.enabled";
pub const AUTO_BACKUP_DAILY_TIME_LOCAL_KEY: &str = "backup.auto.daily_time_local";
pub const AUTO_BACKUP_KEY_KEY: &str = "backup.auto.key";
pub const AUTO_BACKUP_DISABLED_MISSING_KEY_NOTICE_KEY: &str =
    "backup.auto.disabled_missing_key_notice";
pub const BACKUP_PATH_KEY: &str = "backup.path";
pub const AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY: &str =
    "backup.auto.post_upgrade_pending_version";
// Interpreters that run operator scripts. Absent means the conventional
// command name resolved through PATH.
pub const SCRIPT_INTERPRETER_PYTHON_KEY: &str = "scripts.interpreter.python";
pub const SCRIPT_INTERPRETER_POWERSHELL_KEY: &str = "scripts.interpreter.powershell";
pub const SCRIPT_INTERPRETER_BATCH_KEY: &str = "scripts.interpreter.batch";
pub const SCRIPT_INTERPRETER_GO_KEY: &str = "scripts.interpreter.go";
pub const FORM_LOGIN_ENABLED_KEY: &str = "auth.form_login_enabled";
pub const PASSWORD_MIN_LENGTH_KEY: &str = "auth.password_min_length";
pub const SESSION_DURATION_DAYS_KEY: &str = "auth.session_duration_days";
pub const PASSWORD_MIN_LENGTH_MIN: i64 = 8;
pub const SKIP_LOGIN_FOR_LOCAL_IPS_KEY: &str = "auth.skip_login_for_local_ips";
pub const MFA_REQUIRE_CONFIG_STEP_UP_KEY: &str = "auth.mfa.require_config_step_up";
pub const API_KEYS_RESTRICT_TO_SYSTEM_SETTINGS_USERS_KEY: &str =
    "auth.api_keys.restrict_to_system_settings_users";
/// Whether the built-in MCP endpoint answers. On by default.
pub const MCP_ENABLED_KEY: &str = "auth.mcp.enabled";
/// Overrides [`MCP_ENABLED_KEY`] while set.
pub const MCP_ENABLED_ENV: &str = "SCRYER_MCP_ENABLED";
pub const MFA_REQUIRE_PASSWORD_LOGIN_KEY: &str = "auth.mfa.require_password_login";
pub const LEGACY_TOTP_REQUIRE_CONFIG_STEP_UP_KEY: &str = "auth.totp.require_config_step_up";
pub const LEGACY_TOTP_REQUIRE_PASSWORD_LOGIN_KEY: &str = "auth.totp.require_local_login";
pub const TOTP_REQUIRE_JELLYFIN_LOGIN_KEY: &str = "auth.totp.require_jellyfin_login";
pub const TOTP_REQUIRE_EMBY_LOGIN_KEY: &str = "auth.totp.require_emby_login";
// ── Lifecycle instance gates ──────────────────────────────────────────────
// Instance-wide switches, every one of them off unless a row says otherwise.
// They are deliberately not one JSON blob: each gate authorizes a different
// blast radius, and a partially-written blob must never be able to turn a
// stronger one on. A missing row reads as off, so losing the settings table
// disarms lifecycle rather than arming it.
/// Lets the scheduled evaluator run at all. Off means no rule is evaluated and
/// nothing is recorded.
pub const LIFECYCLE_GATE_EVALUATION_KEY: &str = "lifecycle.gate.evaluation";
/// Lets candidate results reach the API.
pub const LIFECYCLE_GATE_RESULT_DISPLAY_KEY: &str = "lifecycle.gate.result_display";
/// Low and medium risk actions.
pub const LIFECYCLE_GATE_REVERSIBLE_EFFECTS_KEY: &str = "lifecycle.gate.reversible_effects";
/// High risk actions.
pub const LIFECYCLE_GATE_DESTRUCTIVE_EFFECTS_KEY: &str = "lifecycle.gate.destructive_effects";

pub const RECYCLE_BIN_ENABLED_KEY: &str = "recycle_bin.enabled";
pub const RECYCLE_BIN_PATH_KEY: &str = "recycle_bin.path";
pub const RECYCLE_BIN_RETENTION_DAYS_KEY: &str = "recycle_bin.retention_days";
/// Whether, and below how much free space, the oldest recycled items are
/// purged early. One JSON value, so the switch, unit and amount can never be
/// read from two different saves.
pub const RECYCLE_BIN_FREE_SPACE_CLEARING_KEY: &str = "recycle_bin.free_space_clearing";
pub const VERIFICATION_DEPTH_KEY: &str = "verification.depth";
/// Where the full-hash backfill job resumes (FR-047). Internal bookkeeping, not
/// an operator-facing preference: it holds the media-file id the last run
/// stopped after, and is cleared when a sweep reaches the end of the queue.
pub const FULL_HASH_BACKFILL_CURSOR_KEY: &str = "verification.full_hash_backfill.cursor";

/// When a Sonarr or Radarr import was last applied to a library in full, stored
/// with the library id as its scope id. Internal bookkeeping, not an
/// operator-facing preference: once it is there, a later import leaves the
/// monitoring of the library's own titles as it is.
pub const EXTERNAL_IMPORT_MONITORING_APPLIED_AT_KEY: &str = "external_import.monitoring_applied_at";

pub(crate) fn default_indexer_routing_categories_for_scope(scope_id: &str) -> Vec<String> {
    crate::facet_definition_by_id(scope_id)
        .map_or(&[][..], |definition| definition.default_indexer_categories)
        .iter()
        .map(|value| (*value).to_string())
        .collect()
}

pub const MOVIES_PATH_KEY: &str = "movies.path";
pub const SERIES_PATH_KEY: &str = "series.path";
pub const ANIME_PATH_KEY: &str = "anime.path";
pub const MOVIES_ROOT_FOLDERS_KEY: &str = "movies.root_folders";
pub const SERIES_ROOT_FOLDERS_KEY: &str = "series.root_folders";
pub const ANIME_ROOT_FOLDERS_KEY: &str = "anime.root_folders";

pub const TLS_CERT_PATH_KEY: &str = "tls.cert_path";
pub const TLS_KEY_PATH_KEY: &str = "tls.key_path";

pub const RENAME_ENABLED_KEY: &str = "rename.enabled";
pub const RENAME_TEMPLATE_KEY: &str = "rename.template";
pub const RENAME_TEMPLATE_MOVIE_GLOBAL_KEY: &str = "rename.template.movie.global";
pub const RENAME_TEMPLATE_SERIES_GLOBAL_KEY: &str = "rename.template.series.global";
pub const RENAME_TEMPLATE_ANIME_GLOBAL_KEY: &str = "rename.template.anime.global";
pub const FOLDER_TEMPLATE_KEY: &str = "folder.template";
pub const SEASON_FOLDER_TEMPLATE_KEY: &str = "folder.season_template";
pub const SPECIALS_FOLDER_TEMPLATE_KEY: &str = "folder.specials_template";

pub const RENAME_COLLISION_POLICY_KEY: &str = "rename.collision_policy";
pub const RENAME_COLLISION_POLICY_GLOBAL_KEY: &str = "rename.collision_policy.global";
pub const RENAME_COLLISION_POLICY_MOVIE_GLOBAL_KEY: &str = "rename.collision_policy.movie.global";
pub const RENAME_COLLISION_POLICY_SERIES_GLOBAL_KEY: &str = "rename.collision_policy.series.global";
pub const RENAME_COLLISION_POLICY_ANIME_GLOBAL_KEY: &str = "rename.collision_policy.anime.global";

pub const RENAME_MISSING_METADATA_POLICY_KEY: &str = "rename.missing_metadata_policy";
pub const RENAME_MISSING_METADATA_POLICY_GLOBAL_KEY: &str = "rename.missing_metadata_policy.global";
pub const RENAME_MISSING_METADATA_POLICY_MOVIE_GLOBAL_KEY: &str =
    "rename.missing_metadata_policy.movie.global";
pub const RENAME_MISSING_METADATA_POLICY_SERIES_GLOBAL_KEY: &str =
    "rename.missing_metadata_policy.series.global";
pub const RENAME_MISSING_METADATA_POLICY_ANIME_GLOBAL_KEY: &str =
    "rename.missing_metadata_policy.anime.global";

pub const ANIME_FILLER_POLICY_KEY: &str = "anime.filler_policy";
pub const ANIME_RECAP_POLICY_KEY: &str = "anime.recap_policy";
pub const ANIME_MONITOR_SPECIALS_KEY: &str = "anime.monitor_specials";
pub const SERIES_MONITOR_SPECIALS_KEY: &str = "series.monitor_specials";

/// The setting that decides whether a facet's titles monitor their specials
/// (season 0) when added; movies have none.
pub(crate) fn monitor_specials_key(facet: &scryer_domain::MediaFacet) -> Option<&'static str> {
    crate::facet_definition(facet).settings.monitor_specials_key
}
pub const ANIME_INTER_SEASON_MOVIES_KEY: &str = "anime.inter_season_movies";
pub const ANIME_MONITOR_FILLER_MOVIES_KEY: &str = "anime.monitor_filler_movies";

// Movie availability gate, read from the Movie facet (`scope_id = "movie"`)
// and overridable per library (`scope_id = <library id>`).
pub const MOVIE_DEFAULT_AVAILABILITY_KEY: &str = "movie.default_availability";
pub const MOVIE_RELEASE_MARKET_KEY: &str = "movie.release_market";
pub const MOVIE_AVAILABILITY_DELAY_DAYS_KEY: &str = "movie.availability_delay_days";

pub const NFO_WRITE_ON_IMPORT_MOVIE_KEY: &str = "nfo.write_on_import.movie";
pub const NFO_WRITE_ON_IMPORT_SERIES_KEY: &str = "nfo.write_on_import.series";
pub const NFO_WRITE_ON_IMPORT_ANIME_KEY: &str = "nfo.write_on_import.anime";
pub const PLEXMATCH_WRITE_ON_IMPORT_SERIES_KEY: &str = "plexmatch.write_on_import.series";
pub const PLEXMATCH_WRITE_ON_IMPORT_ANIME_KEY: &str = "plexmatch.write_on_import.anime";
pub const IMPORT_MODE_KEY: &str = "import.mode";
/// What deleting a library file does to monitoring
/// ([`scryer_domain::AfterFileDelete`]), saved per library or per facet
/// (`scope_id = <library id>` or `<facet>`). There is no global value.
pub const AFTER_FILE_DELETE_KEY: &str = "media.after_file_delete";
pub const SET_PERMISSIONS_LINUX_KEY: &str = "permissions.set_linux";
pub const FILE_CHMOD_KEY: &str = "permissions.file_chmod";
pub const FOLDER_CHMOD_KEY: &str = "permissions.folder_chmod";
pub const CHOWN_GROUP_KEY: &str = "permissions.chown_group";

pub const POST_PROCESSING_SCRIPT_MOVIE_KEY: &str = "post_processing.script.movie";
pub const POST_PROCESSING_SCRIPT_SERIES_KEY: &str = "post_processing.script.series";
pub const POST_PROCESSING_SCRIPT_ANIME_KEY: &str = "post_processing.script.anime";
pub const POST_PROCESSING_TIMEOUT_KEY: &str = "post_processing.timeout_secs";
pub const SETUP_COMPLETE_KEY: &str = "setup.complete";

pub const DEFAULT_MOVIE_LIBRARY_PATH: &str = "/data/movies";
pub const DEFAULT_SERIES_LIBRARY_PATH: &str = "/data/series";
pub const DEFAULT_ANIME_LIBRARY_PATH: &str = "/data/anime";
pub const DEFAULT_RENAME_TEMPLATE_MOVIE: &str =
    "{title} ({year}) - {quality}{?quality_profile: - {quality_profile}}.{ext}";
pub const DEFAULT_RENAME_TEMPLATE_SERIES: &str =
    "{title} - S{season:2}E{episode:2} - {quality}{?quality_profile: - {quality_profile}}.{ext}";
pub const DEFAULT_RENAME_TEMPLATE_ANIME: &str = "{title} - S{season_order:2}E{episode:2}{?absolute_episode: ({absolute_episode})}{?episode_title: - {episode_title|truncate:64}} - {quality}{?quality_profile: - {quality_profile}}.{ext}";
pub const DEFAULT_FOLDER_TEMPLATE_MOVIE: &str = "{title} ({year})";
pub const DEFAULT_FOLDER_TEMPLATE_SERIES: &str = "{title} ({year})";
pub const DEFAULT_FOLDER_TEMPLATE_ANIME: &str = "{title} ({year})";
pub const DEFAULT_SEASON_FOLDER_TEMPLATE: &str = "Season {season}";
pub const DEFAULT_SPECIALS_FOLDER_TEMPLATE: &str = "Specials";
pub const DEFAULT_RENAME_COLLISION_POLICY: &str = "skip";
pub const DEFAULT_RENAME_MISSING_METADATA_POLICY: &str = "fallback_title";
pub const DEFAULT_FILLER_POLICY: &str = "download_all";
pub const DEFAULT_RECAP_POLICY: &str = "download_all";
pub const DEFAULT_AUTO_BACKUP_DAILY_TIME_LOCAL: &str = "03:00";

#[cfg(test)]
mod tests {
    use super::{
        MINIMUM_SEEDERS_FLOOR_DEFAULT, MINIMUM_SEEDERS_FLOOR_DEFAULT_JSON,
        default_indexer_routing_categories_for_scope,
    };

    #[test]
    fn default_indexer_categories_answer_only_for_an_exact_facet_id() {
        for (scope, categories) in [
            ("movie", vec!["2000"]),
            ("series", vec!["5000"]),
            ("anime", vec!["5070"]),
            ("Movie", vec![]),
            ("tv", vec![]),
            ("", vec![]),
        ] {
            assert_eq!(
                default_indexer_routing_categories_for_scope(scope),
                categories,
                "{scope:?}"
            );
        }
    }

    #[test]
    fn the_floor_default_json_is_the_floor_default() {
        // The bootstrap seed stores the JSON form and the resolver falls back to
        // the number; if these ever disagree, a fresh install and a lost
        // settings row would enforce different floors.
        assert_eq!(
            scryer_codec::json::from_str::<i32>(MINIMUM_SEEDERS_FLOOR_DEFAULT_JSON).unwrap(),
            MINIMUM_SEEDERS_FLOOR_DEFAULT
        );
    }
}
