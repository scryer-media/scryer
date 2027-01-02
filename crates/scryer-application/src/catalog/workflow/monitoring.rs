const EXTERNAL_IMPORT_MONITOR_SNAPSHOT_APPLY_CHUNK_BATCH_SIZE: i32 = 4;

#[derive(Debug, Default)]
pub(crate) struct MonitorSnapshotApplyReport {
    pub(crate) claimed: bool,
    pub(crate) failed_entries: usize,
    /// Chunks not enumerated; entry counts are unknowable when reading fails.
    pub(crate) unprocessed_chunks: u64,
    pub(crate) cleanup_failed: bool,
}

impl MonitorSnapshotApplyReport {
    pub(crate) fn has_failures(&self) -> bool {
        self.failed_entries > 0 || self.unprocessed_chunks > 0 || self.cleanup_failed
    }
}
/// Per-title `TitleUpdated` activity events one monitor apply may emit. Beyond
/// this the apply is a bulk operation, not a feed of individual edits: the
/// activity feed and the web title-list reactive refresh both react per title,
/// so an unbounded emit floods the feed and fans out one refetch per title.
const MONITOR_APPLY_TITLE_ACTIVITY_LIMIT: usize = 200;
fn parse_external_import_monitor_snapshot_line<T: serde::de::DeserializeOwned>(
    line: &str,
) -> AppResult<T> {
    scryer_codec::json::from_str(line).map_err(|err| {
        AppError::validation_refused(crate::CatalogReason::SnapshotJsonColumnInvalid, format!(
            "invalid snapshot JSON ({:?}, column {})",
            err.kind(),
            err.column().unwrap_or(0)
        ))
    })
}
#[cfg(test)]
impl AppUseCase {
    pub(crate) async fn apply_pending_external_import_monitor_snapshot_for_facet(
        &self,
        facet: &MediaFacet,
    ) -> AppResult<bool> {
        let library_id = scryer_domain::default_library_id_for_facet(facet);
        self.apply_pending_external_import_monitor_snapshot_for_library(facet, &library_id)
            .await
            .map(|report| report.claimed)
    }
}
impl AppUseCase {
    /// Low-level title monitoring persistence and side effects. This helper
    /// intentionally does not emit domain events; canonical apply helpers do.
    async fn persist_title_monitoring(&self, title_id: &str, monitored: bool) -> AppResult<Title> {
        let title = self
            .services
            .catalog
            .titles
            .update_monitored(title_id, monitored)
            .await?;
        self.runtime.acquisition.target_cache.mark_title(title_id);
        // The monitored flag decides whether the matcher indexes this title at
        // all, so the cached matcher is stale the instant it flips.
        self.invalidate_monitored_title_matcher().await;

        self.reconcile_series_movie_link_monitoring_for_title(&title)
            .await?;

        if title.monitored {
            self.sync_title_for_immediate_acquisition(&title).await;
        } else if let Err(err) = self
            .services
            .workflow
            .acquisition_scope_states
            .delete_acquisition_scope_states_for_title(&title.id)
            .await
        {
            warn!(
                title_id = title.id.as_str(),
                error = %err,
                "failed to delete wanted items after disabling monitoring"
            );
        }

        Ok(title)
    }
}
/// External ids used to match a stored series-movie selection against a link.
fn monitor_selection_external_ids_from_movie_entity(
    movie: &scryer_domain::MovieEntity,
) -> Vec<ExternalId> {
    [
        ("tvdb", movie.tvdb_id.as_deref()),
        ("tmdb", movie.tmdb_id.as_deref()),
        ("imdb", movie.imdb_id.as_deref()),
        ("anidb", movie.anidb_id.as_deref()),
        ("mal", movie.mal_id.as_deref()),
    ]
    .into_iter()
    .filter_map(|(source, value)| {
        let value = value?.trim();
        (!value.is_empty()).then(|| ExternalId::new(source.to_string(), value.to_string()))
    })
    .collect()
}

/// External ids used to match a stored series-movie selection against the
/// metadata form of the same movie.
fn monitor_selection_external_ids_from_anime_movie(movie: &AnimeMovie) -> Vec<ExternalId> {
    [
        ("tvdb", movie.movie_tvdb_id.map(|id| id.to_string())),
        ("tmdb", movie.movie_tmdb_id.map(|id| id.to_string())),
        ("imdb", movie.movie_imdb_id.clone()),
        ("anidb", movie.movie_anidb_id.map(|id| id.to_string())),
        ("mal", movie.movie_mal_id.map(|id| id.to_string())),
    ]
    .into_iter()
    .filter_map(|(source, value)| {
        let value = value?.trim().to_string();
        (!value.is_empty()).then(|| ExternalId::new(source.to_string(), value))
    })
    .collect()
}

fn title_policy_monitors_series_movie(
    title: &Title,
    continuity_status: &str,
    metadata_active: bool,
    monitor_selection: Option<&MonitorSelection>,
    movie_external_ids: &[ExternalId],
) -> bool {
    if !crate::facet_definition(&title.facet).has_filler_policies || !title.monitored || !metadata_active {
        return false;
    }
    if !continuity_status.eq_ignore_ascii_case("canon") {
        return false;
    }
    // Advanced monitoring monitors exactly the movies the user picked; a
    // movie that only shows up in a later metadata refresh is not in the
    // stored selection and therefore stays unmonitored.
    let selected = monitor_selection
        .is_some_and(|selection| selection.monitors_series_movie(movie_external_ids));
    title.options.monitors_series_movie(selected)
}

impl AppUseCase {
    async fn reconcile_series_movie_link_monitoring_for_title(
        &self,
        title: &Title,
    ) -> AppResult<()> {
        if !crate::facet_definition(&title.facet).has_filler_policies {
            return Ok(());
        }

        let monitor_selection = self.load_advanced_monitor_selection(title).await?;

        for mut link in self
            .services
            .catalog
            .shows
            .list_series_movie_links_for_title(&title.id)
            .await?
        {
            if link.monitoring_override.is_some() {
                continue;
            }
            let monitored = title_policy_monitors_series_movie(
                title,
                link.continuity_status.as_deref().unwrap_or_default(),
                link.metadata_active,
                monitor_selection.as_ref(),
                &monitor_selection_external_ids_from_movie_entity(&link.movie),
            );
            if link.monitored == monitored {
                continue;
            }

            link.monitored = monitored;
            let link = self
                .services
                .catalog
                .shows
                .upsert_series_movie_link(link)
                .await?;
            self.runtime.acquisition.target_cache.mark_title(&title.id);
            if !link.monitored
                && let Err(err) = self
                    .services
                    .workflow
                    .acquisition_scope_states
                    .delete_acquisition_scope_states_for_series_movie_link(&link.id)
                    .await
            {
                warn!(
                    series_movie_link_id = link.id.as_str(),
                    error = %err,
                    "failed to delete wanted items after policy disabled series movie monitoring"
                );
            }
        }
        Ok(())
    }
}
impl AppUseCase {
    /// Canonical owner for direct title monitoring changes.
    async fn apply_title_monitoring_change(
        &self,
        actor: impl Into<DomainEventActor>,
        title_id: &str,
        monitored: bool,
    ) -> AppResult<Title> {
        let current_title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", title_id)))?;
        if current_title.monitored == monitored {
            return Ok(current_title);
        }

        let title = self.persist_title_monitoring(title_id, monitored).await?;
        self.emit_title_updated_activity(actor, &title).await;
        Ok(title)
    }
}
impl AppUseCase {
    /// Low-level collection monitoring persistence. This helper intentionally
    /// does not emit domain events; canonical apply helpers do.
    async fn persist_collection_monitoring(
        &self,
        collection_id: &str,
        monitored: bool,
        propagate_to_episodes: bool,
        skips: scryer_domain::EpisodeSkipPolicy,
    ) -> AppResult<Collection> {
        let collection = self
            .services
            .catalog
            .shows
            .update_collection(
                collection_id,
                CollectionUpdate {
                    monitored: Some(monitored),
                    ..Default::default()
                },
            )
            .await?;
        self.runtime
            .acquisition
            .target_cache
            .mark_title(&collection.title_id);

        if propagate_to_episodes {
            self.services
                .catalog
                .shows
                .set_collection_episodes_monitored(collection_id, monitored, skips)
                .await?;
        }

        if !monitored
            && let Err(err) = self
                .services
                .workflow
                .acquisition_scope_states
                .delete_acquisition_scope_states_for_collection(collection_id)
                .await
        {
            warn!(
                collection_id,
                error = %err,
                "failed to delete wanted items after disabling collection monitoring"
            );
        }

        Ok(collection)
    }
}
impl AppUseCase {
    /// Low-level episode monitoring persistence. This helper intentionally
    /// does not emit domain events; canonical apply helpers do.
    async fn persist_episode_monitoring(
        &self,
        episode_id: &str,
        monitored: bool,
    ) -> AppResult<Episode> {
        let episode = self
            .services
            .catalog
            .shows
            .update_episode(
                episode_id,
                EpisodeUpdate {
                    monitored: Some(monitored),
                    ..Default::default()
                },
            )
            .await?;
        self.after_episode_monitoring_persisted(&episode, monitored)
            .await;
        Ok(episode)
    }

    /// The follow-ups of a stored episode monitoring change. Split out so a
    /// caller that stores the change as part of a batch still runs them once
    /// per episode.
    async fn after_episode_monitoring_persisted(&self, episode: &Episode, monitored: bool) {
        let episode_id = episode.id.as_str();
        self.runtime
            .acquisition
            .target_cache
            .mark_title(&episode.title_id);

        if !monitored
            && let Err(err) = self
                .services
                .workflow
                .acquisition_scope_states
                .delete_acquisition_scope_states_for_episode(episode_id)
                .await
        {
            warn!(
                episode_id,
                error = %err,
                "failed to delete wanted items after disabling episode monitoring"
            );
        }
    }

    /// [`Self::after_episode_monitoring_persisted`] for a batch stored in one
    /// write: each title is marked once and the wanted rows of every
    /// unmonitored episode go in one delete.
    async fn after_episodes_monitoring_persisted(&self, episodes: &[&Episode], monitored: bool) {
        let mut marked = HashSet::new();
        for episode in episodes {
            if marked.insert(episode.title_id.as_str()) {
                self.runtime
                    .acquisition
                    .target_cache
                    .mark_title(&episode.title_id);
            }
        }
        if monitored || episodes.is_empty() {
            return;
        }
        let episode_ids = episodes
            .iter()
            .map(|episode| episode.id.clone())
            .collect::<Vec<_>>();
        if let Err(err) = self
            .services
            .workflow
            .acquisition_scope_states
            .delete_acquisition_scope_states_for_episodes(&episode_ids)
            .await
        {
            warn!(
                episode_count = episode_ids.len(),
                error = %err,
                "failed to delete wanted items after disabling episode monitoring"
            );
        }
    }
}
impl AppUseCase {
    /// Applies one entry's title change and derived-state follow-ups.
    async fn apply_monitor_snapshot_title(
        &self,
        title: &mut Title,
        monitored: bool,
        persisted_change: &mut bool,
    ) -> AppResult<()> {
        let changed = title.monitored != monitored;
        if changed {
            self.services
                .catalog
                .titles
                .set_titles_monitored(std::slice::from_ref(&title.id), monitored)
                .await?;
            title.monitored = monitored;
            *persisted_change = true;
            self.invalidate_monitored_title_matcher().await;
        }
        if changed {
            self.reconcile_series_movie_link_monitoring_for_title(title)
                .await?;
            if !monitored {
                self.services
                    .workflow
                    .acquisition_scope_states
                    .delete_acquisition_scope_states_for_title(&title.id)
                    .await?;
            }
        }
        Ok(())
    }
}
/// Titles one creation batch adds before their metadata is asked for. Equal to
/// the hydration batch, so a full batch is one gateway request.
const MONITOR_APPLY_CREATE_BATCH_SIZE: usize = HYDRATION_BULK_BATCH_SIZE;

