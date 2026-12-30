//! Guards and search behaviour for the library-scoped Manage Subtitles
//! permission.
//!
//! Every guard is exercised with the same four actors — a view-only user, a
//! Manage Subtitles holder, a Manage Titles holder (allowed only because Manage
//! Titles shadows Manage Subtitles), and a catalog administrator (allowed only
//! through the app-permission library override) — plus a cross-library case
//! where the grant is on one library and the file is in another.

use super::*;

use crate::subtitles::orchestration::SubtitleSearchStatus;
use crate::subtitles::provider::{SubtitleFile, SubtitleQuery};
use scryer_domain::{
    ExternalSubtitleSourceKind, LibraryPermissionMask, PluginHostBindingId, SubtitleBlocklistEntry,
    SubtitleDownload, SubtitleProviderConfig,
};

// ── Stub ports ────────────────────────────────────────────────────────────

/// In-memory subtitle download store: the null repository cannot hold the row
/// a delete or blocklist guard needs to resolve before it checks permission.
#[derive(Default)]
pub(super) struct StubSubtitleDownloadRepo {
    pub(super) rows: Mutex<Vec<SubtitleDownload>>,
    blocklist: Mutex<Vec<SubtitleBlocklistEntry>>,
    /// Blocklist reads of one file, and of several at once.
    blocklist_reads: std::sync::atomic::AtomicUsize,
    blocklist_batch_reads: std::sync::atomic::AtomicUsize,
    search_backoffs: Mutex<Vec<crate::subtitles::SubtitleSearchBackoff>>,
    /// One per `apply_search_backoffs` call: the backoff write transactions.
    search_backoff_writes: std::sync::atomic::AtomicUsize,
    /// Makes `replace_upgraded` fail, as a record write after a swap can.
    pub(super) fail_upgrade_record: std::sync::atomic::AtomicBool,
    /// Makes `insert` fail, as a record write after an upload can.
    pub(super) fail_insert: std::sync::atomic::AtomicBool,
    /// Every `record_adjusted` call, in order.
    pub(super) adjusted: Mutex<Vec<(String, Option<bool>)>>,
}

impl StubSubtitleDownloadRepo {
    async fn blocklisted(&self) -> Vec<SubtitleBlocklistEntry> {
        self.blocklist.lock().await.clone()
    }
}

#[async_trait]
impl crate::SubtitleDownloadRepository for StubSubtitleDownloadRepo {
    async fn list_for_title(&self, title_id: &str) -> AppResult<Vec<SubtitleDownload>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .filter(|row| row.title_id == title_id)
            .cloned()
            .collect())
    }

    async fn get(&self, id: &str) -> AppResult<Option<SubtitleDownload>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .find(|row| row.id == id)
            .cloned())
    }

    async fn list_for_media_file(&self, media_file_id: &str) -> AppResult<Vec<SubtitleDownload>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .filter(|row| row.media_file_id == media_file_id)
            .cloned()
            .collect())
    }

    async fn list_probe_cache_for_media_file(
        &self,
        _media_file_id: &str,
    ) -> AppResult<Vec<crate::subtitles::ExternalSubtitleProbeCacheEntry>> {
        Ok(Vec::new())
    }

    async fn list_blocklist_for_media_file(
        &self,
        media_file_id: &str,
    ) -> AppResult<Vec<SubtitleBlocklistEntry>> {
        self.blocklist_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .blocklist
            .lock()
            .await
            .iter()
            .filter(|row| row.media_file_id == media_file_id)
            .cloned()
            .collect())
    }

    async fn list_blocklist_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<SubtitleBlocklistEntry>> {
        self.blocklist_batch_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(self
            .blocklist
            .lock()
            .await
            .iter()
            .filter(|row| media_file_ids.contains(&row.media_file_id))
            .cloned()
            .collect())
    }

    async fn insert(&self, download: &SubtitleDownload) -> AppResult<()> {
        if self.fail_insert.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::Repository("synthetic insert failure".into()));
        }
        self.rows.lock().await.push(download.clone());
        Ok(())
    }

    async fn replace_upgraded(
        &self,
        download: &SubtitleDownload,
        replaced_id: &str,
    ) -> AppResult<()> {
        if self
            .fail_upgrade_record
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(AppError::Repository("synthetic record failure".to_string()));
        }
        let mut rows = self.rows.lock().await;
        rows.retain(|row| row.id != replaced_id);
        rows.push(download.clone());
        Ok(())
    }

    async fn upsert_probe_cache_entry(
        &self,
        _entry: &crate::subtitles::ExternalSubtitleProbeCacheEntry,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn set_synced(&self, _id: &str, _synced: bool) -> AppResult<()> {
        Ok(())
    }

    async fn record_adjusted(&self, id: &str, synced: Option<bool>) -> AppResult<()> {
        self.adjusted.lock().await.push((id.to_string(), synced));
        if let Some(row) = self.rows.lock().await.iter_mut().find(|row| row.id == id) {
            if let Some(synced) = synced {
                row.synced = synced;
            }
            if row.source_kind == ExternalSubtitleSourceKind::Downloaded {
                row.source_kind = ExternalSubtitleSourceKind::Adjusted;
            }
        }
        Ok(())
    }

    async fn delete(&self, id: &str) -> AppResult<Option<SubtitleDownload>> {
        let mut rows = self.rows.lock().await;
        let Some(index) = rows.iter().position(|row| row.id == id) else {
            return Ok(None);
        };
        Ok(Some(rows.remove(index)))
    }

    async fn delete_probe_cache_entry(
        &self,
        _media_file_id: &str,
        _file_path: &str,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn is_blocklisted(
        &self,
        media_file_id: &str,
        provider: &str,
        provider_file_id: &str,
    ) -> AppResult<bool> {
        Ok(self.blocklist.lock().await.iter().any(|row| {
            row.media_file_id == media_file_id
                && row.provider == provider
                && row.provider_file_id == provider_file_id
        }))
    }

    async fn blocklist(
        &self,
        media_file_id: &str,
        provider: &str,
        provider_file_id: &str,
        language: &str,
        reason: Option<&str>,
    ) -> AppResult<()> {
        self.blocklist.lock().await.push(SubtitleBlocklistEntry {
            id: Id::new().0,
            media_file_id: media_file_id.to_string(),
            provider: provider.to_string(),
            provider_file_id: provider_file_id.to_string(),
            language: language.to_string(),
            reason: reason.map(str::to_string),
            created_at: Utc::now().to_rfc3339(),
        });
        Ok(())
    }

    async fn list_search_backoffs_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<crate::subtitles::SubtitleSearchBackoff>> {
        Ok(self
            .search_backoffs
            .lock()
            .await
            .iter()
            .filter(|row| media_file_ids.contains(&row.media_file_id))
            .cloned()
            .collect())
    }

    async fn apply_search_backoffs(
        &self,
        media_file_id: &str,
        upserts: &[crate::subtitles::SubtitleSearchBackoff],
        cleared: &[crate::subtitles::SubtitleSearchBackoffKey],
    ) -> AppResult<()> {
        self.search_backoff_writes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let same = |row: &crate::subtitles::SubtitleSearchBackoff,
                    language: &str,
                    hearing_impaired: bool,
                    forced: bool| {
            row.media_file_id == media_file_id
                && row.language == language
                && row.hearing_impaired == hearing_impaired
                && row.forced == forced
        };
        let mut rows = self.search_backoffs.lock().await;
        for key in cleared {
            rows.retain(|row| !same(row, &key.language, key.hearing_impaired, key.forced));
        }
        for upsert in upserts {
            rows.retain(|row| {
                !same(
                    row,
                    &upsert.language,
                    upsert.hearing_impaired,
                    upsert.forced,
                )
            });
            rows.push(upsert.clone());
        }
        Ok(())
    }
}

#[derive(Default)]
struct StubSubtitleProviderConfigRepo {
    configs: Mutex<Vec<SubtitleProviderConfig>>,
    list_calls: std::sync::atomic::AtomicUsize,
}

impl StubSubtitleProviderConfigRepo {
    fn with_configs(configs: Vec<SubtitleProviderConfig>) -> Self {
        Self {
            configs: Mutex::new(configs),
            list_calls: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

#[async_trait]
impl crate::SubtitleProviderConfigRepository for StubSubtitleProviderConfigRepo {
    async fn list(&self, provider_type: Option<String>) -> AppResult<Vec<SubtitleProviderConfig>> {
        self.list_calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(self
            .configs
            .lock()
            .await
            .iter()
            .filter(|config| {
                provider_type
                    .as_deref()
                    .is_none_or(|wanted| config.provider_type == wanted)
            })
            .cloned()
            .collect())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<SubtitleProviderConfig>> {
        Ok(self
            .configs
            .lock()
            .await
            .iter()
            .find(|config| config.id == id)
            .cloned())
    }

    async fn create(&self, config: SubtitleProviderConfig) -> AppResult<SubtitleProviderConfig> {
        self.configs.lock().await.push(config.clone());
        Ok(config)
    }

    async fn update(
        &self,
        update: crate::SubtitleProviderConfigUpdate,
    ) -> AppResult<SubtitleProviderConfig> {
        let mut configs = self.configs.lock().await;
        let config = configs
            .iter_mut()
            .find(|config| config.id == update.id)
            .ok_or_else(|| AppError::NotFound(format!("subtitle provider config {}", update.id)))?;
        if let Some(name) = update.name {
            config.name = name;
        }
        if let Some(enabled_facets) = update.enabled_facets {
            config.enabled_facets = enabled_facets;
        }
        Ok(config.clone())
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        self.configs.lock().await.retain(|config| config.id != id);
        Ok(())
    }
}

/// Calls recorded in order.
type Recorded<T> = Arc<std::sync::Mutex<Vec<T>>>;

/// What the stub provider answers, and a record of what it was asked.
#[derive(Clone, Default)]
struct StubSearchControl {
    /// `(title, language)` of every search, in order.
    searches: Arc<std::sync::Mutex<Vec<(String, String)>>>,
    /// `(season, episode)` of every search, in order.
    episodes: Recorded<(Option<i32>, Option<i32>)>,
    /// When set, only these languages have a subtitle; the default finds every
    /// language.
    found_languages: Arc<std::sync::Mutex<Option<HashSet<String>>>>,
    /// An installed sync plugin that offers no client, as one too old does.
    outdated_sync_plugin: Arc<std::sync::atomic::AtomicBool>,
    /// How many files were downloaded from the provider.
    downloads: Arc<std::sync::atomic::AtomicUsize>,
    /// The format the provider serves; `srt` when unset.
    download_format: Arc<std::sync::Mutex<Option<&'static str>>>,
    /// When set, a sync plugin is installed and re-times every subtitle to
    /// these bytes, 1.5 s earlier.
    sync_rewrite: Arc<std::sync::Mutex<Option<Vec<u8>>>>,
    /// The audio track every sync job asked for, in order.
    sync_selectors: Recorded<scryer_plugin_sdk::AudioStreamSelector>,
    /// When set, an image subtitle generator is installed that answers these
    /// bytes, as SRT, for any staged stream.
    generator_output: Arc<std::sync::Mutex<Option<Vec<u8>>>>,
    /// The generator output the next plugin reload installs.
    generator_on_reload: Arc<std::sync::Mutex<Option<Vec<u8>>>>,
    /// The only languages the installed generator reads; every language
    /// when empty.
    generator_languages: Arc<std::sync::Mutex<Vec<String>>>,
    /// When set, a cleanup plugin is installed that answers these bytes.
    cleanup_output: Arc<std::sync::Mutex<Option<Vec<u8>>>>,
    /// The staged stream of every generate call, and where it was staged.
    generated_from: Recorded<(std::path::PathBuf, Vec<u8>)>,
    /// The content of every cleanup call.
    cleaned: Arc<std::sync::Mutex<Vec<Vec<u8>>>>,
    /// When set, every generate call waits for a permit of this gate.
    generate_gate: Arc<std::sync::Mutex<Option<Arc<tokio::sync::Semaphore>>>>,
    /// When set, every generate call is refused with this reason.
    generate_refusal: Arc<std::sync::Mutex<Option<crate::SubtitleReason>>>,
    /// Rung each time a generate call starts.
    generate_entered: Arc<tokio::sync::Notify>,
    /// Generate calls running now, and the most that ever ran at once.
    generating: Arc<std::sync::atomic::AtomicUsize>,
    most_generating: Arc<std::sync::atomic::AtomicUsize>,
}

impl StubSearchControl {
    fn searches(&self) -> Vec<(String, String)> {
        self.searches.lock().unwrap().clone()
    }

    fn episodes(&self) -> Vec<(Option<i32>, Option<i32>)> {
        self.episodes.lock().unwrap().clone()
    }

    fn find_only(&self, languages: &[&str]) {
        *self.found_languages.lock().unwrap() = Some(
            languages
                .iter()
                .map(|language| language.to_string())
                .collect(),
        );
    }
}

struct StubSubtitleProviderClient {
    control: StubSearchControl,
}

#[async_trait]
impl crate::SubtitleProviderClient for StubSubtitleProviderClient {
    async fn search(
        &self,
        query: &SubtitleQuery,
    ) -> AppResult<Vec<crate::subtitles::SubtitleMatch>> {
        let language = query
            .languages
            .first()
            .cloned()
            .unwrap_or_else(|| "eng".to_string());
        self.control
            .searches
            .lock()
            .unwrap()
            .push((query.title.clone(), language.clone()));
        self.control
            .episodes
            .lock()
            .unwrap()
            .push((query.season, query.episode));
        if self
            .control
            .found_languages
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|found| !found.contains(&language))
        {
            return Ok(Vec::new());
        }
        Ok(vec![crate::subtitles::SubtitleMatch {
            provider: STUB_PROVIDER_TYPE.to_string(),
            provider_file_id: "stub-file-1".to_string(),
            language,
            release_info: Some("Synthetic.Release.Group".to_string()),
            score: 90,
            score_percent: 90,
            hearing_impaired: false,
            forced: false,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            download_count: None,
            hash_matched: false,
            provider_config_id: None,
        }])
    }

    async fn download(&self, _provider_file_id: &str) -> AppResult<SubtitleFile> {
        self.control
            .downloads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let format = self
            .control
            .download_format
            .lock()
            .unwrap()
            .unwrap_or("srt");
        Ok(SubtitleFile {
            content: b"1\n00:00:01,000 --> 00:00:02,000\nline\n".to_vec(),
            format: format.to_string(),
            filename: None,
            content_type: None,
        })
    }

    async fn validate_connection(&self) -> AppResult<crate::SubtitleProviderValidationResult> {
        Err(AppError::Repository(
            "validation is not used in these tests".to_string(),
        ))
    }

    fn name(&self) -> &str {
        STUB_PROVIDER_TYPE
    }
}

const STUB_PROVIDER_TYPE: &str = "stubtitles";

/// Plugin host stub. `instantiates` false reproduces the provider that is
/// configured and enabled but cannot be built (for example a missing API key).
struct StubSubtitlePluginProvider {
    instantiates: bool,
    control: StubSearchControl,
}

/// A sync plugin that re-times every subtitle to fixed bytes.
struct StubSyncClient {
    rewrite: Vec<u8>,
    selectors: Recorded<scryer_plugin_sdk::AudioStreamSelector>,
}

#[async_trait]
impl crate::ports::SubtitleSyncClient for StubSyncClient {
    async fn align_subtitle(
        &self,
        job: crate::ports::SubtitleSyncJob,
    ) -> AppResult<crate::ports::SubtitleSyncAlignment> {
        self.selectors.lock().unwrap().push(job.audio_selector);
        Ok(crate::ports::SubtitleSyncAlignment {
            applied: true,
            offset_ms: -1500,
            rewritten_subtitle: Some(crate::ports::SubtitleSyncRewrite {
                content: self.rewrite.clone(),
                format: job.subtitle_format,
            }),
            score: Some(42.0),
            selected_framerate_ratio: Some(1.0),
            consistency_ratio: Some(1.0),
            nosplit_score: Some(42.0),
            split_score: None,
            skipped_reason: None,
            backend: "synthetic-sync".to_string(),
            warnings: Vec::new(),
            message: None,
        })
    }
}

/// A generator and cleanup plugin that answers what the control holds.
struct StubGeneratorClient {
    control: StubSearchControl,
}

#[async_trait]
impl crate::SubtitleProviderClient for StubGeneratorClient {
    async fn search(
        &self,
        _query: &SubtitleQuery,
    ) -> AppResult<Vec<crate::subtitles::SubtitleMatch>> {
        Err(AppError::Repository("a generator does not search".into()))
    }

    async fn download(&self, _provider_file_id: &str) -> AppResult<SubtitleFile> {
        Err(AppError::Repository("a generator does not download".into()))
    }

    async fn validate_connection(&self) -> AppResult<crate::SubtitleProviderValidationResult> {
        Err(AppError::Repository("a generator has no connection".into()))
    }

    async fn generate(&self, request: &crate::SubtitleGenerationInput) -> AppResult<SubtitleFile> {
        use std::sync::atomic::Ordering;
        let running = self.control.generating.fetch_add(1, Ordering::SeqCst) + 1;
        self.control
            .most_generating
            .fetch_max(running, Ordering::SeqCst);
        self.control.generate_entered.notify_one();
        let gate = self.control.generate_gate.lock().unwrap().clone();
        if let Some(gate) = gate {
            gate.acquire().await.expect("gate open").forget();
        }
        self.control.generating.fetch_sub(1, Ordering::SeqCst);
        let staged = std::fs::read(&request.input_path).expect("the staged stream is readable");
        self.control
            .generated_from
            .lock()
            .unwrap()
            .push((request.input_path.clone(), staged));
        if let Some(reason) = *self.control.generate_refusal.lock().unwrap() {
            return Err(AppError::validation_refused(reason, "refused by the test"));
        }
        let content = self
            .control
            .generator_output
            .lock()
            .unwrap()
            .clone()
            .expect("generator output");
        Ok(SubtitleFile {
            content,
            format: "srt".to_string(),
            filename: None,
            content_type: None,
        })
    }

    async fn cleanup(
        &self,
        request: &crate::SubtitleCleanupInput,
    ) -> AppResult<crate::SubtitleCleanupOutput> {
        self.control
            .cleaned
            .lock()
            .unwrap()
            .push(request.content.to_vec());
        let content = self
            .control
            .cleanup_output
            .lock()
            .unwrap()
            .clone()
            .expect("cleanup output");
        if content == CLEANUP_FAILS {
            return Err(AppError::Repository("the cleanup plugin trapped".into()));
        }
        Ok(crate::SubtitleCleanupOutput {
            content,
            format: request.format.clone(),
            changes: 1,
        })
    }

    fn name(&self) -> &str {
        STUB_OCR_TYPE
    }
}

const STUB_OCR_TYPE: &str = "stub-ocr";

impl crate::SubtitlePluginProvider for StubSubtitlePluginProvider {
    fn image_subtitle_generators(&self) -> Vec<crate::ImageSubtitleGenerator> {
        use crate::subtitles::image_input::ImageSubtitleCodec;
        if self.control.generator_output.lock().unwrap().is_none() {
            return Vec::new();
        }
        vec![crate::ImageSubtitleGenerator {
            provider_type: STUB_OCR_TYPE.to_string(),
            codecs: vec![ImageSubtitleCodec::Pgs, ImageSubtitleCodec::Vobsub],
            languages: self.control.generator_languages.lock().unwrap().clone(),
        }]
    }

    fn reload_runtime_plugins(
        &self,
        _runtime_plugins: &[crate::RuntimePluginLoad],
        _disabled_builtins: &[String],
    ) -> Result<(), String> {
        if let Some(output) = self.control.generator_on_reload.lock().unwrap().take() {
            *self.control.generator_output.lock().unwrap() = Some(output);
        }
        Ok(())
    }

    fn generator_client(
        &self,
        provider_type: &str,
    ) -> Option<Arc<dyn crate::SubtitleProviderClient>> {
        (provider_type == STUB_OCR_TYPE && self.control.generator_output.lock().unwrap().is_some())
            .then(|| {
                Arc::new(StubGeneratorClient {
                    control: self.control.clone(),
                }) as Arc<dyn crate::SubtitleProviderClient>
            })
    }

    fn text_cleanup_client(
        &self,
        _language: &str,
    ) -> Option<Arc<dyn crate::SubtitleProviderClient>> {
        self.control.cleanup_output.lock().unwrap().as_ref()?;
        Some(Arc::new(StubGeneratorClient {
            control: self.control.clone(),
        }))
    }

    fn client_for_config(
        &self,
        _config: &SubtitleProviderConfig,
        _host_bindings: &HashMap<PluginHostBindingId, String>,
    ) -> Option<Arc<dyn crate::SubtitleProviderClient>> {
        self.instantiates.then(|| {
            Arc::new(StubSubtitleProviderClient {
                control: self.control.clone(),
            }) as Arc<dyn crate::SubtitleProviderClient>
        })
    }

    fn subtitle_sync_client(&self) -> Option<Arc<dyn crate::ports::SubtitleSyncClient>> {
        let rewrite = self.control.sync_rewrite.lock().unwrap().clone()?;
        Some(Arc::new(StubSyncClient {
            rewrite,
            selectors: self.control.sync_selectors.clone(),
        }))
    }

    fn available_provider_types(&self) -> Vec<String> {
        let mut types = vec![STUB_PROVIDER_TYPE.to_string()];
        if self
            .control
            .outdated_sync_plugin
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            types.push("enhanced-subtitle-sync".to_string());
        }
        types
    }

    fn supports_catalog_search_for_provider(&self, provider_type: &str) -> bool {
        provider_type == STUB_PROVIDER_TYPE
    }

    fn recommended_facets_for_provider(&self, _provider_type: &str) -> Vec<String> {
        vec![
            "movie".to_string(),
            "series".to_string(),
            "anime".to_string(),
        ]
    }

    fn config_fields_for_provider(
        &self,
        _provider_type: &str,
    ) -> Vec<scryer_domain::ConfigFieldDef> {
        Vec::new()
    }

    fn plugin_name_for_provider(&self, _provider_type: &str) -> Option<String> {
        Some("Stub subtitles".to_string())
    }
}

fn stub_provider_config() -> SubtitleProviderConfig {
    let now = Utc::now();
    SubtitleProviderConfig {
        id: "stub-config".to_string(),
        name: "Stub subtitles".to_string(),
        provider_type: STUB_PROVIDER_TYPE.to_string(),
        config_json: "{}".to_string(),
        enabled_facets: scryer_domain::StoredFacets::read(["movie", "series", "anime"]),
        is_enabled: true,
        last_health_status: None,
        last_error: None,
        last_error_at: None,
        disabled_until: None,
        created_at: now,
        updated_at: now,
    }
}

// ── Actors ────────────────────────────────────────────────────────────────

/// Build an actor whose authorization is already loaded, with grants stored the
/// way the datastore stores them (shadowed bits stripped).
fn library_actor(
    username: &str,
    app_permissions: AppPermissionMask,
    grants: &[(&str, LibraryPermissionMask)],
) -> User {
    let mut user = User {
        id: Id::new().0,
        username: username.to_string(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: Default::default(),
    };
    user.authorization.app = app_permissions;
    user.authorization.libraries = grants
        .iter()
        .map(|(library_id, mask)| (library_id.to_string(), mask.normalized_for_storage()))
        .collect();
    user.authorization.loaded = true;
    user
}

fn viewer_for(library_id: &str) -> User {
    library_actor(
        "viewer",
        AppPermissionMask::NONE,
        &[(library_id, LibraryPermissionMask::VIEW)],
    )
}

fn subtitle_manager_for(library_id: &str) -> User {
    let mut mask = LibraryPermissionMask::VIEW;
    mask.insert(LibraryPermissionMask::MANAGE_SUBTITLES);
    library_actor(
        "subtitle-manager",
        AppPermissionMask::NONE,
        &[(library_id, mask)],
    )
}

fn title_manager_for(library_id: &str) -> User {
    let mut mask = LibraryPermissionMask::VIEW;
    mask.insert(LibraryPermissionMask::MANAGE_TITLES);
    library_actor(
        "title-manager",
        AppPermissionMask::NONE,
        &[(library_id, mask)],
    )
}

fn catalog_admin() -> User {
    library_actor(
        "catalog-admin",
        AppPermissionMask::MANAGE_CATALOG_SETTINGS,
        &[],
    )
}

fn assert_unauthorized(result: AppResult<impl std::fmt::Debug>, what: &str) {
    match result {
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {}
        Err(error) => panic!("{what}: expected Unauthorized, got {error}"),
        Ok(value) => panic!("{what}: expected Unauthorized, got Ok({value:?})"),
    }
}

fn assert_not_unauthorized(result: &AppResult<impl std::fmt::Debug>, what: &str) {
    if let Err(AppError::Unauthorized(message)) = result {
        panic!("{what}: unexpectedly denied: {message}");
    }
}

// ── Fixture ───────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum StubProviders {
    /// No plugin host and no config repository at all.
    NoRuntime,
    /// Plugin host present, nothing configured.
    NoConfigs,
    /// Configured and enabled, but the host cannot build a client.
    InstantiationFails,
    /// Configured, enabled, and searchable.
    Ready,
}

struct SubtitleFixture {
    app: AppUseCase,
    admin: User,
    /// Movie library: the library a grant is issued on.
    movie_library_id: String,
    movie_media_file_id: String,
    movie_subtitle_id: String,
    /// Series library: the library the same grant must NOT reach.
    series_library_id: String,
    series_media_file_id: String,
    series_subtitle_id: String,
    subtitle_downloads: Arc<StubSubtitleDownloadRepo>,
    /// What the ready stub provider finds, and what it was asked.
    search_control: StubSearchControl,
    /// The catalog's media files, to change what analysis recorded.
    media_files: Arc<MockMediaFileRepo>,
    _tempdir: tempfile::TempDir,
}

async fn seed_fixture(subtitles_enabled: bool, providers: StubProviders) -> SubtitleFixture {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let movie_root = tempdir.path().join("movies");
    let series_root = tempdir.path().join("series");
    std::fs::create_dir_all(&movie_root).expect("create movie root");
    std::fs::create_dir_all(&series_root).expect("create series root");

    let media_files = Arc::new(MockMediaFileRepo {
        scoped_rows_without_episode_id: true,
        ..Default::default()
    });
    let (app, admin, _titles) = bootstrap_with_cutoff_projection_state(
        Arc::new(StoredSettingsRepo::default()),
        Arc::new(StoredQualityProfileRepo::default()),
        media_files.clone(),
    );

    let subtitle_downloads = Arc::new(StubSubtitleDownloadRepo::default());
    let search_control = StubSearchControl::default();
    let app = app.with_test_overrides(|services| {
        let services = services.with_subtitle_downloads(subtitle_downloads.clone());
        match providers {
            StubProviders::NoRuntime => services,
            StubProviders::NoConfigs => services
                .with_subtitle_provider_configs(Arc::new(StubSubtitleProviderConfigRepo::default()))
                .with_subtitle_plugin_provider(Arc::new(StubSubtitlePluginProvider {
                    instantiates: true,
                    control: Default::default(),
                })),
            StubProviders::InstantiationFails => services
                .with_subtitle_provider_configs(Arc::new(
                    StubSubtitleProviderConfigRepo::with_configs(vec![stub_provider_config()]),
                ))
                .with_subtitle_plugin_provider(Arc::new(StubSubtitlePluginProvider {
                    instantiates: false,
                    control: Default::default(),
                })),
            StubProviders::Ready => services
                .with_subtitle_provider_configs(Arc::new(
                    StubSubtitleProviderConfigRepo::with_configs(vec![stub_provider_config()]),
                ))
                .with_subtitle_plugin_provider(Arc::new(StubSubtitlePluginProvider {
                    instantiates: true,
                    control: search_control.clone(),
                })),
        }
    });

    for (facet, root) in [
        (MediaFacet::Movie, &movie_root),
        (MediaFacet::Series, &series_root),
    ] {
        update_default_library_roots(
            &app,
            &admin,
            facet,
            vec![build_root_folder_entry(root, true)],
        )
        .await
        .expect("save roots");
    }

    app.update_subtitle_settings(
        &admin,
        UpdateSubtitleSettings {
            enabled: subtitles_enabled,
            languages: vec![
                crate::subtitles::wanted::SubtitleLanguagePref {
                    code: "swe".to_string(),
                    hearing_impaired: crate::subtitles::wanted::SubtitleHearingImpaired::Exclude,
                    forced: false,
                },
                crate::subtitles::wanted::SubtitleLanguagePref {
                    code: "eng".to_string(),
                    hearing_impaired: crate::subtitles::wanted::SubtitleHearingImpaired::Exclude,
                    forced: false,
                },
            ],
            legacy_exclude_positions: Vec::new(),
            auto_download_on_import: false,
            minimum_score_series: 90,
            minimum_score_movie: 70,
            search_interval_hours: 6,
            include_ai_translated: false,
            include_machine_translated: false,
            sync_enabled: false,
            sync_threshold_series: 90,
            sync_threshold_movie: 70,
            sync_max_offset_seconds: 60,
            count_embedded_image_subtitles: None,
            upgrade_enabled: None,
            upgrade_window_days: None,
            clean_downloaded_subtitles: None,
            ocr_enabled: None,
            ocr_backlog_time: None,
            ocr_backlog_hours: None,
        },
    )
    .await
    .expect("save subtitle settings");

    let mut seeded = Vec::new();
    for (facet, root, title_name) in [
        (MediaFacet::Movie, &movie_root, "Lumen Drift"),
        (MediaFacet::Series, &series_root, "Harbor Lantern"),
    ] {
        let title = app
            .add_title(
                &admin,
                NewTitle {
                    name: title_name.to_string(),
                    facet: facet.clone(),
                    monitored: true,
                    tags: vec![],
                    external_ids: vec![],
                    min_availability: None,
                    ..Default::default()
                },
            )
            .await
            .expect("create title");

        let title_folder = root.join(title_name);
        std::fs::create_dir(&title_folder).expect("create title folder");
        app.services
            .catalog
            .titles
            .set_folder_path(&title.id, title_folder.to_str().unwrap())
            .await
            .expect("record title folder ownership");
        let media_path = title_folder.join(format!("{title_name}.mkv"));
        std::fs::write(&media_path, b"video").expect("write media file");
        let subtitle_path = title_folder.join(format!("{title_name}.eng.srt"));
        std::fs::write(&subtitle_path, b"subtitle").expect("write subtitle file");

        let media_file_id = app
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: media_path.to_string_lossy().to_string(),
                size_bytes: 5,
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("insert media file");

        let subtitle_id = Id::new().0;
        crate::SubtitleDownloadRepository::insert(
            subtitle_downloads.as_ref(),
            &SubtitleDownload {
                id: subtitle_id.clone(),
                media_file_id: media_file_id.clone(),
                title_id: title.id.clone(),
                episode_id: None,
                source_kind: ExternalSubtitleSourceKind::Downloaded,
                language: "eng".to_string(),
                provider: Some(STUB_PROVIDER_TYPE.to_string()),
                provider_file_id: Some("stub-file-1".to_string()),
                file_path: subtitle_path.to_string_lossy().to_string(),
                score: Some(90),
                hearing_impaired: false,
                forced: false,
                ai_translated: false,
                machine_translated: false,
                uploader: None,
                release_info: None,
                synced: false,
                downloaded_at: Utc::now().to_rfc3339(),
            },
        )
        .await
        .expect("seed subtitle download");

        seeded.push((title.library_id, media_file_id, subtitle_id));
    }

    let (series_library_id, series_media_file_id, series_subtitle_id) =
        seeded.pop().expect("series seed");
    let (movie_library_id, movie_media_file_id, movie_subtitle_id) =
        seeded.pop().expect("movie seed");

    SubtitleFixture {
        app,
        admin,
        movie_library_id,
        movie_media_file_id,
        movie_subtitle_id,
        series_library_id,
        series_media_file_id,
        series_subtitle_id,
        subtitle_downloads,
        search_control,
        media_files,
        _tempdir: tempdir,
    }
}

fn download_request(media_file_id: &str) -> DownloadSubtitleForMediaFileRequest {
    DownloadSubtitleForMediaFileRequest {
        media_file_id: media_file_id.to_string(),
        provider_name: STUB_PROVIDER_TYPE.to_string(),
        provider_config_id: None,
        provider_file_id: "stub-file-1".to_string(),
        language: "eng".to_string(),
        forced: false,
        hearing_impaired: false,
        score: Some(90),
        release_info: None,
        uploader: None,
        ai_translated: false,
        machine_translated: false,
    }
}

// ── Search guard ──────────────────────────────────────────────────────────

#[tokio::test]
async fn subtitle_search_requires_manage_subtitles_on_the_files_library() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let media_file_id = fixture.movie_media_file_id.as_str();

    // View alone no longer reaches the administrator's providers.
    assert_unauthorized(
        fixture
            .app
            .search_subtitles_for_media_file(&viewer_for(library), media_file_id, None)
            .await,
        "view-only search",
    );

    for actor in [
        subtitle_manager_for(library),
        title_manager_for(library),
        catalog_admin(),
        fixture.admin.clone(),
    ] {
        let username = actor.username.clone();
        let outcome = fixture
            .app
            .search_subtitles_for_media_file(&actor, media_file_id, None)
            .await
            .unwrap_or_else(|error| panic!("{username} search should be allowed: {error}"));
        assert_eq!(
            outcome.status,
            SubtitleSearchStatus::Ready,
            "{username} search status"
        );
        assert_eq!(outcome.results.len(), 1, "{username} search results");
    }
}

#[tokio::test]
async fn subtitle_search_grant_does_not_cross_libraries() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let movie_manager = subtitle_manager_for(&fixture.movie_library_id);

    assert!(
        fixture
            .app
            .search_subtitles_for_media_file(&movie_manager, &fixture.movie_media_file_id, None)
            .await
            .is_ok(),
        "the grant's own library should be searchable"
    );
    assert_unauthorized(
        fixture
            .app
            .search_subtitles_for_media_file(&movie_manager, &fixture.series_media_file_id, None)
            .await,
        "search in a library without the grant",
    );
    assert_ne!(fixture.movie_library_id, fixture.series_library_id);
}

// ── Download guard ────────────────────────────────────────────────────────

#[tokio::test]
async fn subtitle_download_requires_manage_subtitles_on_the_files_library() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();

    assert_unauthorized(
        fixture
            .app
            .download_subtitle_for_media_file(
                &viewer_for(library),
                download_request(&fixture.movie_media_file_id),
            )
            .await,
        "view-only download",
    );

    for actor in [
        subtitle_manager_for(library),
        title_manager_for(library),
        catalog_admin(),
    ] {
        let username = actor.username.clone();
        let result = fixture
            .app
            .download_subtitle_for_media_file(
                &actor,
                download_request(&fixture.movie_media_file_id),
            )
            .await;
        assert_not_unauthorized(&result, &format!("{username} download"));
        result.unwrap_or_else(|error| panic!("{username} download should succeed: {error}"));
    }
}

