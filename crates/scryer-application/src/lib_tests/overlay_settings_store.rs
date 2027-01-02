//! A poster overlay service whose store holds only the settings, the push
//! switches and the library switches, for tests that read whether posters
//! show lifecycle deletion dates, whether anything is pushed to, and which
//! library switches can be set.

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::AppResult;
use crate::overlays::*;
use scryer_domain::MediaFacet;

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
    /// Lists mirrored into Plex, and each provider's block.
    pub(crate) plex_lists: Mutex<Vec<PlexCollectionList>>,
    pub(crate) plex_slots: Mutex<Vec<(String, i64)>>,
    /// Every batch of list positions written, in order.
    pub(crate) plex_position_writes: Mutex<Vec<Vec<(String, i64)>>>,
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

/// The SVG [`UnusedOverlayEngine`] ships its default poster template with.
pub(crate) const SHIPPED_POSTER_SVG: &str = "<svg id=\"shipped-poster\"/>";

/// The SVG [`ShippedMasterFiles`] ships its default episode template with.
pub(crate) const SHIPPED_EPISODE_SVG: &str = "<svg id=\"shipped-episode\"/>";

/// Overlay services that draw episode overlays with a shipped default
/// episode template, and fetch and draw nothing.
pub(crate) fn settings_only_overlays_shipping_episodes(
    store: std::sync::Arc<SettingsOnlyOverlayStore>,
) -> AppPosterOverlayServices {
    settings_only_overlays(store).with_episode_masters(std::sync::Arc::new(ShippedMasterFiles))
}

struct UnusedMasterFiles;

/// Master files that ship [`SHIPPED_EPISODE_SVG`] and hold no master.
struct ShippedMasterFiles;

#[async_trait]
impl EpisodeMasterFiles for ShippedMasterFiles {
    async fn make_master(
        &self,
        title_id: &str,
        episode_id: &str,
        source_url: &str,
    ) -> AppResult<EpisodeMasterMade> {
        UnusedMasterFiles
            .make_master(title_id, episode_id, source_url)
            .await
    }

    async fn read_master(
        &self,
        _title_id: &str,
        _episode_id: &str,
        _variant: EpisodeMasterVariant,
    ) -> AppResult<Option<Vec<u8>>> {
        Ok(None)
    }

    fn overlay_template(&self) -> Option<&'static str> {
        Some(SHIPPED_EPISODE_SVG)
    }

    async fn render_overlay(
        &self,
        title_id: &str,
        episode_id: &str,
        template_svg: &str,
        countdown_svg: &str,
        values: std::collections::BTreeMap<&'static str, String>,
        input_hash: &str,
    ) -> AppResult<EpisodeMasterImage> {
        UnusedMasterFiles
            .render_overlay(
                title_id,
                episode_id,
                template_svg,
                countdown_svg,
                values,
                input_hash,
            )
            .await
    }

    fn sweep(&self, title_ids: Option<Vec<String>>) -> Box<dyn EpisodeMasterSweep> {
        UnusedMasterFiles.sweep(title_ids)
    }

    async fn remove_master_files(&self, files: Vec<EpisodeMasterFileRef>) -> EpisodeMasterRemoval {
        UnusedMasterFiles.remove_master_files(files).await
    }
}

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

    fn overlay_template(&self) -> Option<&'static str> {
        None
    }

    async fn render_overlay(
        &self,
        _title_id: &str,
        _episode_id: &str,
        _template_svg: &str,
        _countdown_svg: &str,
        _values: std::collections::BTreeMap<&'static str, String>,
        _input_hash: &str,
    ) -> AppResult<EpisodeMasterImage> {
        Err(crate::AppError::Repository(
            "episode overlays are not drawn here".into(),
        ))
    }

    fn sweep(&self, _title_ids: Option<Vec<String>>) -> Box<dyn EpisodeMasterSweep> {
        Box::new(NothingToSweep)
    }

    async fn remove_master_files(&self, _files: Vec<EpisodeMasterFileRef>) -> EpisodeMasterRemoval {
        EpisodeMasterRemoval::default()
    }
}

/// The sweep of a store that keeps no master files.
struct NothingToSweep;