/// One snapshot line. Movies and series are told apart by the library's facet.
enum MonitorSnapshotEntry {
    Movie(ExternalImportMonitorMovieEntry),
    Series(ExternalImportMonitorSeriesEntry),
}

impl MonitorSnapshotEntry {
    fn parse(entity: crate::MetadataEntity, line: &str) -> AppResult<Self> {
        match entity {
            crate::MetadataEntity::Movie => {
                parse_external_import_monitor_snapshot_line(line).map(Self::Movie)
            }
            crate::MetadataEntity::Series => {
                parse_external_import_monitor_snapshot_line(line).map(Self::Series)
            }
        }
    }

    fn monitored(&self) -> bool {
        match self {
            Self::Movie(entry) => entry.monitored,
            Self::Series(entry) => entry.monitored,
        }
    }

    /// The TMDB id of a movie, the TVDB id of a series.
    fn primary_id(&self) -> Option<&str> {
        match self {
            Self::Movie(entry) => entry.tmdb_id.as_deref(),
            Self::Series(entry) => entry.tvdb_id.as_deref(),
        }
    }

    fn imdb_id(&self) -> Option<&str> {
        match self {
            Self::Movie(entry) => entry.imdb_id.as_deref(),
            Self::Series(_) => None,
        }
    }

    /// The title's folder in Arr, already on the library's own root.
    fn folder(&self) -> Option<&str> {
        match self {
            Self::Movie(entry) => entry.path.as_deref(),
            Self::Series(entry) => entry.path.as_deref(),
        }
        .map(str::trim)
        .filter(|path| !path.is_empty())
    }

    fn arr_title(&self) -> Option<&str> {
        match self {
            Self::Movie(entry) => entry.title.as_deref(),
            Self::Series(entry) => entry.title.as_deref(),
        }
        .map(str::trim)
        .filter(|title| !title.is_empty())
    }

    /// The ids that can name the entry's title, the deciding one first.
    fn match_ids(&self) -> impl Iterator<Item = (ExternalIdProvider, &str)> {
        let primary = match self {
            Self::Movie(_) => ExternalIdProvider::Tmdb,
            Self::Series(_) => ExternalIdProvider::Tvdb,
        };
        let primary = self.primary_id().map(|id| (primary, id));
        let imdb = self.imdb_id().map(|id| (ExternalIdProvider::Imdb, id));
        primary.into_iter().chain(imdb)
    }

    /// The ids a title can be created with. Empty when the entry carries none a
    /// catalogue could answer, so such an entry never becomes a title.
    fn creation_ids(&self) -> Vec<ExternalIdHint> {
        let numbered = |value: Option<&str>| {
            value
                .and_then(|value| value.trim().parse::<i64>().ok())
                .filter(|value| *value > 0)
                .map(|value| value.to_string())
        };
        let mut ids = Vec::new();
        match self {
            Self::Movie(entry) => {
                if let Some(value) = numbered(entry.tmdb_id.as_deref()) {
                    ids.push(ExternalIdHint {
                        provider: ExternalIdProvider::Tmdb,
                        value,
                    });
                }
                if let Some(id) = entry.imdb_id.as_deref().map(str::trim)
                    && numbered(id.strip_prefix("tt")).is_some()
                {
                    ids.push(ExternalIdHint {
                        provider: ExternalIdProvider::Imdb,
                        value: id.to_string(),
                    });
                }
            }
            Self::Series(entry) => {
                if let Some(value) = numbered(entry.tvdb_id.as_deref()) {
                    ids.push(ExternalIdHint {
                        provider: ExternalIdProvider::Tvdb,
                        value,
                    });
                }
            }
        }
        ids
    }

    /// The name a created title carries until its metadata arrives.
    fn creation_name(&self, ids: &[ExternalIdHint]) -> String {
        self.arr_title()
            .or_else(|| {
                self.folder()?
                    .rsplit(['/', '\\'])
                    .map(str::trim)
                    .find(|component| !component.is_empty())
            })
            .map(str::to_string)
            .or_else(|| {
                ids.first()
                    .map(|id| format!("{} {}", id.provider.as_str(), id.value))
            })
            .unwrap_or_default()
    }
}

/// Where an entry sits in the snapshot, for the log line of a failure.
#[derive(Clone, Copy)]
struct MonitorSnapshotPosition {
    chunk: i32,
    line: usize,
}

struct MonitorSnapshotLine {
    position: MonitorSnapshotPosition,
    entry: MonitorSnapshotEntry,
}

/// The step of an entry that failed.
#[derive(Clone, Copy)]
enum MonitorSnapshotStep {
    Parse,
    MatchTitle,
    CreateTitle,
    HydrateTitle,
    ReadTitle,
    ApplyChildren,
    ApplyTitle,
    KeepForHydration,
}

impl MonitorSnapshotStep {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Parse => "parse",
            Self::MatchTitle => "match_title",
            Self::CreateTitle => "create_title",
            Self::HydrateTitle => "hydrate_title",
            Self::ReadTitle => "read_title",
            Self::ApplyChildren => "apply_children",
            Self::ApplyTitle => "apply_title",
            Self::KeepForHydration => "keep_for_hydration",
        }
    }
}

struct MonitorSnapshotFailure {
    step: MonitorSnapshotStep,
    error: AppError,
}

impl MonitorSnapshotFailure {
    fn at(step: MonitorSnapshotStep) -> impl FnOnce(AppError) -> Self {
        move |error| Self { step, error }
    }
}

/// How many titles of the library answer an entry's ids.
#[derive(Debug, PartialEq, Eq)]
enum SnapshotTitleMatch {
    Unique(String),
    Ambiguous,
    Missing,
}

/// The library's titles by the ids Arr knows them by.
#[derive(Default)]
struct MonitorSnapshotTitleIndex {
    by_provider: HashMap<ExternalIdProvider, HashMap<String, SnapshotTitleMatch>>,
    /// Titles that were in Scryer before the import began. Their monitoring is
    /// not the import's to change.
    already_in_scryer: HashSet<String>,
}

impl MonitorSnapshotTitleIndex {
    fn insert(&mut self, provider: ExternalIdProvider, id: &str, title_id: &str) {
        let id = id.trim();
        if id.is_empty() {
            return;
        }
        self.by_provider
            .entry(provider)
            .or_default()
            .entry(id.to_string())
            .and_modify(|found| {
                if *found != SnapshotTitleMatch::Unique(title_id.to_string()) {
                    *found = SnapshotTitleMatch::Ambiguous;
                }
            })
            .or_insert_with(|| SnapshotTitleMatch::Unique(title_id.to_string()));
    }

    fn lookup(&self, provider: ExternalIdProvider, id: &str) -> SnapshotTitleMatch {
        match self
            .by_provider
            .get(&provider)
            .and_then(|titles| titles.get(id.trim()))
        {
            Some(SnapshotTitleMatch::Unique(title_id)) => {
                SnapshotTitleMatch::Unique(title_id.clone())
            }
            Some(SnapshotTitleMatch::Ambiguous) => SnapshotTitleMatch::Ambiguous,
            Some(SnapshotTitleMatch::Missing) | None => SnapshotTitleMatch::Missing,
        }
    }

    /// The first id that names one title decides. An entry any id finds several
    /// titles for is never missing.
    fn find(&self, entry: &MonitorSnapshotEntry) -> SnapshotTitleMatch {
        let mut found = SnapshotTitleMatch::Missing;
        for (provider, id) in entry.match_ids() {
            match self.lookup(provider, id) {
                unique @ SnapshotTitleMatch::Unique(_) => return unique,
                SnapshotTitleMatch::Ambiguous => found = SnapshotTitleMatch::Ambiguous,
                SnapshotTitleMatch::Missing => {}
            }
        }
        found
    }

    /// Adds a title the import created, so a later entry for it matches. Only
    /// the ids it was created with count: a placeholder id names no title.
    fn remember(&mut self, entry: &MonitorSnapshotEntry, title_id: &str) {
        for id in entry.creation_ids() {
            self.insert(id.provider, &id.value, title_id);
        }
    }
}

/// A title the import added, or the existing one the add path answered with.
struct MonitorSnapshotAddedTitle {
    line: MonitorSnapshotLine,
    title_id: String,
}

/// One library's apply. `pending` never holds more than one creation batch and
/// `unannounced` is drained after every chunk batch.
struct MonitorSnapshotApply<'a> {
    actor: &'a User,
    facet: &'a MediaFacet,
    library_id: &'a str,
    session_id: &'a str,
    cancel_token: Option<&'a tokio_util::sync::CancellationToken>,
    index: MonitorSnapshotTitleIndex,
    /// When the import began. A title older than this was already in Scryer.
    began_at: DateTime<Utc>,
    pending: Vec<MonitorSnapshotLine>,
    emitted: usize,
    unannounced: Vec<String>,
    report: &'a mut MonitorSnapshotApplyReport,
}

impl MonitorSnapshotApply<'_> {
    fn canceled(&self) -> bool {
        crate::library::library::library_scan_cancel_requested(self.cancel_token)
    }

    fn already_in_scryer(&self, title: &Title) -> bool {
        title.created_at < self.began_at
    }

    fn entry_failed(
        &mut self,
        position: MonitorSnapshotPosition,
        entry: Option<&MonitorSnapshotEntry>,
        failure: &MonitorSnapshotFailure,
    ) {
        self.report.failed_entries += 1;
        warn!(library_id = self.library_id, facet = self.facet.as_str(),
            attempt = self.session_id, chunk = position.chunk, line = position.line,
            external_id = entry.and_then(MonitorSnapshotEntry::primary_id),
            imdb_id = entry.and_then(MonitorSnapshotEntry::imdb_id),
            operation = failure.step.as_str(), error = %failure.error,
            "failed to apply migration monitoring entry");
    }
}

impl AppUseCase {
    async fn monitor_snapshot_title_index(
        &self,
        apply: &MonitorSnapshotApply<'_>,
    ) -> AppResult<MonitorSnapshotTitleIndex> {
        let titles = self
            .services
            .catalog
            .titles
            .list_with_projection(
                Some(apply.facet.clone()),
                Some(&[apply.library_id.to_string()]),
                None,
                crate::TitleListProjection::without_canonical_tags(),
            )
            .await?;
        let providers: &[ExternalIdProvider] = match crate::facet_definition(apply.facet)
            .metadata_entity
        {
            crate::MetadataEntity::Movie => &[ExternalIdProvider::Tmdb, ExternalIdProvider::Imdb],
            crate::MetadataEntity::Series => &[ExternalIdProvider::Tvdb],
        };
        let mut index = MonitorSnapshotTitleIndex::default();
        for title in &titles {
            if apply.already_in_scryer(title) {
                index.already_in_scryer.insert(title.id.clone());
            }
            for provider in providers {
                if let Some(id) = title_external_id_value(title, provider.as_str()) {
                    index.insert(*provider, &id, &title.id);
                }
            }
        }
        Ok(index)
    }