#[tokio::test]
async fn subtitle_download_grant_does_not_cross_libraries() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let movie_manager = subtitle_manager_for(&fixture.movie_library_id);

    assert_unauthorized(
        fixture
            .app
            .download_subtitle_for_media_file(
                &movie_manager,
                download_request(&fixture.series_media_file_id),
            )
            .await,
        "download in a library without the grant",
    );
}

// ── Delete / blocklist / preview guards ───────────────────────────────────

#[tokio::test]
async fn external_subtitle_preview_requires_manage_subtitles() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();

    assert_unauthorized(
        fixture
            .app
            .preview_delete_external_subtitle_file(&viewer_for(library), &fixture.movie_subtitle_id)
            .await,
        "view-only subtitle delete preview",
    );

    for actor in [
        subtitle_manager_for(library),
        title_manager_for(library),
        catalog_admin(),
    ] {
        let username = actor.username.clone();
        let preview = fixture
            .app
            .preview_delete_external_subtitle_file(&actor, &fixture.movie_subtitle_id)
            .await
            .unwrap_or_else(|error| panic!("{username} preview should be allowed: {error}"));
        assert_eq!(
            preview.subtitle_count, 1,
            "{username} preview subtitle count"
        );
    }

    // Deleting the title itself still needs Manage Titles, so the narrower
    // grant must not open that door.
    assert_unauthorized(
        fixture
            .app
            .preview_delete_media_file(&subtitle_manager_for(library), &fixture.movie_media_file_id)
            .await,
        "subtitle manager previewing a media-file delete",
    );
}

#[tokio::test]
async fn external_subtitle_preview_grant_does_not_cross_libraries() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;

    assert_unauthorized(
        fixture
            .app
            .preview_delete_external_subtitle_file(
                &subtitle_manager_for(&fixture.movie_library_id),
                &fixture.series_subtitle_id,
            )
            .await,
        "subtitle preview in a library without the grant",
    );
}

#[tokio::test]
async fn external_subtitle_delete_requires_manage_subtitles() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();

    let preview = fixture
        .app
        .preview_delete_external_subtitle_file(&fixture.admin, &fixture.movie_subtitle_id)
        .await
        .expect("admin preview");

    assert_unauthorized(
        fixture
            .app
            .delete_external_subtitle(
                &viewer_for(library),
                &fixture.movie_subtitle_id,
                &preview.fingerprint,
                None,
            )
            .await,
        "view-only subtitle delete",
    );
    assert_unauthorized(
        fixture
            .app
            .delete_external_subtitle(
                &subtitle_manager_for(library),
                &fixture.series_subtitle_id,
                &preview.fingerprint,
                None,
            )
            .await,
        "subtitle delete in a library without the grant",
    );

    // Each allowed actor deletes on its own fixture, because a delete consumes
    // the row. Manage Titles is allowed only because it shadows Manage
    // Subtitles; the catalog administrator only through the app-library
    // override.
    for build_actor in [
        subtitle_manager_for as fn(&str) -> User,
        title_manager_for,
        |_library: &str| catalog_admin(),
    ] {
        let fixture = seed_fixture(true, StubProviders::Ready).await;
        let actor = build_actor(&fixture.movie_library_id);
        let username = actor.username.clone();
        let preview = fixture
            .app
            .preview_delete_external_subtitle_file(&fixture.admin, &fixture.movie_subtitle_id)
            .await
            .expect("admin preview");

        let result = fixture
            .app
            .delete_external_subtitle(
                &actor,
                &fixture.movie_subtitle_id,
                &preview.fingerprint,
                None,
            )
            .await;
        assert_not_unauthorized(&result, &format!("{username} subtitle delete"));
        result.unwrap_or_else(|error| panic!("{username} should delete the subtitle: {error}"));
        assert!(
            crate::SubtitleDownloadRepository::get(
                fixture.subtitle_downloads.as_ref(),
                &fixture.movie_subtitle_id
            )
            .await
            .expect("read back subtitle")
            .is_none(),
            "{username}: the subtitle row should be gone"
        );
    }
}

#[tokio::test]
async fn external_subtitle_blocklist_requires_manage_subtitles() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();

    let preview = fixture
        .app
        .preview_delete_external_subtitle_file(&fixture.admin, &fixture.movie_subtitle_id)
        .await
        .expect("admin preview");

    assert_unauthorized(
        fixture
            .app
            .blocklist_external_subtitle(
                &viewer_for(library),
                &fixture.movie_subtitle_id,
                Some("bad timing"),
                &preview.fingerprint,
                None,
            )
            .await,
        "view-only subtitle blocklist",
    );
    assert_unauthorized(
        fixture
            .app
            .blocklist_external_subtitle(
                &subtitle_manager_for(library),
                &fixture.series_subtitle_id,
                Some("bad timing"),
                &preview.fingerprint,
                None,
            )
            .await,
        "subtitle blocklist in a library without the grant",
    );

    // Each allowed actor blocklists on its own fixture, because blocklisting
    // consumes the row. Manage Titles is allowed only because it shadows
    // Manage Subtitles; the catalog administrator only through the
    // app-library override.
    for build_actor in [
        subtitle_manager_for as fn(&str) -> User,
        title_manager_for,
        |_library: &str| catalog_admin(),
    ] {
        let fixture = seed_fixture(true, StubProviders::Ready).await;
        let actor = build_actor(&fixture.movie_library_id);
        let username = actor.username.clone();
        let preview = fixture
            .app
            .preview_delete_external_subtitle_file(&fixture.admin, &fixture.movie_subtitle_id)
            .await
            .expect("admin preview");

        let result = fixture
            .app
            .blocklist_external_subtitle(
                &actor,
                &fixture.movie_subtitle_id,
                Some("bad timing"),
                &preview.fingerprint,
                None,
            )
            .await;
        assert_not_unauthorized(&result, &format!("{username} subtitle blocklist"));
        result.unwrap_or_else(|error| panic!("{username} should blocklist the subtitle: {error}"));

        let blocklisted = fixture.subtitle_downloads.blocklisted().await;
        assert_eq!(blocklisted.len(), 1, "{username}: one blocklisted row");
        assert_eq!(
            blocklisted[0].media_file_id, fixture.movie_media_file_id,
            "{username}: the blocklisted row should be the movie subtitle"
        );
    }
}

