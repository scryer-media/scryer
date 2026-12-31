use std::sync::Arc;

use scryer_application::{
    AFTER_FILE_DELETE_KEY, ANIME_PATH_KEY, ANIME_ROOT_FOLDERS_KEY,
    API_KEYS_RESTRICT_TO_SYSTEM_SETTINGS_USERS_KEY, AUDIO_PERSONA_MIGRATION_SENTINEL_KEY,
    AUTO_BACKUP_DAILY_TIME_LOCAL_KEY, AUTO_BACKUP_ENABLED_KEY, AUTO_BACKUP_KEY_KEY,
    AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY, BACKUP_PATH_KEY, CHOWN_GROUP_KEY,
    DEFAULT_SEEDING_PROFILE_SETTING_KEY, DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY,
    DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY, FILE_CHMOD_KEY, FOLDER_CHMOD_KEY, FOLDER_TEMPLATE_KEY,
    FORM_LOGIN_ENABLED_KEY, HISTORY_KEEP_FOREVER_KEY, HISTORY_RETENTION_DAYS_KEY,
    IMAGE_CACHE_MAX_SIZE_MB_KEY, IMPORT_MODE_KEY, INDEXER_ROUTING_SETTINGS_KEY,
    LEGACY_NZBGET_CATEGORY_SETTING_KEY, LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
    LIFECYCLE_GATE_DESTRUCTIVE_EFFECTS_KEY, LIFECYCLE_GATE_EVALUATION_KEY,
    LIFECYCLE_GATE_RESULT_DISPLAY_KEY, LIFECYCLE_GATE_REVERSIBLE_EFFECTS_KEY,
    METADATA_LANGUAGE_KEY, MFA_REQUIRE_CONFIG_STEP_UP_KEY, MFA_REQUIRE_PASSWORD_LOGIN_KEY,
    MINIMUM_SEEDERS_FLOOR_DEFAULT_JSON, MINIMUM_SEEDERS_FLOOR_SETTING_KEY, MOVIES_ROOT_FOLDERS_KEY,
    NZBGET_OLDER_PRIORITY_SETTING_KEY, NZBGET_RECENT_PRIORITY_SETTING_KEY, PASSWORD_MIN_LENGTH_KEY,
    POST_PROCESSING_SCRIPT_ANIME_KEY, POST_PROCESSING_SCRIPT_MOVIE_KEY,
    POST_PROCESSING_SCRIPT_SERIES_KEY, POST_PROCESSING_TIMEOUT_KEY, QUALITY_PROFILE_CATALOG_KEY,
    QUALITY_PROFILE_ID_KEY, QUALITY_PROFILE_INHERIT_VALUE, QualityProfile,
    QualityProfileRepository, RECYCLE_BIN_ENABLED_KEY, RECYCLE_BIN_FREE_SPACE_CLEARING_KEY,
    RECYCLE_BIN_PATH_KEY, RECYCLE_BIN_RETENTION_DAYS_KEY, RENAME_COLLISION_POLICY_GLOBAL_KEY,
    RENAME_COLLISION_POLICY_KEY, RENAME_COLLISION_POLICY_MOVIE_GLOBAL_KEY, RENAME_ENABLED_KEY,
    RENAME_MISSING_METADATA_POLICY_GLOBAL_KEY, RENAME_MISSING_METADATA_POLICY_KEY,
    RENAME_MISSING_METADATA_POLICY_MOVIE_GLOBAL_KEY, RENAME_TEMPLATE_ANIME_GLOBAL_KEY,
    RENAME_TEMPLATE_KEY, RENAME_TEMPLATE_MOVIE_GLOBAL_KEY, RENAME_TEMPLATE_SERIES_GLOBAL_KEY,
    REQUEST_QUALITY_PROFILE_IDS_KEY, REQUIRED_AUDIO_LANGUAGES_KEY, SCORING_PERSONA_KEY,
    SEASON_FOLDER_TEMPLATE_KEY, SERIES_ROOT_FOLDERS_KEY, SET_PERMISSIONS_LINUX_KEY,
    SETUP_COMPLETE_KEY, SKIP_LOGIN_FOR_LOCAL_IPS_KEY, SPECIALS_FOLDER_TEMPLATE_KEY,
    TITLE_METADATA_LANGUAGE_OVERRIDE_KEY, TITLE_REQUIRED_AUDIO_OVERRIDE_KEY,
    TLS_CERT_PATH_KEY as TLS_CERT_KEY, TLS_KEY_PATH_KEY as TLS_KEY_KEY,
    TOTP_REQUIRE_EMBY_LOGIN_KEY, TOTP_REQUIRE_JELLYFIN_LOGIN_KEY, USE_SEASON_FOLDERS_KEY,
    VERIFICATION_DEPTH_KEY, builtin_4k_profile, builtin_1080p_profile, builtin_anime_profile,
    builtin_default_quality_profile,
};
pub(crate) use scryer_application::{
    MOVIES_PATH_KEY, SERIES_PATH_KEY, SETTINGS_SCOPE_MEDIA, SETTINGS_SCOPE_SYSTEM,
};
use scryer_infrastructure_configuration::settings::{
    quality_profile_store::QualityProfileStore, settings_store::SettingsStore,
};
use serde_json::{Value, json};

use crate::{
    normalize_env_option, normalize_env_option_with_legacy,
    startup_migrations::_0002_enhanced_subsync_plugin_016::ENHANCED_SUBSYNC_016_MIGRATION_STATE_KEY,
    startup_migrations::_0003_title_image_artwork_url_refresh::TITLE_IMAGE_ARTWORK_URL_REFRESH_STATE_KEY,
};

pub(crate) const SETTINGS_CATEGORY_SERVICE: &str = "service";
pub(crate) const SETTINGS_CATEGORY_MEDIA: &str = "media";
pub(crate) const SETTINGS_CATEGORY_ACQUISITION: &str = "acquisition";
pub(crate) const SETTINGS_CATEGORY_POST_PROCESSING: &str = "post_processing";
pub(crate) const SETTINGS_CATEGORY_SUBTITLES: &str = "subtitles";
pub(crate) const SETTINGS_CATEGORY_TRANSCODING: &str = "transcoding";
pub(crate) const SETTINGS_CATEGORY_GENERAL: &str = "general";
pub(crate) const SETTINGS_CATEGORY_SECURITY: &str = "security";

#[derive(Debug)]
pub(crate) struct ServiceSettingSeed {
    pub(crate) category: &'static str,
    pub(crate) scope: &'static str,
    pub(crate) key_name: &'static str,
    pub(crate) data_type: &'static str,
    pub(crate) default_value_json: &'static str,
    pub(crate) is_sensitive: bool,
}

