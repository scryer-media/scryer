use super::*;
use crate::domain_events::{
    DomainEventActor, new_download_queue_domain_event, new_global_domain_event,
    new_title_domain_event, title_context_snapshot,
};
use crate::event_views::{
    activity_event_from_domain_event, history_event_from_domain_event,
    title_history_record_from_domain_event, title_history_records_from_domain_event,
};
use crate::events::retention::user_facing_domain_event_types;
use scryer_domain::{
    AcquisitionCandidateRejectedEventData, AppPermission, ConfigurationChangeAction,
    ConfigurationChangedEventData, DomainEventPayload, DownloadQueueCommandAction,
    DownloadQueueItemCommandIssuedEventData, ImportRequestKind, ImportRequestedEventData,
    LibraryPermission, MediaFacet, MetadataHydrationState, MetadataHydrationUpdatedEventData,
    PostProcessingCompletedEventData, PostProcessingResult, SubtitleDownloadedEventData,
    SubtitleRemovedEventData, SubtitleSearchFailedEventData, TitleUpdatedEventData,
};
use std::collections::{HashMap, HashSet};

crate::reason_codes! {
    /// Every reason an activity or history refusal can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum EventReason {
        /// You do not have access to this library.
        LibraryAccessDenied => "EVENTS_LIBRARY_ACCESS_DENIED",
        /// No active plugin install progress for was not found.
        ActivePluginInstallProgressNotFound => "EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND",
        /// Episode was not found.
        EpisodeNotFound => "EVENTS_EPISODE_NOT_FOUND",
    }
}

/// Shortest trailing window the dashboard activity aggregate will honour.
pub const DASHBOARD_ACTIVITY_MIN_WINDOW_HOURS: i64 = 1;
/// Longest trailing window the dashboard activity aggregate will honour. The
/// previous window doubles the scanned range, so one week per window is the
/// practical ceiling for an interactive dashboard read.
pub const DASHBOARD_ACTIVITY_MAX_WINDOW_HOURS: i64 = 168;

/// Source pages of 500 events one budgeted domain-event read examines before
/// it hands back a resume point, however few of them the caller may see.
pub const DOMAIN_EVENT_FEED_SOURCE_PAGE_BUDGET: usize = 20;

/// The events one domain-event read found visible, in sequence order.
#[derive(Clone, Debug, Default)]
pub struct DomainEventFeedPage {
    pub events: Vec<DomainEvent>,
    /// Set when the read stopped at its source-page budget: the last sequence
    /// it examined, which can be later than the last returned event. A read
    /// with no budget, or one that reached the end or its limit, leaves it unset.
    pub resume_after_sequence: Option<i64>,
}

fn dashboard_import_kind(
    event_type: &TitleHistoryEventType,
    evidence: Option<&crate::DashboardImportEvidence>,
) -> Option<crate::DashboardImportKind> {
    use crate::DashboardImportKind;
    if *event_type == TitleHistoryEventType::FileUpgraded {
        Some(DashboardImportKind::Upgrade)
    } else {
        match evidence {
            // Upgrade facts commit before completion artifacts. Suppress the
            // duplicate completion even when historical artifacts lack file IDs.
            Some(evidence) if evidence.is_upgrade => None,
            Some(_) => Some(DashboardImportKind::NewImport),
            None => Some(DashboardImportKind::Imported),
        }
    }
}

async fn load_library_scan_visibility(
    app: &AppUseCase,
    actor: &User,
) -> AppResult<HashMap<MediaFacet, HashSet<String>>> {
    let mut visibility = HashMap::new();
    for definition in crate::facet_definitions() {
        let facet = definition.facet.clone();
        let library_ids = app
            .authorized_library_ids(actor, Some(facet.clone()), LibraryPermission::View)
            .await?;
        if !library_ids.is_empty() {
            visibility.insert(facet, library_ids.into_iter().collect());
        }
    }
    Ok(visibility)
}

fn library_scan_session_visible(
    session: &LibraryScanSession,
    visibility: &HashMap<MediaFacet, HashSet<String>>,
) -> bool {
    let Some(visible_library_ids) = visibility.get(&session.facet) else {
        return false;
    };
    match session.library_id.as_deref() {
        Some(library_id) => visible_library_ids.contains(library_id),
        None => !visible_library_ids.is_empty(),
    }
}

async fn load_recent_projected_domain_events<T, F>(
    app: &AppUseCase,
    mut filter: DomainEventFilter,
    target_len: usize,
    mut map: F,
) -> AppResult<Vec<T>>
where
    F: FnMut(&DomainEvent) -> Option<T>,
{
    if target_len == 0 {
        return Ok(Vec::new());
    }

    let mut projected = Vec::new();
    let mut before_sequence = None;

    loop {
        filter.after_sequence = None;
        filter.before_sequence = before_sequence;
        filter.limit = 500;

        let batch = app.services.events.domain_events.list(&filter).await?;
        if batch.is_empty() {
            break;
        }

        before_sequence = batch.last().map(|event| event.sequence);
        for event in &batch {
            // Actorless global projections must never include private facts.
            if matches!(event.stream, scryer_domain::DomainEventStream::User { .. }) {
                continue;
            }
            if let Some(item) = map(event) {
                projected.push(item);
                if projected.len() >= target_len {
                    return Ok(projected);
                }
            }
        }

        if batch.len() < 500 {
            break;
        }
    }

    Ok(projected)
}

async fn load_recent_authorized_projected_domain_events<T, F>(
    app: &AppUseCase,
    actor: &User,
    mut filter: DomainEventFilter,
    target_len: usize,
    mut map: F,
) -> AppResult<Vec<T>>
where
    F: FnMut(&DomainEvent) -> Option<T>,
{
    if target_len == 0 {
        return Ok(Vec::new());
    }

    let visibility = EventVisibility::load(app, actor).await?;
    let mut title_library_cache = HashMap::new();
    let mut projected = Vec::new();
    let mut before_sequence = None;

    loop {
        filter.after_sequence = None;
        filter.before_sequence = before_sequence;
        filter.limit = 500;

        let batch = app.services.events.domain_events.list(&filter).await?;
        if batch.is_empty() {
            break;
        }

        before_sequence = batch.last().map(|event| event.sequence);
        prefetch_event_title_libraries(app, &batch, &mut title_library_cache).await?;
        for event in &batch {
            if !event_allowed(app, actor, event, &visibility, &mut title_library_cache).await? {
                continue;
            }
            if let Some(item) = map(event) {
                projected.push(item);
                if projected.len() >= target_len {
                    return Ok(projected);
                }
            }
        }

        if batch.len() < 500 {
            break;
        }
    }

    Ok(projected)
}

async fn event_title_allowed(
    app: &AppUseCase,
    title_id: Option<&str>,
    allowed_library_ids: &HashSet<String>,
    title_library_cache: &mut HashMap<String, Option<String>>,
) -> AppResult<bool> {
    let Some(title_id) = title_id else {
        return Ok(false);
    };
    if let Some(library_id) = title_library_cache.get(title_id) {
        return Ok(library_id
            .as_ref()
            .is_some_and(|library_id| allowed_library_ids.contains(library_id)));
    }
    let library_id = app
        .services
        .catalog
        .titles
        .list_library_ids_for_titles(&[title_id.to_string()])
        .await?
        .into_iter()
        .find(|(id, _)| id == title_id)
        .map(|(_, library_id)| library_id);
    let allowed = library_id
        .as_ref()
        .is_some_and(|library_id| allowed_library_ids.contains(library_id));
    title_library_cache.insert(title_id.to_string(), library_id);
    Ok(allowed)
}

/// Fill `title_library_cache` for every title the batch's events name, in one
/// read, so the per-event checks find their library already cached.
async fn prefetch_event_title_libraries(
    app: &AppUseCase,
    events: &[DomainEvent],
    title_library_cache: &mut HashMap<String, Option<String>>,
) -> AppResult<()> {
    let missing = events
        .iter()
        .filter(|event| !matches!(event.stream, scryer_domain::DomainEventStream::User { .. }))
        .filter_map(|event| event.title_id.as_ref())
        .filter(|title_id| !title_library_cache.contains_key(*title_id))
        .cloned()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if missing.is_empty() {
        return Ok(());
    }
    let mut found = app
        .services
        .catalog
        .titles
        .list_library_ids_for_titles(&missing)
        .await?
        .into_iter()
        .collect::<HashMap<_, _>>();
    for title_id in missing {
        let library_id = found.remove(&title_id);
        title_library_cache.insert(title_id, library_id);
    }
    Ok(())
}

async fn require_actor_view_library(app: &AppUseCase, actor: &User) -> AppResult<()> {
    if app
        .has_any_library_permission(actor, scryer_domain::LibraryPermission::View)
        .await?
    {
        Ok(())
    } else {
        Err(AppError::unauthorized_reason(
            crate::EventReason::LibraryAccessDenied,
            "You do not have access to this library".to_string(),
        ))
    }
}

/// Entry to the activity feed and its live signals: `View` or `Resolve
/// Imports` on some library. Rows stay scoped by [`EventVisibility`], so the
/// wider entry shows a member nothing from a library they hold no grant on.
async fn require_actor_activity_feed(app: &AppUseCase, actor: &User) -> AppResult<()> {
    if app
        .library_permission_context(actor, None)
        .await?
        .has_any_library_with_any(&[LibraryPermission::View, LibraryPermission::ResolveImports])
    {
        Ok(())
    } else {
        Err(AppError::unauthorized_reason(
            crate::EventReason::LibraryAccessDenied,
            "You do not have access to this library".to_string(),
        ))
    }
}

/// Whether a title-bearing event is catalog-level, visible with `View`. Every
/// other title event carries acquisition, download, import, file or path
/// detail and needs privileged library access. Deny by default: a new event
/// type is privileged until it is listed here.
fn title_event_is_catalog_level(payload: &DomainEventPayload) -> bool {
    matches!(
        payload,
        DomainEventPayload::TitleAdded(_)
            | DomainEventPayload::TitleUpdated(_)
            | DomainEventPayload::TitleRematched(_)
            | DomainEventPayload::TitleDeleted(_)
            | DomainEventPayload::MetadataHydrationUpdated(_)
            | DomainEventPayload::TitleArtworkChanged(_)
            | DomainEventPayload::MediaRequestSubmitted(_)
            | DomainEventPayload::MediaRequestUpdated(_)
            | DomainEventPayload::MediaRequestReopened(_)
            | DomainEventPayload::MediaRequestApproved(_)
            | DomainEventPayload::MediaRequestRejected(_)
            | DomainEventPayload::MediaRequestCanceled(_)
            | DomainEventPayload::ListTitleAdded(_)
            | DomainEventPayload::ListRequestSubmitted(_)
            | DomainEventPayload::ListTitleLeft(_)
    )
}