#[tokio::test]
async fn catalog_admin_can_blocklist_an_external_subtitle() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;

    let preview = fixture
        .app
        .preview_delete_external_subtitle_file(&fixture.admin, &fixture.movie_subtitle_id)
        .await
        .expect("admin preview");
    fixture
        .app
        .blocklist_external_subtitle(
            &catalog_admin(),
            &fixture.movie_subtitle_id,
            None,
            &preview.fingerprint,
            None,
        )
        .await
        .expect("catalog administrator keeps subtitle blocklisting");
}

// ── Listing stays on View ─────────────────────────────────────────────────

#[tokio::test]
async fn listing_external_subtitles_stays_on_view() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let viewer = viewer_for(&fixture.movie_library_id);

    let listings = fixture
        .app
        .list_external_subtitles_for_title(
            &viewer,
            &crate::SubtitleDownloadRepository::get(
                fixture.subtitle_downloads.as_ref(),
                &fixture.movie_subtitle_id,
            )
            .await
            .expect("read subtitle")
            .expect("subtitle row")
            .title_id,
        )
        .await
        .expect("a viewer can still list external subtitles");
    assert_eq!(listings.len(), 1);
    // Where the sidecar lives on disk is privileged: a viewer gets its name only.
    assert_eq!(listings[0].download.file_path, "Lumen Drift.eng.srt");

    let manager_listings = fixture
        .app
        .list_external_subtitles_for_title(
            &title_manager_for(&fixture.movie_library_id),
            &listings[0].download.title_id,
        )
        .await
        .expect("a title manager can list external subtitles");
    assert!(
        manager_listings[0]
            .download
            .file_path
            .ends_with("/Lumen Drift/Lumen Drift.eng.srt"),
        "a title manager keeps the full sidecar path: {}",
        manager_listings[0].download.file_path
    );

    fixture
        .app
        .list_external_subtitle_blocklist_for_media_file(&viewer, &fixture.movie_media_file_id)
        .await
        .expect("a viewer can still list the subtitle blocklist");
}

// ── Search outcome statuses ───────────────────────────────────────────────

#[tokio::test]
async fn search_reports_disabled_without_touching_providers() {
    let fixture = seed_fixture(false, StubProviders::Ready).await;
    let outcome = fixture
        .app
        .search_subtitles_for_media_file(
            &subtitle_manager_for(&fixture.movie_library_id),
            &fixture.movie_media_file_id,
            None,
        )
        .await
        .expect("search should not error when subtitles are disabled");

    assert_eq!(outcome.status, SubtitleSearchStatus::Disabled);
    assert!(outcome.results.is_empty());
    assert_eq!(outcome.language, "swe");
    assert_eq!(outcome.available_languages, vec!["swe", "eng"]);
}

#[tokio::test]
async fn search_reports_no_providers_instead_of_an_error() {
    for providers in [StubProviders::NoRuntime, StubProviders::NoConfigs] {
        let fixture = seed_fixture(true, providers).await;
        let outcome = fixture
            .app
            .search_subtitles_for_media_file(
                &subtitle_manager_for(&fixture.movie_library_id),
                &fixture.movie_media_file_id,
                None,
            )
            .await
            .expect("an unconfigured provider set is a status, not an error");

        assert_eq!(outcome.status, SubtitleSearchStatus::NoProviders);
        assert!(outcome.results.is_empty());
        assert_eq!(outcome.available_languages, vec!["swe", "eng"]);
    }
}

#[tokio::test]
async fn search_reports_provider_unavailable_when_no_client_can_be_built() {
    let fixture = seed_fixture(true, StubProviders::InstantiationFails).await;
    let outcome = fixture
        .app
        .search_subtitles_for_media_file(
            &subtitle_manager_for(&fixture.movie_library_id),
            &fixture.movie_media_file_id,
            None,
        )
        .await
        .expect("a provider that cannot be instantiated is a status, not an error");

    assert_eq!(outcome.status, SubtitleSearchStatus::ProviderUnavailable);
    assert!(outcome.results.is_empty());
}

/// The series file is linked to S01E02, and its name carries no episode: a
/// manual search asks for that episode, and a manual download records it.
#[tokio::test]
async fn search_asks_for_the_episode_a_series_file_is_linked_to() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let media_files = &fixture.app.services.library.media_files;
    let title_id = media_files
        .get_media_file_by_id(&fixture.series_media_file_id)
        .await
        .unwrap()
        .unwrap()
        .title_id;
    let episode = fixture
        .app
        .create_episode(
            &fixture.admin,
            title_id,
            None,
            "standard".into(),
            Some("2".into()),
            Some("1".into()),
            None,
            None,
            None,
            None,
            false,
            false,
        )
        .await
        .unwrap();
    media_files
        .link_file_to_episode(&fixture.series_media_file_id, &episode.id)
        .await
        .unwrap();
    let manager = subtitle_manager_for(&fixture.series_library_id);

    fixture
        .app
        .search_subtitles_for_media_file(&manager, &fixture.series_media_file_id, Some("eng"))
        .await
        .expect("search a linked series file");
    assert_eq!(fixture.search_control.episodes(), vec![(Some(1), Some(2))]);

    fixture
        .app
        .download_subtitle_for_media_file(&manager, download_request(&fixture.series_media_file_id))
        .await
        .expect("download for a linked series file");
    let recorded = fixture
        .subtitle_downloads
        .list_for_media_file(&fixture.series_media_file_id)
        .await
        .unwrap();
    assert_eq!(
        recorded
            .iter()
            .map(|row| row.episode_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some(episode.id.as_str())]
    );
}

#[tokio::test]
async fn search_without_a_language_uses_the_configured_preferred_language() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let actor = subtitle_manager_for(&fixture.movie_library_id);

    let preferred = fixture
        .app
        .search_subtitles_for_media_file(&actor, &fixture.movie_media_file_id, None)
        .await
        .expect("search with no language");
    assert_eq!(preferred.status, SubtitleSearchStatus::Ready);
    assert_eq!(
        preferred.language, "swe",
        "first configured wanted language"
    );
    assert_eq!(preferred.available_languages, vec!["swe", "eng"]);
    assert_eq!(preferred.results[0].language, "swe");

    // A blank language is the same as none.
    let blank = fixture
        .app
        .search_subtitles_for_media_file(&actor, &fixture.movie_media_file_id, Some("  "))
        .await
        .expect("search with a blank language");
    assert_eq!(blank.language, "swe");

    // An explicit language wins.
    let explicit = fixture
        .app
        .search_subtitles_for_media_file(&actor, &fixture.movie_media_file_id, Some("eng"))
        .await
        .expect("search with an explicit language");
    assert_eq!(explicit.language, "eng");
    assert_eq!(explicit.results[0].language, "eng");
}

#[tokio::test]
async fn search_falls_back_to_english_when_no_language_is_configured() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    fixture
        .app
        .update_subtitle_settings(
            &fixture.admin,
            UpdateSubtitleSettings {
                enabled: true,
                languages: Vec::new(),
                legacy_exclude_positions: Vec::new(),
                auto_download_on_import: false,
                minimum_score_series: 90,
                minimum_score_movie: 70,
                search_interval_hours: 6,
                include_ai_translated: false,
                include_machine_translated: false,
                sync_enabled: false,
                sync_threshold_series: 90,
                sync_threshold_movie: 70,
                sync_max_offset_seconds: 60,
                count_embedded_image_subtitles: None,
                upgrade_enabled: None,
                upgrade_window_days: None,
                clean_downloaded_subtitles: None,
                ocr_enabled: None,
                ocr_backlog_time: None,
                ocr_backlog_hours: None,
            },
        )
        .await
        .expect("clear configured languages");

    let outcome = fixture
        .app
        .search_subtitles_for_media_file(
            &subtitle_manager_for(&fixture.movie_library_id),
            &fixture.movie_media_file_id,
            None,
        )
        .await
        .expect("search with no configured language");
    assert_eq!(outcome.language, "eng");
    assert!(outcome.available_languages.is_empty());
}

#[tokio::test]
async fn search_filters_blocklisted_results() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    crate::SubtitleDownloadRepository::blocklist(
        fixture.subtitle_downloads.as_ref(),
        &fixture.movie_media_file_id,
        STUB_PROVIDER_TYPE,
        "stub-file-1",
        "swe",
        None,
    )
    .await
    .expect("blocklist the only result");

    let outcome = fixture
        .app
        .search_subtitles_for_media_file(
            &subtitle_manager_for(&fixture.movie_library_id),
            &fixture.movie_media_file_id,
            None,
        )
        .await
        .expect("search");
    assert_eq!(outcome.status, SubtitleSearchStatus::Ready);
    assert!(
        outcome.results.is_empty(),
        "blocklisted matches stay filtered server-side"
    );
}

// ── Stored grants round-trip ──────────────────────────────────────────────

#[tokio::test]
async fn granting_manage_subtitles_survives_storage_normalization() {
    let (app, admin) = bootstrap();

    let created = create_user_with_permissions(
        &app,
        &admin,
        "subtitle-grantee",
        "password123",
        vec![
            TestPermissionPreset::CatalogView,
            TestPermissionPreset::SubtitleManagement,
        ],
    )
    .await
    .expect("create user");

    let authorization = app
        .load_user_authorization(&created)
        .await
        .expect("load authorization");
    let movie_library = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    assert!(authorization.has_library_permission(
        &movie_library,
        scryer_domain::LibraryPermission::ManageSubtitles
    ));
    assert!(!authorization.has_library_permission(
        &movie_library,
        scryer_domain::LibraryPermission::ManageTitles
    ));

    // A Manage Titles grant stores no Manage Subtitles bit but still resolves
    // to the permission, so existing grants keep the capability they had.
    let title_manager = create_user_with_permissions(
        &app,
        &admin,
        "title-grantee",
        "password123",
        vec![TestPermissionPreset::TitleManagement],
    )
    .await
    .expect("create title manager");
    let title_manager_authorization = app
        .load_user_authorization(&title_manager)
        .await
        .expect("load authorization");
    assert!(
        !title_manager_authorization
            .library_permissions(&movie_library)
            .contains(LibraryPermissionMask::MANAGE_SUBTITLES),
        "storage keeps only the broader grant"
    );
    assert!(title_manager_authorization.has_library_permission(
        &movie_library,
        scryer_domain::LibraryPermission::ManageSubtitles
    ));
}

// The explicit episode action uses the same subtitle policy, but only a bounded selection.
async fn seed_subtitle_batch() -> (SubtitleFixture, String, Vec<String>) {
    seed_subtitle_batch_linking(2).await
}

/// Three episodes of season 1; the series file is linked to the first
/// `linked` of them.
async fn seed_subtitle_batch_linking(linked: usize) -> (SubtitleFixture, String, Vec<String>) {
    let mut fixture = seed_fixture(true, StubProviders::Ready).await;
    fixture.app = fixture.app.with_test_overrides(|services| {
        services.with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    set_test_app_permissions(
        &fixture.app,
        &fixture.admin.id,
        fixture.admin.authorization.app,
    )
    .await
    .unwrap();
    let file = fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.series_media_file_id)
        .await
        .unwrap()
        .unwrap();
    let title_id = file.title_id;
    let mut episodes = Vec::new();
    for number in 1..=3 {
        let episode = fixture
            .app
            .create_episode(
                &fixture.admin,
                title_id.clone(),
                None,
                "standard".into(),
                Some(number.to_string()),
                Some("1".into()),
                None,
                None,
                None,
                None,
                false,
                false,
            )
            .await
            .unwrap();
        episodes.push(episode.id);
    }
    for episode in &episodes[..linked] {
        fixture
            .app
            .services
            .library
            .media_files
            .link_file_to_episode(&fixture.series_media_file_id, episode)
            .await
            .unwrap();
    }
    fixture
        .app
        .services
        .catalog
        .titles
        .update_monitored(&title_id, false)
        .await
        .unwrap();
    // A raw score of 90 is deliberately enough here; threshold-specific tests keep the default.
    fixture
        .app
        .upsert_system_setting_json("subtitles.minimum_score_series", &0, None)
        .await
        .unwrap();
    (fixture, title_id, episodes)
}

async fn wait_subtitle_batch(
    receiver: &mut tokio::sync::broadcast::Receiver<crate::JobRun>,
    id: &str,
) -> crate::JobRun {
    tokio::time::timeout(std::time::Duration::from_mins(1), async {
        loop {
            let run = receiver.recv().await.expect("job event");
            if run.id == id && run.completed_at.is_some() {
                return run;
            }
        }
    })
    .await
    .expect("subtitle batch should finish")
}

/// The series file is linked to S01E01 alone, and its name carries no
/// episode: the episode batch asks for that episode.
#[tokio::test]
async fn subtitle_batch_asks_for_the_episode_a_series_file_is_linked_to() {
    let (fixture, title_id, episodes) = seed_subtitle_batch_linking(1).await;
    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = fixture
        .app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..1].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Completed);
    let searched = fixture.search_control.episodes();
    assert!(!searched.is_empty());
    assert!(
        searched.iter().all(|asked| *asked == (Some(1), Some(1))),
        "{searched:?}"
    );
}

/// The same file through the Wanted list's batch asks for the same episode.
#[tokio::test]
async fn subtitle_missing_batch_asks_for_the_episode_a_series_file_is_linked_to() {
    let (fixture, title_id, _) = seed_subtitle_batch_linking(1).await;
    let title = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&title_id)
        .await
        .unwrap()
        .unwrap();
    fixture
        .app
        .services
        .workflow
        .subtitle_wanted
        .apply_subtitle_missing_changes(
            &[crate::subtitles::missing::SubtitleMissingRow {
                media_file_id: fixture.series_media_file_id.clone(),
                title_id: title_id.clone(),
                library_id: title.library_id.clone(),
                facet: title.facet.as_str().to_string(),
                monitored: true,
                sort_title: title.name.clone(),
                position: Default::default(),
                missing: vec![wanted("swe")],
                due_at: crate::subtitles::missing::due_now(),
                ocr_state: None,
                ocr_failure_reason: None,
            }],
            &[],
        )
        .await
        .unwrap();
    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = fixture
        .app
        .start_subtitle_missing_search(
            &fixture.admin,
            vec![fixture.series_media_file_id.clone()],
            vec![],
            vec![],
            crate::subtitles::missing::SubtitleMissingOcrFilter::Any,
        )
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Completed);
    let searched = fixture.search_control.episodes();
    assert!(!searched.is_empty());
    assert!(
        searched.iter().all(|asked| *asked == (Some(1), Some(1))),
        "{searched:?}"
    );
}

/// A stored row whose facet cannot be read is not searched for.
#[tokio::test]
async fn subtitle_missing_batch_leaves_out_a_row_with_an_unreadable_facet() {
    let (fixture, title_id, _) = seed_subtitle_batch_linking(1).await;
    let title = fixture
        .app
        .services
        .catalog
        .titles
        .get_by_id(&title_id)
        .await
        .unwrap()
        .unwrap();
    fixture
        .app
        .services
        .workflow
        .subtitle_wanted
        .apply_subtitle_missing_changes(
            &[crate::subtitles::missing::SubtitleMissingRow {
                media_file_id: fixture.series_media_file_id.clone(),
                title_id: title_id.clone(),
                library_id: title.library_id.clone(),
                facet: "synthetic-facet".to_string(),
                monitored: true,
                sort_title: title.name.clone(),
                position: Default::default(),
                missing: vec![wanted("swe")],
                due_at: crate::subtitles::missing::due_now(),
                ocr_state: None,
                ocr_failure_reason: None,
            }],
            &[],
        )
        .await
        .unwrap();
    let files = fixture
        .app
        .missing_batch_files(
            std::slice::from_ref(&title.library_id),
            crate::subtitles::missing::SubtitleMissingOcrFilter::Any,
        )
        .await
        .unwrap();
    assert!(files.is_empty());
}

/// A file linked to two episodes is for no single one: the batch asks for
/// none and leaves the episode to the release name.
#[tokio::test]
async fn subtitle_batch_asks_for_no_single_episode_for_a_file_linked_to_two() {
    let (fixture, title_id, episodes) = seed_subtitle_batch_linking(2).await;
    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = fixture
        .app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Completed);
    let searched = fixture.search_control.episodes();
    assert!(!searched.is_empty());
    assert!(
        searched.iter().all(|asked| *asked == (None, None)),
        "{searched:?}"
    );
}

#[tokio::test]
async fn subtitle_batch_accepts_without_waiting_and_deduplicates_shared_files() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let guard = app
        .runtime
        .jobs
        .interactive_operation_guards
        .acquire(&format!("subtitle-file:{}", fixture.series_media_file_id))
        .await;
    let next = Utc::now() + chrono::Duration::hours(6);
    app.advertise_job_next_run_at(crate::JobKey::SubtitleSearch, next)
        .await;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let mut selected = episodes.clone();
    selected.push(episodes[0].clone());
    let accepted = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        app.start_episode_subtitle_search(&fixture.admin, &title_id, selected),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(
        accepted.actor_user_id.as_deref(),
        Some(fixture.admin.id.as_str())
    );
    assert_eq!(accepted.status, crate::JobRunStatus::Running);
    assert!(
        app.start_episode_subtitle_search(&fixture.admin, &title_id, episodes.clone())
            .await
            .is_err()
    );
    assert_eq!(
        app.runtime
            .jobs
            .job_run_tracker
            .next_run_at(crate::JobKey::SubtitleSearch)
            .await,
        Some(next)
    );
    drop(guard);
    let done = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Completed);
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["total"], 2); // one shared file, one episode without a file
    assert_eq!(summary["downloaded"], 1); // Swedish missing; English already on disk
    assert_eq!(summary["items"][0]["status"], "missing_media");
    let rows = fixture.subtitle_downloads.rows.lock().await;
    assert_eq!(
        rows.iter()
            .filter(|row| row.media_file_id == fixture.series_media_file_id)
            .count(),
        2
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.media_file_id == fixture.movie_media_file_id)
            .count(),
        1
    );
    drop(rows);
    let retry = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let retry = wait_subtitle_batch(&mut events, &retry.id).await;
    let summary: serde_json::Value =
        serde_json::from_str(retry.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["items"][0]["status"], "already_satisfied");
    assert_eq!(summary["downloaded"], 0);
}

#[tokio::test]
async fn subtitle_batch_validates_selection_and_permissions_before_acceptance() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    for ids in [
        vec![],
        vec!["missing-episode".into()],
        vec![episodes[0].clone(); 1001],
    ] {
        let error = app
            .start_episode_subtitle_search(&fixture.admin, &title_id, ids)
            .await
            .unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::BatchSelectionInvalid)
        );
    }
    for actor in [
        viewer_for(&fixture.series_library_id),
        subtitle_manager_for(&fixture.movie_library_id),
    ] {
        assert_unauthorized(
            app.start_episode_subtitle_search(&actor, &title_id, episodes.clone())
                .await,
            "batch scope",
        );
    }
    app.upsert_system_setting_json("subtitles.enabled", &false, None)
        .await
        .unwrap();
    let error = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes.clone())
        .await
        .unwrap_err();
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::BatchDisabled)
    );
    app.upsert_system_setting_json("subtitles.enabled", &true, None)
        .await
        .unwrap();
    app.save_default_subtitle_languages(Vec::new(), &[])
        .await
        .unwrap();
    assert_eq!(
        app.start_episode_subtitle_search(&fixture.admin, &title_id, episodes)
            .await
            .unwrap_err()
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::BatchLanguagesRequired)
    );
    assert!(
        app.active_job_runs(&fixture.admin)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn subtitle_batch_rechecks_revoked_permissions_after_waiting_for_a_file() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let actor = subtitle_manager_for(&fixture.series_library_id);
    let grants = actor
        .authorization
        .libraries
        .iter()
        .map(|(library_id, permissions)| scryer_domain::LibraryGrant {
            user_id: actor.id.clone(),
            library_id: library_id.clone(),
            permissions: *permissions,
        })
        .collect();
    set_test_library_grants(app, &actor.id, grants)
        .await
        .unwrap();
    let guard = app
        .runtime
        .jobs
        .interactive_operation_guards
        .acquire(&format!("subtitle-file:{}", fixture.series_media_file_id))
        .await;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let run = app
        .start_episode_subtitle_search(&actor, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    // History and subscription reconciliation must work for a subtitle-only actor.
    assert_eq!(
        app.list_job_runs(&actor, crate::JobKey::SubtitleSearch, 10)
            .await
            .unwrap()
            .len(),
        1
    );
    set_test_library_grants(app, &actor.id, vec![])
        .await
        .unwrap();
    drop(guard);
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Failed);
    assert_eq!(fixture.subtitle_downloads.rows.lock().await.len(), 2);
}

