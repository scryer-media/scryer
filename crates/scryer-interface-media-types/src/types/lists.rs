//! GraphQL list types, including credential-free personal account projections.

use super::{
    Date, ExternalIdInput, ExternalIdPayload, MediaFacetValue, PluginConfigFieldOptionPayload,
    PluginConfigFieldTypeValue,
};
use async_graphql::{Enum, ID, InputObject, MaybeUndefined, SimpleObject};
use chrono::{DateTime, Utc};
use scryer_application::lists::accounts::ListAccountPollStatus;
use scryer_application::lists::catalog::{ListAuthBadge, ListNoteTone, ListSourceParamType};
use scryer_domain::{
    ListExclusionScope, ListMembershipState, ListMode, ListOnLeave, ListPolicy, ListScope,
    ListSyncRunOutcome, ListSyncState, UserListAccountStatus,
};

/// Which side of the privacy boundary a list sits on.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListScope", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListScopeValue {
    /// The instance's list, visible to everyone signed in.
    Public,
    /// One member's own list.
    Personal,
}

impl ListScopeValue {
    pub fn from_domain(value: ListScope) -> Self {
        match value {
            ListScope::Public => Self::Public,
            ListScope::Personal => Self::Personal,
        }
    }
}

/// What a sync does with a list title the library does not have.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListMode", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListModeValue {
    /// Add the title with the route's monitoring. A monitored title is found
    /// by the wanted cycle; an unmonitored one is not searched.
    Add,
    /// Submit a request that waits for review.
    Hold,
    /// Submit a request as the member. Personal lists only.
    Request,
    /// Record the title for discovery only. Not available yet.
    Discover,
}

impl ListModeValue {
    pub fn from_domain(value: ListMode) -> Self {
        match value {
            ListMode::Add => Self::Add,
            ListMode::Hold => Self::Hold,
            ListMode::Request => Self::Request,
            ListMode::Discover => Self::Discover,
        }
    }

    pub fn into_domain(self) -> ListMode {
        match self {
            Self::Add => ListMode::Add,
            Self::Hold => ListMode::Hold,
            Self::Request => ListMode::Request,
            Self::Discover => ListMode::Discover,
        }
    }
}

/// What happens to a title the list added when it leaves the list. Lists
/// never remove a title.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListOnLeave", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListOnLeaveValue {
    /// Keep the title as it is.
    Keep,
    /// Keep the title and record the departure.
    Log,
    /// Stop monitoring the title.
    Unmonitor,
    /// Tag the title.
    Tag,
}

impl ListOnLeaveValue {
    pub fn from_domain(value: ListOnLeave) -> Self {
        match value {
            ListOnLeave::Keep => Self::Keep,
            ListOnLeave::Log => Self::Log,
            ListOnLeave::Unmonitor => Self::Unmonitor,
            ListOnLeave::Tag => Self::Tag,
        }
    }

    pub fn into_domain(self) -> ListOnLeave {
        match self {
            Self::Keep => ListOnLeave::Keep,
            Self::Log => ListOnLeave::Log,
            Self::Unmonitor => ListOnLeave::Unmonitor,
            Self::Tag => ListOnLeave::Tag,
        }
    }
}

/// A list's health as of its last sync.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListSyncState", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListSyncStateValue {
    /// The last sync read the list.
    Ok,
    /// Followed and not synced yet.
    New,
    /// The last sync could not read the list.
    Fail,
    /// Turned off.
    Off,
}

impl ListSyncStateValue {
    pub fn from_domain(value: ListSyncState) -> Self {
        match value {
            ListSyncState::Ok => Self::Ok,
            ListSyncState::New => Self::New,
            ListSyncState::Fail => Self::Fail,
            ListSyncState::Off => Self::Off,
        }
    }
}

/// How a member's personal-list requests are admitted.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListPolicy", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListPolicyValue {
    /// Approved when the request rules allow it.
    Auto,
    /// Submitted for review.
    Approval,
    /// Personal lists sync nothing for this member.
    None,
}

impl ListPolicyValue {
    pub fn from_domain(value: ListPolicy) -> Self {
        match value {
            ListPolicy::Auto => Self::Auto,
            ListPolicy::Approval => Self::Approval,
            ListPolicy::None => Self::None,
        }
    }

    pub fn into_domain(self) -> ListPolicy {
        match self {
            Self::Auto => ListPolicy::Auto,
            Self::Approval => ListPolicy::Approval,
            Self::None => ListPolicy::None,
        }
    }
}

/// Which lists an exclusion applies to.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListExclusionScope", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListExclusionScopeValue {
    /// Every list.
    AllLists,
    /// One public list.
    List,
}

impl ListExclusionScopeValue {
    pub fn from_domain(value: &ListExclusionScope) -> Self {
        match value {
            ListExclusionScope::AllLists => Self::AllLists,
            ListExclusionScope::List { .. } => Self::List,
        }
    }
}

/// How one sync of one list ended.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListSyncRunOutcome", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListSyncRunOutcomeValue {
    /// The list was read and acted on.
    Succeeded,
    /// The list could not be read.
    Failed,
    /// Nothing was read.
    Skipped,
}

impl ListSyncRunOutcomeValue {
    pub fn from_domain(value: ListSyncRunOutcome) -> Self {
        match value {
            ListSyncRunOutcome::Succeeded => Self::Succeeded,
            ListSyncRunOutcome::Failed => Self::Failed,
            ListSyncRunOutcome::Skipped => Self::Skipped,
        }
    }
}

/// What the last sync decided about one list title.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListMembershipState", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListMembershipStateValue {
    /// Already in a library.
    InLibrary,
    /// Added by the list.
    Added,
    /// Requested by the list.
    Requested,
    /// Requested and waiting for review.
    Held,
    /// Its request was rejected.
    Rejected,
    /// Left out by a filter or a missing route.
    Filtered,
    /// Left out by an exclusion.
    Excluded,
    /// Not matched to a known title yet.
    Unresolved,
    /// The list's owner may not add or request into the routed library.
    BlockedPermission,
    /// Recorded for discovery only.
    Discover,
    /// Waiting for a later sync.
    Pending,
}

