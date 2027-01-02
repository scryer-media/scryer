use crate::*;
use chrono::Utc;
use graphql_turbo::{ID, Result as GqlResult};
use scryer_application::arr_file_snapshot::{
    ARR_FILE_SNAPSHOT_READY_CHUNK, ArrSnapshotEpisode, ArrSnapshotFile, ArrSnapshotFileOwner,
    ArrSnapshotLine, arr_snapshot_path_key,
};
use scryer_application::external_import::{
    self, ArrDownloadClient, ArrEpisode, ArrIndexer, ArrMovie, ArrSeries, ArrSourceFile,
    DetectedProwlarrIndexer, ExternalArrClient,
};
use scryer_application::{
    AppError, CHOWN_GROUP_KEY, ExternalIdHint, ExternalIdProvider,
    ExternalImportArrSourceKind as AppArrSourceKind, ExternalImportArrSourceSeriesEntry,
    ExternalImportArrSourceWarmupResult, ExternalImportLibrarySettingsAutoApplyDraft,
    ExternalImportMonitorEpisodeEntry, ExternalImportMonitorMovieEntry,
    ExternalImportMonitorSeasonEntry, ExternalImportMonitorSeriesEntry,
    ExternalImportMonitorSnapshotChunk, ExternalImportMonitorSnapshotEntryKind,
    ExternalImportMonitorWarmupPhase, ExternalImportMonitorWarmupProgressSnapshot,
    ExternalImportMonitorWarmupStatus, ExternalImportProwlarrWarmupResult,
    ExternalImportSetupInstanceApiKeyDraft,
    ExternalImportSetupSecretDraftInput as AppExternalImportSetupSecretDraftInput,
    ExternalImportSetupSecretDraftSaveResult, ExternalImportSetupSecretInstanceKind,
    ExternalImportSetupSecretOverrideDraft, FOLDER_CHMOD_KEY, LibraryScanHint,
    LibraryScanHintFacet, LibraryScanHintSet, LibraryScanHintSource, MetadataEntity,
    QUALITY_PROFILE_ID_KEY, RENAME_ENABLED_KEY, REQUEST_QUALITY_PROFILE_IDS_KEY,
    SET_PERMISSIONS_LINUX_KEY, facet_definition, facet_definitions,
    library_scan_file_full_path_key, library_scan_file_leaf_key, library_scan_folder_full_path_key,
    library_scan_folder_leaf_key,
};
use scryer_domain::{MediaFacet, NewDownloadClientConfig, NewIndexerConfig};
use scryer_interface_core::to_gql_error;
use serde::{Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, OnceLock};
use std::time::Instant;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

pub(crate) static SONARR_ACTIVE_EPISODE_INSTANCE_SEMAPHORE: OnceLock<Arc<Semaphore>> =
    OnceLock::new();

pub(crate) fn sonarr_active_episode_instance_semaphore() -> Arc<Semaphore> {
    SONARR_ACTIVE_EPISODE_INSTANCE_SEMAPHORE
        .get_or_init(|| Arc::new(Semaphore::new(SONARR_ACTIVE_EPISODE_INSTANCE_CONCURRENCY)))
        .clone()
}

#[derive(Clone)]
pub(crate) struct ExternalArrImportSource {
    pub(crate) kind: AppArrSourceKind,
    pub(crate) source_key: String,
    pub(crate) base_url: String,
    pub(crate) api_key: String,
}

pub(crate) struct SnapshotChunkWriter {
    pub(crate) app: scryer_application::AppUseCase,
    pub(crate) actor: scryer_domain::User,
    pub(crate) session_id: String,
    pub(crate) facet: MediaFacet,
    pub(crate) entry_kind: ExternalImportMonitorSnapshotEntryKind,
    pub(crate) chunk_index: i32,
    pub(crate) buffered_ndjson: String,
}

impl SnapshotChunkWriter {
    pub(crate) fn new(
        app: scryer_application::AppUseCase,
        actor: scryer_domain::User,
        session_id: String,
        facet: MediaFacet,
        entry_kind: ExternalImportMonitorSnapshotEntryKind,
    ) -> Self {
        Self {
            app,
            actor,
            session_id,
            facet,
            entry_kind,
            chunk_index: 0,
            buffered_ndjson: String::new(),
        }
    }

    pub(crate) async fn push<T: Serialize>(
        &mut self,
        value: &T,
    ) -> scryer_application::AppResult<()> {
        let line = scryer_codec::json::to_string(value).map_err(|err| {
            AppError::Repository(format!("failed to serialize snapshot entry: {err}"))
        })?;
        self.buffered_ndjson.push_str(&line);
        self.buffered_ndjson.push('\n');

        if self.buffered_ndjson.len() >= SNAPSHOT_CHUNK_FLUSH_BYTES {
            self.flush().await?;
        }

        Ok(())
    }

    pub(crate) async fn flush(&mut self) -> scryer_application::AppResult<()> {
        if let Some(chunk) = self.take_chunk() {
            self.app
                .append_external_import_monitor_snapshot_chunk(&self.actor, chunk)
                .await?;
        }
        Ok(())
    }

    pub(crate) fn take_chunk(&mut self) -> Option<ExternalImportMonitorSnapshotChunk> {
        if self.buffered_ndjson.is_empty() {
            return None;
        }
        let chunk = ExternalImportMonitorSnapshotChunk {
            session_id: self.session_id.clone(),
            facet: self.facet.clone(),
            entry_kind: self.entry_kind.clone(),
            chunk_index: self.chunk_index,
            payload_ndjson: std::mem::take(&mut self.buffered_ndjson),
            created_at: Utc::now().to_rfc3339(),
        };
        self.chunk_index = self.chunk_index.saturating_add(1);
        Some(chunk)
    }

    pub(crate) async fn finish(&mut self) -> scryer_application::AppResult<()> {
        self.flush().await?;
        Ok(())
    }
}

pub(crate) type ApplyingFileChunk = BTreeMap<String, (MediaFacet, Vec<ArrSnapshotFile>)>;

#[derive(Default)]
pub(crate) struct ApplyFileChunks {
    /// Next slot after the file records already written for each library.
    pub(crate) libraries: BTreeMap<String, (MediaFacet, i32)>,
}

pub(crate) fn apply_chunk_writer(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    library_id: &str,
    facet: MediaFacet,
    chunk_index: i32,
) -> SnapshotChunkWriter {
    let kind = match facet_definition(&facet).metadata_entity {
        MetadataEntity::Movie => ExternalImportMonitorSnapshotEntryKind::Movie,
        MetadataEntity::Series => ExternalImportMonitorSnapshotEntryKind::Series,
    };
    let mut writer = SnapshotChunkWriter::new(
        app.clone(),
        actor.clone(),
        scryer_application::external_import_monitor_apply_session_id_for_library(library_id),
        facet,
        kind,
    );
    writer.chunk_index = chunk_index;
    writer
}

impl ApplyFileChunks {
    pub(crate) async fn write(
        &mut self,
        app: &scryer_application::AppUseCase,
        actor: &scryer_domain::User,
        chunk: ApplyingFileChunk,
    ) -> scryer_application::AppResult<()> {
        for (library_id, (facet, files)) in chunk {
            let (_, index) = self
                .libraries
                .entry(library_id.clone())
                .or_insert((facet.clone(), 0));
            let mut writer = apply_chunk_writer(app, actor, &library_id, facet, *index);
            for file in files {
                writer.push(&ArrSnapshotLine::ArrFile(&file)).await?;
            }
            writer.finish().await?;
            *index = writer.chunk_index;
        }
        Ok(())
    }

    pub(crate) fn next_index(&self, library_id: &str) -> i32 {
        self.libraries
            .get(library_id)
            .map_or_default(|(_, index)| *index)
    }

    pub(crate) async fn mark_ready(
        self,
        app: &scryer_application::AppUseCase,
        actor: &scryer_domain::User,
        run_id: &str,
    ) -> scryer_application::AppResult<()> {
        let mut markers = Vec::with_capacity(self.libraries.len());
        for (library_id, (facet, _)) in self.libraries {
            let mut writer = apply_chunk_writer(
                app,
                actor,
                &library_id,
                facet,
                ARR_FILE_SNAPSHOT_READY_CHUNK,
            );
            writer.push(&ArrSnapshotLine::ArrFilesReady(run_id)).await?;
            if let Some(marker) = writer.take_chunk() {
                markers.push(marker);
            }
        }
        if markers.is_empty() {
            return Ok(());
        }
        app.append_external_import_monitor_snapshot_chunks(actor, &markers)
            .await
    }
}

/// Progress reporting for the finalize apply walk. It owns the tracked
/// session's snapshot-build counters so the chunk walk can publish as it goes
/// without the caller re-deriving totals.
pub(crate) struct ExternalImportApplyProgress<'a> {
    pub(crate) app: &'a scryer_application::AppUseCase,
    pub(crate) session_id: &'a str,
    pub(crate) snapshot: &'a mut ExternalImportMonitorWarmupProgressSnapshot,
    pub(crate) processed: i32,
    pub(crate) published_at: i32,
    pub(crate) published_instant: std::time::Instant,
}

impl ExternalImportApplyProgress<'_> {
    /// Count `entries` more processed and publish if enough have accumulated.
    pub(crate) async fn advance(&mut self, entries: i32) {
        self.processed = self.processed.saturating_add(entries);
        self.snapshot.snapshot_build_progress.completed = self.processed;
        // The expected total comes from the warmup snapshots; never let the
        // bar read past 100% if a source reported fewer titles than it stored.
        if self.snapshot.snapshot_build_progress.total < self.processed {
            self.snapshot.snapshot_build_progress.total = self.processed;
        }
        if self.processed > self.published_at
            && (self.processed - self.published_at >= APPLY_PROGRESS_PUBLISH_ENTRIES
                || self.published_instant.elapsed() >= APPLY_PROGRESS_PUBLISH_INTERVAL)
        {
            self.publish().await;
        }
    }

    pub(crate) async fn publish(&mut self) {
        self.published_at = self.processed;
        self.published_instant = std::time::Instant::now();
        publish_warmup_progress(self.app, self.session_id, self.snapshot).await;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn process_external_import_source_chunk_entries<T, F>(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    session_id: &str,
    facet: MediaFacet,
    entry_kind: ExternalImportMonitorSnapshotEntryKind,
    cancel_token: &CancellationToken,
    progress: &mut ExternalImportApplyProgress<'_>,
    file_chunks: &mut ApplyFileChunks,
    mut process_entry: F,
) -> scryer_application::AppResult<()>
where
    T: DeserializeOwned,
    F: FnMut(T, &mut ApplyingFileChunk) -> scryer_application::AppResult<()>,
{
    let mut after_chunk_index = None;

    loop {
        let chunks = app
            .list_external_import_monitor_snapshot_chunks_for_session(
                actor,
                session_id,
                facet.clone(),
                entry_kind.clone(),
                after_chunk_index,
                SOURCE_CHUNK_READ_BATCH_SIZE,
            )
            .await?;
        if chunks.is_empty() {
            break;
        }

        for chunk in chunks {
            if cancel_token.is_cancelled() {
                return Err(AppError::canceled(EXTERNAL_IMPORT_APPLY_CANCELED_MESSAGE));
            }
            after_chunk_index = Some(chunk.chunk_index);
            let mut chunk_entries = 0i32;
            let mut files = ApplyingFileChunk::new();
            for line in chunk
                .payload_ndjson
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
            {
                let entry = scryer_codec::json::from_str::<T>(line).map_err(|err| {
                    AppError::Repository(format!(
                        "failed to parse external import source chunk entry: {err}"
                    ))
                })?;
                process_entry(entry, &mut files)?;
                chunk_entries = chunk_entries.saturating_add(1);
            }
            file_chunks.write(app, actor, files).await?;
            progress.advance(chunk_entries).await;
            // Deserializing and merging a chunk is pure CPU work on a tokio
            // worker; hand the runtime back between chunks so a 27k-title apply
            // never starves the rest of the server.
            tokio::task::yield_now().await;
        }
    }

    Ok(())
}

pub(crate) async fn clear_external_import_monitor_apply_target(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    facet: MediaFacet,
) -> scryer_application::AppResult<()> {
    app.clear_external_import_monitor_snapshot_chunks(actor, facet)
        .await
}

pub(crate) async fn clear_external_import_monitor_apply_targets(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
) -> scryer_application::AppResult<()> {
    for definition in facet_definitions() {
        clear_external_import_monitor_apply_target(app, actor, definition.facet.clone()).await?;
    }
    Ok(())
}

/// Whether titles of the facet come from the source: Radarr manages films and
/// Sonarr manages series.
pub(crate) fn source_manages_facet(kind: AppArrSourceKind, facet: &MediaFacet) -> bool {
    let managed = match kind {
        AppArrSourceKind::Radarr => MetadataEntity::Movie,
        AppArrSourceKind::Sonarr => MetadataEntity::Series,
    };
    facet_definition(facet).metadata_entity == managed
}

pub(crate) fn app_arr_source_kind(kind: ExternalArrSourceKind) -> AppArrSourceKind {
    match kind {
        ExternalArrSourceKind::Sonarr => AppArrSourceKind::Sonarr,
        ExternalArrSourceKind::Radarr => AppArrSourceKind::Radarr,
    }
}

pub(crate) fn gql_arr_source_kind(kind: AppArrSourceKind) -> ExternalArrSourceKind {
    match kind {
        AppArrSourceKind::Sonarr => ExternalArrSourceKind::Sonarr,
        AppArrSourceKind::Radarr => ExternalArrSourceKind::Radarr,
    }
}

pub(crate) fn app_secret_instance_kind(
    kind: ExternalImportConnectionKind,
) -> ExternalImportSetupSecretInstanceKind {
    match kind {
        ExternalImportConnectionKind::Sonarr => ExternalImportSetupSecretInstanceKind::Sonarr,
        ExternalImportConnectionKind::Radarr => ExternalImportSetupSecretInstanceKind::Radarr,
        ExternalImportConnectionKind::Prowlarr => ExternalImportSetupSecretInstanceKind::Prowlarr,
    }
}

pub(crate) fn secret_override_from_api_key_input(
    input: DownloadClientApiKeyOverrideInput,
) -> ExternalImportSetupSecretOverrideDraft {
    ExternalImportSetupSecretOverrideDraft {
        dedup_key: input.dedup_key,
        secret: input.api_key,
    }
}

pub(crate) fn secret_override_from_password_input(
    input: DownloadClientPasswordOverrideInput,
) -> ExternalImportSetupSecretOverrideDraft {
    ExternalImportSetupSecretOverrideDraft {
        dedup_key: input.dedup_key,
        secret: input.password,
    }
}

pub(crate) fn secret_override_from_indexer_api_key_input(
    input: IndexerApiKeyOverrideInput,
) -> ExternalImportSetupSecretOverrideDraft {
    ExternalImportSetupSecretOverrideDraft {
        dedup_key: input.dedup_key,
        secret: input.api_key,
    }
}

pub(crate) fn external_import_setup_secret_draft_input_from_gql(
    input: SaveExternalImportSetupSecretDraftInput,
) -> AppExternalImportSetupSecretDraftInput {
    AppExternalImportSetupSecretDraftInput {
        instance_api_keys: input
            .instance_api_keys
            .into_iter()
            .map(|entry| ExternalImportSetupInstanceApiKeyDraft {
                instance_id: entry.instance_id.to_string(),
                kind: app_secret_instance_kind(entry.kind),
                api_key: entry.api_key,
            })
            .collect(),
        download_client_api_key_overrides: input
            .download_client_api_key_overrides
            .into_iter()
            .map(secret_override_from_api_key_input)
            .collect(),
        download_client_password_overrides: input
            .download_client_password_overrides
            .into_iter()
            .map(secret_override_from_password_input)
            .collect(),
        indexer_api_key_overrides: input
            .indexer_api_key_overrides
            .into_iter()
            .map(secret_override_from_indexer_api_key_input)
            .collect(),
    }
}

pub(crate) fn save_external_import_setup_secret_draft_payload(
    result: ExternalImportSetupSecretDraftSaveResult,
) -> SaveExternalImportSetupSecretDraftPayload {
    let _ = result.saved;
    SaveExternalImportSetupSecretDraftPayload {
        overwrote_another_user_draft: result.overwrote_another_user_draft,
        updated_at: result.updated_at,
    }
}

pub(crate) fn normalized_external_arr_source_key(
    kind: AppArrSourceKind,
    base_url: &str,
) -> scryer_application::AppResult<String> {
    let trimmed = base_url.trim().trim_end_matches('/').to_ascii_lowercase();
    if trimmed.is_empty() {
        return Err(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::ImportUrlRequired,
            "Arr base URL is required",
        ));
    }
    Ok(format!("{}:{trimmed}", kind.as_str()))
}