#[tokio::test]
async fn subtitle_batch_reports_no_match_and_provider_failure_without_touching_other_files() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    app.upsert_system_setting_json("subtitles.minimum_score_series", &100, None)
        .await
        .unwrap();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes.clone())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["items"][1]["status"], "no_match");
    let app = app.with_test_overrides(|services| {
        services.with_subtitle_plugin_provider(Arc::new(StubSubtitlePluginProvider {
            instantiates: false,
            control: Default::default(),
        }))
    });
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes)
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Warning); // missing file plus provider failure
    assert_eq!(fixture.subtitle_downloads.rows.lock().await.len(), 2);
}

#[tokio::test]
async fn subtitle_batch_shutdown_interrupts_wait_and_preserves_retryability() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let guard = app
        .runtime
        .jobs
        .interactive_operation_guards
        .acquire(&format!("subtitle-file:{}", fixture.series_media_file_id))
        .await;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes)
        .await
        .unwrap();
    app.restore_coordinator().shutdown_workers.cancel();
    drop(guard);
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Failed);
    assert_eq!(fixture.subtitle_downloads.rows.lock().await.len(), 2);
}

#[tokio::test]
async fn subtitle_batch_rechecks_current_settings_and_file_state_after_waiting() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let guard = app
        .runtime
        .jobs
        .interactive_operation_guards
        .acquire(&format!("subtitle-file:{}", fixture.series_media_file_id))
        .await;
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    app.save_default_subtitle_languages(
        vec![crate::subtitles::wanted::SubtitleLanguagePref {
            code: "eng".into(),
            forced: false,
            hearing_impaired: crate::subtitles::wanted::SubtitleHearingImpaired::Exclude,
        }],
        &[],
    )
    .await
    .unwrap();
    drop(guard);
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["items"][0]["status"], "already_satisfied");
    assert_eq!(fixture.subtitle_downloads.rows.lock().await.len(), 2);

    let file = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.series_media_file_id)
        .await
        .unwrap()
        .unwrap();
    // Only this fixture's synthetic file is removed; the worker must preserve every other file.
    std::fs::remove_file(crate::stored_paths::stored_path_to_path_buf(
        &file.file_path,
    ))
    .unwrap();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["items"][0]["status"], "missing_media");
}

/// Each file and episode of a batch gets the same result as when every check
/// ran per file: what was found, what is missing, and no reason for either.
#[tokio::test]
async fn subtitle_batch_item_results_stay_the_same_with_reads_shared_by_the_batch() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let items = |run: &crate::JobRun| {
        let summary: serde_json::Value =
            serde_json::from_str(run.summary_json.as_deref().unwrap()).unwrap();
        summary["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                (
                    item["id"].as_str().unwrap().to_string(),
                    item["status"].as_str().unwrap().to_string(),
                    item["reason"].clone(),
                )
            })
            .collect::<Vec<_>>()
    };
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes.clone())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    let file_id = fixture.series_media_file_id.clone();
    assert_eq!(
        items(&done),
        vec![
            (
                episodes[2].clone(),
                "missing_media".into(),
                serde_json::Value::Null
            ),
            (
                file_id.clone(),
                "downloaded".into(),
                serde_json::Value::Null
            ),
        ]
    );

    let file = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&file_id)
        .await
        .unwrap()
        .unwrap();
    // Only this fixture's synthetic video is removed.
    std::fs::remove_file(crate::stored_paths::stored_path_to_path_buf(
        &file.file_path,
    ))
    .unwrap();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes.clone())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(
        items(&done),
        vec![
            (
                episodes[2].clone(),
                "missing_media".into(),
                serde_json::Value::Null
            ),
            (
                file_id.clone(),
                "missing_media".into(),
                serde_json::Value::Null
            ),
        ]
    );

    // With no languages wanted, the file still gone from disk reports
    // `disabled`: the profile is checked before the file on disk. The
    // missing-list batch checks the profile per file, not at its start.
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&title_id)
        .await
        .unwrap()
        .unwrap();
    app.services
        .workflow
        .subtitle_wanted
        .apply_subtitle_missing_changes(
            &[crate::subtitles::missing::SubtitleMissingRow {
                media_file_id: file_id.clone(),
                title_id: title_id.clone(),
                library_id: title.library_id.clone(),
                facet: title.facet.as_str().to_string(),
                monitored: true,
                sort_title: title.name.clone(),
                position: Default::default(),
                missing: vec![wanted("swe")],
                due_at: crate::subtitles::missing::due_now(),
                ocr_state: None,
                ocr_failure_reason: None,
            }],
            &[],
        )
        .await
        .unwrap();
    app.save_default_subtitle_languages(Vec::new(), &[])
        .await
        .unwrap();
    let run = app
        .start_subtitle_missing_search(
            &fixture.admin,
            vec![file_id.clone()],
            vec![],
            vec![],
            crate::subtitles::missing::SubtitleMissingOcrFilter::Any,
        )
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(
        items(&done),
        vec![(file_id, "disabled".into(), serde_json::Value::Null)]
    );
}

/// An episode search is refused while the series facet is turned off for
/// the instance.
#[tokio::test]
async fn subtitle_batch_is_refused_for_a_facet_turned_off() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    app.upsert_system_setting_json("ui.disabled_facets", &vec!["series"], None)
        .await
        .unwrap();
    let error = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes)
        .await
        .unwrap_err();
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::FacetDisabled)
    );
    assert!(
        app.active_job_runs(&fixture.admin)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn subtitle_batch_applies_forced_preferences() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    app.save_default_subtitle_languages(
        vec![crate::subtitles::wanted::SubtitleLanguagePref {
            code: "swe".into(),
            forced: true,
            hearing_impaired: crate::subtitles::wanted::SubtitleHearingImpaired::Exclude,
        }],
        &[],
    )
    .await
    .unwrap();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["items"][0]["status"], "no_match");
    assert_eq!(fixture.subtitle_downloads.rows.lock().await.len(), 2);
}

#[tokio::test]
async fn subtitle_batch_honors_blocklisted_provider_files() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    fixture
        .app
        .services
        .workflow
        .subtitle_downloads
        .blocklist(
            &fixture.series_media_file_id,
            STUB_PROVIDER_TYPE,
            "stub-file-1",
            "swe",
            None,
        )
        .await
        .unwrap();
    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let run = fixture
        .app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["items"][0]["status"], "no_match");
    assert_eq!(fixture.subtitle_downloads.rows.lock().await.len(), 2);
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn subtitle_batch_reports_sync_warning_when_configured_engine_is_unavailable() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    fixture
        .app
        .upsert_system_setting_json("subtitles.sync_enabled", &true, None)
        .await
        .unwrap();
    fixture
        .app
        .upsert_system_setting_json("subtitles.sync_threshold_series", &100, None)
        .await
        .unwrap();
    fixture
        .search_control
        .outdated_sync_plugin
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let run = fixture
        .app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Warning);
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["downloaded"], 1);
    assert_eq!(summary["items"][0]["sync_warnings"], 1);
    assert_eq!(
        summary["items"][0]["sync_reasons"][0],
        "subtitle_sync_plugin_required"
    );
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn subtitle_batch_without_the_optional_sync_plugin_has_no_warning() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    fixture
        .app
        .upsert_system_setting_json("subtitles.sync_enabled", &true, None)
        .await
        .unwrap();
    fixture
        .app
        .upsert_system_setting_json("subtitles.sync_threshold_series", &100, None)
        .await
        .unwrap();
    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let run = fixture
        .app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Completed);
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_deref().unwrap()).unwrap();
    assert_eq!(summary["downloaded"], 1);
    assert_eq!(summary["items"][0]["sync_warnings"], 0);
}

#[tokio::test]
async fn subtitle_batch_and_periodic_cycle_share_file_deduplication() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let movie = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.movie_media_file_id)
        .await
        .unwrap()
        .unwrap();
    app.services
        .catalog
        .titles
        .update_monitored(&movie.title_id, false)
        .await
        .unwrap();
    app.services
        .catalog
        .titles
        .update_monitored(&title_id, true)
        .await
        .unwrap();
    let guard = app
        .runtime
        .jobs
        .interactive_operation_guards
        .acquire(&format!("subtitle-file:{}", fixture.series_media_file_id))
        .await;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let periodic_app = app.clone();
    let periodic =
        tokio::spawn(async move { periodic_app.run_subtitle_search_job_settled().await });
    drop(guard);
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Completed);
    tokio::time::timeout(std::time::Duration::from_mins(1), periodic)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let rows = fixture.subtitle_downloads.rows.lock().await;
    assert_eq!(rows.iter().filter(|row| row.media_file_id == fixture.series_media_file_id && row.language == "swe").count(), 1);
    assert_eq!(rows.len(), 3);
}

#[tokio::test]
async fn subtitle_batch_interrupted_record_uses_standard_recovery() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let guard = fixture
        .app
        .runtime
        .jobs
        .interactive_operation_guards
        .acquire(&format!("subtitle-file:{}", fixture.series_media_file_id))
        .await;
    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let run = fixture
        .app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let snapshot = fixture
        .app
        .services
        .events
        .job_runs
        .list_job_runs(Some(crate::JobKey::SubtitleSearch), 10)
        .await
        .unwrap()
        .into_iter()
        .find(|record| record.id == run.id)
        .unwrap();
    assert_eq!(snapshot.status, crate::JobRunStatus::Running);
    fixture.app.restore_coordinator().shutdown_workers.cancel();
    drop(guard);
    wait_subtitle_batch(&mut events, &run.id).await;

    let (restarted, _, _) = seed_subtitle_batch().await;
    let jobs = Arc::new(RecordingJobRunRepo::default());
    jobs.seed(snapshot).await;
    let app = restarted
        .app
        .with_test_overrides(|services| services.with_job_runs(jobs));
    assert_eq!(app.reconcile_interrupted_job_runs(&[]).await.unwrap(), 1);
    let recovered = app
        .services
        .events
        .job_runs
        .list_job_runs(Some(crate::JobKey::SubtitleSearch), 10)
        .await
        .unwrap();
    assert_eq!(recovered[0].id, run.id);
    assert_eq!(recovered[0].status, crate::JobRunStatus::Failed);
    assert!(recovered[0].completed_at.is_some());
}

#[tokio::test]
async fn subtitle_batch_periodic_unavailable_provider_stops_before_library_walk() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let configs = Arc::new(StubSubtitleProviderConfigRepo::default());
    let app = fixture
        .app
        .with_test_overrides(|services| services.with_subtitle_provider_configs(configs.clone()));
    app.run_subtitle_search_job().await.unwrap();
    assert_eq!(
        configs
            .list_calls
            .load(std::sync::atomic::Ordering::Relaxed),
        1
    );
}

/// A search of the Wanted list with no provider set up is refused with its
/// own reason and queues nothing. A provider paused for a while is set up.
#[tokio::test]
async fn an_episode_subtitle_search_needs_a_provider() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let mut turned_off = stub_provider_config();
    turned_off.is_enabled = false;
    for configs in [vec![], vec![turned_off]] {
        let configs = Arc::new(StubSubtitleProviderConfigRepo::with_configs(configs));
        let app = fixture
            .app
            .with_test_overrides(|services| services.with_subtitle_provider_configs(configs));
        let error = app
            .start_episode_subtitle_search(&fixture.admin, &title_id, episodes.clone())
            .await
            .expect_err("no provider could answer");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::NoEnabledSubtitleProvidersNotConfigured)
        );
        assert!(
            app.active_job_runs(&fixture.admin)
                .await
                .unwrap()
                .is_empty()
        );
    }
}

#[tokio::test]
async fn a_missing_subtitle_search_needs_a_provider() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let search = |app: AppUseCase, admin: User| async move {
        app.start_subtitle_missing_search(
            &admin,
            vec![],
            vec![],
            vec![],
            crate::subtitles::missing::SubtitleMissingOcrFilter::Any,
        )
        .await
    };
    let mut turned_off = stub_provider_config();
    turned_off.is_enabled = false;
    for configs in [vec![], vec![turned_off]] {
        let configs = Arc::new(StubSubtitleProviderConfigRepo::with_configs(configs));
        let app = fixture
            .app
            .with_test_overrides(|services| services.with_subtitle_provider_configs(configs));
        let error = search(app.clone(), fixture.admin.clone())
            .await
            .expect_err("no provider could answer");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::NoEnabledSubtitleProvidersNotConfigured)
        );
        assert!(
            app.active_job_runs(&fixture.admin)
                .await
                .unwrap()
                .is_empty()
        );
    }

    let mut paused = stub_provider_config();
    paused.disabled_until = Some(Utc::now() + chrono::Duration::hours(1));
    let configs = Arc::new(StubSubtitleProviderConfigRepo::with_configs(vec![paused]));
    let app = fixture
        .app
        .with_test_overrides(|services| services.with_subtitle_provider_configs(configs));
    search(app, fixture.admin.clone())
        .await
        .expect("a paused provider is set up");
}

/// The provider form always sends the facets it was shown.
#[tokio::test]
async fn renaming_a_subtitle_provider_keeps_the_facets_this_build_does_not_know() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let stored = ["unknown", "movie"];
    let mut config = stub_provider_config();
    config.enabled_facets = scryer_domain::StoredFacets::read(stored);
    let id = config.id.clone();
    let configs = Arc::new(StubSubtitleProviderConfigRepo::with_configs(vec![config]));
    let app = fixture
        .app
        .with_test_overrides(|services| services.with_subtitle_provider_configs(configs.clone()));
    for (submitted, kept) in [
        (vec!["movie"], &stored[..]),
        (vec!["movie", "anime"], &["movie", "anime"]),
    ] {
        let saved = app
            .update_subtitle_provider_config(
                &fixture.admin,
                crate::SubtitleProviderConfigUpdate {
                    id: id.clone(),
                    name: Some("Renamed".to_string()),
                    enabled_facets: Some(scryer_domain::StoredFacets::read(submitted)),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(saved.name, "Renamed");
        assert_eq!(saved.enabled_facets.to_strings(), kept);
    }
}

#[tokio::test]
async fn subtitle_batch_reloads_provider_facets_between_files() {
    let (mut fixture, title_id, episodes) = seed_subtitle_batch().await;
    let configs = Arc::new(StubSubtitleProviderConfigRepo::with_configs(vec![
        stub_provider_config(),
    ]));
    fixture.app = fixture
        .app
        .with_test_overrides(|services| services.with_subtitle_provider_configs(configs.clone()));
    let path = fixture._tempdir.path().join("second.mkv");
    std::fs::write(&path, b"video").unwrap();
    let app = &fixture.app;
    let second = app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: title_id.clone(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: 5,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .unwrap();
    app.services
        .library
        .media_files
        .link_file_to_episode(&second, &episodes[2])
        .await
        .unwrap();
    let mut files = [fixture.series_media_file_id.clone(), second];
    files.sort();
    let guard = app
        .runtime
        .jobs
        .interactive_operation_guards
        .acquire(&format!("subtitle-file:{}", files[1]))
        .await;
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes)
        .await
        .unwrap();
    tokio::time::timeout(std::time::Duration::from_mins(1), async {
        loop {
            let progress = events.recv().await.unwrap();
            if progress.id == run.id
                && progress.progress_json.as_ref().is_some_and(|json| {
                    serde_json::from_str::<serde_json::Value>(json).unwrap()["completed"] == 1
                })
            {
                break;
            }
        }
    })
    .await
    .expect("first file should finish");
    configs.configs.lock().await[0].enabled_facets = scryer_domain::StoredFacets::read(["movie"]);
    drop(guard);
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    let summary: serde_json::Value =
        serde_json::from_str(done.summary_json.as_ref().unwrap()).unwrap();
    assert!(summary["items"][0]["downloaded"].as_u64().unwrap() > 0);
    assert_eq!(summary["items"][1]["downloaded"], 0);
    assert_eq!(summary["items"][1]["status"], "no_match");
}

// ── "Nothing found" backoff ───────────────────────────────────────────────

fn backoff_epoch() -> chrono::DateTime<Utc> {
    "2026-01-05T12:00:00Z".parse().unwrap()
}

fn wanted(code: &str) -> crate::subtitles::wanted::SubtitleLanguagePref {
    crate::subtitles::wanted::SubtitleLanguagePref {
        code: code.to_string(),
        hearing_impaired: crate::subtitles::wanted::SubtitleHearingImpaired::Exclude,
        forced: false,
    }
}

/// The ready fixture with only the movie walked by the periodic cycle; its file
/// has English and is missing Swedish.
async fn seed_backoff_fixture() -> SubtitleFixture {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let series = fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.series_media_file_id)
        .await
        .unwrap()
        .unwrap();
    fixture
        .app
        .services
        .catalog
        .titles
        .update_monitored(&series.title_id, false)
        .await
        .unwrap();
    fixture
}

impl SubtitleFixture {
    fn at(&self, offset: chrono::Duration) {
        self.app
            .runtime
            .environment
            .set_fixed_now_for_tests(Some(backoff_epoch() + offset));
    }

    async fn backoffs_for(
        &self,
        media_file_id: &str,
    ) -> Vec<crate::subtitles::SubtitleSearchBackoff> {
        let mut rows = self
            .subtitle_downloads
            .search_backoffs
            .lock()
            .await
            .iter()
            .filter(|row| row.media_file_id == media_file_id)
            .cloned()
            .collect::<Vec<_>>();
        rows.sort_by(|left, right| left.language.cmp(&right.language));
        rows
    }

    fn backoff_writes(&self) -> usize {
        self.subtitle_downloads
            .search_backoff_writes
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    async fn set_languages(&self, codes: &[&str]) {
        self.app
            .save_default_subtitle_languages(codes.iter().map(|code| wanted(code)).collect(), &[])
            .await
            .unwrap();
    }
}

fn retry_after(row: &crate::subtitles::SubtitleSearchBackoff) -> chrono::DateTime<Utc> {
    chrono::DateTime::parse_from_rfc3339(&row.retry_after)
        .unwrap()
        .with_timezone(&Utc)
}

#[tokio::test]
async fn automatic_subtitle_search_waits_longer_after_each_empty_search_up_to_thirty_days() {
    let fixture = seed_backoff_fixture().await;
    let app = &fixture.app;
    let file = fixture.movie_media_file_id.clone();
    fixture.search_control.find_only(&[]);

    fixture.at(chrono::Duration::zero());
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(
        fixture.search_control.searches(),
        vec![("Lumen Drift".to_string(), "swe".to_string())]
    );

    let mut searched_at = chrono::Duration::zero();
    let mut searches = 1;
    for (empty_searches, delay_days) in [(1, 1), (2, 3), (3, 7), (4, 14), (5, 30), (6, 30), (7, 30)]
    {
        let rows = fixture.backoffs_for(&file).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].language, "swe");
        assert_eq!(rows[0].empty_searches, empty_searches);
        let delay = chrono::Duration::days(delay_days);
        assert_eq!(retry_after(&rows[0]), backoff_epoch() + searched_at + delay);

        // A tick before the delay passes searches nothing and writes nothing.
        let writes = fixture.backoff_writes();
        fixture.at(searched_at + delay - chrono::Duration::minutes(1));
        app.run_subtitle_search_job_settled().await.unwrap();
        assert_eq!(fixture.search_control.searches().len(), searches);
        assert_eq!(fixture.backoff_writes(), writes);
        assert_eq!(fixture.backoffs_for(&file).await, rows);