impl ListMembershipStateValue {
    pub fn from_domain(value: ListMembershipState) -> Self {
        match value {
            ListMembershipState::InLibrary => Self::InLibrary,
            ListMembershipState::Added => Self::Added,
            ListMembershipState::Requested => Self::Requested,
            ListMembershipState::Held => Self::Held,
            ListMembershipState::Rejected => Self::Rejected,
            ListMembershipState::Filtered => Self::Filtered,
            ListMembershipState::Excluded => Self::Excluded,
            ListMembershipState::Unresolved => Self::Unresolved,
            ListMembershipState::BlockedPermission => Self::BlockedPermission,
            ListMembershipState::Discover => Self::Discover,
            ListMembershipState::Pending => Self::Pending,
        }
    }
}

/// The kind of one list filter.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListFilterKind", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListFilterKindValue {
    /// Existing specials monitoring policy for new Series or Anime titles.
    MonitorSpecials,
    /// Existing Anime filler policy: DOWNLOAD_ALL or SKIP_FILLER in values.
    FillerPolicy,
    /// Existing Anime recap policy: DOWNLOAD_ALL or SKIP_RECAP in values.
    RecapPolicy,
    /// Per-facet rating minimums, matching all sources or at least one source.
    Ratings,
    /// Exclude titles matching selected canonical genre or theme keys in a facet.
    ExcludeCanonicalTags,
    /// Exclude titles SMG marks adult in a facet.
    ExcludeAdult,
    /// The provider's rating is at least `value` on `scale`.
    RatingAtLeast,
    /// Released between `from` and `to`, either end open.
    ReleaseYear,
    /// Not in any of the genres in `values`.
    ExcludeGenres,
    /// In one of the formats in `values`.
    Format,
    /// In one of the languages in `values`.
    Language,
    /// Not on the member's streaming services.
    SkipOnMyStreamingServices,
    /// Already released.
    ReleasedOnly,
    /// Only the director's own credits.
    DirectorCreditsOnly,
    /// No sequel whose earlier entry is missing.
    NotSequelWithoutBase,
}

/// The account a provider group's lists need.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListAuthBadge", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListAuthBadgeValue {
    /// No account.
    NoAccount,
    /// No account, but the list needs a value such as a list id.
    NoAccountNeedsValue,
    /// The member's own linked account.
    MemberAccount,
    /// The instance's API key for the provider.
    ServerApiKey,
}

impl ListAuthBadgeValue {
    pub fn from_domain(value: ListAuthBadge) -> Self {
        match value {
            ListAuthBadge::NoAccount => Self::NoAccount,
            ListAuthBadge::NoAccountNeedsValue => Self::NoAccountNeedsValue,
            ListAuthBadge::MemberAccount => Self::MemberAccount,
            ListAuthBadge::ServerApiKey => Self::ServerApiKey,
        }
    }
}

/// How a list parameter is entered.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListSourceParamType", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListSourceParamTypeValue {
    /// Free text.
    Text,
    /// A link.
    Url,
    /// One of `options`.
    Enum,
    /// A season.
    Season,
}

impl ListSourceParamTypeValue {
    pub fn from_domain(value: ListSourceParamType) -> Self {
        match value {
            ListSourceParamType::Text => Self::Text,
            ListSourceParamType::Url => Self::Url,
            ListSourceParamType::Enum => Self::Enum,
            ListSourceParamType::Season => Self::Season,
        }
    }
}

/// How prominent a provider note is.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "ListNoteTone", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListNoteToneValue {
    /// Background information.
    Info,
    /// A caveat worth reading.
    Warn,
    /// A limitation that stops something working.
    Bad,
}

impl ListNoteToneValue {
    pub fn from_domain(value: ListNoteTone) -> Self {
        match value {
            ListNoteTone::Info => Self::Info,
            ListNoteTone::Warn => Self::Warn,
            ListNoteTone::Bad => Self::Bad,
        }
    }
}

/// Where a media request came from.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(name = "MediaRequestOriginKind", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum MediaRequestOriginKindValue {
    /// A person asked for it.
    Manual,
    /// A public list submitted it.
    PublicList,
    /// A member's personal list submitted it.
    PersonalList,
}

/// Where a media request came from. A personal list is named by kind only.
#[derive(SimpleObject, Clone)]
pub struct MediaRequestOriginPayload {
    /// Whether a person or a list submitted the request.
    pub kind: MediaRequestOriginKindValue,
    /// The public list that submitted it, or null for any other origin.
    pub public_subscription_id: Option<ID>,
    /// That public list's name, or null when it is no longer followed.
    pub public_list_name: Option<String>,
}

/// A provider's tile colours and abbreviation.
#[derive(SimpleObject, Clone)]
pub struct ListProviderTilePayload {
    /// Background colour.
    pub bg: String,
    /// Text colour.
    pub ink: String,
    /// Short label shown on the tile.
    pub abbr: String,
}

/// One parameter a list needs.
#[derive(SimpleObject, Clone)]
pub struct ListSourceParamPayload {
    /// Parameter key sent back when following the list.
    pub key: String,
    /// Label shown next to the field.
    pub label: String,
    /// How the value is entered.
    #[graphql(name = "type")]
    pub param_type: ListSourceParamTypeValue,
    /// The allowed values of an `ENUM` parameter.
    pub options: Vec<String>,
    /// Whether the list cannot be followed without it.
    pub required: bool,
}

/// One list a provider offers.
#[derive(SimpleObject, Clone)]
pub struct ListProviderItemPayload {
    /// Stable id of the offered list within its provider.
    pub id: String,
    /// Display name.
    pub name: String,
    /// One-line description, or null.
    pub description: Option<String>,
    /// Kinds of title the list can contain.
    pub kinds: Vec<MediaFacetValue>,
    /// Source type sent back when following the list.
    pub source_type: String,
    /// Parameters the list needs.
    pub params: Vec<ListSourceParamPayload>,
    /// Whether the list belongs to one member and cannot be followed publicly.
    pub personal: bool,
    /// How often the list is read, in seconds.
    pub default_interval_seconds: i32,
}