    async fn apply_monitor_snapshot_chunks(
        &self,
        apply: &mut MonitorSnapshotApply<'_>,
    ) -> AppResult<()> {
        apply.index = self.monitor_snapshot_title_index(apply).await?;
        let entity = crate::facet_definition(apply.facet).metadata_entity;
        let kind = match entity {
            crate::MetadataEntity::Movie => ExternalImportMonitorSnapshotEntryKind::Movie,
            crate::MetadataEntity::Series => ExternalImportMonitorSnapshotEntryKind::Series,
        };
        let mut after_chunk_index = None;
        while apply.report.unprocessed_chunks > 0 {
            let chunks = self
                .services
                .workflow
                .external_import_monitor_snapshots
                .list_external_import_monitor_snapshot_chunk_batch(
                    apply.session_id,
                    apply.facet.clone(),
                    kind.clone(),
                    after_chunk_index,
                    EXTERNAL_IMPORT_MONITOR_SNAPSHOT_APPLY_CHUNK_BATCH_SIZE,
                )
                .await?;
            if chunks.is_empty() {
                return Err(AppError::Repository(
                    "consumed snapshot chunks are missing".into(),
                ));
            }
            for chunk in chunks {
                after_chunk_index = Some(chunk.chunk_index);
                for (line_index, line) in chunk.payload_ndjson.lines().enumerate() {
                    let line = line.trim();
                    if line.is_empty() || crate::arr_file_snapshot::is_arr_snapshot_line(line) {
                        continue;
                    }
                    let position = MonitorSnapshotPosition {
                        chunk: chunk.chunk_index,
                        line: line_index + 1,
                    };
                    self.apply_monitor_snapshot_line(apply, entity, position, line)
                        .await;
                }
                Box::pin(self.create_pending_monitor_snapshot_titles(apply)).await;
                if apply.canceled() {
                    break;
                }
                apply.report.unprocessed_chunks = apply.report.unprocessed_chunks.saturating_sub(1);
            }
            // Titles changed past the activity cap raise no event; the
            // missing-subtitle list hears of them through one batched mark.
            self.mark_subtitle_missing_titles(&std::mem::take(&mut apply.unannounced))
                .await;
            if apply.canceled() {
                break;
            }
        }
        Ok(())
    }

    /// Applies one line to the title it matches, or queues it for creation when
    /// the library has no such title. A title that was already in Scryer keeps
    /// its monitoring.
    async fn apply_monitor_snapshot_line(
        &self,
        apply: &mut MonitorSnapshotApply<'_>,
        entity: crate::MetadataEntity,
        position: MonitorSnapshotPosition,
        line: &str,
    ) {
        let entry = match MonitorSnapshotEntry::parse(entity, line) {
            Ok(entry) => entry,
            Err(error) => {
                let failure = MonitorSnapshotFailure::at(MonitorSnapshotStep::Parse)(error);
                return apply.entry_failed(position, None, &failure);
            }
        };
        let creatable = !entry.creation_ids().is_empty();
        match apply.index.find(&entry) {
            SnapshotTitleMatch::Unique(title_id)
                if apply.index.already_in_scryer.contains(&title_id) => {}
            SnapshotTitleMatch::Unique(title_id) => {
                if let Err(failure) = self
                    .apply_monitor_snapshot_entry(apply, &title_id, &entry)
                    .await
                {
                    apply.entry_failed(position, Some(&entry), &failure);
                }
            }
            SnapshotTitleMatch::Missing if creatable => {
                apply.pending.push(MonitorSnapshotLine { position, entry });
                if apply.pending.len() >= MONITOR_APPLY_CREATE_BATCH_SIZE {
                    Box::pin(self.create_pending_monitor_snapshot_titles(apply)).await;
                }
            }
            SnapshotTitleMatch::Missing | SnapshotTitleMatch::Ambiguous => {
                let failure = MonitorSnapshotFailure {
                    step: MonitorSnapshotStep::MatchTitle,
                    error: AppError::validation_refused(
                        crate::CatalogReason::SnapshotTitleMissingAmbiguous,
                        "snapshot title is missing or ambiguous",
                    ),
                };
                apply.entry_failed(position, Some(&entry), &failure);
            }
        }
    }

    /// Applies one entry's monitoring to a title the import brought in. A series
    /// without metadata may have no seasons and episodes yet, so its entry is
    /// first kept for the hydration that makes them.
    ///
    /// A series is read, kept and written under its hydration lock: a hydration
    /// is either done, and the episodes are here, or starts later and finds the
    /// kept entry. Nothing below takes that lock or hydrates. Dropped partway,
    /// it leaves at most a kept entry for a title that is not monitored yet.
    async fn apply_monitor_snapshot_entry(
        &self,
        apply: &mut MonitorSnapshotApply<'_>,
        title_id: &str,
        entry: &MonitorSnapshotEntry,
    ) -> Result<(), MonitorSnapshotFailure> {
        let hydration_lock = match entry {
            MonitorSnapshotEntry::Movie(_) => None,
            MonitorSnapshotEntry::Series(_) => Some(
                self.runtime
                    .catalog
                    .title_hydration_locks
                    .acquire(title_id)
                    .await,
            ),
        };
        // Re-read monitoring so repeated entries see earlier successful writes.
        let mut title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .and_then(|title| {
                title.ok_or_else(|| {
                    AppError::validation_refused(
                        crate::CatalogReason::SnapshotTitleNoLongerExists,
                        "snapshot title no longer exists",
                    )
                })
            })
            .map_err(MonitorSnapshotFailure::at(MonitorSnapshotStep::ReadTitle))?;
        let mut persisted_change = false;
        let result = async {
            if let MonitorSnapshotEntry::Series(series) = entry {
                if title.metadata_fetched_at.is_none() {
                    self.keep_series_monitoring_for_hydration(&title, series)
                        .await
                        .map_err(MonitorSnapshotFailure::at(
                            MonitorSnapshotStep::KeepForHydration,
                        ))?;
                }
                self.apply_series_monitor_snapshot_entry(&title, series, &mut persisted_change)
                    .await
                    .map_err(MonitorSnapshotFailure::at(
                        MonitorSnapshotStep::ApplyChildren,
                    ))?;
            }
            self.apply_monitor_snapshot_title(&mut title, entry.monitored(), &mut persisted_change)
                .await
                .map_err(MonitorSnapshotFailure::at(MonitorSnapshotStep::ApplyTitle))
        }
        .await;
        drop(hydration_lock);
        // Publish after all follow-ups, including successful writes in a
        // partially failed entry. Consumed snapshots cannot repair these later.
        if persisted_change {
            if apply.emitted < MONITOR_APPLY_TITLE_ACTIVITY_LIMIT {
                apply.emitted += 1;
                self.emit_title_updated_activity(None, &title).await;
            } else {
                apply.unannounced.push(title.id.clone());
            }
            self.runtime.acquisition.target_cache.mark_title(&title.id);
            self.runtime.acquisition.acquisition_wake.notify_one();
        }
        result
    }

    /// Adds the queued entries' titles through the add-title use case, fetches
    /// their metadata in one batch, then applies their monitoring like any
    /// other title's. Titles are added unmonitored, so nothing is searched for
    /// before Arr's own choice is in place.
    async fn create_pending_monitor_snapshot_titles(&self, apply: &mut MonitorSnapshotApply<'_>) {
        let lines = std::mem::take(&mut apply.pending);
        if lines.is_empty() || apply.canceled() {
            return;
        }
        let library = match self
            .services
            .catalog
            .libraries
            .get_by_id(apply.library_id)
            .await
        {
            Ok(library) => library,
            Err(error) => {
                warn!(library_id = apply.library_id, error = %error,
                    "could not read the library's roots; imported titles use the default folder");
                None
            }
        };
        let mut added = Vec::with_capacity(lines.len());
        let mut targets = HashMap::new();
        for line in lines {
            // A canceled import adds nothing more; its chunk stays unprocessed.
            if apply.canceled() {
                break;
            }
            match self
                .create_monitor_snapshot_title(apply, library.as_ref(), &line.entry)
                .await
            {
                Ok(outcome) => {
                    apply.index.remember(&line.entry, &outcome.title.id);
                    if outcome.reused_existing_title && apply.already_in_scryer(&outcome.title) {
                        apply.index.already_in_scryer.insert(outcome.title.id);
                        continue;
                    }
                    added.push(MonitorSnapshotAddedTitle {
                        line,
                        title_id: outcome.title.id.clone(),
                    });
                    if outcome.title.metadata_fetched_at.is_none() {
                        targets.insert(
                            outcome.title.id.clone(),
                            HydrationTarget {
                                title: outcome.title,
                                requested_tvdb_id: None,
                                requested_movie_ref: None,
                                sync_wanted_after_completion: false,
                                source: HydrationSource::LibraryScanFull,
                            },
                        );
                    }
                }
                Err(error) => {
                    let failure =
                        MonitorSnapshotFailure::at(MonitorSnapshotStep::CreateTitle)(error);
                    apply.entry_failed(line.position, Some(&line.entry), &failure);
                }
            }
        }
        // Titles left without metadata keep their pending state; background
        // hydration picks them up like any added title.
        let mut hydration = match self
            .hydrate_titles_bulk_cancellable(targets.into_values().collect(), apply.cancel_token)
            .await
        {
            Ok(outcome) => outcome,
            Err(error) => {
                warn!(library_id = apply.library_id, error = %error,
                    "metadata for imported titles is left to background hydration");
                HydrationBatchOutcome::default()
            }
        };
        for title in added {
            let refused = hydration
                .failed_titles
                .remove(&title.title_id)
                .filter(is_non_retryable_hydration_failure);
            if let Err(failure) = self
                .settle_added_monitor_snapshot_title(apply, &title, refused)
                .await
            {
                apply.entry_failed(title.line.position, Some(&title.line.entry), &failure);
            }
        }
    }

    /// Applies an added title's monitoring. `refused` is the metadata failure
    /// that no later attempt can clear.
    async fn settle_added_monitor_snapshot_title(
        &self,
        apply: &mut MonitorSnapshotApply<'_>,
        added: &MonitorSnapshotAddedTitle,
        refused: Option<HydrationFailure>,
    ) -> Result<(), MonitorSnapshotFailure> {
        self.apply_monitor_snapshot_entry(apply, &added.title_id, &added.line.entry)
            .await?;
        match refused {
            Some(refused) => Err(MonitorSnapshotFailure {
                step: MonitorSnapshotStep::HydrateTitle,
                error: refused.into_app_error(),
            }),
            None => Ok(()),
        }
    }

    /// Adds one entry's title to the library and records Arr's folder for it.
    /// Nothing is read from or written to disk: the folder is only recorded.
    async fn create_monitor_snapshot_title(
        &self,
        apply: &MonitorSnapshotApply<'_>,
        library: Option<&Library>,
        entry: &MonitorSnapshotEntry,
    ) -> AppResult<AddTitleOutcome> {
        let ids = entry.creation_ids();
        let folder = library.zip(entry.folder()).and_then(|(library, folder)| {
            library_root_id_containing_path(library, folder).map(|root_id| (root_id, folder))
        });
        let outcome = self
            .add_title_with_outcome_in_library(
                apply.actor,
                NewTitle {
                    name: entry.creation_name(&ids),
                    facet: apply.facet.clone(),
                    monitored: false,
                    external_ids: ids
                        .into_iter()
                        .map(|id| ExternalId::new(id.provider.as_str(), id.value))
                        .collect(),
                    root_folder_id: folder.as_ref().map(|(root_id, _)| root_id.clone()),
                    ..Default::default()
                },
                apply.library_id.to_string(),
            )
            .await?;
        if !outcome.reused_existing_title
            && let Some((_, folder)) = folder
            && let Err(error) = self
                .services
                .catalog
                .titles
                .assign_title_folders(&[
                    crate::TitleFolderWrite::assign(&outcome.title.id, folder).expecting(None)
                ])
                .await
        {
            // The title is in the library either way; it takes the folder the
            // library's own naming gives it.
            warn!(title_id = %outcome.title.id, library_id = apply.library_id, error = %error,
                "imported title keeps the library's default folder");
        }
        Ok(outcome)
    }
}

