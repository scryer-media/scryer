use super::*;
use super::{check::*, execute::*, lookup::*, path_state::*, result_state::*, verification::*};

#[cfg(test)]
mod fixture_reasons {
    crate::reason_codes! {
        /// A reason another crate defines, or one only these tests know.
        pub(super) enum FixtureReason {
            /// The one refusal the fixture answers with.
            MatcherUnavailable => "fixture_matcher_unavailable",
        }
    }
}

mod category_admission;
mod import_target;
mod lookup_identity;
mod notifications;
mod path_state;
mod result_state;
mod route_gate;
mod snapshot_resolution;
mod srrdb_recovery;
mod verification;

use crate::null_repositories::test_nulls::{
    NullDownloadClient, NullDownloadClientConfigRepository, NullIndexerClient,
    NullReleaseAttemptRepository, NullUserRepository,
};
use crate::{
    ActivityKind, AppError, AppResult, AppServices, AppUseCase, ClientJobLocator, CollectionUpdate,
    CreateTitleOutcome, DomainEventRepository, DownloadClient, DownloadClientAddRequest,
    DownloadClientConfigRepository, DownloadGrabResult, DownloadSubmission,
    DownloadSubmissionIdentity, DownloadSubmissionRepository, EpisodeUpdate, FacetRegistry,
    ImportArtifact, ImportArtifactRepository, IndexerConfigRepository, JwtAuthConfig,
    PendingTitleHydration, QualityProfile, QualityProfileRepository, ScopedExternalId,
    SeriesMovieExternalIdLookupMatch, SettingsRepository, ShowRepository, TitleExternalIdLookup,
    TitleMetadataUpdate, TitleRepository,
};
use async_trait::async_trait;
use chrono::Utc;
use scryer_domain::{
    CalendarEpisode, Collection, CollectionType, DomainEvent, DomainEventFilter,
    DownloadClientConfig, DownloadQueueItem, DownloadQueueState, Episode, EpisodeType, Id,
    MediaFacet, NewDomainEvent, Title, TitleHistoryEventType, TitleMatchType, TrackedDownloadState,
    TrackedDownloadStatus, User,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::sync::Mutex;

type ScopedRecentCompletedCalls = Vec<(Vec<String>, Vec<String>)>;

#[derive(Default)]
struct TestTitleRepo {
    titles: Arc<Mutex<Vec<Title>>>,
    fail_matching: bool,
}

#[async_trait]
impl TitleRepository for TestTitleRepo {
    async fn list(
        &self,
        facet: Option<MediaFacet>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        let titles = self.titles.lock().await.clone();
        Ok(titles
            .into_iter()
            .filter(|title| {
                facet
                    .as_ref()
                    .is_none_or(|expected| &title.facet == expected)
            })
            .filter(|title| {
                query.as_ref().is_none_or(|value| {
                    title
                        .name
                        .to_ascii_lowercase()
                        .contains(&value.to_ascii_lowercase())
                })
            })
            .collect())
    }

    async fn list_by_external_ids(&self, source: &str, values: &[String]) -> AppResult<Vec<Title>> {
        let requested: Vec<&str> = values
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .collect();
        let titles = self.titles.lock().await;
        let mut matches = Vec::new();
        let mut seen = HashSet::new();
        for value in requested {
            if let Some(title) = titles.iter().find(|title| {
                title.external_ids.iter().any(|external_id| {
                    external_id.source.eq_ignore_ascii_case(source) && external_id.value == value
                })
            }) && seen.insert(title.id.clone())
            {
                matches.push(title.clone());
            }
        }
        Ok(matches)
    }

    async fn list_for_matching(
        &self,
        facet: Option<MediaFacet>,
        query: Option<String>,
    ) -> AppResult<Vec<Title>> {
        if self.fail_matching {
            return Err(AppError::not_found_reason(
                fixture_reasons::FixtureReason::MatcherUnavailable,
                "synthetic matcher failure",
            ));
        }
        self.list(facet, query).await
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<Title>> {
        let titles = self.titles.lock().await;
        Ok(titles.iter().find(|title| title.id == id).cloned())
    }

    async fn get_by_facet_and_slug(
        &self,
        facet: MediaFacet,
        slug: &str,
    ) -> AppResult<Option<Title>> {
        let normalized_slug = slug.trim();
        if normalized_slug.is_empty() {
            return Ok(None);
        }

        let titles = self.titles.lock().await;
        let matches = titles
            .iter()
            .filter(|title| {
                title.facet == facet
                    && title.slug.as_deref().is_some_and(|candidate| {
                        candidate.trim().eq_ignore_ascii_case(normalized_slug)
                    })
            })
            .cloned()
            .collect::<Vec<_>>();

        match matches.as_slice() {
            [] => Ok(None),
            [title] => Ok(Some(title.clone())),
            _ => Err(AppError::Validation(
                "multiple titles found for slug lookup".into(),
            )),
        }
    }

    async fn find_by_external_id(&self, source: &str, value: &str) -> AppResult<Option<Title>> {
        let titles = self.titles.lock().await;
        Ok(titles
            .iter()
            .find(|title| {
                title.external_ids.iter().any(|external_id| {
                    external_id.source.eq_ignore_ascii_case(source) && external_id.value == value
                })
            })
            .cloned())
    }

    async fn find_by_external_id_in_facet(
        &self,
        facet: MediaFacet,
        id: &scryer_domain::ExternalId,
    ) -> AppResult<Option<Title>> {
        let titles = self.titles.lock().await;
        Ok(titles
            .iter()
            .find(|title| {
                title.facet == facet
                    && title
                        .external_ids
                        .iter()
                        .any(|external_id| external_id.same_entity_as(id))
            })
            .cloned())
    }

    async fn create_or_get_existing(&self, title: Title) -> AppResult<CreateTitleOutcome> {
        Ok(CreateTitleOutcome {
            title: self.create(title).await?,
            reused_existing: false,
        })
    }

    async fn create(&self, title: Title) -> AppResult<Title> {
        self.titles.lock().await.push(title.clone());
        Ok(title)
    }

    async fn list_titles_due_for_hydration(
        &self,
        _: usize,
        _: &[MediaFacet],
    ) -> AppResult<Vec<PendingTitleHydration>> {
        Ok(vec![])
    }

    async fn mark_title_metadata_hydration_due_now(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn schedule_title_metadata_hydration_retry(
        &self,
        _: &str,
        _: &str,
        _: i64,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn clear_title_metadata_hydration_retry_state(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn update_metadata(
        &self,
        _: &str,
        _: Option<String>,
        _: Option<MediaFacet>,
        _: Option<scryer_domain::TitleSettingsPatch>,
        _: Option<String>,
    ) -> AppResult<Title> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn update_monitored(&self, _: &str, _: bool) -> AppResult<Title> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn update_title_hydrated_metadata(
        &self,
        _: &str,
        _: TitleMetadataUpdate,
    ) -> AppResult<Title> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn replace_match_state(
        &self,
        _: &str,
        _: Vec<scryer_domain::ExternalId>,
    ) -> AppResult<Title> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn delete(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn assign_title_folders(&self, _: &[crate::TitleFolderWrite]) -> AppResult<()> {
        Ok(())
    }
    async fn check_title_folder_writes(&self, _: &[crate::TitleFolderWrite]) -> AppResult<()> {
        Ok(())
    }

    async fn clear_metadata_language_for_all(&self) -> AppResult<u64> {
        Ok(0)
    }
}

#[derive(Default)]
struct TestShowRepo {
    collections: Arc<Mutex<Vec<Collection>>>,
    episodes: Arc<Mutex<Vec<Episode>>>,
    series_movie_links: Arc<Mutex<Vec<scryer_domain::SeriesMovieLink>>>,
}

#[async_trait]
impl ShowRepository for TestShowRepo {
    async fn list_series_movie_links_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<scryer_domain::SeriesMovieLink>> {
        Ok(self
            .series_movie_links
            .lock()
            .await
            .iter()
            .filter(|link| link.series_title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_series_movie_external_id_lookup_matches(
        &self,
        _: &[String],
        _: &[TitleExternalIdLookup],
    ) -> AppResult<Vec<SeriesMovieExternalIdLookupMatch>> {
        Ok(vec![])
    }

    async fn get_series_movie_link_by_id(
        &self,
        _: &str,
    ) -> AppResult<Option<scryer_domain::SeriesMovieLink>> {
        Ok(None)
    }

    async fn find_series_movie_link_by_legacy_collection_id(
        &self,
        collection_id: &str,
    ) -> AppResult<Option<scryer_domain::SeriesMovieLink>> {
        Ok(self
            .series_movie_links
            .lock()
            .await
            .iter()
            .find(|link| link.legacy_collection_id.as_deref() == Some(collection_id))
            .cloned())
    }

    async fn upsert_series_movie_link(
        &self,
        link: scryer_domain::SeriesMovieLink,
    ) -> AppResult<scryer_domain::SeriesMovieLink> {
        let mut links = self.series_movie_links.lock().await;
        links.retain(|existing| existing.id != link.id);
        links.push(link.clone());
        Ok(link)
    }

    async fn delete_stale_series_movie_links(&self, _: &str, _: &[String]) -> AppResult<()> {
        Ok(())
    }

    async fn list_collections_for_title(&self, title_id: &str) -> AppResult<Vec<Collection>> {
        let collections = self.collections.lock().await;
        Ok(collections
            .iter()
            .filter(|collection| collection.title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_collection_external_ids(&self, _: &str) -> AppResult<Vec<ScopedExternalId>> {
        Ok(vec![])
    }

    async fn list_collections_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, Vec<Collection>>> {
        let collections = self.collections.lock().await;
        let wanted = title_ids.iter().cloned().collect::<HashSet<_>>();
        let mut grouped = std::collections::HashMap::<String, Vec<Collection>>::new();
        for collection in collections.iter() {
            if wanted.contains(&collection.title_id) {
                grouped
                    .entry(collection.title_id.clone())
                    .or_default()
                    .push(collection.clone());
            }
        }
        Ok(grouped)
    }

    async fn get_collection_by_id(&self, collection_id: &str) -> AppResult<Option<Collection>> {
        let collections = self.collections.lock().await;
        Ok(collections
            .iter()
            .find(|collection| collection.id == collection_id)
            .cloned())
    }

    async fn get_collection_by_ordered_path(
        &self,
        ordered_path: &str,
    ) -> AppResult<Option<Collection>> {
        let collections = self.collections.lock().await;
        Ok(collections
            .iter()
            .find(|collection| collection.ordered_path.as_deref() == Some(ordered_path))
            .cloned())
    }

    async fn create_collection(&self, collection: Collection) -> AppResult<Collection> {
        self.collections.lock().await.push(collection.clone());
        Ok(collection)
    }

    async fn update_collection(&self, _: &str, _: CollectionUpdate) -> AppResult<Collection> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn set_collection_episodes_monitored(
        &self,
        _: &str,
        _: bool,
        _: scryer_domain::EpisodeSkipPolicy,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn set_collections_monitored(
        &self,
        collection_ids: &[String],
        monitored: bool,
    ) -> AppResult<()> {
        let wanted = collection_ids.iter().cloned().collect::<HashSet<_>>();
        let mut collections = self.collections.lock().await;
        for collection in collections.iter_mut() {
            if wanted.contains(&collection.id) {
                collection.monitored = monitored;
            }
        }
        Ok(())
    }

    async fn delete_collection(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn delete_collections_for_title(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn list_episodes_for_collection(&self, collection_id: &str) -> AppResult<Vec<Episode>> {
        let episodes = self.episodes.lock().await;
        Ok(episodes
            .iter()
            .filter(|episode| episode.collection_id.as_deref() == Some(collection_id))
            .cloned()
            .collect())
    }

    async fn list_episodes_for_title(&self, title_id: &str) -> AppResult<Vec<Episode>> {
        let episodes = self.episodes.lock().await;
        Ok(episodes
            .iter()
            .filter(|episode| episode.title_id == title_id)
            .cloned()
            .collect())
    }

    async fn list_episode_external_ids(&self, _: &str) -> AppResult<Vec<ScopedExternalId>> {
        Ok(vec![])
    }

    async fn get_episode_by_id(&self, episode_id: &str) -> AppResult<Option<Episode>> {
        let episodes = self.episodes.lock().await;
        Ok(episodes
            .iter()
            .find(|episode| episode.id == episode_id)
            .cloned())
    }

    async fn create_episode(&self, episode: Episode) -> AppResult<Episode> {
        self.episodes.lock().await.push(episode.clone());
        Ok(episode)
    }

    async fn update_episode(&self, _: &str, _: EpisodeUpdate) -> AppResult<Episode> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn set_episodes_monitored(
        &self,
        episode_ids: &[String],
        monitored: bool,
    ) -> AppResult<()> {
        let wanted = episode_ids.iter().cloned().collect::<HashSet<_>>();
        let mut episodes = self.episodes.lock().await;
        for episode in episodes.iter_mut() {
            if wanted.contains(&episode.id) {
                episode.monitored = monitored;
            }
        }
        Ok(())
    }

    async fn delete_episode(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn delete_episodes_for_title(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn find_episode_by_title_and_numbers(
        &self,
        title_id: &str,
        season_number: &str,
        episode_number: &str,
    ) -> AppResult<Option<Episode>> {
        let episodes = self.episodes.lock().await;
        Ok(episodes
            .iter()
            .find(|episode| {
                episode.title_id == title_id
                    && episode.season_number.as_deref() == Some(season_number)
                    && episode.episode_number.as_deref() == Some(episode_number)
            })
            .cloned())
    }

    async fn find_episode_by_title_and_absolute_number(
        &self,
        title_id: &str,
        absolute_number: &str,
    ) -> AppResult<Option<Episode>> {
        let episodes = self.episodes.lock().await;
        let title_episodes = episodes
            .iter()
            .filter(|episode| episode.title_id == title_id)
            .collect::<Vec<_>>();
        let scale = scryer_domain::AbsoluteScale::for_catalog(title_episodes.iter().copied());
        let wanted = absolute_number.trim().parse::<u32>().ok();
        Ok(title_episodes
            .into_iter()
            .find(|episode| match scale {
                scryer_domain::AbsoluteScale::Raw => {
                    episode.absolute_number.as_deref() == Some(absolute_number)
                }
                scryer_domain::AbsoluteScale::Contiguous => {
                    wanted.is_some() && scale.episode_absolute(episode) == wanted
                }
            })
            .cloned())
    }

    async fn absolute_scale_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<scryer_domain::AbsoluteScale> {
        let episodes = self.episodes.lock().await;
        Ok(scryer_domain::AbsoluteScale::for_catalog(
            episodes
                .iter()
                .filter(|episode| episode.title_id == title_id),
        ))
    }

    async fn list_primary_collection_summaries(
        &self,
        _: &[String],
    ) -> AppResult<Vec<crate::PrimaryCollectionSummary>> {
        Ok(vec![])
    }

    async fn list_episodes_in_date_range(
        &self,
        _: &str,
        _: &str,
        _: &[String],
        _: &crate::CalendarFilter,
    ) -> AppResult<Vec<CalendarEpisode>> {
        Ok(vec![])
    }

    async fn replace_anibridge_scoped_external_ids_for_title(
        &self,
        _: &str,
        _: Vec<ScopedExternalId>,
        _: Vec<ScopedExternalId>,
    ) -> AppResult<()> {
        Ok(())
    }
}

type ImportStatusUpdates = Arc<Mutex<Vec<(String, ImportStatus, Option<String>)>>>;

/// In-memory `imports` table: queued requests are appended (newest first on
/// listing, like the store), status updates are recorded per import id.
#[derive(Default)]
struct TestImportRepo {
    /// The download each import is recorded under; an import missing here has
    /// none in a batch read.
    canonical_ids: Mutex<HashMap<String, scryer_domain::download_identity::DownloadId>>,
    retry_download_id: std::sync::OnceLock<scryer_domain::download_identity::DownloadId>,
    retry_claims: Mutex<HashMap<String, crate::ImportRetryClaim>>,
    retry_finish_fail: std::sync::atomic::AtomicBool,
    retry_finished_states: Mutex<Vec<TrackedDownloadState>>,
    records: Arc<Mutex<Vec<scryer_domain::ImportRecord>>>,
    status_updates: ImportStatusUpdates,
    /// When set, `queue_import_request` fails with a repository error — the
    /// shape of a DB hiccup that surfaces before an attempt can be recorded.
    fail_queue: Arc<std::sync::atomic::AtomicBool>,
}

impl TestImportRepo {
    fn with_records(records: Vec<scryer_domain::ImportRecord>) -> Self {
        Self {
            canonical_ids: Default::default(),
            retry_download_id: Default::default(),
            retry_claims: Default::default(),
            retry_finish_fail: Default::default(),
            retry_finished_states: Default::default(),
            records: Arc::new(Mutex::new(records)),
            status_updates: Arc::new(Mutex::new(Vec::new())),
            fail_queue: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    fn fail_queueing(&self) {
        self.fail_queue
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// The most recent `ImportResult` recorded through a status update.
    async fn last_import_result(&self) -> Option<ImportResult> {
        self.status_updates
            .lock()
            .await
            .iter()
            .rev()
            .find_map(|(_, _, result_json)| {
                result_json
                    .as_deref()
                    .and_then(|json| serde_json::from_str::<ImportResult>(json).ok())
            })
    }

    /// `target_title_id` persisted in the most recently queued request payload.
    async fn last_queued_target_title_id(&self) -> Option<String> {
        let records = self.records.lock().await;
        let record = records.last()?;
        let payload: serde_json::Value = serde_json::from_str(&record.payload_json).ok()?;
        payload
            .get("target_title_id")
            .and_then(|value| value.as_str())
            .map(str::to_string)
    }
}

fn test_import_record(
    id: &str,
    source_identity: &ClientJobLocator,
    status: ImportStatus,
    payload_json: String,
) -> scryer_domain::ImportRecord {
    let now = Utc::now().to_rfc3339();
    scryer_domain::ImportRecord {
        id: id.to_string(),
        source_client_id: source_identity.client_id.clone(),
        source_system: source_identity.client_type.clone(),
        source_ref: source_identity.item_id.clone(),
        import_type: scryer_domain::ImportType::MovieDownload,
        status,
        payload_json,
        result_json: None,
        download_id: None,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        started_at: Some(now.clone()),
        finished_at: None,
        created_at: now.clone(),
        updated_at: now,
    }
}

#[async_trait]
impl crate::ImportRepository for TestImportRepo {
    async fn canonical_download_ids_for_imports(
        &self,
        ids: &[String],
    ) -> AppResult<HashMap<String, scryer_domain::download_identity::DownloadId>> {
        let canonical_ids = self.canonical_ids.lock().await;
        Ok(ids
            .iter()
            .filter_map(|id| Some((id.clone(), *canonical_ids.get(id)?)))
            .collect())
    }

    async fn canonical_download_id_for_import(
        &self,
        id: &str,
    ) -> AppResult<Option<scryer_domain::download_identity::DownloadId>> {
        if let Some(download_id) = self.canonical_ids.lock().await.get(id) {
            return Ok(Some(*download_id));
        }
        Ok(Some(*self.retry_download_id.get_or_init(
            scryer_domain::download_identity::DownloadId::new,
        )))
    }

    async fn claim_import_retry(
        &self,
        claim: &crate::ImportRetryClaim,
        _: chrono::DateTime<Utc>,
        payload_json: &str,
    ) -> AppResult<crate::ImportRetryClaimOutcome> {
        let mut claims = self.retry_claims.lock().await;
        if claims.contains_key(&claim.import_id) {
            return Ok(crate::ImportRetryClaimOutcome::Busy);
        }
        let mut records = self.records.lock().await;
        let record = records
            .iter_mut()
            .find(|r| r.id == claim.import_id)
            .unwrap();
        if !matches!(record.status, ImportStatus::Failed | ImportStatus::Skipped) {
            return Ok(crate::ImportRetryClaimOutcome::Busy);
        }
        record.status = ImportStatus::Processing;
        record.result_json = None;
        record.payload_json = payload_json.to_owned();
        claims.insert(claim.import_id.clone(), claim.clone());
        Ok(crate::ImportRetryClaimOutcome::Claimed)
    }

    async fn finish_import_retry(
        &self,
        claim: &crate::ImportRetryClaim,
        state: TrackedDownloadState,
        _: Option<&str>,
        _: Option<&str>,
    ) -> AppResult<crate::ImportRetryFinishOutcome> {
        if self
            .retry_finish_fail
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(AppError::Repository(
                "injected retry reconciliation failure".into(),
            ));
        }
        let mut claims = self.retry_claims.lock().await;
        if !claims
            .get(&claim.import_id)
            .is_some_and(|stored| stored.attempt_id == claim.attempt_id)
        {
            return Ok(crate::ImportRetryFinishOutcome::Superseded);
        }
        claims.remove(&claim.import_id);
        self.retry_finished_states.lock().await.push(state);
        Ok(crate::ImportRetryFinishOutcome::Finalized)
    }

    async fn get_import_retry_claim(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<crate::ImportRetryClaim>> {
        Ok(self
            .retry_claims
            .lock()
            .await
            .values()
            .find(|claim| &claim.download_id == id)
            .cloned())
    }

    async fn list_import_retry_recovery(
        &self,
        _: Option<&scryer_domain::download_identity::DownloadId>,
        _: usize,
    ) -> AppResult<Vec<crate::ImportRetryClaim>> {
        Ok(self.retry_claims.lock().await.values().cloned().collect())
    }

    async fn queue_import_request(
        &self,
        source_identity: ClientJobLocator,
        import_type: String,
        payload_json: String,
    ) -> AppResult<String> {
        if self.fail_queue.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::Repository(
                "simulated import queue failure".to_string(),
            ));
        }
        let import_id = Id::new().0;
        let import_type = scryer_domain::ImportType::parse(&import_type)
            .unwrap_or(scryer_domain::ImportType::MovieDownload);
        let mut record = test_import_record(
            &import_id,
            &source_identity,
            ImportStatus::Pending,
            payload_json,
        );
        record.import_type = import_type;
        self.records.lock().await.push(record);
        Ok(import_id)
    }

    async fn get_import_by_id(&self, id: &str) -> AppResult<Option<scryer_domain::ImportRecord>> {
        Ok(self
            .records
            .lock()
            .await
            .iter()
            .find(|record| record.id == id)
            .cloned())
    }

    async fn update_import_status(
        &self,
        import_id: &str,
        status: ImportStatus,
        result_json: Option<String>,
    ) -> AppResult<()> {
        if let Some(record) = self
            .records
            .lock()
            .await
            .iter_mut()
            .find(|record| record.id == import_id)
        {
            record.status = status;
            record.result_json = result_json.clone();
        }
        self.status_updates
            .lock()
            .await
            .push((import_id.to_string(), status, result_json));
        Ok(())
    }

    async fn update_import_transfer_progress(
        &self,
        _: &str,
        _: scryer_domain::ImportTransferPhase,
        _: i64,
        _: i64,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn recover_stale_processing_imports(&self, _: i64) -> AppResult<u64> {
        Ok(0)
    }

    async fn recover_stale_processing_imports_for_type(
        &self,
        _: scryer_domain::ImportType,
        _: i64,
    ) -> AppResult<u64> {
        Ok(0)
    }

    async fn list_pending_imports(&self) -> AppResult<Vec<scryer_domain::ImportRecord>> {
        Ok(vec![])
    }

    async fn list_pending_imports_for_type(
        &self,
        _: scryer_domain::ImportType,
    ) -> AppResult<Vec<scryer_domain::ImportRecord>> {
        Ok(vec![])
    }

    async fn list_imports_for_identities(
        &self,
        identities: &[ClientJobLocator],
    ) -> AppResult<Vec<scryer_domain::ImportRecord>> {
        Ok(self
            .records
            .lock()
            .await
            .iter()
            .rev()
            .filter(|record| {
                identities.iter().any(|identity| {
                    record.source_client_id.as_deref().unwrap_or("")
                        == identity.client_id_or_empty()
                        && record.source_system == identity.client_type
                        && record.source_ref == identity.item_id
                })
            })
            .cloned()
            .collect())
    }

    async fn list_imports(&self, _: usize) -> AppResult<Vec<scryer_domain::ImportRecord>> {
        Ok(self.records.lock().await.clone())
    }
}

#[derive(Default)]
struct TestImportArtifactRepo {
    artifacts: Arc<Mutex<Vec<ImportArtifact>>>,
}

#[async_trait]
impl ImportArtifactRepository for TestImportArtifactRepo {
    async fn insert_artifact(&self, artifact: ImportArtifact) -> AppResult<()> {
        self.artifacts.lock().await.push(artifact);
        Ok(())
    }

    async fn list_by_source_identity(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<ImportArtifact>> {
        let artifacts = self.artifacts.lock().await;
        Ok(artifacts
            .iter()
            .filter(|artifact| artifact.source_identity() == *identity)
            .cloned()
            .collect())
    }

    async fn count_by_result_for_source_identity(
        &self,
        identity: &ClientJobLocator,
        result: &str,
    ) -> AppResult<u64> {
        let artifacts = self.artifacts.lock().await;
        Ok(artifacts
            .iter()
            .filter(|artifact| artifact.source_identity() == *identity && artifact.result == result)
            .count() as u64)
    }
}

struct UnavailableImportArtifactRepo;

#[async_trait]
impl ImportArtifactRepository for UnavailableImportArtifactRepo {
    async fn insert_artifact(&self, _artifact: ImportArtifact) -> AppResult<()> {
        Ok(())
    }

    async fn list_by_source_identity(
        &self,
        _identity: &ClientJobLocator,
    ) -> AppResult<Vec<ImportArtifact>> {
        Err(AppError::Repository(
            "import artifact evidence unavailable".to_string(),
        ))
    }

    async fn count_by_result_for_source_identity(
        &self,
        _identity: &ClientJobLocator,
        _result: &str,
    ) -> AppResult<u64> {
        Err(AppError::Repository(
            "import artifact evidence unavailable".to_string(),
        ))
    }
}

#[derive(Default)]
struct TestDownloadSubmissionRepo {
    passwords: Mutex<HashMap<String, crate::DownloadPasswordCandidates>>,
    fail_password_save: std::sync::atomic::AtomicBool,
    rows: Arc<Mutex<Vec<(DownloadSubmission, DownloadSubmissionIdentity)>>>,
    tracked_states: Arc<Mutex<Vec<(ClientJobLocator, String)>>>,
    identity_tracked_states: Arc<Mutex<Vec<(String, String)>>>,
    canonical_identity_tracked_state_reasons: Arc<Mutex<Vec<(String, String)>>>,
    canonical_identity_tracked_state_details: Mutex<Vec<(String, String)>>,
}

fn test_tracked_state_key(
    identity: &DownloadSubmissionIdentity,
    source_identity: Option<&ClientJobLocator>,
) -> Option<String> {
    let download_id = identity
        .download_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    if download_id.starts_with("scryer-download:")
        || (matches!(download_id.len(), 40 | 64)
            && download_id.chars().all(|ch| ch.is_ascii_hexdigit()))
    {
        return Some(format!("download:{download_id}"));
    }

    let source_identity = source_identity?;
    let client_type = source_identity.client_type.trim();
    if client_type.is_empty() {
        return None;
    }
    Some(format!(
        "client:{}:{}:download:{}",
        source_identity
            .client_id
            .as_deref()
            .map_or_default(str::trim),
        client_type.to_ascii_lowercase(),
        download_id
    ))
}

#[async_trait]
impl DownloadSubmissionRepository for TestDownloadSubmissionRepo {
    async fn set_password_candidates(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
        candidates: &crate::DownloadPasswordCandidates,
    ) -> AppResult<()> {
        if self
            .fail_password_save
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(AppError::Repository(
                "synthetic password persistence failure".into(),
            ));
        }
        self.passwords
            .lock()
            .await
            .insert(id.to_string(), candidates.clone());
        Ok(())
    }

    async fn password_candidates(
        &self,
        id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<crate::DownloadPasswordCandidates> {
        Ok(self
            .passwords
            .lock()
            .await
            .get(&id.to_string())
            .cloned()
            .unwrap_or_default())
    }

    async fn record_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
        self.rows
            .lock()
            .await
            .push((submission, DownloadSubmissionIdentity::default()));
        Ok(())
    }

    async fn record_ambiguous_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
        self.record_submission(submission).await
    }

    async fn record_submission_with_identity(
        &self,
        submission: DownloadSubmission,
        submission_identity: DownloadSubmissionIdentity,
        _seed_goals: Option<crate::PersistedSeedGoals>,
    ) -> AppResult<crate::CanonicalDownloadIdentityDisposition> {
        self.rows
            .lock()
            .await
            .push((submission, submission_identity));
        Ok(crate::CanonicalDownloadIdentityDisposition::Requested)
    }

    async fn find_by_canonical_download_id(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
    ) -> AppResult<Option<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .find(|(submission, _)| submission.download_id == *download_id)
            .map(|(submission, _)| submission.clone()))
    }

    async fn list_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .rev()
            .filter(|(submission, _)| ClientJobLocator::from_submission(submission) == *identity)
            .map(|(submission, _)| submission.clone())
            .collect())
    }

    async fn find_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .find(|(submission, _)| ClientJobLocator::from_submission(submission) == *identity)
            .map(|(submission, _)| submission.clone()))
    }

    async fn list_by_download_id(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .rev()
            .filter(|(submission, identity)| {
                submission.download_client_id.as_deref().unwrap_or("") == client_id.unwrap_or("")
                    && submission
                        .download_client_type
                        .eq_ignore_ascii_case(client_type)
                    && identity.download_id.as_deref() == Some(download_id)
            })
            .map(|(submission, _)| submission.clone())
            .collect())
    }

    async fn get_submission_identity(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmissionIdentity>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .find(|(submission, _)| ClientJobLocator::from_submission(submission) == *identity)
            .map(|(_, submission_identity)| submission_identity.clone()))
    }

    async fn record_identity_tracked_state(
        &self,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
        tracked_state: &str,
        _reason: Option<&str>,
        _detail: Option<&str>,
    ) -> AppResult<()> {
        let Some(key) = test_tracked_state_key(identity, source_identity) else {
            return Ok(());
        };
        let mut states = self.identity_tracked_states.lock().await;
        if let Some((_, state)) = states.iter_mut().find(|(stored_key, _)| stored_key == &key) {
            *state = tracked_state.to_string();
        } else {
            states.push((key, tracked_state.to_string()));
        }
        Ok(())
    }

    async fn record_identity_tracked_state_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
        tracked_state: &str,
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<()> {
        self.record_identity_tracked_state(
            identity,
            source_identity,
            tracked_state,
            reason,
            detail,
        )
        .await?;
        if let Some(download_id) = canonical_download_id {
            let download_id = download_id.to_string();
            let key = format!("canonical:{download_id}");
            let mut states = self.identity_tracked_states.lock().await;
            states.retain(|(stored, _)| stored != &key);
            states.push((key, tracked_state.to_string()));
            drop(states);
            let mut details = self.canonical_identity_tracked_state_details.lock().await;
            details.retain(|(stored, _)| stored != &download_id);
            if let Some(detail) = detail {
                details.push((download_id.clone(), detail.to_string()));
            }
            let mut reasons = self.canonical_identity_tracked_state_reasons.lock().await;
            let Some(reason) = reason else {
                reasons.retain(|(stored, _)| stored != &download_id);
                return Ok(());
            };
            if let Some((_, stored_reason)) = reasons
                .iter_mut()
                .find(|(stored_id, _)| stored_id == &download_id)
            {
                *stored_reason = reason.to_string();
            } else {
                reasons.push((download_id, reason.to_string()));
            }
        }
        Ok(())
    }

    async fn get_identity_tracked_state(
        &self,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let Some(key) = test_tracked_state_key(identity, source_identity) else {
            return Ok(None);
        };
        Ok(self
            .identity_tracked_states
            .lock()
            .await
            .iter()
            .find(|(stored_key, _)| stored_key == &key)
            .map(|(_, state)| state.clone()))
    }

    async fn get_identity_tracked_state_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        if let Some(id) = canonical_download_id {
            let key = format!("canonical:{id}");
            if let Some((_, state)) = self
                .identity_tracked_states
                .lock()
                .await
                .iter()
                .find(|(stored, _)| stored == &key)
            {
                return Ok(Some(state.clone()));
            }
        }
        self.get_identity_tracked_state(identity, source_identity)
            .await
    }

    async fn get_identity_tracked_state_detail_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let Some(id) = canonical_download_id else {
            return Ok(None);
        };
        Ok(self
            .canonical_identity_tracked_state_details
            .lock()
            .await
            .iter()
            .find(|(stored, _)| stored == &id.to_string())
            .map(|(_, detail)| detail.clone()))
    }

    async fn get_identity_tracked_state_reason_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let Some(canonical_download_id) = canonical_download_id else {
            return Ok(None);
        };
        Ok(self
            .canonical_identity_tracked_state_reasons
            .lock()
            .await
            .iter()
            .find(|(stored_id, _)| stored_id == &canonical_download_id.to_string())
            .map(|(_, reason)| reason.clone()))
    }

    async fn list_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .filter(|(submission, _)| {
                let identity = ClientJobLocator::from_submission(submission);
                client_items.contains(&identity)
            })
            .map(|(submission, _)| submission.clone())
            .collect())
    }

    async fn list_for_client_item_ids(
        &self,
        item_ids: &[String],
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .rev()
            .filter(|(submission, _)| item_ids.contains(&submission.download_client_item_id))
            .map(|(submission, _)| submission.clone())
            .collect())
    }

    async fn list_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .filter(|(submission, _)| submission.title_id == title_id)
            .map(|(submission, _)| submission.clone())
            .collect())
    }

    async fn find_by_title_and_request_signature(
        &self,
        title_id: &str,
        request_signature: &str,
        purpose: crate::DownloadSubmissionPurpose,
        scope: &crate::SubmissionScope,
    ) -> AppResult<Option<DownloadSubmission>> {
        Ok(self
            .rows
            .lock()
            .await
            .iter()
            .find(|(submission, _)| {
                submission.title_id == title_id
                    && submission.request_signature.as_deref() == Some(request_signature)
                    && submission.purpose == purpose
                    && &submission.scope == scope
            })
            .map(|(submission, _)| submission.clone()))
    }

    async fn delete_for_title(&self, title_id: &str) -> AppResult<()> {
        self.rows
            .lock()
            .await
            .retain(|(submission, _)| submission.title_id != title_id);
        Ok(())
    }

    async fn delete_by_client_item_id(&self, identity: &ClientJobLocator) -> AppResult<()> {
        self.rows
            .lock()
            .await
            .retain(|(submission, _)| ClientJobLocator::from_submission(submission) != *identity);
        Ok(())
    }

    async fn update_tracked_state(
        &self,
        identity: &ClientJobLocator,
        tracked_state: &str,
    ) -> AppResult<()> {
        let mut states = self.tracked_states.lock().await;
        if let Some((_, state)) = states
            .iter_mut()
            .find(|(stored_identity, _)| stored_identity == identity)
        {
            *state = tracked_state.to_string();
        } else {
            states.push((identity.clone(), tracked_state.to_string()));
        }
        Ok(())
    }

    async fn get_tracked_state(&self, identity: &ClientJobLocator) -> AppResult<Option<String>> {
        Ok(self
            .tracked_states
            .lock()
            .await
            .iter()
            .find(|(stored_identity, _)| stored_identity == identity)
            .map(|(_, state)| state.clone()))
    }
}

struct TestDownloadClientConfigRepo {
    configs: Vec<DownloadClientConfig>,
}

#[async_trait]
impl DownloadClientConfigRepository for TestDownloadClientConfigRepo {
    async fn list(&self, _provider_type: Option<String>) -> AppResult<Vec<DownloadClientConfig>> {
        Ok(self.configs.clone())
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<DownloadClientConfig>> {
        Ok(self.configs.iter().find(|config| config.id == id).cloned())
    }

    async fn create(&self, _config: DownloadClientConfig) -> AppResult<DownloadClientConfig> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn update(
        &self,
        _update: crate::DownloadClientConfigUpdate,
    ) -> AppResult<DownloadClientConfig> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn delete(&self, _id: &str) -> AppResult<()> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn reorder(&self, _ordered_ids: Vec<String>) -> AppResult<()> {
        Err(AppError::Repository("not needed in test".into()))
    }
}

#[derive(Default)]
struct TestIndexerConfigRepo;

#[async_trait]
impl IndexerConfigRepository for TestIndexerConfigRepo {
    async fn list(&self, _: Option<String>) -> AppResult<Vec<scryer_domain::IndexerConfig>> {
        Ok(vec![])
    }

    async fn get_by_id(&self, _: &str) -> AppResult<Option<scryer_domain::IndexerConfig>> {
        Ok(None)
    }

    async fn create(
        &self,
        _: scryer_domain::IndexerConfig,
    ) -> AppResult<scryer_domain::IndexerConfig> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn touch_last_error(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn update(
        &self,
        _: crate::IndexerConfigUpdate,
    ) -> AppResult<scryer_domain::IndexerConfig> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn delete(&self, _: &str) -> AppResult<()> {
        Ok(())
    }
}

#[derive(Default)]
struct TestQualityProfileRepo;

#[async_trait]
impl QualityProfileRepository for TestQualityProfileRepo {
    async fn list_quality_profiles(
        &self,
        _: &str,
        _: Option<String>,
    ) -> AppResult<Vec<QualityProfile>> {
        Ok(vec![])
    }

    async fn replace_quality_profiles(
        &self,
        _: &str,
        _: Option<String>,
        _: Vec<QualityProfile>,
    ) -> AppResult<()> {
        Ok(())
    }
}

#[derive(Default)]
struct TestDomainEventRepo {
    events: Arc<Mutex<Vec<DomainEvent>>>,
    subscriber_offsets: Arc<Mutex<std::collections::HashMap<String, i64>>>,
}

#[derive(Default)]
struct TestDownloadClient {
    completed_downloads: Arc<Mutex<Vec<CompletedDownload>>>,
    completed_download_calls: Arc<AtomicUsize>,
    recent_completed_download_calls: Arc<AtomicUsize>,
    scoped_recent_completed_calls: Arc<Mutex<ScopedRecentCompletedCalls>>,
    posted_file_names: Vec<scryer_domain::PostedFileName>,
    posted_file_names_calls: Arc<AtomicUsize>,
    content_calls: Arc<AtomicUsize>,
    /// What the client answers about a download's files; the row's own when
    /// unset.
    content: Option<scryer_domain::DownloadContent>,
}

#[async_trait]
impl DownloadClient for TestDownloadClient {
    async fn completed_download_content(
        &self,
        completed: &CompletedDownload,
        _folders: &crate::ClientOutputFolders,
    ) -> AppResult<scryer_domain::DownloadContent> {
        self.content_calls.fetch_add(1, Ordering::SeqCst);
        Ok(self
            .content
            .clone()
            .unwrap_or_else(|| completed.content.clone()))
    }

    async fn submit_download(&self, _: &DownloadClientAddRequest) -> AppResult<DownloadGrabResult> {
        Err(AppError::Repository("not needed in test".into()))
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        self.completed_download_calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.completed_downloads.lock().await.clone())
    }

    async fn list_recent_completed_downloads(
        &self,
        limit: usize,
    ) -> AppResult<Vec<CompletedDownload>> {
        self.recent_completed_download_calls
            .fetch_add(1, Ordering::SeqCst);
        Ok(self
            .completed_downloads
            .lock()
            .await
            .iter()
            .take(limit)
            .cloned()
            .collect())
    }

    async fn list_recent_completed_downloads_for_client_scope(
        &self,
        limit: usize,
        client_ids: &[String],
        client_types: &[String],
        excluded_client_types: &[&str],
    ) -> AppResult<Vec<CompletedDownload>> {
        self.scoped_recent_completed_calls
            .lock()
            .await
            .push((client_ids.to_vec(), client_types.to_vec()));
        let mut items = self.list_recent_completed_downloads(limit).await?;
        items.retain(|item| {
            let item_type = item.client_type.trim();
            if excluded_client_types
                .iter()
                .any(|client_type| item_type.eq_ignore_ascii_case(client_type.trim()))
            {
                return false;
            }

            let has_scope = !client_ids.is_empty() || !client_types.is_empty();
            if !has_scope {
                return true;
            }

            let item_client_id = item.client_id.trim();
            let id_matches = !item_client_id.is_empty()
                && client_ids
                    .iter()
                    .any(|client_id| item_client_id == client_id.trim());
            let type_matches = !item_type.is_empty()
                && client_types
                    .iter()
                    .any(|client_type| item_type.eq_ignore_ascii_case(client_type.trim()));

            if !client_ids.is_empty() {
                id_matches && (client_types.is_empty() || type_matches)
            } else {
                type_matches
            }
        });
        Ok(items)
    }

    async fn posted_file_names_for_source(
        &self,
        _client_id: &str,
        _client_type: &str,
        _download_client_item_id: &str,
    ) -> AppResult<Vec<scryer_domain::PostedFileName>> {
        self.posted_file_names_calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.posted_file_names.clone())
    }
}

#[async_trait]
impl DomainEventRepository for TestDomainEventRepo {
    async fn append(&self, event: NewDomainEvent) -> AppResult<DomainEvent> {
        let mut events = self.events.lock().await;
        let sequence = events
            .last()
            .map(|existing| existing.sequence + 1)
            .unwrap_or(1);
        let stored = DomainEvent {
            sequence,
            event_id: event.event_id,
            occurred_at: event.occurred_at,
            actor_kind: event.actor_kind,
            actor_user_id: event.actor_user_id,
            actor_display_name: event.actor_display_name,
            title_id: event.title_id,
            facet: event.facet,
            correlation_id: event.correlation_id,
            causation_id: event.causation_id,
            schema_version: event.schema_version,
            stream: event.stream,
            payload: event.payload,
        };
        events.push(stored.clone());
        Ok(stored)
    }

    async fn append_many(&self, events: Vec<NewDomainEvent>) -> AppResult<Vec<DomainEvent>> {
        let mut stored = Vec::with_capacity(events.len());
        for event in events {
            stored.push(self.append(event).await?);
        }
        Ok(stored)
    }

    async fn list(&self, filter: &DomainEventFilter) -> AppResult<Vec<DomainEvent>> {
        let events = self.events.lock().await;
        let limit = if filter.limit == 0 {
            usize::MAX
        } else {
            filter.limit
        };
        let iter: Box<dyn Iterator<Item = &DomainEvent>> =
            if filter.after_sequence.is_some() && filter.before_sequence.is_none() {
                Box::new(events.iter())
            } else {
                Box::new(events.iter().rev())
            };
        Ok(iter
            .filter(|event| {
                filter
                    .after_sequence
                    .is_none_or(|after| event.sequence > after)
                    && filter
                        .before_sequence
                        .is_none_or(|before| event.sequence < before)
                    && filter
                        .title_id
                        .as_ref()
                        .is_none_or(|title_id| event.title_id.as_deref() == Some(title_id.as_str()))
                    && filter
                        .facet
                        .as_ref()
                        .is_none_or(|facet| event.facet.as_ref() == Some(facet))
                    && filter.event_types.as_ref().is_none_or(|event_types| {
                        event_types
                            .iter()
                            .any(|event_type| &event.payload.event_type() == event_type)
                    })
            })
            .take(limit)
            .cloned()
            .collect())
    }

    async fn count_dashboard_activity_events(
        &self,
        _: &[String],
        _: chrono::DateTime<chrono::Utc>,
        _: chrono::DateTime<chrono::Utc>,
        _: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<crate::DashboardActivityStats> {
        Ok(crate::DashboardActivityStats::default())
    }

    async fn list_title_history_page_events(
        &self,
        event_types: Option<&[TitleHistoryEventType]>,
        title_scope: Option<crate::TitleHistoryTitleScope<'_>>,
        _include_titleless: bool,
        download_id: Option<&str>,
        _conditions: &crate::TitleHistoryConditions,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        let page_size = if limit == 0 { usize::MAX } else { limit };
        let title_ids = title_scope.map(|scope| match scope {
            crate::TitleHistoryTitleScope::Titles(title_ids) => title_ids,
            crate::TitleHistoryTitleScope::Libraries(_) => {
                unimplemented!("these tests never read history by library")
            }
            crate::TitleHistoryTitleScope::Matching(_) => {
                unimplemented!("these tests never read history by catalog filter")
            }
        });
        let events = self.events.lock().await;
        Ok(events
            .iter()
            .rev()
            .filter(|event| {
                crate::event_views::title_history_record_from_domain_event(event).is_some_and(
                    |record| {
                        event_types.is_none_or(|values| values.contains(&record.event_type))
                            && title_ids.is_none_or(|values| {
                                record
                                    .title_id
                                    .as_ref()
                                    .is_some_and(|title_id| values.contains(title_id))
                            })
                            && download_id
                                .is_none_or(|value| record.download_id.as_deref() == Some(value))
                    },
                )
            })
            .skip(offset)
            .take(page_size)
            .cloned()
            .collect())
    }

    async fn list_after_sequence(
        &self,
        after_sequence: i64,
        limit: usize,
    ) -> AppResult<Vec<DomainEvent>> {
        let events = self.events.lock().await;
        Ok(events
            .iter()
            .filter(|event| event.sequence > after_sequence)
            .take(limit)
            .cloned()
            .collect())
    }

    async fn delete_for_title_ids(&self, _title_ids: &[String]) -> AppResult<u32> {
        Ok(0)
    }

    async fn get_subscriber_offset(&self, subscriber: &str) -> AppResult<i64> {
        let offsets = self.subscriber_offsets.lock().await;
        Ok(*offsets.get(subscriber).unwrap_or(&0))
    }

    async fn set_subscriber_offset(&self, subscriber: &str, sequence: i64) -> AppResult<()> {
        let mut offsets = self.subscriber_offsets.lock().await;
        offsets.insert(subscriber.to_string(), sequence);
        Ok(())
    }
}

fn build_app(
    titles: Vec<Title>,
    collections: Vec<Collection>,
    episodes: Vec<Episode>,
    artifacts: Vec<ImportArtifact>,
) -> AppUseCase {
    build_app_with_download_client(
        titles,
        collections,
        episodes,
        artifacts,
        Arc::new(NullDownloadClient),
    )
}

fn build_app_with_download_client(
    titles: Vec<Title>,
    collections: Vec<Collection>,
    episodes: Vec<Episode>,
    artifacts: Vec<ImportArtifact>,
    download_client: Arc<dyn DownloadClient>,
) -> AppUseCase {
    build_app_with_download_client_and_configs(
        titles,
        collections,
        episodes,
        artifacts,
        download_client,
        Arc::new(NullDownloadClientConfigRepository),
    )
}

fn build_app_with_download_client_and_configs(
    titles: Vec<Title>,
    collections: Vec<Collection>,
    episodes: Vec<Episode>,
    artifacts: Vec<ImportArtifact>,
    download_client: Arc<dyn DownloadClient>,
    download_client_configs: Arc<dyn DownloadClientConfigRepository>,
) -> AppUseCase {
    build_app_with_download_client_configs_and_submissions(
        titles,
        collections,
        episodes,
        artifacts,
        download_client,
        download_client_configs,
        Arc::new(crate::null_repositories::NullDownloadSubmissionRepository),
    )
}

fn build_app_with_download_client_configs_and_submissions(
    titles: Vec<Title>,
    collections: Vec<Collection>,
    episodes: Vec<Episode>,
    artifacts: Vec<ImportArtifact>,
    download_client: Arc<dyn DownloadClient>,
    download_client_configs: Arc<dyn DownloadClientConfigRepository>,
    download_submissions: Arc<dyn DownloadSubmissionRepository>,
) -> AppUseCase {
    build_app_with_download_client_configs_submissions_and_settings(
        titles,
        collections,
        episodes,
        artifacts,
        TestAppRepositories {
            download_client,
            download_client_configs,
            download_submissions,
            settings: Arc::new(crate::null_repositories::NullSettingsRepository),
        },
    )
}

struct TestAppRepositories {
    download_client: Arc<dyn DownloadClient>,
    download_client_configs: Arc<dyn DownloadClientConfigRepository>,
    download_submissions: Arc<dyn DownloadSubmissionRepository>,
    settings: Arc<dyn SettingsRepository>,
}

fn build_app_with_download_client_configs_submissions_and_settings(
    titles: Vec<Title>,
    collections: Vec<Collection>,
    episodes: Vec<Episode>,
    artifacts: Vec<ImportArtifact>,
    repositories: TestAppRepositories,
) -> AppUseCase {
    build_app_with_import_artifact_repository_and_repositories(
        titles,
        collections,
        episodes,
        Arc::new(TestImportArtifactRepo {
            artifacts: Arc::new(Mutex::new(artifacts)),
        }),
        repositories,
    )
}

fn build_app_with_import_artifact_repository(
    titles: Vec<Title>,
    collections: Vec<Collection>,
    episodes: Vec<Episode>,
    import_artifacts: Arc<dyn ImportArtifactRepository>,
) -> AppUseCase {
    build_app_with_import_artifact_repository_and_repositories(
        titles,
        collections,
        episodes,
        import_artifacts,
        TestAppRepositories {
            download_client: Arc::new(NullDownloadClient),
            download_client_configs: Arc::new(NullDownloadClientConfigRepository),
            download_submissions: Arc::new(
                crate::null_repositories::NullDownloadSubmissionRepository,
            ),
            settings: Arc::new(crate::null_repositories::NullSettingsRepository),
        },
    )
}

fn build_app_with_import_artifact_repository_and_repositories(
    titles: Vec<Title>,
    collections: Vec<Collection>,
    episodes: Vec<Episode>,
    import_artifacts: Arc<dyn ImportArtifactRepository>,
    repositories: TestAppRepositories,
) -> AppUseCase {
    let services = AppServices::builder(
        Arc::new(TestTitleRepo {
            titles: Arc::new(Mutex::new(titles)),
            fail_matching: false,
        }),
        Arc::new(TestShowRepo {
            collections: Arc::new(Mutex::new(collections)),
            episodes: Arc::new(Mutex::new(episodes)),
            series_movie_links: Arc::new(Mutex::new(Vec::new())),
        }),
        Arc::new(NullUserRepository),
        Arc::new(TestIndexerConfigRepo),
        Arc::new(NullIndexerClient),
        repositories.download_client,
        repositories.download_client_configs,
        Arc::new(NullReleaseAttemptRepository),
        repositories.settings,
        Arc::new(TestQualityProfileRepo),
        String::new(),
    )
    .with_domain_events(Arc::new(TestDomainEventRepo::default()))
    .with_import_artifacts(import_artifacts)
    .with_download_submissions(repositories.download_submissions)
    .build_partial_for_tests();

    AppUseCase::new(
        services,
        JwtAuthConfig {
            issuer: "test".to_string(),
            jwt_signing_salt: "test-salt".to_string(),
            session_signing_salt: "test-session-salt".to_string(),
        },
        Arc::new(test_facet_registry()),
    )
}

/// A facet registry populated the way production populates it.
fn test_facet_registry() -> FacetRegistry {
    let mut registry = FacetRegistry::new();
    registry.register(Arc::new(crate::MovieFacetHandler));
    registry.register(Arc::new(crate::SeriesFacetHandler::new(MediaFacet::Series)));
    registry.register(Arc::new(crate::SeriesFacetHandler::new(MediaFacet::Anime)));
    registry
}

fn build_title(id: &str, name: &str, facet: MediaFacet) -> Title {
    Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: id.to_string(),
        name: name.to_string(),
        library_id: scryer_domain::default_library_id_for_facet(&facet),
        root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
        facet,
        monitored: true,
        tags: vec![],
        canonical_tags: vec![],
        external_ids: vec![],
        created_by: None,
        created_at: Utc::now(),
        year: None,
        overview: None,
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: None,
        catalog_sort_key: String::new(),
        slug: None,
        imdb_id: None,
        runtime_minutes: None,
        popularity: None,
        content_status: None,
        language: None,
        first_aired: None,
        network: None,
        studio: None,
        country: None,
        aliases: vec![],
        tagged_aliases: vec![],
        metadata_language: None,
        metadata_fetched_at: None,
        min_availability: None,
        digital_release_date: None,
        movie_release_dates: None,
        folder_path: None,
    }
}

fn build_collection(id: &str, title_id: &str, season: &str) -> Collection {
    Collection {
        id: id.to_string(),
        title_id: title_id.to_string(),
        collection_type: CollectionType::Season,
        collection_index: season.to_string(),
        label: Some(format!("Season {season}")),
        ordered_path: None,
        narrative_order: None,
        first_episode_number: None,
        last_episode_number: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

fn build_episode(
    id: &str,
    title_id: &str,
    collection_id: &str,
    season_number: &str,
    episode_number: &str,
    absolute_number: Option<&str>,
) -> Episode {
    build_episode_with_details(
        id,
        title_id,
        collection_id,
        EpisodeType::Standard,
        season_number,
        episode_number,
        None,
        absolute_number,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "test fixture helper mirrors the episode fields under test"
)]
fn build_episode_with_details(
    id: &str,
    title_id: &str,
    collection_id: &str,
    episode_type: EpisodeType,
    season_number: &str,
    episode_number: &str,
    air_date: Option<&str>,
    absolute_number: Option<&str>,
) -> Episode {
    Episode {
        layout: None,
        id: id.to_string(),
        title_id: title_id.to_string(),
        collection_id: Some(collection_id.to_string()),
        episode_type,
        episode_number: Some(episode_number.to_string()),
        season_number: Some(season_number.to_string()),
        episode_label: None,
        title: None,
        air_date: air_date.map(str::to_string),
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: absolute_number.map(str::to_string),
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

fn build_artifact(
    source_ref: &str,
    episode_id: &str,
    normalized_file_name: &str,
) -> ImportArtifact {
    build_artifact_with_result(
        source_ref,
        Some(episode_id),
        normalized_file_name,
        "imported",
    )
}

fn build_artifact_with_result(
    source_ref: &str,
    episode_id: Option<&str>,
    normalized_file_name: &str,
    result: &str,
) -> ImportArtifact {
    ImportArtifact {
        id: Id::new().0,
        source_client_id: Some("client-1".to_string()),
        source_system: "nzbget".to_string(),
        source_ref: source_ref.to_string(),
        import_id: None,
        relative_path: None,
        workspace_relative_path: None,
        normalized_file_name: normalized_file_name.to_string(),
        media_kind: "episode".to_string(),
        title_id: Some("title-1".to_string()),
        episode_id: episode_id.map(str::to_string),
        season_number: Some(1),
        episode_number: None,
        result: result.to_string(),
        reason_code: None,
        imported_media_file_id: None,
        created_at: Utc::now(),
    }
}

fn build_tracked_download(title_id: &str, facet: &str, release_title: &str) -> TrackedDownload {
    TrackedDownload {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: format!("nzbget:{release_title}"),
        client_id: "client-1".to_string(),
        client_type: "nzbget".to_string(),
        client_item: DownloadQueueItem {
            post_processing_stage: None,
            supports_pause: true,
            supports_resume: true,
            client_job_protocol: None,
            id: Id::new().0,
            title_id: Some(title_id.to_string()),
            episode_id: None,
            title_name: release_title.to_string(),
            facet: Some(facet.to_string()),
            category: None,
            client_id: "client-1".to_string(),
            client_name: "NZBGet".to_string(),
            client_type: "nzbget".to_string(),
            state: DownloadQueueState::Completed,
            progress_percent: 100,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            size_bytes: None,
            downloaded_bytes: None,
            remaining_seconds: None,
            queued_at: None,
            last_updated_at: None,
            attention_required: false,
            attention_reason_code: None,
            attention_reason: None,
            download_client_item_id: "dl-1".to_string(),
            download_id: None,
            import_status: None,
            import_type: None,
            import_error_code: None,
            import_error_message: None,
            imported_at: None,
            delete_status: None,
            delete_error_message: None,
            source_provider: None,
            is_scryer_origin: true,
            tracked_state: None,
            tracked_status: None,
            tracked_status_messages: vec![],
            tracked_match_type: None,
            tracked_import_retry_at: None,
            seeding: None,
            attention_declared_extent: None,
            attention_source_fault: None,
        },
        completed_source: None,
        state: TrackedDownloadState::Downloading,
        status: TrackedDownloadStatus::Ok,
        status_messages: vec![],
        title_id: Some(title_id.to_string()),
        facet: crate::RecordedFacet::from_stored(Some(facet.to_string())),
        source_title: Some(release_title.to_string()),
        indexer: None,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        added_at: None,
        notified_manual_interaction: false,
        match_type: TitleMatchType::Submission,
        is_trackable: true,
        import_attempted: false,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        stalled_import_passes: 0,
        import_hold: None,
        skip_reacquire_on_failure: false,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate: false,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    }
}

fn build_completed_download(
    name: &str,
    dest_dir: &str,
    category: Option<&str>,
) -> CompletedDownload {
    CompletedDownload {
        output_share: None,
        dest_dir_origin: scryer_domain::DestDirOrigin::Client,
        content: scryer_domain::DownloadContent::Own,
        client_job_protocol: None,
        subtitle_paths: Vec::new(),
        client_type: "nzbget".to_string(),
        client_id: "client-1".to_string(),
        download_client_item_id: "dl-1".to_string(),
        download_id: None,
        name: name.to_string(),
        release_name: None,
        dest_dir: dest_dir.to_string(),
        category: category.map(str::to_string),
        size_bytes: None,
        completed_at: None,
        parameters: vec![],
        posted_file_names: Vec::new(),
    }
}

fn test_download_client_with_completed(completed: CompletedDownload) -> Arc<TestDownloadClient> {
    Arc::new(TestDownloadClient {
        completed_downloads: Arc::new(Mutex::new(vec![completed])),
        completed_download_calls: Arc::new(AtomicUsize::new(0)),
        recent_completed_download_calls: Arc::new(AtomicUsize::new(0)),
        scoped_recent_completed_calls: Arc::new(Mutex::new(Vec::new())),
        ..TestDownloadClient::default()
    })
}
