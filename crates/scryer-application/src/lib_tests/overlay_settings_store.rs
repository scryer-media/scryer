//! A poster overlay service whose store holds only the settings, the push
//! switches and the library switches, for tests that read whether posters
//! show lifecycle deletion dates, whether anything is pushed to, and which
//! library switches can be set.

use std::sync::Mutex;

use async_trait::async_trait;

use crate::AppResult;
use crate::overlays::*;

#[derive(Default)]
pub(crate) struct SettingsOnlyOverlayStore {
    pub(crate) settings: Mutex<PosterOverlaySettings>,
    pub(crate) settings_reads: std::sync::atomic::AtomicUsize,
    pub(crate) push_connections: Mutex<Vec<PosterPushConnection>>,
    pub(crate) push_connection_reads: std::sync::atomic::AtomicUsize,
    pub(crate) libraries: Mutex<Vec<PosterOverlayLibraryConfig>>,
    /// Templates `get_template` answers from.
    pub(crate) templates: Mutex<Vec<PosterOverlayTemplate>>,
    /// Titles and episodes with a file, per library.
    pub(crate) library_sizes: Mutex<std::collections::HashMap<String, (u64, u64)>>,
    /// Count statements read, so a test can tell which parts were read.
    pub(crate) count_reads: std::sync::atomic::AtomicUsize,
    /// What the episode master statements answer, and how often each ran.
    pub(crate) master_counts: Mutex<Vec<EpisodeMasterLibraryCounts>>,
    pub(crate) master_failures: Mutex<Vec<(String, String, i64)>>,
    pub(crate) master_walks: std::sync::atomic::AtomicUsize,
    pub(crate) master_failure_reads: std::sync::atomic::AtomicUsize,
    /// Ready masters of switched-on libraries, as serving reads them, and
    /// the episode ids each read of them asked for.
    pub(crate) ready_masters: Mutex<Vec<EpisodeMasterServed>>,
    pub(crate) ready_master_reads: Mutex<Vec<Vec<String>>>,
}

/// Overlay services over `store`, with an engine that is never called.
pub(crate) fn settings_only_overlays(
    store: std::sync::Arc<SettingsOnlyOverlayStore>,
) -> AppPosterOverlayServices {
    AppPosterOverlayServices::new(store, std::sync::Arc::new(UnusedOverlayEngine))
}

/// [`settings_only_overlays`] keeping episode masters through files that are
/// never called, so a test can read what masters were asked for.
pub(crate) fn settings_only_overlays_keeping_masters(
    store: std::sync::Arc<SettingsOnlyOverlayStore>,
) -> AppPosterOverlayServices {
    settings_only_overlays(store).with_episode_masters(std::sync::Arc::new(UnusedMasterFiles))
}

struct UnusedMasterFiles;

#[async_trait]
impl EpisodeMasterFiles for UnusedMasterFiles {
    async fn make_master(
        &self,
        _title_id: &str,
        _episode_id: &str,
        _source_url: &str,
    ) -> AppResult<EpisodeMasterMade> {
        panic!("no master is fetched in this test")
    }

    async fn read_master(
        &self,
        _title_id: &str,
        _episode_id: &str,
        _variant: EpisodeMasterVariant,
    ) -> AppResult<Option<Vec<u8>>> {
        Ok(None)
    }
}

/// [`settings_only_overlays`] able to push to `connections` through a
/// Jellyfin client that is never called.
pub(crate) fn settings_only_overlays_pushing(
    store: std::sync::Arc<SettingsOnlyOverlayStore>,
    connections: Vec<scryer_domain::MediaServerConnection>,
) -> AppPosterOverlayServices {
    settings_only_overlays(store).with_jellyfin(
        std::sync::Arc::new(ListedConnections(connections)),
        std::sync::Arc::new(UnusedJellyfin),
    )
}