impl AppUseCase {
    /// Keeps a series' monitoring until a hydration has made its seasons and
    /// episodes. The caller holds the title's hydration lock.
    async fn keep_series_monitoring_for_hydration(
        &self,
        title: &Title,
        entry: &ExternalImportMonitorSeriesEntry,
    ) -> AppResult<()> {
        let payload_ndjson = scryer_codec::json::to_string(entry).map_err(|error| {
            AppError::Repository(format!("series monitoring could not be stored: {error}"))
        })?;
        let mut any_kept = self.runtime.imports.kept_series_monitoring.lock().await;
        // Unknown until the write is through, also when this is dropped partway.
        *any_kept = None;
        self.services
            .workflow
            .external_import_monitor_snapshots
            .append_external_import_monitor_snapshot_chunk(&ExternalImportMonitorSnapshotChunk {
                session_id: crate::types::external_import_monitor_title_session_id(&title.id),
                facet: title.facet.clone(),
                entry_kind: ExternalImportMonitorSnapshotEntryKind::Series,
                chunk_index: 0,
                payload_ndjson,
                created_at: self.runtime.environment.now().to_rfc3339(),
            })
            .await?;
        *any_kept = Some(true);
        Ok(())
    }

    /// Whether an import still keeps monitoring for any series. Answered from
    /// memory once known, so an instance without any reads nothing per series.
    async fn any_kept_series_monitoring(&self) -> AppResult<bool> {
        let mut any_kept = self.runtime.imports.kept_series_monitoring.lock().await;
        if let Some(any_kept) = *any_kept {
            return Ok(any_kept);
        }
        let found = self
            .services
            .workflow
            .external_import_monitor_snapshots
            .has_external_import_monitor_snapshot_session_prefix(
                crate::types::EXTERNAL_IMPORT_MONITOR_TITLE_SESSION_PREFIX,
            )
            .await?;
        *any_kept = Some(found);
        Ok(found)
    }

    /// Removes the monitoring imports kept for titles that are gone.
    pub(crate) async fn delete_kept_series_monitoring_without_title(&self) -> AppResult<()> {
        if !self.any_kept_series_monitoring().await? {
            return Ok(());
        }
        self.services
            .workflow
            .external_import_monitor_snapshots
            .delete_external_import_monitor_snapshot_chunks_without_title(
                crate::types::EXTERNAL_IMPORT_MONITOR_TITLE_SESSION_PREFIX,
            )
            .await?;
        *self.runtime.imports.kept_series_monitoring.lock().await = None;
        Ok(())
    }

    /// Applies the monitoring an import kept for a series whose metadata was
    /// just stored, and answers whether nothing is left to retry. On a failure
    /// the entry stays for the next hydration. The caller holds the title's
    /// hydration lock.
    async fn apply_kept_series_monitoring(&self, title: &Title) -> bool {
        match self.try_apply_kept_series_monitoring(title).await {
            Ok(()) => true,
            Err(error) => {
                warn!(title_id = %title.id, error = %error,
                    "failed to apply the season and episode monitoring kept by an import; the next hydration tries again");
                false
            }
        }
    }

    async fn try_apply_kept_series_monitoring(&self, title: &Title) -> AppResult<()> {
        if !self.any_kept_series_monitoring().await? {
            return Ok(());
        }
        let snapshots = &self.services.workflow.external_import_monitor_snapshots;
        let session_id = crate::types::external_import_monitor_title_session_id(&title.id);
        let Some(chunk) = snapshots
            .list_external_import_monitor_snapshot_chunk_batch(
                &session_id,
                title.facet.clone(),
                ExternalImportMonitorSnapshotEntryKind::Series,
                None,
                1,
            )
            .await?
            .pop()
        else {
            return Ok(());
        };
        let entry: ExternalImportMonitorSeriesEntry =
            parse_external_import_monitor_snapshot_line(&chunk.payload_ndjson)?;
        // A title rematched before its first hydration is another series now.
        let same_series = title_external_id_value(title, ExternalIdProvider::Tvdb.as_str())
            .as_deref()
            == entry.tvdb_id.as_deref().map(str::trim);
        if same_series {
            // A hydration can store the metadata and fail to write the episodes.
            if !entry.episodes.is_empty()
                && self
                    .services
                    .catalog
                    .shows
                    .list_episodes_for_title(&title.id)
                    .await?
                    .is_empty()
            {
                return Ok(());
            }
            let mut persisted_change = false;
            let applied = self
                .apply_series_monitor_snapshot_entry(title, &entry, &mut persisted_change)
                .await;
            if persisted_change {
                self.runtime.acquisition.target_cache.mark_title(&title.id);
                self.runtime.acquisition.acquisition_wake.notify_one();
            }
            applied?;
        }
        snapshots
            .delete_external_import_monitor_snapshot_chunks(&session_id, title.facet.clone())
            .await?;
        *self.runtime.imports.kept_series_monitoring.lock().await = None;
        Ok(())
    }
}
impl AppUseCase {
    /// Applies the season/episode/collection side of one series entry and
    /// tracks committed changes even when a later write fails.
    async fn apply_series_monitor_snapshot_entry(
        &self,
        title: &Title,
        entry: &ExternalImportMonitorSeriesEntry,
        persisted_change: &mut bool,
    ) -> AppResult<()> {
        let collections = self
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await?;
        let episodes = self
            .services
            .catalog
            .shows
            .list_episodes_for_title(&title.id)
            .await?;

        let mut season_overrides = HashMap::<String, bool>::new();
        for season in &entry.seasons {
            season_overrides.insert(season.season_number.to_string(), season.monitored);
        }

        let mut episode_overrides_by_tvdb = HashMap::<String, bool>::new();
        let mut episode_overrides_by_number = HashMap::<(String, String), bool>::new();
        for episode in &entry.episodes {
            if let Some(tvdb_id) = episode.tvdb_id.as_deref().map(str::trim)
                && !tvdb_id.is_empty()
            {
                episode_overrides_by_tvdb.insert(tvdb_id.to_string(), episode.monitored);
            }
            episode_overrides_by_number.insert(
                (
                    episode.season_number.to_string(),
                    episode.episode_number.to_string(),
                ),
                episode.monitored,
            );
        }

        let mut collections_with_monitored_episodes = HashSet::new();
        let mut episodes_to_enable = Vec::new();
        let mut episodes_to_disable = Vec::new();
        for episode in &episodes {
            let season_default = episode
                .season_number
                .as_deref()
                .map(str::trim)
                .and_then(|season_number| season_overrides.get(season_number))
                .copied()
                .unwrap_or(entry.monitored);
            let desired = episode
                .tvdb_id
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .and_then(|tvdb_id| episode_overrides_by_tvdb.get(tvdb_id))
                .copied()
                .or_else(|| {
                    let season_number = episode.season_number.as_deref()?.trim();
                    let episode_number = episode.episode_number.as_deref()?.trim();
                    episode_overrides_by_number
                        .get(&(season_number.to_string(), episode_number.to_string()))
                        .copied()
                })
                .unwrap_or(season_default);
            if desired && let Some(collection_id) = episode.collection_id.as_deref() {
                collections_with_monitored_episodes.insert(collection_id.to_string());
            }
            if episode.monitored != desired {
                if desired {
                    episodes_to_enable.push(episode.id.clone());
                } else {
                    episodes_to_disable.push(episode.id.clone());
                }
            }
        }

        let mut collections_to_enable = Vec::new();
        let mut collections_to_disable = Vec::new();
        for collection in &collections {
            let desired = season_overrides
                .get(collection.collection_index.trim())
                .copied()
                .unwrap_or(entry.monitored)
                || collections_with_monitored_episodes.contains(&collection.id);
            if collection.monitored != desired {
                if desired {
                    collections_to_enable.push(collection.id.clone());
                } else {
                    collections_to_disable.push(collection.id.clone());
                }
            }
        }

        if !collections_to_disable.is_empty() {
            self.services
                .catalog
                .shows
                .set_collections_monitored(&collections_to_disable, false)
                .await?;
            *persisted_change = true;
        }
        if !collections_to_enable.is_empty() {
            self.services
                .catalog
                .shows
                .set_collections_monitored(&collections_to_enable, true)
                .await?;
            *persisted_change = true;
        }
        if !episodes_to_disable.is_empty() {
            self.services
                .catalog
                .shows
                .set_episodes_monitored(&episodes_to_disable, false)
                .await?;
            *persisted_change = true;
        }
        if !episodes_to_enable.is_empty() {
            self.services
                .catalog
                .shows
                .set_episodes_monitored(&episodes_to_enable, true)
                .await?;
            *persisted_change = true;
        }

        Ok(())
    }
}
impl AppUseCase {
    pub(crate) async fn has_pending_external_import_monitor_snapshot_for_library(
        &self,
        facet: &MediaFacet,
        library_id: &str,
    ) -> AppResult<bool> {
        let entry_kind = match crate::facet_definition(facet).metadata_entity {
            crate::MetadataEntity::Movie => ExternalImportMonitorSnapshotEntryKind::Movie,
            crate::MetadataEntity::Series => ExternalImportMonitorSnapshotEntryKind::Series,
        };
        let chunks = self
            .services
            .workflow
            .external_import_monitor_snapshots
            .list_external_import_monitor_snapshot_chunk_batch(
                &crate::external_import_monitor_apply_session_id_for_library(library_id),
                facet.clone(),
                entry_kind,
                None,
                1,
            )
            .await?;
        Ok(!chunks.is_empty())
    }