#[async_trait]
impl EpisodeMasterSweep for NothingToSweep {
    async fn next_batch(&mut self, _: usize) -> AppResult<Option<EpisodeMasterListing>> {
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

    async fn list_playback_items_for_entities(
        &self,
        _: &[(scryer_domain::MediaServerPlaybackEntityKind, String)],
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
        // No library has overlays unless a test lists one.
        Ok(self.libraries.lock().expect("libraries").clone())
    }

    async fn set_library_config(&self, update: &PosterOverlayLibraryUpdate<'_>) -> AppResult<()> {
        let mut libraries = self.libraries.lock().expect("libraries");
        let library = libraries
            .iter_mut()
            .find(|library| library.library_id == update.library_id)
            .expect("only listed libraries are switched");
        library.enabled = update.enabled;
        library.episodes_enabled = update.episodes_enabled;
        library.template_id = update.template_id.map(str::to_string);
        if let Some(chosen) = update.episode_template_id {
            library.episode_template_id = chosen.map(str::to_string);
        }
        Ok(())
    }

    async fn list_templates(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        unimplemented!("only settings are stored")
    }

    async fn list_template_countdown_styles(
        &self,
    ) -> AppResult<Vec<(String, OverlayTemplateShape, PosterCountdownStyle)>> {
        Ok(self
            .templates
            .lock()
            .expect("templates")
            .iter()
            .map(|template| {
                (
                    template.id.clone(),
                    template.shape,
                    template.countdown_style,
                )
            })
            .collect())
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
        let mut templates = self.templates.lock().expect("templates");
        templates.retain(|kept| kept.id != template.id);
        templates.push(template.clone());
        Ok(())
    }

    async fn delete_template(&self, template_id: &str) -> AppResult<bool> {
        let mut templates = self.templates.lock().expect("templates");
        let before = templates.len();
        templates.retain(|kept| kept.id != template_id);
        Ok(templates.len() != before)
    }

    async fn load_inputs_many(&self, title_ids: &[String]) -> AppResult<Vec<PosterOverlayInputs>> {
        unimplemented!("only settings are stored")
    }

    async fn has_unreadable_facets(&self) -> AppResult<bool> {
        Ok(false)
    }

    async fn list_enabled_title_ids(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
        excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        // No title is in a library with overlays on.
        Ok(Vec::new())
    }

    async fn list_states(
        &self,
        after_title_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<PosterOverlayState>> {
        Ok(Vec::new())
    }

    async fn list_titles_to_unpresent(
        &self,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<(String, String)>> {
        // No title has an overlay, so none is left to take off.
        Ok(Vec::new())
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
        Ok(PosterOverlayStatusCounts::default())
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
        _frozen_facets: &[MediaFacet],
    ) -> AppResult<Vec<PosterPushState>> {
        Ok(Vec::new())
    }

    async fn active_output_hash(
        &self,
        _title_id: &str,
        _presented_url: Option<&str>,
    ) -> AppResult<Option<String>> {
        unimplemented!("only settings are stored")
    }

    async fn restore_presented_poster_versions(
        &self,
        titles: &[(String, String)],
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn list_template_summaries(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        unimplemented!("only settings are stored")
    }

    async fn get_template_svgs(
        &self,
        _template_ids: &[String],
    ) -> AppResult<HashMap<String, String>> {
        unimplemented!("only settings are stored")
    }

    async fn get_template_drawings(
        &self,
        template_ids: &[String],
    ) -> AppResult<HashMap<String, crate::overlays::StoredTemplateDrawing>> {
        Ok(self
            .templates
            .lock()
            .expect("templates")
            .iter()
            .filter(|template| template_ids.contains(&template.id))
            .map(|template| {
                (
                    template.id.clone(),
                    crate::overlays::StoredTemplateDrawing {
                        svg: template.svg.clone(),
                        countdown_style: template.countdown_style,
                    },
                )
            })
            .collect())
    }

    async fn load_inputs(&self, _title_id: &str) -> AppResult<Option<PosterOverlayInputs>> {
        unimplemented!("only settings are stored")
    }

    async fn load_badge_inputs_many(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<PosterOverlayInputs>> {
        unimplemented!("only settings are stored")
    }

    async fn list_countdown_only_title_ids(
        &self,
        _library_id: Option<&str>,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        // No title carries a countdown alone.
        Ok(Vec::new())
    }

    async fn list_countdown_served_title_ids(
        &self,
        _library_id: &str,
        _after_title_id: Option<&str>,
        _limit: usize,
        _excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    async fn list_countdown_episode_title_ids(
        &self,
        _library_id: &str,
        _after_title_id: Option<&str>,
        _limit: usize,
        _excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    async fn list_frozen_countdown_title_ids(
        &self,
        _frozen_facets: &[MediaFacet],
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    async fn list_countdown_pushed_title_ids(
        &self,
        _library_id: &str,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    async fn preview_library_posters(
        &self,
        _facet: Option<&str>,
        _title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<PosterOverlayPreviewPoster>> {
        unimplemented!("only settings are stored")
    }

    async fn preview_episode_masters(
        &self,
        _facet: Option<&str>,
        _episode_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<EpisodePreviewMaster>> {
        unimplemented!("only settings are stored")
    }

    async fn list_purgeable_title_ids(
        &self,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        unimplemented!("only settings are stored")
    }

    async fn purge_marked_states(&self, _title_ids: &[String]) -> AppResult<Vec<String>> {
        unimplemented!("only settings are stored")
    }

    async fn list_marked_countdown_overlays(
        &self,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        unimplemented!("only settings are stored")
    }

    async fn clear_marked_countdown_overlays(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<String>> {
        unimplemented!("only settings are stored")
    }

    async fn list_episode_master_title_ids(
        &self,
        _after_title_id: Option<&str>,
        _limit: usize,
        _excluded_facets: &[MediaFacet],
        _library_id: Option<&str>,
    ) -> AppResult<Vec<String>> {
        unimplemented!("only settings are stored")
    }

    async fn list_due_episode_master_retries(
        &self,
        _after: Option<&(DateTime<Utc>, String)>,
        _excluded_facets: &[MediaFacet],
        _now: DateTime<Utc>,
        _limit: usize,
    ) -> AppResult<Vec<EpisodeMasterDueRetry>> {
        Ok(Vec::new())
    }

    async fn list_episode_master_candidates(
        &self,
        _title_ids: &[String],
        _excluded_facets: &[MediaFacet],
        _now: DateTime<Utc>,
        _limit: usize,
    ) -> AppResult<Vec<EpisodeMasterCandidate>> {
        unimplemented!("only settings are stored")
    }

    async fn save_episode_master_fetches(&self, _fetches: &[EpisodeMasterFetch]) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn remove_episode_masters_without_file(
        &self,
        _title_ids: &[String],
        _excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<(String, String)>> {
        unimplemented!("only settings are stored")
    }

    async fn episode_master_titles_ignoring_case(
        &self,
        _episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        unimplemented!("only settings are stored")
    }

    async fn list_episode_overlay_candidates(
        &self,
        _title_ids: &[String],
        _excluded_facets: &[MediaFacet],
    ) -> AppResult<Vec<EpisodeOverlayCandidate>> {
        unimplemented!("only settings are stored")
    }

    async fn list_episode_overlay_title_ids(
        &self,
        _library_id: Option<&str>,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    async fn load_episode_media_facts_for_titles(
        &self,
        _title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<OverlayMediaFacts>>> {
        unimplemented!("only settings are stored")
    }

    async fn save_episode_overlay_renders(
        &self,
        _renders: &[EpisodeOverlayRender],
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn list_purgeable_episode_masters(
        &self,
        _after_episode_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        unimplemented!("only settings are stored")
    }

    async fn purge_marked_episode_masters(
        &self,
        _episode_ids: &[String],
    ) -> AppResult<Vec<(String, String)>> {
        unimplemented!("only settings are stored")
    }

    async fn list_push_states_for_connection(
        &self,
        _connection_id: &str,
        _after: Option<(&str, &str)>,
        _limit: usize,
    ) -> AppResult<Vec<PosterPushState>> {
        unimplemented!("only settings are stored")
    }

    async fn list_item_states_for_titles(
        &self,
        _title_ids: &[String],
    ) -> AppResult<Vec<ItemArtworkState>> {
        unimplemented!("only settings are stored")
    }

    async fn write_item_states(
        &self,
        _saved: &[ItemArtworkState],
        _deleted: &[(String, ItemArtworkKind, String)],
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn list_item_state_title_ids(
        &self,
        _library_id: Option<&str>,
        _after_title_id: Option<&str>,
        _limit: usize,
    ) -> AppResult<Vec<String>> {
        Ok(Vec::new())
    }

    async fn list_item_states_for_connection(
        &self,
        _connection_id: &str,
        _after: Option<(ItemArtworkKind, &str)>,
        _limit: usize,
    ) -> AppResult<Vec<ItemArtworkState>> {
        unimplemented!("only settings are stored")
    }

    async fn item_badge_counts(&self) -> AppResult<Vec<ItemBadgeCounts>> {
        unimplemented!("only settings are stored")
    }

    async fn list_plex_collection_lists(&self) -> AppResult<Vec<PlexCollectionList>> {
        Ok(self.plex_lists.lock().expect("plex lists").clone())
    }

    async fn set_plex_collection_list(
        &self,
        _subscription_id: &str,
        _enabled: bool,
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn list_plex_collection_members_for_connections(
        &self,
        _connection_ids: &[String],
    ) -> AppResult<Vec<PlexCollectionMember>> {
        unimplemented!("only settings are stored")
    }

    async fn plex_collection_member_summaries(
        &self,
        _subscription_ids: &[String],
    ) -> AppResult<HashMap<String, PlexCollectionMemberSummary>> {
        Ok(HashMap::new())
    }

    async fn write_plex_collection_members(
        &self,
        _saved: &[PlexCollectionMember],
        _deleted: &[(String, String, String)],
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn set_plex_collection_poster(
        &self,
        _subscription_id: &str,
        _enabled: bool,
        _background: Option<&str>,
        _text: Option<&str>,
        _logo: LogoChoice,
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn set_plex_collection_list_position(
        &self,
        _subscription_id: &str,
        _position: Option<i64>,
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn set_plex_collection_list_positions(
        &self,
        positions: &[(String, i64)],
    ) -> AppResult<()> {
        self.plex_position_writes
            .lock()
            .expect("position writes")
            .push(positions.to_vec());
        let mut lists = self.plex_lists.lock().expect("plex lists");
        for (subscription_id, position) in positions {
            if let Some(list) = lists
                .iter_mut()
                .find(|list| &list.subscription_id == subscription_id)
            {
                list.position = Some(*position);
            }
        }
        Ok(())
    }

    async fn list_plex_collection_slots(&self) -> AppResult<Vec<(String, i64)>> {
        Ok(self.plex_slots.lock().expect("plex slots").clone())
    }

    async fn replace_plex_collection_slots(&self, _slots: &[(String, i64)]) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn list_plex_collection_titles(&self) -> AppResult<Vec<PlexCollectionTitle>> {
        Ok(Vec::new())
    }

    async fn write_plex_collection_titles(
        &self,
        _saved: &[PlexCollectionTitle],
        _deleted: &[(String, String, String)],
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
        Ok(())
    }

    fn shipped_poster_template(&self) -> &'static str {
        SHIPPED_POSTER_SVG
    }

    fn countdown_style_template(
        &self,
        style: crate::overlays::PosterCountdownStyle,
    ) -> &'static str {
        use crate::overlays::PosterCountdownStyle as Style;
        match style {
            Style::CornerRibbon => "<svg id=\"corner-ribbon\"/>",
            Style::CornerRibbonLeft => "<svg id=\"corner-ribbon-left\"/>",
            Style::Flag => "<svg id=\"flag\"/>",
            Style::Bookmark => "<svg id=\"bookmark\"/>",
            Style::Badge => "<svg id=\"badge\"/>",
        }
    }

    fn landscape_countdown_template(&self, style: PosterCountdownStyle) -> &'static str {
        use PosterCountdownStyle as Style;
        match style {
            Style::CornerRibbon => "<svg id=\"landscape-band\"/>",
            Style::CornerRibbonLeft => "<svg id=\"landscape-corner-ribbon-left\"/>",
            Style::Flag => "<svg id=\"landscape-flag\"/>",
            Style::Bookmark => "<svg id=\"landscape-bookmark\"/>",
            Style::Badge => "<svg id=\"landscape-badge\"/>",
        }
    }

    async fn render_preview_still(&self, _still: Vec<u8>) -> AppResult<Vec<u8>> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn render_thumbnails(
        &self,
        _templates: Vec<PosterOverlayThumbnailRequest>,
    ) -> AppResult<Vec<AppResult<Vec<u8>>>> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn store_collection_logo(
        &self,
        _subscription_id: &str,
        _bytes: Vec<u8>,
    ) -> AppResult<()> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn read_collection_logo(&self, _subscription_id: &str) -> AppResult<Option<Vec<u8>>> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn collection_logo_ids(&self) -> AppResult<std::collections::HashSet<String>> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn render_collection_poster(
        &self,
        _request: CollectionPosterRequest,
        _format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn read_item_original(
        &self,
        _connection_id: &str,
        _kind: ItemArtworkKind,
        _entity_id: &str,
    ) -> AppResult<Option<Vec<u8>>> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn store_item_original(
        &self,
        _connection_id: &str,
        _kind: ItemArtworkKind,
        _entity_id: &str,
        _bytes: Vec<u8>,
    ) -> AppResult<()> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn remove_item_original(
        &self,
        _connection_id: &str,
        _kind: ItemArtworkKind,
        _entity_id: &str,
    ) -> AppResult<()> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn remove_connection_captures(&self, _connection_id: &str) -> AppResult<()> {
        unimplemented!("nothing is drawn in this test")
    }

    async fn render_item_badge(
        &self,
        _request: ItemBadgeRenderRequest,
        _format: PushImageFormat,
    ) -> AppResult<Vec<u8>> {
        unimplemented!("nothing is drawn in this test")
    }
}

fn poster_template(id: &str, countdown_style: PosterCountdownStyle) -> PosterOverlayTemplate {
    let now = Utc::now();
    let svg = "<svg/>";
    PosterOverlayTemplate {
        id: id.into(),
        name: format!("Fixture {id}"),
        svg: svg.into(),
        content_hash: template_digest(svg),
        shape: OverlayTemplateShape::Poster,
        countdown_style,
        created_at: now,
        updated_at: now,
    }
}

fn style_svg(style: PosterCountdownStyle) -> &'static str {
    UnusedOverlayEngine.countdown_style_template(style)
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn each_poster_template_draws_its_own_countdown_and_the_default_for_none() {
    let store = std::sync::Arc::new(SettingsOnlyOverlayStore::default());
    let overlays = settings_only_overlays(store.clone());

    // Before the default is stored, it draws the countdown it ships with.
    *store.templates.lock().expect("templates") =
        vec![poster_template("flagged", PosterCountdownStyle::Flag)];
    let countdowns = overlays.countdowns().await.expect("resolved");
    assert_eq!(
        countdowns.for_template(None).svg.as_ref(),
        style_svg(DEFAULT_COUNTDOWN_STYLE)
    );

    *store.templates.lock().expect("templates") = vec![
        poster_template("flagged", PosterCountdownStyle::Flag),
        poster_template("ribboned", PosterCountdownStyle::CornerRibbon),
        poster_template(DEFAULT_POSTER_TEMPLATE_ID, PosterCountdownStyle::Badge),
    ];
    let countdowns = overlays.countdowns().await.expect("resolved");
    let svg = |id: Option<&str>| countdowns.for_template(id).svg.to_string();
    assert_eq!(svg(Some("flagged")), style_svg(PosterCountdownStyle::Flag));
    assert_eq!(
        svg(Some("ribboned")),
        style_svg(PosterCountdownStyle::CornerRibbon)
    );
    // A library that chooses none, or one that is gone, draws the default
    // poster template's style.
    assert_eq!(svg(None), style_svg(PosterCountdownStyle::Badge));
    assert_eq!(svg(Some("gone")), style_svg(PosterCountdownStyle::Badge));
    // Each countdown keys the copies drawn with it apart from the others.
    assert_ne!(
        countdowns.for_template(Some("flagged")).version,
        countdowns.for_template(None).version
    );
}

async fn save_poster_template(
    app: &crate::AppUseCase,
    user: &scryer_domain::User,
    template_id: Option<&str>,
    countdown_style: Option<PosterCountdownStyle>,
) -> PosterOverlayTemplate {
    app.save_poster_overlay_template(
        user,
        template_id,
        "Fixture",
        "<svg/>",
        None,
        countdown_style,
    )
    .await
    .expect("template saved")
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_saved_poster_template_keeps_its_countdown_unless_another_is_chosen() {
    let (app, user) = super::bootstrap();
    let store = std::sync::Arc::new(SettingsOnlyOverlayStore::default());
    let overlays = settings_only_overlays(store.clone());
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));

    let created = save_poster_template(&app, &user, None, None).await;
    assert_eq!(created.countdown_style, PosterCountdownStyle::default());
    let flagged = save_poster_template(
        &app,
        &user,
        Some(&created.id),
        Some(PosterCountdownStyle::Flag),
    )
    .await;
    assert_eq!(flagged.countdown_style, PosterCountdownStyle::Flag);
    let saved_again = save_poster_template(&app, &user, Some(&created.id), None).await;
    assert_eq!(saved_again.countdown_style, PosterCountdownStyle::Flag);
}

async fn save_episode_template(
    app: &crate::AppUseCase,
    user: &scryer_domain::User,
    template_id: Option<&str>,
    svg: &str,
    countdown_style: Option<PosterCountdownStyle>,
) -> PosterOverlayTemplate {
    app.save_poster_overlay_template(
        user,
        template_id,
        "Fixture",
        svg,
        Some(OverlayTemplateShape::Episode),
        countdown_style,
    )
    .await
    .expect("template saved")
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn an_episode_template_keeps_its_countdown_unless_another_is_chosen() {
    let (app, user) = super::bootstrap();
    let store = std::sync::Arc::new(SettingsOnlyOverlayStore::default());
    let overlays = settings_only_overlays(store.clone());
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));

    let created = save_episode_template(&app, &user, None, "<svg/>", None).await;
    assert_eq!(created.countdown_style, DEFAULT_COUNTDOWN_STYLE);
    assert!(!created.is_default());
    let flagged = save_episode_template(
        &app,
        &user,
        Some(&created.id),
        "<svg/>",
        Some(PosterCountdownStyle::Flag),
    )
    .await;
    assert_eq!(flagged.countdown_style, PosterCountdownStyle::Flag);
    let saved_again = save_episode_template(&app, &user, Some(&created.id), "<svg/>", None).await;
    assert_eq!(saved_again.countdown_style, PosterCountdownStyle::Flag);
}

fn stored_templates(store: &SettingsOnlyOverlayStore) -> Vec<PosterOverlayTemplate> {
    store.templates.lock().expect("templates").clone()
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn each_default_template_is_stored_once_as_it_ships() {
    let store = std::sync::Arc::new(SettingsOnlyOverlayStore::default());
    let overlays = settings_only_overlays_shipping_episodes(store.clone());

    assert_eq!(
        overlays.ensure_default_templates().await.expect("seeded"),
        2
    );
    let mut stored = stored_templates(&store);
    stored.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(stored.len(), 2, "exactly one default of each shape");
    for (default, shape, svg) in [
        (
            &stored[0],
            OverlayTemplateShape::Episode,
            SHIPPED_EPISODE_SVG,
        ),
        (&stored[1], OverlayTemplateShape::Poster, SHIPPED_POSTER_SVG),
    ] {
        assert!(default.is_default());
        assert_eq!(default.id, shape.default_template_id());
        assert_eq!(default.name, shape.default_template_name());
        assert_eq!(default.shape, shape);
        assert_eq!(default.svg, svg);
        assert_eq!(default.content_hash, template_digest(svg));
        assert_eq!(default.countdown_style, DEFAULT_COUNTDOWN_STYLE);
    }

    // Once stored, a later start writes nothing, and edits stay.
    let edited = stored
        .iter()
        .map(|default| PosterOverlayTemplate {
            svg: "<svg id=\"edited\"/>".into(),
            countdown_style: PosterCountdownStyle::Badge,
            ..default.clone()
        })
        .collect::<Vec<_>>();
    *store.templates.lock().expect("templates") = edited.clone();
    assert_eq!(
        overlays.ensure_default_templates().await.expect("checked"),
        0
    );
    assert_eq!(stored_templates(&store), edited);

    // Where no episode overlay is drawn, only the poster default is stored.
    let bare = std::sync::Arc::new(SettingsOnlyOverlayStore::default());
    assert_eq!(
        settings_only_overlays(bare.clone())
            .ensure_default_templates()
            .await
            .expect("checked"),
        1
    );
    let stored = stored_templates(&bare);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].id, DEFAULT_POSTER_TEMPLATE_ID);
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn a_default_template_is_edited_and_started_again_but_never_deleted() {
    let (app, user) = super::bootstrap();
    let store = std::sync::Arc::new(SettingsOnlyOverlayStore::default());
    let overlays = settings_only_overlays_shipping_episodes(store.clone());
    overlays.ensure_default_templates().await.expect("seeded");
    let app = app.with_test_overrides(|services| services.with_poster_overlays(Some(overlays)));

    for (shape, shipped_svg) in [
        (OverlayTemplateShape::Poster, SHIPPED_POSTER_SVG),
        (OverlayTemplateShape::Episode, SHIPPED_EPISODE_SVG),
    ] {
        let id = shape.default_template_id();
        let save = |svg: &'static str, style| {
            app.save_poster_overlay_template(&user, Some(id), "Mine", svg, Some(shape), Some(style))
        };
        let edited = save("<svg id=\"edited\"/>", PosterCountdownStyle::Bookmark)
            .await
            .expect("edited");
        assert!(edited.is_default());
        assert_eq!(edited.name, "Mine");
        assert_eq!(edited.svg, "<svg id=\"edited\"/>");
        assert_eq!(edited.countdown_style, PosterCountdownStyle::Bookmark);

        // Starting it again saves the shipped SVG and countdown, as the
        // editor sends them.
        let shipped = app
            .poster_overlay_shipped_template(&user, shape)
            .await
            .expect("read")
            .expect("shipped");
        assert_eq!(shipped, shipped_svg);
        let restored = save(shipped, DEFAULT_COUNTDOWN_STYLE)
            .await
            .expect("restored");
        assert_eq!(restored.svg, shipped_svg);
        assert_eq!(restored.countdown_style, DEFAULT_COUNTDOWN_STYLE);

        let error = app
            .delete_poster_overlay_template(&user, id)
            .await
            .expect_err("the default stays");
        assert_eq!(
            error.validation_reason(),
            Some(reasons::OverlayReason::TemplateDefaultUndeletable.code())
        );
        assert!(
            stored_templates(&store)
                .iter()
                .any(|template| template.id == id)
        );
    }
}

#[cfg_attr(unit_test_group = "2", tokio::test)]
async fn each_episode_template_draws_its_own_landscape_countdown_and_the_default_for_none() {
    let store = std::sync::Arc::new(SettingsOnlyOverlayStore::default());
    let episode = |id: &str, style| PosterOverlayTemplate {
        shape: OverlayTemplateShape::Episode,
        ..poster_template(id, style)
    };
    let landscape = |style| UnusedOverlayEngine.landscape_countdown_template(style);
    let overlays = settings_only_overlays(store.clone());

    // Before the default is stored, it draws the countdown it ships with.
    *store.templates.lock().expect("templates") =
        vec![episode("flagged", PosterCountdownStyle::Flag)];
    let countdowns = overlays.countdowns().await.expect("resolved");
    assert_eq!(
        countdowns.for_episode_template(None).svg.as_ref(),
        landscape(DEFAULT_COUNTDOWN_STYLE)
    );

    *store.templates.lock().expect("templates") = vec![
        episode("flagged", PosterCountdownStyle::Flag),
        episode(DEFAULT_EPISODE_TEMPLATE_ID, PosterCountdownStyle::Badge),
        poster_template("poster-bookmark", PosterCountdownStyle::Bookmark),
    ];
    let countdowns = overlays.countdowns().await.expect("resolved");
    let svg = |id: Option<&str>| countdowns.for_episode_template(id).svg.to_string();
    assert_eq!(svg(Some("flagged")), landscape(PosterCountdownStyle::Flag));
    // A library that chooses none, or one that is gone, draws the default
    // episode template's style.
    assert_eq!(svg(None), landscape(PosterCountdownStyle::Badge));
    assert_eq!(svg(Some("gone")), landscape(PosterCountdownStyle::Badge));
    // Poster templates keep to posters.
    assert_eq!(
        countdowns
            .for_template(Some("poster-bookmark"))
            .svg
            .as_ref(),
        style_svg(PosterCountdownStyle::Bookmark)
    );
    assert_eq!(
        svg(Some("poster-bookmark")),
        landscape(PosterCountdownStyle::Badge)
    );
    assert_ne!(
        countdowns.for_episode_template(Some("flagged")).version,
        countdowns.for_episode_template(None).version
    );
}
