// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use thiserror::Error;
use uuid::Uuid;

pub mod download_identity;
pub mod import_space;
pub mod lists;
pub mod newznab_categories;
mod optical;
mod optical_draft;
mod optical_early_preview;
mod optical_read_cause;
mod optical_read_evidence;
pub use optical::*;
pub use optical_draft::*;
pub use optical_early_preview::*;
pub use optical_read_cause::*;
pub use optical_read_evidence::*;
pub mod publish_time;
pub mod title_naming;
pub mod title_normalization;
pub use lists::*;
mod profile_slot;
pub use profile_slot::{
    EffectiveProfileSlot, LibraryProfileSlot, LifecycleEvaluationKey, ProfileSlot,
    ProfileSlotPlacement, TitleProfileSlotOverride, effective_profile_slots,
};
pub mod number_words;
mod season_numbering;
pub use season_numbering::season_ordinal_from_title;
mod stored_facets;
pub use stored_facets::{StoredFacet, StoredFacets};
pub mod title_options;
pub use title_options::{
    AnimeFacts, AnimeMediaType, AnimeStatus, FillerPolicy, MonitorType, ParsedTitleTagBag,
    RecapPolicy, TitleOptions, TitleSettings, TitleSettingsPatch, TitleTagBagSource,
    is_reserved_title_tag, parse_title_tag_bag,
};
mod title_sort;
pub mod title_spelling;
pub use title_sort::{
    title_catalog_name_tie_key, title_catalog_sort_input, title_catalog_sort_key,
    title_catalog_sort_key_for_title,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Id(pub String);

impl Id {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }

    /// Generate an ID safe for use as a Rego package segment.
    /// Format: `r` + 32 hex chars (UUID without hyphens).
    pub fn new_rego_safe() -> Self {
        Self(format!("r{}", Uuid::new_v4().to_string().replace('-', "")))
    }
}

impl Default for Id {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum MediaFacet {
    #[default]
    Movie,
    Series,
    Anime,
}

impl MediaFacet {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Series => "series",
            Self::Anime => "anime",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "movie" => Some(Self::Movie),
            "series" => Some(Self::Series),
            "anime" => Some(Self::Anime),
            _ => None,
        }
    }

    /// Reads a stored facet. A value this build does not know is an error the
    /// caller must answer: it is never read as one of the known facets.
    pub fn from_stored(value: &str) -> Result<Self, UnreadableFacet> {
        Self::parse(value).ok_or(UnreadableFacet)
    }
}

/// A stored facet this build cannot read, as a newer build may have written.
/// Workflow reads leave such a row out; reads that protect folders and files
/// keep it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UnreadableFacet;

impl std::fmt::Display for UnreadableFacet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the stored facet is not one this version can read")
    }
}

impl std::error::Error for UnreadableFacet {}

pub fn default_library_id_for_facet(facet: &MediaFacet) -> String {
    format!("{}_default_library", facet.as_str())
}

pub fn default_library_slug_for_facet(facet: &MediaFacet) -> &'static str {
    match facet {
        MediaFacet::Movie => "movies",
        MediaFacet::Series => "series",
        MediaFacet::Anime => "anime",
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RootFolderEntry {
    pub path: String,
    #[serde(rename = "isDefault")]
    pub is_default: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryRoot {
    pub id: String,
    pub library_id: String,
    pub path: String,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

fn is_windows_drive_root(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() == 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\')
}

fn is_unc_share_root(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() < 3
        || !matches!(bytes[0], b'/' | b'\\')
        || !matches!(bytes[1], b'/' | b'\\')
        || matches!(bytes[2], b'/' | b'\\')
    {
        return false;
    }

    path[2..]
        .split(['/', '\\'])
        .filter(|segment| !segment.is_empty())
        .count()
        == 2
}

pub fn trim_library_root_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    if trimmed
        .chars()
        .all(|character| matches!(character, '/' | '\\'))
    {
        return trimmed.chars().next().unwrap_or('/').to_string();
    }
    if is_windows_drive_root(trimmed) || is_unc_share_root(trimmed) {
        return trimmed.to_string();
    }

    trimmed.trim_end_matches(['/', '\\']).to_string()
}

pub fn normalize_library_root_path(path: &str) -> String {
    let stored_path = trim_library_root_path(path);
    if stored_path.is_empty() {
        return stored_path;
    }
    let canonical_path = if is_unc_share_root(&stored_path) {
        stored_path.trim_end_matches(['/', '\\'])
    } else {
        stored_path.as_str()
    };

    #[cfg(windows)]
    {
        canonical_path.replace('/', "\\").to_ascii_lowercase()
    }

    #[cfg(not(windows))]
    {
        canonical_path.replace('\\', "/")
    }
}

/// Prefix marking a library root id as synthetic — allocated, never derived.
pub const SYNTHETIC_ROOT_ID_PREFIX: &str = "root_";

/// Allocate a fresh identity for a newly configured library root.
///
/// A root's id is opaque and permanent: it is minted once, when the root is
/// first configured, and is never recomputed. That is what lets a root's path be
/// a mutable attribute — changing where a root points does not change which root
/// it is, so titles keep valid references across path changes and consolidations
/// (FR-078). Resolving an *existing* root always means reading its stored id, not
/// recomputing one from its path.
pub fn allocate_root_folder_id() -> String {
    format!(
        "{SYNTHETIC_ROOT_ID_PREFIX}{}",
        uuid::Uuid::new_v4().simple()
    )
}

/// The pre-0204 path-derived root id.
///
/// **Legacy.** Root identity was a pure function of the platform-normalized path
/// until migration 0204 re-keyed roots onto synthetic ids. This survives for the
/// migration hooks that have to reproduce the old scheme to recognize and remap
/// it, and for resolving a legacy id a caller may still be holding through
/// `library_root_id_remaps`. New code allocates with [`allocate_root_folder_id`]
/// and resolves existing roots by reading `library_roots.id`.
pub fn root_folder_id_for_path(path: &str) -> String {
    root_folder_id_for_normalized_path(&normalize_library_root_path(path))
}

/// See [`root_folder_id_for_path`] — legacy, migration and lookup use only.
pub fn root_folder_id_for_normalized_path(normalized_path: &str) -> String {
    blake3::hash(normalized_path.as_bytes())
        .to_hex()
        .to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Library {
    pub id: String,
    pub facet: MediaFacet,
    pub name: String,
    pub slug: String,
    pub is_default: bool,
    pub roots: Vec<LibraryRoot>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MediaRequestStatus {
    Pending,
    Approved,
    Rejected,
    Canceled,
}

impl MediaRequestStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Canceled => "canceled",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "pending" => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaRequestRequester {
    pub user_id: String,
    pub username: String,
    pub avatar_url: Option<String>,
    pub requested_at: DateTime<Utc>,
}

/// [`MonitorType::Advanced`]'s code, as media requests and list routes store it.
pub const MONITOR_TYPE_ADVANCED: &str = MonitorType::Advanced.code();

/// External-id sources consulted, in order, when deriving a stable key for a
/// selected series movie.
const MONITOR_SELECTION_MOVIE_KEY_SOURCES: [&str; 5] = ["tvdb", "tmdb", "imdb", "anidb", "mal"];

/// One canon series movie the user chose to monitor under the `advanced`
/// monitor type.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MonitorSelectionMovie {
    pub name: String,
    pub external_ids: Vec<ExternalId>,
}

impl MonitorSelectionMovie {
    /// Stable `source:value` key used as the persisted row key. `None` when the
    /// movie carries none of the known id sources.
    pub fn canonical_key(&self) -> Option<String> {
        for source in MONITOR_SELECTION_MOVIE_KEY_SOURCES {
            if let Some(external_id) = self.external_ids.iter().find(|external_id| {
                external_id.source.trim().eq_ignore_ascii_case(source)
                    && !external_id.value.trim().is_empty()
            }) {
                return Some(format!("{source}:{}", external_id.value.trim()));
            }
        }
        None
    }

    fn matches_external_ids(&self, external_ids: &[ExternalId]) -> bool {
        self.external_ids.iter().any(|selected| {
            let selected_value = selected.value.trim();
            !selected_value.is_empty()
                && external_ids.iter().any(|candidate| {
                    candidate
                        .source
                        .trim()
                        .eq_ignore_ascii_case(selected.source.trim())
                        && candidate.value.trim() == selected_value
                })
        })
    }
}

/// The set of seasons and canon series movies to monitor under the `advanced`
/// monitor type. Anything absent from the selection is left unmonitored.
/// Season 0 (specials) is just another season number.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MonitorSelection {
    pub seasons: Vec<i32>,
    pub series_movies: Vec<MonitorSelectionMovie>,
}

impl MonitorSelection {
    pub fn is_empty(&self) -> bool {
        self.seasons.is_empty() && self.series_movies.is_empty()
    }

    /// Sorted, de-duplicated form. Movies without a canonical key are dropped:
    /// they cannot be persisted (the key is part of the primary key) and cannot
    /// be matched back to metadata.
    pub fn normalized(&self) -> Self {
        let mut seasons = self.seasons.clone();
        seasons.sort_unstable();
        seasons.dedup();

        let mut seen_keys = std::collections::BTreeSet::new();
        let mut series_movies = Vec::new();
        for movie in &self.series_movies {
            let Some(key) = movie.canonical_key() else {
                continue;
            };
            if !seen_keys.insert(key) {
                continue;
            }
            series_movies.push(movie.clone());
        }
        series_movies.sort_by(|left, right| {
            left.canonical_key()
                .unwrap_or_default()
                .cmp(&right.canonical_key().unwrap_or_default())
        });

        Self {
            seasons,
            series_movies,
        }
    }

    pub fn monitors_season(&self, season_number: i32) -> bool {
        self.seasons.contains(&season_number)
    }

    /// Everything either selection monitors, in normalized form.
    pub fn union(&self, other: &Self) -> Self {
        let mut merged = self.clone();
        merged.seasons.extend_from_slice(&other.seasons);
        merged
            .series_movies
            .extend(other.series_movies.iter().cloned());
        merged.normalized()
    }

    /// What this selection monitors that `previous` did not: its seasons
    /// missing from `previous`, and its movies sharing no id with one there.
    pub fn added_since(&self, previous: Option<&Self>) -> Self {
        let Some(previous) = previous else {
            return self.normalized();
        };
        Self {
            seasons: self
                .seasons
                .iter()
                .copied()
                .filter(|season| !previous.monitors_season(*season))
                .collect(),
            series_movies: self
                .series_movies
                .iter()
                .filter(|movie| !previous.monitors_series_movie(&movie.external_ids))
                .cloned()
                .collect(),
        }
        .normalized()
    }

    /// True when any selected movie shares an external id with the candidate.
    pub fn monitors_series_movie(&self, external_ids: &[ExternalId]) -> bool {
        self.series_movies
            .iter()
            .any(|movie| movie.matches_external_ids(external_ids))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MediaRequest {
    pub id: String,
    pub library_id: String,
    pub facet: MediaFacet,
    pub status: MediaRequestStatus,
    pub identity_fingerprint: String,
    pub title: String,
    pub sort_title: Option<String>,
    pub slug: Option<String>,
    pub poster_url: Option<String>,
    /// Background art captured at submit time, or `None` when the provider
    /// had none.
    pub background_url: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub language: Option<String>,
    pub content_status: Option<String>,
    pub rating_summary: TitleRatingSummary,
    pub requested_quality_profile_id: Option<String>,
    pub requested_quality_profile_name: Option<String>,
    pub requested_monitor_type: Option<String>,
    /// Season/series-movie picks captured when the requester chose the
    /// `advanced` monitor type. `None` for every other monitor type.
    pub requested_monitor_selection: Option<MonitorSelection>,
    /// Required audio languages the requester asked the new title to carry.
    /// `None` inherits the library's and facet's; an empty list requires
    /// nothing. The `original` token stays unresolved.
    #[serde(default)]
    pub requested_required_audio_languages: Option<Vec<String>>,
    /// Preferred audio languages, in order, the requester asked the new title
    /// to carry. `None` inherits; never an empty list.
    #[serde(default)]
    pub requested_preferred_audio_languages: Option<Vec<String>>,
    pub resolved_by_user_id: Option<String>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub created_title_id: Option<String>,
    pub approved_quality_profile_id: Option<String>,
    pub approved_quality_profile_name: Option<String>,
    /// Lease the requester asked for, in days. `None` means forever, which is
    /// the dialog default (plan 0003 A2).
    pub requested_lease_days: Option<i64>,
    /// Lease the approver granted. `None` on a pending request, and on an
    /// approved one it means the approver granted forever.
    pub approved_lease_days: Option<i64>,
    /// The [`RequestRuleDecisionRecord`] that decided this request, when rules
    /// were evaluated at all.
    pub decision_id: Option<String>,
    /// Rule sets that voted for the effective outcome.
    pub decided_by_rule_set_ids: Vec<String>,
    /// Tags the rules emitted, and the labels a list request's route applies,
    /// merged onto the created title at approval.
    pub policy_tags: Vec<String>,
    /// Versioned metadata snapshot captured at submit.
    /// A raw JSON string here: the typed snapshot lives in the application
    /// layer, so the domain carries the bytes and nothing interprets them.
    pub metadata_snapshot_json: String,
    pub external_ids: Vec<ExternalId>,
    pub requesters: Vec<MediaRequestRequester>,
    /// Where the request came from: a person, or a list subscription.
    #[serde(default)]
    pub origin: MediaRequestOrigin,
    pub created_by_user_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Keep enumeration and the complete permission set in one declaration. Gates
// requiring every permission must automatically include future variants.
macro_rules! app_permissions {
    ($( $(#[$meta:meta])* $variant:ident ),* $(,)?) => {
        #[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
        #[serde(rename_all = "snake_case")]
        pub enum AppPermission { $( $(#[$meta])* $variant ),* }

        impl AppPermission {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
        }
    };
}

app_permissions! {
    ManageUsers,
    ManagePermissions,
    ManageSystemSettings,
    ManageCatalogSettings,
    /// Following public lists, managing list exclusions for everyone, and
    /// setting members' list policies.
    ManageLists,
}

impl AppPermission {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ManageUsers => "manage_users",
            Self::ManagePermissions => "manage_permissions",
            Self::ManageSystemSettings => "manage_system_settings",
            Self::ManageCatalogSettings => "manage_catalog_settings",
            Self::ManageLists => "manage_lists",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "manage_users" => Some(Self::ManageUsers),
            "manage_permissions" => Some(Self::ManagePermissions),
            "manage_system_settings" => Some(Self::ManageSystemSettings),
            "manage_catalog_settings" => Some(Self::ManageCatalogSettings),
            "manage_lists" => Some(Self::ManageLists),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ActorCapability {
    ManageOwnAccount,
}

impl ActorCapability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ManageOwnAccount => "manage_own_account",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "manage_own_account" => Some(Self::ManageOwnAccount),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum LibraryPermission {
    View,
    ManageTitles,
    ResolveImports,
    ManageLibrary,
    Request,
    AutoApproveRequests,
    ManageSubtitles,
}

impl LibraryPermission {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::ManageTitles => "manage_titles",
            Self::ResolveImports => "resolve_imports",
            Self::ManageLibrary => "manage_library",
            Self::Request => "request",
            Self::AutoApproveRequests => "auto_approve_requests",
            Self::ManageSubtitles => "manage_subtitles",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "view" => Some(Self::View),
            "manage_titles" | "manage_title" => Some(Self::ManageTitles),
            "scan" | "scan_library" => Some(Self::ManageLibrary),
            "resolve_imports" | "resolve_import" => Some(Self::ResolveImports),
            "manage_library" => Some(Self::ManageLibrary),
            "request" | "request_title" => Some(Self::Request),
            "auto_approve_requests" | "auto_approve_request" => Some(Self::AutoApproveRequests),
            "manage_subtitles" | "manage_subtitle" => Some(Self::ManageSubtitles),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct AppPermissionMask(u64);

impl AppPermissionMask {
    pub const NONE: Self = Self(0);
    pub const MANAGE_USERS: Self = Self(1 << 0);
    pub const MANAGE_PERMISSIONS: Self = Self(1 << 1);
    pub const MANAGE_SYSTEM_SETTINGS: Self = Self(1 << 2);
    pub const MANAGE_CATALOG_SETTINGS: Self = Self(1 << 3);
    pub const MANAGE_LISTS: Self = Self(1 << 4);
    /// Every declared application permission, including future variants.
    pub const ALL: Self = {
        let mut bits = 0;
        let mut index = 0;
        while index < AppPermission::ALL.len() {
            bits |= Self::from_permission(AppPermission::ALL[index]).0;
            index += 1;
        }
        Self(bits)
    };

    pub fn bits(self) -> u64 {
        self.0
    }

    pub fn from_bits_retain(bits: u64) -> Self {
        Self(bits)
    }

    pub const fn from_permission(permission: AppPermission) -> Self {
        match permission {
            AppPermission::ManageUsers => Self::MANAGE_USERS,
            AppPermission::ManagePermissions => Self::MANAGE_PERMISSIONS,
            AppPermission::ManageSystemSettings => Self::MANAGE_SYSTEM_SETTINGS,
            AppPermission::ManageCatalogSettings => Self::MANAGE_CATALOG_SETTINGS,
            AppPermission::ManageLists => Self::MANAGE_LISTS,
        }
    }

    pub fn from_permissions(permissions: impl IntoIterator<Item = AppPermission>) -> Self {
        permissions
            .into_iter()
            .fold(Self::NONE, |mut mask, permission| {
                mask.insert(Self::from_permission(permission));
                mask
            })
    }

    pub fn to_permissions(self) -> Vec<AppPermission> {
        [
            (Self::MANAGE_USERS, AppPermission::ManageUsers),
            (Self::MANAGE_PERMISSIONS, AppPermission::ManagePermissions),
            (
                Self::MANAGE_SYSTEM_SETTINGS,
                AppPermission::ManageSystemSettings,
            ),
            (
                Self::MANAGE_CATALOG_SETTINGS,
                AppPermission::ManageCatalogSettings,
            ),
            (Self::MANAGE_LISTS, AppPermission::ManageLists),
        ]
        .into_iter()
        .filter_map(|(mask, permission)| self.contains(mask).then_some(permission))
        .collect()
    }

    pub fn contains(self, required: Self) -> bool {
        (self.0 & required.0) == required.0
    }

    pub fn intersects(self, required: Self) -> bool {
        (self.0 & required.0) != 0
    }

    pub fn insert(&mut self, permission: Self) {
        self.0 |= permission.0;
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct ActorCapabilityMask(u64);

impl ActorCapabilityMask {
    pub const NONE: Self = Self(0);
    pub const MANAGE_OWN_ACCOUNT: Self = Self(1 << 0);

    pub fn bits(self) -> u64 {
        self.0
    }

    pub fn from_bits_retain(bits: u64) -> Self {
        Self(bits)
    }

    pub fn from_capability(capability: ActorCapability) -> Self {
        match capability {
            ActorCapability::ManageOwnAccount => Self::MANAGE_OWN_ACCOUNT,
        }
    }

    pub fn from_capabilities(capabilities: impl IntoIterator<Item = ActorCapability>) -> Self {
        capabilities
            .into_iter()
            .fold(Self::NONE, |mut mask, capability| {
                mask.insert(Self::from_capability(capability));
                mask
            })
    }

    pub fn to_capabilities(self) -> Vec<ActorCapability> {
        [(Self::MANAGE_OWN_ACCOUNT, ActorCapability::ManageOwnAccount)]
            .into_iter()
            .filter_map(|(mask, capability)| self.contains(mask).then_some(capability))
            .collect()
    }

    pub fn contains(self, required: Self) -> bool {
        (self.0 & required.0) == required.0
    }

    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct LibraryPermissionMask(u64);

impl LibraryPermissionMask {
    pub const NONE: Self = Self(0);
    pub const VIEW: Self = Self(1 << 0);
    pub const MANAGE_TITLES: Self = Self(1 << 1);
    pub const RESOLVE_IMPORTS: Self = Self(1 << 2);
    pub const MANAGE_LIBRARY: Self = Self(1 << 3);
    pub const REQUEST: Self = Self(1 << 4);
    pub const AUTO_APPROVE_REQUESTS: Self = Self(1 << 5);
    pub const MANAGE_SUBTITLES: Self = Self(1 << 6);

    pub fn bits(self) -> u64 {
        self.0
    }

    pub fn from_bits_retain(bits: u64) -> Self {
        Self(bits)
    }

    pub fn from_permission(permission: LibraryPermission) -> Self {
        match permission {
            LibraryPermission::View => Self::VIEW,
            LibraryPermission::ManageTitles => Self::MANAGE_TITLES,
            LibraryPermission::ResolveImports => Self::RESOLVE_IMPORTS,
            LibraryPermission::ManageLibrary => Self::MANAGE_LIBRARY,
            LibraryPermission::Request => Self::REQUEST,
            LibraryPermission::AutoApproveRequests => Self::AUTO_APPROVE_REQUESTS,
            LibraryPermission::ManageSubtitles => Self::MANAGE_SUBTITLES,
        }
    }

    pub fn from_permissions(permissions: impl IntoIterator<Item = LibraryPermission>) -> Self {
        permissions
            .into_iter()
            .fold(Self::NONE, |mut mask, permission| {
                mask.insert(Self::from_permission(permission));
                mask
            })
    }

    pub fn to_permissions(self) -> Vec<LibraryPermission> {
        [
            (Self::VIEW, LibraryPermission::View),
            (Self::MANAGE_TITLES, LibraryPermission::ManageTitles),
            (Self::RESOLVE_IMPORTS, LibraryPermission::ResolveImports),
            (Self::MANAGE_LIBRARY, LibraryPermission::ManageLibrary),
            (Self::REQUEST, LibraryPermission::Request),
            (
                Self::AUTO_APPROVE_REQUESTS,
                LibraryPermission::AutoApproveRequests,
            ),
            (Self::MANAGE_SUBTITLES, LibraryPermission::ManageSubtitles),
        ]
        .into_iter()
        .filter_map(|(mask, permission)| self.contains(mask).then_some(permission))
        .collect()
    }

    /// Expand the grants that a stored mask implies.
    ///
    /// Manage Titles implies Auto-Approve Requests implies Request, and
    /// Manage Titles also implies Manage Subtitles: a title manager has always
    /// been able to delete and blocklist a title's external subtitles, so the
    /// narrower permission must never take that away from an existing grant.
    /// Manage Titles implies View too: managing a library's titles without
    /// seeing them is not a grant anyone can use.
    pub fn with_request_shadowing(self) -> Self {
        let mut mask = self;
        if mask.contains(Self::MANAGE_TITLES) {
            mask.insert(Self::VIEW);
            mask.insert(Self::AUTO_APPROVE_REQUESTS);
            mask.insert(Self::REQUEST);
            mask.insert(Self::MANAGE_SUBTITLES);
        } else if mask.contains(Self::AUTO_APPROVE_REQUESTS) {
            mask.insert(Self::REQUEST);
        }
        mask
    }

    /// Strip the bits [`Self::with_request_shadowing`] adds back, View
    /// included. The API sends shadowed masks, so a grant that is loaded and
    /// saved unchanged must store the mask it was read from.
    pub fn normalized_for_storage(self) -> Self {
        if self.contains(Self::MANAGE_TITLES) {
            Self(
                self.0
                    & !Self::VIEW.0
                    & !Self::AUTO_APPROVE_REQUESTS.0
                    & !Self::REQUEST.0
                    & !Self::MANAGE_SUBTITLES.0,
            )
        } else if self.contains(Self::AUTO_APPROVE_REQUESTS) {
            Self(self.0 & !Self::REQUEST.0)
        } else {
            self
        }
    }

    pub fn is_strictly_requestable(self) -> bool {
        !self.contains(Self::MANAGE_TITLES) && self.with_request_shadowing().contains(Self::REQUEST)
    }

    pub fn can_auto_approve_requests(self) -> bool {
        !self.contains(Self::MANAGE_TITLES)
            && self
                .with_request_shadowing()
                .contains(Self::AUTO_APPROVE_REQUESTS)
    }

    pub fn contains(self, required: Self) -> bool {
        (self.0 & required.0) == required.0
    }

    pub fn intersects(self, required: Self) -> bool {
        (self.0 & required.0) != 0
    }

    pub fn insert(&mut self, permission: Self) {
        self.0 |= permission.0;
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// What kind of caller a request or a piece of work comes from. A display
/// name never decides this.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CallerKind {
    /// A person, by any sign-in method, or a user whose stored work is run.
    #[default]
    Person,
    /// An API key acting for its owner.
    ApiKey,
    /// An OAuth client acting for a user.
    OAuthClient,
    /// An indexer client, which has no user of its own.
    IndexerClient,
    /// Access without login, acting as the default administrator.
    AccessWithoutLogin,
    /// Scryer's own work.
    Scryer,
}

/// How a caller proved who it is.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CallerAuthentication {
    /// No credential: the account was read from storage, for stored work or
    /// an account view.
    #[default]
    StoredAccount,
    /// A Scryer session token.
    SessionToken,
    /// A Scryer session token from a sign-in at the single sign-on
    /// provider.
    SingleSignOnSession,
    /// An API key.
    ApiKey,
    /// An OAuth access token granted by a signed-in person.
    OAuthAccessToken,
    /// An OAuth access token granted without a login.
    OAuthAccessTokenWithoutLogin,
    /// An indexer client key.
    IndexerClientKey,
    /// Sign-in is turned off for this instance.
    LoginDisabled,
    /// The request came from an address trusted to skip sign-in.
    TrustedLocalAddress,
    /// The request came from the screen of the app that runs this instance
    /// on a phone or TV, and proved it with the secret the app shares with
    /// its server.
    DeviceSession,
    /// A session given to another device that entered the code shown on the
    /// screen of the app that runs this instance.
    PairedDevice,
    /// Scryer itself; nothing was presented.
    Internal,
}

/// Who a caller is: its kind and how it was authenticated. Only the
/// identity module sets this; everything else reads it through `User`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CallerIdentity {
    pub kind: CallerKind,
    pub authentication: CallerAuthentication,
}

impl CallerIdentity {
    pub const fn new(kind: CallerKind, authentication: CallerAuthentication) -> Self {
        Self {
            kind,
            authentication,
        }
    }

    /// Scryer's own work.
    pub const SCRYER: Self = Self::new(CallerKind::Scryer, CallerAuthentication::Internal);

    /// True when the caller acts without anyone having signed in: access
    /// without login, or an OAuth client authorized that way.
    pub const fn acts_without_login(self) -> bool {
        matches!(self.kind, CallerKind::AccessWithoutLogin)
            || matches!(
                self.authentication,
                CallerAuthentication::OAuthAccessTokenWithoutLogin
            )
    }
}

/// The caller a [`User`] acts as: who it is, and the limit its credential
/// puts on its owner's permissions. Set by the identity module only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallerState {
    pub identity: CallerIdentity,
    /// The permissions an API key was given, expanded. The caller holds only
    /// what both its owner and this set allow. `None` for every other
    /// caller and for an API key with full access.
    pub limit: Option<std::sync::Arc<PermissionSet>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryGrant {
    pub user_id: String,
    pub library_id: String,
    pub permissions: LibraryPermissionMask,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserAuthorization {
    pub app: AppPermissionMask,
    pub libraries: std::collections::HashMap<String, LibraryPermissionMask>,
    pub default_library: LibraryPermissionMask,
    #[serde(default)]
    pub actor_capabilities: ActorCapabilityMask,
    // Keep identity state behind `User` accessors so frozen migration-owned
    // `User` literals never need to change when authentication state evolves.
    #[serde(default)]
    pub login_status: UserLoginStatus,
    pub loaded: bool,
    /// Who the caller is and any limit on it, set by the identity module;
    /// read through `User::caller` and `User::permission_limit`. Never
    /// stored or sent: a deserialized value always starts as the default.
    #[serde(skip)]
    pub caller: CallerState,
}

impl Default for UserAuthorization {
    fn default() -> Self {
        Self {
            app: AppPermissionMask::NONE,
            libraries: std::collections::HashMap::new(),
            default_library: LibraryPermissionMask::NONE,
            actor_capabilities: ActorCapabilityMask::NONE,
            login_status: UserLoginStatus::Enabled,
            loaded: false,
            caller: CallerState::default(),
        }
    }
}

impl UserAuthorization {
    pub fn full_admin() -> Self {
        Self {
            app: AppPermissionMask::from_permissions([
                AppPermission::ManageUsers,
                AppPermission::ManagePermissions,
                AppPermission::ManageSystemSettings,
                AppPermission::ManageCatalogSettings,
                AppPermission::ManageLists,
            ]),
            libraries: std::collections::HashMap::new(),
            default_library: LibraryPermissionMask::from_permissions([
                LibraryPermission::View,
                LibraryPermission::ManageTitles,
                LibraryPermission::ResolveImports,
                LibraryPermission::ManageLibrary,
                LibraryPermission::Request,
                LibraryPermission::AutoApproveRequests,
                LibraryPermission::ManageSubtitles,
            ]),
            actor_capabilities: ActorCapabilityMask::MANAGE_OWN_ACCOUNT,
            login_status: UserLoginStatus::Enabled,
            loaded: true,
            caller: CallerState::default(),
        }
    }

    pub fn library_permissions(&self, library_id: &str) -> LibraryPermissionMask {
        self.libraries
            .get(library_id)
            .copied()
            .unwrap_or(self.default_library)
    }

    pub fn has_app_permission(&self, permission: AppPermission) -> bool {
        self.app
            .contains(AppPermissionMask::from_permission(permission))
    }

    /// The app permissions held, for display.
    pub fn app_permissions(&self) -> AppPermissionMask {
        self.app
    }

    /// The permissions held on each library granted by name, for display.
    pub fn into_named_library_permissions(
        self,
    ) -> std::collections::HashMap<String, LibraryPermissionMask> {
        self.libraries
    }

    pub fn has_any_app_permission(&self, permissions: AppPermissionMask) -> bool {
        self.app.intersects(permissions)
    }

    pub fn has_library_permission(&self, library_id: &str, permission: LibraryPermission) -> bool {
        match permission {
            LibraryPermission::Request => self
                .library_permissions(library_id)
                .is_strictly_requestable(),
            LibraryPermission::AutoApproveRequests => self
                .library_permissions(library_id)
                .can_auto_approve_requests(),
            // Manage Titles shadows View and Manage Subtitles, so the stored
            // mask is expanded before the check; storage keeps only the
            // broader bit.
            _ => self
                .library_permissions(library_id)
                .with_request_shadowing()
                .contains(LibraryPermissionMask::from_permission(permission)),
        }
    }

    pub fn has_any_library_permission(&self, permission: LibraryPermission) -> bool {
        match permission {
            LibraryPermission::Request => {
                self.default_library.is_strictly_requestable()
                    || self
                        .libraries
                        .values()
                        .any(|permissions| permissions.is_strictly_requestable())
            }
            LibraryPermission::AutoApproveRequests => {
                self.default_library.can_auto_approve_requests()
                    || self
                        .libraries
                        .values()
                        .any(|permissions| permissions.can_auto_approve_requests())
            }
            _ => {
                let required = LibraryPermissionMask::from_permission(permission);
                let shadowed = |permissions: &LibraryPermissionMask| {
                    permissions.with_request_shadowing().contains(required)
                };
                shadowed(&self.default_library) || self.libraries.values().any(shadowed)
            }
        }
    }
}

/// Where a user's membership of a group comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GroupMembershipSource {
    /// Set by hand, by someone who manages users and permissions.
    Manual,
    /// Set by a single sign-on provider when the user signs in.
    Oidc { provider_id: String },
}

impl GroupMembershipSource {
    pub const MANUAL_KIND: &'static str = "manual";
    pub const OIDC_KIND: &'static str = "oidc";

    /// The stored `source_kind`.
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Manual => Self::MANUAL_KIND,
            Self::Oidc { .. } => Self::OIDC_KIND,
        }
    }

    /// The stored `source_id`: the provider's id, or empty for a manual
    /// membership.
    pub fn source_id(&self) -> &str {
        match self {
            Self::Manual => "",
            Self::Oidc { provider_id } => provider_id,
        }
    }

    pub fn from_storage(kind: &str, source_id: &str) -> Option<Self> {
        match kind {
            Self::MANUAL_KIND => Some(Self::Manual),
            Self::OIDC_KIND => Some(Self::Oidc {
                provider_id: source_id.to_string(),
            }),
            _ => None,
        }
    }
}

/// App permissions, permissions on every library and permissions on chosen
/// libraries: what a user, a group or a key holds. The one value every
/// holder of permissions stores.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionSet {
    pub app: AppPermissionMask,
    /// Held on every library, including libraries created later.
    pub all_libraries: LibraryPermissionMask,
    /// Held on each chosen library.
    pub libraries: BTreeMap<String, LibraryPermissionMask>,
}

impl PermissionSet {
    /// Add everything `other` holds, both expanded first.
    pub fn add(&mut self, other: &PermissionSet) {
        *self = std::mem::take(self).expanded();
        self.app.insert(other.app);
        self.all_libraries
            .insert(other.all_libraries.with_request_shadowing());
        for (library_id, mask) in &other.libraries {
            self.libraries
                .entry(library_id.clone())
                .or_default()
                .insert(mask.with_request_shadowing());
        }
    }

    /// Every mask with its implied permissions added.
    pub fn expanded(mut self) -> Self {
        self.all_libraries = self.all_libraries.with_request_shadowing();
        for mask in self.libraries.values_mut() {
            *mask = mask.with_request_shadowing();
        }
        self
    }

    /// Every mask with its implied permissions removed, and libraries that
    /// hold nothing dropped: the form that is stored.
    pub fn normalized_for_storage(mut self) -> Self {
        self.all_libraries = self.all_libraries.normalized_for_storage();
        self.libraries = self
            .libraries
            .into_iter()
            .map(|(library_id, mask)| (library_id, mask.normalized_for_storage()))
            .filter(|(_, mask)| !mask.is_empty())
            .collect();
        self
    }

    /// Whether the set holds nothing at all.
    pub fn is_empty(&self) -> bool {
        self.app.is_empty()
            && self.all_libraries.is_empty()
            && self.libraries.values().all(|mask| mask.is_empty())
    }
}

/// A named set of permissions its members hold on top of their own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionGroup {
    pub id: String,
    pub name: String,
    pub description: String,
    /// As stored: implied permissions removed.
    pub permissions: PermissionSet,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One external identity for a title.
///
/// `kind` is the entity kind the id names at its source: the same provider
/// hands out the same number for different entities (tvdb movie 7373 and tvdb
/// series 307111 are unrelated), so `(source, value)` alone is an ambiguous
/// key. It stays optional because user, plugin and legacy inputs carry no
/// kind; `None` serializes away, so `titles.external_ids` JSON written before
/// this field round-trips unchanged.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExternalId {
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub value: String,
}

impl ExternalId {
    /// The kind of an id from an anime catalogue (AniDB, MyAnimeList, AniList).
    /// It names an entry in that catalogue, not a facet.
    pub const ANIME_KIND: &'static str = "anime";

    /// An id whose entity kind is unknown: user input, plugins, legacy rows.
    pub fn new(source: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            kind: None,
            value: value.into(),
        }
    }

    pub fn with_kind(
        source: impl Into<String>,
        kind: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            source: source.into(),
            kind: normalize_external_id_kind(&kind.into()),
            value: value.into(),
        }
    }

    /// The kind, trimmed and lowercased, or `None` when absent or blank.
    pub fn normalized_kind(&self) -> Option<String> {
        self.kind.as_deref().and_then(normalize_external_id_kind)
    }

    /// Whether `self` and `other` can name the same entity: the same source
    /// and value, and kinds that do not disagree. An id without a kind matches
    /// any kind, as user, plugin and pre-kind ids always have; two kinded ids
    /// match only when their kinds are equal (tvdb movie 7373 is not tvdb
    /// series 7373).
    pub fn same_entity_as(&self, other: &ExternalId) -> bool {
        if !self.source.trim().eq_ignore_ascii_case(other.source.trim())
            || !self.value.trim().eq_ignore_ascii_case(other.value.trim())
        {
            return false;
        }
        match (self.normalized_kind(), other.normalized_kind()) {
            (Some(left), Some(right)) => left == right,
            _ => true,
        }
    }

    /// `source:kind:id`, with the kind segment omitted when it is unknown.
    pub fn key(&self) -> String {
        let source = self.source.trim().to_ascii_lowercase();
        let value = self.value.trim();
        match self.normalized_kind() {
            Some(kind) => format!("{source}:{kind}:{value}"),
            None => format!("{source}:{value}"),
        }
    }
}

/// Trim and lowercase an external-id kind, collapsing blank kinds to `None`.
pub fn normalize_external_id_kind(kind: &str) -> Option<String> {
    let kind = kind.trim().to_ascii_lowercase();
    if kind.is_empty() { None } else { Some(kind) }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct CanonicalMediaAffinitySignal {
    pub affinity_key: String,
    pub category: String,
    pub tier: String,
    pub signal_class: String,
    pub confidence: f64,
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub source_tag_keys: Vec<String>,
    /// SMG's admission decision for this signal as rail evidence. SMG owns the
    /// thresholds, so Scryer never re-derives it from tier or confidence.
    #[serde(default)]
    pub rail_eligible: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct CanonicalMediaTag {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affinity_signals: Vec<CanonicalMediaAffinitySignal>,
    pub key: String,
    pub category: String,
    pub name: String,
    pub confidence: Option<f64>,
    pub sources: Vec<String>,
    pub source_tag_keys: Vec<String>,
    pub is_adult: bool,
    pub is_spoiler: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaggedAlias {
    pub name: String,
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

/// One admin-defined user tag.
///
/// Membership still lives as a label inside `Title::tags`; this registry is the
/// gate that says which unprefixed labels may be written there at all. The
/// `scryer:` namespace inside `Title::tags` is reserved for structured settings
/// and is never represented here.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleTagDefinition {
    pub id: String,
    /// Normalized label: trimmed, lowercased, internal whitespace collapsed.
    /// Unique across the registry, and the exact string stored in `Title::tags`.
    pub label: String,
    pub description: Option<String>,
    /// `None` for labels the 0220 migration adopted from existing title bags.
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Where a stored numbering bridge came from, which is also what decides how
/// much a reading through it is worth against the catalog's literal one.
///
/// `AnimeCommunity` is the AniBridge dataset SMG derives for anime. The two
/// TVDB variants are built by Scryer itself from the alternate/DVD episode
/// orders TVDB publishes for any series, and they are corroborated before they
/// are allowed to move an import (see the acquisition numbering resolver).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NumberingBridgeSource {
    /// AniDB/AniList/MAL community numbering, supplied by SMG.
    #[default]
    AnimeCommunity,
    /// TVDB's `alternate` episode order.
    TvdbAlternate,
    /// TVDB's `dvd` episode order.
    TvdbDvd,
}

impl NumberingBridgeSource {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AnimeCommunity => "anime_community",
            Self::TvdbAlternate => "tvdb_alternate",
            Self::TvdbDvd => "tvdb_dvd",
        }
    }

    /// Parse a stored value. Anything unrecognised reads back as the
    /// pre-0240 default so an older or corrupted row keeps anime behaviour.
    #[must_use]
    pub fn from_str_or_default(value: &str) -> Self {
        match value.trim() {
            "tvdb_alternate" => Self::TvdbAlternate,
            "tvdb_dvd" => Self::TvdbDvd,
            _ => Self::AnimeCommunity,
        }
    }

    /// The TVDB `season_type` of the order this source names; `None` for the
    /// anime community layout.
    #[must_use]
    pub fn tvdb_season_type(self) -> Option<&'static str> {
        match self {
            Self::AnimeCommunity => None,
            Self::TvdbAlternate => Some("alternate"),
            Self::TvdbDvd => Some("dvd"),
        }
    }

    /// Whether this bridge describes a TVDB alternate order rather than the
    /// anime community layout.
    #[must_use]
    pub fn is_tvdb_alternate_order(self) -> bool {
        matches!(self, Self::TvdbAlternate | Self::TvdbDvd)
    }
}

/// Which numbering an operator has pinned a title's releases to.
///
/// Stored in the title's own release numbering column. `Auto` (no value stored)
/// leaves the decision to hydration and to the corroboration rules.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseNumbering {
    /// Build a bridge when TVDB publishes a differing alternate order, and
    /// require corroboration before a reading through it moves an import.
    #[default]
    Auto,
    /// Never bridge: read every release in the catalog's official numbering.
    Official,
    /// Trust TVDB's `alternate` order for this title's releases.
    Alternate,
    /// Trust TVDB's `dvd` order for this title's releases.
    Dvd,
}

/// Prefix [`ReleaseNumbering`] has in a legacy tag bag: the deprecated `tags`
/// API field and bags stored by earlier versions.
pub const RELEASE_NUMBERING_TAG_PREFIX: &str = "scryer:release-numbering:";

impl ReleaseNumbering {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Official => "official",
            Self::Alternate => "alternate",
            Self::Dvd => "dvd",
        }
    }

    /// The setting a stored code names; `None` for a code this build does
    /// not know.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "auto" => Some(Self::Auto),
            "official" => Some(Self::Official),
            "alternate" => Some(Self::Alternate),
            "dvd" => Some(Self::Dvd),
            _ => None,
        }
    }

    /// Parse a stored tag value; anything unrecognised is `Auto`.
    #[must_use]
    pub fn from_str_or_default(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "official" => Self::Official,
            "alternate" => Self::Alternate,
            "dvd" => Self::Dvd,
            _ => Self::Auto,
        }
    }

    /// The TVDB `season_type` this setting pins, when it pins one.
    #[must_use]
    pub fn forced_season_type(self) -> Option<&'static str> {
        match self {
            Self::Alternate => Some("alternate"),
            Self::Dvd => Some("dvd"),
            Self::Auto | Self::Official => None,
        }
    }

    /// The TVDB order this setting pins, when it pins one.
    #[must_use]
    pub fn pinned_order(self) -> Option<NumberingBridgeSource> {
        match self {
            Self::Alternate => Some(NumberingBridgeSource::TvdbAlternate),
            Self::Dvd => Some(NumberingBridgeSource::TvdbDvd),
            Self::Auto | Self::Official => None,
        }
    }

    /// Whether a stored bridge from `source` may be read under this setting.
    /// `auto` reads whichever bridge hydration stored, `official` reads none,
    /// and a pinned order reads only the TVDB order it names.
    #[must_use]
    pub fn admits_bridge_source(self, source: NumberingBridgeSource) -> bool {
        match self {
            Self::Auto => true,
            Self::Official => false,
            Self::Alternate => source == NumberingBridgeSource::TvdbAlternate,
            Self::Dvd => source == NumberingBridgeSource::TvdbDvd,
        }
    }
}

/// How a title's episodes are laid out in the library: which season and
/// episode numbers the catalog shows and sorts by, beside the official ones.
///
/// Independent of [`ReleaseNumbering`], which only governs how release names
/// are read. Stored in the title's own library numbering column; `Official` (no
/// value stored) keeps every episode on the catalog's official numbers. Further
/// orders become new values of this enum, with no change to the storage.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LibraryNumbering {
    /// The catalog's official numbering; no layout numbers are written.
    #[default]
    Official,
    /// The community (AniDB) order SMG serves for anime: a split TVDB season
    /// becomes the consecutive seasons the community gives it.
    Community,
}

/// Reserved `Title::tags` entry carrying [`LibraryNumbering`].
pub const LIBRARY_NUMBERING_TAG_PREFIX: &str = "scryer:library-numbering:";

/// Reserved `Title::tags` entry hydration writes when the community bridge SMG
/// serves for the title numbers at least one entry, so a community layout
/// exists. Hydration removes it when the bridge stops numbering any entry.
/// It is read from the hydration result, never from the stored bridge row,
/// which follows [`ReleaseNumbering`].
pub const COMMUNITY_LAYOUT_TAG_PREFIX: &str = "scryer:community-layout:";

/// The only value [`COMMUNITY_LAYOUT_TAG_PREFIX`] carries.
pub const COMMUNITY_LAYOUT_AVAILABLE: &str = "available";

impl LibraryNumbering {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Community => "community",
        }
    }

    /// The layout a stored code names; `None` for a code this build does
    /// not know.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "official" => Some(Self::Official),
            "community" => Some(Self::Community),
            _ => None,
        }
    }

    /// Parse a stored tag value; anything unrecognised is `Official`.
    #[must_use]
    pub fn from_str_or_default(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "community" => Self::Community,
            _ => Self::Official,
        }
    }
}

/// Reserved `Title::tags` entry saying the title's files follow its current
/// library layout: a rename applied every layout move cleanly, the title had
/// no episode files when it switched to Community, or its first scan found
/// the files named in its numbering, by evidence or by a person's choice. Any
/// change of numbering, and any change to the layout numbers of an episode
/// with a file, removes it, so while it is absent a name on disk may still
/// carry the other numbering. Only Community titles read it, when matching
/// files and planning renames; on an Official title it changes nothing. A
/// first scan judges the files' names whether or not it is present.
pub const LIBRARY_LAYOUT_APPLIED_TAG: &str = "scryer:library-layout:applied";

/// What the files found on a title's first scan say about the numbering they
/// were named in. See [`judge_library_layout_evidence`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryLayoutEvidence {
    /// Nothing tells the numberings apart; the scan goes on as it would
    /// without a layout.
    Unchanged,
    /// The files follow this numbering.
    Adopt(LibraryNumbering),
    /// The files could follow either numbering; a person has to choose.
    Ambiguous,
}

/// How many telling files one numbering needs per telling file of the other
/// to be adopted over it. A single stray file cannot outvote this many, and
/// cannot by itself decide against them either.
pub const LIBRARY_LAYOUT_EVIDENCE_MARGIN: usize = 4;

/// Judge, in memory, which numbering a title's files were named in.
///
/// `official` maps each official (season, episode) pair to its episode id and
/// `layout` each pair under the community numbering to its episode id, an
/// episode the layout leaves alone under its official pair. Each entry of
/// `files` holds the pairs one file names. A pair is telling when it names an
/// episode under exactly one numbering, colliding when the two name different
/// episodes, and neutral when they name the same one. A file is telling for a
/// numbering when every telling pair it names points the same way; a file
/// that points both ways tells nothing.
///
/// With no layout, or no telling and no colliding file, the result is
/// [`LibraryLayoutEvidence::Unchanged`]. Otherwise the numbering with more
/// telling files is adopted when the other has none or it has at least
/// [`LIBRARY_LAYOUT_EVIDENCE_MARGIN`] times as many; anything else, including
/// colliding files with no telling one, is [`LibraryLayoutEvidence::Ambiguous`].
#[must_use]
pub fn judge_library_layout_evidence(
    official: &std::collections::HashMap<(u32, u32), String>,
    layout: &std::collections::HashMap<(u32, u32), String>,
    files: &[Vec<(u32, u32)>],
) -> LibraryLayoutEvidence {
    if layout.is_empty() {
        return LibraryLayoutEvidence::Unchanged;
    }
    let (mut official_files, mut community_files, mut colliding_files) = (0usize, 0usize, 0usize);
    for pairs in files {
        let (mut says_official, mut says_community, mut collides) = (false, false, false);
        for pair in pairs {
            match (official.get(pair), layout.get(pair)) {
                (Some(by_official), Some(by_layout)) => collides |= by_official != by_layout,
                (Some(_), None) => says_official = true,
                (None, Some(_)) => says_community = true,
                (None, None) => {}
            }
        }
        match (says_official, says_community) {
            (true, false) => official_files += 1,
            (false, true) => community_files += 1,
            (false, false) if collides => colliding_files += 1,
            _ => {}
        }
    }
    let (winner, more, fewer) = if community_files > official_files {
        (LibraryNumbering::Community, community_files, official_files)
    } else {
        (LibraryNumbering::Official, official_files, community_files)
    };
    if more == 0 {
        return if colliding_files > 0 {
            LibraryLayoutEvidence::Ambiguous
        } else {
            LibraryLayoutEvidence::Unchanged
        };
    }
    if fewer == 0 || more >= fewer.saturating_mul(LIBRARY_LAYOUT_EVIDENCE_MARGIN) {
        LibraryLayoutEvidence::Adopt(winner)
    } else {
        LibraryLayoutEvidence::Ambiguous
    }
}

/// An episode's official season and episode numbers, when both are positive
/// whole numbers.
#[must_use]
pub fn official_episode_pair(episode: &Episode) -> Option<(u32, u32)> {
    let season = episode
        .season_number
        .as_deref()?
        .trim()
        .parse::<u32>()
        .ok()?;
    let number = episode
        .episode_number
        .as_deref()?
        .trim()
        .parse::<u32>()
        .ok()?;
    (season > 0 && number > 0).then_some((season, number))
}

/// Where an episode sits in the title's chosen library layout, when that
/// differs from the official numbering. Materialized on the episode row; an
/// episode without one is laid out under its official numbers.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EpisodeLayout {
    pub season_number: i32,
    pub episode_number: i32,
    /// The layout season's own name (the community entry's title), when known.
    pub season_name: Option<String>,
}

/// Where a file's episodes sit on disk under the title's library layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutPlacement<'a> {
    pub season_number: u32,
    /// The layout episode numbers, in the order the episodes were given.
    pub episode_numbers: Vec<u32>,
    pub season_name: Option<&'a str>,
}

/// The layout placement of a file carrying `episodes`, or `None` when the file
/// is placed under the official numbers.
///
/// Only a title whose Library numbering is Community has one, and only when
/// every episode carries a layout in the same regular season. Any other file,
/// including one that mixes laid-out and official episodes, keeps the official
/// numbers, so its name never mixes the two.
#[must_use]
pub fn layout_placement<'a>(
    numbering: LibraryNumbering,
    episodes: &[&'a Episode],
) -> Option<LayoutPlacement<'a>> {
    if numbering != LibraryNumbering::Community || episodes.is_empty() {
        return None;
    }
    let mut placement: Option<LayoutPlacement<'a>> = None;
    for episode in episodes {
        let layout = episode.layout.as_ref()?;
        let season = u32::try_from(layout.season_number)
            .ok()
            .filter(|season| *season > 0)?;
        let number = u32::try_from(layout.episode_number)
            .ok()
            .filter(|number| *number > 0)?;
        match placement.as_mut() {
            None => {
                placement = Some(LayoutPlacement {
                    season_number: season,
                    episode_numbers: vec![number],
                    season_name: layout.season_name.as_deref(),
                });
            }
            Some(current) if current.season_number == season => {
                current.episode_numbers.push(number);
            }
            Some(_) => return None,
        }
    }
    placement
}

/// The layout season number a title froze for one community entry the first
/// time it was materialized. Later hydrations reuse it, so an upstream change
/// never renumbers a season the instance already laid out.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LayoutSeasonAssignment {
    /// The entry's preferred key when it was last laid out: `anidb:<id>`,
    /// else `anilist:<id>`, else `mal:<id>`.
    pub entry_key: String,
    pub season_number: i32,
    /// Every id the entry has carried, so the row still matches it after
    /// SMG adds or drops one of them.
    pub anidb_id: Option<i64>,
    pub anilist_id: Option<i64>,
    pub mal_id: Option<i64>,
}

impl LayoutSeasonAssignment {
    /// Whether this frozen row belongs to `entry`: the same preferred key, or
    /// any AniDB, AniList or MAL id the two share.
    #[must_use]
    pub fn matches_entry(&self, entry: &AnimeCommunitySeason) -> bool {
        let shares =
            |stored: Option<i64>, current: Option<i64>| stored.is_some() && stored == current;
        entry.layout_entry_keys().contains(&self.entry_key)
            || shares(self.anidb_id, entry.anidb_id)
            || shares(self.anilist_id, entry.anilist_id)
            || shares(self.mal_id, entry.mal_id)
    }
}

/// A frozen row whose key or ids follow the entry's current ids, rewritten in
/// the same transaction as the layout it keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutSeasonRekey {
    /// The key the row is stored under now.
    pub previous_entry_key: String,
    /// The row as it is stored from now on; the season number never changes.
    pub assignment: LayoutSeasonAssignment,
}

impl AnimeCommunitySeason {
    /// The key a layout assignment is frozen under: AniDB first, then AniList,
    /// then MAL. `None` for an entry carrying none of them.
    #[must_use]
    pub fn layout_entry_key(&self) -> Option<String> {
        self.layout_entry_keys().into_iter().next()
    }

    /// Every key the entry can be matched under, preferred first.
    #[must_use]
    pub fn layout_entry_keys(&self) -> Vec<String> {
        [
            self.anidb_id.map(|id| format!("anidb:{id}")),
            self.anilist_id.map(|id| format!("anilist:{id}")),
            self.mal_id.map(|id| format!("mal:{id}")),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

impl AnimeNumberingBridge {
    /// Whether SMG numbered at least one entry, which is what makes a
    /// community layout exist for the title.
    #[must_use]
    pub fn has_community_layout(&self) -> bool {
        self.seasons
            .iter()
            .any(|season| season.season_number.is_some())
    }
}

/// One episode as the community layout planner reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommunityLayoutEpisode<'a> {
    pub id: &'a str,
    pub season_number: Option<&'a str>,
    pub episode_number: Option<&'a str>,
}

/// What [`plan_community_layout`] decided for a title.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommunityLayoutPlan {
    /// Entries numbered for the first time, to freeze.
    pub new_assignments: Vec<LayoutSeasonAssignment>,
    /// Frozen rows to store under the entry's current key and ids.
    pub rekeyed: Vec<LayoutSeasonRekey>,
    /// The layout of every planned episode, keyed by episode id; `None` means
    /// the episode stays on its official numbers.
    pub layouts: std::collections::HashMap<String, Option<EpisodeLayout>>,
    /// The entry key each laid-out episode's season is frozen under, keyed by
    /// episode id, so a store that loses a freeze to a concurrent one can put
    /// that entry's episodes back on official numbers.
    pub episode_entry_keys: std::collections::HashMap<String, String>,
    /// Frozen entries SMG now numbers with a different season. The frozen
    /// season stays; these are reported so the difference can be seen.
    pub drift: Vec<LayoutSeasonDrift>,
}

/// A frozen community season SMG now serves under another number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutSeasonDrift {
    pub entry_key: String,
    pub frozen_season_number: i32,
    pub served_season_number: i32,
}

/// Lay a title's episodes out in the community order `bridge` serves.
///
/// An entry already frozen in `frozen` keeps that season, whatever SMG serves
/// for it now, so a later change upstream never renumbers it. A frozen row
/// matches the entry on its preferred key first, then on any AniDB, AniList
/// or MAL id the two share, and is re-keyed to the entry's current ids.
/// Otherwise only entries SMG gives a `season_number` are laid out, under
/// SMG's number, frozen from now on, unless another entry already froze that
/// number, in which case the entry stays on official numbers until the
/// conflict is resolved. An entry without an AniDB, AniList or MAL id cannot
/// be frozen and stays on official numbers too.
///
/// Every episode gets an entry in [`CommunityLayoutPlan::layouts`]: the layout
/// of the first numbered entry covering its official (season, episode), or
/// `None` for a special (season 0), an unparsable number, or an episode no
/// numbered entry covers.
#[must_use]
pub fn plan_community_layout(
    bridge: Option<&AnimeNumberingBridge>,
    episodes: &[CommunityLayoutEpisode<'_>],
    frozen: &[LayoutSeasonAssignment],
) -> CommunityLayoutPlan {
    let mut taken_numbers: std::collections::HashSet<i32> = frozen
        .iter()
        .map(|assignment| assignment.season_number)
        .collect();
    let mut stored_keys: std::collections::HashSet<String> = frozen
        .iter()
        .map(|assignment| assignment.entry_key.clone())
        .collect();
    let mut claimed = vec![false; frozen.len()];
    let mut new_assignments = Vec::new();
    let mut rekeyed = Vec::new();
    let mut drift = Vec::new();
    // (entry, layout season, frozen key) for every entry that is laid out.
    let mut numbered: Vec<(&AnimeCommunitySeason, i32, String)> = Vec::new();
    let entries: Vec<(&AnimeCommunitySeason, String)> = bridge
        .filter(|bridge| !bridge.source.is_tvdb_alternate_order())
        .map_or_default(|bridge| {
            bridge
                .seasons
                .iter()
                .filter_map(|entry| entry.layout_entry_key().map(|key| (entry, key)))
                .collect()
        });
    // Exact keys first, so a looser id match never takes another entry's row.
    let mut matched: Vec<Option<usize>> = entries
        .iter()
        .map(|(_, key)| {
            let index = frozen
                .iter()
                .enumerate()
                .position(|(index, row)| !claimed[index] && row.entry_key == *key)?;
            claimed[index] = true;
            Some(index)
        })
        .collect();
    for ((entry, _), slot) in entries.iter().zip(matched.iter_mut()) {
        if slot.is_none()
            && let Some(index) = frozen
                .iter()
                .enumerate()
                .position(|(index, row)| !claimed[index] && row.matches_entry(entry))
        {
            claimed[index] = true;
            *slot = Some(index);
        }
    }
    for ((entry, key), slot) in entries.iter().zip(matched) {
        // A frozen entry keeps its season even when SMG now numbers it
        // differently or not at all: the folder already exists.
        if let Some(index) = slot {
            let row = &frozen[index];
            let next_key = if row.entry_key == *key || stored_keys.contains(key) {
                row.entry_key.clone()
            } else {
                key.clone()
            };
            let next = LayoutSeasonAssignment {
                entry_key: next_key.clone(),
                season_number: row.season_number,
                anidb_id: entry.anidb_id.or(row.anidb_id),
                anilist_id: entry.anilist_id.or(row.anilist_id),
                mal_id: entry.mal_id.or(row.mal_id),
            };
            if next != *row {
                stored_keys.remove(&row.entry_key);
                stored_keys.insert(next_key.clone());
                rekeyed.push(LayoutSeasonRekey {
                    previous_entry_key: row.entry_key.clone(),
                    assignment: next,
                });
            }
            if let Some(served) = entry.season_number.filter(|served| *served > 0)
                && served != row.season_number
            {
                drift.push(LayoutSeasonDrift {
                    entry_key: next_key.clone(),
                    frozen_season_number: row.season_number,
                    served_season_number: served,
                });
            }
            numbered.push((entry, row.season_number, next_key));
            continue;
        }
        let Some(served) = entry.season_number else {
            continue;
        };
        if served <= 0 || stored_keys.contains(key) || !taken_numbers.insert(served) {
            continue;
        }
        stored_keys.insert(key.clone());
        new_assignments.push(LayoutSeasonAssignment {
            entry_key: key.clone(),
            season_number: served,
            anidb_id: entry.anidb_id,
            anilist_id: entry.anilist_id,
            mal_id: entry.mal_id,
        });
        numbered.push((entry, served, key.clone()));
    }
    let mut episode_entry_keys = std::collections::HashMap::new();
    let layouts = episodes
        .iter()
        .map(|episode| {
            let official = episode
                .season_number
                .and_then(|value| value.trim().parse::<i32>().ok())
                .zip(
                    episode
                        .episode_number
                        .and_then(|value| value.trim().parse::<i32>().ok()),
                )
                .filter(|(season, _)| *season > 0);
            let layout = official.and_then(|(season, number)| {
                numbered.iter().find_map(|(entry, layout_season, key)| {
                    entry
                        .community_for_tvdb_episode(season, number)
                        .map(|community_episode| {
                            episode_entry_keys.insert(episode.id.to_string(), key.clone());
                            EpisodeLayout {
                                season_number: *layout_season,
                                episode_number: community_episode,
                                season_name: entry
                                    .display_title
                                    .as_deref()
                                    .map(str::trim)
                                    .filter(|name| !name.is_empty())
                                    .map(str::to_string),
                            }
                        })
                })
            });
            (episode.id.to_string(), layout)
        })
        .collect();
    CommunityLayoutPlan {
        new_assignments,
        rekeyed,
        layouts,
        episode_entry_keys,
        drift,
    }
}

/// How an alternate numbering of a series relates to the TVDB official order
/// the catalog uses.
///
/// Named for the anime case it was built for — TVDB frequently carries one long
/// season where the community (AniDB/AniList/MAL, and therefore the release
/// groups) carries a season per cour, so a release named `S04E20` means
/// community season 4 episode 20, which is a different (season, episode) in the
/// catalog. Since 0240 the same table also carries the alternate and DVD orders
/// TVDB publishes for ordinary series, distinguished by [`Self::source`]; the
/// anime-only identifiers and titles on each season are simply absent there.
/// The type keeps its name because renaming it would ripple through six crates
/// for no behavioural gain; [`NumberingBridge`] is the neutral alias.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnimeNumberingBridge {
    /// AniBridge dataset `generated_on` the bridge was built from, or the TVDB
    /// order's `season_type` name when Scryer built it from an episode order.
    pub generated_on: String,
    /// TVDB alternate-order `season_type` whose season boundaries coincide with
    /// the bridge (`"dvd"`, `"alternate"`, …); `None` when nothing corroborates it.
    pub corroborating_order: Option<String>,
    /// Which dataset this bridge was derived from. Serde-defaulted so rows
    /// stored before 0240 deserialize unchanged as anime community bridges.
    #[serde(default)]
    pub source: NumberingBridgeSource,
    pub seasons: Vec<AnimeCommunitySeason>,
}

/// Neutral name for [`AnimeNumberingBridge`], which no longer only describes
/// anime. Prefer it in new code.
pub type NumberingBridge = AnimeNumberingBridge;

impl AnimeNumberingBridge {
    /// A bridge with no seasons carries no numbering to translate through, so
    /// every consumer treats it as absent.
    pub fn is_empty(&self) -> bool {
        self.seasons.is_empty()
    }

    pub fn season(&self, index: i32) -> Option<&AnimeCommunitySeason> {
        self.seasons.iter().find(|season| season.index == index)
    }

    /// The community season covering a TVDB (season, episode), with the
    /// episode's number inside that season. `None` when no season covers it.
    pub fn community_season_for_tvdb_episode(
        &self,
        tvdb_season: i32,
        tvdb_episode: i32,
    ) -> Option<(&AnimeCommunitySeason, i32)> {
        self.seasons.iter().find_map(|season| {
            season
                .community_for_tvdb_episode(tvdb_season, tvdb_episode)
                .map(|community_episode| (season, community_episode))
        })
    }

    /// The season number release groups give a community entry, or `None`
    /// when nothing about the entry settles it.
    ///
    /// An entry's [`AnimeCommunitySeason::index`] is its position in air
    /// order, and positions drift away from season numbers as soon as a
    /// season is split into parts or the dataset carries an entry that starts
    /// no season. So for an anime community bridge the number is derived, in
    /// this order:
    ///
    /// 1. the season ordinal the entry's own names state
    ///    ([`AnimeCommunitySeason::title_season_ordinal`]);
    /// 2. else, when the entry's first range starts at episode 1 of a TVDB
    ///    season, that TVDB season;
    /// 3. else, when that TVDB season holds more than one entry (one long
    ///    TVDB season carrying several cours), the entry's 1-based position
    ///    among the entries of that TVDB season;
    /// 4. else `None`.
    ///
    /// A bridge built from a TVDB alternate or DVD order numbers its entries
    /// by that order's own seasons, so its index is the season number.
    pub fn community_season_number(&self, entry: &AnimeCommunitySeason) -> Option<i32> {
        if self.source.is_tvdb_alternate_order() {
            return (entry.index > 0).then_some(entry.index);
        }
        if let Some(ordinal) = entry.title_season_ordinal() {
            return Some(ordinal);
        }
        let anchor = entry.first_range()?;
        if anchor.tvdb_season <= 0 {
            return None;
        }
        if anchor.tvdb_episode_start == 1 && anchor.community_episode_start == 1 {
            return Some(anchor.tvdb_season);
        }
        let mut same_tvdb_season = self
            .seasons
            .iter()
            .filter(|season| {
                season
                    .first_range()
                    .is_some_and(|range| range.tvdb_season == anchor.tvdb_season)
            })
            .collect::<Vec<_>>();
        if same_tvdb_season.len() < 2 {
            return None;
        }
        same_tvdb_season.sort_by_key(|season| {
            (
                season.first_range().map(|range| range.tvdb_episode_start),
                season.index,
            )
        });
        let position = same_tvdb_season
            .iter()
            .position(|season| *season == entry)?;
        i32::try_from(position + 1).ok()
    }

    /// Every cour name the bridge carries, as tagged aliases of the title the
    /// bridge belongs to.
    ///
    /// A release named after a cour (`Gasshou wo`) names the title as surely as
    /// one of its own aliases does, so both the matcher and the persisted
    /// search projection have to see these names. They live here, on the
    /// bridge, so the two callers derive them the same way.
    ///
    /// Bridge cour names are the upstream anime dataset's, so a Latin one is a
    /// romanization; tagging it as such is what lets the relaxed matcher treat
    /// `Gassho o` and `Gasshou wo` as one spelling.
    pub fn cour_title_aliases(&self) -> Vec<TaggedAlias> {
        let mut seen = std::collections::HashSet::new();
        let mut aliases = Vec::new();
        for name in self.seasons.iter().flat_map(|season| &season.titles) {
            let key = title_spelling::title_lookup_form(name);
            if key.is_empty() || !seen.insert(key) {
                continue;
            }
            let language = match title_spelling::title_script(name) {
                title_spelling::TitleScript::Latin => "x-jat",
                _ => "ja",
            };
            aliases.push(TaggedAlias {
                name: name.clone(),
                language: language.to_string(),
                country: None,
            });
        }
        aliases
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnimeCommunitySeason {
    /// 1-based community season number in air order.
    pub index: i32,
    pub anidb_id: Option<i64>,
    pub anilist_id: Option<i64>,
    pub mal_id: Option<i64>,
    /// Deduplicated titles for this community entry, most canonical first.
    pub titles: Vec<String>,
    pub ranges: Vec<AnimeCommunitySeasonRange>,
    /// TVDB `absolute_number` of community episode 1; `None` when unknown.
    /// This is the raw scale; see [`AbsoluteScale`].
    pub absolute_start: Option<i32>,
    /// Contiguous absolute number of community episode 1: the same episode on
    /// the scale that skips specials interleaved into TVDB's absolute order.
    /// SMG reads it off that anchor episode's own contiguous number, so it is
    /// `None` while the anchor is unplaced, when otherwise unknown, and on
    /// every row stored before SMG served it.
    #[serde(default)]
    pub contiguous_absolute_start: Option<i32>,
    /// Closed episode count; `None` when the source range is open-ended.
    pub episode_count: Option<i32>,
    /// The season a community-order library files this entry under, as SMG
    /// serves it. Set only on entries of a TVDB season the community splits
    /// into consecutive seasons; `None` means the entry follows TVDB season
    /// and episode numbers. Scryer never derives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_number: Option<i32>,
    /// The entry's one canonical name for folder and UI use, as SMG serves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_title: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AnimeCommunitySeasonRange {
    pub community_episode_start: i32,
    /// `None` = open-ended.
    pub community_episode_end: Option<i32>,
    pub tvdb_season: i32,
    pub tvdb_episode_start: i32,
    /// `None` = open-ended.
    pub tvdb_episode_end: Option<i32>,
}

impl AnimeCommunitySeason {
    /// The season ordinal this entry's names state, when they agree on one.
    ///
    /// Each name is read with [`season_ordinal_from_title`]; a name stating
    /// none says nothing, and names stating different seasons settle nothing.
    pub fn title_season_ordinal(&self) -> Option<i32> {
        let mut agreed = None;
        for ordinal in self
            .titles
            .iter()
            .filter_map(|title| season_ordinal_from_title(title))
        {
            match agreed {
                None => agreed = Some(ordinal),
                Some(previous) if previous == ordinal => {}
                Some(_) => return None,
            }
        }
        agreed
    }

    /// The range holding the entry's lowest community episode: where the
    /// entry starts.
    pub fn first_range(&self) -> Option<&AnimeCommunitySeasonRange> {
        self.ranges
            .iter()
            .min_by_key(|range| range.community_episode_start)
    }

    /// Whether a release that names this community season may also carry
    /// `season` as its season token without contradicting that name.
    ///
    /// Three spellings agree with the name: `1` (groups that title a release
    /// per cour restart their season numbering with it), the community
    /// season's own index, and any TVDB season one of its ranges lands in (a
    /// cour TVDB records as its own season is released under that number).
    /// Anything else names a different season than the title does.
    pub fn admits_season_token(&self, season: u32) -> bool {
        season == 1
            || i32::try_from(season).is_ok_and(|season| {
                season == self.index || self.ranges.iter().any(|range| range.tvdb_season == season)
            })
    }

    /// The TVDB (season, episode) a community episode number lands on, or
    /// `None` when no range of this season covers it.
    pub fn tvdb_for_community_episode(&self, community_episode: i32) -> Option<(i32, i32)> {
        for range in &self.ranges {
            if community_episode < range.community_episode_start {
                continue;
            }
            if let Some(end) = range.community_episode_end
                && community_episode > end
            {
                continue;
            }
            let offset = community_episode - range.community_episode_start;
            let tvdb_episode = range.tvdb_episode_start + offset;
            if let Some(end) = range.tvdb_episode_end
                && tvdb_episode > end
            {
                continue;
            }
            return Some((range.tvdb_season, tvdb_episode));
        }
        None
    }

    /// The inverse: the community episode number a TVDB (season, episode) maps
    /// back to, or `None` when this season does not cover it.
    pub fn community_for_tvdb_episode(&self, tvdb_season: i32, tvdb_episode: i32) -> Option<i32> {
        for range in &self.ranges {
            if range.tvdb_season != tvdb_season || tvdb_episode < range.tvdb_episode_start {
                continue;
            }
            if let Some(end) = range.tvdb_episode_end
                && tvdb_episode > end
            {
                continue;
            }
            let offset = tvdb_episode - range.tvdb_episode_start;
            let community_episode = range.community_episode_start + offset;
            if let Some(end) = range.community_episode_end
                && community_episode > end
            {
                continue;
            }
            return Some(community_episode);
        }
        None
    }
}

/// One TVDB episode order (`official`, `alternate`, `dvd`, …) as SMG serves it.
///
/// They derive a numbering bridge, and a series pinned to one of them takes its
/// episode list from that order, so an entry carries what an episode shows.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EpisodeOrderSet {
    /// TVDB `season_type`, lowercased by SMG (`"official"`, `"alternate"`, …).
    pub season_type: String,
    pub entries: Vec<EpisodeOrderEntry>,
}

/// One episode as a given TVDB order numbers it. `tvdb_id` is the episode's
/// stable identity and is what joins the orders to each other.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EpisodeOrderEntry {
    pub tvdb_id: i64,
    pub season_number: Option<i32>,
    pub episode_number: Option<i32>,
    pub absolute_number: Option<i32>,
    /// SMG's contiguous renumbering; set only on entries of the `absolute`
    /// order. See [`AbsoluteScale`].
    #[serde(default)]
    pub contiguous_absolute_number: Option<i32>,
    pub name: String,
    #[serde(default)]
    pub tmdb_id: Option<i64>,
    /// `YYYY-MM-DD`, empty when unknown.
    #[serde(default)]
    pub aired: String,
    #[serde(default)]
    pub runtime_minutes: Option<i32>,
    #[serde(default)]
    pub overview: String,
    #[serde(default)]
    pub image_url: String,
}

/// Build a numbering bridge from two TVDB episode orders of the same series.
///
/// `official` is the order the catalog itself follows; `alternate` is the one
/// release groups number by. The two are joined on `tvdb_id` — the only thing
/// they reliably share — and the result is grouped by alternate season and
/// compressed into runs of consecutive episodes that keep a constant offset,
/// which is exactly the shape [`AnimeCommunitySeasonRange`] stores.
///
/// Returns `None` when there is nothing to translate: an empty alternate order,
/// no episode present in both orders, or an alternate order that numbers every
/// shared episode exactly as the official one does.
#[must_use]
pub fn numbering_bridge_from_episode_orders(
    official: &[EpisodeOrderEntry],
    alternate: &[EpisodeOrderEntry],
    source: NumberingBridgeSource,
) -> Option<AnimeNumberingBridge> {
    if official.is_empty() || alternate.is_empty() {
        return None;
    }
    let mut official_by_tvdb_id = std::collections::HashMap::new();
    for entry in official {
        let (Some(season), Some(episode)) = (entry.season_number, entry.episode_number) else {
            continue;
        };
        if season < 0 || episode <= 0 {
            continue;
        }
        // A duplicated id in one order makes its numbering unusable rather
        // than merely partial: there is no way to say which row is meant.
        if official_by_tvdb_id
            .insert(entry.tvdb_id, (season, episode))
            .is_some()
        {
            return None;
        }
    }
    if official_by_tvdb_id.is_empty() {
        return None;
    }

    // alternate season -> (alternate episode, official season, official episode)
    let mut by_alternate_season: std::collections::BTreeMap<i32, Vec<(i32, i32, i32)>> =
        std::collections::BTreeMap::new();
    let mut seen_alternate = std::collections::HashSet::new();
    let mut identical = true;
    let mut mapped = 0usize;
    for entry in alternate {
        let (Some(season), Some(episode)) = (entry.season_number, entry.episode_number) else {
            continue;
        };
        if season <= 0 || episode <= 0 {
            continue;
        }
        let Some(&(official_season, official_episode)) = official_by_tvdb_id.get(&entry.tvdb_id)
        else {
            continue;
        };
        if !seen_alternate.insert((season, episode)) {
            return None;
        }
        if (season, episode) != (official_season, official_episode) {
            identical = false;
        }
        mapped = mapped.saturating_add(1);
        by_alternate_season.entry(season).or_default().push((
            episode,
            official_season,
            official_episode,
        ));
    }
    if mapped == 0 || identical {
        return None;
    }

    let mut seasons = Vec::new();
    for (index, mut rows) in by_alternate_season {
        rows.sort_unstable();
        let mut ranges: Vec<AnimeCommunitySeasonRange> = Vec::new();
        for (alternate_episode, official_season, official_episode) in rows.iter().copied() {
            if let Some(last) = ranges.last_mut()
                && last.tvdb_season == official_season
                && last.community_episode_end == Some(alternate_episode - 1)
                && last.tvdb_episode_end == Some(official_episode - 1)
            {
                last.community_episode_end = Some(alternate_episode);
                last.tvdb_episode_end = Some(official_episode);
                continue;
            }
            ranges.push(AnimeCommunitySeasonRange {
                community_episode_start: alternate_episode,
                community_episode_end: Some(alternate_episode),
                tvdb_season: official_season,
                tvdb_episode_start: official_episode,
                tvdb_episode_end: Some(official_episode),
            });
        }
        // `episode_count` is only meaningful when this alternate season is a
        // closed run starting at 1; the whole-pack projection reads it as
        // "episodes 1..=count all map", and a gapped season does not.
        let episode_count = rows
            .iter()
            .enumerate()
            .all(|(offset, (episode, _, _))| i32::try_from(offset + 1) == Ok(*episode))
            .then(|| i32::try_from(rows.len()).ok())
            .flatten();
        seasons.push(AnimeCommunitySeason {
            season_number: None,
            display_title: None,
            index,
            anidb_id: None,
            anilist_id: None,
            mal_id: None,
            titles: Vec::new(),
            ranges,
            absolute_start: None,
            contiguous_absolute_start: None,
            episode_count,
        });
    }
    if seasons.is_empty() {
        return None;
    }

    let season_type = source_season_type(source);
    Some(AnimeNumberingBridge {
        generated_on: season_type.to_string(),
        corroborating_order: Some(season_type.to_string()),
        source,
        seasons,
    })
}

fn source_season_type(source: NumberingBridgeSource) -> &'static str {
    match source {
        NumberingBridgeSource::TvdbDvd => "dvd",
        NumberingBridgeSource::TvdbAlternate | NumberingBridgeSource::AnimeCommunity => "alternate",
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct MovieReleaseDates {
    pub market: String,
    pub fetched: bool,
    pub theatrical_dates: Vec<String>,
    pub digital_dates: Vec<String>,
    pub physical_dates: Vec<String>,
    /// Theatrical dates from every country, earliest first. Rows written
    /// before these worldwide fields existed read back empty.
    pub any_market_theatrical_dates: Vec<String>,
    /// Digital release dates from every country, earliest first.
    pub any_market_digital_dates: Vec<String>,
    /// Physical release dates from every country, earliest first.
    pub any_market_physical_dates: Vec<String>,
    /// Some country has a home release whose date could not be read.
    pub any_market_home_dates_unusable: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Title {
    pub id: String,
    pub library_id: String,
    pub name: String,
    pub facet: MediaFacet,
    pub monitored: bool,
    /// The operator's labels, in the order the title holds them. Settings
    /// live in [`Self::options`].
    pub tags: Vec<String>,
    /// The title's own settings.
    #[serde(default)]
    pub options: TitleOptions,
    pub external_ids: Vec<ExternalId>,
    pub root_folder_id: String,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
    // rich metadata (hydrated from metadata gateway)
    /// MyAnimeList facts hydration records for an anime title.
    #[serde(default)]
    pub anime_facts: AnimeFacts,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub poster_url: Option<String>,
    pub poster_source_url: Option<String>,
    pub background_url: Option<String>,
    pub background_source_url: Option<String>,
    pub sort_title: Option<String>,
    pub catalog_sort_key: String,
    pub slug: Option<String>,
    pub imdb_id: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub popularity: Option<f64>,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    pub content_status: Option<String>,
    pub language: Option<String>,
    pub first_aired: Option<String>,
    pub network: Option<String>,
    pub studio: Option<String>,
    pub country: Option<String>,
    pub aliases: Vec<String>,
    pub tagged_aliases: Vec<TaggedAlias>,
    pub metadata_language: Option<String>,
    pub metadata_fetched_at: Option<DateTime<Utc>>,
    pub min_availability: Option<String>,
    pub digital_release_date: Option<String>,
    #[serde(default)]
    pub movie_release_dates: Option<MovieReleaseDates>,
    pub folder_path: Option<String>,
}

pub const SEARCH_LANGUAGES_TAG_PREFIX: &str = "scryer:search-languages:";
pub const SEARCH_ALIASES_TAG_PREFIX: &str = "scryer:search-aliases:";

impl Title {
    /// The languages the title's searches use instead of its library's;
    /// `Some(vec![])` searches in none.
    pub fn search_languages_override(&self) -> Option<Vec<String>> {
        self.options.search_languages.clone()
    }

    pub fn custom_search_aliases(&self) -> Vec<String> {
        self.options.search_aliases.clone()
    }

    pub fn with_custom_search_aliases(&self) -> Self {
        let mut title = self.clone();
        for alias in &self.options.search_aliases {
            if !title.aliases.contains(alias) {
                title.aliases.push(alias.clone());
            }
        }
        title
    }

    /// The labels followed by the settings and anime facts as tag entries:
    /// the bag the deprecated `tags` field reports, and the strings delay
    /// profiles and notification plugins match against.
    pub fn legacy_tag_bag(&self) -> Vec<String> {
        let mut bag = self.tags.clone();
        bag.extend(self.options.legacy_tag_entries());
        bag.extend(self.anime_facts.legacy_tag_entries());
        bag
    }

    /// Take the labels, settings and anime facts a stored tag bag holds, the
    /// way a row written before the split is read. Unknown reserved entries
    /// are dropped.
    pub fn assign_from_tag_bag(&mut self, bag: &[String]) {
        let parsed = parse_title_tag_bag(bag, TitleTagBagSource::Stored);
        self.tags = parsed.labels;
        self.options = parsed.options;
        self.anime_facts = parsed.anime_facts;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleExternalRating {
    pub source: String,
    pub value: Option<f64>,
    pub score: Option<f64>,
    pub normalized: f64,
    pub votes: Option<i32>,
    pub url: String,
}

impl TitleExternalRating {
    /// Whether the source rated the title at all. A source that has not still
    /// lists it, with a zero or a negative score; a zero that people voted for
    /// is a score.
    pub fn is_rated(&self) -> bool {
        self.normalized > 0.0
            || (self.score.or(self.value).unwrap_or(self.normalized) == 0.0
                && self.votes.is_some_and(|votes| votes > 0))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleRatingSummary {
    pub rating: Option<f64>,
    pub rating_sources: Vec<String>,
    pub external_ratings: Vec<TitleExternalRating>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleCredit {
    pub kind: String,
    pub person_id: String,
    pub person_name: String,
    pub person_original_name: String,
    pub person_image_url: String,
    pub person_source: String,
    pub person_external_id: String,
    pub character_name: String,
    pub language: String,
    pub billing_order: i32,
    pub episode_count: Option<i32>,
}

/// The video site a trailer is hosted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleTrailerSite {
    Youtube,
    Vimeo,
    Dailymotion,
    /// Hosted somewhere the gateway does not key by video id; only the link
    /// is usable.
    Other,
}

impl TitleTrailerSite {
    /// The one conversion from the gateway's wire value. A site this build
    /// does not know is `Other`, which still carries a usable link.
    pub fn from_gateway(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "youtube" => Self::Youtube,
            "vimeo" => Self::Vimeo,
            "dailymotion" => Self::Dailymotion,
            _ => Self::Other,
        }
    }
}

/// Whether a video is a full trailer or a teaser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleTrailerKind {
    Trailer,
    Teaser,
}

impl TitleTrailerKind {
    /// The one conversion from the gateway's wire value; a value this build
    /// does not know reads as unstated.
    pub fn from_gateway(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "trailer" => Some(Self::Trailer),
            "teaser" => Some(Self::Teaser),
            _ => None,
        }
    }
}

/// One trailer or teaser of a title, in the order the gateway gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleTrailer {
    pub site: TitleTrailerSite,
    /// The video id on `site`; empty when the site is `Other`.
    pub key: String,
    pub url: String,
    /// ISO 639-1 code, when the provider states one.
    pub language: Option<String>,
    pub name: Option<String>,
    pub kind: Option<TitleTrailerKind>,
    pub official: Option<bool>,
}

/// How a service offers a title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleWatchAccess {
    /// Included in a subscription to the service.
    Stream,
    Rent,
    Buy,
}

impl TitleWatchAccess {
    /// The one conversion from the gateway's wire value; a value this build
    /// does not know is not an offer it can describe.
    pub fn from_gateway(value: &str) -> Option<Self> {
        match value {
            "flatrate" => Some(Self::Stream),
            "rent" => Some(Self::Rent),
            "buy" => Some(Self::Buy),
            _ => None,
        }
    }
}

/// One service offering a title in one country, in the gateway's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleWatchProvider {
    /// The service's id at the gateway's source for it.
    pub provider_id: i32,
    pub name: String,
    pub access: TitleWatchAccess,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MovieEntity {
    pub id: String,
    pub title: String,
    pub sort_title: Option<String>,
    pub slug: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
    pub language: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub content_status: Option<String>,
    pub studio: Option<String>,
    pub digital_release_date: Option<String>,
    pub imdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub mal_id: Option<String>,
    pub anidb_id: Option<String>,
    #[serde(default)]
    pub ratings: Option<TitleRatingSummary>,
    #[serde(default)]
    pub credits: Option<Vec<TitleCredit>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SeriesMovieLink {
    pub id: String,
    pub series_title_id: String,
    pub movie: MovieEntity,
    pub placement: Option<String>,
    pub narrative_order: Option<String>,
    pub after_season: Option<i32>,
    pub before_season: Option<i32>,
    pub linked_episode_id: Option<String>,
    pub association_confidence: Option<String>,
    pub continuity_status: Option<String>,
    pub movie_form: Option<String>,
    pub confidence: Option<String>,
    pub signal_summary: Option<String>,
    pub source: Option<String>,
    /// Explicit operator choice; absent values follow title/metadata policy.
    pub monitoring_override: Option<bool>,
    /// False when metadata no longer reports this derived relationship.
    pub metadata_active: bool,
    pub monitored: bool,
    pub legacy_collection_id: Option<String>,
    /// User tags applied to this series movie, by label.
    ///
    /// A series movie is a link, not a title, so it carries its own bag rather
    /// than borrowing the series title's: the same `movie_entities` row can be
    /// linked from several series, and each placement is tagged on its own.
    /// Same registry gate, same normalization, and the same reserved `scryer:`
    /// namespace rule as `Title::tags`.
    #[serde(default)]
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionType {
    #[default]
    Season,
    Movie,
    Arc,
    Specials,
    /// The stored text names no type this version has. The row keeps its
    /// stored text and is left alone: not a season, not a movie, not specials.
    Unknown,
}

impl CollectionType {
    /// Whether a collection of this type takes a place among a title's
    /// seasons. One of an unknown type does: nothing acts on it, and the
    /// seasons beside it keep the positions they have with it there.
    pub fn takes_season_place(self) -> bool {
        match self {
            Self::Season | Self::Unknown => true,
            Self::Movie | Self::Arc | Self::Specials => false,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Season => "season",
            Self::Movie => "movie",
            Self::Arc => "arc",
            Self::Specials => "specials",
            Self::Unknown => "unknown",
        }
    }

    /// The type a stored text names, [`CollectionType::Unknown`] when it names
    /// none. Input from a caller goes through [`CollectionType::parse`], which
    /// refuses it instead.
    pub fn from_stored(value: &str) -> Self {
        Self::parse(value).unwrap_or(Self::Unknown)
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "season" => Some(Self::Season),
            "movie" => Some(Self::Movie),
            "arc" => Some(Self::Arc),
            "specials" => Some(Self::Specials),
            // Legacy persisted rows are migrated to series_movie_links; treat
            // any stragglers as movie-like collections instead of exposing a
            // first-class collection type again.
            "interstitial" => Some(Self::Movie),
            _ => None,
        }
    }
}

impl std::fmt::Display for CollectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Collection {
    pub id: String,
    pub title_id: String,
    pub collection_type: CollectionType,
    pub collection_index: String,
    pub label: Option<String>,
    pub ordered_path: Option<String>,
    pub narrative_order: Option<String>,
    pub first_episode_number: Option<String>,
    pub last_episode_number: Option<String>,
    pub monitored: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpisodeType {
    #[default]
    Standard,
    Special,
    Official,
    Ova,
    Ona,
    Alternate,
    /// The stored text names no type this version has. The row keeps its
    /// stored text and is left alone: not searched for, not renamed, never
    /// deleted on its own. It still takes its place beside the others.
    Unknown,
}

impl EpisodeType {
    /// Every stored text that names a type, for a statement that must leave
    /// out rows whose type is [`EpisodeType::Unknown`].
    pub const STORED_NAMES: [&'static str; 6] =
        ["standard", "special", "official", "ova", "ona", "alternate"];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Special => "special",
            Self::Official => "official",
            Self::Ova => "ova",
            Self::Ona => "ona",
            Self::Alternate => "alternate",
            Self::Unknown => "unknown",
        }
    }

    /// The type a stored text names, [`EpisodeType::Unknown`] when it names
    /// none. Input from a caller goes through [`EpisodeType::parse`], which
    /// refuses it instead.
    pub fn from_stored(value: &str) -> Self {
        Self::parse(value).unwrap_or(Self::Unknown)
    }

    pub fn is_known(self) -> bool {
        match self {
            Self::Standard
            | Self::Special
            | Self::Official
            | Self::Ova
            | Self::Ona
            | Self::Alternate => true,
            Self::Unknown => false,
        }
    }

    /// Whether an episode of this type takes a place among a season's regular
    /// episodes. One of an unknown type does: nothing acts on it, and the
    /// counts, shares and mappings of the episodes beside it stay as they are
    /// with it there.
    pub fn takes_regular_place(self) -> bool {
        match self {
            Self::Standard | Self::Unknown => true,
            Self::Special | Self::Official | Self::Ova | Self::Ona | Self::Alternate => false,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "standard" => Some(Self::Standard),
            "special" => Some(Self::Special),
            "official" => Some(Self::Official),
            "ova" => Some(Self::Ova),
            "ona" => Some(Self::Ona),
            "alternate" => Some(Self::Alternate),
            _ => None,
        }
    }
}

/// Which anime episodes a title's filler and recap policies leave
/// unmonitored: filler under `skip_filler`, recaps under `skip_recap`. A
/// title that is not anime skips nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EpisodeSkipPolicy {
    pub filler: bool,
    pub recap: bool,
}

impl EpisodeSkipPolicy {
    /// Skips nothing.
    pub const NONE: Self = Self {
        filler: false,
        recap: false,
    };

    /// Whether the policy leaves `episode` unmonitored.
    pub fn skips(&self, episode: &Episode) -> bool {
        (self.filler && episode.is_filler) || (self.recap && episode.is_recap)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Episode {
    pub id: String,
    pub title_id: String,
    pub collection_id: Option<String>,
    pub episode_type: EpisodeType,
    pub episode_number: Option<String>,
    pub season_number: Option<String>,
    pub episode_label: Option<String>,
    pub title: Option<String>,
    pub air_date: Option<String>,
    pub duration_seconds: Option<i64>,
    pub has_multi_audio: bool,
    pub has_subtitle: bool,
    pub is_filler: bool,
    pub is_recap: bool,
    /// TVDB's raw absolute number. See [`AbsoluteScale`] before matching on it.
    pub absolute_number: Option<String>,
    /// SMG's contiguous absolute number: TVDB's absolute order renumbered
    /// 1..n over story episodes only, so a special interleaved into the
    /// absolute order does not shift every later episode. `None` for series
    /// without an absolute order and where SMG could not number safely.
    pub contiguous_absolute_number: Option<i32>,
    pub overview: Option<String>,
    pub tvdb_id: Option<String>,
    /// TMDB's episode id. Set for a TMDB-primary series' episodes, which have
    /// no TVDB id; `None` for TVDB-backed series and rows written before 0263.
    pub tmdb_id: Option<String>,
    pub image_url: Option<String>,
    pub monitored: bool,
    pub created_at: DateTime<Utc>,
    /// Where the title's library layout places this episode, when its Library
    /// numbering differs from the official numbers; `None` lays it out under
    /// `season_number` and `episode_number`. Written only by hydration and the
    /// library numbering setting, never by the ordinary episode writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<EpisodeLayout>,
}

impl Episode {
    /// Whether this is a published episode the episode order its series
    /// follows has no place for. It is kept, without numbers, only because a
    /// file is linked to it: nothing searches for it and its file keeps its
    /// name.
    #[must_use]
    pub fn is_outside_episode_order(&self) -> bool {
        self.season_number.is_none() && self.episode_number.is_none() && self.tvdb_id.is_some()
    }
}

/// Which absolute numbering a title's releases are matched on.
///
/// TVDB's absolute order interleaves specials and shorts with story episodes,
/// so its raw numbers drift from the count release groups (and AniDB) use: a
/// special at raw 13 makes story episode 13 raw 14. SMG serves a contiguous
/// renumbering beside the raw one. A title is matched on exactly one of the two
/// — the contiguous scale whenever its catalog carries any contiguous number,
/// the raw scale otherwise — and a catalog number, a bridge season start and a
/// parsed release number are only ever compared on that one scale. Falling back
/// per episode would be wrong: an interleaved special has a raw number but no
/// contiguous one, and its raw number is a story episode's contiguous number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AbsoluteScale {
    /// TVDB's `absolute_number`, as stored.
    #[default]
    Raw,
    /// SMG's `contiguous_absolute_number`.
    Contiguous,
}

impl AbsoluteScale {
    /// The scale a title's catalog is matched on.
    pub fn for_catalog<'a>(episodes: impl IntoIterator<Item = &'a Episode>) -> Self {
        if episodes.into_iter().any(|episode| {
            episode
                .contiguous_absolute_number
                .is_some_and(|number| number > 0)
        }) {
            Self::Contiguous
        } else {
            Self::Raw
        }
    }

    /// An episode's absolute number on this scale, or `None` when it has none
    /// there. Never falls back to the other scale.
    pub fn episode_absolute(self, episode: &Episode) -> Option<u32> {
        match self {
            Self::Raw => episode
                .absolute_number
                .as_deref()
                .and_then(|value| value.trim().parse::<u32>().ok()),
            Self::Contiguous => episode
                .contiguous_absolute_number
                .and_then(|number| u32::try_from(number).ok()),
        }
    }

    /// A community season's first absolute number on this scale.
    pub fn season_absolute_start(self, season: &AnimeCommunitySeason) -> Option<i32> {
        match self {
            Self::Raw => season.absolute_start,
            Self::Contiguous => season.contiguous_absolute_start,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Contiguous => "contiguous",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CalendarEpisode {
    pub id: String,
    pub title_id: String,
    pub library_id: String,
    pub library_name: Option<String>,
    pub library_slug: Option<String>,
    pub title_name: String,
    pub title_slug: Option<String>,
    pub title_facet: String,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub episode_title: Option<String>,
    pub overview: Option<String>,
    pub image_url: Option<String>,
    /// The parent title's background, for an episode; none for a movie.
    pub title_background_url: Option<String>,
    pub air_date: Option<String>,
    /// Whether the movie eligibility date uses an estimated release date.
    pub air_date_estimated: bool,
    pub monitored: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerConfig {
    pub id: String,
    pub name: String,
    pub provider_type: String,
    pub base_url: String,
    pub api_key_encrypted: Option<String>,
    pub rate_limit_seconds: Option<i64>,
    pub rate_limit_burst: Option<i64>,
    /// Sustained query budget the provider allows per minute. `None` means no
    /// budget beyond the request interval.
    #[serde(default)]
    pub max_queries_per_minute: Option<i64>,
    /// Maximum Scryer-observed HTTP requests in a UTC calendar month.
    #[serde(default)]
    pub max_requests_per_month: Option<i64>,
    /// Maximum Scryer-initiated grabs in a UTC calendar month. The slot is
    /// reserved before artifact retrieval and remains consumed if its outcome
    /// is uncertain.
    #[serde(default)]
    pub max_grabs_per_month: Option<i64>,
    /// Maximum Scryer-observed HTTP requests in a UTC calendar day.
    #[serde(default)]
    pub max_requests_per_day: Option<i64>,
    /// Maximum Scryer-initiated grabs in a UTC calendar day, reserved the same
    /// way as the monthly grab slot.
    #[serde(default)]
    pub max_grabs_per_day: Option<i64>,
    pub disabled_until: Option<DateTime<Utc>>,
    pub is_enabled: bool,
    pub enable_interactive_search: bool,
    pub enable_auto_search: bool,
    pub proxy_config_id: Option<String>,
    pub download_client_id: Option<String>,
    pub seeding_profile_id: Option<String>,
    pub managed_parent_config_id: Option<String>,
    pub managed_child_key: Option<String>,
    pub managed_metadata_json: Option<String>,
    pub caps_snapshot_json: Option<String>,
    pub last_health_status: Option<String>,
    pub last_error_message: Option<String>,
    /// Stable cause of the latest failure; the sentence is display-only.
    #[serde(default)]
    pub last_error_code: Option<String>,
    pub last_error_at: Option<DateTime<Utc>>,
    pub config_json: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// What a proxy actually does to a request.
///
/// Derived from the provider type rather than stored: a provider belongs to
/// exactly one family, so a second persisted column would only be a way for
/// the two to disagree.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProxyKind {
    /// The proxy fetches the page itself and hands back a solved response
    /// (Byparr, Trawl). Requires a `ChallengeSolverProtocol`.
    ChallengeSolver,
    /// The proxy only carries bytes: an HTTP CONNECT or SOCKS5 hop that
    /// Scryer's own HTTP client dials through. Carries no solver protocol.
    Transport,
    /// Scryer brings the hop up itself — an SSH session or a userspace
    /// WireGuard device — and then dials through it. Like a transport it only
    /// carries bytes, but it owns credentials and a lifecycle that a plain
    /// transport hop does not have.
    Tunnel,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProxyProviderType {
    Byparr,
    Trawl,
    Http,
    Socks4,
    Socks5,
    SshTunnel,
    /// Multiplexed HTTP/3 CONNECT over an authenticated QUIC connection.
    Http3,
    /// A userspace WireGuard tunnel Scryer brings up itself. Same family as
    /// [`Self::SshTunnel`] — it owns credentials and a lifecycle — but it
    /// authenticates with keys alone and has no trust-on-first-use step, so it
    /// never pins a host key.
    WireGuard,
}

impl ProxyProviderType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Byparr => "byparr",
            Self::Trawl => "trawl",
            Self::Http => "http",
            Self::Http3 => "http3",
            Self::Socks4 => "socks4",
            Self::Socks5 => "socks5",
            Self::SshTunnel => "ssh_tunnel",
            Self::WireGuard => "wireguard",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "byparr" => Some(Self::Byparr),
            "trawl" => Some(Self::Trawl),
            "http" => Some(Self::Http),
            "http3" => Some(Self::Http3),
            "socks4" => Some(Self::Socks4),
            "socks5" => Some(Self::Socks5),
            "ssh_tunnel" => Some(Self::SshTunnel),
            // `wire-guard` reaches this arm as `wire_guard` through the same
            // hyphen rule every other provider gets, so both spellings of the
            // product's own name are accepted.
            "wireguard" | "wire_guard" => Some(Self::WireGuard),
            _ => None,
        }
    }

    pub fn kind(self) -> ProxyKind {
        match self {
            Self::Byparr | Self::Trawl => ProxyKind::ChallengeSolver,
            Self::Http | Self::Socks4 | Self::Socks5 => ProxyKind::Transport,
            Self::SshTunnel | Self::WireGuard | Self::Http3 => ProxyKind::Tunnel,
        }
    }

    pub fn is_challenge_solver(self) -> bool {
        matches!(self.kind(), ProxyKind::ChallengeSolver)
    }

    pub fn is_transport(self) -> bool {
        matches!(self.kind(), ProxyKind::Transport)
    }

    pub fn is_tunnel(self) -> bool {
        matches!(self.kind(), ProxyKind::Tunnel)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChallengeSolverProtocol {
    RequestSolutionV1,
}

impl ChallengeSolverProtocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RequestSolutionV1 => "request_solution_v1",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "request_solution_v1" => Some(Self::RequestSolutionV1),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProxyHealthStatus {
    Unknown,
    Healthy,
    Unhealthy,
}

impl ProxyHealthStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Healthy => "healthy",
            Self::Unhealthy => "unhealthy",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "unknown" => Some(Self::Unknown),
            "healthy" => Some(Self::Healthy),
            "unhealthy" => Some(Self::Unhealthy),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProxyConfig {
    pub id: String,
    pub name: String,
    pub provider_type: ProxyProviderType,
    /// Solve protocol spoken by challenge-solver providers. `None` for
    /// transport providers, which speak no application protocol of their own.
    pub protocol: Option<ChallengeSolverProtocol>,
    pub base_url: String,
    pub request_timeout_seconds: u32,
    pub is_enabled: bool,
    /// Proxy credentials. Named `*_encrypted` for the at-rest column they map
    /// to; in memory these hold plaintext, exactly like
    /// `IndexerConfig::api_key_encrypted`. The store encrypts on write and
    /// decrypts on read.
    pub username_encrypted: Option<String>,
    pub password_encrypted: Option<String>,
    /// SOCKS5 `socks5h` semantics: resolve the destination hostname at the
    /// proxy rather than locally. Meaningless for the other providers.
    pub remote_dns: bool,
    /// Tunnel private key, in PEM form. Same `*_encrypted` convention as the
    /// credentials above: the column is encrypted, this field is plaintext.
    pub private_key_encrypted: Option<String>,
    /// Passphrase protecting `private_key_encrypted`, when the key has one.
    pub private_key_passphrase_encrypted: Option<String>,
    /// WireGuard only: the peer's base64 `PublicKey`, from the `[Peer]`
    /// section. It is the whole of the peer's identity and it is public, so it
    /// is stored and shown in the clear — unlike everything else on this
    /// tunnel.
    pub peer_public_key: Option<String>,
    /// WireGuard only: the optional symmetric `PresharedKey`. Same
    /// `*_encrypted` convention as the credentials — the column is ciphertext,
    /// this field is plaintext base64.
    pub preshared_key_encrypted: Option<String>,
    /// WireGuard only: *our* base64 public key, derived from
    /// `private_key_encrypted` and re-derived whenever it changes. Stored
    /// rather than computed on read so nothing above the workflow needs the
    /// tunnel crate to show the operator the line they must paste into the
    /// server's `[Peer]` section.
    pub tunnel_public_key: Option<String>,
    /// WireGuard only: the interface's own addresses inside the tunnel, from
    /// the `[Interface] Address` line. At least one is required.
    pub tunnel_addresses: Vec<String>,
    /// WireGuard only: resolvers to use *through* the tunnel, from the
    /// `[Interface] DNS` line. May be empty, in which case names cannot be
    /// resolved through this tunnel at all.
    pub tunnel_dns_servers: Vec<String>,
    /// WireGuard only: tunnel MTU. `None` means the engine's default.
    pub tunnel_mtu: Option<u16>,
    /// WireGuard only: `PersistentKeepalive`, in seconds. `None` means the
    /// engine's default; `Some(0)` switches keepalive off.
    pub tunnel_keepalive_seconds: Option<u16>,
    /// Challenge solvers only: the transport proxy or tunnel Scryer dials the
    /// solver through, and through which it sends its own requests that reuse
    /// the solver's clearance. `None` reaches the solver directly.
    pub reach_through_proxy_config_id: Option<String>,
    /// The config `reach_through_proxy_config_id` names, as the store read it
    /// for a runtime lookup. Never persisted or serialized; `None` whenever the
    /// id is unset, and also on reads that only list or edit configs. A
    /// runtime path that finds the id set but this unset fails closed.
    #[serde(skip)]
    pub reach_through: Option<Box<ProxyConfig>>,
    /// Host key pinned on the first successful tunnel connect, formatted the
    /// way OpenSSH prints it (`SHA256:<base64>`). A host key is public, so this
    /// is stored and exposed in the clear; the tunnel engine hard-fails when a
    /// server presents a different one.
    pub host_key_fingerprint: Option<String>,
    /// When the pin above was taken.
    pub host_key_pinned_at: Option<DateTime<Utc>>,
    pub last_health_status: Option<ProxyHealthStatus>,
    pub last_error_message: Option<String>,
    pub last_error_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ProxyConfig {
    pub fn kind(&self) -> ProxyKind {
        self.provider_type.kind()
    }

    pub fn is_challenge_solver(&self) -> bool {
        self.provider_type.is_challenge_solver()
    }

    pub fn is_transport(&self) -> bool {
        self.provider_type.is_transport()
    }

    pub fn is_tunnel(&self) -> bool {
        self.provider_type.is_tunnel()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NabTransportKind {
    DirectNab,
    ProwlarrNabProxy,
}

impl NabTransportKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DirectNab => "direct_nab",
            Self::ProwlarrNabProxy => "prowlarr_nab_proxy",
        }
    }
}

pub fn is_nab_provider_type(provider_type: &str) -> bool {
    matches!(
        provider_type.trim().to_ascii_lowercase().as_str(),
        "amenzb" | "aninzb" | "animetosho-xyz" | "dognzb" | "newznab" | "nzbgeek" | "torznab"
    )
}

impl IndexerConfig {
    pub fn rate_limit_domain_key(&self) -> String {
        let parent_id = self
            .managed_parent_config_id
            .as_deref()
            .filter(|id| !id.trim().is_empty())
            .unwrap_or(&self.id);
        indexer_rate_limit_domain_key(parent_id, self.managed_child_key.as_deref())
    }

    pub fn nab_transport_kind(&self) -> Option<NabTransportKind> {
        if !is_nab_provider_type(&self.provider_type) {
            return None;
        }

        Some(if self.managed_parent_config_id.is_some() {
            NabTransportKind::ProwlarrNabProxy
        } else {
            NabTransportKind::DirectNab
        })
    }

    pub fn is_direct_nab(&self) -> bool {
        self.nab_transport_kind() == Some(NabTransportKind::DirectNab)
    }

    pub fn is_prowlarr_nab_proxy(&self) -> bool {
        self.nab_transport_kind() == Some(NabTransportKind::ProwlarrNabProxy)
    }
}

pub fn indexer_rate_limit_domain_key(config_id: &str, child_key: Option<&str>) -> String {
    let config_id = config_id.trim();
    match child_key.map(str::trim).filter(|key| !key.is_empty()) {
        Some(child_key) => format!("{config_id}:{child_key}"),
        None => config_id.to_string(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewIndexerConfig {
    pub name: String,
    pub provider_type: String,
    pub rate_limit_seconds: Option<i64>,
    pub rate_limit_burst: Option<i64>,
    #[serde(default)]
    pub max_queries_per_minute: Option<i64>,
    #[serde(default)]
    pub max_requests_per_month: Option<i64>,
    #[serde(default)]
    pub max_grabs_per_month: Option<i64>,
    #[serde(default)]
    pub max_requests_per_day: Option<i64>,
    #[serde(default)]
    pub max_grabs_per_day: Option<i64>,
    pub is_enabled: bool,
    pub enable_interactive_search: bool,
    pub enable_auto_search: bool,
    pub proxy_config_id: Option<String>,
    pub download_client_id: Option<String>,
    pub config_json: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadClientStatus {
    #[default]
    Healthy,
    Error,
    Failed,
}

impl DownloadClientStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Error => "error",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "healthy" => Some(Self::Healthy),
            "error" => Some(Self::Error),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadClientConfig {
    pub id: String,
    pub name: String,
    pub client_type: String,
    pub config_json: String,
    pub client_priority: i64,
    pub is_enabled: bool,
    pub status: DownloadClientStatus,
    pub last_error: Option<String>,
    pub last_seen_at: Option<DateTime<Utc>>,
    /// Proxy this client's traffic egresses through, when the operator
    /// assigned one. Same column name and meaning as
    /// `IndexerConfig::proxy_config_id`.
    pub proxy_config_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewDownloadClientConfig {
    pub name: String,
    pub client_type: String,
    pub config_json: String,
    pub client_priority: i64,
    pub is_enabled: bool,
    pub proxy_config_id: Option<String>,
}

/// How a seeding profile treats season packs relative to its own goals.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SeasonPackSeedMode {
    #[default]
    Inherit,
    Override,
}

impl SeasonPackSeedMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inherit => "inherit",
            Self::Override => "override",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "inherit" => Some(Self::Inherit),
            "override" => Some(Self::Override),
            _ => None,
        }
    }
}

/// What happens to a torrent once its resolved seeding goal is met.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SeedGoalMetAction {
    #[default]
    RemoveEntry,
    StopSeeding,
    Keep,
}

impl SeedGoalMetAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RemoveEntry => "remove_entry",
            Self::StopSeeding => "stop_seeding",
            Self::Keep => "keep",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "remove_entry" => Some(Self::RemoveEntry),
            "stop_seeding" => Some(Self::StopSeeding),
            "keep" => Some(Self::Keep),
            _ => None,
        }
    }
}

/// Whether Scryer keeps managing a torrent after it has been imported.
///
/// Sonarr's equivalent is the post-import category: recategorizing drops the
/// torrent out of Sonarr's category-filtered listing, so tracking ends and
/// Sonarr forfeits all further management of it. Scryer lists every torrent and
/// classifies core-side, so the same intent has to be an explicit flag rather
/// than a category trick.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PostImportTracking {
    /// Keep managing the torrent after import: park it while it seeds and act
    /// on the profile's goal-met action once the obligation is discharged.
    #[default]
    Park,
    /// Stop managing the torrent after import. The client entry stays exactly
    /// as it is, is never auto-removed, and leaves Scryer's queue.
    HandOff,
}

impl PostImportTracking {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Park => "park",
            Self::HandOff => "hand_off",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "park" => Some(Self::Park),
            "hand_off" => Some(Self::HandOff),
            _ => None,
        }
    }

    pub fn is_hand_off(self) -> bool {
        self == Self::HandOff
    }
}

/// Named torrent seeding policy assignable to indexers, download-client
/// routing entries, or the global default.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SeedingProfile {
    pub id: String,
    pub name: String,
    /// Share ratio goal. Zero discharges the ratio obligation immediately;
    /// null defers to the client's own limits.
    pub ratio: Option<f64>,
    /// Seed time goal in minutes, or null to defer to the client's own limits.
    pub seed_time_minutes: Option<i64>,
    pub season_pack_mode: SeasonPackSeedMode,
    pub season_pack_ratio: Option<f64>,
    pub season_pack_seed_time_minutes: Option<i64>,
    /// Clamp resolved goals up to tracker-declared minimums when the release
    /// carries them.
    pub honor_tracker_minimums: bool,
    pub goal_met_action: SeedGoalMetAction,
    /// Never auto-remove torrents grabbed under this profile.
    pub never_remove: bool,
    /// Fewest seeders a candidate may report and still be grabbed.
    ///
    /// The odd one out on this profile: every other field is retention policy
    /// applied after the grab, while this is an admission filter applied
    /// before it. It lives here because the tracker that dictates seeding
    /// terms is the same tracker whose swarm health decides whether a grab can
    /// finish at all, so operators reason about both together.
    ///
    /// `None` inherits the system floor, `Some(0)` disables the check, and
    /// `Some(n)` requires at least `n`. A candidate whose seeder count is
    /// unknown is always eligible, whatever this says.
    pub minimum_seeders: Option<i32>,
    /// Whether Scryer keeps managing torrents grabbed under this profile once
    /// they have been imported.
    pub post_import_tracking: PostImportTracking,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl SeedingProfile {
    /// Season-pack goals only apply in `Override` mode; drop stray values so
    /// stored and in-memory profiles agree.
    pub fn normalized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        if self.season_pack_mode == SeasonPackSeedMode::Inherit {
            self.season_pack_ratio = None;
            self.season_pack_seed_time_minutes = None;
        }
        self
    }

    /// Ratio goal for a release, honoring the season-pack override.
    pub fn effective_ratio(&self, season_pack: bool) -> Option<f64> {
        match (season_pack, self.season_pack_mode) {
            (true, SeasonPackSeedMode::Override) => self.season_pack_ratio,
            _ => self.ratio,
        }
    }

    /// Seed-time goal in minutes for a release, honoring the season-pack override.
    pub fn effective_seed_time_minutes(&self, season_pack: bool) -> Option<i64> {
        match (season_pack, self.season_pack_mode) {
            (true, SeasonPackSeedMode::Override) => self.season_pack_seed_time_minutes,
            _ => self.seed_time_minutes,
        }
    }

    /// Field-level validation shared by create and update paths. Name
    /// uniqueness is enforced by the store.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("seeding profile name is required".to_string());
        }
        validate_seed_ratio("ratio", self.ratio)?;
        validate_seed_time_minutes("seed time", self.seed_time_minutes)?;
        validate_seed_ratio("season pack ratio", self.season_pack_ratio)?;
        validate_seed_time_minutes("season pack seed time", self.season_pack_seed_time_minutes)?;
        // Zero disables admission filtering; unset inherits the system floor.
        if self.minimum_seeders.is_some_and(|value| value < 0) {
            return Err("seeding profile minimum seeders cannot be negative".to_string());
        }
        Ok(())
    }
}

fn validate_seed_ratio(label: &str, value: Option<f64>) -> Result<(), String> {
    match value {
        Some(value) if !value.is_finite() || value < 0.0 => Err(format!(
            "seeding profile {label} must be finite and at least 0"
        )),
        _ => Ok(()),
    }
}

fn validate_seed_time_minutes(label: &str, value: Option<i64>) -> Result<(), String> {
    match value {
        Some(value) if value <= 0 => Err(format!("seeding profile {label} must be greater than 0")),
        _ => Ok(()),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubtitleProviderConfig {
    pub id: String,
    pub name: String,
    pub provider_type: String,
    pub config_json: String,
    #[serde(default)]
    /// Empty means no facet.
    pub enabled_facets: StoredFacets,
    pub is_enabled: bool,
    pub last_health_status: Option<String>,
    pub last_error: Option<String>,
    pub last_error_at: Option<DateTime<Utc>>,
    pub disabled_until: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewSubtitleProviderConfig {
    pub name: String,
    pub provider_type: String,
    pub config_json: String,
    #[serde(default)]
    /// Empty means no facet.
    pub enabled_facets: StoredFacets,
    pub is_enabled: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadQueueState {
    Queued,
    Downloading,
    Verifying,
    Repairing,
    Extracting,
    Paused,
    Completed,
    ImportPending,
    /// The client reports a problem the operator can still fix — a disk that
    /// filled up, a permission error, files moved out from under the torrent,
    /// a tracker that stopped answering.
    ///
    /// Deliberately distinct from [`DownloadQueueState::Failed`]: the entry
    /// stays visible with its message and must never enter failed-download
    /// handling (no blocklist, no removal, no re-search). Only `Failed` means
    /// "this grab is over".
    Warning,
    Failed,
}

// ── TrackedDownloads ──────────────────────────────────────────────

pub mod download_reason {
    /// A successful client listing omitted an accepted download.
    pub const CLIENT_ITEM_MISSING: &str = "DOWNLOAD_CLIENT_ITEM_MISSING";
    pub const ALL: &[&str] = &[CLIENT_ITEM_MISSING];

    #[test]
    fn reasons_are_distinct_and_prefixed() {
        let unique: std::collections::HashSet<_> = ALL.iter().collect();
        assert_eq!(unique.len(), ALL.len());
        for reason in ALL {
            assert!(reason.starts_with("DOWNLOAD_"));
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_')
            );
        }
    }
}

/// Scryer's internal workflow state for a download, independent of the
/// download client's reported status.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrackedDownloadState {
    /// Download in progress (queued, downloading, verifying, repairing, extracting).
    Downloading,
    /// Accepted by the client but absent from its successful listing; not a failure.
    Missing,
    /// Client reports completed; scryer validated path + title; queued for import.
    ImportPending,
    /// Import actively running.
    Importing,
    /// All expected files imported; download can be removed from client.
    Imported,
    /// All expected files imported; torrent still seeding toward its goal; not
    /// removable yet.
    ImportedSeeding,
    /// Completed but can't auto-import (title mismatch, bad path, ID-only match).
    ImportBlocked,
    /// Client reports failure or encryption detected; queued for failure processing.
    FailedPending,
    /// Failure processed; redownload triggered if enabled.
    Failed,
    /// Import tracking was dismissed by the operator; retain the client entry and payload.
    ImportDismissed,
    /// User manually ignored; existing client-entry cleanup semantics apply.
    Ignored,
}

impl TrackedDownloadState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Downloading => "downloading",
            Self::Missing => "missing",
            Self::ImportPending => "import_pending",
            Self::Importing => "importing",
            Self::Imported => "imported",
            Self::ImportedSeeding => "imported_seeding",
            Self::ImportBlocked => "import_blocked",
            Self::FailedPending => "failed_pending",
            Self::Failed => "failed",
            Self::ImportDismissed => "import_dismissed",
            Self::Ignored => "ignored",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "downloading" => Some(Self::Downloading),
            "missing" => Some(Self::Missing),
            "import_pending" => Some(Self::ImportPending),
            "importing" => Some(Self::Importing),
            "imported" => Some(Self::Imported),
            "imported_seeding" => Some(Self::ImportedSeeding),
            "import_blocked" => Some(Self::ImportBlocked),
            "failed_pending" => Some(Self::FailedPending),
            "failed" => Some(Self::Failed),
            "import_dismissed" => Some(Self::ImportDismissed),
            "ignored" => Some(Self::Ignored),
            _ => None,
        }
    }

    /// Terminal states survive restart; non-terminal states are re-derived.
    ///
    /// `ImportedSeeding` is deliberately **not** terminal: the download is
    /// still live in the client and has to be re-evaluated against its seeding
    /// goal on every poll until the goal is met.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Imported | Self::Failed | Self::Ignored | Self::ImportDismissed
        )
    }

    /// Import work is finished for this download and must not be dispatched
    /// again. `ImportedSeeding` is settled even though it is not terminal: the
    /// files are already in the library and only the seeding obligation is
    /// outstanding, so re-import or re-observation must not reopen it.
    pub fn is_import_settled(self) -> bool {
        self.is_terminal() || matches!(self, Self::ImportedSeeding)
    }

    /// The download's payload reached the library, whether or not the client
    /// entry has been released yet.
    pub fn counts_as_imported(self) -> bool {
        matches!(self, Self::Imported | Self::ImportedSeeding)
    }
}

/// Health/warning overlay orthogonal to state.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrackedDownloadStatus {
    #[default]
    Ok,
    Warning,
    Error,
}

/// Records how a download was matched to a scryer title.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TitleMatchType {
    /// Direct link via download_submissions (scryer grabbed it).
    Submission,
    /// Matched by embedded client parameters (*scryer_title_id).
    ClientParameter,
    /// Matched by parsing the release title against library.
    TitleParse,
    /// Matched by external ID only (IMDB, TVDB) — ambiguous.
    IdOnly,
    /// No match found.
    #[default]
    Unmatched,
}

impl TitleMatchType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Submission => "submission",
            Self::ClientParameter => "client_parameter",
            Self::TitleParse => "title_parse",
            Self::IdOnly => "id_only",
            Self::Unmatched => "unmatched",
        }
    }
}

/// Per-file import outcome recorded in download_import_artifacts.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportArtifactResult {
    Imported,
    AlreadyPresent,
    Rejected,
}

impl ImportArtifactResult {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Imported => "imported",
            Self::AlreadyPresent => "already_present",
            Self::Rejected => "rejected",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "imported" => Some(Self::Imported),
            "already_present" => Some(Self::AlreadyPresent),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }

    /// Counts toward download completion verification.
    pub fn counts_as_imported(self) -> bool {
        matches!(self, Self::Imported | Self::AlreadyPresent)
    }
}

/// Torrent seeding state for one download-queue row.
///
/// The first block is **observed**: the download-client plugin reports it on
/// every poll (`PluginDownloadItem::{can_remove, can_move_files, completed_at}`
/// plus `PluginTorrentItem::{seed_ratio, seed_time_seconds, is_private,
/// uploaded_bytes}`), and the download-client adapter copies it verbatim onto
/// the queue item. Every field is `Option` because the clients differ wildly in
/// what they expose, and each `None` is load-bearing: it means *unknown*, never
/// `false` and never `true`.
///
/// The second block is **policy**: the seeding goals the grab was resolved
/// under, frozen on the download-submission row at grab time and joined back
/// onto the queue item during enrichment. They are not client state and are
/// absent for downloads Scryer did not grab under a seeding profile.
///
/// `Eq` is deliberately not derived (and is dropped from `DownloadQueueItem`
/// along with it): a seed ratio is a real number and only `PartialEq` is
/// meaningful for it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct DownloadSeedingSnapshot {
    /// The client's own verdict on whether the seeding obligation is
    /// discharged. Tri-state: `None` means this client cannot answer.
    #[serde(default)]
    pub can_remove: Option<bool>,
    /// Whether the payload is complete and stable on disk. **Not** permission
    /// to move it — that additionally requires seeding to be done.
    #[serde(default)]
    pub can_move_files: Option<bool>,
    #[serde(default)]
    pub seed_ratio: Option<f64>,
    #[serde(default)]
    pub seed_time_seconds: Option<i64>,
    /// `Some(true)` arms the private-tracker rail. `None` is unknown, never
    /// "public".
    #[serde(default)]
    pub is_private: Option<bool>,
    #[serde(default)]
    pub uploaded_bytes: Option<i64>,
    /// When the payload finished downloading, RFC3339. The wall-clock fallback
    /// for the time axis on clients with no seed-time counter.
    #[serde(default)]
    pub completed_at: Option<String>,
    /// The client confirmed that the torrent it seeded from is gone while
    /// the entry and its local copy remain, so seeding can never resume. A
    /// client that fetches from a remote seedbox reports this; others leave
    /// it `false`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub torrent_gone: bool,
    /// Resolved ratio goal from the seeding profile this grab used.
    #[serde(default)]
    pub seed_goal_ratio: Option<f64>,
    /// Resolved seed-time goal, in seconds.
    #[serde(default)]
    pub seed_goal_seconds: Option<i64>,
    /// The profile said "seed forever"; this entry is never auto-removed.
    #[serde(default)]
    pub never_remove: bool,
}

impl DownloadSeedingSnapshot {
    /// Whether anything here could only have come from a torrent.
    ///
    /// `can_remove` / `can_move_files` are reported by usenet clients too, so
    /// they do not count; the torrent sub-object fields and the resolved goals
    /// do.
    pub fn has_torrent_signal(&self) -> bool {
        self.seed_ratio.is_some()
            || self.seed_time_seconds.is_some()
            || self.is_private.is_some()
            || self.uploaded_bytes.is_some()
            || self.seed_goal_ratio.is_some()
            || self.seed_goal_seconds.is_some()
            || self.never_remove
    }

    /// Whether the client reported anything at all worth carrying.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadPasswordFailure {
    Required,
    PasswordOrCorruption,
}

impl DownloadPasswordFailure {
    pub fn code(self) -> &'static str {
        match self {
            Self::Required => "archive_password_required",
            Self::PasswordOrCorruption => "archive_password_or_corruption",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::Required => "a new archive password is required",
            Self::PasswordOrCorruption => {
                "the password may be incorrect or the archive may be damaged"
            }
        }
    }
}

impl DownloadPasswordFailure {
    pub const fn reason_code(self) -> &'static str {
        match self {
            Self::Required => "ARCHIVE_PASSWORD_REQUIRED",
            Self::PasswordOrCorruption => "ARCHIVE_PASSWORD_OR_CORRUPTION",
        }
    }

    pub fn from_reason_code(code: &str) -> Option<Self> {
        match code {
            "ARCHIVE_PASSWORD_REQUIRED" => Some(Self::Required),
            "ARCHIVE_PASSWORD_OR_CORRUPTION" => Some(Self::PasswordOrCorruption),
            _ => None,
        }
    }

    /// Compatibility reader for queue snapshots and events written before codes
    /// were stored separately. New producers never concatenate codes and prose.
    pub fn from_legacy_reason(reason: &str) -> Option<Self> {
        if reason == "archive_password_required" || reason.starts_with("ARCHIVE_PASSWORD_REQUIRED:")
        {
            Some(Self::Required)
        } else if reason == "archive_password_or_corruption"
            || reason.starts_with("ARCHIVE_PASSWORD_OR_CORRUPTION:")
        {
            Some(Self::PasswordOrCorruption)
        } else {
            None
        }
    }

    pub fn from_stored_reason(code: Option<&str>, reason: Option<&str>) -> Option<Self> {
        match code {
            Some(code) => Self::from_reason_code(code),
            None => reason.and_then(Self::from_legacy_reason),
        }
    }
}

impl DownloadQueueItem {
    pub fn password_failure(&self) -> Option<DownloadPasswordFailure> {
        if self.state != DownloadQueueState::Failed {
            return None;
        }
        DownloadPasswordFailure::from_stored_reason(
            self.attention_reason_code.as_deref(),
            self.attention_reason.as_deref(),
        )
    }
}

/// A stage of a download client's own post-processing that has no queue state
/// of its own, so the job still counts as downloading while it runs.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadPostProcessingStage {
    /// Waiting for the client's post-processing to start.
    Queued,
    Verifying,
    Repairing,
    Renaming,
    Unpacking,
    Moving,
    /// Running the client's own post-processing script.
    ExecutingScript,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DownloadQueueItem {
    pub id: String,
    pub title_id: Option<String>,
    pub episode_id: Option<String>,
    pub title_name: String,
    pub facet: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    pub client_id: String,
    pub client_name: String,
    pub client_type: String,
    pub state: DownloadQueueState,
    pub progress_percent: u8,
    #[serde(default)]
    pub import_transfer_phase: Option<ImportTransferPhase>,
    #[serde(default)]
    pub import_transfer_bytes: Option<i64>,
    #[serde(default)]
    pub import_transfer_total_bytes: Option<i64>,
    #[serde(default)]
    pub import_transfer_started_at: Option<String>,
    #[serde(default)]
    pub import_transfer_updated_at: Option<String>,
    pub size_bytes: Option<i64>,
    /// How many of the item's bytes the client reports as downloaded. `None`
    /// when the client reports nothing it can be read from, which is not the
    /// same as nothing downloaded. Exactly `size_bytes` when the client has
    /// nothing left to download. A client's running total can pass
    /// `size_bytes` before that, because it includes data fetched twice.
    #[serde(default)]
    pub downloaded_bytes: Option<i64>,
    pub remaining_seconds: Option<i64>,
    pub queued_at: Option<String>,
    pub last_updated_at: Option<String>,
    pub attention_required: bool,
    pub attention_reason: Option<String>,
    /// Stable attention condition, independent of the display sentence.
    #[serde(default)]
    pub attention_reason_code: Option<String>,
    /// For an import held because the file is shorter than its container
    /// declares, the structure behind the hold, its declared end and the
    /// file's length; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention_declared_extent: Option<scryer_media_types::DeclaredExtent>,
    /// Why the source could not be read, when that is what stopped the
    /// import; `None` otherwise.
    #[serde(
        default,
        with = "import_source_fault_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub attention_source_fault: Option<ImportSourceFault>,
    pub download_client_item_id: String,
    #[serde(default)]
    pub download_id: Option<String>,
    pub import_status: Option<ImportStatus>,
    /// Which executor produced `import_status`. A manual import is an operator
    /// action against this exact download, so its outcome outranks a tracked
    /// block that was decided before the operator intervened.
    #[serde(default)]
    pub import_type: Option<ImportType>,
    pub import_error_code: Option<ImportErrorCode>,
    pub import_error_message: Option<String>,
    pub imported_at: Option<String>,
    #[serde(default)]
    pub delete_status: Option<DownloadQueueDeleteStatus>,
    #[serde(default)]
    pub delete_error_message: Option<String>,
    pub is_scryer_origin: bool,
    #[serde(default)]
    pub source_provider: Option<String>,
    /// Scryer's tracked workflow state (populated by TrackedDownloadService).
    #[serde(default)]
    pub tracked_state: Option<TrackedDownloadState>,
    /// Tracked status overlay (Ok/Warning/Error).
    #[serde(default)]
    pub tracked_status: Option<TrackedDownloadStatus>,
    /// Human-readable status messages from tracking.
    #[serde(default)]
    pub tracked_status_messages: Vec<String>,
    /// How the title was resolved for tracking.
    #[serde(default)]
    pub tracked_match_type: Option<TitleMatchType>,
    /// When the next automatic import attempt is due (RFC 3339), while an
    /// attempt that could not finish waits out its backoff. `None` when no
    /// automatic re-attempt is scheduled.
    #[serde(default)]
    pub tracked_import_retry_at: Option<String>,
    /// Torrent seeding observation from the latest client poll, plus the goals
    /// the grab resolved to. `None` for usenet and for clients that report
    /// nothing.
    #[serde(default)]
    pub seeding: Option<DownloadSeedingSnapshot>,
    /// The protocol the client itself reports for this job. Only a client
    /// that carries both protocols and states each job's sets it; `None`
    /// for every other client.
    #[serde(default)]
    pub client_job_protocol: Option<ClientJobProtocol>,
    /// The post-processing stage the client reports for a job it still lists
    /// as downloading. `None` when it reports none, and for every client that
    /// gives such a stage a queue state instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_processing_stage: Option<DownloadPostProcessingStage>,
    /// Whether the client can pause this item, as it stands. Each client
    /// answers for its own items; the queue offers Pause only when this
    /// holds and the item is downloading or queued.
    #[serde(default = "default_true")]
    pub supports_pause: bool,
    /// Whether the client can resume this item once it is paused.
    #[serde(default = "default_true")]
    pub supports_resume: bool,
}

/// A job's protocol as the download client reports it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClientJobProtocol {
    Usenet,
    Torrent,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadQueueDeleteStatus {
    Queued,
    Running,
    Completed,
    Failed,
}

impl DownloadQueueDeleteStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "queued" => Some(Self::Queued),
            "running" => Some(Self::Running),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }
}

pub use scryer_media_types::formats::{
    VIDEO_EXTENSIONS, canonical_video_extension, preferred_video_extension_for_container,
};

pub const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "ass", "ssa", "sub", "vtt", "idx"];

pub const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "avif"];

pub fn is_video_file(path: &std::path::Path) -> bool {
    canonical_video_extension(path).is_some()
}

/// A recognized video that can represent its own library item, rather than a companion.
pub fn is_standalone_video_file(path: &std::path::Path) -> bool {
    scryer_media_types::formats::is_standalone_video_path(path)
}

pub fn is_disc_image(path: &std::path::Path) -> bool {
    scryer_media_types::formats::media_format_for_path(path).is_some_and(|entry| {
        entry.handling == scryer_media_types::formats::MediaHandling::DiscImage
    })
}

pub fn is_subtitle_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map_or_default(|ext| SUBTITLE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

pub fn is_image_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map_or_default(|ext| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// Extensions of files a media download has no business delivering: programs,
/// installers, scripts and shortcuts for any desktop platform. A completed
/// download whose only payload is one of these is not media, and is failed as
/// a bad grab rather than parked for manual review. Compared ASCII
/// case-insensitively against the final extension.
pub const EXECUTABLE_EXTENSIONS: &[&str] = &[
    "exe", "bat", "cmd", "com", "scr", "msi", "vbs", "ps1", "lnk", "js", "jar", "dll", "pif",
    "app", "dmg", "pkg", "sh",
];

/// Extensions of the plain companion files a release carries next to its
/// payload (info, checks, artwork, subtitles, the NZB itself and recovery
/// sets). They never make a download's contents ambiguous on their own.
pub const DOWNLOAD_HELPER_EXTENSIONS: &[&str] = &[
    "nfo", "sfv", "srr", "txt", "jpg", "jpeg", "png", "srt", "sub", "idx", "nzb", "par2", "md5",
];

fn has_extension_in(path: &std::path::Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            extensions
                .iter()
                .any(|known| known.eq_ignore_ascii_case(ext))
        })
}

pub fn is_executable_file(path: &std::path::Path) -> bool {
    has_extension_in(path, EXECUTABLE_EXTENSIONS)
}

pub fn is_download_helper_file(path: &std::path::Path) -> bool {
    has_extension_in(path, DOWNLOAD_HELPER_EXTENSIONS)
}

/// What a completed download that yielded no importable video holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoVideoDownloadContents<'a> {
    /// No files at all.
    Empty,
    /// Executables and nothing else but plain helper files: an unwanted
    /// grab. Holds every executable, in the order given.
    UnwantedExecutables(Vec<&'a std::path::Path>),
    /// Anything else: a (sample) video, an extensionless or unknown file, an
    /// archive or archive volume, or helpers alone. Needs a human.
    Other,
}

/// Classify the files of a completed download that produced no importable
/// video. Only a set made of executables plus plain helpers, with at least
/// one executable, is [`NoVideoDownloadContents::UnwantedExecutables`]; a
/// single file that is neither video, executable nor helper makes the whole
/// set [`NoVideoDownloadContents::Other`].
pub fn classify_no_video_download<'a, I>(files: I) -> NoVideoDownloadContents<'a>
where
    I: IntoIterator<Item = &'a std::path::Path>,
{
    let mut executables = Vec::new();
    let mut saw_any = false;
    for file in files {
        saw_any = true;
        if is_video_file(file) {
            return NoVideoDownloadContents::Other;
        }
        if is_executable_file(file) {
            executables.push(file);
        } else if !is_download_helper_file(file) {
            return NoVideoDownloadContents::Other;
        }
    }
    if !saw_any {
        NoVideoDownloadContents::Empty
    } else if executables.is_empty() {
        NoVideoDownloadContents::Other
    } else {
        NoVideoDownloadContents::UnwantedExecutables(executables)
    }
}

pub const ARCHIVE_EXTENSIONS: &[&str] = &["rar", "7z", "zip"];

/// Check if a path is a RAR volume file (.rar, .r00, .r01, etc.)
pub fn is_rar_volume(path: &std::path::Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let lower = ext.to_ascii_lowercase();
    lower == "rar"
        || (lower.starts_with('r')
            && lower.len() >= 2
            && lower[1..].chars().all(|c| c.is_ascii_digit()))
}

pub fn is_archive_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map_or_default(|ext| ARCHIVE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompletedDownload {
    pub client_type: String,
    pub client_id: String,
    pub download_client_item_id: String,
    #[serde(default)]
    pub download_id: Option<String>,
    /// Downloader-provided display/group label. This is non-semantic: import
    /// identity and scoring must use durable submission provenance or
    /// `release_name`, never this value.
    pub name: String,
    /// The release name to parse and score.
    ///
    /// For a download Scryer grabbed this is the indexer release title that was
    /// persisted at grab time (`download_submissions.source_title`) and is
    /// stamped here when the completed download is resolved against its
    /// submission (a submission recorded without one keeps the client-reported
    /// name below). For a download Scryer merely observes it is the best
    /// client-reported original release/artifact name, which is
    /// client-specific and only as good as the client's field:
    /// SABnzbd `nzb_name` (upload filename, extension stripped), Weaver
    /// `originalTitle` (stamped at submit), NZBGet `NZBName` (which NZBGet
    /// keeps identical to the mutable `Name`), or a plugin-provided value
    /// (torrent clients rarely have one). `None` when the client exposes
    /// nothing better than `name`.
    #[serde(default, alias = "nzb_name")]
    pub release_name: Option<String>,
    pub dest_dir: String,
    pub category: Option<String>,
    pub size_bytes: Option<i64>,
    pub completed_at: Option<DateTime<Utc>>,
    pub parameters: Vec<(String, String)>,
    /// Files the client wrote under a different name than they were posted
    /// with (shortened, cleaned of characters a filesystem refuses, or made
    /// unique), each with its posted name. Empty when the client reports
    /// none; only Weaver does.
    #[serde(default)]
    pub posted_file_names: Vec<PostedFileName>,
    /// Subtitle sidecar files an HTTP-family plugin client wrote next to the
    /// media, as absolute paths. Empty for every other client.
    #[serde(default)]
    pub subtitle_paths: Vec<String>,
    /// The protocol the client itself reports for this job, as on
    /// `DownloadQueueItem::client_job_protocol`. `None` for every other
    /// client.
    #[serde(default)]
    pub client_job_protocol: Option<ClientJobProtocol>,
    /// The network share the client says it put the finished job on. `None`
    /// when the job is not on a share or the client does not say; only Weaver
    /// does.
    #[serde(default)]
    pub output_share: Option<DownloadOutputShare>,
    /// How `dest_dir` was settled.
    #[serde(default)]
    pub dest_dir_origin: DestDirOrigin,
    /// Which files under `dest_dir` are this download's.
    #[serde(default)]
    pub content: DownloadContent,
}

impl CompletedDownload {
    /// Whether `dest_dir` ends in the download's own name. Such a folder was
    /// made for it: a folder several downloads share has a name of its own.
    pub fn folder_has_its_name(&self) -> bool {
        let name = self.name.trim();
        !name.is_empty()
            && self
                .dest_dir
                .trim()
                .trim_end_matches(['/', '\\'])
                .rsplit(['/', '\\'])
                .next()
                == Some(name)
    }
}

/// A finished job's folder on a network share, as the download client names
/// it. Untrusted: nothing here is a path Scryer may open until it is matched
/// to a share Scryer holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadOutputShare {
    /// The client's own id for the share. It names nothing in Scryer.
    pub share_id: i64,
    pub host: String,
    pub share: String,
    /// The job's folder inside the share, separated by `/`.
    pub path: String,
}

/// Where a completed download's `dest_dir` came from.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DestDirOrigin {
    /// The path the client reported, with the operator's remote path mapping
    /// applied when one matches.
    #[default]
    Client,
    /// The folder on a network share Scryer holds, matched from
    /// `output_share`. It is already a path on this host.
    HeldShare,
    /// An origin this build does not know, saved by a newer one.
    #[serde(other)]
    Unknown,
}

/// Which files under a completed download's `dest_dir` belong to it. An import
/// never reads, and a cleanup never removes, a file outside this.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DownloadContent {
    /// `dest_dir`, a file or a folder, is the download's alone.
    #[default]
    Own,
    /// The client reported `dest_dir` as the download's and could not be asked
    /// whether it puts others there too. It is imported as the download's own,
    /// and never removed as a whole.
    OwnUnconfirmed,
    /// `dest_dir` may hold other downloads' files too. These paths, relative
    /// to it and naming files or folders, are the download's.
    Files { paths: Vec<String> },
    /// `dest_dir` may hold other downloads' files too, and the client cannot
    /// say which are this one's.
    Shared,
    /// Nobody has been able to say yet; also what a form saved by a newer
    /// build reads as.
    #[serde(other)]
    Unsettled,
}

/// A downloaded file's name on disk and the name it was posted with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostedFileName {
    /// The file's name inside the download's `dest_dir`.
    pub name: String,
    pub posted_name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportStatus {
    #[default]
    Pending,
    Running,
    Processing,
    Completed,
    Failed,
    Skipped,
}

impl ImportStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Processing => "processing",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "running" => Some(Self::Running),
            "processing" => Some(Self::Processing),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            "skipped" => Some(Self::Skipped),
            _ => None,
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Skipped)
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Pending | Self::Running | Self::Processing)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportTransferPhase {
    Extracting,
    Waiting,
    Copying,
    Verifying,
    Finalizing,
}

impl ImportTransferPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Extracting => "extracting",
            Self::Waiting => "waiting",
            Self::Copying => "copying",
            Self::Verifying => "verifying",
            Self::Finalizing => "finalizing",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "extracting" => Some(Self::Extracting),
            "copying" => Some(Self::Copying),
            "finalizing" => Some(Self::Finalizing),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportType {
    MovieDownload,
    SeriesDownload,
    ManualImport,
    RenamePreview,
    RenameApplyTitle,
    RenameApplyFacet,
    RenameApplyResult,
    RenameIoFailed,
    RenameMove,
    RenameStalePlan,
    /// The titles of a disc read from a worker's drive, each placed as its
    /// own library file. No download is involved.
    OpticalDisc,
}

impl ImportType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MovieDownload => "movie_download",
            Self::SeriesDownload => "series_download",
            Self::ManualImport => "manual_import",
            Self::RenamePreview => "rename_preview",
            Self::RenameApplyTitle => "rename_apply_title",
            Self::RenameApplyFacet => "rename_apply_facet",
            Self::RenameApplyResult => "rename_apply_result",
            Self::RenameIoFailed => "rename_io_failed",
            Self::RenameMove => "rename_move",
            Self::RenameStalePlan => "rename_stale_plan",
            Self::OpticalDisc => "optical_disc",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "movie_download" => Some(Self::MovieDownload),
            "series_download" => Some(Self::SeriesDownload),
            "manual_import" => Some(Self::ManualImport),
            "rename_preview" => Some(Self::RenamePreview),
            "rename_apply_title" => Some(Self::RenameApplyTitle),
            "rename_apply_facet" => Some(Self::RenameApplyFacet),
            "rename_apply_result" => Some(Self::RenameApplyResult),
            "rename_io_failed" => Some(Self::RenameIoFailed),
            "rename_move" => Some(Self::RenameMove),
            "rename_stale_plan" => Some(Self::RenameStalePlan),
            "optical_disc" => Some(Self::OpticalDisc),
            _ => None,
        }
    }

    pub fn is_rename(self) -> bool {
        matches!(
            self,
            Self::RenamePreview
                | Self::RenameApplyTitle
                | Self::RenameApplyFacet
                | Self::RenameApplyResult
                | Self::RenameIoFailed
                | Self::RenameMove
                | Self::RenameStalePlan
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportErrorCode {
    FileNotFound,
    EpisodeNotFound,
    EpisodeLookupFailed,
    SourceJobFailed,
    SceneSubtitlePending,
    PolicyMismatch,
    IoFailed,
    PermissionDenied,
    DiskFull,
    Unknown,
}

impl ImportErrorCode {
    pub const ALL: [Self; 10] = [
        Self::FileNotFound,
        Self::EpisodeNotFound,
        Self::EpisodeLookupFailed,
        Self::SourceJobFailed,
        Self::SceneSubtitlePending,
        Self::PolicyMismatch,
        Self::IoFailed,
        Self::PermissionDenied,
        Self::DiskFull,
        Self::Unknown,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::FileNotFound => "file_not_found",
            Self::EpisodeNotFound => "episode_not_found",
            Self::EpisodeLookupFailed => "episode_lookup_failed",
            Self::SourceJobFailed => "source_job_failed",
            Self::SceneSubtitlePending => "scene_subtitle_pending",
            Self::PolicyMismatch => "policy_mismatch",
            Self::IoFailed => "io_failed",
            Self::PermissionDenied => "permission_denied",
            Self::DiskFull => "disk_full",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "file_not_found" => Some(Self::FileNotFound),
            "episode_not_found" => Some(Self::EpisodeNotFound),
            "episode_lookup_failed" => Some(Self::EpisodeLookupFailed),
            "source_job_failed" => Some(Self::SourceJobFailed),
            "scene_subtitle_pending" => Some(Self::SceneSubtitlePending),
            "policy_mismatch" => Some(Self::PolicyMismatch),
            "io_failed" => Some(Self::IoFailed),
            "permission_denied" => Some(Self::PermissionDenied),
            "disk_full" => Some(Self::DiskFull),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportDecision {
    Imported,
    Rejected,
    Skipped,
    Conflict,
    Unmatched,
    Failed,
}

impl ImportDecision {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Imported => "imported",
            Self::Rejected => "rejected",
            Self::Skipped => "skipped",
            Self::Conflict => "conflict",
            Self::Unmatched => "unmatched",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportSkipReason {
    AlreadyImported,
    DuplicateFile,
    PostDownloadRuleBlocked,
    PolicyMismatch,
    UnresolvedIdentity,
    UnparseableEpisode,
    NoVideoFiles,
    /// No video, and the only payload is executables (helpers aside): the
    /// grab delivered a program, not media.
    UnwantedExecutables,
    DownloadInProgress,
    /// The source changed after its validation snapshot; retry with a fresh proof.
    SourceChanged,
    /// The source snapshot is temporarily unavailable.
    SourceUnavailable,
    /// Imported video still awaits scene subtitle delivery or source-hold release.
    SceneSubtitlePending,
    DiskFull,
    PermissionDenied,
    PasswordRequired,
    ArchiveExtractionPluginRequired,
    ArchiveExtractionTimedOut,
    /// Every allowed extraction attempt failed; the operator retries.
    ArchiveExtractionBlocked,
    /// The title's folder cannot take the import until the operator resolves
    /// it (another title owns it, or it is not a valid title folder).
    TitleFolderConflict,
}

impl ImportSkipReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AlreadyImported => "already_imported",
            Self::DuplicateFile => "duplicate_file",
            Self::PostDownloadRuleBlocked => "post_download_rule_blocked",
            Self::PolicyMismatch => "policy_mismatch",
            Self::UnresolvedIdentity => "unresolved_identity",
            Self::UnparseableEpisode => "unparseable_episode",
            Self::NoVideoFiles => "no_video_files",
            Self::UnwantedExecutables => "unwanted_executables",
            Self::DownloadInProgress => "download_in_progress",
            Self::SourceChanged => "source_changed",
            Self::SourceUnavailable => "source_unavailable",
            Self::SceneSubtitlePending => "scene_subtitle_pending",
            Self::DiskFull => "disk_full",
            Self::PermissionDenied => "permission_denied",
            Self::PasswordRequired => "password_required",
            Self::ArchiveExtractionPluginRequired => "archive_extraction_plugin_required",
            Self::ArchiveExtractionTimedOut => "archive_extraction_timed_out",
            Self::ArchiveExtractionBlocked => "archive_extraction_blocked",
            Self::TitleFolderConflict => "title_folder_conflict",
        }
    }
}

/// Why the source of an import could not be read: the narrower condition
/// beside the reason the import itself failed with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImportSourceFault {
    /// Nothing is at the source path.
    Missing,
    /// The disk, or the server for the share's account, denied access.
    AccessDenied,
    /// The source is on a network share that is not connected.
    ShareNotConnected,
    /// The server that holds the share cannot be reached.
    HostUnreachable,
    /// The server that holds the share refused the connection.
    ConnectionRefused,
    /// The disk or the server did not answer in time.
    TimedOut,
    /// The connection to the server was lost during the read.
    ConnectionLost,
    /// The server refused the share's account.
    SignInRefused,
    /// The server has no share of that name.
    ShareNotFound,
    /// The client wrote the download into a folder other downloads use and
    /// cannot say which files there are this one's.
    FolderShared,
    /// The client has not said yet which files are the download's.
    FilesNotReported,
    /// The source could not be read, for a cause with no code of its own.
    Unreadable,
}

impl ImportSourceFault {
    /// Every fault, for the tests that keep the codes distinct and worded.
    pub const ALL: [Self; 12] = [
        Self::Missing,
        Self::AccessDenied,
        Self::ShareNotConnected,
        Self::HostUnreachable,
        Self::ConnectionRefused,
        Self::TimedOut,
        Self::ConnectionLost,
        Self::SignInRefused,
        Self::ShareNotFound,
        Self::FolderShared,
        Self::FilesNotReported,
        Self::Unreadable,
    ];

    /// The stable code: what is stored, and what a client reads.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Missing => "IMPORT_SOURCE_MISSING",
            Self::AccessDenied => "IMPORT_SOURCE_ACCESS_DENIED",
            Self::ShareNotConnected => "IMPORT_SOURCE_SHARE_NOT_CONNECTED",
            Self::HostUnreachable => "IMPORT_SOURCE_HOST_UNREACHABLE",
            Self::ConnectionRefused => "IMPORT_SOURCE_CONNECTION_REFUSED",
            Self::TimedOut => "IMPORT_SOURCE_TIMED_OUT",
            Self::ConnectionLost => "IMPORT_SOURCE_CONNECTION_LOST",
            Self::SignInRefused => "IMPORT_SOURCE_SIGN_IN_REFUSED",
            Self::ShareNotFound => "IMPORT_SOURCE_SHARE_NOT_FOUND",
            Self::FolderShared => "IMPORT_SOURCE_FOLDER_SHARED",
            Self::FilesNotReported => "IMPORT_SOURCE_FILES_NOT_REPORTED",
            Self::Unreadable => "IMPORT_SOURCE_UNREADABLE",
        }
    }

    /// The fault `code` names; `None` for a code this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fault| fault.code() == code)
    }

    /// Whether only the operator can clear the fault, so the import stops and
    /// waits for them. Any other fault can clear by itself and is retried.
    pub const fn needs_operator(self) -> bool {
        match self {
            Self::AccessDenied | Self::SignInRefused | Self::ShareNotFound | Self::FolderShared => {
                true
            }
            Self::Missing
            | Self::ShareNotConnected
            | Self::HostUnreachable
            | Self::ConnectionRefused
            | Self::TimedOut
            | Self::ConnectionLost
            | Self::FilesNotReported
            | Self::Unreadable => false,
        }
    }
}

/// An optional [`ImportSourceFault`] as its code. A stored code this build
/// does not know reads as none, so the record around it still reads.
pub mod import_source_fault_code {
    use super::ImportSourceFault;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        fault: &Option<ImportSourceFault>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match fault {
            Some(fault) => serializer.serialize_some(fault.code()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<ImportSourceFault>, D::Error> {
        Ok(Option::<String>::deserialize(deserializer)?
            .and_then(|code| ImportSourceFault::parse(&code)))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportMode {
    HardlinkOrCopy,
    Move,
}

impl ImportMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HardlinkOrCopy => "hardlink_or_copy",
            Self::Move => "move",
        }
    }

    pub fn from_setting(value: &str) -> Result<Self, String> {
        match value.trim() {
            "hardlink_or_copy" => Ok(Self::HardlinkOrCopy),
            "move" => Ok(Self::Move),
            other => Err(format!("unsupported import mode: {other}")),
        }
    }
}

/// What deleting a library file does to the monitoring of what it belonged to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AfterFileDelete {
    /// Stop monitoring an episode or film once its files are gone.
    #[default]
    StopMonitoring,
    /// Leave monitoring as it is.
    KeepMonitoring,
}

impl AfterFileDelete {
    /// The value stored for the setting.
    pub fn as_stored(self) -> &'static str {
        match self {
            Self::StopMonitoring => "stop_monitoring",
            Self::KeepMonitoring => "keep_monitoring",
        }
    }

    /// The choice a stored value names; `None` for one this version does not
    /// know.
    pub fn from_stored(value: &str) -> Option<Self> {
        match value {
            "stop_monitoring" => Some(Self::StopMonitoring),
            "keep_monitoring" => Some(Self::KeepMonitoring),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportStrategy {
    HardLink,
    Copy,
    Symlink,
    Move,
}

impl ImportStrategy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HardLink => "hardlink",
            Self::Copy => "copy",
            Self::Symlink => "symlink",
            Self::Move => "move",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub import_id: String,
    pub decision: ImportDecision,
    pub skip_reason: Option<ImportSkipReason>,
    pub title_id: Option<String>,
    pub source_system: Option<String>,
    pub source_ref: Option<String>,
    pub source_title: Option<String>,
    pub source_path: String,
    pub dest_path: Option<String>,
    pub quality: Option<String>,
    pub episode_ids: Vec<String>,
    pub file_size_bytes: Option<i64>,
    pub link_type: Option<ImportStrategy>,
    pub error_message: Option<String>,
    /// The stable reason code of the failure `error_message` words, when the
    /// failure names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    /// For a file held because it is shorter than its container declares,
    /// the structure behind the hold, its declared end and the file's
    /// length; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_extent: Option<scryer_media_types::DeclaredExtent>,
    /// Why the source could not be read, when that is what stopped the
    /// import; `None` otherwise.
    #[serde(
        default,
        with = "import_source_fault_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_fault: Option<ImportSourceFault>,
    /// The attempt stopped where only the operator can settle what is on
    /// disk: the download must stay blocked, and is never taken as imported
    /// whatever the attempt recorded before it stopped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub needs_reconciliation: bool,
    /// For an import whose disc copy ended without placing its title, how
    /// the copy's job ended; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disc_copy_end: Option<DiscCopyEnd>,
    /// The attempt placed and cataloged its files, and then the removal of
    /// their sources could not finish. It is never taken as imported: until
    /// a later pass settles whether the download's file is the library file,
    /// the download may not be removed with its data. It waits as a retry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub source_cleanup_failed: bool,
    #[serde(default)]
    pub release_burned: bool,
    /// Nothing was imported because every file lost a fair comparison with
    /// the library: a refusal that settles the download rather than one an
    /// operator has to resolve. Set apart from `release_burned`, which also
    /// holds the release to blame.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub release_refused: bool,
    pub started_at: DateTime<Utc>,
    pub completed_at: DateTime<Utc>,
    /// The import replaced an existing media file. Only the canonical movie
    /// import sets this; series and series-movie results leave it `false`
    /// even when the batch upgraded something. In-process only: never
    /// persisted with the result, so stored result JSON is unchanged.
    #[serde(skip)]
    pub upgrade: bool,
    /// For an upgrade that landed at a different path, the replaced file's
    /// path; `None` for an in-place upgrade or a first import. In-process only.
    #[serde(skip)]
    pub upgrade_previous_path: Option<String>,
}

/// How the disc job that copied an import's title ended, when it ended
/// without placing it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscCopyEnd {
    /// The job.
    pub job_id: String,
    /// How it ended.
    pub state: DiscCopyEndState,
    /// The job's own reason code; `None` for a cancel, which has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
}

/// How a disc copy's job ended, stored as the job store names the state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum DiscCopyEndState {
    /// The job failed.
    Failed,
    /// The job was refused.
    Refused,
    /// The job was cancelled.
    Cancelled,
    /// A stored state this version does not name, kept as it was written.
    Other(String),
}

impl DiscCopyEndState {
    /// The stored spelling.
    pub fn code(&self) -> &str {
        match self {
            Self::Failed => "failed",
            Self::Refused => "refused",
            Self::Cancelled => "cancelled",
            Self::Other(code) => code,
        }
    }
}

impl From<String> for DiscCopyEndState {
    fn from(code: String) -> Self {
        match code.as_str() {
            "failed" => Self::Failed,
            "refused" => Self::Refused,
            "cancelled" => Self::Cancelled,
            _ => Self::Other(code),
        }
    }
}

impl From<DiscCopyEndState> for String {
    fn from(state: DiscCopyEndState) -> Self {
        match state {
            DiscCopyEndState::Other(code) => code,
            named => named.code().to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportRecord {
    pub id: String,
    pub source_client_id: Option<String>,
    pub source_system: String,
    pub source_ref: String,
    pub import_type: ImportType,
    pub status: ImportStatus,
    pub payload_json: String,
    pub result_json: Option<String>,
    pub download_id: Option<String>,
    pub import_transfer_phase: Option<ImportTransferPhase>,
    pub import_transfer_bytes: Option<i64>,
    pub import_transfer_total_bytes: Option<i64>,
    pub import_transfer_started_at: Option<String>,
    pub import_transfer_updated_at: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportDestinationDisposition {
    #[default]
    Created,
    AlreadyPresent,
}

/// Where the import left its source.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportSourceDisposition {
    /// The source is still at its path; a move import removes it later through
    /// its cleanup guard.
    #[default]
    Retained,
    /// The source itself was renamed into place: archive extraction output, or
    /// a file the import did not have to keep on a volume that takes no hard
    /// link. Nothing is left at its path and there is nothing to clean up.
    RenamedIntoPlace,
    /// The destination is the source's own entry: the download's file is the
    /// library file. Nothing was placed and nothing is removed, and the
    /// download client may remove its entry only, never its data.
    IsLibraryFile,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportFileResult {
    pub strategy: ImportStrategy,
    pub source_path: std::path::PathBuf,
    pub dest_path: std::path::PathBuf,
    pub size_bytes: u64,
    #[serde(default)]
    pub destination_disposition: ImportDestinationDisposition,
    #[serde(default)]
    pub source_disposition: ImportSourceDisposition,
    pub source_cleanup: Option<ImportSourceCleanupGuard>,
    /// What proving the destination concluded, for the placements that copied
    /// bytes (FR-045). `None` for a rename, hardlink, or symlink placement:
    /// nothing was copied, so there is nothing to verify and no hash to
    /// persist.
    #[serde(default)]
    pub verification: Option<ImportVerification>,
    /// The destination was already there with the source's content, and the
    /// cheap reads could not tell whether it is the source's own entry. An
    /// import that keeps its source leaves the question open rather than set
    /// the download's file aside to answer it, so a seeding download is never
    /// renamed; a cleanup about to remove the download's data settles it
    /// first. `false` on every other result and on results stored before.
    #[serde(default)]
    pub library_file_unsettled: bool,
    /// Why a hard link was tried and the file was copied instead. `None` when
    /// no hard link was tried or the file was not copied.
    #[serde(default)]
    pub link_fallback: Option<ImportLinkFallback>,
}

impl ImportFileResult {
    /// How this import put the file at its library path.
    pub fn placement(&self) -> ImportPlacement {
        if self.destination_disposition == ImportDestinationDisposition::AlreadyPresent {
            return ImportPlacement::AlreadyPresent;
        }
        if self.source_disposition == ImportSourceDisposition::RenamedIntoPlace {
            return ImportPlacement::Renamed;
        }
        match self.strategy {
            ImportStrategy::HardLink => ImportPlacement::HardLink,
            ImportStrategy::Copy => match self.verification.as_ref().map(|proof| proof.copied_by) {
                Some(CopiedBy::Server) => ImportPlacement::ServerCopy,
                Some(CopiedBy::Scryer) | None => ImportPlacement::Copy,
            },
            ImportStrategy::Symlink => ImportPlacement::Symlink,
            ImportStrategy::Move => ImportPlacement::Renamed,
        }
    }

    /// The placement record for this file, at the library path `path`.
    pub fn file_placement(&self, path: String) -> ImportFilePlacement {
        let placement = self.placement();
        ImportFilePlacement {
            path,
            placement,
            link_fallback: placement
                .is_copy()
                .then(|| self.link_fallback.clone())
                .flatten(),
        }
    }
}

/// How an import put a file at its library path. Stored as a stable code.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportPlacement {
    /// A hard link to the download's file: both names are one file.
    HardLink,
    /// A copy of the download's file, proven before the import went on.
    Copy,
    /// A copy of the download's file that the file server made on its own
    /// storage, proven before the import went on.
    ServerCopy,
    /// A symbolic link, made because the download's file is itself one.
    Symlink,
    /// The download's file was renamed into place, so nothing is left at its
    /// old path.
    Renamed,
    /// The library already held the file; nothing was placed.
    AlreadyPresent,
}

impl ImportPlacement {
    /// Whether the library holds a second file with the download's content.
    pub fn is_copy(self) -> bool {
        match self {
            Self::Copy | Self::ServerCopy => true,
            Self::HardLink | Self::Symlink | Self::Renamed | Self::AlreadyPresent => false,
        }
    }
}

/// Why a copy was made where a hard link was tried.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportLinkFallbackCause {
    /// The hard link call failed with an error that does not say the
    /// destination cannot hold a link.
    Failed,
    /// The destination cannot hold a hard link to the source: another volume,
    /// or a filesystem without links or room for another.
    NotPossible,
    /// A link was made but could not be proven to be the source, or this
    /// volume already showed it cannot prove one, so it was not used.
    Unverifiable,
}

/// A hard link that was tried and not used, so the file was copied.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportLinkFallback {
    pub cause: ImportLinkFallbackCause,
    /// The disk service's stable reason code for the refusal.
    pub reason: String,
    /// The platform's own error number, when the system gave one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os_error_code: Option<i32>,
}

/// How one imported file was placed, recorded with the import.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportFilePlacement {
    /// The library path the file was placed at.
    pub path: String,
    pub placement: ImportPlacement,
    /// Set when the file was copied after a hard link was tried.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_fallback: Option<ImportLinkFallback>,
}

// ── Content verification value types (FR-040–047) ───────────────────────────
//
// These live in the domain rather than beside the copy machinery because three
// layers need to name the same values: the application resolves the depth
// preference and persists the hashes, the workflow importer performs the copy —
// in a separate worker process, so the values must serialize — and the location
// operation runner records them per file. Behavior stays where it belongs; only
// the vocabulary is shared.

/// How thoroughly a copied file is proven before its source may be touched.
///
/// FR-042: **full** reads the destination back and compares it against the CRC
/// streamed during the copy; **quick** (default) uses the sampled head+tail proof
/// plus size and is the universal floor — full falls back to it, and verification
/// never drops below it.
///
/// The default is the import-copy preference an operator gets until they opt up
/// to full. Location operations never read it: they always plan full.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum VerificationDepth {
    /// Full destination read-back compared against the streamed CRC.
    Full,
    /// Sampled head+tail content proof plus size.
    #[default]
    Quick,
}

impl VerificationDepth {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Quick => "quick",
        }
    }

    /// Parse a persisted setting value. Unknown values are an error rather than a
    /// silent match so a corrupt setting is reported instead of quietly read as
    /// some depth.
    pub fn from_setting(value: &str) -> Result<Self, String> {
        match value.trim() {
            "full" => Ok(Self::Full),
            "quick" => Ok(Self::Quick),
            other => Err(format!("unsupported verification depth: {other}")),
        }
    }
}

/// The depth actually applied to one file, including the fallback case.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub struct AppliedVerificationDepth {
    /// The depth the operation was configured to apply.
    pub requested: VerificationDepth,
    /// The depth actually achieved for this file.
    pub applied: VerificationDepth,
    /// True when `requested` was `Full` but only the quick floor could run
    /// (FR-042 fallback); recorded so the reduced guarantee is auditable.
    pub fell_back: bool,
}

impl AppliedVerificationDepth {
    /// The depth was applied exactly as requested.
    pub fn exact(depth: VerificationDepth) -> Self {
        Self {
            requested: depth,
            applied: depth,
            fell_back: false,
        }
    }

    /// Whether the destination itself was read back whole: only then is the
    /// streamed full hash a hash of the destination's bytes.
    pub fn read_back_whole(&self) -> bool {
        self.applied == VerificationDepth::Full && !self.fell_back
    }

    /// Full verification was requested but only the quick floor could run.
    pub fn quick_fallback() -> Self {
        Self {
            requested: VerificationDepth::Full,
            applied: VerificationDepth::Quick,
            fell_back: true,
        }
    }

    /// The FR-043 stamp: "verified (full)" / "verified (quick, fallback)".
    pub fn label(&self) -> String {
        if self.fell_back {
            format!("{} (fallback)", self.applied.as_str())
        } else {
            self.applied.as_str().to_string()
        }
    }
}

/// Outcome of verifying one destination file.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum FileVerificationOutcome {
    /// Destination content matched at the applied depth; source removal is
    /// unblocked for this file (FR-044).
    Verified,
    /// Destination content did not match; the source is never touched.
    Mismatch,
    /// Verification could not run at all (unreadable destination, vanished
    /// mount); treated as a failure, never as a pass.
    Unavailable,
}

impl FileVerificationOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Mismatch => "mismatch",
            Self::Unavailable => "unavailable",
        }
    }

    /// Parse a persisted value. An unreadable outcome is never treated as a
    /// pass (FR-044).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "verified" => Some(Self::Verified),
            "mismatch" => Some(Self::Mismatch),
            "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }

    /// Only a verified file may have its source recycled or removed (FR-044).
    pub fn permits_source_removal(&self) -> bool {
        matches!(self, Self::Verified)
    }
}

/// CRC algorithm identifier persisted alongside a stored CRC so a future default
/// change cannot be mistaken for a corruption (FR-041 "algorithm-tagged").
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum MoveCrcAlgorithm {
    /// CRC-64/NVME — the default; see `scryer_application::location::verify`.
    #[default]
    Crc64Nvme,
}

impl MoveCrcAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Crc64Nvme => "crc64_nvme",
        }
    }

    pub fn from_setting(value: &str) -> Result<Self, String> {
        match value.trim() {
            "crc64_nvme" => Ok(Self::Crc64Nvme),
            other => Err(format!("unsupported move CRC algorithm: {other}")),
        }
    }
}

/// Hashes produced by one streaming copy pass (D2): read once at the source,
/// both values persisted with the destination media file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StreamedContentHashes {
    /// Bytes streamed through the hashers.
    pub size_bytes: u64,
    /// Algorithm tag for `move_crc`.
    pub crc_algorithm: MoveCrcAlgorithm,
    /// Streaming CRC over the copied bytes; the move-corruption check.
    pub move_crc: u64,
    /// Full-file BLAKE3 (hex); the dedup identity (D4, FR-073).
    pub full_blake3: String,
}

/// What an import's copy proved about its destination (FR-045).
///
/// The import equivalent of a location operation's per-file verification
/// record, minus the operation identifiers an import does not have. It crosses
/// the import worker's process boundary, so everything in it serializes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportVerification {
    /// Hashes of the whole file, taken from the source's bytes. `None` when a
    /// file server made the copy and the quick check proved it by both
    /// files' sizes and samples: nothing read the file end to end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hashes: Option<StreamedContentHashes>,
    /// Who carried the bytes. Absent on results stored before file servers
    /// were asked to, which Scryer always copied itself.
    #[serde(default)]
    pub copied_by: CopiedBy,
    /// Requested vs applied depth, and whether the quick floor was a fallback.
    pub depth: AppliedVerificationDepth,
    pub outcome: FileVerificationOutcome,
    /// Why the outcome is not a plain pass, or why the depth fell back.
    pub detail: Option<String>,
    /// The stored mark of the destination as it read once the copy landed:
    /// the size and times the copy's hashes describe. Absent when the
    /// destination did not read as a regular file of the copied length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_mark: Option<String>,
}

/// Who carried a copy's bytes from one file to the other.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CopiedBy {
    /// Scryer read the source and wrote the destination.
    #[default]
    Scryer,
    /// The file server that holds both files copied one to the other.
    Server,
}

impl ImportVerification {
    /// The FR-044 gate. An import that copied bytes it could not prove must not
    /// reach source cleanup.
    pub fn permits_source_removal(&self) -> bool {
        self.outcome.permits_source_removal()
    }

    /// The FR-043 stamp: `verified (full)`, `verified (quick)`, or
    /// `verified (quick (fallback))`.
    pub fn stamp(&self) -> String {
        format!("{} ({})", self.outcome.as_str(), self.depth.label())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportSourceCleanupGuard {
    pub source_path: std::path::PathBuf,
    pub dest_path: std::path::PathBuf,
    pub size_bytes: u64,
    pub source_identity: ImportSourceIdentity,
    /// Samples of both files that guards written by earlier builds carry.
    /// They are read so such a guard still loads, and never used as proof:
    /// cleanup compares the two files as they are then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_proof: Option<ImportContentProof>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dest_proof: Option<ImportContentProof>,
    /// The operator's verification depth for the import, at which cleanup
    /// compares the source with the destination. Absent from guards written
    /// by earlier builds, which are compared at quick depth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<VerificationDepth>,
    /// The stored mark of a destination that was already there and was
    /// adopted rather than placed, read with links not followed. Its source
    /// is removed only once the filesystem shows the two are separate
    /// entries. Absent when this import placed the destination itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adopted_destination_mark: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportSourceSnapshot {
    pub identity: ImportSourceIdentity,
    pub proof: ImportContentProof,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportContentProof {
    pub size_bytes: u64,
    pub sample_bytes: u64,
    pub sample_blake3: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportSourceIdentity {
    pub file: ImportFileIdentity,
    pub kind: ImportSourceIdentityKind,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportFileIdentity {
    pub len: u64,
    pub modified: Option<std::time::SystemTime>,
    #[cfg(unix)]
    pub dev: u64,
    #[cfg(unix)]
    pub ino: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ImportSourceIdentityKind {
    Regular,
    Symlink {
        source_link_target: std::path::PathBuf,
        resolved_target: std::path::PathBuf,
    },
}

// ── Title history ────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TitleHistoryEventType {
    Requested,
    Grabbed,
    DownloadFailed,
    Blocklisted,
    DownloadCompleted,
    Scanned,
    Imported,
    ImportFailed,
    ImportSkipped,
    /// A post-download rule refused the import. A decision the operator's
    /// rules made, kept apart from failures and plain skips.
    ImportRejectedByRule,
    FileUpgraded,
    FileRecycled,
    FileDeleted,
    /// A recycled media file was put back into the library from the recycle bin.
    FileRestored,
    FileRenamed,
    TitleMoved,
    DownloadIgnored,
    DownloadMissing,
    Rematched,
    /// A torrent was imported and its client entry is being retained while it
    /// seeds. Opens the seeding-retention window; recorded once per torrent.
    SeedingStarted,
    /// The seeding obligation was discharged and the gate acted on the client
    /// entry. Closes the window opened by `SeedingStarted`.
    SeedingCompleted,
    /// A subtitle was downloaded for one of the title's files, by the
    /// automatic search or by hand.
    SubtitleDownloaded,
    /// An automatic subtitle download failed.
    SubtitleFailed,
    /// A subtitle file was deleted.
    SubtitleDeleted,
    /// A downloaded subtitle was deleted and its provider file blocklisted.
    SubtitleBlocklisted,
    /// A library file was marked bad, by an operator or an approved report.
    MarkedBad,
}

impl TitleHistoryEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Grabbed => "grabbed",
            Self::DownloadFailed => "download_failed",
            Self::Blocklisted => "blocklisted",
            Self::DownloadCompleted => "download_completed",
            Self::Scanned => "scanned",
            Self::Imported => "imported",
            Self::ImportFailed => "import_failed",
            Self::ImportSkipped => "import_skipped",
            Self::ImportRejectedByRule => "import_rejected_by_rule",
            Self::FileUpgraded => "file_upgraded",
            Self::FileRecycled => "file_recycled",
            Self::FileDeleted => "file_deleted",
            Self::FileRestored => "file_restored",
            Self::FileRenamed => "file_renamed",
            Self::TitleMoved => "title_moved",
            Self::DownloadIgnored => "download_ignored",
            Self::DownloadMissing => "download_missing",
            Self::Rematched => "rematched",
            Self::SeedingStarted => "seeding_started",
            Self::SeedingCompleted => "seeding_completed",
            Self::SubtitleDownloaded => "subtitle_downloaded",
            Self::SubtitleFailed => "subtitle_failed",
            Self::SubtitleDeleted => "subtitle_deleted",
            Self::SubtitleBlocklisted => "subtitle_blocklisted",
            Self::MarkedBad => "marked_bad",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "requested" => Some(Self::Requested),
            "grabbed" => Some(Self::Grabbed),
            "download_failed" => Some(Self::DownloadFailed),
            "blocklisted" => Some(Self::Blocklisted),
            "download_completed" => Some(Self::DownloadCompleted),
            "scanned" => Some(Self::Scanned),
            "imported" => Some(Self::Imported),
            "import_failed" => Some(Self::ImportFailed),
            "import_skipped" => Some(Self::ImportSkipped),
            "import_rejected_by_rule" => Some(Self::ImportRejectedByRule),
            "file_upgraded" => Some(Self::FileUpgraded),
            "file_recycled" => Some(Self::FileRecycled),
            "file_deleted" => Some(Self::FileDeleted),
            "file_restored" => Some(Self::FileRestored),
            "file_renamed" => Some(Self::FileRenamed),
            "title_moved" => Some(Self::TitleMoved),
            "download_ignored" => Some(Self::DownloadIgnored),
            "download_missing" => Some(Self::DownloadMissing),
            "rematched" => Some(Self::Rematched),
            "seeding_started" => Some(Self::SeedingStarted),
            "seeding_completed" => Some(Self::SeedingCompleted),
            "subtitle_downloaded" => Some(Self::SubtitleDownloaded),
            "subtitle_failed" => Some(Self::SubtitleFailed),
            "subtitle_deleted" => Some(Self::SubtitleDeleted),
            "subtitle_blocklisted" => Some(Self::SubtitleBlocklisted),
            "marked_bad" => Some(Self::MarkedBad),
            _ => None,
        }
    }

    pub const ALL: &[Self] = &[
        Self::Requested,
        Self::Grabbed,
        Self::DownloadFailed,
        Self::Blocklisted,
        Self::DownloadCompleted,
        Self::Scanned,
        Self::Imported,
        Self::ImportFailed,
        Self::ImportSkipped,
        Self::ImportRejectedByRule,
        Self::FileUpgraded,
        Self::FileRecycled,
        Self::FileDeleted,
        Self::FileRestored,
        Self::FileRenamed,
        Self::TitleMoved,
        Self::DownloadIgnored,
        Self::DownloadMissing,
        Self::Rematched,
        Self::SeedingStarted,
        Self::SeedingCompleted,
        Self::SubtitleDownloaded,
        Self::SubtitleFailed,
        Self::SubtitleDeleted,
        Self::SubtitleBlocklisted,
        Self::MarkedBad,
    ];
}

impl std::fmt::Display for TitleHistoryEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryEventType {
    Grabbed,
    Completed,
    Deleted,
}

impl HistoryEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Grabbed => "grabbed",
            Self::Completed => "completed",
            Self::Deleted => "deleted",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "grabbed" => Some(Self::Grabbed),
            "completed" => Some(Self::Completed),
            "deleted" => Some(Self::Deleted),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TitleHistoryRecord {
    pub id: String,
    /// Catalog title the event belongs to. `None` for an event that has no
    /// catalog title behind it at all — an unlinked grab (FR-026) is recorded
    /// against the release and the indexer, not against a title.
    #[serde(default)]
    pub title_id: Option<String>,
    #[serde(default)]
    pub title_name: Option<String>,
    /// Poster of the title, resolved during projection hydration like
    /// `library_id`. `None` when the title row is gone or has no poster.
    #[serde(default)]
    pub poster_url: Option<String>,
    /// Library owning the title, resolved during projection hydration. `None`
    /// when the title row is gone and the event cannot be attributed.
    #[serde(default)]
    pub library_id: Option<String>,
    #[serde(default)]
    pub facet: Option<MediaFacet>,
    pub episode_id: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    pub collection_id: Option<String>,
    pub event_type: TitleHistoryEventType,
    #[serde(default)]
    pub actor_kind: Option<DomainEventActorKind>,
    #[serde(default)]
    pub actor_user_id: Option<String>,
    #[serde(default)]
    pub actor_display_name: Option<String>,
    pub source_title: Option<String>,
    #[serde(default)]
    pub display_title: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub source_hint: Option<String>,
    pub quality: Option<String>,
    pub download_id: Option<String>,
    pub client_id: Option<String>,
    pub client_name: Option<String>,
    #[serde(default)]
    pub import_id: Option<String>,
    #[serde(default)]
    pub skip_reason: Option<String>,
    #[serde(default)]
    pub retry_requires_password: bool,
    pub failure_reason: Option<String>,
    /// Stable failure condition beside the explanation.
    #[serde(default)]
    pub failure_reason_code: Option<String>,
    /// Why a failed import could not read its source, when that is what
    /// failed.
    #[serde(
        default,
        with = "import_source_fault_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub import_source_fault: Option<ImportSourceFault>,
    pub blocklist_reason: Option<String>,
    #[serde(default)]
    pub source_path: Option<String>,
    #[serde(default)]
    pub dest_path: Option<String>,
    /// Bytes involved in the event: the imported total for `Imported` rows and
    /// the new file's size for `FileUpgraded` rows. `None` for other event
    /// types and for events persisted before the payload carried a size.
    #[serde(default)]
    pub size_bytes: Option<i64>,
    /// How each file of an `Imported` row was placed. Empty for other event
    /// types and for imports recorded before placements were.
    #[serde(default)]
    pub file_placements: Vec<ImportFilePlacement>,
    pub data_json: Option<String>,
    pub occurred_at: String,
    pub created_at: String,
}

/// One blocked release for one title.
///
/// A blocklist row blocks a *release*, not an episode and not a download. Its
/// identity is the infohash when the release has one -- content identity is the
/// same wherever the torrent came from -- and otherwise the indexer it failed
/// on plus its normalized name.
///
/// Retention: blocks are kept forever. History retention never prunes the
/// `blocklist` table; a row goes only when an operator removes it, when its
/// title is deleted, or when the indexer a release-only block names is
/// deleted.
#[derive(Clone, Debug)]
pub struct BlocklistEntry {
    pub id: String,
    pub title_id: String,
    /// The release name as the indexer presented it. Display only.
    pub release_name: String,
    /// `release_name` trimmed and ASCII-lowercased: the matcher and the key.
    pub normalized_release_name: String,
    /// The indexer this release failed on; empty blocks it on every indexer.
    ///
    /// Empty is not only a pre-migration shim: a manual replacement blocklists
    /// a name read off a file on disk, where the only recorded provenance is
    /// the indexer's display name rather than a stable id.
    pub indexer_id: String,
    /// Set for a torrent whose infohash was known, which keys the block
    /// independently of the indexer that served it.
    pub info_hash: Option<String>,
    pub reason: Option<String>,
    pub created_at: String,
    /// Set when the entry marks a file bad: the sampled content identity of
    /// that file. A content-only entry has an empty release name.
    pub content: Option<BlocklistContentIdentity>,
}

/// The sampled content identity a bad-file blocklist entry carries.
///
/// `(scheme, size_bytes, sample_bytes, sample_blake3)` is the import content
/// proof: the size plus a BLAKE3 digest of the first and last MiB. A match is
/// a sampled match, not proof of full-byte equality.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlocklistContentIdentity {
    pub scheme: String,
    pub size_bytes: u64,
    pub sample_bytes: u64,
    pub sample_blake3: String,
}

/// Why a reporter says a file is bad.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaIssueReason {
    /// The file does not play, or plays with visible or audible damage.
    Corrupted,
    /// The file holds a different movie or episode.
    WrongContent,
    /// The audio is not in the expected language.
    WrongLanguage,
    /// Audio and picture drift apart.
    AudioOutOfSync,
    /// The picture or sound is far worse than the quality suggests.
    PoorQuality,
    /// Anything else; the reporter explains in the details.
    Other,
}

impl MediaIssueReason {
    pub const ALL: [Self; 6] = [
        Self::Corrupted,
        Self::WrongContent,
        Self::WrongLanguage,
        Self::AudioOutOfSync,
        Self::PoorQuality,
        Self::Other,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Corrupted => "corrupted",
            Self::WrongContent => "wrong_content",
            Self::WrongLanguage => "wrong_language",
            Self::AudioOutOfSync => "audio_out_of_sync",
            Self::PoorQuality => "poor_quality",
            Self::Other => "other",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|reason| reason.as_str() == value)
    }

    /// Whether the report condemns the content wherever it appears in the
    /// title: every file holding it is marked and the import gate refuses
    /// it. A wrong-content file may be right for another episode, so that
    /// report marks only its file and blocks only its release.
    pub const fn applies_title_wide(self) -> bool {
        !matches!(self, Self::WrongContent)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaIssueRemediation {
    MarkBad,
    RecycleAndSearch,
}

impl MediaIssueRemediation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MarkBad => "mark_bad",
            Self::RecycleAndSearch => "recycle_and_search",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "mark_bad" => Some(Self::MarkBad),
            "recycle_and_search" => Some(Self::RecycleAndSearch),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaIssueStatus {
    Pending,
    Approved,
    Rejected,
    Canceled,
}

impl MediaIssueStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Canceled => "canceled",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }
}

/// What has happened to an approved report's file.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaIssueExecutionStatus {
    None,
    /// The file is marked bad.
    Blocked,
    Recycling,
    RecycleFailed,
    NoEligibleRelease,
    DownloadQueued,
    /// A file not marked bad was imported for the report's media after the
    /// report last changed. Derived when reports are read; never stored.
    ReplacementImported,
    Searching,
}

impl MediaIssueExecutionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Blocked => "blocked",
            Self::Recycling => "recycling",
            Self::RecycleFailed => "recycle_failed",
            Self::NoEligibleRelease => "no_eligible_release",
            Self::DownloadQueued => "download_queued",
            Self::ReplacementImported => "replacement_imported",
            Self::Searching => "searching",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::None,
            Self::Blocked,
            Self::Recycling,
            Self::RecycleFailed,
            Self::NoEligibleRelease,
            Self::DownloadQueued,
            Self::ReplacementImported,
            Self::Searching,
        ]
        .into_iter()
        .find(|status| status.as_str() == value)
    }
}

/// A report that a library file is bad.
///
/// Retention: reports are kept forever as audit records. Nothing prunes the
/// `media_issues` table, and history retention does not apply to it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaIssue {
    pub id: String,
    pub library_id: String,
    pub title_id: String,
    pub media_file_id: String,
    pub file_path_snapshot: String,
    pub file_version: String,
    /// The reported file's sampled content identity.
    pub content: BlocklistContentIdentity,
    pub reporter_user_id: String,
    pub reason: MediaIssueReason,
    pub details: Option<String>,
    pub remediation: MediaIssueRemediation,
    /// The remediation review or a rule authorized. Marking a file bad never
    /// authorizes recycling it.
    pub authorized_remediation: Option<MediaIssueRemediation>,
    pub status: MediaIssueStatus,
    pub affected_episode_ids: Vec<String>,
    pub affected_series_movie_link_ids: Vec<String>,
    /// The rule decision trace, in `request_rule_decisions`.
    pub rule_decision_id: Option<String>,
    /// The blocklist entry that marks the file bad, while it exists.
    pub blocklist_id: Option<String>,
    pub reviewed_by_user_id: Option<String>,
    pub reviewed_at: Option<String>,
    pub execution_status: MediaIssueExecutionStatus,
    pub execution_error_code: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

// ── Titles ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewTitle {
    pub name: String,
    pub facet: MediaFacet,
    pub monitored: bool,
    /// Operator labels. Settings go in [`Self::options`].
    pub tags: Vec<String>,
    /// The new title's own settings.
    #[serde(default)]
    pub options: TitleOptions,
    pub external_ids: Vec<ExternalId>,
    #[serde(default)]
    pub root_folder_id: Option<String>,
    #[serde(default)]
    pub min_availability: Option<String>,
    #[serde(default)]
    pub poster_url: Option<String>,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub overview: Option<String>,
    #[serde(default)]
    pub sort_title: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub runtime_minutes: Option<i32>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub content_status: Option<String>,
}

impl NewTitle {
    /// Take the labels and settings a stored tag bag holds. Anime facts and
    /// unknown reserved entries are dropped.
    pub fn assign_from_tag_bag(&mut self, bag: &[String]) {
        let parsed = parse_title_tag_bag(bag, TitleTagBagSource::Stored);
        self.tags = parsed.labels;
        self.options = parsed.options;
    }

    pub fn with_defaults(name: impl Into<String>, facet: MediaFacet) -> Self {
        Self {
            name: name.into(),
            facet,
            monitored: true,
            tags: vec![],
            options: TitleOptions::default(),
            external_ids: vec![],
            root_folder_id: None,
            min_availability: None,
            poster_url: None,
            year: None,
            overview: None,
            sort_title: None,
            slug: None,
            runtime_minutes: None,
            language: None,
            content_status: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEvent {
    pub id: String,
    pub event_type: EventType,
    pub actor_user_id: Option<String>,
    pub title_id: Option<String>,
    pub message: String,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    TitleAdded,
    TitleUpdated,
    PolicyEvaluated,
    ActionTriggered,
    ActionCompleted,
    FileUpgraded,
    Error,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
#[derive(strum::EnumIter)]
pub enum DomainEventType {
    ImportSpaceBlocked,
    ImportSpaceRestored,
    MediaRequestSubmitted,
    MediaRequestUpdated,
    MediaRequestReopened,
    MediaRequestApproved,
    MediaRequestRejected,
    MediaRequestCanceled,
    MediaIssueSubmitted,
    MediaIssueApproved,
    MediaIssueRejected,
    MediaIssueRecycleExecution,
    MediaIssueUnmarked,
    TitleAdded,
    TitleUpdated,
    TitleRematched,
    TitleMoved,
    TitleDeleted,
    ConfigurationChanged,
    DiscoverySearchCompleted,
    MetadataHydrationUpdated,
    ReleaseGrabbed,
    DownloadFailed,
    ReleaseBlocklisted,
    ImportCompleted,
    ImportRejected,
    MediaFileImported,
    MediaFileAnalyzed,
    MediaFileRenamed,
    MediaFileReassigned,
    MediaFileReleaseRecorded,
    FilmFileLinked,
    FilmFileLinkBroken,
    FilmFileLinkCleared,
    MediaFileDeleted,
    MediaFileRestored,
    MediaFileUpgraded,
    AcquisitionSearchCompleted,
    AcquisitionCandidateRejected,
    ImportRequested,
    ImportRecoveryCompleted,
    DownloadQueueItemCommandIssued,
    PostProcessingCompleted,
    SubtitleDownloaded,
    SubtitleSearchFailed,
    SubtitleDeleted,
    SubtitleBlocklisted,
    LibraryScanStarted,
    LibraryScanTitleDiscovered,
    LibraryScanDeltaRecorded,
    LibraryScanProgressed,
    LibraryScanCompleted,
    LibraryScanCanceled,
    LibraryScanFailed,
    JobRunStarted,
    JobRunCompleted,
    JobRunFailed,
    JobNextRunUpdated,
    DownloadQueueItemUpserted,
    DownloadQueueItemRemoved,
    DownloadIgnored,
    DownloadMissing,
    SeedingStarted,
    SeedingCompleted,
    ListTitleAdded,
    ListRequestSubmitted,
    ListTitleLeft,
    ListSyncFailed,
    ListUnfollowed,
    ListSyncFinished,
    ListSubscriptionChanged,
    LifecycleRuleNotified,
    LifecycleDeletionDatesChanged,
    TitleArtworkChanged,
}

impl DomainEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ImportSpaceBlocked => "import_space_blocked",
            Self::ImportSpaceRestored => "import_space_restored",
            Self::MediaRequestSubmitted => "media_request_submitted",
            Self::MediaRequestUpdated => "media_request_updated",
            Self::MediaRequestReopened => "media_request_reopened",
            Self::MediaRequestApproved => "media_request_approved",
            Self::MediaRequestRejected => "media_request_rejected",
            Self::MediaRequestCanceled => "media_request_canceled",
            Self::MediaIssueSubmitted => "media_issue_submitted",
            Self::MediaIssueApproved => "media_issue_approved",
            Self::MediaIssueRejected => "media_issue_rejected",
            Self::MediaIssueRecycleExecution => "media_issue_recycle_execution",
            Self::MediaIssueUnmarked => "media_issue_unmarked",
            Self::TitleAdded => "title_added",
            Self::TitleUpdated => "title_updated",
            Self::TitleRematched => "title_rematched",
            Self::TitleMoved => "title_moved",
            Self::TitleDeleted => "title_deleted",
            Self::ConfigurationChanged => "configuration_changed",
            Self::DiscoverySearchCompleted => "discovery_search_completed",
            Self::MetadataHydrationUpdated => "metadata_hydration_updated",
            Self::ReleaseGrabbed => "release_grabbed",
            Self::DownloadFailed => "download_failed",
            Self::ReleaseBlocklisted => "release_blocklisted",
            Self::ImportCompleted => "import_completed",
            Self::ImportRejected => "import_rejected",
            Self::MediaFileImported => "media_file_imported",
            Self::MediaFileAnalyzed => "media_file_analyzed",
            Self::MediaFileRenamed => "media_file_renamed",
            Self::MediaFileReassigned => "media_file_reassigned",
            Self::MediaFileReleaseRecorded => "media_file_release_recorded",
            Self::FilmFileLinked => "film_file_linked",
            Self::FilmFileLinkBroken => "film_file_link_broken",
            Self::FilmFileLinkCleared => "film_file_link_cleared",
            Self::MediaFileDeleted => "media_file_deleted",
            Self::MediaFileRestored => "media_file_restored",
            Self::MediaFileUpgraded => "media_file_upgraded",
            Self::AcquisitionSearchCompleted => "acquisition_search_completed",
            Self::AcquisitionCandidateRejected => "acquisition_candidate_rejected",
            Self::ImportRequested => "import_requested",
            Self::ImportRecoveryCompleted => "import_recovery_completed",
            Self::DownloadQueueItemCommandIssued => "download_queue_item_command_issued",
            Self::PostProcessingCompleted => "post_processing_completed",
            Self::SubtitleDownloaded => "subtitle_downloaded",
            Self::SubtitleSearchFailed => "subtitle_search_failed",
            Self::SubtitleDeleted => "subtitle_deleted",
            Self::SubtitleBlocklisted => "subtitle_blocklisted",
            Self::LibraryScanStarted => "library_scan_started",
            Self::LibraryScanTitleDiscovered => "library_scan_title_discovered",
            Self::LibraryScanDeltaRecorded => "library_scan_delta_recorded",
            Self::LibraryScanProgressed => "library_scan_progressed",
            Self::LibraryScanCompleted => "library_scan_completed",
            Self::LibraryScanCanceled => "library_scan_canceled",
            Self::LibraryScanFailed => "library_scan_failed",
            Self::JobRunStarted => "job_run_started",
            Self::JobRunCompleted => "job_run_completed",
            Self::JobRunFailed => "job_run_failed",
            Self::JobNextRunUpdated => "job_next_run_updated",
            Self::DownloadQueueItemUpserted => "download_queue_item_upserted",
            Self::DownloadQueueItemRemoved => "download_queue_item_removed",
            Self::DownloadIgnored => "download_ignored",
            Self::DownloadMissing => "download_missing",
            Self::SeedingStarted => "seeding_started",
            Self::SeedingCompleted => "seeding_completed",
            Self::ListTitleAdded => "list_title_added",
            Self::ListRequestSubmitted => "list_request_submitted",
            Self::ListTitleLeft => "list_title_left",
            Self::ListSyncFailed => "list_sync_failed",
            Self::ListUnfollowed => "list_unfollowed",
            Self::ListSyncFinished => "list_sync_finished",
            Self::ListSubscriptionChanged => "list_subscription_changed",
            Self::LifecycleRuleNotified => "lifecycle_rule_notified",
            Self::LifecycleDeletionDatesChanged => "lifecycle_deletion_dates_changed",
            Self::TitleArtworkChanged => "title_artwork_changed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "import_space_blocked" => Some(Self::ImportSpaceBlocked),
            "import_space_restored" => Some(Self::ImportSpaceRestored),
            "media_request_submitted" => Some(Self::MediaRequestSubmitted),
            "media_request_updated" => Some(Self::MediaRequestUpdated),
            "media_request_reopened" => Some(Self::MediaRequestReopened),
            "media_request_approved" => Some(Self::MediaRequestApproved),
            "media_request_rejected" => Some(Self::MediaRequestRejected),
            "media_request_canceled" => Some(Self::MediaRequestCanceled),
            "media_issue_submitted" => Some(Self::MediaIssueSubmitted),
            "media_issue_approved" => Some(Self::MediaIssueApproved),
            "media_issue_rejected" => Some(Self::MediaIssueRejected),
            "media_issue_recycle_execution" => Some(Self::MediaIssueRecycleExecution),
            "media_issue_unmarked" => Some(Self::MediaIssueUnmarked),
            "title_added" => Some(Self::TitleAdded),
            "title_updated" => Some(Self::TitleUpdated),
            "title_rematched" => Some(Self::TitleRematched),
            "title_moved" => Some(Self::TitleMoved),
            "title_deleted" => Some(Self::TitleDeleted),
            "configuration_changed" => Some(Self::ConfigurationChanged),
            "discovery_search_completed" => Some(Self::DiscoverySearchCompleted),
            "metadata_hydration_updated" => Some(Self::MetadataHydrationUpdated),
            "release_grabbed" => Some(Self::ReleaseGrabbed),
            "download_failed" => Some(Self::DownloadFailed),
            "release_blocklisted" => Some(Self::ReleaseBlocklisted),
            "import_completed" => Some(Self::ImportCompleted),
            "import_rejected" => Some(Self::ImportRejected),
            "media_file_imported" => Some(Self::MediaFileImported),
            "media_file_analyzed" => Some(Self::MediaFileAnalyzed),
            "media_file_renamed" => Some(Self::MediaFileRenamed),
            "media_file_reassigned" => Some(Self::MediaFileReassigned),
            "media_file_release_recorded" => Some(Self::MediaFileReleaseRecorded),
            "film_file_linked" => Some(Self::FilmFileLinked),
            "film_file_link_broken" => Some(Self::FilmFileLinkBroken),
            "film_file_link_cleared" => Some(Self::FilmFileLinkCleared),
            "media_file_deleted" => Some(Self::MediaFileDeleted),
            "media_file_restored" => Some(Self::MediaFileRestored),
            "media_file_upgraded" => Some(Self::MediaFileUpgraded),
            "acquisition_search_completed" => Some(Self::AcquisitionSearchCompleted),
            "acquisition_candidate_rejected" => Some(Self::AcquisitionCandidateRejected),
            "import_requested" => Some(Self::ImportRequested),
            "import_recovery_completed" => Some(Self::ImportRecoveryCompleted),
            "download_queue_item_command_issued" => Some(Self::DownloadQueueItemCommandIssued),
            "post_processing_completed" => Some(Self::PostProcessingCompleted),
            "subtitle_downloaded" => Some(Self::SubtitleDownloaded),
            "subtitle_search_failed" => Some(Self::SubtitleSearchFailed),
            "subtitle_deleted" => Some(Self::SubtitleDeleted),
            "subtitle_blocklisted" => Some(Self::SubtitleBlocklisted),
            "library_scan_started" => Some(Self::LibraryScanStarted),
            "library_scan_title_discovered" => Some(Self::LibraryScanTitleDiscovered),
            "library_scan_delta_recorded" => Some(Self::LibraryScanDeltaRecorded),
            "library_scan_progressed" => Some(Self::LibraryScanProgressed),
            "library_scan_completed" => Some(Self::LibraryScanCompleted),
            "library_scan_canceled" => Some(Self::LibraryScanCanceled),
            "library_scan_failed" => Some(Self::LibraryScanFailed),
            "job_run_started" => Some(Self::JobRunStarted),
            "job_run_completed" => Some(Self::JobRunCompleted),
            "job_run_failed" => Some(Self::JobRunFailed),
            "job_next_run_updated" => Some(Self::JobNextRunUpdated),
            "download_queue_item_upserted" => Some(Self::DownloadQueueItemUpserted),
            "download_queue_item_removed" => Some(Self::DownloadQueueItemRemoved),
            "download_ignored" => Some(Self::DownloadIgnored),
            "download_missing" => Some(Self::DownloadMissing),
            "seeding_started" => Some(Self::SeedingStarted),
            "seeding_completed" => Some(Self::SeedingCompleted),
            "list_title_added" => Some(Self::ListTitleAdded),
            "list_request_submitted" => Some(Self::ListRequestSubmitted),
            "list_title_left" => Some(Self::ListTitleLeft),
            "list_sync_failed" => Some(Self::ListSyncFailed),
            "list_unfollowed" => Some(Self::ListUnfollowed),
            "list_sync_finished" => Some(Self::ListSyncFinished),
            "list_subscription_changed" => Some(Self::ListSubscriptionChanged),
            "lifecycle_rule_notified" => Some(Self::LifecycleRuleNotified),
            "lifecycle_deletion_dates_changed" => Some(Self::LifecycleDeletionDatesChanged),
            "title_artwork_changed" => Some(Self::TitleArtworkChanged),
            _ => None,
        }
    }

    pub fn variants() -> impl Iterator<Item = Self> {
        <Self as strum::IntoEnumIterator>::iter()
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaUpdateType {
    #[default]
    Created,
    Modified,
    Deleted,
}

impl MediaUpdateType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Modified => "modified",
            Self::Deleted => "deleted",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaPathUpdate {
    pub path: String,
    pub update_type: MediaUpdateType,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DomainExternalIds {
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub anidb_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleContextSnapshot {
    pub title_name: String,
    pub facet: MediaFacet,
    pub external_ids: DomainExternalIds,
    pub poster_url: Option<String>,
    pub year: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaRequestSubmittedEventData {
    pub request_id: String,
    pub library_id: String,
    pub facet: MediaFacet,
    pub title_name: String,
    pub external_ids: Vec<ExternalId>,
    pub poster_url: Option<String>,
    pub year: Option<i32>,
    pub requested_quality_profile_id: Option<String>,
    pub requested_quality_profile_name: Option<String>,
    pub requested_monitor_type: Option<String>,
    /// `None` means forever. Defaulted on read: events written before request
    /// leases existed carry no lease at all, which is exactly "forever".
    #[serde(default)]
    pub requested_lease_days: Option<i64>,
    /// Messages request rules asked to send when this request was submitted.
    /// Empty for an update and for events written before rules could notify.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rule_notifications: Vec<RequestRuleNotification>,
}

/// One `notify` message a request rule set produced for a request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RequestRuleNotification {
    pub rule_set_id: String,
    pub rule_set_name: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaRequestResolvedEventData {
    pub request_id: String,
    pub library_id: String,
    pub facet: MediaFacet,
    pub title_name: String,
    pub external_ids: Vec<ExternalId>,
    pub created_title_id: Option<String>,
    pub requested_quality_profile_id: Option<String>,
    pub requested_quality_profile_name: Option<String>,
    pub requested_monitor_type: Option<String>,
    pub approved_quality_profile_id: Option<String>,
    pub approved_quality_profile_name: Option<String>,
    /// Policy provenance, all defaulted on read so events written before
    /// request rules existed decode unchanged (constitution C6).
    #[serde(default)]
    pub decided_by_rule_set_ids: Vec<String>,
    #[serde(default)]
    pub decision_reason_codes: Vec<String>,
    #[serde(default)]
    pub approved_lease_days: Option<i64>,
    #[serde(default)]
    pub policy_tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaIssueEventData {
    pub issue_id: String,
    pub library_id: String,
    pub title_id: String,
    pub media_file_id: String,
    pub remediation: String,
    pub status: String,
    pub execution_status: String,
    /// The report's reason code. Absent on events recorded before it was
    /// carried.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// How a bad-file mark was taken off.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaIssueUnmarkRoute {
    /// The title's blocklist entry was cleared.
    BlocklistClear,
    /// A recycled copy of the file was restored with confirmation.
    RecycleRestore,
}

/// A bad-file mark was taken off. The report stays approved; the event's
/// actor is who unmarked it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaIssueUnmarkedEventData {
    pub issue_id: String,
    pub library_id: String,
    pub title_id: String,
    pub blocklist_id: String,
    pub route: MediaIssueUnmarkRoute,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleAddedEventData {
    pub title: TitleContextSnapshot,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleUpdatedEventData {
    pub title: TitleContextSnapshot,
}

/// A lifecycle rule applied its actions to a subject and its `notify`
/// action asked for this message. Written once per applied candidate.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleRuleNotifiedEventData {
    pub title: TitleContextSnapshot,
    pub rule_set_id: String,
    pub rule_name: String,
    /// `title`, `season` or `episode`.
    pub subject_kind: String,
    pub subject_id: String,
    /// The subject as a person reads it: the title, or the title with its
    /// season or episode.
    pub subject_label: String,
    /// The message the rule wrote.
    pub message: String,
}

/// The dates lifecycle rules will delete subjects on may have moved, for
/// posters that show them. Written once per unit of work that changed them,
/// never by a pass that changed nothing.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleDeletionDatesChangedEventData {
    /// The library `title_ids` belong to. `None` when a rule's own settings
    /// changed, which can move the date of any title it tracks.
    pub library_id: Option<String>,
    /// The titles whose dates may have moved, each once, in a stable order.
    /// Empty when `library_id` is `None`.
    pub title_ids: Vec<String>,
}

/// The image Scryer presents for one of a title's artwork kinds changed: a
/// different address, or new bytes at the same one. Written in the same
/// transaction as the stored image, never by an adoption that changed nothing.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleArtworkChangedEventData {
    pub title_id: String,
    /// `poster` or `fanart`.
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleMovedEventData {
    pub title: TitleContextSnapshot,
    pub operation_id: String,
    pub operation_type: String,
    pub mode: String,
    pub source_title_id: String,
    pub source_title_name: String,
    pub source_library_id: String,
    pub source_library_name: String,
    pub destination_library_id: String,
    pub destination_library_name: String,
    pub source_root_id: String,
    pub destination_root_id: String,
    pub source_path: Option<String>,
    pub destination_path: Option<String>,
    pub completed_with_warnings: bool,
    pub detail: Option<String>,
    /// Each moved media file's old path (`deleted`) and new path (`created`).
    /// Defaulted so moves recorded before the field existed still decode.
    #[serde(default)]
    pub media_updates: Vec<MediaPathUpdate>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleRematchedEventData {
    pub title: TitleContextSnapshot,
    pub old_tvdb_id: Option<String>,
    pub new_tvdb_id: String,
    pub smg_id: Option<i64>,
    pub tmdb_id: Option<i64>,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TitleDeletedEventData {
    pub title: TitleContextSnapshot,
    /// Media file paths the title tracked when its files were deleted from
    /// disk; empty when only the catalog entry was removed. Defaulted so
    /// deletions recorded before the field existed still decode.
    #[serde(default)]
    pub deleted_paths: Vec<String>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConfigurationChangeAction {
    Saved,
    Updated,
    Deleted,
    Reordered,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfigurationChangedEventData {
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub action: ConfigurationChangeAction,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoverySearchCompletedEventData {
    pub search_type: String,
    pub query: Option<String>,
    pub result_count: i64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MetadataHydrationState {
    Started,
    Completed,
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MetadataHydrationUpdatedEventData {
    pub title: TitleContextSnapshot,
    pub state: MetadataHydrationState,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseGrabbedEventData {
    pub title: TitleContextSnapshot,
    pub source_title: Option<String>,
    pub source_hint: Option<String>,
    #[serde(default)]
    pub source_provider: Option<String>,
    pub download_id: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// What was known about the release when it was grabbed. Absent on events
    /// recorded before these facts were captured, and on grabs whose origin
    /// carried none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_facts: Option<GrabbedReleaseFacts>,
    /// The quality profile the grab belongs to. Absent for the main quality
    /// profile, so a main-profile payload is stored exactly as before and an
    /// older event reads back as main.
    #[serde(default, skip_serializing_if = "ProfileSlot::is_main")]
    pub profile_slot: ProfileSlot,
}

/// Immutable scoring evidence captured by the selection that led to a grab.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GrabScoringSnapshot {
    pub candidate_score: i32,
    pub previous_score: Option<i32>,
    pub delta: Option<i64>,
    pub decision_code: String,
    pub comparisons: Vec<GrabScoreComparison>,
    pub entries: Vec<ScoringSnapshotEntry>,
    /// The decision step that settled the comparison against what was on
    /// disk (a gate name or `score`). Absent on grabs recorded before this
    /// was captured, and on grabs with nothing to compare against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GrabScoreComparison {
    pub file_id: String,
    pub episode_ids: Vec<String>,
    pub previous_score: i32,
    pub delta: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScoringSnapshotEntry {
    pub code: String,
    pub delta: i32,
    pub kind: String,
    pub source: Option<String>,
    /// `"user"` or `"system"` for a rule contribution, `None` for a built-in
    /// one. Absent on entries saved before it was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

/// Release facts captured at grab time, for history and notifications.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct GrabbedReleaseFacts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scoring: Option<GrabScoringSnapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audio_languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dual_audio: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    /// `usenet` or `torrent`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_client_name: Option<String>,
}

impl GrabbedReleaseFacts {
    pub fn with_scoring(mut self, scoring: Option<GrabScoringSnapshot>) -> Self {
        self.scoring = scoring;
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadFailedEventData {
    /// Stable identity for an operator retry; download_id below is the native client ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_download_id: Option<String>,
    #[serde(default)]
    pub title: Option<TitleContextSnapshot>,
    #[serde(default)]
    pub source_title: Option<String>,
    #[serde(default)]
    pub source_hint: Option<String>,
    #[serde(default)]
    pub download_id: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub client_name: Option<String>,
    #[serde(default)]
    pub client_type: Option<String>,
    #[serde(default)]
    pub quality: Option<String>,
    #[serde(default, alias = "error_message")]
    pub reason: Option<String>,
    /// Stable failure condition for history and retry decisions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    #[serde(default)]
    pub collection_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseBlocklistedEventData {
    #[serde(default)]
    pub title: Option<TitleContextSnapshot>,
    #[serde(default)]
    pub source_title: Option<String>,
    #[serde(default)]
    pub source_hint: Option<String>,
    #[serde(default)]
    pub download_id: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
    #[serde(default)]
    pub client_name: Option<String>,
    #[serde(default)]
    pub client_type: Option<String>,
    #[serde(default)]
    pub quality: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    #[serde(default)]
    pub collection_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportCompletedEventData {
    pub title: TitleContextSnapshot,
    pub media_updates: Vec<MediaPathUpdate>,
    pub imported_count: i32,
    #[serde(default)]
    pub import_id: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub source_title: Option<String>,
    #[serde(default)]
    pub source_path: Option<String>,
    #[serde(default)]
    pub dest_path: Option<String>,
    #[serde(default)]
    pub quality: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// Total bytes imported by this event. `#[serde(default)]` keeps events
    /// persisted before this field existed deserializable; they read back as
    /// `None`.
    #[serde(default)]
    pub size_bytes: Option<i64>,
    /// True when this import replaced an existing media file (an upgrade).
    /// Events persisted before this field existed read back as `false`.
    #[serde(default)]
    pub upgrade: bool,
    /// How each file of this import was placed. Empty for events persisted
    /// before placements were recorded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_placements: Vec<ImportFilePlacement>,
    /// The quality profile the import filed its files under. Absent for the
    /// main quality profile, so a main-profile payload is stored exactly as
    /// before and an older event reads back as main.
    #[serde(default, skip_serializing_if = "ProfileSlot::is_main")]
    pub profile_slot: ProfileSlot,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportRejectedEventData {
    pub title: Option<TitleContextSnapshot>,
    pub status: ImportStatus,
    #[serde(default)]
    pub import_id: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub source_title: Option<String>,
    pub source_path: Option<String>,
    #[serde(default)]
    pub dest_path: Option<String>,
    #[serde(default)]
    pub quality: Option<String>,
    pub reason: Option<String>,
    #[serde(default)]
    pub skip_reason: Option<ImportSkipReason>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// Stable condition beside `reason`, for a refusal a client translates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    /// Why the import could not read its source, when that is what failed.
    #[serde(
        default,
        with = "import_source_fault_code",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_fault: Option<ImportSourceFault>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileImportedEventData {
    pub title: TitleContextSnapshot,
    pub media_updates: Vec<MediaPathUpdate>,
    /// The quality profile the imported file belongs to. Absent for the main quality
    /// profile, so a main-profile payload is stored exactly as before and an
    /// older event reads back as main.
    #[serde(default, skip_serializing_if = "ProfileSlot::is_main")]
    pub profile_slot: ProfileSlot,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileAnalyzedEventData {
    pub title: TitleContextSnapshot,
    pub media_updates: Vec<MediaPathUpdate>,
    pub file_id: String,
    pub analysis_status: String,
    #[serde(default)]
    pub episode_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileRenamedEventData {
    pub title: TitleContextSnapshot,
    pub media_updates: Vec<MediaPathUpdate>,
    pub renamed_count: i32,
    #[serde(default)]
    pub episode_ids: Vec<String>,
}

/// An operator moved one media file from the episodes it served to other
/// episodes of the same title, the episode-level counterpart of a title
/// rematch. The file is renamed to the name its new episodes render.
/// A change to the hard link that lets a series movie and the movie title of
/// the same film share one file, recorded on each of the two titles.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FilmFileLinkEventData {
    pub title: TitleContextSnapshot,
    pub series_movie_link_id: String,
    /// The pair's other title.
    pub other_title_id: String,
    pub other_title_name: String,
    /// Why the pair broke, as a `FILM_LINK_*` reason code. Absent for a link
    /// or a clear.
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileReassignedEventData {
    pub title: TitleContextSnapshot,
    pub file_id: String,
    /// The file's path before and after the reassignment rename. Equal when
    /// the file already carried the name the new episodes render.
    pub previous_path: String,
    pub file_path: String,
    /// Episodes the file served before the reassignment.
    #[serde(default)]
    pub previous_episode_ids: Vec<String>,
    /// Episodes the file serves now.
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// Files that were primary for a target episode and were kept as
    /// additional files of it.
    #[serde(default)]
    pub demoted_file_ids: Vec<String>,
}

/// A download held the bytes of files the library already had, and its release
/// was recorded on them. No file was placed, changed or moved, so this is not
/// an import: nothing that follows a new library file follows this.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileReleaseRecordedEventData {
    pub title: TitleContextSnapshot,
    /// The library files the release was recorded on.
    pub file_paths: Vec<String>,
    #[serde(default)]
    pub import_id: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub source_title: Option<String>,
    #[serde(default)]
    pub source_path: Option<String>,
    #[serde(default)]
    pub quality: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// The quality profile the files are kept for.
    #[serde(default, skip_serializing_if = "ProfileSlot::is_main")]
    pub profile_slot: ProfileSlot,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaFileDeletedReason {
    Deleted,
    UpgradeCleanup,
    RecycleBinPurged,
    /// The recycled copy of a file an upgrade had already replaced. It is a
    /// purge, but its origin is an upgrade cleanup, and that origin is what
    /// subscribers key on: the file went away because a better release landed,
    /// not because someone deleted it.
    RecycleBinPurgedAfterUpgrade,
    MissingOnDisk,
}

impl MediaFileDeletedReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Deleted => "deleted",
            Self::UpgradeCleanup => "upgrade_cleanup",
            Self::RecycleBinPurged => "recycle_bin_purged",
            Self::RecycleBinPurgedAfterUpgrade => "recycle_bin_purged_after_upgrade",
            Self::MissingOnDisk => "missing_on_disk",
        }
    }

    /// True for both purge origins: the file had already been moved to the
    /// recycle bin and has now been permanently removed.
    pub fn is_recycle_bin_purge(self) -> bool {
        matches!(
            self,
            Self::RecycleBinPurged | Self::RecycleBinPurgedAfterUpgrade
        )
    }

    /// True when the recycled file got there because an upgrade replaced it.
    pub fn is_upgrade_origin_purge(self) -> bool {
        matches!(self, Self::RecycleBinPurgedAfterUpgrade)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileDeletedEventData {
    pub title: TitleContextSnapshot,
    pub media_updates: Vec<MediaPathUpdate>,
    pub file_id: Option<String>,
    pub reason: MediaFileDeletedReason,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// The quality profile the deleted file belongs to. Absent for the main quality
    /// profile, so a main-profile payload is stored exactly as before and an
    /// older event reads back as main.
    #[serde(default, skip_serializing_if = "ProfileSlot::is_main")]
    pub profile_slot: ProfileSlot,
}

/// A media file came back out of the recycle bin. `media_updates` carries the
/// path the file was restored to, which differs from the recycled original when
/// the restore had to divert to a sibling to avoid overwriting a live file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileRestoredEventData {
    pub title: TitleContextSnapshot,
    pub media_updates: Vec<MediaPathUpdate>,
    /// The media row the restored file is tracked by, once the restore scan
    /// recreated it.
    #[serde(default)]
    pub file_id: Option<String>,
    /// Path the file had when it was recycled.
    #[serde(default)]
    pub original_path: Option<String>,
    #[serde(default)]
    pub recycle_entry_id: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaFileUpgradedEventData {
    pub title: TitleContextSnapshot,
    pub media_updates: Vec<MediaPathUpdate>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    pub previous_file_id: Option<String>,
    pub current_file_id: Option<String>,
    pub old_score: Option<i32>,
    pub new_score: Option<i32>,
    /// Size of the NEW (current) file. `#[serde(default)]` keeps events
    /// persisted before this field existed deserializable; they read back as
    /// `None`.
    #[serde(default)]
    pub size_bytes: Option<i64>,
    /// The import that produced the upgrade, matching the `import_id` of the
    /// `ImportCompleted` event it raised. Events persisted before this field
    /// existed read back as `None`.
    #[serde(default)]
    pub import_id: Option<String>,
    /// The download client's item id for that import, matching the
    /// `source_ref` of its `ImportCompleted` event.
    #[serde(default)]
    pub source_ref: Option<String>,
    /// The quality profile the upgrade belongs to. Absent for the main quality
    /// profile, so a main-profile payload is stored exactly as before and an
    /// older event reads back as main.
    #[serde(default, skip_serializing_if = "ProfileSlot::is_main")]
    pub profile_slot: ProfileSlot,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AcquisitionSearchCompletedEventData {
    pub title: TitleContextSnapshot,
    pub result_count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AcquisitionCandidateRejectedEventData {
    pub title: TitleContextSnapshot,
    pub source_title: String,
    pub reason_code: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImportRequestKind {
    Manual,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportRequestedEventData {
    pub title: Option<TitleContextSnapshot>,
    pub client_type: String,
    pub source_ref: String,
    pub request_kind: ImportRequestKind,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportRecoveryCompletedEventData {
    pub recovered_count: i64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadQueueCommandAction {
    Pause,
    Resume,
    Delete,
    /// An operator released the sources a completed import was holding.
    ReleaseHeldSources,
    /// Hide an import warning without issuing a command to the download client.
    DismissImportWarning,
    /// Explicitly resume import tracking for a dismissed source.
    ResumeImportTracking,
}

impl DownloadQueueCommandAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pause => "pause",
            Self::Resume => "resume",
            Self::Delete => "delete",
            Self::ReleaseHeldSources => "release_held_sources",
            Self::DismissImportWarning => "dismiss_import_warning",
            Self::ResumeImportTracking => "resume_import_tracking",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pause" => Some(Self::Pause),
            "resume" => Some(Self::Resume),
            "delete" => Some(Self::Delete),
            "release_held_sources" => Some(Self::ReleaseHeldSources),
            "dismiss_import_warning" => Some(Self::DismissImportWarning),
            "resume_import_tracking" => Some(Self::ResumeImportTracking),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadQueueItemCommandIssuedEventData {
    pub item_id: String,
    pub action: DownloadQueueCommandAction,
    /// What the command did, for commands whose outcome is worth recording.
    /// Holds identifiers and outcomes only, never names or paths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PostProcessingResult {
    Succeeded,
    TimedOut,
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PostProcessingCompletedEventData {
    pub title: TitleContextSnapshot,
    pub script_name: String,
    pub result: PostProcessingResult,
    pub exit_code: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubtitleDownloadedEventData {
    pub title: TitleContextSnapshot,
    pub subtitle_path: Option<String>,
    pub language: Option<String>,
    pub provider: Option<String>,
    /// The media file the subtitle belongs to. Events written before this
    /// field existed read back as `None`.
    #[serde(default)]
    pub media_file_id: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// Whether timing sync moved the subtitle. `None` when sync did not run
    /// or failed.
    #[serde(default)]
    pub sync_applied: Option<bool>,
    /// The offset sync applied, in milliseconds, when it applied one.
    #[serde(default)]
    pub sync_offset_ms: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubtitleSearchFailedEventData {
    pub title: TitleContextSnapshot,
    pub language: Option<String>,
    pub reason: Option<String>,
    #[serde(default)]
    pub media_file_id: Option<String>,
    #[serde(default)]
    pub episode_ids: Vec<String>,
}

/// An external subtitle was deleted, or deleted and blocklisted.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubtitleRemovedEventData {
    pub title: TitleContextSnapshot,
    pub subtitle_path: String,
    pub language: String,
    pub provider: Option<String>,
    pub media_file_id: String,
    #[serde(default)]
    pub episode_ids: Vec<String>,
    /// The operator's blocklist reason, when one was given.
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(from = "String", into = "&'static str")]
pub enum LibraryScanStatus {
    Discovering,
    Running,
    Completed,
    Canceled,
    Warning,
    Failed,
    /// The scan ended and the outcome stored for it is one this version cannot
    /// read. It is never taken for a scan that succeeded.
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(from = "String", into = "&'static str")]
pub enum LibraryScanMode {
    Full,
    Additive,
    /// The stored mode is one this version cannot read. No scan is started
    /// under it, and one read back under it is not taken for a full scan.
    Unknown,
}

impl LibraryScanStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Discovering => "discovering",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Canceled => "canceled",
            Self::Warning => "warning",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }

    /// The status a stored text names, [`LibraryScanStatus::Unknown`] when it
    /// names none.
    pub fn from_stored(value: &str) -> Self {
        match value {
            "discovering" => Self::Discovering,
            "running" => Self::Running,
            "completed" => Self::Completed,
            "canceled" => Self::Canceled,
            "warning" => Self::Warning,
            "failed" => Self::Failed,
            _ => Self::Unknown,
        }
    }

    /// Whether the scan has ended, however it ended.
    pub fn is_terminal(&self) -> bool {
        match self {
            Self::Discovering | Self::Running => false,
            Self::Completed | Self::Canceled | Self::Warning | Self::Failed | Self::Unknown => true,
        }
    }
}

impl LibraryScanMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Additive => "additive",
            Self::Unknown => "unknown",
        }
    }

    /// The mode a stored text names, [`LibraryScanMode::Unknown`] when it
    /// names none.
    pub fn from_stored(value: &str) -> Self {
        match value {
            "full" => Self::Full,
            "additive" => Self::Additive,
            _ => Self::Unknown,
        }
    }
}

impl From<String> for LibraryScanStatus {
    fn from(value: String) -> Self {
        Self::from_stored(&value)
    }
}

impl From<LibraryScanStatus> for &'static str {
    fn from(value: LibraryScanStatus) -> Self {
        value.as_str()
    }
}

impl From<String> for LibraryScanMode {
    fn from(value: String) -> Self {
        Self::from_stored(&value)
    }
}

impl From<LibraryScanMode> for &'static str {
    fn from(value: LibraryScanMode) -> Self {
        value.as_str()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanStartedEventData {
    pub session_id: String,
    #[serde(default)]
    pub library_id: Option<String>,
    pub mode: LibraryScanMode,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanTitleDiscoveredEventData {
    pub session_id: String,
    pub title_id: String,
    pub title_name: String,
    pub facet: MediaFacet,
    pub discovered_file_count: i64,
    pub folder_path: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanDeltaRecordedEventData {
    pub session_id: String,
    pub found_titles_total: Option<i64>,
    #[serde(default)]
    pub found_titles_delta: i64,
    #[serde(default)]
    pub title_match_completed_delta: i64,
    #[serde(default)]
    pub title_match_failed_delta: i64,
    pub title_match_total_known: Option<bool>,
    #[serde(default)]
    pub metadata_total_delta: i64,
    #[serde(default)]
    pub metadata_completed_delta: i64,
    #[serde(default)]
    pub metadata_failed_delta: i64,
    pub metadata_total_known: Option<bool>,
    #[serde(default)]
    pub file_total_delta: i64,
    #[serde(default)]
    pub file_completed_delta: i64,
    #[serde(default)]
    pub file_failed_delta: i64,
    pub file_total_known: Option<bool>,
    #[serde(default)]
    pub summary: Option<LibraryScanSummaryEventData>,
    #[serde(default)]
    pub summary_is_delta: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanProgressedEventData {
    pub session_id: String,
    pub status: LibraryScanStatus,
    pub found_titles: i64,
    #[serde(default)]
    pub title_match_completed: i64,
    #[serde(default)]
    pub title_match_total_known: bool,
    pub titles_completed: i64,
    pub titles_total: Option<i64>,
    pub files_completed: i64,
    pub files_total: Option<i64>,
    #[serde(default)]
    pub warning_message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanSummaryEventData {
    pub scanned: i64,
    pub matched: i64,
    pub imported: i64,
    pub skipped: i64,
    pub unmatched: i64,
    #[serde(default)]
    pub relinked: i64,
    #[serde(default)]
    pub arr_files_direct: i64,
    #[serde(default)]
    pub arr_files_from_history: i64,
    #[serde(default)]
    pub arr_files_conflicted: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanCompletedEventData {
    pub session_id: String,
    pub status: LibraryScanStatus,
    pub found_titles: i64,
    #[serde(default)]
    pub title_match_completed: i64,
    #[serde(default)]
    pub title_match_total_known: bool,
    pub titles_completed: i64,
    pub titles_total: Option<i64>,
    pub files_completed: i64,
    pub files_total: Option<i64>,
    #[serde(default)]
    pub summary: Option<LibraryScanSummaryEventData>,
    #[serde(default)]
    pub warning_message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanCanceledEventData {
    pub session_id: String,
    pub status: LibraryScanStatus,
    pub found_titles: i64,
    #[serde(default)]
    pub title_match_completed: i64,
    #[serde(default)]
    pub title_match_total_known: bool,
    pub titles_completed: i64,
    pub titles_total: Option<i64>,
    pub files_completed: i64,
    pub files_total: Option<i64>,
    #[serde(default)]
    pub summary: Option<LibraryScanSummaryEventData>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryScanFailedEventData {
    pub session_id: String,
    pub error_message: String,
    /// The reason code of what ended the scan. `None` for a scan that ended
    /// with no code, and for events written before the field was.
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobRunStartedEventData {
    pub run_id: String,
    pub job_key: String,
    pub operation_type: String,
    pub trigger_source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobRunCompletedEventData {
    pub run_id: String,
    pub job_key: String,
    pub summary_text: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobRunFailedEventData {
    pub run_id: String,
    pub job_key: String,
    pub error_text: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobNextRunUpdatedEventData {
    pub job_key: String,
    pub next_run_at: Option<String>,
}

/// `Eq` is not derivable here: the queue item carries an observed seed ratio,
/// which is an `f64`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DownloadQueueItemUpsertedEventData {
    pub item: DownloadQueueItem,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadQueueItemRemovedEventData {
    pub download_client_item_id: String,
    pub client_id: Option<String>,
    pub client_type: Option<String>,
}

/// A successful client listing omitted an accepted download.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadMissingEventData {
    pub title: Option<TitleContextSnapshot>,
    pub download_id: download_identity::DownloadId,
    pub download_client_item_id: String,
    pub client_id: Option<String>,
    pub client_type: Option<String>,
    pub source_title: Option<String>,
    pub grabbed_at: DateTime<Utc>,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadIgnoredEventData {
    pub title: Option<TitleContextSnapshot>,
    pub download_client_item_id: String,
    pub client_id: Option<String>,
    pub client_type: Option<String>,
    pub source_provider: Option<String>,
    /// Release title the download was grabbed under; `default` so events
    /// appended before this field existed still deserialize.
    #[serde(default)]
    pub source_title: Option<String>,
}

/// A torrent was imported and its client entry retained while it seeds.
///
/// Recorded once, on the first transition into `TrackedDownloadState::
/// ImportedSeeding` — never once per held poll tick. `Eq` is not derivable:
/// the resolved ratio goal is an `f64`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SeedingStartedEventData {
    pub title: Option<TitleContextSnapshot>,
    pub download_client_item_id: String,
    pub client_id: Option<String>,
    pub client_type: Option<String>,
    pub source_provider: Option<String>,
    /// Release title the download was grabbed under.
    pub source_title: Option<String>,
    /// The seeding gate's reason constant for holding this entry, verbatim.
    pub reason: String,
    /// Observed at the moment the entry was parked, when the client reports it.
    pub seed_ratio: Option<f64>,
    pub seed_time_seconds: Option<i64>,
}

/// The seeding obligation was discharged and the gate acted on the client
/// entry. `Eq` is not derivable: the observed ratio is an `f64`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SeedingCompletedEventData {
    pub title: Option<TitleContextSnapshot>,
    pub download_client_item_id: String,
    pub client_id: Option<String>,
    pub client_type: Option<String>,
    pub source_provider: Option<String>,
    /// Release title the download was grabbed under.
    pub source_title: Option<String>,
    /// What actually happened to the client entry: `removed`, `paused`,
    /// `kept`, or `vanished` (the client had already dropped it).
    pub action: String,
    /// The seeding gate's reason constant for releasing the entry, verbatim.
    pub reason: String,
    /// Observed at release, when the client reports it.
    pub seed_ratio: Option<f64>,
    pub seed_time_seconds: Option<i64>,
}

/// `Eq` is not derivable: the download-queue payload carries an observed seed
/// ratio (`f64`). Nothing keys a map or set on an event payload, so `PartialEq`
/// is the whole requirement.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum DomainEventPayload {
    ImportSpaceBlocked(import_space::SpaceIncidentEvent),
    ImportSpaceRestored(import_space::SpaceIncidentEvent),
    MediaRequestSubmitted(MediaRequestSubmittedEventData),
    MediaRequestUpdated(MediaRequestSubmittedEventData),
    /// A dismissed request was put back into the queue. The event's actor is
    /// who reopened it and its timestamp is when.
    MediaRequestReopened(MediaRequestSubmittedEventData),
    MediaRequestApproved(MediaRequestResolvedEventData),
    MediaRequestRejected(MediaRequestResolvedEventData),
    MediaRequestCanceled(MediaRequestResolvedEventData),
    MediaIssueSubmitted(MediaIssueEventData),
    MediaIssueApproved(MediaIssueEventData),
    MediaIssueRejected(MediaIssueEventData),
    MediaIssueRecycleExecution(MediaIssueEventData),
    MediaIssueUnmarked(MediaIssueUnmarkedEventData),
    TitleAdded(TitleAddedEventData),
    TitleUpdated(TitleUpdatedEventData),
    TitleRematched(TitleRematchedEventData),
    TitleMoved(TitleMovedEventData),
    TitleDeleted(TitleDeletedEventData),
    ConfigurationChanged(ConfigurationChangedEventData),
    DiscoverySearchCompleted(DiscoverySearchCompletedEventData),
    MetadataHydrationUpdated(MetadataHydrationUpdatedEventData),
    ReleaseGrabbed(ReleaseGrabbedEventData),
    DownloadFailed(DownloadFailedEventData),
    ReleaseBlocklisted(ReleaseBlocklistedEventData),
    ImportCompleted(ImportCompletedEventData),
    ImportRejected(ImportRejectedEventData),
    MediaFileImported(MediaFileImportedEventData),
    MediaFileAnalyzed(MediaFileAnalyzedEventData),
    MediaFileRenamed(MediaFileRenamedEventData),
    MediaFileReassigned(MediaFileReassignedEventData),
    MediaFileReleaseRecorded(MediaFileReleaseRecordedEventData),
    FilmFileLinked(FilmFileLinkEventData),
    FilmFileLinkBroken(FilmFileLinkEventData),
    FilmFileLinkCleared(FilmFileLinkEventData),
    MediaFileDeleted(MediaFileDeletedEventData),
    MediaFileRestored(MediaFileRestoredEventData),
    MediaFileUpgraded(MediaFileUpgradedEventData),
    AcquisitionSearchCompleted(AcquisitionSearchCompletedEventData),
    AcquisitionCandidateRejected(AcquisitionCandidateRejectedEventData),
    ImportRequested(ImportRequestedEventData),
    ImportRecoveryCompleted(ImportRecoveryCompletedEventData),
    DownloadQueueItemCommandIssued(DownloadQueueItemCommandIssuedEventData),
    PostProcessingCompleted(PostProcessingCompletedEventData),
    SubtitleDownloaded(SubtitleDownloadedEventData),
    SubtitleSearchFailed(SubtitleSearchFailedEventData),
    SubtitleDeleted(SubtitleRemovedEventData),
    SubtitleBlocklisted(SubtitleRemovedEventData),
    LibraryScanStarted(LibraryScanStartedEventData),
    LibraryScanTitleDiscovered(LibraryScanTitleDiscoveredEventData),
    LibraryScanDeltaRecorded(LibraryScanDeltaRecordedEventData),
    LibraryScanProgressed(LibraryScanProgressedEventData),
    LibraryScanCompleted(LibraryScanCompletedEventData),
    LibraryScanCanceled(LibraryScanCanceledEventData),
    LibraryScanFailed(LibraryScanFailedEventData),
    JobRunStarted(JobRunStartedEventData),
    JobRunCompleted(JobRunCompletedEventData),
    JobRunFailed(JobRunFailedEventData),
    JobNextRunUpdated(JobNextRunUpdatedEventData),
    /// Boxed: this payload embeds a whole `DownloadQueueItem` and would
    /// otherwise set the size of every `DomainEventPayload` in the system.
    DownloadQueueItemUpserted(Box<DownloadQueueItemUpsertedEventData>),
    DownloadQueueItemRemoved(DownloadQueueItemRemovedEventData),
    DownloadIgnored(DownloadIgnoredEventData),
    DownloadMissing(DownloadMissingEventData),
    SeedingStarted(SeedingStartedEventData),
    SeedingCompleted(SeedingCompletedEventData),
    ListTitleAdded(ListTitleAddedEventData),
    ListRequestSubmitted(ListRequestSubmittedEventData),
    ListTitleLeft(ListTitleLeftEventData),
    ListSyncFailed(ListSyncFailedEventData),
    ListUnfollowed(ListUnfollowedEventData),
    ListSyncFinished(ListSyncFinishedEventData),
    ListSubscriptionChanged(ListSubscriptionChangedEventData),
    LifecycleRuleNotified(LifecycleRuleNotifiedEventData),
    LifecycleDeletionDatesChanged(LifecycleDeletionDatesChangedEventData),
    TitleArtworkChanged(TitleArtworkChangedEventData),
}

impl DomainEventPayload {
    pub fn event_type(&self) -> DomainEventType {
        match self {
            Self::ImportSpaceBlocked(_) => DomainEventType::ImportSpaceBlocked,
            Self::ImportSpaceRestored(_) => DomainEventType::ImportSpaceRestored,
            Self::MediaRequestSubmitted(_) => DomainEventType::MediaRequestSubmitted,
            Self::MediaRequestUpdated(_) => DomainEventType::MediaRequestUpdated,
            Self::MediaRequestReopened(_) => DomainEventType::MediaRequestReopened,
            Self::MediaRequestApproved(_) => DomainEventType::MediaRequestApproved,
            Self::MediaRequestRejected(_) => DomainEventType::MediaRequestRejected,
            Self::MediaRequestCanceled(_) => DomainEventType::MediaRequestCanceled,
            Self::MediaIssueSubmitted(_) => DomainEventType::MediaIssueSubmitted,
            Self::MediaIssueApproved(_) => DomainEventType::MediaIssueApproved,
            Self::MediaIssueRejected(_) => DomainEventType::MediaIssueRejected,
            Self::MediaIssueRecycleExecution(_) => DomainEventType::MediaIssueRecycleExecution,
            Self::MediaIssueUnmarked(_) => DomainEventType::MediaIssueUnmarked,
            Self::TitleAdded(_) => DomainEventType::TitleAdded,
            Self::TitleUpdated(_) => DomainEventType::TitleUpdated,
            Self::TitleRematched(_) => DomainEventType::TitleRematched,
            Self::TitleMoved(_) => DomainEventType::TitleMoved,
            Self::TitleDeleted(_) => DomainEventType::TitleDeleted,
            Self::ConfigurationChanged(_) => DomainEventType::ConfigurationChanged,
            Self::DiscoverySearchCompleted(_) => DomainEventType::DiscoverySearchCompleted,
            Self::MetadataHydrationUpdated(_) => DomainEventType::MetadataHydrationUpdated,
            Self::ReleaseGrabbed(_) => DomainEventType::ReleaseGrabbed,
            Self::DownloadFailed(_) => DomainEventType::DownloadFailed,
            Self::ReleaseBlocklisted(_) => DomainEventType::ReleaseBlocklisted,
            Self::ImportCompleted(_) => DomainEventType::ImportCompleted,
            Self::ImportRejected(_) => DomainEventType::ImportRejected,
            Self::MediaFileImported(_) => DomainEventType::MediaFileImported,
            Self::MediaFileAnalyzed(_) => DomainEventType::MediaFileAnalyzed,
            Self::MediaFileRenamed(_) => DomainEventType::MediaFileRenamed,
            Self::MediaFileReassigned(_) => DomainEventType::MediaFileReassigned,
            Self::MediaFileReleaseRecorded(_) => DomainEventType::MediaFileReleaseRecorded,
            Self::FilmFileLinked(_) => DomainEventType::FilmFileLinked,
            Self::FilmFileLinkBroken(_) => DomainEventType::FilmFileLinkBroken,
            Self::FilmFileLinkCleared(_) => DomainEventType::FilmFileLinkCleared,
            Self::MediaFileDeleted(_) => DomainEventType::MediaFileDeleted,
            Self::MediaFileRestored(_) => DomainEventType::MediaFileRestored,
            Self::MediaFileUpgraded(_) => DomainEventType::MediaFileUpgraded,
            Self::AcquisitionSearchCompleted(_) => DomainEventType::AcquisitionSearchCompleted,
            Self::AcquisitionCandidateRejected(_) => DomainEventType::AcquisitionCandidateRejected,
            Self::ImportRequested(_) => DomainEventType::ImportRequested,
            Self::ImportRecoveryCompleted(_) => DomainEventType::ImportRecoveryCompleted,
            Self::DownloadQueueItemCommandIssued(_) => {
                DomainEventType::DownloadQueueItemCommandIssued
            }
            Self::PostProcessingCompleted(_) => DomainEventType::PostProcessingCompleted,
            Self::SubtitleDownloaded(_) => DomainEventType::SubtitleDownloaded,
            Self::SubtitleSearchFailed(_) => DomainEventType::SubtitleSearchFailed,
            Self::SubtitleDeleted(_) => DomainEventType::SubtitleDeleted,
            Self::SubtitleBlocklisted(_) => DomainEventType::SubtitleBlocklisted,
            Self::LibraryScanStarted(_) => DomainEventType::LibraryScanStarted,
            Self::LibraryScanTitleDiscovered(_) => DomainEventType::LibraryScanTitleDiscovered,
            Self::LibraryScanDeltaRecorded(_) => DomainEventType::LibraryScanDeltaRecorded,
            Self::LibraryScanProgressed(_) => DomainEventType::LibraryScanProgressed,
            Self::LibraryScanCompleted(_) => DomainEventType::LibraryScanCompleted,
            Self::LibraryScanCanceled(_) => DomainEventType::LibraryScanCanceled,
            Self::LibraryScanFailed(_) => DomainEventType::LibraryScanFailed,
            Self::JobRunStarted(_) => DomainEventType::JobRunStarted,
            Self::JobRunCompleted(_) => DomainEventType::JobRunCompleted,
            Self::JobRunFailed(_) => DomainEventType::JobRunFailed,
            Self::JobNextRunUpdated(_) => DomainEventType::JobNextRunUpdated,
            Self::DownloadQueueItemUpserted(_) => DomainEventType::DownloadQueueItemUpserted,
            Self::DownloadQueueItemRemoved(_) => DomainEventType::DownloadQueueItemRemoved,
            Self::DownloadIgnored(_) => DomainEventType::DownloadIgnored,
            Self::DownloadMissing(_) => DomainEventType::DownloadMissing,
            Self::SeedingStarted(_) => DomainEventType::SeedingStarted,
            Self::SeedingCompleted(_) => DomainEventType::SeedingCompleted,
            Self::ListTitleAdded(_) => DomainEventType::ListTitleAdded,
            Self::ListRequestSubmitted(_) => DomainEventType::ListRequestSubmitted,
            Self::ListTitleLeft(_) => DomainEventType::ListTitleLeft,
            Self::ListSyncFailed(_) => DomainEventType::ListSyncFailed,
            Self::ListUnfollowed(_) => DomainEventType::ListUnfollowed,
            Self::ListSyncFinished(_) => DomainEventType::ListSyncFinished,
            Self::ListSubscriptionChanged(_) => DomainEventType::ListSubscriptionChanged,
            Self::LifecycleRuleNotified(_) => DomainEventType::LifecycleRuleNotified,
            Self::LifecycleDeletionDatesChanged(_) => {
                DomainEventType::LifecycleDeletionDatesChanged
            }
            Self::TitleArtworkChanged(_) => DomainEventType::TitleArtworkChanged,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum DomainEventStream {
    Global,
    /// Private product facts visible only to the owning member's sessions.
    User {
        user_id: String,
    },
    Title {
        title_id: String,
    },
    LibraryScan {
        session_id: String,
    },
    JobRun {
        run_id: String,
    },
    DownloadQueueItem {
        item_id: String,
    },
}

impl DomainEventStream {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::User { .. } => "user",
            Self::Title { .. } => "title",
            Self::LibraryScan { .. } => "library_scan",
            Self::JobRun { .. } => "job_run",
            Self::DownloadQueueItem { .. } => "download_queue_item",
        }
    }

    pub fn identifier(&self) -> Option<&str> {
        match self {
            Self::Global => None,
            Self::User { user_id } => Some(user_id.as_str()),
            Self::Title { title_id } => Some(title_id.as_str()),
            Self::LibraryScan { session_id } => Some(session_id.as_str()),
            Self::JobRun { run_id } => Some(run_id.as_str()),
            Self::DownloadQueueItem { item_id } => Some(item_id.as_str()),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DomainEventActorKind {
    User,
    Anonymous,
    System,
}

impl DomainEventActorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Anonymous => "anonymous",
            Self::System => "system",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "user" => Some(Self::User),
            "anonymous" => Some(Self::Anonymous),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

/// `Eq` is not derivable: a download-queue payload carries an observed seed
/// ratio (`f64`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DomainEvent {
    pub sequence: i64,
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub actor_kind: DomainEventActorKind,
    pub actor_user_id: Option<String>,
    pub actor_display_name: String,
    pub title_id: Option<String>,
    pub facet: Option<MediaFacet>,
    pub correlation_id: Option<String>,
    pub causation_id: Option<String>,
    pub schema_version: i32,
    pub stream: DomainEventStream,
    pub payload: DomainEventPayload,
}

/// `Eq` is not derivable: a download-queue payload carries an observed seed
/// ratio (`f64`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NewDomainEvent {
    pub event_id: String,
    pub occurred_at: DateTime<Utc>,
    pub actor_kind: DomainEventActorKind,
    pub actor_user_id: Option<String>,
    pub actor_display_name: String,
    pub title_id: Option<String>,
    pub facet: Option<MediaFacet>,
    pub correlation_id: Option<String>,
    pub causation_id: Option<String>,
    pub schema_version: i32,
    pub stream: DomainEventStream,
    pub payload: DomainEventPayload,
}

/// The media requests whose submission events a read is scoped to.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaRequestKeys {
    /// Requests named by id.
    pub request_ids: Vec<String>,
    /// Also every request that was submitted and is no longer stored. Such a
    /// request cannot be looked up by what it asked for, so a reader that
    /// selects requests by their stored ids asks for these as well and judges
    /// each submission by what it recorded.
    pub and_removed: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DomainEventFilter {
    pub event_types: Option<Vec<DomainEventType>>,
    pub title_id: Option<String>,
    pub facet: Option<MediaFacet>,
    /// Scope the read to one event stream, matching `DomainEventStream::id`
    /// (a library-scan session id, a title id, a download id, ...). A stream
    /// reader that already knows which stream it wants sets this so the
    /// database narrows to that stream instead of handing every stored event
    /// of those types to the caller to filter in memory.
    pub stream_id: Option<String>,
    /// Scope the read to the submission events of media requests. Only
    /// `MediaRequestSubmitted` events carry a request key, so a read with
    /// this set returns no event of any other type.
    pub media_request_ids: Option<MediaRequestKeys>,
    pub after_sequence: Option<i64>,
    pub before_sequence: Option<i64>,
    pub limit: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestedMode {
    #[default]
    Automatic,
    Manual,
}

impl RequestedMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Manual => "manual",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "automatic" => Some(Self::Automatic),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyInput {
    pub title_id: String,
    pub facet: MediaFacet,
    pub has_existing_file: bool,
    pub candidate_quality: Option<String>,
    pub requested_mode: RequestedMode,
    pub release_title: Option<String>,
    pub quality_profile_id: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub is_anime: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PolicyOutput {
    pub decision: bool,
    pub score: f32,
    pub reason_codes: Vec<String>,
    pub explanation: String,
    pub scoring_log: Vec<PolicyScoringEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PolicyScoringEntry {
    pub code: String,
    pub delta: i32,
    pub source: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PluginSourceKind {
    Bundled,
    #[default]
    Downloaded,
    Community,
    Manual,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PluginSupportTier {
    #[default]
    Official,
    VerifiedCommunity,
    Unverified,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PluginWasmEncoding {
    #[default]
    Identity,
    Brotli,
    Zstd,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PersistedPluginWasmPayload {
    pub encoding: PluginWasmEncoding,
    pub bytes: Vec<u8>,
}

/// A plugin installation record.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginInstallation {
    pub id: String,
    /// Unique plugin identifier from the registry (e.g. "nzbgeek", "newznab").
    pub plugin_id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub sdk_version: String,
    pub sdk_constraint: String,
    pub scryer_constraint: Option<String>,
    pub plugin_type: String,
    pub provider_type: String,
    pub source_kind: PluginSourceKind,
    pub is_enabled: bool,
    pub is_builtin: bool,
    pub wasm_encoding: PluginWasmEncoding,
    pub wasm_digest_algo: Option<String>,
    pub source_url: Option<String>,
    pub support_tier: PluginSupportTier,
    pub publisher: Option<String>,
    pub docs_url: Option<String>,
    pub source_repo: Option<String>,
    pub manifest_url: Option<String>,
    pub wasm_digest: Option<String>,
    pub artifact_digest: Option<String>,
    pub descriptor_json: Option<String>,
    pub installed_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginCatalogSource {
    pub source_key: String,
    pub source_kind: String,
    pub source_url: String,
    pub github_repo: Option<String>,
    pub support_tier: PluginSupportTier,
    pub catalog_json: Option<String>,
    pub last_success_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginCatalogStatusRecord {
    pub status_key: String,
    pub status_json: String,
    pub checked_at: DateTime<Utc>,
}

/// A user-authored rule set definition.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleEvaluationPhase {
    Baseline,
    #[default]
    Additional,
}

impl RuleEvaluationPhase {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Additional => "additional",
            Self::Baseline => "baseline",
        }
    }

    pub fn from_storage_str(value: &str) -> Option<Self> {
        match value {
            "additional" => Some(Self::Additional),
            "baseline" => Some(Self::Baseline),
            _ => None,
        }
    }
}

/// Why Scryer turned a rule off on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleDisabledReason {
    /// The rule's source reads an input field that no longer exists.
    InputRetired,
    /// The rule was limited to facets and none of them can be read, so nobody
    /// can say what it applies to.
    FacetsUnreadable,
    /// The tags the rule is limited to cannot be read.
    TagFilterUnreadable,
    /// This build cannot tell when the rule is evaluated.
    EvaluationPhaseUnreadable,
    /// A stored code this build does not know, exactly as it is stored.
    Unrecognized(String),
}

impl RuleDisabledReason {
    /// Every reason this build knows.
    pub const ALL: &'static [Self] = &[
        Self::InputRetired,
        Self::FacetsUnreadable,
        Self::TagFilterUnreadable,
        Self::EvaluationPhaseUnreadable,
    ];

    /// The stable code stored with the rule.
    pub const fn code(&self) -> &str {
        match self {
            Self::InputRetired => "RULE_INPUT_RETIRED",
            Self::FacetsUnreadable => Self::FACETS_UNREADABLE_CODE,
            Self::TagFilterUnreadable => Self::TAG_FILTER_UNREADABLE_CODE,
            Self::EvaluationPhaseUnreadable => Self::EVALUATION_PHASE_UNREADABLE_CODE,
            Self::Unrecognized(code) => code.as_str(),
        }
    }

    pub const FACETS_UNREADABLE_CODE: &'static str = "RULE_FACETS_UNREADABLE";
    pub const TAG_FILTER_UNREADABLE_CODE: &'static str = "RULE_TAG_FILTER_UNREADABLE";
    pub const EVALUATION_PHASE_UNREADABLE_CODE: &'static str = "RULE_EVALUATION_PHASE_UNREADABLE";

    /// The reason a stored code names, or `None` for a code this build does
    /// not know.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|reason| reason.code() == code)
            .cloned()
    }

    /// The reason a stored code names. A code this build does not know is kept.
    pub fn from_stored(code: String) -> Self {
        Self::parse(&code).unwrap_or(Self::Unrecognized(code))
    }

    /// Whether this build knows the reason.
    pub const fn is_recognized(&self) -> bool {
        match self {
            Self::InputRetired
            | Self::FacetsUnreadable
            | Self::TagFilterUnreadable
            | Self::EvaluationPhaseUnreadable => true,
            Self::Unrecognized(_) => false,
        }
    }
}

impl Serialize for RuleDisabledReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for RuleDisabledReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from_stored)
    }
}

/// The part of a rule's row that this build cannot read and that says where or
/// when the rule applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnreadableRulePart {
    Facets,
    TagFilter,
    EvaluationPhase,
}

impl UnreadableRulePart {
    pub const fn reason(self) -> RuleDisabledReason {
        match self {
            Self::Facets => RuleDisabledReason::FacetsUnreadable,
            Self::TagFilter => RuleDisabledReason::TagFilterUnreadable,
            Self::EvaluationPhase => RuleDisabledReason::EvaluationPhaseUnreadable,
        }
    }

    const fn sentence(self) -> &'static str {
        match self {
            Self::Facets => {
                "none of the facets this rule is limited to can be read; choose its facets before enabling it"
            }
            Self::TagFilter => "the tags this rule is limited to cannot be read",
            Self::EvaluationPhase => {
                "this version of Scryer does not know when this rule is evaluated"
            }
        }
    }
}

/// Whether a rule is on and why Scryer turned it off, as its row says.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoredRuleStatus {
    pub enabled: bool,
    pub disabled_reason: Option<String>,
    pub disabled_reason_code: Option<RuleDisabledReason>,
}

/// What a rule's row holds that this build cannot use, kept so that saving the
/// rule writes it back unchanged.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnreadableRuleParts {
    /// The stored tag filter, when it is not a list of tags.
    pub managed_tag_filter: Option<String>,
    /// The stored evaluation phase, when this build does not know it.
    pub evaluation_phase: Option<String>,
    /// The stored status of a rule that [`RuleSet::settle`] turned off.
    pub status: Option<StoredRuleStatus>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuleSet {
    pub id: String,
    pub name: String,
    pub description: String,
    pub rego_source: String,
    pub enabled: bool,
    pub priority: i32,
    #[serde(default)]
    pub evaluation_phase: RuleEvaluationPhase,
    #[serde(default)]
    pub exclusive_group: Option<String>,
    #[serde(default)]
    pub disabled_reason: Option<String>,
    /// Stable policy condition that disabled this rule.
    #[serde(default)]
    pub disabled_reason_code: Option<RuleDisabledReason>,
    /// Facets this rule applies to. Empty = all facets.
    pub applied_facets: StoredFacets,
    /// Facets the operator narrowed an installed pack's rule to. Empty = not
    /// narrowed. It never widens `applied_facets`; read both through
    /// [`RuleSet::facet_reach`].
    #[serde(default)]
    pub facet_scope: StoredFacets,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub is_managed: bool,
    pub managed_key: Option<String>,
    /// Tags a managed pack narrows itself to. `None` or empty means the pack
    /// applies wherever its facts match; tags restrict it to titles carrying
    /// one of them. Only meaningful for managed rows.
    pub managed_tag_filter: Option<Vec<String>>,
    /// Stored values this build cannot use. While it holds any, the rule is
    /// off; see [`RuleSet::settle`].
    #[serde(default)]
    pub unreadable: UnreadableRuleParts,
}

/// The facets a rule is evaluated for once its declared facets and the
/// operator's narrowing are combined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleFacetReach {
    /// Neither side names a facet, so the rule applies to every one.
    Every,
    /// The rule applies to these facets only. Never empty.
    Only(Vec<MediaFacet>),
    /// The narrowing and the declared facets have nothing in common, which a
    /// pack update can cause. The rule applies nowhere rather than widening.
    Nowhere,
}

impl RuleFacetReach {
    /// Combine a rule's declared facets with the operator's narrowing. An
    /// empty side does not restrict the other. An entry this build cannot read
    /// covers nothing, so a side that holds only such entries leaves nothing.
    pub fn of(declared: &StoredFacets, scope: &StoredFacets) -> Self {
        if declared.is_empty() && scope.is_empty() {
            return Self::Every;
        }
        let named = if declared.is_empty() { scope } else { declared };
        let shared = named
            .known()
            .filter(|facet| declared.is_empty_or_names(facet) && scope.is_empty_or_names(facet))
            .cloned()
            .collect::<Vec<_>>();
        if shared.is_empty() {
            Self::Nowhere
        } else {
            Self::Only(shared)
        }
    }

    pub fn covers(&self, facet: &MediaFacet) -> bool {
        match self {
            Self::Every => true,
            Self::Only(facets) => facets.contains(facet),
            Self::Nowhere => false,
        }
    }
}

impl RuleSet {
    /// Where the rule is evaluated. Nowhere while a part of its row that says
    /// so cannot be read: guessing could widen what it applies to.
    pub fn facet_reach(&self) -> RuleFacetReach {
        if self.unreadable_part().is_some() {
            return RuleFacetReach::Nowhere;
        }
        RuleFacetReach::of(&self.applied_facets, &self.facet_scope)
    }

    /// Whether the rule is limited to facets and none of them can be read.
    pub fn facets_unreadable(&self) -> bool {
        self.applied_facets.unreadable() || self.facet_scope.unreadable()
    }

    /// The part of the row that keeps the rule from running, or `None` when
    /// all of it can be read.
    pub fn unreadable_part(&self) -> Option<UnreadableRulePart> {
        if self.facets_unreadable() {
            Some(UnreadableRulePart::Facets)
        } else if self.unreadable.managed_tag_filter.is_some() {
            Some(UnreadableRulePart::TagFilter)
        } else if self.unreadable.evaluation_phase.is_some() {
            Some(UnreadableRulePart::EvaluationPhase)
        } else {
            None
        }
    }

    /// The status to store: what the row said before [`RuleSet::settle`]
    /// turned the rule off.
    pub fn stored_status(&self) -> StoredRuleStatus {
        self.unreadable
            .status
            .clone()
            .unwrap_or_else(|| StoredRuleStatus {
                enabled: self.enabled,
                disabled_reason: self.disabled_reason.clone(),
                disabled_reason_code: self.disabled_reason_code.clone(),
            })
    }

    /// Put the stored status back, so that an edit applies to it. Call
    /// [`RuleSet::settle`] once the edit is done.
    pub fn restore_stored_status(&mut self) {
        if let Some(status) = self.unreadable.status.take() {
            self.enabled = status.enabled;
            self.disabled_reason = status.disabled_reason;
            self.disabled_reason_code = status.disabled_reason_code;
        }
    }

    /// Turn the rule off while part of its row cannot be read, and undo that
    /// once all of it can. The stored status is kept apart, so saving the rule
    /// never replaces it. A rule already off for a stored reason keeps showing
    /// that reason.
    pub fn settle(&mut self) {
        self.restore_stored_status();
        let Some(part) = self.unreadable_part() else {
            return;
        };
        let has_reason = self.disabled_reason_code.is_some()
            || self
                .disabled_reason
                .as_ref()
                .is_some_and(|reason| !reason.is_empty());
        if !self.enabled && has_reason {
            return;
        }
        self.unreadable.status = Some(self.stored_status());
        self.enabled = false;
        self.disabled_reason = Some(part.sentence().to_string());
        self.disabled_reason_code = Some(part.reason());
    }
}

/// A rule pack installed from a tracked source.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RulePackInstallation {
    pub pack_id: String,
    pub name: String,
    pub version: String,
    pub digest: String,
    /// Whether rules from this installed signed pack may be copied into user-authored rules.
    #[serde(default = "default_rule_pack_customizable")]
    pub customizable: bool,
    pub auto_update: bool,
    /// Monotonically increasing optimistic-concurrency token.
    pub revision: i64,
    pub last_updated: DateTime<Utc>,
    pub last_error: Option<String>,
    pub members: Vec<RulePackMember>,
}

const fn default_rule_pack_customizable() -> bool {
    true
}

/// The stable source-template to local-rule-set mapping for one installed pack.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RulePackMember {
    pub template_id: String,
    pub rule_set_id: String,
    /// A source template removed upstream. Retained so reappearance preserves
    /// the local identity.
    pub removed: bool,
}

/// The one stored control of a lifecycle rule set.
///
/// Disabled is never evaluated. Dry run is evaluated and records candidates
/// but never acts. Enabled is evaluated and may act with the effects its own
/// actions can have; a step that deletes additionally needs the operator's
/// confirmation of the rule's current revision
/// ([`LifecycleRuleSet::destructive_confirmed_revision`]).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleRuleState {
    #[default]
    Disabled,
    DryRun,
    Enabled,
}

impl LifecycleRuleState {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::DryRun => "dry_run",
            Self::Enabled => "enabled",
        }
    }

    /// An unknown stored value must read back as [`Self::Disabled`], never as
    /// a state that evaluates or acts: a build that cannot interpret a state
    /// must not run the rule under it.
    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "disabled" => Some(Self::Disabled),
            "dry_run" => Some(Self::DryRun),
            "enabled" => Some(Self::Enabled),
            _ => None,
        }
    }
}

/// Granularity a lifecycle rule set is scoped to.
///
/// Scope is immutable after creation. Omitted scope retains title behavior.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleRuleSubjectKind {
    #[default]
    Title,
    Season,
    Episode,
}

impl LifecycleRuleSubjectKind {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Season => "season",
            Self::Episode => "episode",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "title" => Some(Self::Title),
            "season" => Some(Self::Season),
            "episode" => Some(Self::Episode),
            _ => None,
        }
    }
}

/// A user-authored lifecycle rule set: identity, scope, and evaluation state.
///
/// The matcher and the action it authorizes live on
/// [`LifecycleRuleRevision`], never here, so changing what a rule *does*
/// always produces a new revision.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleRuleSet {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Disabled, dry run, or enabled. Whether the rule evaluates, acts, or
    /// may run a step that deletes is derived from this, never stored apart
    /// from it.
    #[serde(default)]
    pub state: LifecycleRuleState,
    /// The rule was enabled when its source or libraries last changed (or a
    /// compatibility migration widened what it can match), so it dropped to
    /// dry run and must be reviewed and enabled again. Any state change
    /// clears it.
    #[serde(default)]
    pub edited_since_enabled: bool,
    /// The revision the operator confirmed the candidate count for when
    /// enabling this rule while its actions could delete. A step that deletes
    /// runs only while this names the revision in force. `None` otherwise.
    #[serde(default)]
    pub destructive_confirmed_revision: Option<i64>,
    /// Libraries this rule is confined to. Empty means every library.
    pub library_ids: Vec<String>,
    /// Shipped with Scryer: its name, matcher and action are fixed and it
    /// cannot be deleted. Its state, grace period and libraries stay editable.
    #[serde(default)]
    pub system_owned: bool,
    /// Revision number of the matcher currently in force.
    pub current_revision_number: i64,
    /// When the rule evaluates and then acts on what it decided. `Manual`
    /// runs it only on request.
    #[serde(default = "default_lifecycle_rule_schedule")]
    pub schedule: ScriptSchedule,
    /// The most titles (subjects) the rule acts on in one fire, scheduled or
    /// manual. `None` is no limit; a rule that can delete always has one.
    /// Titles past it wait for the next fire.
    #[serde(default)]
    pub max_titles_per_run: Option<u32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The `max_titles_per_run` the shipped expired-request-leases rule carries:
/// the ten titles per fire it acted on before rules carried a maximum.
pub const SYSTEM_LIFECYCLE_RULE_MAX_TITLES_PER_RUN: u32 = 10;

/// Seconds between runs of a lifecycle rule that has no schedule of its
/// own, matching the cadence of the instance-wide evaluation job.
pub const DEFAULT_LIFECYCLE_RULE_INTERVAL_SECONDS: i64 = 8 * 60 * 60;

/// The schedule a lifecycle rule runs on until its author picks one.
pub fn default_lifecycle_rule_schedule() -> ScriptSchedule {
    ScriptSchedule::Interval {
        every_seconds: DEFAULT_LIFECYCLE_RULE_INTERVAL_SECONDS,
    }
}

impl LifecycleRuleSet {
    /// Whether the evaluator runs this rule at all.
    pub fn evaluates(&self) -> bool {
        self.state != LifecycleRuleState::Disabled
    }

    /// Whether this rule may run a step that deletes: it is enabled and the
    /// operator confirmed the candidate count for the revision in force.
    pub fn destructive_confirmed(&self) -> bool {
        self.state == LifecycleRuleState::Enabled
            && self.destructive_confirmed_revision == Some(self.current_revision_number)
    }

    /// What a source or scope edit does to the rule's state: an enabled rule
    /// drops to dry run and is flagged for review, and any deletion
    /// confirmation is cleared.
    pub fn disarm_after_edit(&mut self) {
        if self.state == LifecycleRuleState::Enabled {
            self.state = LifecycleRuleState::DryRun;
            self.edited_since_enabled = true;
        }
        self.destructive_confirmed_revision = None;
    }
}

/// The rule configuration an operator reviewed before arming deletion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifecycleRuleArmingConfirmation {
    pub revision_number: i64,
    pub library_ids: Vec<String>,
}

impl From<&LifecycleRuleSet> for LifecycleRuleArmingConfirmation {
    fn from(rule: &LifecycleRuleSet) -> Self {
        Self {
            revision_number: rule.current_revision_number,
            library_ids: rule.library_ids.clone(),
        }
    }
}

impl LifecycleRuleArmingConfirmation {
    pub fn matches(&self, rule: &LifecycleRuleSet) -> bool {
        self.revision_number == rule.current_revision_number
            && self
                .library_ids
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                == rule
                    .library_ids
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
    }
}

/// One immutable revision of a lifecycle rule set's source and the actions it
/// declares.
///
/// Revisions are append-only: editing the matcher writes revision N+1 and
/// repoints the rule set, so a candidate can always be attributed to the exact
/// source and action that produced it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleRuleRevision {
    pub id: String,
    pub rule_set_id: String,
    pub revision_number: i64,
    /// Rego source with the package declaration already rewritten to the
    /// system-assigned rule ID.
    pub rego_source: String,
    /// Serialized declared actions: the action heads the revision's source
    /// defines. Stored as JSON because the action vocabulary lives in the
    /// application layer; callers deserialize it at that boundary rather than
    /// passing the raw text around.
    pub declared_actions_json: String,
    pub grace_days: i64,
    pub source_content_hash: String,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
    /// The simple builder's document for this revision's source, as canonical
    /// JSON text, or `None` when the source was written by hand.
    #[serde(default)]
    pub builder_model_json: Option<String>,
}

/// Lifecycle state of one lifecycle candidate.
///
/// The whole enum is pinned here, storage strings included. Evaluation writes
/// [`Self::Observing`], [`Self::Canceled`] and [`Self::Excluded`]; execution
/// writes the rest.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleCandidateState {
    /// Matching, grace clock running. The only state a first match creates.
    #[default]
    Observing,
    /// Grace elapsed and effect arming permits action; awaiting the handler.
    PendingAction,
    /// Eligible to execute now.
    Due,
    /// An action lease is held for this candidate.
    Executing,
    /// The action completed.
    Succeeded,
    /// The action failed terminally.
    Failed,
    /// The subject stopped matching, or its revision was superseded.
    Canceled,
    /// An exclusion covers the subject.
    Excluded,
    /// A safety precondition refused the action.
    Blocked,
}

impl LifecycleCandidateState {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Observing => "observing",
            Self::PendingAction => "pending_action",
            Self::Due => "due",
            Self::Executing => "executing",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
            Self::Excluded => "excluded",
            Self::Blocked => "blocked",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "observing" => Some(Self::Observing),
            "pending_action" => Some(Self::PendingAction),
            "due" => Some(Self::Due),
            "executing" => Some(Self::Executing),
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            "canceled" => Some(Self::Canceled),
            "excluded" => Some(Self::Excluded),
            "blocked" => Some(Self::Blocked),
            _ => None,
        }
    }

    /// A terminal candidate is finished: nothing re-opens it, and a later match
    /// starts a new candidate with the next match generation instead. The set
    /// is duplicated as a literal list in the `lifecycle_candidates` partial
    /// unique index, which is what enforces one active candidate per
    /// (rule, title); [`LIFECYCLE_TERMINAL_CANDIDATE_STATES`] is the storage
    /// form of the same set.
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::Canceled | Self::Excluded
        )
    }
}

/// Storage strings of every terminal candidate state, in the order the
/// migration's partial unique index lists them.
pub const LIFECYCLE_TERMINAL_CANDIDATE_STATES: [&str; 4] =
    ["succeeded", "failed", "canceled", "excluded"];

/// Durable membership of one subject in one lifecycle rule set.
///
/// `first_matched_at` is the grace clock's origin and is never rewritten while
/// the candidate is active: a repeat match advances `last_matched_at` only.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleCandidate {
    pub id: String,
    pub rule_set_id: String,
    /// Revision in force when the candidate was created. A candidate whose
    /// revision no longer matches the rule set's current revision is superseded.
    pub revision_number: i64,
    pub source_content_hash: String,
    pub title_id: String,
    pub library_id: String,
    pub facet: String,
    pub subject_kind: String,
    /// Title, collection, or episode ID, according to `subject_kind`.
    pub subject_id: String,
    /// Which evaluation of the title this candidate belongs to, as
    /// [`LifecycleEvaluationKey::as_stored`] writes it. Empty for the main
    /// quality profile, which is also the only evaluation of a title with no
    /// added quality profile.
    #[serde(default)]
    pub profile_slot: String,
    /// Increments per (rule, subject kind, subject ID) for each fresh candidate, so
    /// a cancel-then-rematch is distinguishable from a continuing membership.
    pub match_generation: i64,
    pub state: LifecycleCandidateState,
    pub state_reason: String,
    /// The underlying code behind `state_reason`, when the step or check that
    /// set it was refused for a coded reason of its own, such as the location
    /// planner's refusal behind `move_refused`. Cleared whenever the state
    /// reason changes.
    #[serde(default)]
    pub state_cause_code: Option<String>,
    pub reason_codes: Vec<String>,
    /// Action the revision authorizes, as its stored catalog wire name. The
    /// closed action enum lives in the application layer, so the domain row
    /// carries the string the revision's spec serialized to.
    pub action_kind: String,
    /// What the rule decided for this subject when it last matched, as the
    /// stored JSON of its decided actions. Null on candidates written before
    /// rules declared their own actions.
    pub decided_actions_json: Option<String>,
    /// An action the same rule decided, in its latest evaluation of the
    /// title, for a subject enclosing or inside this one that cannot be
    /// applied together with this candidate's own. While set, the candidate
    /// is held with `actions_conflict` and acts on nothing.
    #[serde(default)]
    pub actions_conflict: Option<LifecycleActionsConflict>,
    pub grace_days: i64,
    pub first_matched_at: DateTime<Utc>,
    pub last_matched_at: DateTime<Utc>,
    /// `first_matched_at + grace_days`, materialized so due selection is a
    /// column comparison rather than arithmetic over two columns.
    pub due_at: DateTime<Utc>,
    pub last_evaluated_at: DateTime<Utc>,
    /// Set while the latest evaluation could not decide (unknown fact or a
    /// per-title evaluation error), cleared by the next confirmed match.
    pub held_since: Option<DateTime<Utc>>,
    /// Failed execution attempts for the current match generation. Bounded by
    /// the action handler; reset implicitly because a new match starts a new
    /// candidate row.
    pub action_attempts: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One head a candidate decided and the head the same rule decided for an
/// enclosing or contained subject of the same title that cannot be applied
/// with it, such as a title's `monitor` against a season's
/// `delete_season_files`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleActionsConflict {
    /// This candidate's own head, by its Rego rule name.
    pub head: String,
    /// The other subject's kind: `title`, `season` or `episode`.
    pub other_subject_kind: String,
    pub other_subject_id: String,
    /// The other subject's head, by its Rego rule name.
    pub other_head: String,
}

/// A subject a lifecycle rule must never act on.
///
/// `rule_set_id` is `None` for a global exclusion, which covers the subject for
/// every rule. Exclusions are honored from the first shadow evaluation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleRuleExclusion {
    pub id: String,
    /// `None` means the exclusion is global.
    pub rule_set_id: Option<String>,
    pub title_id: String,
    pub subject_kind: LifecycleRuleSubjectKind,
    pub subject_id: String,
    pub reason: String,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Status of one recorded evaluation run.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleEvaluationRunStatus {
    /// Started and not yet finished. A row left in this state is the trace of
    /// a run that was interrupted.
    #[default]
    Running,
    Succeeded,
    Failed,
}

impl LifecycleEvaluationRunStatus {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "running" => Some(Self::Running),
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// One rule set's pass through one evaluation job run.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleEvaluationRun {
    pub id: String,
    pub rule_set_id: String,
    pub revision_number: i64,
    pub source_content_hash: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub status: LifecycleEvaluationRunStatus,
    pub evaluated_count: i64,
    pub matched_count: i64,
    pub no_match_count: i64,
    pub unknown_count: i64,
    pub error_count: i64,
    pub canceled_candidates: i64,
    pub superseded_candidates: i64,
    pub duration_ms: Option<i64>,
    pub error: Option<String>,
}

/// Outcome of one action-handler attempt on one candidate.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleActionRunStatus {
    /// Started and not yet finished; a row left here traces an interruption.
    #[default]
    Running,
    Succeeded,
    /// The postcondition already held, so no mutation was performed.
    AlreadySatisfied,
    Failed,
    /// A safety precondition refused the attempt; `hold_reason` says which.
    Held,
}

impl LifecycleActionRunStatus {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::AlreadySatisfied => "already_satisfied",
            Self::Failed => "failed",
            Self::Held => "held",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "running" => Some(Self::Running),
            "succeeded" => Some(Self::Succeeded),
            "already_satisfied" => Some(Self::AlreadySatisfied),
            "failed" => Some(Self::Failed),
            "held" => Some(Self::Held),
            _ => None,
        }
    }
}

/// One recorded action-handler attempt, holds included, so the executed (or
/// refused) history of a candidate is append-only evidence.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleActionRun {
    pub id: String,
    pub candidate_id: String,
    pub rule_set_id: String,
    pub revision_number: i64,
    pub title_id: String,
    pub subject_kind: String,
    pub subject_id: String,
    /// The candidate's evaluation key, copied from it.
    #[serde(default)]
    pub profile_slot: String,
    /// Catalog wire name of the action, as stored on the candidate.
    pub action_kind: String,
    pub match_generation: i64,
    /// Stable across retries of the same candidate generation and action;
    /// `attempt` distinguishes retries.
    pub idempotency_key: String,
    pub attempt: i64,
    pub status: LifecycleActionRunStatus,
    pub hold_reason: Option<String>,
    pub error: Option<String>,
    /// The underlying code behind `hold_reason` or `error`, when the refusal
    /// or failure carried one of its own.
    #[serde(default)]
    pub cause_code: Option<String>,
    /// Versioned JSON evidence (preview fingerprints, profile ids, …).
    pub detail: String,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// One stable step coordinate inside a versioned lifecycle action sequence.
///
/// A candidate generation and revision identify the rule decision; `step_id`
/// identifies one user-authored operation within that immutable decision. The
/// key intentionally does not contain an attempt number: retries update the
/// same durable intent and increment its attempt counter rather than creating
/// another logical request.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LifecycleActionStepKey {
    pub candidate_id: String,
    pub match_generation: i64,
    pub revision_number: i64,
    pub step_id: String,
}

impl LifecycleActionStepKey {
    /// Stable logical identity shared by a step and any durable job receipt it
    /// creates. It is deliberately human-inspectable while the content hash
    /// remains a separate revision-bound verification value.
    pub fn logical_request_key(&self) -> String {
        format!(
            "maintenance-sequence:{}:{}:{}:{}",
            self.candidate_id, self.match_generation, self.revision_number, self.step_id
        )
    }
}

/// State of the durable intent for one lifecycle sequence step.
///
/// `Held` is not a failed attempt and must never consume retry budget. A
/// `Skipped` step has reached its policy-defined no-op postcondition, such as a
/// conditional search after an unchanged quality profile.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleActionStepState {
    #[default]
    Pending,
    Running,
    Succeeded,
    AlreadySatisfied,
    Skipped,
    Held,
    Failed,
}

impl LifecycleActionStepState {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::AlreadySatisfied => "already_satisfied",
            Self::Skipped => "skipped",
            Self::Held => "held",
            Self::Failed => "failed",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "running" => Some(Self::Running),
            "succeeded" => Some(Self::Succeeded),
            "already_satisfied" => Some(Self::AlreadySatisfied),
            "skipped" => Some(Self::Skipped),
            "held" => Some(Self::Held),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    pub const fn is_success_class(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::AlreadySatisfied | Self::Skipped
        )
    }

    /// A completed sequence may advance past only these states. Holds and
    /// failures remain resumable at the step level until executor policy
    /// reaches a terminal candidate outcome.
    pub const fn is_completion_success(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::AlreadySatisfied | Self::Skipped
        )
    }

    /// The current attempt has returned a result. This differs from sequence
    /// completion: a held or failed attempt may be retried with a new attempt
    /// record under the same stable step key.
    pub const fn is_attempt_finished(self) -> bool {
        self.is_completion_success() || matches!(self, Self::Held | Self::Failed)
    }
}

/// Persisted, mutation-safe evidence for one sequence step.
///
/// The JSON fields are versioned evidence, never configuration parameters:
/// configuration is the closed typed sequence stored on the revision. Writing
/// this evidence before a mutation lets recovery reason about the exact target,
/// observed before-state, and provenance without reconstructing either from a
/// later catalog read.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleActionStepRun {
    pub key: LifecycleActionStepKey,
    pub rule_set_id: String,
    pub title_id: String,
    pub subject_kind: String,
    pub subject_id: String,
    pub sequence_content_hash: String,
    pub step_kind: String,
    pub intent_json: String,
    pub before_state_json: String,
    pub target_identity_json: String,
    pub provenance_json: String,
    pub state: LifecycleActionStepState,
    /// Reservation count for mutations. Holds do not advance it.
    pub attempt: i64,
    pub lease_id: Option<String>,
    pub lease_expires_at: Option<DateTime<Utc>>,
    pub hold_reason: Option<String>,
    pub error: Option<String>,
    /// The underlying code behind `hold_reason` or `error`, when the refusal
    /// or failure carried one of its own, such as the location planner's
    /// `stale_plan` behind `move_refused`.
    #[serde(default)]
    pub cause_code: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

/// Immutable evidence for one attempt beneath a stable sequence step.
///
/// The mutable [`LifecycleActionStepRun`] is the coordinator's current
/// checkpoint. This row preserves failed and reconciled job attempts so a
/// later retry cannot overwrite the evidence that led to it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleActionStepAttempt {
    pub id: String,
    pub key: LifecycleActionStepKey,
    pub attempt: i64,
    pub state: LifecycleActionStepState,
    pub intent_json: String,
    pub before_state_json: String,
    pub target_identity_json: String,
    pub provenance_json: String,
    pub hold_reason: Option<String>,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A versioned receipt for an operation that outlives the action worker.
///
/// `Accepted` means a real durable job was created for `job_run_id`; it is not
/// a speculative dispatch intent. The receipt intentionally has no foreign key
/// to job history because action evidence must survive ordinary job pruning.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleActionJobReceiptState {
    #[default]
    Dispatching,
    Accepted,
    Completed,
    Failed,
    /// Reconciliation cannot prove whether an external job completed. Workers
    /// hold here and never submit another request blindly.
    Unknown,
}

impl LifecycleActionJobReceiptState {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Dispatching => "dispatching",
            Self::Accepted => "accepted",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "dispatching" => Some(Self::Dispatching),
            "accepted" => Some(Self::Accepted),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

pub const LIFECYCLE_ACTION_JOB_RECEIPT_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleActionJobReceipt {
    pub schema_version: u32,
    pub key: LifecycleActionStepKey,
    /// Retryable completed-job policies use a new dispatch attempt while
    /// retaining this step key as their logical identity.
    pub dispatch_attempt: i64,
    pub logical_request_key: String,
    pub request_hash: String,
    pub job_run_id: Option<String>,
    pub state: LifecycleActionJobReceiptState,
    pub reconciliation_evidence_json: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LifecycleActionJobReceipt {
    pub fn validate_schema(&self) -> Result<(), LifecycleActionJobReceiptError> {
        if self.schema_version != LIFECYCLE_ACTION_JOB_RECEIPT_SCHEMA_VERSION {
            return Err(LifecycleActionJobReceiptError::UnsupportedSchemaVersion {
                found: self.schema_version,
                expected: LIFECYCLE_ACTION_JOB_RECEIPT_SCHEMA_VERSION,
            });
        }
        if self.dispatch_attempt <= 0 {
            return Err(LifecycleActionJobReceiptError::InvalidDispatchAttempt);
        }
        if self.logical_request_key != self.key.logical_request_key() {
            return Err(LifecycleActionJobReceiptError::LogicalRequestKeyMismatch);
        }
        if self.request_hash.trim().is_empty() {
            return Err(LifecycleActionJobReceiptError::MissingRequestHash);
        }
        if matches!(
            self.state,
            LifecycleActionJobReceiptState::Accepted | LifecycleActionJobReceiptState::Completed
        ) && self
            .job_run_id
            .as_deref()
            .is_none_or(|job_run_id| job_run_id.trim().is_empty())
        {
            return Err(LifecycleActionJobReceiptError::AcceptedWithoutJobRun);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum LifecycleActionJobReceiptError {
    #[error(
        "lifecycle action job receipt schema version {found} is unsupported; expected {expected}"
    )]
    UnsupportedSchemaVersion { found: u32, expected: u32 },
    #[error("lifecycle action job receipt dispatch attempt must be positive")]
    InvalidDispatchAttempt,
    #[error("lifecycle action job receipt logical request key does not match its step key")]
    LogicalRequestKeyMismatch,
    #[error("lifecycle action job receipt request hash is missing")]
    MissingRequestHash,
    #[error("an accepted lifecycle action job receipt must name a real job run")]
    AcceptedWithoutJobRun,
}

/// The terminal outcome that latches a continuous sequence membership.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleSequenceTerminalOutcome {
    Succeeded,
    Failed,
}

impl LifecycleSequenceTerminalOutcome {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// Durable terminal-membership evidence for a v2 action sequence.
///
/// A candidate can become terminal while its rule still matches. This marker
/// keeps that continuous membership from being admitted again until a raw,
/// confirmed no-match releases it. Failed markers are intentional: otherwise a
/// permanently failing sequence would reset its retry budget by creating a new
/// generation on every evaluator pass.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleSequenceTerminalMembership {
    pub id: String,
    pub candidate_id: String,
    pub rule_set_id: String,
    pub revision_number: i64,
    pub source_content_hash: String,
    pub title_id: String,
    pub subject_kind: String,
    pub subject_id: String,
    /// The candidate's evaluation key, copied from it.
    #[serde(default)]
    pub profile_slot: String,
    pub match_generation: i64,
    pub sequence_content_hash: String,
    pub outcome: LifecycleSequenceTerminalOutcome,
    /// The complete ordered step-id list of the immutable sequence.
    pub expected_step_ids: Vec<String>,
    /// Completed step ids up to the terminal outcome, including a failed final
    /// step when `outcome` is `Failed`.
    pub completed_step_ids: Vec<String>,
    pub terminal_step_id: Option<String>,
    pub created_at: DateTime<Utc>,
    /// `None` means the same continuous membership remains latched.
    pub released_at: Option<DateTime<Utc>>,
}

/// A user-authored request rule set: identity, scope, and evaluation state.
///
/// The matcher lives on [`RequestRuleRevision`], never here, so changing what a
/// rule decides always produces a new revision.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RequestRuleSet {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Whether the rule set takes part in deciding requests. A disabled rule
    /// set is not loaded and casts no vote.
    pub enabled: bool,
    /// Libraries this rule is confined to. Empty means every library.
    pub library_ids: Vec<String>,
    /// Revision number of the matcher currently in force.
    pub current_revision_number: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One immutable revision of a request rule set's matcher.
///
/// Revisions are append-only, exactly as lifecycle revisions are: editing the
/// matcher writes revision N+1 and repoints the rule set, so a decision can
/// always be attributed to the exact source that produced it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RequestRuleRevision {
    pub id: String,
    pub rule_set_id: String,
    pub revision_number: i64,
    /// Rego source with the package declaration already rewritten to the
    /// system-assigned rule ID.
    pub rego_source: String,
    pub source_content_hash: String,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// What a request evaluation concluded.
///
/// [`Self::ManualReview`] is the default so that an outcome this build cannot
/// interpret never reads back as an approval or a denial.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RequestDecisionOutcome {
    AutoApprove,
    #[default]
    ManualReview,
    Deny,
}

impl RequestDecisionOutcome {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::AutoApprove => "auto_approve",
            Self::ManualReview => "manual_review",
            Self::Deny => "deny",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "auto_approve" => Some(Self::AutoApprove),
            "manual_review" => Some(Self::ManualReview),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

/// The durable trace of one request evaluation. It outlives the rules that
/// made it.
///
/// `policy_outcome` (what the rules said) and `effective_outcome` (what the
/// instance acted on) are separate columns because a fallback can make them
/// disagree.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RequestRuleDecisionRecord {
    pub id: String,
    /// The media request this decision belongs to. Not a foreign key: a
    /// pre-flight decision is recorded before any request row exists.
    pub request_id: String,
    pub evaluated_at: DateTime<Utc>,
    pub effective_outcome: RequestDecisionOutcome,
    pub policy_outcome: RequestDecisionOutcome,
    /// Why the decision fell back rather than following a rule vote
    /// (`no_rule_matched`, `held`, `error`, …). `None` when a rule decided.
    pub fallback_reason: Option<String>,
    /// Serialized per-rule votes, reasons, and rule ids. JSON because the vote
    /// shape belongs to the application layer.
    pub votes_json: String,
    /// Tags the rules emitted, in the order the arbitration produced them.
    pub tags: Vec<String>,
    /// Serialized shaping the rules set: each agreed value with its rule set,
    /// the heads they disagreed on or that could not apply, and the
    /// notifications. JSON for the same reason as `votes_json`. `None` when
    /// no rule set any.
    pub shaping_json: Option<String>,
    /// Hash of the bounded input document, so a decision can be compared
    /// against the data it was made on.
    pub input_hash: String,
    pub input_schema_version: i64,
    pub created_at: DateTime<Utc>,
}

/// What produced a lifecycle claim (plan 0003 §5).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleClaimProducer {
    /// A finite lease approved on a media request.
    #[default]
    RequestLease,
}

impl LifecycleClaimProducer {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::RequestLease => "request_lease",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "request_lease" => Some(Self::RequestLease),
            _ => None,
        }
    }
}

/// What a lifecycle claim is (plan 0003 §5).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleClaimKind {
    /// A time to delete, `expires_at`, which starts running at first import.
    #[default]
    RetainUntil,
}

impl LifecycleClaimKind {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::RetainUntil => "retain_until",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "retain_until" => Some(Self::RetainUntil),
            _ => None,
        }
    }
}

/// Lifecycle state of one claim (plan 0003 §5).
///
/// The terminal states are history, and only [`Self::Dormant`] and
/// [`Self::Active`] are live.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleClaimState {
    /// Created but not yet started: the title has never imported.
    #[default]
    Dormant,
    /// Running; `expires_at` is set for a retention claim.
    Active,
    /// The retention window elapsed.
    Expired,
    /// Withdrawn before it ran out (request canceled, title deleted, admin).
    Released,
    /// Ended by an administrator keeping the title permanently, which leaves
    /// it with no expiry.
    Converted,
}

impl LifecycleClaimState {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Dormant => "dormant",
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Released => "released",
            Self::Converted => "converted",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "dormant" => Some(Self::Dormant),
            "active" => Some(Self::Active),
            "expired" => Some(Self::Expired),
            "released" => Some(Self::Released),
            "converted" => Some(Self::Converted),
            _ => None,
        }
    }

    /// A live claim holds every destructive lifecycle action on its title
    /// (spec 0003 FR-042). A dormant claim counts: the title simply has not
    /// imported yet, and deleting it would destroy the very thing the claim was
    /// created to protect.
    pub const fn is_live(self) -> bool {
        matches!(self, Self::Dormant | Self::Active)
    }
}

/// Storage form of the live claim states. Duplicated as a literal list in the
/// `lifecycle_claims` partial unique index, which is what enforces one live
/// claim per (producer, producer_ref).
pub const LIFECYCLE_CLAIM_LIVE_STATES: [&str; 2] = [
    LifecycleClaimState::Dormant.as_storage_str(),
    LifecycleClaimState::Active.as_storage_str(),
];

/// A hold on a title's lifecycle: a request lease, a permanent keep, or an
/// operator pin (plan 0003 §5, spec 0003 FR-041…FR-044).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifecycleClaim {
    pub id: String,
    pub title_id: String,
    pub library_id: String,
    pub producer: LifecycleClaimProducer,
    /// The producing media request's id, for a request-produced claim. `None`
    /// for an operator pin, which has nothing upstream to release against.
    pub producer_ref: Option<String>,
    pub kind: LifecycleClaimKind,
    pub state: LifecycleClaimState,
    /// Requested window for a retention claim; `None` for a keep.
    pub duration_days: Option<i64>,
    /// When the claim started running — the title's first import.
    pub starts_at: Option<DateTime<Utc>>,
    /// `starts_at + duration_days` once activated; `None` while dormant and for
    /// keeps.
    pub expires_at: Option<DateTime<Utc>>,
    pub created_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Why the claim was released or converted. Kept as history, never cleared.
    pub released_reason: Option<String>,
}

impl LifecycleClaim {
    /// See [`LifecycleClaimState::is_live`].
    pub const fn is_live(&self) -> bool {
        self.state.is_live()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UserAccountKind {
    #[default]
    Local,
    ExternalAutoProvisioned,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserLoginStatus {
    #[default]
    Enabled,
    Disabled,
}

impl UserLoginStatus {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Enabled => "active",
            Self::Disabled => "disabled",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Enabled),
            "disabled" => Some(Self::Disabled),
            _ => None,
        }
    }

    pub const fn is_enabled(self) -> bool {
        matches!(self, Self::Enabled)
    }
}

impl UserAccountKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::ExternalAutoProvisioned => "external_auto_provisioned",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "local" => Some(Self::Local),
            "external_auto_provisioned" => Some(Self::ExternalAutoProvisioned),
            _ => None,
        }
    }

    pub fn allows_local_credentials(&self) -> bool {
        matches!(self, Self::Local)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: Option<String>,
    #[serde(default)]
    pub password_change_required: bool,
    #[serde(default)]
    pub account_kind: UserAccountKind,
    #[serde(default)]
    pub authorization: UserAuthorization,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MediaServerProvider {
    Jellyfin,
    Plex,
    Emby,
}

impl MediaServerProvider {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Jellyfin => "jellyfin",
            Self::Plex => "plex",
            Self::Emby => "emby",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "jellyfin" => Some(Self::Jellyfin),
            "plex" => Some(Self::Plex),
            "emby" => Some(Self::Emby),
            _ => None,
        }
    }

    pub fn supports_external_auth(&self) -> bool {
        matches!(self, Self::Jellyfin | Self::Plex | Self::Emby)
    }

    /// Whether the server keeps per-user favourites. Plex has none.
    pub fn has_favorites(&self) -> bool {
        matches!(self, Self::Jellyfin | Self::Emby)
    }

    pub fn external_account_provider(&self) -> Option<ExternalAccountProvider> {
        match self {
            Self::Jellyfin => Some(ExternalAccountProvider::Jellyfin),
            Self::Plex => Some(ExternalAccountProvider::Plex),
            Self::Emby => Some(ExternalAccountProvider::Emby),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaServerPathMapping {
    pub source_path: String,
    pub destination_path: String,
    pub sort_order: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaServerDefaultLibraryGrant {
    pub library_id: String,
    pub permissions: LibraryPermissionMask,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaServerConnection {
    pub id: String,
    pub provider: MediaServerProvider,
    pub display_name: String,
    pub base_url: String,
    /// Browser-facing server URL used only for playback deep links.
    #[serde(default)]
    pub external_url: Option<String>,
    pub enabled: bool,
    pub login_enabled: bool,
    pub linking_enabled: bool,
    pub auto_add_enabled: bool,
    pub default_app_permissions: AppPermissionMask,
    pub default_library_grants: Vec<MediaServerDefaultLibraryGrant>,
    pub machine_id: Option<String>,
    #[serde(default, skip_serializing)]
    pub api_key: Option<String>,
    pub emby_server_id: Option<String>,
    pub emby_connect_enabled: bool,
    /// A Jellyfin connection whose server is Silo: the address of Silo's
    /// native API, which the Jellyfin-compatible address does not lead to.
    #[serde(default)]
    pub silo_api_url: Option<String>,
    /// The server identity Silo reported at `silo_api_url` when the
    /// connection was last saved or tested; `None` when it was not detected.
    #[serde(default)]
    pub silo_server_id: Option<String>,
    pub path_mappings: Vec<MediaServerPathMapping>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl std::fmt::Debug for MediaServerConnection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MediaServerConnection")
            .field("id", &self.id)
            .field("provider", &self.provider)
            .field("display_name", &self.display_name)
            .field("base_url", &self.base_url)
            .field("external_url", &self.external_url)
            .field("enabled", &self.enabled)
            .field("login_enabled", &self.login_enabled)
            .field("linking_enabled", &self.linking_enabled)
            .field("auto_add_enabled", &self.auto_add_enabled)
            .field("default_app_permissions", &self.default_app_permissions)
            .field("default_library_grants", &self.default_library_grants)
            .field("machine_id", &self.machine_id)
            .field("api_key", &self.api_key.as_ref().map(|_| "[REDACTED]"))
            .field("emby_server_id", &self.emby_server_id)
            .field("emby_connect_enabled", &self.emby_connect_enabled)
            .field("silo_api_url", &self.silo_api_url)
            .field("silo_server_id", &self.silo_server_id)
            .field("path_mappings", &self.path_mappings)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

impl MediaServerConnection {
    /// Whether this Jellyfin connection's server was detected as Silo, so
    /// Silo's native API serves the calls Jellyfin's cannot.
    pub fn is_silo(&self) -> bool {
        self.provider == MediaServerProvider::Jellyfin
            && self.silo_server_id.is_some()
            && self.silo_api_url.is_some()
    }

    pub fn api_key_present(&self) -> bool {
        self.api_key
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MediaServerPlaybackEntityKind {
    Title,
    Episode,
    /// A season, keyed by its collection id. Seasons have no playback link
    /// or signal of their own; the row only names the provider's item.
    Season,
}

impl MediaServerPlaybackEntityKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Episode => "episode",
            Self::Season => "season",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "title" => Some(Self::Title),
            "episode" => Some(Self::Episode),
            "season" => Some(Self::Season),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaServerPlaybackItem {
    pub connection_id: String,
    pub entity_kind: MediaServerPlaybackEntityKind,
    pub entity_id: String,
    pub provider_item_id: String,
    pub last_seen_at: DateTime<Utc>,
}

// ── Media-server watch signals ──────────────────────────────────────────────

/// What a watch signal is about.
///
/// Plays are recorded per movie and per episode only: a series-level
/// "watched" is an aggregate over its episodes, and storing it would create a
/// second answer that the next sweep could contradict.
///
/// `Series` and `Season` exist for favourites alone. Jellyfin and Emby let a
/// person favourite a whole series or one season, and that mark lives on the
/// series or season item, not on any episode, so it has nowhere else to be
/// stored. A row of either kind is never a play.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MediaServerSignalKind {
    #[default]
    Movie,
    Episode,
    Series,
    Season,
}

impl MediaServerSignalKind {
    pub const fn as_storage_str(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Episode => "episode",
            Self::Series => "series",
            Self::Season => "season",
        }
    }

    pub fn parse_storage(value: &str) -> Option<Self> {
        match value {
            "movie" => Some(Self::Movie),
            "episode" => Some(Self::Episode),
            "series" => Some(Self::Series),
            "season" => Some(Self::Season),
            _ => None,
        }
    }

    /// Whether the item belongs to a series: its title is found through the
    /// series' external ids rather than its own.
    pub const fn is_within_series(self) -> bool {
        matches!(self, Self::Episode | Self::Season)
    }
}

/// One normalized per-user, per-subject observation, as the sync job is about
/// to write it.
///
/// The identity fields the row is keyed by — `connection_id` and
/// `external_user_id` — are not here: they are the arguments of the write, so a
/// batch cannot accidentally mix two participants into one replace.
///
/// `scryer_title_id` and `scryer_episode_id` are `None` for an observation that
/// mapping could not attribute to Scryer media. That row is still written:
/// identity-mapping rule 4 retains unmatched observations rather than guessing
/// a subject for them.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewUserMediaSignal {
    pub provider: MediaServerProvider,
    /// Denormalized from the linked account at sync time. `None` when the
    /// provider identity is not linked to a Scryer user.
    pub scryer_user_id: Option<String>,
    pub provider_item_id: String,
    pub kind: MediaServerSignalKind,
    pub scryer_title_id: Option<String>,
    pub scryer_episode_id: Option<String>,
    /// The provider's season number, for a season or an episode. It places a
    /// season favourite, which has no episode id, and an episode, on the
    /// season subject a rule is asked about.
    pub season_number: Option<i64>,
    pub played: bool,
    pub play_count: i64,
    pub last_played_at: Option<DateTime<Utc>>,
    /// The person marked the item as a favourite on the server. An intent
    /// signal beside the played state; always `false` for Plex, which has no
    /// favourite. A favourite nobody played is stored too, unplayed.
    pub is_favorite: bool,
    pub observed_at: DateTime<Utc>,
}

/// A stored watch signal, as read back.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserMediaSignal {
    pub id: String,
    pub connection_id: String,
    pub provider: MediaServerProvider,
    pub external_user_id: String,
    pub scryer_user_id: Option<String>,
    pub provider_item_id: String,
    pub kind: MediaServerSignalKind,
    pub scryer_title_id: Option<String>,
    pub scryer_episode_id: Option<String>,
    pub season_number: Option<i64>,
    pub played: bool,
    pub play_count: i64,
    pub last_played_at: Option<DateTime<Utc>>,
    pub is_favorite: bool,
    pub observed_at: DateTime<Utc>,
    /// Sweep that wrote this row. Rows from older generations for the same
    /// participant are deleted by the next successful sweep, which is how an
    /// item leaving the provider's played set stops being reported as played.
    pub sync_generation: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Per-connection signal-sync health.
///
/// `last_error` is the operator-facing reason the newest sweep failed; it is
/// cleared on the next success. `enabled` is the connection's state as of that
/// sweep, so "no signals" can be told apart from "connection turned off".
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaServerSignalSyncState {
    pub connection_id: String,
    pub provider: MediaServerProvider,
    pub enabled: bool,
    pub last_started_at: Option<DateTime<Utc>>,
    pub last_success_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    /// Stable reason code for `last_error`, from
    /// `scryer_application::media_server_signals::reasons`. `None` on rows
    /// written before codes were stored, and whenever `last_error` is `None`.
    pub last_error_code: Option<String>,
    pub participant_count: i64,
    pub signal_count: i64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ExternalAccountProvider {
    Plex,
    Jellyfin,
    Emby,
    /// The single sign-on provider (OpenID Connect).
    Oidc,
}

impl ExternalAccountProvider {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Plex => "plex",
            Self::Jellyfin => "jellyfin",
            Self::Emby => "emby",
            Self::Oidc => "oidc",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "plex" => Some(Self::Plex),
            "jellyfin" => Some(Self::Jellyfin),
            "emby" => Some(Self::Emby),
            "oidc" => Some(Self::Oidc),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ExternalAccountStatus {
    PendingClaim,
    Active,
    Disabled,
}

impl ExternalAccountStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PendingClaim => "pending_claim",
            Self::Active => "active",
            Self::Disabled => "disabled",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "pending_claim" => Some(Self::PendingClaim),
            "active" => Some(Self::Active),
            "disabled" => Some(Self::Disabled),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserExternalAccount {
    pub id: String,
    pub user_id: String,
    pub provider: ExternalAccountProvider,
    /// Where the account lives: the media server connection, or for
    /// [`ExternalAccountProvider::Oidc`] the single sign-on provider.
    pub connection_id: String,
    pub external_user_id: Option<String>,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub status: ExternalAccountStatus,
    pub verified_at: Option<DateTime<Utc>>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl UserExternalAccount {
    pub fn pending_claim(
        user_id: impl Into<String>,
        provider: ExternalAccountProvider,
        connection_id: impl Into<String>,
        external_user_id: Option<String>,
        username: impl Into<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Id::new().0,
            user_id: user_id.into(),
            provider,
            connection_id: connection_id.into(),
            external_user_id,
            username: username.into(),
            display_name: None,
            avatar_url: None,
            status: ExternalAccountStatus::PendingClaim,
            verified_at: None,
            last_login_at: None,
            created_at: now,
            updated_at: now,
        }
    }
}

impl User {
    pub const SYSTEM_EXECUTION_ID: &'static str = "__scryer_system__";

    pub const fn login_status(&self) -> UserLoginStatus {
        self.authorization.login_status
    }

    pub fn set_login_status(&mut self, status: UserLoginStatus) {
        self.authorization.login_status = status;
    }

    /// Who this caller is and how it was authenticated.
    pub const fn caller(&self) -> CallerIdentity {
        self.authorization.caller.identity
    }

    /// Records who this caller is. Only the identity module calls this.
    pub fn set_caller(&mut self, caller: CallerIdentity) {
        self.authorization.caller.identity = caller;
    }

    /// The limit this caller's credential puts on its owner's permissions,
    /// expanded. `None` when there is none.
    pub fn permission_limit(&self) -> Option<&PermissionSet> {
        self.authorization.caller.limit.as_deref()
    }

    pub fn new_admin(username: impl Into<String>) -> Self {
        Self {
            id: Id::new().0,
            username: username.into(),
            password_hash: None,
            password_change_required: false,
            account_kind: UserAccountKind::Local,
            authorization: UserAuthorization::full_admin(),
        }
    }

    pub fn system_execution_actor() -> Self {
        Self {
            id: Self::SYSTEM_EXECUTION_ID.to_string(),
            username: "System".to_string(),
            password_hash: None,
            password_change_required: false,
            account_kind: UserAccountKind::Local,
            authorization: UserAuthorization {
                caller: CallerState {
                    identity: CallerIdentity::SCRYER,
                    limit: None,
                },
                ..UserAuthorization::full_admin()
            },
        }
    }

    pub fn is_system_execution_actor(&self) -> bool {
        self.id == Self::SYSTEM_EXECUTION_ID
    }

    pub fn with_password_hash(
        username: impl Into<String>,
        password_hash: impl Into<String>,
    ) -> Self {
        Self {
            id: Id::new().0,
            username: username.into(),
            password_hash: Some(password_hash.into()),
            password_change_required: false,
            account_kind: UserAccountKind::Local,
            authorization: UserAuthorization::full_admin(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewUser {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("resource not found: {0}")]
    NotFound(String),

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("unauthorized: {0}")]
    Unauthorized(String),

    #[error("repository error: {0}")]
    Repository(String),
}

pub type DomainResult<T> = Result<T, DomainError>;

/// Indexer capabilities declared by a plugin. Used by the dispatcher to skip
/// indexers that don't support a given search type.
fn default_true() -> bool {
    true
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndexerProtocolCapability {
    Usenet,
    Torrent,
    Http,
    Mixed,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndexerFeedModeCapability {
    Recent,
    Rss,
    AutomaticSearch,
    InteractiveSearch,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndexerSearchInputCapability {
    TextQuery,
    TitleQuery,
    IdQuery,
    AggregateIdQuery,
    Season,
    Episode,
    AbsoluteEpisode,
    AirDate,
    SpecialEpisodeTitle,
    Category,
    Offset,
    Limit,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndexerCategoryValueKind {
    Numeric,
    #[default]
    String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerCategoryDescriptor {
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default)]
    pub value_kind: IndexerCategoryValueKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facets: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerCategoryModel {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub value_kinds: Vec<IndexerCategoryValueKind>,
    #[serde(default)]
    pub separate_anime_categories: bool,
    #[serde(default)]
    pub provider_category_metadata: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<IndexerCategoryDescriptor>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerCapsSearchNode {
    #[serde(default)]
    pub available: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_params: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_engine: Option<String>,
}

/// Stored snapshots from an older parser must be refreshed before use as fresh caps.
pub const INDEXER_CAPS_PARSER_VERSION: u32 = 1;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerCapsSnapshot {
    #[serde(default)]
    pub parser_version: u32,
    /// An absent searching block is permissive; an absent mode in a present
    /// block is unavailable. Keep those cases distinct across the host boundary.
    #[serde(default)]
    pub searching_present: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits_default: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits_max: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<IndexerCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tv_search: Option<IndexerCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub movie_search: Option<IndexerCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music_search: Option<IndexerCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_search: Option<IndexerCapsSearchNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_search: Option<IndexerCapsSearchNode>,
    #[serde(default)]
    pub categories: IndexerCategoryModel,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerLimitCapabilities {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_page_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_pages: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_limit_hint_seconds: Option<u32>,
    #[serde(default)]
    pub api_quota_supported: bool,
    #[serde(default)]
    pub grab_quota_supported: bool,
    /// The plugin answers searches one provider page at a time and resumes
    /// from a cursor it returns.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub paged_search: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerTorrentCapabilities {
    #[serde(default)]
    pub reports_seeders: bool,
    #[serde(default)]
    pub reports_peers: bool,
    #[serde(default)]
    pub reports_leechers: bool,
    #[serde(default)]
    pub reports_info_hash: bool,
    #[serde(default)]
    pub reports_magnet_uri: bool,
    #[serde(default)]
    pub reports_volume_factors: bool,
    #[serde(default)]
    pub supports_private_tracker_flags: bool,
    #[serde(default)]
    pub supports_seed_requirements: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerResponseFeatures {
    #[serde(default)]
    pub languages: bool,
    #[serde(default)]
    pub subtitles: bool,
    #[serde(default)]
    pub grabs: bool,
    #[serde(default)]
    pub votes: bool,
    #[serde(default)]
    pub comments: bool,
    #[serde(default)]
    pub info_url: bool,
    #[serde(default)]
    pub guid: bool,
    #[serde(default)]
    pub raw_provider_metadata: bool,
    #[serde(default)]
    pub password_hint: bool,
    #[serde(default)]
    pub protection_hint: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerProviderCapabilities {
    /// The adapter accepts exact Nab operations and explicit recent paging.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub raw_nab_search: bool,
    #[serde(default = "default_true")]
    pub rss: bool,

    /// Which search facets this indexer supports, and which well-known IDs
    /// it can search on for each facet. Values must be from the core vocabulary:
    /// `"imdb_id"`, `"tvdb_id"`, `"anidb_id"` — matching the field names on
    /// `PluginSearchRequest`. The plugin maps these to its own query format
    /// internally (for example, an anime indexer may map `anidb_id` to its own
    /// provider-specific ID parameter).
    ///
    /// Examples:
    ///   NZBGeek:    {"movie": ["imdb_id"], "series": ["tvdb_id"]}
    ///   Id-only anime indexer: {"anime": ["anidb_id"], "movie": ["anidb_id"]}
    ///   RSS:        {} (empty — feed-only, no structured search)
    #[serde(default)]
    pub supported_ids: HashMap<String, Vec<String>>,

    /// Does this indexer index all title aliases internally?
    /// When true, the search orchestrator does NOT send alias title variants.
    #[serde(default)]
    pub deduplicates_aliases: bool,

    /// Query param name for season filtering, if supported.
    /// e.g. Some("season") → appends &season=1
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season_param: Option<String>,

    /// Query param name for episode filtering, if supported.
    /// e.g. Some("ep") → appends &ep=5
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_param: Option<String>,

    /// Query param name for freetext search, if supported.
    /// e.g. Some("q") → appends &q=Demon+Slayer+S01E01
    /// None → indexer does not accept freetext queries (RSS-only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_param: Option<String>,
    /// Facets for which the provider can accept title/freetext searches.
    ///
    /// Empty means legacy inference: ID-declared facets are query-capable, and
    /// query-only providers with no `supported_ids` are assumed to accept all
    /// current search facets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supported_query_facets: Vec<String>,

    // -- Legacy boolean fields kept for backward compat during migration.
    // -- New code should use supported_ids / query_param instead.
    #[serde(default)]
    pub search: bool,
    #[serde(default)]
    pub imdb_search: bool,
    #[serde(default)]
    pub tvdb_search: bool,
    #[serde(default)]
    pub anidb_search: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protocols: Vec<IndexerProtocolCapability>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feed_modes: Vec<IndexerFeedModeCapability>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub search_inputs: Vec<IndexerSearchInputCapability>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<IndexerHttpCapabilities>,
}

/// How an HTTP-family release may be fetched.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum HttpTransportCapability {
    ProviderPage,
    DirectFile,
    Hls,
    Dash,
}

impl HttpTransportCapability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProviderPage => "provider_page",
            Self::DirectFile => "direct_file",
            Self::Hls => "hls",
            Self::Dash => "dash",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "provider_page" => Some(Self::ProviderPage),
            "direct_file" => Some(Self::DirectFile),
            "hls" => Some(Self::Hls),
            "dash" => Some(Self::Dash),
            _ => None,
        }
    }
}

/// What an HTTP-family indexer's releases may offer.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerHttpCapabilities {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transports: Vec<HttpTransportCapability>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub providers: Vec<String>,
}

/// What an HTTP-family download client can take.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadClientHttpCapabilities {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transports: Vec<HttpTransportCapability>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub providers: Vec<String>,
    #[serde(default)]
    pub muxes_separate_tracks: bool,
    #[serde(default)]
    pub writes_subtitle_sidecars: bool,
    #[serde(default)]
    pub reports_final_paths: bool,
}

impl DownloadClientHttpCapabilities {
    /// Whether some transport the indexer may emit is one this client takes,
    /// and the indexer's providers are allowed. An indexer that declares no
    /// transports is treated as provider-page only.
    pub fn accepts_indexer(&self, indexer: &IndexerHttpCapabilities) -> bool {
        let provider_ok = self.providers.is_empty()
            || indexer.providers.is_empty()
            || indexer.providers.iter().any(|provider| {
                self.providers
                    .iter()
                    .any(|allowed| allowed.eq_ignore_ascii_case(provider))
            });
        let offered: &[HttpTransportCapability] = if indexer.transports.is_empty() {
            &[HttpTransportCapability::ProviderPage]
        } else {
            &indexer.transports
        };
        provider_ok
            && offered
                .iter()
                .any(|transport| self.transports.contains(transport))
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexerManagementCapabilities {
    #[serde(default)]
    pub supports_validate_config: bool,
    #[serde(default)]
    pub supports_managed_children_sync: bool,
}

impl IndexerProviderCapabilities {
    pub const QUERY_FACETS: [&'static str; 3] = ["movie", "series", "anime"];

    /// Whether this indexer supports any structured or freetext search at all.
    pub fn supports_any_search(&self) -> bool {
        self.query_param.is_some() || !self.supported_ids.is_empty() || self.search
    }

    /// Whether this indexer can accept a title/freetext query for `facet`.
    pub fn supports_query_for_facet(&self, facet: &str) -> bool {
        if self.query_param.is_none() {
            return false;
        }

        let facet = facet.trim();
        if facet.is_empty() {
            return false;
        }

        if !self.supported_query_facets.is_empty() {
            return self
                .supported_query_facets
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(facet));
        }

        if self.supported_ids.is_empty() {
            return Self::QUERY_FACETS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(facet));
        }

        self.has_facet(facet)
    }

    /// Whether this indexer has any ID types for the given facet.
    pub fn has_facet(&self, facet: &str) -> bool {
        self.supported_ids
            .get(facet)
            .is_some_and(|ids| !ids.is_empty())
    }

    /// Get the supported ID types for a given facet.
    pub fn id_types_for_facet(&self, facet: &str) -> &[String] {
        self.supported_ids
            .get(facet)
            .map_or_default(|v| v.as_slice())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldType {
    #[default]
    String,
    #[serde(alias = "secret")]
    Password,
    Multiline,
    Bool,
    Select,
    /// Enumerated selection rendered with a filter box.
    FilteredSelect,
    Number,
    Path,
    Tag,
    /// Read-only guidance: shown as plain text, never an input, never saved.
    Info,
}

impl ConfigFieldType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Password => "password",
            Self::Multiline => "multiline",
            Self::Bool => "bool",
            Self::Select => "select",
            Self::FilteredSelect => "filtered_select",
            Self::Number => "number",
            Self::Path => "path",
            Self::Tag => "tag",
            Self::Info => "info",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "string" => Some(Self::String),
            "password" | "secret" => Some(Self::Password),
            "multiline" => Some(Self::Multiline),
            "bool" => Some(Self::Bool),
            "select" => Some(Self::Select),
            "filtered_select" => Some(Self::FilteredSelect),
            "number" => Some(Self::Number),
            "path" => Some(Self::Path),
            "tag" => Some(Self::Tag),
            "info" => Some(Self::Info),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldValueSource {
    #[default]
    User,
    HostBinding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigFieldRole {
    ConnectionUrl,
    /// Takes the operator's answer to the plugin's sign-in challenge.
    LoginChallengeAnswer,
}

impl ConfigFieldRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ConnectionUrl => "connection_url",
            Self::LoginChallengeAnswer => "login_challenge_answer",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "connection_url" => Some(Self::ConnectionUrl),
            "login_challenge_answer" => Some(Self::LoginChallengeAnswer),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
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

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "smg.opensubtitles_api_key" => Some(Self::SmgOpenSubtitlesApiKey),
            _ => None,
        }
    }
}

/// Describes a single configuration field a plugin expects.
/// Used by the plugin system to advertise what config keys are needed,
/// and by the frontend to render dynamic form fields.
/// How a [`FieldCondition`] compares another field's value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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

impl ConditionOp {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::In => "in",
            Self::NotIn => "not_in",
            Self::NonEmpty => "non_empty",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "eq" => Some(Self::Eq),
            "ne" => Some(Self::Ne),
            "in" => Some(Self::In),
            "not_in" => Some(Self::NotIn),
            "non_empty" => Some(Self::NonEmpty),
            _ => None,
        }
    }
}

/// A predicate over another configuration field's current value.
///
/// The host evaluates these, so the operator set is closed rather than an
/// expression language: a plugin declares what it depends on, it does not run
/// logic in the form.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FieldCondition {
    /// Key of the field whose value is tested.
    pub key: String,
    pub op: ConditionOp,
    /// Values compared against. `eq`/`ne` use the first, `in`/`not_in` the
    /// whole set, and `non_empty` ignores it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfigFieldDef {
    /// Config key name (e.g. "custom_endpoint"). Used as the JSON key in
    /// `config_json` and the key the plugin reads it under.
    pub key: String,
    /// Human-readable label for the form field.
    pub label: String,
    /// Field type: "string", "password", "multiline", "bool", "select", "number".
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
    /// For "select" fields: the available options.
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
}

impl FieldCondition {
    /// Whether this holds, given the current value of the field it references.
    ///
    /// Values are trimmed and an absent value is treated as empty, so a field
    /// that was never filled in reads the same as one cleared by hand.
    pub fn holds(&self, referenced_value: Option<&str>) -> bool {
        let value = referenced_value.map_or_default(str::trim);
        match self.op {
            ConditionOp::Eq => self.values.first().is_some_and(|first| first == value),
            ConditionOp::Ne => !self.values.first().is_some_and(|first| first == value),
            ConditionOp::In => self.values.iter().any(|candidate| candidate == value),
            ConditionOp::NotIn => !self.values.iter().any(|candidate| candidate == value),
            ConditionOp::NonEmpty => !value.is_empty(),
        }
    }
}

/// Whether a field should be shown, given a way to read the other fields.
///
/// This and [`config_field_is_required`] are the only place these conditions
/// are interpreted on the host. The web client mirrors them exactly; a form
/// that hid a field while the host still demanded it would be unfixable from
/// the UI.
pub fn config_field_is_visible<'a>(
    field: &ConfigFieldDef,
    value_of: impl Fn(&str) -> Option<&'a str>,
) -> bool {
    field
        .visible_when
        .as_ref()
        .is_none_or(|condition| condition.holds(value_of(&condition.key)))
}

/// Whether a field must carry a value. A field the form is not showing never
/// does, whatever it declared.
pub fn config_field_is_required<'a>(
    field: &ConfigFieldDef,
    value_of: impl Fn(&str) -> Option<&'a str> + Copy,
) -> bool {
    if !config_field_is_visible(field, value_of) {
        return false;
    }
    field.required
        || field
            .required_when
            .as_ref()
            .is_some_and(|condition| condition.holds(value_of(&condition.key)))
}

/// A single option for "select"-type config fields.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfigFieldOption {
    pub value: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub config_overrides: BTreeMap<String, String>,
}

// ── Notification types ──────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChannelType(String);

impl ChannelType {
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn parse(value: &str) -> Option<Self> {
        let normalized = value.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            return None;
        }
        Some(Self(normalized))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotificationChannelConfig {
    pub id: String,
    pub name: String,
    pub channel_type: ChannelType,
    pub config_json: String,
    pub media_server_connection_id: Option<String>,
    pub is_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewNotificationChannelConfig {
    pub name: String,
    pub channel_type: ChannelType,
    pub config_json: String,
    pub media_server_connection_id: Option<String>,
    pub is_enabled: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum NotificationTargetKind {
    PluginChannel,
    MediaServerConnection,
}

impl NotificationTargetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PluginChannel => "plugin_channel",
            Self::MediaServerConnection => "media_server_connection",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "plugin_channel" => Some(Self::PluginChannel),
            "media_server_connection" => Some(Self::MediaServerConnection),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotificationTarget {
    pub id: String,
    pub target_kind: NotificationTargetKind,
    pub name: String,
    pub provider_type: String,
    pub media_server_provider: Option<MediaServerProvider>,
    pub media_server_connection_id: Option<String>,
    pub is_enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotificationSubscription {
    pub id: String,
    pub channel_id: Option<String>,
    pub target_kind: NotificationTargetKind,
    pub target_id: String,
    pub event_type: NotificationEventType,
    pub scope: String,
    pub scope_id: Option<String>,
    pub is_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewNotificationSubscription {
    pub channel_id: Option<String>,
    pub target_kind: NotificationTargetKind,
    pub target_id: String,
    pub event_type: NotificationEventType,
    pub scope: String,
    pub scope_id: Option<String>,
    pub is_enabled: bool,
}

/// All notification event types supported by the system.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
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
    pub fn as_str(&self) -> &'static str {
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

    pub fn all() -> &'static [NotificationEventType] {
        &[
            Self::Grab,
            Self::Download,
            Self::Upgrade,
            Self::ImportComplete,
            Self::ImportRejected,
            Self::Rename,
            Self::TitleAdded,
            Self::TitleDeleted,
            Self::FileDeleted,
            Self::FileDeletedForUpgrade,
            Self::FileRestored,
            Self::PostProcessingCompleted,
            Self::SubtitleDownloaded,
            Self::SubtitleSearchFailed,
            Self::MediaRequestSubmitted,
            Self::MediaRequestApproved,
            Self::MediaRequestRejected,
            Self::MediaRequestCanceled,
            Self::HealthIssue,
            Self::HealthRestored,
            Self::ApplicationUpdate,
            Self::ManualInteractionRequired,
            Self::TitleMoved,
            Self::ListTitleAdded,
            Self::ListRequestSubmitted,
            Self::ListItemHeld,
            Self::ListTitleLeft,
            Self::ListSyncFailed,
            Self::ListUnfollowed,
            Self::LifecycleRuleNotified,
            Self::Test,
        ]
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "grab" => Some(Self::Grab),
            "download" => Some(Self::Download),
            "upgrade" => Some(Self::Upgrade),
            "import_complete" => Some(Self::ImportComplete),
            "import_rejected" => Some(Self::ImportRejected),
            "rename" => Some(Self::Rename),
            "title_added" => Some(Self::TitleAdded),
            "title_deleted" => Some(Self::TitleDeleted),
            "file_deleted" => Some(Self::FileDeleted),
            "file_deleted_for_upgrade" => Some(Self::FileDeletedForUpgrade),
            "file_restored" => Some(Self::FileRestored),
            "post_processing_completed" => Some(Self::PostProcessingCompleted),
            "subtitle_downloaded" => Some(Self::SubtitleDownloaded),
            "subtitle_search_failed" => Some(Self::SubtitleSearchFailed),
            "media_request_submitted" => Some(Self::MediaRequestSubmitted),
            "media_request_approved" => Some(Self::MediaRequestApproved),
            "media_request_rejected" => Some(Self::MediaRequestRejected),
            "media_request_canceled" => Some(Self::MediaRequestCanceled),
            "health_issue" => Some(Self::HealthIssue),
            "health_restored" => Some(Self::HealthRestored),
            "application_update" => Some(Self::ApplicationUpdate),
            "manual_interaction_required" => Some(Self::ManualInteractionRequired),
            "title_moved" => Some(Self::TitleMoved),
            "list_title_added" => Some(Self::ListTitleAdded),
            "list_request_submitted" => Some(Self::ListRequestSubmitted),
            "list_item_held" => Some(Self::ListItemHeld),
            "list_title_left" => Some(Self::ListTitleLeft),
            "list_sync_failed" => Some(Self::ListSyncFailed),
            "list_unfollowed" => Some(Self::ListUnfollowed),
            "lifecycle_rule_notified" => Some(Self::LifecycleRuleNotified),
            "test" => Some(Self::Test),
            "release_grabbed" => Some(Self::Grab),
            "download_failed" => Some(Self::Download),
            "media_file_upgraded" => Some(Self::Upgrade),
            "import_completed" => Some(Self::ImportComplete),
            "media_file_renamed" => Some(Self::Rename),
            "media_file_deleted" => Some(Self::FileDeleted),
            "media_file_restored" => Some(Self::FileRestored),
            _ => None,
        }
    }
}

impl std::str::FromStr for NotificationEventType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or(())
    }
}

// ── Post-Processing Scripts ──────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptType {
    #[default]
    Inline,
    File,
}

impl ScriptType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::File => "file",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "inline" => Some(Self::Inline),
            "file" => Some(Self::File),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    #[default]
    Blocking,
    FireAndForget,
}

impl ExecutionMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Blocking => "blocking",
            Self::FireAndForget => "fire_and_forget",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "blocking" => Some(Self::Blocking),
            "fire_and_forget" => Some(Self::FireAndForget),
            _ => None,
        }
    }
}

/// Language an inline script is written in. Decides the file extension the
/// runner materializes inline content under, which in turn selects the
/// interpreter. File scripts are dispatched by their own extension.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptLanguage {
    #[default]
    Shell,
    Python,
    PowerShell,
    Batch,
    Go,
}

impl ScriptLanguage {
    pub const ALL: [Self; 5] = [
        Self::Shell,
        Self::Python,
        Self::PowerShell,
        Self::Batch,
        Self::Go,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shell => "shell",
            Self::Python => "python",
            Self::PowerShell => "powershell",
            Self::Batch => "batch",
            Self::Go => "go",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "shell" => Some(Self::Shell),
            "python" => Some(Self::Python),
            "powershell" => Some(Self::PowerShell),
            "batch" => Some(Self::Batch),
            "go" => Some(Self::Go),
            _ => None,
        }
    }

    /// Extension a materialized inline script of this language gets.
    pub fn file_extension(self) -> &'static str {
        match self {
            Self::Shell => "sh",
            Self::Python => "py",
            Self::PowerShell => "ps1",
            Self::Batch => "cmd",
            Self::Go => "go",
        }
    }
}

/// What starts a script: the import pipeline after a file lands, or the job
/// scheduler on the script's own schedule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptTrigger {
    #[default]
    PostImport,
    Schedule,
}

impl ScriptTrigger {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PostImport => "post_import",
            Self::Schedule => "schedule",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "post_import" => Some(Self::PostImport),
            "schedule" => Some(Self::Schedule),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleWeekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// When a scheduled script runs. Stored as JSON on the script row; every
/// variant compiles to the same "next fire after `now`" answer in the
/// application layer. Local times are host-local, matching the daily jobs
/// that already exist.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScriptSchedule {
    /// Run button only.
    #[default]
    Manual,
    /// Every `every_seconds` seconds, floor 60.
    Interval { every_seconds: i64 },
    /// Once a day at `time_local` (`HH:MM`).
    Daily { time_local: String },
    /// On each listed weekday at `time_local` (`HH:MM`).
    Weekly {
        days: Vec<ScheduleWeekday>,
        time_local: String,
    },
    /// A five-field crontab expression, host-local time.
    Cron { expression: String },
}

impl ScriptSchedule {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Interval { .. } => "interval",
            Self::Daily { .. } => "daily",
            Self::Weekly { .. } => "weekly",
            Self::Cron { .. } => "cron",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PostProcessingScript {
    pub id: String,
    pub name: String,
    pub description: String,
    pub script_type: ScriptType,
    pub script_content: String,
    /// Empty applies to every facet.
    pub applied_facets: StoredFacets,
    pub execution_mode: ExecutionMode,
    pub timeout_secs: i64,
    pub priority: i32,
    pub enabled: bool,
    pub debug: bool,
    #[serde(default)]
    pub language: ScriptLanguage,
    #[serde(default)]
    pub trigger: ScriptTrigger,
    /// Set when `trigger` is `Schedule`; ignored for import-triggered scripts.
    #[serde(default)]
    pub schedule: Option<ScriptSchedule>,
    /// Scheduled scripts only: also run once when the host starts.
    #[serde(default)]
    pub run_on_startup: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PostProcessingScript {
    /// Whether the stored facet list is not a list of facets, so nobody can
    /// say what the script is limited to. It then never runs.
    pub fn facets_unreadable(&self) -> bool {
        self.applied_facets.is_malformed()
    }

    /// Whether the script is on and may run at all.
    pub fn is_effective(&self) -> bool {
        self.enabled && !self.facets_unreadable()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptRunStatus {
    Success,
    Failed,
    Timeout,
    /// Started and not yet finished: a fire-and-forget scheduled script
    /// records its run at spawn and updates it when the script exits.
    Running,
}

impl ScriptRunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failed => "failed",
            Self::Timeout => "timeout",
            Self::Running => "running",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "success" => Some(Self::Success),
            "failed" => Some(Self::Failed),
            "timeout" => Some(Self::Timeout),
            "running" => Some(Self::Running),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PostProcessingScriptRun {
    pub id: String,
    pub script_id: String,
    pub script_name: String,
    pub title_id: Option<String>,
    pub title_name: Option<String>,
    pub facet: Option<String>,
    pub file_path: Option<String>,
    pub status: ScriptRunStatus,
    pub exit_code: Option<i32>,
    pub stdout_tail: Option<String>,
    pub stderr_tail: Option<String>,
    pub duration_ms: Option<i64>,
    pub env_payload_json: Option<String>,
    pub started_at: String,
    pub completed_at: Option<String>,
}

pub fn parse_query(value: &str) -> String {
    value.trim().to_lowercase()
}

pub fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut output = HashSet::new();
    for tag in tags {
        let trimmed = tag.trim();
        if !trimmed.is_empty() {
            // Preserve case for structured scryer: tags (they may contain paths)
            if trimmed.starts_with("scryer:") {
                output.insert(trimmed.to_string());
            } else {
                output.insert(trimmed.to_lowercase());
            }
        }
    }
    let mut ordered: Vec<String> = output.into_iter().collect();
    ordered.sort_unstable();
    ordered
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_trailer_s_site_and_kind_are_read_whatever_their_case() {
        for (value, site) in [
            ("youtube", TitleTrailerSite::Youtube),
            (" YouTube ", TitleTrailerSite::Youtube),
            ("Vimeo", TitleTrailerSite::Vimeo),
            ("DailyMotion", TitleTrailerSite::Dailymotion),
            ("", TitleTrailerSite::Other),
            ("elsewhere", TitleTrailerSite::Other),
        ] {
            assert_eq!(TitleTrailerSite::from_gateway(value), site, "{value}");
        }
        assert_eq!(
            TitleTrailerKind::from_gateway("Trailer"),
            Some(TitleTrailerKind::Trailer)
        );
        assert_eq!(TitleTrailerKind::from_gateway("featurette"), None);
    }

    mod caller_identity {
        use super::super::{CallerAuthentication, CallerIdentity, CallerKind, User};

        #[test]
        fn a_deserialized_user_never_carries_a_caller_kind() {
            let mut user = User::new_admin("stored-account");
            user.set_caller(CallerIdentity::SCRYER);
            user.authorization.caller.limit = Some(std::sync::Arc::new(Default::default()));
            let mut json = serde_json::to_value(&user).expect("serialize user");
            assert!(
                json["authorization"].get("caller").is_none(),
                "the caller is never written out"
            );
            json["authorization"]["caller"] = serde_json::json!({
                "kind": "scryer",
                "authentication": "internal",
            });
            let read: User = serde_json::from_value(json).expect("deserialize user");
            assert_eq!(read.caller(), CallerIdentity::default());
            assert_eq!(read.caller().kind, CallerKind::Person);
            assert_eq!(
                read.caller().authentication,
                CallerAuthentication::StoredAccount
            );
            assert!(read.permission_limit().is_none(), "nor is a key's limit");
        }
    }

    mod layout_evidence {
        use super::super::{
            LibraryLayoutEvidence, LibraryNumbering, judge_library_layout_evidence,
        };
        use std::collections::HashMap;

        /// Official S01E01..S01E24 as ep-1..ep-24; the layout puts ep-13..ep-24
        /// in season 2 as S02E01..S02E12, and official season 2 is ep-s2e1.
        type EpisodeMap = HashMap<(u32, u32), String>;

        fn catalog() -> (EpisodeMap, EpisodeMap) {
            let mut official = HashMap::new();
            let mut layout = HashMap::new();
            for number in 1..=24u32 {
                official.insert((1, number), format!("ep-{number}"));
                let pair = if number <= 12 {
                    (1, number)
                } else {
                    (2, number - 12)
                };
                layout.insert(pair, format!("ep-{number}"));
            }
            official.insert((2, 1), "ep-s2e1".to_string());
            (official, layout)
        }

        fn judge(files: &[(u32, u32)]) -> LibraryLayoutEvidence {
            let (official, layout) = catalog();
            let files = files.iter().map(|pair| vec![*pair]).collect::<Vec<_>>();
            judge_library_layout_evidence(&official, &layout, &files)
        }

        #[test]
        fn official_only_pairs_adopt_official() {
            assert_eq!(
                judge(&[(1, 1), (1, 13), (1, 14)]),
                LibraryLayoutEvidence::Adopt(LibraryNumbering::Official)
            );
        }

        #[test]
        fn community_only_pairs_adopt_community() {
            assert_eq!(
                judge(&[(1, 1), (2, 2), (2, 3)]),
                LibraryLayoutEvidence::Adopt(LibraryNumbering::Community)
            );
        }

        #[test]
        fn telling_files_that_disagree_are_ambiguous() {
            assert_eq!(
                judge(&[(1, 13), (1, 14), (2, 2), (2, 3)]),
                LibraryLayoutEvidence::Ambiguous
            );
        }

        #[test]
        fn a_colliding_pair_with_no_telling_file_is_ambiguous() {
            assert_eq!(judge(&[(1, 1), (2, 1)]), LibraryLayoutEvidence::Ambiguous);
        }

        #[test]
        fn neutral_pairs_alone_change_nothing() {
            assert_eq!(judge(&[(1, 1), (1, 2)]), LibraryLayoutEvidence::Unchanged);
            assert_eq!(judge(&[]), LibraryLayoutEvidence::Unchanged);
        }

        #[test]
        fn no_layout_changes_nothing() {
            let (official, _) = catalog();
            assert_eq!(
                judge_library_layout_evidence(&official, &HashMap::new(), &[vec![(2, 1)]]),
                LibraryLayoutEvidence::Unchanged
            );
        }

        #[test]
        fn one_stray_file_neither_decides_nor_outvotes_the_margin() {
            // Four community files outweigh one official stray...
            assert_eq!(
                judge(&[(1, 13), (2, 2), (2, 3), (2, 4), (2, 5)]),
                LibraryLayoutEvidence::Adopt(LibraryNumbering::Community)
            );
            // ...three do not.
            assert_eq!(
                judge(&[(1, 13), (2, 2), (2, 3), (2, 4)]),
                LibraryLayoutEvidence::Ambiguous
            );
        }

        #[test]
        fn a_file_pointing_both_ways_tells_nothing() {
            let (official, layout) = catalog();
            assert_eq!(
                judge_library_layout_evidence(&official, &layout, &[vec![(1, 13), (2, 2)]]),
                LibraryLayoutEvidence::Unchanged
            );
        }
    }

    #[test]
    fn http_client_accepts_indexer_by_transport_and_provider() {
        use super::{
            DownloadClientHttpCapabilities, HttpTransportCapability, IndexerHttpCapabilities,
        };
        let page_only_indexer = IndexerHttpCapabilities {
            transports: vec![HttpTransportCapability::ProviderPage],
            providers: vec!["youtube".to_string()],
        };
        let undeclared_indexer = IndexerHttpCapabilities::default();
        let direct_client = DownloadClientHttpCapabilities {
            transports: vec![HttpTransportCapability::DirectFile],
            ..DownloadClientHttpCapabilities::default()
        };
        let page_client = DownloadClientHttpCapabilities {
            transports: vec![
                HttpTransportCapability::ProviderPage,
                HttpTransportCapability::DirectFile,
            ],
            ..DownloadClientHttpCapabilities::default()
        };
        let other_provider_client = DownloadClientHttpCapabilities {
            transports: vec![HttpTransportCapability::ProviderPage],
            providers: vec!["mediathekviewweb".to_string()],
            ..DownloadClientHttpCapabilities::default()
        };

        assert!(!direct_client.accepts_indexer(&page_only_indexer));
        assert!(!direct_client.accepts_indexer(&undeclared_indexer));
        assert!(page_client.accepts_indexer(&page_only_indexer));
        assert!(page_client.accepts_indexer(&undeclared_indexer));
        assert!(!other_provider_client.accepts_indexer(&page_only_indexer));
        assert!(other_provider_client.accepts_indexer(&undeclared_indexer));
    }

    use super::*;

    #[test]
    fn tagged_alias_country_is_optional_for_existing_json() {
        let legacy: TaggedAlias =
            serde_json::from_str(r#"{"name":"Name in Japanese","language":"ja"}"#)
                .expect("existing tagged aliases should deserialize without country");
        assert_eq!(legacy.country, None);

        let with_country: TaggedAlias =
            serde_json::from_str(r#"{"name":"Name in Japanese","language":"ja","country":"JP"}"#)
                .expect("new tagged aliases should deserialize country");
        assert_eq!(with_country.country.as_deref(), Some("JP"));
    }

    #[test]
    fn import_completed_event_data_without_upgrade_field_reads_as_not_upgrade() {
        let data = ImportCompletedEventData {
            title: TitleContextSnapshot {
                title_name: "Synthetic Movie".to_string(),
                facet: MediaFacet::Movie,
                external_ids: DomainExternalIds::default(),
                poster_url: None,
                year: Some(2001),
            },
            media_updates: vec![MediaPathUpdate {
                path: "/library/Synthetic Movie (2001)/movie.mkv".to_string(),
                update_type: MediaUpdateType::Created,
            }],
            imported_count: 1,
            import_id: None,
            source_system: None,
            source_ref: None,
            source_title: None,
            source_path: None,
            dest_path: None,
            quality: None,
            episode_ids: Vec::new(),
            size_bytes: None,
            upgrade: true,
            file_placements: Vec::new(),
            profile_slot: ProfileSlot::main(),
        };
        let mut legacy = serde_json::to_value(&data).expect("event data should serialize");
        legacy
            .as_object_mut()
            .expect("event data serializes as an object")
            .remove("upgrade")
            .expect("upgrade field is serialized");

        let parsed: ImportCompletedEventData =
            serde_json::from_value(legacy).expect("legacy row should parse");
        assert!(!parsed.upgrade);
        assert_eq!(
            parsed,
            ImportCompletedEventData {
                upgrade: false,
                ..data
            }
        );
    }

    /// Main-profile grab, import, upgrade and delete payloads are stored
    /// without a quality profile key, exactly as before; an added profile's
    /// key round-trips; a payload without the key reads as main.
    #[test]
    fn file_event_payloads_carry_an_added_quality_profile_only() {
        let added = ProfileSlot::parse_added("q00000000000000c1").expect("generated form");
        let payloads = |profile_slot: ProfileSlot| {
            vec![
                DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                    title: synthetic_title_context(),
                    source_title: Some("Synthetic.Movie.2001.1080p".into()),
                    source_hint: None,
                    source_provider: None,
                    download_id: None,
                    episode_ids: Vec::new(),
                    release_facts: None,
                    profile_slot: profile_slot.clone(),
                }),
                DomainEventPayload::MediaFileUpgraded(MediaFileUpgradedEventData {
                    title: synthetic_title_context(),
                    media_updates: Vec::new(),
                    episode_ids: Vec::new(),
                    previous_file_id: Some("file-1".into()),
                    current_file_id: Some("file-2".into()),
                    old_score: None,
                    new_score: None,
                    size_bytes: None,
                    import_id: None,
                    source_ref: None,
                    profile_slot: profile_slot.clone(),
                }),
                DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                    title: synthetic_title_context(),
                    media_updates: Vec::new(),
                    file_id: Some("file-1".into()),
                    reason: MediaFileDeletedReason::Deleted,
                    episode_ids: Vec::new(),
                    profile_slot: profile_slot.clone(),
                }),
                DomainEventPayload::MediaFileImported(MediaFileImportedEventData {
                    title: synthetic_title_context(),
                    media_updates: Vec::new(),
                    profile_slot: profile_slot.clone(),
                }),
                DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                    title: synthetic_title_context(),
                    media_updates: Vec::new(),
                    imported_count: 1,
                    import_id: None,
                    source_system: None,
                    source_ref: None,
                    source_title: None,
                    source_path: None,
                    dest_path: None,
                    quality: None,
                    episode_ids: Vec::new(),
                    size_bytes: None,
                    upgrade: false,
                    file_placements: Vec::new(),
                    profile_slot,
                }),
            ]
        };
        for payload in payloads(ProfileSlot::main()) {
            let stored = serde_json::to_string(&payload).expect("payload serializes");
            assert!(!stored.contains("profile_slot"), "{stored}");
            let parsed: DomainEventPayload = serde_json::from_str(&stored).expect("payload parses");
            assert_eq!(parsed, payload);
        }
        for payload in payloads(added) {
            let stored = serde_json::to_value(&payload).expect("payload serializes");
            assert_eq!(
                stored["data"]["profile_slot"],
                serde_json::json!("q00000000000000c1"),
                "{stored}"
            );
            let parsed: DomainEventPayload =
                serde_json::from_value(stored).expect("payload parses");
            assert_eq!(parsed, payload);
        }
    }

    #[test]
    fn import_completed_file_placements_round_trip_and_read_empty_when_absent() {
        let placement = ImportFilePlacement {
            path: "/library/Synthetic Movie (2001)/movie.mkv".to_string(),
            placement: ImportPlacement::Copy,
            link_fallback: Some(ImportLinkFallback {
                cause: ImportLinkFallbackCause::Failed,
                reason: "DISK_OPERATION_FAILED".to_string(),
                os_error_code: Some(22),
            }),
        };
        let data = ImportCompletedEventData {
            title: synthetic_title_context(),
            media_updates: Vec::new(),
            imported_count: 1,
            import_id: None,
            source_system: None,
            source_ref: None,
            source_title: None,
            source_path: None,
            dest_path: None,
            quality: None,
            episode_ids: Vec::new(),
            size_bytes: None,
            upgrade: false,
            file_placements: vec![placement],
            profile_slot: ProfileSlot::main(),
        };
        let stored = serde_json::to_value(&data).expect("event data should serialize");
        assert_eq!(
            stored["file_placements"][0],
            serde_json::json!({
                "path": "/library/Synthetic Movie (2001)/movie.mkv",
                "placement": "copy",
                "link_fallback": {
                    "cause": "failed",
                    "reason": "DISK_OPERATION_FAILED",
                    "os_error_code": 22
                }
            })
        );
        let parsed: ImportCompletedEventData =
            serde_json::from_value(stored.clone()).expect("row should parse");
        assert_eq!(parsed, data);

        let mut legacy = stored;
        legacy
            .as_object_mut()
            .expect("event data serializes as an object")
            .remove("file_placements")
            .expect("file_placements is serialized");
        let parsed: ImportCompletedEventData =
            serde_json::from_value(legacy).expect("legacy row should parse");
        assert!(parsed.file_placements.is_empty());
    }

    #[test]
    fn import_file_result_placement_follows_what_was_done() {
        let result = |strategy, destination, source| ImportFileResult {
            strategy,
            source_path: std::path::PathBuf::from("/downloads/synthetic.mkv"),
            dest_path: std::path::PathBuf::from("/library/synthetic.mkv"),
            size_bytes: 1,
            destination_disposition: destination,
            source_disposition: source,
            source_cleanup: None,
            verification: None,
            library_file_unsettled: false,
            link_fallback: Some(ImportLinkFallback {
                cause: ImportLinkFallbackCause::NotPossible,
                reason: "DISK_LINK_DIFFERENT_VOLUME".to_string(),
                os_error_code: Some(18),
            }),
        };
        let created = ImportDestinationDisposition::Created;
        let retained = ImportSourceDisposition::Retained;
        for (strategy, expected) in [
            (ImportStrategy::HardLink, ImportPlacement::HardLink),
            (ImportStrategy::Copy, ImportPlacement::Copy),
            (ImportStrategy::Symlink, ImportPlacement::Symlink),
        ] {
            assert_eq!(result(strategy, created, retained).placement(), expected);
        }
        assert_eq!(
            result(
                ImportStrategy::Move,
                created,
                ImportSourceDisposition::RenamedIntoPlace
            )
            .placement(),
            ImportPlacement::Renamed
        );
        assert_eq!(
            result(
                ImportStrategy::Copy,
                ImportDestinationDisposition::AlreadyPresent,
                retained
            )
            .placement(),
            ImportPlacement::AlreadyPresent
        );

        let copied = result(ImportStrategy::Copy, created, retained).file_placement("p".into());
        assert!(copied.link_fallback.is_some());
        let linked = result(ImportStrategy::HardLink, created, retained).file_placement("p".into());
        assert_eq!(linked.link_fallback, None);

        // A copy the file server made says so, and keeps why it was no link.
        let mut by_server = result(ImportStrategy::Copy, created, retained);
        by_server.verification = Some(ImportVerification {
            hashes: None,
            copied_by: CopiedBy::Server,
            depth: AppliedVerificationDepth::exact(VerificationDepth::Quick),
            outcome: FileVerificationOutcome::Verified,
            detail: None,
            destination_mark: None,
        });
        let placed = by_server.file_placement("p".into());
        assert_eq!(placed.placement, ImportPlacement::ServerCopy);
        assert!(placed.link_fallback.is_some());
        assert_eq!(
            serde_json::to_value(placed.placement).expect("a code"),
            serde_json::json!("server_copy")
        );
    }

    #[test]
    fn an_import_verification_stored_before_server_copies_still_reads() {
        let stored = serde_json::json!({
            "hashes": {
                "size_bytes": 3,
                "crc_algorithm": serde_json::to_value(MoveCrcAlgorithm::Crc64Nvme).expect("a code"),
                "move_crc": 7,
                "full_blake3": "ab"
            },
            "depth": AppliedVerificationDepth::exact(VerificationDepth::Quick),
            "outcome": FileVerificationOutcome::Verified,
            "detail": null
        });
        let read: ImportVerification = serde_json::from_value(stored).expect("it reads");
        assert_eq!(read.copied_by, CopiedBy::Scryer);
        assert_eq!(read.hashes.map(|hashes| hashes.size_bytes), Some(3));
    }

    fn synthetic_title_context() -> TitleContextSnapshot {
        TitleContextSnapshot {
            title_name: "Synthetic Movie".to_string(),
            facet: MediaFacet::Movie,
            external_ids: DomainExternalIds::default(),
            poster_url: None,
            year: Some(2001),
        }
    }

    #[test]
    fn title_deleted_event_data_without_deleted_paths_reads_as_empty() {
        let data = TitleDeletedEventData {
            title: synthetic_title_context(),
            deleted_paths: vec!["/library/Synthetic Movie (2001)/movie.mkv".to_string()],
        };
        let mut legacy = serde_json::to_value(&data).expect("event data should serialize");
        legacy
            .as_object_mut()
            .expect("event data serializes as an object")
            .remove("deleted_paths")
            .expect("deleted_paths is serialized");

        let parsed: TitleDeletedEventData =
            serde_json::from_value(legacy).expect("legacy row should parse");
        assert_eq!(
            parsed,
            TitleDeletedEventData {
                deleted_paths: Vec::new(),
                ..data
            }
        );
    }

    #[test]
    fn title_moved_event_data_without_media_updates_reads_as_empty() {
        let data = TitleMovedEventData {
            title: synthetic_title_context(),
            operation_id: "operation-1".to_string(),
            operation_type: "root_move".to_string(),
            mode: "user_moved_files".to_string(),
            source_title_id: "title-1".to_string(),
            source_title_name: "Synthetic Movie".to_string(),
            source_library_id: "library-a".to_string(),
            source_library_name: "Library A".to_string(),
            destination_library_id: "library-b".to_string(),
            destination_library_name: "Library B".to_string(),
            source_root_id: "root-a".to_string(),
            destination_root_id: "root-b".to_string(),
            source_path: Some("/root-a/Synthetic Movie (2001)".to_string()),
            destination_path: Some("/root-b/Synthetic Movie (2001)".to_string()),
            completed_with_warnings: false,
            detail: None,
            media_updates: vec![
                MediaPathUpdate {
                    path: "/root-a/Synthetic Movie (2001)/movie.mkv".to_string(),
                    update_type: MediaUpdateType::Deleted,
                },
                MediaPathUpdate {
                    path: "/root-b/Synthetic Movie (2001)/movie.mkv".to_string(),
                    update_type: MediaUpdateType::Created,
                },
            ],
        };
        let mut legacy = serde_json::to_value(&data).expect("event data should serialize");
        legacy
            .as_object_mut()
            .expect("event data serializes as an object")
            .remove("media_updates")
            .expect("media_updates is serialized");

        let parsed: TitleMovedEventData =
            serde_json::from_value(legacy).expect("legacy row should parse");
        assert_eq!(
            parsed,
            TitleMovedEventData {
                media_updates: Vec::new(),
                ..data
            }
        );
    }

    #[test]
    fn title_moved_notification_event_type_round_trips() {
        let event_type = NotificationEventType::TitleMoved;
        assert_eq!(event_type.as_str(), "title_moved");
        assert_eq!(
            NotificationEventType::parse("title_moved"),
            Some(event_type)
        );
        assert!(NotificationEventType::all().contains(&event_type));
        assert_eq!(
            serde_json::to_value(event_type).expect("serialize"),
            serde_json::json!("title_moved")
        );
    }

    #[test]
    fn external_id_key_includes_the_kind_only_when_there_is_one() {
        assert_eq!(
            ExternalId::with_kind("TVDB", "Series", "307111").key(),
            "tvdb:series:307111"
        );
        assert_eq!(ExternalId::new("tvdb", " 307111 ").key(), "tvdb:307111");
        // A blank kind is the same as no kind.
        assert_eq!(
            ExternalId::with_kind("tvdb", "   ", "7373").key(),
            "tvdb:7373"
        );
        assert!(ExternalId::with_kind("tvdb", "  ", "7373").kind.is_none());
    }

    #[test]
    fn external_id_json_round_trips_and_stays_compatible_with_kindless_rows() {
        let kinded = ExternalId::with_kind("tvdb", "movie", "7373");
        let json = serde_json::to_string(&kinded).expect("kinded id should serialize");
        assert_eq!(json, r#"{"source":"tvdb","kind":"movie","value":"7373"}"#);
        assert_eq!(
            serde_json::from_str::<ExternalId>(&json).expect("kinded id should parse"),
            kinded
        );

        // A kindless id serializes without the field, so rows written before
        // the field existed round-trip byte for byte.
        let kindless = ExternalId::new("tvdb", "307111");
        let json = serde_json::to_string(&kindless).expect("kindless id should serialize");
        assert_eq!(json, r#"{"source":"tvdb","value":"307111"}"#);
        assert_eq!(
            serde_json::from_str::<ExternalId>(r#"{"source":"tvdb","value":"307111"}"#)
                .expect("legacy row should parse"),
            kindless
        );
        assert!(kindless.normalized_kind().is_none());
    }

    #[test]
    fn id_round_trip() {
        let id = Id::new();
        assert!(!id.0.is_empty());
    }

    #[test]
    fn direct_nab_provider_family_includes_specialized_newznab_indexers() {
        for provider_type in [
            "amenzb",
            "aninzb",
            "animetosho-xyz",
            "dognzb",
            "newznab",
            "nzbgeek",
            "torznab",
        ] {
            assert!(is_nab_provider_type(provider_type), "{provider_type}");
        }
        assert!(!is_nab_provider_type("torrent-rss"));
    }

    #[test]
    fn tags_normalize() {
        assert_eq!(
            normalize_tags(&["Anime".into(), "anime".into(), " series ".into()]),
            vec!["anime".to_string(), "series".to_string()]
        );
    }

    #[test]
    fn admin_has_full_permission_masks() {
        let admin = User::new_admin("root");
        assert!(
            admin
                .authorization
                .app
                .contains(AppPermissionMask::MANAGE_SYSTEM_SETTINGS)
        );
        assert!(
            admin
                .authorization
                .app
                .contains(AppPermissionMask::MANAGE_USERS)
        );
    }

    #[test]
    fn all_application_permissions_cover_every_declared_variant() {
        let permissions = AppPermission::ALL;
        let rebuilt = AppPermissionMask::from_permissions(permissions.iter().copied());
        assert_eq!(AppPermissionMask::ALL, rebuilt);
        assert_eq!(
            AppPermissionMask::ALL.bits().count_ones() as usize,
            permissions.len()
        );
        for permission in permissions {
            assert!(
                AppPermissionMask::ALL.contains(AppPermissionMask::from_permission(*permission))
            );
            let missing_one = AppPermissionMask::from_bits_retain(
                AppPermissionMask::ALL.bits()
                    & !AppPermissionMask::from_permission(*permission).bits(),
            );
            assert!(!missing_one.contains(AppPermissionMask::ALL));
        }
    }
}

// ── Subtitle management ─────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExternalSubtitleSourceKind {
    /// Saved by Scryer from a provider, and unchanged since.
    Downloaded,
    /// Found beside the video, or uploaded; never written by a download.
    Discovered,
    /// Downloaded, then shifted or re-synced by an operator. It keeps its
    /// provider details, so it can still be blocklisted, but no download or
    /// upgrade replaces it.
    Adjusted,
    /// Written by Scryer from a generator plugin, such as text recognised
    /// from an image subtitle track. No download or upgrade replaces it.
    Generated,
}

impl ExternalSubtitleSourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Downloaded => "downloaded",
            Self::Discovered => "discovered",
            Self::Adjusted => "adjusted",
            Self::Generated => "generated",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "downloaded" => Some(Self::Downloaded),
            "discovered" => Some(Self::Discovered),
            "adjusted" => Some(Self::Adjusted),
            "generated" => Some(Self::Generated),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SubtitleDownload {
    pub id: String,
    pub media_file_id: String,
    pub title_id: String,
    pub episode_id: Option<String>,
    pub source_kind: ExternalSubtitleSourceKind,
    pub language: String,
    pub provider: Option<String>,
    pub provider_file_id: Option<String>,
    pub file_path: String,
    pub score: Option<i32>,
    pub hearing_impaired: bool,
    pub forced: bool,
    pub ai_translated: bool,
    pub machine_translated: bool,
    pub uploader: Option<String>,
    pub release_info: Option<String>,
    pub synced: bool,
    pub downloaded_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SubtitleBlocklistEntry {
    pub id: String,
    pub media_file_id: String,
    pub provider: String,
    pub provider_file_id: String,
    pub language: String,
    pub reason: Option<String>,
    pub created_at: String,
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod domain_tests;

#[cfg(test)]
mod stored_catalog_type_tests {
    use super::{CollectionType, EpisodeType};

    #[test]
    fn a_stored_type_this_version_does_not_know_is_not_taken_for_a_season_or_an_episode() {
        for text in ["volume", "", "Season", "unknown"] {
            assert_eq!(CollectionType::from_stored(text), CollectionType::Unknown);
            assert_eq!(CollectionType::parse(text), None);
            assert_eq!(EpisodeType::from_stored(text), EpisodeType::Unknown);
            assert_eq!(EpisodeType::parse(text), None);
        }
        assert!(!EpisodeType::Unknown.is_known());
    }

    #[test]
    fn every_stored_type_name_reads_as_a_known_type() {
        for known in [
            CollectionType::Season,
            CollectionType::Movie,
            CollectionType::Arc,
            CollectionType::Specials,
        ] {
            assert_eq!(CollectionType::from_stored(known.as_str()), known);
        }
        assert_ne!(
            CollectionType::from_stored("interstitial"),
            CollectionType::Unknown
        );
        for text in EpisodeType::STORED_NAMES {
            let known = EpisodeType::from_stored(text);
            assert!(known.is_known());
            assert_eq!(known.as_str(), text);
        }
    }
}