pub(crate) fn service_setting_seeds() -> &'static [ServiceSettingSeed] {
    &[
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::FULL_HASH_BACKFILL_CURSOR_KEY,
            data_type: "object",
            default_value_json: "{\"after_id\":null}",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "nzbget.url",
            data_type: "string",
            default_value_json: "\"http://127.0.0.1:6789\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "nzbget.username",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "nzbget.password",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "nzbget.dupe_mode",
            data_type: "string",
            default_value_json: "\"SCORE\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: MOVIES_PATH_KEY,
            data_type: "string",
            default_value_json: "\"/data/movies\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: SERIES_PATH_KEY,
            data_type: "string",
            default_value_json: "\"/data/series\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: ANIME_PATH_KEY,
            data_type: "string",
            default_value_json: "\"/data/anime\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: MOVIES_ROOT_FOLDERS_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: SERIES_ROOT_FOLDERS_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: ANIME_ROOT_FOLDERS_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: RECYCLE_BIN_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        // Null keeps the per-root `.scryer-recycle` default and 7 is the
        // retention the reader already falls back to, so seeding changes
        // nothing until an operator saves a value.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: RECYCLE_BIN_PATH_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: RECYCLE_BIN_RETENTION_DAYS_KEY,
            data_type: "number",
            default_value_json: "7",
            is_sensitive: false,
        },
        // Clearing for free space is off until an operator turns it on; the
        // unit and value are the ones the reader falls back to.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: RECYCLE_BIN_FREE_SPACE_CLEARING_KEY,
            data_type: "json",
            default_value_json: r#"{"enabled":false,"unit":"percent","value":10}"#,
            is_sensitive: false,
        },
        // Import-copy verification depth (FR-042). Without a definition the
        // Settings > General control cannot save at all. Seeded `quick`, the
        // same default `resolve_verification_depth` falls back to, so a fresh
        // install reads exactly what an unseeded one does. Reseeding refreshes
        // only the definition's default: an operator who saved `full` keeps it,
        // because the effective value prefers a saved value over the default.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_MEDIA,
            key_name: VERIFICATION_DEPTH_KEY,
            data_type: "string",
            default_value_json: "\"quick\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: METADATA_LANGUAGE_KEY,
            data_type: "string",
            default_value_json: "\"eng\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: USE_SEASON_FOLDERS_KEY,
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "catalog.title_metadata_rehydration_017_state",
            data_type: "string",
            default_value_json: "\"none\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: crate::startup_migrations::_0007_emby_plugin_compatibility::MIGRATION_STATE_KEY,
            data_type: "string",
            default_value_json: "\"none\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: crate::startup_migrations::_0010_download_client_remove_failed_default::DOWNLOAD_CLIENT_REMOVE_FAILED_DEFAULT_FLIPPED_0018_STATE_KEY,
            data_type: "string",
            default_value_json: "\"none\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: crate::startup_migrations::_0013_indexer_request_accounting::INDEXER_REQUEST_ACCOUNTING_V2_STARTED_AT_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: crate::startup_migrations::_0008_title_credits_rehydration_018::TITLE_CREDITS_REHYDRATION_018_STATE_KEY,
            data_type: "string",
            default_value_json: "\"none\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: IMPORT_MODE_KEY,
            data_type: "string",
            default_value_json: "\"hardlink_or_copy\"",
            is_sensitive: false,
        },
        // Saved per library or per facet only; this value itself is not read.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: AFTER_FILE_DELETE_KEY,
            data_type: "string",
            default_value_json: "\"stop_monitoring\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: SET_PERMISSIONS_LINUX_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: FILE_CHMOD_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: FOLDER_CHMOD_KEY,
            data_type: "string",
            default_value_json: "\"755\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: CHOWN_GROUP_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        // Instance-wide opt in for surfaces that are still being finished.
        // Seeded false so existing installs keep them hidden until an
        // administrator opts in.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::EXPERIMENTAL_FEATURES_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Facets turned off for the whole instance. Seeded empty so every
        // facet stays on.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::DISABLED_FACETS_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        // Subsystems hidden in the web app for the whole instance. Seeded
        // with the ones a new install starts without; startup migration 0026
        // stores an empty list for installs in use before that default.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::HIDDEN_SUBSYSTEMS_KEY,
            data_type: "json",
            default_value_json: scryer_application::HIDDEN_SUBSYSTEMS_DEFAULT_JSON,
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::API_EXPLORER_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Instance-wide switch for sending the library context to the metadata
        // gateway. Seeded true so existing installs keep personalized
        // discovery working with no data change.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::DISCOVERY_PERSONALIZED_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        // Country discovery is read for. Seeded with the country every install
        // used before it could be chosen.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::DISCOVERY_REGION_KEY,
            data_type: "string",
            default_value_json: "\"US\"",
            is_sensitive: false,
        },
        // Instance-wide opt in for asking srrdb.com to recover obfuscated
        // filenames during automatic SABnzbd/NZBGet imports. Seeded false so no
        // install contacts the third-party service until an administrator opts
        // in.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::SRRDB_FILENAME_RECOVERY_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Instance-wide opt in for asking TheDiscDB which title of a Blu-ray
        // is the film. Seeded false so no install contacts the third-party
        // service until an administrator opts in.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::THEDISCDB_LOOKUP_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Whether adult content is allowed on this instance at all. Seeded
        // false so nobody can opt in until an administrator allows it.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::ADULT_CONTENT_ALLOWED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Whether Scryer announces itself on the local network while
        // transcoding is on.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: HISTORY_KEEP_FOREVER_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: HISTORY_RETENTION_DAYS_KEY,
            data_type: "number",
            default_value_json: "180",
            is_sensitive: false,
        },
        // Seeding this for existing installs as well as fresh ones is what
        // gives every torrent indexer Sonarr's default of 1 without a
        // per-indexer migration. Operators who want the old behaviour set it
        // to 0.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: MINIMUM_SEEDERS_FLOOR_SETTING_KEY,
            data_type: "number",
            default_value_json: MINIMUM_SEEDERS_FLOOR_DEFAULT_JSON,
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: IMAGE_CACHE_MAX_SIZE_MB_KEY,
            data_type: "number",
            default_value_json: "256",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::PLUGIN_HTTP_CA_BUNDLE_PEM_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::PLUGIN_AUTO_UPDATE_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: AUTO_BACKUP_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: AUTO_BACKUP_DAILY_TIME_LOCAL_KEY,
            data_type: "string",
            default_value_json: "\"03:00\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: AUTO_BACKUP_KEY_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: BACKUP_PATH_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::SCRIPT_INTERPRETER_PYTHON_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::SCRIPT_INTERPRETER_POWERSHELL_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::SCRIPT_INTERPRETER_BATCH_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::SCRIPT_INTERPRETER_GO_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::AUTO_BACKUP_DISABLED_MISSING_KEY_NOTICE_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: FORM_LOGIN_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::SESSION_DURATION_DAYS_KEY,
            data_type: "integer",
            default_value_json: "3",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: PASSWORD_MIN_LENGTH_KEY,
            data_type: "integer",
            default_value_json: "8",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: SKIP_LOGIN_FOR_LOCAL_IPS_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // An empty list and the restriction off leave local trust as it was.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::local_trust::ALLOWED_HOSTS_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::local_trust::RESTRICT_TO_TRUSTED_PROXIES_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: API_KEYS_RESTRICT_TO_SYSTEM_SETTINGS_USERS_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::MCP_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: MFA_REQUIRE_CONFIG_STEP_UP_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: TOTP_REQUIRE_JELLYFIN_LOGIN_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: TOTP_REQUIRE_EMBY_LOGIN_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SECURITY,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: MFA_REQUIRE_PASSWORD_LOGIN_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_TEMPLATE_MOVIE_GLOBAL_KEY,
            data_type: "string",
            default_value_json: "\"{title} ({year}) - {quality}{?quality_profile: - {quality_profile}}.{ext}\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_TEMPLATE_SERIES_GLOBAL_KEY,
            data_type: "string",
            default_value_json: "\"{title} - S{season:2}E{episode:2} - {quality}{?quality_profile: - {quality_profile}}.{ext}\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_TEMPLATE_ANIME_GLOBAL_KEY,
            data_type: "string",
            default_value_json: "\"{title} - S{season_order:2}E{episode:2}{?absolute_episode: ({absolute_episode})}{?episode_title: - {episode_title|truncate:64}} - {quality}{?quality_profile: - {quality_profile}}.{ext}\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_TEMPLATE_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: FOLDER_TEMPLATE_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: SEASON_FOLDER_TEMPLATE_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: SPECIALS_FOLDER_TEMPLATE_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_COLLISION_POLICY_GLOBAL_KEY,
            data_type: "string",
            default_value_json: "\"skip\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_COLLISION_POLICY_MOVIE_GLOBAL_KEY,
            data_type: "string",
            default_value_json: "\"skip\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_COLLISION_POLICY_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_MISSING_METADATA_POLICY_GLOBAL_KEY,
            data_type: "string",
            default_value_json: "\"fallback_title\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_MISSING_METADATA_POLICY_MOVIE_GLOBAL_KEY,
            data_type: "string",
            default_value_json: "\"fallback_title\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: RENAME_MISSING_METADATA_POLICY_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: QUALITY_PROFILE_ID_KEY,
            data_type: "string",
            // Must stay in lockstep with BUILTIN_DEFAULT_QUALITY_PROFILE_ID;
            // a guardrail test asserts the two agree.
            default_value_json: "\"1080p\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: crate::startup_migrations::_0006_quality_profile_default_1080p::QUALITY_PROFILE_DEFAULT_1080P_MIGRATION_STATE_KEY,
            data_type: "string",
            default_value_json: "\"none\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: REQUEST_QUALITY_PROFILE_IDS_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: QUALITY_PROFILE_CATALOG_KEY,
            data_type: "string",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: SCORING_PERSONA_KEY,
            data_type: "string",
            default_value_json: "\"Balanced\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: REQUIRED_AUDIO_LANGUAGES_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::SEARCH_LANGUAGES_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::PREFERRED_AUDIO_LANGUAGES_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::OPTIONAL_AUDIO_LANGUAGES_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::OPTIONAL_AUDIO_LANGUAGES_KEEP_SEARCHING_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: TITLE_METADATA_LANGUAGE_OVERRIDE_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: TITLE_REQUIRED_AUDIO_OVERRIDE_KEY,
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: AUDIO_PERSONA_MIGRATION_SENTINEL_KEY,
            data_type: "bool",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: LEGACY_NZBGET_CATEGORY_SETTING_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: NZBGET_RECENT_PRIORITY_SETTING_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: NZBGET_OLDER_PRIORITY_SETTING_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: DEFAULT_SEEDING_PROFILE_SETTING_KEY,
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
            data_type: "string",
            default_value_json: "{}",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
            data_type: "string",
            default_value_json: "{}",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: INDEXER_ROUTING_SETTINGS_KEY,
            data_type: "string",
            default_value_json: "{}",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: TLS_CERT_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: TLS_KEY_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::rate_limit_proxy_policy::TRUSTED_PROXIES_KEY,
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        // Null resolves to no saved public URL, so seeding changes nothing
        // until an administrator saves one.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::public_url::PUBLIC_URL_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        // Null resolves to the loopback default; the saved value is a host
        // only and is read before the listener binds.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::network_bind::BIND_HOST_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "encryption.master_key",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "last_run_version",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "scheduler.instance_id",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: PLEX_CLIENT_IDENTIFIER_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        // SMG (Scryer Metadata Gateway) enrollment
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.instance_id",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.client_key",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.client_cert",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.cert_expires_at",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.ca_cert",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.pq_seed",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.pq_public_key",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.pq_key_id",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.pq_enrollment_generation",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.clock_skew_notice",
            data_type: "bool",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.version_compatibility_notice",
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "smg.scryer_update_notice",
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        // Anime settings
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "anime.filler_policy",
            data_type: "string",
            default_value_json: "\"download_all\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "anime.recap_policy",
            data_type: "string",
            default_value_json: "\"skip_recap\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "anime.monitor_specials",
            data_type: "string",
            default_value_json: "\"false\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "series.monitor_specials",
            data_type: "string",
            default_value_json: "\"false\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "anime.inter_season_movies",
            data_type: "string",
            default_value_json: "\"true\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "catalog.default_monitor_type",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::DEFAULT_TITLE_TAGS_KEY,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        // Per library: when a Sonarr or Radarr import was last applied
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::EXTERNAL_IMPORT_MONITORING_APPLIED_AT_KEY,
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        // Movie availability gate, set on the Movie facet and per library
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "movie.default_availability",
            data_type: "string",
            default_value_json: "\"released\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "movie.release_market",
            data_type: "string",
            default_value_json: "\"US\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "movie.availability_delay_days",
            data_type: "number",
            default_value_json: "0",
            is_sensitive: false,
        },
        // Acquisition settings
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.enabled",
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.poll_interval_seconds",
            data_type: "number",
            default_value_json: "60",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.walk_interval_seconds",
            data_type: "number",
            default_value_json: "300",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.walk_intensity",
            data_type: "string",
            default_value_json: "\"normal\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.long_tail_backfill_max_scopes_per_cycle",
            data_type: "number",
            default_value_json: "500",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.long_tail_reconverge_days",
            data_type: "number",
            default_value_json: "0",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.stalled_torrent_recovery_enabled",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.stalled_torrent_timeout_hours",
            data_type: "number",
            default_value_json: "24",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: crate::startup_migrations::_0011_long_tail_reconverge_default::MIGRATION_STATE_KEY,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.convergence_seeded_at",
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.convergence_resume_after",
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.convergence_hot_resume_after",
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "acquisition.rss_carry_over_title_ids",
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        // NFO sidecar writing on import
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "nfo.write_on_import.movie",
            data_type: "boolean",
            default_value_json: "\"false\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "nfo.write_on_import.series",
            data_type: "boolean",
            default_value_json: "\"false\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "nfo.write_on_import.anime",
            data_type: "boolean",
            default_value_json: "\"false\"",
            is_sensitive: false,
        },
        // Plexmatch hint writing on import (series/anime only — Plex does not
        // support .plexmatch for movies)
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "plexmatch.write_on_import.series",
            data_type: "boolean",
            default_value_json: "\"false\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "plexmatch.write_on_import.anime",
            data_type: "boolean",
            default_value_json: "\"false\"",
            is_sensitive: false,
        },
        // Setup wizard
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SERVICE,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: SETUP_COMPLETE_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Post-processing scripts
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_POST_PROCESSING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: POST_PROCESSING_SCRIPT_MOVIE_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_POST_PROCESSING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: POST_PROCESSING_SCRIPT_SERIES_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_POST_PROCESSING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: POST_PROCESSING_SCRIPT_ANIME_KEY,
            data_type: "string",
            default_value_json: "\"\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_POST_PROCESSING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: POST_PROCESSING_TIMEOUT_KEY,
            data_type: "number",
            default_value_json: "1800",
            is_sensitive: false,
        },
        // ── Anime ─────────────────────────────────────────────────────
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "anime.monitor_filler_movies",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // ── Subtitles ──────────────────────────────────────────────────
        // Server-wide list provider values (an instance API key, for
        // example), one value per provider type as the scope id.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "lists.provider_config",
            data_type: "json",
            default_value_json: "{}",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "lists.provider_apps",
            data_type: "json",
            default_value_json: "null",
            is_sensitive: true,
        },
        // Public OAuth app client ids SMG issues at enrollment, one per list
        // provider it holds an app for.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "lists.anilist.client_id",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "lists.mal.client_id",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "lists.simkl.client_id",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "lists.trakt.client_id",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_ACQUISITION,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "plugins.config",
            data_type: "json",
            default_value_json: "{}",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.enabled",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.opensubtitles_api_key",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.opensubtitles_username",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.opensubtitles_password",
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.auto_download_on_import",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.minimum_score_series",
            data_type: "number",
            default_value_json: "90",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.minimum_score_movie",
            data_type: "number",
            default_value_json: "70",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.search_interval_hours",
            data_type: "number",
            default_value_json: "6",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.include_ai_translated",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.include_machine_translated",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.sync_enabled",
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.sync_threshold_series",
            data_type: "number",
            default_value_json: "99",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.sync_threshold_movie",
            data_type: "number",
            default_value_json: "98",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.sync_max_offset_seconds",
            data_type: "number",
            default_value_json: "60",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.count_embedded_image_subtitles",
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.upgrade_enabled",
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.clean_downloaded_subtitles",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.ocr_enabled",
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.ocr_backlog_time",
            data_type: "string",
            default_value_json: "\"01:00\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.ocr_backlog_hours",
            data_type: "number",
            default_value_json: "5",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: "subtitles.upgrade_window_days",
            data_type: "number",
            default_value_json: "7",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_SUBTITLES,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: ENHANCED_SUBSYNC_016_MIGRATION_STATE_KEY,
            data_type: "string",
            default_value_json: "\"none\"",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::transcoding::TRANSCODE_PAUSED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // No windows: transcoding is allowed at any time.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::transcoding::TRANSCODE_SCHEDULE_KEY,
            data_type: "json",
            default_value_json: "{\"windows\":[]}",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::transcoding::local_ffmpeg::LOCAL_FFMPEG_ENABLED_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Automatic: each library on Scryer's machine chooses its threads.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::transcoding::local_ffmpeg::LOCAL_FFMPEG_CPU_THREADS_KEY,
            data_type: "number",
            default_value_json: "null",
            is_sensitive: false,
        },
        // No managed ffmpeg until transcoding on this machine is turned on.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::transcoding::local_ffmpeg::install::MANAGED_FFMPEG_INSTALLED_KEY,
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        // Both managed programs keep themselves up to date until an
        // administrator turns that off.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::transcoding::local_ffmpeg::install::MANAGED_AUTO_UPDATE_KEY,
            data_type: "boolean",
            default_value_json: "true",
            is_sensitive: false,
        },
        // No managed worker until transcoding on this machine is turned on.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::transcoding::local_ffmpeg::install::MANAGED_WORKER_INSTALLED_KEY,
            data_type: "json",
            default_value_json: "null",
            is_sensitive: false,
        },
        // Optical imports are off until an administrator turns them on.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::optical::settings::ENABLED,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::optical::settings::EJECT_AFTER_READ,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        // Empty: Scryer reads discs on every worker that offers them.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::optical::settings::DISABLED_WORKERS,
            data_type: "json",
            default_value_json: "[]",
            is_sensitive: false,
        },
        // Null: no MakeMKV registration key is kept.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_TRANSCODING,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: scryer_application::optical::makemkv_key::SETTING,
            data_type: "string",
            default_value_json: "null",
            is_sensitive: true,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_MEDIA,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: TITLE_IMAGE_ARTWORK_URL_REFRESH_STATE_KEY,
            data_type: "string",
            default_value_json: "\"none\"",
            is_sensitive: false,
        },
        // The lifecycle gates. Every default is false, and they are seeded
        // separately rather than as one blob so a partial write can never arm
        // a gate the operator did not ask for.
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: LIFECYCLE_GATE_EVALUATION_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: LIFECYCLE_GATE_RESULT_DISPLAY_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: LIFECYCLE_GATE_REVERSIBLE_EFFECTS_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
        ServiceSettingSeed {
            category: SETTINGS_CATEGORY_GENERAL,
            scope: SETTINGS_SCOPE_SYSTEM,
            key_name: LIFECYCLE_GATE_DESTRUCTIVE_EFFECTS_KEY,
            data_type: "boolean",
            default_value_json: "false",
            is_sensitive: false,
        },
    ]
}