pub(crate) fn source_from_input(
    kind: ExternalArrSourceKind,
    connection: ExternalImportConnectionInput,
) -> scryer_application::AppResult<ExternalArrImportSource> {
    let kind = app_arr_source_kind(kind);
    let source_key = normalized_external_arr_source_key(kind, &connection.base_url)?;
    Ok(ExternalArrImportSource {
        kind,
        source_key,
        base_url: connection.base_url,
        api_key: connection.api_key,
    })
}

pub(crate) fn client_for_arr_source(
    source: &ExternalArrImportSource,
) -> scryer_application::AppResult<ExternalArrClient> {
    match source.kind {
        AppArrSourceKind::Sonarr => {
            ExternalArrClient::for_sonarr_v4(source.base_url.clone(), source.api_key.clone())
        }
        AppArrSourceKind::Radarr => {
            ExternalArrClient::for_radarr_v6(source.base_url.clone(), source.api_key.clone())
        }
    }
}

pub(crate) fn source_connection_fingerprint(source: &ExternalArrImportSource) -> String {
    format!(
        "{}|{}|{}",
        source.kind.as_str(),
        source
            .base_url
            .trim()
            .trim_end_matches('/')
            .to_ascii_lowercase(),
        source.api_key.trim()
    )
}

pub(crate) fn gql_warmup_status(
    status: ExternalImportMonitorWarmupStatus,
) -> ExternalImportMonitorWarmupStatusValue {
    match status {
        ExternalImportMonitorWarmupStatus::Queued => ExternalImportMonitorWarmupStatusValue::Queued,
        ExternalImportMonitorWarmupStatus::Running => {
            ExternalImportMonitorWarmupStatusValue::Running
        }
        ExternalImportMonitorWarmupStatus::Completed => {
            ExternalImportMonitorWarmupStatusValue::Completed
        }
        ExternalImportMonitorWarmupStatus::Canceled => {
            ExternalImportMonitorWarmupStatusValue::Canceled
        }
        ExternalImportMonitorWarmupStatus::Failed => ExternalImportMonitorWarmupStatusValue::Failed,
    }
}

#[derive(Clone)]
pub(crate) struct ResolvedSourceMapping {
    pub(crate) library_id: String,
    pub(crate) source_warmup_session_id: Option<String>,
    pub(crate) arr_root_path: String,
    pub(crate) scryer_root_path: String,
    pub(crate) facet: MediaFacet,
}

pub(crate) fn source_mapping_root_paths(
    source: &ExternalImportArrSourceWarmupResult,
) -> Vec<String> {
    let mut roots = BTreeMap::<String, String>::new();
    for root in &source.root_folders {
        let key = normalize_import_path_key(&root.path);
        if !key.is_empty() {
            roots.entry(key).or_insert_with(|| root.path.clone());
        }
    }
    for root_path in &source.title_root_paths {
        let key = normalize_import_path_key(root_path);
        if !key.is_empty() {
            roots.entry(key).or_insert_with(|| root_path.clone());
        }
    }
    roots.into_values().collect()
}

#[derive(Clone)]
pub(crate) struct ExternalImportSourceSettingSignal {
    pub(crate) source_key: String,
    pub(crate) source_kind: AppArrSourceKind,
    pub(crate) title_count: i32,
    pub(crate) rename_enabled: Option<bool>,
    pub(crate) rename_template: Option<String>,
    pub(crate) folder_template: Option<String>,
    pub(crate) nfo_write_on_import: Option<bool>,
    pub(crate) plexmatch_write_on_import: Option<bool>,
    pub(crate) set_permissions_linux: Option<bool>,
    pub(crate) folder_chmod: Option<String>,
    pub(crate) chown_group: Option<String>,
}

pub(crate) struct ExternalImportLibrarySettingAccumulator {
    pub(crate) library_id: String,
    pub(crate) facet: MediaFacet,
    pub(crate) sources: BTreeMap<String, ExternalImportSourceSettingSignal>,
    pub(crate) quality_profile_counts: BTreeMap<(String, i64), i32>,
    pub(crate) quality_profile_total: i32,
    pub(crate) monitor_specials_true: i32,
    pub(crate) monitor_specials_total: i32,
}

impl ExternalImportLibrarySettingAccumulator {
    pub(crate) fn new(library_id: String, facet: MediaFacet) -> Self {
        Self {
            library_id,
            facet,
            sources: BTreeMap::new(),
            quality_profile_counts: BTreeMap::new(),
            quality_profile_total: 0,
            monitor_specials_true: 0,
            monitor_specials_total: 0,
        }
    }
}

pub(crate) fn build_external_import_library_setting_accumulators(
    source_results: &BTreeMap<String, ExternalImportArrSourceWarmupResult>,
    mappings: &HashMap<String, ResolvedSourceMapping>,
) -> BTreeMap<String, ExternalImportLibrarySettingAccumulator> {
    let mut accumulators = BTreeMap::<String, ExternalImportLibrarySettingAccumulator>::new();

    for mapping in mappings.values() {
        let Some(session_id) = mapping.source_warmup_session_id.as_deref() else {
            continue;
        };
        let Some(source_result) = source_results.get(session_id) else {
            continue;
        };
        let accumulator = accumulators
            .entry(mapping.library_id.clone())
            .or_insert_with(|| {
                ExternalImportLibrarySettingAccumulator::new(
                    mapping.library_id.clone(),
                    mapping.facet.clone(),
                )
            });
        accumulator
            .sources
            .entry(session_id.to_string())
            .or_insert_with(|| external_import_source_setting_signal(source_result));
    }

    accumulators
}

pub(crate) fn external_import_source_setting_signal(
    source_result: &ExternalImportArrSourceWarmupResult,
) -> ExternalImportSourceSettingSignal {
    ExternalImportSourceSettingSignal {
        source_key: source_result.source_key.clone(),
        source_kind: source_result.kind,
        title_count: 0,
        rename_enabled: source_result
            .naming_config
            .as_ref()
            .and_then(|config| config.rename_enabled),
        rename_template: source_result
            .naming_config
            .as_ref()
            .and_then(|config| config.standard_format.clone()),
        folder_template: source_result
            .naming_config
            .as_ref()
            .and_then(|config| config.folder_format.clone()),
        nfo_write_on_import: source_result_nfo_write_signal(source_result),
        plexmatch_write_on_import: source_result_plexmatch_write_signal(source_result),
        set_permissions_linux: source_result
            .media_management_config
            .as_ref()
            .and_then(|config| config.set_permissions_linux),
        folder_chmod: source_result
            .media_management_config
            .as_ref()
            .and_then(|config| config.chmod_folder.clone()),
        chown_group: source_result
            .media_management_config
            .as_ref()
            .and_then(|config| config.chown_group.clone()),
    }
}

pub(crate) fn source_result_nfo_write_signal(
    source_result: &ExternalImportArrSourceWarmupResult,
) -> Option<bool> {
    if source_result.metadata_providers.is_empty() {
        return None;
    }
    Some(source_result.metadata_providers.iter().any(|provider| {
        if !provider.enable {
            return false;
        }
        let implementation = provider.implementation.to_ascii_lowercase();
        if !implementation.contains("xbmc") && !implementation.contains("kodi") {
            return false;
        }
        match source_result.kind {
            AppArrSourceKind::Radarr => {
                provider.fields.switch("movieMetadata").unwrap_or(false)
                    || provider.fields.switch("useMovieNfo").unwrap_or(false)
            }
            AppArrSourceKind::Sonarr => {
                provider.fields.switch("seriesMetadata").unwrap_or(false)
                    || provider.fields.switch("episodeMetadata").unwrap_or(false)
            }
        }
    }))
}

pub(crate) fn source_result_plexmatch_write_signal(
    source_result: &ExternalImportArrSourceWarmupResult,
) -> Option<bool> {
    if source_result.metadata_providers.is_empty() {
        return None;
    }
    Some(source_result.metadata_providers.iter().any(|provider| {
        provider.enable
            && provider
                .implementation
                .to_ascii_lowercase()
                .contains("plex")
    }))
}

pub(crate) fn record_movie_setting_sample(
    accumulators: &mut BTreeMap<String, ExternalImportLibrarySettingAccumulator>,
    mapping: &ResolvedSourceMapping,
    movie: &ArrMovie,
) {
    let Some(session_id) = mapping.source_warmup_session_id.as_deref() else {
        return;
    };
    let Some(accumulator) = accumulators.get_mut(&mapping.library_id) else {
        return;
    };
    if let Some(source) = accumulator.sources.get_mut(session_id) {
        source.title_count = source.title_count.saturating_add(1);
    }
    if let Some(profile_id) = movie.quality_profile_id {
        accumulator.quality_profile_total = accumulator.quality_profile_total.saturating_add(1);
        *accumulator
            .quality_profile_counts
            .entry((session_id.to_string(), profile_id))
            .or_insert(0) += 1;
    }
}

pub(crate) fn record_series_setting_sample(
    accumulators: &mut BTreeMap<String, ExternalImportLibrarySettingAccumulator>,
    mapping: &ResolvedSourceMapping,
    series: &ArrSeries,
) {
    let Some(session_id) = mapping.source_warmup_session_id.as_deref() else {
        return;
    };
    let Some(accumulator) = accumulators.get_mut(&mapping.library_id) else {
        return;
    };
    if let Some(source) = accumulator.sources.get_mut(session_id) {
        source.title_count = source.title_count.saturating_add(1);
    }
    if let Some(profile_id) = series.quality_profile_id {
        accumulator.quality_profile_total = accumulator.quality_profile_total.saturating_add(1);
        *accumulator
            .quality_profile_counts
            .entry((session_id.to_string(), profile_id))
            .or_insert(0) += 1;
    }
    // Sonarr's season 0 monitored flag is what Monitor specials carries.
    if monitors_specials(&mapping.facet)
        && let Some(season_zero) = series
            .seasons
            .iter()
            .find(|season| season.season_number == 0)
    {
        accumulator.monitor_specials_total = accumulator.monitor_specials_total.saturating_add(1);
        if season_zero.monitored {
            accumulator.monitor_specials_true = accumulator.monitor_specials_true.saturating_add(1);
        }
    }
}