        // Once it has passed, the next tick searches again and records one write.
        searched_at += delay;
        fixture.at(searched_at);
        app.run_subtitle_search_job_settled().await.unwrap();
        searches += 1;
        assert_eq!(fixture.search_control.searches().len(), searches);
        assert_eq!(fixture.backoff_writes(), writes + 1);
    }
    assert!(
        fixture
            .subtitle_downloads
            .rows
            .lock()
            .await
            .iter()
            .all(|row| row.language == "eng")
    );
}

#[tokio::test]
async fn subtitle_backoff_is_per_file_and_per_language_and_resets_when_found() {
    let fixture = seed_backoff_fixture().await;
    fixture.set_languages(&["swe", "fin", "eng"]).await;
    fixture.search_control.find_only(&[]);
    let first = fixture.movie_media_file_id.clone();

    fixture.at(chrono::Duration::zero());
    fixture.app.run_subtitle_search_job_settled().await.unwrap();
    let rows = fixture.backoffs_for(&first).await;
    assert_eq!(
        rows.iter()
            .map(|row| (row.language.as_str(), row.empty_searches))
            .collect::<Vec<_>>(),
        vec![("fin", 1), ("swe", 1)]
    );
    assert_eq!(
        fixture.backoff_writes(),
        1,
        "one write for the file's languages"
    );

    // A new file of the same title is searched while the first one waits.
    let movie = fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(&first)
        .await
        .unwrap()
        .unwrap();
    let second_path =
        std::path::Path::new(&movie.file_path).with_file_name("Lumen Drift Part Two.mkv");
    std::fs::write(&second_path, b"video").unwrap();
    let second = fixture
        .app
        .services
        .library
        .media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: movie.title_id.clone(),
            file_path: second_path.to_string_lossy().into_owned(),
            size_bytes: 5,
            role: MediaFileRole::Primary,
            ..Default::default()
        })
        .await
        .unwrap();
    fixture.at(chrono::Duration::hours(12));
    fixture.app.run_subtitle_search_job_settled().await.unwrap();
    let mut asked = fixture.search_control.searches()[2..]
        .iter()
        .map(|(_, language)| language.clone())
        .collect::<Vec<_>>();
    asked.sort();
    assert_eq!(
        asked,
        vec!["eng", "fin", "swe"],
        "only the new file is searched, for every language it lacks"
    );
    assert_eq!(fixture.backoffs_for(&first).await, rows);
    assert_eq!(fixture.backoffs_for(&second).await.len(), 3);
    // Keep the rest of the test on the first file.
    fixture
        .subtitle_downloads
        .search_backoffs
        .lock()
        .await
        .iter_mut()
        .filter(|row| row.media_file_id == second)
        .for_each(|row| {
            row.retry_after = (backoff_epoch() + chrono::Duration::days(365)).to_rfc3339()
        });

    // A day later Finnish turns up: it downloads and its row goes; Swedish waits longer.
    fixture.search_control.find_only(&["fin"]);
    fixture.at(chrono::Duration::days(1));
    fixture.app.run_subtitle_search_job_settled().await.unwrap();
    let rows = fixture.backoffs_for(&first).await;
    assert_eq!(
        rows.iter()
            .map(|row| (row.language.as_str(), row.empty_searches))
            .collect::<Vec<_>>(),
        vec![("swe", 2)]
    );
    assert_eq!(
        retry_after(&rows[0]),
        backoff_epoch() + chrono::Duration::days(1 + 3)
    );
    assert!(
        fixture
            .subtitle_downloads
            .rows
            .lock()
            .await
            .iter()
            .any(|row| row.media_file_id == first && row.language == "fin")
    );

    // Finnish goes missing again: the next empty search starts the count over.
    fixture
        .subtitle_downloads
        .rows
        .lock()
        .await
        .retain(|row| !(row.media_file_id == first && row.language == "fin"));
    fixture.search_control.find_only(&[]);
    fixture.at(chrono::Duration::days(2));
    fixture.app.run_subtitle_search_job_settled().await.unwrap();
    let rows = fixture.backoffs_for(&first).await;
    assert_eq!(
        rows.iter()
            .map(|row| (row.language.as_str(), row.empty_searches))
            .collect::<Vec<_>>(),
        vec![("fin", 1), ("swe", 2)]
    );
    assert_eq!(
        retry_after(&rows[0]),
        backoff_epoch() + chrono::Duration::days(2 + 1)
    );
}

#[tokio::test]
async fn subtitle_backoff_stops_applying_when_the_file_or_wanted_languages_change() {
    let fixture = seed_backoff_fixture().await;
    let app = &fixture.app;
    let file = fixture.movie_media_file_id.clone();
    fixture.search_control.find_only(&[]);

    fixture.at(chrono::Duration::zero());
    app.run_subtitle_search_job_settled().await.unwrap();
    fixture.at(chrono::Duration::days(1));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.backoffs_for(&file).await[0].empty_searches, 2);

    // The wanted-language list changes: the old row no longer holds Swedish back.
    fixture.set_languages(&["eng", "swe", "fin"]).await;
    fixture.at(chrono::Duration::days(1) + chrono::Duration::hours(1));
    app.run_subtitle_search_job_settled().await.unwrap();
    let rows = fixture.backoffs_for(&file).await;
    assert_eq!(
        rows.iter()
            .map(|row| (row.language.as_str(), row.empty_searches))
            .collect::<Vec<_>>(),
        vec![("fin", 1), ("swe", 1)]
    );
    assert_eq!(fixture.search_control.searches().len(), 4);

    // The file is replaced at another path: both languages are searched again.
    let movie = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&file)
        .await
        .unwrap()
        .unwrap();
    let replaced = std::path::Path::new(&movie.file_path).with_file_name("Lumen Drift Remux.mkv");
    app.services
        .library
        .media_files
        .update_media_file_path(&file, &replaced.to_string_lossy())
        .await
        .unwrap();
    fixture.at(chrono::Duration::days(1) + chrono::Duration::hours(2));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 6);
    let rows = fixture.backoffs_for(&file).await;
    assert!(
        rows.iter()
            .all(|row| row.empty_searches == 1 && row.file_path == replaced.to_string_lossy())
    );
}

#[tokio::test]
async fn operator_subtitle_search_ignores_the_backoff_and_clears_it_on_download() {
    let (fixture, title_id, episodes) = seed_subtitle_batch().await;
    let app = &fixture.app;
    let movie = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.movie_media_file_id)
        .await
        .unwrap()
        .unwrap();
    app.services
        .catalog
        .titles
        .update_monitored(&movie.title_id, false)
        .await
        .unwrap();
    app.services
        .catalog
        .titles
        .update_monitored(&title_id, true)
        .await
        .unwrap();
    let series_file = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.series_media_file_id)
        .await
        .unwrap()
        .unwrap();
    fixture.at(chrono::Duration::zero());
    let key =
        crate::subtitles::search_backoff::wanted_languages_key(&[wanted("swe"), wanted("eng")]);
    let mut held = crate::subtitles::SubtitleSearchBackoff::after_empty_search(
        None,
        &series_file,
        &wanted("swe"),
        &key,
        &crate::subtitles::search_backoff::enabled_providers_key(["stub-config"]),
        backoff_epoch(),
    );
    held.empty_searches = 4;
    held.retry_after = (backoff_epoch() + chrono::Duration::days(14)).to_rfc3339();
    fixture
        .subtitle_downloads
        .search_backoffs
        .lock()
        .await
        .push(held);

    // The periodic cycle leaves the file alone.
    app.run_subtitle_search_job_settled().await.unwrap();
    assert!(fixture.search_control.searches().is_empty());

    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let run = app
        .start_episode_subtitle_search(&fixture.admin, &title_id, episodes[..2].to_vec())
        .await
        .unwrap();
    let done = wait_subtitle_batch(&mut events, &run.id).await;
    assert_eq!(done.status, crate::JobRunStatus::Completed);
    assert_eq!(
        fixture
            .search_control
            .searches()
            .iter()
            .filter(|(_, language)| language == "swe")
            .count(),
        1
    );
    assert!(
        fixture
            .backoffs_for(&fixture.series_media_file_id)
            .await
            .is_empty()
    );
    assert!(
        fixture
            .subtitle_downloads
            .rows
            .lock()
            .await
            .iter()
            .any(|row| row.media_file_id == fixture.series_media_file_id && row.language == "swe")
    );
}

#[tokio::test]
async fn subtitle_backoff_resets_when_the_providers_asked_change_but_not_the_minimum_score() {
    let mut fixture = seed_backoff_fixture().await;
    let configs = Arc::new(StubSubtitleProviderConfigRepo::with_configs(vec![
        stub_provider_config(),
    ]));
    fixture.app = fixture
        .app
        .with_test_overrides(|services| services.with_subtitle_provider_configs(configs.clone()));
    let app = &fixture.app;
    let file = fixture.movie_media_file_id.clone();
    fixture.search_control.find_only(&[]);

    fixture.at(chrono::Duration::zero());
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 1);
    let held = fixture.backoffs_for(&file).await;
    assert_eq!(held[0].empty_searches, 1);

    // Only the minimum score changes: the file stays backed off, and the tick
    // searches nothing and writes nothing.
    app.upsert_system_setting_json("subtitles.minimum_score_movie", &10, None)
        .await
        .unwrap();
    let writes = fixture.backoff_writes();
    fixture.at(chrono::Duration::hours(1));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 1);
    assert_eq!(fixture.backoff_writes(), writes);
    assert_eq!(fixture.backoffs_for(&file).await, held);

    // A provider is added: the next tick asks both providers again.
    let mut ashgrove = stub_provider_config();
    ashgrove.id = "ashgrove-config".to_string();
    ashgrove.name = "Ashgrove subtitles".to_string();
    configs.configs.lock().await.push(ashgrove);
    fixture.at(chrono::Duration::hours(2));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 3);
    let rows = fixture.backoffs_for(&file).await;
    assert_eq!(rows[0].empty_searches, 1);
    assert_eq!(rows[0].enabled_providers, "ashgrove-config,stub-config");

    // Held again under the new set: an idle tick does nothing.
    let writes = fixture.backoff_writes();
    fixture.at(chrono::Duration::hours(3));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 3);
    assert_eq!(fixture.backoff_writes(), writes);

    // A provider is removed: the next tick searches again.
    configs
        .configs
        .lock()
        .await
        .retain(|config| config.id != "ashgrove-config");
    fixture.at(chrono::Duration::hours(4));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 4);
    let rows = fixture.backoffs_for(&file).await;
    assert_eq!(rows[0].empty_searches, 1);
    assert_eq!(rows[0].enabled_providers, "stub-config");
}

// ── A subtitle Scryer did not download at the destination ─────────────────

impl SubtitleFixture {
    fn downloads(&self) -> usize {
        self.search_control
            .downloads
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Writes an operator's subtitle where a Swedish download of the movie
    /// in `format` would land, and returns its path.
    async fn place_operator_subtitle(&self, format: &str) -> std::path::PathBuf {
        let movie = self
            .app
            .services
            .library
            .media_files
            .get_media_file_by_id(&self.movie_media_file_id)
            .await
            .unwrap()
            .unwrap();
        let path = crate::subtitles::download::build_subtitle_path(
            std::path::Path::new(&movie.file_path),
            "swe",
            format,
            false,
            false,
        );
        std::fs::write(&path, b"operator subtitle").unwrap();
        path
    }

    async fn swedish_rows(&self) -> usize {
        self.subtitle_downloads
            .rows
            .lock()
            .await
            .iter()
            .filter(|row| row.language == "swe")
            .count()
    }
}

#[tokio::test]
async fn automatic_search_downloads_nothing_onto_an_operators_subtitle_and_backs_off() {
    let fixture = seed_backoff_fixture().await;
    let app = &fixture.app;
    let file = fixture.movie_media_file_id.clone();
    let operator = fixture.place_operator_subtitle("srt").await;

    fixture.at(chrono::Duration::zero());
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 1);
    assert_eq!(fixture.downloads(), 0, "no provider download is spent");
    let rows = fixture.backoffs_for(&file).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].language, "swe");
    assert_eq!(rows[0].empty_searches, 1);

    // The language waits out the backoff like an empty search.
    fixture.at(chrono::Duration::hours(1));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 1);
    assert_eq!(fixture.downloads(), 0);

    assert_eq!(std::fs::read(&operator).unwrap(), b"operator subtitle");
    assert_eq!(fixture.swedish_rows().await, 0);
}

#[tokio::test]
async fn a_refused_save_in_another_format_backs_off_instead_of_failing_every_cycle() {
    let fixture = seed_backoff_fixture().await;
    let app = &fixture.app;
    let file = fixture.movie_media_file_id.clone();
    *fixture.search_control.download_format.lock().unwrap() = Some("ass");
    let operator = fixture.place_operator_subtitle("ass").await;

    fixture.at(chrono::Duration::zero());
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(
        fixture.downloads(),
        1,
        "the format is only known once fetched"
    );
    let rows = fixture.backoffs_for(&file).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].language, "swe");

    fixture.at(chrono::Duration::hours(1));
    app.run_subtitle_search_job_settled().await.unwrap();
    assert_eq!(fixture.search_control.searches().len(), 1);
    assert_eq!(fixture.downloads(), 1);

    assert_eq!(std::fs::read(&operator).unwrap(), b"operator subtitle");
    assert_eq!(fixture.swedish_rows().await, 0);
}

#[tokio::test]
async fn a_manual_download_onto_an_unrecorded_subtitle_is_refused_before_the_provider_is_asked() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let operator = fixture.place_operator_subtitle("srt").await;

    let result = fixture
        .app
        .download_subtitle_for_media_file(
            &fixture.admin,
            DownloadSubtitleForMediaFileRequest {
                language: "swe".to_string(),
                ..download_request(&fixture.movie_media_file_id)
            },
        )
        .await;

    assert_eq!(
        result
            .unwrap_err()
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ExistingSubtitleNotDownloaded)
    );
    assert_eq!(fixture.downloads(), 0);
    assert_eq!(std::fs::read(&operator).unwrap(), b"operator subtitle");
    assert_eq!(fixture.swedish_rows().await, 0);
}

#[cfg(unix)]
#[tokio::test]
async fn deleting_a_linked_subtitle_removes_the_link_and_never_its_target() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let row = crate::SubtitleDownloadRepository::get(
        fixture.subtitle_downloads.as_ref(),
        &fixture.movie_subtitle_id,
    )
    .await
    .unwrap()
    .unwrap();
    let link = std::path::PathBuf::from(&row.file_path);
    let target = fixture
        ._tempdir
        .path()
        .join("elsewhere/Lumen Drift.eng.srt");
    let target_neighbour = target.with_file_name("keep-me.srt");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, b"linked subtitle").unwrap();
    std::fs::write(&target_neighbour, b"unrelated").unwrap();
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let video = link.with_file_name("Lumen Drift.mkv");

    let preview = fixture
        .app
        .preview_delete_external_subtitle_file(&fixture.admin, &fixture.movie_subtitle_id)
        .await
        .expect("preview");
    fixture
        .app
        .delete_external_subtitle(
            &fixture.admin,
            &fixture.movie_subtitle_id,
            &preview.fingerprint,
            None,
        )
        .await
        .expect("delete the linked subtitle");

    assert!(
        std::fs::symlink_metadata(&link).is_err(),
        "the link is gone"
    );
    assert_eq!(std::fs::read(&target).unwrap(), b"linked subtitle");
    assert_eq!(std::fs::read(&target_neighbour).unwrap(), b"unrelated");
    assert_eq!(std::fs::read(&video).unwrap(), b"video");
}

// ── Missing-subtitle list ─────────────────────────────────────────────────

/// The fixture with an event log the list can follow, and its list worked
/// out once. Returns the movie's title id.
async fn seed_missing_fixture() -> (SubtitleFixture, String) {
    let mut fixture = seed_fixture(true, StubProviders::Ready).await;
    let events = Arc::new(MockDomainEventRepo::default());
    fixture.app = fixture
        .app
        .with_test_overrides(|services| services.with_domain_events(events.clone()));
    fixture
        .app
        .repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
        .await
        .expect("work out the list");
    let movie_title_id = fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.movie_media_file_id)
        .await
        .unwrap()
        .unwrap()
        .title_id;
    (fixture, movie_title_id)
}

/// The stored row of one file: whether it is monitored and the languages it
/// misses.
async fn missing_row(
    app: &AppUseCase,
    title_id: &str,
    media_file_id: &str,
) -> Option<(bool, Vec<String>)> {
    app.services
        .workflow
        .subtitle_wanted
        .list_subtitle_missing_for_titles(&[title_id.to_string()])
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.media_file_id == media_file_id)
        .map(|row| {
            (
                row.monitored,
                row.missing
                    .iter()
                    .map(|language| language.code.clone())
                    .collect(),
            )
        })
}

async fn series_title_id(fixture: &SubtitleFixture) -> String {
    fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.series_media_file_id)
        .await
        .unwrap()
        .unwrap()
        .title_id
}

fn subtitle_settings_with(languages: &[&str]) -> UpdateSubtitleSettings {
    UpdateSubtitleSettings {
        enabled: true,
        languages: languages.iter().map(|code| wanted(code)).collect(),
        legacy_exclude_positions: Vec::new(),
        auto_download_on_import: false,
        minimum_score_series: 90,
        minimum_score_movie: 70,
        search_interval_hours: 6,
        include_ai_translated: false,
        include_machine_translated: false,
        sync_enabled: false,
        sync_threshold_series: 90,
        sync_threshold_movie: 70,
        sync_max_offset_seconds: 60,
        count_embedded_image_subtitles: None,
        upgrade_enabled: None,
        upgrade_window_days: None,
        clean_downloaded_subtitles: None,
        ocr_enabled: None,
        ocr_backlog_time: None,
        ocr_backlog_hours: None,
    }
}

/// A client from before the Accept mode reads the languages and saves them
/// back with only the old flag, which reads Accept as false: the stored
/// Accept stays, Require stays, and nothing changes. A new client's Exclude
/// is still saved as Exclude.
#[tokio::test]
async fn a_save_by_an_old_client_of_what_it_read_leaves_the_profile_unchanged() {
    use crate::subtitles::wanted::{SubtitleHearingImpaired, SubtitleLanguagePref};
    let (fixture, _) = seed_missing_fixture().await;
    let app = &fixture.app;
    let pref = |code: &str, hearing_impaired, forced| SubtitleLanguagePref {
        code: code.to_string(),
        hearing_impaired,
        forced,
    };
    let stored = vec![
        pref("eng", SubtitleHearingImpaired::Accept, false),
        pref("eng", SubtitleHearingImpaired::Exclude, true),
        pref("fra", SubtitleHearingImpaired::Require, false),
        pref("swe", SubtitleHearingImpaired::Exclude, false),
    ];
    let mut settings = subtitle_settings_with(&[]);
    settings.languages = stored.clone();
    app.update_subtitle_settings(&fixture.admin, settings.clone())
        .await
        .unwrap();
    let before = app.default_subtitle_profile().await.unwrap();
    assert_eq!(before.languages(), stored);

    // What an old client sends back: the flag is true only for Require.
    let old_client = stored
        .iter()
        .map(|language| SubtitleLanguagePref {
            hearing_impaired: SubtitleHearingImpaired::from_legacy_flag(
                language.hearing_impaired == SubtitleHearingImpaired::Require,
            ),
            ..language.clone()
        })
        .collect::<Vec<_>>();
    let legacy_exclude_positions = stored
        .iter()
        .enumerate()
        .filter(|(_, language)| language.hearing_impaired != SubtitleHearingImpaired::Require)
        .map(|(position, _)| position)
        .collect::<Vec<_>>();
    let saved = app
        .update_subtitle_settings(
            &fixture.admin,
            UpdateSubtitleSettings {
                languages: old_client.clone(),
                legacy_exclude_positions,
                ..settings.clone()
            },
        )
        .await
        .unwrap();
    assert_eq!(saved.languages, stored);
    assert_eq!(app.default_subtitle_profile().await.unwrap(), before);

    // The same list from a client that states the mode is saved as stated.
    let saved = app
        .update_subtitle_settings(
            &fixture.admin,
            UpdateSubtitleSettings {
                languages: old_client.clone(),
                legacy_exclude_positions: Vec::new(),
                ..settings
            },
        )
        .await
        .unwrap();
    assert_eq!(
        saved.languages[0],
        pref("eng", SubtitleHearingImpaired::Exclude, false)
    );
}