/// The device identifier this instance presents to Plex when members link
/// accounts. It is generated once and kept, so every link reuses one device
/// on the member's Plex account instead of adding a device per restart.
pub(crate) const PLEX_CLIENT_IDENTIFIER_KEY: &str = "lists.plex_client_identifier";

pub(crate) async fn load_or_create_plex_client_identifier(
    store: Arc<SettingsStore>,
) -> Result<String, String> {
    use scryer_application::SettingsRepository;

    let stored = SettingsRepository::get_setting_json(
        &*store,
        SETTINGS_SCOPE_SYSTEM,
        PLEX_CLIENT_IDENTIFIER_KEY,
        None,
    )
    .await
    .map_err(|error| format!("failed to read the Plex client identifier: {error}"))?;
    if let Some(existing) = stored
        .and_then(|raw| {
            scryer_codec::json::from_str::<Option<String>>(&raw)
                .ok()
                .flatten()
        })
        .filter(|value| uuid::Uuid::parse_str(value).is_ok())
    {
        return Ok(existing);
    }

    let identifier = uuid::Uuid::new_v4().to_string();
    let value_json = scryer_codec::json::to_string(&identifier)
        .map_err(|error| format!("failed to encode the Plex client identifier: {error}"))?;
    SettingsRepository::upsert_setting_json(
        &*store,
        SETTINGS_SCOPE_SYSTEM,
        PLEX_CLIENT_IDENTIFIER_KEY,
        None,
        value_json,
        "system",
        None,
    )
    .await
    .map_err(|error| format!("failed to persist the Plex client identifier: {error}"))?;
    Ok(identifier)
}

pub(crate) async fn seed_service_setting_definitions(
    database: Arc<SettingsStore>,
) -> Result<(), String> {
    let definitions: Vec<scryer_infrastructure_sql::types::SettingDefinitionSeed> =
        service_setting_seeds()
            .iter()
            .map(
                |seed| scryer_infrastructure_sql::types::SettingDefinitionSeed {
                    category: seed.category.to_string(),
                    scope: seed.scope.to_string(),
                    key_name: seed.key_name.to_string(),
                    data_type: seed.data_type.to_string(),
                    default_value_json: seed.default_value_json.to_string(),
                    is_sensitive: seed.is_sensitive,
                    validation_json: None,
                },
            )
            .collect();

    database
        .batch_ensure_setting_definitions(definitions)
        .await
        .map_err(|error| format!("failed to batch seed setting definitions: {error}"))
}

/// The legacy `SCRYER_JWT_ACCESS_TTL_SECONDS` expressed in whole days.
///
/// The setting's unit is days, so a sub-day lifetime cannot be represented
/// exactly. Rounding to the nearest day with a floor of one keeps the
/// operator's intent as closely as the setting allows rather than discarding
/// it; the range matches the 1..=365 the security settings validate.
pub(crate) fn legacy_jwt_access_ttl_days() -> Option<i64> {
    jwt_access_ttl_seconds_to_days(&normalize_env_option("SCRYER_JWT_ACCESS_TTL_SECONDS")?)
}

fn jwt_access_ttl_seconds_to_days(raw: &str) -> Option<i64> {
    let seconds = raw.parse::<i64>().ok().filter(|seconds| *seconds > 0)?;
    Some(((seconds + 43_200) / 86_400).clamp(1, 365))
}

pub(crate) async fn seed_service_settings_from_environment(
    database: Arc<SettingsStore>,
) -> Result<(), String> {
    let env_settings: Vec<(&str, &str, Option<Value>)> = vec![
        (
            SETTINGS_SCOPE_SYSTEM,
            "nzbget.url",
            normalize_env_option("SCRYER_NZBGET_URL").map(Value::String),
        ),
        (
            SETTINGS_SCOPE_SYSTEM,
            "nzbget.username",
            normalize_env_option("SCRYER_NZBGET_USERNAME").map(Value::String),
        ),
        (
            SETTINGS_SCOPE_SYSTEM,
            "nzbget.password",
            normalize_env_option("SCRYER_NZBGET_PASSWORD").map(Value::String),
        ),
        (
            SETTINGS_SCOPE_SYSTEM,
            "nzbget.dupe_mode",
            normalize_env_option_with_legacy(["SCRYER_NZBGET_DUPE_MODE", "SCRYER_NZBGET_DUPEMODE"])
                .map(|v: String| Value::String(v.to_uppercase())),
        ),
        (
            SETTINGS_SCOPE_MEDIA,
            MOVIES_PATH_KEY,
            normalize_env_option("SCRYER_MOVIES_PATH").map(Value::String),
        ),
        (
            SETTINGS_SCOPE_MEDIA,
            SERIES_PATH_KEY,
            normalize_env_option("SCRYER_SERIES_PATH").map(Value::String),
        ),
        (
            SETTINGS_SCOPE_MEDIA,
            ANIME_PATH_KEY,
            normalize_env_option("SCRYER_ANIME_PATH").map(Value::String),
        ),
        (
            SETTINGS_SCOPE_SYSTEM,
            TLS_CERT_KEY,
            normalize_env_option("SCRYER_TLS_CERT").map(Value::String),
        ),
        (
            SETTINGS_SCOPE_SYSTEM,
            TLS_KEY_KEY,
            normalize_env_option("SCRYER_TLS_KEY").map(Value::String),
        ),
        // The access lifetime used to be an environment variable in seconds and
        // is still documented as one in `.env.example`. `token_lifetime` now
        // reads only `auth.session_duration_days`, so without this an upgrade
        // silently replaces the operator's configured lifetime with the seeded
        // three-day default. Seeded like every other env setting: it loses to a
        // value the operator has since set in Settings.
        (
            SETTINGS_SCOPE_SYSTEM,
            scryer_application::SESSION_DURATION_DAYS_KEY,
            legacy_jwt_access_ttl_days().map(Value::from),
        ),
    ];

    let entries: Vec<(String, String, String, String)> = env_settings
        .into_iter()
        .filter_map(|(scope, key, value)| {
            value.map(|v| {
                (
                    scope.to_string(),
                    key.to_string(),
                    v.to_string(),
                    "env".to_string(),
                )
            })
        })
        .collect();

    if entries.is_empty() {
        return Ok(());
    }

    database
        .batch_upsert_settings_if_not_overridden(entries)
        .await
        .map_err(|error| format!("failed to batch persist env settings: {error}"))
}

/// The scopes a per-facet setting is stored under: the whole instance first,
/// then every facet.
fn instance_and_facet_scopes() -> impl Iterator<Item = Option<&'static str>> {
    std::iter::once(None).chain(
        scryer_application::facet_definitions()
            .iter()
            .map(|definition| Some(definition.id)),
    )
}

pub(crate) async fn migrate_legacy_download_client_routing_settings(
    database: Arc<SettingsStore>,
) -> Result<(), String> {
    for scope_id in instance_and_facet_scopes() {
        let scope_id_string = scope_id.map(str::to_string);
        let current = database
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
                scope_id_string.clone(),
            )
            .await
            .map_err(|error| {
                format!(
                    "failed to read {DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY} during bootstrap migration for scope {:?}: {error}",
                    scope_id
                )
            })?;

        if current
            .as_ref()
            .and_then(|record| record.value_json.as_ref())
            .is_some()
        {
            continue;
        }

        let legacy = database
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY,
                scope_id_string.clone(),
            )
            .await
            .map_err(|error| {
                format!(
                    "failed to read {LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY} during bootstrap migration for scope {:?}: {error}",
                    scope_id
                )
            })?;

        let Some(legacy_value_json) = legacy.and_then(|record| record.value_json) else {
            continue;
        };

        database
            .upsert_setting_value(
                SETTINGS_SCOPE_SYSTEM,
                DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY,
                scope_id_string,
                legacy_value_json,
                "legacy-migration",
                None,
            )
            .await
            .map_err(|error| {
                format!(
                    "failed to persist migrated {DOWNLOAD_CLIENT_ROUTING_SETTINGS_KEY} for scope {:?}: {error}",
                    scope_id
                )
            })?;
    }

    Ok(())
}