pub(crate) fn derive_external_import_library_setting_applications(
    accumulators: &BTreeMap<String, ExternalImportLibrarySettingAccumulator>,
    source_results: &BTreeMap<String, ExternalImportArrSourceWarmupResult>,
    catalog_profiles: &[scryer_application::QualityProfile],
) -> Vec<ExternalImportLibrarySettingApplicationPayload> {
    let mut applications = Vec::new();
    for accumulator in accumulators.values() {
        push_bool_consensus_application(
            &mut applications,
            accumulator,
            ExternalImportLibrarySettingKey::RenameEnabled,
            |source| source.rename_enabled,
            true,
            true,
        );
        push_string_consensus_application(
            &mut applications,
            accumulator,
            ExternalImportLibrarySettingKey::RenameTemplate,
            |source| source.rename_template.as_deref(),
            false,
        );
        push_string_consensus_application(
            &mut applications,
            accumulator,
            ExternalImportLibrarySettingKey::FolderTemplate,
            |source| source.folder_template.as_deref(),
            false,
        );
        push_bool_consensus_application(
            &mut applications,
            accumulator,
            ExternalImportLibrarySettingKey::NfoWriteOnImport,
            |source| source.nfo_write_on_import,
            true,
            false,
        );
        if facet_definition(&accumulator.facet)
            .settings
            .plexmatch_write_on_import_key
            .is_some()
        {
            push_bool_consensus_application(
                &mut applications,
                accumulator,
                ExternalImportLibrarySettingKey::PlexmatchWriteOnImport,
                |source| source.plexmatch_write_on_import,
                true,
                false,
            );
        }
        push_bool_consensus_application(
            &mut applications,
            accumulator,
            ExternalImportLibrarySettingKey::SetPermissionsLinux,
            |source| source.set_permissions_linux,
            true,
            true,
        );
        push_string_consensus_application(
            &mut applications,
            accumulator,
            ExternalImportLibrarySettingKey::FolderChmod,
            |source| source.folder_chmod.as_deref(),
            true,
        );
        push_string_consensus_application(
            &mut applications,
            accumulator,
            ExternalImportLibrarySettingKey::ChownGroup,
            |source| source.chown_group.as_deref(),
            true,
        );
        push_quality_profile_application(
            &mut applications,
            accumulator,
            source_results,
            catalog_profiles,
        );
        push_monitor_specials_application(&mut applications, accumulator);
    }
    applications
}

pub(crate) fn push_bool_consensus_application<F>(
    applications: &mut Vec<ExternalImportLibrarySettingApplicationPayload>,
    accumulator: &ExternalImportLibrarySettingAccumulator,
    setting: ExternalImportLibrarySettingKey,
    value_for_source: F,
    auto_apply: bool,
    include_false: bool,
) where
    F: Fn(&ExternalImportSourceSettingSignal) -> Option<bool>,
{
    let sources = accumulator.sources.values().collect::<Vec<_>>();
    let values = sources
        .iter()
        .copied()
        .filter_map(|source| value_for_source(source).map(|value| (source, value)))
        .collect::<Vec<_>>();
    if values.is_empty() {
        if !sources.is_empty() {
            applications.push(setting_application(
                accumulator,
                setting,
                empty_setting_value(),
                ExternalImportLibrarySettingConfidence::Low,
                ExternalImportLibrarySettingDisposition::Skipped,
                source_evidence(sources.iter().copied()),
                Some("one or more contributing sources did not report this setting".to_string()),
            ));
        }
        return;
    }
    if values.len() != sources.len() {
        applications.push(setting_application(
            accumulator,
            setting,
            empty_setting_value(),
            ExternalImportLibrarySettingConfidence::Low,
            ExternalImportLibrarySettingDisposition::Skipped,
            source_evidence(sources.iter().copied()),
            Some("one or more contributing sources did not report this setting".to_string()),
        ));
        return;
    }
    let first = values[0].1;
    if values.iter().all(|(_, value)| *value == first) {
        if first || include_false {
            applications.push(setting_application(
                accumulator,
                setting,
                bool_setting_value(first),
                ExternalImportLibrarySettingConfidence::High,
                if auto_apply {
                    ExternalImportLibrarySettingDisposition::AutoApplied
                } else {
                    ExternalImportLibrarySettingDisposition::Suggested
                },
                source_evidence(values.iter().map(|(source, _)| *source)),
                None,
            ));
        }
    } else {
        applications.push(setting_application(
            accumulator,
            setting,
            empty_setting_value(),
            ExternalImportLibrarySettingConfidence::Low,
            ExternalImportLibrarySettingDisposition::Skipped,
            source_evidence(values.iter().map(|(source, _)| *source)),
            Some("contributing sources disagree".to_string()),
        ));
    }
}

pub(crate) fn push_string_consensus_application<F>(
    applications: &mut Vec<ExternalImportLibrarySettingApplicationPayload>,
    accumulator: &ExternalImportLibrarySettingAccumulator,
    setting: ExternalImportLibrarySettingKey,
    value_for_source: F,
    auto_apply: bool,
) where
    F: Fn(&ExternalImportSourceSettingSignal) -> Option<&str>,
{
    let sources = accumulator.sources.values().collect::<Vec<_>>();
    let values = sources
        .iter()
        .copied()
        .filter_map(|source| {
            value_for_source(source)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| (source, value))
        })
        .collect::<Vec<_>>();
    if values.is_empty() {
        if !sources.is_empty() {
            applications.push(setting_application(
                accumulator,
                setting,
                empty_setting_value(),
                ExternalImportLibrarySettingConfidence::Low,
                ExternalImportLibrarySettingDisposition::Skipped,
                source_evidence(sources.iter().copied()),
                Some("one or more contributing sources did not report this setting".to_string()),
            ));
        }
        return;
    }
    if values.len() != sources.len() {
        applications.push(setting_application(
            accumulator,
            setting,
            empty_setting_value(),
            ExternalImportLibrarySettingConfidence::Low,
            ExternalImportLibrarySettingDisposition::Skipped,
            source_evidence(sources.iter().copied()),
            Some("one or more contributing sources did not report this setting".to_string()),
        ));
        return;
    }
    let first = values[0].1;
    if values.iter().all(|(_, value)| *value == first) {
        applications.push(setting_application(
            accumulator,
            setting,
            string_setting_value(first.to_string()),
            ExternalImportLibrarySettingConfidence::High,
            if auto_apply {
                ExternalImportLibrarySettingDisposition::AutoApplied
            } else {
                ExternalImportLibrarySettingDisposition::Suggested
            },
            source_evidence(values.iter().map(|(source, _)| *source)),
            None,
        ));
    } else {
        applications.push(setting_application(
            accumulator,
            setting,
            empty_setting_value(),
            ExternalImportLibrarySettingConfidence::Low,
            ExternalImportLibrarySettingDisposition::Skipped,
            source_evidence(values.iter().map(|(source, _)| *source)),
            Some("contributing sources disagree".to_string()),
        ));
    }
}

pub(crate) fn push_quality_profile_application(
    applications: &mut Vec<ExternalImportLibrarySettingApplicationPayload>,
    accumulator: &ExternalImportLibrarySettingAccumulator,
    source_results: &BTreeMap<String, ExternalImportArrSourceWarmupResult>,
    catalog_profiles: &[scryer_application::QualityProfile],
) {
    if accumulator.quality_profile_total < EXTERNAL_IMPORT_DERIVED_SETTING_MIN_SAMPLE {
        return;
    }

    let mut mapped_counts = BTreeMap::<String, i32>::new();
    for ((session_id, arr_profile_id), count) in &accumulator.quality_profile_counts {
        let Some(source_result) = source_results.get(session_id) else {
            continue;
        };
        let Some(arr_profile) = source_result
            .quality_profiles
            .iter()
            .find(|profile| profile.id == *arr_profile_id)
        else {
            continue;
        };
        let Some(profile_id) = resolve_arr_quality_profile_id(arr_profile, catalog_profiles) else {
            continue;
        };
        *mapped_counts.entry(profile_id).or_insert(0) += *count;
    }

    if mapped_counts.is_empty() {
        applications.push(setting_application(
            accumulator,
            ExternalImportLibrarySettingKey::QualityProfileId,
            empty_setting_value(),
            ExternalImportLibrarySettingConfidence::Low,
            ExternalImportLibrarySettingDisposition::Skipped,
            title_count_evidence(accumulator, 0, accumulator.quality_profile_total),
            Some("no Arr quality profile mapped unambiguously to Scryer".to_string()),
        ));
        return;
    }

    let Some((profile_id, count)) = mapped_counts
        .iter()
        .max_by(|left, right| left.1.cmp(right.1).then_with(|| left.0.cmp(right.0)))
    else {
        return;
    };
    if !meets_dominance_threshold(*count, accumulator.quality_profile_total) {
        applications.push(setting_application(
            accumulator,
            ExternalImportLibrarySettingKey::QualityProfileId,
            empty_setting_value(),
            ExternalImportLibrarySettingConfidence::Low,
            ExternalImportLibrarySettingDisposition::Skipped,
            title_count_evidence(accumulator, *count, accumulator.quality_profile_total),
            Some("dominant mapped Arr quality profile is below confidence threshold".to_string()),
        ));
        return;
    }

    let profile_id = profile_id.clone();
    let evidence = title_count_evidence(accumulator, *count, accumulator.quality_profile_total);
    applications.push(setting_application(
        accumulator,
        ExternalImportLibrarySettingKey::QualityProfileId,
        string_setting_value(profile_id.clone()),
        ExternalImportLibrarySettingConfidence::High,
        ExternalImportLibrarySettingDisposition::AutoApplied,
        evidence.clone(),
        None,
    ));
    applications.push(setting_application(
        accumulator,
        ExternalImportLibrarySettingKey::RequestQualityProfileIds,
        string_list_setting_value(vec![profile_id]),
        ExternalImportLibrarySettingConfidence::High,
        ExternalImportLibrarySettingDisposition::AutoApplied,
        evidence,
        None,
    ));
}

/// Whether libraries of the facet have a Monitor specials setting.
pub(crate) fn monitors_specials(facet: &MediaFacet) -> bool {
    facet_definition(facet)
        .settings
        .monitor_specials_key
        .is_some()
}

pub(crate) fn push_monitor_specials_application(
    applications: &mut Vec<ExternalImportLibrarySettingApplicationPayload>,
    accumulator: &ExternalImportLibrarySettingAccumulator,
) {
    if !monitors_specials(&accumulator.facet)
        || accumulator.monitor_specials_total < EXTERNAL_IMPORT_DERIVED_SETTING_MIN_SAMPLE
    {
        return;
    }

    let true_count = accumulator.monitor_specials_true;
    let false_count = accumulator
        .monitor_specials_total
        .saturating_sub(accumulator.monitor_specials_true);
    let (value, matching_count) = if true_count >= false_count {
        (true, true_count)
    } else {
        (false, false_count)
    };
    if !meets_dominance_threshold(matching_count, accumulator.monitor_specials_total) {
        applications.push(setting_application(
            accumulator,
            ExternalImportLibrarySettingKey::MonitorSpecials,
            empty_setting_value(),
            ExternalImportLibrarySettingConfidence::Low,
            ExternalImportLibrarySettingDisposition::Skipped,
            title_count_evidence(
                accumulator,
                matching_count,
                accumulator.monitor_specials_total,
            ),
            Some("season zero monitoring is not dominant enough".to_string()),
        ));
        return;
    }

    applications.push(setting_application(
        accumulator,
        ExternalImportLibrarySettingKey::MonitorSpecials,
        bool_setting_value(value),
        ExternalImportLibrarySettingConfidence::High,
        ExternalImportLibrarySettingDisposition::AutoApplied,
        title_count_evidence(
            accumulator,
            matching_count,
            accumulator.monitor_specials_total,
        ),
        None,
    ));
}

pub(crate) fn setting_application(
    accumulator: &ExternalImportLibrarySettingAccumulator,
    setting: ExternalImportLibrarySettingKey,
    value: ExternalImportLibrarySettingValuePayload,
    confidence: ExternalImportLibrarySettingConfidence,
    disposition: ExternalImportLibrarySettingDisposition,
    evidence: Vec<ExternalImportLibrarySettingEvidencePayload>,
    reason: Option<String>,
) -> ExternalImportLibrarySettingApplicationPayload {
    ExternalImportLibrarySettingApplicationPayload {
        library_id: ID::from(accumulator.library_id.clone()),
        facet: MediaFacetValue::from_domain(accumulator.facet.clone()),
        setting,
        value,
        confidence,
        disposition,
        evidence,
        reason,
    }
}

