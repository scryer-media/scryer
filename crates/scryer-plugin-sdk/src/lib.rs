// disk-guard: test, example and build-script code may call the filesystem directly.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use schemars::{JsonSchema, schema_for};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize, Serializer};

pub mod command;
pub mod host;
pub mod http;
pub mod indexer;
pub mod list;
pub mod net;
pub mod notification;
pub mod torrent;
pub use indexer::{
    IndexerCategoryDescriptor, IndexerCategoryModel, IndexerCategoryValueKind, IndexerFeedMode,
    IndexerLimitCapabilities, IndexerProtocol, IndexerResponseFeatures, IndexerSearchInput,
    IndexerTorrentCapabilities, PluginSearchContext, PluginSearchOrigin, PluginSearchQueryKind,
    PluginSearchRequestKind, PluginSearchSubjectKind, derive_indexer_flags,
    indexer_capability_fixtures, normalize_external_id_key, normalize_external_ids,
    normalize_info_hash as normalize_indexer_info_hash, torrent_result, usenet_result,
};
pub use list::{
    LIST_CREDENTIAL_TYPE_API_KEY, ListAccountExchange, ListAccountFlow, ListAccountList,
    ListAccountStatus, ListAuthBadge, ListCredential, ListExternalId, ListMediaKind, ListMemberKey,
    ListMemberKeyUse, ListNoteTone, ListPluginAccountRequest, ListPluginAccountResponse,
    ListPluginFetchRequest, ListPluginFetchResponse, ListPluginHealthRequest,
    ListPluginHealthResponse, ListPluginItem, ListProviderAuth, ListProviderCapabilities,
    ListProviderDescriptor, ListProviderGroup, ListProviderItem, ListProviderNote,
    ListProviderRating, ListProviderTile, ListSourceParam, ListSourceParamType, ListUrlPattern,
    ListUrlPatternCapture,
};
pub use net::{
    SocketCloseRequest, SocketCloseResponse, SocketError, SocketErrorCode, SocketOpenRequest,
    SocketOpenResponse, SocketPermission, SocketReadRequest, SocketReadResponse, SocketResponse,
    SocketStartTlsRequest, SocketStartTlsResponse, SocketTlsMode, SocketWriteRequest,
    SocketWriteResponse,
};
pub use notification::{
    NOTIFICATION_REQUEST_SCHEMA_VERSION, NotificationDeliveryMode, NotificationEventOptions,
    NotificationMediaUpdateBatch, NotificationPayloadFormat, NotificationRichEmbed,
    NotificationRichEmbedField, NotificationSeverity, PluginNotificationActor,
    PluginNotificationTargetResult, coalesce_media_updates, rich_embed_from_request,
    to_script_environment, to_webhook_json,
};
pub const SDK_VERSION: &str = "3.24.0";

/// The constraint of a plugin that needs the SDK it was built with: only hosts
/// on that minor version or a later one are offered it. A plugin that uses
/// nothing that new states its own floor with [`sdk_constraint_since`].
pub fn current_sdk_constraint() -> String {
    legacy_sdk_constraint(SDK_VERSION)
}

/// The constraint of a plugin that runs on hosts from SDK `major.minor` on,
/// whatever SDK it was built with. The floor is a promise: the plugin uses no
/// field, host call or contract added after it. Added in SDK 3.24.0.
pub fn sdk_constraint_since(major: u64, minor: u64) -> String {
    legacy_sdk_constraint(&Version::new(major, minor, 0).to_string())
}

pub fn sdk_constraint_or_legacy(sdk_version: &str, sdk_constraint: &str) -> String {
    let explicit = sdk_constraint.trim();
    if !explicit.is_empty() {
        return explicit.to_string();
    }

    legacy_sdk_constraint(sdk_version)
}

pub fn effective_host_sdk_constraint(sdk_version: Option<&str>, sdk_constraint: &str) -> String {
    let explicit = sdk_constraint.trim();
    if explicit.is_empty() {
        return sdk_version.map_or_else(|| ">=0.0.0".to_string(), legacy_sdk_constraint);
    }

    if let Some(sdk_version) = sdk_version {
        if sdk_minor_line_constraint(sdk_version)
            .as_deref()
            .is_some_and(|minor_line| {
                normalize_constraint_literal(explicit) == normalize_constraint_literal(minor_line)
            })
        {
            return legacy_sdk_constraint(sdk_version);
        }
    } else if let Some(abi_line) = abi_major_constraint_from_generated_minor_line(explicit) {
        return abi_line;
    }

    explicit.to_string()
}

pub fn plugin_descriptor_sdk_constraint(descriptor: &PluginDescriptor) -> String {
    sdk_constraint_or_legacy(&descriptor.sdk_version, &descriptor.sdk_constraint)
}

pub fn host_version_matches_constraint(
    current_version: &str,
    constraint: &str,
) -> Result<bool, String> {
    let current = Version::parse(current_version.trim())
        .map_err(|error| format!("invalid host version {current_version}: {error}"))?;
    let required = VersionReq::parse(constraint.trim())
        .map_err(|error| format!("invalid host constraint {constraint}: {error}"))?;
    Ok(required.matches(&current))
}

pub fn validate_sdk_contract(
    subject: &str,
    sdk_version: &str,
    sdk_constraint: &str,
    host_sdk_version: &str,
) -> Result<(), String> {
    let host_version = Version::parse(host_sdk_version)
        .map_err(|error| format!("invalid host sdk_version {host_sdk_version}: {error}"))?;
    let descriptor_version = Version::parse(sdk_version.trim())
        .map_err(|error| format!("{subject}: invalid sdk_version {sdk_version}: {error}"))?;
    let descriptor_constraint = sdk_constraint_or_legacy(sdk_version, sdk_constraint);
    let descriptor_req = VersionReq::parse(descriptor_constraint.trim()).map_err(|error| {
        format!("{subject}: invalid sdk_constraint {descriptor_constraint}: {error}")
    })?;
    if !descriptor_req.matches(&descriptor_version) {
        return Err(format!(
            "{subject}: sdk_version {sdk_version} does not satisfy sdk_constraint {descriptor_constraint}"
        ));
    }
    let host_constraint = effective_host_sdk_constraint(Some(sdk_version), sdk_constraint);
    let host_req = VersionReq::parse(host_constraint.trim())
        .map_err(|error| format!("{subject}: invalid sdk_constraint {host_constraint}: {error}"))?;
    if !host_req.matches(&host_version) {
        return Err(format!(
            "{subject}: host sdk_version {host_sdk_version} does not satisfy sdk_constraint {host_constraint}"
        ));
    }
    Ok(())
}

pub fn validate_plugin_descriptor_sdk_contract(
    descriptor: &PluginDescriptor,
    host_sdk_version: &str,
) -> Result<(), String> {
    validate_sdk_contract(
        &descriptor.id,
        &descriptor.sdk_version,
        &descriptor.sdk_constraint,
        host_sdk_version,
    )?;
    check_capability_sdk(descriptor, host_sdk_version)
        .map_err(|refusal| format!("{}: {refusal}", descriptor.id))
}

/// A capability that needs a newer SDK than its major version promises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdkGatedCapability {
    /// `IndexerCapabilities::resolve_network_endpoints`.
    ResolveNetworkEndpoints,
    /// `host_held_payload`, which every family's capabilities have.
    HostHeldPayload,
}

impl SdkGatedCapability {
    fn field(self) -> &'static str {
        match self {
            Self::ResolveNetworkEndpoints => "resolve_network_endpoints",
            Self::HostHeldPayload => "host_held_payload",
        }
    }

    /// The first SDK that has the capability.
    fn minimum(self) -> Version {
        match self {
            Self::ResolveNetworkEndpoints => Version::new(3, 16, 0),
            Self::HostHeldPayload => Version::new(3, 24, 0),
        }
    }

    fn declared_by(self, descriptor: &PluginDescriptor) -> bool {
        match self {
            Self::ResolveNetworkEndpoints => descriptor
                .indexer()
                .is_some_and(|indexer| indexer.capabilities.resolve_network_endpoints),
            Self::HostHeldPayload => descriptor.host_held_payload(),
        }
    }

    /// Whether the plugin's own constraint must keep it from older hosts.
    /// Plugins with endpoint resolution were released before this was checked.
    fn needs_its_own_floor(self) -> bool {
        match self {
            Self::ResolveNetworkEndpoints => false,
            Self::HostHeldPayload => true,
        }
    }
}

/// Why a declared capability does not fit the SDK versions around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdkCapabilityRefusal {
    /// The plugin or the host is on an SDK older than the capability.
    SdkTooOld(SdkGatedCapability),
    /// The plugin's `sdk_constraint` admits hosts older than the capability,
    /// so they would be offered a plugin they cannot run.
    ConstraintTooLow(SdkGatedCapability),
}

impl std::fmt::Display for SdkCapabilityRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SdkTooOld(capability) => write!(
                formatter,
                "{} requires plugin and host SDK >={}",
                capability.field(),
                capability.minimum()
            ),
            Self::ConstraintTooLow(capability) => write!(
                formatter,
                "{} requires an sdk_constraint that starts at {} or later",
                capability.field(),
                capability.minimum()
            ),
        }
    }
}

impl std::error::Error for SdkCapabilityRefusal {}

/// Checks the capabilities that need a newer SDK than the major version alone
/// promises. Part of [`validate_plugin_descriptor_sdk_contract`].
pub fn check_capability_sdk(
    descriptor: &PluginDescriptor,
    host_sdk_version: &str,
) -> Result<(), SdkCapabilityRefusal> {
    for capability in [
        SdkGatedCapability::ResolveNetworkEndpoints,
        SdkGatedCapability::HostHeldPayload,
    ] {
        if !capability.declared_by(descriptor) {
            continue;
        }
        let minimum = capability.minimum();
        let has_it =
            |version: &str| Version::parse(version.trim()).is_ok_and(|version| version >= minimum);
        if !has_it(&descriptor.sdk_version) || !has_it(host_sdk_version) {
            return Err(SdkCapabilityRefusal::SdkTooOld(capability));
        }
        let constraint = effective_host_sdk_constraint(
            Some(&descriptor.sdk_version),
            &descriptor.sdk_constraint,
        );
        if capability.needs_its_own_floor() && !constraint_starts_at(&constraint, &minimum) {
            return Err(SdkCapabilityRefusal::ConstraintTooLow(capability));
        }
    }
    Ok(())
}

