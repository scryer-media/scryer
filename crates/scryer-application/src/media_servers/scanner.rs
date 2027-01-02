use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use chrono::Utc;
use scryer_domain::{
    DomainEventFilter, DomainEventPayload, DomainEventType, ExternalId, MediaServerConnection,
    MediaServerPlaybackEntityKind, MediaServerPlaybackItem, Title,
};
use tokio::time::Instant;

use super::*;
use crate::{MediaServerCatalogItem, MediaServerCatalogItemKind};

const PLAYBACK_RECONCILIATION_INTERVAL: Duration = Duration::from_hours(24);
const PLAYBACK_EVENT_SUBSCRIBER: &str = "media-server-playback-refresh";
const PLAYBACK_EVENT_BATCH_LIMIT: usize = 100;
/// Titles matched per page of a full scan; the episodes of a page's matched
/// series are read in one batched statement.
const PLAYBACK_MAPPING_TITLE_PAGE: usize = 500;
const PLAYBACK_INCREMENTAL_DELAYS: [Duration; 3] = [
    Duration::from_mins(2),
    Duration::from_mins(5),
    Duration::from_mins(20),
];
/// A library scan broadcasts hundreds of thousands of domain events. Each one
/// used to wake this loop into a `media_server_connections.list` plus an
/// `ImportCompleted` read; the poll is a catch-up drain, so one per burst is
/// worth exactly as much as one per event.
const PLAYBACK_EVENT_POLL_COALESCE_WINDOW: Duration = Duration::from_secs(3);
/// How long to wait before retrying a poll that failed.
const PLAYBACK_EVENT_POLL_RETRY_DELAY: Duration = Duration::from_secs(30);

/// Schedule the next catch-up poll, leaving an already-scheduled one alone so a
/// burst of broadcasts collapses into a single poll.
fn schedule_event_poll(poll_due_at: &mut Option<Instant>, now: Instant) {
    poll_due_at.get_or_insert(now + PLAYBACK_EVENT_POLL_COALESCE_WINDOW);
}

