//! Public list use cases: the provider catalog, following and editing public
//! lists, previews, sync-now, exclusions, and members' list policies.
//!
//! Anyone signed in may read public subscriptions and their sync history:
//! they belong to the instance, not to a member. A list's titles are shown
//! only where the reader may view the library they went to, and a route to a
//! library the reader cannot view names that library and nothing more.
//! Changing any of it needs the `manage_lists` app permission, and a route may
//! target only a library the actor may manage titles in. Personal
//! subscriptions never pass through here; a personal id answers "not found",
//! the same as a missing one. Every read and write here is refused while the
//! experimental-features switch is off.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{Duration, Utc};
use scryer_domain::{
    AppPermission, ExternalId, Id, LibraryPermission, ListCounts, ListExclusion,
    ListExclusionScope, ListFilter, ListMembership, ListMembershipState, ListMode, ListOnLeave,
    ListPolicy, ListRoute, ListScope, ListSubscription, ListSyncRun, ListSyncState, ListSyncStatus,
    MediaFacet, MediaRequestOrigin, User, UserListPolicy,
};

use super::catalog::{
    ClassifiedSource, ListProviderManifest, RecognizedListUrl, classify_public_source,
    member_only_providers, merge_provider_catalog, recognize_url,
};
use super::evaluate::{ItemDecision, evaluate_for, rows_shown_with};
use super::fetch::{FetchedList, fetch_list};
use super::gateway::{
    GatewayListChartSource, GatewayListItemResolver, LIST_CHART_LANGUAGE, ListChartCatalogEntry,
};
use super::ports::ListSubscriptionQuery;
use super::refusal::{ListReason, refused};
use super::resolve::resolve_items;
use super::runtime::{AppListActions, AppListLibraryLookup};
use super::sync::{deleted_additions, without_rows};
use crate::jobs::JobKey;
use crate::url_redaction::{redact_optional_url_credentials, redact_url_credentials};
use crate::{AppError, AppResult, AppUseCase, MediaRequestQuery};

/// The largest page of memberships one read returns.
pub const LIST_MEMBERSHIP_PAGE_MAX: usize = 500;
/// The most sync runs one read returns. Housekeeping keeps a week of runs, so
/// this leaves room for a list that syncs every ten minutes.
pub const LIST_SYNC_RUNS_MAX: usize = 1000;
/// How many titles a preview lists as would-be adds.
pub const LIST_PREVIEW_WOULD_ADD_MAX: usize = 100;
/// The window `list_requests_last_30d` counts over.
const MEMBER_POLICY_WINDOW_DAYS: i64 = 30;
/// Every configuration event a list setting writes names a resource with
/// this prefix, which is how the event feed knows to show it to whoever
/// manages lists.
pub(crate) const LIST_CONFIGURATION_RESOURCE_PREFIX: &str = "list_";
const LIST_EXCLUSION_RESOURCE: &str = "list_exclusion";
const LIST_MEMBER_POLICY_RESOURCE: &str = "list_member_policy";
/// How long a chart catalog the gateway returned is served without asking
/// again.
const LIST_CHART_CATALOG_TTL: std::time::Duration = std::time::Duration::from_mins(10);
/// How long after a failed chart catalog fetch readers are answered without
/// asking the gateway again, so readers queued behind a failing fetch do not
/// each wait out their own failure.
const LIST_CHART_CATALOG_FAILURE_HOLD: std::time::Duration = std::time::Duration::from_secs(30);

#[derive(Default)]
struct ListChartCatalogState {
    last_good: Option<(tokio::time::Instant, Vec<ListChartCatalogEntry>)>,
    last_failure: Option<(tokio::time::Instant, AppError)>,
}

/// The gateway's last successful chart catalog. Concurrent readers of a stale
/// or empty cache share one fetch. A failed fetch is never stored as a
/// catalog: the last successful answer is served instead. For a short hold
/// after a failure, readers get that same answer (or the same error when
/// there is no catalog) without a new fetch; after the hold the next read
/// asks again.
#[derive(Default)]
pub(crate) struct ListChartCatalogCache {
    state: tokio::sync::Mutex<ListChartCatalogState>,
}

impl ListChartCatalogCache {
    /// The cached catalog while it is fresh; otherwise the result of `fetch`,
    /// which replaces it on success. A failed fetch answers with the last
    /// successful catalog, or with the error when there is none.
    pub(crate) async fn get<Fetch>(&self, fetch: Fetch) -> AppResult<Vec<ListChartCatalogEntry>>
    where
        Fetch: std::future::Future<Output = AppResult<Vec<ListChartCatalogEntry>>>,
    {
        let mut state = self.state.lock().await;
        if let Some((fetched_at, charts)) = state.last_good.as_ref()
            && fetched_at.elapsed() < LIST_CHART_CATALOG_TTL
        {
            return Ok(charts.clone());
        }
        if let Some((failed_at, error)) = state.last_failure.as_ref()
            && failed_at.elapsed() < LIST_CHART_CATALOG_FAILURE_HOLD
        {
            return match state.last_good.as_ref() {
                Some((_, charts)) => Ok(charts.clone()),
                None => Err(error.clone()),
            };
        }
        match fetch.await {
            Ok(charts) => {
                state.last_good = Some((tokio::time::Instant::now(), charts.clone()));
                state.last_failure = None;
                Ok(charts)
            }
            Err(error) => {
                state.last_failure = Some((tokio::time::Instant::now(), error.clone()));
                match state.last_good.as_ref() {
                    Some((_, charts)) => {
                        tracing::warn!(
                            error = %error,
                            "list chart catalog is unavailable; serving the last catalog"
                        );
                        Ok(charts.clone())
                    }
                    None => Err(error),
                }
            }
        }
    }
}

/// What a new public follow says.
#[derive(Clone, Debug, Default)]
pub struct PublicListInput {
    pub provider: Option<String>,
    pub source_type: Option<String>,
    pub params: BTreeMap<String, String>,
    /// A pasted link; used to name the source when provider and source type
    /// are not given, and kept as the subscription's link back.
    pub url: Option<String>,
    pub name: Option<String>,
    /// Narrows the kinds the source declares. `None` keeps them all.
    pub kinds: Option<Vec<MediaFacet>>,
    pub mode: ListMode,
    pub routes: Vec<ListRoute>,
    pub filters: Vec<ListFilter>,
    pub max_per_sync: Option<u32>,
    pub on_leave: ListOnLeave,
}