    /// `actor` started the scan at `scan_started_at`; titles the snapshot adds
    /// are added as them. Monitoring is only set on titles the import brings
    /// in: those its scan created and those added here. A title that was in
    /// Scryer when the import began, which is when its snapshot was staged,
    /// keeps the monitoring it has.
    pub(crate) async fn consume_external_import_monitor_snapshot_after_scan(
        &self,
        actor: &User,
        facet: &MediaFacet,
        library_id: &str,
        expected_run_id: Option<&str>,
        scan_started_at: DateTime<Utc>,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> AppResult<MonitorSnapshotApplyReport> {
        // Canceled while waiting, the snapshot stays for the next scan.
        let Some(_apply_guard) = self
            .acquire_external_import_apply_guard_unless_canceled(cancel_token)
            .await
        else {
            return Ok(MonitorSnapshotApplyReport::default());
        };
        if self
            .pending_arr_file_snapshot_run(library_id, facet)
            .await?
            .as_deref()
            != expected_run_id
            || (expected_run_id.is_none()
                && self
                    .arr_file_snapshot_has_unfinished_chunks(library_id, facet)
                    .await?)
        {
            return Ok(MonitorSnapshotApplyReport::default());
        }
        let repo = &self.services.workflow.external_import_monitor_snapshots;
        let apply_session_id =
            crate::external_import_monitor_apply_session_id_for_library(library_id);
        // Read before the claim, so a failure leaves the snapshot for the next
        // scan. A staged time that cannot be read leaves the scan's start.
        let began_at = repo
            .earliest_external_import_monitor_snapshot_chunk_time(&apply_session_id, facet.clone())
            .await?
            .map_or(scan_started_at, |staged_at| staged_at.min(scan_started_at));
        // Hex encoding keeps library IDs literal in the repository's LIKE-prefix cleanup.
        let library_key: String = library_id
            .trim()
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let consumed_prefix = format!(
            "{}{library_key}:",
            crate::types::EXTERNAL_IMPORT_MONITOR_CONSUMED_SESSION_PREFIX
        );
        let mut report = MonitorSnapshotApplyReport::default();
        if let Err(error) = repo
            .delete_external_import_monitor_snapshot_chunks_for_session_prefix(
                &consumed_prefix,
                facet.clone(),
            )
            .await
        {
            report.cleanup_failed = true;
            warn!(library_id, facet = facet.as_str(), operation = "cleanup_consumed",
                error = %error, "failed to clean consumed migration monitoring snapshots");
        }
        let consumed_session_id = format!("{consumed_prefix}{}", uuid::Uuid::new_v4());
        let claimed = match repo
            .claim_external_import_monitor_snapshot(
                &apply_session_id,
                &consumed_session_id,
                facet.clone(),
            )
            .await
        {
            Ok(count) => count,
            Err(error) => {
                warn!(library_id, facet = facet.as_str(), attempt = %consumed_session_id,
                    operation = "claim", error = %error, "failed to consume migration monitoring snapshot");
                return Err(error);
            }
        };
        if claimed == 0 {
            return Ok(report);
        }
        report.claimed = true;
        report.unprocessed_chunks = claimed;
        let mut apply = MonitorSnapshotApply {
            actor,
            facet,
            library_id,
            session_id: &consumed_session_id,
            cancel_token,
            index: MonitorSnapshotTitleIndex::default(),
            began_at,
            pending: Vec::new(),
            emitted: 0,
            unannounced: Vec::new(),
            report: &mut report,
        };
        let outcome = self.apply_monitor_snapshot_chunks(&mut apply).await;
        if let Err(error) = outcome {
            warn!(library_id, facet = facet.as_str(), attempt = %consumed_session_id,
                operation = "enumerate", unprocessed_chunks = report.unprocessed_chunks,
                error = %error, "could not finish reading consumed migration monitoring snapshot");
        }
        // Once claimed, every error path comes here. Cancellation/crashes leave inert rows.
        if let Err(error) = repo
            .delete_external_import_monitor_snapshot_chunks(&consumed_session_id, facet.clone())
            .await
        {
            report.cleanup_failed = true;
            warn!(library_id, facet = facet.as_str(), attempt = %consumed_session_id,
                operation = "cleanup", error = %error, "failed to delete consumed migration monitoring snapshot");
        }
        Ok(report)
    }
}
impl AppUseCase {
    /// Canonical owner for collection monitoring orchestration. Dedicated
    /// monitor mutations and generic collection updates must both delegate here
    /// so propagation and immediate acquisition behavior cannot drift.
    /// `skips` names the episodes propagation leaves as they are; only the
    /// lifecycle season monitor passes anything but
    /// [`scryer_domain::EpisodeSkipPolicy::NONE`].
    async fn apply_collection_monitoring_change(
        &self,
        actor: impl Into<DomainEventActor>,
        collection_id: &str,
        monitored: bool,
        propagate_to_episodes: bool,
        sync_title_if_already_monitored: bool,
        skips: scryer_domain::EpisodeSkipPolicy,
    ) -> AppResult<Collection> {
        let current_collection = self
            .services
            .catalog
            .shows
            .get_collection_by_id(collection_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::CollectionNotFound, format!("collection {}", collection_id)))?;
        let collection_changed = current_collection.monitored != monitored;
        let episode_propagation_changed = if propagate_to_episodes {
            self.services
                .catalog
                .shows
                .list_episodes_for_collection(collection_id)
                .await?
                .iter()
                .any(|episode| episode.monitored != monitored && !skips.skips(episode))
        } else {
            false
        };
        let effective_collection_change = collection_changed || episode_propagation_changed;
        let collection = if effective_collection_change {
            self.persist_collection_monitoring(
                collection_id,
                monitored,
                propagate_to_episodes,
                skips,
            )
            .await?
        } else {
            current_collection
        };
        let mut title_changed = false;
        let mut final_title = None;

        if monitored {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(&collection.title_id)
                .await?
                .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", collection.title_id)))?;

            if !title.monitored {
                final_title = Some(self.persist_title_monitoring(&title.id, true).await?);
                title_changed = true;
                tracing::info!(
                    title_id = %title.id,
                    title_name = %title.name,
                    "auto-monitored title because a collection was monitored"
                );
            } else {
                if effective_collection_change && sync_title_if_already_monitored {
                    self.sync_title_for_immediate_acquisition(&title).await;
                }
                final_title = Some(title);
            }
        }

        if (effective_collection_change || title_changed) && final_title.is_none() {
            final_title = self
                .services
                .catalog
                .titles
                .get_by_id(&collection.title_id)
                .await?;
        }

        if let Some(title) = final_title {
            self.emit_title_updated_activity(actor, &title).await;
        }

        Ok(collection)
    }
}
impl AppUseCase {
    /// Canonical owner for episode monitoring orchestration. Dedicated monitor
    /// mutations and generic episode updates must both delegate here so parent
    /// propagation and immediate acquisition behavior stay single-sourced.
    async fn apply_episode_monitoring_change(
        &self,
        actor: impl Into<DomainEventActor>,
        episode_id: &str,
        monitored: bool,
        sync_title_if_already_monitored: bool,
    ) -> AppResult<Episode> {
        let current_episode = self
            .services
            .catalog
            .shows
            .get_episode_by_id(episode_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::EpisodeNotFound, format!("episode {}", episode_id)))?;
        let episode_changed = current_episode.monitored != monitored;
        let episode = if episode_changed {
            self.persist_episode_monitoring(episode_id, monitored)
                .await?
        } else {
            current_episode
        };
        let mut collection_changed = false;
        let mut title_changed = false;
        let mut final_title = None;

        if monitored {
            if let Some(collection_id) = episode.collection_id.as_deref() {
                let collection = self
                    .services
                    .catalog
                    .shows
                    .get_collection_by_id(collection_id)
                    .await?
                    .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::CollectionNotFound, format!("collection {}", collection_id)))?;

                if !collection.monitored {
                    self.persist_collection_monitoring(
                        collection_id,
                        true,
                        false,
                        scryer_domain::EpisodeSkipPolicy::NONE,
                    )
                    .await?;
                    collection_changed = true;
                    tracing::info!(
                        collection_id = %collection_id,
                        "auto-monitored collection because an episode was monitored"
                    );
                }
            }

            let title = self
                .services
                .catalog
                .titles
                .get_by_id(&episode.title_id)
                .await?
                .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", episode.title_id)))?;

            if !title.monitored {
                final_title = Some(self.persist_title_monitoring(&title.id, true).await?);
                title_changed = true;
                tracing::info!(
                    title_id = %title.id,
                    title_name = %title.name,
                    "auto-monitored title because an episode was monitored"
                );
            } else {
                if (episode_changed || collection_changed) && sync_title_if_already_monitored {
                    self.sync_title_for_immediate_acquisition(&title).await;
                }
                final_title = Some(title);
            }
        }

        if (episode_changed || collection_changed || title_changed) && final_title.is_none() {
            final_title = self
                .services
                .catalog
                .titles
                .get_by_id(&episode.title_id)
                .await?;
        }

        if let Some(title) = final_title {
            self.emit_title_updated_activity(actor, &title).await;
        }

        Ok(episode)
    }
}
impl AppUseCase {
    pub async fn set_series_movie_monitored(
        &self,
        actor: &User,
        series_movie_link_id: &str,
        monitored: bool,
    ) -> AppResult<SeriesMovieLink> {
        let mut link = self
            .services
            .catalog
            .shows
            .get_series_movie_link_by_id(series_movie_link_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::SeriesMovieNotFound, format!("series movie {}", series_movie_link_id)))?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&link.series_title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", link.series_title_id)))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::SERIES_MOVIE_MONITOR_EDIT_ENTRY,
                &link.series_title_id,
            )
            .await?;
        link.monitored = monitored;
        link.monitoring_override = Some(monitored);
        let link = self
            .services
            .catalog
            .shows
            .upsert_series_movie_link(link)
            .await?;
        self.runtime
            .acquisition
            .target_cache
            .mark_title(&link.series_title_id);
        let mut final_title = Some(title);

        if monitored {
            if let Some(existing_title) = final_title.as_ref() {
                if !existing_title.monitored {
                    final_title = Some(
                        self.persist_title_monitoring(&existing_title.id, true)
                            .await?,
                    );
                } else {
                    self.sync_title_for_immediate_acquisition(existing_title)
                        .await;
                }
            }
        } else if let Err(err) = self
            .services
            .workflow
            .acquisition_scope_states
            .delete_acquisition_scope_states_for_series_movie_link(&link.id)
            .await
        {
            warn!(
                series_movie_link_id = link.id.as_str(),
                error = %err,
                "failed to delete wanted items after disabling series movie monitoring"
            );
        }

        if let Some(title) = final_title {
            self.emit_title_updated_activity(actor, &title).await;
        }

        Ok(link)
    }
}
impl AppUseCase {
    pub async fn set_title_monitored(
        &self,
        actor: &User,
        id: &str,
        monitored: bool,
    ) -> AppResult<Title> {
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {id}")))?;
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_MONITOR_EDIT_ENTRY,
                id,
            )
            .await?;
        self.apply_title_monitoring_change(actor, id, monitored)
            .await
    }
}
impl AppUseCase {
    /// [`Self::set_title_monitored`] to `false` for many film titles, with the
    /// same permission and ownership checks, wanted-row cleanup and title
    /// events, each done once for the batch. Returns the ids it unmonitored; a
    /// film another operation holds is logged and left as it is.
    ///
    /// Only for films: a series also has films of its own to reconcile.
    async fn stop_monitoring_films(
        &self,
        actor: &User,
        films: Vec<Title>,
    ) -> AppResult<Vec<String>> {
        if films.is_empty() {
            return Ok(Vec::new());
        }
        let permissions = self.library_permission_context(actor, None).await?;
        if films.iter().any(|film| {
            !permissions.allows(
                &film.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
        }) {
            return Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ));
        }

        let film_ids = films.iter().map(|film| film.id.clone()).collect::<Vec<_>>();
        let admissions = self
            .acquire_location_title_mutations(
                &crate::location::ownership_guard::TITLE_MONITOR_EDIT_ENTRY,
                &film_ids,
            )
            .await;
        let mut location_guards = Vec::with_capacity(films.len());
        let mut admitted = Vec::with_capacity(films.len());
        for (mut film, admission) in films.into_iter().zip(admissions) {
            match admission {
                Ok(guard) => {
                    location_guards.push(guard);
                    film.monitored = false;
                    admitted.push(film);
                }
                Err(error) => warn!(
                    title_id = %film.id,
                    error = %error,
                    "could not unmonitor a film another operation holds"
                ),
            }
        }
        if admitted.is_empty() {
            return Ok(Vec::new());
        }