/// An enabled Jellyfin connection with a key, which posters can be pushed to.
pub(crate) fn pushable_jellyfin(id: &str) -> scryer_domain::MediaServerConnection {
    let now = chrono::Utc::now();
    scryer_domain::MediaServerConnection {
        id: id.to_string(),
        provider: scryer_domain::MediaServerProvider::Jellyfin,
        display_name: "Fixture Jellyfin".into(),
        base_url: "http://jellyfin.fixture:8096".into(),
        external_url: None,
        enabled: true,
        login_enabled: false,
        linking_enabled: false,
        auto_add_enabled: false,
        default_app_permissions: Default::default(),
        default_library_grants: Vec::new(),
        machine_id: None,
        api_key: Some("fixture-key".into()),
        emby_server_id: None,
        emby_connect_enabled: false,
        silo_api_url: None,
        silo_server_id: None,
        path_mappings: Vec::new(),
        created_at: now,
        updated_at: now,
    }
}

struct ListedConnections(Vec<scryer_domain::MediaServerConnection>);

#[async_trait]
impl crate::MediaServerConnectionRepository for ListedConnections {
    async fn list(
        &self,
        _: Option<scryer_domain::MediaServerProvider>,
    ) -> AppResult<Vec<scryer_domain::MediaServerConnection>> {
        Ok(self.0.clone())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::MediaServerConnection>> {
        Ok(self
            .0
            .iter()
            .find(|connection| connection.id == id)
            .cloned())
    }

    async fn create(
        &self,
        _: scryer_domain::MediaServerConnection,
    ) -> AppResult<scryer_domain::MediaServerConnection> {
        unimplemented!("connections are fixed")
    }

    async fn update(
        &self,
        _: scryer_domain::MediaServerConnection,
    ) -> AppResult<scryer_domain::MediaServerConnection> {
        unimplemented!("connections are fixed")
    }

    async fn list_playback_items_for_entity(
        &self,
        _: scryer_domain::MediaServerPlaybackEntityKind,
        _: &str,
    ) -> AppResult<Vec<scryer_domain::MediaServerPlaybackItem>> {
        Ok(Vec::new())
    }

    async fn replace_playback_items_for_connection(
        &self,
        _: &str,
        _: Vec<scryer_domain::MediaServerPlaybackItem>,
    ) -> AppResult<()> {
        unimplemented!("connections are fixed")
    }

    async fn delete(&self, _: &str) -> AppResult<()> {
        unimplemented!("connections are fixed")
    }

    async fn has_external_accounts(&self, _: &str) -> AppResult<bool> {
        Ok(false)
    }

    async fn has_notification_channels(&self, _: &str) -> AppResult<bool> {
        Ok(false)
    }
}

struct UnusedJellyfin;

#[async_trait]
#[allow(unused_variables)]
impl PosterOverlayJellyfinClient for UnusedJellyfin {
    async fn primary_tags(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        item_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, Option<String>>> {
        unimplemented!("nothing is pushed")
    }

    async fn upload_primary(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<()> {
        unimplemented!("nothing is pushed")
    }

    async fn silo_existing(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        content_ids: &[String],
    ) -> AppResult<std::collections::HashSet<String>> {
        unimplemented!("nothing is pushed")
    }

    async fn silo_poster_thumbhash(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        content_id: &str,
    ) -> AppResult<Option<Option<String>>> {
        unimplemented!("nothing is pushed")
    }

    async fn silo_upload_poster(
        &self,
        connection: &scryer_domain::MediaServerConnection,
        content_id: &str,
        image: Vec<u8>,
    ) -> AppResult<Option<String>> {
        unimplemented!("nothing is pushed")
    }
}

#[async_trait]
#[allow(unused_variables)]
impl PosterOverlayRepository for SettingsOnlyOverlayStore {
    async fn get_settings(&self) -> AppResult<PosterOverlaySettings> {
        self.settings_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self.settings.lock().expect("settings").clone())
    }

    async fn save_settings(&self, settings: &PosterOverlaySettings) -> AppResult<()> {
        *self.settings.lock().expect("settings") = settings.clone();
        Ok(())
    }

    async fn list_library_configs(&self) -> AppResult<Vec<PosterOverlayLibraryConfig>> {
        Ok(self.libraries.lock().expect("libraries").clone())
    }

    async fn set_library_config(
        &self,
        library_id: &str,
        enabled: bool,
        episodes_enabled: bool,
        template_id: Option<&str>,
    ) -> AppResult<()> {
        let mut libraries = self.libraries.lock().expect("libraries");
        let library = libraries
            .iter_mut()
            .find(|library| library.library_id == library_id)
            .expect("only listed libraries are switched");
        library.enabled = enabled;
        library.episodes_enabled = episodes_enabled;
        library.template_id = template_id.map(str::to_string);
        Ok(())
    }

    async fn set_library_episode_template(
        &self,
        library_id: &str,
        template_id: Option<&str>,
    ) -> AppResult<()> {
        let mut libraries = self.libraries.lock().expect("libraries");
        let library = libraries
            .iter_mut()
            .find(|library| library.library_id == library_id)
            .expect("only listed libraries are switched");
        library.episode_template_id = template_id.map(str::to_string);
        Ok(())
    }

    async fn list_templates(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        unimplemented!("only settings are stored")
    }

    async fn get_template(&self, template_id: &str) -> AppResult<Option<PosterOverlayTemplate>> {
        Ok(self
            .templates
            .lock()
            .expect("templates")
            .iter()
            .find(|template| template.id == template_id)
            .cloned())
    }

    async fn save_template(&self, template: &PosterOverlayTemplate) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn delete_template(&self, template_id: &str) -> AppResult<bool> {
        unimplemented!("only settings are stored")
    }

    async fn load_inputs_many(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayInputs>> {
        unimplemented!("only settings are stored")
    }

    async fn list_enabled_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[String],
    ) -> AppResult<Vec<String>> {
        unimplemented!("only settings are stored")
    }

    async fn list_states(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayState>> {
        unimplemented!("only settings are stored")
    }

    async fn list_titles_to_unpresent(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        unimplemented!("only settings are stored")
    }

    async fn preview_posters(
        &self,
        facet: Option<&str>,
        title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>> {
        unimplemented!("only settings are stored")
    }

    async fn get_states(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayState>> {
        unimplemented!("only settings are stored")
    }

    async fn save_states(
        &self,
        states: &[PosterOverlayState],
        presented: &[(String, String)],
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn delete_states(&self, title_ids: &[String]) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn status_counts(&self) -> AppResult<PosterOverlayStatusCounts> {
        unimplemented!("only settings are stored")
    }

    async fn count_library_titles(&self, library_id: &str) -> AppResult<u64> {
        self.count_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .library_sizes
            .lock()
            .expect("library sizes")
            .get(library_id)
            .map_or(0, |(titles, _)| *titles))
    }

    async fn load_episode_media_facts(
        &self,
        title_id: &str,
    ) -> AppResult<std::collections::HashMap<String, Vec<OverlayMediaFacts>>> {
        unimplemented!("only settings are stored")
    }

    async fn count_library_episodes_with_file(&self, library_id: &str) -> AppResult<u64> {
        self.count_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .library_sizes
            .lock()
            .expect("library sizes")
            .get(library_id)
            .map_or(0, |(_, episodes)| *episodes))
    }

    async fn episode_master_counts(&self) -> AppResult<Vec<EpisodeMasterLibraryCounts>> {
        self.master_walks
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self.master_counts.lock().expect("master counts").clone())
    }

    async fn episode_master_failure_reasons(&self) -> AppResult<Vec<(String, String, i64)>> {
        self.master_failure_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .master_failures
            .lock()
            .expect("master failures")
            .clone())
    }

    async fn ready_episode_masters(
        &self,
        episode_ids: &[String],
    ) -> AppResult<Vec<EpisodeMasterServed>> {
        self.ready_master_reads
            .lock()
            .expect("ready master reads")
            .push(episode_ids.to_vec());
        Ok(self
            .ready_masters
            .lock()
            .expect("ready masters")
            .iter()
            .filter(|master| episode_ids.contains(&master.episode_id))
            .cloned()
            .collect())
    }

    async fn list_push_connections(&self) -> AppResult<Vec<PosterPushConnection>> {
        self.push_connection_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .push_connections
            .lock()
            .expect("push connections")
            .clone())
    }