fn english_only() -> crate::subtitles::profiles::SubtitleProfileInput {
    crate::subtitles::profiles::SubtitleProfileInput {
        name: "English only".to_string(),
        items: vec![crate::subtitles::profiles::SubtitleProfileItem {
            language: wanted("eng"),
            audio: crate::subtitles::profiles::SubtitleAudioCondition::Any,
        }],
        cutoff: crate::subtitles::profiles::SubtitleProfileCutoff::None,
    }
}

#[tokio::test]
async fn the_missing_list_follows_downloads_deletes_and_monitoring() {
    let (fixture, movie_title_id) = seed_missing_fixture().await;
    let app = &fixture.app;
    let movie = fixture.movie_media_file_id.as_str();
    assert_eq!(
        missing_row(app, &movie_title_id, movie).await,
        Some((true, vec!["swe".to_string()]))
    );
    // Nothing changed: the repair pass writes nothing.
    assert_eq!(
        app.repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
            .await
            .unwrap(),
        0
    );

    // A manual download of the missing language clears the row.
    app.download_subtitle_for_media_file(
        &fixture.admin,
        DownloadSubtitleForMediaFileRequest {
            language: "swe".to_string(),
            provider_file_id: "stub-file-swe".to_string(),
            ..download_request(movie)
        },
    )
    .await
    .expect("download swe");
    app.settle_subtitle_missing().await.unwrap();
    assert_eq!(missing_row(app, &movie_title_id, movie).await, None);

    // Deleting a subtitle puts its language back on the list.
    let preview = app
        .preview_delete_external_subtitle_file(&fixture.admin, &fixture.movie_subtitle_id)
        .await
        .unwrap();
    app.delete_external_subtitle(
        &fixture.admin,
        &fixture.movie_subtitle_id,
        &preview.fingerprint,
        None,
    )
    .await
    .expect("delete eng");
    app.settle_subtitle_missing().await.unwrap();
    assert_eq!(
        missing_row(app, &movie_title_id, movie).await,
        Some((true, vec!["eng".to_string()]))
    );

    // Unmonitoring the title keeps the row but takes it out of the search.
    app.set_title_monitored(&fixture.admin, &movie_title_id, false)
        .await
        .unwrap();
    app.settle_subtitle_missing().await.unwrap();
    assert_eq!(
        missing_row(app, &movie_title_id, movie).await,
        Some((false, vec!["eng".to_string()]))
    );
    assert_eq!(
        app.repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
            .await
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn the_missing_list_follows_profile_changes_and_a_profile_in_use_is_kept() {
    let (fixture, movie_title_id) = seed_missing_fixture().await;
    let app = &fixture.app;
    let series_title_id = series_title_id(&fixture).await;
    let movie = fixture.movie_media_file_id.as_str();
    let series = fixture.series_media_file_id.as_str();

    // A title profile that wants only the language the movie has.
    let profile = app
        .create_subtitle_profile(&fixture.admin, english_only())
        .await
        .unwrap();
    app.set_title_subtitle_profile(&fixture.admin, &movie_title_id, Some(&profile.id))
        .await
        .unwrap();
    app.settle_subtitle_missing().await.unwrap();
    assert_eq!(missing_row(app, &movie_title_id, movie).await, None);
    assert_eq!(
        missing_row(app, &series_title_id, series).await,
        Some((true, vec!["swe".to_string()]))
    );

    // Used by a title: refused, with the title's name.
    let movie_title = app
        .services
        .catalog
        .titles
        .get_by_id(&movie_title_id)
        .await
        .unwrap()
        .unwrap();
    let error = app
        .delete_subtitle_profile(&fixture.admin, &profile.id)
        .await
        .expect_err("a profile a title uses is kept");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ProfileInUse)
    );
    assert_eq!(
        error.refusal_facts(),
        [crate::RefusalFact::new("titleName", movie_title.name)]
    );

    // A library profile reaches the titles that have none of their own.
    app.set_library_subtitle_profile(
        &fixture.admin,
        &fixture.series_library_id,
        Some(&profile.id),
    )
    .await
    .unwrap();
    app.settle_subtitle_missing().await.unwrap();
    assert_eq!(missing_row(app, &series_title_id, series).await, None);

    // Used by a library: refused, with the library's name.
    let library = app
        .services
        .catalog
        .libraries
        .get_by_id(&fixture.series_library_id)
        .await
        .unwrap()
        .unwrap();
    let error = app
        .delete_subtitle_profile(&fixture.admin, &profile.id)
        .await
        .expect_err("a profile in use is kept");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ProfileInUse)
    );
    assert_eq!(
        error.refusal_facts(),
        [crate::RefusalFact::new("libraryName", library.name)]
    );
    let error = app
        .delete_subtitle_profile(
            &fixture.admin,
            crate::subtitles::profiles::DEFAULT_SUBTITLE_PROFILE_ID,
        )
        .await
        .expect_err("the default profile is kept");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ProfileDefaultNotDeletable)
    );

    // Back on the default, then a change to the default's languages.
    app.set_title_subtitle_profile(&fixture.admin, &movie_title_id, None)
        .await
        .unwrap();
    app.settle_subtitle_missing().await.unwrap();
    assert_eq!(
        missing_row(app, &movie_title_id, movie).await,
        Some((true, vec!["swe".to_string()]))
    );
    app.update_subtitle_settings(&fixture.admin, subtitle_settings_with(&["eng"]))
        .await
        .unwrap();
    app.settle_subtitle_missing().await.unwrap();
    assert_eq!(missing_row(app, &movie_title_id, movie).await, None);

    // Unassigned, it can go.
    app.set_library_subtitle_profile(&fixture.admin, &fixture.series_library_id, None)
        .await
        .unwrap();
    app.delete_subtitle_profile(&fixture.admin, &profile.id)
        .await
        .expect("an unused profile is deleted");
}

#[tokio::test]
async fn the_automatic_search_reads_only_the_stored_rows() {
    let (fixture, _) = seed_missing_fixture().await;
    let app = &fixture.app;
    app.services
        .workflow
        .subtitle_wanted
        .apply_subtitle_missing_changes(&[], std::slice::from_ref(&fixture.movie_media_file_id))
        .await
        .unwrap();

    app.run_subtitle_search_job().await.unwrap();
    let searched = fixture
        .search_control
        .searches()
        .into_iter()
        .map(|(title, _)| title)
        .collect::<HashSet<_>>();
    assert!(searched.contains("Harbor Lantern"), "{searched:?}");
    assert!(!searched.contains("Lumen Drift"), "{searched:?}");
}

#[tokio::test]
async fn the_repair_pass_removes_rows_of_a_title_that_is_gone() {
    let (fixture, _) = seed_missing_fixture().await;
    let app = &fixture.app;
    let orphan = crate::subtitles::missing::SubtitleMissingRow {
        media_file_id: "file-gone".to_string(),
        title_id: "title-gone".to_string(),
        library_id: "library-gone".to_string(),
        facet: "movie".to_string(),
        monitored: true,
        sort_title: "gone".to_string(),
        position: Default::default(),
        missing: vec![wanted("swe")],
        due_at: crate::subtitles::missing::due_now(),
        ocr_state: None,
        ocr_failure_reason: None,
    };
    let repo = app.services.workflow.subtitle_wanted.clone();
    repo.apply_subtitle_missing_changes(&[orphan], &[])
        .await
        .unwrap();
    assert_eq!(
        app.repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
            .await
            .unwrap(),
        1
    );
    assert!(
        repo.list_subtitle_missing_for_titles(&["title-gone".to_string()])
            .await
            .unwrap()
            .is_empty()
    );
}

/// A backoff written with sub-second precision moves its row to the next
/// whole second, so the row a recompute works out equals the one stored and
/// later recomputes and repairs write nothing.
#[tokio::test]
async fn a_backoff_with_nanoseconds_is_written_once() {
    use chrono::TimeZone;
    let (fixture, movie_title_id) = seed_missing_fixture().await;
    let app = &fixture.app;
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&movie_title_id)
        .await
        .unwrap()
        .unwrap();
    let profile = app.subtitle_profile_for_title(&title).await.unwrap();
    let file = app
        .services
        .library
        .media_files
        .list_media_files_for_titles(std::slice::from_ref(&movie_title_id))
        .await
        .unwrap()
        .into_iter()
        .find(|file| file.id == fixture.movie_media_file_id)
        .unwrap();
    let pref = profile
        .languages()
        .into_iter()
        .find(|language| language.code == "swe")
        .unwrap();
    let providers_key = app
        .subtitle_providers_keys()
        .await
        .unwrap()
        .remove("movie")
        .unwrap_or_default();
    let searched_at = chrono::Utc
        .timestamp_opt(1_900_000_000, 123_456_789)
        .unwrap();
    let backoff = crate::subtitles::SubtitleSearchBackoff::after_empty_search(
        None,
        &file,
        &pref,
        &crate::subtitles::search_backoff::wanted_languages_key(&profile.languages()),
        &providers_key,
        searched_at,
    );
    assert!(backoff.retry_after.contains(".123456789"));
    app.services
        .workflow
        .subtitle_downloads
        .apply_search_backoffs(&file.id, std::slice::from_ref(&backoff), &[])
        .await
        .unwrap();

    let ids = vec![movie_title_id.clone()];
    assert_eq!(app.recompute_subtitle_missing(&ids).await.unwrap(), 1);
    assert_eq!(app.recompute_subtitle_missing(&ids).await.unwrap(), 0);
    assert_eq!(
        app.repair_subtitle_missing(&tokio_util::sync::CancellationToken::new())
            .await
            .unwrap(),
        0
    );
    let row = app
        .services
        .workflow
        .subtitle_wanted
        .list_subtitle_missing_for_titles(&ids)
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.media_file_id == file.id)
        .unwrap();
    let retry_after = chrono::DateTime::parse_from_rfc3339(&backoff.retry_after)
        .unwrap()
        .with_timezone(&chrono::Utc);
    assert!(
        row.due_at >= retry_after,
        "never due before the backoff ends"
    );
    assert_eq!(row.due_at.timestamp_subsec_nanos(), 0);
    assert!(row.due_at - retry_after < chrono::Duration::seconds(1));
}

// ── Manual tools ──────────────────────────────────────────────────────────

fn upload_request(
    media_file_id: &str,
    language: &str,
    content: &[u8],
) -> crate::subtitles::manual::UploadSubtitleRequest {
    crate::subtitles::manual::UploadSubtitleRequest {
        media_file_id: media_file_id.to_string(),
        language: language.to_string(),
        forced: false,
        hearing_impaired: false,
        file_name: "synthetic-upload.srt".to_string(),
        content: content.to_vec(),
    }
}

const SYNTHETIC_SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nSynthetic line\n";

fn folder_names(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("read title folder")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn an_upload_needs_manage_subtitles_and_never_replaces_a_file() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let existing = fixture
        .subtitle_downloads
        .get(&fixture.movie_subtitle_id)
        .await
        .unwrap()
        .expect("seeded subtitle");
    let existing_path = std::path::PathBuf::from(&existing.file_path);
    let folder = existing_path.parent().unwrap().to_path_buf();

    assert_unauthorized(
        fixture
            .app
            .upload_subtitle(
                &viewer_for(library),
                upload_request(&fixture.movie_media_file_id, "swe", SYNTHETIC_SRT),
            )
            .await,
        "view-only upload",
    );
    assert_unauthorized(
        fixture
            .app
            .upload_subtitle(
                &subtitle_manager_for(library),
                upload_request(&fixture.series_media_file_id, "swe", SYNTHETIC_SRT),
            )
            .await,
        "upload into another library",
    );

    let uploaded = fixture
        .app
        .upload_subtitle(
            &subtitle_manager_for(library),
            upload_request(&fixture.movie_media_file_id, "sv", SYNTHETIC_SRT),
        )
        .await
        .expect("upload");
    assert_eq!(uploaded.source_kind, ExternalSubtitleSourceKind::Discovered);
    assert_eq!(uploaded.language, "swe");
    assert_eq!(uploaded.provider, None);
    let uploaded_path = folder.join("Lumen Drift.swe.srt");
    assert_eq!(std::path::PathBuf::from(&uploaded.file_path), uploaded_path);
    assert_eq!(std::fs::read(&uploaded_path).unwrap(), SYNTHETIC_SRT);
    assert!(
        fixture
            .subtitle_downloads
            .get(&uploaded.id)
            .await
            .unwrap()
            .is_some(),
        "the upload is recorded"
    );

    // The name is taken by the seeded subtitle: refused, and it is kept.
    let refused = fixture
        .app
        .upload_subtitle(
            &subtitle_manager_for(library),
            upload_request(&fixture.movie_media_file_id, "eng", SYNTHETIC_SRT),
        )
        .await
        .expect_err("a taken name is refused");
    assert_eq!(
        refused
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::UploadDestinationTaken)
    );
    assert_eq!(std::fs::read(&existing_path).unwrap(), b"subtitle");
    assert_eq!(
        folder_names(&folder),
        [
            "Lumen Drift.eng.srt",
            "Lumen Drift.mkv",
            "Lumen Drift.swe.srt"
        ],
        "nothing else is left in the folder"
    );
    assert_eq!(
        std::fs::read(folder.join("Lumen Drift.mkv")).unwrap(),
        b"video"
    );

    for (name, content, reason) in [
        (
            "synthetic.srt",
            &b""[..],
            crate::SubtitleReason::UploadEmpty,
        ),
        (
            "synthetic.sub",
            &b"{1}{2}line"[..],
            crate::SubtitleReason::UploadFormatUnsupported,
        ),
    ] {
        let mut request = upload_request(&fixture.movie_media_file_id, "fin", content);
        request.file_name = name.to_string();
        let error = fixture
            .app
            .upload_subtitle(&subtitle_manager_for(library), request)
            .await
            .expect_err("refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(reason),
            "{name}"
        );
    }
    let mut too_large = upload_request(&fixture.movie_media_file_id, "fin", SYNTHETIC_SRT);
    too_large.content = vec![b'x'; crate::subtitles::manual::MAX_MANUAL_SUBTITLE_BYTES + 1];
    assert_eq!(
        fixture
            .app
            .upload_subtitle(&subtitle_manager_for(library), too_large)
            .await
            .expect_err("too large")
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::UploadTooLarge)
    );
    assert!(!folder.join("Lumen Drift.fin.srt").exists());

    let unknown_language = fixture
        .app
        .upload_subtitle(
            &subtitle_manager_for(library),
            upload_request(&fixture.movie_media_file_id, "zz9", SYNTHETIC_SRT),
        )
        .await
        .expect_err("an unknown language is refused");
    assert_eq!(
        unknown_language
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::SubtitleLanguageCodeInvalid)
    );
    assert!(!folder.join("Lumen Drift.zz9.srt").exists());
}

#[tokio::test]
async fn preview_and_shift_read_the_subtitle_and_change_nothing() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let existing = fixture
        .subtitle_downloads
        .get(&fixture.movie_subtitle_id)
        .await
        .unwrap()
        .expect("seeded subtitle");
    let path = std::path::PathBuf::from(&existing.file_path);
    std::fs::write(&path, SYNTHETIC_SRT).unwrap();

    assert_unauthorized(
        fixture
            .app
            .preview_subtitle(&viewer_for(library), &fixture.movie_subtitle_id)
            .await,
        "view-only preview",
    );
    assert_unauthorized(
        fixture
            .app
            .preview_subtitle_shift(
                &subtitle_manager_for(library),
                &fixture.series_subtitle_id,
                0,
            )
            .await,
        "shift in another library",
    );

    let preview = fixture
        .app
        .preview_subtitle(&subtitle_manager_for(library), &fixture.movie_subtitle_id)
        .await
        .expect("preview");
    assert_eq!(preview.text.as_bytes(), SYNTHETIC_SRT);
    assert_eq!(preview.format, "srt");
    assert!(!preview.truncated);

    let shifted = fixture
        .app
        .preview_subtitle_shift(
            &subtitle_manager_for(library),
            &fixture.movie_subtitle_id,
            1_250,
        )
        .await
        .expect("shift preview");
    assert_eq!(shifted.shifted_cues, Some(1));
    assert_eq!(
        shifted.text,
        "1\n00:00:02,250 --> 00:00:03,250\nSynthetic line\n"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        SYNTHETIC_SRT,
        "the file is unchanged"
    );

    assert_eq!(
        fixture
            .app
            .preview_subtitle_shift(
                &subtitle_manager_for(library),
                &fixture.movie_subtitle_id,
                crate::subtitles::timing::MAX_SUBTITLE_SHIFT_MS + 1,
            )
            .await
            .expect_err("out of range")
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ShiftOutOfRange)
    );
}

#[tokio::test]
async fn a_resync_refuses_targets_it_cannot_use() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let request = |reference: Option<&str>, audio: Option<usize>, embedded: Option<usize>| {
        crate::subtitles::manual::SubtitleResyncRequest {
            subtitle_id: fixture.movie_subtitle_id.clone(),
            audio_stream: audio,
            reference_subtitle_id: reference.map(str::to_string),
            embedded_subtitle_stream: embedded,
        }
    };

    assert_unauthorized(
        fixture
            .app
            .preview_subtitle_resync(&viewer_for(library), request(None, None, None))
            .await,
        "view-only re-sync",
    );
    let cases = [
        (
            request(Some(&fixture.movie_subtitle_id), None, None),
            crate::SubtitleReason::ResyncReferenceInvalid,
        ),
        (
            request(Some(&fixture.series_subtitle_id), None, None),
            crate::SubtitleReason::ResyncReferenceInvalid,
        ),
        (
            request(None, None, Some(0)),
            crate::SubtitleReason::ResyncReferenceInvalid,
        ),
        (
            request(None, Some(0), None),
            crate::SubtitleReason::ResyncAudioTrackInvalid,
        ),
        // Valid targets, but the stub plugin host has no sync engine.
        (
            request(None, None, None),
            crate::SubtitleReason::SyncPluginUnavailable,
        ),
    ];
    for (index, (request, reason)) in cases.into_iter().enumerate() {
        let error = fixture
            .app
            .preview_subtitle_resync(&subtitle_manager_for(library), request)
            .await
            .expect_err("refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(reason),
            "case {index}"
        );
    }
}

#[tokio::test]
async fn an_upload_that_cannot_be_recorded_takes_back_only_its_own_file() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let existing = fixture
        .subtitle_downloads
        .get(&fixture.movie_subtitle_id)
        .await
        .unwrap()
        .expect("seeded subtitle");
    let folder = std::path::PathBuf::from(&existing.file_path)
        .parent()
        .unwrap()
        .to_path_buf();
    // A neighbour at another name, not recorded anywhere.
    std::fs::write(folder.join("Lumen Drift.fin.srt"), b"neighbour").unwrap();
    fixture
        .subtitle_downloads
        .fail_insert
        .store(true, std::sync::atomic::Ordering::SeqCst);

    let error = fixture
        .app
        .upload_subtitle(
            &subtitle_manager_for(library),
            upload_request(&fixture.movie_media_file_id, "sv", SYNTHETIC_SRT),
        )
        .await
        .expect_err("recording fails");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::UploadNotRecorded)
    );
    assert_eq!(
        folder_names(&folder),
        [
            "Lumen Drift.eng.srt",
            "Lumen Drift.fin.srt",
            "Lumen Drift.mkv"
        ],
        "the unrecorded upload is gone and nothing else is"
    );
    assert_eq!(std::fs::read(&existing.file_path).unwrap(), b"subtitle");
    assert_eq!(
        std::fs::read(folder.join("Lumen Drift.fin.srt")).unwrap(),
        b"neighbour"
    );

    // A retry is not refused by the first attempt's file.
    fixture
        .subtitle_downloads
        .fail_insert
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let uploaded = fixture
        .app
        .upload_subtitle(
            &subtitle_manager_for(library),
            upload_request(&fixture.movie_media_file_id, "sv", SYNTHETIC_SRT),
        )
        .await
        .expect("the retry is saved");
    assert_eq!(std::fs::read(&uploaded.file_path).unwrap(), SYNTHETIC_SRT);
}

