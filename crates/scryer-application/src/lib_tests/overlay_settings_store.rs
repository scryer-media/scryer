//! A poster overlay service whose store holds only the settings, for tests
//! that read whether posters show lifecycle deletion dates.

use std::sync::Mutex;

use async_trait::async_trait;

use crate::AppResult;
use crate::overlays::*;

#[derive(Default)]
pub(crate) struct SettingsOnlyOverlayStore {
    pub(crate) settings: Mutex<PosterOverlaySettings>,
    pub(crate) settings_reads: std::sync::atomic::AtomicUsize,
}

/// Overlay services over `store`, with an engine that is never called.
pub(crate) fn settings_only_overlays(
    store: std::sync::Arc<SettingsOnlyOverlayStore>,
) -> AppPosterOverlayServices {
    AppPosterOverlayServices::new(store, std::sync::Arc::new(UnusedOverlayEngine))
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
        unimplemented!("only settings are stored")
    }

    async fn set_library_config(
        &self,
        library_id: &str,
        enabled: bool,
        template_id: Option<&str>,
    ) -> AppResult<()> {
        unimplemented!("only settings are stored")
    }

    async fn list_templates(&self) -> AppResult<Vec<PosterOverlayTemplate>> {
        unimplemented!("only settings are stored")
    }

    async fn get_template(&self, template_id: &str) -> AppResult<Option<PosterOverlayTemplate>> {
        unimplemented!("only settings are stored")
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

    async fn list_enabled_library_title_ids(
        &self,
        library_id: &str,
        after: Option<(&str, &str)>,
        limit: usize,
        excluded_facets: &[String],
    ) -> AppResult<Vec<(String, String)>> {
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

    async fn list_push_connections(&self) -> AppResult<Vec<PosterPushConnection>> {
        unimplemented!("only settings are stored")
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

    async fn store_original(&self, title_id: &str, bytes: Vec<u8>) -> AppResult<String> {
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
        rendered: &PosterOverlayRendered,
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

    fn countdown_template(&self) -> &'static str {
        unimplemented!("no poster is rendered")
    }
}
