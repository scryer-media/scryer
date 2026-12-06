//! Season rows in the media-server library mapping.
//!
//! A catalog scan stores the provider's season item for each season whose
//! matched episodes name exactly one, keyed by the season's collection id.

use super::*;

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

    async fn list_playback_items_for_entity(
        &self,
        entity_kind: MediaServerPlaybackEntityKind,
        entity_id: &str,
    ) -> AppResult<Vec<MediaServerPlaybackItem>> {
        Ok(self
            .items
            .lock()
            .expect("items")
            .iter()
            .filter(|item| item.entity_kind == entity_kind && item.entity_id == entity_id)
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
        external_url: None,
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
    }
}

struct Fixture {
    app: AppUseCase,
    connection: MediaServerConnection,
    mappings: Arc<StoredMappings>,
    server: Arc<CatalogServer>,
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
    let (app, _user) = bootstrap();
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
            .list_playback_items_for_entity(MediaServerPlaybackEntityKind::Episode, "ep-2-1")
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