/// An edit of a public follow. `None` leaves a field alone; `max_per_sync`
/// is `Some(None)` to lift the cap.
#[derive(Clone, Debug, Default)]
pub struct PublicListPatch {
    pub name: Option<String>,
    pub kinds: Option<Vec<MediaFacet>>,
    pub mode: Option<ListMode>,
    pub routes: Option<Vec<ListRoute>>,
    pub filters: Option<Vec<ListFilter>>,
    pub max_per_sync: Option<Option<u32>>,
    pub on_leave: Option<ListOnLeave>,
}

/// A source to preview before following it.
#[derive(Clone, Debug, Default)]
pub struct ListSourceDraft {
    pub preview_filters: Vec<ListFilter>,
    pub preview_kinds: Option<Vec<MediaFacet>>,
    pub preview_max_per_sync: Option<u32>,
    pub provider: Option<String>,
    pub source_type: Option<String>,
    pub params: BTreeMap<String, String>,
    pub url: Option<String>,
    pub credential_id: Option<String>,
}

/// One title the next sync would act on.
#[derive(Clone, Debug, PartialEq)]
pub struct ListPreviewItem {
    pub canonical_smg_id: Option<i64>,
    pub series_movie: Option<scryer_domain::ListSeriesMovieTarget>,
    pub facts: Option<super::resolve::ListMetadataFacts>,
    pub item_key: String,
    pub display_title: Option<String>,
    pub year: Option<i32>,
    pub kind: Option<MediaFacet>,
    pub poster_url: Option<String>,
}

/// What following a source would do right now. Nothing is written to make it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListPreview {
    pub recognized: bool,
    pub provider: Option<String>,
    pub source_type: Option<String>,
    pub params: BTreeMap<String, String>,
    pub name: Option<String>,
    pub kinds: Vec<MediaFacet>,
    pub total: u64,
    pub in_library: u64,
    pub filtered: u64,
    pub excluded: u64,
    pub unresolved: u64,
    pub would_add: Vec<ListPreviewItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListMembershipPage {
    pub total_count: u64,
    pub items: Vec<ListMembership>,
}

/// A new exclusion, as a manager enters it.
#[derive(Clone, Debug)]
pub struct NewListExclusionInput {
    pub kind: MediaFacet,
    pub external_ids: Vec<ExternalId>,
    pub display_title: String,
    pub year: Option<i32>,
    pub scope: ListExclusionScope,
}

/// An exclusion with the name of the public list it is scoped to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListExclusionView {
    pub exclusion: ListExclusion,
    pub subscription_name: Option<String>,
}

/// One member's list policy and how much their lists have asked for lately.
#[derive(Clone, Debug)]
pub struct MemberListPolicy {
    pub user: User,
    pub policy: ListPolicy,
    pub list_requests_last_30d: u64,
}

fn not_found() -> AppError {
    AppError::not_found_reason(
        crate::error_reasons::lists::SUBSCRIPTION_NOT_FOUND,
        "list subscription not found",
    )
}