/// A group of a provider's lists that need the same account.
#[derive(SimpleObject, Clone)]
pub struct ListProviderGroupPayload {
    /// Group heading.
    pub label: String,
    /// The account the group's lists need.
    pub auth_badge: ListAuthBadgeValue,
    /// The lists in the group.
    pub items: Vec<ListProviderItemPayload>,
}

/// A caveat shown on a provider's page.
#[derive(SimpleObject, Clone)]
pub struct ListProviderNotePayload {
    /// How prominent the note is.
    pub tone: ListNoteToneValue,
    /// Translation key of the note's text.
    pub text_key: String,
}

/// Maps one named capture group of a URL pattern to a list parameter.
#[derive(SimpleObject, Clone)]
pub struct ListUrlPatternCapturePayload {
    /// Named capture group.
    pub group: String,
    /// Parameter the captured text fills.
    pub param: String,
}

/// A link shape the provider's lists are recognised by.
#[derive(SimpleObject, Clone)]
pub struct ListUrlPatternPayload {
    /// Regular expression matched against the whole link.
    pub pattern: String,
    /// Source type a matching link names.
    pub source_type: String,
    /// Parameters taken from the link.
    pub captures: Vec<ListUrlPatternCapturePayload>,
}

/// A provider public or personal lists can be followed from.
#[derive(SimpleObject, Clone)]
pub struct ListProviderPayload {
    /// Provider key, such as `tmdb` or `imdb`.
    pub provider_type: String,
    /// Display name.
    pub name: String,
    /// One-line summary, or null.
    pub summary: Option<String>,
    /// Longer description, or null.
    pub blurb: Option<String>,
    /// Tile colours, or null for the default tile.
    pub tile: Option<ListProviderTilePayload>,
    /// Kinds of title the provider's lists cover.
    pub coverage: Vec<MediaFacetValue>,
    /// The provider's lists, grouped by the account they need.
    pub groups: Vec<ListProviderGroupPayload>,
    /// Caveats to show.
    pub notes: Vec<ListProviderNotePayload>,
    /// Link shapes that name the provider's lists.
    pub url_patterns: Vec<ListUrlPatternPayload>,
    /// Server-wide settings the provider declares, such as an instance API
    /// key. `isSet` is reported only to callers who manage lists, and a value
    /// is never included here.
    pub config_fields: Vec<ListProviderSettingFieldPayload>,
    /// The key each member supplies to connect their own account, or null
    /// when accounts are connected by signing in at the provider.
    pub member_key: Option<ListMemberKeyPayload>,
}

/// The key a member supplies to connect their own account at a provider. The
/// key itself is write-only and never returned.
#[derive(SimpleObject, Clone)]
pub struct ListMemberKeyPayload {
    /// Label shown next to the key field.
    pub label: String,
    /// Help text, or null.
    pub help_text: Option<String>,
    /// Where the member finds the key at the provider, or null.
    pub help_url: Option<String>,
    /// Whether the member still approves at the provider after the key is accepted.
    pub approval: bool,
}

/// One server-wide setting of a list provider.
#[derive(SimpleObject, Clone)]
pub struct ListProviderSettingFieldPayload {
    /// Setting key sent back when changing it.
    pub key: String,
    /// Label shown next to the field.
    pub label: String,
    /// Help text, or null.
    pub help_text: Option<String>,
    /// How the value is entered.
    #[graphql(name = "type")]
    pub field_type: PluginConfigFieldTypeValue,
    /// Whether the provider cannot fetch without it.
    pub required: bool,
    /// Whether the value is secret. A secret is never returned, only whether
    /// one is stored.
    pub secret: bool,
    /// Whether a value is stored.
    pub is_set: bool,
    /// The stored value of a setting that is not secret, or null.
    pub value: Option<String>,
    /// The choices of a select setting, in the provider's order. Empty for
    /// every other type.
    pub options: Vec<PluginConfigFieldOptionPayload>,
}

/// A list provider's server-wide settings.
#[derive(SimpleObject, Clone)]
pub struct ListProviderSettingsPayload {
    /// Provider key, such as `mdblist`.
    pub provider_type: String,
    /// The provider's server-wide settings.
    pub fields: Vec<ListProviderSettingFieldPayload>,
}

/// One change to a list provider's server-wide setting.
#[derive(InputObject, Clone)]
pub struct ListProviderSettingChangeInput {
    /// Setting key.
    pub key: String,
    /// New value. Null or blank clears the stored value.
    pub value: Option<String>,
}

/// A public list that holds, or held, a title.
#[derive(SimpleObject, Clone)]
pub struct TitleListMembershipPayload {
    /// ID of the followed public list.
    pub subscription_id: ID,
    /// The list's name.
    pub name: String,
    /// What the list's last sync decided about the title.
    pub state: ListMembershipStateValue,
    /// Whether the list created this library title.
    pub added_by_list: bool,
    /// When the title left the list, or null while it is on it.
    pub left_at: Option<DateTime<Utc>>,
}

/// One parameter of a list source.
#[derive(SimpleObject, Clone)]
pub struct ListParamPayload {
    /// Parameter key.
    pub key: String,
    /// Parameter value.
    pub value: String,
}

/// One parameter of a list source, as entered.
#[derive(InputObject, Clone)]
pub struct ListParamInput {
    /// Parameter key.
    pub key: String,
    /// Parameter value.
    pub value: String,
}

/// What a followed list reads.
#[derive(SimpleObject, Clone)]
pub struct ListSourcePayload {
    /// Provider key.
    pub provider: String,
    /// Source type within the provider.
    pub source_type: String,
    /// The source's parameters.
    pub params: Vec<ListParamPayload>,
}