pub(crate) fn source_evidence<'a>(
    sources: impl Iterator<Item = &'a ExternalImportSourceSettingSignal>,
) -> Vec<ExternalImportLibrarySettingEvidencePayload> {
    sources
        .map(|source| {
            let count = source.title_count.max(1);
            ExternalImportLibrarySettingEvidencePayload {
                source_key: source.source_key.clone(),
                source_kind: gql_arr_source_kind(source.source_kind),
                matching_count: count,
                total_count: count,
                detail: None,
            }
        })
        .collect()
}

pub(crate) fn title_count_evidence(
    accumulator: &ExternalImportLibrarySettingAccumulator,
    matching_count: i32,
    total_count: i32,
) -> Vec<ExternalImportLibrarySettingEvidencePayload> {
    accumulator
        .sources
        .values()
        .map(|source| ExternalImportLibrarySettingEvidencePayload {
            source_key: source.source_key.clone(),
            source_kind: gql_arr_source_kind(source.source_kind),
            matching_count,
            total_count,
            detail: None,
        })
        .collect()
}

pub(crate) fn resolve_arr_quality_profile_id(
    arr_profile: &scryer_application::external_import::ArrQualityProfile,
    catalog_profiles: &[scryer_application::QualityProfile],
) -> Option<String> {
    let arr_id_key = normalize_quality_profile_match_key(&arr_profile.id.to_string());
    let arr_name_key = normalize_quality_profile_match_key(&arr_profile.name);
    let mut matches = catalog_profiles
        .iter()
        .filter(|profile| {
            let id_key = normalize_quality_profile_match_key(&profile.id);
            let name_key = normalize_quality_profile_match_key(&profile.name);
            id_key == arr_id_key
                || id_key == arr_name_key
                || name_key == arr_id_key
                || name_key == arr_name_key
        })
        .map(|profile| profile.id.clone())
        .collect::<Vec<_>>();
    matches.sort();
    matches.dedup();
    if matches.len() == 1 {
        matches.into_iter().next()
    } else {
        None
    }
}

pub(crate) async fn apply_external_import_library_setting_applications(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    applications: &mut [ExternalImportLibrarySettingApplicationPayload],
) -> scryer_application::AppResult<()> {
    let mut library_drafts = BTreeMap::<String, ExternalImportLibrarySettingsAutoApplyDraft>::new();
    let mut rename_by_facet = BTreeMap::<String, (MediaFacet, bool)>::new();
    let mut rename_conflict_facets = HashSet::<String>::new();

    for application in applications.iter() {
        if application.disposition != ExternalImportLibrarySettingDisposition::AutoApplied {
            continue;
        }
        let library_id = application.library_id.to_string();
        match application.setting {
            ExternalImportLibrarySettingKey::RenameEnabled => {
                let Some(value) = application.value.bool_value else {
                    continue;
                };
                let facet = application.facet.into_domain();
                let facet_key = facet.as_str().to_string();
                match rename_by_facet.get(&facet_key) {
                    Some((_, existing)) if *existing != value => {
                        rename_conflict_facets.insert(facet_key);
                    }
                    Some(_) => {}
                    None => {
                        rename_by_facet.insert(facet_key, (facet, value));
                    }
                }
            }
            ExternalImportLibrarySettingKey::NfoWriteOnImport => {
                library_drafts
                    .entry(library_id)
                    .or_default()
                    .nfo_write_on_import = application.value.bool_value;
            }
            ExternalImportLibrarySettingKey::PlexmatchWriteOnImport => {
                library_drafts
                    .entry(library_id)
                    .or_default()
                    .plexmatch_write_on_import = application.value.bool_value;
            }
            ExternalImportLibrarySettingKey::SetPermissionsLinux => {
                library_drafts
                    .entry(library_id)
                    .or_default()
                    .set_permissions_linux = application.value.bool_value;
            }
            ExternalImportLibrarySettingKey::FolderChmod => {
                library_drafts.entry(library_id).or_default().folder_chmod =
                    application.value.string_value.clone();
            }
            ExternalImportLibrarySettingKey::ChownGroup => {
                library_drafts.entry(library_id).or_default().chown_group =
                    application.value.string_value.clone();
            }
            ExternalImportLibrarySettingKey::QualityProfileId => {
                library_drafts
                    .entry(library_id)
                    .or_default()
                    .quality_profile_id = application.value.string_value.clone();
            }
            ExternalImportLibrarySettingKey::RequestQualityProfileIds => {
                library_drafts
                    .entry(library_id)
                    .or_default()
                    .request_quality_profile_ids = application.value.string_list_value.clone();
            }
            ExternalImportLibrarySettingKey::MonitorSpecials => {
                library_drafts
                    .entry(library_id)
                    .or_default()
                    .monitor_specials = application.value.bool_value;
            }
            ExternalImportLibrarySettingKey::RenameTemplate
            | ExternalImportLibrarySettingKey::FolderTemplate
            | ExternalImportLibrarySettingKey::RequiredAudioLanguages => {}
        }
    }

    for conflict_facet in rename_conflict_facets {
        for application in applications.iter_mut().filter(|application| {
            application.setting == ExternalImportLibrarySettingKey::RenameEnabled
                && application.facet.as_scope_id() == conflict_facet
                && application.disposition == ExternalImportLibrarySettingDisposition::AutoApplied
        }) {
            application.disposition = ExternalImportLibrarySettingDisposition::Skipped;
            application.reason =
                Some("facet-level rename signals disagree across selected libraries".to_string());
        }
        rename_by_facet.remove(&conflict_facet);
    }

    for (_, (facet, value)) in rename_by_facet {
        let changed_keys = app
            .apply_external_import_media_settings_auto_apply(actor, facet.clone(), Some(value))
            .await?;
        let changed = changed_keys.iter().any(|key| key == RENAME_ENABLED_KEY);
        for application in applications.iter_mut().filter(|application| {
            application.setting == ExternalImportLibrarySettingKey::RenameEnabled
                && application.facet == MediaFacetValue::from_domain(facet.clone())
                && application.disposition == ExternalImportLibrarySettingDisposition::AutoApplied
        }) {
            if !changed {
                application.disposition = ExternalImportLibrarySettingDisposition::Skipped;
                application.reason =
                    Some("target setting already has an explicit override".to_string());
            }
        }
    }

    for (library_id, draft) in library_drafts {
        let result = app
            .apply_external_import_library_settings_auto_apply(actor, &library_id, draft)
            .await?;
        let changed_keys = result.changed_keys;
        let skipped_reasons = result
            .skipped_keys
            .into_iter()
            .map(|skipped| (skipped.key_name, skipped.reason))
            .collect::<BTreeMap<_, _>>();
        for application in applications.iter_mut().filter(|application| {
            application.library_id.to_string() == library_id
                && application.disposition == ExternalImportLibrarySettingDisposition::AutoApplied
                && is_external_import_library_auto_apply_setting(application.setting)
        }) {
            let Some(key_name) = external_import_application_setting_key_name(
                application.setting,
                application.facet.into_domain(),
            ) else {
                continue;
            };
            if !changed_keys.iter().any(|key| key == key_name) {
                application.disposition = ExternalImportLibrarySettingDisposition::Skipped;
                application.reason =
                    Some(skipped_reasons.get(key_name).cloned().unwrap_or_else(|| {
                        "target setting already has an explicit override".to_string()
                    }));
            }
        }
    }

    Ok(())
}

pub(crate) fn external_import_application_setting_key_name(
    setting: ExternalImportLibrarySettingKey,
    facet: MediaFacet,
) -> Option<&'static str> {
    let settings = &facet_definition(&facet).settings;
    match setting {
        ExternalImportLibrarySettingKey::RenameEnabled => Some(RENAME_ENABLED_KEY),
        ExternalImportLibrarySettingKey::NfoWriteOnImport => Some(settings.nfo_write_on_import_key),
        ExternalImportLibrarySettingKey::PlexmatchWriteOnImport => {
            settings.plexmatch_write_on_import_key
        }
        ExternalImportLibrarySettingKey::SetPermissionsLinux => Some(SET_PERMISSIONS_LINUX_KEY),
        ExternalImportLibrarySettingKey::FolderChmod => Some(FOLDER_CHMOD_KEY),
        ExternalImportLibrarySettingKey::ChownGroup => Some(CHOWN_GROUP_KEY),
        ExternalImportLibrarySettingKey::QualityProfileId => Some(QUALITY_PROFILE_ID_KEY),
        ExternalImportLibrarySettingKey::RequestQualityProfileIds => {
            Some(REQUEST_QUALITY_PROFILE_IDS_KEY)
        }
        ExternalImportLibrarySettingKey::MonitorSpecials => settings.monitor_specials_key,
        ExternalImportLibrarySettingKey::RenameTemplate
        | ExternalImportLibrarySettingKey::FolderTemplate
        | ExternalImportLibrarySettingKey::RequiredAudioLanguages => None,
    }
}

pub(crate) fn movie_monitor_merge_key(entry: &ExternalImportMonitorMovieEntry) -> String {
    entry
        .tmdb_id
        .as_deref()
        .map(|value| format!("tmdb:{value}"))
        .or_else(|| {
            entry
                .imdb_id
                .as_deref()
                .map(|value| format!("imdb:{value}"))
        })
        .or_else(|| entry.path.as_deref().map(|value| format!("path:{value}")))
        .unwrap_or_else(|| "unknown".to_string())
}

pub(crate) fn movie_monitor_merge_key_for_source(
    entry: &ExternalImportMonitorMovieEntry,
    source_key: &str,
    arr_movie_id: i64,
) -> String {
    let key = movie_monitor_merge_key(entry);
    if key == "unknown" {
        format!("source:{source_key}:movie:{arr_movie_id}")
    } else {
        key
    }
}

pub(crate) fn series_monitor_merge_key(entry: &ExternalImportMonitorSeriesEntry) -> String {
    entry
        .tvdb_id
        .as_deref()
        .map(|value| format!("tvdb:{value}"))
        .or_else(|| entry.path.as_deref().map(|value| format!("path:{value}")))
        .unwrap_or_else(|| "unknown".to_string())
}

pub(crate) fn series_monitor_merge_key_for_source(
    facet: &MediaFacet,
    entry: &ExternalImportMonitorSeriesEntry,
    source_key: &str,
    arr_series_id: i64,
) -> String {
    let key = series_monitor_merge_key(entry);
    if key == "unknown" {
        format!(
            "facet:{}:source:{source_key}:series:{arr_series_id}",
            facet.as_str()
        )
    } else {
        format!("facet:{}:{key}", facet.as_str())
    }
}

pub(crate) fn merge_series_monitor_entry(
    existing: &mut ExternalImportMonitorSeriesEntry,
    incoming: ExternalImportMonitorSeriesEntry,
) {
    existing.monitored |= incoming.monitored;
    let mut seasons = existing
        .seasons
        .iter()
        .map(|season| (season.season_number, season.monitored))
        .collect::<HashMap<_, _>>();
    for season in incoming.seasons {
        seasons
            .entry(season.season_number)
            .and_modify(|monitored| *monitored |= season.monitored)
            .or_insert(season.monitored);
    }
    let mut season_entries = seasons
        .into_iter()
        .map(
            |(season_number, monitored)| ExternalImportMonitorSeasonEntry {
                season_number,
                monitored,
            },
        )
        .collect::<Vec<_>>();
    season_entries.sort_by_key(|season| season.season_number);
    existing.seasons = season_entries;

    let mut episodes = existing
        .episodes
        .iter()
        .map(|episode| {
            (
                episode
                    .tvdb_id
                    .as_deref()
                    .map(|value| format!("tvdb:{value}"))
                    .unwrap_or_else(|| {
                        format!(
                            "number:{}:{}",
                            episode.season_number, episode.episode_number
                        )
                    }),
                episode.clone(),
            )
        })
        .collect::<HashMap<_, _>>();
    for episode in incoming.episodes {
        let key = episode
            .tvdb_id
            .as_deref()
            .map(|value| format!("tvdb:{value}"))
            .unwrap_or_else(|| {
                format!(
                    "number:{}:{}",
                    episode.season_number, episode.episode_number
                )
            });
        episodes
            .entry(key)
            .and_modify(|existing| existing.monitored |= episode.monitored)
            .or_insert(episode);
    }
    let mut episode_entries = episodes.into_values().collect::<Vec<_>>();
    episode_entries.sort_by_key(|episode| {
        (
            episode.season_number,
            episode.episode_number,
            episode.tvdb_id.clone(),
        )
    });
    existing.episodes = episode_entries;
}

impl ProwlarrImportGroup {
    pub(crate) fn new(detected: DetectedProwlarrIndexer, source: &str) -> Self {
        let mut group = Self {
            base_url: detected.base_url.clone(),
            sources: Vec::new(),
            child_names: Vec::new(),
            api_key: None,
            api_key_conflict: false,
            has_direct_api_key: false,
        };
        group.merge(detected, source);
        group
    }

    pub(crate) fn merge(&mut self, detected: DetectedProwlarrIndexer, source: &str) {
        push_unique(&mut self.sources, source);
        push_unique(&mut self.child_names, &detected.child_name);
        if self.has_direct_api_key {
            return;
        }
        if let Some(api_key) = detected.api_key {
            match self.api_key.as_deref() {
                Some(existing) if existing != api_key => {
                    self.api_key = None;
                    self.api_key_conflict = true;
                }
                None if !self.api_key_conflict => {
                    self.api_key = Some(api_key);
                }
                _ => {}
            }
        }
    }