        let film_ids = admitted
            .iter()
            .map(|film| film.id.clone())
            .collect::<Vec<_>>();
        self.services
            .catalog
            .titles
            .set_titles_monitored(&film_ids, false)
            .await?;
        for film_id in &film_ids {
            self.runtime.acquisition.target_cache.mark_title(film_id);
        }
        self.invalidate_monitored_title_matcher().await;
        if let Err(error) = self
            .services
            .workflow
            .acquisition_scope_states
            .delete_acquisition_scope_states_for_titles(&film_ids)
            .await
        {
            warn!(
                title_count = film_ids.len(),
                error = %error,
                "failed to delete wanted items after disabling monitoring"
            );
        }
        let events = admitted
            .iter()
            .map(|film| crate::events::activity_api::title_updated_domain_event(actor, film))
            .collect::<Vec<_>>();
        if let Err(error) = self.append_domain_events(events).await {
            warn!(
                title_count = film_ids.len(),
                error = %error,
                "failed to append title updated domain events"
            );
        }
        Ok(film_ids)
    }

    /// [`Self::set_series_movie_monitored`] to `false` for the series movies
    /// `link_ids` names by series title, with the same permission and
    /// ownership checks, wanted-row cleanup and title events, each done once
    /// for the batch. `series` are the titles. Returns the ids it unmonitored;
    /// one that was not monitored is left as it is, and one of a series
    /// another operation holds is logged and left.
    async fn stop_monitoring_series_movies(
        &self,
        actor: &User,
        series: Vec<Title>,
        link_ids: &std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    ) -> AppResult<Vec<String>> {
        if series.is_empty() {
            return Ok(Vec::new());
        }
        let permissions = self.library_permission_context(actor, None).await?;
        if series.iter().any(|title| {
            !permissions.allows(
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
        }) {
            return Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ));
        }

        let title_ids = series
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        let admissions = self
            .acquire_location_title_mutations(
                &crate::location::ownership_guard::SERIES_MOVIE_MONITOR_EDIT_ENTRY,
                &title_ids,
            )
            .await;
        let mut location_guards = Vec::with_capacity(series.len());
        let mut admitted_ids = Vec::with_capacity(series.len());
        for (title_id, admission) in title_ids.into_iter().zip(admissions) {
            match admission {
                Ok(guard) => {
                    location_guards.push(guard);
                    admitted_ids.push(title_id);
                }
                Err(error) => warn!(
                    title_id = %title_id,
                    error = %error,
                    "could not unmonitor the films of a series another operation holds"
                ),
            }
        }
        if admitted_ids.is_empty() {
            return Ok(Vec::new());
        }

        let mut unmonitored_ids = Vec::new();
        let mut changed_title_ids = std::collections::BTreeSet::new();
        for link in self
            .services
            .catalog
            .shows
            .list_series_movie_links_for_titles(&admitted_ids)
            .await?
        {
            let named = link_ids
                .get(&link.series_title_id)
                .is_some_and(|ids| ids.contains(&link.id));
            if named && link.monitored {
                changed_title_ids.insert(link.series_title_id);
                unmonitored_ids.push(link.id);
            }
        }
        if unmonitored_ids.is_empty() {
            return Ok(unmonitored_ids);
        }
        self.services
            .catalog
            .shows
            .set_series_movie_links_monitored(&unmonitored_ids, false)
            .await?;
        for title_id in &changed_title_ids {
            self.runtime.acquisition.target_cache.mark_title(title_id);
        }
        if let Err(error) = self
            .services
            .workflow
            .acquisition_scope_states
            .delete_acquisition_scope_states_for_series_movie_links(&unmonitored_ids)
            .await
        {
            warn!(
                series_movie_link_ids = ?unmonitored_ids,
                error = %error,
                "failed to delete wanted items after disabling series movie monitoring"
            );
        }
        let events = series
            .iter()
            .filter(|title| changed_title_ids.contains(&title.id))
            .map(|title| crate::events::activity_api::title_updated_domain_event(actor, title))
            .collect::<Vec<_>>();
        if let Err(error) = self.append_domain_events(events).await {
            warn!(
                title_ids = ?changed_title_ids,
                error = %error,
                "failed to append title updated domain events"
            );
        }
        Ok(unmonitored_ids)
    }
}
impl AppUseCase {
    /// Sets the season's flag and, with it, every episode of the season,
    /// except the ones `skips` names, which keep their flag. A person's
    /// season toggle passes [`scryer_domain::EpisodeSkipPolicy::NONE`].
    pub async fn set_collection_monitored(
        &self,
        actor: &User,
        collection_id: &str,
        monitored: bool,
        skips: scryer_domain::EpisodeSkipPolicy,
    ) -> AppResult<Collection> {
        let collection = self
            .services
            .catalog
            .shows
            .get_collection_by_id(collection_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::CollectionNotFound, format!("collection {}", collection_id)))?;
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(&collection.title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", collection.title_id)))?;
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::COLLECTION_MONITOR_EDIT_ENTRY,
                &collection.title_id,
            )
            .await?;
        let collection = self
            .apply_collection_monitoring_change(actor, collection_id, monitored, true, true, skips)
            .await?;
        Ok(collection)
    }
}
impl AppUseCase {
    pub async fn set_episode_monitored(
        &self,
        actor: &User,
        episode_id: &str,
        monitored: bool,
    ) -> AppResult<Episode> {
        let episode = self
            .services
            .catalog
            .shows
            .get_episode_by_id(episode_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::EpisodeNotFound, format!("episode {}", episode_id)))?;
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(&episode.title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", episode.title_id)))?;
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::EPISODE_MONITOR_EDIT_ENTRY,
                &episode.title_id,
            )
            .await?;
        let episode = self
            .apply_episode_monitoring_change(actor, episode_id, monitored, true)
            .await?;
        Ok(episode)
    }

    /// [`Self::set_episode_monitored`] for many episodes, with the same
    /// permission and ownership checks, parent propagation, wanted-row cleanup
    /// and title events, each done once for the batch. Returns the episodes in
    /// request order; a repeated id is answered once.
    ///
    /// The request is refused whole, before anything changes, when it names
    /// more than [`EPISODE_MONITOR_BATCH_MAX`] distinct episodes, a title the
    /// actor cannot manage, or an episode that does not exist. An actor who
    /// does not manage titles in every library is refused access for an
    /// unknown id, as for an episode it cannot manage. Episodes, titles,
    /// collections and permissions are each read once, the episodes whose
    /// state changes are written in one transaction, the titles they monitor
    /// in one statement, and the title events in one append.
    pub async fn set_episodes_monitored(
        &self,
        actor: &User,
        episode_ids: &[String],
        monitored: bool,
    ) -> AppResult<Vec<Episode>> {
        use crate::error_reasons::catalog as facts;

        let mut seen = HashSet::new();
        let requested = episode_ids
            .iter()
            .filter(|id| seen.insert(id.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        if requested.len() > EPISODE_MONITOR_BATCH_MAX {
            return Err(AppError::validation_refused_with_facts(
                crate::CatalogReason::EpisodeMonitorBatchTooLarge,
                format!(
                    "one request may change monitoring for at most {EPISODE_MONITOR_BATCH_MAX} episodes"
                ),
                vec![
                    crate::RefusalFact::new(
                        facts::EPISODE_MONITOR_BATCH_MAX_IDS_FACT,
                        EPISODE_MONITOR_BATCH_MAX.to_string(),
                    ),
                    crate::RefusalFact::new(
                        facts::EPISODE_MONITOR_BATCH_REQUESTED_IDS_FACT,
                        requested.len().to_string(),
                    ),
                ],
            ));
        }
        if requested.is_empty() {
            return Ok(Vec::new());
        }

        let mut episodes_by_id = self
            .services
            .catalog
            .shows
            .get_episodes_by_ids(&requested)
            .await?
            .into_iter()
            .map(|episode| (episode.id.clone(), episode))
            .collect::<HashMap<_, _>>();
        let mut title_ids = Vec::new();
        let mut collection_ids = Vec::new();
        {
            let mut seen_titles = HashSet::new();
            let mut seen_collections = HashSet::new();
            for episode_id in &requested {
                let Some(episode) = episodes_by_id.get(episode_id.as_str()) else {
                    continue;
                };
                if seen_titles.insert(episode.title_id.as_str()) {
                    title_ids.push(episode.title_id.clone());
                }
                if let Some(collection_id) = episode.collection_id.as_deref()
                    && seen_collections.insert(collection_id)
                {
                    collection_ids.push(collection_id.to_string());
                }
            }
        }
        let mut titles_by_id = self
            .services
            .catalog
            .titles
            .get_by_ids(&title_ids)
            .await?
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect::<HashMap<_, _>>();
        if let Some(missing) = title_ids
            .iter()
            .find(|title_id| !titles_by_id.contains_key(title_id.as_str()))
        {
            return Err(AppError::not_found_reason(
                crate::CatalogReason::TitleNotFound,
                format!("title {missing}"),
            ));
        }
        // Permission is checked before existence. An id that names nothing
        // is refused as one the actor may not manage unless the actor manages
        // titles in every library, so a caller cannot tell an episode it has
        // no access to from one that does not exist.
        let permissions = self.library_permission_context(actor, None).await?;
        let access_denied = || {
            AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            )
        };
        if title_ids.iter().any(|title_id| {
            !permissions.allows(
                &titles_by_id[title_id.as_str()].library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
        }) {
            return Err(access_denied());
        }
        let unknown = requested
            .iter()
            .filter(|id| !episodes_by_id.contains_key(id.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        if !unknown.is_empty() {
            if !permissions.allows_on_every_library(scryer_domain::LibraryPermission::ManageTitles)
            {
                return Err(access_denied());
            }
            return Err(AppError::validation_refused_with_facts(
                crate::CatalogReason::EpisodeMonitorBatchUnknownEpisodes,
                format!("{} of the requested episodes do not exist", unknown.len()),
                vec![crate::RefusalFact::list(
                    facts::EPISODE_MONITOR_BATCH_UNKNOWN_IDS_FACT,
                    unknown,
                )],
            ));
        }

        let _location_guards = self
            .acquire_location_title_mutations(
                &crate::location::ownership_guard::EPISODE_MONITOR_EDIT_ENTRY,
                &title_ids,
            )
            .await
            .into_iter()
            .collect::<AppResult<Vec<_>>>()?;

        // Monitoring an episode monitors its season and its title, so the
        // seasons are read before anything is written: a missing one refuses
        // the request with nothing changed.
        let collections_to_monitor = if monitored && !collection_ids.is_empty() {
            let collections = self
                .services
                .catalog
                .shows
                .get_collections_by_ids(&collection_ids)
                .await?;
            let found = collections
                .iter()
                .map(|collection| collection.id.as_str())
                .collect::<HashSet<_>>();
            if let Some(missing) = collection_ids
                .iter()
                .find(|collection_id| !found.contains(collection_id.as_str()))
            {
                return Err(AppError::not_found_reason(
                    crate::CatalogReason::CollectionNotFound,
                    format!("collection {missing}"),
                ));
            }
            collections
                .into_iter()
                .filter(|collection| !collection.monitored)
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        let changed_ids = requested
            .iter()
            .filter(|id| episodes_by_id[id.as_str()].monitored != monitored)
            .cloned()
            .collect::<Vec<_>>();
        let mut changed_titles = HashSet::new();
        if !changed_ids.is_empty() {
            self.services
                .catalog
                .shows
                .set_episodes_monitored(&changed_ids, monitored)
                .await?;
            for episode_id in &changed_ids {
                if let Some(episode) = episodes_by_id.get_mut(episode_id.as_str()) {
                    episode.monitored = monitored;
                    changed_titles.insert(episode.title_id.clone());
                }
            }
            let changed = changed_ids
                .iter()
                .map(|episode_id| &episodes_by_id[episode_id.as_str()])
                .collect::<Vec<_>>();
            self.after_episodes_monitoring_persisted(&changed, monitored)
                .await;
        }

        if !collections_to_monitor.is_empty() {
            let ids = collections_to_monitor
                .iter()
                .map(|collection| collection.id.clone())
                .collect::<Vec<_>>();
            self.services
                .catalog
                .shows
                .set_collections_monitored(&ids, true)
                .await?;
            for collection in &collections_to_monitor {
                self.runtime
                    .acquisition
                    .target_cache
                    .mark_title(&collection.title_id);
                changed_titles.insert(collection.title_id.clone());
                tracing::info!(
                    collection_id = %collection.id,
                    "auto-monitored collection because an episode was monitored"
                );
            }
        }

        // Monitoring an episode monitors its title: those titles are written
        // in one statement, and every title event goes out in one append.
        let titles_to_monitor = if monitored {
            title_ids
                .iter()
                .filter(|title_id| !titles_by_id[title_id.as_str()].monitored)
                .cloned()
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        if !titles_to_monitor.is_empty() {
            self.services
                .catalog
                .titles
                .set_titles_monitored(&titles_to_monitor, true)
                .await?;
            self.invalidate_monitored_title_matcher().await;
            for title_id in &titles_to_monitor {
                let Some(title) = titles_by_id.get_mut(title_id.as_str()) else {
                    continue;
                };
                title.monitored = true;
                self.runtime.acquisition.target_cache.mark_title(title_id);
                // The titles are already monitored; one title's films failing
                // to follow must not leave the rest unreconciled and
                // unannounced.
                if let Err(error) = self
                    .reconcile_series_movie_link_monitoring_for_title(title)
                    .await
                {
                    tracing::warn!(
                        title_id = %title.id,
                        error = %error,
                        "could not reconcile series-movie monitoring for an auto-monitored title"
                    );
                }
                tracing::info!(
                    title_id = %title.id,
                    title_name = %title.name,
                    "auto-monitored title because an episode was monitored"
                );
            }
        }
        let mut wake_acquisition = !titles_to_monitor.is_empty();
        let mut title_events = Vec::new();
        for title_id in &title_ids {
            let title = &titles_by_id[title_id.as_str()];
            if monitored {
                if changed_titles.contains(title_id) {
                    self.runtime.acquisition.target_cache.mark_title(title_id);
                    wake_acquisition = true;
                }
            } else if !changed_titles.contains(title_id) {
                continue;
            }
            title_events.push(crate::events::activity_api::title_updated_domain_event(
                actor, title,
            ));
        }
        if wake_acquisition {
            self.runtime.acquisition.acquisition_wake.notify_one();
        }
        if !title_events.is_empty()
            && let Err(error) = self.append_domain_events(title_events).await
        {
            tracing::warn!(
                title_count = title_ids.len(),
                error = %error,
                "failed to append title updated domain events"
            );
        }

        Ok(requested
            .iter()
            .map(|episode_id| episodes_by_id[episode_id.as_str()].clone())
            .collect())
    }
}

/// The most distinct episodes one [`AppUseCase::set_episodes_monitored`]
/// call changes, far above any one library's series.
pub(crate) const EPISODE_MONITOR_BATCH_MAX: usize = 10_000;
impl AppUseCase {
    #[expect(
        clippy::too_many_arguments,
        reason = "collection updates keep each mutable field explicit for callers and validation"
    )]
    pub async fn update_collection(
        &self,
        actor: &User,
        collection_id: String,
        collection_type: Option<String>,
        collection_index: Option<String>,
        label: Option<String>,
        ordered_path: Option<String>,
        first_episode_number: Option<String>,
        last_episode_number: Option<String>,
        monitored: Option<bool>,
    ) -> AppResult<Collection> {
        self.require_collection_permission(
            actor,
            &collection_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let collection = self
            .services
            .catalog
            .shows
            .get_collection_by_id(&collection_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::CollectionNotFound, format!("collection {collection_id}")))?;
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::COLLECTION_EDIT_ENTRY,
                &collection.title_id,
            )
            .await?;
        if let Some(raw) = &collection_type
            && raw.trim().is_empty()
        {
            return Err(AppError::validation_refused(crate::CatalogReason::CollectionTypeRequired, "collection type cannot be empty"));
        }
        let parsed_type = collection_type
            .map(|raw| {
                CollectionType::parse(raw.trim().to_lowercase().as_str()).ok_or_else(|| {
                    AppError::validation_refused(crate::CatalogReason::CollectionTypeUnknown, format!("unknown collection type: {}", raw))
                })
            })
            .transpose()?;

        if let Some(raw) = &collection_index
            && raw.trim().is_empty()
        {
            return Err(AppError::validation_refused(crate::CatalogReason::CollectionIndexRequired, "collection index cannot be empty"));
        }

        let update = CollectionUpdate {
            collection_type: parsed_type,
            collection_index: collection_index.map(|value| value.trim().to_string()),
            label: normalize_show_text_opt(label),
            ordered_path: normalize_show_text_opt(ordered_path),
            clear_ordered_path: false,
            first_episode_number: normalize_show_text_opt(first_episode_number),
            last_episode_number: normalize_show_text_opt(last_episode_number),
            monitored,
        };
        if !update.has_changes() {
            return Err(AppError::validation_refused(crate::CatalogReason::CollectionFieldRequired, "at least one collection field must be provided"));
        }

        let has_non_monitor_updates = update.has_non_monitor_changes();
        let monitored = update.monitored;

        let mut collection = if has_non_monitor_updates {
            let mut repo_update = update.clone();
            repo_update.monitored = None;
            Some(
                self.services
                    .catalog
                    .shows
                    .update_collection(&collection_id, repo_update)
                    .await?,
            )
        } else {
            None
        };

        if let Some(monitored) = monitored {
            collection = Some(
                self.apply_collection_monitoring_change(
                    actor,
                    &collection_id,
                    monitored,
                    true,
                    true,
                    scryer_domain::EpisodeSkipPolicy::NONE,
                )
                .await?,
            );
        }

        let collection = collection.ok_or_else(|| {
            AppError::validation_refused(crate::CatalogReason::CollectionFieldRequired, "at least one collection field must be provided")
        })?;

        Ok(collection)
    }
}
impl AppUseCase {
    #[expect(
        clippy::too_many_arguments,
        reason = "episode updates keep each mutable field explicit for validation and auditing"
    )]
    pub async fn update_episode(
        &self,
        actor: &User,
        episode_id: String,
        episode_type: Option<String>,
        episode_number: Option<String>,
        season_number: Option<String>,
        episode_label: Option<String>,
        title: Option<String>,
        air_date: Option<String>,
        duration_seconds: Option<i64>,
        has_multi_audio: Option<bool>,
        has_subtitle: Option<bool>,
        monitored: Option<bool>,
        collection_id: Option<String>,
        overview: Option<String>,
    ) -> AppResult<Episode> {
        self.require_episode_permission(
            actor,
            &episode_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let episode = self
            .services
            .catalog
            .shows
            .get_episode_by_id(&episode_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::EpisodeNotFound, format!("episode {episode_id}")))?;
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::EPISODE_EDIT_ENTRY,
                &episode.title_id,
            )
            .await?;
        if let Some(raw) = &episode_type
            && raw.trim().is_empty()
        {
            return Err(AppError::validation_refused(crate::CatalogReason::EpisodeTypeRequired, "episode type cannot be empty"));
        }

        let parsed_episode_type = episode_type
            .map(|value| {
                scryer_domain::EpisodeType::parse(value.trim().to_lowercase().as_str())
                    .ok_or_else(|| AppError::validation_refused(crate::CatalogReason::EpisodeTypeUnknown, format!("unknown episode type: {}", value)))
            })
            .transpose()?;

        let update = EpisodeUpdate {
            episode_type: parsed_episode_type,
            episode_number: normalize_show_text_opt(episode_number),
            season_number: normalize_show_text_opt(season_number),
            episode_label: normalize_show_text_opt(episode_label).map(Some),
            title: normalize_show_text_opt(title).map(Some),
            air_date: normalize_show_text_opt(air_date).map(Some),
            duration_seconds,
            has_multi_audio,
            has_subtitle,
            monitored,
            collection_id,
            overview: overview.map(Some),
            ..Default::default()
        };
        if !update.has_changes() {
            return Err(AppError::validation_refused(crate::CatalogReason::EpisodeFieldRequired, "at least one episode field must be provided"));
        }

        let has_non_monitor_updates = update.has_non_monitor_changes();
        let monitored = update.monitored;

        let mut episode = if has_non_monitor_updates {
            let mut repo_update = update.clone();
            repo_update.monitored = None;
            Some(
                self.services
                    .catalog
                    .shows
                    .update_episode(&episode_id, repo_update)
                    .await?,
            )
        } else {
            None
        };

        if let Some(monitored) = monitored {
            episode = Some(
                self.apply_episode_monitoring_change(actor, &episode_id, monitored, true)
                    .await?,
            );
        }

        let episode = episode.ok_or_else(|| {
            AppError::validation_refused(crate::CatalogReason::EpisodeFieldRequired, "at least one episode field must be provided")
        })?;

        Ok(episode)
    }
}
impl AppUseCase {
    /// Whether `title` monitors its specials: its own setting, else its
    /// library's, else its facet's. Off unless set; movies have none.
    pub(crate) async fn resolve_title_monitor_specials(&self, title: &Title) -> bool {
        let Some(key_name) = crate::settings::keys::monitor_specials_key(&title.facet) else {
            return false;
        };
        if let Some(per_title) = title.options.monitor_specials {
            return per_title;
        }
        self.resolve_library_bool_setting(
            key_name,
            Some(&title.library_id),
            Some(title.facet.as_str()),
            false,
        )
        .await
        .unwrap_or(false)
    }