/// Whether `constraint` admits nothing below `minimum`. A version must satisfy
/// every comparator, so one with a high enough floor is enough.
fn constraint_starts_at(constraint: &str, minimum: &Version) -> bool {
    use semver::Op;

    let Ok(required) = VersionReq::parse(constraint.trim()) else {
        return false;
    };
    required.comparators.iter().any(|comparator| {
        let floor = match (comparator.op, comparator.minor, comparator.patch) {
            (Op::Greater, None, _) => Version::new(comparator.major.saturating_add(1), 0, 0),
            (Op::Greater, Some(minor), None) => {
                Version::new(comparator.major, minor.saturating_add(1), 0)
            }
            (
                Op::Exact | Op::Greater | Op::GreaterEq | Op::Tilde | Op::Caret | Op::Wildcard,
                minor,
                patch,
            ) => Version {
                pre: comparator.pre.clone(),
                ..Version::new(comparator.major, minor.unwrap_or(0), patch.unwrap_or(0))
            },
            // `<`, `<=` and any operator added later promise no floor.
            _ => return false,
        };
        floor >= *minimum
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn allowed_host_pattern_is_valid(host: &str) -> bool {
    let host = host.trim();
    if host.is_empty()
        || host == "*"
        || host.contains("://")
        || host.contains('/')
        || host.contains('?')
        || host.contains('#')
        || host.contains(':')
    {
        return false;
    }

    if let Some(suffix) = host.strip_prefix("*.") {
        return !suffix.is_empty() && !suffix.contains('*') && allowed_host_name_is_valid(suffix);
    }

    !host.contains('*') && allowed_host_name_is_valid(host)
}

#[cfg(not(target_arch = "wasm32"))]
fn allowed_host_name_is_valid(host: &str) -> bool {
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return true;
    }

    host.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn socket_host_pattern_is_valid(host: &str) -> bool {
    allowed_host_pattern_is_valid(host) || socket_host_pattern_config_key(host).is_some()
}

pub fn socket_host_pattern_config_key(host: &str) -> Option<&str> {
    let key = host
        .trim()
        .strip_prefix("${")
        .and_then(|value| value.strip_suffix('}'))?;
    if key.is_empty()
        || !key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
        return None;
    }
    Some(key)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn validate_plugin_descriptor_host_permissions(
    descriptor: &PluginDescriptor,
) -> Result<(), String> {
    for host in descriptor.allowed_hosts() {
        if !allowed_host_pattern_is_valid(host) {
            return Err(format!(
                "{}: invalid network permission pattern {}",
                descriptor.id, host
            ));
        }
    }
    for permission in &descriptor.socket_permissions {
        if !socket_host_pattern_is_valid(&permission.host_pattern) {
            return Err(format!(
                "{}: invalid socket permission host pattern {}",
                descriptor.id, permission.host_pattern
            ));
        }
        if permission.ports.is_empty() {
            return Err(format!(
                "{}: socket permission for {} must include at least one port",
                descriptor.id, permission.host_pattern
            ));
        }
        if permission.tls_modes.is_empty() {
            return Err(format!(
                "{}: socket permission for {} must include at least one TLS mode",
                descriptor.id, permission.host_pattern
            ));
        }
    }
    Ok(())
}

/// Checks the resources a subtitle generator declares
/// ([`SubtitleCapabilities::generator_resources`]) with
/// [`validate_plugin_resources`]. Added in SDK 3.23.0.
pub fn validate_plugin_descriptor_resources(descriptor: &PluginDescriptor) -> Result<(), String> {
    let Some(subtitle) = descriptor.subtitle() else {
        return Ok(());
    };
    validate_plugin_resources(&subtitle.capabilities.generator_resources).map_err(
        |(index, issue)| {
            format!(
                "{}: generator resource {index} is not acceptable: {issue:?}",
                descriptor.id
            )
        },
    )
}

fn legacy_sdk_constraint(version: &str) -> String {
    let parsed = Version::parse(version.trim()).ok();
    let Some(version) = parsed else {
        return ">=0.0.0".to_string();
    };
    let (lower_major, lower_minor) = if version.major == 1 {
        (1, 0)
    } else {
        (version.major, version.minor)
    };
    let upper_major = if version.major == 1 {
        // SDK 2 kept the SDK-v1 guest ABI loadable; SDK 3 is the hard boundary.
        3
    } else {
        version.major + 1
    };
    format!(">={lower_major}.{lower_minor}.0, <{upper_major}.0.0")
}

fn sdk_minor_line_constraint(version: &str) -> Option<String> {
    let version = Version::parse(version.trim()).ok()?;
    Some(format!(
        ">={}.{}.0, <{}.{}.0",
        version.major,
        version.minor,
        version.major,
        version.minor + 1
    ))
}

fn normalize_constraint_literal(raw: &str) -> String {
    raw.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn abi_major_constraint_from_generated_minor_line(constraint: &str) -> Option<String> {
    let normalized = normalize_constraint_literal(constraint);
    let mut parts = normalized.split(", ");
    let lower = parts.next()?.strip_prefix(">=")?.trim();
    let upper = parts.next()?.strip_prefix('<')?.trim();
    if parts.next().is_some() {
        return None;
    }

    let lower = Version::parse(lower).ok()?;
    let upper = Version::parse(upper).ok()?;
    if !lower.pre.is_empty()
        || !lower.build.is_empty()
        || !upper.pre.is_empty()
        || !upper.build.is_empty()
        || lower.patch != 0
        || upper.patch != 0
        || lower.major != upper.major
        || upper.minor != lower.minor + 1
    {
        return None;
    }

    Some(legacy_sdk_constraint(&lower.to_string()))
}

pub const EXPORT_DESCRIBE: &str = "scryer_describe";
pub const EXPORT_VALIDATE_CONFIG: &str = "scryer_validate_config";
pub const EXPORT_INDEXER_SEARCH: &str = "scryer_indexer_search";
pub const EXPORT_INDEXER_ACTION: &str = "scryer_indexer_action";
pub const EXPORT_DOWNLOAD_ADD: &str = "scryer_download_add";
pub const EXPORT_DOWNLOAD_LIST_QUEUE: &str = "scryer_download_list_queue";
pub const EXPORT_DOWNLOAD_LIST_HISTORY: &str = "scryer_download_list_history";
pub const EXPORT_DOWNLOAD_LIST_COMPLETED: &str = "scryer_download_list_completed";
pub const EXPORT_DOWNLOAD_LIST_RECENT_COMPLETED: &str = "scryer_download_list_recent_completed";
pub const EXPORT_DOWNLOAD_CONTROL: &str = "scryer_download_control";
pub const EXPORT_DOWNLOAD_MARK_IMPORTED: &str = "scryer_download_mark_imported";
pub const EXPORT_DOWNLOAD_STATUS: &str = "scryer_download_status";
pub const EXPORT_DOWNLOAD_TEST_CONNECTION: &str = "scryer_download_test_connection";
pub const EXPORT_NOTIFICATION_SEND: &str = "scryer_notification_send";
pub const EXPORT_NOTIFICATION_ACTION: &str = "scryer_notification_action";
pub const EXPORT_SUBTITLE_SEARCH: &str = "scryer_subtitle_search";
pub const EXPORT_SUBTITLE_DOWNLOAD: &str = "scryer_subtitle_download";
pub const EXPORT_SUBTITLE_GENERATE: &str = "scryer_subtitle_generate";
pub const EXPORT_SUBSYNC_ALIGN: &str = "scryer_subsync_align";
pub const EXPORT_ARCHIVE_PROCESS: &str = "scryer_archive_process";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    Indexer,
    DownloadClient,
    Notification,
    SubtitleProvider,
    ArchiveExtractor,
    ListProvider,
}

impl PluginKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Indexer => "indexer",
            Self::DownloadClient => "download_client",
            Self::Notification => "notification",
            Self::SubtitleProvider => "subtitle_provider",
            Self::ArchiveExtractor => "archive_extractor",
            Self::ListProvider => "list_provider",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndexerSourceKind {
    #[default]
    Generic,
    Usenet,
    Torrent,
    Http,
}

impl IndexerSourceKind {
    pub fn plugin_type(self) -> &'static str {
        match self {
            Self::Generic => "indexer",
            Self::Usenet => "usenet_indexer",
            Self::Torrent => "torrent_indexer",
            Self::Http => "http_indexer",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDescriptor {
    pub id: String,
    pub name: String,
    pub version: String,
    pub sdk_version: String,
    #[serde(default)]
    pub sdk_constraint: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub socket_permissions: Vec<SocketPermission>,
    /// Installation-wide settings, independent of provider-instance fields.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<PluginSettingField>,
    pub provider: ProviderDescriptor,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginSettingField {
    #[serde(flatten)]
    pub field: ConfigFieldDef,
    #[serde(default)]
    pub sensitive: bool,
}

impl PluginDescriptor {
    pub fn kind(&self) -> PluginKind {
        match &self.provider {
            ProviderDescriptor::Indexer(_) => PluginKind::Indexer,
            ProviderDescriptor::DownloadClient(_) => PluginKind::DownloadClient,
            ProviderDescriptor::Notification(_) => PluginKind::Notification,
            ProviderDescriptor::Subtitle(_) => PluginKind::SubtitleProvider,
            ProviderDescriptor::ArchiveExtractor(_) => PluginKind::ArchiveExtractor,
            ProviderDescriptor::ListProvider(_) => PluginKind::ListProvider,
        }
    }

    pub fn plugin_type(&self) -> &'static str {
        match &self.provider {
            ProviderDescriptor::Indexer(indexer) => indexer.source_kind.plugin_type(),
            ProviderDescriptor::DownloadClient(_) => PluginKind::DownloadClient.as_str(),
            ProviderDescriptor::Notification(_) => PluginKind::Notification.as_str(),
            ProviderDescriptor::Subtitle(_) => PluginKind::SubtitleProvider.as_str(),
            ProviderDescriptor::ArchiveExtractor(_) => PluginKind::ArchiveExtractor.as_str(),
            ProviderDescriptor::ListProvider(_) => PluginKind::ListProvider.as_str(),
        }
    }

    /// Whether the plugin declares `host_held_payload`: it works on content the
    /// host keeps, and its world imports the interface that reaches it.
    pub fn host_held_payload(&self) -> bool {
        match &self.provider {
            ProviderDescriptor::Indexer(provider) => provider.capabilities.host_held_payload,
            ProviderDescriptor::DownloadClient(provider) => provider.capabilities.host_held_payload,
            ProviderDescriptor::Subtitle(provider) => provider.capabilities.host_held_payload,
            ProviderDescriptor::Notification(provider) => provider.capabilities.host_held_payload,
            ProviderDescriptor::ArchiveExtractor(provider) => {
                provider.capabilities.host_held_payload
            }
            ProviderDescriptor::ListProvider(provider) => provider.capabilities.host_held_payload,
        }
    }

    pub fn provider_type(&self) -> &str {
        match &self.provider {
            ProviderDescriptor::Indexer(provider) => provider.provider_type.as_str(),
            ProviderDescriptor::DownloadClient(provider) => provider.provider_type.as_str(),
            ProviderDescriptor::Notification(provider) => provider.provider_type.as_str(),
            ProviderDescriptor::Subtitle(provider) => provider.provider_type.as_str(),
            ProviderDescriptor::ArchiveExtractor(provider) => provider.provider_type.as_str(),
            ProviderDescriptor::ListProvider(provider) => provider.provider_type.as_str(),
        }
    }

    pub fn provider_aliases(&self) -> &[String] {
        match &self.provider {
            ProviderDescriptor::Indexer(provider) => provider.provider_aliases.as_slice(),
            ProviderDescriptor::DownloadClient(provider) => provider.provider_aliases.as_slice(),
            ProviderDescriptor::Notification(provider) => provider.provider_aliases.as_slice(),
            ProviderDescriptor::Subtitle(provider) => provider.provider_aliases.as_slice(),
            ProviderDescriptor::ArchiveExtractor(provider) => provider.provider_aliases.as_slice(),
            ProviderDescriptor::ListProvider(provider) => provider.provider_aliases.as_slice(),
        }
    }

    pub fn config_fields(&self) -> &[ConfigFieldDef] {
        match &self.provider {
            ProviderDescriptor::Indexer(provider) => provider.config_fields.as_slice(),
            ProviderDescriptor::DownloadClient(provider) => provider.config_fields.as_slice(),
            ProviderDescriptor::Notification(provider) => provider.config_fields.as_slice(),
            ProviderDescriptor::Subtitle(provider) => provider.config_fields.as_slice(),
            ProviderDescriptor::ArchiveExtractor(provider) => provider.config_fields.as_slice(),
            ProviderDescriptor::ListProvider(provider) => provider.config_fields.as_slice(),
        }
    }

    pub fn config_fields_mut(&mut self) -> &mut Vec<ConfigFieldDef> {
        match &mut self.provider {
            ProviderDescriptor::Indexer(provider) => &mut provider.config_fields,
            ProviderDescriptor::DownloadClient(provider) => &mut provider.config_fields,
            ProviderDescriptor::Notification(provider) => &mut provider.config_fields,
            ProviderDescriptor::Subtitle(provider) => &mut provider.config_fields,
            ProviderDescriptor::ArchiveExtractor(provider) => &mut provider.config_fields,
            ProviderDescriptor::ListProvider(provider) => &mut provider.config_fields,
        }
    }

    pub fn allowed_hosts(&self) -> &[String] {
        match &self.provider {
            ProviderDescriptor::Indexer(provider) => provider.allowed_hosts.as_slice(),
            ProviderDescriptor::DownloadClient(provider) => provider.allowed_hosts.as_slice(),
            ProviderDescriptor::Notification(provider) => provider.allowed_hosts.as_slice(),
            ProviderDescriptor::Subtitle(provider) => provider.allowed_hosts.as_slice(),
            ProviderDescriptor::ArchiveExtractor(provider) => provider.allowed_hosts.as_slice(),
            ProviderDescriptor::ListProvider(provider) => provider.allowed_hosts.as_slice(),
        }
    }

    pub fn default_base_url(&self) -> Option<&str> {
        match &self.provider {
            ProviderDescriptor::Indexer(provider) => provider
                .config_fields
                .iter()
                .find(|field| field.role == Some(ConfigFieldRole::ConnectionUrl))
                .and_then(|field| field.default_value.as_deref()),
            ProviderDescriptor::DownloadClient(provider) => provider.default_base_url.as_deref(),
            ProviderDescriptor::Notification(provider) => provider.default_base_url.as_deref(),
            ProviderDescriptor::Subtitle(provider) => provider.default_base_url.as_deref(),
            ProviderDescriptor::ArchiveExtractor(provider) => provider.default_base_url.as_deref(),
            ProviderDescriptor::ListProvider(provider) => provider.default_base_url.as_deref(),
        }
    }

    pub fn set_default_base_url(&mut self, value: Option<String>) {
        match &mut self.provider {
            ProviderDescriptor::Indexer(provider) => {
                if let Some(field) = provider
                    .config_fields
                    .iter_mut()
                    .find(|field| field.role == Some(ConfigFieldRole::ConnectionUrl))
                {
                    field.default_value = value;
                }
            }
            ProviderDescriptor::DownloadClient(provider) => provider.default_base_url = value,
            ProviderDescriptor::Notification(provider) => provider.default_base_url = value,
            ProviderDescriptor::Subtitle(provider) => provider.default_base_url = value,
            ProviderDescriptor::ArchiveExtractor(provider) => provider.default_base_url = value,
            ProviderDescriptor::ListProvider(provider) => provider.default_base_url = value,
        }
    }

    pub fn indexer(&self) -> Option<&IndexerDescriptor> {
        match &self.provider {
            ProviderDescriptor::Indexer(provider) => Some(provider),
            _ => None,
        }
    }

    pub fn notification(&self) -> Option<&NotificationDescriptor> {
        match &self.provider {
            ProviderDescriptor::Notification(provider) => Some(provider),
            _ => None,
        }
    }

    pub fn download_client(&self) -> Option<&DownloadClientDescriptor> {
        match &self.provider {
            ProviderDescriptor::DownloadClient(provider) => Some(provider),
            _ => None,
        }
    }

    pub fn subtitle(&self) -> Option<&SubtitleDescriptor> {
        match &self.provider {
            ProviderDescriptor::Subtitle(provider) => Some(provider),
            _ => None,
        }
    }

    pub fn archive_extractor(&self) -> Option<&ArchiveExtractorDescriptor> {
        match &self.provider {
            ProviderDescriptor::ArchiveExtractor(provider) => Some(provider),
            _ => None,
        }
    }

    pub fn list_provider(&self) -> Option<&ListProviderDescriptor> {
        match &self.provider {
            ProviderDescriptor::ListProvider(provider) => Some(provider),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProviderDescriptor {
    Indexer(IndexerDescriptor),
    DownloadClient(DownloadClientDescriptor),
    Notification(NotificationDescriptor),
    Subtitle(SubtitleDescriptor),
    ArchiveExtractor(ArchiveExtractorDescriptor),
    ListProvider(ListProviderDescriptor),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IndexerDescriptor {
    pub provider_type: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_aliases: Vec<String>,
    /// Provider-owned setup presets and runtime defaults. Hosts may resolve
    /// these rows for configured instances, but must not supply provider facts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_profiles: Vec<IndexerProviderProfile>,
    /// Version of the provider's search semantics. Hosts withhold convergence
    /// coverage when this is absent so legacy plugins cannot attest that an
    /// empty or truncated response is complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_semantics_version: Option<u32>,
    /// Optional component capability for accepting a complete strategy tier in
    /// one invocation. Its absence preserves the unary-search contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy_plan: Option<IndexerStrategyPlanCapability>,
    #[serde(default)]
    pub source_kind: IndexerSourceKind,
    #[serde(default)]
    pub capabilities: IndexerCapabilities,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scoring_policies: Vec<PluginScoringPolicy>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub config_fields: Vec<ConfigFieldDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_hosts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit_seconds: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IndexerStrategyPlanCapability {
    pub version: u32,
    pub max_parallel_strategies: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IndexerProviderProfile {
    pub schema_version: u32,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub legacy_provider_type_aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endpoint_aliases: Vec<IndexerProviderEndpointAlias>,
    pub runtime_profile: PluginProviderProfile,
    pub provenance_url: String,
    pub reviewed_on: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IndexerProviderEndpointAlias {
    pub url: String,
    pub status: IndexerProviderEndpointAliasStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndexerProviderEndpointAliasStatus {
    Compatible,
    Invalid,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DownloadClientDescriptor {
    pub provider_type: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub config_fields: Vec<ConfigFieldDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_hosts: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accepted_inputs: Vec<DownloadInputKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub isolation_modes: Vec<DownloadIsolationMode>,
    #[serde(default)]
    pub capabilities: DownloadClientCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct NotificationDescriptor {
    pub provider_type: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub config_fields: Vec<ConfigFieldDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_hosts: Vec<String>,
    #[serde(default)]
    pub capabilities: NotificationCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleDescriptor {
    pub provider_type: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub config_fields: Vec<ConfigFieldDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_hosts: Vec<String>,
    #[serde(default)]
    pub capabilities: SubtitleCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ArchiveExtractorDescriptor {
    pub provider_type: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub config_fields: Vec<ConfigFieldDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_hosts: Vec<String>,
    #[serde(default)]
    pub capabilities: ArchiveExtractorCapabilities,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ArchiveExtractorCapabilities {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<ArchivePluginFormat>,
    /// Enforces the caller's `limits` envelope while extracting and staging.
    #[serde(default)]
    pub enforced_limits: bool,
    /// The plugin's component imports `scryer:payload/held@1.0.0`. An extractor
    /// has its archive and its output in preopened directories, so the host has
    /// nothing to hold for it: every call of the interface answers
    /// `not-available`.
    ///
    /// Requires the `scryer:archive/archive-extractor@1.2.0` world and an SDK of
    /// at least 3.24.0 on both sides. Added in SDK 3.24.0.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub host_held_payload: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArchivePluginFormat {
    Rar,
    Zip,
    #[serde(rename = "7z")]
    SevenZip,
    Xz,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginScoringPolicy {
    pub name: String,
    pub rego_source: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_facets: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn serialize_ordered_string_map<S, T>(
    map: &HashMap<String, T>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Serialize,
{
    let ordered = map.iter().collect::<BTreeMap<_, _>>();
    ordered.serialize(serializer)
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct IndexerCapabilities {
    /// Accepts exact Nab operations and explicit recent-feed paging on raw
    /// requests. Older components must not silently reinterpret those fields.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub raw_nab_search: bool,
    /// Resolve instance-specific HTTP origins before any ordinary operation.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub resolve_network_endpoints: bool,
    #[serde(default = "default_true")]
    pub rss: bool,
    #[serde(default, serialize_with = "serialize_ordered_string_map")]
    pub supported_ids: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub deduplicates_aliases: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_param: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_param: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_param: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_query_facets: Vec<String>,
    #[serde(default)]
    pub search: bool,
    #[serde(default)]
    pub imdb_search: bool,
    #[serde(default)]
    pub tvdb_search: bool,
    #[serde(default)]
    pub anidb_search: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protocols: Vec<IndexerProtocol>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feed_modes: Vec<IndexerFeedMode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub search_inputs: Vec<IndexerSearchInput>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_external_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_model: Option<IndexerCategoryModel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<IndexerLimitCapabilities>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent: Option<IndexerTorrentCapabilities>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_features: Option<IndexerResponseFeatures>,
    /// Declared by indexers whose `protocols` include `Http`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<IndexerHttpCapabilities>,
    /// The plugin answers the reserved
    /// [`CONFIG_FIELDS_ACTION`](crate::command::CONFIG_FIELDS_ACTION) action
    /// with config fields that depend on the values entered so far. Absent
    /// keeps the static `config_fields` list as the whole form, and a host
    /// older than SDK 3.18 ignores it the same way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamic_config_fields: Option<DynamicConfigFieldsCapability>,
    /// The plugin leaves what a `grab` or a sign-in challenge fetches on the
    /// host, through the `scryer:payload/held` import, and names it in the
    /// reply (`held_body`, `heldImage`). Needs SDK 3.24 on both sides, and an
    /// `sdk_constraint` that starts there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub host_held_payload: bool,
}

/// Opt-in to config fields that depend on the values the operator has
/// entered so far, such as the settings of a selected tracker definition.
///
/// The host asks the plugin through the reserved
/// [`CONFIG_FIELDS_ACTION`](crate::command::CONFIG_FIELDS_ACTION) action,
/// sending the current values of `trigger_keys` only. The answer must be a
/// pure function of those values: the host caches it per plugin version and
/// trigger values, and re-asks only when a trigger value changes. Values the
/// operator types into dynamic fields are stored as ordinary config entries
/// keyed by the field key, exactly like static fields.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct DynamicConfigFieldsCapability {
    /// Keys of static `config_fields` whose values decide the dynamic
    /// fields. Must be non-empty; keys that do not name a static field are
    /// ignored by the host.
    pub trigger_keys: Vec<String>,
}

/// What an HTTP-family indexer's releases offer, so Scryer can tell before
/// any search whether a download client can take them.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct IndexerHttpCapabilities {
    /// Every transport this indexer's releases may offer. An indexer that
    /// only ever emits provider pages lists just `provider_page`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transports: Vec<HttpTransport>,
    /// Provider slugs this indexer emits in `PluginHttpRelease.provider`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub providers: Vec<String>,
}

impl Default for IndexerCapabilities {
    fn default() -> Self {
        Self {
            raw_nab_search: false,
            resolve_network_endpoints: false,
            rss: true,
            supported_ids: HashMap::new(),
            deduplicates_aliases: false,
            season_param: None,
            episode_param: None,
            query_param: None,
            supported_query_facets: Vec::new(),
            search: false,
            imdb_search: false,
            tvdb_search: false,
            anidb_search: false,
            protocols: Vec::new(),
            feed_modes: Vec::new(),
            search_inputs: Vec::new(),
            supported_external_ids: Vec::new(),
            category_model: None,
            limits: None,
            torrent: None,
            response_features: None,
            http: None,
            dynamic_config_fields: None,
            host_held_payload: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct NotificationCapabilities {
    #[serde(default)]
    pub supports_rich_text: bool,
    #[serde(default)]
    pub supports_images: bool,
    #[serde(default)]
    pub supports_test: bool,
    #[serde(default)]
    pub supports_batch: bool,
    #[serde(default)]
    pub supports_coalescing: bool,
    #[serde(default)]
    pub requires_host_filesystem: bool,
    #[serde(default)]
    pub requires_host_process: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delivery_modes: Vec<NotificationDeliveryMode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub payload_formats: Vec<NotificationPayloadFormat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_events: Vec<NotificationEventType>,
    #[serde(default)]
    pub event_options: NotificationEventOptions,
    /// The plugin keeps HTTP bodies on the host while it sends a notification: it
    /// can fetch a picture and send it on as part of another request through the
    /// `scryer:payload/held@1.0.0` import. Requests and replies are unchanged.
    ///
    /// Requires the `scryer:notification/notification@1.1.0` world and an SDK of
    /// at least 3.24.0 on both sides. Added in SDK 3.24.0.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub host_held_payload: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct DownloadClientCapabilities {
    #[serde(default)]
    pub category_scoped_feedback: bool,
    #[serde(default)]
    pub pause: bool,
    #[serde(default)]
    pub resume: bool,
    #[serde(default)]
    pub remove: bool,
    #[serde(default)]
    pub remove_with_data: bool,
    #[serde(default)]
    pub mark_imported: bool,
    #[serde(default)]
    pub mark_imported_non_destructive: bool,
    #[serde(default)]
    pub prepare_for_import: bool,
    #[serde(default)]
    pub client_status: bool,
    #[serde(default)]
    pub queue_priority: bool,
    #[serde(default)]
    pub seed_limits: bool,
    #[serde(default)]
    pub start_paused: bool,
    #[serde(default)]
    pub force_start: bool,
    #[serde(default)]
    pub per_download_directory: bool,
    #[serde(default)]
    pub host_fs_required: bool,
    #[serde(default)]
    pub test_connection: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent: Option<DownloadTorrentCapabilities>,
    /// Present only for clients that accept `DownloadInputKind::HttpResource`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<DownloadHttpCapabilities>,
    /// The client takes torrent and NZB bytes from the host instead of from
    /// the add request. Such an add arrives with
    /// `PluginDownloadSource.torrent_bytes_base64` and `nzb_bytes_base64`
    /// absent, and the bytes are reached through the
    /// `scryer:download-client/payload@1.1.0` import.
    ///
    /// Requires the `scryer:download-client/download-client@1.1.0` world and an
    /// SDK of at least 3.24.0 on both sides. Added in SDK 3.24.0.
    #[serde(default)]
    pub host_held_payload: bool,
}

/// What an HTTP-family download client can take from a `PluginHttpRelease`.
///
/// Scryer routes an `Http` release to a client only when at least one of the
/// release's offered transports is in `transports`, so a client that cannot
/// drive a provider page must not list `provider_page`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DownloadHttpCapabilities {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transports: Vec<HttpTransport>,
    /// Providers this client is limited to. Empty means any provider.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub providers: Vec<String>,
    /// The client can combine separate audio and video resources itself.
    #[serde(default)]
    pub muxes_separate_tracks: bool,
    /// The client writes subtitle sidecars next to the media file and
    /// reports them in `PluginCompletedDownload.subtitle_paths`.
    #[serde(default)]
    pub writes_subtitle_sidecars: bool,
    /// Completed downloads carry exact `content_paths`, so the host never has
    /// to scan the destination directory.
    #[serde(default)]
    pub reports_final_paths: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct DownloadTorrentCapabilities {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_sources: Vec<DownloadInputKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preferred_sources: Vec<DownloadInputKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub isolation_modes: Vec<DownloadIsolationMode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub post_import_isolation_modes: Vec<DownloadIsolationMode>,
    #[serde(default)]
    pub supports_seed_ratio_limit: bool,
    #[serde(default)]
    pub supports_seed_time_limit: bool,
    #[serde(default)]
    pub removes_on_seed_limit: bool,
    #[serde(default)]
    pub supports_start_paused: bool,
    #[serde(default)]
    pub supports_stopped: bool,
    #[serde(default)]
    pub supports_force_start: bool,
    #[serde(default)]
    pub supports_queue_placement: bool,
    #[serde(default)]
    pub supports_priority_hint: bool,
    #[serde(default)]
    pub supports_sequential_download: bool,
    #[serde(default)]
    pub supports_first_last_piece_priority: bool,
    #[serde(default)]
    pub supports_content_layout: bool,
    #[serde(default)]
    pub supports_skip_checking: bool,
    #[serde(default)]
    pub supports_auto_management: bool,
    #[serde(default)]
    pub supports_safe_seeding: bool,
    #[serde(default)]
    pub supports_anonymity_hops: bool,
    #[serde(default)]
    pub supports_selected_files: bool,
    #[serde(default)]
    pub supports_post_import_isolation: bool,
    #[serde(default)]
    pub reports_content_paths: bool,
    #[serde(default)]
    pub reports_metadata_only: bool,
    #[serde(default)]
    pub host_fs_required: bool,
    #[serde(default)]
    pub client_id_may_differ_from_info_hash: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleProviderMode {
    #[default]
    Catalog,
    Generator,
    Sync,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleCapabilities {
    pub mode: SubtitleProviderMode,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_media_kinds: Vec<SubtitleQueryMediaKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recommended_facets: Vec<String>,
    #[serde(default)]
    pub supports_hash_lookup: bool,
    #[serde(default)]
    pub supports_forced: bool,
    #[serde(default)]
    pub supports_hearing_impaired: bool,
    #[serde(default)]
    pub supports_ai_translated: bool,
    #[serde(default)]
    pub supports_machine_translated: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync: Option<SubtitleSyncCapabilities>,
    /// What a generator consumes. Empty means a media file, which is what
    /// every generator before SDK 3.23.0 takes. The host never hands a
    /// generator an input of a kind it does not list here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generator_inputs: Vec<SubtitleGeneratorInputKind>,
    /// The image subtitle codecs a generator that lists
    /// [`SubtitleGeneratorInputKind::ImageSubtitleStream`] reads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub image_subtitle_codecs: Vec<SubtitleImageCodec>,
    /// Files the host fetches once, verifies, caches and stages read-only for
    /// a generate call, such as recognition models. The host stages only the
    /// resources that serve the request's language and lists them in
    /// [`SubtitlePluginGenerateRequest::resources`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub generator_resources: Vec<PluginResource>,
    /// The plugin answers [`command::PluginSubtitleCommand::Cleanup`]: it
    /// repairs recognition errors in a text subtitle. Added in SDK 3.23.0.
    #[serde(default)]
    pub supports_text_cleanup: bool,
    /// The languages cleanup has rules for, in the codes subtitle search uses
    /// (see [`SubtitlePluginSearchRequest::languages`]). Empty with
    /// `supports_text_cleanup` means the plugin takes any language.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_cleanup_languages: Vec<String>,
    /// The plugin leaves subtitle content on the host: `download`, `generate`
    /// and `cleanup` name it in `held_content` instead of carrying it in
    /// base64, and cleanup receives its input the same way. The content is
    /// reached through the `scryer:payload/held@1.0.0` import.
    ///
    /// Requires the `scryer:subtitle/subtitle-provider@1.2.0` world and an SDK
    /// of at least 3.24.0 on both sides. Added in SDK 3.24.0.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub host_held_payload: bool,
}

impl SubtitleCapabilities {
    /// The input kinds a generator takes, with the pre-3.23 default applied.
    pub fn generator_input_kinds(&self) -> Vec<SubtitleGeneratorInputKind> {
        if self.generator_inputs.is_empty() {
            vec![SubtitleGeneratorInputKind::MediaFile]
        } else {
            self.generator_inputs.clone()
        }
    }

    /// Whether a generator takes an image subtitle stream in `codec`.
    pub fn generates_from_image_codec(&self, codec: SubtitleImageCodec) -> bool {
        self.generator_inputs
            .contains(&SubtitleGeneratorInputKind::ImageSubtitleStream)
            && self.image_subtitle_codecs.contains(&codec)
    }
}

/// What a subtitle generator reads. Added in SDK 3.23.0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleGeneratorInputKind {
    /// A video or audio file, for example for speech recognition.
    #[default]
    MediaFile,
    /// One image subtitle track, extracted by the host into its codec's own
    /// stream format (see [`SubtitleImageCodec`]).
    ImageSubtitleStream,
}

/// An image subtitle codec a generator can read. Added in SDK 3.23.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleImageCodec {
    /// Blu-ray Presentation Graphic Stream, staged as a `.sup` file: the
    /// track's segments, each with its `PG` header and 90 kHz timestamps.
    Pgs,
    /// DVD subpictures. Staged as a packet stream: repeated records of an
    /// 8-byte big-endian presentation time in milliseconds, a 4-byte
    /// big-endian length and that many bytes of one complete SPU packet (with
    /// its control sequences). The track's `.idx`-style header text (palette,
    /// frame size) is staged beside it and named by
    /// [`SubtitleGeneratorInputRef::codec_header_path`].
    Vobsub,
    /// DVB subtitles (ETSI EN 300 743). Declared for later use; no host stages
    /// this codec yet.
    DvbSubtitle,
}

/// A file a plugin needs the host to fetch and cache for it. Added in SDK
/// 3.23.0.
///
/// The host downloads `url` once into a cache it owns, refuses it unless its
/// size is `size_bytes` and its BLAKE3 hash is `blake3`, and only then stages
/// it read-only for the plugin. A changed file needs a new `id` or hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginResource {
    /// Stable name, unique within the plugin: lowercase ASCII letters, digits,
    /// `.`, `_` and `-`, at most 64 characters. The staged file takes this
    /// name.
    pub id: String,
    /// Where the host fetches the file. `https` only.
    pub url: String,
    /// The file's BLAKE3 hash, 64 lowercase hex characters.
    pub blake3: String,
    /// The file's exact size in bytes.
    pub size_bytes: u64,
    /// The languages this resource serves, in the codes subtitle search uses:
    /// three-letter ISO 639-2/T where one exists (`eng`, `fra`, `deu`), plus
    /// Scryer's own `pob`, `zht` and `ea`. Empty means every request needs it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
}

/// The largest resource a plugin may declare: 4 GiB.
pub const MAX_PLUGIN_RESOURCE_BYTES: u64 = 4 * 1024 * 1024 * 1024;
/// The most resources one plugin may declare.
pub const MAX_PLUGIN_RESOURCES: usize = 512;

/// Why a declared [`PluginResource`] is not acceptable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginResourceIssue {
    InvalidId,
    DuplicateId,
    TooMany,
    UrlNotHttps,
    InvalidBlake3,
    InvalidSize,
    InvalidLanguage,
}

impl PluginResource {
    /// Checks one declaration on its own.
    pub fn validate(&self) -> Result<(), PluginResourceIssue> {
        let id_ok = !self.id.is_empty()
            && self.id.len() <= 64
            && self.id != "."
            && self.id != ".."
            && self.id.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
            });
        if !id_ok {
            return Err(PluginResourceIssue::InvalidId);
        }
        let url = self.url.trim();
        if url != self.url
            || !url.starts_with("https://")
            || url.len() <= "https://".len()
            || url.len() > 2048
        {
            return Err(PluginResourceIssue::UrlNotHttps);
        }
        if self.blake3.len() != 64
            || !self
                .blake3
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(PluginResourceIssue::InvalidBlake3);
        }
        if self.size_bytes == 0 || self.size_bytes > MAX_PLUGIN_RESOURCE_BYTES {
            return Err(PluginResourceIssue::InvalidSize);
        }
        if self.languages.iter().any(|language| {
            language.is_empty()
                || language.len() > 16
                || !language
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }) {
            return Err(PluginResourceIssue::InvalidLanguage);
        }
        Ok(())
    }

    /// Whether this resource serves a request in `language`, a code as
    /// subtitle search uses it.
    pub fn serves_language(&self, language: &str) -> bool {
        self.languages.is_empty()
            || self
                .languages
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(language))
    }
}

/// Checks a plugin's whole resource list: each entry, the count and that ids
/// are unique.
pub fn validate_plugin_resources(
    resources: &[PluginResource],
) -> Result<(), (usize, PluginResourceIssue)> {
    if resources.len() > MAX_PLUGIN_RESOURCES {
        return Err((MAX_PLUGIN_RESOURCES, PluginResourceIssue::TooMany));
    }
    let mut seen = std::collections::HashSet::with_capacity(resources.len());
    for (index, resource) in resources.iter().enumerate() {
        resource.validate().map_err(|issue| (index, issue))?;
        if !seen.insert(resource.id.as_str()) {
            return Err((index, PluginResourceIssue::DuplicateId));
        }
    }
    Ok(())
}

/// A resource the host staged for one call. Added in SDK 3.23.0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StagedPluginResource {
    /// The [`PluginResource::id`] it was declared with.
    pub id: String,
    /// Where the plugin reads it, in the guest's `/`-separated spelling.
    pub path: PathBuf,
    pub size_bytes: u64,
    pub blake3: String,
}

/// The subtitle track a generator input came from. Added in SDK 3.23.0.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleGeneratorTrack {
    /// The track's language tag as stored in the container, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The track's title as stored in the container, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub forced: bool,
    #[serde(default)]
    pub hearing_impaired: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncCapabilities {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backend: Option<String>,
    #[serde(default)]
    pub decode_status: SubtitleSyncDecodeStatus,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_codecs: Vec<SubtitleSyncAudioCodec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decoded_codecs: Vec<SubtitleSyncAudioCodec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_codecs: Vec<SubtitleSyncAudioCodec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_sample_format: Option<String>,
    #[serde(default)]
    pub supports_mono_mixdown: bool,
    #[serde(default)]
    pub command_model: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub operations: Vec<SubtitleSyncOperation>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleSyncDecodeStatus {
    #[default]
    Unknown,
    Complete,
    Partial,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleSyncOperation {
    Align,
    Probe,
    DecodeWindow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldType {
    #[default]
    String,
    #[serde(alias = "secret")]
    Password,
    Multiline,
    Bool,
    Select,
    /// Enumerated selection rendered with a filter box. Same `options` payload
    /// as `Select`; declare it when the list is long enough that scanning it
    /// unaided is the wrong ask.
    FilteredSelect,
    Number,
    Path,
    Tag,
    /// Read-only guidance for the operator, not a setting: the form shows the
    /// `label` and `help_text` as plain text, never an input, and no value is
    /// ever saved under its key. It is never required and carries no default
    /// or options. Added in SDK 3.19.0; a host on an older SDK cannot read it,
    /// so declare it only from a plugin whose SDK constraint requires 3.19.
    Info,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldValueSource {
    #[default]
    User,
    HostBinding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldRole {
    ConnectionUrl,
    /// The field that takes the operator's answer to the image challenge the
    /// plugin's sign-in asks for. While this field is shown, the host asks the
    /// plugin for the challenge through the
    /// [`LOGIN_CHALLENGE_ACTION`](crate::command::LOGIN_CHALLENGE_ACTION)
    /// action and shows the image beside it. Declare it on at most one static
    /// field. Added in SDK 3.19.0; a host on an older SDK cannot read it.
    LoginChallengeAnswer,
}

/// What a download-client plugin may do inside the folder a
/// [`ConfigFieldType::Path`] field names.
///
/// The host opens the folder saved in that field, and only that folder, to the
/// plugin at the same path, so the plugin reaches it with ordinary file calls.
/// Nothing above or beside it becomes reachable. Added in SDK 3.22.0; a host on
/// an older SDK ignores it and the plugin reaches no folder, as before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFolderAccess {
    /// The plugin may list and read the folder.
    Read,
    /// The plugin may also create, change and delete entries in the folder.
    ReadWrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub enum PluginHostBindingId {
    #[serde(rename = "smg.opensubtitles_api_key")]
    SmgOpenSubtitlesApiKey,
}

impl PluginHostBindingId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SmgOpenSubtitlesApiKey => "smg.opensubtitles_api_key",
        }
    }
}

/// How a [`FieldCondition`] compares another field's value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOp {
    #[default]
    Eq,
    Ne,
    In,
    NotIn,
    /// Holds when the referenced field has a non-blank value. Ignores `values`.
    NonEmpty,
}

/// A predicate over another configuration field's current value.
///
/// The host evaluates these, so the operator set is closed rather than an
/// expression language: a plugin declares what it depends on, it does not run
/// logic in the form.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct FieldCondition {
    /// Key of the field whose value is tested.
    pub key: String,
    pub op: ConditionOp,
    /// Values compared against. `eq`/`ne` use the first, `in`/`not_in` the
    /// whole set, and `non_empty` ignores it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct ConfigFieldDef {
    pub key: String,
    pub label: String,
    pub field_type: ConfigFieldType,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_value: Option<String>,
    #[serde(default)]
    pub value_source: ConfigFieldValueSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<ConfigFieldRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_binding: Option<PluginHostBindingId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<ConfigFieldOption>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help_text: Option<String>,
    /// Shown only while this holds. `None` means always shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_when: Option<FieldCondition>,
    /// Required while this holds, in addition to `required`. A field hidden by
    /// `visible_when` is never required, whatever this says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_when: Option<FieldCondition>,
    /// Placed behind the form's advanced disclosure rather than shown up front.
    #[serde(default)]
    pub advanced: bool,
    /// Asks the host to open the folder this field names to the plugin. Read
    /// only on a [`ConfigFieldType::Path`] field of a download-client plugin;
    /// anywhere else the host grants nothing. `None` grants nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_access: Option<ConfigFolderAccess>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct ConfigFieldOption {
    pub value: String,
    pub label: String,
    /// Config values supplied by this option when the corresponding stored
    /// values are absent. Explicit configuration remains authoritative.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub config_overrides: BTreeMap<String, String>,
}

/// What kind of failure a plugin is reporting.
///
/// The code is open: any snake_case string is a valid code. A plugin can start
/// reporting a new kind of failure — say `invalid_username_password` — by
/// returning `PluginErrorCode::from("invalid_username_password")`, with no SDK
/// release; the host carries it through unchanged and clients key on it. Once
/// a released plugin sends a code, that code is API: keep its meaning and its
/// spelling. Use lower-case ASCII letters, digits, and underscores.
///
/// The seven named variants are the well-known codes the host itself acts on
/// (retry, reconnect, fall back). They are frozen: a new code is an
/// [`PluginErrorCode::Other`] string, never a new variant. Hosts treat a code
/// they do not know like [`PluginErrorCode::Permanent`] — not retried, shown to
/// the operator.
///
/// On JSON every code is its bare string (`"auth_failed"`). On binary formats
/// such as the postcard host-call transport the well-known codes keep the
/// variant encoding guests built before codes were open decode, and any other
/// code is the next variant carrying its string. Compare codes with `==` or
/// [`PluginErrorCode::as_str`]: `Other("auth_failed")` equals `AuthFailed`.
#[derive(Clone)]
pub enum PluginErrorCode {
    InvalidConfig,
    AuthFailed,
    RateLimited,
    UpstreamUnavailable,
    Unsupported,
    Temporary,
    Permanent,
    /// Any code beyond the well-known seven.
    Other(String),
}

impl PluginErrorCode {
    /// The well-known codes, in wire order.
    pub const KNOWN: [Self; 7] = [
        Self::InvalidConfig,
        Self::AuthFailed,
        Self::RateLimited,
        Self::UpstreamUnavailable,
        Self::Unsupported,
        Self::Temporary,
        Self::Permanent,
    ];

    /// The code's wire string.
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidConfig => "invalid_config",
            Self::AuthFailed => "auth_failed",
            Self::RateLimited => "rate_limited",
            Self::UpstreamUnavailable => "upstream_unavailable",
            Self::Unsupported => "unsupported",
            Self::Temporary => "temporary",
            Self::Permanent => "permanent",
            Self::Other(code) => code,
        }
    }

    /// Whether this is one of the seven well-known codes, however it was
    /// spelled.
    pub fn is_known(&self) -> bool {
        !matches!(self.normalized(), Self::Other(_))
    }

    /// The well-known variant for a well-known string, else `self`.
    fn normalized(&self) -> Self {
        match self {
            Self::Other(code) => Self::from(code.as_str()),
            known => known.clone(),
        }
    }

    fn variant_name(&self) -> Option<&'static str> {
        Some(match self.normalized() {
            Self::InvalidConfig => "InvalidConfig",
            Self::AuthFailed => "AuthFailed",
            Self::RateLimited => "RateLimited",
            Self::UpstreamUnavailable => "UpstreamUnavailable",
            Self::Unsupported => "Unsupported",
            Self::Temporary => "Temporary",
            Self::Permanent => "Permanent",
            Self::Other(_) => return None,
        })
    }
}

impl From<&str> for PluginErrorCode {
    fn from(code: &str) -> Self {
        Self::KNOWN
            .into_iter()
            .find(|known| known.as_str() == code)
            .unwrap_or_else(|| Self::Other(code.to_string()))
    }
}

impl From<String> for PluginErrorCode {
    fn from(code: String) -> Self {
        match Self::from(code.as_str()) {
            Self::Other(_) => Self::Other(code),
            known => known,
        }
    }
}

impl PartialEq for PluginErrorCode {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for PluginErrorCode {}

impl std::hash::Hash for PluginErrorCode {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl std::fmt::Display for PluginErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Well-known codes print as their variant name, as they always have in logs;
/// any other code prints as its string.
impl std::fmt::Debug for PluginErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.variant_name() {
            Some(name) => f.write_str(name),
            None => f.write_str(self.as_str()),
        }
    }
}

/// The binary-format shape: the variant layout `PluginErrorCode` had as a
/// closed enum, plus one trailing variant for every other code.
#[derive(Serialize, Deserialize)]
enum PluginErrorCodeWire {
    InvalidConfig,
    AuthFailed,
    RateLimited,
    UpstreamUnavailable,
    Unsupported,
    Temporary,
    Permanent,
    Other(String),
}

impl Serialize for PluginErrorCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            return serializer.serialize_str(self.as_str());
        }
        let wire = match self.normalized() {
            Self::InvalidConfig => PluginErrorCodeWire::InvalidConfig,
            Self::AuthFailed => PluginErrorCodeWire::AuthFailed,
            Self::RateLimited => PluginErrorCodeWire::RateLimited,
            Self::UpstreamUnavailable => PluginErrorCodeWire::UpstreamUnavailable,
            Self::Unsupported => PluginErrorCodeWire::Unsupported,
            Self::Temporary => PluginErrorCodeWire::Temporary,
            Self::Permanent => PluginErrorCodeWire::Permanent,
            Self::Other(code) => PluginErrorCodeWire::Other(code),
        };
        wire.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PluginErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            return String::deserialize(deserializer).map(Self::from);
        }
        Ok(match PluginErrorCodeWire::deserialize(deserializer)? {
            PluginErrorCodeWire::InvalidConfig => Self::InvalidConfig,
            PluginErrorCodeWire::AuthFailed => Self::AuthFailed,
            PluginErrorCodeWire::RateLimited => Self::RateLimited,
            PluginErrorCodeWire::UpstreamUnavailable => Self::UpstreamUnavailable,
            PluginErrorCodeWire::Unsupported => Self::Unsupported,
            PluginErrorCodeWire::Temporary => Self::Temporary,
            PluginErrorCodeWire::Permanent => Self::Permanent,
            PluginErrorCodeWire::Other(code) => Self::from(code),
        })
    }
}

impl JsonSchema for PluginErrorCode {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PluginErrorCode".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "What kind of failure a plugin is reporting. Open: any snake_case code is valid, and a code is API once a released plugin sends it. The well-known codes are listed in `examples`; hosts treat any other code like `permanent`.",
            "pattern": "^[a-z0-9_]+$",
            "examples": [
                "invalid_config",
                "auth_failed",
                "rate_limited",
                "upstream_unavailable",
                "unsupported",
                "temporary",
                "permanent"
            ]
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndexerSearchIncompleteReason {
    UpstreamFailure,
    RateLimited,
    MalformedContent,
    PageCeilingReached,
    FanoutBranchFailed,
    SaturatedPartition,
    Unattested,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndexerSearchInvalidResponseKind {
    UnexpectedContentType,
    InvalidRoot,
    MalformedBody,
    TruncatedBody,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum IndexerSearchPluginError {
    PartialResults {
        response: Box<PluginSearchResponse>,
        reason: IndexerSearchIncompleteReason,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry_after_seconds: Option<i64>,
    },
    Deferred {
        reason: IndexerSearchIncompleteReason,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry_after_seconds: Option<i64>,
    },
    InvalidResponse {
        kind: IndexerSearchInvalidResponseKind,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum PluginErrorDetails {
    IndexerSearch(IndexerSearchPluginError),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginError {
    pub code: PluginErrorCode,
    pub public_message: String,
    // No `skip_serializing_if` on the optional fields: this type also crosses
    // the host-call transport as postcard, which is not self-describing —
    // skipping a `None` writes fewer fields than the derived deserializer
    // reads, so a natural in-band `Unsupported` answer would be undecodable by
    // the guest. `default` keeps old JSON documents (which omitted the fields)
    // deserializing.
    #[serde(default)]
    pub debug_message: Option<String>,
    #[serde(default)]
    pub retry_after_seconds: Option<i64>,
    #[serde(default)]
    pub details: Option<PluginErrorDetails>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginResult<T> {
    Ok(T),
    Err(PluginError),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ArchivePluginProcessRequest {
    pub operation: ArchivePluginOperation,
}

/// Optional top-level `limits` envelope on an archive process request. Hosts
/// require the matching capability before relying on these limits. Zero is a
/// zero budget, never an alias for unlimited. Scratch and output are separate.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub struct ArchiveExtractionLimits {
    pub max_input_bytes: u64,
    pub max_output_bytes: u64,
    pub max_entries: u64,
    pub max_directories: u64,
    pub max_scratch_bytes: u64,
}

impl Default for ArchiveExtractionLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 2 * 1024 * 1024 * 1024 * 1024,
            max_output_bytes: 2 * 1024 * 1024 * 1024 * 1024,
            max_entries: 20_000,
            max_directories: 20_000,
            max_scratch_bytes: 2 * 1024 * 1024 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
// PAR2 recovery is deliberately absent here. Verifying and repairing a PAR2 set
// is plugin-internal and data-driven: an extractor scans the source directory it
// is given, notices the `.par2` files, and repairs before extracting as part of
// processing. The host neither orchestrates nor observes it, so it is not an
// operation on this enum.
pub enum ArchivePluginOperation {
    Inspect {
        source_dir: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        archive_path: Option<String>,
    },
    ExtractArchive {
        archive_path: String,
        output_dir: String,
        format: ArchivePluginFormat,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        password: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ArchivePluginProcessResponse {
    pub status: ArchivePluginStatus,
    /// Actual source-relative files superseded by successfully placed plain media.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaced_source_paths: Vec<String>,
    /// Source-relative recovery metadata already handled by this invocation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processed_recovery_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<ArchivePluginExtractedFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expanded_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copied_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staged_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArchivePluginStatus {
    Ok,
    UnsupportedFormat,
    PasswordRequired,
    PasswordInvalid,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ArchivePluginExtractedFile {
    pub relative_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DownloadInputKind {
    Nzb,
    NzbUrl,
    TorrentFile,
    TorrentUrl,
    TorrentBytes,
    MagnetUri,
    /// An HTTP-family release; the payload is `PluginDownloadSource.http`.
    HttpResource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DownloadIsolationMode {
    Category,
    Tag,
    Label,
    View,
    Directory,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadIsolation {
    pub mode: DownloadIsolationMode,
    pub value: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginTorrentInitialState {
    #[default]
    Default,
    Started,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginTorrentQueuePlacement {
    #[default]
    Default,
    First,
    Last,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginTorrentContentLayout {
    #[default]
    Default,
    Original,
    Subfolder,
    NoSubfolder,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginDownloadOutputKind {
    File,
    Directory,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DownloadItemState {
    Queued,
    Downloading,
    Verifying,
    Repairing,
    Extracting,
    Paused,
    Completed,
    ImportPending,
    Failed,
    Error,
    Warning,
    Seeding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DownloadControlAction {
    Pause,
    Resume,
    Remove,
    ForceStart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NotificationEventType {
    Grab,
    Download,
    Upgrade,
    ImportComplete,
    ImportRejected,
    Rename,
    TitleAdded,
    TitleDeleted,
    FileDeleted,
    FileDeletedForUpgrade,
    FileRestored,
    PostProcessingCompleted,
    SubtitleDownloaded,
    SubtitleSearchFailed,
    MediaRequestSubmitted,
    MediaRequestApproved,
    MediaRequestRejected,
    MediaRequestCanceled,
    HealthIssue,
    HealthRestored,
    ApplicationUpdate,
    ManualInteractionRequired,
    TitleMoved,
    ListTitleAdded,
    ListRequestSubmitted,
    ListItemHeld,
    ListTitleLeft,
    ListSyncFailed,
    ListUnfollowed,
    LifecycleRuleNotified,
    Test,
}

impl NotificationEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Grab => "grab",
            Self::Download => "download",
            Self::Upgrade => "upgrade",
            Self::ImportComplete => "import_complete",
            Self::ImportRejected => "import_rejected",
            Self::Rename => "rename",
            Self::TitleAdded => "title_added",
            Self::TitleDeleted => "title_deleted",
            Self::FileDeleted => "file_deleted",
            Self::FileDeletedForUpgrade => "file_deleted_for_upgrade",
            Self::FileRestored => "file_restored",
            Self::PostProcessingCompleted => "post_processing_completed",
            Self::SubtitleDownloaded => "subtitle_downloaded",
            Self::SubtitleSearchFailed => "subtitle_search_failed",
            Self::MediaRequestSubmitted => "media_request_submitted",
            Self::MediaRequestApproved => "media_request_approved",
            Self::MediaRequestRejected => "media_request_rejected",
            Self::MediaRequestCanceled => "media_request_canceled",
            Self::HealthIssue => "health_issue",
            Self::HealthRestored => "health_restored",
            Self::ApplicationUpdate => "application_update",
            Self::ManualInteractionRequired => "manual_interaction_required",
            Self::TitleMoved => "title_moved",
            Self::ListTitleAdded => "list_title_added",
            Self::ListRequestSubmitted => "list_request_submitted",
            Self::ListItemHeld => "list_item_held",
            Self::ListTitleLeft => "list_title_left",
            Self::ListSyncFailed => "list_sync_failed",
            Self::ListUnfollowed => "list_unfollowed",
            Self::LifecycleRuleNotified => "lifecycle_rule_notified",
            Self::Test => "test",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleValidateConfigStatus {
    Valid,
    InvalidConfig,
    AuthFailed,
    RateLimited,
    Unreachable,
    Unsupported,
    MissingHostBinding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleMatchHintKind {
    Hash,
    ImdbId,
    SeriesImdbId,
    ExternalId,
    AbsoluteEpisode,
    Release,
    Title,
    SeasonEpisode,
    Language,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleMatchHint {
    pub kind: SubtitleMatchHintKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleQueryMediaKind {
    Movie,
    Episode,
}

/// The anime community entry (one AniList/AniDB/MAL entry, usually a single
/// cour) that the requested episode belongs to.
///
/// Community entries number their episodes from 1 on their own, so an episode
/// that TVDB files as season 2 episode 1 may be episode 59 of one long entry,
/// or episode 1 of a second-cour entry that TVDB folds into season 1.
/// `season`, `episode`, `absolute_episode` on the request keep TVDB numbering;
/// this carries the entry's own numbering alongside it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleCommunityEntry {
    /// 1-based community season, in air order.
    pub season: i32,
    /// The requested episode's number within this entry.
    pub episode: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anilist_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anidb_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mal_id: Option<i64>,
    /// The entry's titles, most canonical first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub titles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginSearchRequest {
    pub media_kind: SubtitleQueryMediaKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imdb_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_imdb_id: Option<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_candidates: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absolute_episode: Option<i32>,
    /// Set for an episode the title's anime numbering bridge covers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_entry: Option<SubtitleCommunityEntry>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub external_ids: BTreeMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hearing_impaired: Option<bool>,
    #[serde(default)]
    pub include_ai_translated: bool,
    #[serde(default)]
    pub include_machine_translated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginCandidate {
    pub provider_file_id: String,
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_info: Option<String>,
    #[serde(default)]
    pub hearing_impaired: bool,
    #[serde(default)]
    pub forced: bool,
    #[serde(default)]
    pub ai_translated: bool,
    #[serde(default)]
    pub machine_translated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploader: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub match_hints: Vec<SubtitleMatchHint>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginSearchResponse {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub results: Vec<SubtitlePluginCandidate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginDownloadRequest {
    pub provider_file_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginDownloadResponse {
    /// Empty when `held_content` names the content.
    #[serde(default)]
    pub content_base64: String,
    /// The number of the content the plugin left on the host, in place of
    /// `content_base64`. Only from a plugin that declares
    /// [`SubtitleCapabilities::host_held_payload`]. Added in SDK 3.24.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_content: Option<u32>,
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginValidateConfigRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_instance_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginValidateConfigResponse {
    pub status: SubtitleValidateConfigStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleGeneratorInputRef {
    pub path: PathBuf,
    pub mime_type: String,
    pub duration_seconds: i64,
    pub size_bytes: i64,
    pub checksum: String,
    /// What `path` holds. Added in SDK 3.23.0; absent means a media file.
    #[serde(default)]
    pub kind: SubtitleGeneratorInputKind,
    /// The codec of an image subtitle stream input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_codec: Option<SubtitleImageCodec>,
    /// The track an image subtitle stream input was extracted from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<SubtitleGeneratorTrack>,
    /// A second staged file with the codec's header, for codecs that keep one
    /// apart from the stream (the VobSub `.idx` text). Guest spelling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec_header_path: Option<PathBuf>,
    /// The size of the file at `codec_header_path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec_header_size_bytes: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginGenerateRequest {
    pub media_kind: SubtitleQueryMediaKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    pub input: SubtitleGeneratorInputRef,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    /// The declared resources the host staged for this call. Added in SDK
    /// 3.23.0.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<StagedPluginResource>,
}

/// Where the subtitle handed to cleanup came from. Added in SDK 3.23.0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleCleanupSource {
    /// Text recognised from an image subtitle.
    #[default]
    Ocr,
    /// A subtitle downloaded from a catalog provider.
    Download,
}

/// A text subtitle to repair. Added in SDK 3.23.0.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginCleanupRequest {
    /// Empty when `held_content` names the content.
    #[serde(default)]
    pub content_base64: String,
    /// The number of the content the host holds, in place of
    /// `content_base64`. Only for a plugin that declares
    /// [`SubtitleCapabilities::host_held_payload`]. Added in SDK 3.24.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_content: Option<u32>,
    /// The subtitle format, for example `srt`.
    pub format: String,
    /// The subtitle's language, a code as subtitle search uses it (`eng`,
    /// `fra`, `pob`).
    pub language: String,
    #[serde(default)]
    pub source: SubtitleCleanupSource,
}

/// The repaired subtitle. Added in SDK 3.23.0.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginCleanupResponse {
    /// Empty when `held_content` names the content.
    #[serde(default)]
    pub content_base64: String,
    /// The number of the content the plugin left on the host, in place of
    /// `content_base64`. Only from a plugin that declares
    /// [`SubtitleCapabilities::host_held_payload`]. Added in SDK 3.24.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_content: Option<u32>,
    pub format: String,
    /// How many changes were made, counted the plugin's own way (changed
    /// cues or single replacements). Zero means the content is unchanged.
    #[serde(default)]
    pub changes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitlePluginGenerateResponse {
    /// Empty when `held_content` names the content.
    #[serde(default)]
    pub content_base64: String,
    /// The number of the content the plugin left on the host, in place of
    /// `content_base64`. Only from a plugin that declares
    /// [`SubtitleCapabilities::host_held_payload`]. Added in SDK 3.24.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_content: Option<u32>,
    pub format: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleSyncAudioCodec {
    Ac3,
    Eac3,
    Dts,
    DtsHdMaCore,
    TrueHd,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AudioStreamSelector {
    Default,
    StreamIndex { index: u32 },
    Language { language: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleSyncAlignSkipReason {
    AudioDecodeFailed,
    NotEnoughReferenceSpans,
    WeakAlignment,
    LowAlignmentConsistency,
    OffsetExceedsMaximum,
    OffsetTooSmall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleTimingSpan {
    pub start_ms: i64,
    pub end_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncAlignInputRef {
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncInputSubtitle {
    pub content_base64: String,
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncReferenceSubtitle {
    pub content_base64: String,
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncAlignRequest {
    pub input: SubtitleSyncAlignInputRef,
    pub subtitle: SubtitleSyncInputSubtitle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_subtitle: Option<SubtitleSyncReferenceSubtitle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_spans: Vec<SubtitleTimingSpan>,
    pub max_offset_seconds: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync_options: Option<SubtitleSyncOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<AudioStreamSelector>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_codec: Option<SubtitleSyncAudioCodec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncOptions {
    #[serde(default)]
    pub start_seconds: u32,
    #[serde(default = "default_max_subtitle_duration_ms")]
    pub max_subtitle_duration_ms: u64,
    #[serde(default = "default_precise_framerate_search")]
    pub precise_framerate_search: bool,
    #[serde(default = "default_output_encoding")]
    pub output_encoding: String,
}

impl Default for SubtitleSyncOptions {
    fn default() -> Self {
        Self {
            start_seconds: 0,
            max_subtitle_duration_ms: default_max_subtitle_duration_ms(),
            precise_framerate_search: default_precise_framerate_search(),
            output_encoding: default_output_encoding(),
        }
    }
}

fn default_max_subtitle_duration_ms() -> u64 {
    10_000
}

fn default_precise_framerate_search() -> bool {
    true
}

fn default_output_encoding() -> String {
    "same".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncRewrittenSubtitle {
    pub content_base64: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncAlignResponse {
    pub applied: bool,
    pub offset_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewritten_subtitle: Option<SubtitleSyncRewrittenSubtitle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_framerate_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consistency_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nosplit_score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_reason: Option<SubtitleSyncAlignSkipReason>,
    pub backend: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncPluginProcessRequest {
    pub operation: SubtitleSyncPluginOperation,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncPluginProcessResponse {
    pub response: SubtitleSyncPluginResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SubtitleSyncPluginOperation {
    Align {
        request: Box<SubtitleSyncCommandAlignRequest>,
    },
    Probe {
        request: SubtitleSyncProbeRequest,
    },
    DecodeWindow {
        request: SubtitleSyncDecodeWindowRequest,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SubtitleSyncPluginResponse {
    Align {
        response: Box<SubtitleSyncCommandAlignResponse>,
    },
    Probe {
        response: SubtitleSyncProbeResponse,
    },
    DecodeWindow {
        response: SubtitleSyncDecodeWindowResponse,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncCommandAlignRequest {
    pub input: SubtitleSyncCommandInputFile,
    pub subtitle: SubtitleSyncCommandSubtitleFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_subtitle: Option<SubtitleSyncCommandSubtitleFile>,
    pub output: SubtitleSyncCommandOutputTarget,
    pub scratch_dir: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_metadata: Option<SubtitleSyncMediaMetadataSnapshot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_spans: Vec<SubtitleTimingSpan>,
    pub max_offset_seconds: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync_options: Option<SubtitleSyncOptions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<AudioStreamSelector>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_codec: Option<SubtitleSyncAudioCodec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncCommandInputFile {
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncCommandSubtitleFile {
    pub path: PathBuf,
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncCommandOutputTarget {
    pub path: PathBuf,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncCommandAlignResponse {
    pub applied: bool,
    pub offset_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewritten_subtitle: Option<SubtitleSyncCommandOutputSubtitle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_framerate_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consistency_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nosplit_score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_score: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_reason: Option<SubtitleSyncAlignSkipReason>,
    pub backend: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncCommandOutputSubtitle {
    pub path: PathBuf,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncProbeRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<SubtitleSyncAudioCodec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packet_base64: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncProbeResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<SubtitleSyncAudioCodec>,
    pub supported: bool,
    pub backend: String,
    pub confidence: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_rate_hz: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncDecodeWindowRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<SubtitleSyncAudioCodec>,
    pub packets: Vec<SubtitleSyncAudioPacket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_sample_rate_hz: Option<u32>,
    #[serde(default)]
    pub mixdown_mono: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncAudioPacket {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pts_ms: Option<i64>,
    pub data_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncDecodeWindowResponse {
    pub status: SubtitleSyncDecodeWindowStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<SubtitleSyncAudioCodec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_rate_hz: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<u16>,
    pub samples_decoded: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pcm_f32le_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleSyncDecodeWindowStatus {
    Decoded,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncMediaMetadataSnapshot {
    pub analysis_source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_width: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_height: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_bitrate_kbps: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_bit_depth: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_hdr_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_frame_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_channels: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_bitrate_kbps: Option<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_streams: Vec<SubtitleSyncAudioStreamMetadata>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_codecs: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_streams: Vec<SubtitleSyncSubtitleStreamMetadata>,
    #[serde(default)]
    pub has_multiaudio: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub num_chapters: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncAudioStreamMetadata {
    pub index: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bitrate_kbps: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SubtitleSyncSubtitleStreamMetadata {
    pub index: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub forced: bool,
    #[serde(default)]
    pub default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadClientAddRequest {
    pub source: PluginDownloadSource,
    pub release: PluginDownloadRelease,
    pub title: PluginDownloadTitle,
    pub routing: PluginDownloadRouting,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent: Option<PluginTorrentOptions>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadListRecentCompletedRequest {
    pub limit: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct PluginDownloadFeedbackScope {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct PluginDownloadScopedListRequest {
    #[serde(default)]
    pub scope: PluginDownloadFeedbackScope,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct PluginDownloadScopedRecentCompletedRequest {
    pub limit: usize,
    #[serde(default)]
    pub scope: PluginDownloadFeedbackScope,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadScopeFailure {
    pub category: String,
    pub error: PluginError,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadScopedListResponse<T> {
    pub items: Vec<T>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failures: Vec<PluginDownloadScopeFailure>,
}

#[derive(Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadSource {
    pub kind: DownloadInputKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnet_uri: Option<String>,
    /// The torrent file. Absent, with `kind` still `TorrentBytes`, for a client
    /// that declares [`DownloadClientCapabilities::host_held_payload`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_bytes_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent_content_type: Option<String>,
    /// The NZB file. Absent, with `kind` still `Nzb`, for a client that declares
    /// [`DownloadClientCapabilities::host_held_payload`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nzb_bytes_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nzb_file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nzb_content_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_password: Option<String>,
    /// Ordered release-specific candidates; never includes plugin-wide fallbacks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub password_candidates: Vec<String>,
    /// Set when `kind == HttpResource`; absent for every other kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<PluginHttpDownloadSource>,
}

impl std::fmt::Debug for PluginDownloadSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PluginDownloadSource")
            .field("kind", &self.kind)
            .field("has_password", &self.source_password.is_some())
            .field("password_candidate_count", &self.password_candidates.len())
            .field("has_http", &self.http.is_some())
            .finish_non_exhaustive()
    }
}

/// Everything an HTTP-family download client needs to fetch one release.
///
/// `release` is the indexer's description, verbatim, after the host ran the
/// indexer's `resolve` action close to submission. `selected` is the host's
/// choice derived from the quality profile and library language settings;
/// `policy` names the output and what the host will verify afterwards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpDownloadSource {
    pub release: PluginHttpRelease,
    pub selected: PluginHttpSelection,
    pub policy: PluginHttpPolicy,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpSelection {
    /// Host order, already filtered to the transports this client declared.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transport_preference: Vec<HttpTransport>,
    /// Indices into `release.resources` the host picked. Empty when the
    /// client is expected to resolve the provider page itself.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<u32>,
    /// For example `["av1", "h265", "h264"]`. Empty means the client default.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub video_codec_preference: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub container_preference: Vec<String>,
    /// Ordered; the library's required audio languages come first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_languages: Vec<String>,
    #[serde(default)]
    pub audio_role: HttpAudioRolePreference,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_languages: Vec<String>,
    #[serde(default)]
    pub subtitle_mode: HttpSubtitleMode,
    #[serde(default)]
    pub playlist_policy: HttpPlaylistPolicy,
    /// Reserved. The host never sets it today; clients may ignore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<PluginHttpClip>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpClip {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_seconds: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_seconds: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpPolicy {
    /// Host-derived, sanitised, unique per download id. Clients name the
    /// output after it and add only an extension.
    pub output_basename: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_duration_seconds: Option<u64>,
    /// Exact only when the indexer reported an exact size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_size_bytes: Option<i64>,
    #[serde(default)]
    pub verify: PluginHttpVerify,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpVerify {
    /// The completed media must run at least this fraction of
    /// `expected_duration_seconds` when that is known.
    #[serde(default = "default_min_duration_ratio")]
    pub min_duration_ratio: f32,
    #[serde(default = "default_true")]
    pub require_video: bool,
}

fn default_min_duration_ratio() -> f32 {
    0.95
}

impl Default for PluginHttpVerify {
    fn default() -> Self {
        Self {
            min_duration_ratio: default_min_duration_ratio(),
            require_video: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpAudioRolePreference {
    #[default]
    Original,
    Any,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpSubtitleMode {
    #[default]
    None,
    EmbeddedOnly,
    SidecarPreferred,
    SidecarRequired,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpPlaylistPolicy {
    #[default]
    SingleItem,
}

/// Progress detail an HTTP-family client may attach to a queue item.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transport_in_use: Option<HttpTransport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<HttpDownloadPhase>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpDownloadPhase {
    Resolving,
    Downloading,
    Muxing,
    WritingSubtitles,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginTorrentOptions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_preference: Vec<DownloadInputKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_goal_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_goal_seconds: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_state: Option<PluginTorrentInitialState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_placement: Option<PluginTorrentQueuePlacement>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequential_download: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_last_piece_priority: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_layout: Option<PluginTorrentContentLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_checking: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_management: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub force_start: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safe_seeding: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymity_hops: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selected_file_indices: Vec<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadRelease {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import_purpose: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_recent: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_pack: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexer_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_v1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_v2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_goal_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_goal_seconds: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadTitle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_id: Option<String>,
    pub title_name: String,
    pub media_facet: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadRouting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isolation_value: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub isolation: Vec<PluginDownloadIsolation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub post_import_isolation: Vec<PluginDownloadIsolation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_priority: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_directory: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadClientAddResponse {
    pub client_item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadItem {
    pub client_item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash: Option<String>,
    pub title: String,
    pub state: DownloadItemState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_output_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub torrent: Option<PluginTorrentItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<PluginHttpItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eta_seconds: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_percent: Option<u8>,
    /// Whether the payload is fully downloaded and stable on disk — nothing is
    /// still being written, verified, unpacked or moved, so reading or
    /// relocating the files cannot produce a torn result.
    ///
    /// This is a statement about the **data**, not permission to move it. A
    /// seeding torrent's data is complete, and `can_move_files: Some(true)` is
    /// the right answer for it; the core combines this with its own
    /// `seeding_complete` determination before it will use an `ImportMode::Move`
    /// import. Report data completeness honestly and let the core decide.
    ///
    /// `None` means the client does not expose enough to say. The core then
    /// falls back to the completed-download evidence it has, and still refuses
    /// to move anything it cannot prove is finished seeding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_move_files: Option<bool>,
    /// The client's own verdict on whether this item's **seeding obligation**
    /// is discharged, so removing the entry would not cut a torrent's seeding
    /// short. Tri-state, and every state is load-bearing:
    ///
    /// - `Some(true)`  — the client's own limits are met, or it has stopped the
    ///   torrent, so nothing is lost by removing the entry.
    /// - `Some(false)` — the client can point at a specific limit that is
    ///   provably **not** met yet. This is not a veto: a Scryer seeding profile
    ///   may carry a different goal that *is* met, and that goal wins.
    /// - `None`        — unknowable from this client's API. The core evaluates
    ///   the goal itself. Never substitute `false` (which asserts a limit you
    ///   cannot see) or `true` (which invites a hit and run on a private
    ///   tracker) for an honest `None`.
    ///
    /// For a non-torrent (usenet) item, `Some(true)` once the download is
    /// finished is correct: there is no seeding obligation to discharge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_remove: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginTorrentItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_v1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_v2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_native_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save_path: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub content_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploaded_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downloaded_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload_rate_bytes_per_second: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_rate_bytes_per_second: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_time_seconds: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata_only: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_encrypted: Option<bool>,
    /// Whether the torrent's metainfo carries the `private` flag.
    ///
    /// `None` means the client does not report it and **must never be read as
    /// "public"**. The core treats an observed `Some(true)` as a hard rail —
    /// such a torrent is never auto-removed on the client's word alone,
    /// because a private tracker counts an early removal as a hit and run —
    /// and it will not synthesise that flag from anything else. Report
    /// `Some(false)` only when the client actually told you the torrent is
    /// public; otherwise leave it `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginCompletedDownload {
    pub client_item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash: Option<String>,
    pub name: String,
    /// The original release name of the downloaded artifact, when the client
    /// exposes one that is more stable than its mutable display `name` (for
    /// example the original upload filename, or the torrent's metainfo name
    /// when it differs from a user-renamed display name). Scryer only relies
    /// on this for downloads it did not grab itself; for its own grabs it uses
    /// the indexer release title it persisted at grab time. Optional for
    /// compatibility with older download-client plugins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_name: Option<String>,
    pub dest_dir: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_kind: Option<PluginDownloadOutputKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub content_paths: Vec<String>,
    /// Subtitle sidecars the client wrote next to the media, so they reach
    /// the subtitle import path without a directory scan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadClientControlRequest {
    pub action: DownloadControlAction,
    pub client_item_id: String,
    #[serde(default)]
    pub remove_data: bool,
    #[serde(default)]
    pub is_history: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadClientMarkImportedRequest {
    pub client_item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub post_import_isolation: Vec<PluginDownloadIsolation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imported_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginDownloadClientStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_localhost: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remote_output_roots: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removes_completed_downloads: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sorting_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationExternalIds {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tmdb_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imdb_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tvdb_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anidb_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tvmaze_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anilist_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mal_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kitsu_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_source: BTreeMap<String, Vec<String>>,
    /// The same ids as `by_source`, in `source:kind:value` form, because a provider's number alone
    /// is ambiguous across entity kinds. Prefer these when matching a title against a provider.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_source_key: BTreeMap<String, Vec<String>>,
}

impl PluginNotificationExternalIds {
    fn is_empty(&self) -> bool {
        self.tmdb_id.is_none()
            && self.imdb_id.is_none()
            && self.tvdb_id.is_none()
            && self.anidb_id.is_none()
            && self.tvmaze_id.is_none()
            && self.anilist_ids.is_empty()
            && self.mal_ids.is_empty()
            && self.kitsu_ids.is_empty()
            && self.by_source.is_empty()
            && self.by_source_key.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationApp {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationTitle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    pub facet: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poster_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_country: Option<String>,
    /// Title metadata used by media-server plugins to enrich an item. All are
    /// optional so older hosts (and snapshot-only events) stay compatible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime_minutes: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub studio: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_status: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "PluginNotificationExternalIds::is_empty"
    )]
    pub external_ids: PluginNotificationExternalIds,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationEpisode {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub episode_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_file_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_file_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absolute_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air_date_utc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finale_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tvdb_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationRelease {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexer: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub custom_scores: BTreeMap<String, i32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationDownload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_percent: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationImport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_system: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dest_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imported_count: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_count: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejected_count: Option<i32>,
    #[serde(default)]
    pub upgrade: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deleted_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaced_paths: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationHealth {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum NotificationMediaUpdateType {
    Created,
    Modified,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationMediaUpdate {
    pub path: String,
    pub update_type: NotificationMediaUpdateType,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_path: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media_updates: Vec<PluginNotificationMediaUpdate>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationMediaFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recycle_bin_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitle_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_channels: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_width: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_height: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_bit_depth: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_hdr_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_frame_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationApplicationUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationManualInteraction {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

/// Where a moved title came from and went to. Present on `title_moved`; each
/// moved media file's old and new path is in `file.media_updates`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationTitleMove {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_library_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_library_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_library_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_library_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_path: Option<String>,
    #[serde(default)]
    pub completed_with_warnings: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationMediaRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_quality_profile_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_quality_profile_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_monitor_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_quality_profile_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_quality_profile_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_title_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationRequest {
    #[serde(default = "default_notification_request_schema_version")]
    pub schema_version: u32,
    pub event_type: NotificationEventType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<PluginNotificationActor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<NotificationSeverity>,
    #[serde(default)]
    pub is_test: bool,
    pub summary_title: String,
    pub summary_message: String,
    pub app: PluginNotificationApp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<PluginNotificationTitle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode: Option<PluginNotificationEpisode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub episodes: Vec<PluginNotificationEpisode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<PluginNotificationRelease>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download: Option<PluginNotificationDownload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import: Option<PluginNotificationImport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<PluginNotificationHealth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<PluginNotificationFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media_files: Vec<PluginNotificationMediaFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_update: Option<PluginNotificationApplicationUpdate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manual_interaction: Option<PluginNotificationManualInteraction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_request: Option<PluginNotificationMediaRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_move: Option<PluginNotificationTitleMove>,
    /// Name of the added quality profile a grab, import, upgrade or file
    /// deletion belongs to. Absent for the title's main quality profile and
    /// for every other event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_profile_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginNotificationResponse {
    pub success: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_results: Vec<PluginNotificationTargetResult>,
}

fn default_notification_request_schema_version() -> u32 {
    NOTIFICATION_REQUEST_SCHEMA_VERSION
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchRequest {
    pub query: String,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub ids: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    #[serde(default)]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absolute_episode: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tagged_aliases: Vec<TaggedAlias>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<PluginSearchContext>,
    /// Where the previous successful RSS poll of this indexer stopped. Present
    /// only on an RSS (recent-releases) request the host has a marker for; a
    /// plugin that pages its feed reads older pages until it reaches the
    /// marker, and a plugin that does not page ignores it. Absent means "read
    /// the newest page only", which is also what every host before SDK 3.13
    /// asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rss_catch_up: Option<PluginRssCatchUp>,
    /// Where a paged search resumes: the `next_cursor` of the previous
    /// response for the same request, sent back verbatim. Opaque to the host;
    /// the plugin defines its contents. Absent asks for the first page. Only
    /// meaningful to a plugin that declares `paged_search` in its limit
    /// capabilities; every other plugin ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_cursor: Option<String>,
    /// Explicit recent-feed continuation. Never infer it from an empty query;
    /// it is mutually exclusive with background `rss_catch_up`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub recent_paging: bool,
    /// Host-resolved caps, including a permissive empty snapshot on a failed
    /// refresh. When present, a Nab adapter must not consult or fetch caps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_caps: Option<PluginSearchCaps>,
    /// An exact Nab operation. Its protocol parameters are validated against
    /// the selected source's caps; they are not a title-search strategy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nab: Option<PluginNabSearch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginNabOperation {
    Search,
    Tv,
    Movie,
    Music,
    Book,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginNabSearch {
    pub operation: PluginNabOperation,
    /// Nab mode parameters only; credentials, transport options, query,
    /// categories, limit and offset are carried by their owning boundaries.
    #[serde(default)]
    pub parameters: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginCapsSearchNode {
    pub available: bool,
    #[serde(default)]
    pub supported_params: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_engine: Option<String>,
}

/// Capability data resolved once by the host for every search surface.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchCaps {
    #[serde(default)]
    pub searching_present: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits_default: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits_max: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<PluginCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tv_search: Option<PluginCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movie_search: Option<PluginCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music_search: Option<PluginCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_search: Option<PluginCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_search: Option<PluginCapsSearchNode>,
    #[serde(default)]
    pub categories: IndexerCategoryModel,
}

/// The newest release the host saw on the previous successful RSS poll of one
/// indexer.
///
/// A plugin has caught up once a page contains `last_seen_identity`, or once
/// the oldest release on a page was published before `last_seen_published_at`.
/// When it stops paging for its own page ceiling first, it reports the run as
/// incomplete with the releases it did read, so the host records the period
/// it could not cover.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginRssCatchUp {
    /// RFC 3339 publish time of the newest release the host saw on the previous successful RSS poll.
    pub last_seen_published_at: String,
    /// The same release's identity, as the host derives it from a
    /// [`PluginSearchResult`] the plugin returned: its `guid` verbatim when
    /// present, otherwise its `link`, otherwise its `download_url`, otherwise
    /// its `title`. A plugin matches it against the same fields in the same
    /// order. Absent when the host holds only a publish time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_identity: Option<String>,
}

impl PluginRssCatchUp {
    /// The identity the host records for `result`, for comparison with
    /// [`Self::last_seen_identity`].
    pub fn identity_of(result: &PluginSearchResult) -> &str {
        result
            .guid
            .as_deref()
            .or(result.link.as_deref())
            .or(result.download_url.as_deref())
            .unwrap_or(result.title.as_str())
    }

    /// Whether `result` is the release this marker names.
    pub fn names(&self, result: &PluginSearchResult) -> bool {
        self.last_seen_identity
            .as_deref()
            .is_some_and(|identity| identity == Self::identity_of(result))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchStrategyRequest {
    /// Credential-free, host-generated BLAKE3 identity of the effective request.
    pub strategy_id: String,
    /// Diagnostic labels retained when equivalent effective requests collapse
    /// into one executable strategy.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    pub request: PluginSearchRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchPlanRequest {
    pub plan_id: String,
    #[serde(default)]
    pub strategies: Vec<PluginSearchStrategyRequest>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchResponse {
    #[serde(default)]
    pub results: Vec<PluginSearchResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_current: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_max: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grab_current: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grab_max: Option<u32>,
    /// From a plugin that declares `paged_search`: `Some` when the provider
    /// has more pages for this request, to be passed back as
    /// `page_cursor` to read the next one; `None` on a successful response
    /// when the provider is exhausted for this query. A paged response holds
    /// at most `IndexerLimitCapabilities::paged_response_bound` results. A
    /// paged plugin that fails mid-page returns the partial page through
    /// `IndexerSearchPluginError::PartialResults` with this unset, and the
    /// host replays that page. Plugins without `paged_search` never set it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchStrategyEvent {
    pub strategy_id: String,
    pub result: PluginResult<PluginSearchResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchPlanSummary {
    pub plan_id: String,
    #[serde(default)]
    pub emitted_strategy_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "profile", rename_all = "snake_case")]
pub enum PluginProviderProfile {
    Newznab(PluginNewznabProfile),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginNewznabProfile {
    pub profile_id: String,
    pub canonical_base_url: String,
    pub api_path: String,
    pub api_key_parameter: String,
    pub request_interval_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hourly_limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_limit: Option<u32>,
    pub retry_default_ms: u64,
    pub retry_max_ms: u64,
    pub retry_max_attempts: u32,
    pub retry_total_budget_ms: u64,
    pub page_size: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_ceiling: Option<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub default_request_parameters: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_response_formats: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub response_attribute_mappings: Vec<PluginNewznabResponseAttributeMapping>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quirks: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scoring_policy_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginNewznabResponseAttributeMapping {
    #[serde(default)]
    pub provider_names: Vec<String>,
    pub canonical_field: PluginNewznabCanonicalAttribute,
    pub value_kind: PluginNewznabAttributeValueKind,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginNewznabCanonicalAttribute {
    ThumbsUp,
    ThumbsDown,
    Languages,
    Subtitles,
    Grabs,
    Password,
    Rating,
    Genres,
    Comments,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginNewznabAttributeValueKind {
    Integer,
    DashSeparatedList,
    CommaSeparatedList,
    PasswordMetadata,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginReleaseAttributeOrigin {
    Attribute,
    Element,
}

/// Original feed metadata, in source order, including repeated values. Keep
/// separate from normalized maps so serializing a result does not lose data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginReleaseAttribute {
    pub origin: PluginReleaseAttributeOrigin,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Resolved XML namespace, including source-local prefix bindings. JSON
    /// Nab attributes can omit this and use the standard prefix's namespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace_uri: Option<String>,
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct PluginSearchResult {
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<PluginReleaseAttribute>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grabs: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbs_up: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbs_down: Option<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtitles: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protected: Option<bool>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub provider_extra: HashMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_kind: Option<IndexerSourceKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<IndexerProtocol>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub external_ids: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_categories: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnet_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_v1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_hash_v2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seeders: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peers: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leechers: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_volume_factor: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload_volume_factor: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub indexer_flags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_seed_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_seed_time_minutes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_pack_seed_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_pack_seed_time_minutes: Option<i64>,
    /// Set only when `protocol == Some(IndexerProtocol::Http)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<PluginHttpRelease>,
}

/// An HTTP-family release as the indexer describes it.
///
/// `provider` and `item_id` are the durable identity; signed CDN URLs in
/// `resources` are not. A release whose `resources` are empty, or hold only a
/// `provider_page` entry, is legitimate: it says a capable client must fetch
/// and demux the page itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpRelease {
    /// Provider slug, for example `youtube`, `mediathekviewweb`,
    /// `internet_archive`.
    pub provider: String,
    /// The provider's stable item id.
    pub item_id: String,
    /// The canonical provider page; stable across resolutions.
    pub page_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<PluginHttpChannel>,
    #[serde(default)]
    pub availability: HttpAvailability,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rights_window: Option<PluginHttpRightsWindow>,
    /// Present only when the item was enumerated from a list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playlist: Option<PluginHttpPlaylistPosition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<PluginHttpResource>,
    /// An indexer `action` that returns a fresh `PluginHttpRelease` for this
    /// item. The host runs it right before submission and again when a
    /// resource has expired, and refuses the result if `item_id` or
    /// `page_url` changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolve: Option<PluginHttpResolve>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpChannel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpRightsWindow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpPlaylistPosition {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpResolve {
    /// Name of the indexer action to invoke.
    pub action: String,
    /// How long a resolved `resources` list may be trusted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpAvailability {
    Available,
    Expired,
    GeoRestricted,
    AuthRequired,
    Drm,
    Removed,
    Live,
    Upcoming,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpTransport {
    /// The client resolves the provider page itself (yt-dlp style).
    ProviderPage,
    DirectFile,
    Hls,
    Dash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpResourceRole {
    Video,
    Audio,
    Muxed,
    Subtitle,
    Thumbnail,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpRangeSupport {
    KnownYes,
    KnownNo,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpResource {
    pub transport: HttpTransport,
    pub role: HttpResourceRole,
    pub url: String,
    /// RFC 3339; set for signed URLs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Request headers scoped to this resource's origin only. The host never
    /// forwards them across a redirect to another origin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<PluginHttpHeader>,
    /// Name of an indexer config secret the host may attach. Never the
    /// secret itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_ref: Option<String>,
    /// Exact size when the provider asserts it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    /// A labelled estimate; never treated as exact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_estimate: Option<i64>,
    #[serde(default)]
    pub validators: PluginHttpValidators,
    /// For example `mp4`, `webm`, `mkv`, `ts`, `m4a`, `vtt`, `ttml`, `srt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<PluginHttpVideoTrack>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<PluginHttpAudioTrack>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<PluginHttpSubtitleTrack>,
    /// Audio and video arrive as distinct resources that need muxing.
    #[serde(default)]
    pub separate_tracks: bool,
    #[serde(default)]
    pub range_support: HttpRangeSupport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpHeader {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpValidators {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpVideoTrack {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpAudioTrack {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<HttpAudioRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpAudioRole {
    Original,
    Dubbed,
    AudioDescription,
    Commentary,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginHttpSubtitleTrack {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<HttpSubtitleRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HttpSubtitleRole {
    Normal,
    Sdh,
    Forced,
}

impl PluginHttpRelease {
    /// The transports this release offers. A release with no resources is
    /// treated as a `provider_page` release.
    pub fn offered_transports(&self) -> Vec<HttpTransport> {
        let mut transports: Vec<HttpTransport> = Vec::new();
        for resource in &self.resources {
            if !transports.contains(&resource.transport) {
                transports.push(resource.transport);
            }
        }
        if transports.is_empty() {
            transports.push(HttpTransport::ProviderPage);
        }
        transports
    }
}

impl DownloadHttpCapabilities {
    /// Whether this client can take the given release: some offered transport
    /// is declared, and the provider is allowed.
    pub fn accepts(&self, release: &PluginHttpRelease) -> bool {
        let provider_ok = self.providers.is_empty()
            || self
                .providers
                .iter()
                .any(|provider| provider.eq_ignore_ascii_case(&release.provider));
        provider_ok
            && release
                .offered_transports()
                .iter()
                .any(|transport| self.transports.contains(transport))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TaggedAlias {
    pub name: String,
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
struct PluginSdkSchemaDocument {
    descriptor: PluginDescriptor,
    command_request: command::PluginCommandRequest,
    command_response: command::PluginCommandResponse,
    host_request: host::PluginHostRequest,
    host_response: host::PluginHostResponse,
    indexer_search_request: PluginSearchRequest,
    indexer_search_response: PluginSearchResponse,
    resolve_network_endpoints_response: command::ResolveNetworkEndpointsResponse,
    config_fields_request: command::ConfigFieldsRequest,
    config_fields_response: command::ConfigFieldsResponse,
    login_challenge_response: command::LoginChallengeResponse,
    indexer_search_plan_request: PluginSearchPlanRequest,
    indexer_search_strategy_event: PluginSearchStrategyEvent,
    indexer_search_plan_summary: PluginSearchPlanSummary,
    provider_profile: PluginProviderProfile,
    subtitle_search_request: SubtitlePluginSearchRequest,
    subtitle_search_result: PluginResult<SubtitlePluginSearchResponse>,
    subtitle_download_request: SubtitlePluginDownloadRequest,
    subtitle_download_result: PluginResult<SubtitlePluginDownloadResponse>,
    subtitle_validate_config_request: SubtitlePluginValidateConfigRequest,
    subtitle_validate_config_result: PluginResult<SubtitlePluginValidateConfigResponse>,
    subtitle_generate_request: SubtitlePluginGenerateRequest,
    subtitle_generate_result: PluginResult<SubtitlePluginGenerateResponse>,
    subtitle_sync_align_request: SubtitleSyncAlignRequest,
    subtitle_sync_align_result: PluginResult<SubtitleSyncAlignResponse>,
    subtitle_sync_process_request: SubtitleSyncPluginProcessRequest,
    subtitle_sync_process_response: SubtitleSyncPluginProcessResponse,
    download_add_request: PluginDownloadClientAddRequest,
    download_add_result: PluginResult<PluginDownloadClientAddResponse>,
    download_queue_result: PluginResult<Vec<PluginDownloadItem>>,
    download_history_result: PluginResult<Vec<PluginCompletedDownload>>,
    download_completed_result: PluginResult<Vec<PluginCompletedDownload>>,
    download_recent_completed_request: PluginDownloadListRecentCompletedRequest,
    download_get_completed_request: command::PluginDownloadGetCompletedRequest,
    download_control_request: PluginDownloadClientControlRequest,
    download_control_result: PluginResult<()>,
    download_mark_imported_request: PluginDownloadClientMarkImportedRequest,
    download_mark_imported_result: PluginResult<()>,
    download_status_result: PluginResult<PluginDownloadClientStatus>,
    archive_process_request: ArchivePluginProcessRequest,
    archive_process_result: PluginResult<ArchivePluginProcessResponse>,
    notification_request: PluginNotificationRequest,
    notification_result: PluginResult<PluginNotificationResponse>,
    list_fetch_request: ListPluginFetchRequest,
    list_fetch_result: PluginResult<ListPluginFetchResponse>,
    list_account_request: ListPluginAccountRequest,
    list_account_result: PluginResult<ListPluginAccountResponse>,
    list_health_request: ListPluginHealthRequest,
    list_health_result: PluginResult<ListPluginHealthResponse>,
}

// Plugin wire contract: the SDK is compiled into plugins, which do not link
// the codec. An `allow`, not an `expect`: a build outside this workspace has no
// such ban, and an `expect` with nothing to expect is itself reported.
#[allow(clippy::disallowed_methods)]
pub fn plugin_sdk_schema_json() -> String {
    serde_json::to_string_pretty(&schema_for!(PluginSdkSchemaDocument)).unwrap() + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn network_endpoints_capability_is_opt_in_and_omitted_for_old_plugins() {
        let capabilities: IndexerCapabilities = serde_json::from_str("{}").unwrap();
        assert!(!capabilities.resolve_network_endpoints);
        assert!(
            serde_json::to_value(&capabilities)
                .unwrap()
                .get("resolve_network_endpoints")
                .is_none()
        );
        let enabled: IndexerCapabilities =
            serde_json::from_str(r#"{"resolve_network_endpoints":true}"#).unwrap();
        assert!(enabled.resolve_network_endpoints);
    }
    use crate::indexer::{
        indexer_capability_fixtures, normalize_external_ids, torrent_result, usenet_result,
    };
    use crate::torrent::{
        choose_source_kind, decode_torrent_bytes, normalize_info_hash_pair, seed_seconds_to_minutes,
    };

    #[test]
    fn current_sdk_constraint_uses_current_v3_minor_floor() {
        let version = Version::parse(SDK_VERSION).expect("SDK_VERSION should be valid semver");
        let expected = format!(
            ">={}.{}.0, <{}.0.0",
            version.major,
            version.minor,
            version.major + 1
        );
        assert_eq!(current_sdk_constraint(), expected);
    }

    #[test]
    fn seven_zip_archive_format_uses_7z_wire_value() {
        let json = serde_json::to_string(&ArchivePluginFormat::SevenZip).unwrap();
        assert_eq!(json, "\"7z\"");
        let parsed: ArchivePluginFormat = serde_json::from_str("\"7z\"").unwrap();
        assert_eq!(parsed, ArchivePluginFormat::SevenZip);
    }

    #[test]
    fn xz_archive_format_uses_xz_wire_value() {
        let json = serde_json::to_string(&ArchivePluginFormat::Xz).unwrap();
        assert_eq!(json, "\"xz\"");
        let parsed: ArchivePluginFormat = serde_json::from_str("\"xz\"").unwrap();
        assert_eq!(parsed, ArchivePluginFormat::Xz);
    }

    #[test]
    fn effective_host_sdk_constraint_widens_legacy_minor_line() {
        assert_eq!(
            effective_host_sdk_constraint(Some("1.5.0"), ">=1.5.0, <1.6.0"),
            ">=1.0.0, <3.0.0"
        );
        assert_eq!(
            effective_host_sdk_constraint(None, ">=1.5.0, <1.6.0"),
            ">=1.0.0, <3.0.0"
        );
    }

    #[test]
    fn effective_host_sdk_constraint_keeps_non_generated_explicit_pin() {
        assert_eq!(
            effective_host_sdk_constraint(Some("1.5.0"), ">=1.5.0, <1.5.2"),
            ">=1.5.0, <1.5.2"
        );
    }

    #[test]
    fn validate_sdk_contract_rejects_legacy_minor_line_plugin_on_sdk3_host() {
        let err = validate_sdk_contract("legacy-plugin", "1.5.0", ">=1.5.0, <1.6.0", SDK_VERSION)
            .expect_err("legacy minor-line plugin should not load across SDK 3 boundary");
        assert!(err.contains(&format!("host sdk_version {SDK_VERSION}")));
    }

    #[test]
    fn a_plugin_built_against_the_previous_minor_still_loads() {
        let host = Version::parse(SDK_VERSION).expect("SDK_VERSION should be valid semver");
        let previous = format!("{}.{}.0", host.major, host.minor - 1);
        let constraint = legacy_sdk_constraint(&previous);
        assert!(
            validate_sdk_contract("builtin-plugin", &previous, &constraint, SDK_VERSION).is_ok()
        );
    }

    #[test]
    fn validate_sdk_contract_rejects_sdk2_plugin_on_sdk3_host() {
        let err = validate_sdk_contract("sdk2-plugin", "2.3.0", ">=2.3.0, <3.0.0", SDK_VERSION)
            .expect_err("SDK 2 plugin should not load on SDK 3 host");
        assert!(err.contains(&format!("host sdk_version {SDK_VERSION}")));
    }

    /// A download client built on SDK 3.24.0.
    fn client_on_sdk_324(host_held_payload: bool, sdk_constraint: &str) -> PluginDescriptor {
        let mut descriptor = download_fixture("fixture", DownloadTorrentCapabilities::default());
        descriptor.sdk_version = "3.24.0".into();
        descriptor.sdk_constraint = sdk_constraint.into();
        let ProviderDescriptor::DownloadClient(client) = &mut descriptor.provider else {
            panic!("a download client descriptor");
        };
        client.capabilities.host_held_payload = host_held_payload;
        descriptor
    }

    #[test]
    fn a_host_held_payload_requires_sdk_324_on_both_sides() {
        let too_old = Err(SdkCapabilityRefusal::SdkTooOld(
            SdkGatedCapability::HostHeldPayload,
        ));
        let mut descriptor = client_on_sdk_324(true, ">=3.24.0, <4.0.0");
        assert_eq!(check_capability_sdk(&descriptor, "3.24.0"), Ok(()));
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, "3.24.0").is_ok());
        assert_eq!(check_capability_sdk(&descriptor, "3.23.0"), too_old);
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, "3.23.0").is_err());
        descriptor.sdk_version = "3.23.0".into();
        assert_eq!(check_capability_sdk(&descriptor, "3.24.0"), too_old);
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, "3.24.0").is_err());
    }

    /// An older host ignores the capability it does not know, so the constraint
    /// has to keep the plugin away from it.
    #[test]
    fn a_host_held_payload_requires_a_constraint_that_starts_at_324() {
        for constraint in [
            "",
            ">=3.24.0, <4.0.0",
            ">=3.24.0, <3.25.0",
            "<4.0.0, >=3.24.0",
            "^3.24",
            "~3.24",
            "=3.24.0",
            "3.24.*",
            ">3.23",
        ] {
            let descriptor = client_on_sdk_324(true, constraint);
            assert_eq!(
                check_capability_sdk(&descriptor, "3.24.0"),
                Ok(()),
                "{constraint}"
            );
            assert!(
                validate_plugin_descriptor_sdk_contract(&descriptor, "3.24.0").is_ok(),
                "{constraint}"
            );
        }
        for constraint in [
            ">=3.18.0, <4.0.0",
            ">=3.23.9, <4.0.0",
            ">3.23.0",
            ">=3.24.0-rc.1, <4.0.0",
            "^3",
            "<4.0.0",
            "*",
        ] {
            let descriptor = client_on_sdk_324(true, constraint);
            assert_eq!(
                check_capability_sdk(&descriptor, "3.24.0"),
                Err(SdkCapabilityRefusal::ConstraintTooLow(
                    SdkGatedCapability::HostHeldPayload
                )),
                "{constraint}"
            );
            assert!(
                validate_plugin_descriptor_sdk_contract(&descriptor, "3.24.0").is_err(),
                "{constraint}"
            );
        }
    }

    /// A plugin that uses nothing new keeps serving older hosts after it moves
    /// to this SDK, on every host SDK since the floor it states.
    #[test]
    fn a_stated_floor_keeps_a_plugin_on_older_hosts() {
        assert_eq!(sdk_constraint_since(3, 18), ">=3.18.0, <4.0.0");
        assert_eq!(sdk_constraint_since(3, 24), ">=3.24.0, <4.0.0");

        let descriptor = client_on_sdk_324(false, &sdk_constraint_since(3, 18));
        for host in ["3.18.0", "3.19.0", "3.20.0", "3.22.0", "3.24.0"] {
            assert!(
                validate_plugin_descriptor_sdk_contract(&descriptor, host).is_ok(),
                "{host}"
            );
            // The catalog asks this of a release before offering it.
            let offered = effective_host_sdk_constraint(None, &descriptor.sdk_constraint);
            assert_eq!(
                host_version_matches_constraint(host, &offered),
                Ok(true),
                "{host}"
            );
        }
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, "3.17.0").is_err());
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, "4.0.0").is_err());
    }

    #[test]
    fn a_subtitle_provider_that_holds_payloads_requires_sdk_324() {
        let mut descriptor = client_on_sdk_324(false, "^3.0");
        let mut subtitle = SubtitleDescriptor {
            provider_type: "fixture".into(),
            provider_aliases: vec![],
            config_fields: vec![],
            default_base_url: None,
            allowed_hosts: vec![],
            capabilities: SubtitleCapabilities::default(),
        };
        let plain = serde_json::to_string(&subtitle.capabilities).unwrap();
        assert!(!plain.contains("host_held_payload"), "{plain}");
        descriptor.provider = ProviderDescriptor::Subtitle(subtitle.clone());
        assert_eq!(check_capability_sdk(&descriptor, "3.24.0"), Ok(()));

        subtitle.capabilities.host_held_payload = true;
        descriptor.provider = ProviderDescriptor::Subtitle(subtitle);
        assert_eq!(
            check_capability_sdk(&descriptor, "3.24.0"),
            Err(SdkCapabilityRefusal::ConstraintTooLow(
                SdkGatedCapability::HostHeldPayload
            ))
        );
        descriptor.sdk_constraint = ">=3.24.0, <4.0.0".into();
        assert_eq!(check_capability_sdk(&descriptor, "3.24.0"), Ok(()));
        assert_eq!(
            check_capability_sdk(&descriptor, "3.23.0"),
            Err(SdkCapabilityRefusal::SdkTooOld(
                SdkGatedCapability::HostHeldPayload
            ))
        );
    }

    #[test]
    fn an_indexer_that_holds_payloads_is_gated_as_a_download_client_is() {
        let mut descriptor = client_on_sdk_324(false, ">=3.18.0, <4.0.0");
        let mut indexer = IndexerDescriptor {
            provider_type: "fixture".into(),
            provider_aliases: vec![],
            provider_profiles: vec![],
            source_kind: IndexerSourceKind::Torrent,
            capabilities: IndexerCapabilities::default(),
            scoring_policies: vec![],
            config_fields: vec![],
            allowed_hosts: vec![],
            rate_limit_seconds: None,
            search_semantics_version: None,
            strategy_plan: None,
        };
        descriptor.provider = ProviderDescriptor::Indexer(indexer.clone());
        assert_eq!(check_capability_sdk(&descriptor, "3.24.0"), Ok(()));
        // Written only by a plugin that uses it.
        let plain = serde_json::to_string(&indexer.capabilities).expect("capabilities encode");
        assert!(!plain.contains("host_held_payload"), "{plain}");

        indexer.capabilities.host_held_payload = true;
        descriptor.provider = ProviderDescriptor::Indexer(indexer);
        assert_eq!(
            check_capability_sdk(&descriptor, "3.24.0"),
            Err(SdkCapabilityRefusal::ConstraintTooLow(
                SdkGatedCapability::HostHeldPayload
            ))
        );
        descriptor.sdk_constraint = ">=3.24.0, <4.0.0".into();
        assert_eq!(check_capability_sdk(&descriptor, "3.24.0"), Ok(()));
        assert_eq!(
            check_capability_sdk(&descriptor, "3.23.0"),
            Err(SdkCapabilityRefusal::SdkTooOld(
                SdkGatedCapability::HostHeldPayload
            ))
        );
    }

    /// The families whose requests and replies name no payload are gated by the
    /// same flag, and write it only when it is set.
    #[test]
    fn a_list_notification_or_archive_plugin_that_holds_payloads_requires_sdk_324() {
        for (family, provider) in [
            (
                "list_provider",
                serde_json::json!({ "provider_type": "fixture" }),
            ),
            (
                "notification",
                serde_json::json!({ "provider_type": "fixture" }),
            ),
            (
                "archive_extractor",
                serde_json::json!({ "provider_type": "fixture" }),
            ),
        ] {
            let with = |held: bool, constraint: &str| {
                let mut provider = provider.clone();
                if held {
                    provider["capabilities"] = serde_json::json!({ "host_held_payload": true });
                }
                let mut descriptor = client_on_sdk_324(false, constraint);
                descriptor.provider = match family {
                    "list_provider" => ProviderDescriptor::ListProvider(
                        serde_json::from_value(provider).expect("a list provider"),
                    ),
                    "notification" => ProviderDescriptor::Notification(
                        serde_json::from_value(provider).expect("a notification channel"),
                    ),
                    _ => ProviderDescriptor::ArchiveExtractor(
                        serde_json::from_value(provider).expect("an archive extractor"),
                    ),
                };
                descriptor
            };
            let plain = with(false, "^3.0");
            assert!(!plain.host_held_payload(), "{family}");
            let written = serde_json::to_string(&plain).expect("the descriptor encodes");
            assert!(!written.contains("host_held_payload"), "{written}");
            assert_eq!(check_capability_sdk(&plain, "3.24.0"), Ok(()), "{family}");

            assert_eq!(
                check_capability_sdk(&with(true, "^3.0"), "3.24.0"),
                Err(SdkCapabilityRefusal::ConstraintTooLow(
                    SdkGatedCapability::HostHeldPayload
                )),
                "{family}"
            );
            let holding = with(true, ">=3.24.0, <4.0.0");
            assert!(holding.host_held_payload(), "{family}");
            assert_eq!(check_capability_sdk(&holding, "3.24.0"), Ok(()), "{family}");
            assert_eq!(
                check_capability_sdk(&holding, "3.23.0"),
                Err(SdkCapabilityRefusal::SdkTooOld(
                    SdkGatedCapability::HostHeldPayload
                )),
                "{family}"
            );
        }
    }

    #[test]
    fn capabilities_written_before_the_held_payload_decode_without_it() {
        let mut written = serde_json::to_value(DownloadClientCapabilities {
            host_held_payload: true,
            ..DownloadClientCapabilities::default()
        })
        .expect("capabilities encode");
        written
            .as_object_mut()
            .expect("an object")
            .remove("host_held_payload")
            .expect("the capability is written");
        let read: DownloadClientCapabilities =
            serde_json::from_value(written).expect("the older form decodes");
        assert!(!read.host_held_payload);
    }

    #[test]
    fn endpoint_resolution_requires_sdk_316_and_keeps_old_plugins_compatible() {
        let mut descriptor = download_fixture("fixture", DownloadTorrentCapabilities::default());
        descriptor.provider = ProviderDescriptor::Indexer(IndexerDescriptor {
            provider_type: "fixture".into(),
            provider_aliases: vec![],
            provider_profiles: vec![],
            source_kind: IndexerSourceKind::Usenet,
            capabilities: IndexerCapabilities {
                resolve_network_endpoints: true,
                ..Default::default()
            },
            scoring_policies: vec![],
            config_fields: vec![],
            allowed_hosts: vec![],
            rate_limit_seconds: None,
            search_semantics_version: None,
            strategy_plan: None,
        });
        descriptor.sdk_constraint = ">=3.0.0, <4.0.0".into();
        descriptor.sdk_version = "3.15.0".into();
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, SDK_VERSION).is_err());
        descriptor.sdk_version = SDK_VERSION.into();
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, "3.15.0").is_err());
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, SDK_VERSION).is_ok());
        descriptor.sdk_constraint = current_sdk_constraint();
        assert!(
            !host_version_matches_constraint(
                "3.15.0",
                &plugin_descriptor_sdk_constraint(&descriptor)
            )
            .unwrap()
        );
        assert!(
            host_version_matches_constraint(
                SDK_VERSION,
                &plugin_descriptor_sdk_constraint(&descriptor)
            )
            .unwrap()
        );
        if let ProviderDescriptor::Indexer(indexer) = &mut descriptor.provider {
            indexer.capabilities.resolve_network_endpoints = false;
        }
        descriptor.sdk_version = "3.15.0".into();
        descriptor.sdk_constraint = ">=3.15.0, <4.0.0".into();
        assert!(validate_plugin_descriptor_sdk_contract(&descriptor, SDK_VERSION).is_ok());
    }

    #[test]
    fn tagged_descriptor_round_trips() {
        let descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "newznab".into(),
            name: "Newznab".into(),
            version: "1.0.0".into(),
            sdk_version: SDK_VERSION.into(),
            sdk_constraint: current_sdk_constraint(),
            socket_permissions: vec![],
            provider: ProviderDescriptor::Indexer(IndexerDescriptor {
                provider_type: "newznab".into(),
                provider_aliases: vec![],
                provider_profiles: vec![],
                source_kind: IndexerSourceKind::Usenet,
                capabilities: IndexerCapabilities::default(),
                scoring_policies: vec![],
                config_fields: vec![],
                allowed_hosts: vec![],
                rate_limit_seconds: None,
                search_semantics_version: Some(1),
                strategy_plan: None,
            }),
        };

        let json = serde_json::to_string(&descriptor).unwrap();
        let parsed: PluginDescriptor = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, "newznab");
        assert_eq!(parsed.provider_type(), "newznab");
        assert_eq!(parsed.plugin_type(), "usenet_indexer");
        let ProviderDescriptor::Indexer(indexer) = parsed.provider else {
            panic!("expected indexer descriptor");
        };
        assert!(indexer.strategy_plan.is_none());
    }

    #[test]
    fn strategy_plan_models_round_trip_typed_results() {
        let request = PluginSearchPlanRequest {
            plan_id: "plan-1".into(),
            strategies: vec![PluginSearchStrategyRequest {
                strategy_id: "strategy-1".into(),
                labels: vec!["primary:title".into(), "primary:alias".into()],
                request: PluginSearchRequest {
                    query: "Example".into(),
                    ids: HashMap::new(),
                    facet: None,
                    category: None,
                    categories: vec![],
                    limit: 100,
                    season: None,
                    episode: None,
                    absolute_episode: None,
                    tagged_aliases: vec![],
                    context: None,
                    rss_catch_up: None,
                    page_cursor: None,
                    ..Default::default()
                },
            }],
        };
        let parsed_request: PluginSearchPlanRequest =
            serde_json::from_slice(&serde_json::to_vec(&request).unwrap()).unwrap();
        assert_eq!(parsed_request.strategies[0].labels.len(), 2);

        let event = PluginSearchStrategyEvent {
            strategy_id: "strategy-1".into(),
            result: PluginResult::Err(PluginError {
                code: PluginErrorCode::RateLimited,
                public_message: "deferred".into(),
                debug_message: None,
                retry_after_seconds: Some(30),
                details: Some(PluginErrorDetails::IndexerSearch(
                    IndexerSearchPluginError::Deferred {
                        reason: IndexerSearchIncompleteReason::RateLimited,
                        retry_after_seconds: Some(30),
                    },
                )),
            }),
        };
        let parsed_event: PluginSearchStrategyEvent =
            serde_json::from_slice(&serde_json::to_vec(&event).unwrap()).unwrap();
        assert_eq!(parsed_event.strategy_id, "strategy-1");
        assert!(matches!(parsed_event.result, PluginResult::Err(_)));
    }

    #[test]
    fn subtitle_sync_mode_and_capabilities_round_trip() {
        let descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "enhanced-subtitle-sync".into(),
            name: "Enhanced Subtitle Sync".into(),
            version: "1.0.0".into(),
            sdk_version: SDK_VERSION.into(),
            sdk_constraint: current_sdk_constraint(),
            socket_permissions: vec![],
            provider: ProviderDescriptor::Subtitle(SubtitleDescriptor {
                provider_type: "enhanced-subtitle-sync".into(),
                provider_aliases: vec![],
                config_fields: vec![],
                default_base_url: None,
                allowed_hosts: vec![],
                capabilities: SubtitleCapabilities {
                    mode: SubtitleProviderMode::Sync,
                    sync: Some(SubtitleSyncCapabilities {
                        backend: Some("vendored-ffmpeg-wasm".into()),
                        decode_status: SubtitleSyncDecodeStatus::Complete,
                        supported_codecs: vec![
                            SubtitleSyncAudioCodec::Ac3,
                            SubtitleSyncAudioCodec::Eac3,
                        ],
                        decoded_codecs: vec![SubtitleSyncAudioCodec::Ac3],
                        pending_codecs: vec![SubtitleSyncAudioCodec::Eac3],
                        output_sample_format: Some("f32le".into()),
                        supports_mono_mixdown: true,
                        command_model: true,
                        operations: vec![
                            SubtitleSyncOperation::Align,
                            SubtitleSyncOperation::Probe,
                            SubtitleSyncOperation::DecodeWindow,
                        ],
                    }),
                    ..Default::default()
                },
            }),
        };

        let json = serde_json::to_string(&descriptor).unwrap();
        assert!(json.contains(r#""mode":"sync""#));
        assert!(json.contains(r#""command_model":true"#));
        let parsed: PluginDescriptor = serde_json::from_str(&json).unwrap();
        let subtitle = parsed.subtitle().unwrap();
        assert_eq!(subtitle.capabilities.mode, SubtitleProviderMode::Sync);
        assert_eq!(
            subtitle.capabilities.sync.as_ref().unwrap().operations,
            vec![
                SubtitleSyncOperation::Align,
                SubtitleSyncOperation::Probe,
                SubtitleSyncOperation::DecodeWindow,
            ]
        );
    }

    #[test]
    fn subtitle_sync_command_operation_round_trips() {
        let request = SubtitleSyncPluginProcessRequest {
            operation: SubtitleSyncPluginOperation::Align {
                request: Box::new(SubtitleSyncCommandAlignRequest {
                    input: SubtitleSyncCommandInputFile {
                        path: "/input/video.mkv".into(),
                    },
                    subtitle: SubtitleSyncCommandSubtitleFile {
                        path: "/subtitle/subtitle.srt".into(),
                        format: "srt".into(),
                        file_name: Some("subtitle.srt".into()),
                        encoding_hint: Some("utf-8".into()),
                    },
                    reference_subtitle: None,
                    output: SubtitleSyncCommandOutputTarget {
                        path: "/output/rewritten.srt".into(),
                        format: "srt".into(),
                    },
                    scratch_dir: "/scratch".into(),
                    media_metadata: Some(SubtitleSyncMediaMetadataSnapshot {
                        analysis_source: "scryer_import".into(),
                        container_format: Some("matroska".into()),
                        duration_seconds: Some(120),
                        video_codec: Some("h264".into()),
                        video_width: Some(1920),
                        video_height: Some(1080),
                        video_bitrate_kbps: None,
                        video_bit_depth: None,
                        video_hdr_format: None,
                        video_frame_rate: Some("23.976".into()),
                        video_profile: None,
                        audio_codec: Some("eac3".into()),
                        audio_profile: None,
                        audio_channels: Some(6),
                        audio_bitrate_kbps: None,
                        audio_languages: vec!["eng".into()],
                        audio_streams: vec![SubtitleSyncAudioStreamMetadata {
                            index: 0,
                            codec: Some("eac3".into()),
                            profile: None,
                            channels: Some(6),
                            language: Some("eng".into()),
                            name: Some("English".into()),
                            bitrate_kbps: None,
                        }],
                        subtitle_languages: vec![],
                        subtitle_codecs: vec![],
                        subtitle_streams: vec![],
                        has_multiaudio: false,
                        num_chapters: None,
                    }),
                    subtitle_spans: vec![],
                    max_offset_seconds: 60,
                    sync_options: Some(SubtitleSyncOptions::default()),
                    selector: Some(AudioStreamSelector::Default),
                    expected_codec: Some(SubtitleSyncAudioCodec::Eac3),
                }),
            },
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains(r#""kind":"align""#));
        let parsed: SubtitleSyncPluginProcessRequest = serde_json::from_str(&json).unwrap();
        assert!(matches!(
            parsed.operation,
            SubtitleSyncPluginOperation::Align { .. }
        ));
    }

    #[test]
    fn unknown_download_state_is_rejected() {
        let json = r#"{"client_item_id":"1","title":"x","state":"mystery"}"#;
        assert!(serde_json::from_str::<PluginDownloadItem>(json).is_err());
    }

    #[test]
    fn socket_permission_host_patterns_are_validated() {
        assert!(socket_host_pattern_is_valid("smtp.example.com"));
        assert!(socket_host_pattern_is_valid("*.example.com"));
        assert!(socket_host_pattern_is_valid("${smtp_host}"));
        assert!(!socket_host_pattern_is_valid("*"));
        assert!(!socket_host_pattern_is_valid("https://smtp.example.com"));
        assert!(!socket_host_pattern_is_valid("smtp.example.com:587"));
    }

    #[test]
    fn socket_permission_requires_ports_and_tls_modes() {
        let mut descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "email".into(),
            name: "Email".into(),
            version: "1.0.0".into(),
            sdk_version: SDK_VERSION.into(),
            sdk_constraint: current_sdk_constraint(),
            socket_permissions: vec![SocketPermission {
                host_pattern: "${smtp_host}".into(),
                ports: vec![],
                tls_modes: vec![SocketTlsMode::Starttls],
            }],
            provider: ProviderDescriptor::Notification(NotificationDescriptor {
                provider_type: "email".into(),
                provider_aliases: vec![],
                default_base_url: None,
                allowed_hosts: vec![],
                capabilities: NotificationCapabilities::default(),
                config_fields: vec![],
            }),
        };

        assert!(validate_plugin_descriptor_host_permissions(&descriptor).is_err());
        descriptor.socket_permissions[0].ports = vec![587];
        descriptor.socket_permissions[0].tls_modes = vec![];
        assert!(validate_plugin_descriptor_host_permissions(&descriptor).is_err());
        descriptor.socket_permissions[0].tls_modes = vec![SocketTlsMode::Starttls];
        assert!(validate_plugin_descriptor_host_permissions(&descriptor).is_ok());
    }

    #[test]
    fn v1_download_client_descriptor_defaults_v11_fields() {
        let json = r#"{
            "id":"qbittorrent",
            "name":"qBittorrent",
            "version":"0.1.0",
            "sdk_version":"1.0.0",
            "provider":{
                "kind":"download_client",
                "provider_type":"qbittorrent",
                "accepted_inputs":["magnet_uri","torrent_file"],
                "isolation_modes":["category","tag","directory"],
                "capabilities":{
                    "pause":true,
                    "resume":true,
                    "remove":true,
                    "mark_imported":true
                }
            }
        }"#;

        let parsed: PluginDescriptor = serde_json::from_str(json).unwrap();
        let ProviderDescriptor::DownloadClient(provider) = parsed.provider else {
            panic!("expected download client descriptor");
        };

        assert_eq!(
            provider.accepted_inputs,
            vec![DownloadInputKind::MagnetUri, DownloadInputKind::TorrentFile]
        );
        assert!(provider.capabilities.pause);
        assert!(!provider.capabilities.mark_imported_non_destructive);
        assert!(provider.capabilities.torrent.is_none());
    }

    #[test]
    fn non_destructive_import_mark_command_serializes_with_a_distinct_operation() {
        let command = command::PluginDownloadClientCommand::MarkImportedNonDestructive(
            PluginDownloadClientMarkImportedRequest {
                client_item_id: "ABCDEF".to_string(),
                info_hash: Some("ABCDEF".to_string()),
                title_id: None,
                title_name: None,
                category: None,
                post_import_isolation: Vec::new(),
                imported_path: None,
                download_path: None,
            },
        );
        let value = serde_json::to_value(command).unwrap();
        assert_eq!(
            value.get("operation").and_then(serde_json::Value::as_str),
            Some("mark_imported_non_destructive")
        );
    }

    #[test]
    fn v11_notification_descriptor_defaults_v12_fields() {
        let json = r#"{
            "id":"webhook",
            "name":"Webhook",
            "version":"0.1.0",
            "sdk_version":"1.1.0",
            "provider":{
                "kind":"notification",
                "provider_type":"webhook",
                "capabilities":{
                    "supports_rich_text":false,
                    "supports_images":false,
                    "supported_events":["test"]
                }
            }
        }"#;

        let parsed: PluginDescriptor = serde_json::from_str(json).unwrap();
        let ProviderDescriptor::Notification(provider) = parsed.provider else {
            panic!("expected notification descriptor");
        };

        assert_eq!(provider.capabilities.delivery_modes, Vec::new());
        assert!(!provider.capabilities.supports_coalescing);
        assert!(!provider.capabilities.event_options.supports_upgrade_filter);
    }

    #[test]
    fn v12_indexer_descriptor_defaults_v13_fields() {
        let json = r#"{
            "id":"torznab",
            "name":"Torznab",
            "version":"0.1.0",
            "sdk_version":"1.2.0",
            "provider":{
                "kind":"indexer",
                "provider_type":"torznab",
                "source_kind":"torrent",
                "capabilities":{
                    "rss":true,
                    "search":true,
                    "supported_ids":{"series":["tvdb_id"]},
                    "query_param":"q"
                }
            }
        }"#;

        let parsed: PluginDescriptor = serde_json::from_str(json).unwrap();
        let ProviderDescriptor::Indexer(provider) = parsed.provider else {
            panic!("expected indexer descriptor");
        };

        assert!(provider.capabilities.protocols.is_empty());
        assert!(provider.capabilities.feed_modes.is_empty());
        assert!(provider.capabilities.search_inputs.is_empty());
        assert!(provider.capabilities.supported_external_ids.is_empty());
        assert!(provider.capabilities.category_model.is_none());
        assert!(provider.capabilities.limits.is_none());
        assert!(provider.capabilities.torrent.is_none());
        assert!(provider.capabilities.response_features.is_none());
    }

    #[test]
    fn indexer_supported_ids_serialize_in_stable_key_order() {
        let descriptor = PluginDescriptor {
            settings: Vec::new(),
            id: "newznab".into(),
            name: "Newznab".into(),
            version: "1.0.0".into(),
            sdk_version: SDK_VERSION.into(),
            sdk_constraint: current_sdk_constraint(),
            socket_permissions: vec![],
            provider: ProviderDescriptor::Indexer(IndexerDescriptor {
                provider_type: "newznab".into(),
                provider_aliases: vec![],
                provider_profiles: vec![],
                source_kind: IndexerSourceKind::Usenet,
                capabilities: IndexerCapabilities {
                    supported_ids: HashMap::from([
                        ("series".into(), vec!["tvdb_id".into()]),
                        ("anime".into(), vec!["anidb_id".into()]),
                        ("movie".into(), vec!["imdb_id".into()]),
                    ]),
                    ..IndexerCapabilities::default()
                },
                scoring_policies: vec![],
                config_fields: vec![],
                allowed_hosts: vec![],
                rate_limit_seconds: None,
                search_semantics_version: Some(1),
                strategy_plan: None,
            }),
        };

        let json = serde_json::to_string(&descriptor).unwrap();
        let anime = json.find("\"anime\"").unwrap();
        let movie = json.find("\"movie\"").unwrap();
        let series = json.find("\"series\"").unwrap();

        assert!(anime < movie);
        assert!(movie < series);
    }

    #[test]
    fn torrent_capability_fixtures_round_trip() {
        let fixtures = torrent_capability_fixtures();
        for descriptor in fixtures {
            let json = serde_json::to_string(&descriptor).unwrap();
            let parsed: PluginDescriptor = serde_json::from_str(&json).unwrap();
            let ProviderDescriptor::DownloadClient(provider) = parsed.provider else {
                panic!("expected download client descriptor");
            };
            let torrent = provider
                .capabilities
                .torrent
                .expect("missing torrent capability");
            assert!(!torrent.supported_sources.is_empty());
        }
    }

    /// The closed enum `PluginErrorCode` was through SDK 3.17.0, exactly as it
    /// was derived. Guests built against it still decode host-call replies.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum LegacyPluginErrorCode {
        InvalidConfig,
        AuthFailed,
        RateLimited,
        UpstreamUnavailable,
        Unsupported,
        Temporary,
        Permanent,
    }

    const LEGACY_CODES: [(PluginErrorCode, LegacyPluginErrorCode); 7] = [
        (
            PluginErrorCode::InvalidConfig,
            LegacyPluginErrorCode::InvalidConfig,
        ),
        (
            PluginErrorCode::AuthFailed,
            LegacyPluginErrorCode::AuthFailed,
        ),
        (
            PluginErrorCode::RateLimited,
            LegacyPluginErrorCode::RateLimited,
        ),
        (
            PluginErrorCode::UpstreamUnavailable,
            LegacyPluginErrorCode::UpstreamUnavailable,
        ),
        (
            PluginErrorCode::Unsupported,
            LegacyPluginErrorCode::Unsupported,
        ),
        (PluginErrorCode::Temporary, LegacyPluginErrorCode::Temporary),
        (PluginErrorCode::Permanent, LegacyPluginErrorCode::Permanent),
    ];

    #[test]
    fn well_known_codes_keep_the_closed_enum_wire_form_on_json_and_postcard() {
        for (code, legacy) in LEGACY_CODES {
            assert_eq!(
                serde_json::to_string(&code).unwrap(),
                serde_json::to_string(&legacy).unwrap(),
            );
            assert_eq!(
                postcard::to_stdvec(&code).unwrap(),
                postcard::to_stdvec(&legacy).unwrap(),
                "{code:?}"
            );
            // Spelled as a string, a well-known code still takes the legacy form.
            let spelled = PluginErrorCode::Other(code.as_str().to_string());
            assert_eq!(spelled, code);
            assert_eq!(
                postcard::to_stdvec(&spelled).unwrap(),
                postcard::to_stdvec(&legacy).unwrap(),
                "{code:?}"
            );

            let from_old_guest: PluginErrorCode =
                postcard::from_bytes(&postcard::to_stdvec(&legacy).unwrap()).unwrap();
            assert!(matches!(
                (&from_old_guest, &code),
                (a, b) if std::mem::discriminant(a) == std::mem::discriminant(b)
            ));
            let to_old_guest: LegacyPluginErrorCode =
                postcard::from_bytes(&postcard::to_stdvec(&code).unwrap()).unwrap();
            assert_eq!(to_old_guest, legacy);
            let from_old_json: PluginErrorCode =
                serde_json::from_str(&serde_json::to_string(&legacy).unwrap()).unwrap();
            assert!(std::mem::discriminant(&from_old_json) == std::mem::discriminant(&code));
        }
    }

    #[test]
    fn any_other_code_is_open_and_round_trips_on_json_and_postcard() {
        let code = PluginErrorCode::from("invalid_username_password");
        assert!(!code.is_known());
        assert_eq!(code.as_str(), "invalid_username_password");
        assert_eq!(code.to_string(), "invalid_username_password");
        assert_eq!(format!("{code:?}"), "invalid_username_password");
        assert_eq!(
            PluginErrorCode::from(String::from("auth_failed")),
            PluginErrorCode::AuthFailed
        );
        assert!(matches!(
            PluginErrorCode::from("auth_failed"),
            PluginErrorCode::AuthFailed
        ));
        assert_eq!(format!("{:?}", PluginErrorCode::AuthFailed), "AuthFailed");

        assert_eq!(
            serde_json::to_string(&code).unwrap(),
            r#""invalid_username_password""#
        );
        let json: PluginErrorCode = serde_json::from_str(r#""invalid_username_password""#).unwrap();
        assert_eq!(json, code);
        let binary: PluginErrorCode =
            postcard::from_bytes(&postcard::to_stdvec(&code).unwrap()).unwrap();
        assert_eq!(binary, code);

        let error = PluginError {
            code: code.clone(),
            public_message: "Login refused".to_string(),
            debug_message: None,
            retry_after_seconds: None,
            details: None,
        };
        let decoded: PluginError =
            postcard::from_bytes(&postcard::to_stdvec(&error).unwrap()).unwrap();
        assert_eq!(decoded.code, code);
        let decoded: PluginError =
            serde_json::from_str(&serde_json::to_string(&error).unwrap()).unwrap();
        assert_eq!(decoded.code, code);
    }

    /// `PluginError` crosses the component host-call transport as postcard,
    /// which is positional: every field the deserializer reads must have been
    /// written. A `skip_serializing_if` on the optional fields would make the
    /// natural in-band `Unsupported` answer (both options `None`) undecodable
    /// by the guest — this pins the round trip so that attribute can never
    /// quietly return.
    #[test]
    fn plugin_error_round_trips_through_postcard_with_no_optional_fields() {
        let error = PluginError {
            code: PluginErrorCode::Unsupported,
            public_message: "x".to_string(),
            debug_message: None,
            retry_after_seconds: None,
            details: None,
        };

        let encoded = postcard::to_stdvec(&error).unwrap();
        let decoded: PluginError = postcard::from_bytes(&encoded).unwrap();

        assert!(matches!(decoded.code, PluginErrorCode::Unsupported));
        assert_eq!(decoded.public_message, "x");
        assert_eq!(decoded.debug_message, None);
        assert_eq!(decoded.retry_after_seconds, None);
        assert!(decoded.details.is_none());
    }

    #[test]
    fn torrent_helpers_choose_best_source_and_normalize_hashes() {
        let request = PluginDownloadClientAddRequest {
            source: PluginDownloadSource {
                kind: DownloadInputKind::TorrentUrl,
                download_url: Some("https://tracker.example/release.torrent".to_string()),
                magnet_uri: Some(
                    "magnet:?xt=urn:btih:ABCDEF0123456789ABCDEF0123456789ABCDEF01".to_string(),
                ),
                torrent_bytes_base64: Some("dG9ycmVudA==".to_string()),
                torrent_url: Some("https://tracker.example/release.torrent".to_string()),
                torrent_file_name: Some("release.torrent".to_string()),
                torrent_content_type: Some("application/x-bittorrent".to_string()),
                nzb_bytes_base64: None,
                nzb_file_name: None,
                nzb_content_type: None,
                source_title: None,
                source_password: None,
                password_candidates: Vec::new(),
                http: None,
            },
            release: PluginDownloadRelease {
                info_hash_hint: Some("abcdef0123456789abcdef0123456789abcdef01".to_string()),
                info_hash_v1: None,
                info_hash_v2: Some(
                    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
                ),
                seed_goal_seconds: Some(121),
                ..PluginDownloadRelease::default()
            },
            title: PluginDownloadTitle {
                title_id: Some("title-1".to_string()),
                title_name: "Example".to_string(),
                media_facet: "series".to_string(),
                title_slug: None,
                year: None,
                language: None,
                network: None,
                tags: Vec::new(),
            },
            routing: PluginDownloadRouting::default(),
            torrent: Some(PluginTorrentOptions {
                source_preference: vec![
                    DownloadInputKind::MagnetUri,
                    DownloadInputKind::TorrentBytes,
                    DownloadInputKind::TorrentUrl,
                ],
                ..PluginTorrentOptions::default()
            }),
        };

        let chosen = choose_source_kind(None, &request);
        assert_eq!(chosen, Some(DownloadInputKind::MagnetUri));
        assert_eq!(
            decode_torrent_bytes(&request.source).unwrap(),
            Some(b"torrent".to_vec())
        );
        assert_eq!(
            normalize_info_hash_pair(&request.release),
            (
                Some("abcdef0123456789abcdef0123456789abcdef01".to_string()),
                Some(
                    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string()
                )
            )
        );
        assert_eq!(
            seed_seconds_to_minutes(request.release.seed_goal_seconds),
            Some(3)
        );
    }

    #[test]
    fn torrent_helpers_choose_nzb_url_source() {
        let request = PluginDownloadClientAddRequest {
            source: PluginDownloadSource {
                kind: DownloadInputKind::NzbUrl,
                download_url: Some("https://indexer.example/release.nzb".to_string()),
                magnet_uri: None,
                torrent_bytes_base64: None,
                torrent_url: None,
                torrent_file_name: None,
                torrent_content_type: None,
                nzb_bytes_base64: None,
                nzb_file_name: Some("release.nzb".to_string()),
                nzb_content_type: Some("application/x-nzb".to_string()),
                source_title: None,
                source_password: None,
                password_candidates: Vec::new(),
                http: None,
            },
            release: PluginDownloadRelease::default(),
            title: PluginDownloadTitle {
                title_id: Some("title-1".to_string()),
                title_name: "Example".to_string(),
                media_facet: "series".to_string(),
                title_slug: None,
                year: None,
                language: None,
                network: None,
                tags: Vec::new(),
            },
            routing: PluginDownloadRouting::default(),
            torrent: None,
        };
        let capabilities = DownloadTorrentCapabilities {
            supported_sources: vec![DownloadInputKind::NzbUrl],
            ..DownloadTorrentCapabilities::default()
        };

        assert_eq!(
            choose_source_kind(Some(&capabilities), &request),
            Some(DownloadInputKind::NzbUrl)
        );
        assert_eq!(
            choose_source_kind(None, &request),
            Some(DownloadInputKind::NzbUrl)
        );
    }

    #[test]
    fn torrent_helpers_choose_nzb_bytes_source() {
        let request = PluginDownloadClientAddRequest {
            source: PluginDownloadSource {
                kind: DownloadInputKind::Nzb,
                download_url: Some("https://indexer.example/release.nzb".to_string()),
                magnet_uri: None,
                torrent_bytes_base64: None,
                torrent_url: None,
                torrent_file_name: None,
                torrent_content_type: None,
                nzb_bytes_base64: Some("bmti".to_string()),
                nzb_file_name: Some("release.nzb".to_string()),
                nzb_content_type: Some("application/x-nzb".to_string()),
                source_title: None,
                source_password: None,
                password_candidates: Vec::new(),
                http: None,
            },
            release: PluginDownloadRelease::default(),
            title: PluginDownloadTitle {
                title_id: Some("title-1".to_string()),
                title_name: "Example".to_string(),
                media_facet: "series".to_string(),
                title_slug: None,
                year: None,
                language: None,
                network: None,
                tags: Vec::new(),
            },
            routing: PluginDownloadRouting::default(),
            torrent: Some(PluginTorrentOptions {
                source_preference: vec![DownloadInputKind::Nzb, DownloadInputKind::NzbUrl],
                ..PluginTorrentOptions::default()
            }),
        };

        assert_eq!(
            choose_source_kind(None, &request),
            Some(DownloadInputKind::Nzb)
        );
    }

    #[test]
    fn torrent_helpers_do_not_treat_torrent_download_url_as_nzb_url() {
        let request = PluginDownloadClientAddRequest {
            source: PluginDownloadSource {
                kind: DownloadInputKind::TorrentUrl,
                download_url: Some("https://tracker.example/release.torrent".to_string()),
                magnet_uri: None,
                torrent_bytes_base64: None,
                torrent_url: None,
                torrent_file_name: Some("release.torrent".to_string()),
                torrent_content_type: Some("application/x-bittorrent".to_string()),
                nzb_bytes_base64: None,
                nzb_file_name: None,
                nzb_content_type: None,
                source_title: None,
                source_password: None,
                password_candidates: Vec::new(),
                http: None,
            },
            release: PluginDownloadRelease::default(),
            title: PluginDownloadTitle {
                title_id: Some("title-1".to_string()),
                title_name: "Example".to_string(),
                media_facet: "series".to_string(),
                title_slug: None,
                year: None,
                language: None,
                network: None,
                tags: Vec::new(),
            },
            routing: PluginDownloadRouting::default(),
            torrent: Some(PluginTorrentOptions {
                source_preference: vec![DownloadInputKind::NzbUrl],
                ..PluginTorrentOptions::default()
            }),
        };

        assert_eq!(
            choose_source_kind(None, &request),
            Some(DownloadInputKind::TorrentUrl)
        );
    }

    #[test]
    fn notification_capability_fixtures_round_trip() {
        let fixtures = notification_capability_fixtures();
        for descriptor in fixtures {
            let json = serde_json::to_string(&descriptor).unwrap();
            let parsed: PluginDescriptor = serde_json::from_str(&json).unwrap();
            let ProviderDescriptor::Notification(provider) = parsed.provider else {
                panic!("expected notification descriptor");
            };
            assert!(!provider.capabilities.delivery_modes.is_empty());
            assert!(!provider.capabilities.payload_formats.is_empty());
        }
    }

    #[test]
    fn indexer_capability_fixtures_round_trip() {
        let fixtures = indexer_capability_fixtures();
        for descriptor in fixtures {
            let json = serde_json::to_string(&descriptor).unwrap();
            let parsed: PluginDescriptor = serde_json::from_str(&json).unwrap();
            let ProviderDescriptor::Indexer(provider) = parsed.provider else {
                panic!("expected indexer descriptor");
            };
            assert!(!provider.capabilities.protocols.is_empty());
            assert!(!provider.capabilities.feed_modes.is_empty());
            assert!(!provider.capabilities.search_inputs.is_empty());
        }
    }

    #[test]
    fn indexer_capabilities_round_trip_supported_query_facets() {
        let capabilities = IndexerCapabilities {
            query_param: Some("q".to_string()),
            supported_query_facets: vec!["movie".to_string(), "anime".to_string()],
            ..IndexerCapabilities::default()
        };

        let json = serde_json::to_string(&capabilities).unwrap();
        assert!(json.contains("supported_query_facets"));

        let parsed: IndexerCapabilities = serde_json::from_str(&json).unwrap();
        assert_eq!(
            parsed.supported_query_facets,
            vec!["movie".to_string(), "anime".to_string()]
        );
    }

    #[test]
    fn indexer_helpers_normalize_ids_and_build_results() {
        let ids =
            normalize_external_ids([("imdb", "tt1234567"), ("tvdbid", "987"), ("aid", "18220")]);
        assert_eq!(ids.get("imdb_id"), Some(&"tt1234567".to_string()));
        assert_eq!(ids.get("tvdb_id"), Some(&"987".to_string()));
        assert_eq!(ids.get("anidb_id"), Some(&"18220".to_string()));

        let torrent = torrent_result(
            "Example.Torrent.Release",
            Some("magnet:?xt=urn:btih:abcdef0123456789abcdef0123456789abcdef01".to_string()),
        );
        assert_eq!(torrent.source_kind, Some(IndexerSourceKind::Torrent));
        assert_eq!(torrent.protocol, Some(IndexerProtocol::Torrent));

        let usenet = usenet_result(
            "Example.Usenet.Release",
            Some("https://example.invalid/release.nzb".to_string()),
        );
        assert_eq!(usenet.source_kind, Some(IndexerSourceKind::Usenet));
        assert_eq!(usenet.protocol, Some(IndexerProtocol::Usenet));
    }

    #[test]
    fn notification_helpers_emit_provider_neutral_shapes() {
        let request = sample_notification_request();

        let env = to_script_environment(&request);
        assert_eq!(
            env.get("SCRYER_NOTIFICATION_EVENT_TYPE"),
            Some(&"import_complete".to_string())
        );
        assert_eq!(
            env.get("SCRYER_TITLE_NAME"),
            Some(&"Example Show".to_string())
        );

        let webhook = to_webhook_json(&request);
        assert_eq!(webhook["event_type"], "import_complete");
        assert_eq!(webhook["title"]["name"], "Example Show");

        let embed = rich_embed_from_request(&request);
        assert_eq!(embed.title, "Import complete");
        assert_eq!(
            embed.image_url,
            Some("https://example.invalid/poster.jpg".to_string())
        );

        let second = PluginNotificationRequest {
            event_id: Some("evt-2".to_string()),
            file: Some(PluginNotificationFile {
                primary_path: Some("/library/Example Show/S01E02.mkv".to_string()),
                media_updates: vec![PluginNotificationMediaUpdate {
                    path: "/library/Example Show/S01E02.mkv".to_string(),
                    update_type: NotificationMediaUpdateType::Created,
                }],
            }),
            media_files: vec![PluginNotificationMediaFile {
                path: "/library/Example Show/S01E02.mkv".to_string(),
                ..PluginNotificationMediaFile::default()
            }],
            ..sample_notification_request()
        };
        let batches = coalesce_media_updates([&request, &second]);
        assert_eq!(batches.len(), 1);
        assert_eq!(
            batches[0].event_ids,
            vec!["evt-1".to_string(), "evt-2".to_string()]
        );
        assert_eq!(batches[0].media_files.len(), 2);
    }

    #[test]
    fn notification_media_request_payload_round_trips() {
        let request = PluginNotificationRequest {
            event_type: NotificationEventType::MediaRequestApproved,
            media_request: Some(PluginNotificationMediaRequest {
                request_id: Some("request-1".to_string()),
                library_id: Some("library-1".to_string()),
                status: Some("approved".to_string()),
                facet: Some("movie".to_string()),
                requested_quality_profile_id: Some("quality-requested".to_string()),
                requested_quality_profile_name: Some("Requested HD".to_string()),
                requested_monitor_type: None,
                approved_quality_profile_id: Some("quality-approved".to_string()),
                approved_quality_profile_name: Some("Approved HD".to_string()),
                created_title_id: Some("title-1".to_string()),
            }),
            ..sample_notification_request()
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"event_type\":\"media_request_approved\""));
        assert!(json.contains("\"media_request\""));

        let parsed: PluginNotificationRequest = serde_json::from_str(&json).unwrap();
        let media_request = parsed.media_request.expect("media request payload");
        assert_eq!(media_request.status.as_deref(), Some("approved"));
        assert_eq!(media_request.created_title_id.as_deref(), Some("title-1"));
    }

    #[test]
    fn notification_title_move_payload_round_trips_and_stays_optional() {
        let request = PluginNotificationRequest {
            event_type: NotificationEventType::TitleMoved,
            file: Some(PluginNotificationFile {
                primary_path: Some("/root-b/Example Film (2020)/film.mkv".to_string()),
                media_updates: vec![
                    PluginNotificationMediaUpdate {
                        path: "/root-a/Example Film (2020)/film.mkv".to_string(),
                        update_type: NotificationMediaUpdateType::Deleted,
                    },
                    PluginNotificationMediaUpdate {
                        path: "/root-b/Example Film (2020)/film.mkv".to_string(),
                        update_type: NotificationMediaUpdateType::Created,
                    },
                ],
            }),
            title_move: Some(PluginNotificationTitleMove {
                operation_type: Some("cross_library_transfer".to_string()),
                source_library_name: Some("Library A".to_string()),
                destination_library_name: Some("Library B".to_string()),
                source_path: Some("/root-a/Example Film (2020)".to_string()),
                destination_path: Some("/root-b/Example Film (2020)".to_string()),
                ..PluginNotificationTitleMove::default()
            }),
            ..sample_notification_request()
        };

        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["event_type"], "title_moved");
        assert_eq!(json["title_move"]["destination_library_name"], "Library B");
        let parsed: PluginNotificationRequest = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(parsed.title_move, request.title_move);

        // A request serialized before the field existed still decodes.
        let mut legacy = json;
        legacy.as_object_mut().unwrap().remove("title_move");
        let parsed: PluginNotificationRequest = serde_json::from_value(legacy).unwrap();
        assert!(parsed.title_move.is_none());
    }

    #[test]
    fn notification_quality_profile_name_round_trips_and_stays_optional() {
        let main = sample_notification_request();
        let json = serde_json::to_value(&main).unwrap();
        assert!(json.get("quality_profile_name").is_none(), "{json}");
        let parsed: PluginNotificationRequest = serde_json::from_value(json).unwrap();
        assert!(parsed.quality_profile_name.is_none());

        let added = PluginNotificationRequest {
            quality_profile_name: Some("Ultra HD".to_string()),
            ..sample_notification_request()
        };
        let json = serde_json::to_value(&added).unwrap();
        assert_eq!(json["quality_profile_name"], "Ultra HD");
        let parsed: PluginNotificationRequest = serde_json::from_value(json).unwrap();
        assert_eq!(parsed.quality_profile_name.as_deref(), Some("Ultra HD"));
        assert_eq!(
            to_script_environment(&added)
                .get("SCRYER_QUALITY_PROFILE_NAME")
                .map(String::as_str),
            Some("Ultra HD")
        );
        assert!(!to_script_environment(&main).contains_key("SCRYER_QUALITY_PROFILE_NAME"));
    }

    #[test]
    fn search_request_without_rss_catch_up_keeps_its_wire_shape() {
        let request = PluginSearchRequest {
            categories: vec!["5000".into()],
            limit: 100,
            ..PluginSearchRequest::default()
        };
        let json = serde_json::to_value(&request).unwrap();
        assert!(
            json.get("rss_catch_up").is_none(),
            "an absent marker must not reach plugins built against an older SDK"
        );

        // A request serialized before the field existed still decodes.
        let parsed: PluginSearchRequest =
            serde_json::from_value(serde_json::json!({"query": "", "categories": ["5000"]}))
                .unwrap();
        assert!(parsed.rss_catch_up.is_none());
    }

    #[test]
    fn search_request_rss_catch_up_round_trips() {
        let request = PluginSearchRequest {
            categories: vec!["5000".into()],
            rss_catch_up: Some(PluginRssCatchUp {
                last_seen_published_at: "2026-01-02T03:04:05+00:00".into(),
                last_seen_identity: Some("guid-sample-1".into()),
            }),
            ..PluginSearchRequest::default()
        };
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(
            json["rss_catch_up"],
            serde_json::json!({
                "last_seen_published_at": "2026-01-02T03:04:05+00:00",
                "last_seen_identity": "guid-sample-1",
            })
        );
        let parsed: PluginSearchRequest = serde_json::from_value(json).unwrap();
        assert_eq!(parsed.rss_catch_up, request.rss_catch_up);

        // The identity is optional on the wire.
        let date_only: PluginRssCatchUp = serde_json::from_value(
            serde_json::json!({"last_seen_published_at": "2026-01-02T03:04:05+00:00"}),
        )
        .unwrap();
        assert!(date_only.last_seen_identity.is_none());
        assert!(
            !serde_json::to_string(&date_only)
                .unwrap()
                .contains("last_seen_identity")
        );
    }

    #[test]
    fn rss_catch_up_identity_follows_the_host_field_order() {
        let mut result = PluginSearchResult {
            title: "Sample.Show.S01E01.1080p".into(),
            ..PluginSearchResult::default()
        };
        assert_eq!(
            PluginRssCatchUp::identity_of(&result),
            "Sample.Show.S01E01.1080p"
        );
        result.download_url = Some("https://indexer.invalid/get/1".into());
        assert_eq!(
            PluginRssCatchUp::identity_of(&result),
            "https://indexer.invalid/get/1"
        );
        result.link = Some("https://indexer.invalid/details/1".into());
        assert_eq!(
            PluginRssCatchUp::identity_of(&result),
            "https://indexer.invalid/details/1"
        );
        result.guid = Some("guid-sample-1".into());
        assert_eq!(PluginRssCatchUp::identity_of(&result), "guid-sample-1");

        let marker = PluginRssCatchUp {
            last_seen_published_at: "2026-01-02T03:04:05+00:00".into(),
            last_seen_identity: Some("guid-sample-1".into()),
        };
        assert!(marker.names(&result));
        let date_only = PluginRssCatchUp {
            last_seen_identity: None,
            ..marker
        };
        assert!(!date_only.names(&result));
    }

    #[test]
    fn paged_search_fields_skip_when_unset_and_old_json_still_decodes() {
        let request = serde_json::to_value(PluginSearchRequest {
            query: "Sample Show".into(),
            limit: 100,
            ..PluginSearchRequest::default()
        })
        .unwrap();
        assert!(
            request.get("page_cursor").is_none(),
            "an absent cursor must not reach plugins built against an older SDK"
        );
        assert!(request.get("host_caps").is_none());
        assert!(request.get("recent_paging").is_none());
        assert!(request.get("nab").is_none());
        let response = serde_json::to_value(PluginSearchResponse::default()).unwrap();
        assert!(response.get("next_cursor").is_none());
        let limits = serde_json::to_value(IndexerLimitCapabilities {
            page_size: Some(100),
            ..IndexerLimitCapabilities::default()
        })
        .unwrap();
        assert!(limits.get("paged_search").is_none());

        // Payloads serialized before the fields existed still decode.
        let parsed: PluginSearchRequest =
            serde_json::from_value(serde_json::json!({"query": "Sample Show", "limit": 1000}))
                .unwrap();
        assert!(parsed.page_cursor.is_none());
        assert!(parsed.host_caps.is_none());
        assert!(!parsed.recent_paging);
        assert!(parsed.nab.is_none());
        let parsed: PluginSearchResponse =
            serde_json::from_value(serde_json::json!({"results": [], "api_current": 3})).unwrap();
        assert!(parsed.next_cursor.is_none());
        let parsed: IndexerLimitCapabilities =
            serde_json::from_value(serde_json::json!({"page_size": 100, "max_pages": 30})).unwrap();
        assert!(!parsed.paged_search);
    }

    #[test]
    fn paged_search_fields_round_trip() {
        let request = PluginSearchRequest {
            query: "Sample Show".into(),
            page_cursor: Some("offset:300".into()),
            ..PluginSearchRequest::default()
        };
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["page_cursor"], "offset:300");
        let parsed: PluginSearchRequest = serde_json::from_value(json).unwrap();
        assert_eq!(parsed.page_cursor.as_deref(), Some("offset:300"));

        let response = PluginSearchResponse {
            next_cursor: Some("offset:400".into()),
            ..PluginSearchResponse::default()
        };
        let json = serde_json::to_value(&response).unwrap();
        assert_eq!(json["next_cursor"], "offset:400");
        let parsed: PluginSearchResponse = serde_json::from_value(json).unwrap();
        assert_eq!(parsed.next_cursor.as_deref(), Some("offset:400"));

        let limits = IndexerLimitCapabilities {
            paged_search: true,
            ..IndexerLimitCapabilities::default()
        };
        let json = serde_json::to_value(&limits).unwrap();
        assert_eq!(json["paged_search"], true);
        let parsed: IndexerLimitCapabilities = serde_json::from_value(json).unwrap();
        assert!(parsed.paged_search);

        // The cursor survives the strategy-event envelope the host decodes.
        let event = PluginSearchStrategyEvent {
            strategy_id: "strategy-1".into(),
            result: PluginResult::Ok(response),
        };
        let parsed: PluginSearchStrategyEvent =
            serde_json::from_slice(&serde_json::to_vec(&event).unwrap()).unwrap();
        match parsed.result {
            PluginResult::Ok(response) => {
                assert_eq!(response.next_cursor.as_deref(), Some("offset:400"))
            }
            other => panic!("expected a response, got {other:?}"),
        }
    }

    #[test]
    fn paged_response_bound_follows_the_declared_page_size() {
        let declared = IndexerLimitCapabilities {
            page_size: Some(50),
            max_page_size: Some(100),
            ..IndexerLimitCapabilities::default()
        };
        assert_eq!(declared.paged_response_bound(0), Some(100));
        assert_eq!(declared.paged_response_bound(1000), Some(100));
        assert_eq!(declared.paged_response_bound(25), Some(25));
        let page_size_only = IndexerLimitCapabilities {
            page_size: Some(50),
            ..IndexerLimitCapabilities::default()
        };
        assert_eq!(page_size_only.paged_response_bound(1000), Some(50));
        assert_eq!(
            IndexerLimitCapabilities::default().paged_response_bound(1000),
            None
        );
    }

    #[test]
    fn committed_schema_matches_generated_types() {
        let schema_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("schemas/plugin-sdk-v3.schema.json");
        let expected = std::fs::read_to_string(schema_path).unwrap();
        assert_eq!(expected, plugin_sdk_schema_json());
    }

    #[test]
    fn http_release_without_resources_offers_only_the_provider_page() {
        let release = PluginHttpRelease {
            provider: "youtube".to_string(),
            item_id: "abc123".to_string(),
            page_url: "https://video.example/watch?v=abc123".to_string(),
            ..PluginHttpRelease::default()
        };
        assert_eq!(
            release.offered_transports(),
            vec![HttpTransport::ProviderPage]
        );

        let direct_only = DownloadHttpCapabilities {
            transports: vec![HttpTransport::DirectFile],
            ..DownloadHttpCapabilities::default()
        };
        assert!(!direct_only.accepts(&release));

        let page_capable = DownloadHttpCapabilities {
            transports: vec![HttpTransport::ProviderPage, HttpTransport::DirectFile],
            ..DownloadHttpCapabilities::default()
        };
        assert!(page_capable.accepts(&release));

        let other_provider_only = DownloadHttpCapabilities {
            transports: vec![HttpTransport::ProviderPage],
            providers: vec!["mediathekviewweb".to_string()],
            ..DownloadHttpCapabilities::default()
        };
        assert!(!other_provider_only.accepts(&release));
    }

    #[test]
    fn http_release_offered_transports_deduplicate_resources() {
        let resource = |transport: HttpTransport| PluginHttpResource {
            transport,
            role: HttpResourceRole::Muxed,
            url: "https://cdn.example/file.mp4".to_string(),
            expires_at: None,
            headers: Vec::new(),
            auth_ref: None,
            size_bytes: None,
            size_estimate: None,
            validators: PluginHttpValidators::default(),
            container: None,
            video: None,
            audio: None,
            subtitle: None,
            separate_tracks: false,
            range_support: HttpRangeSupport::Unknown,
        };
        let release = PluginHttpRelease {
            provider: "internet_archive".to_string(),
            item_id: "item".to_string(),
            page_url: "https://archive.example/details/item".to_string(),
            resources: vec![
                resource(HttpTransport::DirectFile),
                resource(HttpTransport::DirectFile),
                resource(HttpTransport::Hls),
            ],
            ..PluginHttpRelease::default()
        };
        assert_eq!(
            release.offered_transports(),
            vec![HttpTransport::DirectFile, HttpTransport::Hls]
        );
    }

    #[test]
    fn http_download_source_round_trips_through_json() {
        let source = PluginDownloadSource {
            kind: DownloadInputKind::HttpResource,
            download_url: None,
            magnet_uri: None,
            torrent_bytes_base64: None,
            torrent_url: None,
            torrent_file_name: None,
            torrent_content_type: None,
            nzb_bytes_base64: None,
            nzb_file_name: None,
            nzb_content_type: None,
            source_title: Some("Example.Upload.2024.1080p".to_string()),
            source_password: None,
            password_candidates: Vec::new(),
            http: Some(PluginHttpDownloadSource {
                release: PluginHttpRelease {
                    provider: "youtube".to_string(),
                    item_id: "abc123".to_string(),
                    page_url: "https://video.example/watch?v=abc123".to_string(),
                    ..PluginHttpRelease::default()
                },
                selected: PluginHttpSelection {
                    transport_preference: vec![HttpTransport::ProviderPage],
                    max_height: Some(1080),
                    audio_languages: vec!["en".to_string()],
                    subtitle_mode: HttpSubtitleMode::SidecarPreferred,
                    ..PluginHttpSelection::default()
                },
                policy: PluginHttpPolicy {
                    output_basename: "Example.Upload.2024.1080p".to_string(),
                    expected_duration_seconds: Some(1_200),
                    ..PluginHttpPolicy::default()
                },
            }),
        };
        let json = serde_json::to_value(&source).unwrap();
        assert_eq!(json["kind"], "http_resource");
        assert_eq!(
            json["http"]["selected"]["subtitle_mode"],
            "sidecar_preferred"
        );
        assert_eq!(json["http"]["policy"]["verify"]["require_video"], true);
        let parsed: PluginDownloadSource = serde_json::from_value(json).unwrap();
        assert_eq!(parsed.http, source.http);

        let legacy: PluginDownloadSource =
            serde_json::from_str(r#"{"kind":"nzb_url","download_url":"https://x.example/a.nzb"}"#)
                .unwrap();
        assert!(legacy.http.is_none());
    }

    #[test]
    fn category_scoped_feedback_capability_defaults_to_disabled() {
        let capabilities: DownloadClientCapabilities = serde_json::from_str("{}").unwrap();
        assert!(!capabilities.category_scoped_feedback);
    }

    #[test]
    fn dynamic_config_fields_capability_is_opt_in_and_omitted_for_old_plugins() {
        let capabilities: IndexerCapabilities = serde_json::from_str("{}").unwrap();
        assert!(capabilities.dynamic_config_fields.is_none());
        assert!(
            serde_json::to_value(IndexerCapabilities::default())
                .unwrap()
                .get("dynamic_config_fields")
                .is_none()
        );
        let declared: IndexerCapabilities = serde_json::from_value(serde_json::json!({
            "dynamic_config_fields": { "trigger_keys": ["definition"] }
        }))
        .unwrap();
        assert_eq!(
            declared.dynamic_config_fields,
            Some(DynamicConfigFieldsCapability {
                trigger_keys: vec!["definition".into()],
            })
        );
    }

    #[test]
    fn config_fields_action_payloads_round_trip_through_the_action_envelope() {
        use crate::command::{
            CONFIG_FIELDS_ACTION, ConfigFieldsRequest, ConfigFieldsResponse, PluginActionRequest,
            PluginActionResponse,
        };

        let request = PluginActionRequest {
            action: CONFIG_FIELDS_ACTION.into(),
            payload: serde_json::to_value(ConfigFieldsRequest {
                values: BTreeMap::from([("definition".into(), "sample-tracker".into())]),
            })
            .unwrap(),
        };
        let wire = serde_json::to_value(&request).unwrap();
        assert_eq!(
            wire,
            serde_json::json!({
                "action": "config_fields",
                "payload": { "values": { "definition": "sample-tracker" } }
            })
        );
        let parsed: ConfigFieldsRequest = serde_json::from_value(
            serde_json::from_value::<PluginActionRequest>(wire)
                .unwrap()
                .payload,
        )
        .unwrap();
        assert_eq!(parsed.values["definition"], "sample-tracker");
        let empty: ConfigFieldsRequest = serde_json::from_value(serde_json::json!({})).unwrap();
        assert!(empty.values.is_empty());

        let response = ConfigFieldsResponse {
            fields: vec![ConfigFieldDef {
                key: "apikey".into(),
                label: "API Key".into(),
                field_type: ConfigFieldType::Password,
                required: true,
                ..ConfigFieldDef::default()
            }],
            hidden_field_keys: vec!["username".into(), "password".into()],
        };
        let envelope = PluginActionResponse {
            payload: serde_json::to_value(&response).unwrap(),
        };
        let wire = serde_json::to_value(PluginResult::Ok(envelope)).unwrap();
        let PluginResult::Ok(decoded) =
            serde_json::from_value::<PluginResult<PluginActionResponse>>(wire).unwrap()
        else {
            panic!("expected an ok action response");
        };
        let decoded: ConfigFieldsResponse = serde_json::from_value(decoded.payload).unwrap();
        assert_eq!(decoded, response);

        // A plugin with nothing to add may answer with an empty object.
        let nothing: ConfigFieldsResponse = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(nothing, ConfigFieldsResponse::default());
        assert_eq!(
            serde_json::to_value(ConfigFieldsResponse::default()).unwrap(),
            serde_json::json!({})
        );
    }

    #[test]
    fn notification_schema_stays_provider_neutral() {
        let schema = plugin_sdk_schema_json();
        assert!(!schema.contains("Sonarr"));
    }

    #[test]
    fn notification_schema_includes_media_request_events() {
        let schema = plugin_sdk_schema_json();
        for event_type in [
            "media_request_submitted",
            "media_request_approved",
            "media_request_rejected",
            "media_request_canceled",
        ] {
            assert!(schema.contains(event_type));
        }
        assert!(schema.contains("PluginNotificationMediaRequest"));
    }

    fn torrent_capability_fixtures() -> Vec<PluginDescriptor> {
        vec![
            download_fixture(
                "qbittorrent",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                        DownloadInputKind::TorrentFile,
                    ],
                    preferred_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentBytes,
                        DownloadInputKind::TorrentUrl,
                    ],
                    isolation_modes: vec![
                        DownloadIsolationMode::Category,
                        DownloadIsolationMode::Tag,
                        DownloadIsolationMode::Directory,
                    ],
                    post_import_isolation_modes: vec![DownloadIsolationMode::Category],
                    supports_seed_ratio_limit: true,
                    supports_seed_time_limit: true,
                    supports_start_paused: true,
                    supports_force_start: true,
                    host_fs_required: false,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "transmission",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    preferred_sources: vec![DownloadInputKind::MagnetUri],
                    isolation_modes: vec![
                        DownloadIsolationMode::Label,
                        DownloadIsolationMode::Directory,
                    ],
                    supports_seed_ratio_limit: true,
                    supports_seed_time_limit: true,
                    supports_start_paused: true,
                    host_fs_required: false,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "deluge",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![
                        DownloadIsolationMode::Label,
                        DownloadIsolationMode::Directory,
                    ],
                    post_import_isolation_modes: vec![DownloadIsolationMode::Label],
                    supports_seed_ratio_limit: true,
                    supports_seed_time_limit: true,
                    removes_on_seed_limit: true,
                    supports_start_paused: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "rtorrent",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![
                        DownloadIsolationMode::Category,
                        DownloadIsolationMode::View,
                    ],
                    post_import_isolation_modes: vec![DownloadIsolationMode::View],
                    supports_start_paused: true,
                    supports_queue_placement: true,
                    supports_priority_hint: true,
                    client_id_may_differ_from_info_hash: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "flood",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![
                        DownloadIsolationMode::Tag,
                        DownloadIsolationMode::Directory,
                    ],
                    post_import_isolation_modes: vec![DownloadIsolationMode::Tag],
                    reports_content_paths: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "aria2",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    reports_content_paths: true,
                    reports_metadata_only: true,
                    client_id_may_differ_from_info_hash: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "freebox",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![
                        DownloadIsolationMode::Category,
                        DownloadIsolationMode::Directory,
                    ],
                    supports_seed_ratio_limit: true,
                    supports_start_paused: true,
                    supports_queue_placement: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "downloadstation",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![
                        DownloadIsolationMode::Category,
                        DownloadIsolationMode::Directory,
                    ],
                    supports_seed_ratio_limit: true,
                    supports_start_paused: true,
                    supports_queue_placement: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "rqbit",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    reports_metadata_only: true,
                    client_id_may_differ_from_info_hash: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "hadouken",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![DownloadIsolationMode::Label],
                    supports_seed_ratio_limit: true,
                    supports_seed_time_limit: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "tribler",
                DownloadTorrentCapabilities {
                    supported_sources: vec![DownloadInputKind::MagnetUri],
                    preferred_sources: vec![DownloadInputKind::MagnetUri],
                    supports_safe_seeding: true,
                    supports_anonymity_hops: true,
                    supports_selected_files: true,
                    reports_metadata_only: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "blackhole",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                        DownloadInputKind::TorrentFile,
                    ],
                    preferred_sources: vec![
                        DownloadInputKind::TorrentBytes,
                        DownloadInputKind::TorrentFile,
                    ],
                    host_fs_required: true,
                    client_id_may_differ_from_info_hash: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "utorrent",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![
                        DownloadIsolationMode::Label,
                        DownloadIsolationMode::Category,
                    ],
                    supports_seed_ratio_limit: true,
                    supports_seed_time_limit: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
            download_fixture(
                "vuze",
                DownloadTorrentCapabilities {
                    supported_sources: vec![
                        DownloadInputKind::MagnetUri,
                        DownloadInputKind::TorrentUrl,
                        DownloadInputKind::TorrentBytes,
                    ],
                    isolation_modes: vec![DownloadIsolationMode::Category],
                    supports_seed_ratio_limit: true,
                    supports_seed_time_limit: true,
                    ..DownloadTorrentCapabilities::default()
                },
            ),
        ]
    }

    fn download_fixture(
        provider_type: &str,
        torrent: DownloadTorrentCapabilities,
    ) -> PluginDescriptor {
        PluginDescriptor {
            settings: Vec::new(),
            id: provider_type.to_string(),
            name: provider_type.to_string(),
            version: "0.1.0".to_string(),
            sdk_version: SDK_VERSION.to_string(),
            sdk_constraint: current_sdk_constraint(),
            socket_permissions: vec![],
            provider: ProviderDescriptor::DownloadClient(DownloadClientDescriptor {
                provider_type: provider_type.to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                accepted_inputs: torrent.supported_sources.clone(),
                isolation_modes: torrent.isolation_modes.clone(),
                capabilities: DownloadClientCapabilities {
                    remove: true,
                    mark_imported: true,
                    host_fs_required: torrent.host_fs_required,
                    torrent: Some(torrent),
                    ..DownloadClientCapabilities::default()
                },
            }),
        }
    }

    fn notification_capability_fixtures() -> Vec<PluginDescriptor> {
        vec![
            notification_fixture(
                "generic_webhook",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::Webhook],
                    payload_formats: vec![NotificationPayloadFormat::StructuredJson],
                    supports_test: true,
                    ..NotificationCapabilities::default()
                },
            ),
            notification_fixture(
                "custom_script",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::CustomScript],
                    payload_formats: vec![NotificationPayloadFormat::ScriptEnvironment],
                    requires_host_process: true,
                    supports_test: true,
                    ..NotificationCapabilities::default()
                },
            ),
            notification_fixture(
                "discord_chat",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::Chat],
                    payload_formats: vec![
                        NotificationPayloadFormat::StructuredJson,
                        NotificationPayloadFormat::RichEmbed,
                    ],
                    supports_rich_text: true,
                    supports_images: true,
                    supports_test: true,
                    ..NotificationCapabilities::default()
                },
            ),
            notification_fixture(
                "email",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::Email],
                    payload_formats: vec![
                        NotificationPayloadFormat::PlainText,
                        NotificationPayloadFormat::Html,
                    ],
                    supports_rich_text: true,
                    ..NotificationCapabilities::default()
                },
            ),
            notification_fixture(
                "push",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::Push],
                    payload_formats: vec![NotificationPayloadFormat::PlainText],
                    supports_test: true,
                    ..NotificationCapabilities::default()
                },
            ),
            notification_fixture(
                "media_server_update",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::MediaServerUpdate],
                    payload_formats: vec![NotificationPayloadFormat::StructuredJson],
                    supports_batch: true,
                    supports_coalescing: true,
                    ..NotificationCapabilities::default()
                },
            ),
            notification_fixture(
                "external_sync",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::ExternalSync],
                    payload_formats: vec![NotificationPayloadFormat::StructuredJson],
                    supports_test: true,
                    ..NotificationCapabilities::default()
                },
            ),
            notification_fixture(
                "aggregator",
                NotificationCapabilities {
                    delivery_modes: vec![NotificationDeliveryMode::Aggregator],
                    payload_formats: vec![NotificationPayloadFormat::StructuredJson],
                    supports_batch: true,
                    supports_test: true,
                    ..NotificationCapabilities::default()
                },
            ),
        ]
    }

    fn notification_fixture(
        provider_type: &str,
        capabilities: NotificationCapabilities,
    ) -> PluginDescriptor {
        PluginDescriptor {
            settings: Vec::new(),
            id: provider_type.to_string(),
            name: provider_type.to_string(),
            version: "0.1.0".to_string(),
            sdk_version: SDK_VERSION.to_string(),
            sdk_constraint: current_sdk_constraint(),
            socket_permissions: vec![],
            provider: ProviderDescriptor::Notification(NotificationDescriptor {
                provider_type: provider_type.to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                capabilities,
            }),
        }
    }

    fn sample_notification_request() -> PluginNotificationRequest {
        PluginNotificationRequest {
            schema_version: NOTIFICATION_REQUEST_SCHEMA_VERSION,
            event_type: NotificationEventType::ImportComplete,
            event_id: Some("evt-1".to_string()),
            occurred_at: Some("2026-04-29T12:00:00Z".to_string()),
            correlation_id: Some("corr-1".to_string()),
            actor: Some(PluginNotificationActor {
                user_id: Some("user-1".to_string()),
            }),
            severity: Some(NotificationSeverity::Info),
            is_test: false,
            summary_title: "Import complete".to_string(),
            summary_message: "Imported Example Show.".to_string(),
            app: PluginNotificationApp {
                name: "Scryer".to_string(),
                version: "test".to_string(),
            },
            title: Some(PluginNotificationTitle {
                id: Some("title-1".to_string()),
                name: "Example Show".to_string(),
                facet: "series".to_string(),
                year: Some(2024),
                slug: Some("example-show".to_string()),
                path: Some("/library/Example Show".to_string()),
                overview: Some("Overview".to_string()),
                sort_title: Some("Example Show".to_string()),
                background_url: None,
                poster_url: Some("https://example.invalid/poster.jpg".to_string()),
                tags: vec!["tag-1".to_string()],
                aliases: vec!["Example Alias".to_string()],
                original_language: Some("ja".to_string()),
                original_country: Some("JP".to_string()),
                release_date: Some("2024-04-01".to_string()),
                runtime_minutes: Some(24),
                studio: Some("Studio".to_string()),
                network: Some("Network".to_string()),
                content_status: Some("Continuing".to_string()),
                external_ids: PluginNotificationExternalIds {
                    tvdb_id: Some("tvdb-1".to_string()),
                    by_source: BTreeMap::from([("tvdb".to_string(), vec!["tvdb-1".to_string()])]),
                    ..PluginNotificationExternalIds::default()
                },
            }),
            episode: Some(PluginNotificationEpisode {
                episode_ids: vec!["episode-1".to_string()],
                display: Some("S01E01".to_string()),
                ..PluginNotificationEpisode::default()
            }),
            episodes: vec![PluginNotificationEpisode {
                id: Some("episode-1".to_string()),
                episode_ids: vec!["episode-1".to_string()],
                display: Some("S01E01".to_string()),
                season_number: Some("1".to_string()),
                episode_number: Some("1".to_string()),
                title: Some("Pilot".to_string()),
                ..PluginNotificationEpisode::default()
            }],
            release: Some(PluginNotificationRelease {
                source_title: Some("Example.Show.S01E01.1080p.WEB-DL".to_string()),
                quality: Some("1080p".to_string()),
                provider: Some("RSS".to_string()),
                ..PluginNotificationRelease::default()
            }),
            download: Some(PluginNotificationDownload {
                download_id: Some("download-1".to_string()),
                client_name: Some("qBittorrent".to_string()),
                status: Some("completed".to_string()),
                ..PluginNotificationDownload::default()
            }),
            import: Some(PluginNotificationImport {
                import_id: Some("import-1".to_string()),
                source_path: Some("/downloads/Example.Show.S01E01.mkv".to_string()),
                dest_path: Some("/library/Example Show/S01E01.mkv".to_string()),
                imported_count: Some(1),
                status: Some("completed".to_string()),
                ..PluginNotificationImport::default()
            }),
            health: None,
            file: Some(PluginNotificationFile {
                primary_path: Some("/library/Example Show/S01E01.mkv".to_string()),
                media_updates: vec![PluginNotificationMediaUpdate {
                    path: "/library/Example Show/S01E01.mkv".to_string(),
                    update_type: NotificationMediaUpdateType::Created,
                }],
            }),
            media_files: vec![PluginNotificationMediaFile {
                id: Some("file-1".to_string()),
                path: "/library/Example Show/S01E01.mkv".to_string(),
                quality: Some("1080p".to_string()),
                video_codec: Some("h264".to_string()),
                audio_codec: Some("aac".to_string()),
                ..PluginNotificationMediaFile::default()
            }],
            application_update: None,
            manual_interaction: None,
            media_request: None,
            title_move: None,
            quality_profile_name: None,
        }
    }

    /// A descriptor written before the condition vocabulary existed must still
    /// load, and must mean "always shown, never additionally required, not
    /// advanced" — otherwise every shipped plugin changes shape on upgrade.
    #[test]
    fn config_field_without_condition_keys_keeps_prior_meaning() {
        let json = r#"{
            "key": "api_key",
            "label": "API Key",
            "field_type": "password",
            "required": false
        }"#;
        let field: ConfigFieldDef = serde_json::from_str(json).expect("legacy field should load");
        assert_eq!(field.key, "api_key");
        assert_eq!(field.field_type, ConfigFieldType::Password);
        assert_eq!(field.visible_when, None);
        assert_eq!(field.required_when, None);
        assert!(!field.advanced);
    }

    /// The reverse direction: a plugin built against a newer SDK must not brick
    /// an older host. Nothing here sets `deny_unknown_fields`, and this test is
    /// what keeps it that way.
    #[test]
    fn config_field_ignores_keys_a_newer_sdk_might_add() {
        let json = r#"{
            "key": "api_key",
            "label": "API Key",
            "field_type": "password",
            "some_future_key": {"nested": true}
        }"#;
        let field: ConfigFieldDef =
            serde_json::from_str(json).expect("unknown keys should be ignored");
        assert_eq!(field.key, "api_key");
    }

    /// A field without `folder_access` keeps meaning "no folder", and a field
    /// that asks for one says so on the wire only when it does.
    #[test]
    fn folder_access_is_absent_unless_a_field_asks_for_it() {
        let legacy: ConfigFieldDef = serde_json::from_str(
            r#"{"key": "watch_folder", "label": "Watch Folder", "field_type": "path"}"#,
        )
        .expect("a field from an older plugin should load");
        assert_eq!(legacy.folder_access, None);
        assert!(
            !serde_json::to_string(&legacy)
                .unwrap()
                .contains("folder_access")
        );

        let field = ConfigFieldDef {
            key: "watch_folder".to_string(),
            label: "Watch Folder".to_string(),
            field_type: ConfigFieldType::Path,
            folder_access: Some(ConfigFolderAccess::ReadWrite),
            ..ConfigFieldDef::default()
        };
        let json = serde_json::to_value(&field).unwrap();
        assert_eq!(json["folder_access"], "read_write");
        let back: ConfigFieldDef = serde_json::from_value(json).unwrap();
        assert_eq!(back, field);
        assert_eq!(
            serde_json::from_str::<ConfigFolderAccess>(r#""read""#).unwrap(),
            ConfigFolderAccess::Read
        );
    }

    #[test]
    fn config_field_round_trips_conditions_and_advanced() {
        let field = ConfigFieldDef {
            key: "definition_yaml".to_string(),
            label: "Cardigann Definition".to_string(),
            field_type: ConfigFieldType::Multiline,
            visible_when: Some(FieldCondition {
                key: "definition".to_string(),
                op: ConditionOp::Eq,
                values: vec!["custom".to_string()],
            }),
            required_when: Some(FieldCondition {
                key: "definition".to_string(),
                op: ConditionOp::In,
                values: vec!["custom".to_string(), "byo".to_string()],
            }),
            advanced: true,
            ..Default::default()
        };
        let encoded = serde_json::to_string(&field).expect("field should encode");
        let decoded: ConfigFieldDef = serde_json::from_str(&encoded).expect("field should decode");
        assert_eq!(decoded, field);
    }

    /// `non_empty` carries no values, and `values` is skipped when empty. The
    /// operator has to survive that on its own rather than being inferred from
    /// the payload.
    #[test]
    fn non_empty_condition_round_trips_without_values() {
        let condition = FieldCondition {
            key: "cookie".to_string(),
            op: ConditionOp::NonEmpty,
            values: vec![],
        };
        let encoded = serde_json::to_string(&condition).expect("condition should encode");
        assert!(
            !encoded.contains("values"),
            "empty values should be skipped"
        );
        let decoded: FieldCondition =
            serde_json::from_str(&encoded).expect("condition should decode");
        assert_eq!(decoded, condition);
    }

    #[test]
    fn filtered_select_is_a_distinct_field_type() {
        let decoded: ConfigFieldType =
            serde_json::from_str("\"filtered_select\"").expect("variant should decode");
        assert_eq!(decoded, ConfigFieldType::FilteredSelect);
        assert_ne!(ConfigFieldType::FilteredSelect, ConfigFieldType::Select);
    }

    /// Adding `info` leaves every existing field type's wire name unchanged.
    #[test]
    fn info_field_type_is_additive_on_the_wire() {
        for (field_type, wire) in [
            (ConfigFieldType::String, "string"),
            (ConfigFieldType::Password, "password"),
            (ConfigFieldType::Multiline, "multiline"),
            (ConfigFieldType::Bool, "bool"),
            (ConfigFieldType::Select, "select"),
            (ConfigFieldType::FilteredSelect, "filtered_select"),
            (ConfigFieldType::Number, "number"),
            (ConfigFieldType::Path, "path"),
            (ConfigFieldType::Tag, "tag"),
            (ConfigFieldType::Info, "info"),
        ] {
            assert_eq!(
                serde_json::to_string(&field_type).unwrap(),
                format!("\"{wire}\"")
            );
            let decoded: ConfigFieldType = serde_json::from_str(&format!("\"{wire}\"")).unwrap();
            assert_eq!(decoded, field_type);
        }
        let decoded: ConfigFieldType = serde_json::from_str("\"secret\"").unwrap();
        assert_eq!(decoded, ConfigFieldType::Password);
    }

    #[test]
    fn login_challenge_role_and_response_are_additive_on_the_wire() {
        assert_eq!(
            serde_json::to_string(&ConfigFieldRole::ConnectionUrl).unwrap(),
            "\"connection_url\""
        );
        assert_eq!(
            serde_json::to_string(&ConfigFieldRole::LoginChallengeAnswer).unwrap(),
            "\"login_challenge_answer\""
        );
        // The shape the Cardigann engine already answers `checkCaptcha` with.
        let decoded: crate::command::LoginChallengeResponse =
            serde_json::from_value(serde_json::json!({
                "captchaRequest": {
                    "type": "image",
                    "contentType": "image/png",
                    "imageData": "AQID"
                }
            }))
            .unwrap();
        let request = decoded.captcha_request.unwrap();
        assert_eq!(request.challenge_type, "image");
        assert_eq!(request.content_type, "image/png");
        assert_eq!(request.image_data, "AQID");
        assert_eq!(request.held_image, None);
        let held: crate::command::LoginChallengeResponse =
            serde_json::from_value(serde_json::json!({
                "captchaRequest": {
                    "type": "image",
                    "contentType": "image/png",
                    "heldImage": 3
                }
            }))
            .unwrap();
        let request = held.captcha_request.unwrap();
        assert_eq!(request.held_image, Some(3));
        assert_eq!(request.image_data, "");
        let nothing: crate::command::LoginChallengeResponse =
            serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(nothing.captcha_request, None);
    }
}

#[cfg(test)]
mod nab_contract_tests;

#[cfg(test)]
mod generator_contract_tests {
    use super::*;

    fn model(id: &str) -> PluginResource {
        PluginResource {
            id: id.to_string(),
            url: "https://models.example.test/synthetic.bin".to_string(),
            blake3: "a".repeat(64),
            size_bytes: 1024,
            languages: vec!["eng".to_string()],
        }
    }

    #[test]
    fn a_generator_without_input_kinds_takes_a_media_file() {
        let capabilities: SubtitleCapabilities =
            serde_json::from_str(r#"{"mode":"generator"}"#).unwrap();
        assert_eq!(
            capabilities.generator_input_kinds(),
            vec![SubtitleGeneratorInputKind::MediaFile]
        );
        assert!(!capabilities.generates_from_image_codec(SubtitleImageCodec::Pgs));
        let value = serde_json::to_value(&capabilities).unwrap();
        for field in [
            "generator_inputs",
            "image_subtitle_codecs",
            "generator_resources",
        ] {
            assert!(value.get(field).is_none(), "{field} is omitted when empty");
        }
    }

    #[test]
    fn an_image_generator_names_its_codec() {
        let capabilities: SubtitleCapabilities = serde_json::from_str(
            r#"{"mode":"generator","generator_inputs":["image_subtitle_stream"],"image_subtitle_codecs":["pgs"]}"#,
        )
        .unwrap();
        assert!(capabilities.generates_from_image_codec(SubtitleImageCodec::Pgs));
        assert_eq!(
            capabilities.generator_input_kinds(),
            vec![SubtitleGeneratorInputKind::ImageSubtitleStream]
        );
    }

    #[test]
    fn a_pre_3_23_generate_request_reads_as_a_media_file_without_resources() {
        let request: SubtitlePluginGenerateRequest = serde_json::from_str(
            r#"{"media_kind":"movie","input":{"path":"/input/a.mkv","mime_type":"video/x-matroska","duration_seconds":60,"size_bytes":10,"checksum":"x"}}"#,
        )
        .unwrap();
        assert_eq!(request.input.kind, SubtitleGeneratorInputKind::MediaFile);
        assert!(request.input.image_codec.is_none());
        assert!(request.input.track.is_none());
        assert!(request.resources.is_empty());
    }

    #[test]
    fn resource_declarations_are_checked() {
        assert_eq!(model("eng.traineddata").validate(), Ok(()));
        for bad_id in ["", "..", "Eng", "a/b", &"x".repeat(65)] {
            assert_eq!(
                model(bad_id).validate(),
                Err(PluginResourceIssue::InvalidId),
                "{bad_id:?}"
            );
        }
        let mut http = model("m");
        http.url = "http://models.example.test/m".to_string();
        assert_eq!(http.validate(), Err(PluginResourceIssue::UrlNotHttps));
        let mut hash = model("m");
        hash.blake3 = "A".repeat(64);
        assert_eq!(hash.validate(), Err(PluginResourceIssue::InvalidBlake3));
        let mut empty = model("m");
        empty.size_bytes = 0;
        assert_eq!(empty.validate(), Err(PluginResourceIssue::InvalidSize));
        let mut huge = model("m");
        huge.size_bytes = MAX_PLUGIN_RESOURCE_BYTES + 1;
        assert_eq!(huge.validate(), Err(PluginResourceIssue::InvalidSize));
        let mut language = model("m");
        language.languages = vec!["en g".to_string()];
        assert_eq!(
            language.validate(),
            Err(PluginResourceIssue::InvalidLanguage)
        );
        assert_eq!(
            validate_plugin_resources(&[model("m"), model("m")]),
            Err((1, PluginResourceIssue::DuplicateId))
        );
    }

    #[test]
    fn a_vobsub_input_names_its_header_file() {
        let request: SubtitlePluginGenerateRequest = serde_json::from_str(
            r#"{"media_kind":"movie","input":{"path":"/input/track.spu","mime_type":"application/octet-stream","duration_seconds":60,"size_bytes":10,"checksum":"x","kind":"image_subtitle_stream","image_codec":"vobsub","codec_header_path":"/input/track.idx","codec_header_size_bytes":400,"track":{"language":"fra","forced":true}},"languages":["fra"],"resources":[{"id":"fra.traineddata","path":"/resources/fra.traineddata","size_bytes":5,"blake3":"aa"}]}"#,
        )
        .unwrap();
        assert_eq!(request.input.image_codec, Some(SubtitleImageCodec::Vobsub));
        assert_eq!(request.input.codec_header_size_bytes, Some(400));
        assert!(request.input.track.as_ref().unwrap().forced);
        assert_eq!(request.resources.len(), 1);
    }

    #[test]
    fn cleanup_is_off_unless_declared_and_round_trips_as_a_subtitle_operation() {
        let capabilities: SubtitleCapabilities =
            serde_json::from_str(r#"{"mode":"generator"}"#).unwrap();
        assert!(!capabilities.supports_text_cleanup);
        let command =
            crate::command::PluginSubtitleCommand::Cleanup(SubtitlePluginCleanupRequest {
                content_base64: String::new(),
                held_content: None,
                format: "srt".into(),
                language: "eng".into(),
                source: SubtitleCleanupSource::Download,
            });
        let value = serde_json::to_value(&command).unwrap();
        assert_eq!(value["operation"], "cleanup");
        assert_eq!(value["request"]["source"], "download");
        // Plugins built before the held payload require the field.
        assert_eq!(value["request"]["content_base64"], "");
        assert!(value["request"].get("held_content").is_none());
    }

    #[test]
    fn a_subtitle_reply_names_held_content_or_carries_it() {
        let held: SubtitlePluginDownloadResponse =
            serde_json::from_str(r#"{"held_content":3,"format":"srt"}"#).unwrap();
        assert_eq!(held.held_content, Some(3));
        assert!(held.content_base64.is_empty());

        let carried: SubtitlePluginDownloadResponse =
            serde_json::from_str(r#"{"content_base64":"QQ==","format":"srt"}"#).unwrap();
        assert_eq!(carried.held_content, None);
        assert_eq!(
            serde_json::to_string(&carried).unwrap(),
            r#"{"content_base64":"QQ==","format":"srt"}"#
        );
    }

    #[test]
    fn a_resource_without_languages_serves_every_request() {
        let mut shared = model("m");
        shared.languages.clear();
        assert!(shared.serves_language("fra"));
        assert!(model("m").serves_language("ENG"));
        assert!(!model("m").serves_language("fra"));
    }
}