#[tokio::test]
async fn an_unrecorded_upload_keeps_a_file_that_changed_since() {
    let tempdir = tempfile::tempdir().unwrap();
    let path = tempdir.path().join("Lumen Drift.swe.srt");
    std::fs::write(&path, b"someone else's subtitle").unwrap();
    let neighbour = tempdir.path().join("Lumen Drift.eng.srt");
    std::fs::write(&neighbour, SYNTHETIC_SRT).unwrap();

    let removed = crate::subtitles::manual::remove_unrecorded_upload(
        path.clone(),
        blake3::hash(SYNTHETIC_SRT),
    )
    .await;
    assert!(!removed);
    assert_eq!(std::fs::read(&path).unwrap(), b"someone else's subtitle");
    assert_eq!(std::fs::read(&neighbour).unwrap(), SYNTHETIC_SRT);
}

/// The movie fixture's subtitle folder with SRT content in the subtitle and
/// neighbours beside it: the video, another language and the next part.
async fn adjustable_movie(
    fixture: &SubtitleFixture,
) -> (std::path::PathBuf, Vec<(std::path::PathBuf, Vec<u8>)>) {
    let record = fixture
        .subtitle_downloads
        .get(&fixture.movie_subtitle_id)
        .await
        .unwrap()
        .expect("seeded subtitle");
    let path = std::path::PathBuf::from(&record.file_path);
    std::fs::write(&path, SYNTHETIC_SRT).unwrap();
    let folder = path.parent().unwrap().to_path_buf();
    let neighbours = vec![
        (folder.join("Lumen Drift.mkv"), b"video".to_vec()),
        (
            folder.join("Lumen Drift.swe.srt"),
            b"swedish neighbour".to_vec(),
        ),
        (
            folder.join("Lumen Drift Part 2.eng.srt"),
            b"next part".to_vec(),
        ),
    ];
    for (neighbour, bytes) in &neighbours {
        std::fs::write(neighbour, bytes).unwrap();
    }
    (path, neighbours)
}

fn assert_neighbours_kept(neighbours: &[(std::path::PathBuf, Vec<u8>)]) {
    for (path, bytes) in neighbours {
        assert_eq!(
            &std::fs::read(path).expect("neighbour kept"),
            bytes,
            "{}",
            path.display()
        );
    }
}

/// Every file under a `.scryer-recycle` folder below `root`.
fn recycled_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path
                .components()
                .any(|part| part.as_os_str() == ".scryer-recycle")
            {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn recycled_with(root: &std::path::Path, bytes: &[u8]) -> usize {
    recycled_files(root)
        .iter()
        .filter(|path| std::fs::read(path).is_ok_and(|content| content == bytes))
        .count()
}

#[tokio::test]
async fn applying_a_shift_puts_what_was_previewed_in_place_and_the_old_file_in_the_bin() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let manager = subtitle_manager_for(library);

    let preview = fixture
        .app
        .preview_subtitle_shift(&manager, &fixture.movie_subtitle_id, 1500)
        .await
        .expect("preview");
    let applied = fixture
        .app
        .apply_subtitle_shift(
            &manager,
            &fixture.movie_subtitle_id,
            1500,
            &preview.content_hash,
        )
        .await
        .expect("apply");

    assert_eq!(applied.id, fixture.movie_subtitle_id, "same record");
    assert_eq!(
        std::path::PathBuf::from(&applied.file_path),
        path,
        "same name"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), preview.text);
    let root = fixture._tempdir.path();
    assert_eq!(
        recycled_with(root, SYNTHETIC_SRT),
        1,
        "the old file is in the bin"
    );
    assert!(
        recycled_files(root)
            .iter()
            .any(|file| std::fs::read_to_string(file)
                .is_ok_and(|text| text
                    .contains(crate::subtitles::upgrade::SUBTITLE_ADJUSTED_RECYCLE_REASON))),
        "kept under its own reason"
    );
    assert_eq!(
        *fixture.subtitle_downloads.adjusted.lock().await,
        vec![(fixture.movie_subtitle_id.clone(), None)],
        "recorded once, which also ends its upgrades"
    );
    assert_neighbours_kept(&neighbours);
}

/// An adjusted subtitle keeps its record and provider details, is never
/// overwritten by a later download or taken over by discovery, can be
/// adjusted again, and can still be deleted and blocklisted.
#[tokio::test]
async fn an_adjusted_subtitle_is_kept_from_downloads_and_discovery_but_stays_managed() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let manager = subtitle_manager_for(library);
    let app = &fixture.app;
    let id = fixture.movie_subtitle_id.clone();
    let record = || async {
        crate::SubtitleDownloadRepository::get(fixture.subtitle_downloads.as_ref(), &id)
            .await
            .unwrap()
            .expect("subtitle row")
    };

    let first = app
        .preview_subtitle_shift(&manager, &id, 1500)
        .await
        .expect("preview");
    app.apply_subtitle_shift(&manager, &id, 1500, &first.content_hash)
        .await
        .expect("apply");
    let adjusted = record().await;
    assert_eq!(adjusted.source_kind, ExternalSubtitleSourceKind::Adjusted);
    assert_eq!(adjusted.provider.as_deref(), Some(STUB_PROVIDER_TYPE));
    assert_eq!(adjusted.provider_file_id.as_deref(), Some("stub-file-1"));

    // A second adjustment works on the adjusted file; the first result goes
    // to the bin.
    let second = app
        .preview_subtitle_shift(&manager, &id, 500)
        .await
        .expect("preview again");
    app.apply_subtitle_shift(&manager, &id, 500, &second.content_hash)
        .await
        .expect("apply again");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), second.text);
    let root = fixture._tempdir.path();
    assert_eq!(recycled_with(root, first.text.as_bytes()), 1);
    assert_eq!(
        record().await.source_kind,
        ExternalSubtitleSourceKind::Adjusted
    );

    // A download to the same name is refused before the provider is asked.
    let refused = app
        .download_subtitle_for_media_file(
            &fixture.admin,
            download_request(&fixture.movie_media_file_id),
        )
        .await;
    assert_eq!(
        refused
            .unwrap_err()
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ExistingSubtitleNotDownloaded)
    );
    assert_eq!(fixture.downloads(), 0);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), second.text);

    // Discovery leaves its record as it is and adds none at its path.
    let video = neighbours[0].0.clone();
    crate::subtitles::external::reconcile_external_subtitles_for_media_file(
        app,
        &adjusted.title_id,
        &fixture.movie_media_file_id,
        None,
        &video,
    )
    .await
    .expect("reconcile");
    let at_path = crate::SubtitleDownloadRepository::list_for_media_file(
        fixture.subtitle_downloads.as_ref(),
        &fixture.movie_media_file_id,
    )
    .await
    .unwrap()
    .into_iter()
    .filter(|row| row.file_path == adjusted.file_path)
    .collect::<Vec<_>>();
    assert_eq!(at_path.len(), 1, "{at_path:?}");
    assert_eq!(at_path[0].id, id);
    assert_eq!(at_path[0].source_kind, ExternalSubtitleSourceKind::Adjusted);
    assert_eq!(at_path[0].provider, adjusted.provider);
    assert_eq!(at_path[0].provider_file_id, adjusted.provider_file_id);
    assert_eq!(at_path[0].score, adjusted.score);

    // It can still be deleted and blocklisted by its provider details.
    let preview = app
        .preview_delete_external_subtitle_file(&fixture.admin, &id)
        .await
        .expect("delete preview");
    app.blocklist_external_subtitle(
        &manager,
        &id,
        Some("bad timing"),
        &preview.fingerprint,
        None,
    )
    .await
    .expect("blocklist");
    let blocklisted = fixture.subtitle_downloads.blocklisted().await;
    assert_eq!(blocklisted.len(), 1);
    assert_eq!(blocklisted[0].provider_file_id, "stub-file-1");
    assert_neighbours_kept(&neighbours);
}

// The sync engine runs only with media analysis built in.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn applying_a_resync_puts_the_engine_result_in_place_and_marks_it_synced() {
    const RESYNCED: &[u8] = b"1\n00:00:00,500 --> 00:00:01,500\nSynthetic line\n";
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    *fixture.search_control.sync_rewrite.lock().unwrap() = Some(RESYNCED.to_vec());
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let request = crate::subtitles::manual::SubtitleResyncRequest {
        subtitle_id: fixture.movie_subtitle_id.clone(),
        ..Default::default()
    };

    let manager = subtitle_manager_for(library);
    let preview = fixture
        .app
        .preview_subtitle_resync(&manager, request.clone())
        .await
        .expect("preview")
        .preview
        .expect("re-timed");
    assert_eq!(
        preview.content_hash,
        crate::subtitles::upgrade::subtitle_content_hash(RESYNCED),
        "the preview names all of what it would write"
    );
    let applied = fixture
        .app
        .apply_subtitle_resync(&manager, request, &preview.content_hash)
        .await
        .expect("apply");

    assert_eq!(applied.id, fixture.movie_subtitle_id);
    assert!(applied.synced);
    assert_eq!(std::fs::read(&path).unwrap(), RESYNCED);
    assert_eq!(recycled_with(fixture._tempdir.path(), SYNTHETIC_SRT), 1);
    assert_eq!(
        *fixture.subtitle_downloads.adjusted.lock().await,
        vec![(fixture.movie_subtitle_id.clone(), Some(true))]
    );
    assert_neighbours_kept(&neighbours);
}

/// Two audio tracks in one language are told apart by where the container
/// keeps them, not by the language they share.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_resync_names_the_chosen_one_of_two_tracks_in_the_same_language() {
    use scryer_media_types::{AnalysisDetails, StreamDetail, StreamKind, StreamMetadata};
    use scryer_plugin_sdk::AudioStreamSelector;

    let fixture = seed_fixture(true, StubProviders::Ready).await;
    *fixture.search_control.sync_rewrite.lock().unwrap() = Some(SYNTHETIC_SRT.to_vec());
    adjustable_movie(&fixture).await;
    let stream = |kind, container_index| StreamDetail {
        kind,
        metadata: StreamMetadata {
            container_index: Some(container_index),
            ..Default::default()
        },
        ..Default::default()
    };
    {
        let mut store = fixture.media_files.store.lock().await;
        let file = store
            .iter_mut()
            .find(|file| file.id == fixture.movie_media_file_id)
            .expect("seeded file");
        file.audio_streams = vec![
            crate::AudioStreamDetail {
                codec: None,
                profile: None,
                channels: None,
                language: Some("jpn".to_string()),
                name: None,
                bitrate_kbps: None,
            };
            2
        ];
        file.analysis_details = AnalysisDetails {
            streams: vec![
                stream(StreamKind::Video, 0),
                stream(StreamKind::Audio, 1),
                stream(StreamKind::Audio, 4),
            ],
            ..Default::default()
        };
    }
    let manager = subtitle_manager_for(&fixture.movie_library_id);
    let resync = |audio_stream| {
        fixture.app.preview_subtitle_resync(
            &manager,
            crate::subtitles::manual::SubtitleResyncRequest {
                subtitle_id: fixture.movie_subtitle_id.clone(),
                audio_stream: Some(audio_stream),
                ..Default::default()
            },
        )
    };
    resync(0).await.expect("first track");
    resync(1).await.expect("second track");
    // A list that does not come from the scan names no position.
    fixture
        .media_files
        .store
        .lock()
        .await
        .iter_mut()
        .find(|file| file.id == fixture.movie_media_file_id)
        .expect("seeded file")
        .analysis_details = Default::default();
    resync(1).await.expect("track without a position");

    let selectors = fixture.search_control.sync_selectors.lock().unwrap();
    assert!(
        matches!(
            &selectors[..],
            [
                AudioStreamSelector::StreamIndex { index: 1 },
                AudioStreamSelector::StreamIndex { index: 4 },
                AudioStreamSelector::Language { language },
            ] if language == "jpn"
        ),
        "{selectors:?}"
    );
}

#[tokio::test]
async fn with_the_recycle_bin_off_an_apply_is_refused_and_nothing_is_touched() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    fixture
        .app
        .services
        .config
        .settings
        .upsert_setting_json(
            crate::SETTINGS_SCOPE_MEDIA,
            crate::RECYCLE_BIN_ENABLED_KEY,
            None,
            "false".to_string(),
            crate::SETTINGS_SOURCE_TYPED_GRAPHQL,
            None,
        )
        .await
        .expect("switch the recycle bin off");

    let error = fixture
        .app
        .apply_subtitle_shift(
            &subtitle_manager_for(library),
            &fixture.movie_subtitle_id,
            1500,
            "not-reached",
        )
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ApplyRecycleBinUnavailable)
    );
    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert!(fixture.subtitle_downloads.adjusted.lock().await.is_empty());
    assert_neighbours_kept(&neighbours);
}

#[cfg(unix)]
#[tokio::test]
async fn a_linked_subtitle_is_refused_and_its_target_is_never_touched() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let target = fixture._tempdir.path().join("elsewhere.eng.srt");
    std::fs::write(&target, SYNTHETIC_SRT).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();

    let error = fixture
        .app
        .apply_subtitle_shift(
            &subtitle_manager_for(library),
            &fixture.movie_subtitle_id,
            1500,
            "not-reached",
        )
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::SidecarSymlinkForbidden)
    );
    assert_eq!(
        std::fs::read_link(&path).unwrap(),
        target,
        "the link is kept"
    );
    assert_eq!(std::fs::read(&target).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert_neighbours_kept(&neighbours);
}

#[tokio::test]
async fn a_failed_placement_puts_the_old_subtitle_back() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let folder = path.parent().unwrap().to_path_buf();
    let manager = subtitle_manager_for(library);
    let preview = fixture
        .app
        .preview_subtitle_shift(&manager, &fixture.movie_subtitle_id, 1500)
        .await
        .expect("preview");
    crate::subtitles::upgrade::set_before_placement_hook_for_tests(move || {
        crate::subtitles::upgrade::remove_staged_partials_for_tests(&folder)
    });

    fixture
        .app
        .apply_subtitle_shift(
            &manager,
            &fixture.movie_subtitle_id,
            1500,
            &preview.content_hash,
        )
        .await
        .expect_err("placement fails");
    assert_eq!(
        std::fs::read(&path).unwrap(),
        SYNTHETIC_SRT,
        "the old file is back"
    );
    assert_eq!(recycled_with(fixture._tempdir.path(), SYNTHETIC_SRT), 0);
    assert!(fixture.subtitle_downloads.adjusted.lock().await.is_empty());
    assert_neighbours_kept(&neighbours);
}

#[tokio::test]
async fn applying_needs_manage_subtitles_on_the_library() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let viewer = viewer_for(library);
    let other_library = subtitle_manager_for(&fixture.series_library_id);
    for actor in [&viewer, &other_library] {
        assert_unauthorized(
            fixture
                .app
                .apply_subtitle_shift(actor, &fixture.movie_subtitle_id, 1500, "not-reached")
                .await
                .map(|record| record.id),
            "apply shift",
        );
        assert_unauthorized(
            fixture
                .app
                .apply_subtitle_resync(
                    actor,
                    crate::subtitles::manual::SubtitleResyncRequest {
                        subtitle_id: fixture.movie_subtitle_id.clone(),
                        ..Default::default()
                    },
                    "not-reached",
                )
                .await
                .map(|record| record.id),
            "apply re-sync",
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert_neighbours_kept(&neighbours);
}

/// An apply writes only what was previewed: a result that differs from the
/// preview is refused and nothing is touched.
// The sync engine runs only with media analysis built in.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn an_apply_that_would_write_something_other_than_the_preview_is_refused() {
    const PREVIEWED: &[u8] = b"1\n00:00:00,500 --> 00:00:01,500\nSynthetic line\n";
    const RECOMPUTED: &[u8] = b"1\n00:00:00,700 --> 00:00:01,700\nSynthetic line\n";
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let library = fixture.movie_library_id.as_str();
    let (path, neighbours) = adjustable_movie(&fixture).await;
    let manager = subtitle_manager_for(library);

    let shift = fixture
        .app
        .preview_subtitle_shift(&manager, &fixture.movie_subtitle_id, 1500)
        .await
        .expect("preview");
    let other = fixture
        .app
        .preview_subtitle_shift(&manager, &fixture.movie_subtitle_id, 2500)
        .await
        .expect("preview");
    assert_ne!(shift.content_hash, other.content_hash);
    let error = fixture
        .app
        .apply_subtitle_shift(
            &manager,
            &fixture.movie_subtitle_id,
            1500,
            &other.content_hash,
        )
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ApplyPreviewChanged)
    );

    *fixture.search_control.sync_rewrite.lock().unwrap() = Some(PREVIEWED.to_vec());
    let request = crate::subtitles::manual::SubtitleResyncRequest {
        subtitle_id: fixture.movie_subtitle_id.clone(),
        ..Default::default()
    };
    let preview = fixture
        .app
        .preview_subtitle_resync(&manager, request.clone())
        .await
        .expect("preview")
        .preview
        .expect("re-timed");
    // The engine comes back with another result when the apply runs it.
    *fixture.search_control.sync_rewrite.lock().unwrap() = Some(RECOMPUTED.to_vec());
    let error = fixture
        .app
        .apply_subtitle_resync(&manager, request, &preview.content_hash)
        .await
        .expect_err("refused");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::ApplyPreviewChanged)
    );

    assert_eq!(std::fs::read(&path).unwrap(), SYNTHETIC_SRT);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
    assert!(fixture.subtitle_downloads.adjusted.lock().await.is_empty());
    assert_neighbours_kept(&neighbours);
}

/// A minimal PGS stream: one segment header and an empty end segment.
const SYNTHETIC_SUP: &[u8] = b"PG\0\0\0\0\0\0\0\0\x80\0\0";
const RECOGNISED_SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\n| know.\n";
/// Cleanup output that makes the stub cleanup call fail.
const CLEANUP_FAILS: &[u8] = b"fail";
const CLEANED_SRT: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nI know.\n";

/// The movie's video, with a `.sup` file beside it and a generator installed.
async fn seed_image_subtitle() -> (SubtitleFixture, std::path::PathBuf, std::path::PathBuf) {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let media_file = fixture
        .app
        .services
        .library
        .media_files
        .get_media_file_by_id(&fixture.movie_media_file_id)
        .await
        .unwrap()
        .unwrap();
    let video = std::path::PathBuf::from(&media_file.file_path);
    let sup = video.with_extension("sup");
    std::fs::write(&sup, SYNTHETIC_SUP).unwrap();
    *fixture.search_control.generator_output.lock().unwrap() = Some(RECOGNISED_SRT.to_vec());
    fixture
        .app
        .upsert_system_setting_json("subtitles.ocr_enabled", &true, None)
        .await
        .expect("turn OCR on");
    (fixture, video, sup)
}

fn sup_source(sup: &std::path::Path) -> String {
    format!("sup:{}", sup.file_name().unwrap().to_str().unwrap())
}

#[tokio::test]
async fn a_generated_subtitle_is_cleaned_saved_beside_the_video_and_recorded() {
    let (fixture, video, sup) = seed_image_subtitle().await;
    *fixture.search_control.cleanup_output.lock().unwrap() = Some(CLEANED_SRT.to_vec());
    let neighbours = vec![
        (sup.clone(), SYNTHETIC_SUP.to_vec()),
        (video.clone(), std::fs::read(&video).unwrap()),
        (video.with_extension("eng.srt"), b"subtitle".to_vec()),
    ];

    let sources = fixture
        .app
        .image_subtitle_sources(&fixture.admin, &fixture.movie_media_file_id)
        .await
        .expect("sources");
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].source_id, sup_source(&sup));
    assert!(sources[0].generator_available);

    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = fixture
        .app
        .start_subtitle_generation(
            &fixture.admin,
            &fixture.movie_media_file_id,
            &sup_source(&sup),
            Some("fra".to_string()),
        )
        .await
        .expect("accepted");
    let run = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(run.activity.outcome_reason, None, "{run:?}");

    let dest = video.with_extension("fra.srt");
    assert_eq!(
        std::fs::read(&dest).expect("generated subtitle"),
        CLEANED_SRT
    );
    let rows = fixture.subtitle_downloads.rows.lock().await;
    let record = rows
        .iter()
        .find(|row| row.file_path == dest.to_string_lossy())
        .expect("recorded");
    assert_eq!(record.source_kind, ExternalSubtitleSourceKind::Generated);
    assert_eq!(record.language, "fra");
    assert_eq!(record.provider.as_deref(), Some(STUB_OCR_TYPE));
    drop(rows);

    // The generator read a private copy, which is gone; cleanup saw its text.
    let generated_from = fixture
        .search_control
        .generated_from
        .lock()
        .unwrap()
        .clone();
    assert_eq!(generated_from.len(), 1);
    assert_eq!(generated_from[0].1, SYNTHETIC_SUP);
    assert!(!generated_from[0].0.starts_with(video.parent().unwrap()));
    assert!(!generated_from[0].0.exists());
    assert_eq!(
        *fixture.search_control.cleaned.lock().unwrap(),
        vec![RECOGNISED_SRT.to_vec()]
    );
    assert_neighbours_kept(&neighbours);
}