    /// [`Self::resolve_title_monitor_specials`], read at most once into `cache`.
    pub(crate) async fn monitor_specials_once(
        &self,
        cache: &mut Option<bool>,
        title: &Title,
    ) -> bool {
        if let Some(resolved) = *cache {
            return resolved;
        }
        let resolved = self.resolve_title_monitor_specials(title).await;
        *cache = Some(resolved);
        resolved
    }

    /// Applies a series or anime title's monitor type to the seasons, episodes
    /// and series movies it already has, the way a new title is monitored when
    /// it is added: the same season and episode rules, the advanced selection,
    /// the specials setting and the filler and recap policies. Under missing
    /// and future episodes, an aired episode that already has a file is left
    /// unmonitored.
    ///
    /// It runs only on an explicit change: when the title's stored monitor
    /// type now differs from `previous_monitor_type` (a title that had
    /// none and now has one counts), or when the title is on
    /// advanced monitoring and the edit supplied a selection. An edit that
    /// leaves the policy alone keeps every per-episode choice.
    ///
    /// Monitoring an episode monitors its title. Changing the policy never
    /// unmonitors the title itself. A movie title has nothing to apply.
    pub async fn apply_title_monitor_type_change(
        &self,
        actor: &User,
        title_id: &str,
        previous_monitor_type: Option<MonitorType>,
        selection_supplied: bool,
    ) -> AppResult<Title> {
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
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let monitor_type = title.options.effective_monitor_type();
        // Compare what is stored, not the default it reads as: a title saved
        // before it carried a monitor type gets one now, and that is a change.
        let explicit_change = title.options.monitor_type != previous_monitor_type
            || (monitor_type.uses_selection() && selection_supplied);
        if !crate::facet_definition(&title.facet).has_episodes || !explicit_change {
            return Ok(title);
        }
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_MONITOR_TYPE_APPLY_ENTRY,
                title_id,
            )
            .await?;