/// Where a list's titles of one kind go.
#[derive(SimpleObject, Clone)]
pub struct ListRoutePayload {
    /// Kind of title the route takes.
    pub kind: MediaFacetValue,
    /// Library the titles go to.
    pub library_id: ID,
    /// Quality profile for new titles, or null for the library default.
    pub quality_profile_id: Option<ID>,
    /// Root folder for new titles, or null for the library default.
    pub root_folder_id: Option<ID>,
    /// Monitoring for new titles.
    pub monitor_type: String,
    /// Minimum availability for new movies, or null for the default.
    pub min_availability: Option<String>,
    /// Whether new series use season folders, or null for the default.
    pub use_season_folders: Option<bool>,
    /// Episode numbering for new anime, or null for the default.
    pub release_numbering: Option<String>,
    /// Tags put on new titles.
    pub tags: Vec<String>,
    /// Required audio languages for new titles, or null when they inherit the
    /// library's and facet's. An empty list requires none. The `original`
    /// token stays unresolved.
    pub required_audio_languages: Option<Vec<String>>,
    /// Preferred audio languages, in order, for new titles, or null when they
    /// inherit. The `original` token stays unresolved.
    pub preferred_audio_languages: Option<Vec<String>>,
}

/// Where a list's titles of one kind go, as entered.
#[derive(InputObject, Clone)]
pub struct ListRouteInput {
    /// Kind of title the route takes.
    pub kind: MediaFacetValue,
    /// Library the titles go to. It must be of the same kind, and the caller
    /// must be allowed to manage its titles.
    pub library_id: ID,
    /// Quality profile for new titles; null uses the library default.
    pub quality_profile_id: Option<ID>,
    /// Root folder for new titles; null uses the library default.
    pub root_folder_id: Option<ID>,
    /// Monitoring for new titles.
    #[graphql(default)]
    pub monitor_type: String,
    /// Minimum availability for new movies; null uses the default.
    pub min_availability: Option<String>,
    /// Whether new series use season folders; null uses the default.
    pub use_season_folders: Option<bool>,
    /// Episode numbering for new anime; null uses the default.
    pub release_numbering: Option<String>,
    /// Tags put on new titles.
    #[graphql(default)]
    pub tags: Vec<String>,
    /// Required audio languages for new titles; null inherits the library's
    /// and facet's, an empty list requires none. A request the list files
    /// carries them. An unknown code is refused with
    /// `LIST_ROUTE_AUDIO_LANGUAGE_UNKNOWN`.
    pub required_audio_languages: Option<Vec<String>>,
    /// Preferred audio languages, in order, for new titles; null or an empty
    /// list inherits. A request the list files carries them. An unknown code
    /// is refused with `LIST_ROUTE_AUDIO_LANGUAGE_UNKNOWN`.
    pub preferred_audio_languages: Option<Vec<String>>,
}

/// A minimum rating from one attributed rating source.
#[derive(SimpleObject, Clone)]
pub struct ListRatingMinimumPayload {
    /// Canonical identifier of the rating source.
    pub source: String,
    /// Inclusive minimum on the named source's native rating scale.
    pub value: f64,
}

/// A minimum rating to require from one supported rating source.
#[derive(InputObject, Clone)]
pub struct ListRatingMinimumInput {
    /// Supported rating source identifier; registered aliases are normalized.
    pub source: String,
    /// Inclusive minimum on the named source's native rating scale.
    pub value: f64,
}

/// One list filter. Only the fields its kind uses are set.
#[derive(SimpleObject, Clone)]
pub struct ListFilterPayload {
    /// Movie, Series, or Anime scope for ratings and canonical exclusions.
    pub facet: Option<MediaFacetValue>,
    /// Whether any rating minimum may pass; false requires every minimum.
    pub match_any: bool,
    /// Attributed minimum ratings; an empty group imposes no restriction.
    pub minimums: Vec<ListRatingMinimumPayload>,
    /// Legacy genre labels without an unambiguous canonical match, retained for correction.
    pub unresolved_labels: Vec<String>,
    /// The filter's kind.
    pub kind: ListFilterKindValue,
    /// Rating scale, for `RATING_AT_LEAST`.
    pub scale: Option<String>,
    /// Minimum rating, for `RATING_AT_LEAST`.
    pub value: Option<f64>,
    /// First year, for `RELEASE_YEAR`.
    pub from: Option<i32>,
    /// Last year, for `RELEASE_YEAR`.
    pub to: Option<i32>,
    /// Genres, formats or languages, for the kinds that take a set.
    pub values: Vec<String>,
}

/// One list filter, as entered. Fields its kind does not use are ignored.
#[derive(InputObject, Clone)]
pub struct ListFilterInput {
    /// Required Movie, Series, or Anime scope for ratings and canonical exclusions.
    pub facet: Option<MediaFacetValue>,
    /// Whether any rating minimum may pass; defaults to requiring every minimum.
    #[graphql(default)]
    pub match_any: bool,
    #[graphql(default)]
    /// Attributed minimum ratings; an empty group imposes no restriction.
    pub minimums: Vec<ListRatingMinimumInput>,
    /// Legacy genre labels without an unambiguous canonical match, retained for correction.
    #[graphql(default)]
    pub unresolved_labels: Vec<String>,
    /// The filter's kind.
    pub kind: ListFilterKindValue,
    /// Rating scale, required for `RATING_AT_LEAST`.
    pub scale: Option<String>,
    /// Minimum rating, required for `RATING_AT_LEAST`.
    pub value: Option<f64>,
    /// First year, for `RELEASE_YEAR`.
    pub from: Option<i32>,
    /// Last year, for `RELEASE_YEAR`.
    pub to: Option<i32>,
    /// Genres, formats or languages, for the kinds that take a set.
    #[graphql(default)]
    pub values: Vec<String>,
}

/// A list's sync bookkeeping.
#[derive(SimpleObject, Clone)]
pub struct ListSyncStatusPayload {
    /// Health as of the last sync.
    pub state: ListSyncStateValue,
    /// When the list was last read, or null.
    pub last_at: Option<DateTime<Utc>>,
    /// When the list is next due, or null.
    pub next_at: Option<DateTime<Utc>>,
    /// Why the last sync failed, for callers who manage lists; otherwise null.
    pub error_message: Option<String>,
    /// When the last sync failed, or null.
    pub error_at: Option<DateTime<Utc>>,
    /// Until when the provider asked for a pause, or null.
    pub paused_until: Option<DateTime<Utc>>,
}