    pub(crate) fn requires_api_key_override(&self) -> bool {
        self.api_key_conflict || self.api_key.is_none()
    }

    pub(crate) fn dedup_key(&self) -> String {
        prowlarr_dedup_key(&self.base_url)
    }

    pub(crate) fn to_payload(&self) -> ExternalImportIndexerPayload {
        ExternalImportIndexerPayload {
            source_keys: self.sources.clone(),
            name: prowlarr_display_name(&self.base_url),
            implementation: "Prowlarr".to_string(),
            scryer_provider_type: Some("prowlarr".to_string()),
            base_url: Some(self.base_url.clone()),
            api_key_present: self.api_key.is_some(),
            dedup_key: self.dedup_key(),
            supported: true,
            child_count: i32::try_from(self.child_names.len()).unwrap_or(i32::MAX),
            child_names: self.child_names.clone(),
            requires_api_key_override: self.requires_api_key_override(),
            api_key_help_url: prowlarr_api_key_help_url(&self.base_url),
        }
    }
}

pub(crate) fn prowlarr_display_name(base_url: &str) -> String {
    let host = url::Url::parse(base_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| base_url.trim().trim_end_matches('/').to_string());
    format!("Prowlarr ({host})")
}

pub(crate) fn prowlarr_api_key_help_url(base_url: &str) -> Option<String> {
    let normalized = base_url.trim().trim_end_matches('/');
    url::Url::parse(normalized).ok()?;
    Some(format!("{normalized}/settings/general"))
}

pub(crate) fn merge_prowlarr_group(
    groups: &mut HashMap<String, ProwlarrImportGroup>,
    detected: DetectedProwlarrIndexer,
    source: &str,
) {
    let dedup_key = prowlarr_dedup_key(&detected.base_url);
    if let Some(group) = groups.get_mut(&dedup_key) {
        group.merge(detected, source);
    } else {
        groups.insert(dedup_key, ProwlarrImportGroup::new(detected, source));
    }
}

pub(crate) fn detect_imported_prowlarr_proxy_indexer(
    indexer: &ArrIndexer,
    linked_prowlarr_base_url: Option<&str>,
) -> Option<DetectedProwlarrIndexer> {
    if let Some(linked_prowlarr_base_url) = linked_prowlarr_base_url {
        external_import::detect_linked_prowlarr_proxy_indexer(indexer, linked_prowlarr_base_url)
    } else {
        external_import::detect_prowlarr_proxy_indexer(indexer)
    }
}

pub(crate) async fn source_import_payload(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    id: &str,
) -> GqlResult<ExternalImportSourceJobPayload> {
    let (run, progress) = app
        .source_import_status(actor, id)
        .await
        .map_err(to_gql_error)?;
    Ok(ExternalImportSourceJobPayload {
        // Fixed width and offset so clients can order snapshots by comparing strings.
        updated_at: run
            .updated_at
            .to_rfc3339_opts(chrono::SecondsFormat::Micros, true),
        run_id: run.id.into(),
        active: !run.status.is_terminal(),
        ready: progress.items.iter().all(|item| item.state.resolved()),
        items: progress
            .items
            .into_iter()
            .map(|item| ExternalImportSourceItemPayload {
                key: item.key,
                name: item.name,
                config_id: item.config_id.into(),
                kind: item.kind,
                state: match item.state {
                    scryer_application::source_import::SourceImportState::Queued => "queued",
                    scryer_application::source_import::SourceImportState::Installing => {
                        "installing"
                    }
                    scryer_application::source_import::SourceImportState::Checking => "checking",
                    scryer_application::source_import::SourceImportState::Saving => "saving",
                    scryer_application::source_import::SourceImportState::Succeeded => "succeeded",
                    scryer_application::source_import::SourceImportState::Failed => "failed",
                    scryer_application::source_import::SourceImportState::Interrupted => {
                        "interrupted"
                    }
                    scryer_application::source_import::SourceImportState::Skipped => "skipped",
                }
                .into(),
                reason: item.reason,
                message: item.message,
            })
            .collect(),
    })
}

pub(crate) async fn source_import_selections(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    input: ExecuteExternalImportInput,
) -> scryer_application::AppResult<Vec<scryer_application::source_import::SourceImportSelection>> {
    let selected_dc_keys: HashSet<String> = input
        .selected_download_client_dedup_keys
        .into_iter()
        .collect();
    let selected_idx_keys: HashSet<String> =
        input.selected_indexer_dedup_keys.into_iter().collect();
    let dc_api_key_overrides: HashMap<String, String> = input
        .download_client_api_key_overrides
        .into_iter()
        .map(|o| (o.dedup_key, o.api_key))
        .collect();
    let dc_password_overrides: HashMap<String, String> = input
        .download_client_password_overrides
        .into_iter()
        .map(|o| (o.dedup_key, o.password))
        .collect();
    let idx_api_key_overrides: HashMap<String, String> = input
        .indexer_api_key_overrides
        .into_iter()
        .map(|o| (o.dedup_key, o.api_key))
        .collect();

    let mut selections = Vec::new();

    // ── Collect download clients + indexers from external apps ─────────
    let mut all_download_clients: Vec<(ArrDownloadClient, String)> = Vec::new();
    let mut all_indexers: Vec<(ArrIndexer, String)> = Vec::new();
    let mut seen_dc_keys: HashSet<String> = HashSet::new();
    let mut seen_idx_keys: HashSet<String> = HashSet::new();
    let mut prowlarr_groups: HashMap<String, ProwlarrImportGroup> = HashMap::new();
    let linked_prowlarr_base_url = input.prowlarr.as_ref().map(|conn| conn.base_url.as_str());

    if let Some(conn) = &input.prowlarr {
        let dedup_key = prowlarr_dedup_key(&conn.base_url);
        if selected_idx_keys.contains(&dedup_key) {
            merge_direct_prowlarr_group(&mut prowlarr_groups, &conn.base_url, &conn.api_key, &[]);
        }
    }

    for session_id in input.source_warmup_session_ids {
        let session_id_string = session_id.to_string();
        let snapshot = app
            .get_external_import_monitor_warmup_status(actor, &session_id_string)
            .await?;
        if snapshot.status != ExternalImportMonitorWarmupStatus::Completed {
            return Err(AppError::validation_refused(
                scryer_application::source_import::refusal::SourceImportRefusal::SourceNotReady,
                "source discovery must complete before importing configurations",
            ));
        }
        let warmup = app
            .external_import_arr_source_warmup_result(actor, &session_id_string)
            .await?;

        for dc in warmup.download_clients {
            let mapped = map_download_client(&dc, &warmup.source_key);
            if mapped.supported
                && seen_dc_keys.insert(mapped.dedup_key.clone())
                && selected_dc_keys.contains(&mapped.dedup_key)
            {
                all_download_clients.push((dc, warmup.source_key.clone()));
            }
        }

        for idx in warmup.indexers {
            if external_import::should_skip_imported_indexer(&idx) {
                continue;
            }

            if let Some(detected) =
                detect_imported_prowlarr_proxy_indexer(&idx, linked_prowlarr_base_url)
            {
                let dedup_key = prowlarr_dedup_key(&detected.base_url);
                if selected_idx_keys.contains(&dedup_key) {
                    merge_prowlarr_group(&mut prowlarr_groups, detected, &warmup.source_key);
                }
                continue;
            }

            let mapped = map_indexer(&idx, &warmup.source_key);
            if mapped.supported
                && seen_idx_keys.insert(mapped.dedup_key.clone())
                && selected_idx_keys.contains(&mapped.dedup_key)
            {
                all_indexers.push((idx, warmup.source_key.clone()));
            }
        }
    }

    // ── Create download clients ───────────────────────────────────────
    for (dc, _source) in &all_download_clients {
        let Some(scryer_type) = external_import::map_download_client_type(&dc.implementation)
        else {
            continue;
        };

        let host = dc.fields.text("host").unwrap_or_default();
        let port = dc.fields.text_or_number("port").unwrap_or_default();
        let use_ssl = dc.fields.switch("useSsl").unwrap_or(false);
        let url_base = dc.fields.text("urlBase").unwrap_or_default();

        let mut config_obj = imported_download_client_connection_config(
            scryer_type,
            &host,
            &port,
            use_ssl,
            &url_base,
        );

        if scryer_type == "sabnzbd" || scryer_type == "weaver" {
            // Prefer a user-supplied override (needed when Sonarr/Radarr masked
            // the key), then fall back to the value fetched from the arr API.
            let dedup_key = format!("{}:{}:{}", scryer_type, host, port);
            let api_key = dc_api_key_overrides
                .get(&dedup_key)
                .cloned()
                .filter(|value| !value.trim().is_empty())
                .or_else(|| dc.fields.secret_text("apiKey"));
            // A missing key does not refuse the batch: the item fails on its own
            // with a credential reason and can be retried with a correction.
            if let Some(api_key) = api_key {
                config_obj.insert("api_key".into(), serde_json::Value::String(api_key));
            }
        } else {
            let dedup_key = format!("{}:{}:{}", scryer_type, host, port);
            if let Some(username) = dc.fields.text("username") {
                config_obj.insert("username".into(), serde_json::Value::String(username));
            }
            let password = dc_password_overrides
                .get(&dedup_key)
                .cloned()
                .filter(|value| !value.trim().is_empty())
                .or_else(|| dc.fields.secret_text("password"));
            if let Some(password) = password {
                config_obj.insert("password".into(), serde_json::Value::String(password));
            }
        }

        let config_json = serde_json::Value::Object(config_obj).to_string();

        selections.push(scryer_application::source_import::SourceImportSelection {
            key: format!("{}:{}:{}", scryer_type, host, port),
            name: dc.name.clone(),
            input: scryer_application::source_import::SourceImportInput::DownloadClient(
                NewDownloadClientConfig {
                    name: dc.name.clone(),
                    client_type: scryer_type.to_string(),
                    config_json,
                    client_priority: 0,
                    is_enabled: true,
                    proxy_config_id: None,
                },
            ),
        });
    }
    for group in prowlarr_groups.values() {
        let key = group.dedup_key();
        let api_key = idx_api_key_overrides
            .get(&key)
            .map(String::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                (!group.api_key_conflict)
                    .then(|| group.api_key.clone())
                    .flatten()
            });
        let name = prowlarr_display_name(&group.base_url);
        // Without a key the item is still accepted; the run fails it individually.
        let input =
            scryer_application::source_import::SourceImportInput::Indexer(NewIndexerConfig {
                name: name.clone(),
                provider_type: "prowlarr".into(),
                config_json: Some(prowlarr_parent_config_json(
                    &group.base_url,
                    api_key.as_deref().unwrap_or_default(),
                )),
                rate_limit_seconds: None,
                rate_limit_burst: None,
                max_queries_per_minute: None,
                max_requests_per_month: None,
                max_grabs_per_month: None,
                max_requests_per_day: None,
                max_grabs_per_day: None,
                is_enabled: true,
                enable_interactive_search: false,
                enable_auto_search: false,
                proxy_config_id: None,
                download_client_id: None,
            });
        selections.push(scryer_application::source_import::SourceImportSelection {
            key,
            name,
            input,
        });
    }
    for (idx, _) in all_indexers {
        let Some(provider_type) = external_import::map_indexer_provider_type(&idx.implementation)
        else {
            continue;
        };
        let base_url = idx.fields.text("baseUrl").unwrap_or_default();
        let key = format!("{}:{}", provider_type, base_url);
        let api_key = idx_api_key_overrides
            .get(&key)
            .cloned()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| idx.fields.secret_text("apiKey"));
        selections.push(scryer_application::source_import::SourceImportSelection {
            key,
            name: idx.name.clone(),
            input: scryer_application::source_import::SourceImportInput::ImportedIndexer {
                name: idx.name,
                provider_type: provider_type.into(),
                base_url,
                api_key,
                api_path: idx.fields.text("apiPath"),
            },
        });
    }
    selections.sort_by(|left, right| left.key.cmp(&right.key));
    let resolved: HashSet<_> = selections.iter().map(|item| item.key.as_str()).collect();
    if selected_dc_keys
        .iter()
        .chain(&selected_idx_keys)
        .any(|key| !resolved.contains(key.as_str()))
    {
        return Err(AppError::validation_refused(
            scryer_application::source_import::refusal::SourceImportRefusal::InvalidRequest,
            "a selected source is unavailable in the completed discovery snapshots",
        ));
    }
    Ok(selections)
}

pub(crate) fn movie_scan_hint_from_arr(movie: &ArrMovie) -> Option<LibraryScanHint> {
    let file_path = movie.file_path.as_deref()?;
    let path_key = library_scan_file_leaf_key(file_path)?;
    let full_path_key = library_scan_file_full_path_key(file_path);
    let mut ids = Vec::new();
    if let Some(tmdb_id) = movie
        .tmdb_id
        .as_deref()
        .and_then(|value| ExternalIdHint::normalized(ExternalIdProvider::Tmdb, value))
    {
        ids.push(tmdb_id);
    }
    if let Some(imdb_id) = movie
        .imdb_id
        .as_deref()
        .and_then(|value| ExternalIdHint::normalized(ExternalIdProvider::Imdb, value))
    {
        ids.push(imdb_id);
    }

    (!ids.is_empty()).then_some(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportRadarr,
        facet: LibraryScanHintFacet::Movie,
        path_key,
        full_path_key,
        ids,
    })
}