pub(crate) async fn migrate_legacy_download_client_default_category_settings(
    database: Arc<SettingsStore>,
) -> Result<(), String> {
    for scope_id in instance_and_facet_scopes() {
        let scope_id_string = scope_id.map(str::to_string);
        let current = database
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY,
                scope_id_string.clone(),
            )
            .await
            .map_err(|error| {
                format!(
                    "failed to read {DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY} during bootstrap migration for scope {:?}: {error}",
                    scope_id
                )
            })?;

        if current
            .as_ref()
            .and_then(|record| record.value_json.as_ref())
            .is_some()
        {
            continue;
        }

        let legacy = database
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                LEGACY_NZBGET_CATEGORY_SETTING_KEY,
                scope_id_string.clone(),
            )
            .await
            .map_err(|error| {
                format!(
                    "failed to read {LEGACY_NZBGET_CATEGORY_SETTING_KEY} during bootstrap migration for scope {:?}: {error}",
                    scope_id
                )
            })?;

        let Some(legacy_value_json) = legacy.and_then(|record| record.value_json) else {
            continue;
        };

        database
            .upsert_setting_value(
                SETTINGS_SCOPE_SYSTEM,
                DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY,
                scope_id_string,
                legacy_value_json,
                "legacy-migration",
                None,
            )
            .await
            .map_err(|error| {
                format!(
                    "failed to persist migrated {DOWNLOAD_CLIENT_DEFAULT_CATEGORY_SETTING_KEY} for scope {:?}: {error}",
                    scope_id
                )
            })?;
    }

    Ok(())
}

pub(crate) async fn normalize_media_path_setting(
    database: Arc<SettingsStore>,
    key_name: String,
) -> Result<(), String> {
    let media_key = key_name.clone();
    let media_path = database
        .get_setting_with_defaults(SETTINGS_SCOPE_MEDIA, media_key, None)
        .await
        .map_err(|error| {
            format!("failed to read media {key_name} setting during bootstrap: {error}")
        })?;

    if media_path
        .as_ref()
        .is_none_or(|record| record.value_json.is_none())
    {
        let system_key = key_name.clone();
        let system_record = database
            .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, system_key, None)
            .await
            .map_err(|error| {
                format!("failed to read legacy system {key_name} setting during bootstrap: {error}")
            })?;

        if let Some(system_record) = system_record
            && let Some(value_json) = system_record.value_json
        {
            let upsert_key = key_name.clone();
            database
                .upsert_setting_value(
                    SETTINGS_SCOPE_MEDIA,
                    upsert_key,
                    None,
                    value_json,
                    "legacy-migration",
                    None,
                )
                .await
                .map_err(|error| {
                    format!("failed to persist migrated media {key_name} setting: {error}")
                })?;
        }
    }

    Ok(())
}

pub(crate) async fn normalize_quality_profile_settings(
    settings: Arc<SettingsStore>,
    quality_profiles: Arc<QualityProfileStore>,
    scope_ids: Vec<String>,
) -> Result<(), String> {
    let mut profiles = quality_profiles
        .list_quality_profiles(SETTINGS_SCOPE_SYSTEM, None)
        .await
        .map_err(|error| format!("failed to list system quality profiles: {error}"))?;

    // The built-in default leads so first-profile ordering agrees with the
    // canonical default on fresh installs.
    let default_profiles = vec![
        builtin_default_quality_profile(),
        builtin_4k_profile(),
        builtin_anime_profile(),
    ];

    let (final_profiles, changed) =
        merge_default_quality_profiles(std::mem::take(&mut profiles), default_profiles);
    if changed {
        quality_profiles
            .replace_quality_profiles(SETTINGS_SCOPE_SYSTEM, None, final_profiles.clone())
            .await
            .map_err(|error| {
                format!("failed to persist default system quality profiles: {error}")
            })?;
    }

    let profile_ids = collect_profile_ids(&final_profiles);
    normalize_quality_profile_id_setting(settings.as_ref(), None, &profile_ids).await?;

    for scope_id in &scope_ids {
        normalize_quality_profile_id_setting(
            settings.as_ref(),
            Some(scope_id.as_str()),
            &profile_ids,
        )
        .await?;
    }

    if profile_ids.iter().any(|id| id == "anime") {
        seed_scope_default_if_unset(settings.as_ref(), "anime", "anime", Some("1080p")).await?;
    }

    sync_quality_profile_catalog_setting(settings.as_ref(), &final_profiles).await?;

    Ok(())
}

pub(crate) async fn sync_quality_profile_catalog_setting(
    database: &SettingsStore,
    profiles: &[QualityProfile],
) -> Result<(), String> {
    let catalog: Vec<serde_json::Value> = profiles
        .iter()
        .map(|profile| {
            let criteria = &profile.criteria;
            json!({
                "id": profile.id,
                "name": profile.name,
                "criteria": {
                    "quality_tiers": criteria.quality_tiers,
                    "archival_quality": criteria.archival_quality.clone(),
                    "allow_unknown_quality": criteria.allow_unknown_quality,
                    "source_allowlist": criteria.source_allowlist,
                    "source_blocklist": criteria.source_blocklist,
                    "video_codec_allowlist": criteria.video_codec_allowlist,
                    "video_codec_blocklist": criteria.video_codec_blocklist,
                    "audio_codec_allowlist": criteria.audio_codec_allowlist,
                    "audio_codec_blocklist": criteria.audio_codec_blocklist,
                    "atmos_preferred": criteria.atmos_preferred,
                    "dolby_vision_allowed": criteria.dolby_vision_allowed,
                    "detected_hdr_allowed": criteria.detected_hdr_allowed,
                    "prefer_remux": criteria.prefer_remux,
                    "allow_bd_disk": criteria.allow_bd_disk,
                    "allow_upgrades": criteria.allow_upgrades,
                    "prefer_dual_audio": criteria.prefer_dual_audio,
                    "required_audio_languages": criteria.required_audio_languages,
                }
            })
        })
        .collect();

    let catalog_json = scryer_codec::json::to_string(&catalog).map_err(|error| {
        format!("failed to serialize quality profile catalog for settings: {error}")
    })?;

    database
        .upsert_setting_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_CATALOG_KEY,
            None,
            catalog_json,
            "bootstrap-normalization",
            None,
        )
        .await
        .map_err(|error| {
            format!(
                "failed to persist quality profile catalog setting {}: {error}",
                QUALITY_PROFILE_CATALOG_KEY
            )
        })?;

    Ok(())
}

pub(crate) fn merge_default_quality_profiles(
    mut profiles: Vec<QualityProfile>,
    default_profiles: Vec<QualityProfile>,
) -> (Vec<QualityProfile>, bool) {
    let mut changed =
        normalize_legacy_seeded_default_quality_profiles(&mut profiles, &default_profiles);

    // Add newly introduced defaults only when every existing profile still
    // exactly matches a system default. Any customized or wizard-created
    // profile makes the catalog user-owned and leaves it untouched.
    if !profiles.is_empty() {
        let system_owned = profiles
            .iter()
            .all(|profile| default_profiles.iter().any(|default| default == profile));
        if system_owned {
            for default in &default_profiles {
                if !profiles.iter().any(|profile| profile.id == default.id) {
                    profiles.push(default.clone());
                    changed = true;
                }
            }
        }
        profiles.sort_by(|a, b| a.id.cmp(&b.id));
        return (profiles, changed);
    }

    for profile in default_profiles {
        profiles.push(profile);
    }
    changed = true;

    profiles.sort_by(|a, b| a.id.cmp(&b.id));

    if profiles.is_empty() {
        profiles.push(builtin_default_quality_profile());
        changed = true;
    }

    (profiles, changed)
}

fn normalize_legacy_seeded_default_quality_profiles(
    profiles: &mut [QualityProfile],
    default_profiles: &[QualityProfile],
) -> bool {
    let mut changed = false;

    for profile in profiles.iter_mut() {
        let Some(default_profile) = default_profiles
            .iter()
            .find(|candidate| candidate.id == profile.id)
        else {
            continue;
        };

        let legacy_profile = match profile.id.as_str() {
            "4k" => legacy_seeded_builtin_4k_profile(),
            "1080p" => legacy_seeded_builtin_1080p_profile(),
            _ => continue,
        };

        if *profile != legacy_profile {
            continue;
        }

        *profile = default_profile.clone();
        changed = true;
    }

    changed
}

fn legacy_seeded_builtin_4k_profile() -> QualityProfile {
    let mut profile = builtin_4k_profile();
    profile.criteria.atmos_preferred = true;
    profile.criteria.prefer_remux = true;
    profile
}

fn legacy_seeded_builtin_1080p_profile() -> QualityProfile {
    let mut profile = builtin_1080p_profile();
    profile.criteria.atmos_preferred = true;
    profile.criteria.prefer_remux = true;
    profile
}

pub(crate) async fn normalize_quality_profile_id_setting(
    database: &SettingsStore,
    scope_id: Option<&str>,
    valid_profile_ids: &[String],
) -> Result<(), String> {
    let scope_id_owned = scope_id.map(str::to_string);
    let scope_label = scope_id.unwrap_or("system");
    let record = database
        .get_setting_with_defaults(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            scope_id_owned,
        )
        .await
        .map_err(|error| {
            format!("failed to read {QUALITY_PROFILE_ID_KEY} for scope {scope_label}: {error}")
        })?;

    let record = match record {
        Some(record) => record,
        None => return Ok(()),
    };

    if scope_id.is_some() && record.value_json.is_none() {
        return Ok(());
    }

    let current_profile = parse_quality_profile_id(
        record
            .value_json
            .as_deref()
            .unwrap_or(record.effective_value_json.as_str()),
    );

    if scope_id.is_none() {
        // Global scope. A valid effective choice (explicit or the definition
        // default) is left alone. An unresolvable one is repaired: when the
        // canonical built-in default exists in the catalog, deleting any
        // explicit row lets reads fall back to it; when the catalog replaced
        // the built-ins (the setup wizard does), an explicit valid profile is
        // materialized instead so the effective global always names a real
        // profile.
        let resolves = current_profile
            .as_deref()
            .is_some_and(|value| valid_profile_ids.iter().any(|id| id == value));
        if resolves {
            return Ok(());
        }
        let builtin_default_available = valid_profile_ids
            .iter()
            .any(|id| id == scryer_application::BUILTIN_DEFAULT_QUALITY_PROFILE_ID);
        if record.value_json.is_some() && builtin_default_available {
            return database
                .delete_setting_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, None)
                .await
                .map_err(|error| {
                    format!("failed to clear invalid global {QUALITY_PROFILE_ID_KEY}: {error}")
                });
        }
        let repaired = if builtin_default_available {
            scryer_application::BUILTIN_DEFAULT_QUALITY_PROFILE_ID.to_string()
        } else {
            valid_profile_ids.first().cloned().unwrap_or_else(|| {
                scryer_application::BUILTIN_DEFAULT_QUALITY_PROFILE_ID.to_string()
            })
        };
        return upsert_quality_profile_setting(database, None, &repaired).await;
    }

    let next_profile = if matches!(current_profile.as_deref(), Some(value) if value == QUALITY_PROFILE_INHERIT_VALUE)
    {
        QUALITY_PROFILE_INHERIT_VALUE.to_string()
    } else if current_profile
        .as_ref()
        .is_some_and(|value| valid_profile_ids.contains(value))
    {
        current_profile.clone().unwrap()
    } else {
        QUALITY_PROFILE_INHERIT_VALUE.to_string()
    };

    let current_for_compare =
        current_profile.unwrap_or_else(|| QUALITY_PROFILE_INHERIT_VALUE.to_string());

    if current_for_compare == next_profile {
        return Ok(());
    }

    upsert_quality_profile_setting(database, scope_id.map(str::to_string), &next_profile).await
}