/// How a list's titles are spread across outcomes.
#[derive(SimpleObject, Clone)]
pub struct ListCountsPayload {
    /// Titles on the list.
    pub total: i32,
    /// Titles already in a library.
    pub in_library: i32,
    /// Titles the list added.
    pub added: i32,
    /// Titles the list requested.
    pub requested: i32,
    /// Titles waiting for review.
    pub held: i32,
    /// Titles left out by a filter or a missing route.
    pub filtered: i32,
    /// Titles left out by an exclusion.
    pub excluded: i32,
    /// Titles not matched yet.
    pub unresolved: i32,
}

/// A followed public list or a personal list owned by the current member.
#[derive(SimpleObject, Clone)]
pub struct ListSubscriptionPayload {
    /// ID of the followed list.
    pub id: ID,
    /// `PUBLIC` for an instance list or `PERSONAL` for the current member's list.
    pub scope: ListScopeValue,
    /// Display name.
    pub name: String,
    /// The link the list was followed from, or null.
    pub provider_url: Option<String>,
    /// What the list reads.
    pub source: ListSourcePayload,
    /// Kinds of title the list keeps.
    pub kinds: Vec<MediaFacetValue>,
    /// Whether the list syncs.
    pub enabled: bool,
    /// What a sync does with a new title.
    pub mode: ListModeValue,
    /// Where each kind of title goes.
    pub routes: Vec<ListRoutePayload>,
    /// Filters every title must pass.
    pub filters: Vec<ListFilterPayload>,
    /// Most titles acted on per sync, or null for no cap.
    pub max_per_sync: Option<i32>,
    /// What happens to a title the list added when it leaves the list.
    pub on_leave: ListOnLeaveValue,
    /// How often the list is read, in seconds.
    pub interval_seconds: i32,
    /// Sync bookkeeping.
    pub sync: ListSyncStatusPayload,
    /// Outcome counts as of the last sync.
    pub counts: ListCountsPayload,
    /// When the list was followed.
    pub created_at: DateTime<Utc>,
    /// When the list's settings last changed.
    pub updated_at: DateTime<Utc>,
    /// The linked account a personal list is read through; null for a public list.
    pub account_id: Option<ID>,
}

/// One title on a followed list.
#[derive(SimpleObject, Clone)]
pub struct ListMembershipPayload {
    /// Movie entry within the parent library title, when hydrated.
    pub series_movie_link_id: Option<ID>,
    /// The provider's own key for the title.
    pub item_key: String,
    /// Position on the list, or null.
    pub rank: Option<i32>,
    /// Season the entry names, or null.
    pub season: Option<i32>,
    /// Kind of title.
    pub kind: MediaFacetValue,
    /// What the last sync decided.
    pub state: ListMembershipStateValue,
    /// Short reason for the state, such as a filter name, or null.
    pub state_reason: Option<String>,
    /// The library title's name once the entry is in a library; otherwise the title as the list names it, or null.
    pub display_title: Option<String>,
    /// Year as the list gives it, or null.
    pub year: Option<i32>,
    /// Metadata service title the entry was matched to, or null.
    pub smg_title_id: Option<i64>,
    /// Identifiers the list gives for the title.
    pub external_ids: Vec<ExternalIdPayload>,
    /// Library title, or null.
    pub title_id: Option<ID>,
    /// Request the list submitted, or null.
    pub request_id: Option<ID>,
    /// Whether the list created the library title.
    pub added_by_list: bool,
    /// When the title first appeared on the list.
    pub first_seen_at: DateTime<Utc>,
    /// When a sync last saw the title on the list.
    pub last_seen_at: DateTime<Utc>,
}

/// A page of a list's titles, in list order.
#[derive(SimpleObject, Clone)]
pub struct ListMembershipPagePayload {
    /// Titles currently on the list.
    pub total_count: i32,
    /// The requested page.
    pub items: Vec<ListMembershipPayload>,
}

/// One sync of one list.
#[derive(SimpleObject, Clone)]
pub struct ListSyncRunPayload {
    /// ID of the sync.
    pub id: ID,
    /// When the sync started.
    pub started_at: DateTime<Utc>,
    /// When the sync finished, or null.
    pub finished_at: Option<DateTime<Utc>>,
    /// How it ended.
    pub outcome: ListSyncRunOutcomeValue,
    /// Outcome counts it left.
    pub counts: ListCountsPayload,
    /// Why it failed, for callers who manage lists; otherwise null.
    pub error_message: Option<String>,
}

/// One title the next sync would act on.
#[derive(SimpleObject, Clone)]
pub struct ListPreviewItemPayload {
    /// Canonical identity of the listed title, independent of its destination.
    pub canonical_smg_id: Option<i64>,
    /// Parent series for an associated movie, or null for a standalone title.
    pub series_movie_parent_smg_id: Option<i64>,
    /// Provider-attributed ratings for the preview flyout.
    pub external_ratings: Vec<super::DiscoveryExternalRatingPayload>,
    /// Canonical genre and theme display names.
    pub genres_and_themes: Vec<String>,
    /// Original language, when known.
    pub original_language: Option<String>,
    /// Release or first-air date, when known.
    pub release_date: Option<Date>,
    /// The provider's own key for the title.
    pub item_key: String,
    /// The title as the list names it, or its key when the list gives no name.
    pub display_title: String,
    /// Year as the list gives it, or null.
    pub year: Option<i32>,
    /// Kind of title, or null when the list does not say.
    pub kind: Option<MediaFacetValue>,
    /// Poster link, or null.
    pub poster_url: Option<String>,
}