        let monitor_selection = self.load_advanced_monitor_selection(&title).await?;
        let monitor_specials = self.resolve_title_monitor_specials(&title).await;
        let skips = self.episode_skip_policy(&title).await?;
        let shows = &self.services.catalog.shows;
        let collections = shows.list_collections_for_title(&title.id).await?;
        let episodes = shows.list_episodes_for_title(&title.id).await?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let has_aired = |episode: &Episode| {
            episode
                .air_date
                .as_deref()
                .is_some_and(|date| !date.is_empty() && date < today.as_str())
        };

        let episode_ids_with_files: HashSet<String> =
            if monitor_type.skips_aired_episodes_with_files() && !episodes.is_empty() {
                self.services
                    .library
                    .media_files
                    .list_episode_ids_with_files_for_title(&title.id)
                    .await?
                    .into_iter()
                    .collect()
            } else {
                HashSet::new()
            };

        let mut seasons_with_episodes = HashSet::new();
        let mut episodes_to_enable = Vec::new();
        let mut episodes_to_disable = Vec::new();
        for episode in &episodes {
            let numbers = episode
                .season_number
                .as_deref()
                .and_then(|value| value.trim().parse::<i32>().ok())
                .zip(
                    episode
                        .episode_number
                        .as_deref()
                        .and_then(|value| value.trim().parse::<i32>().ok()),
                );
            // An episode without a season and episode number is not one any
            // monitor type names, so it keeps its own state.
            let Some((season_number, episode_number)) = numbers else {
                continue;
            };
            seasons_with_episodes.insert(season_number);
            // No monitor type names an episode of an unknown type either. Its
            // season still has an episode.
            if !episode.episode_type.is_known() {
                continue;
            }
            let desired = !skips.skips(episode)
                && monitor_type.monitors_episode(
                    season_number,
                    episode_number,
                    episode.air_date.as_deref(),
                    &today,
                    monitor_specials,
                    monitor_selection.as_ref(),
                )
                && !(monitor_type.skips_aired_episodes_with_files()
                    && has_aired(episode)
                    && episode_ids_with_files.contains(&episode.id));
            if episode.monitored != desired {
                if desired {
                    episodes_to_enable.push(episode);
                } else {
                    episodes_to_disable.push(episode);
                }
            }
        }

        let mut collections_to_enable = Vec::new();
        let mut collections_to_disable = Vec::new();
        for collection in &collections {
            let season_number = match collection.collection_type {
                CollectionType::Specials => 0,
                CollectionType::Season => match collection.collection_index.trim().parse::<i32>() {
                    Ok(number) => number,
                    Err(_) => continue,
                },
                CollectionType::Movie | CollectionType::Arc | CollectionType::Unknown => continue,
            };
            // As at add time, an empty specials season is never monitored.
            let desired = (season_number != 0 || seasons_with_episodes.contains(&0))
                && monitor_type.monitors_season(
                    season_number,
                    monitor_specials,
                    monitor_selection.as_ref(),
                );
            if collection.monitored != desired {
                if desired {
                    collections_to_enable.push(collection.id.clone());
                } else {
                    collections_to_disable.push(collection.id.clone());
                }
            }
        }

        if !collections_to_disable.is_empty() {
            shows
                .set_collections_monitored(&collections_to_disable, false)
                .await?;
        }
        if !collections_to_enable.is_empty() {
            shows
                .set_collections_monitored(&collections_to_enable, true)
                .await?;
        }
        if !episodes_to_disable.is_empty() {
            let ids = episodes_to_disable
                .iter()
                .map(|episode| episode.id.clone())
                .collect::<Vec<_>>();
            shows.set_episodes_monitored(&ids, false).await?;
            self.after_episodes_monitoring_persisted(&episodes_to_disable, false)
                .await;
        }
        if !episodes_to_enable.is_empty() {
            let ids = episodes_to_enable
                .iter()
                .map(|episode| episode.id.clone())
                .collect::<Vec<_>>();
            shows.set_episodes_monitored(&ids, true).await?;
            self.after_episodes_monitoring_persisted(&episodes_to_enable, true)
                .await;
        }
        let changed = !collections_to_disable.is_empty()
            || !collections_to_enable.is_empty()
            || !episodes_to_disable.is_empty()
            || !episodes_to_enable.is_empty();

        let title = if !episodes_to_enable.is_empty() && !title.monitored {
            tracing::info!(
                title_id = %title.id,
                title_name = %title.name,
                "auto-monitored title because its monitor type monitored episodes"
            );
            // Persisting the title also reconciles its series movies.
            self.persist_title_monitoring(&title.id, true).await?
        } else {
            self.reconcile_series_movie_link_monitoring_for_title(&title)
                .await?;
            if changed {
                self.runtime.acquisition.target_cache.mark_title(&title.id);
                if !collections_to_enable.is_empty() || !episodes_to_enable.is_empty() {
                    self.sync_title_for_immediate_acquisition(&title).await;
                }
            }
            title
        };
        if changed {
            self.emit_title_updated_activity(actor, &title).await;
        }
        Ok(title)
    }

    /// Monitor the picks a request approval added to an `advanced` title that
    /// was already in the library: each added season's collection and every
    /// episode of it the skip policy keeps, plus the added series movies. This
    /// is what a fresh approval monitors for those picks. Nothing the title
    /// already monitored, or left unmonitored, changes, and the title's own
    /// monitored flag is never touched: on an unmonitored title the added
    /// seasons and episodes are monitored and the title stays unmonitored.
    pub(crate) async fn monitor_selection_added_to_existing_title(
        &self,
        title: &Title,
        added: &MonitorSelection,
    ) -> AppResult<()> {
        if !crate::facet_definition(&title.facet).has_episodes
            || !title.options.effective_monitor_type().uses_selection()
            || added.is_empty()
        {
            return Ok(());
        }
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_MONITOR_SELECTION_ENTRY,
                &title.id,
            )
            .await?;
        let shows = &self.services.catalog.shows;
        let mut episodes_to_enable = Vec::new();
        let mut collections_to_enable = Vec::new();
        if !added.seasons.is_empty() {
            let skips = self.episode_skip_policy(title).await?;
            let collections = shows.list_collections_for_title(&title.id).await?;
            let episodes = shows.list_episodes_for_title(&title.id).await?;
            let mut seasons_with_episodes = HashSet::new();
            for episode in &episodes {
                let Some(season_number) = episode
                    .season_number
                    .as_deref()
                    .and_then(|value| value.trim().parse::<i32>().ok())
                else {
                    continue;
                };
                seasons_with_episodes.insert(season_number);
                // An episode of an unknown type counts as one its season has,
                // and keeps its own state.
                if added.monitors_season(season_number)
                    && episode.episode_type.is_known()
                    && !episode.monitored
                    && !skips.skips(episode)
                {
                    episodes_to_enable.push(episode.clone());
                }
            }
            for collection in &collections {
                let season_number = match collection.collection_type {
                    CollectionType::Specials => 0,
                    CollectionType::Season => {
                        match collection.collection_index.trim().parse::<i32>() {
                            Ok(number) => number,
                            Err(_) => continue,
                        }
                    }
                    CollectionType::Movie | CollectionType::Arc | CollectionType::Unknown => {
                        continue;
                    }
                };
                // As at add time, an empty specials season is never monitored.
                if added.monitors_season(season_number)
                    && !collection.monitored
                    && (season_number != 0 || seasons_with_episodes.contains(&0))
                {
                    collections_to_enable.push(collection.id.clone());
                }
            }
        }

        if !collections_to_enable.is_empty() {
            shows
                .set_collections_monitored(&collections_to_enable, true)
                .await?;
        }
        if !episodes_to_enable.is_empty() {
            let ids = episodes_to_enable
                .iter()
                .map(|episode| episode.id.clone())
                .collect::<Vec<_>>();
            shows.set_episodes_monitored(&ids, true).await?;
            let enabled = episodes_to_enable.iter().collect::<Vec<_>>();
            self.after_episodes_monitoring_persisted(&enabled, true)
                .await;
        }
        let enabled_any = !collections_to_enable.is_empty() || !episodes_to_enable.is_empty();
        self.reconcile_series_movie_link_monitoring_for_title(title)
            .await?;
        if enabled_any {
            self.runtime.acquisition.target_cache.mark_title(&title.id);
            // Wakes acquisition only for a monitored title.
            self.sync_title_for_immediate_acquisition(title).await;
        }
        Ok(())
    }

    /// The stored season/series-movie picks, but only when the title actually
    /// uses the `advanced` monitor type. Every other monitor type ignores the
    /// selection entirely.
    pub(crate) async fn load_advanced_monitor_selection(
        &self,
        title: &Title,
    ) -> AppResult<Option<MonitorSelection>> {
        if !title.options.effective_monitor_type().uses_selection() {
            return Ok(None);
        }
        self.services
            .catalog
            .titles
            .get_title_monitor_selection(&title.id)
            .await
    }

    /// Apply an advanced-monitoring selection change to an existing title.
    /// The update-title path turns options into tags rather than a
    /// `TitleOptionsPatch`, so the selection is applied here against the tags
    /// that were just stored — including the clear that a move away from
    /// `advanced` implies.
    pub async fn set_title_monitor_selection(
        &self,
        actor: &User,
        title_id: &str,
        monitor_selection: Option<Option<MonitorSelection>>,
    ) -> AppResult<()> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {title_id}")))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_MONITOR_SELECTION_ENTRY,
                title_id,
            )
            .await?;
        self.apply_title_monitor_selection_patch(
            &title,
            &TitleOptionsPatch {
                monitor_selection,
                ..TitleOptionsPatch::default()
            },
        )
        .await
    }

    /// Persist the advanced-monitoring selection carried by a title options
    /// patch. Titles that are not on the `advanced` monitor type never keep a
    /// selection, so a monitor-type change away from advanced clears it.
    pub(crate) async fn apply_title_monitor_selection_patch(
        &self,
        title: &Title,
        options_patch: &TitleOptionsPatch,
    ) -> AppResult<()> {
        if !title.options.effective_monitor_type().uses_selection() {
            return self
                .services
                .catalog
                .titles
                .replace_title_monitor_selection(&title.id, None)
                .await;
        }
        // `None` preserves whatever is already stored.
        let Some(selection) = options_patch.monitor_selection.clone() else {
            return Ok(());
        };
        self.services
            .catalog
            .titles
            .replace_title_monitor_selection(&title.id, selection)
            .await
    }
}

/// The snapshot apply as tests call it, with an administrator of their own.
#[cfg(test)]
mod test_entry {
    use super::*;

    impl AppUseCase {
        pub(crate) async fn apply_pending_external_import_monitor_snapshot_for_library(
            &self,
            facet: &MediaFacet,
            library_id: &str,
        ) -> AppResult<MonitorSnapshotApplyReport> {
            self.consume_external_import_monitor_snapshot_after_scan(
                &User::new_admin("snapshot-import"),
                facet,
                library_id,
                None,
                // The staged time alone says when the import began.
                DateTime::<Utc>::MAX_UTC,
                None,
            )
            .await
        }
    }
}