    async fn set_push_connection(&self, connection_id: &str, enabled: bool) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn set_push_format(&self, connection_id: &str, format: PushImageFormat) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn push_counts(&self) -> AppResult<Vec<PosterPushConnectionCounts>> {
        unimplemented!("only settings are stored")
    }

    async fn list_push_states_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<PosterPushState>> {
        unimplemented!("only settings are stored")
    }

    async fn write_push_states(
        &self,
        saved: &[PosterPushState],
        deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn list_inactive_push_states(
        &self,
        after: Option<(&str, &str, &str)>,
        limit: usize,
    ) -> AppResult<Vec<PosterPushState>> {
        unimplemented!("only settings are stored")
    }

    async fn active_output_hash(&self, title_id: &str) -> AppResult<Option<String>> {
        unimplemented!("only settings are stored")
    }

    async fn restore_presented_poster_versions(
        &self,
        titles: &[(String, String)],
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }
}

pub(crate) struct UnusedOverlayEngine;

#[async_trait]
#[allow(unused_variables)]
impl PosterOverlayEngine for UnusedOverlayEngine {
    async fn fetch_source(&self, source_url: &str) -> AppResult<Vec<u8>> {
        unimplemented!("no poster is rendered")
    }

    async fn read_original(&self, title_id: &str) -> AppResult<Option<Vec<u8>>> {
        unimplemented!("no poster is rendered")
    }