async fn seed_scope_default_if_unset(
    database: &SettingsStore,
    scope_id: &str,
    default_profile_id: &str,
    previous_system_default_id: Option<&str>,
) -> Result<(), String> {
    let record = database
        .get_setting_with_defaults(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            Some(scope_id.to_string()),
        )
        .await
        .map_err(|error| {
            format!("failed to read {QUALITY_PROFILE_ID_KEY} for scope {scope_id}: {error}")
        })?;

    let should_migrate_system_default = record.as_ref().is_some_and(|record| {
        record.updated_by_user_id.is_none()
            && record.source.as_deref() == Some("bootstrap-normalization")
            && record
                .value_json
                .as_deref()
                .and_then(parse_quality_profile_id)
                .as_deref()
                .is_some_and(|current| Some(current) == previous_system_default_id)
    });

    if should_migrate_system_default || record.as_ref().is_none_or(|r| r.value_json.is_none()) {
        upsert_quality_profile_setting(database, Some(scope_id.to_string()), default_profile_id)
            .await?;
    }

    Ok(())
}

pub(crate) async fn upsert_quality_profile_setting(
    database: &SettingsStore,
    scope_id: Option<String>,
    value: &str,
) -> Result<(), String> {
    database
        .upsert_setting_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            scope_id,
            value,
            "bootstrap-normalization",
            None,
        )
        .await
        .map_err(|error| {
            format!(
                "failed to persist normalized setting {}:{}: {error}",
                SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY
            )
        })?;

    Ok(())
}

pub(crate) fn collect_profile_ids(profiles: &[QualityProfile]) -> Vec<String> {
    let mut ids = Vec::new();
    for profile in profiles {
        let id = profile.id.trim();
        if id.is_empty() {
            continue;
        }

        if !ids.contains(&id.to_string()) {
            ids.push(id.to_string());
        }
    }

    if ids.is_empty() {
        ids.push(scryer_application::BUILTIN_DEFAULT_QUALITY_PROFILE_ID.to_string());
    }

    ids
}

pub(crate) fn parse_quality_profile_id(raw_value: impl AsRef<str>) -> Option<String> {
    let trimmed = raw_value.as_ref().trim();
    if trimmed.is_empty() || trimmed == "null" {
        return None;
    }

    match scryer_codec::json::from_str::<Value>(trimmed) {
        Ok(Value::String(value)) => {
            let normalized = value.trim();
            if normalized.is_empty() {
                None
            } else {
                Some(normalized.to_string())
            }
        }
        Ok(_) => None,
        Err(_) => Some(trimmed.to_string()),
    }
}

pub(crate) fn parse_migration_mode(
    raw: Option<String>,
) -> scryer_infrastructure_datastore::MigrationMode {
    match raw.as_deref() {
        Some(value) if value.eq_ignore_ascii_case("validate") => {
            scryer_infrastructure_datastore::MigrationMode::ValidateOnly
        }
        Some(value) if value.eq_ignore_ascii_case("apply") => {
            scryer_infrastructure_datastore::MigrationMode::Apply
        }
        Some(value) if value.eq_ignore_ascii_case("auto") => {
            scryer_infrastructure_datastore::MigrationMode::Apply
        }
        Some("0") => scryer_infrastructure_datastore::MigrationMode::ValidateOnly,
        Some("1") => scryer_infrastructure_datastore::MigrationMode::Apply,
        Some(value) => {
            tracing::warn!(value = value, "unknown migration mode, defaulting to apply");
            scryer_infrastructure_datastore::MigrationMode::Apply
        }
        None => scryer_infrastructure_datastore::MigrationMode::Apply,
    }
}