type PlaybackEntityKey = (MediaServerPlaybackEntityKind, String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct PlaybackRefreshKey {
    connection_id: String,
    entity_kind: MediaServerPlaybackEntityKind,
    entity_id: String,
}

#[derive(Clone, Debug)]
struct PendingPlaybackRefresh {
    first_seen_at: Instant,
    attempt: usize,
}

type PlaybackRefreshQueue = HashMap<PlaybackRefreshKey, PendingPlaybackRefresh>;

/// Reconcile all mappings on startup and daily, and poll recent provider items for
/// imports after the provider has had time to notice the new file.
pub async fn start_background_media_server_playback_reconciliation_loop(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
) {
    let repo = app.services.events.domain_events.clone();
    let mut event_rx = app.runtime.events.domain_event_broadcast.subscribe();
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(crate::ServiceKey::MediaServerPlayback);
    let mut full_reconciliation = tokio::time::interval(PLAYBACK_RECONCILIATION_INTERVAL);
    // When the next full reconciliation is due; the first is due at once.
    let mut next_full_reconciliation = Instant::now();
    let mut queue = PlaybackRefreshQueue::new();
    // `Some(deadline)` means a catch-up poll is owed once `deadline` passes;
    // the first one is owed immediately.
    let mut poll_due_at = Some(Instant::now());
    // Highest domain-event sequence the broadcast has announced, used to skip
    // the `ImportCompleted` read outright while no media server is enabled.
    let mut broadcast_high_water: Option<i64> = None;
    let started_at = Utc::now();
    let mut last_event_sequence = match repo.get_subscriber_offset(PLAYBACK_EVENT_SUBSCRIBER).await
    {
        Ok(sequence) => sequence,
        Err(error) => {
            tracing::warn!(error = %error, "failed to load media-server playback event offset; starting at 0");
            0
        }
    };

    loop {
        if poll_due_at.is_some_and(|deadline| deadline <= Instant::now()) {
            match enqueue_import_completed_events(
                &app,
                &mut queue,
                last_event_sequence,
                started_at,
                broadcast_high_water,
            )
            .await
            {
                Ok(sequence) => {
                    last_event_sequence = sequence;
                    poll_due_at = None;
                    services.idle(
                        crate::ServiceKey::MediaServerPlayback,
                        crate::jobs::services::wall_clock_at(next_full_reconciliation),
                    );
                }
                Err(error) => {
                    tracing::warn!(error = %error, "failed to queue imported media for playback refresh");
                    poll_due_at = Some(Instant::now() + PLAYBACK_EVENT_POLL_RETRY_DELAY);
                    services.failing(
                        crate::ServiceKey::MediaServerPlayback,
                        &error.to_string(),
                        poll_due_at.and_then(crate::jobs::services::wall_clock_at),
                    );
                }
            }
        }

        let next_refresh_at = next_incremental_refresh_at(&queue);
        tokio::select! {
            _ = token.cancelled() => return,
            _ = full_reconciliation.tick() => {
                next_full_reconciliation = Instant::now() + PLAYBACK_RECONCILIATION_INTERVAL;
                reconcile_enabled_connections(&app).await;
                services.set_next_wake(
                    crate::ServiceKey::MediaServerPlayback,
                    crate::jobs::services::wall_clock_at(next_full_reconciliation),
                );
            }
            _ = async {
                match next_refresh_at {
                    Some(deadline) => tokio::time::sleep_until(deadline).await,
                    None => std::future::pending::<()>().await,
                }
            } => {
                services.working(crate::ServiceKey::MediaServerPlayback, None);
                process_due_incremental_refreshes(&app, &mut queue).await;
                services.finished(
                    crate::ServiceKey::MediaServerPlayback,
                    crate::jobs::services::wall_clock_at(next_full_reconciliation),
                );
            }
            result = event_rx.recv() => match result {
                Ok(high_water_sequence) => {
                    broadcast_high_water = Some(
                        broadcast_high_water.map_or(high_water_sequence, |seen| seen.max(high_water_sequence)),
                    );
                    if high_water_sequence > last_event_sequence {
                        schedule_event_poll(&mut poll_due_at, Instant::now());
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                    // Expected whenever the event stream outruns this loop (a
                    // library scan does that by design); the poll below picks
                    // the skipped events up from the store.
                    tracing::debug!(skipped, "media-server playback event receiver lagged; replaying persisted imports");
                    schedule_event_poll(&mut poll_due_at, Instant::now());
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
            },
            _ = async {
                match poll_due_at {
                    Some(deadline) => tokio::time::sleep_until(deadline).await,
                    None => std::future::pending::<()>().await,
                }
            } => {},
        }
    }
}

/// Reconcile every enabled media server, as one run. With none enabled there
/// is nothing to do, and no run.
pub(crate) async fn reconcile_enabled_connections(app: &AppUseCase) {
    let services = &app.runtime.jobs.service_tracker;
    let connections = match app
        .services
        .integrations
        .media_server_connections
        .list(None)
        .await
    {
        Ok(connections) => connections,
        Err(error) => {
            tracing::warn!(error = %error, "failed to list media servers for playback reconciliation");
            services.failing(
                crate::ServiceKey::MediaServerPlayback,
                &error.to_string(),
                None,
            );
            return;
        }
    };
    let connections = connections
        .into_iter()
        .filter(|connection| connection.enabled)
        .collect::<Vec<_>>();
    if connections.is_empty() {
        services.idle(crate::ServiceKey::MediaServerPlayback, None);
        return;
    }
    // The reconciliation has no point it can stop at, so the run is not
    // cancellable.
    let mut run = crate::jobs::services::start_service_run(
        app,
        crate::ServiceKey::MediaServerPlayback,
        crate::JobKey::MediaServerPlaybackReconcile,
        crate::JobTriggerSource::ScheduledInterval,
        None,
    )
    .await;
    let total = connections.len();
    let mut failed = 0usize;
    let mut last_error = None;
    for (index, connection) in connections.iter().enumerate() {
        if let Err(error) = app
            .refresh_media_server_playback_mappings_for_connection(connection)
            .await
        {
            tracing::warn!(connection_id = connection.id.as_str(), error = %error, "media server playback reconciliation failed");
            failed += 1;
            last_error = Some(error.to_string());
        }
        if let Some(run) = run.as_mut() {
            run.show_progress(crate::JobRunProgress {
                done: Some(index as i64 + 1),
                total: Some(total as i64),
                unit: Some(crate::JobProgressUnit::Items),
                ..crate::JobRunProgress::default()
            })
            .await;
        }
    }
    let summary_text = format!("reconciled {} of {total} media servers", total - failed);
    let outcome = if failed == total {
        crate::JobRunOutcome::Failed {
            error_text: last_error.clone().unwrap_or(summary_text),
        }
    } else {
        crate::JobRunOutcome::Finished {
            summary_text: Some(summary_text),
            summary_json: None,
            library_scan_progress: None,
            status: Some(if failed > 0 {
                crate::JobRunStatus::Warning
            } else {
                crate::JobRunStatus::Completed
            }),
        }
    };
    crate::jobs::services::finish_service_run(run.take(), outcome).await;
    match last_error {
        Some(error) => services.failing(crate::ServiceKey::MediaServerPlayback, &error, None),
        None => services.finished(crate::ServiceKey::MediaServerPlayback, None),
    }
}

async fn enqueue_import_completed_events(
    app: &AppUseCase,
    queue: &mut PlaybackRefreshQueue,
    mut after_sequence: i64,
    started_at: chrono::DateTime<Utc>,
    broadcast_high_water: Option<i64>,
) -> AppResult<i64> {
    let repo = app.services.events.domain_events.clone();
    let connections = app
        .services
        .integrations
        .media_server_connections
        .list(None)
        .await?
        .into_iter()
        .filter(|connection| connection.enabled)
        .collect::<Vec<_>>();

    // With no media server enabled there is nothing to refresh, so reading the
    // `ImportCompleted` events would only walk them to move the offset along.
    // When the broadcast has told us where the stream ends, move the offset
    // there directly and skip the read: every event at or below that sequence
    // would have been dropped, and an event that arrives after a connection is
    // enabled raises the high water again.
    if connections.is_empty()
        && let Some(high_water) = broadcast_high_water.filter(|value| *value > after_sequence)
    {
        repo.set_subscriber_offset(PLAYBACK_EVENT_SUBSCRIBER, high_water)
            .await?;
        return Ok(high_water);
    }

    loop {
        let events = repo
            .list(&DomainEventFilter {
                event_types: Some(vec![DomainEventType::ImportCompleted]),
                after_sequence: Some(after_sequence),
                limit: PLAYBACK_EVENT_BATCH_LIMIT,
                ..DomainEventFilter::default()
            })
            .await?;
        if events.is_empty() {
            return Ok(after_sequence);
        }
        for event in events {
            if event.occurred_at >= started_at
                && let (Some(title_id), DomainEventPayload::ImportCompleted(data)) =
                    (event.title_id.as_deref(), &event.payload)
            {
                enqueue_imported_entities(
                    queue,
                    &connections,
                    title_id,
                    &data.episode_ids,
                    Instant::now(),
                );
            }
            after_sequence = event.sequence;
            repo.set_subscriber_offset(PLAYBACK_EVENT_SUBSCRIBER, after_sequence)
                .await?;
        }
    }
}

fn enqueue_imported_entities(
    queue: &mut PlaybackRefreshQueue,
    connections: &[MediaServerConnection],
    title_id: &str,
    episode_ids: &[String],
    now: Instant,
) {
    let title_id = title_id.trim();
    if title_id.is_empty() {
        return;
    }
    for connection in connections {
        enqueue_playback_refresh(
            queue,
            PlaybackRefreshKey {
                connection_id: connection.id.clone(),
                entity_kind: MediaServerPlaybackEntityKind::Title,
                entity_id: title_id.to_string(),
            },
            now,
        );
        for episode_id in episode_ids {
            let episode_id = episode_id.trim();
            if episode_id.is_empty() {
                continue;
            }
            enqueue_playback_refresh(
                queue,
                PlaybackRefreshKey {
                    connection_id: connection.id.clone(),
                    entity_kind: MediaServerPlaybackEntityKind::Episode,
                    entity_id: episode_id.to_string(),
                },
                now,
            );
        }
    }
}

fn enqueue_playback_refresh(
    queue: &mut PlaybackRefreshQueue,
    key: PlaybackRefreshKey,
    now: Instant,
) {
    queue.entry(key).or_insert(PendingPlaybackRefresh {
        first_seen_at: now,
        attempt: 0,
    });
}

fn next_incremental_refresh_at(queue: &PlaybackRefreshQueue) -> Option<Instant> {
    queue
        .values()
        .filter_map(|pending| {
            PLAYBACK_INCREMENTAL_DELAYS
                .get(pending.attempt)
                .map(|delay| pending.first_seen_at + *delay)
        })
        .min()
}

fn due_incremental_refreshes(
    queue: &PlaybackRefreshQueue,
    now: Instant,
) -> HashMap<String, Vec<PlaybackEntityKey>> {
    let mut due = HashMap::<String, Vec<PlaybackEntityKey>>::new();
    for (key, pending) in queue {
        let Some(delay) = PLAYBACK_INCREMENTAL_DELAYS.get(pending.attempt) else {
            continue;
        };
        if now >= pending.first_seen_at + *delay {
            due.entry(key.connection_id.clone())
                .or_default()
                .push((key.entity_kind, key.entity_id.clone()));
        }
    }
    due
}

async fn process_due_incremental_refreshes(app: &AppUseCase, queue: &mut PlaybackRefreshQueue) {
    let due = due_incremental_refreshes(queue, Instant::now());
    if due.is_empty() {
        return;
    }
    let connections = match app
        .services
        .integrations
        .media_server_connections
        .list(None)
        .await
    {
        Ok(connections) => connections
            .into_iter()
            .map(|connection| (connection.id.clone(), connection))
            .collect::<HashMap<_, _>>(),
        Err(error) => {
            tracing::warn!(error = %error, "failed to list media servers for incremental playback refresh");
            advance_incremental_refreshes(queue, &due, &HashSet::new());
            return;
        }
    };

    for (connection_id, entities) in due {
        let Some(connection) = connections
            .get(&connection_id)
            .filter(|connection| connection.enabled)
        else {
            remove_incremental_refreshes(queue, &connection_id, &entities);
            continue;
        };
        let refreshed = match app
            .refresh_media_server_playback_mappings_incremental_for_connection(
                connection, &entities,
            )
            .await
        {
            Ok(refreshed) => refreshed,
            Err(error) => {
                tracing::warn!(connection_id, error = %error, "incremental media-server playback refresh failed");
                HashSet::new()
            }
        };
        advance_incremental_refreshes(
            queue,
            &HashMap::from([(connection_id, entities)]),
            &refreshed,
        );
    }
}

fn advance_incremental_refreshes(
    queue: &mut PlaybackRefreshQueue,
    due: &HashMap<String, Vec<PlaybackEntityKey>>,
    refreshed: &HashSet<PlaybackEntityKey>,
) {
    for (connection_id, entities) in due {
        for (entity_kind, entity_id) in entities {
            let key = PlaybackRefreshKey {
                connection_id: connection_id.clone(),
                entity_kind: *entity_kind,
                entity_id: entity_id.clone(),
            };
            if refreshed.contains(&(*entity_kind, entity_id.clone())) {
                queue.remove(&key);
                continue;
            }
            let remove = queue.get_mut(&key).is_some_and(|pending| {
                pending.attempt += 1;
                pending.attempt >= PLAYBACK_INCREMENTAL_DELAYS.len()
            });
            if remove {
                queue.remove(&key);
            }
        }
    }
}

fn remove_incremental_refreshes(
    queue: &mut PlaybackRefreshQueue,
    connection_id: &str,
    entities: &[PlaybackEntityKey],
) {
    for (entity_kind, entity_id) in entities {
        queue.remove(&PlaybackRefreshKey {
            connection_id: connection_id.to_string(),
            entity_kind: *entity_kind,
            entity_id: entity_id.clone(),
        });
    }
}

impl AppUseCase {
    /// Full reconciliation for one connection. A successful run atomically removes stale mappings.
    pub async fn refresh_media_server_playback_mappings(
        &self,
        actor: &User,
        connection_id: &str,
    ) -> AppResult<usize> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let connection = self
            .services
            .integrations
            .media_server_connections
            .get_by_id(connection_id.trim())
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::MediaServerReason::ConnectionNotFound,
                    format!("media server connection {connection_id}"),
                )
            })?;
        self.refresh_media_server_playback_mappings_for_connection(&connection)
            .await
    }

    pub(crate) async fn refresh_media_server_playback_mappings_for_connection(
        &self,
        connection: &MediaServerConnection,
    ) -> AppResult<usize> {
        let catalog = self
            .services
            .integrations
            .external_identity_verifier
            .scan_media_server_catalog(connection)
            .await?;
        let catalog = CatalogIndex::build(catalog).await?;
        let (mappings, edition_items) = self
            .playback_mappings_for_catalog(connection, &catalog)
            .await?;
        let count = mappings.len();
        let overlay_titles = self
            .titles_with_new_episode_items(&connection.id, &mappings)
            .await;
        self.services
            .integrations
            .media_server_connections
            .replace_playback_items_for_connection(&connection.id, mappings)
            .await?;
        self.services
            .integrations
            .media_server_edition_items
            .replace(&connection.id, edition_items);
        self.request_episode_item_pushes(&overlay_titles);
        Ok(count)
    }

    pub(crate) async fn refresh_media_server_playback_mappings_incremental_for_connection(
        &self,
        connection: &MediaServerConnection,
        entities: &[PlaybackEntityKey],
    ) -> AppResult<HashSet<PlaybackEntityKey>> {
        let catalog = self
            .services
            .integrations
            .external_identity_verifier
            .scan_media_server_catalog_incremental(connection)
            .await?;
        if catalog.is_empty() {
            return Ok(HashSet::new());
        }
        let catalog = CatalogIndex::build(catalog).await?;
        let (mappings, edition_items) = self
            .playback_mappings_for_catalog_entities(connection, &catalog, entities)
            .await?;
        // Listed before the write, so a movie found to have several items is
        // never read as the one item an earlier scan stored for it.
        self.services
            .integrations
            .media_server_edition_items
            .add(&connection.id, edition_items);
        let refreshed = mappings
            .iter()
            .map(|item| (item.entity_kind, item.entity_id.clone()))
            .collect::<HashSet<_>>();
        let overlay_titles = self
            .titles_with_new_episode_items(&connection.id, &mappings)
            .await;
        self.services
            .integrations
            .media_server_connections
            .upsert_playback_items_for_connection(&connection.id, mappings)
            .await?;
        self.request_episode_item_pushes(&overlay_titles);
        Ok(refreshed)
    }

    /// The titles whose episode images a push is due for once `mappings`
    /// are stored: an episode item new on the connection, or naming another
    /// server item than before, whose episode has a ready master, overlay
    /// drawn or not, in a library with episode overlays on. Read before the
    /// mappings are written, in two batched reads at most: the masters of
    /// the mapped episodes, then the stored items of those with one. Nothing
    /// is read while no library keeps episode masters. A failed read asks
    /// for nothing; the next library-wide pass pushes them.
    async fn titles_with_new_episode_items(
        &self,
        connection_id: &str,
        mappings: &[MediaServerPlaybackItem],
    ) -> Vec<String> {
        let Some(overlays) = self.poster_overlays() else {
            return Vec::new();
        };
        let mapped = mappings
            .iter()
            .filter(|item| item.entity_kind == MediaServerPlaybackEntityKind::Episode)
            .map(|item| (item.entity_id.as_str(), item.provider_item_id.as_str()))
            .collect::<HashMap<_, _>>();
        if mapped.is_empty() {
            return Vec::new();
        }
        let episode_ids = mapped.keys().map(|id| id.to_string()).collect::<Vec<_>>();
        let with_masters = match overlays.episodes_with_masters(&episode_ids).await {
            Ok(with_masters) => with_masters,
            Err(error) => {
                tracing::warn!(connection_id, %error, "could not read the episode masters of mapped items");
                return Vec::new();
            }
        };
        if with_masters.is_empty() {
            return Vec::new();
        }
        let entities = with_masters
            .iter()
            .map(|(episode_id, _)| (MediaServerPlaybackEntityKind::Episode, episode_id.clone()))
            .collect::<Vec<_>>();
        let stored = match self
            .services
            .integrations
            .media_server_connections
            .list_playback_items_for_entities_on_connection(Some(connection_id), &entities)
            .await
        {
            Ok(stored) => stored
                .into_iter()
                .filter(|item| item.entity_kind == MediaServerPlaybackEntityKind::Episode)
                .map(|item| (item.entity_id, item.provider_item_id))
                .collect::<HashMap<_, _>>(),
            Err(error) => {
                tracing::warn!(connection_id, %error, "could not read the stored episode items");
                return Vec::new();
            }
        };
        with_masters
            .into_iter()
            .filter(|(episode_id, _)| {
                stored.get(episode_id).map(String::as_str)
                    != mapped.get(episode_id.as_str()).copied()
            })
            .map(|(_, title_id)| title_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// One overlay pass over `title_ids`, whose episode items a scan just
    /// mapped; nothing when there are none.
    fn request_episode_item_pushes(&self, title_ids: &[String]) {
        if let Some(overlays) = self.poster_overlays() {
            overlays.request_pass_for_titles(title_ids);
        }
    }

    /// The mappings of a full catalog and, by title id, the item to open for
    /// each movie the catalog holds as several items.
    async fn playback_mappings_for_catalog(
        &self,
        connection: &MediaServerConnection,
        catalog: &CatalogIndex,
    ) -> AppResult<(Vec<MediaServerPlaybackItem>, HashMap<String, String>)> {
        // Playback mapping matches a title to a provider item by name, year and
        // facet, so this all-title read skips the canonical-tag hydration.
        let titles = self
            .services
            .catalog
            .titles
            .list_with_projection(
                None,
                None,
                None,
                crate::TitleListProjection::without_canonical_tags(),
            )
            .await?;
        let now = Utc::now();
        let mut mappings = Vec::new();
        let mut edition_items = HashMap::new();

        // Titles are matched a page at a time, and the episodes of a page's
        // matched series are read in one batched statement.
        for page in titles.chunks(PLAYBACK_MAPPING_TITLE_PAGE) {
            let matched = page
                .iter()
                .map(|title| {
                    let kind = catalog_kind_for_title(title);
                    (title, kind, catalog.title_match(title, kind))
                })
                .collect::<Vec<_>>();
            let series_ids = matched
                .iter()
                .filter(|(_, kind, item)| {
                    *kind == MediaServerCatalogItemKind::Series && item.is_some()
                })
                .map(|(title, _, _)| title.id.clone())
                .collect::<Vec<_>>();
            let editions = matched
                .iter()
                .filter(|(_, kind, item)| {
                    *kind == MediaServerCatalogItemKind::Movie && item.is_none()
                })
                .map(|(title, _, _)| (title.id.as_str(), catalog.movie_editions(title)))
                .filter(|(_, items)| !items.is_empty())
                .collect::<Vec<_>>();
            edition_items.extend(self.edition_items_to_open(editions).await?);
            let mut episodes_by_title = HashMap::<String, Vec<scryer_domain::Episode>>::new();
            if !series_ids.is_empty() {
                for episode in self
                    .services
                    .catalog
                    .shows
                    .list_episodes_for_titles(&series_ids)
                    .await?
                {
                    episodes_by_title
                        .entry(episode.title_id.clone())
                        .or_default()
                        .push(episode);
                }
            }

            for (title, kind, matched_item) in matched {
                if let Some(item) = matched_item {
                    mappings.push(playback_item(
                        connection,
                        MediaServerPlaybackEntityKind::Title,
                        title.id.clone(),
                        item.provider_item_id.clone(),
                        now,
                    ));
                }
                if kind != MediaServerCatalogItemKind::Series {
                    continue;
                }
                let Some(series_provider_item_id) =
                    matched_item.map(|item| item.provider_item_id.as_str())
                else {
                    continue;
                };
                let mut seasons = SeasonItems::default();
                for episode in episodes_by_title.remove(&title.id).unwrap_or_default() {
                    let Some(provider_episode) =
                        catalog.episode_match(&episode, series_provider_item_id)
                    else {
                        continue;
                    };
                    seasons.record(&episode, provider_episode);
                    mappings.push(playback_item(
                        connection,
                        MediaServerPlaybackEntityKind::Episode,
                        episode.id,
                        provider_episode.provider_item_id.clone(),
                        now,
                    ));
                }
                seasons.push_into(&mut mappings, connection, now);
            }
        }
        Ok((mappings, edition_items))
    }

    /// The item that plays each title's primary file, the main quality
    /// profile's before an added one's; the first item the server listed when
    /// none names it. One read for all `editions`.
    async fn edition_items_to_open(
        &self,
        editions: Vec<(&str, Vec<&MediaServerCatalogItem>)>,
    ) -> AppResult<Vec<(String, String)>> {
        if editions.is_empty() {
            return Ok(Vec::new());
        }
        let title_ids = editions
            .iter()
            .map(|(title_id, _)| title_id.to_string())
            .collect::<Vec<_>>();
        let mut primary_files = HashMap::<String, Vec<(bool, String)>>::new();
        for file in self
            .services
            .library
            .media_files
            .list_media_file_summaries_for_titles(&title_ids)
            .await?
        {
            let name = Path::new(&file.file_path).file_name();
            if let Some(name) = name.and_then(|name| name.to_str())
                && file.role.is_primary()
            {
                primary_files
                    .entry(file.title_id)
                    .or_default()
                    .push((!file.profile_slot.is_main(), name.to_string()));
            }
        }
        Ok(editions
            .into_iter()
            .filter_map(|(title_id, items)| {
                let mut files = primary_files.remove(title_id).unwrap_or_default();
                files.sort_by_key(|(added, _)| *added);
                let item = files
                    .iter()
                    .find_map(|(_, name)| items.iter().find(|item| item.file_names.contains(name)))
                    .or_else(|| items.first())?;
                Some((title_id.to_string(), item.provider_item_id.clone()))
            })
            .collect())
    }

    /// The file names Scryer holds for each of `title_ids`; a file whose path
    /// ends in no name counts under an empty one. One read for all of them.
    async fn file_names_by_title(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, BTreeSet<String>>> {
        let mut names = HashMap::<String, BTreeSet<String>>::new();
        if title_ids.is_empty() {
            return Ok(names);
        }
        for file in self
            .services
            .library
            .media_files
            .list_media_file_summaries_for_titles(title_ids)
            .await?
        {
            let name = Path::new(&file.file_path)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            names
                .entry(file.title_id)
                .or_default()
                .insert(name.to_string());
        }
        Ok(names)
    }

    /// The mappings of a catalog of recent items and, by title id, the item to
    /// open for each movie it shows to have several items.
    ///
    /// Recent items are not all of a movie's items: a new edition is there
    /// alone while the older one is not. So one matching item stands for a
    /// whole movie only when nothing says there are others: the last full scan
    /// did not list several, and Scryer holds one file of the movie, or the
    /// item names all of them, or it is the item already stored on a server
    /// that names no files. Any other movie waits for the next full scan, and
    /// one whose stored item is a different one has several.
    async fn playback_mappings_for_catalog_entities(
        &self,
        connection: &MediaServerConnection,
        catalog: &CatalogIndex,
        entities: &[PlaybackEntityKey],
    ) -> AppResult<(Vec<MediaServerPlaybackItem>, HashMap<String, String>)> {
        let requested_titles = entities
            .iter()
            .filter(|(kind, _)| *kind == MediaServerPlaybackEntityKind::Title)
            .map(|(_, id)| id.clone())
            .collect::<HashSet<_>>();
        let requested_episode_ids = entities
            .iter()
            .filter(|(kind, _)| *kind == MediaServerPlaybackEntityKind::Episode)
            .map(|(_, id)| id.clone())
            .collect::<HashSet<_>>();
        let episodes = self
            .services
            .catalog
            .shows
            .get_episodes_by_ids(&requested_episode_ids.iter().cloned().collect::<Vec<_>>())
            .await?;
        let mut episode_by_title = HashMap::<String, Vec<scryer_domain::Episode>>::new();
        for episode in episodes {
            episode_by_title
                .entry(episode.title_id.clone())
                .or_default()
                .push(episode);
        }
        let title_ids = requested_titles
            .iter()
            .cloned()
            .chain(episode_by_title.keys().cloned())
            .collect::<HashSet<_>>();
        let mut mappings = Vec::new();
        let now = Utc::now();

        // One read for the titles, and one for the stored items of the series
        // the catalog no longer matches by itself and of the movies whose one
        // recent item may not be all of them.
        let titles = self
            .services
            .catalog
            .titles
            .get_by_ids(&title_ids.iter().cloned().collect::<Vec<_>>())
            .await?
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect::<HashMap<_, _>>();
        let matched = title_ids
            .iter()
            .filter_map(|title_id| titles.get(title_id))
            .map(|title| {
                let kind = catalog_kind_for_title(title);
                (title, kind, catalog.title_match(title, kind))
            })
            .collect::<Vec<_>>();
        let requested_movies = || {
            matched.iter().filter(|(title, kind, _)| {
                *kind == MediaServerCatalogItemKind::Movie && requested_titles.contains(&title.id)
            })
        };
        let editions = requested_movies()
            .filter(|(_, _, item)| item.is_none())
            .map(|(title, _, _)| (title.id.as_str(), catalog.movie_editions(title)))
            .filter(|(_, items)| !items.is_empty())
            .collect::<Vec<_>>();
        let mut edition_items = self
            .edition_items_to_open(editions)
            .await?
            .into_iter()
            .collect::<HashMap<_, _>>();

        let listed_editions = &self.services.integrations.media_server_edition_items;
        let lone_items = requested_movies()
            .filter_map(|(title, _, item)| Some((title.id.as_str(), (*item)?)))
            .filter(|(title_id, _)| !listed_editions.lists(&connection.id, title_id))
            .collect::<HashMap<_, _>>();
        let file_names = self
            .file_names_by_title(
                &lone_items
                    .keys()
                    .map(|title_id| title_id.to_string())
                    .collect::<Vec<_>>(),
            )
            .await?;
        let (whole_movies, unsure_movies): (HashMap<_, _>, HashMap<_, _>) =
            lone_items.into_iter().partition(|(title_id, item)| {
                file_names.get(*title_id).is_none_or(|names| {
                    names.len() <= 1 || names.iter().all(|name| item.file_names.contains(name))
                })
            });

        let stored_items_wanted = matched
            .iter()
            .filter(|(title, kind, item)| {
                (*kind == MediaServerCatalogItemKind::Series && item.is_none())
                    || unsure_movies.contains_key(title.id.as_str())
            })
            .map(|(title, _, _)| (MediaServerPlaybackEntityKind::Title, title.id.clone()))
            .collect::<Vec<_>>();
        let stored_title_items = if stored_items_wanted.is_empty() {
            HashMap::new()
        } else {
            self.services
                .integrations
                .media_server_connections
                .list_playback_items_for_entities_on_connection(
                    Some(&connection.id),
                    &stored_items_wanted,
                )
                .await?
                .into_iter()
                .filter(|item| {
                    item.connection_id == connection.id
                        && item.entity_kind == MediaServerPlaybackEntityKind::Title
                })
                .map(|item| (item.entity_id, item.provider_item_id))
                .collect::<HashMap<_, _>>()
        };

        // The same item again is the whole movie as far as a server that names
        // no files can say; another item is a second one.
        let mut unchanged_movies = HashSet::new();
        for (title_id, item) in unsure_movies {
            match stored_title_items.get(title_id) {
                Some(stored) if *stored != item.provider_item_id => {
                    edition_items.insert(title_id.to_string(), item.provider_item_id.clone());
                }
                Some(_) if item.file_names.is_empty() => {
                    unchanged_movies.insert(title_id);
                }
                _ => {}
            }
        }

        for (title, kind, matched_title) in matched.iter().copied() {
            if requested_titles.contains(&title.id)
                && let Some(item) = matched_title
                && (kind != MediaServerCatalogItemKind::Movie
                    || whole_movies.contains_key(title.id.as_str())
                    || unchanged_movies.contains(title.id.as_str()))
            {
                mappings.push(playback_item(
                    connection,
                    MediaServerPlaybackEntityKind::Title,
                    title.id.clone(),
                    item.provider_item_id.clone(),
                    now,
                ));
            }
            if kind != MediaServerCatalogItemKind::Series {
                continue;
            }
            let series_provider_item_id = match matched_title {
                Some(item) => Some(item.provider_item_id.clone()),
                None => stored_title_items.get(&title.id).cloned(),
            };
            let Some(series_provider_item_id) = series_provider_item_id else {
                continue;
            };
            let mut seasons = SeasonItems::default();
            for episode in episode_by_title.remove(&title.id).unwrap_or_default() {
                let Some(provider_episode) =
                    catalog.episode_match(&episode, &series_provider_item_id)
                else {
                    continue;
                };
                seasons.record(&episode, provider_episode);
                mappings.push(playback_item(
                    connection,
                    MediaServerPlaybackEntityKind::Episode,
                    episode.id,
                    provider_episode.provider_item_id.clone(),
                    now,
                ));
            }
            seasons.push_into(&mut mappings, connection, now);
        }
        Ok((mappings, edition_items))
    }
}

/// The provider season items named by one title's matched episodes, keyed by
/// the episodes' season collection id.
#[derive(Default)]
struct SeasonItems(BTreeMap<String, BTreeSet<String>>);

impl SeasonItems {
    fn record(
        &mut self,
        episode: &scryer_domain::Episode,
        provider_episode: &MediaServerCatalogItem,
    ) {
        let (Some(collection_id), Some(season_item_id)) = (
            episode
                .collection_id
                .as_deref()
                .filter(|id| !id.trim().is_empty()),
            provider_episode.season_provider_item_id.as_deref(),
        ) else {
            return;
        };
        self.0
            .entry(collection_id.to_string())
            .or_default()
            .insert(season_item_id.to_string());
    }

    /// A season gets a row only when its matched episodes name exactly one
    /// provider season; episodes split across provider seasons give none.
    fn push_into(
        self,
        mappings: &mut Vec<MediaServerPlaybackItem>,
        connection: &MediaServerConnection,
        now: chrono::DateTime<Utc>,
    ) {
        for (collection_id, season_item_ids) in self.0 {
            if season_item_ids.len() != 1 {
                continue;
            }
            let Some(season_item_id) = season_item_ids.into_iter().next() else {
                continue;
            };
            mappings.push(playback_item(
                connection,
                MediaServerPlaybackEntityKind::Season,
                collection_id,
                season_item_id,
                now,
            ));
        }
    }
}

fn playback_item(
    connection: &MediaServerConnection,
    entity_kind: MediaServerPlaybackEntityKind,
    entity_id: String,
    provider_item_id: String,
    last_seen_at: chrono::DateTime<Utc>,
) -> MediaServerPlaybackItem {
    MediaServerPlaybackItem {
        connection_id: connection.id.clone(),
        entity_kind,
        entity_id,
        provider_item_id,
        last_seen_at,
    }
}

fn catalog_kind_for_title(title: &Title) -> MediaServerCatalogItemKind {
    match crate::facet_definition(&title.facet).metadata_entity {
        crate::MetadataEntity::Movie => MediaServerCatalogItemKind::Movie,
        crate::MetadataEntity::Series => MediaServerCatalogItemKind::Series,
    }
}

/// Catalog items above this count are indexed on a blocking thread.
const CATALOG_INDEX_BLOCKING_ITEMS: usize = 2_000;

/// One scan's catalog, indexed once so each title and episode is matched by
/// map lookups instead of a walk over the whole catalog. It lives for one
/// scan only.
struct CatalogIndex {
    items: Vec<MediaServerCatalogItem>,
    /// Catalog positions, in catalog order, of the items of a kind that carry
    /// a normalised `(source, value)` external id.
    by_external_id: HashMap<(MediaServerCatalogItemKind, String, String), Vec<usize>>,
    /// Episode items by their series provider item id.
    episodes_by_series: HashMap<String, SeriesEpisodes>,
    #[cfg(test)]
    examined: std::sync::atomic::AtomicUsize,
}

#[derive(Default)]
struct SeriesEpisodes {
    /// Single episodes by `(season, episode)`, in catalog order.
    single: HashMap<(i32, i32), Vec<usize>>,
    /// Multi-episode items by season, in catalog order.
    ranges: HashMap<i32, Vec<usize>>,
}

impl CatalogIndex {
    /// Indexes `catalog`, off the async runtime when it is large.
    async fn build(catalog: Vec<MediaServerCatalogItem>) -> AppResult<Self> {
        if catalog.len() < CATALOG_INDEX_BLOCKING_ITEMS {
            return Ok(Self::new(catalog));
        }
        tokio::task::spawn_blocking(move || Self::new(catalog))
            .await
            .map_err(|error| {
                AppError::Repository(format!("media server catalog index task failed: {error}"))
            })
    }

    fn new(items: Vec<MediaServerCatalogItem>) -> Self {
        let mut by_external_id =
            HashMap::<(MediaServerCatalogItemKind, String, String), Vec<usize>>::new();
        let mut episodes_by_series = HashMap::<String, SeriesEpisodes>::new();
        for (position, item) in items.iter().enumerate() {
            let keys = item
                .external_ids
                .iter()
                .map(|id| (normalize_source(&id.source), normalize_value(&id.value)))
                .filter(|(_, value)| !value.is_empty())
                .collect::<HashSet<_>>();
            for (source, value) in keys {
                by_external_id
                    .entry((item.kind, source, value))
                    .or_default()
                    .push(position);
            }
            if item.kind != MediaServerCatalogItemKind::Episode {
                continue;
            }
            let (Some(series_id), Some(season), Some(first)) = (
                item.series_provider_item_id.as_deref(),
                item.season_number,
                item.episode_number,
            ) else {
                continue;
            };
            let last = item.episode_number_end.unwrap_or(first);
            if last < first {
                continue;
            }
            let series = episodes_by_series.entry(series_id.to_string()).or_default();
            if last == first {
                series
                    .single
                    .entry((season, first))
                    .or_default()
                    .push(position);
            } else {
                series.ranges.entry(season).or_default().push(position);
            }
        }
        Self {
            items,
            by_external_id,
            episodes_by_series,
            #[cfg(test)]
            examined: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    fn title_match(
        &self,
        title: &Title,
        kind: MediaServerCatalogItemKind,
    ) -> Option<&MediaServerCatalogItem> {
        self.title_match_position(&title_external_ids(title), kind)
            .map(|position| &self.items[position])
    }

    /// TMDB ids decide alone when any item carries one of them; otherwise
    /// every id counts. Either way the match must name one provider item.
    fn title_match_position(
        &self,
        ids: &[ExternalId],
        kind: MediaServerCatalogItemKind,
    ) -> Option<usize> {
        self.unique_position(self.title_match_positions(ids, kind))
    }

    /// Every item the ids match, in catalog order.
    fn title_match_positions(
        &self,
        ids: &[ExternalId],
        kind: MediaServerCatalogItemKind,
    ) -> Vec<usize> {
        let expected = ids
            .iter()
            .map(|id| (normalize_source(&id.source), normalize_value(&id.value)))
            .filter(|(_, value)| !value.is_empty())
            .collect::<HashSet<_>>();
        let positions_for = |tmdb_only: bool| {
            let mut positions = Vec::new();
            for (source, value) in &expected {
                if tmdb_only && source != "tmdb" {
                    continue;
                }
                if let Some(found) = self
                    .by_external_id
                    .get(&(kind, source.clone(), value.clone()))
                {
                    positions.extend_from_slice(found);
                }
            }
            positions.sort_unstable();
            positions.dedup();
            positions
        };
        let tmdb = positions_for(true);
        if !tmdb.is_empty() {
            return tmdb;
        }
        positions_for(false)
    }

    /// The items of a movie the server holds as several, in catalog order:
    /// all of them carry one id of the title. Empty when the matched items
    /// have no id in common, which could be different movies.
    fn movie_editions(&self, title: &Title) -> Vec<&MediaServerCatalogItem> {
        let positions = self.title_match_positions(
            &title_external_ids(title),
            MediaServerCatalogItemKind::Movie,
        );
        let share_an_id = title_external_ids(title).iter().any(|id| {
            self.by_external_id
                .get(&(
                    MediaServerCatalogItemKind::Movie,
                    normalize_source(&id.source),
                    normalize_value(&id.value),
                ))
                .is_some_and(|found| *found == positions)
        });
        if !share_an_id {
            return Vec::new();
        }
        positions
            .into_iter()
            .map(|position| &self.items[position])
            .collect()
    }

    fn episode_match(
        &self,
        episode: &scryer_domain::Episode,
        series_id: &str,
    ) -> Option<&MediaServerCatalogItem> {
        let (season, number) = episode_season_and_number(episode)?;
        self.episode_number_match_position(season, number, series_id)
            .map(|position| &self.items[position])
    }

    fn episode_number_match_position(
        &self,
        season: i32,
        number: i32,
        series_id: &str,
    ) -> Option<usize> {
        let series = self.episodes_by_series.get(series_id)?;
        let mut positions = series
            .single
            .get(&(season, number))
            .cloned()
            .unwrap_or_default();
        for &position in series.ranges.get(&season).into_iter().flatten() {
            self.note_examined(1);
            let item = &self.items[position];
            if item.episode_number.is_some_and(|first| {
                (first..=item.episode_number_end.unwrap_or(first)).contains(&number)
            }) {
                positions.push(position);
            }
        }
        positions.sort_unstable();
        self.unique_position(positions)
    }

    /// The first of `positions` when they all name one provider item.
    fn unique_position(&self, positions: Vec<usize>) -> Option<usize> {
        self.note_examined(positions.len());
        let first = *positions.first()?;
        let provider_item_id = self.items[first].provider_item_id.as_str();
        positions
            .iter()
            .all(|&position| self.items[position].provider_item_id == provider_item_id)
            .then_some(first)
    }

    #[cfg(test)]
    fn note_examined(&self, count: usize) {
        self.examined
            .fetch_add(count, std::sync::atomic::Ordering::Relaxed);
    }

    #[cfg(not(test))]
    fn note_examined(&self, _count: usize) {}
}

/// The ids a title is matched by: its external ids and its IMDb id.
fn title_external_ids(title: &Title) -> Vec<ExternalId> {
    let mut ids = title.external_ids.clone();
    if let Some(imdb_id) = title
        .imdb_id
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        ids.push(ExternalId::new("imdb", imdb_id));
    }
    ids
}

fn episode_season_and_number(episode: &scryer_domain::Episode) -> Option<(i32, i32)> {
    let season = episode
        .season_number
        .as_deref()?
        .trim()
        .parse::<i32>()
        .ok()?;
    let number = episode
        .episode_number
        .as_deref()?
        .trim()
        .parse::<i32>()
        .ok()?;
    Some((season, number))
}

fn normalize_source(source: &str) -> String {
    match source.trim().to_ascii_lowercase().as_str() {
        "themoviedb" | "tmdb" => "tmdb".into(),
        "thetvdb" | "tvdb" => "tvdb".into(),
        "imdb" => "imdb".into(),
        other => other.into(),
    }
}

fn normalize_value(value: &str) -> String {
    let value = value.trim();
    value
        .strip_prefix("tmdb://")
        .or_else(|| value.strip_prefix("tvdb://"))
        .or_else(|| value.strip_prefix("imdb://"))
        .unwrap_or(value)
        .trim()
        .to_ascii_lowercase()
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use scryer_domain::MediaFacet;

    fn catalog_item(
        kind: MediaServerCatalogItemKind,
        provider_item_id: &str,
        external_ids: &[(&str, &str)],
    ) -> MediaServerCatalogItem {
        MediaServerCatalogItem {
            kind,
            provider_item_id: provider_item_id.into(),
            external_ids: external_ids
                .iter()
                .map(|(source, value)| ExternalId::new(*source, *value))
                .collect(),
            series_provider_item_id: None,
            season_provider_item_id: None,
            season_number: None,
            episode_number: None,
            episode_number_end: None,
            file_names: Vec::new(),
        }
    }

    #[test]
    fn a_title_is_looked_up_as_the_kind_its_facet_is_filed_under() {
        assert_eq!(
            [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime].map(|facet| {
                let title =
                    crate::lib_tests::make_due_hydration_title("title-fixture", facet, 9090);
                catalog_kind_for_title(&title)
            }),
            [
                MediaServerCatalogItemKind::Movie,
                MediaServerCatalogItemKind::Series,
                MediaServerCatalogItemKind::Series,
            ]
        );
    }

    #[test]
    fn a_burst_of_wakeups_schedules_a_single_coalesced_poll() {
        let now = Instant::now();
        let mut poll_due_at = None;

        schedule_event_poll(&mut poll_due_at, now);
        let first_deadline = poll_due_at;
        assert_eq!(
            first_deadline,
            Some(now + PLAYBACK_EVENT_POLL_COALESCE_WINDOW)
        );

        for offset in 1..1_000 {
            schedule_event_poll(&mut poll_due_at, now + Duration::from_millis(offset));
        }

        assert_eq!(poll_due_at, first_deadline);
    }

    #[test]
    fn a_wakeup_after_a_completed_poll_schedules_the_next_one() {
        let now = Instant::now();
        let mut poll_due_at = None;
        schedule_event_poll(&mut poll_due_at, now);

        // The loop clears the deadline once the poll has drained the stream.
        poll_due_at = None;

        let later = now + Duration::from_mins(1);
        schedule_event_poll(&mut poll_due_at, later);
        assert_eq!(
            poll_due_at,
            Some(later + PLAYBACK_EVENT_POLL_COALESCE_WINDOW)
        );
    }

    #[test]
    fn duplicate_imports_preserve_the_first_refresh_deadline() {
        let mut queue = PlaybackRefreshQueue::new();
        let first_seen_at = Instant::now();
        let key = PlaybackRefreshKey {
            connection_id: "connection-1".into(),
            entity_kind: MediaServerPlaybackEntityKind::Title,
            entity_id: "title-1".into(),
        };
        enqueue_playback_refresh(&mut queue, key.clone(), first_seen_at);
        enqueue_playback_refresh(&mut queue, key, first_seen_at + Duration::from_secs(30));

        assert_eq!(
            next_incremental_refresh_at(&queue),
            Some(first_seen_at + PLAYBACK_INCREMENTAL_DELAYS[0])
        );
    }

    #[test]
    fn queue_advances_missing_items_through_each_delayed_attempt() {
        let mut queue = PlaybackRefreshQueue::new();
        let first_seen_at = Instant::now();
        let key = PlaybackRefreshKey {
            connection_id: "connection-1".into(),
            entity_kind: MediaServerPlaybackEntityKind::Episode,
            entity_id: "episode-1".into(),
        };
        enqueue_playback_refresh(&mut queue, key, first_seen_at);
        let due = due_incremental_refreshes(&queue, first_seen_at + PLAYBACK_INCREMENTAL_DELAYS[0]);
        advance_incremental_refreshes(&mut queue, &due, &HashSet::new());
        assert_eq!(
            next_incremental_refresh_at(&queue),
            Some(first_seen_at + PLAYBACK_INCREMENTAL_DELAYS[1])
        );
        let due = due_incremental_refreshes(&queue, first_seen_at + PLAYBACK_INCREMENTAL_DELAYS[1]);
        advance_incremental_refreshes(&mut queue, &due, &HashSet::new());
        let due = due_incremental_refreshes(&queue, first_seen_at + PLAYBACK_INCREMENTAL_DELAYS[2]);
        advance_incremental_refreshes(&mut queue, &due, &HashSet::new());
        assert!(queue.is_empty());
    }

    #[test]
    fn exact_tmdb_matches_are_preferred_over_compatible_ids() {
        let expected = vec![
            ExternalId::new("tmdb", "tmdb://123"),
            ExternalId::new("tvdb", "456"),
        ];
        let index = CatalogIndex::new(vec![
            catalog_item(
                MediaServerCatalogItemKind::Series,
                "provider-tmdb",
                &[("themoviedb", "123")],
            ),
            catalog_item(
                MediaServerCatalogItemKind::Series,
                "provider-tvdb",
                &[("thetvdb", "456")],
            ),
        ]);

        assert_eq!(
            index.title_match_position(&expected, MediaServerCatalogItemKind::Series),
            Some(0)
        );
    }

    #[test]
    fn ambiguous_exact_matches_are_skipped() {
        let expected = vec![ExternalId::new("tmdb", "123")];
        let index = CatalogIndex::new(vec![
            catalog_item(
                MediaServerCatalogItemKind::Movie,
                "provider-one",
                &[("tmdb", "123")],
            ),
            catalog_item(
                MediaServerCatalogItemKind::Movie,
                "provider-two",
                &[("tmdb", "123")],
            ),
        ]);

        assert!(
            index
                .title_match_position(&expected, MediaServerCatalogItemKind::Movie)
                .is_none()
        );
    }

    #[test]
    fn combined_episode_ranges_map_each_included_episode() {
        let mut combined =
            catalog_item(MediaServerCatalogItemKind::Episode, "combined-episode", &[]);
        combined.series_provider_item_id = Some("series-1".into());
        combined.season_number = Some(2);
        combined.episode_number = Some(4);
        combined.episode_number_end = Some(5);
        let index = CatalogIndex::new(vec![combined]);

        assert_eq!(
            index.episode_number_match_position(2, 5, "series-1"),
            Some(0)
        );
        assert!(
            index
                .episode_number_match_position(2, 6, "series-1")
                .is_none()
        );
        assert!(
            index
                .episode_number_match_position(2, 5, "series-2")
                .is_none()
        );
    }

    fn episode_item(
        provider_item_id: &str,
        series: Option<&str>,
        season: Option<i32>,
        first: Option<i32>,
        last: Option<i32>,
        season_item: Option<&str>,
    ) -> MediaServerCatalogItem {
        let mut item = catalog_item(MediaServerCatalogItemKind::Episode, provider_item_id, &[]);
        item.series_provider_item_id = series.map(Into::into);
        item.season_number = season;
        item.episode_number = first;
        item.episode_number_end = last;
        item.season_provider_item_id = season_item.map(Into::into);
        item
    }

    /// Covers every title key and episode shape the matchers compare.
    fn seeded_catalog() -> Vec<MediaServerCatalogItem> {
        use MediaServerCatalogItemKind::{Movie, Series};
        vec![
            catalog_item(
                Series,
                "series-lantern",
                &[("themoviedb", "tmdb://501"), ("tvdb", "601")],
            ),
            catalog_item(
                Series,
                "series-quarry",
                &[("TVDB", " 602 "), ("imdb", "imdb://TT0700")],
            ),
            // The same TMDB id on a movie only matches movies.
            catalog_item(Movie, "movie-lantern", &[("tmdb", "501")]),
            // Two items, two provider ids: ambiguous.
            catalog_item(Movie, "movie-twin-a", &[("tmdb", "510")]),
            catalog_item(Movie, "movie-twin-b", &[("tmdb", "510")]),
            // Two entries of one provider item: unique, the first wins.
            catalog_item(Movie, "movie-echo", &[("tmdb", "520"), ("anidb", "77")]),
            catalog_item(Movie, "movie-echo", &[("tmdb", "520")]),
            // A TMDB match beats a TVDB match on another item.
            catalog_item(Series, "series-pier-tmdb", &[("tmdb", "530")]),
            catalog_item(Series, "series-pier-tvdb", &[("tvdb", "630")]),
            // An ambiguous TMDB match is not rescued by a unique TVDB match.
            catalog_item(Series, "series-dune-a", &[("tmdb", "540")]),
            catalog_item(Series, "series-dune-b", &[("tmdb", "540"), ("tvdb", "640")]),
            // Ids that never match: empty values and no ids at all.
            catalog_item(
                Series,
                "series-blank",
                &[("tmdb", "  "), ("tvdb", "tvdb://")],
            ),
            catalog_item(Movie, "movie-bare", &[]),
            // Two series sharing season and episode numbers.
            episode_item(
                "ep-lantern-1-1",
                Some("series-lantern"),
                Some(1),
                Some(1),
                None,
                Some("season-lantern-1"),
            ),
            episode_item(
                "ep-quarry-1-1",
                Some("series-quarry"),
                Some(1),
                Some(1),
                None,
                Some("season-quarry-1"),
            ),
            // A double episode and an overlapping single: ambiguous at 3.
            episode_item(
                "ep-lantern-1-2to3",
                Some("series-lantern"),
                Some(1),
                Some(2),
                Some(3),
                None,
            ),
            episode_item(
                "ep-lantern-1-3",
                Some("series-lantern"),
                Some(1),
                Some(3),
                None,
                None,
            ),
            // One provider episode listed twice with different seasons: the first wins.
            episode_item(
                "ep-lantern-2-1",
                Some("series-lantern"),
                Some(2),
                Some(1),
                None,
                Some("season-lantern-2a"),
            ),
            episode_item(
                "ep-lantern-2-1",
                Some("series-lantern"),
                Some(2),
                Some(1),
                None,
                Some("season-lantern-2b"),
            ),
            // Two provider episodes at one number: ambiguous.
            episode_item(
                "ep-quarry-1-2a",
                Some("series-quarry"),
                Some(1),
                Some(2),
                None,
                None,
            ),
            episode_item(
                "ep-quarry-1-2b",
                Some("series-quarry"),
                Some(1),
                Some(2),
                Some(2),
                None,
            ),
            // A reversed range covers nothing.
            episode_item(
                "ep-quarry-1-9to5",
                Some("series-quarry"),
                Some(1),
                Some(9),
                Some(5),
                None,
            ),
            // Missing series, season or number.
            episode_item("ep-orphan", None, Some(1), Some(4), None, None),
            episode_item(
                "ep-no-season",
                Some("series-quarry"),
                None,
                Some(4),
                None,
                None,
            ),
            episode_item(
                "ep-no-number",
                Some("series-quarry"),
                Some(1),
                None,
                Some(4),
                None,
            ),
            // A wide range beside single episodes of the same season.
            episode_item(
                "ep-quarry-3-1to40",
                Some("series-quarry"),
                Some(3),
                Some(1),
                Some(40),
                None,
            ),
            episode_item(
                "ep-quarry-3-41",
                Some("series-quarry"),
                Some(3),
                Some(41),
                None,
                None,
            ),
            // An episode-kind item never matches a title.
            {
                let mut item = episode_item(
                    "ep-with-ids",
                    Some("series-quarry"),
                    Some(4),
                    Some(1),
                    None,
                    None,
                );
                item.external_ids = vec![ExternalId::new("tmdb", "501")];
                item
            },
        ]
    }

    /// The catalog position of `provider_item_id` in `seeded_catalog`, the
    /// first one when it is listed twice.
    fn seeded(provider_item_id: &str) -> Option<usize> {
        Some(
            seeded_catalog()
                .iter()
                .position(|item| item.provider_item_id == provider_item_id)
                .expect("a seeded provider item"),
        )
    }

    #[test]
    fn titles_match_by_every_key_with_tmdb_first_and_only_when_unique() {
        let id = |source: &str, value: &str| ExternalId::new(source, value);
        // Each case: the title's ids and the match expected for a movie, a
        // series and an episode.
        let cases: Vec<(Vec<ExternalId>, [Option<usize>; 3])> = vec![
            // One TMDB id on three kinds matches each kind's own item.
            (
                vec![id("tmdb", "501")],
                [
                    seeded("movie-lantern"),
                    seeded("series-lantern"),
                    seeded("ep-with-ids"),
                ],
            ),
            // Sources and the scheme prefix normalise; case and spaces too.
            (
                vec![id("thetvdb", "601")],
                [None, seeded("series-lantern"), None],
            ),
            (
                vec![id("tvdb", "602")],
                [None, seeded("series-quarry"), None],
            ),
            (
                vec![id("imdb", "tt0700")],
                [None, seeded("series-quarry"), None],
            ),
            (
                vec![id("TMDB", " tmdb://501 ")],
                [
                    seeded("movie-lantern"),
                    seeded("series-lantern"),
                    seeded("ep-with-ids"),
                ],
            ),
            // An upper-case scheme prefix is not stripped, so nothing matches.
            (vec![id("tmdb", "TMDB://501")], [None, None, None]),
            // Two provider items with one id: ambiguous.
            (vec![id("tmdb", "510")], [None, None, None]),
            // One provider item listed twice: the first entry.
            (vec![id("tmdb", "520")], [seeded("movie-echo"), None, None]),
            (vec![id("anidb", "77")], [seeded("movie-echo"), None, None]),
            // A TMDB match wins over a TVDB match on another item.
            (
                vec![id("tmdb", "530"), id("tvdb", "630")],
                [None, seeded("series-pier-tmdb"), None],
            ),
            (
                vec![id("tvdb", "630")],
                [None, seeded("series-pier-tvdb"), None],
            ),
            // An ambiguous TMDB match is not rescued by a unique TVDB one.
            (
                vec![id("tmdb", "540"), id("tvdb", "640")],
                [None, None, None],
            ),
            (
                vec![id("tvdb", "640")],
                [None, seeded("series-dune-b"), None],
            ),
            // A TMDB id nothing carries leaves the other ids to decide.
            (
                vec![id("tmdb", "999"), id("tvdb", "601")],
                [None, seeded("series-lantern"), None],
            ),
            // Two ids naming two items: ambiguous.
            (
                vec![id("tvdb", "601"), id("imdb", "tt0700")],
                [None, None, None],
            ),
            // Blank ids and no ids match nothing.
            (
                vec![id("tmdb", " "), id("tvdb", "tvdb://")],
                [None, None, None],
            ),
            (vec![], [None, None, None]),
        ];
        let index = CatalogIndex::new(seeded_catalog());
        for (ids, expected) in cases {
            for (kind, expected) in [
                MediaServerCatalogItemKind::Movie,
                MediaServerCatalogItemKind::Series,
                MediaServerCatalogItemKind::Episode,
            ]
            .into_iter()
            .zip(expected)
            {
                assert_eq!(
                    index.title_match_position(&ids, kind),
                    expected,
                    "ids {ids:?} kind {kind:?}"
                );
            }
        }
    }

    #[test]
    fn episodes_match_within_their_own_series_and_only_when_unique() {
        let index = CatalogIndex::new(seeded_catalog());
        let mut expected = std::collections::HashMap::new();
        expected.insert(("series-lantern", 1, 1), seeded("ep-lantern-1-1"));
        expected.insert(("series-lantern", 1, 2), seeded("ep-lantern-1-2to3"));
        // Episode 3 is in the double episode and also listed alone.
        expected.insert(("series-lantern", 1, 3), None);
        // One provider episode listed twice: the first entry.
        expected.insert(("series-lantern", 2, 1), seeded("ep-lantern-2-1"));
        // The same numbers in another series map to that series' episode.
        expected.insert(("series-quarry", 1, 1), seeded("ep-quarry-1-1"));
        // Two provider episodes at one number: ambiguous.
        expected.insert(("series-quarry", 1, 2), None);
        for number in 1..=40 {
            expected.insert(("series-quarry", 3, number), seeded("ep-quarry-3-1to40"));
        }
        expected.insert(("series-quarry", 3, 41), seeded("ep-quarry-3-41"));
        expected.insert(("series-quarry", 4, 1), seeded("ep-with-ids"));

        // Everything else matches nothing: the reversed range, items missing a
        // series, season or number, unknown series and empty ids.
        for series in ["series-lantern", "series-quarry", "series-unknown", ""] {
            for season in 0..=4 {
                for number in 0..=42 {
                    assert_eq!(
                        index.episode_number_match_position(season, number, series),
                        expected.get(&(series, season, number)).copied().flatten(),
                        "series {series} season {season} episode {number}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_match_looks_only_at_the_items_that_share_its_keys() {
        use MediaServerCatalogItemKind::{Movie, Series};
        let mut catalog = Vec::new();
        for n in 0..5_000 {
            catalog.push(catalog_item(
                Movie,
                &format!("movie-filler-{n}"),
                &[("tmdb", &format!("9{n}"))],
            ));
            catalog.push(episode_item(
                &format!("ep-filler-{n}"),
                Some("series-filler"),
                Some(1),
                Some(n),
                None,
                None,
            ));
        }
        catalog.push(catalog_item(Series, "series-lantern", &[("tmdb", "501")]));
        catalog.push(episode_item(
            "ep-lantern-1-1",
            Some("series-lantern"),
            Some(1),
            Some(1),
            None,
            None,
        ));
        let index = CatalogIndex::new(catalog);

        for _ in 0..100 {
            assert!(
                index
                    .title_match_position(&[ExternalId::new("tmdb", "501")], Series)
                    .is_some()
            );
            assert!(
                index
                    .title_match_position(&[ExternalId::new("tmdb", "404")], Movie)
                    .is_none()
            );
            assert!(
                index
                    .episode_number_match_position(1, 1, "series-lantern")
                    .is_some()
            );
            assert!(
                index
                    .episode_number_match_position(1, 7, "series-filler")
                    .is_some()
            );
        }

        // Each lookup examined only its own key's items, never the catalog.
        assert_eq!(
            index.examined.load(std::sync::atomic::Ordering::Relaxed),
            300
        );
    }
}