pub(crate) fn series_folder_scan_hint_from_arr(series: &ArrSeries) -> Option<LibraryScanHint> {
    let series_path = series.path.as_deref()?;
    let path_key = library_scan_folder_leaf_key(series_path)?;
    let full_path_key = library_scan_folder_full_path_key(series_path);
    let ids = series
        .tvdb_id
        .as_deref()
        .and_then(|value| ExternalIdHint::normalized(ExternalIdProvider::Tvdb, value))
        .map(|id| vec![id])?;

    Some(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportSonarr,
        facet: LibraryScanHintFacet::Series,
        path_key,
        full_path_key,
        ids,
    })
}

pub(crate) fn series_episode_scan_hint_from_arr(
    series: &ArrSeries,
    episode: &ArrEpisode,
) -> Option<LibraryScanHint> {
    let file_path = episode.file_path.as_deref()?;
    let path_key = library_scan_file_leaf_key(file_path)?;
    let full_path_key = library_scan_file_full_path_key(file_path);
    let ids = series
        .tvdb_id
        .as_deref()
        .and_then(|value| ExternalIdHint::normalized(ExternalIdProvider::Tvdb, value))
        .map(|id| vec![id])?;

    Some(LibraryScanHint {
        source: LibraryScanHintSource::ExternalImportSonarr,
        facet: LibraryScanHintFacet::Series,
        path_key,
        full_path_key,
        ids,
    })
}

pub(crate) fn push_sonarr_scan_hints_for_mapping(
    scan_hints: &mut LibraryScanHintSet,
    facet: &MediaFacet,
    series: &ArrSeries,
    episodes: &[ArrEpisode],
) {
    if !facet_definition(facet).has_episodes {
        return;
    }
    if let Some(hint) = series_folder_scan_hint_from_arr(series) {
        scan_hints.push(hint);
    }
    for episode in episodes {
        if let Some(hint) = series_episode_scan_hint_from_arr(series, episode) {
            scan_hints.push(hint);
        }
    }
}

pub(crate) fn mapped_arr_file_path(
    file: &ArrSourceFile,
    owner_path: Option<&str>,
    mapping: &ResolvedSourceMapping,
) -> Option<String> {
    let root = mapping.arr_root_path.trim();
    let windows =
        root.starts_with("\\\\") || root.starts_with("//") || root.as_bytes().get(1) == Some(&b':');
    let root = source_path_parts(root, windows, true)?;
    let owner = source_path_parts(owner_path?, windows, true)?;
    let same_parts = |left: &[&str], right: &[&str]| {
        left.len() == right.len()
            && left.iter().zip(right).all(|(left, right)| {
                if windows {
                    left.eq_ignore_ascii_case(right)
                } else {
                    left == right
                }
            })
    };
    if !same_parts(owner.get(..root.len())?, &root) {
        return None;
    }
    let relative = file
        .relative_path
        .as_deref()
        .map(|path| source_path_parts(path, windows, false))
        .unwrap_or_else(|| Some(Vec::new()))?;
    let file_parts = if let Some(path) = file.path.as_deref() {
        let parts = source_path_parts(path, windows, true)?;
        let file_relative = parts.get(owner.len()..)?;
        if !same_parts(parts.get(..owner.len())?, &owner)
            || (!relative.is_empty() && !same_parts(file_relative, &relative))
            || file_relative.is_empty()
        {
            return None;
        }
        parts
    } else {
        if relative.is_empty() {
            return None;
        }
        owner.into_iter().chain(relative).collect()
    };
    let mut mapped = std::path::PathBuf::from(&mapping.scryer_root_path);
    for part in file_parts.get(root.len()..)? {
        mapped.push(part);
    }
    arr_snapshot_path_key(mapped.to_str()?)
}

pub(crate) fn stage_arr_file(
    run_id: &str,
    mapping: &ResolvedSourceMapping,
    expected_owner: i64,
    owner_path: Option<&str>,
    owner: ArrSnapshotFileOwner,
    file: ArrSourceFile,
) -> Option<ArrSnapshotFile> {
    if !file.details_loaded || file.owner_id != expected_owner {
        return None;
    }
    let size_bytes = match file.size_bytes.filter(|size| *size > 0) {
        Some(size) => Some(i64::try_from(size).ok()?),
        None => None,
    };
    let path = mapped_arr_file_path(&file, owner_path, mapping)?;
    Some(ArrSnapshotFile {
        run_id: run_id.to_owned(),
        path,
        size_bytes,
        owner,
        history_enriched: file.history_enriched,
        facts: file.facts,
    })
}

pub(crate) fn stage_sonarr_files(
    run_id: &str,
    mapping: &ResolvedSourceMapping,
    series: &ArrSeries,
    episodes: &mut [ArrEpisode],
) -> Vec<ArrSnapshotFile> {
    let Some(tvdb_id) = series
        .tvdb_id
        .as_deref()
        .and_then(|id| ExternalIdHint::normalized(ExternalIdProvider::Tvdb, id))
        .map(|id| id.value)
    else {
        return Vec::new();
    };
    let mut files = BTreeMap::new();
    for episode in episodes
        .iter_mut()
        .filter(|episode| episode.series_id == series.id)
    {
        let Some(file) = episode.file_evidence.take() else {
            continue;
        };
        let file_id = file.id;
        let owner = ArrSnapshotFileOwner::Series {
            tvdb_id: tvdb_id.clone(),
            episodes: vec![ArrSnapshotEpisode {
                tvdb_id: episode.tvdb_id.clone(),
                season_number: episode.season_number,
                episode_number: episode.episode_number,
            }],
        };
        let Some(staged) = stage_arr_file(
            run_id,
            mapping,
            series.id,
            series.path.as_deref(),
            owner,
            file,
        ) else {
            continue;
        };
        if episode.file_path.is_none() {
            episode.file_path = Some(staged.path.clone());
        }
        match files.entry(file_id) {
            std::collections::btree_map::Entry::Vacant(slot) => {
                slot.insert(Some(staged));
            }
            std::collections::btree_map::Entry::Occupied(mut slot) => {
                let Some(existing): Option<&mut ArrSnapshotFile> = slot.get_mut().as_mut() else {
                    continue;
                };
                if existing.path != staged.path
                    || matches!((existing.size_bytes, staged.size_bytes), (Some(a), Some(b)) if a != b)
                {
                    slot.insert(None);
                } else if let (
                    ArrSnapshotFileOwner::Series {
                        episodes: existing_episodes,
                        ..
                    },
                    ArrSnapshotFileOwner::Series {
                        episodes: incoming_episodes,
                        ..
                    },
                ) = (&mut existing.owner, staged.owner)
                {
                    existing_episodes.extend(incoming_episodes);
                    existing.size_bytes = existing.size_bytes.or(staged.size_bytes);
                    if !existing.facts.has_facts()
                        || (staged.history_enriched && !existing.history_enriched)
                    {
                        existing.facts = staged.facts;
                        existing.history_enriched = staged.history_enriched;
                    }
                }
            }
        }
    }
    files
        .into_values()
        .flatten()
        .filter(|file| file.facts.has_facts())
        .collect()
}

pub(crate) fn record_warmed_file_evidence(
    result: &mut ExternalImportArrSourceWarmupResult,
    file: &ArrSourceFile,
) {
    if !file.details_loaded || (file.path.is_none() && file.relative_path.is_none()) {
        result.file_evidence_partial = true;
        return;
    }
    if !file.facts.has_facts() {
        return;
    }
    let count = if file.history_enriched {
        &mut result.file_evidence_from_history
    } else {
        &mut result.file_evidence_direct
    };
    *count = count.saturating_add(1);
}

pub(crate) fn record_file_evidence_warnings(
    result: &mut ExternalImportArrSourceWarmupResult,
    warnings: Vec<String>,
) {
    result.file_evidence_partial |= !warnings.is_empty();
    for warning in warnings {
        if result.signal_warnings.len() < 32 {
            push_unique(&mut result.signal_warnings, &warning);
        }
    }
}

pub(crate) fn movie_monitor_entry_from_arr(movie: &ArrMovie) -> ExternalImportMonitorMovieEntry {
    ExternalImportMonitorMovieEntry {
        tmdb_id: movie.tmdb_id.clone(),
        imdb_id: movie.imdb_id.clone(),
        title: movie.title.clone(),
        path: movie.path.clone(),
        monitored: movie.monitored,
    }
}

pub(crate) fn series_monitor_entry_from_arr(
    series: ArrSeries,
    episodes: Vec<ArrEpisode>,
) -> ExternalImportMonitorSeriesEntry {
    let title_monitored = series.monitored;
    let season_defaults = series
        .seasons
        .iter()
        .map(|season| (season.season_number, season.monitored))
        .collect::<HashMap<_, _>>();

    ExternalImportMonitorSeriesEntry {
        tvdb_id: series.tvdb_id,
        title: series.title,
        path: series.path,
        monitored: title_monitored,
        seasons: series
            .seasons
            .into_iter()
            .filter(|season| season.monitored != title_monitored)
            .map(|season| ExternalImportMonitorSeasonEntry {
                season_number: season.season_number,
                monitored: season.monitored,
            })
            .collect(),
        episodes: episodes
            .into_iter()
            .filter(|episode| {
                let effective_default = season_defaults
                    .get(&episode.season_number)
                    .copied()
                    .unwrap_or(title_monitored);
                episode.monitored != effective_default
            })
            .map(|episode| ExternalImportMonitorEpisodeEntry {
                tvdb_id: episode.tvdb_id,
                season_number: episode.season_number,
                episode_number: episode.episode_number,
                monitored: episode.monitored,
            })
            .collect(),
    }
}

pub(crate) fn recompute_warmup_overall_progress(
    snapshot: &mut ExternalImportMonitorWarmupProgressSnapshot,
) {
    let components = [
        (
            snapshot.movies_total_known,
            snapshot.movies_progress.clone(),
        ),
        (
            snapshot.series_total_known,
            snapshot.series_progress.clone(),
        ),
        (
            snapshot.episode_fetch_total_known,
            snapshot.episode_fetch_progress.clone(),
        ),
        (
            snapshot.snapshot_build_total_known,
            snapshot.snapshot_build_progress.clone(),
        ),
    ];

    snapshot.overall_total_known = components.iter().all(|(known, _)| *known);
    snapshot.overall_progress.total = components.iter().map(|(_, progress)| progress.total).sum();
    snapshot.overall_progress.completed = components
        .iter()
        .map(|(_, progress)| progress.completed)
        .sum();
    snapshot.overall_progress.failed = components.iter().map(|(_, progress)| progress.failed).sum();
}

pub(crate) async fn publish_warmup_progress(
    app: &scryer_application::AppUseCase,
    session_id: &str,
    snapshot: &mut ExternalImportMonitorWarmupProgressSnapshot,
) {
    recompute_warmup_overall_progress(snapshot);
    app.update_external_import_monitor_warmup_progress(session_id, snapshot.clone())
        .await;
}

pub(crate) async fn clear_external_import_arr_source_snapshot_chunks(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    session_id: &str,
) -> scryer_application::AppResult<()> {
    app.clear_external_import_arr_source_session_chunks(actor, session_id)
        .await
}

pub(crate) async fn maintain_external_import_source_sessions(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
) -> scryer_application::AppResult<()> {
    app.maintain_external_import_arr_source_sessions(actor)
        .await
}