/// Activity kinds that change what the catalog shows for a title: a file
/// arrived, was replaced or analyzed, or a subtitle landed. A reader with only
/// `View` cannot see these events, but the live stream still owes them the
/// signal to reload the title, or their open page stays stale.
fn activity_kind_refreshes_catalog(kind: &ActivityKind) -> bool {
    matches!(
        kind,
        ActivityKind::MovieDownloaded
            | ActivityKind::SeriesEpisodeImported
            | ActivityKind::FileAnalyzed
            | ActivityKind::FileUpgraded
            | ActivityKind::SubtitleDownloaded
    )
}

/// The refresh signal sent in place of a privileged activity: which title and
/// episodes changed, and how, with no message, actor or channel. The message
/// carries paths and release detail; the rest is already visible in the
/// catalog once the reader reloads.
fn catalog_refresh_signal(activity: ActivityEvent) -> ActivityEvent {
    ActivityEvent {
        severity: ActivitySeverity::Info,
        channels: Vec::new(),
        actor_kind: scryer_domain::DomainEventActorKind::System,
        actor_user_id: None,
        actor_display_name: "System".to_string(),
        release_name: None,
        message: String::new(),
        ..activity
    }
}

/// The import lifecycle a `Resolve Imports` holder acts on: an import was
/// asked for, finished, was refused, or
/// found its files in the library already and recorded their release. A title event of one of these kinds is
/// readable in a library where the actor resolves imports, on top of every
/// library they hold privileged access to.
fn title_event_is_import_lifecycle(payload: &DomainEventPayload) -> bool {
    matches!(
        payload,
        DomainEventPayload::ImportRequested(_)
            | DomainEventPayload::ImportCompleted(_)
            | DomainEventPayload::ImportRejected(_)
            | DomainEventPayload::MediaFileReleaseRecorded(_)
    )
}

/// What an actor may read in the event log, read once per request: library
/// ids for catalog-level events (`view`), for acquisition and file events
/// (`privileged`), and for import lifecycle events (`imports`, the privileged
/// libraries plus those where the actor resolves imports), and the app
/// permissions that open titleless events.
struct EventVisibility {
    view: HashSet<String>,
    privileged: HashSet<String>,
    imports: HashSet<String>,
    titleless_operational: bool,
    manage_lists: bool,
}

impl EventVisibility {
    async fn load(app: &AppUseCase, actor: &User) -> AppResult<Self> {
        let context = app.library_permission_context(actor, None).await?;
        let privileged: HashSet<String> = app
            .privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect();
        let mut imports = privileged.clone();
        imports.extend(context.library_ids(LibraryPermission::ResolveImports));
        let authorization = app.authorization_for_actor(actor).await?;
        Ok(Self {
            view: context
                .library_ids(LibraryPermission::View)
                .into_iter()
                .collect(),
            privileged,
            imports,
            titleless_operational: authorization
                .has_app_permission(AppPermission::ManageSystemSettings),
            manage_lists: authorization.has_app_permission(AppPermission::ManageLists),
        })
    }
}

async fn event_allowed(
    app: &AppUseCase,
    actor: &User,
    event: &DomainEvent,
    visibility: &EventVisibility,
    title_library_cache: &mut HashMap<String, Option<String>>,
) -> AppResult<bool> {
    if let scryer_domain::DomainEventStream::User { user_id } = &event.stream {
        return Ok(user_id == &actor.id);
    }
    let allowed_library_ids = &visibility.view;
    if event.title_id.is_some() {
        let library_ids = if title_event_is_catalog_level(&event.payload) {
            &visibility.view
        } else if title_event_is_import_lifecycle(&event.payload) {
            &visibility.imports
        } else {
            &visibility.privileged
        };
        return event_title_allowed(
            app,
            event.title_id.as_deref(),
            library_ids,
            title_library_cache,
        )
        .await;
    }

    match &event.payload {
        DomainEventPayload::ConfigurationChanged(data)
            if data.resource_type == "library"
                && data
                    .resource_id
                    .as_ref()
                    .is_some_and(|library_id| allowed_library_ids.contains(library_id)) =>
        {
            Ok(true)
        }
        // A followed public list is readable by every member, and these two
        // say only that one changed or finished a sync.
        DomainEventPayload::ListSyncFinished(_)
        | DomainEventPayload::ListSubscriptionChanged(_) => Ok(true),
        DomainEventPayload::ConfigurationChanged(data)
            if data
                .resource_type
                .starts_with(crate::lists::public::LIST_CONFIGURATION_RESOURCE_PREFIX) =>
        {
            Ok(visibility.manage_lists || visibility.titleless_operational)
        }
        // Titles are named only to those who can see their library. A rule's
        // own change names no title and says only that dates may have moved.
        DomainEventPayload::LifecycleDeletionDatesChanged(data) => Ok(data
            .library_id
            .as_ref()
            .is_none_or(|library_id| allowed_library_ids.contains(library_id))),
        DomainEventPayload::MediaRequestSubmitted(data) => {
            Ok(allowed_library_ids.contains(&data.library_id))
        }
        DomainEventPayload::MediaRequestUpdated(data) => {
            Ok(allowed_library_ids.contains(&data.library_id))
        }
        DomainEventPayload::MediaRequestReopened(data) => {
            Ok(allowed_library_ids.contains(&data.library_id))
        }
        DomainEventPayload::MediaRequestApproved(data) => {
            Ok(allowed_library_ids.contains(&data.library_id))
        }
        DomainEventPayload::MediaRequestRejected(data) => {
            Ok(allowed_library_ids.contains(&data.library_id))
        }
        DomainEventPayload::MediaRequestCanceled(data) => {
            Ok(allowed_library_ids.contains(&data.library_id))
        }
        DomainEventPayload::LibraryScanStarted(data) => Ok(data
            .library_id
            .as_ref()
            .is_some_and(|library_id| allowed_library_ids.contains(library_id))),
        // Carries the discovered folder path.
        DomainEventPayload::LibraryScanTitleDiscovered(data) => {
            event_title_allowed(
                app,
                Some(&data.title_id),
                &visibility.privileged,
                title_library_cache,
            )
            .await
        }
        _ => Ok(visibility.titleless_operational),
    }
}

pub const SUPPORTED_TITLE_HISTORY_EVENT_TYPES: &[TitleHistoryEventType] = &[
    TitleHistoryEventType::Requested,
    TitleHistoryEventType::Grabbed,
    TitleHistoryEventType::DownloadFailed,
    TitleHistoryEventType::Blocklisted,
    TitleHistoryEventType::Scanned,
    TitleHistoryEventType::Imported,
    TitleHistoryEventType::ImportFailed,
    TitleHistoryEventType::ImportSkipped,
    TitleHistoryEventType::ImportRejectedByRule,
    TitleHistoryEventType::FileUpgraded,
    TitleHistoryEventType::FileRecycled,
    TitleHistoryEventType::FileDeleted,
    TitleHistoryEventType::FileRestored,
    TitleHistoryEventType::FileRenamed,
    TitleHistoryEventType::TitleMoved,
    TitleHistoryEventType::DownloadIgnored,
    TitleHistoryEventType::DownloadMissing,
    TitleHistoryEventType::Rematched,
    TitleHistoryEventType::SeedingStarted,
    TitleHistoryEventType::SeedingCompleted,
    TitleHistoryEventType::SubtitleDownloaded,
    TitleHistoryEventType::SubtitleFailed,
    TitleHistoryEventType::SubtitleDeleted,
    TitleHistoryEventType::SubtitleBlocklisted,
    TitleHistoryEventType::MarkedBad,
];

const TITLE_HISTORY_DOMAIN_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::TitleMoved,
    DomainEventType::TitleRematched,
    DomainEventType::MediaFileReassigned,
    DomainEventType::MediaFileReleaseRecorded,
    DomainEventType::ReleaseGrabbed,
    DomainEventType::ImportCompleted,
    DomainEventType::ImportRejected,
    DomainEventType::DownloadFailed,
    DomainEventType::ReleaseBlocklisted,
    DomainEventType::MediaFileAnalyzed,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::MediaFileDeleted,
    DomainEventType::MediaFileRestored,
    DomainEventType::MediaFileRenamed,
    DomainEventType::MediaRequestSubmitted,
    DomainEventType::DownloadIgnored,
    DomainEventType::DownloadMissing,
    DomainEventType::SeedingStarted,
    DomainEventType::SeedingCompleted,
    DomainEventType::SubtitleDownloaded,
    DomainEventType::SubtitleSearchFailed,
    DomainEventType::SubtitleDeleted,
    DomainEventType::SubtitleBlocklisted,
    DomainEventType::MediaIssueApproved,
];

pub fn supported_title_history_event_types() -> &'static [TitleHistoryEventType] {
    SUPPORTED_TITLE_HISTORY_EVENT_TYPES
}

pub fn is_supported_title_history_event_type(event_type: TitleHistoryEventType) -> bool {
    SUPPORTED_TITLE_HISTORY_EVENT_TYPES.contains(&event_type)
}

/// The store-facing conditions of `filter`, read against the application
/// clock, in the viewer's days.
fn title_history_conditions(
    app: &AppUseCase,
    filter: &TitleHistoryFilter,
) -> TitleHistoryConditions {
    TitleHistoryConditions::from_filter(filter, app.runtime.environment.now())
}

fn title_history_record_matches(
    record: &TitleHistoryRecord,
    filter: &TitleHistoryFilter,
    conditions: &TitleHistoryConditions,
) -> bool {
    conditions.matches(&record.occurred_at, record.actor_kind)
        && filter
            .event_types
            .as_ref()
            .is_none_or(|event_types| event_types.contains(&record.event_type))
        && filter.title_ids.as_ref().is_none_or(|title_ids| {
            // A record with no catalog title behind it (an unlinked grab)
            // can never satisfy a title-scoped filter.
            record
                .title_id
                .as_ref()
                .is_some_and(|title_id| title_ids.contains(title_id))
        })
        && filter
            .download_id
            .as_ref()
            .is_none_or(|download_id| record.download_id.as_deref() == Some(download_id))
        && filter
            .episode_id
            .as_ref()
            .is_none_or(|expected| record.episode_id.as_deref() == Some(expected.as_str()))
}

fn title_history_collection_matches(
    record: &TitleHistoryRecord,
    collection_id: Option<&str>,
    episode_ids: Option<&HashSet<String>>,
) -> bool {
    let Some(collection_id) = collection_id else {
        return true;
    };
    record.collection_id.as_deref() == Some(collection_id)
        || episode_ids.is_some_and(|ids| match record.episode_id.as_ref() {
            Some(id) => ids.contains(id),
            None => record.episode_ids.iter().any(|id| ids.contains(id)),
        })
}