/// What following a list would do right now. Nothing is written to make it.
#[derive(SimpleObject, Clone)]
pub struct ListPreviewPayload {
    /// Whether the link or source names a list Scryer can follow.
    pub recognized: bool,
    /// Provider key, or null when not recognised.
    pub provider: Option<String>,
    /// Source type, or null when not recognised.
    pub source_type: Option<String>,
    /// The source's parameters.
    pub params: Vec<ListParamPayload>,
    /// Suggested name, or null when not recognised.
    pub name: Option<String>,
    /// Kinds of title the list contains.
    pub kinds: Vec<MediaFacetValue>,
    /// Titles on the list.
    pub total: i32,
    /// Titles already in a library.
    pub in_library: i32,
    /// Titles a filter or a missing route would leave out.
    pub filtered: i32,
    /// Titles an exclusion would leave out.
    pub excluded: i32,
    /// Titles not matched yet.
    pub unresolved: i32,
    /// Titles the next sync would act on, in list order, at most one hundred.
    pub would_add: Vec<ListPreviewItemPayload>,
}

/// A title no list may add.
#[derive(SimpleObject, Clone)]
pub struct ListExclusionPayload {
    /// ID of the exclusion.
    pub id: ID,
    /// Kind of title.
    pub kind: MediaFacetValue,
    /// Identifiers the exclusion matches on.
    pub external_ids: Vec<ExternalIdPayload>,
    /// The title's name.
    pub display_title: String,
    /// The title's year, or null.
    pub year: Option<i32>,
    /// Which lists it applies to.
    pub scope: ListExclusionScopeValue,
    /// The public list a `LIST` exclusion belongs to, or null.
    pub subscription_id: Option<ID>,
    /// That list's name, or null.
    pub subscription_name: Option<String>,
    /// When the exclusion was made.
    pub created_at: DateTime<Utc>,
}

/// Lists a sync was started for.
#[derive(SimpleObject, Clone)]
pub struct ListSyncEnqueuedPayload {
    /// IDs of the lists now due.
    pub subscription_ids: Vec<ID>,
}

/// The member a list policy belongs to.
#[derive(SimpleObject, Clone)]
pub struct ListMemberPayload {
    /// ID of the user.
    pub id: ID,
    /// Login username.
    pub username: String,
}

/// One member's list policy.
#[derive(SimpleObject, Clone)]
pub struct MemberListPolicyPayload {
    /// The member.
    pub user: ListMemberPayload,
    /// How the member's personal-list requests are admitted.
    pub policy: ListPolicyValue,
    /// Requests the member's lists submitted in the last thirty days.
    #[graphql(name = "listRequestsLast30d")]
    pub list_requests_last_30d: i32,
}

/// A list source to preview.
#[derive(InputObject, Clone)]
pub struct ListSourceInput {
    /// Linked account owned by the caller, required for personal source previews.
    pub credential_id: Option<ID>,
    /// Provider key; with `sourceType`, names the source directly.
    pub provider: Option<String>,
    /// Source type within the provider.
    pub source_type: Option<String>,
    /// The source's parameters.
    #[graphql(default)]
    pub params: Vec<ListParamInput>,
    /// A link to recognise when provider and source type are not given.
    pub url: Option<String>,
}

/// A public or owner-linked personal list to follow.
#[derive(InputObject, Clone)]
pub struct SubscribeListInput {
    /// Linked account owned by the caller, required when scope is PERSONAL.
    pub credential_id: Option<ID>,
    /// `PERSONAL` requires an account owned by the caller.
    pub scope: ListScopeValue,
    /// Provider key; with `sourceType`, names the source directly.
    pub provider: Option<String>,
    /// Source type within the provider.
    pub source_type: Option<String>,
    /// The source's parameters.
    #[graphql(default)]
    pub params: Vec<ListParamInput>,
    /// The link the list was found at; recognised when provider and source
    /// type are not given, and kept as the link back.
    pub url: Option<String>,
    /// Display name; null uses the list's own name.
    pub name: Option<String>,
    /// Kinds of title to keep; null keeps every kind the list contains.
    pub kinds: Option<Vec<MediaFacetValue>>,
    /// What a sync does with a new title. `SEARCH`, `ADD` or `HOLD`.
    pub mode: ListModeValue,
    /// Where each kind of title goes. A kind with no route is never added.
    #[graphql(default)]
    pub routes: Vec<ListRouteInput>,
    /// Filters every title must pass.
    #[graphql(default)]
    pub filters: Vec<ListFilterInput>,
    /// Most titles acted on per sync; null for no cap.
    pub max_per_sync: Option<i32>,
    /// What happens to a title the list added when it leaves the list.
    pub on_leave: ListOnLeaveValue,
}

/// Changes to a followed public list or an owned personal list. Omitted fields stay as they are.
#[derive(InputObject, Clone)]
pub struct UpdateListSubscriptionInput {
    /// New display name.
    pub name: Option<String>,
    /// Kinds of title to keep.
    pub kinds: Option<Vec<MediaFacetValue>>,
    /// What a sync does with a new title.
    pub mode: Option<ListModeValue>,
    /// Replacement routes.
    pub routes: Option<Vec<ListRouteInput>>,
    /// Replacement filters.
    pub filters: Option<Vec<ListFilterInput>>,
    /// Most titles acted on per sync; null lifts the cap.
    #[graphql(default)]
    pub max_per_sync: MaybeUndefined<i32>,
    /// What happens to a title the list added when it leaves the list.
    pub on_leave: Option<ListOnLeaveValue>,
}

/// A title no list may add.
#[derive(InputObject, Clone)]
pub struct AddListExclusionInput {
    /// Kind of title.
    pub kind: MediaFacetValue,
    /// Identifiers to match on; at least one.
    pub external_ids: Vec<ExternalIdInput>,
    /// The title's name.
    pub display_title: String,
    /// The title's year.
    pub year: Option<i32>,
    /// Every list, or one public list.
    pub scope: ListExclusionScopeValue,
    /// The public list, for a `LIST` exclusion.
    pub subscription_id: Option<ID>,
}