fn trimmed(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// What a viewer without `manage_lists` sees of a public subscription: the
/// state, not the provider's failure text or the change fingerprint, and the
/// source link and parameters without any credential they carry.
pub fn redact_for_viewer(mut subscription: ListSubscription, can_manage: bool) -> ListSubscription {
    subscription.sync.fetch_fingerprint = None;
    subscription.credential_id = None;
    if !can_manage {
        subscription.sync.error_message = None;
        subscription.provider_url = redact_optional_url_credentials(subscription.provider_url);
        for value in subscription.source.params.values_mut() {
            *value = redact_url_credentials(value);
        }
    }
    subscription
}

/// Blank the settings of every route into a library the reader cannot view.
/// The route keeps its kind and library id, which the reader already sees.
pub fn redact_hidden_routes(
    mut subscription: ListSubscription,
    viewable_libraries: &HashSet<String>,
) -> ListSubscription {
    for route in &mut subscription.routes {
        if viewable_libraries.contains(&route.library_id) {
            continue;
        }
        route.quality_profile_id = None;
        route.root_folder_id = None;
        route.monitor_type = String::new();
        route.min_availability = None;
        route.use_season_folders = None;
        route.release_numbering = None;
        route.tags = Vec::new();
        route.required_audio_languages = None;
        route.preferred_audio_languages = None;
    }
    subscription
}

/// The memberships a reader may see. A row belongs to the library its title
/// is in, or, before it has a title, to the library its kind is routed to. A
/// row in a library the reader cannot view is dropped; a row with neither a
/// title nor a route names only what the provider's list shows.
pub fn visible_memberships(
    subscription: &ListSubscription,
    rows: Vec<ListMembership>,
    title_libraries: &HashMap<String, String>,
    viewable_libraries: &HashSet<String>,
) -> Vec<ListMembership> {
    rows.into_iter()
        .filter(|row| {
            let library = row
                .title_id
                .as_ref()
                .and_then(|title_id| title_libraries.get(title_id))
                .or_else(|| {
                    subscription
                        .routes
                        .iter()
                        .find(|route| route.kind == row.kind)
                        .map(|route| &route.library_id)
                });
            library.is_none_or(|library| viewable_libraries.contains(library))
        })
        .collect()
}

/// Name each entry that is in a library by its library title, which carries
/// the metadata service's name where a list may spell the title in its
/// original language. A movie within a series keeps the name the list gave,
/// since its library title is the series.
pub fn name_by_library_title(rows: &mut [ListMembership], title_names: &HashMap<String, String>) {
    for row in rows {
        if row.series_movie.is_some() {
            continue;
        }
        let name = row
            .title_id
            .as_ref()
            .and_then(|title_id| title_names.get(title_id))
            .map(|name| name.trim())
            .filter(|name| !name.is_empty());
        if let Some(name) = name {
            row.display_title = Some(name.to_string());
        }
    }
}

/// A page of memberships in list order: ranked items first by rank, then
/// the rest in the order they were first seen.
pub fn membership_page(
    mut rows: Vec<ListMembership>,
    limit: usize,
    offset: usize,
) -> ListMembershipPage {
    rows.sort_by(|left, right| {
        let rank = |row: &ListMembership| row.rank.unwrap_or(i64::MAX);
        rank(left)
            .cmp(&rank(right))
            .then(left.first_seen_at.cmp(&right.first_seen_at))
            .then(left.item_key.cmp(&right.item_key))
    });
    let total_count = rows.len() as u64;
    let limit = limit.clamp(1, LIST_MEMBERSHIP_PAGE_MAX);
    ListMembershipPage {
        total_count,
        items: rows.into_iter().skip(offset).take(limit).collect(),
    }
}

/// Check the settings every public follow must satisfy, apart from routes'
/// library checks. Returns the kinds the follow keeps.
pub fn validate_public_settings(
    declared_kinds: &[MediaFacet],
    kinds: Option<&[MediaFacet]>,
    mode: ListMode,
    routes: &[ListRoute],
    max_per_sync: Option<u32>,
) -> AppResult<Vec<MediaFacet>> {
    if matches!(mode, ListMode::Request | ListMode::Discover) {
        return Err(refused(
            ListReason::ModeNotAllowed,
            "a public list can search, add, or hold for review",
        ));
    }
    let kinds = match kinds {
        Some(kinds) if !kinds.is_empty() => {
            let mut kept = Vec::new();
            for kind in kinds {
                if !declared_kinds.is_empty() && !declared_kinds.contains(kind) {
                    return Err(refused(
                        ListReason::KindNotInList,
                        format!("this list does not contain {} titles", kind.as_str()),
                    ));
                }
                if !kept.contains(kind) {
                    kept.push(kind.clone());
                }
            }
            kept
        }
        _ => declared_kinds.to_vec(),
    };
    if kinds.is_empty() {
        return Err(refused(
            ListReason::KindsRequired,
            "choose at least one kind of title",
        ));
    }
    let mut seen = Vec::new();
    for route in routes {
        if !kinds.contains(&route.kind) {
            return Err(refused(
                ListReason::RouteKindNotKept,
                format!(
                    "a route targets {} titles, which this list does not keep",
                    route.kind.as_str()
                ),
            ));
        }
        if seen.contains(&route.kind) {
            return Err(refused(
                ListReason::RouteKindDuplicated,
                format!("only one route per kind; {} has two", route.kind.as_str()),
            ));
        }
        if route.library_id.trim().is_empty() {
            return Err(refused(
                ListReason::RouteLibraryRequired,
                "a route needs a library",
            ));
        }
        seen.push(route.kind.clone());
    }
    if max_per_sync == Some(0) {
        return Err(refused(
            ListReason::SyncCapInvalid,
            "the per-sync cap must be at least 1",
        ));
    }
    Ok(kinds)
}

/// Fetch display facts only for visible candidates that filtering has not enriched.
async fn enrich_preview_candidates(
    evaluated: &mut [super::evaluate::EvaluatedItem],
    resolver: &dyn super::resolve::ListItemResolver,
) -> AppResult<()> {
    let positions = evaluated
        .iter()
        .enumerate()
        .filter(|(_, item)| matches!(item.decision, ItemDecision::Candidate))
        .take(LIST_PREVIEW_WOULD_ADD_MAX)
        .filter(|(_, item)| item.item.facts.is_none())
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if positions.is_empty() {
        return Ok(());
    }
    let mut items = positions
        .iter()
        .map(|index| evaluated[*index].item.clone())
        .collect::<Vec<_>>();
    resolver.enrich(&mut items).await?;
    for (index, item) in positions.into_iter().zip(items) {
        evaluated[index].item.facts = item.facts;
    }
    Ok(())
}

/// Summarise one evaluated list into a preview. Would-be adds are the items
/// the next sync acts on: candidates within the cap, in list order.
pub fn summarize_preview(
    evaluated: &[super::evaluate::EvaluatedItem],
    posters: &HashMap<String, String>,
) -> ListPreview {
    let mut preview = ListPreview {
        total: evaluated.len() as u64,
        ..ListPreview::default()
    };
    for item in evaluated {
        match &item.decision {
            ItemDecision::Excluded => preview.excluded += 1,
            ItemDecision::Filtered { .. } => preview.filtered += 1,
            ItemDecision::InLibrary { .. } => preview.in_library += 1,
            ItemDecision::Keep {
                state: ListMembershipState::Added,
            } => preview.in_library += 1,
            ItemDecision::Unresolved => preview.unresolved += 1,
            ItemDecision::Candidate => {
                if preview.would_add.len() < LIST_PREVIEW_WOULD_ADD_MAX {
                    let key = &item.item.item.item_key;
                    preview.would_add.push(ListPreviewItem {
                        canonical_smg_id: item.item.smg_title_id,
                        series_movie: item.item.series_movie.clone(),
                        facts: item.item.facts.clone(),
                        item_key: key.clone(),
                        display_title: item.item.display_title(),
                        year: item.item.item.year,
                        kind: item.item.kind.clone(),
                        poster_url: posters
                            .get(key)
                            .filter(|url| !url.trim().is_empty())
                            .cloned()
                            .or_else(|| item.item.facts.as_ref()?.poster_url.clone()),
                    });
                }
            }
            ItemDecision::Keep { .. } | ItemDecision::Deferred => {}
        }
    }
    preview
}

/// How many list-originated requests each member submitted since `since`.
pub fn list_request_counts(
    requests: &[scryer_domain::MediaRequest],
    since: chrono::DateTime<Utc>,
) -> HashMap<String, u64> {
    let mut counts = HashMap::new();
    for request in requests {
        if request.origin != MediaRequestOrigin::Manual && request.created_at >= since {
            *counts
                .entry(request.created_by_user_id.clone())
                .or_default() += 1;
        }
    }
    counts
}

fn draft_subscription(
    actor: &User,
    classified: &ClassifiedSource,
    kinds: Vec<MediaFacet>,
    routes: Vec<ListRoute>,
) -> ListSubscription {
    let now = Utc::now();
    ListSubscription {
        id: Id::new().0,
        scope: ListScope::Public,
        owner_user_id: actor.id.clone(),
        source: classified.source.clone(),
        name: classified.name.clone(),
        provider_url: None,
        kinds,
        enabled: true,
        mode: ListMode::Add,
        routes,
        filters: Vec::new(),
        max_per_sync: None,
        on_leave: ListOnLeave::Keep,
        interval_seconds: i64::try_from(classified.interval_seconds).unwrap_or(i64::MAX),
        sync: ListSyncStatus::default(),
        counts: ListCounts::default(),
        credential_id: None,
        created_at: now,
        updated_at: now,
    }
}

/// A route for every kind, so a draft preview filters nothing for want of a
/// route.
pub(super) fn preview_routes(kinds: &[MediaFacet]) -> Vec<ListRoute> {
    kinds
        .iter()
        .map(|kind| ListRoute {
            kind: kind.clone(),
            library_id: String::new(),
            quality_profile_id: None,
            root_folder_id: None,
            monitor_type: String::new(),
            min_availability: None,
            use_season_folders: None,
            release_numbering: None,
            tags: Vec::new(),
            required_audio_languages: None,
            preferred_audio_languages: None,
        })
        .collect()
}

fn same_source(left: &ListSubscription, right: &ClassifiedSource) -> bool {
    left.source.provider == right.source.provider
        && left.source.source_type == right.source.source_type
        && left.source.params == right.source.params
}

impl AppUseCase {
    async fn can_manage_lists(&self, actor: &User) -> AppResult<bool> {
        match self
            .require_app_permission(actor, AppPermission::ManageLists)
            .await
        {
            Ok(()) => Ok(true),
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => Ok(false),
            Err(error) => Err(error),
        }
    }

    async fn list_chart_catalog(&self) -> Vec<ListChartCatalogEntry> {
        match self
            .services
            .lists
            .chart_catalog
            .get(
                self.services
                    .library
                    .metadata_gateway
                    .list_chart_catalog(LIST_CHART_LANGUAGE),
            )
            .await
        {
            Ok(charts) => charts,
            Err(error) => {
                // Installed providers stay followable while the gateway is
                // unreachable; its charts come back with it.
                tracing::warn!(error = %error, "list chart catalog is unavailable");
                Vec::new()
            }
        }
    }

    /// Every provider a public list can be followed from. Whether each
    /// server-wide setting is stored is shown only to callers who manage
    /// lists.
    pub async fn list_provider_catalog(
        &self,
        actor: &User,
    ) -> AppResult<Vec<ListProviderManifest>> {
        let plugins = self.services.lists.plugins.descriptors();
        let charts = self.list_chart_catalog().await;
        let mut manifests = merge_provider_catalog(&plugins, &charts);
        if self.can_manage_lists(actor).await? {
            for manifest in &mut manifests {
                if manifest.config_fields.is_empty() {
                    continue;
                }
                let stored = self
                    .stored_list_provider_config(&manifest.provider_type)
                    .await?;
                for field in &mut manifest.config_fields {
                    field.is_set = stored.contains_key(&field.key);
                }
            }
        }
        Ok(manifests)
    }

    async fn classify_source(
        &self,
        provider: Option<&str>,
        source_type: Option<&str>,
        params: &BTreeMap<String, String>,
        url: Option<&str>,
    ) -> AppResult<Option<(ClassifiedSource, Option<RecognizedListUrl>)>> {
        let plugins = self.services.lists.plugins.descriptors();
        let charts = self.list_chart_catalog().await;
        let manifests = merge_provider_catalog(&plugins, &charts);
        let member_only = member_only_providers(&plugins);
        let (provider, source_type, params, recognized) =
            match (trimmed(provider), trimmed(source_type)) {
                (Some(provider), Some(source_type)) => {
                    (provider, source_type, params.clone(), None)
                }
                _ => {
                    let Some(url) = trimmed(url) else {
                        return Err(refused(
                            ListReason::SourceRequired,
                            "name a provider and a list, or paste a link",
                        ));
                    };
                    let Some(recognized) = recognize_url(&manifests, &url) else {
                        return Ok(None);
                    };
                    (
                        recognized.provider.clone(),
                        recognized.source_type.clone(),
                        recognized.params.clone(),
                        Some(recognized),
                    )
                }
            };
        let classified = classify_public_source(
            &manifests,
            &charts,
            &member_only,
            &provider,
            &source_type,
            &params,
        )?;
        Ok(Some((classified, recognized)))
    }

    async fn validate_route_libraries(&self, actor: &User, routes: &[ListRoute]) -> AppResult<()> {
        for route in routes {
            let library = self
                .services
                .catalog
                .libraries
                .get_by_id(&route.library_id)
                .await?
                .ok_or_else(|| {
                    refused(
                        ListReason::RouteLibraryNotFound,
                        "a routed library does not exist",
                    )
                })?;
            if library.facet != route.kind {
                return Err(refused(
                    ListReason::RouteLibraryKindMismatch,
                    format!(
                        "{} titles cannot go to the {} library",
                        route.kind.as_str(),
                        library.name
                    ),
                ));
            }
            self.require_library_permission(actor, &library.id, LibraryPermission::ManageTitles)
                .await?;
        }
        Ok(())
    }

    async fn viewable_library_ids(&self, actor: &User) -> AppResult<HashSet<String>> {
        Ok(self
            .authorized_library_ids(actor, None, LibraryPermission::View)
            .await?
            .into_iter()
            .collect())
    }

    async fn public_subscription(&self, id: &str) -> AppResult<ListSubscription> {
        self.services
            .lists
            .subscriptions
            .get_by_id(id)
            .await?
            .filter(|subscription| subscription.scope == ListScope::Public)
            .ok_or_else(not_found)
    }

    /// Every public subscription, by name.
    pub async fn public_list_subscriptions(
        &self,
        actor: &User,
    ) -> AppResult<Vec<ListSubscription>> {
        let can_manage = self.can_manage_lists(actor).await?;
        let viewable = self.viewable_library_ids(actor).await?;
        let mut subscriptions = self
            .services
            .lists
            .subscriptions
            .list(ListSubscriptionQuery::public())
            .await?;
        subscriptions.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then(left.id.cmp(&right.id))
        });
        Ok(subscriptions
            .into_iter()
            .map(|subscription| {
                redact_hidden_routes(redact_for_viewer(subscription, can_manage), &viewable)
            })
            .collect())
    }

    pub async fn public_list_subscription(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<Option<ListSubscription>> {
        let can_manage = self.can_manage_lists(actor).await?;
        let viewable = self.viewable_library_ids(actor).await?;
        match self.public_subscription(id).await {
            Ok(subscription) => Ok(Some(redact_hidden_routes(
                redact_for_viewer(subscription, can_manage),
                &viewable,
            ))),
            Err(AppError::NotFound(_) | AppError::NotFoundReason { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// A page of the titles on a public list, as far as the actor may view
    /// the libraries they went to.
    pub async fn public_list_memberships(
        &self,
        actor: &User,
        id: &str,
        limit: usize,
        offset: usize,
    ) -> AppResult<ListMembershipPage> {
        let subscription = self.public_subscription(id).await?;
        let rows = self
            .services
            .lists
            .memberships
            .list_by_subscription(&subscription.id)
            .await?
            .into_iter()
            .filter(|row| row.left_at.is_none())
            .collect::<Vec<_>>();
        let title_ids = rows
            .iter()
            .filter_map(|row| row.title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let titles = if title_ids.is_empty() {
            Vec::new()
        } else {
            self.services.catalog.titles.get_by_ids(&title_ids).await?
        };
        let title_names = titles
            .iter()
            .map(|title| (title.id.clone(), title.name.clone()))
            .collect();
        let title_libraries = titles
            .into_iter()
            .map(|title| (title.id, title.library_id))
            .collect::<HashMap<_, _>>();
        let viewable = self.viewable_library_ids(actor).await?;
        let rows = visible_memberships(&subscription, rows, &title_libraries, &viewable);
        let rows = rows_shown_with(self.adult_titles_for(actor).await?, rows, |title_id| {
            title_libraries
                .get(title_id)
                .is_some_and(|library_id| viewable.contains(library_id))
        });
        let mut page = membership_page(rows, limit, offset);
        name_by_library_title(&mut page.items, &title_names);
        Ok(page)
    }

    pub async fn public_list_sync_runs(
        &self,
        actor: &User,
        id: &str,
        limit: usize,
    ) -> AppResult<Vec<ListSyncRun>> {
        let subscription = self.public_subscription(id).await?;
        let can_manage = self.can_manage_lists(actor).await?;
        let runs = self
            .services
            .lists
            .subscriptions
            .list_sync_runs(&subscription.id, limit.clamp(1, LIST_SYNC_RUNS_MAX))
            .await?;
        Ok(runs
            .into_iter()
            .map(|mut run| {
                if !can_manage {
                    run.error_message = None;
                }
                run
            })
            .collect())
    }

    /// Fetch, resolve and evaluate `subscription` for `viewer` without writing
    /// anything. A viewer who is not shown adult titles gets none here, whoever
    /// owns the list.
    pub(crate) async fn run_preview(
        &self,
        viewer: &User,
        subscription: &ListSubscription,
        existing: HashMap<String, ListMembership>,
    ) -> AppResult<ListPreview> {
        if subscription.max_per_sync == Some(0) {
            return Err(refused(
                ListReason::SyncCapInvalid,
                "the per-sync cap must be at least 1",
            ));
        }
        let lists = &self.services.lists;
        let gateway = self.services.library.metadata_gateway.clone();
        let charts = GatewayListChartSource::new(gateway.clone());
        let resolver = GatewayListItemResolver::new(gateway, AppListLibraryLookup::new(self))
            .with_vocabulary(lists.vocabulary.clone(), lists.subscriptions.clone());
        // A preview always reads the whole list: an "unchanged" answer would
        // leave it nothing to show.
        let mut subscription =
            super::resolve::ListItemResolver::normalize_filters(&resolver, subscription).await?;
        subscription.sync.fetch_fingerprint = None;
        let mut config = self
            .list_provider_config_for(&subscription.source.provider)
            .await;
        // A preview is interactive: it never waits out a slow renewal, and
        // answers that the account is still refreshing instead.
        let mut _account_guard = None;
        let credential = if subscription.is_personal() {
            let (guard, account) = self
                .refresh_list_account_interactive(
                    subscription.credential_id.as_deref().unwrap_or_default(),
                    |account| {
                        super::privacy::credential_for(&subscription, Some(account))
                            .map(|_| ())
                            .map_err(|failure| failure.into_app_error())
                    },
                )
                .await?;
            _account_guard = Some(guard);
            if account.is_none() {
                super::privacy::credential_for(&subscription, None)
                    .map_err(|failure| failure.into_app_error())?;
            }
            if let Some(id) = account
                .as_ref()
                .and_then(|account| account.credential.client_id.as_ref())
            {
                config.insert("client_id".into(), id.clone());
            }
            Some(
                super::privacy::credential_for(&subscription, account.as_ref())
                    .map_err(|failure| failure.into_app_error())?,
            )
        } else {
            None
        };
        let mut fetched: FetchedList = match fetch_list(
            &subscription,
            lists.plugins.as_ref(),
            &charts,
            credential,
            &config,
        )
        .await
        {
            Ok(fetched) => fetched,
            Err(failure) => {
                if subscription.is_personal()
                    && matches!(failure.class, super::fetch::ListFailureClass::Unauthorized)
                    && let Some(id) = subscription.credential_id.as_deref()
                    && let Some(mut account) = lists.accounts.get_by_id(id).await?
                    && account.user_id == subscription.owner_user_id
                    && account.provider == subscription.source.provider
                {
                    account.status = scryer_domain::UserListAccountStatus::Expired;
                    account.error_message =
                        Some("Reconnect this list account to resume syncing.".into());
                    account.updated_at = Utc::now();
                    lists.accounts.update(account).await?;
                }
                return Err(failure.into_app_error());
            }
        };
        fetched.dedupe();
        let resolved = resolve_items(&subscription, fetched.items, &resolver).await?;
        let exclusions = lists.exclusions.list().await?;
        // Weigh a deleted title the list added the way the sync will.
        let deleted = deleted_additions(&AppListActions::new(self), &resolved, &existing).await;
        let mut evaluated = evaluate_for(
            self.adult_titles_for(viewer).await?,
            &subscription,
            resolved,
            &exclusions,
            &without_rows(&existing, &deleted),
            &resolver,
        )
        .await?;
        enrich_preview_candidates(&mut evaluated, &resolver).await?;
        let mut preview = summarize_preview(&evaluated, &fetched.posters);
        preview.recognized = true;
        preview.provider = Some(subscription.source.provider.clone());
        preview.source_type = Some(subscription.source.source_type.clone());
        preview.params = subscription.source.params.clone();
        preview.name = Some(subscription.name.clone());
        preview.kinds = subscription.kinds.clone();
        Ok(preview)
    }

    /// What the next sync of a followed public list would do.
    pub async fn preview_public_list(&self, actor: &User, id: &str) -> AppResult<ListPreview> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let subscription = self.public_subscription(id).await?;
        let existing = self
            .services
            .lists
            .memberships
            .list_by_subscription(&subscription.id)
            .await?
            .into_iter()
            .map(|row| (row.item_key.clone(), row))
            .collect();
        self.run_preview(actor, &subscription, existing).await
    }

    /// What following a source would do, before following it. An unknown
    /// link answers `recognized: false` rather than an error.
    pub async fn preview_list_source(
        &self,
        actor: &User,
        draft: ListSourceDraft,
    ) -> AppResult<ListPreview> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let Some((classified, _)) = self
            .classify_source(
                draft.provider.as_deref(),
                draft.source_type.as_deref(),
                &draft.params,
                draft.url.as_deref(),
            )
            .await?
        else {
            return Ok(ListPreview::default());
        };
        let kinds = draft
            .preview_kinds
            .unwrap_or_else(|| classified.kinds.clone());
        let mut subscription =
            draft_subscription(actor, &classified, kinds.clone(), preview_routes(&kinds));
        subscription.filters = draft.preview_filters;
        subscription.max_per_sync = draft.preview_max_per_sync;
        self.run_preview(actor, &subscription, HashMap::new()).await
    }

    pub async fn preview_list_url(&self, actor: &User, url: &str) -> AppResult<ListPreview> {
        self.preview_list_source(
            actor,
            ListSourceDraft {
                url: Some(url.to_string()),
                ..ListSourceDraft::default()
            },
        )
        .await
    }

    /// Follow a public list. Its first sync starts at once.
    pub async fn subscribe_public_list(
        &self,
        actor: &User,
        input: PublicListInput,
    ) -> AppResult<ListSubscription> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let (classified, _) = self
            .classify_source(
                input.provider.as_deref(),
                input.source_type.as_deref(),
                &input.params,
                input.url.as_deref(),
            )
            .await?
            .ok_or_else(|| {
                refused(
                    ListReason::LinkNotRecognized,
                    "that link is not a list Scryer can follow",
                )
            })?;
        let kinds = validate_public_settings(
            &classified.kinds,
            input.kinds.as_deref(),
            input.mode,
            &input.routes,
            input.max_per_sync,
        )?;
        self.validate_route_libraries(actor, &input.routes).await?;

        let lists = &self.services.lists;
        let existing = lists
            .subscriptions
            .list(ListSubscriptionQuery::public())
            .await?;
        if existing
            .iter()
            .any(|subscription| same_source(subscription, &classified))
        {
            return Err(refused(
                ListReason::AlreadyFollowed,
                "this list is already followed",
            ));
        }

        let mut subscription = draft_subscription(actor, &classified, kinds, input.routes);
        subscription.name = trimmed(input.name.as_deref()).unwrap_or(subscription.name);
        subscription.provider_url = trimmed(input.url.as_deref());
        subscription.mode = input.mode;
        subscription.filters = self
            .normalize_list_filters(&input.filters, &subscription.kinds)
            .await?;
        subscription.max_per_sync = input.max_per_sync;
        subscription.on_leave = input.on_leave;
        subscription.sync.next_at = Some(subscription.created_at);
        let created = lists.subscriptions.create(subscription).await?;
        self.emit_list_subscription_changed_event(
            actor,
            &created,
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        // Start the first sync now, the way "sync now" does, instead of
        // waiting for the next scheduled pass. The follow already stands; if
        // the sync cannot start, the list is due and the next pass takes it.
        if let Err(error) = self.queue_list_syncs(actor, vec![created.clone()]).await {
            tracing::warn!(
                subscription_id = %created.id,
                error = %error,
                "could not start the first sync of a followed list"
            );
        }
        Ok(redact_for_viewer(created, true))
    }

    pub async fn update_public_list(
        &self,
        actor: &User,
        id: &str,
        patch: PublicListPatch,
    ) -> AppResult<ListSubscription> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let mut subscription = self.public_subscription(id).await?;
        // The kinds a source declares are the ceiling; a follow may narrow
        // them and widen them back.
        if patch.kinds.is_some() {
            super::catalog::use_include_media_selection(
                &mut subscription.source,
                &self.services.lists.plugins.descriptors(),
            );
        }
        let declared = match self
            .classify_source(
                Some(&subscription.source.provider),
                Some(&subscription.source.source_type),
                &subscription.source.params,
                None,
            )
            .await
        {
            Ok(Some((classified, _))) => classified.kinds,
            _ => subscription.kinds.clone(),
        };
        let mode = patch.mode.unwrap_or(subscription.mode);
        let routes = patch.routes.unwrap_or_else(|| subscription.routes.clone());
        let max_per_sync = patch.max_per_sync.unwrap_or(subscription.max_per_sync);
        let requested_kinds = patch.kinds.unwrap_or_else(|| subscription.kinds.clone());
        let kinds = validate_public_settings(
            &declared,
            Some(&requested_kinds),
            mode,
            &routes,
            max_per_sync,
        )?;
        self.validate_route_libraries(actor, &routes).await?;

        if let Some(name) = trimmed(patch.name.as_deref()) {
            subscription.name = name;
        }
        subscription.kinds = kinds;
        subscription.mode = mode;
        subscription.routes = routes;
        if let Some(filters) = patch.filters {
            subscription.filters = self
                .normalize_list_filters(&filters, &subscription.kinds)
                .await?;
        }
        subscription.max_per_sync = max_per_sync;
        if let Some(on_leave) = patch.on_leave {
            subscription.on_leave = on_leave;
        }
        subscription.updated_at = Utc::now();
        let updated = self
            .services
            .lists
            .subscriptions
            .update(subscription)
            .await?;
        self.emit_list_subscription_changed_event(
            actor,
            &updated,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(redact_for_viewer(updated, true))
    }

    /// Turn a public list off or back on. Turning it on makes it due at once.
    pub async fn set_public_list_enabled(
        &self,
        actor: &User,
        id: &str,
        enabled: bool,
    ) -> AppResult<ListSubscription> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let mut subscription = self.public_subscription(id).await?;
        let now = Utc::now();
        subscription.enabled = enabled;
        subscription.updated_at = now;
        let subscriptions = &self.services.lists.subscriptions;
        let mut updated = subscriptions.update(subscription).await?;
        updated.sync = if enabled {
            ListSyncStatus {
                state: ListSyncState::New,
                next_at: Some(now),
                error_message: None,
                error_at: None,
                paused_until: None,
                ..updated.sync.clone()
            }
        } else {
            ListSyncStatus {
                state: ListSyncState::Off,
                ..updated.sync.clone()
            }
        };
        subscriptions
            .record_sync(&updated.id, &updated.sync, &updated.counts)
            .await?;
        self.emit_list_subscription_changed_event(
            actor,
            &updated,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(redact_for_viewer(updated, true))
    }

    /// Stop following a public list. Its memberships, list-scoped exclusions
    /// and history go with it; every title and request it made stays.
    pub async fn unsubscribe_public_list(&self, actor: &User, id: &str) -> AppResult<String> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let subscription = self.public_subscription(id).await?;
        self.services
            .lists
            .subscriptions
            .delete(&subscription.id)
            .await?;
        self.emit_list_unfollowed_event(actor, &subscription).await;
        self.emit_list_subscription_changed_event(
            actor,
            &subscription,
            scryer_domain::ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(subscription.id)
    }

    pub(crate) async fn queue_list_syncs(
        &self,
        actor: &User,
        subscriptions: Vec<ListSubscription>,
    ) -> AppResult<Vec<String>> {
        let now = Utc::now();
        let mut queued = Vec::new();
        for subscription in subscriptions.into_iter().filter(|row| row.enabled) {
            // A manual sync reads and processes the whole list; a stored
            // fingerprint would let the provider answer "unchanged".
            let status = ListSyncStatus {
                next_at: Some(now),
                fetch_fingerprint: None,
                ..subscription.sync.clone()
            };
            self.services
                .lists
                .subscriptions
                .record_sync(&subscription.id, &status, &subscription.counts)
                .await?;
            queued.push(subscription.id);
        }
        if queued.is_empty() {
            return Ok(queued);
        }
        // A sync already running read its due set before these lists were
        // made due, so it may pass them by; it runs once more when it ends.
        let tracker = &self.runtime.jobs.job_run_tracker;
        if tracker
            .request_rerun_if_active(JobKey::ListSync, actor)
            .await
        {
            return Ok(queued);
        }
        match self.start_manual_job_run(actor, JobKey::ListSync).await {
            Ok(_) => {}
            // No sync was running when the lists were made due, so the one
            // that got in first started after that and takes them.
            Err(
                AppError::Validation(message)
                | AppError::ValidationRefused { message, .. }
                | AppError::ValidationRefusedWithCount { message, .. },
            ) => {
                tracing::debug!(reason = %message, "list sync not started now");
            }
            Err(error) => return Err(error),
        }
        Ok(queued)
    }

    /// Make one public list due now and start a sync. A list rate-limited by
    /// its provider stays paused until the provider allows it.
    pub async fn sync_public_list_now(&self, actor: &User, id: &str) -> AppResult<Vec<String>> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let subscription = self.public_subscription(id).await?;
        if !subscription.enabled {
            return Err(refused(ListReason::Disabled, "this list is turned off"));
        }
        self.queue_list_syncs(actor, vec![subscription]).await
    }

    pub async fn sync_all_public_lists(&self, actor: &User) -> AppResult<Vec<String>> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let subscriptions = self
            .services
            .lists
            .subscriptions
            .list(ListSubscriptionQuery::public())
            .await?;
        self.queue_list_syncs(actor, subscriptions).await
    }

    /// Every exclusion, with the public list a scoped one belongs to.
    pub async fn list_exclusions(&self, actor: &User) -> AppResult<Vec<ListExclusionView>> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let lists = &self.services.lists;
        let names = lists
            .subscriptions
            .list(ListSubscriptionQuery::public())
            .await?
            .into_iter()
            .map(|subscription| (subscription.id, subscription.name))
            .collect::<HashMap<_, _>>();
        Ok(lists
            .exclusions
            .list()
            .await?
            .into_iter()
            .map(|exclusion| ListExclusionView {
                subscription_name: exclusion
                    .scope
                    .subscription_id()
                    .and_then(|id| names.get(id).cloned()),
                exclusion,
            })
            .collect())
    }

    pub async fn add_list_exclusion(
        &self,
        actor: &User,
        input: NewListExclusionInput,
    ) -> AppResult<ListExclusionView> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let external_ids = input
            .external_ids
            .into_iter()
            .filter_map(|id| {
                let source = id.source.trim().to_ascii_lowercase();
                let value = id.value.trim().to_string();
                (!source.is_empty() && !value.is_empty()).then_some(ExternalId {
                    source,
                    kind: id.kind,
                    value,
                })
            })
            .collect::<Vec<_>>();
        if external_ids.is_empty() {
            return Err(refused(
                ListReason::ExclusionIdsRequired,
                "an exclusion needs at least one id",
            ));
        }
        let display_title = trimmed(Some(&input.display_title)).ok_or_else(|| {
            refused(
                ListReason::ExclusionTitleRequired,
                "an exclusion needs a title",
            )
        })?;
        let subscription_name = match &input.scope {
            ListExclusionScope::AllLists => None,
            ListExclusionScope::List { subscription_id } => {
                Some(self.public_subscription(subscription_id).await?.name)
            }
        };
        let exclusion = ListExclusion {
            id: Id::new().0,
            kind: input.kind,
            external_ids,
            display_title,
            year: input.year,
            scope: input.scope,
            created_by_user_id: Some(actor.id.clone()),
            created_at: Utc::now(),
        };
        // As with a removal, the lists the exclusion applies to are read in
        // full at their next sync, so the items it covers show as excluded
        // then rather than whenever the list next changes. Clearing a
        // fingerprint only costs a full read, so it goes first.
        self.forget_fingerprints_for_exclusion(&exclusion).await?;
        let exclusion = self.services.lists.exclusions.create(exclusion).await?;
        self.emit_configuration_changed_event(
            actor,
            LIST_EXCLUSION_RESOURCE,
            Some(exclusion.id.clone()),
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        Ok(ListExclusionView {
            exclusion,
            subscription_name,
        })
    }

    /// Keep a title a lifecycle rule is deleting from coming straight back:
    /// each public list that added it gets an exclusion for it, with no
    /// expiry, written as one batch. Removing an exclusion lets that list add
    /// the title once more.
    pub(crate) async fn exclude_title_from_lists_that_added_it(
        &self,
        title: &scryer_domain::Title,
    ) -> AppResult<()> {
        let lists = &self.services.lists;
        let exclusions = lifecycle_delete_exclusions(
            lists.subscriptions.as_ref(),
            lists.memberships.as_ref(),
            LifecycleDeletedTitle {
                id: &title.id,
                name: &title.name,
                year: title.year,
                external_ids: &title.external_ids,
            },
        )
        .await?;
        lists.exclusions.create_many(exclusions).await
    }

    pub async fn remove_list_exclusion(&self, actor: &User, id: &str) -> AppResult<String> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let exclusions = &self.services.lists.exclusions;
        let exclusion = exclusions.get_by_id(id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::error_reasons::lists::EXCLUSION_NOT_FOUND,
                "list exclusion not found",
            )
        })?;
        // Clearing a fingerprint only costs a full read, so it goes first: a
        // failure leaves the exclusion standing rather than half-removed.
        self.forget_fingerprints_for_exclusion(&exclusion).await?;
        exclusions.delete(&exclusion.id).await?;
        self.emit_configuration_changed_event(
            actor,
            LIST_EXCLUSION_RESOURCE,
            Some(exclusion.id.clone()),
            scryer_domain::ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(exclusion.id)
    }

    /// A list would otherwise answer "unchanged" to its next sync and never
    /// reconsider its items against an exclusion that was added or removed.
    /// Clear the stored fingerprint of every enabled list the exclusion could
    /// apply to, so its next scheduled sync reads and processes the whole
    /// list.
    async fn forget_fingerprints_for_exclusion(&self, exclusion: &ListExclusion) -> AppResult<()> {
        let subscriptions = &self.services.lists.subscriptions;
        let candidates = match exclusion.scope.subscription_id() {
            Some(id) => subscriptions.get_by_id(id).await?.into_iter().collect(),
            None => subscriptions.list(ListSubscriptionQuery::default()).await?,
        };
        for subscription in candidates {
            if !subscription.enabled
                || !subscription.kinds.contains(&exclusion.kind)
                || subscription.sync.fetch_fingerprint.is_none()
            {
                continue;
            }
            let status = ListSyncStatus {
                fetch_fingerprint: None,
                ..subscription.sync.clone()
            };
            subscriptions
                .record_sync(&subscription.id, &status, &subscription.counts)
                .await?;
        }
        Ok(())
    }

    /// The actor's own list policy, or the default when an admin has never
    /// set one.
    pub async fn my_list_policy(&self, actor: &User) -> AppResult<ListPolicy> {
        Ok(self
            .services
            .lists
            .policies
            .get(&actor.id)
            .await?
            .map_or_default(|policy| policy.policy))
    }

    /// Every member's list policy, with how many list requests they made in
    /// the last thirty days.
    pub async fn member_list_policies(&self, actor: &User) -> AppResult<Vec<MemberListPolicy>> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let users = self.services.identity.users.list_all().await?;
        let policies = self
            .services
            .lists
            .policies
            .list()
            .await?
            .into_iter()
            .map(|policy| (policy.user_id.clone(), policy.policy))
            .collect::<HashMap<_, _>>();
        let since = Utc::now() - Duration::days(MEMBER_POLICY_WINDOW_DAYS);
        let requests = self
            .services
            .catalog
            .media_requests
            .list(MediaRequestQuery::default())
            .await?;
        let counts = list_request_counts(&requests, since);
        let mut members = users
            .into_iter()
            .filter(|user| !user.is_system_execution_actor())
            .map(|user| MemberListPolicy {
                policy: policies.get(&user.id).copied().unwrap_or_default(),
                list_requests_last_30d: counts.get(&user.id).copied().unwrap_or(0),
                user,
            })
            .collect::<Vec<_>>();
        members.sort_by(|left, right| {
            left.user
                .username
                .to_lowercase()
                .cmp(&right.user.username.to_lowercase())
        });
        Ok(members)
    }

    pub async fn set_member_list_policy(
        &self,
        actor: &User,
        user_id: &str,
        policy: ListPolicy,
    ) -> AppResult<MemberListPolicy> {
        self.require_app_permission(actor, AppPermission::ManageLists)
            .await?;
        let user = self
            .services
            .identity
            .users
            .get_by_id(user_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::lists::USER_NOT_FOUND,
                    "user not found",
                )
            })?;
        let stored = self
            .services
            .lists
            .policies
            .set(UserListPolicy {
                user_id: user.id.clone(),
                policy,
                updated_by_user_id: Some(actor.id.clone()),
                updated_at: Utc::now(),
            })
            .await?;
        self.emit_configuration_changed_event(
            actor,
            LIST_MEMBER_POLICY_RESOURCE,
            Some(user.id.clone()),
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        // The member whose policy changed is told too: it decides what their
        // own lists page offers.
        if let Err(error) = self
            .append_domain_event(crate::events::domain_events::new_user_domain_event(
                actor,
                user.id.clone(),
                scryer_domain::DomainEventPayload::ConfigurationChanged(
                    scryer_domain::ConfigurationChangedEventData {
                        resource_type: LIST_MEMBER_POLICY_RESOURCE.into(),
                        resource_id: Some(user.id.clone()),
                        action: scryer_domain::ConfigurationChangeAction::Updated,
                    },
                ),
            ))
            .await
        {
            tracing::warn!(error = %error, "could not tell a member their list policy changed");
        }
        let since = Utc::now() - Duration::days(MEMBER_POLICY_WINDOW_DAYS);
        let requests = self
            .services
            .catalog
            .media_requests
            .list(MediaRequestQuery {
                requester_user_id: Some(user.id.clone()),
                ..MediaRequestQuery::default()
            })
            .await?;
        let list_requests_last_30d = list_request_counts(&requests, since)
            .get(&user.id)
            .copied()
            .unwrap_or(0);
        Ok(MemberListPolicy {
            user,
            policy: stored.policy,
            list_requests_last_30d,
        })
    }
}