/// `include_titleless` says whether records with no catalog title behind them
/// belong on this page. An unlinked grab (FR-026) is recorded against the
/// release and the indexer and has no title and no library, so it can only ever
/// be admitted explicitly: `list_title_history` sets this when the caller is
/// allowed to see title-less history and has not scoped the page to titles of
/// their own choosing. It is never set for a user-chosen title or title search,
/// where a record with no title genuinely does not match.
///
/// The page carries no count of the matching records, only whether more
/// follow it: every read stops one record past the page.
async fn project_title_history_page(
    app: &AppUseCase,
    filter: &TitleHistoryFilter,
    include_titleless: bool,
    library_scope_in_query: bool,
) -> AppResult<TitleHistoryPage> {
    // Only an authorization-derived scope may be widened. If the user picked
    // titles or typed a title search, a record with no catalog title is not a
    // match and must stay out.
    let include_titleless =
        include_titleless && filter.title_ids.is_none() && filter.title_search.is_none();

    // Title and episode history are projected exclusively from durable domain events.
    // The legacy `title_history` table is deprecated compatibility state and must not
    // be used for live reads or writes.
    let matched_title_ids =
        match resolve_title_history_scope(app, filter, library_scope_in_query).await? {
            TitleHistoryScope::Titles(title_ids) => title_ids,
            TitleHistoryScope::Libraries(library_ids) => {
                // At least two titles are in scope, so request history
                // follows the event-type filter alone, as
                // `should_include_request_history` decides it for them.
                let include_request_history =
                    filter.event_types.as_ref().is_some_and(|event_types| {
                        event_types.contains(&TitleHistoryEventType::Requested)
                    });
                if title_history_reads_grouped_page(filter, include_request_history) {
                    return project_grouped_title_history_page(
                        app,
                        filter,
                        Some(TitleHistoryTitleScope::Libraries(&library_ids)),
                        include_titleless,
                    )
                    .await;
                }
                // The walk below matches every record against the titles.
                app.services
                    .catalog
                    .titles
                    .list_title_ids_for_libraries(&library_ids, None)
                    .await?
            }
        };
    if (filter.title_search.is_some() || filter.library_ids.is_some())
        && matched_title_ids.is_empty()
    {
        return Ok(TitleHistoryPage {
            records: Vec::new(),
            has_more: false,
        });
    }
    let effective_title_ids = match (
        &filter.title_ids,
        filter.title_search.as_ref(),
        filter.library_ids.as_ref(),
    ) {
        (Some(_), Some(_), _) | (None, Some(_), _) | (_, None, Some(_)) => {
            Some(matched_title_ids.clone())
        }
        (Some(title_ids), None, None) => Some(title_ids.clone()),
        (None, None, None) => None,
    };
    if effective_title_ids
        .as_ref()
        .is_some_and(|title_ids| title_ids.is_empty())
    {
        return Ok(TitleHistoryPage {
            records: Vec::new(),
            has_more: false,
        });
    }

    let include_request_history =
        should_include_request_history(filter, effective_title_ids.as_deref());

    let collection_episode_ids = if let Some(collection_id) = &filter.collection_id {
        Some(
            app.services
                .catalog
                .shows
                .list_episodes_for_collection(collection_id)
                .await?
                .into_iter()
                .map(|episode| episode.id)
                .collect::<HashSet<_>>(),
        )
    } else {
        None
    };

    if title_history_reads_grouped_page(filter, include_request_history) {
        return project_grouped_title_history_page(
            app,
            filter,
            effective_title_ids
                .as_deref()
                .map(TitleHistoryTitleScope::Titles),
            include_titleless,
        )
        .await;
    }

    let domain_filter = DomainEventFilter {
        title_id: (!include_request_history)
            .then(|| {
                filter
                    .title_ids
                    .as_ref()
                    .and_then(|title_ids| (title_ids.len() == 1).then(|| title_ids[0].clone()))
                    .or_else(|| {
                        (matched_title_ids.len() == 1).then(|| matched_title_ids[0].clone())
                    })
            })
            .flatten(),
        event_types: Some(TITLE_HISTORY_DOMAIN_EVENT_TYPES.to_vec()),
        ..DomainEventFilter::default()
    };
    let limit = filter.limit.max(1);
    let media_request_match_titles = if include_request_history {
        load_title_history_media_request_match_titles(app, effective_title_ids.as_deref()).await?
    } else {
        Vec::new()
    };
    // With request history on for exactly one title and no title-less records
    // admitted, only that title's events and request submissions can yield a
    // record. Read those two streams and merge them newest first, in place of
    // walking every history event of every title.
    let single_request_title = if include_request_history && !include_titleless {
        let distinct = matched_title_ids.iter().collect::<HashSet<_>>();
        (distinct.len() == 1).then(|| matched_title_ids[0].clone())
    } else {
        None
    };
    // The submissions that can match that one title are those of the stored
    // requests sharing an id with it, and those of requests since removed,
    // whose ids can no longer be looked up; both are read by request key and
    // checked against the title below. A title with no ids matches none. A
    // store that cannot name the requests leaves the read to every submission.
    let single_title_request_ids = match (&single_request_title, &media_request_match_titles[..]) {
        (Some(_), [title]) => app
            .services
            .catalog
            .media_requests
            .request_ids_for_title_identity(&title.library_id, &title.external_ids)
            .await?
            .map(|request_ids| MediaRequestKeys {
                request_ids,
                and_removed: !title.external_ids.is_empty(),
            }),
        _ => None,
    };
    let mut cursors = match single_request_title {
        Some(title_id) => vec![
            TitleHistoryEventCursor::new(DomainEventFilter {
                title_id: Some(title_id),
                event_types: Some(
                    TITLE_HISTORY_DOMAIN_EVENT_TYPES
                        .iter()
                        .copied()
                        .filter(|event_type| *event_type != DomainEventType::MediaRequestSubmitted)
                        .collect(),
                ),
                ..DomainEventFilter::default()
            }),
            TitleHistoryEventCursor::new(DomainEventFilter {
                event_types: Some(vec![DomainEventType::MediaRequestSubmitted]),
                media_request_ids: single_title_request_ids,
                ..DomainEventFilter::default()
            }),
        ],
        None => vec![TitleHistoryEventCursor::new(domain_filter)],
    };
    // Membership is tested once per record, and the scope can be every title
    // of a library.
    let matched_title_set = matched_title_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let conditions = title_history_conditions(app, filter);
    let mut matched = 0usize;
    let mut records = Vec::new();

    'walk: while let Some(event) = next_title_history_event(app, &mut cursors).await? {
        let event = &event;
        let event_records =
            if matches!(&event.payload, DomainEventPayload::MediaRequestSubmitted(_)) {
                media_request_title_history_records(event, &media_request_match_titles)
            } else if filter.group_by_event {
                crate::event_views::title_history_record_from_domain_event(event)
                    .into_iter()
                    .collect::<Vec<_>>()
            } else {
                title_history_records_from_domain_event(event)
            };

        for record in event_records {
            // A title-scoped page is about those titles; a record with no
            // catalog title behind it belongs to none of them - unless the
            // scope came from the caller's library authorization rather
            // than titles they chose, in which case an unlinked grab
            // (FR-026) is admitted on its own terms, exactly as the grouped
            // page query above admits it.
            if !matched_title_set.is_empty()
                && !record
                    .title_id
                    .as_deref()
                    .is_some_and(|title_id| matched_title_set.contains(title_id))
                && !(include_titleless && record.title_id.is_none())
            {
                continue;
            }
            if !title_history_record_matches(&record, filter, &conditions)
                || !title_history_collection_matches(
                    &record,
                    filter.collection_id.as_deref(),
                    collection_episode_ids.as_ref(),
                )
            {
                continue;
            }

            let current_index = matched;
            matched += 1;
            if current_index >= filter.offset && records.len() < limit {
                records.push(record);
            }
            // One record past the page settles whether more follow.
            if current_index >= filter.offset.saturating_add(limit) {
                break 'walk;
            }
        }
    }
    let has_more = matched > filter.offset.saturating_add(records.len());

    hydrate_title_history_record_contexts(app, &mut records).await?;

    Ok(TitleHistoryPage { records, has_more })
}

/// Whether a title-history page is read a page at a time in SQL, one record
/// per event, instead of walking the history.
fn title_history_reads_grouped_page(
    filter: &TitleHistoryFilter,
    include_request_history: bool,
) -> bool {
    filter.group_by_event
        && filter.episode_id.is_none()
        && filter.collection_id.is_none()
        && !include_request_history
}

/// Import, title and episode of one row of dashboard import evidence.
type DashboardImportEvidenceKey = (Option<String>, Option<String>, Option<String>);

/// Episode ids bound per dashboard import evidence statement. A batch of
/// events normally fits one statement; a batch of very large packs is split so
/// the statement stays under the bind limits.
const DASHBOARD_IMPORT_EVIDENCE_EPISODE_CHUNK: usize = 5_000;

/// The most rows one grouped page read returns, whatever limit it is given.
const TITLE_HISTORY_GROUPED_PAGE_CAP: usize = 500;

/// The grouped title-history page: one record per event, paged in SQL over
/// `title_scope`, with one row past the page read to tell whether more follow.
async fn project_grouped_title_history_page(
    app: &AppUseCase,
    filter: &TitleHistoryFilter,
    title_scope: Option<TitleHistoryTitleScope<'_>>,
    include_titleless: bool,
) -> AppResult<TitleHistoryPage> {
    // The store serves at most the cap; holding the limit to it here keeps the
    // page the same size whichever store answers.
    let limit = filter.limit.clamp(1, TITLE_HISTORY_GROUPED_PAGE_CAP);
    let conditions = title_history_conditions(app, filter);
    let domain_events = &app.services.events.domain_events;
    let (page_events, has_more) = if limit < TITLE_HISTORY_GROUPED_PAGE_CAP {
        let mut page_events = domain_events
            .list_title_history_page_events(
                filter.event_types.as_deref(),
                title_scope,
                include_titleless,
                filter.download_id.as_deref(),
                &conditions,
                limit + 1,
                filter.offset,
            )
            .await?;
        let has_more = page_events.len() > limit;
        page_events.truncate(limit);
        (page_events, has_more)
    } else {
        // The read returns at most the cap, so the extra row cannot ride
        // along: a full page is followed by a one-row read past it.
        let page_events = domain_events
            .list_title_history_page_events(
                filter.event_types.as_deref(),
                title_scope,
                include_titleless,
                filter.download_id.as_deref(),
                &conditions,
                limit,
                filter.offset,
            )
            .await?;
        let has_more = page_events.len() >= TITLE_HISTORY_GROUPED_PAGE_CAP
            && !domain_events
                .list_title_history_page_events(
                    filter.event_types.as_deref(),
                    title_scope,
                    include_titleless,
                    filter.download_id.as_deref(),
                    &conditions,
                    1,
                    filter.offset.saturating_add(page_events.len()),
                )
                .await?
                .is_empty();
        (page_events, has_more)
    };
    let mut records = page_events
        .iter()
        .filter_map(title_history_record_from_domain_event)
        .collect::<Vec<_>>();
    hydrate_title_history_record_contexts(app, &mut records).await?;
    Ok(TitleHistoryPage { records, has_more })
}

/// A newest-first read of matching domain events in 500-row batches.
struct TitleHistoryEventCursor {
    filter: DomainEventFilter,
    batch: std::collections::VecDeque<DomainEvent>,
    exhausted: bool,
}