/// One list owned by the linked provider account.
#[derive(SimpleObject)]
pub struct ListAccountSourcePayload {
    /// The provider's list identifier.
    pub id: String,
    /// Display name of the list.
    pub name: String,
    /// Media kinds the list contains.
    pub kinds: Vec<MediaFacetValue>,
    /// Source type to use when following this list.
    pub source_type: String,
    /// Provider parameters to use when following this list.
    pub params: Vec<ListParamPayload>,
}
/// A personal status collection offered by a provider account.
#[derive(SimpleObject)]
pub struct ListAccountStatusPayload {
    /// The provider's status identifier.
    pub key: String,
    /// Display name of the status.
    pub label: String,
    /// Media kinds the status contains.
    pub kinds: Vec<MediaFacetValue>,
    /// Source type to use when following this status.
    pub source_type: String,
    /// Provider parameters to use when following this status.
    pub params: Vec<ListParamPayload>,
}
/// Health of a linked list account.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum UserListAccountStatusValue {
    /// The account works.
    Active,
    /// The provider grant expired; the member must reconnect.
    Expired,
    /// The provider grant was revoked; the member must reconnect.
    Revoked,
}

impl UserListAccountStatusValue {
    pub fn from_domain(value: UserListAccountStatus) -> Self {
        match value {
            UserListAccountStatus::Active => Self::Active,
            UserListAccountStatus::Expired => Self::Expired,
            UserListAccountStatus::Revoked => Self::Revoked,
        }
    }
}

/// The answer to one poll of an account-link session.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum ListAccountPollStatusValue {
    /// The member has not finished authorizing yet; poll again.
    Pending,
    /// The account is linked and returned with this answer.
    Linked,
    /// Another request for the same link is checking the provider; poll again.
    Busy,
    /// The provider or this instance could not answer just now; poll again more slowly.
    Unavailable,
    /// The provider asked for fewer requests; poll again later.
    RateLimited,
}

impl ListAccountPollStatusValue {
    pub fn from_application(value: ListAccountPollStatus) -> Self {
        match value {
            ListAccountPollStatus::Pending => Self::Pending,
            ListAccountPollStatus::Linked => Self::Linked,
            ListAccountPollStatus::Busy => Self::Busy,
            ListAccountPollStatus::Unavailable => Self::Unavailable,
            ListAccountPollStatus::RateLimited => Self::RateLimited,
        }
    }
}

/// A linked account visible only to its owner, without credentials.
#[derive(SimpleObject)]
pub struct ListAccountPayload {
    /// Local account identifier.
    pub id: ID,
    /// Provider identifier.
    pub provider: String,
    /// Stable account identity returned by the provider.
    pub external_user_id: String,
    /// Provider username.
    pub username: String,
    /// Optional provider display name.
    pub display_name: Option<String>,
    /// Account health; anything other than ACTIVE needs a reconnect.
    pub status: UserListAccountStatusValue,
    /// Safe explanation of an account problem.
    pub error_message: Option<String>,
    /// When this account was first linked.
    pub linked_at: DateTime<Utc>,
    /// When a list last used this account.
    pub last_used_at: Option<DateTime<Utc>>,
    /// Lists owned by this account, populated by the account detail query.
    pub owned_lists: Vec<ListAccountSourcePayload>,
    /// Personal status collections, populated by the account detail query.
    pub statuses: Vec<ListAccountStatusPayload>,
}

/// The providers whose account lists have a shape of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AccountListProvider {
    Trakt,
    Anilist,
    Tmdb,
    Mdblist,
    Plex,
    /// Any other provider; providers come from plugins.
    Other,
}

impl AccountListProvider {
    /// The provider a plugin's key names.
    fn parse(key: &str) -> Self {
        match key {
            "trakt" => Self::Trakt,
            "anilist" => Self::Anilist,
            "tmdb" => Self::Tmdb,
            "mdblist" => Self::Mdblist,
            "plex" => Self::Plex,
            _ => Self::Other,
        }
    }
}

/// How a member's own list is followed: the source type and the parameter
/// that carries the list's id, as the provider's plugin declares them.
struct OwnedListSource {
    source_type: &'static str,
    param: Option<&'static str>,
}

impl OwnedListSource {
    fn of(provider: AccountListProvider) -> Self {
        let (source_type, param) = match provider {
            AccountListProvider::Trakt => ("my_list", Some("list")),
            AccountListProvider::Anilist => ("custom_list", Some("list")),
            AccountListProvider::Tmdb => ("account_list", Some("list_id")),
            AccountListProvider::Mdblist => ("my_list", Some("list_id")),
            AccountListProvider::Plex => ("watchlist", None),
            AccountListProvider::Other => ("list", Some("list_id")),
        };
        Self { source_type, param }
    }
}

