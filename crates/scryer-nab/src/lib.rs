//! Newznab and Torznab protocol engine.
//!
//! One engine serves Scryer's native indexer backend and the indexer plugins
//! built on it. Every operation runs against a [`NabContext`] the caller
//! passes in: HTTP, clocks, the operation deadline, configuration, the
//! provider profile, state and logging all come from there, never from a
//! process-wide runtime.
// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, UNIX_EPOCH};

use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, Event, attributes::Attribute};
pub use scryer_plugin_sdk::command::{PluginActionRequest, PluginActionResponse};
pub use scryer_plugin_sdk::host::{PluginHttpRequest, PluginHttpResponse};
pub use scryer_plugin_sdk::{
    ConditionOp, ConfigFieldDef, ConfigFieldRole, ConfigFieldType, FieldCondition,
    IndexerCapabilities as Capabilities, IndexerCategoryModel, IndexerCategoryValueKind,
    IndexerDescriptor, IndexerFeedMode, IndexerLimitCapabilities, IndexerProtocol,
    IndexerResponseFeatures, IndexerSearchIncompleteReason, IndexerSearchInput,
    IndexerSearchInvalidResponseKind, IndexerSearchPluginError, IndexerSourceKind,
    IndexerTorrentCapabilities, PluginDescriptor, PluginError, PluginErrorCode, PluginErrorDetails,
    PluginNewznabProfile, PluginReleaseAttribute, PluginReleaseAttributeOrigin, PluginResult,
    PluginRssCatchUp, PluginScoringPolicy as ScoringPolicy, PluginSearchOrigin,
    PluginSearchQueryKind, PluginSearchRequest as SearchRequest,
    PluginSearchResponse as SearchResponse, PluginSearchResult as SearchResult,
    PluginSearchSubjectKind, ProviderDescriptor, SDK_VERSION, current_sdk_constraint,
};
use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use url::Url;

mod body;
#[cfg(test)]
mod cancellation_tests;
mod codec;
mod context;
mod error;
mod feed;
mod gates;
pub mod providers;
mod redact;
#[cfg(test)]
mod test_alloc;

pub use body::{FeedBody, SharedHttpResponse};
pub use context::{
    FacetSearch, InvalidProviderProfile, LogLevel, NabContext, ReadFailure, ReadStop,
    TransportError,
};
pub use error::{NabError, NabErrorCode, StateError};
pub use gates::{
    CooldownGate, DeadlineExceeded, StartRateGate, deadline_deferred_error, sleep_until_deadline,
};

use error::plugin_error;
use error::{NabError as Error, NabErrorCode as Code};
use feed::{
    ApiLimits, FeedFailure, FeedFormat, FeedOptions, FeedPage, ParsedFeed, ProviderError,
    READ_TO_END, parse_feed, provider_error_of,
};

/// Emit one diagnostic through the operation's context.
macro_rules! log {
    ($ctx:expr, $level:expr, $($argument:tt)*) => {
        $ctx.log($level, &format!($($argument)*))
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasswordMetadataClassification {
    Real(String),
    ProtectedFlag,
    UnprotectedFlag,
    Empty,
}

pub fn classify_password_metadata(raw: Option<&str>) -> PasswordMetadataClassification {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return PasswordMetadataClassification::Empty;
    };

    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "passworded" | "protected" => {
            PasswordMetadataClassification::ProtectedFlag
        }
        "0" | "false" | "no" => PasswordMetadataClassification::UnprotectedFlag,
        _ => PasswordMetadataClassification::Real(value.to_string()),
    }
}

fn classify_password_metadata_value(
    value: &serde_json::Value,
) -> Option<PasswordMetadataClassification> {
    if value.as_bool() == Some(true) {
        return Some(PasswordMetadataClassification::ProtectedFlag);
    }
    if value.as_bool() == Some(false) {
        return Some(PasswordMetadataClassification::UnprotectedFlag);
    }
    value
        .as_str()
        .map(|raw| classify_password_metadata(Some(raw)))
}

fn password_hint_from_metadata_value(value: &serde_json::Value) -> Option<String> {
    match classify_password_metadata_value(value)? {
        PasswordMetadataClassification::Real(password) => Some(password),
        PasswordMetadataClassification::ProtectedFlag
        | PasswordMetadataClassification::UnprotectedFlag
        | PasswordMetadataClassification::Empty => None,
    }
}

fn protection_hint_from_metadata_value(value: &serde_json::Value) -> Option<bool> {
    match classify_password_metadata_value(value)? {
        PasswordMetadataClassification::Real(_) | PasswordMetadataClassification::ProtectedFlag => {
            Some(true)
        }
        PasswordMetadataClassification::UnprotectedFlag => Some(false),
        PasswordMetadataClassification::Empty => None,
    }
}

fn password_hint_from_extra(extra: &HashMap<String, serde_json::Value>) -> Option<String> {
    extra
        .get("password")
        .and_then(password_hint_from_metadata_value)
}

fn protected_from_extra(extra: &HashMap<String, serde_json::Value>) -> Option<bool> {
    if let Some(value) = extra
        .get("password_protected")
        .and_then(|value| value.as_bool())
    {
        return Some(value);
    }

    extra
        .get("password")
        .and_then(protection_hint_from_metadata_value)
}

// ---------------------------------------------------------------------------
// Search request / response types
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Configuration
// ---------------------------------------------------------------------------

const DEFAULT_MAX_SEARCH_PAGES: usize = 30;
/// Largest `limit` a Newznab request asks for, and so the most results one
/// page of a paged search returns. Plugins advertise it as `max_page_size`.
pub const NEWZNAB_MAX_PAGE_SIZE: usize = 100;
/// Prefix of the page cursors a paged search hands the host; the rest is the
/// provider offset the next page starts at.
const PAGE_CURSOR_OFFSET_PREFIX: &str = "offset:";
/// Milliseconds between two request starts to an indexer whose configuration
/// and provider profile name no interval. The one source of that number: the
/// configuration field's default and the generic provider profile read it.
pub const DEFAULT_REQUEST_INTERVAL_MS: u64 = 500;
/// Time an RSS catch-up keeps in hand before the operation deadline. A page is
/// only started with at least this much left, so the pages already read are
/// returned instead of being lost to a host timeout.
const RSS_CATCH_UP_DEADLINE_RESERVE_MS: u64 = 20_000;

pub struct NewznabConfig {
    pub base_url: String,
    pub api_key: String,
    pub api_path: String,
    pub additional_params: String,
    /// Maximum results the indexer returns per page. Defaults to 100.
    pub page_size: usize,
    pub http_behavior: NewznabHttpBehavior,
}

#[derive(Clone, Debug)]
pub struct NewznabHttpBehavior {
    pub plugin_id: String,
    pub user_agent: String,
    pub pre_request_delay: Duration,
    pub retry_total_budget: Duration,
    pub retry_default_delay: Duration,
    pub retry_max_delay: Duration,
    pub retry_max_attempts: usize,
    pub max_search_pages: usize,
    pub hit_budget: Option<NewznabHitBudget>,
    /// Send IMDb ids as `tt0123456` instead of bare digits.
    pub canonical_imdb_ids: bool,
}

#[derive(Debug, Clone)]
pub struct NewznabHitBudget {
    pub var_key: String,
    pub hourly_limit: u32,
    pub daily_limit: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NewznabHitBudgetSnapshot {
    pub hourly_count: u32,
    pub hourly_limit: u32,
    pub daily_count: u32,
    pub daily_limit: u32,
}

impl NewznabHitBudgetSnapshot {
    pub fn exhausted(self) -> bool {
        self.hourly_count >= self.hourly_limit || self.daily_count >= self.daily_limit
    }

    pub fn limiting_current_max(self) -> (Option<u32>, Option<u32>) {
        let hourly_remaining = self.hourly_limit.saturating_sub(self.hourly_count);
        let daily_remaining = self.daily_limit.saturating_sub(self.daily_count);
        if hourly_remaining <= daily_remaining {
            (Some(self.hourly_count), Some(self.hourly_limit))
        } else {
            (Some(self.daily_count), Some(self.daily_limit))
        }
    }
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct StoredHitBudget {
    hour_bucket: u64,
    hourly_count: u32,
    day_bucket: u64,
    daily_count: u32,
}

impl Default for NewznabHttpBehavior {
    fn default() -> Self {
        Self {
            plugin_id: "newznab".to_string(),
            user_agent: DEFAULT_USER_AGENT.to_string(),
            pre_request_delay: Duration::from_millis(DEFAULT_REQUEST_INTERVAL_MS),
            retry_total_budget: Duration::ZERO,
            retry_default_delay: Duration::from_secs(1),
            retry_max_delay: Duration::from_secs(300),
            retry_max_attempts: 1,
            max_search_pages: DEFAULT_MAX_SEARCH_PAGES,
            hit_budget: None,
            canonical_imdb_ids: false,
        }
    }
}

/// Whether the configured indexer asks for IMDb ids as `tt0123456`.
pub fn canonical_imdb_ids_configured<C: NabContext>(ctx: &C) -> bool {
    ctx.config_get("imdb_id_format").is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "canonical" | "tt"
        )
    })
}

impl NewznabConfig {
    /// Read configuration from the descriptor-bound config keys and the
    /// provider profile of the operation's context.
    pub fn from_context<C: NabContext>(ctx: &C) -> Result<Self, Error> {
        let profile = provider_profile(ctx)?;
        let configured = |key: &str| {
            ctx.config_get(key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let base_url = configured("base_url")
            .or_else(|| profile.map(|profile| profile.canonical_base_url.clone()))
            .unwrap_or_default();
        let api_key = ctx
            .config_get("api_key")
            .unwrap_or_default()
            .trim()
            .to_string();
        let api_path = configured("api_path")
            .or_else(|| profile.map(|profile| profile.api_path.clone()))
            .unwrap_or_else(|| "/api".to_string());
        let mut additional_params = profile
            .map(|profile| profile.default_request_parameters.clone())
            .unwrap_or_default();
        if let Some(explicit) = configured("additional_params") {
            for (key, value) in url::form_urlencoded::parse(
                explicit
                    .trim_start_matches('?')
                    .trim_start_matches('&')
                    .as_bytes(),
            ) {
                if !key.trim().is_empty() {
                    additional_params.insert(key.trim().to_string(), value.trim().to_string());
                }
            }
        }
        if let Some(profile) = profile {
            apply_response_format(&mut additional_params, &profile.allowed_response_formats);
        }
        let additional_params = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(additional_params)
            .finish();

        if base_url.is_empty() {
            return plugin_error(
                PluginErrorCode::InvalidConfig,
                "the base_url setting is required",
            )
            .debug("Newznab indexer requires base_url configuration")
            .err();
        }

        let page_size = configured("page_size")
            .and_then(|v| v.parse::<usize>().ok())
            .or_else(|| profile.map(|profile| profile.page_size as usize))
            .unwrap_or(NEWZNAB_MAX_PAGE_SIZE)
            .clamp(1, NEWZNAB_MAX_PAGE_SIZE);
        let mut http_behavior = NewznabHttpBehavior::default();
        if let Some(profile) = profile {
            http_behavior.plugin_id = profile.profile_id.clone();
            http_behavior.pre_request_delay = Duration::from_millis(profile.request_interval_ms);
            http_behavior.retry_total_budget = Duration::from_millis(profile.retry_total_budget_ms);
            http_behavior.retry_default_delay = Duration::from_millis(profile.retry_default_ms);
            http_behavior.retry_max_delay = Duration::from_millis(profile.retry_max_ms);
            http_behavior.retry_max_attempts = profile.retry_max_attempts as usize;
            http_behavior.max_search_pages = profile
                .page_ceiling
                .and_then(|pages| usize::try_from(pages).ok())
                .unwrap_or(DEFAULT_MAX_SEARCH_PAGES);
            if profile.hourly_limit.is_some() || profile.daily_limit.is_some() {
                http_behavior.hit_budget = Some(NewznabHitBudget {
                    var_key: format!("newznab:{}:hit-budget", profile.profile_id),
                    hourly_limit: profile.hourly_limit.unwrap_or(u32::MAX),
                    daily_limit: profile.daily_limit.unwrap_or(u32::MAX),
                });
            }
        }
        if let Some(interval) = configured("request_interval_ms") {
            http_behavior.pre_request_delay = request_interval_from_config(Some(&interval));
        }
        http_behavior.canonical_imdb_ids = canonical_imdb_ids_configured(ctx);
        Ok(Self {
            base_url,
            api_key,
            api_path,
            additional_params,
            page_size,
            http_behavior,
        })
    }
}

/// The context's provider profile, or the configuration error for one that
/// cannot be decoded.
fn provider_profile<C: NabContext>(ctx: &C) -> Result<Option<&PluginNewznabProfile>, Error> {
    ctx.provider_profile().map_err(|error| {
        plugin_error(
            PluginErrorCode::InvalidConfig,
            "the indexer's provider profile is not valid",
        )
        .debug(format_args!(
            "invalid Newznab provider profile: {}",
            error.detail
        ))
        .into_error()
    })
}

fn apply_response_format(parameters: &mut BTreeMap<String, String>, allowed: &[String]) {
    if allowed.is_empty() {
        return;
    }
    if parameters.get("o").is_some_and(|requested| {
        allowed
            .iter()
            .any(|format| format.eq_ignore_ascii_case(requested))
    }) {
        return;
    }
    // Hosts may inject a default format that this provider does not support.
    // Prefer the standard XML feed when both formats are available.
    if let Some(format) = allowed
        .iter()
        .find(|format| format.eq_ignore_ascii_case("xml"))
        .or_else(|| {
            allowed
                .iter()
                .find(|format| format.eq_ignore_ascii_case("json"))
        })
    {
        parameters.insert("o".to_string(), format.to_ascii_lowercase());
    }
}

fn request_interval_from_config(value: Option<&str>) -> Duration {
    value
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|interval_ms| *interval_ms > 0)
        .map(Duration::from_millis)
        .unwrap_or_else(|| Duration::from_millis(DEFAULT_REQUEST_INTERVAL_MS))
}

pub fn encode_request_parameters(parameters: &BTreeMap<String, String>) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(parameters)
        .finish()
}

/// Returns the standard config field declarations for Newznab-family plugins.
pub fn standard_config_fields(default_base_url: Option<&str>) -> Vec<ConfigFieldDef> {
    vec![
        ConfigFieldDef {
            key: "base_url".to_string(),
            label: "Base URL".to_string(),
            field_type: ConfigFieldType::String,
            required: true,
            default_value: default_base_url.map(ToString::to_string),
            value_source: Default::default(),
            role: Some(ConfigFieldRole::ConnectionUrl),
            host_binding: None,
            options: vec![],
            help_text: Some("Indexer site URL, for example https://indexer.example".to_string()),
            ..Default::default()
        },
        ConfigFieldDef {
            key: "api_key".to_string(),
            label: "API Key".to_string(),
            field_type: ConfigFieldType::Password,
            // Every bundled profile authenticates by API key, so the field is
            // required the moment one is chosen. It stays optional before a
            // choice is made, and for Custom, where the operator may be wiring
            // up a service we know nothing about.
            required: false,
            required_when: Some(FieldCondition {
                key: "profile_id".to_string(),
                op: ConditionOp::NotIn,
                values: vec![String::new(), "custom".to_string()],
            }),
            default_value: None,
            value_source: Default::default(),
            role: None,
            host_binding: None,
            options: vec![],
            help_text: Some("Indexer API key".to_string()),
            ..Default::default()
        },
        ConfigFieldDef {
            key: "api_path".to_string(),
            label: "API Path".to_string(),
            field_type: ConfigFieldType::String,
            required: false,
            default_value: Some("/api".to_string()),
            value_source: Default::default(),
            role: None,
            host_binding: None,
            options: vec![],
            help_text: Some("API endpoint path (e.g. /api, /api/v1/api, /nabapi)".to_string()),
            advanced: true,
            ..Default::default()
        },
        ConfigFieldDef {
            key: "additional_params".to_string(),
            label: "Additional Parameters".to_string(),
            field_type: ConfigFieldType::String,
            required: false,
            default_value: None,
            value_source: Default::default(),
            role: None,
            host_binding: None,
            options: vec![],
            help_text: Some(
                "Extra query parameters appended to every request (e.g. &dl=1&attrs=poster)"
                    .to_string(),
            ),
            advanced: true,
            ..Default::default()
        },
        ConfigFieldDef {
            key: "request_interval_ms".to_string(),
            label: "Request Interval (ms)".to_string(),
            field_type: ConfigFieldType::Number,
            required: false,
            default_value: Some(DEFAULT_REQUEST_INTERVAL_MS.to_string()),
            value_source: Default::default(),
            role: None,
            host_binding: None,
            options: vec![],
            help_text: Some(format!(
                "Minimum delay between upstream request starts; defaults to {DEFAULT_REQUEST_INTERVAL_MS} ms."
            )),
            advanced: true,
            ..Default::default()
        },
    ]
}

// ---------------------------------------------------------------------------
// Metadata extraction callback
// ---------------------------------------------------------------------------

/// What an extractor reads out of one item's attributes:
/// `(languages, grabs, extra_map)`.
pub type ExtractedMetadata = (Vec<String>, Option<i64>, HashMap<String, serde_json::Value>);

/// Callback type for provider-specific attribute extraction.
///
/// Given the `(name, value)` pairs of one item's Newznab `<attr>` elements and
/// the operation's provider profile, returns `(languages, grabs, extra_map)`.
pub type MetadataExtractor =
    fn(&[(String, String)], Option<&PluginNewznabProfile>) -> ExtractedMetadata;

/// Default extractor for generic Newznab indexers: extracts common attributes.
/// Ignores the provider profile.
pub fn extract_base_metadata(
    pairs: &[(String, String)],
    _profile: Option<&PluginNewznabProfile>,
) -> (Vec<String>, Option<i64>, HashMap<String, serde_json::Value>) {
    let mut grabs = None;
    let mut languages = Vec::new();
    let mut extra = HashMap::new();

    for (name, value) in pairs {
        let normalized: String = name
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();

        match normalized.as_str() {
            "language" => {
                extend_attr_list(&mut languages, split_profile_list(value, " - "));
            }
            "grabs" => {
                grabs = value.trim().replace(',', "").parse::<i64>().ok();
            }
            "password" => match classify_password_metadata(Some(value)) {
                PasswordMetadataClassification::Real(password) => {
                    extra.insert("password".to_string(), serde_json::Value::from(password));
                    extra.insert(
                        "password_protected".to_string(),
                        serde_json::Value::from(true),
                    );
                }
                PasswordMetadataClassification::ProtectedFlag => {
                    extra.insert(
                        "password_protected".to_string(),
                        serde_json::Value::from(true),
                    );
                }
                PasswordMetadataClassification::UnprotectedFlag => {
                    extra.insert(
                        "password_protected".to_string(),
                        serde_json::Value::from(false),
                    );
                }
                PasswordMetadataClassification::Empty => {}
            },
            _ => {}
        }
    }

    (languages, grabs, extra)
}

/// Extract metadata using the host-resolved provider profile. Unknown or
/// absent profiles retain the conservative generic Newznab extraction.
pub fn extract_profile_metadata(
    pairs: &[(String, String)],
    profile: Option<&PluginNewznabProfile>,
) -> ExtractedMetadata {
    let Some(profile) = profile else {
        return extract_base_metadata(pairs, None);
    };

    extract_profile_or_base_metadata(
        pairs,
        &profile.response_attribute_mappings,
        Some(&profile.profile_id),
    )
}

fn extract_profile_or_base_metadata(
    pairs: &[(String, String)],
    mappings: &[scryer_plugin_sdk::PluginNewznabResponseAttributeMapping],
    profile_id: Option<&str>,
) -> (Vec<String>, Option<i64>, HashMap<String, serde_json::Value>) {
    if mappings.is_empty() {
        return extract_base_metadata(pairs, None);
    }
    extract_mapped_metadata(pairs, mappings, profile_id)
}

enum ProfileAttributeValue {
    Integer(i32),
    List(Vec<String>),
    Password(PasswordMetadataClassification),
}

fn extract_mapped_metadata(
    pairs: &[(String, String)],
    mappings: &[scryer_plugin_sdk::PluginNewznabResponseAttributeMapping],
    profile_id: Option<&str>,
) -> (Vec<String>, Option<i64>, HashMap<String, serde_json::Value>) {
    let mut languages = Vec::new();
    let mut grabs = None;
    let mut extra = HashMap::new();
    if let Some(profile_id) = profile_id {
        extra.insert(
            "newznab_profile_id".to_string(),
            serde_json::Value::String(profile_id.to_string()),
        );
    }

    for mapping in mappings {
        use ProfileAttributeValue::{Integer, List, Password};
        use scryer_plugin_sdk::PluginNewznabCanonicalAttribute as Field;

        let mut named = pairs
            .iter()
            .filter(|(name, _)| {
                let normalized = normalize_attribute_name(name);
                mapping
                    .provider_names
                    .iter()
                    .any(|candidate| normalize_attribute_name(candidate) == normalized)
            })
            .map(|(_, value)| value);
        let Some(first) = named.next() else {
            continue;
        };
        // An indexer may send a list as one attribute per value, so every
        // one counts; a single value is the first one sent.
        let value = match parse_profile_attribute_value(mapping.value_kind, first) {
            Some(List(first)) => {
                let mut values = Vec::new();
                extend_attr_list(&mut values, first);
                for value in named {
                    if let Some(List(more)) =
                        parse_profile_attribute_value(mapping.value_kind, value)
                    {
                        extend_attr_list(&mut values, more);
                    }
                }
                Some(List(values))
            }
            single => single,
        };
        match (mapping.canonical_field, value) {
            (Field::Languages, Some(List(values))) => extend_attr_list(&mut languages, values),
            (Field::Subtitles, Some(List(values))) => {
                if !values.is_empty() {
                    extra.insert("subtitles".to_string(), serde_json::json!(values));
                }
            }
            (Field::Genres, Some(List(values))) => {
                if !values.is_empty() {
                    extra.insert("genres".to_string(), serde_json::json!(values));
                }
            }
            (Field::Grabs, Some(Integer(value))) => grabs = Some(i64::from(value)),
            (Field::ThumbsUp, Some(Integer(value))) => {
                extra.insert("thumbs_up".to_string(), value.into());
            }
            (Field::ThumbsDown, Some(Integer(value))) => {
                extra.insert("thumbs_down".to_string(), value.into());
            }
            (Field::Rating, Some(Integer(value))) => {
                extra.insert("rating".to_string(), value.into());
            }
            (Field::Comments, Some(Integer(value))) => {
                extra.insert("comments".to_string(), value.into());
            }
            (Field::Password, Some(Password(classification))) => match classification {
                PasswordMetadataClassification::Real(password) => {
                    extra.insert("password".to_string(), password.into());
                    extra.insert("password_protected".to_string(), true.into());
                }
                PasswordMetadataClassification::ProtectedFlag => {
                    extra.insert("password_protected".to_string(), true.into());
                }
                PasswordMetadataClassification::UnprotectedFlag => {
                    extra.insert("password_protected".to_string(), false.into());
                }
                PasswordMetadataClassification::Empty => {}
            },
            _ => {}
        }
    }

    (languages, grabs, extra)
}

fn normalize_attribute_name(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

/// The most values kept of one list attribute, far above what any release
/// carries; the rest are left out.
const MAX_ATTR_LIST_VALUES: usize = 256;

/// Add `values` to a list attribute read so far, each once, in the order the
/// indexer sent them.
fn extend_attr_list(list: &mut Vec<String>, values: Vec<String>) {
    for value in values {
        if list.len() >= MAX_ATTR_LIST_VALUES {
            return;
        }
        if !list.contains(&value) {
            list.push(value);
        }
    }
}

fn split_profile_list(value: &str, separator: &str) -> Vec<String> {
    value
        .split(separator)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn parse_profile_integer(value: &str) -> Option<i32> {
    value.trim().replace(',', "").parse().ok()
}

fn parse_profile_attribute_value(
    kind: scryer_plugin_sdk::PluginNewznabAttributeValueKind,
    value: &str,
) -> Option<ProfileAttributeValue> {
    use scryer_plugin_sdk::PluginNewznabAttributeValueKind as Kind;
    match kind {
        Kind::Integer => parse_profile_integer(value).map(ProfileAttributeValue::Integer),
        Kind::DashSeparatedList => Some(ProfileAttributeValue::List(split_profile_list(
            value, " - ",
        ))),
        Kind::CommaSeparatedList => {
            Some(ProfileAttributeValue::List(split_profile_list(value, ",")))
        }
        Kind::PasswordMetadata => Some(ProfileAttributeValue::Password(
            classify_password_metadata(Some(value)),
        )),
    }
}

/// What stopped one search page from yielding releases, in the order the
/// checks apply: a provider error the body carries, then the HTTP status,
/// then a body that is not a complete feed.
enum PageFault {
    Provider(ProviderError),
    Status(u16),
    Malformed(FeedFailure),
}

/// Read options for a search page: the extractor sees the indexer's
/// provider profile, when it has a valid one.
fn feed_options<C: NabContext>(
    ctx: &C,
    limit: usize,
    extract: MetadataExtractor,
) -> FeedOptions<'_> {
    FeedOptions {
        limit,
        extract,
        profile: ctx.provider_profile().ok().flatten(),
        keep_overflow: false,
    }
}

/// Read one search page's body once and decide it.
async fn read_search_page<C: NabContext>(
    ctx: &C,
    body: FeedBody,
    status: u16,
    options: FeedOptions<'_>,
) -> Result<Result<FeedPage, PageFault>, Error> {
    Ok(decide_search_page(
        status,
        read_feed(ctx, body, options).await?,
    ))
}

/// Read one response body once, through the context: it may run the read
/// off the caller's task. A read stopped partway is [`Error::Cancelled`] or
/// [`Error::ReadTimedOut`], and one that panicked there, in a build that
/// unwinds, is [`Error::ReadPanicked`]. The body is moved in and released
/// with the read.
async fn read_feed<C: NabContext>(
    ctx: &C,
    body: FeedBody,
    options: FeedOptions<'_>,
) -> Result<ParsedFeed, Error> {
    let FeedOptions {
        limit,
        extract,
        profile,
        keep_overflow,
    } = options;
    // The profile travels with the read from the context; a caller that
    // read without one still does.
    let with_profile = profile.is_some();
    ctx.read_feed_body(body, move |body, profile, stop| {
        let options = FeedOptions {
            limit,
            extract,
            profile: profile.filter(|_| with_profile),
            keep_overflow,
        };
        parse_feed(body, options, stop)
    })
    .await
    .map_err(Error::from)?
    .map_err(Error::from)
}

/// Decide a search page that was already read.
fn decide_search_page(status: u16, parsed: ParsedFeed) -> Result<FeedPage, PageFault> {
    if let Some(error) = parsed.provider_error {
        return Err(PageFault::Provider(error));
    }
    if status >= 400 {
        return Err(PageFault::Status(status));
    }
    parsed.page.map_err(PageFault::Malformed)
}

fn newznab_search_response(results: Vec<SearchResult>, limits: &ApiLimits) -> SearchResponse {
    SearchResponse {
        results,
        api_current: limits.api_current,
        api_max: limits.api_max,
        grab_current: limits.grab_current,
        grab_max: limits.grab_max,
        next_cursor: None,
    }
}

fn incomplete_newznab_search_error(
    response: SearchResponse,
    reason: IndexerSearchIncompleteReason,
    retry_after_seconds: Option<i64>,
    completed_page: bool,
    invalid_kind: Option<IndexerSearchInvalidResponseKind>,
    debug_message: String,
) -> Error {
    let code = if reason == IndexerSearchIncompleteReason::RateLimited {
        PluginErrorCode::RateLimited
    } else if !completed_page && invalid_kind.is_some() {
        PluginErrorCode::from(Code::InvalidResponse)
    } else {
        PluginErrorCode::UpstreamUnavailable
    };
    let details = if !completed_page {
        if let Some(kind) = invalid_kind {
            IndexerSearchPluginError::InvalidResponse { kind }
        } else {
            IndexerSearchPluginError::Deferred {
                reason,
                retry_after_seconds,
            }
        }
    } else {
        IndexerSearchPluginError::PartialResults {
            response: Box::new(response),
            reason,
            retry_after_seconds,
        }
    };
    let builder = plugin_error(code, "indexer search did not complete")
        .debug(debug_message)
        .details(PluginErrorDetails::IndexerSearch(details));
    match retry_after_seconds {
        Some(seconds) => builder.retry_after_seconds(seconds),
        None => builder,
    }
    .into_error()
}

// ---------------------------------------------------------------------------
// Main search orchestrator
// ---------------------------------------------------------------------------

/// Execute a full Newznab search with tiered fallback.
///
/// This is the primary entry point for plugins. It:
/// 1. Validates inputs
/// 2. Determines search type (movie/tvsearch/search)
/// 3. Executes a tiered search (query+ID → ID-only → generic fallback)
/// 4. Auto-detects response format (JSON or XML) and parses
/// 5. Classifies errors with Newznab-specific handling
///
/// Searches page through the provider inside this one call, up to the page
/// ceiling or the request's `limit`. Plugins that declare `paged_search` use
/// [`execute_paged_search`] instead.
pub async fn execute_full_search<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    req: &SearchRequest,
    extract_fn: MetadataExtractor,
) -> Result<SearchResponse, Error> {
    search_with_paging(ctx, config, req, extract_fn, SearchPaging::Accumulate).await
}

/// Execute one page of a Newznab search, for plugins that declare
/// `paged_search`.
///
/// Without a `page_cursor` the page starts at offset 0; with one it starts at
/// the offset the cursor names. The page asks the provider for
/// `min(limit, page_size)` results (`limit` 0 meaning `page_size`), never more
/// than [`NEWZNAB_MAX_PAGE_SIZE`], and the response carries a `next_cursor`
/// when that page came back full. A short page ends the search. Requests for
/// recent releases (no query, no ids) keep the RSS behaviour, including
/// catch-up paging, and never carry a cursor.
pub async fn execute_paged_search<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    req: &SearchRequest,
    extract_fn: MetadataExtractor,
) -> Result<SearchResponse, Error> {
    let offset = decode_page_cursor(req.page_cursor.as_deref())?;
    search_with_paging(
        ctx,
        config,
        req,
        extract_fn,
        SearchPaging::OnePage { offset },
    )
    .await
}

/// How a search walks the provider's pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SearchPaging {
    /// Read pages into one response until the request's limit is met, a page
    /// comes back short, or the page ceiling is reached.
    Accumulate,
    /// Read exactly one page starting at `offset` and report where the next
    /// one starts.
    OnePage { offset: usize },
}

impl SearchPaging {
    fn first_offset(self) -> usize {
        match self {
            Self::Accumulate => 0,
            Self::OnePage { offset } => offset,
        }
    }

    fn max_pages(self, config: &NewznabConfig) -> usize {
        match self {
            Self::Accumulate => config
                .http_behavior
                .max_search_pages
                .clamp(1, DEFAULT_MAX_SEARCH_PAGES),
            Self::OnePage { .. } => 1,
        }
    }

    /// Results one call asks for: the caller's limit, and for a single page
    /// never more than [`NEWZNAB_MAX_PAGE_SIZE`].
    fn wanted(self, limit: usize) -> usize {
        match self {
            Self::Accumulate => requested_result_cap(limit),
            Self::OnePage { .. } => requested_result_cap(limit).min(NEWZNAB_MAX_PAGE_SIZE),
        }
    }
}

fn encode_page_cursor(offset: usize) -> String {
    format!("{PAGE_CURSOR_OFFSET_PREFIX}{offset}")
}

/// The offset a page cursor names; no cursor starts at offset 0.
fn decode_page_cursor(cursor: Option<&str>) -> Result<usize, Error> {
    let Some(cursor) = cursor else {
        return Ok(0);
    };
    cursor
        .strip_prefix(PAGE_CURSOR_OFFSET_PREFIX)
        .and_then(|offset| offset.parse::<usize>().ok())
        .ok_or_else(|| {
            plugin_error(
                PluginErrorCode::Permanent,
                "indexer search page cursor is not valid",
            )
            .debug(format_args!(
                "Newznab page cursor {cursor:?} was not issued by this plugin"
            ))
            .into_error()
        })
}

/// The successful response of a search, carrying the API counters the
/// provider or the local hit budget reported.
fn completed_search_response<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    results: Vec<SearchResult>,
    limits: &ApiLimits,
    next_cursor: Option<String>,
) -> Result<SearchResponse, Error> {
    let (budget_current, budget_max) = hit_budget_snapshot(ctx, &config.http_behavior)?
        .map(NewznabHitBudgetSnapshot::limiting_current_max)
        .unwrap_or((None, None));

    Ok(SearchResponse {
        results,
        api_current: limits.api_current.or(budget_current),
        api_max: limits.api_max.or(budget_max),
        grab_current: limits.grab_current,
        grab_max: limits.grab_max,
        next_cursor,
    })
}

/// Where the page after one read at `offset` starts, when the provider may
/// have more: the page came back full.
fn next_page_cursor(offset: usize, page_limit: usize, page_count: usize) -> Option<String> {
    (page_limit > 0 && page_count >= page_limit).then(|| encode_page_cursor(offset + page_limit))
}

async fn search_with_paging<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    req: &SearchRequest,
    extract_fn: MetadataExtractor,
    paging: SearchPaging,
) -> Result<SearchResponse, Error> {
    // A search the user typed goes to the indexer as typed, the way Prowlarr's
    // manual search sends it; title cleaning and typed search modes belong to
    // searches the host derived from a title.
    if req.nab.is_some() || req.recent_paging || is_interactive_text_search(req) {
        return raw_search_with_paging(ctx, config, req, extract_fn, paging).await;
    }

    let query = req.query.trim().to_string();
    let query_variants = build_query_variants(&query);

    let imdb_id = req
        .ids
        .get("imdb_id")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let tmdb_id = req
        .ids
        .get("tmdb_id")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let tvdb_id = req
        .ids
        .get("tvdb_id")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let tvrage_id = req
        .ids
        .get("tvrage_id")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let tvmaze_id = req
        .ids
        .get("tvmaze_id")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let anidb_id = req
        .ids
        .get("anidb_id")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let mal_id = req
        .ids
        .get("mal_id")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());

    if query.is_empty()
        && imdb_id.is_none()
        && tmdb_id.is_none()
        && tvdb_id.is_none()
        && tvrage_id.is_none()
        && tvmaze_id.is_none()
        && anidb_id.is_none()
        && mal_id.is_none()
    {
        return execute_rss_search(ctx, config, req, extract_fn).await;
    }

    // Determine search shape from typed context first, then legacy hints.
    let search_shape = determine_nab_search_shape(
        req,
        NabSearchShapeHints {
            categories: &req.categories,
            facet: requested_facet(ctx, req),
            category: req.category.as_deref(),
            imdb_id: imdb_id.as_deref(),
            tvdb_id: tvdb_id.as_deref(),
            tvrage_id: tvrage_id.as_deref(),
            tvmaze_id: tvmaze_id.as_deref(),
        },
    );
    let search_type = search_shape.search_type();
    // Radarr's text fallback names the movie with its year; series and anime
    // queries never carry one.
    let movie_text_year = (search_shape == NabSearchShape::Movie)
        .then(|| req.context.as_ref().and_then(|context| context.year))
        .flatten()
        .filter(|year| *year > 0);

    // Build Newznab category parameter (numeric codes only)
    let newznab_cat = build_category_param(&req.categories);

    let endpoint = build_endpoint(&config.base_url, &config.api_path)?;
    let search_caps = resolve_search_caps_for_search(ctx, config, &endpoint).await?;

    // Paginated search: fetch up to DEFAULT_MAX_SEARCH_PAGES pages, or the
    // one page a paged search asked for. Stop early if a page returns fewer
    // results than the page size.
    let page_size = config.page_size;
    let max_pages = paging.max_pages(config);
    let first_offset = paging.first_offset();

    let wanted = paging.wanted(req.limit);

    let mut all_results: Vec<SearchResult> = Vec::new();
    let mut last_limits = ApiLimits::default();
    let mut completed_page = false;

    let mut offset = first_offset;
    for page in 0..max_pages {
        let page_params = offset_page_params(&config.additional_params, offset);
        let page_limit = page_size.min(wanted - all_results.len());

        let search_result = if search_shape == NabSearchShape::AnimeExact {
            execute_exact_anime_search(
                ctx,
                &endpoint,
                search_caps.as_ref(),
                &query_variants,
                &config.api_key,
                tmdb_id.as_deref(),
                tvdb_id.as_deref(),
                tvrage_id.as_deref(),
                tvmaze_id.as_deref(),
                anidb_id.as_deref(),
                newznab_cat.as_deref(),
                page_limit,
                req.season,
                req.episode,
                req.absolute_episode,
                &page_params,
                &config.http_behavior,
                feed_options(ctx, page_limit, extract_fn),
            )
            .await
        } else {
            execute_tiered_search(
                ctx,
                &endpoint,
                search_caps.as_ref(),
                search_type,
                &query_variants,
                &config.api_key,
                imdb_id.as_deref(),
                tmdb_id.as_deref(),
                tvdb_id.as_deref(),
                tvrage_id.as_deref(),
                tvmaze_id.as_deref(),
                anidb_id.as_deref(),
                newznab_cat.as_deref(),
                page_limit,
                req.season,
                req.episode,
                movie_text_year,
                &page_params,
                &config.http_behavior,
                feed_options(ctx, page_limit, extract_fn),
            )
            .await
        };
        let (status, parsed) = match search_result {
            Ok(response) => response,
            Err(error @ Error::Plugin(_)) => {
                return Err(error);
            }
            Err(error) if is_hit_budget_exhausted_error(&error) => {
                let retry_after_seconds =
                    hit_budget_retry_after_seconds(ctx, &config.http_behavior, 1)?;
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::RateLimited,
                    retry_after_seconds,
                    completed_page,
                    None,
                    error.to_string(),
                ));
            }
            // Not the indexer's failure: never a partial.
            Err(error) if error.ends_operation() => return Err(error),
            Err(error) => {
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::UpstreamFailure,
                    None,
                    completed_page,
                    None,
                    error.to_string(),
                ));
            }
        };

        let page_result = decide_search_page(status, parsed);
        let (page_results, limits, page_count) = match page_result {
            Ok(page) => (page.results, page.limits, page.item_count),
            Err(PageFault::Provider(error)) => {
                if page == 0 {
                    return Err(classify_and_format_error(&error.code, &error.description));
                }
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::UpstreamFailure,
                    None,
                    completed_page,
                    None,
                    format!(
                        "Newznab page {page} returned an error: {}: {}",
                        error.code, error.description
                    ),
                ));
            }
            Err(PageFault::Status(status)) => {
                if !completed_page && let Some(error) = first_page_status_error(status) {
                    return Err(error);
                }
                let reason = if status == 429 {
                    IndexerSearchIncompleteReason::RateLimited
                } else {
                    IndexerSearchIncompleteReason::UpstreamFailure
                };
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    reason,
                    None,
                    completed_page,
                    None,
                    format!("Newznab page {page} returned HTTP {status}"),
                ));
            }
            Err(PageFault::Malformed(failure)) => {
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::MalformedContent,
                    None,
                    completed_page,
                    Some(failure.kind),
                    failure.to_string(),
                ));
            }
        };

        last_limits = limits;
        all_results.extend(page_results);
        completed_page = true;

        if let SearchPaging::OnePage { .. } = paging {
            let next_cursor = next_page_cursor(offset, page_limit, page_count);
            return completed_search_response(ctx, config, all_results, &last_limits, next_cursor);
        }
        // Stop once the caller has as many results as it asked for, or once a
        // page comes back short (the indexer has nothing further).
        if all_results.len() >= wanted || page_count < page_limit {
            break;
        }
        if page + 1 == max_pages {
            return Err(incomplete_newznab_search_error(
                newznab_search_response(all_results, &last_limits),
                IndexerSearchIncompleteReason::PageCeilingReached,
                None,
                completed_page,
                None,
                format!(
                    "Newznab search reached the configured {max_pages}-page ceiling while results remain"
                ),
            ));
        }
        // The next page starts after the results this one asked for: fewer
        // than a full page once the limit is nearly met, so advancing by the
        // page size would skip the records between.
        offset += page_limit;
    }

    completed_search_response(ctx, config, all_results, &last_limits, None)
}

/// Run a plain `t=search` with the request's text and categories, one request
/// per page.
///
/// The text goes out as the user wrote it apart from whitespace and `&`: the
/// categories only filter, they never change the search mode, and no title
/// cleaning or context stripping applies. This is the shape Prowlarr's manual
/// search sends.
pub async fn execute_raw_search<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    req: &SearchRequest,
    extract_fn: MetadataExtractor,
) -> Result<SearchResponse, Error> {
    raw_search_with_paging(ctx, config, req, extract_fn, SearchPaging::Accumulate).await
}

fn raw_query_for_request(req: &SearchRequest) -> String {
    if req.nab.is_some() || req.recent_paging {
        req.query.clone()
    } else {
        raw_search_query(&req.query)
    }
}

fn raw_nab_additional_params(req: &SearchRequest, configured: &str) -> Result<String, Error> {
    let Some(nab) = &req.nab else {
        return Ok(configured.to_owned());
    };
    const OWNED: &[&str] = &["t", "q", "cat", "limit", "offset", "apikey", "api_key", "o"];
    if nab
        .parameters
        .keys()
        .any(|key| OWNED.iter().any(|owned| key.eq_ignore_ascii_case(owned)))
    {
        return Err(plugin_error(
            PluginErrorCode::Permanent,
            "Nab operation parameters cannot override transport or credentials",
        )
        .into_error());
    }
    let mut encoded = url::form_urlencoded::Serializer::new(String::new());
    for (key, value) in url::form_urlencoded::parse(configured.as_bytes()) {
        if !nab.parameters.contains_key(key.as_ref())
            && !OWNED.iter().any(|owned| key.eq_ignore_ascii_case(owned))
        {
            encoded.append_pair(&key, &value);
        }
    }
    encoded.extend_pairs(&nab.parameters);
    Ok(encoded.finish())
}

async fn raw_search_with_paging<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    req: &SearchRequest,
    extract_fn: MetadataExtractor,
    paging: SearchPaging,
) -> Result<SearchResponse, Error> {
    let endpoint = build_endpoint(&config.base_url, &config.api_path)?;
    let query = raw_query_for_request(req);
    let newznab_cat = build_category_param(&req.categories);
    let search_type = req
        .nab
        .as_ref()
        .map_or("search", |nab| match nab.operation {
            scryer_plugin_sdk::PluginNabOperation::Search => "search",
            scryer_plugin_sdk::PluginNabOperation::Tv => "tvsearch",
            scryer_plugin_sdk::PluginNabOperation::Movie => "movie",
            scryer_plugin_sdk::PluginNabOperation::Music => "music",
            scryer_plugin_sdk::PluginNabOperation::Book => "book",
        });
    let additional_params = raw_nab_additional_params(req, &config.additional_params)?;
    let page_size = config.page_size;
    let max_pages = paging.max_pages(config);
    let first_offset = paging.first_offset();
    let wanted = paging.wanted(req.limit);

    let mut all_results = Vec::new();
    let mut last_limits = ApiLimits::default();
    let mut completed_page = false;

    let mut offset = first_offset;
    for page in 0..max_pages {
        let page_params = offset_page_params(&additional_params, offset);
        let page_limit = page_size.min(wanted - all_results.len());

        let search_result = execute_search(
            ctx,
            &endpoint,
            search_type,
            (!query.is_empty()).then_some(query.as_str()),
            &config.api_key,
            None,
            None,
            None,
            None,
            None,
            None, // no anidb_id
            newznab_cat.as_deref(),
            page_limit,
            None,
            None,
            &page_params,
            &config.http_behavior,
            req.nab.is_some() || req.recent_paging,
        )
        .await;
        let (status, body) = match search_result {
            Ok(response) => response,
            Err(error @ Error::Plugin(_)) => {
                return Err(error);
            }
            Err(error) if is_hit_budget_exhausted_error(&error) => {
                let retry_after_seconds =
                    hit_budget_retry_after_seconds(ctx, &config.http_behavior, 1)?;
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::RateLimited,
                    retry_after_seconds,
                    completed_page,
                    None,
                    error.to_string(),
                ));
            }
            // Not the indexer's failure: never a partial.
            Err(error) if error.ends_operation() => return Err(error),
            Err(error) => {
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::UpstreamFailure,
                    None,
                    completed_page,
                    None,
                    error.to_string(),
                ));
            }
        };

        let page_result =
            read_search_page(ctx, body, status, feed_options(ctx, page_limit, extract_fn)).await?;
        let (page_results, limits, page_count) = match page_result {
            Ok(page) => (page.results, page.limits, page.item_count),
            Err(PageFault::Provider(error)) => {
                if page == 0 {
                    return Err(classify_and_format_error(&error.code, &error.description));
                }
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::UpstreamFailure,
                    None,
                    completed_page,
                    None,
                    format!(
                        "Newznab page {page} returned an error: {}: {}",
                        error.code, error.description
                    ),
                ));
            }
            Err(PageFault::Status(status)) => {
                if !completed_page && let Some(error) = first_page_status_error(status) {
                    return Err(error);
                }
                let reason = if status == 429 {
                    IndexerSearchIncompleteReason::RateLimited
                } else {
                    IndexerSearchIncompleteReason::UpstreamFailure
                };
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    reason,
                    None,
                    completed_page,
                    None,
                    format!("Newznab page {page} returned HTTP {status}"),
                ));
            }
            Err(PageFault::Malformed(failure)) => {
                return Err(incomplete_newznab_search_error(
                    newznab_search_response(all_results, &last_limits),
                    IndexerSearchIncompleteReason::MalformedContent,
                    None,
                    completed_page,
                    Some(failure.kind),
                    failure.to_string(),
                ));
            }
        };

        last_limits = limits;
        all_results.extend(page_results);
        completed_page = true;

        if let SearchPaging::OnePage { .. } = paging {
            let next_cursor = next_page_cursor(offset, page_limit, page_count);
            return completed_search_response(ctx, config, all_results, &last_limits, next_cursor);
        }
        if all_results.len() >= wanted || page_count < page_limit {
            break;
        }
        if page + 1 == max_pages {
            return Err(incomplete_newznab_search_error(
                newznab_search_response(all_results, &last_limits),
                IndexerSearchIncompleteReason::PageCeilingReached,
                None,
                completed_page,
                None,
                format!(
                    "Newznab search reached the configured {max_pages}-page ceiling while results remain"
                ),
            ));
        }
        // The next page starts after the results this one asked for: fewer
        // than a full page once the limit is nearly met, so advancing by the
        // page size would skip the records between.
        offset += page_limit;
    }

    completed_search_response(ctx, config, all_results, &last_limits, None)
}

/// Whether `req` is text the user typed into an interactive search, with no
/// title, facet or id behind it.
fn is_interactive_text_search(req: &SearchRequest) -> bool {
    let Some(context) = req.context.as_ref() else {
        return false;
    };
    context.query_kind == PluginSearchQueryKind::Text
        && matches!(
            context.search_origin,
            PluginSearchOrigin::Interactive | PluginSearchOrigin::Manual
        )
        && !req.query.trim().is_empty()
        && req.ids.values().all(|value| value.trim().is_empty())
}

/// The `q` value for a raw search: the text as written, with runs of
/// whitespace collapsed and `&` spelled out. Newznab indexers treat a bare `&`
/// as a separator and match nothing, so `Law & Order` is sent the way the
/// titles are indexed, `Law and Order`.
fn raw_search_query(query: &str) -> String {
    query
        .replace('&', " and ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The number of results a request asks for; zero asks for no cap beyond the
/// page ceiling.
fn requested_result_cap(limit: usize) -> usize {
    if limit == 0 { usize::MAX } else { limit }
}

// ---------------------------------------------------------------------------
// RSS / unfiltered API search
// ---------------------------------------------------------------------------

/// Fetch recent releases via unfiltered Newznab API calls (no query, no IDs).
///
/// Makes category-only requests using the appropriate search type per facet:
/// - Movie categories (2xxx) → `t=movie`
/// - TV/anime categories (5xxx) → `t=tvsearch`
/// - Unknown → both
///
/// Without a catch-up marker every search type reads its newest page only, and
/// a full page is simply the feed's newest page. With the host's
/// [`PluginRssCatchUp`] marker each search type pages by offset until a page
/// names the last-seen release, a page's oldest release predates the marker's
/// publish time, a page comes back short, or the page ceiling is reached. Every
/// search type always runs; the run is reported incomplete, with everything it
/// read, only when a search type hit the ceiling before reaching the marker.
async fn execute_rss_search<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    req: &SearchRequest,
    extract_fn: MetadataExtractor,
) -> Result<SearchResponse, Error> {
    let endpoint = build_endpoint(&config.base_url, &config.api_path)?;
    let newznab_cat = build_category_param(&req.categories);

    // If no categories provided, we can't make a meaningful RSS request
    let cat_str = match newznab_cat {
        Some(ref c) => c.as_str(),
        None => {
            log!(
                ctx,
                LogLevel::Debug,
                "rss_search: no categories provided, skipping"
            );
            return Ok(SearchResponse {
                results: vec![],
                api_current: None,
                api_max: None,
                grab_current: None,
                grab_max: None,
                next_cursor: None,
            });
        }
    };

    // Determine which search types to use based on categories, facet and caps
    let search_caps = resolve_search_caps_for_search(ctx, config, &endpoint).await?;
    let search_types = rss_search_types(
        req,
        // The recent feed takes the facet as written, spaces included.
        req.facet
            .as_deref()
            .and_then(|facet| ctx.facet_search(facet)),
        search_caps.as_ref(),
    );

    log!(
        ctx,
        LogLevel::Debug,
        "rss_search: fetching recent releases cat={} search_types={:?}",
        cat_str,
        search_types
    );

    let catch_up = req.rss_catch_up.as_ref();
    let marker_published_at = catch_up.and_then(|marker| {
        let parsed = parse_publish_epoch_seconds(&marker.last_seen_published_at);
        if parsed.is_none() {
            log!(
                ctx,
                LogLevel::Warn,
                "rss_search: unreadable catch-up publish time {:?}; matching on identity only",
                marker.last_seen_published_at
            );
        }
        parsed
    });
    let page_size = config.page_size;
    let max_pages = if catch_up.is_some() {
        config
            .http_behavior
            .max_search_pages
            .clamp(1, DEFAULT_MAX_SEARCH_PAGES)
    } else {
        1
    };

    let mut all_results: Vec<SearchResult> = Vec::new();
    let mut seen_identities: HashSet<String> = HashSet::new();
    let mut last_limits = ApiLimits::default();
    let mut completed_page = false;
    let mut ceiling_search_types: Vec<&'static str> = Vec::new();
    let mut limit_search_types: Vec<&'static str> = Vec::new();
    let mut out_of_time_search_types: Vec<&'static str> = Vec::new();

    for &search_type in &search_types {
        for page in 0..max_pages {
            // Once a page is in hand, another one is only worth starting if it
            // can finish before the operation deadline.
            if catch_up.is_some() && completed_page && !rss_catch_up_has_time_for_a_page(ctx) {
                out_of_time_search_types.push(search_type);
                break;
            }
            let page_params = if catch_up.is_some() {
                offset_page_params(&config.additional_params, page * page_size)
            } else {
                config.additional_params.clone()
            };
            let search_result = execute_search(
                ctx,
                &endpoint,
                search_type,
                None, // no query
                &config.api_key,
                None, // no imdb_id
                None, // no tmdb_id
                None, // no tvdb_id
                None, // no tvrage_id
                None, // no tvmaze_id
                None, // no anidb_id
                Some(cat_str),
                page_size,
                None, // no season
                None, // no episode
                &page_params,
                &config.http_behavior,
                false,
            )
            .await;
            let (status, body) = match search_result {
                Ok(response) => response,
                Err(Error::Plugin(error)) => {
                    return Err(rss_branch_structured_error(
                        *error,
                        newznab_search_response(all_results, &last_limits),
                        completed_page,
                    ));
                }
                Err(error) if is_hit_budget_exhausted_error(&error) => {
                    let retry_after_seconds =
                        hit_budget_retry_after_seconds(ctx, &config.http_behavior, 1)?;
                    return Err(incomplete_newznab_search_error(
                        newznab_search_response(all_results, &last_limits),
                        IndexerSearchIncompleteReason::RateLimited,
                        retry_after_seconds,
                        completed_page,
                        None,
                        error.to_string(),
                    ));
                }
                // Not the indexer's failure: never a partial.
                Err(error) if error.ends_operation() => return Err(error),
                Err(error) => {
                    return Err(incomplete_newznab_search_error(
                        newznab_search_response(all_results, &last_limits),
                        IndexerSearchIncompleteReason::UpstreamFailure,
                        None,
                        completed_page,
                        None,
                        error.to_string(),
                    ));
                }
            };

            let page_result =
                read_search_page(ctx, body, status, feed_options(ctx, page_size, extract_fn))
                    .await?;
            let (page_results, limits, page_count) = match page_result {
                Ok(page) => (page.results, page.limits, page.item_count),
                Err(PageFault::Provider(error)) => {
                    if completed_page {
                        return Err(incomplete_newznab_search_error(
                            newznab_search_response(all_results, &last_limits),
                            IndexerSearchIncompleteReason::FanoutBranchFailed,
                            None,
                            true,
                            None,
                            format!(
                                "Newznab feed branch returned {}: {}",
                                error.code, error.description
                            ),
                        ));
                    }
                    return Err(classify_and_format_error(&error.code, &error.description));
                }
                Err(PageFault::Status(status)) => {
                    if !completed_page && let Some(error) = first_page_status_error(status) {
                        return Err(error);
                    }
                    let reason = if status == 429 {
                        IndexerSearchIncompleteReason::RateLimited
                    } else {
                        IndexerSearchIncompleteReason::FanoutBranchFailed
                    };
                    return Err(incomplete_newznab_search_error(
                        newznab_search_response(all_results, &last_limits),
                        reason,
                        None,
                        completed_page,
                        None,
                        format!("Newznab feed branch returned HTTP {status}"),
                    ));
                }
                Err(PageFault::Malformed(failure)) => {
                    return Err(incomplete_newznab_search_error(
                        newznab_search_response(all_results, &last_limits),
                        IndexerSearchIncompleteReason::MalformedContent,
                        None,
                        completed_page,
                        Some(failure.kind),
                        failure.to_string(),
                    ));
                }
            };

            // Publish times are read only for a catch-up walk, once per page.
            let publish_bounds = catch_up.and_then(|_| rss_page_publish_bounds(&page_results));
            let reached_marker = catch_up.is_some_and(|marker| {
                rss_page_reaches_marker(
                    marker,
                    marker_published_at,
                    &page_results,
                    publish_bounds.map(|bounds| bounds.newest),
                )
            });
            log!(
                ctx,
                LogLevel::Debug,
                "rss_search: t={} page={} returned {} results reached_marker={}",
                search_type,
                page,
                page_results.len(),
                reached_marker
            );
            last_limits = limits;
            let oldest_published_at = publish_bounds.map(|bounds| bounds.oldest);
            for result in page_results {
                if seen_identities.insert(PluginRssCatchUp::identity_of(&result).to_string()) {
                    all_results.push(result);
                }
            }
            completed_page = true;

            if catch_up.is_none() || reached_marker || page_count < page_size {
                break;
            }
            if rss_catch_up_limit_ends_paging(
                req.limit,
                all_results.len(),
                oldest_published_at,
                rss_now_epoch_seconds(ctx),
            ) {
                limit_search_types.push(search_type);
                break;
            }
            if page + 1 == max_pages {
                ceiling_search_types.push(search_type);
            }
        }
    }

    log!(
        ctx,
        LogLevel::Debug,
        "rss_search: total {} results across {} search types",
        all_results.len(),
        search_types.len()
    );

    if !out_of_time_search_types.is_empty() {
        return Err(incomplete_newznab_search_error(
            newznab_search_response(all_results, &last_limits),
            IndexerSearchIncompleteReason::PageCeilingReached,
            None,
            completed_page,
            None,
            format!(
                "Newznab RSS catch-up stopped before the operation deadline without reaching the last-seen release for t={}",
                out_of_time_search_types.join(",")
            ),
        ));
    }

    if !limit_search_types.is_empty() {
        return Err(incomplete_newznab_search_error(
            newznab_search_response(all_results, &last_limits),
            IndexerSearchIncompleteReason::PageCeilingReached,
            None,
            completed_page,
            None,
            format!(
                "Newznab RSS catch-up reached the requested {}-result limit on releases older than {}h before the last-seen release for t={}",
                req.limit,
                RSS_CATCH_UP_LIMIT_MIN_AGE_SECONDS / 3_600,
                limit_search_types.join(",")
            ),
        ));
    }

    if !ceiling_search_types.is_empty() {
        return Err(incomplete_newznab_search_error(
            newznab_search_response(all_results, &last_limits),
            IndexerSearchIncompleteReason::PageCeilingReached,
            None,
            completed_page,
            None,
            format!(
                "Newznab RSS catch-up reached the configured {max_pages}-page ceiling before the last-seen release for t={}",
                ceiling_search_types.join(",")
            ),
        ));
    }

    let (budget_current, budget_max) = hit_budget_snapshot(ctx, &config.http_behavior)?
        .map(NewznabHitBudgetSnapshot::limiting_current_max)
        .unwrap_or((None, None));

    Ok(SearchResponse {
        results: all_results,
        api_current: last_limits.api_current.or(budget_current),
        api_max: last_limits.api_max.or(budget_max),
        grab_current: last_limits.grab_current,
        grab_max: last_limits.grab_max,
        next_cursor: None,
    })
}

/// Fold a structured error raised part-way through an RSS run into that run's
/// own accounting.
///
/// An RSS run issues one request per search type. A branch that fails after an
/// earlier branch of the same run already completed a page must not throw that
/// page away: the run is *partial*, and the host counts a partial run as a run
/// that happened, not as a failed one. Only a run that reached nothing is a
/// failed run, so a rate-limited feed is recorded exactly once no matter which
/// branch the provider chose to refuse. The rate-limit signal itself survives:
/// the partial error keeps the reason and the provider's retry delay.
///
/// A failure before the first completed page keeps its own structured error.
fn rss_branch_structured_error(
    plugin_error: PluginError,
    response: SearchResponse,
    completed_page: bool,
) -> Error {
    if !completed_page {
        return Error::from(plugin_error);
    }
    let reason = match &plugin_error.details {
        Some(PluginErrorDetails::IndexerSearch(IndexerSearchPluginError::Deferred {
            reason,
            ..
        })) => *reason,
        Some(PluginErrorDetails::IndexerSearch(IndexerSearchPluginError::PartialResults {
            reason,
            ..
        })) => *reason,
        _ if plugin_error.code == PluginErrorCode::RateLimited => {
            IndexerSearchIncompleteReason::RateLimited
        }
        _ => IndexerSearchIncompleteReason::FanoutBranchFailed,
    };
    let debug_message = plugin_error
        .debug_message
        .unwrap_or(plugin_error.public_message);
    incomplete_newznab_search_error(
        response,
        reason,
        plugin_error.retry_after_seconds,
        true,
        None,
        debug_message,
    )
}

fn rss_search_types(
    req: &SearchRequest,
    facet: Option<FacetSearch>,
    caps: Option<&NewznabSearchCaps>,
) -> Vec<&'static str> {
    let has_movie_cats = req.categories.iter().any(|c| c.starts_with('2'));
    let has_tv_cats = req.categories.iter().any(|c| c.starts_with('5'));
    let facet_movie = facet == Some(FacetSearch::Movie);
    let facet_tv = matches!(facet, Some(FacetSearch::Tv | FacetSearch::Anime));

    let mut search_types = Vec::new();
    if has_movie_cats || facet_movie {
        search_types.push("movie");
    }
    if has_tv_cats || facet_tv {
        search_types.push("tvsearch");
    }
    if search_types.is_empty() {
        // No clear signal — try both
        search_types.push("tvsearch");
        search_types.push("movie");
    }

    // A server that does not advertise a mode gets the plain `t=search` feed
    // instead of a request it documented as unsupported.
    if let Some(caps) = caps {
        let mut gated: Vec<&'static str> = Vec::new();
        for search_type in search_types {
            let effective = if caps.mode(search_type).available {
                search_type
            } else {
                "search"
            };
            if !gated.contains(&effective) {
                gated.push(effective);
            }
        }
        return gated;
    }
    search_types
}

/// The extra query parameters for one page of a paged Newznab request.
fn offset_page_params(additional_params: &str, offset: usize) -> String {
    if additional_params.is_empty() {
        format!("&offset={offset}")
    } else {
        format!("{additional_params}&offset={offset}")
    }
}

/// How old the oldest release on a catch-up page must be before the request's
/// result limit may end the walk short of the marker.
const RSS_CATCH_UP_LIMIT_MIN_AGE_SECONDS: i64 = 24 * 60 * 60;

/// The oldest and newest readable publish times on one RSS page, in Unix
/// seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PublishBounds {
    oldest: i64,
    newest: i64,
}

/// The publish bounds of one RSS page, each publish time parsed once; `None`
/// when no release carries a readable one.
fn rss_page_publish_bounds(page: &[SearchResult]) -> Option<PublishBounds> {
    page.iter()
        .filter_map(|result| result.published_at.as_deref())
        .filter_map(parse_publish_epoch_seconds)
        .fold(None, |bounds: Option<PublishBounds>, at| {
            Some(match bounds {
                None => PublishBounds {
                    oldest: at,
                    newest: at,
                },
                Some(bounds) => PublishBounds {
                    oldest: bounds.oldest.min(at),
                    newest: bounds.newest.max(at),
                },
            })
        })
}

/// The host's wall clock in Unix seconds, read through the installed runtime.
fn rss_now_epoch_seconds<C: NabContext>(ctx: &C) -> i64 {
    i64::try_from(ctx.wall_now_ms() / 1_000).unwrap_or(i64::MAX)
}

/// Whether a catch-up walk that has not reached its marker stops at the
/// request's result limit.
///
/// A limit of zero sets no limit. Reaching the limit ends the walk only once
/// the page just read reaches back more than a day: a backlog that is still
/// all recent keeps paging toward the marker, a short page or the configured
/// ceiling, so a burst of new releases is not cut short. A page with no
/// readable publish time does not end the walk.
fn rss_catch_up_limit_ends_paging(
    limit: usize,
    collected: usize,
    oldest_published_at: Option<i64>,
    now_epoch_seconds: i64,
) -> bool {
    limit > 0
        && collected >= limit
        && oldest_published_at.is_some_and(|oldest| {
            oldest < now_epoch_seconds.saturating_sub(RSS_CATCH_UP_LIMIT_MIN_AGE_SECONDS)
        })
}

/// Whether the operation deadline leaves room to read one more catch-up page.
fn rss_catch_up_has_time_for_a_page<C: NabContext>(ctx: &C) -> bool {
    ctx.operation_deadline_monotonic_ms()
        .saturating_sub(ctx.monotonic_now_ms())
        >= RSS_CATCH_UP_DEADLINE_RESERVE_MS
}

/// Whether one RSS page reaches the host's catch-up marker: it contains the
/// last-seen release, or even its newest release was published before the
/// marker's publish time. A feed is ordered by when the indexer listed a
/// release while `published_at` is when it was posted, so one late-listed old
/// post on a page says nothing about the rest of it; only a page that is older
/// throughout lies behind the marker. Releases whose publish time cannot be
/// read do not count; `newest_published_at` is the newest readable one.
fn rss_page_reaches_marker(
    marker: &PluginRssCatchUp,
    marker_published_at: Option<i64>,
    page: &[SearchResult],
    newest_published_at: Option<i64>,
) -> bool {
    if page.iter().any(|result| marker.names(result)) {
        return true;
    }
    let Some(marker_published_at) = marker_published_at else {
        return false;
    };
    newest_published_at.is_some_and(|newest| newest < marker_published_at)
}

/// Unix seconds for a feed publish time: RFC 3339 (the catch-up marker) or
/// RFC 2822 (Newznab `pubDate` and `usenetdate`).
fn parse_publish_epoch_seconds(value: &str) -> Option<i64> {
    let value = value.trim();
    parse_rfc3339_epoch_seconds(value).or_else(|| parse_rfc2822_epoch_seconds(value))
}

fn ascii_number(value: &str) -> Option<i64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn parse_rfc3339_epoch_seconds(value: &str) -> Option<i64> {
    let bytes = value.as_bytes();
    if bytes.len() < 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't' | b' ')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year = ascii_number(value.get(0..4)?)?;
    let month = ascii_number(value.get(5..7)?)?;
    let day = ascii_number(value.get(8..10)?)?;
    let hour = ascii_number(value.get(11..13)?)?;
    let minute = ascii_number(value.get(14..16)?)?;
    let second = ascii_number(value.get(17..19)?)?;

    let mut zone = value.get(19..)?;
    if let Some(fraction) = zone.strip_prefix('.') {
        let digits = fraction.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            return None;
        }
        zone = &fraction[digits..];
    }
    let offset_seconds = match zone {
        "Z" | "z" => 0,
        _ => {
            let sign = match zone.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let offset = &zone[1..];
            if offset.len() != 5 || offset.as_bytes()[2] != b':' {
                return None;
            }
            let hours = ascii_number(&offset[0..2])?;
            let minutes = ascii_number(&offset[3..5])?;
            sign * (hours * 3_600 + minutes * 60)
        }
    };
    civil_epoch_seconds(year, month, day, hour, minute, second)
        .map(|seconds| seconds - offset_seconds)
}

fn parse_rfc2822_epoch_seconds(value: &str) -> Option<i64> {
    let value = value.split_once(',').map_or(value, |(_, rest)| rest);
    let mut parts = value.split_ascii_whitespace();
    let day = ascii_number(parts.next()?)?;
    let month = match parts.next()?.to_ascii_lowercase().as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => return None,
    };
    let year_text = parts.next()?;
    let year = match (ascii_number(year_text)?, year_text.len()) {
        (year, 1 | 2) if year < 50 => year + 2_000,
        (year, 1..=3) => year + 1_900,
        (year, _) => year,
    };
    let mut clock = parts.next()?.split(':');
    let hour = ascii_number(clock.next()?)?;
    let minute = ascii_number(clock.next()?)?;
    let second = match clock.next() {
        Some(second) => ascii_number(second)?,
        None => 0,
    };
    if clock.next().is_some() {
        return None;
    }
    let offset_seconds = match parts.next() {
        None => 0,
        Some(zone) => rfc2822_zone_offset_seconds(zone)?,
    };
    civil_epoch_seconds(year, month, day, hour, minute, second)
        .map(|seconds| seconds - offset_seconds)
}

fn rfc2822_zone_offset_seconds(zone: &str) -> Option<i64> {
    if let Some(sign) = match zone.as_bytes().first() {
        Some(b'+') => Some(1),
        Some(b'-') => Some(-1),
        _ => None,
    } {
        let offset = &zone[1..];
        if offset.len() != 4 {
            return None;
        }
        let hours = ascii_number(&offset[0..2])?;
        let minutes = ascii_number(&offset[2..4])?;
        return Some(sign * (hours * 3_600 + minutes * 60));
    }
    let hours = match zone.to_ascii_uppercase().as_str() {
        "EDT" => -4,
        "EST" | "CDT" => -5,
        "CST" | "MDT" => -6,
        "MST" | "PDT" => -7,
        "PST" => -8,
        // GMT, UT, UTC, Z and the obsolete military zones all read as UTC.
        _ => 0,
    };
    Some(hours * 3_600)
}

/// Unix seconds for a UTC civil date and time, or `None` when a field is out
/// of range.
fn civil_epoch_seconds(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
) -> Option<i64> {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if !(1..=days_in_month).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    // Days from the civil calendar, counted from 1970-01-01.
    let shifted_year = if month <= 2 { year - 1 } else { year };
    let era = shifted_year.div_euclid(400);
    let year_of_era = shifted_year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

// ---------------------------------------------------------------------------
// Capability-driven search parameter gating
// ---------------------------------------------------------------------------

/// One mode of a Newznab `t=caps` `<searching>` block.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewznabSearchMode {
    pub available: bool,
    /// Lower-cased `supportedParams` entries. A listed mode without the
    /// attribute defaults to `q`, matching Prowlarr and Sonarr.
    pub params: Vec<String>,
}

impl NewznabSearchMode {
    fn supports(&self, param: &str) -> bool {
        self.available && self.params.iter().any(|value| value == param)
    }
}

/// The `<searching>` block of a caps document. Modes the server did not list
/// are unavailable, mirroring Prowlarr's reading of the document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewznabSearchCaps {
    pub search: NewznabSearchMode,
    pub tv_search: NewznabSearchMode,
    pub movie_search: NewznabSearchMode,
    pub audio_search: NewznabSearchMode,
    pub book_search: NewznabSearchMode,
}

impl NewznabSearchCaps {
    fn mode(&self, search_type: &str) -> &NewznabSearchMode {
        match search_type {
            "tvsearch" => &self.tv_search,
            "movie" => &self.movie_search,
            "music" => &self.audio_search,
            "book" => &self.book_search,
            _ => &self.search,
        }
    }

    fn summary(&self) -> String {
        let describe = |name: &str, mode: &NewznabSearchMode| {
            if mode.available {
                format!("{name}=[{}]", mode.params.join(","))
            } else {
                format!("{name}=unavailable")
            }
        };
        format!(
            "{} {} {}",
            describe("search", &self.search),
            describe("tv-search", &self.tv_search),
            describe("movie-search", &self.movie_search)
        )
    }
}

/// The external ids a request can hand to a nab endpoint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NabSearchIds<'a> {
    imdb: Option<&'a str>,
    tmdb: Option<&'a str>,
    tvdb: Option<&'a str>,
    tvrage: Option<&'a str>,
    tvmaze: Option<&'a str>,
    /// Sent only to a mode whose caps list it, and only when no other id is
    /// known: AniDB numbers each cour of a series on its own.
    anidb: Option<&'a str>,
}

impl<'a> NabSearchIds<'a> {
    fn any(&self) -> bool {
        self.imdb.is_some()
            || self.tmdb.is_some()
            || self.tvdb.is_some()
            || self.tvrage.is_some()
            || self.tvmaze.is_some()
            || self.anidb.is_some()
    }

    /// These ids, with `anidb` added when it is the only one.
    fn or_anidb(self, anidb: Option<&'a str>) -> Self {
        if self.any() {
            self
        } else {
            Self { anidb, ..self }
        }
    }

    /// The ids a mode can carry regardless of caps: `t=movie` only takes the
    /// movie ids, the tv and generic modes take every id.
    fn for_mode(self, search_type: &str) -> Self {
        if search_type == "movie" {
            Self {
                imdb: self.imdb,
                tmdb: self.tmdb,
                ..Self::default()
            }
        } else {
            self
        }
    }

    fn supported_by(self, mode: &NewznabSearchMode) -> Self {
        Self {
            imdb: self.imdb.filter(|_| mode.supports("imdbid")),
            tmdb: self.tmdb.filter(|_| mode.supports("tmdbid")),
            tvdb: self.tvdb.filter(|_| mode.supports("tvdbid")),
            tvrage: self.tvrage.filter(|_| mode.supports("rid")),
            tvmaze: self.tvmaze.filter(|_| mode.supports("tvmazeid")),
            anidb: self.anidb.filter(|_| mode.supports("anidbid")),
        }
    }
}

/// The request shape the engine settles on after consulting caps.
#[derive(Clone, Debug, PartialEq, Eq)]
struct NabSearchPlan<'a> {
    search_type: &'static str,
    ids: NabSearchIds<'a>,
    season: Option<u32>,
    episode: Option<u32>,
    /// The chosen mode accepts `q`; when false the text tier is skipped.
    supports_query: bool,
    /// Episode context folded into the text query because the mode rejects
    /// the `season`/`ep` parameters.
    query_suffix: Option<String>,
}

impl NabSearchPlan<'_> {
    fn text_query(&self, query: &str) -> String {
        match &self.query_suffix {
            Some(suffix) => format!("{query} {suffix}"),
            None => query.to_string(),
        }
    }
}

fn episode_query_suffix(season: Option<u32>, episode: Option<u32>) -> Option<String> {
    match (season, episode) {
        (Some(season), Some(episode)) => Some(format!("S{season:02}E{episode:02}")),
        (Some(season), None) => Some(format!("S{season:02}")),
        (None, Some(episode)) => Some(format!("{episode:02}")),
        (None, None) => None,
    }
}

/// Decide which `t=` mode and which parameters to send.
///
/// Without caps the historical permissive behaviour stands. With caps the
/// requested mode is used when the server lists it and it accepts either `q`
/// or one of the ids on hand; otherwise the generic `t=search` mode is tried
/// under the same rule. Ids and `season`/`ep` the mode does not list are
/// dropped, and dropped episode context is folded into the text query instead.
/// A caps document that advertises nothing usable falls back to a text-only
/// request so an odd server never blanks an indexer.
fn plan_nab_search<'a>(
    caps: Option<&NewznabSearchCaps>,
    requested: &'static str,
    ids: NabSearchIds<'a>,
    season: Option<u32>,
    episode: Option<u32>,
) -> NabSearchPlan<'a> {
    let Some(caps) = caps else {
        return NabSearchPlan {
            search_type: requested,
            ids: NabSearchIds {
                anidb: None,
                ..ids.for_mode(requested)
            },
            season,
            episode,
            supports_query: true,
            query_suffix: None,
        };
    };

    let mut candidates = vec![requested];
    if requested != "search" {
        candidates.push("search");
    }
    for candidate in candidates {
        let mode = caps.mode(candidate);
        if !mode.available {
            continue;
        }
        let filtered = ids.for_mode(candidate).supported_by(mode);
        let supports_query = mode.supports("q");
        if !filtered.any() && !supports_query {
            continue;
        }
        let season_supported = mode.supports("season");
        let episode_supported = mode.supports("ep");
        let dropped_context =
            (season.is_some() && !season_supported) || (episode.is_some() && !episode_supported);
        return NabSearchPlan {
            search_type: candidate,
            ids: filtered,
            season: season.filter(|_| season_supported),
            episode: episode.filter(|_| episode_supported),
            supports_query,
            query_suffix: if dropped_context {
                episode_query_suffix(season, episode)
            } else {
                None
            },
        };
    }

    let search_type = if caps.mode(requested).available {
        requested
    } else {
        "search"
    };
    NabSearchPlan {
        search_type,
        ids: NabSearchIds::default(),
        season: None,
        episode: None,
        supports_query: true,
        query_suffix: episode_query_suffix(season, episode),
    }
}

// ---------------------------------------------------------------------------
// Search type determination
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NabSearchShape {
    Movie,
    Tv,
    AnimeExact,
    Generic,
}

impl NabSearchShape {
    fn search_type(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Tv | Self::AnimeExact => "tvsearch",
            Self::Generic => "search",
        }
    }
}

#[derive(Clone, Copy)]
struct NabSearchShapeHints<'a> {
    categories: &'a [String],
    facet: Option<FacetSearch>,
    category: Option<&'a str>,
    imdb_id: Option<&'a str>,
    tvdb_id: Option<&'a str>,
    tvrage_id: Option<&'a str>,
    tvmaze_id: Option<&'a str>,
}

/// How the facet `req` names is searched for, spaces around the name aside.
fn requested_facet<C: NabContext>(ctx: &C, req: &SearchRequest) -> Option<FacetSearch> {
    req.facet
        .as_deref()
        .and_then(|facet| ctx.facet_search(facet.trim()))
}

fn determine_nab_search_shape(
    req: &SearchRequest,
    hints: NabSearchShapeHints<'_>,
) -> NabSearchShape {
    if let Some(context) = req.context.as_ref() {
        match context.subject_kind {
            PluginSearchSubjectKind::Movie => return NabSearchShape::Movie,
            PluginSearchSubjectKind::AnimeEpisode => return NabSearchShape::AnimeExact,
            PluginSearchSubjectKind::Episode
            | PluginSearchSubjectKind::Season
            | PluginSearchSubjectKind::Special => {
                if is_anime_request(hints.facet, hints.category) {
                    return NabSearchShape::AnimeExact;
                }
                return NabSearchShape::Tv;
            }
            PluginSearchSubjectKind::Title => {
                if hints.facet == Some(FacetSearch::Movie) {
                    return NabSearchShape::Movie;
                }
                if is_anime_request(hints.facet, hints.category) {
                    return NabSearchShape::AnimeExact;
                }
                if hints.facet == Some(FacetSearch::Tv) {
                    return NabSearchShape::Tv;
                }
            }
            PluginSearchSubjectKind::Collection | PluginSearchSubjectKind::Unknown => {}
        }
    }

    if is_anime_request(hints.facet, hints.category) {
        return NabSearchShape::AnimeExact;
    }

    match determine_search_type(
        hints.categories,
        hints.facet,
        hints.category,
        hints.imdb_id,
        hints.tvdb_id,
        hints.tvrage_id,
        hints.tvmaze_id,
    )
    .as_str()
    {
        "movie" => NabSearchShape::Movie,
        "tvsearch" => NabSearchShape::Tv,
        _ => NabSearchShape::Generic,
    }
}

fn determine_search_type(
    categories: &[String],
    facet_hint: Option<FacetSearch>,
    category_hint: Option<&str>,
    imdb_id: Option<&str>,
    tvdb_id: Option<&str>,
    tvrage_id: Option<&str>,
    tvmaze_id: Option<&str>,
) -> String {
    let cats_movie = categories.iter().any(|c| c.starts_with('2'));
    let cats_tv = categories.iter().any(|c| c.starts_with('5'));

    let facet_movie = facet_hint == Some(FacetSearch::Movie);
    let facet_tv = matches!(facet_hint, Some(FacetSearch::Tv | FacetSearch::Anime));
    let hint_movie = matches!(category_hint.map(str::trim), Some("movie"));
    let hint_tv = matches!(category_hint.map(str::trim), Some("series" | "anime"));

    if cats_movie {
        "movie".to_string()
    } else if cats_tv {
        "tvsearch".to_string()
    } else if facet_movie {
        "movie".to_string()
    } else if facet_tv {
        "tvsearch".to_string()
    } else if hint_movie {
        "movie".to_string()
    } else if hint_tv {
        "tvsearch".to_string()
    } else if imdb_id.is_some() {
        "movie".to_string()
    } else if tvdb_id.is_some() || tvrage_id.is_some() || tvmaze_id.is_some() {
        "tvsearch".to_string()
    } else {
        "search".to_string()
    }
}

fn build_category_param(categories: &[String]) -> Option<String> {
    let numeric_cats: Vec<&str> = categories
        .iter()
        .map(|c| c.trim())
        .filter(|c| !c.is_empty() && c.chars().all(|ch| ch.is_ascii_digit()))
        .collect();
    if numeric_cats.is_empty() {
        None
    } else {
        Some(numeric_cats.join(","))
    }
}

fn build_query_variants(query: &str) -> Vec<String> {
    let mut variants = Vec::new();
    let query = strip_query_context(query);
    let cleaned_query = clean_newznab_query_title(query);

    if !cleaned_query.is_empty() {
        variants.push(cleaned_query);
    }

    let mut seen = std::collections::HashSet::new();
    variants.retain(|value| seen.insert(value.to_ascii_lowercase()));
    variants
}

/// Whether `ch` is a precomposed Latin letter, whose accents a query drops.
fn is_accented_latin_letter(ch: char) -> bool {
    matches!(ch as u32, 0xC0..=0x24F | 0x1E00..=0x1EFF) && ch.is_alphabetic()
}

fn clean_newznab_query_title(query: &str) -> String {
    let mut normalized = String::new();
    // Accents are dropped from Latin letters only. In other scripts a mark
    // makes a different letter, so the letter is sent as written.
    let mut after_latin = false;

    for ch in query.nfc() {
        if is_combining_mark(ch) {
            if !after_latin {
                normalized.push(ch);
            }
            continue;
        }
        if is_accented_latin_letter(ch) {
            normalized.extend(ch.nfd().filter(|part| !is_combining_mark(*part)));
            after_latin = true;
            continue;
        }
        after_latin = ch.is_ascii_alphanumeric();

        if ch == '&' {
            normalized.push(' ');
            normalized.push_str("and");
            normalized.push(' ');
        } else if matches!(ch, '\'' | '`' | '\u{00B4}' | '\u{2018}' | '\u{2019}' | '.') {
            continue;
        } else if ch.is_alphanumeric() {
            normalized.push(ch);
        } else {
            normalized.push(' ');
        }
    }

    normalized.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod query_title_sign_tests {
    use super::clean_newznab_query_title;

    #[test]
    fn multiplication_and_division_signs_separate_words() {
        assert_eq!(clean_newznab_query_title("Alpha×Beta"), "Alpha Beta");
        assert_eq!(clean_newznab_query_title("Alpha÷Beta"), "Alpha Beta");
        assert_eq!(clean_newznab_query_title("Café Beta"), "Cafe Beta");
    }
}

fn is_anime_request(facet_hint: Option<FacetSearch>, category_hint: Option<&str>) -> bool {
    facet_hint == Some(FacetSearch::Anime)
        || category_hint
            .map(|value| value.trim() == "anime")
            .unwrap_or(false)
}

fn looks_like_context_token(token: &str) -> bool {
    let trimmed = token.trim_matches(|ch: char| !ch.is_ascii_alphanumeric());
    if trimmed.is_empty() {
        return false;
    }

    let upper = trimmed.to_ascii_uppercase();
    if let Some(rest) = upper.strip_prefix('E') {
        return !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit());
    }
    if let Some(rest) = upper.strip_prefix('S') {
        if !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit()) {
            return true;
        }
        if let Some((season_part, episode_part)) = rest.split_once('E') {
            return !season_part.is_empty()
                && !episode_part.is_empty()
                && season_part.chars().all(|ch| ch.is_ascii_digit())
                && episode_part.chars().all(|ch| ch.is_ascii_digit());
        }
    }

    false
}

fn strip_query_context(query: &str) -> &str {
    let tokens: Vec<&str> = query.split_whitespace().collect();
    if tokens.is_empty() {
        return query.trim();
    }

    let mut start = tokens.len();
    for index in (0..tokens.len()).rev() {
        if looks_like_context_token(tokens[index]) {
            start = index;
        } else {
            break;
        }
    }

    // A title can itself be numeric or resemble a season marker. Never erase it.
    if start == 0 || start == tokens.len() {
        query.trim()
    } else {
        query[..query.rfind(tokens[start]).unwrap_or(query.len())].trim()
    }
}

#[allow(clippy::too_many_arguments)]
async fn execute_exact_anime_search<C: NabContext>(
    ctx: &C,
    endpoint: &str,
    caps: Option<&NewznabSearchCaps>,
    query_variants: &[String],
    api_key: &str,
    tmdb_id: Option<&str>,
    tvdb_id: Option<&str>,
    tvrage_id: Option<&str>,
    tvmaze_id: Option<&str>,
    anidb_id: Option<&str>,
    cat: Option<&str>,
    limit: usize,
    season: Option<u32>,
    episode: Option<u32>,
    absolute_episode: Option<u32>,
    additional_params: &str,
    behavior: &NewznabHttpBehavior,
    options: FeedOptions<'_>,
) -> Result<(u16, ParsedFeed), Error> {
    let ids = NabSearchIds {
        imdb: None,
        tmdb: tmdb_id,
        tvdb: tvdb_id,
        tvrage: tvrage_id,
        tvmaze: tvmaze_id,
        anidb: None,
    }
    .or_anidb(anidb_id);
    let id_plan = plan_nab_search(
        caps,
        "tvsearch",
        ids,
        if absolute_episode.is_some() {
            None
        } else {
            season
        },
        absolute_episode.or(episode),
    );
    if id_plan.ids.any() {
        let (status, body) = execute_search(
            ctx,
            endpoint,
            id_plan.search_type,
            None,
            api_key,
            id_plan.ids.imdb,
            id_plan.ids.tmdb,
            id_plan.ids.tvdb,
            id_plan.ids.tvrage,
            id_plan.ids.tvmaze,
            id_plan.ids.anidb,
            cat,
            limit,
            id_plan.season,
            id_plan.episode,
            additional_params,
            behavior,
            false,
        )
        .await?;
        return Ok((status, read_feed(ctx, body, options).await?));
    }

    let mut text_plan = plan_nab_search(caps, "tvsearch", NabSearchIds::default(), season, episode);
    if text_plan.query_suffix.is_some()
        && let Some(absolute) = absolute_episode
    {
        // Anime text searches carry the absolute number, the way Sonarr
        // queries `Title 02` when the mode rejects `ep`.
        text_plan.query_suffix = Some(format!("{absolute:02}"));
    }

    let mut last_response = (200, ParsedFeed::empty());
    if !text_plan.supports_query {
        log!(
            ctx,
            LogLevel::Debug,
            "anime_search: {} mode accepts no q parameter and no usable id; skipping text tier",
            text_plan.search_type
        );
        return Ok(last_response);
    }
    for query_text in query_variants
        .iter()
        .map(String::as_str)
        .filter(|query| !query.is_empty())
    {
        let query_text = text_plan.text_query(query_text);
        let (status, body) = execute_search(
            ctx,
            endpoint,
            text_plan.search_type,
            Some(&query_text),
            api_key,
            None,
            None,
            None,
            None,
            None,
            None, // no anidb_id
            cat,
            limit,
            text_plan.season,
            text_plan.episode,
            additional_params,
            behavior,
            false,
        )
        .await?;
        let parsed = read_feed(ctx, body, options).await?;
        if is_success_status(status) && !parsed.looks_empty {
            return Ok((status, parsed));
        }
        last_response = (status, parsed);
    }

    Ok(last_response)
}

// ---------------------------------------------------------------------------
// Tiered search execution
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
async fn execute_tiered_search<C: NabContext>(
    ctx: &C,
    endpoint: &str,
    caps: Option<&NewznabSearchCaps>,
    search_type: &'static str,
    query_variants: &[String],
    api_key: &str,
    imdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    tvdb_id: Option<&str>,
    tvrage_id: Option<&str>,
    tvmaze_id: Option<&str>,
    anidb_id: Option<&str>,
    cat: Option<&str>,
    limit: usize,
    season: Option<u32>,
    episode: Option<u32>,
    movie_text_year: Option<i32>,
    additional_params: &str,
    behavior: &NewznabHttpBehavior,
    options: FeedOptions<'_>,
) -> Result<(u16, ParsedFeed), Error> {
    let requested_ids = NabSearchIds {
        imdb: imdb_id,
        tmdb: tmdb_id,
        tvdb: tvdb_id,
        tvrage: tvrage_id,
        tvmaze: tvmaze_id,
        anidb: None,
    }
    .or_anidb(anidb_id);
    let plan = plan_nab_search(caps, search_type, requested_ids, season, episode);
    if plan.search_type != search_type
        || plan.ids != requested_ids.for_mode(search_type)
        || plan.season != season
        || plan.episode != episode
        || !plan.supports_query
    {
        log!(
            ctx,
            LogLevel::Debug,
            "search: caps gated request requested={} effective={} ids={} season={:?} ep={:?} q={} suffix={:?}",
            search_type,
            plan.search_type,
            plan.ids.any(),
            plan.season,
            plan.episode,
            plan.supports_query,
            plan.query_suffix
        );
    }

    let mut last_response: Option<(u16, ParsedFeed)> = None;

    // Tier 1: ID-only search when we have authoritative IDs. Do not mix q with
    // IDs; some nab providers treat that as a narrower text search and return
    // stale/low-quality matches before the authoritative ID lane is tried.
    if plan.ids.any() {
        let (status, body) = execute_search(
            ctx,
            endpoint,
            plan.search_type,
            None,
            api_key,
            plan.ids.imdb,
            plan.ids.tmdb,
            plan.ids.tvdb,
            plan.ids.tvrage,
            plan.ids.tvmaze,
            plan.ids.anidb,
            cat,
            limit,
            plan.season,
            plan.episode,
            additional_params,
            behavior,
            false,
        )
        .await?;

        // A movie lookup judges every release the indexer returned, not only
        // the page kept, so a match past the page size still counts.
        let judge_whole_answer = search_type == "movie";
        let mut parsed = read_feed(
            ctx,
            body,
            FeedOptions {
                keep_overflow: judge_whole_answer,
                ..options
            },
        )
        .await?;
        let falls_back = search_response_needs_fallback(status, &parsed)
            || (judge_whole_answer
                && movie_response_has_only_conflicts(status, &parsed, requested_ids));
        parsed.drop_overflow();
        if !falls_back {
            return Ok((status, parsed));
        }
        last_response = Some((status, parsed));
    }

    // Tier 2: focused text fallback without IDs, only where the mode takes `q`.
    let text_plan = plan_nab_text_search(caps, search_type, season, episode);
    if text_plan.supports_query {
        for query_text in query_variants
            .iter()
            .map(String::as_str)
            .filter(|query| !query.is_empty())
        {
            let query_text = with_movie_year(text_plan.text_query(query_text), movie_text_year);
            let (status, body) = execute_search(
                ctx,
                endpoint,
                text_plan.search_type,
                Some(&query_text),
                api_key,
                None,
                None,
                None,
                None,
                None,
                None, // no anidb_id
                cat,
                limit,
                text_plan.season,
                text_plan.episode,
                additional_params,
                behavior,
                false,
            )
            .await?;

            let parsed = read_feed(ctx, body, options).await?;
            if !search_response_needs_fallback(status, &parsed) {
                return Ok((status, parsed));
            }
            last_response = Some((status, parsed));
        }
    }

    Ok(last_response.unwrap_or_else(|| (200, ParsedFeed::empty())))
}

/// The movie text query with its year appended, the way Radarr sends
/// `Title Year`, unless the query already ends with that year. A title that is
/// itself a number, like `1917`, still gets the year: `1917 2019`.
fn with_movie_year(query: String, year: Option<i32>) -> String {
    let Some(year) = year else {
        return query;
    };
    let year = year.to_string();
    let tokens: Vec<&str> = query.split_whitespace().collect();
    if tokens.len() > 1 && tokens.last() == Some(&year.as_str()) {
        return query;
    }
    format!("{query} {year}")
}

/// The `season` parameter value. Specials go out as `00`, the way Sonarr sends
/// them, because some indexers read a bare `0` as no season at all.
fn newznab_season(season: u32) -> String {
    if season == 0 {
        "00".to_string()
    } else {
        season.to_string()
    }
}

fn search_response_needs_fallback(status: u16, parsed: &ParsedFeed) -> bool {
    is_success_status(status) && parsed.provider_error.is_none() && parsed.looks_empty
}

fn plan_nab_text_search(
    caps: Option<&NewznabSearchCaps>,
    search_type: &'static str,
    season: Option<u32>,
    episode: Option<u32>,
) -> NabSearchPlan<'static> {
    // Like Prowlarr, avoid movie-mode text searches: some Sphinx backends
    // return unrelated releases unless that mode carries an authoritative ID.
    let requested = if search_type == "movie" {
        "search"
    } else {
        search_type
    };
    let mut plan = plan_nab_search(caps, requested, NabSearchIds::default(), season, episode);
    if let Some(caps) = caps {
        plan.supports_query = caps.mode(plan.search_type).supports("q");
    }
    plan
}

fn is_success_status(status: u16) -> bool {
    (200..300).contains(&status)
}

// ---------------------------------------------------------------------------
// HTTP helpers
// ---------------------------------------------------------------------------

fn build_endpoint(base_url: &str, api_path: &str) -> Result<String, Error> {
    let trimmed_base = base_url.trim();
    let mut parsed = Url::parse(trimmed_base).map_err(|error| {
        plugin_error(
            PluginErrorCode::InvalidConfig,
            "the base_url setting is not a valid URL",
        )
        .debug(format_args!("invalid base_url: {error}"))
        .into_error()
    })?;
    let base_path = parsed.path().trim_end_matches('/').to_string();
    let normalized_path = api_path.trim().trim_matches('/');
    let next_path = if normalized_path.is_empty() {
        base_path
    } else if base_path.is_empty() || base_path == "/" {
        format!("/{normalized_path}")
    } else {
        format!("{base_path}/{normalized_path}")
    };

    if next_path.is_empty() {
        parsed.set_path("/");
    } else {
        parsed.set_path(&next_path);
    }
    parsed.set_query(None);
    parsed.set_fragment(None);

    let mut rendered = parsed.to_string();
    if next_path.is_empty() && parsed.path() == "/" && !trimmed_base.ends_with('/') {
        rendered = rendered.trim_end_matches('/').to_string();
    }

    Ok(rendered)
}

#[allow(clippy::too_many_arguments)]
async fn execute_search<C: NabContext>(
    ctx: &C,
    endpoint: &str,
    search_type: &str,
    query: Option<&str>,
    api_key: &str,
    imdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    tvdb_id: Option<&str>,
    tvrage_id: Option<&str>,
    tvmaze_id: Option<&str>,
    anidb_id: Option<&str>,
    cat: Option<&str>,
    limit: usize,
    season: Option<u32>,
    episode: Option<u32>,
    additional_params: &str,
    behavior: &NewznabHttpBehavior,
    exact_values: bool,
) -> Result<(u16, FeedBody), Error> {
    let url = build_search_url_with_values(
        endpoint,
        search_type,
        query,
        api_key,
        imdb_id,
        tmdb_id,
        tvdb_id,
        tvrage_id,
        tvmaze_id,
        anidb_id,
        cat,
        limit,
        season,
        episode,
        additional_params,
        exact_values,
        behavior.canonical_imdb_ids,
    )?;

    let (status, body) = polite_http_get_redacting(
        ctx,
        &url,
        "application/json, application/xml, */*; q=0.8",
        behavior,
        &[api_key],
    )
    .await?;
    Ok((status, body))
}

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
    (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

/// One paced, budgeted GET through the context, with the provider's
/// retry and cooldown policy applied. The body is kept as received when it is
/// valid UTF-8 and decoded lossily otherwise.
pub async fn polite_http_get<C: NabContext>(
    ctx: &C,
    url: &str,
    accept: &str,
    behavior: &NewznabHttpBehavior,
) -> Result<(u16, String), Error> {
    let (status, body) = polite_http_get_redacting(ctx, url, accept, behavior, &[]).await?;
    Ok((status, body.into_string()))
}

/// [`polite_http_get`], additionally keeping `secrets` (the plugin's own
/// credentials) out of every logged URL wherever they appear in it.
async fn polite_http_get_redacting<C: NabContext>(
    ctx: &C,
    url: &str,
    accept: &str,
    behavior: &NewznabHttpBehavior,
    secrets: &[&str],
) -> Result<(u16, FeedBody), Error> {
    let logged_url = redact_url_for_log_with_secrets(url, secrets);
    let mut total_wait = Duration::ZERO;
    let mut attempt = 1usize;
    let start_interval_ms = behavior
        .pre_request_delay
        .as_millis()
        .try_into()
        .unwrap_or(u64::MAX)
        .max(1);
    let start_gate = StartRateGate::new(
        format!("{}.http.start", behavior.plugin_id),
        1,
        start_interval_ms,
    );
    let cooldown = CooldownGate::new(format!("{}.http.cooldown", behavior.plugin_id));

    loop {
        // Every request of an operation leaves through here: further pages,
        // RSS catch-up, tier fallbacks and plan strategies all stop at once.
        if ctx.is_cancelled() {
            return Err(Error::Cancelled);
        }
        cooldown.wait(ctx).await.map_err(deadline_deferred_error)?;
        start_gate.acquire(ctx).await?;

        let budget_snapshot = record_hit_budget_use(ctx, behavior)?;
        if let Some(snapshot) = budget_snapshot {
            log!(
                ctx,
                LogLevel::Debug,
                "http_hit_budget plugin={} hourly={}/{} daily={}/{}",
                behavior.plugin_id,
                snapshot.hourly_count,
                snapshot.hourly_limit,
                snapshot.daily_count,
                snapshot.daily_limit
            );
        }

        log!(
            ctx,
            LogLevel::Debug,
            "http_trace plugin={} method=GET attempt={} url={}",
            behavior.plugin_id,
            attempt,
            logged_url
        );

        let headers = BTreeMap::from([
            ("Accept".to_string(), accept.to_string()),
            ("Accept-Encoding".to_string(), "gzip".to_string()),
            ("Accept-Language".to_string(), "en-US,en;q=0.9".to_string()),
            ("Cache-Control".to_string(), "no-cache".to_string()),
            ("Pragma".to_string(), "no-cache".to_string()),
            ("User-Agent".to_string(), behavior.user_agent.clone()),
        ]);
        let resp = match ctx
            .http_shared(PluginHttpRequest {
                method: Some("GET".to_string()),
                url: url.to_string(),
                headers,
                body: Vec::new(),
            })
            .await
        {
            Ok(resp) => resp,
            Err(e) => {
                log!(
                    ctx,
                    LogLevel::Debug,
                    "http_trace_error plugin={} method=GET attempt={} url={} error={}",
                    behavior.plugin_id,
                    attempt,
                    logged_url,
                    e
                );
                return Err(Error::Transport(e));
            }
        };

        let status = resp.status;
        let headers = capture_known_headers(&resp);
        let body = FeedBody::from(resp.body);

        log!(
            ctx,
            LogLevel::Debug,
            "http_trace_response plugin={} method=GET attempt={} status={} url={}",
            behavior.plugin_id,
            attempt,
            status,
            logged_url,
        );

        if should_retry_status(status) {
            let delay = retry_delay_from_headers(ctx, &headers)
                .or_else(|| (status == 429).then_some(behavior.retry_default_delay))
                .map(|delay| clamp_duration(delay, behavior.retry_max_delay));

            if let Some(delay) = delay
                && !delay.is_zero()
                && attempt < behavior.retry_max_attempts.max(1)
                && total_wait + delay <= behavior.retry_total_budget
            {
                log!(
                    ctx,
                    LogLevel::Warn,
                    "http_trace_backoff plugin={} method=GET attempt={} status={} wait_seconds={} url={}",
                    behavior.plugin_id,
                    attempt,
                    status,
                    delay.as_secs(),
                    logged_url
                );
                let delay_ms = delay.as_millis().try_into().unwrap_or(u64::MAX);
                cooldown.defer_for(ctx, delay_ms);
                sleep_until_deadline(ctx, delay_ms)
                    .await
                    .map_err(deadline_deferred_error)?;
                total_wait += delay;
                attempt += 1;
                continue;
            }
        }

        if status == 429 {
            let retry_after_seconds = retry_delay_from_headers(ctx, &headers)
                .map(|delay| i64::try_from(delay.as_secs()).unwrap_or(i64::MAX));
            let parsed_error = provider_error_of(&body, FeedFormat::detect_markup(&body))
                .map(|error| (error.code, error.description));
            let quota = parsed_error
                .as_ref()
                .is_some_and(|(code, description)| is_quota_error(code, description));
            let builder = if quota {
                plugin_error(Code::QuotaExceeded, QUOTA_EXCEEDED_MESSAGE)
            } else {
                plugin_error(
                    PluginErrorCode::RateLimited,
                    "the indexer is rate limiting requests",
                )
            };
            let upstream = parsed_error
                .map(|(code, description)| format!("; indexer error {code}: {description}"))
                .unwrap_or_default();
            let builder = builder
                .debug(format_args!(
                    "HTTP 429 after {attempt} attempt(s) and {}s total wait{upstream}",
                    total_wait.as_secs()
                ))
                .details(PluginErrorDetails::IndexerSearch(
                    IndexerSearchPluginError::Deferred {
                        reason: IndexerSearchIncompleteReason::RateLimited,
                        retry_after_seconds,
                    },
                ));
            return Err(match retry_after_seconds {
                Some(seconds) => builder.retry_after_seconds(seconds),
                None => builder,
            }
            .into_error());
        }

        if let Some(delay) = rate_limit_pause_from_headers(ctx, &headers, behavior.retry_max_delay)
        {
            log!(
                ctx,
                LogLevel::Warn,
                "http_trace_rate_limit_pause plugin={} method=GET status={} wait_seconds={} url={}",
                behavior.plugin_id,
                status,
                delay.as_secs(),
                logged_url
            );
            cooldown.defer_for(ctx, delay.as_millis().try_into().unwrap_or(u64::MAX));
        }

        return Ok((status, body));
    }
}

fn should_retry_status(status: u16) -> bool {
    status == 429 || status == 503
}

fn retry_delay_from_headers<C: NabContext>(
    ctx: &C,
    headers: &HashMap<String, String>,
) -> Option<Duration> {
    let now_ms = ctx.wall_now_ms();
    let now = now_ms / 1_000;
    header_value(headers, "retry-after")
        .or_else(|| header_value(headers, "x-retry-after"))
        .and_then(|value| parse_retry_after(value, now_ms))
        .or_else(|| {
            header_value(headers, "ratelimit-reset")
                .or_else(|| header_value(headers, "x-ratelimit-reset"))
                .or_else(|| header_value(headers, "x-rate-limit-reset"))
                .and_then(|value| parse_rate_limit_reset(value, now))
        })
}

fn rate_limit_pause_from_headers<C: NabContext>(
    ctx: &C,
    headers: &HashMap<String, String>,
    max_delay: Duration,
) -> Option<Duration> {
    let remaining = header_value(headers, "ratelimit-remaining")
        .or_else(|| header_value(headers, "x-ratelimit-remaining"))
        .or_else(|| header_value(headers, "x-rate-limit-remaining"))?;
    if remaining.trim() != "0" {
        return None;
    }
    retry_delay_from_headers(ctx, headers).map(|delay| clamp_duration(delay, max_delay))
}

fn header_value<'a>(headers: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    headers
        .get(name)
        .or_else(|| headers.get(&name.to_ascii_lowercase()))
        .map(String::as_str)
}

fn parse_retry_after(value: &str, now_epoch_millis: u64) -> Option<Duration> {
    let value = value.trim();
    value
        .parse::<u64>()
        .ok()
        .map(Duration::from_secs)
        .or_else(|| {
            httpdate::parse_http_date(value).ok().map(|retry_at| {
                let now = UNIX_EPOCH + Duration::from_millis(now_epoch_millis);
                retry_at.duration_since(now).unwrap_or(Duration::ZERO)
            })
        })
}

fn parse_rate_limit_reset(value: &str, now_epoch_seconds: u64) -> Option<Duration> {
    let raw = value.trim().parse::<u64>().ok()?;
    if raw > 60 * 60 * 24 {
        Some(Duration::from_secs(raw.saturating_sub(now_epoch_seconds)))
    } else {
        Some(Duration::from_secs(raw))
    }
}

fn clamp_duration(value: Duration, max: Duration) -> Duration {
    if max.is_zero() { value } else { value.min(max) }
}

/// The context's wall clock in Unix seconds.
fn current_epoch_seconds<C: NabContext>(ctx: &C) -> u64 {
    ctx.wall_now_ms() / 1_000
}

/// Whether the local hit budget refused the request.
pub fn is_hit_budget_exhausted_error(error: &Error) -> bool {
    error.is_hit_budget_exhausted()
}

pub fn hit_budget_snapshot<C: NabContext>(
    ctx: &C,
    behavior: &NewznabHttpBehavior,
) -> Result<Option<NewznabHitBudgetSnapshot>, Error> {
    let Some(budget) = &behavior.hit_budget else {
        return Ok(None);
    };
    let state = load_hit_budget_state(ctx, budget)?;
    Ok(Some(
        snapshot_for_budget(budget, state, current_epoch_seconds(ctx)).0,
    ))
}

fn record_hit_budget_use<C: NabContext>(
    ctx: &C,
    behavior: &NewznabHttpBehavior,
) -> Result<Option<NewznabHitBudgetSnapshot>, Error> {
    reserve_hit_budget_uses(ctx, behavior, 1)
}

pub fn reserve_hit_budget_uses<C: NabContext>(
    ctx: &C,
    behavior: &NewznabHttpBehavior,
    uses: u32,
) -> Result<Option<NewznabHitBudgetSnapshot>, Error> {
    let Some(budget) = &behavior.hit_budget else {
        return Ok(None);
    };
    for _ in 0..gates::MAX_CAS_ATTEMPTS {
        let expected = ctx.state_get(&budget.var_key);
        let stored = expected
            .as_deref()
            .map(|raw| {
                codec::decode_json_slice(raw)
                    .map_err(|error| Error::State(StateError::DecodeHitBudget(error)))
            })
            .transpose()?
            .unwrap_or_default();
        let (mut snapshot, mut state) =
            snapshot_for_budget(budget, stored, current_epoch_seconds(ctx));
        let hourly_remaining = snapshot.hourly_limit.saturating_sub(snapshot.hourly_count);
        let daily_remaining = snapshot.daily_limit.saturating_sub(snapshot.daily_count);
        if snapshot.exhausted() || uses > hourly_remaining || uses > daily_remaining {
            return Err(Error::HitBudgetExhausted(snapshot));
        }

        state.hourly_count = state.hourly_count.saturating_add(uses);
        state.daily_count = state.daily_count.saturating_add(uses);
        let replacement = codec::encode_json(&state)
            .map_err(|error| Error::State(StateError::EncodeHitBudget(error)))?;
        if ctx.state_cas(&budget.var_key, expected.as_deref(), Some(&replacement)) {
            snapshot.hourly_count = state.hourly_count;
            snapshot.daily_count = state.daily_count;
            return Ok(Some(snapshot));
        }
    }
    Err(Error::State(StateError::HitBudgetWriteRefused))
}

pub fn hit_budget_retry_after_seconds<C: NabContext>(
    ctx: &C,
    behavior: &NewznabHttpBehavior,
    required_uses: u32,
) -> Result<Option<i64>, Error> {
    let Some(budget) = &behavior.hit_budget else {
        return Ok(None);
    };
    let now = current_epoch_seconds(ctx);
    let (snapshot, _) = snapshot_for_budget(budget, load_hit_budget_state(ctx, budget)?, now);
    let mut retry_after = 0_u64;
    if required_uses > snapshot.hourly_limit.saturating_sub(snapshot.hourly_count) {
        retry_after = retry_after.max((now / 3_600 + 1) * 3_600 - now);
    }
    if required_uses > snapshot.daily_limit.saturating_sub(snapshot.daily_count) {
        retry_after = retry_after.max((now / 86_400 + 1) * 86_400 - now);
    }
    Ok((retry_after > 0).then_some(i64::try_from(retry_after).unwrap_or(i64::MAX)))
}

fn load_hit_budget_state<C: NabContext>(
    ctx: &C,
    budget: &NewznabHitBudget,
) -> Result<StoredHitBudget, Error> {
    let Some(raw) = ctx.state_get(&budget.var_key) else {
        return Ok(StoredHitBudget::default());
    };
    codec::decode_json_slice(&raw).map_err(|error| Error::State(StateError::DecodeHitBudget(error)))
}

fn snapshot_for_budget(
    budget: &NewznabHitBudget,
    mut state: StoredHitBudget,
    now_seconds: u64,
) -> (NewznabHitBudgetSnapshot, StoredHitBudget) {
    let hour_bucket = now_seconds / 3_600;
    let day_bucket = now_seconds / 86_400;
    if state.hour_bucket != hour_bucket {
        state.hour_bucket = hour_bucket;
        state.hourly_count = 0;
    }
    if state.day_bucket != day_bucket {
        state.day_bucket = day_bucket;
        state.daily_count = 0;
    }
    (
        NewznabHitBudgetSnapshot {
            hourly_count: state.hourly_count,
            hourly_limit: budget.hourly_limit,
            daily_count: state.daily_count,
            daily_limit: budget.daily_limit,
        },
        state,
    )
}

fn capture_known_headers(response: &SharedHttpResponse) -> HashMap<String, String> {
    let mut headers = HashMap::new();
    for name in [
        "date",
        "server",
        "cf-ray",
        "cf-cache-status",
        "content-type",
        "content-length",
        "location",
        "retry-after",
        "x-retry-after",
        "ratelimit-limit",
        "ratelimit-remaining",
        "ratelimit-reset",
        "x-ratelimit-limit",
        "x-ratelimit-remaining",
        "x-ratelimit-reset",
        "x-rate-limit-limit",
        "x-rate-limit-remaining",
        "x-rate-limit-reset",
    ] {
        if let Some(value) = response
            .headers
            .get(name)
            .or_else(|| response.headers.get(&name.to_ascii_lowercase()))
            .or_else(|| response.headers.get(&name.to_ascii_uppercase()))
        {
            headers.insert(name.to_string(), value.to_string());
        }
    }
    headers
}

#[cfg(test)]
fn redact_url_for_log(url: &str) -> String {
    redact_url_for_log_with_secrets(url, &[])
}

/// `url` with its credentials replaced by `REDACTED`, for logging.
///
/// Credential-named query parameters are always redacted. A credential can
/// also sit in the path (DogNZB serves `/fetch/<id>/<apikey>`) or under a
/// parameter name nobody standardised, so every path segment and query value
/// equal to one of `secrets` — or to the value of a credential-named
/// parameter in the same URL — is redacted too.
fn redact_url_for_log_with_secrets(url: &str, secrets: &[&str]) -> String {
    let (without_fragment, fragment) = match url.split_once('#') {
        Some((head, fragment)) => (head, Some(fragment)),
        None => (url, None),
    };
    let (base, query) = match without_fragment.split_once('?') {
        Some((base, query)) => (base, Some(query)),
        None => (without_fragment, None),
    };

    let mut known_secrets: Vec<&str> = secrets
        .iter()
        .map(|secret| secret.trim())
        .filter(|secret| !secret.is_empty())
        .collect();
    if let Some(query) = query {
        known_secrets.extend(query.split('&').filter_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            (is_sensitive_query_key(key) && !value.is_empty()).then_some(value)
        }));
    }
    let is_secret = |value: &str| known_secrets.contains(&value);

    // Userinfo (`https://user:pass@host`) is a credential wherever it
    // appears, so the authority goes through the crate's one userinfo rule.
    let mut redacted = String::with_capacity(url.len());
    match base.find("://").map(|scheme_end| scheme_end + 3) {
        Some(authority_start) => {
            let path_start = base[authority_start..]
                .find('/')
                .map_or(base.len(), |slash| authority_start + slash);
            redacted.push_str(&base[..authority_start]);
            redact::push_authority(&mut redacted, &base[authority_start..path_start]);
            for (index, segment) in base[path_start..].split('/').enumerate() {
                if index > 0 {
                    redacted.push('/');
                }
                if !segment.is_empty() && is_secret(segment) {
                    redacted.push_str("REDACTED");
                } else {
                    redacted.push_str(segment);
                }
            }
        }
        None => redacted.push_str(base),
    }

    if let Some(query) = query {
        let redacted_query = query
            .split('&')
            .map(|pair| {
                let Some((key, value)) = pair.split_once('=') else {
                    return pair.to_string();
                };
                if is_sensitive_query_key(key) || is_secret(value) {
                    format!("{key}=REDACTED")
                } else {
                    format!("{key}={value}")
                }
            })
            .collect::<Vec<_>>()
            .join("&");
        redacted.push('?');
        redacted.push_str(&redacted_query);
    }
    if let Some(fragment) = fragment {
        redacted.push('#');
        redacted.push_str(fragment);
    }
    redacted
}

fn is_sensitive_query_key(key: &str) -> bool {
    matches!(
        key.trim().to_ascii_lowercase().as_str(),
        "apikey"
            | "api_key"
            | "api-key"
            | "token"
            | "api_token"
            | "key"
            | "password"
            | "pass"
            | "passkey"
            | "rsskey"
            | "authkey"
            | "auth"
            | "r"
    )
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn build_search_url(
    endpoint: &str,
    search_type: &str,
    query: Option<&str>,
    api_key: &str,
    imdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    tvdb_id: Option<&str>,
    tvrage_id: Option<&str>,
    tvmaze_id: Option<&str>,
    cat: Option<&str>,
    limit: usize,
    season: Option<u32>,
    episode: Option<u32>,
    additional_params: &str,
) -> Result<String, Error> {
    build_search_url_with_values(
        endpoint,
        search_type,
        query,
        api_key,
        imdb_id,
        tmdb_id,
        tvdb_id,
        tvrage_id,
        tvmaze_id,
        None,
        cat,
        limit,
        season,
        episode,
        additional_params,
        false,
        false,
    )
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn build_exact_search_url(
    endpoint: &str,
    search_type: &str,
    query: Option<&str>,
    api_key: &str,
    imdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    tvdb_id: Option<&str>,
    tvrage_id: Option<&str>,
    tvmaze_id: Option<&str>,
    cat: Option<&str>,
    limit: usize,
    season: Option<u32>,
    episode: Option<u32>,
    additional_params: &str,
) -> Result<String, Error> {
    build_search_url_with_values(
        endpoint,
        search_type,
        query,
        api_key,
        imdb_id,
        tmdb_id,
        tvdb_id,
        tvrage_id,
        tvmaze_id,
        None,
        cat,
        limit,
        season,
        episode,
        additional_params,
        true,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn build_search_url_with_values(
    endpoint: &str,
    search_type: &str,
    query: Option<&str>,
    api_key: &str,
    imdb_id: Option<&str>,
    tmdb_id: Option<&str>,
    tvdb_id: Option<&str>,
    tvrage_id: Option<&str>,
    tvmaze_id: Option<&str>,
    anidb_id: Option<&str>,
    cat: Option<&str>,
    limit: usize,
    season: Option<u32>,
    episode: Option<u32>,
    additional_params: &str,
    exact_values: bool,
    canonical_imdb_ids: bool,
) -> Result<String, Error> {
    let imdb_id = imdb_id.map(|id| normalize_imdbid_param_with_mode(id, canonical_imdb_ids));
    let mut url = Url::parse(endpoint).map_err(Error::InvalidEndpoint)?;

    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("t", search_type);
        if !api_key.trim().is_empty() {
            pairs.append_pair("apikey", api_key.trim());
        }
        pairs.append_pair("extended", "1");
        pairs.append_pair("limit", &limit.to_string());

        let query = if exact_values {
            query
        } else {
            query.map(str::trim)
        };
        if let Some(q) = query.filter(|value| !value.is_empty()) {
            pairs.append_pair("q", q);
        }
        if let Some(id) = imdb_id.as_deref() {
            pairs.append_pair("imdbid", id);
        }
        if let Some(id) = tmdb_id.map(str::trim).filter(|value| !value.is_empty()) {
            pairs.append_pair("tmdbid", id);
        }
        if let Some(id) = tvdb_id.map(str::trim).filter(|value| !value.is_empty()) {
            pairs.append_pair("tvdbid", id);
        }
        if let Some(id) = tvrage_id.map(str::trim).filter(|value| !value.is_empty()) {
            pairs.append_pair("rid", id);
        }
        if let Some(id) = tvmaze_id.map(str::trim).filter(|value| !value.is_empty()) {
            pairs.append_pair("tvmazeid", id);
        }
        if let Some(id) = anidb_id.map(str::trim).filter(|value| !value.is_empty()) {
            pairs.append_pair("anidbid", id);
        }
        if let Some(c) = cat.map(str::trim).filter(|value| !value.is_empty()) {
            pairs.append_pair("cat", c);
        }
        if let Some(s) = season {
            pairs.append_pair("season", &newznab_season(s));
        }
        if let Some(e) = episode {
            pairs.append_pair("ep", &e.to_string());
        }
    }

    if exact_values {
        append_additional_query_pairs_with_values(&mut url, additional_params, true);
    } else {
        append_additional_query_pairs(&mut url, additional_params);
    }

    Ok(url.to_string())
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
fn build_raw_search_url(
    endpoint: &str,
    query: Option<&str>,
    api_key: &str,
    cat: Option<&str>,
    limit: usize,
    additional_params: &str,
) -> Result<String, Error> {
    build_search_url(
        endpoint,
        "search",
        query,
        api_key,
        None,
        None,
        None,
        None,
        None,
        cat,
        limit,
        None,
        None,
        additional_params,
    )
}

fn append_additional_query_pairs(url: &mut Url, additional_params: &str) {
    append_additional_query_pairs_with_values(url, additional_params, false);
}

fn append_additional_query_pairs_with_values(
    url: &mut Url,
    additional_params: &str,
    exact_values: bool,
) {
    let normalized = additional_params
        .trim()
        .trim_start_matches('?')
        .trim_start_matches('&');
    if normalized.is_empty() {
        return;
    }

    let mut merged: BTreeMap<String, String> = url.query_pairs().into_owned().collect();
    for (raw_key, raw_value) in url::form_urlencoded::parse(normalized.as_bytes()) {
        let key = raw_key.trim();
        if key.is_empty() {
            continue;
        }

        let value = if exact_values {
            raw_value.into_owned()
        } else {
            raw_value.trim().to_string()
        };
        merged.insert(key.to_string(), value);
    }

    let query = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(merged)
        .finish();
    url.set_query(Some(&query));
}

/// Discard explicit movie identity conflicts, while retaining releases without IDs.
/// Knows the facets the plugin contract names.
pub fn retain_movie_identity_matches(response: &mut SearchResponse, req: &SearchRequest) {
    let facet = req
        .facet
        .as_deref()
        .and_then(|facet| FacetSearch::of_contract_name(facet.trim()));
    retain_movie_matches_of(response, req, facet);
}

/// [`retain_movie_identity_matches`] for a facet the context has answered for.
fn retain_movie_matches_of(
    response: &mut SearchResponse,
    req: &SearchRequest,
    facet: Option<FacetSearch>,
) {
    let id = |key: &str| req.ids.get(key).map(|v| v.trim()).filter(|v| !v.is_empty());
    let shape = determine_nab_search_shape(
        req,
        NabSearchShapeHints {
            categories: &req.categories,
            facet,
            category: req.category.as_deref(),
            imdb_id: id("imdb_id"),
            tvdb_id: id("tvdb_id"),
            tvrage_id: id("tvrage_id"),
            tvmaze_id: id("tvmaze_id"),
        },
    );
    if shape != NabSearchShape::Movie {
        return;
    }
    response
        .results
        .retain(|result| movie_identity_matches(result, id("imdb_id"), id("tmdb_id")));
}

fn movie_identity_matches(result: &SearchResult, imdb: Option<&str>, tmdb: Option<&str>) -> bool {
    [("imdb_id", imdb), ("tmdb_id", tmdb)]
        .iter()
        .all(|(key, requested)| {
            let (Some(requested), Some(returned)) = (requested, result.external_ids.get(*key))
            else {
                return true;
            };
            let requested = normalize_imdbid_param_with_mode(requested, false);
            let returned = normalize_imdbid_param_with_mode(returned, false);
            let requested = requested.trim_start_matches('0');
            let returned = returned.trim_start_matches('0');
            requested.is_empty() || returned.is_empty() || requested == returned
        })
}

/// Whether every release a successful movie lookup returned, past the page
/// size included, names a different movie. A malformed answer is left to the
/// normal error path rather than masked.
fn movie_response_has_only_conflicts(
    status: u16,
    parsed: &ParsedFeed,
    ids: NabSearchIds<'_>,
) -> bool {
    if !is_success_status(status) || parsed.provider_error.is_some() {
        return false;
    }
    let Ok(page) = &parsed.page else {
        return false;
    };
    let mut releases = page.results.iter().chain(&page.overflow).peekable();
    releases.peek().is_some()
        && releases.all(|result| !movie_identity_matches(result, ids.imdb, ids.tmdb))
}

fn normalize_imdbid_param_with_mode(raw: &str, canonical: bool) -> String {
    let trimmed = raw.trim();
    let digits = if trimmed
        .get(..2)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("tt"))
    {
        &trimmed[2..]
    } else {
        trimmed
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return trimmed.to_string();
    }
    if canonical {
        format!("tt{digits}")
    } else {
        digits.to_string()
    }
}

#[cfg(test)]
/// Minimal percent-encoding for query string values.
fn url_encode(input: &str) -> String {
    let mut output = String::with_capacity(input.len() * 2);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                output.push(byte as char)
            }
            b' ' => output.push_str("%20"),
            _ => {
                output.push('%');
                output.push_str(&format!("{byte:02X}"));
            }
        }
    }
    output
}

// ---------------------------------------------------------------------------
// Error classification
// ---------------------------------------------------------------------------

const QUOTA_EXCEEDED_MESSAGE: &str = "the indexer's request or download limit is used up";

/// Newznab 500 ("Request limit reached") and 501 ("Download limit reached"),
/// or a description that says the same without the standard code.
fn is_quota_error(code: &str, description: &str) -> bool {
    let description = description.to_ascii_lowercase();
    matches!(code.trim(), "500" | "501")
        || description.contains("request limit")
        || description.contains("download limit")
        || description.contains("api limit")
}

/// The structured error for a Newznab `<error code=".." description=".."/>`
/// answer. The upstream text only ever reaches the debug message.
fn classify_and_format_error(code: &str, description: &str) -> Error {
    let code_num: u32 = code.trim().parse().unwrap_or(0);
    let lower = description.to_ascii_lowercase();
    let (prefix, builder) = if code_num == 101
        || (code_num == 0 && (lower.contains("suspended") || lower.contains("disabled")))
    {
        (
            "Newznab account error",
            plugin_error(
                Code::AccountDisabled,
                "the indexer says the account is suspended or disabled",
            ),
        )
    } else if code_num == 0 && lower.contains("banned") {
        (
            "Newznab account error",
            plugin_error(
                Code::AccountBanned,
                "the indexer says the account is banned",
            ),
        )
    } else if (100..200).contains(&code_num)
        || (code_num == 0
            && ((lower.contains("api key") || lower.contains("apikey"))
                || lower.contains("user credentials")))
    {
        (
            "Newznab API key error",
            plugin_error(Code::InvalidApiKey, "the indexer rejected the API key"),
        )
    } else if is_quota_error(code, description) {
        (
            "Newznab rate limit",
            plugin_error(Code::QuotaExceeded, QUOTA_EXCEEDED_MESSAGE),
        )
    } else if code_num == 300 {
        (
            "Newznab error",
            plugin_error(Code::ItemNotFound, "the indexer has no such item"),
        )
    } else {
        (
            "Newznab error",
            plugin_error(
                PluginErrorCode::Temporary,
                "the indexer answered with an error",
            ),
        )
    };
    builder
        .debug(format_args!("{prefix} {code}: {description}"))
        .into_error()
}

/// The error for a non-success HTTP status on the first request of a search
/// or connection test, before any page was read: the API key is the only
/// credential a Newznab request carries, and a 404 means the configured URL
/// does not serve this API. Other statuses keep their existing handling.
fn first_page_status_error(status: u16) -> Option<Error> {
    match status {
        401 => Some(
            plugin_error(Code::InvalidApiKey, "the indexer rejected the API key")
                .debug(format_args!("the indexer answered HTTP {status}"))
                .into_error(),
        ),
        404 => Some(
            plugin_error(
                Code::EndpointNotFound,
                "the configured URL does not serve a Newznab API",
            )
            .debug(format_args!("the indexer answered HTTP {status}"))
            .into_error(),
        ),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Standard Newznab attribute extraction (used by both JSON and XML parsers)
// ---------------------------------------------------------------------------

/// Extract standard Newznab attributes that are always captured regardless
/// of the provider-specific MetadataExtractor. These are applied AFTER the
/// custom extractor runs. Response ids (`tvdbid`/`tmdbid`/`imdb`) and the
/// per-item category set feed Scryer's identity-disambiguation and
/// category-veto lanes.
fn apply_standard_attrs(
    pairs: &[(String, String)],
    result: &mut SearchResult,
    usenet_date: &mut Option<String>,
) {
    let languages_claimed = !result.languages.is_empty();
    let subtitles_claimed = !result.subtitles.is_empty();
    for (name, value) in pairs {
        let normalized = normalize_attribute_name(name);
        let trimmed = value.trim();
        let is_zero_or_empty = trimmed.is_empty() || trimmed == "0";

        match normalized.as_str() {
            "usenetdate" => {
                *usenet_date = Some(value.clone());
            }
            // Response ids. Every spelling Prowlarr, Sonarr and Radarr accept
            // lands in the SDK-typed `external_ids` map under its canonical
            // key; the legacy `response_*` keys stay for tvdb/tmdb/imdb so
            // the host's id disambiguator keeps its existing read path.
            "tvdbid" | "tvdb" if !is_zero_or_empty => {
                set_external_id(result, "tvdb_id", trimmed);
                result.provider_extra.insert(
                    "response_tvdbid".to_string(),
                    serde_json::Value::from(trimmed),
                );
            }
            "tmdbid" | "tmdb" if !is_zero_or_empty => {
                set_external_id(result, "tmdb_id", trimmed);
                result.provider_extra.insert(
                    "response_tmdbid".to_string(),
                    serde_json::Value::from(trimmed),
                );
            }
            "imdb" | "imdbid" if !is_zero_or_empty => {
                set_external_id(result, "imdb_id", trimmed);
                result.provider_extra.insert(
                    "response_imdbid".to_string(),
                    serde_json::Value::from(trimmed),
                );
            }
            "rageid" | "tvrageid" | "tvrage" | "rid" if !is_zero_or_empty => {
                set_external_id(result, "tvrage_id", trimmed);
            }
            "tvmazeid" | "tvmaze" if !is_zero_or_empty => {
                set_external_id(result, "tvmaze_id", trimmed);
            }
            "traktid" | "trakt" if !is_zero_or_empty => {
                set_external_id(result, "trakt_id", trimmed);
            }
            "doubanid" | "douban" if !is_zero_or_empty => {
                set_external_id(result, "douban_id", trimmed);
            }
            "anidbid" | "anidb" if !is_zero_or_empty => {
                set_external_id(result, "anidb_id", trimmed);
            }
            // Newznab items repeat `attr name="category"` once per category id
            // (e.g. 5000 + 5070 for a dual-categorized item). Scryer's plugin
            // adapter reads `provider_categories` as the indexer-asserted
            // category set for the identity veto lane, so every value is kept
            // in indexer order, deduped.
            "category" if !trimmed.is_empty() => {
                push_extra_list_value(result, "provider_categories", trimmed);
            }
            "prematch" | "haspretime" if value != "0" => {
                push_extra_list_value(result, "indexer_flags", "scene");
            }
            "nuked" if value != "0" => {
                push_extra_list_value(result, "indexer_flags", "nuked");
            }
            // Generic fallbacks for attributes a provider profile or the
            // plugin's own extractor may not have claimed. They never override
            // a value that is already set.
            "grabs" if result.grabs.is_none() => {
                result.grabs = parse_attr_i64(trimmed);
            }
            "language" if !languages_claimed => {
                extend_attr_list(&mut result.languages, split_attr_list(trimmed));
            }
            "subs" | "subtitles" if !subtitles_claimed => {
                extend_attr_list(&mut result.subtitles, split_attr_list(trimmed));
            }
            "genre" | "genres" if !trimmed.is_empty() => {
                for genre in split_attr_list(trimmed) {
                    push_extra_list_value(result, "genres", &genre);
                }
            }
            "tag" | "tags" if !trimmed.is_empty() => {
                for tag in split_attr_list(trimmed) {
                    push_extra_list_value(result, "tags", &tag);
                }
            }
            "year" | "imdbyear" if !is_zero_or_empty => {
                if let Some(year) = parse_attr_i64(trimmed) {
                    insert_extra_if_absent(result, "year", serde_json::Value::from(year));
                }
            }
            "imdbtitle" if !trimmed.is_empty() => {
                insert_extra_if_absent(result, "imdb_title", serde_json::Value::from(trimmed));
            }
            "coverurl" | "poster" | "posterurl" if !trimmed.is_empty() => {
                insert_extra_if_absent(result, "poster_url", serde_json::Value::from(trimmed));
            }
            "files" => {
                if let Some(files) = parse_attr_i64(trimmed) {
                    insert_extra_if_absent(result, "files", serde_json::Value::from(files));
                }
            }
            "seeders" | "peers" | "leechers" | "minimumseedtime" => {
                if let Some(parsed) = parse_attr_i64(trimmed) {
                    insert_extra_if_absent(result, &normalized, serde_json::Value::from(parsed));
                }
            }
            "downloadvolumefactor" | "uploadvolumefactor" | "minimumratio" => {
                if let Some(parsed) = parse_attr_f64(trimmed) {
                    insert_extra_if_absent(result, &normalized, serde_json::Value::from(parsed));
                }
            }
            "infohash" => {
                if let Some(hash) = scryer_plugin_sdk::indexer::normalize_info_hash(Some(trimmed)) {
                    insert_extra_if_absent(result, "info_hash", serde_json::Value::from(hash));
                }
            }
            "magneturl" | "magnet" if trimmed.starts_with("magnet:") => {
                insert_extra_if_absent(result, "magnet_uri", serde_json::Value::from(trimmed));
            }
            // Book and music attributes Prowlarr forwards verbatim. Kept as
            // plain strings so a future consumer does not need a parser change.
            "author" | "booktitle" | "publisher" | "artist" | "album" | "label" | "track"
                if !trimmed.is_empty() =>
            {
                let key = match normalized.as_str() {
                    "booktitle" => "book_title",
                    other => other,
                };
                insert_extra_if_absent(result, key, serde_json::Value::from(trimmed));
            }
            _ => {}
        }
    }
}

fn set_external_id(result: &mut SearchResult, key: &str, value: &str) {
    result
        .external_ids
        .entry(key.to_string())
        .or_insert_with(|| value.to_string());
}

fn insert_extra_if_absent(result: &mut SearchResult, key: &str, value: serde_json::Value) {
    result
        .provider_extra
        .entry(key.to_string())
        .or_insert(value);
}

fn push_extra_list_value(result: &mut SearchResult, key: &str, value: &str) {
    let list = result
        .provider_extra
        .entry(key.to_string())
        .or_insert_with(|| serde_json::Value::Array(vec![]));
    if let serde_json::Value::Array(arr) = list {
        let candidate = serde_json::Value::from(value);
        if !arr.contains(&candidate) {
            arr.push(candidate);
        }
    }
}

/// Multi-valued Newznab attributes arrive either repeated (one `attr` per
/// value), dash-joined (`English - French`), or comma-joined (`Drama, Crime`).
fn split_attr_list(value: &str) -> Vec<String> {
    let mut values = Vec::new();
    for part in value.split(',').flat_map(|part| part.split(" - ")) {
        let part = part.trim();
        if !part.is_empty() && !values.iter().any(|existing| existing == part) {
            values.push(part.to_string());
        }
    }
    values
}

fn parse_attr_i64(value: &str) -> Option<i64> {
    value.trim().replace(',', "").parse::<i64>().ok()
}

fn parse_attr_f64(value: &str) -> Option<f64> {
    value.trim().parse::<f64>().ok()
}

fn apply_provider_extra_fields(result: &mut SearchResult) {
    let seeders = extra_i64(&result.provider_extra, "seeders");
    let raw_peers = extra_i64(&result.provider_extra, "peers");
    let leechers = extra_i64(&result.provider_extra, "leechers").or_else(|| {
        seeders
            .zip(raw_peers)
            .and_then(|(seeders, peers)| peers.checked_sub(seeders))
    });
    let peers = raw_peers.or_else(|| {
        seeders
            .zip(leechers)
            .and_then(|(seeders, leechers)| seeders.checked_add(leechers))
    });

    if result.seeders.is_none() {
        result.seeders = seeders;
    }
    if result.peers.is_none() {
        result.peers = peers;
    }
    if result.leechers.is_none() {
        result.leechers = leechers;
    }
    if result.download_volume_factor.is_none() {
        result.download_volume_factor = extra_f64(&result.provider_extra, "downloadvolumefactor");
    }
    if result.upload_volume_factor.is_none() {
        result.upload_volume_factor = extra_f64(&result.provider_extra, "uploadvolumefactor");
    }
    if result.minimum_seed_ratio.is_none() {
        result.minimum_seed_ratio = extra_f64(&result.provider_extra, "minimumratio");
    }
    if result.minimum_seed_time_minutes.is_none() {
        // Torznab carries the minimum seed time in seconds; the result field
        // is minutes. Round up, so a goal is never shorter than the tracker's.
        result.minimum_seed_time_minutes = extra_i64(&result.provider_extra, "minimumseedtime")
            .map(|seconds| seconds.saturating_add(59).div_euclid(60));
    }
    if result.info_hash_v1.is_none() {
        result.info_hash_v1 = extra_string(&result.provider_extra, "info_hash");
    }
    if result.magnet_url.is_none() {
        result.magnet_url = extra_string(&result.provider_extra, "magnet_uri");
    }

    let mut flags = result.indexer_flags.clone();
    extend_flags(
        &mut flags,
        extra_string_array(&result.provider_extra, "indexer_flags"),
    );

    if result
        .provider_extra
        .get("freeleech")
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
    {
        push_flag(&mut flags, "freeleech");
    }

    if let Some(download_factor) = result.download_volume_factor {
        if (download_factor - 0.5).abs() < f64::EPSILON {
            push_flag(&mut flags, "halfleech");
        } else if (download_factor - 0.75).abs() < f64::EPSILON {
            push_flag(&mut flags, "freeleech25");
        } else if (download_factor - 0.25).abs() < f64::EPSILON {
            push_flag(&mut flags, "freeleech75");
        } else if (download_factor - 0.0).abs() < f64::EPSILON {
            push_flag(&mut flags, "freeleech");
        }
    }

    if result
        .upload_volume_factor
        .is_some_and(|value| (value - 2.0).abs() < f64::EPSILON)
    {
        push_flag(&mut flags, "doubleupload");
    }

    // Prowlarr's shared IndexerFlag vocabulary, as forwarded through its
    // `tag` attrs. Anything else stays in `tags` without becoming a flag.
    for tag in extra_string_array(&result.provider_extra, "tags") {
        let tag = tag.trim().to_ascii_lowercase();
        if is_prowlarr_flag_tag(&tag) {
            push_flag(&mut flags, &tag);
        }
    }

    result.indexer_flags = flags;
}

fn is_prowlarr_flag_tag(tag: &str) -> bool {
    matches!(
        tag,
        "internal"
            | "scene"
            | "freeleech"
            | "neutralleech"
            | "halfleech"
            | "exclusive"
            | "doubleupload"
            | "nuked"
    )
}

fn extra_i64(extra: &HashMap<String, serde_json::Value>, key: &str) -> Option<i64> {
    extra.get(key).and_then(|value| value.as_i64())
}

fn extra_f64(extra: &HashMap<String, serde_json::Value>, key: &str) -> Option<f64> {
    extra.get(key).and_then(|value| value.as_f64())
}

fn extra_string(extra: &HashMap<String, serde_json::Value>, key: &str) -> Option<String> {
    extra
        .get(key)
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn extra_string_array(extra: &HashMap<String, serde_json::Value>, key: &str) -> Vec<String> {
    extra
        .get(key)
        .and_then(|value| value.as_array())
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn extend_flags(flags: &mut Vec<String>, values: Vec<String>) {
    for value in values {
        push_flag(flags, &value);
    }
}

fn push_flag(flags: &mut Vec<String>, value: &str) {
    let normalized = value.trim().to_ascii_lowercase();
    if !normalized.is_empty() && !flags.iter().any(|existing| existing == &normalized) {
        flags.push(normalized);
    }
}

/// Newznab's reference implementation emits `<newznab:limits api_max=…
/// grab_max=…/>`; NNTmux emits `<newznab:apilimits apimax=… grabmax=…/>` per
/// its own published spec. Both name the same channel-level element, so both
/// are accepted, with or without a namespace prefix.
fn is_api_limits_element(qualified_name: &str) -> bool {
    matches!(
        qualified_name.rsplit(':').next().unwrap_or(qualified_name),
        "limits" | "apilimits"
    )
}

/// Accepts either spelling of each limits attribute. A value that does not
/// parse leaves the field alone rather than clearing a value an earlier
/// attribute already supplied.
fn apply_api_limit_attribute(limits: &mut ApiLimits, key: &str, value: &str) {
    let field = match key {
        "api_current" | "apicurrent" => &mut limits.api_current,
        "api_max" | "apimax" => &mut limits.api_max,
        "grab_current" | "grabcurrent" => &mut limits.grab_current,
        "grab_max" | "grabmax" => &mut limits.grab_max,
        _ => return,
    };
    if let Ok(parsed) = value.trim().parse() {
        *field = Some(parsed);
    }
}

/// A plain `<category>` element (Prowlarr emits one per category id next to
/// the `attr` form; some indexers emit only the element) joins the attribute
/// pairs when it carries a numeric Newznab id. Human-readable names such as
/// `TV > HD` are not ids and are left out.
fn push_category_element(text: &str, attrs: &mut Vec<(String, String)>) {
    let trimmed = text.trim();
    if !trimmed.is_empty() && trimmed.chars().all(|ch| ch.is_ascii_digit()) {
        attrs.push(("category".to_string(), trimmed.to_string()));
    }
}

/// Append the text an entity or character reference stands for. A named entity
/// XML does not predefine is kept as written rather than dropped.
fn push_general_ref(text: &mut String, reference: &BytesRef<'_>) {
    if let Ok(Some(ch)) = reference.resolve_char_ref() {
        text.push(ch);
        return;
    }
    let name = reference.xml10_content();
    match resolve_predefined_entity(&name) {
        Some(resolved) => text.push_str(resolved),
        None => {
            text.push('&');
            text.push_str(&name);
            text.push(';');
        }
    }
}

/// An attribute's value with entity and character references resolved, or
/// the raw value when it holds a reference XML does not define.
fn unescaped_attr_value(attr: &Attribute<'_>) -> String {
    normalized_attr_value(attr).unwrap_or_else(|| attr.value.to_string())
}

fn parse_enclosure_attrs(
    e: &quick_xml::events::BytesStart<'_>,
    download_url: &mut Option<String>,
    size_bytes: &mut Option<i64>,
    enclosure_type: &mut Option<String>,
) {
    let mut candidate_url = None;
    let mut candidate_size = None;
    let mut candidate_type = None;

    for attr in e.attributes().flatten() {
        match attr.key.as_ref() {
            "url" => {
                candidate_url = normalized_attr_value(&attr);
            }
            "length" => {
                candidate_size = normalized_attr_value(&attr)
                    .and_then(|v| v.replace(',', "").parse::<i64>().ok());
            }
            "type" => {
                candidate_type = normalized_attr_value(&attr);
            }
            _ => {}
        }
    }

    let candidate_is_nzb = candidate_type
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("application/x-nzb"));
    let current_is_nzb = enclosure_type
        .as_deref()
        .is_some_and(|value| value.eq_ignore_ascii_case("application/x-nzb"));
    let should_replace = download_url.is_none() || (candidate_is_nzb && !current_is_nzb);

    if should_replace && candidate_url.is_some() {
        *download_url = candidate_url;
        *size_bytes = candidate_size;
        *enclosure_type = candidate_type;
    }
}

#[derive(Debug, Clone)]
struct NewznabCategoryOption {
    id: i64,
    name: String,
    subcategories: Vec<NewznabCategoryOption>,
}

/// Serve one provider action.
///
/// The command ABI carries the action name as its own typed field, so the
/// legacy hunt through `action`/`name`/`providerAction` keys of an untyped
/// request body is gone. An unknown action still answers with an empty payload
/// rather than an error: the settings UI probes for optional actions, and a
/// hard failure there would read as a broken indexer rather than an absent
/// option list.
pub async fn execute_provider_action<C: NabContext>(
    ctx: &C,
    request: PluginActionRequest,
) -> Result<PluginActionResponse, Error> {
    let payload = match request.action.trim() {
        "newznabCategories" => newznab_categories(ctx).await,
        _ => serde_json::json!({}),
    };

    Ok(PluginActionResponse { payload })
}

/// Validate a connection using configuration selected by the owning plugin.
/// The Newznab plugin exposes this probe; shared provider actions do not.
pub async fn newznab_connection_test<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
) -> Result<serde_json::Value, Error> {
    let endpoint = build_endpoint(&config.base_url, &config.api_path)?;
    let (status, body) = execute_search(
        ctx,
        &endpoint,
        "search",
        None,
        &config.api_key,
        None,
        None,
        None,
        None,
        None,
        None, // no anidb_id
        None,
        1,
        None,
        None,
        &connection_test_additional_params(&config.additional_params),
        &config.http_behavior,
        false,
    )
    .await?;
    validate_newznab_connection_feed(status, &body, 1)?;

    Ok(serde_json::json!({
        "version": 1,
        "validated": true,
    }))
}

fn connection_test_additional_params(additional_params: &str) -> String {
    // The probe remains small even when the configured search extras set a limit.
    format!("{additional_params}&limit=1")
}

fn validate_newznab_connection_feed(
    status: u16,
    body: &str,
    page_size: usize,
) -> Result<(), Error> {
    let parsed = parse_feed(
        body,
        FeedOptions {
            limit: page_size,
            extract: extract_base_metadata,
            profile: None,
            keep_overflow: false,
        },
        READ_TO_END,
    )?;
    if let Some(error) = parsed.provider_error {
        return Err(classify_and_format_error(&error.code, &error.description));
    }
    if status >= 400 {
        if let Some(error) = first_page_status_error(status) {
            return Err(error);
        }
        if !is_success_status(status) {
            return Err(Error::ConnectionFeedStatus { status });
        }
    }

    let page = parsed.page.map_err(|failure| {
        plugin_error(
            Code::InvalidResponse,
            "the indexer answered with a feed that could not be read",
        )
        .debug(failure)
        .into_error()
    })?;
    if page.results.is_empty() {
        return plugin_error(
            PluginErrorCode::Temporary,
            "the indexer returned no results for the connection test",
        )
        .debug("Newznab connection feed was valid but returned no results")
        .err();
    }
    Ok(())
}

async fn newznab_categories<C: NabContext>(ctx: &C) -> serde_json::Value {
    let categories = match NewznabConfig::from_context(ctx) {
        Ok(config) => fetch_categories(ctx, &config).await.ok(),
        Err(_) => None,
    };

    serde_json::json!({
        "options": category_options(categories),
    })
}

/// Fetch category options using the owning plugin's normalized configuration.
pub async fn newznab_categories_with_config<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
) -> serde_json::Value {
    serde_json::json!({ "options": category_options(fetch_categories(ctx, config).await.ok()) })
}

async fn fetch_categories<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
) -> Result<Vec<NewznabCategoryOption>, Error> {
    let endpoint = build_endpoint(&config.base_url, &config.api_path)?;
    let caps = fetch_capabilities(ctx, config, &endpoint).await?;
    // The settings probe already paid for the document; keep its search modes
    // warm so the next search does not spend a hit on the same answer.
    remember_search_caps(
        ctx,
        &config.http_behavior,
        &endpoint,
        caps.searching.clone(),
        SEARCH_CAPS_TTL_SECS,
    );
    Ok(caps.categories)
}

/// Everything the engine reads out of a `t=caps` document.
#[derive(Clone, Debug, Default)]
struct NewznabCapabilities {
    categories: Vec<NewznabCategoryOption>,
    /// `None` when the document carries no `<searching>` block; the engine then
    /// keeps its permissive request shape.
    searching: Option<NewznabSearchCaps>,
}

async fn fetch_capabilities<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    endpoint: &str,
) -> Result<NewznabCapabilities, Error> {
    let mut params = vec![("t".to_string(), "caps".to_string())];
    if !config.api_key.is_empty() {
        params.push(("apikey".to_string(), config.api_key.clone()));
    }
    let url = append_query_pairs(endpoint, &params);
    let (status, body) = polite_http_get_redacting(
        ctx,
        &url,
        "application/rss+xml, application/xml, text/xml",
        &config.http_behavior,
        &[],
    )
    .await?;
    if !(200..300).contains(&status) {
        return Err(Error::CapabilitiesStatus { status });
    }

    Ok(parse_capabilities(body.as_bytes()))
}

/// How long a parsed `<searching>` block stays authoritative (Prowlarr keeps
/// caps for seven days as well).
const SEARCH_CAPS_TTL_SECS: u64 = 7 * 86_400;
/// How long a failed caps fetch is remembered before the next search retries it.
const SEARCH_CAPS_RETRY_SECS: u64 = 3_600;

#[derive(Debug, Serialize, Deserialize)]
struct StoredSearchCaps {
    endpoint: String,
    fetched_at: u64,
    expires_at: u64,
    searching: Option<NewznabSearchCaps>,
}

fn fnv1a64(value: &str) -> u64 {
    value.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn search_caps_state_key(behavior: &NewznabHttpBehavior, endpoint: &str) -> String {
    format!(
        "newznab:{}:search-caps:{:016x}",
        behavior.plugin_id,
        fnv1a64(endpoint)
    )
}

/// `Some(caps)` when the stored record is for this endpoint and still fresh;
/// the inner `None` is a remembered "no searching block / fetch failed".
fn cached_search_caps(
    raw: Option<&[u8]>,
    endpoint: &str,
    now: u64,
) -> Option<Option<NewznabSearchCaps>> {
    let stored: StoredSearchCaps = codec::decode_json_slice(raw?).ok()?;
    if stored.endpoint != endpoint || now >= stored.expires_at || stored.fetched_at > now {
        return None;
    }
    Some(stored.searching)
}

fn remember_search_caps<C: NabContext>(
    ctx: &C,
    behavior: &NewznabHttpBehavior,
    endpoint: &str,
    searching: Option<NewznabSearchCaps>,
    ttl_seconds: u64,
) {
    let key = search_caps_state_key(behavior, endpoint);
    let now = current_epoch_seconds(ctx);
    let record = StoredSearchCaps {
        endpoint: endpoint.to_string(),
        fetched_at: now,
        expires_at: now.saturating_add(ttl_seconds),
        searching,
    };
    let Ok(encoded) = codec::encode_json(&record) else {
        return;
    };
    // One attempt is enough: a concurrent search that won the swap stored the
    // same answer for the same endpoint.
    let expected = ctx.state_get(&key);
    let _ = ctx.state_cas(&key, expected.as_deref(), Some(&encoded));
}

/// The search modes to plan against, fetched at most once per TTL per
/// endpoint. Only deadline and hit-budget failures propagate; any other
/// problem leaves the engine on its permissive request shape for an hour.
async fn resolve_search_caps<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    endpoint: &str,
) -> Result<Option<NewznabSearchCaps>, Error> {
    let endpoint_str = endpoint;
    let key = search_caps_state_key(&config.http_behavior, endpoint_str);
    let raw = ctx.state_get(&key);
    if let Some(cached) =
        cached_search_caps(raw.as_deref(), endpoint_str, current_epoch_seconds(ctx))
    {
        return Ok(cached);
    }

    match fetch_capabilities(ctx, config, endpoint).await {
        Ok(caps) => {
            match &caps.searching {
                Some(searching) => log!(
                    ctx,
                    LogLevel::Info,
                    "caps: {} advertises {}",
                    config.http_behavior.plugin_id,
                    searching.summary()
                ),
                None => log!(
                    ctx,
                    LogLevel::Info,
                    "caps: {} advertises no <searching> block; keeping permissive request shape",
                    config.http_behavior.plugin_id
                ),
            }
            remember_search_caps(
                ctx,
                &config.http_behavior,
                endpoint_str,
                caps.searching.clone(),
                SEARCH_CAPS_TTL_SECS,
            );
            Ok(caps.searching)
        }
        Err(error @ (Error::Plugin(_) | Error::HitBudgetExhausted(_))) => Err(error),
        Err(error) if error.ends_operation() => Err(error),
        Err(error) => {
            log!(
                ctx,
                LogLevel::Warn,
                "caps: {} capabilities fetch failed; keeping permissive request shape for {}s: {}",
                config.http_behavior.plugin_id,
                SEARCH_CAPS_RETRY_SECS,
                error
            );
            remember_search_caps(
                ctx,
                &config.http_behavior,
                endpoint_str,
                None,
                SEARCH_CAPS_RETRY_SECS,
            );
            Ok(None)
        }
    }
}

/// `resolve_search_caps` for the search entry points: a hit-budget refusal or
/// deadline while fetching caps is reported the way the search request itself
/// would report it.
async fn resolve_search_caps_for_search<C: NabContext>(
    ctx: &C,
    config: &NewznabConfig,
    endpoint: &str,
) -> Result<Option<NewznabSearchCaps>, Error> {
    match resolve_search_caps(ctx, config, endpoint).await {
        Ok(caps) => Ok(caps),
        Err(error @ Error::Plugin(_)) => Err(error),
        Err(error) if error.ends_operation() => Err(error),
        Err(error) => {
            let rate_limited = is_hit_budget_exhausted_error(&error);
            let retry_after_seconds = if rate_limited {
                hit_budget_retry_after_seconds(ctx, &config.http_behavior, 1)?
            } else {
                None
            };
            Err(incomplete_newznab_search_error(
                newznab_search_response(Vec::new(), &ApiLimits::default()),
                if rate_limited {
                    IndexerSearchIncompleteReason::RateLimited
                } else {
                    IndexerSearchIncompleteReason::UpstreamFailure
                },
                retry_after_seconds,
                false,
                None,
                error.to_string(),
            ))
        }
    }
}

fn append_query_pairs(base_url: &str, params: &[(String, String)]) -> String {
    let Ok(mut url) = Url::parse(base_url) else {
        return base_url.to_string();
    };
    {
        let mut pairs = url.query_pairs_mut();
        for (key, value) in params {
            pairs.append_pair(key, value);
        }
    }
    url.to_string()
}

fn parse_capabilities(body: &[u8]) -> NewznabCapabilities {
    let mut reader = codec::caps_reader(body);
    let mut categories = Vec::new();
    let mut current_category: Option<NewznabCategoryOption> = None;
    let mut in_categories = false;
    let mut searching: Option<NewznabSearchCaps> = None;
    let mut in_searching = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(event)) if event.name().as_ref() == "searching" => {
                in_searching = true;
                searching.get_or_insert_with(NewznabSearchCaps::default);
            }
            Ok(Event::Empty(event)) if event.name().as_ref() == "searching" => {
                searching.get_or_insert_with(NewznabSearchCaps::default);
            }
            Ok(Event::End(event)) if event.name().as_ref() == "searching" => {
                in_searching = false;
            }
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) if in_searching => {
                if let Some(caps) = searching.as_mut() {
                    apply_search_mode(caps, &event);
                }
            }
            Ok(Event::Start(event)) if event.name().as_ref() == "categories" => {
                in_categories = true;
            }
            Ok(Event::End(event)) if event.name().as_ref() == "categories" => {
                if let Some(category) = current_category.take() {
                    categories.push(category);
                }
                in_categories = false;
            }
            Ok(Event::Start(event)) if in_categories && event.name().as_ref() == "category" => {
                if let Some(category) = current_category.take() {
                    categories.push(category);
                }
                current_category = category_from_attrs(&event);
            }
            Ok(Event::Empty(event)) if in_categories && event.name().as_ref() == "category" => {
                if let Some(category) = current_category.take() {
                    categories.push(category);
                }
                if let Some(category) = category_from_attrs(&event) {
                    categories.push(category);
                }
            }
            Ok(Event::Empty(event)) if in_categories && event.name().as_ref() == "subcat" => {
                if let (Some(category), Some(subcategory)) =
                    (current_category.as_mut(), category_from_attrs(&event))
                {
                    category.subcategories.push(subcategory);
                }
            }
            Ok(Event::Start(event)) if in_categories && event.name().as_ref() == "subcat" => {
                if let (Some(category), Some(subcategory)) =
                    (current_category.as_mut(), category_from_attrs(&event))
                {
                    category.subcategories.push(subcategory);
                }
            }
            Ok(Event::Eof) => {
                if let Some(category) = current_category.take() {
                    categories.push(category);
                }
                break;
            }
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    NewznabCapabilities {
        categories,
        searching,
    }
}

/// Fill one `<searching>` child. A listed element without `available` counts
/// as available (its presence is the advertisement); a missing
/// `supportedParams` defaults to `q` the way Prowlarr and Sonarr read it.
fn apply_search_mode(caps: &mut NewznabSearchCaps, event: &quick_xml::events::BytesStart<'_>) {
    let name = event.name();
    let slot = match name.as_ref() {
        "search" => &mut caps.search,
        "tv-search" => &mut caps.tv_search,
        "movie-search" => &mut caps.movie_search,
        "audio-search" => &mut caps.audio_search,
        "book-search" => &mut caps.book_search,
        _ => return,
    };
    let available = attr_value(event, "available")
        .map(|value| value.eq_ignore_ascii_case("yes"))
        .unwrap_or(true);
    let params = match attr_value(event, "supportedParams") {
        Some(raw) => {
            let mut params: Vec<String> = Vec::new();
            for param in raw
                .split(',')
                .map(|value| value.trim().to_ascii_lowercase())
                .filter(|value| !value.is_empty())
            {
                if !params.contains(&param) {
                    params.push(param);
                }
            }
            params
        }
        None => vec!["q".to_string()],
    };
    *slot = NewznabSearchMode { available, params };
}

fn category_from_attrs(event: &quick_xml::events::BytesStart<'_>) -> Option<NewznabCategoryOption> {
    let id = attr_value(event, "id")?.parse::<i64>().ok()?;
    let name = attr_value(event, "name").unwrap_or_else(|| id.to_string());
    Some(NewznabCategoryOption {
        id,
        name,
        subcategories: Vec::new(),
    })
}

fn attr_value(event: &quick_xml::events::BytesStart<'_>, name: &str) -> Option<String> {
    event
        .attributes()
        .flatten()
        .find(|attr| attr.key.as_ref() == name)
        .and_then(|attr| normalized_attr_value(&attr).map(|value| value.trim().to_string()))
        .filter(|value| !value.is_empty())
}

fn normalized_attr_value(attr: &Attribute<'_>) -> Option<String> {
    attr.normalized_value(XmlVersion::Implicit1_0)
        .ok()
        .map(|value| value.to_string())
}

fn category_options(categories: Option<Vec<NewznabCategoryOption>>) -> Vec<serde_json::Value> {
    let mut categories = categories.unwrap_or_else(default_newznab_categories);
    categories.retain(|category| !matches!(category.id, 1000 | 3000 | 4000 | 6000 | 7000));
    categories.sort_by_key(|category| {
        let unimportant = matches!(category.id, 0 | 2000);
        (unimportant, category.id)
    });

    let mut options = Vec::new();
    for category in categories {
        options.push(serde_json::json!({
            "value": category.id,
            "name": category.name,
            "hint": format!("({})", category.id),
        }));

        let mut subcategories = category.subcategories;
        subcategories.sort_by_key(|subcategory| subcategory.id);
        for subcategory in subcategories {
            options.push(serde_json::json!({
                "value": subcategory.id,
                "name": subcategory.name,
                "hint": format!("({})", subcategory.id),
                "parentValue": category.id,
            }));
        }
    }

    options
}

fn default_newznab_categories() -> Vec<NewznabCategoryOption> {
    vec![NewznabCategoryOption {
        id: 5000,
        name: "TV".to_string(),
        subcategories: vec![
            (5070, "Anime"),
            (5080, "Documentary"),
            (5020, "Foreign"),
            (5040, "HD"),
            (5045, "UHD"),
            (5050, "Other"),
            (5030, "SD"),
            (5060, "Sport"),
            (5010, "WEB-DL"),
        ]
        .into_iter()
        .map(|(id, name)| NewznabCategoryOption {
            id,
            name: name.to_string(),
            subcategories: Vec::new(),
        })
        .collect(),
    }]
}

#[cfg(test)]
use feed::{
    parse_error_json, parse_error_xml, parse_newznab_feed, parse_newznab_json, parse_newznab_xml,
};

/// Whether a body offers no releases, as the search tiers judge it.
#[cfg(test)]
fn is_empty_response(body: &str) -> bool {
    feed::parse_whole_feed(
        body,
        FeedOptions {
            limit: 0,
            extract: extract_base_metadata,
            profile: None,
            keep_overflow: false,
        },
    )
    .looks_empty
}

/// Read a body the way a search tier does, with the base extractor.
#[cfg(test)]
fn read_page(body: &str, limit: usize, keep_overflow: bool) -> ParsedFeed {
    feed::parse_whole_feed(
        body,
        FeedOptions {
            limit,
            extract: extract_base_metadata,
            profile: None,
            keep_overflow,
        },
    )
}

/// A context with nothing behind it: every request fails in transport, the
/// clocks read zero, and no configuration, profile or state exists.
#[cfg(test)]
struct InertContext;

#[cfg(test)]
impl NabContext for InertContext {
    async fn http(
        &self,
        _request: PluginHttpRequest,
    ) -> Result<PluginHttpResponse, TransportError> {
        Err(TransportError::Transport)
    }

    async fn sleep(&self, _duration_ms: u64) {}

    fn monotonic_now_ms(&self) -> u64 {
        0
    }

    fn operation_deadline_monotonic_ms(&self) -> u64 {
        0
    }

    fn wall_now_ms(&self) -> u64 {
        0
    }

    fn config_get(&self, _key: &str) -> Option<String> {
        None
    }

    fn provider_profile(&self) -> Result<Option<&PluginNewznabProfile>, InvalidProviderProfile> {
        Ok(None)
    }

    fn state_get(&self, _key: &str) -> Option<Vec<u8>> {
        None
    }

    fn state_cas(&self, _key: &str, _expected: Option<&[u8]>, _replacement: Option<&[u8]>) -> bool {
        false
    }

    fn log(&self, _level: LogLevel, _message: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movie_text_query_carries_the_year_once() {
        assert_eq!(with_movie_year("1917".into(), Some(2019)), "1917 2019");
        assert_eq!(
            with_movie_year("Amber Circuit".into(), Some(2021)),
            "Amber Circuit 2021"
        );
        assert_eq!(
            with_movie_year("Amber Circuit 2021".into(), Some(2021)),
            "Amber Circuit 2021"
        );
        assert_eq!(with_movie_year("2021".into(), Some(2021)), "2021 2021");
        assert_eq!(
            with_movie_year("Amber Circuit".into(), None),
            "Amber Circuit"
        );
    }

    #[test]
    fn specials_send_season_double_zero() {
        let url = build_search_url(
            "https://indexer.example/api",
            "tvsearch",
            None,
            "key",
            None,
            None,
            Some("123"),
            None,
            None,
            Some("5000"),
            100,
            Some(0),
            Some(3),
            "",
        )
        .unwrap();
        assert!(url.contains("season=00"), "{url}");
        let url = build_search_url(
            "https://indexer.example/api",
            "tvsearch",
            None,
            "key",
            None,
            None,
            Some("123"),
            None,
            None,
            Some("5000"),
            100,
            Some(4),
            Some(3),
            "",
        )
        .unwrap();
        assert!(url.contains("season=4&"), "{url}");
    }

    #[test]
    fn response_format_respects_provider_support_and_preserves_other_parameters() {
        for (allowed, requested, expected) in [
            (vec!["xml"], Some("json"), Some("xml")),
            (vec!["xml"], None, Some("xml")),
            (vec!["xml", "json"], Some("json"), Some("json")),
            (vec!["xml", "json"], Some("xml"), Some("xml")),
            (vec!["xml", "json"], None, Some("xml")),
            (vec!["json"], Some("xml"), Some("json")),
            (vec![], Some("json"), Some("json")),
            (vec![], None, None),
        ] {
            let mut parameters = BTreeMap::from([("extended".into(), "1".into())]);
            if let Some(requested) = requested {
                parameters.insert("o".into(), requested.into());
            }
            apply_response_format(
                &mut parameters,
                &allowed.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            );
            assert_eq!(
                parameters.get("o").map(String::as_str),
                expected,
                "{allowed:?}"
            );
            assert_eq!(parameters.get("extended").map(String::as_str), Some("1"));
        }
    }

    #[test]
    fn large_xml_feed_keeps_item_state_local_and_bounds_retained_results() {
        use std::fmt::Write as _;

        const ITEM_COUNT: usize = 2_048;
        const RESULT_LIMIT: usize = 17;
        let mut feed = String::from("<rss><channel>");
        for index in 0..ITEM_COUNT {
            write!(feed, "<item><title>Synthetic Item {index}</title>").unwrap();
            if index.is_multiple_of(2) {
                write!(
                    feed,
                    "<guid>guid-{index}</guid><enclosure url=\"https://example.invalid/{index}.nzb\" length=\"{}\" type=\"application/x-nzb\"/><attr name=\"language\" value=\"First - Second\"/><attr name=\"grabs\" value=\"10\"/>",
                    1_000 + index
                )
                .unwrap();
            }
            feed.push_str("</item>");
        }
        feed.push_str("</channel></rss>");

        let (results, _, item_count) =
            parse_newznab_feed(&feed, true, RESULT_LIMIT, extract_base_metadata).unwrap();

        assert_eq!(item_count, ITEM_COUNT);
        assert_eq!(results.len(), RESULT_LIMIT);
        assert_eq!(
            results.last().map(|result| result.title.as_str()),
            Some("Synthetic Item 16")
        );

        assert_eq!(results[0].guid.as_deref(), Some("guid-0"));
        assert_eq!(results[0].size_bytes, Some(1_000));
        assert_eq!(results[0].grabs, Some(10));
        assert_eq!(results[0].languages, vec!["First", "Second"]);

        assert!(results[1].guid.is_none());
        assert!(results[1].download_url.is_none());
        assert!(results[1].size_bytes.is_none());
        assert!(results[1].grabs.is_none());
        assert!(results[1].languages.is_empty());
    }

    #[test]
    fn known_profile_identity_is_exposed_without_credentials() {
        let (_, _, known_extra) = extract_mapped_metadata(&[], &[], Some("profile-fixture"));
        assert_eq!(
            known_extra
                .get("newznab_profile_id")
                .and_then(|value| value.as_str()),
            Some("profile-fixture")
        );

        let (_, _, custom_extra) = extract_mapped_metadata(&[], &[], None);
        assert!(!custom_extra.contains_key("newznab_profile_id"));
    }

    #[test]
    fn empty_profile_mappings_preserve_conservative_metadata() {
        let pairs = vec![
            ("language".to_string(), "First - Second".to_string()),
            ("grabs".to_string(), "1,234".to_string()),
            ("password".to_string(), "protected".to_string()),
        ];
        let (languages, grabs, extra) =
            extract_profile_or_base_metadata(&pairs, &[], Some("custom"));

        assert_eq!(languages, vec!["First", "Second"]);
        assert_eq!(grabs, Some(1_234));
        assert_eq!(
            extra
                .get("password_protected")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
        assert!(!extra.contains_key("newznab_profile_id"));
    }

    #[test]
    fn typed_profile_mappings_control_names_and_value_parsing() {
        use scryer_plugin_sdk::{
            PluginNewznabAttributeValueKind as Kind, PluginNewznabCanonicalAttribute as Field,
            PluginNewznabResponseAttributeMapping,
        };

        let pairs = vec![
            ("counter-value".to_string(), "1,234".to_string()),
            ("spoken-metadata".to_string(), "First - Second".to_string()),
        ];
        let mappings = vec![
            PluginNewznabResponseAttributeMapping {
                provider_names: vec!["counter_value".to_string()],
                canonical_field: Field::Comments,
                value_kind: Kind::Integer,
            },
            PluginNewznabResponseAttributeMapping {
                provider_names: vec!["spoken_metadata".to_string()],
                canonical_field: Field::Languages,
                value_kind: Kind::DashSeparatedList,
            },
        ];

        let (languages, _, extra) = extract_mapped_metadata(&pairs, &mappings, None);
        assert_eq!(languages, vec!["First", "Second"]);
        assert_eq!(
            extra.get("comments").and_then(|value| value.as_i64()),
            Some(1234)
        );

        let mut changed_name = mappings.clone();
        changed_name[0].provider_names = vec!["different_counter".to_string()];
        let (_, _, extra) = extract_mapped_metadata(&pairs, &changed_name, None);
        assert!(!extra.contains_key("comments"));

        let mut changed_kind = mappings;
        changed_kind[0].value_kind = Kind::CommaSeparatedList;
        let (_, _, extra) = extract_mapped_metadata(&pairs, &changed_kind, None);
        assert!(!extra.contains_key("comments"));
    }

    #[test]
    fn a_list_sent_as_repeated_attributes_keeps_every_value_once() {
        use scryer_plugin_sdk::{
            PluginNewznabAttributeValueKind as Kind, PluginNewznabCanonicalAttribute as Field,
            PluginNewznabResponseAttributeMapping as Mapping,
        };

        let mapping = |name: &str, canonical_field, value_kind| Mapping {
            provider_names: vec![name.to_string()],
            canonical_field,
            value_kind,
        };
        let mappings = vec![
            mapping("language", Field::Languages, Kind::DashSeparatedList),
            mapping("subs", Field::Subtitles, Kind::DashSeparatedList),
            mapping("genre", Field::Genres, Kind::CommaSeparatedList),
            mapping("grabs", Field::Grabs, Kind::Integer),
        ];
        let pairs: Vec<(String, String)> = [
            ("language", "First"),
            ("subs", "First"),
            ("grabs", "3"),
            ("language", "Second - Third"),
            ("language", "First"),
            ("subs", "Fourth"),
            ("genre", "Drama"),
            ("genre", "Crime, Drama"),
            ("grabs", "9"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();

        let (languages, grabs, extra) = extract_mapped_metadata(&pairs, &mappings, None);
        assert_eq!(languages, vec!["First", "Second", "Third"]);
        assert_eq!(grabs, Some(3), "a single value is the first one sent");
        assert_eq!(extra["subtitles"], serde_json::json!(["First", "Fourth"]));
        assert_eq!(extra["genres"], serde_json::json!(["Drama", "Crime"]));

        // The same item without a provider profile.
        let (languages, _, _) = extract_base_metadata(&pairs, None);
        assert_eq!(languages, vec!["First", "Second", "Third"]);
        let mut result = make_result();
        apply_standard_attrs(&pairs, &mut result, &mut None);
        assert_eq!(result.languages, vec!["First", "Second", "Third"]);
        assert_eq!(result.subtitles, vec!["First", "Fourth"]);

        let flood: Vec<(String, String)> = (0..MAX_ATTR_LIST_VALUES * 2)
            .map(|index| ("language".to_string(), format!("Synthetic {index}")))
            .collect();
        for languages in [
            extract_mapped_metadata(&flood, &mappings, None).0,
            extract_base_metadata(&flood, None).0,
        ] {
            assert_eq!(languages.len(), MAX_ATTR_LIST_VALUES);
        }
    }

    #[test]
    fn rss_anime_categories_select_tvsearch_not_generic_search() {
        let request = SearchRequest {
            categories: vec!["5070".to_string()],
            facet: Some("anime".to_string()),
            ..SearchRequest::default()
        };

        assert_eq!(
            rss_search_types(&request, Some(FacetSearch::Anime), None),
            vec!["tvsearch"]
        );
    }

    #[test]
    fn titled_request_retains_title_and_category_for_full_search() {
        let request = SearchRequest {
            query: "Example Series S02E01".to_string(),
            categories: vec!["5070".to_string()],
            ..SearchRequest::default()
        };

        let url = build_search_url(
            "https://feed.animetosho.xyz/api/newznab",
            NabSearchShape::Tv.search_type(),
            Some(request.query.as_str()),
            "test-key",
            None,
            None,
            None,
            None,
            None,
            build_category_param(&request.categories).as_deref(),
            200,
            None,
            None,
            "",
        )
        .expect("search URL");

        assert_eq!(query_value(&url, "t").as_deref(), Some("tvsearch"));
        assert_eq!(
            query_value(&url, "q").as_deref(),
            Some("Example Series S02E01")
        );
        assert_eq!(query_value(&url, "cat").as_deref(), Some("5070"));
    }

    #[test]
    fn password_metadata_classification_handles_flags_and_real_values() {
        for raw in [None, Some(""), Some("  ")] {
            assert_eq!(
                classify_password_metadata(raw),
                PasswordMetadataClassification::Empty
            );
        }
        for raw in [
            Some("1"),
            Some("true"),
            Some("yes"),
            Some("passworded"),
            Some("protected"),
        ] {
            assert_eq!(
                classify_password_metadata(raw),
                PasswordMetadataClassification::ProtectedFlag
            );
        }
        for raw in [Some("0"), Some("false"), Some("no")] {
            assert_eq!(
                classify_password_metadata(raw),
                PasswordMetadataClassification::UnprotectedFlag
            );
        }
        assert_eq!(
            classify_password_metadata(Some("  actual-secret  ")),
            PasswordMetadataClassification::Real("actual-secret".to_string())
        );
    }

    #[test]
    fn password_extra_helpers_share_classification() {
        let cases = [
            (serde_json::Value::from("1"), None, Some(true)),
            (serde_json::Value::from("false"), None, Some(false)),
            (
                serde_json::Value::from("actual-secret"),
                Some("actual-secret".to_string()),
                Some(true),
            ),
            (serde_json::Value::from(true), None, Some(true)),
            (serde_json::Value::from(false), None, Some(false)),
        ];

        for (value, expected_password, expected_protected) in cases {
            let extra = HashMap::from([("password".to_string(), value)]);
            assert_eq!(password_hint_from_extra(&extra), expected_password);
            assert_eq!(protected_from_extra(&extra), expected_protected);
        }
    }

    fn assert_parses_as_http_uri(url: &str) {
        let _: ::http::Uri = url.parse().expect("URL should parse as http::Uri");
    }

    fn query_value(url: &str, key: &str) -> Option<String> {
        Url::parse(url)
            .ok()?
            .query_pairs()
            .find_map(|(candidate, value)| (candidate == key).then(|| value.into_owned()))
    }

    fn extract_torrent_test_metadata(
        pairs: &[(String, String)],
        _profile: Option<&PluginNewznabProfile>,
    ) -> (Vec<String>, Option<i64>, HashMap<String, serde_json::Value>) {
        let mut extra = HashMap::new();
        let mut tags = Vec::new();

        for (name, value) in pairs {
            let normalized = name
                .chars()
                .filter(|ch| ch.is_ascii_alphanumeric())
                .collect::<String>()
                .to_ascii_lowercase();
            let trimmed = value.trim();

            match normalized.as_str() {
                "seeders" | "leechers" | "peers" | "minimumseedtime" => {
                    if let Ok(value) = trimmed.parse::<i64>() {
                        extra.insert(normalized, serde_json::Value::from(value));
                    }
                }
                "downloadvolumefactor" | "uploadvolumefactor" | "minimumratio" => {
                    if let Ok(value) = trimmed.parse::<f64>() {
                        extra.insert(normalized, serde_json::Value::from(value));
                    }
                }
                "infohash" => {
                    extra.insert(
                        "info_hash".to_string(),
                        serde_json::Value::from(trimmed.to_ascii_lowercase()),
                    );
                }
                "magneturl" => {
                    extra.insert("magnet_uri".to_string(), serde_json::Value::from(trimmed));
                }
                "tag" => tags.push(trimmed.to_string()),
                _ => {}
            }
        }

        if !tags.is_empty() {
            extra.insert("tags".to_string(), serde_json::json!(tags));
        }

        (Vec::new(), None, extra)
    }

    #[test]
    fn each_facet_keeps_its_search_function() {
        use FacetSearch::{Anime, Movie, Tv};
        for (facet, answer, shape, recent) in [
            ("movie", Some(Movie), NabSearchShape::Movie, vec!["movie"]),
            ("series", Some(Tv), NabSearchShape::Tv, vec!["tvsearch"]),
            (
                "anime",
                Some(Anime),
                NabSearchShape::AnimeExact,
                vec!["tvsearch"],
            ),
            // A search reads past the spaces; the recent feed does not.
            (
                " movie ",
                None,
                NabSearchShape::Movie,
                vec!["tvsearch", "movie"],
            ),
            (
                "Movie",
                None,
                NabSearchShape::Generic,
                vec!["tvsearch", "movie"],
            ),
            (
                "music",
                None,
                NabSearchShape::Generic,
                vec!["tvsearch", "movie"],
            ),
        ] {
            let mut req = SearchRequest {
                facet: Some(facet.to_string()),
                ..SearchRequest::default()
            };
            assert_eq!(InertContext.facet_search(facet), answer, "{facet:?}");
            assert_eq!(
                rss_search_types(&req, InertContext.facet_search(facet), None),
                recent,
                "{facet:?}"
            );
            for subject_kind in [None, Some(PluginSearchSubjectKind::Title)] {
                req.context =
                    subject_kind.map(|subject_kind| scryer_plugin_sdk::PluginSearchContext {
                        subject_kind,
                        ..scryer_plugin_sdk::PluginSearchContext::default()
                    });
                assert_eq!(
                    determine_nab_search_shape(
                        &req,
                        NabSearchShapeHints {
                            categories: &[],
                            facet: requested_facet(&InertContext, &req),
                            category: None,
                            imdb_id: None,
                            tvdb_id: None,
                            tvrage_id: None,
                            tvmaze_id: None,
                        },
                    ),
                    shape,
                    "{facet:?} {subject_kind:?}"
                );
            }
        }
    }

    // ── determine_search_type ────────────────────────────────────────────

    #[test]
    fn search_type_movie_category() {
        let cats = vec!["2000".into()];
        assert_eq!(
            determine_search_type(&cats, None, None, None, None, None, None),
            "movie"
        );
    }

    #[test]
    fn search_type_tv_category() {
        let cats = vec!["5000".into()];
        assert_eq!(
            determine_search_type(&cats, None, None, None, None, None, None),
            "tvsearch"
        );
    }

    #[test]
    fn search_type_movie_hint() {
        assert_eq!(
            determine_search_type(&[], None, Some("movie"), None, None, None, None),
            "movie"
        );
    }

    #[test]
    fn search_type_tv_hint() {
        assert_eq!(
            determine_search_type(&[], None, Some("series"), None, None, None, None),
            "tvsearch"
        );
    }

    #[test]
    fn search_type_anime_hint() {
        assert_eq!(
            determine_search_type(&[], None, Some("anime"), None, None, None, None),
            "tvsearch"
        );
    }

    #[test]
    fn search_type_prefers_explicit_facet() {
        assert_eq!(
            determine_search_type(
                &[],
                Some(FacetSearch::Tv),
                Some("movie"),
                None,
                None,
                None,
                None
            ),
            "tvsearch"
        );
    }

    #[test]
    fn search_type_imdb_id_fallback() {
        assert_eq!(
            determine_search_type(&[], None, None, Some("1234567"), None, None, None),
            "movie"
        );
    }

    #[test]
    fn search_type_tvdb_id_fallback() {
        assert_eq!(
            determine_search_type(&[], None, None, None, Some("12345"), None, None),
            "tvsearch"
        );
    }

    #[test]
    fn search_type_tvmaze_and_tvrage_id_fallbacks() {
        assert_eq!(
            determine_search_type(&[], None, None, None, None, Some("70399"), None),
            "tvsearch"
        );
        assert_eq!(
            determine_search_type(&[], None, None, None, None, None, Some("39852")),
            "tvsearch"
        );
    }

    #[test]
    fn search_type_generic_fallback() {
        assert_eq!(
            determine_search_type(&[], None, None, None, None, None, None),
            "search"
        );
    }

    #[test]
    fn typed_movie_context_overrides_legacy_anime_category_hint() {
        let req = SearchRequest {
            query: String::new(),
            ids: std::collections::HashMap::from([(
                "imdb_id".to_string(),
                "tt11032374".to_string(),
            )]),
            facet: Some("movie".to_string()),
            category: Some("anime".to_string()),
            categories: vec!["5070".to_string(), "2000".to_string()],
            context: Some(scryer_plugin_sdk::PluginSearchContext {
                subject_kind: PluginSearchSubjectKind::Movie,
                ..scryer_plugin_sdk::PluginSearchContext::default()
            }),
            ..SearchRequest::default()
        };

        assert_eq!(
            determine_nab_search_shape(
                &req,
                NabSearchShapeHints {
                    categories: &req.categories,
                    facet: requested_facet(&InertContext, &req),
                    category: req.category.as_deref(),
                    imdb_id: Some("tt11032374"),
                    tvdb_id: None,
                    tvrage_id: None,
                    tvmaze_id: None,
                },
            ),
            NabSearchShape::Movie
        );
    }

    #[test]
    fn typed_movie_context_with_full_series_movie_ids_stays_movie_shape() {
        let req = SearchRequest {
            query: String::new(),
            ids: std::collections::HashMap::from([
                ("imdb_id".to_string(), "tt11032374".to_string()),
                ("tmdb_id".to_string(), "635302".to_string()),
                ("tvdb_id".to_string(), "131963".to_string()),
                ("anidb_id".to_string(), "15646".to_string()),
                ("mal_id".to_string(), "40456".to_string()),
            ]),
            facet: Some("movie".to_string()),
            category: Some("movie".to_string()),
            categories: vec!["6050".to_string(), "2000".to_string(), "5070".to_string()],
            context: Some(scryer_plugin_sdk::PluginSearchContext {
                subject_kind: PluginSearchSubjectKind::Movie,
                ..scryer_plugin_sdk::PluginSearchContext::default()
            }),
            ..SearchRequest::default()
        };

        assert_eq!(
            determine_nab_search_shape(
                &req,
                NabSearchShapeHints {
                    categories: &req.categories,
                    facet: requested_facet(&InertContext, &req),
                    category: req.category.as_deref(),
                    imdb_id: Some("tt11032374"),
                    tvdb_id: Some("131963"),
                    tvrage_id: None,
                    tvmaze_id: None,
                },
            ),
            NabSearchShape::Movie
        );
    }

    #[test]
    fn typed_movie_context_with_only_anime_ids_does_not_become_anime_exact() {
        let req = SearchRequest {
            query: String::new(),
            ids: std::collections::HashMap::from([
                ("anidb_id".to_string(), "15646".to_string()),
                ("mal_id".to_string(), "40456".to_string()),
            ]),
            facet: Some("movie".to_string()),
            category: Some("movie".to_string()),
            categories: vec!["5070".to_string(), "2000".to_string()],
            context: Some(scryer_plugin_sdk::PluginSearchContext {
                subject_kind: PluginSearchSubjectKind::Movie,
                ..scryer_plugin_sdk::PluginSearchContext::default()
            }),
            ..SearchRequest::default()
        };

        assert_eq!(
            determine_nab_search_shape(
                &req,
                NabSearchShapeHints {
                    categories: &req.categories,
                    facet: requested_facet(&InertContext, &req),
                    category: req.category.as_deref(),
                    imdb_id: None,
                    tvdb_id: None,
                    tvrage_id: None,
                    tvmaze_id: None,
                },
            ),
            NabSearchShape::Movie
        );
    }

    #[test]
    fn legacy_anime_category_hint_still_uses_anime_exact_shape() {
        let req = SearchRequest {
            query: "Demon Slayer".to_string(),
            category: Some("anime".to_string()),
            categories: vec!["5070".to_string()],
            ..SearchRequest::default()
        };

        assert_eq!(
            determine_nab_search_shape(
                &req,
                NabSearchShapeHints {
                    categories: &req.categories,
                    facet: requested_facet(&InertContext, &req),
                    category: req.category.as_deref(),
                    imdb_id: None,
                    tvdb_id: Some("131963"),
                    tvrage_id: None,
                    tvmaze_id: None,
                },
            ),
            NabSearchShape::AnimeExact
        );
    }

    #[test]
    fn typed_anime_episode_context_uses_anime_exact_shape() {
        let req = SearchRequest {
            query: "Demon Slayer".to_string(),
            facet: Some("anime".to_string()),
            category: Some("anime".to_string()),
            categories: vec!["5070".to_string()],
            episode: Some(1),
            context: Some(scryer_plugin_sdk::PluginSearchContext {
                subject_kind: PluginSearchSubjectKind::AnimeEpisode,
                ..scryer_plugin_sdk::PluginSearchContext::default()
            }),
            ..SearchRequest::default()
        };

        assert_eq!(
            determine_nab_search_shape(
                &req,
                NabSearchShapeHints {
                    categories: &req.categories,
                    facet: requested_facet(&InertContext, &req),
                    category: req.category.as_deref(),
                    imdb_id: None,
                    tvdb_id: Some("131963"),
                    tvrage_id: None,
                    tvmaze_id: None,
                },
            ),
            NabSearchShape::AnimeExact
        );
    }

    // ── build_category_param ─────────────────────────────────────────────

    #[test]
    fn category_param_numeric_only() {
        let cats: Vec<String> = vec!["2000".into(), "movie".into(), "5040".into()];
        assert_eq!(build_category_param(&cats), Some("2000,5040".into()));
    }

    #[test]
    fn category_param_empty() {
        let cats: Vec<String> = vec![];
        assert_eq!(build_category_param(&cats), None);
    }

    #[test]
    fn category_param_all_non_numeric() {
        let cats: Vec<String> = vec!["movie".into(), "tv".into()];
        assert_eq!(build_category_param(&cats), None);
    }

    #[test]
    fn build_search_url_movie_prefers_query_and_imdbid() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "movie",
            Some("Example Feature"),
            "test-api-key",
            Some("tt2024544"),
            None,
            None,
            None,
            None,
            None,
            200,
            None,
            None,
            "",
        )
        .unwrap();

        assert!(url.contains("t=movie"));
        assert_eq!(query_value(&url, "q").as_deref(), Some("Example Feature"));
        assert!(url.contains("imdbid=2024544"));
        assert!(url.contains("limit=200"));
        assert!(url.contains("extended=1"));
        assert!(query_value(&url, "o").is_none());
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_raw_search_url_uses_search_without_typed_ids() {
        let url = build_raw_search_url(
            "https://feed.animetosho.xyz/api/newznab",
            Some("Example Series"),
            "test-api-key",
            Some("5070"),
            200,
            "&offset=400",
        )
        .unwrap();

        assert_eq!(query_value(&url, "t").as_deref(), Some("search"));
        assert_eq!(query_value(&url, "q").as_deref(), Some("Example Series"));
        assert_eq!(query_value(&url, "cat").as_deref(), Some("5070"));
        assert_eq!(query_value(&url, "limit").as_deref(), Some("200"));
        assert_eq!(query_value(&url, "offset").as_deref(), Some("400"));
        assert!(query_value(&url, "imdbid").is_none());
        assert!(query_value(&url, "tvdbid").is_none());
        assert!(query_value(&url, "season").is_none());
        assert!(query_value(&url, "ep").is_none());
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_raw_search_url_supports_category_only_recent() {
        let url = build_raw_search_url(
            "https://feed.animetosho.xyz/api/torznab",
            None,
            "test-api-key",
            Some("5070"),
            75,
            "",
        )
        .unwrap();

        assert_eq!(query_value(&url, "t").as_deref(), Some("search"));
        assert_eq!(query_value(&url, "cat").as_deref(), Some("5070"));
        assert_eq!(query_value(&url, "limit").as_deref(), Some("75"));
        assert!(query_value(&url, "q").is_none());
        assert_eq!(
            query_value(&redact_url_for_log(&url), "apikey").as_deref(),
            Some("REDACTED")
        );
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_movie_id_search_uses_imdbid_and_category_filter_without_query() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "movie",
            None,
            "test-api-key",
            Some("tt11032374"),
            None,
            None,
            None,
            None,
            Some("6050,2000,5070"),
            200,
            None,
            None,
            "",
        )
        .unwrap();

        assert_eq!(query_value(&url, "t").as_deref(), Some("movie"));
        assert_eq!(query_value(&url, "imdbid").as_deref(), Some("11032374"));
        assert_eq!(query_value(&url, "cat").as_deref(), Some("6050,2000,5070"));
        assert!(query_value(&url, "q").is_none());
        assert_eq!(
            query_value(&redact_url_for_log(&url), "apikey").as_deref(),
            Some("REDACTED")
        );
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_tv_prefers_query_and_tvdbid() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "tvsearch",
            Some("demon slayer"),
            "test-api-key",
            None,
            None,
            Some("123456"),
            None,
            None,
            None,
            200,
            None,
            None,
            "",
        )
        .unwrap();

        assert!(url.contains("t=tvsearch"));
        assert_eq!(query_value(&url, "q").as_deref(), Some("demon slayer"));
        assert!(url.contains("tvdbid=123456"));
        assert!(url.contains("limit=200"));
        assert!(url.contains("extended=1"));
        assert!(query_value(&url, "o").is_none());
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_query_variants_prefers_romanized_anime_alias_before_canonical() {
        let variants = build_query_variants("Silver Horizon S01E01");
        assert_eq!(variants, vec!["Silver Horizon"]);
    }

    #[test]
    fn build_query_variants_cleans_sphinx_query_syntax() {
        let variants = build_query_variants("American Dad! S22E04");
        assert_eq!(variants, vec!["American Dad"]);
    }

    #[test]
    fn build_query_variants_matches_sonarr_style_title_cleaning() {
        assert_eq!(
            build_query_variants("Franklin & Bash"),
            vec!["Franklin and Bash"]
        );
        assert_eq!(build_query_variants("Chicago P.D."), vec!["Chicago PD"]);
        assert_eq!(build_query_variants("Hawaii Five-0"), vec!["Hawaii Five 0"]);
        assert_eq!(
            build_query_variants("Betty White’s Café"),
            vec!["Betty Whites Cafe"]
        );
    }

    #[test]
    fn query_variants_keep_letters_of_other_scripts_as_written() {
        // Precomposed and decomposed spellings of the same Cyrillic letters.
        assert_eq!(
            build_query_variants("Пример: Зелёный йод"),
            vec!["Пример Зелёный йод"]
        );
        assert_eq!(
            build_query_variants("Зеле\u{0308}ныи\u{0306} и\u{0306}од"),
            vec!["Зелёный йод"]
        );
        // Latin accents are still dropped, composed or decomposed.
        assert_eq!(
            build_query_variants("Cafe\u{0301} Señor Ångström"),
            vec!["Cafe Senor Angstrom"]
        );
    }

    #[test]
    fn build_search_url_cleans_american_dad_query_for_newznab() {
        let query = build_query_variants("American Dad! S22E04")
            .into_iter()
            .next()
            .expect("query variant");
        let url = build_search_url(
            "https://drunkenslug.com/api",
            "tvsearch",
            Some(&query),
            "secret",
            None,
            None,
            None,
            None,
            None,
            Some("5000"),
            100,
            Some(22),
            Some(4),
            "",
        )
        .unwrap();

        assert_eq!(query_value(&url, "q").as_deref(), Some("American Dad"));
        assert!(url.contains("season=22"));
        assert!(url.contains("ep=4"));
        assert!(!url.contains("%21"));
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_tvdb_absolute_omits_query_and_season() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "tvsearch",
            None,
            "test-api-key",
            None,
            None,
            Some("74796"),
            None,
            None,
            None,
            200,
            None,
            Some(403),
            "",
        )
        .unwrap();

        assert!(url.contains("tvdbid=74796"));
        assert!(url.contains("ep=403"));
        assert!(!url.contains("q="));
        assert!(!url.contains("season="));
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_tvsearch_includes_tvdbid_and_episode_hints() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "tvsearch",
            Some("YATAGARASU: The Raven Does Not Choose Its Master"),
            "test-api-key",
            None,
            None,
            Some("422695"),
            None,
            None,
            None,
            200,
            Some(1),
            Some(18),
            "",
        )
        .unwrap();

        assert_eq!(
            query_value(&url, "q").as_deref(),
            Some("YATAGARASU: The Raven Does Not Choose Its Master")
        );
        assert_eq!(query_value(&url, "tvdbid").as_deref(), Some("422695"));
        assert_eq!(query_value(&url, "season").as_deref(), Some("1"));
        assert_eq!(query_value(&url, "ep").as_deref(), Some("18"));
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_anime_freetext_uses_title_only_with_episode_context() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "tvsearch",
            Some("Sora no Vale"),
            "test-api-key",
            None,
            None,
            None,
            None,
            None,
            None,
            200,
            Some(1),
            Some(1),
            "",
        )
        .unwrap();

        assert_eq!(query_value(&url, "q").as_deref(), Some("Sora no Vale"));
        assert!(url.contains("season=1"));
        assert!(url.contains("ep=1"));
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_trims_and_reencodes_whitespace_padded_values() {
        let endpoint = build_endpoint("  https://api.nzbgeek.info/  ", " /api/ ").unwrap();
        let url = build_search_url(
            &endpoint,
            "movie",
            Some("The Batman"),
            "  test-api-key \n",
            Some("tt1877830"),
            None,
            Some(" 12345 \n"),
            Some(" 70399 \n"),
            Some(" 39852 \n"),
            Some(" 2000 , 2040 "),
            100,
            None,
            None,
            " \n&dl=1&attrs=poster image \n",
        )
        .unwrap();

        assert_eq!(query_value(&url, "apikey").as_deref(), Some("test-api-key"));
        assert_eq!(query_value(&url, "tvdbid").as_deref(), Some("12345"));
        assert_eq!(query_value(&url, "rid").as_deref(), Some("70399"));
        assert_eq!(query_value(&url, "tvmazeid").as_deref(), Some("39852"));
        assert_eq!(query_value(&url, "cat").as_deref(), Some("2000 , 2040"));
        assert_eq!(query_value(&url, "attrs").as_deref(), Some("poster image"));
        assert_eq!(query_value(&url, "dl").as_deref(), Some("1"));
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_accepts_additional_params_with_or_without_prefix_markers() {
        for additional_params in [
            "dl=1&attrs=poster",
            "&dl=1&attrs=poster",
            "?dl=1&attrs=poster",
        ] {
            let url = build_search_url(
                "https://api.nzbgeek.info/api",
                "movie",
                None,
                "test-api-key",
                None,
                None,
                None,
                None,
                None,
                None,
                25,
                None,
                None,
                additional_params,
            )
            .unwrap();

            assert_eq!(query_value(&url, "dl").as_deref(), Some("1"));
            assert_eq!(query_value(&url, "attrs").as_deref(), Some("poster"));
            assert_parses_as_http_uri(&url);
        }
    }

    #[test]
    fn build_search_url_does_not_double_encode_additional_params() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "movie",
            None,
            "test-api-key",
            None,
            None,
            None,
            None,
            None,
            None,
            25,
            None,
            None,
            "attrs=poster%20image&label=dual+audio",
        )
        .unwrap();

        assert_eq!(query_value(&url, "attrs").as_deref(), Some("poster image"));
        assert_eq!(query_value(&url, "label").as_deref(), Some("dual audio"));
        assert!(!url.contains("%2520"));
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn build_search_url_includes_tmdbid_when_present() {
        let url = build_search_url(
            "https://api.nzbgeek.info/api",
            "movie",
            Some("Dune Part Two"),
            "test-api-key",
            None,
            Some("693134"),
            None,
            None,
            None,
            None,
            50,
            None,
            None,
            "",
        )
        .unwrap();

        assert_eq!(query_value(&url, "tmdbid").as_deref(), Some("693134"));
        assert_eq!(query_value(&url, "q").as_deref(), Some("Dune Part Two"));
        assert_parses_as_http_uri(&url);
    }

    #[test]
    fn redact_url_for_log_redacts_apikey() {
        let redacted =
            redact_url_for_log("https://example.test/api?t=movie&apikey=secret&o=json&token=abc");
        assert!(redacted.contains("apikey=REDACTED"));
        assert!(redacted.contains("token=REDACTED"));
        assert!(redacted.contains("t=movie"));
    }

    #[test]
    fn redact_url_for_log_covers_every_credential_parameter_name() {
        let redacted = redact_url_for_log(
            "https://example.test/rss?api_key=k1&passkey=k2&r=k3&rsskey=k4&authkey=k5&t=search&q=sample",
        );
        assert_eq!(
            redacted,
            "https://example.test/rss?api_key=REDACTED&passkey=REDACTED&r=REDACTED&rsskey=REDACTED&authkey=REDACTED&t=search&q=sample"
        );
    }

    #[test]
    fn redact_url_for_log_redacts_the_plugin_key_in_the_path() {
        let key = "fake-key-0123456789abcdef0123456789";
        let url = format!("https://dl.example.test/fetch/abc123/{key}");
        let redacted = redact_url_for_log_with_secrets(&url, &[key]);
        assert_eq!(redacted, "https://dl.example.test/fetch/abc123/REDACTED");
        assert!(!redacted.contains(key));
    }

    #[test]
    fn redact_url_for_log_redacts_a_query_key_echoed_in_the_path_or_an_unknown_parameter() {
        let key = "fake-key-fedcba9876543210";
        let url =
            format!("https://example.test/getnzb/{key}/abc.nzb?apikey={key}&i=12&sig={key}#frag");
        let redacted = redact_url_for_log(&url);
        assert_eq!(
            redacted,
            "https://example.test/getnzb/REDACTED/abc.nzb?apikey=REDACTED&i=12&sig=REDACTED#frag"
        );
    }

    #[test]
    fn redact_url_for_log_strips_userinfo_from_the_base_url() {
        assert_eq!(
            redact_url_for_log("https://operator:hunter2@example.test/api?t=search&apikey=k1"),
            "https://<redacted>@example.test/api?t=search&apikey=REDACTED"
        );
        // Userinfo with no path, and a user name alone, are credentials too.
        assert_eq!(
            redact_url_for_log("https://operator:hunter2@example.test"),
            "https://<redacted>@example.test"
        );
        assert_eq!(
            redact_url_for_log_with_secrets("http://operator@example.test:8080/feed", &[]),
            "http://<redacted>@example.test:8080/feed"
        );
    }

    #[test]
    fn redact_url_for_log_leaves_urls_without_credentials_alone() {
        let url = "https://example.test/api/details/abc?t=search&q=sample+name";
        assert_eq!(redact_url_for_log_with_secrets(url, &["", "  "]), url);
        assert_eq!(
            redact_url_for_log("https://example.test"),
            "https://example.test"
        );
    }

    #[test]
    fn raw_search_query_keeps_the_text_and_spells_out_ampersands() {
        assert_eq!(
            raw_search_query("  Sample   Film 2021 "),
            "Sample Film 2021"
        );
        assert_eq!(
            raw_search_query("Sample.Release.Name.2021.1080p"),
            "Sample.Release.Name.2021.1080p"
        );
        assert_eq!(raw_search_query("sampleos 24.04"), "sampleos 24.04");
        assert_eq!(raw_search_query("4815"), "4815");
        assert_eq!(raw_search_query("Sample's Show"), "Sample's Show");
        assert_eq!(raw_search_query("Sample & Order"), "Sample and Order");
        assert_eq!(raw_search_query("S&P"), "S and P");
    }

    fn text_search_request(
        query: &str,
        origin: scryer_plugin_sdk::PluginSearchOrigin,
    ) -> SearchRequest {
        SearchRequest {
            query: query.to_string(),
            context: Some(scryer_plugin_sdk::PluginSearchContext {
                query_kind: PluginSearchQueryKind::Text,
                search_origin: origin,
                ..scryer_plugin_sdk::PluginSearchContext::default()
            }),
            ..SearchRequest::default()
        }
    }

    #[test]
    fn only_typed_interactive_text_counts_as_a_raw_search() {
        assert!(is_interactive_text_search(&text_search_request(
            "Sample Film",
            PluginSearchOrigin::Interactive
        )));
        assert!(is_interactive_text_search(&text_search_request(
            "Sample Film",
            PluginSearchOrigin::Manual
        )));
        assert!(!is_interactive_text_search(&text_search_request(
            "Sample Film",
            PluginSearchOrigin::Automatic
        )));
        assert!(!is_interactive_text_search(&text_search_request(
            "   ",
            PluginSearchOrigin::Interactive
        )));

        let mut with_id = text_search_request("Sample Film", PluginSearchOrigin::Interactive);
        with_id
            .ids
            .insert("imdb_id".to_string(), "tt0000001".to_string());
        assert!(!is_interactive_text_search(&with_id));

        let mut titled = text_search_request("Sample Film", PluginSearchOrigin::Interactive);
        titled.context.as_mut().unwrap().query_kind = PluginSearchQueryKind::Title;
        assert!(!is_interactive_text_search(&titled));

        let mut legacy = text_search_request("Sample Film", PluginSearchOrigin::Interactive);
        legacy.context = None;
        assert!(!is_interactive_text_search(&legacy));
    }

    #[test]
    fn xml_text_keeps_entities_and_the_whitespace_around_them() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Sample &amp; Order S01E01 &#39;Pilot&#39; &#x2013; &lt;Part&gt; 1</title>
    <guid isPermaLink="true">https://nab.example.test/details/abc?x=1&amp;y=2</guid>
    <link>https://nab.example.test/getnzb/abc.nzb&amp;i=12&amp;r=synthetic-key</link>
    <comments>https://nab.example.test/details/abc&amp;cmt=1#comments</comments>
    <category>5040</category>
    <enclosure url="https://nab.example.test/getnzb/abc.nzb&amp;i=12" length="10" type="application/x-nzb"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        let result = &results[0];
        assert_eq!(
            result.title,
            "Sample & Order S01E01 'Pilot' \u{2013} <Part> 1"
        );
        assert_eq!(
            result.guid.as_deref(),
            Some("https://nab.example.test/details/abc?x=1&y=2")
        );
        assert_eq!(
            result.link.as_deref(),
            Some("https://nab.example.test/getnzb/abc.nzb&i=12&r=synthetic-key")
        );
        assert_eq!(
            result.info_url.as_deref(),
            Some("https://nab.example.test/details/abc&cmt=1")
        );
        assert_eq!(
            result.download_url.as_deref(),
            Some("https://nab.example.test/getnzb/abc.nzb&i=12")
        );
    }

    #[test]
    fn xml_cdata_title_and_unknown_entities_survive() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title><![CDATA[Sample & Friends <Special> 720p]]></title>
    <guid>cdata-1</guid>
  </item>
  <item>
    <title>
      Sample &custom; Title
    </title>
    <guid>entity-1</guid>
  </item>
  <item>
    <title>   </title>
    <guid>empty-1</guid>
  </item>
</channel>
</rss>"#;
        let (results, _, item_count) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(item_count, 3);
        let titles: Vec<&str> = results.iter().map(|result| result.title.as_str()).collect();
        assert_eq!(
            titles,
            vec!["Sample & Friends <Special> 720p", "Sample &custom; Title"]
        );
    }

    #[test]
    fn xml_attr_values_are_unescaped() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:torznab="http://torznab.com/schemas/2015/feed">
<channel>
  <item>
    <title>Sample.Torrent.Release</title>
    <torznab:attr name="magneturl" value="magnet:?xt=urn:btih:abcdef1234567890abcdef1234567890abcdef12&amp;dn=Sample&amp;tr=udp%3A%2F%2Ftracker.example.test%3A1337"/>
    <torznab:attr name="infohash" value="ABCDEF1234567890ABCDEF1234567890ABCDEF12"/>
    <torznab:attr name="seeders" value="7"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].magnet_url.as_deref(),
            Some(
                "magnet:?xt=urn:btih:abcdef1234567890abcdef1234567890abcdef12&dn=Sample&tr=udp%3A%2F%2Ftracker.example.test%3A1337"
            )
        );
        assert_eq!(results[0].seeders, Some(7));
    }

    #[test]
    fn xml_error_description_is_unescaped() {
        let body = r#"<?xml version="1.0"?><error code="100" description="Bad key &amp; retry"/>"#;
        assert_eq!(
            parse_error_xml(body),
            Some(("100".to_string(), "Bad key & retry".to_string()))
        );
    }

    #[test]
    fn success_status_rejects_redirects() {
        assert!(is_success_status(200));
        assert!(is_success_status(204));
        assert!(!is_success_status(302));
        assert!(!is_success_status(500));
    }

    #[test]
    fn normalize_imdbid_param_defaults_to_legacy_newznab_format() {
        assert_eq!(
            normalize_imdbid_param_with_mode("tt2024544", false),
            "2024544"
        );
        assert_eq!(
            normalize_imdbid_param_with_mode("TT1234567", false),
            "1234567"
        );
        assert_eq!(
            normalize_imdbid_param_with_mode("1234567", false),
            "1234567"
        );
    }

    #[test]
    fn normalize_imdbid_param_supports_canonical_tt_format_for_proxy_configs() {
        assert_eq!(
            normalize_imdbid_param_with_mode("tt2024544", true),
            "tt2024544"
        );
        assert_eq!(
            normalize_imdbid_param_with_mode("TT1234567", true),
            "tt1234567"
        );
        assert_eq!(
            normalize_imdbid_param_with_mode("1234567", true),
            "tt1234567"
        );
    }

    #[test]
    fn category_param_whitespace_trimmed() {
        let cats: Vec<String> = vec![" 2000 ".into(), "5040".into()];
        assert_eq!(build_category_param(&cats), Some("2000,5040".into()));
    }

    // ── build_endpoint ───────────────────────────────────────────────────

    #[test]
    fn endpoint_normal() {
        assert_eq!(
            build_endpoint("https://api.nzbgeek.info", "/api").unwrap(),
            "https://api.nzbgeek.info/api"
        );
    }

    #[test]
    fn endpoint_trailing_slash() {
        assert_eq!(
            build_endpoint("https://example.com/", "/api/").unwrap(),
            "https://example.com/api"
        );
    }

    #[test]
    fn endpoint_empty_path() {
        assert_eq!(
            build_endpoint("https://example.com", "").unwrap(),
            "https://example.com"
        );
    }

    #[test]
    fn endpoint_custom_path() {
        assert_eq!(
            build_endpoint("https://foo.bar", "/api/v1/api").unwrap(),
            "https://foo.bar/api/v1/api"
        );
    }

    #[test]
    fn endpoint_trims_whitespace_and_discards_query_string() {
        assert_eq!(
            build_endpoint("  https://example.com/base/?stale=true  ", " /api/v1/ ").unwrap(),
            "https://example.com/base/api/v1"
        );
    }

    // ── is_empty_response ────────────────────────────────────────────────

    #[test]
    fn empty_json_no_title() {
        assert!(is_empty_response(r#"{"channel":{}}"#));
    }

    #[test]
    fn non_empty_json() {
        assert!(!is_empty_response(
            r#"{"channel":{"item":{"title":"foo"}}}"#
        ));
    }

    #[test]
    fn empty_xml_no_item() {
        assert!(is_empty_response("<rss><channel></channel></rss>"));
    }

    #[test]
    fn non_empty_xml() {
        assert!(!is_empty_response(
            "<rss><channel><item><title>foo</title></item></channel></rss>"
        ));
    }

    #[test]
    fn random_text_is_empty() {
        assert!(is_empty_response("hello"));
    }

    // ── url_encode ───────────────────────────────────────────────────────

    #[test]
    fn encode_plain_ascii() {
        assert_eq!(url_encode("hello"), "hello");
    }

    #[test]
    fn encode_spaces() {
        assert_eq!(url_encode("hello world"), "hello%20world");
    }

    #[test]
    fn encode_special_chars() {
        assert_eq!(url_encode("a&b=c"), "a%26b%3Dc");
    }

    #[test]
    fn encode_unreserved() {
        assert_eq!(url_encode("-_.~"), "-_.~");
    }

    // ── classify_and_format_error ────────────────────────────────────────

    fn structured(error: &Error) -> &PluginError {
        error.as_plugin_error().expect("structured plugin error")
    }

    #[test]
    fn error_api_key_range() {
        for code in ["100", "102", "103"] {
            let err = classify_and_format_error(code, "Invalid API key 0123456789abcdef");
            let error = structured(&err);
            assert_eq!(error.code, PluginErrorCode::from(Code::InvalidApiKey));
            assert!(!error.public_message.contains("0123456789abcdef"));
            let debug = error.debug_message.as_deref().unwrap();
            assert!(debug.starts_with("Newznab API key error"), "got: {debug}");
        }
    }

    #[test]
    fn error_account_suspended() {
        let err = classify_and_format_error("101", "Account suspended");
        assert_eq!(
            structured(&err).code,
            PluginErrorCode::from(Code::AccountDisabled)
        );
    }

    #[test]
    fn error_rate_limit() {
        for (code, description) in [
            ("500", "Request limit reached"),
            ("501", "Download limit reached"),
            ("unknown", "Daily request limit reached"),
        ] {
            let err = classify_and_format_error(code, description);
            let error = structured(&err);
            assert_eq!(error.code, PluginErrorCode::from(Code::QuotaExceeded));
            assert_eq!(error.public_message, QUOTA_EXCEEDED_MESSAGE);
        }
    }

    #[test]
    fn error_account_status_without_a_code_is_classified_from_its_text() {
        let err = classify_and_format_error("unknown", "Invalid API Key");
        assert_eq!(
            structured(&err).code,
            PluginErrorCode::from(Code::InvalidApiKey)
        );
        let err = classify_and_format_error("unknown", "Account disabled");
        assert_eq!(
            structured(&err).code,
            PluginErrorCode::from(Code::AccountDisabled)
        );
    }

    #[test]
    fn error_generic() {
        let err = classify_and_format_error("300", "something went wrong");
        assert_eq!(
            structured(&err).code,
            PluginErrorCode::from(Code::ItemNotFound)
        );
        let err = classify_and_format_error("900", "something went wrong");
        let error = structured(&err);
        assert_eq!(error.code, PluginErrorCode::Temporary);
        let debug = error.debug_message.as_deref().unwrap();
        assert!(debug.starts_with("Newznab error"), "got: {debug}");
    }

    #[test]
    fn first_page_http_statuses_name_the_failure() {
        let error = first_page_status_error(401).unwrap();
        assert_eq!(
            structured(&error).code,
            PluginErrorCode::from(Code::InvalidApiKey)
        );
        let error = first_page_status_error(404).unwrap();
        assert_eq!(
            structured(&error).code,
            PluginErrorCode::from(Code::EndpointNotFound)
        );
        assert!(first_page_status_error(500).is_none());
        assert!(first_page_status_error(429).is_none());
    }

    #[test]
    fn connection_test_failures_carry_codes() {
        let classify = |status: u16, body: &str| {
            validate_newznab_connection_feed(status, body, 1)
                .unwrap_err()
                .into_plugin_error()
        };
        assert_eq!(
            classify(
                200,
                r#"<error code="100" description="Incorrect user credentials"/>"#
            )
            .code,
            PluginErrorCode::from(Code::InvalidApiKey)
        );
        assert_eq!(
            classify(401, "").code,
            PluginErrorCode::from(Code::InvalidApiKey)
        );
        assert_eq!(
            classify(404, "").code,
            PluginErrorCode::from(Code::EndpointNotFound)
        );
        assert_eq!(classify(503, "").code, PluginErrorCode::UpstreamUnavailable);
        assert_eq!(
            classify(200, "<rss><channel><item>").code,
            PluginErrorCode::from(Code::InvalidResponse)
        );
    }

    #[test]
    fn an_unparsable_base_url_is_invalid_config() {
        let error = build_endpoint("not a url", "/api").unwrap_err();
        let error = structured(&error);
        assert_eq!(error.code, PluginErrorCode::InvalidConfig);
        assert!(error.public_message.contains("base_url"));
    }

    // ── apply_standard_attrs ─────────────────────────────────────────────

    fn make_result() -> SearchResult {
        SearchResult {
            title: "test".into(),
            link: None,
            download_url: None,
            size_bytes: None,
            published_at: None,
            grabs: None,
            languages: vec![],
            thumbs_up: None,
            thumbs_down: None,
            subtitles: vec![],
            password_hint: None,
            protected: None,
            provider_extra: HashMap::new(),
            guid: None,
            info_url: None,
            ..SearchResult::default()
        }
    }

    #[test]
    fn attrs_usenet_date() {
        let pairs = vec![("usenetdate".into(), "2024-01-15".into())];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert_eq!(usenet_date, Some("2024-01-15".into()));
    }

    #[test]
    fn attrs_tvdbid() {
        let pairs = vec![("tvdbid".into(), "12345".into())];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert_eq!(
            result.provider_extra.get("response_tvdbid"),
            Some(&serde_json::Value::from("12345"))
        );
    }

    #[test]
    fn attrs_imdbid() {
        let pairs = vec![("imdb".into(), "1234567".into())];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert_eq!(
            result.provider_extra.get("response_imdbid"),
            Some(&serde_json::Value::from("1234567"))
        );
    }

    #[test]
    fn attrs_tmdbid() {
        let pairs = vec![("tmdbid".into(), "980477".into())];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert_eq!(
            result.provider_extra.get("response_tmdbid"),
            Some(&serde_json::Value::from("980477"))
        );
    }

    #[test]
    fn attrs_zero_tmdbid_is_absence() {
        let pairs = vec![("tmdbid".into(), "0".into())];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert!(!result.provider_extra.contains_key("response_tmdbid"));
    }

    #[test]
    fn attrs_categories_collect_in_order_and_dedupe() {
        let pairs = vec![
            ("category".into(), "5000".into()),
            ("category".into(), "5070".into()),
            ("category".into(), "5000".into()),
        ];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert_eq!(
            result.provider_extra.get("provider_categories"),
            Some(&serde_json::json!(["5000", "5070"]))
        );
    }

    #[test]
    fn attrs_prematch() {
        let pairs = vec![("prematch".into(), "1".into())];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        let flags = result.provider_extra.get("indexer_flags").unwrap();
        assert!(
            flags
                .as_array()
                .unwrap()
                .contains(&serde_json::Value::from("scene"))
        );
    }

    #[test]
    fn attrs_nuked() {
        let pairs = vec![("nuked".into(), "1".into())];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        let flags = result.provider_extra.get("indexer_flags").unwrap();
        assert!(
            flags
                .as_array()
                .unwrap()
                .contains(&serde_json::Value::from("nuked"))
        );
    }

    #[test]
    fn attrs_ignores_zero_values() {
        let pairs = vec![
            ("tvdbid".into(), "0".into()),
            ("imdb".into(), "0".into()),
            ("prematch".into(), "0".into()),
            ("nuked".into(), "0".into()),
        ];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert!(
            result.provider_extra.is_empty(),
            "got: {:?}",
            result.provider_extra
        );
    }

    #[test]
    fn attrs_external_ids_accept_every_arr_spelling() {
        let pairs: Vec<(String, String)> = [
            ("tvdb", "393199"),
            ("tmdbid", "1396"),
            ("imdb", "0903747"),
            ("rageid", "18164"),
            ("tvmaze", "169"),
            ("traktid", "1388"),
            ("doubanid", "3016187"),
            ("anidbid", "69"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        let id = |key: &str| result.external_ids.get(key).map(String::as_str);
        assert_eq!(id("tvdb_id"), Some("393199"));
        assert_eq!(id("tmdb_id"), Some("1396"));
        assert_eq!(id("imdb_id"), Some("0903747"));
        assert_eq!(id("tvrage_id"), Some("18164"));
        assert_eq!(id("tvmaze_id"), Some("169"));
        assert_eq!(id("trakt_id"), Some("1388"));
        assert_eq!(id("douban_id"), Some("3016187"));
        assert_eq!(id("anidb_id"), Some("69"));
        // Legacy read path stays populated for the host's id disambiguator.
        assert_eq!(
            result.provider_extra.get("response_tvdbid"),
            Some(&serde_json::Value::from("393199"))
        );
        assert_eq!(
            result.provider_extra.get("response_imdbid"),
            Some(&serde_json::Value::from("0903747"))
        );
    }

    #[test]
    fn attrs_first_external_id_spelling_wins() {
        let pairs = vec![
            ("tvdbid".to_string(), "1".to_string()),
            ("tvdb".to_string(), "2".to_string()),
        ];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert_eq!(
            result.external_ids.get("tvdb_id").map(String::as_str),
            Some("1")
        );
    }

    #[test]
    fn attrs_generic_fallbacks_fill_only_empty_fields() {
        let pairs: Vec<(String, String)> = [
            ("grabs", "1,234"),
            ("language", "English - French, German"),
            ("subs", "English, Spanish"),
            ("genre", "Drama, Crime"),
            ("year", "2019"),
            ("imdbtitle", "Some Title"),
            ("coverurl", "https://images.example/cover.jpg"),
            ("files", "12"),
            ("booktitle", "A Book"),
            ("artist", "An Artist"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert_eq!(result.grabs, Some(1234));
        assert_eq!(result.languages, vec!["English", "French", "German"]);
        assert_eq!(result.subtitles, vec!["English", "Spanish"]);
        assert_eq!(
            result.provider_extra.get("genres"),
            Some(&serde_json::json!(["Drama", "Crime"]))
        );
        assert_eq!(
            result.provider_extra.get("year"),
            Some(&serde_json::json!(2019))
        );
        assert_eq!(
            result.provider_extra.get("imdb_title"),
            Some(&serde_json::json!("Some Title"))
        );
        assert_eq!(
            result.provider_extra.get("poster_url"),
            Some(&serde_json::json!("https://images.example/cover.jpg"))
        );
        assert_eq!(
            result.provider_extra.get("files"),
            Some(&serde_json::json!(12))
        );
        assert_eq!(
            result.provider_extra.get("book_title"),
            Some(&serde_json::json!("A Book"))
        );
        assert_eq!(
            result.provider_extra.get("artist"),
            Some(&serde_json::json!("An Artist"))
        );

        // A profile or plugin extractor that already claimed the field wins.
        let mut claimed = make_result();
        claimed.grabs = Some(7);
        claimed.languages = vec!["Japanese".to_string()];
        claimed.subtitles = vec!["Dutch".to_string()];
        apply_standard_attrs(&pairs, &mut claimed, &mut usenet_date);
        assert_eq!(claimed.grabs, Some(7));
        assert_eq!(claimed.languages, vec!["Japanese"]);
        assert_eq!(claimed.subtitles, vec!["Dutch"]);
    }

    #[test]
    fn attrs_torrent_fields_reach_typed_result_without_a_plugin_extractor() {
        let pairs: Vec<(String, String)> = [
            ("seeders", "42"),
            ("leechers", "9"),
            ("downloadvolumefactor", "0"),
            ("uploadvolumefactor", "2"),
            ("minimumratio", "1.5"),
            ("minimumseedtime", "3600"),
            ("infohash", "ABCDEF1234567890ABCDEF1234567890ABCDEF12"),
            (
                "magneturl",
                "magnet:?xt=urn:btih:abcdef1234567890abcdef1234567890abcdef12",
            ),
            ("tag", "internal, exclusive, whatever"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        apply_provider_extra_fields(&mut result);
        assert_eq!(result.seeders, Some(42));
        assert_eq!(result.leechers, Some(9));
        assert_eq!(result.peers, Some(51));
        assert_eq!(result.download_volume_factor, Some(0.0));
        assert_eq!(result.upload_volume_factor, Some(2.0));
        assert_eq!(result.minimum_seed_ratio, Some(1.5));
        assert_eq!(result.minimum_seed_time_minutes, Some(60));
        assert_eq!(
            result.info_hash_v1.as_deref(),
            Some("abcdef1234567890abcdef1234567890abcdef12")
        );
        assert!(
            result
                .magnet_url
                .as_deref()
                .unwrap()
                .starts_with("magnet:?xt=")
        );
        for flag in ["freeleech", "doubleupload", "internal", "exclusive"] {
            assert!(
                result.indexer_flags.iter().any(|f| f == flag),
                "missing {flag} in {:?}",
                result.indexer_flags
            );
        }
        assert!(!result.indexer_flags.iter().any(|f| f == "whatever"));
        assert_eq!(
            result.provider_extra.get("tags"),
            Some(&serde_json::json!(["internal", "exclusive", "whatever"]))
        );
    }

    #[test]
    fn attrs_reject_non_magnet_and_malformed_hash() {
        let pairs = vec![
            (
                "magneturl".to_string(),
                "https://example/not-a-magnet".to_string(),
            ),
            ("infohash".to_string(), "not-hex".to_string()),
        ];
        let mut result = make_result();
        let mut usenet_date = None;
        apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
        assert!(
            result.provider_extra.is_empty(),
            "got {:?}",
            result.provider_extra
        );
    }

    #[test]
    fn category_elements_join_provider_categories_when_numeric() {
        let mut attrs = Vec::new();
        push_category_element("5000", &mut attrs);
        push_category_element(" 5040 ", &mut attrs);
        push_category_element("TV > HD", &mut attrs);
        push_category_element("", &mut attrs);
        assert_eq!(
            attrs,
            vec![
                ("category".to_string(), "5000".to_string()),
                ("category".to_string(), "5040".to_string())
            ]
        );
    }

    #[test]
    fn xml_plain_category_elements_and_prowlarr_attrs_parsed() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Example.Show.S01E01.1080p.WEB</title>
    <guid>https://prowlarr.example/1</guid>
    <link>https://prowlarr.example/dl/1</link>
    <category>5000</category>
    <category>5040</category>
    <category>TV &gt; HD</category>
    <enclosure url="https://prowlarr.example/dl/1" length="1000" type="application/x-nzb"/>
    <newznab:attr name="tvdbid" value="393199"/>
    <newznab:attr name="tvmazeid" value="169"/>
    <newznab:attr name="subs" value="English"/>
    <newznab:attr name="genre" value="Drama"/>
    <newznab:attr name="year" value="2019"/>
    <newznab:attr name="coverurl" value="https://prowlarr.example/poster.jpg"/>
    <newznab:attr name="tag" value="internal"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        let result = &results[0];
        assert_eq!(
            result.provider_extra.get("provider_categories"),
            Some(&serde_json::json!(["5000", "5040"]))
        );
        assert_eq!(
            result.external_ids.get("tvdb_id").map(String::as_str),
            Some("393199")
        );
        assert_eq!(
            result.external_ids.get("tvmaze_id").map(String::as_str),
            Some("169")
        );
        assert_eq!(result.subtitles, vec!["English"]);
        assert_eq!(
            result.provider_extra.get("genres"),
            Some(&serde_json::json!(["Drama"]))
        );
        assert_eq!(
            result.provider_extra.get("year"),
            Some(&serde_json::json!(2019))
        );
        assert_eq!(
            result.provider_extra.get("poster_url"),
            Some(&serde_json::json!("https://prowlarr.example/poster.jpg"))
        );
        assert!(result.indexer_flags.iter().any(|f| f == "internal"));
    }

    #[test]
    fn json_plain_category_and_id_attrs_parsed() {
        let body = r#"{
            "channel": {
                "item": [{
                    "title": "Example.Movie.2019.1080p",
                    "guid": "abc",
                    "category": ["2000", "2040"],
                    "enclosure": {"@attributes": {"url": "https://x/dl", "length": "10", "type": "application/x-nzb"}},
                    "attr": [
                        {"@attributes": {"name": "tmdb", "value": "1396"}},
                        {"@attributes": {"name": "imdb", "value": "0903747"}},
                        {"@attributes": {"name": "category", "value": "2000"}}
                    ]
                }]
            }
        }"#;
        let (results, _, _) = parse_newznab_json(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        let result = &results[0];
        assert_eq!(
            result.external_ids.get("tmdb_id").map(String::as_str),
            Some("1396")
        );
        assert_eq!(
            result.external_ids.get("imdb_id").map(String::as_str),
            Some("0903747")
        );
        assert_eq!(
            result.provider_extra.get("provider_categories"),
            Some(&serde_json::json!(["2000", "2040"]))
        );
    }

    // ── parse_error_json ─────────────────────────────────────────────────

    #[test]
    fn json_error_present() {
        let body = r#"{"error":{"@attributes":{"code":"100","description":"bad key"}}}"#;
        let result = parse_error_json(body);
        assert_eq!(result, Some(("100".into(), "bad key".into())));
    }

    #[test]
    fn json_error_absent() {
        let body = r#"{"channel":{}}"#;
        assert_eq!(parse_error_json(body), None);
    }

    #[test]
    fn json_account_invalid_key_status_is_error() {
        let body = r#"{"channel":{"account":{"@attributes":{"status":"Invalid API Key"}}}}"#;
        let result = parse_error_json(body);
        assert_eq!(result, Some(("100".into(), "Invalid API Key".into())));
    }

    #[test]
    fn json_account_ok_status_is_not_error() {
        let body = r#"{"channel":{"account":{"@attributes":{"status":"OK"}}}}"#;
        assert_eq!(parse_error_json(body), None);
    }

    #[test]
    fn json_malformed() {
        assert_eq!(parse_error_json("not json"), None);
    }

    #[test]
    fn shared_actions_do_not_expose_newznab_connection_test() {
        use std::future::Future;
        use std::task::{Context, Poll, Waker};

        let mut action = Box::pin(execute_provider_action(
            &InertContext,
            PluginActionRequest {
                action: "newznabConnectionTest".to_string(),
                payload: serde_json::json!({}),
            },
        ));
        let mut context = Context::from_waker(Waker::noop());
        let Poll::Ready(result) = action.as_mut().poll(&mut context) else {
            panic!("an unsupported shared action must not perform host I/O");
        };
        assert_eq!(
            result.expect("legacy unsupported response").payload,
            serde_json::json!({})
        );
    }

    #[test]
    fn connection_test_requests_one_result_even_with_a_custom_limit() {
        let url = build_search_url(
            "https://indexer.example/api",
            "search",
            None,
            "synthetic-key",
            None,
            None,
            None,
            None,
            None,
            None,
            1,
            None,
            None,
            &connection_test_additional_params("?limit=200&custom=encoded%2Fvalue"),
        )
        .unwrap();
        let url = Url::parse(&url).unwrap();
        let pairs: BTreeMap<String, String> = url.query_pairs().into_owned().collect();
        assert_eq!(pairs.get("limit").map(String::as_str), Some("1"));
        assert_eq!(
            pairs.get("custom").map(String::as_str),
            Some("encoded/value")
        );
        assert_eq!(
            pairs.get("apikey").map(String::as_str),
            Some("synthetic-key")
        );
        assert_eq!(pairs.get("t").map(String::as_str), Some("search"));
    }

    #[test]
    fn connection_test_requires_a_parseable_nonempty_feed() {
        let valid = r#"{
          "channel": {
            "item": [{
              "title": "Test.Release.1080p",
              "guid": "test-guid",
              "enclosure": {"@attributes": {
                "url": "https://indexer.example/get/test-guid",
                "length": "123",
                "type": "application/x-nzb"
              }}
            }]
          }
        }"#;
        assert!(validate_newznab_connection_feed(200, valid, 1).is_ok());
        assert!(
            validate_newznab_connection_feed(200, r#"{"channel":{}}"#, 1)
                .unwrap_err()
                .to_string()
                .contains("returned no results")
        );
        assert!(
            validate_newznab_connection_feed(
                200,
                r#"{"error":{"@attributes":{"code":"100","description":"Invalid API Key"}}}"#,
                1,
            )
            .unwrap_err()
            .to_string()
            .contains("API key")
        );
    }

    // ── parse_error_xml ──────────────────────────────────────────────────

    #[test]
    fn xml_error_present() {
        let body = r#"<?xml version="1.0"?><error code="100" description="bad key"/>"#;
        let result = parse_error_xml(body);
        assert_eq!(result, Some(("100".into(), "bad key".into())));
    }

    #[test]
    fn xml_error_absent() {
        let body = "<rss><channel></channel></rss>";
        assert_eq!(parse_error_xml(body), None);
    }

    #[test]
    fn xml_account_invalid_key_status_is_error() {
        let body = r#"<rss><channel><account status="Invalid API Key"/></channel></rss>"#;
        let result = parse_error_xml(body);
        assert_eq!(result, Some(("100".into(), "Invalid API Key".into())));
    }

    #[test]
    fn xml_error_partial() {
        let body = r#"<?xml version="1.0"?><error code="100"/>"#;
        let result = parse_error_xml(body);
        assert_eq!(result, Some(("100".into(), "unknown".into())));
    }

    // ── parse_newznab_json ───────────────────────────────────────────────

    #[test]
    fn json_empty_channel() {
        let body = r#"{"channel":{}}"#;
        let (results, _, _) = parse_newznab_json(body, 100, extract_base_metadata).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn json_requires_a_channel_root() {
        let error = parse_newznab_json("{}", 100, extract_base_metadata).unwrap_err();
        assert!(error.to_string().contains("missing channel root"));
    }

    #[test]
    fn malformed_json_is_not_an_empty_feed() {
        let error = parse_newznab_json("<html>indexer login</html>", 100, extract_base_metadata)
            .unwrap_err();
        assert!(error.to_string().contains("invalid Newznab JSON feed"));
    }

    #[test]
    fn feed_parser_classifies_html_invalid_roots_and_truncation() {
        let html = parse_newznab_feed(
            "<html>upstream landing page</html>",
            false,
            100,
            extract_base_metadata,
        )
        .unwrap_err();
        assert!(matches!(
            html.kind,
            IndexerSearchInvalidResponseKind::UnexpectedContentType
        ));

        let invalid_root = parse_newznab_feed("{}", false, 100, extract_base_metadata).unwrap_err();
        assert!(matches!(
            invalid_root.kind,
            IndexerSearchInvalidResponseKind::InvalidRoot
        ));

        let truncated =
            parse_newznab_feed("<rss><channel>", true, 100, extract_base_metadata).unwrap_err();
        assert!(matches!(
            truncated.kind,
            IndexerSearchInvalidResponseKind::TruncatedBody
        ));
    }

    #[test]
    fn later_page_failures_retain_candidates_as_typed_partial_results() {
        let response = SearchResponse {
            results: vec![SearchResult {
                title: "Example.Release.S01E01".to_string(),
                ..SearchResult::default()
            }],
            ..SearchResponse::default()
        };
        let error = incomplete_newznab_search_error(
            response,
            IndexerSearchIncompleteReason::MalformedContent,
            None,
            true,
            Some(IndexerSearchInvalidResponseKind::MalformedBody),
            "later page was malformed".to_string(),
        );
        let structured = error.as_plugin_error().expect("structured plugin error");
        let Some(PluginErrorDetails::IndexerSearch(IndexerSearchPluginError::PartialResults {
            response,
            reason,
            ..
        })) = structured.details.as_ref()
        else {
            panic!("expected typed partial results");
        };
        assert_eq!(response.results.len(), 1);
        assert_eq!(*reason, IndexerSearchIncompleteReason::MalformedContent);
    }

    #[test]
    fn json_single_item() {
        let body = r#"{
            "channel": {
                "item": {
                    "title": "Test.Release.720p",
                    "guid": "abc123",
                    "link": "https://example.com/details/abc123",
                    "comments": "https://example.com/details/abc123#comments",
                    "pubDate": "Mon, 01 Jan 2024 12:00:00 +0000",
                    "enclosure": {
                        "@attributes": {
                            "url": "https://example.com/download/abc123",
                            "length": "1073741824",
                            "type": "application/x-nzb"
                        }
                    },
                    "attr": [
                        {"@attributes": {"name": "grabs", "value": "42"}},
                        {"@attributes": {"name": "language", "value": "English"}}
                    ]
                }
            }
        }"#;
        let (results, _, _) = parse_newznab_json(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        let r = &results[0];
        assert_eq!(r.title, "Test.Release.720p");
        assert_eq!(r.guid.as_deref(), Some("abc123"));
        assert_eq!(
            r.download_url.as_deref(),
            Some("https://example.com/download/abc123")
        );
        assert_eq!(r.size_bytes, Some(1_073_741_824));
        assert_eq!(r.grabs, Some(42));
        assert_eq!(r.languages, vec!["English"]);
        assert_eq!(
            r.info_url.as_deref(),
            Some("https://example.com/details/abc123")
        );
    }

    #[test]
    fn json_multiple_items_respects_limit() {
        let body = r#"{
            "channel": {
                "item": [
                    {"title": "Item 1", "guid": "a"},
                    {"title": "Item 2", "guid": "b"},
                    {"title": "Item 3", "guid": "c"}
                ]
            }
        }"#;
        let (results, _, _) = parse_newznab_json(body, 2, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn json_item_without_title_skipped() {
        let body = r#"{"channel":{"item":{"guid":"abc"}}}"#;
        let (results, _, _) = parse_newznab_json(body, 100, extract_base_metadata).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn json_api_limits_extracted() {
        let body = r#"{
            "channel": {},
            "limits": {
                "@attributes": {
                    "api_current": "5",
                    "api_max": "100",
                    "grab_current": "10",
                    "grab_max": "500"
                }
            }
        }"#;
        let (_, limits, _) = parse_newznab_json(body, 100, extract_base_metadata).unwrap();
        assert_eq!(limits.api_current, Some(5));
        assert_eq!(limits.api_max, Some(100));
        assert_eq!(limits.grab_current, Some(10));
        assert_eq!(limits.grab_max, Some(500));
    }

    // ── parse_newznab_xml ────────────────────────────────────────────────

    #[test]
    fn xml_empty_rss() {
        let body = r#"<?xml version="1.0"?><rss><channel></channel></rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn xml_requires_rss_channel_root_and_well_formed_body() {
        let html = parse_newznab_xml(
            "<html><body>login</body></html>",
            100,
            extract_base_metadata,
        )
        .unwrap_err();
        assert!(html.to_string().contains("expected rss"));

        let malformed =
            parse_newznab_xml("<rss><channel>", 100, extract_base_metadata).unwrap_err();
        assert!(malformed.to_string().contains("invalid Newznab XML feed"));
    }

    #[test]
    fn xml_single_item() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Test.Release.1080p</title>
    <guid>def456</guid>
    <link>https://example.com/details/def456</link>
    <comments>https://example.com/details/def456#comments</comments>
    <pubDate>Tue, 02 Jan 2024 14:00:00 +0000</pubDate>
    <enclosure url="https://example.com/dl/def456" length="2147483648" type="application/x-nzb"/>
    <newznab:attr name="grabs" value="99"/>
    <newznab:attr name="language" value="English - French"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        let r = &results[0];
        assert_eq!(r.title, "Test.Release.1080p");
        assert_eq!(r.guid.as_deref(), Some("def456"));
        assert_eq!(
            r.download_url.as_deref(),
            Some("https://example.com/dl/def456")
        );
        assert_eq!(r.size_bytes, Some(2_147_483_648));
        assert_eq!(r.grabs, Some(99));
        assert_eq!(r.languages, vec!["English", "French"]);
        assert_eq!(
            r.info_url.as_deref(),
            Some("https://example.com/details/def456")
        );
    }

    #[test]
    fn xml_extracts_password_hint() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Protected.Release.1080p</title>
    <newznab:attr name="password" value=" archive-password "/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].password_hint.as_deref(),
            Some("archive-password")
        );
        assert_eq!(
            results[0]
                .provider_extra
                .get("password")
                .and_then(|value| value.as_str()),
            Some("archive-password")
        );
        assert_eq!(
            results[0]
                .provider_extra
                .get("password_protected")
                .and_then(|value| value.as_bool()),
            Some(true)
        );
    }

    #[test]
    fn xml_treats_password_flags_as_protection_only() {
        for marker in ["1", "true", "yes", "passworded", "protected"] {
            let body = format!(
                r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Protected.Release.1080p</title>
    <newznab:attr name="password" value="{marker}"/>
  </item>
</channel>
</rss>"#
            );
            let (results, _, _) = parse_newznab_xml(&body, 100, extract_base_metadata).unwrap();
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].password_hint, None);
            assert!(!results[0].provider_extra.contains_key("password"));
            assert_eq!(
                results[0]
                    .provider_extra
                    .get("password_protected")
                    .and_then(|value| value.as_bool()),
                Some(true),
                "marker {marker:?} should be protection metadata only"
            );
        }
    }

    #[test]
    fn xml_ignores_zero_password_hint() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Unprotected.Release.1080p</title>
    <newznab:attr name="password" value="0"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].password_hint, None);
        assert!(!results[0].provider_extra.contains_key("password"));
        assert_eq!(
            results[0]
                .provider_extra
                .get("password_protected")
                .and_then(|value| value.as_bool()),
            Some(false)
        );
    }

    #[test]
    fn xml_reads_attr_elements_written_as_open_close_pairs() {
        // Go's encoding/xml and some indexers never emit `<attr … />`; the pair
        // form is the same element and must yield the same attributes.
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/" xmlns:torznab="http://torznab.com/schemas/2015/feed">
<channel>
  <item>
    <title>Torrent.Release.1080p</title>
    <enclosure url="https://example.com/dl/release.torrent" length="1234" type="application/x-bittorrent"></enclosure>
    <torznab:attr name="seeders" value="7"></torznab:attr>
    <torznab:attr name="peers" value="9"></torznab:attr>
    <newznab:attr name="grabs" value="3"></newznab:attr>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_torrent_test_metadata).unwrap();
        assert_eq!(results.len(), 1);
        let r = &results[0];
        assert_eq!(r.seeders, Some(7));
        assert_eq!(r.peers, Some(9));
        assert_eq!(
            r.download_url.as_deref(),
            Some("https://example.com/dl/release.torrent")
        );
    }

    #[test]
    fn minimum_seed_time_seconds_round_up_to_whole_minutes() {
        for (seconds, minutes) in [("0", 0), ("1", 1), ("60", 1), ("61", 2), ("604800", 10_080)] {
            let pairs = vec![("minimumseedtime".to_string(), seconds.to_string())];
            let mut result = make_result();
            let mut usenet_date = None;
            apply_standard_attrs(&pairs, &mut result, &mut usenet_date);
            apply_provider_extra_fields(&mut result);
            assert_eq!(
                result.minimum_seed_time_minutes,
                Some(minutes),
                "{seconds}s"
            );
        }
    }

    #[test]
    fn xml_maps_torrent_extra_to_typed_fields() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Torrent.Release.1080p</title>
    <enclosure url="https://example.com/dl/release.torrent" length="1234" type="application/x-bittorrent"/>
    <newznab:attr name="seeders" value="42"/>
    <newznab:attr name="leechers" value="9"/>
    <newznab:attr name="downloadvolumefactor" value="0.5"/>
    <newznab:attr name="uploadvolumefactor" value="2"/>
    <newznab:attr name="minimumratio" value="1.5"/>
    <newznab:attr name="minimumseedtime" value="604800"/>
    <newznab:attr name="infohash" value="ABCDEF1234567890ABCDEF1234567890ABCDEF12"/>
    <newznab:attr name="magneturl" value="magnet:?xt=urn:btih:abcdef"/>
    <newznab:attr name="tag" value="internal"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_torrent_test_metadata).unwrap();
        assert_eq!(results.len(), 1);
        let r = &results[0];

        assert_eq!(r.seeders, Some(42));
        assert_eq!(r.leechers, Some(9));
        assert_eq!(r.peers, Some(51));
        assert_eq!(r.download_volume_factor, Some(0.5));
        assert_eq!(r.upload_volume_factor, Some(2.0));
        assert_eq!(r.minimum_seed_ratio, Some(1.5));
        // Seven days in seconds, as Torznab sends it, is seven days in minutes.
        assert_eq!(r.minimum_seed_time_minutes, Some(10_080));
        assert_eq!(
            r.provider_extra.get("minimumseedtime"),
            Some(&serde_json::Value::from(604_800))
        );
        assert_eq!(
            r.info_hash_v1.as_deref(),
            Some("abcdef1234567890abcdef1234567890abcdef12")
        );
        assert_eq!(r.magnet_url.as_deref(), Some("magnet:?xt=urn:btih:abcdef"));
        assert!(r.indexer_flags.iter().any(|flag| flag == "halfleech"));
        assert!(r.indexer_flags.iter().any(|flag| flag == "doubleupload"));
        assert!(r.indexer_flags.iter().any(|flag| flag == "internal"));
    }

    #[test]
    fn xml_enclosure_url_unescapes_query_delimiters() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Escaped.Link.Release</title>
    <enclosure url="http://localhost:9696/1/download?apikey=test&amp;link=abc123&amp;file=Escaped.Link.Release" length="1024" type="application/x-nzb"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].download_url.as_deref(),
            Some(
                "http://localhost:9696/1/download?apikey=test&link=abc123&file=Escaped.Link.Release"
            )
        );
    }

    #[test]
    fn xml_prefers_nzb_enclosure_over_torrent_enclosure() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>AnimeTosho.Style.Release</title>
    <enclosure url="https://storage.example/torrent/release.torrent" length="0" type="application/x-bittorrent"/>
    <enclosure url="https://storage.example/nzbs/release.nzb" length="0" type="application/x-nzb"/>
    <newznab:attr name="size" value="123456789"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].download_url.as_deref(),
            Some("https://storage.example/nzbs/release.nzb")
        );
        assert_eq!(results[0].size_bytes, Some(123456789));
        assert!(!results[0].provider_extra.contains_key("enclosure_type"));
    }

    #[test]
    fn xml_multiple_items_respects_limit() {
        let body = r#"<?xml version="1.0"?>
<rss><channel>
  <item><title>A</title></item>
  <item><title>B</title></item>
  <item><title>C</title></item>
</channel></rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 1, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "A");
    }

    #[test]
    fn xml_size_fallback_from_attr() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <item>
    <title>Fallback Size</title>
    <enclosure url="https://example.com/dl/x" length="0" type="application/x-nzb"/>
    <newznab:attr name="size" value="12345"/>
  </item>
</channel>
</rss>"#;
        let (results, _, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].size_bytes, Some(12345));
    }

    #[test]
    fn xml_limits_parsed() {
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <newznab:limits api_current="5" api_max="100" grab_current="10" grab_max="500"/>
</channel>
</rss>"#;
        let (results, limits, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert!(results.is_empty());
        assert_eq!(limits.api_current, Some(5));
        assert_eq!(limits.api_max, Some(100));
        assert_eq!(limits.grab_current, Some(10));
        assert_eq!(limits.grab_max, Some(500));
    }

    #[test]
    fn xml_nntmux_apilimits_parsed() {
        // NNTmux spells the element `apilimits` and the attributes without
        // underscores, and adds `apioldesttime`, which has no field here.
        let body = r#"<?xml version="1.0"?>
<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
<channel>
  <newznab:apilimits apicurrent="7" apimax="250" grabcurrent="3" grabmax="75" apioldesttime="2020-01-01 00:00:00"/>
</channel>
</rss>"#;
        let (results, limits, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert!(results.is_empty());
        assert_eq!(limits.api_current, Some(7));
        assert_eq!(limits.api_max, Some(250));
        assert_eq!(limits.grab_current, Some(3));
        assert_eq!(limits.grab_max, Some(75));
    }

    #[test]
    fn xml_unprefixed_apilimits_parsed() {
        let body = r#"<?xml version="1.0"?>
<rss>
<channel>
  <apilimits apicurrent="1" apimax="10" grabcurrent="2" grabmax="20"/>
</channel>
</rss>"#;
        let (_, limits, _) = parse_newznab_xml(body, 100, extract_base_metadata).unwrap();
        assert_eq!(limits.api_current, Some(1));
        assert_eq!(limits.api_max, Some(10));
        assert_eq!(limits.grab_current, Some(2));
        assert_eq!(limits.grab_max, Some(20));
    }

    #[test]
    fn api_limits_element_names_are_recognised_by_local_name() {
        assert!(is_api_limits_element("limits"));
        assert!(is_api_limits_element("newznab:limits"));
        assert!(is_api_limits_element("apilimits"));
        assert!(is_api_limits_element("newznab:apilimits"));
        assert!(!is_api_limits_element("newznab:attr"));
        assert!(!is_api_limits_element("apilimitsextra"));
    }

    // ── extract_base_metadata ────────────────────────────────────────────

    #[test]
    fn base_extracts_language_and_grabs() {
        let pairs = vec![
            ("language".into(), "English - French".into()),
            ("grabs".into(), "1,234".into()),
        ];
        let (languages, grabs, extra) = extract_base_metadata(&pairs, None);
        assert_eq!(languages, vec!["English", "French"]);
        assert_eq!(grabs, Some(1234));
        assert!(extra.is_empty());
    }

    #[test]
    fn base_ignores_unknown_attrs() {
        let pairs = vec![("foo".into(), "bar".into())];
        let (languages, grabs, extra) = extract_base_metadata(&pairs, None);
        assert!(languages.is_empty());
        assert_eq!(grabs, None);
        assert!(extra.is_empty());
    }

    #[test]
    fn base_extracts_password_hint() {
        let pairs = vec![("password".into(), " correct horse battery staple ".into())];
        let (_, _, extra) = extract_base_metadata(&pairs, None);
        assert_eq!(
            extra.get("password"),
            Some(&serde_json::Value::from("correct horse battery staple"))
        );
        assert_eq!(
            extra.get("password_protected"),
            Some(&serde_json::Value::from(true))
        );
    }

    #[test]
    fn base_ignores_empty_and_zero_password_hints() {
        for value in ["", "  "] {
            let pairs = vec![("password".into(), value.into())];
            let (_, _, extra) = extract_base_metadata(&pairs, None);
            assert!(
                !extra.contains_key("password"),
                "password attr {value:?} should not become a password hint"
            );
            assert!(!extra.contains_key("password_protected"));
        }

        for value in ["0", " 0 ", "false", "no"] {
            let pairs = vec![("password".into(), value.into())];
            let (_, _, extra) = extract_base_metadata(&pairs, None);
            assert!(
                !extra.contains_key("password"),
                "password attr {value:?} should not become a password hint"
            );
            assert_eq!(
                extra.get("password_protected"),
                Some(&serde_json::Value::from(false))
            );
        }
    }

    #[test]
    fn base_treats_password_flags_as_protection_only() {
        for value in ["1", "true", "yes", "passworded", "protected"] {
            let pairs = vec![("password".into(), value.into())];
            let (_, _, extra) = extract_base_metadata(&pairs, None);
            assert!(
                !extra.contains_key("password"),
                "password attr {value:?} should not become a password hint"
            );
            assert_eq!(
                extra.get("password_protected"),
                Some(&serde_json::Value::from(true))
            );
        }
    }

    // ── standard_config_fields ───────────────────────────────────────────

    #[test]
    fn config_fields_has_api_path_and_additional_params() {
        let fields = standard_config_fields(None);
        assert_eq!(fields.len(), 5);
        assert_eq!(fields[0].key, "base_url");
        assert!(fields[0].required);
        assert_eq!(fields[1].key, "api_key");
        assert!(!fields[1].required);
        assert_eq!(fields[2].key, "api_path");
        assert_eq!(fields[3].key, "additional_params");
        assert_eq!(fields[4].key, "request_interval_ms");
        assert_eq!(fields[4].default_value.as_deref(), Some("500"));
        assert_eq!(
            fields[4].help_text.as_deref(),
            Some("Minimum delay between upstream request starts; defaults to 500 ms.")
        );

        // Connecting needs a URL and a key; the rest is tuning and sits behind
        // the advanced disclosure. Shared with Torznab, which uses these fields
        // too.
        assert!(!fields[0].advanced, "base_url is what you connect with");
        assert!(!fields[1].advanced, "api_key is what you connect with");
        for index in [2, 3, 4] {
            assert!(fields[index].advanced, "{} is tuning", fields[index].key);
        }
    }

    /// The API key is not required outright, because Custom may point at a
    /// service we know nothing about — but every bundled profile authenticates
    /// by key, so choosing one makes it required. This is the nzbgeek case.
    #[test]
    fn api_key_is_required_once_a_known_provider_is_chosen() {
        let fields = standard_config_fields(None);
        let api_key = fields
            .iter()
            .find(|field| field.key == "api_key")
            .expect("api_key is declared");
        assert!(!api_key.required);

        let condition = api_key
            .required_when
            .as_ref()
            .expect("api_key raises on the chosen profile");
        assert_eq!(condition.key, "profile_id");
        assert_eq!(condition.op, ConditionOp::NotIn);

        let holds = |value: &str| {
            !condition
                .values
                .iter()
                .any(|candidate| candidate == value.trim())
        };
        assert!(holds("nzbgeek"), "a known provider needs its key");
        assert!(!holds("custom"), "Custom may be keyless");
        assert!(
            !holds(""),
            "nothing is demanded before a provider is chosen"
        );
    }

    #[test]
    fn http_behavior_defaults_keep_generic_caps() {
        let behavior = NewznabHttpBehavior::default();
        assert_eq!(behavior.pre_request_delay, Duration::from_millis(500));
        assert_eq!(behavior.retry_max_attempts, 1);
        assert_eq!(behavior.max_search_pages, DEFAULT_MAX_SEARCH_PAGES);
        assert!(behavior.hit_budget.is_none());
    }

    #[test]
    fn request_interval_uses_positive_override_or_shared_default() {
        assert_eq!(
            request_interval_from_config(Some("375")),
            Duration::from_millis(375)
        );
        assert_eq!(
            request_interval_from_config(Some("0")),
            Duration::from_millis(500)
        );
        assert_eq!(
            request_interval_from_config(Some("invalid")),
            Duration::from_millis(500)
        );
    }

    #[test]
    fn hit_budget_snapshot_resets_hour_and_day_buckets() {
        let budget = NewznabHitBudget {
            var_key: "test".to_string(),
            hourly_limit: 30,
            daily_limit: 150,
        };
        let state = StoredHitBudget {
            hour_bucket: 1,
            hourly_count: 29,
            day_bucket: 1,
            daily_count: 149,
        };

        let (snapshot, state) = snapshot_for_budget(&budget, state, 2 * 86_400);

        assert_eq!(snapshot.hourly_count, 0);
        assert_eq!(snapshot.daily_count, 0);
        assert!(!snapshot.exhausted());
        assert_eq!(state.hour_bucket, 48);
        assert_eq!(state.day_bucket, 2);
    }

    #[test]
    fn hit_budget_snapshot_detects_tighter_exhausted_window() {
        let budget = NewznabHitBudget {
            var_key: "test".to_string(),
            hourly_limit: 30,
            daily_limit: 150,
        };
        let state = StoredHitBudget {
            hour_bucket: 10,
            hourly_count: 30,
            day_bucket: 0,
            daily_count: 40,
        };

        let (snapshot, _) = snapshot_for_budget(&budget, state, 10 * 3_600);

        assert!(snapshot.exhausted());
        assert_eq!(snapshot.limiting_current_max(), (Some(30), Some(30)));
    }

    #[test]
    fn retry_after_seconds_parse_as_delay() {
        assert_eq!(
            parse_retry_after("12", 0),
            Some(std::time::Duration::from_secs(12))
        );
        assert_eq!(parse_retry_after("not-a-number", 0), None);
    }

    #[test]
    fn retry_after_http_date_parse_as_delay() {
        let now_ms = 1_700_000_000_000;
        let retry_at = UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_120);
        let header = httpdate::fmt_http_date(retry_at);
        let delay = parse_retry_after(&header, now_ms).expect("HTTP-date Retry-After should parse");
        assert_eq!(delay, std::time::Duration::from_secs(120));
    }

    #[test]
    fn rate_limit_reset_accepts_epoch_or_relative_seconds() {
        assert_eq!(
            parse_rate_limit_reset("45", 1_000),
            Some(std::time::Duration::from_secs(45))
        );
        assert_eq!(
            parse_rate_limit_reset("2000000000", 1_999_999_970),
            Some(std::time::Duration::from_secs(30))
        );
    }

    #[test]
    fn rate_limit_pause_requires_zero_remaining() {
        let mut headers = HashMap::from([
            ("x-ratelimit-remaining".to_string(), "1".to_string()),
            ("x-ratelimit-reset".to_string(), "30".to_string()),
        ]);
        assert_eq!(
            rate_limit_pause_from_headers(
                &InertContext,
                &headers,
                std::time::Duration::from_secs(60)
            ),
            None
        );

        headers.insert("x-ratelimit-remaining".to_string(), "0".to_string());
        assert_eq!(
            rate_limit_pause_from_headers(
                &InertContext,
                &headers,
                std::time::Duration::from_secs(10)
            ),
            Some(std::time::Duration::from_secs(10))
        );
    }

    fn caps_document(searching: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<caps>
  <server title="Synthetic Nab"/>
  <limits max="100" default="100"/>
  {searching}
  <categories>
    <category id="2000" name="Movies">
      <subcat id="2040" name="Movies/HD"/>
    </category>
    <category id="5000" name="TV"/>
  </categories>
</caps>"#
        )
    }

    fn mode(available: bool, params: &[&str]) -> NewznabSearchMode {
        NewznabSearchMode {
            available,
            params: params.iter().map(|value| value.to_string()).collect(),
        }
    }

    fn sample_caps() -> NewznabSearchCaps {
        NewznabSearchCaps {
            search: mode(true, &["q"]),
            tv_search: mode(true, &["q", "tvdbid", "season", "ep"]),
            movie_search: mode(true, &["q", "imdbid"]),
            ..NewznabSearchCaps::default()
        }
    }

    const IDS: NabSearchIds<'static> = NabSearchIds {
        imdb: Some("tt0000001"),
        tmdb: Some("11"),
        tvdb: Some("22"),
        tvrage: Some("33"),
        tvmaze: Some("44"),
        anidb: None,
    };

    #[test]
    fn parse_capabilities_reads_searching_block_and_categories() {
        let body = caps_document(
            r#"<searching>
    <search available="yes" supportedParams="q"/>
    <tv-search available="yes" supportedParams="Q, TVDBID,season ,ep,,tvdbid"/>
    <movie-search available="no" supportedParams="q,imdbid"/>
    <audio-search available="yes"></audio-search>
  </searching>"#,
        );
        let caps = parse_capabilities(body.as_bytes());

        assert_eq!(caps.categories.len(), 2);
        assert_eq!(caps.categories[0].id, 2000);
        assert_eq!(caps.categories[0].subcategories.len(), 1);
        assert_eq!(caps.categories[1].id, 5000);

        let searching = caps.searching.expect("searching block parsed");
        assert_eq!(searching.search, mode(true, &["q"]));
        assert_eq!(
            searching.tv_search,
            mode(true, &["q", "tvdbid", "season", "ep"]),
            "params are lower-cased, trimmed and deduped"
        );
        assert_eq!(
            searching.movie_search,
            mode(false, &["q", "imdbid"]),
            "available=no keeps the params but marks the mode unavailable"
        );
        assert_eq!(
            searching.audio_search,
            mode(true, &["q"]),
            "a listed mode without supportedParams defaults to q"
        );
        assert_eq!(
            searching.book_search,
            NewznabSearchMode::default(),
            "a mode the server never listed is unavailable"
        );
        assert!(!searching.book_search.supports("q"));
        assert!(!searching.movie_search.supports("imdbid"));
        assert!(searching.tv_search.supports("tvdbid"));
    }

    #[test]
    fn parse_capabilities_without_searching_block_is_unknown() {
        let body = caps_document("");
        let caps = parse_capabilities(body.as_bytes());
        assert_eq!(caps.categories.len(), 2);
        assert!(caps.searching.is_none());

        let empty = caps_document("<searching/>");
        let caps = parse_capabilities(empty.as_bytes());
        let searching = caps
            .searching
            .expect("an empty searching block still counts");
        assert_eq!(searching, NewznabSearchCaps::default());
    }

    #[test]
    fn plan_without_caps_keeps_permissive_request_shape() {
        let plan = plan_nab_search(None, "tvsearch", IDS, Some(2), Some(5));
        assert_eq!(plan.search_type, "tvsearch");
        assert_eq!(plan.ids, IDS);
        assert_eq!((plan.season, plan.episode), (Some(2), Some(5)));
        assert!(plan.supports_query);
        assert_eq!(plan.query_suffix, None);

        let movie = plan_nab_search(None, "movie", IDS, None, None);
        assert_eq!(
            movie.ids,
            NabSearchIds {
                imdb: Some("tt0000001"),
                tmdb: Some("11"),
                ..NabSearchIds::default()
            },
            "t=movie only ever carries the movie ids"
        );
    }

    #[test]
    fn plan_filters_ids_and_episode_params_to_the_advertised_set() {
        let caps = sample_caps();
        let plan = plan_nab_search(Some(&caps), "tvsearch", IDS, Some(2), Some(5));
        assert_eq!(plan.search_type, "tvsearch");
        assert_eq!(
            plan.ids,
            NabSearchIds {
                tvdb: Some("22"),
                ..NabSearchIds::default()
            }
        );
        assert_eq!((plan.season, plan.episode), (Some(2), Some(5)));
        assert!(plan.supports_query);
        assert_eq!(plan.query_suffix, None);

        let movie = plan_nab_search(Some(&caps), "movie", IDS, None, None);
        assert_eq!(movie.search_type, "movie");
        assert_eq!(
            movie.ids,
            NabSearchIds {
                imdb: Some("tt0000001"),
                ..NabSearchIds::default()
            }
        );
    }

    #[test]
    fn plan_folds_dropped_episode_context_into_the_text_query() {
        let caps = NewznabSearchCaps {
            tv_search: mode(true, &["q", "tvdbid"]),
            ..sample_caps()
        };
        let plan = plan_nab_search(Some(&caps), "tvsearch", IDS, Some(2), Some(5));
        assert_eq!((plan.season, plan.episode), (None, None));
        assert_eq!(plan.query_suffix.as_deref(), Some("S02E05"));
        assert_eq!(plan.text_query("Synthetic Show"), "Synthetic Show S02E05");

        let season_only = plan_nab_search(Some(&caps), "tvsearch", IDS, Some(2), None);
        assert_eq!(season_only.query_suffix.as_deref(), Some("S02"));

        let absolute = plan_nab_search(Some(&caps), "tvsearch", IDS, None, Some(7));
        assert_eq!(absolute.query_suffix.as_deref(), Some("07"));

        let no_context = plan_nab_search(Some(&caps), "tvsearch", IDS, None, None);
        assert_eq!(no_context.query_suffix, None);
        assert_eq!(no_context.text_query("Synthetic Show"), "Synthetic Show");
    }

    #[test]
    fn plan_downgrades_to_generic_search_when_the_mode_is_unavailable() {
        let caps = NewznabSearchCaps {
            movie_search: mode(false, &["q", "imdbid"]),
            ..sample_caps()
        };
        let plan = plan_nab_search(Some(&caps), "movie", IDS, None, None);
        assert_eq!(plan.search_type, "search");
        assert_eq!(plan.ids, NabSearchIds::default(), "t=search only lists q");
        assert!(plan.supports_query);

        let generic_with_ids = NewznabSearchCaps {
            search: mode(true, &["q", "imdbid"]),
            tv_search: NewznabSearchMode::default(),
            ..sample_caps()
        };
        let plan = plan_nab_search(Some(&generic_with_ids), "tvsearch", IDS, Some(1), Some(2));
        assert_eq!(plan.search_type, "search");
        assert_eq!(
            plan.ids,
            NabSearchIds {
                imdb: Some("tt0000001"),
                ..NabSearchIds::default()
            },
            "the fallback mode's own supportedParams decide the ids"
        );
        assert_eq!(plan.query_suffix.as_deref(), Some("S01E02"));
    }

    #[test]
    fn plan_downgrades_when_the_mode_accepts_neither_q_nor_a_held_id() {
        let caps = NewznabSearchCaps {
            tv_search: mode(true, &["rid", "season", "ep"]),
            ..sample_caps()
        };
        let only_tvdb = NabSearchIds {
            tvdb: Some("22"),
            ..NabSearchIds::default()
        };
        let plan = plan_nab_search(Some(&caps), "tvsearch", only_tvdb, Some(1), Some(2));
        assert_eq!(plan.search_type, "search");
        assert!(plan.supports_query);
        assert_eq!(plan.ids, NabSearchIds::default());
        assert_eq!(plan.query_suffix.as_deref(), Some("S01E02"));

        let held_rid = NabSearchIds {
            tvrage: Some("33"),
            ..NabSearchIds::default()
        };
        let plan = plan_nab_search(Some(&caps), "tvsearch", held_rid, Some(1), Some(2));
        assert_eq!(plan.search_type, "tvsearch");
        assert_eq!(plan.ids, held_rid);
        assert!(!plan.supports_query, "an id-only mode skips the text tier");
        assert_eq!((plan.season, plan.episode), (Some(1), Some(2)));
    }

    #[test]
    fn an_anidb_id_is_sent_only_alone_and_only_where_caps_list_it() {
        let listed = NewznabSearchCaps {
            tv_search: mode(true, &["q", "tvdbid", "anidbid", "season", "ep"]),
            ..sample_caps()
        };
        let anidb_only = NabSearchIds::default().or_anidb(Some("55"));
        assert_eq!(anidb_only.anidb, Some("55"));
        assert_eq!(IDS.or_anidb(Some("55")), IDS, "any other id wins");

        let plan = plan_nab_search(Some(&listed), "tvsearch", anidb_only, Some(1), Some(2));
        assert_eq!(plan.ids, anidb_only);
        assert_eq!((plan.season, plan.episode), (Some(1), Some(2)));

        let unlisted = sample_caps();
        let plan = plan_nab_search(Some(&unlisted), "tvsearch", anidb_only, Some(1), Some(2));
        assert_eq!(plan.ids, NabSearchIds::default());
        let plan = plan_nab_search(None, "tvsearch", anidb_only, Some(1), Some(2));
        assert_eq!(
            plan.ids,
            NabSearchIds::default(),
            "unknown caps list nothing"
        );
    }

    #[test]
    fn plan_falls_back_to_text_only_when_caps_advertise_nothing_usable() {
        let caps = NewznabSearchCaps {
            search: mode(false, &["q"]),
            tv_search: mode(true, &["rid"]),
            ..NewznabSearchCaps::default()
        };
        let only_tvdb = NabSearchIds {
            tvdb: Some("22"),
            ..NabSearchIds::default()
        };
        let plan = plan_nab_search(Some(&caps), "tvsearch", only_tvdb, Some(3), Some(4));
        assert_eq!(plan.search_type, "tvsearch");
        assert_eq!(plan.ids, NabSearchIds::default());
        assert!(plan.supports_query);
        assert_eq!((plan.season, plan.episode), (None, None));
        assert_eq!(plan.query_suffix.as_deref(), Some("S03E04"));

        let nothing = NewznabSearchCaps::default();
        let plan = plan_nab_search(Some(&nothing), "movie", IDS, None, None);
        assert_eq!(plan.search_type, "search");
        assert!(plan.supports_query);
        assert_eq!(plan.ids, NabSearchIds::default());
    }

    #[test]
    fn rss_search_types_respect_caps() {
        let request = SearchRequest {
            categories: vec!["2000".to_string(), "5000".to_string()],
            ..SearchRequest::default()
        };
        assert_eq!(
            rss_search_types(&request, None, None),
            vec!["movie", "tvsearch"]
        );

        let caps = NewznabSearchCaps {
            movie_search: mode(false, &["q"]),
            ..sample_caps()
        };
        assert_eq!(
            rss_search_types(&request, None, Some(&caps)),
            vec!["search", "tvsearch"]
        );

        let none_listed = NewznabSearchCaps::default();
        assert_eq!(
            rss_search_types(&request, None, Some(&none_listed)),
            vec!["search"],
            "both modes collapse into one generic feed"
        );
    }

    fn rate_limited_structured_error(retry_after_seconds: Option<i64>) -> Error {
        let builder = plugin_error(PluginErrorCode::RateLimited, "indexer rate limited")
            .debug("HTTP 429 after 1 attempt(s)")
            .details(PluginErrorDetails::IndexerSearch(
                IndexerSearchPluginError::Deferred {
                    reason: IndexerSearchIncompleteReason::RateLimited,
                    retry_after_seconds,
                },
            ));
        match retry_after_seconds {
            Some(seconds) => builder.retry_after_seconds(seconds),
            None => builder,
        }
        .into_error()
    }

    fn indexer_search_details(error: &Error) -> IndexerSearchPluginError {
        let structured = error.as_plugin_error().expect("structured plugin error");
        match structured.details.clone() {
            Some(PluginErrorDetails::IndexerSearch(details)) => details,
            other => panic!("expected indexer-search details, got {other:?}"),
        }
    }

    /// An RSS run that already completed one branch must report the rate limit
    /// as a partial run, not as a failed one: the host counts a failed run per
    /// run that reached nothing, so keeping the completed page is what makes a
    /// rate-limited feed cost exactly one failed run instead of two.
    #[test]
    fn a_rate_limited_rss_branch_after_a_completed_page_is_partial_not_failed() {
        let response = newznab_search_response(vec![make_result()], &ApiLimits::default());
        let folded = rss_branch_structured_error(
            rate_limited_structured_error(Some(360)).into_plugin_error(),
            response,
            true,
        );

        match indexer_search_details(&folded) {
            IndexerSearchPluginError::PartialResults {
                response,
                reason,
                retry_after_seconds,
            } => {
                assert_eq!(
                    response.results.len(),
                    1,
                    "the completed branch's page must survive the aborted run"
                );
                assert_eq!(reason, IndexerSearchIncompleteReason::RateLimited);
                assert_eq!(
                    retry_after_seconds,
                    Some(360),
                    "the provider's retry delay must still reach the host"
                );
            }
            other => panic!("expected partial results, got {other:?}"),
        }
    }

    /// A run that reached nothing keeps its own structured error, and stays the
    /// one failed run the host records.
    #[test]
    fn a_rate_limited_rss_branch_before_any_page_stays_a_failed_run() {
        let response = newznab_search_response(vec![], &ApiLimits::default());
        let folded = rss_branch_structured_error(
            rate_limited_structured_error(Some(360)).into_plugin_error(),
            response,
            false,
        );

        assert!(
            matches!(
                indexer_search_details(&folded),
                IndexerSearchPluginError::Deferred {
                    reason: IndexerSearchIncompleteReason::RateLimited,
                    ..
                }
            ),
            "a run with no completed page must stay deferred"
        );
    }

    #[test]
    fn cached_search_caps_honours_endpoint_and_expiry() {
        let behavior = NewznabHttpBehavior::default();
        let endpoint = "https://nab.example.invalid/api";
        let key = search_caps_state_key(&behavior, endpoint);
        assert!(key.starts_with("newznab:newznab:search-caps:"));
        assert_ne!(
            key,
            search_caps_state_key(&behavior, "https://other.example.invalid/api")
        );

        let record = StoredSearchCaps {
            endpoint: endpoint.to_string(),
            fetched_at: 1_000,
            expires_at: 1_000 + SEARCH_CAPS_TTL_SECS,
            searching: Some(sample_caps()),
        };
        let raw = serde_json::to_vec(&record).unwrap();

        assert_eq!(
            cached_search_caps(Some(&raw), endpoint, 2_000),
            Some(Some(sample_caps()))
        );
        assert_eq!(
            cached_search_caps(Some(&raw), endpoint, 1_000 + SEARCH_CAPS_TTL_SECS),
            None,
            "expired records are refetched"
        );
        assert_eq!(
            cached_search_caps(Some(&raw), "https://other.example.invalid/api", 2_000),
            None,
            "a record for another endpoint never applies"
        );
        assert_eq!(
            cached_search_caps(Some(&raw), endpoint, 500),
            None,
            "a record from the future is distrusted"
        );
        assert_eq!(cached_search_caps(None, endpoint, 2_000), None);
        assert_eq!(cached_search_caps(Some(b"not json"), endpoint, 2_000), None);

        let failed = StoredSearchCaps {
            endpoint: endpoint.to_string(),
            fetched_at: 1_000,
            expires_at: 1_000 + SEARCH_CAPS_RETRY_SECS,
            searching: None,
        };
        let raw = serde_json::to_vec(&failed).unwrap();
        assert_eq!(
            cached_search_caps(Some(&raw), endpoint, 1_500),
            Some(None),
            "a remembered failure keeps the permissive shape until it expires"
        );
    }

    #[test]
    fn publish_times_parse_from_rfc3339_and_rfc2822() {
        let noon = 1_704_110_400;
        assert_eq!(
            parse_publish_epoch_seconds("2024-01-01T12:00:00Z"),
            Some(noon)
        );
        assert_eq!(
            parse_publish_epoch_seconds("2024-01-01T13:30:00.250+01:30"),
            Some(noon)
        );
        assert_eq!(
            parse_publish_epoch_seconds("Mon, 01 Jan 2024 12:00:00 +0000"),
            Some(noon)
        );
        assert_eq!(
            parse_publish_epoch_seconds("Mon, 01 Jan 2024 07:00:00 -0500"),
            Some(noon)
        );
        assert_eq!(
            parse_publish_epoch_seconds("1 Jan 2024 12:00 GMT"),
            Some(noon)
        );
        assert_eq!(
            parse_publish_epoch_seconds("Thu, 29 Feb 2024 00:00:00 EST"),
            Some(1_709_182_800)
        );
        assert_eq!(
            parse_publish_epoch_seconds("Fri, 30 Feb 2024 00:00:00 +0000"),
            None
        );
        assert_eq!(parse_publish_epoch_seconds("not a date"), None);
        assert_eq!(parse_publish_epoch_seconds(""), None);
    }

    /// RSS catch-up paging driven end to end against a scripted host: every
    /// request goes through the real search path, and the host answers from
    /// per-test feed pages keyed by search type and offset.
    mod rss_catch_up {
        use super::*;
        use std::cell::RefCell;
        use std::future::Future;
        use std::task::{Context, Poll, Waker};

        const PAGE_SIZE: usize = 3;
        /// 2024-01-01T12:00:00Z. Release `n` of a feed is published `n` minutes
        /// before this, so offsets walk back in time.
        const NEWEST_PUBLISHED_AT: u64 = 1_704_110_400;
        /// Older than every release a test serves, so only an identity match
        /// can stop paging.
        const DISTANT_PAST: &str = "2023-06-01T00:00:00Z";
        /// Monotonic time the scripted host reports before any feed request.
        const RUN_STARTED_AT_MS: u64 = 1_000_000;

        #[derive(Default)]
        struct Script {
            active: bool,
            /// Monotonic time each served feed request takes.
            ms_per_request: u64,
            /// Operation deadline as time after the run starts; `None` never
            /// expires.
            deadline_after_ms: Option<u64>,
            pages: HashMap<(String, usize), String>,
            /// Pages the indexer answers with HTTP 500 instead of a feed.
            failing: HashSet<(String, usize)>,
            requests: Vec<(String, Option<usize>)>,
            /// Every requested URL, capability probes included, in order.
            urls: Vec<String>,
            /// The wall clock the scripted host reports, in Unix milliseconds.
            wall_now_ms: u64,
        }

        thread_local! {
            static SCRIPT: RefCell<Script> = RefCell::new(Script::default());
        }

        /// Answers only on a thread that loaded a script; any other thread
        /// sees the same inert host as a test with nothing installed.
        struct ScriptedHost;

        fn active() -> bool {
            SCRIPT.with(|script| script.borrow().active)
        }

        impl NabContext for ScriptedHost {
            async fn http(
                &self,
                request: PluginHttpRequest,
            ) -> Result<PluginHttpResponse, TransportError> {
                if !active() {
                    return Err(TransportError::Transport);
                }
                let url = Url::parse(&request.url).map_err(|_| TransportError::InvalidRequest)?;
                SCRIPT.with(|script| script.borrow_mut().urls.push(request.url.clone()));
                let param = |name: &str| {
                    url.query_pairs()
                        .find(|(key, _)| key == name)
                        .map(|(_, value)| value.into_owned())
                };
                let search_type = param("t").unwrap_or_default();
                if search_type == "caps" {
                    return Ok(PluginHttpResponse {
                        status: 404,
                        headers: BTreeMap::new(),
                        body: Vec::new(),
                    });
                }
                let offset = param("offset").map(|value| value.parse::<usize>().unwrap());
                let (status, body) = SCRIPT.with(|script| {
                    let mut script = script.borrow_mut();
                    script.requests.push((search_type.clone(), offset));
                    let key = (search_type, offset.unwrap_or(0));
                    if script.failing.contains(&key) {
                        return (500, String::new());
                    }
                    let body = script.pages.get(&key).cloned().unwrap_or_else(|| feed(&[]));
                    (200, body)
                });
                Ok(PluginHttpResponse {
                    status,
                    headers: BTreeMap::new(),
                    body: body.into_bytes(),
                })
            }

            async fn sleep(&self, _duration_ms: u64) {}

            fn monotonic_now_ms(&self) -> u64 {
                SCRIPT.with(|script| {
                    let script = script.borrow();
                    if script.active {
                        RUN_STARTED_AT_MS + script.requests.len() as u64 * script.ms_per_request
                    } else {
                        0
                    }
                })
            }

            fn operation_deadline_monotonic_ms(&self) -> u64 {
                SCRIPT.with(|script| {
                    let script = script.borrow();
                    match (script.active, script.deadline_after_ms) {
                        (false, _) => 0,
                        (true, Some(after_ms)) => RUN_STARTED_AT_MS + after_ms,
                        (true, None) => u64::MAX,
                    }
                })
            }

            fn wall_now_ms(&self) -> u64 {
                SCRIPT.with(|script| {
                    let script = script.borrow();
                    if script.active { script.wall_now_ms } else { 0 }
                })
            }

            fn config_get(&self, _key: &str) -> Option<String> {
                None
            }

            fn provider_profile(
                &self,
            ) -> Result<Option<&PluginNewznabProfile>, InvalidProviderProfile> {
                Ok(None)
            }

            fn state_get(&self, _key: &str) -> Option<Vec<u8>> {
                None
            }

            fn state_cas(
                &self,
                _key: &str,
                _expected: Option<&[u8]>,
                _replacement: Option<&[u8]>,
            ) -> bool {
                active()
            }

            fn log(&self, _level: LogLevel, _message: &str) {}
        }

        fn install_script() {
            SCRIPT.with(|script| {
                *script.borrow_mut() = Script {
                    active: true,
                    ..Script::default()
                }
            });
        }

        fn requests() -> Vec<(String, Option<usize>)> {
            SCRIPT.with(|script| script.borrow().requests.clone())
        }

        /// Serve `pages` full pages of `search_type`, releases numbered from 0
        /// at offset 0.
        fn serve_full_pages(search_type: &str, pages: usize) {
            for page in 0..pages {
                let releases: Vec<usize> = (page * PAGE_SIZE..(page + 1) * PAGE_SIZE).collect();
                serve_page(search_type, page * PAGE_SIZE, &releases);
            }
        }

        fn serve_page(search_type: &str, offset: usize, releases: &[usize]) {
            let body = feed(
                &releases
                    .iter()
                    .map(|release| (guid(search_type, *release), *release))
                    .collect::<Vec<_>>(),
            );
            SCRIPT.with(|script| {
                script
                    .borrow_mut()
                    .pages
                    .insert((search_type.to_string(), offset), body)
            });
        }

        /// Serve a page like [`serve_page`], except that `untitled` has no
        /// title: the parser counts the item but keeps no result for it.
        fn serve_page_with_untitled(
            search_type: &str,
            offset: usize,
            releases: &[usize],
            untitled: usize,
        ) {
            let body = feed(
                &releases
                    .iter()
                    .map(|release| (guid(search_type, *release), *release))
                    .collect::<Vec<_>>(),
            )
            .replace(
                &format!("<title>Sample.Feed.Release.{untitled}</title>"),
                "",
            );
            SCRIPT.with(|script| {
                script
                    .borrow_mut()
                    .pages
                    .insert((search_type.to_string(), offset), body)
            });
        }

        fn guid(search_type: &str, release: usize) -> String {
            format!("guid-{search_type}-{release}")
        }

        fn feed(items: &[(String, usize)]) -> String {
            let mut body = String::from(
                "<?xml version=\"1.0\"?>\n<rss xmlns:newznab=\"http://www.newznab.com/DTD/2010/feeds/attributes/\">\n<channel>\n",
            );
            for (guid, release) in items {
                let published =
                    UNIX_EPOCH + Duration::from_secs(NEWEST_PUBLISHED_AT - 60 * *release as u64);
                body.push_str(&format!(
                    "<item><title>Sample.Feed.Release.{release}</title><guid>{guid}</guid>\
                     <link>https://nab.example.invalid/details/{guid}</link>\
                     <pubDate>{}</pubDate>\
                     <enclosure url=\"https://nab.example.invalid/getnzb/{guid}\" length=\"1000\" type=\"application/x-nzb\"/>\
                     </item>\n",
                    httpdate::fmt_http_date(published)
                ));
            }
            body.push_str("</channel>\n</rss>\n");
            body
        }

        fn config(max_search_pages: usize) -> NewznabConfig {
            NewznabConfig {
                base_url: "https://nab.example.invalid".to_string(),
                api_key: String::new(),
                api_path: "/api".to_string(),
                additional_params: String::new(),
                page_size: PAGE_SIZE,
                http_behavior: NewznabHttpBehavior {
                    max_search_pages,
                    ..NewznabHttpBehavior::default()
                },
            }
        }

        fn rss_request(categories: &[&str], catch_up: Option<PluginRssCatchUp>) -> SearchRequest {
            SearchRequest {
                categories: categories
                    .iter()
                    .map(|category| category.to_string())
                    .collect(),
                rss_catch_up: catch_up,
                ..SearchRequest::default()
            }
        }

        fn marker(published_at: &str, identity: Option<String>) -> PluginRssCatchUp {
            PluginRssCatchUp {
                last_seen_published_at: published_at.to_string(),
                last_seen_identity: identity,
            }
        }

        fn run(config: &NewznabConfig, request: &SearchRequest) -> Result<SearchResponse, Error> {
            let future = execute_full_search(&ScriptedHost, config, request, extract_base_metadata);
            let mut future = std::pin::pin!(future);
            let mut context = Context::from_waker(Waker::noop());
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => output,
                Poll::Pending => panic!("the scripted host never suspends"),
            }
        }

        fn guids(results: &[SearchResult]) -> Vec<String> {
            results
                .iter()
                .map(|result| result.guid.clone().unwrap_or_default())
                .collect()
        }

        fn tv_offsets(offsets: &[usize]) -> Vec<(String, Option<usize>)> {
            offsets
                .iter()
                .map(|offset| ("tvsearch".to_string(), Some(*offset)))
                .collect()
        }

        #[test]
        fn caught_up_within_the_first_page_reads_one_page() {
            install_script();
            serve_full_pages("tvsearch", 4);
            let request = rss_request(
                &["5000"],
                Some(marker("2024-01-01T11:59:00Z", Some(guid("tvsearch", 1)))),
            );

            let response = run(&config(10), &request).expect("caught-up run completes");

            assert_eq!(requests(), tv_offsets(&[0]));
            assert_eq!(response.results.len(), PAGE_SIZE);
        }

        #[test]
        fn marker_found_on_the_third_page_stops_there() {
            install_script();
            serve_full_pages("tvsearch", 6);
            let request = rss_request(
                &["5000"],
                Some(marker(DISTANT_PAST, Some(guid("tvsearch", 7)))),
            );

            let response = run(&config(10), &request).expect("caught-up run completes");

            assert_eq!(
                requests(),
                tv_offsets(&[0, PAGE_SIZE, 2 * PAGE_SIZE]),
                "pages are requested at offsets 0, page_size, 2 * page_size"
            );
            assert_eq!(response.results.len(), 3 * PAGE_SIZE);
            assert_eq!(response.results[0].guid.as_deref(), Some("guid-tvsearch-0"));
            assert_eq!(response.results[8].guid.as_deref(), Some("guid-tvsearch-8"));
        }

        #[test]
        fn marker_reached_by_publish_time_alone() {
            install_script();
            serve_full_pages("tvsearch", 6);
            // Between release 9 (11:51) and release 10 (11:50): the page at
            // offset 12 is the first whose every release predates it.
            let request = rss_request(&["5000"], Some(marker("2024-01-01T11:50:30Z", None)));

            let response = run(&config(10), &request).expect("caught-up run completes");

            assert_eq!(
                requests(),
                tv_offsets(&[0, PAGE_SIZE, 2 * PAGE_SIZE, 3 * PAGE_SIZE, 4 * PAGE_SIZE])
            );
            assert_eq!(response.results.len(), 5 * PAGE_SIZE);
        }

        #[test]
        fn a_late_listed_old_post_does_not_end_catch_up() {
            install_script();
            serve_full_pages("tvsearch", 6);
            // Release 900 was posted long before the marker but listed just
            // now, so it sits on the newest page among new releases.
            serve_page("tvsearch", 0, &[0, 900, 1]);
            let request = rss_request(
                &["5000"],
                Some(marker("2024-01-01T11:50:30Z", Some(guid("tvsearch", 7)))),
            );

            let response = run(&config(10), &request).expect("caught-up run completes");

            assert_eq!(requests(), tv_offsets(&[0, PAGE_SIZE, 2 * PAGE_SIZE]));
            assert!(guids(&response.results).contains(&guid("tvsearch", 5)));
        }

        #[test]
        fn a_short_page_ends_catch_up_without_the_marker() {
            install_script();
            serve_full_pages("tvsearch", 1);
            serve_page("tvsearch", PAGE_SIZE, &[3]);
            let request = rss_request(
                &["5000"],
                Some(marker(DISTANT_PAST, Some("guid-never-served".to_string()))),
            );

            let response = run(&config(10), &request).expect("a short page completes the run");

            assert_eq!(requests(), tv_offsets(&[0, PAGE_SIZE]));
            assert_eq!(response.results.len(), PAGE_SIZE + 1);
        }

        const HOUR_MS: u64 = 60 * 60 * 1_000;

        fn set_wall_clock(now_ms: u64) {
            SCRIPT.with(|script| script.borrow_mut().wall_now_ms = now_ms);
        }

        fn limited_request(limit: usize, catch_up: PluginRssCatchUp) -> SearchRequest {
            SearchRequest {
                limit,
                ..rss_request(&["5000"], Some(catch_up))
            }
        }

        fn never_served_marker() -> PluginRssCatchUp {
            marker(DISTANT_PAST, Some("guid-never-served".to_string()))
        }

        fn assert_page_ceiling(error: &Error, expected_results: usize) {
            match indexer_search_details(error) {
                IndexerSearchPluginError::PartialResults {
                    response, reason, ..
                } => {
                    assert_eq!(reason, IndexerSearchIncompleteReason::PageCeilingReached);
                    assert_eq!(response.results.len(), expected_results);
                }
                other => panic!("expected partial results, got {other:?}"),
            }
        }

        #[test]
        fn the_limit_on_day_old_releases_stops_catch_up_and_reports_the_gap() {
            install_script();
            serve_full_pages("tvsearch", 6);
            set_wall_clock(NEWEST_PUBLISHED_AT * 1_000 + 48 * HOUR_MS);
            let request = limited_request(PAGE_SIZE + PAGE_SIZE / 2, never_served_marker());

            let error = run(&config(10), &request).expect_err("the limit ends the walk early");

            assert_eq!(requests(), tv_offsets(&[0, PAGE_SIZE]));
            assert_page_ceiling(&error, 2 * PAGE_SIZE);
        }

        #[test]
        fn the_limit_on_recent_releases_keeps_paging() {
            install_script();
            serve_full_pages("tvsearch", 3);
            serve_page("tvsearch", 3 * PAGE_SIZE, &[3 * PAGE_SIZE]);
            set_wall_clock(NEWEST_PUBLISHED_AT * 1_000 + HOUR_MS);
            let request = limited_request(PAGE_SIZE + PAGE_SIZE / 2, never_served_marker());

            let response = run(&config(10), &request).expect("a short page completes the run");

            assert_eq!(
                requests(),
                tv_offsets(&[0, PAGE_SIZE, 2 * PAGE_SIZE, 3 * PAGE_SIZE])
            );
            assert_eq!(response.results.len(), 3 * PAGE_SIZE + 1);
        }

        #[test]
        fn no_limit_pages_to_the_marker() {
            install_script();
            serve_full_pages("tvsearch", 6);
            set_wall_clock(NEWEST_PUBLISHED_AT * 1_000 + 48 * HOUR_MS);
            let request = limited_request(0, marker(DISTANT_PAST, Some(guid("tvsearch", 7))));

            let response = run(&config(10), &request).expect("caught-up run completes");

            assert_eq!(requests(), tv_offsets(&[0, PAGE_SIZE, 2 * PAGE_SIZE]));
            assert_eq!(response.results.len(), 3 * PAGE_SIZE);
        }

        #[test]
        fn a_limit_above_the_feed_ends_on_the_short_page_without_a_gap() {
            install_script();
            serve_full_pages("tvsearch", 2);
            serve_page("tvsearch", 2 * PAGE_SIZE, &[2 * PAGE_SIZE]);
            set_wall_clock(NEWEST_PUBLISHED_AT * 1_000 + 48 * HOUR_MS);
            let request = limited_request(100 * PAGE_SIZE, never_served_marker());

            let response = run(&config(10), &request).expect("a short page completes the run");

            assert_eq!(requests(), tv_offsets(&[0, PAGE_SIZE, 2 * PAGE_SIZE]));
            assert_eq!(response.results.len(), 2 * PAGE_SIZE + 1);
        }

        #[test]
        fn the_limit_counts_results_across_search_types() {
            install_script();
            serve_full_pages("movie", 6);
            serve_full_pages("tvsearch", 6);
            set_wall_clock(NEWEST_PUBLISHED_AT * 1_000 + 48 * HOUR_MS);
            let request = SearchRequest {
                limit: PAGE_SIZE + PAGE_SIZE / 2,
                ..rss_request(&["2000", "5000"], Some(never_served_marker()))
            };

            let error = run(&config(10), &request).expect_err("the limit ends both walks");

            assert_eq!(
                requests(),
                vec![
                    ("movie".to_string(), Some(0)),
                    ("movie".to_string(), Some(PAGE_SIZE)),
                    ("tvsearch".to_string(), Some(0)),
                ],
                "each feed keeps its newest page; the shared limit stops further pages"
            );
            assert_page_ceiling(&error, 3 * PAGE_SIZE);
        }

        #[test]
        fn ceiling_without_marker_is_incomplete_and_keeps_every_search_type() {
            install_script();
            serve_full_pages("movie", 6);
            serve_full_pages("tvsearch", 6);
            // The movie feed never reaches the marker; the TV feed names it
            // on its first page.
            let request = rss_request(
                &["2000", "5000"],
                Some(marker(DISTANT_PAST, Some(guid("tvsearch", 0)))),
            );

            let error = run(&config(3), &request).expect_err("ceiling hit before the marker");

            assert_eq!(
                requests(),
                vec![
                    ("movie".to_string(), Some(0)),
                    ("movie".to_string(), Some(PAGE_SIZE)),
                    ("movie".to_string(), Some(2 * PAGE_SIZE)),
                    ("tvsearch".to_string(), Some(0)),
                ],
                "the ceiling stops the movie feed and the TV feed still runs"
            );
            match indexer_search_details(&error) {
                IndexerSearchPluginError::PartialResults {
                    response, reason, ..
                } => {
                    assert_eq!(reason, IndexerSearchIncompleteReason::PageCeilingReached);
                    let guids = guids(&response.results);
                    assert_eq!(guids.len(), 4 * PAGE_SIZE);
                    assert!(guids.contains(&guid("movie", 8)));
                    assert!(guids.contains(&guid("tvsearch", 2)));
                }
                other => panic!("expected partial results, got {other:?}"),
            }
        }

        /// Each feed request takes `ms_per_request`, and the operation expires
        /// `deadline_after_ms` after the run starts.
        fn set_clock(ms_per_request: u64, deadline_after_ms: u64) {
            SCRIPT.with(|script| {
                let mut script = script.borrow_mut();
                script.ms_per_request = ms_per_request;
                script.deadline_after_ms = Some(deadline_after_ms);
            });
        }

        #[test]
        fn a_deadline_close_to_expiry_returns_the_pages_already_read() {
            install_script();
            serve_full_pages("movie", 6);
            serve_full_pages("tvsearch", 6);
            // Two requests leave 30 s, enough for a third; three leave 15 s,
            // less than the reserve.
            set_clock(15_000, 60_000);
            let request = rss_request(
                &["2000", "5000"],
                Some(marker(DISTANT_PAST, Some("guid-never-served".to_string()))),
            );

            let error = run(&config(10), &request).expect_err("deadline nears before the marker");

            assert_eq!(
                requests(),
                vec![
                    ("movie".to_string(), Some(0)),
                    ("movie".to_string(), Some(PAGE_SIZE)),
                    ("movie".to_string(), Some(2 * PAGE_SIZE)),
                ],
                "no page is started inside the reserve, in either feed"
            );
            match indexer_search_details(&error) {
                IndexerSearchPluginError::PartialResults {
                    response, reason, ..
                } => {
                    assert_eq!(reason, IndexerSearchIncompleteReason::PageCeilingReached);
                    assert_eq!(response.results.len(), 3 * PAGE_SIZE);
                }
                other => panic!("expected partial results, got {other:?}"),
            }
        }

        #[test]
        fn a_short_deadline_still_reads_the_first_page() {
            install_script();
            serve_full_pages("tvsearch", 1);
            serve_page("tvsearch", PAGE_SIZE, &[]);
            set_clock(1_000, 5_000);
            let request = rss_request(
                &["5000"],
                Some(marker("2024-01-01T11:59:00Z", Some(guid("tvsearch", 1)))),
            );

            let response = run(&config(10), &request).expect("the first page reaches the marker");

            assert_eq!(requests(), tv_offsets(&[0]));
            assert_eq!(response.results.len(), PAGE_SIZE);
        }

        #[test]
        fn no_marker_reads_one_page_and_a_full_page_is_not_an_error() {
            install_script();
            serve_full_pages("tvsearch", 4);
            let request = rss_request(&["5000"], None);

            let response = run(&config(10), &request).expect("a full newest page is complete");

            assert_eq!(
                requests(),
                vec![("tvsearch".to_string(), None)],
                "without a marker the request carries no offset, as before"
            );
            assert_eq!(response.results.len(), PAGE_SIZE);
        }

        #[test]
        fn both_search_types_run_when_the_first_page_is_full() {
            install_script();
            serve_full_pages("movie", 2);
            serve_full_pages("tvsearch", 2);
            let request = rss_request(&["2000", "5000"], None);

            let response = run(&config(10), &request).expect("both feeds complete");

            assert_eq!(
                requests(),
                vec![("movie".to_string(), None), ("tvsearch".to_string(), None)]
            );
            assert_eq!(response.results.len(), 2 * PAGE_SIZE);
        }

        #[test]
        fn releases_repeated_across_pages_and_search_types_are_returned_once() {
            install_script();
            // Both feeds serve the same releases, and the second TV page
            // repeats the last release of the first after a new upload
            // shifted the feed.
            for search_type in ["movie", "tvsearch"] {
                SCRIPT.with(|script| {
                    let mut script = script.borrow_mut();
                    script.pages.insert(
                        (search_type.to_string(), 0),
                        feed(&[
                            ("guid-shared-0".to_string(), 0),
                            ("guid-shared-1".to_string(), 1),
                            ("guid-shared-2".to_string(), 2),
                        ]),
                    );
                    script.pages.insert(
                        (search_type.to_string(), PAGE_SIZE),
                        feed(&[
                            ("guid-shared-2".to_string(), 2),
                            ("guid-shared-3".to_string(), 3),
                        ]),
                    );
                });
            }
            let request = rss_request(
                &["2000", "5000"],
                Some(marker(DISTANT_PAST, Some("guid-never-served".to_string()))),
            );

            let response = run(&config(10), &request).expect("short pages complete the run");

            assert_eq!(requests().len(), 4);
            assert_eq!(
                guids(&response.results),
                vec![
                    "guid-shared-0",
                    "guid-shared-1",
                    "guid-shared-2",
                    "guid-shared-3"
                ]
            );
        }

        /// Searches driven end to end through the same scripted host,
        /// asserting on the exact requests the indexer receives.
        mod search_requests {
            use super::*;

            fn text_request(
                query: &str,
                origin: PluginSearchOrigin,
                categories: &[&str],
                limit: usize,
            ) -> SearchRequest {
                SearchRequest {
                    query: query.to_string(),
                    categories: categories
                        .iter()
                        .map(|category| category.to_string())
                        .collect(),
                    limit,
                    context: Some(scryer_plugin_sdk::PluginSearchContext {
                        query_kind: PluginSearchQueryKind::Text,
                        search_origin: origin,
                        ..scryer_plugin_sdk::PluginSearchContext::default()
                    }),
                    ..SearchRequest::default()
                }
            }

            /// The query parameters of every search request, capability
            /// probes left out.
            fn sent() -> Vec<BTreeMap<String, String>> {
                SCRIPT.with(|script| {
                    script
                        .borrow()
                        .urls
                        .iter()
                        .map(|url| {
                            Url::parse(url)
                                .unwrap()
                                .query_pairs()
                                .into_owned()
                                .collect::<BTreeMap<_, _>>()
                        })
                        .filter(|params| params.get("t").map(String::as_str) != Some("caps"))
                        .collect()
                })
            }

            fn one_short_page(search_type: &str) {
                serve_page(search_type, 0, &[0]);
            }

            #[test]
            fn typed_text_is_sent_verbatim_in_a_single_search_request() {
                for query in [
                    "Sample Film 2021",
                    "Sample Show S01E05 1080p",
                    "Sample.Release.Name.2021.1080p",
                    "sampleos 24.04",
                    "4815",
                ] {
                    install_script();
                    one_short_page("search");

                    let response = run(
                        &config(10),
                        &text_request(query, PluginSearchOrigin::Interactive, &[], 1000),
                    )
                    .expect("raw search completes");

                    let sent = sent();
                    assert_eq!(sent.len(), 1, "{query}: {sent:?}");
                    let params = &sent[0];
                    assert_eq!(params.get("t").map(String::as_str), Some("search"));
                    assert_eq!(params.get("q").map(String::as_str), Some(query));
                    assert_eq!(params.get("offset").map(String::as_str), Some("0"));
                    for absent in ["cat", "season", "ep", "imdbid", "tvdbid"] {
                        assert!(!params.contains_key(absent), "{query}: {params:?}");
                    }
                    assert_eq!(response.results.len(), 1);
                }
            }

            /// An automatic episode search with a TVDB id, answered with
            /// `body` whatever is asked: the outcome, and the mode, id and
            /// text of every search request sent.
            fn episode_search_answered(
                body: &str,
            ) -> (Result<SearchResponse, Error>, Vec<[Option<String>; 3]>) {
                install_script();
                SCRIPT.with(|script| {
                    script
                        .borrow_mut()
                        .pages
                        .insert(("tvsearch".to_string(), 0), body.to_string())
                });
                let request = SearchRequest {
                    ids: HashMap::from([("tvdb_id".to_string(), "990001".to_string())]),
                    facet: Some("series".to_string()),
                    season: Some(1),
                    episode: Some(5),
                    ..text_request("Sample Show", PluginSearchOrigin::Automatic, &[], 0)
                };
                let outcome = run(&config(10), &request);
                let requests = sent()
                    .into_iter()
                    .map(|params| ["t", "tvdbid", "q"].map(|key| params.get(key).cloned()))
                    .collect();
                (outcome, requests)
            }

            fn by_id() -> [Option<String>; 3] {
                [Some("tvsearch".into()), Some("990001".into()), None]
            }

            fn by_name() -> [Option<String>; 3] {
                [Some("tvsearch".into()), None, Some("Sample Show".into())]
            }

            #[test]
            fn a_channel_without_items_falls_back_to_the_name_whatever_its_form() {
                for (body, kind) in [
                    (r#"{"channel":{}}"#, None),
                    (
                        r#"{"channel":null}"#,
                        Some(IndexerSearchInvalidResponseKind::InvalidRoot),
                    ),
                    (
                        r#"{"channel":[]}"#,
                        Some(IndexerSearchInvalidResponseKind::MalformedBody),
                    ),
                    (
                        r#"{"channel":[{"item":[]}]}"#,
                        Some(IndexerSearchInvalidResponseKind::MalformedBody),
                    ),
                    (
                        r#"{"channel":""}"#,
                        Some(IndexerSearchInvalidResponseKind::MalformedBody),
                    ),
                    (
                        r#"{"channel":0}"#,
                        Some(IndexerSearchInvalidResponseKind::MalformedBody),
                    ),
                ] {
                    let (outcome, requests) = episode_search_answered(body);
                    assert_eq!(requests, [by_id(), by_name()], "{body}");
                    assert_eq!(invalid_kind(outcome), kind, "{body}");
                }
            }

            #[test]
            fn an_unreadable_document_is_not_followed_by_the_name() {
                for (body, kind) in [
                    ("{}", IndexerSearchInvalidResponseKind::InvalidRoot),
                    (
                        r#"{"channel":[]"#,
                        IndexerSearchInvalidResponseKind::MalformedBody,
                    ),
                    (
                        r#"{"channel":{"item":""}}"#,
                        IndexerSearchInvalidResponseKind::MalformedBody,
                    ),
                ] {
                    let (outcome, requests) = episode_search_answered(body);
                    assert_eq!(requests, [by_id()], "{body}");
                    assert_eq!(invalid_kind(outcome), Some(kind), "{body}");
                }
            }

            /// The invalid-response kind of a failed search, `None` for one
            /// that completed.
            fn invalid_kind(
                outcome: Result<SearchResponse, Error>,
            ) -> Option<IndexerSearchInvalidResponseKind> {
                let error = match outcome {
                    Ok(_) => return None,
                    Err(error) => error,
                };
                match error
                    .as_plugin_error()
                    .and_then(|error| error.details.as_ref())
                {
                    Some(PluginErrorDetails::IndexerSearch(
                        IndexerSearchPluginError::InvalidResponse { kind },
                    )) => Some(*kind),
                    other => panic!("expected an invalid response, got {other:?}"),
                }
            }

            #[test]
            fn an_error_behind_a_byte_order_mark_ends_the_search() {
                for body in [
                    "\u{feff}<error code=\"100\" description=\"Incorrect user credentials\"/>",
                    "\u{feff}<?xml version=\"1.0\"?>\n<error code=\"100\" description=\"Incorrect user credentials\"/>",
                    "\u{feff}{\"error\":{\"@attributes\":{\"code\":\"100\",\"description\":\"Incorrect user credentials\"}}}",
                ] {
                    let (outcome, requests) = episode_search_answered(body);
                    assert_eq!(requests, [by_id()], "{body}");
                    let error = outcome.expect_err("a provider error");
                    assert_eq!(
                        error.as_plugin_error().map(|error| error.code.clone()),
                        Some(PluginErrorCode::from(Code::InvalidApiKey)),
                        "{body}"
                    );
                }
            }

            #[test]
            fn every_spelling_of_an_error_document_keeps_its_classification() {
                for (code, description, expected) in [
                    ("100", "Incorrect user credentials", Code::InvalidApiKey),
                    ("101", "Account suspended", Code::AccountDisabled),
                    ("300", "No such item", Code::ItemNotFound),
                    ("500", "Request limit reached", Code::QuotaExceeded),
                    ("unknown", "Account banned", Code::AccountBanned),
                ] {
                    for name in ["error", "Error", "newznab:error", "newznab:Error"] {
                        for mark in ["", "\u{feff}"] {
                            let body = format!(
                                r#"{mark}<{name} code="{code}" description="{description}"/>"#
                            );
                            let (outcome, requests) = episode_search_answered(&body);
                            assert_eq!(requests, [by_id()], "{body}");
                            let error = outcome.expect_err("a provider error");
                            assert_eq!(
                                error.as_plugin_error().map(|error| error.code.clone()),
                                Some(PluginErrorCode::from(expected)),
                                "{body}"
                            );
                        }
                    }
                }
            }

            #[test]
            fn a_key_in_a_providers_error_never_reaches_the_debug_text() {
                for text in [
                    "Invalid apikey=MARKER-SECRET",
                    "Bad request /api?t=tvsearch&amp;r=MARKER-SECRET",
                    "See https://user:MARKER-SECRET@nab.example.invalid/api?t=tvsearch&amp;passkey=MARKER-SECRET",
                ] {
                    let xml = format!(r#"<error code="100" description="{text}"/>"#);
                    let json = format!(
                        r#"{{"error":{{"@attributes":{{"code":"100","description":"{}"}}}}}}"#,
                        text.replace("&amp;", "&")
                    );
                    for body in [xml, json] {
                        let (outcome, _) = episode_search_answered(&body);
                        let error = outcome.expect_err("a provider error").into_plugin_error();
                        assert_eq!(error.code, PluginErrorCode::from(Code::InvalidApiKey));
                        let debug = error.debug_message.expect("the provider's text");
                        assert!(debug.starts_with("Newznab API key error 100: "), "{debug}");
                        assert!(debug.contains("<redacted>"), "{debug}");
                        assert!(!debug.contains("MARKER-SECRET"), "{debug}");
                        assert!(!error.public_message.contains("MARKER-SECRET"));
                    }
                }
            }

            #[test]
            fn a_failure_that_quotes_a_url_is_redacted_in_the_debug_text() {
                let error = plugin_error(PluginErrorCode::UpstreamUnavailable, "unreachable")
                    .debug(
                        "error sending request for url \
                         (https://user:MARKER-SECRET@nab.example.invalid/api?t=search&apikey=MARKER-SECRET)",
                    )
                    .build();
                assert_eq!(
                    error.debug_message.as_deref(),
                    Some(
                        "error sending request for url \
                         (https://<redacted>@nab.example.invalid/api?t=<redacted>&apikey=<redacted>)"
                    )
                );
            }

            #[test]
            fn an_ampersand_is_sent_spelled_out() {
                install_script();
                one_short_page("search");

                run(
                    &config(10),
                    &text_request("Sample  &  Order", PluginSearchOrigin::Interactive, &[], 0),
                )
                .expect("raw search completes");

                assert_eq!(
                    sent()[0].get("q").map(String::as_str),
                    Some("Sample and Order")
                );
            }

            #[test]
            fn categories_filter_without_changing_the_search_mode() {
                install_script();
                one_short_page("search");

                run(
                    &config(10),
                    &text_request(
                        "Sample Film",
                        PluginSearchOrigin::Interactive,
                        &["2000", "5070"],
                        0,
                    ),
                )
                .expect("raw search completes");

                let sent = sent();
                assert_eq!(sent.len(), 1);
                assert_eq!(sent[0].get("t").map(String::as_str), Some("search"));
                assert_eq!(sent[0].get("cat").map(String::as_str), Some("2000,5070"));
            }

            #[test]
            fn the_request_limit_ends_paging_once_it_is_met() {
                install_script();
                serve_full_pages("search", 4);

                let response = run(
                    &config(10),
                    &text_request("Sample Film", PluginSearchOrigin::Interactive, &[], 5),
                )
                .expect("a met limit is a complete search");

                let sent = sent();
                assert_eq!(sent.len(), 2);
                assert_eq!(sent[0].get("offset").map(String::as_str), Some("0"));
                assert_eq!(sent[0].get("limit").map(String::as_str), Some("3"));
                assert_eq!(sent[1].get("offset").map(String::as_str), Some("3"));
                assert_eq!(sent[1].get("limit").map(String::as_str), Some("2"));
                assert_eq!(response.results.len(), 5);
            }

            #[test]
            fn a_reduced_final_page_with_a_discarded_item_resumes_where_it_stopped() {
                install_script();
                serve_full_pages("search", 1);
                // The second page asks for the 2 results still wanted; the
                // indexer answers 2 items but one has no title, so only one
                // result comes back and the search reads on.
                serve_page_with_untitled("search", 3, &[3, 4], 4);
                serve_page("search", 5, &[5]);

                let response = run(
                    &config(10),
                    &text_request("Sample Film", PluginSearchOrigin::Interactive, &[], 5),
                )
                .expect("the search completes");

                let offsets: Vec<String> = sent()
                    .iter()
                    .map(|params| params.get("offset").cloned().unwrap_or_default())
                    .collect();
                assert_eq!(
                    offsets,
                    vec!["0", "3", "5"],
                    "the third page starts after the two records the second asked for"
                );
                assert_eq!(
                    guids(&response.results),
                    vec![
                        "guid-search-0",
                        "guid-search-1",
                        "guid-search-2",
                        "guid-search-3",
                        "guid-search-5",
                    ]
                );
            }

            #[test]
            fn automatic_searches_still_page_to_the_request_limit() {
                install_script();
                serve_full_pages("search", 4);
                let mut request =
                    text_request("Sample Show", PluginSearchOrigin::Automatic, &[], 4);
                request.context = None;

                let response = run(&config(10), &request).expect("a met limit is complete");

                let limits: Vec<String> = sent()
                    .iter()
                    .map(|params| params.get("limit").cloned().unwrap_or_default())
                    .collect();
                assert_eq!(limits, vec!["3", "1"]);
                assert_eq!(response.results.len(), 4);
            }

            #[test]
            fn automatic_text_searches_keep_their_title_cleaning() {
                install_script();
                one_short_page("search");

                run(
                    &config(10),
                    &text_request("Sample Show S01E05", PluginSearchOrigin::Automatic, &[], 0),
                )
                .expect("automatic search completes");

                let sent = sent();
                assert_eq!(sent.len(), 1);
                assert_eq!(sent[0].get("q").map(String::as_str), Some("Sample Show"));
            }

            /// Searches for plugins that declare `paged_search`: one provider
            /// page per call, resumed from the cursor the previous call
            /// returned.
            mod paged {
                use super::*;

                /// Results per page on the paged endpoint, the Newznab default.
                const NAB_PAGE: usize = 100;
                /// More hits than the 30-page ceiling of an unpaged search
                /// can reach at 100 per page.
                const LARGE_RESULT_SET: usize = 3_250;

                fn paged_config() -> NewznabConfig {
                    NewznabConfig {
                        page_size: NAB_PAGE,
                        ..config(DEFAULT_MAX_SEARCH_PAGES)
                    }
                }

                /// Serve `total` hits of `search_type` in pages of
                /// [`NAB_PAGE`], whatever `limit` a request names.
                fn serve_hits(search_type: &str, total: usize) {
                    for offset in (0..total).step_by(NAB_PAGE) {
                        let releases: Vec<usize> =
                            (offset..(offset + NAB_PAGE).min(total)).collect();
                        serve_page(search_type, offset, &releases);
                    }
                }

                fn run_paged(
                    config: &NewznabConfig,
                    request: &SearchRequest,
                ) -> Result<SearchResponse, Error> {
                    let future =
                        execute_paged_search(&ScriptedHost, config, request, extract_base_metadata);
                    let mut future = std::pin::pin!(future);
                    let mut context = Context::from_waker(Waker::noop());
                    match future.as_mut().poll(&mut context) {
                        Poll::Ready(output) => output,
                        Poll::Pending => panic!("the scripted host never suspends"),
                    }
                }

                /// An automatic episode search with a TVDB id: the tiered
                /// shape, `t=tvsearch` with `season` and `ep`.
                fn tiered_request(limit: usize, cursor: Option<&str>) -> SearchRequest {
                    SearchRequest {
                        query: "Sample Show".to_string(),
                        ids: HashMap::from([("tvdb_id".to_string(), "990001".to_string())]),
                        facet: Some("series".to_string()),
                        limit,
                        season: Some(1),
                        episode: Some(5),
                        context: Some(scryer_plugin_sdk::PluginSearchContext {
                            subject_kind: PluginSearchSubjectKind::Episode,
                            search_origin: PluginSearchOrigin::Automatic,
                            query_kind: PluginSearchQueryKind::Title,
                            ..scryer_plugin_sdk::PluginSearchContext::default()
                        }),
                        page_cursor: cursor.map(str::to_string),
                        ..SearchRequest::default()
                    }
                }

                /// An automatic anime episode search: the exact-anime shape,
                /// `t=tvsearch` with the absolute number as `ep` and no
                /// season.
                fn anime_request(limit: usize, cursor: Option<&str>) -> SearchRequest {
                    SearchRequest {
                        query: "Sample Anime".to_string(),
                        ids: HashMap::from([("tvdb_id".to_string(), "990002".to_string())]),
                        facet: Some("anime".to_string()),
                        limit,
                        season: Some(1),
                        episode: Some(12),
                        absolute_episode: Some(112),
                        context: Some(scryer_plugin_sdk::PluginSearchContext {
                            subject_kind: PluginSearchSubjectKind::AnimeEpisode,
                            search_origin: PluginSearchOrigin::Automatic,
                            query_kind: PluginSearchQueryKind::Title,
                            ..scryer_plugin_sdk::PluginSearchContext::default()
                        }),
                        page_cursor: cursor.map(str::to_string),
                        ..SearchRequest::default()
                    }
                }

                fn param<'a>(params: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
                    params.get(key).map(String::as_str)
                }

                #[test]
                fn following_the_cursor_walks_every_page_one_request_per_call() {
                    install_script();
                    serve_hits("tvsearch", LARGE_RESULT_SET);
                    let config = paged_config();

                    let mut cursor: Option<String> = None;
                    let mut seen = Vec::new();
                    let mut calls = 0;
                    loop {
                        let before = sent().len();
                        let response = run_paged(&config, &tiered_request(1000, cursor.as_deref()))
                            .expect("every page completes");
                        calls += 1;
                        let sent = sent();
                        assert_eq!(sent.len(), before + 1, "one provider request per call");
                        let params = &sent[before];
                        assert_eq!(
                            param(params, "offset"),
                            Some((seen.len()).to_string().as_str()),
                            "the cursor names the offset after the last page"
                        );
                        assert_eq!(param(params, "limit"), Some("100"));
                        if calls == 1 {
                            assert_eq!(response.results.len(), NAB_PAGE);
                            assert_eq!(response.next_cursor.as_deref(), Some("offset:100"));
                        }
                        seen.extend(guids(&response.results));
                        match response.next_cursor {
                            Some(next) => cursor = Some(next),
                            None => {
                                assert_eq!(
                                    response.results.len(),
                                    LARGE_RESULT_SET % NAB_PAGE,
                                    "the short last page ends the walk"
                                );
                                break;
                            }
                        }
                        assert!(calls < 100, "the walk must end");
                    }

                    assert_eq!(calls, LARGE_RESULT_SET.div_ceil(NAB_PAGE));
                    assert_eq!(
                        seen.len(),
                        LARGE_RESULT_SET,
                        "no page read twice or skipped"
                    );
                    assert_eq!(seen.first().map(String::as_str), Some("guid-tvsearch-0"));
                    assert_eq!(
                        seen.last().cloned(),
                        Some(guid("tvsearch", LARGE_RESULT_SET - 1))
                    );
                }

                #[test]
                fn a_short_first_page_ends_the_search() {
                    install_script();
                    serve_hits("tvsearch", 7);

                    let response = run_paged(&paged_config(), &tiered_request(1000, None))
                        .expect("a short page completes");

                    assert_eq!(sent().len(), 1);
                    assert_eq!(response.results.len(), 7);
                    assert_eq!(response.next_cursor, None);
                }

                #[test]
                fn a_full_last_page_is_confirmed_by_an_empty_one() {
                    install_script();
                    serve_hits("tvsearch", 2 * NAB_PAGE);

                    let second = run_paged(&paged_config(), &tiered_request(0, Some("offset:100")))
                        .expect("the second page completes");
                    assert_eq!(second.results.len(), NAB_PAGE);
                    assert_eq!(second.next_cursor.as_deref(), Some("offset:200"));

                    let third = run_paged(&paged_config(), &tiered_request(0, Some("offset:200")))
                        .expect("an empty page completes");
                    assert!(third.results.is_empty());
                    assert_eq!(third.next_cursor, None);
                }

                #[test]
                fn the_cursor_is_honoured_by_the_tiered_shape() {
                    install_script();
                    serve_hits("tvsearch", 1_000);

                    let response =
                        run_paged(&paged_config(), &tiered_request(1000, Some("offset:300")))
                            .expect("the page completes");

                    let sent = sent();
                    assert_eq!(sent.len(), 1);
                    let params = &sent[0];
                    assert_eq!(param(params, "t"), Some("tvsearch"));
                    assert_eq!(param(params, "tvdbid"), Some("990001"));
                    assert_eq!(param(params, "season"), Some("1"));
                    assert_eq!(param(params, "ep"), Some("5"));
                    assert_eq!(param(params, "offset"), Some("300"));
                    assert_eq!(
                        response.results.first().and_then(|r| r.guid.clone()),
                        Some(guid("tvsearch", 300))
                    );
                    assert_eq!(response.next_cursor.as_deref(), Some("offset:400"));
                }

                #[test]
                fn the_cursor_is_honoured_by_the_exact_anime_shape() {
                    install_script();
                    serve_hits("tvsearch", 1_000);

                    let response =
                        run_paged(&paged_config(), &anime_request(1000, Some("offset:500")))
                            .expect("the page completes");

                    let sent = sent();
                    assert_eq!(sent.len(), 1);
                    let params = &sent[0];
                    assert_eq!(param(params, "t"), Some("tvsearch"));
                    assert_eq!(param(params, "tvdbid"), Some("990002"));
                    assert_eq!(param(params, "ep"), Some("112"), "absolute number as ep");
                    assert_eq!(param(params, "season"), None);
                    assert_eq!(param(params, "offset"), Some("500"));
                    assert_eq!(
                        response.results.first().and_then(|r| r.guid.clone()),
                        Some(guid("tvsearch", 500))
                    );
                    assert_eq!(response.next_cursor.as_deref(), Some("offset:600"));
                }

                #[test]
                fn the_cursor_is_honoured_by_a_typed_search() {
                    install_script();
                    serve_hits("search", 1_000);

                    let mut request =
                        text_request("Sample Film", PluginSearchOrigin::Interactive, &[], 0);
                    request.page_cursor = Some("offset:200".to_string());
                    let response =
                        run_paged(&paged_config(), &request).expect("the page completes");

                    let sent = sent();
                    assert_eq!(sent.len(), 1);
                    assert_eq!(param(&sent[0], "t"), Some("search"));
                    assert_eq!(param(&sent[0], "q"), Some("Sample Film"));
                    assert_eq!(param(&sent[0], "offset"), Some("200"));
                    assert_eq!(response.next_cursor.as_deref(), Some("offset:300"));
                }

                #[test]
                fn a_smaller_limit_bounds_the_page_and_the_next_offset() {
                    install_script();
                    serve_hits("tvsearch", 1_000);

                    let response = run_paged(&paged_config(), &tiered_request(40, None))
                        .expect("the page completes");

                    assert_eq!(param(&sent()[0], "limit"), Some("40"));
                    assert_eq!(
                        response.results.len(),
                        40,
                        "an indexer that ignores limit is truncated to it"
                    );
                    assert_eq!(response.next_cursor.as_deref(), Some("offset:40"));
                }

                #[test]
                fn an_unpaged_search_resumes_after_a_reduced_page_with_a_discarded_item() {
                    install_script();
                    serve_page("tvsearch", 0, &(0..NAB_PAGE).collect::<Vec<_>>());
                    serve_page_with_untitled(
                        "tvsearch",
                        NAB_PAGE,
                        &(100..150).collect::<Vec<_>>(),
                        120,
                    );
                    serve_page("tvsearch", 150, &[150]);

                    let response = run(&paged_config(), &tiered_request(150, None))
                        .expect("the search completes");

                    let sent = sent();
                    let offsets: Vec<Option<&str>> =
                        sent.iter().map(|params| param(params, "offset")).collect();
                    assert_eq!(offsets, vec![Some("0"), Some("100"), Some("150")]);
                    let limits: Vec<Option<&str>> =
                        sent.iter().map(|params| param(params, "limit")).collect();
                    assert_eq!(limits, vec![Some("100"), Some("50"), Some("1")]);
                    let seen = guids(&response.results);
                    assert_eq!(seen.len(), 150);
                    assert!(!seen.iter().any(|guid| guid == "guid-tvsearch-120"));
                    assert_eq!(seen.last().map(String::as_str), Some("guid-tvsearch-150"));
                }

                #[test]
                fn an_oversized_page_is_truncated_to_the_page_size() {
                    install_script();
                    let releases: Vec<usize> = (0..250).collect();
                    serve_page("tvsearch", 0, &releases);

                    let response = run_paged(&paged_config(), &tiered_request(1000, None))
                        .expect("the page completes");

                    assert_eq!(response.results.len(), NAB_PAGE);
                    assert_eq!(response.next_cursor.as_deref(), Some("offset:100"));
                }

                #[test]
                fn a_page_size_above_the_newznab_maximum_is_still_bounded() {
                    install_script();
                    serve_page("tvsearch", 0, &(0..300).collect::<Vec<_>>());
                    let config = NewznabConfig {
                        page_size: 500,
                        ..paged_config()
                    };

                    let response =
                        run_paged(&config, &tiered_request(0, None)).expect("the page completes");

                    assert_eq!(param(&sent()[0], "limit"), Some("100"));
                    assert_eq!(response.results.len(), NEWZNAB_MAX_PAGE_SIZE);
                }

                #[test]
                fn a_failed_page_is_deferred_without_a_cursor() {
                    install_script();
                    serve_hits("tvsearch", 1_000);
                    SCRIPT.with(|script| {
                        script
                            .borrow_mut()
                            .failing
                            .insert(("tvsearch".to_string(), 200));
                    });

                    let error =
                        run_paged(&paged_config(), &tiered_request(1000, Some("offset:200")))
                            .expect_err("the page fails");

                    match indexer_search_details(&error) {
                        IndexerSearchPluginError::Deferred { reason, .. } => {
                            assert_eq!(reason, IndexerSearchIncompleteReason::UpstreamFailure);
                        }
                        other => panic!("expected a deferred page, got {other:?}"),
                    }
                }

                #[test]
                fn a_cursor_this_plugin_never_issued_is_refused() {
                    install_script();
                    serve_hits("tvsearch", 1_000);

                    for cursor in ["300", "offset:", "offset:-1", "page:3"] {
                        let error = run_paged(&paged_config(), &tiered_request(1000, Some(cursor)))
                            .expect_err("a foreign cursor is refused");
                        let structured = error.as_plugin_error().expect("structured plugin error");
                        assert_eq!(structured.code, PluginErrorCode::Permanent, "{cursor}");
                    }
                    assert!(sent().is_empty(), "no request goes out for a bad cursor");
                }

                #[test]
                fn a_recent_releases_request_keeps_the_rss_behaviour_and_no_cursor() {
                    install_script();
                    serve_hits("tvsearch", 1_000);

                    let response = run_paged(&paged_config(), &rss_request(&["5000"], None))
                        .expect("the newest page completes");

                    assert_eq!(requests(), vec![("tvsearch".to_string(), None)]);
                    assert_eq!(response.results.len(), NAB_PAGE);
                    assert_eq!(response.next_cursor, None);
                }

                /// The unpaged search pages to the request's limit: the 1,000
                /// the host asks for take ten pages and end without a ceiling.
                #[test]
                fn an_unpaged_search_stops_at_the_requested_limit() {
                    install_script();
                    serve_hits("tvsearch", LARGE_RESULT_SET);

                    let response = run(&paged_config(), &tiered_request(1000, None))
                        .expect("a met limit is a complete search");

                    assert_eq!(sent().len(), 10);
                    assert_eq!(response.results.len(), 1000);
                    assert_eq!(response.next_cursor, None);
                }

                /// Without a limit the unpaged search reads the full 30-page
                /// ceiling, 3,000 results at 100 per page, and reports the
                /// ceiling: the shape a search takes when the limit is lost.
                #[test]
                fn an_unpaged_search_without_a_limit_ends_at_the_page_ceiling() {
                    install_script();
                    serve_hits("tvsearch", LARGE_RESULT_SET);

                    let error = run(&paged_config(), &tiered_request(0, None))
                        .expect_err("the ceiling leaves results unread");

                    assert_eq!(sent().len(), DEFAULT_MAX_SEARCH_PAGES);
                    match indexer_search_details(&error) {
                        IndexerSearchPluginError::PartialResults {
                            response, reason, ..
                        } => {
                            assert_eq!(reason, IndexerSearchIncompleteReason::PageCeilingReached);
                            assert_eq!(response.results.len(), DEFAULT_MAX_SEARCH_PAGES * NAB_PAGE);
                            assert_eq!(response.next_cursor, None);
                        }
                        other => panic!("expected partial results, got {other:?}"),
                    }
                }
            }
        }

        #[test]
        fn a_rejected_api_key_on_the_first_feed_page_is_invalid_api_key() {
            install_script();
            SCRIPT.with(|script| {
                script.borrow_mut().pages.insert(
                    ("tvsearch".to_string(), 0),
                    r#"<?xml version="1.0"?><error code="100" description="Incorrect user credentials"/>"#
                        .to_string(),
                )
            });

            let error = run(&config(1), &rss_request(&["5000"], None))
                .expect_err("a rejected key fails the run");

            let error = error.into_plugin_error();
            assert_eq!(error.code, PluginErrorCode::from(Code::InvalidApiKey));
            assert_eq!(error.public_message, "the indexer rejected the API key");
            assert!(error.details.is_none());
        }

        #[test]
        fn a_request_limit_answer_on_the_first_feed_page_is_quota_exceeded() {
            install_script();
            SCRIPT.with(|script| {
                script.borrow_mut().pages.insert(
                    ("tvsearch".to_string(), 0),
                    r#"<?xml version="1.0"?><error code="500" description="Request limit reached"/>"#
                        .to_string(),
                )
            });

            let error = run(&config(1), &rss_request(&["5000"], None))
                .expect_err("an exhausted allowance fails the run");

            let error = error.into_plugin_error();
            assert_eq!(error.code, PluginErrorCode::from(Code::QuotaExceeded));
        }
    }
}

#[cfg(test)]
mod search_identity_regressions {
    use super::*;

    #[test]
    fn numeric_and_context_like_titles_survive_cleaning() {
        for title in [
            "1917",
            "1984",
            "The 100",
            "District 9",
            "2001 A Space Odyssey",
            "Special",
            "S",
            "S1",
            "1917 Special Edition",
        ] {
            assert_eq!(build_query_variants(title), vec![title], "{title}");
        }
        assert_eq!(build_query_variants("The 100 S02E03"), vec!["The 100"]);
        assert_eq!(build_query_variants("1917 (2019)"), vec!["1917 2019"]);
    }

    #[test]
    fn movie_text_fallback_uses_generic_search_even_when_movie_q_is_supported() {
        let caps = parse_capabilities(br#"<caps><searching><search available="yes" supportedParams="q"/><movie-search available="yes" supportedParams="q,imdbid"/></searching></caps>"#);
        let plan = plan_nab_text_search(caps.searching.as_ref(), "movie", None, None);
        assert_eq!(plan.search_type, "search");
        assert!(plan.supports_query);
        assert!(!plan.ids.any());
        assert_eq!(
            plan_nab_text_search(None, "movie", None, None).search_type,
            "search"
        );
    }

    #[test]
    fn movie_text_fallback_respects_disabled_generic_search() {
        let caps = parse_capabilities(br#"<caps><searching><search available="no"/><movie-search available="yes" supportedParams="imdbid"/></searching></caps>"#);
        assert!(!plan_nab_text_search(caps.searching.as_ref(), "movie", None, None).supports_query);
    }

    #[test]
    fn imdb_format_preserves_digits_without_padding_or_unicode_panics() {
        for raw in ["tt8579674", "TT8579674", "8579674", " tt8579674 "] {
            assert_eq!(normalize_imdbid_param_with_mode(raw, false), "8579674");
            assert_eq!(normalize_imdbid_param_with_mode(raw, true), "tt8579674");
        }
        assert_eq!(
            normalize_imdbid_param_with_mode("tt0000001", false),
            "0000001"
        );
        for raw in ["", "tt", "☃invalid", "éinvalid"] {
            assert_eq!(normalize_imdbid_param_with_mode(raw, false), raw);
        }
    }

    #[test]
    fn channel_title_is_not_a_search_result() {
        for body in [
            r#"{"channel":{"title":"Indexer","item":[]}}"#,
            r#"{"channel":{"title":"Indexer"}}"#,
            r#"{"channel":{"item":null}}"#,
        ] {
            assert!(is_empty_response(body), "{body}");
        }
        assert!(!is_empty_response(
            r#"{"channel":{"item":{"title":"1917"}}}"#
        ));
        assert!(!is_empty_response(r#"{"error":{"code":100}}"#));
    }

    #[test]
    fn movie_results_with_conflicting_ids_are_not_returned() {
        let mut req = SearchRequest {
            facet: Some("movie".into()),
            ..SearchRequest::default()
        };
        req.ids.insert("imdb_id".into(), "tt8579674".into());
        let mut response = SearchResponse::default();
        for id in [Some("8579674"), Some("tt8579674"), Some("0000001"), None] {
            let mut result = SearchResult::default();
            if let Some(id) = id {
                result.external_ids.insert("imdb_id".into(), id.into());
            }
            response.results.push(result);
        }
        retain_movie_identity_matches(&mut response, &req);
        assert_eq!(response.results.len(), 3);
        assert!(
            response
                .results
                .iter()
                .all(|r| r.external_ids.get("imdb_id").map(String::as_str) != Some("0000001"))
        );
    }
}

#[cfg(test)]
mod fallback_error_regressions {
    use super::*;

    fn search_response_needs_fallback(status: u16, body: &str) -> bool {
        super::search_response_needs_fallback(status, &read_page(body, 100, false))
    }

    #[test]
    fn only_empty_successful_feeds_can_trigger_fallback() {
        let empty = "<rss><channel/></rss>";
        assert!(search_response_needs_fallback(200, empty));
        for status in [301, 401, 403, 429, 500, 503] {
            assert!(!search_response_needs_fallback(status, empty), "{status}");
        }
        assert!(!search_response_needs_fallback(
            200,
            r#"<error code="100" description="Invalid API key"/>"#
        ));
        assert!(!search_response_needs_fallback(
            200,
            r#"{"error":{"code":100,"description":"Invalid API key"}}"#
        ));
        assert!(!search_response_needs_fallback(
            200,
            r#"{"channel":{"item":{"title":"1917"}}}"#
        ));
    }
}

#[cfg(test)]
mod review_regressions {
    use super::*;

    #[test]
    fn split_episode_suffix_preserves_numeric_titles() {
        for query in [
            "Example Show S01 E02",
            "Example Show S01E02",
            "Example Show E02",
        ] {
            assert_eq!(build_query_variants(query), vec!["Example Show"]);
        }
        assert_eq!(build_query_variants("The 100 S01 E02"), vec!["The 100"]);
        for title in ["1917", "E02", "S01 E02", "E"] {
            assert_eq!(build_query_variants(title), vec![title]);
        }
    }

    #[test]
    fn legacy_movie_shapes_filter_conflicts_but_tv_does_not() {
        for category in [None, Some("2000"), Some("2040"), Some("5000")] {
            let mut req = SearchRequest::default();
            req.ids.insert("imdb_id".into(), "tt8579674".into());
            if let Some(category) = category {
                req.categories.push(category.into());
            }
            let mut result = SearchResult::default();
            result
                .external_ids
                .insert("imdb_id".into(), "0000001".into());
            let mut response = SearchResponse::default();
            response.results.push(result);
            retain_movie_identity_matches(&mut response, &req);
            assert_eq!(
                response.results.len(),
                usize::from(category == Some("5000"))
            );
        }
        let mut req = SearchRequest::default();
        req.categories.push("2040".into());
        req.ids.insert("tmdb_id".into(), "530915".into());
        let mut result = SearchResult::default();
        result.external_ids.insert("tmdb_id".into(), "1".into());
        let mut response = SearchResponse::default();
        response.results.push(result);
        retain_movie_identity_matches(&mut response, &req);
        assert!(response.results.is_empty());
    }

    /// The tier's judgement of a movie lookup body, read once with every
    /// release past the page kept.
    fn movie_response_has_only_conflicts(
        status: u16,
        body: &str,
        search_type: &str,
        ids: NabSearchIds<'_>,
    ) -> bool {
        search_type == "movie"
            && super::movie_response_has_only_conflicts(status, &read_page(body, 1, true), ids)
    }

    #[test]
    fn a_match_past_the_page_size_still_counts_and_is_then_released() {
        let ids = NabSearchIds {
            imdb: Some("tt8579674"),
            ..Default::default()
        };
        let body = movie_feed(&[Some("1"), Some("8579674")]);
        let mut parsed = read_page(&body, 1, true);
        assert!(!super::movie_response_has_only_conflicts(200, &parsed, ids));
        parsed.drop_overflow();
        let page = parsed.page.expect("a complete feed");
        assert_eq!(page.results.len(), 1);
        assert!(page.overflow.is_empty());
        assert_eq!(page.item_count, 2);
    }

    fn movie_feed(ids: &[Option<&str>]) -> String {
        let items: String = ids.iter().map(|id| {
            let attr = id.map(|id| format!(r#"<newznab:attr name="imdb" value="{id}"/>"#)).unwrap_or_default();
            format!(r#"<item><title>Example</title><guid>release</guid><link>https://example.test/get</link>{attr}</item>"#)
        }).collect();
        format!(
            r#"<rss xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/"><channel>{items}</channel></rss>"#
        )
    }

    #[test]
    fn conflicting_movie_feed_triggers_fallback_only_when_all_items_conflict() {
        let ids = NabSearchIds {
            imdb: Some("tt8579674"),
            ..Default::default()
        };
        let conflict = movie_feed(&[Some("1"), Some("2")]);
        assert!(movie_response_has_only_conflicts(
            200, &conflict, "movie", ids
        ));
        for feed in [
            movie_feed(&[Some("1"), Some("8579674")]),
            movie_feed(&[Some("1"), None]),
            movie_feed(&[Some("0")]),
        ] {
            assert!(!movie_response_has_only_conflicts(200, &feed, "movie", ids));
        }
        for status in [401, 429, 500] {
            assert!(!movie_response_has_only_conflicts(
                status, &conflict, "movie", ids
            ));
        }
        assert!(!movie_response_has_only_conflicts(
            200, &conflict, "tvsearch", ids
        ));
        for body in [
            "<rss>",
            r#"<error code="100" description="Invalid API key"/>"#,
        ] {
            assert!(!movie_response_has_only_conflicts(200, body, "movie", ids));
        }
    }
}

#[cfg(test)]
mod original_attributes_tests;

#[cfg(test)]
mod raw_nab_tests;

#[cfg(test)]
mod context_isolation_tests;