pub(crate) fn extract_pending_migration_ids(message: &str) -> Option<Vec<String>> {
    let (_, pending_part) = message.split_once("pending migrations: ")?;
    let pending = pending_part
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();

    if pending.is_empty() {
        None
    } else {
        Some(pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_application::SettingsRepository;
    use scryer_infrastructure_datastore::{MigrationMode, SqliteServices};

    #[test]
    fn per_facet_settings_are_read_for_the_instance_and_then_each_facet() {
        assert_eq!(
            instance_and_facet_scopes().collect::<Vec<_>>(),
            [None, Some("movie"), Some("series"), Some("anime")]
        );
    }

    async fn bootstrap_settings_store() -> (tempfile::TempDir, Arc<SettingsStore>) {
        let temp = tempfile::tempdir().expect("tempdir");
        let db_path = temp.path().join("scryer.db");
        let services = SqliteServices::new_with_mode(
            db_path.to_string_lossy().to_string(),
            MigrationMode::Apply,
        )
        .await
        .expect("sqlite services");
        let store = Arc::new(SettingsStore::new(
            services.datastore(),
            services.encryption_key_state(),
        ));
        seed_service_setting_definitions(store.clone())
            .await
            .expect("seed setting definitions");
        (temp, store)
    }

    #[test]
    fn service_setting_seeds_include_audio_persona_migration_sentinel() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == AUDIO_PERSONA_MIGRATION_SENTINEL_KEY
                && seed.data_type == "bool"
        }));
    }

    #[test]
    fn service_setting_seeds_include_scheduler_instance_id() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.category == SETTINGS_CATEGORY_SERVICE
                && seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == "scheduler.instance_id"
                && seed.data_type == "string"
                && seed.default_value_json == "null"
                && !seed.is_sensitive
        }));
    }

    #[test]
    fn service_setting_seeds_register_acquisition_convergence_keys() {
        let seeds = service_setting_seeds();
        for key in [
            "acquisition.convergence_seeded_at",
            "acquisition.convergence_resume_after",
            "acquisition.convergence_hot_resume_after",
            "acquisition.rss_carry_over_title_ids",
        ] {
            let seed = seeds
                .iter()
                .find(|seed| seed.scope == SETTINGS_SCOPE_SYSTEM && seed.key_name == key)
                .unwrap_or_else(|| panic!("missing convergence setting seed {key}"));
            assert_eq!(seed.category, SETTINGS_CATEGORY_ACQUISITION);
            assert_eq!(seed.data_type, "json");
            assert_eq!(seed.default_value_json, "null");
            assert!(!seed.is_sensitive);
        }
    }

    #[test]
    fn service_setting_seeds_register_the_arr_import_record() {
        let seeds = service_setting_seeds();
        let seed = seeds
            .iter()
            .find(|seed| {
                seed.scope == SETTINGS_SCOPE_SYSTEM
                    && seed.key_name
                        == scryer_application::EXTERNAL_IMPORT_MONITORING_APPLIED_AT_KEY
            })
            .expect("an undeclared key could not be stored");
        assert_eq!(seed.data_type, "json");
        assert_eq!(seed.default_value_json, "null");
        assert!(!seed.is_sensitive);
    }

    #[tokio::test]
    async fn every_gateway_list_client_id_setting_is_declared_and_storable() {
        let seeds = service_setting_seeds();
        let (_temp, store) = bootstrap_settings_store().await;
        for provider in scryer_application::lists::GATEWAY_LIST_CLIENT_ID_PROVIDERS {
            let key = scryer_application::lists::gateway_list_client_id_setting_key(provider);
            let seed = seeds
                .iter()
                .find(|seed| seed.scope == SETTINGS_SCOPE_SYSTEM && seed.key_name == key)
                .unwrap_or_else(|| panic!("missing list client id setting seed {key}"));
            assert_eq!(seed.data_type, "string");
            assert_eq!(seed.default_value_json, "null");
            assert!(!seed.is_sensitive, "a public client id is not a secret");

            store
                .upsert_setting_json(
                    SETTINGS_SCOPE_SYSTEM,
                    &key,
                    None,
                    json!("synthetic-client-id").to_string(),
                    "smg-enrollment",
                    None,
                )
                .await
                .unwrap_or_else(|error| panic!("{key} should be storable: {error}"));
            assert_eq!(
                store
                    .get_setting_json(SETTINGS_SCOPE_SYSTEM, &key, None)
                    .await
                    .expect("read back")
                    .as_deref(),
                Some("\"synthetic-client-id\"")
            );
        }
    }

    #[test]
    fn the_legacy_jwt_access_ttl_seeds_the_session_duration_setting() {
        // `.env.example:50` documents 86400; a day is what that means.
        assert_eq!(jwt_access_ttl_seconds_to_days("86400"), Some(1));
        assert_eq!(jwt_access_ttl_seconds_to_days(" 604800 ".trim()), Some(7));
        // Sub-day lifetimes cannot be represented; one day is the floor, not
        // the three-day seeded default.
        assert_eq!(jwt_access_ttl_seconds_to_days("3600"), Some(1));
        // Nearest whole day, and the settings range is respected.
        assert_eq!(jwt_access_ttl_seconds_to_days("129600"), Some(2));
        assert_eq!(jwt_access_ttl_seconds_to_days("999999999"), Some(365));
        // Nothing usable means nothing is seeded, so the default applies.
        assert_eq!(jwt_access_ttl_seconds_to_days("0"), None);
        assert_eq!(jwt_access_ttl_seconds_to_days("-1"), None);
        assert_eq!(jwt_access_ttl_seconds_to_days("not-a-number"), None);
    }

    #[tokio::test]
    async fn convergence_cursor_bootstrap_preserves_positions_across_reopen() {
        let temp = tempfile::tempdir().expect("tempdir");
        let db_path = temp.path().join("cursor.db").to_string_lossy().to_string();
        let services = SqliteServices::new_with_mode(db_path.clone(), MigrationMode::Apply)
            .await
            .expect("sqlite services");
        let store = Arc::new(SettingsStore::new(
            services.datastore(),
            services.encryption_key_state(),
        ));
        let hot_key = "acquisition.convergence_hot_resume_after";
        let cold_key = "acquisition.convergence_resume_after";
        // Model the upgraded installation: all previous definitions, but no hot cursor.
        let definitions = service_setting_seeds()
            .iter()
            .filter(|seed| seed.key_name != hot_key)
            .map(
                |seed| scryer_infrastructure_sql::types::SettingDefinitionSeed {
                    category: seed.category.into(),
                    scope: seed.scope.into(),
                    key_name: seed.key_name.into(),
                    data_type: seed.data_type.into(),
                    default_value_json: seed.default_value_json.into(),
                    is_sensitive: seed.is_sensitive,
                    validation_json: None,
                },
            )
            .collect();
        store
            .batch_ensure_setting_definitions(definitions)
            .await
            .unwrap();
        assert!(
            store
                .upsert_setting_json(
                    "system",
                    hot_key,
                    None,
                    json!("hot-b").to_string(),
                    "system",
                    None
                )
                .await
                .is_err()
        );
        store
            .upsert_setting_json(
                "system",
                cold_key,
                None,
                json!("cold-c").to_string(),
                "system",
                None,
            )
            .await
            .unwrap();
        seed_service_setting_definitions(store.clone())
            .await
            .unwrap();
        store
            .upsert_setting_json(
                "system",
                hot_key,
                None,
                json!("hot-b").to_string(),
                "system",
                None,
            )
            .await
            .unwrap();
        seed_service_setting_definitions(store.clone())
            .await
            .unwrap();
        drop(store);
        services.pool().close().await;
        let reopened = SqliteServices::new_with_mode(db_path, MigrationMode::Apply)
            .await
            .expect("reopen sqlite");
        let store = Arc::new(SettingsStore::new(
            reopened.datastore(),
            reopened.encryption_key_state(),
        ));
        seed_service_setting_definitions(store.clone())
            .await
            .unwrap();
        for (key, expected) in [(hot_key, "hot-b"), (cold_key, "cold-c")] {
            assert_eq!(
                store
                    .get_setting_json_explicit("system", key, None)
                    .await
                    .unwrap(),
                Some(json!(expected).to_string())
            );
        }
        reopened.pool().close().await;
    }

    #[tokio::test]
    async fn postgres_convergence_cursor_bootstrap_preserves_positions_from_env() {
        let Some(url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
        else {
            eprintln!("skipping PostgreSQL cursor test; SCRYER_TEST_POSTGRES_URL is not set");
            return;
        };
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .unwrap();
        // Match the PostgreSQL baseline types; one connection keeps
        // these temporary tables private to this test.
        for statement in [
            "CREATE TEMP TABLE settings_definitions (
                id text PRIMARY KEY, category text NOT NULL, scope text NOT NULL,
                key_name text NOT NULL, data_type text NOT NULL, default_value_json jsonb NOT NULL,
                is_sensitive boolean NOT NULL DEFAULT false, validation_json jsonb,
                created_at timestamptz NOT NULL, updated_at timestamptz NOT NULL,
                UNIQUE(category, scope, key_name)) ON COMMIT PRESERVE ROWS",
            "CREATE TEMP TABLE settings_values (
                id text PRIMARY KEY, setting_definition_id text NOT NULL, scope text NOT NULL,
                scope_id text, value_json jsonb NOT NULL, source text NOT NULL,
                updated_by_user_id text, created_at timestamptz NOT NULL,
                updated_at timestamptz NOT NULL) ON COMMIT PRESERVE ROWS",
        ] {
            sqlx::query(statement).execute(&pool).await.unwrap();
        }
        let store = Arc::new(SettingsStore::new(
            scryer_infrastructure_sql::runtime::StoreDatastore::Postgres { pool: pool.clone() },
            Arc::new(std::sync::RwLock::new(None)),
        ));
        seed_service_setting_definitions(store.clone())
            .await
            .unwrap();
        for (key, position) in [
            ("acquisition.convergence_hot_resume_after", "hot-b"),
            ("acquisition.convergence_resume_after", "cold-c"),
        ] {
            store
                .upsert_setting_json(
                    "system",
                    key,
                    None,
                    json!(position).to_string(),
                    "system",
                    None,
                )
                .await
                .unwrap();
        }
        seed_service_setting_definitions(store.clone())
            .await
            .unwrap();
        for (key, position) in [
            ("acquisition.convergence_hot_resume_after", "hot-b"),
            ("acquisition.convergence_resume_after", "cold-c"),
        ] {
            assert_eq!(
                store
                    .get_setting_json_explicit("system", key, None)
                    .await
                    .unwrap(),
                Some(json!(position).to_string())
            );
        }
        pool.close().await;
    }

    #[test]
    fn quality_profile_default_seed_matches_the_builtin_default() {
        let seed = service_setting_seeds()
            .iter()
            .find(|seed| {
                seed.scope == SETTINGS_SCOPE_SYSTEM && seed.key_name == QUALITY_PROFILE_ID_KEY
            })
            .expect("global quality profile definition should exist");
        assert_eq!(
            seed.default_value_json,
            format!(
                "\"{}\"",
                scryer_application::BUILTIN_DEFAULT_QUALITY_PROFILE_ID
            ),
            "the seeded default must stay in lockstep with the canonical built-in default"
        );
        assert_eq!(
            builtin_default_quality_profile().id,
            scryer_application::BUILTIN_DEFAULT_QUALITY_PROFILE_ID
        );
    }

    #[tokio::test]
    async fn anime_rename_template_default_migrates_without_overwriting_explicit_overrides() {
        let (_temp, store) = bootstrap_settings_store().await;
        let old_default =
            "{title} - S{season_order:2}E{episode:2} ({absolute_episode}) - {quality}.{ext}";
        store
            .batch_ensure_setting_definitions(vec![
                scryer_infrastructure_sql::types::SettingDefinitionSeed {
                    category: SETTINGS_CATEGORY_MEDIA.to_string(),
                    scope: SETTINGS_SCOPE_SYSTEM.to_string(),
                    key_name: RENAME_TEMPLATE_ANIME_GLOBAL_KEY.to_string(),
                    data_type: "string".to_string(),
                    default_value_json: serde_json::json!(old_default).to_string(),
                    is_sensitive: false,
                    validation_json: None,
                },
            ])
            .await
            .expect("seed the previous inherited default");

        seed_service_setting_definitions(store.clone())
            .await
            .expect("seed the updated default");
        let inherited = store
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                RENAME_TEMPLATE_ANIME_GLOBAL_KEY,
                None,
            )
            .await
            .expect("read inherited template")
            .expect("inherited template definition");
        assert_eq!(
            inherited.effective_value_json,
            serde_json::json!(scryer_application::DEFAULT_RENAME_TEMPLATE_ANIME).to_string()
        );

        store
            .upsert_setting_value(
                SETTINGS_SCOPE_SYSTEM,
                RENAME_TEMPLATE_ANIME_GLOBAL_KEY,
                None,
                serde_json::json!(old_default).to_string(),
                "user",
                None,
            )
            .await
            .expect("save an explicit legacy template override");
        seed_service_setting_definitions(store.clone())
            .await
            .expect("reseed definitions without touching overrides");

        let explicit = store
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                RENAME_TEMPLATE_ANIME_GLOBAL_KEY,
                None,
            )
            .await
            .expect("read explicit template")
            .expect("explicit template value");
        assert_eq!(
            explicit.effective_value_json,
            serde_json::json!(old_default).to_string()
        );
        assert_eq!(
            explicit.value_json,
            Some(serde_json::json!(old_default).to_string())
        );

        let scoped_template = "{title} - {episode_title}.{ext}";
        store
            .upsert_setting_value(
                SETTINGS_SCOPE_SYSTEM,
                RENAME_TEMPLATE_KEY,
                Some("anime".to_string()),
                serde_json::json!(scoped_template).to_string(),
                "user",
                None,
            )
            .await
            .expect("save an explicit scoped template override");
        seed_service_setting_definitions(store.clone())
            .await
            .expect("reseed definitions without touching scoped overrides");

        let scoped = store
            .get_setting_with_defaults(
                SETTINGS_SCOPE_SYSTEM,
                RENAME_TEMPLATE_KEY,
                Some("anime".to_string()),
            )
            .await
            .expect("read scoped template")
            .expect("scoped template value");
        assert_eq!(
            scoped.effective_value_json,
            serde_json::json!(scoped_template).to_string()
        );
        assert_eq!(
            scoped.value_json,
            Some(serde_json::json!(scoped_template).to_string())
        );
    }

    #[tokio::test]
    async fn normalize_deletes_a_dangling_explicit_global_profile() {
        let (_temp, store) = bootstrap_settings_store().await;
        upsert_quality_profile_setting(store.as_ref(), None, "missing-profile")
            .await
            .expect("seed dangling global profile");

        normalize_quality_profile_id_setting(
            store.as_ref(),
            None,
            &["1080p".to_string(), "4k".to_string()],
        )
        .await
        .expect("normalize global profile");

        let record = store
            .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, None)
            .await
            .expect("read global profile")
            .expect("definition exists");
        assert!(
            record.value_json.is_none(),
            "a dangling explicit global must be deleted, not rewritten"
        );
        assert_eq!(
            parse_quality_profile_id(&record.effective_value_json).as_deref(),
            Some(scryer_application::BUILTIN_DEFAULT_QUALITY_PROFILE_ID),
            "resolution falls back to the built-in default after the repair"
        );
    }

    #[tokio::test]
    async fn normalize_materializes_a_global_when_the_builtin_default_is_absent() {
        let (_temp, store) = bootstrap_settings_store().await;
        // No explicit global; the definition default (1080p) is missing from
        // this wizard-style catalog, so a valid explicit global must be
        // materialized to keep resolution working.
        normalize_quality_profile_id_setting(
            store.as_ref(),
            None,
            &["wizard-ANIME".to_string(), "wizard-MOVIE".to_string()],
        )
        .await
        .expect("normalize global profile");

        let record = store
            .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, None)
            .await
            .expect("read global profile")
            .expect("definition exists");
        assert_eq!(
            record
                .value_json
                .as_deref()
                .and_then(parse_quality_profile_id),
            Some("wizard-ANIME".to_string()),
            "an unresolvable definition default is repaired to the first catalog profile"
        );
    }

    #[tokio::test]
    async fn normalize_repairs_a_dangling_global_when_the_builtin_default_is_absent() {
        let (_temp, store) = bootstrap_settings_store().await;
        upsert_quality_profile_setting(store.as_ref(), None, "missing-profile")
            .await
            .expect("seed dangling global profile");

        normalize_quality_profile_id_setting(
            store.as_ref(),
            None,
            &["wizard-ANIME".to_string(), "wizard-MOVIE".to_string()],
        )
        .await
        .expect("normalize global profile");

        let record = store
            .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, None)
            .await
            .expect("read global profile")
            .expect("definition exists");
        assert_eq!(
            record
                .value_json
                .as_deref()
                .and_then(parse_quality_profile_id),
            Some("wizard-ANIME".to_string()),
            "deleting the row would leave the dangling definition default in charge"
        );
    }

    #[tokio::test]
    async fn normalize_preserves_a_valid_explicit_global_profile() {
        let (_temp, store) = bootstrap_settings_store().await;
        upsert_quality_profile_setting(store.as_ref(), None, "4k")
            .await
            .expect("seed explicit global profile");

        normalize_quality_profile_id_setting(
            store.as_ref(),
            None,
            &["1080p".to_string(), "4k".to_string()],
        )
        .await
        .expect("normalize global profile");

        let record = store
            .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, None)
            .await
            .expect("read global profile")
            .expect("definition exists");
        assert_eq!(
            record
                .value_json
                .as_deref()
                .and_then(parse_quality_profile_id),
            Some("4k".to_string()),
            "a valid explicit global choice is preserved"
        );
    }

    #[tokio::test]
    async fn startup_migration_state_definitions_accept_writes() {
        let keys = [
            crate::startup_migrations::_0007_emby_plugin_compatibility::MIGRATION_STATE_KEY,
            crate::startup_migrations::_0010_download_client_remove_failed_default::DOWNLOAD_CLIENT_REMOVE_FAILED_DEFAULT_FLIPPED_0018_STATE_KEY,
        ];
        for key in keys {
            let seed = service_setting_seeds()
                .iter()
                .find(|seed| seed.scope == SETTINGS_SCOPE_SYSTEM && seed.key_name == key)
                .unwrap_or_else(|| {
                    panic!("startup migration state definition should exist: {key}")
                });
            assert_eq!(seed.category, SETTINGS_CATEGORY_SERVICE);
            assert_eq!(seed.data_type, "string");
            assert_eq!(seed.default_value_json, "\"none\"");
            assert!(!seed.is_sensitive);
        }

        let (_temp, store) = bootstrap_settings_store().await;
        for key in keys {
            SettingsRepository::upsert_setting_json(
                &*store,
                SETTINGS_SCOPE_SYSTEM,
                key,
                None,
                "\"pending\"".to_string(),
                "system",
                None,
            )
            .await
            .unwrap_or_else(|error| panic!("startup migration state should persist: {error}"));
        }
    }

    /// Every optical setting has a definition, so an update is stored and
    /// reads back as written, and reseeding keeps it.
    #[tokio::test]
    async fn optical_settings_are_defined_and_saved() {
        use scryer_application::optical::settings::OpticalSettings;
        let (_temp, store) = bootstrap_settings_store().await;
        let mut defaults = OpticalSettings::default().setting_values().unwrap();
        defaults.push((
            scryer_application::optical::settings::DISABLED_WORKERS.to_owned(),
            "[]".to_owned(),
        ));
        for (key, value) in &defaults {
            let stored = store
                .get_setting_json(SETTINGS_SCOPE_SYSTEM, key, None)
                .await
                .expect("read default")
                .unwrap_or_else(|| panic!("{key} has a default"));
            assert_eq!(
                serde_json::from_str::<Value>(&stored).unwrap(),
                serde_json::from_str::<Value>(value).unwrap(),
                "{key}"
            );
        }
        let changed = OpticalSettings {
            enabled: true,
            eject_after_read: true,
        };
        let mut values = changed.setting_values().unwrap();
        values.push((
            scryer_application::optical::settings::DISABLED_WORKERS.to_owned(),
            json!(["local", "worker-2"]).to_string(),
        ));
        store
            .upsert_global_settings_json(SETTINGS_SCOPE_SYSTEM, &values, "typed_graphql", None)
            .await
            .unwrap_or_else(|error| panic!("optical settings should persist: {error}"));
        seed_service_setting_definitions(store.clone())
            .await
            .expect("reseed definitions");
        for (key, value) in &values {
            let stored = store
                .get_setting_json(SETTINGS_SCOPE_SYSTEM, key, None)
                .await
                .expect("read optical setting")
                .unwrap_or_else(|| panic!("{key} was saved"));
            assert_eq!(
                serde_json::from_str::<Value>(&stored).unwrap(),
                serde_json::from_str::<Value>(value).unwrap(),
                "{key}"
            );
        }
    }

    /// The MakeMKV registration key has a definition that seals it, and none
    /// is kept until the operator enters one.
    #[test]
    fn the_makemkv_key_definition_is_sensitive_and_empty() {
        let seed = service_setting_seeds()
            .iter()
            .find(|seed| seed.key_name == scryer_application::optical::makemkv_key::SETTING)
            .expect("the key has a definition");
        assert!(seed.is_sensitive);
        assert_eq!(seed.scope, SETTINGS_SCOPE_SYSTEM);
        assert_eq!(seed.default_value_json, "null");
    }

    /// `updateVerificationSettings` writes `media.verification.depth` through the
    /// settings store, which refuses a key with no definition. Without the seed
    /// the import-copy verification control fails with "unknown setting key".
    #[tokio::test]
    async fn verification_depth_definition_is_seeded_and_accepts_writes() {
        let seed = service_setting_seeds()
            .iter()
            .find(|seed| {
                seed.scope == SETTINGS_SCOPE_MEDIA && seed.key_name == VERIFICATION_DEPTH_KEY
            })
            .expect("verification depth definition must be registered");
        assert_eq!(seed.category, SETTINGS_CATEGORY_MEDIA);
        assert_eq!(seed.data_type, "string");
        assert_eq!(seed.default_value_json, "\"quick\"");
        assert!(!seed.is_sensitive);

        let (_temp, store) = bootstrap_settings_store().await;
        let initial = store
            .get_setting_json(SETTINGS_SCOPE_MEDIA, VERIFICATION_DEPTH_KEY, None)
            .await
            .expect("read default")
            .expect("verification depth default");
        assert_eq!(
            serde_json::from_str::<Value>(&initial).unwrap(),
            json!("quick")
        );

        for depth in ["full", "quick", "full"] {
            store
                .upsert_setting_json(
                    SETTINGS_SCOPE_MEDIA,
                    VERIFICATION_DEPTH_KEY,
                    None,
                    json!(depth).to_string(),
                    "typed_graphql",
                    None,
                )
                .await
                .unwrap_or_else(|error| panic!("verification depth should persist: {error}"));
            // Startup reseeding must keep the operator's choice.
            seed_service_setting_definitions(store.clone())
                .await
                .expect("reseed definitions");
            let actual = store
                .get_setting_json(SETTINGS_SCOPE_MEDIA, VERIFICATION_DEPTH_KEY, None)
                .await
                .expect("read depth")
                .expect("saved depth");
            assert_eq!(
                serde_json::from_str::<Value>(&actual).unwrap(),
                json!(depth)
            );
        }
    }

    async fn assert_full_hash_backfill_cursor_round_trips(store: Arc<SettingsStore>) {
        let key = scryer_application::FULL_HASH_BACKFILL_CURSOR_KEY;
        let seed = service_setting_seeds()
            .iter()
            .find(|seed| seed.scope == SETTINGS_SCOPE_SYSTEM && seed.key_name == key)
            .expect("full-hash cursor definition must be registered");
        assert_eq!(seed.data_type, "object");
        assert!(!seed.is_sensitive);
        seed_service_setting_definitions(store.clone())
            .await
            .expect("seed definitions");
        let initial = store
            .get_setting_json(SETTINGS_SCOPE_SYSTEM, key, None)
            .await
            .expect("read default")
            .expect("cursor default");
        assert_eq!(
            serde_json::from_str::<Value>(&initial).unwrap(),
            json!({"after_id": null})
        );

        for cursor in [
            json!({"after_id": "media-file-001"}),
            json!({"after_id": "media-file-250"}),
            json!({"after_id": null}),
        ] {
            store
                .upsert_setting_json(
                    SETTINGS_SCOPE_SYSTEM,
                    key,
                    None,
                    cursor.to_string(),
                    "typed_graphql",
                    None,
                )
                .await
                .expect("persist cursor");
            // Startup reseeding must preserve an interrupted run's progress.
            seed_service_setting_definitions(store.clone())
                .await
                .expect("reseed definitions");
            let actual = store
                .get_setting_json(SETTINGS_SCOPE_SYSTEM, key, None)
                .await
                .expect("read cursor")
                .expect("saved cursor");
            assert_eq!(serde_json::from_str::<Value>(&actual).unwrap(), cursor);
        }
    }

    #[tokio::test]
    async fn sqlite_full_hash_backfill_cursor_round_trips() {
        let (_temp, store) = bootstrap_settings_store().await;
        assert_full_hash_backfill_cursor_round_trips(store).await;
    }

    #[tokio::test]
    async fn postgres_full_hash_backfill_cursor_round_trips() {
        let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
        else {
            eprintln!("skipping PostgreSQL cursor test; SCRYER_TEST_POSTGRES_URL is not set");
            return;
        };
        let admin = sqlx::PgPool::connect(&raw_url)
            .await
            .expect("connect test database");
        let schema = format!("cursor_settings_{}", uuid::Uuid::new_v4().simple());
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
            .execute(&admin)
            .await
            .expect("create isolated schema");
        let mut schema_url = url::Url::parse(&raw_url).expect("test database URL");
        schema_url
            .query_pairs_mut()
            .append_pair("options", &format!("-c search_path={schema}"));

        // Capture assertion failures too, so even a failed test cleans up its schema.
        let result = tokio::spawn(async move {
            let services =
                scryer_infrastructure_datastore::postgres::PostgresServices::new_with_mode(
                    schema_url.to_string(),
                    MigrationMode::Apply,
                )
                .await
                .expect("migrate PostgreSQL fixture");
            let store = Arc::new(SettingsStore::new(
                services.datastore(),
                services.encryption_key_state(),
            ));
            assert_full_hash_backfill_cursor_round_trips(store).await;
            services.pool().close().await;
        })
        .await;
        let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
            .execute(&admin)
            .await;
        admin.close().await;
        cleanup.expect("remove isolated schema");
        result.expect("PostgreSQL cursor round trip");
    }

    #[tokio::test]
    async fn service_setting_definitions_allow_title_metadata_rehydration_state_to_persist() {
        const KEY: &str = "catalog.title_metadata_rehydration_017_state";

        let seed = service_setting_seeds()
            .iter()
            .find(|seed| seed.scope == SETTINGS_SCOPE_SYSTEM && seed.key_name == KEY)
            .expect("title metadata rehydration state definition should exist");
        assert_eq!(seed.category, SETTINGS_CATEGORY_MEDIA);
        assert_eq!(seed.data_type, "string");
        assert_eq!(seed.default_value_json, "\"none\"");
        assert!(!seed.is_sensitive);

        let (_temp, store) = bootstrap_settings_store().await;
        SettingsRepository::upsert_setting_json(
            &*store,
            SETTINGS_SCOPE_SYSTEM,
            KEY,
            None,
            "\"pending\"".to_string(),
            "system",
            None,
        )
        .await
        .expect("title metadata rehydration state should persist");
    }

    #[tokio::test]
    async fn service_setting_definitions_allow_title_credits_rehydration_state_to_persist() {
        const KEY: &str =
            crate::startup_migrations::_0008_title_credits_rehydration_018::TITLE_CREDITS_REHYDRATION_018_STATE_KEY;

        let seed = service_setting_seeds()
            .iter()
            .find(|seed| seed.scope == SETTINGS_SCOPE_SYSTEM && seed.key_name == KEY)
            .expect("title credits rehydration state definition should exist");
        assert_eq!(seed.category, SETTINGS_CATEGORY_MEDIA);
        assert_eq!(seed.data_type, "string");
        assert_eq!(seed.default_value_json, "\"none\"");
        assert!(!seed.is_sensitive);

        let (_temp, store) = bootstrap_settings_store().await;
        SettingsRepository::upsert_setting_json(
            &*store,
            SETTINGS_SCOPE_SYSTEM,
            KEY,
            None,
            "\"pending\"".to_string(),
            "system",
            None,
        )
        .await
        .expect("title credits rehydration state should persist");
    }

    #[tokio::test]
    async fn plex_client_identifier_is_generated_once_and_reused() {
        let (_temp, store) = bootstrap_settings_store().await;

        let first = load_or_create_plex_client_identifier(store.clone())
            .await
            .expect("identifier is created");
        assert!(uuid::Uuid::parse_str(&first).is_ok());
        let again = load_or_create_plex_client_identifier(store.clone())
            .await
            .expect("identifier is reused");
        assert_eq!(again, first);

        // A value that cannot be presented to Plex is replaced, then kept.
        SettingsRepository::upsert_setting_json(
            &*store,
            SETTINGS_SCOPE_SYSTEM,
            PLEX_CLIENT_IDENTIFIER_KEY,
            None,
            "\"not a device id\"".to_string(),
            "system",
            None,
        )
        .await
        .expect("fixture value persists");
        let replaced = load_or_create_plex_client_identifier(store.clone())
            .await
            .expect("identifier is replaced");
        assert_ne!(replaced, first);
        assert!(uuid::Uuid::parse_str(&replaced).is_ok());
        assert_eq!(
            load_or_create_plex_client_identifier(store)
                .await
                .expect("replacement is reused"),
            replaced
        );
    }

    #[tokio::test]
    async fn service_setting_definitions_allow_scheduler_instance_id_to_persist() {
        let (_temp, store) = bootstrap_settings_store().await;

        SettingsRepository::upsert_setting_json(
            &*store,
            SETTINGS_SCOPE_SYSTEM,
            "scheduler.instance_id",
            None,
            "\"scheduler-seed\"".to_string(),
            "system",
            None,
        )
        .await
        .expect("scheduler instance id should persist");

        let stored = SettingsRepository::get_setting_json(
            &*store,
            SETTINGS_SCOPE_SYSTEM,
            "scheduler.instance_id",
            None,
        )
        .await
        .expect("scheduler instance id should load");
        assert_eq!(stored.as_deref(), Some("\"scheduler-seed\""));
    }

    #[test]
    fn service_setting_seeds_include_title_image_artwork_url_refresh_state() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.category == SETTINGS_CATEGORY_MEDIA
                && seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == TITLE_IMAGE_ARTWORK_URL_REFRESH_STATE_KEY
                && seed.data_type == "string"
                && seed.default_value_json == "\"none\""
                && !seed.is_sensitive
        }));
    }

    /// Every lifecycle gate ships disarmed. This is the one seed list where a
    /// wrong default is not a cosmetic bug: a `true` here would arm an
    /// instance-wide capability on upgrade without anyone asking for it.
    #[test]
    fn every_lifecycle_gate_is_seeded_and_defaults_to_off() {
        for key_name in [
            LIFECYCLE_GATE_EVALUATION_KEY,
            LIFECYCLE_GATE_RESULT_DISPLAY_KEY,
            LIFECYCLE_GATE_REVERSIBLE_EFFECTS_KEY,
            LIFECYCLE_GATE_DESTRUCTIVE_EFFECTS_KEY,
        ] {
            assert!(
                service_setting_seeds().iter().any(|seed| {
                    seed.scope == SETTINGS_SCOPE_SYSTEM
                        && seed.key_name == key_name
                        && seed.data_type == "boolean"
                        && seed.default_value_json == "false"
                        && !seed.is_sensitive
                }),
                "{key_name} must be registered and default to false"
            );
        }
    }

    #[test]
    fn service_setting_seeds_include_movie_availability_defaults() {
        for (key, data_type, default_value) in [
            ("movie.default_availability", "string", "\"released\""),
            ("movie.release_market", "string", "\"US\""),
            ("movie.availability_delay_days", "number", "0"),
        ] {
            assert!(
                service_setting_seeds().iter().any(|seed| {
                    seed.category == SETTINGS_CATEGORY_MEDIA
                        && seed.scope == SETTINGS_SCOPE_SYSTEM
                        && seed.key_name == key
                        && seed.data_type == data_type
                        && seed.default_value_json == default_value
                        && !seed.is_sensitive
                }),
                "missing movie availability definition: {key}"
            );
        }
        assert!(
            !service_setting_seeds()
                .iter()
                .any(|seed| seed.key_name.starts_with("acquisition.")
                    && seed.key_name.contains("movie")),
            "the acquisition movie availability keys are retired"
        );
    }

    #[test]
    fn the_audio_language_priority_key_is_retired() {
        // The quality profile's decision order replaced it; a row left behind
        // by an earlier build is never read.
        assert!(
            !service_setting_seeds()
                .iter()
                .any(|seed| seed.key_name == "audio.language_priority"),
            "audio.language_priority must not be registered"
        );
    }

    #[test]
    fn service_setting_seeds_include_metadata_language() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == METADATA_LANGUAGE_KEY
                && seed.data_type == "string"
                && seed.default_value_json == "\"eng\""
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == TITLE_METADATA_LANGUAGE_OVERRIDE_KEY
                && seed.data_type == "string"
                && seed.default_value_json == "null"
        }));
    }

    #[test]
    fn service_setting_seeds_include_instance_feature_switch_defaults() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::EXPERIMENTAL_FEATURES_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
                && !seed.is_sensitive
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::DISCOVERY_PERSONALIZED_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "true"
                && !seed.is_sensitive
        }));
    }

    #[test]
    fn the_discovery_country_seed_is_the_default_country() {
        let default_json = format!(
            "\"{}\"",
            scryer_application::DiscoveryCountry::default().as_str()
        );
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.category == SETTINGS_CATEGORY_GENERAL
                && seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::DISCOVERY_REGION_KEY
                && seed.data_type == "string"
                && seed.default_value_json == default_json
                && !seed.is_sensitive
        }));
    }

    #[test]
    fn service_setting_seeds_announce_scryer_on_the_local_network() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.key_name == scryer_application::LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "true"
        }));
    }

    #[test]
    fn service_setting_seeds_do_not_allow_adult_content() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.category == SETTINGS_CATEGORY_GENERAL
                && seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::ADULT_CONTENT_ALLOWED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
                && !seed.is_sensitive
        }));
    }

    #[test]
    fn service_setting_seeds_include_thediscdb_lookup_default() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.category == SETTINGS_CATEGORY_GENERAL
                && seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::THEDISCDB_LOOKUP_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
                && !seed.is_sensitive
        }));
    }

    #[test]
    fn service_setting_seeds_include_srrdb_filename_recovery_default() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.category == SETTINGS_CATEGORY_GENERAL
                && seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::SRRDB_FILENAME_RECOVERY_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
                && !seed.is_sensitive
        }));
    }

    #[test]
    fn service_setting_seeds_include_history_retention_defaults() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == HISTORY_KEEP_FOREVER_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == HISTORY_RETENTION_DAYS_KEY
                && seed.data_type == "number"
                && seed.default_value_json == "180"
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == IMAGE_CACHE_MAX_SIZE_MB_KEY
                && seed.data_type == "number"
                && seed.default_value_json == "256"
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::PLUGIN_HTTP_CA_BUNDLE_PEM_KEY
                && seed.data_type == "string"
                && seed.default_value_json == "\"\""
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::PLUGIN_AUTO_UPDATE_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
                && !seed.is_sensitive
        }));
        for key_name in [
            scryer_application::SCRIPT_INTERPRETER_PYTHON_KEY,
            scryer_application::SCRIPT_INTERPRETER_POWERSHELL_KEY,
            scryer_application::SCRIPT_INTERPRETER_BATCH_KEY,
            scryer_application::SCRIPT_INTERPRETER_GO_KEY,
        ] {
            assert!(
                service_setting_seeds().iter().any(|seed| {
                    seed.scope == SETTINGS_SCOPE_SYSTEM
                        && seed.key_name == key_name
                        && seed.data_type == "string"
                        && seed.default_value_json == "null"
                        && !seed.is_sensitive
                }),
                "{key_name} is seeded as an unset string"
            );
        }
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == AUTO_BACKUP_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == AUTO_BACKUP_DAILY_TIME_LOCAL_KEY
                && seed.data_type == "string"
                && seed.default_value_json
                    == format!(
                        "\"{}\"",
                        scryer_application::DEFAULT_AUTO_BACKUP_DAILY_TIME_LOCAL
                    )
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == AUTO_BACKUP_KEY_KEY
                && seed.data_type == "string"
                && seed.is_sensitive
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == scryer_application::AUTO_BACKUP_DISABLED_MISSING_KEY_NOTICE_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "false"
                && !seed.is_sensitive
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_MEDIA
                && seed.key_name == RECYCLE_BIN_ENABLED_KEY
                && seed.data_type == "boolean"
                && seed.default_value_json == "true"
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_MEDIA
                && seed.key_name == RECYCLE_BIN_PATH_KEY
                && seed.data_type == "string"
                && seed.default_value_json == "null"
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_MEDIA
                && seed.key_name == RECYCLE_BIN_RETENTION_DAYS_KEY
                && seed.data_type == "number"
                && seed.default_value_json == "7"
        }));
    }

    #[test]
    fn service_setting_seeds_include_legacy_download_client_keys() {
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == LEGACY_NZBGET_CATEGORY_SETTING_KEY
                && seed.data_type == "string"
                && seed.default_value_json == "\"\""
        }));
        assert!(service_setting_seeds().iter().any(|seed| {
            seed.scope == SETTINGS_SCOPE_SYSTEM
                && seed.key_name == LEGACY_NZBGET_CLIENT_ROUTING_SETTINGS_KEY
                && seed.data_type == "string"
                && seed.default_value_json == "{}"
        }));
    }

    #[test]
    fn merge_default_quality_profiles_normalizes_exact_legacy_seeded_defaults() {
        let existing_profiles = vec![
            legacy_seeded_builtin_4k_profile(),
            legacy_seeded_builtin_1080p_profile(),
        ];
        let mut expected_profiles = vec![builtin_4k_profile(), builtin_1080p_profile()];
        expected_profiles.sort_by(|a, b| a.id.cmp(&b.id));

        let (profiles, changed) = merge_default_quality_profiles(
            existing_profiles,
            vec![builtin_4k_profile(), builtin_1080p_profile()],
        );

        assert!(changed);
        assert_eq!(profiles, expected_profiles);
    }

    #[test]
    fn merge_default_quality_profiles_preserves_nonseeded_existing_profiles() {
        let mut customized_profile = builtin_4k_profile();
        customized_profile.criteria.atmos_preferred = true;
        customized_profile.criteria.prefer_remux = true;
        customized_profile.criteria.allow_unknown_quality = true;

        let (profiles, changed) = merge_default_quality_profiles(
            vec![customized_profile.clone()],
            vec![builtin_4k_profile(), builtin_1080p_profile()],
        );

        assert!(!changed);
        assert_eq!(profiles, vec![customized_profile]);
    }

    #[test]
    fn merge_default_quality_profiles_adds_anime_only_to_untouched_system_catalogs() {
        let existing_profiles = vec![builtin_4k_profile(), builtin_1080p_profile()];
        let defaults = vec![
            builtin_4k_profile(),
            builtin_1080p_profile(),
            builtin_anime_profile(),
        ];

        let (profiles, changed) = merge_default_quality_profiles(existing_profiles, defaults);

        assert!(changed);
        assert!(profiles.iter().any(|profile| profile.id == "anime"));
        assert_eq!(
            profiles
                .iter()
                .find(|profile| profile.id == "anime")
                .map(|profile| profile.criteria.quality_tiers.as_slice()),
            Some(["1080P", "720P", "576P"].map(str::to_string).as_slice())
        );
    }

    #[test]
    fn merge_default_quality_profiles_seeds_standard_defaults_when_empty() {
        let (profiles, changed) = merge_default_quality_profiles(
            Vec::new(),
            vec![builtin_4k_profile(), builtin_1080p_profile()],
        );

        assert!(changed);
        assert!(profiles.iter().any(|profile| profile.id == "4k"));
        assert!(profiles.iter().any(|profile| profile.id == "1080p"));
        assert!(!profiles.iter().any(|profile| profile.id == "8k"));
    }
}