impl ListAccountPayload {
    pub fn from_view(view: scryer_application::lists::accounts::ListAccountView) -> Self {
        let account = view.account;
        let provider = AccountListProvider::parse(&account.provider);
        let owned_source = OwnedListSource::of(provider);
        let owned_lists = view
            .sources
            .owned_lists
            .into_iter()
            .map(|list| ListAccountSourcePayload {
                params: owned_source
                    .param
                    .map(|key| ListParamPayload {
                        key: key.into(),
                        value: list.id.clone(),
                    })
                    .into_iter()
                    .collect(),
                id: list.id,
                name: list.name,
                kinds: list
                    .kinds
                    .into_iter()
                    .map(|kind| {
                        MediaFacetValue::from_domain(scryer_application::lists::catalog::facet_of(
                            kind,
                        ))
                    })
                    .collect(),
                source_type: owned_source.source_type.into(),
            })
            .collect();
        let statuses = view
            .sources
            .statuses
            .into_iter()
            .map(|status| {
                let (source_type, params) = if provider == AccountListProvider::Anilist {
                    (
                        "status".into(),
                        vec![ListParamPayload {
                            key: "status".into(),
                            value: status.key.clone(),
                        }],
                    )
                } else {
                    (status.key.clone(), Vec::new())
                };
                ListAccountStatusPayload {
                    key: status.key,
                    label: status.label,
                    kinds: status
                        .kinds
                        .into_iter()
                        .map(|kind| {
                            MediaFacetValue::from_domain(
                                scryer_application::lists::catalog::facet_of(kind),
                            )
                        })
                        .collect(),
                    source_type,
                    params,
                }
            })
            .collect();
        Self {
            id: account.id.into(),
            provider: account.provider,
            external_user_id: account.external_user_id,
            username: account.username,
            display_name: account.display_name,
            status: UserListAccountStatusValue::from_domain(account.status),
            error_message: account.error_message,
            linked_at: account.linked_at,
            last_used_at: account.last_used_at,
            owned_lists,
            statuses,
        }
    }
}
/// A short-lived account-link session bound to the current member.
#[derive(SimpleObject)]
pub struct ListAccountLinkPayload {
    /// Opaque local session identifier.
    pub session_id: ID,
    /// State that must match the callback before completion.
    pub state: String,
    /// Provider authorization URL to open.
    pub authorize_url: String,
    /// Exact origin allowed to send the authorization result.
    pub authorization_origin: String,
    /// Session expiry time.
    pub expires_at: DateTime<Utc>,
    /// Whether this provider completes by polling.
    pub poll_required: bool,
}
impl From<scryer_application::lists::accounts::ListAccountLink> for ListAccountLinkPayload {
    fn from(link: scryer_application::lists::accounts::ListAccountLink) -> Self {
        Self {
            session_id: link.session_id.into(),
            state: link.state,
            authorize_url: link.authorize_url,
            authorization_origin: link.authorization_origin,
            expires_at: link.expires_at,
            poll_required: link.poll_required,
        }
    }
}
/// The result of polling a personal account-link session.
#[derive(SimpleObject)]
pub struct ListAccountPollPayload {
    /// Whether the link completed, is still pending, or should be polled again later.
    pub status: ListAccountPollStatusValue,
    /// The linked account when authorization completed.
    pub account: Option<ListAccountPayload>,
}
/// Where linking with a member's own key left the member: linked, or waiting
/// for their approval at the provider. Exactly one field is set.
#[derive(SimpleObject)]
pub struct ListAccountKeyLinkPayload {
    /// The linked account, when the key alone connects it.
    pub account: Option<ListAccountPayload>,
    /// The session to continue, when the provider still wants the member's approval.
    pub link: Option<ListAccountLinkPayload>,
}
/// Write-only provider application settings, with secret presence only.
#[derive(SimpleObject)]
pub struct ListProviderAppPayload {
    /// Provider identifier.
    pub provider: String,
    /// Configured OAuth application client identifier.
    pub client_id: Option<String>,
    /// Configured callback URL on this instance.
    pub redirect_uri: Option<String>,
    /// Whether a secret is configured; its value is never returned.
    pub client_secret_set: bool,
    /// Whether the operator's application overrides the default linking flow.
    pub enabled: bool,
}
impl From<scryer_application::lists::provider_apps::ListProviderAppView>
    for ListProviderAppPayload
{
    fn from(app: scryer_application::lists::provider_apps::ListProviderAppView) -> Self {
        Self {
            provider: app.provider,
            client_id: app.client_id,
            redirect_uri: app.redirect_uri,
            client_secret_set: app.client_secret_set,
            enabled: app.enabled,
        }
    }
}

#[cfg(test)]
mod account_projection_tests {
    use super::*;
    use scryer_application::lists::accounts::ListAccountView;
    fn project(provider: &str, sources: serde_json::Value) -> ListAccountPayload {
        let now = Utc::now();
        ListAccountPayload::from_view(ListAccountView {
            account: scryer_domain::UserListAccount {
                id: "account".into(),
                user_id: "owner".into(),
                provider: provider.into(),
                external_user_id: "provider-member".into(),
                username: "member".into(),
                display_name: None,
                credential: Default::default(),
                status: scryer_domain::UserListAccountStatus::Active,
                error_message: None,
                linked_at: now,
                last_used_at: None,
                last_refresh_at: None,
                updated_at: now,
            },
            sources: serde_json::from_value(sources).unwrap(),
        })
    }
    #[test]
    fn owned_list_parameters_match_completed_provider_descriptors() {
        // Trakt's my_list and AniList's custom_list both declare `list`;
        // TMDb's account_list and MDBList's my_list declare `list_id`.
        for (provider, source, param, id, kind) in [
            ("trakt", "my_list", "list", "42", "movie"),
            ("anilist", "custom_list", "list", "Weekend anime", "anime"),
            ("tmdb", "account_list", "list_id", "42", "movie"),
            ("mdblist", "my_list", "list_id", "42", "movie"),
            // A provider without a shape of its own.
            ("simkl", "list", "list_id", "42", "movie"),
        ] {
            let payload = project(
                provider,
                serde_json::json!({"external_user_id":"provider-member","username":"member","owned_lists":[{"id":id,"name":"Fixture list","kinds":[kind]}]}),
            );
            let list = &payload.owned_lists[0];
            assert_eq!(list.source_type, source);
            assert_eq!(list.params.len(), 1);
            assert_eq!(list.params[0].key, param);
            assert_eq!(list.params[0].value, id);
        }
    }
    #[test]
    fn provider_statuses_preserve_native_source_shapes() {
        for (provider, key, source, param) in [
            ("anilist", "planning", "status", Some("status")),
            ("mal", "status:plan_to_watch", "status:plan_to_watch", None),
            ("simkl", "plantowatch", "plantowatch", None),
        ] {
            let payload = project(
                provider,
                serde_json::json!({"external_user_id":"provider-member","username":"member","statuses":[{"key":key,"label":"Plan to watch","kinds":["anime"]}]}),
            );
            let status = &payload.statuses[0];
            assert_eq!(status.source_type, source);
            if let Some(param) = param {
                assert_eq!(status.params[0].key, param);
                assert_eq!(status.params[0].value, key);
            } else {
                assert!(status.params.is_empty());
            }
        }
        // Plex verifies an account but offers its watchlist through its
        // parameterless personal manifest item, not an invented owned list.
        let plex = project(
            "plex",
            serde_json::json!({"external_user_id":"provider-member","username":"member"}),
        );
        assert!(plex.owned_lists.is_empty());
        assert!(plex.statuses.is_empty());
    }
}