impl TitleHistoryEventCursor {
    fn new(filter: DomainEventFilter) -> Self {
        Self {
            filter,
            batch: std::collections::VecDeque::new(),
            exhausted: false,
        }
    }

    async fn head_sequence(&mut self, app: &AppUseCase) -> AppResult<Option<i64>> {
        if self.batch.is_empty() && !self.exhausted {
            self.filter.after_sequence = None;
            self.filter.limit = 500;
            let batch = app.services.events.domain_events.list(&self.filter).await?;
            self.exhausted = batch.len() < 500;
            self.filter.before_sequence = batch.last().map(|event| event.sequence);
            self.batch.extend(batch);
        }
        Ok(self.batch.front().map(|event| event.sequence))
    }
}

/// The next event across `cursors`, highest sequence first.
async fn next_title_history_event(
    app: &AppUseCase,
    cursors: &mut [TitleHistoryEventCursor],
) -> AppResult<Option<DomainEvent>> {
    let mut newest: Option<(usize, i64)> = None;
    for (index, cursor) in cursors.iter_mut().enumerate() {
        if let Some(sequence) = cursor.head_sequence(app).await?
            && newest.is_none_or(|(_, best)| sequence > best)
        {
            newest = Some((index, sequence));
        }
    }
    Ok(newest.and_then(|(index, _)| cursors[index].batch.pop_front()))
}

async fn load_title_history_media_request_match_titles(
    app: &AppUseCase,
    title_ids: Option<&[String]>,
) -> AppResult<Vec<Title>> {
    let Some(title_ids) = title_ids else {
        return Ok(Vec::new());
    };

    // One read for the scope, kept in the order the scope lists its titles.
    let by_id = app
        .services
        .catalog
        .titles
        .get_by_ids(title_ids)
        .await?
        .into_iter()
        .map(|title| (title.id.clone(), title))
        .collect::<HashMap<_, _>>();
    Ok(title_ids
        .iter()
        .filter_map(|title_id| by_id.get(title_id).cloned())
        .collect())
}

fn media_request_title_history_records(
    event: &DomainEvent,
    titles: &[Title],
) -> Vec<TitleHistoryRecord> {
    let DomainEventPayload::MediaRequestSubmitted(data) = &event.payload else {
        return Vec::new();
    };
    let mut matching = titles
        .iter()
        .filter(|title| title.library_id == data.library_id)
        .filter(|title| media_request_external_ids_overlap(&title.external_ids, &data.external_ids))
        .peekable();
    // Most request events on the instance belong to other titles; the payload
    // is serialized only for one that matches.
    if matching.peek().is_none() {
        return Vec::new();
    }
    let data_json = scryer_codec::json::to_string(&event.payload).ok();

    matching
        .map(|title| TitleHistoryRecord {
            id: format!("{}:{}", event.event_id, title.id),
            title_id: Some(title.id.clone()),
            title_name: Some(title.name.clone()),
            poster_url: title.poster_url.clone(),
            library_id: Some(title.library_id.clone()),
            facet: Some(title.facet.clone()),
            episode_id: None,
            episode_ids: Vec::new(),
            collection_id: None,
            event_type: TitleHistoryEventType::Requested,
            actor_kind: Some(event.actor_kind),
            actor_user_id: event.actor_user_id.clone(),
            actor_display_name: Some(event.actor_display_name.clone()),
            source_title: Some(data.title_name.clone()),
            display_title: Some(data.title_name.clone()),
            source_system: Some("smg".to_string()),
            source_ref: Some(data.request_id.clone()),
            source_hint: None,
            quality: None,
            download_id: None,
            client_id: None,
            client_name: None,
            import_id: None,
            skip_reason: None,
            retry_requires_password: false,
            failure_reason_code: None,
            import_source_fault: None,
            failure_reason: None,
            blocklist_reason: None,
            source_path: None,
            dest_path: None,
            // A media request predates any file, so there are no bytes to report.
            size_bytes: None,
            file_placements: Vec::new(),
            data_json: data_json.clone(),
            occurred_at: event.occurred_at.to_rfc3339(),
            created_at: event.occurred_at.to_rfc3339(),
        })
        .collect()
}

fn media_request_external_ids_overlap(
    title_ids: &[ExternalId],
    request_ids: &[ExternalId],
) -> bool {
    request_ids.iter().any(|request_id| {
        title_ids.iter().any(|title_id| {
            title_id.source.eq_ignore_ascii_case(&request_id.source)
                && title_id.value == request_id.value
        })
    })
}

fn should_include_request_history(
    filter: &TitleHistoryFilter,
    effective_title_ids: Option<&[String]>,
) -> bool {
    let Some(title_ids) = effective_title_ids else {
        return false;
    };
    if title_ids.is_empty() {
        return false;
    }

    match filter.event_types.as_ref() {
        Some(event_types) => event_types.contains(&TitleHistoryEventType::Requested),
        None => title_ids.len() == 1,
    }
}

/// The titles a title-history page covers.
enum TitleHistoryScope {
    /// These titles, in list order. Empty when the filter names no titles,
    /// no search and no libraries, or when nothing matches it.
    Titles(Vec<String>),
    /// Every title in these libraries: a library-only filter whose
    /// libraries hold at least two titles, left to the history read itself.
    Libraries(Vec<String>),
}

/// With `library_scope_in_query` false a library-only filter always resolves
/// to its title ids.
async fn resolve_title_history_scope(
    app: &AppUseCase,
    filter: &TitleHistoryFilter,
    library_scope_in_query: bool,
) -> AppResult<TitleHistoryScope> {
    let titles = &app.services.catalog.titles;
    match (
        filter.title_ids.as_ref(),
        filter.title_search.as_ref(),
        filter.library_ids.as_deref(),
    ) {
        // Chosen titles inside a library scope: look up only those titles'
        // libraries instead of listing every title in the scope.
        (Some(title_ids), None, Some(library_ids)) => {
            if library_ids.is_empty() || title_ids.is_empty() {
                return Ok(TitleHistoryScope::Titles(Vec::new()));
            }
            let library_ids = library_ids.iter().collect::<HashSet<_>>();
            let scoped_set = titles
                .list_library_ids_for_titles(title_ids)
                .await?
                .into_iter()
                .filter(|(_, library_id)| library_ids.contains(library_id))
                .map(|(title_id, _)| title_id)
                .collect::<HashSet<_>>();
            Ok(TitleHistoryScope::Titles(
                title_ids
                    .iter()
                    .filter(|title_id| scoped_set.contains(*title_id))
                    .cloned()
                    .collect(),
            ))
        }
        // A library scope alone. Whether it holds no title, one title or
        // more decides the page, so two ids settle it; with more the history
        // read names the libraries rather than every title in them.
        (None, None, Some(library_ids)) => {
            if !library_scope_in_query {
                // The full title read every library-only page used to make.
                return Ok(TitleHistoryScope::Titles(
                    titles
                        .list_with_projection(
                            None,
                            Some(library_ids),
                            None,
                            crate::TitleListProjection::without_canonical_tags(),
                        )
                        .await?
                        .into_iter()
                        .map(|title| title.id)
                        .collect(),
                ));
            }
            let first = titles
                .list_title_ids_for_libraries(library_ids, Some(2))
                .await?;
            Ok(if first.len() < 2 {
                TitleHistoryScope::Titles(first)
            } else {
                TitleHistoryScope::Libraries(library_ids.to_vec())
            })
        }
        (title_ids, Some(title_search), library_ids) => {
            // Only the ids are used, so the search reads no external ids or
            // canonical tags.
            let matched = titles
                .list_with_projection(
                    None,
                    library_ids,
                    Some(title_search.clone()),
                    crate::TitleListProjection::without_canonical_tags().without_external_ids(),
                )
                .await?
                .into_iter()
                .map(|title| title.id);
            Ok(TitleHistoryScope::Titles(match title_ids {
                Some(title_ids) => {
                    let scoped_set = matched.collect::<HashSet<_>>();
                    title_ids
                        .iter()
                        .filter(|title_id| scoped_set.contains(*title_id))
                        .cloned()
                        .collect()
                }
                None => matched.collect(),
            }))
        }
        (Some(title_ids), None, None) => Ok(TitleHistoryScope::Titles(title_ids.clone())),
        (None, None, None) => Ok(TitleHistoryScope::Titles(Vec::new())),
    }
}