/// Replace the grants stored for `actor` with those of `authorization`.
async fn store_grants(app: &AppUseCase, actor: &User, authorization: &User) {
    let grants = authorization
        .authorization
        .libraries
        .iter()
        .map(|(library_id, permissions)| scryer_domain::LibraryGrant {
            user_id: actor.id.clone(),
            library_id: library_id.clone(),
            permissions: *permissions,
        })
        .collect();
    set_test_library_grants(app, &actor.id, grants)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_generation_run_is_shown_to_its_starter_while_they_manage_subtitles_there() {
    let (mut fixture, _video, sup) = seed_image_subtitle().await;
    fixture.app = fixture.app.with_test_overrides(|services| {
        services.with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    let app = &fixture.app;
    let starter = subtitle_manager_for(&fixture.movie_library_id);
    store_grants(app, &starter, &starter).await;

    // Held before its work, so the run stays active while it is listed.
    let permit = app.subtitle_generation_permit().await.unwrap();
    let mut events = app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = app
        .start_subtitle_generation(
            &starter,
            &fixture.movie_media_file_id,
            &sup_source(&sup),
            Some("fra".to_string()),
        )
        .await
        .expect("accepted");
    let active = app.active_job_runs(&starter).await.unwrap();
    assert_eq!(
        active.iter().map(|run| &run.id).collect::<Vec<_>>(),
        vec![&accepted.id]
    );
    drop(permit);
    wait_subtitle_batch(&mut events, &accepted.id).await;

    let listed = async |actor: &User| {
        app.list_job_runs(actor, crate::JobKey::SubtitleSearch, 10)
            .await
            .unwrap()
            .into_iter()
            .map(|run| run.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(listed(&starter).await, vec![accepted.id.clone()]);

    // Another manager of the same library did not start it.
    let other = subtitle_manager_for(&fixture.movie_library_id);
    store_grants(app, &other, &other).await;
    assert_eq!(listed(&other).await, Vec::<String>::new());

    // The starter only views the library now.
    store_grants(app, &starter, &viewer_for(&fixture.movie_library_id)).await;
    assert_eq!(listed(&starter).await, Vec::<String>::new());

    // The starter manages subtitles in another library only.
    store_grants(
        app,
        &starter,
        &subtitle_manager_for(&fixture.series_library_id),
    )
    .await;
    assert_eq!(listed(&starter).await, Vec::<String>::new());
}

#[tokio::test]
async fn a_cleanup_that_fails_or_answers_nothing_keeps_the_recognised_text() {
    for cleanup in [CLEANUP_FAILS.to_vec(), Vec::new()] {
        let (fixture, video, sup) = seed_image_subtitle().await;
        *fixture.search_control.cleanup_output.lock().unwrap() = Some(cleanup);

        let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
        let accepted = fixture
            .app
            .start_subtitle_generation(
                &fixture.admin,
                &fixture.movie_media_file_id,
                &sup_source(&sup),
                Some("fra".to_string()),
            )
            .await
            .expect("accepted");
        let run = wait_subtitle_batch(&mut events, &accepted.id).await;
        assert_eq!(run.activity.outcome_reason, None, "{run:?}");
        assert_eq!(
            std::fs::read(video.with_extension("fra.srt")).expect("generated subtitle"),
            RECOGNISED_SRT
        );
        assert_eq!(fixture.search_control.cleaned.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn generation_onto_a_recorded_subtitle_is_refused_before_any_work() {
    let (fixture, video, sup) = seed_image_subtitle().await;
    let error = fixture
        .app
        .start_subtitle_generation(
            &fixture.admin,
            &fixture.movie_media_file_id,
            &sup_source(&sup),
            Some("eng".to_string()),
        )
        .await
        .expect_err("the English subtitle is already recorded");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::GenerateDestinationTaken)
    );
    assert!(
        fixture
            .search_control
            .generated_from
            .lock()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        std::fs::read(video.with_extension("eng.srt")).unwrap(),
        b"subtitle"
    );
}

#[tokio::test]
async fn generation_never_replaces_a_file_scryer_does_not_record() {
    let (fixture, video, sup) = seed_image_subtitle().await;
    let dest = video.with_extension("fra.srt");
    std::fs::write(&dest, b"the operator's own subtitle").unwrap();

    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = fixture
        .app
        .start_subtitle_generation(
            &fixture.admin,
            &fixture.movie_media_file_id,
            &sup_source(&sup),
            Some("fra".to_string()),
        )
        .await
        .expect("accepted");
    let run = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(
        run.activity.outcome_reason.as_deref(),
        Some(crate::SubtitleReason::GenerateDestinationTaken.code())
    );
    assert_eq!(
        std::fs::read(&dest).unwrap(),
        b"the operator's own subtitle"
    );
    let rows = fixture.subtitle_downloads.rows.lock().await;
    assert!(
        rows.iter()
            .all(|row| row.file_path != dest.to_string_lossy())
    );
}

#[tokio::test]
async fn a_generated_subtitle_that_cannot_be_recorded_is_removed_and_nothing_else() {
    let (fixture, video, sup) = seed_image_subtitle().await;
    let neighbours = vec![
        (sup.clone(), SYNTHETIC_SUP.to_vec()),
        (video.clone(), std::fs::read(&video).unwrap()),
        (video.with_extension("eng.srt"), b"subtitle".to_vec()),
    ];
    fixture
        .subtitle_downloads
        .fail_insert
        .store(true, std::sync::atomic::Ordering::SeqCst);

    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = fixture
        .app
        .start_subtitle_generation(
            &fixture.admin,
            &fixture.movie_media_file_id,
            &sup_source(&sup),
            Some("fra".to_string()),
        )
        .await
        .expect("accepted");
    let run = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(
        run.activity.outcome_reason.as_deref(),
        Some(crate::SubtitleReason::GenerateNotRecorded.code())
    );
    assert!(!video.with_extension("fra.srt").exists());
    assert_neighbours_kept(&neighbours);
    assert!(recycled_files(fixture._tempdir.path()).is_empty());
}

#[tokio::test]
async fn generation_requires_manage_subtitles_and_an_installed_generator() {
    let (fixture, _video, sup) = seed_image_subtitle().await;
    let viewer = viewer_for(&fixture.movie_library_id);
    assert_unauthorized(
        fixture
            .app
            .start_subtitle_generation(
                &viewer,
                &fixture.movie_media_file_id,
                &sup_source(&sup),
                Some("fra".to_string()),
            )
            .await,
        "a viewer starting generation",
    );
    assert_unauthorized(
        fixture
            .app
            .image_subtitle_sources(&viewer, &fixture.movie_media_file_id)
            .await,
        "a viewer listing image subtitles",
    );

    for (source, language, reason) in [
        (
            "sup:Another Film.sup".to_string(),
            Some("fra"),
            crate::SubtitleReason::GenerateSourceInvalid,
        ),
        (
            "sup:../Lumen Drift.sup".to_string(),
            Some("fra"),
            crate::SubtitleReason::GenerateSourceInvalid,
        ),
        (
            sup_source(&sup),
            None,
            crate::SubtitleReason::GenerateLanguageRequired,
        ),
    ] {
        let error = fixture
            .app
            .start_subtitle_generation(
                &fixture.admin,
                &fixture.movie_media_file_id,
                &source,
                language.map(str::to_string),
            )
            .await
            .expect_err("refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(reason),
            "{source}"
        );
    }

    *fixture.search_control.generator_output.lock().unwrap() = None;
    let error = fixture
        .app
        .start_subtitle_generation(
            &fixture.admin,
            &fixture.movie_media_file_id,
            &sup_source(&sup),
            Some("fra".to_string()),
        )
        .await
        .expect_err("no generator");
    assert_eq!(
        error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse),
        Some(crate::SubtitleReason::GenerateGeneratorUnavailable)
    );
    assert!(
        fixture
            .search_control
            .generated_from
            .lock()
            .unwrap()
            .is_empty()
    );
}

/// Episodes 1 to `count` of season 1 of the series, each linked to the
/// series file, whose row and name carry no episode.
async fn link_series_file_to_episodes(fixture: &SubtitleFixture, count: usize) -> Vec<String> {
    let media_files = &fixture.app.services.library.media_files;
    let title_id = media_files
        .get_media_file_by_id(&fixture.series_media_file_id)
        .await
        .unwrap()
        .unwrap()
        .title_id;
    let mut linked = Vec::new();
    for number in 1..=count {
        let episode = fixture
            .app
            .create_episode(
                &fixture.admin,
                title_id.clone(),
                None,
                "standard".into(),
                Some(number.to_string()),
                Some("1".into()),
                None,
                None,
                None,
                None,
                false,
                false,
            )
            .await
            .unwrap();
        media_files
            .link_file_to_episode(&fixture.series_media_file_id, &episode.id)
            .await
            .unwrap();
        linked.push(episode.id);
    }
    linked
}

/// An upload for a series file linked to one episode records that episode;
/// one linked to two records none.
#[tokio::test]
async fn an_upload_records_the_episode_a_series_file_is_linked_to() {
    for (links, expected_single) in [(1, true), (2, false)] {
        let fixture = seed_fixture(true, StubProviders::Ready).await;
        let episodes = link_series_file_to_episodes(&fixture, links).await;
        let uploaded = fixture
            .app
            .upload_subtitle(
                &subtitle_manager_for(&fixture.series_library_id),
                upload_request(&fixture.series_media_file_id, "fra", SYNTHETIC_SRT),
            )
            .await
            .expect("upload");
        let expected = expected_single.then(|| episodes[0].clone());
        assert_eq!(uploaded.episode_id, expected, "{links} links");
        let stored = fixture
            .subtitle_downloads
            .get(&uploaded.id)
            .await
            .unwrap()
            .expect("recorded");
        assert_eq!(stored.episode_id, expected, "{links} links");
    }
}

/// A subtitle generated for a series file linked to one episode records
/// that episode.
#[tokio::test]
async fn a_generated_subtitle_records_the_episode_a_series_file_is_linked_to() {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    let episodes = link_series_file_to_episodes(&fixture, 1).await;
    let video = std::path::PathBuf::from(
        fixture
            .app
            .services
            .library
            .media_files
            .get_media_file_by_id(&fixture.series_media_file_id)
            .await
            .unwrap()
            .unwrap()
            .file_path,
    );
    let sup = video.with_extension("sup");
    std::fs::write(&sup, SYNTHETIC_SUP).unwrap();
    *fixture.search_control.generator_output.lock().unwrap() = Some(RECOGNISED_SRT.to_vec());
    fixture
        .app
        .upsert_system_setting_json("subtitles.ocr_enabled", &true, None)
        .await
        .expect("turn OCR on");

    let mut events = fixture.app.runtime.jobs.job_run_tracker.subscribe();
    let accepted = fixture
        .app
        .start_subtitle_generation(
            &fixture.admin,
            &fixture.series_media_file_id,
            &sup_source(&sup),
            Some("fra".to_string()),
        )
        .await
        .expect("accepted");
    let run = wait_subtitle_batch(&mut events, &accepted.id).await;
    assert_eq!(run.activity.outcome_reason, None, "{run:?}");
    let dest = video.with_extension("fra.srt");
    let rows = fixture.subtitle_downloads.rows.lock().await;
    let record = rows
        .iter()
        .find(|row| row.file_path == dest.to_string_lossy())
        .expect("recorded");
    assert_eq!(record.episode_id.as_deref(), Some(episodes[0].as_str()));
}

mod cleanup;
mod ocr;

// ── Searching again for a better subtitle ─────────────────────────────────

/// Marks the subtitle `subtitle_id` as one Scryer left there at `score` 40
/// and watches it from now until `expires_in`.
async fn watch_subtitle(
    fixture: &SubtitleFixture,
    subtitle_id: &str,
    expires_in: chrono::Duration,
) -> std::path::PathBuf {
    let record = fixture
        .subtitle_downloads
        .get(subtitle_id)
        .await
        .unwrap()
        .expect("seeded subtitle");
    let path = std::path::PathBuf::from(&record.file_path);
    std::fs::write(&path, SYNTHETIC_SRT).unwrap();
    fixture
        .app
        .services
        .workflow
        .subtitle_wanted
        .save_subtitle_upgrade(&crate::subtitles::upgrade::SubtitleUpgradeRow {
            subtitle_download_id: record.id,
            media_file_id: record.media_file_id,
            title_id: record.title_id,
            score: 40,
            content_hash: crate::subtitles::upgrade::subtitle_content_hash(SYNTHETIC_SRT),
            attempts: 0,
            due_at: backoff_epoch() - chrono::Duration::minutes(1),
            expires_at: backoff_epoch() + expires_in,
        })
        .await
        .unwrap();
    path
}

/// The watches kept, by subtitle, with the searches made for each.
async fn watched_subtitles(fixture: &SubtitleFixture) -> Vec<(String, i32)> {
    let mut rows = fixture
        .app
        .services
        .workflow
        .subtitle_wanted
        .list_due_subtitle_upgrades(backoff_epoch() + chrono::Duration::days(365), &[], 100)
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.subtitle_download_id, row.attempts))
        .collect::<Vec<_>>();
    rows.sort();
    rows
}

async fn came_from_another_provider(fixture: &SubtitleFixture, subtitle_id: &str) {
    let mut rows = fixture.subtitle_downloads.rows.lock().await;
    let row = rows
        .iter_mut()
        .find(|row| row.id == subtitle_id)
        .expect("seeded subtitle");
    row.provider = Some("another-provider".to_string());
}

/// Two seeded files that miss nothing, so a cycle only looks for better ones.
async fn seed_upgrade_fixture() -> SubtitleFixture {
    let fixture = seed_fixture(true, StubProviders::Ready).await;
    fixture.set_languages(&["eng"]).await;
    fixture.at(chrono::Duration::zero());
    fixture
}

#[tokio::test]
async fn a_disabled_facet_keeps_its_subtitle_watches_untouched() {
    let fixture = seed_upgrade_fixture().await;
    let week = chrono::Duration::days(7);
    // Even one past its window waits for the facet to come back.
    let movie = watch_subtitle(
        &fixture,
        &fixture.movie_subtitle_id,
        -chrono::Duration::seconds(1),
    )
    .await;
    watch_subtitle(&fixture, &fixture.series_subtitle_id, week).await;
    fixture
        .app
        .upsert_system_setting_json(crate::DISABLED_FACETS_KEY, &vec!["movie"], None)
        .await
        .unwrap();

    fixture.app.run_subtitle_search_job_settled().await.unwrap();

    assert_eq!(
        fixture.search_control.searches(),
        vec![("Harbor Lantern".to_string(), "eng".to_string())]
    );
    let mut expected = vec![
        (fixture.movie_subtitle_id.clone(), 0),
        (fixture.series_subtitle_id.clone(), 1),
    ];
    expected.sort();
    assert_eq!(watched_subtitles(&fixture).await, expected);
    assert_eq!(std::fs::read(&movie).unwrap(), SYNTHETIC_SRT);
}

#[tokio::test]
async fn another_providers_file_with_the_same_id_can_replace_a_subtitle() {
    let fixture = seed_upgrade_fixture().await;
    let week = chrono::Duration::days(7);
    let movie = watch_subtitle(&fixture, &fixture.movie_subtitle_id, week).await;
    let series = watch_subtitle(&fixture, &fixture.series_subtitle_id, week).await;
    // The one candidate is `stub-file-1` of the stub provider: the very file
    // the series has, and only the same id as the one the movie has.
    came_from_another_provider(&fixture, &fixture.movie_subtitle_id).await;

    fixture.app.run_subtitle_search_job_settled().await.unwrap();

    assert_ne!(std::fs::read(&movie).unwrap(), SYNTHETIC_SRT);
    assert_eq!(std::fs::read(&series).unwrap(), SYNTHETIC_SRT);
    assert_eq!(recycled_with(fixture._tempdir.path(), SYNTHETIC_SRT), 1);
    assert!(
        watched_subtitles(&fixture)
            .await
            .contains(&(fixture.series_subtitle_id.clone(), 1))
    );
}

#[tokio::test]
async fn an_upgrade_pass_reads_what_its_files_need_once() {
    let fixture = seed_upgrade_fixture().await;
    let week = chrono::Duration::days(7);
    let movie = watch_subtitle(&fixture, &fixture.movie_subtitle_id, week).await;
    let series = watch_subtitle(&fixture, &fixture.series_subtitle_id, week).await;
    for subtitle in [&fixture.movie_subtitle_id, &fixture.series_subtitle_id] {
        came_from_another_provider(&fixture, subtitle).await;
    }
    link_series_file_to_episodes(&fixture, 1).await;
    fixture
        .subtitle_downloads
        .blocklist(
            &fixture.series_media_file_id,
            STUB_PROVIDER_TYPE,
            "stub-file-1",
            "eng",
            None,
        )
        .await
        .unwrap();

    fixture.app.run_subtitle_search_job_settled().await.unwrap();

    // Each file keeps its own facts: the series search names the linked
    // episode, and only the series file has the candidate blocklisted.
    let mut episodes = fixture.search_control.episodes();
    episodes.sort();
    assert_eq!(episodes, vec![(None, None), (Some(1), Some(1))]);
    assert_ne!(std::fs::read(&movie).unwrap(), SYNTHETIC_SRT);
    assert_eq!(std::fs::read(&series).unwrap(), SYNTHETIC_SRT);
    let reads =
        |count: &std::sync::atomic::AtomicUsize| count.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(reads(&fixture.subtitle_downloads.blocklist_batch_reads), 1);
    assert_eq!(reads(&fixture.subtitle_downloads.blocklist_reads), 0);
}

/// A profile that any one language satisfies stops at the first download; one
/// that wants them all fetches each.
#[tokio::test]
async fn an_automatic_search_stops_once_the_profile_is_satisfied() {
    use crate::subtitles::profiles::{SubtitleProfileCutoff, SubtitleProfileInput};
    for (cutoff, languages) in [
        (SubtitleProfileCutoff::Any, vec!["swe"]),
        (SubtitleProfileCutoff::None, vec!["swe", "eng"]),
    ] {
        let fixture = seed_backoff_fixture().await;
        fixture.at(chrono::Duration::zero());
        // The movie starts with no subtitle: neither the record nor its file,
        // which a download would refuse to overwrite.
        let seeded = fixture
            .subtitle_downloads
            .delete(&fixture.movie_subtitle_id)
            .await
            .unwrap()
            .expect("seeded subtitle");
        std::fs::remove_file(&seeded.file_path).unwrap();
        let movie = fixture
            .app
            .services
            .library
            .media_files
            .get_media_file_by_id(&fixture.movie_media_file_id)
            .await
            .unwrap()
            .unwrap();
        let mut items = english_only().items;
        items.insert(0, items[0].clone());
        items[0].language = wanted("swe");
        let profile = fixture
            .app
            .create_subtitle_profile(
                &fixture.admin,
                SubtitleProfileInput {
                    name: "Two languages".to_string(),
                    items,
                    cutoff,
                },
            )
            .await
            .unwrap();
        fixture
            .app
            .set_title_subtitle_profile(&fixture.admin, &movie.title_id, Some(&profile.id))
            .await
            .unwrap();

        fixture.app.run_subtitle_search_job_settled().await.unwrap();

        let searched = fixture
            .search_control
            .searches()
            .into_iter()
            .map(|(_, language)| language)
            .collect::<Vec<_>>();
        assert_eq!(searched, languages);
        assert_eq!(
            fixture
                .search_control
                .downloads
                .load(std::sync::atomic::Ordering::SeqCst),
            languages.len()
        );
    }
}