/// A title a lifecycle rule is deleting, as its list exclusions name it.
pub(crate) struct LifecycleDeletedTitle<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub year: Option<i32>,
    /// Used when a list's row carries no ids of its own.
    pub external_ids: &'a [ExternalId],
}

/// The exclusions a lifecycle delete of `title` writes: one per public list
/// that added the title and still holds it, scoped to that list.
///
/// Only rows the list added count: a list that found the title already in
/// the library keeps its row after a delete and does not add it again. A
/// sync weighs a deleted addition against the exclusions even when the list
/// is unchanged, so no fingerprint needs clearing.
pub(crate) async fn lifecycle_delete_exclusions(
    subscriptions: &dyn super::ports::ListSubscriptionRepository,
    memberships: &dyn super::ports::ListMembershipRepository,
    title: LifecycleDeletedTitle<'_>,
) -> AppResult<Vec<ListExclusion>> {
    let rows = memberships
        .list_by_title(title.id)
        .await?
        .into_iter()
        .filter(|row| row.left_at.is_none() && row.state == ListMembershipState::Added)
        .collect::<Vec<_>>();
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let public = subscriptions
        .list(ListSubscriptionQuery::public())
        .await?
        .into_iter()
        .map(|subscription| subscription.id)
        .collect::<HashSet<_>>();
    let now = Utc::now();
    let mut seen = HashSet::new();
    Ok(rows
        .into_iter()
        .filter(|row| public.contains(&row.subscription_id))
        .filter(|row| seen.insert(row.subscription_id.clone()))
        .filter_map(|row| {
            let external_ids = if row.external_ids.is_empty() {
                title.external_ids.to_vec()
            } else {
                row.external_ids
            };
            (!external_ids.is_empty()).then(|| ListExclusion {
                id: Id::new().0,
                // A list's movie that lands inside a series is matched as a
                // movie, as the sync weighs it.
                kind: if row.series_movie.is_some() {
                    MediaFacet::Movie
                } else {
                    row.kind
                },
                external_ids,
                display_title: title.name.to_string(),
                year: title.year,
                scope: ListExclusionScope::List {
                    subscription_id: row.subscription_id,
                },
                created_by_user_id: None,
                created_at: now,
            })
        })
        .collect())
}

#[cfg(test)]
#[path = "public_tests.rs"]
mod tests;