pub(crate) async fn capture_external_import_arr_source_warmup(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    session_id: &str,
    source: &ExternalArrImportSource,
    cancel_token: &CancellationToken,
    snapshot: &mut ExternalImportMonitorWarmupProgressSnapshot,
) -> scryer_application::AppResult<()> {
    clear_external_import_arr_source_snapshot_chunks(app, actor, session_id).await?;

    snapshot.status = ExternalImportMonitorWarmupStatus::Running;
    snapshot.phase = match source.kind {
        AppArrSourceKind::Radarr => ExternalImportMonitorWarmupPhase::LoadingMovies,
        AppArrSourceKind::Sonarr => ExternalImportMonitorWarmupPhase::LoadingSeries,
    };
    publish_warmup_progress(app, session_id, snapshot).await;

    let client = client_for_arr_source(source)?;
    let (_app_name, version) = client.test_connection().await?;
    let root_folders = client.list_root_folders().await.unwrap_or_default();
    let download_clients = client.list_download_clients().await.unwrap_or_default();
    let indexers = client.list_indexers().await.unwrap_or_default();
    let mut signal_warnings = Vec::new();
    let naming_config = match client.get_naming_config().await {
        Ok(config) => Some(config),
        Err(error) => {
            signal_warnings.push(format!("naming config unavailable: {error}"));
            None
        }
    };
    let media_management_config = match client.get_media_management_config().await {
        Ok(config) => Some(config),
        Err(error) => {
            signal_warnings.push(format!("media management config unavailable: {error}"));
            None
        }
    };
    let metadata_providers = match client.list_metadata_providers().await {
        Ok(providers) => providers,
        Err(error) => {
            signal_warnings.push(format!("metadata providers unavailable: {error}"));
            Vec::new()
        }
    };
    let quality_profiles = match client.list_quality_profiles().await {
        Ok(profiles) => profiles,
        Err(error) => {
            signal_warnings.push(format!("quality profiles unavailable: {error}"));
            Vec::new()
        }
    };
    let mut result = ExternalImportArrSourceWarmupResult {
        source_key: source.source_key.clone(),
        kind: source.kind,
        base_url: source.base_url.clone(),
        version: Some(version),
        root_folders,
        title_root_paths: Vec::new(),
        naming_config,
        media_management_config,
        metadata_providers,
        quality_profiles,
        signal_warnings,
        file_evidence_direct: 0,
        file_evidence_from_history: 0,
        file_evidence_partial: false,
        download_clients,
        indexers,
    };
    app.set_external_import_arr_source_warmup_result(session_id, result.clone())
        .await;

    match source.kind {
        AppArrSourceKind::Radarr => {
            let mut movie_writer = SnapshotChunkWriter::new(
                app.clone(),
                actor.clone(),
                session_id.to_string(),
                MediaFacet::Movie,
                ExternalImportMonitorSnapshotEntryKind::Movie,
            );
            let mut movies = client.list_movies().await?;
            let total = i32::try_from(movies.len()).unwrap_or(i32::MAX);
            snapshot.movies_total_known = true;
            snapshot.movies_progress.total = total;
            snapshot.matched_movie_count = total;
            publish_warmup_progress(app, session_id, snapshot).await;
            let warnings = tokio::select! {
                biased;
                () = cancel_token.cancelled() => return Ok(()),
                warnings = client.enrich_movie_files(&mut movies) => warnings,
            };
            record_file_evidence_warnings(&mut result, warnings);

            for movie in movies {
                if cancel_token.is_cancelled() {
                    return Ok(());
                }
                if let Some(file) = &movie.file_evidence {
                    record_warmed_file_evidence(&mut result, file);
                }
                movie_writer.push(&movie).await?;
                push_unique(&mut result.title_root_paths, &movie.root_folder_path);
                snapshot.movies_progress.completed =
                    snapshot.movies_progress.completed.saturating_add(1);
                if should_publish_progress(snapshot.movies_progress.completed) {
                    publish_warmup_progress(app, session_id, snapshot).await;
                }
            }
            movie_writer.finish().await?;
        }
        AppArrSourceKind::Sonarr => {
            let all_series = client.list_series().await?;
            let total = i32::try_from(all_series.len()).unwrap_or(i32::MAX);
            snapshot.series_total_known = true;
            snapshot.series_progress.total = total;
            snapshot.matched_series_count = total;
            publish_warmup_progress(app, session_id, snapshot).await;

            snapshot.phase = ExternalImportMonitorWarmupPhase::LoadingEpisodes;
            publish_warmup_progress(app, session_id, snapshot).await;

            // Episode fetching is throttled to a few instances at a time via a
            // global semaphore. Acquire it cancellation-aware: a warmup that was
            // superseded/cancelled (e.g. the operator edited the connection,
            // spawning a fresh session) must NOT keep competing for — or briefly
            // hold — one of the scarce permits, or it would starve the live
            // warmup and leave it stuck at "loading episodes" forever.
            if cancel_token.is_cancelled() {
                return Ok(());
            }
            let _active_instance_permit: OwnedSemaphorePermit = tokio::select! {
                biased;
                () = cancel_token.cancelled() => return Ok(()),
                permit = sonarr_active_episode_instance_semaphore().acquire_owned() => {
                    permit.map_err(|err| {
                        AppError::Repository(format!(
                            "failed to acquire Sonarr episode warmup slot: {err}"
                        ))
                    })?
                }
            };
            let mut series_writer = SnapshotChunkWriter::new(
                app.clone(),
                actor.clone(),
                session_id.to_string(),
                MediaFacet::Series,
                ExternalImportMonitorSnapshotEntryKind::Series,
            );
            let mut pending_series = all_series.into_iter();
            let mut join_set = JoinSet::new();

            let spawn_episode_fetch = |join_set: &mut JoinSet<(
                ArrSeries,
                scryer_application::AppResult<Vec<ArrEpisode>>,
            )>,
                                       client: &ExternalArrClient,
                                       series: ArrSeries| {
                let client = client.clone();
                join_set.spawn(async move {
                    let series_path = series.path.clone();
                    let result = client
                        .list_episodes_for_series(series.id, series_path.as_deref())
                        .await;
                    (series, result)
                });
            };

            for _ in 0..SONARR_EPISODE_FETCH_CONCURRENCY_PER_INSTANCE {
                let Some(series) = pending_series.next() else {
                    break;
                };
                spawn_episode_fetch(&mut join_set, &client, series);
            }

            let mut fetched_series = Vec::new();
            let mut fetched_episodes = Vec::new();
            while let Some(join_result) = join_set.join_next().await {
                if cancel_token.is_cancelled() {
                    return Ok(());
                }
                let (series, episodes_result) = join_result.map_err(|err| {
                    AppError::Repository(format!("failed to join Sonarr episode fetch task: {err}"))
                })?;
                let episodes = episodes_result?;
                fetched_series.push((series, episodes.len()));
                fetched_episodes.extend(episodes);
                if let Some(next_series) = pending_series.next() {
                    spawn_episode_fetch(&mut join_set, &client, next_series);
                }
                if fetched_series.len() < SONARR_EPISODE_FETCH_CONCURRENCY_PER_INSTANCE
                    && !join_set.is_empty()
                {
                    continue;
                }
                let anime_series_ids: HashSet<_> = fetched_series
                    .iter()
                    .filter_map(|(series, _)| {
                        series
                            .series_type
                            .as_deref()
                            .is_some_and(|kind| kind.eq_ignore_ascii_case("anime"))
                            .then_some(series.id)
                    })
                    .collect();
                let warnings = tokio::select! {
                    biased;
                    () = cancel_token.cancelled() => return Ok(()),
                    warnings = client.enrich_episode_files(&mut fetched_episodes, &anime_series_ids) => warnings,
                };
                record_file_evidence_warnings(&mut result, warnings);
                let mut episodes = std::mem::take(&mut fetched_episodes).into_iter();
                for (series, count) in fetched_series.drain(..) {
                    let episodes = episodes.by_ref().take(count).collect::<Vec<_>>();
                    let mut unique_files: HashMap<i64, &ArrSourceFile> = HashMap::new();
                    for file in episodes
                        .iter()
                        .filter_map(|episode| episode.file_evidence.as_ref())
                    {
                        unique_files
                            .entry(file.id)
                            .and_modify(|prior| {
                                if file.history_enriched
                                    || (!prior.facts.has_facts() && file.facts.has_facts())
                                {
                                    *prior = file;
                                }
                            })
                            .or_insert(file);
                    }
                    for file in unique_files.into_values() {
                        record_warmed_file_evidence(&mut result, file);
                    }
                    push_unique(&mut result.title_root_paths, &series.root_folder_path);
                    let entry = ExternalImportArrSourceSeriesEntry { series, episodes };
                    series_writer.push(&entry).await?;
                    snapshot.series_progress.completed =
                        snapshot.series_progress.completed.saturating_add(1);
                    if should_publish_progress(snapshot.series_progress.completed) {
                        publish_warmup_progress(app, session_id, snapshot).await;
                    }
                }
            }
            series_writer.finish().await?;
        }
    }

    app.set_external_import_arr_source_warmup_result(session_id, result)
        .await;
    Ok(())
}