    async fn store_original(&self, title_id: &str, fetched: Vec<u8>) -> AppResult<StoredOriginal> {
        unimplemented!("no poster is rendered")
    }

    async fn encode_original(
        &self,
        master: Vec<u8>,
        format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        unimplemented!("no poster is rendered")
    }

    async fn render(
        &self,
        request: PosterOverlayRenderRequest,
    ) -> AppResult<PosterOverlayRendered> {
        unimplemented!("no poster is rendered")
    }

    async fn compose_push(&self, request: PushComposeRequest) -> AppResult<PushPixels> {
        unimplemented!("no poster is rendered")
    }

    async fn encode_push(
        &self,
        pixels: PushPixels,
        format: PushImageFormat,
        change_key: &str,
    ) -> AppResult<Vec<u8>> {
        unimplemented!("no poster is rendered")
    }

    async fn write_outputs(
        &self,
        title_id: &str,
        variants: Vec<(PosterOverlayVariant, Vec<u8>)>,
    ) -> AppResult<()> {
        unimplemented!("no poster is rendered")
    }

    async fn read_output(
        &self,
        title_id: &str,
        variant: PosterOverlayVariant,
    ) -> AppResult<Option<Vec<u8>>> {
        unimplemented!("no poster is rendered")
    }

    async fn remove_outputs(&self, title_id: &str) -> AppResult<()> {
        unimplemented!("no poster is rendered")
    }

    async fn remove_master(&self, title_id: &str) -> AppResult<()> {
        unimplemented!("no poster is rendered")
    }

    fn has_marker(&self, bytes: &[u8]) -> bool {
        unimplemented!("no poster is rendered")
    }

    async fn render_preview(&self, request: PosterOverlayPreviewRequest) -> AppResult<Vec<u8>> {
        unimplemented!("no poster is rendered")
    }

    fn validate_template(&self, svg: &str) -> AppResult<()> {
        unimplemented!("no poster is rendered")
    }

    fn builtin_template(&self) -> &'static str {
        unimplemented!("no poster is rendered")
    }

    fn countdown_style_template(
        &self,
        _style: crate::overlays::PosterCountdownStyle,
    ) -> &'static str {
        ""
    }

    fn countdown_template(&self) -> std::sync::Arc<str> {
        unimplemented!("no poster is rendered")
    }

    fn set_countdown_template(&self, _svg: Option<&str>) {}
}
