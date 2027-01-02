//! Season rows in the media-server library mapping.
//!
//! A catalog scan stores the provider's season item for each season whose
//! matched episodes name exactly one, keyed by the season's collection id.

use super::*;

use std::assert_matches;

use super::lifecycle_watch_facts::link;
use super::media_server_signals::StubExternalAccounts;
use crate::{
    ExternalIdentityVerifier, JellyfinServerUser, MediaServerCatalogItem,
    MediaServerCatalogItemKind, MediaServerConnectionRepository, PlexServerDiscovery,
    PlexServerUser, VerifiedExternalIdentity,
};
use scryer_domain::{
    MediaServerConnection, MediaServerPlaybackEntityKind, MediaServerPlaybackItem,
    MediaServerProvider,
};

const CONNECTION_ID: &str = "server-1";
const TITLE_ID: &str = "title-lantern";
const SERIES_ITEM: &str = "srv-series";

#[derive(Default)]
struct StoredMappings {
    connections: Vec<MediaServerConnection>,
    items: std::sync::Mutex<Vec<MediaServerPlaybackItem>>,
    /// Batched mapping reads a caller made.
    entity_reads: std::sync::atomic::AtomicUsize,
}

impl StoredMappings {
    fn seasons(&self) -> Vec<(String, String)> {
        let mut seasons = self
            .items
            .lock()
            .expect("items")
            .iter()
            .filter(|item| item.entity_kind == MediaServerPlaybackEntityKind::Season)
            .map(|item| (item.entity_id.clone(), item.provider_item_id.clone()))
            .collect::<Vec<_>>();
        seasons.sort();
        seasons
    }

    fn count(&self, kind: MediaServerPlaybackEntityKind) -> usize {
        self.items
            .lock()
            .expect("items")
            .iter()
            .filter(|item| item.entity_kind == kind)
            .count()
    }
}