async fn hydrate_title_history_record_contexts(
    app: &AppUseCase,
    records: &mut [TitleHistoryRecord],
) -> AppResult<()> {
    // `library_id` is never carried on the event payload, so every distinct
    // title in the page needs the lookup that title_name/facet already used.
    // The set is deduplicated by title id, so widening the condition adds at
    // most one lookup per distinct title on the page, never one per row.
    let missing_title_ids = records
        .iter()
        .filter(|record| {
            record.title_name.is_none()
                || record.facet.is_none()
                || record.library_id.is_none()
                || record.poster_url.is_none()
        })
        // A record with no catalog title has nothing to hydrate from.
        .filter_map(|record| record.title_id.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if missing_title_ids.is_empty() {
        return Ok(());
    }

    for title in app
        .services
        .catalog
        .titles
        .get_by_ids(&missing_title_ids)
        .await?
    {
        for record in records
            .iter_mut()
            .filter(|record| record.title_id.as_deref() == Some(title.id.as_str()))
        {
            if record.title_name.is_none() {
                record.title_name = Some(title.name.clone());
            }
            if record.facet.is_none() {
                record.facet = Some(title.facet.clone());
            }
            if record.library_id.is_none() {
                record.library_id = Some(title.library_id.clone());
            }
            if record.poster_url.is_none() {
                record.poster_url = title.poster_url.clone();
            }
        }
    }

    Ok(())
}

async fn project_episode_title_history(
    app: &AppUseCase,
    episode_id: &str,
    limit: usize,
) -> AppResult<Vec<TitleHistoryRecord>> {
    if limit == 0 {
        return Ok(Vec::new());
    }

    let mut domain_filter = DomainEventFilter {
        event_types: Some(TITLE_HISTORY_DOMAIN_EVENT_TYPES.to_vec()),
        ..DomainEventFilter::default()
    };
    let mut before_sequence = None;
    let mut records = Vec::new();

    loop {
        domain_filter.after_sequence = None;
        domain_filter.before_sequence = before_sequence;
        domain_filter.limit = 500;

        let batch = app
            .services
            .events
            .domain_events
            .list(&domain_filter)
            .await?;
        if batch.is_empty() {
            break;
        }

        before_sequence = batch.last().map(|event| event.sequence);
        for event in &batch {
            for record in title_history_records_from_domain_event(event) {
                if record.episode_id.as_deref() != Some(episode_id) {
                    continue;
                }

                records.push(record);
                if records.len() >= limit {
                    return Ok(records);
                }
            }
        }

        if batch.len() < 500 {
            break;
        }
    }

    Ok(records)
}

/// The `TitleUpdated` event `emit_title_updated_activity` appends.
pub(crate) fn title_updated_domain_event(
    actor: impl Into<DomainEventActor>,
    title: &Title,
) -> NewDomainEvent {
    new_title_domain_event(
        actor.into(),
        title,
        DomainEventPayload::TitleUpdated(TitleUpdatedEventData {
            title: title_context_snapshot(title),
        }),
    )
}

/// The `MetadataHydrationUpdated` event
/// `emit_metadata_hydration_updated_event` appends.
pub(crate) fn metadata_hydration_updated_domain_event(
    title: &Title,
    state: MetadataHydrationState,
    reason: Option<String>,
) -> NewDomainEvent {
    new_title_domain_event(
        None,
        title,
        DomainEventPayload::MetadataHydrationUpdated(MetadataHydrationUpdatedEventData {
            title: title_context_snapshot(title),
            state,
            reason,
        }),
    )
}

impl AppUseCase {
    /// Canonical reactive bus event for title-list/detail refresh. Flows that
    /// change title-visible UI state should emit this instead of open-coding
    /// scan- or workflow-specific refresh signals.
    pub(crate) async fn emit_title_updated_activity(
        &self,
        actor: impl Into<DomainEventActor>,
        title: &Title,
    ) {
        if let Err(error) = self
            .append_domain_event(title_updated_domain_event(actor, title))
            .await
        {
            tracing::warn!(
                title_id = %title.id,
                error = %error,
                "failed to append title updated domain event"
            );
        }
    }

    pub async fn emit_configuration_changed_event(
        &self,
        actor: impl Into<DomainEventActor>,
        resource_type: impl Into<String>,
        resource_id: Option<String>,
        action: ConfigurationChangeAction,
    ) {
        let actor = actor.into();
        if let Err(error) = self
            .append_domain_event(new_global_domain_event(
                actor,
                DomainEventPayload::ConfigurationChanged(ConfigurationChangedEventData {
                    resource_type: resource_type.into(),
                    resource_id,
                    action,
                }),
            ))
            .await
        {
            tracing::warn!(error = %error, "failed to append configuration changed domain event");
        }
    }

    pub(crate) async fn emit_metadata_hydration_updated_event(
        &self,
        title: &Title,
        state: MetadataHydrationState,
        reason: Option<String>,
    ) {
        if let Err(error) = self
            .append_domain_event(metadata_hydration_updated_domain_event(
                title, state, reason,
            ))
            .await
        {
            tracing::warn!(
                title_id = %title.id,
                error = %error,
                "failed to append metadata hydration domain event"
            );
        }
    }

    /// Append hydration-related history events in one commit. The rows,
    /// their order and their payloads are the ones the single-event
    /// emitters would write; only the number of commits differs.
    pub(crate) async fn emit_title_activity_events(&self, events: Vec<NewDomainEvent>) {
        if events.is_empty() {
            return;
        }
        let event_count = events.len();
        if let Err(error) = self.append_domain_events(events).await {
            tracing::warn!(
                event_count,
                error = %error,
                "failed to append metadata hydration domain events"
            );
        }
    }

    pub(crate) async fn emit_acquisition_candidate_rejected_event(
        &self,
        actor: impl Into<DomainEventActor>,
        title: &Title,
        source_title: impl Into<String>,
        reason_code: impl Into<String>,
    ) {
        let actor = actor.into();
        if let Err(error) = self
            .append_domain_event(new_title_domain_event(
                actor,
                title,
                DomainEventPayload::AcquisitionCandidateRejected(
                    AcquisitionCandidateRejectedEventData {
                        title: title_context_snapshot(title),
                        source_title: source_title.into(),
                        reason_code: reason_code.into(),
                    },
                ),
            ))
            .await
        {
            tracing::warn!(
                title_id = %title.id,
                error = %error,
                "failed to append acquisition candidate rejected domain event"
            );
        }
    }

    pub(crate) async fn emit_import_requested_event(
        &self,
        actor: impl Into<DomainEventActor>,
        title: Option<&Title>,
        client_type: impl Into<String>,
        source_ref: impl Into<String>,
        request_kind: ImportRequestKind,
    ) {
        let actor = actor.into();
        let client_type = client_type.into();
        let source_ref = source_ref.into();
        let payload = DomainEventPayload::ImportRequested(ImportRequestedEventData {
            title: title.map(title_context_snapshot),
            client_type: client_type.clone(),
            source_ref: source_ref.clone(),
            request_kind,
        });

        let result = match title {
            Some(title) => {
                self.append_domain_event(new_title_domain_event(actor, title, payload))
                    .await
            }
            None => {
                self.append_domain_event(new_global_domain_event(actor, payload))
                    .await
            }
        };

        if let Err(error) = result {
            tracing::warn!(error = %error, client_type, source_ref, "failed to append import requested domain event");
        }
    }

    pub(crate) async fn emit_download_queue_item_command_issued_event(
        &self,
        actor: impl Into<DomainEventActor>,
        item_id: impl Into<String>,
        action: DownloadQueueCommandAction,
    ) {
        self.emit_download_queue_item_command_issued_event_with_detail(
            actor, item_id, action, None,
        )
        .await;
    }

    pub(crate) async fn emit_download_queue_item_command_issued_event_with_detail(
        &self,
        actor: impl Into<DomainEventActor>,
        item_id: impl Into<String>,
        action: DownloadQueueCommandAction,
        detail: Option<String>,
    ) {
        let actor = actor.into();
        let item_id = item_id.into();
        if let Err(error) = self
            .append_domain_event(new_download_queue_domain_event(
                actor,
                item_id.clone(),
                DomainEventPayload::DownloadQueueItemCommandIssued(
                    DownloadQueueItemCommandIssuedEventData {
                        item_id: item_id.clone(),
                        action,
                        detail,
                    },
                ),
            ))
            .await
        {
            tracing::warn!(error = %error, item_id, "failed to append download queue command domain event");
        }
    }

    pub(crate) async fn emit_post_processing_completed_event(
        &self,
        actor: impl Into<DomainEventActor>,
        title: &Title,
        script_name: impl Into<String>,
        result: PostProcessingResult,
        exit_code: Option<i32>,
    ) {
        let actor = actor.into();
        let script_name = script_name.into();
        if let Err(error) = self
            .append_domain_event(new_title_domain_event(
                actor,
                title,
                DomainEventPayload::PostProcessingCompleted(PostProcessingCompletedEventData {
                    title: title_context_snapshot(title),
                    script_name: script_name.clone(),
                    result,
                    exit_code,
                }),
            ))
            .await
        {
            tracing::warn!(
                title_id = %title.id,
                error = %error,
                script_name,
                "failed to append post-processing domain event"
            );
        }
    }

    /// Records a subtitle download. `actor` is the user for a manual
    /// download and `None` for the automatic search.
    pub(crate) async fn emit_subtitle_downloaded_event(
        &self,
        actor: Option<&User>,
        title: &Title,
        data: SubtitleDownloadedEventData,
    ) {
        let actor: DomainEventActor = match actor {
            Some(user) => user.into(),
            None => None::<String>.into(),
        };
        if let Err(error) = self
            .append_domain_event(new_title_domain_event(
                actor,
                title,
                DomainEventPayload::SubtitleDownloaded(data),
            ))
            .await
        {
            tracing::warn!(title_id = %title.id, error = %error, "failed to append subtitle downloaded domain event");
        }
    }

    pub(crate) async fn emit_subtitle_search_failed_event(
        &self,
        title: &Title,
        data: SubtitleSearchFailedEventData,
    ) {
        if let Err(error) = self
            .append_domain_event(new_title_domain_event(
                None::<String>,
                title,
                DomainEventPayload::SubtitleSearchFailed(data),
            ))
            .await
        {
            tracing::warn!(title_id = %title.id, error = %error, "failed to append subtitle search failed domain event");
        }
    }

    /// Records a user deleting a subtitle, or deleting and blocklisting it.
    pub(crate) async fn emit_subtitle_removed_event(
        &self,
        actor: &User,
        title: &Title,
        blocklisted: bool,
        data: SubtitleRemovedEventData,
    ) {
        let payload = if blocklisted {
            DomainEventPayload::SubtitleBlocklisted(data)
        } else {
            DomainEventPayload::SubtitleDeleted(data)
        };
        if let Err(error) = self
            .append_domain_event(new_title_domain_event(actor, title, payload))
            .await
        {
            tracing::warn!(title_id = %title.id, error = %error, "failed to append subtitle removed domain event");
        }
    }

    pub async fn evaluate_policy(
        &self,
        actor: &User,
        input: PolicyInput,
    ) -> AppResult<PolicyOutput> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&input.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", input.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let mut reason_codes = vec!["default_policy_evaluation".to_string()];
        if input.has_existing_file {
            reason_codes.push("existing_file_present".to_string());
        }

        let score = if input.requested_mode == scryer_domain::RequestedMode::Manual {
            100.0
        } else {
            80.0
        };

        Ok(PolicyOutput {
            decision: true,
            score,
            reason_codes,
            explanation: format!(
                "policy evaluation for title {} in {} mode",
                input.title_id,
                input.requested_mode.as_str()
            ),
            scoring_log: vec![],
        })
    }

    pub async fn recent_events(
        &self,
        actor: &User,
        title_id: Option<String>,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<HistoryEvent>> {
        if let Some(title_id) = title_id.as_deref() {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {title_id}"),
                    )
                })?;
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        } else {
            require_actor_activity_feed(self, actor).await?;
        }
        let offset = offset.max(0) as usize;
        let limit = limit.max(1) as usize;
        let user_facing_event_types = user_facing_domain_event_types();
        let history = load_recent_authorized_projected_domain_events(
            self,
            actor,
            DomainEventFilter {
                title_id,
                event_types: Some(user_facing_event_types),
                ..DomainEventFilter::default()
            },
            offset.saturating_add(limit),
            history_event_from_domain_event,
        )
        .await?;
        Ok(history.into_iter().skip(offset).take(limit).collect())
    }

    pub(crate) async fn recent_activity_page(
        &self,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<ActivityEvent>> {
        let offset = offset.max(0) as usize;
        let limit = limit.max(1) as usize;
        let user_facing_event_types = user_facing_domain_event_types();
        let activities = load_recent_projected_domain_events(
            self,
            DomainEventFilter {
                event_types: Some(user_facing_event_types),
                ..DomainEventFilter::default()
            },
            offset.saturating_add(limit),
            activity_event_from_domain_event,
        )
        .await?;
        Ok(activities.into_iter().skip(offset).take(limit).collect())
    }

    pub async fn recent_activity(
        &self,
        actor: &User,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<ActivityEvent>> {
        require_actor_activity_feed(self, actor).await?;
        let offset = offset.max(0) as usize;
        let limit = limit.max(1) as usize;
        let user_facing_event_types = user_facing_domain_event_types();
        let activities = load_recent_authorized_projected_domain_events(
            self,
            actor,
            DomainEventFilter {
                event_types: Some(user_facing_event_types),
                ..DomainEventFilter::default()
            },
            offset.saturating_add(limit),
            activity_event_from_domain_event,
        )
        .await?;
        Ok(activities.into_iter().skip(offset).take(limit).collect())
    }

    pub async fn list_domain_events(
        &self,
        actor: &User,
        filter: &DomainEventFilter,
    ) -> AppResult<Vec<DomainEvent>> {
        Ok(self.scan_domain_events(actor, filter, None).await?.events)
    }

    /// [`Self::list_domain_events`] that reads at most
    /// [`DOMAIN_EVENT_FEED_SOURCE_PAGE_BUDGET`] source pages. When it stops at
    /// the budget, the page names the last sequence it examined, and a read
    /// that resumes after it continues where this one stopped. Reading on from
    /// each page's resume point, or from its last event when it has none,
    /// yields the same events in the same order as unbounded reads would.
    pub async fn list_domain_events_within_budget(
        &self,
        actor: &User,
        filter: &DomainEventFilter,
    ) -> AppResult<DomainEventFeedPage> {
        self.scan_domain_events(actor, filter, Some(DOMAIN_EVENT_FEED_SOURCE_PAGE_BUDGET))
            .await
    }

    async fn scan_domain_events(
        &self,
        actor: &User,
        filter: &DomainEventFilter,
        source_page_budget: Option<usize>,
    ) -> AppResult<DomainEventFeedPage> {
        require_actor_activity_feed(self, actor).await?;
        let target_len = if filter.limit == 0 {
            100
        } else {
            filter.limit.min(500)
        };
        let visibility = EventVisibility::load(self, actor).await?;
        let mut title_library_cache = HashMap::new();
        let mut visible = Vec::new();

        let forward = filter.after_sequence.is_some() && filter.before_sequence.is_none();
        let mut page_filter = filter.clone();
        page_filter.limit = 500;
        let mut source_pages = 0_usize;

        loop {
            let events = self
                .services
                .events
                .domain_events
                .list(&page_filter)
                .await?;
            if events.is_empty() {
                break;
            }
            source_pages += 1;

            let next_sequence = events.last().map(|event| event.sequence);
            let batch_len = events.len();
            prefetch_event_title_libraries(self, &events, &mut title_library_cache).await?;
            for event in events {
                if event_allowed(self, actor, &event, &visibility, &mut title_library_cache).await?
                {
                    visible.push(event);
                    if visible.len() >= target_len {
                        return Ok(DomainEventFeedPage {
                            events: visible,
                            resume_after_sequence: None,
                        });
                    }
                }
            }

            if batch_len < 500 {
                break;
            }

            if source_page_budget.is_some_and(|budget| source_pages >= budget) {
                return Ok(DomainEventFeedPage {
                    events: visible,
                    resume_after_sequence: next_sequence,
                });
            }

            if forward {
                page_filter.after_sequence = next_sequence;
            } else {
                page_filter.before_sequence = next_sequence;
            }
        }
        Ok(DomainEventFeedPage {
            events: visible,
            resume_after_sequence: None,
        })
    }

    pub async fn audit_log(
        &self,
        actor: &User,
        filter: &DomainEventFilter,
    ) -> AppResult<Vec<DomainEvent>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let mut filter = filter.clone();
        filter.limit = if filter.limit == 0 {
            100
        } else {
            filter.limit.min(500)
        };
        // Audit permissions do not grant access to another member's facts.
        let target_len = filter.limit;
        let forward = filter.after_sequence.is_some() && filter.before_sequence.is_none();
        let mut visible = Vec::new();
        filter.limit = 500;
        loop {
            let events = self.services.events.domain_events.list(&filter).await?;
            let next_sequence = events.last().map(|event| event.sequence);
            let batch_len = events.len();
            for event in events {
                if matches!(&event.stream, scryer_domain::DomainEventStream::User { user_id } if user_id != &actor.id)
                {
                    continue;
                }
                visible.push(event);
                if visible.len() == target_len {
                    return Ok(visible);
                }
            }
            if batch_len < 500 {
                break;
            }
            if forward {
                filter.after_sequence = next_sequence;
            } else {
                filter.before_sequence = next_sequence;
            }
        }
        Ok(visible)
    }

    /// The current tail of the event log; subscriptions start from here so a
    /// fresh client only sees events that happen after it connected.
    pub async fn latest_domain_event_sequence(&self, actor: &User) -> AppResult<i64> {
        require_actor_activity_feed(self, actor).await?;
        self.services.events.domain_events.latest_sequence().await
    }

    pub async fn list_activity_events_after_sequence(
        &self,
        actor: &User,
        after_sequence: i64,
        limit: usize,
    ) -> AppResult<Vec<(i64, ActivityEvent)>> {
        require_actor_activity_feed(self, actor).await?;
        let target_len = limit.clamp(1, 500);
        let visibility = EventVisibility::load(self, actor).await?;
        let mut title_library_cache = HashMap::new();
        let mut visible = Vec::new();
        let mut page_filter = DomainEventFilter {
            event_types: Some(user_facing_domain_event_types()),
            after_sequence: Some(after_sequence),
            limit: 500,
            ..DomainEventFilter::default()
        };

        loop {
            let events = self
                .services
                .events
                .domain_events
                .list(&page_filter)
                .await?;
            let Some(last_sequence) = events.last().map(|event| event.sequence) else {
                break;
            };
            let batch_len = events.len();
            prefetch_event_title_libraries(self, &events, &mut title_library_cache).await?;
            for event in events {
                let Some(activity) = activity_event_from_domain_event(&event) else {
                    continue;
                };
                let activity =
                    if event_allowed(self, actor, &event, &visibility, &mut title_library_cache)
                        .await?
                    {
                        activity
                    } else if !matches!(event.stream, scryer_domain::DomainEventStream::User { .. })
                        && activity_kind_refreshes_catalog(&activity.kind)
                        && event_title_allowed(
                            self,
                            event.title_id.as_deref(),
                            &visibility.view,
                            &mut title_library_cache,
                        )
                        .await?
                    {
                        catalog_refresh_signal(activity)
                    } else {
                        continue;
                    };
                visible.push((event.sequence, activity));
                if visible.len() >= target_len {
                    return Ok(visible);
                }
            }
            if batch_len < 500 {
                break;
            }
            page_filter.after_sequence = Some(last_sequence);
        }
        Ok(visible)
    }

    pub async fn subscribe_activity_events(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<ActivityEvent>> {
        require_actor_activity_feed(self, actor).await?;
        let (tx, rx) = broadcast::channel(128);
        let app = self.clone();
        let actor = actor.clone();
        tokio::spawn(async move {
            let mut wake_rx = app.runtime.events.domain_event_broadcast.subscribe();
            let mut cursor = 0_i64;

            loop {
                match app
                    .list_activity_events_after_sequence(&actor, cursor, 100)
                    .await
                {
                    Ok(events) if !events.is_empty() => {
                        for (sequence, event) in events {
                            cursor = sequence;
                            if tx.send(event).is_err() {
                                return;
                            }
                        }
                        continue;
                    }
                    Ok(_) => {}
                    Err(error) => {
                        tracing::warn!("activity subscription replay failed: {error}");
                        break;
                    }
                }

                match wake_rx.recv().await {
                    Ok(sequence) => {
                        if sequence > cursor {
                            cursor = sequence.saturating_sub(1);
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        tracing::debug!("activity subscription lagged, skipped {n} wakeups");
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        Ok(rx)
    }

    pub async fn subscribe_domain_event_sequences(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<i64>> {
        require_actor_activity_feed(self, actor).await?;
        Ok(self.runtime.events.domain_event_broadcast.subscribe())
    }

    pub async fn subscribe_import_history(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<()>> {
        require_actor_activity_feed(self, actor).await?;
        Ok(self.runtime.events.import_history_broadcast.subscribe())
    }

    pub async fn subscribe_indexers_changed(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<()>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        Ok(self.runtime.events.indexers_changed_broadcast.subscribe())
    }

    pub async fn active_library_scans(&self, actor: &User) -> AppResult<Vec<LibraryScanSession>> {
        let visibility = load_library_scan_visibility(self, actor).await?;
        Ok(self
            .runtime
            .library
            .library_scan_tracker
            .list_active()
            .await
            .into_iter()
            .filter(|session| library_scan_session_visible(session, &visibility))
            .collect())
    }

    pub async fn library_scan_session(
        &self,
        actor: &User,
        session_id: &str,
    ) -> AppResult<Option<LibraryScanSession>> {
        let session_id = session_id.trim();
        if session_id.is_empty() {
            return Ok(None);
        }

        let visibility = load_library_scan_visibility(self, actor).await?;
        if let Some(session) = self
            .runtime
            .library
            .library_scan_tracker
            .get_session(session_id)
            .await
        {
            return Ok(library_scan_session_visible(&session, &visibility).then_some(session));
        }

        let Some(session) =
            crate::library_scan_coordinator::load_projected_library_scan_session(self, session_id)
                .await?
        else {
            return Ok(None);
        };

        Ok(library_scan_session_visible(&session, &visibility).then_some(session))
    }

    pub async fn subscribe_library_scan_progress(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<LibraryScanSession>> {
        let (initial_sessions, mut receiver) = self
            .runtime
            .library
            .library_scan_tracker
            .subscribe_with_initial_snapshot()
            .await;
        let visibility = load_library_scan_visibility(self, actor).await?;
        let (tx, rx) = broadcast::channel(128);
        let app = self.clone();
        let actor = actor.clone();
        tokio::spawn(async move {
            for session in initial_sessions {
                if !library_scan_session_visible(&session, &visibility) {
                    continue;
                }
                if tx.send(session).is_err() {
                    return;
                }
            }

            loop {
                match receiver.recv().await {
                    Ok(session) => {
                        // Libraries can be created during this connection.
                        // Recheck the affected facet rather than retaining the
                        // subscription's original library allowlist indefinitely.
                        let visible_ids = match app
                            .authorized_library_ids(
                                &actor,
                                Some(session.facet.clone()),
                                LibraryPermission::View,
                            )
                            .await
                        {
                            Ok(ids) => ids,
                            Err(error) => {
                                tracing::warn!(%error, "library scan visibility refresh failed");
                                continue;
                            }
                        };
                        if !session
                            .library_id
                            .as_ref()
                            .map_or_else(|| !visible_ids.is_empty(), |id| visible_ids.contains(id))
                        {
                            continue;
                        }
                        if tx.send(session).is_err() {
                            return;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        tracing::debug!("library scan subscription lagged, skipped {n} updates");
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        Ok(rx)
    }

    pub async fn subscribe_library_scan_state(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<LibraryScanSession>> {
        self.subscribe_library_scan_progress(actor).await
    }

    pub async fn subscribe_settings_changed(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<Vec<String>>> {
        require_actor_view_library(self, actor).await?;
        Ok(self.runtime.events.settings_changed_broadcast.subscribe())
    }

    pub async fn subscribe_provider_catalog_changed(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<Vec<crate::ProviderCatalogFamily>>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        Ok(self
            .runtime
            .events
            .provider_catalog_changed_broadcast
            .subscribe())
    }

    pub async fn subscribe_plugin_install_progress(
        &self,
        actor: &User,
        plugin_id: &str,
    ) -> AppResult<tokio::sync::watch::Receiver<crate::PluginInstallProgressSnapshot>> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.runtime
            .plugins
            .plugin_install_orchestrator
            .subscribe(&actor.id, plugin_id)
            .await
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::EventReason::ActivePluginInstallProgressNotFound,
                    format!("no active plugin install progress for '{plugin_id}'"),
                )
            })
    }

    pub async fn subscribe_download_queue_state(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<Vec<DownloadQueueItem>>> {
        self.subscribe_download_queue(actor).await
    }

    pub async fn subscribe_job_run_state(
        &self,
        actor: &User,
    ) -> AppResult<broadcast::Receiver<JobRun>> {
        self.subscribe_job_run_events(actor).await
    }

    /// The import evidence of one batch of dashboard events, keyed by import,
    /// title and episode. An import with no episode ids is read for its
    /// episode-less rows only, as each event's own read was.
    async fn dashboard_import_evidence(
        &self,
        import_ids: Vec<String>,
        episode_ids: Vec<String>,
    ) -> AppResult<HashMap<DashboardImportEvidenceKey, crate::DashboardImportEvidence>> {
        let mut evidence = HashMap::new();
        if import_ids.is_empty() {
            return Ok(evidence);
        }
        let import_artifacts = &self.services.workflow.import_artifacts;
        let mut rows = Vec::new();
        if episode_ids.is_empty() {
            rows = import_artifacts
                .dashboard_import_artifacts(&import_ids, &[])
                .await?;
        } else {
            for chunk in episode_ids.chunks(DASHBOARD_IMPORT_EVIDENCE_EPISODE_CHUNK) {
                rows.extend(
                    import_artifacts
                        .dashboard_import_artifacts(&import_ids, chunk)
                        .await?,
                );
            }
        }
        for row in rows {
            evidence.insert(
                (
                    row.import_id.clone(),
                    row.title_id.clone(),
                    row.episode_id.clone(),
                ),
                row,
            );
        }
        Ok(evidence)
    }

    pub async fn dashboard_recent_imports(
        &self,
        actor: &User,
        limit: usize,
    ) -> AppResult<Vec<crate::DashboardRecentImport>> {
        let limit = limit.clamp(1, 50);
        let library_ids = self.require_privileged_library_ids(actor, None).await?;
        let mut items = Vec::with_capacity(limit);
        let mut before = None;
        let mut seen_files = HashSet::new();
        // Bound even pathological legacy logs with repeated facts. Normal pages
        // need one batch; paired completion/upgrade facts may need another.
        for _ in 0..25 {
            let events = self
                .services
                .events
                .domain_events
                .recent_import_events(&library_ids, before, 8)
                .await?;
            if events.is_empty() {
                break;
            }
            before = events.last().map(|event| event.sequence);
            // One evidence read covers the whole batch of events.
            let mut prepared = Vec::with_capacity(events.len());
            let mut batch_import_ids = HashSet::new();
            let mut batch_episode_ids = HashSet::new();
            for event in &events {
                let file_id = match &event.payload {
                    DomainEventPayload::MediaFileUpgraded(data) => data.current_file_id.clone(),
                    _ => None,
                };
                let Some(mut base) = title_history_record_from_domain_event(event) else {
                    continue;
                };
                let mut episode_ids = std::mem::take(&mut base.episode_ids)
                    .into_iter()
                    .map(Some)
                    .collect::<Vec<_>>();
                if episode_ids.len() > 1 {
                    base.size_bytes = None;
                }
                base.data_json = None;
                if episode_ids.is_empty() {
                    episode_ids.push(None);
                }
                if let Some(import_id) = &base.import_id {
                    batch_import_ids.insert(import_id.clone());
                    batch_episode_ids.extend(episode_ids.iter().flatten().cloned());
                }
                prepared.push((file_id, base, episode_ids));
            }
            let artifacts = self
                .dashboard_import_evidence(
                    batch_import_ids.into_iter().collect(),
                    batch_episode_ids.into_iter().collect(),
                )
                .await?;
            // Mixed packs are judged episode by episode before accepted rows are
            // limited, so upgrades cannot hide later new episodes.
            'events: for (file_id, base, episode_ids) in prepared {
                for episode_id in &episode_ids {
                    let artifact = artifacts.get(&(
                        base.import_id.clone(),
                        base.title_id.clone(),
                        episode_id.clone(),
                    ));
                    let Some(kind) = dashboard_import_kind(&base.event_type, artifact) else {
                        continue;
                    };
                    let identity = file_id
                        .clone()
                        .or_else(|| artifact.and_then(|a| a.imported_media_file_id.clone()));
                    if let Some(identity) = identity
                        && !seen_files.insert((identity, episode_id.clone()))
                    {
                        continue;
                    }
                    let mut record = base.clone();
                    record.episode_id = episode_id.clone();
                    record.id =
                        format!("{}:{}", record.id, episode_id.as_deref().unwrap_or("movie"));
                    items.push(crate::DashboardRecentImport {
                        record,
                        episode: None,
                        kind,
                    });
                    if items.len() == limit {
                        break 'events;
                    }
                }
            }
            if items.len() == limit || events.len() < 8 {
                break;
            }
        }
        let title_ids = items
            .iter()
            .filter_map(|i| i.record.title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let episode_ids = items
            .iter()
            .filter_map(|i| i.record.episode_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let titles = self.services.catalog.titles.get_by_ids(&title_ids).await?;
        let episodes = self
            .services
            .catalog
            .shows
            .get_episodes_by_ids(&episode_ids)
            .await?;
        // Recheck current library ownership after hydration, including moves
        // racing the event read. Never expose metadata from a different title.
        items.retain_mut(|item| {
            let Some(title) = titles.iter().find(|t| {
                Some(&t.id) == item.record.title_id.as_ref() && library_ids.contains(&t.library_id)
            }) else {
                return false;
            };
            item.record.title_name = Some(title.name.clone());
            item.record.library_id = Some(title.library_id.clone());
            item.record.facet = Some(title.facet.clone());
            item.record.poster_url = title.poster_url.clone();
            item.episode = episodes
                .iter()
                .find(|e| Some(&e.id) == item.record.episode_id.as_ref() && e.title_id == title.id)
                .cloned();
            true
        });
        Ok(items)
    }

    pub async fn list_title_history(
        &self,
        actor: &User,
        filter: &TitleHistoryFilter,
    ) -> AppResult<TitleHistoryPage> {
        self.list_title_history_page_scoped(actor, filter, true)
            .await
    }

    /// [`Self::list_title_history`] with every library scope resolved to
    /// its title ids before the history read, the form the library-scoped
    /// read must match.
    #[cfg(test)]
    pub(crate) async fn list_title_history_with_title_ids(
        &self,
        actor: &User,
        filter: &TitleHistoryFilter,
    ) -> AppResult<TitleHistoryPage> {
        self.list_title_history_page_scoped(actor, filter, false)
            .await
    }

    async fn list_title_history_page_scoped(
        &self,
        actor: &User,
        filter: &TitleHistoryFilter,
        library_scope_in_query: bool,
    ) -> AppResult<TitleHistoryPage> {
        let library_ids = self.require_privileged_library_ids(actor, None).await?;
        let mut scoped_filter = filter.clone();
        if let Some(collection_id) = &filter.collection_id {
            let collection = self.get_collection(actor, collection_id).await?;
            scoped_filter.title_ids = Some(
                collection
                    .into_iter()
                    .filter(|collection| {
                        filter
                            .title_ids
                            .as_ref()
                            .is_none_or(|ids| ids.contains(&collection.title_id))
                    })
                    .map(|collection| collection.title_id)
                    .collect(),
            );
        }
        scoped_filter.library_ids = Some(match filter.library_ids.as_ref() {
            Some(requested_library_ids) => {
                let allowed_library_ids = library_ids.into_iter().collect::<HashSet<_>>();
                requested_library_ids
                    .iter()
                    .filter(|library_id| allowed_library_ids.contains(*library_id))
                    .cloned()
                    .collect()
            }
            None => library_ids,
        });
        if filter.title != crate::TitleCatalogFilter::default() {
            let title_filter = std::mem::take(&mut scoped_filter.title);
            match self
                .title_history_title_match(&scoped_filter, title_filter, library_scope_in_query)
                .await?
            {
                crate::TitleCatalogMatch::Ids(title_ids) => {
                    scoped_filter.title_ids = Some(title_ids);
                }
                // Two titles or more match, so request history follows the
                // event-type filter alone, as it does for a library scope,
                // and the page is the grouped read the predicate was asked
                // for. An event with no catalog title never matches.
                crate::TitleCatalogMatch::Predicate(predicate) => {
                    return project_grouped_title_history_page(
                        self,
                        &scoped_filter,
                        Some(TitleHistoryTitleScope::Matching(&predicate)),
                        false,
                    )
                    .await;
                }
            }
        }
        // The library scope above is authorization, not a filter the user
        // chose: with "All Libraries" selected the page still arrives here as
        // an explicit list of every library the actor holds privileged access
        // to. An unlinked
        // grab has no title and therefore no library, so it can never be named
        // by that list and has to be admitted separately. Gate it on the same
        // permission `event_allowed` uses for title-less events, which is also
        // the permission required to make an unlinked grab in the first place
        // (`interactive_release_search` requires ManageSystemSettings), so only
        // an actor who could have performed the grab can see it.
        let include_titleless = self
            .has_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        project_title_history_page(
            self,
            &scoped_filter,
            include_titleless,
            library_scope_in_query,
        )
        .await
    }

    /// The titles in `filter`'s library scope that pass `title_filter`, kept
    /// to its chosen titles when it names any. When the page is the grouped
    /// read over the whole scope, the title store answers with its predicate
    /// once two titles match, and the history statement tests titles itself;
    /// otherwise the matches are listed.
    async fn title_history_title_match(
        &self,
        filter: &TitleHistoryFilter,
        mut title_filter: crate::TitleCatalogFilter,
        library_scope_in_query: bool,
    ) -> AppResult<crate::TitleCatalogMatch> {
        let mut library_ids = filter.library_ids.clone().unwrap_or_default();
        if library_ids.is_empty() {
            return Ok(crate::TitleCatalogMatch::Ids(Vec::new()));
        }
        library_ids.sort_unstable();
        library_ids.dedup();
        self.prepare_title_catalog_filter(&mut title_filter, &library_ids)
            .await?;
        let titles = &self.services.catalog.titles;
        if let Some(chosen) = filter.title_ids.as_ref() {
            // No chosen titles would read as no id narrowing at all.
            if chosen.is_empty() {
                return Ok(crate::TitleCatalogMatch::Ids(Vec::new()));
            }
            title_filter.title_ids = chosen.clone();
        }
        let requested = filter
            .event_types
            .as_ref()
            .is_some_and(|event_types| event_types.contains(&TitleHistoryEventType::Requested));
        let in_query = library_scope_in_query
            && filter.title_ids.is_none()
            && filter.title_search.is_none()
            && title_history_reads_grouped_page(filter, requested);
        let found = if in_query {
            titles
                .title_catalog_match(&library_ids, title_filter)
                .await?
        } else {
            crate::TitleCatalogMatch::Ids(
                titles
                    .list_title_ids_matching_catalog_filter(None, &library_ids, title_filter)
                    .await?,
            )
        };
        Ok(match found {
            crate::TitleCatalogMatch::Ids(mut matching) => {
                matching.sort_unstable();
                matching.dedup();
                crate::TitleCatalogMatch::Ids(matching)
            }
            predicate => predicate,
        })
    }

    /// Count dashboard activity events over a trailing window and the window
    /// immediately before it.
    ///
    /// `window_hours` is clamped to [`DASHBOARD_ACTIVITY_MIN_WINDOW_HOURS`]
    /// through [`DASHBOARD_ACTIVITY_MAX_WINDOW_HOURS`]. Library visibility is
    /// resolved exactly as [`AppUseCase::list_title_history`] resolves it, so
    /// the tiles never count events the caller could not read in the history
    /// view. The counting itself is one grouped aggregate in the datastore.
    pub async fn dashboard_activity_stats(
        &self,
        actor: &User,
        window_hours: i64,
    ) -> AppResult<DashboardActivityStats> {
        let window_hours = window_hours.clamp(
            DASHBOARD_ACTIVITY_MIN_WINDOW_HOURS,
            DASHBOARD_ACTIVITY_MAX_WINDOW_HOURS,
        );
        // Activity counts summarise history, so they follow its privileged
        // scope. An actor without it gets empty tiles, not a refusal.
        let library_ids = self.privileged_library_ids(actor, None).await?;
        if library_ids.is_empty() {
            return Ok(DashboardActivityStats::default());
        }

        let current_end = Utc::now();
        let window = chrono::Duration::hours(window_hours);
        let current_start = current_end - window;
        let previous_start = current_start - window;
        self.services
            .events
            .domain_events
            .count_dashboard_activity_events(
                &library_ids,
                previous_start,
                current_start,
                current_end,
            )
            .await
    }

    pub async fn list_title_history_for_title(
        &self,
        actor: &User,
        title_id: &str,
        event_types: Option<&[TitleHistoryEventType]>,
        limit: usize,
        offset: usize,
    ) -> AppResult<TitleHistoryPage> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", title_id),
                )
            })?;
        self.require_privileged_library_access(actor, &title.library_id)
            .await?;
        project_title_history_page(
            self,
            &TitleHistoryFilter {
                event_types: event_types.map(|types| types.to_vec()),
                title_ids: Some(vec![title_id.to_string()]),
                library_ids: Some(vec![title.library_id]),
                title_search: None,
                download_id: None,
                episode_id: None,
                collection_id: None,
                group_by_event: false,
                occurred: None,
                actor_kinds: Vec::new(),
                exclude_actor_kinds: Vec::new(),
                title: crate::TitleCatalogFilter::default(),
                limit,
                offset,
            },
            // A single title's own history page: a record with no catalog title
            // behind it is not part of it.
            false,
            true,
        )
        .await
    }

    pub async fn list_title_history_for_episode(
        &self,
        actor: &User,
        episode_id: &str,
        limit: usize,
    ) -> AppResult<Vec<TitleHistoryRecord>> {
        let episode = self
            .services
            .catalog
            .shows
            .get_episode_by_id(episode_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::EventReason::EpisodeNotFound,
                    format!("episode {}", episode_id),
                )
            })?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&episode.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", episode.title_id),
                )
            })?;
        self.require_privileged_library_access(actor, &title.library_id)
            .await?;
        project_episode_title_history(self, episode_id, limit).await
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod title_history_request_filter_tests {
    use super::*;

    #[test]
    fn dashboard_import_classification_preserves_legacy_and_suppresses_upgrade_duplicates() {
        use crate::DashboardImportKind::{Imported, NewImport, Upgrade};
        let mut evidence = crate::DashboardImportEvidence {
            import_id: Some("attempt".into()),
            title_id: Some("title".into()),
            episode_id: Some("episode".into()),
            is_upgrade: true,
            imported_media_file_id: None,
        };
        assert_eq!(
            dashboard_import_kind(&TitleHistoryEventType::Imported, None),
            Some(Imported)
        );
        assert_eq!(
            dashboard_import_kind(&TitleHistoryEventType::Imported, Some(&evidence)),
            None
        );
        assert_eq!(
            dashboard_import_kind(&TitleHistoryEventType::FileUpgraded, Some(&evidence)),
            Some(Upgrade)
        );
        evidence.is_upgrade = false;
        assert_eq!(
            dashboard_import_kind(&TitleHistoryEventType::Imported, Some(&evidence)),
            Some(NewImport)
        );
    }

    fn filter(event_types: Option<Vec<TitleHistoryEventType>>) -> TitleHistoryFilter {
        TitleHistoryFilter {
            event_types,
            ..Default::default()
        }
    }

    fn day(text: &str) -> chrono::NaiveDate {
        chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn instant(text: &str) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339(text)
            .unwrap()
            .with_timezone(&chrono::Utc)
    }

    fn occurred(range: crate::TitleCatalogDateRange, negate: bool) -> TitleHistoryFilter {
        local_occurred(range, negate, 0)
    }

    fn local_occurred(
        range: crate::TitleCatalogDateRange,
        negate: bool,
        utc_offset_minutes: i32,
    ) -> TitleHistoryFilter {
        TitleHistoryFilter {
            occurred: Some(crate::TitleHistoryOccurred {
                range,
                negate,
                utc_offset_minutes,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn history_day_ranges_resolve_to_whole_utc_days_from_today() {
        use crate::TitleCatalogDateRange::*;
        let today = instant("2031-04-10T12:00:00Z");
        let conditions =
            |range| TitleHistoryConditions::from_filter(&occurred(range, false), today);
        let last = conditions(Last(1));
        assert_eq!(last.occurred_from, Some(instant("2031-04-09T00:00:00Z")));
        assert_eq!(last.occurred_until, Some(instant("2031-04-11T00:00:00Z")));
        let before = conditions(Before(day("2031-04-10")));
        assert_eq!(before.occurred_from, None);
        assert_eq!(before.occurred_until, Some(instant("2031-04-10T00:00:00Z")));
        let after = conditions(After(day("2031-04-10")));
        assert_eq!(after.occurred_from, Some(instant("2031-04-11T00:00:00Z")));
        assert_eq!(after.occurred_until, None);
        let between = conditions(Between(day("2031-04-01"), day("2031-04-01")));
        assert_eq!(between.occurred_from, Some(instant("2031-04-01T00:00:00Z")));
        assert_eq!(
            between.occurred_until,
            Some(instant("2031-04-02T00:00:00Z"))
        );
        assert_eq!(
            TitleHistoryConditions::from_filter(&TitleHistoryFilter::default(), today),
            TitleHistoryConditions::default()
        );
    }

    /// Days follow the viewer's clock: a viewer seven hours behind UTC has
    /// not reached the 11th at 03:00 UTC, and their days start at 07:00 UTC.
    #[test]
    fn history_day_ranges_follow_the_viewers_days() {
        use crate::TitleCatalogDateRange::*;
        let now = instant("2031-04-11T03:00:00Z");
        let behind = |range| {
            TitleHistoryConditions::from_filter(&local_occurred(range, false, -7 * 60), now)
        };
        let last = behind(Last(0));
        assert_eq!(last.occurred_from, Some(instant("2031-04-10T07:00:00Z")));
        assert_eq!(last.occurred_until, Some(instant("2031-04-11T07:00:00Z")));
        let between = behind(Between(day("2031-04-01"), day("2031-04-02")));
        assert_eq!(between.occurred_from, Some(instant("2031-04-01T07:00:00Z")));
        assert_eq!(
            between.occurred_until,
            Some(instant("2031-04-03T07:00:00Z"))
        );

        // Ahead of UTC, the 11th has begun and starts the evening before.
        let ahead = TitleHistoryConditions::from_filter(
            &local_occurred(Last(0), false, 9 * 60),
            instant("2031-04-10T20:00:00Z"),
        );
        assert_eq!(ahead.occurred_from, Some(instant("2031-04-10T15:00:00Z")));
        assert_eq!(ahead.occurred_until, Some(instant("2031-04-11T15:00:00Z")));
    }

    #[test]
    fn history_conditions_match_boundaries_negation_and_unread_times() {
        use scryer_domain::DomainEventActorKind::*;
        let today = instant("2031-04-10T12:00:00Z");
        let range = crate::TitleCatalogDateRange::Between(day("2031-04-01"), day("2031-04-01"));
        let inside = TitleHistoryConditions::from_filter(&occurred(range.clone(), false), today);
        let outside = TitleHistoryConditions::from_filter(&occurred(range, true), today);
        for (at, expected) in [
            ("2031-03-31T23:59:59.999999+00:00", false),
            ("2031-04-01T00:00:00+00:00", true),
            ("2031-04-01T23:59:59.999999+00:00", true),
            ("2031-04-02T00:00:00+00:00", false),
            // Another offset is read as its UTC instant.
            ("2031-04-01T20:00:00-05:00", false),
        ] {
            assert_eq!(inside.matches(at, Some(User)), expected, "{at}");
            assert_eq!(outside.matches(at, Some(User)), !expected, "{at}");
        }
        // A time that cannot be read passes no range and every negated one.
        assert!(!inside.matches("not a time", Some(User)));
        assert!(outside.matches("not a time", Some(User)));

        let users = TitleHistoryConditions {
            actor_kinds: vec![User],
            ..Default::default()
        };
        assert!(users.matches("not a time", Some(User)));
        assert!(!users.matches("not a time", Some(Anonymous)));
        // A record with no recorded actor counts as the system.
        assert!(!users.matches("not a time", None));
        let not_system = TitleHistoryConditions {
            exclude_actor_kinds: vec![System],
            ..Default::default()
        };
        assert!(!not_system.matches("not a time", None));
        assert!(not_system.matches("not a time", Some(Anonymous)));
        assert!(TitleHistoryConditions::default().matches("not a time", None));
    }

    #[test]
    fn default_unfiltered_history_does_not_scan_for_requests() {
        assert!(!should_include_request_history(&filter(None), None));
    }

    #[test]
    fn default_single_title_history_includes_matching_requests() {
        let title_ids = vec!["title-1".to_string()];
        assert!(should_include_request_history(
            &filter(None),
            Some(&title_ids),
        ));
    }

    #[test]
    fn explicit_requested_filter_includes_requests_for_known_titles() {
        let title_ids = vec!["title-1".to_string(), "title-2".to_string()];
        assert!(should_include_request_history(
            &filter(Some(vec![TitleHistoryEventType::Requested])),
            Some(&title_ids),
        ));
    }

    #[test]
    fn explicit_requested_filter_without_title_matches_does_not_scan() {
        assert!(!should_include_request_history(
            &filter(Some(vec![TitleHistoryEventType::Requested])),
            None,
        ));
    }
}