/// Apply the validated finalize input: walk every selected source's snapshot,
/// remap paths, merge monitored state per library, rewrite the apply snapshot,
/// and apply the derived library settings. Runs off the request future.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_external_import_finalize_job(
    app: scryer_application::AppUseCase,
    actor: scryer_domain::User,
    session_id: String,
    cancel_token: CancellationToken,
    mut snapshot: ExternalImportMonitorWarmupProgressSnapshot,
    source_results: BTreeMap<String, ExternalImportArrSourceWarmupResult>,
    source_order: Vec<String>,
    mappings: HashMap<String, ResolvedSourceMapping>,
    mut library_setting_accumulators: BTreeMap<String, ExternalImportLibrarySettingAccumulator>,
    catalog_quality_profiles: Vec<scryer_application::QualityProfile>,
) {
    let started_at = Instant::now();
    // Held for the whole apply and released when this task ends — including on
    // failure or cancellation — so the next finalize is never blocked behind an
    // abandoned run.
    let _apply_guard = app.acquire_external_import_apply_guard().await;

    let outcome = apply_external_import_finalize(
        &app,
        &actor,
        &session_id,
        &cancel_token,
        &mut snapshot,
        &source_results,
        &source_order,
        &mappings,
        &mut library_setting_accumulators,
        &catalog_quality_profiles,
    )
    .await;

    let canceled = cancel_token.is_cancelled();
    if outcome.is_err()
        && let Err(error) = clear_external_import_monitor_apply_targets(&app, &actor).await
    {
        tracing::warn!(%session_id, %error, "could not clear unfinished external import snapshots");
    }
    snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
    match outcome {
        Ok(()) => {
            snapshot.status = ExternalImportMonitorWarmupStatus::Completed;
            snapshot.error_message = None;
            // The denominator was an estimate from the source warmups; on
            // success the real count is authoritative.
            snapshot.snapshot_build_progress.total = snapshot.snapshot_build_progress.completed;
        }
        Err(_) if canceled => {
            snapshot.status = ExternalImportMonitorWarmupStatus::Canceled;
            snapshot.error_message = None;
        }
        Err(error) => {
            snapshot.status = ExternalImportMonitorWarmupStatus::Failed;
            snapshot.error_message = Some(error.to_string());
        }
    }
    publish_warmup_progress(&app, &session_id, &mut snapshot).await;

    tracing::info!(
        session_id = %session_id,
        entries = snapshot.snapshot_build_progress.completed,
        duration_ms = started_at.elapsed().as_millis() as u64,
        terminal_status = match snapshot.status {
            ExternalImportMonitorWarmupStatus::Completed => "completed",
            ExternalImportMonitorWarmupStatus::Canceled => "canceled",
            _ => "failed",
        },
        "external import finalize apply finished"
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn apply_external_import_finalize(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    session_id: &str,
    cancel_token: &CancellationToken,
    snapshot: &mut ExternalImportMonitorWarmupProgressSnapshot,
    source_results: &BTreeMap<String, ExternalImportArrSourceWarmupResult>,
    source_order: &[String],
    mappings: &HashMap<String, ResolvedSourceMapping>,
    library_setting_accumulators: &mut BTreeMap<String, ExternalImportLibrarySettingAccumulator>,
    catalog_quality_profiles: &[scryer_application::QualityProfile],
) -> scryer_application::AppResult<()> {
    // A re-run always starts from a clean apply target, so a previous attempt
    // that failed part-way never leaves half a snapshot behind.
    clear_external_import_monitor_apply_targets(app, actor).await?;
    let apply_session_id = scryer_application::EXTERNAL_IMPORT_MONITOR_APPLY_SESSION_ID;
    let mut scan_hints = LibraryScanHintSet::new();
    let mut file_chunks = ApplyFileChunks::default();
    // Merge maps: the only reason entries are held in memory at all is the
    // cross-source merge (the same title warmed from two instances must collapse
    // into one monitored state). They are keyed so one library's entries are
    // contiguous, which lets the write below stream straight out of the map.
    let mut movie_entries = BTreeMap::<(String, String), ExternalImportMonitorMovieEntry>::new();
    let mut series_entries =
        BTreeMap::<(String, String), (MediaFacet, ExternalImportMonitorSeriesEntry)>::new();

    {
        let mut progress = ExternalImportApplyProgress {
            app,
            session_id,
            snapshot,
            processed: 0,
            published_at: 0,
            published_instant: std::time::Instant::now(),
        };

        for source_session_id in source_order {
            let source_result = source_results
                .get(source_session_id)
                .expect("source order references loaded source");
            match source_result.kind {
                AppArrSourceKind::Radarr => {
                    process_external_import_source_chunk_entries::<ArrMovie, _>(
                        app,
                        actor,
                        source_session_id,
                        MediaFacet::Movie,
                        ExternalImportMonitorSnapshotEntryKind::Movie,
                        cancel_token,
                        &mut progress,
                        &mut file_chunks,
                        |movie, files| {
                            let key = mapping_key(
                                source_session_id,
                                &source_result.source_key,
                                &movie.root_folder_path,
                            );
                            let Some(mapping) = mappings.get(&key) else {
                                return Err(AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ImportMappingIncomplete,format!(
                                    "missing mapping for source {} root '{}'",
                                    source_result.source_key, movie.root_folder_path
                                )));
                            };
                            record_movie_setting_sample(
                                library_setting_accumulators,
                                mapping,
                                &movie,
                            );
                            // Remap in place: the deserialized entry is already
                            // owned here, so a clone per title is pure waste at
                            // catalog scale.
                            let movie_id = movie.id;
                            let mut remapped = movie;
                            if let Some(file) = remapped.file_evidence.take()
                                && let Some(file) = stage_arr_file(
                                    session_id,
                                    mapping,
                                    movie_id,
                                    remapped.path.as_deref(),
                                    ArrSnapshotFileOwner::Movie {
                                        tmdb_id: remapped.tmdb_id.clone(),
                                        imdb_id: remapped.imdb_id.clone(),
                                    },
                                    file,
                                )
                                && file.facts.has_facts()
                            {
                                if remapped.file_path.is_none() {
                                    remapped.file_path = Some(file.path.clone());
                                }
                                files.entry(mapping.library_id.clone())
                                    .or_insert_with(|| (MediaFacet::Movie, Vec::new()))
                                    .1.push(file);
                            }
                            remapped.path = remap_import_path(
                                remapped.path,
                                &mapping.arr_root_path,
                                &mapping.scryer_root_path,
                            );
                            remapped.file_path = remap_import_path(
                                remapped.file_path,
                                &mapping.arr_root_path,
                                &mapping.scryer_root_path,
                            );
                            if let Some(hint) = movie_scan_hint_from_arr(&remapped) {
                                scan_hints.push(hint);
                            }
                            let entry = movie_monitor_entry_from_arr(&remapped);
                            let merge_key = movie_monitor_merge_key_for_source(
                                &entry,
                                &source_result.source_key,
                                movie_id,
                            );
                            movie_entries
                                .entry((mapping.library_id.clone(), merge_key))
                                .and_modify(|existing| existing.monitored |= entry.monitored)
                                .or_insert(entry);
                            Ok(())
                        },
                    )
                    .await?;
                }
                AppArrSourceKind::Sonarr => {
                    process_external_import_source_chunk_entries::<
                        ExternalImportArrSourceSeriesEntry,
                        _,
                    >(
                        app,
                        actor,
                        source_session_id,
                        MediaFacet::Series,
                        ExternalImportMonitorSnapshotEntryKind::Series,
                        cancel_token,
                        &mut progress,
                        &mut file_chunks,
                        |series_entry, files| {
                            let key = mapping_key(
                                source_session_id,
                                &source_result.source_key,
                                &series_entry.series.root_folder_path,
                            );
                            let Some(mapping) = mappings.get(&key) else {
                                return Err(AppError::validation_refused(scryer_interface_core::refusal::InterfaceReason::ImportMappingIncomplete,format!(
                                    "missing mapping for source {} root '{}'",
                                    source_result.source_key, series_entry.series.root_folder_path
                                )));
                            };
                            record_series_setting_sample(
                                library_setting_accumulators,
                                mapping,
                                &series_entry.series,
                            );
                            // Move the series AND its episodes instead of
                            // cloning both: a Sonarr entry carries every episode
                            // of the show.
                            let ExternalImportArrSourceSeriesEntry {
                                series: mut remapped_series,
                                mut episodes,
                            } = series_entry;
                            let series_id = remapped_series.id;
                            let staged =
                                stage_sonarr_files(session_id, mapping, &remapped_series, &mut episodes);
                            if !staged.is_empty() {
                                files.entry(mapping.library_id.clone())
                                    .or_insert_with(|| (mapping.facet.clone(), Vec::new()))
                                    .1.extend(staged);
                            }
                            remapped_series.path = remap_import_path(
                                remapped_series.path,
                                &mapping.arr_root_path,
                                &mapping.scryer_root_path,
                            );
                            let remapped_episodes = episodes
                                .into_iter()
                                .map(|mut episode| {
                                    episode.file_path = remap_import_path(
                                        episode.file_path,
                                        &mapping.arr_root_path,
                                        &mapping.scryer_root_path,
                                    );
                                    episode
                                })
                                .collect::<Vec<_>>();
                            push_sonarr_scan_hints_for_mapping(
                                &mut scan_hints,
                                &mapping.facet,
                                &remapped_series,
                                &remapped_episodes,
                            );
                            let entry =
                                series_monitor_entry_from_arr(remapped_series, remapped_episodes);
                            let merge_key = series_monitor_merge_key_for_source(
                                &mapping.facet,
                                &entry,
                                &source_result.source_key,
                                series_id,
                            );
                            match series_entries.entry((mapping.library_id.clone(), merge_key)) {
                                std::collections::btree_map::Entry::Occupied(mut existing) => {
                                    merge_series_monitor_entry(&mut existing.get_mut().1, entry);
                                }
                                std::collections::btree_map::Entry::Vacant(slot) => {
                                    slot.insert((mapping.facet.clone(), entry));
                                }
                            }
                            Ok(())
                        },
                    )
                    .await?;
                }
            }
        }

        progress.publish().await;
    }

    // Stream the merged entries out of the map into one chunk writer per
    // library. The map is ordered by library id, so a library's entries are
    // contiguous and never need a second full-size Vec.
    let mut current_library: Option<String> = None;
    let mut writer: Option<SnapshotChunkWriter> = None;
    for ((library_id, _), entry) in movie_entries {
        if current_library.as_deref() != Some(library_id.as_str()) {
            if let Some(mut previous) = writer.take() {
                previous.finish().await?;
            }
            writer = Some(apply_chunk_writer(
                app,
                actor,
                &library_id,
                MediaFacet::Movie,
                file_chunks.next_index(&library_id),
            ));
            current_library = Some(library_id);
        }
        if let Some(writer) = writer.as_mut() {
            writer.push(&entry).await?;
        }
        tokio::task::yield_now().await;
    }
    if let Some(mut writer) = writer.take() {
        writer.finish().await?;
    }

    let mut current_group: Option<(String, String)> = None;
    let mut writer: Option<SnapshotChunkWriter> = None;
    for ((library_id, _), (facet, entry)) in series_entries {
        let group = (library_id.clone(), facet.as_str().to_string());
        if current_group.as_ref() != Some(&group) {
            if let Some(mut previous) = writer.take() {
                previous.finish().await?;
            }
            writer = Some(apply_chunk_writer(
                app,
                actor,
                &library_id,
                facet,
                file_chunks.next_index(&library_id),
            ));
            current_group = Some(group);
        }
        if let Some(writer) = writer.as_mut() {
            writer.push(&entry).await?;
        }
        tokio::task::yield_now().await;
    }
    if let Some(mut writer) = writer.take() {
        writer.finish().await?;
    }

    app.set_external_import_monitor_warmup_scan_hints(actor, apply_session_id, scan_hints)
        .await;
    let mut library_setting_applications = derive_external_import_library_setting_applications(
        library_setting_accumulators,
        source_results,
        catalog_quality_profiles,
    );
    apply_external_import_library_setting_applications(
        app,
        actor,
        &mut library_setting_applications,
    )
    .await?;
    if cancel_token.is_cancelled() {
        return Err(AppError::canceled(EXTERNAL_IMPORT_APPLY_CANCELED_MESSAGE));
    }
    file_chunks.mark_ready(app, actor, session_id).await?;

    // Source sessions are consumed only once the apply has fully landed, so a
    // failed run can be retried against the same warmed snapshots.
    for session_id in source_order {
        let _ = clear_external_import_arr_source_snapshot_chunks(app, actor, session_id).await;
        let _ = app
            .remove_external_import_monitor_warmup_session(actor, session_id)
            .await;
    }

    Ok(())
}

pub(crate) async fn run_external_import_arr_source_warmup_job(
    app: scryer_application::AppUseCase,
    actor: scryer_domain::User,
    session_id: String,
    source: ExternalArrImportSource,
    cancel_token: CancellationToken,
    mut snapshot: ExternalImportMonitorWarmupProgressSnapshot,
) {
    let outcome = capture_external_import_arr_source_warmup(
        &app,
        &actor,
        &session_id,
        &source,
        &cancel_token,
        &mut snapshot,
    )
    .await;

    if cancel_token.is_cancelled() {
        let _ = clear_external_import_arr_source_snapshot_chunks(&app, &actor, &session_id).await;
        snapshot.status = ExternalImportMonitorWarmupStatus::Canceled;
        snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
        snapshot.error_message = None;
        publish_warmup_progress(&app, &session_id, &mut snapshot).await;
        return;
    }

    match outcome {
        Ok(()) => {
            snapshot.status = ExternalImportMonitorWarmupStatus::Completed;
            snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
            publish_warmup_progress(&app, &session_id, &mut snapshot).await;
        }
        Err(err) => {
            let _ =
                clear_external_import_arr_source_snapshot_chunks(&app, &actor, &session_id).await;
            snapshot.status = ExternalImportMonitorWarmupStatus::Failed;
            snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
            snapshot.error_message = Some(err.to_string());
            publish_warmup_progress(&app, &session_id, &mut snapshot).await;
        }
    }
}

pub(crate) async fn run_external_import_prowlarr_warmup_job(
    app: scryer_application::AppUseCase,
    actor: scryer_domain::User,
    session_id: String,
    base_url: String,
    api_key: String,
    cancel_token: CancellationToken,
    mut snapshot: ExternalImportMonitorWarmupProgressSnapshot,
) {
    let started_at = Instant::now();
    snapshot.status = ExternalImportMonitorWarmupStatus::Running;
    snapshot.phase = ExternalImportMonitorWarmupPhase::LoadingIndexers;
    snapshot.error_message = None;
    publish_warmup_progress(&app, &session_id, &mut snapshot).await;

    let config_json = prowlarr_parent_config_json(&base_url, &api_key);
    let outcome = tokio::select! {
        _ = cancel_token.cancelled() => None,
        result = app.preview_managed_indexer_children(
            &actor,
            "prowlarr",
            Some(&config_json),
        ) => Some(result),
    };

    match outcome {
        None => {
            snapshot.status = ExternalImportMonitorWarmupStatus::Canceled;
            snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
            snapshot.error_message = None;
            publish_warmup_progress(&app, &session_id, &mut snapshot).await;
            tracing::info!(
                session_id = %session_id,
                child_count = 0,
                duration_ms = started_at.elapsed().as_millis() as u64,
                terminal_status = "canceled",
                "external Prowlarr import warmup finished"
            );
        }
        Some(Ok((validation, plan))) => {
            let child_count = plan.children.len().min(i32::MAX as usize) as i32;
            app.set_external_import_prowlarr_warmup_result(
                &session_id,
                ExternalImportProwlarrWarmupResult {
                    base_url,
                    api_key,
                    version: validation.server_version.clone(),
                    plan,
                },
            )
            .await;
            snapshot.overall_total_known = true;
            snapshot.overall_progress.total = child_count;
            snapshot.overall_progress.completed = child_count;
            snapshot.status = ExternalImportMonitorWarmupStatus::Completed;
            snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
            publish_warmup_progress(&app, &session_id, &mut snapshot).await;
            tracing::info!(
                session_id = %session_id,
                child_count,
                duration_ms = started_at.elapsed().as_millis() as u64,
                terminal_status = "completed",
                "external Prowlarr import warmup finished"
            );
        }
        Some(Err(error)) => {
            snapshot.status = ExternalImportMonitorWarmupStatus::Failed;
            snapshot.phase = ExternalImportMonitorWarmupPhase::Ready;
            snapshot.error_message = Some(error.to_string());
            publish_warmup_progress(&app, &session_id, &mut snapshot).await;
            tracing::warn!(
                session_id = %session_id,
                child_count = 0,
                duration_ms = started_at.elapsed().as_millis() as u64,
                terminal_status = "failed",
                "external Prowlarr import warmup finished"
            );
        }
    }
}

pub(crate) fn map_download_client(
    dc: &ArrDownloadClient,
    source: &str,
) -> ExternalImportDownloadClientPayload {
    let scryer_type = external_import::map_download_client_type(&dc.implementation);
    let host = dc.fields.text("host");
    let port = dc.fields.text_or_number("port");
    let use_ssl = dc.fields.switch("useSsl").unwrap_or(false);
    let url_base = dc.fields.text("urlBase");
    let username = dc.fields.text("username");
    // Use secret_text so that Sonarr/Radarr's "********" mask becomes
    // None — callers can then detect that the key must be entered manually.
    let api_key_present = dc.fields.secret_text("apiKey").is_some();
    let password = dc.fields.secret_text("password");

    let dedup_key = format!(
        "{}:{}:{}",
        scryer_type.unwrap_or("unsupported"),
        host.as_deref().unwrap_or(""),
        port.as_deref().unwrap_or("")
    );

    ExternalImportDownloadClientPayload {
        source_keys: vec![source.to_string()],
        name: dc.name.clone(),
        implementation: dc.implementation.clone(),
        scryer_client_type: scryer_type.map(str::to_string),
        host,
        port,
        use_ssl,
        url_base,
        username,
        api_key_present,
        dedup_key,
        supported: scryer_type.is_some(),
        requires_password_override: password.is_none()
            && scryer_type.is_some_and(|client_type| client_type == "nzbget"),
    }
}

pub(crate) fn map_indexer(idx: &ArrIndexer, source: &str) -> ExternalImportIndexerPayload {
    let scryer_type = external_import::map_indexer_provider_type(&idx.implementation);
    let base_url = idx.fields.text("baseUrl");
    let api_key_present = idx.fields.secret_text("apiKey").is_some();

    let dedup_key = format!(
        "{}:{}",
        scryer_type.unwrap_or("unsupported"),
        base_url.as_deref().unwrap_or("")
    );

    ExternalImportIndexerPayload {
        source_keys: vec![source.to_string()],
        name: idx.name.clone(),
        implementation: idx.implementation.clone(),
        scryer_provider_type: scryer_type.map(str::to_string),
        base_url,
        api_key_present,
        dedup_key,
        supported: scryer_type.is_some(),
        child_count: 0,
        child_names: Vec::new(),
        requires_api_key_override: false,
        api_key_help_url: None,
    }
}