#[async_trait]
impl MediaServerConnectionRepository for StoredMappings {
    async fn list(&self, _: Option<MediaServerProvider>) -> AppResult<Vec<MediaServerConnection>> {
        Ok(self.connections.clone())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<MediaServerConnection>> {
        Ok(self.connections.iter().find(|c| c.id == id).cloned())
    }

    async fn create(&self, connection: MediaServerConnection) -> AppResult<MediaServerConnection> {
        Ok(connection)
    }

    async fn update(&self, connection: MediaServerConnection) -> AppResult<MediaServerConnection> {
        Ok(connection)
    }

    async fn list_playback_items_for_entities(
        &self,
        entities: &[(MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        self.entity_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .items
            .lock()
            .expect("items")
            .iter()
            .filter(|item| {
                entities
                    .iter()
                    .any(|(kind, id)| item.entity_kind == *kind && item.entity_id == *id)
            })
            .cloned()
            .collect())
    }

    async fn upsert_playback_items_for_connection(
        &self,
        _: &str,
        items: Vec<MediaServerPlaybackItem>,
    ) -> AppResult<()> {
        let mut stored = self.items.lock().expect("items");
        for item in items {
            stored.retain(|existing| {
                !(existing.connection_id == item.connection_id
                    && existing.entity_kind == item.entity_kind
                    && existing.entity_id == item.entity_id)
            });
            stored.push(item);
        }
        Ok(())
    }

    async fn replace_playback_items_for_connection(
        &self,
        connection_id: &str,
        items: Vec<MediaServerPlaybackItem>,
    ) -> AppResult<()> {
        let mut stored = self.items.lock().expect("items");
        stored.retain(|item| item.connection_id != connection_id);
        stored.extend(items);
        Ok(())
    }

    async fn delete(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn has_external_accounts(&self, _: &str) -> AppResult<bool> {
        Ok(false)
    }

    async fn has_notification_channels(&self, _: &str) -> AppResult<bool> {
        Ok(false)
    }
}

/// Serves whatever catalog the test last set, for full and incremental scans.
#[derive(Default)]
struct CatalogServer {
    catalog: std::sync::Mutex<Vec<MediaServerCatalogItem>>,
}

impl CatalogServer {
    fn serve(&self, catalog: Vec<MediaServerCatalogItem>) {
        *self.catalog.lock().expect("catalog") = catalog;
    }
}

#[async_trait]
impl ExternalIdentityVerifier for CatalogServer {
    async fn scan_media_server_catalog(
        &self,
        _: &MediaServerConnection,
    ) -> AppResult<Vec<MediaServerCatalogItem>> {
        Ok(self.catalog.lock().expect("catalog").clone())
    }

    async fn verify_plex(
        &self,
        _: &str,
        _: Option<&str>,
        _: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        Err(AppError::Repository("not configured".into()))
    }

    async fn discover_plex_servers(&self, _: &str) -> AppResult<Vec<PlexServerDiscovery>> {
        Ok(Vec::new())
    }

    async fn verify_jellyfin(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        Err(AppError::Repository("not configured".into()))
    }

    async fn test_jellyfin_connection(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn test_jellyfin_api_key(&self, _: &str, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn exchange_jellyfin_admin_api_key(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> AppResult<String> {
        Err(AppError::Repository("not configured".into()))
    }

    async fn list_jellyfin_users(
        &self,
        _: &str,
        _: &str,
        _: Option<&str>,
    ) -> AppResult<Vec<JellyfinServerUser>> {
        Ok(Vec::new())
    }

    async fn list_plex_users(&self, _: &str, _: Option<&str>) -> AppResult<Vec<PlexServerUser>> {
        Ok(Vec::new())
    }
}

fn connection(provider: MediaServerProvider) -> MediaServerConnection {
    MediaServerConnection {
        id: CONNECTION_ID.to_string(),
        provider,
        display_name: "Example server".to_string(),
        base_url: "http://media.example".to_string(),
        external_url: Some("https://watch.example".to_string()),
        enabled: true,
        login_enabled: false,
        linking_enabled: false,
        auto_add_enabled: false,
        default_app_permissions: AppPermissionMask::default(),
        default_library_grants: Vec::new(),
        machine_id: Some("machine-1".to_string()),
        api_key: Some("api-key".to_string()),
        emby_server_id: None,
        emby_connect_enabled: false,
        silo_api_url: None,
        silo_server_id: None,
        path_mappings: Vec::new(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

fn stored_episode(id: &str, collection_id: Option<&str>, season: u32, number: u32) -> Episode {
    Episode {
        layout: None,
        id: id.to_string(),
        title_id: TITLE_ID.to_string(),
        collection_id: collection_id.map(str::to_string),
        episode_type: EpisodeType::Standard,
        episode_number: Some(number.to_string()),
        season_number: Some(season.to_string()),
        episode_label: None,
        title: None,
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

fn series_item() -> MediaServerCatalogItem {
    MediaServerCatalogItem {
        kind: MediaServerCatalogItemKind::Series,
        provider_item_id: SERIES_ITEM.to_string(),
        external_ids: vec![ExternalId::new("tvdb", "101")],
        series_provider_item_id: None,
        season_provider_item_id: None,
        season_number: None,
        episode_number: None,
        episode_number_end: None,
        file_names: Vec::new(),
    }
}

fn episode_item(
    id: &str,
    season_item: Option<&str>,
    season: i32,
    number: i32,
) -> MediaServerCatalogItem {
    MediaServerCatalogItem {
        kind: MediaServerCatalogItemKind::Episode,
        provider_item_id: id.to_string(),
        external_ids: Vec::new(),
        series_provider_item_id: Some(SERIES_ITEM.to_string()),
        season_provider_item_id: season_item.map(str::to_string),
        season_number: Some(season),
        episode_number: Some(number),
        episode_number_end: None,
        file_names: Vec::new(),
    }
}

struct Fixture {
    app: AppUseCase,
    connection: MediaServerConnection,
    mappings: Arc<StoredMappings>,
    server: Arc<CatalogServer>,
    shows: Arc<MockShowRepo>,
    titles: Arc<MockTitleRepo>,
}

/// A series with two seasons and one episode outside any season collection.
async fn fixture(provider: MediaServerProvider) -> Fixture {
    fixture_with_overlays(provider, None).await
}

async fn fixture_with_overlays(
    provider: MediaServerProvider,
    overlays: Option<crate::overlays::AppPosterOverlayServices>,
) -> Fixture {
    let connection = connection(provider);
    let shows = Arc::new(MockShowRepo::default());
    let mappings = Arc::new(StoredMappings {
        connections: vec![connection.clone()],
        ..Default::default()
    });
    let server = Arc::new(CatalogServer::default());
    let (app, _user, titles) = bootstrap_with_title_repo();
    let app = app.with_test_overrides({
        let shows = shows.clone();
        let mappings = mappings.clone();
        let server = server.clone();
        move |services| {
            services
                .with_shows(shows)
                .with_media_server_connection_store(mappings)
                .with_external_identity_verifier(server)
                .with_poster_overlays(overlays)
        }
    });
    app.services
        .catalog
        .titles
        .create_or_get_existing(make_due_hydration_title(TITLE_ID, MediaFacet::Series, 101))
        .await
        .expect("seed title");
    shows.episodes.lock().await.extend([
        stored_episode("ep-1-1", Some("coll-season-1"), 1, 1),
        stored_episode("ep-1-2", Some("coll-season-1"), 1, 2),
        stored_episode("ep-2-1", Some("coll-season-2"), 2, 1),
        stored_episode("ep-3-1", None, 3, 1),
    ]);
    Fixture {
        app,
        connection,
        mappings,
        server,
        shows,
        titles,
    }
}

fn full_catalog() -> Vec<MediaServerCatalogItem> {
    vec![
        series_item(),
        episode_item("srv-ep-1-1", Some("srv-season-1"), 1, 1),
        episode_item("srv-ep-1-2", Some("srv-season-1"), 1, 2),
        episode_item("srv-ep-2-1", Some("srv-season-2"), 2, 1),
        episode_item("srv-ep-3-1", Some("srv-season-3"), 3, 1),
    ]
}

#[tokio::test]
async fn a_full_scan_stores_each_season_item_under_its_collection_on_every_provider() {
    for provider in [
        MediaServerProvider::Plex,
        MediaServerProvider::Jellyfin,
        MediaServerProvider::Emby,
    ] {
        let fixture = fixture(provider.clone()).await;
        fixture.server.serve(full_catalog());

        fixture
            .app
            .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
            .await
            .expect("full scan");

        // The episode with no season collection gives no season row.
        assert_eq!(
            fixture.mappings.seasons(),
            vec![
                ("coll-season-1".to_string(), "srv-season-1".to_string()),
                ("coll-season-2".to_string(), "srv-season-2".to_string()),
            ],
            "{provider:?}"
        );
        assert_eq!(
            fixture
                .mappings
                .count(MediaServerPlaybackEntityKind::Episode),
            4,
            "{provider:?}"
        );
        assert_eq!(
            fixture.mappings.count(MediaServerPlaybackEntityKind::Title),
            1,
            "{provider:?}"
        );
    }
}

#[tokio::test]
async fn a_later_full_scan_prunes_a_season_the_server_no_longer_names() {
    let fixture = fixture(MediaServerProvider::Jellyfin).await;
    fixture.server.serve(full_catalog());
    fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("first scan");
    assert_eq!(fixture.mappings.seasons().len(), 2);

    // Season 2 is now hidden: its episode carries no season item.
    fixture.server.serve(vec![
        series_item(),
        episode_item("srv-ep-1-1", Some("srv-season-1"), 1, 1),
        episode_item("srv-ep-1-2", Some("srv-season-1"), 1, 2),
        episode_item("srv-ep-2-1", None, 2, 1),
    ]);
    fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("second scan");

    assert_eq!(
        fixture.mappings.seasons(),
        vec![("coll-season-1".to_string(), "srv-season-1".to_string())]
    );
    // The hidden season's episode still maps.
    assert_eq!(
        fixture
            .mappings
            .list_playback_items_for_entities(&[(
                MediaServerPlaybackEntityKind::Episode,
                "ep-2-1".to_string()
            )])
            .await
            .expect("episode row")
            .len(),
        1
    );
}

#[tokio::test]
async fn a_hidden_season_writes_no_season_row() {
    let fixture = fixture(MediaServerProvider::Plex).await;
    fixture.server.serve(vec![
        series_item(),
        episode_item("srv-ep-1-1", None, 1, 1),
        episode_item("srv-ep-1-2", None, 1, 2),
        episode_item("srv-ep-2-1", None, 2, 1),
    ]);

    fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("full scan");

    assert!(fixture.mappings.seasons().is_empty());
    assert_eq!(
        fixture
            .mappings
            .count(MediaServerPlaybackEntityKind::Episode),
        3
    );
}

#[tokio::test]
async fn a_season_whose_episodes_name_two_server_seasons_gets_no_row() {
    let fixture = fixture(MediaServerProvider::Emby).await;
    fixture.server.serve(vec![
        series_item(),
        episode_item("srv-ep-1-1", Some("srv-season-1"), 1, 1),
        episode_item("srv-ep-1-2", Some("srv-season-1b"), 1, 2),
        episode_item("srv-ep-2-1", Some("srv-season-2"), 2, 1),
    ]);

    fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("full scan");

    assert_eq!(
        fixture.mappings.seasons(),
        vec![("coll-season-2".to_string(), "srv-season-2".to_string())]
    );
}

#[tokio::test]
async fn an_incremental_scan_stores_the_season_of_a_requested_episode() {
    let fixture = fixture(MediaServerProvider::Jellyfin).await;
    fixture.server.serve(full_catalog());

    let refreshed = fixture
        .app
        .refresh_media_server_playback_mappings_incremental_for_connection(
            &fixture.connection,
            &[
                (MediaServerPlaybackEntityKind::Title, TITLE_ID.to_string()),
                (MediaServerPlaybackEntityKind::Episode, "ep-2-1".to_string()),
            ],
        )
        .await
        .expect("incremental scan");

    assert!(refreshed.contains(&(MediaServerPlaybackEntityKind::Episode, "ep-2-1".to_string())));
    assert_eq!(
        fixture.mappings.seasons(),
        vec![("coll-season-2".to_string(), "srv-season-2".to_string())]
    );
}

#[tokio::test]
async fn a_full_reconcile_records_one_run_for_its_media_servers() {
    let fixture = fixture(MediaServerProvider::Plex).await;
    fixture.server.serve(full_catalog());
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = fixture
        .app
        .with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    let tracker = &app.runtime.jobs.service_tracker;
    tracker.register(crate::ServiceKey::MediaServerPlayback);
    let mut changes = tracker.subscribe();

    crate::media_servers::scanner::reconcile_enabled_connections(&app).await;

    assert_eq!(
        fixture
            .mappings
            .count(MediaServerPlaybackEntityKind::Episode),
        4
    );
    let runs = job_runs.runs.lock().await.clone();
    assert_eq!(runs.len(), 1, "one run for the reconcile");
    let run = &runs[0];
    assert_eq!(run.job_key, JobKey::MediaServerPlaybackReconcile);
    assert_eq!(run.status, JobRunStatus::Completed);
    assert_eq!(
        run.summary_text.as_deref(),
        Some("reconciled 1 of 1 media servers")
    );
    assert_eq!(run.activity.progress.done, Some(1));
    assert_eq!(run.activity.progress.total, Some(1));
    assert_eq!(run.activity.progress.unit, Some(JobProgressUnit::Items));

    let working = changes.try_recv().expect("the reconcile started");
    assert_eq!(working.state, crate::ServiceState::Working);
    assert_eq!(working.active_run_id.as_deref(), Some(run.id.as_str()));
    let done = changes.try_recv().expect("the reconcile finished");
    assert_eq!(done.state, crate::ServiceState::Idle);
}

#[tokio::test]
async fn a_reconcile_with_no_enabled_media_server_records_nothing() {
    let (app, _user) = bootstrap();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let mut disabled = connection(MediaServerProvider::Jellyfin);
    disabled.enabled = false;
    let mappings = Arc::new(StoredMappings {
        connections: vec![disabled],
        ..Default::default()
    });
    let app = app.with_test_overrides(|services| {
        services
            .with_job_runs(job_runs.clone())
            .with_media_server_connection_store(mappings.clone())
    });
    let tracker = &app.runtime.jobs.service_tracker;
    tracker.register(crate::ServiceKey::MediaServerPlayback);
    let mut changes = tracker.subscribe();

    crate::media_servers::scanner::reconcile_enabled_connections(&app).await;

    assert!(job_runs.runs.lock().await.is_empty());
    assert!(
        changes.try_recv().is_err(),
        "an idle pass announces nothing"
    );
}

/// A ready master of `episode_id`, in a library with episode overlays on.
fn ready_master(episode_id: &str) -> crate::overlays::EpisodeMasterServed {
    crate::overlays::EpisodeMasterServed {
        episode_id: episode_id.to_string(),
        title_id: TITLE_ID.to_string(),
        master_digest: format!("master-{episode_id}"),
        small_digest: format!("small-{episode_id}"),
        render_output_digest: Some(format!("overlay-{episode_id}")),
    }
}

async fn fixture_keeping_masters(
    masters: &[&str],
) -> (
    Fixture,
    Arc<super::overlay_settings_store::SettingsOnlyOverlayStore>,
) {
    use super::overlay_settings_store::{
        SettingsOnlyOverlayStore, settings_only_overlays_keeping_masters,
    };
    let store = Arc::new(SettingsOnlyOverlayStore::default());
    store
        .ready_masters
        .lock()
        .expect("ready masters")
        .extend(masters.iter().map(|id| ready_master(id)));
    let fixture = fixture_with_overlays(
        MediaServerProvider::Jellyfin,
        Some(settings_only_overlays_keeping_masters(store.clone())),
    )
    .await;
    (fixture, store)
}

#[tokio::test]
async fn a_full_scan_that_maps_a_new_episode_item_asks_one_pass_for_its_title() {
    let (fixture, store) = fixture_keeping_masters(&["ep-2-1"]).await;
    let overlays = fixture.app.poster_overlays().expect("overlays").clone();
    let scan = || async {
        fixture
            .app
            .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
            .await
            .expect("full scan");
    };

    // The server does not show the episode with a master yet.
    fixture.server.serve(vec![
        series_item(),
        episode_item("srv-ep-1-1", Some("srv-season-1"), 1, 1),
        episode_item("srv-ep-1-2", Some("srv-season-1"), 1, 2),
    ]);
    scan().await;
    assert!(overlays.take_pass_titles().is_empty());

    // It does now: one pass for its title, not a library-wide one.
    fixture.server.serve(full_catalog());
    scan().await;
    assert_eq!(overlays.take_pass_titles(), vec![TITLE_ID.to_string()]);
    assert!(!overlays.pass_progress().queued);
    // The masters of every mapped episode were read in one statement.
    let reads = store.ready_master_reads.lock().expect("reads").clone();
    assert_eq!(reads.len(), 2, "one read per scan: {reads:?}");
    assert_eq!(reads[1].len(), 4);

    // The same catalog again maps nothing new and asks for nothing.
    scan().await;
    assert!(overlays.take_pass_titles().is_empty());
    assert!(!overlays.pass_progress().queued);

    // The episode now names another server item: asked again.
    fixture.server.serve(vec![
        series_item(),
        episode_item("srv-ep-1-1", Some("srv-season-1"), 1, 1),
        episode_item("srv-ep-1-2", Some("srv-season-1"), 1, 2),
        episode_item("srv-ep-2-1-replaced", Some("srv-season-2"), 2, 1),
    ]);
    scan().await;
    assert_eq!(overlays.take_pass_titles(), vec![TITLE_ID.to_string()]);
}

#[tokio::test]
async fn an_incremental_scan_asks_a_pass_only_for_a_newly_mapped_episode_with_a_master() {
    let (fixture, _store) = fixture_keeping_masters(&["ep-2-1"]).await;
    let overlays = fixture.app.poster_overlays().expect("overlays").clone();
    fixture.server.serve(full_catalog());
    let scan = |episode: &'static str| {
        let fixture = &fixture;
        async move {
            fixture
                .app
                .refresh_media_server_playback_mappings_incremental_for_connection(
                    &fixture.connection,
                    &[(MediaServerPlaybackEntityKind::Episode, episode.to_string())],
                )
                .await
                .expect("incremental scan");
        }
    };

    // An episode without a master asks for nothing.
    scan("ep-1-1").await;
    assert!(overlays.take_pass_titles().is_empty());

    scan("ep-2-1").await;
    assert_eq!(overlays.take_pass_titles(), vec![TITLE_ID.to_string()]);

    // Mapped already: nothing new, nothing asked.
    scan("ep-2-1").await;
    assert!(overlays.take_pass_titles().is_empty());
    assert!(!overlays.pass_progress().queued);
}

#[tokio::test]
async fn a_scan_reads_no_master_while_no_library_keeps_episode_overlays() {
    let (fixture, store) = fixture_keeping_masters(&["ep-2-1"]).await;
    let overlays = fixture.app.poster_overlays().expect("overlays").clone();
    // No library has the episode switch on.
    overlays.refresh_enabled_flag().await.expect("flag");
    fixture.server.serve(full_catalog());
    fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("full scan");
    assert!(overlays.take_pass_titles().is_empty());
    assert!(store.ready_master_reads.lock().expect("reads").is_empty());
}

const SECOND_TITLE_ID: &str = "title-harbor";
const SECOND_SERIES_ITEM: &str = "srv2-series";

/// A second series, `title-harbor` (tvdb 202), with one season collection,
/// and a third, `title-drift` (tvdb 303), that no server shows.
async fn seed_more_series(fixture: &Fixture) {
    for (id, tvdb) in [(SECOND_TITLE_ID, 202), ("title-drift", 303)] {
        fixture
            .app
            .services
            .catalog
            .titles
            .create_or_get_existing(make_due_hydration_title(id, MediaFacet::Series, tvdb))
            .await
            .expect("seed title");
    }
    let of = |title_id: &str, episode: Episode| Episode {
        title_id: title_id.to_string(),
        ..episode
    };
    fixture.shows.episodes.lock().await.extend([
        of(
            SECOND_TITLE_ID,
            stored_episode("ep-h-1-1", Some("coll-harbor-1"), 1, 1),
        ),
        of(
            SECOND_TITLE_ID,
            stored_episode("ep-h-1-2", Some("coll-harbor-1"), 1, 2),
        ),
        of(
            "title-drift",
            stored_episode("ep-d-1-1", Some("coll-drift-1"), 1, 1),
        ),
    ]);
}

fn second_series_item() -> MediaServerCatalogItem {
    MediaServerCatalogItem {
        provider_item_id: SECOND_SERIES_ITEM.to_string(),
        external_ids: vec![ExternalId::new("tvdb", "202")],
        ..series_item()
    }
}

fn second_episode_item(id: &str, number: i32) -> MediaServerCatalogItem {
    MediaServerCatalogItem {
        series_provider_item_id: Some(SECOND_SERIES_ITEM.to_string()),
        ..episode_item(id, Some("srv2-season-1"), 1, number)
    }
}

/// The stored rows as `(kind, entity, server item)`, in that order.
fn stored(mappings: &StoredMappings) -> Vec<(&'static str, String, String)> {
    let mut rows = mappings
        .items
        .lock()
        .expect("items")
        .iter()
        .map(|item| {
            (
                item.entity_kind.as_str(),
                item.entity_id.clone(),
                item.provider_item_id.clone(),
            )
        })
        .collect::<Vec<_>>();
    rows.sort();
    rows
}

fn row(kind: &'static str, entity: &str, item: &str) -> (&'static str, String, String) {
    (kind, entity.to_string(), item.to_string())
}

#[tokio::test]
async fn a_full_scan_reads_the_episodes_of_every_matched_series_in_one_batch() {
    let fixture = fixture(MediaServerProvider::Jellyfin).await;
    seed_more_series(&fixture).await;
    let mut catalog = full_catalog();
    catalog.extend([
        second_series_item(),
        second_episode_item("srv2-ep-1-1", 1),
        second_episode_item("srv2-ep-1-2", 2),
    ]);
    fixture.server.serve(catalog);

    let count = fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("full scan");

    // One batched read for both matched series; none per title, and none for
    // the series no server shows.
    let reads = |counter: &std::sync::atomic::AtomicUsize| {
        counter.load(std::sync::atomic::Ordering::SeqCst)
    };
    assert_eq!(reads(&fixture.shows.titles_episode_reads), 1);
    assert_eq!(reads(&fixture.shows.title_episode_reads), 0);
    // Exactly the rows a title-by-title walk maps.
    let expected = vec![
        row("episode", "ep-1-1", "srv-ep-1-1"),
        row("episode", "ep-1-2", "srv-ep-1-2"),
        row("episode", "ep-2-1", "srv-ep-2-1"),
        row("episode", "ep-3-1", "srv-ep-3-1"),
        row("episode", "ep-h-1-1", "srv2-ep-1-1"),
        row("episode", "ep-h-1-2", "srv2-ep-1-2"),
        row("season", "coll-harbor-1", "srv2-season-1"),
        row("season", "coll-season-1", "srv-season-1"),
        row("season", "coll-season-2", "srv-season-2"),
        row("title", SECOND_TITLE_ID, SECOND_SERIES_ITEM),
        row("title", TITLE_ID, SERIES_ITEM),
    ];
    assert_eq!(stored(&fixture.mappings), expected);
    assert_eq!(count, expected.len());
}

#[tokio::test]
async fn an_incremental_scan_reads_its_titles_and_stored_series_items_once_each() {
    let fixture = fixture(MediaServerProvider::Jellyfin).await;
    seed_more_series(&fixture).await;
    // The second series was mapped by an earlier scan, on this connection and
    // on another one; this incremental catalog no longer shows its series.
    fixture.mappings.items.lock().expect("items").extend([
        MediaServerPlaybackItem {
            connection_id: CONNECTION_ID.to_string(),
            entity_kind: MediaServerPlaybackEntityKind::Title,
            entity_id: SECOND_TITLE_ID.to_string(),
            provider_item_id: SECOND_SERIES_ITEM.to_string(),
            last_seen_at: Utc::now(),
        },
        MediaServerPlaybackItem {
            connection_id: "server-other".to_string(),
            entity_kind: MediaServerPlaybackEntityKind::Title,
            entity_id: SECOND_TITLE_ID.to_string(),
            provider_item_id: "other-series".to_string(),
            last_seen_at: Utc::now(),
        },
    ]);
    let mut catalog = full_catalog();
    catalog.extend([second_episode_item("srv2-ep-1-1", 1)]);
    fixture.server.serve(catalog);
    // A title read one at a time fails the scan.
    fixture
        .titles
        .fail_get_by_id
        .store(true, std::sync::atomic::Ordering::SeqCst);

    let refreshed = fixture
        .app
        .refresh_media_server_playback_mappings_incremental_for_connection(
            &fixture.connection,
            &[
                (MediaServerPlaybackEntityKind::Title, TITLE_ID.to_string()),
                (MediaServerPlaybackEntityKind::Episode, "ep-2-1".to_string()),
                (
                    MediaServerPlaybackEntityKind::Episode,
                    "ep-h-1-1".to_string(),
                ),
                (
                    MediaServerPlaybackEntityKind::Episode,
                    "ep-d-1-1".to_string(),
                ),
            ],
        )
        .await
        .expect("incremental scan");

    // The unmatched series' stored items were read in one batch, and the
    // drift series, unmatched and never mapped, maps nothing.
    assert_eq!(
        fixture
            .mappings
            .entity_reads
            .load(std::sync::atomic::Ordering::SeqCst),
        1
    );
    let mut refreshed = refreshed.into_iter().collect::<Vec<_>>();
    refreshed.sort_by(|left, right| (left.0.as_str(), &left.1).cmp(&(right.0.as_str(), &right.1)));
    assert_eq!(
        refreshed,
        vec![
            (MediaServerPlaybackEntityKind::Episode, "ep-2-1".to_string()),
            (
                MediaServerPlaybackEntityKind::Episode,
                "ep-h-1-1".to_string()
            ),
            (
                MediaServerPlaybackEntityKind::Season,
                "coll-harbor-1".to_string()
            ),
            (
                MediaServerPlaybackEntityKind::Season,
                "coll-season-2".to_string()
            ),
            (MediaServerPlaybackEntityKind::Title, TITLE_ID.to_string()),
        ]
    );
    // The episode of the second series maps under this connection's series
    // item, not the other connection's.
    assert!(stored(&fixture.mappings).contains(&row("episode", "ep-h-1-1", "srv2-ep-1-1")));
}

/// A user who may view the library `library_id`, or no library at all.
fn library_viewer(id: &str, library_id: Option<&str>) -> User {
    let mut user = test_admin_user();
    user.id = id.to_string();
    user.username = id.to_string();
    user.authorization = Default::default();
    user.authorization.libraries = library_id
        .map(|library_id| {
            (
                library_id.to_string(),
                scryer_domain::LibraryPermissionMask::VIEW,
            )
        })
        .into_iter()
        .collect();
    user.authorization.loaded = true;
    user
}

/// The series fixture with its catalog mapped, except episode 3x01, and with
/// `linked-viewer` and `barred-viewer` linked to the server.
async fn mapped_episodes_fixture() -> Fixture {
    let mut fixture = fixture(MediaServerProvider::Jellyfin).await;
    fixture.server.serve(full_catalog());
    fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("full scan");
    fixture
        .mappings
        .items
        .lock()
        .expect("items")
        .retain(|item| item.entity_id != "ep-3-1");
    fixture.app = fixture.app.with_test_overrides(|services| {
        services.with_external_account_store(Arc::new(StubExternalAccounts {
            accounts: vec![
                link("linked-viewer", CONNECTION_ID, "srv-user-1"),
                link("barred-viewer", CONNECTION_ID, "srv-user-2"),
            ],
        }))
    });
    fixture
}

fn episode_ids() -> Vec<String> {
    ["ep-1-1", "ep-1-2", "ep-2-1", "ep-3-1", "ep-gone"]
        .map(str::to_string)
        .to_vec()
}

fn series_library_id() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Series)
}

#[tokio::test]
async fn episode_playback_links_are_read_together_and_match_the_single_read() {
    let fixture = mapped_episodes_fixture().await;
    let viewer = library_viewer("linked-viewer", Some(&series_library_id()));

    let links = fixture
        .app
        .media_server_playback_links_for_episodes(&viewer, &episode_ids())
        .await
        .expect("links");

    assert_eq!(
        fixture
            .mappings
            .entity_reads
            .load(std::sync::atomic::Ordering::SeqCst),
        1
    );
    for id in ["ep-1-1", "ep-1-2", "ep-2-1"] {
        assert_eq!(links[id].len(), 1, "{id}");
        assert!(links[id][0].href.contains(&format!("srv-{id}")), "{id}");
    }
    // The server holds no item for this one; the last is not in the catalog.
    assert!(links["ep-3-1"].is_empty());
    assert!(!links.contains_key("ep-gone"));

    for (id, batched) in &links {
        let single = fixture
            .app
            .media_server_playback_links(&viewer, MediaServerPlaybackEntityKind::Episode, id)
            .await
            .expect("single read");
        assert_eq!(&single, batched, "{id}");
    }
}

#[tokio::test]
async fn a_viewer_with_no_linked_account_gets_empty_episode_links_and_reads_no_mapping() {
    let fixture = mapped_episodes_fixture().await;
    let viewer = library_viewer("unlinked-viewer", Some(&series_library_id()));

    let links = fixture
        .app
        .media_server_playback_links_for_episodes(&viewer, &episode_ids())
        .await
        .expect("links");

    assert_eq!(links.len(), 4);
    assert!(links.values().all(Vec::is_empty));
    assert_eq!(
        fixture
            .mappings
            .entity_reads
            .load(std::sync::atomic::Ordering::SeqCst),
        0
    );
}

#[tokio::test]
async fn a_linked_user_who_cannot_view_the_library_gets_no_episode_links() {
    let fixture = mapped_episodes_fixture().await;
    let barred = library_viewer("barred-viewer", None);

    let links = fixture
        .app
        .media_server_playback_links_for_episodes(&barred, &episode_ids())
        .await
        .expect("links");

    assert!(links.is_empty());
    assert_matches!(
        fixture
            .app
            .media_server_playback_links(&barred, MediaServerPlaybackEntityKind::Episode, "ep-1-1")
            .await,
        Err(AppError::UnauthorizedReason { .. })
    );
}

fn edition_item(id: &str, tmdb: &str, file_name: &str) -> MediaServerCatalogItem {
    MediaServerCatalogItem {
        kind: MediaServerCatalogItemKind::Movie,
        provider_item_id: id.to_string(),
        external_ids: vec![ExternalId::new("tmdb", tmdb)],
        file_names: vec![file_name.to_string()],
        ..series_item()
    }
}

const EDITIONS_MOVIE_ID: &str = "movie-editions";

/// A movie (tmdb 900) whose files are `file_names`, on a server of
/// `provider`.
async fn editions_fixture(
    provider: MediaServerProvider,
    file_names: &[&str],
) -> (Fixture, Arc<MockMediaFileRepo>) {
    let mut fixture = fixture(provider).await;
    let files = Arc::new(MockMediaFileRepo::default());
    fixture.app = fixture.app.with_test_overrides({
        let files = files.clone();
        |services| services.with_media_files(files)
    });
    let mut movie = make_due_hydration_title(EDITIONS_MOVIE_ID, MediaFacet::Movie, 0);
    movie.external_ids = vec![ExternalId::new("tmdb", "900")];
    fixture
        .app
        .services
        .catalog
        .titles
        .create_or_get_existing(movie)
        .await
        .expect("seed movie");
    for name in file_names {
        add_edition_file(&files, name).await;
    }
    (fixture, files)
}

async fn add_edition_file(files: &MockMediaFileRepo, name: &str) {
    files
        .insert_media_file(&InsertMediaFileInput {
            title_id: EDITIONS_MOVIE_ID.to_string(),
            file_path: format!("/movies/Harbor/{name}"),
            ..Default::default()
        })
        .await
        .expect("seed file");
}

/// One incremental scan for the movie over `recent`; whether it counted the
/// movie as mapped.
async fn scan_recent(fixture: &Fixture, recent: Vec<MediaServerCatalogItem>) -> bool {
    fixture.server.serve(recent);
    fixture
        .app
        .refresh_media_server_playback_mappings_incremental_for_connection(
            &fixture.connection,
            &[(
                MediaServerPlaybackEntityKind::Title,
                EDITIONS_MOVIE_ID.to_string(),
            )],
        )
        .await
        .expect("incremental scan")
        .contains(&(
            MediaServerPlaybackEntityKind::Title,
            EDITIONS_MOVIE_ID.to_string(),
        ))
}

async fn scan_all(fixture: &Fixture, catalog: Vec<MediaServerCatalogItem>) {
    fixture.server.serve(catalog);
    fixture
        .app
        .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
        .await
        .expect("full scan");
}

fn has_editions(fixture: &Fixture) -> bool {
    fixture
        .app
        .services
        .integrations
        .media_server_edition_items
        .lists(CONNECTION_ID, EDITIONS_MOVIE_ID)
}

const THEATRICAL: &str = "Harbor {edition-Theatrical}.mkv";
const DIRECTORS: &str = "Harbor {edition-Directors Cut}.mkv";
const EXTENDED: &str = "Harbor {edition-Extended}.mkv";

/// A new edition is the only recent item of a movie the last full scan found
/// as several: it is not the whole movie, so no mapping is stored for it.
#[tokio::test]
async fn an_incremental_scan_stores_no_mapping_for_a_movie_with_editions() {
    // One file known to Scryer, so only the full scan's list tells.
    let (fixture, _files) = editions_fixture(MediaServerProvider::Plex, &[THEATRICAL]).await;
    scan_all(
        &fixture,
        vec![
            edition_item("71", "900", THEATRICAL),
            edition_item("72", "900", DIRECTORS),
        ],
    )
    .await;
    assert!(has_editions(&fixture));

    assert!(!scan_recent(&fixture, vec![edition_item("73", "900", EXTENDED)]).await);
    assert!(stored(&fixture.mappings).is_empty());
    assert!(has_editions(&fixture));
}

/// Before any full scan has listed editions, the files Scryer holds tell that
/// a lone recent item is not the whole movie.
#[tokio::test]
async fn an_incremental_scan_before_a_full_one_maps_only_a_whole_movie() {
    let (fixture, _files) =
        editions_fixture(MediaServerProvider::Plex, &[THEATRICAL, DIRECTORS]).await;

    assert!(!scan_recent(&fixture, vec![edition_item("72", "900", DIRECTORS)]).await);
    assert!(stored(&fixture.mappings).is_empty());

    // One item with every file as its versions is the whole movie.
    let mut merged = edition_item("71", "900", THEATRICAL);
    merged.file_names.push(DIRECTORS.to_string());
    assert!(scan_recent(&fixture, vec![merged]).await);
    assert_eq!(
        stored(&fixture.mappings),
        vec![row("title", EDITIONS_MOVIE_ID, "71")]
    );
}

/// A second edition of a movie mapped to its first: the mapping is not moved
/// to the new item, and the movie is listed as several until a full scan.
#[tokio::test]
async fn an_incremental_scan_lists_a_movie_that_gained_an_edition() {
    for provider in [MediaServerProvider::Plex, MediaServerProvider::Jellyfin] {
        let names = provider == MediaServerProvider::Plex;
        let item = |id: &str, name: &str| {
            let mut item = edition_item(id, "900", name);
            if !names {
                item.file_names.clear();
            }
            item
        };
        let (fixture, files) = editions_fixture(provider, &[THEATRICAL]).await;
        scan_all(&fixture, vec![item("71", THEATRICAL)]).await;
        let mapped_to_first = vec![row("title", EDITIONS_MOVIE_ID, "71")];
        assert_eq!(stored(&fixture.mappings), mapped_to_first);

        add_edition_file(&files, DIRECTORS).await;
        assert!(!scan_recent(&fixture, vec![item("72", DIRECTORS)]).await);
        assert_eq!(stored(&fixture.mappings), mapped_to_first);
        assert!(has_editions(&fixture));

        // The next full scan drops the mapping of the one item.
        scan_all(
            &fixture,
            vec![item("71", THEATRICAL), item("72", DIRECTORS)],
        )
        .await;
        assert!(stored(&fixture.mappings).is_empty());
    }
}

/// Both items recent at once says the same.
#[tokio::test]
async fn an_incremental_scan_that_shows_both_editions_lists_the_movie() {
    let (fixture, files) = editions_fixture(MediaServerProvider::Plex, &[THEATRICAL]).await;
    scan_all(&fixture, vec![edition_item("71", "900", THEATRICAL)]).await;
    add_edition_file(&files, DIRECTORS).await;

    let both = vec![
        edition_item("71", "900", THEATRICAL),
        edition_item("72", "900", DIRECTORS),
    ];
    assert!(!scan_recent(&fixture, both).await);
    assert!(has_editions(&fixture));
}

/// An upgrade that gives a movie's one file a new server item moves the
/// mapping at once, and a second version of the same item keeps it.
#[tokio::test]
async fn an_incremental_scan_maps_a_replaced_or_unchanged_item() {
    let (fixture, files) = editions_fixture(MediaServerProvider::Jellyfin, &[THEATRICAL]).await;
    let unnamed = |id: &str| MediaServerCatalogItem {
        file_names: Vec::new(),
        ..edition_item(id, "900", THEATRICAL)
    };
    scan_all(&fixture, vec![unnamed("71")]).await;

    assert!(scan_recent(&fixture, vec![unnamed("81")]).await);
    let replaced = vec![row("title", EDITIONS_MOVIE_ID, "81")];
    assert_eq!(stored(&fixture.mappings), replaced);

    add_edition_file(&files, DIRECTORS).await;
    assert!(scan_recent(&fixture, vec![unnamed("81")]).await);
    assert_eq!(stored(&fixture.mappings), replaced);
    assert!(!has_editions(&fixture));
}

/// A movie with editions gets one link per server, and no stored mapping:
/// lifecycle safety reads the mapping as the whole movie.
#[tokio::test]
async fn a_movie_with_several_editions_links_to_the_one_with_the_primary_file() {
    const MOVIE_ID: &str = "movie-harbor";
    let mut fixture = fixture(MediaServerProvider::Plex).await;
    let files = Arc::new(MockMediaFileRepo::default());
    fixture.app = fixture.app.with_test_overrides({
        let files = files.clone();
        |services| {
            services
                .with_media_files(files)
                .with_external_account_store(Arc::new(StubExternalAccounts {
                    accounts: vec![scryer_domain::UserExternalAccount {
                        provider: scryer_domain::ExternalAccountProvider::Plex,
                        ..link("linked-viewer", CONNECTION_ID, "srv-user-1")
                    }],
                }))
        }
    });
    let mut movie = make_due_hydration_title(MOVIE_ID, MediaFacet::Movie, 0);
    movie.external_ids = vec![ExternalId::new("tmdb", "900")];
    fixture
        .app
        .services
        .catalog
        .titles
        .create_or_get_existing(movie)
        .await
        .expect("seed movie");
    let viewer = library_viewer(
        "linked-viewer",
        Some(&scryer_domain::default_library_id_for_facet(
            &MediaFacet::Movie,
        )),
    );
    let scanned_link = async |catalog: Vec<MediaServerCatalogItem>| {
        fixture.server.serve(catalog);
        fixture
            .app
            .refresh_media_server_playback_mappings_for_connection(&fixture.connection)
            .await
            .expect("full scan");
        fixture
            .app
            .media_server_playback_links(&viewer, MediaServerPlaybackEntityKind::Title, MOVIE_ID)
            .await
            .expect("links")
            .into_iter()
            .map(|link| link.href.rsplit("%2F").next().unwrap_or("").to_string())
            .collect::<Vec<_>>()
    };
    let editions = || {
        vec![
            edition_item("71", "900", "Harbor {edition-Theatrical}.mkv"),
            edition_item("72", "900", "Harbor {edition-Directors Cut}.mkv"),
            edition_item("73", "901", "Another Film.mkv"),
        ]
    };

    // No file known: the first edition the server lists.
    assert_eq!(scanned_link(editions()).await, ["71"]);
    assert_eq!(
        fixture.mappings.count(MediaServerPlaybackEntityKind::Title),
        0
    );

    files
        .insert_media_file(&InsertMediaFileInput {
            title_id: MOVIE_ID.to_string(),
            file_path: "/movies/Harbor/Harbor {edition-Directors Cut}.mkv".to_string(),
            ..Default::default()
        })
        .await
        .expect("seed file");
    assert_eq!(scanned_link(editions()).await, ["72"]);

    // One edition left is the whole movie again; none left has no link.
    let mut catalog = editions();
    catalog.remove(1);
    assert_eq!(scanned_link(catalog).await, ["71"]);
    assert_eq!(
        fixture.mappings.count(MediaServerPlaybackEntityKind::Title),
        1
    );
    assert!(scanned_link(Vec::new()).await.is_empty());
}
